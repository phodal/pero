/*
 * App-panel delivery of the declarative chart document (@pero/data-chart).
 *
 * Canvas / inline answers keep the Recharts `Chart` component. App panels need
 * the same document contract without pulling that runtime into the Workbench
 * host, so this module projects with `projectChartDocument` and draws a bounded
 * SVG subset (bar, horizontalBar, line, area, histogram). Unsupported families
 * are refused — never silently substituted.
 */
import { DOCUMENT_CSS } from "./styles/embedded.generated.ts";
import {
  ChartDocumentError,
  projectChartDocument,
} from "./chart-document.ts";

export type ChartRow = Readonly<{ x: string; y: number | null; series: string }>;

export type ProjectedChart = Readonly<{ type: string; title: string; ariaLabel: string; summary: string; xLabel: string; yLabel: string; y: string; bins?: number; seriesNames: readonly string[]; rows: readonly ChartRow[] }>;

export type DocumentPlot = { type: string; title: string; ariaLabel: string; summary: string; xLabel: string; yLabel: string; categories: string[]; series: { name: string; index: number; points: { x: string; y: number | null }[] }[]; lo: number; hi: number; span: number; empty: boolean };

/** Families this App renderer draws today. The document schema still accepts all CHART_TYPES. */
export const APP_DOCUMENT_CHART_TYPES: readonly string[] = Object.freeze([
  "bar",
  "horizontalBar",
  "line",
  "area",
  "histogram",
]);

const DOCUMENT_STYLE_ID = "pero-app-document-chart-styles";

export function ensureDocumentChartStyles(doc: Document = globalThis.document): void {
  if (!doc || doc.getElementById(DOCUMENT_STYLE_ID)) return;
  const element = doc.createElement("style");
  element.id = DOCUMENT_STYLE_ID;
  element.textContent = DOCUMENT_CSS;
  (doc.head ?? doc.documentElement).appendChild(element);
}

/**
 * Project a chart document for an App panel. Refuses families this renderer
 * does not draw; the message never echoes raw input.
 * @returns {{ ok: true, data: object } | { ok: false, error: string }}
 */
export function projectAppChartDocument(document: unknown): { ok: true; data: ProjectedChart } | { ok: false; error: string } {
  try {
    const data = projectChartDocument(document);
    if (!APP_DOCUMENT_CHART_TYPES.includes(data.type)) {
      return { ok: false, error: `App panels do not render chart type "${data.type}" yet; use Canvas or a supported type (${APP_DOCUMENT_CHART_TYPES.join(", ")})` };
    }
    return { ok: true, data };
  } catch (error) {
    const message = error instanceof ChartDocumentError
      ? error.message
      : "This chart document could not be shown";
    return { ok: false, error: message };
  }
}

function compact(value: number) {
  if (!Number.isFinite(value)) return "—";
  const abs = Math.abs(value);
  if (abs >= 1e6) return `${(value / 1e6).toFixed(1)}M`;
  if (abs >= 1e3) return `${(value / 1e3).toFixed(1)}k`;
  if (Number.isInteger(value)) return String(value);
  return String(Math.round(value * 100) / 100);
}

/** Bin raw histogram observations the same way Canvas derives them. */
export function appHistogramBins(rows: readonly ChartRow[], bins?: number): ChartRow[] {
  const values = rows.map(row => row.y).filter(y => y !== null);
  if (!values.length) return [];
  let min = Infinity;
  let max = -Infinity;
  for (const value of values) {
    if (value < min) min = value;
    if (value > max) max = value;
  }
  const count = bins !== undefined && bins > 0 ? bins : Math.min(30, Math.max(5, Math.ceil(Math.log2(values.length)) + 1));
  const width = max === min ? 1 : (max - min) / count;
  const out = Array.from({ length: max === min ? 1 : count }, (_, index) => {
    const start = min + index * width;
    const end = index === (max === min ? 1 : count) - 1 ? max : start + width;
    return { x: `${compact(start)}–${compact(max === min ? start + width : end)}`, y: 0, series: "" };
  });
  for (const row of rows) {
    if (row.y === null) continue;
    const index = max === min ? 0 : Math.min(out.length - 1, Math.floor((row.y - min) / width));
    out[index].y += 1;
  }
  return out;
}

/**
 * Build a draw model from a projected App chart. Categories stay in row order;
 * null measures stay missing (bars omitted, lines broken).
 */
export function buildDocumentPlot(data: ProjectedChart): DocumentPlot {
  const seriesNames = data.seriesNames.length ? [...data.seriesNames] : [""];
  let rows = data.rows;
  let type = data.type;
  if (type === "histogram") {
    rows = appHistogramBins(data.rows, data.bins ?? 0);
    type = "bar";
  }
  const categories: string[] = [];
  const seen = new Set();
  for (const row of rows) {
    const key = row.x;
    if (seen.has(key)) continue;
    seen.add(key);
    categories.push(key);
  }
  const series = seriesNames.map((name, index) => ({
    name: name || data.yLabel || data.y || "value",
    index,
    points: categories.map((x) => {
      const row = rows.find((r) => r.x === x && (r.series || "") === name);
      return { x, y: row ? row.y : null };
    }),
  }));
  const values = series.flatMap((s) => s.points.map((p) => p.y).filter((v) => v != null));
  const lo = values.length ? Math.min(0, ...values) : 0;
  const hi = values.length ? Math.max(0, ...values) : 1;
  return {
    type,
    title: data.title,
    ariaLabel: data.ariaLabel,
    summary: data.summary,
    xLabel: data.xLabel,
    yLabel: data.yLabel,
    categories,
    series,
    lo,
    hi,
    span: hi - lo || 1,
    empty: !categories.length || !values.length,
  };
}

export { ChartDocumentError, projectChartDocument, compact as formatChartTick };
