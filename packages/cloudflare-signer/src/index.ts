import {
  IDENTITY,
  PATH,
  SOCKET_HOST,
  socketConfig,
  socketQuery,
} from '../../tiktok-live/src/transport-query.js';
import { USER_AGENT } from '../../tiktok-live/src/user-agent.js';

import { CloudflareSigner, PRODUCT } from './signer.js';

export interface Env {
  API_KEYS?: string;
  /**
   * Base64 of the 32-byte HMAC secret shared with RemakeBackend's
   * `SIGNER_TICKET_SECRET`. When set, `Authorization: Bearer ct1.…`
   * Cloud-account tickets mint the customer identity:
   * `POST /api/v3/signer/tickets` on the Cloud (session + plan checked
   * there, 90 s TTL) issues them; this Worker only verifies. Set as a
   * Worker secret (`wrangler secret put`), never as a `vars` value.
   */
  SIGNER_TICKET_SECRET?: string;
  TTL_SESSION_COOKIE?: string;
  CF_SIGNER_DEBUG?: string;
  ALLOW_UNAUTHENTICATED?: string;
  TTL_ALLOWED_ORIGINS?: string;
  RELAY_MAX_DURATION_MS?: string;
  TTL_RATE_LIMIT?: RateLimit;
}

interface SessionIdentity {
  cookie: string;
  authenticated: boolean;
  deviceId?: string;
}

interface RoomLookup {
  uniqueId: string;
  roomId: string;
  nickname: string;
  status: number;
  isLive: boolean;
}

interface ConnectionDescriptor {
  url: string;
  cookies: string;
  userAgent: string;
}

interface ConnectTicket {
  version: 1;
  uniqueId: string;
  roomId?: string;
  status: 'live' | 'offline';
  connection?: ConnectionDescriptor;
  relayToken?: string;
}

interface LiveSearchRoom {
  uniqueId: string;
  roomId: string;
  nickname: string;
  title: string;
  viewers: number;
}

interface LiveSearchCursor {
  offset: number;
  searchId: string;
}

interface LiveSearchPage {
  rooms: LiveSearchRoom[];
  next: LiveSearchCursor | null;
}

type AuthResult =
  | { ok: true; anonymous: boolean; customer: string; keyFingerprint: string }
  | { ok: false; response: Response };

interface SnapshotTicket {
  version: 1;
  uniqueId: string;
  roomId?: string;
  status: 'live' | 'offline';
  roomInfo?: unknown;
  gifts?: unknown[];
}

const GUEST_BOOTSTRAP_URL = 'https://www.tiktok.com/live';
const TIKTOK_ORIGIN = 'https://www.tiktok.com';
const ROOM_STATUS_LIVE = 2;
const FALLBACK_DEVICE_ID = '7300000000000000001';
const MAX_UNIQUE_ID_LENGTH = 24;
const MAX_RELAY_BUFFERED_BYTES = 32 * 1024 * 1024;
const MAX_JSON_BODY_BYTES = 16 * 1024;
const RATE_LIMIT_WINDOW_MS = 60_000;
const RATE_COST_CONNECT = 2;
const RATE_COST_LIVE = 10;
const RATE_COST_DISCOVERY = 1;
const LIVE_SEARCH_OFFSET_MAX = 10_000;
const LIVE_SEARCH_KEYWORD_MAX = 64;
const LIVE_SEARCH_KEYWORD_FALLBACK = 'live';
const LIVE_SEARCH_CACHE_MS = 15_000;
const MAX_SEARCH_BODY_BYTES = 1024 * 1024;
const DEFAULT_RELAY_MAX_DURATION_MS = 5 * 60_000;
const MIN_RELAY_MAX_DURATION_MS = 30_000;
const MAX_RELAY_MAX_DURATION_MS = 30 * 60_000;
const RELAY_TOKEN_TTL_MS = 90_000;

interface AsyncCacheEntry<T> {
  started: number;
  settled: boolean;
  promise: Promise<T>;
}

const PENDING_BOOTSTRAP_MS = 20_000;
const PENDING_SIGNER_MS = 25_000;
const guestIdentities = new Map<string, AsyncCacheEntry<SessionIdentity>>();
const signers = new Map<string, AsyncCacheEntry<CloudflareSigner>>();
const roomCache = new Map<string, { expires: number; room: RoomLookup }>();
const giftCache = new Map<string, { expires: number; gifts: unknown[] }>();
const searchCache = new Map<string, { expires: number; page: LiveSearchPage }>();
const counters = new Map<string, number>();
let activeRelayConnections = 0;

function incrementCounter(name: string, amount = 1): void {
  counters.set(name, (counters.get(name) ?? 0) + amount);
}

function renderMetrics(): string {
  const lines = ['# ttl_cloudflare_worker_metrics isolate-local'];
  for (const [name, value] of [...counters.entries()].sort(([left], [right]) => left.localeCompare(right))) {
    lines.push(`# TYPE ${name} counter`, `${name} ${value}`);
  }
  lines.push('# TYPE active_relay_connections gauge', `active_relay_connections ${activeRelayConnections}`);
  return `${lines.join('\n')}\n`;
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const origin = request.headers.get('origin');
    if (origin && !originAllowed(env, origin)) return new Response(null, { status: 403 });
    if (request.method === 'OPTIONS' && !origin) return new Response(null, { status: 403 });
    const response = await route(request, env);
    response.headers.set('cache-control', 'no-store');
    if (origin) {
      response.headers.set('access-control-allow-origin', origin);
      response.headers.append('vary', 'Origin');
    }
    return response;
  },
};

async function route(request: Request, env: Env): Promise<Response> {
    if (request.method === 'OPTIONS') return cors(new Response(null, { status: 204 }));

    const url = new URL(request.url);
    try {
      if (url.pathname === '/healthz') {
        return cors(json({ status: 'ok' }));
      }
      if (url.pathname === '/readyz') {
        // Worker initialization is lazy and isolate-local; unlike the long-lived Rust broker there
        // is no single warm signer process to report on before the first request.
        return cors(json({ status: 'ok', mode: 'serverless-lazy' }));
      }
      if (url.pathname === '/metrics') {
        return cors(new Response(renderMetrics(), {
          headers: { 'content-type': 'text/plain; version=0.0.4; charset=utf-8' },
        }));
      }
      if (url.pathname === '/v1/connect' && request.method === 'POST') {
        return cors(await connect(request, env));
      }
      if (url.pathname === '/v1/snapshot' && request.method === 'POST') {
        return cors(await snapshot(request, env));
      }
      if (url.pathname === '/v1/discovery/channels' && request.method === 'GET') {
        return cors(await discoveryChannels(request, env));
      }
      if (url.pathname === '/v1/live' && request.method === 'GET') {
        return cors(await live(request, env));
      }
      if (url.pathname === '/debug/benchmark' && env.CF_SIGNER_DEBUG === 'true') {
        return cors(await benchmark(request, env));
      }
      return cors(errorResponse(404, 'NOT_FOUND', 'route not found', false));
    } catch (error) {
      return cors(errorForException(error));
    }
}

async function readJsonBody(request: Request): Promise<unknown> {
  const declared = Number(request.headers.get('content-length') ?? '0');
  if (declared > MAX_JSON_BODY_BYTES) {
    throw new PublicError(413, 'PAYLOAD_TOO_LARGE', 'JSON body exceeds the 16 KiB limit', false);
  }
  const reader = request.body?.getReader();
  if (!reader) {
    throw new PublicError(400, 'INVALID_UNIQUE_ID', 'uniqueId must be a valid TikTok username', false);
  }
  const chunks: Uint8Array[] = [];
  let total = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    total += value.byteLength;
    if (total > MAX_JSON_BODY_BYTES) {
      throw new PublicError(413, 'PAYLOAD_TOO_LARGE', 'JSON body exceeds the 16 KiB limit', false);
    }
    chunks.push(value);
  }
  const bytes = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, offset);
    offset += chunk.byteLength;
  }
  try {
    return JSON.parse(new TextDecoder().decode(bytes));
  } catch {
    throw new PublicError(400, 'INVALID_UNIQUE_ID', 'uniqueId must be a valid TikTok username', false);
  }
}

async function rateLimitResponse(
  request: Request,
  env: Env,
  delta: number,
): Promise<Response | null> {
  const limiter = env.TTL_RATE_LIMIT;
  if (!limiter) return null;
  const ip = request.headers.get('cf-connecting-ip')?.trim() || 'unknown';
  // Credential-present calls (API key or Cloud-account ticket) are limited
  // per credential, not per shared egress IP; anonymous demo traffic stays
  // per-IP. The fingerprint is a hash, never the credential itself.
  const bearer = (request.headers.get('authorization') ?? '').replace(/^Bearer\s+/i, '');
  const key = bearer ? `live-cred:${await apiKeyFingerprint(bearer)}` : `live-demo:${ip}`;
  let outcome: RateLimitOutcome;
  try {
    outcome = await limiter.limit({ key, delta });
  } catch {
    return errorResponse(503, 'RATE_LIMIT_UNAVAILABLE', 'rate limiting is temporarily unavailable', true, RATE_LIMIT_WINDOW_MS);
  }
  if (!outcome.success) {
    return errorResponse(429, 'RATE_LIMITED', 'too many LIVE connection requests from this network', true, RATE_LIMIT_WINDOW_MS);
  }
  return null;
}

async function discoveryChannels(request: Request, env: Env): Promise<Response> {
  const limited = await rateLimitResponse(request, env, RATE_COST_DISCOVERY);
  if (limited) return limited;
  const auth = await authenticate(request, env);
  if (!auth.ok) return auth.response;

  const url = new URL(request.url);
  // Mirrors `normalize_live_keyword` in the desktop client: TikTok answers an
  // empty query with `search_nil_item: empty_query`, so browse falls back to a
  // generic term, and over-long input truncates rather than erroring.
  const rawKeyword = (url.searchParams.get('keyword') ?? '').trim();
  const keyword = [...(rawKeyword || LIVE_SEARCH_KEYWORD_FALLBACK)].slice(0, LIVE_SEARCH_KEYWORD_MAX).join('');

  const rawCursor = url.searchParams.get('cursor');
  let cursor: LiveSearchCursor | null = null;
  if (rawCursor !== null && rawCursor !== '') {
    cursor = parseSearchCursor(rawCursor);
    if (!cursor) {
      return errorResponse(400, 'INVALID_CURSOR', 'cursor is not a continuation this service issued', false);
    }
  }

  incrementCounter('discovery_channels_requests_total');
  const page = await withGuestSessionRetry(env, auth.anonymous, 'discovery', (identity) =>
    cachedLiveSearch(keyword, cursor, identity.cookie));
  incrementCounter('discovery_channels_success_total');
  return json({
    version: 1,
    rooms: page.rooms,
    nextCursor: page.next ? formatSearchCursor(page.next) : null,
  });
}

// Opaque continuation token: `<offset>:<searchId>`. Not security-sensitive — a
// forged cursor only makes TikTok answer an empty or refused page — but it is
// validated so junk never reaches the upstream query string.
function parseSearchCursor(raw: string): LiveSearchCursor | null {
  if (raw.length > 300) return null;
  const separator = raw.indexOf(':');
  if (separator <= 0) return null;
  const offset = Number(raw.slice(0, separator));
  const searchId = raw.slice(separator + 1);
  if (!Number.isInteger(offset) || offset <= 0 || offset > LIVE_SEARCH_OFFSET_MAX) return null;
  if (!/^[A-Za-z0-9_-]{1,256}$/.test(searchId)) return null;
  return { offset, searchId };
}

function formatSearchCursor(cursor: LiveSearchCursor): string {
  return `${cursor.offset}:${cursor.searchId}`;
}

async function cachedLiveSearch(keyword: string, cursor: LiveSearchCursor | null, cookie: string): Promise<LiveSearchPage> {
  const key = `${keyword.toLowerCase()}::${cursor ? formatSearchCursor(cursor) : 'first'}`;
  const cached = searchCache.get(key);
  if (cached && cached.expires > Date.now()) return cached.page;
  const page = await liveSearch(keyword, cursor, cookie);
  searchCache.set(key, { page, expires: Date.now() + LIVE_SEARCH_CACHE_MS });
  if (searchCache.size > 500) searchCache.clear();
  return page;
}

/// Browse currently-live rooms. This endpoint is verified to not check a
/// signature (`crates/ttl-live-discovery`, 2026-08-18 tamper test), so the
/// worker only proxies it: browsers cannot set the headers TikTok expects,
/// and TikTok answers no CORS origin.
async function liveSearch(keyword: string, cursor: LiveSearchCursor | null, cookie: string): Promise<LiveSearchPage> {
  const response = await fetch(liveSearchUrl(keyword, cursor?.offset ?? 0, cursor?.searchId ?? ''), {
    headers: {
      'user-agent': USER_AGENT,
      referer: 'https://www.tiktok.com/',
      origin: 'https://www.tiktok.com',
      ...(cookie ? { cookie } : {}),
    },
    signal: AbortSignal.timeout(10_000),
  });
  if (!response.ok) {
    throw new PublicError(502, 'DISCOVERY_FAILED', `TikTok live search returned HTTP ${response.status}`, true);
  }
  const text = await readBoundedText(response, MAX_SEARCH_BODY_BYTES);
  let body: unknown;
  try {
    body = JSON.parse(text);
  } catch {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search returned invalid JSON', true);
  }
  return interpretLiveSearchPage(body, cursor);
}

async function readBoundedText(response: Response, limit: number): Promise<string> {
  const declared = Number(response.headers.get('content-length') ?? '0');
  if (declared > limit) {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search response exceeded the size limit', true);
  }
  const reader = response.body?.getReader();
  if (!reader) {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search returned no body', true);
  }
  const chunks: Uint8Array[] = [];
  let total = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    total += value.byteLength;
    if (total > limit) {
      throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search response exceeded the size limit', true);
    }
    chunks.push(value);
  }
  const bytes = new Uint8Array(total);
  let written = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, written);
    written += chunk.byteLength;
  }
  return new TextDecoder().decode(bytes);
}

// Query shape mirrored from `ttl_live_discovery::live_search_url`: a line-continued
// or reordered variant is answered by TikTok with a body that carries no data.
function liveSearchUrl(keyword: string, offset: number, searchId: string): string {
  const pairs: Array<[string, string]> = [
    ['aid', '1988'],
    ['app_language', 'en'],
    ['app_name', 'tiktok_web'],
    ['browser_language', 'en-US'],
    ['browser_name', 'Mozilla'],
    ['browser_platform', 'Linux x86_64'],
    ['browser_version', '5.0 (X11)'],
    ['cookie_enabled', 'true'],
    ['count', '20'],
    ['device_platform', 'web_pc'],
    ['focus_state', 'true'],
    ['from_page', 'search'],
    ['history_len', '4'],
    ['is_fullscreen', 'false'],
    ['is_page_visible', 'true'],
    ['keyword', keyword],
    ['offset', String(offset)],
    ['os', 'linux'],
    ['priority_region', ''],
    ['referer', ''],
    ['region', 'US'],
    ['screen_height', '1080'],
    ['screen_width', '1920'],
    ['search_id', searchId],
  ];
  const query = pairs.map(([name, value]) => `${name}=${percentEncode(value)}`).join('&');
  return `https://www.tiktok.com/api/search/live/full/?${query}&tz_name=America%2FNew_York&webcast_language=en`;
}

// Percent-encode UTF-8 bytes, leaving only the unreserved set intact — the exact
// rule of the Rust implementation, which `encodeURIComponent` does not match
// (it leaves !'()* unescaped).
function percentEncode(value: string): string {
  let out = '';
  for (const byte of new TextEncoder().encode(value)) {
    const unreserved = (byte >= 0x41 && byte <= 0x5a) || (byte >= 0x61 && byte <= 0x7a)
      || (byte >= 0x30 && byte <= 0x39) || byte === 0x2d || byte === 0x5f || byte === 0x2e || byte === 0x7e;
    out += unreserved ? String.fromCharCode(byte) : `%${byte.toString(16).toUpperCase().padStart(2, '0')}`;
  }
  return out;
}

// Port of `ttl_live_discovery::interpret_live_search_page`: pagination is
// server-driven — the continuation propagates the server cursor and the first
// page's impression id, because offset-only repeats are answered with empty pages.
function interpretLiveSearchPage(body: unknown, previous: LiveSearchCursor | null): LiveSearchPage {
  if (!isRecord(body)) {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search returned invalid JSON', true);
  }
  let more: boolean;
  const hasMore = body['has_more'];
  if (typeof hasMore === 'boolean') {
    more = hasMore;
  } else if (typeof hasMore === 'number' && (hasMore === 0 || hasMore === 1)) {
    more = hasMore === 1;
  } else if (hasMore === undefined) {
    // Legacy non-paginated response; no continuation is asserted.
    more = false;
  } else {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search returned an invalid has_more', true);
  }

  // A terminal continuation may omit data entirely. The exception does not
  // apply to unstructured first-page bodies or to refusals that omit data.
  const rooms = previous !== null
    && body['data'] === undefined
    && body['status_code'] === 0
    && hasMore !== undefined
    && !more
    ? []
    : interpretLiveSearch(body);

  let next: LiveSearchCursor | null = null;
  if (more) {
    const rawCursor = body['cursor'];
    const offset = typeof rawCursor === 'number' && Number.isSafeInteger(rawCursor)
      ? rawCursor
      : typeof rawCursor === 'string' && /^\d+$/.test(rawCursor)
        ? Number(rawCursor)
        : undefined;
    if (offset === undefined) {
      throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search continuation is missing its cursor', true);
    }
    if (offset <= (previous?.offset ?? 0)) {
      throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search cursor did not advance', true);
    }
    let searchId = previous?.searchId ?? '';
    if (!searchId) {
      const logPb = isRecord(body['log_pb']) ? body['log_pb'] : {};
      const imprId = stringValue(logPb['impr_id']);
      if (!imprId || imprId.length > 256) {
        throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search continuation is missing its search id', true);
      }
      searchId = imprId;
    }
    next = { offset, searchId };
  }
  return { rooms, next };
}

// Parser ported from `ttl_live_discovery::interpret_live_search_value`: each item
// nests the room as a JSON string under `live_info.raw_data`, and only status 2
// counts as broadcasting.
function interpretLiveSearch(body: unknown): LiveSearchRoom[] {
  if (!isRecord(body)) {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search returned invalid JSON', true);
  }
  // TikTok sometimes answers HTTP 200 with a login/rate-limit refusal in
  // status_code; do not turn that into an empty list of rooms.
  const statusCode = numberValue(body.status_code);
  if (statusCode && statusCode !== 0) {
    const message = stringValue(body.status_msg) ?? 'request refused';
    throw classifyRefusal(`status_code=${statusCode}: ${message}`);
  }
  if (!Array.isArray(body.data)) {
    // A declared nil result (`search_nil_info`) is an empty page, not a shape
    // change: TikTok omits the data array entirely when nothing matched.
    if (isRecord(body.search_nil_info)) return [];
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok live search response has no data array', true);
  }
  const rooms: LiveSearchRoom[] = [];
  for (const item of body.data) {
    if (!isRecord(item) || !isRecord(item['live_info']) || typeof item['live_info']['raw_data'] !== 'string') continue;
    let room: unknown;
    try {
      room = JSON.parse(item['live_info']['raw_data']);
    } catch {
      continue;
    }
    if (!isRecord(room) || numberValue(room['status']) !== ROOM_STATUS_LIVE) continue;
    const owner = isRecord(room['owner']) ? room['owner'] : {};
    const uniqueId = stringValue(owner['display_id']) ?? '';
    const roomId = idValue(room['id_str']);
    if (!uniqueId || !roomId || roomId === '0') continue;
    rooms.push({
      uniqueId,
      roomId,
      nickname: stringValue(owner['nickname']) ?? '',
      title: stringValue(room['title']) ?? '',
      viewers: numberValue(room['user_count']) ?? 0,
    });
  }
  rooms.sort((left, right) => right.viewers - left.viewers);
  return rooms;
}

async function connect(request: Request, env: Env): Promise<Response> {
  const limited = await rateLimitResponse(request, env, RATE_COST_CONNECT);
  if (limited) return limited;
  const auth = await authenticate(request, env);
  if (!auth.ok) return auth.response;

  const input = await readJsonBody(request);
  const uniqueId = normalizeUniqueId(isRecord(input) ? input.uniqueId : undefined);
  if (!uniqueId) {
    return errorResponse(400, 'INVALID_UNIQUE_ID', 'uniqueId must be a valid TikTok username', false);
  }

  incrementCounter('connect_requests_total');
  const ticket = await connectTicket(uniqueId, env, auth.anonymous, auth.customer, auth.keyFingerprint);
  incrementCounter(ticket.status === 'live' ? 'connect_success_total' : 'connect_offline_total');
  return json(ticket);
}

async function snapshot(request: Request, env: Env): Promise<Response> {
  const limited = await rateLimitResponse(request, env, RATE_COST_CONNECT);
  if (limited) return limited;
  const auth = await authenticate(request, env);
  if (!auth.ok) return auth.response;

  const input = await readJsonBody(request);
  const uniqueId = normalizeUniqueId(isRecord(input) ? input.uniqueId : undefined);
  if (!uniqueId) {
    return errorResponse(400, 'INVALID_UNIQUE_ID', 'uniqueId must be a valid TikTok username', false);
  }
  incrementCounter('snapshot_requests_total');
  const ticket = await snapshotTicket(uniqueId, env, auth.anonymous);
  incrementCounter(ticket.status === 'live' ? 'snapshot_success_total' : 'snapshot_offline_total');
  return json(ticket);
}

async function withGuestSessionRetry<T>(
  env: Env,
  anonymous: boolean,
  operationName: string,
  operation: (identity: SessionIdentity) => Promise<T>,
): Promise<T> {
  const configured = Boolean(env.TTL_SESSION_COOKIE?.trim());
  const first = await sessionIdentity(env);
  assertAnonymousIdentity(first, anonymous, operationName);
  try {
    return await operation(first);
  } catch (error) {
    if (configured || !(error instanceof PublicError) || error.code !== 'SESSION_EXPIRED') throw error;
    incrementCounter('session_expired_total');
    invalidateGuestIdentity(first);
    const second = await sessionIdentity(env);
    assertAnonymousIdentity(second, anonymous, operationName);
    return operation(second);
  }
}

function assertAnonymousIdentity(identity: SessionIdentity, anonymous: boolean, operationName: string): void {
  if (anonymous && identity.authenticated) {
    throw new PublicError(
      500,
      'INTERNAL_ERROR',
      `unauthenticated ${operationName} access cannot use an authenticated TikTok session`,
      false,
    );
  }
}

function invalidateGuestIdentity(identity: SessionIdentity): void {
  guestIdentities.delete('guest');
  signers.delete(`${USER_AGENT}\n${identity.cookie}`);
  roomCache.clear();
  giftCache.clear();
}

async function snapshotTicket(uniqueId: string, env: Env, anonymous: boolean): Promise<SnapshotTicket> {
  return withGuestSessionRetry(env, anonymous, 'snapshot', async (identity) => {
  const room = await cachedRoomLookup(uniqueId, identity.cookie);
  if (!room.isLive) {
    return { version: 1, uniqueId, status: 'offline' };
  }
  let roomInfo: unknown;
  try {
    roomInfo = await fetchRoomInfo(room.roomId, identity.cookie);
  } catch (error) {
    if (error instanceof RoomFinishedError) {
      return { version: 1, uniqueId, roomId: room.roomId, status: 'offline' };
    }
    throw error;
  }
  if (numberValue((roomInfo as Record<string, unknown>).status) !== ROOM_STATUS_LIVE) {
    return { version: 1, uniqueId, roomId: room.roomId, status: 'offline' };
  }
  return {
    version: 1,
    uniqueId,
    roomId: room.roomId,
    status: 'live',
    roomInfo,
    gifts: await cachedGiftList(room.roomId, identity.cookie),
  };
  });
}

async function connectTicket(uniqueId: string, env: Env, anonymous: boolean, customer: string, keyFingerprint: string): Promise<ConnectTicket> {
  return withGuestSessionRetry(env, anonymous, 'ticket', async (identity) => {
  const room = await cachedRoomLookup(uniqueId, identity.cookie);
  if (!room.isLive) {
    return {
      version: 1,
      uniqueId,
      status: 'offline',
    };
  }

  const jar = parseCookies(identity.cookie);
  const deviceId = identity.deviceId || jar.get('tt_webid_v2') || jar.get('tt_webid') || FALLBACK_DEVICE_ID;
  const config = socketConfig({
    roomId: room.roomId,
    deviceId,
    identity: IDENTITY.audience,
    socketHost: SOCKET_HOST.global,
  });
  const unsignedUrl = `${config.socketHost}${PATH.wsReuseSupplement}?${socketQuery(config)}`;
  const signer = await signerFor(identity.cookie);
  const signedUrl = signer.sign(unsignedUrl, PRODUCT.ws);
  validateSignedSocketUrl(signedUrl, room.roomId);

  return {
    version: 1,
    uniqueId,
    roomId: room.roomId,
    status: 'live',
    connection: {
      url: signedUrl,
      cookies: identity.cookie,
      userAgent: USER_AGENT,
    },
    relayToken: await issueRelayToken(env, customer, uniqueId, keyFingerprint),
  };
  });
}

async function live(request: Request, env: Env): Promise<Response> {
  if (!isWebSocketUpgrade(request)) {
    return errorResponse(426, 'UPGRADE_REQUIRED', 'GET /v1/live needs a WebSocket client', false);
  }

  const url = new URL(request.url);
  const uniqueId = normalizeUniqueId(
    url.searchParams.get('uniqueId')
      ?? url.searchParams.get('unique_id')
      ?? url.searchParams.get('handle')
      ?? url.searchParams.get('id')
      ?? undefined,
  );
  if (!uniqueId) {
    return errorResponse(400, 'INVALID_UNIQUE_ID', 'uniqueId must be a valid TikTok username', false);
  }

  const limited = await rateLimitResponse(request, env, RATE_COST_LIVE);
  if (limited) return limited;

  const relayToken = url.searchParams.get('relayToken') ?? url.searchParams.get('relay_token') ?? undefined;
  const auth = relayToken && !request.headers.get('authorization')
    ? await authenticateRelayToken(env, relayToken, uniqueId)
    : await authenticate(request, env);
  if (!auth.ok) return auth.response;

  incrementCounter('live_requests_total');
  const ticket = await connectTicket(uniqueId, env, auth.anonymous, auth.customer, auth.keyFingerprint);
  if (ticket.status === 'offline') {
    incrementCounter('live_offline_total');
    return json(ticket);
  }
  if (!ticket.connection || !ticket.roomId) {
    throw new PublicError(500, 'INTERNAL_ERROR', 'live ticket is missing its descriptor', false);
  }
  const tiktok = await dialTikTok(ticket.connection);
  const pair = new WebSocketPair();
  const browser = pair[1];
  browser.accept({ allowHalfOpen: true });
  browser.binaryType = 'arraybuffer';
  activeRelayConnections += 1;
  incrementCounter('live_upgrade_success_total');
  pipeRelay(browser, tiktok, relayMaxDurationMs(env));
  return new Response(null, { status: 101, webSocket: pair[0] });
}

function isWebSocketUpgrade(request: Request): boolean {
  const upgrade = request.headers.get('upgrade')?.toLowerCase() === 'websocket';
  const connection = (request.headers.get('connection') ?? '')
    .split(',')
    .some((token) => token.trim().toLowerCase() === 'upgrade');
  return upgrade && connection;
}

async function dialTikTok(descriptor: ConnectionDescriptor): Promise<WebSocket> {
  const upgradeUrl = descriptor.url.replace(/^wss:/i, 'https:').replace(/^ws:/i, 'http:');
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 15_000);
  let response: Response;
  try {
    response = await fetch(upgradeUrl, {
      headers: {
        upgrade: 'websocket',
        cookie: descriptor.cookies,
        'user-agent': descriptor.userAgent,
        origin: TIKTOK_ORIGIN,
      },
      signal: controller.signal,
    });
  } catch {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok LIVE socket could not be opened', true);
  } finally {
    clearTimeout(timer);
  }
  if (!response.webSocket) {
    throw new PublicError(
      502,
      'DISCOVERY_FAILED',
      `TikTok LIVE socket refused the upgrade (HTTP ${response.status})`,
      true,
    );
  }
  const socket = response.webSocket;
  socket.binaryType = 'arraybuffer';
  return socket;
}

function relayMaxDurationMs(env: Env): number {
  const configured = Number(env.RELAY_MAX_DURATION_MS ?? '');
  if (!Number.isFinite(configured) || configured <= 0) return DEFAULT_RELAY_MAX_DURATION_MS;
  return Math.max(MIN_RELAY_MAX_DURATION_MS, Math.min(MAX_RELAY_MAX_DURATION_MS, Math.floor(configured)));
}

function pipeRelay(browser: WebSocket, tiktok: WebSocket, maxDurationMs: number): void {
  let closing = false;
  const maxDurationTimer = setTimeout(() => closeBoth(1001, 'relay time limit'), maxDurationMs);
  const closeBoth = (code: number, reason: string) => {
    if (closing) return;
    closing = true;
    activeRelayConnections = Math.max(0, activeRelayConnections - 1);
    incrementCounter('relay_connections_closed_total');
    clearTimeout(maxDurationTimer);
    for (const socket of [browser, tiktok]) {
      try { socket.close(code, reason); } catch { /* Already closed. */ }
    }
  };
  const forward = (target: WebSocket) => (event: MessageEvent) => {
    if (closing) return;
    try {
      target.send(event.data);
      incrementCounter('relay_frames_total');
      if (target.bufferedAmount > MAX_RELAY_BUFFERED_BYTES) {
        incrementCounter('relay_backpressure_closures_total');
        closeBoth(1009, 'relay backpressure');
      }
    } catch {
      incrementCounter('relay_errors_total');
      closeBoth(1011, 'relay send failed');
    }
  };

  browser.addEventListener('message', forward(tiktok));
  tiktok.addEventListener('message', forward(browser));
  browser.addEventListener('close', () => closeBoth(1000, 'browser closed'));
  tiktok.addEventListener('close', () => closeBoth(1000, 'tiktok closed'));
  browser.addEventListener('error', () => closeBoth(1011, 'browser error'));
  tiktok.addEventListener('error', () => closeBoth(1011, 'tiktok error'));
  tiktok.accept({ allowHalfOpen: true });
}

async function benchmark(request: Request, env: Env): Promise<Response> {
  const auth = await authenticate(request, env);
  if (!auth.ok) return auth.response;

  const url = new URL(request.url);
  const iterations = Math.max(1, Math.min(50, Number(url.searchParams.get('iterations') ?? '20') || 20));
  const cookie = env.TTL_SESSION_COOKIE?.trim() ?? '';
  const signer = await signerFor(cookie);
  const sample = `${SOCKET_HOST.global}${PATH.wsReuseSupplement}?${socketQuery(socketConfig({
    roomId: '1234567890123456789',
    deviceId: FALLBACK_DEVICE_ID,
  }))}`;

  let signed = signer.sign(sample, PRODUCT.ws);
  const times: number[] = [];
  for (let index = 0; index < iterations; index += 1) {
    const started = performance.now();
    signed = signer.sign(sample, PRODUCT.ws);
    times.push(performance.now() - started);
  }
  times.sort((left, right) => left - right);
  const percentile = (portion: number) => times[Math.min(times.length - 1, Math.floor(times.length * portion))] ?? 0;
  return json({
    iterations,
    milliseconds: {
      min: round(times[0] ?? 0),
      p50: round(percentile(0.5)),
      p95: round(percentile(0.95)),
      max: round(times[times.length - 1] ?? 0),
    },
    signature: {
      hasGnarly: signed.includes('&X-Gnarly='),
      bytes: signed.length,
    },
    note: 'local wall-clock measurements inside this isolate, not Cloudflare billable CPU telemetry',
  });
}

function validateSignedSocketUrl(raw: string, roomId: string): void {
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    throw new PublicError(502, 'SIGN_FAILED', 'signer returned a malformed WebSocket URL', true);
  }
  const validHost = url.hostname === 'webcast-ws.tiktok.com'
    || url.hostname === 'webcast-ws.us.tiktok.com'
    || url.hostname === 'webcast-ws.eu.tiktok.com';
  if (url.protocol !== 'wss:' || !validHost || url.pathname !== PATH.wsReuseSupplement) {
    throw new PublicError(502, 'SIGN_FAILED', 'signer returned an unexpected WebSocket endpoint', true);
  }
  if (url.searchParams.get('room_id') !== roomId || !url.searchParams.get('X-Gnarly')) {
    throw new PublicError(502, 'SIGN_FAILED', 'signer returned a descriptor missing its room or signature', true);
  }
}

interface AccountTicketClaims {
  v: number;
  sub: string;
  plan: string;
  iat: number;
  exp: number;
  jti: string;
}

function ticketSecretBytes(env: Env): Uint8Array<ArrayBuffer> | null {
  const raw = env.SIGNER_TICKET_SECRET?.trim();
  if (!raw) return null;
  try {
    const binary = atob(raw);
    const bytes = new Uint8Array(new ArrayBuffer(binary.length));
    for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
    return bytes.length === 32 ? bytes : null;
  } catch {
    return null;
  }
}

/// Verifies a RemakeBackend `ct1` account ticket: HMAC-SHA256 over
/// `ct1.<payload>` with the shared secret, then expiry. Mirrors
/// `crates/cloud-api/src/signer.rs` (`mint`/`verify`) exactly.
async function verifyAccountTicket(env: Env, token: string): Promise<AccountTicketClaims | null> {
  const secret = ticketSecretBytes(env);
  if (!secret) return null;
  const parts = token.split('.');
  if (parts.length !== 3 || parts[0] !== 'ct1') return null;
  const payloadB64 = parts[1] ?? '';
  const mac = base64UrlDecode(parts[2] ?? '');
  if (!mac) return null;
  const key = await crypto.subtle.importKey('raw', secret, { name: 'HMAC', hash: 'SHA-256' }, false, ['verify']);
  const valid = await crypto.subtle.verify(
    'HMAC',
    key,
    mac as BufferSource,
    new TextEncoder().encode(`ct1.${payloadB64}`),
  );
  if (!valid) return null;
  const payload = base64UrlDecode(payloadB64);
  if (!payload) return null;
  try {
    const body: unknown = JSON.parse(new TextDecoder().decode(payload));
    if (!isRecord(body) || body.v !== 1 || typeof body.sub !== 'string' || !body.sub) return null;
    if (typeof body.exp !== 'number' || !Number.isFinite(body.exp) || body.exp * 1000 <= Date.now()) return null;
    return {
      v: 1,
      sub: body.sub,
      plan: typeof body.plan === 'string' ? body.plan : 'free',
      iat: typeof body.iat === 'number' ? body.iat : 0,
      exp: body.exp,
      jti: typeof body.jti === 'string' ? body.jti : '',
    };
  } catch {
    return null;
  }
}

async function authenticate(request: Request, env: Env): Promise<AuthResult> {
  // Cloud-account tickets first: a `ct1.…` bearer is never an API key and
  // never anonymous access. Minting (session, plan, throttle) happened on
  // RemakeBackend; here we only verify the 90-second ticket.
  const header = request.headers.get('authorization') ?? '';
  const bearer = header.startsWith('Bearer ') ? header.slice('Bearer '.length) : '';
  if (bearer.startsWith('ct1.')) {
    if (!ticketSecretBytes(env)) {
      return { ok: false, response: errorResponse(401, 'INVALID_ACCOUNT_TICKET', 'account tickets are not accepted by this deployment', false) };
    }
    const claims = await verifyAccountTicket(env, bearer);
    if (!claims) {
      return { ok: false, response: errorResponse(401, 'INVALID_ACCOUNT_TICKET', 'account ticket is invalid or expired', false) };
    }
    return { ok: true, anonymous: false, customer: `acct:${claims.sub}`, keyFingerprint: `acct:${claims.sub}` };
  }
  const keys = parseApiKeys(env.API_KEYS);
  if (keys.size === 0) {
    // A workers.dev route is public by default. Unlike the loopback-first Rust broker, anonymous
    // operation must therefore be an explicit deployment choice rather than the accidental default.
    if (env.ALLOW_UNAUTHENTICATED === 'true') return { ok: true, anonymous: true, customer: 'anonymous', keyFingerprint: 'anonymous' };
    return {
      ok: false,
      response: errorResponse(
        401,
        'AUTHENTICATION_REQUIRED',
        'API_KEYS or a SIGNER_TICKET_SECRET-verified account ticket must be configured, or ALLOW_UNAUTHENTICATED must explicitly be true',
        false,
      ),
    };
  }
  const token = bearer;
  if (!token) {
    return { ok: false, response: errorResponse(401, 'AUTHENTICATION_REQUIRED', 'authentication is required', false) };
  }
  if (!keys.has(token)) {
    return { ok: false, response: errorResponse(401, 'INVALID_API_KEY', 'API key is invalid', false) };
  }
  return { ok: true, anonymous: false, customer: keys.get(token) ?? 'default', keyFingerprint: await apiKeyFingerprint(token) };
}

async function authenticateRelayToken(env: Env, token: string, uniqueId: string): Promise<AuthResult> {
  const keys = parseApiKeys(env.API_KEYS);
  if (keys.size === 0 && env.ALLOW_UNAUTHENTICATED !== 'true' && !ticketSecretBytes(env)) {
    return {
      ok: false,
      response: errorResponse(
        401,
        'AUTHENTICATION_REQUIRED',
        'API_KEYS or a SIGNER_TICKET_SECRET-verified account ticket must be configured, or ALLOW_UNAUTHENTICATED must explicitly be true',
        false,
      ),
    };
  }
  const verified = await verifyRelayToken(env, token, uniqueId);
  if (!verified) {
    return {
      ok: false,
      response: errorResponse(401, 'INVALID_RELAY_TOKEN', 'relay token is invalid or expired', false),
    };
  }
  return { ok: true, anonymous: keys.size === 0, customer: verified.customer, keyFingerprint: verified.keyFingerprint };
}

async function issueRelayToken(env: Env, customer: string, uniqueId: string, keyFingerprint: string): Promise<string> {
  const payload = new TextEncoder().encode(JSON.stringify({
    v: 1,
    e: Date.now() + RELAY_TOKEN_TTL_MS,
    c: customer,
    u: uniqueId,
    k: keyFingerprint,
  }));
  const key = await relayTokenKey(env);
  const signature = new Uint8Array(await crypto.subtle.sign('HMAC', key, payload));
  return `rt1.${base64UrlEncode(payload)}.${base64UrlEncode(signature)}`;
}

async function verifyRelayToken(env: Env, token: string, uniqueId: string): Promise<{ customer: string; keyFingerprint: string } | null> {
  const parts = token.split('.');
  if (parts.length !== 3 || parts[0] !== 'rt1') return null;
  const payload = base64UrlDecode(parts[1] ?? '');
  const signature = base64UrlDecode(parts[2] ?? '');
  if (!payload || !signature) return null;
  const key = await relayTokenKey(env);
  const valid = await crypto.subtle.verify('HMAC', key, signature, payload);
  if (!valid) return null;
  try {
    const body: unknown = JSON.parse(new TextDecoder().decode(payload));
    if (!isRecord(body) || body.v !== 1 || body.u !== uniqueId) return null;
    if (typeof body.e !== 'number' || !Number.isFinite(body.e) || body.e <= Date.now()) return null;
    if (typeof body.c !== 'string' || !body.c || typeof body.k !== 'string' || !body.k) return null;
    const boundCustomer = await customerForKeyFingerprint(env, body.k);
    return boundCustomer === body.c ? { customer: body.c, keyFingerprint: body.k } : null;
  } catch {
    return null;
  }
}

async function apiKeyFingerprint(key: string): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(key));
  return base64UrlEncode(new Uint8Array(digest));
}

async function customerForKeyFingerprint(env: Env, fingerprint: string): Promise<string | null> {
  // Account-ticket customers carry their Cloud user id as the fingerprint;
  // the relay token's own HMAC (keyed below from the ticket secret) is what
  // authenticates that binding, so it round-trips without an API key row.
  if (fingerprint.startsWith('acct:') && ticketSecretBytes(env)) return fingerprint;
  const keys = parseApiKeys(env.API_KEYS);
  if (keys.size === 0) return fingerprint === 'anonymous' ? 'anonymous' : null;
  let matched: string | null = null;
  for (const [key, customer] of keys) {
    if ((await apiKeyFingerprint(key)) === fingerprint) matched = customer;
  }
  return matched;
}

const relayTokenKeys = new Map<string, Promise<CryptoKey>>();

function relayTokenKey(env: Env): Promise<CryptoKey> {
  // Deriving the HMAC key from the configured key material keeps tokens valid across isolates
  // without storing long-lived relay credentials in a database. Account-ticket deployments key
  // relay tokens from the ticket secret (never the public `anonymous` fallback, which would let
  // anyone forge a relay token); the anonymous fallback is accepted only when anonymous access
  // was explicitly enabled.
  const material = `ttl-live-relay-v1\n${env.API_KEYS ?? env.SIGNER_TICKET_SECRET ?? 'anonymous'}`;
  const cached = relayTokenKeys.get(material);
  if (cached) return cached;
  const key = crypto.subtle.importKey(
    'raw',
    new TextEncoder().encode(material),
    { name: 'HMAC', hash: 'SHA-256' },
    false,
    ['sign', 'verify'],
  );
  relayTokenKeys.set(material, key);
  if (relayTokenKeys.size > 16) relayTokenKeys.clear();
  return key;
}

function base64UrlEncode(bytes: Uint8Array): string {
  let binary = '';
  for (let index = 0; index < bytes.length; index += 1) {
    binary += String.fromCharCode(bytes[index] ?? 0);
  }
  return btoa(binary).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
}

function base64UrlDecode(value: string): Uint8Array<ArrayBuffer> | null {
  if (!/^[A-Za-z0-9_-]+$/.test(value)) return null;
  try {
    const base64 = value.replaceAll('-', '+').replaceAll('_', '/');
    const padded = base64 + '='.repeat((4 - (base64.length % 4)) % 4);
    const binary = atob(padded);
    const bytes = new Uint8Array(binary.length);
    for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
    return bytes;
  } catch {
    return null;
  }
}

function parseApiKeys(raw = ''): Map<string, string> {
  const keys = new Map<string, string>();
  for (const entry of raw.split(',')) {
    const trimmed = entry.trim();
    if (!trimmed) continue;
    const separator = trimmed.indexOf('=');
    if (separator > 0) {
      keys.set(trimmed.slice(0, separator), trimmed.slice(separator + 1).trim() || 'default');
    } else {
      keys.set(trimmed, 'default');
    }
  }
  return keys;
}

async function sessionIdentity(env: Env): Promise<SessionIdentity> {
  const configured = env.TTL_SESSION_COOKIE?.trim();
  if (configured) {
    const jar = parseCookies(configured);
    const deviceId = jar.get('tt_webid_v2') || jar.get('tt_webid');
    return {
      cookie: configured,
      authenticated: jar.has('sessionid'),
      ...(deviceId ? { deviceId } : {}),
    };
  }

  return cachedPromise(
    guestIdentities,
    'guest',
    PENDING_BOOTSTRAP_MS,
    async () => {
      try {
        return await bootstrapGuestIdentity();
      } catch (error) {
        incrementCounter('guest_bootstrap_failures_total');
        throw error;
      }
    },
  );
}

async function bootstrapGuestIdentity(): Promise<SessionIdentity> {
  incrementCounter('guest_bootstrap_total');
  const response = await fetch(GUEST_BOOTSTRAP_URL, {
    headers: {
      'user-agent': USER_AGENT,
      'accept-language': 'en-US,en;q=0.9',
    },
    signal: AbortSignal.timeout(15_000),
  });
  const jar = new Map<string, string>();
  absorbCookies(jar, response);
  await response.arrayBuffer();

  if (response.status === 403 || response.status === 429) {
    throw new PublicError(502, 'TIKTOK_REFUSED', `TikTok refused anonymous guest bootstrap (HTTP ${response.status})`, false);
  }
  if (!response.ok) {
    throw new PublicError(502, 'DISCOVERY_FAILED', `TikTok anonymous guest bootstrap returned HTTP ${response.status}`, true);
  }
  if (!jar.get('ttwid')) {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok anonymous guest bootstrap returned no usable guest identity', true);
  }
  const deviceId = jar.get('tt_webid_v2') || jar.get('tt_webid');
  return {
    cookie: cookieHeader(jar),
    authenticated: false,
    ...(deviceId ? { deviceId } : {}),
  };
}

async function cachedRoomLookup(uniqueId: string, cookie: string): Promise<RoomLookup> {
  const key = uniqueId.toLowerCase();
  const cached = roomCache.get(key);
  if (cached && cached.expires > Date.now()) return cached.room;
  const room = await roomLookup(uniqueId, cookie);
  // Match the broker's coarse TTLs: live tickets may move, while offline state changes less
  // operationally quickly. The cache is isolate-local, which is the expected Workers trade-off.
  roomCache.set(key, {
    room,
    expires: Date.now() + (room.isLive ? 30_000 : 15_000),
  });
  if (roomCache.size > 1_000) roomCache.clear();
  return room;
}

async function roomLookup(uniqueId: string, cookie: string): Promise<RoomLookup> {
  const lookupUrl = `https://www.tiktok.com/api-live/user/room/?aid=1988&sourceType=54&uniqueId=${encodeURIComponent(uniqueId)}`;
  const response = await fetch(lookupUrl, {
    headers: {
      'user-agent': USER_AGENT,
      referer: 'https://www.tiktok.com/',
      ...(cookie ? { cookie } : {}),
    },
    signal: AbortSignal.timeout(10_000),
  });
  if (!response.ok) {
    throw new PublicError(502, 'DISCOVERY_FAILED', `TikTok room lookup returned HTTP ${response.status}`, true);
  }
  let body: unknown;
  try {
    body = await response.json();
  } catch {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok room lookup returned invalid JSON', true);
  }
  if (!isRecord(body)) {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok room lookup returned invalid JSON', true);
  }
  const statusCode = numberValue(body.status_code);
  if (statusCode === 10202) {
    throw new PublicError(404, 'USER_NOT_FOUND', 'TikTok user could not be resolved', false);
  }
  if (statusCode && statusCode !== 0) {
    const message = stringValue(body.status_msg) ?? 'request refused';
    throw classifyRefusal(`status_code=${statusCode}: ${message}`);
  }
  if (!isRecord(body.data) || !isRecord(body.data.user)) {
    throw new PublicError(404, 'USER_NOT_FOUND', 'TikTok user could not be resolved', false);
  }
  const user = body.data.user;
  const liveRoom = isRecord(body.data.liveRoom) ? body.data.liveRoom : {};
  const status = numberValue(user.status) ?? numberValue(liveRoom.status) ?? 0;
  const roomId = idValue(user.roomId);
  return {
    uniqueId: stringValue(user.uniqueId) ?? uniqueId,
    roomId,
    nickname: stringValue(user.nickname) ?? '',
    status,
    isLive: status === ROOM_STATUS_LIVE && roomId !== '' && roomId !== '0',
  };
}

function webcastUrl(path: string, roomId: string): string {
  return `https://webcast.tiktok.com/webcast/${path}/?aid=1988&app_language=en&device_platform=web&room_id=${encodeURIComponent(roomId)}`;
}

async function fetchWebcastJson(path: string, roomId: string, cookie: string): Promise<Record<string, unknown>> {
  const response = await fetch(webcastUrl(path, roomId), {
    headers: {
      'user-agent': USER_AGENT,
      referer: 'https://www.tiktok.com/',
      origin: 'https://www.tiktok.com',
      ...(cookie ? { cookie } : {}),
    },
    signal: AbortSignal.timeout(15_000),
  });
  if (!response.ok) {
    throw new PublicError(502, 'DISCOVERY_FAILED', `TikTok ${path} returned HTTP ${response.status}`, true);
  }
  let body: unknown;
  try {
    body = await response.json();
  } catch {
    throw new PublicError(502, 'DISCOVERY_FAILED', `TikTok ${path} returned invalid JSON`, true);
  }
  if (!isRecord(body)) {
    throw new PublicError(502, 'DISCOVERY_FAILED', `TikTok ${path} returned invalid JSON`, true);
  }
  if (body.status_code !== 0) {
    const statusCode = numberValue(body.status_code) ?? 'unknown';
    const message = stringValue(body.status_msg) ?? stringValue((body.data as Record<string, unknown>)?.message) ?? 'request refused';
    if (message.toLowerCase().includes('room has finished')) throw new RoomFinishedError();
    throw classifyRefusal(`status_code=${statusCode}: ${message}`);
  }
  return body;
}

async function fetchRoomInfo(roomId: string, cookie: string): Promise<unknown> {
  const body = await fetchWebcastJson('room/info', roomId, cookie);
  if (!isRecord(body.data)) {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok room/info response had no data', true);
  }
  const data = body.data;
  const stats = isRecord(data.stats) ? data.stats : {};
  const owner = isRecord(data.owner) ? data.owner : {};
  const follow = isRecord(owner.follow_info) ? owner.follow_info : {};
  return {
    roomId: idValue(data.id_str) || roomId,
    title: stringValue(data.title) ?? '',
    status: numberValue(data.status) ?? 0,
    createTime: numberValue(data.create_time) ?? 0,
    viewerCount: numberValue(data.user_count) ?? 0,
    totalViewers: numberValue(stats.total_user) ?? 0,
    likeCount: numberValue(stats.like_count) ?? 0,
    commentCount: numberValue(stats.comment_count) ?? 0,
    shareCount: numberValue(stats.share_count) ?? 0,
    followCount: numberValue(stats.follow_count) ?? 0,
    coverUrl: firstUrl(data.cover),
    shareUrl: stringValue(data.share_url) ?? '',
    owner: {
      id: idValue(owner.id_str),
      uniqueId: stringValue(owner.display_id) ?? '',
      nickname: stringValue(owner.nickname) ?? '',
      secUid: stringValue(owner.sec_uid) ?? '',
      avatarUrl: firstUrl(owner.avatar_thumb),
      followerCount: numberValue(follow.follower_count) ?? 0,
      followingCount: numberValue(follow.following_count) ?? 0,
    },
  };
}

async function cachedGiftList(roomId: string, cookie: string): Promise<unknown[]> {
  const cached = giftCache.get(roomId);
  if (cached && cached.expires > Date.now()) return cached.gifts;
  const body = await fetchWebcastJson('gift/list', roomId, cookie);
  const data = isRecord(body.data) ? body.data : {};
  if (!Array.isArray(data.gifts)) {
    throw new PublicError(502, 'DISCOVERY_FAILED', 'TikTok gift/list response omitted the gift table', true);
  }
  const rawGifts = data.gifts;
  const gifts = rawGifts.map((gift) => {
    const item = isRecord(gift) ? gift : {};
    return {
      id: numberValue(item.id) ?? 0,
      name: stringValue(item.name) ?? '',
      describe: stringValue(item.describe) ?? '',
      diamondCount: numberValue(item.diamond_count) ?? 0,
      combo: item.combo === true,
      giftType: numberValue(item.type) ?? 0,
      iconUrl: firstUrl(item.icon),
    };
  });
  giftCache.set(roomId, { gifts, expires: Date.now() + 10 * 60_000 });
  if (giftCache.size > 8) {
    const oldest = giftCache.keys().next().value;
    if (oldest) giftCache.delete(oldest);
  }
  return gifts;
}

function firstUrl(value: unknown): string {
  if (!isRecord(value) || !Array.isArray(value.url_list)) return '';
  return typeof value.url_list[0] === 'string' ? value.url_list[0] : '';
}

async function signerFor(cookie: string): Promise<CloudflareSigner> {
  return cachedPromise(
    signers,
    `${USER_AGENT}\n${cookie}`,
    PENDING_SIGNER_MS,
    () => CloudflareSigner.create({ userAgent: USER_AGENT, cookie }),
  );
}

function cachedPromise<T>(
  cache: Map<string, AsyncCacheEntry<T>>,
  key: string,
  pendingMs: number,
  create: () => Promise<T>,
): Promise<T> {
  const current = cache.get(key);
  if (current && (current.settled || Date.now() - current.started <= pendingMs)) {
    return current.promise;
  }

  // If a disconnected client leaves platform cancellation without rejecting the underlying
  // operation, do not let that pending promise become a permanent isolate-local wedge.
  const promise = create();
  const entry: AsyncCacheEntry<T> = { started: Date.now(), settled: false, promise };
  promise.then(
    () => { entry.settled = true; },
    () => {
      entry.settled = true;
      if (cache.get(key) === entry) cache.delete(key);
    },
  );
  cache.set(key, entry);
  return promise;
}

function normalizeUniqueId(value: unknown): string | null {
  if (typeof value !== 'string') return null;
  const input = value.trim();
  if (input.startsWith('@@')) return null;
  const normalized = input.startsWith('@') ? input.slice(1) : input;
  if (!normalized || normalized.length > MAX_UNIQUE_ID_LENGTH) return null;
  if (![...normalized].every((character) => /[a-zA-Z0-9._]/.test(character))) return null;
  return normalized;
}

function parseCookies(raw: string): Map<string, string> {
  const jar = new Map<string, string>();
  for (const part of String(raw).split(';')) {
    const eq = part.indexOf('=');
    if (eq > 0) jar.set(part.slice(0, eq).trim(), part.slice(eq + 1).trim());
  }
  return jar;
}

function cookieHeader(jar: ReadonlyMap<string, string>): string {
  return [...jar].map(([name, value]) => `${name}=${value}`).join('; ');
}

function absorbCookies(jar: Map<string, string>, response: Response): void {
  const headers = response.headers as Headers & { getSetCookie?: () => string[] };
  const lines = typeof headers.getSetCookie === 'function'
    ? headers.getSetCookie()
    : splitSetCookie(headers.get('set-cookie'));
  for (const line of lines) {
    const pair = line.split(';', 1)[0];
    if (pair === undefined) continue;
    const eq = pair.indexOf('=');
    if (eq > 0) jar.set(pair.slice(0, eq).trim(), pair.slice(eq + 1));
  }
}

function splitSetCookie(raw: string | null): string[] {
  if (!raw) return [];
  return raw.split(/,(?=\s*[^=;,]+=[^=;,]+)/).map((part) => part.trim()).filter(Boolean);
}

function classifyRefusal(detail: string): PublicError {
  const lower = detail.toLowerCase();
  if (lower.includes('status_code=2483')
      || lower.includes('status_code=20003')
      || lower.includes('please login your account first')
      || lower.includes("user doesn't login")) {
    return new PublicError(
      502,
      'SESSION_EXPIRED',
      'TikTok session is missing, expired, or insufficient',
      false,
    );
  }
  if (lower.includes('captcha') || lower.includes('prove you are human') || lower.includes('verification required')) {
    return new PublicError(
      502,
      'CHALLENGE_REQUIRED',
      'TikTok requires interactive verification',
      false,
    );
  }
  return new PublicError(502, 'TIKTOK_REFUSED', 'TikTok refused the request', false);
}

function errorForException(error: unknown): Response {
  if (error instanceof PublicError) {
    incrementCounter('request_errors_total');
    if (error.code === 'SESSION_EXPIRED') incrementCounter('session_expired_total');
    if (error.code === 'CHALLENGE_REQUIRED') incrementCounter('challenge_required_total');
    if (error.code === 'TIKTOK_REFUSED') incrementCounter('tiktok_refusals_total');
    return errorResponse(error.status, error.code, error.message, error.retryable);
  }
  const message = error instanceof Error ? error.message : String(error);
  if (message.includes('signing failed') || message.includes('signing bundle')) {
    return errorResponse(502, 'SIGN_FAILED', message, true);
  }
  return errorResponse(500, 'INTERNAL_ERROR', 'internal server error', false);
}

class RoomFinishedError extends Error {}

class PublicError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
    readonly retryable: boolean,
  ) {
    super(message);
  }
}

function errorResponse(status: number, code: string, message: string, retryable: boolean, retryAfterMs?: number): Response {
  const response = json({
    error: {
      code,
      message,
      retryable,
      ...(retryAfterMs === undefined ? {} : { retryAfterMs }),
    },
  }, status);
  if (status === 426) {
    response.headers.set('upgrade', 'websocket');
    response.headers.set('connection', 'upgrade');
  }
  return response;
}

function json(value: unknown, status = 200): Response {
  return new Response(JSON.stringify(value), {
    status,
    headers: { 'content-type': 'application/json; charset=utf-8' },
  });
}

function cors(response: Response): Response {
  response.headers.set('access-control-allow-methods', 'GET, POST, OPTIONS');
  response.headers.set('access-control-allow-headers', 'authorization, content-type, x-request-id');
  response.headers.set('access-control-max-age', '600');
  return response;
}

function originAllowed(env: Env, origin: string): boolean {
  return (env.TTL_ALLOWED_ORIGINS ?? '')
    .split(',')
    .map((value) => value.trim())
    .some((value) => value === '*' || (value === origin && (value.startsWith('https://') || value.startsWith('http://'))));
}

function stringValue(value: unknown): string | undefined {
  return typeof value === 'string' && value ? value : undefined;
}

function numberValue(value: unknown): number | undefined {
  if (typeof value === 'number' && Number.isFinite(value)) return value;
  if (typeof value === 'string' && value && Number.isFinite(Number(value))) return Number(value);
  return undefined;
}

function idValue(value: unknown): string {
  if (typeof value === 'string' && /^\d+$/.test(value)) return value;
  if (typeof value === 'number' && Number.isSafeInteger(value) && value >= 0) return String(value);
  return '';
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function round(value: number): number {
  return Math.round(value * 100) / 100;
}
