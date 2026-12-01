//! Agent Time Split — where one agent's week went, matching the affectUI preview.
//!
//! Gallery ticks are 50ms. The demo steps one frame every 1400ms and loops after
//! 60. While `frame % 10 >= 7`, Working holds still, its live tick goes quiet, and
//! those minutes move onto Waiting on you. A click sets `auto` false.
//!
//! Clean (`.ui-atsc`) is the hairline tray, 13px type, and the 6px button.
//! Default (`.ui-ats`) is the gray tray, 14px semibold totals, and the pill button.
//! The script is the same. Ticks grow as height plus opacity; GPUI has no scale.

use std::cell::Cell;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;

const TICK_MS: u32 = 50;
const FRAME_MS: u32 = 1_400;
const FRAMES: u32 = 60;
const TICKS: usize = 60;
const MINUTE: f64 = 60_000.;
const WIDTH: f32 = 500.;
const PANEL: f32 = 150.;
const TICK_H: f32 = 20.;
const GROW_MS: f32 = 420.;
const STAGGER_MS: f32 = 9.;
const SHINE_MS: u64 = 1_300;
const FADE_MS: u64 = 200;
const COLOR_MS: u64 = 160;
const ARROW_MS: u64 = 200;
const HOT_MS: u64 = 160;

const NAMES: [&str; 4] = ["Working", "Tool calls", "Waiting on you", "Idle"];
const COLORS: [u32; 4] = [0x0190_feff, 0xa651_f0ff, 0xee3e_9eff, 0xe8b0_00ff];
const OFF: u32 = 0x0000_000f;
const ICON: u32 = 0xa651_f0ff;
const CARD: u32 = 0xffff_ffff;

const CLOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none"><circle cx="8" cy="9" r="5.25" stroke="currentColor" stroke-width="1.5"/><path d="M8 6.5V9l1.6 1.2M6.5 1.75h3M12.2 4.3l.9-.9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
const ARROW: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M20 12L4 12M20 12L15 17M20 12L15 7" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

pub(super) struct TimeSplitState {
    auto: bool,
    frame_ms: u32,
    picked: Option<usize>,
    /// Focus at the start of the hover transition currently on screen.
    prev_picked: Option<usize>,
    pick_wave: u32,
    /// Set when `picked` changes, cleared once the view has read that change.
    /// A leave and an enter in the same turn keep the original `prev_picked`.
    pick_dirty: Cell<bool>,
    open_hot: bool,
    arrow_gen: u32,
}

impl TimeSplitState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            frame_ms: 0,
            picked: None,
            prev_picked: None,
            pick_wave: 0,
            pick_dirty: Cell::new(false),
            open_hot: false,
            arrow_gen: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        if self.auto {
            self.frame_ms = self.frame_ms.saturating_add(TICK_MS);
        }
    }

    fn hover_part(&mut self, index: usize, on: bool) {
        let next = if on {
            Some(index)
        } else if self.picked == Some(index) {
            None
        } else {
            self.picked
        };
        if next == self.picked {
            return;
        }
        if !self.pick_dirty.get() {
            self.prev_picked = self.picked;
            self.pick_dirty.set(true);
        }
        self.picked = next;
        self.pick_wave = self.pick_wave.wrapping_add(1);
    }

    fn set_open(&mut self, hot: bool) {
        if hot == self.open_hot {
            return;
        }
        self.open_hot = hot;
        self.arrow_gen = self.arrow_gen.wrapping_add(1);
    }

    fn stop(&mut self) {
        self.auto = false;
    }
}

#[derive(Clone, Copy)]
enum Column {
    Slice(usize),
    Off,
    Blank,
}

struct Skin {
    clean: bool,
    frame: Hsla,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    line: Hsla,
    pad: f32,
    radius: f32,
    panel: f32,
    btn: f32,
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

fn ink_rgb(clean: bool) -> u32 {
    if clean { 0x0000_00e0 } else { 0x1717_17ff }
}

fn muted_rgb(clean: bool) -> u32 {
    if clean { 0x0000_0073 } else { 0x8a8a_8aff }
}

fn strong_rgb(clean: bool) -> u32 {
    if clean { 0x0000_00ff } else { 0x1717_17ff }
}

/// Cubic bezier (0.32, 0.72, 0.24, 1) from the stylesheet.
fn ease_out(t: f32) -> f32 {
    curve(t, 0.32, 0.72, 0.24, 1.)
}

/// CSS `ease`: cubic-bezier(0.25, 0.1, 0.25, 1).
fn css_ease(t: f32) -> f32 {
    curve(t, 0.25, 0.1, 0.25, 1.)
}

fn curve(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut lo = 0.;
    let mut hi = 1.;
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        if bez(mid, x1, x2) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    bez((lo + hi) * 0.5, y1, y2)
}

fn bez(u: f32, a: f32, b: f32) -> f32 {
    let v = 1. - u;
    3. * v * v * u * a + 3. * v * u * u * b + u * u * u
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let av = ((a >> shift) & 255) as f32;
        let bv = ((b >> shift) & 255) as f32;
        ((av + (bv - av) * t).round() as u32) & 255
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let c = |clean_color, default_color| hue(if clean { clean_color } else { default_color });
    Skin {
        clean,
        frame: c(0x0000_0005, 0xf0f0_f0ff),
        card: hue(CARD),
        strong: hue(strong_rgb(clean)),
        ink: hue(ink_rgb(clean)),
        text: c(0x0000_009c, 0x6b6b_6bff),
        muted: hue(muted_rgb(clean)),
        line: c(0x0000_000f, 0xecec_ecff),
        pad: if clean { 2. } else { 4. },
        radius: if clean { 12. } else { 16. },
        panel: if clean { 10. } else { 12. },
        btn: if clean { 6. } else { 999. },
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

/// Frame clock from the demo. A paused decade freezes Working at the last live
/// frame and hands `(frame % 10 - 6) * 6` minutes to Waiting on you.
fn slices(frame: u32) -> ([f64; 4], bool) {
    let paused = frame % 10 >= 7;
    let bump = if paused {
        f64::from(frame % 10 - 6)
    } else {
        0.
    };
    let n = f64::from(frame);
    let work = 88_080_000. + n * 7. * MINUTE - bump * 7. * MINUTE;
    let tools = 22_320_000. + n * 3. * MINUTE;
    let wait = 38_460_000. + f64::from(frame / 10) * 18. * MINUTE + bump * 6. * MINUTE;
    ([work, tools, wait, 13_140_000.], !paused)
}

/// Largest remainder, with every non-zero part kept to at least one tick.
/// The same two-pass cap as the component: extras first, then trim the largest.
fn spread(ms: [f64; 4]) -> [usize; 4] {
    let total = ms.iter().sum::<f64>();
    if total <= 0. {
        return [0; 4];
    }
    let exact = ms.map(|value| value / total * TICKS as f64);
    let mut count = [0usize; 4];
    for i in 0..4 {
        if ms[i] > 0. {
            count[i] = (exact[i].floor() as usize).max(1);
        }
    }
    let mut left = TICKS as i32 - count.iter().sum::<usize>() as i32;
    let mut order = [0usize, 1, 2, 3];
    order.sort_by(|&a, &b| {
        let fa = exact[a] - exact[a].floor();
        let fb = exact[b] - exact[b].floor();
        fb.total_cmp(&fa)
    });
    let mut step = 0;
    while left > 0 && step < order.len() * 2 {
        let i = order[step % order.len()];
        if ms[i] > 0. {
            count[i] += 1;
            left -= 1;
        }
        step += 1;
    }
    while left < 0 {
        let mut slot = 0;
        for i in 1..4 {
            if count[i] > count[slot] {
                slot = i;
            }
        }
        if count[slot] == 0 {
            break;
        }
        count[slot] -= 1;
        left += 1;
    }
    count
}

fn columns(counts: [usize; 4]) -> Vec<Column> {
    if counts.iter().all(|count| *count == 0) {
        return vec![Column::Off; TICKS];
    }
    let mut out = Vec::with_capacity(TICKS);
    for slice in 0..4 {
        for _ in 0..counts[slice] {
            if out.len() == TICKS {
                return out;
            }
            out.push(Column::Slice(slice));
        }
    }
    out.resize(TICKS, Column::Blank);
    out
}

fn dur(ms: f64) -> String {
    let t = (ms.max(0.) / 1000.).round() as i32;
    if t < 60 {
        return format!("{t}s");
    }
    let minutes = t / 60;
    if minutes < 60 {
        return format!("{minutes}m {:02}s", t % 60);
    }
    let hours = minutes / 60;
    if hours < 100 {
        format!("{hours}h {:02}m", minutes % 60)
    } else {
        format!("{}d {:02}h", hours / 24, hours % 24)
    }
}

fn share(ms: f64, total: f64) -> String {
    if total <= 0. {
        return "0".into();
    }
    if ms > 0. && ms / total < 0.01 {
        return "<1".into();
    }
    format!("{}", (ms / total * 100.).round() as i32)
}

fn glyph(data: &str, size: f32, color: Hsla) -> AnyElement {
    svg()
        .data(data.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(color)
        .into_any_element()
}

fn fade_opacity<E>(el: E, id: String, from: f32, to: f32) -> AnyElement
where
    E: Styled + IntoElement + 'static,
{
    if (from - to).abs() < 0.001 {
        return el.opacity(to).into_any_element();
    }
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(FADE_MS)).with_easing(css_ease),
        move |el, t| el.opacity(from + (to - from) * t),
    )
    .into_any_element()
}

fn dim_of(focus: Option<usize>, slice: Option<usize>) -> bool {
    match (focus, slice) {
        (Some(on), Some(slice)) => on != slice,
        (Some(_), None) => true,
        _ => false,
    }
}

pub(super) fn timesplit_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(gallery.look);
    let frame = (gallery.time_split.frame_ms / FRAME_MS) % FRAMES;
    let picked = gallery.time_split.picked;
    let prev = gallery.time_split.prev_picked;
    let wave = gallery.time_split.pick_wave;
    let hot = gallery.time_split.open_hot;
    let arrow_gen = gallery.time_split.arrow_gen;
    gallery.time_split.pick_dirty.set(false);
    let (ms, live) = slices(frame);
    let total = ms.iter().sum::<f64>();
    let counts = spread(ms);
    let live_at = (live && counts[0] > 0).then_some(counts[0] - 1);
    let head_el = head(&sk, hot, arrow_gen, cx);
    let body = panel(&sk)
        .child(summary(&sk, total, picked, prev, wave))
        .child(strip(&counts, live_at, picked, prev, wave))
        .child(parts(&sk, ms, total, picked, prev, wave, cx));
    tray(&sk, head_el, body, cx)
}

fn tray(
    sk: &Skin,
    head_el: impl IntoElement,
    body: impl IntoElement,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut el = div()
        .id("time-split")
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
        .text_color(sk.text)
        .on_click(cx.listener(|gallery, _, _, cx| {
            gallery.time_split.stop();
            cx.notify();
        }))
        .child(head_el)
        .child(body);
    if sk.clean {
        el = el.shadow(vec![
            BoxShadow::new(px(0.), px(0.), sk.line)
                .spread_radius(px(0.5))
                .inset(),
        ]);
    }
    el.into_any_element()
}

fn panel(sk: &Skin) -> Div {
    div()
        .h(px(PANEL))
        .px(px(18.))
        .rounded(px(sk.panel))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(12.))
}

fn head(sk: &Skin, hot: bool, arrow_gen: u32, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .h(px(48.))
        .pl(px(12.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(icon(sk))
        .child(title(sk))
        .child(open_button(sk, hot, arrow_gen, cx))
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
        .child(glyph(CLOCK, 16., hue(ICON)))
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
        .child("Support agent this week")
}

fn open_button(sk: &Skin, hot: bool, arrow_gen: u32, cx: &mut Context<Gallery>) -> AnyElement {
    let btn = div()
        .id("time-open")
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
            gallery.time_split.set_open(*on);
            cx.notify();
        }))
        .on_click(cx.listener(|gallery, _, _, cx| {
            gallery.time_split.stop();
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
                .child("Open"),
        )
        .child(arrow(hot, arrow_gen, sk.muted));
    hot_fill(btn, sk.clean, hot, arrow_gen)
}

fn hot_fill(el: Stateful<Div>, clean: bool, hot: bool, arrow_gen: u32) -> AnyElement {
    let ink = strong_rgb(clean);
    if arrow_gen == 0 {
        return el.bg(hue(CARD)).into_any_element();
    }
    let from = if hot { 0. } else { 1. };
    let to = if hot { 1. } else { 0. };
    el.with_animation(
        format!("time-open-bg-{arrow_gen}"),
        Animation::new(Duration::from_millis(HOT_MS)).with_easing(css_ease),
        move |el, t| {
            let amount = 0.04 * (from + (to - from) * t);
            el.bg(hue(mix(CARD, ink, amount)))
        },
    )
    .into_any_element()
}

fn arrow(hot: bool, arrow_gen: u32, color: Hsla) -> AnyElement {
    let icon = glyph(ARROW, 14., color);
    if arrow_gen == 0 {
        return icon;
    }
    let from = if hot { 0. } else { 2. };
    let to = if hot { 2. } else { 0. };
    div()
        .relative()
        .size(px(14.))
        .flex_shrink_0()
        .child(icon)
        .with_animation(
            format!("time-arrow-{arrow_gen}"),
            Animation::new(Duration::from_millis(ARROW_MS)).with_easing(ease_out),
            move |el, t| el.left(px(from + (to - from) * t)),
        )
        .into_any_element()
}

fn summary(
    sk: &Skin,
    total: f64,
    picked: Option<usize>,
    prev: Option<usize>,
    wave: u32,
) -> AnyElement {
    let mut legend = Vec::with_capacity(4);
    for index in 0..4 {
        legend.push(legend_item(sk, index, picked, prev, wave));
    }
    let label = if total > 0. {
        dur(total)
    } else {
        "No time yet".to_string()
    };
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .min_w_0()
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_size(px(18.))
                .line_height(px(24.))
                .font_weight(sk.value)
                .text_color(sk.strong)
                .font_features(nums())
                .whitespace_nowrap()
                .text_ellipsis()
                .child(label),
        )
        .child(
            div()
                .ml_auto()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(14.))
                .children(legend),
        )
        .into_any_element()
}

fn legend_item(
    sk: &Skin,
    index: usize,
    picked: Option<usize>,
    prev: Option<usize>,
    wave: u32,
) -> AnyElement {
    let was = prev.is_some() && prev != Some(index);
    let now = picked.is_some() && picked != Some(index);
    let row = div()
        .h(px(16.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .size(px(8.))
                .flex_shrink_0()
                .rounded(px(2.))
                .bg(hue(COLORS[index])),
        )
        .child(legend_label(sk, index, picked, prev, wave));
    fade_opacity(
        row,
        format!("time-legend-{wave}-{index}"),
        if was { 0.4 } else { 1. },
        if now { 0.4 } else { 1. },
    )
}

fn legend_label(
    sk: &Skin,
    index: usize,
    picked: Option<usize>,
    prev: Option<usize>,
    wave: u32,
) -> AnyElement {
    let from = if prev == Some(index) {
        ink_rgb(sk.clean)
    } else {
        muted_rgb(sk.clean)
    };
    let to = if picked == Some(index) {
        ink_rgb(sk.clean)
    } else {
        muted_rgb(sk.clean)
    };
    let label = div()
        .h(px(16.))
        .flex_shrink_0()
        .text_size(px(12.))
        .line_height(px(16.))
        .whitespace_nowrap()
        .child(NAMES[index]);
    if from == to {
        return label.text_color(hue(to)).into_any_element();
    }
    label
        .with_animation(
            format!("time-legend-ink-{wave}-{index}"),
            Animation::new(Duration::from_millis(COLOR_MS)).with_easing(css_ease),
            move |el, t| el.text_color(hue(mix(from, to, t))),
        )
        .into_any_element()
}

fn strip(
    counts: &[usize; 4],
    live_at: Option<usize>,
    picked: Option<usize>,
    prev: Option<usize>,
    wave: u32,
) -> AnyElement {
    let cols = columns(*counts);
    let mut slots = Vec::with_capacity(TICKS);
    for (index, column) in cols.into_iter().enumerate() {
        slots.push(tick_slot(index, column, live_at, picked, prev, wave));
    }
    div()
        .h(px(TICK_H))
        .flex()
        .items_end()
        .gap(px(2.))
        .children(slots)
        .into_any_element()
}

fn tick_slot(
    index: usize,
    column: Column,
    live_at: Option<usize>,
    picked: Option<usize>,
    prev: Option<usize>,
    wave: u32,
) -> AnyElement {
    let (color, slice) = match column {
        Column::Blank => {
            return div().flex_1().min_w_0().h(px(TICK_H)).into_any_element();
        }
        Column::Off => (OFF, None),
        Column::Slice(slice) => (COLORS[slice], Some(slice)),
    };
    let slot = div()
        .flex_1()
        .min_w_0()
        .h(px(TICK_H))
        .flex()
        .flex_col()
        .justify_end()
        .child(tick_bar(index, color, live_at == Some(index)));
    let from = if dim_of(prev, slice) { 0.22 } else { 1. };
    let to = if dim_of(picked, slice) { 0.22 } else { 1. };
    fade_opacity(slot, format!("time-tick-{wave}-{index}"), from, to)
}

fn tick_bar(index: usize, color: u32, live: bool) -> AnyElement {
    let delay = index as f32 * STAGGER_MS;
    let total = delay + GROW_MS;
    let mut bar = div()
        .w_full()
        .relative()
        .overflow_hidden()
        .rounded(px(1.5))
        .bg(hue(color));
    if live {
        bar = bar.child(shine(index));
    }
    bar.with_animation(
        format!("time-grow-{index}"),
        Animation::new(Duration::from_millis(total as u64)),
        move |el, t| {
            let grown = grow_at(t, delay, total);
            el.h(px(TICK_H * (0.2 + 0.8 * grown)))
                .opacity(grown.max(0.001))
        },
    )
    .into_any_element()
}

fn grow_at(t: f32, delay: f32, total: f32) -> f32 {
    let ms = t * total;
    if ms <= delay {
        0.
    } else {
        ease_out(((ms - delay) / GROW_MS).clamp(0., 1.))
    }
}

/// Two stacked sheens so the sweep matches a repeating 300% gradient.
/// Offset runs from -40px to +40px across the 20px tick; the strip sits one
/// tile above that, which is the CSS background-position 100% → -100%.
fn shine(index: usize) -> AnyElement {
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .h(px(120.))
        .flex()
        .flex_col()
        .child(sheen())
        .child(sheen())
        .with_animation(
            format!("time-shine-{index}"),
            Animation::new(Duration::from_millis(SHINE_MS)).repeat(),
            |el, t| el.top(px(-100. + 80. * t)),
        )
        .into_any_element()
}

fn sheen() -> impl IntoElement {
    let clear = hue(0xffff_ff00);
    let peak = hue(0xffff_ffd9);
    div()
        .h(px(60.))
        .w_full()
        .flex()
        .flex_col()
        .child(wash(peak, clear))
        .child(wash(clear, peak))
}

fn wash(from: Hsla, to: Hsla) -> impl IntoElement {
    div().h(px(30.)).w_full().bg(linear_gradient(
        0.,
        linear_color_stop(from, 0.),
        linear_color_stop(to, 1.),
    ))
}

fn parts(
    sk: &Skin,
    ms: [f64; 4],
    total: f64,
    picked: Option<usize>,
    prev: Option<usize>,
    wave: u32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut row = Vec::with_capacity(4);
    for index in 0..4 {
        row.push(part(sk, index, ms[index], total, picked, prev, wave, cx));
    }
    div().flex().gap(px(12.)).children(row).into_any_element()
}

fn part(
    sk: &Skin,
    index: usize,
    ms: f64,
    total: f64,
    picked: Option<usize>,
    prev: Option<usize>,
    wave: u32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let was = prev.is_some() && prev != Some(index);
    let now = picked.is_some() && picked != Some(index);
    let row = div()
        .id(format!("time-part-{index}"))
        .relative()
        .flex_1()
        .min_w_0()
        .pl(px(10.))
        .rounded(px(4.))
        .flex()
        .flex_col()
        .on_hover(cx.listener(move |gallery, on: &bool, _, cx| {
            gallery.time_split.hover_part(index, *on);
            cx.notify();
        }))
        .on_click(cx.listener(|gallery, _, _, cx| {
            gallery.time_split.stop();
            cx.notify();
        }))
        .child(color_bar(index))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(sk.font))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.ink)
                .font_features(nums())
                .child(dur(ms)),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(sk.muted)
                .font_features(nums())
                .child(format!("{}%", share(ms, total))),
        );
    fade_opacity(
        row,
        format!("time-part-fade-{wave}-{index}"),
        if was { 0.4 } else { 1. },
        if now { 0.4 } else { 1. },
    )
}

fn color_bar(index: usize) -> impl IntoElement {
    div()
        .absolute()
        .left(px(0.))
        .top(px(2.))
        .bottom(px(2.))
        .w(px(1.5))
        .rounded(px(1.))
        .bg(hue(COLORS[index]))
}
