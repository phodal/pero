//! Away Summary: the “While you were away” card in a thread (affectUI `away-summary`).
//!
//! Clock: ingest 3s, billing 6s, weekly 9s, fold 11.5s–13.8s, reset 17s.
//! Fold height is 320ms and opacity 220ms; show-more height is 380ms. A row
//! action, Got it, or the divider pauses the clock. Retry is 1200ms. Away time
//! starts at 2h 14m and steps every 30s. Order is frozen at the first kind
//! (needs you, failed, done); the first five rows stay on the card.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;

mod draw;

const TICK_MS: u32 = 50;
const RESET_MS: u32 = 17_000;
const COLLAPSE_MS: u32 = 11_500;
const REOPEN_MS: u32 = 13_800;
const RETRY_MS: u32 = 1_200;
const NOW_MS: u32 = 30_000;
const BASE_AWAY_MS: u32 = 8_040_000;
const LIMIT: usize = 5;
const POP_MS: u16 = 480;
const FADE_MS: u16 = 320;
const FOLD_MS: u16 = 320;
const FOLD_FADE_MS: u16 = 220;
const EXTRA_MS: u16 = 380;
const EXTRA_FADE_MS: u16 = 260;

const INGEST: usize = 0;
const WEEKLY: usize = 1;
const BILLING: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Kind {
    Needs = 0,
    Failed = 1,
    Done = 2,
}

struct Seed {
    id: &'static str,
    title: &'static str,
    kind: Kind,
    detail: &'static str,
    answered: &'static str,
    at: u32,
}

const SEEDS: [Seed; 8] = [
    Seed {
        id: "ingest",
        title: "Ingest pipeline",
        kind: Kind::Needs,
        detail: "Waiting on: Which queue – Kafka or SQS?",
        answered: "Answered: Kafka · deploying to staging",
        at: 3_000,
    },
    Seed {
        id: "weekly",
        title: "Weekly report",
        kind: Kind::Needs,
        detail: "Waiting on: Send it to Dana or the whole team?",
        answered: "Answered: the whole team · sent",
        at: 9_000,
    },
    Seed {
        id: "billing",
        title: "Billing sync",
        kind: Kind::Failed,
        detail: "Failed: rate limit on Stripe after 1,284 invoices",
        answered: "Retried · synced all 3,900 invoices",
        at: 6_000,
    },
    Seed {
        id: "auth",
        title: "Auth refactor",
        kind: Kind::Done,
        detail: "Opened PR #482 · on staging",
        answered: "Opened PR #482 · on staging",
        at: 0,
    },
    Seed {
        id: "usage",
        title: "Usage page",
        kind: Kind::Done,
        detail: "Shipped to Northwind",
        answered: "Shipped to Northwind",
        at: 0,
    },
    Seed {
        id: "docs",
        title: "Evalkit docs",
        kind: Kind::Done,
        detail: "Published 14 pages",
        answered: "Published 14 pages",
        at: 0,
    },
    Seed {
        id: "load",
        title: "Load test",
        kind: Kind::Done,
        detail: "Passed at 20k events a minute",
        answered: "Passed at 20k events a minute",
        at: 0,
    },
    Seed {
        id: "flaky",
        title: "Flaky tests",
        kind: Kind::Done,
        detail: "Quarantined 3 tests in checkout",
        answered: "Quarantined 3 tests in checkout",
        at: 0,
    },
];

#[derive(Clone, Copy)]
struct Skin {
    clean: bool,
    strong: u32,
    ink: u32,
    text: u32,
    muted: u32,
    faint: u32,
    line: u32,
    rule: u32,
    fill: u32,
    hover: u32,
    card: u32,
    tray: u32,
    needs: u32,
    done: u32,
    failed: u32,
}

fn skin_for(clean: bool) -> Skin {
    if clean {
        Skin {
            clean,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            line: 0x0000000f,
            rule: 0x0000001a,
            fill: 0x0000000d,
            hover: 0x00000006,
            card: 0xffffffff,
            tray: 0x00000000,
            needs: 0xe8b000ff,
            done: 0x0190feff,
            failed: 0xf04438ff,
        }
    } else {
        Skin {
            clean,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            faint: 0xb8b8b8ff,
            line: 0xecececff,
            rule: 0xe2e2e2ff,
            fill: 0xebebebff,
            hover: 0xf7f7f7ff,
            card: 0xffffffff,
            tray: 0xf0f0f0ff,
            needs: 0xe8b000ff,
            done: 0x0190feff,
            failed: 0xf04438ff,
        }
    }
}

pub(super) struct AwayState {
    demo_ms: u32,
    paused: bool,
    wall_ms: u32,
    away_bucket: u32,
    away_ms: u32,
    ingest: bool,
    weekly: bool,
    billing: bool,
    retrying: bool,
    retry_ms: u32,
    collapsed: Option<bool>,
    more: bool,
    fold_to: bool,
    fold_ms: u16,
    fold_h_from: f32,
    fold_o_from: f32,
    extra_ms: u16,
    extra_h_from: f32,
    extra_o_from: f32,
    spin_ms: u32,
    breathe_ms: u32,
    kinds: [u8; 8],
    pop_ms: [u16; 8],
    counts: [u8; 3],
    count_ms: [u16; 3],
}

impl AwayState {
    pub(super) fn new() -> Self {
        let mut kinds = [0u8; 8];
        let mut counts = [0u8; 3];
        for (index, seed) in SEEDS.iter().enumerate() {
            kinds[index] = seed.kind as u8;
            counts[seed.kind as usize] += 1;
        }
        Self {
            demo_ms: 0,
            paused: false,
            wall_ms: 0,
            away_bucket: 0,
            away_ms: BASE_AWAY_MS,
            ingest: false,
            weekly: false,
            billing: false,
            retrying: false,
            retry_ms: 0,
            collapsed: None,
            more: false,
            fold_to: false,
            fold_ms: FOLD_MS,
            fold_h_from: 0.,
            fold_o_from: 0.,
            extra_ms: EXTRA_MS,
            extra_h_from: 0.,
            extra_o_from: 0.,
            spin_ms: 0,
            breathe_ms: 0,
            kinds,
            pop_ms: [0; 8],
            counts,
            count_ms: [0; 3],
        }
    }

    pub(super) fn tick(&mut self) {
        self.spin_ms = self.spin_ms.wrapping_add(TICK_MS);
        self.breathe_ms = self.breathe_ms.wrapping_add(TICK_MS);
        self.wall_ms = self.wall_ms.saturating_add(TICK_MS);
        let bucket = self.wall_ms / NOW_MS;
        if bucket != self.away_bucket {
            self.away_bucket = bucket;
            self.away_ms = BASE_AWAY_MS.saturating_add(self.wall_ms);
        }
        if self.retrying {
            self.retry_ms += TICK_MS;
            if self.retry_ms >= RETRY_MS {
                self.retrying = false;
                self.retry_ms = 0;
                self.billing = true;
            }
        }
        if !self.paused {
            self.demo_ms += TICK_MS;
            if self.demo_ms >= RESET_MS {
                self.demo_ms = 0;
            }
        }
        if self.fold_ms < FOLD_MS {
            self.fold_ms = (self.fold_ms + TICK_MS as u16).min(FOLD_MS);
        }
        if self.extra_ms < EXTRA_MS {
            self.extra_ms = (self.extra_ms + TICK_MS as u16).min(EXTRA_MS);
        }
        self.sync_motion();
        self.retarget_fold();
    }

    fn pause_snapshot(&mut self) {
        if self.paused {
            return;
        }
        self.ingest = self.clock_done(INGEST);
        self.weekly = self.clock_done(WEEKLY);
        self.billing = self.clock_done(BILLING);
        self.paused = true;
    }

    fn activate(&mut self, id: &'static str) {
        let Some(index) = SEEDS.iter().position(|seed| seed.id == id) else {
            return;
        };
        if self.retrying && index == BILLING {
            return;
        }
        let kind = self.kind_at(index);
        self.pause_snapshot();
        if kind == Kind::Done {
            return;
        }
        if index == BILLING {
            self.retrying = true;
            self.retry_ms = 0;
            return;
        }
        if index == INGEST {
            self.ingest = true;
        } else if index == WEEKLY {
            self.weekly = true;
        }
    }

    fn fold(&mut self, collapsed: bool) {
        self.pause_snapshot();
        self.collapsed = Some(collapsed);
        self.retarget_fold();
    }

    fn toggle_more(&mut self) {
        self.extra_h_from = self.extra_height();
        self.extra_o_from = self.extra_opacity();
        self.more = !self.more;
        self.extra_ms = 0;
    }

    fn retarget_fold(&mut self) {
        let want = self.folded();
        if want == self.fold_to {
            return;
        }
        self.fold_h_from = self.fold_height();
        self.fold_o_from = self.fold_opacity();
        self.fold_to = want;
        self.fold_ms = 0;
    }

    fn folded(&self) -> bool {
        self.collapsed
            .unwrap_or(self.demo_ms >= COLLAPSE_MS && self.demo_ms < REOPEN_MS)
    }

    fn clock_done(&self, index: usize) -> bool {
        let at = SEEDS[index].at;
        at > 0 && self.demo_ms >= at && self.demo_ms < REOPEN_MS
    }

    fn done(&self, index: usize) -> bool {
        if SEEDS[index].at == 0 {
            return false;
        }
        if self.paused {
            return match index {
                INGEST => self.ingest,
                WEEKLY => self.weekly,
                BILLING => self.billing,
                _ => false,
            };
        }
        self.clock_done(index)
    }

    fn kind_at(&self, index: usize) -> Kind {
        if self.done(index) {
            Kind::Done
        } else {
            SEEDS[index].kind
        }
    }

    fn detail_at(&self, index: usize) -> &'static str {
        if self.done(index) {
            SEEDS[index].answered
        } else {
            SEEDS[index].detail
        }
    }

    fn tally(&self) -> [u8; 3] {
        let mut counts = [0u8; 3];
        for index in 0..SEEDS.len() {
            counts[self.kind_at(index) as usize] += 1;
        }
        counts
    }

    fn sync_motion(&mut self) {
        for index in 0..SEEDS.len() {
            let kind = self.kind_at(index) as u8;
            if kind != self.kinds[index] {
                self.kinds[index] = kind;
                self.pop_ms[index] = 0;
            } else if self.pop_ms[index] < POP_MS {
                self.pop_ms[index] = (self.pop_ms[index] + TICK_MS as u16).min(POP_MS);
            }
        }
        let tally = self.tally();
        for index in 0..3 {
            if tally[index] != self.counts[index] {
                self.counts[index] = tally[index];
                self.count_ms[index] = 0;
            } else if self.count_ms[index] < FADE_MS {
                self.count_ms[index] = (self.count_ms[index] + TICK_MS as u16).min(FADE_MS);
            }
        }
    }

    fn away_text(&self) -> String {
        format_away(self.away_ms)
    }

    fn mix(from: f32, target: f32, ms: u16, dur: u16, steep: bool) -> f32 {
        let t = (ms as f32 / dur as f32).clamp(0., 1.);
        let eased = if steep {
            draw::ease_sch(t)
        } else {
            draw::ease_css(t)
        };
        (from + (target - from) * eased).clamp(0., 1.)
    }

    fn fold_height(&self) -> f32 {
        let target = if self.fold_to { 1. } else { 0. };
        Self::mix(self.fold_h_from, target, self.fold_ms, FOLD_MS, true)
    }

    fn fold_opacity(&self) -> f32 {
        let target = if self.fold_to { 1. } else { 0. };
        Self::mix(self.fold_o_from, target, self.fold_ms, FOLD_FADE_MS, false)
    }

    fn fold_settled(&self) -> bool {
        self.fold_ms >= FOLD_MS
    }

    fn extra_height(&self) -> f32 {
        let target = if self.more { 1. } else { 0. };
        Self::mix(self.extra_h_from, target, self.extra_ms, EXTRA_MS, true)
    }

    fn extra_opacity(&self) -> f32 {
        let target = if self.more { 1. } else { 0. };
        Self::mix(
            self.extra_o_from,
            target,
            self.extra_ms,
            EXTRA_FADE_MS,
            false,
        )
    }
}

fn format_away(ms: u32) -> String {
    let mins = ms / 60_000;
    if mins < 1 {
        return "a moment".to_string();
    }
    if mins < 60 {
        return format!("{mins}m");
    }
    let hours = mins / 60;
    if hours < 24 {
        let rest = mins % 60;
        if rest == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {rest}m")
        }
    } else {
        let days = hours / 24;
        let rest = hours % 24;
        if rest == 0 {
            format!("{days}d")
        } else {
            format!("{days}d {rest}h")
        }
    }
}

fn count_label(kind: Kind, n: u8) -> String {
    match kind {
        Kind::Needs => format!("{n} need{} you", if n == 1 { "s" } else { "" }),
        Kind::Failed => format!("{n} failed"),
        Kind::Done => format!("{n} done"),
    }
}

fn action_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Needs => "Decide",
        Kind::Failed => "Retry",
        Kind::Done => "Open",
    }
}

fn kind_color(skin: &Skin, kind: Kind) -> u32 {
    match kind {
        Kind::Needs => skin.needs,
        Kind::Failed => skin.failed,
        Kind::Done => skin.done,
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn away_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let skin = skin_for(gallery.look == Look::Clean);
    let stage = fold_stage(&gallery.away, &skin, cx);
    div()
        .w(px(600.))
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(draw::thread(stage))
        .child(draw::composer())
        .into_any_element()
}

fn fold_stage(state: &AwayState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let collapse = state.fold_height();
    let fade = state.fold_opacity();
    let settled = state.fold_settled();
    let mut col = div().w_full().min_h(px(0.));
    if !(settled && !state.fold_to) {
        let piece = divider(state, skin, cx);
        col = if settled && state.fold_to {
            col.child(piece)
        } else {
            col.child(clip(28. * collapse, fade, piece))
        };
    }
    if !(settled && state.fold_to) {
        let piece = open_card(state, skin, cx);
        col = if settled && !state.fold_to {
            col.child(piece)
        } else {
            let h = card_height(skin.clean, state.extra_height()) * (1. - collapse);
            col.child(clip(h, 1. - fade, piece))
        };
    }
    col.into_any_element()
}

fn clip(h: f32, opacity: f32, child: AnyElement) -> AnyElement {
    div()
        .w_full()
        .h(px(h.max(0.)))
        .min_h(px(0.))
        .overflow_hidden()
        .opacity(opacity.clamp(0., 1.))
        .child(child)
        .into_any_element()
}

fn card_height(clean: bool, extra: f32) -> f32 {
    let rows = 8. + 48. * (LIMIT as f32 + (SEEDS.len() - LIMIT) as f32 * extra);
    if clean { 78. + rows } else { 74. + rows }
}

fn open_card(state: &AwayState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let head = header(state, skin);
    let rows = row_list(state, skin, cx);
    let foot = footer(state, skin, cx);
    if skin.clean {
        div()
            .rounded(px(12.))
            .bg(hue(skin.card))
            .shadow(draw::card_shadow(true, skin.line))
            .child(head)
            .child(hairline(skin.line))
            .child(rows)
            .child(hairline(skin.line))
            .child(foot)
            .into_any_element()
    } else {
        div()
            .p(px(4.))
            .rounded(px(16.))
            .bg(hue(skin.tray))
            .child(head)
            .child(
                div()
                    .rounded(px(12.))
                    .bg(hue(skin.card))
                    .shadow(draw::card_shadow(false, skin.line))
                    .child(rows),
            )
            .child(foot)
            .into_any_element()
    }
}

fn header(state: &AwayState, skin: &Skin) -> impl IntoElement {
    let (top, side, bottom) = if skin.clean {
        (10., 14., 9.)
    } else {
        (6., 10., 8.)
    };
    let when = format!(" · {}", state.away_text());
    div()
        .pt(px(top))
        .px(px(side))
        .pb(px(bottom))
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(12.))
        .gap_y(px(2.))
        .child(
            div()
                .flex_auto()
                .min_w_0()
                .flex()
                .items_baseline()
                .overflow_hidden()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(px(20.))
                        .text_color(hue(skin.strong))
                        .whitespace_nowrap()
                        .child("While you were away"),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::NORMAL)
                        .line_height(px(20.))
                        .text_color(hue(skin.muted))
                        .font_features(nums())
                        .whitespace_nowrap()
                        .child(when),
                ),
        )
        .child(counts(state, skin))
}

fn counts(state: &AwayState, skin: &Skin) -> impl IntoElement {
    let tally = state.tally();
    let mut row = div()
        .flex_shrink_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(6.))
        .whitespace_nowrap()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(skin.muted))
        .font_features(nums());
    let mut first = true;
    for kind in [Kind::Needs, Kind::Failed, Kind::Done] {
        let n = tally[kind as usize];
        if n == 0 {
            continue;
        }
        if !first {
            row = row.child(div().text_color(hue(skin.faint)).child("·"));
        }
        first = false;
        let fade =
            draw::ease_sch((state.count_ms[kind as usize] as f32 / FADE_MS as f32).clamp(0., 1.));
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .size(px(6.))
                        .rounded_full()
                        .bg(hue(kind_color(skin, kind))),
                )
                .child(
                    div()
                        .relative()
                        .top(px((1. - fade) * 4.))
                        .opacity(fade)
                        .child(count_label(kind, n)),
                ),
        );
    }
    row
}

fn row_list(state: &AwayState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let shown = LIMIT.min(SEEDS.len());
    let mut list = div().p(px(4.)).flex().flex_col();
    for index in 0..shown {
        list = list.child(row(state, skin, index, cx));
    }
    if SEEDS.len() > LIMIT && (state.more || state.extra_ms < EXTRA_MS) {
        list = list.child(extra_rows(state, skin, cx));
    }
    list.into_any_element()
}

fn extra_rows(state: &AwayState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut rows = div().flex().flex_col();
    for index in LIMIT..SEEDS.len() {
        rows = rows.child(row(state, skin, index, cx));
    }
    let rows = rows.into_any_element();
    if state.extra_ms >= EXTRA_MS {
        return rows;
    }
    let h = (SEEDS.len() - LIMIT) as f32 * 48. * state.extra_height();
    clip(h, state.extra_opacity(), rows)
}

fn row(state: &AwayState, skin: &Skin, index: usize, cx: &mut Context<Gallery>) -> AnyElement {
    let seed = &SEEDS[index];
    let kind = state.kind_at(index);
    let hover = hue(skin.hover);
    div()
        .h(px(48.))
        .pl(px(10.))
        .pr(px(8.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .gap(px(10.))
        .hover(move |el| el.bg(hover))
        .child(draw::mark(
            kind,
            state.pop_ms[index],
            state.breathe_ms,
            skin,
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(px(20.))
                        .text_color(hue(skin.ink))
                        .child(seed.title),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(hue(skin.muted))
                        .opacity(draw::detail_fade(state.pop_ms[index]))
                        .child(state.detail_at(index)),
                ),
        )
        .child(action(state, skin, index, kind, cx))
        .into_any_element()
}

fn action(
    state: &AwayState,
    skin: &Skin,
    index: usize,
    kind: Kind,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = SEEDS[index].id;
    let busy = state.retrying && index == BILLING;
    let needs = kind == Kind::Needs;
    let fg = if needs { skin.ink } else { skin.text };
    let hover_bg = hue(if skin.clean && !needs {
        skin.fill
    } else {
        skin.hover
    });
    let ink = hue(skin.ink);
    let mut button = div()
        .id(format!("away-{id}"))
        .relative()
        .h(px(26.))
        .min_w(px(56.))
        .px(px(10.))
        .rounded(px(6.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(16.))
        .whitespace_nowrap()
        .text_color(hue(fg));
    if needs {
        button = button
            .bg(hue(skin.card))
            .shadow(draw::card_shadow(skin.clean, skin.line));
    }
    button = button.hover(move |el| el.bg(hover_bg).text_color(ink));
    button = button.on_click(cx.listener(move |this, _, _, cx| {
        if this.away.folded() || (index >= LIMIT && !this.away.more) {
            return;
        }
        this.away.activate(id);
        cx.notify();
    }));
    button = button.child(
        div()
            .opacity(if busy { 0. } else { 1. })
            .child(action_label(kind)),
    );
    if busy {
        button = button.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(draw::spinner(state.spin_ms, skin.fill, skin.muted)),
        );
    }
    button.into_any_element()
}

fn footer(state: &AwayState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hidden = SEEDS.len().saturating_sub(LIMIT);
    let mut bar = div().flex().items_center().gap(px(4.));
    if skin.clean {
        bar = bar.pt(px(4.)).pb(px(6.)).px(px(6.));
    } else {
        bar = bar.pt(px(4.)).px(px(2.));
    }
    if hidden > 0 {
        bar = bar.child(more_button(state, skin, hidden, cx));
    }
    bar.child(got_it(skin, cx)).into_any_element()
}

fn more_button(
    state: &AwayState,
    skin: &Skin,
    hidden: usize,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let open = state.more;
    let label = if open {
        "Show less".to_string()
    } else {
        format!("Show {hidden} more")
    };
    let fill = hue(skin.fill);
    let ink = hue(skin.ink);
    div()
        .id("away-more")
        .h(px(28.))
        .px(px(8.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(4.))
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(16.))
        .whitespace_nowrap()
        .text_color(hue(skin.text))
        .hover(move |el| el.bg(fill).text_color(ink))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.away.folded() {
                return;
            }
            this.away.toggle_more();
            cx.notify();
        }))
        .child(label)
        .child(draw::chevron(open, skin.faint))
        .into_any_element()
}

fn got_it(skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let fill = hue(skin.fill);
    let ink = hue(skin.ink);
    div()
        .id("away-got-it")
        .ml_auto()
        .h(px(28.))
        .pl(px(8.))
        .pr(px(10.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(16.))
        .whitespace_nowrap()
        .text_color(hue(skin.text))
        .hover(move |el| el.bg(fill).text_color(ink))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.away.folded() {
                return;
            }
            this.away.fold(true);
            cx.notify();
        }))
        .child(draw::check_icon(skin.muted))
        .child("Got it")
        .into_any_element()
}

fn divider(state: &AwayState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let n = SEEDS.len();
    let word = if n == 1 { "update" } else { "updates" };
    let label = format!("You were away {} · {n} {word}", state.away_text());
    let needs = state.tally()[Kind::Needs as usize];
    let fill = hue(skin.fill);
    let ink = hue(skin.ink);
    let mut button = div()
        .id("away-collapsed")
        .h(px(28.))
        .pl(px(10.))
        .pr(px(8.))
        .rounded(px(14.))
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .flex_shrink_1()
        .cursor_pointer()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(skin.muted))
        .font_features(nums())
        .hover(move |el| el.bg(fill).text_color(ink))
        .on_click(cx.listener(|this, _, _, cx| {
            if !this.away.folded() {
                return;
            }
            this.away.fold(false);
            cx.notify();
        }));
    if !skin.clean {
        button = button.bg(hue(skin.tray));
    }
    if needs > 0 {
        button = button.child(
            div()
                .size(px(6.))
                .flex_shrink_0()
                .rounded_full()
                .bg(hue(skin.needs)),
        );
    }
    button = button
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(label),
        )
        .child(draw::chevron(false, skin.faint));
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .w_full()
        .min_w_0()
        .child(rule(skin.rule))
        .child(button)
        .child(rule(skin.rule))
        .into_any_element()
}

fn rule(color: u32) -> impl IntoElement {
    div().flex_1().min_w(px(8.)).h(px(0.5)).bg(hue(color))
}

fn hairline(color: u32) -> impl IntoElement {
    div().h(px(0.5)).w_full().bg(hue(color))
}
