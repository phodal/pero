import { deepStrictEqual, strictEqual } from 'node:assert';
import { test } from 'node:test';
import { retainDecisions, type Assertion, type Knowledge, type Triple } from '../ui-src/ontology.ts';
import { instanceGraph, schemaGraph } from '../ui-src/relation-graph.ts';

const triple: Triple = {subject: 'A', subjectType: 'method', predicate: 'uses', object: 'B', objectType: 'method'};
const assertion = (id: string, triple: Triple, decision?: Assertion['decision']): Assertion => ({
  id, triple, decision,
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

test('an older snapshot cannot erase a completed review', () => {
  const previous: Knowledge = {
    project: {id: 'project', title: 'Research Project'}, ontology: {version: 1, classes: ['method'], relations: []},
    assertions: [assertion('first', triple, 'accepted')],
  };
  const loaded = {...previous, assertions: [assertion('first', triple), assertion('second', triple)]};
  deepStrictEqual(retainDecisions(previous, loaded).assertions.map(row => row.decision), ['accepted', undefined]);
  const other = {...loaded, project: {id: 'other', title: 'Other Project'}};
  strictEqual(retainDecisions(previous, other), other);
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
