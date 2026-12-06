import { deepStrictEqual, strictEqual } from 'node:assert';
import { test } from 'node:test';
import {
  alignedObjectKey, alignmentVerified, historyKind, invalidReason, keyReview, messages, objectPageKey, referenceEnds, referenceEndText, relativeTime, unlinkEndLabel,
  type Assertion, type Endpoint, type HistoryEntry, type Knowledge, type ObjectKey, type OntologyObject, type Translate,
} from '../ui-src/ontology.ts';

const dataset = 'ds-' + '1'.repeat(32);
const owned = (id: string, app: string, kind: string, ownerId: string): OntologyObject =>
  ({id, conceptType: 'dataset', label: 'Measurements', owner: {app, kind, id: ownerId, revision: 'r'}});

test('a dataset location shows its object once a later snapshot aligns it', () => {
  const unrelated = [owned('obj-paper', 'paper-agent', 'dataset', dataset), owned('obj-other', 'data', 'dataset', 'ds-' + '2'.repeat(32))];
  strictEqual(objectPageKey(null, unrelated, dataset), null);
  deepStrictEqual(objectPageKey(null, [...unrelated, owned('obj-aligned', 'data', 'dataset', dataset)], dataset),
    {kind: 'object', id: 'obj-aligned'});
  strictEqual(objectPageKey(null, [owned('obj-aligned', 'data', 'dataset', dataset)]), null);
});

test('only a completed alignment at the same location opens its object page', () => {
  const prior = owned('obj-prior', 'data', 'dataset', dataset);
  const created = {...prior, id: 'obj-created'};
  const knowledge = (objects: OntologyObject[]): Knowledge => ({
    project: {id: 'p', title: 'Project'}, ontology: {version: 1, classes: [], relations: []},
    assertions: [], objects, invalidRecords: [], revision: objects.length,
  });
  const existing = {kind: 'existing', objectId: 'obj-prior'} as const;
  const fresh = {kind: 'new', label: 'Measurements', owner: null} as const;
  strictEqual(alignedObjectKey(existing, [prior], null, 1, 1), null);
  strictEqual(alignedObjectKey(fresh, [prior], null, 1, 1), null);
  deepStrictEqual(alignedObjectKey(existing, [prior], knowledge([prior]), 1, 1), {kind: 'object', id: 'obj-prior'});
  deepStrictEqual(alignedObjectKey(fresh, [prior], knowledge([prior, created]), 1, 1), {kind: 'object', id: 'obj-created'});
  strictEqual(alignedObjectKey(existing, [prior], knowledge([prior]), 1, 2), null);
  strictEqual(alignedObjectKey(fresh, [prior], knowledge([prior, created]), 1, 2), null);
});

test('a ring settles only when the snapshot shows every aligned end verified as the chosen object', () => {
  const label: Endpoint = {key: {kind: 'label', conceptType: 'dataset', label: 'Measurements'}, label: 'Measurements', conceptType: 'dataset', status: 'candidate'};
  const linked = (id: string): Endpoint => ({...label, key: {kind: 'object', id}, status: 'verified'});
  const row = (id: string, subject: Endpoint, object: Endpoint): Assertion => ({
    id, subject, object, triple: {subject: 'A', subjectType: 'method', predicate: 'uses', object: 'Measurements', objectType: 'dataset'},
    evidence: {title: 'Paper', quote: id, source: {paperId: 'p', paperRevision: 'r', documentId: 'd', fileDigest: 'f', page: 1, startLine: 1, endLine: 1}},
  });
  const method: Endpoint = {...label, key: {kind: 'label', conceptType: 'method', label: 'A'}, label: 'A', conceptType: 'method', status: 'unaligned'};
  const snapshot = (...assertions: Assertion[]): Knowledge => ({
    project: {id: 'p', title: 'Project'}, ontology: {version: 1, classes: [], relations: []}, assertions, objects: [], invalidRecords: [], revision: 1,
  });
  const key: ObjectKey = {kind: 'object', id: 'obj-m'};
  const both = [{assertionId: 'one', end: 'object'}, {assertionId: 'two', end: 'object'}] as const;
  const rows: [string, Knowledge, readonly { assertionId: string; end: 'subject' | 'object' }[], boolean][] = [
    ['both ends verified as the object', snapshot(row('one', method, linked('obj-m')), row('two', method, linked('obj-m'))), both, true],
    ['one end still a candidate', snapshot(row('one', method, linked('obj-m')), row('two', method, label)), both, false],
    ['verified as another object', snapshot(row('one', method, linked('obj-other')), row('two', method, linked('obj-m'))), both, false],
    ['an assertion the snapshot lacks', snapshot(row('one', method, linked('obj-m'))), both, false],
    ['no ends', snapshot(row('one', method, linked('obj-m'))), [], false],
  ];
  for (const [name, knowledge, ends, verified] of rows) strictEqual(alignmentVerified(knowledge, [...ends], key), verified, name);
});

test('each end of a self-relation has its own align and unlink label', () => {
  const t: Translate = (key, values = {}) => Object.entries(values)
    .reduce((text, [name, value]) => text.replaceAll('{' + name + '}', String(value)), messages[key as keyof typeof messages].en);
  const end: Endpoint = {key: {kind: 'object', id: 'obj-a'}, label: 'Measurements', conceptType: 'dataset', status: 'verified'};
  const row: Assertion = {
    id: 'loop', subject: end, object: end,
    triple: {subject: 'Measurements', subjectType: 'dataset', predicate: 'compares_with', object: 'Measurements', objectType: 'dataset'},
    evidence: {title: 'Paper', quote: 'Quote', source: {paperId: 'p', paperRevision: 'r', documentId: 'd', fileDigest: 'f', page: 1, startLine: 1, endLine: 1}},
  };
  deepStrictEqual(referenceEnds([row], end.key).map(item => referenceEndText(row, item.end, t)),
    ['Measurements compares with Measurements (as subject)', 'Measurements compares with Measurements (as object)']);
  deepStrictEqual(referenceEnds([row], end.key).map(item => unlinkEndLabel(row, item.end, t)),
    ['Unlink subject: Measurements compares with Measurements', 'Unlink object: Measurements compares with Measurements']);
});

test('a candidate review counts each assertion that resolves to it once, by its current decision', () => {
  const at = (key: ObjectKey, label = 'X'): Endpoint => ({key, label, conceptType: 'dataset', status: key.kind === 'object' ? 'verified' : 'candidate'});
  const object: ObjectKey = {kind: 'object', id: 'obj-a'};
  const name: ObjectKey = {kind: 'label', conceptType: 'dataset', label: 'Measurements'};
  const other: ObjectKey = {kind: 'object', id: 'obj-b'};
  const row = (id: string, subject: ObjectKey, objectEnd: ObjectKey, decision?: 'accepted' | 'rejected'): Assertion => ({
    id, subject: at(subject), object: at(objectEnd), decision,
    triple: {subject: 'X', subjectType: 'dataset', predicate: 'compares_with', object: 'X', objectType: 'dataset'},
    evidence: {title: 'Paper', quote: 'Quote', source: {paperId: 'p', paperRevision: 'r', documentId: 'd', fileDigest: 'f', page: 1, startLine: 1, endLine: 1}},
  });
  const rows = [row('1', object, other, 'accepted'), row('2', other, object), row('3', object, object, 'rejected'), row('4', name, other, 'accepted'), row('5', other, other)];
  deepStrictEqual(keyReview(rows, object), {accepted: 1, needsReview: 1, rejected: 1});
  deepStrictEqual(keyReview(rows, name), {accepted: 1, needsReview: 0, rejected: 0});
  deepStrictEqual(keyReview(rows, {kind: 'object', id: 'obj-none'}), {accepted: 0, needsReview: 0, rejected: 0});
});

test('each saved record has one timeline kind, and a record the fold refused is marked as not applied', () => {
  const entry = (action: HistoryEntry['action'], invalid?: string): HistoryEntry =>
    ({assertionId: 'a', action, actor: {kind: 'local_profile'}, atMs: 0, reason: 'why', ...(invalid ? {invalid} : {})});
  const rows: [HistoryEntry, string][] = [
    [entry({kind: 'accept'}), 'accept'],
    [entry({kind: 'reject'}), 'reject'],
    [entry({kind: 'revert'}), 'revert'],
    [entry({kind: 'link', end: 'object', objectId: 'obj-a', created: true}), 'create'],
    [entry({kind: 'link', end: 'subject', objectId: 'obj-a', created: false}), 'merge'],
    [entry({kind: 'unlink', end: 'object', objectId: 'obj-a'}), 'unlink'],
    [entry({kind: 'revert'}, 'This assertion has no review decision to revert'), 'invalid'],
  ];
  deepStrictEqual(rows.map(([item]) => historyKind(item)), rows.map(([, kind]) => kind));
});

test('each reason the Host gives for a record it did not apply reads in both locales', () => {
  const rows: [string, string, string][] = [
    ['This assertion already has a review decision. Revert it before deciding again.', 'invalidAlreadyDecided', '此断言已有审核决定，不能再次决定'],
    ['This assertion has no review decision to revert', 'invalidNoDecision', '此断言没有可撤回的审核决定'],
    ['This reference is already aligned. Unlink it before choosing another object.', 'invalidAlreadyAligned', '此引用已对齐到其他对象'],
    ['This reference is not aligned to that object', 'invalidNotAligned', '此引用并未对齐到该对象'],
    ['The record names an assertion this Project does not have', 'invalidUnknownAssertion', '记录指向的断言不在此项目中'],
    ['The record links an object this Project does not have', 'invalidUnknownObject', '记录关联的对象不在此项目中'],
    ['The object type does not match this reference', 'invalidTypeMismatch', '对象类型与此引用不符'],
    ['Several saved assertions share this ID. Fix the Project ontology file before acting on it.', 'invalidDuplicateAssertion', '多条已保存的断言使用了同一 ID'],
    ['A reason added to the Host later', 'invalidUnknown', '此记录与项目的审核记录不符'],
  ];
  deepStrictEqual(rows.map(([error]) => invalidReason(error)), rows.map(([, key]) => key));
  deepStrictEqual(rows.map(([, key]) => messages[key as keyof typeof messages].zh), rows.map(([, , zh]) => zh));
  for (const [, key] of rows) strictEqual(Boolean(messages[key as keyof typeof messages].en), true, key);
});

test('a record time reads in the largest whole unit before now', () => {
  const now = Date.UTC(2026, 11, 6, 8, 0);
  const rows: [number, string, string][] = [
    [now - 30_000, 'en', 'now'],
    [now - 6 * 3_600_000 - 40 * 60_000, 'en', '6 hours ago'],
    [now - 3 * 86_400_000, 'en', '3 days ago'],
    [now - 8 * 86_400_000, 'en', 'last week'],
    [now - 6 * 3_600_000, 'zh-CN', '6小时前'],
  ];
  deepStrictEqual(rows.map(([at, locale]) => relativeTime(at, now, locale)), rows.map(([, , text]) => text));
});

test('a page the person chose wins over the dataset location', () => {
  const chosen: ObjectKey = {kind: 'label', conceptType: 'method', label: 'Transformer'};
  strictEqual(objectPageKey(chosen, [owned('obj-aligned', 'data', 'dataset', dataset)], dataset), chosen);
});
