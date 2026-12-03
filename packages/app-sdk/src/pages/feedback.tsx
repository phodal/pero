import type { CSSProperties, ReactNode } from "react";
import { categoryColor, usageColorSequence, type Color } from "./colors.js";

export type StatTone = "success" | "danger" | "warning" | "info";
export type StatProps = { value: ReactNode; label: string; tone?: StatTone; style?: CSSProperties };

export function Stat({ value, label, tone, style }: StatProps) {
  return (
    <div className="pero-canvas-stat" data-tone={tone} style={style}>
      <div className="pero-canvas-stat-value">{value}</div>
      <div className="pero-canvas-stat-label">{label}</div>
    </div>
  );
}

export type CalloutTone = StatTone | "neutral";
export type CalloutProps = {
  children?: ReactNode;
  tone?: CalloutTone;
  title?: ReactNode;
  icon?: ReactNode;
  style?: CSSProperties;
};

const calloutMarks: Record<CalloutTone, ReactNode> = {
  info: <>
    <circle cx="8" cy="8" r="6.25" />
    <path d="M8 7.5v3.25" />
    <circle cx="8" cy="5.1" r=".7" fill="currentColor" stroke="none" />
  </>,
  success: <>
    <circle cx="8" cy="8" r="6.25" />
    <path d="m5.3 8 1.8 1.9 3.6-3.7" />
  </>,
  warning: <>
    <path d="M7.1 2.6a1 1 0 0 1 1.8 0l5.45 9.8a1 1 0 0 1-.9 1.45H2.55a1 1 0 0 1-.9-1.45z" />
    <path d="M8 6v3.2" />
    <circle cx="8" cy="11.4" r=".7" fill="currentColor" stroke="none" />
  </>,
  danger: <>
    <circle cx="8" cy="8" r="6.25" />
    <path d="m6.2 6.2 3.6 3.6m0-3.6-3.6 3.6" />
  </>,
  neutral: <circle cx="8" cy="8" r="2.25" fill="currentColor" stroke="none" />,
};

export function Callout({ children, tone = "info", title, icon, style }: CalloutProps) {
  return (
    <aside className="pero-canvas-callout" data-tone={tone} style={style}>
      <span className="pero-canvas-callout-icon" aria-hidden="true">
        {icon ?? (
          <svg className="pero-canvas-callout-mark" viewBox="0 0 16 16" fill="none" stroke="currentColor"
            strokeWidth="1.4" strokeLinecap="round" strokeLinejoin="round">
            {calloutMarks[tone]}
          </svg>
        )}
      </span>
      <div className="pero-canvas-callout-content">
        {title != null && <div className="pero-canvas-callout-title">{title}</div>}
        {children != null && <div>{children}</div>}
      </div>
    </aside>
  );
}

export type SwatchProps = { color: Color; style?: CSSProperties };

export function Swatch({ color, style }: SwatchProps) {
  return <span className="pero-canvas-swatch" role="img" aria-label={color} style={{ background: categoryColor(color), ...style }} />;
}

export interface UsageBarSegment {
  readonly id: string;
  readonly value: number;
  readonly color?: Color;
}

export type UsageBarProps = {
  readonly segments: readonly UsageBarSegment[];
  readonly total: number;
  readonly topLeftLabel?: ReactNode;
  readonly topRightLabel?: ReactNode;
  readonly style?: CSSProperties;
};

const positive = (value: number) => Number.isFinite(value) && value > 0 ? value : 0;
const formatUsage = (value: number) => Number.isInteger(value) ? String(value) : String(Number(value.toPrecision(15)));

export function UsageBar({ segments, total, topLeftLabel, topRightLabel, style }: UsageBarProps) {
  const capacity = positive(total);
  const parts = segments.map(({ value, color, id }, index) => ({
    id,
    value: positive(value),
    color: categoryColor(color ?? usageColorSequence[index % usageColorSequence.length]),
  })).filter(part => part.value > 0);
  const used = parts.reduce((sum, part) => sum + part.value, 0);
  const remainder = Math.max(0, capacity - used);
  const visibleTotal = Math.max(capacity, used);
  const amount = `已用 ${formatUsage(used)}，总额度 ${formatUsage(capacity)}`;
  const hasCapacity = capacity > 0;

  return (
    <div className="pero-canvas-usage" style={style}>
      {(topLeftLabel != null || topRightLabel != null) &&
        <div className="pero-canvas-usage-labels"><span>{topLeftLabel}</span><span>{topRightLabel}</span></div>}
      <div className="pero-canvas-usage-track" role={hasCapacity ? "progressbar" : "img"}
        aria-label={hasCapacity ? "已用容量" : amount}
        aria-valuemin={hasCapacity ? 0 : undefined} aria-valuemax={hasCapacity ? capacity : undefined}
        aria-valuenow={hasCapacity ? Math.min(capacity, used) : undefined} aria-valuetext={hasCapacity ? amount : undefined}>
        {parts.map(part => <span key={part.id} style={{ flexGrow: 100 * (part.value / visibleTotal), background: part.color }} />)}
        {remainder > 0 && <span className="pero-canvas-usage-rest" style={{ flexGrow: 100 * (remainder / visibleTotal) }} />}
      </div>
    </div>
  );
}
