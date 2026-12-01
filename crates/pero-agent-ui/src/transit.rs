//! Run Transit: a job on its way from Postgres to Supabase.
//!
//! The gallery clock steps 50ms and loops every 17500ms. The demo samples that
//! clock every 200ms; the bar width eases toward the sample over 900ms with
//! cubic-bezier(0.32, 0.72, 0.24, 1). The run is done at 14000ms, and the pill
//! then reads the 846000ms duration. A click sets `auto` false and leaves the
//! clock where it is. Sheen, glow, and the pixel mark keep their own CSS clocks.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;

const LOOP_MS: u32 = 17_500;
const TICK_MS: u32 = 50;
const RUN_MS: f32 = 14_000.;
const SAMPLE_MS: f32 = 200.;
const GLIDE_MS: f32 = 900.;
const TOOK_MS: f32 = 846_000.;
const CARD: f32 = 500.;
const BAR: f32 = 22.;
const AGENT_NAME: &str = "Migrator";
const DELAY_MS: [u64; 9] = [0, 120, 240, 120, 240, 360, 240, 360, 480];
const KAPPA: f32 = 0.552_284_8;

pub(super) struct TransitState {
    born: u32,
    auto: bool,
    from: f32,
    to: f32,
    glide_at: u32,
    bucket: i32,
    hot: bool,
    turn: u32,
}

impl TransitState {
    pub(super) fn new() -> Self {
        Self {
            born: 0,
            auto: true,
            from: 0.,
            to: 0.,
            glide_at: 0,
            bucket: 0,
            hot: false,
            turn: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.born = self.born.saturating_add(TICK_MS);
        let bucket = (self.script() / SAMPLE_MS).floor() as i32;
        if bucket == self.bucket {
            return;
        }
        let shown = self.shown();
        self.bucket = bucket;
        self.from = shown;
        self.to = amount(self.script());
        self.glide_at = self.born;
    }

    fn script(&self) -> f32 {
        (self.born % LOOP_MS) as f32
    }

    fn shown(&self) -> f32 {
        let elapsed = self.born.saturating_sub(self.glide_at) as f32;
        let u = (elapsed / GLIDE_MS).clamp(0., 1.);
        self.from + (self.to - self.from) * glide_ease(u)
    }

    fn stop(&mut self) {
        self.auto = false;
    }

    fn hover(&mut self, hot: bool) {
        if hot == self.hot {
            return;
        }
        self.hot = hot;
        self.turn = self.turn.wrapping_add(1);
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn amount(ms: f32) -> f32 {
    if ms >= RUN_MS {
        return 1.;
    }
    let covered = ms / RUN_MS;
    (covered - (covered * PI).sin() * 0.06).clamp(0., 1.)
}

fn clock(ms: f32) -> String {
    let total = (ms.max(0.) / 1000.).round() as u32;
    if total < 60 {
        return format!("{total}s");
    }
    let minutes = total / 60;
    let seconds = total % 60;
    if minutes < 60 {
        return format!("{minutes}m {seconds:02}s");
    }
    let hours = minutes / 60;
    if hours < 24 {
        format!("{hours}h {:02}m", minutes % 60)
    } else {
        format!("{}d {}h", hours / 24, hours % 24)
    }
}

fn spoken(done: bool, progress: f32, eta: f32) -> String {
    if done {
        return format!(
            "{AGENT_NAME}: Postgres to Supabase, done in {}",
            clock(TOOK_MS)
        );
    }
    let pct = (progress * 100.).round() as u32;
    format!(
        "{AGENT_NAME}: Postgres to Supabase, {pct}%, {} left",
        clock(eta)
    )
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn glide_ease(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

fn css_ease(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..6 {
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

fn half_pulse(t: f32) -> f32 {
    let (u, rising) = if t < 0.5 {
        (t * 2., true)
    } else {
        ((t - 0.5) * 2., false)
    };
    let eased = bez(u, 0.42, 0., 0.58, 1.);
    if rising {
        eased
    } else {
        1. - eased
    }
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let av = ((a >> shift) & 255) as f32;
        let bv = ((b >> shift) & 255) as f32;
        ((av + (bv - av) * t).round() as u32) & 255
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

// Pixel mark for agent id "migrator": symmetric cells with at least five on.
const MARK: [bool; 9] = [true, false, true, true, true, true, true, false, true];

struct Skin {
    clean: bool,
    frame: Hsla,
    card: Hsla,
    strong: Hsla,
    strong_bits: u32,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    pad: f32,
    radius: f32,
    panel: f32,
    btn: f32,
    font: f32,
    title: FontWeight,
    value: FontWeight,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let c = |light: u32, solid: u32| hue(if clean { light } else { solid });
    let n = |light: f32, solid: f32| if clean { light } else { solid };
    let weight = if clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    Skin {
        clean,
        frame: c(0x00000005, 0xf0f0f0ff),
        card: hue(0xffffffff),
        strong: c(0x000000ff, 0x171717ff),
        strong_bits: if clean { 0x000000ff } else { 0x171717ff },
        ink: c(0x000000e0, 0x171717ff),
        text: c(0x0000009c, 0x6b6b6bff),
        muted: c(0x00000073, 0x8a8a8aff),
        faint: c(0x00000045, 0xb8b8b8ff),
        line: c(0x0000000f, 0xecececff),
        pad: n(2., 4.),
        radius: n(12., 16.),
        panel: n(10., 12.),
        btn: n(6., 999.),
        font: n(13., 14.),
        title: weight,
        value: weight,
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

fn stop(gallery: &mut Gallery, cx: &mut Context<Gallery>) {
    gallery.transit.stop();
    cx.notify();
}

pub(super) fn transit_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(gallery.look);
    let ms = gallery.transit.script();
    let logical = amount((ms / SAMPLE_MS).floor() * SAMPLE_MS);
    let done = ms >= RUN_MS;
    let shown = if cx.reduce_motion() {
        logical
    } else {
        gallery.transit.shown()
    };
    let eta = TOOK_MS * (1. - logical);
    let (label, value, value_color) = if done {
        ("DONE", clock(TOOK_MS).to_ascii_uppercase(), hue(0x007d2ee0))
    } else {
        ("ETA", clock(eta).to_ascii_uppercase(), hue(0xee3e9eff))
    };
    let hot = gallery.transit.hot;
    let turn = gallery.transit.turn;
    let head = head(&sk, hot, turn, cx);
    let body = body(
        &sk,
        label,
        &value,
        value_color,
        done,
        logical,
        shown,
        eta,
        cx,
    );
    frame(&sk, head, body, cx)
}

fn frame(
    sk: &Skin,
    head: impl IntoElement,
    body: impl IntoElement,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut el = div()
        .id("run-transit")
        .w(px(CARD))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .p(px(sk.pad))
        .rounded(px(sk.radius))
        .bg(sk.frame)
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(sk.text)
        .on_click(cx.listener(|gallery, _, _, cx| stop(gallery, cx)))
        .child(head)
        .child(body);
    if sk.clean {
        el = el.shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line)
            .spread_radius(px(0.5))
            .inset()]);
    }
    el.into_any_element()
}

fn head(sk: &Skin, hot: bool, turn: u32, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .h(px(48.))
        .pl(px(12.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(icon(sk))
        .child(title(sk))
        .child(open_button(sk, hot, turn, cx))
        .into_any_element()
}

fn icon(sk: &Skin) -> impl IntoElement {
    div()
        .size(px(28.))
        .flex_shrink_0()
        .rounded(px(8.))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .justify_center()
        .child(route_icon(hue(0x14b3f0ff)))
}

fn title(sk: &Skin) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(sk.title)
        .text_color(sk.strong)
        .whitespace_nowrap()
        .text_ellipsis()
        .child("Customer migration")
}

fn open_button(sk: &Skin, hot: bool, turn: u32, cx: &mut Context<Gallery>) -> AnyElement {
    let ink = sk.strong_bits;
    let btn = div()
        .id("run-transit-open")
        .h(px(28.))
        .pl(px(10.))
        .pr(px(8.))
        .flex_shrink_0()
        .rounded(px(sk.btn))
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .on_hover(cx.listener(|gallery, on: &bool, _, cx| {
            gallery.transit.hover(*on);
            cx.notify();
        }))
        .on_click(cx.listener(|gallery, _, _, cx| stop(gallery, cx)))
        .child(open_word(sk))
        .child(arrow(hot, turn, sk.muted));
    if turn == 0 {
        return btn.bg(hue(0xffffffff)).into_any_element();
    }
    btn.with_animation(
        format!("rtr-open-{turn}"),
        Animation::new(Duration::from_millis(160)).with_easing(css_ease),
        move |el, t| {
            let k = if hot { t } else { 1. - t };
            el.bg(hue(mix(0xffffffff, ink, 0.04 * k)))
        },
    )
    .into_any_element()
}

fn open_word(sk: &Skin) -> impl IntoElement {
    div()
        .h(px(28.))
        .line_height(px(28.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.strong)
        .text_center()
        .whitespace_nowrap()
        .child("Open")
}

fn body(
    sk: &Skin,
    label: &'static str,
    value: &str,
    value_color: Hsla,
    done: bool,
    logical: f32,
    shown: f32,
    eta: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    div()
        .id("run-transit-panel")
        .h(px(150.))
        .px(px(18.))
        .rounded(px(sk.panel))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(18.))
        .on_click(cx.listener(|gallery, _, _, cx| stop(gallery, cx)))
        .child(ends(sk, label, value, value_color, done))
        .child(bar(
            sk,
            logical,
            shown,
            done,
            &spoken(done, logical, eta),
            cx,
        ))
        .into_any_element()
}

fn ends(
    sk: &Skin,
    label: &'static str,
    value: &str,
    value_color: Hsla,
    done: bool,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .min_w_0()
        .child(place(sk, "Postgres", "prod-eu-1", false))
        .child(way(sk, label, value, value_color, done))
        .child(place(sk, "Supabase", "eu-central-1", true))
}

fn place(sk: &Skin, code: &'static str, label: &'static str, end: bool) -> impl IntoElement {
    let mut col = div().min_w_0().flex().flex_col();
    if end {
        col = col.items_end();
    }
    col.child(place_line(code, 18., 24., sk.value, sk.strong, end))
        .child(place_line(
            label,
            12.,
            16.,
            FontWeight::NORMAL,
            sk.muted,
            end,
        ))
}

fn place_line(
    text: &'static str,
    size: f32,
    line: f32,
    weight: FontWeight,
    color: Hsla,
    end: bool,
) -> impl IntoElement {
    let mut el = div()
        .min_w_0()
        .overflow_hidden()
        .text_size(px(size))
        .line_height(px(line))
        .font_weight(weight)
        .text_color(color)
        .whitespace_nowrap()
        .text_ellipsis();
    if end {
        el = el.text_right();
    }
    el.child(text)
}

fn way(
    sk: &Skin,
    label: &'static str,
    value: &str,
    value_color: Hsla,
    done: bool,
) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .h(px(24.))
        .relative()
        .px(px(14.))
        .flex()
        .items_center()
        .justify_center()
        .child(hairline(sk.faint))
        .child(pill(sk, label, value, value_color, done))
}

fn hairline(faint: Hsla) -> impl IntoElement {
    let clear = faint.opacity(0.);
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .top(px(12.))
        .h(px(0.5))
        .flex()
        .child(h_ramp(clear, faint).w(relative(0.3)))
        .child(div().flex_1().h(px(0.5)).bg(faint))
        .child(h_ramp(faint, clear).w(relative(0.3)))
}

fn h_ramp(from: Hsla, to: Hsla) -> Div {
    div().h(px(0.5)).bg(linear_gradient(
        90.,
        linear_color_stop(from, 0.),
        linear_color_stop(to, 1.),
    ))
}

fn pill(
    sk: &Skin,
    label: &'static str,
    value: &str,
    value_color: Hsla,
    done: bool,
) -> impl IntoElement {
    div()
        .relative()
        .h(px(22.))
        .px(px(8.))
        .rounded(px(sk.btn))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .overflow_hidden()
        .child(pill_text(label, sk.ink, false))
        .child(pill_text("·", sk.faint, false))
        .child(pill_text(value, value_color, true))
        .with_animation(
            if done {
                "rtr-pill-done"
            } else {
                "rtr-pill-run"
            },
            Animation::new(Duration::from_millis(260)).with_easing(glide_ease),
            |el, t| el.top(px(2. * (1. - t))).opacity(t.max(0.001)),
        )
}

fn pill_text(text: &str, color: Hsla, tabular: bool) -> Div {
    let mut el = div()
        .h(px(22.))
        .line_height(px(22.))
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .text_center()
        .whitespace_nowrap();
    if tabular {
        el = el.font_features(nums());
    }
    el.child(text.to_string())
}

fn bar(
    sk: &Skin,
    logical: f32,
    shown: f32,
    done: bool,
    label: &str,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let track = CARD - sk.pad * 2. - 36.;
    let width = (track * shown).max(BAR);
    let pct = f64::from((logical * 100.).round() as u32);
    div()
        .id("run-transit-bar")
        .relative()
        .h(px(BAR))
        .rounded(px(BAR / 2.))
        .bg(hue(0x00000009))
        .shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line)
            .spread_radius(px(0.5))
            .inset()])
        .role(Role::ProgressIndicator)
        .aria_label(label.to_string())
        .aria_min_numeric_value(0.)
        .aria_max_numeric_value(100.)
        .aria_numeric_value(pct)
        .on_click(cx.listener(|gallery, _, _, cx| stop(gallery, cx)))
        .child(fill(width, logical, !done))
}

fn fill(width: f32, logical: f32, running: bool) -> AnyElement {
    let span = width / logical.max(0.05);
    let mut clip = div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .top(px(0.))
        .bottom(px(0.))
        .rounded(px(BAR / 2.))
        .overflow_hidden()
        .child(bands(span))
        .child(fill_ring());
    if running {
        clip = clip.child(sheen(width));
    }
    div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .h(px(BAR))
        .w(px(width))
        .rounded(px(BAR / 2.))
        .shadow(vec![BoxShadow::new(
            px(0.),
            px(0.),
            hue(0x0190feff).opacity(0.55),
        )
        .blur_radius(px(12.))
        .spread_radius(px(-2.))])
        .child(clip.child(head_mark(running)))
        .into_any_element()
}

fn bands(span: f32) -> impl IntoElement {
    let mid = span * 0.55;
    div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .h(px(BAR))
        .w(px(span))
        .flex()
        .child(
            color_ramp(0x14b3f0ff, 0x0190feff)
                .w(px(mid))
                .h(px(BAR))
                .flex_shrink_0(),
        )
        .child(
            color_ramp(0x0190feff, 0xa651f0ff)
                .w(px((span - mid).max(0.)))
                .h(px(BAR))
                .flex_shrink_0(),
        )
}

fn color_ramp(from: u32, to: u32) -> Div {
    div().bg(linear_gradient(
        90.,
        linear_color_stop(hue(from), 0.),
        linear_color_stop(hue(to), 1.),
    ))
}

fn fill_ring() -> impl IntoElement {
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .top(px(0.))
        .bottom(px(0.))
        .rounded(px(BAR / 2.))
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(0x0000000f))
            .spread_radius(px(0.5))
            .inset()])
}

fn sheen(width: f32) -> AnyElement {
    let band = width * 0.88;
    let half = band * 0.5;
    let peak = hue(0xffffffff).opacity(0.45);
    let clear = peak.opacity(0.);
    div()
        .absolute()
        .top(px(0.))
        .h(px(BAR))
        .w(px(band))
        .flex()
        .child(div().w(px(half)).h(px(BAR)).bg(linear_gradient(
            90.,
            linear_color_stop(clear, 0.),
            linear_color_stop(peak, 1.),
        )))
        .child(div().w(px(half)).h(px(BAR)).bg(linear_gradient(
            90.,
            linear_color_stop(peak, 0.),
            linear_color_stop(clear, 1.),
        )))
        .with_animation(
            "rtr-sweep",
            Animation::new(Duration::from_millis(2200)).repeat(),
            move |el, t| el.left(px(width * (-0.78 + 2.88 * t))),
        )
        .into_any_element()
}

fn head_mark(running: bool) -> impl IntoElement {
    div()
        .absolute()
        .top(px(0.))
        .right(px(0.))
        .size(px(BAR))
        .flex()
        .items_center()
        .justify_center()
        .child(glow(running))
        .child(mark(running))
}

fn glow(running: bool) -> AnyElement {
    let disc = div()
        .absolute()
        .rounded(px(99.))
        .bg(hue(0xffffffff).opacity(0.22));
    if !running {
        return disc
            .left(px(3.))
            .top(px(3.))
            .size(px(16.))
            .into_any_element();
    }
    disc.with_animation(
        "rtr-glow",
        Animation::new(Duration::from_millis(1600)).repeat(),
        |el, t| {
            let k = half_pulse(t);
            let side = 16. * (0.85 + 0.25 * k);
            el.size(px(side))
                .left(px(11. - side * 0.5))
                .top(px(11. - side * 0.5))
                .opacity(0.4 + 0.6 * k)
        },
    )
    .into_any_element()
}

fn mark(busy: bool) -> impl IntoElement {
    let bits = MARK;
    let mut rows = Vec::new();
    for row in 0..3 {
        let mut cells = Vec::new();
        for col in 0..3 {
            cells.push(pixel(row * 3 + col, bits[row * 3 + col], busy));
        }
        rows.push(div().flex().gap(px(1.)).children(cells).into_any_element());
    }
    div()
        .size(px(12.))
        .flex()
        .items_center()
        .justify_center()
        .child(div().flex().flex_col().gap(px(1.)).children(rows))
}

fn pixel(index: usize, on: bool, busy: bool) -> AnyElement {
    let mut dot = div().size(px(2.5)).rounded(px(0.6));
    if !on {
        return dot.into_any_element();
    }
    dot = dot.bg(hue(0xffffffff));
    if !busy {
        return dot.into_any_element();
    }
    let delay = DELAY_MS[index];
    if delay == 0 {
        return dot
            .with_animation(
                format!("rtr-px-{index}"),
                Animation::new(Duration::from_millis(1_200)).repeat(),
                |el, t| el.opacity(1. - 0.75 * half_pulse(t)),
            )
            .into_any_element();
    }
    dot.with_animations(
        format!("rtr-px-{index}"),
        vec![
            Animation::new(Duration::from_millis(delay)),
            Animation::new(Duration::from_millis(1_200)).repeat(),
        ],
        |el, step, t| {
            if step == 0 {
                el.opacity(1.)
            } else {
                el.opacity(1. - 0.75 * half_pulse(t))
            }
        },
    )
    .into_any_element()
}

fn arrow(hot: bool, turn: u32, color: Hsla) -> AnyElement {
    let icon = arrow_icon(color);
    if turn == 0 {
        return icon;
    }
    div()
        .relative()
        .size(px(14.))
        .flex_shrink_0()
        .child(icon)
        .with_animation(
            format!("rtr-arrow-{turn}"),
            Animation::new(Duration::from_millis(200)).with_easing(glide_ease),
            move |el, t| el.left(px(if hot { 2. * t } else { 2. * (1. - t) })),
        )
        .into_any_element()
}

fn route_icon(color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let scale = bounds.size.width.as_f32() / 16.;
            paint_route(
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                scale,
                color,
                window,
            );
        },
    )
    .size(px(16.))
    .into_any_element()
}

fn arrow_icon(color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let scale = bounds.size.width.as_f32() / 24.;
            paint_arrow(
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                scale,
                color,
                window,
            );
        },
    )
    .size(px(14.))
    .into_any_element()
}

fn paint_route(ox: f32, oy: f32, scale: f32, color: Hsla, window: &mut Window) {
    for (cx, cy) in [(3.5, 12.5), (12.5, 3.5)] {
        let mut disc = PathBuilder::fill();
        ellipse(&mut disc, ox, oy, scale, cx, cy, 2., 2.);
        paint(disc, color, window);
    }
    let mut path = stroke(1.4 * scale);
    path.move_to(at(ox, oy, scale, 5.5, 12.5));
    path.line_to(at(ox, oy, scale, 10., 12.5));
    // Semicircle through the right, then through the left. SVG sweep 0, then 1.
    curve(
        &mut path, ox, oy, scale, 12.25, 10.25, 11.243, 12.5, 12.25, 11.493,
    );
    curve(&mut path, ox, oy, scale, 10., 8., 12.25, 9.007, 11.243, 8.);
    path.line_to(at(ox, oy, scale, 6., 8.));
    curve(&mut path, ox, oy, scale, 3.75, 5.75, 4.757, 8., 3.75, 6.993);
    curve(&mut path, ox, oy, scale, 6., 3.5, 3.75, 4.507, 4.757, 3.5);
    path.line_to(at(ox, oy, scale, 10.5, 3.5));
    paint(path, color.opacity(0.55), window);
}

fn paint_arrow(ox: f32, oy: f32, scale: f32, color: Hsla, window: &mut Window) {
    for (x0, y0, x1, y1) in [
        (4., 12., 20., 12.),
        (20., 12., 15., 17.),
        (20., 12., 15., 7.),
    ] {
        let mut path = stroke(1.8 * scale);
        path.move_to(at(ox, oy, scale, x0, y0));
        path.line_to(at(ox, oy, scale, x1, y1));
        paint(path, color, window);
    }
}

fn ellipse(
    path: &mut PathBuilder,
    ox: f32,
    oy: f32,
    scale: f32,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
) {
    let kx = rx * KAPPA;
    let ky = ry * KAPPA;
    path.move_to(at(ox, oy, scale, cx + rx, cy));
    path.cubic_bezier_to(
        at(ox, oy, scale, cx, cy + ry),
        at(ox, oy, scale, cx + rx, cy + ky),
        at(ox, oy, scale, cx + kx, cy + ry),
    );
    path.cubic_bezier_to(
        at(ox, oy, scale, cx - rx, cy),
        at(ox, oy, scale, cx - kx, cy + ry),
        at(ox, oy, scale, cx - rx, cy + ky),
    );
    path.cubic_bezier_to(
        at(ox, oy, scale, cx, cy - ry),
        at(ox, oy, scale, cx - rx, cy - ky),
        at(ox, oy, scale, cx - kx, cy - ry),
    );
    path.cubic_bezier_to(
        at(ox, oy, scale, cx + rx, cy),
        at(ox, oy, scale, cx + kx, cy - ry),
        at(ox, oy, scale, cx + rx, cy - ky),
    );
    path.close();
}

fn curve(
    path: &mut PathBuilder,
    ox: f32,
    oy: f32,
    scale: f32,
    x: f32,
    y: f32,
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
) {
    path.cubic_bezier_to(
        at(ox, oy, scale, x, y),
        at(ox, oy, scale, ax, ay),
        at(ox, oy, scale, bx, by),
    );
}

fn at(ox: f32, oy: f32, scale: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x * scale), px(oy + y * scale))
}

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
