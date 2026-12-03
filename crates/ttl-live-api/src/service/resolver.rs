use ttl_live_discovery::{DiscoveryClient, DiscoveryError};
use ttl_sign_core::room::RoomLookup;

use super::{RoomResolution, ServiceFuture};
use crate::error::is_session_expired_refusal;
use crate::identity::SessionManager;

/// Discovery failures are reduced to transport-safe classes before reaching the HTTP layer.
#[derive(Debug, Clone, thiserror::Error)]
pub enum ResolveFailure {
    #[error("discovery capacity is currently full")]
    Capacity,
    #[error("discovery timed out")]
    Timeout,
    #[error("user not found: {0}")]
    NotFound(String),
    #[error("TikTok answered HTTP {status}: {message}")]
    Status { status: u16, message: String },
    #[error("discovery transport failed: {0}")]
    Transport(String),
    #[error("discovery response could not be decoded: {0}")]
    Decode(String),
    #[error("TikTok refused discovery: {0}")]
    Refused(String),
}

/// Resolves one canonical unique id to a live/offline/not-found result.
pub trait RoomResolver: Send + Sync {
    fn resolve(
        &self,
        unique_id: String,
    ) -> ServiceFuture<'_, Result<RoomResolution, ResolveFailure>>;
}

#[derive(Debug, Clone)]
pub struct DiscoveryResolver {
    client: DiscoveryClient,
}

impl DiscoveryResolver {
    pub fn new(client: DiscoveryClient) -> Self {
        Self { client }
    }

    pub fn client(&self) -> &DiscoveryClient {
        &self.client
    }
}

/// Discovery adapter that presents the session manager's current cookie snapshot.
///
/// `DiscoveryClient` is cheap to clone because `reqwest::Client` internally shares its connection
/// pool; cloning here only replaces the cookie header for the current identity generation.
pub struct SessionDiscoveryResolver {
    base: DiscoveryClient,
    sessions: std::sync::Arc<SessionManager>,
}

impl SessionDiscoveryResolver {
    pub fn new(base: DiscoveryClient, sessions: std::sync::Arc<SessionManager>) -> Self {
        Self { base, sessions }
    }

    fn client(&self) -> DiscoveryClient {
        self.base
            .clone()
            .with_session(self.sessions.cookie_header())
    }

    /// Run one discovery operation, and if TikTok refuses it with a verified session-expired
    /// signal, refresh the guest identity once and retry a single time against the new
    /// generation. This is the point where the cookie is actually evaluated upstream —
    /// unlike local signing, which can never observe a session refusal.
    async fn with_refresh_retry<T, E, F, Fut>(
        &self,
        refusal: impl Fn(&E) -> Option<&str>,
        op: F,
    ) -> Result<T, E>
    where
        F: Fn(DiscoveryClient) -> Fut,
        Fut: std::future::Future<Output = Result<T, E>>,
    {
        let before = self.sessions.snapshot();
        let first = op(self.client()).await;
        let expired = first
            .as_ref()
            .err()
            .and_then(|error| refusal(error))
            .map(is_session_expired_refusal)
            .unwrap_or(false);
        if !expired || !self.sessions.is_guest() {
            return first;
        }
        match self.sessions.spawn_refresh_guest(before.generation).await {
            Ok(Ok(refreshed)) if refreshed.generation != before.generation => {
                op(self.client()).await
            }
            _ => first,
        }
    }
}

impl SnapshotProvider for SessionDiscoveryResolver {
    fn room_info(
        &self,
        room_id: String,
    ) -> ServiceFuture<'_, Result<ttl_sign_core::room::RoomInfo, DiscoveryError>> {
        Box::pin(async move {
            self.with_refresh_retry(
                |error| match error {
                    DiscoveryError::Refused(message) => Some(message.as_str()),
                    _ => None,
                },
                move |client| {
                    let room_id = room_id.clone();
                    async move { client.room_info(&room_id).await }
                },
            )
            .await
        })
    }

    fn gift_list(
        &self,
        room_id: String,
    ) -> ServiceFuture<'_, Result<std::sync::Arc<Vec<ttl_sign_core::room::Gift>>, DiscoveryError>>
    {
        Box::pin(async move {
            self.with_refresh_retry(
                |error| match error {
                    DiscoveryError::Refused(message) => Some(message.as_str()),
                    _ => None,
                },
                move |client| {
                    let room_id = room_id.clone();
                    async move { client.gift_list(&room_id).await.map(std::sync::Arc::new) }
                },
            )
            .await
        })
    }
}

impl RoomResolver for SessionDiscoveryResolver {
    fn resolve(
        &self,
        unique_id: String,
    ) -> ServiceFuture<'_, Result<RoomResolution, ResolveFailure>> {
        Box::pin(async move {
            self.with_refresh_retry(
                |error| match error {
                    ResolveFailure::Refused(message) => Some(message.as_str()),
                    _ => None,
                },
                move |client| {
                    let unique_id = unique_id.clone();
                    async move {
                        let result = client.room_lookup(&unique_id).await;
                        classify(&unique_id, result)
                    }
                },
            )
            .await
        })
    }
}

/// Metadata needed for an initial room snapshot. Implemented by the discovery adapter so tests
/// can substitute a small mock instead of performing TikTok I/O.
pub trait SnapshotProvider: Send + Sync {
    fn room_info(
        &self,
        room_id: String,
    ) -> ServiceFuture<'_, Result<ttl_sign_core::room::RoomInfo, DiscoveryError>>;

    fn gift_list(
        &self,
        room_id: String,
    ) -> ServiceFuture<'_, Result<std::sync::Arc<Vec<ttl_sign_core::room::Gift>>, DiscoveryError>>;
}

impl SnapshotProvider for DiscoveryResolver {
    fn room_info(
        &self,
        room_id: String,
    ) -> ServiceFuture<'_, Result<ttl_sign_core::room::RoomInfo, DiscoveryError>> {
        Box::pin(async move { self.client.room_info(&room_id).await })
    }

    fn gift_list(
        &self,
        room_id: String,
    ) -> ServiceFuture<'_, Result<std::sync::Arc<Vec<ttl_sign_core::room::Gift>>, DiscoveryError>>
    {
        Box::pin(async move {
            self.client
                .gift_list(&room_id)
                .await
                .map(std::sync::Arc::new)
        })
    }
}

impl RoomResolver for DiscoveryResolver {
    fn resolve(
        &self,
        unique_id: String,
    ) -> ServiceFuture<'_, Result<RoomResolution, ResolveFailure>> {
        Box::pin(async move {
            let result = self.client.room_lookup(&unique_id).await;
            classify(&unique_id, result)
        })
    }
}

/// Reduce one lookup outcome to the broker's resolution contract.
///
/// The load-bearing distinction: an *absent user* (`UserNotFound`) is a cacheable
/// not-found, while an *unparseable body* (`Decode`) is a retryable upstream failure.
/// A TikTok schema change must surface as `DISCOVERY_FAILED`, never as `USER_NOT_FOUND`.
fn classify(
    _unique_id: &str,
    result: Result<RoomLookup, DiscoveryError>,
) -> Result<RoomResolution, ResolveFailure> {
    match result {
        Ok(room) if room.is_live() => Ok(RoomResolution::Live {
            room_id: room.room_id,
            status: room.status,
            nickname: room.nickname,
        }),
        Ok(room) => Ok(RoomResolution::Offline {
            room_id: usable_room_id(&room.room_id),
            status: room.status,
            nickname: room.nickname,
        }),
        // The unsigned endpoint uses room id 0/empty for a creator that has no current
        // room. Treat it as a normal offline result so SDK callers do not need to turn a
        // normal broadcast transition into exception-driven control flow.
        Err(DiscoveryError::NoRoom(_)) => Ok(RoomResolution::Offline {
            room_id: None,
            status: 0,
            nickname: String::new(),
        }),
        Err(DiscoveryError::Status { status }) => Err(ResolveFailure::Status {
            status,
            message: "room lookup failed".into(),
        }),
        Err(DiscoveryError::Transport(message)) => Err(ResolveFailure::Transport(message)),
        Err(DiscoveryError::Decode(message)) => Err(ResolveFailure::Decode(message)),
        // Valid JSON with no `data.user`: the handle does not resolve. Kept as a
        // cacheable not-found so a typo or deleted user cannot trigger an upstream
        // request on every client retry. Only this arm may produce `NotFound`.
        Err(DiscoveryError::UserNotFound(_)) => Ok(RoomResolution::NotFound),
        // Produced only by the signed request paths, never by room lookup. Mapped to a
        // retryable failure rather than a cached 404: if this ever fires here, the safe
        // classification is "upstream misbehaved", not "user does not exist".
        Err(DiscoveryError::EmptyResponse) => Err(ResolveFailure::Transport(
            "endpoint accepted the request but returned nothing".into(),
        )),
        Err(DiscoveryError::TooLarge(limit)) => Err(ResolveFailure::Decode(format!(
            "response exceeded the {limit} byte limit"
        ))),
        Err(DiscoveryError::Signer(message)) => Err(ResolveFailure::Transport(message)),
        Err(DiscoveryError::Refused(message)) => Err(ResolveFailure::Refused(message)),
    }
}

fn usable_room_id(value: &str) -> Option<String> {
    ttl_sign_core::room::is_usable_room_id(value).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ttl_sign_core::room::RoomLookup;

    fn live_room() -> RoomLookup {
        RoomLookup {
            unique_id: "creator".into(),
            room_id: "7300".into(),
            nickname: "Creator".into(),
            status: 2,
            title: String::new(),
        }
    }

    #[test]
    fn a_decode_failure_is_a_retryable_upstream_error_never_a_not_found() {
        let outcome = classify(
            "creator",
            Err(DiscoveryError::Decode("schema moved".into())),
        );
        assert!(matches!(outcome, Err(ResolveFailure::Decode(_))));
    }

    #[test]
    fn only_an_absent_user_may_resolve_to_not_found() {
        assert!(matches!(
            classify(
                "creator",
                Err(DiscoveryError::UserNotFound("creator".into()))
            ),
            Ok(RoomResolution::NotFound)
        ));
        // Every other failure shape stays an error, even the ones that used to share
        // the not-found arm.
        assert!(matches!(
            classify("creator", Err(DiscoveryError::EmptyResponse)),
            Err(ResolveFailure::Transport(_))
        ));
        assert!(matches!(
            classify("creator", Err(DiscoveryError::Transport("down".into()))),
            Err(ResolveFailure::Transport(_))
        ));
    }

    #[test]
    fn live_and_offline_rooms_classify_by_status() {
        assert!(matches!(
            classify("creator", Ok(live_room())),
            Ok(RoomResolution::Live { .. })
        ));
        let mut offline = live_room();
        offline.status = 4;
        assert!(matches!(
            classify("creator", Ok(offline)),
            Ok(RoomResolution::Offline { .. })
        ));
    }

    #[test]
    fn a_non_live_room_is_not_a_resolution_failure() {
        let room = RoomLookup {
            unique_id: "creator".into(),
            room_id: "123".into(),
            nickname: "Creator".into(),
            status: 4,
            title: String::new(),
        };
        assert!(!room.is_live());
        assert_eq!(usable_room_id(&room.room_id), Some("123".into()));
    }
}

#[cfg(test)]
mod session_refresh_tests {
    use super::*;
    use crate::identity::{GuestBootstrapper, SignerFactory};
    use crate::service::{ConnectionSigner, SignFailure, SignedConnection};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use ttl_live_discovery::identity::GuestIdentity;
    use ttl_sign_core::{
        ClientIdentity, CookieJar, DevicePreset, LocationPreset, Preset, ScreenPreset,
    };

    struct NoopSigner;
    impl ConnectionSigner for NoopSigner {
        fn sign_room(&self, _: String) -> ServiceFuture<'_, Result<SignedConnection, SignFailure>> {
            Box::pin(async { Err(SignFailure::Unavailable("unused".into())) })
        }
        fn ready(&self) -> bool {
            true
        }
        fn identity(&self) -> ClientIdentity {
            ClientIdentity::new("test")
        }
    }

    #[tokio::test]
    async fn session_refusal_at_discovery_refreshes_once_and_retries_with_new_cookie() {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let bootstraps = Arc::new(AtomicUsize::new(0));
        let bootstrapper: GuestBootstrapper = {
            let bootstraps = bootstraps.clone();
            Arc::new(move || {
                let bootstraps = bootstraps.clone();
                Box::pin(async move {
                    bootstraps.fetch_add(1, Ordering::SeqCst);
                    let mut cookies = CookieJar::new();
                    cookies.set("ttwid", "fresh");
                    Ok(GuestIdentity {
                        cookies,
                        device_id: None,
                    })
                })
            })
        };
        let factory: SignerFactory =
            Arc::new(|_| Ok(Arc::new(NoopSigner) as Arc<dyn ConnectionSigner>));
        let mut initial = CookieJar::new();
        initial.set("ttwid", "stale");
        let sessions = Arc::new(SessionManager::guest(initial, bootstrapper, factory).unwrap());
        let preset = Preset::new(
            DevicePreset::chrome_linux(),
            LocationPreset::us_east(),
            ScreenPreset::FHD,
        );
        let base = DiscoveryClient::new(&preset).unwrap();
        let resolver = SessionDiscoveryResolver::new(base, sessions.clone());

        let calls = AtomicUsize::new(0);
        let before = sessions.snapshot().generation;
        let result: Result<String, ResolveFailure> = resolver
            .with_refresh_retry(
                |error| match error {
                    ResolveFailure::Refused(message) => Some(message.as_str()),
                    _ => None,
                },
                |client| {
                    let seen_cookie = client.session_cookie().to_owned();
                    let call = calls.fetch_add(1, Ordering::SeqCst);
                    async move {
                        if call == 0 {
                            Err(ResolveFailure::Refused(
                                "status_code=20003: login required".into(),
                            ))
                        } else {
                            Ok(seen_cookie)
                        }
                    }
                },
            )
            .await;

        let cookie = result.expect("retry succeeds");
        assert!(
            cookie.contains("fresh"),
            "retry must present refreshed cookie, got: {cookie}"
        );
        assert_eq!(bootstraps.load(Ordering::SeqCst), 1);
        assert!(sessions.snapshot().generation > before);
    }
}
