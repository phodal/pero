import { useState, type CSSProperties, type JSX, type ReactNode } from "react";
import { useChartColor } from "../chart-colors.js";
import { chartSeriesColors } from "../chart-model.js";
import { usePageAsset } from "../host.js";

export type AvatarSize = 24 | 28 | 32;
export interface AvatarProps { name: string; size?: AvatarSize; neutral?: boolean }

function nameHue(name: string): number {
  let hash = 0;
  for (const character of name.normalize("NFC").trim().toLowerCase()) {
    hash = Math.imul(hash, 31) + (character.codePointAt(0) ?? 0);
  }
  return (hash >>> 0) % chartSeriesColors.length;
}

export function Avatar({ name, size = 32, neutral }: AvatarProps): JSX.Element {
  const color = useChartColor();
  const initials = name.trim().split(/\s+/).slice(0, 2).map(word => Array.from(word)[0] ?? "").join("").toLocaleUpperCase();
  return <span className="pero-page-avatar" role="img" aria-label={name} title={name}
    data-neutral={neutral || undefined}
    style={{ inlineSize: size, blockSize: size, "--avatar-hue": color(undefined, nameHue(name)) } as CSSProperties}>{initials}</span>;
}

export interface AvatarPerson { name: string }
export interface AvatarStackProps { people: readonly AvatarPerson[]; max?: number; size?: AvatarSize; label?: string }
const peopleList = new Intl.ListFormat(undefined, { type: "conjunction", style: "long" });

export function AvatarStack({ people, max = 3, size = 32, label }: AvatarStackProps): JSX.Element | null {
  if (!people.length) return null;
  const visible = Math.max(0, Number.isNaN(max) ? 3 : Math.floor(max));
  const shown = people.slice(0, visible);
  const remaining = people.slice(visible);
  const hiddenNames = remaining.map(({ name }) => name).join(", ");
  const caption = shown.map(({ name }) => name);
  if (remaining.length) caption.push(`${remaining.length} more`);
  return (
    <div className="pero-page-avatar-stack" role="group" aria-label={label ?? "People"}>
      <span className="pero-page-avatar-tiles">
        {shown.map(({ name }, index) => <Avatar key={index} size={size} name={name} />)}
        {remaining.length > 0 && <span className="pero-page-avatar-overflow" role="img"
          style={{ inlineSize: size, blockSize: size }} aria-label={`${remaining.length} more: ${hiddenNames}`}
          title={hiddenNames}>+{remaining.length}</span>}
      </span>
      {label && <div className="pero-page-avatar-caption"><strong>{label}</strong><small>{peopleList.format(caption)}</small></div>}
    </div>
  );
}

export interface PageMetaProps { children: string }
export function PageMeta({ children }: PageMetaProps): JSX.Element {
  return <p className="pero-page-meta">{children}</p>;
}

export interface FootnoteProps { children: string }
export function Footnote({ children }: FootnoteProps): JSX.Element {
  return <small className="pero-page-footnote">{children}</small>;
}

export interface PageHeroProps { children: ReactNode; eyebrow?: string; eyebrowMark?: string }
export function PageHero({ children, eyebrow, eyebrowMark }: PageHeroProps): JSX.Element {
  const mark = usePageAsset(eyebrowMark)?.src;
  const [failedMark, setFailedMark] = useState<string>();
  return (
    <div className="pero-page-hero">
      {children}
      {eyebrow && <small className="pero-page-hero-eyebrow">
        {mark && failedMark !== mark && <img src={mark} alt="" onError={() => setFailedMark(mark)} />}
        {eyebrow}
      </small>}
    </div>
  );
}
