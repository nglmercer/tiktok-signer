//! Live sign-server with no browser.
//!
//! Same HTTP surface as the WebView server it replaced; the difference is entirely in the backend.
//! Signing runs the real bundle in an embedded JavaScript engine on a worker thread rather than in
//! a page, so this binary's dependency tree contains no `wry` — and the host needs no Node.
//!
//! ```sh
//! curl -s -o /tmp/webmssdk.js \
//!   https://sf16-website-login.neutral.ttwstatic.com/obj/tiktok_web_login_static/webmssdk/1.0.0.388/webmssdk.js
//!
//! TTL_BIND=127.0.0.1:8080 \
//!   cargo run -p ttl-sign-server --bin ttl-sign-headless-server --features headless
//! ```
//!
//! Identity: an account session when `TTL_SESSION_FILE` (else
//! `$XDG_CONFIG_HOME/ttl-signer/session`) contains a `sessionid`, otherwise
//! a TikTok **guest** bootstrap (`GET /live` → `ttwid` jar), refreshed by
//! restarting the server. Set `TTL_API_KEY` to require
//! `Authorization: Bearer …` on the signing routes when the bind address
//! is reachable by anyone else.

use std::path::PathBuf;

use anyhow::{Context, Result};
use tracing::{info, warn};
use ttl_live_discovery::UrlSigner;
use ttl_sign_core::{CookieJar, DevicePreset, LocationPreset, Preset, ScreenPreset};
use ttl_sign_embedded::{EmbeddedSigner, Profile};
use ttl_sign_headless::{HeadlessBackend, HeadlessConfig, TRANSPORT_PRODUCT};
use ttl_sign_server::{router, AppState};

fn session_path() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("TTL_SESSION_FILE") {
        return Some(PathBuf::from(explicit));
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("ttl-signer").join("session"))
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ttl_sign_server=info,ttl_sign_headless=info".into()),
        )
        .init();

    let bind = std::env::var("TTL_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let max_concurrent = std::env::var("TTL_MAX_CONCURRENT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(4);
    let bundle = std::env::var("TTL_BUNDLE").unwrap_or_else(|_| "/tmp/webmssdk.js".into());
    anyhow::ensure!(
        PathBuf::from(&bundle).is_file(),
        "signing bundle not found at {bundle}; set TTL_BUNDLE (see scripts/headless/README.md)"
    );
    let preset = Preset::new(
        DevicePreset::chrome_linux(),
        LocationPreset::us_east(),
        ScreenPreset::FHD,
    );
    let _ = rustls::crypto::ring::default_provider().install_default();
    let file_jar = session_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|raw| CookieJar::parse(raw.trim()))
        .unwrap_or_default();
    let (session, mode) = if file_jar.get("sessionid").is_some_and(|v| !v.is_empty()) {
        (file_jar, "account")
    } else {
        (
            bootstrap_guest(&preset.user_agent())
                .await
                .context("guest bootstrap failed and no account sessionid was configured; set TTL_SESSION_FILE to a cookie header containing sessionid")?,
            "guest",
        )
    };
    info!(mode, "session identity resolved");
    // One signer. The bundle runs in embedded QuickJS on a worker thread: same sandbox source
    // the reference driver uses, byte-identical output under a pinned profile
    // (`cargo test -p ttl-sign-embedded`), and no 235 KB parse per signature. There is nothing
    // to choose at runtime and no `node` on the host.
    let source = std::fs::read_to_string(&bundle)
        .with_context(|| format!("could not read the signing bundle at {bundle}"))?;
    let profile = Profile {
        user_agent: Some(preset.user_agent()),
        cookie: Some(session.to_cookie_string()),
        ..Profile::default()
    };
    let signer: Box<dyn UrlSigner> = Box::new(
        EmbeddedSigner::with_product(source, profile, TRANSPORT_PRODUCT)
            .context("could not start the embedded signer")?,
    );
    let backend = HeadlessBackend::new(HeadlessConfig::new(preset, session), signer)
        .context("could not build the headless backend")?;

    let api_key = std::env::var("TTL_API_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty());
    if api_key.is_none() && !bind.starts_with("127.0.0.1") && !bind.starts_with("[::1]") {
        warn!("TTL_BIND is not loopback and TTL_API_KEY is unset: anyone who can reach this port can request signatures");
    }
    info!(
        %bind,
        max_concurrent,
        %bundle,
        mode,
        api_key_enabled = api_key.is_some(),
        engine = ttl_sign_embedded::ENGINE,
        "starting headless live sign server"
    );

    let state = AppState::new_with_api_key(backend, max_concurrent, api_key);
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .with_context(|| format!("could not listen on {bind}"))?;
    info!(addr = %listener.local_addr()?, "listening");

    axum::serve(listener, router(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .context("server error")
}

/// TikTok guest identity bootstrap: `GET /live` mints `ttwid` and companion
/// cookies. The response body is never buffered; only `Set-Cookie` pairs
/// are kept, mirroring the desktop session bootstrap.
async fn bootstrap_guest(user_agent: &str) -> Result<CookieJar> {
    let response = reqwest::Client::builder()
        .user_agent(user_agent)
        .timeout(std::time::Duration::from_secs(30))
        .build()?
        .get("https://www.tiktok.com/live")
        .header("accept-language", "en-US,en;q=0.9")
        .send()
        .await?;
    let status = response.status();
    let mut pairs = Vec::new();
    for value in response.headers().get_all(reqwest::header::SET_COOKIE) {
        if let Ok(value) = value.to_str() {
            if let Some(pair) = value.split(';').next() {
                let pair = pair.trim();
                if !pair.is_empty() {
                    pairs.push(pair.to_owned());
                }
            }
        }
    }
    drop(response);
    anyhow::ensure!(
        status.is_success(),
        "guest bootstrap returned HTTP {status}"
    );
    let jar = CookieJar::parse(&pairs.join("; "));
    anyhow::ensure!(
        jar.get("ttwid").is_some(),
        "guest bootstrap returned no ttwid identity"
    );
    Ok(jar)
}
