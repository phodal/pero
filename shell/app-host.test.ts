import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  boundDeliveryKinds,
  campaignsFromResponse,
  cancelClaimedTask,
  clientArtifacts,
  clientCampaign,
  clientCampaigns,
  clientContribution,
  clientContributions,
  clientDeliveries,
  clientDelivery,
  clientDeliveryEvidence,
  clientDetail,
  clientGitHubStatus,
  clientTaskPage,
  clientWebSource,
  clientWebSources,
  controlPlaneRunObserve,
  detailFromTask,
  dispatchClaimedTask,
  releaseClaimedTask,
  retainedObserveCursor,
  taskFromDispatch,
  taskFromRun,
  verifiedArtifactBytes,
} from './app-host.ts';

const draft = {
  id: 'task_1',
  title: 'Read the notes',
  prompt: 'Summarize the paper',
  acceptance: 'Cited claims',
  project_id: 'lab',
  workspace_key: 'repo',
  agent_id: 'fixture',
  state: 'draft' as const,
};

const run = {
  id: 'run_1',
  task_id: 'task_1',
  generation: 1,
  status: 'succeeded' as const,
  summary: 'Done',
  worker_id: 'worker_1',
  spec: {
    title: draft.title, prompt: draft.prompt, acceptance: draft.acceptance,
    project_id: 'lab', workspace_key: 'repo', agent_id: 'fixture',
  },
};

test('client task page keeps protocol Task values and both drafts and runs', () => {
  const queued = { ...draft, id: 'task_2', current_run_id: 'run_1', state: 'queued' as const };
  const page = clientTaskPage({ tasks: [draft, queued], next_cursor: 'task_2', has_more: true });
  assert.equal(page.tasks[0], draft);
  assert.equal(page.tasks[1], queued);
  assert.equal(page.tasks[0].current_run_id, undefined);
  assert.equal(page.tasks[1].current_run_id, 'run_1');
  assert.equal(page.next_cursor, 'task_2');
  assert.equal(clientTaskPage({ tasks: null, next_cursor: null }).tasks.length, 0);
});

test('client task page rejects malformed envelopes', () => {
  for (const [label, value] of [
    ['null', null],
    ['tasks object', { tasks: {} }],
    ['null task', { tasks: [draft, null] }],
    ['missing title', { tasks: [{ ...draft, title: '' }] }],
    ['missing project', { tasks: [{ ...draft, project_id: '' }] }],
  ] as const) {
    assert.throws(() => clientTaskPage(value), { message: 'invalid client task' }, label);
  }
});

test('client detail is the control-plane Detail envelope', () => {
  const body = {
    task: { ...draft, current_run_id: 'run_1', state: 'succeeded' as const },
    run,
    events: [{ seq: 2, kind: 'message', text: 'started' }],
    events_truncated: true,
    events_first_seq: 2,
    events_last_seq: 2,
  };
  const detail = clientDetail(body);
  assert.equal(detail.task, body.task);
  assert.equal(detail.run, run);
  assert.equal(detail.events[0], body.events[0]);
  assert.equal(detail.events_truncated, true);
  assert.equal(clientDetail({ task: draft, run: null, events: [] }).run, null);
  assert.throws(() => clientDetail({ run }), { message: 'invalid client task' });
  assert.throws(() => clientDetail({ task: draft, events: [{ seq: 0, kind: 'message' }] }), { message: 'invalid client task' });
});

test('list status prefers the current Run when the protocol object has one', () => {
  const listed = clientTaskPage({ tasks: [{ ...draft, current_run_id: 'run_1', state: 'queued' }] }).tasks[0];
  assert.equal(listed.run?.status ?? listed.state, 'queued');
  const detailed = clientDetail({ task: { ...draft, current_run_id: 'run_1', state: 'queued' }, run }).run;
  assert.equal(detailed?.status ?? listed.state, 'succeeded');
});

test('existing-task dispatch claims then posts Desktop dispatch with the same request id', async () => {
  const calls: { path: string; body: unknown; requestId?: string }[] = [];
  const posted = { ...run };
  const result = await dispatchClaimedTask(async (path, body, requestId) => {
    calls.push({ path, body, requestId });
    if (path.endsWith('/claim')) return draft;
    return posted;
  }, 'task_1', 'worker_1', 'req-1');
  assert.deepEqual(calls, [
    { path: 'tasks/task_1/claim', body: {}, requestId: undefined },
    { path: 'tasks/task_1/dispatch', body: { worker_id: 'worker_1' }, requestId: 'req-1' },
  ]);
  assert.equal(result, posted);
  const merged = taskFromRun(draft, posted);
  assert.equal(merged.current_run_id, 'run_1');
  assert.equal(merged.state, 'succeeded');
  assert.equal(merged.run, posted);
  await assert.rejects(
    dispatchClaimedTask(async (_path, _body, _requestId) => ({ id: '' }), 'task_1', 'worker_1', 'req-1'),
    { message: 'invalid client run' },
  );
});

test('cancel posts Desktop cancel and returns the protocol Run', async () => {
  const calls: { path: string; body: unknown; requestId?: string }[] = [];
  const cancelled = { ...run, status: 'cancel_requested' as const };
  const result = await cancelClaimedTask(async (path, body, requestId) => {
    calls.push({ path, body, requestId });
    return cancelled;
  }, 'task_1', 'req-cancel');
  assert.deepEqual(calls, [{ path: 'tasks/task_1/cancel', body: {}, requestId: 'req-cancel' }]);
  assert.equal(result, cancelled);
  assert.equal(taskFromRun(draft, cancelled).state, 'cancel_requested');
  await assert.rejects(
    cancelClaimedTask(async () => ({ id: '' }), 'task_1', 'req-cancel'),
    { message: 'invalid client run' },
  );
});

test('release posts Desktop release and returns the protocol Task', async () => {
  const released = { ...draft };
  const calls: { path: string; body: unknown; requestId?: string }[] = [];
  const result = await releaseClaimedTask(async (path, body, requestId) => {
    calls.push({ path, body, requestId });
    return released;
  }, 'task_1', 'req-release');
  assert.deepEqual(calls, [{ path: 'tasks/task_1/release', body: {}, requestId: 'req-release' }]);
  assert.equal(result, released);
  await assert.rejects(
    releaseClaimedTask(async () => ({ id: '' }), 'task_1', 'req-release'),
    { message: 'invalid client task' },
  );
});

test('control-plane observe is SDK events with retained cursor', () => {
  assert.equal(retainedObserveCursor(null), undefined);
  assert.equal(retainedObserveCursor(1), undefined);
  assert.equal(retainedObserveCursor(5), 4);
  assert.equal(retainedObserveCursor(5, 7), 7);
  const request = controlPlaneRunObserve('lab', run, { requestId: 'obs-1', operation: 'events', cursor: 4 });
  assert.equal(request.binding.kind, 'control_plane_run');
  assert.equal(request.binding.ownerHost, 'control-plane');
  assert.equal(request.binding.id, 'run_1');
  assert.equal(request.binding.scope, 'lab');
  assert.equal(request.request.operation, 'events');
  assert.equal(request.request.inputHash, 'events');
  assert.equal(request.request.cursor, 4);
  assert.equal(request.request.generation, 1);
  const status = controlPlaneRunObserve('lab', run, { requestId: 'obs-2', operation: 'status' });
  assert.equal(status.request.operation, 'status');
  assert.equal(status.request.cursor, undefined);
});

test('dispatch receipt converts once onto the protocol Task', () => {
  const task = taskFromDispatch(
    { requestId: 'req-1', title: draft.title, prompt: draft.prompt, acceptance: draft.acceptance, workspaceKey: 'repo', agentId: 'fixture', workerId: 'worker_1' },
    { outcome: 'dispatched', taskId: 'task_1', runId: 'run_1', generation: 1, status: 'queued', workerId: 'worker_1', project: 'lab' },
  );
  const detail = detailFromTask(task);
  assert.equal(task.project_id, 'lab');
  assert.equal(task.current_run_id, 'run_1');
  assert.equal(task.workspace_key, 'repo');
  assert.equal(task.run?.task_id, 'task_1');
  assert.equal(task.run?.worker_id, 'worker_1');
  assert.equal(detail.run?.status, 'queued');
  assert.equal(detail.events_truncated, false);
});

test('artifact bytes are the published digest, not decoded text', async () => {
  const body = new TextEncoder().encode('hello');
  const sha256 = '2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824';
  const bytes = await verifiedArtifactBytes(body, { bytes: 5, sha256: `sha256:${sha256}` });
  assert.equal(new TextDecoder().decode(bytes), 'hello');
  await assert.rejects(verifiedArtifactBytes(body, { bytes: 4, sha256: `sha256:${sha256}` }), /digest/);
  await assert.rejects(verifiedArtifactBytes(body, { bytes: 5, sha256: 'sha256:' + '00'.repeat(32) }), /digest/);
});

test('client artifacts keep published files and missing names', () => {
  const artifact = {
    id: 'art_1', run_id: 'run_1', generation: 1, phase: 'committed' as const, outcome: 'partial' as const,
    manifest_digest: 'sha256:' + 'ab'.repeat(32),
    files: [{ id: 'file_1', path: 'notes.txt', bytes: 12, sha256: 'sha256:' + 'cd'.repeat(32) }],
    missing: ['screenshot'],
  };
  assert.equal(clientArtifacts({ artifacts: [artifact] })[0], artifact);
  assert.deepEqual(clientArtifacts({ artifacts: null }), []);
  assert.throws(() => clientArtifacts({ artifacts: {} }), { message: 'invalid client artifact' });
  assert.throws(() => clientArtifacts({ artifacts: [{ ...artifact, generation: 0 }] }), { message: 'invalid client artifact' });
  assert.throws(() => clientArtifacts({ artifacts: [{ ...artifact, run_id: '' }] }), { message: 'invalid client artifact' });
});

const digest = 'ab'.repeat(32);
const capture = '12345678-1234-1234-1234-123456789abc';

test('web source list keeps titles and puts identity on the snapshot', () => {
  const summary = {
    id: capture, title: 'Portable source', url: 'https://example.test/source',
    scope: 'selection', truncated: false, sha256: digest, savedAt: 123,
  };
  assert.deepEqual(clientWebSources({ sources: [summary] }), [summary]);
  assert.deepEqual(clientWebSources({ sources: null }), []);
  const snapshot = clientWebSource({
    source: {
      projectId: 'lab', sha256: digest, savedAt: 123,
      source: {
        id: capture, url: summary.url, title: summary.title, content: 'excerpt',
        reason: 'evidence', question: 'why?', scope: 'selection', truncated: false, capturedAt: 123,
      },
    },
  });
  assert.equal(snapshot.source.title, 'Portable source');
  assert.equal(snapshot.sha256, digest);
  assert.throws(() => clientWebSources({ sources: [{ ...summary, title: '' }] }), { message: 'invalid client web source' });
});

test('campaign inventory is empty when the route is unregistered', () => {
  assert.deepEqual(campaignsFromResponse(404, null), []);
  assert.deepEqual(clientCampaigns({ campaigns: [{ id: 'camp_1', title: 'Frozen trial' }] }), [
    { id: 'camp_1', title: 'Frozen trial' },
  ]);
  const detail = clientCampaign({
    plan: { id: 'camp_1', project_id: 'lab', plan_digest: digest, trial_count: 2 },
    phase: 'awaiting_review', can_review: true, trial_titles: ['Frozen trial', 'Frozen trial'],
  });
  assert.equal(detail.id, 'camp_1');
  assert.equal(detail.phase, 'awaiting_review');
  assert.equal(detail.can_review, true);
  assert.throws(() => clientCampaigns({ campaigns: [{ id: 'camp_1', title: '' }] }), { message: 'invalid client campaign' });
});

test('coding deliveries keep GET manifests and evidence text, not write envelopes', () => {
  const record = {
    id: 'delivery_1', project_id: 'lab', title: 'Artifact handoff', base_sha: 'a'.repeat(40),
    proposal: { export_id: 'exp_1', file_id: 'file_1', sha256: digest },
  };
  assert.deepEqual(clientDeliveries({ deliveries: [record], runs: [] })[0].title, 'Artifact handoff');
  assert.deepEqual(boundDeliveryKinds(clientDelivery(record)), ['proposal']);
  const evidence = clientDeliveryEvidence({ path: 'proposal.md', sha256: digest, content: '# proposal' });
  assert.equal(evidence.content, '# proposal');
  assert.throws(() => clientDelivery({ ...record, title: '' }), { message: 'invalid client delivery' });
});

test('contributions and GitHub status reuse the published GET envelopes', () => {
  const item = {
    task_id: 'task_1', title: 'Fix the parser', description: 'public goal', project: 'lab',
    source_url: 'https://github.com/phodal/pero/issues/1', repository: 'phodal/pero', state: 'open',
  };
  assert.equal(clientContributions({ contributions: [item] })[0].title, 'Fix the parser');
  assert.equal(clientContribution(item).project, 'lab');
  const status = clientGitHubStatus({
    configured: true, running: false, errors: [],
    repositories: [{
      project_id: 'lab', owner: 'phodal', repo: 'pero', auto_dispatch: false,
      required_label: '', partial: false,
    }],
  });
  assert.equal(status.repositories[0].repo, 'pero');
  assert.throws(() => clientContributions({ contributions: [{ ...item, title: '' }] }), { message: 'invalid client contribution' });
  assert.throws(() => clientGitHubStatus({ configured: true, running: false, errors: [], repositories: {} }), {
    message: 'invalid client github',
  });
});
