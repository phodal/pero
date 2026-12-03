import type { JSX } from "react";
import { useReplyDraft } from "../host.js";
import { Button, type ButtonVariant } from "./controls.js";

const draftLimit = 300;

function useReplyAction(label: string, reply?: string) {
  const fillDraft = useReplyDraft();
  const text = reply?.trim() ? reply : label;
  const disabled = !fillDraft || !text.trim() || Array.from(text).length > draftLimit;
  return {
    disabled,
    onClick: () => {
      if (!disabled) fillDraft?.(text);
    },
  };
}

export interface ReplyButtonProps { label: string; reply?: string; variant?: ButtonVariant }
export function ReplyButton({ label, reply, variant }: ReplyButtonProps): JSX.Element | null {
  const action = useReplyAction(label, reply);
  return label.trim() ? <Button label={label} variant={variant} {...action} /> : null;
}

export type SuggestionIcon = "watch" | "refresh" | "calendar" | "mail" | "bookmarks" | "refine" | "compare" | "search" | "reply";
export interface Suggestion { label: string; reply?: string; icon?: SuggestionIcon }
export interface SuggestionsProps { items: readonly Suggestion[]; label?: string }

const glyphs: Record<SuggestionIcon, string> = {
  watch: "M6 9a6 6 0 0 1 12 0v5l2 3H4l2-3z M10 20a2 2 0 0 0 4 0",
  refresh: "M20 11a8 8 0 0 0-13-6L4 8 M4 3v5h5 M4 13a8 8 0 0 0 13 6l3-3 M20 21v-5h-5",
  calendar: "M5 5h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z M3 10h18 M8 3v4 M16 3v4",
  mail: "M5 6h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z M4 7l8 7 8-7",
  bookmarks: "M7 4h10v16l-5-3-5 3z",
  refine: "M4 6h16 M4 12h16 M4 18h16 M8 4v4 M15 10v4 M10 16v4",
  compare: "M4 8h16 M16 4l4 4-4 4 M20 16H4 M8 12l-4 4 4 4",
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0z M15 15l5 5",
  reply: "M10 6l-6 5 6 5 M4 11h9a6 6 0 0 1 6 6v1",
};

function SuggestionGlyph({ icon }: { icon: SuggestionIcon }) {
  return <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false">
    <path d={glyphs[icon] ?? glyphs.reply} fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" />
  </svg>;
}

function SuggestionRow({ label, reply, icon = "reply" }: Suggestion) {
  const action = useReplyAction(label, reply);
  return <li><button type="button" className="pero-page-suggestion" data-icon={icon} {...action}>
    <SuggestionGlyph icon={icon} /><span>{label}</span>
  </button></li>;
}

export function Suggestions({ items, label = "Suggestions" }: SuggestionsProps): JSX.Element | null {
  const rows = items.filter(item => item.label.trim());
  if (!rows.length) return null;
  return <ul className="pero-page-suggestions" role="list" aria-label={label}>
    {rows.map((item, index) => <SuggestionRow key={index} {...item} />)}
  </ul>;
}

export interface WatchCardProps { title: string; detail?: string; label?: string; reply: string }
export function WatchCard({ title, detail, label = "Watch", reply }: WatchCardProps): JSX.Element {
  return <div className="pero-page-watch-card">
    <div className="pero-page-watch-icon"><SuggestionGlyph icon="watch" /></div>
    <div className="pero-page-watch-body"><strong>{title}</strong>{detail && <p>{detail}</p>}</div>
    <ReplyButton label={label} reply={reply} />
  </div>;
}
