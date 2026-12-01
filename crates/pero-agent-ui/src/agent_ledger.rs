//! Agent Ledger — every change, with undo, and what that undo takes with it.
//!
//! The demo clock matches the affectUI preview: 1× real time, a 24s loop,
//! ages stretched by 22. At 10s the price row is pointed at; at 12.2s price
//! and the deals that build on it are undone. A click sets `auto = false`.
//! Pointer hover pauses the clock the way the web preview does, and resumes
//! on leave unless the click already took the demo over.
//!
//! Undo, redo, and lock marks follow the Hugeicons paths shipped with the
//! preview (MIT). System marks are the preview SVGs.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_ledger_mark::{glyph, skin, Mark, Skin};
use super::gallery::Gallery;
use crate::look::Look;

const LOOP: f32 = 24.;
const POINT: f32 = 10.;
const UNDO_AT: f32 = 12.2;
const STRETCH: f32 = 22.;
const PRICE: usize = 2;
const KIDS: [&[usize]; 8] = [&[1], &[6], &[5, 7], &[7], &[], &[], &[], &[]];

static ARMED: AtomicBool = AtomicBool::new(false);

struct Entry {
    id: &'static str,
    action: &'static str,
    target: &'static str,
    system: &'static str,
    before: Option<&'static str>,
    after: Option<&'static str>,
    detail: Option<&'static str>,
    t: f32,
    reversible: bool,
    mark: Mark,
}

const ENTRIES: [Entry; 8] = [
    Entry {
        id: "pr",
        action: "Merged PR #482",
        target: "Pricing page v2",
        system: "GitHub",
        before: Some("pricing-v2"),
        after: Some("main"),
        detail: None,
        t: 0.,
        reversible: true,
        mark: Mark::Github,
    },
    Entry {
        id: "deploy",
        action: "Deployed",
        target: "affectui.com",
        system: "Vercel",
        before: Some("#481"),
        after: Some("#483 in production"),
        detail: None,
        t: 1.5,
        reversible: true,
        mark: Mark::Vercel,
    },
    Entry {
        id: "price",
        action: "Changed price",
        target: "Pro plan",
        system: "Stripe",
        before: Some("$29 / month"),
        after: Some("$34 / month"),
        detail: None,
        t: 2.6,
        reversible: true,
        mark: Mark::Stripe,
    },
    Entry {
        id: "coupon",
        action: "Created coupon",
        target: "LAUNCH20",
        system: "Stripe",
        before: None,
        after: None,
        detail: Some("20% off the first year · ends in 7 days"),
        t: 3.7,
        reversible: true,
        mark: Mark::Stripe,
    },
    Entry {
        id: "faq",
        action: "Updated page",
        target: "Pricing FAQ",
        system: "Notion",
        before: Some("3 answers"),
        after: Some("3 answers rewritten"),
        detail: None,
        t: 4.8,
        reversible: true,
        mark: Mark::Notion,
    },
    Entry {
        id: "deals",
        action: "Updated 212 deals",
        target: "Renewals in Q4",
        system: "HubSpot",
        before: Some("$29 per seat"),
        after: Some("$34 per seat"),
        detail: None,
        t: 5.9,
        reversible: true,
        mark: Mark::Hubspot,
    },
    Entry {
        id: "post",
        action: "Posted in #launch",
        target: "New pricing is live",
        system: "Slack",
        before: None,
        after: None,
        detail: Some("With a link to the pricing page"),
        t: 7.,
        reversible: true,
        mark: Mark::Slack,
    },
    Entry {
        id: "email",
        action: "Sent email",
        target: "3,812 customers",
        system: "HubSpot",
        before: None,
        after: None,
        detail: Some("New price and the code LAUNCH20"),
        t: 8.1,
        reversible: false,
        mark: Mark::Hubspot,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Chain {
    Also,
    Kept,
}

pub(super) struct AgentLedgerState {
    pub(super) auto: bool,
    clock: f32,
    taken: bool,
    paused: bool,
    script_on: bool,
    undone: [bool; 8],
    stagger: [u8; 8],
    wave: [u16; 8],
    act: [u16; 8],
    point: Option<u8>,
    row: Option<u8>,
    btn: Option<u8>,
    reveal: u32,
    loop_id: u32,
}

impl AgentLedgerState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            taken: false,
            paused: false,
            script_on: false,
            undone: [false; 8],
            stagger: [0; 8],
            wave: [0; 8],
            act: [0; 8],
            point: None,
            row: None,
            btn: None,
            reveal: 0,
            loop_id: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        if !ARMED.load(Ordering::Relaxed) || !self.auto || self.paused {
            return;
        }
        self.clock += 0.05;
        if self.clock > LOOP {
            self.clock = 0.;
            self.taken = false;
            self.script_on = false;
            self.undone = [false; 8];
            self.point = None;
            self.row = None;
            self.btn = None;
            self.loop_id = self.loop_id.wrapping_add(1);
            return;
        }
        let pointing = !self.taken && self.clock >= POINT && self.clock < UNDO_AT;
        if pointing && !self.script_on {
            self.act[PRICE] = self.act[PRICE].wrapping_add(1);
            self.reveal = self.reveal.wrapping_add(1);
        }
        self.script_on = pointing;
        if !self.taken && self.clock >= UNDO_AT && self.undone.iter().all(|on| !on) {
            self.apply_undo(PRICE);
        }
    }

    fn script_points(&self, index: usize) -> bool {
        self.auto && !self.taken && self.clock >= POINT && self.clock < UNDO_AT && index == PRICE
    }

    fn aim(&self) -> Option<usize> {
        if let Some(i) = self.point {
            Some(i as usize)
        } else if self.script_points(PRICE) {
            Some(PRICE)
        } else {
            None
        }
    }

    fn button_shown(&self, index: usize) -> bool {
        let i = index as u8;
        self.row == Some(i) || self.btn == Some(i) || self.script_points(index)
    }

    fn hover_row(&mut self, index: usize, on: bool) {
        let i = index as u8;
        if on {
            if !self.button_shown(index) {
                self.act[index] = self.act[index].wrapping_add(1);
            }
            self.row = Some(i);
        } else if self.row == Some(i) {
            self.row = None;
        }
    }

    fn hover_btn(&mut self, index: usize, on: bool, redo: bool) {
        let i = index as u8;
        if on {
            if !self.button_shown(index) {
                self.act[index] = self.act[index].wrapping_add(1);
            }
            self.btn = Some(i);
            if !redo && self.point != Some(i) {
                self.point = Some(i);
                self.reveal = self.reveal.wrapping_add(1);
            }
        } else {
            if self.btn == Some(i) {
                self.btn = None;
            }
            if !redo && self.point == Some(i) {
                self.point = None;
            }
        }
    }

    fn press(&mut self, index: usize, redo: bool) {
        self.auto = false;
        self.taken = true;
        self.point = None;
        if redo {
            self.apply_redo(index);
        } else {
            self.apply_undo(index);
        }
    }

    fn apply_undo(&mut self, root: usize) {
        let mut ids = Vec::new();
        if !self.undone[root] {
            ids.push(root);
        }
        for child in descendants(root) {
            if !self.undone[child] && ENTRIES[child].reversible {
                ids.push(child);
            }
        }
        for (ord, index) in ids.into_iter().enumerate() {
            self.undone[index] = true;
            self.stagger[index] = ord as u8;
            self.wave[index] = self.wave[index].wrapping_add(1);
        }
    }

    fn apply_redo(&mut self, root: usize) {
        self.undone[root] = false;
        for child in descendants(root) {
            if self.undone[child] {
                self.undone[child] = false;
            }
        }
    }
}

fn descendants(root: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut seen = [false; 8];
    seen[root] = true;
    let mut queue = vec![root];
    let mut head = 0;
    while head < queue.len() {
        let cur = queue[head];
        head += 1;
        for &child in KIDS[cur] {
            if !seen[child] {
                seen[child] = true;
                out.push(child);
                queue.push(child);
            }
        }
    }
    out
}

fn chain_of(state: &AgentLedgerState, index: usize, aim: Option<usize>) -> Option<Chain> {
    let aim = aim?;
    if index == aim || state.undone[index] {
        return None;
    }
    if descendants(aim).contains(&index) {
        Some(if ENTRIES[index].reversible {
            Chain::Also
        } else {
            Chain::Kept
        })
    } else {
        None
    }
}

fn ago(seconds: f32) -> String {
    let t = seconds.round().max(0.) as i64;
    if t < 10 {
        "just now".into()
    } else if t < 60 {
        format!("{t}s ago")
    } else if t < 3_600 {
        format!("{}m ago", t / 60)
    } else if t < 86_400 {
        format!("{}h ago", t / 3_600)
    } else {
        format!("{}d ago", t / 86_400)
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn bez(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..5 {
        let u = 1. - t;
        let at = 3. * u * u * t * x1 + 3. * u * t * t * x2 + t * t * t;
        let dx = 3. * u * u * x1 + 6. * u * t * (x2 - x1) + 3. * t * t * (1. - x2);
        if dx.abs() < 1e-3 {
            break;
        }
        t = (t - (at - x) / dx).clamp(0., 1.);
    }
    let u = 1. - t;
    3. * u * u * t * y1 + 3. * u * t * t * y2 + t * t * t
}

fn ease(clean: bool, t: f32) -> f32 {
    if clean {
        bez(0.32, 0.72, 0.24, 1., t)
    } else {
        bez(0.22, 1., 0.36, 1., t)
    }
}

fn ease_std(t: f32) -> f32 {
    bez(0.25, 0.1, 0.25, 1., t)
}

pub(super) fn agent_ledger_view(
    state: &AgentLedgerState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    ARMED.store(true, Ordering::Relaxed);
    let skin = skin(look);
    let aim = state.aim();
    let mut order: Vec<usize> = ENTRIES
        .iter()
        .enumerate()
        .filter(|(_, entry)| state.clock + 0.001 >= entry.t)
        .map(|(i, _)| i)
        .collect();
    order.sort_by(|a, b| ENTRIES[*b].t.total_cmp(&ENTRIES[*a].t));
    let shown = order.len();
    let undone = order.iter().filter(|i| state.undone[**i]).count();
    let mut prev_hot = false;
    let mut rows = Vec::new();
    for (place, index) in order.into_iter().enumerate() {
        let hot = aim == Some(index) || chain_of(state, index, aim).is_some();
        let sep = place > 0 && !hot && !prev_hot;
        prev_hot = hot;
        rows.push(row(state, index, sep, aim, &skin, cx));
    }
    let panel = div()
        .w_full()
        .flex()
        .flex_col()
        .p(px(skin.panel_p))
        .rounded(px(skin.panel_r))
        .bg(skin.card)
        .overflow_hidden()
        .shadow(skin.shadow.clone())
        .children(rows);
    let mut root = div()
        .id("agent-ledger")
        .on_hover(cx.listener(|g, on, _, cx| {
            g.agent_ledger.paused = *on;
            cx.notify();
        }))
        .w(px(640.))
        .flex()
        .flex_col()
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text);
    if !skin.clean {
        root = root.p(px(4.)).rounded(px(20.)).bg(skin.tray);
    }
    root.child(header(state, shown, undone, &skin))
        .child(panel)
        .into_any_element()
}

fn emph(n: usize, skin: &Skin) -> impl IntoElement {
    div()
        .font_weight(skin.sum_w)
        .text_color(skin.ink)
        .child(n.to_string())
}

fn header(state: &AgentLedgerState, shown: usize, undone: usize, skin: &Skin) -> impl IntoElement {
    let word = if shown == 1 { "change" } else { "changes" };
    let mut sum = div()
        .ml_auto()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(14.))
        .text_size(px(skin.sum))
        .line_height(px(skin.sum_lh))
        .text_color(skin.muted)
        .font_features(nums())
        .whitespace_nowrap()
        .child(
            div()
                .flex()
                .items_center()
                .child(emph(shown, skin))
                .child(format!(" {word}")),
        );
    if undone > 0 {
        let mask =
            state.undone.iter().enumerate().fold(
                0u8,
                |bits, (i, on)| if *on { bits | (1 << i) } else { bits },
            );
        let fade = div()
            .flex()
            .items_center()
            .child(emph(undone, skin))
            .child(" undone")
            .with_animation(
                format!("ldg-sum-{}-{mask}", state.loop_id),
                Animation::new(Duration::from_millis(240)).with_easing(ease_std),
                |el, t| el.opacity(t),
            );
        sum = sum.child(fade);
    }
    let mut bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.))
        .gap_y(px(4.))
        .min_w(px(0.));
    if skin.clean {
        bar = bar.mb(px(16.));
    } else {
        bar = bar.pt(px(8.)).px(px(12.)).pb(px(12.));
    }
    bar.child(glyph(Mark::Doc, 16., skin.accent_c, false))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(skin.title)
                .text_color(skin.strong)
                .child("Ledger"),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(skin.agent))
                .text_color(skin.muted)
                .child("Launch agent"),
        )
        .child(sum)
}

fn row(
    state: &AgentLedgerState,
    index: usize,
    sep: bool,
    aim: Option<usize>,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let entry = &ENTRIES[index];
    let chain = chain_of(state, index, aim);
    let preview = aim == Some(index);
    let hovered = state.row == Some(index as u8) || state.btn == Some(index as u8);
    let fresh = entry.t > 0.;
    let (wash, wash_key) = if preview {
        (Some(skin.undo_bg), format!("p{}", state.reveal))
    } else if chain == Some(Chain::Also) {
        (Some(skin.also_bg), format!("a{}", state.reveal))
    } else if chain == Some(Chain::Kept) {
        (Some(skin.kept_bg), format!("k{}", state.reveal))
    } else if hovered {
        (Some(skin.hover), format!("h{}", state.act[index]))
    } else {
        (None, String::new())
    };
    let body = div()
        .relative()
        .w_full()
        .h_full()
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(logo_tile(state, index, skin))
        .child(main_col(state, index, skin))
        .child(end_col(state, index, chain, preview, hovered, skin, cx));
    let body = if fresh {
        let clean = skin.clean;
        body.with_animation(
            format!("ldg-in-{}-{}", entry.id, state.loop_id),
            Animation::new(Duration::from_millis(560)),
            move |el, t| {
                let ms = t * 560.;
                let p = if ms <= 140. {
                    0.
                } else {
                    ease(clean, ((ms - 140.) / 420.).min(1.))
                };
                el.opacity(p).mt(px((1. - p) * -4.))
            },
        )
        .into_any_element()
    } else {
        body.into_any_element()
    };
    let mut line = div()
        .id(format!("ldg-row-{}", entry.id))
        .on_hover(cx.listener(move |g, on, _, cx| {
            g.agent_ledger.hover_row(index, *on);
            cx.notify();
        }))
        .relative()
        .w_full()
        .overflow_hidden()
        .pl(px(10.))
        .pr(px(12.))
        .rounded(px(skin.row_r));
    if let Some(color) = wash {
        let wash = div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .rounded(px(skin.row_r))
            .bg(color)
            .with_animation(
                format!("ldg-bg-{}-{}-{wash_key}", entry.id, state.loop_id),
                Animation::new(Duration::from_millis(200)).with_easing(ease_std),
                |el, t| el.opacity(t),
            );
        line = line.child(wash);
    }
    line = line.child(body);
    let line = if fresh {
        let (h, py, clean) = (skin.row, skin.py, skin.clean);
        line.with_animation(
            format!("ldg-grow-{}-{}", entry.id, state.loop_id),
            Animation::new(Duration::from_millis(520)).with_easing(move |t| ease(clean, t)),
            move |el, t| el.h(px(h * t)).pt(px(py * t)).pb(px(py * t)),
        )
        .into_any_element()
    } else {
        line.h(px(skin.row))
            .pt(px(skin.py))
            .pb(px(skin.py))
            .into_any_element()
    };
    // Clean's rule starts 0.25px above the row, outside the row clip.
    let mut shell = div().relative().w_full();
    if sep {
        shell = shell.child(
            div()
                .absolute()
                .top(px(skin.sep_y))
                .left(px(skin.sep))
                .right(px(12.))
                .h(px(skin.sep_h))
                .bg(skin.line),
        );
    }
    shell.child(line).into_any_element()
}

fn logo_tile(state: &AgentLedgerState, index: usize, skin: &Skin) -> AnyElement {
    let entry = &ENTRIES[index];
    let gone = state.undone[index];
    let tile = div()
        .size(px(skin.icon))
        .rounded(px(skin.icon_r))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(glyph(entry.mark, skin.svg, skin.logo, gone));
    if gone {
        let delay = state.stagger[index] as f32 * 110.;
        let total = delay + 300.;
        tile.with_animation(
            format!(
                "ldg-ico-{}-{}-{}",
                entry.id, state.loop_id, state.wave[index]
            ),
            Animation::new(Duration::from_millis(total as u64)),
            move |el, t| {
                let ms = t * total;
                let p = if ms <= delay {
                    0.
                } else {
                    ease_std(((ms - delay) / 300.).min(1.))
                };
                el.opacity(1. - 0.5 * p)
            },
        )
        .into_any_element()
    } else {
        tile.into_any_element()
    }
}

fn main_col(state: &AgentLedgerState, index: usize, skin: &Skin) -> impl IntoElement {
    let entry = &ENTRIES[index];
    let gone = state.undone[index];
    let action_c = if gone { skin.muted } else { skin.ink };
    let target_c = if gone { skin.muted } else { skin.text };
    let after_c = if gone { skin.muted } else { skin.text };
    let mut what = div()
        .relative()
        .self_start()
        .max_w(relative(1.))
        .min_w(px(0.))
        .flex()
        .items_baseline()
        .gap(px(6.))
        .whitespace_nowrap()
        .child(
            div()
                .flex_shrink(1.)
                .min_w(px(0.))
                .font_weight(skin.action)
                .text_color(action_c)
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(entry.action),
        );
    if !entry.target.is_empty() {
        what = what.child(
            div()
                .flex_shrink(100.)
                .min_w(px(0.))
                .text_color(target_c)
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(entry.target),
        );
    }
    what = what.child(strike(state, index, skin));
    let change = if let (Some(before), Some(after)) = (entry.before, entry.after) {
        div()
            .flex()
            .items_baseline()
            .gap(px(6.))
            .max_w(relative(1.))
            .overflow_hidden()
            .text_size(px(skin.change))
            .line_height(px(skin.change_lh))
            .text_color(skin.muted)
            .whitespace_nowrap()
            .child({
                let mut old = div()
                    .line_through()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap();
                if let Some(line) = old.text_style().strikethrough.as_mut() {
                    line.color = Some(skin.faint);
                }
                old.child(before)
            })
            .child(div().flex_shrink_0().text_color(skin.faint).child("→"))
            .child(
                div()
                    .text_color(after_c)
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(after),
            )
            .into_any_element()
    } else {
        div()
            .max_w(relative(1.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_size(px(skin.change))
            .line_height(px(skin.change_lh))
            .text_color(skin.muted)
            .child(entry.detail.unwrap_or(""))
            .into_any_element()
    };
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .items_start()
        .justify_center()
        .child(what)
        .child(change)
}

fn strike(state: &AgentLedgerState, index: usize, skin: &Skin) -> AnyElement {
    let entry = &ENTRIES[index];
    let bar = div().h_full().rounded(px(1.)).bg(skin.strike);
    let bar = if state.undone[index] {
        let delay = state.stagger[index] as f32 * 110.;
        let total = delay + 380.;
        let clean = skin.clean;
        bar.with_animation(
            format!(
                "ldg-strike-{}-{}-{}",
                entry.id, state.loop_id, state.wave[index]
            ),
            Animation::new(Duration::from_millis(total as u64)),
            move |el, t| {
                let ms = t * total;
                let p = if ms <= delay {
                    0.
                } else {
                    ease(clean, ((ms - delay) / 380.).min(1.))
                };
                el.w(relative(p.clamp(0., 1.)))
            },
        )
        .into_any_element()
    } else {
        bar.w(relative(0.)).into_any_element()
    };
    div()
        .absolute()
        .left(px(-2.))
        .right(px(-2.))
        .top(relative(0.5))
        .h(px(skin.strike_h))
        .overflow_hidden()
        .child(bar)
        .into_any_element()
}

fn end_col(
    state: &AgentLedgerState,
    index: usize,
    chain: Option<Chain>,
    preview: bool,
    hovered: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut slot = div()
        .relative()
        .flex_shrink_0()
        .min_w(px(skin.end_min))
        .h(px(skin.act_h))
        .flex()
        .items_center()
        .justify_end();
    if let Some(kind) = chain {
        return slot
            .child(flag(state, index, kind, skin))
            .into_any_element();
    }
    let entry = &ENTRIES[index];
    let gone = state.undone[index];
    let show = hovered || preview;
    let hide = show && (gone || entry.reversible);
    let label = if gone {
        "Undone".to_string()
    } else {
        format!(
            "{} · {}",
            ago((state.clock - entry.t).max(0.) * STRETCH),
            entry.system
        )
    };
    let time = div()
        .text_size(px(skin.time))
        .line_height(px(skin.time_lh))
        .text_color(if gone { skin.faint } else { skin.muted })
        .font_features(nums())
        .whitespace_nowrap()
        .child(label);
    let time = if hide {
        time.with_animation(
            format!(
                "ldg-time-{}-{}-{}",
                entry.id, state.loop_id, state.act[index]
            ),
            Animation::new(Duration::from_millis(140)).with_easing(ease_std),
            |el, t| el.opacity(1. - t),
        )
        .into_any_element()
    } else {
        time.into_any_element()
    };
    slot = slot.child(time);
    if gone || entry.reversible {
        slot = slot.child(act_button(state, index, gone, preview, show, skin, cx));
    }
    slot.into_any_element()
}

fn flag(state: &AgentLedgerState, index: usize, kind: Chain, skin: &Skin) -> AnyElement {
    let (bg, fg, fg_c, label, lock) = match kind {
        Chain::Also => (
            skin.also_chip,
            skin.also_fg,
            skin.also_c,
            "Also undone",
            false,
        ),
        Chain::Kept => (
            skin.kept_chip,
            skin.kept_fg,
            skin.kept_c,
            "Can't undo",
            true,
        ),
    };
    let mut chip = div()
        .h(px(skin.flag_h))
        .px(px(skin.flag_px))
        .rounded(px(skin.flag_r))
        .bg(bg)
        .text_size(px(skin.flag))
        .line_height(px(skin.flag_h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(skin.flag_gap))
        .whitespace_nowrap();
    if lock {
        chip = chip.child(glyph(Mark::Lock, 12., fg_c, false));
    }
    chip.child(label)
        .with_animation(
            format!(
                "ldg-flag-{}-{}-{}",
                ENTRIES[index].id, state.loop_id, state.reveal
            ),
            Animation::new(Duration::from_millis(160)).with_easing(ease_std),
            |el, t| el.opacity(t),
        )
        .into_any_element()
}

fn act_button(
    state: &AgentLedgerState,
    index: usize,
    redo: bool,
    preview: bool,
    show: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let entry = &ENTRIES[index];
    let hot = state.btn == Some(index as u8);
    let (bg, fg, fg_c, shadow) = if skin.clean {
        if preview {
            (skin.act_preview, skin.also_fg, skin.also_c, vec![])
        } else if hot {
            (skin.fill, skin.ink, skin.ink_c, vec![])
        } else {
            (hue(0x00000000), skin.ink, skin.ink_c, vec![])
        }
    } else if hot {
        let fg = if preview { skin.also_fg } else { skin.ink };
        let fg_c = if preview { skin.also_c } else { skin.ink_c };
        (skin.card, fg, fg_c, skin.lift.clone())
    } else {
        let fg = if preview { skin.also_fg } else { skin.ink };
        let fg_c = if preview { skin.also_c } else { skin.ink_c };
        (skin.card, fg, fg_c, skin.shadow.clone())
    };
    let mark = if redo { Mark::Redo } else { Mark::Undo };
    let label = if redo { "Redo" } else { "Undo" };
    let button = div()
        .id(format!(
            "ldg-{}-{}",
            if redo { "redo" } else { "undo" },
            entry.id
        ))
        .absolute()
        .top(px(0.))
        .right(px(skin.act_right))
        .h(px(skin.act_h))
        .pl(px(skin.act_pl))
        .pr(px(skin.act_pr))
        .rounded(px(skin.act_r))
        .flex()
        .items_center()
        .gap(px(skin.act_gap))
        .bg(bg)
        .shadow(shadow)
        .text_size(px(skin.act_font))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .cursor_pointer()
        .child(glyph(mark, 13., fg_c, false))
        .child(label)
        .on_hover(cx.listener(move |g, on, _, cx| {
            g.agent_ledger.hover_btn(index, *on, redo);
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_ledger.press(index, redo);
            cx.notify();
        }));
    if show {
        button
            .with_animation(
                format!(
                    "ldg-act-{}-{}-{}",
                    entry.id, state.loop_id, state.act[index]
                ),
                Animation::new(Duration::from_millis(140)).with_easing(ease_std),
                |el, t| el.opacity(t),
            )
            .into_any_element()
    } else {
        button.opacity(0.).into_any_element()
    }
}
