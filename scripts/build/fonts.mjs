// Offline-first font preparation. Only source/licence text belongs in Git.
import { createHash, randomUUID } from 'node:crypto';
import { mkdir, readFile, writeFile, rename, rm, open } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { root } from '../lib/paths.mjs';
import { run } from '../lib/run.mjs';
import { prepareFontTools } from './fonttools.mjs';

const manifestPath = join(root, 'scripts/build/fonts.manifest.json');
const manifestBytes = await readFile(manifestPath);
const manifest = JSON.parse(manifestBytes);
const destination = join(root, 'clients/web/public/fonts');
const cache = join(root, 'target/font-cache');
const local = process.env.PERO_FONT_DIR ? resolve(process.env.PERO_FONT_DIR) : null;
const kit = resolve(process.env.PERO_GPUI_KIT_PATH || join(root, '../../test/gpui-kit'));
const providers = [local, join(kit, 'crates/story-web/fonts')].filter(Boolean);
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const FONT_DOWNLOAD_ATTEMPTS = 5;
const FONT_DOWNLOAD_TIMEOUT_MS = 120_000;
const FONT_DOWNLOAD_BACKOFF_BASE_MS = 500;
const FONT_DOWNLOAD_BACKOFF_CAP_MS = 10_000;
const FONT_RETRY_AFTER_CAP_MS = 10_000;
const TRANSIENT_FONT_ERROR_CODES = new Set([
  'ECONNRESET', 'ECONNREFUSED', 'ETIMEDOUT', 'EAI_AGAIN', 'ENOTFOUND', 'EPIPE',
  'UND_ERR_CONNECT_TIMEOUT', 'UND_ERR_HEADERS_TIMEOUT', 'UND_ERR_BODY_TIMEOUT', 'UND_ERR_SOCKET',
]);
const NON_TRANSIENT_FONT_ERROR_CODES = new Set([
  'ERR_INVALID_URL', 'ERR_TLS_CERT_ALTNAME_INVALID', 'DEPTH_ZERO_SELF_SIGNED_CERT',
  'SELF_SIGNED_CERT_IN_CHAIN', 'UNABLE_TO_VERIFY_LEAF_SIGNATURE', 'CERT_HAS_EXPIRED',
  'CERT_NOT_YET_VALID', 'UNABLE_TO_GET_ISSUER_CERT', 'UNABLE_TO_GET_ISSUER_CERT_LOCALLY',
]);
const characters = new Set(Array.from({ length: 95 }, (_, i) => String.fromCodePoint(i + 32)));
// Scientific units appear in result headings outside the locale catalogs.
const scientificUnitCharacters = '°µμΩÅÅ¹²³·×÷±−';
for (const character of scientificUnitCharacters) characters.add(character);
for (const locale of ['en', 'zh-CN']) {
  const catalog = JSON.parse(await readFile(join(root, `resources/locales/${locale}.json`), 'utf8'));
  for (const value of Object.values(catalog)) for (const character of value) {
    if (character.codePointAt(0) >= 32) characters.add(character);
  }
}
const repertoire = [...characters].sort((a, b) => a.codePointAt(0) - b.codePointAt(0)).join('');
const key = hash(Buffer.concat([manifestBytes, await readFile(join(root, 'scripts/build/fonts.py')), Buffer.from(repertoire)]));
const generated = join(cache, 'generated', key);
const stampName = '.fonts-stamp.json';

async function bytesAt(path) { try { return await readFile(path); } catch (error) { if (error.code === 'ENOENT') return null; throw error; } }
async function atomic(path, data) {
  await mkdir(resolve(path, '..'), { recursive: true });
  const old = await bytesAt(path);
  if (old && old.equals(Buffer.isBuffer(data) ? data : Buffer.from(data))) return;
  const temp = `${path}.${randomUUID()}.tmp`;
  try { await writeFile(temp, data, { flag: 'wx' }); await rename(temp, path); }
  finally { await rm(temp, { force: true }); }
}

// Validate complete local output sets without requiring Python or fontTools.
function validFont(bytes, family, filename) {
  if (!bytes || bytes.length < 100 || bytes.length > 30_000_000) return false;
  try {
    if (![0x00010000, 0x4f54544f, 0x74727565].includes(bytes.readUInt32BE(0))) return false;
    const count = bytes.readUInt16BE(4);
    if (!count || count > 256 || 12 + count * 16 > bytes.length) return false;
    const tables = new Map();
    for (let i = 0; i < count; i++) {
      const entry = 12 + i * 16;
      const offset = bytes.readUInt32BE(entry + 8), length = bytes.readUInt32BE(entry + 12);
      if (offset + length > bytes.length) return false;
      tables.set(bytes.toString('ascii', entry, entry + 4), bytes.subarray(offset, offset + length));
    }
    if ((tables.has('fvar') && filename !== 'Inter-Regular.ttf') || !['cmap', 'head', 'maxp', 'name', 'OS/2'].every(name => tables.has(name))) return false;
    if (tables.get('maxp').readUInt16BE(4) === 0 || tables.get('OS/2').readUInt16BE(4) !== (/bold/i.test(filename) ? 700 : 400)) return false;
    if (filename.startsWith('Workbench-')) {
      // Our Noto subsets use a BMP format-4 cmap. Check supplied output sets too:
      // an older catalog-only subset must not acquire the current cache stamp.
      const cmap = tables.get('cmap');
      const covered = new Set();
      for (let i = 0; i < cmap.readUInt16BE(2); i++) {
        const entry = 4 + i * 8, platform = cmap.readUInt16BE(entry), encoding = cmap.readUInt16BE(entry + 2);
        if (platform !== 0 && !(platform === 3 && encoding === 1)) continue;
        const offset = cmap.readUInt32BE(entry + 4);
        if (cmap.readUInt16BE(offset) !== 4) continue;
        const count = cmap.readUInt16BE(offset + 6) / 2;
        for (const character of scientificUnitCharacters) {
          const codepoint = character.codePointAt(0);
          for (let segment = 0; segment < count; segment++) {
            const end = cmap.readUInt16BE(offset + 14 + segment * 2);
            const start = cmap.readUInt16BE(offset + 16 + count * 2 + segment * 2);
            if (codepoint < start || codepoint > end) continue;
            const delta = cmap.readInt16BE(offset + 16 + count * 4 + segment * 2);
            const rangeAt = offset + 16 + count * 6 + segment * 2;
            const range = cmap.readUInt16BE(rangeAt);
            const glyph = range ? cmap.readUInt16BE(rangeAt + range + (codepoint - start) * 2) : codepoint;
            if ((!range || glyph !== 0) && ((glyph + delta) & 0xffff) !== 0) covered.add(character);
            break;
          }
        }
      }
      if (covered.size !== scientificUnitCharacters.length) return false;
    }
    const table = tables.get('name');
    const offset = table.readUInt16BE(4);
    for (let i = 0; i < table.readUInt16BE(2); i++) {
      const entry = 6 + i * 12, platform = table.readUInt16BE(entry), name = table.readUInt16BE(entry + 6);
      if (![1, 16].includes(name)) continue;
      const text = Buffer.from(table.subarray(offset + table.readUInt16BE(entry + 10), offset + table.readUInt16BE(entry + 10) + table.readUInt16BE(entry + 8)));
      const decoded = [0, 3].includes(platform) ? text.swap16().toString('utf16le') : text.toString('latin1');
      if (decoded === family) return true;
    }
  } catch { return false; }
  return false;
}
async function complete(directory, requireStamp = false) {
  let stamp;
  if (requireStamp) {
    try { stamp = JSON.parse(await readFile(join(directory, stampName), 'utf8')); } catch { return null; }
    if (stamp.key !== key) return null;
  }
  const files = {};
  for (const [name, family] of Object.entries(manifest.outputs)) {
    const data = await bytesAt(join(directory, name));
    if (!validFont(data, family, name) || (stamp && stamp.files[name] !== hash(data))) return null;
    files[name] = data;
  }
  return files;
}
async function publish(files, provenance) {
  const stamp = { key, provenance, files: Object.fromEntries(Object.entries(files).map(([name, data]) => [name, hash(data)])) };
  for (const [name, data] of Object.entries(files)) await atomic(join(destination, name), data);
  await atomic(join(destination, stampName), JSON.stringify(stamp, null, 2) + '\n');
}
function retryableFontStatus(status) {
  return status === 429 || (status >= 500 && status <= 599);
}
function retryAfterMs(header, now = Date.now()) {
  if (header == null) return null;
  const value = String(header).trim();
  if (!value) return null;
  if (/^\d+(\.\d+)?$/.test(value)) {
    const seconds = Number(value);
    if (!Number.isFinite(seconds) || seconds < 0) return null;
    return Math.min(Math.round(seconds * 1000), FONT_RETRY_AFTER_CAP_MS);
  }
  const date = Date.parse(value);
  if (Number.isNaN(date)) return null;
  return Math.min(Math.max(0, date - now), FONT_RETRY_AFTER_CAP_MS);
}
function fontDownloadBackoffMs(attempt, random = Math.random) {
  const ceiling = Math.min(FONT_DOWNLOAD_BACKOFF_CAP_MS, FONT_DOWNLOAD_BACKOFF_BASE_MS * 2 ** (attempt - 1));
  return Math.round(ceiling / 2 + random() * (ceiling / 2));
}
function fontDownloadDetail(error) {
  return error.status ?? error.cause?.code ?? (typeof error.code === 'string' ? error.code : null) ?? error.cause?.message ?? error.name ?? error.message;
}
function nonTransientFontFetchError(error) {
  const code = error.cause?.code ?? (typeof error.code === 'string' ? error.code : null);
  if (NON_TRANSIENT_FONT_ERROR_CODES.has(code)) return true;
  if (typeof code === 'string' && (code.startsWith('ERR_TLS_') || code.startsWith('ERR_SSL_') || code.startsWith('CERT_'))) return true;
  const message = `${error.message || ''} ${error.cause?.message || ''}`.toLowerCase();
  return /unexpected redirect|invalid url|failed to parse url|bad port/.test(message);
}
function transientFontDownloadError(error) {
  if (!error || error.fontFatal) return false;
  if (typeof error.status === 'number') return retryableFontStatus(error.status);
  const name = error.name || error.cause?.name;
  if (name === 'TimeoutError' || name === 'AbortError') return true;
  if (nonTransientFontFetchError(error)) return false;
  const code = error.cause?.code ?? (typeof error.code === 'string' ? error.code : null);
  if (TRANSIENT_FONT_ERROR_CODES.has(code)) return true;
  return (error instanceof TypeError || error.name === 'TypeError') && error.message === 'fetch failed';
}
function fontDownloadWaitMs(error, attempt, now, random) {
  const backoff = fontDownloadBackoffMs(attempt, random);
  const retryAfter = retryAfterMs(error.retryAfter, now());
  return Math.min(FONT_RETRY_AFTER_CAP_MS, Math.max(retryAfter ?? 0, backoff));
}
function fontDownloadFailure(filename, detail) {
  return new Error(`Font download failed: ${filename} (${detail})`);
}
async function discardFontResponse(response) {
  try { await response.body?.cancel(); } catch { /* The failed response may already be closed. */ }
}
async function readFontBody(response) {
  const reader = response.body.getReader(), chunks = [];
  let size = 0;
  while (true) {
    const next = await reader.read(); if (next.done) break;
    size += next.value.length;
    if (size > 30_000_000) {
      await reader.cancel().catch(() => {});
      const error = new Error('Font source exceeds size limit');
      error.fontFatal = true;
      throw error;
    }
    chunks.push(next.value);
  }
  return Buffer.concat(chunks);
}

// Download a pinned font source, retrying only transient HTTP and network failures.
export async function downloadPinnedFont(spec, {
  fetchImpl = fetch,
  sleep = ms => new Promise(resolveWait => setTimeout(resolveWait, ms)),
  now = Date.now,
  random = Math.random,
  log = message => process.stdout.write(message),
  timeoutMs = FONT_DOWNLOAD_TIMEOUT_MS,
  attempts = FONT_DOWNLOAD_ATTEMPTS,
} = {}) {
  if (!spec.url.startsWith('https://')) throw new Error('Font sources require pinned HTTPS URLs');
  let lastDetail = 'unknown error';
  let lastError;
  for (let attempt = 1; attempt <= attempts; attempt++) {
    try {
      const response = await fetchImpl(spec.url, { redirect: 'error', signal: AbortSignal.timeout(timeoutMs) });
      if (!response.ok) {
        await discardFontResponse(response);
        const error = fontDownloadFailure(spec.filename, response.status);
        error.status = response.status;
        error.retryAfter = response.headers?.get?.('retry-after') ?? response.headers?.get?.('Retry-After');
        throw error;
      }
      const data = await readFontBody(response);
      if (hash(data) !== spec.sha256) {
        const error = new Error(`Font checksum mismatch: ${spec.filename}`);
        error.fontFatal = true;
        throw error;
      }
      return data;
    } catch (error) {
      if (error.fontFatal || (typeof error.status === 'number' && !retryableFontStatus(error.status))) throw error;
      if (!transientFontDownloadError(error) && typeof error.status !== 'number') throw error;
      lastError = error;
      lastDetail = fontDownloadDetail(error);
      if (attempt === attempts) break;
      const wait = fontDownloadWaitMs(error, attempt, now, random);
      log(`Retrying font download: ${spec.filename} (${lastDetail}) attempt ${attempt}/${attempts}, waiting ${wait} ms\n`);
      await sleep(wait);
    }
  }
  const failure = fontDownloadFailure(spec.filename, `${lastDetail} after ${attempts} attempts`);
  failure.cause = lastError;
  throw failure;
}

export async function source(spec, downloadOptions) {
  const cached = join(cache, 'sources', `${spec.sha256}-${spec.filename}`);
  for (const directory of providers) for (const name of [spec.filename, ...(spec.aliases || [])]) {
    const data = await bytesAt(join(directory, name));
    if (data && hash(data) === spec.sha256) { await atomic(cached, data); return cached; }
  }
  const existing = await bytesAt(cached);
  if (existing && hash(existing) === spec.sha256) return cached;
  process.stdout.write(`Downloading pinned font source: ${spec.filename}\n`);
  await atomic(cached, await downloadPinnedFont(spec, downloadOptions));
  return cached;
}
async function acquire() {
  await mkdir(cache, { recursive: true });
  const lockPath = join(cache, 'build.lock');
  const started = Date.now();
  for (;;) {
    try {
      const file = await open(lockPath, 'wx');
      await file.writeFile(JSON.stringify({ pid: process.pid })); await file.close();
      return () => rm(lockPath, { force: true });
    } catch (error) {
      if (error.code !== 'EEXIST') throw error;
      try {
        const { pid } = JSON.parse(await readFile(lockPath, 'utf8'));
        try { process.kill(pid, 0); } catch (err) { if (err.code === 'ESRCH') { await rm(lockPath, { force: true }); continue; } }
      } catch { /* Another writer may still be creating the lock. */ }
      if (Date.now() - started > 180_000) throw new Error('Timed out waiting for font build; inspect target/font-cache/build.lock');
      await new Promise(resolve => setTimeout(resolve, 250));
    }
  }
}

// wasm.mjs imports this module for its CLI side effect. Unit tests import the
// download helper only, so skip preparation when the entry point is a test file.
if (!/\.test\.(mjs|js|ts)$/.test(process.argv[1] || '')) {
  const unlock = await acquire();
  let stage;
  try {
    for (const directory of providers) {
      const files = await complete(directory);
      if (files) { await publish(files, 'local-output'); process.stdout.write('Fonts ready from local output set.\n'); break; }
    }
    if (!await complete(destination, true)) {
      const cached = await complete(generated, true);
      if (cached) { await publish(cached, 'generated-cache'); }
      else {
        const inputs = Object.fromEntries(await Promise.all(manifest.sources.map(async spec => [spec.id, await source(spec)])));
        const tool = await prepareFontTools({ directory: join(root, 'target/tools', `fonttools-${manifest.fonttools}`), version: manifest.fonttools });
        stage = join(cache, `stage-${randomUUID()}`); await mkdir(stage, { recursive: true });
        const config = join(stage, 'config.json');
        await atomic(config, JSON.stringify({ output: stage, noto: inputs.noto, characters: repertoire, fonttools: manifest.fonttools }));
        await run(tool.python, [join(root, 'scripts/build/fonts.py'), config], { env: tool.env });
        for (const spec of manifest.sources.filter(spec => spec.id !== 'noto')) await atomic(join(stage, spec.filename), await readFile(inputs[spec.id]));
        const files = await complete(stage);
        if (!files) throw new Error('Generated font output validation failed');
        const stamp = { key, files: Object.fromEntries(Object.entries(files).map(([name, data]) => [name, hash(data)])) };
        await atomic(join(stage, stampName), JSON.stringify(stamp));
        await rm(config); await mkdir(resolve(generated, '..'), { recursive: true });
        await rm(generated, { recursive: true, force: true }); await rename(stage, generated); stage = null;
        await publish(files, 'pinned-source');
      }
    }
    process.stdout.write('Fonts ready (7 fonts; generated files are ignored by Git).\n');
  } finally {
    if (stage) await rm(stage, { recursive: true, force: true });
    await unlock();
  }
}
