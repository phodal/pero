import { deepStrictEqual, strictEqual } from 'node:assert';
import { test } from 'node:test';
import type { Assertion, Triple } from '../ui-src/ontology.ts';
import { instanceGraph, schemaGraph } from '../ui-src/relation-graph.ts';

test('a directed typed relation owns every assertion with the same triple', () => {
  const triple: Triple = {subject: 'A', subjectType: 'method', predicate: 'uses', object: 'B', objectType: 'method'};
  const assertion = (id: string, triple: Triple, decision?: Assertion['decision']): Assertion => ({
    id, triple, decision,
    evidence: {
      title: 'Source', quote: id,
      source: {paperId: 'paper', paperRevision: 'revision', documentId: 'pdf', fileDigest: 'digest', page: 1, startLine: 1, endLine: 1},
    },
  });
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

test('same-type schema relations only connect each class to itself', () => {
  const classes = ['method', 'metric', 'result'];
  const graph = schemaGraph({
    version: 1, classes,
    relations: [{predicate: 'compares_with', domain: ['method', 'metric'], range: classes, sameType: true}],
  }, key => key, undefined, 'compares_with');
  deepStrictEqual(graph.nodes.map(node => node.id), ['method', 'metric']);
  deepStrictEqual(graph.edges.map(edge => [edge.source, edge.target]), [['method', 'method'], ['metric', 'metric']]);
});
