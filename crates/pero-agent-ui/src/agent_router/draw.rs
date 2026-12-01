//! Paths, marks and icons for the Agent Router preview.
//!
//! Link elbows follow the lanes layout. The traveling light is the demo's
//! eight stacked dashes: the head moves from just before the path to just past
//! the end, over `max(380, min(728, length / 160 * 520))` ms.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let ca = ((a >> shift) & 0xff) as f32;
        let cb = ((b >> shift) & 0xff) as f32;
        (ca * t + cb * (1. - t)).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | 0xff
}

pub(super) fn ease_clean(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn ease_default(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_light(t: f32) -> f32 {
    bez(t, 0.45, 0., 0.3, 1.)
}

pub(super) fn ease_io(t: f32) -> f32 {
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

pub(super) fn ease_of(clean: bool) -> fn(f32) -> f32 {
    if clean {
        ease_clean
    } else {
        ease_default
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pt {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy)]
pub(super) enum Seg {
    Line(Pt),
    Cubic(Pt, Pt, Pt),
}

#[derive(Clone)]
pub(super) struct Curve {
    pub start: Pt,
    segs: Vec<Seg>,
}

impl Curve {
    fn new(x: f32, y: f32) -> Self {
        Self {
            start: Pt { x, y },
            segs: Vec::new(),
        }
    }

    fn end(&self) -> Pt {
        self.segs
            .last()
            .copied()
            .map(Seg::end)
            .unwrap_or(self.start)
    }

    fn line(&mut self, x: f32, y: f32) {
        self.segs.push(Seg::Line(Pt { x, y }));
    }

    fn quad(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let a = self.end();
        let c1 = Pt {
            x: a.x + (cx - a.x) * 2. / 3.,
            y: a.y + (cy - a.y) * 2. / 3.,
        };
        let c2 = Pt {
            x: x + (cx - x) * 2. / 3.,
            y: y + (cy - y) * 2. / 3.,
        };
        self.segs.push(Seg::Cubic(c1, c2, Pt { x, y }));
    }
}

impl Seg {
    fn end(self) -> Pt {
        match self {
            Self::Line(b) | Self::Cubic(_, _, b) => b,
        }
    }
}

pub(super) fn vline(x: f32, y0: f32, y1: f32) -> Curve {
    let mut curve = Curve::new(x, y0);
    curve.line(x, y1);
    curve
}

pub(super) fn hline(x0: f32, x1: f32, y: f32) -> Curve {
    let mut curve = Curve::new(x0, y);
    curve.line(x1, y);
    curve
}

/// Rounded elbow from the router foot to an agent head. A near-vertical run stays straight.
pub(super) fn elbow(x0: f32, y0: f32, x1: f32, y1: f32) -> Curve {
    let mid = (y0 + (y1 - y0) / 2.).round();
    let f = x1 - x0;
    if f.abs() < 12. {
        return vline(x0, y0, y1);
    }
    let p = f.signum();
    let m = 0f32.max(8f32.min(f.abs() / 2.).min((y1 - mid) / 2.));
    let h = 0f32.max(8f32.min(f.abs() / 2. - m).min((mid - y0) / 2.));
    let mut curve = Curve::new(x0, y0);
    curve.line(x0, mid - h);
    curve.quad(x0, mid, x0 + p * h, mid);
    curve.line(x1 - p * m, mid);
    curve.quad(x1, mid, x1, mid + m);
    curve.line(x1, y1);
    curve
}

pub(super) fn curve_len(curve: &Curve) -> f32 {
    let mut len = 0.;
    let mut cur = curve.start;
    for seg in &curve.segs {
        len += match *seg {
            Seg::Line(b) => dist(cur, b),
            Seg::Cubic(c1, c2, b) => cubic_len(cur, c1, c2, b),
        };
        cur = seg.end();
    }
    len
}

/// Travel time for one hop, matching `max(380, min(m * 1.4, length / 160 * m))` with m = 520.
pub(super) fn hop_ms(len: f32) -> f32 {
    (len / 160. * 520.).clamp(380., 728.)
}

fn dist(a: Pt, b: Pt) -> f32 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    (dx * dx + dy * dy).sqrt()
}

fn cubic_len(p0: Pt, p1: Pt, p2: Pt, p3: Pt) -> f32 {
    let mut len = 0.;
    let mut prev = p0;
    for i in 1..=8 {
        let p = cubic_at(p0, p1, p2, p3, i as f32 / 8.);
        len += dist(prev, p);
        prev = p;
    }
    len
}

fn cubic_at(p0: Pt, p1: Pt, p2: Pt, p3: Pt, t: f32) -> Pt {
    let u = 1. - t;
    Pt {
        x: u * u * u * p0.x + 3. * u * u * t * p1.x + 3. * u * t * t * p2.x + t * t * t * p3.x,
        y: u * u * u * p0.y + 3. * u * u * t * p1.y + 3. * u * t * t * p2.y + t * t * t * p3.y,
    }
}

fn point_at(curve: &Curve, dist_along: f32) -> Pt {
    let mut left = dist_along.max(0.);
    let mut cur = curve.start;
    for seg in &curve.segs {
        let (step, end) = match *seg {
            Seg::Line(b) => (dist(cur, b), b),
            Seg::Cubic(c1, c2, b) => (cubic_len(cur, c1, c2, b), b),
        };
        if left <= step || step < 0.001 {
            let t = if step < 0.001 { 1. } else { left / step };
            return match *seg {
                Seg::Line(b) => Pt {
                    x: cur.x + (b.x - cur.x) * t,
                    y: cur.y + (b.y - cur.y) * t,
                },
                Seg::Cubic(c1, c2, b) => cubic_at(cur, c1, c2, b, t),
            };
        }
        left -= step;
        cur = end;
    }
    curve.end()
}

pub(super) struct Wire {
    pub curve: Curve,
    pub alpha: f32,
    pub ghost: bool,
    pub fade: bool,
}

pub(super) fn wires(
    items: Vec<Wire>,
    reveal: f32,
    link: Hsla,
    ghost: Hsla,
    w: f32,
    h: f32,
) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            for wire in &items {
                paint_wire(bounds.origin, wire, reveal, link, ghost, window);
            }
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(0.))
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

fn paint_wire(
    origin: Point<Pixels>,
    wire: &Wire,
    reveal: f32,
    link: Hsla,
    ghost: Hsla,
    window: &mut Window,
) {
    if wire.alpha < 0.01 {
        return;
    }
    let color = if wire.ghost { ghost } else { link };
    let color = color.opacity(wire.alpha);
    if wire.ghost {
        paint_curve(
            origin,
            &wire.curve,
            1.5,
            true,
            Some((3., 3.)),
            color,
            window,
        );
        return;
    }
    if reveal < 0.02 {
        return;
    }
    if wire.fade {
        paint_faded(origin, &wire.curve, reveal, color, window);
        return;
    }
    let len = curve_len(&wire.curve).max(1.);
    let dash = if reveal < 0.995 {
        Some((len * reveal, len + 32.))
    } else {
        None
    };
    paint_curve(origin, &wire.curve, 1.5, true, dash, color, window);
}

fn paint_faded(
    origin: Point<Pixels>,
    curve: &Curve,
    reveal: f32,
    color: Hsla,
    window: &mut Window,
) {
    let len = curve_len(curve).max(1.);
    let end = len * reveal.clamp(0., 1.);
    let steps = 18;
    for i in 0..steps {
        let a = len * i as f32 / steps as f32;
        if a >= end {
            break;
        }
        let b = (len * (i + 1) as f32 / steps as f32).min(end);
        let along = b / len;
        let fade = if along <= 0.25 {
            1.
        } else {
            ((1. - along) / 0.75).max(0.)
        };
        if fade < 0.02 {
            continue;
        }
        paint_span(origin, curve, a, b, 1.5, true, color.opacity(fade), window);
    }
}

fn paint_curve(
    origin: Point<Pixels>,
    curve: &Curve,
    width: f32,
    round: bool,
    dash: Option<(f32, f32)>,
    color: Hsla,
    window: &mut Window,
) {
    let mut path = pen(width, round, dash);
    path.move_to(at(origin, curve.start));
    for seg in &curve.segs {
        match *seg {
            Seg::Line(b) => path.line_to(at(origin, b)),
            Seg::Cubic(c1, c2, b) => {
                path.cubic_bezier_to(at(origin, b), at(origin, c1), at(origin, c2))
            }
        }
    }
    paint(path, color, window);
}

fn paint_span(
    origin: Point<Pixels>,
    curve: &Curve,
    a: f32,
    b: f32,
    width: f32,
    round: bool,
    color: Hsla,
    window: &mut Window,
) {
    if b - a < 0.6 {
        return;
    }
    let steps = ((b - a) / 4.).ceil().max(1.) as i32;
    let mut path = pen(width, round, None);
    for i in 0..=steps {
        let p = point_at(curve, a + (b - a) * i as f32 / steps as f32);
        let q = at(origin, p);
        if i == 0 {
            path.move_to(q);
        } else {
            path.line_to(q);
        }
    }
    paint(path, color, window);
}

pub(super) fn comet(
    id: String,
    curve: Curve,
    dur_ms: u64,
    color: Hsla,
    w: f32,
    h: f32,
) -> AnyElement {
    div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(w))
        .h(px(h))
        .with_animation(
            id,
            Animation::new(Duration::from_millis(dur_ms)).with_easing(ease_light),
            move |el, t| {
                let curve = curve.clone();
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_comet(bounds.origin, &curve, t, color, window)
                        },
                    )
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
                    .w(px(w))
                    .h(px(h)),
                )
            },
        )
        .into_any_element()
}

fn paint_comet(origin: Point<Pixels>, curve: &Curve, t: f32, color: Hsla, window: &mut Window) {
    let len = curve_len(curve);
    if len < 1. {
        return;
    }
    let center = -22. + t.clamp(0., 1.) * (len + 44.);
    paint_span(
        origin,
        curve,
        (center - 22.).max(0.),
        (center + 6.).min(len),
        4.5,
        true,
        color.opacity(0.16),
        window,
    );
    for tail in [44., 38.5, 33., 27.5, 22., 16.5, 11., 5.5] {
        let a = (center - tail / 2.).max(0.);
        let b = (center + tail / 2.).min(len);
        paint_span(origin, curve, a, b, 1.5, false, color.opacity(0.22), window);
    }
}

fn at(origin: Point<Pixels>, p: Pt) -> Point<Pixels> {
    point(origin.x + px(p.x), origin.y + px(p.y))
}

fn pen(width: f32, round: bool, dash: Option<(f32, f32)>) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let Some((on, off)) = dash {
        path = path.dash_array(&[px(on.max(0.2)), px(off.max(0.2))]);
    }
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = if round { LineCap::Round } else { LineCap::Butt };
        opt.line_join = if round {
            LineJoin::Round
        } else {
            LineJoin::Miter
        };
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub(super) fn pixels(seed: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for byte in seed.bytes() {
        t = t.wrapping_mul(31).wrapping_add(byte as u32);
    }
    for i in 0..64u32 {
        let n = (t >> (i % 26)) & 63;
        let mut bits = [false; 9];
        let mut on = 0u8;
        for row in 0..3u32 {
            let left = (n >> (row * 2)) & 1 == 1;
            let mid = (n >> (row * 2 + 1)) & 1 == 1;
            bits[(row * 3) as usize] = left;
            bits[(row * 3 + 1) as usize] = mid;
            bits[(row * 3 + 2) as usize] = left;
            on += u8::from(left) + u8::from(mid) + u8::from(left);
        }
        if on >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

pub(super) fn mark(bits: [bool; 9], color: Hsla, outer: f32) -> AnyElement {
    let cell = outer * 3. / 16.;
    let gap = outer * 1.5 / 16.;
    let span = cell * 3. + gap * 2.;
    let ox = (outer - span) / 2.;
    let mut grid = div().relative().size(px(outer)).flex_none();
    for i in 0..9 {
        if !bits[i] {
            continue;
        }
        let x = ox + (i % 3) as f32 * (cell + gap);
        let y = ox + (i / 3) as f32 * (cell + gap);
        grid = grid.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(cell))
                .rounded(px((cell * 0.25).max(0.5)))
                .bg(color),
        );
    }
    grid.into_any_element()
}

#[derive(Clone, Copy)]
pub(super) enum Logo {
    Claude,
    OpenAi,
    Gemini,
}

#[derive(Clone, Copy)]
pub(super) enum Channel {
    Email,
    Chat,
    Ticket,
}

#[derive(Clone, Copy)]
pub(super) enum Glyph {
    Arrow,
    Close,
    Check,
    Idle,
    Clock,
}

pub(super) fn logo(kind: Logo, size: f32, ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_logo(kind, bounds, ink, window),
    )
    .size(px(size))
    .flex_none()
    .into_any_element()
}

pub(super) fn channel_icon(kind: Channel, size: f32, color: Hsla) -> AnyElement {
    let paths = match kind {
        Channel::Email => EMAIL_PATHS,
        Channel::Chat => CHAT_PATHS,
        Channel::Ticket => TICKET_PATHS,
    };
    glyph_paths(paths, size, 1.6, color)
}

pub(super) fn glyph(kind: Glyph, size: f32, color: Hsla) -> AnyElement {
    match kind {
        Glyph::Idle => canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| {
                let s = bounds.size.width.as_f32() / 24.;
                let mut path = pen(2.2 * s, true, Some((3.2 * s, 3.5 * s)));
                ring(&mut path, bounds.origin, 12. * s, 12. * s, 8.5 * s);
                paint(path, color, window);
            },
        )
        .size(px(size))
        .flex_none()
        .into_any_element(),
        Glyph::Arrow => glyph_paths(ARROW_PATHS, size, 1.8, color),
        Glyph::Close => glyph_paths(CLOSE_PATHS, size, 1.8, color),
        Glyph::Check => glyph_paths(CHECK_PATHS, size, 2.4, color),
        Glyph::Clock => glyph_paths(CLOCK_PATHS, size, 2., color),
    }
}

pub(super) fn spin_icon(id: String, color: Hsla) -> AnyElement {
    div()
        .size(px(12.))
        .flex_none()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(900)).repeat(),
            move |el, t| {
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_spin(bounds, t, color, window),
                    )
                    .size(px(12.)),
                )
            },
        )
        .into_any_element()
}

fn glyph_paths(paths: &'static [&'static str], size: f32, width: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let s = bounds.size.width.as_f32() / 24.;
            for d in paths {
                let mut path = pen(width * s, true, None);
                if stroke_svg(&mut path, bounds.origin, d, s) {
                    paint(path, color, window);
                }
            }
        },
    )
    .size(px(size))
    .flex_none()
    .into_any_element()
}

fn paint_logo(kind: Logo, bounds: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
    let origin = bounds.origin;
    let s = bounds.size.width.as_f32() / 24.;
    let p = |x: f32, y: f32| point(origin.x + px(x * s), origin.y + px(y * s));
    match kind {
        Logo::Claude => {
            let mut path = PathBuilder::fill();
            path.move_to(p(12., 2.2));
            path.cubic_bezier_to(p(20.4, 10.6), p(13.2, 6.4), p(16.6, 9.2));
            path.cubic_bezier_to(p(12., 19.2), p(16.8, 12.), p(13.4, 15.4));
            path.cubic_bezier_to(p(3.6, 10.6), p(10.6, 15.4), p(7.2, 12.));
            path.cubic_bezier_to(p(12., 2.2), p(7.4, 9.2), p(10.8, 6.4));
            path.close();
            paint(path, hue(0xd97757ff), window);
        }
        Logo::OpenAi => {
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6. - std::f32::consts::FRAC_PI_2;
                disc(
                    origin,
                    12. * s + 4.2 * s * a.cos(),
                    12. * s + 4.2 * s * a.sin(),
                    2.7 * s,
                    ink,
                    window,
                );
            }
        }
        Logo::Gemini => {
            star(origin, s, 12., 12., 9.2, hue(0x1c7dffff), window);
            star(origin, s, 13.4, 11.1, 5.4, hue(0xb04dffff), window);
        }
    }
}

fn disc(origin: Point<Pixels>, x: f32, y: f32, r: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    let k = r * 0.552_284_8;
    let p = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    path.move_to(p(x + r, y));
    path.cubic_bezier_to(p(x, y + r), p(x + r, y + k), p(x + k, y + r));
    path.cubic_bezier_to(p(x - r, y), p(x - k, y + r), p(x - r, y + k));
    path.cubic_bezier_to(p(x, y - r), p(x - r, y - k), p(x - k, y - r));
    path.cubic_bezier_to(p(x + r, y), p(x + k, y - r), p(x + r, y - k));
    path.close();
    paint(path, color, window);
}

fn star(origin: Point<Pixels>, s: f32, cx: f32, cy: f32, r: f32, color: Hsla, window: &mut Window) {
    let p = |x: f32, y: f32| point(origin.x + px(x * s), origin.y + px(y * s));
    let mut path = PathBuilder::fill();
    path.move_to(p(cx, cy - r));
    path.cubic_bezier_to(
        p(cx + r * 0.45, cy),
        p(cx + r * 0.15, cy - r),
        p(cx + r * 0.45, cy - r * 0.15),
    );
    path.cubic_bezier_to(
        p(cx, cy + r),
        p(cx + r * 0.15, cy + r * 0.15),
        p(cx + r * 0.45, cy + r),
    );
    path.cubic_bezier_to(
        p(cx - r * 0.45, cy),
        p(cx - r * 0.15, cy + r),
        p(cx - r * 0.45, cy + r * 0.15),
    );
    path.cubic_bezier_to(
        p(cx, cy - r),
        p(cx - r * 0.45, cy - r * 0.15),
        p(cx - r * 0.15, cy - r),
    );
    path.close();
    paint(path, color, window);
}

fn paint_spin(bounds: Bounds<Pixels>, t: f32, color: Hsla, window: &mut Window) {
    let origin = bounds.origin;
    let s = bounds.size.width.as_f32() / 24.;
    let cx = 12. * s;
    let cy = 12. * s;
    let r = 8.5 * s;
    let track = pen(2.5 * s, true, None);
    let mut track = track;
    ring(&mut track, origin, cx, cy, r);
    paint(track, color.opacity(0.25), window);
    let mut arc_path = pen(2.5 * s, true, None);
    let a0 = -std::f32::consts::FRAC_PI_2 + t * std::f32::consts::TAU;
    arc(
        &mut arc_path,
        origin,
        cx,
        cy,
        r,
        a0,
        a0 + std::f32::consts::FRAC_PI_2,
    );
    paint(arc_path, color, window);
}

fn ring(path: &mut PathBuilder, origin: Point<Pixels>, cx: f32, cy: f32, r: f32) {
    let k = r * 0.552_284_8;
    let p = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k), p(cx + k, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k, cy + r), p(cx - r, cy + k));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k), p(cx - k, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k, cy - r), p(cx + r, cy - k));
    path.close();
}

fn arc(path: &mut PathBuilder, origin: Point<Pixels>, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let p = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    let sweep = a1 - a0;
    let steps = ((sweep.abs() / (std::f32::consts::PI / 2.)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    let mut a = a0;
    path.move_to(p(cx + r * a.cos(), cy + r * a.sin()));
    for _ in 0..steps {
        let b = a + da;
        let k = r * 4. / 3. * (da / 2.).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * b.cos(), cy + r * b.sin());
        path.cubic_bezier_to(
            p(x1, y1),
            p(x0 - k * a.sin(), y0 + k * a.cos()),
            p(x1 + k * b.sin(), y1 - k * b.cos()),
        );
        a = b;
    }
}

fn stroke_svg(path: &mut PathBuilder, origin: Point<Pixels>, d: &str, s: f32) -> bool {
    let b = d.as_bytes();
    let mut i = 0;
    let mut cmd = b' ';
    let mut cur = (0f32, 0f32);
    let mut start = (0f32, 0f32);
    let mut moved = false;
    let mut any = false;
    let pt = |x: f32, y: f32| point(origin.x + px(x * s), origin.y + px(y * s));
    while i < b.len() {
        skip(b, &mut i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
            if cmd == b'Z' || cmd == b'z' {
                path.close();
                cur = start;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        match cmd.to_ascii_uppercase() {
            b'M' => {
                let Some((x, y)) = pair(b, &mut i) else { break };
                let (x, y) = if rel { (cur.0 + x, cur.1 + y) } else { (x, y) };
                path.move_to(pt(x, y));
                cur = (x, y);
                start = cur;
                moved = true;
                any = true;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                let Some((x, y)) = pair(b, &mut i) else { break };
                let (x, y) = if rel { (cur.0 + x, cur.1 + y) } else { (x, y) };
                if moved {
                    path.line_to(pt(x, y));
                } else {
                    path.move_to(pt(x, y));
                }
                cur = (x, y);
                moved = true;
                any = true;
            }
            b'H' => {
                let Some(x) = num(b, &mut i) else { break };
                let x = if rel { cur.0 + x } else { x };
                path.line_to(pt(x, cur.1));
                cur.0 = x;
                any = true;
            }
            b'V' => {
                let Some(y) = num(b, &mut i) else { break };
                let y = if rel { cur.1 + y } else { y };
                path.line_to(pt(cur.0, y));
                cur.1 = y;
                any = true;
            }
            b'C' => {
                let Some((c1x, c1y)) = pair(b, &mut i) else {
                    break;
                };
                let Some((c2x, c2y)) = pair(b, &mut i) else {
                    break;
                };
                let Some((x, y)) = pair(b, &mut i) else { break };
                let (c1x, c1y, c2x, c2y, x, y) = if rel {
                    (
                        cur.0 + c1x,
                        cur.1 + c1y,
                        cur.0 + c2x,
                        cur.1 + c2y,
                        cur.0 + x,
                        cur.1 + y,
                    )
                } else {
                    (c1x, c1y, c2x, c2y, x, y)
                };
                path.cubic_bezier_to(pt(x, y), pt(c1x, c1y), pt(c2x, c2y));
                cur = (x, y);
                moved = true;
                any = true;
            }
            b'Q' => {
                let Some((cx, cy)) = pair(b, &mut i) else {
                    break;
                };
                let Some((x, y)) = pair(b, &mut i) else { break };
                let (cx, cy, x, y) = if rel {
                    (cur.0 + cx, cur.1 + cy, cur.0 + x, cur.1 + y)
                } else {
                    (cx, cy, x, y)
                };
                let c1x = cur.0 + (cx - cur.0) * 2. / 3.;
                let c1y = cur.1 + (cy - cur.1) * 2. / 3.;
                let c2x = x + (cx - x) * 2. / 3.;
                let c2y = y + (cy - y) * 2. / 3.;
                path.cubic_bezier_to(pt(x, y), pt(c1x, c1y), pt(c2x, c2y));
                cur = (x, y);
                any = true;
            }
            _ => break,
        }
    }
    any
}

fn skip(b: &[u8], i: &mut usize) {
    while *i < b.len() && (b[*i].is_ascii_whitespace() || b[*i] == b',') {
        *i += 1;
    }
}

fn pair(b: &[u8], i: &mut usize) -> Option<(f32, f32)> {
    Some((num(b, i)?, num(b, i)?))
}

fn num(b: &[u8], i: &mut usize) -> Option<f32> {
    skip(b, i);
    if *i >= b.len() {
        return None;
    }
    let start = *i;
    if b[*i] == b'+' || b[*i] == b'-' {
        *i += 1;
    }
    let mut saw = false;
    while *i < b.len() && b[*i].is_ascii_digit() {
        *i += 1;
        saw = true;
    }
    if *i < b.len() && b[*i] == b'.' {
        *i += 1;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
            saw = true;
        }
    }
    if !saw {
        return None;
    }
    std::str::from_utf8(&b[start..*i]).ok()?.parse().ok()
}

const ARROW_PATHS: &[&str] = &[ARROW];
const CLOSE_PATHS: &[&str] = &[CLOSE];
const CHECK_PATHS: &[&str] = &[CHECK];
const CLOCK_PATHS: &[&str] = &[CLOCK_FACE, CLOCK_HANDS];
const EMAIL_PATHS: &[&str] = &[EMAIL_FLAP, EMAIL_BODY];
const CHAT_PATHS: &[&str] = &[CHAT_LINES, CHAT_BUBBLE];
const TICKET_PATHS: &[&str] = &[TICKET, TICKET_STUB];

const EMAIL_FLAP: &str = "M2 6L8.91302 9.91697C11.4616 11.361 12.5384 11.361 15.087 9.91697L22 6";
const EMAIL_BODY: &str = "M2.01577 13.4756C2.08114 16.5412 2.11383 18.0739 3.24496 19.2094C4.37608 20.3448 5.95033 20.3843 9.09883 20.4634C11.0393 20.5122 12.9607 20.5122 14.9012 20.4634C18.0497 20.3843 19.6239 20.3448 20.7551 19.2094C21.8862 18.0739 21.9189 16.5412 21.9842 13.4756C22.0053 12.4899 22.0053 11.5101 21.9842 10.5244C21.9189 7.45886 21.8862 5.92609 20.7551 4.79066C19.6239 3.65523 18.0497 3.61568 14.9012 3.53657C12.9607 3.48781 11.0393 3.48781 9.09882 3.53656C5.95033 3.61566 4.37608 3.65521 3.24495 4.79065C2.11382 5.92608 2.08114 7.45885 2.01576 10.5244C1.99474 11.5101 1.99475 12.4899 2.01577 13.4756Z";
const CHAT_LINES: &str = "M8.5 14.5H15.5M8.5 9.5H12";
const CHAT_BUBBLE: &str = "M14.1706 20.8905C18.3536 20.6125 21.6856 17.2332 21.9598 12.9909C22.0134 12.1607 22.0134 11.3009 21.9598 10.4707C21.6856 6.22838 18.3536 2.84913 14.1706 2.57107C12.7435 2.47621 11.2536 2.47641 9.8294 2.57107C5.64639 2.84913 2.31441 6.22838 2.04024 10.4707C1.98659 11.3009 1.98659 12.1607 2.04024 12.9909C2.1401 14.536 2.82343 15.9666 3.62791 17.1746C4.09501 18.0203 3.78674 19.0758 3.30021 19.9978C2.94941 20.6626 2.77401 20.995 2.91484 21.2351C3.05568 21.4752 3.37026 21.4829 3.99943 21.4982C5.24367 21.5285 6.08268 21.1757 6.74868 20.6846C7.1264 20.4061 7.31527 20.2668 7.44544 20.2508C7.5756 20.2348 7.83177 20.3403 8.34401 20.5513C8.8044 20.7409 9.33896 20.8579 9.8294 20.8905C11.2536 20.9852 12.7435 20.9854 14.1706 20.8905Z";
const TICKET: &str = "M2.46433 9.34375C2.21579 9.34375 1.98899 9.14229 2.00041 8.87895C2.06733 7.33687 2.25481 6.33298 2.78008 5.53884C3.08228 5.08196 3.45765 4.68459 3.88923 4.36468C5.05575 3.5 6.70139 3.5 9.99266 3.5H14.0074C17.2986 3.5 18.9443 3.5 20.1108 4.36468C20.5424 4.68459 20.9177 5.08196 21.2199 5.53884C21.7452 6.33289 21.9327 7.33665 21.9996 8.87843C22.011 9.14208 21.7839 9.34375 21.5351 9.34375C20.1493 9.34375 19.0259 10.533 19.0259 12C19.0259 13.467 20.1493 14.6562 21.5351 14.6562C21.7839 14.6562 22.011 14.8579 21.9996 15.1216C21.9327 16.6634 21.7452 17.6671 21.2199 18.4612C20.9177 18.918 20.5424 19.3154 20.1108 19.6353C18.9443 20.5 17.2986 20.5 14.0074 20.5H9.99266C6.70139 20.5 5.05575 20.5 3.88923 19.6353C3.45765 19.3154 3.08228 18.918 2.78008 18.4612C2.25481 17.667 2.06733 16.6631 2.00041 15.1211C1.98899 14.8577 2.21579 14.6562 2.46433 14.6562C3.85012 14.6562 4.97352 13.467 4.97352 12C4.97352 10.533 3.85012 9.34375 2.46433 9.34375Z";
const TICKET_STUB: &str = "M9 3.5L9 20.5";
const ARROW: &str = "M5 5V10.5C5 12.433 6.567 14 8.5 14H19M19 14L15 10M19 14L15 18";
const CLOSE: &str = "M18 6L6 18M6 6L18 18";
const CHECK: &str = "M5 14L8.5 17.5L19 6.5";
const CLOCK_FACE: &str = "M22 12C22 17.5228 17.5228 22 12 22C6.47715 22 2 17.5228 2 12C2 6.47715 6.47715 2 12 2C17.5228 2 22 6.47715 22 12Z";
const CLOCK_HANDS: &str = "M12 7.5V12L14.5 14.5";
