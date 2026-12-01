//! Marks for Deep Research Progress.
//!
//! Logo paths are the affectUI demo SVGs. Paint adds `bounds.origin`.
//! Curves, including SVG arcs, go through `cubic_bezier_to`.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease_rsh(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn ease_num(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
}

fn ease_light(t: f32) -> f32 {
    bez(t, 0.45, 0., 0.25, 1.)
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

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla, inset: bool) -> BoxShadow {
    let shadow = BoxShadow::new(px(x), px(y), color)
        .blur_radius(px(blur))
        .spread_radius(px(spread));
    if inset {
        shadow.inset()
    } else {
        shadow
    }
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    GitHub,
    Figma,
    Vercel,
    Salesforce,
    Hubspot,
    Notion,
    Linear,
    OpenAi,
    Claude,
    Gemini,
    Stripe,
    Medium,
    Intercom,
    Pdf,
    Yc,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Icon {
    Check,
    Stop,
    Deeper,
    Doc,
    Globe,
    Cite,
    Lines,
}

pub(super) fn tile(kind: Logo, full: bool, small: bool) -> AnyElement {
    let side = if small { 18. } else { 24. };
    let radius = if small { 5. } else { 7. };
    let mark = if full {
        side
    } else if small {
        11.
    } else {
        14.
    };
    let mut el = div()
        .size(px(side))
        .rounded(px(radius))
        .bg(hue(0xffffffff))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0();
    el = if full {
        el.overflow_hidden().shadow(vec![
            shade(0., 0., 0., 0.5, hue(0x0000001f), true),
            shade(0., 1., 2., 0., hue(0x0000000f), false),
        ])
    } else {
        el.shadow(vec![
            shade(0., 0., 0., 0.5, hue(0x00000014), false),
            shade(0., 1., 2., 0., hue(0x0000000f), false),
        ])
    };
    el.child(logo_mark(kind, mark)).into_any_element()
}

pub(super) fn logo_mark(kind: Logo, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| draw_logo(kind, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn logo_fill(kind: Logo, full: bool) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let bounds = if full {
                bounds
            } else {
                let inset = bounds.size.width * (7. / 36.);
                Bounds {
                    origin: bounds.origin + point(inset, inset),
                    size: bounds.size - size(inset * 2., inset * 2.),
                }
            };
            draw_logo(kind, bounds, window);
        },
    )
    .w_full()
    .h_full()
    .into_any_element()
}

pub(super) fn icon_fill(kind: Icon, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_icon(kind, color, bounds, window),
    )
    .w_full()
    .h_full()
    .into_any_element()
}

pub(super) fn icon(kind: Icon, size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_icon(kind, color, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn pixel(busy: bool, color: Hsla) -> AnyElement {
    const ON: [bool; 9] = [true, true, true, false, true, false, true, false, true];
    const DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
    let mut box_el = div().relative().size(px(16.)).flex_shrink_0();
    for i in 0..9 {
        let x = (i % 3) as f32 * 4.5 + 2.;
        let y = (i / 3) as f32 * 4.5 + 2.;
        let dot = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(3.))
            .rounded(px(0.75))
            .bg(color);
        let dot = if busy {
            let delay = DELAY[i];
            dot.with_animation(
                format!("dr-px-{i}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| {
                    let u = (t + 1. - delay / 1200.) % 1.;
                    let tri = if u < 0.5 { u / 0.5 } else { (1. - u) / 0.5 };
                    let e = tri * tri * (3. - 2. * tri);
                    el.opacity(1. - 0.8 * e)
                },
            )
            .into_any_element()
        } else {
            dot.opacity(if ON[i] { 1. } else { 0. }).into_any_element()
        };
        box_el = box_el.child(dot);
    }
    box_el.into_any_element()
}

pub(super) fn spin(key: &str, color: Hsla) -> AnyElement {
    let mut icon = div().relative().size(px(12.)).flex_shrink_0();
    for i in 0..12 {
        let color = color;
        icon = icon.child(
            div()
                .absolute()
                .inset_0()
                .child(spin_tick(i, color))
                .with_animation(
                    format!("dr-spin-{key}-{i}"),
                    Animation::new(Duration::from_millis(800)).repeat(),
                    move |el, t| {
                        let phase = (t + i as f32 / 12.) % 1.;
                        el.opacity(if phase < 0.28 { 1. } else { 0.22 })
                    },
                ),
        );
    }
    icon.into_any_element()
}

pub(super) fn dash(color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy, s) = square(bounds, 12.);
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            for i in 0..8 {
                let a0 = i as f32 * PI / 4. + 0.08;
                let a1 = a0 + PI / 6.5;
                let mut path = pen(1.25 * s);
                arc(&mut path, 6., 6., 5.375, a0, a1, &at);
                paint(path, color, window);
            }
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn ring(frac: f32, track: Hsla, fill: Hsla) -> AnyElement {
    let frac = frac.clamp(0., 1.);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy, s) = square(bounds, 16.);
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut path = pen(2. * s);
            circle(&mut path, 8., 8., 6., &at);
            paint(path, track, window);
            if frac > 0.001 {
                let mut path = pen(2. * s);
                arc(
                    &mut path,
                    8.,
                    8.,
                    6.,
                    -PI / 2.,
                    -PI / 2. + frac * PI * 2.,
                    &at,
                );
                paint(path, fill, window);
            }
        },
    )
    .size(px(16.))
    .flex_shrink_0()
    .into_any_element()
}

#[derive(Clone, Copy)]
pub(super) struct WireSpec {
    pub d: f32,
    pub u: f32,
    pub f: f32,
    pub p: f32,
    pub dashed: bool,
    pub ms: u32,
    pub wire: Hsla,
    pub blue: Hsla,
    pub card: Hsla,
}

pub(super) fn wire_layer(w: f32, h: f32, spec: Option<WireSpec>) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            if let Some(spec) = spec {
                paint_wire(bounds, spec, window);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

fn paint_icon(kind: Icon, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy, s) = square(bounds, 24.);
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    if kind == Icon::Stop {
        let mut path = fill_pen();
        round_rect(&mut path, 5., 5., 14., 14., 3.5, &at);
        paint(path, color, window);
        return;
    }
    let (d, width) = match kind {
        Icon::Check => ("M5 13l4 4L19 7", 3.),
        Icon::Deeper => ("M17.5 17.5L22 22M20 11C20 6.02944 15.9706 2 11 2C6.02944 2 2 6.02944 2 11C2 15.9706 6.02944 20 11 20C15.9706 20 20 15.9706 20 11ZM11 7.5V14.5M7.5 11H14.5", 1.8),
        Icon::Doc => ("M3.5 10C3.5 6.22876 3.5 4.34315 4.7448 3.17157C5.98959 2 7.99306 2 12 2H12.7727C16.0339 2 17.6645 2 18.7969 2.79784C19.1214 3.02643 19.4094 3.29752 19.6523 3.60289C20.5 4.66867 20.5 6.20336 20.5 9.27273V11.8182C20.5 14.7814 20.5 16.2629 20.0311 17.4462C19.2772 19.3486 17.6829 20.8491 15.6616 21.5586C14.4044 22 12.8302 22 9.68182 22C7.88275 22 6.98322 22 6.26478 21.7478C5.10979 21.3424 4.19875 20.4849 3.76796 19.3979C3.5 18.7217 3.5 17.8751 3.5 16.1818V10ZM8 7H16M8 11.5H16M8 16H12", 1.7),
        Icon::Globe => ("M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0M8 12c0 6 4 10 4 10s4-4 4-10S12 2 12 2 8 6 8 12zM21 15H3M21 9H3", 1.7),
        Icon::Cite => ("M14 16c0-1.9 0-2.8.6-3.4.5-.6 1.5-.6 3.4-.6s2.8 0 3.4.6c.6.6.6 1.5.6 3.4s0 2.8-.6 3.4c-.6.6-1.5.6-3.4.6s-2.8 0-3.4-.6c-.6-.6-.6-1.5-.6-3.4zM14 16v-4.1C14 8.2 16.5 5.1 20 4M2 16c0-1.9 0-2.8.6-3.4C3.2 12 4.1 12 6 12s2.8 0 3.4.6c.6.6.6 1.5.6 3.4s0 2.8-.6 3.4c-.6.6-1.5.6-3.4.6s-2.8 0-3.4-.6C2 18.8 2 17.9 2 16zM2 16v-4.1C2 8.2 4.5 5.1 8 4", 1.7),
        Icon::Lines => ("M3 6h18M3 10h12M3 14h18M3 18h8", 1.7),
        Icon::Stop => return,
    };
    let mut path = pen(width * s);
    trace(&mut path, d, &at);
    paint(path, color, window);
}

fn spin_tick(i: usize, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy, s) = square(bounds, 12.);
            let a = i as f32 * PI / 6.;
            let (c, inner, outer) = (6., 3.3, 5.15);
            let mut path = pen(1.5 * s);
            path.move_to(point(
                px(ox + (c + inner * a.sin()) * s),
                px(oy + (c - inner * a.cos()) * s),
            ));
            path.line_to(point(
                px(ox + (c + outer * a.sin()) * s),
                px(oy + (c - outer * a.cos()) * s),
            ));
            paint(path, color, window);
        },
    )
    .w_full()
    .h_full()
    .into_any_element()
}

fn paint_wire(bounds: Bounds<Pixels>, spec: WireSpec, window: &mut Window) {
    let origin = bounds.origin;
    let pts = connector(spec.d, spec.u, spec.f, spec.p);
    let (cum, len) = lengths(&pts);
    if spec.dashed {
        dash_range(&pts, &cum, 0., len, 4., 4., 1.5, spec.wire, origin, window);
    } else {
        stroke_poly(&pts, 1.25, spec.wire, origin, window);
    }
    if len > 2. {
        let cap = 80f32.min(len * 0.6);
        let dur = (len * 4.5).max(900.);
        let t = ease_light((spec.ms as f32 % dur) / dur);
        let head = t * (len + cap);
        stroke_slice(
            &pts,
            &cum,
            head - cap * 0.55,
            head,
            5.,
            spec.blue.opacity(0.16),
            origin,
            window,
        );
        for i in 0..8 {
            let n = cap * (i as f32 + 1.) / 8.;
            stroke_slice(
                &pts,
                &cum,
                head - n,
                head,
                2.,
                spec.blue.opacity(0.3),
                origin,
                window,
            );
        }
    }
    port(origin, spec.d, spec.u, spec.card, spec.blue, window);
    port(origin, spec.f, spec.p, spec.card, spec.blue, window);
}

fn connector(d: f32, u: f32, f: f32, p: f32) -> Vec<(f32, f32)> {
    let h = p - u;
    let mut pts = Vec::new();
    if h.abs() < 1. {
        push_line(&mut pts, d, u, f, u);
        return pts;
    }
    let m = ((d + f) * 0.5).round();
    let g = 8f32.min(h.abs() * 0.5).min(((f - d) * 0.25).max(0.));
    let s = h.signum();
    push_line(&mut pts, d, u, m - g, u);
    push_quad(&mut pts, m - g, u, m, u, m, u + s * g);
    push_line(&mut pts, m, u + s * g, m, p - s * g);
    push_quad(&mut pts, m, p - s * g, m, p, m + g, p);
    push_line(&mut pts, m + g, p, f, p);
    pts
}

fn push_line(pts: &mut Vec<(f32, f32)>, x0: f32, y0: f32, x1: f32, y1: f32) {
    if pts.is_empty() {
        pts.push((x0, y0));
    }
    let steps = ((x1 - x0).hypot(y1 - y0) / 3.).ceil().clamp(1., 40.) as i32;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        pts.push((x0 + (x1 - x0) * t, y0 + (y1 - y0) * t));
    }
}

fn push_quad(pts: &mut Vec<(f32, f32)>, x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) {
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let u = 1. - t;
        pts.push((
            u * u * x0 + 2. * u * t * cx + t * t * x1,
            u * u * y0 + 2. * u * t * cy + t * t * y1,
        ));
    }
}

fn lengths(pts: &[(f32, f32)]) -> (Vec<f32>, f32) {
    let mut cum = Vec::with_capacity(pts.len());
    let mut total = 0.;
    cum.push(0.);
    for pair in pts.windows(2) {
        total += (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
        cum.push(total);
    }
    (cum, total)
}

fn stroke_poly(
    pts: &[(f32, f32)],
    width: f32,
    color: Hsla,
    origin: Point<Pixels>,
    window: &mut Window,
) {
    if pts.len() < 2 {
        return;
    }
    let mut path = pen(width);
    path.move_to(shift(origin, pts[0]));
    for p in &pts[1..] {
        path.line_to(shift(origin, *p));
    }
    paint(path, color, window);
}

fn stroke_slice(
    pts: &[(f32, f32)],
    cum: &[f32],
    a: f32,
    b: f32,
    width: f32,
    color: Hsla,
    origin: Point<Pixels>,
    window: &mut Window,
) {
    let Some(slice) = clip_pts(pts, cum, a, b) else {
        return;
    };
    stroke_poly(&slice, width, color, origin, window);
}

fn dash_range(
    pts: &[(f32, f32)],
    cum: &[f32],
    from: f32,
    to: f32,
    on: f32,
    off: f32,
    width: f32,
    color: Hsla,
    origin: Point<Pixels>,
    window: &mut Window,
) {
    let mut cursor = from;
    let step = on + off;
    while cursor < to {
        stroke_slice(
            pts,
            cum,
            cursor,
            (cursor + on).min(to),
            width,
            color,
            origin,
            window,
        );
        cursor += step;
    }
}

fn clip_pts(pts: &[(f32, f32)], cum: &[f32], a: f32, b: f32) -> Option<Vec<(f32, f32)>> {
    if pts.len() < 2 || b <= a {
        return None;
    }
    let total = *cum.last().unwrap_or(&0.);
    let a = a.clamp(0., total);
    let b = b.clamp(0., total);
    if b - a < 0.4 {
        return None;
    }
    let mut out = vec![at_len(pts, cum, a)];
    for i in 1..pts.len() - 1 {
        if cum[i] > a && cum[i] < b {
            out.push(pts[i]);
        }
    }
    out.push(at_len(pts, cum, b));
    Some(out)
}

fn at_len(pts: &[(f32, f32)], cum: &[f32], dist: f32) -> (f32, f32) {
    let i = cum
        .iter()
        .position(|c| *c >= dist)
        .unwrap_or(pts.len() - 1)
        .max(1);
    let span = (cum[i] - cum[i - 1]).max(0.001);
    let t = ((dist - cum[i - 1]) / span).clamp(0., 1.);
    (
        pts[i - 1].0 + (pts[i].0 - pts[i - 1].0) * t,
        pts[i - 1].1 + (pts[i].1 - pts[i - 1].1) * t,
    )
}

fn shift(origin: Point<Pixels>, p: (f32, f32)) -> Point<Pixels> {
    point(origin.x + px(p.0), origin.y + px(p.1))
}

fn port(origin: Point<Pixels>, x: f32, y: f32, fill: Hsla, stroke: Hsla, window: &mut Window) {
    let at = |px_: f32, py: f32| point(origin.x + px(px_), origin.y + px(py));
    let mut path = fill_pen();
    circle(&mut path, x, y, 3.25, &at);
    paint(path, fill, window);
    let mut path = pen(1.5);
    circle(&mut path, x, y, 3.25, &at);
    paint(path, stroke, window);
}

fn square(bounds: Bounds<Pixels>, vb: f32) -> (f32, f32, f32) {
    fit(bounds, 0., 0., vb, vb)
}

fn fit(bounds: Bounds<Pixels>, minx: f32, miny: f32, vw: f32, vh: f32) -> (f32, f32, f32) {
    let bw = bounds.size.width.as_f32().max(0.5);
    let bh = bounds.size.height.as_f32().max(0.5);
    let s = (bw / vw).min(bh / vh);
    let ox = bounds.origin.x.as_f32() + (bw - vw * s) * 0.5 - minx * s;
    let oy = bounds.origin.y.as_f32() + (bh - vh * s) * 0.5 - miny * s;
    (ox, oy, s)
}

fn fill_path(
    bounds: Bounds<Pixels>,
    minx: f32,
    miny: f32,
    vw: f32,
    vh: f32,
    d: &str,
    color: impl Into<Background>,
    even: bool,
    tx: f32,
    ty: f32,
    sc: f32,
    window: &mut Window,
) {
    let (ox, oy, s) = fit(bounds, minx, miny, vw, vh);
    let at = |x: f32, y: f32| point(px(ox + (tx + x * sc) * s), px(oy + (ty + y * sc) * s));
    let mut path = if even { fill_even() } else { fill_pen() };
    trace(&mut path, d, &at);
    paint(path, color, window);
}

fn fill_rect(
    bounds: Bounds<Pixels>,
    minx: f32,
    miny: f32,
    vw: f32,
    vh: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: u32,
    window: &mut Window,
) {
    let (ox, oy, s) = fit(bounds, minx, miny, vw, vh);
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = fill_pen();
    path.move_to(at(x, y));
    path.line_to(at(x + w, y));
    path.line_to(at(x + w, y + h));
    path.line_to(at(x, y + h));
    path.close();
    paint(path, hue(color), window);
}

fn fill_even() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(ref mut opt) = path.style {
        opt.fill_rule = FillRule::EvenOdd;
    }
    path
}

fn arc(
    path: &mut PathBuilder,
    cx: f32,
    cy: f32,
    r: f32,
    a0: f32,
    a1: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let sweep = a1 - a0;
    if sweep.abs() < 1e-3 {
        return;
    }
    let segs = (sweep.abs() / (PI / 2.)).ceil().clamp(1., 8.) as i32;
    let dt = sweep / segs as f32;
    path.move_to(at(cx + r * a0.cos(), cy + r * a0.sin()));
    let mut t0 = a0;
    for _ in 0..segs {
        let t1 = t0 + dt;
        let k = (4. / 3.) * (dt / 4.).tan();
        let (c0, s0) = (t0.cos(), t0.sin());
        let (c1, s1) = (t1.cos(), t1.sin());
        path.cubic_bezier_to(
            at(cx + r * c1, cy + r * s1),
            at(cx + r * (c0 - k * s0), cy + r * (s0 + k * c0)),
            at(cx + r * (c1 + k * s1), cy + r * (s1 - k * c1)),
        );
        t0 = t1;
    }
}

fn draw_logo(kind: Logo, bounds: Bounds<Pixels>, window: &mut Window) {
    match kind {
        Logo::GitHub => fill_path(
            bounds,
            0.,
            0.,
            24.,
            24.,
            GITHUB,
            hue(0x181717ff),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::Vercel => fill_path(
            bounds,
            0.,
            0.,
            24.,
            24.,
            VERCEL,
            hue(0x000000ff),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::Salesforce => fill_path(
            bounds,
            0.,
            0.,
            24.,
            24.,
            SALESFORCE,
            hue(0x00a1e0ff),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::Hubspot => fill_path(
            bounds,
            0.,
            0.,
            24.,
            24.,
            HUBSPOT,
            hue(0xff7a59ff),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::Notion => fill_path(
            bounds,
            0.,
            0.,
            24.,
            24.,
            NOTION,
            hue(0x000000ff),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::Linear => fill_path(
            bounds,
            0.,
            0.,
            24.,
            24.,
            LINEAR,
            hue(0x5e6ad2ff),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::OpenAi => fill_path(
            bounds,
            0.,
            0.,
            24.,
            24.,
            OPENAI,
            hue(0x000000ff),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::Claude => fill_path(
            bounds,
            0.,
            0.,
            1200.,
            1200.,
            CLAUDE,
            hue(0xd97757ff),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::Gemini => fill_path(
            bounds,
            0.,
            0.,
            24.,
            24.,
            GEMINI,
            linear_gradient(
                45.,
                LinearColorStop {
                    color: hue(0x1c7dffff),
                    percentage: 0.,
                },
                LinearColorStop {
                    color: hue(0xb04dffff),
                    percentage: 1.,
                },
            ),
            false,
            0.,
            0.,
            1.,
            window,
        ),
        Logo::Figma => {
            let colors = [0x1abcfeff, 0x0acf83ff, 0xff7262ff, 0xf24e1eff, 0xa259ffff];
            let paths = [FIGMA_0, FIGMA_1, FIGMA_2, FIGMA_3, FIGMA_4];
            for i in 0..5 {
                fill_path(
                    bounds,
                    0.,
                    0.,
                    38.,
                    57.,
                    paths[i],
                    hue(colors[i]),
                    false,
                    0.,
                    0.,
                    1.,
                    window,
                );
            }
        }
        Logo::Stripe => {
            fill_rect(
                bounds, -1.45, -1.45, 26.9, 26.9, -2., -2., 28., 28., 0x635bffff, window,
            );
            fill_path(
                bounds,
                -1.45,
                -1.45,
                26.9,
                26.9,
                STRIPE,
                hue(0xffffffff),
                false,
                5.,
                5.,
                0.5833,
                window,
            );
        }
        Logo::Medium => {
            fill_rect(
                bounds, -9.35, -9.35, 42.7, 42.7, -10., -10., 44., 44., 0xec1c24ff, window,
            );
            fill_path(
                bounds,
                -9.35,
                -9.35,
                42.7,
                42.7,
                MEDIUM,
                hue(0xffffffff),
                false,
                0.,
                0.,
                1.,
                window,
            );
        }
        Logo::Intercom => {
            fill_rect(
                bounds, -6.35, -6.35, 36.7, 36.7, -7., -7., 38., 38., 0x1f8dedff, window,
            );
            fill_rect(
                bounds, -6.35, -6.35, 36.7, 36.7, 2.2, 2.2, 19.6, 19.6, 0xffffffff, window,
            );
            fill_path(
                bounds,
                -6.35,
                -6.35,
                36.7,
                36.7,
                INTERCOM,
                hue(0x1f8dedff),
                false,
                0.,
                0.,
                1.,
                window,
            );
        }
        Logo::Pdf => {
            fill_rect(
                bounds, -3.2, -3.2, 30.4, 30.4, -4., -4., 32., 32., 0x000000ff, window,
            );
            fill_rect(
                bounds, -3.2, -3.2, 30.4, 30.4, 4., 5.2, 15.4, 13.6, 0xffffffff, window,
            );
            fill_path(
                bounds,
                -3.2,
                -3.2,
                30.4,
                30.4,
                PDF,
                hue(0x000000ff),
                false,
                0.,
                0.,
                1.,
                window,
            );
        }
        Logo::Yc => {
            fill_rect(
                bounds, -0.3, -0.3, 24.6, 24.6, -1., -1., 26., 26., 0xf0652fff, window,
            );
            fill_rect(
                bounds, -0.3, -0.3, 24.6, 24.6, 6., 5., 12., 14.5, 0xffffffff, window,
            );
            fill_path(
                bounds,
                -0.3,
                -0.3,
                24.6,
                24.6,
                YC,
                hue(0xf0652fff),
                true,
                0.,
                0.,
                1.,
                window,
            );
        }
    }
}
fn fill_pen() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(ref mut opt) = path.style {
        opt.fill_rule = FillRule::NonZero;
    }
    path
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(
    path: &mut PathBuilder,
    cx: f32,
    cy: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}

fn round_rect(
    path: &mut PathBuilder,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    path.move_to(at(x + r, y));
    path.line_to(at(x + w - r, y));
    path.cubic_bezier_to(at(x + w, y + r), at(x + w - r + k, y), at(x + w, y + r - k));
    path.line_to(at(x + w, y + h - r));
    path.cubic_bezier_to(
        at(x + w - r, y + h),
        at(x + w, y + h - r + k),
        at(x + w - r + k, y + h),
    );
    path.line_to(at(x + r, y + h));
    path.cubic_bezier_to(at(x, y + h - r), at(x + r - k, y + h), at(x, y + h - r + k));
    path.line_to(at(x, y + r));
    path.cubic_bezier_to(at(x + r, y), at(x, y + r - k), at(x + r - k, y));
    path.close();
}

fn quad(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x0: f32,
    y0: f32,
    qx: f32,
    qy: f32,
    x: f32,
    y: f32,
) {
    let c1x = x0 + (qx - x0) * (2. / 3.);
    let c1y = y0 + (qy - y0) * (2. / 3.);
    let c2x = x + (qx - x) * (2. / 3.);
    let c2y = y + (qy - y) * (2. / 3.);
    path.cubic_bezier_to(at(x, y), at(c1x, c1y), at(c2x, c2y));
}

fn trace(path: &mut PathBuilder, d: &str, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = b'M';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut lx = 0.;
    let mut ly = 0.;
    let mut qx = 0.;
    let mut qy = 0.;
    let mut prev = b' ';
    let mut guard = 0;
    while i < b.len() && guard < 8000 {
        guard += 1;
        i = skip(b, i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        }
        let rel = cmd.is_ascii_lowercase();
        let smooth_c = matches!(prev, b'C' | b'c' | b'S' | b's');
        let smooth_q = matches!(prev, b'Q' | b'q' | b'T' | b't');
        let at_cmd = i;
        match cmd {
            b'M' | b'm' => {
                let Some((x, y, n)) = read2(b, i) else { break };
                i = n;
                if rel {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                path.move_to(at(cx, cy));
                sx = cx;
                sy = cy;
                lx = cx;
                ly = cy;
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    if rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    if rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'H' | b'h' => {
                while let Some((x, n)) = read1(b, i) {
                    i = n;
                    cx = if rel { cx + x } else { x };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'V' | b'v' => {
                while let Some((y, n)) = read1(b, i) {
                    i = n;
                    cy = if rel { cy + y } else { y };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'C' | b'c' => {
                while let Some((nums, n)) = read_n(b, i, 6) {
                    i = n;
                    let (x1, y1, x2, y2, x, y) =
                        (nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]);
                    let (c1x, c1y, c2x, c2y, ex, ey) = if rel {
                        (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                    } else {
                        (x1, y1, x2, y2, x, y)
                    };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'S' | b's' => {
                while let Some((nums, n)) = read_n(b, i, 4) {
                    i = n;
                    let (x2, y2, x, y) = (nums[0], nums[1], nums[2], nums[3]);
                    let (c1x, c1y) = if smooth_c {
                        (2. * cx - lx, 2. * cy - ly)
                    } else {
                        (cx, cy)
                    };
                    let (c2x, c2y, ex, ey) = if rel {
                        (cx + x2, cy + y2, cx + x, cy + y)
                    } else {
                        (x2, y2, x, y)
                    };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'Q' | b'q' => {
                while let Some((nums, n)) = read_n(b, i, 4) {
                    i = n;
                    let (x1, y1, x, y) = (nums[0], nums[1], nums[2], nums[3]);
                    let (cpx, cpy, ex, ey) = if rel {
                        (cx + x1, cy + y1, cx + x, cy + y)
                    } else {
                        (x1, y1, x, y)
                    };
                    quad(path, at, cx, cy, cpx, cpy, ex, ey);
                    qx = cpx;
                    qy = cpy;
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'T' | b't' => {
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                    let (cpx, cpy) = if smooth_q {
                        (2. * cx - qx, 2. * cy - qy)
                    } else {
                        (cx, cy)
                    };
                    quad(path, at, cx, cy, cpx, cpy, ex, ey);
                    qx = cpx;
                    qy = cpy;
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'A' | b'a' => {
                while let Some((nums, n)) = read_n(b, i, 7) {
                    i = n;
                    let (rx, ry, phi, large, sweep, x, y) = (
                        nums[0],
                        nums[1],
                        nums[2],
                        nums[3] >= 0.5,
                        nums[4] >= 0.5,
                        nums[5],
                        nums[6],
                    );
                    let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                    arc_to(path, at, cx, cy, rx, ry, phi, large, sweep, ex, ey);
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx;
                cy = sy;
                lx = cx;
                ly = cy;
                prev = cmd;
            }
            _ => break,
        }
        if i == at_cmd && cmd != b'Z' && cmd != b'z' {
            break;
        }
    }
}

fn arc_to(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x1: f32,
    y1: f32,
    mut rx: f32,
    mut ry: f32,
    phi_deg: f32,
    large: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) {
    if (x1 - x2).abs() < 1e-5 && (y1 - y2).abs() < 1e-5 {
        return;
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-5 || ry < 1e-5 {
        path.line_to(at(x2, y2));
        return;
    }
    let phi = phi_deg.to_radians();
    let (sp, cp) = (phi.sin(), phi.cos());
    let (dx, dy) = ((x1 - x2) / 2., (y1 - y2) / 2.);
    let x1p = cp * dx + sp * dy;
    let y1p = -sp * dx + cp * dy;
    let lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lam > 1. {
        let scale = lam.sqrt();
        rx *= scale;
        ry *= scale;
    }
    let (rx2, ry2) = (rx * rx, ry * ry);
    let num = (rx2 * ry2 - rx2 * y1p * y1p - ry2 * x1p * x1p).max(0.);
    let den = (rx2 * y1p * y1p + ry2 * x1p * x1p).max(1e-12);
    let coef = (if large == sweep { -1. } else { 1. }) * (num / den).sqrt();
    let cxp = coef * rx * y1p / ry;
    let cyp = coef * -ry * x1p / rx;
    let cx = cp * cxp - sp * cyp + (x1 + x2) / 2.;
    let cy = sp * cxp + cp * cyp + (y1 + y2) / 2.;
    let theta1 = ang(1., 0., (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut dtheta = ang(
        (x1p - cxp) / rx,
        (y1p - cyp) / ry,
        (-x1p - cxp) / rx,
        (-y1p - cyp) / ry,
    );
    if !sweep && dtheta > 0. {
        dtheta -= std::f32::consts::TAU;
    }
    if sweep && dtheta < 0. {
        dtheta += std::f32::consts::TAU;
    }
    if dtheta.abs() < 1e-4 {
        path.line_to(at(x2, y2));
        return;
    }
    let segs = (dtheta.abs() / std::f32::consts::FRAC_PI_2)
        .ceil()
        .clamp(1., 8.) as i32;
    let dt = dtheta / segs as f32;
    let mut t0 = theta1;
    for _ in 0..segs {
        let t1 = t0 + dt;
        let k = (4. / 3.) * (dt / 4.).tan();
        let (c0, s0) = (t0.cos(), t0.sin());
        let (c1, s1) = (t1.cos(), t1.sin());
        let map = |x: f32, y: f32| {
            let (x, y) = (x * rx, y * ry);
            at(cx + cp * x - sp * y, cy + sp * x + cp * y)
        };
        path.cubic_bezier_to(
            map(c1, s1),
            map(c0 - k * s0, s0 + k * c0),
            map(c1 + k * s1, s1 - k * c1),
        );
        t0 = t1;
    }
    path.line_to(at(x2, y2));
}

fn ang(ux: f32, uy: f32, vx: f32, vy: f32) -> f32 {
    let ul = (ux * ux + uy * uy).sqrt();
    let vl = (vx * vx + vy * vy).sqrt();
    if ul < 1e-6 || vl < 1e-6 {
        return 0.;
    }
    let dot = ((ux * vx + uy * vy) / (ul * vl)).clamp(-1., 1.);
    let mut a = dot.acos();
    if ux * vy - uy * vx < 0. {
        a = -a;
    }
    a
}

fn skip(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b',') {
        i += 1;
    }
    i
}

fn read1(b: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(b, i);
    if i >= b.len() || b[i].is_ascii_alphabetic() {
        return None;
    }
    read_num(b, i)
}

fn read2(b: &[u8], i: usize) -> Option<(f32, f32, usize)> {
    let (x, i) = read1(b, i)?;
    let (y, i) = read1(b, i)?;
    Some((x, y, i))
}

fn read_n(b: &[u8], i: usize, n: usize) -> Option<(Vec<f32>, usize)> {
    let mut i = i;
    let mut nums = Vec::with_capacity(n);
    for _ in 0..n {
        let (v, next) = read1(b, i)?;
        nums.push(v);
        i = next;
    }
    Some((nums, i))
}

fn read_num(b: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(b, i);
    if i >= b.len() {
        return None;
    }
    let start = i;
    let mut i = i;
    if b[i] == b'+' || b[i] == b'-' {
        i += 1;
    }
    if i >= b.len() {
        return None;
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_digit() {
            saw_digit = true;
            i += 1;
        } else if c == b'.' && !saw_dot {
            saw_dot = true;
            i += 1;
        } else {
            break;
        }
    }
    if !saw_digit {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let exp = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp {
            i = j;
        }
    }
    let text = std::str::from_utf8(&b[start..i]).ok()?;
    Some((svg_num(text)?, i))
}

fn svg_num(text: &str) -> Option<f32> {
    if let Ok(v) = text.parse::<f32>() {
        return Some(v);
    }
    let fixed = if let Some(rest) = text.strip_prefix("-.") {
        format!("-0.{rest}")
    } else if let Some(rest) = text.strip_prefix("+.") {
        format!("0.{rest}")
    } else if let Some(rest) = text.strip_prefix('.') {
        format!("0.{rest}")
    } else {
        return None;
    };
    fixed.parse().ok()
}
const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const VERCEL: &str = "M24 22.525H0l12-21.05 12 21.05z";
const SALESFORCE: &str = "M10.006 5.415a4.195 4.195 0 013.045-1.306c1.56 0 2.954.9 3.69 2.205.63-.3 1.35-.45 2.1-.45 2.85 0 5.159 2.34 5.159 5.22s-2.31 5.22-5.176 5.22c-.345 0-.69-.044-1.02-.104a3.75 3.75 0 01-3.3 1.95c-.6 0-1.155-.15-1.65-.375A4.314 4.314 0 018.88 20.4a4.302 4.302 0 01-4.05-2.82c-.27.062-.54.076-.825.076-2.204 0-4.005-1.8-4.005-4.05 0-1.5.811-2.805 2.01-3.51-.255-.57-.39-1.2-.39-1.846 0-2.58 2.1-4.65 4.65-4.65 1.53 0 2.85.705 3.72 1.8";
const HUBSPOT: &str = "M18.164 7.93V5.084a2.198 2.198 0 001.267-1.978v-.067A2.2 2.2 0 0017.238.845h-.067a2.2 2.2 0 00-2.193 2.193v.067a2.196 2.196 0 001.252 1.973l.013.006v2.852a6.22 6.22 0 00-2.969 1.31l.012-.01-7.828-6.095A2.497 2.497 0 104.3 4.656l-.012.006 7.697 5.991a6.176 6.176 0 00-1.038 3.446c0 1.343.425 2.588 1.147 3.607l-.013-.02-2.342 2.343a1.968 1.968 0 00-.58-.095h-.002a2.033 2.033 0 102.033 2.033 1.978 1.978 0 00-.1-.595l.005.014 2.317-2.317a6.247 6.247 0 104.782-11.134l-.036-.005zm-.964 9.378a3.206 3.206 0 113.215-3.207v.002a3.206 3.206 0 01-3.207 3.207z";
const NOTION: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";
const LINEAR: &str = "M2.886 4.18A11.982 11.982 0 0 1 11.99 0C18.624 0 24 5.376 24 12.009c0 3.64-1.62 6.903-4.18 9.105L2.887 4.18ZM1.817 5.626l16.556 16.556c-.524.33-1.075.62-1.65.866L.951 7.277c.247-.575.537-1.126.866-1.65ZM.322 9.163l14.515 14.515c-.71.172-1.443.282-2.195.322L0 11.358a12 12 0 0 1 .322-2.195Zm-.17 4.862 9.823 9.824a12.02 12.02 0 0 1-9.824-9.824Z";
const OPENAI: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const CLAUDE: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const FIGMA_0: &str = "M19 28.5a9.5 9.5 0 1 1 19 0 9.5 9.5 0 0 1-19 0Z";
const FIGMA_1: &str = "M0 47.5A9.5 9.5 0 0 1 9.5 38H19v9.5a9.5 9.5 0 1 1-19 0Z";
const FIGMA_2: &str = "M19 0v19h9.5a9.5 9.5 0 1 0 0-19H19Z";
const FIGMA_3: &str = "M0 9.5A9.5 9.5 0 0 0 9.5 19H19V0H9.5A9.5 9.5 0 0 0 0 9.5Z";
const FIGMA_4: &str = "M0 28.5A9.5 9.5 0 0 0 9.5 38H19V19H9.5A9.5 9.5 0 0 0 0 28.5Z";
const STRIPE: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";
const MEDIUM: &str = "M23.63 15.3c-.71-.745-2.166-1.17-4.224-1.17-1.1 0-2.377.106-3.761.354a19.443 19.443 0 0 1-2.307-2.661c-.532-.71-.994-1.49-1.42-2.236.817-2.484 1.207-4.507 1.207-5.962 0-1.632-.603-3.336-2.342-3.336-.532 0-1.065.32-1.349.781-.78 1.384-.425 4.4.923 7.381a60.277 60.277 0 0 1-1.703 4.507c-.568 1.349-1.207 2.733-1.917 4.01C2.834 18.53.314 20.34.03 21.758c-.106.533.071 1.03.462 1.42.142.107.639.533 1.49.533 2.59 0 5.323-4.188 6.707-6.707 1.065-.355 2.13-.71 3.194-.994a34.963 34.963 0 0 1 3.407-.745c2.732 2.448 5.145 2.839 6.352 2.839 1.49 0 2.023-.604 2.2-1.1.32-.64.106-1.349-.213-1.704zm-1.42 1.03c-.107.532-.64.887-1.384.887-.213 0-.39-.036-.604-.071-1.348-.32-2.626-.994-3.903-2.059a17.717 17.717 0 0 1 2.98-.248c.746 0 1.385.035 1.81.142.497.106 1.278.426 1.1 1.348zm-7.524-1.668a38.01 38.01 0 0 0-2.945.674 39.68 39.68 0 0 0-2.52.745 40.05 40.05 0 0 0 1.207-2.555c.426-.994.78-2.023 1.136-2.981.354.603.745 1.207 1.135 1.739a50.127 50.127 0 0 0 1.987 2.378zM10.038 1.46a.768.768 0 0 1 .674-.425c.745 0 .887.851.887 1.526 0 1.135-.355 2.874-.958 4.861-1.03-2.768-1.1-5.074-.603-5.962zM6.134 17.997c-1.81 2.981-3.549 4.826-4.613 4.826a.872.872 0 0 1-.532-.177c-.213-.213-.32-.461-.249-.745.213-1.065 2.271-2.555 5.394-3.904Z";
const INTERCOM: &str = "M21 0H3C1.343 0 0 1.343 0 3v18c0 1.658 1.343 3 3 3h18c1.658 0 3-1.342 3-3V3c0-1.657-1.342-3-3-3zm-5.801 4.399c0-.44.36-.8.802-.8.44 0 .8.36.8.8v10.688c0 .442-.36.801-.8.801-.443 0-.802-.359-.802-.801V4.399zM11.2 3.994c0-.44.357-.799.8-.799s.8.359.8.799v11.602c0 .44-.357.8-.8.8s-.8-.36-.8-.8V3.994zm-4 .405c0-.44.359-.8.799-.8.443 0 .802.36.802.8v10.688c0 .442-.36.801-.802.801-.44 0-.799-.359-.799-.801V4.399zM3.199 6c0-.442.36-.8.802-.8.44 0 .799.358.799.8v7.195c0 .441-.359.8-.799.8-.443 0-.802-.36-.802-.8V6zM20.52 18.202c-.123.105-3.086 2.593-8.52 2.593-5.433 0-8.397-2.486-8.521-2.593-.335-.288-.375-.792-.086-1.128.285-.334.79-.375 1.125-.09.047.041 2.693 2.211 7.481 2.211 4.848 0 7.456-2.186 7.479-2.207.334-.289.839-.25 1.128.086.289.336.25.84-.086 1.128zm.281-5.007c0 .441-.36.8-.801.8-.441 0-.801-.36-.801-.8V6c0-.442.361-.8.801-.8.441 0 .801.357.801.8v7.195z";
const PDF: &str = "M4.21 0A4.201 4.201 0 0 0 0 4.21v15.58A4.201 4.201 0 0 0 4.21 24h15.58A4.201 4.201 0 0 0 24 19.79v-1.093c-.137.013-.278.02-.422.02-2.577 0-4.027-2.146-4.09-4.832a7.592 7.592 0 0 1 .022-.708c.093-1.186.475-2.241 1.105-3.022a3.885 3.885 0 0 1 1.395-1.1c.468-.237 1.127-.367 1.664-.367h.023c.101 0 .202.004.303.01V4.211A4.201 4.201 0 0 0 19.79 0Zm.198 5.583h4.165l3.588 8.435 3.59-8.435h3.864v.146l-.019.004c-.705.16-1.063.397-1.063 1.254h-.003l.003 10.274c.06.676.424.885 1.063 1.03l.02.004v.145h-4.923v-.145l.019-.005c.639-.144.994-.353 1.054-1.03V7.267l-4.745 11.15h-.261L6.15 7.569v9.445c0 .857.358 1.094 1.063 1.253l.02.004v.147H4.405v-.147l.019-.004c.705-.16 1.065-.397 1.065-1.253V6.987c0-.857-.358-1.094-1.064-1.254l-.018-.004zm19.25 3.668c-1.086.023-1.733 1.323-1.813 3.124H24V9.298a1.378 1.378 0 0 0-.342-.047Zm-1.862 3.632c-.1 1.756.86 3.239 2.204 3.634v-3.634z";
const YC: &str = "M0 24V0h24v24H0zM6.951 5.896l4.112 7.708v5.064h1.583v-4.972l4.148-7.799h-1.749l-2.457 4.875c-.372.745-.688 1.434-.688 1.434s-.297-.708-.651-1.434L8.831 5.896h-1.88z";
const GEMINI: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81Z";
