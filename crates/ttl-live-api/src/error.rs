//! Public error contract for the broker.

use axum::http::StatusCode;
use serde::Serialize;

use crate::service::{ResolveFailure, SignFailure};

/// The JSON object nested under the public `error` key.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ApiErrorBody {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ApiErrorEnvelope {
    pub error: ApiErrorBody,
}

/// Internal error variants retain enough information to map upstream behavior without putting
/// implementation details into the response body.
#[derive(Debug, Clone, thiserror::Error)]
pub enum ApiError {
    #[error("uniqueId must be a valid TikTok username")]
    InvalidUniqueId,
    #[error("TikTok user could not be resolved")]
    UserNotFound,
    #[error("authentication is required")]
    AuthenticationRequired,
    #[error("API key is invalid")]
    InvalidApiKey,
    #[error("relay token is invalid or expired")]
    InvalidRelayToken,
    #[error("too many connection requests")]
    RateLimited {
        message: String,
        retry_after_ms: u64,
    },
    #[error("discovery failed: {0}")]
    DiscoveryFailed(String),
    #[error("TikTok refused the request: {0}")]
    TikTokRefused(String),
    #[error("TikTok session is missing, expired, or insufficient")]
    SessionExpired,
    #[error("TikTok requires an interactive verification challenge")]
    ChallengeRequired,
    #[error("signer is unavailable: {0}")]
    SignerUnavailable(String),
    #[error("signing failed: {0}")]
    SignFailed(String),
    #[error("internal server error")]
    Internal(String),
}

impl ApiError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidUniqueId => "INVALID_UNIQUE_ID",
            Self::UserNotFound => "USER_NOT_FOUND",
            Self::AuthenticationRequired => "AUTHENTICATION_REQUIRED",
            Self::InvalidApiKey => "INVALID_API_KEY",
            Self::InvalidRelayToken => "INVALID_RELAY_TOKEN",
            Self::RateLimited { .. } => "RATE_LIMITED",
            Self::DiscoveryFailed(_) => "DISCOVERY_FAILED",
            Self::TikTokRefused(_) => "TIKTOK_REFUSED",
            Self::SessionExpired => "SESSION_EXPIRED",
            Self::ChallengeRequired => "CHALLENGE_REQUIRED",
            Self::SignerUnavailable(_) => "SIGNER_UNAVAILABLE",
            Self::SignFailed(_) => "SIGN_FAILED",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }

    pub fn status(&self) -> StatusCode {
        match self {
            Self::InvalidUniqueId => StatusCode::BAD_REQUEST,
            Self::UserNotFound => StatusCode::NOT_FOUND,
            Self::AuthenticationRequired | Self::InvalidApiKey | Self::InvalidRelayToken => {
                StatusCode::UNAUTHORIZED
            }
            Self::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
            Self::DiscoveryFailed(_) => StatusCode::BAD_GATEWAY,
            Self::TikTokRefused(_) | Self::SessionExpired | Self::ChallengeRequired => {
                StatusCode::BAD_GATEWAY
            }
            Self::SignerUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::SignFailed(_) => StatusCode::BAD_GATEWAY,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn retryable(&self) -> bool {
        match self {
            Self::RateLimited { .. }
            | Self::DiscoveryFailed(_)
            | Self::SignerUnavailable(_)
            | Self::SignFailed(_) => true,
            Self::InvalidUniqueId
            | Self::UserNotFound
            | Self::AuthenticationRequired
            | Self::InvalidApiKey
            | Self::InvalidRelayToken
            | Self::TikTokRefused(_)
            | Self::SessionExpired
            | Self::ChallengeRequired
            | Self::Internal(_) => false,
        }
    }

    pub fn retry_after_ms(&self) -> Option<u64> {
        match self {
            Self::RateLimited { retry_after_ms, .. } => Some(*retry_after_ms),
            _ => None,
        }
    }

    pub fn body(&self) -> ApiErrorEnvelope {
        ApiErrorEnvelope {
            error: ApiErrorBody {
                code: self.code().into(),
                message: self.message(),
                retryable: self.retryable(),
                retry_after_ms: self.retry_after_ms(),
            },
        }
    }

    fn message(&self) -> String {
        match self {
            Self::RateLimited { message, .. } => message.clone(),
            // Upstream error strings can contain response bodies, cookies or signed URLs.
            Self::DiscoveryFailed(_) => "TikTok discovery failed".into(),
            Self::TikTokRefused(_) => "TikTok refused the request".into(),
            Self::SessionExpired => "TikTok session is missing, expired, or insufficient".into(),
            Self::ChallengeRequired => "TikTok requires interactive verification".into(),
            Self::SignerUnavailable(_) => "Signing service unavailable".into(),
            Self::SignFailed(_) => "Signing failed".into(),
            _ => self.to_string(),
        }
    }
}

/// Classify only refusal signals observed in this repository. `2483` ("Please login your
/// account first") appears in the live-search tests, and `20003` ("User doesn't login") is
/// documented by the transport probes. Verification is classified from explicit challenge text,
/// never from invented numeric constants; every other code remains an unknown TikTok refusal.
pub(crate) fn is_session_expired_refusal(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("status_code=2483")
        || lower.contains("status_code=20003")
        || lower.contains("please login your account first")
        || lower.contains("user doesn't login")
}

fn classify_refusal(message: String) -> ApiError {
    let lower = message.to_ascii_lowercase();
    if is_session_expired_refusal(&lower) {
        return ApiError::SessionExpired;
    }
    if lower.contains("captcha")
        || lower.contains("prove you are human")
        || lower.contains("verification required")
    {
        return ApiError::ChallengeRequired;
    }
    ApiError::TikTokRefused(message)
}

impl From<ResolveFailure> for ApiError {
    fn from(error: ResolveFailure) -> Self {
        match error {
            ResolveFailure::Capacity => Self::RateLimited {
                message: "Discovery capacity is currently full".into(),
                retry_after_ms: 500,
            },
            ResolveFailure::Timeout => Self::DiscoveryFailed("TikTok discovery timed out".into()),
            ResolveFailure::NotFound(_) => Self::UserNotFound,
            ResolveFailure::Status {
                status: 429,
                message: _,
            } => Self::RateLimited {
                message: "TikTok discovery is rate limited".into(),
                retry_after_ms: 1_500,
            },
            ResolveFailure::Status { status, message }
                if status == 401 || status == 403 || status == 412 =>
            {
                Self::TikTokRefused(format!("HTTP {status}: {message}"))
            }
            ResolveFailure::Status { status, message } => {
                Self::DiscoveryFailed(format!("HTTP {status}: {message}"))
            }
            ResolveFailure::Transport(message) => Self::DiscoveryFailed(message),
            ResolveFailure::Decode(message) => Self::DiscoveryFailed(message),
            ResolveFailure::Refused(message) => classify_refusal(message),
        }
    }
}

impl From<SignFailure> for ApiError {
    fn from(error: SignFailure) -> Self {
        match error {
            SignFailure::Refused(message) => classify_refusal(message),
            SignFailure::Unavailable(message) => Self::SignerUnavailable(message),
            SignFailure::Failed(message) => Self::SignFailed(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limit_error_has_the_documented_shape() {
        let error = ApiError::RateLimited {
            message: "Signing capacity is currently full".into(),
            retry_after_ms: 500,
        };
        assert_eq!(error.code(), "RATE_LIMITED");
        assert_eq!(error.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(error.retryable());
        assert_eq!(error.body().error.retry_after_ms, Some(500));
    }

    #[test]
    fn upstream_errors_do_not_disclose_secret_details() {
        for error in [
            ApiError::DiscoveryFailed("secret-data".into()),
            ApiError::TikTokRefused("secret-data".into()),
            ApiError::SignerUnavailable("secret-data".into()),
            ApiError::SignFailed("secret-data".into()),
        ] {
            assert!(!error.body().error.message.contains("secret-data"));
        }
    }

    #[test]
    fn invalid_input_is_not_retryable() {
        let error = ApiError::InvalidUniqueId;
        assert_eq!(error.code(), "INVALID_UNIQUE_ID");
        assert!(!error.retryable());
    }

    #[test]
    fn observed_login_refusals_are_session_errors_and_challenges_are_typed() {
        assert!(matches!(
            classify_refusal(
                "TikTok refused the request (status_code=20003): User doesn't login".into()
            ),
            ApiError::SessionExpired
        ));
        assert!(matches!(
            classify_refusal(
                "TikTok refused the request (status_code=2483): Please login your account first"
                    .into()
            ),
            ApiError::SessionExpired
        ));
        assert!(matches!(
            classify_refusal("captcha verification required".into()),
            ApiError::ChallengeRequired
        ));
        assert!(matches!(
            classify_refusal(
                "TikTok refused the request (status_code=10011): Request params error".into()
            ),
            ApiError::TikTokRefused(_)
        ));
    }
}
