import assert from 'node:assert/strict';
import test from 'node:test';
import { issueWorkerPairing, listProjectWorkers } from './session.mjs';

test('the browser issues a pairing with the client token and does not send an operator credential', async () => {
  let seen;
  const fetchImpl = async (url, init) => {
    seen = { url, init };
    return { ok: true, json: async () => ({ pairing: { id: 'pair_1', projects: ['lab'], status: 'issued' }, code: 'ab'.repeat(32) }) };
  };
  const issued = await issueWorkerPairing({ origin: 'http://127.0.0.1', token: 'client.secret', projects: ['lab'], fetchImpl });
  assert.equal(issued.code, 'ab'.repeat(32));
  assert.equal(seen.url, 'http://127.0.0.1/api/client/v1/worker-pairings');
  assert.equal(seen.init.headers.Authorization, 'Bearer client.secret');
  assert.deepEqual(JSON.parse(seen.init.body), { projects: ['lab'] });
  assert.equal(JSON.stringify(seen.init).includes('operator'), false);
});

test('the browser refuses to attach an operator token to a pairing', async () => {
  await assert.rejects(
    issueWorkerPairing({
      origin: 'http://127.0.0.1', token: 'client', projects: ['lab'], operatorToken: 'operator-secret',
      fetchImpl: async () => { throw new Error('sent'); },
    }),
    error => error.code === 'operator_token',
  );
});

test('the machine list uses the existing client workers route', async () => {
  let seen;
  const fetchImpl = async (url, init) => {
    seen = { url, authorization: init.headers.Authorization };
    return { ok: true, json: async () => ({ workers: [{ id: 'worker_1', name: 'Lab machine', projects: ['lab'] }] }) };
  };
  const workers = await listProjectWorkers({ origin: 'http://127.0.0.1', token: 'client.secret', fetchImpl });
  assert.equal(seen.url, 'http://127.0.0.1/api/client/v1/workers?view=observed');
  assert.equal(seen.authorization, 'Bearer client.secret');
  assert.equal(workers[0].id, 'worker_1');
});
