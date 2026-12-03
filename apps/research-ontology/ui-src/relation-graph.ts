import { reviewStatus, type Assertion, type Ontology, type ReviewStatus, type Translate } from './ontology.ts';

export type GraphNode = { id: string; label: string; kind: string };
export type GraphEdge = { id: string; source: string; target: string; predicate: string; evidenceCount?: number; rejected?: boolean };
export type GraphData = { nodes: GraphNode[]; edges: GraphEdge[] };
export type RelationGroup = GraphEdge & { subject: GraphNode; object: GraphNode; assertions: Assertion[]; status: ReviewStatus | 'mixed' };

export function instanceGraph(assertions: Assertion[]): { nodes: GraphNode[]; edges: RelationGroup[] } {
  const nodes = new Map<string, GraphNode>();
  const edges = new Map<string, RelationGroup>();
  for (const assertion of assertions) {
    const { subject, subjectType, predicate, object, objectType } = assertion.triple;
    const source = JSON.stringify([subjectType, subject]);
    const target = JSON.stringify([objectType, object]);
    if (!nodes.has(source)) nodes.set(source, {id: source, label: subject, kind: subjectType});
    if (!nodes.has(target)) nodes.set(target, {id: target, label: object, kind: objectType});
    const id = JSON.stringify([source, predicate, target]);
    const group = edges.get(id);
    const status = reviewStatus(assertion);
    if (group) {
      group.assertions.push(assertion);
      group.evidenceCount = group.assertions.length;
      if (group.status !== status) group.status = 'mixed';
      group.rejected = group.status === 'rejected';
    } else {
      edges.set(id, {id, source, target, predicate, subject: nodes.get(source)!, object: nodes.get(target)!,
        assertions: [assertion], status, evidenceCount: 1, rejected: status === 'rejected'});
    }
  }
  return {nodes: [...nodes.values()], edges: [...edges.values()]};
}

export function schemaGraph(ontology: Ontology, t: Translate, activeClass?: string, activeProperty?: string): GraphData {
  const visible = new Set(activeClass ? [activeClass] : activeProperty ? [] : ontology.classes);
  const edges = ontology.relations.flatMap(rule => {
    if (activeProperty && rule.predicate !== activeProperty) return [];
    return rule.domain.flatMap(source => rule.range.flatMap(target => {
      if (rule.sameType && source !== target) return [];
      if (activeClass && source !== activeClass && target !== activeClass) return [];
      visible.add(source);
      visible.add(target);
      return [{id: JSON.stringify([source, rule.predicate, target]), source, target, predicate: rule.predicate}];
    }));
  });
  const nodes = ontology.classes.filter(kind => visible.has(kind)).map(kind => ({id: kind, label: t(kind), kind}));
  return {nodes, edges};
}
