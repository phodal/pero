import assert from 'node:assert/strict';
import test from 'node:test';
import { observeRemoteRun } from '../src/remote-research.mjs';

const binding = { kind: 'control_plane_run', ownerHost: 'control-plane', project: 'lab', id: 'run_1', generation: 1 };
const observed = {
  status: 'running', outcome: 'gap', effect: 'none', cursor: 2, events: [1, 2], continuation: 'not_applicable',
};

test('observe posts binding and request only and returns the SDK observation', async () => {
  let url;
  let body;
  const value = await observeRemoteRun({
    origin: 'https://control.example',
    token: 'client',
    project: 'lab',
    request: {
      binding, knownStatus: 'running',
      request: { operation: 'events', requestId: 'obs-1', inputHash: 'events', cursor: 4, generation: 1 },
    },
    fetchImpl: async (href, options) => {
      url = href;
      body = JSON.parse(options.body);
      return { ok: true, status: 200, json: async () => observed };
    },
  });
  assert.equal(url, 'https://control.example/api/client/v1/projects/lab/runs/observe');
  assert.deepEqual(Object.keys(body).sort(), ['binding', 'request']);
  assert.equal(body.binding.ownerHost, 'control-plane');
  assert.equal(body.binding.scope, 'lab');
  assert.equal(body.binding.path, undefined);
  assert.equal(body.request.cursor, 4);
  assert.equal(body.knownStatus, undefined);
  assert.equal(value.outcome, 'gap');
  assert.deepEqual(value.events, [1, 2]);
});

test('observe maps a missing run to absent', async () => {
  await assert.rejects(observeRemoteRun({
    origin: 'https://control.example',
    token: 'client',
    project: 'lab',
    request: { binding, request: { operation: 'status', requestId: 'obs-2', inputHash: 'status' } },
    fetchImpl: async () => ({
      ok: false, status: 404, json: async () => ({ outcome: 'unknown', effect: 'none' }),
    }),
  }), error => error.code === 'absent');
});
