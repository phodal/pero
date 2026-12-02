//! Connectors, marks, and the handoff floor for Agent Crew.
//!
//! Paths are in the tree's local box. Paint adds `bounds.origin`.
//! Elbows are quadratics converted with `cubic_bezier_to`.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn mix_u(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let av = ((a >> shift) & 0xff) as f32;
        let bv = ((b >> shift) & 0xff) as f32;
        (av + (bv - av) * t).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn scale_a(color: u32, factor: f32) -> u32 {
    let a = ((color & 0xff) as f32 * factor).round().clamp(0., 255.) as u32;
    (color & 0xffff_ff00) | a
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

pub(super) fn ease_look(clean: bool, t: f32) -> f32 {
    if clean {
        bez(t, 0.32, 0.72, 0.24, 1.)
    } else {
        bez(t, 0.22, 1., 0.36, 1.)
    }
}

fn ease_out(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

fn comet_ease(t: f32) -> f32 {
    bez(t, 0.45, 0., 0.3, 1.)
}

#[derive(Clone, Copy)]
pub(super) enum Seg {
    Line(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32, f32, f32),
}

fn quad(x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) -> Seg {
    Seg::Cubic(
        x0,
        y0,
        x0 + (cx - x0) * 2. / 3.,
        y0 + (cy - y0) * 2. / 3.,
        x1 + (cx - x1) * 2. / 3.,
        y1 + (cy - y1) * 2. / 3.,
        x1,
        y1,
    )
}

fn start(seg: Seg) -> (f32, f32) {
    match seg {
        Seg::Line(x, y, _, _) | Seg::Cubic(x, y, _, _, _, _, _, _) => (x, y),
    }
}

fn dist(x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let dx = x1 - x0;
    let dy = y1 - y0;
    (dx * dx + dy * dy).sqrt()
}

fn cubic_at(
    x0: f32,
    y0: f32,
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    x1: f32,
    y1: f32,
    t: f32,
) -> (f32, f32) {
    let u = 1. - t;
    let x = u * u * u * x0 + 3. * u * u * t * ax + 3. * u * t * t * bx + t * t * t * x1;
    let y = u * u * u * y0 + 3. * u * u * t * ay + 3. * u * t * t * by + t * t * t * y1;
    (x, y)
}

pub(super) fn segs_len(segs: &[Seg]) -> f32 {
    let mut len = 0.;
    for seg in segs {
        match *seg {
            Seg::Line(x0, y0, x1, y1) => len += dist(x0, y0, x1, y1),
            Seg::Cubic(x0, y0, ax, ay, bx, by, x1, y1) => {
                let (mut px, mut py) = (x0, y0);
                for i in 1..=8 {
                    let (x, y) = cubic_at(x0, y0, ax, ay, bx, by, x1, y1, i as f32 / 8.);
                    len += dist(px, py, x, y);
                    px = x;
                    py = y;
                }
            }
        }
    }
    len
}

/// Wide elbow from the parent's bottom center to the child's top center.
pub(super) fn wide_segs(
    parent_cx: f32,
    parent_bottom: f32,
    child_cx: f32,
    child_top: f32,
) -> Vec<Seg> {
    let (t, n, r, i) = (parent_cx, parent_bottom, child_cx, child_top);
    let o = (n + (i - n) / 2.).round();
    let l = r - t;
    if l.abs() < 12. {
        return vec![Seg::Line(t, n, t, i)];
    }
    let p = l.signum();
    let m = 0_f32.max(8_f32.min(l.abs() / 2.).min((i - o) / 2.));
    let h = 0_f32.max(8_f32.min(l.abs() / 2. - m).min((o - n) / 2.));
    vec![
        Seg::Line(t, n, t, o - h),
        quad(t, o - h, t, o, t + p * h, o),
        Seg::Line(t + p * h, o, r - p * m, o),
        quad(r - p * m, o, r, o, r, o + m),
        Seg::Line(r, o + m, r, i),
    ]
}

/// Side elbow from `(parent_x + hook, parent bottom)` into the child at `child_y + join`.
/// The dot sits on that start point.
pub(super) fn side_segs(
    parent_x: f32,
    parent_bottom: f32,
    child_x: f32,
    child_y: f32,
    hook: f32,
    join: f32,
) -> (Vec<Seg>, f32, f32) {
    let t = parent_x + hook;
    let n = parent_bottom;
    let r = child_x;
    let i = child_y + join;
    let o = 0_f32.max(8_f32.min((r - t) / 2.).min((i - n) / 2.));
    let segs = if r - t < 2. {
        vec![Seg::Line(t, n, t, child_y)]
    } else {
        vec![
            Seg::Line(t, n, t, i - o),
            quad(t, i - o, t, i, t + o, i),
            Seg::Line(t + o, i, r, i),
        ]
    };
    (segs, t, n)
}

#[derive(Clone)]
pub(super) struct LinkDraw {
    pub segs: Vec<Seg>,
    pub color: u32,
    pub rest: bool,
}

#[derive(Clone, Copy)]
pub(super) struct DotDraw {
    pub x: f32,
    pub y: f32,
    pub color: u32,
}

#[derive(Clone)]
pub(super) struct HopDraw {
    pub segs: Vec<Seg>,
    pub color: u32,
    pub back: bool,
    pub delay: f32,
    pub dur: f32,
}

fn pt(ox: f32, oy: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x), px(oy + y))
}

fn stroke(width: f32, cap: LineCap) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = cap;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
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

fn arc(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    let steps = ((sweep.abs() / (PI / 3.)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    path.move_to(pt(ox, oy, cx + r * a0.cos(), cy + r * a0.sin()));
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

fn disc(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    if r <= 0.2 {
        return;
    }
    let mut path = PathBuilder::fill();
    ring(&mut path, ox, oy, cx, cy, r);
    path.close();
    paint(path, color, window);
}

fn fill_rect(window: &mut Window, ox: f32, oy: f32, x: f32, y: f32, w: f32, h: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    path.move_to(pt(ox, oy, x, y));
    path.line_to(pt(ox, oy, x + w, y));
    path.line_to(pt(ox, oy, x + w, y + h));
    path.line_to(pt(ox, oy, x, y + h));
    path.close();
    paint(path, color, window);
}

fn add_segs(path: &mut PathBuilder, ox: f32, oy: f32, segs: &[Seg]) {
    if segs.is_empty() {
        return;
    }
    let (x, y) = start(segs[0]);
    path.move_to(pt(ox, oy, x, y));
    for seg in segs {
        match *seg {
            Seg::Line(_, _, x1, y1) => path.line_to(pt(ox, oy, x1, y1)),
            Seg::Cubic(_, _, ax, ay, bx, by, x1, y1) => {
                path.cubic_bezier_to(pt(ox, oy, x1, y1), pt(ox, oy, ax, ay), pt(ox, oy, bx, by));
            }
        }
    }
}

fn paint_links(
    bounds: Bounds<Pixels>,
    links: &[LinkDraw],
    reveal: f32,
    width: f32,
    window: &mut Window,
) {
    if reveal < 0.02 {
        return;
    }
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    for link in links {
        let len = segs_len(&link.segs);
        if len < 1. {
            continue;
        }
        let mixed = mix_u(link.color, 0xffff_ffff, 0.5);
        let mut path = stroke(width, LineCap::Round);
        add_segs(&mut path, ox, oy, &link.segs);
        let path = if reveal < 0.985 {
            path.dash_array(&[px((len * reveal).max(0.4)), px(len + 8.)])
        } else {
            path
        };
        let color = hue(mixed).opacity(if link.rest { 0.55 } else { 1. });
        paint(path, color, window);
    }
}

pub(super) fn link_layer(play: u32, clean: bool, links: Vec<LinkDraw>, width: f32) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .with_animation(
            format!("crew-draw-{play}"),
            Animation::new(Duration::from_millis(640)),
            move |el, t| {
                let ms = t * 640.;
                let reveal = if ms < 120. {
                    0.
                } else {
                    ease_look(clean, ((ms - 120.) / 520.).clamp(0., 1.))
                };
                let links = links.clone();
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_links(bounds, &links, reveal, width, window)
                        },
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

fn paint_dots(
    bounds: Bounds<Pixels>,
    dots: &[DotDraw],
    reveal: f32,
    width: f32,
    window: &mut Window,
) {
    if reveal < 0.02 {
        return;
    }
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    for dot in dots {
        let mixed = mix_u(dot.color, 0xffff_ffff, 0.5);
        disc(
            window,
            ox,
            oy,
            dot.x,
            dot.y,
            3.,
            hue(0xffff_ffff).opacity(reveal),
        );
        let mut path = stroke(width, LineCap::Round);
        ring(&mut path, ox, oy, dot.x, dot.y, 3.);
        paint(path, hue(mixed).opacity(reveal), window);
    }
}

pub(super) fn dot_layer(play: u32, clean: bool, dots: Vec<DotDraw>, width: f32) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .with_animation(
            format!("crew-dots-{play}"),
            Animation::new(Duration::from_millis(640)),
            move |el, t| {
                let ms = t * 640.;
                let reveal = if ms < 120. {
                    0.
                } else {
                    ease_look(clean, ((ms - 120.) / 520.).clamp(0., 1.))
                };
                let dots = dots.clone();
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_dots(bounds, &dots, reveal, width, window)
                        },
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

fn paint_span(
    origin: (f32, f32),
    segs: &[Seg],
    len: f32,
    start: f32,
    end: f32,
    width: f32,
    color: Hsla,
    window: &mut Window,
) {
    let start = start.clamp(0., len);
    let end = end.clamp(0., len);
    if end - start < 0.4 {
        return;
    }
    let mut path = stroke(width, LineCap::Butt);
    add_segs(&mut path, origin.0, origin.1, segs);
    let path = if start < 0.4 {
        path.dash_array(&[px(end), px(len + 48.)])
    } else {
        path.dash_array(&[px(0.01), px(start - 0.01), px(end - start), px(len + 48.)])
    };
    paint(path, color, window);
}

fn paint_lights(bounds: Bounds<Pixels>, hops: &[HopDraw], elapsed: f32, window: &mut Window) {
    let origin = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
    for hop in hops {
        if hop.dur < 1. {
            continue;
        }
        let local = (elapsed - hop.delay) / hop.dur;
        if !(0. ..=1.).contains(&local) {
            continue;
        }
        let len = segs_len(&hop.segs);
        if len < 1. {
            continue;
        }
        let eased = comet_ease(local);
        let head = if hop.back {
            (len + 22.) + (-22. - len - 22.) * eased
        } else {
            -22. + (len + 44.) * eased
        };
        let color = hue(hop.color);
        let (a, b) = if hop.back {
            (head, head + 44.)
        } else {
            (head - 44., head)
        };
        let core = color.opacity(0.2);
        paint_span(origin, &hop.segs, len, a, b, 4., color.alpha(0.16), window);
        for i in 0..8 {
            let dash = 44. * (8 - i) as f32 / 8.;
            let (a, b) = if hop.back {
                (head, head + dash)
            } else {
                (head - dash, head)
            };
            paint_span(origin, &hop.segs, len, a, b, 1.5, core, window);
        }
    }
}

pub(super) fn light_layer(key: u32, hops: Vec<HopDraw>, done: f32) -> AnyElement {
    let ms = done.max(1.);
    div()
        .absolute()
        .inset_0()
        .with_animation(
            format!("crew-light-{key}"),
            Animation::new(Duration::from_millis(ms as u64)),
            move |el, t| {
                let hops = hops.clone();
                let elapsed = t * ms;
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_lights(bounds, &hops, elapsed, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

fn floor_colors(color: u32) -> [u32; 3] {
    let mid = mix_u(color, 0xffff_ffff, 0.45);
    let dark = mix_u(color, 0x0000_00ff, 0.15);
    [scale_a(mid, 0.55), scale_a(color, 0.5), scale_a(dark, 0.45)]
}

fn paint_floor(bounds: Bounds<Pixels>, color: u32, side: u8, shift_t: f32, window: &mut Window) {
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let shift = shift_t * h.min(w) * 0.62;
    let (cx, cy, radius) = match side {
        1 => (w * 0.5, -w * 0.2 + shift, w * 0.95),
        2 => (-h * 0.15 + shift, h * 0.5, h * 0.95),
        _ => (w * 0.5, h + w * 0.2 - shift, w * 0.95),
    };
    for (i, stop) in floor_colors(color).into_iter().enumerate() {
        disc(
            window,
            ox,
            oy,
            cx,
            cy,
            radius * (1.08 - i as f32 * 0.14),
            hue(stop),
        );
    }
    fill_rect(window, ox, oy, 0., 0., w, h, hue(0xffff_ff66));
}

pub(super) fn floor_wash(key: u32, color: u32, side: u8, radius: f32) -> AnyElement {
    div()
        .id(format!("crew-floor-{key}"))
        .absolute()
        .inset_0()
        .overflow_hidden()
        .rounded(px(radius))
        .with_animation(
            format!("crew-got-{key}"),
            Animation::new(Duration::from_millis(950)),
            move |el, t| {
                let p = ease_out(t);
                let op = if p < 0.3 {
                    1.
                } else {
                    ((1. - p) / 0.7).clamp(0., 1.)
                };
                let shift = ease_io(t);
                el.opacity(op).child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_floor(bounds, color, side, shift, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

const PIXEL_DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

fn pattern(id: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for byte in id.bytes() {
        t = t.wrapping_mul(31).wrapping_add(byte as u32);
    }
    for attempt in 0..64 {
        let n = (t >> (attempt % 26)) & 63;
        let mut cells = [false; 9];
        let mut ones = 0;
        for e in 0..3 {
            let bit = ((n >> (e * 2)) & 1) == 1;
            let bit2 = ((n >> (e * 2 + 1)) & 1) == 1;
            cells[e * 3] = bit;
            cells[e * 3 + 1] = bit2;
            cells[e * 3 + 2] = bit;
            ones += u32::from(bit) + u32::from(bit2) + u32::from(bit);
        }
        if ones >= 5 {
            return cells;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

fn pixel_wave(p: f32) -> f32 {
    if p < 0.5 {
        1. - 0.8 * (p / 0.5)
    } else {
        0.2 + 0.8 * ((p - 0.5) / 0.5)
    }
}

fn paint_pixels(
    bounds: Bounds<Pixels>,
    cells: [bool; 9],
    color: u32,
    phase: Option<f32>,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let ink = hue(color);
    for i in 0..9 {
        let op = if let Some(t) = phase {
            let u = (t - PIXEL_DELAY[i] / 1200.).rem_euclid(1.);
            pixel_wave(ease_io(u))
        } else if cells[i] {
            1.
        } else {
            0.
        };
        if op < 0.03 {
            continue;
        }
        let x = 2. + (i % 3) as f32 * 4.5;
        let y = 2. + (i / 3) as f32 * 4.5;
        let (r, k) = (0.75, 0.75 * 0.552_284_8);
        let (x1, y1) = (x + 3., y + 3.);
        let corners = [
            (x1 - r, y, x1, y + r, x1 - r + k, y, x1, y + k),
            (x1, y1 - r, x1 - r, y1, x1, y1 - k, x1 - k, y1),
            (x + r, y1, x, y1 - r, x + k, y1, x, y1 - k),
            (x, y + r, x + r, y, x, y + k, x + k, y),
        ];
        let mut path = PathBuilder::fill();
        path.move_to(pt(ox, oy, x + r, y));
        for (lx, ly, ex, ey, ax, ay, bx, by) in corners {
            path.line_to(pt(ox, oy, lx, ly));
            path.cubic_bezier_to(pt(ox, oy, ex, ey), pt(ox, oy, ax, ay), pt(ox, oy, bx, by));
        }
        path.close();
        paint(path, ink.alpha(op), window);
    }
}

pub(super) fn pixel_mark(label: String, agent: &str, color: u32, busy: bool) -> AnyElement {
    let cells = pattern(agent);
    if busy {
        div()
            .size(px(16.))
            .with_animation(
                format!("crew-px-{label}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| {
                    el.child(
                        canvas(
                            move |_, _, _| {},
                            move |bounds, _, window, _| {
                                paint_pixels(bounds, cells, color, Some(t), window)
                            },
                        )
                        .size_full(),
                    )
                },
            )
            .into_any_element()
    } else {
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| paint_pixels(bounds, cells, color, None, window),
        )
        .size(px(16.))
        .into_any_element()
    }
}

fn paint_spin(bounds: Bounds<Pixels>, color: Hsla, t: f32, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let side = bounds.size.width.as_f32();
    let (cx, cy) = (side / 2., side / 2.);
    let r = side * 8.5 / 24.;
    let w = side * 2.5 / 24.;
    let mut track = stroke(w, LineCap::Round);
    ring(&mut track, ox, oy, cx, cy, r);
    paint(track, color.alpha(0.25), window);
    let a0 = -PI / 2. + t * TAU;
    let mut path = stroke(w, LineCap::Round);
    arc(&mut path, ox, oy, cx, cy, r, a0, a0 + PI / 2.);
    paint(path, color, window);
}

fn vb(bounds: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    let k = bounds.size.width.as_f32() / 24.;
    point(
        px(bounds.origin.x.as_f32() + x * k),
        px(bounds.origin.y.as_f32() + y * k),
    )
}

fn vb_w(bounds: Bounds<Pixels>, width: f32) -> f32 {
    width * bounds.size.width.as_f32() / 24.
}

fn paint_check(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 2.4), LineCap::Round);
    path.move_to(vb(bounds, 5., 14.));
    path.line_to(vb(bounds, 8.5, 17.5));
    path.line_to(vb(bounds, 19., 6.5));
    paint(path, color, window);
}

fn paint_idle(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let k = bounds.size.width.as_f32() / 24.;
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    disc(window, ox, oy, 12. * k, 12. * k, 3.5 * k, color);
}

fn paint_pause(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 2.6), LineCap::Round);
    path.move_to(vb(bounds, 9., 6.5));
    path.line_to(vb(bounds, 9., 17.5));
    path.move_to(vb(bounds, 15., 6.5));
    path.line_to(vb(bounds, 15., 17.5));
    paint(path, color, window);
}

fn paint_wait(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let k = bounds.size.width.as_f32() / 24.;
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let mut ring_path = stroke(vb_w(bounds, 2.), LineCap::Round);
    ring(&mut ring_path, ox, oy, 12. * k, 12. * k, 10. * k);
    paint(ring_path, color, window);
    let mut hands = stroke(vb_w(bounds, 2.), LineCap::Round);
    hands.move_to(vb(bounds, 12., 7.5));
    hands.line_to(vb(bounds, 12., 12.));
    hands.line_to(vb(bounds, 14.5, 14.5));
    paint(hands, color, window);
}

fn paint_fail(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 2.), LineCap::Round);
    path.move_to(vb(bounds, 12., 4.));
    path.line_to(vb(bounds, 21., 20.));
    path.line_to(vb(bounds, 3., 20.));
    path.close();
    path.move_to(vb(bounds, 12., 9.));
    path.line_to(vb(bounds, 12., 14.));
    paint(path, color, window);
    let k = bounds.size.width.as_f32() / 24.;
    disc(
        window,
        bounds.origin.x.as_f32(),
        bounds.origin.y.as_f32(),
        12. * k,
        17.2 * k,
        0.9 * k,
        color,
    );
}

fn paint_done_icon(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    paint_check(bounds, color, window);
}

pub(super) fn status_icon(label: String, kind: u8, color: Hsla) -> AnyElement {
    if kind == 0 {
        return div()
            .size(px(12.))
            .with_animation(
                format!("crew-spin-{label}"),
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
    let draw = match kind {
        2 => paint_pause,
        3 => paint_wait,
        4 => paint_done_icon,
        5 => paint_fail,
        _ => paint_idle,
    };
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| draw(bounds, color, window),
    )
    .size(px(12.))
    .into_any_element()
}

fn paint_folder(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 1.6), LineCap::Round);
    path.move_to(vb(bounds, 3., 9.));
    path.line_to(vb(bounds, 3., 17.));
    path.line_to(vb(bounds, 21., 17.));
    path.line_to(vb(bounds, 21., 10.5));
    path.line_to(vb(bounds, 13., 10.5));
    path.line_to(vb(bounds, 11., 7.5));
    path.line_to(vb(bounds, 5.5, 7.5));
    path.cubic_bezier_to(vb(bounds, 3., 9.), vb(bounds, 4., 7.5), vb(bounds, 3., 8.));
    paint(path, color, window);
}

fn paint_chevron(bounds: Bounds<Pixels>, color: Hsla, up: bool, window: &mut Window) {
    let y = |v: f32| if up { 24. - v } else { v };
    let mut path = stroke(vb_w(bounds, 1.8), LineCap::Round);
    path.move_to(vb(bounds, 6., y(9.)));
    path.cubic_bezier_to(
        vb(bounds, 12., y(15.)),
        vb(bounds, 10.42, y(15.)),
        vb(bounds, 12., y(15.)),
    );
    path.cubic_bezier_to(
        vb(bounds, 18., y(9.)),
        vb(bounds, 13.58, y(15.)),
        vb(bounds, 18., y(9.)),
    );
    paint(path, color, window);
}

fn paint_arrow(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 1.8), LineCap::Round);
    path.move_to(vb(bounds, 5., 5.));
    path.line_to(vb(bounds, 5., 10.5));
    path.cubic_bezier_to(
        vb(bounds, 8.5, 14.),
        vb(bounds, 5., 12.43),
        vb(bounds, 6.57, 14.),
    );
    path.line_to(vb(bounds, 19., 14.));
    path.move_to(vb(bounds, 15., 10.));
    path.line_to(vb(bounds, 19., 14.));
    path.line_to(vb(bounds, 15., 18.));
    paint(path, color, window);
}

fn paint_close(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 2.), LineCap::Round);
    path.move_to(vb(bounds, 6., 6.));
    path.line_to(vb(bounds, 18., 18.));
    path.move_to(vb(bounds, 18., 6.));
    path.line_to(vb(bounds, 6., 18.));
    paint(path, color, window);
}

fn paint_send(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 2.2), LineCap::Round);
    path.move_to(vb(bounds, 12., 19.));
    path.line_to(vb(bounds, 12., 5.));
    path.move_to(vb(bounds, 6., 11.));
    path.line_to(vb(bounds, 12., 5.));
    path.line_to(vb(bounds, 18., 11.));
    paint(path, color, window);
}

fn paint_menu_check(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 2.2), LineCap::Round);
    path.move_to(vb(bounds, 5., 14.));
    path.line_to(vb(bounds, 8.5, 17.5));
    path.line_to(vb(bounds, 19., 6.5));
    paint(path, color, window);
}

fn glyph(size: f32, color: Hsla, draw: fn(Bounds<Pixels>, Hsla, &mut Window)) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| draw(bounds, color, window),
    )
    .size(px(size))
    .into_any_element()
}

pub(super) fn folder_icon(color: Hsla) -> AnyElement {
    glyph(14., color, paint_folder)
}

pub(super) fn chevron_icon(color: Hsla, open: bool) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_chevron(bounds, color, open, window),
    )
    .size(px(12.))
    .into_any_element()
}

pub(super) fn check_icon(color: Hsla) -> AnyElement {
    glyph(12., color, paint_menu_check)
}

pub(super) fn arrow_icon(color: Hsla) -> AnyElement {
    glyph(11., color, paint_arrow)
}

pub(super) fn close_icon(color: Hsla) -> AnyElement {
    glyph(12., color, paint_close)
}

pub(super) fn send_icon(color: Hsla) -> AnyElement {
    glyph(12., color, paint_send)
}

fn paint_vercel(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    path.move_to(vb(bounds, 0., 22.53));
    path.line_to(vb(bounds, 24., 22.53));
    path.line_to(vb(bounds, 12., 1.48));
    path.close();
    paint(path, color, window);
}

fn paint_linear(bounds: Bounds<Pixels>, _color: Hsla, window: &mut Window) {
    let k = bounds.size.width.as_f32() / 24.;
    disc(
        window,
        bounds.origin.x.as_f32(),
        bounds.origin.y.as_f32(),
        12. * k,
        12. * k,
        9. * k,
        hue(0x5e6a_d2ff),
    );
}

fn paint_github(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let k = bounds.size.width.as_f32() / 24.;
    disc(
        window,
        bounds.origin.x.as_f32(),
        bounds.origin.y.as_f32(),
        12. * k,
        12. * k,
        9. * k,
        color,
    );
}

fn paint_notion(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut path = stroke(vb_w(bounds, 2.2), LineCap::Round);
    path.move_to(vb(bounds, 6., 19.));
    path.line_to(vb(bounds, 6., 5.));
    path.line_to(vb(bounds, 12., 14.));
    path.line_to(vb(bounds, 18., 5.));
    path.line_to(vb(bounds, 18., 19.));
    paint(path, color, window);
}

fn paint_claude(bounds: Bounds<Pixels>, _color: Hsla, window: &mut Window) {
    let color = hue(0xd977_57ff);
    let mut path = stroke(vb_w(bounds, 1.8), LineCap::Round);
    path.move_to(vb(bounds, 12., 3.));
    path.line_to(vb(bounds, 12., 21.));
    path.move_to(vb(bounds, 3., 12.));
    path.line_to(vb(bounds, 21., 12.));
    path.move_to(vb(bounds, 5.5, 5.5));
    path.line_to(vb(bounds, 18.5, 18.5));
    path.move_to(vb(bounds, 18.5, 5.5));
    path.line_to(vb(bounds, 5.5, 18.5));
    paint(path, color, window);
}

pub(super) fn tool_icon(kind: u8, color: Hsla) -> AnyElement {
    let draw = match kind {
        0 => paint_linear,
        1 => paint_github,
        3 => paint_vercel,
        _ => paint_notion,
    };
    glyph(10., color, draw)
}

pub(super) fn model_icon() -> AnyElement {
    glyph(12., hue(0xd977_57ff), paint_claude)
}
