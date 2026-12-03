//! Minimal public-room engagement stream. Credentials and raw messages never leave the broker.
use super::connect::error_response;
use crate::{normalize_unique_id, ApiError, ConnectService, ConnectStatus};
use axum::{
    body::{to_bytes, Body},
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use std::{sync::Arc, time::Duration};
use ttl_live_events::{decode_batch_with_mode, DecodeMode, LiveEvent};
use ttl_live_ws::{ConnectConfig, LiveConnection};
use ttl_sign_core::CookieJar;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    unique_id: String,
    room_id: String,
}
#[derive(Serialize, Debug, PartialEq, Eq)]
struct Count {
    room_id: String,
    msg_id: String,
    timestamp: u64,
    metric: &'static str,
    count: u64,
    group_id: Option<String>,
}

fn counts(payload: &[u8], room: u64) -> Result<Vec<Count>, ()> {
    if payload.len() > 1024 * 1024 {
        return Err(());
    }
    let batch = decode_batch_with_mode(payload, DecodeMode::Full).map_err(|_| ())?;
    let mut result = Vec::new();
    for row in batch.events {
        if row.is_history || row.truncated {
            continue;
        }
        let Some(common) = row
            .schema
            .as_ref()
            .and_then(|schema| schema.message("common"))
        else {
            continue;
        };
        if common.truncated || common.warning {
            continue;
        }
        let Some(actual) = common.number("room_id") else {
            continue;
        };
        if actual != room {
            return Err(());
        }
        let Some(msg) = common.number("msg_id").filter(|id| *id > 0) else {
            continue;
        };
        if row.msg_id != 0 && msg != row.msg_id {
            continue;
        }
        let Some(timestamp) = common.number("create_time").filter(|time| *time > 0) else {
            continue;
        };
        let (metric, count, group_id) = match row.event {
            Some(LiveEvent::Like(like)) => ("likes", like.count, None),
            Some(LiveEvent::Chat(_)) => ("comments", 1, None),
            Some(LiveEvent::Gift(gift)) if gift.group_id == 0 => {
                ("gifts", gift.repeat_count.max(1), None)
            }
            Some(LiveEvent::Gift(gift)) if gift.repeat_end && gift.group_id > 0 => (
                "gifts",
                gift.repeat_count.max(1),
                Some(gift.group_id.to_string()),
            ),
            Some(LiveEvent::Social(social)) if social.action == 1 => ("follows", 1, None),
            Some(LiveEvent::Social(social)) if social.action == 3 => ("shares", 1, None),
            _ => continue,
        };
        if count == 0 || count > 1_000_000_000 {
            continue;
        }
        result.push(Count {
            room_id: room.to_string(),
            msg_id: msg.to_string(),
            timestamp,
            metric,
            count,
            group_id,
        });
    }
    Ok(result)
}

pub async fn engagement(
    State(service): State<Arc<ConnectService>>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let rid = service.next_request_id();
    // The event endpoint is opt-in and may never dial outside the configured proxy.
    let proxy = match std::env::var("TTL_EVENT_PROXY") {
        Ok(proxy) if !proxy.is_empty() => proxy,
        _ => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };
    // Do not allow anonymous callers, even with the broker bound to loopback.
    if service.config.api_keys.is_empty() {
        return error_response(ApiError::AuthenticationRequired, rid);
    }
    let identity = match service.authenticate_identity(headers.get(header::AUTHORIZATION)) {
        Ok(identity) => identity,
        Err(error) => return error_response(error, rid),
    };
    let customer = identity.customer_id.clone();
    let input = match to_bytes(body, 1024)
        .await
        .ok()
        .and_then(|b| serde_json::from_slice::<Input>(&b).ok())
    {
        Some(input) => input,
        None => return StatusCode::BAD_REQUEST.into_response(),
    };
    let handle = match normalize_unique_id(&input.unique_id) {
        Ok(v) => v,
        Err(e) => return error_response(e, rid),
    };
    let room = match input.room_id.parse::<u64>() {
        Ok(v) if v > 0 && v.to_string() == input.room_id => v,
        _ => return StatusCode::BAD_REQUEST.into_response(),
    };
    if let Err(error) = service.check_rate_limit(&customer, &handle).await {
        return error_response(error, rid);
    }
    let lease = match service.relay_limits.acquire(&customer) {
        Ok(v) => v,
        Err(e) => return error_response(e, rid),
    };
    let request_slot = match service.try_request_slot() {
        Ok(v) => v,
        Err(e) => return error_response(e, rid),
    };
    let Some(resolver) = service.event_resolver.clone() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let ticket = match service
        .connect_with_resolver(&handle, &customer, &identity.key_fingerprint, rid, resolver)
        .await
    {
        Ok(v) => v,
        Err(e) => return error_response(e, rid),
    };
    if ticket.status != ConnectStatus::Live
        || ticket.room_id.as_deref() != Some(input.room_id.as_str())
    {
        return StatusCode::CONFLICT.into_response();
    }
    let Some(desc) = ticket.connection else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    let cookies = CookieJar::parse(&desc.cookies);
    let mut connection = match tokio::time::timeout(
        Duration::from_secs(15),
        LiveConnection::open_uri_through_proxy(
            &desc.url,
            &cookies,
            &desc.user_agent,
            &ConnectConfig::default(),
            &proxy,
        ),
    )
    .await
    {
        Ok(Ok(connection)) => connection,
        Ok(Err(
            ttl_live_ws::WsError::Blocked200(_) | ttl_live_ws::WsError::HttpStatus(401 | 403 | 429),
        )) => return StatusCode::FORBIDDEN.into_response(),
        _ => return StatusCode::BAD_GATEWAY.into_response(),
    };
    drop(request_slot);
    // Confirm the first batch before opening the HTTP response. All raw payloads are dropped.
    let first = match tokio::time::timeout(Duration::from_secs(30), connection.next_message()).await
    {
        Ok(Some(Ok(message))) => match counts(&message.payload, room) {
            Ok(c) => c,
            Err(_) => return StatusCode::BAD_GATEWAY.into_response(),
        },
        _ => return StatusCode::BAD_GATEWAY.into_response(),
    };
    let stream = futures_util::stream::unfold(
        (connection, lease, Some(first)),
        move |(mut conn, lease, first)| async move {
            let batch = if let Some(first) = first {
                first
            } else {
                let message = tokio::time::timeout(Duration::from_secs(45), conn.next_message())
                    .await
                    .ok()??
                    .ok()?;
                counts(&message.payload, room).ok()?
            };
            let mut json = serde_json::to_vec(&batch).ok()?;
            if json.len() > 1024 * 1024 {
                return None;
            }
            json.push(b'\n');
            Some((Ok::<_, std::convert::Infallible>(json), (conn, lease, None)))
        },
    );
    let mut response = Body::from_stream(stream).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        "application/x-ndjson".parse().unwrap(),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use ttl_sign_core::proto::Writer;
    fn message(room: u64, id: u64, history: bool) -> Vec<u8> {
        let mut common = Writer::new();
        common
            .u64_field(2, id)
            .u64_field(3, room)
            .u64_field(4, 1_800_000_000);
        let mut event = Writer::new();
        event.bytes_field(1, &common.finish());
        let mut msg = Writer::new();
        msg.str_field(1, "WebcastChatMessage")
            .bytes_field(2, &event.finish())
            .u64_field(3, id)
            .bool_field(6, history);
        let mut batch = Writer::new();
        batch.bytes_field(1, &msg.finish());
        batch.finish()
    }
    #[test]
    fn verified_room_only_no_history() {
        let rows = counts(&message(123, 456, false), 123).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].metric, "comments");
        assert_eq!(rows[0].msg_id, "456");
        assert!(counts(&message(123, 456, true), 123).unwrap().is_empty());
        assert!(counts(&message(321, 456, false), 123).is_err());
    }
}
