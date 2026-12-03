import type { JSX } from "react";

export interface DayEvent { start: number; end: number; title: string; flag?: boolean; free?: boolean; selected?: boolean }
export interface DayViewProps { start: number; end: number; events: readonly DayEvent[]; mark?: { at: number; label: string } }

const dayMs = 86_400_000;
const weekdaysPerWeek = 7;
const hourHeight = 48;
const dayFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "full", timeZone: "UTC" });
const weekdayFormat = new Intl.DateTimeFormat(undefined, { weekday: "short", timeZone: "UTC" });
const hourFormat = new Intl.DateTimeFormat(undefined, { hour: "numeric", timeZone: "UTC" });
const timeFormat = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit", timeZone: "UTC" });

export function isoDay(timestamp: number): string {
  return new Date(timestamp).toISOString().slice(0, 10);
}

export function dayTimestamp(date: string): number {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return NaN;
  const time = Date.parse(date + "T00:00:00.000Z");
  return Number.isFinite(time) && isoDay(time) === date ? time : NaN;
}

function timeLabel(hours: number, abbreviated = false) {
  return (abbreviated && Number.isInteger(hours) ? hourFormat : timeFormat).format(Math.round(hours * 60) * 60_000);
}

interface ScheduleWindow { start: number; end: number; ticks: number[] }
function scheduleWindow(startHour: number, endHour: number): ScheduleWindow | null {
  if (!Number.isFinite(startHour) || !Number.isFinite(endHour)) return null;
  const start = Math.max(0, startHour);
  const end = Math.min(24, endHour);
  if (end <= start) return null;
  const ticks = [start];
  for (let hour = Math.floor(start) + 1; hour < end; hour++) ticks.push(hour);
  ticks.push(end);
  return { start, end, ticks };
}

type VisibleEvent = { event: DayEvent; start: number; end: number; collisionEnd: number; lane: number };

type PositionedEvent = VisibleEvent & { lanes: number; displayStart: number; displayEnd: number; overflowTitles?: string[] };

function placeEvents(events: readonly DayEvent[], window: ScheduleWindow, stack: boolean): PositionedEvent[] {
  const minimumSpan = 4 / hourHeight;
  const visible = events.flatMap<VisibleEvent>(event => {
    if (!Number.isFinite(event.start) || !Number.isFinite(event.end)) return [];
    const ending = Math.max(event.start, event.end);
    const point = ending === event.start;
    if (event.start >= window.end || (point ? ending < window.start : ending <= window.start)) return [];
    const start = Math.max(window.start, event.start);
    const end = Math.min(window.end, ending);
    const labelSpan = point ? 22 / hourHeight : minimumSpan;
    return [{ event, start, end, collisionEnd: Math.max(end, start + labelSpan), lane: 0 }];
  }).sort((a, b) => a.start - b.start || b.end - a.end);

  const groups: { end: number; events: VisibleEvent[]; lanes: number[] }[] = [];
  for (const event of visible) {
    let group = groups.at(-1);
    if (!group || event.start >= group.end) {
      group = { end: event.collisionEnd, events: [], lanes: [] };
      groups.push(group);
    }
    const openLane = group.lanes.findIndex(end => end <= event.start);
    event.lane = openLane === -1 ? group.lanes.length : openLane;
    group.lanes[event.lane] = event.collisionEnd;
    group.end = Math.max(group.end, event.collisionEnd);
    group.events.push(event);
  }
  return groups.flatMap(group => {
    const { events, lanes } = group;
    if (!stack || events.length < 2) {
      return events.map(event => ({ ...event, lanes: lanes.length, displayStart: event.start, displayEnd: event.end }));
    }

    const start = events[0].start;
    const span = Math.min(group.end, window.end) - start;
    const rows = Math.min(events.length, Math.max(1, Math.floor(span * hourHeight / 18)));
    const height = span / rows;
    return events.slice(0, rows).map((event, row) => ({
      ...event, lane: 0, lanes: 1, displayStart: start + row * height, displayEnd: start + (row + 1) * height,
      overflowTitles: row === rows - 1 && rows < events.length ? events.slice(row).map(item => item.event.title) : undefined,
    }));
  });
}

function offset(hour: number, window: ScheduleWindow) {
  return 100 * (hour - window.start) / (window.end - window.start);
}

function ScheduleAxis({ window }: { window: ScheduleWindow }) {
  return <div className="pero-page-time-axis">
    {window.ticks.map(hour => <span key={hour} style={{ insetBlockStart: `${offset(hour, window)}%` }}>{timeLabel(hour, true)}</span>)}
  </div>;
}

function ScheduleTrack({ window, events, mark, label, stack = false }: {
  window: ScheduleWindow; events: readonly DayEvent[]; mark?: DayViewProps["mark"]; label: string; stack?: boolean;
}) {
  const scheduled = placeEvents(events, window, stack);
  return <div className="pero-page-time-track" style={{ height: Math.max(64, (window.end - window.start) * hourHeight) }}>
    {window.ticks.map(hour => <span key={hour} aria-hidden="true" className="pero-page-time-tick"
      style={{ insetBlockStart: `${offset(hour, window)}%` }} />)}
    {mark && mark.at >= window.start && mark.at <= window.end && (
      <span className="pero-page-time-marker" style={{ insetBlockStart: `${offset(mark.at, window)}%` }}>
        <span aria-label={`${timeLabel(mark.at)} · ${mark.label}`}>{mark.label}</span>
      </span>
    )}
    <ol aria-label={label}>
      {scheduled.map(({ event, start, end, lane, lanes, displayStart, displayEnd, overflowTitles }, index) => {
        const duration = offset(displayEnd, window) - offset(displayStart, window);
        const hours = start === end ? timeLabel(start) : `${timeLabel(start)}–${timeLabel(end)}`;
        const text = overflowTitles ? `+${overflowTitles.length} more` : event.title;
        const summary = overflowTitles ? overflowTitles.join(", ") : `${text} · ${hours}`;
        const point = !overflowTitles && displayStart === displayEnd;
        return <li key={index} className="pero-page-time-event" title={summary} aria-label={summary}
          data-point={point || undefined} data-free={!overflowTitles && event.free || undefined}
          data-selected={!overflowTitles && event.selected && !event.free || undefined} data-overflow={!!overflowTitles || undefined}
          style={{ insetBlockStart: `${offset(displayStart, window)}%`, blockSize: `max(4px, ${duration}%)`,
            insetInlineStart: `${100 * lane / lanes}%`, inlineSize: `calc(${100 / lanes}% - 3px)` }}>
          <span>{text}</span>
        </li>;
      })}
    </ol>
  </div>;
}

export function DayView({ start, end, events, mark }: DayViewProps): JSX.Element | null {
  const window = scheduleWindow(start, end);
  if (!window) return null;
  return <div className="pero-page-schedule">
    <ScheduleAxis window={window} />
    <ScheduleTrack window={window} events={events} mark={mark} label="Day events" />
  </div>;
}

export interface WeekEvent extends DayEvent { date: string }
export interface WeekViewProps {
  week: string;
  start: number;
  end: number;
  events: readonly WeekEvent[];
  today?: string;
  now?: number;
}

function groupByDate<Event extends { date: string }>(events: readonly Event[]) {
  const groups = new Map<string, Event[]>();
  for (const event of events) {
    const group = groups.get(event.date);
    if (group) group.push(event);
    else groups.set(event.date, [event]);
  }
  return groups;
}

export function WeekView({ week, start, end, events, today, now }: WeekViewProps): JSX.Element | null {
  const first = dayTimestamp(week);
  const window = scheduleWindow(start, end);
  if (!Number.isFinite(first) || !window) return null;
  const groups = groupByDate(events);
  const days = Array.from({ length: weekdaysPerWeek }, (_, index) => {
    const timestamp = first + index * dayMs;
    return { date: isoDay(timestamp), timestamp };
  });
  return <div className="pero-page-week-scroll" role="region" aria-label="Week calendar" tabIndex={0}>
    <div className="pero-page-schedule pero-page-week">
      <span aria-hidden="true" />
      {days.map(({ date, timestamp }) => <header className="pero-page-week-heading" key={date}>
        <time dateTime={date} aria-label={dayFormat.format(timestamp)} aria-current={date === today ? "date" : undefined}>
          <span>{weekdayFormat.format(timestamp)}</span><b>{new Date(timestamp).getUTCDate()}</b>
        </time>
      </header>)}
      <ScheduleAxis window={window} />
      {days.map(({ date, timestamp }) => <ScheduleTrack key={date} window={window} events={groups.get(date) ?? []}
        mark={date === today && now !== undefined ? { at: now, label: "Now" } : undefined}
        label={dayFormat.format(timestamp)} stack />)}
    </div>
  </div>;
}

export interface MonthEvent { date: string; title: string }
export interface MonthViewProps { month: string; events: readonly MonthEvent[]; today?: string }

function EventChips({ events }: { events: readonly MonthEvent[] }) {
  return events.length ? <ul>{events.map(({ title }, index) => <li key={index} title={title}>{title}</li>)}</ul> : null;
}

export function MonthView({ month, events, today }: MonthViewProps): JSX.Element | null {
  const first = dayTimestamp(month + "-01");
  if (!Number.isFinite(first)) return null;
  const leading = (new Date(first).getUTCDay() + 6) % weekdaysPerWeek;
  const dates = Array.from({ length: 31 }, (_, index) => isoDay(first + index * dayMs)).filter(date => date.startsWith(month));
  const cells = Math.ceil((leading + dates.length) / weekdaysPerWeek) * weekdaysPerWeek;
  const firstMonday = first - leading * dayMs;
  const groups = groupByDate(events);
  return <div className="pero-page-month" role="group" aria-label={month}>
    {Array.from({ length: weekdaysPerWeek }, (_, index) => <b key={index} className="pero-page-month-weekday">
      {weekdayFormat.format(firstMonday + index * dayMs)}
    </b>)}
    {Array.from({ length: cells }, (_, index) => {
      const date = dates[index - leading];
      if (!date) return <div key={index} className="pero-page-month-cell" aria-hidden="true" />;
      const dailyEvents = groups.get(date) ?? [];
      const shown = dailyEvents.length > 3 ? dailyEvents.slice(0, 2) : dailyEvents;
      return <div key={index} className="pero-page-month-cell">
        <time dateTime={date} aria-label={dayFormat.format(dayTimestamp(date))} aria-current={date === today ? "date" : undefined}>
          {index - leading + 1}
        </time>
        <EventChips events={shown} />
        {shown.length < dailyEvents.length && <details>
          <summary>+{dailyEvents.length - shown.length} more</summary>
          <EventChips events={dailyEvents.slice(shown.length)} />
        </details>}
      </div>;
    })}
  </div>;
}
