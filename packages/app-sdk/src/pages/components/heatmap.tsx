import { useLayoutEffect, useMemo, useRef, useState, type JSX } from "react";
import { formatValue } from "../chart-model.js";
import { dayTimestamp, isoDay } from "./calendar.js";
import { OverflowX } from "./overflow-x.js";

export interface HeatmapProps { rows: readonly string[]; columns: readonly string[]; values: readonly number[][]; max?: number }
export interface CalendarDay { date: string; value: number }
export interface CalendarHeatmapProps { days: readonly CalendarDay[]; from?: string; to?: string; max?: number; note?: string }

const levels = [1, 2, 3, 4, 5] as const;

function positive(value: number | undefined): number {
  return typeof value === "number" && Number.isFinite(value) && value > 0 ? value : 0;
}

function level(value: number, maximum: number) {
  return Math.min(levels.length, Math.ceil(levels.length * (value / maximum)));
}

function HeatScale({ lower }: { lower: string }) {
  return <div className="pero-page-heatmap-scale" role="img" aria-label={`Scale from ${lower.toLowerCase()} to more`}>
    <span>{lower}</span>
    {levels.map(step => <span data-level={step} key={step} aria-hidden="true" />)}
    <span>More</span>
  </div>;
}

export function Heatmap({ rows, columns, values, max }: HeatmapProps): JSX.Element | null {
  if (!rows.length || !columns.length) return null;
  const body = rows.map((_, index) => columns.map((_, column) => positive(values[index]?.[column])));
  let ceiling = positive(max);
  if (!ceiling) {
    for (const row of body) for (const value of row) ceiling = Math.max(ceiling, value);
  }
  const longestRow = rows.reduce((size, row) => Math.max(size, row.length), 0);
  const rowHeadSize = Math.max(80, Math.min(152, longestRow * 7 + 14));
  const maximumWidth = rowHeadSize + (54 + 2) * columns.length + 4;
  const minimumWidth = rowHeadSize + (12 + 2) * columns.length + 4;

  return <figure className="pero-page-heatmap-card" aria-label="Matrix heatmap">
    <HeatScale lower="Fewer" />
    <OverflowX label="Scrollable heatmap">
      <table className="pero-page-heatmap-table" aria-label="Heatmap"
        style={{ inlineSize: `min(100%, ${maximumWidth}px)`, minInlineSize: minimumWidth }}>
        <colgroup><col style={{ width: rowHeadSize }} /><col span={columns.length} /></colgroup>
        <thead><tr><th aria-hidden="true" />{columns.map((column, index) => <th key={index} scope="col"
          data-short={column.length <= 2 || undefined} title={column}>{column}</th>)}</tr></thead>
        <tbody>{rows.map((row, index) => <tr key={index}>
          <th scope="row" title={row}>{row}</th>
          {body[index].map((value, column) => <td key={column} data-level={level(value, ceiling || 1)}
            aria-label={formatValue(value)} title={`${row} · ${columns[column]}: ${formatValue(value)}`} />)}
        </tr>)}</tbody>
      </table>
    </OverflowX>
  </figure>;
}

const dayMs = 86_400_000;
const weekDays = 7;
const firstColumnWidth = 31;
const weekPitch = 15;
const weekdayNames = [[0, "Mon"], [2, "Wed"], [4, "Fri"]] as const;
const monthFormat = new Intl.DateTimeFormat(undefined, { month: "short", timeZone: "UTC" });

function calendarValues(days: readonly CalendarDay[]) {
  const values = new Map<number, number>();
  for (const { date, value } of days) {
    const timestamp = dayTimestamp(date);
    if (!Number.isFinite(timestamp)) continue;
    values.set(timestamp, (values.get(timestamp) ?? 0) + (Number.isFinite(value) ? value : 0));
  }
  return values;
}

function CalendarStrip({ firstWeek, columns, firstMonth, start, end, values, ceiling }: {
  firstWeek: number; columns: number; firstMonth: boolean; start: number; end: number;
  values: ReadonlyMap<number, number>; ceiling: number;
}) {
  return <div className="pero-page-heatmap-strip" data-calendar-strip=""
    style={{ gridTemplateColumns: `28px repeat(${columns}, 12px)` }}>
    <div className="pero-page-heatmap-weekdays" aria-hidden="true">
      {weekdayNames.map(([day, label]) => <span key={day} style={{ gridRow: day + 2 }}>{label}</span>)}
    </div>
    {Array.from({ length: columns }, (_, week) => {
      const monday = firstWeek + week * weekDays * dayMs;
      const dates = Array.from({ length: weekDays }, (_, index) => monday + index * dayMs);
      const monthStart = dates.find(date => date >= start && date <= end && new Date(date).getUTCDate() === 1);
      const month = monthStart ?? (firstMonth && week === 0 ? start : undefined);
      return <div className="pero-page-heatmap-week" key={monday}>
        {month !== undefined && <span className="pero-page-heatmap-month" aria-hidden="true">{monthFormat.format(month)}</span>}
        {dates.map((timestamp, index) => {
          if (timestamp < start || timestamp > end) return null;
          const date = isoDay(timestamp);
          const value = positive(values.get(timestamp));
          const label = `${date}: ${formatValue(value)}`;
          return <time key={timestamp} dateTime={date} style={{ gridRow: index + 2 }}
            data-level={level(value, ceiling)} aria-label={label} title={label} />;
        })}
      </div>;
    })}
  </div>;
}

export function CalendarHeatmap({ days, from, to, max, note }: CalendarHeatmapProps): JSX.Element | null {
  const card = useRef<HTMLElement>(null);
  const [weeksPerStrip, setWeeksPerStrip] = useState(Number.POSITIVE_INFINITY);
  const values = useMemo(() => calendarValues(days), [days]);
  let start = from === undefined ? Infinity : dayTimestamp(from);
  let end = to === undefined ? -Infinity : dayTimestamp(to);
  if (from === undefined || to === undefined) {
    for (const date of values.keys()) {
      if (from === undefined) start = Math.min(start, date);
      if (to === undefined) end = Math.max(end, date);
    }
  }
  const valid = Number.isFinite(start) && Number.isFinite(end) && end >= start;

  useLayoutEffect(() => {
    const element = card.current;
    if (!element) return;
    const measure = (width: number) => setWeeksPerStrip(Math.max(1, Math.floor((width - firstColumnWidth + 3) / weekPitch)));
    const style = element.ownerDocument.defaultView?.getComputedStyle(element);
    const padding = style ? Number.parseFloat(style.paddingLeft) + Number.parseFloat(style.paddingRight) : 0;
    measure(element.clientWidth - padding);
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(([entry]) => measure(entry.contentRect.width));
    observer.observe(element);
    return () => observer.disconnect();
  }, [valid]);
  if (!valid) return null;

  const leading = (new Date(start).getUTCDay() + 6) % weekDays;
  const firstMonday = start - leading * dayMs;
  const weekCount = Math.floor((end - firstMonday) / (weekDays * dayMs)) + 1;
  const stripWidth = Math.min(weeksPerStrip, weekCount);
  let ceiling = positive(max);
  if (!ceiling) {
    for (const [date, value] of values) {
      if (date >= start && date <= end) ceiling = Math.max(ceiling, positive(value));
    }
  }

  return <figure className="pero-page-heatmap-card pero-page-heatmap-calendar" ref={card} aria-label="Calendar heatmap">
    {Array.from({ length: Math.ceil(weekCount / stripWidth) }, (_, strip) =>
      <CalendarStrip key={strip} firstWeek={firstMonday + strip * stripWidth * weekDays * dayMs}
        columns={Math.min(stripWidth, weekCount - strip * stripWidth)} firstMonth={strip === 0}
        start={start} end={end} values={values} ceiling={ceiling || 1} />)}
    <figcaption className="pero-page-heatmap-footer">
      {note && <span>{note}</span>}<HeatScale lower="Less" />
    </figcaption>
  </figure>;
}
