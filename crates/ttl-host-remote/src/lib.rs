//! Client adapter for a remote `ttl-sessiond`.
//!
//! This crate lets applications use the same `TikTokHost` contract whether
//! the browser-backed session is local or hosted on another machine. It never
//! receives cookies, passwords, signatures, or arbitrary script execution.

use async_trait::async_trait;
use reqwest::{Client, RequestBuilder, Response, StatusCode};
use ttl_session_core::{
    error_from_code, CommentPage, SessionError, SessionErrorResponse, SessionStatus, TikTokHost,
};

#[derive(Clone)]
pub struct RemoteTikTokHost {
    client: Client,
    base_url: String,
    session_id: String,
    token: Option<String>,
}

impl RemoteTikTokHost {
    /// Create a new session on a remote daemon.
    pub async fn create(
        base_url: impl AsRef<str>,
        token: Option<String>,
    ) -> Result<Self, SessionError> {
        let client = new_client();
        let base_url = normalize_base_url(base_url.as_ref())?;
        let request = client.post(format!("{base_url}/sessions"));
        let response = authorize(request, token.as_deref())
            .send()
            .await
            .map_err(network_error)?;
        if !response.status().is_success() {
            return Err(decode_error(response).await);
        }
        let status: SessionStatus = response
            .json()
            .await
            .map_err(|_| SessionError::InvalidResponse)?;
        Ok(Self {
            client,
            base_url,
            session_id: status.id,
            token,
        })
    }

    /// Attach to an existing remote session id.
    pub fn attach(
        base_url: impl AsRef<str>,
        session_id: impl Into<String>,
        token: Option<String>,
    ) -> Result<Self, SessionError> {
        Ok(Self {
            client: new_client(),
            base_url: normalize_base_url(base_url.as_ref())?,
            session_id: session_id.into(),
            token,
        })
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    fn session_url(&self, suffix: &str) -> String {
        format!("{}/sessions/{}/{}", self.base_url, self.session_id, suffix)
    }

    fn request(&self, builder: RequestBuilder) -> RequestBuilder {
        authorize(builder, self.token.as_deref())
    }
}

#[async_trait]
impl TikTokHost for RemoteTikTokHost {
    async fn session_state(&self) -> Result<SessionStatus, SessionError> {
        let response = self
            .request(self.client.get(self.session_url("status")))
            .send()
            .await
            .map_err(network_error)?;
        if !response.status().is_success() {
            return Err(decode_error(response).await);
        }
        response
            .json()
            .await
            .map_err(|_| SessionError::InvalidResponse)
    }

    async fn show_login_or_challenge(&self) -> Result<SessionStatus, SessionError> {
        let response = self
            .request(self.client.post(self.session_url("login")))
            .send()
            .await
            .map_err(network_error)?;
        if !response.status().is_success() {
            return Err(decode_error(response).await);
        }
        response
            .json()
            .await
            .map_err(|_| SessionError::InvalidResponse)
    }

    async fn read_comments(
        &self,
        video: &str,
        cursor: i64,
        max: usize,
    ) -> Result<CommentPage, SessionError> {
        let mut url = url::Url::parse(&self.session_url("comments"))
            .map_err(|_| SessionError::InvalidInput("invalid remote URL".into()))?;
        url.query_pairs_mut()
            .append_pair("video", video)
            .append_pair("cursor", &cursor.to_string())
            .append_pair("max", &max.to_string());
        let response = self
            .request(self.client.get(url))
            .send()
            .await
            .map_err(network_error)?;
        if !response.status().is_success() {
            return Err(decode_error(response).await);
        }
        response
            .json()
            .await
            .map_err(|_| SessionError::InvalidResponse)
    }

    async fn close(&self) -> Result<(), SessionError> {
        let url = format!("{}/sessions/{}", self.base_url, self.session_id);
        let response = self
            .request(self.client.delete(url))
            .send()
            .await
            .map_err(network_error)?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(decode_error(response).await)
        }
    }
}

fn new_client() -> Client {
    let _ = rustls::crypto::ring::default_provider().install_default();
    Client::new()
}

fn normalize_base_url(value: &str) -> Result<String, SessionError> {
    let trimmed = value.trim_end_matches('/');
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Ok(trimmed.to_string())
    } else {
        Err(SessionError::InvalidInput(
            "remote base URL must use http:// or https://".into(),
        ))
    }
}

fn authorize(request: RequestBuilder, token: Option<&str>) -> RequestBuilder {
    if let Some(token) = token {
        request.bearer_auth(token)
    } else {
        request
    }
}

fn network_error(error: reqwest::Error) -> SessionError {
    SessionError::HostFailure(format!("remote daemon unavailable: {error}"))
}

async fn decode_error(response: Response) -> SessionError {
    let status = response.status();
    if status == StatusCode::TOO_MANY_REQUESTS {
        return SessionError::RateLimited;
    }
    let body = response.text().await.unwrap_or_default();
    if let Ok(error) = serde_json::from_str::<SessionErrorResponse>(&body) {
        return error_from_code(&error.error, error.message);
    }
    if status == StatusCode::NOT_FOUND {
        return SessionError::SessionExpired;
    }
    SessionError::HostFailure(format!("remote daemon returned HTTP {status}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_base_url() {
        assert_eq!(
            normalize_base_url("http://127.0.0.1:8788/").unwrap(),
            "http://127.0.0.1:8788"
        );
        assert!(normalize_base_url("127.0.0.1:8788").is_err());
    }

    #[test]
    fn attach_preserves_session_id() {
        let host = RemoteTikTokHost::attach("http://localhost:8788", "s_test", None).unwrap();
        assert_eq!(host.session_id(), "s_test");
    }
}
