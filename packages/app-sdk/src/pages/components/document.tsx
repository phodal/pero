import { Children, Fragment, createContext, isValidElement, useContext, useId, useLayoutEffect, useRef, useState, type JSX, type ReactNode } from "react";
import { PageChartPaletteContext } from "../chart-colors.js";
import { pageBlocks } from "./blocks.js";
import { OverflowX } from "./overflow-x.js";
import { PageHero } from "./presentation.js";
import { observeSectionAnchors, sectionAnchor, sectionFragment } from "./section-anchors.js";

export type PageWidth = "column" | "wide" | "full";
export type Tone = "success" | "warning" | "danger";
export type CalloutTone = "info" | Tone;

export interface PageProps {
  title: string;
  summary?: string;
  sources?: readonly string[];
  width?: PageWidth;
  lang?: string;
  palette?: readonly string[];
  preview?: {
    kind: string;
    title?: string;
    subline?: string;
    source?: string | readonly string[];
    photos?: readonly string[];
  };
  children?: ReactNode;
}

const defaultPalette: readonly string[] = [];
const PageAnchorPrefix = createContext("");
const languageScripts = [
  ["ja", /[\p{Script=Hiragana}\p{Script=Katakana}]/u],
  ["ko", /\p{Script=Hangul}/u],
  ["zh-Hant", /\p{Script=Bopomofo}/u],
] as const;

function inferPageLanguage(text: string) {
  const matches = languageScripts.filter(([, script]) => script.test(text));
  return matches.length === 1 ? matches[0][0] : undefined;
}

export function Page({ title, summary, width = "column", lang, palette, children }: PageProps): JSX.Element {
  const ref = useRef<HTMLElement>(null);
  const anchorPrefix = `canvas-${useId()}-`;
  const headingLanguage = lang ?? inferPageLanguage([title, summary].join("\n"));
  const [bodyLanguage, setBodyLanguage] = useState<string>();
  const blocks = pageBlocks(children);
  const first = blocks[0]?.node;
  const leadingHero = isValidElement(first) && first.type === PageHero;
  useLayoutEffect(() => {
    if (ref.current) return observeSectionAnchors(ref.current);
  }, []);
  useLayoutEffect(() => {
    const article = ref.current;
    if (headingLanguage !== undefined || !article) return;
    const measure = () => setBodyLanguage(inferPageLanguage(article.textContent ?? ""));
    measure();
    const Observer = article.ownerDocument.defaultView?.MutationObserver;
    if (!Observer) return;
    const observer = new Observer(measure);
    observer.observe(article, { childList: true, subtree: true, characterData: true });
    return () => observer.disconnect();
  }, [headingLanguage]);

  return (
    <PageChartPaletteContext.Provider value={palette ?? defaultPalette}>
      <PageAnchorPrefix.Provider value={anchorPrefix}>
        <article ref={ref} className="pero-page" data-width={width} lang={headingLanguage ?? bodyLanguage}>
          {leadingHero && first}
          <header className="pero-page-header">
            <h1>{title}</h1>
            {summary && <p>{summary}</p>}
          </header>
          {leadingHero ? blocks.slice(1).map(({ key, node }) => <Fragment key={key}>{node}</Fragment>) : children}
        </article>
      </PageAnchorPrefix.Provider>
    </PageChartPaletteContext.Provider>
  );
}

export interface SectionProps {
  heading?: string;
  id?: string;
  caption?: string;
  actions?: ReactNode;
  collapsible?: boolean;
  defaultOpen?: boolean;
  children?: ReactNode;
}

const SectionHeadingLevel = createContext(2);
const figureSelector = "figure, table, svg[role=img], .pero-canvas-chart, .pero-page-heatmap";

export function Section({ heading, id, caption, actions, collapsible, defaultOpen = false, children }: SectionProps): JSX.Element | null {
  const level = useContext(SectionHeadingLevel);
  const anchorPrefix = useContext(PageAnchorPrefix);
  const Heading = `h${Math.min(level, 6)}` as "h2" | "h3" | "h4" | "h5" | "h6";
  const [expanded, setExpanded] = useState(defaultOpen);
  const [captionLocation, setCaptionLocation] = useState(-1);
  const body = useRef<HTMLDivElement>(null);
  const bodyId = useId();
  const blocks = pageBlocks(children);
  const folding = Boolean(collapsible && heading);
  const collapsed = folding && !expanded;
  const hasBody = blocks.length > 0;
  const autoId = id === undefined ? sectionAnchor(heading, anchorPrefix) : undefined;

  useLayoutEffect(() => {
    const content = body.current;
    if (!content || !caption) return;
    const section = content.closest(".pero-page-section");
    const locateFigure = () => {
      const index = Array.from(content.children).findIndex(block =>
        Array.from(block.querySelectorAll(figureSelector)).some(figure => figure.closest(".pero-page-section") === section));
      setCaptionLocation(index);
    };
    locateFigure();
    const observer = new MutationObserver(locateFigure);
    observer.observe(content, { childList: true, subtree: true });
    return () => observer.disconnect();
  }, [caption, hasBody]);

  if (!heading && !caption && !actions && !hasBody) return null;
  const subtitle = caption && (collapsed || !hasBody || captionLocation < 0)
    ? <small className="pero-page-section-subtitle">{caption}</small> : null;
  return <section id={id ?? autoId} data-page-anchor={autoId} data-page-explicit={id} className="pero-page-section">
    {(heading || actions || subtitle) && <header className="pero-page-section-header">
      <div className="pero-page-section-heading">
        {heading && <Heading className="pero-page-section-title">{folding ? (
          <button type="button" className="pero-page-section-disclosure" aria-expanded={expanded}
            aria-controls={hasBody ? bodyId : undefined} onClick={() => setExpanded(value => !value)}>
            <span className="pero-page-section-chevron" aria-hidden="true" />{heading}
          </button>
        ) : heading}</Heading>}
        {subtitle}
      </div>
      {actions && <div className="pero-page-section-actions">{actions}</div>}
    </header>}
    {hasBody && <div ref={body} id={folding ? bodyId : undefined} className="pero-page-section-body" hidden={collapsed}>
      <SectionHeadingLevel.Provider value={level + 1}>
        {caption ? blocks.map(({ node, key }, index) => (
          <div className="pero-page-section-block" key={key}>
            {node}
            {!collapsed && captionLocation === index && <small className="pero-page-section-caption">{caption}</small>}
          </div>
        )) : children}
      </SectionHeadingLevel.Provider>
    </div>}
  </section>;
}

export interface TextProps { children?: ReactNode }
export function Text({ children }: TextProps): JSX.Element {
  return <div className="pero-page-text">{children}</div>;
}

export interface CalloutProps { lead?: string; tone?: CalloutTone; children?: ReactNode }
export function Callout({ lead, tone = "info", children }: CalloutProps): JSX.Element | null {
  if (!lead && Children.count(children) === 0) return null;
  return (
    <aside className="pero-page-callout" data-tone={tone}>
      {lead && <strong>{lead}</strong>}
      {children}
    </aside>
  );
}

export interface ChecklistItem { text: string; done?: boolean; meta?: string }
export interface ChecklistProps { items: readonly ChecklistItem[] }
export function Checklist({ items }: ChecklistProps): JSX.Element {
  return (
    <ul className="pero-page-rows">
      {items.map(({ text, done, meta }, index) => (
        <li key={index}>
          <label><input type="checkbox" checked={Boolean(done)} readOnly disabled /> {text}</label>
          {meta && <small>{meta}</small>}
        </li>
      ))}
    </ul>
  );
}

export interface Row {
  lead?: string;
  title: string;
  detail?: string;
  meta?: string;
  status?: { label: string; tone?: Tone };
}
export interface RowsProps { rows: readonly Row[] }
export function Rows({ rows }: RowsProps): JSX.Element {
  return (
    <ul className="pero-page-rows">
      {rows.map(({ lead, title, detail, meta, status }, index) => (
        <li key={index}>
          {lead && <span>{lead}</span>}
          <div className="pero-page-grow"><strong>{title}</strong>{detail && <small>{detail}</small>}</div>
          {meta && <small>{meta}</small>}
          {status && <Status tone={status.tone}>{status.label}</Status>}
        </li>
      ))}
    </ul>
  );
}

export type TableCell = string | { text: string; tone?: Tone } | ReactNode;
export interface TableProps {
  columns: readonly string[];
  rows: readonly (readonly TableCell[])[];
  emphasis?: number;
  align?: readonly ("auto" | "start" | "end")[];
}

function isStatusCell(cell: TableCell): cell is { text: string; tone?: Tone } {
  return typeof cell === "object" && cell !== null && !isValidElement(cell) &&
    "text" in cell && typeof cell.text === "string";
}

function isShortValue(cell: TableCell): boolean {
  if (cell == null || typeof cell === "boolean" || typeof cell === "number" || typeof cell === "bigint") return true;
  const text = isStatusCell(cell) ? cell.text.trim() : typeof cell === "string" ? cell.trim() : undefined;
  if (text === undefined) return false;
  return !/\s/.test(text) || /^(?:[A-Z]{3}|\p{Sc})?\s*[+−-]?\d[\d.,\s]*\s*(?:%|[A-Z]{3}|\p{Sc})?$/u.test(text);
}

export function Table({ columns, rows, emphasis, align }: TableProps): JSX.Element {
  const count = rows.reduce((largest, row) => Math.max(largest, row.length), columns.length);
  const headers = Array.from({ length: count }, (_, index) => {
    const compact = index > 0 && rows.length > 0 && rows.every(row => isShortValue(row[index]));
    const requested = align?.[index];
    return {
      label: columns[index] ?? "",
      alignment: requested === "start" || requested === "end" ? requested : compact ? "end" : "start",
      compact: compact || undefined,
      emphasized: index === emphasis || undefined,
    };
  });
  return (
    <OverflowX className="pero-page-table-wrap" role="region" label="Table">
      <table className="pero-page-table" data-wide={count >= 5 || undefined}>
        <thead><tr>{headers.map(({ label, alignment, emphasized }, index) =>
          <th key={index} scope="col" data-align={alignment} data-emphasis={emphasized}>{label}</th>)}</tr></thead>
        <tbody>
          {rows.map((row, rowIndex) => (
            <tr key={rowIndex}>
              {headers.map(({ alignment, compact, emphasized }, index) => {
                const cell = row[index];
                const status = isStatusCell(cell);
                return <td key={index} data-align={alignment} data-compact={compact} data-emphasis={emphasized}
                  data-tone={status ? cell.tone : undefined}>{status ? cell.text : cell}</td>;
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </OverflowX>
  );
}

export type StatusTone = Tone | "accent" | "neutral";
export interface StatusProps { tone?: StatusTone; children: ReactNode }

function statusText(children: ReactNode): string {
  return Children.toArray(children).map(child => {
    if (typeof child === "string" || typeof child === "number" || typeof child === "bigint") return String(child);
    return isValidElement<{ children?: ReactNode }>(child) ? statusText(child.props.children) : "";
  }).join("");
}

export function Status({ children, tone = "neutral" }: StatusProps): JSX.Element {
  return <span className="pero-page-status" data-tone={tone} title={statusText(children).trim() || undefined}>
    <span className="pero-page-status-dot" aria-hidden="true" />
    <span className="pero-page-status-label">{children}</span>
  </span>;
}

export interface DividerProps {}
export function Divider(_: DividerProps): JSX.Element {
  return <hr className="pero-canvas-divider" />;
}

export interface QuoteProps { children?: ReactNode; cite?: string }
export function Quote({ children, cite }: QuoteProps): JSX.Element | null {
  if (Children.count(children) === 0) return null;
  return <blockquote className="pero-page-quote">{children}{cite && <footer><cite>{cite}</cite></footer>}</blockquote>;
}

export interface TableOfContentsItem { label: string; id?: string; depth?: number }
export interface TableOfContentsProps { items: readonly TableOfContentsItem[]; title?: string }
export function TableOfContents({ items, title = "On this page" }: TableOfContentsProps): JSX.Element | null {
  const anchorPrefix = useContext(PageAnchorPrefix);
  if (!items.length) return null;
  return (
    <nav aria-label={title} className="pero-page-flow" data-page-contents="">
      <strong>{title}</strong>
      <ol>{items.map(({ label, id, depth = 0 }, index) => {
        const autoId = id === undefined ? sectionAnchor(label, anchorPrefix) : undefined;
        const target = id ?? autoId;
        return (
          <li key={index} style={{ marginInlineStart: Math.max(0, depth) * 12 }}>
            {target ? <a className="pero-canvas-link" href={sectionFragment(target)} data-page-link={autoId}>{label}</a> : label}
          </li>
        );
      })}</ol>
    </nav>
  );
}
