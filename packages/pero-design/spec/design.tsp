// Shared design contract for the web library and the GPUI theme.
// Source of truth for generated tokens. Do not copy these numbers by hand.
// Compile: npm run gen:design
import "@typespec/json-schema";

using JsonSchema;

@jsonSchema
@doc("One contract, two renderers. Color roles use the Pero DESIGN.md light and dark tables. Selection fill is accentSoft. Hairline is border.")
namespace Pero.Design;

model Space {
  space4: 4;
  space8: 8;
  space12: 12;
  space16: 16;
  space20: 20;
  space24: 24;
  iconGap: 6;
}

model TypePx {
  /** At larger UI sizes, titles and headings keep their default gap above body text. */
  title: 24;
  heading: 18;
  body: 14;
  /** Editor-style content titles use a compact scale, independent of page body. */
  tab: 13;
  caption: 12;
  label: 12;
  /** Group titles above a directory. Smaller than caption so it is not floored to 12. */
  eyebrow: 11;
}

model TypeWeight {
  title: "semibold";
  heading: "semibold";
  listTitle: "medium";
  body: "regular";
}

model Radii {
  /** Conversation bubbles and the resting single-line Composer. */
  bubble: 20;
  panel: 12;
  selection: 8;
  button: 6;
  kbd: 5;
  badge: 4;
  cell: 2;
}

/** ACP session Markdown, in em of the 14px chat body. Heading gaps are em of that heading. */
model ChatProse {
  /** 22px line on a 14px body. */
  bodyLine: "11/7";
  /** 10px between paragraphs. */
  paragraphGap: "5/7";
  /** 4px under a heading, before it collapses with the next block. */
  headingBottom: "1/5";
  /** Stacked headings keep the same top gap as a section heading. */
  headingFollow: "11/10";
  /** 16px around a rule. */
  ruleSpace: "8/7";
  quotePad: "9/10";
  quoteBorder: 2;
  /** 28px list indent. */
  listIndent: "2/1";
  tableScale: "1/1";
  /** 12.6px inline code. */
  inlineCode: "9/10";
  /** 12px fenced code. */
  codeSize: "6/7";
  /** Chat body is 14px; keep headings inside the 14/16/18 interface scale. */
  h1Scale: "9/7";
  h1Line: "71/50";
  h1Gap: "1/1";
  h2Scale: "8/7";
  h2Line: "71/50";
  h2Gap: "1/1";
  h3Scale: "1/1";
  h3Line: "71/50";
  h3Gap: "1/1";
  h4Scale: "1/1";
  h4Line: "71/50";
  h4Gap: "1/1";
  h5Scale: "1/1";
  h5Line: "71/50";
  h5Gap: "1/1";
  h6Scale: "1/1";
  h6Line: "71/50";
  h6Gap: "1/1";
}

/** Neutral persistent navigation fill; keyboard focus stays independent. */
model NavigationStyle { selectedOpacity: 0.1; }

/** Dims the background of a modal in both the App and its workspace. */
model ModalStyle { backdropOpacity: 0.33; }

/** A surface that changes form settles on a damped spring with a slight overshoot. Reduced motion skips it. */
model MotionStyle { surfaceMs: 360; springDamping: 0.75; }

model Metrics {
  /** Window controls and content tabs share one bar, without a repeated page title. */
  windowTitlebar: 42;
  sidebarPadding: 10;
  sidebarGroupGap: 16;
  contentTab: 30;
  contentTabIcon: 14;
  contentTabClose: 24;
  sidebarNavRow: 32;
  /** Compact conversation navigation; grows with UI typography. */
  sessionRow: 28;
  sessionStatus: 14;
  /** Account and choice menus use the same row box as sidebar navigation. */
  menuRow: 32;
  subRow: 26;
  leadBox: 18;
  subIndent: 12;
  libraryHeader: 64;
  actionButtonHeight: 24;
  actionButtonPadding: 12;
  ghostIconButton: 28;
  searchFieldHeight: 24;
  readerMaxWidth: 720;
  /** Centered conversation composer and ACP session stream. Width is the minimum of this value and the pane minus its horizontal inset. */
  composerMax: 800;
  sidebarWidth: 224;
  listColumn: 336;
}

/** Page is canvas (`bg`). */
model PageColor { light: "#F7F9FC"; dark: "#0B1420"; }
/** Sidebar is `surface-muted`. */
model SidebarColor { light: "#EEF3F8"; dark: "#192A3B"; }
/** List is the sidebar surface mixed 18% toward white, pinned so both renderers share one hex. */
model ListColor { light: "#F1F5F9"; dark: "#3D4C5B"; }
/** Reading is `surface` (white in light, surface in dark). */
model ReadingColor { light: "#FFFFFF"; dark: "#121F2E"; }
model TextColor { light: "#172536"; dark: "#EAF1F8"; }
model TextMutedColor { light: "#4A5C6E"; dark: "#ACBBCB"; }
model ActionColor { light: "#007F86"; dark: "#55D5DD"; }
model ActionHoverColor { light: "#00666D"; dark: "#82E5EA"; }
model OnActionColor { light: "#FFFFFF"; dark: "#0B1420"; }
model AccentSoftColor { light: "#E7F3F5"; dark: "#12363E"; }
model BorderColor { light: "#C5D3E0"; dark: "#34485D"; }
/** Danger is the theme `error` role. */
model DangerColor { light: "#B54445"; dark: "#F1A4A4"; }
model FocusColor { light: "#007F86"; dark: "#55D5DD"; }

// Selection fill is AccentSoftColor. Hairline is BorderColor.
alias SelectionFill = AccentSoftColor;
alias Hairline = BorderColor;

@doc("Nav row. `actions` is not used; count is the trailing slot.")
model SidebarRow {
  label: string;
  caption?: string;
  count?: string;
  active: boolean;
  level: "nav" | "sub";
}

@doc("`actions` is a slot role, not a framework element type.")
model LibraryHeader {
  title: string;
  subtitle?: string;
  actions: "actions";
}

model ListRow {
  title: string;
  caption?: string;
  count?: string;
  active: boolean;
  actions: "actions";
}

model ReaderFrame {
  title: string;
  subtitle?: string;
}

model Badge { label: string; }
model OutlineBadge { label: string; }

// Empty states and action buttons are SDK controls (`EmptyState`, `Button`), not chrome models.

model SettingsGroup { label?: string; }

@doc("`actions` is the trailing control slot.")
model SettingsRow {
  label: string;
  caption?: string;
  actions: "actions";
}

model SearchField { placeholder?: string; }

/** Slots contain controls; dragging and platform window controls belong to the host. */
model WindowTitlebar { leading: "slot"; tabs?: "slot"; actions: "slot"; }
model Sidebar { label: string; collapsed: boolean; }
/** Spacing groups navigation; a visible label is optional, never repeated by every row. */
model SidebarGroup { label?: string; }

/** Presentation only. Each host owns activation, ordering, close confirmation and persistence. */
model ContentTab { label: string; active: boolean; pinned: boolean; preview: boolean; dirty: boolean; }
/** A content toolbar has no mandatory title: the workspace tab already names the App. */
model AppBar { title?: string; tools?: "slot"; actions?: "slot"; }
model IconButton { label: string; disabled: boolean; }
model Select { label: string; disabled: boolean; }
model DropdownMenu { label: string; }
model FilePicker { label: string; disabled: boolean; busy: boolean; }
