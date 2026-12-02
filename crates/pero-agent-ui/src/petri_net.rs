//! Petri Net preview for Ship v2.4.
//!
//! The gallery calls `tick` every 50ms. A step shows Starting, Working at
//! 650ms, Starting again at 1950ms, and deposits its tokens at 2600ms. The
//! script waits 585ms before each group; the 50ms clock lands that wait on
//! 600ms. A click pauses the script. A step already in flight keeps moving.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::petri_net_draw::{self as draw, Wire, PLACE, STAGE_H, STAGE_W, STEP_H, STEP_W};

const DT: f32 = 50.;
const DELAY: f32 = 585.;
const RESET_WAIT: f32 = 2600.;
const CARD_W: f32 = 960.;

pub(crate) const CARD: u32 = 0xffffffff;
const TRAY: u32 = 0xf0f0f2ff;
pub(crate) const STRONG: u32 = 0x000000ff;
pub(crate) const INK: u32 = 0x000000e0;
pub(crate) const TEXT: u32 = 0x0000009c;
pub(crate) const MUTED: u32 = 0x00000073;
pub(crate) const FAINT: u32 = 0x00000033;
pub(crate) const LINE: u32 = 0x00000012;
const ARC: u32 = 0x00000024;
pub(crate) const FILL: u32 = 0x00000008;
const TAG: u32 = 0x0000000d;
const BLUE: u32 = 0x0060e2c7;
const BLUE_FG: u32 = 0x0060e2ff;
const BLUE_BG: u32 = 0x0060e20f;
const TOKEN: u32 = 0x000000b8;
pub(crate) const OK: u32 = 0x377450ff;
const OK_BG: u32 = 0x5fc88a29;
const MARK: u32 = 0x0060e2c7;

const START: [u8; 9] = [1, 1, 1, 0, 0, 0, 0, 0, 0];
const RUN: [&[usize]; 5] = [&[1, 2], &[0], &[3], &[4], &[5]];

struct Place {
    label: &'static str,
    col: f32,
    row: f32,
    end: bool,
}

struct Step {
    label: &'static str,
    who: &'static str,
    mark: &'static str,
    color: u32,
    col: f32,
    row: f32,
    inputs: &'static [usize],
    outputs: &'static [usize],
}

const PLACES: [Place; 9] = [
    Place { label: "API to build", col: 0., row: 0., end: false },
    Place { label: "UI to build", col: 0., row: 1., end: false },
    Place { label: "Docs to write", col: 0., row: 2., end: false },
    Place { label: "API ready", col: 2., row: 0., end: false },
    Place { label: "UI ready", col: 2., row: 1., end: false },
    Place { label: "Docs drafted", col: 2., row: 2., end: false },
    Place { label: "Tests pass", col: 4., row: 0.5, end: false },
    Place { label: "Docs approved", col: 4., row: 2., end: false },
    Place { label: "Shipped", col: 6., row: 1.25, end: true },
];

const STEPS: [Step; 6] = [
    Step {
        label: "Build API",
        who: "Backend agent",
        mark: "backend-agent",
        color: 0x13b3a0ff,
        col: 1.,
        row: 0.,
        inputs: &[0],
        outputs: &[3],
    },
    Step {
        label: "Build UI",
        who: "Frontend agent",
        mark: "frontend-agent",
        color: 0xee3e9eff,
        col: 1.,
        row: 1.,
        inputs: &[1],
        outputs: &[4],
    },
    Step {
        label: "Write docs",
        who: "Docs agent",
        mark: "docs-agent",
        color: 0xa651f0ff,
        col: 1.,
        row: 2.,
        inputs: &[2],
        outputs: &[5],
    },
    Step {
        label: "Integrate",
        who: "QA agent",
        mark: "qa-agent",
        color: 0,
        col: 3.,
        row: 0.5,
        inputs: &[3, 4],
        outputs: &[6],
    },
    Step {
        label: "Review docs",
        who: "Review agent",
        mark: "reviewer",
        color: 0xe8b000ff,
        col: 3.,
        row: 2.,
        inputs: &[5],
        outputs: &[7],
    },
    Step {
        label: "Release",
        who: "Release agent",
        mark: "release",
        color: 0x5fc88aff,
        col: 5.,
        row: 1.25,
        inputs: &[6, 7],
        outputs: &[8],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Moving,
    Work,
    Done,
    Idle,
}

pub(super) struct PetriNetState {
    pub(super) auto: bool,
    tokens: [u8; 9],
    firing: [bool; 6],
    elapsed: [f32; 6],
    fired: [bool; 6],
    born: [u32; 9],
    cursor: usize,
    arm: f32,
    open: Option<usize>,
    pop: u32,
    epoch: u32,
}

impl PetriNetState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            tokens: START,
            firing: [false; 6],
            elapsed: [0.; 6],
            fired: [false; 6],
            born: [0; 9],
            cursor: 0,
            arm: 0.,
            open: None,
            pop: 0,
            epoch: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        let changed = self.advance();
        if !self.auto {
            self.arm = -1.;
            return;
        }
        self.pump(changed);
    }

    fn advance(&mut self) -> bool {
        let mut changed = false;
        let mut finish = [false; 6];
        for i in 0..6 {
            if !self.firing[i] {
                continue;
            }
            let prev = self.elapsed[i];
            let now = prev + DT;
            self.elapsed[i] = now;
            if (prev < 650. && now >= 650.) || (prev < 1950. && now >= 1950.) {
                changed = true;
            }
            if now >= 2600. {
                finish[i] = true;
                changed = true;
            }
        }
        for i in 0..6 {
            if !finish[i] {
                continue;
            }
            self.firing[i] = false;
            self.elapsed[i] = 0.;
            self.fired[i] = true;
            for &place in STEPS[i].outputs {
                self.tokens[place] = self.tokens[place].saturating_add(1);
                self.born[place] = self.born[place].wrapping_add(1);
            }
        }
        changed
    }

    fn pump(&mut self, mut changed: bool) {
        for _ in 0..3 {
            if self.cursor >= RUN.len() {
                if self.firing.iter().any(|on| *on) {
                    self.arm = -1.;
                    return;
                }
                let arm = if changed || self.arm < 0. { 0. } else { self.arm + DT };
                if arm >= RESET_WAIT {
                    self.rewind();
                    changed = true;
                    self.arm = 0.;
                    continue;
                }
                self.arm = arm;
                return;
            }
            let group = RUN[self.cursor];
            if !group.iter().all(|&step| self.ready(step)) {
                self.arm = -1.;
                return;
            }
            let arm = if changed || self.arm < 0. { 0. } else { self.arm + DT };
            if arm >= DELAY {
                for &step in group {
                    self.begin(step);
                }
                self.cursor += 1;
                changed = true;
                self.arm = -1.;
                continue;
            }
            self.arm = arm;
            return;
        }
    }

    fn ready(&self, step: usize) -> bool {
        !self.firing[step]
            && !STEPS[step].inputs.is_empty()
            && STEPS[step].inputs.iter().all(|&place| self.tokens[place] > 0)
    }

    fn begin(&mut self, step: usize) {
        for &place in STEPS[step].inputs {
            self.tokens[place] = self.tokens[place].saturating_sub(1);
        }
        self.firing[step] = true;
        self.elapsed[step] = 0.;
    }

    fn disarm(&mut self) {
        self.arm = -1.;
    }

    fn rewind(&mut self) {
        self.tokens = START;
        self.firing = [false; 6];
        self.elapsed = [0.; 6];
        self.fired = [false; 6];
        self.born = [0; 9];
        self.cursor = 0;
        self.epoch = self.epoch.wrapping_add(1);
    }

    fn reset(&mut self) {
        let auto = self.auto;
        self.rewind();
        self.arm = if auto { 0. } else { -1. };
    }

    fn toggle(&mut self, step: usize) {
        if self.open == Some(step) {
            self.open = None;
        } else {
            self.open = Some(step);
            self.pop = self.pop.wrapping_add(1);
        }
    }

    fn manual_fire(&mut self, step: usize) {
        if !self.ready(step) {
            return;
        }
        self.begin(step);
        if self.cursor < RUN.len() && RUN[self.cursor].contains(&step) {
            self.cursor += 1;
        }
        self.arm = -1.;
    }

    fn phase(&self, step: usize) -> Phase {
        if self.firing[step] {
            if (650. ..1950.).contains(&self.elapsed[step]) {
                Phase::Work
            } else {
                Phase::Moving
            }
        } else if self.ready(step) {
            Phase::Ready
        } else if self.fired[step] {
            Phase::Done
        } else {
            Phase::Idle
        }
    }

    fn held(&self, step: usize) -> usize {
        if self.firing[step] {
            STEPS[step].inputs.len()
        } else {
            STEPS[step].inputs.iter().filter(|place| self.tokens[**place] > 0).count()
        }
    }

    fn in_play(&self) -> usize {
        self.tokens.iter().map(|token| *token as usize).sum::<usize>()
            + self.firing.iter().filter(|on| **on).count()
    }

    fn fired_count(&self) -> usize {
        self.fired.iter().filter(|on| **on).count()
    }
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn petri_net_view(state: &PetriNetState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = look == Look::Clean;
    let mut shell = div()
        .id("petri-net")
        .relative()
        .w(px(CARD_W))
        .font_family("Inter")
        .text_size(px(if clean { 13. } else { 13.5 }))
        .line_height(px(20.))
        .text_color(hue(TEXT))
        .font_features(nums())
        .rounded(px(if clean { 16. } else { 20. }))
        .bg(hue(if clean { CARD } else { TRAY }));
    shell = if clean {
        shell.shadow(rest_shadow())
    } else {
        shell.p(px(4.))
    };
    shell
        .on_click(cx.listener(|g, _, _, cx| {
            g.petri_net.auto = false;
            g.petri_net.disarm();
            g.petri_net.open = None;
            cx.notify();
        }))
        .child(board(state, clean, cx))
        .into_any_element()
}

fn board(state: &PetriNetState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut column = div().relative().w_full().child(header(state, clean, cx)).child(frame(state, clean, cx));
    if let Some(step) = state.open {
        column = column.child(popover(state, step, clean, cx));
    }
    column.into_any_element()
}

fn header(state: &PetriNetState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let weight = emphasis(clean);
    let tokens = state.in_play();
    let fired = state.fired_count();
    let busy = state.firing.iter().any(|on| *on);
    div()
        .w_full()
        .pt(px(if clean { 14. } else { 10. }))
        .pr(px(if clean { 14. } else { 8. }))
        .pl(px(if clean { 18. } else { 14. }))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(draw::pixels("Ship v2.4", "pn-head", hue(MARK), busy))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h(px(20.))
                .flex()
                .items_center()
                .overflow_hidden()
                .font_weight(weight)
                .text_size(px(if clean { 13. } else { 13.5 }))
                .line_height(px(20.))
                .text_color(hue(STRONG))
                .whitespace_nowrap()
                .text_ellipsis()
                .child("Ship v2.4"),
        )
        .child(stat(draw::token_icon(hue(MUTED)), tokens.to_string(), if tokens == 1 { "token" } else { "tokens" }, weight, 0.))
        .child(stat(draw::fired_icon(hue(MUTED)), format!("{fired}/{}", STEPS.len()), "fired", weight, 6.))
        .child(controls(state.auto, clean, cx))
        .into_any_element()
}

fn stat(icon: AnyElement, value: String, word: &'static str, weight: FontWeight, before: f32) -> AnyElement {
    div()
        .ml(px(before))
        .flex_shrink_0()
        .h(px(16.))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(MUTED))
        .whitespace_nowrap()
        .child(icon)
        .child(
            div()
                .h(px(16.))
                .flex()
                .items_center()
                .font_weight(weight)
                .text_color(hue(STRONG))
                .child(value),
        )
        .child(word)
        .into_any_element()
}

fn controls(playing: bool, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let icon_color = hue(TEXT);
    div()
        .ml(px(2.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(2.))
        .child(icon_button("pn-play", clean, if playing { pause_icon(icon_color) } else { draw::play_icon(icon_color) }, cx, |net| {
            net.auto = !net.auto;
            if !net.auto {
                net.disarm();
            }
        }))
        .child(icon_button("pn-reset", clean, draw::reset_icon(icon_color), cx, |net| net.reset()))
        .into_any_element()
}

fn icon_button(
    id: &'static str,
    clean: bool,
    icon: AnyElement,
    cx: &mut Context<Gallery>,
    act: impl Fn(&mut PetriNetState) + 'static,
) -> AnyElement {
    let mut button = div()
        .id(id)
        .size(px(28.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(if clean { 7. } else { 999. }))
        .cursor_pointer()
        .text_color(hue(TEXT));
    if !clean {
        button = button.bg(hue(CARD)).shadow(rest_shadow());
    }
    button
        .hover(|el| el.bg(hue(FILL)).text_color(hue(INK)))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            act(&mut g.petri_net);
            cx.notify();
        }))
        .child(icon)
        .into_any_element()
}

fn frame(state: &PetriNetState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut frame = div()
        .id("pn-frame")
        .mt(px(if clean { 8. } else { 10. }))
        .w_full()
        .overflow_x_scroll();
    if clean {
        frame = frame.mb(px(4.));
    } else {
        frame = frame.px(px(4.)).rounded(px(16.)).bg(hue(CARD)).shadow(rest_shadow());
    }
    frame.child(stage(state, clean, cx)).into_any_element()
}

fn stage(state: &PetriNetState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut nodes = draw::wire_board(&wires(state), !clean, hue(ARC), hue(BLUE));
    for (index, place) in PLACES.iter().enumerate() {
        nodes.push(place_node(state, index, place));
    }
    for (index, step) in STEPS.iter().enumerate() {
        nodes.push(step_node(state, index, step, clean, cx));
    }
    div()
        .id("pn-stage")
        .relative()
        .mx_auto()
        .w(px(STAGE_W))
        .h(px(STAGE_H))
        .children(nodes)
        .into_any_element()
}

fn wires(state: &PetriNetState) -> Vec<Wire> {
    let mut wires = Vec::new();
    for (index, step) in STEPS.iter().enumerate() {
        let (sx, sy) = draw::center(step.col, step.row);
        for (slot, &place) in step.inputs.iter().enumerate() {
            let (px, py) = draw::center(PLACES[place].col, PLACES[place].row);
            wires.push(Wire {
                x0: px + PLACE / 2. + 5.,
                y0: py,
                x1: sx - STEP_W / 2. - 11.,
                y1: sy,
                live: state.firing[index],
                id: (index * 8 + slot) as u16,
            });
        }
        for (slot, &place) in step.outputs.iter().enumerate() {
            let (px, py) = draw::center(PLACES[place].col, PLACES[place].row);
            wires.push(Wire {
                x0: sx + STEP_W / 2. + 5.,
                y0: sy,
                x1: px - PLACE / 2. - 11.,
                y1: py,
                live: state.firing[index] && state.elapsed[index] >= 1950.,
                id: (index * 8 + 4 + slot) as u16,
            });
        }
    }
    wires
}

fn place_node(state: &PetriNetState, index: usize, place: &Place) -> AnyElement {
    let (cx, cy) = draw::center(place.col, place.row);
    let count = state.tokens[index];
    let full = place.end && count > 0;
    let mut shape = div()
        .size_full()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(if full { OK_BG } else { CARD }))
        .shadow(if full { end_shadow() } else { rest_shadow() });
    if place.end && count == 0 {
        shape = shape.child(
            div()
                .absolute()
                .left(px(4.))
                .top(px(4.))
                .size(px(20.))
                .rounded_full()
                .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(FAINT)).spread_radius(px(0.5)).inset()]),
        );
    }
    shape = shape.child(place_mark(state, index, place.end, count));
    div()
        .absolute()
        .left(px(cx - PLACE / 2.))
        .top(px(cy - PLACE / 2.))
        .size(px(PLACE))
        .child(shape)
        .child(
            div()
                .absolute()
                .left(px(-32.))
                .top(px(35.))
                .w(px(92.))
                .h(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(hue(TEXT))
                .text_align(TextAlign::Center)
                .whitespace_nowrap()
                .text_ellipsis()
                .child(place.label),
        )
        .into_any_element()
}

fn place_mark(state: &PetriNetState, index: usize, end: bool, count: u8) -> AnyElement {
    if end && count > 0 {
        let epoch = state.epoch;
        let born = state.born[index];
        return div()
            .flex()
            .items_center()
            .justify_center()
            .with_animation(
                format!("pn-check-{index}-{epoch}-{born}"),
                Animation::new(Duration::from_millis(360)).with_easing(pop_ease),
                move |el, t| {
                    let size = 4.8 + 7.2 * t;
                    el.size(px(size)).opacity(t.max(0.001)).child(draw::check_icon(size, hue(OK)))
                },
            )
            .into_any_element();
    }
    if (1..=3).contains(&count) {
        let mut dots = div().w(px(16.)).flex().flex_wrap().justify_center().gap(px(2.5));
        for dot in 0..count {
            dots = dots.child(token_dot(index, dot, state.epoch, state.born[index]));
        }
        return dots.into_any_element();
    }
    if count > 3 {
        let label = if count > 99 { "99+".to_string() } else { count.to_string() };
        return div()
            .h(px(20.))
            .flex()
            .items_center()
            .text_size(px(11.5))
            .line_height(px(20.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(hue(TOKEN))
            .child(label)
            .into_any_element();
    }
    div().into_any_element()
}

fn token_dot(place: usize, index: u8, epoch: u32, born: u32) -> AnyElement {
    div()
        .with_animation(
            format!("pn-dot-{place}-{index}-{epoch}-{born}"),
            Animation::new(Duration::from_millis(320)).with_easing(pop_ease),
            |el, t| el.size(px(2. + 3. * t)).rounded(px(1.25)).bg(hue(TOKEN)).opacity(t.max(0.001)),
        )
        .into_any_element()
}

fn step_node(state: &PetriNetState, index: usize, step: &Step, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let (x, y) = draw::center(step.col, step.row);
    let phase = state.phase(index);
    let open = state.open == Some(index);
    let color = mark_color(step.color);
    let held = state.held(index);
    let total = step.inputs.len();
    let value = if total == 0 { 0. } else { held as f32 / total as f32 };
    let mut card = div()
        .id(format!("pn-step-{index}"))
        .absolute()
        .left(px(x - STEP_W / 2.))
        .top(px(y - STEP_H / 2.))
        .w(px(STEP_W))
        .h(px(STEP_H))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(6.))
        .pt(px(11.))
        .px(px(13.))
        .pb(px(12.))
        .overflow_hidden()
        .rounded(px(if clean { 14. } else { 12. }))
        .bg(hue(if clean { CARD } else { FILL }))
        .shadow(face_shadow(clean, open))
        .cursor_pointer()
        .hover(|el| el.shadow(hover_shadow()));
    let step_id = index;
    card = card
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.petri_net.auto = false;
            g.petri_net.disarm();
            g.petri_net.toggle(step_id);
            cx.notify();
        }))
        .child(step_head(step, color, phase == Phase::Work))
        .child(
            div()
                .h(px(20.))
                .flex()
                .items_center()
                .overflow_hidden()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(emphasis(clean))
                .text_color(hue(STRONG))
                .whitespace_nowrap()
                .text_ellipsis()
                .child(step.label),
        )
        .child(step_foot(phase, held, total, value, clean));
    card.into_any_element()
}

fn step_head(step: &Step, color: u32, busy: bool) -> AnyElement {
    div()
        .h(px(22.))
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w(px(0.))
        .child(
            div()
                .size(px(22.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(7.))
                .overflow_hidden()
                .bg(hue(tile_color(color)))
                .child(draw::pixels(step.mark, &format!("pn-mark-{}", step.mark), hue(color), busy)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h(px(16.))
                .flex()
                .items_center()
                .overflow_hidden()
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(MUTED))
                .whitespace_nowrap()
                .text_ellipsis()
                .child(step.who),
        )
        .into_any_element()
}

fn step_foot(phase: Phase, held: usize, total: usize, value: f32, clean: bool) -> AnyElement {
    let word = if total == 1 { "input" } else { "inputs" };
    let mut row = div()
        .h(px(16.))
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w(px(0.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(MUTED))
        .child(
            div()
                .flex_shrink_0()
                .h(px(16.))
                .flex()
                .items_center()
                .gap(px(6.))
                .whitespace_nowrap()
                .child(draw::progress(value, hue(FAINT), hue(TEXT)))
                .child(format!("{held}/{total} {word}")),
        );
    if let Some(label) = foot_label(phase) {
        row = row.child(phase_chip(phase, label, clean));
    }
    row.into_any_element()
}

fn phase_chip(phase: Phase, label: &'static str, clean: bool) -> AnyElement {
    let color = phase_color(phase);
    let mut chip = div()
        .ml_auto()
        .flex_shrink_0()
        .h(px(if clean { 16. } else { 18. }))
        .flex()
        .items_center()
        .gap(px(4.))
        .text_size(px(12.))
        .line_height(px(if clean { 16. } else { 18. }))
        .text_color(hue(color))
        .whitespace_nowrap();
    if !clean {
        chip = chip.px(px(7.)).rounded(px(999.)).bg(hue(phase_bg(phase))).font_weight(FontWeight::SEMIBOLD);
    }
    if phase == Phase::Done {
        chip = chip.child(draw::check_icon(9., hue(OK)));
    }
    chip.child(label).into_any_element()
}

fn popover(state: &PetriNetState, index: usize, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let step = &STEPS[index];
    let phase = state.phase(index);
    let ready = state.ready(index);
    let (left, top) = pop_at(step.col, step.row, clean, ready);
    let step_id = index;
    draw::popover(
        draw::CardPop {
            index,
            label: step.label,
            who: step.who,
            mark: step.mark,
            color: mark_color(step.color),
            tag: tag_label(phase),
            tag_fg: if phase == Phase::Idle { TEXT } else { phase_color(phase) },
            tag_bg: phase_bg(phase),
            work: phase == Phase::Work,
            ready,
            clean,
            left,
            top,
            key: state.pop,
            needs: step.inputs.iter().map(|&place| (PLACES[place].label, state.tokens[place] > 0)).collect(),
            gives: step.outputs.iter().map(|&place| PLACES[place].label).collect(),
        },
        cx,
        |net| {
            net.auto = false;
            net.disarm();
        },
        move |net| {
            net.auto = false;
            net.disarm();
            net.manual_fire(step_id);
            net.open = None;
        },
    )
}

fn pop_at(col: f32, row: f32, clean: bool, ready: bool) -> (f32, f32) {
    let (cx, cy) = draw::center(col, row);
    let height = if ready { 166. } else { 128. };
    let stage_top = if clean { 50. } else { 48. };
    let stage_x = if clean { 36. } else { 32. };
    let board = stage_top + STAGE_H + if clean { 4. } else { 0. };
    let below = stage_top + cy + STEP_H / 2. + 10.;
    let above = stage_top + cy - STEP_H / 2. - 10. - height;
    let top = if below + height > board - 6. && above >= 6. { above } else { below };
    let limit = if clean { CARD_W } else { CARD_W - 8. };
    let left = (stage_x + cx - 140.).clamp(8., limit - 288.);
    (left, top)
}

fn pause_icon(color: Hsla) -> AnyElement {
    let scale = 13. / 24.;
    let bar = |x: f32| {
        div()
            .absolute()
            .left(px(x * scale))
            .top(px(4. * scale))
            .w(px(5. * scale))
            .h(px(16. * scale))
            .rounded(px(1.8 * scale))
            .bg(color)
            .into_any_element()
    };
    div()
        .relative()
        .size(px(13.))
        .flex_shrink_0()
        .child(bar(5.))
        .child(bar(14.))
        .into_any_element()
}

fn foot_label(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Ready => Some("Ready"),
        Phase::Moving => Some("Starting"),
        Phase::Work => Some("Working"),
        Phase::Done => Some("Done"),
        Phase::Idle => None,
    }
}

fn tag_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Ready => "Can fire",
        Phase::Moving => "Firing",
        Phase::Work => "Working",
        Phase::Done => "Fired",
        Phase::Idle => "Needs inputs",
    }
}

fn phase_color(phase: Phase) -> u32 {
    match phase {
        Phase::Ready | Phase::Moving | Phase::Work => BLUE_FG,
        Phase::Done => OK,
        Phase::Idle => TEXT,
    }
}

fn phase_bg(phase: Phase) -> u32 {
    match phase {
        Phase::Ready | Phase::Moving | Phase::Work => BLUE_BG,
        Phase::Done => OK_BG,
        Phase::Idle => TAG,
    }
}

fn mark_color(color: u32) -> u32 {
    if color == 0 { MARK } else { color }
}

fn tile_color(color: u32) -> u32 {
    let color = mark_color(color);
    let alpha = ((color & 0xff) as f32 * 0.12).round() as u32;
    (color & 0xffff_ff00) | alpha.min(255)
}

fn emphasis(clean: bool) -> FontWeight {
    if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }
}

fn pop_ease(t: f32) -> f32 {
    draw::bez(t, 0.32, 0.72, 0.24, 1.)
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn rest_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
}

fn hover_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, 0x0000001a), shade(0., 1., 2., 0., 0x00000014), shade(0., 2., 6., -2., 0x00000014)]
}

fn end_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, 0x37745080)]
}

fn face_shadow(clean: bool, raised: bool) -> Vec<BoxShadow> {
    if raised {
        hover_shadow()
    } else if clean {
        rest_shadow()
    } else {
        vec![BoxShadow::new(px(0.), px(0.), hue(LINE)).spread_radius(px(1.)).inset()]
    }
}
