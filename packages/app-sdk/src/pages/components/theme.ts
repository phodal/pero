import { useContext } from "react";
import { PageChartPaletteContext, pageChartPalette } from "../chart-colors.js";
import { useHostTheme } from "../host.js";
import type { Color } from "../colors.js";

export interface PageTextStyle {
  readonly fontSize: string;
  readonly lineHeight: string;
  readonly letterSpacing: string;
  readonly fontVariationSettings?: string;
}

export interface PagePalette {
  readonly bg: Readonly<Record<"base" | "subtle" | "elevated", string>>;
  readonly text: Readonly<Record<
    "primary" | "secondary" | "tertiary" | "onColor" | "onPrimary" | "accent" | "success" |
    "warning" | "danger" | "accentDeep" | "successDeep" | "warningDeep" | "dangerDeep", string>>;
  readonly fill: Readonly<Record<
    "primary" | "primaryHover" | "secondary" | "secondaryHover" | "hover" | "pressed" |
    "accent" | "controlChecked" | "accentSubtle" | "successSubtle" | "warningSubtle" | "dangerSubtle", string>>;
  readonly border: Readonly<Record<"subtle" | "weak" | "default" | "strong" | "focus", string>>;
}

export interface PageDataViz {
  readonly categorical: readonly string[];
  readonly other: string;
  readonly negative: string;
  readonly singleSeriesRest: string;
  readonly areaAlpha: string;
  readonly bandAlpha: string;
  readonly blueTint: string;
  readonly blue5: string;
  readonly sequential: readonly string[];
  readonly diverging: readonly string[];
}

export type PageWeightScale = { readonly regular: 400 | 425; readonly medium: 500; readonly semibold: 600 };

export type PageCategory = Color;
export interface PageDiffTones {
  readonly insertedLine: string;
  readonly removedLine: string;
  readonly added: string;
  readonly removed: string;
}

export interface PageTheme extends PagePalette {
  readonly kind: "light" | "dark";
  readonly diff: PageDiffTones;
  readonly category: Readonly<Record<PageCategory, string>>;
  readonly font: Readonly<Record<"family" | "mono", string>> & Readonly<Record<
    "heading1" | "heading2" | "heading3" | "body1" | "subtext" | "table" |
    "metric" | "body2" | "label" | "caption" | "code", PageTextStyle>>;
  readonly weight: PageWeightScale;
  readonly radius: { readonly sm: 4; readonly md: 8; readonly lg: 12; readonly xl: 16; readonly full: 9999 };
  readonly motion: { readonly hover: string; readonly easing: string };
  readonly dataviz: PageDataViz;
  readonly chart: readonly [string, string, string, string];
}

const textStyle = (fontSize: string, lineHeight: string): PageTextStyle => ({ fontSize, lineHeight, letterSpacing: "normal" });
const body = textStyle("14px", "20px");
const small = textStyle("12px", "16px");
const fonts = {
  family: "system-ui, sans-serif", mono: "ui-monospace, monospace",
  heading1: textStyle("28px", "34px"), heading2: textStyle("17px", "24px"), heading3: textStyle("15px", "22px"),
  body1: body, subtext: small, table: body, metric: textStyle("24px", "30px"),
  body2: body, label: small, caption: small, code: small,
};

export function usePageTheme(): PageTheme {
  const { kind, bg, text, fill, stroke, diff, category, accent, chart } = useHostTheme();
  const seriesColors = pageChartPalette(category, useContext(PageChartPaletteContext));
  const { blue, lightBlue, indigo, lightIndigo, neutralLine, green, deepOrange } = chart.palette;
  return {
    kind: kind === "dark" ? "dark" : "light",
    category,
    diff: {
      insertedLine: diff.insertedLine, removedLine: diff.removedLine,
      added: diff.stripAdded, removed: diff.stripRemoved,
    },
    bg: { base: bg.editor, subtle: bg.chrome, elevated: bg.elevated },
    text: {
      primary: text.primary, secondary: text.secondary, tertiary: text.tertiary,
      onColor: text.onAccent, onPrimary: text.onAccent, accent: text.link, success: diff.stripAdded,
      warning: category.yellow, danger: diff.stripRemoved, accentDeep: text.link, successDeep: diff.stripAdded,
      warningDeep: category.yellow, dangerDeep: diff.stripRemoved,
    },
    fill: {
      primary: accent.control, primaryHover: accent.controlHover, secondary: fill.secondary, secondaryHover: fill.primary,
      hover: fill.tertiary, pressed: fill.secondary, accent: accent.primary, controlChecked: accent.control,
      accentSubtle: fill.quaternary, successSubtle: diff.insertedLine, warningSubtle: fill.secondary, dangerSubtle: diff.removedLine,
    },
    border: { subtle: stroke.tertiary, weak: stroke.secondary, default: stroke.secondary, strong: stroke.primary, focus: stroke.focused },
    font: fonts,
    weight: { regular: 400, medium: 500, semibold: 600 },
    radius: { sm: 4, md: 8, lg: 12, xl: 16, full: 9999 },
    motion: { hover: "120ms", easing: "ease-out" },
    dataviz: {
      categorical: seriesColors, other: neutralLine, negative: diff.stripRemoved, singleSeriesRest: neutralLine,
      areaAlpha: "20%", bandAlpha: "12%", blueTint: lightBlue, blue5: blue,
      sequential: [lightIndigo, lightBlue, blue, indigo], diverging: [deepOrange, neutralLine, green],
    },
    chart: [blue, indigo, green, deepOrange],
  };
}
