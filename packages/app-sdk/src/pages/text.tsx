import { createContext, useContext, type CSSProperties, type ReactNode } from "react";

export type TextWeight = "normal" | "medium" | "semibold" | "bold";

export type TextProps = {
  children?: ReactNode;
  tone?: "primary" | "secondary" | "tertiary" | "quaternary";
  size?: "body" | "small";
  as?: "p" | "span";
  weight?: TextWeight;
  italic?: boolean;
  truncate?: boolean | "start" | "end";
  style?: CSSProperties;
};

export const InlineText = createContext(false);

export function Text({ children, tone = "primary", size = "body", as, weight = "normal",
  italic, truncate, style }: TextProps) {
  const nested = useContext(InlineText);
  const Element = as ?? (nested ? "span" : "p");
  const truncation = truncate === true ? "end" : truncate || undefined;

  return (
    <Element className="pero-canvas-text" data-tone={tone} data-size={size} data-weight={weight}
      data-italic={italic || undefined} data-truncate={truncation} style={style}>
      <InlineText.Provider value>
        {truncation === "start" ? <bdi>{children}</bdi> : children}
      </InlineText.Provider>
    </Element>
  );
}
