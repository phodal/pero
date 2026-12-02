use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

const DELAYS: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) tray: Hsla,
    pub(super) card: Hsla,
    pub(super) pop: Hsla,
    pub(super) ink: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) line: Hsla,
    pub(super) hair: Hsla,
    pub(super) subtle: Hsla,
    pub(super) solid: Hsla,
    pub(super) on_solid: Hsla,
    pub(super) info: Hsla,
    pub(super) warn: Hsla,
    pub(super) alert: Hsla,
    pub(super) alert_soft: Hsla,
    pub(super) mark: Hsla,
    pub(super) wash: Hsla,
    pub(super) steer_bg: Hsla,
    pub(super) font: f32,
}
pub(super) fn mark(bits: [bool; 9], busy: bool, motion: f32, color: Hsla) -> AnyElement {
    let mut col = div()
        .size(px(16.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(1.5))
        .flex_shrink_0();
    for row in 0..3 {
        let mut line = div().flex().gap(px(1.5));
        for col_i in 0..3 {
            let i = row * 3 + col_i;
            line = line.child(
                div()
                    .size(px(3.))
                    .rounded(px(0.75))
                    .bg(color)
                    .opacity(pixel_opacity(bits[i], busy, DELAYS[i], motion)),
            );
        }
        col = col.child(line);
    }
    col.into_any_element()
}
fn pixel_opacity(on: bool, busy: bool, delay: f32, motion: f32) -> f32 {
    if !on {
        return if busy { 0.16 } else { 0. };
    }
    if !busy || motion < delay {
        return 1.;
    }
    1. - 0.8 * pulse(motion, delay, 1_200.)
}
pub(super) fn pulse(motion: f32, delay: f32, period: f32) -> f32 {
    if motion < delay {
        return 0.;
    }
    let phase = ((motion - delay) % period) / period;
    let t = if phase < 0.5 {
        phase / 0.5
    } else {
        (1. - phase) / 0.5
    };
    ease_io(t)
}
pub(super) fn ring(ratio: f32, track: Hsla, fill: Hsla) -> AnyElement {
    let ratio = ratio.clamp(0., 1.);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let mut back = stroke(2.);
            arc(&mut back, origin, 8., 8., 6., -PI / 2., -PI / 2. + TAU);
            paint(back, track, window);
            if ratio > 0.001 {
                let mut fore = stroke(2.);
                arc(
                    &mut fore,
                    origin,
                    8.,
                    8.,
                    6.,
                    -PI / 2.,
                    -PI / 2. + TAU * ratio,
                );
                paint(fore, fill, window);
            }
        },
    )
    .size(px(16.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn icon(asset: &SharedString, size: f32, color: Hsla) -> AnyElement {
    svg()
        .data(asset.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(color)
        .into_any_element()
}
pub(super) fn skin(clean: bool) -> Skin {
    Skin {
        clean,
        tray: hue(if clean { 0xf6f6f6ff } else { 0xf0f0f0ff }),
        card: hue(0xffffffff),
        pop: hue(0xffffffff),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        muted: hue(if clean { 0x00000073 } else { 0x8f8f8fff }),
        faint: hue(if clean { 0x0000004d } else { 0xb5b5b5ff }),
        line: hue(if clean { 0x00000014 } else { 0xe6e6e8ff }),
        hair: hue(if clean { 0x00000021 } else { 0xd4d4d8ff }),
        subtle: hue(if clean { 0x00000008 } else { 0xf0f0f0ff }),
        solid: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        on_solid: hue(0xffffffff),
        info: hue(0x0070d6ff),
        warn: hue(0xf28a2eff),
        alert: hue(0xc4320aff),
        alert_soft: hue(0xf044381a),
        mark: hue(0x0060e2c7),
        wash: hue(if clean { 0x0000000b } else { 0x1717170f }),
        steer_bg: hue(if clean { 0x0190fe1a } else { 0x0190fe1c }),
        font: if clean { 13. } else { 14. },
    }
}
fn hue(color: u32) -> Hsla {
    rgba(color).into()
}
pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}
pub(super) fn inset(spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color)
        .spread_radius(px(spread))
        .inset()
}
pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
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
pub(super) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014),
            shade(0., 8., 24., -6., 0x00000024),
            shade(0., 2., 6., -2., 0x0000000f),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0x0000000f),
            shade(0., 18., 40., -12., 0x0000002e),
            shade(0., 4., 12., -4., 0x0000000f),
        ]
    }
}
pub(super) fn write_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014),
            shade(0., 1., 2., 0., 0x0000000a),
        ]
    } else {
        card_shadow(false)
    }
}
fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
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
fn arc(
    path: &mut PathBuilder,
    origin: Point<Pixels>,
    cx: f32,
    cy: f32,
    r: f32,
    mut a: f32,
    a1: f32,
) {
    let pt = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    let step = PI / 2.;
    let dir = if a1 >= a { 1. } else { -1. };
    path.move_to(pt(cx + r * a.cos(), cy + r * a.sin()));
    while (a1 - a).abs() > 0.01 {
        let next = if (a1 - a).abs() <= step {
            a1
        } else {
            a + dir * step
        };
        let k = 0.552_284_8 * r * (next - a).abs() / (PI / 2.);
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * next.cos(), cy + r * next.sin());
        path.cubic_bezier_to(
            pt(x1, y1),
            pt(x0 - k * a.sin() * dir, y0 + k * a.cos() * dir),
            pt(x1 + k * next.sin() * dir, y1 - k * next.cos() * dir),
        );
        a = next;
    }
}
pub(crate) fn ease_out(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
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
