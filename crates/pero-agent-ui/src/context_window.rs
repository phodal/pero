//! Context Window — what fills the model context, as a field of cells.
//!
//! Gallery clicks (via `cx.listener`) mutate **`Gallery::context_window`**:
//! - `hover` — part highlighted from the cell grid or part rows (cleared on leave)
//! - `files_open` — expand/collapse the Files attachment list
//! - `removed` — file rows removed with the × control
//! - `remove_anim` — short leave animation before a file id lands in `removed`
//! - `compacting` / `compact_ms` — conversation compaction in progress (~1.3s)
//! - `compacted` — Conversation row shows Compacted; `chat_tokens` holds the reduced count
//! - `saved_tokens` / `saved_ms` — footer “Saved N tokens” toast after compaction
//! - `demo_paused` — any pointer interaction stops the scripted demo
//! - `demo_ms` / `demo_step` — auto-demo timeline (gallery calls `tick` every 50ms)
//! - `reset_gen` — “New chat” resets removable state and bumps this counter
//! - `shown_*` — eased display values for the headline figures (640ms ease-out)

use std::collections::HashSet;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;

const LIMIT: u32 = 200_000;
const CELLS: usize = 216;
const COLS: usize = 36;
const MODEL: &str = "claude-sonnet-5-5";

struct Item {
    id: &'static str,
    label: &'static str,
    tokens: u32,
}

struct Part {
    id: &'static str,
    label: &'static str,
    tokens: u32,
    locked: bool,
    compact: Option<f32>,
    items: Option<&'static [Item]>,
}

const PARTS: [Part; 5] = [
    Part {
        id: "system",
        label: "System prompt",
        tokens: 4_200,
        locked: true,
        compact: None,
        items: None,
    },
    Part {
        id: "tools",
        label: "Tools",
        tokens: 12_800,
        locked: false,
        compact: None,
        items: None,
    },
    Part {
        id: "files",
        label: "Files",
        tokens: 0,
        locked: false,
        compact: None,
        items: Some(&[
            Item {
                id: "schema",
                label: "schema.prisma",
                tokens: 9_400,
            },
            Item {
                id: "billing",
                label: "billing.ts",
                tokens: 21_300,
            },
            Item {
                id: "notes",
                label: "meeting-notes.md",
                tokens: 15_400,
            },
        ]),
    },
    Part {
        id: "chat",
        label: "Conversation",
        tokens: 108_600,
        locked: false,
        compact: Some(0.28),
        items: None,
    },
    Part {
        id: "memory",
        label: "Memory",
        tokens: 3_900,
        locked: false,
        compact: None,
        items: None,
    },
];

const CHAT_FULL: u32 = 108_600;

/// Scripted demo delays in milliseconds (see affectUI `demo*.js`).
const DEMO_WAIT: [u32; 5] = [3_200, 1_300, 1_500, 4_200, 1_600];

pub(super) struct ContextWindowState {
    pub hover: Option<&'static str>,
    pub files_open: bool,
    pub removed: HashSet<&'static str>,
    pub remove_anim: Option<(&'static str, u32)>,
    pub compacting: Option<&'static str>,
    pub compact_ms: u32,
    pub compacted: bool,
    pub chat_tokens: u32,
    pub saved_tokens: Option<u32>,
    pub saved_ms: u32,
    pub demo_paused: bool,
    pub demo_ms: u32,
    pub demo_step: u8,
    pub reset_gen: u32,
    shown_used: f32,
    shown_figure: f32,
    shown_parts: [f32; 5],
    lerp_from: f32,
    lerp_figure: f32,
    lerp_parts: [f32; 5],
    lerp_ms: u32,
}

impl ContextWindowState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            hover: None,
            files_open: false,
            removed: HashSet::new(),
            remove_anim: None,
            compacting: None,
            compact_ms: 0,
            compacted: false,
            chat_tokens: CHAT_FULL,
            saved_tokens: None,
            saved_ms: 0,
            demo_paused: false,
            demo_ms: 0,
            demo_step: 0,
            reset_gen: 0,
            shown_used: 0.,
            shown_figure: 0.,
            shown_parts: [0.; 5],
            lerp_from: 0.,
            lerp_figure: 0.,
            lerp_parts: [0.; 5],
            lerp_ms: 0,
        };
        let used = target_used(&state);
        let part_vals = part_token_targets(&state);
        state.shown_used = used as f32;
        state.shown_figure = used as f32;
        state.lerp_from = used as f32;
        state.lerp_figure = used as f32;
        for (i, v) in part_vals.iter().enumerate() {
            state.shown_parts[i] = *v as f32;
            state.lerp_parts[i] = *v as f32;
        }
        state
    }

    pub(super) fn tick(&mut self) {
        const TICK: u32 = 50;
        const LERP_MS: u32 = 640;

        if let Some((id, left)) = self.remove_anim {
            if left <= TICK {
                self.removed.insert(id);
                self.remove_anim = None;
            } else {
                self.remove_anim = Some((id, left - TICK));
            }
        }

        if self.compacting.is_some() {
            self.compact_ms = self.compact_ms.saturating_add(TICK);
            if self.compact_ms >= 1_300 {
                let before = part_tokens_for(self, "chat");
                let ratio = PARTS[3].compact.unwrap_or(0.3);
                self.chat_tokens = ((CHAT_FULL as f32) * ratio).round() as u32;
                self.compacted = true;
                self.compacting = None;
                self.compact_ms = 0;
                let after = part_tokens_for(self, "chat");
                if after < before {
                    self.saved_tokens = Some(before - after);
                    self.saved_ms = 3_200;
                }
                self.snap_lerp();
            }
        }

        if self.saved_ms > 0 {
            self.saved_ms = self.saved_ms.saturating_sub(TICK);
            if self.saved_ms == 0 {
                self.saved_tokens = None;
            }
        }

        if self.lerp_ms < LERP_MS {
            self.lerp_ms += TICK;
            let t = (self.lerp_ms as f32 / LERP_MS as f32).min(1.);
            let e = ease_out_quart(t);
            self.shown_used = self.lerp_from + (target_used(self) as f32 - self.lerp_from) * e;
            let tgt_fig = self
                .hover
                .map(|_| target_used(self))
                .unwrap_or(target_used(self)) as f32;
            self.shown_figure = self.lerp_figure + (tgt_fig - self.lerp_figure) * e;
            let targets = part_token_targets(self);
            for i in 0..5 {
                self.shown_parts[i] =
                    self.lerp_parts[i] + (targets[i] as f32 - self.lerp_parts[i]) * e;
            }
        }

        if !self.demo_paused && self.demo_step < DEMO_WAIT.len() as u8 {
            self.demo_ms += TICK;
            if self.demo_ms >= DEMO_WAIT[self.demo_step as usize] {
                self.demo_ms = 0;
                match self.demo_step {
                    0 => self.files_open = true,
                    1 => self.begin_remove("schema"),
                    2 => self.begin_compact(),
                    3 => self.files_open = false,
                    4 => self.reset_chat(),
                    _ => {}
                }
                self.demo_step += 1;
            }
        }
    }

    fn begin_remove(&mut self, id: &'static str) {
        if self.removed.contains(id) {
            return;
        }
        self.remove_anim = Some((id, 240));
        self.snap_lerp();
    }

    fn begin_compact(&mut self) {
        if self.compacting.is_some() || self.compacted {
            return;
        }
        self.compacting = Some("chat");
        self.compact_ms = 0;
    }

    fn reset_chat(&mut self) {
        self.reset_gen = self.reset_gen.wrapping_add(1);
        self.hover = None;
        self.files_open = false;
        self.removed.clear();
        self.remove_anim = None;
        self.compacting = None;
        self.compact_ms = 0;
        self.compacted = false;
        self.chat_tokens = CHAT_FULL;
        self.saved_tokens = None;
        self.saved_ms = 0;
        self.demo_step = 0;
        self.demo_ms = 0;
        self.snap_lerp();
    }

    pub(super) fn snap_lerp(&mut self) {
        self.lerp_from = self.shown_used;
        self.lerp_figure = self.shown_figure;
        self.lerp_parts = self.shown_parts;
        self.lerp_ms = 0;
    }
}

fn ease_out_quart(t: f32) -> f32 {
    1. - (1. - t).powi(4)
}

fn target_used(state: &ContextWindowState) -> u32 {
    (0..PARTS.len())
        .map(|i| effective_part_tokens(state, i))
        .sum()
}

fn part_token_targets(state: &ContextWindowState) -> [u32; 5] {
    let mut out = [0u32; 5];
    for i in 0..PARTS.len() {
        out[i] = effective_part_tokens(state, i);
    }
    out
}

fn part_tokens_for(state: &ContextWindowState, id: &str) -> u32 {
    let idx = PARTS.iter().position(|p| p.id == id).unwrap_or(0);
    effective_part_tokens(state, idx)
}

fn effective_part_tokens(state: &ContextWindowState, index: usize) -> u32 {
    let part = &PARTS[index];
    if part.id == "chat" {
        return if state.compacted || state.compacting == Some("chat") {
            if state.compacted {
                state.chat_tokens
            } else {
                CHAT_FULL
            }
        } else {
            state.chat_tokens
        };
    }
    if let Some(items) = part.items {
        return items
            .iter()
            .filter(|item| !state.removed.contains(item.id))
            .map(|item| item.tokens)
            .sum();
    }
    part.tokens
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn stroke_icon(d: &str, vb: f32, size: f32, stroke: f32, color: Hsla) -> AnyElement {
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vb} {vb}" fill="none" stroke="currentColor" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round"><path d="{d}"/></svg>"#
    );
    svg().data(data.as_bytes()).size(px(size)).flex_shrink_0().text_color(color).into_any_element()
}

fn clean_card_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
            .blur_radius(px(1.))
            .spread_radius(px(-1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
    ]
}

fn default_card_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
    ]
}

fn fmt_short(n: u32) -> String {
    let n = n as f64;
    let raw = if n >= 99_995_000_000. {
        format!("{:.1}B", n / 1e9)
    } else if n >= 999_950_000. {
        format!("{:.1}M", n / 1e6)
    } else if n >= 1_000. {
        format!("{:.1}K", n / 1e3)
    } else {
        format!("{}", n.round())
    };
    raw.replace(".0K", "K")
        .replace(".0M", "M")
        .replace(".0B", "B")
}

fn level(used: u32) -> &'static str {
    let p = used as f64 / LIMIT as f64;
    if p >= 0.95 {
        "full"
    } else if p >= 0.8 {
        "warn"
    } else {
        "ok"
    }
}

fn part_colors(clean: bool) -> [u32; 6] {
    if clean {
        [
            0x0060e2c3, 0x0060e280, 0x0060e242, 0xa651f0cc, 0x5fc88ab8, 0xe8b000cc,
        ]
    } else {
        [
            0x26262bff, 0x8d8d95ff, 0xc4c4caff, 0x4fb0feff, 0xa9d9ffff, 0x5f5f66ff,
        ]
    }
}

fn cell_assignments(state: &ContextWindowState) -> Vec<Option<usize>> {
    let per_cell = LIMIT as f64 / CELLS as f64;
    let mut grid = vec![None; CELLS];
    let mut cursor = 0usize;
    let mut cumulative = 0.;
    for (index, part) in PARTS.iter().enumerate() {
        let tokens = effective_part_tokens(state, index) as f64;
        if tokens <= 0. {
            continue;
        }
        cumulative += tokens;
        let end = ((cumulative / per_cell).round() as usize)
            .max(if tokens > 0. { cursor + 1 } else { cursor })
            .min(CELLS);
        for slot in grid.iter_mut().take(end).skip(cursor) {
            *slot = Some(index);
        }
        cursor = end;
    }
    grid
}

pub(super) fn context_window_view(
    state: &ContextWindowState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = look == Look::Clean;
    let colors = part_colors(clean);
    let used = target_used(state);
    let hot = state.hover;
    let hot_index = hot.and_then(|id| PARTS.iter().position(|p| p.id == id));
    let assignments = cell_assignments(state);
    let pct = if LIMIT > 0 {
        (state.shown_used / LIMIT as f32 * 100.).round() as u32
    } else {
        0
    };
    let lv = level(used);

    let outer = if clean {
        div()
            .w(px(360.))
            .rounded(px(10.))
            .bg(hue(0xffffffff))
            .shadow(clean_card_shadow())
    } else {
        div()
            .w(px(360.))
            .p(px(4.))
            .rounded(px(20.))
            .bg(hue(0xf0f0f0ff))
    };

    let card = div()
        .when(!clean, |el| {
            el.rounded(px(16.))
                .bg(hue(0xffffffff))
                .shadow(default_card_shadow())
        })
        .px(px(if clean { 16. } else { 14. }))
        .pt(px(if clean { 14. } else { 12. }))
        .pb(px(8.))
        .child(head(clean))
        .child(figure(state, hot, lv, pct, clean))
        .child(field_grid(
            &assignments,
            colors,
            hot_index,
            state.compacting,
            clean,
            cx,
        ))
        .children(part_rows(state, colors, clean, cx));

    let outer = outer
        .id("context-window-root")
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(hue(if clean { 0x000000e0 } else { 0x404040ff }))
        .on_click(cx.listener(|this, _, _, cx| {
            this.context_window.demo_paused = true;
            cx.notify();
        }));
    let foot = footer(state, used, clean, cx);

    outer.child(card).child(foot).into_any_element()
}

fn head(clean: bool) -> impl IntoElement {
    let muted = hue(if clean { 0x0000009c } else { 0x8f8f8fff });
    let chip_bg = hue(if clean { 0x0000000f } else { 0xf4f4f5ff });
    let mut model = div()
        .h(px(20.))
        .max_w(relative(0.62))
        .pl(px(6.))
        .pr(px(if clean { 6. } else { 7. }))
        .rounded(px(5.))
        .bg(chip_bg)
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(11.))
        .line_height(px(20.))
        .text_color(muted)
        .child(div().size(px(12.)).bg(hue(0xd97757ff)))
        .child(div().text_ellipsis().line_height(px(20.)).child(MODEL));
    if clean {
        model = model.font_weight(FontWeight::MEDIUM);
    }
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .min_h(px(if clean { 20. } else { 22. }))
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(if clean { 0x000000ff } else { 0x404040ff }))
                .text_ellipsis()
                .child("Context window"),
        )
        .child(model)
}

fn figure(
    state: &ContextWindowState,
    hot: Option<&str>,
    lv: &str,
    pct: u32,
    clean: bool,
) -> impl IntoElement {
    let strong = hue(if clean { 0x000000ff } else { 0x171717ff });
    let muted = hue(if clean { 0x00000073 } else { 0x8f8f8fff });
    let (figure_tokens, of_label) = if let Some(id) = hot {
        (
            part_tokens_for(state, id) as f32,
            PARTS
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.label.to_string())
                .unwrap_or_else(|| "Context window".to_string()),
        )
    } else {
        (state.shown_used, format!("of {} tokens", fmt_short(LIMIT)))
    };
    let row = div()
        .mt(px(if clean { 10. } else { 8. }))
        .flex()
        .gap(px(if clean { 8. } else { 7. }));
    let row = if clean {
        row.items_center()
    } else {
        row.items_baseline()
    };
    row.child(
        div()
            .text_size(px(24.))
            .line_height(px(if clean { 32. } else { 30. }))
            .font_weight(if clean {
                FontWeight::MEDIUM
            } else {
                FontWeight::SEMIBOLD
            })
            .text_color(strong)
            .child(fmt_short(figure_tokens.round() as u32)),
    )
    .child(
        div()
            .flex_1()
            .min_w_0()
            .pt(px(if clean { 4. } else { 0. }))
            .text_size(px(if clean { 12. } else { 12.5 }))
            .line_height(px(if clean { 16. } else { 20. }))
            .text_color(muted)
            .text_ellipsis()
            .child(of_label),
    )
    .child(pill(pct, lv, clean))
}

fn pill(pct: u32, lv: &str, clean: bool) -> AnyElement {
    let fg = match lv {
        "warn" if clean => 0x8f6c00ff,
        "full" if clean => 0xf04438ff,
        "warn" => 0xb25e00ff,
        "full" => 0xc4320aff,
        _ if clean => 0x0000009c,
        _ => 0x8f8f8fff,
    };
    if clean {
        let bg = match lv {
            "warn" => 0xe8b0001f,
            "full" => 0xf0443814,
            _ => 0x0000000f,
        };
        div()
            .h(px(20.))
            .px(px(6.))
            .rounded(px(5.))
            .bg(hue(bg))
            .flex()
            .items_center()
            .text_size(px(12.))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(hue(fg))
            .child(format!("{pct}%"))
            .into_any_element()
    } else {
        div()
            .text_size(px(12.5))
            .line_height(px(20.))
            .text_color(hue(fg))
            .child(format!("{pct}%"))
            .into_any_element()
    }
}

fn field_grid(
    assignments: &[Option<usize>],
    colors: [u32; 6],
    hot: Option<usize>,
    compacting: Option<&str>,
    clean: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let free = hue(if clean { 0x0000000f } else { 0xededf0ff });
    let dim_opacity = if clean { 0.25 } else { 0.22 };
    let gap = px(2.);
    let field = if clean { 328. } else { 324. };
    let cell_px = (field - 2. * (COLS - 1) as f32) / COLS as f32;
    let cell = px(cell_px);
    let radius = if clean { px(2.) } else { px(cell_px * 0.26) };
    let busy_chat = compacting == Some("chat");
    let mut rows: Vec<AnyElement> = Vec::new();
    for row in 0..(CELLS / COLS) {
        let mut cells = Vec::new();
        for col in 0..COLS {
            let i = row * COLS + col;
            let part = assignments.get(i).copied().flatten();
            let on = part.is_some() && hot == part;
            let dim = hot.is_some() && !on && part.is_some();
            let busy = part == Some(3) && busy_chat;
            let color = part.map(|p| hue(colors[p % 6]));
            let mut el = div()
                .id(format!("cwc-cell-{i}"))
                .w(cell)
                .h(cell)
                .rounded(radius)
                .when(part.is_none(), |e| e.bg(free))
                .when(part.is_some(), |e| e.bg(color.unwrap()))
                .when(dim, |e| e.opacity(dim_opacity))
                .cursor_pointer();
            if let Some(p) = part {
                let pid = PARTS[p].id;
                el = el
                    .on_hover(cx.listener(move |this, hovered, _, cx| {
                        if *hovered {
                            this.context_window.hover = Some(pid);
                        } else if this.context_window.hover == Some(pid) {
                            this.context_window.hover = None;
                        }
                        cx.notify();
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.context_window.hover = Some(pid);
                        this.context_window.demo_paused = true;
                        cx.notify();
                    }));
            }
            if busy && !clean {
                let delay = i as f32 * 0.04;
                cells.push(
                    el.with_animation(
                        format!("cwc-busy-{i}"),
                        Animation::new(Duration::from_millis(900)).repeat(),
                        move |cell, delta| {
                            let phase = (delta + delay).fract();
                            let wave = (phase * std::f32::consts::TAU).sin();
                            let mid = 1. - 0.72 * ((wave + 1.) * 0.5);
                            cell.opacity(mid)
                        },
                    )
                    .into_any_element(),
                );
            } else {
                cells.push(el.into_any_element());
            }
        }
        rows.push(div().flex().gap(gap).children(cells).into_any_element());
    }
    div().mt(px(10.)).flex().flex_col().gap(gap).children(rows)
}

fn part_rows(
    state: &ContextWindowState,
    colors: [u32; 6],
    clean: bool,
    cx: &mut Context<Gallery>,
) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    for (index, part) in PARTS.iter().enumerate() {
        let hot = state.hover == Some(part.id);
        let dim = state.hover.is_some() && !hot;
        let tokens = state.shown_parts[index].round() as u32;
        let has_items = part.items.is_some();
        let open = part.id == "files" && state.files_open;
        rows.push(
            div()
                .mt(px(if index == 0 {
                    if clean {
                        10.
                    } else {
                        8.
                    }
                } else {
                    0.
                }))
                .mx(px(-8.))
                .px(px(8.))
                .rounded(px(if clean { 6. } else { 10. }))
                .when(hot, |el| {
                    el.bg(hue(if clean { 0x00000008 } else { 0xf4f4f5ff }))
                })
                .when(dim, |el| el.opacity(if clean { 0.5 } else { 0.55 }))
                .child(part_row(
                    state,
                    part,
                    index,
                    tokens,
                    has_items,
                    open,
                    colors[index % 6],
                    clean,
                    cx,
                ))
                .when(has_items, |el| el.child(file_items(state, part, clean, cx)))
                .into_any_element(),
        );
    }
    rows
}

fn part_row(
    state: &ContextWindowState,
    part: &Part,
    index: usize,
    tokens: u32,
    has_items: bool,
    _open: bool,
    swatch: u32,
    clean: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let pid = part.id;
    let ink = hue(if clean { 0x000000e0 } else { 0x404040ff });
    let muted = hue(if clean { 0x0000009c } else { 0x171717ff });
    let show_compact = part.compact.is_some()
        && !part.locked
        && (!state.compacted || state.compacting == Some(part.id));
    let mut row = div()
        .h(px(if clean { 32. } else { 30. }))
        .flex()
        .items_center()
        .gap(px(8.))
        .id(format!("cwc-part-{pid}"))
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.context_window.hover = Some(pid);
            } else if this.context_window.hover == Some(pid) {
                this.context_window.hover = None;
            }
            cx.notify();
        }));
    let main = div()
        .id(format!("cwc-part-main-{pid}"))
        .flex_1()
        .min_w_0()
        .h(px(if clean { 32. } else { 30. }))
        .flex()
        .items_center()
        .gap(px(if clean { 10. } else { 9. }))
        .cursor_pointer()
        .child(
            div()
                .size(px(if clean { 8. } else { 7. }))
                .rounded(px(if clean { 2. } else { 7. * 0.26 }))
                .bg(hue(swatch)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(if clean { 2. } else { 3. }))
                .text_color(ink)
                .child(
                    div()
                        .text_ellipsis()
                        .line_height(px(if clean { 32. } else { 30. }))
                        .child(part.label),
                )
                .when(has_items, |el| {
                    el.child(
                        div()
                            .size(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(if clean {
                                stroke_icon("m5 6.75 3 3 3-3", 16., 16., 1.1, hue(0x00000072))
                            } else {
                                stroke_icon("m3 4.5 3 3 3-3", 12., 12., 1.4, hue(0x8f8f8fff))
                            }),
                    )
                }),
        )
        .when(show_compact, |el| {
            el.child(compact_button(state, part, clean, cx))
        })
        .child(
            div()
                .min_w(px(52.))
                .text_align(TextAlign::Right)
                .text_size(px(13.))
                .line_height(px(if clean { 32. } else { 30. }))
                .text_color(if !clean {
                    hue(0x171717ff)
                } else if state.hover == Some(part.id) {
                    ink
                } else {
                    muted
                })
                .child(fmt_short(tokens)),
        );
    let main = if has_items {
        main.on_click(cx.listener(move |this, _, _, cx| {
            this.context_window.files_open = !this.context_window.files_open;
            this.context_window.demo_paused = true;
            cx.notify();
        }))
    } else {
        main
    };
    row = row.child(main);
    row.into_any_element()
}

fn compact_button(
    state: &ContextWindowState,
    part: &Part,
    clean: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let busy = state.compacting == Some(part.id);
    let done = state.compacted;
    let muted = hue(if clean { 0x0000009c } else { 0x8f8f8fff });
    let ink = hue(if clean { 0x000000e0 } else { 0x171717ff });
    let ok = hue(if clean { 0x1e8a4fff } else { 0x1e8a4fff });
    let (bg, fg) = if done && clean {
        (hue(0x5fc88a14), ok)
    } else if done {
        (hue(0x00000000), ok)
    } else if busy {
        (hue(0x00000000), ink)
    } else {
        (hue(0x00000000), muted)
    };
    let mut button = div()
        .id(format!("cwc-compact-{}", part.id))
        .h(px(if clean { 24. } else { 22. }))
        .pl(px(if clean { 6. } else { 5. }))
        .pr(px(if clean { 8. } else { 6. }))
        .mr(px(if clean { -8. } else { -10. }))
        .rounded(px(if clean { 6. } else { 7. }))
        .flex()
        .items_center()
        .gap(px(if clean { 4. } else { 5. }))
        .bg(bg)
        .text_size(px(12.))
        .line_height(px(if clean { 24. } else { 22. }))
        .text_color(fg)
        .cursor_pointer();
    if clean {
        button = button.font_weight(FontWeight::MEDIUM);
    }
    button
        .when(busy || state.compacting.is_some(), |el| el.opacity(1.))
        .when(state.compacting.is_some() && !busy, |el| el.opacity(0.5))
        .on_click(cx.listener(move |this, _, _, cx| {
            if this.context_window.compacting.is_none() && !this.context_window.compacted {
                this.context_window.compacting = Some("chat");
                this.context_window.compact_ms = 0;
                this.context_window.demo_paused = true;
            }
            cx.notify();
        }))
        .child({
            let mark = if busy {
                div()
                    .size(px(if clean { 11. } else { 12. }))
                    .rounded(px(99.))
                    .border(px(if clean { 1.25 } else { 1.5 }))
                    .border_color(hue(if clean { 0x0000000f } else { 0xecececff }))
                    .with_animation(
                        "cwc-compact-spin",
                        Animation::new(Duration::from_millis(700)).repeat(),
                        move |el, delta| {
                            let spin = (delta * std::f32::consts::TAU).sin().abs();
                            el.border_color(
                                hue(if clean { 0x0060e2c3 } else { 0x171717ff })
                                    .opacity(0.35 + 0.65 * spin),
                            )
                        },
                    )
                    .into_any_element()
            } else if done {
                stroke_icon("m2.6 6.3 2.2 2.2 4.6-5", 12., 12., if clean { 1.3 } else { 1.6 }, fg)
            } else {
                stroke_icon(
                    "M6 1.5v3m0 0L4.6 3.1M6 4.5l1.4-1.4M6 10.5v-3m0 0L4.6 8.9M6 7.5l1.4 1.4M2 6h8",
                    12.,
                    12.,
                    if clean { 1.1 } else { 1.4 },
                    fg,
                )
            };
            div()
                .size(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .child(mark)
        })
        .child(if done { "Compacted" } else { "Compact" })
}

fn file_items(
    state: &ContextWindowState,
    part: &Part,
    clean: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let open = state.files_open;
    let items = part.items.unwrap_or(&[]);
    let visible: Vec<_> = items
        .iter()
        .filter(|item| {
            !state.removed.contains(item.id) || state.remove_anim.map(|(id, _)| id) == Some(item.id)
        })
        .collect();
    let items_pl = if clean { 18. } else { 17. };
    let items_pb = if clean { 6. } else { 8. };
    div()
        .overflow_hidden()
        .h(if open {
            px(if visible.is_empty() {
                28. + items_pb
            } else {
                visible.len() as f32 * 28. + items_pb
            })
        } else {
            px(0.)
        })
        .opacity(if open { 1. } else { 0. })
        .pl(px(items_pl))
        .pb(px(items_pb))
        .children(if visible.is_empty() {
            vec![el(div()
                .h(px(28.))
                .text_size(px(if clean { 12. } else { 12.5 }))
                .line_height(px(28.))
                .text_color(hue(if clean { 0x00000073 } else { 0x8f8f8fff }))
                .child("Nothing attached"))]
        } else {
            let mut els = Vec::new();
            for item in visible {
                let leaving = state
                    .remove_anim
                    .map(|(id, ms)| id == item.id)
                    .unwrap_or(false);
                let fade = if leaving {
                    state
                        .remove_anim
                        .map(|(_, ms)| 1. - ms as f32 / 240.)
                        .unwrap_or(1.)
                } else {
                    1.
                };
                els.push(
                    div()
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .mr(px(if clean { -4. } else { 0. }))
                        .text_size(px(if clean { 12. } else { 12.5 }))
                        .opacity(fade)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(if clean { 12. } else { 11.5 }))
                                .line_height(px(28.))
                                .text_color(hue(if clean { 0x0000009c } else { 0x404040ff }))
                                .text_ellipsis()
                                .child(item.label),
                        )
                        .child(
                            div()
                                .text_size(px(if clean { 12. } else { 12.5 }))
                                .line_height(px(28.))
                                .text_color(hue(if clean { 0x00000073 } else { 0x8f8f8fff }))
                                .child(fmt_short(item.tokens)),
                        )
                        .child(
                            div()
                                .id(format!("cwc-remove-{}", item.id))
                                .size(px(if clean { 24. } else { 22. }))
                                .rounded(px(if clean { 6. } else { 7. }))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if !this.context_window.removed.contains(item.id) {
                                        this.context_window.remove_anim = Some((item.id, 240));
                                        this.context_window.demo_paused = true;
                                        this.context_window.snap_lerp();
                                    }
                                    cx.notify();
                                }))
                                .child(if clean {
                                    stroke_icon("m5 5 6 6m0-6-6 6", 16., 16., 1.1, hue(0x00000072))
                                } else {
                                    stroke_icon("m2.5 2.5 5 5m0-5-5 5", 10., 10., 1.4, hue(0x8f8f8fff))
                                }),
                        )
                        .into_any_element(),
                );
            }
            els
        })
}

fn el<E: IntoElement>(element: E) -> AnyElement {
    element.into_any_element()
}

fn footer(
    state: &ContextWindowState,
    used: u32,
    clean: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let mut foot = div().flex().items_center().gap(px(8.));
    foot = if clean {
        foot.h(px(44.))
            .pl(px(16.))
            .pr(px(8.))
            .shadow(vec![BoxShadow::new(px(0.), px(0.5), hue(0x0000000f)).inset()])
    } else {
        foot.min_h(px(38.)).pt(px(4.)).pl(px(10.)).pr(px(4.))
    };
    foot.child(
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .child(caption_node(state, used, clean)),
    )
    .child(
        div()
            .id("cwc-new-chat")
            .h(px(if clean { 28. } else { 26. }))
            .pl(px(if clean { 10. } else { 8. }))
            .pr(px(if clean { 8. } else { 6. }))
            .rounded(px(if clean { 6. } else { 10. }))
            .when(clean, |el| el.bg(hue(0xffffffff)).shadow(clean_card_shadow()))
            .flex()
            .items_center()
            .gap(px(if clean { 6. } else { 4. }))
            .text_size(px(if clean { 13. } else { 12.5 }))
            .line_height(px(if clean { 28. } else { 26. }))
            .font_weight(FontWeight::MEDIUM)
            .text_color(hue(if clean { 0x000000ff } else { 0x404040ff }))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.context_window.reset_chat();
                this.context_window.demo_paused = true;
                cx.notify();
            }))
            .child("New chat")
            .child(if clean {
                stroke_icon("M3.5 8h9M9 4.5 12.5 8 9 11.5", 16., 16., 1.1, hue(0x00000072))
            } else {
                stroke_icon("M2.5 6h7M6.5 3l3 3-3 3", 12., 12., 1.4, hue(0x404040ff))
            }),
    )
}

fn caption_node(state: &ContextWindowState, used: u32, clean: bool) -> AnyElement {
    let size = px(if clean { 12. } else { 12.5 });
    let lh = px(if clean { 16. } else { 20. });
    let muted = hue(if clean { 0x00000073 } else { 0x8f8f8fff });
    let ok = hue(0x1e8a4fff);
    let ink = hue(if clean { 0x000000e0 } else { 0x171717ff });
    if state.compacting.is_none() {
        if let Some(id) = state.hover {
            if let Some(part) = PARTS.iter().find(|p| p.id == id) {
                let full = caption_text(state, used);
                let rest = full
                    .strip_prefix(part.label)
                    .unwrap_or(full.as_str())
                    .to_string();
                return div()
                    .flex()
                    .min_w_0()
                    .overflow_hidden()
                    .text_size(size)
                    .line_height(lh)
                    .child(
                        div()
                            .min_w(px(32.))
                            .overflow_hidden()
                            .text_ellipsis()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(ink)
                            .line_height(lh)
                            .child(part.label),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_color(muted)
                            .line_height(lh)
                            .child(rest),
                    )
                    .into_any_element();
            }
        }
    }
    if state.compacting.is_none() {
        if let Some(amount) = state.saved_tokens {
            return div()
                .flex()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .text_size(size)
                .line_height(lh)
                .text_color(ok)
                .child("Saved ")
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ok)
                        .line_height(lh)
                        .child(fmt_short(amount)),
                )
                .child(" tokens")
                .into_any_element();
        }
    }
    let lv = level(used);
    let tone = if state.compacting.is_some() {
        muted
    } else if clean && lv == "warn" {
        hue(0x8f6c00ff)
    } else if clean && lv == "full" {
        hue(0xf04438ff)
    } else {
        muted
    };
    div()
        .text_size(size)
        .line_height(lh)
        .text_color(tone)
        .text_ellipsis()
        .child(caption_text(state, used))
        .into_any_element()
}

fn caption_text(state: &ContextWindowState, used: u32) -> String {
    if state.compacting.is_some() {
        return "Compacting…".to_string();
    }
    if let Some(id) = state.hover {
        let part = PARTS.iter().find(|p| p.id == id);
        if let Some(part) = part {
            let t = part_tokens_for(state, id);
            let pct = if LIMIT > 0 {
                (t as f64 / LIMIT as f64 * 100.).max(0.1)
            } else {
                0.
            };
            let decimals = if pct < 0.1 { 1 } else { 0 };
            return format!(
                "{} · {:.decimals$}% of the window",
                part.label,
                pct,
                decimals = decimals
            );
        }
    }
    if let Some(amount) = state.saved_tokens {
        return format!("Saved {} tokens", fmt_short(amount));
    }
    let free = LIMIT.saturating_sub(used);
    let lv = level(used);
    match lv {
        "full" if used > LIMIT => format!("{} over the limit", fmt_short(used - LIMIT)),
        "full" => "Window is full".to_string(),
        "warn" => format!("{} left", fmt_short(free)),
        _ => format!("{} free", fmt_short(free)),
    }
}
