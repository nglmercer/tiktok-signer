# Agnostic TikTok session API

`ttl-sessiond` is an optional, localhost-first service for applications that need
read-only public TikTok web data without embedding a browser themselves. It is
separate from the LIVE connection-ticket broker: the core LIVE signer remains
browserless, while this service delegates browser work to an isolated host
process.

## Components

```text
CLI / web app / Rust app / other service
        |
        v
ttl-sessiond HTTP API
        |
        +-- ttl-host-wry    (local Wry/WebKitGTK browser host)
        +-- ttl-host-remote (client adapter for a remote ttl-sessiond)
        |
        v
      TikTok
```

- `ttl-session-core` defines the normalized public models, typed errors, and
  the `TikTokHost` contract.
- `ttl-sessiond` owns session ids and host profile directories, serializes
  browser use per session, and exposes normalized JSON.
- `ttl-host-wry` is a separate process because Wry/Tao must own a GUI event
  loop. Hidden read windows do not expose a browser UI in client applications.
- `ttl-host-remote` implements the same host contract against a remote daemon.

The public API does not expose cookies, passwords, signing material, arbitrary
JavaScript evaluation, signed CDN URLs, or raw TikTok responses.

## Build and run

```sh
cargo build -p ttl-sessiond -p ttl-host-wry -p ttl-host-remote

export TTL_HOST_WRY="$PWD/target/debug/ttl-host-wry"
export TTL_SESSIOND_BIND=127.0.0.1:8788
# optional but recommended whenever another local process must not use the API:
export TTL_SESSIOND_TOKEN='choose-a-random-local-token'

target/debug/ttl-sessiond
```

The listener defaults to `127.0.0.1:8788`. A non-loopback bind refuses to start
unless `TTL_SESSIOND_TOKEN` is configured. Profiles are stored under
`$XDG_DATA_HOME/ttl-sessiond` or `~/.local/share/ttl-sessiond`; override with
`TTL_SESSIOND_DATA`.

## Endpoints

### Create a session

```sh
curl -sS -X POST http://127.0.0.1:8788/sessions
```

Response:

```json
{
  "id": "s_...",
  "state": "Guest",
  "username": null,
  "challenge_url": null
}
```

When a token is configured, send it on every request:

```sh
curl -H "Authorization: Bearer $TTL_SESSIOND_TOKEN" ...
```

### Read public video comments

`video` accepts either a numeric id or a TikTok `/video/<id>` URL. `cursor` is
the cursor returned by the previous page. `max` is clamped to 1–100 and defaults
to 20.

```sh
curl -sS \
  "http://127.0.0.1:8788/sessions/$SESSION_ID/comments?video=7706387837360311573&cursor=0&max=20"
```

Successful response shape:

```json
{
  "video_id": "7706387837360311573",
  "comments": [
    {
      "id": "...",
      "text": "...",
      "create_time": 0,
      "digg_count": 0,
      "reply_count": 0,
      "author": {
        "unique_id": "...",
        "nickname": "..."
      }
    }
  ],
  "cursor": 20,
  "has_more": true,
  "total": 34313,
  "truncated": true
}
```

The host uses TikTok's own loaded page context to perform the read-only XHR.
No signing algorithm is cloned in Rust and no action endpoint is exposed.

### Manual login or verification

```sh
curl -sS -X POST "http://127.0.0.1:8788/sessions/$SESSION_ID/login"
```

This opens a visible TikTok login window **on the machine running the host**,
initially on TikTok's email/username password form. The user signs in or solves
verification manually. The daemon does not automate passwords, CAPTCHA, 2FA, or
risk-control challenges.

A login method can be selected explicitly:

```sh
curl -sS -X POST "http://127.0.0.1:8788/sessions/$SESSION_ID/login?method=phone"
curl -sS -X POST "http://127.0.0.1:8788/sessions/$SESSION_ID/login?method=google"
curl -sS -X POST "http://127.0.0.1:8788/sessions/$SESSION_ID/login?method=facebook"
```

Supported values are `email` (default), `phone`, `google`, `facebook`, `qr`, and
`apple`. OAuth providers use real browser popup windows; if TikTok requires a
trusted user gesture, click the provider row manually in the visible window.
All provider credentials and second-factor steps remain manual.

Refresh status afterward:

```sh
curl -sS "http://127.0.0.1:8788/sessions/$SESSION_ID/status?refresh=true"
```

### Delete a session

```sh
curl -sS -X DELETE "http://127.0.0.1:8788/sessions/$SESSION_ID"
```

This removes the in-memory lease and the host profile directory for that lease.

## Typed errors

Errors are JSON objects with stable `error` codes:

```json
{
  "error": "CHALLENGE_REQUIRED",
  "message": "challenge required",
  "challenge_url": "https://www.tiktok.com/"
}
```

Important codes are `LOGIN_REQUIRED`, `CHALLENGE_REQUIRED`,
`SESSION_EXPIRED`, `UNSUPPORTED_HOST`, `HOST_FAILURE`, `INVALID_INPUT`,
`INVALID_RESPONSE`, and `RATE_LIMITED`. Empty TikTok bodies are treated as
verification/risk-control and surface as `CHALLENGE_REQUIRED`; the service does
not attempt to bypass them.

## Rust remote client

`ttl-host-remote` implements `TikTokHost` for a remote daemon:

```rust,no_run
use ttl_host_remote::RemoteTikTokHost;
use ttl_session_core::TikTokHost;

# async fn example() -> Result<(), ttl_session_core::SessionError> {
let host = RemoteTikTokHost::create("http://127.0.0.1:8788", None).await?;
let page = host
    .read_comments("7706387837360311573", 0, 20)
    .await?;
println!("{} comments", page.comments.len());
host.close().await?;
# Ok(())
# }
```

## Boundaries

Implemented:

- guest or manually authenticated browser-backed sessions;
- first-page and cursor-based read-only public comment reads;
- normalized typed errors;
- local/manual challenge handling.

Not implemented and intentionally out of scope:

- password automation or account registration automation;
- CAPTCHA/2FA/risk-control solving or bypass;
- posting comments, likes, follows, uploading, publishing, or other actions;
- arbitrary feed scraping or bulk harvesting;
- exposing raw cookies/signatures or generic remote JavaScript execution.

## Current limitations

- The Wry host requires a graphical Linux session, even for hidden windows.
- Login status validation is basic and may vary with TikTok endpoint changes.
- Browser host operations have a 25 second daemon-side timeout.
- Unofficial web endpoints can change or become unavailable without notice.
- A remote daemon opens interactive login/challenge windows on the remote host,
  not on the client machine.
