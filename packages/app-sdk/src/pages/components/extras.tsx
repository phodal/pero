import { useEffect, useId, useState, type JSX } from "react";
import { IconButton } from "../form.js";
import type { LiveSource } from "./sources.js";

export interface CodeBlockProps { children: string; maxHeight?: number }
type CopyStatus = "pending" | "copied" | "unavailable";

export function CodeBlock({ children, maxHeight }: CodeBlockProps): JSX.Element | null {
  const [copyStatus, setCopyStatus] = useState<CopyStatus>();
  if (!children.trim()) return null;

  function copySnippet() {
    const clipboard = navigator.clipboard;
    if (!clipboard) {
      setCopyStatus("unavailable");
      return;
    }
    setCopyStatus("pending");
    void clipboard.writeText(children).then(
      () => setCopyStatus("copied"),
      () => setCopyStatus("unavailable"),
    );
  }

  return <div className="pero-page-code">
    <div className="pero-page-code-actions">
      <IconButton title="复制代码" size="sm" disabled={copyStatus === "pending"} onClick={copySnippet}>
        <span aria-hidden="true" className="pero-page-copy-icon" />
      </IconButton>
    </div>
    <pre className="pero-page-code-block" style={{ maxHeight }} tabIndex={0}><code>{children}</code></pre>
    <div className="pero-page-code-status" role="status">
      {copyStatus === "copied" && "已复制"}
      {copyStatus === "unavailable" && "无法访问剪贴板，请选中代码后复制。"}
    </div>
  </div>;
}

export interface StepperProps { step: number; count: number; onChange: (step: number) => void; noun?: string }
export function Stepper({ step, count, onChange, noun = "Step" }: StepperProps): JSX.Element | null {
  if (count < 1 || !Number.isInteger(count) || !Number.isInteger(step)) return null;
  return <div className="pero-page-stepper">
    <span aria-live="polite">{noun} {step} of {count}</span>
    <div className="pero-page-actions">
      <IconButton title="上一步" disabled={step <= 1} onClick={() => onChange(step - 1)}>‹</IconButton>
      <IconButton title="下一步" disabled={step >= count} onClick={() => onChange(step + 1)}>›</IconButton>
    </div>
  </div>;
}

export interface SvgArrowProps { from: readonly [number, number]; to: readonly [number, number];
  bend?: number; color?: string; strokeWidth?: number }
export function SvgArrow({ from, to, bend = 0, color = "currentColor", strokeWidth = 1.5 }: SvgArrowProps): JSX.Element {
  const id = useId();
  const controlX = (from[0] + to[0]) / 2 - (to[1] - from[1]) * bend;
  const controlY = (from[1] + to[1]) / 2 + (to[0] - from[0]) * bend;
  return <g aria-hidden="true">
    <defs><marker id={id} viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">
      <path d="M 0 0 L 10 5 L 0 10 z" fill={color} />
    </marker></defs>
    <path d={`M ${from.join(" ")} Q ${controlX} ${controlY} ${to.join(" ")}`} fill="none"
      stroke={color} strokeWidth={strokeWidth} markerEnd={`url(#${id})`} />
  </g>;
}

export interface SourceStampProps { source: LiveSource<unknown> }
const sourceDate = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });
const sourceAge = new Intl.RelativeTimeFormat(undefined, { numeric: "auto", style: "narrow" });
const ageUnits = [
  ["day", 86_400_000], ["hour", 3_600_000], ["minute", 60_000], ["second", 1000],
] as const;

function ageUnit(elapsed: number) {
  return ageUnits.find(([, duration]) => elapsed >= duration) ?? ageUnits[3];
}

function useSourceAge(timestamp: number, relative: boolean): string | undefined {
  const [now, setNow] = useState<number>();
  useEffect(() => {
    if (!relative) return;
    let timer: number;
    const update = () => {
      const current = Date.now();
      setNow(current);
      const elapsed = Math.max(0, current - timestamp);
      const [, duration] = ageUnit(elapsed);
      timer = window.setTimeout(update, duration - (elapsed % duration));
    };
    update();
    return () => window.clearTimeout(timer);
  }, [timestamp, relative]);
  if (!relative || now === undefined) return undefined;
  const elapsed = Math.max(0, now - timestamp);
  const [unit, duration] = ageUnit(elapsed);
  return sourceAge.format(-Math.floor(elapsed / duration), unit);
}

export function SourceStamp({ source }: SourceStampProps): JSX.Element {
  const timestamp = Date.parse(source.asOf);
  const valid = Number.isFinite(timestamp);
  const age = useSourceAge(timestamp, source.fresh && valid && !source.error);
  const refreshStatus = "refreshStatus" in source ? source.refreshStatus : undefined;
  const status = source.updating ? "Refreshing" : refreshStatus === "connection-required" ?
    source.error ?? "Connect source" : source.asOf && source.error && refreshStatus !== "snapshot-only" ?
      "Refresh failed, showing last value" : undefined;
  return <small className="pero-page-source-stamp">
    {source.asOf ? <span>
      {age ? "Updated " : "As of "}
      <time title={source.asOf} dateTime={valid ? new Date(timestamp).toISOString() : undefined}>
        {age ?? (valid ? sourceDate.format(timestamp) : source.asOf)}
      </time>
    </span> : !status && <span>{source.error ?? "Source unavailable"}</span>}
    {status && <span className="pero-page-source-note" role={source.updating ? "status" : undefined}
      title={source.updating ? undefined : source.error}>{status}</span>}
  </small>;
}
