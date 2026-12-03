use axum::body::{to_bytes, Body};
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use std::sync::Arc;

use crate::error::ApiError;
use crate::service::{normalize_unique_id, ConnectService, SnapshotResponse};

use super::connect::error_response;

const MAX_SNAPSHOT_BODY_BYTES: usize = 16 * 1024;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SnapshotRequest {
    pub unique_id: String,
}

pub async fn snapshot(
    State(service): State<Arc<ConnectService>>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let request_id = service.next_request_id();
    let customer_id = match service.authenticate(headers.get(header::AUTHORIZATION)) {
        Ok(customer_id) => customer_id,
        Err(error) => return error_response(error, request_id),
    };
    let body = match to_bytes(body, MAX_SNAPSHOT_BODY_BYTES).await {
        Ok(body) => body,
        Err(_) => return error_response(ApiError::InvalidUniqueId, request_id),
    };
    let request: SnapshotRequest = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(_) => return error_response(ApiError::InvalidUniqueId, request_id),
    };
    let unique_id = match normalize_unique_id(&request.unique_id) {
        Ok(unique_id) => unique_id,
        Err(error) => return error_response(error, request_id),
    };
    if let Err(error) = service.check_rate_limit(&customer_id, &unique_id).await {
        return error_response(error, request_id);
    }
    let _request_slot = match service.try_request_slot() {
        Ok(slot) => slot,
        Err(error) => return error_response(error, request_id),
    };

    match service.snapshot(&unique_id, request_id).await {
        Ok(response) => json_response(response, request_id),
        Err(error) => error_response(error, request_id),
    }
}

fn json_response(response: SnapshotResponse, request_id: u64) -> Response {
    let mut response = (StatusCode::OK, Json(response)).into_response();
    if let Ok(value) = header::HeaderValue::from_str(&request_id.to_string()) {
        response.headers_mut().insert("x-request-id", value);
    }
    response
}
