//! Fallback Chain — request, four models, and the answer that gets through.
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::fallback_chain_card::{models, popover};
use super::fallback_chain_draw::*;
use super::gallery::Gallery;
use super::lanes::Look;

const LEAD: f64 = 0.8;
const CYCLE: f32 = 13.;
pub(super) const LIMIT: f64 = 5000.;
pub(super) const BLOCKS: usize = 39;
const FLOW_W: f32 = 740.;
pub(super) const FLOW_H: f32 = 314.;
pub(super) const ROW_X: f32 = 16.;
pub(super) const ROW_Y: f32 = 22.;
const NODE_W: f32 = 140.;
const NODE_H: f32 = 52.;
pub(super) const MODEL_W: f32 = 332.;
pub(super) const POP_W: f32 = 280.;
const MID_Y: f32 = 135.;

pub(super) struct Spec {
    pub(super) model: &'static str,
    pub(super) provider: &'static str,
    pub(super) region: &'static str,
    pub(super) price: &'static str,
    pub(super) end: f64,
    pub(super) ok: bool,
    pub(super) spend: f64,
    pub(super) reason: &'static str,
    pub(super) note: &'static str,
    pub(super) after: &'static str,
    pub(super) after_v: &'static str,
    pub(super) logo: Glyph,
    pub(super) brand: Glyph,
}

pub(super) const SPECS: [Spec; 4] = [
    Spec {
        model: "Claude Opus 5.5",
        provider: "AWS Bedrock",
        region: "us-east-1",
        price: "$5 / $25 per 1M",
        end: 1.6,
        ok: false,
        spend: 0.,
        reason: "Rate limited · 429",
        note: "",
        after: "Code",
        after_v: "429 · Too many requests",
        logo: Glyph::Claude,
        brand: Glyph::Amazon,
    },
    Spec {
        model: "GPT-6",
        provider: "Azure OpenAI",
        region: "Sweden Central",
        price: "$1.25 / $10 per 1M",
        end: 6.6,
        ok: false,
        spend: 0.0006,
        reason: "Timed out",
        note: "",
        after: "Tokens",
        after_v: "1,284 in · 0 out",
        logo: Glyph::Openai,
        brand: Glyph::Microsoft,
    },
    Spec {
        model: "Gemini 3.8 Pro",
        provider: "Google Vertex",
        region: "europe-west4",
        price: "$1.25 / $5 per 1M",
        end: 8.5,
        ok: true,
        spend: 0.0021,
        reason: "",
        note: "412 tokens",
        after: "Tokens",
        after_v: "1,284 in · 412 out",
        logo: Glyph::Gemini,
        brand: Glyph::Google,
    },
    Spec {
        model: "Grok 4",
        provider: "xAI",
        region: "us-west",
        price: "$3 / $15 per 1M",
        end: -1.,
        ok: true,
        spend: 0.,
        reason: "",
        note: "",
        after: "",
        after_v: "",
        logo: Glyph::Grok,
        brand: Glyph::Grok,
    },
];

pub(super) const REQ_QUOTE: &str = "Summarize this ticket for the on-call engineer: what broke, who's affected and what the customer already tried.";
pub(super) const RES_QUOTE: &str = "Checkout fails for EU cards since 14:02 – about 40 merchants affected. The customer cleared caches and retried; the logs point to the new 3-D Secure step.";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    Waiting,
    Trying,
    Failed,
    Answered,
    Skipped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Waiting,
    Trying,
    Failed,
    Answered,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tip {
    Request,
    Model(usize),
    Response,
}

#[derive(Clone, Copy)]
pub(super) struct Live {
    pub(super) status: Status,
    pub(super) ms: f64,
    pub(super) cost: f64,
    pub(super) done: bool,
}

pub(super) struct Frame {
    pub(super) rows: [Live; 4],
    pub(super) phase: Phase,
    pub(super) started: usize,
    pub(super) time: f64,
    pub(super) cost: f64,
    pub(super) trying: Option<usize>,
    pub(super) answered: Option<usize>,
    pub(super) failed: usize,
}

pub(super) struct Row {
    pub(super) label: &'static str,
    pub(super) value: String,
    pub(super) bad: bool,
}

pub(super) struct FallbackChainState {
    pub(super) auto: bool,
    clock: f32,
    epoch: u32,
    pub(super) hover: Option<Tip>,
    pub(super) pin: Option<Tip>,
}

impl FallbackChainState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            epoch: 0,
            hover: None,
            pin: None,
        }
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.clock += 0.05;
        if self.clock >= CYCLE {
            self.clock = 0.;
            self.epoch = self.epoch.wrapping_add(1);
        }
    }
}

fn scene(clock: f32) -> Frame {
    let gone = clock as f64 - LEAD;
    let mut gate = if gone < 0. { 0 } else { 1 };
    let mut cursor = 0.;
    let mut rows = [Live {
        status: Status::Waiting,
        ms: 0.,
        cost: 0.,
        done: false,
    }; 4];
    for i in 0..4 {
        let spec = &SPECS[i];
        if gate == 2 {
            rows[i].status = Status::Skipped;
            continue;
        }
        if gate == 0 {
            continue;
        }
        let start = cursor;
        if spec.end < 0. || gone < spec.end {
            gate = 0;
            let span = spec.end - start;
            let frac = if spec.end < 0. || span <= 0. {
                0.
            } else {
                ((gone - start) / span).clamp(0., 1.)
            };
            rows[i] = Live {
                status: Status::Trying,
                ms: (gone - start).max(0.) * 1000.,
                cost: spec.spend * frac,
                done: false,
            };
        } else {
            cursor = spec.end;
            if spec.ok {
                gate = 2;
            }
            rows[i] = Live {
                status: if spec.ok {
                    Status::Answered
                } else {
                    Status::Failed
                },
                ms: (spec.end - start) * 1000.,
                cost: spec.spend,
                done: true,
            };
        }
    }
    let trying = rows.iter().position(|row| row.status == Status::Trying);
    let answered = rows.iter().position(|row| row.status == Status::Answered);
    let failed = rows
        .iter()
        .filter(|row| row.status == Status::Failed)
        .count();
    let dead = failed > 0
        && rows
            .iter()
            .all(|row| matches!(row.status, Status::Failed | Status::Skipped));
    let phase = if answered.is_some() {
        Phase::Answered
    } else if dead {
        Phase::Failed
    } else if trying.is_some() {
        Phase::Trying
    } else {
        Phase::Waiting
    };
    let mut started = 0;
    let mut time = 0.;
    let mut cost = 0.;
    for row in &rows {
        if matches!(
            row.status,
            Status::Trying | Status::Failed | Status::Answered
        ) {
            started += 1;
            time += row.ms;
            cost += row.cost;
        }
    }
    Frame {
        rows,
        phase,
        started,
        time,
        cost,
        trying,
        answered,
        failed,
    }
}

pub(super) fn fmt_time(ms: f64) -> String {
    let t = ms.max(0.);
    if t < 1000. {
        format!("{:.0}ms", (t / 10.).round() * 10.)
    } else if t < 60_000. {
        format!("{:.1}s", t / 1000.)
    } else {
        let secs = (t / 1000.).round() as i64;
        format!("{}m {:02}s", secs / 60, secs % 60)
    }
}

pub(super) fn fmt_cost(value: f64) -> String {
    let t = value.max(0.);
    if t == 0. {
        "$0".into()
    } else if t < 1e-4 {
        "<$0.0001".into()
    } else if t < 0.01 {
        format!("${t:.4}")
    } else if t < 1. {
        format!("${t:.3}")
    } else {
        format!("${t:.2}")
    }
}

pub(super) fn going(status: Status) -> bool {
    matches!(status, Status::Trying | Status::Failed | Status::Answered)
}

#[rustfmt::skip]
fn phase_key(phase: Phase) -> &'static str {
    match phase { Phase::Waiting => "wait", Phase::Trying => "try", Phase::Failed => "fail", Phase::Answered => "ok" }
}

pub(super) fn status_key(status: Status) -> &'static str {
    match status {
        Status::Waiting => "wait",
        Status::Trying => "try",
        Status::Failed => "fail",
        Status::Answered => "ok",
        Status::Skipped => "skip",
    }
}

pub(super) fn badge_word(status: Status) -> &'static str {
    match status {
        Status::Waiting => "Waiting",
        Status::Trying => "Trying",
        Status::Failed => "Failed",
        Status::Answered => "Answered",
        Status::Skipped => "Not needed",
    }
}

pub(super) fn status_line(
    spec: &Spec,
    row: &Live,
    index: usize,
    started: usize,
    phase: Phase,
) -> String {
    match row.status {
        Status::Trying => "Trying…".into(),
        Status::Failed => {
            if spec.reason.is_empty() {
                "Failed".into()
            } else {
                spec.reason.into()
            }
        }
        Status::Answered => {
            if spec.note.is_empty() {
                "Answered".into()
            } else {
                format!("Answered · {}", spec.note)
            }
        }
        Status::Skipped => "Not needed".into(),
        Status::Waiting => {
            if phase == Phase::Trying && index == started {
                "Up next".into()
            } else {
                "Waiting".into()
            }
        }
    }
}

pub(super) fn status_ink(status: Status, skin: &Skin) -> u32 {
    match status {
        Status::Trying => skin.accent,
        Status::Failed => skin.fail,
        Status::Answered => skin.ok,
        _ => skin.muted,
    }
}

pub(super) fn tone_ink(status: Status, skin: &Skin) -> (u32, u32) {
    match status {
        Status::Trying => (skin.accent_bg, skin.accent),
        Status::Failed => (skin.fail_bg, skin.fail),
        Status::Answered => (skin.ok_bg, skin.ok),
        _ => (skin.fill, skin.text),
    }
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn weight(clean: bool) -> FontWeight {
    if clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    }
}

pub(super) fn hit(
    el: Div,
    id: impl Into<ElementId>,
    tip: Tip,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let hover_tip = tip;
    let click_tip = tip;
    el.id(id)
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.fallback_chain.hover = Some(hover_tip);
            } else if g.fallback_chain.hover == Some(hover_tip) {
                g.fallback_chain.hover = None;
            }
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.fallback_chain.auto = false;
            g.fallback_chain.pin = if g.fallback_chain.pin == Some(click_tip) {
                None
            } else {
                Some(click_tip)
            };
            cx.notify();
        }))
}

pub(super) fn clip(
    text: impl Into<String>,
    size: f32,
    lh: f32,
    face: FontWeight,
    color: u32,
) -> AnyElement {
    div()
        .min_w_0()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(face)
        .text_color(hue(color))
        .child(text.into())
        .into_any_element()
}

pub(super) fn swap(id: impl Into<ElementId>, body: impl IntoElement) -> AnyElement {
    div()
        .child(body)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(300)).with_easing(ease_soft),
            |el, t| {
                el.opacity(t.max(0.001))
                    .mt(px(2. * (1. - t)))
                    .mb(px(-2. * (1. - t)))
            },
        )
        .into_any_element()
}

pub(super) fn shine(
    id: String,
    on: bool,
    text: String,
    size: f32,
    lh: f32,
    face: FontWeight,
    color: u32,
) -> AnyElement {
    let label = div()
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(face)
        .text_color(hue(color))
        .font_features(nums())
        .whitespace_nowrap()
        .child(text);
    if !on {
        return label.into_any_element();
    }
    label
        .with_animation(
            id,
            Animation::new(Duration::from_millis(2600)).repeat(),
            |el, t| {
                let u = if t < 0.55 { t / 0.55 } else { 1. };
                let dip = (ease_io(u) * std::f32::consts::PI).sin();
                el.opacity(1. - 0.42 * dip)
            },
        )
        .into_any_element()
}

pub(super) fn breathe(mark: Div, id: String, cycle: u64) -> AnyElement {
    mark.with_animation(
        id,
        Animation::new(Duration::from_millis(cycle)).repeat(),
        |el, t| {
            let u = if t < 0.5 { t * 2. } else { (1. - t) * 2. };
            el.opacity(0.4 + 0.6 * ease_io(u))
        },
    )
    .into_any_element()
}

fn dot(color: u32, live: bool, epoch: u32) -> AnyElement {
    let mark = div()
        .size(px(6.))
        .rounded_full()
        .bg(hue(color))
        .flex_shrink_0();
    if live {
        breathe(mark, format!("fbk-dot-{epoch}"), 2400)
    } else {
        mark.into_any_element()
    }
}

pub(super) fn fallback_chain_view(
    state: &FallbackChainState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = look == Look::Clean;
    let skin = skin(clean);
    let now = scene(state.clock);
    let open = state.hover.or(state.pin);
    let mut root = div()
        .font_family("Inter")
        .text_size(px(if clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(hue(skin.text))
        .w(px(if clean { FLOW_W } else { 748. }));
    if !clean {
        root = root.p(px(4.)).rounded(px(20.)).bg(hue(skin.tray));
    }
    root.child(bar(&now, &skin, state.epoch))
        .child(board(&now, &skin, state.epoch, open, cx))
        .into_any_element()
}

fn bar(now: &Frame, skin: &Skin, epoch: u32) -> AnyElement {
    let clean = skin.clean;
    let sum = if clean { 12. } else { 13. };
    let sum_lh = if clean { 16. } else { 18. };
    let trying = now.phase == Phase::Trying;
    let (state_ink, dot_ink, live) = match now.phase {
        Phase::Answered => (skin.ok, skin.ok, false),
        Phase::Failed => (skin.fail, skin.fail, false),
        Phase::Trying => (skin.muted, skin.accent, true),
        Phase::Waiting => (skin.muted, skin.faint, false),
    };
    let mut line = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .flex_shrink_0()
        .text_size(px(sum))
        .line_height(px(sum_lh))
        .text_color(hue(state_ink))
        .whitespace_nowrap();
    line = line.child(dot(dot_ink, live, epoch));
    line = if let Some(index) = now.trying {
        line.child("Attempt ")
            .child(
                div()
                    .font_weight(weight(clean))
                    .text_color(hue(skin.ink))
                    .child(format!("{}", index + 1)),
            )
            .child(" of 4")
    } else if now.phase == Phase::Answered {
        line.child("Answered")
    } else if now.phase == Phase::Failed {
        line.child("No model answered")
    } else {
        line.child("Waiting")
    };
    let time = shine(
        format!("fbk-sum-t-{epoch}"),
        trying,
        fmt_time(now.time),
        sum,
        sum_lh,
        FontWeight::NORMAL,
        skin.ink,
    );
    let cost = shine(
        format!("fbk-sum-c-{epoch}"),
        trying,
        fmt_cost(now.cost),
        sum,
        sum_lh,
        FontWeight::NORMAL,
        skin.ink,
    );
    let mut head = div().flex().items_center().gap(px(12.)).min_w_0();
    if clean {
        head = head.min_h(px(28.)).mb(px(10.)).px(px(2.));
    } else {
        head = head
            .min_h(px(44.))
            .pt(px(0.))
            .pb(px(4.))
            .pl(px(14.))
            .pr(px(12.));
    }
    head.child(
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .font_weight(weight(clean))
            .text_color(hue(skin.strong))
            .child("Summarize support ticket"),
    )
    .child(
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .flex_shrink_0()
            .child(swap(
                format!("fbk-state-{epoch}-{}", phase_key(now.phase)),
                line,
            ))
            .child(meter(true, time, skin))
            .child(meter(false, cost, skin)),
    )
    .into_any_element()
}

fn meter(clock: bool, text: AnyElement, skin: &Skin) -> AnyElement {
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .pl(px(12.))
        .flex_shrink_0()
        .shadow(vec![BoxShadow::new(px(0.5), px(0.), hue(skin.link)).inset()]);
    if clock {
        row = row.child(glyph(Glyph::Clock, 12., skin.faint, skin.faint));
    }
    row.child(text).into_any_element()
}

fn board(
    now: &Frame,
    skin: &Skin,
    epoch: u32,
    open: Option<Tip>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let radius = if clean { 12. } else { 16. };
    let mut card = div()
        .relative()
        .w(px(FLOW_W))
        .h(px(FLOW_H))
        .rounded(px(radius))
        .bg(hue(skin.area))
        .shadow(card_shadow(clean))
        .child(dot_field(
            FLOW_W,
            FLOW_H,
            skin.grid,
            if clean { 0.45 } else { 0.5 },
        ))
        .child(
            div()
                .absolute()
                .left(px(ROW_X))
                .top(px(ROW_Y))
                .w(px(FLOW_W - 32.))
                .h(px(COL_H))
                .flex()
                .items_center()
                .child(request_node(skin, epoch, cx))
                .child(links(epoch, &now.rows, false, now.answered, skin))
                .child(models(now, skin, epoch, cx))
                .child(links(epoch, &now.rows, true, now.answered, skin))
                .child(response_node(now, skin, epoch, cx)),
        );
    if let Some(tip) = open {
        card = card.child(popover(tip, now, skin, epoch, cx));
    }
    card.into_any_element()
}

fn request_node(skin: &Skin, epoch: u32, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = skin.clean;
    let title = if clean { 12.5 } else { 13. };
    let title_lh = if clean { 17. } else { 18. };
    let sub_lh = if clean { 15. } else { 16. };
    hit(
        node_shell(skin),
        format!("fbk-from-{epoch}"),
        Tip::Request,
        cx,
    )
    .bg(hue(skin.card))
    .shadow(card_shadow(clean))
    .child(icon_tile(
        skin.accent_bg,
        None,
        glyph(Glyph::Route, 16., skin.accent, skin.card),
    ))
    .child(
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(clip("Request", title, title_lh, weight(clean), skin.ink))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .font_family("Menlo")
                    .text_size(px(10.))
                    .line_height(px(sub_lh))
                    .text_color(hue(skin.muted))
                    .child("openrouter/auto"),
            ),
    )
    .into_any_element()
}

fn response_node(now: &Frame, skin: &Skin, epoch: u32, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = skin.clean;
    let title = if clean { 12.5 } else { 13. };
    let title_lh = if clean { 17. } else { 18. };
    let sub = if clean { 11. } else { 12. };
    let sub_lh = if clean { 15. } else { 16. };
    let quiet = matches!(now.phase, Phase::Waiting | Phase::Trying);
    let title_text = if now.phase == Phase::Failed {
        "No answer"
    } else {
        "Response"
    };
    let title_ink = if quiet { skin.muted } else { skin.ink };
    let (sub_text, sub_ink) = match now.phase {
        Phase::Answered => {
            let index = now.answered.unwrap_or(0);
            let note = SPECS[index].note;
            (
                if note.is_empty() {
                    SPECS[index].model.to_string()
                } else {
                    note.to_string()
                },
                skin.ok,
            )
        }
        Phase::Failed => (format!("{} failed", now.failed), skin.fail),
        _ => ("Waiting…".into(), skin.muted),
    };
    let copy = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(clip(title_text, title, title_lh, weight(clean), title_ink))
        .child(swap(
            format!("fbk-res-sub-{epoch}-{}", phase_key(now.phase)),
            clip(sub_text, sub, sub_lh, FontWeight::NORMAL, sub_ink),
        ));
    let node = hit(
        node_shell(skin),
        format!("fbk-to-{epoch}"),
        Tip::Response,
        cx,
    )
    .child(response_icon(now.phase, skin, epoch))
    .child(copy);
    if now.phase == Phase::Answered {
        let wait = skin.wait;
        let card = skin.card;
        let soft = skin.ok_soft;
        let glow = skin.ok_bg;
        node.bg(hue(wait))
            .shadow(card_shadow(clean))
            .with_animations(
                format!("fbk-res-ring-{epoch}"),
                vec![
                    Animation::new(Duration::from_millis(500)),
                    Animation::new(Duration::from_millis(400)),
                ],
                move |el, ix, _| {
                    if ix == 0 {
                        el.bg(hue(wait)).shadow(card_shadow(clean))
                    } else {
                        el.bg(hue(card)).shadow(halo(clean, soft, glow, clean))
                    }
                },
            )
            .into_any_element()
    } else if now.phase == Phase::Failed {
        node.bg(hue(skin.card))
            .shadow(fail_ring(clean, skin.fail_soft))
            .into_any_element()
    } else {
        node.bg(hue(skin.wait))
            .shadow(card_shadow(clean))
            .into_any_element()
    }
}

fn response_icon(phase: Phase, skin: &Skin, epoch: u32) -> AnyElement {
    let quiet = icon_tile(
        skin.card,
        Some(card_shadow(skin.clean)),
        glyph(Glyph::Bubble, 16., skin.faint, skin.card),
    );
    if phase != Phase::Answered {
        let (bg, ink) = if phase == Phase::Failed {
            (skin.fail_bg, skin.fail)
        } else {
            (skin.card, skin.faint)
        };
        let shadow = if phase == Phase::Failed {
            None
        } else {
            Some(card_shadow(skin.clean))
        };
        return icon_tile(bg, shadow, glyph(Glyph::Bubble, 16., ink, skin.card));
    }
    let live = icon_tile(
        skin.ok_bg,
        None,
        glyph(Glyph::BubbleOn, 16., skin.ok, skin.card),
    );
    div()
        .relative()
        .size(px(24.))
        .flex_shrink_0()
        .child(tile_fade(format!("fbk-ico-a-{epoch}"), quiet, false))
        .child(tile_fade(format!("fbk-ico-b-{epoch}"), live, true))
        .into_any_element()
}

fn tile_fade(id: String, tile: AnyElement, appear: bool) -> AnyElement {
    div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .child(tile)
        .with_animations(
            id,
            vec![
                Animation::new(Duration::from_millis(500)),
                Animation::new(Duration::from_millis(400)).with_easing(ease_css),
            ],
            move |el, ix, t| {
                let o = if ix == 0 {
                    if appear {
                        0.001
                    } else {
                        1.
                    }
                } else if appear {
                    t.max(0.001)
                } else {
                    (1. - t).max(0.001)
                };
                el.opacity(o)
            },
        )
        .into_any_element()
}

fn node_shell(skin: &Skin) -> Div {
    div()
        .relative()
        .flex_shrink_0()
        .w(px(NODE_W))
        .h(px(NODE_H))
        .px(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(if skin.clean { 10. } else { 12. }))
}

fn icon_tile(bg: u32, shadow: Option<Vec<BoxShadow>>, mark: AnyElement) -> AnyElement {
    let mut tile = div()
        .size(px(24.))
        .flex_shrink_0()
        .rounded(px(7.))
        .bg(hue(bg))
        .flex()
        .items_center()
        .justify_center();
    if let Some(shadow) = shadow {
        tile = tile.shadow(shadow);
    }
    tile.child(mark).into_any_element()
}

fn links(
    epoch: u32,
    rows: &[Live; 4],
    out: bool,
    answered: Option<usize>,
    skin: &Skin,
) -> AnyElement {
    let mut dashes = Vec::new();
    let mut layers = Vec::new();
    let tag = if out { "o" } else { "i" };
    for i in 0..4 {
        let model_y = i as f32 * 70. + 30.;
        let (y0, y1) = if out {
            (model_y, MID_Y)
        } else {
            (MID_Y, model_y)
        };
        let kind = if out {
            if answered == Some(i) {
                Status::Answered
            } else {
                Status::Waiting
            }
        } else {
            rows[i].status
        };
        match kind {
            Status::Waiting => dashes.push(Dash {
                y0,
                y1,
                color: skin.link,
                width: 1.25,
                on: 0.012,
                off: 0.03,
            }),
            Status::Skipped => dashes.push(Dash {
                y0,
                y1,
                color: mul_a(skin.link, 0.5),
                width: 1.25,
                on: 0.012,
                off: 0.03,
            }),
            Status::Trying => {
                let id = format!("fbk-{tag}-{epoch}-{i}-try");
                layers.push(draw_link(id, y0, y1, skin.accent_soft, 1.25, 0, 600));
                if !out {
                    layers.push(light_link(
                        &format!("fbk-light-{epoch}-{i}"),
                        y0,
                        y1,
                        skin.accent,
                    ));
                }
            }
            Status::Failed => layers.push(fade_link(
                format!("fbk-{tag}-{epoch}-{i}-fail"),
                y0,
                y1,
                skin.fail_soft,
                1.25,
                0.035,
                0.035,
            )),
            Status::Answered => {
                let delay = if out { 300 } else { 0 };
                layers.push(draw_link(
                    format!("fbk-{tag}-{epoch}-{i}-ok"),
                    y0,
                    y1,
                    skin.ok,
                    1.5,
                    delay,
                    500,
                ));
            }
        }
    }
    let mut col = div()
        .relative()
        .flex_shrink_0()
        .w(px(LINK_W))
        .h(px(COL_H))
        .child(dash_layer(dashes));
    for layer in layers {
        col = col.child(layer);
    }
    col.into_any_element()
}
