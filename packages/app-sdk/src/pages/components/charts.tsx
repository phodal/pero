import type { JSX } from "react";
import { LineChart as CanvasLineChart, PagesColumnChart, PagesPieChart } from "../charts.js";
import { useChartColor } from "../chart-colors.js";

export interface Bar { label: string; value: number; display: string; meta?: string }
export interface BarsProps { bars: readonly Bar[]; emphasis?: number | "none" }
export interface ColumnPoint { label: string; value: number; display?: string }
export interface ColumnsProps { points: readonly ColumnPoint[]; emphasis?: number | "none" }
export interface StackedBar { label: string; values: readonly number[]; display?: string }
export interface StackedBarsProps { series: readonly string[]; bars: readonly StackedBar[] }

function BarsOrColumns({ data, emphasis, vertical }: { data: readonly (ColumnPoint & { meta?: string })[];
  emphasis: number | "none" | undefined; vertical?: boolean }) {
  const chartColor = useChartColor();
  const points = data.filter(({ value }) => Number.isFinite(value));
  const minimum = points.reduce((bound, { value }) => Math.min(bound, value), 0);
  const maximum = points.reduce((bound, { value }) => Math.max(bound, value), 0);
  const span = maximum - minimum || 1;
  const highlighted = emphasis ?? data.findIndex(({ value }) => value === maximum);
  return <ul className="pero-page-bars" data-vertical={vertical || undefined}>
    {data.map(({ label, value, display, meta }, index) => (
      <li key={index}>
        <span>{label}</span>
        <span className="pero-page-bar-track" aria-hidden="true">
          {Number.isFinite(value) && <span className="pero-page-bar" data-emphasis={highlighted === "none" || highlighted === index || undefined}
            style={{
              background: chartColor(value < 0 ? "danger" : undefined, 0),
              insetInlineStart: vertical ? undefined : `${100 * (Math.min(0, value) - minimum) / span}%`,
              insetBlockEnd: vertical ? `${100 * (Math.min(0, value) - minimum) / span}%` : undefined,
              [vertical ? "height" : "width"]: `${100 * Math.abs(value) / span}%`,
            }} />}
        </span>
        <span>{Number.isFinite(value) ? display ?? value : "—"}{meta && <small> · {meta}</small>}</span>
      </li>
    ))}
  </ul>;
}

export function Bars({ bars, emphasis }: BarsProps): JSX.Element | null {
  return bars.length ? <BarsOrColumns data={bars} emphasis={emphasis} /> : null;
}
export function Columns({ points, emphasis }: ColumnsProps): JSX.Element | null {
  return points.length ? <BarsOrColumns data={points} emphasis={emphasis} vertical /> : null;
}

export interface LegendProps { names: readonly string[]; comparison?: readonly number[]; dots?: boolean }
export function Legend({ names, comparison, dots }: LegendProps): JSX.Element {
  const chartColor = useChartColor();
  const comparisonIndexes = new Set(comparison);
  return <ul className="pero-canvas-chart-legend pero-page-chart-key" data-dots={dots || undefined}>
    {names.map((name, index) => {
      const baseline = comparisonIndexes.has(index);
      return <li key={index}><span className="pero-canvas-legend-key" data-comparison={baseline || undefined}
        style={baseline ? undefined : { background: chartColor(undefined, index) }} aria-hidden="true" />{name}</li>;
    })}
  </ul>;
}

export function StackedBars({ series, bars }: StackedBarsProps): JSX.Element | null {
  const chartColor = useChartColor();
  if (!bars.length || !series.length) return null;
  const finite = (value: number) => Number.isFinite(value) ? Math.max(0, value) : 0;
  const total = (values: readonly number[]) => values.slice(0, series.length).reduce((sum, value) => sum + finite(value), 0);
  const max = bars.reduce((bound, item) => Math.max(bound, total(item.values)), 1);
  return <div className="pero-page-flow"><Legend names={series} />
    <ul className="pero-page-bars">{bars.map(({ label, values, display }, index) => (
      <li key={index}><span>{label}</span>
        <span className="pero-page-stacked-track">
          {series.map((name, position) => <span key={position} role="img" aria-label={`${name}: ${values[position] ?? 0}`}
            title={`${name}: ${values[position] ?? 0}`} style={{ background: chartColor(undefined, position),
              width: `${100 * finite(values[position]) / max}%` }} />)}
        </span>
        <span>{display ?? total(values)}</span>
      </li>
    ))}</ul>
  </div>;
}

export interface ReferenceLine { value: number; label: string }
export interface ColumnSeriesEntry { name: string; values: readonly number[] }
export interface ColumnSeriesProps {
  labels: readonly string[];
  series: readonly ColumnSeriesEntry[];
  stacked?: boolean;
  ceiling?: number;
  unit?: string;
  format?: (value: number) => string;
  reference?: ReferenceLine;
  legend?: boolean;
}
export function ColumnSeries({ labels, series, stacked, ceiling, unit, format, reference, legend = true }: ColumnSeriesProps): JSX.Element | null {
  if (!labels.length || !series.length) return null;
  return <PagesColumnChart categories={[...labels]} series={series.map(({ name, values }) => ({ name, data: [...values] }))}
    stacked={stacked} yMax={ceiling} valueSuffix={unit} formatter={format}
    showLegend={legend} referenceLines={reference ? [reference] : undefined} />;
}

export interface LinePoint { label: string; value: number }
export interface LineSeries { label: string; values: readonly number[] }
export interface LineAnnotation { at: number | "zero"; label: string; line?: number; value?: number }
export interface LineChartProps {
  points: readonly LinePoint[];
  ceiling: number;
  floor?: number;
  unit?: string;
  format?: (value: number) => string;
  lines?: readonly LineSeries[];
  secondary?: { label: string; values: readonly number[] };
  labels?: readonly [string, string?];
  annotations?: readonly LineAnnotation[];
  legend?: boolean;
}

function zeroCrossing(values: readonly number[]) {
  const end = values.findIndex((value, index) => value === 0 ||
    (index > 0 && Number.isFinite(value) && Number.isFinite(values[index - 1]) && values[index - 1] * value < 0));
  if (end < 0) return NaN;
  if (values[end] === 0) return end;
  const before = values[end - 1];
  return end - 1 + before / (before - values[end]);
}

export function LineChart({ points, ceiling, floor, unit, format, lines = [], secondary, labels, annotations = [], legend = true }: LineChartProps): JSX.Element | null {
  if (!points.length) return null;
  const series = [{ name: labels?.[0] ?? "Values", data: points.map(point => point.value) },
    ...[...lines, ...(secondary ? [secondary] : [])].map(({ label, values }, index) => ({
      name: index === 0 ? labels?.[1] ?? label : label, data: [...values],
    }))];
  const markers = annotations.flatMap(({ at, label, line = 0, value }) => {
    const data = series[line]?.data;
    if (!data) return [];
    const index = at === "zero" ? zeroCrossing(data) : at;
    if (!Number.isFinite(index) || index < 0 || index > data.length - 1) return [];
    const first = data[Math.floor(index)];
    const last = data[Math.ceil(index)];
    const measured = value ?? (first + (last - first) * (index % 1));
    return Number.isFinite(measured) ? [{ label, index, value: measured }] : [];
  });
  return <CanvasLineChart categories={points.map(point => point.label)} series={series} yMin={floor} yMax={ceiling}
    valueSuffix={unit} formatter={format} showLegend={legend} annotations={markers} />;
}

export interface PiePart { label: string; value: number; display?: string }
export interface PieProps { parts: readonly PiePart[]; total?: boolean | number | string; label?: string }

const pieFoldThreshold = 8;
const minimumPieShare = .02;

export function Pie({ parts, total, label }: PieProps): JSX.Element | null {
  const visible = parts.filter(({ value }) => Number.isFinite(value)).map(part => ({ ...part, value: Math.max(0, part.value) }));
  if (!visible.length) return null;

  const sum = visible.reduce((amount, part) => amount + part.value, 0);
  const threshold = visible.length > pieFoldThreshold && Number.isFinite(sum) ? sum * minimumPieShare : 0;
  const small = visible.filter(part => part.value < threshold);
  const data = small.length ? [
    ...visible.filter(part => part.value >= threshold),
    { label: `Other (${small.length})`, value: small.reduce((amount, part) => amount + part.value, 0), tone: "neutral" as const },
  ] : visible;
  return <PagesPieChart data={data} total={total} label={label} />;
}
