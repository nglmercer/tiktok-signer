use std::collections::HashMap;
use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use tower::ServiceExt;
use ttl_live_api::service::{
    ConnectionSigner, ResolveFailure, RoomResolution, RoomResolver, ServiceFuture, SignFailure,
    SignedConnection,
};
use ttl_live_api::{router, AppConfig, ConnectService};
use ttl_sign_core::ClientIdentity;

struct Resolver {
    value: RoomResolution,
}

impl RoomResolver for Resolver {
    fn resolve(
        &self,
        _unique_id: String,
    ) -> ServiceFuture<'_, Result<RoomResolution, ResolveFailure>> {
        let value = self.value.clone();
        Box::pin(async move { Ok(value) })
    }
}

struct ExplodingResolver;

impl RoomResolver for ExplodingResolver {
    fn resolve(
        &self,
        _unique_id: String,
    ) -> ServiceFuture<'_, Result<RoomResolution, ResolveFailure>> {
        panic!("relay validation must run before room discovery")
    }
}

struct Signer;

impl ConnectionSigner for Signer {
    fn sign_room(
        &self,
        room_id: String,
    ) -> ServiceFuture<'_, Result<SignedConnection, SignFailure>> {
        Box::pin(async move {
            Ok(SignedConnection {
                url: format!("wss://webcast-ws.tiktok.com/webcast/im/ws_proxy/ws_reuse_supplement/?room_id={room_id}&X-Gnarly=fixture"),
                cookies: "ttwid=fixture".into(),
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

async fn request(
    app: axum::Router,
    method: &str,
    uri: &str,
    body: &str,
) -> axum::response::Response {
    app.oneshot(
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_owned()))
            .unwrap(),
    )
    .await
    .unwrap()
}

fn live_service() -> Arc<ConnectService> {
    live_service_with_origins(Vec::new())
}

fn live_service_with_origins(allowed_origins: Vec<String>) -> Arc<ConnectService> {
    let config = AppConfig {
        allowed_origins,
        connect_requests_per_minute: 10_000,
        unique_creators_per_minute: 10_000,
        ..AppConfig::default()
    };
    ConnectService::new(
        Arc::new(Resolver {
            value: RoomResolution::Live {
                room_id: "7300".into(),
                status: 2,
                nickname: "Creator".into(),
            },
        }),
        Arc::new(Signer),
        config,
    )
}

fn upgrade_guard_service() -> Arc<ConnectService> {
    let config = AppConfig {
        connect_requests_per_minute: 10_000,
        unique_creators_per_minute: 10_000,
        ..AppConfig::default()
    };
    ConnectService::new(Arc::new(ExplodingResolver), Arc::new(Signer), config)
}

fn offline_service() -> Arc<ConnectService> {
    let config = AppConfig {
        connect_requests_per_minute: 10_000,
        unique_creators_per_minute: 10_000,
        ..AppConfig::default()
    };
    ConnectService::new(
        Arc::new(Resolver {
            value: RoomResolution::Offline {
                room_id: None,
                status: 0,
                nickname: String::new(),
            },
        }),
        Arc::new(Signer),
        config,
    )
}

async fn get(app: axum::Router, uri: &str) -> axum::response::Response {
    app.oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn relay_without_upgrade_is_rejected_before_lookup_or_signing() {
    let response = get(router(upgrade_guard_service()), "/v1/live?uniqueId=creator").await;
    assert_eq!(response.status(), StatusCode::UPGRADE_REQUIRED);
    assert_eq!(
        response
            .headers()
            .get("upgrade")
            .and_then(|v| v.to_str().ok()),
        Some("websocket")
    );
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["error"]["code"], "UPGRADE_REQUIRED");
}

async fn websocket_get(app: axum::Router, uri: &str) -> axum::response::Response {
    app.oneshot(
        Request::builder()
            .uri(uri.to_owned())
            .header("connection", "upgrade")
            .header("upgrade", "websocket")
            .header("sec-websocket-version", "13")
            .header("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ==")
            .body(Body::empty())
            .unwrap(),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn relay_rejects_invalid_unique_ids_with_the_common_error_shape() {
    let response = websocket_get(router(live_service()), "/v1/live?uniqueId=@@nope").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["error"]["code"], "INVALID_UNIQUE_ID");
}

#[tokio::test]
async fn relay_live_without_upgrade_headers_demands_an_upgrade() {
    let response = get(router(live_service()), "/v1/live?uniqueId=creator").await;
    assert_eq!(response.status(), StatusCode::UPGRADE_REQUIRED);
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["error"]["code"], "UPGRADE_REQUIRED");
}

#[tokio::test]
async fn live_contract_accepts_only_unique_id_and_returns_descriptor() {
    let response = request(
        router(live_service()),
        "POST",
        "/v1/connect",
        r#"{"uniqueId":"@creator"}"#,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["uniqueId"], "creator");
    assert_eq!(body["roomId"], "7300");
    assert_eq!(body["status"], "live");
    assert!(body["connection"]["url"]
        .as_str()
        .unwrap()
        .starts_with("wss://"));
    assert!(body["relayToken"].as_str().unwrap().starts_with("rt1."));
}

#[tokio::test]
async fn relay_rejects_invalid_relay_tokens_before_lookup_or_signing() {
    let response = websocket_get(
        router(upgrade_guard_service()),
        "/v1/live?uniqueId=creator&relayToken=invalid",
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["error"]["code"], "INVALID_RELAY_TOKEN");
}

#[tokio::test]
async fn browser_requests_are_denied_by_default_including_upgrade() {
    for (method, uri) in [
        ("OPTIONS", "/v1/connect"),
        ("POST", "/v1/connect"),
        ("GET", "/v1/live?uniqueId=creator"),
    ] {
        let response = router(live_service())
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("origin", "https://untrusted.example")
                    .body(Body::from(r#"{"uniqueId":"creator"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(!response
            .headers()
            .contains_key("access-control-allow-origin"));
    }
}

#[tokio::test]
async fn explicit_origin_allowlist_is_exact() {
    let app = router(live_service_with_origins(vec![
        "http://localhost:3000".into()
    ]));
    for method in ["OPTIONS", "POST"] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri("/v1/connect")
                    .header("origin", "http://localhost:3000")
                    .body(Body::from(r#"{"uniqueId":"creator"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            if method == "OPTIONS" {
                StatusCode::NO_CONTENT
            } else {
                StatusCode::OK
            }
        );
        assert_eq!(
            response
                .headers()
                .get("access-control-allow-origin")
                .unwrap(),
            "http://localhost:3000"
        );
        assert_eq!(response.headers().get("cache-control").unwrap(), "no-store");
    }
    for origin in [
        "http://localhost:3001",
        "http://localhost:3000.evil",
        "null",
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/live?uniqueId=creator")
                    .header("origin", origin)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn non_browser_requests_do_not_receive_wildcard_cors() {
    let response = request(
        router(live_service()),
        "POST",
        "/v1/connect",
        r#"{"uniqueId":"creator"}"#,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(!response
        .headers()
        .contains_key("access-control-allow-origin"));
    assert_eq!(response.headers().get("cache-control").unwrap(), "no-store");
}

#[tokio::test]
async fn extra_public_inputs_are_rejected_with_the_common_error_shape() {
    let response = request(
        router(live_service()),
        "POST",
        "/v1/connect",
        r#"{"uniqueId":"creator","roomId":"7300"}"#,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["error"]["code"], "INVALID_UNIQUE_ID");
    assert_eq!(body["error"]["retryable"], false);
}

#[tokio::test]
async fn oversized_bodies_are_rejected_without_buffering_an_unbounded_request() {
    let response = request(
        router(live_service()),
        "POST",
        "/v1/connect",
        &format!("{{\"uniqueId\":\"{}\"}}", "a".repeat(20_000)),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["error"]["code"], "INVALID_UNIQUE_ID");
}

#[tokio::test]
async fn configured_api_keys_are_enforced_and_retry_after_is_serialized() {
    let config = AppConfig {
        api_keys: HashMap::from([(String::from("secret"), String::from("acme"))]),
        connect_requests_per_minute: 1,
        unique_creators_per_minute: 10,
        ..AppConfig::default()
    };
    let service = ConnectService::new(
        Arc::new(Resolver {
            value: RoomResolution::Offline {
                room_id: None,
                status: 0,
                nickname: String::new(),
            },
        }),
        Arc::new(Signer),
        config,
    );
    let app = router(service);
    let missing = request(
        app.clone(),
        "POST",
        "/v1/connect",
        r#"{"uniqueId":"creator"}"#,
    )
    .await;
    assert_eq!(missing.status(), StatusCode::UNAUTHORIZED);

    let first = Request::builder()
        .method("POST")
        .uri("/v1/connect")
        .header("authorization", "Bearer secret")
        .body(Body::from(r#"{"uniqueId":"creator"}"#))
        .unwrap();
    let first = app.clone().oneshot(first).await.unwrap();
    assert_eq!(first.status(), StatusCode::OK);
    let second = Request::builder()
        .method("POST")
        .uri("/v1/connect")
        .header("authorization", "Bearer secret")
        .body(Body::from(r#"{"uniqueId":"creator2"}"#))
        .unwrap();
    let second = app.oneshot(second).await.unwrap();
    assert_eq!(second.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(second.headers().get("retry-after").is_some());
}

#[tokio::test]
async fn relay_error_paths_release_lifetime_leases() {
    use std::sync::atomic::Ordering;
    for service in [offline_service(), live_service()] {
        for _ in 0..10 {
            let _ = get(router(service.clone()), "/v1/live?uniqueId=creator").await;
            assert_eq!(
                service
                    .metrics()
                    .active_live_connections
                    .load(Ordering::Relaxed),
                0
            );
        }
    }
}

struct LocalSigner(String);
impl ConnectionSigner for LocalSigner {
    fn sign_room(&self, _: String) -> ServiceFuture<'_, Result<SignedConnection, SignFailure>> {
        Box::pin(async move {
            Ok(SignedConnection {
                url: self.0.clone(),
                cookies: "ttwid=fixture".into(),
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

#[tokio::test]
async fn active_relay_limit_is_held_until_close_and_idle_cleanup() {
    use futures_util::StreamExt;
    use std::sync::atomic::Ordering;
    use std::time::Duration;
    let upstream = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_url = format!("ws://{}/", upstream.local_addr().unwrap());
    let upstream_task = tokio::spawn(async move {
        let (stream, _) = upstream.accept().await.unwrap();
        let mut socket = tokio_tungstenite::accept_async(stream).await.unwrap();
        while socket.next().await.is_some() {}
    });
    let service = ConnectService::new(
        Arc::new(Resolver {
            value: RoomResolution::Live {
                room_id: "7300".into(),
                status: 2,
                nickname: "fixture".into(),
            },
        }),
        Arc::new(LocalSigner(upstream_url)),
        AppConfig {
            max_active_relays: 1,
            relay_idle_timeout: Duration::from_millis(250),
            connect_requests_per_minute: 1000,
            ..AppConfig::default()
        },
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!(
        "ws://{}/v1/live?uniqueId=creator",
        listener.local_addr().unwrap()
    );
    let app = router(service.clone());
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let ticket = service
        .connect("creator", "anonymous", "anonymous", 999)
        .await
        .unwrap();
    let relay_token = ticket.relay_token.expect("live tickets issue relay tokens");
    let url = format!("{url}&relayToken={relay_token}");
    let (mut browser, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    assert_eq!(
        service
            .metrics()
            .active_live_connections
            .load(Ordering::Relaxed),
        1
    );
    let error = tokio_tungstenite::connect_async(&url).await.unwrap_err();
    match error {
        tokio_tungstenite::tungstenite::Error::Http(response) => {
            assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS)
        }
        other => panic!("expected capacity response: {other}"),
    }
    // No messages on either leg: idle timeout drops both sockets and the lease.
    let _ = tokio::time::timeout(Duration::from_secs(2), browser.next())
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        while service
            .metrics()
            .active_live_connections
            .load(Ordering::Relaxed)
            != 0
        {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(
        service
            .metrics()
            .live_connection_rejections_total
            .load(Ordering::Relaxed),
        1
    );
    tokio::time::timeout(Duration::from_secs(2), upstream_task)
        .await
        .unwrap()
        .unwrap();
    server.abort();
    let _ = server.await;
}
