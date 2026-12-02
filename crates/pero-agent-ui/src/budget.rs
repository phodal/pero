//! Token Budget. The gallery ticks every 50ms. Every 2200ms the 26-run window
//! advances by one and wraps at 200. Bars and the limit line glide 620ms on
//! cubic-bezier(0.32, 0.72, 0.24, 1). A new run grows in over 520ms from 10%
//! height, delayed by max(0, index - 2) * 22ms. A click sets `auto` to false.
//!
//! Bar height is min(tokens, scale) / scale, at least 3%. Scale is the larger
//! of limit * 1.25 and the 90th-percentile run * 1.2.

use std::sync::Arc;

use gpui_kit::*;

const TICK_MS: u32 = 50;
const STEP_MS: u32 = 2_200;
const GLIDE_MS: u32 = 620;
const GROW_MS: u32 = 520;
const SPAN: u32 = 200;
const COUNT: usize = 26;
const LIMIT: f32 = 250_000.;
const INTRO_MS: u32 = (COUNT as u32 - 3) * 22 + GROW_MS;
const PLOT: f32 = 56.;
const PANEL: f32 = 150.;
const WIDTH: f32 = 500.;
const PINK: u32 = 0xee3e_9eff;
const ICON: u32 = 0x3db8_72ff;

const CYCLE: [u8; 8] = [0, 1, 0, 2, 3, 0, 1, 3];
const NAMES: [&str; 4] = ["Opus 5.5", "GPT-5", "Gemini Pro", "Haiku 5.5"];
const COLORS: [u32; 4] = [0x5fc8_8aff, 0x14b3_f0ff, 0xa651_f0ff, 0xe8b0_00ff];

#[derive(Clone, Copy)]
struct Run {
    id: i32,
    model: u8,
    tokens: i32,
}

pub(super) struct BudgetState {
    auto: bool,
    now: u32,
    clock: u32,
    origin: u32,
    prev: u32,
    step_at: u32,
    hover: Option<usize>,
    picked: Option<usize>,
    open_hot: bool,
    open_from: f32,
    open_to: f32,
    open_t0: u32,
    arrow_from: f32,
    arrow_to: f32,
    arrow_t0: u32,
    fade_from: [f32; COUNT],
    fade_to: [f32; COUNT],
    fade_t0: [u32; COUNT],
    tip_id: Option<i32>,
    tip_at: u32,
}

impl BudgetState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            now: 0,
            clock: 0,
            origin: 0,
            prev: 0,
            step_at: 0,
            hover: None,
            picked: None,
            open_hot: false,
            open_from: 0.,
            open_to: 0.,
            open_t0: 0,
            arrow_from: 0.,
            arrow_to: 0.,
            arrow_t0: 0,
            fade_from: [1.; COUNT],
            fade_to: [1.; COUNT],
            fade_t0: [0; COUNT],
            tip_id: None,
            tip_at: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.now = self.now.saturating_add(TICK_MS);
        if !self.auto {
            self.note_tip();
            return;
        }
        self.clock = self.clock.saturating_add(TICK_MS);
        let origin = (self.clock / STEP_MS) % SPAN;
        if origin != self.origin {
            self.prev = self.origin;
            self.origin = origin;
            self.step_at = self.now;
        }
        self.note_tip();
    }

    fn since_step(&self) -> u32 {
        self.now.saturating_sub(self.step_at)
    }

    fn active(&self) -> Option<usize> {
        self.hover.or(self.picked)
    }

    fn point(&mut self, index: usize) {
        if self.hover == Some(index) {
            return;
        }
        self.hover = Some(index);
        self.retarget();
        self.note_tip();
    }

    fn leave(&mut self) {
        if self.hover.is_none() {
            return;
        }
        self.hover = None;
        self.retarget();
        self.note_tip();
    }

    fn pin(&mut self, index: usize) {
        self.auto = false;
        self.picked = if self.picked == Some(index) {
            None
        } else {
            Some(index)
        };
        self.retarget();
        self.note_tip();
    }

    fn point_open(&mut self, on: bool) {
        if self.open_hot == on {
            return;
        }
        let mix = self.open_mix();
        let shift = self.arrow_shift();
        self.open_hot = on;
        self.open_from = mix;
        self.open_to = if on { 1. } else { 0. };
        self.open_t0 = self.now;
        self.arrow_from = shift;
        self.arrow_to = if on { 2. } else { 0. };
        self.arrow_t0 = self.now;
    }

    fn stop(&mut self) {
        self.auto = false;
    }

    fn on_key(&mut self, key: &str) -> bool {
        let next = match key {
            "escape" => {
                self.picked = None;
                self.retarget();
                self.note_tip();
                return true;
            }
            "left" | "right" | "home" | "end" => {
                if self.picked.is_none() {
                    COUNT - 1
                } else {
                    let at = self.picked.unwrap_or(COUNT - 1);
                    match key {
                        "left" => at.saturating_sub(1),
                        "right" => (at + 1).min(COUNT - 1),
                        "home" => 0,
                        _ => COUNT - 1,
                    }
                }
            }
            _ => return false,
        };
        self.picked = Some(next);
        self.retarget();
        self.note_tip();
        true
    }

    fn retarget(&mut self) {
        let active = self.active();
        let now = self.now;
        for index in 0..COUNT {
            let target = if active.is_none() || active == Some(index) {
                1.
            } else {
                0.3
            };
            if (self.fade_to[index] - target).abs() > 0.001 {
                self.fade_from[index] = self.fade_now(index);
                self.fade_to[index] = target;
                self.fade_t0[index] = now;
            }
        }
    }

    fn fade_now(&self, index: usize) -> f32 {
        let t = (self.now.saturating_sub(self.fade_t0[index]) as f32 / 200.).clamp(0., 1.);
        lerp(self.fade_from[index], self.fade_to[index], ease_css(t))
    }

    fn open_mix(&self) -> f32 {
        let t = (self.now.saturating_sub(self.open_t0) as f32 / 160.).clamp(0., 1.);
        lerp(self.open_from, self.open_to, ease_css(t))
    }

    fn arrow_shift(&self) -> f32 {
        let t = (self.now.saturating_sub(self.arrow_t0) as f32 / 200.).clamp(0., 1.);
        lerp(self.arrow_from, self.arrow_to, ease(t))
    }

    fn tip_alpha(&self) -> f32 {
        let t = (self.now.saturating_sub(self.tip_at) as f32 / 160.).clamp(0., 1.);
        ease(t).max(0.001)
    }

    fn note_tip(&mut self) {
        let id = self.active().map(|index| run_id(self.origin, index));
        if id != self.tip_id {
            self.tip_id = id;
            self.tip_at = self.now;
        }
    }
}

fn run_id(origin: u32, index: usize) -> i32 {
    origin as i32 + index as i32
}

fn window(origin: u32) -> [Run; COUNT] {
    std::array::from_fn(|index| run_at(run_id(origin, index)))
}

fn run_at(id: i32) -> Run {
    let model = CYCLE[(unit(f64::from(id + 7)) * 8.).floor() as usize % 8];
    let base = match model {
        3 => 60_000.,
        0 => 150_000.,
        _ => 120_000.,
    };
    let extra = if unit(f64::from(id + 31)) > 0.86 {
        120_000. + unit(f64::from(id + 3)) * 60_000.
    } else {
        0.
    };
    let tokens = (base + unit(f64::from(id)) * 80_000. + extra).round() as i32;
    Run { id, model, tokens }
}

fn unit(seed: f64) -> f64 {
    let t = (seed * 9301. + 49297.).sin() * 233280.;
    t - t.floor()
}

fn domain(runs: &[Run; COUNT]) -> f32 {
    let mut highs = [0; COUNT];
    for (index, run) in runs.iter().enumerate() {
        highs[index] = run.tokens;
    }
    highs.sort_unstable();
    let idx = ((COUNT as f32) * 0.9).floor() as usize;
    let p90 = highs[idx.min(COUNT - 1)] as f32;
    (LIMIT * 1.25).max(p90 * 1.2).max(1.)
}

fn level_pct(tokens: i32, scale: f32) -> f32 {
    (tokens as f32).min(scale).max(0.) / scale * 100.
}

fn height_pct(tokens: i32, scale: f32) -> f32 {
    level_pct(tokens, scale).max(3.)
}

fn limit_pct(scale: f32) -> f32 {
    LIMIT.min(scale) / scale * 100.
}

fn cut_of(tokens: i32, scale: f32) -> f32 {
    let height = height_pct(tokens, scale);
    if tokens as f32 > LIMIT {
        (limit_pct(scale) / height).clamp(0., 1.)
    } else {
        1.
    }
}

fn old_slot(prev: u32, id: i32) -> Option<usize> {
    let index = id - prev as i32;
    if (0..COUNT as i32).contains(&index) {
        Some(index as usize)
    } else {
        None
    }
}

fn slot_x(index: usize, plot_w: f32) -> f32 {
    (index as f32 + 0.5) / COUNT as f32 * plot_w
}

fn enter_delay(index: usize) -> u32 {
    (index as i32 - COUNT as i32 + 24).max(0) as u32 * 22
}

fn pop(elapsed: u32, delay: u32) -> (f32, f32) {
    if elapsed <= delay {
        return (0., 0.1);
    }
    let t = ((elapsed - delay) as f32 / GROW_MS as f32).min(1.);
    let eased = ease(t);
    (eased, 0.1 + 0.9 * eased)
}

fn ease(x: f32) -> f32 {
    bez_ease(x, 0.32, 0.72, 0.24, 1.)
}

fn ease_css(x: f32) -> f32 {
    bez_ease(x, 0.25, 0.1, 0.25, 1.)
}

fn bez_ease(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if x <= 0. {
        return 0.;
    }
    if x >= 1. {
        return 1.;
    }
    let mut lo = 0.;
    let mut hi = 1.;
    for _ in 0..16 {
        let u = (lo + hi) * 0.5;
        if bez(u, x1, x2) < x {
            lo = u;
        } else {
            hi = u;
        }
    }
    bez((lo + hi) * 0.5, y1, y2)
}

fn bez(u: f32, a: f32, b: f32) -> f32 {
    let v = 1. - u;
    3. * v * v * u * a + 3. * v * u * u * b + u * u * u
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn to_fixed(value: f64, digits: u32) -> String {
    let pow = 10f64.powi(digits as i32);
    let n = (value.abs() * pow + 0.5).floor() as u64;
    if digits == 0 {
        return format!("{n}");
    }
    let scale = pow as u64;
    format!(
        "{}.{:0width$}",
        n / scale,
        n % scale,
        width = digits as usize
    )
}

fn format_tokens(n: f64) -> String {
    if !n.is_finite() || n < 0. {
        return "\u{2013}".to_string();
    }
    if n < 1_000. {
        return format!("{}", n.round() as i64);
    }
    if n < 1_000_000. {
        if n < 10_000. {
            return format!("{}k", to_fixed(n / 1_000., 1));
        }
        return format!("{}k", (n / 1_000.).round() as i64);
    }
    let digits = u32::from(n < 10_000_000.);
    format!("{}M", to_fixed(n / 1_000_000., digits))
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    if t <= 0. {
        return a;
    }
    if t >= 1. {
        return b;
    }
    let a = Rgba::from(a);
    let b = Rgba::from(b);
    Hsla::from(Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    })
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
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
    pink: Hsla,
    limit: Hsla,
    hot: Hsla,
    pad: f32,
    radius: f32,
    panel: f32,
    btn: f32,
    font: f32,
    title: FontWeight,
    value: FontWeight,
}

fn skin(clean: bool) -> Skin {
    let shared = Skin {
        clean,
        frame: hue(0x0000_0000),
        card: hue(0xffff_ffff),
        strong: hue(0x0000_0000),
        ink: hue(0x0000_0000),
        text: hue(0x0000_0000),
        muted: hue(0x0000_0000),
        faint: hue(0x0000_0000),
        pink: hue(PINK),
        limit: hue(0xee3e_9e80),
        hot: hue(0xf5f5_f5ff),
        pad: 2.,
        radius: 12.,
        panel: 10.,
        btn: 6.,
        font: 13.,
        title: FontWeight::MEDIUM,
        value: FontWeight::MEDIUM,
    };
    if clean {
        Skin {
            frame: hue(0x0000_0005),
            strong: hue(0x0000_00ff),
            ink: hue(0x0000_00e0),
            text: hue(0x0000_009c),
            muted: hue(0x0000_0073),
            faint: hue(0x0000_0045),
            ..shared
        }
    } else {
        Skin {
            frame: hue(0xf0f0_f0ff),
            strong: hue(0x1717_17ff),
            ink: hue(0x1717_17ff),
            text: hue(0x6b6b_6bff),
            muted: hue(0x8a8a_8aff),
            faint: hue(0xb8b8_b8ff),
            hot: hue(0xf6f6_f6ff),
            pad: 4.,
            radius: 16.,
            panel: 12.,
            btn: 999.,
            font: 14.,
            title: FontWeight::SEMIBOLD,
            value: FontWeight::SEMIBOLD,
            ..shared
        }
    }
}

fn unit_gap(sk: Skin) -> f32 {
    // One space in the 18px value face. Inter opsz 18: weight 500 is 533/2048, weight 600 is 504/2048.
    18. * (if sk.clean { 533. } else { 504. }) / 2048.
}

#[rustfmt::skip]
mod draw {
    use gpui_kit::prelude::*;
    use gpui_kit::*;
    use super::*;

    pub(super) fn budget_view(gallery: &crate::gallery::Gallery, cx: &mut Context<crate::gallery::Gallery>) -> AnyElement {
        let sk = skin(gallery.look == crate::look::Look::Clean);
        let state = &gallery.budget;
        let runs = window(state.origin);
        let mut frame = div().w(px(WIDTH)).flex_shrink_0().flex().flex_col().p(px(sk.pad))
            .rounded(px(sk.radius)).bg(sk.frame).font_family("Inter").text_size(px(sk.font))
            .line_height(px(20.)).font_weight(FontWeight::NORMAL).text_color(sk.text)
            .child(head(state, sk, cx))
            .child(body(state, &runs, sk, cx));
        if sk.clean {
            frame = frame.shadow(vec![shade(0., 0., 0., 0.5, 0x0000_000f).inset()]);
        }
        frame.into_any_element()
    }

    fn head(state: &BudgetState, sk: Skin, cx: &mut Context<crate::gallery::Gallery>) -> AnyElement {
        div().h(px(48.)).pl(px(12.)).pr(px(10.)).flex().items_center().gap(px(10.))
            .child(icon(sk))
            .child(
                div().flex_1().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap()
                    .text_size(px(14.)).line_height(px(20.)).font_weight(sk.title).text_color(sk.strong)
                    .child("Research agent tokens"),
            )
            .child(open_button(state, sk, cx))
            .into_any_element()
    }

    fn icon(sk: Skin) -> AnyElement {
        div().size(px(28.)).flex_shrink_0().rounded(px(8.)).bg(sk.card).shadow(card_shadow(sk.clean))
            .flex().items_center().justify_center()
            .child(coin(hue(ICON)))
            .into_any_element()
    }

    fn open_button(state: &BudgetState, sk: Skin, cx: &mut Context<crate::gallery::Gallery>) -> AnyElement {
        let shift = state.arrow_shift();
        div().id("budget-open").h(px(28.)).pl(px(10.)).pr(px(8.)).flex_shrink_0()
            .flex().items_center().gap(px(6.)).rounded(px(sk.btn))
            .bg(mix(sk.card, sk.hot, state.open_mix())).shadow(card_shadow(sk.clean)).cursor_pointer()
            .on_hover(cx.listener(|gallery, on: &bool, _, cx| {
                gallery.budget.point_open(*on);
                cx.notify();
            }))
            .on_click(cx.listener(|gallery, _, _, cx| {
                gallery.budget.stop();
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                div().h(px(28.)).line_height(px(28.)).text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM).text_color(sk.strong).child("Open"),
            )
            .child(
                div().w(px(14.)).h(px(14.)).flex_shrink_0().relative().child(
                    div().absolute().left(px(shift)).top(px(0.)).child(arrow(sk.muted)),
                ),
            )
            .into_any_element()
    }

    fn body(state: &BudgetState, runs: &[Run; COUNT], sk: Skin, cx: &mut Context<crate::gallery::Gallery>) -> AnyElement {
        let inner = WIDTH - sk.pad * 2.;
        div().w(px(inner)).h(px(PANEL)).px(px(18.)).flex().flex_col().justify_center().gap(px(8.))
            .rounded(px(sk.panel)).bg(sk.card).shadow(card_shadow(sk.clean))
            .child(summary(runs, sk))
            .child(chart(state, runs, inner - 36., sk, cx))
            .child(legend(sk))
            .into_any_element()
    }

    fn summary(runs: &[Run; COUNT], sk: Skin) -> AnyElement {
        let avg = runs.iter().map(|run| run.tokens as f64).sum::<f64>() / COUNT as f64;
        let over = runs.iter().filter(|run| (run.tokens as f32) > LIMIT).count();
        let label = if over > 0 { format!("{over} over budget") } else { "All within budget".to_string() };
        div().flex().items_center().gap(px(12.)).min_w(px(0.))
            .child(value(avg, sk))
            .child(way(sk))
            .child(state_text(&label, over > 0, sk))
            .into_any_element()
    }

    fn value(avg: f64, sk: Skin) -> AnyElement {
        div().min_w(px(0.)).h(px(24.)).flex().items_baseline().overflow_hidden()
            .whitespace_nowrap().text_ellipsis().text_size(px(18.)).line_height(px(24.))
            .font_weight(sk.value).text_color(sk.strong).font_features(nums())
            .child(format_tokens(avg))
            .child(
                div().ml(px(unit_gap(sk))).text_size(px(12.)).line_height(px(24.))
                    .font_weight(FontWeight::NORMAL).text_color(sk.muted).child("avg / run"),
            )
            .into_any_element()
    }

    fn way(sk: Skin) -> AnyElement {
        let clear = sk.faint.opacity(0.);
        div().flex_1().min_w(px(40.)).h(px(24.)).relative().flex().items_center().justify_center()
            .child(
                div().absolute().left(px(0.)).right(px(0.)).top(px(12.)).h(px(0.5)).flex()
                    .child(grad(clear, sk.faint).w(relative(0.3)))
                    .child(div().flex_1().h(px(0.5)).bg(sk.faint))
                    .child(grad(sk.faint, clear).w(relative(0.3))),
            )
            .child(pill(sk))
            .into_any_element()
    }

    fn grad(from: Hsla, to: Hsla) -> Div {
        div().h(px(0.5)).bg(linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.)))
    }

    fn pill(sk: Skin) -> AnyElement {
        div().h(px(22.)).px(px(8.)).flex_shrink_0().flex().items_center().justify_center().gap(px(4.))
            .rounded(px(sk.btn)).bg(sk.card).shadow(card_shadow(sk.clean))
            .text_size(px(10.)).line_height(px(22.)).font_weight(FontWeight::MEDIUM).text_color(sk.ink)
            .child(pill_bit("LIMIT", sk.ink))
            .child(pill_bit("\u{00B7}", sk.faint))
            .child(pill_bit(format_tokens(f64::from(LIMIT)), sk.pink))
            .into_any_element()
    }

    fn pill_bit(text: impl Into<String>, color: Hsla) -> AnyElement {
        div().h(px(22.)).line_height(px(22.)).text_color(color).font_features(nums())
            .child(text.into()).into_any_element()
    }

    fn state_text(text: &str, over: bool, sk: Skin) -> AnyElement {
        div().flex_shrink_0().h(px(16.)).line_height(px(16.)).text_size(px(12.))
            .font_weight(FontWeight::NORMAL).text_color(if over { sk.pink } else { sk.muted })
            .whitespace_nowrap().child(text.to_string()).into_any_element()
    }

    fn chart(
        state: &BudgetState,
        runs: &[Run; COUNT],
        chart_w: f32,
        sk: Skin,
        cx: &mut Context<crate::gallery::Gallery>,
    ) -> AnyElement {
        let plot_w = (chart_w - 32.).max(40.);
        let bar_w = (plot_w / COUNT as f32 * 0.55).min(5.);
        let curr_scale = domain(runs);
        let prev_runs = window(state.prev);
        let prev_scale = domain(&prev_runs);
        let glide = ease((state.since_step() as f32 / GLIDE_MS as f32).clamp(0., 1.));
        let limit_y = lerp(limit_pct(prev_scale), limit_pct(curr_scale), glide) / 100. * PLOT;
        let active = state.active();
        let entering_all = state.step_at == 0;
        let mut bars = Vec::new();
        let mut hits = Vec::new();
        let mut tip = None;
        for index in 0..COUNT {
            let run = runs[index];
            let old = old_slot(state.prev, run.id);
            let new_h = height_pct(run.tokens, curr_scale);
            let new_x = slot_x(index, plot_w);
            let (x, h_pct) = if let Some(old) = old {
                let old_h = height_pct(prev_runs[old].tokens, prev_scale);
                (lerp(slot_x(old, plot_w), new_x, glide), lerp(old_h, new_h, glide))
            } else {
                (new_x, new_h)
            };
            let (enter, grow) = if entering_all || old.is_none() {
                let elapsed = if entering_all { state.now.min(INTRO_MS) } else { state.since_step() };
                pop(elapsed, enter_delay(index))
            } else {
                (1., 1.)
            };
            let h_px = (h_pct / 100. * PLOT * grow).max(0.);
            let alpha = (enter * state.fade_now(index)).max(0.001);
            let on = active == Some(index);
            bars.push(bar(x, h_px, bar_w, cut_of(run.tokens, curr_scale), (run.tokens as f32) > curr_scale, on, alpha, hue(COLORS[run.model as usize]), sk));
            hits.push(hit(index, x, h_px, bar_w, cx));
            if on {
                tip = Some(tooltip(state, run, index, new_x, level_pct(run.tokens, curr_scale), plot_w, sk));
            }
        }
        let limit_label = format_tokens(f64::from(LIMIT));
        div().id("budget-chart").relative().w(px(chart_w)).h(px(PLOT)).flex_shrink_0().rounded(px(6.))
            .focusable()
            .on_key_down(cx.listener(|gallery, ev: &KeyDownEvent, _, cx| {
                if gallery.budget.on_key(ev.keystroke.key.as_str()) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_hover(cx.listener(|gallery, on: &bool, _, cx| {
                if !*on {
                    gallery.budget.leave();
                    cx.notify();
                }
            }))
            .child(axis_label(limit_y - 6., limit_label, sk.pink))
            .child(axis_label(-6., "0".to_string(), sk.faint))
            .child(
                div().absolute().left(px(32.)).top(px(0.)).w(px(plot_w)).h(px(PLOT))
                    .child(div().absolute().left(px(0.)).right(px(0.)).bottom(px(limit_y)).h(px(1.)).bg(sk.limit))
                    .children(bars)
                    .child(mask(sk))
                    .children(tip)
                    .children(hits),
            )
            .into_any_element()
    }

    fn axis_label(bottom: f32, text: String, color: Hsla) -> AnyElement {
        div().absolute().left(px(0.)).bottom(px(bottom)).w(px(26.)).h(px(12.))
            .line_height(px(12.)).text_size(px(10.)).text_color(color).font_features(nums())
            .child(text).into_any_element()
    }

    fn mask(sk: Skin) -> AnyElement {
        div().absolute().left(px(0.)).top(px(0.)).bottom(px(0.)).w(px(18.)).bg(linear_gradient(
            90., linear_color_stop(sk.card, 0.), linear_color_stop(sk.card.opacity(0.), 1.),
        )).into_any_element()
    }

    fn bar(x: f32, h_px: f32, bar_w: f32, cut: f32, clip: bool, on: bool, alpha: f32, tint: Hsla, sk: Skin) -> AnyElement {
        let body_h = h_px * cut;
        let pink = (h_px - body_h).max(0.);
        let tint = if on { tint } else { tint.opacity(0.7) };
        let mut fill = div().absolute().left(px(0.)).bottom(px(0.)).w(px(bar_w)).h(px(h_px))
            .rounded_tl(px(2.5)).rounded_tr(px(2.5)).rounded_bl(px(1.)).rounded_br(px(1.)).overflow_hidden();
        if body_h > 0.2 {
            fill = fill.child(div().absolute().left(px(0.)).right(px(0.)).bottom(px(0.)).h(px(body_h)).bg(tint));
        }
        if pink > 0.2 {
            fill = fill.child(div().absolute().left(px(0.)).right(px(0.)).top(px(0.)).h(px(pink)).bg(sk.pink));
        }
        let mut shell = div().absolute().left(px(x - bar_w * 0.5)).bottom(px(0.))
            .w(px(bar_w)).h(px(h_px)).opacity(alpha).child(fill);
        if clip && h_px > 8. {
            shell = shell.child(clip_mark(bar_w, sk.card));
        }
        shell.into_any_element()
    }

    fn hit(index: usize, x: f32, h_px: f32, bar_w: f32, cx: &mut Context<crate::gallery::Gallery>) -> AnyElement {
        let width = bar_w + 8.;
        div().id(format!("budget-bar-{index}")).absolute()
            .left(px(x - width * 0.5)).bottom(px(0.)).w(px(width)).h(px(h_px + 6.)).cursor_pointer()
            .on_hover(cx.listener(move |gallery, on: &bool, _, cx| {
                if *on {
                    gallery.budget.point(index);
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |gallery, _, _, cx| {
                gallery.budget.pin(index);
                cx.stop_propagation();
                cx.notify();
            }))
            .into_any_element()
    }

    fn tooltip(state: &BudgetState, run: Run, index: usize, x: f32, h_pct: f32, plot_w: f32, sk: Skin) -> AnyElement {
        let over = (run.tokens as f32) > LIMIT;
        let tip_h = if over { 68. } else { 50. };
        let top = h_pct / 100. * PLOT;
        let mut tip = div().absolute().bottom(px(top - tip_h * 0.5)).min_w(px(132.))
            .px(px(10.)).py(px(8.)).flex().flex_col().gap(px(2.)).rounded(px(8.))
            .bg(sk.card).shadow(pop_shadow()).text_size(px(12.)).line_height(px(16.)).opacity(state.tip_alpha())
            .child(tip_head(run, sk))
            .child(tip_row("Tokens", format_tokens(f64::from(run.tokens)), sk.ink, sk));
        if over {
            tip = tip.child(tip_row("Over by", format_tokens(f64::from(run.tokens) - f64::from(LIMIT)), sk.pink, sk));
        }
        if index > COUNT / 2 {
            tip.right(px((plot_w - (x - 10.)).max(0.)))
        } else {
            tip.left(px(x + 10.))
        }.into_any_element()
    }

    fn tip_head(run: Run, sk: Skin) -> AnyElement {
        div().h(px(16.)).flex().items_center().gap(px(6.)).whitespace_nowrap()
            .font_weight(FontWeight::MEDIUM).text_color(sk.ink)
            .child(div().size(px(7.)).flex_shrink_0().rounded(px(4.)).bg(hue(COLORS[run.model as usize])))
            .child(format!("Run #{}", 1_200 + run.id))
            .child(
                div().font_weight(FontWeight::NORMAL).text_color(sk.muted)
                    .child(format!(" \u{00B7} {}", NAMES[run.model as usize])),
            )
            .into_any_element()
    }

    fn tip_row(label: &str, value: String, color: Hsla, sk: Skin) -> AnyElement {
        div().h(px(16.)).flex().items_center().justify_between().gap(px(12.)).text_color(sk.muted)
            .child(div().child(label.to_string()))
            .child(div().font_weight(FontWeight::MEDIUM).text_color(color).font_features(nums()).child(value))
            .into_any_element()
    }

    fn legend(sk: Skin) -> AnyElement {
        let mut keys = Vec::new();
        for index in 0..NAMES.len() {
            keys.push(legend_key(index, sk));
        }
        div().mt(px(8.)).pl(px(32.)).h(px(16.)).flex().items_center().gap(px(16.)).overflow_hidden()
            .children(keys).into_any_element()
    }

    fn legend_key(index: usize, sk: Skin) -> AnyElement {
        div().flex().flex_shrink_0().items_center().gap(px(6.)).h(px(16.)).max_w(px(140.))
            .overflow_hidden().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).whitespace_nowrap()
            .child(div().size(px(8.)).flex_shrink_0().rounded(px(2.)).bg(hue(COLORS[index])))
            .child(NAMES[index])
            .into_any_element()
    }

    fn clip_mark(bar_w: f32, color: Hsla) -> AnyElement {
        let width = bar_w + 4.;
        canvas(|_, _, _| {}, move |bounds, _, window, _| {
            let x = bounds.origin.x.as_f32();
            let y = bounds.origin.y.as_f32();
            let w = bounds.size.width.as_f32();
            let h = bounds.size.height.as_f32();
            let tan = (-20f32).to_radians().tan();
            let cx = x + w * 0.5;
            let cy = y + h * 0.5;
            let at = |px_x: f32, py: f32| point(px(px_x), px(py + (px_x - cx) * tan));
            let mut path = PathBuilder::fill();
            path.move_to(at(x, cy - 1.));
            path.line_to(at(x + w, cy - 1.));
            path.line_to(at(x + w, cy + 1.));
            path.line_to(at(x, cy + 1.));
            path.close();
            paint(path, color, window);
        })
        .absolute().top(px(3.)).left(px(-2.)).w(px(width)).h(px(6.))
        .into_any_element()
    }

    fn coin(color: Hsla) -> AnyElement {
        canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_coin(bounds, color, window))
            .size(px(16.)).flex_shrink_0().into_any_element()
    }

    fn arrow(color: Hsla) -> AnyElement {
        canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_arrow(bounds, color, window))
            .size(px(14.)).flex_shrink_0().into_any_element()
    }

    fn paint_coin(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
        let s = bounds.size.width.as_f32() / 16.;
        let ox = bounds.origin.x.as_f32();
        let oy = bounds.origin.y.as_f32();
        let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
        let mut path = pen(1.5 * s);
        path.move_to(at(2.75, 5.));
        path.cubic_bezier_to(at(8., 2.5), at(2.75, 3.62), at(5.10, 2.5));
        path.cubic_bezier_to(at(13.25, 5.), at(10.90, 2.5), at(13.25, 3.62));
        path.cubic_bezier_to(at(8., 7.5), at(13.25, 6.38), at(10.90, 7.5));
        path.cubic_bezier_to(at(2.75, 5.), at(5.10, 7.5), at(2.75, 6.38));
        path.move_to(at(2.75, 5.));
        path.line_to(at(2.75, 11.));
        path.cubic_bezier_to(at(8., 13.5), at(2.75, 12.38), at(5.10, 13.5));
        path.cubic_bezier_to(at(13.25, 11.), at(10.90, 13.5), at(13.25, 12.38));
        path.line_to(at(13.25, 5.));
        path.move_to(at(2.75, 8.));
        path.cubic_bezier_to(at(8., 10.5), at(2.75, 9.38), at(5.10, 10.5));
        path.cubic_bezier_to(at(13.25, 8.), at(10.90, 10.5), at(13.25, 9.38));
        paint(path, color, window);
    }

    fn paint_arrow(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
        let s = bounds.size.width.as_f32() / 24.;
        let ox = bounds.origin.x.as_f32();
        let oy = bounds.origin.y.as_f32();
        let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
        let mut path = pen(1.8 * s);
        path.move_to(at(4., 12.));
        path.line_to(at(20., 12.));
        path.move_to(at(20., 12.));
        path.line_to(at(15., 17.));
        path.move_to(at(20., 12.));
        path.line_to(at(15., 7.));
        paint(path, color, window);
    }

    fn pen(width: f32) -> PathBuilder {
        let mut path = PathBuilder::stroke(px(width.max(0.4)));
        if let PathStyle::Stroke(ref mut opt) = path.style {
            opt.line_cap = LineCap::Round;
            opt.line_join = LineJoin::Round;
        }
        path
    }

    fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
        if let Ok(path) = path.build() {
            let fill: Background = color.into();
            window.paint_path(path, fill);
        }
    }
}

pub(super) fn budget_view(
    gallery: &crate::gallery::Gallery,
    cx: &mut Context<crate::gallery::Gallery>,
) -> AnyElement {
    draw::budget_view(gallery, cx)
}
