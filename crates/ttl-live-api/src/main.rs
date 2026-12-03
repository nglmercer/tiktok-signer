use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use tracing::info;
use ttl_live_api::cli::{CliArgs, CliExit, HELP};
use ttl_live_api::identity::bootstrap_guest_identity;
use ttl_live_api::service::{BackendSigner, DiscoveryResolver, RoomResolver, SnapshotProvider};
use ttl_live_api::{router, AppConfig, ConnectService};
use ttl_live_discovery::{DiscoveryClient, UrlSigner};
use ttl_sign_core::{CookieJar, DevicePreset, LocationPreset, Preset, ScreenPreset};
use ttl_sign_embedded::{EmbeddedSigner, Profile};
use ttl_sign_headless::{HeadlessBackend, HeadlessConfig, TRANSPORT_PRODUCT};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ttl_live_api=info,ttl_sign_headless=info".into()),
        )
        .init();

    // Reqwest uses `rustls-no-provider`; install the process provider before any
    // discovery or signing client is constructed.
    rustls::crypto::ring::default_provider()
        .install_default()
        .map_err(|_| anyhow::anyhow!("could not install the rustls ring crypto provider"))?;

    let cli = match CliArgs::parse() {
        Ok(cli) => cli,
        Err(CliExit::Help) => {
            println!("{HELP}");
            return Ok(());
        }
        Err(CliExit::Error(message)) => {
            eprintln!("error: {message}\n\n{HELP}");
            std::process::exit(2);
        }
    };
    // Explicit flags win; anything unset falls back to env, then built-in defaults.
    let config = cli.apply(AppConfig::from_env());
    if config.api_keys.is_empty() && !ttl_live_api::config::binds_loopback(&config.bind) {
        anyhow::bail!("Non-loopback binding requires API_KEYS");
    }
    // Resolve and verify the actual listener too, before initializing third-party code.
    let listener = tokio::net::TcpListener::bind(&config.bind)
        .await
        .context("could not bind configured listener")?;
    if config.api_keys.is_empty() && !listener.local_addr()?.ip().is_loopback() {
        anyhow::bail!("Non-loopback listener requires API_KEYS");
    }
    let preset = Preset::new(
        DevicePreset::chrome_linux(),
        LocationPreset::us_east(),
        ScreenPreset::FHD,
    );
    let metrics = Arc::new(ttl_live_api::metrics::Metrics::default());
    let session = match load_session().context("could not load TikTok session")? {
        Some(session) => session,
        None => {
            let identity = bootstrap_guest_identity(
                &preset.user_agent(),
                config.request_timeout,
                Some(&metrics),
            )
            .await
            .context("could not bootstrap anonymous TikTok guest identity")?;
            identity.cookies
        }
    };

    let bundle_path = cli.bundle_path();
    let source = std::fs::read_to_string(&bundle_path)
        .with_context(|| format!("could not read signing bundle at {}", bundle_path.display()))?;
    let profile = Profile {
        user_agent: Some(preset.user_agent()),
        cookie: Some(session.to_cookie_string()),
        ..Profile::default()
    };
    // The signer is started before the listener is bound. Readiness therefore means the engine
    // and bundle were actually initialized, not merely that the process exists.
    let embedded = EmbeddedSigner::with_product(source, profile, TRANSPORT_PRODUCT)
        .context("could not start the warm embedded signer")?;
    metrics.observe_signer(embedded.observer());
    let signer: Box<dyn UrlSigner> = Box::new(embedded);
    let backend = HeadlessBackend::new(
        HeadlessConfig::new(preset.clone(), session.clone()).with_timeout(config.request_timeout),
        signer,
    )
    .context("could not build the headless signer backend")?;

    let session_header = session.to_cookie_string();
    let discovery = DiscoveryClient::with_timeout(&preset, config.request_timeout)
        .context("could not build the TikTok discovery client")?
        .with_session(session_header.clone());
    let discovery_resolver = Arc::new(DiscoveryResolver::new(discovery));
    let resolver: Arc<dyn RoomResolver> = discovery_resolver.clone();
    let snapshot_provider: Option<Arc<dyn SnapshotProvider>> = Some(discovery_resolver);
    let event_proxy = std::env::var("TTL_EVENT_PROXY")
        .ok()
        .filter(|proxy| !proxy.is_empty());
    let event_resolver: Option<Arc<dyn RoomResolver>> = match event_proxy {
        Some(proxy) => {
            let discovery = DiscoveryClient::with_timeout_and_proxy(
                &preset,
                config.request_timeout,
                Some(&proxy),
            )
            .context("could not build the proxied TikTok discovery client")?
            .with_session(session_header);
            Some(Arc::new(DiscoveryResolver::new(discovery)))
        }
        None => None,
    };
    let signer = Arc::new(BackendSigner::new(Arc::new(backend)));
    let service = ConnectService::with_metrics_and_event_resolver(
        resolver,
        signer,
        config.clone(),
        metrics,
        event_resolver,
        snapshot_provider,
    );

    info!(bind = %config.bind, bundle = %bundle_path.display(), "ttl-live-api ready");
    axum::serve(listener, router(service))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .context("HTTP server stopped unexpectedly")
}

fn load_session() -> Result<Option<CookieJar>> {
    if let Some(raw) = std::env::var_os("TTL_SESSION_COOKIE") {
        let jar = CookieJar::parse(&raw.to_string_lossy());
        return validate_session(jar, "TTL_SESSION_COOKIE").map(Some);
    }
    if let Some(path) = session_path() {
        match std::fs::read_to_string(&path) {
            Ok(raw) => {
                let jar = CookieJar::parse(raw.trim());
                return validate_session(jar, &path.display().to_string()).map(Some);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(None)
}

fn validate_session(jar: CookieJar, source: &str) -> Result<CookieJar> {
    if jar.is_empty() {
        anyhow::bail!("{source} does not contain any valid name=value cookies");
    }
    if jar.iter().any(|(_, value)| value.is_empty()) {
        anyhow::bail!("{source} contains a cookie with an empty value");
    }
    Ok(jar)
}

fn session_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("TTL_SESSION_FILE") {
        return Some(PathBuf::from(path));
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|path| PathBuf::from(path).join(".config"))
        })?;
    Some(base.join("ttl-signer").join("session"))
}
