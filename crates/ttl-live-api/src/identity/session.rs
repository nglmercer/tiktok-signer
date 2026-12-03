//! Mutable session identity and atomic signer replacement.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, RwLock};

use ttl_live_discovery::identity::{GuestIdentity, IdentityError};
use ttl_sign_core::{ClientIdentity, CookieJar};

use crate::service::ConnectionSigner;

pub type BootstrapFuture =
    Pin<Box<dyn Future<Output = Result<GuestIdentity, IdentityError>> + Send>>;
pub type GuestBootstrapper = Arc<dyn Fn() -> BootstrapFuture + Send + Sync>;
pub type SignerFactory =
    Arc<dyn Fn(&CookieJar) -> Result<Arc<dyn ConnectionSigner>, String> + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionMode {
    Guest,
    Authenticated,
}

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("guest bootstrap failed: {0}")]
    Bootstrap(#[from] IdentityError),
    #[error("signer rebuild failed: {0}")]
    Signer(String),
    #[error("authenticated sessions are never refreshed automatically")]
    Authenticated,
}

#[derive(Clone)]
pub struct SessionSnapshot {
    pub cookies: CookieJar,
    pub signer: Arc<dyn ConnectionSigner>,
    pub identity: ClientIdentity,
    pub generation: u64,
}

impl std::fmt::Debug for SessionSnapshot {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SessionSnapshot")
            .field("identity", &self.identity)
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

struct SessionState {
    cookies: CookieJar,
    signer: Arc<dyn ConnectionSigner>,
    identity: ClientIdentity,
    generation: u64,
}

/// Owns the currently active TikTok identity.
///
/// A guest refresh builds the replacement signer before swapping state. If bootstrap or signer
/// construction fails, the previous signer remains installed, so requests never observe a missing
/// signer during a failed refresh.
pub struct SessionManager {
    mode: SessionMode,
    state: RwLock<SessionState>,
    refresh_lock: tokio::sync::Mutex<()>,
    bootstrapper: GuestBootstrapper,
    signer_factory: SignerFactory,
}

impl SessionManager {
    pub fn guest(
        cookies: CookieJar,
        bootstrapper: GuestBootstrapper,
        signer_factory: SignerFactory,
    ) -> Result<Self, SessionError> {
        Self::new(SessionMode::Guest, cookies, bootstrapper, signer_factory)
    }

    pub fn authenticated(
        cookies: CookieJar,
        signer_factory: SignerFactory,
    ) -> Result<Self, SessionError> {
        let bootstrapper: GuestBootstrapper =
            Arc::new(|| Box::pin(async { Err(IdentityError::NoCookies) }));
        Self::new(
            SessionMode::Authenticated,
            cookies,
            bootstrapper,
            signer_factory,
        )
    }

    fn new(
        mode: SessionMode,
        cookies: CookieJar,
        bootstrapper: GuestBootstrapper,
        signer_factory: SignerFactory,
    ) -> Result<Self, SessionError> {
        let signer = signer_factory(&cookies).map_err(SessionError::Signer)?;
        let identity = signer.identity();
        Ok(Self {
            mode,
            state: RwLock::new(SessionState {
                cookies,
                signer,
                identity,
                generation: 0,
            }),
            refresh_lock: tokio::sync::Mutex::new(()),
            bootstrapper,
            signer_factory,
        })
    }

    pub fn mode(&self) -> SessionMode {
        self.mode
    }

    pub fn is_guest(&self) -> bool {
        self.mode == SessionMode::Guest
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        let state = self.state.read().unwrap_or_else(|error| error.into_inner());
        SessionSnapshot {
            cookies: state.cookies.clone(),
            signer: state.signer.clone(),
            identity: state.identity.clone(),
            generation: state.generation,
        }
    }

    pub fn cookie_header(&self) -> String {
        self.snapshot().cookies.to_cookie_string()
    }

    /// Spawn a refresh that survives caller cancellation: even if the triggering request
    /// times out, the bootstrap completes and later requests use the fresh identity.
    pub fn spawn_refresh_guest(
        self: &Arc<Self>,
        generation: u64,
    ) -> tokio::task::JoinHandle<Result<SessionSnapshot, SessionError>> {
        let this = self.clone();
        tokio::spawn(async move { this.refresh_guest(generation).await })
    }

    /// Refresh a guest identity unless another request already replaced `generation`.
    ///
    /// The generation check makes the mutex a single-flight without bootstrapping once per
    /// concurrent failure: callers pass the generation whose signer was rejected, and late callers
    /// reuse the replacement instead of refreshing again.
    pub async fn refresh_guest(&self, generation: u64) -> Result<SessionSnapshot, SessionError> {
        if !self.is_guest() {
            return Err(SessionError::Authenticated);
        }
        let _flight = self.refresh_lock.lock().await;
        if self.snapshot().generation != generation {
            return Ok(self.snapshot());
        }

        let identity = (self.bootstrapper)().await?;
        let signer_factory = self.signer_factory.clone();
        let cookies = identity.cookies.clone();
        let signer = tokio::task::spawn_blocking(move || signer_factory.as_ref()(&cookies))
            .await
            .map_err(|error| SessionError::Signer(format!("signer rebuild task failed: {error}")))?
            .map_err(SessionError::Signer)?;
        let signer_identity = signer.identity();

        let mut state = self
            .state
            .write()
            .unwrap_or_else(|error| error.into_inner());
        state.cookies = identity.cookies;
        state.signer = signer;
        state.identity = signer_identity;
        state.generation = state.generation.saturating_add(1);
        drop(state);
        Ok(self.snapshot())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::{ServiceFuture, SessionedSigner, SignFailure, SignedConnection};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use ttl_sign_core::ClientIdentity;

    struct CookieSigner {
        reject: bool,
    }

    impl ConnectionSigner for CookieSigner {
        fn sign_room(
            &self,
            _room_id: String,
        ) -> ServiceFuture<'_, Result<SignedConnection, SignFailure>> {
            Box::pin(async move {
                if self.reject {
                    Err(SignFailure::Refused(
                        "status_code=20003: please login your account first".into(),
                    ))
                } else {
                    Ok(SignedConnection {
                        url: "wss://example.invalid/socket".into(),
                        cookies: String::new(),
                        user_agent: "test-agent".into(),
                    })
                }
            })
        }

        fn ready(&self) -> bool {
            true
        }

        fn identity(&self) -> ClientIdentity {
            ClientIdentity::new("test-agent")
        }
    }

    fn jar(value: &str) -> CookieJar {
        let mut jar = CookieJar::new();
        jar.set("ttwid", value);
        jar
    }

    fn bootstrapper(value: &'static str, count: Arc<AtomicUsize>) -> GuestBootstrapper {
        Arc::new(move || {
            let count = count.clone();
            Box::pin(async move {
                count.fetch_add(1, Ordering::SeqCst);
                Ok(GuestIdentity {
                    cookies: jar(value),
                    device_id: None,
                })
            })
        })
    }

    fn cookie_aware_factory(count: Arc<AtomicUsize>) -> SignerFactory {
        Arc::new(move |cookies| {
            count.fetch_add(1, Ordering::SeqCst);
            let reject = cookies.get("ttwid") == Some("old");
            Ok(Arc::new(CookieSigner { reject }) as Arc<dyn ConnectionSigner>)
        })
    }

    #[tokio::test]
    async fn concurrent_guest_session_rejection_refreshes_once_and_retries() {
        let bootstraps = Arc::new(AtomicUsize::new(0));
        let signer_builds = Arc::new(AtomicUsize::new(0));
        let manager = Arc::new(
            SessionManager::guest(
                jar("old"),
                bootstrapper("new", bootstraps.clone()),
                cookie_aware_factory(signer_builds.clone()),
            )
            .unwrap(),
        );
        let signer = SessionedSigner::new(manager.clone());

        let (left, right) = tokio::join!(
            signer.sign_room("123".into()),
            signer.sign_room("123".into())
        );

        assert!(left.is_ok());
        assert!(right.is_ok());
        assert_eq!(bootstraps.load(Ordering::SeqCst), 1);
        assert_eq!(signer_builds.load(Ordering::SeqCst), 2);
        assert_eq!(manager.snapshot().cookies.get("ttwid"), Some("new"));
        assert_eq!(manager.snapshot().generation, 1);
    }

    #[tokio::test]
    async fn failed_signer_rebuild_keeps_previous_guest_session() {
        let bootstrapper: GuestBootstrapper = Arc::new(|| {
            Box::pin(async {
                Ok(GuestIdentity {
                    cookies: jar("new"),
                    device_id: None,
                })
            })
        });
        let factory: SignerFactory = Arc::new(|cookies| {
            if cookies.get("ttwid") == Some("new") {
                return Err("engine failed".into());
            }
            Ok(Arc::new(CookieSigner { reject: true }) as Arc<dyn ConnectionSigner>)
        });
        let manager = SessionManager::guest(jar("old"), bootstrapper, factory).unwrap();

        let error = manager.refresh_guest(0).await.unwrap_err();

        assert!(matches!(error, SessionError::Signer(_)));
        assert_eq!(manager.snapshot().cookies.get("ttwid"), Some("old"));
        assert_eq!(manager.snapshot().generation, 0);
    }

    #[tokio::test]
    async fn authenticated_sessions_are_not_refreshed() {
        let bootstrapper: GuestBootstrapper =
            Arc::new(|| Box::pin(async { Err(IdentityError::NoCookies) }));
        let _ = bootstrapper;
        let factory: SignerFactory =
            Arc::new(|_| Ok(Arc::new(CookieSigner { reject: true }) as Arc<dyn ConnectionSigner>));
        let manager = SessionManager::authenticated(jar("account"), factory).unwrap();

        let error = manager.refresh_guest(0).await.unwrap_err();

        assert!(matches!(error, SessionError::Authenticated));
    }
}
