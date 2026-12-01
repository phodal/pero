//! Root Cause Tree — the affectUI Clean and Default previews.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::root_cause_tree_draw::*;

const STEP: f32 = 900.;
const LOOP: f32 = 22_500.;
const TREE_W: f32 = 680.;
const TREE_H: f32 = 340.;
const CARD_H: f32 = 84.;

const LEFT: [f32; 6] = [238., 86.5, 0., 173., 346., 519.];
const TOP: [f32; 6] = [0., 128., 256., 256., 128., 128.];
const WIDTH: [f32; 6] = [204., 161., 161., 161., 161., 161.];
const DEPTH: [u8; 6] = [0, 1, 2, 2, 1, 1];
const PARENT: [u8; 6] = [255, 0, 1, 1, 0, 0];

struct Cause {
    title: &'static str,
    files: &'static [&'static str],
    verdict: &'static str,
    kind: &'static str,
    source: &'static str,
    body: &'static str,
    logo: Logo,
}

#[derive(Clone, Copy)]
enum Logo {
    Term,
    Stripe,
    Git,
    Db,
}

const NODES: [Cause; 6] = [
    Cause {
        title: "Checkout tests failing",
        files: &["tests/checkout.test.ts"],
        verdict: "",
        kind: "",
        source: "",
        body: "",
        logo: Logo::Term,
    },
    Cause {
        title: "Coupon ignored",
        files: &["app/checkout/coupon.ts", "app/cart/total.ts"],
        verdict: "Both halves are true \u{2013} the discount goes out wrong and the cart throws it away.",
        kind: "",
        source: "",
        body: "",
        logo: Logo::Stripe,
    },
    Cause {
        title: "Sent as amount",
        files: &["app/checkout/coupon.ts"],
        verdict: "The coupon goes out as 20 \u{2013} Stripe reads that as $20 off, not 20 %.",
        kind: "Diff",
        source: "app/checkout/coupon.ts",
        body: "- discounts: [{ coupon: code, amount_off: value }]\n+ discounts: [{ coupon: code, percent_off: value }]",
        logo: Logo::Stripe,
    },
    Cause {
        title: "Cart drops it",
        files: &["app/cart/total.ts", "app/cart/use-cart.ts"],
        verdict: "The cart recomputes its total after the coupon, so the discount is dropped.",
        kind: "Log",
        source: "checkout.test.ts",
        body: "applyCoupon(LAUNCH20)   total 199.00 \u{2192} 159.20\nupdateCart()            total 159.20 \u{2192} 199.00\n\u{2715} expected 159.20, received 199.00",
        logo: Logo::Git,
    },
    Cause {
        title: "Stripe errors",
        files: &["logs/stripe.log"],
        verdict: "Every Stripe call in the run came back fine \u{2013} 14 of 14 with 200.",
        kind: "Tool call",
        source: "stripe.logs.list",
        body: "{ \"since\": \"14:02\", \"status\": \"error\" }\n\u{2192} 0 results",
        logo: Logo::Stripe,
    },
    Cause {
        title: "Stale fixtures",
        files: &["fixtures/prices.json"],
        verdict: "The fixtures were made this morning \u{2013} every price ID still matches.",
        kind: "Query",
        source: "fixtures/prices.json",
        body: "price_monthly   1900   \u{2713} in Stripe\nprice_yearly   18000   \u{2713} in Stripe",
        logo: Logo::Db,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Open,
    Checking,
    Ruled,
    Confirmed,
}

pub(super) struct RootCauseTreeState {
    pub(super) auto: bool,
    ms: f32,
    ui: f32,
    pick: Option<u8>,
    prev_pick: Option<u8>,
    pick_at: f32,
    sheet_at: f32,
    fixed: bool,
}

impl RootCauseTreeState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            ms: 0.,
            ui: 0.,
            pick: None,
            prev_pick: None,
            pick_at: 0.,
            sheet_at: 0.,
            fixed: false,
        }
    }

    pub(super) fn tick(&mut self) {
        self.ui += 50.;
        if !self.auto {
            return;
        }
        self.ms += 50.;
        if self.ms >= LOOP {
            self.ms = 0.;
        }
        if self.step() < 14 {
            self.fixed = false;
        }
    }

    fn step(&self) -> u32 {
        (self.ms / STEP).floor() as u32
    }

    fn pause(&mut self) {
        self.auto = false;
    }

    fn choose(&mut self, index: u8) {
        self.prev_pick = self.pick;
        self.pick = if self.pick == Some(index) {
            None
        } else {
            Some(index)
        };
        self.pick_at = self.ui;
        self.sheet_at = self.ui;
        self.auto = false;
    }

    fn retry(&mut self) {
        self.auto = false;
        self.fixed = false;
        self.ms = 0.;
        self.sheet_at = self.ui;
    }

    fn fix(&mut self) {
        self.auto = false;
        self.fixed = true;
        if self.step() < 15 {
            self.ms = 15. * STEP;
        }
    }
}

fn phase(i: u8, step: u32) -> Phase {
    match i {
        1 if step >= 14 => Phase::Confirmed,
        1 if step >= 8 => Phase::Checking,
        2 if step >= 11 => Phase::Confirmed,
        2 if step >= 9 => Phase::Checking,
        3 if step >= 14 => Phase::Confirmed,
        3 if step >= 12 => Phase::Checking,
        4 if step >= 4 => Phase::Ruled,
        4 if step >= 2 => Phase::Checking,
        5 if step >= 7 => Phase::Ruled,
        5 if step >= 5 => Phase::Checking,
        _ => Phase::Open,
    }
}

fn busy(step: u32) -> bool {
    (1..6).any(|i| phase(i, step) == Phase::Checking)
}

fn found(step: u32) -> bool {
    phase(1, step) == Phase::Confirmed
}

fn is_cause(i: u8, step: u32) -> bool {
    matches!(i, 2 | 3) && phase(i, step) == Phase::Confirmed
}

fn linked(i: u8, step: u32) -> bool {
    match i {
        0 | 1 | 2 => step >= 11,
        3 => step >= 14,
        _ => false,
    }
}

fn gate_lit(i: u8, step: u32) -> bool {
    match i {
        0 => linked(1, step),
        1 => linked(2, step) || linked(3, step),
        _ => false,
    }
}

fn focus(step: u32, pick: Option<u8>) -> u8 {
    if let Some(i) = pick {
        return i;
    }
    for i in 1..6 {
        if phase(i, step) == Phase::Checking {
            return i;
        }
    }
    for i in [2u8, 3] {
        if phase(i, step) == Phase::Confirmed {
            return i;
        }
    }
    0
}

fn checked_at(i: u8, step: u32) -> Option<u32> {
    match phase(i, step) {
        Phase::Ruled | Phase::Confirmed => Some(match i {
            1 | 3 => 14,
            2 => 11,
            4 => 4,
            5 => 7,
            _ => return None,
        }),
        _ => None,
    }
}

fn label(phase: Phase) -> &'static str {
    match phase {
        Phase::Open => "Not checked",
        Phase::Checking => "Checking",
        Phase::Ruled => "Ruled out",
        Phase::Confirmed => "Confirmed",
    }
}

fn stamp(at: u32) -> String {
    let secs = ((161_000 + at * 4_000) as f32 / 1_000.).round() as u32;
    format!("{}:{:02}", secs / 60, secs % 60)
}

fn timed(i: u8, step: u32) -> String {
    match checked_at(i, step) {
        Some(at) => format!(" \u{00b7} {}", stamp(at)),
        None => String::new(),
    }
}

fn standing(i: u8, step: u32) -> String {
    let name = if is_cause(i, step) {
        "Root cause"
    } else {
        label(phase(i, step))
    };
    format!("{name}{}", timed(i, step))
}

fn detail(state: &RootCauseTreeState) -> &'static str {
    if state.fixed {
        "Fix pushed \u{2013} re-running"
    } else {
        "4 of 12"
    }
}

fn center(i: u8) -> f32 {
    LEFT[i as usize] + WIDTH[i as usize] * 0.5
}

fn along(now: bool, prev: bool, into: f32) -> f32 {
    if now == prev {
        return if now { 1. } else { 0. };
    }
    let t = ease((into / 300.).min(1.));
    if now {
        t
    } else {
        1. - t
    }
}

fn blend(step: u32, ms: f32, color: impl Fn(u32) -> u32) -> u32 {
    if step == 0 {
        return color(0);
    }
    mix(
        color(step - 1),
        color(step),
        ease(((ms % STEP) / 300.).min(1.)),
    )
}

fn reveal(i: u8, ms: f32, step: u32) -> f32 {
    if i == 0 || !linked(i, step) {
        return 0.;
    }
    let born = if i == 3 { 14. } else { 11. };
    let delay = (2. - f32::from(DEPTH[i as usize])) * 380.;
    ease_draw(((ms - born * STEP - delay) / 520.).clamp(0., 1.))
}

fn popped(step: u32, ms: f32, at: u32, delay: f32) -> Option<f32> {
    if step < at {
        return None;
    }
    let start = at as f32 * STEP + delay;
    if ms < start {
        return Some(0.);
    }
    Some(ease_draw(((ms - start) / 260.).min(1.)))
}

fn live_opacity(ms: f32) -> f32 {
    let step = (ms / STEP).floor() as u32;
    let on = busy(step);
    let prev = step > 0 && busy(step - 1);
    if on == prev {
        return if on { 1. } else { 0. };
    }
    let t = ease(((ms % STEP) / 200.).min(1.));
    if on {
        t
    } else {
        1. - t
    }
}

fn sheet_fade(state: &RootCauseTreeState) -> f32 {
    if !state.auto || state.pick.is_some() {
        return ease(((state.ui - state.sheet_at) / 220.).clamp(0., 1.));
    }
    let step = state.step();
    let now = focus(step, None);
    let mut since = step;
    while since > 0 && focus(since - 1, None) == now {
        since -= 1;
    }
    ease(((state.ms - since as f32 * STEP) / 220.).clamp(0., 1.))
}

fn card_opacity(state: &RootCauseTreeState, i: u8) -> f32 {
    let now = state.pick.is_some() && state.pick != Some(i);
    let then = state.prev_pick.is_some() && state.prev_pick != Some(i);
    let t = ease(((state.ui - state.pick_at) / 200.).clamp(0., 1.));
    let a = if then { 0.5 } else { 1. };
    let b = if now { 0.5 } else { 1. };
    a + (b - a) * t
}

fn wash_of(i: u8, state: &RootCauseTreeState) -> f32 {
    let step = state.step();
    let ruled = phase(i, step) == Phase::Ruled;
    let prev = step > 0 && phase(i, step - 1) == Phase::Ruled;
    along(ruled, prev, state.ms % STEP)
}

fn name_color(i: u8, step: u32, ms: f32, tone: &Palette) -> u32 {
    blend(step, ms, |s| {
        if i == 0 {
            tone.strong
        } else if phase(i, s) == Phase::Ruled {
            tone.muted
        } else {
            tone.ink
        }
    })
}

fn mark_color(i: u8, step: u32, ms: f32, tone: &Palette) -> u32 {
    blend(step, ms, |s| {
        if i == 0 || phase(i, s) == Phase::Confirmed {
            tone.danger_fg
        } else {
            tone.muted
        }
    })
}

fn gate_color(i: u8, step: u32, ms: f32, tone: &Palette) -> u32 {
    blend(step, ms, |s| {
        if gate_lit(i, s) {
            tone.brand_fg
        } else {
            tone.muted
        }
    })
}

fn verdict_of(i: u8, step: u32) -> Option<(&'static str, bool)> {
    if i != 0 && matches!(phase(i, step), Phase::Ruled | Phase::Confirmed) {
        return Some((NODES[i as usize].verdict, false));
    }
    if i == 0 {
        return if found(step) {
            None
        } else {
            Some(("5 hypotheses to check.", true))
        };
    }
    if phase(i, step) == Phase::Checking {
        Some(("Checking this now\u{2026}", true))
    } else {
        Some(("Not checked yet.", true))
    }
}

fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn logo_glyph(logo: Logo) -> Glyph {
    match logo {
        Logo::Term => Glyph::Term,
        Logo::Stripe => Glyph::Stripe,
        Logo::Git => Glyph::Git,
        Logo::Db => Glyph::Db,
    }
}

fn logo_color(logo: Logo, wash: f32, tone: &Palette) -> Hsla {
    hue(match logo {
        Logo::Stripe => mix(0x635bffff, 0x707070ff, wash),
        Logo::Db => mix(0x13b3a0ff, 0x818181ff, wash),
        Logo::Term | Logo::Git => tone.strong,
    })
}

fn status_glyph(i: u8, step: u32, turn: f32) -> (Glyph, f32) {
    if i == 0 {
        return (Glyph::Warn, 12.);
    }
    let glyph = match phase(i, step) {
        Phase::Checking => Glyph::Spin(turn),
        Phase::Ruled => Glyph::Cross,
        Phase::Confirmed => Glyph::Dot,
        Phase::Open => Glyph::Open,
    };
    (glyph, 10.)
}

pub(super) fn root_cause_tree_view(
    state: &RootCauseTreeState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let tone = palette(look);
    div()
        .id("root-cause-tree")
        .w(px(TREE_W))
        .flex()
        .flex_col()
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(hue(tone.text))
        .on_click(cx.listener(|g, _, _, cx| {
            g.root_cause_tree.pause();
            cx.notify();
        }))
        .child(header(state, &tone))
        .child(tree(state, &tone, cx))
        .child(panel(state, &tone, cx))
        .into_any_element()
}

fn header(state: &RootCauseTreeState, tone: &Palette) -> AnyElement {
    let ruled = (1..6)
        .filter(|i| phase(*i, state.step()) == Phase::Ruled)
        .count();
    head_bar(
        live_opacity(state.ms),
        (state.ms % STEP) / STEP,
        ruled,
        tone,
    )
}

fn tree(state: &RootCauseTreeState, tone: &Palette, cx: &mut Context<Gallery>) -> AnyElement {
    let step = state.step();
    let mut wires = Vec::new();
    for i in 1..6 {
        let parent = PARENT[i as usize];
        wires.push(Wire {
            child_x: center(i),
            child_y: TOP[i as usize],
            parent_x: center(parent),
            parent_y: TOP[parent as usize] + CARD_H,
            ruled: phase(i, step) == Phase::Ruled,
            reveal: reveal(i, state.ms, step),
        });
    }
    let rail = hue(tone.rail);
    let lit = hue(tone.path);
    let mut cards = Vec::new();
    for i in 0..6 {
        cards.push(card(i, state, tone, cx));
    }
    div()
        .relative()
        .w(px(TREE_W))
        .h(px(TREE_H))
        .child(
            div().absolute().inset_0().child(
                canvas(
                    move |_, _, _| {},
                    move |bounds, _, window, _| paint_wires(bounds, &wires, rail, lit, window),
                )
                .size_full(),
            ),
        )
        .children(cards)
        .child(gate(0, state, tone))
        .child(gate(1, state, tone))
        .into_any_element()
}

fn gate(i: u8, state: &RootCauseTreeState, tone: &Palette) -> AnyElement {
    // Border box at 9.5px/600 with padding 0 5px. Tracking is 0.5px and is not drawn.
    let (word, width) = if i == 0 { ("OR", 25.25) } else { ("AND", 32.086) };
    let step = state.step();
    div()
        .absolute()
        .left(px(center(i) - width * 0.5))
        .top(px(TOP[i as usize] + CARD_H + 44. * 0.31 - 8.))
        .w(px(width))
        .h(px(16.))
        .rounded(px(4.))
        .bg(hue(tone.card))
        .shadow(rest_shadow(tone.clean))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(9.5))
        .line_height(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(hue(gate_color(i, step, state.ms, tone)))
        .child(word)
        .into_any_element()
}

fn card(
    i: u8,
    state: &RootCauseTreeState,
    tone: &Palette,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let step = state.step();
    let ruled = phase(i, step) == Phase::Ruled;
    let raised = focus(step, state.pick) == i && !ruled;
    let shadow = if ruled {
        off_shadow(tone.clean)
    } else if raised {
        hover_shadow(tone.clean)
    } else {
        rest_shadow(tone.clean)
    };
    let face = (1. - wash_of(i, state)).max(0.001);
    let top = top_row(i, state, tone);
    let files = files_line(i, tone);
    let meta = meta_row(i, state, tone);
    let index = i;
    let mut shell = div()
        .id(format!("rct-card-{i}"))
        .absolute()
        .left(px(LEFT[i as usize]))
        .top(px(TOP[i as usize]))
        .w(px(WIDTH[i as usize]))
        .h(px(CARD_H))
        .opacity(card_opacity(state, i))
        .cursor_pointer();
    if tone.clean {
        shell = shell
            .rounded(px(10.))
            .shadow(shadow.clone())
            .pt(px(10.))
            .px(px(10.))
            .pb(px(9.))
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(6.))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(10.))
                    .bg(hue(tone.card))
                    .opacity(face),
            )
            .child(top)
            .child(files)
            .child(meta);
        if !ruled {
            shell = shell.hover(move |el| el.shadow(hover_shadow(true)));
        }
    } else {
        let mut inner = div()
            .relative()
            .flex_1()
            .rounded(px(9.))
            .shadow(shadow)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(9.))
                    .bg(hue(tone.card))
                    .opacity(face),
            )
            .child(
                div()
                    .pt(px(7.))
                    .px(px(8.))
                    .pb(px(7.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(top)
                    .child(files),
            );
        if !ruled {
            inner = inner.hover(|el| el.shadow(hover_shadow(false)));
        }
        shell = shell
            .rounded(px(12.))
            .bg(hue(tone.tray))
            .p(px(3.))
            .flex()
            .flex_col()
            .child(inner)
            .child(meta);
    }
    shell
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.root_cause_tree.choose(index);
            cx.notify();
        }))
        .into_any_element()
}

fn top_row(i: u8, state: &RootCauseTreeState, tone: &Palette) -> AnyElement {
    let wash = wash_of(i, state);
    div()
        .h(px(18.))
        .flex()
        .items_center()
        .gap(px(7.))
        .min_w_0()
        .child(tile(
            NODES[i as usize].logo,
            wash,
            1. - 0.4 * wash,
            tone,
            false,
        ))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(13.))
                .line_height(px(18.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(name_color(i, state.step(), state.ms, tone)))
                .child(NODES[i as usize].title),
        )
        .into_any_element()
}

fn tile(logo: Logo, wash: f32, opacity: f32, tone: &Palette, nudge: bool) -> AnyElement {
    mark_tile(
        logo_glyph(logo),
        logo_color(logo, wash, tone),
        opacity,
        tone,
        nudge,
    )
}

fn files_line(i: u8, tone: &Palette) -> AnyElement {
    let files = NODES[i as usize].files;
    let mut row = div().h(px(18.)).flex().items_center().gap(px(4.)).min_w_0();
    if let Some(first) = files.first() {
        row = row.child(chip(base(first), tone));
        if files.len() > 1 {
            row = row.child(
                div()
                    .flex_none()
                    .text_size(px(11.))
                    .line_height(px(18.))
                    .text_color(hue(tone.muted))
                    .font_features(nums())
                    .child(format!("+{}", files.len() - 1)),
            );
        }
    }
    row.into_any_element()
}

fn meta_row(i: u8, state: &RootCauseTreeState, tone: &Palette) -> AnyElement {
    let step = state.step();
    let turn = (state.ms % STEP) / STEP;
    let tall = !tone.clean;
    let mut row = div()
        .h(px(if tall { 22. } else { 18. }))
        .flex()
        .items_center()
        .gap(px(5.))
        .min_w_0();
    if tall {
        row = row.pt(px(3.)).pl(px(7.)).pr(px(6.));
    }
    let (glyph, side) = status_glyph(i, step, turn);
    row = row.child(
        div()
            .w(px(10.))
            .h(px(16.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(icon(glyph, side, hue(mark_color(i, step, state.ms, tone)))),
    );
    if i == 0 {
        row = row
            .child(badge("Failed", tone.danger_bg, tone.danger_fg, 1., false))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .text_color(hue(tone.muted))
                    .child(detail(state)),
            );
        if found(step) {
            let pop = popped(step, state.ms, 14, 700.).unwrap_or(0.);
            row = row.child(badge(
                "Cause found",
                tone.brand_bg,
                tone.brand_fg,
                pop,
                true,
            ));
        } else if busy(step) {
            row = row.child(
                div()
                    .ml_auto()
                    .flex_none()
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .text_color(hue(tone.muted))
                    .whitespace_nowrap()
                    .child("Investigating"),
            );
        }
    } else if is_cause(i, step) {
        let at = if i == 2 { 11 } else { 14 };
        let pop = popped(step, state.ms, at, 0.).unwrap_or(0.);
        row = row.child(badge(
            "Root cause",
            tone.danger_bg,
            tone.danger_fg,
            pop,
            false,
        ));
    } else {
        let quiet = phase(i, step) == Phase::Open;
        row = row.child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(hue(if quiet { tone.faint } else { tone.muted }))
                .font_features(nums())
                .child(format!("{}{}", label(phase(i, step)), timed(i, step))),
        );
    }
    row.into_any_element()
}

fn panel(state: &RootCauseTreeState, tone: &Palette, cx: &mut Context<Gallery>) -> AnyElement {
    let step = state.step();
    let i = focus(step, state.pick);
    let proof = matches!(phase(i, step), Phase::Ruled | Phase::Confirmed)
        && !NODES[i as usize].body.is_empty();
    let mut facts = div().flex().flex_col().gap(px(8.)).min_w_0();
    if let Some((text, quiet)) = verdict_of(i, step) {
        facts = facts.child(
            div()
                .text_size(px(12.5))
                .line_height(px(18.))
                .text_color(hue(if quiet { tone.muted } else { tone.text }))
                .whitespace_normal()
                .child(text.to_string()),
        );
    }
    if !NODES[i as usize].files.is_empty() {
        let mut row = div().flex().flex_wrap().gap(px(4.)).min_w_0();
        for file in NODES[i as usize].files {
            row = row.child(chip(file, tone));
        }
        facts = facts.child(row);
    }
    if proof {
        let node = &NODES[i as usize];
        facts = facts.child(evidence(i, node.kind, node.source, node.body, tone));
    }
    let actions = if is_cause(i, step) {
        Some(action_row(tone, cx))
    } else {
        None
    };
    let mut inner = div().opacity(sheet_fade(state).max(0.001));
    if tone.clean {
        inner = inner
            .pt(px(12.))
            .px(px(14.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(8.));
    } else {
        inner = inner.p(px(4.)).flex().flex_col().gap(px(4.));
    }
    inner = inner.child(sheet_head(i, state, tone));
    if tone.clean {
        inner = inner.child(facts);
    } else {
        inner = inner.child(
            div()
                .rounded(px(10.))
                .bg(hue(tone.card))
                .shadow(rest_shadow(false))
                .pt(px(10.))
                .px(px(12.))
                .pb(px(10.))
                .child(facts),
        );
    }
    if let Some(actions) = actions {
        inner = inner.child(actions);
    }
    let mut shell = div().mt(px(18.)).overflow_hidden();
    if tone.clean {
        shell = shell
            .rounded(px(12.))
            .bg(hue(tone.card))
            .shadow(rest_shadow(true));
    } else {
        shell = shell.rounded(px(14.)).bg(hue(tone.tray));
    }
    shell.child(inner).into_any_element()
}

fn sheet_head(i: u8, state: &RootCauseTreeState, tone: &Palette) -> AnyElement {
    let wash = wash_of(i, state);
    let mut head = div().flex().items_start().gap(px(6.)).min_w_0();
    if !tone.clean {
        head = head.pt(px(6.)).px(px(8.)).pb(px(4.));
    }
    head = head
        .child(tile(
            NODES[i as usize].logo,
            wash,
            1. - 0.4 * wash,
            tone,
            true,
        ))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .font_weight(FontWeight::MEDIUM)
                .line_height(px(20.))
                .text_color(hue(tone.strong))
                .whitespace_normal()
                .child(NODES[i as usize].title),
        );
    if i != 0 {
        head = head.child(
            div()
                .ml_auto()
                .pt(px(2.))
                .flex_none()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(hue(tone.muted))
                .font_features(nums())
                .whitespace_nowrap()
                .child(standing(i, state.step())),
        );
    }
    head.into_any_element()
}

fn action_row(tone: &Palette, cx: &mut Context<Gallery>) -> AnyElement {
    let retry = button("rct-retry", "Retry from here", false, tone, cx, false);
    let fix = button("rct-fix", "Fix it", true, tone, cx, true);
    div()
        .flex()
        .justify_end()
        .gap(px(6.))
        .pt(px(2.))
        .child(retry)
        .child(fix)
        .into_any_element()
}

fn button(
    id: &'static str,
    label: &str,
    primary: bool,
    tone: &Palette,
    cx: &mut Context<Gallery>,
    fix: bool,
) -> AnyElement {
    let mut el = div()
        .id(id)
        .h(px(24.))
        .px(px(8.))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(6.))
        .text_size(px(12.))
        .line_height(px(24.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer();
    if primary {
        el = el
            .bg(hue(tone.solid))
            .text_color(hue(tone.on_solid))
            .hover(|el| el.opacity(0.88));
    } else {
        let well = tone.well;
        el = el
            .bg(hue(tone.card))
            .shadow(rest_shadow(tone.clean))
            .text_color(hue(tone.ink))
            .hover(move |el| el.bg(hue(well)));
    }
    el.on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        if fix {
            g.root_cause_tree.fix();
        } else {
            g.root_cause_tree.retry();
        }
        cx.notify();
    }))
    .child(label.to_string())
    .into_any_element()
}
