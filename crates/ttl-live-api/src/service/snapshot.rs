use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::sync::OnceCell;

use ttl_live_discovery::DiscoveryError;
use ttl_sign_core::room::Gift;

use crate::error::ApiError;

use super::resolver::{ResolveFailure, SnapshotProvider};
use super::{ConnectService, ConnectStatus, RoomResolution};

const GIFT_CACHE_TTL: Duration = Duration::from_secs(10 * 60);
const GIFT_CACHE_CAPACITY: usize = 8;

type GiftFlight = Arc<OnceCell<Result<Arc<Vec<Gift>>, ResolveFailure>>>;

struct GiftEntry {
    gifts: Arc<Vec<Gift>>,
    expires: Instant,
}

#[derive(Default)]
pub(crate) struct SnapshotStore {
    gifts: Mutex<HashMap<String, GiftEntry>>,
    flights: Mutex<HashMap<String, GiftFlight>>,
}

struct GiftFlightLease<'a> {
    flights: &'a Mutex<HashMap<String, GiftFlight>>,
    key: &'a str,
    flight: GiftFlight,
}

impl Drop for GiftFlightLease<'_> {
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

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotResponse {
    pub version: u8,
    pub unique_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
    pub status: ConnectStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_info: Option<ttl_sign_core::room::RoomInfo>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_gifts"
    )]
    pub gifts: Option<Arc<Vec<Gift>>>,
}

impl SnapshotResponse {
    fn offline(unique_id: String, room_id: Option<String>) -> Self {
        Self {
            version: 1,
            unique_id,
            room_id,
            status: ConnectStatus::Offline,
            room_info: None,
            gifts: None,
        }
    }
}

impl ConnectService {
    /// Resolve the current room and return its initial metadata plus the room's gift table.
    /// Unlike `/v1/connect`, this deliberately performs unsigned discovery reads and does not
    /// spend signer CPU. The multi-megabyte gift table is cached per room for a longer TTL than
    /// the volatile live/offline lookup.
    pub async fn snapshot(
        &self,
        unique_id: &str,
        request_id: u64,
    ) -> Result<SnapshotResponse, ApiError> {
        let unique_id = super::normalize_unique_id(unique_id)?;
        let resolution = self
            .resolve(&unique_id, &unique_id, request_id, self.resolver.clone())
            .await?;
        let RoomResolution::Live { room_id, .. } = resolution else {
            return match resolution {
                RoomResolution::Offline { room_id, .. } => {
                    Ok(SnapshotResponse::offline(unique_id, room_id))
                }
                RoomResolution::NotFound => Err(ApiError::UserNotFound),
                RoomResolution::Live { .. } => unreachable!(),
            };
        };

        let provider = self
            .snapshot_provider
            .clone()
            .ok_or_else(|| ApiError::Internal("snapshot discovery is not configured".into()))?;
        let room_info = {
            let _slot = self
                .discovery_slots
                .clone()
                .try_acquire_owned()
                .map_err(|_| ApiError::from(ResolveFailure::Capacity))?;
            match tokio::time::timeout(
                self.config.request_timeout,
                provider.room_info(room_id.clone()),
            )
            .await
            {
                Ok(Ok(info)) => info,
                Ok(Err(error)) if room_finished(&error) => {
                    return Ok(SnapshotResponse::offline(unique_id, Some(room_id)));
                }
                Ok(Err(error)) => return Err(snapshot_failure(error).into()),
                Err(_) => return Err(ResolveFailure::Timeout.into()),
            }
        };
        if !room_info.is_live() {
            return Ok(SnapshotResponse::offline(unique_id, Some(room_id)));
        }
        let gifts = self.gift_table(provider, &room_id).await?;
        Ok(SnapshotResponse {
            version: 1,
            unique_id,
            room_id: Some(room_id),
            status: ConnectStatus::Live,
            room_info: Some(room_info),
            gifts: Some(gifts),
        })
    }

    async fn gift_table(
        &self,
        provider: Arc<dyn SnapshotProvider>,
        room_id: &str,
    ) -> Result<Arc<Vec<Gift>>, ApiError> {
        if let Some(gifts) = self.snapshot_store.cached_gifts(room_id) {
            return Ok(gifts);
        }
        let lease = GiftFlightLease {
            flights: &self.snapshot_store.flights,
            key: room_id,
            flight: {
                let mut flights = self
                    .snapshot_store
                    .flights
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if !flights.contains_key(room_id)
                    && flights.len() >= self.config.max_concurrent_requests
                {
                    return Err(ResolveFailure::Capacity.into());
                }
                flights
                    .entry(room_id.to_owned())
                    .or_insert_with(|| Arc::new(OnceCell::new()))
                    .clone()
            },
        };
        lease
            .flight
            .get_or_init(|| async {
                if let Some(gifts) = self.snapshot_store.cached_gifts(room_id) {
                    return Ok(gifts);
                }
                let _slot = self
                    .discovery_slots
                    .clone()
                    .try_acquire_owned()
                    .map_err(|_| ResolveFailure::Capacity)?;
                let result = match tokio::time::timeout(
                    self.config.request_timeout,
                    provider.gift_list(room_id.to_owned()),
                )
                .await
                {
                    Ok(Ok(gifts)) => {
                        self.snapshot_store.put_gifts(room_id, gifts.clone());
                        Ok(gifts)
                    }
                    Ok(Err(error)) => Err(snapshot_failure(error)),
                    Err(_) => Err(ResolveFailure::Timeout),
                };
                result
            })
            .await
            .clone()
            .map_err(Into::into)
    }
}

impl SnapshotStore {
    fn cached_gifts(&self, room_id: &str) -> Option<Arc<Vec<Gift>>> {
        let mut entries = self.gifts.lock().unwrap_or_else(|e| e.into_inner());
        let entry = entries.get(room_id)?;
        if entry.expires <= Instant::now() {
            entries.remove(room_id);
            return None;
        }
        Some(entry.gifts.clone())
    }

    fn put_gifts(&self, room_id: &str, gifts: Arc<Vec<Gift>>) {
        let mut entries = self.gifts.lock().unwrap_or_else(|e| e.into_inner());
        entries.retain(|_, entry| entry.expires > Instant::now());
        if entries.len() >= GIFT_CACHE_CAPACITY && !entries.contains_key(room_id) {
            if let Some(key) = entries.keys().next().cloned() {
                entries.remove(&key);
            }
        }
        entries.insert(
            room_id.to_owned(),
            GiftEntry {
                gifts,
                expires: Instant::now() + GIFT_CACHE_TTL,
            },
        );
    }
}

fn room_finished(error: &DiscoveryError) -> bool {
    matches!(
        error,
        DiscoveryError::Refused(message) if message.to_ascii_lowercase().contains("room has finished")
    )
}

fn snapshot_failure(error: DiscoveryError) -> ResolveFailure {
    match error {
        DiscoveryError::Status { status } => ResolveFailure::Status {
            status,
            message: "snapshot discovery failed".into(),
        },
        DiscoveryError::Transport(message) => ResolveFailure::Transport(message),
        DiscoveryError::Decode(message) => ResolveFailure::Decode(message),
        DiscoveryError::UserNotFound(message) => ResolveFailure::NotFound(message),
        DiscoveryError::NoRoom(_) => ResolveFailure::NotFound("room is offline".into()),
        DiscoveryError::TooLarge(limit) => {
            ResolveFailure::Decode(format!("response exceeded the {limit} byte limit"))
        }
        DiscoveryError::Signer(message) => ResolveFailure::Transport(message),
        DiscoveryError::Refused(message) => ResolveFailure::Refused(message),
        DiscoveryError::EmptyResponse => {
            ResolveFailure::Transport("endpoint accepted the request but returned nothing".into())
        }
    }
}

fn serialize_gifts<S>(gifts: &Option<Arc<Vec<Gift>>>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    match gifts {
        Some(gifts) => gifts.as_slice().serialize(serializer),
        None => serializer.serialize_none(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    use ttl_live_discovery::DiscoveryError;
    use ttl_sign_core::{ClientIdentity, RoomInfo};

    use crate::config::AppConfig;
    use crate::metrics::Metrics;
    use crate::service::signer::{ConnectionSigner, SignFailure, SignedConnection};
    use crate::service::{ConnectService, RoomResolver, ServiceFuture};

    struct StaticResolver;
    impl RoomResolver for StaticResolver {
        fn resolve(&self, _: String) -> ServiceFuture<'_, Result<RoomResolution, ResolveFailure>> {
            Box::pin(async {
                Ok(RoomResolution::Live {
                    room_id: "7300".into(),
                    status: 2,
                    nickname: "Creator".into(),
                })
            })
        }
    }

    struct StaticSigner;
    impl ConnectionSigner for StaticSigner {
        fn sign_room(&self, _: String) -> ServiceFuture<'_, Result<SignedConnection, SignFailure>> {
            Box::pin(async { unreachable!("snapshots do not sign") })
        }
        fn ready(&self) -> bool {
            true
        }
        fn identity(&self) -> ClientIdentity {
            ClientIdentity::new("fixture-agent")
        }
    }

    struct StaticSnapshots {
        room_info_calls: AtomicU64,
        gift_calls: AtomicU64,
    }

    impl SnapshotProvider for StaticSnapshots {
        fn room_info(
            &self,
            room_id: String,
        ) -> ServiceFuture<'_, Result<RoomInfo, DiscoveryError>> {
            Box::pin(async move {
                self.room_info_calls.fetch_add(1, Ordering::Relaxed);
                Ok(RoomInfo {
                    room_id,
                    title: "Live".into(),
                    status: 2,
                    ..RoomInfo::default()
                })
            })
        }

        fn gift_list(
            &self,
            _: String,
        ) -> ServiceFuture<'_, Result<Arc<Vec<Gift>>, DiscoveryError>> {
            Box::pin(async {
                self.gift_calls.fetch_add(1, Ordering::Relaxed);
                Ok(Arc::new(vec![Gift {
                    id: 42,
                    name: "Rose".into(),
                    diamond_count: 1,
                    ..Gift::default()
                }]))
            })
        }
    }

    fn service(provider: Arc<StaticSnapshots>) -> Arc<ConnectService> {
        ConnectService::with_metrics_and_event_resolver(
            Arc::new(StaticResolver),
            Arc::new(StaticSigner),
            AppConfig::default(),
            Arc::new(Metrics::default()),
            None,
            Some(provider),
        )
    }

    #[tokio::test]
    async fn snapshot_returns_room_state_and_caches_gift_table() {
        let provider = Arc::new(StaticSnapshots {
            room_info_calls: AtomicU64::new(0),
            gift_calls: AtomicU64::new(0),
        });
        let service = service(provider.clone());

        let first = service.snapshot("creator", 1).await.unwrap();
        let second = service.snapshot("creator", 2).await.unwrap();

        assert_eq!(first.status, ConnectStatus::Live);
        assert_eq!(
            first.room_info.as_ref().map(|info| info.title.as_str()),
            Some("Live")
        );
        assert_eq!(first.gifts.as_ref().map(|gifts| gifts.len()), Some(1));
        assert_eq!(second.gifts.as_ref().map(|gifts| gifts.len()), Some(1));
        assert_eq!(provider.room_info_calls.load(Ordering::Relaxed), 2);
        assert_eq!(provider.gift_calls.load(Ordering::Relaxed), 1);
    }
}
