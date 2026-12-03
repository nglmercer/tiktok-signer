//! API-key authentication and local request quotas.

mod limits;

pub use limits::{ApiKeyStore, AuthenticatedIdentity, RateDecision, RateLimiter};

mod relays;
pub(crate) use relays::RelayLimits;
