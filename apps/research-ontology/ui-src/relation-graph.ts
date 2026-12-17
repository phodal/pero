import { keyId, reviewStatus, type Assertion, type Endpoint, type IdentityStatus, type ObjectKey, type Ontology, type ReviewStatus, type Translate } from './ontology.ts';

export type GraphNode = { id: string; label: string; kind: string; identity?: IdentityStatus };
export type EntityNode = GraphNode & { key: ObjectKey; identity: IdentityStatus };
export type GraphEdge = { id: string; source: string; target: string; predicate: string; evidenceCount?: number; rejected?: boolean; pending?: boolean };
export type GraphData = { nodes: GraphNode[]; edges: GraphEdge[] };
export type RelationGroup = GraphEdge & { subject: EntityNode; object: EntityNode; assertions: Assertion[]; status: ReviewStatus | 'mixed' };

export function instanceGraph(assertions: Assertion[]): { nodes: EntityNode[]; edges: RelationGroup[] } {
  const nodes = new Map<string, EntityNode>();
  const edges = new Map<string, RelationGroup>();
  const node = (end: Endpoint) => {
    const id = keyId(end.key);
    if (!nodes.has(id)) nodes.set(id, {id, label: end.label, kind: end.conceptType, key: end.key, identity: end.status});
    return id;
  };
  for (const assertion of assertions) {
    const source = node(assertion.subject);
    const target = node(assertion.object);
    const predicate = assertion.triple.predicate;
    const id = JSON.stringify([source, predicate, target]);
    const group = edges.get(id);
    const status = reviewStatus(assertion);
    if (group) {
      group.assertions.push(assertion);
      group.evidenceCount = group.assertions.length;
      if (group.status !== status) group.status = 'mixed';
      group.pending ||= status === 'needs_review';
      group.rejected = group.status === 'rejected';
    } else {
      edges.set(id, {id, source, target, predicate, subject: nodes.get(source)!, object: nodes.get(target)!,
        assertions: [assertion], status, evidenceCount: 1, pending: status === 'needs_review', rejected: status === 'rejected'});
    }
  }
  return {nodes: [...nodes.values()], edges: [...edges.values()]};
}

/** What the focus loupe reads off a node: the relations drawn to it and the evidence items behind them. A self-relation counts once. */
export function nodeReadings(data: GraphData, id: string): { relations: number; evidence: number } {
  const edges = data.edges.filter(edge => edge.source === id || edge.target === id);
  return {relations: edges.length, evidence: edges.reduce((total, edge) => total + (edge.evidenceCount ?? 1), 0)};
}

/**
 * The name each tag shows. A same-name candidate always says so; an unaligned name says so when
 * another tag shows the same name, so it never reads as the object beside it. A verified object
 * shows its bare name; its ring carries the rest.
 */
export function tagLabels(nodes: GraphNode[], t: Translate): Map<string, string> {
  const shown = new Map<string, number>();
  for (const node of nodes) shown.set(node.label, (shown.get(node.label) ?? 0) + 1);
  return new Map(nodes.map(node => [node.id, node.identity === 'candidate' || node.identity === 'unaligned' && shown.get(node.label)! > 1
    ? t(node.identity + 'Tag', {name: node.label}) : node.label]));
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

/** Keep exact glyph identities and only edges directly incident to the current object. */
export function neighborhood<T extends GraphNode, E extends GraphEdge>(data: {nodes: T[]; edges: E[]}, id: string) {
  const edges = data.edges.filter(edge => edge.source === id || edge.target === id);
  const visible = new Set([id, ...edges.flatMap(edge => [edge.source, edge.target])]);
  return {nodes: data.nodes.filter(node => visible.has(node.id)), edges};
}
