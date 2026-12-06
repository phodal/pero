import { deepStrictEqual, strictEqual } from 'node:assert';
import { test } from 'node:test';
import {
  messages, newerKnowledge, referenceEnds, type Assertion, type Endpoint, type Knowledge, type Translate, type Triple,
} from '../ui-src/ontology.ts';
import { instanceGraph, nodeReadings, schemaGraph, tagLabels } from '../ui-src/relation-graph.ts';

const triple: Triple = {subject: 'A', subjectType: 'method', predicate: 'uses', object: 'B', objectType: 'method'};
const unresolved = (label: string, conceptType: string): Endpoint =>
  ({key: {kind: 'label', conceptType, label}, label, conceptType, status: 'unaligned'});
const aligned = (id: string, label: string, conceptType: string): Endpoint =>
  ({key: {kind: 'object', id}, label, conceptType, status: 'verified'});
const assertion = (id: string, triple: Triple, decision?: Assertion['decision'], ends?: Partial<Pick<Assertion, 'subject' | 'object'>>): Assertion => ({
  id, triple, decision,
  subject: unresolved(triple.subject, triple.subjectType),
  object: unresolved(triple.object, triple.objectType),
  ...ends,
  evidence: {
    title: 'Source', quote: id,
    source: {paperId: 'paper', paperRevision: 'revision', documentId: 'pdf', fileDigest: 'digest', page: 1, startLine: 1, endLine: 1},
  },
});

test('a directed typed relation owns every assertion with the same triple', () => {
  const {edges} = instanceGraph([
    assertion('first quote', triple, 'accepted'),
    assertion('second quote', triple, 'rejected'),
    assertion('reverse', {...triple, subject: 'B', object: 'A'}),
    assertion('other class', {...triple, objectType: 'dataset'}),
    assertion('other predicate', {...triple, predicate: 'compares_with'}),
  ]);
  strictEqual(edges.length, 4);
  strictEqual(edges[0].evidenceCount, 2);
  strictEqual(edges[0].status, 'mixed');
  strictEqual(edges[0].rejected, false);
  deepStrictEqual(edges[0].assertions.map(row => row.id), ['first quote', 'second quote']);
});

test('a node reads the relations drawn to it and the evidence behind them, a self-relation once', () => {
  const graph = instanceGraph([
    assertion('first quote', triple, 'accepted'),
    assertion('second quote', triple),
    assertion('reverse', {...triple, subject: 'B', object: 'A'}),
    assertion('loop', {...triple, object: 'A', predicate: 'compares_with'}),
    assertion('elsewhere', {...triple, subject: 'C', object: 'D'}),
  ]);
  const id = (label: string) => graph.nodes.find(node => node.label === label)!.id;
  const rows: [string, { relations: number; evidence: number }][] = [
    ['A', {relations: 3, evidence: 4}], ['B', {relations: 2, evidence: 3}], ['D', {relations: 1, evidence: 1}],
  ];
  for (const [label, readings] of rows) deepStrictEqual(nodeReadings(graph, id(label)), readings, label);
  deepStrictEqual(nodeReadings(graph, 'missing'), {relations: 0, evidence: 0});
});

test('same-name datasets aligned to different objects stay separate nodes', () => {
  const uses = {...triple, object: 'Measurements', objectType: 'dataset'};
  const {nodes, edges} = instanceGraph([
    assertion('first', uses, null, {object: aligned('obj-1', 'Measurements', 'dataset')}),
    assertion('second', uses, null, {object: aligned('obj-2', 'Measurements', 'dataset')}),
    assertion('v1', uses),
  ]);
  deepStrictEqual(nodes.filter(node => node.label === 'Measurements').map(node => node.identity), ['verified', 'verified', 'unaligned']);
  strictEqual(edges.length, 3);
});

test('unaligned names group by the Host key exactly, so case or spacing variants stay apart', () => {
  const uses = {...triple, object: 'Measurements', objectType: 'dataset'};
  const rows = [assertion('first', uses), assertion('again', uses),
    assertion('upper', {...uses, object: 'MEASUREMENTS'}), assertion('spaced', {...uses, object: 'Measurements  '})];
  const {nodes} = instanceGraph(rows);
  deepStrictEqual(nodes.filter(node => node.kind === 'dataset').map(node => node.label), ['Measurements', 'MEASUREMENTS', 'Measurements  ']);
  deepStrictEqual(referenceEnds(rows, {kind: 'label', conceptType: 'dataset', label: 'Measurements'}).map(end => end.assertionId), ['first', 'again']);
});

test('an end resolves to an object page key on either side', () => {
  const loop = assertion('loop', triple, null, {subject: aligned('obj-1', 'A', 'method'), object: aligned('obj-1', 'A', 'method')});
  deepStrictEqual(referenceEnds([loop, assertion('other', triple)], {kind: 'object', id: 'obj-1'}),
    [{assertionId: 'loop', end: 'subject'}, {assertionId: 'loop', end: 'object'}]);
  deepStrictEqual(referenceEnds([loop, assertion('other', triple)], {kind: 'label', conceptType: 'method', label: 'B'}),
    [{assertionId: 'other', end: 'object'}]);
});

test('an older snapshot cannot erase a completed review', () => {
  const previous: Knowledge = {
    project: {id: 'project', title: 'Research Project'}, ontology: {version: 1, classes: ['method'], relations: []},
    assertions: [assertion('first', triple, 'accepted')], objects: [], invalidRecords: [], revision: 2,
  };
  const stale = {...previous, assertions: [assertion('first', triple)], revision: 1};
  strictEqual(newerKnowledge(previous, stale), previous);
  const reverted = {...stale, revision: 3};
  strictEqual(newerKnowledge(previous, reverted), reverted);
  const other = {...stale, project: {id: 'other', title: 'Other Project'}};
  strictEqual(newerKnowledge(previous, other), other);
});

test('a tag qualifies its name only when it could be taken for another object', () => {
  const translate = (locale: 'en' | 'zh'): Translate => (key, values = {}) => Object.entries(values)
    .reduce((text, [name, value]) => text.replaceAll('{' + name + '}', String(value)), messages[key as keyof typeof messages][locale]);
  const nodes = [
    {id: 'verified', label: 'Measurements', kind: 'dataset', identity: 'verified'},
    {id: 'candidate', label: 'Measurements', kind: 'dataset', identity: 'candidate'},
    {id: 'lone candidate', label: 'QM9', kind: 'dataset', identity: 'candidate'},
    {id: 'shared', label: 'MAE', kind: 'metric', identity: 'unaligned'},
    {id: 'shared too', label: 'MAE', kind: 'result', identity: 'unaligned'},
    {id: 'lone', label: 'Random Forest', kind: 'method', identity: 'unaligned'},
    {id: 'class', label: 'Method', kind: 'method'},
  ] as const;
  const rows: ['en' | 'zh', string[]][] = [
    ['en', ['Measurements', 'Measurements (same name)', 'QM9 (same name)', 'MAE (unaligned)', 'MAE (unaligned)', 'Random Forest', 'Method']],
    ['zh', ['Measurements', 'Measurements（同名）', 'QM9（同名）', 'MAE（未对齐）', 'MAE（未对齐）', 'Random Forest', 'Method']],
  ];
  for (const [locale, labels] of rows) deepStrictEqual([...tagLabels([...nodes], translate(locale)).values()], labels, locale);
});

test('same-type schema relations only connect each class to itself', () => {
  const classes = ['method', 'metric', 'result'];
  const graph = schemaGraph({
    version: 1, classes,
    relations: [{predicate: 'compares_with', domain: ['method', 'metric'], range: classes, sameType: true}],
  }, key => key, undefined, 'compares_with');
  deepStrictEqual(graph.nodes.map(node => node.id), ['method', 'metric']);
  deepStrictEqual(graph.edges.map(edge => [edge.source, edge.target]), [['method', 'method'], ['metric', 'metric']]);
});
