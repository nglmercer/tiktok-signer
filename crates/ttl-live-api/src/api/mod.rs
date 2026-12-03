//! HTTP routes for the connection-ticket contract.

mod connect;
mod engagement;
mod relay;
mod snapshot;

pub use connect::{connect, healthz, metrics, readyz};
pub use relay::live;

use std::sync::Arc;

use axum::body::Body;
use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, Method, Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;

use crate::service::ConnectService;

pub fn router(service: Arc<ConnectService>) -> Router {
    Router::new()
        .route("/v1/connect", post(connect))
        .route("/v1/snapshot", post(snapshot::snapshot))
        .route("/v1/live", get(live))
        .route("/v1/engagement", post(engagement::engagement))
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/metrics", get(metrics))
        .layer(middleware::from_fn_with_state(
            service.clone(),
            browser_origin,
        ))
        .with_state(service)
}

/// Browser requests (including WebSocket upgrades) must come from an explicitly
/// trusted origin. CORS alone would not prevent requests from reaching the service.
async fn browser_origin(
    State(service): State<Arc<ConnectService>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let mut origins = request.headers().get_all(header::ORIGIN).iter();
    let origin = origins.next().cloned();
    if origins.next().is_some() {
        return StatusCode::FORBIDDEN.into_response();
    }
    if let Some(value) = &origin {
        let allowed = value.to_str().ok().is_some_and(|value| {
            (value.starts_with("https://") || value.starts_with("http://"))
                && service
                    .config
                    .allowed_origins
                    .iter()
                    .any(|allowed| allowed == value)
        });
        if !allowed {
            return StatusCode::FORBIDDEN.into_response();
        }
    }

    let mut response = if request.method() == Method::OPTIONS {
        if origin.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(request).await
    };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
        .headers_mut()
        .append(header::VARY, HeaderValue::from_static("Origin"));
    if let Some(origin) = origin {
        allow_headers(response.headers_mut(), origin);
    }
    response
}

fn allow_headers(headers: &mut HeaderMap, origin: HeaderValue) {
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, OPTIONS"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("authorization, content-type, x-request-id"),
    );
    headers.insert(
        header::ACCESS_CONTROL_MAX_AGE,
        HeaderValue::from_static("600"),
    );
}
