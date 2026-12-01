//! Marks, connector paint, and the two Root Cause Tree palettes.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::lanes::Look;

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn mix(from: u32, to: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let a = ((from >> shift) & 255) as f32;
        let b = ((to >> shift) & 255) as f32;
        (a + (b - a) * t).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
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

/// CSS `ease`.
pub(crate) fn ease(t: f32) -> f32 {
    bezier(t, 0.25, 0.1, 0.25, 1.)
}

/// `--ui-rct-ease`: cubic-bezier(0.32, 0.72, 0.24, 1).
pub(crate) fn ease_draw(t: f32) -> f32 {
    bezier(t, 0.32, 0.72, 0.24, 1.)
}

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub clean: bool,
    pub tray: u32,
    pub card: u32,
    pub strong: u32,
    pub ink: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub fill: u32,
    pub well: u32,
    pub rail: u32,
    pub path: u32,
    pub brand_bg: u32,
    pub brand_fg: u32,
    pub danger_bg: u32,
    pub danger_fg: u32,
    pub solid: u32,
    pub on_solid: u32,
}

pub(crate) fn palette(look: Look) -> Palette {
    if look == Look::Clean {
        Palette {
            clean: true,
            tray: 0xffffffff,
            card: 0xffffffff,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            fill: 0x0000000d,
            well: 0x00000006,
            rail: 0xd9d9dcff,
            path: 0x83c7feff,
            brand_bg: 0x008ff519,
            brand_fg: 0x006dcbf2,
            danger_bg: 0xf52b0018,
            danger_fg: 0xd72400da,
            solid: 0x000000e0,
            on_solid: 0xfcfcfcff,
        }
    } else {
        Palette {
            clean: false,
            tray: 0xf0f0f0ff,
            card: 0xffffffff,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            faint: 0xb8b8b8ff,
            fill: 0xf2f2f2ff,
            well: 0xf7f7f7ff,
            rail: 0xd6d6d6ff,
            path: 0x83c7feff,
            brand_bg: 0xeaf1ffff,
            brand_fg: 0x2f6bffff,
            danger_bg: 0xfdeceaff,
            danger_fg: 0xc4320aff,
            solid: 0x171717ff,
            on_solid: 0xffffffff,
        }
    }
}

fn layer(x: f32, y: f32, blur: f32, spread: f32, color: u32, inset: bool) -> BoxShadow {
    let mut shadow = BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread));
    if inset {
        shadow = shadow.inset();
    }
    shadow
}

pub(crate) fn rest_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            layer(0., 0., 0., 0.5, 0x0000000f, false),
            layer(0., 1., 1., -1., 0x0000001a, false),
            layer(0., 1., 2., 0., 0x0000000d, false),
        ]
    } else {
        vec![
            layer(0., 0., 0., 1., 0xecececff, false),
            layer(0., 1., 2., 0., 0x0000000a, false),
        ]
    }
}

pub(crate) fn hover_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            layer(0., 0., 0., 0.5, 0x0000001a, false),
            layer(0., 2., 6., -2., 0x0000001f, false),
        ]
    } else {
        vec![
            layer(0., 0., 0., 1., 0xe2e2e2ff, false),
            layer(0., 2., 6., -2., 0x0000001f, false),
        ]
    }
}

pub(crate) fn off_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x0000001f, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0xecececff, false)]
    }
}

pub(crate) fn code_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x0000000f, true)]
    } else {
        vec![layer(0., 0., 0., 1., 0xecececff, true)]
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Wire {
    pub child_x: f32,
    pub child_y: f32,
    pub parent_x: f32,
    pub parent_y: f32,
    pub ruled: bool,
    pub reveal: f32,
}

struct Bend {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    ey: f32,
    radius: f32,
    sign: f32,
    straight: bool,
    len: f32,
}

fn bend(x0: f32, y0: f32, x1: f32, y1: f32) -> Bend {
    let ey = y1 + 44. * 0.62;
    let dx = x1 - x0;
    if dx.abs() < 1. {
        return Bend {
            x0,
            y0,
            x1,
            y1,
            ey,
            radius: 0.,
            sign: 0.,
            straight: true,
            len: (y0 - y1).abs(),
        };
    }
    let sign = dx.signum();
    let radius = 8_f32
        .min(dx.abs() * 0.5)
        .min((y0 - ey).max(0.))
        .min((ey - y1).max(0.));
    let vertical = (y0 - (ey + radius)).abs() + ((ey - radius) - y1).abs();
    let horizontal = ((x1 - sign * radius) - (x0 + sign * radius)).abs();
    let arc = std::f32::consts::FRAC_PI_2 * radius;
    Bend {
        x0,
        y0,
        x1,
        y1,
        ey,
        radius,
        sign,
        straight: false,
        len: vertical + horizontal + arc * 2.,
    }
}

fn trace(path: &mut PathBuilder, origin: Point<Pixels>, bend: &Bend) {
    let p = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    path.move_to(p(bend.x0, bend.y0));
    if bend.straight || bend.radius < 0.4 {
        path.line_to(p(bend.x1, bend.y1));
        return;
    }
    let r = bend.radius;
    let (x0, x1, ey) = (bend.x0, bend.x1, bend.ey);
    let sign = bend.sign;
    path.line_to(p(x0, ey + r));
    quad(path, origin, x0, ey + r, x0, ey, x0 + sign * r, ey);
    path.line_to(p(x1 - sign * r, ey));
    quad(path, origin, x1 - sign * r, ey, x1, ey, x1, ey - r);
    path.line_to(p(x1, bend.y1));
}

fn quad(
    path: &mut PathBuilder,
    origin: Point<Pixels>,
    x0: f32,
    y0: f32,
    cx: f32,
    cy: f32,
    x1: f32,
    y1: f32,
) {
    let p = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    let c1x = x0 + (cx - x0) * 2. / 3.;
    let c1y = y0 + (cy - y0) * 2. / 3.;
    let c2x = x1 + (cx - x1) * 2. / 3.;
    let c2y = y1 + (cy - y1) * 2. / 3.;
    path.cubic_bezier_to(p(x1, y1), p(c1x, c1y), p(c2x, c2y));
}

pub(crate) fn paint_wires(
    bounds: Bounds<Pixels>,
    wires: &[Wire],
    rail: Hsla,
    lit: Hsla,
    window: &mut Window,
) {
    let origin = bounds.origin;
    for wire in wires {
        let shape = bend(wire.child_x, wire.child_y, wire.parent_x, wire.parent_y);
        let mut path = pen(1.5);
        if wire.ruled {
            path = path.dash_array(&[px(2.), px(4.)]);
        }
        trace(&mut path, origin, &shape);
        paint(path, rail, window);
        if wire.reveal <= 0.02 {
            continue;
        }
        let mut path = pen(1.5);
        if wire.reveal < 0.985 {
            let shown = (shape.len * wire.reveal).max(0.8);
            path = path.dash_array(&[px(shown), px(shape.len + 8.)]);
        }
        trace(&mut path, origin, &shape);
        paint(path, lit, window);
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Glyph {
    Tree,
    Spin(f32),
    Open,
    Cross,
    Dot,
    Warn,
    File,
    Term,
    Stripe,
    Git,
    Db,
}

pub(crate) fn icon(kind: Glyph, size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_icon(kind, bounds, color, window),
    )
    .w(px(size))
    .h(px(size))
    .flex_none()
    .into_any_element()
}

fn paint_icon(kind: Glyph, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let origin = bounds.origin;
    let size = bounds.size.width.as_f32().max(1.);
    match kind {
        Glyph::Tree => paint_tree(origin, size, color, window),
        Glyph::Spin(turn) => paint_spin(origin, size, turn, color, window),
        Glyph::Open => paint_ring(origin, size, 7., 2.4, color, window),
        Glyph::Dot => paint_disc(origin, size, 7., color, window),
        Glyph::Cross => paint_cross(origin, size, color, window),
        Glyph::Warn => paint_warn(origin, size, color, window),
        Glyph::File => paint_file(origin, size, color, window),
        Glyph::Term => paint_term(origin, size, color, window),
        Glyph::Stripe => paint_stripe(origin, size, color, window),
        Glyph::Git => paint_svg(GITHUB, origin, size / 24., color, id_map, window),
        Glyph::Db => paint_db(origin, size, color, window),
    }
}

fn paint_tree(origin: Point<Pixels>, size: f32, color: Hsla, window: &mut Window) {
    let s = size / 16.;
    let p = |x: f32, y: f32| point(origin.x + px(x * s), origin.y + px(y * s));
    let mut link = pen(1.5 * s);
    link.move_to(p(8., 5.2));
    link.line_to(p(8., 7.5));
    link.move_to(p(4., 10.5));
    link.line_to(p(4., 8.6));
    link.line_to(p(12., 8.6));
    link.line_to(p(12., 10.5));
    paint(link, color.opacity(0.45), window);
    let mut top = PathBuilder::fill();
    round_rect(
        &mut top,
        origin.x.as_f32() + 5.4 * s,
        origin.y.as_f32() + 1.6 * s,
        5.2 * s,
        3.6 * s,
        1.2 * s,
    );
    paint(top, color, window);
    disc(
        window,
        origin.x.as_f32() + 4. * s,
        origin.y.as_f32() + 12.4 * s,
        1.9 * s,
        color,
    );
    disc(
        window,
        origin.x.as_f32() + 12. * s,
        origin.y.as_f32() + 12.4 * s,
        1.9 * s,
        color,
    );
}

fn paint_spin(origin: Point<Pixels>, size: f32, turn: f32, color: Hsla, window: &mut Window) {
    let s = size / 24.;
    let cx = origin.x.as_f32() + 12. * s;
    let cy = origin.y.as_f32() + 12. * s;
    let r = 8.5 * s;
    let mut track = pen(3. * s);
    circle(&mut track, cx, cy, r);
    paint(track, color.opacity(0.25), window);
    let mut arc = pen(3. * s);
    quarter(
        &mut arc,
        cx,
        cy,
        r,
        -std::f32::consts::FRAC_PI_2 + turn * std::f32::consts::TAU,
    );
    paint(arc, color, window);
}

fn paint_ring(
    origin: Point<Pixels>,
    size: f32,
    radius: f32,
    width: f32,
    color: Hsla,
    window: &mut Window,
) {
    let s = size / 24.;
    let mut path = pen(width * s);
    circle(
        &mut path,
        origin.x.as_f32() + 12. * s,
        origin.y.as_f32() + 12. * s,
        radius * s,
    );
    paint(path, color, window);
}

fn paint_disc(origin: Point<Pixels>, size: f32, radius: f32, color: Hsla, window: &mut Window) {
    let s = size / 24.;
    disc(
        window,
        origin.x.as_f32() + 12. * s,
        origin.y.as_f32() + 12. * s,
        radius * s,
        color,
    );
}

fn paint_cross(origin: Point<Pixels>, size: f32, color: Hsla, window: &mut Window) {
    let s = size / 24.;
    let p = |x: f32, y: f32| point(origin.x + px(x * s), origin.y + px(y * s));
    let mut path = pen(2.6 * s);
    path.move_to(p(6., 6.));
    path.line_to(p(18., 18.));
    path.move_to(p(18., 6.));
    path.line_to(p(6., 18.));
    paint(path, color, window);
}

fn paint_warn(origin: Point<Pixels>, size: f32, color: Hsla, window: &mut Window) {
    let s = size / 24.;
    let p = |x: f32, y: f32| point(origin.x + px(x * s), origin.y + px(y * s));
    let mut body = pen(2. * s);
    body.move_to(p(12., 3.4));
    body.line_to(p(21.1, 20.2));
    body.line_to(p(2.9, 20.2));
    body.close();
    paint(body, color, window);
    let mut mark = pen(2.2 * s);
    mark.move_to(p(12., 9.));
    mark.line_to(p(12., 13.));
    paint(mark, color, window);
    let mut dot = pen(2.6 * s);
    dot.move_to(p(12., 16.7));
    dot.line_to(p(12., 17.));
    paint(dot, color, window);
}

fn paint_file(origin: Point<Pixels>, size: f32, color: Hsla, window: &mut Window) {
    let s = size / 12.;
    let ox = origin.x.as_f32();
    let oy = origin.y.as_f32();
    let mut page = PathBuilder::fill();
    round_rect(
        &mut page,
        ox + 2.4 * s,
        oy + 1.9 * s,
        7.2 * s,
        9. * s,
        1. * s,
    );
    paint(page, color.opacity(0.45), window);
    let mut fold = PathBuilder::fill();
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    fold.move_to(p(6.8, 0.9));
    fold.line_to(p(6.8, 3.7));
    fold.line_to(p(9.6, 3.7));
    fold.close();
    paint(fold, color, window);
}

fn paint_term(origin: Point<Pixels>, size: f32, color: Hsla, window: &mut Window) {
    let s = size / 24.;
    let ox = origin.x.as_f32();
    let oy = origin.y.as_f32();
    let mut frame = pen(2. * s);
    round_rect(
        &mut frame,
        ox + 2.5 * s,
        oy + 3.5 * s,
        19. * s,
        17. * s,
        4. * s,
    );
    paint(frame, color, window);
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut chevron = pen(2. * s);
    chevron.move_to(p(7., 9.5));
    chevron.line_to(p(10., 12.));
    chevron.line_to(p(7., 14.5));
    chevron.move_to(p(12.5, 15.));
    chevron.line_to(p(17., 15.));
    paint(chevron, color, window);
}

fn paint_stripe(origin: Point<Pixels>, size: f32, color: Hsla, window: &mut Window) {
    let mut tile = PathBuilder::fill();
    round_rect(
        &mut tile,
        origin.x.as_f32(),
        origin.y.as_f32(),
        size,
        size,
        size * 0.25,
    );
    paint(tile, color, window);
    paint_svg(
        STRIPE,
        origin,
        size / 24.,
        hue(0xffffffff),
        stripe_map,
        window,
    );
}

fn paint_db(origin: Point<Pixels>, size: f32, color: Hsla, window: &mut Window) {
    let s = size / 24.;
    let ox = origin.x.as_f32();
    let oy = origin.y.as_f32();
    let mut top = pen(2. * s);
    ellipse(&mut top, ox + 12. * s, oy + 5. * s, 8. * s, 3. * s);
    paint(top, color, window);
    let mut mid = pen(2. * s);
    mid.move_to(point(px(ox + 20. * s), px(oy + 12. * s)));
    half_down(&mut mid, ox + 12. * s, oy + 12. * s, 8. * s, 3. * s);
    paint(mid, color, window);
    let mut body = pen(2. * s);
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    body.move_to(p(20., 5.));
    body.line_to(p(20., 19.));
    half_down(&mut body, ox + 12. * s, oy + 19. * s, 8. * s, 3. * s);
    body.line_to(p(4., 5.));
    paint(body, color, window);
}

fn id_map(x: f32, y: f32) -> (f32, f32) {
    (x, y)
}

fn stripe_map(x: f32, y: f32) -> (f32, f32) {
    (5. + x * 0.5833, 5. + y * 0.5833)
}

const STRIPE: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";

const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";

fn paint_svg(
    d: &str,
    origin: Point<Pixels>,
    scale: f32,
    color: Hsla,
    map: fn(f32, f32) -> (f32, f32),
    window: &mut Window,
) {
    let bytes = d.as_bytes();
    let mut i = 0;
    let mut cmd = b'M';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut path = PathBuilder::fill();
    let mut moved = false;
    let mut closed = false;
    let pt = |x: f32, y: f32| {
        let (x, y) = map(x, y);
        point(origin.x + px(x * scale), origin.y + px(y * scale))
    };
    while i < bytes.len() {
        while i < bytes.len() && matches!(bytes[i], b' ' | b',' | b'\n' | b'\r' | b'\t') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i].is_ascii_alphabetic() {
            cmd = bytes[i];
            i += 1;
            if cmd == b'Z' || cmd == b'z' {
                path.close();
                cx = sx;
                cy = sy;
                closed = true;
                continue;
            }
            closed = false;
        }
        if i >= bytes.len() || bytes[i].is_ascii_alphabetic() {
            continue;
        }
        let before = i;
        match cmd {
            b'M' | b'm' => {
                let Some(x) = read(d, &mut i) else { break };
                let Some(y) = read(d, &mut i) else { break };
                if cmd == b'm' {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                sx = cx;
                sy = cy;
                path.move_to(pt(cx, cy));
                moved = true;
                cmd = if cmd == b'm' { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some(x) = read(d, &mut i) else { break };
                let Some(y) = read(d, &mut i) else { break };
                if cmd == b'l' {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                path.line_to(pt(cx, cy));
            }
            b'H' | b'h' => {
                let Some(x) = read(d, &mut i) else { break };
                cx = if cmd == b'h' { cx + x } else { x };
                path.line_to(pt(cx, cy));
            }
            b'V' | b'v' => {
                let Some(y) = read(d, &mut i) else { break };
                cy = if cmd == b'v' { cy + y } else { y };
                path.line_to(pt(cx, cy));
            }
            b'C' | b'c' => {
                let Some(x1) = read(d, &mut i) else { break };
                let Some(y1) = read(d, &mut i) else { break };
                let Some(x2) = read(d, &mut i) else { break };
                let Some(y2) = read(d, &mut i) else { break };
                let Some(x) = read(d, &mut i) else { break };
                let Some(y) = read(d, &mut i) else { break };
                let (ax1, ay1, ax2, ay2, ax, ay) = if cmd == b'c' {
                    (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                } else {
                    (x1, y1, x2, y2, x, y)
                };
                path.cubic_bezier_to(pt(ax, ay), pt(ax1, ay1), pt(ax2, ay2));
                cx = ax;
                cy = ay;
            }
            _ => break,
        }
        if i == before {
            break;
        }
    }
    if moved && !closed {
        path.close();
    }
    paint(path, color, window);
}

fn read(s: &str, i: &mut usize) -> Option<f32> {
    let bytes = s.as_bytes();
    while *i < bytes.len() && matches!(bytes[*i], b' ' | b',' | b'\n' | b'\r' | b'\t') {
        *i += 1;
    }
    if *i >= bytes.len() || bytes[*i].is_ascii_alphabetic() {
        return None;
    }
    let (value, next) = num(s, *i);
    if next == *i {
        None
    } else {
        *i = next;
        Some(value)
    }
}

fn num(s: &str, mut i: usize) -> (f32, usize) {
    let bytes = s.as_bytes();
    let start = i;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let mut dot = false;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_digit() {
            i += 1;
            continue;
        }
        if c == b'.' && !dot {
            dot = true;
            i += 1;
            continue;
        }
        break;
    }
    (s[start..i].parse::<f32>().unwrap_or(0.), i)
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(style) = &mut path.style {
        style.line_cap = LineCap::Round;
        style.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
    let k = r * 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k), p(cx + k, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k, cy + r), p(cx - r, cy + k));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k), p(cx - k, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k, cy - r), p(cx + r, cy - k));
    path.close();
}

fn ellipse(path: &mut PathBuilder, cx: f32, cy: f32, rx: f32, ry: f32) {
    let kx = rx * 0.55228475;
    let ky = ry * 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(cx + rx, cy));
    path.cubic_bezier_to(p(cx, cy + ry), p(cx + rx, cy + ky), p(cx + kx, cy + ry));
    path.cubic_bezier_to(p(cx - rx, cy), p(cx - kx, cy + ry), p(cx - rx, cy + ky));
    path.cubic_bezier_to(p(cx, cy - ry), p(cx - rx, cy - ky), p(cx - kx, cy - ry));
    path.cubic_bezier_to(p(cx + rx, cy), p(cx + kx, cy - ry), p(cx + rx, cy - ky));
    path.close();
}

fn half_down(path: &mut PathBuilder, cx: f32, cy: f32, rx: f32, ry: f32) {
    let kx = rx * 0.55228475;
    let ky = ry * 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.cubic_bezier_to(p(cx, cy + ry), p(cx + rx, cy + ky), p(cx + kx, cy + ry));
    path.cubic_bezier_to(p(cx - rx, cy), p(cx - kx, cy + ry), p(cx - rx, cy + ky));
}

fn quarter(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, angle: f32) {
    let a1 = angle + std::f32::consts::FRAC_PI_2;
    let (x0, y0) = (cx + r * angle.cos(), cy + r * angle.sin());
    let (x1, y1) = (cx + r * a1.cos(), cy + r * a1.sin());
    let k = 0.55228475 * r;
    let c1 = (x0 - k * angle.sin(), y0 + k * angle.cos());
    let c2 = (x1 + k * a1.sin(), y1 - k * a1.cos());
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(x0, y0));
    path.cubic_bezier_to(p(x1, y1), p(c1.0, c1.1), p(c2.0, c2.1));
}

fn disc(window: &mut Window, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    circle(&mut path, cx, cy, r);
    paint(path, color, window);
}

fn round_rect(path: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.55228475;
    let p = |a: f32, b: f32| point(px(a), px(b));
    path.move_to(p(x + r, y));
    path.line_to(p(x + w - r, y));
    path.cubic_bezier_to(p(x + w, y + r), p(x + w - r + k, y), p(x + w, y + r - k));
    path.line_to(p(x + w, y + h - r));
    path.cubic_bezier_to(
        p(x + w - r, y + h),
        p(x + w, y + h - r + k),
        p(x + w - r + k, y + h),
    );
    path.line_to(p(x + r, y + h));
    path.cubic_bezier_to(p(x, y + h - r), p(x + r - k, y + h), p(x, y + h - r + k));
    path.line_to(p(x, y + r));
    path.cubic_bezier_to(p(x + r, y), p(x, y + r - k), p(x + r - k, y));
    path.close();
}

pub(crate) fn live_pill(opacity: f32, turn: f32, tone: &Palette) -> AnyElement {
    div()
        .ml_auto()
        .h(px(18.))
        .pl(px(4.))
        .pr(px(6.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .rounded(px(4.))
        .bg(hue(tone.brand_bg))
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(tone.brand_fg))
        .opacity(opacity.max(0.001))
        .whitespace_nowrap()
        .child(icon(Glyph::Spin(turn), 10., hue(tone.brand_fg)))
        .child("Investigating")
        .into_any_element()
}

pub(crate) fn chip(name: &str, tone: &Palette) -> AnyElement {
    div()
        .h(px(18.))
        .pl(px(5.))
        .pr(px(6.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .rounded(px(5.))
        .bg(hue(tone.fill))
        .text_size(px(11.))
        .line_height(px(18.))
        .text_color(hue(tone.text))
        .child(icon(Glyph::File, 11., hue(tone.muted)))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(name.to_string()),
        )
        .into_any_element()
}

pub(crate) fn badge(text: &str, bg: u32, fg: u32, pop: f32, end: bool) -> AnyElement {
    let grow = 0.9 + 0.1 * pop;
    let h = 16. * grow;
    let mut el = div()
        .h(px(h))
        .px(px(5. * grow))
        .rounded(px(4. * grow))
        .flex()
        .flex_none()
        .items_center()
        .bg(hue(bg))
        .text_size(px(10.5 * grow))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(fg))
        .opacity(pop.max(0.001))
        .whitespace_nowrap()
        .child(text.to_string());
    if end {
        el = el.ml_auto();
    }
    el.into_any_element()
}

pub(crate) fn evidence(
    slot: u8,
    kind: &str,
    source: &str,
    body: &str,
    tone: &Palette,
) -> AnyElement {
    let mut code = div()
        .id(format!("rct-code-{slot}"))
        .max_h(px(112.))
        .overflow_y_scroll()
        .pt(px(8.))
        .px(px(10.))
        .pb(px(8.))
        .rounded(px(7.))
        .bg(hue(tone.well))
        .shadow(code_shadow(tone.clean))
        .font_family("Menlo")
        .text_size(px(11.5))
        .line_height(px(17.))
        .text_color(hue(tone.ink));
    for line in body.lines() {
        code = code.child(
            div()
                .h(px(17.))
                .line_height(px(17.))
                .whitespace_nowrap()
                .child(pads(line)),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .min_w_0()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w_0()
                .child(
                    div()
                        .flex_none()
                        .text_size(px(10.))
                        .line_height(px(16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(hue(tone.muted))
                        .child(kind.to_uppercase()),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(10.))
                        .line_height(px(16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(hue(tone.faint))
                        .child(source.to_string()),
                ),
        )
        .child(code)
        .into_any_element()
}

fn pads(line: &str) -> String {
    line.replace(' ', "\u{00a0}")
}

pub(crate) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(crate) fn head_bar(opacity: f32, turn: f32, ruled: usize, tone: &Palette) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(2.))
        .pb(px(14.))
        .child(icon(Glyph::Tree, 16., hue(tone.muted)))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(tone.strong))
                .child("Root cause"),
        )
        .child(live_pill(opacity, turn, tone))
        .child(
            div()
                .min_w(px(156.))
                .flex_none()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(hue(tone.muted))
                .text_right()
                .font_features(nums())
                .whitespace_nowrap()
                .child(format!("5 hypotheses \u{00b7} {ruled} ruled out")),
        )
        .into_any_element()
}

pub(crate) fn mark_tile(
    glyph: Glyph,
    color: Hsla,
    opacity: f32,
    tone: &Palette,
    nudge: bool,
) -> AnyElement {
    let mut el = div()
        .size(px(18.))
        .flex_none()
        .rounded(px(5.))
        .bg(hue(tone.card))
        .shadow(rest_shadow(tone.clean))
        .flex()
        .items_center()
        .justify_center()
        .opacity(opacity.max(0.001))
        .child(icon(glyph, 11., color));
    if nudge {
        el = el.mt(px(1.));
    }
    el.into_any_element()
}
