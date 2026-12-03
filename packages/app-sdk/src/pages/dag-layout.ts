type Direction = "vertical" | "horizontal";
type Connection = { from: string; to: string };

export type DAGLayoutOptions = {
  nodes?: { id: string }[];
  edges?: Connection[];
  direction?: Direction;
  nodeWidth?: number;
  nodeHeight?: number;
  rankGap?: number;
  nodeGap?: number;
  padding?: number;
};

export type DAGLayoutNode = { id: string; x: number; y: number; rank: number; order: number };
export type DAGLayoutEdge = Connection & {
  sourceX: number;
  sourceY: number;
  targetX: number;
  targetY: number;
  isBackEdge: boolean;
};
export type DAGLayoutRank = { rank: number; x: number; y: number; width: number; height: number; nodeIds: string[] };
export type DAGLayoutResult = {
  nodes: DAGLayoutNode[];
  edges: DAGLayoutEdge[];
  ranks: DAGLayoutRank[];
  direction: Direction;
  width: number;
  height: number;
};

function rankGraph(ids: string[], connections: Connection[]) {
  const outgoing = new Map(ids.map(id => [id, [] as { to: string; index: number }[]]));
  connections.forEach(({ from, to }, index) => outgoing.get(from)!.push({ to, index }));

  const state = new Map<string, "visiting" | "visited">();
  const backEdges = new Set<number>();
  const order: string[] = [];
  for (const id of ids) {
    if (state.has(id)) continue;
    const pending = [{ id, next: 0 }];
    state.set(id, "visiting");
    while (pending.length) {
      const node = pending[pending.length - 1];
      const edge = outgoing.get(node.id)![node.next++];
      if (!edge) {
        state.set(node.id, "visited");
        order.push(node.id);
        pending.pop();
        continue;
      }
      const target = state.get(edge.to);
      if (target === "visiting") backEdges.add(edge.index);
      if (target === undefined) {
        state.set(edge.to, "visiting");
        pending.push({ id: edge.to, next: 0 });
      }
    }
  }

  const ranks = new Map(ids.map(id => [id, 0]));
  for (const id of order.reverse()) {
    const next = ranks.get(id)! + 1;
    for (const edge of outgoing.get(id)!) {
      if (!backEdges.has(edge.index)) ranks.set(edge.to, Math.max(next, ranks.get(edge.to)!));
    }
  }
  return { ranks, backEdges };
}

export function computeDAGLayout({ nodes: options = [], edges: requested = [], direction = "vertical",
  nodeWidth = 160, nodeHeight = 40, rankGap = 64, nodeGap = 48, padding = 24 }: DAGLayoutOptions): DAGLayoutResult {
  const ids = [...new Set(options.map(node => node.id))];
  const valid = new Set(ids);
  const edges = requested.filter(({ from, to }) => valid.has(from) && valid.has(to));
  const { ranks: order, backEdges } = rankGraph(ids, edges);
  const layers: string[][] = [];
  for (const id of ids) {
    const rank = order.get(id)!;
    (layers[rank] ??= []).push(id);
  }

  const vertical = direction === "vertical";
  const crossNodeSize = vertical ? nodeWidth : nodeHeight;
  const layerNodeSize = vertical ? nodeHeight : nodeWidth;
  const layerWidths = layers.map(layer => layer.length * crossNodeSize + (layer.length - 1) * nodeGap);
  const crossSize = layerWidths.reduce((maximum, width) => Math.max(maximum, width), 0);
  const flowSize = layers.length * layerNodeSize + Math.max(0, layers.length - 1) * rankGap;
  const positions = new Map<string, DAGLayoutNode>();

  const ranks = layers.map((nodeIds, rank) => {
    const span = layerWidths[rank];
    const cross = padding + (crossSize - span) / 2;
    const along = padding + rank * (layerNodeSize + rankGap);
    nodeIds.forEach((id, order) => {
      const offset = cross + order * (crossNodeSize + nodeGap);
      positions.set(id, { id, x: vertical ? offset : along, y: vertical ? along : offset, rank, order });
    });
    return { rank, x: vertical ? cross : along, y: vertical ? along : cross,
      width: vertical ? span : nodeWidth, height: vertical ? nodeHeight : span, nodeIds };
  });

  return {
    nodes: ids.map(id => positions.get(id)!),
    edges: edges.map(({ from, to }, index) => {
      const source = positions.get(from)!;
      const target = positions.get(to)!;
      return {
        from, to,
        sourceX: source.x + (vertical ? nodeWidth / 2 : nodeWidth),
        sourceY: source.y + (vertical ? nodeHeight : nodeHeight / 2),
        targetX: target.x + (vertical ? nodeWidth / 2 : 0),
        targetY: target.y + (vertical ? 0 : nodeHeight / 2),
        isBackEdge: backEdges.has(index),
      };
    }),
    ranks,
    direction,
    width: (vertical ? crossSize : flowSize) + 2 * padding,
    height: (vertical ? flowSize : crossSize) + 2 * padding,
  };
}
