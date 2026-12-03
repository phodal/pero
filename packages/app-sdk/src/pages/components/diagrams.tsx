import { useId, useMemo, useState, type CSSProperties, type JSX } from "react";
import { useChartColor } from "../chart-colors.js";
import { layoutDiagram } from "./diagram-layout.js";
import { OverflowX } from "./overflow-x.js";

export type DiagramNodeKind = "box" | "decision" | "terminal" | "person";
export interface DiagramNode { id: string; label: string; detail?: string; kind?: DiagramNodeKind; avatar?: string; series?: number }
export interface DiagramEdge { from: string; to: string; label?: string; detail?: string; dashed?: boolean }
export interface DiagramProps { nodes: DiagramNode[]; edges: DiagramEdge[]; direction?: "horizontal" | "vertical" }

type Geometry = NonNullable<ReturnType<typeof layoutDiagram>>;

function Arrowhead({ id }: { id: string }) {
  return <defs><marker id={id} viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7"
    orient="auto-start-reverse" markerUnits="userSpaceOnUse">
    <path d="M1 1L7 4L1 7" fill="none" stroke="var(--canvas-subtle, #65707c)" strokeWidth="1.4" />
  </marker></defs>;
}

function initials(label: string) {
  return label.trim().split(/\s+/).slice(0, 2).map(word => Array.from(word)[0] ?? "").join("").toLocaleUpperCase();
}

function Node({ placement, category }: { placement: Geometry["nodes"][number]; category: string }) {
  const { node, x, y, width, height } = placement;
  const kind = node.kind ?? "box";
  const card = kind === "box" && (node.detail !== undefined || node.series !== undefined);
  const horizontalInset = kind === "decision" ? 36 : 0;
  return <g data-diagram-node={kind}>
    <title>{[node.label, node.detail].filter(Boolean).join(" · ")}</title>
    {kind === "decision" && <path className="pero-page-diagram-decision"
      d={`M${x + width / 2} ${y} L${x + width} ${y + height / 2} L${x + width / 2} ${y + height} L${x} ${y + height / 2} Z`} />}
    <foreignObject x={x + horizontalInset} y={y} width={width - 2 * horizontalInset} height={height}>
      <div className="pero-page-diagram-node" data-kind={card ? "card" : kind}
        style={{ "--diagram-category": category } as CSSProperties}>
        {kind === "person" && <span className="pero-page-diagram-avatar" aria-hidden="true">{node.avatar ?? initials(node.label)}</span>}
        <div dir="auto">
          <strong>{node.label}</strong>
          {node.detail && <small>{node.detail}</small>}
        </div>
      </div>
    </foreignObject>
  </g>;
}

function Edge({ connector, marker, vertical }: {
  connector: Geometry["lines"][number]; marker?: string; vertical: boolean;
}) {
  const { edge, path, labelAt, route } = connector;
  const label = [edge.label, edge.reverse?.label].filter(Boolean);
  const detail = [edge.detail, edge.reverse?.detail].filter(Boolean);
  const width = route && vertical ? 88 : 120;
  const labelX = route === "left" ? labelAt.x - width - 4 : route === "right" ? labelAt.x + 4 : labelAt.x - width / 2;
  const labelY = route === "bottom" ? labelAt.y : labelAt.y - (route ? 12 : vertical ? 14 : 26);
  return <g data-return={edge.back || undefined} data-route={route} data-arrowless={!marker || undefined}>
    <title>{[edge.from, edge.to, ...label, ...detail].join(" · ")}</title>
    <path className="pero-page-diagram-edge" d={path} strokeDasharray={edge.dashed ? "5 4" : undefined}
      markerStart={edge.reverse ? marker : undefined} markerEnd={marker} />
    {(label.length > 0 || detail.length > 0) && <foreignObject x={labelX} y={labelY} width={width} height="52">
      <div className="pero-page-diagram-edge-label" dir="auto">
        {label.map((text, index) => <span key={index}>{text}</span>)}
        {detail.map((text, index) => <small key={index}>{text}</small>)}
      </div>
    </foreignObject>}
  </g>;
}

export function Diagram({ nodes, edges, direction = "vertical" }: DiagramProps): JSX.Element | null {
  const id = useId();
  const chartColor = useChartColor();
  const [available, setAvailable] = useState(Number.POSITIVE_INFINITY);

  const graph = useMemo(() => layoutDiagram({ nodes, edges, direction }, available), [nodes, edges, direction, available]);
  if (!graph) return null;
  const marker = graph.arrowless ? undefined : `url(#${id})`;
  return <OverflowX className="pero-page-diagram" label="Flow diagram" onWidthChange={setAvailable}>
    <svg className="pero-page-diagram-canvas" width={graph.width} height={graph.height}
      viewBox={`${-graph.leftInset} 0 ${graph.width} ${graph.height}`} data-direction={graph.direction}>
      <Arrowhead id={id} />
      {graph.lines.map((connector, index) => <Edge key={index} connector={connector} marker={marker} vertical={graph.direction === "vertical"} />)}
      {graph.nodes.map(placement => <Node key={placement.node.id} placement={placement}
        category={placement.node.series !== undefined && placement.node.series >= 0 && placement.node.series < 3
          ? chartColor(undefined, placement.node.series) : "var(--canvas-strong-line, #b0bac5)"} />)}
    </svg>
  </OverflowX>;
}
