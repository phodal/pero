//! Arcs, marks, and icons for the Petri Net preview.
//!
//! Path points are stage coordinates. Paint adds `bounds.origin`.
//! Elbows are the preview's quadratic corners, drawn with `curve_to`.

use std::f32::consts::PI;
use std::time::Duration;

use gpui_kit::base::animation::EffectTransition;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::petri_net::{hue, PetriNetState, CARD, FAINT, FILL, INK, LINE, MUTED, OK, STRONG, TEXT};

pub(crate) const STAGE_W: f32 = 888.;
pub(crate) const STAGE_H: f32 = 364.;
pub(crate) const STEP_W: f32 = 172.;
pub(crate) const STEP_H: f32 = 94.;
pub(crate) const PLACE: f32 = 28.;

const COL: f32 = 132.;
const ROW: f32 = 118.;
const PAD_X: f32 = 48.;
const PAD_Y: f32 = 64.;
const LAG: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

#[derive(Clone, Copy)]
pub(crate) struct Wire {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub live: bool,
    pub id: u16,
}

pub(crate) fn center(col: f32, row: f32) -> (f32, f32) {
    (PAD_X + col * COL, PAD_Y + row * ROW)
}

pub(crate) fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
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

pub(crate) fn wire_board(wires: &[Wire], dashed: bool, arc: Hsla, blue: Hsla) -> Vec<AnyElement> {
    let mut layers = Vec::new();
    layers.push(static_layer(wires, dashed, arc));
    for wire in wires.iter().copied().filter(|wire| wire.live) {
        layers.push(flow_layer(wire, blue));
    }
    layers
}

pub(crate) fn pixels(seed: &str, key: &str, color: Hsla, busy: bool) -> AnyElement {
    let bits = mark_bits(seed);
    let mut mark = div().relative().size(px(16.)).flex_shrink_0();
    for i in 0..9 {
        if !busy && !bits[i] {
            continue;
        }
        let x = 2. + (i % 3) as f32 * 4.5;
        let y = 2. + (i / 3) as f32 * 4.5;
        let cell = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(3.))
            .rounded(px(0.75))
            .bg(color);
        let cell = if busy {
            let lag = LAG[i];
            let id = format!("{key}-{i}");
            cell.with_animation(
                id,
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| el.opacity(pixel_wave(t, lag)),
            )
            .into_any_element()
        } else {
            cell.into_any_element()
        };
        mark = mark.child(cell);
    }
    mark.into_any_element()
}

pub(crate) fn progress(value: f32, track: Hsla, ink: Hsla) -> AnyElement {
    let value = value.clamp(0., 1.);
    paint_icon(11., move |origin, window| {
        ring(origin, 5.5, 5.5, 4.5, -PI / 2., PI * 1.5, 1.2, track, window);
        if value > 0.001 {
            let sweep = value * PI * 2.;
            ring(origin, 5.5, 5.5, 4.5, -PI / 2., -PI / 2. + sweep, 1.2, ink, window);
        }
    })
}

pub(crate) fn check_icon(size: f32, color: Hsla) -> AnyElement {
    paint_icon(size, move |origin, window| {
        let s = size / 24.;
        let width = (3. * s).max(1.);
        let mut path = pen(width);
        path.move_to(at(origin, 5. * s, 13. * s));
        path.line_to(at(origin, 9. * s, 17. * s));
        path.line_to(at(origin, 19. * s, 7. * s));
        paint(path, color, window);
    })
}

pub(crate) fn need_dot(color: Hsla) -> AnyElement {
    paint_icon(8., move |origin, window| {
        let mut path = pen(1.25);
        path = path.dash_array(&[px(1.6), px(1.5)]);
        circle(&mut path, origin, 4., 4., 3.2);
        paint(path, color, window);
    })
}

pub(crate) fn token_icon(color: Hsla) -> AnyElement {
    let scale = 13. / 16.;
    let cell = |x: f32, y: f32| {
        div()
            .absolute()
            .left(px(x * scale))
            .top(px(y * scale))
            .size(px(4.5 * scale))
            .rounded(px(1.1 * scale))
            .bg(color)
            .into_any_element()
    };
    div()
        .relative()
        .size(px(13.))
        .flex_shrink_0()
        .child(cell(2.5, 8.5))
        .child(cell(9., 8.5))
        .child(cell(5.75, 2.75))
        .into_any_element()
}

pub(crate) fn fired_icon(color: Hsla) -> AnyElement {
    paint_icon(13., move |origin, window| {
        let s = 13. / 16.;
        let mut ring = pen(1.5 * s);
        circle(&mut ring, origin, 8. * s, 8. * s, 6.25 * s);
        paint(ring, color, window);
        let mut tick = pen(1.5 * s);
        tick.move_to(at(origin, 5.4 * s, 8.2 * s));
        tick.line_to(at(origin, 7.2 * s, 10. * s));
        tick.line_to(at(origin, 10.6 * s, 6.4 * s));
        paint(tick, color, window);
    })
}

pub(crate) fn play_icon(color: Hsla) -> AnyElement {
    paint_icon(13., move |origin, window| {
        let s = 13. / 24.;
        let mut path = PathBuilder::fill();
        path.move_to(at(origin, 7.2 * s, 5.4 * s));
        path.line_to(at(origin, 18.2 * s, 12. * s));
        path.line_to(at(origin, 7.2 * s, 18.6 * s));
        path.close();
        paint(path, color, window);
    })
}

pub(crate) fn reset_icon(color: Hsla) -> AnyElement {
    paint_icon(13., move |origin, window| {
        let s = 13. / 24.;
        let mut path = pen(1.9 * s);
        let steps = 28;
        let sweep = PI * 2. - PI / 4.;
        for i in 0..=steps {
            let angle = sweep * (i as f32 / steps as f32);
            let point = at(origin, (12. + 8. * angle.cos()) * s, (12. + 8. * angle.sin()) * s);
            if i == 0 {
                path.move_to(point);
            } else {
                path.line_to(point);
            }
        }
        path.line_to(at(origin, 20. * s, 8.5 * s));
        paint(path, color, window);
        let mut arrow = pen(1.9 * s);
        arrow.move_to(at(origin, 20. * s, 4. * s));
        arrow.line_to(at(origin, 20. * s, 8.5 * s));
        arrow.line_to(at(origin, 15.5 * s, 8.5 * s));
        paint(arrow, color, window);
    })
}

fn static_layer(wires: &[Wire], dashed: bool, color: Hsla) -> AnyElement {
    let wires = wires.to_vec();
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            for wire in &wires {
                let poly = elbow(wire.x0, wire.y0, wire.x1, wire.y1);
                stroke_poly(bounds.origin, &poly.pts, 1.25, color, dashed, window);
                arrow(bounds.origin, &poly, color, window);
            }
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(0.))
    .w(px(STAGE_W))
    .h(px(STAGE_H))
    .into_any_element()
}

fn flow_layer(wire: Wire, blue: Hsla) -> AnyElement {
    div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(STAGE_W))
        .h(px(STAGE_H))
        .with_animation(
            format!("pn-flow-{}", wire.id),
            Animation::new(Duration::from_secs_f64(0.8125)).repeat(),
            move |el, t| {
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_flow(bounds.origin, wire, t, blue, window),
                    )
                    .w(px(STAGE_W))
                    .h(px(STAGE_H)),
                )
            },
        )
        .into_any_element()
}

fn paint_flow(origin: Point<Pixels>, wire: Wire, t: f32, blue: Hsla, window: &mut Window) {
    let poly = elbow(wire.x0, wire.y0, wire.x1, wire.y1);
    if poly.len < 1. {
        return;
    }
    let travel = bez(t, 0.45, 0., 0.25, 1.);
    let head = travel * 1.15 * poly.len;
    let ink = blue.opacity(0.26);
    for frac in [0.22_f32, 0.165, 0.11, 0.055] {
        let span = frac * poly.len;
        let segment = slice(&poly, head - span, head);
        if segment.len() >= 2 {
            stroke_poly(origin, &segment, 2., ink, false, window);
        }
    }
    let tip = tip_alpha(t);
    if tip > 0.02 {
        arrow(origin, &poly, blue.opacity(tip), window);
    }
}

fn tip_alpha(t: f32) -> f32 {
    if t < 0.57 {
        0.
    } else if t < 0.62 {
        (t - 0.57) / 0.05
    } else if t < 0.70 {
        1.
    } else if t < 0.88 {
        1. - (t - 0.70) / 0.18
    } else {
        0.
    }
}

struct Poly {
    pts: Vec<(f32, f32)>,
    len: f32,
}

fn elbow(x0: f32, y0: f32, x1: f32, y1: f32) -> Poly {
    let mut pts = vec![(x0, y0)];
    let dy = y1 - y0;
    if dy.abs() < 1. {
        pts.push((x1, y1));
    } else {
        let mid = ((x0 + x1) / 2.).round();
        let o = 8_f32
            .min(dy.abs() / 2.)
            .min((mid - x0).abs())
            .min((x1 - mid).abs())
            .max(0.);
        let sy = dy.signum();
        let sx = if x1 >= x0 { 1. } else { -1. };
        let hx = mid - sx * o;
        if (hx - x0).abs() > 0.2 {
            pts.push((hx, y0));
        }
        quad(&mut pts, hx, y0, mid, y0, mid, y0 + sy * o);
        let vy = y1 - sy * o;
        if (vy - (y0 + sy * o)).abs() > 0.2 {
            pts.push((mid, vy));
        }
        quad(&mut pts, mid, vy, mid, y1, mid + sx * o, y1);
        if (x1 - (mid + sx * o)).abs() > 0.2 {
            pts.push((x1, y1));
        }
    }
    let mut len = 0.;
    for pair in pts.windows(2) {
        len += dist(pair[0], pair[1]);
    }
    Poly { pts, len }
}

fn quad(pts: &mut Vec<(f32, f32)>, x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) {
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let u = 1. - t;
        pts.push((
            u * u * x0 + 2. * u * t * cx + t * t * x1,
            u * u * y0 + 2. * u * t * cy + t * t * y1,
        ));
    }
}

fn slice(poly: &Poly, start: f32, end: f32) -> Vec<(f32, f32)> {
    let start = start.max(0.);
    let end = end.min(poly.len);
    if end - start < 0.4 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut walked = 0.;
    for pair in poly.pts.windows(2) {
        let seg = dist(pair[0], pair[1]);
        if seg < 0.01 {
            continue;
        }
        let next = walked + seg;
        if next >= start && walked <= end {
            let a = ((start - walked) / seg).clamp(0., 1.);
            let b = ((end - walked) / seg).clamp(0., 1.);
            let p0 = lerp(pair[0], pair[1], a);
            let p1 = lerp(pair[0], pair[1], b);
            if out.last().map(|last| dist(*last, p0)).unwrap_or(1.) > 0.2 {
                out.push(p0);
            }
            out.push(p1);
        }
        walked = next;
    }
    out
}

fn stroke_poly(
    origin: Point<Pixels>,
    pts: &[(f32, f32)],
    width: f32,
    color: Hsla,
    dashed: bool,
    window: &mut Window,
) {
    if pts.len() < 2 {
        return;
    }
    let mut path = pen(width);
    if dashed {
        path = path.dash_array(&[px(4.), px(4.)]);
    }
    path.move_to(at(origin, pts[0].0, pts[0].1));
    for point in pts.iter().skip(1) {
        path.line_to(at(origin, point.0, point.1));
    }
    paint(path, color, window);
}

fn arrow(origin: Point<Pixels>, poly: &Poly, color: Hsla, window: &mut Window) {
    let Some((from, to)) = poly.pts.windows(2).rev().find_map(|pair| {
        (dist(pair[0], pair[1]) > 0.4).then_some((pair[0], pair[1]))
    }) else {
        return;
    };
    let len = dist(from, to);
    let dir = ((to.0 - from.0) / len, (to.1 - from.1) / len);
    let side = (-dir.1, dir.0);
    let tip = (to.0 + dir.0 * 4.9, to.1 + dir.1 * 4.9);
    let a = (to.0 + side.0 * 2.4, to.1 + side.1 * 2.4);
    let b = (to.0 - side.0 * 2.4, to.1 - side.1 * 2.4);
    let mut path = PathBuilder::fill();
    path.move_to(at(origin, a.0, a.1));
    path.line_to(at(origin, tip.0, tip.1));
    path.line_to(at(origin, b.0, b.1));
    path.close();
    paint(path, color, window);
}

fn ring(
    origin: Point<Pixels>,
    cx: f32,
    cy: f32,
    r: f32,
    a0: f32,
    a1: f32,
    width: f32,
    color: Hsla,
    window: &mut Window,
) {
    let span = (a1 - a0).abs();
    if span < 0.02 {
        return;
    }
    let steps = ((span / 0.18).ceil() as i32).clamp(2, 40);
    let mut path = pen(width);
    for i in 0..=steps {
        let angle = a0 + (a1 - a0) * (i as f32 / steps as f32);
        let point = at(origin, cx + r * angle.cos(), cy + r * angle.sin());
        if i == 0 {
            path.move_to(point);
        } else {
            path.line_to(point);
        }
    }
    paint(path, color, window);
}

fn circle(path: &mut PathBuilder, origin: Point<Pixels>, cx: f32, cy: f32, r: f32) {
    let steps = 28;
    for i in 0..=steps {
        let angle = -PI / 2. + PI * 2. * (i as f32 / steps as f32);
        let point = at(origin, cx + r * angle.cos(), cy + r * angle.sin());
        if i == 0 {
            path.move_to(point);
        } else {
            path.line_to(point);
        }
    }
    path.close();
}

fn paint_icon(size: f32, draw: impl Fn(Point<Pixels>, &mut Window) + 'static) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| draw(bounds.origin, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn pixel_wave(t: f32, lag: f32) -> f32 {
    let u = (t - lag / 1200.).rem_euclid(1.);
    let local = if u < 0.5 { u / 0.5 } else { (1. - u) / 0.5 };
    let eased = bez(local, 0.42, 0., 0.58, 1.);
    if u < 0.5 { 1. - 0.8 * eased } else { 0.2 + 0.8 * eased }
}

fn mark_bits(id: &str) -> [bool; 9] {
    let mut t = 0u32;
    for ch in id.chars() {
        t = js_u32(t as f64 * 31. + ch as u32 as f64);
    }
    for step in 0..64u32 {
        let signed = if t >= 0x8000_0000 { t as i64 - 0x1_0000_0000 } else { t as i64 };
        let n = ((signed >> (step % 26)) & 63) as u32;
        let mut bits = [false; 9];
        let mut on = 0u8;
        for i in 0..3u32 {
            let left = (n >> (i * 2)) & 1 == 1;
            let mid = (n >> (i * 2 + 1)) & 1 == 1;
            let row = i as usize * 3;
            bits[row] = left;
            bits[row + 1] = mid;
            bits[row + 2] = left;
            on += u8::from(left) * 2 + u8::from(mid);
        }
        if on >= 5 {
            return bits;
        }
        t = js_u32(t as f64 * 1_103_515_245. + 12_345.);
    }
    [true, false, true, false, true, false, true, false, true]
}

fn js_u32(value: f64) -> u32 {
    value.rem_euclid(4_294_967_296.) as u32
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    (dx * dx + dy * dy).sqrt()
}

fn lerp(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn at(origin: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(origin.x + px(x), origin.y + px(y))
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

pub(crate) struct CardPop {
    pub index: usize,
    pub label: &'static str,
    pub who: &'static str,
    pub mark: &'static str,
    pub color: u32,
    pub tag: &'static str,
    pub tag_fg: u32,
    pub tag_bg: u32,
    pub work: bool,
    pub ready: bool,
    pub clean: bool,
    pub left: f32,
    pub top: f32,
    pub key: u32,
    pub needs: Vec<(&'static str, bool)>,
    pub gives: Vec<&'static str>,
}

pub(crate) fn popover(
    card: CardPop,
    cx: &mut Context<Gallery>,
    pause: impl Fn(&mut PetriNetState) + 'static,
    fire: impl Fn(&mut PetriNetState) + 'static,
) -> AnyElement {
    let body = pop_card(&card, cx, fire);
    div()
        .id(format!("pn-pop-{}", card.index))
        .absolute()
        .left(px(card.left))
        .top(px(card.top))
        .w(px(280.))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            pause(&mut g.petri_net);
            cx.notify();
        }))
        .child(
            EffectTransition::new(Duration::from_millis(180))
                .ease(pop_ease)
                .slide_y(px(-4.), px(0.))
                .fade(0., 1.)
                .apply(body, format!("pn-pop-in-{}", card.key)),
        )
        .into_any_element()
}

fn pop_card(card: &CardPop, cx: &mut Context<Gallery>, fire: impl Fn(&mut PetriNetState) + 'static) -> Div {
    let clean = card.clean;
    let mut body = div()
        .relative()
        .w(px(280.))
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(12.))
        .bg(hue(CARD))
        .text_size(px(if clean { 13. } else { 13.5 }))
        .line_height(px(20.))
        .text_color(hue(TEXT))
        .shadow(pop_shadow())
        .child(pop_head(card))
        .child(pop_io(card));
    if card.ready {
        body = body.child(fire_button(card.index, clean, cx, fire));
    } else {
        drop(fire);
    }
    body
}

fn fire_button(index: usize, clean: bool, cx: &mut Context<Gallery>, fire: impl Fn(&mut PetriNetState) + 'static) -> AnyElement {
    div()
        .id(format!("pn-fire-{index}"))
        .self_end()
        .h(px(28.))
        .px(px(if clean { 12. } else { 14. }))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(if clean { 8. } else { 999. }))
        .bg(hue(STRONG))
        .text_size(px(if clean { 13. } else { 13.5 }))
        .line_height(px(28.))
        .font_weight(weight(clean))
        .text_color(hue(CARD))
        .cursor_pointer()
        .hover(|el| el.opacity(0.88))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            fire(&mut g.petri_net);
            cx.notify();
        }))
        .child("Fire")
        .into_any_element()
}

fn pop_head(card: &CardPop) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .min_w(px(0.))
        .child(
            div()
                .size(px(28.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .overflow_hidden()
                .bg(hue(CARD))
                .shadow(rest_shadow())
                .child(pixels(card.mark, &format!("pn-pop-{}", card.mark), hue(card.color), card.work)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .line_height(px(16.))
                .child(line(card.label, 16., FontWeight::MEDIUM, STRONG, 0.))
                .child(line(card.who, 16., FontWeight::NORMAL, MUTED, 12.)),
        )
        .child(pop_tag(card))
        .into_any_element()
}

fn pop_tag(card: &CardPop) -> AnyElement {
    div()
        .flex_shrink_0()
        .h(px(20.))
        .px(px(7.))
        .flex()
        .items_center()
        .rounded(px(if card.clean { 5. } else { 999. }))
        .bg(hue(card.tag_bg))
        .text_size(px(11.5))
        .line_height(px(20.))
        .font_weight(weight(card.clean))
        .text_color(hue(card.tag_fg))
        .whitespace_nowrap()
        .child(card.tag)
        .into_any_element()
}

fn pop_io(card: &CardPop) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .p(px(8.))
        .px(px(10.))
        .rounded(px(8.))
        .bg(hue(FILL))
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(LINE)).spread_radius(px(0.5)).inset()])
        .text_size(px(12.))
        .line_height(px(20.))
        .child(io_row("Needs", need_list(card)))
        .child(io_row("Gives", give_list(card)))
        .into_any_element()
}

fn io_row(label: &'static str, items: AnyElement) -> AnyElement {
    div()
        .flex()
        .gap(px(12.))
        .min_w(px(0.))
        .child(line(label, 20., FontWeight::NORMAL, MUTED, 0.).w(px(44.)).flex_shrink_0())
        .child(items)
        .into_any_element()
}

fn need_list(card: &CardPop) -> AnyElement {
    if card.needs.is_empty() {
        return quiet("Nothing – it can't fire");
    }
    let mut row = div().flex_1().min_w(px(0.)).flex().flex_wrap().gap_x(px(10.)).gap_y(px(4.));
    for (label, ok) in &card.needs {
        row = row.child(
            div()
                .h(px(20.))
                .flex()
                .items_center()
                .gap(px(5.))
                .max_w_full()
                .text_color(hue(if *ok { INK } else { MUTED }))
                .child(if *ok { check_icon(10., hue(OK)) } else { need_dot(hue(FAINT)) })
                .child(line(label, 20., FontWeight::NORMAL, if *ok { INK } else { MUTED }, 0.).overflow_hidden()),
        );
    }
    row.into_any_element()
}

fn give_list(card: &CardPop) -> AnyElement {
    if card.gives.is_empty() {
        return quiet("Nothing");
    }
    let mut row = div().flex_1().min_w(px(0.)).flex().flex_wrap().gap_x(px(10.)).gap_y(px(4.));
    for label in &card.gives {
        row = row.child(line(label, 20., FontWeight::NORMAL, INK, 0.).max_w_full().overflow_hidden());
    }
    row.into_any_element()
}

fn quiet(text: &'static str) -> AnyElement {
    line(text, 20., FontWeight::NORMAL, MUTED, 0.).into_any_element()
}

fn line(text: &str, h: f32, font: FontWeight, color: u32, size: f32) -> Div {
    let mut row = div()
        .h(px(h))
        .flex()
        .items_center()
        .min_w(px(0.))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .line_height(px(h))
        .font_weight(font)
        .text_color(hue(color))
        .child(text.to_string());
    if size > 0. {
        row = row.text_size(px(size));
    }
    row
}

fn weight(clean: bool) -> FontWeight {
    if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }
}

fn pop_ease(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}

fn rest_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
}

fn pop_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 2., 6., -1., 0x0000000f), shade(0., 14., 32., -8., 0x0000002e)]
}
