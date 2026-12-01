//! Latency Range. Each hour is a bar from p50 to p95, pink above 2.5s.
//!
//! The gallery ticks every 50ms. The window starts at hour 3 — hour 03 is
//! 631/1544 — and advances every 2600ms until 27, then returns to 3. Sixteen
//! bars glide for 620ms on cubic-bezier(0.32, 0.72, 0.24, 1). A bar that just
//! arrived pops over 520ms, staggered 30ms: size and opacity, from the center,
//! the way CSS scaleY(0.2) reads. Hover dims the other bars to 35% over 200ms.
//! The tip fades in over 160ms. A click sets `auto` to false.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;

#[path = "latency_draw.rs"]
mod draw;

const TICK: u32 = 50;
const STEP: u32 = 2_600;
const GLIDE: u32 = 620;
const GROW: u32 = 520;
const DIM_MS: u32 = 200;
const HOT_MS: u32 = 160;
const NUDGE_MS: u32 = 200;
const HOUR_START: u16 = 3;
const HOUR_LIMIT: u16 = 27;
const COUNT: usize = 16;
const TARGET: f32 = 2_500.;
const PLOT: f32 = 96.;
const PANEL: f32 = 150.;
const WIDTH: f32 = 500.;
const TIP_H: f32 = 68.;
const WHITE: u32 = 0xffffffff;
const PINK: u32 = 0xee3e9eff;
const BLUE: u32 = 0x0190feff;
const ORANGE: u32 = 0xf28a2eff;
const BAR: u32 = 0x14b3f04d;
const GOAL: u32 = 0xee3e9e73;
const GLOW: u32 = 0x0190fe99;

pub(super) struct LatencyState {
    hour: u16,
    shown: u16,
    glide: u32,
    elapsed: u32,
    boot: u32,
    born: u32,
    clock: u32,
    auto: bool,
    hover: Option<usize>,
    picked: Option<usize>,
    open_hot: bool,
    hot_from: f32,
    hot_to: f32,
    hot_at: u32,
    nudge_from: f32,
    nudge_to: f32,
    nudge_at: u32,
    dim_from: f32,
    dim_to: f32,
    dim_at: u32,
    ink_on: Option<usize>,
    ink_off: Option<usize>,
    ink_at: u32,
    tip_for: Option<usize>,
    tip_n: u32,
}

impl LatencyState {
    pub(super) fn new() -> Self {
        Self {
            hour: HOUR_START,
            shown: HOUR_START,
            glide: GLIDE,
            elapsed: 0,
            boot: 0,
            born: 0,
            clock: 0,
            auto: true,
            hover: None,
            picked: None,
            open_hot: false,
            hot_from: 0.,
            hot_to: 0.,
            hot_at: 0,
            nudge_from: 0.,
            nudge_to: 0.,
            nudge_at: 0,
            dim_from: 0.,
            dim_to: 0.,
            dim_at: 0,
            ink_on: None,
            ink_off: None,
            ink_at: 0,
            tip_for: None,
            tip_n: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.clock = self.clock.saturating_add(TICK);
        let intro = (COUNT as u32 - 1) * 30 + GROW;
        if self.boot < intro {
            self.boot = (self.boot + TICK).min(intro);
        }
        self.born = self.born.saturating_add(TICK);
        if self.glide < GLIDE {
            self.glide = (self.glide + TICK).min(GLIDE);
        }
        if !self.auto {
            return;
        }
        self.elapsed = self.elapsed.saturating_add(TICK);
        if self.elapsed < STEP {
            return;
        }
        self.elapsed = 0;
        self.shown = self.hour;
        let next = self.hour.saturating_add(1);
        self.hour = if next >= HOUR_LIMIT { HOUR_START } else { next };
        self.glide = 0;
        self.born = 0;
    }

    fn set_hot(&mut self, on: bool) {
        if self.open_hot == on {
            return;
        }
        self.hot_from = self.hot_mix();
        self.hot_to = if on { 1. } else { 0. };
        self.hot_at = self.clock;
        self.nudge_from = self.nudge_mix();
        self.nudge_to = if on { 1. } else { 0. };
        self.nudge_at = self.clock;
        self.open_hot = on;
    }

    fn point(&mut self, index: usize, on: bool) {
        let next = if on {
            Some(index)
        } else if self.hover == Some(index) {
            None
        } else {
            self.hover
        };
        if next == self.hover {
            return;
        }
        self.hover = next;
        self.follow();
    }

    fn pin(&mut self, index: usize) {
        self.auto = false;
        self.picked = if self.picked == Some(index) {
            None
        } else {
            Some(index)
        };
        self.follow();
    }

    fn follow(&mut self) {
        let active = self.hover.or(self.picked);
        let dim_to = if active.is_some() { 1. } else { 0. };
        if (self.dim_to - dim_to).abs() > 0.001 {
            self.dim_from = self.dim_mix();
            self.dim_to = dim_to;
            self.dim_at = self.clock;
        }
        if self.ink_on != active {
            self.ink_off = self.ink_on;
            self.ink_on = active;
            self.ink_at = self.clock;
        }
        if self.tip_for != active {
            self.tip_for = active;
            self.tip_n = self.tip_n.wrapping_add(1);
        }
    }

    fn hot_mix(&self) -> f32 {
        lerp(
            self.hot_from,
            self.hot_to,
            span(self.clock, self.hot_at, HOT_MS, css_ease),
        )
    }

    fn nudge_mix(&self) -> f32 {
        lerp(
            self.nudge_from,
            self.nudge_to,
            span(self.clock, self.nudge_at, NUDGE_MS, glide_ease),
        )
    }

    fn dim_mix(&self) -> f32 {
        lerp(
            self.dim_from,
            self.dim_to,
            span(self.clock, self.dim_at, DIM_MS, css_ease),
        )
    }

    fn ink_mix(&self, index: usize) -> f32 {
        let t = span(self.clock, self.ink_at, HOT_MS, css_ease);
        if self.ink_on == Some(index) {
            t
        } else if self.ink_off == Some(index) {
            1. - t
        } else {
            0.
        }
    }
}

struct Sample {
    label: u8,
    p50: f32,
    p95: f32,
    runs: u16,
}

fn unit(seed: f64) -> f64 {
    let t = (seed * 9301. + 49297.).sin() * 233280.;
    t - t.floor()
}

fn sample(hour: u16) -> Sample {
    let h = f64::from(hour);
    let clock = f64::from(hour % 24);
    let n = (-((clock - 13.).powi(2)) / 14.).exp();
    let p50 = 620. + n * 420. + unit(h) * 180.;
    let spike = if hour % 24 == 15 { 1400. } else { 0. };
    let p95 = p50 + 900. + n * 900. + unit(h + 40.) * 500. + spike;
    let runs = 180. + n * 640. + unit(h + 80.) * 90.;
    Sample {
        label: (hour % 24) as u8,
        p50: p50.round() as f32,
        p95: p95.round() as f32,
        runs: runs.round() as u16,
    }
}

fn window(start: u16) -> [Sample; COUNT] {
    std::array::from_fn(|i| sample(start + i as u16))
}

fn domain(points: &[Sample; COUNT]) -> f32 {
    let mut highs = [0f32; COUNT];
    for (index, point) in points.iter().enumerate() {
        highs[index] = point.p95;
    }
    highs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((COUNT as f32) * 0.9).floor() as usize;
    (TARGET * 1.12).max(highs[idx] * 1.25).max(1.)
}

fn pct(value: f32, domain: f32) -> f32 {
    value.min(domain).max(0.) / domain * 100.
}

fn measure(point: &Sample, domain: f32) -> (f32, f32) {
    let lo = pct(point.p50, domain);
    let top = pct(point.p95, domain).max(lo + 3.);
    (lo, top - lo)
}

fn cut_for(point: &Sample, domain: f32) -> f32 {
    let (lo, h) = measure(point, domain);
    if h <= 0.01 {
        1.
    } else {
        ((pct(TARGET, domain) - lo) / h).clamp(0., 1.)
    }
}

fn slot_x(index: f32, plot_w: f32) -> f32 {
    (index + 0.5) / COUNT as f32 * plot_w
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn bez(u: f32, a: f32, b: f32) -> f32 {
    let v = 1. - u;
    3. * v * v * u * a + 3. * v * u * u * b + u * u * u
}

fn curve(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if t <= 0. {
        return 0.;
    }
    if t >= 1. {
        return 1.;
    }
    let mut lo = 0.;
    let mut hi = 1.;
    for _ in 0..16 {
        let u = (lo + hi) * 0.5;
        if bez(u, x1, x2) < t {
            lo = u;
        } else {
            hi = u;
        }
    }
    bez((lo + hi) * 0.5, y1, y2)
}

fn glide_ease(t: f32) -> f32 {
    curve(t, 0.32, 0.72, 0.24, 1.)
}

fn css_ease(t: f32) -> f32 {
    curve(t, 0.25, 0.1, 0.25, 1.)
}

fn span(clock: u32, at: u32, ms: u32, ease: fn(f32) -> f32) -> f32 {
    ease((clock.saturating_sub(at) as f32 / ms as f32).clamp(0., 1.))
}

fn pop(elapsed: u32, delay: u32) -> (f32, f32) {
    if elapsed < delay {
        return (0., 0.2);
    }
    let t = glide_ease(((elapsed - delay) as f32 / GROW as f32).clamp(0., 1.));
    (t, 0.2 + 0.8 * t)
}

fn placed(lo: f32, h: f32, grow: f32) -> (f32, f32) {
    let full = h / 100. * PLOT;
    let shown = full * grow;
    (lo / 100. * PLOT + (full - shown) * 0.5, shown.max(0.))
}

fn label_step() -> usize {
    ((COUNT as f32) * (2. * 6. + 12.) / 100.).ceil().max(2.) as usize
}

fn to_fixed(value: f32, digits: u32) -> String {
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let pow = 10f32.powi(digits as i32);
    let n = (value.abs() * pow + 0.5).floor() as u32;
    if digits == 0 {
        return format!("{sign}{n}");
    }
    let scale = pow as u32;
    format!(
        "{sign}{}.{:0width$}",
        n / scale,
        n % scale,
        width = digits as usize
    )
}

fn format_ms(ms: f32) -> String {
    if !ms.is_finite() || ms < 0. {
        return "\u{2013}".to_string();
    }
    if ms < 1_000. {
        return format!("{}ms", ms.round() as i32);
    }
    if ms < 60_000. {
        let digits = u32::from(ms < 10_000.);
        return format!("{}s", to_fixed(ms / 1_000., digits));
    }
    format!("{}m", (ms / 60_000.).round() as i32)
}

fn range_text(p50: f32, p95: f32) -> String {
    if (1_000. ..60_000.).contains(&p95) {
        format!(
            "{} \u{2013} {}s",
            to_fixed(p50 / 1_000., 1),
            to_fixed(p95 / 1_000., 1)
        )
    } else {
        format!("{} \u{2013} {}", format_ms(p50), format_ms(p95))
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn mix_u32(from: u32, to: u32, t: f32) -> u32 {
    let chan = |shift: u32| {
        let a = ((from >> shift) & 255) as f32;
        let b = ((to >> shift) & 255) as f32;
        ((a + (b - a) * t).round() as u32) & 255
    };
    (chan(24) << 24) | (chan(16) << 16) | (chan(8) << 8) | chan(0)
}

fn mix_hsla(a: Hsla, b: Hsla, t: f32) -> Hsla {
    Hsla {
        h: lerp(a.h, b.h, t),
        s: lerp(a.s, b.s, t),
        l: lerp(a.l, b.l, t),
        a: lerp(a.a, b.a, t),
    }
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000000f),
            shade(0., 1., 1., -1., 0x0000001a),
            shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
        ]
    }
}

fn pop_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, 0x00000014),
        shade(0., 12., 28., -10., 0x0000002e),
        shade(0., 1., 2., 0., 0x0000000d),
    ]
}

fn hot_bg(clean: bool, t: f32) -> Hsla {
    let ink = if clean { 0x000000ff } else { 0x171717ff };
    hue(mix_u32(WHITE, ink, 0.04 * t))
}

#[derive(Clone, Copy)]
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
    blue: Hsla,
    orange: Hsla,
    bar: Hsla,
    goal: Hsla,
    pad: f32,
    radius: f32,
    panel: f32,
    round: f32,
    font: f32,
    title: FontWeight,
    value: FontWeight,
}

fn skin(clean: bool) -> Skin {
    let mut sk = Skin {
        clean,
        frame: hue(0xf0f0f0ff),
        card: hue(WHITE),
        strong: hue(0x171717ff),
        ink: hue(0x171717ff),
        text: hue(0x6b6b6bff),
        muted: hue(0x8a8a8aff),
        faint: hue(0xb8b8b8ff),
        line: hue(0xecececff),
        pink: hue(PINK),
        blue: hue(BLUE),
        orange: hue(ORANGE),
        bar: hue(BAR),
        goal: hue(GOAL),
        pad: 4.,
        radius: 16.,
        panel: 12.,
        round: 999.,
        font: 14.,
        title: FontWeight::SEMIBOLD,
        value: FontWeight::SEMIBOLD,
    };
    if clean {
        sk.frame = hue(0x00000005);
        sk.strong = hue(0x000000ff);
        sk.ink = hue(0x000000e0);
        sk.text = hue(0x0000009c);
        sk.muted = hue(0x00000073);
        sk.faint = hue(0x00000045);
        sk.line = hue(0x0000000f);
        sk.pad = 2.;
        sk.radius = 12.;
        sk.panel = 10.;
        sk.round = 6.;
        sk.font = 13.;
        sk.title = FontWeight::MEDIUM;
        sk.value = FontWeight::MEDIUM;
    }
    sk
}

fn inner(sk: Skin) -> f32 {
    WIDTH - sk.pad * 2.
}

pub(super) fn latency_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(gallery.look == Look::Clean);
    let state = &gallery.latency;
    let head = head(state, sk, cx);
    let body = body(state, sk, cx);
    frame(sk, head, body)
}

fn frame(sk: Skin, head: AnyElement, body: AnyElement) -> AnyElement {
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
        .child(head)
        .child(body);
    if sk.clean {
        el = el.shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line)
            .spread_radius(px(0.5))
            .inset()]);
    }
    el.into_any_element()
}

fn head(state: &LatencyState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .w(px(inner(sk)))
        .h(px(48.))
        .pl(px(12.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(icon(sk))
        .child(title(sk))
        .child(open_button(state, sk, cx))
        .into_any_element()
}

fn icon(sk: Skin) -> AnyElement {
    div()
        .size(px(28.))
        .flex_shrink_0()
        .rounded(px(8.))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .justify_center()
        .child(draw::mark(draw::Mark::Pulse, 16., sk.pink))
        .into_any_element()
}

fn title(sk: Skin) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(0.))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(sk.title)
        .text_color(sk.strong)
        .child("Support agent latency")
        .into_any_element()
}

fn open_button(state: &LatencyState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id("latency-open")
        .h(px(28.))
        .pl(px(10.))
        .pr(px(8.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(sk.round))
        .bg(hot_bg(sk.clean, state.hot_mix()))
        .shadow(card_shadow(sk.clean))
        .cursor_pointer()
        .on_hover(cx.listener(|this, on: &bool, _, cx| {
            this.latency.set_hot(*on);
            cx.notify();
        }))
        .on_click(cx.listener(|this, _, _, cx| {
            this.latency.auto = false;
            cx.stop_propagation();
            cx.notify();
        }))
        .child(
            div()
                .h(px(28.))
                .line_height(px(28.))
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.strong)
                .child("Open"),
        )
        .child(arrow(state.nudge_mix(), sk.muted))
        .into_any_element()
}

fn arrow(nudge: f32, color: Hsla) -> AnyElement {
    div()
        .w(px(14.))
        .h(px(14.))
        .flex_shrink_0()
        .relative()
        .child(
            div()
                .absolute()
                .top(px(0.))
                .left(px(nudge * 2.))
                .child(draw::mark(draw::Mark::Arrow, 14., color)),
        )
        .into_any_element()
}

fn body(state: &LatencyState, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let width = inner(sk);
    let now_w = width * 0.4;
    div()
        .w(px(width))
        .h(px(PANEL))
        .flex()
        .rounded(px(sk.panel))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .child(now_column(state, now_w, sk))
        .child(chart(state, width - now_w, sk, cx))
        .into_any_element()
}

fn now_column(state: &LatencyState, width: f32, sk: Skin) -> AnyElement {
    let now = &window(state.hour)[COUNT - 1];
    let above = now.p95 > TARGET;
    let status = if above {
        format!("Above the {} target", format_ms(TARGET))
    } else {
        "Stable range".to_string()
    };
    div()
        .w(px(width))
        .h_full()
        .px(px(18.))
        .flex()
        .flex_col()
        .justify_center()
        .items_start()
        .gap(px(2.))
        .overflow_hidden()
        .shadow(vec![BoxShadow::new(px(-0.5), px(0.), sk.line).inset()])
        .child(pill(&format_ms(now.p95), sk))
        .child(now_value(&range_text(now.p50, now.p95), sk))
        .child(now_state(&status, above, sk))
        .into_any_element()
}

fn pill(now: &str, sk: Skin) -> AnyElement {
    div()
        .h(px(22.))
        .mb(px(10.))
        .px(px(8.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .rounded(px(sk.round))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .whitespace_nowrap()
        .child(pill_bit("NOW", sk.ink, false))
        .child(pill_bit("\u{00b7}", sk.faint, false))
        .child(pill_bit(now, sk.pink, true))
        .into_any_element()
}

fn pill_bit(text: &str, color: Hsla, tabular: bool) -> AnyElement {
    let mut bit = div()
        .h(px(22.))
        .line_height(px(22.))
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color);
    if tabular {
        bit = bit.font_features(nums());
    }
    bit.child(text.to_string()).into_any_element()
}

fn now_value(text: &str, sk: Skin) -> AnyElement {
    div()
        .w_full()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(18.))
        .line_height(px(24.))
        .font_weight(sk.value)
        .text_color(sk.strong)
        .font_features(nums())
        .child(text.to_string())
        .into_any_element()
}

fn now_state(text: &str, above: bool, sk: Skin) -> AnyElement {
    div()
        .w_full()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(if above { sk.pink } else { sk.muted })
        .child(text.to_string())
        .into_any_element()
}

struct Geom {
    x: f32,
    bottom: f32,
    height: f32,
    cut: f32,
    opacity: f32,
    now: bool,
    clip: bool,
}

fn chart(state: &LatencyState, chart_w: f32, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let plot_w = (chart_w - 28.).max(16.);
    let bar_w = (plot_w / COUNT as f32 * 0.55).min(6.);
    let old_pts = window(state.shown);
    let new_pts = window(state.hour);
    let old_d = domain(&old_pts);
    let new_d = domain(&new_pts);
    let glide = glide_ease((state.glide as f32 / GLIDE as f32).clamp(0., 1.));
    let goal = lerp(pct(TARGET, old_d), pct(TARGET, new_d), glide);
    let active = state.hover.or(state.picked);
    let intro = state.boot < (COUNT as u32 - 1) * 30 + GROW;
    let step = label_step();
    let dim = state.dim_mix();
    let mut bars = Vec::with_capacity(COUNT);
    let mut hits = Vec::with_capacity(COUNT);
    let mut labels = Vec::new();
    let mut tip = None;
    for index in 0..COUNT {
        let point = &new_pts[index];
        let (lo, h, x, fresh) = glide_box(&old_pts, point, index, old_d, new_d, glide, plot_w);
        let (alpha, grow) = if intro {
            pop(state.boot, index as u32 * 30)
        } else if fresh {
            pop(state.born, index as u32 * 30)
        } else {
            (1., 1.)
        };
        let (bottom, height) = placed(lo, h, grow);
        let factor = if active == Some(index) {
            1.
        } else {
            1. - dim * 0.65
        };
        let geom = Geom {
            x,
            bottom,
            height,
            cut: cut_for(point, new_d),
            opacity: (alpha * factor).clamp(0., 1.),
            now: index + 1 == COUNT,
            clip: point.p95 > new_d,
        };
        let show =
            active == Some(index) || (active.is_none() && (COUNT - 1 - index).is_multiple_of(step));
        bars.push(draw::bar_face(&geom, bar_w, sk));
        hits.push(draw::hour_hit(index, &geom, bar_w, cx));
        if show {
            labels.push(draw::hour_label(
                index,
                point.label,
                x,
                state.ink_mix(index),
                sk,
            ));
        }
        if active == Some(index) {
            tip = Some(draw::tooltip(state.tip_n, point, index, new_d, plot_w, sk));
        }
    }
    div()
        .w(px(chart_w))
        .h_full()
        .px(px(14.))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(8.))
        .child(plot(plot_w, goal, sk, bars, hits, tip))
        .child(label_row(plot_w, labels))
        .into_any_element()
}

fn glide_box(
    old: &[Sample; COUNT],
    point: &Sample,
    index: usize,
    old_d: f32,
    new_d: f32,
    t: f32,
    plot_w: f32,
) -> (f32, f32, f32, bool) {
    let (lo1, h1) = measure(point, new_d);
    let x1 = slot_x(index as f32, plot_w);
    let old_at = old.iter().position(|item| item.label == point.label);
    if let Some(old_at) = old_at {
        let (lo0, h0) = measure(&old[old_at], old_d);
        (
            lerp(lo0, lo1, t),
            lerp(h0, h1, t),
            lerp(slot_x(old_at as f32, plot_w), x1, t),
            false,
        )
    } else {
        (lo1, h1, x1, true)
    }
}

fn plot(
    plot_w: f32,
    goal: f32,
    sk: Skin,
    bars: Vec<AnyElement>,
    hits: Vec<AnyElement>,
    tip: Option<AnyElement>,
) -> AnyElement {
    div()
        .relative()
        .w(px(plot_w))
        .h(px(PLOT))
        .flex_shrink_0()
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(goal / 100. * PLOT))
                .h(px(1.))
                .bg(sk.goal),
        )
        .children(bars)
        .child(edge_fade(sk))
        .children(hits)
        .children(tip)
        .into_any_element()
}

fn edge_fade(sk: Skin) -> AnyElement {
    div()
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .w(px(22.))
        .bg(linear_gradient(
            90.,
            linear_color_stop(sk.card, 0.),
            linear_color_stop(sk.card.opacity(0.), 1.),
        ))
        .into_any_element()
}

fn label_row(plot_w: f32, labels: Vec<AnyElement>) -> AnyElement {
    div()
        .relative()
        .w(px(plot_w))
        .h(px(14.))
        .flex_shrink_0()
        .children(labels)
        .into_any_element()
}
