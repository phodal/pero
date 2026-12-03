import assert from 'node:assert/strict';
import test from 'node:test';
import { dispatchResearchRun, observeRun } from '../src/host-client/run-lifecycle.mjs';

const binding = { kind: 'control_plane_run', ownerHost: 'host-a', project: 'lab', id: 'run-1', generation: 2 };
const snapshot = { status: 'running', outcome: 'observed', effect: 'none', cursor: 3, events: [1, 2, 3], continuation: 'not_applicable', ownerHost: 'host-a', bindingId: 'run-1' };

test('two clients see one run and a closed client does not cancel it', async () => {
  let calls = 0;
  const transport = { observe: async () => { calls += 1; return snapshot; } };
  const desktop = await observeRun(transport, { binding, request: { operation: 'status', requestId: 'a', inputHash: 'h' } });
  const other = await observeRun(transport, { binding, request: { operation: 'lookup', requestId: 'b', inputHash: 'h' } });
  assert.equal(desktop.status, other.status);
  assert.equal(desktop.effect, 'none');
  const closed = await observeRun({ observe: async () => { throw new Error('socket closed'); } }, {
    binding, knownStatus: 'running', request: { operation: 'cancel', requestId: 'c', inputHash: 'h', consumerClosed: true },
  });
  assert.equal(closed.outcome, 'transport_abort');
  assert.equal(closed.effect, 'none');
  assert.equal(closed.status, 'running');
  await assert.rejects(observeRun(transport, { binding, fallbackHost: 'host-b', request: { operation: 'start', requestId: 'd', inputHash: 'h' } }), error => error.code === 'spoofed');
  await assert.rejects(observeRun({ observe: async () => ({ ...snapshot, ownerHost: 'host-b' }) }, { binding, request: { operation: 'status', requestId: 'e', inputHash: 'h' } }), error => error.code === 'stale_binding');
  const acp = await observeRun({ observe: async () => ({ ...snapshot, continuation: 'unsupported' }) }, {
    binding: { ...binding, kind: 'acp_session' }, request: { operation: 'status', requestId: 'f', inputHash: 'h' },
  });
  assert.equal(acp.continuation, 'unsupported');
  assert.equal(calls, 2);
  await assert.rejects(observeRun(transport, { binding: { ...binding, generation: 0 }, request: { operation: 'cancel', requestId: 'g', inputHash: 'h' } }), error => error.code === 'generation_changed');
  assert.equal(calls, 2);
});

test('dispatch uses one request and does not send a closed consumer', async () => {
  let calls = 0;
  const transport = {
    dispatch: async () => {
      calls += 1;
      return { outcome: 'dispatched', taskId: 'task_1', runId: 'run_1', generation: 1, status: 'queued', workerId: 'worker_1', project: 'lab' };
    },
  };
  const request = {
    requestId: 'req-1', project: 'lab', workerId: 'worker_1', title: 'Read', prompt: 'Read the notes',
    acceptance: 'Cited', workspaceKey: 'repo', agentId: 'fixture',
  };
  const first = await dispatchResearchRun(transport, request);
  const second = await dispatchResearchRun(transport, request);
  assert.equal(first.runId, second.runId);
  assert.equal(first.taskId, 'task_1');
  assert.equal(calls, 2);
  await assert.rejects(dispatchResearchRun(transport, { ...request, workerId: '' }), error => error.code === 'no_enrolled_machine');
  await assert.rejects(dispatchResearchRun(transport, { ...request, consumerClosed: true }), error => error.code === 'transport_abort');
  await assert.rejects(dispatchResearchRun(transport, { ...request, path: '/tmp/notes' }), error => error.code === 'spoofed');
  await assert.rejects(dispatchResearchRun({ dispatch: async () => { throw Object.assign(new Error('worker busy'), { code: 'worker_busy' }); } }, request), error => error.code === 'worker_busy');
  assert.equal(calls, 2);
});
