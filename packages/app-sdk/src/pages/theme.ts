import type { CSSProperties } from "react";
import { categoryPaletteDark, categoryPaletteLight, type CategoryPalette } from "./colors.js";

export interface CanvasPalette {
  readonly foreground: string;
  readonly foregroundSecondary: string;
  readonly foregroundTertiary: string;
  readonly foregroundQuaternary: string;
  readonly editor: string;
  readonly chrome: string;
  readonly sidebar: string;
  readonly elevated: string;
  readonly fillPrimary: string;
  readonly fillSecondary: string;
  readonly fillTertiary: string;
  readonly fillQuaternary: string;
  readonly strokePrimary: string;
  readonly strokeSecondary: string;
  readonly strokeTertiary: string;
  readonly strokeFocused: string;
  readonly accent: string;
  readonly buttonBackground: string;
  readonly buttonForeground: string;
  readonly buttonHoverBackground: string;
  readonly link: string;
  readonly diffInsertedLine: string;
  readonly diffRemovedLine: string;
  readonly diffStripAdded: string;
  readonly diffStripRemoved: string;
}

export interface CanvasTokens {
  bg: { editor: string; chrome: string; elevated: string };
  text: { primary: string; secondary: string; tertiary: string; quaternary: string; link: string; onAccent: string };
  stroke: { primary: string; secondary: string; tertiary: string; focused: string };
  fill: { primary: string; secondary: string; tertiary: string; quaternary: string };
  accent: { primary: string; control: string; controlHover: string };
  diff: { insertedLine: string; removedLine: string; stripAdded: string; stripRemoved: string };
  category: CategoryPalette;
}

export const canvasPaletteLight: CanvasPalette = Object.freeze({
  foreground: "#20242a", foregroundSecondary: "#515861", foregroundTertiary: "#65707c", foregroundQuaternary: "#6c737e",
  editor: "#fcfcfd", chrome: "#f5f6f8", sidebar: "#f6f7f9", elevated: "#ffffff",
  fillPrimary: "#dfe4eb", fillSecondary: "#e4e8ee", fillTertiary: "#eef0f3", fillQuaternary: "#f4f6f8",
  strokePrimary: "#b0bac5", strokeSecondary: "#cbd1d8", strokeTertiary: "#dcdfe4", strokeFocused: "#2167b8",
  accent: "#2167b8", buttonBackground: "#2167b8", buttonForeground: "#ffffff", buttonHoverBackground: "#185997",
  link: "#2167b8", diffInsertedLine: "#e6f4eb", diffRemovedLine: "#faebee",
  diffStripAdded: "#228453", diffStripRemoved: "#b8425c",
});

export const canvasPaletteDark: CanvasPalette = Object.freeze({
  foreground: "#ecedf0", foregroundSecondary: "#b8bdc5", foregroundTertiary: "#a0a8b2", foregroundQuaternary: "#8d97a4",
  editor: "#20242a", chrome: "#252930", sidebar: "#252a30", elevated: "#292f37",
  fillPrimary: "#404952", fillSecondary: "#343c48", fillTertiary: "#2a3038", fillQuaternary: "#252b33",
  strokePrimary: "#697480", strokeSecondary: "#535b67", strokeTertiary: "#3a4049", strokeFocused: "#82b7ff",
  accent: "#82b7ff", buttonBackground: "#2167b8", buttonForeground: "#ffffff", buttonHoverBackground: "#185997",
  link: "#82b7ff", diffInsertedLine: "#294036", diffRemovedLine: "#462e38",
  diffStripAdded: "#8ad7ac", diffStripRemoved: "#fb96ab",
});

function tokenize(palette: CanvasPalette, category: CategoryPalette): CanvasTokens {
  return {
    bg: { editor: palette.editor, chrome: palette.chrome, elevated: palette.elevated },
    text: {
      primary: palette.foreground, secondary: palette.foregroundSecondary, tertiary: palette.foregroundTertiary,
      quaternary: palette.foregroundQuaternary, link: palette.link, onAccent: palette.buttonForeground,
    },
    stroke: {
      primary: palette.strokePrimary, secondary: palette.strokeSecondary, tertiary: palette.strokeTertiary, focused: palette.strokeFocused,
    },
    fill: {
      primary: palette.fillPrimary, secondary: palette.fillSecondary, tertiary: palette.fillTertiary, quaternary: palette.fillQuaternary,
    },
    accent: { primary: palette.accent, control: palette.buttonBackground, controlHover: palette.buttonHoverBackground },
    diff: {
      insertedLine: palette.diffInsertedLine, removedLine: palette.diffRemovedLine,
      stripAdded: palette.diffStripAdded, stripRemoved: palette.diffStripRemoved,
    },
    category,
  };
}

export const canvasTokensLight: CanvasTokens = tokenize(canvasPaletteLight, categoryPaletteLight);
export const canvasTokens: CanvasTokens = tokenize(canvasPaletteDark, categoryPaletteDark);

const chartPalette = {
  green: "#52a788", darkGreen: "#278054", lightGreen: "#70b798", mintGreen: "#9bd2bb",
  blue: "#3276b3", lightBlue: "#77b0d9", indigo: "#5b70bf", lightIndigo: "#9eabe1",
  purple: "#785cbc", lightPurple: "#b69ddf", warmPink: "#b24b82", lightPink: "#de9dc1",
  brightOrange: "#e29249", deepOrange: "#b75029", goldenYellow: "#c59743", darkAmber: "#ba6a41",
  warmPeach: "#e2ab8c", vibrantTeal: "#429a9c", muted: "#8c89a0", neutralLine: "#a0a8b2",
} as const;

export type ChartPalette = { readonly [Name in keyof typeof chartPalette]: string };

type TypographyFace = { readonly fontSize: string; readonly lineHeight: string; readonly fontWeight: number };
const typographyFaces = ["h1", "h2", "h3", "body", "small"] as const;
type CanvasTypography = Record<(typeof typographyFaces)[number], TypographyFace> & { readonly fontFamily: string };
type CanvasRadius = Readonly<Record<"none" | "xs" | "sm" | "md" | "lg" | "xl" | "full", number>>;

export interface CanvasHostTheme extends CanvasTokens {
  readonly kind: string;
  readonly tokens: CanvasTokens;
  readonly palette: CanvasPalette;
  readonly radius: CanvasRadius;
  readonly typography: CanvasTypography;
  readonly chart: { readonly palette: ChartPalette; readonly sequence: readonly string[] };
}

export interface CanvasThemeOptions {
  kind?: string;
  primary?: string;
  editorBackground?: string;
  editorForeground?: string;
}

const peroPaletteRoles: Record<keyof CanvasPalette, string> = {
  foreground: "text", foregroundSecondary: "text-secondary", foregroundTertiary: "text-muted",
  foregroundQuaternary: "text-muted", editor: "surface", chrome: "page", sidebar: "nav", elevated: "surface-raised",
  fillPrimary: "selection-bg", fillSecondary: "active", fillTertiary: "surface-muted", fillQuaternary: "page",
  strokePrimary: "border-control", strokeSecondary: "border-control", strokeTertiary: "border-subtle", strokeFocused: "focus",
  accent: "accent", buttonBackground: "primary", buttonForeground: "on-primary", buttonHoverBackground: "primary-hover",
  link: "link", diffInsertedLine: "success-surface", diffRemovedLine: "danger-surface", diffStripAdded: "success", diffStripRemoved: "danger",
};

const typography = {
  fontFamily: "var(--pero-font-family-sans, system-ui, sans-serif)",
  h1: { fontSize: "var(--pero-font-title, 24px)", lineHeight: "30px", fontWeight: 590 },
  h2: { fontSize: "var(--pero-font-heading, 18px)", lineHeight: "24px", fontWeight: 590 },
  h3: { fontSize: "var(--pero-font-heading, 16px)", lineHeight: "22px", fontWeight: 590 },
  body: { fontSize: "var(--pero-font-body, 14px)", lineHeight: "20px", fontWeight: 400 },
  small: { fontSize: "var(--pero-font-caption, 12px)", lineHeight: "16px", fontWeight: 400 },
} satisfies CanvasTypography;
const radius = { none: 0, xs: 2, sm: 4, md: 6, lg: 8, xl: 12, full: 9999 } satisfies CanvasRadius;
const chart = { palette: chartPalette, sequence: Object.values(chartPalette) };

function hexColor(input?: string) {
  if (!input) return undefined;
  const body = input.trim().match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/i)?.[1];
  if (!body) return undefined;
  return "#" + (body.length === 3 ? Array.from(body, digit => digit + digit).join("") : body);
}

function contrastingInk(color: string) {
  const srgb = [1, 3, 5].map(start => parseInt(color.slice(start, start + 2), 16) / 255)
    .map(channel => channel <= .04045 ? channel / 12.92 : ((channel + .055) / 1.055) ** 2.4);
  const luminance = srgb[0] * .2126 + srgb[1] * .7152 + srgb[2] * .0722;
  return luminance > .179 ? "#15181c" : "#ffffff";
}

function surfaceColors(editor: string, foreground: string) {
  const blend = (weight: number) => `color-mix(in srgb, ${editor}, ${foreground} ${weight}%)`;
  return {
    chrome: blend(4),
    sidebar: blend(5),
    elevated: blend(4),
    fillPrimary: blend(20),
    fillSecondary: blend(14),
    fillTertiary: blend(8),
    fillQuaternary: blend(6),
    strokePrimary: blend(20),
    strokeSecondary: blend(12),
    strokeTertiary: blend(8),
  };
}

export function createCanvasTheme({ kind = "light", primary, editorBackground, editorForeground }: CanvasThemeOptions = {}): CanvasHostTheme {
  const light = kind === "light" || kind === "hc-light";
  const fallback = light ? canvasPaletteLight : canvasPaletteDark;
  const base = { ...fallback };
  for (const role of Object.keys(peroPaletteRoles) as (keyof CanvasPalette)[]) {
    base[role] = `var(--pero-${peroPaletteRoles[role]}, ${fallback[role]})`;
  }
  const accent = hexColor(primary);
  const editor = hexColor(editorBackground);
  const foreground = hexColor(editorForeground) ?? base.foreground;
  const palette: CanvasPalette = {
    ...base,
    ...(editor ? surfaceColors(editor, foreground) : {}),
    editor: editor ?? base.editor,
    foreground,
    ...(accent ? {
      accent,
      buttonBackground: accent,
      buttonForeground: contrastingInk(accent),
      buttonHoverBackground: `color-mix(in srgb, ${accent} 90%, ${light ? "#20242a" : "#fff"})`,
      strokeFocused: accent,
      link: accent,
    } : {}),
  };
  const tokens = tokenize(palette, light ? categoryPaletteLight : categoryPaletteDark);
  return { ...tokens, kind, tokens, palette, radius, typography, chart };
}

export function canvasCssVariables(theme: CanvasHostTheme): CSSProperties {
  const light = theme.kind === "light" || theme.kind === "hc-light";
  return {
    "--canvas-surface": theme.bg.editor,
    "--canvas-chrome": theme.bg.chrome,
    "--canvas-elevated": theme.bg.elevated,
    "--canvas-ink": theme.text.primary,
    "--canvas-muted": theme.text.secondary,
    "--canvas-subtle": theme.text.tertiary,
    "--canvas-quiet": theme.text.quaternary,
    "--canvas-link": theme.text.link,
    "--canvas-line": theme.stroke.tertiary,
    "--canvas-strong-line": theme.stroke.primary,
    "--canvas-control-line": theme.stroke.secondary,
    "--canvas-focus": theme.stroke.focused,
    "--canvas-fill": theme.fill.tertiary,
    "--canvas-fill-subtle": theme.fill.quaternary,
    "--canvas-fill-hover": theme.fill.secondary,
    "--canvas-fill-strong": theme.fill.primary,
    "--canvas-accent": theme.accent.control,
    "--canvas-accent-hover": theme.accent.controlHover,
    "--canvas-on-accent": theme.text.onAccent,
    "--canvas-success": theme.diff.stripAdded,
    "--canvas-danger": theme.diff.stripRemoved,
    "--canvas-info": light ? "var(--pero-info, #397caf)" : "var(--pero-info, #95c4e8)",
    "--canvas-warning": light ? "var(--pero-warning, #9d610e)" : "var(--pero-warning, #f0c17d)",
    "--canvas-neutral": theme.text.tertiary,
    "--canvas-diff-added": theme.diff.insertedLine,
    "--canvas-diff-removed": theme.diff.removedLine,
    "--canvas-font": theme.typography.fontFamily,
    "--canvas-text-family": theme.typography.fontFamily,
    ...Object.fromEntries(typographyFaces.flatMap(face => {
      const { fontSize, lineHeight, fontWeight } = theme.typography[face];
      return [
        [`--canvas-${face}-size`, fontSize],
        [`--canvas-${face}-leading`, lineHeight],
        [`--canvas-${face}-weight`, fontWeight],
      ];
    })),
    ...Object.fromEntries(Object.entries(theme.category).map(([color, value]) => ["--canvas-category-" + color, value])),
    colorScheme: light ? "light" : "dark",
  } as CSSProperties;
}
