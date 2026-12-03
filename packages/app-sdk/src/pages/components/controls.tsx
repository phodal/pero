import { useLayoutEffect, useRef, useState, type CSSProperties, type JSX, type ReactNode } from "react";
import { Button as AppButton } from "../../components/button";
import type { Tone } from "./document.js";
import { pageBlocks } from "./blocks.js";

export interface InputProps {
  label?: string;
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  type?: "text" | "number";
}
export function Input({ label, value, onChange, placeholder, type = "text" }: InputProps): JSX.Element {
  return <label className="pero-page-field">{label}<input aria-label={label ?? placeholder} type="text" inputMode={type === "number" ? "decimal" : undefined}
    value={value} onChange={event => onChange(event.currentTarget.value)} placeholder={placeholder} /></label>;
}

export type ButtonVariant = "primary" | "quiet";
export interface ButtonProps { label: string; onClick: () => void; variant?: ButtonVariant; disabled?: boolean }
export function Button({ label, onClick, variant = "quiet", disabled }: ButtonProps): JSX.Element | null {
  return label?.trim() ? <AppButton className="pero-page-button" variant={variant === "quiet" ? "secondary" : "primary"} onClick={onClick} disabled={disabled}>{label}</AppButton> : null;
}

export interface SelectOption<T extends string = string> { value: T; label: string }
export interface SelectProps<T extends string = string> {
  label?: string;
  options: readonly (T | SelectOption<T>)[];
  value: T;
  onChange: (value: T) => void;
  placeholder?: string;
  disabled?: boolean;
}
export function Select<T extends string = string>({ label, options, value, onChange, placeholder, disabled }: SelectProps<T>): JSX.Element {
  const choices = options.map(choice => typeof choice === "string" ? { value: choice, label: choice } : choice);
  const selected = choices.find(choice => choice.value === value);
  const optionValues = new Set<string>(choices.map(choice => choice.value));
  let unselected = "";
  while (optionValues.has(unselected)) unselected += " ";
  return (
    <label className="pero-page-field pero-page-picker">{label}
      <select value={selected?.value ?? unselected} disabled={disabled} aria-label={label ?? placeholder}
        onChange={event => {
          const next = choices.find(choice => choice.value === event.currentTarget.value);
          if (next) onChange(next.value);
        }}>
        <option value={unselected} disabled>{placeholder ?? ""}</option>
        {choices.map(choice => <option key={choice.value} value={choice.value}>{choice.label}</option>)}
      </select>
    </label>
  );
}

export interface ToggleProps { label?: string; value: boolean; onChange: (value: boolean) => void; disabled?: boolean }
export function Toggle({ label, value, onChange, disabled }: ToggleProps): JSX.Element {
  return <label className="pero-page-boolean"><input className="pero-page-switch" type="checkbox" role="switch"
    checked={value} onChange={event => onChange(event.currentTarget.checked)} disabled={disabled} />{label}</label>;
}

export interface CheckboxProps { label?: string; value: boolean; disabled?: boolean }
export function Checkbox({ label, value, disabled }: CheckboxProps): JSX.Element {
  return <label className="pero-page-boolean"><input type="checkbox" checked={value} disabled={disabled}
    aria-readonly="true" readOnly onClick={event => event.preventDefault()} />{label}</label>;
}

export type GridColumns = 2 | 3 | 4 | 5 | 6 | 7;
export interface GridProps { columns?: GridColumns; joined?: boolean; plain?: boolean; children?: ReactNode }
const minimumGridCellWidth = 220;
const defaultGridGap = 12;

export function Grid({ columns = 2, joined, plain, children }: GridProps): JSX.Element | null {
  const grid = useRef<HTMLDivElement>(null);
  const [capacity, setCapacity] = useState<number | null>(null);
  const cells = pageBlocks(children);
  const hasCells = cells.length > 0;
  const grouped = Boolean(joined && !plain);
  const gap = grouped ? 1 : defaultGridGap;
  const fittedColumns = Math.max(1, Math.min(columns, capacity ?? columns));

  useLayoutEffect(() => {
    const element = grid.current;
    if (!element) return;
    const measure = (width: number) => setCapacity(Math.floor((width + gap) / (minimumGridCellWidth + gap)));
    measure(element.clientWidth);
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(([entry]) => measure(entry.contentRect.width));
    observer.observe(element);
    return () => observer.disconnect();
  }, [hasCells, gap]);

  if (!hasCells) return null;
  const remainder = cells.length % fittedColumns;
  return <div ref={grid} className="pero-page-grid" data-joined={grouped || undefined} data-plain={plain || undefined}
    style={{ gridTemplateColumns: `repeat(${fittedColumns}, minmax(0, 1fr))` }}>
    {cells.map(({ node, key }, index) => {
      const span = grouped && remainder && index === cells.length - 1 ? fittedColumns - remainder + 1 : undefined;
      return <div className="pero-page-grid-cell" key={key}
        style={span ? { gridColumn: `span ${span}` } : undefined}>{node}</div>;
    })}
  </div>;
}

export interface Metric { value: string; label: string; detail?: string; tone?: Tone }
export interface MetricsProps { metrics: readonly Metric[] }
export function Metrics({ metrics }: MetricsProps): JSX.Element {
  const maximumColumns = 4;
  const rows = Math.max(1, Math.ceil(metrics.length / maximumColumns));
  const columns = Math.max(1, Math.ceil(metrics.length / rows));
  return <dl className="pero-page-metrics" data-columns={columns}
    style={{ "--pages-metric-columns": columns } as CSSProperties}>{metrics.map(({ value, label, detail, tone }, index) => (
    <div key={index}><dt>{label}</dt><dd>{value}</dd>{detail && <dd data-tone={tone}><small>{detail}</small></dd>}</div>
  ))}</dl>;
}

export interface SegmentedOption<T extends string = string> { value: T; label: string; count?: number }
export interface SegmentedProps<T extends string = string> {
  options: readonly (T | SegmentedOption<T>)[];
  value: T;
  onChange: (value: T) => void;
}
export function Segmented<T extends string = string>({ options, value, onChange }: SegmentedProps<T>): JSX.Element {
  return <div className="pero-page-segmented" role="group">{options.map(option => {
    const choice = typeof option === "string" ? { label: option, value: option, count: undefined } : option;
    return <button type="button" key={choice.value} aria-pressed={choice.value === value} onClick={() => onChange(choice.value)}>
      {choice.label}{choice.count !== undefined && <small>{choice.count}</small>}
    </button>;
  })}</div>;
}
