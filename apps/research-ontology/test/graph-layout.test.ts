import { deepStrictEqual, ok } from 'node:assert';
import { test } from 'node:test';
import { claimRanks, layeredLayout, schemaColumns, segmentPlacement, type Box, type Layout, type Point } from '../ui-src/graph-layout.ts';
import type { GraphData } from '../ui-src/relation-graph.ts';

const kindOrder = ['study', 'method', 'research_domain', 'dataset', 'metric', 'result'];
/** Tag sizes near what the canvas measures: wide names wrap to two lines. */
const tag = (label: string): Box => label.length > 22 ? {width: 170, height: 45} : {width: 40 + label.length * 7.5, height: 30};

function graph(nodes: [string, string][], edges: [string, string][]): GraphData {
  return {
    nodes: nodes.map(([id, kind]) => ({id, label: id, kind})),
    edges: edges.map(([source, target], index) => ({id: 'e' + index, source, target, predicate: 'uses'})),
  };
}

/** The Project fixture's claims: three study edges and one method edge skip a rank, two comparisons stay in one. */
const claims = graph(
  [['GNN 基准研究 2025', 'study'], ['Graph Transformer', 'method'], ['Message Passing Neural Network', 'method'], ['Random Forest', 'method'],
    ['Measurements', 'dataset'], ['Measurements（同名）', 'dataset'], ['QM9', 'dataset'], ['QM9（同名）', 'dataset'], ['MAE', 'metric'], ['MAE 降低 18%', 'result']],
  [['GNN 基准研究 2025', 'Graph Transformer'], ['Graph Transformer', 'Measurements'], ['Graph Transformer', 'MAE'],
    ['Message Passing Neural Network', 'Measurements（同名）'], ['Message Passing Neural Network', 'Graph Transformer'], ['Graph Transformer', 'QM9'],
    ['GNN 基准研究 2025', 'MAE'], ['GNN 基准研究 2025', 'Measurements（同名）'], ['Random Forest', 'Measurements（同名）'], ['GNN 基准研究 2025', 'Measurements'],
    ['Measurements', 'QM9（同名）'], ['Graph Transformer', 'MAE 降低 18%'], ['Message Passing Neural Network', 'MAE']],
);
/** The fixture's `uses` and `compares_with` Schema: Study skips Method's column, Method compares with itself. */
const schema = graph(
  [['study', 'study'], ['method', 'method'], ['dataset', 'dataset'], ['metric', 'metric']],
  [['study', 'method'], ['study', 'dataset'], ['study', 'metric'], ['method', 'dataset'], ['method', 'metric'], ['method', 'method']],
);

/** Whether the segment from `a` to `b` enters the box centred at `centre` (Liang–Barsky clipping). */
function crosses(a: Point, b: Point, centre: Point, box: Box) {
  let low = 0, high = 1;
  const d = {x: b.x - a.x, y: b.y - a.y};
  for (const [p, q] of [[-d.x, a.x - (centre.x - box.width / 2)], [d.x, centre.x + box.width / 2 - a.x],
    [-d.y, a.y - (centre.y - box.height / 2)], [d.y, centre.y + box.height / 2 - a.y]]) {
    if (p === 0) { if (q < 0) return false; continue; }
    const r = q / p;
    if (p < 0) low = Math.max(low, r); else high = Math.min(high, r);
    if (low > high) return false;
  }
  return true;
}

/** Edges that pass within `clearance` of a tag other than their own ends. */
function throughTags(data: GraphData, boxes: Map<string, Box>, {positions, routes}: Layout, clearance = 16) {
  const padded = (box: Box) => ({width: box.width + 2 * clearance, height: box.height + 2 * clearance});
  return data.edges.filter(edge => edge.source !== edge.target).flatMap(edge => {
    const path = [positions[edge.source], ...routes[edge.id] ?? [], positions[edge.target]];
    return data.nodes.filter(node => node.id !== edge.source && node.id !== edge.target && path.slice(1).some((point, at) =>
      crosses(path[at], point, positions[node.id], padded(boxes.get(node.id)!)))).map(node => edge.source + ' → ' + edge.target + ' crosses ' + node.id);
  });
}

test('every edge keeps clear of the tags it does not connect', () => {
  const rows: [string, GraphData, (data: GraphData) => string[][], 'rows' | 'columns'][] = [
    ['claims', claims, data => claimRanks(data, kindOrder), 'rows'],
    ['schema', schema, schemaColumns, 'columns'],
  ];
  for (const [name, data, ranks, direction] of rows) {
    const boxes = new Map(data.nodes.map(node => [node.id, tag(node.label)]));
    deepStrictEqual(throughTags(data, boxes, layeredLayout(data, ranks(data), boxes, direction)), [], name);
  }
});

test('Study bends around Method in Schema, and Method keeps room above for its self-loop', () => {
  const boxes = new Map(schema.nodes.map(node => [node.id, {width: 90, height: 36}]));
  const {positions, routes} = layeredLayout(schema, schemaColumns(schema), boxes, 'columns');
  deepStrictEqual(Object.keys(routes).sort(), ['e1', 'e2']);
  const above = Object.values(routes).flat().filter(point => point.y < positions.method.y).map(point => positions.method.y - 18 - point.y);
  ok(above.length > 0 && Math.min(...above) >= 40, 'loop room above Method: ' + above);
});

test('a route converts to segment weights and distances that land on its points', () => {
  const source = {x: 10, y: 20}, target = {x: 210, y: 120}, points = [{x: 60, y: 140}, {x: 180, y: 40}];
  const {weights, distances} = segmentPlacement(source, target, points);
  const length = Math.hypot(200, 100), normal = {x: -100 / length, y: 200 / length};
  deepStrictEqual(weights.map((weight, at) => ({
    x: Math.round(source.x + weight * 200 + distances[at] * normal.x),
    y: Math.round(source.y + weight * 100 + distances[at] * normal.y),
  })), points);
});
