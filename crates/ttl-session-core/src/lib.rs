//! Host-agnostic TikTok session and read-only API contracts.
//!
//! The core intentionally contains no browser, cookie harvesting, password,
//! CAPTCHA-solving, publishing, or account-action logic. Hosts provide the
//! browser/session capability; clients consume normalized data and typed errors.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionState {
    Guest,
    Authenticated,
    LoginRequired,
    ChallengeRequired,
    SessionExpired,
    UnsupportedHost,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionStatus {
    pub id: String,
    pub state: SessionState,
    pub username: Option<String>,
    pub challenge_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommentAuthor {
    pub unique_id: Option<String>,
    pub nickname: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PublicComment {
    pub id: Option<String>,
    pub text: String,
    pub create_time: Option<i64>,
    pub digg_count: Option<i64>,
    pub reply_count: Option<i64>,
    pub author: CommentAuthor,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommentPage {
    pub video_id: String,
    pub comments: Vec<PublicComment>,
    pub cursor: Option<i64>,
    pub has_more: bool,
    pub total: Option<i64>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostFetchResult {
    pub status: u16,
    pub body: String,
}

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionError {
    #[error("login required")]
    LoginRequired,
    #[error("challenge required")]
    ChallengeRequired,
    #[error("session expired")]
    SessionExpired,
    #[error("host unsupported: {0}")]
    UnsupportedHost(String),
    #[error("host failure: {0}")]
    HostFailure(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("unexpected response")]
    InvalidResponse,
    #[error("rate limited")]
    RateLimited,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionErrorResponse {
    pub error: String,
    pub message: String,
    pub challenge_url: Option<String>,
}

impl SessionError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::LoginRequired => "LOGIN_REQUIRED",
            Self::ChallengeRequired => "CHALLENGE_REQUIRED",
            Self::SessionExpired => "SESSION_EXPIRED",
            Self::UnsupportedHost(_) => "UNSUPPORTED_HOST",
            Self::HostFailure(_) => "HOST_FAILURE",
            Self::InvalidInput(_) => "INVALID_INPUT",
            Self::InvalidResponse => "INVALID_RESPONSE",
            Self::RateLimited => "RATE_LIMITED",
        }
    }
}

impl From<&SessionError> for SessionErrorResponse {
    fn from(error: &SessionError) -> Self {
        Self {
            error: error.code().to_string(),
            message: error.to_string(),
            challenge_url: matches!(error, SessionError::ChallengeRequired)
                .then(|| "https://www.tiktok.com/".to_string()),
        }
    }
}

pub fn error_from_code(code: &str, message: String) -> SessionError {
    match code {
        "LOGIN_REQUIRED" => SessionError::LoginRequired,
        "CHALLENGE_REQUIRED" => SessionError::ChallengeRequired,
        "SESSION_EXPIRED" => SessionError::SessionExpired,
        "UNSUPPORTED_HOST" => SessionError::UnsupportedHost(message),
        "HOST_FAILURE" => SessionError::HostFailure(message),
        "INVALID_INPUT" => SessionError::InvalidInput(message),
        "RATE_LIMITED" => SessionError::RateLimited,
        _ => SessionError::InvalidResponse,
    }
}

/// Public read-only capability exposed by any host implementation.
///
/// Implementations may be backed by a local WebView, a remote daemon, a
/// browser extension, or another controlled browser context. Arbitrary script
/// evaluation is deliberately not part of the public contract: hosts expose
/// normalized read operations rather than a generic JavaScript execution API.
#[async_trait::async_trait]
pub trait TikTokHost: Send + Sync {
    async fn session_state(&self) -> Result<SessionStatus, SessionError>;

    /// Start the manual login/challenge flow owned by the host. The host must
    /// never ask client applications for a TikTok password.
    async fn show_login_or_challenge(&self) -> Result<SessionStatus, SessionError>;

    async fn read_comments(
        &self,
        video: &str,
        cursor: i64,
        max: usize,
    ) -> Result<CommentPage, SessionError>;

    async fn close(&self) -> Result<(), SessionError>;
}

fn json_boolish(value: Option<&serde_json::Value>) -> bool {
    match value {
        Some(serde_json::Value::Bool(value)) => *value,
        Some(serde_json::Value::Number(value)) => value.as_i64().is_some_and(|value| value != 0),
        _ => false,
    }
}

/// Parse one raw `/api/comment/list/` JSON body into normalized public data.
pub fn parse_comment_page(
    video_id: &str,
    body: &str,
    max: usize,
) -> Result<CommentPage, SessionError> {
    if body.trim().is_empty() {
        return Err(SessionError::ChallengeRequired);
    }
    if body[..body.len().min(500)]
        .to_ascii_lowercase()
        .contains("captcha")
    {
        return Err(SessionError::ChallengeRequired);
    }
    let value: serde_json::Value =
        serde_json::from_str(body).map_err(|_| SessionError::InvalidResponse)?;
    if value
        .get("status_code")
        .and_then(|v| v.as_i64())
        .is_some_and(|v| v != 0)
    {
        return Err(SessionError::InvalidResponse);
    }
    let mut comments = Vec::new();
    let mut returned_count = 0usize;
    if let Some(items) = value.get("comments").and_then(|v| v.as_array()) {
        returned_count = items.len();
        for item in items.iter().take(max) {
            let user = item.get("user").cloned().unwrap_or_default();
            comments.push(PublicComment {
                id: item
                    .get("cid")
                    .and_then(|v| v.as_str())
                    .map(ToString::to_string),
                text: item
                    .get("text")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                create_time: item.get("create_time").and_then(|v| v.as_i64()),
                digg_count: item.get("digg_count").and_then(|v| v.as_i64()),
                reply_count: item.get("reply_comment_total").and_then(|v| v.as_i64()),
                author: CommentAuthor {
                    unique_id: user
                        .get("unique_id")
                        .and_then(|v| v.as_str())
                        .map(ToString::to_string),
                    nickname: user
                        .get("nickname")
                        .and_then(|v| v.as_str())
                        .map(ToString::to_string),
                },
            });
        }
    }
    let has_more = json_boolish(value.get("has_more"));
    let truncated = has_more || returned_count > max;
    Ok(CommentPage {
        video_id: video_id.to_string(),
        comments,
        cursor: value.get("cursor").and_then(|v| v.as_i64()),
        has_more,
        total: value.get("total").and_then(|v| v.as_i64()),
        truncated,
    })
}

pub fn validate_video_id(video_id: &str) -> Result<(), SessionError> {
    if !video_id.is_empty() && video_id.len() <= 32 && video_id.chars().all(|c| c.is_ascii_digit())
    {
        Ok(())
    } else {
        Err(SessionError::InvalidInput(
            "video id must be decimal digits".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_comment_page_without_user_private_fields() {
        let body = serde_json::json!({
            "status_code": 0, "total": 2, "cursor": 20, "has_more": 1,
            "comments": [{
                "cid":"1","text":"hello","create_time":1,"digg_count":2,"reply_comment_total":3,
                "user":{"unique_id":"u","nickname":"n","avatar_thumb":{"url_list":["a"]}}
            }]
        })
        .to_string();
        let page = parse_comment_page("123", &body, 20).unwrap();
        assert_eq!(page.comments.len(), 1);
        assert_eq!(page.comments[0].author.unique_id.as_deref(), Some("u"));
        assert!(!body.contains("sessionid"));
        assert!(page.truncated);
    }

    #[test]
    fn empty_body_is_challenge() {
        assert_eq!(
            parse_comment_page("123", "", 20).unwrap_err(),
            SessionError::ChallengeRequired
        );
    }
}
