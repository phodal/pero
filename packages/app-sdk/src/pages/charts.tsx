import { useContext, useEffect, useId, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { PageChartPaletteContext, useChartColor } from "./chart-colors.js";
import {
  axisBounds, categoriesFor, categoryTicks, chartTones, formatValue, nextChartPoint, valuesToTicks,
  type CategoryPlacement, type ChartDataPoint, type ChartSeries, type ChartTone, type ValueAxisProps,
} from "./chart-model.js";

export type { ChartDataPoint, ChartReferenceLine, ChartSeries, ChartTone } from "./chart-model.js";

type CategoryChartProps = ValueAxisProps & {
  categories?: string[];
  series?: ChartSeries[];
  height?: number;
  valueSuffix?: string;
  valuePrefix?: string;
  formatter?: (value: number) => string;
  showLegend?: boolean;
  showValues?: boolean;
  style?: CSSProperties;
};

export type BarChartProps = CategoryChartProps & { stacked?: boolean; horizontal?: boolean; normalized?: boolean };
export type LineChartProps = CategoryChartProps & {
  fill?: boolean;
  showHoverGuide?: boolean;
  annotations?: { index: number; value: number; label: string }[];
};

function Legend({ entries, atStart }: { entries: { label: string; color: string }[]; atStart?: boolean }) {
  return (
    <ul className={atStart ? "pero-canvas-chart-legend pero-page-chart-key" : "pero-canvas-chart-legend"}>
      {entries.map(({ label, color }, index) => <li key={index}>
        <span className="pero-canvas-legend-key" style={{ background: color }} aria-hidden="true" />{label}
      </li>)}
    </ul>
  );
}

type Plot = {
  width: number;
  height: number;
  x: number;
  y: number;
  right: number;
  bottom: number;
};

type Readout = { label: string; values: { name: string; value: string; color?: string }[]; total?: string };

export function ChartReadout({ readout }: { readout: Readout }) {
  return <div className="pero-canvas-chart-readout" role="status">
    <strong>{readout.label}</strong>
    {readout.values.map(({ name, value, color }, index) =>
      <span key={index}><i style={{ background: color }} aria-hidden="true" /><span>{name}</span><b>{value}</b></span>)}
    {readout.values.length === 0 && <span>暂无数据</span>}
    {readout.total !== undefined && <span><i aria-hidden="true" /><span>Total</span><b>{readout.total}</b></span>}
  </div>;
}

function ChartFrame({ kind, height, style, horizontal, entries, readouts, coordinates = "bands", guide, legendAbove, children }: {
  kind: string; height: number; style?: CSSProperties; horizontal?: boolean;
  entries: { label: string; color: string }[]; readouts: Readout[];
  coordinates?: "bands" | "points"; guide?: boolean; legendAbove?: boolean;
  children: (plot: Plot, clip: string) => ReactNode;
}) {
  const root = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(460);
  const [pointerIndex, setPointerIndex] = useState<number | null>(null);
  const [keyboardIndex, setKeyboardIndex] = useState<number | null>(null);
  const id = useId();

  useEffect(() => {
    if (!root.current || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(([entry]) => {
      setWidth(Math.max(160, Math.round(entry.contentRect.width)));
    });
    observer.observe(root.current);
    return () => observer.disconnect();
  }, []);

  const x = horizontal ? 76 : 52;
  const y = 20;
  const right = width - 16;
  const bottom = height - 28;
  const count = readouts.length;
  const hovered = pointerIndex ?? keyboardIndex;
  const index = hovered !== null && hovered < count ? hovered : null;
  const readout = index === null ? undefined : readouts[index];
  const start = horizontal ? y : x;
  const end = horizontal ? bottom : right;
  const anchors = readouts.map((_, i) => {
    const fraction = coordinates === "points" && count > 1 ? i / (count - 1) : (i + .5) / count;
    return start + fraction * (end - start);
  });

  return (
    <div ref={root} className="pero-canvas-chart" style={style}>
      {legendAbove && entries.length > 0 && <Legend entries={entries} atStart />}
      <svg viewBox={`0 0 ${width} ${height}`} role="img" aria-label={kind} aria-describedby={id + "-keyboard"} tabIndex={0}
        onFocus={() => setKeyboardIndex(0)} onBlur={() => setKeyboardIndex(null)} onPointerLeave={() => setPointerIndex(null)}
        onKeyDown={event => {
          if (event.key === "Escape") {
            setKeyboardIndex(null);
            setPointerIndex(null);
            return;
          }
          const next = nextChartPoint(event.key, keyboardIndex ?? 0, count);
          if (next === undefined) return;
          event.preventDefault();
          setPointerIndex(null);
          setKeyboardIndex(next);
        }}>
        <defs><clipPath id={id}><rect x={x} y={y - 1} width={right - x} height={bottom - y + 2} /></clipPath></defs>
        {children({ width, height, x, y, right, bottom }, id)}
        {guide && index !== null && <line className="pero-canvas-chart-guide" x1={anchors[index]} x2={anchors[index]} y1={y} y2={bottom} />}
        {anchors.map((anchor, i) => {
          const leading = i ? (anchors[i - 1] + anchor) / 2 : start;
          const trailing = i < count - 1 ? (anchor + anchors[i + 1]) / 2 : end;
          return <rect key={i} className="pero-canvas-chart-hit" fill="transparent"
            x={horizontal ? x : leading} y={horizontal ? leading : y}
            width={horizontal ? right - x : trailing - leading} height={horizontal ? trailing - leading : bottom - y}
            onPointerEnter={() => setPointerIndex(i)} onPointerDown={() => setPointerIndex(i)} />;
        })}
      </svg>
      <span id={id + "-keyboard"} hidden>用方向键查看数据，按 Escape 关闭详情。</span>
      {readout && <ChartReadout readout={readout} />}
      {!legendAbove && entries.length > 0 && <Legend entries={entries} />}
    </div>
  );
}

function ValueAxis({ plot, bounds, horizontal, format, references = [] }: {
  plot: Plot; bounds: ReturnType<typeof axisBounds>; horizontal?: boolean; format: (value: number) => string;
  references?: ValueAxisProps["referenceLines"];
}) {
  const position = (value: number) => (value - bounds.min) / bounds.span;
  const marks = [...valuesToTicks(bounds).map(value => ({ value, label: format(value), reference: false, color: undefined })),
    ...references.filter(line => line.value >= bounds.min && line.value <= bounds.max)
      .map(line => ({ value: line.value, label: line.label ?? "", reference: true, color: chartTones[line.tone ?? "neutral"] }))];

  return <g className="pero-canvas-chart-axis">
    {marks.map(({ value, label, reference, color }, index) => {
      const shift = position(value);
      const x = plot.x + shift * (plot.right - plot.x);
      const y = plot.bottom - shift * (plot.bottom - plot.y);
      const style = reference ? { stroke: color, strokeDasharray: "4 3" } : undefined;
      return horizontal
        ? <g key={index}><line x1={x} x2={x} y1={plot.y} y2={plot.bottom} style={style} />
          {label && <text x={x} y={reference ? plot.y - 5 : plot.bottom + 17} textAnchor="middle">{label}</text>}</g>
        : <g key={index}><line x1={plot.x} x2={plot.right} y1={y} y2={y} style={style} />
          {label && <text x={reference ? plot.right - 3 : plot.x - 6} y={reference ? y - 4 : y}
            textAnchor="end" dominantBaseline={reference ? "auto" : "middle"}>{label}</text>}</g>;
    })}
  </g>;
}

function CategoryAxis({ labels, plot, placement }: { labels: string[]; plot: Plot; placement: CategoryPlacement }) {
  const vertical = placement === "rows";
  const length = vertical ? plot.bottom - plot.y : plot.right - plot.x;
  return (
    <g className="pero-canvas-category-axis">
      {categoryTicks(labels, length, placement, plot.x - 12).map(({ caption, offset }, index) => (
        <text key={index} className="pero-canvas-chart-category" x={vertical ? plot.x - 6 : plot.x + offset}
          y={vertical ? plot.y + offset : plot.bottom + 17} dominantBaseline={vertical ? "middle" : "auto"}
          textAnchor={vertical ? "end" : "middle"}>{caption}</text>
      ))}
    </g>
  );
}

const finite = (value: number | undefined): number => value !== undefined && Number.isFinite(value) ? value : 0;
const limits = (height: number) => Number.isFinite(height) ? Math.max(100, height) : 190;
const legendFor = (series: ChartSeries[], color: ReturnType<typeof useChartColor>) =>
  series.map((item, index) => ({ label: item.name, color: color(item.tone, index) }));

function EmptyChart({ style }: { style?: CSSProperties }) {
  return <p className="pero-canvas-chart-empty" style={style}>暂无图表数据</p>;
}

export function BarChart(props: BarChartProps) {
  return <CategoryBarChart {...props} />;
}

export function PagesColumnChart(props: BarChartProps) {
  return <CategoryBarChart {...props} pages />;
}

function CategoryBarChart({ categories = [], series = [], height = 180, stacked, horizontal, normalized,
  valueSuffix, valuePrefix, formatter, showLegend = true, showValues, beginAtZero, yMin, yMax, referenceLines, style,
  pages }: BarChartProps & { pages?: boolean }) {
  const colorForSeries = useChartColor();
  const labels = categoriesFor(categories, series);
  const layered = stacked || normalized;
  const points = labels.map((label, index) => {
    const values = series.map((item, seriesIndex) => {
      const raw = item.data[index];
      return { raw: pages && !Number.isFinite(raw) ? null : finite(raw), seriesIndex };
    });
    const total = values.reduce((sum, value) => sum + Math.max(0, value.raw ?? 0), 0);
    if (layered && !pages) values.reverse();
    let positive = 0;
    let negative = 0;
    return { label, total, bars: values.map(({ raw, seriesIndex }) => {
      const measured = raw ?? 0;
      const value = normalized ? (total ? Math.max(0, measured) / total * 100 : 0)
        : pages && stacked ? Math.max(0, measured) : measured;
      const start = !layered ? 0 : value >= 0 ? positive : negative;
      if (value >= 0) positive += value;
      else negative += value;
      const seriesItem = series[seriesIndex];
      const color = pages && !stacked && measured < 0 ? chartTones.danger
        : colorForSeries(seriesItem.tone, series.length === 1 ? index : seriesIndex, seriesIndex);
      return { start, end: start + value, raw, value, series: seriesItem, index: seriesIndex, color };
    }) };
  });
  if (!labels.length || !series.length) return <EmptyChart style={style} />;
  const endpoints = points.flatMap(point => point.bars.map(bar => bar.end));
  const ceiling = pages && yMax !== undefined && endpoints.some(value => value > yMax) ? undefined : yMax;
  const axis: ValueAxisProps = normalized ? { yMin: 0, yMax: 100, referenceLines }
    : { beginAtZero, yMin, yMax: ceiling, referenceLines };
  const bounds = axisBounds(endpoints, axis);
  const format = normalized ? (value: number) => formatValue(value, "", "%")
    : formatter ?? ((value: number) => formatValue(value, valuePrefix, valueSuffix));
  const displayValues = !layered && (showValues ?? (series.length === 1 && labels.length <= 8));
  const readouts = points.map(({ label, bars, total }) => ({
    label,
    total: pages && stacked ? format(total) : undefined,
    values: [...bars].sort((a, b) => a.index - b.index).map(bar => ({
      name: bar.series.name, value: bar.raw === null ? "—" : format(normalized ? bar.value : bar.raw),
      color: bar.color,
    })),
  }));

  return (
    <ChartFrame kind={horizontal ? "条形图" : "柱状图"} height={limits(height)} style={style} horizontal={horizontal}
      entries={showLegend && (pages || series.length > 1) ? legendFor(series, colorForSeries) : []}
      legendAbove={pages} readouts={readouts}>
      {(plot, clip) => {
        const categoryLength = horizontal ? plot.bottom - plot.y : plot.right - plot.x;
        const cell = categoryLength / labels.length;
        const barsPerGroup = layered ? 1 : series.length;
        const availableWidth = cell * .65;
        const maximumPagesBarWidth = 36;
        const groupSize = pages ? Math.min(availableWidth, maximumPagesBarWidth * barsPerGroup) : availableWidth;
        const thickness = groupSize / barsPerGroup;
        const valueOffset = (value: number) => {
          const fraction = (value - bounds.min) / bounds.span;
          return horizontal ? plot.x + fraction * (plot.right - plot.x) : plot.bottom - fraction * (plot.bottom - plot.y);
        };
        const zero = Math.min(bounds.max, Math.max(bounds.min, 0));

        return <>
          <ValueAxis plot={plot} bounds={bounds} horizontal={horizontal} format={format} references={referenceLines} />
          <CategoryAxis labels={labels} plot={plot} placement={horizontal ? "rows" : "columns"} />
          {points.map(({ bars }, index) => {
            const anchor = (horizontal ? plot.y : plot.x) + cell * (index + .5);
            return <g key={index}>
              {bars.map(bar => {
                const start = valueOffset(layered ? bar.start : zero);
                const end = valueOffset(bar.end);
                const near = Math.min(start, end);
                const length = Math.abs(end - start);
                const across = anchor - groupSize / 2 + (layered ? 0 : bar.index * thickness);

                return <g key={bar.index}>
                  {bar.raw !== null && (!pages || !stacked || bar.value > 0) &&
                    <rect clipPath={`url(#${clip})`} x={horizontal ? near : across} y={horizontal ? across : near}
                      width={horizontal ? length : thickness} height={horizontal ? thickness : length} fill={bar.color} />}
                  {displayValues && <text className="pero-canvas-chart-category" x={horizontal ? end + 3 : across + thickness / 2}
                    y={horizontal ? across + thickness / 2 : near - 4} dominantBaseline={horizontal ? "middle" : "auto"}
                    textAnchor={horizontal ? "start" : "middle"}>{bar.raw === null ? "—" : format(bar.raw)}</text>}
                </g>;
              })}
            </g>;
          })}
        </>;
      }}
    </ChartFrame>
  );
}

export function LineChart({ categories = [], series = [], height = 175, fill, valueSuffix, valuePrefix,
  showValues, showHoverGuide = true, formatter, showLegend = true, beginAtZero, yMin, yMax, referenceLines,
  annotations = [], style }: LineChartProps) {
  const colorForSeries = useChartColor();
  const labels = categoriesFor(categories, series);
  const bounds = axisBounds(series.flatMap(item => item.data), { beginAtZero, yMin, yMax, referenceLines });
  const format = formatter ?? ((value: number) => formatValue(value, valuePrefix, valueSuffix));
  if (!labels.length || !series.length) return <EmptyChart style={style} />;
  const displayValues = showValues && labels.length <= 20;
  const readouts = labels.map((label, category) => ({
    label,
    values: series.flatMap((item, index) => Number.isFinite(item.data[category]) ? [{
      name: item.name, value: format(item.data[category]), color: colorForSeries(item.tone, index),
    }] : []),
  }));

  return (
    <ChartFrame kind="折线图" height={limits(height)} style={style} entries={showLegend && series.length > 1 ? legendFor(series, colorForSeries) : []}
      readouts={readouts} coordinates="points" guide={showHoverGuide}>
      {(plot, clip) => {
        const distance = (plot.right - plot.x) / Math.max(1, labels.length - 1);
        const x = (index: number) => labels.length === 1 ? (plot.right + plot.x) / 2 : plot.x + index * distance;
        const y = (value: number) => plot.bottom - (value - bounds.min) / bounds.span * (plot.bottom - plot.y);
        return <>
          <ValueAxis plot={plot} bounds={bounds} format={format} references={referenceLines} />
          <CategoryAxis labels={labels} plot={plot} placement="points" />
          {series.map((item, index) => {
            const runs: { x: number; y: number; value: number }[][] = [];
            let run: (typeof runs)[number] = [];
            labels.forEach((_, category) => {
              const value = item.data[category];
              if (Number.isFinite(value)) run.push({ x: x(category), y: y(value), value });
              else if (run.length) { runs.push(run); run = []; }
            });
            if (run.length) runs.push(run);
            const color = colorForSeries(item.tone, index);

            return <g key={index}>
              {runs.map((points, runIndex) => {
                const coordinates = points.map(point => `${point.x},${point.y}`).join(" ");
                return <g key={runIndex}>
                  <g clipPath={`url(#${clip})`}>
                    {fill && <polygon points={`${points[0].x},${plot.bottom} ${coordinates} ${points.at(-1)?.x},${plot.bottom}`}
                      fill={color} opacity={.1} />}
                    <polyline points={coordinates} fill="none" stroke={color} strokeWidth={2} />
                    {points.map((point, dot) => <circle key={dot} cx={point.x} cy={point.y} r={2.5} fill={color} />)}
                  </g>
                  {displayValues && points.map((point, dot) => <text className="pero-canvas-chart-category" key={dot}
                    x={point.x} y={point.y - 6} textAnchor="middle">{format(point.value)}</text>)}
                </g>;
              })}
            </g>;
          })}
          {annotations.filter(({ index, value }) => index >= 0 && index < labels.length &&
            value >= bounds.min && value <= bounds.max).map(({ index, value, label }, annotation) => (
            <g key={annotation}>
              <circle cx={x(index)} cy={y(value)} r={4} fill="var(--canvas-accent, #2167b8)" />
              <text className="pero-canvas-chart-category" x={x(index)} y={y(value) - 9} textAnchor="middle">{label}</text>
            </g>
          ))}
        </>;
      }}
    </ChartFrame>
  );
}

export type PieChartProps = {
  data?: Array<ChartDataPoint & { tone?: ChartTone }>;
  size?: number;
  donut?: boolean;
  style?: CSSProperties;
};

function point(center: number, angle: number, radius: number) {
  return [center + radius * Math.cos(angle), center + radius * Math.sin(angle)].join(",");
}

function wedge(center: number, start: number, angle: number, radius: number) {
  return `M${center},${center} L${point(center, start, radius)} A${radius},${radius} 0 ${angle > Math.PI ? 1 : 0} 1 ${point(center, start + angle, radius)} Z`;
}

type PieDatum = ChartDataPoint & { tone?: ChartTone; display?: string };
type PagesPieOptions = { total?: boolean | number | string; label?: string };

export function PieChart(props: PieChartProps) {
  return <PiePlot {...props} />;
}

export function PagesPieChart({ data, total, label }: PagesPieOptions & { data: PieDatum[] }) {
  return <div className="pero-page-pie-frame">
    <PiePlot data={data} donut size={144} pages={{ total, label }} />
  </div>;
}

function PiePlot({ data = [], size = 200, donut, style, pages }: Omit<PieChartProps, "data"> & {
  data?: PieDatum[]; pages?: PagesPieOptions;
}) {
  const colorForSeries = useChartColor();
  const palette = useContext(PageChartPaletteContext);
  const [hovered, setHovered] = useState<number | null>(null);
  const [focused, setFocused] = useState<number | null>(null);
  const values = data.map(item => ({ ...item, value: Math.max(0, finite(item.value)) }));
  const total = values.reduce((sum, item) => sum + item.value, 0);
  if (!Number.isFinite(total) || (!total && !pages)) return <EmptyChart style={style} />;
  const diameter = Number.isFinite(size) ? Math.max(32, size) : 200;
  const framePadding = 4;
  const sliceInset = 8;
  const frameSize = diameter + framePadding * 2;
  const center = frameSize / 2;
  const outerRadius = diameter / 2 - sliceInset;
  const innerRadius = outerRadius * .55;
  const ringRadius = (outerRadius + innerRadius) / 2;
  const showTotal = donut && (!pages || pages.total === true || typeof pages.total === "number" || typeof pages.total === "string");
  const totalText = typeof pages?.total === "string" ? pages.total : formatValue(typeof pages?.total === "number" ? pages.total : total);
  const totalLabel = pages ? pages.label : "合计";
  const labelScale = Math.min(1, innerRadius / 24, innerRadius * 2 / Math.max(8, 8 * totalText.length));
  const captionSize = pages && totalLabel
    ? Math.min(12 * labelScale, innerRadius * 2 / (totalLabel.length * .62)) : 12 * labelScale;
  let cumulative = 0;
  const parts = values.map((item, index) => {
    const ratio = total ? item.value / total : 0;
    const offset = cumulative;
    cumulative += ratio;
    const display = item.display ?? formatValue(item.value);
    const share = pages && /[%％]\s*$/.test(display) ? undefined
      : formatValue(pages ? Math.round(ratio * 100) : ratio * 100, "", "%");
    const color = pages && index >= 3 && palette?.[index] === undefined
      ? chartTones.neutral : colorForSeries(item.tone, index);
    return { ...item, ratio, offset, color, display, share };
  });
  const active = hovered ?? focused;
  const selected = active === null ? undefined : parts[active];
  const highlightSlice = (selected?.ratio ?? 0) > 0;
  const circumference = 2 * Math.PI * ringRadius;
  const plotStyle = {
    maxWidth: frameSize,
    "--canvas-pie-active-scale": 1 + Math.min(.06, sliceInset / outerRadius),
  } as CSSProperties;

  return (
    <div className={pages ? "pero-canvas-chart pero-canvas-pie pero-page-pie" : "pero-canvas-chart pero-canvas-pie"} style={style}>
      <svg viewBox={`0 0 ${frameSize} ${frameSize}`} style={plotStyle} role="img" aria-label={donut ? "环图" : "饼图"}>
        {pages && <circle className="pero-page-pie-track" cx={center} cy={center} r={ringRadius}
          strokeWidth={outerRadius - innerRadius} fill="none" aria-hidden="true" />}
        {parts.map((item, index) => {
          if (item.ratio === 0) return null;
          const end = item.ratio * 2 * Math.PI;
          const start = item.offset * 2 * Math.PI - Math.PI / 2;
          return (
            <g key={index} className="pero-canvas-pie-segment" data-active={index === active || undefined}
              data-dimmed={highlightSlice && index !== active || undefined}
              onPointerEnter={() => setHovered(index)} onPointerLeave={() => setHovered(null)}>
              <title>{[item.label, item.display, item.share].filter(value => value !== undefined).join(" · ")}</title>
              {donut
                ? <circle cx={center} cy={center} r={ringRadius} strokeWidth={outerRadius - innerRadius}
                    fill="none" stroke={item.color}
                    strokeDasharray={item.ratio < 1 ? `${item.ratio * circumference} ${circumference}` : undefined}
                    strokeDashoffset={-item.offset * circumference} transform={`rotate(-90 ${center} ${center})`} />
                : end >= 2 * Math.PI
                  ? <circle cx={center} cy={center} r={outerRadius} fill={item.color} />
                  : <path d={wedge(center, start, end, outerRadius)} fill={item.color} />}
            </g>
          );
        })}
        {showTotal && <g className="pero-canvas-pie-total" textAnchor="middle">
          <text x={center} y={center + (totalLabel ? -5 : 4) * labelScale} style={{ fontSize: 14 * labelScale }}>{totalText}</text>
          {totalLabel && <text x={center} y={center + 12 * labelScale}
            style={{ fontSize: captionSize }}>{totalLabel}</text>}
        </g>}
      </svg>
      <ul className="pero-canvas-chart-legend" onKeyDown={event => {
        if (event.key === "Escape") {
          setHovered(null);
          setFocused(null);
        }
      }}>
        {parts.map((item, index) => <li key={index} data-active={pages && active === index || undefined}
          data-dimmed={pages && highlightSlice && index !== active || undefined}>
          <button type="button" onPointerEnter={() => setHovered(index)} onPointerLeave={() => setHovered(null)}
            onFocus={() => setFocused(index)} onBlur={() => setFocused(null)} onClick={() => setFocused(index)}
            aria-label={[item.label, item.display, item.share].filter(value => value !== undefined).join("，")}>
            <span className="pero-canvas-legend-key" style={{ background: item.color }} aria-hidden="true" />
            <span className="pero-canvas-pie-label">{item.label}</span>
            {pages && <span className="pero-page-pie-value">{item.display}</span>}
            {item.share && <span className="pero-canvas-pie-percent">{item.share}</span>}
          </button>
        </li>)}
      </ul>
      {!pages && selected && <div className="pero-canvas-chart-readout pero-canvas-pie-readout" role="status">
        <strong>{selected.label}</strong>
        <span>
          <i style={{ background: selected.color }} aria-hidden="true" /><span>{formatValue(selected.value)}</span>
          <b>{formatValue(selected.ratio * 100, "", "%")}</b>
        </span>
      </div>}
    </div>
  );
}
