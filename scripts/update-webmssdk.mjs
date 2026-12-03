#!/usr/bin/env node

// Download and validate a TikTok webmssdk bundle, then update the runtime pins.
// The script prints hashes and entry-point metadata only; it never prints bundle source,
// signed URLs, cookies, or signature values.

import { createHash } from 'node:crypto';
import { mkdir, readFile, rename, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { inflateRawSync } from 'node:zlib';

const DEFAULT_VERSION = '1.0.0.388';
const MAX_BUNDLE_BYTES = 8 * 1024 * 1024;
const usage = `usage: node scripts/update-webmssdk.mjs [--version ${DEFAULT_VERSION}] [--url URL] [--output webmssdk.js] [--write] [--expected-sha256 HEX]

Without --write the script only downloads and validates the candidate. With --write it atomically
writes the bundle, updates packages/cloudflare-signer/src/signer.ts, and writes a minimal research
identity fixture for the validated bundle.`;

const args = parseArgs(process.argv.slice(2));
if (args.help) {
  console.log(usage);
  process.exit(0);
}
const version = args.version ?? DEFAULT_VERSION;
const url = args.url ?? `https://sf16-website-login.neutral.ttwstatic.com/obj/tiktok_web_login_static/webmssdk/${version}/webmssdk.js`;
const output = path.resolve(args.output ?? 'webmssdk.js');

const response = await fetch(url, { signal: AbortSignal.timeout(30_000) });
if (!response.ok) throw new Error(`bundle download failed with HTTP ${response.status}`);
const bytes = new Uint8Array(await response.arrayBuffer());
if (bytes.length === 0 || bytes.length > MAX_BUNDLE_BYTES) {
  throw new Error(`bundle size ${bytes.length} is outside the 1..${MAX_BUNDLE_BYTES} byte limit`);
}
const sha256 = createHash('sha256').update(bytes).digest('hex');
if (args.expectedSha256 && args.expectedSha256.toLowerCase() !== sha256) {
  throw new Error(`bundle sha256 mismatch: expected ${args.expectedSha256}, got ${sha256}`);
}

const text = new TextDecoder().decode(bytes);
const inspection = inspectBundle(bytes, text);
for (const required of ['frontierSign', 'registerWsSigner']) {
  if (!inspection.vm.exported_entry_points[required]) {
    throw new Error(`unsupported bundle: missing required ${required} VM entry point`);
  }
}

const report = {
  version,
  url,
  output,
  write: args.write,
  sha256,
  bytes: bytes.length,
  entryPoints: inspection.vm.exported_entry_points,
};
console.log(JSON.stringify(report, null, 2));

if (args.write) {
  await mkdir(path.dirname(output), { recursive: true });
  const temporary = `${output}.tmp-${process.pid}`;
  await writeFile(temporary, bytes);
  await rename(temporary, output);
  await updateSignerPin(url, sha256);
  await writeIdentityFixture(version, url, bytes, inspection);
  console.log('updated signer pin, bundle file, and research identity fixture');
}

function parseArgs(argv) {
  const result = { write: false };
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg === '--help' || arg === '-h') result.help = true;
    else if (arg === '--write') result.write = true;
    else if (arg === '--version') result.version = requiredValue(argv, ++index, arg);
    else if (arg === '--url') result.url = requiredValue(argv, ++index, arg);
    else if (arg === '--output') result.output = requiredValue(argv, ++index, arg);
    else if (arg === '--expected-sha256') result.expectedSha256 = requiredValue(argv, ++index, arg);
    else throw new Error(`unknown argument: ${arg}\n${usage}`);
  }
  if (result.expectedSha256 && !/^[a-fA-F0-9]{64}$/.test(result.expectedSha256)) {
    throw new Error('--expected-sha256 must be a 64-character hex digest');
  }
  return result;
}

function requiredValue(argv, index, flag) {
  const value = argv[index];
  if (!value || value.startsWith('--')) throw new Error(`${flag} requires a value`);
  return value;
}

function inspectBundle(bytes, text) {
  const payload = text.match(/var C=\{\},I=dwInfl\.dwAbA\(D\("([A-Za-z0-9+/=]+)"\)\)/);
  if (!payload) throw new Error('unsupported bundle: compressed VM bytecode was not found');
  const compressedBytecode = Buffer.from(payload[1], 'base64');
  const bytecode = inflateRawSync(compressedBytecode);
  const vmFunctions = new Map();
  for (const match of text.matchAll(/function ([A-Za-z_$][\w$]*)\([^)]*\)\{return L\((\d+),t,this,arguments,0,(\d+)\)\}/g)) {
    vmFunctions.set(match[1], { offset: Number(match[2]), frame_size: Number(match[3]) });
  }
  const exportedEntryPoints = {};
  for (const match of text.matchAll(/prototype\.(frontierSign|registerWsSigner)=([A-Za-z_$][\w$]*)/g)) {
    const entry = vmFunctions.get(match[2]);
    if (entry) exportedEntryPoints[match[1]] = entry;
  }
  return {
    vm: {
      compressed_bytecode_bytes: compressedBytecode.length,
      bytecode_bytes: bytecode.length,
      bytecode_sha256: createHash('sha256').update(bytecode).digest('hex'),
      exported_entry_points: exportedEntryPoints,
    },
  };
}

async function updateSignerPin(url, sha256) {
  const signerPath = path.resolve('packages/cloudflare-signer/src/signer.ts');
  const source = await readFile(signerPath, 'utf8');
  const urlPattern = /export const BUNDLE_URL =\n\s*'[^']+';/;
  const shaPattern = /export const BUNDLE_SHA256 = '[^']+';/;
  if (!urlPattern.test(source) || !shaPattern.test(source)) {
    throw new Error('could not locate BUNDLE_URL/BUNDLE_SHA256 pins in cloudflare signer');
  }
  const updated = source
    .replace(urlPattern, `export const BUNDLE_URL =\n  '${url}';`)
    .replace(shaPattern, `export const BUNDLE_SHA256 = '${sha256}';`);
  await writeFile(signerPath, updated);
}

async function writeIdentityFixture(version, url, bytes, inspection) {
  const fixturePath = path.resolve('fixtures/research', `webmssdk-identity-${version}.json`);
  const identity = {
    identity_version: 1,
    generated_by: 'scripts/update-webmssdk.mjs',
    generated_at: new Date().toISOString(),
    bundle: {
      endpoint: url,
      sha256: createHash('sha256').update(bytes).digest('hex'),
      bytes: bytes.length,
    },
    vm: inspection.vm,
    note: 'Minimal validated bundle identity. The deep opcode/profile corpus remains a separate research artifact and must be regenerated for behavioral analysis.',
  };
  await writeFile(fixturePath, `${JSON.stringify(identity, null, 2)}\n`);
}
