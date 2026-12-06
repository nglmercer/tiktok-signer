//! Minimal example CLI for driving `ttl-sessiond` without handwritten curl commands.
//!
//! This uses the daemon's opaque session lease id. It does not accept or expose
//! TikTok's sensitive `sessionid` cookie.

use ttl_host_remote::RemoteTikTokHost;
use ttl_session_core::TikTokHost;

fn base_url() -> String {
    std::env::var("TTL_SESSIOND_URL").unwrap_or_else(|_| "http://127.0.0.1:8788".into())
}

fn token() -> Option<String> {
    std::env::var("TTL_SESSIOND_TOKEN")
        .ok()
        .filter(|v| !v.is_empty())
}

fn attach(session_id: &str) -> Result<RemoteTikTokHost, ttl_session_core::SessionError> {
    RemoteTikTokHost::attach(base_url(), session_id, token())
}

fn print_json<T: serde::Serialize>(value: &T) {
    println!("{}", serde_json::to_string_pretty(value).expect("json"));
}

fn usage() -> ! {
    eprintln!("usage:");
    eprintln!("  session_cli create");
    eprintln!("  session_cli login <session-id> [email|phone|google|facebook|qr|apple]");
    eprintln!("  session_cli status <session-id> [--refresh]");
    eprintln!("  session_cli comments <session-id> <video-id-or-url> [handle] [cursor] [max]");
    eprintln!("  session_cli delete <session-id>");
    eprintln!();
    eprintln!("env: TTL_SESSIOND_URL=http://127.0.0.1:8788 TTL_SESSIOND_TOKEN=optional");
    std::process::exit(2)
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = run(args).await;
    if let Err(error) = result {
        let body = ttl_session_core::SessionErrorResponse::from(&error);
        print_json(&body);
        std::process::exit(1);
    }
}

async fn run(args: Vec<String>) -> Result<(), ttl_session_core::SessionError> {
    match args.first().map(String::as_str) {
        Some("create") => {
            let host = RemoteTikTokHost::create(base_url(), token()).await?;
            print_json(&host.session_state().await?);
        }
        Some("login") => {
            let id = args.get(1).ok_or_else(|| {
                ttl_session_core::SessionError::InvalidInput("missing session id".into())
            })?;
            let method = args.get(2).map(String::as_str).unwrap_or("email");
            if method == "email" {
                let host = attach(id)?;
                print_json(&host.show_login_or_challenge().await?);
            } else {
                let client = reqwest::Client::new();
                let mut endpoint = url::Url::parse(&format!(
                    "{}/sessions/{}/login",
                    base_url(),
                    id
                ))
                .map_err(|_| {
                    ttl_session_core::SessionError::InvalidInput("invalid daemon URL".into())
                })?;
                endpoint.query_pairs_mut().append_pair("method", method);
                let mut request = client.post(endpoint);
                if let Some(token) = token() {
                    request = request.bearer_auth(token);
                }
                let value: serde_json::Value = request
                    .send()
                    .await
                    .map_err(|e| ttl_session_core::SessionError::HostFailure(e.to_string()))?
                    .json()
                    .await
                    .map_err(|_| ttl_session_core::SessionError::InvalidResponse)?;
                print_json(&value);
            }
        }
        Some("status") => {
            let id = args.get(1).ok_or_else(|| {
                ttl_session_core::SessionError::InvalidInput("missing session id".into())
            })?;
            let refresh = args.iter().any(|arg| arg == "--refresh");
            let suffix = if refresh {
                "status?refresh=true"
            } else {
                "status"
            };
            // Keep this example simple while preserving the exact daemon behavior.
            let host = attach(id)?;
            if refresh {
                let client = reqwest::Client::new();
                let mut request = client.get(format!("{}/sessions/{}/{}", base_url(), id, suffix));
                if let Some(token) = token() {
                    request = request.bearer_auth(token);
                }
                let value: serde_json::Value = request
                    .send()
                    .await
                    .map_err(|e| ttl_session_core::SessionError::HostFailure(e.to_string()))?
                    .json()
                    .await
                    .map_err(|_| ttl_session_core::SessionError::InvalidResponse)?;
                print_json(&value);
            } else {
                print_json(&host.session_state().await?);
            }
        }
        Some("comments") => {
            let id = args.get(1).ok_or_else(|| {
                ttl_session_core::SessionError::InvalidInput("missing session id".into())
            })?;
            let video = args.get(2).ok_or_else(|| {
                ttl_session_core::SessionError::InvalidInput("missing video id or URL".into())
            })?;
            let handle = args.get(3).cloned();
            let cursor = args.get(4).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
            let max = args
                .get(5)
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(20);
            let host = attach(id)?;
            // `handle` is only needed by the daemon when `video` is a bare id.
            // The remote trait keeps the API simple, so use a URL when a custom
            // handle is provided.
            let video_input = if let Some(handle) = handle {
                if video.chars().all(|c| c.is_ascii_digit()) {
                    format!("https://www.tiktok.com/@{handle}/video/{video}")
                } else {
                    video.clone()
                }
            } else {
                video.clone()
            };
            print_json(&host.read_comments(&video_input, cursor, max).await?);
        }
        Some("delete") => {
            let id = args.get(1).ok_or_else(|| {
                ttl_session_core::SessionError::InvalidInput("missing session id".into())
            })?;
            let host = attach(id)?;
            host.close().await?;
            print_json(&serde_json::json!({"deleted": true, "id": id}));
        }
        _ => usage(),
    }
    Ok(())
}
