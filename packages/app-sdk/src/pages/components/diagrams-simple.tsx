import type { CSSProperties, JSX } from "react";
import { useChartColor } from "../chart-colors.js";
import { formatValue } from "../chart-model.js";

export interface MatrixAxes { x: readonly [string, string]; y?: readonly [string, string] }
export interface MatrixPoint { label: string; x: number; y: number }
export interface Matrix2x2Props { axes: MatrixAxes; quadrants?: readonly [string, string, string, string]; points: readonly MatrixPoint[] }

const clamp = (number: number) => Math.min(1, Math.max(0, number));
const corners = ["top-left", "top-right", "bottom-left", "bottom-right"] as const;

export function Matrix2x2({ axes, quadrants, points }: Matrix2x2Props): JSX.Element {
  const chartColor = useChartColor();
  const [xLow, xHigh] = axes.x;
  return <figure className="pero-page-matrix" aria-label="2×2 matrix">
    <div className="pero-page-matrix-chart">
      {axes.y && <div className="pero-page-matrix-axis" data-axis="y">
        <span>{axes.y[0]}</span><span>{axes.y[1]} <span className="pero-page-matrix-arrow" aria-hidden="true">→</span></span>
      </div>}
      <div className="pero-page-matrix-plot">
        {quadrants?.map((label, index) => <span className="pero-page-matrix-quadrant" key={index} data-corner={corners[index]}>
          {label}
        </span>)}
        {points.filter(({ x, y }) => Number.isFinite(x) && Number.isFinite(y)).map(({ label, x, y }, index) => {
          const horizontal = clamp(x);
          const vertical = clamp(y);
          return <span key={index} className="pero-page-matrix-point" data-point=""
            data-label-side={horizontal >= 0.5 ? "left" : "right"}
            data-label-edge={vertical > 0.92 ? "top" : vertical < 0.08 ? "bottom" : undefined}
            style={{ left: `${horizontal * 100}%`, bottom: `${vertical * 100}%`, "--matrix-color": chartColor(undefined, 0) } as CSSProperties}>
            <span className="pero-page-matrix-dot" aria-hidden="true" />
            <span className="pero-page-matrix-point-label" title={label}>{label}</span>
          </span>;
        })}
      </div>
      <div className="pero-page-matrix-axis" data-axis="x"><span>{xLow}</span>
        <span>{xHigh} <span className="pero-page-matrix-arrow" aria-hidden="true">→</span></span>
      </div>
    </div>
  </figure>;
}

export interface VennSet { label: string; count?: number | string; items?: readonly string[] }
export interface VennProps { sets: readonly VennSet[]; overlap?: number | string }

const singleCircle = [[144, 76]];
const twoCircles = [[111, 76], [177, 76]];
const threeCircles = [[110, 75], [178, 75], [144, 123]];

function countDisplay(value: number | string) {
  return typeof value === "number" ? formatValue(value) : value;
}

export function Venn({ sets: requested, overlap }: VennProps): JSX.Element | null {
  const chartColor = useChartColor();
  const sets = requested.slice(0, 3);
  if (!sets.length) return null;

  const count = sets.length;
  const height = count === 3 ? 197 : 152;
  const coordinates = count === 3 ? threeCircles : count === 2 ? twoCircles : singleCircle;
  const colors = sets.map((_, index) => chartColor(undefined, index));
  return <figure className="pero-page-venn" aria-label="Set overlap">
    <div className="pero-page-venn-chart" data-sets={count}>
      <div className="pero-page-venn-art">
        <svg viewBox={count === 1 ? "63 0 162 152" : `0 0 288 ${height}`} aria-hidden="true">
          {coordinates.map(([x, y], index) => <circle key={index} cx={x} cy={y} r="65"
            fill={colors[index]} fillOpacity=".16" stroke={colors[index]} strokeWidth="1.3" />)}
        </svg>
        {overlap !== undefined && <output className="pero-page-venn-overlap" aria-label="Shared count" style={{ top: count === 3 ? "47%" : "50%" }}>
          {countDisplay(overlap)}
        </output>}
      </div>
      {sets.map(({ label, count: size, items }, index) => <div className="pero-page-venn-set" data-set={index} key={index}
        style={{ "--venn-color": colors[index] } as CSSProperties}>
        <strong><span aria-hidden="true" />{label}</strong>
        {size !== undefined && <div className="pero-page-venn-count">{countDisplay(size)}</div>}
        {!!items?.length && <ul>{items.map((item, itemIndex) => <li key={itemIndex}>{item}</li>)}</ul>}
      </div>)}
    </div>
  </figure>;
}
