import assert from 'node:assert/strict';
import test from 'node:test';
import { blankRunInput, restoreRunDraft, runDraftKey, submittedRun } from './run-draft.ts';

const input = {
  title: 'Check curve', prompt: 'Fit the discharge curve', acceptance: 'Publish residuals',
  workspaceKey: 'lab', agentId: 'analysis', workerId: 'worker_a',
};

test('restoring an editable or submitted run draft preserves its revision of the request', () => {
  assert.equal(restoreRunDraft(null), undefined);
  for (const [requestId, fields] of [[null, blankRunInput], ['once', input]] as const) {
    const stored = JSON.stringify({ input: { ...fields, token: 'untrusted extra field' }, requestId });
    const draft = restoreRunDraft(stored);
    assert.deepEqual(draft, { input: fields, requestId });
    assert.deepEqual(submittedRun(draft!, 'fresh'), { ...fields, requestId: requestId ?? 'fresh' });
  }
  for (const bad of ['{}', 'null', '{', JSON.stringify({ input: blankRunInput, requestId: 'unconfirmed' })]) {
    assert.throws(() => restoreRunDraft(bad));
  }
});

test('the authenticated origin, client identity and shared project isolate stored requests', () => {
  const scope = runDraftKey('https://host', 'client/a', 'shared');
  for (const [origin, client, project] of [
    ['https://other', 'client/a', 'shared'], ['https://host', 'another', 'shared'],
    ['https://host', 'client/a', 'other'], ['https://host', 'client', 'a/shared'],
  ]) assert.notEqual(runDraftKey(origin, client, project), scope);
});
