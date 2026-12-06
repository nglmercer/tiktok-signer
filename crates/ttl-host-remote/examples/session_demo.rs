//! One-command end-to-end demo for `ttl-sessiond`.
//!
//! It creates a session, optionally performs manual login, reads one public
//! comment page, and keeps the session alive for reuse unless `--delete` is
//! passed. Manual interaction is requested only when TikTok requires login or
//! verification.

use ttl_host_remote::RemoteTikTokHost;
use ttl_session_core::{SessionError, SessionState, SessionStatus, TikTokHost};

fn base_url() -> String {
    std::env::var("TTL_SESSIOND_URL").unwrap_or_else(|_| "http://127.0.0.1:8788".into())
}

fn token() -> Option<String> {
    std::env::var("TTL_SESSIOND_TOKEN")
        .ok()
        .filter(|v| !v.is_empty())
}

fn usage() -> ! {
    eprintln!("usage:");
    eprintln!("  session_demo [--login] [--login-method=email|phone|google|facebook|qr|apple] [--delete] [video-id] [handle] [max]");
    eprintln!();
    eprintln!("defaults:");
    eprintln!("  video-id = 7706387837360311573");
    eprintln!("  handle   = naveedanjum9106");
    eprintln!("  max      = 3");
    std::process::exit(2)
}

async fn refresh_status(session_id: &str) -> Result<SessionStatus, SessionError> {
    let client = reqwest::Client::new();
    let mut request = client.get(format!(
        "{}/sessions/{}/status?refresh=true",
        base_url(),
        session_id
    ));
    if let Some(token) = token() {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|e| SessionError::HostFailure(e.to_string()))?;
    if !response.status().is_success() {
        return Err(SessionError::HostFailure(format!(
            "status refresh failed with HTTP {}",
            response.status()
        )));
    }
    response
        .json()
        .await
        .map_err(|_| SessionError::InvalidResponse)
}

async fn start_login(session_id: &str, method: &str) -> Result<(), SessionError> {
    let client = reqwest::Client::new();
    let mut endpoint = url::Url::parse(&format!(
        "{base_url}/sessions/{session_id}/login",
        base_url = base_url()
    ))
    .map_err(|_| SessionError::InvalidInput("invalid daemon URL".into()))?;
    endpoint.query_pairs_mut().append_pair("method", method);
    let mut request = client.post(endpoint);
    if let Some(token) = token() {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|e| SessionError::HostFailure(e.to_string()))?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(SessionError::HostFailure(format!(
            "login window failed with HTTP {}",
            response.status()
        )))
    }
}

async fn open_challenge(session_id: &str, url: &str) -> Result<(), SessionError> {
    let client = reqwest::Client::new();
    let mut endpoint = url::Url::parse(&format!(
        "{base_url}/sessions/{session_id}/challenge",
        base_url = base_url()
    ))
    .map_err(|_| SessionError::InvalidInput("invalid daemon URL".into()))?;
    endpoint.query_pairs_mut().append_pair("url", url);
    let mut request = client.post(endpoint);
    if let Some(token) = token() {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|e| SessionError::HostFailure(e.to_string()))?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(SessionError::HostFailure(format!(
            "challenge window failed with HTTP {}",
            response.status()
        )))
    }
}

async fn manual_login(host: &RemoteTikTokHost, method: &str) -> Result<(), SessionError> {
    start_login(host.session_id(), method).await?;
    eprintln!(
        "ventana de login iniciada para sesión {}",
        host.session_id()
    );
    eprintln!("completa login/verificación manualmente; la demo lo detectará automáticamente");
    for _ in 0..40 {
        tokio::time::sleep(std::time::Duration::from_secs(6)).await;
        match refresh_status(host.session_id()).await {
            Ok(status) if status.state == SessionState::Authenticated => {
                eprintln!(
                    "login detectado{}",
                    status
                        .username
                        .as_deref()
                        .map(|u| format!(" como {u}"))
                        .unwrap_or_default()
                );
                return Ok(());
            }
            Ok(_) => {}
            Err(error) => eprintln!("todavía esperando login: {error}"),
        }
    }
    Err(SessionError::LoginRequired)
}

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        let body = ttl_session_core::SessionErrorResponse::from(&error);
        println!("{}", serde_json::to_string_pretty(&body).expect("json"));
        std::process::exit(1);
    }
}

async fn run() -> Result<(), SessionError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|v| v == "--help" || v == "-h") {
        usage();
    }
    let login_method = args
        .iter()
        .find_map(|v| v.strip_prefix("--login-method="))
        .unwrap_or("email")
        .to_string();
    let login = args
        .iter()
        .any(|v| v == "--login" || v.starts_with("--login-method="));
    let delete = args.iter().any(|v| v == "--delete");
    let positional: Vec<&str> = args
        .iter()
        .filter(|v| !v.starts_with("--"))
        .map(String::as_str)
        .collect();
    if positional.len() > 3 {
        usage();
    }
    let video = positional.first().copied().unwrap_or("7706387837360311573");
    let handle = positional.get(1).copied().unwrap_or("naveedanjum9106");
    let max = positional
        .get(2)
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(3)
        .clamp(1, 100);

    let host = RemoteTikTokHost::create(base_url(), token()).await?;
    let session_id = host.session_id().to_string();
    eprintln!("sesión creada: {session_id}");

    if login {
        manual_login(&host, &login_method).await?;
    }

    let video_input = format!("https://www.tiktok.com/@{handle}/video/{video}");
    let mut tried_challenge_login = false;
    let mut challenge_window_open = false;
    let mut challenge_retries = 0u8;
    let page = loop {
        match host.read_comments(&video_input, 0, max).await {
            Ok(page) => break page,
            Err(SessionError::ChallengeRequired) if !login && !tried_challenge_login => {
                tried_challenge_login = true;
                eprintln!("TikTok pidió verificación; abriendo login manual.");
                manual_login(&host, &login_method).await?;
            }
            Err(SessionError::ChallengeRequired) if challenge_retries < 12 => {
                challenge_retries += 1;
                if !challenge_window_open {
                    challenge_window_open = true;
                    open_challenge(host.session_id(), &video_input).await?;
                    eprintln!(
                        "ventana de verificación abierta; resuélvela manualmente si TikTok la muestra"
                    );
                }
                eprintln!("reintentando comentarios ({challenge_retries}/12)...");
                tokio::time::sleep(std::time::Duration::from_secs(8)).await;
            }
            Err(error) => {
                eprintln!("la sesión se conserva para depuración: {session_id}");
                return Err(error);
            }
        }
    };

    println!("{}", serde_json::to_string_pretty(&page).expect("json"));

    if delete {
        host.close().await?;
        eprintln!("sesión eliminada: {session_id}");
    } else {
        eprintln!("sesión conservada: {session_id}");
        eprintln!("reutilízala con: session_cli comments {session_id} {video} {handle} 0 {max}");
    }
    Ok(())
}
