import assert from 'node:assert/strict';
import test from 'node:test';
import { DOMAIN_PROVENANCE } from '../../../packages/app-sdk/src/host-client/resource-read.ts';
import { runProtocolSlice } from './session.mjs';

const corpus = {
  project: 'lab',
  clientToken: 'token',
  ownerHost: 'paper-owner',
  localProject: 'lab',
  app: 'paper-agent',
  appInstance: 'paper-agent@paper-owner',
  appVersion: '1',
  paperId: 'paper-1',
  revision: 'rev-1',
  pdf: '%PDF-1.1\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF\n',
  runId: 'run-1',
  runOwner: 'control-plane',
};

function json(status, body) {
  return {
    ok: status >= 200 && status < 300,
    status,
    async json() { return body; },
  };
}

async function digestOf(bytes) {
  const digest = await crypto.subtle.digest('SHA-256', bytes);
  return [...new Uint8Array(digest)].map(part => part.toString(16).padStart(2, '0')).join('');
}

async function sliceFetch(observeSequence) {
  const pdf = new TextEncoder().encode(corpus.pdf);
  const digest = await digestOf(pdf);
  let finalizes = 0;
  let observes = 0;
  return async (url, init = {}) => {
    const path = new URL(url, 'http://127.0.0.1').pathname;
    const method = init.method || 'GET';
    if (method === 'GET' && path === '/api/client/v1/me') return json(200, { role: 'client', projects: ['lab'] });
    if (method === 'POST' && path === '/api/client/v1/capabilities/negotiate') {
      return json(200, { outcome: 'accepted', grant: false });
    }
    if (method === 'POST' && path === '/api/client/v1/projects/lab/app-resources/paper') {
      const body = JSON.parse(init.body);
      if (body.id === 'paper-1') return json(404, { error: 'missing' });
      return json(200, {
        ownerHost: 'paper-owner',
        revision: digest,
        digest,
        mediaType: 'application/pdf',
        provenance: DOMAIN_PROVENANCE,
        body: Buffer.from(pdf).toString('base64'),
      });
    }
    if (method === 'POST' && path === '/api/client/v1/projects/lab/device-handles') return json(200, { ok: true });
    if (method === 'POST' && path.includes('/device-transfers/') && path.endsWith('/finalize')) {
      finalizes += 1;
      return json(200, { created: finalizes === 1, paperId: 'paper-imported', revision: digest, digest });
    }
    if (method === 'POST' && path.includes('/device-transfers/')) {
      return { ok: true, status: 202, async json() { return {}; } };
    }
    if (method === 'POST' && path === '/api/client/v1/projects/lab/runs/observe') {
      const step = observeSequence[observes++];
      if (!step) throw new Error('unexpected observe');
      if (step.throw) throw step.throw;
      return json(step.status, step.body);
    }
    throw new Error(`unexpected ${method} ${path}`);
  };
}

test('absent Run soft-fails only the first observe', async () => {
  const result = await runProtocolSlice({
    origin: 'http://127.0.0.1:9',
    corpus,
    fetchImpl: await sliceFetch([
      { status: 404, body: { outcome: 'unknown', effect: 'none' } },
    ]),
  });
  assert.equal(result.observed.outcome, 'unknown');
  assert.equal(result.observed.effect, 'none');
  assert.equal(result.disconnected.outcome, 'unknown');
  assert.equal(result.replay.outcome, 'unknown');
  assert.equal(result.first.created, true);
});

test('transport unknown on first observe is not soft-failed as absent', async () => {
  const fetchImpl = await sliceFetch([{ throw: new Error('socket reset') }]);
  await assert.rejects(
    () => runProtocolSlice({ origin: 'http://127.0.0.1:9', corpus, fetchImpl }),
    error => error && error.code === 'unknown',
  );
});

test('5xx observe is not soft-failed as absent', async () => {
  const fetchImpl = await sliceFetch([{ status: 503, body: { error: 'unavailable' } }]);
  await assert.rejects(
    () => runProtocolSlice({ origin: 'http://127.0.0.1:9', corpus, fetchImpl }),
    error => error && error.code === 'unavailable',
  );
});

test('replay failure does not return wiped unknown observe results', async () => {
  const fetchImpl = await sliceFetch([
    { status: 200, body: { outcome: 'observed', effect: 'none', status: 'running' } },
    { status: 200, body: { outcome: 'transport_abort', effect: 'none', status: 'running' } },
    { status: 500, body: { error: 'boom' } },
  ]);
  await assert.rejects(
    () => runProtocolSlice({ origin: 'http://127.0.0.1:9', corpus, fetchImpl }),
    error => error && error.code === 'boom',
  );
});
