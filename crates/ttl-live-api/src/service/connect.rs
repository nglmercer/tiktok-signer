use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::Serialize;
use tokio::sync::{OnceCell, OwnedSemaphorePermit, Semaphore};
use tracing::{debug, info, warn};

use crate::cache::RoomCache;
use crate::config::AppConfig;
use crate::error::ApiError;
use crate::limiter::{ApiKeyStore, RateDecision, RateLimiter};
use crate::metrics::Metrics;

use super::relay_token::RelayTokenIssuer;
use super::resolver::{ResolveFailure, RoomResolver, SnapshotProvider};
use super::signer::ConnectionSigner;
use super::snapshot::SnapshotStore;

const MAX_UNIQUE_ID_LENGTH: usize = 24;

type ResolutionFlight = Arc<OnceCell<Result<RoomResolution, ResolveFailure>>>;

/// A lease is dropped even when a get_or_init future is cancelled. Only the last
/// caller removes the matching map entry; siblings can still initialize/read it.
struct FlightLease<'a> {
    flights: &'a Mutex<HashMap<String, ResolutionFlight>>,
    key: &'a str,
    flight: ResolutionFlight,
}
impl Drop for FlightLease<'_> {
    fn drop(&mut self) {
        let mut flights = self.flights.lock().unwrap_or_else(|e| e.into_inner());
        if flights
            .get(self.key)
            .is_some_and(|current| Arc::ptr_eq(current, &self.flight))
            && Arc::strong_count(&self.flight) == 2
        {
            flights.remove(self.key);
        }
    }
}

/// The only public identifier accepted by the broker. The canonical form is lower-level TikTok's
/// username without a leading `@`; room ids never enter this request type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoomResolution {
    Live {
        room_id: String,
        status: i64,
        nickname: String,
    },
    Offline {
        room_id: Option<String>,
        status: i64,
        nickname: String,
    },
    NotFound,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectResponse {
    pub version: u8,
    pub unique_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
    pub status: ConnectStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection: Option<ConnectionDescriptor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relay_token: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ConnectStatus {
    Live,
    Offline,
}

#[derive(Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionDescriptor {
    pub url: String,
    pub cookies: String,
    pub user_agent: String,
}

impl std::fmt::Debug for ConnectionDescriptor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectionDescriptor")
            .finish_non_exhaustive()
    }
}

impl ConnectResponse {
    fn live(
        unique_id: String,
        room_id: String,
        url: String,
        cookies: String,
        user_agent: String,
        relay_token: String,
    ) -> Self {
        Self {
            version: 1,
            unique_id,
            room_id: Some(room_id),
            status: ConnectStatus::Live,
            connection: Some(ConnectionDescriptor {
                url,
                cookies,
                user_agent,
            }),
            relay_token: Some(relay_token),
        }
    }

    fn offline(unique_id: String) -> Self {
        Self {
            version: 1,
            unique_id,
            room_id: None,
            status: ConnectStatus::Offline,
            connection: None,
            relay_token: None,
        }
    }
}

/// Normalize and validate the only public input.
pub fn normalize_unique_id(input: &str) -> Result<String, ApiError> {
    let input = input.trim();
    if input.starts_with("@@") {
        return Err(ApiError::InvalidUniqueId);
    }
    let normalized = input.strip_prefix('@').unwrap_or(input);
    if normalized.is_empty()
        || normalized.len() > MAX_UNIQUE_ID_LENGTH
        || !normalized
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_'))
    {
        return Err(ApiError::InvalidUniqueId);
    }
    Ok(normalized.to_owned())
}

/// The broker's state. Every operation that can touch TikTok is behind a bounded semaphore, and
/// every room resolution is shared per canonical unique id through `OnceCell` single-flight.
pub struct ConnectService {
    pub(crate) config: AppConfig,
    pub(crate) resolver: Arc<dyn RoomResolver>,
    pub(crate) event_resolver: Option<Arc<dyn RoomResolver>>,
    pub(crate) snapshot_provider: Option<Arc<dyn SnapshotProvider>>,
    pub(crate) snapshot_store: SnapshotStore,
    pub(crate) signer: Arc<dyn ConnectionSigner>,
    pub(crate) cache: RoomCache,
    pub(crate) flights: Mutex<HashMap<String, ResolutionFlight>>,
    pub(crate) discovery_slots: Arc<Semaphore>,
    pub(crate) signing_slots: Arc<Semaphore>,
    pub(crate) request_slots: Arc<Semaphore>,
    pub(crate) api_keys: ApiKeyStore,
    pub(crate) rate_limiter: RateLimiter,
    pub(crate) metrics: Arc<Metrics>,
    pub(crate) relay_limits: Arc<crate::limiter::RelayLimits>,
    relay_tokens: RelayTokenIssuer,
    request_ids: AtomicU64,
}

impl ConnectService {
    pub fn new(
        resolver: Arc<dyn RoomResolver>,
        signer: Arc<dyn ConnectionSigner>,
        config: AppConfig,
    ) -> Arc<Self> {
        Self::with_metrics(resolver, signer, config, Arc::new(Metrics::default()))
    }

    pub fn with_metrics(
        resolver: Arc<dyn RoomResolver>,
        signer: Arc<dyn ConnectionSigner>,
        config: AppConfig,
        metrics: Arc<Metrics>,
    ) -> Arc<Self> {
        Self::with_metrics_and_event_resolver(resolver, signer, config, metrics, None, None)
    }

    pub fn with_metrics_and_event_resolver(
        resolver: Arc<dyn RoomResolver>,
        signer: Arc<dyn ConnectionSigner>,
        config: AppConfig,
        metrics: Arc<Metrics>,
        event_resolver: Option<Arc<dyn RoomResolver>>,
        snapshot_provider: Option<Arc<dyn SnapshotProvider>>,
    ) -> Arc<Self> {
        metrics
            .signer_capacity
            .store(config.max_concurrent_signs as u64, Ordering::Relaxed);
        let relay_limits = crate::limiter::RelayLimits::new(
            config.max_active_relays,
            config.max_relays_per_customer,
            metrics.clone(),
        );
        let relay_tokens = RelayTokenIssuer::new(&config.api_keys);
        Arc::new(Self {
            relay_limits,
            relay_tokens,
            cache: RoomCache::new(
                config.room_cache_ttl,
                config.offline_cache_ttl,
                config.not_found_cache_ttl,
                config.room_cache_capacity,
            ),
            flights: Mutex::new(HashMap::new()),
            discovery_slots: Arc::new(Semaphore::new(config.max_concurrent_discovery)),
            signing_slots: Arc::new(Semaphore::new(config.max_concurrent_signs)),
            request_slots: Arc::new(Semaphore::new(config.max_concurrent_requests)),
            api_keys: ApiKeyStore::new(config.api_keys.clone()),
            rate_limiter: RateLimiter::new(
                config.connect_requests_per_minute,
                config.unique_creators_per_minute,
                config.room_cache_capacity,
            ),
            config,
            resolver,
            event_resolver,
            snapshot_provider,
            snapshot_store: SnapshotStore::default(),
            signer,
            metrics,
            request_ids: AtomicU64::new(0),
        })
    }

    pub fn metrics(&self) -> &Arc<Metrics> {
        &self.metrics
    }

    pub fn next_request_id(&self) -> u64 {
        self.request_ids.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub(crate) fn signer_ready(&self) -> bool {
        self.signer.ready()
    }

    pub fn authenticate(
        &self,
        authorization: Option<&axum::http::HeaderValue>,
    ) -> Result<String, ApiError> {
        self.api_keys.authenticate(authorization)
    }

    pub fn authenticate_identity(
        &self,
        authorization: Option<&axum::http::HeaderValue>,
    ) -> Result<crate::limiter::AuthenticatedIdentity, ApiError> {
        self.api_keys.authenticate_identity(authorization)
    }

    pub(crate) fn verify_relay_token(
        &self,
        token: &str,
        unique_id: &str,
    ) -> Option<(String, String)> {
        self.relay_tokens.verify(token, unique_id)
    }

    pub async fn check_rate_limit(
        &self,
        customer_id: &str,
        unique_id: &str,
    ) -> Result<(), ApiError> {
        match self.rate_limiter.check(customer_id, unique_id).await {
            Ok(()) => Ok(()),
            Err(RateDecision { retry_after_ms }) => {
                self.metrics
                    .rate_limit_rejections_total
                    .fetch_add(1, Ordering::Relaxed);
                Err(ApiError::RateLimited {
                    message: "Too many connection requests".into(),
                    retry_after_ms,
                })
            }
        }
    }

    pub fn try_request_slot(&self) -> Result<OwnedSemaphorePermit, ApiError> {
        self.request_slots.clone().try_acquire_owned().map_err(|_| {
            self.metrics
                .rate_limit_rejections_total
                .fetch_add(1, Ordering::Relaxed);
            ApiError::RateLimited {
                message: "Connection request capacity is currently full".into(),
                retry_after_ms: 250,
            }
        })
    }

    /// Resolve, validate live status, and produce a fresh signed descriptor.
    pub async fn connect(
        &self,
        unique_id: &str,
        customer_id: &str,
        key_fingerprint: &str,
        request_id: u64,
    ) -> Result<ConnectResponse, ApiError> {
        self.connect_inner(
            unique_id,
            customer_id,
            key_fingerprint,
            request_id,
            self.resolver.clone(),
            None,
        )
        .await
    }

    /// Resolve and sign through the engagement transport while sharing limits and signer.
    pub(crate) async fn connect_with_resolver(
        &self,
        unique_id: &str,
        customer_id: &str,
        key_fingerprint: &str,
        request_id: u64,
        resolver: Arc<dyn RoomResolver>,
    ) -> Result<ConnectResponse, ApiError> {
        self.connect_inner(
            unique_id,
            customer_id,
            key_fingerprint,
            request_id,
            resolver,
            Some("event"),
        )
        .await
    }

    async fn connect_inner(
        &self,
        unique_id: &str,
        customer_id: &str,
        key_fingerprint: &str,
        request_id: u64,
        resolver: Arc<dyn RoomResolver>,
        cache_scope: Option<&'static str>,
    ) -> Result<ConnectResponse, ApiError> {
        let unique_id = normalize_unique_id(unique_id)?;
        let cache_key = match cache_scope {
            // Unit separator cannot occur in a validated unique id, so scoped results
            // cannot collide with the direct transport's cache entries.
            Some(scope) => format!("{scope}\u{1f}{unique_id}"),
            None => unique_id.clone(),
        };
        let started = Instant::now();
        self.metrics
            .connect_requests_total
            .fetch_add(1, Ordering::Relaxed);

        let resolution = match self
            .resolve(&unique_id, &cache_key, request_id, resolver)
            .await
        {
            Ok(resolution) => resolution,
            Err(error) => {
                self.record_error(&error);
                self.metrics
                    .connect_latency_seconds
                    .observe(started.elapsed());
                return Err(error);
            }
        };

        match resolution {
            RoomResolution::Offline { .. } => {
                self.metrics
                    .connect_offline_total
                    .fetch_add(1, Ordering::Relaxed);
                self.metrics
                    .connect_latency_seconds
                    .observe(started.elapsed());
                info!(request_id, customer_id, unique_id, "creator is offline");
                Ok(ConnectResponse::offline(unique_id.to_owned()))
            }
            RoomResolution::NotFound => {
                let error = ApiError::UserNotFound;
                self.record_error(&error);
                self.metrics
                    .connect_latency_seconds
                    .observe(started.elapsed());
                Err(error)
            }
            RoomResolution::Live { room_id, .. } => {
                let descriptor = match self.sign(&room_id, request_id).await {
                    Ok(descriptor) => descriptor,
                    Err(error) => {
                        // A refusal commonly means a room just ended or moved. Do not retain the
                        // live result through the next reconnect ticket request.
                        if matches!(error, ApiError::TikTokRefused(_)) {
                            self.cache.invalidate(&cache_key).await;
                        }
                        self.record_error(&error);
                        self.metrics
                            .connect_latency_seconds
                            .observe(started.elapsed());
                        return Err(error);
                    }
                };
                self.metrics
                    .connect_success_total
                    .fetch_add(1, Ordering::Relaxed);
                self.metrics
                    .connect_latency_seconds
                    .observe(started.elapsed());
                info!(
                    request_id,
                    customer_id, unique_id, room_id, "connection descriptor issued"
                );
                Ok(ConnectResponse::live(
                    unique_id.to_owned(),
                    room_id,
                    descriptor.url,
                    descriptor.cookies,
                    descriptor.user_agent,
                    self.relay_tokens
                        .issue(customer_id, &unique_id, key_fingerprint),
                ))
            }
        }
    }

    pub(crate) async fn resolve(
        &self,
        unique_id: &str,
        cache_key: &str,
        request_id: u64,
        resolver: Arc<dyn RoomResolver>,
    ) -> Result<RoomResolution, ApiError> {
        if let Some(value) = self.cache.get(cache_key).await {
            self.metrics
                .discovery_cache_hits_total
                .fetch_add(1, Ordering::Relaxed);
            debug!(request_id, unique_id, cache_hit = true, "room cache hit");
            return value_to_result(value);
        }
        self.metrics
            .discovery_cache_misses_total
            .fetch_add(1, Ordering::Relaxed);

        let lease = FlightLease {
            flights: &self.flights,
            key: cache_key,
            flight: {
                let mut flights = self.flights.lock().unwrap_or_else(|e| e.into_inner());
                if !flights.contains_key(cache_key)
                    && flights.len() >= self.config.max_concurrent_requests
                {
                    return Err(ResolveFailure::Capacity.into());
                }
                flights
                    .entry(cache_key.to_owned())
                    .or_insert_with(|| Arc::new(OnceCell::new()))
                    .clone()
            },
        };
        let result = lease
            .flight
            .get_or_init(|| async {
                // Another flight may have filled the cache after our initial miss.
                if let Some(value) = self.cache.get(cache_key).await {
                    return Ok(value);
                }
                let _slot = self
                    .discovery_slots
                    .clone()
                    .try_acquire_owned()
                    .map_err(|_| ResolveFailure::Capacity)?;
                self.metrics
                    .discovery_requests_total
                    .fetch_add(1, Ordering::Relaxed);
                let started = Instant::now();
                let result = match tokio::time::timeout(
                    self.config.request_timeout,
                    resolver.resolve(unique_id.to_owned()),
                )
                .await
                {
                    Ok(result) => result,
                    Err(_) => Err(ResolveFailure::Timeout),
                };
                self.metrics
                    .discovery_latency_seconds
                    .observe(started.elapsed());
                if let Ok(value) = &result {
                    self.cache.put(cache_key.to_owned(), value.clone()).await;
                }
                result
            })
            .await
            .clone();

        match result {
            Ok(RoomResolution::NotFound) => Err(ApiError::UserNotFound),
            Ok(value) => Ok(value),
            Err(error) => Err(error.into()),
        }
    }

    async fn sign(
        &self,
        room_id: &str,
        request_id: u64,
    ) -> Result<super::signer::SignedConnection, ApiError> {
        if !self.signer.ready() {
            return Err(ApiError::SignerUnavailable(
                "the warm signer runtime is not ready".into(),
            ));
        }
        let _slot = self
            .signing_slots
            .clone()
            .try_acquire_owned()
            .map_err(|_| {
                self.metrics
                    .rate_limit_rejections_total
                    .fetch_add(1, Ordering::Relaxed);
                ApiError::RateLimited {
                    message: "Signing capacity is currently full".into(),
                    retry_after_ms: 500,
                }
            })?;
        self.metrics
            .signer_in_flight
            .fetch_add(1, Ordering::Relaxed);
        self.metrics
            .sign_requests_total
            .fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        let result = match tokio::time::timeout(
            self.config.request_timeout,
            self.signer.sign_room(room_id.to_owned()),
        )
        .await
        {
            Ok(result) => result.map_err(ApiError::from),
            Err(_) => Err(ApiError::SignFailed("signing timed out".into())),
        };
        self.metrics.sign_latency_seconds.observe(started.elapsed());
        self.metrics
            .signer_in_flight
            .fetch_sub(1, Ordering::Relaxed);
        if result.is_ok() {
            self.metrics
                .sign_success_total
                .fetch_add(1, Ordering::Relaxed);
        } else {
            self.metrics
                .sign_failure_total
                .fetch_add(1, Ordering::Relaxed);
        }
        if result.is_err() {
            warn!(request_id, room_id, "connection descriptor signing failed");
        }
        result
    }

    fn record_error(&self, error: &ApiError) {
        self.metrics
            .connect_errors_total
            .fetch_add(1, Ordering::Relaxed);
        if matches!(error, ApiError::TikTokRefused(_)) {
            self.metrics
                .tiktok_refusals_total
                .fetch_add(1, Ordering::Relaxed);
        }
        if matches!(error, ApiError::SessionExpired) {
            self.metrics
                .session_expired_total
                .fetch_add(1, Ordering::Relaxed);
        }
        if matches!(error, ApiError::ChallengeRequired) {
            self.metrics
                .challenge_required_total
                .fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn value_to_result(value: RoomResolution) -> Result<RoomResolution, ApiError> {
    match value {
        RoomResolution::NotFound => Err(ApiError::UserNotFound),
        other => Ok(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::signer::{ConnectionSigner, SignFailure, SignedConnection};
    use crate::service::ServiceFuture;
    use ttl_sign_core::ClientIdentity;

    struct MockResolver {
        calls: Arc<AtomicU64>,
        result: RoomResolution,
    }

    impl RoomResolver for MockResolver {
        fn resolve(
            &self,
            _unique_id: String,
        ) -> ServiceFuture<'_, Result<RoomResolution, ResolveFailure>> {
            self.calls.fetch_add(1, Ordering::Relaxed);
            let result = self.result.clone();
            Box::pin(async move { Ok(result) })
        }
    }

    struct GatedResolver {
        entered: tokio::sync::Notify,
    }
    impl RoomResolver for GatedResolver {
        fn resolve(&self, _: String) -> ServiceFuture<'_, Result<RoomResolution, ResolveFailure>> {
            Box::pin(async move {
                self.entered.notify_one();
                std::future::pending().await
            })
        }
    }
    #[tokio::test]
    async fn cancelled_discovery_removes_flights_and_releases_permits() {
        let resolver = Arc::new(GatedResolver {
            entered: tokio::sync::Notify::new(),
        });
        let service =
            ConnectService::new(resolver.clone(), Arc::new(MockSigner), AppConfig::default());
        for index in 0..20 {
            let cloned = service.clone();
            let task = tokio::spawn(async move {
                cloned
                    .resolve(
                        &format!("creator{index}"),
                        &format!("creator{index}"),
                        1,
                        cloned.resolver.clone(),
                    )
                    .await
            });
            resolver.entered.notified().await;
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled());
            assert!(service.flights.lock().unwrap().is_empty());
            assert_eq!(
                service.discovery_slots.available_permits(),
                service.config.max_concurrent_discovery
            );
        }
    }

    struct MockSigner;

    impl ConnectionSigner for MockSigner {
        fn sign_room(
            &self,
            room_id: String,
        ) -> ServiceFuture<'_, Result<SignedConnection, SignFailure>> {
            Box::pin(async move {
                Ok(SignedConnection {
                    url: format!("wss://webcast-ws.tiktok.com/webcast/im/ws_proxy/ws_reuse_supplement/?room_id={room_id}&X-Gnarly=test"),
                    cookies: "ttwid=test".into(),
                    user_agent: "fixture-agent".into(),
                })
            })
        }

        fn ready(&self) -> bool {
            true
        }
        fn identity(&self) -> ClientIdentity {
            ClientIdentity::new("fixture-agent")
        }
    }

    fn service(calls: Arc<AtomicU64>) -> Arc<ConnectService> {
        let config = AppConfig {
            connect_requests_per_minute: 10_000,
            unique_creators_per_minute: 10_000,
            ..AppConfig::default()
        };
        ConnectService::new(
            Arc::new(MockResolver {
                calls,
                result: RoomResolution::Live {
                    room_id: "7300".into(),
                    status: 2,
                    nickname: "Creator".into(),
                },
            }),
            Arc::new(MockSigner),
            config,
        )
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    #[ignore = "offline broker concurrency benchmark"]
    async fn offline_broker_concurrency_benchmark() {
        for concurrency in [10, 100, 1000] {
            let calls = Arc::new(AtomicU64::new(0));
            let service = service(calls.clone());
            let before = Instant::now();
            let mut tasks = tokio::task::JoinSet::new();
            for index in 0..concurrency {
                let service = service.clone();
                tasks.spawn(async move {
                    let started = Instant::now();
                    let result = service
                        .connect(&format!("creator{index}"), "anonymous", "anonymous", 1)
                        .await;
                    (started.elapsed().as_nanos(), result.is_ok())
                });
            }
            let mut samples = Vec::new();
            let mut accepted = 0;
            while let Some(result) = tasks.join_next().await {
                let (duration, ok) = result.unwrap();
                samples.push(duration);
                accepted += usize::from(ok);
            }
            samples.sort_unstable();
            assert!(service.flights.lock().unwrap().is_empty());
            assert_eq!(
                service.discovery_slots.available_permits(),
                service.config.max_concurrent_discovery
            );
            assert_eq!(
                service.signing_slots.available_permits(),
                service.config.max_concurrent_signs
            );
            println!("concurrency={concurrency} accepted={accepted} rejected={} elapsed_ns={} request_ns_p50={} request_ns_p95={} request_ns_p99={} discovery_calls={}",
                concurrency-accepted, before.elapsed().as_nanos(), samples[concurrency/2], samples[concurrency*95/100], samples[concurrency*99/100], calls.load(Ordering::Relaxed));
        }
    }

    #[test]
    fn normalization_accepts_both_public_spellings() {
        assert_eq!(normalize_unique_id(" creator ").unwrap(), "creator");
        assert_eq!(normalize_unique_id("@creator").unwrap(), "creator");
        assert!(normalize_unique_id("https://tiktok.com/@creator").is_err());
        assert!(normalize_unique_id("@creator/name").is_err());
    }

    #[tokio::test]
    async fn concurrent_same_creator_requests_single_flight_discovery() {
        let calls = Arc::new(AtomicU64::new(0));
        let service = service(Arc::clone(&calls));
        let mut tasks = Vec::new();
        for _ in 0..32 {
            let service = Arc::clone(&service);
            tasks.push(tokio::spawn(async move {
                service
                    .connect("creator", "anonymous", "anonymous", 1)
                    .await
                    .unwrap()
            }));
        }
        for task in tasks {
            let response = task.await.unwrap();
            assert_eq!(response.status, ConnectStatus::Live);
        }
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }

    #[tokio::test]
    async fn caller_selected_resolver_is_used_for_discovery() {
        let default_calls = Arc::new(AtomicU64::new(0));
        let event_calls = Arc::new(AtomicU64::new(0));
        let service = ConnectService::new(
            Arc::new(MockResolver {
                calls: default_calls.clone(),
                result: RoomResolution::Live {
                    room_id: "7300".into(),
                    status: 2,
                    nickname: "Creator".into(),
                },
            }),
            Arc::new(MockSigner),
            AppConfig::default(),
        );
        let event_resolver = Arc::new(MockResolver {
            calls: event_calls.clone(),
            result: RoomResolution::Live {
                room_id: "7400".into(),
                status: 2,
                nickname: "Creator".into(),
            },
        });

        let direct = service
            .connect("creator", "anonymous", "anonymous", 1)
            .await
            .unwrap();
        assert_eq!(direct.room_id.as_deref(), Some("7300"));
        assert_eq!(default_calls.load(Ordering::Relaxed), 1);

        let response = service
            .connect_with_resolver(
                "creator",
                "anonymous",
                "anonymous",
                1,
                event_resolver.clone(),
            )
            .await
            .unwrap();
        assert_eq!(response.room_id.as_deref(), Some("7400"));
        assert_eq!(event_calls.load(Ordering::Relaxed), 1);

        let response = service
            .connect_with_resolver("creator", "anonymous", "anonymous", 1, event_resolver)
            .await
            .unwrap();
        assert_eq!(response.room_id.as_deref(), Some("7400"));
        let direct = service
            .connect("creator", "anonymous", "anonymous", 1)
            .await
            .unwrap();
        assert_eq!(direct.room_id.as_deref(), Some("7300"));
        assert_eq!(default_calls.load(Ordering::Relaxed), 1);
        assert_eq!(event_calls.load(Ordering::Relaxed), 1);
    }

    #[tokio::test]
    async fn offline_is_a_success_response() {
        let calls = Arc::new(AtomicU64::new(0));
        let service = ConnectService::new(
            Arc::new(MockResolver {
                calls,
                result: RoomResolution::Offline {
                    room_id: Some("7300".into()),
                    status: 4,
                    nickname: "Creator".into(),
                },
            }),
            Arc::new(MockSigner),
            AppConfig::default(),
        );
        let response = service
            .connect("creator", "anonymous", "anonymous", 1)
            .await
            .unwrap();
        assert_eq!(response.status, ConnectStatus::Offline);
        assert!(response.connection.is_none());
    }
}
