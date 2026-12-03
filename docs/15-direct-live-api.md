# Direct LIVE connection API

`ttl-live-api` is a short-lived connection-ticket broker. Its public JSON operations are
`POST /v1/connect` and `POST /v1/snapshot` with `{ "uniqueId": "@creator" }`; browsers may use
the same handle through the WebSocket relay at `GET /v1/live` using the ticket's short-lived
`relayToken`.

The broker normalizes the handle, resolves the current room with `ttl-live-discovery`, caches the
result briefly, coalesces simultaneous lookups for the same creator, and asks the warm embedded
signer for a fresh direct WebSocket descriptor. It never opens or owns a persistent TikTok LIVE
socket. The Node SDK uses the returned Cookie/User-Agent metadata to connect directly to TikTok.

## Run

The binary takes CLI flags, with environment variables as fallback and built-in defaults last
(flags > env > defaults). The bundle defaults to `./webmssdk.js`; relative paths resolve
against the current working directory:

```powershell
# easiest for local debugging — no env setup
cargo run -p ttl-live-api -- --bundle ./webmssdk.js --bind 127.0.0.1:8080
cargo run -p ttl-live-api -- --help
```

The env equivalents are `SIGNING_BUNDLE` (or `TTL_BUNDLE`), `HTTP_BIND` (or `TTL_BIND`),
and `API_KEYS`. The broker binds `127.0.0.1:8080` unless told otherwise; binding a
non-loopback address without `API_KEYS` is rejected, since anyone who can reach
the port could mint tickets.
An existing session can be supplied with
`TTL_SESSION_COOKIE` or `TTL_SESSION_FILE`; otherwise the service bootstraps one anonymous web
identity at startup.

```powershell
$env:SIGNING_BUNDLE = "C:\path\to\webmssdk.js"
cargo run -p ttl-live-api
```

The embedded runtime is QuickJS, the only engine in the repository. Tune bind address, cache TTLs, semaphores, timeouts, and
quotas with the environment variables documented by `AppConfig::from_env` in
`crates/ttl-live-api/src/config.rs`.

With `API_KEYS` configured as `secret=customer`, clients authenticate with a bearer token:

```powershell
curl.exe -X POST http://127.0.0.1:8080/v1/connect `
  -H "Authorization: Bearer secret" `
  -H "Content-Type: application/json" `
  -d '{"uniqueId":"@creator"}'
```

`/healthz`, `/readyz`, and `/metrics` are available for service operation. `readyz` reflects
successful startup, not ongoing signer health — runtime degradation surfaces per request as
`SIGNER_UNAVAILABLE`/`SIGN_FAILED`. Metrics include request/error counters, discovery/sign latency,
rate-limit rejections, guest bootstrap failures, signer queue health, and typed
`session_expired_total`/`challenge_required_total` counters. The Worker's `/metrics` endpoint is
isolate-local rather than fleet-wide. Signed URLs, cookies, signatures, and API keys are not
written to structured logs.


## Snapshot

`POST /v1/snapshot` returns the initial state needed to render a room before live events arrive:
live/offline status, `roomInfo`, and the room's `gifts` table when the creator is live. The gift
table can be several megabytes, so the broker caches it for ten minutes per room (capacity eight)
and coalesces concurrent fills. Treat it as eventually consistent reference data, not as an event
stream.

## Session and verification failures

TikTok authentication state is surfaced without exposing cookies or signed URLs. The only numeric
login codes currently classified are ones observed in this repository (`2483` and `20003`); they
produce `SESSION_EXPIRED`, meaning the configured session is missing, expired, or insufficient for
the requested endpoint. Explicit captcha/verification text produces `CHALLENGE_REQUIRED`; the
service does not solve challenges automatically. Unknown numeric codes remain `TIKTOK_REFUSED`
rather than being guessed. Do not reconnect with an expired signed descriptor: obtain a fresh
`/v1/connect` ticket after replacing the session or completing verification outside the service.

Authenticated sessions are never refreshed automatically. In the Cloudflare Worker, an anonymous
guest bootstrap is retried once after a session-style refusal; authenticated `TTL_SESSION_COOKIE`
deployments fail closed and must be updated by the operator.

## Browser relay authorization

Live `/v1/connect` responses include `relayToken`, an HMAC-signed token bound to the customer
bucket and canonical creator handle. It expires after 90 seconds and is intended only for
`GET /v1/live?uniqueId=<handle>&relayToken=<token>`, because browser WebSockets cannot send an
`Authorization` header. Non-browser WebSocket clients may still send `Authorization: Bearer ...`;
long-lived API keys are not accepted in relay URLs.

`/v1/live` validates the WebSocket upgrade headers before discovery or signing. Plain HTTP probes
therefore receive `426 UPGRADE_REQUIRED` immediately rather than causing TikTok lookup/signing
work. When a real upgrade resolves to an offline creator, the relay still returns the same offline
JSON contract instead of opening a socket.

## SDK

```powershell
cd packages/live-sdk
npm install
npm test
```

The SDK package is Node.js-first because the direct handshake needs Cookie and User-Agent headers.
It accepts only a unique ID, reuses the repository's generated protobufs and frame helpers, ACKs
push batches before emitting normalized events, and obtains a fresh broker descriptor for every
reconnect.

## Browser check (Bun, HTML only)

`examples/live-sdk-bun/` is a single page served directly by Bun with no JS server: the only
backend is this Rust broker. The page reads the unique ID from its own query string, fetches a
ticket from `POST /v1/connect`, then opens the broker's WebSocket relay at
`GET /v1/live?uniqueId=<handle>&relayToken=<token>` and reports everything with
`console.log`/`console.error` only:

```powershell
bun install --cwd examples/live-sdk-bun
bun ./examples/live-sdk-bun/index.html --console
# open http://localhost:3000/?uniqueId=@creator
```

`--console` mirrors the browser logs into the terminal. A page socket cannot set the
Cookie/User-Agent headers TikTok demands (a direct browser socket dies with an immediate
1006), so `/v1/live` dials TikTok with the ticket headers and pipes raw frames both ways —
the page still owns the protocol (enter-room, heartbeats, ACKs, decode). Offline creators
answer real upgrade requests with the same JSON contract as `/v1/connect`, so no socket is opened
for them. Set TTL_ALLOWED_ORIGINS=http://localhost:3000 before starting the broker to permit the check page. Browser requests from other origins are rejected by default; it
binds loopback by default and should not be exposed publicly with those headers.

The same page can use the Cloudflare Worker implementation of `/v1/connect` and `/v1/live`
by passing the Worker URL in the page query string, for example
`?uniqueId=@creator&apiUrl=https%3A%2F%2Fworker.example.workers.dev`. The rest of this
document describes the Rust broker contract shared by both implementations.
