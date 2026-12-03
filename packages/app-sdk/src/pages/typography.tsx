import type { CSSProperties, ReactNode } from "react";
import { InlineText } from "./text.js";

type TextContentProps = { children?: ReactNode; style?: CSSProperties };

export type H1Props = TextContentProps;
export type H2Props = TextContentProps;
export type H3Props = TextContentProps;
export type CodeProps = TextContentProps;
export type LinkProps = TextContentProps & { href: string };

function Heading({ as: Element, children, style }: TextContentProps & { as: "h1" | "h2" | "h3" }) {
  return <Element className="pero-canvas-heading" style={style}><InlineText.Provider value>{children}</InlineText.Provider></Element>;
}

export function H1({ children, style }: H1Props) {
  return <Heading as="h1" style={style}>{children}</Heading>;
}

export function H2({ children, style }: H2Props) {
  return <Heading as="h2" style={style}>{children}</Heading>;
}

export function H3({ children, style }: H3Props) {
  return <Heading as="h3" style={style}>{children}</Heading>;
}

export function Code({ children, style }: CodeProps) {
  return <code className="pero-canvas-code" style={style}>{children}</code>;
}

export function Link({ children, href, style }: LinkProps) {
  return <a className="pero-canvas-link" href={href} target="_blank" rel="noopener noreferrer" style={style}>{children}</a>;
}
