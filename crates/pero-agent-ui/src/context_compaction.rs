//! Context Compaction — the affectUI cart-fix demo, Clean and Default.
//!
//! The window is 200_000 tokens and compacts at 80%. The gallery ticks every
//! 50ms. Wait 900ms, then one script row each time the wait reaches 620ms
//! (the next tick, at 650ms). Shimmer for 1700ms, then fold for 950ms. The
//! tick that finishes a compact also starts the next wait, so the following
//! row lands about 600ms later. After the last row, hold 3600ms and start
//! again from the system prompt and the tool list. A click or key sets `auto`
//! false and leaves it false.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::context_compaction_mark::{app_row, busy_mark, row_icon, sheen, tool_grid};
use super::gallery::Gallery;
use crate::look::Look;

const TICK_MS: u32 = 50;
const FIRST_MS: u32 = 900;
const STEP_MS: u32 = 620;
const COMPACT_MS: u32 = 1_700;
const FOLD_MS: u32 = 950;
const HOLD_MS: u32 = 3_600;
const LIMIT: u32 = 200_000;
const THRESHOLD: f32 = 0.8;
const ROW: f32 = 32.;
const LIST_H: f32 = 224.;
const CARD_W: f32 = 460.;
const EASE: [f32; 4] = [0.32, 0.72, 0.24, 1.];
const FADE_EASE: [f32; 4] = [0.25, 0.1, 0.25, 1.];
const SUMMARY: &str = "Summary – bug found and fixed, all tests pass";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    System,
    Tools,
    User,
    Assistant,
    Tool,
    File,
    Summary,
}

struct Spec {
    kind: Kind,
    label: &'static str,
    tokens: u32,
}

const fn spec(kind: Kind, label: &'static str, tokens: u32) -> Spec {
    Spec { kind, label, tokens }
}

const BASE: [Spec; 2] = [
    spec(Kind::System, "System prompt", 3_200),
    spec(Kind::Tools, "14 tools", 9_800),
];

const SCRIPT: [Spec; 16] = [
    spec(Kind::User, "The cart total is off by a cent – can you fix it?", 400),
    spec(Kind::Assistant, "Looking at how the cart adds up", 600),
    spec(Kind::Tool, "search_code · cart total", 6_200),
    spec(Kind::File, "src/cart/cart.ts", 18_400),
    spec(Kind::Tool, "read_file · pricing.ts", 14_100),
    spec(Kind::Assistant, "Rounding happens per line, not on the total", 1_200),
    spec(Kind::File, "src/cart/cart.test.ts", 22_600),
    spec(Kind::Tool, "run_tests · 48 tests, 2 failed", 26_300),
    spec(Kind::Assistant, "Both failures are on the discount path", 900),
    spec(Kind::File, "src/cart/discounts.ts", 19_800),
    spec(Kind::Tool, "edit_file · cart.ts", 8_700),
    spec(Kind::Tool, "run_tests · 48 tests passed", 27_400),
    spec(Kind::Assistant, "All 48 pass – rounding moved to the total", 1_100),
    spec(Kind::User, "Nice. Round the tax line the same way?", 300),
    spec(Kind::Assistant, "On it – the tax sits in its own file", 700),
    spec(Kind::File, "src/cart/tax.ts", 12_200),
];

const KEYS: [(&str, u32); 5] = [
    ("You", 0xee3e9eff),
    ("Agent", 0x0190feff),
    ("Tools", 0x13b3a0ff),
    ("Files", 0xa651f0ff),
    ("Summary", 0x5fc88aff),
];

#[derive(Clone)]
struct Folded {
    kind: Kind,
    label: &'static str,
    tokens: u32,
}

#[derive(Clone)]
struct Entry {
    id: u16,
    kind: Kind,
    label: &'static str,
    tokens: u32,
    before: u32,
    count: u32,
    folded: Vec<Folded>,
    born: u32,
}

pub(super) struct ContextCompactionState {
    pub(super) auto: bool,
    clock: u32,
    wait: u32,
    cursor: usize,
    next_id: u16,
    entries: Vec<Entry>,
    compacting: bool,
    compact_ms: u32,
    compact_ids: Vec<u16>,
    fold_id: Option<u16>,
    fold_ms: u32,
    hover: Option<u16>,
    open: Option<u16>,
    pop_for: Option<u16>,
    pop_at: u32,
    badge: u8,
    badge_at: u32,
    sel: Option<u16>,
    ring: bool,
    stick: bool,
    scroll: ScrollHandle,
}

impl ContextCompactionState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            clock: 0,
            wait: 0,
            cursor: 0,
            next_id: 1,
            entries: Vec::new(),
            compacting: false,
            compact_ms: 0,
            compact_ids: Vec::new(),
            fold_id: None,
            fold_ms: 0,
            hover: None,
            open: None,
            pop_for: None,
            pop_at: 0,
            badge: 0,
            badge_at: 0,
            sel: None,
            ring: false,
            stick: true,
            scroll: ScrollHandle::new(),
        };
        state.reset_rows();
        state
    }
    pub(super) fn tick(&mut self) {
        self.clock = self.clock.saturating_add(TICK_MS);
        if self.fold_id.is_some() {
            self.fold_ms = self.fold_ms.saturating_add(TICK_MS);
            if self.fold_ms >= FOLD_MS {
                self.fold_id = None;
                self.fold_ms = 0;
            }
        }
        let mut scripting = true;
        if self.compacting {
            self.compact_ms = self.compact_ms.saturating_add(TICK_MS);
            if self.compact_ms >= COMPACT_MS {
                self.finish_compact();
            } else {
                scripting = false;
            }
        }
        if scripting && self.auto {
            self.wait = self.wait.saturating_add(TICK_MS);
            let delay = if self.cursor >= SCRIPT.len() {
                HOLD_MS
            } else if self.cursor == 0 {
                FIRST_MS
            } else {
                STEP_MS
            };
            if self.wait >= delay {
                self.wait = 0;
                self.fire();
            }
        }
        self.sync_badge();
    }
    fn fire(&mut self) {
        if self.raw_total() >= cap_at() {
            self.begin_compact();
            return;
        }
        if self.cursor >= SCRIPT.len() {
            self.cursor = 0;
            self.reset_rows();
            self.scroll.scroll_to_top_of_item(0);
            return;
        }
        self.push_spec(&SCRIPT[self.cursor]);
        self.cursor += 1;
        if self.stick && self.card_id().is_none() {
            self.scroll.scroll_to_bottom();
        }
    }
    fn reset_rows(&mut self) {
        self.entries.clear();
        self.compacting = false;
        self.compact_ids.clear();
        self.fold_id = None;
        self.hover = None;
        self.open = None;
        self.sel = None;
        self.ring = false;
        self.stick = true;
        for item in &BASE {
            self.push_spec(item);
        }
    }
    fn push_spec(&mut self, item: &Spec) {
        let id = self.alloc();
        self.entries.push(Entry {
            id,
            kind: item.kind,
            label: item.label,
            tokens: item.tokens,
            before: 0,
            count: 0,
            folded: Vec::new(),
            born: self.clock,
        });
    }
    fn alloc(&mut self) -> u16 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }
    fn raw_total(&self) -> u32 {
        self.entries.iter().map(|row| row.tokens).sum()
    }
    fn shown_total(&self) -> f32 {
        (0..self.entries.len()).map(|index| shown_tokens(self, index)).sum()
    }
    fn compact_targets(&self) -> Vec<u16> {
        let ids: Vec<u16> = self.entries.iter().filter(|row| row.kind != Kind::System && row.kind != Kind::Tools)
            .map(|row| row.id).collect();
        if ids.len() <= 2 { Vec::new() } else { ids[..ids.len() - 2].to_vec() }
    }
    fn begin_compact(&mut self) {
        if self.compacting {
            return;
        }
        let ids = self.compact_targets();
        if ids.len() < 2 {
            return;
        }
        self.compacting = true;
        self.compact_ms = 0;
        self.compact_ids = ids;
        if self.card_id().is_none() {
            self.stick = true;
            self.scroll.scroll_to_top_of_item(0);
        }
        self.sync_badge();
    }
    fn finish_compact(&mut self) {
        let ids = std::mem::take(&mut self.compact_ids);
        self.compacting = false;
        self.compact_ms = 0;
        let mut folded = Vec::new();
        let mut at = None;
        for (index, row) in self.entries.iter().enumerate() {
            if !ids.contains(&row.id) {
                continue;
            }
            if at.is_none() {
                at = Some(index);
            }
            folded.push(Folded { kind: row.kind, label: row.label, tokens: row.tokens });
        }
        let Some(at) = at else { return };
        let before = folded.iter().map(|item| item.tokens).sum();
        let id = self.alloc();
        let mut placed = Some(Entry {
            id,
            kind: Kind::Summary,
            label: SUMMARY,
            tokens: summary_tokens(before),
            before,
            count: folded.len() as u32,
            folded,
            born: self.clock,
        });
        let mut next = Vec::new();
        for (index, row) in self.entries.drain(..).enumerate() {
            if index == at {
                if let Some(summary) = placed.take() {
                    next.push(summary);
                }
            }
            if !ids.contains(&row.id) {
                next.push(row);
            }
        }
        self.entries = next;
        self.fold_id = Some(id);
        self.fold_ms = 0;
        self.drop_dead();
    }
    fn drop_dead(&mut self) {
        if let Some(id) = self.hover {
            if !self.entries.iter().any(|row| row.id == id) {
                self.hover = None;
            }
        }
        if let Some(id) = self.open {
            if !self.entries.iter().any(|row| row.id == id) {
                self.open = None;
            }
        }
        if self.sel.is_some_and(|id| !self.entries.iter().any(|row| row.id == id)) {
            self.sel = None;
            self.ring = false;
        }
    }
    fn sync_badge(&mut self) {
        let kind = if self.compacting {
            1
        } else if self.shown_total() / LIMIT as f32 >= THRESHOLD {
            2
        } else {
            0
        };
        if kind != self.badge {
            self.badge = kind;
            self.badge_at = self.clock;
        }
    }
    fn lit(&self) -> Option<u16> {
        if self.hover.is_some() { self.hover } else if self.ring { self.sel } else { None }
    }
    fn on_list_key(&mut self, key: &str) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        match key {
            "up" | "arrowup" => self.move_sel(-1),
            "down" | "arrowdown" => self.move_sel(1),
            "home" => self.place_sel(0),
            "end" => self.place_sel(self.entries.len() - 1),
            "escape" => {
                if !self.ring && self.open.is_none() {
                    return false;
                }
                self.auto = false;
                self.open = None;
                self.ring = false;
            }
            "enter" | "space" | " " => {
                self.auto = false;
                self.ring = true;
                let id = self.sel.or_else(|| self.entries.last().map(|row| row.id));
                if let Some(id) = id {
                    self.sel = Some(id);
                    self.toggle(id);
                }
            }
            _ => return false,
        }
        true
    }
    fn move_sel(&mut self, delta: i32) {
        let n = self.entries.len() as i32;
        let cur = self.sel.and_then(|id| self.entries.iter().position(|row| row.id == id)).map(|index| index as i32)
            .unwrap_or(n - 1);
        self.place_sel((cur + delta).clamp(0, n - 1) as usize);
    }
    fn place_sel(&mut self, index: usize) {
        let Some(id) = self.entries.get(index).map(|row| row.id) else { return };
        self.auto = false;
        self.ring = true;
        self.sel = Some(id);
        self.scroll.scroll_to_item(index);
        if self.open.is_none() && self.cardable(id) {
            self.note_pop(id);
        }
    }
    fn cardable(&self, id: u16) -> bool {
        let Some(row) = self.entries.iter().find(|row| row.id == id) else { return false };
        match row.kind {
            Kind::Tools => true,
            Kind::Summary => self.fold_id != Some(id),
            _ => false,
        }
    }
    fn card_id(&self) -> Option<u16> {
        if let Some(id) = self.open {
            if self.cardable(id) {
                return Some(id);
            }
        }
        self.lit().filter(|id| self.cardable(*id))
    }
    fn hover(&mut self, id: u16, on: bool) {
        if on {
            self.hover = Some(id);
            if self.open.is_none() && self.cardable(id) {
                self.note_pop(id);
            }
        } else if self.hover == Some(id) {
            self.hover = None;
        }
    }
    fn toggle(&mut self, id: u16) {
        if !self.cardable(id) {
            return;
        }
        if self.open == Some(id) {
            self.open = None;
            return;
        }
        self.open = Some(id);
        self.note_pop(id);
    }
    fn note_pop(&mut self, id: u16) {
        if self.pop_for != Some(id) {
            self.pop_for = Some(id);
            self.pop_at = self.clock;
        }
    }
    fn note_scroll(&mut self) {
        if self.compacting || self.fold_id.is_some() {
            return;
        }
        let max = self.scroll.max_offset().y.as_f32();
        let off = self.scroll.offset().y.as_f32();
        self.stick = max < 8. || (off + max).abs() < ROW;
    }
}

fn cap_at() -> u32 {
    (LIMIT as f32 * THRESHOLD) as u32
}

fn summary_tokens(before: u32) -> u32 {
    ((before as f64) * 0.03).max(1_200.).round() as u32
}

fn shown_tokens(state: &ContextCompactionState, index: usize) -> f32 {
    let row = &state.entries[index];
    if state.fold_id == Some(row.id) {
        let t = ease_out(state.fold_ms as f32 / FOLD_MS as f32);
        row.before as f32 + (row.tokens as f32 - row.before as f32) * t
    } else {
        row.tokens as f32
    }
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
}

fn bez(t: f32, ease: [f32; 4]) -> f32 {
    let t = t.clamp(0., 1.);
    let (x1, y1, x2, y2) = (ease[0], ease[1], ease[2], ease[3]);
    let mut u = t;
    for _ in 0..5 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}

fn grow(clock: u32, born: u32) -> f32 {
    bez((clock.saturating_sub(born) as f32 / 700.).clamp(0., 1.), EASE)
}

fn fade(clock: u32, born: u32) -> f32 {
    bez((clock.saturating_sub(born) as f32 / 320.).clamp(0., 1.), EASE)
}

fn fmt_tokens(n: f32) -> String {
    let t = n.round().max(0.) as u32;
    if t < 1_000 {
        return t.to_string();
    }
    if t < 100_000 {
        let tenths = ((t as f64) / 100.).round() as u32;
        let whole = tenths / 10;
        let frac = tenths % 10;
        return if frac == 0 { format!("{whole}K") } else { format!("{whole}.{frac}K") };
    }
    if t < 1_000_000 {
        return format!("{}K", ((t as f64) / 1_000.).round() as u32);
    }
    let tenths = ((t as f64) / 100_000.).round() as u32;
    let whole = tenths / 10;
    let frac = tenths % 10;
    if frac == 0 { format!("{whole}M") } else { format!("{whole}.{frac}M") }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn emph(clean: bool) -> FontWeight {
    if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }
}

fn kind_color(kind: Kind) -> u32 {
    match kind {
        Kind::System => 0x0000004d,
        Kind::Tools => 0xe8b000ff,
        Kind::User => 0xee3e9eff,
        Kind::Assistant => 0x0190feff,
        Kind::Tool => 0x13b3a0ff,
        Kind::File => 0xa651f0ff,
        Kind::Summary => 0x5fc88aff,
    }
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(x), px(y), color).blur_radius(px(blur)).spread_radius(px(spread))
}

fn card_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, hue(0x0000000f)),
        shade(0., 1., 1., -1., hue(0x0000001a)),
        shade(0., 1., 2., 0., hue(0x0000000d)),
    ]
}

fn pop_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, hue(0x00000014)),
        shade(0., 8., 20., -8., hue(0x00000024)),
        shade(0., 2., 6., -2., hue(0x0000000f)),
    ]
}

#[derive(Clone, Copy)]
struct Skin {
    clean: bool,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    track: Hsla,
    line: Hsla,
    hover: Hsla,
    amber: Hsla,
    tray: Hsla,
    font: f32,
}

fn skin(clean: bool) -> Skin {
    Skin {
        clean,
        card: hue(0xffffffff),
        strong: hue(0x000000ff),
        ink: hue(0x000000e0),
        text: hue(0x0000009c),
        muted: hue(0x00000073),
        faint: hue(0x00000045),
        track: hue(0x0000000a),
        line: hue(0x0000000f),
        hover: hue(0x00000008),
        amber: hue(0xe08a00ff),
        tray: hue(0xf0f0f2ff),
        font: if clean { 13. } else { 14. },
    }
}

fn list_top(clean: bool) -> f32 {
    if clean { 14. + 32. + 16. + 30. } else { 4. + 42. + 30. + 32. }
}

fn meta_size(clean: bool) -> f32 {
    if clean { 12. } else { 12.5 }
}

pub(super) fn context_compaction_view(
    state: &ContextCompactionState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let shown = state.shown_total();
    let mut root = div().id("context-compaction").relative().w(px(CARD_W)).flex().flex_col().font_family("Inter")
        .text_size(px(sk.font)).line_height(px(20.)).text_color(sk.text)
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _, _, cx| {
            g.context_compaction.auto = false;
            g.context_compaction.open = None;
            cx.notify();
        }));
    root = if sk.clean {
        root.pt(px(14.)).pb(px(6.)).px(px(16.)).rounded(px(10.)).bg(sk.card).shadow(card_shadow())
    } else {
        root.p(px(4.)).rounded(px(20.)).bg(sk.tray)
    };
    let stack = div().w_full().when(!sk.clean, |el| el.rounded(px(16.)).bg(sk.card)).child(meter(state, sk, cx))
        .child(meta(shown, sk)).child(rows(state, sk, cx)).child(foot(state, sk, cx));
    root = root.child(header(state, shown, sk)).child(stack);
    if let Some(id) = state.card_id() {
        root = root.child(popup(state, id, sk));
    }
    root.into_any_element()
}

fn header(state: &ContextCompactionState, shown: f32, sk: Skin) -> AnyElement {
    let bar_h = if sk.clean { 20. } else { 22. };
    let over = shown / LIMIT as f32 >= THRESHOLD;
    let pct = ((shown / LIMIT as f32) * 100.).round().clamp(0., 999.) as u32;
    let mut bar = div().w_full().h(px(bar_h)).flex().items_center().gap(px(8.));
    bar = if sk.clean { bar.mb(px(12.)) } else { bar.mt(px(9.)).mb(px(11.)).px(px(12.)) };
    bar.child(clip().flex_shrink_1().font_weight(emph(sk.clean)).text_color(sk.strong).child("Fix the cart total"))
        .child(model_chip(sk))
        .child(state_cluster(state, over, pct, bar_h, sk)).into_any_element()
}

fn model_chip(sk: Skin) -> AnyElement {
    let h = if sk.clean { 20. } else { 22. };
    let mut chip = div().h(px(h)).max_w(relative(0.4)).px(px(if sk.clean { 6. } else { 8. })).flex().items_center()
        .justify_center().overflow_hidden().rounded(px(if sk.clean { 6. } else { 999. })).text_size(px(12.))
        .line_height(px(h)).text_center().font_weight(emph(sk.clean)).text_color(sk.text).whitespace_nowrap()
        .text_ellipsis().child("Claude Sonnet");
    chip = if sk.clean { chip.bg(sk.track) } else { chip.bg(sk.card).shadow(card_shadow()) };
    chip.into_any_element()
}

fn state_cluster(state: &ContextCompactionState, over: bool, pct: u32, bar_h: f32, sk: Skin) -> AnyElement {
    let h = if sk.clean { 20. } else { 22. };
    let mut cluster = div().ml_auto().flex().flex_shrink_0().items_center().gap(px(8.));
    let badge = bez((state.clock.saturating_sub(state.badge_at) as f32 / 240.).clamp(0., 1.), FADE_EASE);
    if state.badge == 1 {
        cluster = cluster.child(busy_badge(state.compact_ids.len(), state.compact_ms, h, badge, sk));
    } else if state.badge == 2 {
        cluster = cluster.child(warn_badge(h, badge, sk));
    }
    cluster.child(
        div().min_w(px(34.)).h(px(bar_h)).flex().items_center().justify_end()
            .text_size(px(if sk.clean { 12. } else { 13. })).line_height(px(bar_h))
            .font_weight(emph(sk.clean)).text_color(if over { sk.amber } else { sk.ink })
            .font_features(nums()).child(format!("{pct}%")),
    ).into_any_element()
}

fn busy_badge(count: usize, ms: u32, h: f32, fade: f32, sk: Skin) -> AnyElement {
    div().h(px(h)).pl(px(5.)).pr(px(7.)).flex().items_center().justify_center().gap(px(5.)).opacity(fade)
        .rounded(px(if sk.clean { 6. } else { 999. })).bg(hue(0x0060e216))
        .text_size(px(12.)).line_height(px(h)).font_weight(emph(sk.clean)).text_color(hue(0x004eb8cf))
        .whitespace_nowrap().child(busy_mark(ms)).child(format!("Compacting {count}")).into_any_element()
}

fn warn_badge(h: f32, fade: f32, sk: Skin) -> AnyElement {
    let solid = !sk.clean;
    div().h(px(h)).px(px(7.)).flex().items_center().justify_center().opacity(fade)
        .rounded(px(if sk.clean { 6. } else { 999. })).bg(if solid { sk.amber } else { hue(0xe08a0024) })
        .text_size(px(12.)).line_height(px(h)).font_weight(emph(sk.clean))
        .text_color(if solid { hue(0xffffffff) } else { sk.amber })
        .whitespace_nowrap().child("Near the limit").into_any_element()
}

fn meter(state: &ContextCompactionState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let meter_w = if sk.clean { CARD_W - 32. } else { CARD_W - 8. };
    let track_w = if sk.clean { meter_w } else { meter_w - 32. };
    let mut track = div().w_full().h(px(if sk.clean { 8. } else { 10. }))
        .rounded(px(if sk.clean { 3. } else { 999. })).bg(sk.track).flex().gap(px(1.)).overflow_hidden();
    for index in 0..state.entries.len() {
        track = track.child(slice(state, index, track_w, cx));
    }
    let mark_top = if sk.clean { 0. } else { 12. };
    let mark_h = if sk.clean { 16. } else { 18. };
    let mut meter = div().relative().w_full();
    meter = if sk.clean { meter.pt(px(4.)).pb(px(4.)) } else { meter.pt(px(16.)).px(px(16.)).pb(px(4.)) };
    meter.child(track).child(
        div().absolute().top(px(mark_top)).left(px(meter_w * THRESHOLD)).ml(px(-0.5)).w(px(0.)).h(px(mark_h))
            .border_l(px(1.)).border_dashed().border_color(sk.amber).opacity(0.8),
    ).into_any_element()
}

fn slice(state: &ContextCompactionState, index: usize, track_w: f32, cx: &mut Context<Gallery>) -> AnyElement {
    let id = state.entries[index].id;
    let tokens = shown_tokens(state, index);
    let grown = if state.fold_id == Some(id) { 1. } else { grow(state.clock, state.entries[index].born) };
    let width = (tokens / LIMIT as f32 * track_w * grown).max(0.);
    let going = state.compacting && state.compact_ids.contains(&id);
    let mut el = div().id(format!("cpx-slice-{id}")).relative().h_full().w(px(width)).flex_shrink_0()
        .overflow_hidden().bg(hue(kind_color(state.entries[index].kind))).on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.context_compaction.hover(id, *on);
            cx.notify();
        }));
    if state.lit().is_some_and(|lit| lit != id) {
        el = el.opacity(0.35);
    }
    if going && width > 2. {
        el = el.child(sheen(state.compact_ms, width, 0xffffffb3, 0.2));
    }
    el.into_any_element()
}

fn meta(shown: f32, sk: Skin) -> AnyElement {
    let end = if shown >= LIMIT as f32 {
        "Full".to_string()
    } else {
        format!("{} left · compacts at {}", fmt_tokens(LIMIT as f32 - shown), fmt_tokens(LIMIT as f32 * THRESHOLD))
    };
    let mut row = div().w_full().flex().items_center().justify_between().gap(px(12.))
        .text_size(px(meta_size(sk.clean))).line_height(px(16.)).text_color(sk.muted).font_features(nums());
    row = if sk.clean { row.mt(px(4.)).mb(px(10.)) } else { row.pt(px(6.)).pb(px(10.)).px(px(16.)) };
    row.child(
        div().flex().items_center().flex_shrink_0()
            .child(div().font_weight(emph(sk.clean)).text_color(sk.ink).child(fmt_tokens(shown)))
            .child(format!(" of {}", fmt_tokens(LIMIT as f32))),
    ).child(clip().child(end)).into_any_element()
}

fn rows(state: &ContextCompactionState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut items = Vec::new();
    if state.entries.is_empty() {
        let empty_h = if sk.clean { LIST_H } else { LIST_H - 8. };
        items.push(
            div().h(px(empty_h)).w_full().flex().items_center().justify_center().text_size(px(13.)).text_color(sk.muted)
                .child("Nothing in the context yet").into_any_element(),
        );
    }
    for index in 0..state.entries.len() {
        items.push(entry_row(state, index, sk, cx));
    }
    let mut list = div().id("cpx-list").w_full().h(px(LIST_H)).focusable().overflow_y_scroll().track_scroll(&state.scroll)
        .on_scroll(cx.listener(|g, _: &ScrollEvent, _, _| g.context_compaction.note_scroll()))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if g.context_compaction.on_list_key(ev.keystroke.key.as_str()) {
                cx.stop_propagation();
                cx.notify();
            }
        }));
    list = if sk.clean { list.mx(px(-8.)) } else { list.px(px(8.)).pb(px(8.)) };
    list.children(items).into_any_element()
}

fn entry_row(state: &ContextCompactionState, index: usize, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let id = state.entries[index].id;
    let kind = state.entries[index].kind;
    let label = state.entries[index].label;
    let born = state.entries[index].born;
    let before = state.entries[index].before;
    let count = state.entries[index].count;
    let tokens = shown_tokens(state, index);
    let going = state.compacting && state.compact_ids.contains(&id);
    let cardable = state.cardable(id);
    let folding = state.fold_id == Some(id);
    let arrived = if folding { 1. } else { fade(state.clock, born) };
    let mut row = div().id(format!("cpx-row-{id}")).relative().top(px(6. * (1. - arrived))).w_full().overflow_hidden()
        .rounded(px(if sk.clean { 6. } else { 8. })).opacity(arrived.max(0.001))
        .when(state.lit() == Some(id), |el| el.bg(sk.hover))
        .when(state.ring && state.sel == Some(id), |el| el.shadow(vec![shade(0., 0., 0., 2., hue(0x0060e2b3)).inset()]))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.context_compaction.hover(id, *on);
            cx.notify();
        }));
    if cardable {
        row = row.cursor_pointer().on_mouse_down(MouseButton::Left, cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.context_compaction.auto = false;
            g.context_compaction.sel = Some(id);
            g.context_compaction.ring = false;
            g.context_compaction.toggle(id);
            cx.notify();
        }));
    }
    if folding {
        let t = ease_out(state.fold_ms as f32 / FOLD_MS as f32);
        let h = state.entries[index].folded.len() as f32 * ROW * (1. - t);
        row = row.h(px(ROW + h.max(0.))).child(ghosts(&state.entries[index], t, sk));
    }
    row = row.child(line(kind, label, tokens, before, count, going, folding, sk));
    if going {
        let width = if sk.clean { CARD_W - 16. } else { CARD_W - 24. };
        row = row.child(sheen(state.compact_ms, width, 0x0060e212, 0.25));
    }
    row.into_any_element()
}

fn line(kind: Kind, label: &'static str, tokens: f32, before: u32, count: u32, going: bool, plate: bool, sk: Skin) -> AnyElement {
    let color = if going { sk.muted } else if kind == Kind::System || kind == Kind::Tools { sk.text } else { sk.ink };
    let weight = if kind == Kind::Summary { emph(sk.clean) } else { FontWeight::NORMAL };
    let mut text = div().relative().w_full().h(px(ROW)).px(px(8.)).flex().items_center().gap(px(8.))
        .when(plate, |el| el.bg(sk.card)).child(row_icon(kind, label, kind_color(kind)));
    text = text.child(clip().flex_shrink_1().min_w(px(64.)).text_color(color).font_weight(weight).child(label));
    if kind == Kind::Tools {
        text = text.child(app_row(sk.card, sk.ink, sk.text, sk.muted));
    }
    if kind == Kind::Summary && before > 0 {
        let word = if count == 1 { "entry" } else { "entries" };
        text = text.child(
            div().flex_none().flex().items_center().whitespace_nowrap().text_size(px(meta_size(sk.clean)))
                .line_height(px(16.)).text_color(sk.muted).font_features(nums())
                .child(format!("{count} {word} · "))
                .child(div().line_through().text_decoration_color(sk.faint).child(fmt_tokens(before as f32))),
        );
    }
    text.child(token_num(fmt_tokens(tokens), meta_size(sk.clean), sk).ml_auto().min_w(px(40.)).text_right()).into_any_element()
}

fn ghosts(row: &Entry, t: f32, sk: Skin) -> AnyElement {
    let h = row.folded.len() as f32 * ROW * (1. - t);
    let mut box_el = div().absolute().top(px(ROW)).left_0().right_0().h(px(h.max(0.)));
    for (index, item) in row.folded.iter().enumerate() {
        let top = ROW * (index as f32 - (index as f32 + 1.) * t);
        box_el = box_el.child(
            div().absolute().left_0().right_0().top(px(top)).h(px(ROW)).px(px(8.)).flex().items_center().gap(px(8.))
                .opacity((1. - t * 1.3).max(0.)).child(row_icon(item.kind, item.label, kind_color(item.kind)))
                .child(clip().flex_shrink_1().min_w(px(64.)).text_color(sk.muted).child(item.label))
                .child(
                    token_num(fmt_tokens(item.tokens as f32), meta_size(sk.clean), sk)
                        .ml_auto()
                        .min_w(px(40.))
                        .text_right(),
                ),
        );
    }
    box_el.into_any_element()
}

fn foot(state: &ContextCompactionState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut foot = div().w_full().flex().items_center().gap(px(12.));
    foot = if sk.clean {
        foot.mt(px(6.)).pt(px(8.)).pb(px(4.)).border_t(px(0.5)).border_color(sk.line)
    } else {
        foot.pt(px(10.)).pr(px(12.)).pb(px(12.)).pl(px(16.)).border_t(px(1.)).border_color(sk.line)
    };
    let mut legend = div().flex_1().min_w(px(0.)).flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.));
    for (name, color) in KEYS {
        legend = legend.child(
            div().flex().items_center().gap(px(2.)).whitespace_nowrap().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted)
                .child(div().size(px(8.)).mx(px(3.)).rounded(px(2.)).bg(hue(color))).child(name),
        );
    }
    foot.child(legend).child(compact_button(state.compacting, sk, cx)).into_any_element()
}

fn compact_button(busy: bool, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let h = if sk.clean { 28. } else { 30. };
    let mut btn = div().id("compact-now").h(px(h)).px(px(if sk.clean { 10. } else { 14. }))
        .flex().flex_shrink_0().items_center().justify_center()
        .rounded(px(if sk.clean { 6. } else { 999. })).text_size(px(13.)).line_height(px(h)).text_center()
        .whitespace_nowrap().font_weight(emph(sk.clean)).focusable()
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.context_compaction.auto = false;
            g.context_compaction.open = None;
            g.context_compaction.begin_compact();
            cx.notify();
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.as_str();
            if key == "enter" || key == "space" || key == " " {
                cx.stop_propagation();
                g.context_compaction.auto = false;
                g.context_compaction.open = None;
                g.context_compaction.begin_compact();
                cx.notify();
            }
        }))
        .child("Compact now");
    btn = if sk.clean { btn.bg(sk.card).text_color(sk.strong).shadow(card_shadow()) } else { btn.bg(sk.strong).text_color(sk.card) };
    if busy {
        btn = btn.opacity(0.45);
    } else if sk.clean {
        btn = btn.cursor_pointer().hover(|el| el.bg(hue(0xfafafaff)));
    } else {
        btn = btn.cursor_pointer().hover(|el| el.bg(hue(0x000000e0)));
    }
    btn.into_any_element()
}

fn popup(state: &ContextCompactionState, id: u16, sk: Skin) -> AnyElement {
    let Some(index) = state.entries.iter().position(|row| row.id == id) else { return div().into_any_element() };
    let t = bez((state.clock.saturating_sub(state.pop_at) as f32 / 160.).clamp(0., 1.), EASE);
    let width = 300. * (0.98 + 0.02 * t);
    let left = 8. + (300. - width) / 2.;
    let top = list_top(sk.clean) + index as f32 * ROW + ROW + 2. + state.scroll.offset().y.as_f32() - 3. * (1. - t);
    let summary = state.entries[index].kind == Kind::Summary;
    let body = if summary { summary_card(&state.entries[index], sk) } else { tools_card(&state.entries[index], sk) };
    div().absolute().left(px(left)).top(px(top)).w(px(width)).opacity(t).pt(px(10.)).pb(px(11.)).px(px(12.))
        .flex().flex_col().gap(px(6.)).rounded(px(10.)).bg(sk.card).shadow(pop_shadow()).child(body).into_any_element()
}

fn summary_card(row: &Entry, sk: Skin) -> AnyElement {
    let title = if row.count == 0 {
        "Summary".to_string()
    } else {
        format!("{} {} in one summary", row.count, if row.count == 1 { "entry" } else { "entries" })
    };
    let meta = if row.before > 0 {
        format!("{} → {}", fmt_tokens(row.before as f32), fmt_tokens(row.tokens as f32))
    } else {
        String::new()
    };
    let shown = row.folded.len().min(8);
    let mut list = div().w_full().flex().flex_col().gap(px(2.));
    for item in row.folded.iter().take(shown) {
        list = list.child(
            div().h(px(22.)).flex().items_center().gap(px(7.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.text)
                .child(row_icon(item.kind, item.label, kind_color(item.kind))).child(clip().flex_1().child(item.label))
                .child(token_num(fmt_tokens(item.tokens as f32), 12., sk).flex_shrink_0()),
        );
    }
    let mut body = div().w_full().flex().flex_col().gap(px(6.)).child(card_head(title, meta, sk)).child(list);
    if row.folded.len() > shown {
        body = body.child(div().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child(format!("and {} more", row.folded.len() - shown)));
    }
    body.into_any_element()
}

fn tools_card(row: &Entry, sk: Skin) -> AnyElement {
    div().w_full().flex().flex_col().gap(px(6.))
        .child(card_head(row.label.to_string(), format!("{} tokens", fmt_tokens(row.tokens as f32)), sk))
        .child(tool_grid(sk.card, sk.ink, sk.text, sk.text)).into_any_element()
}

fn card_head(title: String, meta: String, sk: Skin) -> AnyElement {
    div().w_full().flex().items_baseline().gap(px(8.))
        .child(clip().flex_1().text_size(px(13.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM).text_color(sk.ink).child(title))
        .child(token_num(meta, 12., sk).flex_shrink_0()).into_any_element()
}

fn clip() -> Div {
    div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap()
}

fn token_num(text: String, size: f32, sk: Skin) -> Div {
    div().flex_none().text_size(px(size)).line_height(px(16.)).text_color(sk.muted).font_features(nums()).whitespace_nowrap().child(text)
}
