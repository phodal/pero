import { deepStrictEqual, strictEqual } from 'node:assert';
import { test } from 'node:test';
import { alignedObjectKey, objectPageKey, type Knowledge, type ObjectKey, type OntologyObject } from '../ui-src/ontology.ts';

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

test('a page the person chose wins over the dataset location', () => {
  const chosen: ObjectKey = {kind: 'label', conceptType: 'method', label: 'Transformer'};
  strictEqual(objectPageKey(chosen, [owned('obj-aligned', 'data', 'dataset', dataset)], dataset), chosen);
});
