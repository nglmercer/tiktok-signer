//! Isolated Wry browser host worker.
//!
//! The worker owns the GUI event loop so `ttl-sessiond` and client
//! applications remain ordinary headless processes. Interactive modes are
//! manual-only: no password automation, CAPTCHA solver, or challenge bypass.

use std::{path::PathBuf, time::Duration};

use serde_json::json;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebView, WebViewBuilder};

#[derive(Debug)]
enum HostEvent {
    PageLoaded,
    Evaluate,
    PollFetch,
    Result(String),
    LoginSuccess,
}

fn build_webview(builder: WebViewBuilder<'_>, window: &Window) -> wry::Result<WebView> {
    #[cfg(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "ios",
        target_os = "android"
    ))]
    {
        builder.build(window)
    }
    #[cfg(not(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "ios",
        target_os = "android"
    )))]
    {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window
            .default_vbox()
            .expect("linux tao window should expose a gtk container");
        builder.build_gtk(vbox)
    }
}

fn common_params_js() -> &'static str {
    r#"
function appContext() {
  try {
    var el = document.getElementById('__UNIVERSAL_DATA_FOR_REHYDRATION__');
    var scope = el ? (JSON.parse(el.textContent || '{}')['__DEFAULT_SCOPE__'] || {}) : {};
    return scope['webapp.app-context'] || {};
  } catch (e) { return {}; }
}
function commonParams() {
  var app = appContext();
  var lang = (navigator.language || 'en').slice(0, 2);
  var p = new URLSearchParams();
  if (app.wid) p.set('device_id', app.wid);
  if (app.odinId) p.set('odinId', app.odinId);
  if (app.webIdCreatedTime) p.set('WebIdLastTime', app.webIdCreatedTime);
  p.set('user_is_login', String(!!(app.user && (app.user.uid || app.user.secUid))));
  p.set('data_collection_enabled', 'true');
  p.set('aid', '1988'); p.set('app_name', 'tiktok_web'); p.set('app_language', lang);
  p.set('browser_language', navigator.language || 'en-US'); p.set('browser_name', 'Mozilla');
  p.set('browser_online', String(navigator.onLine)); p.set('browser_platform', navigator.platform || 'Linux x86_64');
  p.set('browser_version', (navigator.userAgent || '').replace('Mozilla/', ''));
  p.set('channel', 'tiktok_web'); p.set('cookie_enabled', String(navigator.cookieEnabled));
  p.set('device_platform', 'web_pc'); p.set('focus_state', 'true'); p.set('from_page', 'video');
  p.set('history_len', '1'); p.set('is_fullscreen', 'false'); p.set('is_page_visible', 'true');
  p.set('language', lang); p.set('os', 'linux'); p.set('priority_region', ''); p.set('referer', '');
  p.set('region', 'US'); p.set('screen_height', String(screen.height)); p.set('screen_width', String(screen.width));
  p.set('tz_name', Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC'); p.set('webcast_language', lang);
  var m = (document.cookie || '').match(/s_v_web_id=([^;]+)/);
  if (m) { p.set('verifyFp', m[1]); p.set('fp', m[1]); }
  return p;
}
"#
}

fn comments_script(video_id: &str, cursor: i64) -> String {
    let id = json!(video_id);
    let cursor = json!(cursor.to_string());
    format!(
        r#"(function() {{
{}
window.__ttlFetchResult = null;
(async function() {{
  try {{
    var p = commonParams();
    p.set('aweme_id', {}); p.set('count', '20'); p.set('cursor', {});
    var url = 'https://www.tiktok.com/api/comment/list/?' + p.toString();
    var response = await fetch(url, {{credentials: 'include', cache: 'no-store'}});
    var text = await response.text();
    window.__ttlFetchResult = JSON.stringify({{status: response.status, body: text.slice(0, 1000000)}});
  }} catch (e) {{
    window.__ttlFetchResult = JSON.stringify({{status: -1, body: String(e)}});
  }}
}})();
return 'started';
}})()"#,
        common_params_js(),
        id,
        cursor
    )
}

fn status_script() -> String {
    r#"(function() {
window.__ttlFetchResult = null;
(async function() {
  try {
    var response = await fetch('https://www.tiktok.com/passport/web/account/info/?aid=1988&app_language=en&app_name=tiktok_web', {credentials: 'include', cache: 'no-store'});
    var text = await response.text();
    window.__ttlFetchResult = JSON.stringify({status: response.status, body: text.slice(0, 200000)});
  } catch (e) {
    window.__ttlFetchResult = JSON.stringify({status: -1, body: String(e)});
  }
})();
return 'started';
})()"#
        .to_string()
}

fn run_windowed_fetch(
    profile_dir: PathBuf,
    start_url: String,
    visible: bool,
    script: String,
) -> Result<(), String> {
    std::fs::create_dir_all(&profile_dir).map_err(|e| format!("create profile dir: {e}"))?;
    let event_loop = EventLoopBuilder::<HostEvent>::with_user_event().build();
    let proxy: EventLoopProxy<HostEvent> = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title("TikTok session host")
        .with_inner_size(LogicalSize::new(900.0, 700.0))
        .with_visible(visible)
        .build(&event_loop)
        .map_err(|e| format!("build window: {e}"))?;
    let mut context = WebContext::new(Some(profile_dir));
    let load_proxy = proxy.clone();
    let webview = build_webview(
        WebViewBuilder::new_with_web_context(&mut context)
            .with_url(&start_url)
            .with_on_page_load_handler(move |event, _url| {
                if matches!(event, PageLoadEvent::Finished) {
                    let _ = load_proxy.send_event(HostEvent::PageLoaded);
                }
            }),
        &window,
    )
    .map_err(|e| format!("build webview: {e}"))?;

    let mut loaded = false;
    let mut evaluating = false;
    let mut poll_count = 0u8;
    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            Event::UserEvent(HostEvent::PageLoaded) if !loaded => {
                loaded = true;
                let proxy = proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(3));
                    let _ = proxy.send_event(HostEvent::Evaluate);
                });
            }
            Event::UserEvent(HostEvent::Evaluate) if !evaluating => {
                evaluating = true;
                if let Err(err) = webview.evaluate_script(&script) {
                    eprintln!("cannot start host fetch: {err}");
                    *control_flow = ControlFlow::Exit;
                } else {
                    let proxy = proxy.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_secs(2));
                        let _ = proxy.send_event(HostEvent::PollFetch);
                    });
                }
            }
            Event::UserEvent(HostEvent::PollFetch) => {
                let result_proxy = proxy.clone();
                if let Err(err) = webview.evaluate_script_with_callback(
                    "window.__ttlFetchResult || null",
                    move |payload| {
                        let _ = result_proxy.send_event(HostEvent::Result(payload));
                    },
                ) {
                    eprintln!("cannot poll host fetch: {err}");
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(HostEvent::Result(payload)) => match parse_host_poll(&payload) {
                Ok(Some(result)) => {
                    println!("{result}");
                    *control_flow = ControlFlow::Exit;
                }
                Ok(None) if poll_count < 12 => {
                    poll_count += 1;
                    let proxy = proxy.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_secs(1));
                        let _ = proxy.send_event(HostEvent::PollFetch);
                    });
                }
                Ok(None) => {
                    eprintln!("browser fetch did not finish before timeout");
                    *control_flow = ControlFlow::Exit;
                }
                Err(err) => {
                    eprintln!("{err}");
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}

#[allow(dead_code)]
fn unreachable_after_event_loop() -> Result<(), String> {
    Ok(())
}

fn parse_host_poll(payload: &str) -> Result<Option<String>, String> {
    let outer: serde_json::Value =
        serde_json::from_str(payload).map_err(|e| format!("callback not json: {e}"))?;
    if outer.is_null() {
        return Ok(None);
    }
    let encoded = outer
        .as_str()
        .ok_or_else(|| format!("unexpected callback value: {outer}"))?;
    if encoded.is_empty() {
        return Ok(None);
    }
    let inner: serde_json::Value =
        serde_json::from_str(encoded).map_err(|e| format!("fetch result not json: {e}"))?;
    Ok(Some(inner.to_string()))
}

fn valid_handle(handle: &str) -> bool {
    !handle.is_empty()
        && handle.len() <= 64
        && handle
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
}

fn login_diagnostics_script() -> &'static str {
    r#"(function() {
try {
  var inputTypes = Array.prototype.slice.call(document.querySelectorAll('input')).map(function(i) { return i.type || 'text'; });
  var buttonTexts = Array.prototype.slice.call(document.querySelectorAll('button')).slice(0, 12).map(function(b) { return (b.innerText || b.textContent || '').trim().slice(0, 60); });
  var selectedLoginMethod = false;
  if (inputTypes.length === 0 && location.pathname === '/login' && document.readyState === 'complete' && !window.__ttlMethodClicked) {
    var channels = Array.prototype.slice.call(document.querySelectorAll('[data-e2e="channel-item"]'));
    var indexes = {qr: 0, phone: 1, facebook: 2, google: 3, apple: 4};
    var method = window.__ttlLoginMethod || 'email';
    var index = indexes[method];
    if (index !== undefined && channels.length > index) {
      window.__ttlMethodClicked = true;
      channels[index].click();
      selectedLoginMethod = true;
    }
  }
  return JSON.stringify({
    url: location.origin + location.pathname,
    title: document.title,
    readyState: document.readyState,
    bodyTextLength: document.body ? (document.body.innerText || '').length : 0,
    bodyTextExcerpt: document.body ? (document.body.innerText || '').replace(/\s+/g, ' ').trim().slice(0, 700) : '',
    roleButtonTexts: Array.prototype.slice.call(document.querySelectorAll('[role="button"]')).slice(0, 12).map(function(b) { return (b.innerText || b.textContent || '').trim().slice(0, 80); }),
    inputCount: inputTypes.length,
    selectedLoginMethod: selectedLoginMethod,
    loginMethod: window.__ttlLoginMethod || null,
    methodClicked: !!window.__ttlMethodClicked,
    channelCount: document.querySelectorAll('[data-e2e="channel-item"]').length,
    inputTypes: inputTypes,
    hasPasswordInput: !!document.querySelector('input[type="password"]'),
    buttonTexts: buttonTexts,
    links: Array.prototype.slice.call(document.querySelectorAll('a[href]')).slice(0, 20).map(function(a) { return {text: (a.innerText || a.textContent || '').trim().slice(0, 80), href: a.getAttribute('href')}; }),
    clickableTexts: Array.prototype.slice.call(document.querySelectorAll('[data-e2e], [role], [class*="DivLogin"], [class*="StyledLogin"]')).slice(0, 30).map(function(a) { return {text: (a.innerText || a.textContent || '').trim().slice(0, 80), role: a.getAttribute('role'), e2e: a.getAttribute('data-e2e')}; }),
    iframeCount: document.querySelectorAll('iframe').length,
    webdriver: navigator.webdriver === true,
    userAgent: navigator.userAgent,
    platform: navigator.platform,
    cookieEnabled: navigator.cookieEnabled,
    userUidPresent: (function() {
      try {
        var el = document.getElementById('__UNIVERSAL_DATA_FOR_REHYDRATION__');
        var scope = el ? (JSON.parse(el.textContent || '{}')['__DEFAULT_SCOPE__'] || {}) : {};
        var app = scope['webapp.app-context'] || {};
        return !!(app.user && (app.user.uid || app.user.secUid));
      } catch (_) { return false; }
    })(),
    loginSuccessLikely: (location.pathname === '/foryou' && inputTypes.length === 0),
    errors: (window.__ttlDebugErrors || []).slice(-8)
  });
} catch (e) {
  return JSON.stringify({diagnosticError: String(e)});
}
})()"#
}

fn login_error_collector_script(method: &str) -> String {
    let method = json!(method);
    format!(
        r#"window.__ttlLoginMethod = {method};
window.__ttlDebugErrors = window.__ttlDebugErrors || [];
window.addEventListener('error', function(event) {{
  try {{ window.__ttlDebugErrors.push(String(event.message || event.error || 'unknown error').slice(0, 240)); }} catch (_) {{}}
}});
window.addEventListener('unhandledrejection', function(event) {{
  try {{ window.__ttlDebugErrors.push('unhandled rejection: ' + String(event.reason).slice(0, 200)); }} catch (_) {{}}
}});"#
    )
}

fn print_login_diagnostic(payload: &str) -> bool {
    let parsed = serde_json::from_str::<serde_json::Value>(payload)
        .ok()
        .and_then(|outer| {
            outer
                .as_str()
                .and_then(|encoded| serde_json::from_str::<serde_json::Value>(encoded).ok())
                .or(Some(outer))
        });
    match parsed {
        Some(value) => {
            let success = value
                .get("userUidPresent")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
                || value
                    .get("loginSuccessLikely")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
            eprintln!("login diagnostic: {value}");
            success
        }
        None => {
            eprintln!("login diagnostic: unparsed callback payload");
            false
        }
    }
}

fn redacted_url(url: &str) -> String {
    url.split(['?', '#']).next().unwrap_or(url).to_string()
}

fn run_visible_window_until_closed(
    profile_dir: PathBuf,
    url: String,
    title: &str,
) -> Result<(), String> {
    std::fs::create_dir_all(&profile_dir).map_err(|e| format!("create profile dir: {e}"))?;
    let event_loop = EventLoopBuilder::<HostEvent>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(1000.0, 760.0))
        .with_visible(true)
        .build(&event_loop)
        .map_err(|e| format!("build verification window: {e}"))?;
    let mut context = WebContext::new(Some(profile_dir));
    let webview = build_webview(
        WebViewBuilder::new_with_web_context(&mut context)
            .with_url(&url)
            .with_new_window_req_handler(|url, _features| {
                eprintln!("verification popup requested: {}", redacted_url(&url));
                NewWindowResponse::Allow
            }),
        &window,
    );
    if let Err(err) = webview {
        return Err(format!("build verification webview: {err}"));
    }
    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        if matches!(
            event,
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            }
        ) {
            println!(
                "{}",
                json!({"status":0,"body":"verification window closed"})
            );
            *control_flow = ControlFlow::Exit;
        }
    });
}

fn usage() -> ! {
    eprintln!("usage:");
    eprintln!("  ttl-host-wry comments <profile-dir> <video-id> [handle] [cursor]");
    eprintln!("  ttl-host-wry status <profile-dir>");
    eprintln!("  ttl-host-wry login <profile-dir> [email|phone|google|facebook|qr|apple]");
    eprintln!("  ttl-host-wry verify <profile-dir> [url]");
    std::process::exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
    }
    let mode = args[0].as_str();
    let profile_dir = PathBuf::from(&args[1]);
    let result = match mode {
        "comments" => {
            if args.len() < 3 {
                usage();
            }
            let video_id = &args[2];
            if video_id.is_empty() || !video_id.chars().all(|c| c.is_ascii_digit()) {
                eprintln!("video id must be decimal digits");
                std::process::exit(2);
            }
            let handle = args.get(3).map(String::as_str).unwrap_or("tiktok");
            if !valid_handle(handle) {
                eprintln!("handle contains unsupported characters");
                std::process::exit(2);
            }
            let cursor = args.get(4).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
            let page = format!("https://www.tiktok.com/@{handle}/video/{video_id}");
            run_windowed_fetch(profile_dir, page, false, comments_script(video_id, cursor))
        }
        "status" => run_windowed_fetch(
            profile_dir,
            "https://www.tiktok.com/".to_string(),
            false,
            status_script(),
        ),
        "verify" => {
            let url = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| "https://www.tiktok.com/".to_string());
            if !(url.starts_with("https://www.tiktok.com/") || url == "https://www.tiktok.com/") {
                eprintln!("verification URL must stay on www.tiktok.com");
                std::process::exit(2);
            }
            eprintln!("Manual TikTok verification window opened. Solve any verification, then close the window.");
            run_visible_window_until_closed(profile_dir, url, "TikTok manual verification")
        }
        "login" => {
            eprintln!(
                "Manual TikTok login window opened. Sign in and close the window when finished."
            );
            let event_loop = EventLoopBuilder::<HostEvent>::with_user_event().build();
            let window = match WindowBuilder::new()
                .with_title("TikTok manual login")
                .with_inner_size(LogicalSize::new(1000.0, 760.0))
                .with_visible(true)
                .build(&event_loop)
            {
                Ok(window) => window,
                Err(err) => {
                    eprintln!("build login window: {err}");
                    std::process::exit(1);
                }
            };
            if let Err(err) = std::fs::create_dir_all(&profile_dir) {
                eprintln!("create profile dir: {err}");
                std::process::exit(1);
            }
            let method = args.get(2).map(String::as_str).unwrap_or("email");
            if !matches!(
                method,
                "email" | "phone" | "google" | "facebook" | "qr" | "apple"
            ) {
                eprintln!("unsupported login method: {method}");
                std::process::exit(2);
            }
            let default_url = match method {
                "email" => "https://www.tiktok.com/login/phone-or-email/email",
                "phone" => "https://www.tiktok.com/login/phone-or-email/phone",
                _ => "https://www.tiktok.com/login",
            };
            let login_url =
                std::env::var("TTL_TIKTOK_LOGIN_URL").unwrap_or_else(|_| default_url.to_string());
            let mut context = WebContext::new(Some(profile_dir));
            let proxy: EventLoopProxy<HostEvent> = event_loop.create_proxy();
            let load_proxy = proxy.clone();
            let webview = build_webview(
                WebViewBuilder::new_with_web_context(&mut context)
                    .with_url(&login_url)
                    .with_initialization_script(login_error_collector_script(method))
                    .with_new_window_req_handler(|url, _features| {
                        eprintln!("login popup requested: {}", redacted_url(&url));
                        NewWindowResponse::Allow
                    })
                    .with_navigation_handler(|url| {
                        eprintln!("login navigation: {}", redacted_url(&url));
                        true
                    })
                    .with_on_page_load_handler(move |event, _url| {
                        if matches!(event, PageLoadEvent::Finished) {
                            let _ = load_proxy.send_event(HostEvent::PageLoaded);
                        }
                    }),
                &window,
            );
            let webview = match webview {
                Ok(webview) => webview,
                Err(err) => {
                    eprintln!("build login webview: {err}");
                    std::process::exit(1);
                }
            };
            let mut evaluating = false;
            event_loop.run(move |event, _target, control_flow| {
                *control_flow = ControlFlow::Wait;
                match event {
                    Event::WindowEvent {
                        event: WindowEvent::CloseRequested,
                        ..
                    } => {
                        println!("{}", json!({"status":0,"body":"login window closed"}));
                        *control_flow = ControlFlow::Exit;
                    }
                    Event::UserEvent(HostEvent::PageLoaded) => {
                        let proxy = proxy.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_secs(2));
                            let _ = proxy.send_event(HostEvent::Evaluate);
                        });
                    }
                    Event::UserEvent(HostEvent::Evaluate) if !evaluating => {
                        evaluating = true;
                        let result_proxy = proxy.clone();
                        let _ = webview.evaluate_script_with_callback(
                            login_diagnostics_script(),
                            move |payload| {
                                let _ = result_proxy.send_event(HostEvent::Result(payload));
                            },
                        );
                    }
                    Event::UserEvent(HostEvent::Result(payload)) => {
                        evaluating = false;
                        if print_login_diagnostic(&payload) {
                            eprintln!(
                                "login diagnostic: authenticated navigation detected; closing host"
                            );
                            let proxy = proxy.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(Duration::from_secs(2));
                                let _ = proxy.send_event(HostEvent::LoginSuccess);
                            });
                        } else {
                            let proxy = proxy.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(Duration::from_secs(5));
                                let _ = proxy.send_event(HostEvent::Evaluate);
                            });
                        }
                    }
                    Event::UserEvent(HostEvent::LoginSuccess) => {
                        println!("{}", json!({"status":0,"body":"login completed"}));
                        *control_flow = ControlFlow::Exit;
                    }
                    _ => {}
                }
            });
        }
        _ => usage(),
    };
    if let Err(err) = result {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
