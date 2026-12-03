import { Children, type JSX, type ReactNode } from "react";
import katex from "katex";
import { OverflowX } from "./overflow-x.js";

export interface EquationProps {
  label?: string;
  /** LaTeX body, without math delimiters. Takes precedence over JSX children. */
  latex?: string;
  inline?: boolean;
  children?: ReactNode;
}

export function Equation({ label, latex, inline, children }: EquationProps): JSX.Element | null {
  if (latex !== undefined) {
    if (!latex.trim()) return null;
    const math = { __html: katex.renderToString(latex, {
      displayMode: !inline,
      output: "mathml",
      trust: false,
      throwOnError: false,
      strict: "error",
      maxExpand: 1000,
      maxSize: 20,
    }) };
    return inline ? <span className="pero-page-math" role={label ? "math" : undefined} aria-label={label} dangerouslySetInnerHTML={math} />
      : <figure className="pero-page-math-display">
          <OverflowX label={label ?? latex}>
            <div className="pero-page-math-body" dangerouslySetInnerHTML={math} />
          </OverflowX>
        </figure>;
  }
  if (Children.count(children) === 0) return null;
  return <figure className="pero-page-equation" aria-label={label}>{children}</figure>;
}

export interface FracProps { num: ReactNode; den: ReactNode }
export function Frac({ num, den }: FracProps): JSX.Element {
  return <span className="pero-page-fraction"><span>{num}</span><span>{den}</span></span>;
}

export interface PowProps { base: ReactNode; exp: ReactNode }
export function Pow({ base, exp }: PowProps): JSX.Element {
  return <span>{base}<sup>{exp}</sup></span>;
}

export interface ParenProps { open?: string; close?: string; children?: ReactNode }
export function Paren({ open = "(", close = ")", children }: ParenProps): JSX.Element {
  return <span>{open}{children}{close}</span>;
}

export interface SqrtProps { children?: ReactNode }
export function Sqrt({ children }: SqrtProps): JSX.Element {
  return <span className="pero-page-radical">√<span>{children}</span></span>;
}

export interface SumProps { from?: ReactNode; to?: ReactNode; sign?: string }
export function Sum({ from, to, sign = "∑" }: SumProps): JSX.Element {
  return <span className="pero-page-sum"><small>{to}</small><span>{sign}</span><small>{from}</small></span>;
}
