import { deepStrictEqual, strictEqual } from 'node:assert';
import { test } from 'node:test';
import {
  alignedObjectKey, historyKind, messages, objectPageKey, referenceEnds, referenceEndText, relativeTime, unlinkEndLabel,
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

test('only a completed alignment opens its object page', () => {
  const prior = owned('obj-prior', 'data', 'dataset', dataset);
  const created = {...prior, id: 'obj-created'};
  const knowledge = (objects: OntologyObject[]): Knowledge => ({
    project: {id: 'p', title: 'Project'}, ontology: {version: 1, classes: [], relations: []},
    assertions: [], objects, invalidRecords: [], revision: objects.length,
  });
  const existing = {kind: 'existing', objectId: 'obj-prior'} as const;
  const fresh = {kind: 'new', label: 'Measurements', owner: null} as const;
  strictEqual(alignedObjectKey(existing, [prior], null), null);
  strictEqual(alignedObjectKey(fresh, [prior], null), null);
  deepStrictEqual(alignedObjectKey(existing, [prior], knowledge([prior])), {kind: 'object', id: 'obj-prior'});
  deepStrictEqual(alignedObjectKey(fresh, [prior], knowledge([prior, created])), {kind: 'object', id: 'obj-created'});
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
    ['Measurements compares with Measurements · as subject', 'Measurements compares with Measurements · as object']);
  deepStrictEqual(referenceEnds([row], end.key).map(item => unlinkEndLabel(row, item.end, t)),
    ['Unlink subject: Measurements compares with Measurements', 'Unlink object: Measurements compares with Measurements']);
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
