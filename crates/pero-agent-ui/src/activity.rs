//! Tool Activity. Gallery ticks are 50ms. Today gains 4 calls every 700ms
//! along search, search, code, search, db, code, search, browser, code,
//! search, db, search, code, browser, search — six times — then holds eight
//! steps. Email stays empty. A click sets `auto` false. Dots wait
//! `(day + tool) * 14`ms and move for 360ms; size stands in for scale.
//! Clean is the hairline tray. Default is the gray tray and pill corners.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;

const TICK_MS: u32 = 50;
const STEP_MS: u32 = 700;
const LOOPS: usize = 6;
const HOLD: usize = 8;
const ADD: u16 = 4;
const DAYS: usize = 14;
const TOOLS: usize = 5;
const CELLS: usize = DAYS * TOOLS;
const WIDTH: f32 = 500.;
const PANEL: f32 = 150.;
const GRID_H: f32 = 82.;
const DOT: f32 = 7.;
const HIT: f32 = 17.;
const POP_MS: u64 = 360;
const TIP_MS: u64 = 160;
const TIP_W: f32 = 128.;
const TIP_H: f32 = 50.;
const FADE_W: f32 = 22.;
const OFF: u32 = 0x0000_0014;

const NAMES: [&str; TOOLS] = ["Web search", "Code runner", "Browser", "Email", "Database"];
const COLORS: [u32; TOOLS] = [
    0x0190_feff,
    0xee3e_9eff,
    0xa651_f0ff,
    0x14b3_f0ff,
    0xf28a_2eff,
];
/// search, code, browser, email, db. Email (3) is absent on purpose.
const TURN: [u8; 15] = [0, 0, 1, 0, 4, 1, 0, 2, 1, 0, 4, 0, 1, 2, 0];
/// Days 13..=25 from the demo hash. Today (26) starts empty.
const HISTORY: [[u16; 13]; TOOLS] = [
    [32, 86, 48, 49, 68, 61, 46, 70, 29, 79, 54, 97, 66],
    [71, 59, 69, 60, 0, 67, 62, 30, 39, 37, 47, 23, 35],
    [16, 50, 0, 0, 0, 0, 0, 37, 41, 0, 34, 0, 0],
    [9, 0, 0, 0, 5, 6, 0, 0, 0, 13, 0, 0, 15],
    [0, 0, 31, 23, 12, 19, 31, 11, 0, 0, 0, 33, 0],
];

const BOLT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none"><path d="M9.2 1.6 3.4 9h4.1l-.9 5.4L12.6 7H8.4l.8-5.4Z" fill="currentColor"/></svg>"#;
const ARROW: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M20 12L4 12M20 12L15 17M20 12L15 7" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

pub(super) struct ActivityState {
    auto: bool,
    ms: u32,
    wall: u32,
    hover: Option<(usize, usize)>,
    pin: Option<(usize, usize)>,
    focus: Option<(usize, usize)>,
    open_hot: bool,
    hot_n: u32,
    hot_from: f32,
    hot_at: u32,
    epoch: [u8; TOOLS],
    sc_from: [f32; CELLS],
    op_from: [f32; CELLS],
    tw_at: u32,
    label_prev: Option<usize>,
    label_at: u32,
}

impl ActivityState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            ms: 0,
            wall: 0,
            hover: None,
            pin: None,
            focus: None,
            open_hot: false,
            hot_n: 0,
            hot_from: 0.,
            hot_at: 0,
            epoch: [0; TOOLS],
            sc_from: [1.; CELLS],
            op_from: [1.; CELLS],
            tw_at: 0,
            label_prev: None,
            label_at: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.wall = self.wall.saturating_add(TICK_MS);
        if !self.auto {
            return;
        }
        let before = today_counts(self.ms);
        self.ms = self.ms.saturating_add(TICK_MS);
        let after = today_counts(self.ms);
        for tool in 0..TOOLS {
            if (before[tool] > 0) != (after[tool] > 0) {
                self.epoch[tool] = self.epoch[tool].wrapping_add(1);
            }
        }
    }

    fn stop(&mut self) {
        self.auto = false;
    }

    fn set_open(&mut self, hot: bool) -> bool {
        if hot == self.open_hot {
            return false;
        }
        self.hot_from = self.hot_shown();
        self.hot_at = self.wall;
        self.open_hot = hot;
        self.hot_n = self.hot_n.wrapping_add(1);
        true
    }

    fn hot_shown(&self) -> f32 {
        let t = css_ease((self.wall.saturating_sub(self.hot_at) as f32 / 160.).min(1.));
        let goal = if self.open_hot { 1. } else { 0. };
        lerp(self.hot_from, goal, t)
    }

    fn point(&mut self, cell: (usize, usize), on: bool) -> bool {
        let next = if on {
            Some(cell)
        } else if self.hover == Some(cell) {
            None
        } else {
            return false;
        };
        if next == self.hover {
            return false;
        }
        self.hover = next;
        self.sync_focus();
        true
    }

    fn press(&mut self, cell: (usize, usize)) {
        self.auto = false;
        self.pin = if self.pin == Some(cell) {
            None
        } else {
            Some(cell)
        };
        self.sync_focus();
    }

    fn resolved(&self) -> Option<(usize, usize)> {
        self.hover.or(self.pin)
    }

    fn sync_focus(&mut self) {
        let next = self.resolved();
        if next == self.focus {
            return;
        }
        let now = self.wall;
        let mut sc = [0f32; CELLS];
        let mut op = [0f32; CELLS];
        for index in 0..CELLS {
            let (scale, opacity) = self.rest(index, now);
            sc[index] = scale;
            op[index] = opacity;
        }
        self.sc_from = sc;
        self.op_from = op;
        self.tw_at = now;
        self.label_prev = self.focus.map(|(day, _)| day);
        self.label_at = now;
        self.focus = next;
    }

    fn aim(&self, day: usize, tool: usize) -> (f32, f32) {
        let Some((focus_day, focus_tool)) = self.focus else {
            return (1., 1.);
        };
        let on = focus_day == day && focus_tool == tool;
        let lit = focus_day == day || focus_tool == tool;
        (if on { 1.5 } else { 1. }, if lit { 1. } else { 0.3 })
    }

    fn rest(&self, index: usize, now: u32) -> (f32, f32) {
        let day = index % DAYS;
        let tool = index / DAYS;
        let (scale, opacity) = self.aim(day, tool);
        let elapsed = now.saturating_sub(self.tw_at) as f32;
        (
            lerp(self.sc_from[index], scale, ease((elapsed / 200.).min(1.))),
            lerp(
                self.op_from[index],
                opacity,
                css_ease((elapsed / 200.).min(1.)),
            ),
        )
    }

    fn label_ink(&self, day: usize) -> f32 {
        let t = css_ease((self.wall.saturating_sub(self.label_at) as f32 / 160.).min(1.));
        let mut ink = 0.;
        if self.label_prev == Some(day) {
            ink += 1. - t;
        }
        if self.focus.map(|(focus_day, _)| focus_day) == Some(day) {
            ink += t;
        }
        ink.min(1.)
    }
}

struct Skin {
    clean: bool,
    frame: Hsla,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    pink: Hsla,
    icon: Hsla,
    pad: f32,
    radius: f32,
    panel: f32,
    btn: f32,
    pill: f32,
    font: f32,
    title: FontWeight,
    value: FontWeight,
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn ease(t: f32) -> f32 {
    bez(t.clamp(0., 1.), 0.32, 0.72, 0.24, 1.)
}

fn css_ease(t: f32) -> f32 {
    bez(t.clamp(0., 1.), 0.25, 0.1, 0.25, 1.)
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let mut u = t;
    for _ in 0..5 {
        let x = bez_c(u, x1, x2) - t;
        let d = bez_d(u, x1, x2);
        if d.abs() < 1e-4 {
            break;
        }
        u = (u - x / d).clamp(0., 1.);
    }
    bez_c(u, y1, y2)
}

fn bez_c(u: f32, c1: f32, c2: f32) -> f32 {
    let a = 1. - u;
    3. * a * a * u * c1 + 3. * a * u * u * c2 + u * u * u
}

fn bez_d(u: f32, c1: f32, c2: f32) -> f32 {
    let a = 1. - u;
    3. * a * a * c1 + 6. * a * u * (c2 - c1) + 3. * u * u * (1. - c2)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let av = ((a >> shift) & 255) as f32;
        let bv = ((b >> shift) & 255) as f32;
        ((av + (bv - av) * t).round() as u32) & 255
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn with_alpha(color: u32, alpha: f32) -> u32 {
    let byte = (alpha.clamp(0., 1.) * 255.).round() as u32;
    (color & 0xffff_ff00) | byte.min(255)
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000_000f),
            shade(0., 1., 1., -1., 0x0000_001a),
            shade(0., 1., 2., 0., 0x0000_000d),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecec_ecff),
            shade(0., 1., 2., 0., 0x0000_000a),
        ]
    }
}

fn pop_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, 0x0000_0014),
        shade(0., 12., 28., -10., 0x0000_002e),
        shade(0., 1., 2., 0., 0x0000_000d),
    ]
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let c = |a, b| hue(if clean { a } else { b });
    Skin {
        clean,
        frame: c(0x0000_0005, 0xf0f0_f0ff),
        card: hue(0xffff_ffff),
        strong: c(0x0000_00ff, 0x1717_17ff),
        ink: c(0x0000_00e0, 0x1717_17ff),
        text: c(0x0000_009c, 0x6b6b_6bff),
        muted: c(0x0000_0073, 0x8a8a_8aff),
        faint: c(0x0000_0045, 0xb8b8_b8ff),
        line: c(0x0000_000f, 0xecec_ecff),
        pink: hue(0xee3e_9eff),
        icon: hue(0xf28a_2eff),
        pad: if clean { 2. } else { 4. },
        radius: if clean { 12. } else { 16. },
        panel: if clean { 10. } else { 12. },
        btn: if clean { 6. } else { 999. },
        pill: if clean { 6. } else { 999. },
        font: if clean { 13. } else { 14. },
        title: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        value: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
    }
}

fn phase(ms: u32) -> usize {
    let cycle = TURN.len() * LOOPS + HOLD;
    (ms / STEP_MS) as usize % cycle
}

fn today_counts(ms: u32) -> [u16; TOOLS] {
    let steps = phase(ms).min(TURN.len() * LOOPS);
    let mut counts = [0u16; TOOLS];
    for step in 0..steps {
        let tool = TURN[step % TURN.len()] as usize;
        counts[tool] = counts[tool].saturating_add(ADD);
    }
    counts
}

fn count_at(tool: usize, day: usize, today: &[u16; TOOLS]) -> u16 {
    if day + 1 == DAYS {
        today[tool]
    } else {
        HISTORY[tool][day]
    }
}

fn row_max(tool: usize, today: &[u16; TOOLS]) -> u16 {
    let mut max = today[tool];
    for count in HISTORY[tool] {
        max = max.max(count);
    }
    max.max(1)
}

fn dot_color(tool: usize, count: u16, max: u16) -> u32 {
    if count == 0 {
        return OFF;
    }
    with_alpha(COLORS[tool], 0.35 + 0.65 * (count as f32 / max as f32))
}

fn grand(today: &[u16; TOOLS]) -> u32 {
    let past: u32 = HISTORY
        .iter()
        .flat_map(|row| row.iter())
        .map(|count| u32::from(*count))
        .sum();
    past + today.iter().map(|count| u32::from(*count)).sum::<u32>()
}

fn commas(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn label_stride() -> usize {
    (DAYS * (2 * 6 + 12)).div_ceil(100).max(2)
}

fn label_visible(day: usize, focus: Option<(usize, usize)>) -> bool {
    match focus {
        Some((column, _)) => column == day,
        None => (DAYS - 1 - day).is_multiple_of(label_stride()),
    }
}

fn glyph(data: &str, size: f32, color: Hsla) -> AnyElement {
    svg()
        .data(data.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(color)
        .into_any_element()
}

fn in_parts(u: f32) -> (f32, f32) {
    let e = ease(u);
    (0.3 + 0.7 * e, e)
}

fn pop_parts(u: f32) -> (f32, f32) {
    let u = u.clamp(0., 1.);
    if u < 0.6 {
        let e = ease(u / 0.6);
        (0.3 + 1.3 * e, e)
    } else {
        let e = ease((u - 0.6) / 0.4);
        (1.6 - 0.6 * e, 1.)
    }
}

fn reveal(dot: Div, id: String, delay: u64, used: bool) -> AnyElement {
    let total = delay + POP_MS;
    let delay_f = delay as f32;
    let total_f = total as f32;
    dot.with_animation(
        id,
        Animation::new(Duration::from_millis(total)),
        move |el, t| {
            let ms = t * total_f;
            if ms + 0.5 < delay_f {
                let size = DOT * 0.3;
                return el.size(px(size)).rounded(px(size * 0.5)).opacity(0.001);
            }
            let u = ((ms - delay_f) / POP_MS as f32).clamp(0., 1.);
            if u >= 1. {
                return el;
            }
            let (scale, opacity) = if used { pop_parts(u) } else { in_parts(u) };
            let size = (DOT * scale).max(1.);
            el.size(px(size))
                .rounded(px(size * 0.5))
                .opacity(opacity.max(0.001))
        },
    )
    .into_any_element()
}

pub(super) fn activity_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(gallery.look);
    let state = &gallery.activity;
    let today = today_counts(state.ms);
    let head_el = head(&sk, state, cx);
    let body_el = body(&sk, state, &today, cx);
    tray(&sk, head_el, body_el)
}

fn tray(sk: &Skin, head_el: AnyElement, body_el: AnyElement) -> AnyElement {
    let mut el = div()
        .w(px(WIDTH))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .p(px(sk.pad))
        .rounded(px(sk.radius))
        .bg(sk.frame)
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .font_weight(FontWeight::NORMAL)
        .text_color(sk.text)
        .child(head_el)
        .child(body_el);
    if sk.clean {
        el = el.shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line)
            .spread_radius(px(0.5))
            .inset()]);
    }
    el.into_any_element()
}

fn head(sk: &Skin, state: &ActivityState, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .h(px(48.))
        .pl(px(12.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(mark(sk))
        .child(title(sk))
        .child(open_button(sk, state, cx))
        .into_any_element()
}

fn mark(sk: &Skin) -> AnyElement {
    div()
        .size(px(28.))
        .flex_shrink_0()
        .rounded(px(8.))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .justify_center()
        .child(glyph(BOLT, 16., sk.icon))
        .into_any_element()
}

fn title(sk: &Skin) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .h(px(48.))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(sk.title)
                .text_color(sk.strong)
                .whitespace_nowrap()
                .text_ellipsis()
                .child("Research agent activity"),
        )
        .into_any_element()
}

fn open_button(sk: &Skin, state: &ActivityState, cx: &mut Context<Gallery>) -> AnyElement {
    let ink = if sk.clean { 0x0000_00ff } else { 0x1717_17ff };
    let wash = hue(mix(0xffff_ffff, ink, 0.04 * state.hot_shown()));
    div()
        .id("activity-open")
        .h(px(28.))
        .pl(px(10.))
        .pr(px(8.))
        .flex_shrink_0()
        .rounded(px(sk.btn))
        .bg(wash)
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .on_hover(cx.listener(|gallery, on: &bool, _, cx| {
            if gallery.activity.set_open(*on) {
                cx.notify();
            }
        }))
        .on_click(cx.listener(|gallery, _, _, cx| {
            gallery.activity.stop();
            cx.stop_propagation();
            cx.notify();
        }))
        .child(
            div()
                .h(px(28.))
                .flex_shrink_0()
                .text_size(px(13.))
                .line_height(px(28.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.strong)
                .text_center()
                .child("Open"),
        )
        .child(arrow(state.open_hot, state.hot_n, sk.muted))
        .into_any_element()
}

fn arrow(hot: bool, hot_n: u32, color: Hsla) -> AnyElement {
    let icon = glyph(ARROW, 14., color);
    let slot = div().size(px(14.)).flex_shrink_0().child(icon);
    if hot_n == 0 {
        return slot.into_any_element();
    }
    slot.with_animation(
        format!("activity-arrow-{hot_n}"),
        Animation::new(Duration::from_millis(200)).with_easing(ease),
        move |el, t| {
            let shift = if hot { 2. * t } else { 2. * (1. - t) };
            el.ml(px(shift)).mr(px(-shift))
        },
    )
    .into_any_element()
}

fn body(
    sk: &Skin,
    state: &ActivityState,
    today: &[u16; TOOLS],
    cx: &mut Context<Gallery>,
) -> AnyElement {
    div()
        .h(px(PANEL))
        .flex()
        .rounded(px(sk.panel))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .child(now_col(
            sk,
            today.iter().map(|count| u32::from(*count)).sum(),
            grand(today),
        ))
        .child(chart(sk, state, today, cx))
        .into_any_element()
}

fn now_col(sk: &Skin, today: u32, total: u32) -> AnyElement {
    div()
        .max_w(relative(0.4))
        .h_full()
        .flex_shrink_0()
        .px(px(18.))
        .flex()
        .flex_col()
        .justify_center()
        .items_start()
        .gap(px(2.))
        .shadow(vec![BoxShadow::new(px(-0.5), px(0.), sk.line).inset()])
        .child(pill(sk, today))
        .child(total_line(sk, total))
        .child(
            div()
                .max_w_full()
                .overflow_hidden()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .whitespace_nowrap()
                .text_ellipsis()
                .child(format!("{DAYS} days · {TOOLS} tools")),
        )
        .into_any_element()
}

fn pill(sk: &Skin, today: u32) -> AnyElement {
    div()
        .h(px(22.))
        .mb(px(10.))
        .px(px(8.))
        .flex_shrink_0()
        .rounded(px(sk.pill))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .child(pill_text("TODAY", sk.ink, false))
        .child(pill_text("·", sk.faint, false))
        .child(pill_text(&commas(today), sk.pink, true))
        .into_any_element()
}

fn pill_text(label: &str, color: Hsla, figures: bool) -> AnyElement {
    let mut text = div()
        .h(px(22.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(10.))
        .line_height(px(22.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .text_center()
        .whitespace_nowrap();
    if figures {
        text = text.font_features(nums());
    }
    text.child(label.to_string()).into_any_element()
}

fn total_line(sk: &Skin, total: u32) -> AnyElement {
    div()
        .h(px(24.))
        .max_w_full()
        .overflow_hidden()
        .flex()
        .items_baseline()
        .whitespace_nowrap()
        .child(
            div()
                .text_size(px(18.))
                .line_height(px(24.))
                .font_weight(sk.value)
                .text_color(sk.strong)
                .font_features(nums())
                .whitespace_nowrap()
                .child(format!("{} ", commas(total))),
        )
        .child(
            div()
                .text_size(px(18.))
                .line_height(px(24.))
                .font_weight(FontWeight::NORMAL)
                .text_color(sk.muted)
                .child("calls"),
        )
        .into_any_element()
}

fn chart(
    sk: &Skin,
    state: &ActivityState,
    today: &[u16; TOOLS],
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let focus = state.focus;
    let mut stack = div()
        .relative()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(plot(sk, state, today, cx))
        .child(labels(sk, state));
    if let Some((day, tool)) = focus {
        stack = stack.child(tip(sk, day, tool, count_at(tool, day, today)));
    }
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .px(px(14.))
        .flex()
        .flex_col()
        .justify_center()
        .child(stack)
        .into_any_element()
}

fn plot(
    sk: &Skin,
    state: &ActivityState,
    today: &[u16; TOOLS],
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let row_h = GRID_H / TOOLS as f32;
    let mut rows = Vec::with_capacity(TOOLS);
    let mut hit_rows = Vec::with_capacity(TOOLS);
    for tool in 0..TOOLS {
        let max = row_max(tool, today);
        let mut cells = Vec::with_capacity(DAYS);
        let mut hits = Vec::with_capacity(DAYS);
        for day in 0..DAYS {
            let count = count_at(tool, day, today);
            cells.push(dot_face(state, tool, day, count, max));
            hits.push(dot_hit(tool, day, row_h, cx));
        }
        rows.push(div().h(px(row_h)).flex().children(cells).into_any_element());
        hit_rows.push(div().h(px(row_h)).flex().children(hits).into_any_element());
    }
    div()
        .relative()
        .w_full()
        .h(px(GRID_H))
        .child(div().h(px(GRID_H)).flex().flex_col().children(rows))
        .child(edge_fade(sk.card))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .children(hit_rows),
        )
        .into_any_element()
}

fn dot_face(state: &ActivityState, tool: usize, day: usize, count: u16, max: u16) -> AnyElement {
    let (scale, opacity) = state.rest(tool * DAYS + day, state.wall);
    let size = (DOT * scale).max(1.);
    let stamp = if day + 1 == DAYS {
        state.epoch[tool]
    } else {
        0
    };
    let dot = div()
        .size(px(size))
        .rounded(px(size * 0.5))
        .flex_shrink_0()
        .bg(hue(dot_color(tool, count, max)))
        .opacity(opacity.max(0.001));
    let cell = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .child(reveal(
            dot,
            format!("activity-dot-{tool}-{day}-{stamp}"),
            ((day + tool) * 14) as u64,
            count > 0,
        ));
    cell.into_any_element()
}

fn dot_hit(tool: usize, day: usize, row_h: f32, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .h(px(row_h))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .id(format!("activity-{tool}-{day}"))
                .size(px(HIT))
                .flex_shrink_0()
                .cursor_pointer()
                .on_hover(cx.listener(move |gallery, on: &bool, _, cx| {
                    if gallery.activity.point((day, tool), *on) {
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.activity.press((day, tool));
                    cx.stop_propagation();
                    cx.notify();
                })),
        )
        .into_any_element()
}

fn edge_fade(color: Hsla) -> AnyElement {
    div()
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .w(px(FADE_W))
        .bg(linear_gradient(
            90.,
            linear_color_stop(color, 0.),
            linear_color_stop(color.opacity(0.), 1.),
        ))
        .into_any_element()
}

fn labels(sk: &Skin, state: &ActivityState) -> AnyElement {
    let mut slots = Vec::with_capacity(DAYS);
    for day in 0..DAYS {
        let shown = label_visible(day, state.focus);
        let faint = if sk.clean { 0x0000_0045 } else { 0xb8b8_b8ff };
        let ink_rgb = if sk.clean { 0x0000_00e0 } else { 0x1717_17ff };
        let ink = hue(mix(faint, ink_rgb, state.label_ink(day)));
        slots.push(
            div()
                .flex_1()
                .min_w_0()
                .h(px(14.))
                .text_center()
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(ink)
                .font_features(nums())
                .child(if shown {
                    format!("{}", 13 + day)
                } else {
                    String::new()
                })
                .into_any_element(),
        );
    }
    div()
        .relative()
        .h(px(14.))
        .child(div().h(px(14.)).flex().children(slots))
        .child(edge_fade(sk.card))
        .into_any_element()
}

fn tip(sk: &Skin, day: usize, tool: usize, count: u16) -> AnyElement {
    let top = (tool as f32 + 0.5) / TOOLS as f32 * GRID_H - TIP_H / 2.;
    let nudge = if day > DAYS / 2 { -(TIP_W + 12.) } else { 12. };
    let card = div()
        .w(px(TIP_W))
        .h(px(TIP_H))
        .px(px(10.))
        .rounded(px(8.))
        .bg(sk.card)
        .shadow(pop_shadow())
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(2.))
        .child(tip_head(sk, tool))
        .child(tip_row(sk, day, count))
        .with_animation(
            format!("activity-tip-{day}-{tool}"),
            Animation::new(Duration::from_millis(TIP_MS)).with_easing(ease),
            |el, t| el.opacity(t.max(0.001)),
        );
    div()
        .absolute()
        .left(relative((day as f32 + 0.5) / DAYS as f32))
        .top(px(top))
        .ml(px(nudge))
        .child(card)
        .into_any_element()
}

fn tip_head(sk: &Skin, tool: usize) -> AnyElement {
    div()
        .h(px(16.))
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .child(
            div()
                .size(px(7.))
                .flex_shrink_0()
                .rounded(px(3.5))
                .bg(hue(COLORS[tool])),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.ink)
                .whitespace_nowrap()
                .text_ellipsis()
                .child(NAMES[tool]),
        )
        .into_any_element()
}

fn tip_row(sk: &Skin, day: usize, count: u16) -> AnyElement {
    div()
        .h(px(16.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(sk.muted)
        .whitespace_nowrap()
        .child(format!("Day {}", 13 + day))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.ink)
                .font_features(nums())
                .child(format!("{} calls", commas(u32::from(count)))),
        )
        .into_any_element()
}
