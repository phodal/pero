//! Marks, connector paint, easings, and the two Agent Tree palettes.
//!
//! Paths are in the canvas's local box; paint adds `bounds.origin`.
//! Curves go through `cubic_bezier_to`. There is no element rotate or scale.

use std::f32::consts::TAU;
use std::time::Duration;

use crate::look::Look;
use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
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

/// Card rise, connector draw, leave, and the popover. Clean and Default differ.
pub(super) fn ease_ui(clean: bool, t: f32) -> f32 {
    if clean {
        bez(t, 0.32, 0.72, 0.24, 1.)
    } else {
        bez(t, 0.22, 1., 0.36, 1.)
    }
}

/// The layout glide uses one curve for both looks.
pub(super) fn ease_glide(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    Claude,
    OpenAi,
    Gemini,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Slack,
    Notion,
    Git,
    Hub,
    Figma,
    Stripe,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stamp {
    Run,
    Wait,
    Done,
    Fail,
    Stop,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Chevron {
    Down,
    Up,
    Right,
}

#[derive(Clone, Copy)]
pub(super) enum Seg {
    M(f32, f32),
    L(f32, f32),
    Q(f32, f32, f32, f32),
}

#[derive(Clone)]
pub(super) struct Wire {
    pub segs: Vec<Seg>,
    pub color: Hsla,
    pub width: f32,
    pub reveal: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Dot {
    pub x: f32,
    pub y: f32,
    pub color: Hsla,
    pub alpha: f32,
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn pt(ox: f32, oy: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x), px(oy + y))
}

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn ring(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32) {
    let k = r * 0.552_284_8;
    path.move_to(pt(ox, oy, cx + r, cy));
    path.cubic_bezier_to(
        pt(ox, oy, cx, cy + r),
        pt(ox, oy, cx + r, cy + k),
        pt(ox, oy, cx + k, cy + r),
    );
    path.cubic_bezier_to(
        pt(ox, oy, cx - r, cy),
        pt(ox, oy, cx - k, cy + r),
        pt(ox, oy, cx - r, cy + k),
    );
    path.cubic_bezier_to(
        pt(ox, oy, cx, cy - r),
        pt(ox, oy, cx - r, cy - k),
        pt(ox, oy, cx - k, cy - r),
    );
    path.cubic_bezier_to(
        pt(ox, oy, cx + r, cy),
        pt(ox, oy, cx + k, cy - r),
        pt(ox, oy, cx + r, cy - k),
    );
}

fn disc(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    if r <= 0.15 {
        return;
    }
    let mut path = PathBuilder::fill();
    ring(&mut path, ox, oy, cx, cy, r);
    path.close();
    paint(path, color, window);
}

fn arc(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    let steps = ((sweep.abs() / (std::f32::consts::PI / 3.)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    let mut a = a0;
    for _ in 0..steps {
        let b = a + da;
        let k = r * 4. / 3. * (da.abs() / 4.).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * b.cos(), cy + r * b.sin());
        path.cubic_bezier_to(
            pt(ox, oy, x1, y1),
            pt(ox, oy, x0 - k * a.sin(), y0 + k * a.cos()),
            pt(ox, oy, x1 + k * b.sin(), y1 - k * b.cos()),
        );
        a = b;
    }
}

fn quad(
    path: &mut PathBuilder,
    ox: f32,
    oy: f32,
    x0: f32,
    y0: f32,
    cx: f32,
    cy: f32,
    x1: f32,
    y1: f32,
) {
    let c1x = x0 + (cx - x0) * 2. / 3.;
    let c1y = y0 + (cy - y0) * 2. / 3.;
    let c2x = x1 + (cx - x1) * 2. / 3.;
    let c2y = y1 + (cy - y1) * 2. / 3.;
    path.cubic_bezier_to(
        pt(ox, oy, x1, y1),
        pt(ox, oy, c1x, c1y),
        pt(ox, oy, c2x, c2y),
    );
}

pub(super) fn paint_wires(
    bounds: Bounds<Pixels>,
    wires: &[Wire],
    dots: &[Dot],
    fill: Hsla,
    stroke_w: f32,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    for wire in wires {
        if wire.reveal < 0.02 || wire.segs.is_empty() {
            continue;
        }
        let mut path = stroke(wire.width);
        let mut cx = 0.;
        let mut cy = 0.;
        let mut len = 0.;
        for seg in &wire.segs {
            match *seg {
                Seg::M(x, y) => {
                    path.move_to(pt(ox, oy, x, y));
                    cx = x;
                    cy = y;
                }
                Seg::L(x, y) => {
                    len += dist(cx, cy, x, y);
                    path.line_to(pt(ox, oy, x, y));
                    cx = x;
                    cy = y;
                }
                Seg::Q(qx, qy, x, y) => {
                    len += quad_len(cx, cy, qx, qy, x, y);
                    quad(&mut path, ox, oy, cx, cy, qx, qy, x, y);
                    cx = x;
                    cy = y;
                }
            }
        }
        if wire.reveal < 0.985 {
            let shown = (len * wire.reveal).max(0.4);
            path = path.dash_array(&[px(shown), px(len + 8.)]);
        }
        paint(path, wire.color, window);
    }
    for dot in dots {
        if dot.alpha < 0.02 {
            continue;
        }
        let color = dot.color.opacity(dot.alpha);
        disc(window, ox, oy, dot.x, dot.y, 3.25, fill);
        let mut ring_path = stroke(stroke_w);
        ring(&mut ring_path, ox, oy, dot.x, dot.y, 3.25);
        paint(ring_path, color, window);
    }
}

fn dist(x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let dx = x1 - x0;
    let dy = y1 - y0;
    (dx * dx + dy * dy).sqrt()
}

fn quad_len(x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) -> f32 {
    let mut len = 0.;
    let (mut px, mut py) = (x0, y0);
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let u = 1. - t;
        let x = u * u * x0 + 2. * u * t * cx + t * t * x1;
        let y = u * u * y0 + 2. * u * t * cy + t * t * y1;
        len += dist(px, py, x, y);
        px = x;
        py = y;
    }
    len
}

pub(super) fn spark(color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 14.;
            let at = |x: f32, y: f32| pt(ox, oy, x * s, y * s);
            let mut path = PathBuilder::fill();
            path.move_to(at(7., 1.2));
            path.cubic_bezier_to(at(11.8, 6.), at(7.4, 4.1), at(8.9, 5.6));
            path.cubic_bezier_to(at(7., 10.8), at(8.9, 6.4), at(7.4, 7.9));
            path.cubic_bezier_to(at(2.2, 6.), at(6.6, 7.9), at(5.1, 6.4));
            path.cubic_bezier_to(at(7., 1.2), at(5.1, 5.6), at(6.6, 4.1));
            path.close();
            paint(path, color, window);
            disc(
                window,
                ox,
                oy,
                11.6 * s,
                11.4 * s,
                1.1 * s,
                color.opacity(0.55),
            );
        },
    )
    .size(px(14.))
    .into_any_element()
}

pub(super) fn logo(kind: Logo, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_logo(kind, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn tool_mark(kind: Tool, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_tool(kind, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn chevron(dir: Chevron, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.;
            let map = |x: f32, y: f32| match dir {
                Chevron::Down => (x, y),
                Chevron::Up => (24. - x, 24. - y),
                Chevron::Right => (y, 24. - x),
            };
            let at = |x: f32, y: f32| {
                let (x, y) = map(x, y);
                pt(ox, oy, x * s, y * s)
            };
            let mut path = stroke(1.8 * s);
            path.move_to(at(6., 9.));
            path.cubic_bezier_to(at(12., 15.), at(6., 9.), at(10.42, 15.));
            path.cubic_bezier_to(at(18., 9.), at(13.58, 15.), at(18., 9.));
            paint(path, color, window);
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn stamp(kind: Stamp, color: Hsla, key: String) -> AnyElement {
    if kind == Stamp::Run {
        return div()
            .size(px(12.))
            .flex_shrink_0()
            .with_animation(
                format!("agt-spin-{key}"),
                Animation::new(Duration::from_millis(900)).repeat(),
                move |el, t| {
                    el.child(
                        canvas(
                            move |_, _, _| {},
                            move |bounds, _, window, _| paint_spin(bounds, color, t, window),
                        )
                        .size_full(),
                    )
                },
            )
            .into_any_element();
    }
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_stamp(kind, color, bounds, window),
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

fn paint_spin(bounds: Bounds<Pixels>, color: Hsla, t: f32, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let mut track = stroke(2.5 * s);
    ring(&mut track, ox, oy, 12. * s, 12. * s, 8.5 * s);
    paint(track, color.opacity(0.25), window);
    let a0 = t * TAU - std::f32::consts::FRAC_PI_2;
    let mut arc_path = stroke(2.5 * s);
    arc_path.move_to(pt(
        ox,
        oy,
        12. * s + 8.5 * s * a0.cos(),
        12. * s + 8.5 * s * a0.sin(),
    ));
    arc(
        &mut arc_path,
        ox,
        oy,
        12. * s,
        12. * s,
        8.5 * s,
        a0,
        a0 + std::f32::consts::FRAC_PI_2,
    );
    paint(arc_path, color, window);
}

fn paint_stamp(kind: Stamp, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let at = |x: f32, y: f32| pt(ox, oy, x * s, y * s);
    match kind {
        Stamp::Run => {}
        Stamp::Done => {
            let mut path = stroke(2.4 * s);
            path.move_to(at(5., 14.));
            path.line_to(at(8.5, 17.5));
            path.line_to(at(19., 6.5));
            paint(path, color, window);
        }
        Stamp::Fail => {
            let mut path = stroke(2. * s);
            path.move_to(at(12., 4.2));
            path.line_to(at(20.6, 19.2));
            path.line_to(at(3.4, 19.2));
            path.close();
            paint(path, color, window);
            let mut stem = stroke(2.2 * s);
            stem.move_to(at(12., 9.));
            stem.line_to(at(12., 13.));
            paint(stem, color, window);
            disc(window, ox, oy, 12. * s, 16.9 * s, 1.3 * s, color);
        }
        Stamp::Wait => {
            let mut path = stroke(2. * s);
            ring(&mut path, ox, oy, 12. * s, 12. * s, 10. * s);
            path.move_to(at(12., 7.5));
            path.line_to(at(12., 12.));
            path.line_to(at(14.5, 14.5));
            paint(path, color, window);
        }
        Stamp::Stop => {
            let mut path = stroke(2.2 * s);
            rounded(&mut path, ox, oy, 6. * s, 6. * s, 12. * s, 12. * s, 2.5 * s);
            paint(path, color, window);
        }
    }
}

fn rounded(path: &mut PathBuilder, ox: f32, oy: f32, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let k = r * 0.552_284_8;
    path.move_to(pt(ox, oy, x + r, y));
    path.line_to(pt(ox, oy, x + w - r, y));
    path.cubic_bezier_to(
        pt(ox, oy, x + w, y + r),
        pt(ox, oy, x + w - r + k, y),
        pt(ox, oy, x + w, y + r - k),
    );
    path.line_to(pt(ox, oy, x + w, y + h - r));
    path.cubic_bezier_to(
        pt(ox, oy, x + w - r, y + h),
        pt(ox, oy, x + w, y + h - r + k),
        pt(ox, oy, x + w - r + k, y + h),
    );
    path.line_to(pt(ox, oy, x + r, y + h));
    path.cubic_bezier_to(
        pt(ox, oy, x, y + h - r),
        pt(ox, oy, x + r - k, y + h),
        pt(ox, oy, x, y + h - r + k),
    );
    path.line_to(pt(ox, oy, x, y + r));
    path.cubic_bezier_to(
        pt(ox, oy, x + r, y),
        pt(ox, oy, x, y + r - k),
        pt(ox, oy, x + r - k, y),
    );
    path.close();
}

fn paint_logo(kind: Logo, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let at = |x: f32, y: f32| pt(ox, oy, x * s, y * s);
    match kind {
        Logo::Claude => {
            let mut path = PathBuilder::fill();
            path.move_to(at(12., 2.2));
            path.cubic_bezier_to(at(20., 10.4), at(12.6, 6.8), at(15.2, 9.4));
            path.cubic_bezier_to(at(12., 18.6), at(15.2, 11.4), at(12.6, 14.));
            path.cubic_bezier_to(at(4., 10.4), at(11.4, 14.), at(8.8, 11.4));
            path.cubic_bezier_to(at(12., 2.2), at(8.8, 9.4), at(11.4, 6.8));
            path.close();
            paint(path, hue(0xd97757ff), window);
        }
        Logo::OpenAi => {
            for i in 0..6 {
                let a = i as f32 * TAU / 6. - std::f32::consts::FRAC_PI_2;
                disc(
                    window,
                    ox,
                    oy,
                    12. * s + 4.3 * s * a.cos(),
                    12. * s + 4.3 * s * a.sin(),
                    3.05 * s,
                    hue(0x111111ff),
                );
            }
            disc(window, ox, oy, 12. * s, 12. * s, 2.3 * s, hue(0x111111ff));
        }
        Logo::Gemini => {
            star(window, ox, oy, 12. * s, 12. * s, 8.4 * s, hue(0x1c69ffff));
            star(window, ox, oy, 13.4 * s, 11.2 * s, 4.6 * s, hue(0xb04dffff));
        }
    }
}

fn star(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    for i in 0..8 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * TAU / 8.;
        let rad = if i % 2 == 0 { r } else { r * 0.38 };
        let p = pt(ox, oy, cx + rad * a.cos(), cy + rad * a.sin());
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close();
    paint(path, color, window);
}

fn paint_tool(kind: Tool, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let at = |x: f32, y: f32| pt(ox, oy, x * s, y * s);
    match kind {
        Tool::Slack => {
            for (x0, y0, x1, y1, color) in [
                (5., 9., 12., 9., 0x36c5f0ff),
                (15., 4., 15., 11., 0x2eb67dff),
                (9., 13., 9., 20., 0xe01e5aff),
                (12., 15., 19., 15., 0xecb22eff),
            ] {
                let mut bar = stroke(3.1 * s);
                bar.move_to(at(x0, y0));
                bar.line_to(at(x1, y1));
                paint(bar, hue(color), window);
            }
        }
        Tool::Notion => {
            let mut path = stroke(2.1 * s);
            path.move_to(at(7., 4.));
            path.line_to(at(7., 20.));
            path.move_to(at(7., 5.5));
            path.line_to(at(17., 18.5));
            path.move_to(at(17., 4.));
            path.line_to(at(17., 20.));
            paint(path, hue(0x111111ff), window);
        }
        Tool::Git => {
            disc(window, ox, oy, 12. * s, 13.2 * s, 6.4 * s, hue(0x181717ff));
            disc(window, ox, oy, 8.3 * s, 7.6 * s, 2.15 * s, hue(0x181717ff));
            disc(window, ox, oy, 15.7 * s, 7.6 * s, 2.15 * s, hue(0x181717ff));
        }
        Tool::Hub => {
            disc(window, ox, oy, 12. * s, 12. * s, 8. * s, hue(0xff7a59ff));
            disc(window, ox, oy, 12. * s, 12. * s, 3.1 * s, hue(0xffffffff));
        }
        Tool::Figma => {
            let scale = s * (24. / 57.);
            let dx = ox + (bounds.size.width.as_f32() - 38. * scale) / 2.;
            let dy = oy;
            let mut blob = |cx: f32, cy: f32, color: u32| {
                disc(
                    window,
                    dx,
                    dy,
                    cx * scale,
                    cy * scale,
                    9.5 * scale,
                    hue(color),
                )
            };
            blob(9.5, 9.5, 0xf24e1eff);
            blob(28.5, 9.5, 0xff7262ff);
            blob(9.5, 28.5, 0xa259ffff);
            blob(28.5, 28.5, 0x1abcfeff);
            blob(9.5, 47.5, 0x0acf83ff);
        }
        Tool::Stripe => {
            let mut path = PathBuilder::fill();
            rounded(&mut path, ox, oy, 2. * s, 2. * s, 20. * s, 20. * s, 5. * s);
            paint(path, hue(0x635bffff), window);
            let mut band = stroke(1.7 * s);
            band.move_to(at(8., 8.));
            band.cubic_bezier_to(at(16., 12.), at(11., 6.), at(15., 9.));
            band.cubic_bezier_to(at(8., 16.), at(17., 15.), at(11., 16.));
            paint(band, hue(0xffffffff), window);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) card_w: f32,
    pub(super) indent: f32,
    pub(super) node_h: f32,
    pub(super) link_w: f32,
    pub(super) paper: Hsla,
    pub(super) tray: Hsla,
    pub(super) ink: Hsla,
    pub(super) strong: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) line: Hsla,
    pub(super) fill: Hsla,
    pub(super) chip: Hsla,
    pub(super) accent: Hsla,
    pub(super) link: Hsla,
    pub(super) link_dim: Hsla,
    pub(super) brand_bg: Hsla,
    pub(super) brand_fg: Hsla,
    pub(super) ok_bg: Hsla,
    pub(super) ok_fg: Hsla,
    pub(super) warn_bg: Hsla,
    pub(super) warn_fg: Hsla,
    pub(super) bad_bg: Hsla,
    pub(super) bad_fg: Hsla,
    pub(super) solid: Hsla,
    pub(super) on_solid: Hsla,
    pub(super) fold_hover: Hsla,
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            card_w: 216.,
            indent: 32.,
            node_h: 112.,
            link_w: 1.5,
            paper: hue(0xffffffff),
            tray: hue(0xffffffff),
            ink: hue(0x000000e0),
            strong: hue(0x000000ff),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            line: hue(0x0000000f),
            fill: hue(0x0000000f),
            chip: hue(0x0000000f),
            accent: hue(0x0060e2c3),
            link: hue(0x83c7feff),
            link_dim: hue(0x0000001f),
            brand_bg: hue(0x008ff519),
            brand_fg: hue(0x006dcbf2),
            ok_bg: hue(0x00a43319),
            ok_fg: hue(0x007d2ee0),
            warn_bg: hue(0xff9c0029),
            warn_fg: hue(0xb25e00ff),
            bad_bg: hue(0xf52b0018),
            bad_fg: hue(0xd72400da),
            solid: hue(0x000000e0),
            on_solid: hue(0xfcfcfcff),
            fold_hover: hue(0x0000000f),
        }
    } else {
        Skin {
            clean,
            card_w: 222.,
            indent: 24.,
            node_h: 129.,
            link_w: 1.75,
            paper: hue(0xffffffff),
            tray: hue(0xf0f0f0ff),
            ink: hue(0x171717ff),
            strong: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            line: hue(0xecececff),
            fill: hue(0xf5f5f5ff),
            chip: hue(0xf5f5f5ff),
            accent: hue(0x4fb0feff),
            link: hue(0x83c7feff),
            link_dim: hue(0xd6d6d6ff),
            brand_bg: hue(0xeaf1ffff),
            brand_fg: hue(0x2456d6ff),
            ok_bg: hue(0xe6f6edff),
            ok_fg: hue(0x1e8a4fff),
            warn_bg: hue(0xfff1e0ff),
            warn_fg: hue(0xb25e00ff),
            bad_bg: hue(0xfdeceaff),
            bad_fg: hue(0xc4320aff),
            solid: hue(0x171717ff),
            on_solid: hue(0xffffffff),
            fold_hover: hue(0xe4e4e4ff),
        }
    }
}

pub(super) fn node_shadow(skin: &Skin) -> Vec<BoxShadow> {
    if skin.clean {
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

pub(super) fn tile_shadow(skin: &Skin) -> Vec<BoxShadow> {
    if skin.clean {
        node_shadow(skin)
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000f),
        ]
    }
}

pub(super) fn pop_shadow(skin: &Skin) -> Vec<BoxShadow> {
    if skin.clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014),
            shade(0., 12., 28., -10., 0x0000002e),
            shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 16., 32., -12., 0x00000033),
        ]
    }
}

pub(super) fn btn_shadow(skin: &Skin) -> Vec<BoxShadow> {
    if skin.clean {
        node_shadow(skin)
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
        ]
    }
}
