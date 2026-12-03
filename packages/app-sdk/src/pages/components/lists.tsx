import { useState, type JSX, type ReactNode } from "react";
import { usePageAsset } from "../host.js";
import { Link as CanvasLink } from "../typography.js";

export type ListItem = string | { text: ReactNode; items?: readonly ListItem[]; bullets?: boolean };
export interface ListProps { items: readonly ListItem[] }
export type ListMarker = "pro" | "con";
export interface BulletListProps extends ListProps { marker?: ListMarker }

function ListItems({ items }: ListProps) {
  return items.map((item, index) => (
    <li key={index}>
      {typeof item === "string" ? item : item.text}
      {typeof item !== "string" && item.items?.length
        ? item.bullets === false ? <NumberedList items={item.items} /> : <BulletList items={item.items} />
        : null}
    </li>
  ));
}

export function BulletList({ items, marker }: BulletListProps): JSX.Element {
  return <ul className="pero-page-list" data-marker={marker}><ListItems items={items} /></ul>;
}

export function NumberedList({ items }: ListProps): JSX.Element {
  return <ol className="pero-page-list"><ListItems items={items} /></ol>;
}

export interface Step { title: ReactNode; detail?: ReactNode }
export interface StepsProps { steps: readonly Step[] }
export function Steps({ steps }: StepsProps): JSX.Element | null {
  if (!steps.length) return null;
  return <NumberedList items={steps.map(({ title, detail }) => ({
    text: <><strong>{title}</strong>{detail != null && <div>{detail}</div>}</>,
  }))} />;
}

export interface PropertyItem { label: string; value: ReactNode }
export interface PropertiesProps { items: readonly PropertyItem[] }
export function Properties({ items }: PropertiesProps): JSX.Element | null {
  if (!items.length) return null;
  return <dl className="pero-page-properties">{items.map(({ label, value }, index) => (
    <div key={index}><dt>{label}</dt><dd>{value}</dd></div>
  ))}</dl>;
}

export interface ProsConsProps {
  pros: readonly ListItem[];
  cons: readonly ListItem[];
  prosHeading?: string;
  consHeading?: string;
}
export function ProsCons({ pros, cons, prosHeading = "Pros", consHeading = "Cons" }: ProsConsProps): JSX.Element | null {
  if (!pros.length && !cons.length) return null;
  return <div className="pero-page-pair">
    {pros.length > 0 && <div><strong>{prosHeading}</strong><BulletList items={pros} marker="pro" /></div>}
    {cons.length > 0 && <div><strong>{consHeading}</strong><BulletList items={cons} marker="con" /></div>}
  </div>;
}

export interface Link { title: string; site?: string; date?: string; href: string; mark?: string }
export interface LinkCardsProps { links: readonly Link[]; numbered?: boolean }

function LinkMark({ mark, fallback }: { mark?: string; fallback?: ReactNode }) {
  const src = usePageAsset(mark)?.src;
  const [failedSrc, setFailedSrc] = useState<string>();
  if (!src || failedSrc === src) return fallback == null ? null : <span aria-hidden="true">{fallback}</span>;
  return <img className="pero-page-link-mark" src={src} alt="" onError={() => setFailedSrc(src)} />;
}

export function LinkCards({ links, numbered }: LinkCardsProps): JSX.Element | null {
  if (!links.length) return null;
  const Element = numbered ? "ol" : "ul";
  return <Element className="pero-page-link-cards" role="list">{links.map(({ title, site, date, href, mark }, index) => (
    <li key={index}><CanvasLink href={href}>
      <span className="pero-page-link-tile" aria-hidden="true">
        {numbered ? index + 1 : <LinkMark mark={mark} fallback="↗" />}
      </span>
      <span className="pero-page-link-details">
        <span>{title}</span>
        {(site || date) && <small>{[site, date].filter(Boolean).join(" · ")}</small>}
      </span>
    </CanvasLink></li>
  ))}</Element>;
}

export type LinkButtonVariant = "button" | "text";
export interface LinkButtonProps { label: string; href: string; variant?: LinkButtonVariant; mark?: string }
export function LinkButton({ label, href, variant = "button", mark }: LinkButtonProps): JSX.Element | null {
  if (!label?.trim() || !href?.trim()) return null;
  return <span className="pero-page-link-button" data-variant={variant}>
    <TextLink href={href} mark={mark}>{label}</TextLink>
  </span>;
}

export interface TextLinkProps { children: string; href: string; mark?: string }
export function TextLink({ children, href, mark }: TextLinkProps): JSX.Element {
  if (!href?.trim()) return <span>{children}</span>;
  return <CanvasLink href={href}>
    <LinkMark mark={mark} />
    {children}<span className="pero-page-link-arrow" aria-hidden="true">↗</span>
  </CanvasLink>;
}
