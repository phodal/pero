import { computeDAGLayout } from "../dag-layout.js";
import type { DiagramEdge, DiagramNode, DiagramProps } from "./diagrams.js";

type Direction = NonNullable<DiagramProps["direction"]>;
type Point = { x: number; y: number };
type Size = { width: number; height: number };
type NodeSize = Size & { node: DiagramNode };
type Placement = NodeSize & Point & { exit: number };
type RankedEdge = DiagramEdge & { back: boolean; reverse?: DiagramEdge };
type Line = { path: string; labelAt: Point; edge: RankedEdge; route?: "left" | "right" | "bottom" };

const inset = 16;
const clearance = 7;
const nodeGap = 22;

function textWidth(text: string): number {
  return Array.from(text).reduce((length, char) => length + (char.charCodeAt(0) > 255 ? 12 : 6.5), 0);
}

function lineCount(text: string, width: number): number {
  let lines = 1;
  let used = 0;
  for (const word of text.split(/\s+/)) {
    const next = textWidth(word);
    if (used && used + 7 + next > width) {
      lines++;
      used = 0;
    }
    const total = used ? used + 7 + next : next;
    const remaining = total - Math.max(0, Math.ceil(total / width) - 1) * width;
    lines += Math.max(0, Math.ceil(total / width) - 1);
    used = remaining;
  }
  return lines;
}

function measure(node: DiagramNode): NodeSize {
  const chrome = node.kind === "person" ? 56 : 24;
  const text = Math.max(76, Math.min(170, Math.max(textWidth(node.label), textWidth(node.detail ?? "")) + 5));
  const height = lineCount(node.label, text - 5) * 17 + (node.detail ? lineCount(node.detail, text - 5) * 15 : 0);
  if (node.kind === "decision") {
    return { node, width: text + 78, height: Math.max(72, height * 2 + 18) };
  }
  return { node, width: text + chrome, height: Math.max(node.kind === "person" ? 50 : 38, height + 18) };
}

function placeRanks(ranks: NodeSize[][], direction: Direction, rankGap: number) {
  const vertical = direction === "vertical";
  const cross = (size: Size) => vertical ? size.width : size.height;
  const along = (size: Size) => vertical ? size.height : size.width;
  const spans = ranks.map(rank => rank.reduce((sum, node) => sum + cross(node), 0) + (rank.length - 1) * nodeGap);
  const crossSpan = Math.max(...spans);
  const nodes = new Map<string, Placement>();
  let offset = inset;
  ranks.forEach((rank, index) => {
    const layer = Math.max(...rank.map(along));
    let start = inset + (crossSpan - spans[index]) / 2;
    for (const node of rank) {
      const center = offset + (layer - along(node)) / 2;
      nodes.set(node.node.id, {
        ...node, x: vertical ? start : center, y: vertical ? center : start, exit: offset + layer + rankGap / 2,
      });
      start += cross(node) + nodeGap;
    }
    offset += layer + rankGap;
  });
  const flowSpan = offset - rankGap + inset;
  return { nodes, width: vertical ? crossSpan + 2 * inset : flowSpan, height: vertical ? flowSpan : crossSpan + 2 * inset };
}

function sideIntersections(node: Placement, placements: Iterable<Placement>, left: boolean) {
  const y = node.y + node.height / 2;
  const end = left ? node.x : node.x + node.width;
  let count = 0;
  for (const other of placements) {
    if (other === node || y <= other.y || y >= other.y + other.height) continue;
    if (left ? other.x < end : other.x + other.width > end) count++;
  }
  return count;
}

function connectors(edges: RankedEdge[], placement: ReturnType<typeof placeRanks>, direction: Direction, options: {
  stacked: boolean; arrowless: boolean;
}) {
  const vertical = direction === "vertical";
  const lanes = { left: 0, right: 0, bottom: 0 };
  const labelled = new Set<keyof typeof lanes>();
  const lines: Line[] = [];
  for (const edge of edges) {
    const source = placement.nodes.get(edge.from)!;
    const target = placement.nodes.get(edge.to)!;
    if (edge.back || (options.stacked && target.y - (source.y + source.height) > 96)) {
      const intersections = (left: boolean) => sideIntersections(source, placement.nodes.values(), left) +
        sideIntersections(target, placement.nodes.values(), left);
      const left = vertical && intersections(true) < intersections(false);
      const route = vertical ? left ? "left" : "right" : "bottom";
      const offset = 6 + lanes[route]++ * 13;
      const lane = left ? -offset : (vertical ? placement.width : placement.height) + offset;
      const start = vertical
        ? { x: left ? source.x - clearance : source.x + source.width + clearance, y: source.y + source.height / 2 }
        : { x: source.x + source.width / 2, y: source.y + source.height + clearance };
      const end = vertical
        ? { x: left ? target.x - clearance : target.x + target.width + clearance, y: target.y + target.height / 2 }
        : { x: target.x + target.width / 2, y: target.y + target.height + clearance };
      const path = vertical
        ? `M${start.x} ${start.y} H${lane} V${end.y} H${end.x}`
        : `M${start.x} ${start.y} V${lane} H${end.x} V${end.y}`;
      const labelAt = vertical ? { x: lane, y: (start.y + end.y) / 2 }
        : { x: (start.x + end.x) / 2, y: lane + 12 };
      lines.push({ path, labelAt, edge, route });
      if (edge.label || edge.detail) labelled.add(route);
      continue;
    }
    const start = vertical
      ? { x: source.x + source.width / 2, y: source.y + source.height + clearance }
      : { x: source.x + source.width + clearance, y: source.y + source.height / 2 };
    const end = vertical ? { x: target.x + target.width / 2, y: target.y - clearance }
      : { x: target.x - clearance, y: target.y + target.height / 2 };
    const middle = { x: (start.x + end.x) / 2, y: (start.y + end.y) / 2 };
    if (options.arrowless && !options.stacked) middle[vertical ? "y" : "x"] = source.exit;
    const path = vertical
      ? `M${start.x} ${start.y} V${middle.y} H${end.x} V${end.y}`
      : `M${start.x} ${start.y} H${middle.x} V${end.y} H${end.x}`;
    lines.push({ path, labelAt: middle, edge });
  }
  const extra = (side: keyof typeof lanes, labelSpace: number) =>
    lanes[side] ? 12 + 13 * lanes[side] + (labelled.has(side) ? labelSpace : 0) : 0;
  const leftInset = extra("left", 88);
  return {
    lines,
    leftInset,
    width: placement.width + leftInset + extra("right", 88),
    height: placement.height + extra("bottom", 42),
  };
}

export function layoutDiagram({ nodes: requested, edges: requestedEdges, direction = "vertical" }: DiagramProps, available: number) {
  const nodes = new Map<string, NodeSize>();
  for (const node of requested) if (!nodes.has(node.id)) nodes.set(node.id, measure(node));
  if (!nodes.size) return null;

  const edges = requestedEdges.filter(({ from, to }) => from !== to && nodes.has(from) && nodes.has(to));
  const ranked = computeDAGLayout({ nodes: [...nodes.values()].map(({ node }) => node), edges });
  const ranks = ranked.ranks.map(rank => rank.nodeIds.map(id => nodes.get(id)!));
  const arrowless = edges.length === nodes.size - 1 && new Set(edges.map(edge => edge.to)).size === edges.length &&
    edges.every((edge, index) => !edge.label && !edge.detail && !edge.dashed && !ranked.edges[index].isBackEdge);

  const pairKey = (from: string, to: string) => JSON.stringify([from, to]);
  const edgeIndices = new Map(edges.map(({ from, to }, index) => [pairKey(from, to), index]));
  const hidden = new Set<number>();
  const visible: RankedEdge[] = [];
  edges.forEach((edge, index) => {
    if (hidden.has(index)) return;
    const back = ranked.edges[index].isBackEdge;
    const reverseIndex = edgeIndices.get(pairKey(edge.to, edge.from));
    if (reverseIndex !== undefined && nodes.get(edge.from)!.node.kind !== "decision" && nodes.get(edge.to)!.node.kind !== "decision") {
      if (back) return;
      hidden.add(reverseIndex);
      visible.push({ ...edge, back, reverse: edges[reverseIndex] });
    } else visible.push({ ...edge, back });
  });

  function layout(orientation: Direction, stacked = false) {
    const rows = stacked ? ranks.flatMap(rank => rank.map(node => [node])) : ranks;
    const placement = placeRanks(rows, orientation, orientation === "vertical" ? 60 : 92);
    const geometry = connectors(visible, placement, orientation, { stacked, arrowless });
    return { ...geometry, nodes: [...placement.nodes.values()], direction: orientation, arrowless };
  }

  const preferred = layout(direction);
  if (preferred.width <= available) return preferred;
  const vertical = direction === "vertical" ? preferred : layout("vertical");
  if (vertical.width <= available) return vertical;
  const stacked = layout("vertical", true);
  if (direction === "horizontal" && preferred.width < vertical.width && preferred.width < stacked.width) return preferred;
  return stacked.width < vertical.width ? stacked : vertical;
}
