//! Motion and paint helpers for the mission timeline.
//!
//! Rows slide for 420ms on cubic-bezier(0.32, 0.72, 0.24, 1). A pop rises 3px
//! and fades in over 180ms. Needs-you marks pulse for 1600ms. Running blocks
//! shimmer across in 2200ms. The chart tip fades in over 140ms.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::mission_timeline::{ROW, Skin, Tool, card_shadow, hue};

pub(super) fn cardinal(
    path: &mut PathBuilder,
    pts: &[(f32, f32)],
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    path.move_to(at(pts[0].0, pts[0].1));
    let n = pts.len();
    for e in 0..n.saturating_sub(1) {
        let prev = pts[e.saturating_sub(1)];
        let curr = pts[e];
        let next = pts[e + 1];
        let next2 = pts[(e + 2).min(n - 1)];
        path.cubic_bezier_to(
            at(next.0, next.1),
            at(
                curr.0 + (next.0 - prev.0) / 6.,
                curr.1 + (next.1 - prev.1) / 6.,
            ),
            at(
                next.0 - (next2.0 - curr.0) / 6.,
                next.1 - (next2.1 - curr.1) / 6.,
            ),
        );
    }
}

macro_rules! row_slide {
    ($el:expr, $key:expr, $agent:expr, $row:expr, $extra:expr, $state:expr) => {{
        let to = $row as f32 * ROW + $extra;
        let el = $el;
        if $state.shift_gen == 0 {
            el.top(px(to)).into_any_element()
        } else {
            let old = $state
                .shift
                .iter()
                .find(|(id, _)| *id == $agent)
                .map(|(_, r)| *r);
            let anim = format!("mt-y-{}-{}", $key, $state.shift_gen);
            match old {
                Some(old) if (old as f32 * ROW + $extra - to).abs() > 0.5 => {
                    let from = old as f32 * ROW + $extra;
                    el.with_animation(
                        anim,
                        Animation::new(Duration::from_millis(420)),
                        move |el, t| el.top(px(from + (to - from) * glide(t))),
                    )
                    .into_any_element()
                }
                None => el
                    .with_animation(
                        anim,
                        Animation::new(Duration::from_millis(420)),
                        move |el, t| {
                            let u = ((t * 420. - 140.) / 280.).clamp(0., 1.);
                            el.top(px(to)).opacity(glide(u).max(0.001))
                        },
                    )
                    .into_any_element(),
                _ => el.top(px(to)).into_any_element(),
            }
        }
    }};
}
pub(super) use row_slide;

pub(super) fn glide(t: f32) -> f32 {
    curve(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn css_ease(t: f32) -> f32 {
    curve(t, 0.25, 0.1, 0.25, 1.)
}

fn ease_io(t: f32) -> f32 {
    curve(t, 0.42, 0., 0.58, 1.)
}

pub(super) fn pulse_opacity(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let (from, to, local) = if t < 0.5 {
        (1., 0.55, t / 0.5)
    } else {
        (0.55, 1., (t - 0.5) / 0.5)
    };
    from + (to - from) * ease_io(local)
}

fn curve(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..6 {
        let u = 1. - t;
        let xt = 3. * u * u * t * x1 + 3. * u * t * t * x2 + t * t * t;
        let dx = 3. * u * u * x1 + 6. * u * t * (x2 - x1) + 3. * t * t * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        t = (t - (xt - x) / dx).clamp(0., 1.);
    }
    let u = 1. - t;
    3. * u * u * t * y1 + 3. * u * t * t * y2 + t * t * t
}

pub(super) fn tool_row(id: &str, tools: &[Tool]) -> AnyElement {
    let mut row = div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(4.))
        .mr(px(6.));
    for (index, tool) in tools.iter().take(3).enumerate() {
        let color = match tool {
            Tool::Slack => 0x36c5f0ff,
            Tool::Notion => 0x111111ff,
            Tool::Figma => 0xa259ffff,
            Tool::GitHub => 0x181717ff,
            Tool::Hubspot => 0xff7a59ff,
            Tool::Stripe => 0x635bffff,
        };
        row = row.child(
            div()
                .id(format!("mt-tool-{id}-{index}"))
                .size(px(12.))
                .rounded(px(3.))
                .bg(hue(color)),
        );
    }
    row.into_any_element()
}

pub(super) fn shimmer(width: f32, id: &str) -> AnyElement {
    let band = (width * 0.5).max(1.);
    let half = band * 0.5;
    let peak = hue(0xffffffff).opacity(0.55);
    let clear = peak.opacity(0.);
    div()
        .absolute()
        .top_0()
        .h_full()
        .w(px(band))
        .flex()
        .child(
            div().w(px(half)).h_full().bg(linear_gradient(
                90.,
                linear_color_stop(clear, 0.),
                linear_color_stop(peak, 1.),
            )),
        )
        .child(
            div().w(px(half)).h_full().bg(linear_gradient(
                90.,
                linear_color_stop(peak, 0.),
                linear_color_stop(clear, 1.),
            )),
        )
        .with_animation(
            format!("mt-shimmer-{id}"),
            Animation::new(Duration::from_millis(2200)).repeat(),
            move |el, t| el.left(px(-band + (width + band) * ease_io(t))),
        )
        .into_any_element()
}

pub(super) fn needs_flag(id: &str, sk: &Skin) -> AnyElement {
    div()
        .absolute()
        .right(px(4.))
        .top(px(5.))
        .h(px(18.))
        .px(px(6.))
        .rounded(px(4.))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .gap(px(4.))
        .line_height(px(18.))
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.warn_fg)
        .child(
            svg()
                .data(TRI.as_bytes())
                .size(px(12.))
                .flex_shrink_0()
                .text_color(sk.warn_fg),
        )
        .child("Needs you")
        .with_animation(
            format!("mt-flag-{id}"),
            Animation::new(Duration::from_millis(1600)).repeat(),
            |el, t| el.opacity(pulse_opacity(t)),
        )
        .into_any_element()
}

pub(super) fn fade_veil(track: f32, h: f32, card: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let fade = 40_f32.min(bounds.size.width.as_f32());
            window.paint_quad(fill(
                Bounds {
                    origin: bounds.origin,
                    size: size(px(fade), bounds.size.height),
                },
                linear_gradient(
                    90.,
                    linear_color_stop(card, 0.),
                    linear_color_stop(card.opacity(0.), 1.),
                ),
            ));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .w(px(track))
    .h(px(h))
    .into_any_element()
}

pub(super) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(12.), hue(0x0000002e))
                .blur_radius(px(28.))
                .spread_radius(px(-10.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(16.), hue(0x00000038))
                .blur_radius(px(36.))
                .spread_radius(px(-12.)),
        ]
    }
}

pub(super) fn paint_chart(
    bounds: Bounds<Pixels>,
    pts: &[(f32, f32)],
    hours: &[f32],
    area: Hsla,
    stroke: Hsla,
    grid: Hsla,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    if w < 1. || h < 1. || pts.is_empty() {
        return;
    }
    for frac in [0.25_f32, 0.5, 0.75] {
        hline(ox, ox + w, oy + h * frac, 1., grid, window);
    }
    hline(ox, ox + w, oy + 0.5, 1., grid, window);
    hline(ox, ox + w, oy + h - 0.5, 1., grid, window);
    for &t in hours {
        vline(ox + w * t, oy, oy + h, grid, window);
    }
    let at = |t: f32, y: f32| point(px(ox + w * t), px(oy + h * y));
    let mut fill_path = PathBuilder::fill();
    cardinal(&mut fill_path, pts, &at);
    fill_path.line_to(at(1., 1.));
    fill_path.line_to(at(0., 1.));
    if let Ok(path) = fill_path.build() {
        window.paint_path(
            path,
            linear_gradient(
                180.,
                linear_color_stop(area, 0.),
                linear_color_stop(area.opacity(0.), 1.),
            ),
        );
    }
    let mut line = PathBuilder::stroke(px(1.5));
    cardinal(&mut line, pts, &at);
    if let Ok(path) = line.build() {
        window.paint_path(path, stroke);
    }
}

pub(super) fn paint_track(
    bounds: Bounds<Pixels>,
    rows: usize,
    ticks: &[f32],
    line: Hsla,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    for row in 1..=rows {
        hline(ox, ox + w, oy + row as f32 * ROW - 0.25, 0.5, line, window);
    }
    for &x in ticks {
        vdash(ox + x, oy, oy + h, line, window);
    }
}

fn hline(x0: f32, x1: f32, y: f32, width: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(point(px(x0), px(y)));
    path.line_to(point(px(x1), px(y)));
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn vline(x: f32, y0: f32, y1: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::stroke(px(1.));
    path.move_to(point(px(x), px(y0)));
    path.line_to(point(px(x), px(y1)));
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn vdash(x: f32, y0: f32, y1: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::stroke(px(0.5)).dash_array(&[px(3.), px(3.)]);
    path.move_to(point(px(x), px(y0)));
    path.line_to(point(px(x), px(y1)));
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub(super) const SPARK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path fill="#000" d="M7 1.2c.4 2.9 1.9 4.4 4.8 4.8-2.9.4-4.4 1.9-4.8 4.8C6.6 7.9 5.1 6.4 2.2 6 5.1 5.6 6.6 4.1 7 1.2Z"/><circle cx="11.6" cy="11.4" r="1.1" fill="#000" opacity="0.55"/></svg>"##;
pub(super) const TRI: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><path fill="#000" d="M6 1.8 10.8 10H1.2L6 1.8Z"/></svg>"##;
