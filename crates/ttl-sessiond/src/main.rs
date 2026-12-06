//! `ttl-sessiond`: language/framework-agnostic session API.
//!
//! The daemon never exposes cookies, passwords, signatures, or signed URLs.
//! Browser work is delegated to an isolated host executable (initially
//! `ttl-host-wry`). Interactive login/challenge resolution remains manual.

use std::{
    collections::HashMap,
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex as StdMutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{header, Request, StatusCode},
    middleware,
    response::IntoResponse,
    response::Response,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use ttl_session_core::{
    parse_comment_page, validate_video_id, CommentPage, HostFetchResult, SessionError,
    SessionState, SessionStatus,
};

#[derive(Clone)]
struct AppState {
    data_dir: PathBuf,
    host_bin: String,
    sessions: Arc<StdMutex<HashMap<String, Arc<SessionRecord>>>>,
    auth_token: Option<String>,
}

struct SessionRecord {
    status: StdMutex<SessionStatus>,
    host_lock: Mutex<()>,
    login_child: StdMutex<Option<std::process::Child>>,
}

impl SessionRecord {
    fn new(id: String) -> Self {
        Self {
            status: StdMutex::new(SessionStatus {
                id,
                state: SessionState::Guest,
                username: None,
                challenge_url: None,
            }),
            host_lock: Mutex::new(()),
            login_child: StdMutex::new(None),
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    message: String,
    challenge_url: Option<String>,
}

fn error_response(status: StatusCode, err: &SessionError) -> (StatusCode, Json<ErrorBody>) {
    let challenge_url = matches!(err, SessionError::ChallengeRequired)
        .then(|| "https://www.tiktok.com/".to_string());
    (
        status,
        Json(ErrorBody {
            error: err.code().to_string(),
            message: err.to_string(),
            challenge_url,
        }),
    )
}

fn new_session_id() -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!(
        "s_{nanos:x}_{:x}",
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )
}

fn data_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("TTL_SESSIOND_DATA") {
        return PathBuf::from(path);
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(path).join("ttl-sessiond");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/share/ttl-sessiond");
    }
    PathBuf::from(".ttl-sessiond")
}

fn session_profile_dir(state: &AppState, id: &str) -> PathBuf {
    state.data_dir.join("profiles").join(id)
}

fn get_session(state: &AppState, id: &str) -> Result<Arc<SessionRecord>, SessionError> {
    state
        .sessions
        .lock()
        .map_err(|_| SessionError::HostFailure("session registry poisoned".into()))?
        .get(id)
        .cloned()
        .ok_or_else(|| SessionError::InvalidInput("unknown session id".into()))
}

async fn create_session(State(state): State<AppState>) -> impl IntoResponse {
    let id = new_session_id();
    if let Some(record) = state
        .sessions
        .lock()
        .expect("session registry mutex")
        .get(&id)
        .cloned()
    {
        if let Some(mut child) = record.login_child.lock().expect("login child mutex").take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    let profile = session_profile_dir(&state, &id);
    if let Err(err) = std::fs::create_dir_all(&profile) {
        return error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            &SessionError::HostFailure(format!("cannot create session profile: {err}")),
        )
        .into_response();
    }
    let record = Arc::new(SessionRecord::new(id.clone()));
    state
        .sessions
        .lock()
        .expect("session registry mutex")
        .insert(id, record.clone());
    let status = record.status.lock().expect("session status mutex").clone();
    (StatusCode::CREATED, Json(status)).into_response()
}

#[derive(Debug, Deserialize)]
struct StatusQuery {
    refresh: Option<bool>,
}

async fn session_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<StatusQuery>,
) -> impl IntoResponse {
    let record = match get_session(&state, &id) {
        Ok(record) => record,
        Err(err) => return error_response(StatusCode::NOT_FOUND, &err).into_response(),
    };
    if query.refresh == Some(true) {
        if let Err(err) = refresh_session_status(&state, &record).await {
            return error_response(StatusCode::BAD_GATEWAY, &err).into_response();
        }
    }
    let status = record.status.lock().expect("session status mutex").clone();
    (StatusCode::OK, Json(status)).into_response()
}

async fn run_host(args: &[String], host_bin: &str) -> Result<std::process::Output, SessionError> {
    let mut command = tokio::process::Command::new(host_bin);
    command.args(args).kill_on_drop(true);
    tokio::time::timeout(Duration::from_secs(25), command.output())
        .await
        .map_err(|_| SessionError::HostFailure("browser host timed out".into()))?
        .map_err(|e| SessionError::HostFailure(format!("cannot run host: {e}")))
}

async fn refresh_session_status(
    state: &AppState,
    record: &Arc<SessionRecord>,
) -> Result<(), SessionError> {
    let id = record.status.lock().expect("status").id.clone();
    let _guard = record.host_lock.lock().await;
    let output = run_host(
        &[
            "status".to_string(),
            session_profile_dir(state, &id)
                .to_string_lossy()
                .into_owned(),
        ],
        &state.host_bin,
    )
    .await?;
    if !output.status.success() {
        return Err(SessionError::HostFailure(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }
    let host: HostFetchResult =
        serde_json::from_slice(&output.stdout).map_err(|_| SessionError::InvalidResponse)?;
    let body: serde_json::Value = serde_json::from_str(&host.body).unwrap_or_default();
    let mut status = record.status.lock().expect("status");
    if body.get("message").and_then(|v| v.as_str()) == Some("success") {
        let data = body.get("data").cloned().unwrap_or_default();
        status.state = SessionState::Authenticated;
        status.username = data
            .get("username")
            .and_then(|v| v.as_str())
            .or_else(|| data.get("screen_name").and_then(|v| v.as_str()))
            .map(ToString::to_string);
    } else {
        status.state = SessionState::LoginRequired;
        status.username = None;
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
struct LoginQuery {
    method: Option<String>,
}

async fn start_login(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<LoginQuery>,
) -> impl IntoResponse {
    let record = match get_session(&state, &id) {
        Ok(record) => record,
        Err(err) => return error_response(StatusCode::NOT_FOUND, &err).into_response(),
    };
    if let Some(record) = state
        .sessions
        .lock()
        .expect("session registry mutex")
        .get(&id)
        .cloned()
    {
        if let Some(mut child) = record.login_child.lock().expect("login child mutex").take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    let method = query.method.unwrap_or_else(|| "email".to_string());
    if !matches!(
        method.as_str(),
        "email" | "phone" | "google" | "facebook" | "qr" | "apple"
    ) {
        return error_response(
            StatusCode::BAD_REQUEST,
            &SessionError::InvalidInput("unsupported login method".into()),
        )
        .into_response();
    }
    let profile = session_profile_dir(&state, &id);
    match std::process::Command::new(&state.host_bin)
        .arg("login")
        .arg(profile)
        .arg(method)
        .spawn()
    {
        Ok(child) => {
            *record.login_child.lock().expect("login child mutex") = Some(child);
            {
                let mut status = record.status.lock().expect("status");
                status.state = SessionState::LoginRequired;
            }
            let status = record.status.lock().expect("status").clone();
            (StatusCode::ACCEPTED, Json(status)).into_response()
        }
        Err(err) => error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            &SessionError::HostFailure(format!("cannot start login host: {err}")),
        )
        .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct ChallengeQuery {
    url: Option<String>,
}

fn valid_tiktok_url(value: &str) -> bool {
    url::Url::parse(value)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .is_some_and(|host| host == "www.tiktok.com" || host == "tiktok.com")
}

async fn start_challenge(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<ChallengeQuery>,
) -> impl IntoResponse {
    let record = match get_session(&state, &id) {
        Ok(record) => record,
        Err(err) => return error_response(StatusCode::NOT_FOUND, &err).into_response(),
    };
    let verification_url = query
        .url
        .unwrap_or_else(|| "https://www.tiktok.com/".to_string());
    if !valid_tiktok_url(&verification_url) {
        return error_response(
            StatusCode::BAD_REQUEST,
            &SessionError::InvalidInput("challenge url must be on tiktok.com".into()),
        )
        .into_response();
    }
    let profile = session_profile_dir(&state, &id);
    match std::process::Command::new(&state.host_bin)
        .arg("verify")
        .arg(profile)
        .arg(&verification_url)
        .spawn()
    {
        Ok(child) => {
            {
                *record.login_child.lock().expect("login child mutex") = Some(child);
                let mut status = record.status.lock().expect("status");
                status.state = SessionState::ChallengeRequired;
                status.challenge_url = Some(verification_url);
            }
            let status = record.status.lock().expect("status").clone();
            (StatusCode::ACCEPTED, Json(status)).into_response()
        }
        Err(err) => error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            &SessionError::HostFailure(format!("cannot start verification host: {err}")),
        )
        .into_response(),
    }
}

async fn delete_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let existed = state
        .sessions
        .lock()
        .expect("session registry mutex")
        .remove(&id)
        .is_some();
    if !existed {
        return error_response(
            StatusCode::NOT_FOUND,
            &SessionError::InvalidInput("unknown session id".into()),
        )
        .into_response();
    }
    if let Some(record) = state
        .sessions
        .lock()
        .expect("session registry mutex")
        .get(&id)
        .cloned()
    {
        if let Some(mut child) = record.login_child.lock().expect("login child mutex").take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    let profile = session_profile_dir(&state, &id);
    if profile.exists() {
        let _ = std::fs::remove_dir_all(profile);
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Debug, Deserialize)]
struct CommentsQuery {
    video: String,
    handle: Option<String>,
    cursor: Option<i64>,
    max: Option<usize>,
}

fn parse_video_input(input: &str) -> Result<(String, Option<String>), SessionError> {
    if input.chars().all(|c| c.is_ascii_digit()) {
        validate_video_id(input)?;
        return Ok((input.to_string(), None));
    }
    let url = url::Url::parse(input)
        .map_err(|_| SessionError::InvalidInput("video must be an id or TikTok URL".into()))?;
    if !url
        .host_str()
        .is_some_and(|host| host == "tiktok.com" || host.ends_with(".tiktok.com"))
    {
        return Err(SessionError::InvalidInput("not a TikTok URL".into()));
    }
    let parts: Vec<&str> = url.path_segments().map(|v| v.collect()).unwrap_or_default();
    let pos = parts
        .iter()
        .position(|part| *part == "video")
        .ok_or_else(|| {
            SessionError::InvalidInput("TikTok URL does not contain /video/<id>".into())
        })?;
    let id = parts.get(pos + 1).ok_or_else(|| {
        SessionError::InvalidInput("TikTok URL does not contain /video/<id>".into())
    })?;
    validate_video_id(id)?;
    let handle = parts
        .first()
        .and_then(|part| part.strip_prefix('@'))
        .map(ToString::to_string);
    Ok((id.to_string(), handle))
}

async fn comments(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<CommentsQuery>,
) -> impl IntoResponse {
    let record = match get_session(&state, &id) {
        Ok(record) => record,
        Err(err) => return error_response(StatusCode::NOT_FOUND, &err).into_response(),
    };
    let (video_id, parsed_handle) = match parse_video_input(&query.video) {
        Ok(parsed) => parsed,
        Err(err) => return error_response(StatusCode::BAD_REQUEST, &err).into_response(),
    };
    let max = query.max.unwrap_or(20).clamp(1, 100);
    let cursor = query.cursor.unwrap_or(0).max(0);
    let handle = query
        .handle
        .or(parsed_handle)
        .unwrap_or_else(|| "tiktok".into());
    if let Some(record) = state
        .sessions
        .lock()
        .expect("session registry mutex")
        .get(&id)
        .cloned()
    {
        if let Some(mut child) = record.login_child.lock().expect("login child mutex").take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    let profile = session_profile_dir(&state, &id);
    let output = {
        let _guard = record.host_lock.lock().await;
        run_host(
            &[
                "comments".to_string(),
                profile.to_string_lossy().into_owned(),
                video_id.clone(),
                handle,
                cursor.to_string(),
            ],
            &state.host_bin,
        )
        .await
    };
    let output = match output {
        Ok(output) => output,
        Err(err) => return error_response(StatusCode::SERVICE_UNAVAILABLE, &err).into_response(),
    };
    if !output.status.success() {
        return error_response(
            StatusCode::BAD_GATEWAY,
            &SessionError::HostFailure(String::from_utf8_lossy(&output.stderr).trim().to_string()),
        )
        .into_response();
    }
    let host: HostFetchResult = match serde_json::from_slice(&output.stdout) {
        Ok(result) => result,
        Err(_) => {
            return error_response(StatusCode::BAD_GATEWAY, &SessionError::InvalidResponse)
                .into_response()
        }
    };
    match parse_comment_page(&video_id, &host.body, max) {
        Ok(page) => (StatusCode::OK, Json::<CommentPage>(page)).into_response(),
        Err(SessionError::ChallengeRequired) => {
            error_response(StatusCode::CONFLICT, &SessionError::ChallengeRequired).into_response()
        }
        Err(err) => error_response(StatusCode::BAD_GATEWAY, &err).into_response(),
    }
}

async fn healthz() -> impl IntoResponse {
    Json(serde_json::json!({"ok": true}))
}

/// Optional bearer-token guard. Localhost remains convenient without a token,
/// but non-loopback listeners must configure `TTL_SESSIOND_TOKEN`.
async fn bearer_auth(
    State(state): State<AppState>,
    request: Request<Body>,
    next: middleware::Next,
) -> Response {
    if request.uri().path() == "/healthz" {
        return next.run(request).await;
    }
    if let Some(expected) = &state.auth_token {
        let expected_header = format!("Bearer {expected}");
        let valid = request
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value == expected_header);
        if !valid {
            return StatusCode::UNAUTHORIZED.into_response();
        }
    }
    next.run(request).await
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/sessions", post(create_session))
        .route("/sessions/{id}/status", get(session_status))
        .route("/sessions/{id}/login", post(start_login))
        .route("/sessions/{id}/challenge", post(start_challenge))
        .route("/sessions/{id}/comments", get(comments))
        .route("/sessions/{id}", delete(delete_session))
        .layer(middleware::from_fn_with_state(state.clone(), bearer_auth))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let state = AppState {
        data_dir: data_dir(),
        host_bin: std::env::var("TTL_HOST_WRY").unwrap_or_else(|_| "ttl-host-wry".into()),
        sessions: Arc::new(StdMutex::new(HashMap::new())),
        auth_token: std::env::var("TTL_SESSIOND_TOKEN").ok(),
    };
    let bind = std::env::var("TTL_SESSIOND_BIND").unwrap_or_else(|_| "127.0.0.1:8788".into());
    let addr: SocketAddr = bind.parse().expect("TTL_SESSIOND_BIND must be host:port");
    if !addr.ip().is_loopback() && state.auth_token.is_none() {
        panic!("non-loopback TTL_SESSIOND_BIND requires TTL_SESSIOND_TOKEN");
    }
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind ttl-sessiond");
    tracing::info!(%addr, host = %state.host_bin, "ttl-sessiond listening");
    axum::serve(listener, router(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("serve ttl-sessiond");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn test_state() -> AppState {
        let dir = std::env::temp_dir().join(format!(
            "ttl-sessiond-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        AppState {
            data_dir: dir,
            host_bin: "/bin/false".into(),
            sessions: Arc::new(StdMutex::new(HashMap::new())),
            auth_token: None,
        }
    }

    #[tokio::test]
    async fn create_and_read_session() {
        let app = router(test_state());
        let response = app
            .clone()
            .oneshot(Request::post("/sessions").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let created: SessionStatus = serde_json::from_slice(&bytes).unwrap();
        let response = app
            .oneshot(
                Request::get(format!("/sessions/{}/status", created.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[test]
    fn parses_tiktok_video_url() {
        let (id, handle) =
            parse_video_input("https://www.tiktok.com/@user.name/video/123456").unwrap();
        assert_eq!(id, "123456");
        assert_eq!(handle.as_deref(), Some("user.name"));
        assert!(parse_video_input("https://example.com/@u/video/123").is_err());
    }
}
