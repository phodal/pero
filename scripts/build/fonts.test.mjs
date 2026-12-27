import { createHash } from 'node:crypto';
import { readFile, rm } from 'node:fs/promises';
import { join } from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { root } from '../lib/paths.mjs';
import { downloadPinnedFont, source } from './fonts.mjs';

const bytes = Buffer.from('pinned-font-bytes');
const spec = {
  filename: 'NotoSansSC-variable.ttf',
  url: 'https://example.test/ofl/notosanssc/NotoSansSC-variable.ttf',
  sha256: createHash('sha256').update(bytes).digest('hex'),
};

function fontResponse(status, body = bytes, headers = {}) {
  return {
    ok: status >= 200 && status < 300,
    status,
    headers: { get: name => headers[String(name).toLowerCase()] ?? null },
    body: {
      async cancel() {},
      getReader() {
        let sent = false;
        return {
          async read() {
            if (sent) return { done: true };
            sent = true;
            return { done: false, value: body };
          },
          async cancel() {},
        };
      },
    },
  };
}

function download(fetchImpl, extras = {}) {
  const waits = [];
  const logs = [];
  return {
    waits,
    logs,
    result: downloadPinnedFont(spec, {
      fetchImpl,
      sleep: async ms => { waits.push(ms); },
      random: () => 0,
      log: message => { logs.push(message); },
      ...extras,
    }),
  };
}

function fetchFailed(cause) {
  return Object.assign(new TypeError('fetch failed'), { cause });
}

test('transient 503 followed by 200 succeeds', async () => {
  const calls = [];
  const run = download(async url => {
    calls.push(url);
    return calls.length === 1 ? fontResponse(503) : fontResponse(200);
  });
  assert.deepEqual(await run.result, bytes);
  assert.equal(calls.length, 2);
  assert.equal(run.waits.length, 1);
  assert.ok(run.waits[0] > 0);
  assert.match(run.logs[0], /NotoSansSC-variable\.ttf \(503\) attempt 1\/5, waiting \d+ ms/);
});

test('transient network error followed by 200 succeeds', async () => {
  const calls = [];
  const run = download(async url => {
    calls.push(url);
    if (calls.length === 1) throw fetchFailed(Object.assign(new Error('socket hang up'), { code: 'ECONNRESET' }));
    return fontResponse(200);
  });
  assert.deepEqual(await run.result, bytes);
  assert.equal(calls.length, 2);
  assert.equal(run.waits.length, 1);
  assert.match(run.logs[0], /NotoSansSC-variable\.ttf \(ECONNRESET\) attempt 1\/5, waiting \d+ ms/);
});

test('non-retryable 404 fails immediately without retrying', async () => {
  const calls = [];
  const run = download(async url => {
    calls.push(url);
    return fontResponse(404);
  });
  await assert.rejects(run.result, /Font download failed: NotoSansSC-variable\.ttf \(404\)/);
  assert.equal(calls.length, 1);
  assert.deepEqual(run.waits, []);
  assert.deepEqual(run.logs, []);
});

test('exhausted 503 retries throw a clear error', async () => {
  const calls = [];
  const run = download(async url => {
    calls.push(url);
    return fontResponse(503);
  });
  await assert.rejects(run.result, /Font download failed: NotoSansSC-variable\.ttf \(503 after 5 attempts\)/);
  assert.equal(calls.length, 5);
  assert.equal(run.waits.length, 4);
  assert.equal(run.logs.length, 4);
  assert.ok(run.waits.every(wait => wait > 0));
});

test('Retry-After: 0 still waits for exponential backoff', async () => {
  const calls = [];
  const run = download(async () => {
    calls.push(true);
    return calls.length === 1 ? fontResponse(503, bytes, { 'retry-after': '0' }) : fontResponse(200);
  });
  assert.deepEqual(await run.result, bytes);
  assert.equal(run.waits.length, 1);
  assert.ok(run.waits[0] >= 250);
});

test('past HTTP-Date Retry-After still waits for exponential backoff', async () => {
  const calls = [];
  const run = download(async () => {
    calls.push(true);
    return calls.length === 1
      ? fontResponse(503, bytes, { 'retry-after': 'Wed, 21 Oct 2015 07:28:00 GMT' })
      : fontResponse(200);
  }, { now: () => Date.parse('Wed, 21 Oct 2026 07:28:00 GMT') });
  assert.deepEqual(await run.result, bytes);
  assert.equal(run.waits.length, 1);
  assert.ok(run.waits[0] >= 250);
});

test('positive Retry-After is honored and capped at 10 seconds', async () => {
  const short = [];
  const shortRun = download(async () => {
    short.push(true);
    return short.length === 1 ? fontResponse(429, bytes, { 'retry-after': '2' }) : fontResponse(200);
  });
  assert.deepEqual(await shortRun.result, bytes);
  assert.deepEqual(shortRun.waits, [2000]);

  const capped = [];
  const cappedRun = download(async () => {
    capped.push(true);
    return capped.length === 1 ? fontResponse(429, bytes, { 'retry-after': '30' }) : fontResponse(200);
  });
  assert.deepEqual(await cappedRun.result, bytes);
  assert.deepEqual(cappedRun.waits, [10_000]);
});

test('HTTP 429 is retried', async () => {
  const calls = [];
  const run = download(async () => {
    calls.push(true);
    return calls.length === 1 ? fontResponse(429) : fontResponse(200);
  });
  assert.deepEqual(await run.result, bytes);
  assert.equal(calls.length, 2);
  assert.match(run.logs[0], /NotoSansSC-variable\.ttf \(429\) attempt 1\/5, waiting \d+ ms/);
});

test('non-transient TypeError is not retried', async () => {
  const calls = [];
  const run = download(async () => {
    calls.push(true);
    throw fetchFailed(new Error('unexpected redirect'));
  });
  await assert.rejects(run.result, /fetch failed/);
  assert.equal(calls.length, 1);
  assert.deepEqual(run.waits, []);
});

test('permanent SSL protocol errors fail immediately without retrying', async () => {
  const calls = [];
  const run = download(async () => {
    calls.push(true);
    throw fetchFailed(Object.assign(new Error('wrong version number'), { code: 'ERR_SSL_WRONG_VERSION_NUMBER' }));
  });
  await assert.rejects(run.result, /fetch failed/);
  assert.equal(calls.length, 1);
  assert.deepEqual(run.waits, []);
  assert.deepEqual(run.logs, []);
});

test('oversized font body fails immediately even if cancel rejects', async () => {
  const calls = [];
  const oversized = Buffer.alloc(30_000_001);
  const run = download(async () => {
    calls.push(true);
    return {
      ok: true,
      status: 200,
      headers: { get: () => null },
      body: {
        getReader() {
          return {
            async read() { return { done: false, value: oversized }; },
            async cancel() { throw Object.assign(new Error('socket hang up'), { code: 'UND_ERR_SOCKET' }); },
          };
        },
      },
    };
  });
  await assert.rejects(run.result, /Font source exceeds size limit/);
  assert.equal(calls.length, 1);
  assert.deepEqual(run.waits, []);
  assert.deepEqual(run.logs, []);
});

test('mid-stream body failure does not write a partial cache file', async t => {
  const partial = {
    filename: 'midstream-font.ttf',
    url: 'https://example.test/midstream-font.ttf',
    sha256: 'ab'.repeat(32),
  };
  const cached = join(root, 'target/font-cache/sources', `${partial.sha256}-${partial.filename}`);
  t.after(() => rm(cached, { force: true }));
  await rm(cached, { force: true });
  await assert.rejects(source(partial, {
    fetchImpl: async () => ({
      ok: true,
      status: 200,
      headers: { get: () => null },
      body: {
        getReader() {
          let step = 0;
          return {
            async read() {
              step += 1;
              if (step === 1) return { done: false, value: Buffer.from('partial-bytes') };
              throw fetchFailed(Object.assign(new Error('other side closed'), { code: 'UND_ERR_SOCKET' }));
            },
            async cancel() {},
          };
        },
      },
    }),
    sleep: async () => {},
    random: () => 0,
    log: () => {},
  }), /Font download failed: midstream-font\.ttf \(UND_ERR_SOCKET after 5 attempts\)/);
  await assert.rejects(readFile(cached), { code: 'ENOENT' });
});
