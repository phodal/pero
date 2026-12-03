import { useId, type JSX } from "react";
import { useChartColor } from "../chart-colors.js";
import { OverflowX } from "./overflow-x.js";

export interface SequenceActor { id: string; label: string; detail?: string }
export interface SequenceMessage { from: string; to: string; label?: string; reply?: boolean }
export interface SequenceNote { note: string; over?: string }
export type SequenceRow = SequenceMessage | SequenceNote;
export interface SequenceProps { actors: SequenceActor[]; messages: SequenceRow[] }

const laneWidth = 144;

function actorPosition(index: number, count: number): number {
  return (index + 0.5) * 100 / count;
}

function SequenceArrowhead({ id, color }: { id: string; color: string }) {
  return <marker id={id} viewBox="0 0 8 8" refX="7" refY="4" markerWidth="6" markerHeight="6" orient="auto">
    <path d="M1 1L7 4L1 7" fill="none" stroke={color} strokeWidth="1.2" strokeLinecap="round" />
  </marker>;
}

function Message({ from, to, label, reply, color, marker }: {
  from: number; to: number; label?: string; reply?: boolean; color: string; marker: string;
}) {
  const self = from === to;
  const start = Math.min(from, to);
  const width = Math.abs(from - to);
  const strokeDasharray = reply ? "4 4" : undefined;
  return <li className="pero-page-sequence-message" data-self={self || undefined}>
    {label && <span className="pero-page-sequence-label" dir="auto" title={label}
      style={self ? { left: `calc(${from}% + 35px)` } : { left: `${start}%`, width: `${width}%` }}>{label}</span>}
    <svg aria-hidden="true" className="pero-page-sequence-arrow" width="100%" height="24">
      {self ? <svg x={`${from}%`} width="32" height="24" overflow="visible">
        <path d="M0 4h27v15H0" fill="none" stroke={color} strokeWidth="1.5" strokeDasharray={strokeDasharray} markerEnd={marker} />
      </svg> : <line x1={`${from}%`} x2={`${to}%`} y1="10" y2="10"
        stroke={color} strokeWidth="1.5" strokeDasharray={strokeDasharray} markerEnd={marker} />}
    </svg>
  </li>;
}

export function Sequence({ actors, messages }: SequenceProps): JSX.Element | null {
  const id = useId();
  const chartColor = useChartColor();
  const callColor = chartColor(undefined, 0);
  const replyColor = "var(--canvas-subtle, #65707c)";
  const indices = new Map<string, number>();
  const lanes = actors.filter(actor => {
    if (indices.has(actor.id)) return false;
    indices.set(actor.id, indices.size);
    return true;
  });
  if (!lanes.length) return null;

  const columns = `repeat(${lanes.length}, minmax(0, 1fr))`;
  return <OverflowX className="pero-page-sequence" label="Sequence diagram">
    <div className="pero-page-sequence-diagram" style={{ minInlineSize: lanes.length * laneWidth }}>
      <svg aria-hidden="true" className="pero-page-sequence-lifelines" width="100%" height="100%">
        <defs>
          <SequenceArrowhead id={`${id}-call`} color={callColor} />
          <SequenceArrowhead id={`${id}-reply`} color={replyColor} />
        </defs>
        {lanes.map((actor, index) => {
          const x = `${actorPosition(index, lanes.length)}%`;
          return <line key={actor.id} x1={x} x2={x} y1="0" y2="100%"
            stroke="var(--canvas-strong-line, #b0bac5)" strokeDasharray="3 5" />;
        })}
      </svg>
      <div className="pero-page-sequence-actors" style={{ gridTemplateColumns: columns }}>
        {lanes.map(({ id: actorId, label, detail }) => <div className="pero-page-sequence-actor" key={actorId}>
          <strong dir="auto" title={label}>{label}</strong>
          {detail && <small dir="auto" title={detail}>{detail}</small>}
        </div>)}
      </div>
      <ol className="pero-page-sequence-rows" role="list">
        {messages.map((row, index) => {
          if ("note" in row) {
            const actor = row.over === undefined ? undefined : indices.get(row.over);
            if (row.over !== undefined && actor === undefined) return null;
            return <li key={index} className="pero-page-sequence-note" style={{ gridTemplateColumns: columns }}>
              <div style={{ gridColumn: actor === undefined ? "1 / -1" : actor + 1 }}>
                <span dir="auto" title={row.note}>{row.note}</span>
              </div>
            </li>;
          }
          const from = indices.get(row.from);
          const to = indices.get(row.to);
          if (from === undefined || to === undefined) return null;
          return <Message key={index} from={actorPosition(from, lanes.length)} to={actorPosition(to, lanes.length)}
            label={row.label} reply={row.reply} color={row.reply ? replyColor : callColor}
            marker={`url(#${id}-${row.reply ? "reply" : "call"})`} />;
        })}
      </ol>
    </div>
  </OverflowX>;
}
