import type { GraphData } from './relation-graph.ts';

export type Box = { width: number; height: number };
export type Point = { x: number; y: number };
/** Node centres, and the points an edge passes through, in order from its source, when a straight line would cross a tag. */
export type Layout = { positions: Record<string, Point>; routes: Record<string, Point[]> };
export type Direction = 'columns' | 'rows';

/** Where a claim's concepts sit when read top to bottom: study, method, data and metrics, result. */
const claimRank: Record<string, number> = {study: 0, method: 1, research_domain: 2, dataset: 2, metric: 2, result: 3};

/**
 * Gaps between tags in a rank and between ranks; the width of the lane a rank-skipping edge takes
 * through a rank, between two lanes, and how far the lane runs straight past the rank so its
 * diagonals keep clear of tag corners; the room above a Schema class kept for its self-loop; and
 * how far outside its rank a same-rank edge runs, plus the step between stacked ones.
 */
type Spacing = { along: number; across: number; lane: number; laneGap: number; overshoot: number; loop: number; channel: number; channelStep: number };
const spacing: Record<Direction, Spacing> = {
  columns: {along: 26, across: 120, lane: 10, laneGap: 12, overshoot: 18, loop: 40, channel: 28, channelStep: 12},
  rows: {along: 32, across: 96, lane: 10, laneGap: 12, overshoot: 18, loop: 0, channel: 28, channelStep: 12},
};

/** Schema columns by role: classes that only send, classes that send and receive, classes that only receive. */
export function schemaColumns(data: GraphData) {
  const sources = new Set<string>(), targets = new Set<string>();
  for (const {source, target} of data.edges) {
    if (source === target) continue;
    sources.add(source);
    targets.add(target);
  }
  const columns: string[][] = [[], [], []];
  for (const {id} of data.nodes) {
    const sends = sources.has(id), receives = targets.has(id);
    columns[sends === receives ? 1 : sends ? 0 : 2].push(id);
  }
  return columns;
}

export function claimRanks(data: GraphData, kindOrder: string[]) {
  const ranks: string[][] = [[], [], [], []];
  const sorted = [...data.nodes].sort((a, b) => kindOrder.indexOf(a.kind) - kindOrder.indexOf(b.kind) || a.label.localeCompare(b.label));
  for (const node of sorted) ranks[claimRank[node.kind] ?? 2].push(node.id);
  return ranks;
}

/**
 * Places ranks in reading order (columns left to right for Schema, rows top to bottom for claims).
 * An edge that skips ranks gets a lane in each rank it crosses, and every rank is ordered by the
 * mean position of its neighbours in two barycentre sweeps, so most edges run forward without
 * crossing and none runs through a tag. A same-rank edge runs outside its rank, on the quieter side.
 */
export function layeredLayout(data: GraphData, ranks: string[][], boxes: Map<string, Box>, direction: Direction): Layout {
  const gap = spacing[direction];
  const columns = direction === 'columns';
  const occupied = ranks.filter(rank => rank.length > 0).map(rank => [...rank]);
  const rankOf = new Map<string, number>();
  occupied.forEach((rank, index) => rank.forEach(id => rankOf.set(id, index)));
  const looped = new Set(data.edges.filter(edge => edge.source === edge.target).map(edge => edge.source));
  const body = (id: string) => {
    const box = boxes.get(id);
    return box ? (columns ? box.height : box.width) : gap.lane;
  };
  const lead = (id: string) => looped.has(id) ? gap.loop : 0;

  const neighbors = new Map<string, string[]>();
  const links: [string, string][] = [];
  const link = (a: string, b: string) => {
    links.push([a, b]);
    neighbors.set(a, [...neighbors.get(a) ?? [], b]);
    neighbors.set(b, [...neighbors.get(b) ?? [], a]);
  };
  const lanes = new Map<string, string[]>();
  for (const edge of data.edges) {
    const from = rankOf.get(edge.source)!, to = rankOf.get(edge.target)!;
    if (from === to) continue;
    const step = to > from ? 1 : -1;
    const chain: string[] = [];
    let previous = edge.source;
    for (let rank = from + step; rank !== to; rank += step) {
      const lane = edge.id + '\u0000' + rank;
      occupied[rank].push(lane);
      rankOf.set(lane, rank);
      link(previous, lane);
      chain.push(lane);
      previous = lane;
    }
    link(previous, edge.target);
    if (chain.length) lanes.set(edge.id, chain);
  }

  const offset = new Map<string, number>();
  const between = (a: string, b: string) => boxes.has(a) || boxes.has(b) ? gap.along : gap.laneGap;
  /** Packs a rank in order, centred on its tags so lanes and loop room do not push them off the reading line. */
  const stack = (rank: string[]) => {
    let start = 0;
    rank.forEach((id, at) => {
      if (at) start += between(rank[at - 1], id);
      offset.set(id, start + lead(id) + body(id) / 2);
      start += lead(id) + body(id);
    });
    const tags = rank.filter(id => boxes.has(id));
    const centre = (offset.get(tags[0])! - body(tags[0]) / 2 + offset.get(tags.at(-1)!)! + body(tags.at(-1)!) / 2) / 2;
    for (const id of rank) offset.set(id, offset.get(id)! - centre);
  };
  occupied.forEach(stack);
  const reorder = (index: number, from: number[]) => {
    const placed = new Set(from.flatMap(at => occupied[at]));
    const centre = (id: string) => {
      const known = (neighbors.get(id) ?? []).filter(other => placed.has(other)).map(other => offset.get(other)!);
      return known.length ? known.reduce((sum, value) => sum + value, 0) / known.length : offset.get(id)!;
    };
    const keyed = occupied[index].map((id, at) => ({id, at, key: centre(id)}));
    occupied[index] = keyed.sort((a, b) => a.key - b.key || a.at - b.at).map(entry => entry.id);
    stack(occupied[index]);
  };
  const range = (from: number, to: number) => Array.from({length: Math.max(0, to - from)}, (_, at) => from + at);
  for (let sweep = 0; sweep < 2; sweep++) {
    for (let index = 1; index < occupied.length; index++) reorder(index, range(0, index));
    for (let index = occupied.length - 2; index >= 0; index--) reorder(index, range(index + 1, occupied.length));
  }

  const line: number[] = [], half: number[] = [];
  let cursor = 0;
  occupied.forEach((ids, index) => {
    const thickness = Math.max(0, ...ids.flatMap(id => boxes.has(id) ? [columns ? boxes.get(id)!.width : boxes.get(id)!.height] : []));
    if (index > 0) cursor += thickness / 2;
    line[index] = cursor;
    half[index] = thickness / 2;
    cursor += thickness / 2 + gap.across;
  });
  const at = (along: number, across: number): Point => columns ? {x: across, y: along} : {x: along, y: across};
  const positions: Record<string, Point> = {};
  for (const id of boxes.keys()) if (rankOf.has(id)) positions[id] = at(offset.get(id)!, line[rankOf.get(id)!]);

  const routes: Record<string, Point[]> = {};
  for (const [id, chain] of lanes) {
    const edge = data.edges.find(item => item.id === id)!;
    const sign = rankOf.get(edge.target)! > rankOf.get(edge.source)! ? 1 : -1;
    routes[id] = chain.flatMap(lane => {
      const rank = rankOf.get(lane)!;
      const reach = half[rank] + gap.overshoot;
      return [at(offset.get(lane)!, line[rank] - sign * reach), at(offset.get(lane)!, line[rank] + sign * reach)];
    });
  }
  const load = (rank: number, next: number) => links
    .filter(([a, b]) => rankOf.get(a) === rank && rankOf.get(b) === next || rankOf.get(a) === next && rankOf.get(b) === rank).length;
  const channels = new Map<string, number>();
  for (const edge of data.edges) {
    const rank = rankOf.get(edge.source)!;
    if (edge.source === edge.target || rankOf.get(edge.target) !== rank) continue;
    const side = load(rank, rank - 1) < load(rank, rank + 1) ? -1 : 1;
    const key = rank + ':' + side, stacked = channels.get(key) ?? 0;
    channels.set(key, stacked + 1);
    const depth = line[rank] + side * (half[rank] + gap.channel + stacked * gap.channelStep);
    const [from, to] = [offset.get(edge.source)!, offset.get(edge.target)!];
    const toward = Math.sign(to - from), leg = (id: string) => Math.min(body(id) / 4, 28);
    const [start, end] = [from + toward * leg(edge.source), to - toward * leg(edge.target)];
    const rim = (id: string) => line[rank] + side * ((columns ? boxes.get(id)!.width : boxes.get(id)!.height) / 2 + 2);
    routes[edge.id] = [at(start, rim(edge.source)), at(start, depth), at(end, depth), at(end, rim(edge.target))];
  }
  return {positions, routes};
}

/** A route as cytoscape segment weights and distances, measured from the line between the two node centres. */
export function segmentPlacement(source: Point, target: Point, points: Point[]) {
  const dx = target.x - source.x, dy = target.y - source.y;
  const length = Math.hypot(dx, dy);
  return {
    weights: points.map(point => ((point.x - source.x) * dx + (point.y - source.y) * dy) / (length * length)),
    distances: points.map(point => ((point.y - source.y) * dx - (point.x - source.x) * dy) / length),
  };
}
