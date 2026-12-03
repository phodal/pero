import { categoryColor, type Color } from "./colors.js";

export type ChartTone = "success" | "danger" | "warning" | "info" | "neutral";
export type ChartDataPoint = { label: string; value: number };
export type ChartSeries = { name: string; data: number[]; tone?: ChartTone };
export type ChartReferenceLine = { value: number; label?: string; tone?: ChartTone };

export type ValueAxisProps = {
  beginAtZero?: boolean;
  yMin?: number;
  yMax?: number;
  referenceLines?: ChartReferenceLine[];
};

export const chartTones: Record<ChartTone, string> = {
  success: "var(--canvas-chart-success, var(--canvas-success, #228453))",
  danger: "var(--canvas-chart-danger, var(--canvas-danger, #b8425c))",
  warning: "var(--canvas-chart-warning, var(--canvas-warning, #9d610e))",
  info: "var(--canvas-chart-info, var(--canvas-info, #397caf))",
  neutral: "var(--canvas-chart-neutral, var(--canvas-neutral, #65707c))",
};
export const chartSeriesColors: readonly Color[] = ["blue", "purple", "green", "orange", "pink", "cyan", "yellow", "red", "gray"];

export function chartColor(tone: ChartTone | undefined, index: number) {
  return tone ? chartTones[tone] : categoryColor(chartSeriesColors[index % chartSeriesColors.length]);
}

const formatter = new Intl.NumberFormat(undefined, { maximumFractionDigits: 3 });

export function formatValue(value: number, prefix = "", suffix = "") {
  return prefix + formatter.format(value) + suffix;
}

function tickStep(span: number) {
  const recommended = span / 3;
  const magnitude = 10 ** Math.floor(Math.log10(recommended));
  if (!magnitude || !Number.isFinite(magnitude)) return 0;
  const fraction = recommended / magnitude;
  return ([1, 2, 5, 10].find(multiplier => multiplier >= fraction - 1e-9) ?? 10) * magnitude;
}

export function axisBounds(values: readonly number[], { beginAtZero = true, yMin, yMax, referenceLines = [] }: ValueAxisProps) {
  let low = beginAtZero ? 0 : Infinity;
  let high = beginAtZero ? 0 : -Infinity;
  for (const value of values) {
    if (!Number.isFinite(value)) continue;
    low = Math.min(low, value);
    high = Math.max(high, value);
  }
  for (const { value } of referenceLines) {
    if (!Number.isFinite(value)) continue;
    low = Math.min(low, value);
    high = Math.max(high, value);
  }

  const explicitMin = yMin !== undefined && Number.isFinite(yMin);
  const explicitMax = yMax !== undefined && Number.isFinite(yMax);
  const min = explicitMin ? yMin : Number.isFinite(low) ? low : 0;
  const max = explicitMax ? yMax : Number.isFinite(high) ? high : 0;
  const span = max - min;
  if (span > 0 && Number.isFinite(span)) {
    const step = tickStep(span);
    const from = step && !explicitMin ? Math.floor(min / step) * step : min;
    const to = step && !explicitMax ? Math.max(max, from + Math.ceil((max - from) / step - 1e-9) * step) : max;
    if (to > from && Number.isFinite(to - from)) return { min: from, max: to, span: to - from, step };
    return { min, max, span, step };
  }
  if (min === max && !(explicitMin && explicitMax)) {
    const from = explicitMax ? max - 1 : min;
    const to = explicitMax ? max : min + 1;
    if (to > from) return { min: from, max: to, span: to - from, step: .5 };
  }
  return { min: 0, max: 1, span: 1, step: .5 };
}

export function valuesToTicks({ min, max, span, step }: ReturnType<typeof axisBounds>) {
  if (!step || !Number.isFinite(step)) return [min, max];
  const count = Math.ceil(span / step);
  const interior = Array.from({ length: count - 1 }, (_, index) => min + (index + 1) * step)
    .filter(value => value > min && max - value > step * 1e-6);
  return [min, ...interior, max];
}

export function categoriesFor(categories: string[], series: ChartSeries[]) {
  if (categories.length) return categories;
  const size = series.reduce((max, item) => Math.max(max, item.data.length), 0);
  return Array.from({ length: size }, (_, index) => String(index + 1));
}

export type CategoryPlacement = "points" | "columns" | "rows";

function fitCategoryLabel(label: string, limit: number) {
  const characters = Array.from(label, character => ({
    character,
    width: character === " " ? 4 : /^[\x00-\x7F]$/.test(character) ? 10 : 14,
  }));
  const fullWidth = characters.reduce((width, item) => width + item.width, 0);
  if (fullWidth <= limit) return { caption: label, width: fullWidth };

  let caption = "";
  let width = 12;
  for (const item of characters) {
    if (width + item.width > limit) break;
    caption += item.character;
    width += item.width;
  }
  return { caption: caption + "…", width };
}

export function categoryTicks(labels: string[], length: number, placement: CategoryPlacement, sideLabelWidth = 64) {
  const vertical = placement === "rows";
  const limit = vertical ? sideLabelWidth : Math.min(132, (length - 12) / 2);
  const ticks = labels.map((label, index) => {
    const { caption, width } = fitCategoryLabel(label, limit);
    const fraction = placement === "points" && labels.length > 1 ? index / (labels.length - 1) : (index + .5) / labels.length;
    const center = fraction * length;
    const offset = vertical ? center : Math.max(width / 2, Math.min(center, length - width / 2));
    const radius = vertical ? 7 : width / 2;
    return { caption, offset, start: offset - radius, end: offset + radius };
  });
  const last = ticks.at(-1);
  if (!last) return ticks;

  const visible: typeof ticks = [];
  const gap = vertical ? 5 : 8;
  let previousEnd = -Infinity;
  for (const tick of ticks.slice(0, -1)) {
    if (tick.start < previousEnd + gap || tick.end > last.start - gap) continue;
    visible.push(tick);
    previousEnd = tick.end;
  }
  return [...visible, last];
}

export function nextChartPoint(key: string, current: number, count: number): number | undefined {
  if (count < 1) return undefined;
  const clamp = (index: number) => Math.max(0, Math.min(count - 1, index));
  switch (key) {
    case "ArrowLeft":
    case "ArrowUp": return clamp(current - 1);
    case "ArrowRight":
    case "ArrowDown": return clamp(current + 1);
    case "Home": return 0;
    case "End": return count - 1;
    default: return undefined;
  }
}
