import { useId, useState, type JSX } from "react";
import { useChartColor } from "../chart-colors.js";
import { axisBounds, formatValue, nextChartPoint, valuesToTicks } from "../chart-model.js";
import { ChartReadout } from "../charts.js";
import { Legend } from "./charts.js";

export interface ScatterPoint { x: number; y: number; label?: string; size?: number; series?: string }
export interface ScatterMeasure { name?: string; unit?: string; format?: (value: number) => string }
export interface ScatterAxis extends ScatterMeasure { floor?: number; ceiling?: number }
export interface ScatterProps { points: readonly ScatterPoint[]; x?: ScatterAxis; y?: ScatterAxis;
  size?: ScatterMeasure; trend?: boolean; legend?: boolean }

function leastSquares(points: readonly ScatterPoint[]) {
  const count = points.length;
  const means = points.reduce((sum, point) => ({ x: sum.x + point.x / count, y: sum.y + point.y / count }), { x: 0, y: 0 });
  const { numerator, denominator } = points.reduce((sum, point) => {
    const horizontal = point.x - means.x;
    return { numerator: sum.numerator + horizontal * (point.y - means.y), denominator: sum.denominator + horizontal ** 2 };
  }, { numerator: 0, denominator: 0 });
  if (!denominator) return null;
  const slope = numerator / denominator;
  return Number.isFinite(slope) ? (value: number) => means.y + (value - means.x) * slope : null;
}

function formatted(value: number, measure: ScatterMeasure) {
  return measure.format?.(value) ?? [formatValue(value), measure.unit?.trim()].filter(Boolean).join(" ");
}

export function Scatter({ points, x = {}, y = {}, size = {}, trend, legend = true }: ScatterProps): JSX.Element | null {
  const id = useId();
  const chartColor = useChartColor();
  const [pointer, setPointer] = useState<number | null>(null);
  const [keyboard, setKeyboard] = useState<number | null>(null);
  const visible = points.filter(point => Number.isFinite(point.x) && Number.isFinite(point.y));
  if (!visible.length) return null;
  const xRange = axisBounds(visible.map(point => point.x), { beginAtZero: false, yMin: x.floor, yMax: x.ceiling });
  const yRange = axisBounds(visible.map(point => point.y), { beginAtZero: false, yMin: y.floor, yMax: y.ceiling });
  const left = 56, top = 20, right = 584, bottom = 184;
  const along = (value: number) => left + (value - xRange.min) / xRange.span * (right - left);
  const up = (value: number) => bottom - (value - yRange.min) / yRange.span * (bottom - top);
  const fit = trend && leastSquares(visible);
  const names = [...new Set(visible.map(point => point.series).filter(name => name !== undefined))];
  const biggest = visible.reduce((max, { size: measure = 0 }) => Number.isFinite(measure) ? Math.max(max, measure) : max, 0);
  const plotted = visible.filter(point => point.x >= xRange.min && point.x <= xRange.max && point.y >= yRange.min && point.y <= yRange.max);
  const activeIndex = pointer ?? keyboard;
  const active = activeIndex === null ? undefined : plotted[activeIndex];
  const readout = activeIndex !== null && active ? {
    label: active.label ?? active.series ?? `Point ${activeIndex + 1}`,
    values: [
      { name: y.name ?? "y", value: formatted(active.y, y) },
      { name: x.name ?? "x", value: formatted(active.x, x) },
      ...(active.size === undefined || !Number.isFinite(active.size) ? []
        : [{ name: size.name ?? "Size", value: formatted(active.size, size) }]),
    ],
  } : undefined;
  return (
    <figure className="pero-page-flow">
      {legend && names.length > 0 && <Legend names={names} dots />}
      <div className="pero-canvas-chart pero-page-scatter">
        <svg className="pero-page-plot" viewBox="0 0 600 232" role="img" aria-label={`${y.name ?? "y"} by ${x.name ?? "x"}`}
          tabIndex={plotted.length ? 0 : undefined} aria-describedby={plotted.length ? id + "-keyboard" : undefined}
          onFocus={() => setKeyboard(0)} onBlur={() => setKeyboard(null)} onPointerLeave={() => setPointer(null)}
          onKeyDown={event => {
            if (event.key === "Escape") {
              setPointer(null);
              setKeyboard(null);
              return;
            }
            const next = nextChartPoint(event.key, keyboard ?? 0, plotted.length);
            if (next === undefined) return;
            event.preventDefault();
            setPointer(null);
            setKeyboard(next);
          }}>
          <defs><clipPath id={id}><rect x={left} y={top} width={right - left} height={bottom - top} /></clipPath></defs>
          {valuesToTicks(yRange).map(value => <g key={value}>
            <line x1={left} x2={right} y1={up(value)} y2={up(value)} stroke="var(--canvas-line, #dcdfe4)" />
            <text x={left - 6} y={up(value)} dominantBaseline="middle" textAnchor="end">{formatted(value, y)}</text>
          </g>)}
          {valuesToTicks(xRange).map(value => <text x={along(value)} y={bottom + 16} textAnchor="middle" key={value}>{formatted(value, x)}</text>)}
          {x.name && <text x={(left + right) / 2} y={bottom + 35} textAnchor="middle">{x.name}</text>}
          {y.name && <text transform={`translate(12 ${(bottom + top) / 2}) rotate(-90)`} textAnchor="middle">{y.name}</text>}
          <g clipPath={`url(#${id})`}>
            {fit && <line x1={left} x2={right} y1={up(fit(xRange.min))} y2={up(fit(xRange.max))}
              stroke="currentColor" strokeDasharray="4 4" />}
          </g>
          <g>
            {plotted.map((point, index) => {
              const measure = point.size;
              const radius = biggest > 0 && measure !== undefined && Number.isFinite(measure)
                ? Math.max(2.5, 8 * Math.sqrt(Math.max(0, measure) / biggest)) : 4;
              const cx = along(point.x);
              const cy = up(point.y);
              return <g key={index} onPointerEnter={() => setPointer(index)} onPointerDown={() => setPointer(index)}
                onPointerLeave={() => setPointer(null)}>
                <circle cx={cx} cy={cy} r={Math.max(radius, 10)} fill="transparent" aria-hidden="true" />
                <circle cx={cx} cy={cy} r={radius} data-active={activeIndex === index || undefined}
                  fill={chartColor(undefined, point.series === undefined ? 0 : names.indexOf(point.series))} pointerEvents="none" />
              </g>;
            })}
          </g>
        </svg>
        <span id={id + "-keyboard"} hidden>Use the arrow keys to read values. Press Escape to close the detail.</span>
        {readout && <ChartReadout readout={readout} />}
      </div>
    </figure>
  );
}
