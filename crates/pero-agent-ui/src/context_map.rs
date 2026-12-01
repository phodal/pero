//! Context Map — what fills an agent's window, as a living treemap.
//!
//! The gallery calls `tick` every 50ms. While `auto` is set, the clock follows
//! the affectUI demo: a 25s loop, "Compacting" from 13.8s to 16s, compaction
//! (Before/After) from 15.9s, and Before selected from 17.3s to 20.9s. Tile
//! sizes ease with time constant 110ms. A click sets `auto` to false.

macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
use std::cell::RefCell;
use std::sync::Arc;
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::context_map_mark::{self as marks, Mark, Sig};
use super::gallery::Gallery;
use crate::look::Look;

const TICK_MS: u32 = 50;
const LOOP_MS: u32 = 25_000;
const COMPACT_MS: u32 = 14_400;
const SQUEEZE_MS: u32 = 1_200;
const COMPACTING_FROM: u32 = 13_800;
const COMPACTING_TO: u32 = 16_000;
const COMPACTION_MS: u32 = 15_900;
const BEFORE_FROM: u32 = 17_300;
const BEFORE_TO: u32 = 20_900;
const AREA_H: f32 = 280.;
const GAP: f32 = 3.;
const FREE: &str = "__free";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { System, Tools, Memory, File, Chat, Result, Summary }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate { Kept, Summarized, Dropped, Summary }
#[derive(Clone, Copy)]
enum Grow { Fixed(f32), Ease { target: f32, dur: u32 }, Linear { base: f32, rate: f32, origin: u32 } }

#[derive(Clone, Copy)]
struct Part {
    id: &'static str, label: &'static str, kind: Kind, from: u32, grow: Grow,
    until: bool, drop: bool, detail: &'static str, items: &'static [&'static str], mark: Mark,
}
#[derive(Clone, Copy)]
struct Agent { name: &'static str, model: &'static str, mark: Mark, limit: f32, parts: &'static [Part] }
#[derive(Clone, Copy)]
struct Block {
    id: &'static str, label: &'static str, kind: Kind, tokens: f32, detail: &'static str,
    items: &'static [&'static str], mark: Mark, drop: bool, until: bool,
}
#[derive(Clone, Copy)]
struct Rect { x: f32, y: f32, w: f32, h: f32 }
#[derive(Clone, Copy)]
struct Cell { id: &'static str, rect: Rect, shown: f32 }
#[derive(Clone, Copy)]
struct Skin {
    clean: bool, card: u32, tray: u32, strong: u32, ink: u32, text: u32, muted: u32, faint: u32,
    line: u32, accent: u32, hover: u32, pct: u32, high: u32, high_bg: u32, full: u32, full_bg: u32,
    summary_bg: u32, summary_ink: u32, free_edge: u32, shine: u32,
}
#[derive(Clone, Copy)]
struct FateSnap { before: f32, after: f32, kept_n: u16, kept: f32, sum_n: u16, sum: f32, drop_n: u16, drop: f32, into: f32 }
#[derive(Clone, Copy)]
struct Roll { id: &'static str, key: u8, prev: u8, at: u32 }
#[derive(Clone, Copy)]
struct LabelRow { id: &'static str, name: f32, tok: f32, kind: f32, tile: f32 }
struct LabelMem { at: u32, rows: Vec<LabelRow> }

const EMPTY: &[&str] = &[];
const TOOLS: &[&str] = &["GitHub", "Terminal", "Search", "Read file", "Edit file", "Browser", "Vercel", "Sentry", "Stripe", "Slack", "Datadog", "PostHog"];
const SCOUT_TOOLS: &[&str] = &["GitHub", "Search", "Read file", "Terminal", "Browser"];
const TRIAGE_TOOLS: &[&str] = &["Stripe", "HubSpot", "Notion", "Slack", "Search"];

const fn fixed(n: f32) -> Grow { Grow::Fixed(n) }
const fn grow(target: f32, dur: u32) -> Grow { Grow::Ease { target, dur } }
const fn linear(base: f32, rate: f32, origin: u32) -> Grow { Grow::Linear { base, rate, origin } }
const fn piece(id: &'static str, label: &'static str, kind: Kind, from: u32, grow: Grow, until: bool, drop: bool, detail: &'static str, items: &'static [&'static str], mark: Mark) -> Part {
    Part { id, label, kind, from, grow, until, drop, detail, items, mark }
}

const FIXER: [Part; 13] = [
    piece("system", "System prompt", Kind::System, 0, fixed(6_200.), false, false, "Coding agent instructions and repo rules", EMPTY, Mark::None),
    piece("tools", "Tool definitions", Kind::Tools, 0, fixed(14_800.), false, false, "", TOOLS, Mark::None),
    piece("memory", "Project memory", Kind::Memory, 0, fixed(9_400.), false, false, "Notes from earlier sessions in this repo", EMPTY, Mark::None),
    piece("spec", "checkout.spec.ts", Kind::File, 800, grow(8_200., 800), false, false, "Read at 0:09", EMPTY, Mark::None),
    piece("payment", "payment.ts", Kind::File, 2_200, grow(17_600., 800), false, false, "Read at 0:24", EMPTY, Mark::None),
    piece("chat", "Chat", Kind::Chat, 1_200, linear(2_000., 3_100., 1_200), true, false, "41 turns with you and the agent", EMPTY, Mark::None),
    piece("run1", "Test run · 20×", Kind::Result, 4_400, grow(22_400., 800), true, false, "18 passed, 2 failed", EMPTY, Mark::None),
    piece("mock", "stripe.ts (mock)", Kind::File, 5_800, grow(11_800., 800), false, false, "Read at 0:48", EMPTY, Mark::Stripe),
    piece("search", "Search results", Kind::Result, 7_200, grow(15_600., 800), true, true, "\"confirmPayment\" in 14 files", EMPTY, Mark::None),
    piece("receipt", "receipt.tsx", Kind::File, 8_800, grow(23_800., 800), false, false, "Read at 1:32", EMPTY, Mark::None),
    piece("run2", "Test run · 20×", Kind::Result, 10_600, grow(21_200., 800), true, false, "20 passed", EMPTY, Mark::None),
    piece("summary", "Summary", Kind::Summary, COMPACT_MS, grow(8_600., SQUEEZE_MS), false, false, "The chat and old tool results, squeezed", EMPTY, Mark::None),
    piece("chat2", "Chat", Kind::Chat, 16_200, linear(1_200., 1_400., 16_200), false, false, "Since the summary", EMPTY, Mark::None),
];
const SCOUT: [Part; 13] = [
    piece("system", "System prompt", Kind::System, 0, fixed(5_200.), false, false, "Read-only explorer, map before you change", EMPTY, Mark::None),
    piece("tools", "Tool definitions", Kind::Tools, 0, fixed(9_800.), false, false, "", SCOUT_TOOLS, Mark::None),
    piece("memory", "Project memory", Kind::Memory, 0, fixed(7_400.), false, false, "The last refactor's notes", EMPTY, Mark::None),
    piece("api", "src/api/", Kind::File, 800, grow(62_000., 1_200), false, false, "38 files read at 0:12", EMPTY, Mark::None),
    piece("chat", "Chat", Kind::Chat, 1_200, linear(1_500., 2_450., 1_200), true, false, "12 turns with you and the agent", EMPTY, Mark::None),
    piece("billing", "src/billing/", Kind::File, 2_400, grow(88_000., 1_200), false, false, "51 files read at 0:40", EMPTY, Mark::None),
    piece("grep", "Search results", Kind::Result, 3_400, grow(38_000., 800), true, true, "\"useSession\" in 212 files", EMPTY, Mark::None),
    piece("web", "src/web/", Kind::File, 4_600, grow(104_000., 1_200), false, false, "73 files read at 1:18", EMPTY, Mark::None),
    piece("ui", "packages/ui/", Kind::File, 7_000, grow(71_000., 1_200), false, false, "64 files read at 2:05", EMPTY, Mark::None),
    piece("deps", "Dependency graph", Kind::Result, 9_600, grow(46_000., 800), true, false, "1,240 imports between 9 packages", EMPTY, Mark::None),
    piece("cover", "Test coverage", Kind::Result, 11_400, grow(18_000., 800), true, false, "71% lines, 4 packages under 50%", EMPTY, Mark::None),
    piece("summary", "Summary", Kind::Summary, COMPACT_MS, grow(21_000., SQUEEZE_MS), false, false, "The chat and old tool results, squeezed", EMPTY, Mark::None),
    piece("chat2", "Chat", Kind::Chat, 16_200, linear(1_200., 2_400., 16_200), false, false, "Since the summary", EMPTY, Mark::None),
];
const TRIAGE: [Part; 12] = [
    piece("system", "System prompt", Kind::System, 0, fixed(4_800.), false, false, "Support agent tone and refund rules", EMPTY, Mark::None),
    piece("tools", "Tool definitions", Kind::Tools, 0, fixed(11_200.), false, false, "", TRIAGE_TOOLS, Mark::None),
    piece("memory", "Support playbook", Kind::Memory, 0, fixed(6_400.), false, false, "How refunds were handled before", EMPTY, Mark::None),
    piece("policy", "Refund policy", Kind::File, 800, grow(12_400., 800), false, false, "From Notion, read at 0:06", EMPTY, Mark::Notion),
    piece("chat", "Chat", Kind::Chat, 1_200, linear(1_500., 2_080., 1_200), true, false, "4 tickets so far", EMPTY, Mark::None),
    piece("t4821", "Ticket #4821", Kind::Result, 2_200, grow(9_200., 800), true, false, "Charged twice for the annual plan", EMPTY, Mark::None),
    piece("charges", "Stripe charges", Kind::Result, 3_800, grow(14_600., 800), true, false, "18 charges for 3 customers", EMPTY, Mark::Stripe),
    piece("contact", "HubSpot contact", Kind::Result, 5_600, grow(8_800., 800), true, false, "Acme Inc., 3 open deals", EMPTY, Mark::Hubspot),
    piece("orders", "Order history", Kind::Result, 7_400, grow(10_600., 800), true, true, "Last 24 months", EMPTY, Mark::None),
    piece("t4830", "Ticket #4830", Kind::Result, 9_400, grow(16_400., 800), true, false, "Refund after the trial ended", EMPTY, Mark::None),
    piece("summary", "Summary", Kind::Summary, COMPACT_MS, grow(7_200., SQUEEZE_MS), false, false, "Tickets handled so far, squeezed", EMPTY, Mark::None),
    piece("chat2", "Chat", Kind::Chat, 16_200, linear(1_000., 1_200., 16_200), false, false, "Since the summary", EMPTY, Mark::None),
];
const AGENTS: [Agent; 3] = [
    Agent { name: "Checkout fixer", model: "Opus 5.5", mark: Mark::Claude, limit: 200_000., parts: &FIXER },
    Agent { name: "Codebase scout", model: "Gemini Pro", mark: Mark::Gemini, limit: 500_000., parts: &SCOUT },
    Agent { name: "Support triage", model: "GPT-5", mark: Mark::Gpt, limit: 128_000., parts: &TRIAGE },
];

pub(super) struct ContextMapState {
    pub(super) auto: bool,
    clock_ms: u32,
    motion_ms: u32,
    agent: usize,
    menu: bool,
    manual: Option<bool>,
    pinned: Option<&'static str>,
    hover: Option<&'static str>,
    order: Vec<&'static str>,
    shown: Vec<(&'static str, f32)>,
    focus: RefCell<Option<FocusHandle>>,
    menu_at: u32,
    chev_at: u32,
    chev_open: bool,
    chev_ready: bool,
    tip_id: Option<&'static str>,
    tip_at: u32,
    fate_key: u8,
    fate_prev: u8,
    fate_at: u32,
    snap: FateSnap,
    status_on: bool,
    status_at: u32,
    compare_on: bool,
    compare_at: u32,
    before_on: bool,
    before_at: u32,
    rolls: Vec<Roll>,
    labels: RefCell<LabelMem>,
}

impl ContextMapState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true, clock_ms: 0, motion_ms: 0, agent: 0, menu: false, manual: None, pinned: None, hover: None,
            order: Vec::new(), shown: Vec::new(), focus: RefCell::new(None), menu_at: 0, chev_at: 0, chev_open: false, chev_ready: false,
            tip_id: None, tip_at: 0, fate_key: 0, fate_prev: 0, fate_at: 0, snap: FateSnap { before: 0., after: 0., kept_n: 0, kept: 0., sum_n: 0, sum: 0., drop_n: 0, drop: 0., into: 0. },
            status_on: false, status_at: 0, compare_on: false, compare_at: 0, before_on: false, before_at: 0, rolls: Vec::new(),
            labels: RefCell::new(LabelMem { at: u32::MAX, rows: Vec::new() }),
        };
        state.glide();
        state
    }

    pub(super) fn tick(&mut self) {
        self.motion_ms = self.motion_ms.saturating_add(TICK_MS);
        if self.fate_key == 1 { self.snap = self.fate_now(); }
        if self.auto {
            let next = self.clock_ms.saturating_add(TICK_MS);
            if next > LOOP_MS { self.clock_ms = 0; self.manual = None; } else { self.clock_ms = next; }
        }
        self.glide();
    }

    fn close_menu(&mut self) {
        if !self.menu { return; }
        self.menu = false;
        self.chev_open = false;
        self.chev_ready = true;
        self.chev_at = self.motion_ms;
        self.menu_at = self.motion_ms;
    }

    fn toggle_menu(&mut self) {
        self.auto = false;
        self.menu = !self.menu;
        self.chev_open = self.menu;
        self.chev_ready = true;
        self.chev_at = self.motion_ms;
        self.menu_at = self.motion_ms;
    }

    fn hot(&self) -> Option<&'static str> {
        match self.hover { Some(id) if id != FREE => Some(id), _ => self.pinned }
    }

    fn retip(&mut self) {
        let hot = self.hot();
        if hot != self.tip_id { self.tip_id = hot; self.tip_at = self.motion_ms; }
    }

    fn fate_now(&self) -> FateSnap {
        let before = blocks(self.agent, COMPACT_MS);
        let live = blocks(self.agent, self.clock_ms);
        let kept = fate_sum(&before, Fate::Kept);
        let summarized = fate_sum(&before, Fate::Summarized);
        let dropped = fate_sum(&before, Fate::Dropped);
        FateSnap {
            before: before.iter().map(|block| block.tokens).sum(), after: live.iter().map(|block| block.tokens).sum(),
            kept_n: kept.0 as u16, kept: kept.1, sum_n: summarized.0 as u16, sum: summarized.1, drop_n: dropped.0 as u16, drop: dropped.1,
            into: live.iter().find(|block| block.id == "summary").map(|block| block.tokens).unwrap_or(0.),
        }
    }

    fn suffix_key(&self, id: &str) -> u8 {
        if !self.showing_before() { return 0; }
        let Some(part) = self.agent().parts.iter().find(|part| part.id == id) else { return 0; };
        if size_of(part, COMPACT_MS) <= 40. { return 0; }
        if part.drop { 3 } else if part.until { 2 } else { 1 }
    }

    fn sync_rolls(&mut self) {
        let ids = self.order.clone();
        for id in ids {
            let key = self.suffix_key(id);
            if let Some(roll) = self.rolls.iter_mut().find(|roll| roll.id == id) {
                if roll.key != key { roll.prev = roll.key; roll.key = key; roll.at = self.motion_ms; }
            } else {
                self.rolls.push(Roll { id, key, prev: key, at: 0 });
            }
        }
        self.rolls.retain(|roll| self.order.iter().any(|id| *id == roll.id));
    }

    fn phase(&mut self) {
        let now = self.motion_ms;
        let status = self.compacting();
        if status != self.status_on { self.status_on = status; self.status_at = now; }
        let compare = self.compaction_on();
        if compare != self.compare_on { self.compare_on = compare; self.compare_at = now; }
        let before = self.showing_before();
        if before != self.before_on { self.before_on = before; self.before_at = now; }
        let key = if compare { 1 } else { 0 };
        if key != self.fate_key { self.fate_prev = self.fate_key; self.fate_key = key; self.fate_at = now; }
        self.sync_rolls();
        self.retip();
    }

    fn agent(&self) -> &'static Agent { &AGENTS[self.agent] }
    fn compacting(&self) -> bool { (COMPACTING_FROM..COMPACTING_TO).contains(&self.clock_ms) }
    fn compaction_on(&self) -> bool { self.clock_ms >= COMPACTION_MS }
    fn showing_before(&self) -> bool {
        if !self.compaction_on() { return false; }
        self.manual.unwrap_or((BEFORE_FROM..BEFORE_TO).contains(&self.clock_ms))
    }
    fn shown_of(&self, id: &str) -> f32 { self.shown.iter().find(|slot| slot.0 == id).map(|slot| slot.1).unwrap_or(0.) }

    fn glide(&mut self) {
        let ms = if self.showing_before() { COMPACT_MS } else { self.clock_ms };
        let view = blocks(self.agent, ms);
        let ids: Vec<&str> = view.iter().map(|block| block.id).collect();
        for (index, id) in ids.iter().copied().enumerate() {
            if self.order.contains(&id) { continue; }
            let mut at = 0;
            for prev in ids[..index].iter().rev() {
                if let Some(pos) = self.order.iter().position(|kept| kept == prev) { at = pos + 1; break; }
            }
            self.order.insert(at, id);
        }
        let used: f32 = view.iter().map(|block| block.tokens).sum();
        let mut targets: Vec<(&str, f32)> = Vec::with_capacity(self.order.len() + 1);
        for id in &self.order {
            let tokens = view.iter().find(|block| block.id == *id).map(|block| block.tokens).unwrap_or(0.);
            targets.push((*id, tokens));
        }
        targets.push((FREE, (self.agent().limit - used).max(0.)));
        let step = 1. - (-(TICK_MS as f32) / 110.).exp();
        for (id, target) in &targets {
            if let Some(index) = self.shown.iter().position(|slot| slot.0 == *id) {
                let current = self.shown[index].1;
                self.shown[index].1 = if (*target - current).abs() < 1. { *target } else { current + (*target - current) * step };
            } else {
                self.shown.push((*id, *target * step));
            }
        }
        self.shown.retain(|slot| targets.iter().any(|target| target.0 == slot.0));
        self.order.retain(|id| {
            let target = targets.iter().find(|item| item.0 == *id).map(|item| item.1).unwrap_or(0.);
            let shown = self.shown.iter().find(|slot| slot.0 == *id).map(|slot| slot.1).unwrap_or(0.);
            target != 0. || shown != 0.
        });
        if self.pinned.is_some_and(|id| !self.order.contains(&id)) { self.pinned = None; }
        if self.hover.is_some_and(|id| id != FREE && !self.order.contains(&id)) { self.hover = None; }
        self.phase();
    }
}

fn ease_out(x: f32) -> f32 { let x = x.clamp(0., 1.); 1. - (1. - x).powi(3) }

fn size_of(part: &Part, ms: u32) -> f32 {
    if ms < part.from { return 0.; }
    let at = if part.until { ms.min(COMPACT_MS) } else { ms };
    let mut size = match part.grow {
        Grow::Fixed(n) => n,
        Grow::Ease { target, dur } => target * ease_out((at - part.from) as f32 / dur as f32),
        Grow::Linear { base, rate, origin } => base + (at as f32 - origin as f32).max(0.) / 1000. * rate,
    };
    if part.until && ms > COMPACT_MS { size *= 1. - ease_out((ms - COMPACT_MS) as f32 / SQUEEZE_MS as f32); }
    size
}

fn blocks(agent: usize, ms: u32) -> Vec<Block> {
    let mut out = Vec::new();
    for part in AGENTS[agent].parts {
        let size = size_of(part, ms);
        if size > 40. {
            out.push(Block { id: part.id, label: part.label, kind: part.kind, tokens: size.round(), detail: part.detail, items: part.items, mark: part.mark, drop: part.drop, until: part.until });
        }
    }
    out
}

fn part_block(agent: usize, id: &str) -> Option<Block> {
    AGENTS[agent].parts.iter().find(|part| part.id == id).map(|part| Block {
        id: part.id, label: part.label, kind: part.kind, tokens: 0., detail: part.detail, items: part.items, mark: part.mark, drop: part.drop, until: part.until,
    })
}
fn find_block(blocks: &[Block], id: &str) -> Option<Block> { blocks.iter().copied().find(|block| block.id == id) }
fn class_fate(block: &Block) -> Fate { if block.drop { Fate::Dropped } else if block.until { Fate::Summarized } else { Fate::Kept } }
fn visible_fate(state: &ContextMapState, id: &str, block: &Block, before: &[Block]) -> Option<Fate> {
    if !state.compaction_on() { return None; }
    if state.showing_before() {
        if before.iter().any(|item| item.id == id) { Some(class_fate(block)) } else { None }
    } else if id == "summary" { Some(Fate::Summary) } else { None }
}
fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::System => "System prompt", Kind::Tools => "Tools", Kind::Memory => "Memory", Kind::File => "File",
        Kind::Chat => "Chat", Kind::Result => "Tool result", Kind::Summary => "Summary",
    }
}
fn format_tokens(value: f32) -> String {
    let t = if value.is_finite() { value.max(0.) } else { 0. };
    if t >= 999_500. {
        let text = if t >= 9_950_000. { format!("{:.0}", t / 1_000_000.) } else { format!("{:.1}", t / 1_000_000.) };
        format!("{}M", text.strip_suffix(".0").unwrap_or(&text))
    } else if t >= 100_000. {
        format!("{}k", (t / 1_000.).round() as i64)
    } else if t >= 1_000. {
        let text = format!("{:.1}", t / 1_000.);
        format!("{}k", text.strip_suffix(".0").unwrap_or(&text))
    } else {
        format!("{}", t.round() as i64)
    }
}
fn format_share(tokens: f32, limit: f32) -> String {
    let text = format!("{:.1}", (tokens / limit * 1_000.).round() / 10.);
    text.strip_suffix(".0").unwrap_or(&text).to_string()
}
fn hue(color: u32) -> Hsla { rgba(color).into() }
fn nums() -> FontFeatures { FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(x), px(y), color).blur_radius(px(blur)).spread_radius(px(spread))
}
fn inset(spread: f32, color: u32) -> BoxShadow { shade(0., 0., 0., spread, hue(color)).inset() }
fn layers(spec: &[(f32, f32, f32, f32, u32)]) -> Vec<BoxShadow> {
    spec.iter().map(|&(x, y, blur, spread, color)| shade(x, y, blur, spread, hue(color))).collect()
}
fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean { layers(&[(0., 0., 0., 0.5, 0x0000_000f), (0., 1., 1., -1., 0x0000_001a), (0., 1., 2., 0., 0x0000_000d)]) }
    else { layers(&[(0., 0., 0., 1., 0xecececff), (0., 1., 2., 0., 0x0000_000a)]) }
}
fn button_hover(clean: bool) -> Vec<BoxShadow> {
    if clean { layers(&[(0., 0., 0., 0.5, 0x0000_0017), (0., 1., 1., -1., 0x0000_001f), (0., 1., 3., 0., 0x0000_0012)]) }
    else { layers(&[(0., 0., 0., 1., 0xe2e2e2ff), (0., 1., 3., 0., 0x0000_0012)]) }
}
fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean { layers(&[(0., 0., 0., 0.5, 0x0000_0014), (0., 12., 28., -10., 0x0000_002e), (0., 1., 2., 0., 0x0000_000d)]) }
    else { layers(&[(0., 0., 0., 1., 0xecececff), (0., 16., 36., -12., 0x0000_0038)]) }
}
fn emphasis(clean: bool) -> FontWeight { if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD } }
fn dim(clean: bool, a: f32, b: f32) -> f32 { if clean { a } else { b } }

fn skin(look: Look) -> Skin {
    if look == Look::Clean {
        Skin { clean: true, card: 0xffff_ffff, tray: 0, strong: 0x0000_00ff, ink: 0x0000_00e0, text: 0x0000_009c, muted: 0x0000_0073, faint: 0x0000_0045, line: 0x0000_000f, accent: 0x0060_e2c3, hover: 0x0000_000b, pct: 0x0000_000d, high: 0xb25e_00ff, high_bg: 0xff9c_0024, full: 0xd724_00da, full_bg: 0xf52b_0018, summary_bg: 0x5fc8_8a21, summary_ink: 0x1667_3bff, free_edge: 0x0000_0024, shine: 0x0000_0038 }
    } else {
        Skin { clean: false, card: 0xffff_ffff, tray: 0xf0f0_f0ff, strong: 0x1717_17ff, ink: 0x1717_17ff, text: 0x6b6b_6bff, muted: 0x8a8a_8aff, faint: 0xb8b8_b8ff, line: 0xecec_ecff, accent: 0x4fb0_feff, hover: 0x0000_000d, pct: 0xffff_ffff, high: 0xb25e_00ff, high_bg: 0xffec_d6ff, full: 0xc432_0aff, full_bg: 0xfde3_dfff, summary_bg: 0xddf2_e6ff, summary_ink: 0x1e8a_4fff, free_edge: 0xd6d6_d6ff, shine: 0xb8b8_b8ff }
    }
}
fn kind_paint(kind: Kind, clean: bool) -> (u32, u32, u32) {
    let rows: [[u32; 3]; 7] = if clean {
        [[0x0000_000d, 0x0000_001c, 0x0000_009c], [0x14b3_f016, 0x14b3_f047, 0x0865_8cff], [0xa651_f01a, 0xa651_f04d, 0x8a35_d6ff], [0x0060_e214, 0x0060_e242, 0x0070_d6ff], [0xa651_f017, 0xa651_f047, 0x8a35_d6ff], [0xf28a_2e21, 0xf28a_2e5c, 0xb25e_00ff], [0x5fc8_8a21, 0x5fc8_8a57, 0x1667_3bff]]
    } else {
        [[0xf3f3_f3ff, 0xe1e1_e1ff, 0x5c5c_5cff], [0xe2f3_f9ff, 0xa6d7_eaff, 0x0865_8cff], [0xf3ec_fcff, 0xd4bd_f0ff, 0x8a35_d6ff], [0xe6f3_fdff, 0xa9d3_f5ff, 0x0190_feff], [0xf1ea_faff, 0xb98a_f0ff, 0x8a35_d6ff], [0xffec_d6ff, 0xffb3_5cff, 0xb25e_00ff], [0xddf2_e6ff, 0x9fd9_b7ff, 0x1e8a_4fff]]
    };
    let index = match kind { Kind::System => 0, Kind::Tools => 1, Kind::Memory => 2, Kind::File => 3, Kind::Chat => 4, Kind::Result => 5, Kind::Summary => 6 };
    (rows[index][0], rows[index][1], rows[index][2])
}
fn ink_mix(ink: u32) -> u32 { (ink & 0xffff_ff00) | 0x8c }
fn row_text(text: impl Into<String>, h: f32, size: f32, weight: FontWeight, color: Hsla) -> AnyElement {
    div().h(px(h)).flex().items_center().line_height(px(h)).text_size(px(size)).font_weight(weight).text_color(color).child(text.into()).into_any_element()
}
fn pill(text: impl Into<String>, h: f32, pad_x: f32, size: f32, weight: FontWeight, color: Hsla, bg: Hsla, radius: f32, full: bool) -> Div {
    let el = div().h(px(h)).px(px(pad_x)).flex().items_center().justify_center().line_height(px(h)).text_size(px(size)).font_weight(weight).text_color(color).text_center().bg(bg).child(text.into());
    if full { el.rounded_full() } else { el.rounded(px(radius)) }
}
fn treemap_mark(color: u32) -> AnyElement {
    let ink = hue(color);
    div().w(px(16.)).h(px(16.)).relative().flex_shrink_0()
        .child(div().absolute().left(px(1.8)).top(px(1.8)).w(px(7.)).h(px(12.4)).rounded(px(1.6)).bg(ink))
        .child(div().absolute().left(px(10.)).top(px(1.8)).w(px(4.2)).h(px(6.)).rounded(px(1.4)).bg(ink).opacity(0.6))
        .child(div().absolute().left(px(10.)).top(px(9.)).w(px(4.2)).h(px(5.2)).rounded(px(1.4)).bg(ink).opacity(0.3))
        .into_any_element()
}
fn limit_chip(limit: f32, sk: Skin) -> AnyElement {
    pill(format_tokens(limit), dim(sk.clean, 18., 20.), dim(sk.clean, 6., 7.), dim(sk.clean, 11., 12.), FontWeight::MEDIUM, hue(sk.text), hue(sk.hover), 4., !sk.clean).font_features(nums()).flex_shrink_0().into_any_element()
}
fn place(items: &[(usize, f32)], rect: Rect, out: &mut [Rect]) {
    if items.is_empty() { return; }
    if items.len() == 1 { out[items[0].0] = rect; return; }
    let total = items.iter().map(|item| item.1).sum::<f32>().max(1.);
    let mut acc = 0.;
    let mut cut = 1;
    let mut index = 0;
    while index < items.len() - 1 {
        acc += items[index].1;
        cut = index + 1;
        if acc >= total / 2. { break; }
        index += 1;
    }
    let share = items[..cut].iter().map(|item| item.1).sum::<f32>() / total;
    if rect.w >= rect.h {
        let w = rect.w * share;
        place(&items[..cut], Rect { x: rect.x, y: rect.y, w, h: rect.h }, out);
        place(&items[cut..], Rect { x: rect.x + w, y: rect.y, w: rect.w - w, h: rect.h }, out);
    } else {
        let h = rect.h * share;
        place(&items[..cut], Rect { x: rect.x, y: rect.y, w: rect.w, h }, out);
        place(&items[cut..], Rect { x: rect.x, y: rect.y + h, w: rect.w, h: rect.h - h }, out);
    }
}
fn layout(values: &[f32], area: Rect) -> Vec<Rect> {
    let mut out = vec![Rect { x: 0., y: 0., w: 0., h: 0. }; values.len()];
    let items: Vec<(usize, f32)> = values.iter().copied().enumerate().collect();
    place(&items, area, &mut out);
    out
}
fn cells_of(state: &ContextMapState, area_w: f32) -> Vec<Cell> {
    let mut ids = Vec::new();
    let mut values = Vec::new();
    for id in &state.order {
        let value = state.shown_of(id);
        if value > 0.5 { ids.push(*id); values.push(value); }
    }
    let free = state.shown_of(FREE);
    if free > 0.5 { ids.push(FREE); values.push(free); }
    let rects = layout(&values, Rect { x: 3., y: 3., w: (area_w - 6.).max(1.), h: AREA_H - 6. });
    ids.into_iter().zip(rects).zip(values).map(|((id, rect), shown)| Cell { id, rect, shown }).collect()
}
fn pause(state: &mut ContextMapState) { state.auto = false; state.close_menu(); }

fn focus_of(state: &ContextMapState, cx: &mut Context<Gallery>) -> FocusHandle {
    if state.focus.borrow().is_none() { *state.focus.borrow_mut() = Some(cx.focus_handle()); }
    state.focus.borrow().clone().unwrap()
}

fn approach(current: f32, target: f32, step: f32, jump: bool) -> f32 {
    if jump || (target - current).abs() < 0.01 { target } else { current + (target - current) * step }
}

fn label_rows(state: &ContextMapState, cells: &[Cell], view: &[Block], before: &[Block]) -> Vec<LabelRow> {
    let (jump, at) = { let mem = state.labels.borrow(); (mem.at == u32::MAX, mem.at) };
    let dt = if jump { 10_000. } else { state.motion_ms.saturating_sub(at) as f32 };
    let fade = (dt / 220.).min(1.);
    let dim_step = (dt / 200.).min(1.);
    let previous = state.labels.borrow().rows.clone();
    let mut rows = Vec::with_capacity(cells.len());
    for cell in cells {
        let show_name = cell.rect.w >= 54. && cell.rect.h >= 28.;
        let show_tok = show_name && cell.rect.h >= 44.;
        let show_kind = show_tok && cell.rect.w >= 120. && cell.id != FREE;
        let dropped = cell.id != FREE && find_block(view, cell.id).or_else(|| part_block(state.agent, cell.id)).is_some_and(|block| visible_fate(state, cell.id, &block, before) == Some(Fate::Dropped));
        let tile_target = if dropped { 0.42 } else if state.hover.is_some_and(|hot| hot != cell.id) { 0.55 } else { 1. };
        let prior = previous.iter().find(|row| row.id == cell.id);
        rows.push(LabelRow {
            id: cell.id,
            name: approach(prior.map(|row| row.name).unwrap_or(0.), if show_name { 1. } else { 0. }, fade, jump),
            tok: approach(prior.map(|row| row.tok).unwrap_or(0.), if show_tok { 1. } else { 0. }, fade, jump),
            kind: approach(prior.map(|row| row.kind).unwrap_or(0.), if show_kind { 1. } else { 0. }, fade, jump),
            tile: approach(prior.map(|row| row.tile).unwrap_or(1.), tile_target, dim_step, jump),
        });
    }
    let mut mem = state.labels.borrow_mut();
    mem.at = state.motion_ms;
    mem.rows = rows.clone();
    rows
}

fn row_of(rows: &[LabelRow], id: &'static str) -> LabelRow {
    rows.iter().copied().find(|row| row.id == id).unwrap_or(LabelRow { id, name: 1., tok: 1., kind: 0., tile: 1. })
}

fn logo(child: AnyElement, side: f32, radius: f32, sk: Skin) -> AnyElement {
    div().size(px(side)).rounded(px(radius)).flex().items_center().justify_center().flex_shrink_0().bg(hue(sk.card)).shadow(card_shadow(sk.clean)).child(child).into_any_element()
}

fn shine(text: String, sk: Skin, phase: f32) -> AnyElement {
    let count = text.chars().count().max(1) as f32;
    let start = (2. / 3.) * (1. - phase);
    let mut row = div().flex().items_center().font_weight(emphasis(sk.clean)).text_color(hue(sk.ink));
    for (index, ch) in text.chars().enumerate() {
        let at = start + (index as f32 + 0.5) / count / 3.;
        let band = (1. - (at - 0.5).abs() / 0.12).clamp(0., 1.);
        row = row.child(div().text_color(hue(marks::mix(sk.ink, sk.shine, band))).child(ch.to_string()));
    }
    row.into_any_element()
}

fn stack_roll(current: AnyElement, previous: AnyElement, at: u32, now: u32, h: f32, clean: bool) -> AnyElement {
    let age = now.saturating_sub(at) as f32;
    let ein = marks::ease_look(clean, (age / 340.).min(1.));
    let eout = marks::ease_look(clean, (age / 300.).min(1.));
    div().relative().h(px(h)).overflow_hidden()
        .child(div().absolute().top(px(-0.8 * h * eout)).h(px(h)).flex().items_center().opacity((1. - eout).max(0.001)).child(previous))
        .child(div().absolute().top(px(0.8 * h * (1. - ein))).h(px(h)).flex().items_center().opacity(ein.max(0.001)).child(current))
        .into_any_element()
}

fn suffix_text(key: u8, kind: Kind) -> String {
    match key {
        1 => "· kept".to_string(),
        2 => "· summarized".to_string(),
        3 => "· dropped".to_string(),
        _ => format!("· {}", kind_name(kind)),
    }
}

pub(super) fn context_map_view(state: &ContextMapState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look);
    let area_w = if sk.clean { 680. } else { 672. };
    let live = blocks(state.agent, state.clock_ms);
    let before = blocks(state.agent, COMPACT_MS);
    let view = if state.showing_before() { before.clone() } else { live.clone() };
    let focus = focus_of(state, cx);
    let mut root = div().id("context-map").track_focus(&focus).tab_index(-1).relative().w(px(680.)).flex().flex_col().font_family("Inter")
        .text_size(px(dim(sk.clean, 13., 14.))).line_height(px(20.)).text_color(hue(sk.text))
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _: &MouseDownEvent, window, cx| {
            if let Some(handle) = g.context_map.focus.borrow().clone() { handle.focus(window, cx); }
            g.context_map.auto = false;
            cx.notify();
        }))
        .on_click(cx.listener(|g, _, _, cx| { pause(&mut g.context_map); cx.notify(); }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key.as_str() != "escape" { return; }
            let mut changed = false;
            if g.context_map.menu { g.context_map.close_menu(); changed = true; }
            if g.context_map.pinned.take().is_some() { changed = true; }
            if changed { g.context_map.retip(); cx.notify(); }
        }));
    if !sk.clean { root = root.p(px(4.)).rounded(px(20.)).bg(hue(sk.tray)); }
    root = root.child(bar(state, &view, sk, cx)).child(map_area(state, &view, &before, area_w, sk, cx)).child(fates(state, sk));
    if state.menu { root = root.child(agent_menu(state, sk, cx)); }
    root.into_any_element()
}

fn bar(state: &ContextMapState, view: &[Block], sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let used: f32 = view.iter().map(|block| block.tokens).sum();
    let phase = (state.motion_ms % 1100) as f32 / 1100.;
    let mut row = div().w_full().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(dim(sk.clean, 4., 6.)))
        .child(treemap_mark(sk.accent))
        .child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().font_weight(emphasis(sk.clean)).text_color(hue(sk.strong)).child("Context"))
        .child(agent_button(state, sk, cx));
    row = if sk.clean { row.mb(px(16.)) } else { row.pt(px(10.)).px(px(12.)).pb(px(12.)) };
    if state.status_on {
        let alpha = marks::ease_css((state.motion_ms.saturating_sub(state.status_at) as f32 / 240.).min(1.));
        row = row.child(status_chip(sk, (state.motion_ms / 100) % 8, alpha));
    }
    let mut sum = div().ml_auto().flex().items_center().gap(px(10.)).whitespace_nowrap().font_features(nums());
    if state.compare_on { sum = sum.child(compare(state, sk, cx)); }
    row.child(sum.child(usage(used, state.agent().limit, sk, phase)).child(percent_chip(used, state.agent().limit, sk))).into_any_element()
}

fn agent_button(state: &ContextMapState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let agent = state.agent();
    let h = dim(sk.clean, 28., 32.);
    let open = state.menu;
    let svg = dim(sk.clean, 14., 15.);
    let slot = 14.;
    let glyph = marks::brand(agent.mark, svg, hue(sk.ink), 1);
    let glyph = if svg > slot {
        let shift = (slot - svg) / 2.;
        div().size(px(slot)).relative().flex_shrink_0()
            .child(div().absolute().left(px(shift)).top(px(shift)).child(glyph))
            .into_any_element()
    } else {
        glyph
    };
    div().id("cmap-agent").h(px(h)).mt(px(dim(sk.clean, -4., -5.))).mb(px(dim(sk.clean, -4., -5.)))
        .pl(px(dim(sk.clean, 8., 11.))).pr(px(dim(sk.clean, 6., 8.))).flex().items_center().gap(px(7.)).flex_shrink_0()
        .rounded(px(if sk.clean { 8. } else { 999. })).bg(hue(sk.card))
        .shadow(if open { button_hover(sk.clean) } else { card_shadow(sk.clean) }).cursor_pointer()
        .hover({ let clean = sk.clean; move |el| el.shadow(button_hover(clean)) })
        .on_click(cx.listener(|g, _, _, cx| { cx.stop_propagation(); g.context_map.toggle_menu(); cx.notify(); }))
        .child(glyph)
        .child(row_text(agent.name, h, dim(sk.clean, 13., 14.), FontWeight::NORMAL, hue(sk.text)))
        .child(limit_chip(agent.limit, sk))
        .child(chevron_el(state, sk))
        .into_any_element()
}

fn chevron_el(state: &ContextMapState, sk: Skin) -> AnyElement {
    let size = dim(sk.clean, 12., 13.);
    let color = hue(sk.muted);
    if !state.chev_ready {
        return div().ml(px(-2.)).size(px(size)).flex_shrink_0().child(marks::chevron(false, size, color)).into_any_element();
    }
    let t = marks::ease_look(sk.clean, (state.motion_ms.saturating_sub(state.chev_at) as f32 / 180.).min(1.));
    let (up, down) = if state.chev_open { (t, 1. - t) } else { (1. - t, t) };
    let mut box_ = div().ml(px(-2.)).size(px(size)).relative().flex_shrink_0();
    if down > 0.02 { box_ = box_.child(div().absolute().inset_0().flex().items_center().justify_center().opacity(down).child(marks::chevron(false, size, color))); }
    if up > 0.02 { box_ = box_.child(div().absolute().inset_0().flex().items_center().justify_center().opacity(up).child(marks::chevron(true, size, color))); }
    box_.into_any_element()
}

fn status_chip(sk: Skin, step: u32, alpha: f32) -> AnyElement {
    let h = dim(sk.clean, 20., 24.);
    let chip = div().h(px(h)).pl(px(dim(sk.clean, 6., 8.))).pr(px(dim(sk.clean, 7., 10.))).flex().items_center().gap(px(5.)).flex_shrink_0()
        .bg(hue(sk.summary_bg)).opacity(alpha.max(0.001))
        .child(marks::spin(step, hue(sk.summary_ink)))
        .child(row_text("Compacting", h, dim(sk.clean, 11.5, 12.5), FontWeight::MEDIUM, hue(sk.summary_ink)));
    if sk.clean { chip.rounded(px(5.)) } else { chip.rounded_full() }.into_any_element()
}

fn compare(state: &ContextMapState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let before = state.showing_before();
    let alpha = marks::ease_css((state.motion_ms.saturating_sub(state.compare_at) as f32 / 280.).min(1.));
    let group = div().mt(px(-2.)).mb(px(-2.)).flex().gap(px(1.)).p(px(2.)).bg(hue(sk.hover)).opacity(alpha.max(0.001))
        .child(compare_button("Before", before, true, sk, cx)).child(compare_button("After", !before, false, sk, cx));
    if sk.clean { group.rounded(px(7.)) } else { group.rounded_full() }.into_any_element()
}

fn compare_button(label: &str, on: bool, before: bool, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let ink = hue(sk.ink);
    let mut button = pill(label.to_string(), dim(sk.clean, 20., 24.), 9., dim(sk.clean, 11.5, 12.5), FontWeight::MEDIUM, if on { ink } else { hue(sk.muted) }, if on { hue(sk.card) } else { hue(0) }, 5., !sk.clean).cursor_pointer();
    if on { button = button.shadow(card_shadow(sk.clean)); }
    button.id(if before { "cmap-before" } else { "cmap-after" }).hover(move |el| el.text_color(ink))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            pause(&mut g.context_map);
            g.context_map.manual = Some(before);
            g.context_map.glide();
            cx.notify();
        }))
        .into_any_element()
}

fn usage(used: f32, limit: f32, sk: Skin, phase: f32) -> AnyElement {
    div().flex().items_center().text_size(px(dim(sk.clean, 12., 13.))).line_height(px(dim(sk.clean, 16., 18.))).text_color(hue(sk.muted)).font_features(nums())
        .child(shine(format_tokens(used), sk, phase)).child(" / ").child(format_tokens(limit)).into_any_element()
}

fn percent_chip(used: f32, limit: f32, sk: Skin) -> AnyElement {
    let ratio = if limit > 0. { used / limit } else { 0. };
    let (bg, fg) = if ratio >= 0.95 { (sk.full_bg, sk.full) } else if ratio >= 0.8 { (sk.high_bg, sk.high) } else { (sk.pct, sk.text) };
    let mut chip = pill(format!("{}%", (ratio * 100.).round() as i32), dim(sk.clean, 20., 24.), dim(sk.clean, 6., 8.), dim(sk.clean, 11.5, 12.5), emphasis(sk.clean), hue(fg), hue(bg), 5., !sk.clean)
        .min_w(px(dim(sk.clean, 36., 44.))).font_features(nums()).flex_shrink_0();
    if !sk.clean { chip = chip.shadow(card_shadow(false)); }
    chip.into_any_element()
}

fn agent_menu(state: &ContextMapState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let t = marks::ease_look(sk.clean, (state.motion_ms.saturating_sub(state.menu_at) as f32 / 160.).min(1.));
    let width = dim(sk.clean, 250., 268.) * (0.96 + 0.04 * t);
    let mut menu = div().id("cmap-menu").absolute().left(px(dim(sk.clean, 84., 106.))).top(px(dim(sk.clean, 34., 50.) + dim(sk.clean, 3., 4.) * (1. - t)))
        .w(px(width)).opacity(t.max(0.001)).p(px(dim(sk.clean, 4., 5.))).flex().flex_col().gap(px(dim(sk.clean, 1., 2.)))
        .rounded(px(dim(sk.clean, 10., 16.))).bg(hue(sk.card)).shadow(card_shadow(sk.clean))
        .on_click(cx.listener(|g, _, _, cx| { cx.stop_propagation(); g.context_map.auto = false; cx.notify(); }));
    for (index, agent) in AGENTS.iter().enumerate() { menu = menu.child(agent_option(index, agent, index == state.agent, sk, cx)); }
    menu.into_any_element()
}

fn agent_option(index: usize, agent: &Agent, on: bool, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hover_bg = hue(sk.hover);
    let svg = dim(sk.clean, 13., 14.);
    div().id(format!("cmap-opt-{index}")).w_full().pt(px(dim(sk.clean, 6., 7.))).pr(px(dim(sk.clean, 8., 10.))).pb(px(dim(sk.clean, 6., 7.))).pl(px(dim(sk.clean, 6., 7.)))
        .flex().items_center().gap(px(dim(sk.clean, 9., 10.))).rounded(px(dim(sk.clean, 7., 11.))).bg(if on { hover_bg } else { hue(0) }).cursor_pointer()
        .hover(move |el| el.bg(hover_bg))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.context_map.auto = false;
            g.context_map.close_menu();
            if g.context_map.agent != index {
                if g.context_map.fate_key == 1 { let snap = g.context_map.fate_now(); g.context_map.snap = snap; }
                g.context_map.agent = index;
                g.context_map.clock_ms = 0;
                g.context_map.manual = None;
                g.context_map.glide();
            }
            cx.notify();
        }))
        .child(logo(marks::brand(agent.mark, svg, hue(sk.ink), 10 + index as u8), dim(sk.clean, 24., 28.), dim(sk.clean, 6., 8.), sk))
        .child(div().flex_1().min_w(px(0.)).flex().flex_col()
            .child(div().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(dim(sk.clean, 13., 14.))).line_height(px(dim(sk.clean, 17., 19.))).font_weight(emphasis(sk.clean)).text_color(hue(sk.ink)).child(agent.name))
            .child(div().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(dim(sk.clean, 11.5, 12.5))).line_height(px(dim(sk.clean, 15., 17.))).text_color(hue(sk.muted)).child(agent.model)))
        .child(limit_chip(agent.limit, sk))
        .into_any_element()
}

fn map_area(state: &ContextMapState, view: &[Block], before: &[Block], area_w: f32, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let cells = cells_of(state, area_w);
    let rows = label_rows(state, &cells, view, before);
    let mut layer = div().relative().w(px(area_w)).h(px(AREA_H)).rounded(px(dim(sk.clean, 10., 16.))).bg(hue(sk.card)).shadow(card_shadow(sk.clean));
    for cell in &cells {
        let row = row_of(&rows, cell.id);
        if cell.id == FREE {
            layer = layer.child(free_tile(*cell, view, state.agent().limit, row, state, sk, cx));
        } else if let Some(block) = find_block(view, cell.id).or_else(|| part_block(state.agent, cell.id)) {
            let script = find_block(view, cell.id).map(|item| item.tokens).unwrap_or(0.);
            let tokens = if script > 0. { script } else { cell.shown };
            layer = layer.child(block_tile(*cell, block, tokens, row, visible_fate(state, cell.id, &block, before), state.pinned == Some(cell.id), state, sk, cx));
        }
    }
    if let Some(tip) = tip(state, view, before, &cells, area_w, sk) { layer = layer.child(tip); }
    layer.into_any_element()
}

fn tile_box(rect: Rect, clean: bool) -> (f32, f32, f32, f32, f32) {
    let radius = dim(clean, 6., 9.).min(rect.w / 4.).min(rect.h / 4.).max(0.);
    (rect.x + GAP / 2., rect.y + GAP / 2., (rect.w - GAP).max(0.), (rect.h - GAP).max(0.), radius)
}
fn placed(rect: Rect, clean: bool) -> Div {
    let (left, top, w, h, radius) = tile_box(rect, clean);
    div().absolute().left(px(left)).top(px(top)).w(px(w)).h(px(h)).rounded(px(radius))
}
fn tile_shadow(fate: Option<Fate>, pinned: bool, edge: u32, ink: u32, clean: bool) -> Vec<BoxShadow> {
    if pinned { return vec![inset(1.5, ink)]; }
    match fate {
        Some(Fate::Summarized) => Vec::new(),
        Some(Fate::Summary) => vec![inset(1., edge)],
        _ => vec![inset(dim(clean, 0.5, 1.), edge)],
    }
}

fn kind_roll(state: &ContextMapState, id: &str, kind: Kind, h: f32, sk: Skin) -> AnyElement {
    let roll = state.rolls.iter().copied().find(|roll| roll.id == id);
    let key = roll.map(|roll| roll.key).unwrap_or(0);
    if let Some(roll) = roll {
        if roll.prev != roll.key && roll.at != 0 && state.motion_ms.saturating_sub(roll.at) < 360 {
            let current = div().child(suffix_text(roll.key, kind)).into_any_element();
            let previous = div().child(suffix_text(roll.prev, kind)).into_any_element();
            return stack_roll(current, previous, roll.at, state.motion_ms, h, sk.clean);
        }
    }
    div().h(px(h)).flex().items_center().line_height(px(h)).child(suffix_text(key, kind)).into_any_element()
}

fn tile_label(label: &str, tokens: String, mark: Mark, id: &str, free: bool, dropped: bool, badge: bool, row: LabelRow, color: Hsla, rect: Rect, state: &ContextMapState, sk: Skin) -> AnyElement {
    let left = dim(sk.clean, 9., 10.);
    let icon = dim(sk.clean, 12., 13.);
    let name_h = dim(sk.clean, 16., 17.);
    let tok_h = dim(sk.clean, 15., 17.);
    let mut name = div().min_w(px(0.)).flex_1().overflow_hidden().text_ellipsis().whitespace_nowrap()
        .text_size(px(dim(sk.clean, 12., 13.))).line_height(px(name_h)).font_weight(emphasis(sk.clean)).text_color(color).child(label.to_string());
    if dropped { name = name.line_through(); }
    let mut head = div().flex().items_center().gap(px(5.)).min_w(px(0.)).opacity(row.name.max(0.001));
    if mark != Mark::None && !free {
        head = head.child(div().size(px(icon)).rounded(px(3.)).overflow_hidden().flex_shrink_0().child(marks::brand(mark, icon, color, 50)));
    }
    let mut line = div().flex().items_center().h(px(tok_h)).opacity((0.7 * row.tok).max(0.001)).overflow_hidden()
        .text_size(px(dim(sk.clean, 11.5, 12.5))).line_height(px(tok_h)).text_color(color).font_features(nums()).child(tokens);
    if !free { line = line.child(div().opacity(row.kind.max(0.001)).flex().items_center().child(" ").child(kind_roll(state, id, mark_kind(id, state), tok_h, sk))); }
    let width = ((rect.w - GAP).max(0.) - left - if badge { 26. } else { 0. }).max(0.);
    div().absolute().top(px(dim(sk.clean, 7., 8.))).left(px(left)).w(px(width)).flex().flex_col().child(head.child(name)).child(line).into_any_element()
}

fn mark_kind(id: &str, state: &ContextMapState) -> Kind {
    state.agent().parts.iter().find(|part| part.id == id).map(|part| part.kind).unwrap_or(Kind::File)
}

fn free_tile(cell: Cell, view: &[Block], limit: f32, row: LabelRow, state: &ContextMapState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let used: f32 = view.iter().map(|block| block.tokens).sum();
    let target = (limit - used).max(0.);
    let (inset_at, stroke) = if sk.clean { (2., 1.) } else { (0.5, 1.5) };
    let (_, _, tile_w, tile_h, radius) = tile_box(cell.rect, sk.clean);
    let mut tile = placed(cell.rect, sk.clean).id("cmap-tile-free").overflow_hidden()
        .opacity(row.tile.max(0.001)).cursor_default()
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.context_map.hover = if *on { Some(FREE) } else if g.context_map.hover == Some(FREE) { None } else { g.context_map.hover };
            g.context_map.retip();
            cx.notify();
        }))
        .on_click(cx.listener(|g, _, _, cx| { cx.stop_propagation(); pause(&mut g.context_map); cx.notify(); }))
        .child(marks::hatch(0x0000_0009))
        .child(div().absolute().left(px(inset_at)).top(px(inset_at))
            .w(px((tile_w - inset_at * 2.).max(0.))).h(px((tile_h - inset_at * 2.).max(0.)))
            .rounded(px((radius - inset_at).max(0.)))
            .border(px(stroke)).border_dashed().border_color(hue(sk.free_edge)));
    if sk.clean { tile = tile.shadow(vec![inset(0.5, sk.free_edge)]); }
    tile.child(tile_label("Free", format_tokens(if target > 0. { target } else { cell.shown }), Mark::None, FREE, true, false, false, row, hue(sk.muted), cell.rect, state, sk)).into_any_element()
}

fn block_tile(cell: Cell, block: Block, tokens: f32, row: LabelRow, fate: Option<Fate>, pinned: bool, state: &ContextMapState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let (mut bg, mut edge, mut ink) = kind_paint(block.kind, sk.clean);
    let dropped = fate == Some(Fate::Dropped);
    if dropped { bg = marks::gray(bg); edge = marks::gray(edge); ink = marks::gray(ink); }
    let id = block.id;
    let badge = fate == Some(Fate::Summarized) && cell.rect.w >= 40. && cell.rect.h >= 28.;
    let mut tile = placed(cell.rect, sk.clean).id(format!("cmap-tile-{id}")).overflow_hidden().bg(hue(bg))
        .opacity(row.tile.max(0.001)).cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.context_map.hover = if *on { Some(id) } else if g.context_map.hover == Some(id) { None } else { g.context_map.hover };
            g.context_map.retip();
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            pause(&mut g.context_map);
            g.context_map.pinned = if g.context_map.pinned == Some(id) { None } else { Some(id) };
            g.context_map.retip();
            cx.notify();
        }))
        .shadow(tile_shadow(fate, pinned, edge, ink, sk.clean));
    if matches!(fate, Some(Fate::Summarized)) {
        tile = tile.border(px(1.5)).border_color(hue(ink_mix(ink)));
        if !pinned { tile = tile.border_dashed(); }
    }
    tile = tile.child(tile_label(block.label, format_tokens(tokens), block.mark, id, false, dropped, badge, row, hue(ink), cell.rect, state, sk));
    if badge {
        let alpha = marks::ease_css((state.motion_ms.saturating_sub(state.before_at) as f32 / 240.).min(1.));
        tile = tile.child(div().absolute().top(px(6.)).right(px(6.)).size(px(18.)).rounded(px(5.)).flex().items_center().justify_center().bg(hue(sk.hover)).opacity(alpha.max(0.001)).child(marks::sig(Sig::Fold, 11., hue(sk.muted))));
    }
    tile.into_any_element()
}

fn tip(state: &ContextMapState, view: &[Block], before: &[Block], cells: &[Cell], area_w: f32, sk: Skin) -> Option<AnyElement> {
    let hot = state.tip_id?;
    let block = find_block(view, hot).or_else(|| part_block(state.agent, hot))?;
    let cell = cells.iter().copied().find(|cell| cell.id == hot)?;
    let script = find_block(view, hot).map(|item| item.tokens).unwrap_or(0.);
    let tokens = if script > 0. { script } else { cell.shown };
    let wide = !block.items.is_empty();
    let full = if wide { dim(sk.clean, 300., 320.) } else { dim(sk.clean, 230., 250.) };
    let t = marks::ease_look(sk.clean, (state.motion_ms.saturating_sub(state.tip_at) as f32 / 160.).min(1.));
    let tip_w = full * (0.96 + 0.04 * t);
    let tip_h = tip_height(&block, state, sk);
    let left = (cell.rect.x + cell.rect.w / 2. - full / 2.).clamp(8., (area_w - full - 8.).max(8.)) + (full - tip_w) / 2.;
    let above = cell.rect.y - tip_h - 8.;
    let top = (if above >= 8. { above } else { (cell.rect.y + cell.rect.h + 8.).min((AREA_H - tip_h - 8.).max(8.)) }) + dim(sk.clean, 3., 4.) * (1. - t);
    let mut body = div().absolute().left(px(left)).top(px(top)).w(px(tip_w)).opacity(t.max(0.001))
        .pt(px(dim(sk.clean, 9., 10.))).px(px(dim(sk.clean, 12., 14.))).pb(px(dim(sk.clean, 10., 11.)))
        .rounded(px(dim(sk.clean, 10., 14.))).bg(hue(sk.card)).shadow(pop_shadow(sk.clean)).flex().flex_col().gap(px(2.))
        .child(div().flex().items_start().gap(px(7.)).child(tip_mark(&block, sk)).child(div().flex_1().min_w(px(0.)).font_weight(emphasis(sk.clean)).text_color(hue(sk.ink)).line_clamp(3).child(block.label)))
        .child(div().text_size(px(dim(sk.clean, 12., 12.5))).line_height(px(dim(sk.clean, 16., 18.))).text_color(hue(sk.muted)).font_features(nums())
            .child(format!("{} · {} tokens · {}%", kind_name(block.kind), format_tokens(tokens), format_share(tokens, state.agent().limit))));
    if !block.detail.is_empty() {
        body = body.child(div().text_size(px(dim(sk.clean, 12.5, 13.))).line_height(px(dim(sk.clean, 18., 19.))).text_color(hue(sk.text)).line_clamp(4).child(block.detail));
    }
    if state.compaction_on() && state.showing_before() {
        let (kind, text, color) = match class_fate(&block) {
            Fate::Summarized => (Sig::Fold, "Folded into the summary".to_string(), sk.summary_ink),
            Fate::Dropped => (Sig::Dropped, "Dropped when it compacted".to_string(), sk.muted),
            _ => (Sig::Kept, "Kept as it was".to_string(), sk.text),
        };
        body = body.child(tip_note(kind, text, color));
    } else if state.compaction_on() && block.id == "summary" {
        let folded: Vec<&Block> = before.iter().filter(|item| item.until && !item.drop).collect();
        let noun = if folded.len() == 1 { "block" } else { "blocks" };
        let sum: f32 = folded.iter().map(|item| item.tokens).sum();
        body = body.child(tip_note(Sig::Fold, format!("From {} {noun}, {} before", folded.len(), format_tokens(sum)), sk.summary_ink));
    }
    if !block.items.is_empty() { body = body.child(tip_items(block.items, sk)); }
    Some(body.into_any_element())
}
fn tip_height(block: &Block, state: &ContextMapState, sk: Skin) -> f32 {
    let mut height = dim(sk.clean, 19., 21.) + 22. + dim(sk.clean, 16., 18.);
    if !block.detail.is_empty() { height += dim(sk.clean, 18., 19.); }
    if state.compaction_on() && (state.showing_before() || block.id == "summary") { height += 20.; }
    if !block.items.is_empty() {
        let count = if block.items.len() > 12 { 12 } else { block.items.len() };
        height += 16. + count.div_ceil(2) as f32 * dim(sk.clean, 24., 27.);
    }
    height
}
fn tip_mark(block: &Block, sk: Skin) -> AnyElement {
    if block.mark == Mark::None {
        let (bg, edge, _) = kind_paint(block.kind, sk.clean);
        div().mt(px(5.)).size(px(dim(sk.clean, 9., 10.))).rounded(px(dim(sk.clean, 2.5, 3.))).flex_shrink_0().bg(hue(bg)).shadow(vec![inset(dim(sk.clean, 0.5, 1.), edge)]).into_any_element()
    } else {
        logo(marks::brand(block.mark, dim(sk.clean, 10., 11.), hue(sk.ink), 40), dim(sk.clean, 18., 20.), dim(sk.clean, 5., 6.), sk)
    }
}
fn tip_note(kind: Sig, text: String, color: u32) -> AnyElement {
    div().mt(px(4.)).flex().items_center().gap(px(6.)).text_size(px(12.)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(hue(color))
        .child(marks::sig(kind, 12., hue(color))).child(text).into_any_element()
}
fn tip_items(items: &[&str], sk: Skin) -> AnyElement {
    let shown = if items.len() > 12 { 11 } else { items.len() };
    let more = items.len().saturating_sub(shown);
    let col = if sk.clean { 130. } else { 137. };
    let box_side = dim(sk.clean, 18., 20.);
    let svg = dim(sk.clean, 10., 11.);
    let mut list = div().mt(px(dim(sk.clean, 7., 8.))).pt(px(dim(sk.clean, 8., 9.))).border_t(px(dim(sk.clean, 0.5, 1.))).border_color(hue(sk.line))
        .flex().flex_wrap().gap_x(px(dim(sk.clean, 16., 18.))).gap_y(px(dim(sk.clean, 6., 7.)));
    for item in items.iter().take(shown) {
        list = list.child(div().w(px(col)).flex().items_center().gap(px(dim(sk.clean, 7., 8.))).min_w(px(0.))
            .child(logo(marks::tool(item, svg, hue(sk.ink)), box_side, dim(sk.clean, 5., 6.), sk))
            .child(div().flex_1().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(dim(sk.clean, 12., 13.))).line_height(px(dim(sk.clean, 18., 20.))).text_color(hue(sk.text)).child((*item).to_string())));
    }
    if more > 0 { list = list.child(div().w(px(col)).text_size(px(dim(sk.clean, 12., 13.))).line_height(px(dim(sk.clean, 18., 20.))).text_color(hue(sk.muted)).child(format!("+{more} more"))); }
    list.into_any_element()
}

fn fates(state: &ContextMapState, sk: Skin) -> AnyElement {
    let h = dim(sk.clean, 16., 18.);
    let current = if state.fate_key == 1 { fate_stats(state.fate_now(), sk) } else { fate_none(sk) };
    let rolling = state.fate_prev != state.fate_key && state.fate_at != 0 && state.motion_ms.saturating_sub(state.fate_at) < 360;
    let body = if rolling {
        let previous = if state.fate_prev == 1 { fate_stats(state.snap, sk) } else { fate_none(sk) };
        let age = state.motion_ms.saturating_sub(state.fate_at) as f32;
        let ein = marks::ease_look(sk.clean, (age / 340.).min(1.));
        let eout = marks::ease_look(sk.clean, (age / 300.).min(1.));
        div().relative().overflow_hidden().min_h(px(h))
            .child(div().absolute().top(px(-0.8 * h * eout)).opacity((1. - eout).max(0.001)).child(previous))
            .child(div().relative().top(px(0.8 * h * (1. - ein))).opacity(ein.max(0.001)).child(current))
            .into_any_element()
    } else {
        current
    };
    let mut row = div().mt(px(10.)).min_h(px(h)).flex().flex_wrap().items_center().gap_x(px(16.)).gap_y(px(4.))
        .text_size(px(dim(sk.clean, 12., 13.))).line_height(px(h)).font_features(nums());
    if !sk.clean { row = row.px(px(10.)).pb(px(8.)); }
    row.child(body).into_any_element()
}
fn fate_none(sk: Skin) -> AnyElement {
    div().text_color(hue(sk.faint)).child("Not compacted yet – once it is, compare before and after here.").into_any_element()
}
fn fate_stats(snap: FateSnap, sk: Skin) -> AnyElement {
    let mut row = div().flex().flex_wrap().items_center().gap_x(px(16.)).gap_y(px(4.)).text_color(hue(sk.muted))
        .child(div().font_weight(FontWeight::MEDIUM).text_color(hue(sk.ink)).child(format!("{} → {}", format_tokens(snap.before), format_tokens(snap.after))));
    row = row.child(fate_item(Fate::Kept, format!("{} kept · {}", snap.kept_n, format_tokens(snap.kept)), sk));
    if snap.sum_n > 0 {
        let mut text = format!("{} summarized · {}", snap.sum_n, format_tokens(snap.sum));
        if snap.into > 0. { text.push_str(&format!(" into {}", format_tokens(snap.into))); }
        row = row.child(fate_item(Fate::Summarized, text, sk));
    }
    if snap.drop_n > 0 { row = row.child(fate_item(Fate::Dropped, format!("{} dropped · {}", snap.drop_n, format_tokens(snap.drop)), sk)); }
    row.into_any_element()
}
fn fate_sum(before: &[Block], fate: Fate) -> (usize, f32) {
    let matched: Vec<&Block> = before.iter().filter(|block| class_fate(block) == fate).collect();
    (matched.len(), matched.iter().map(|block| block.tokens).sum())
}
fn fate_item(fate: Fate, text: String, sk: Skin) -> AnyElement {
    div().flex().items_center().gap(px(6.)).whitespace_nowrap().child(fate_dot(fate, sk)).child(text).into_any_element()
}
fn fate_dot(fate: Fate, sk: Skin) -> AnyElement {
    let (bg, edge, _) = kind_paint(Kind::System, sk.clean);
    let mut dot = div().size(px(dim(sk.clean, 8., 9.))).rounded(px(2.5)).flex_shrink_0();
    if fate == Fate::Summarized {
        dot = dot.border_1().border_dashed().border_color(hue(sk.muted));
    } else {
        dot = dot.bg(hue(bg)).shadow(vec![inset(dim(sk.clean, 1., 1.5), edge)]);
        if fate == Fate::Dropped { dot = dot.opacity(0.45); }
    }
    dot.into_any_element()
}

}
