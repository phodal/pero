import React, { useEffect, useId, useMemo, useRef, useState } from 'react';
import type { NumericPoint } from './files';

const numberFormat = new Intl.NumberFormat('en', { maximumSignificantDigits: 5 });

function formatTick(value: number): string {
  const magnitude = Math.abs(value);
  return magnitude !== 0 && (magnitude < 0.001 || magnitude >= 1_000_000) ? value.toExponential(2) : numberFormat.format(value);
}

export function NumericChart({ points, xLabel, yLabel }: { points: Array<NumericPoint | null>; xLabel: string; yLabel: string }) {
  const container = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(640), [active, setActive] = useState<number | null>(null);
  const valid = useMemo(() => points.filter((point): point is NumericPoint => point !== null), [points]);
  const descriptionId = useId();
  useEffect(() => {
    if (!container.current) return;
    const element = container.current;
    const observer = new ResizeObserver(() => setWidth(element.clientWidth));
    setWidth(element.clientWidth);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  useEffect(() => setActive(null), [points]);
  const height = 360, left = 76, right = 24, top = 24, bottom = 70;
  const plotWidth = Math.max(1, width - left - right), plotHeight = height - top - bottom;
  const geometry = useMemo(() => {
    if (!valid.length) return null;
    let xmin = valid[0].x, xmax = xmin, ymin = valid[0].y, ymax = ymin;
    for (const point of valid) {
      xmin = Math.min(xmin, point.x); xmax = Math.max(xmax, point.x);
      ymin = Math.min(ymin, point.y); ymax = Math.max(ymax, point.y);
    }
    // Normalize before subtracting so finite extreme values do not overflow the range.
    const xScale = Math.max(Math.abs(xmin), Math.abs(xmax)) || 1;
    const yScale = Math.max(Math.abs(ymin), Math.abs(ymax)) || 1;
    const x = (value: number) => left + (xmin === xmax ? 0.5 : (value / xScale - xmin / xScale) / (xmax / xScale - xmin / xScale)) * plotWidth;
    const y = (value: number) => top + (ymin === ymax ? 0.5 : 1 - (value / yScale - ymin / yScale) / (ymax / yScale - ymin / yScale)) * plotHeight;
    const ticks = (min: number, max: number) => min === max ? [min] : [0, 0.25, 0.5, 0.75, 1].map(fraction => min * (1 - fraction) + max * fraction);
    let connected = false, path = '';
    for (const point of points) {
      if (!point) { connected = false; continue; }
      path += `${connected ? 'L' : 'M'}${x(point.x)},${y(point.y)} `;
      connected = true;
    }
    return { x, y, path, xTicks: ticks(xmin, xmax), yTicks: ticks(ymin, ymax) };
  }, [points, valid, plotWidth, plotHeight]);
  const selected = active === null ? null : valid[active] ?? null;
  return <div className="numeric-chart" ref={container}>
    {geometry ? <>
      <svg width="100%" height={height} viewBox={`0 0 ${Math.max(width, 1)} ${height}`} role="img"
        aria-label={`Chart of ${yLabel} against ${xLabel}`} aria-describedby={descriptionId} tabIndex={0}
        onFocus={() => setActive(current => current ?? 0)} onKeyDown={event => {
          if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
          event.preventDefault();
          setActive(current => event.key === 'Home' ? 0 : event.key === 'End' ? valid.length - 1
            : Math.max(0, Math.min(valid.length - 1, (current ?? 0) + (event.key === 'ArrowRight' ? 1 : -1))));
        }}>
        <desc id={descriptionId}>Original row order. Missing and nonnumeric values break the line. Use Left and Right arrow keys to inspect points. All values are available in Table.</desc>
        {geometry.yTicks.map((tick, i) => <g key={`y-${i}`}>
          <line className="numeric-gridline" x1={left} x2={width - right} y1={geometry.y(tick)} y2={geometry.y(tick)} />
          <text className="numeric-tick" x={left - 10} y={geometry.y(tick)} textAnchor="end" dominantBaseline="middle">{formatTick(tick)}</text>
        </g>)}
        <line className="numeric-axis" x1={left} x2={left} y1={top} y2={height - bottom} />
        <line className="numeric-axis" x1={left} x2={width - right} y1={height - bottom} y2={height - bottom} />
        {geometry.xTicks.map((tick, i) => <g key={`x-${i}`}>
          <line className="numeric-axis" x1={geometry.x(tick)} x2={geometry.x(tick)} y1={height - bottom} y2={height - bottom + 5} />
          <text className="numeric-tick" x={geometry.x(tick)} y={height - bottom + 22} textAnchor="middle">{formatTick(tick)}</text>
        </g>)}
        <path className="numeric-series" d={geometry.path} />
        {valid.map((point, i) => <circle className={`numeric-point${active === i ? ' is-active' : ''}`} key={point.row} data-row={point.row - 1}
          cx={geometry.x(point.x)} cy={geometry.y(point.y)} r={active === i ? 5 : valid.length > 500 ? 2 : 3.5}
          onMouseEnter={() => setActive(i)} onClick={() => setActive(i)}>
          <title>{`Row ${point.row - 1}: ${xLabel} = ${point.x}, ${yLabel} = ${point.y}`}</title>
        </circle>)}
      </svg>
      <div className="numeric-chart-labels"><span className="numeric-y-label" title={yLabel}>{yLabel}</span><span className="numeric-x-label" title={xLabel}>{xLabel}</span></div>
      <div className="numeric-chart-caption">
        <span>{valid.length} of {points.length} numeric pairs</span>
        <output aria-live="polite">{selected ? `Row ${selected.row - 1}: ${xLabel} ${selected.x}, ${yLabel} ${selected.y}` : 'Select a point to inspect'}</output>
      </div>
    </> : <div className="numeric-empty" role="status"><h2>No numeric pairs</h2><p>Choose different columns or open Table to inspect the values.</p></div>}
    {valid.length < points.length && <p className="numeric-gap-warning" role="alert">{points.length - valid.length} missing or nonnumeric pairs; gaps are not interpolated.</p>}
  </div>;
}
