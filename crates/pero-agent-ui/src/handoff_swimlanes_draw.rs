//! Vector paint for Handoff Swimlanes.
//!
//! Path points are stage coordinates. Paint adds `bounds.origin`.
//! Curves are sampled as polylines because dash reveal walks arc length.
//! `cubic_bezier_to` takes the end point first, then the two controls.

use std::f32::consts::FRAC_1_SQRT_2;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

fn hue(color: u32) -> Hsla {
    rgba(color).into()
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

pub(super) fn ease_clean(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn ease_soft(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

pub(super) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

pub(super) fn ease_light(t: f32) -> f32 {
    bez(t, 0.45, 0., 0.3, 1.)
}

pub(super) fn ease_of(clean: bool) -> fn(f32) -> f32 {
    if clean { ease_clean } else { ease_soft }
}

pub(super) fn chain(delay: u64, dur: u64, ease: fn(f32) -> f32) -> Vec<Animation> {
    let main = Animation::new(Duration::from_millis(dur)).with_easing(ease);
    if delay == 0 {
        vec![main]
    } else {
        vec![Animation::new(Duration::from_millis(delay)), main]
    }
}

pub(super) fn repeat_chain(delay: u64, dur: u64) -> Vec<Animation> {
    let main = Animation::new(Duration::from_millis(dur.max(1))).repeat();
    if delay == 0 {
        vec![main]
    } else {
        vec![Animation::new(Duration::from_millis(delay)), main]
    }
}

pub(super) fn path_len(pts: &[(f32, f32)]) -> f32 {
    pts.windows(2)
        .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
        .sum()
}

fn at(origin: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(origin.x + px(x), origin.y + px(y))
}

fn pen(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = if round { LineCap::Round } else { LineCap::Butt };
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn ellipse(path: &mut PathBuilder, map: &impl Fn(f32, f32) -> Point<Pixels>, cx: f32, cy: f32, rx: f32, ry: f32) {
    let k = 0.55228475;
    path.move_to(map(cx + rx, cy));
    path.cubic_bezier_to(map(cx, cy + ry), map(cx + rx, cy + k * ry), map(cx + k * rx, cy + ry));
    path.cubic_bezier_to(map(cx - rx, cy), map(cx - k * rx, cy + ry), map(cx - rx, cy + k * ry));
    path.cubic_bezier_to(map(cx, cy - ry), map(cx - rx, cy - k * ry), map(cx - k * rx, cy - ry));
    path.cubic_bezier_to(map(cx + rx, cy), map(cx + k * rx, cy - ry), map(cx + rx, cy - k * ry));
    path.close();
}

pub(super) fn paint_span(
    window: &mut Window,
    origin: Point<Pixels>,
    pts: &[(f32, f32)],
    from: f32,
    to: f32,
    width: f32,
    color: Hsla,
    round: bool,
) {
    if pts.len() < 2 || to <= from + 0.3 {
        return;
    }
    let mut path = pen(width, round);
    let mut acc = 0.;
    let mut on = false;
    for pair in pts.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        let seg = (x1 - x0).hypot(y1 - y0);
        if seg < 1e-3 {
            continue;
        }
        let lo = from.max(acc);
        let hi = to.min(acc + seg);
        if hi > lo + 0.2 {
            let t0 = (lo - acc) / seg;
            let t1 = (hi - acc) / seg;
            let sx = x0 + (x1 - x0) * t0;
            let sy = y0 + (y1 - y0) * t0;
            let ex = x0 + (x1 - x0) * t1;
            let ey = y0 + (y1 - y0) * t1;
            if !on {
                path.move_to(at(origin, sx, sy));
                on = true;
            }
            path.line_to(at(origin, ex, ey));
        }
        acc += seg;
        if acc >= to {
            break;
        }
    }
    if on {
        paint(path, color, window);
    }
}

#[derive(Clone)]
pub(super) struct DashInk {
    pub pts: Vec<(f32, f32)>,
    pub color: Hsla,
}

pub(super) fn dash_board(dashes: Vec<DashInk>, w: f32, h: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            for dash in &dashes {
                let len = path_len(&dash.pts);
                if len < 4. {
                    continue;
                }
                let mut path = pen(1.5, true).dash_array(&[px(len * 0.012), px(len * 0.018)]);
                path.move_to(at(bounds.origin, dash.pts[0].0, dash.pts[0].1));
                for p in dash.pts.iter().skip(1) {
                    path.line_to(at(bounds.origin, p.0, p.1));
                }
                paint(path, dash.color, window);
            }
        },
    )
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

pub(super) fn line_board(pts: Vec<(f32, f32)>, reveal: f32, color: Hsla, w: f32, h: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let len = path_len(&pts);
            paint_span(window, bounds.origin, &pts, 0., reveal.clamp(0., 1.) * len, 1.5, color, true);
        },
    )
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

pub(super) fn comet_board(pts: Vec<(f32, f32)>, travel: f32, color: Hsla, w: f32, h: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if travel < 0. {
                return;
            }
            let len = path_len(&pts);
            let head = travel.clamp(0., 1.) * len;
            let reach = 56.;
            for step in 1..=8 {
                let span = reach * (step as f32) / 8.;
                paint_span(window, bounds.origin, &pts, (head - span).max(0.), head, 1.5, color.opacity(0.24), false);
            }
        },
    )
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

#[derive(Clone)]
pub(super) struct DotInk {
    pub x: f32,
    pub y: f32,
    pub col: usize,
    pub color: Hsla,
}

#[derive(Clone)]
pub(super) struct HeadInk {
    pub tip: (f32, f32),
    pub col: usize,
    pub color: Hsla,
}

fn ramp(clock: f32, start: f32) -> f32 {
    ease_css(((clock - start) / 240.).clamp(0., 1.))
}

pub(super) fn ink_board(dots: Vec<DotInk>, heads: Vec<HeadInk>, t: f32, card: Hsla, w: f32, h: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let clock = t * 2000.;
            let origin = bounds.origin;
            for dot in &dots {
                let o = ramp(clock, 80. + dot.col as f32 * 70.);
                if o <= 0.02 {
                    continue;
                }
                paint_dot(origin, dot.x, dot.y, dot.color.opacity(o), card.opacity(o), window);
            }
            for head in &heads {
                let o = ramp(clock, 520. + head.col as f32 * 70.);
                if o <= 0.02 {
                    continue;
                }
                paint_head(origin, head.tip, head.color.opacity(o), card.opacity(o), window);
            }
        },
    )
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

pub(super) fn dot_mark(color: Hsla) -> AnyElement {
    let fill = hue(0xffffffff);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let x = bounds.size.width.as_f32() * 0.5;
            let y = bounds.size.height.as_f32() * 0.5;
            paint_dot(bounds.origin, x, y, color, fill, window);
        },
    )
    .size_full()
    .into_any_element()
}

fn paint_dot(origin: Point<Pixels>, x: f32, y: f32, stroke: Hsla, fill: Hsla, window: &mut Window) {
    let map = |px_: f32, py: f32| at(origin, px_, py);
    let mut disk = PathBuilder::fill();
    ellipse(&mut disk, &map, x, y, 3.25, 3.25);
    paint(disk, fill, window);
    let mut ring = pen(1.5, true);
    ellipse(&mut ring, &map, x, y, 3.25, 3.25);
    paint(ring, stroke, window);
}

fn paint_head(origin: Point<Pixels>, tip: (f32, f32), color: Hsla, card: Hsla, window: &mut Window) {
    let (x, y) = tip;
    let mut knock = pen(3., true);
    knock.move_to(at(origin, x - 7., y - 4.));
    knock.line_to(at(origin, x, y));
    knock.line_to(at(origin, x - 7., y + 4.));
    knock.close();
    paint(knock, card, window);
    let mut arrow = PathBuilder::fill();
    arrow.move_to(at(origin, x - 7., y - 4.));
    arrow.line_to(at(origin, x, y));
    arrow.line_to(at(origin, x - 7., y + 4.));
    arrow.close();
    paint(arrow, color, window);
}

const DELAYS: [u64; 9] = [0, 120, 240, 120, 240, 360, 240, 360, 480];

fn pixel_wave(t: f32) -> f32 {
    let (u, down) = if t < 0.5 { (t / 0.5, true) } else { ((t - 0.5) / 0.5, false) };
    let u = ease_io(u);
    if down { 1. - 0.8 * u } else { 0.2 + 0.8 * u }
}

pub(super) fn mark_on(id: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for ch in id.chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for e in 0..64u32 {
        let n = (t >> (e % 26)) & 63;
        let mut bits = [false; 9];
        let mut on = 0u32;
        for row in 0..3u32 {
            let a = ((n >> (row * 2)) & 1) == 1;
            let b = ((n >> (row * 2 + 1)) & 1) == 1;
            let i = (row * 3) as usize;
            bits[i] = a;
            bits[i + 1] = b;
            bits[i + 2] = a;
            on += u32::from(a) * 2 + u32::from(b);
        }
        if on >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

pub(super) fn pixels(
    pattern: &str,
    anim: &str,
    box_px: f32,
    cell: f32,
    gap: f32,
    busy: bool,
    color: Hsla,
    person: bool,
) -> AnyElement {
    let bits = if person { [true; 9] } else { mark_on(pattern) };
    let busy = busy && !person;
    let grid_w = cell * 3. + gap * 2.;
    let mut grid = div().w(px(grid_w)).flex().flex_wrap().gap(px(gap));
    for i in 0..9 {
        let on = bits[i];
        let cell_el = if busy && on {
            let delay = DELAYS[i];
            div()
                .size(px(cell))
                .rounded(px(0.75))
                .bg(color)
                .with_animations(format!("hs-px-{anim}-{i}"), repeat_chain(delay, 1200), move |el, ix, t| {
                    let o = if delay > 0 && ix == 0 { 1. } else { pixel_wave(t) };
                    el.opacity(o)
                })
                .into_any_element()
        } else {
            let mut bit = div().size(px(cell)).rounded(px(0.75)).bg(color);
            if busy {
                bit = bit.opacity(if on { 1. } else { 0.16 });
            } else if !on {
                bit = bit.opacity(0.);
            }
            bit.into_any_element()
        };
        grid = grid.child(cell_el);
    }
    div()
        .size(px(box_px))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(grid)
        .into_any_element()
}

pub(super) fn logo(box_px: f32, mark: f32, color: Hsla) -> AnyElement {
    let mark_el = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.;
            let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut path = PathBuilder::fill();
            path.move_to(p(12., 3.5));
            path.line_to(p(22., 20.5));
            path.line_to(p(2., 20.5));
            path.close();
            paint(path, color, window);
        },
    )
    .size(px(mark));
    div()
        .size(px(box_px))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(mark_el)
        .into_any_element()
}

#[derive(Clone, Copy)]
pub(super) enum Mark {
    Check,
    Cross,
    Clock,
    Dash,
    Close,
    Arrow,
}

pub(super) fn glyph(kind: Mark, color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.;
            let map = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            match kind {
                Mark::Check => {
                    let mut path = pen(2.2 * s, true);
                    path.move_to(map(5., 12.5));
                    path.line_to(map(9.5, 17.));
                    path.line_to(map(19., 7.));
                    paint(path, color, window);
                }
                Mark::Cross => {
                    let mut path = pen(2.2 * s, true);
                    path.move_to(map(17., 7.));
                    path.line_to(map(7., 17.));
                    path.move_to(map(7., 7.));
                    path.line_to(map(17., 17.));
                    paint(path, color, window);
                }
                Mark::Clock => {
                    let mut ring = pen(2. * s, true);
                    ellipse(&mut ring, &map, 12., 12., 8.5, 8.5);
                    paint(ring, color, window);
                    let mut hand = pen(2. * s, true);
                    hand.move_to(map(12., 7.5));
                    hand.line_to(map(12., 12.));
                    hand.line_to(map(15., 14.));
                    paint(hand, color, window);
                }
                Mark::Dash => {
                    let mut path = pen(2.2 * s, true);
                    path.move_to(map(6., 12.));
                    path.line_to(map(18., 12.));
                    paint(path, color, window);
                }
                Mark::Close => {
                    let mut path = pen(2. * s, true);
                    path.move_to(map(18., 6.));
                    path.line_to(map(6., 18.));
                    path.move_to(map(6., 6.));
                    path.line_to(map(18., 18.));
                    paint(path, color, window);
                }
                Mark::Arrow => {
                    let mut path = pen(1.8 * s, true);
                    path.move_to(map(5., 12.));
                    path.line_to(map(19., 12.));
                    path.move_to(map(14., 7.));
                    path.line_to(map(19., 12.));
                    path.line_to(map(14., 17.));
                    paint(path, color, window);
                }
            }
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn ask_amount(t: f32) -> f32 {
    let p = if t < 0.5 { t * 2. } else { (1. - t) * 2. };
    ease_io(p)
}

pub(super) fn diamond(fill: Hsla, ring: Hsla, ring_w: f32, halo: f32, shade: Option<(f32, u32)>) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let map = |x: f32, y: f32| point(px(ox + x), px(oy + y));
            let cx = 18.;
            let cy = 18.;
            if let Some((drop_y, drop_color)) = shade {
                let mut shade_path = PathBuilder::fill();
                diamond_path(&mut shade_path, &map, cx, cy + drop_y, 9., 3.);
                paint(shade_path, hue(drop_color), window);
            }
            if halo > 0.02 {
                let spread = 1. + 3. * halo;
                let mut glow = PathBuilder::fill();
                diamond_path(&mut glow, &map, cx, cy, 9. + spread, 3. + spread);
                paint(glow, ring.opacity((1. - halo).clamp(0., 1.)), window);
            }
            let mut body = PathBuilder::fill();
            diamond_path(&mut body, &map, cx, cy, 9., 3.);
            paint(body, fill, window);
            let edge_r = ring_w.max(0.5);
            let mut edge = pen(edge_r, true);
            diamond_path(&mut edge, &map, cx, cy, 9. + edge_r * 0.5, 3. + edge_r * 0.5);
            paint(edge, ring, window);
        },
    )
    .size(px(36.))
    .into_any_element()
}

fn diamond_path(path: &mut PathBuilder, map: &impl Fn(f32, f32) -> Point<Pixels>, cx: f32, cy: f32, half: f32, rad: f32) {
    let s = FRAC_1_SQRT_2;
    let r = rad.min(half * 0.4);
    let a = half - r;
    let p = |x: f32, y: f32| map(cx + (x - y) * s, cy + (x + y) * s);
    path.move_to(p(a, -half));
    path.line_to(p(-a, -half));
    path.curve_to(p(-half, -a), p(-half, -half));
    path.line_to(p(-half, a));
    path.curve_to(p(-a, half), p(-half, half));
    path.line_to(p(a, half));
    path.curve_to(p(half, a), p(half, half));
    path.line_to(p(half, -a));
    path.curve_to(p(a, -half), p(half, -half));
    path.close();
}

pub(super) fn pulse_dot(color: Hsla) -> AnyElement {
    div()
        .size(px(6.))
        .rounded_full()
        .bg(color)
        .flex_shrink_0()
        .with_animation("hs-pulse", Animation::new(Duration::from_millis(1600)).repeat(), |el, t| {
            let (u, down) = if t < 0.5 { (t / 0.5, true) } else { ((t - 0.5) / 0.5, false) };
            let u = ease_io(u);
            let o = if down { 1. - 0.65 * u } else { 0.35 + 0.65 * u };
            el.opacity(o)
        })
        .into_any_element()
}
