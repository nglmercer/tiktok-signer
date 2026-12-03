import baseVariant from '@jitl/quickjs-wasmfile-release-sync';
import quickjsWasmModule from './quickjs.wasm';
import {
  newQuickJSWASMModuleFromVariant,
  newVariant,
  shouldInterruptAfterDeadline,
  type QuickJSContext,
  type QuickJSHandle,
  type QuickJSRuntime,
  type QuickJSWASMModule,
} from 'quickjs-emscripten-core';

import BOOTSTRAP_SOURCE from './bootstrap.generated.js';

export const BUNDLE_URL =
  'https://sf16-website-login.neutral.ttwstatic.com/obj/tiktok_web_login_static/webmssdk/1.0.0.388/webmssdk.js';
export const BUNDLE_SHA256 = 'dee22566273d398e074df6db40f39cfd827f6b8efd6fc382de03c44c501299ac';

const VM_TIMEOUT_MS = 2_000;
/// Workers isolates are limited to 128 MiB. The measured signing context needs roughly 31 MiB in
/// the Node benchmark; 64 MiB leaves headroom without permitting a wedge to consume the isolate.
const VM_MEMORY_LIMIT = 64 * 1024 * 1024;
const MAX_RANDOM_BYTES = 8192;

export const PRODUCT = Object.freeze({ fetch: 'fetch', frontier: 'frontier', ws: 'ws' } as const);
export type Product = (typeof PRODUCT)[keyof typeof PRODUCT];

interface Engine {
  runtime: QuickJSRuntime;
  context: QuickJSContext;
  timeoutMs: number;
}

let engineModule: Promise<QuickJSWASMModule> | undefined;
function engine(): Promise<QuickJSWASMModule> {
  return engineModule ??= newQuickJSWASMModuleFromVariant(
    newVariant(baseVariant, { wasmModule: quickjsWasmModule }),
  ).catch((error: unknown) => {
    engineModule = undefined;
    throw error;
  });
}

interface BundleCacheEntry {
  started: number;
  settled: boolean;
  promise: Promise<string>;
}

const PENDING_BUNDLE_MS = 20_000;
let bundleSource: BundleCacheEntry | undefined;
export function loadBundle(): Promise<string> {
  if (bundleSource && (bundleSource.settled || Date.now() - bundleSource.started <= PENDING_BUNDLE_MS)) {
    return bundleSource.promise;
  }

  const promise = fetch(BUNDLE_URL, { signal: AbortSignal.timeout(15_000) })
    .then(async (response) => {
      if (!response.ok) throw new Error(`could not download the signing bundle: HTTP ${response.status}`);
      const source = await response.text();
      if (source.length > 8 * 1024 * 1024) throw new Error('the signing bundle exceeds 8 MiB');
      if (await sha256Hex(source) !== BUNDLE_SHA256) {
        throw new Error('the signing bundle did not match its expected SHA-256');
      }
      return source;
    });
  const entry: BundleCacheEntry = { started: Date.now(), settled: false, promise };
  promise.then(
    () => { entry.settled = true; },
    () => {
      entry.settled = true;
      if (bundleSource === entry) bundleSource = undefined;
    },
  );
  bundleSource = entry;
  return promise;
}

async function sha256Hex(source: string): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(source));
  return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, '0')).join('');
}

function release(engine: Engine): void {
  try { engine.context.dispose(); } catch { /* Already released. */ }
  try { engine.runtime.dispose(); } catch { /* Already released. */ }
}

function bounded<T>(runtime: QuickJSRuntime, call: () => T, timeoutMs = VM_TIMEOUT_MS): T {
  runtime.setInterruptHandler(shouldInterruptAfterDeadline(Date.now() + timeoutMs));
  try {
    return call();
  } finally {
    runtime.removeInterruptHandler();
  }
}

function callGlobal(context: QuickJSContext, name: string, ...args: string[]): string {
  const fn = context.getProp(context.global, name);
  const handles = args.map((arg) => context.newString(arg));
  try {
    const result = context.callFunction(fn, context.undefined, ...handles);
    if (result.error) {
      const error: unknown = context.dump(result.error);
      result.error.dispose();
      throw new Error(describe(error));
    }
    const value = result.value;
    try {
      if (context.typeof(value) !== 'string') throw new Error(`${name} returned no string`);
      return context.getString(value);
    } finally {
      value.dispose();
    }
  } finally {
    fn.dispose();
    for (const handle of handles) handle.dispose();
  }
}

function describe(error: unknown): string {
  if (isRecord(error) && typeof error.message === 'string') return error.message;
  return String(error);
}

function randomBytes(length: number): Uint8Array {
  const bytes = new Uint8Array(length);
  crypto.getRandomValues(bytes);
  return bytes;
}

function startEngine(module: QuickJSWASMModule, timeoutMs: number): Engine {
  const runtime = module.newRuntime();
  runtime.setMemoryLimit(VM_MEMORY_LIMIT);
  let context: QuickJSContext | undefined;
  try {
    context = runtime.newContext();
    const ctx = context;
    const random = ctx.newFunction('__ttl_random_bytes', (count: QuickJSHandle) => {
      const requested = ctx.getNumber(count);
      const length = Number.isFinite(requested) ? Math.max(0, Math.min(MAX_RANDOM_BYTES, Math.floor(requested))) : 0;
      const bytes = randomBytes(length);
      const array = ctx.newArray();
      for (let at = 0; at < length; at += 1) {
        const value = ctx.newNumber(bytes[at] ?? 0);
        ctx.setProp(array, at, value);
        value.dispose();
      }
      return array;
    });
    ctx.setProp(ctx.global, '__ttl_random_bytes', random);
    random.dispose();
    bounded(runtime, () => {
      const result = ctx.evalCode(BOOTSTRAP_SOURCE, 'bootstrap.js');
      if (result.error) {
        const error: unknown = ctx.dump(result.error);
        result.error.dispose();
        throw new Error(`the signing sandbox failed to start: ${describe(error)}`);
      }
      result.value.dispose();
    }, timeoutMs);
    return { runtime, context: ctx, timeoutMs };
  } catch (error) {
    try { context?.dispose(); } catch { /* Partially built. */ }
    runtime.dispose();
    throw error;
  }
}

export interface SignerOptions {
  userAgent: string;
  cookie: string;
  timeoutMs?: number;
}

/// A warm signing context. The Worker keeps one in isolate-global state so subsequent requests do
/// not pay bundle initialization again.
export class CloudflareSigner {
  #engine: Engine | null;

  private constructor(engine: Engine) {
    this.#engine = engine;
  }

  static async create({
    userAgent,
    cookie,
    timeoutMs = VM_TIMEOUT_MS,
  }: SignerOptions): Promise<CloudflareSigner> {
    if (!Number.isFinite(timeoutMs) || timeoutMs <= 0) throw new RangeError('timeoutMs must be a positive number');
    const source = await loadBundle();
    const started = startEngine(await engine(), timeoutMs);
    try {
      const encoded = bounded(started.runtime, () =>
        callGlobal(started.context, 'ttlPrepare', source, JSON.stringify({
          pinned: false,
          userAgent,
          cookie,
        })), timeoutMs);
      const prepared = parseAnswer(encoded);
      if (prepared.error) throw new Error(`the signing bundle failed to load: ${prepared.error}`);
    } catch (error) {
      release(started);
      throw error;
    }
    return new CloudflareSigner(started);
  }

  sign(url: string, product: Product = PRODUCT.ws): string {
    const engine = this.#engine;
    if (!engine) throw new Error('the signer is closed');
    let encoded: string;
    try {
      encoded = bounded(
        engine.runtime,
        () => callGlobal(engine.context, 'ttlSignUrl', url, product),
        engine.timeoutMs,
      );
    } catch (error) {
      throw new Error(`signing failed: ${describe(error)}`);
    }
    const answer = parseAnswer(encoded);
    if (answer.error) throw new Error(`signing failed: ${answer.error}`);
    if (!answer.signed) throw new Error('the signer produced no URL');
    return answer.signed;
  }

  close(): void {
    const engine = this.#engine;
    if (!engine) return;
    this.#engine = null;
    release(engine);
  }
}

interface SignerAnswer {
  error?: string;
  signed?: string;
}

function parseAnswer(encoded: string): SignerAnswer {
  const value: unknown = JSON.parse(encoded);
  if (!isRecord(value)) throw new Error('the signer returned a malformed response');
  return {
    ...(typeof value.error === 'string' ? { error: value.error } : {}),
    ...(typeof value.signed === 'string' ? { signed: value.signed } : {}),
  };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}
