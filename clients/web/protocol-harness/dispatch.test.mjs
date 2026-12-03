import assert from 'node:assert/strict';
import test from 'node:test';
import { dispatchRemoteResearchRun } from './session.mjs';
import { observeRun } from '../../../packages/app-sdk/src/host-client/run-lifecycle.ts';

const request = {
  requestId: 'req-1',
  workerId: 'worker_1',
  title: 'Read the notes',
  prompt: 'Summarize the granted notes',
  acceptance: 'Return the cited evidence',
  workspaceKey: 'repo',
  agentId: 'fixture',
};

test('the browser client maps dispatch failures and does not send a closed page', async () => {
  const seen = [];
  const fetchImpl = async (_url, init) => {
    seen.push(JSON.parse(init.body).requestId);
    return { ok: false, status: 409, json: async () => ({ error: 'worker busy' }) };
  };
  await assert.rejects(
    dispatchRemoteResearchRun({ origin: 'http://127.0.0.1', token: 'client', project: 'lab', request, fetchImpl }),
    error => error.code === 'worker_busy',
  );
  await assert.rejects(
    dispatchRemoteResearchRun({
      origin: 'http://127.0.0.1', token: 'client', project: 'lab', request: { ...request, workerId: ' ' }, fetchImpl,
    }),
    error => error.code === 'no_enrolled_machine',
  );
  await assert.rejects(
    dispatchRemoteResearchRun({
      origin: 'http://127.0.0.1', token: 'client', project: 'lab', request: { ...request, consumerClosed: true }, fetchImpl,
    }),
    error => error.code === 'transport_abort',
  );
  assert.deepEqual(seen, ['req-1']);
});

test('the browser client dispatches against the control plane when one is configured', async () => {
  const origin = process.env.PROTOCOL_DISPATCH_ORIGIN;
  if (!origin) return;
  const token = process.env.PROTOCOL_DISPATCH_TOKEN;
  const workerId = process.env.PROTOCOL_DISPATCH_WORKER;
  const project = process.env.PROTOCOL_DISPATCH_PROJECT;
  const live = { ...request, requestId: 'browser-live', workerId };
  const fetchImpl = globalThis.fetch;
  const first = await dispatchRemoteResearchRun({ origin, token, project, request: live, fetchImpl });
  const second = await dispatchRemoteResearchRun({ origin, token, project, request: live, fetchImpl });
  assert.equal(first.outcome, 'dispatched');
  assert.equal(first.status, 'queued');
  assert.equal(first.project, project);
  assert.equal(second.runId, first.runId);
  assert.equal(second.taskId, first.taskId);
  await assert.rejects(
    dispatchRemoteResearchRun({ origin, token, project, request: { ...live, prompt: 'A different prompt' }, fetchImpl }),
    error => error.code === 'conflict',
  );
  const headers = { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' };
  const binding = {
    kind: 'control_plane_run', ownerHost: 'control-plane', project, id: first.runId, generation: first.generation, scope: project,
  };
  const runs = {
    async observe(call) {
      const response = await fetchImpl(`${origin}/api/client/v1/projects/${project}/runs/observe`, {
        method: 'POST', headers, body: JSON.stringify({ binding: call.binding, request: call.request }),
      });
      const payload = await response.json();
      if (!response.ok) throw Object.assign(new Error(payload.outcome || payload.error), { code: payload.outcome || payload.error });
      return payload;
    },
  };
  const disconnected = await observeRun(runs, {
    binding, knownStatus: 'queued',
    request: { operation: 'status', requestId: 'browser-live-close', inputHash: 'same', generation: first.generation, consumerClosed: true },
  });
  assert.equal(disconnected.outcome, 'transport_abort');
  assert.equal(disconnected.effect, 'none');
  assert.equal(disconnected.status, 'queued');
  const cancelled = await observeRun(runs, {
    binding,
    request: { operation: 'cancel', requestId: 'browser-live-cancel', inputHash: 'same', generation: first.generation },
  });
  assert.equal(cancelled.outcome, 'execution_cancel');
  assert.equal(cancelled.effect, 'cancel_owner');
});
