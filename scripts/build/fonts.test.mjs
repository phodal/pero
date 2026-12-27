import { createHash } from 'node:crypto';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { downloadPinnedFont } from './fonts.mjs';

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

test('transient 503 followed by 200 succeeds', async () => {
  const calls = [];
  const run = download(async url => {
    calls.push(url);
    return calls.length === 1 ? fontResponse(503) : fontResponse(200);
  });
  assert.deepEqual(await run.result, bytes);
  assert.equal(calls.length, 2);
  assert.equal(run.waits.length, 1);
  assert.match(run.logs[0], /NotoSansSC-variable\.ttf \(503\) attempt 1\/4, waiting \d+ ms/);
});

test('transient network error followed by 200 succeeds', async () => {
  const calls = [];
  const run = download(async url => {
    calls.push(url);
    if (calls.length === 1) throw new TypeError('fetch failed');
    return fontResponse(200);
  });
  assert.deepEqual(await run.result, bytes);
  assert.equal(calls.length, 2);
  assert.equal(run.waits.length, 1);
  assert.match(run.logs[0], /NotoSansSC-variable\.ttf \(TypeError\) attempt 1\/4, waiting \d+ ms/);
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
  await assert.rejects(run.result, /Font download failed: NotoSansSC-variable\.ttf \(503 after 4 attempts\)/);
  assert.equal(calls.length, 4);
  assert.equal(run.waits.length, 3);
  assert.equal(run.logs.length, 3);
});
