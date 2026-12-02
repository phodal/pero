//! Marks, brand and file icons, and the writing shimmer for Collaboration Stream.
//!
//! Paths are in the canvas box; paint adds `bounds.origin`. Curves go through
//! `cubic_bezier_to`. Pop is size plus opacity; there is no element scale.

use std::f32::consts::TAU;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::collaboration_stream::{
    card_shadow, hover_shadow, pop_shadow, rows, who, CollaborationStreamState, Row, Skin, ATTS,
    HANDOFF, MODELS, NAMES, YOU,
};
use super::gallery::Gallery;

pub(super) const FILE: u8 = 0;
pub(super) const FOLDER: u8 = 1;
pub(super) const TABLE: u8 = 2;
pub(super) const TOOL: u8 = 3;
pub(super) const LINK: u8 = 4;
pub(super) const NOTION: u8 = 0;
pub(super) const FIGMA: u8 = 1;
pub(super) const STRIPE: u8 = 2;
pub(super) const HUBSPOT: u8 = 3;
pub(super) const GITHUB: u8 = 4;
pub(super) const SEARCH: u8 = 5;
pub(super) const GLOBE: u8 = 6;

const MARKS: [[u8; 9]; 4] = [
    [1, 1, 1, 1, 0, 1, 1, 1, 1],
    [1, 1, 1, 0, 1, 0, 1, 0, 1],
    [1, 1, 1, 0, 0, 0, 1, 1, 1],
    [1, 0, 1, 1, 0, 1, 0, 1, 0],
];
const MARK_COLOR: [u32; 4] = [0x0060e2c7, 0xa651f0d9, 0x14b3f0cc, 0xf28a2ed1];
const DELAYS: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease_out(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_std(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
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

fn wrap(t: f32) -> f32 {
    let t = t % 1.;
    if t < 0. {
        t + 1.
    } else {
        t
    }
}

fn pulse(p: f32) -> f32 {
    let u = ease_io(p);
    if u < 0.5 {
        1. + (0.2 - 1.) * (u / 0.5)
    } else {
        0.2 + 0.8 * ((u - 0.5) / 0.5)
    }
}

pub(super) fn mark(key: &str, who: i8, busy: bool, scale: f32, ink: Hsla) -> AnyElement {
    let cells = if who < 0 {
        [1u8; 9]
    } else {
        MARKS
            .get(who as usize)
            .copied()
            .unwrap_or([1, 0, 1, 0, 1, 0, 1, 0, 1])
    };
    let color = if who < 0 {
        ink
    } else {
        hue(MARK_COLOR.get(who as usize).copied().unwrap_or(0x00000052))
    };
    let box_px = 16. * scale;
    let cell = 3. * scale;
    let gap = 1.5 * scale;
    let origin = (box_px - (cell * 3. + gap * 2.)) * 0.5;
    let mut grid = div().relative().flex_shrink_0().size(px(box_px));
    for i in 0..9 {
        let on = cells[i] == 1;
        if !on && !busy {
            continue;
        }
        let x = origin + (i % 3) as f32 * (cell + gap);
        let y = origin + (i / 3) as f32 * (cell + gap);
        let dot = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(cell))
            .rounded(px(0.75 * scale))
            .bg(color);
        let drawn = if busy && on {
            let delay = DELAYS[i];
            dot.with_animation(
                format!("cs-px-{key}-{i}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| el.opacity(pulse(wrap(t - delay / 1200.))),
            )
            .into_any_element()
        } else if busy {
            dot.opacity(0.16).into_any_element()
        } else {
            dot.into_any_element()
        };
        grid = grid.child(drawn);
    }
    grid.into_any_element()
}

pub(super) fn writing(key: &str, color: Hsla, size: f32) -> AnyElement {
    let word = ['W', 'r', 'i', 't', 'i', 'n', 'g', '\u{2026}'];
    let mut row = div()
        .flex()
        .items_center()
        .text_size(px(size))
        .text_color(color);
    for (i, ch) in word.iter().enumerate() {
        let shift = i as f32 / word.len() as f32;
        let id = format!("cs-wr-{key}-{i}");
        row = row.child(
            div()
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(1600)).repeat(),
                    move |el, t| {
                        let d = (wrap(t - shift * 0.55) - 0.18).abs();
                        el.opacity(0.38 + 0.62 * (1. - d * 3.2).clamp(0., 1.))
                    },
                )
                .child(ch.to_string()),
        );
    }
    row.into_any_element()
}

pub(super) fn file_icon(kind: u8, color: Hsla, size: f32) -> AnyElement {
    icon(size, 12., 12., move |ox, oy, s, window| match kind {
        FOLDER => {
            paint_at(window, ox, oy, s, "M1.4 3.1c0-.72.58-1.3 1.3-1.3h1.72c.38 0 .73.19.94.5l.6.9h3.34c.72 0 1.3.58 1.3 1.3V6H1.4Z", color, None, 1.);
            paint_at(window, ox, oy, s, "M1 6.95C.86 6.3 1.36 5.7 2.02 5.7h7.96c.66 0 1.16.6 1.02 1.25l-.5 2.4a1.3 1.3 0 0 1-1.27 1.05H2.77A1.3 1.3 0 0 1 1.5 9.35Z", color, None, 0.45);
        }
        TABLE => {
            page(window, ox, oy, s, color);
            for (x, y) in [(3.4, 5.6), (6.3, 5.6), (3.4, 7.8), (6.3, 7.8)] {
                fill_rect(window, ox, oy, s, x, y, 2.3, 1.6, color);
            }
        }
        LINK => {
            paint_at(
                window,
                ox,
                oy,
                s,
                "M5.2 7.6 4.4 8.4a1.9 1.9 0 0 1-2.7-2.7l1.6-1.6a1.9 1.9 0 0 1 2.7 0",
                color,
                Some(1.3),
                0.5,
            );
            paint_at(
                window,
                ox,
                oy,
                s,
                "M6.8 4.4l.8-.8a1.9 1.9 0 0 1 2.7 2.7L8.7 7.9a1.9 1.9 0 0 1-2.7 0",
                color,
                Some(1.3),
                1.,
            );
        }
        TOOL => {
            paint_at(
                window,
                ox,
                oy,
                s,
                "M3.8 3.6 1.6 6l2.2 2.4M8.2 3.6 10.4 6 8.2 8.4",
                color,
                Some(1.3),
                1.,
            );
            paint_at(window, ox, oy, s, "M6.9 2.8 5.1 9.2", color, Some(1.3), 0.5);
        }
        _ => {
            page(window, ox, oy, s, color);
            paint_at(
                window,
                ox,
                oy,
                s,
                "M4 6.6h4M4 8.6h2.6",
                color,
                Some(1.1),
                1.,
            );
        }
    })
}

fn page(window: &mut Window, ox: f32, oy: f32, s: f32, color: Hsla) {
    paint_at(window, ox, oy, s, "M3.3 1h3.9L10 3.8v6.4c0 .72-.58 1.3-1.3 1.3H3.3c-.72 0-1.3-.58-1.3-1.3V2.3C2 1.58 2.58 1 3.3 1Z", color, None, 0.45);
    paint_at(
        window,
        ox,
        oy,
        s,
        "M7.2 1v1.8c0 .55.45 1 1 1H10Z",
        color,
        None,
        1.,
    );
}

pub(super) fn brand_icon(brand: u8, ink: Hsla, size: f32) -> AnyElement {
    let (vbw, vbh) = if brand == FIGMA {
        (38., 57.)
    } else {
        (24., 24.)
    };
    icon(size, vbw, vbh, move |ox, oy, s, window| match brand {
        NOTION => paint_at(window, ox, oy, s, NOTION_D, ink, None, 1.),
        GITHUB => paint_at(window, ox, oy, s, GITHUB_D, ink, None, 1.),
        HUBSPOT => paint_at(window, ox, oy, s, HUBSPOT_D, hue(0xff7a59ff), None, 1.),
        FIGMA => {
            let fills = [
                (
                    "M19 28.5a9.5 9.5 0 1 1 19 0 9.5 9.5 0 0 1-19 0Z",
                    0x1abcfeff,
                ),
                (
                    "M0 47.5A9.5 9.5 0 0 1 9.5 38H19v9.5a9.5 9.5 0 1 1-19 0Z",
                    0x0acf83ff,
                ),
                ("M19 0v19h9.5a9.5 9.5 0 1 0 0-19H19Z", 0xff7262ff),
                (
                    "M0 9.5A9.5 9.5 0 0 0 9.5 19H19V0H9.5A9.5 9.5 0 0 0 0 9.5Z",
                    0xf24e1eff,
                ),
                (
                    "M0 28.5A9.5 9.5 0 0 0 9.5 38H19V19H9.5A9.5 9.5 0 0 0 0 28.5Z",
                    0xa259ffff,
                ),
            ];
            for (d, color) in fills {
                paint_at(window, ox, oy, s, d, hue(color), None, 1.);
            }
        }
        STRIPE => {
            paint_at(
                window,
                ox,
                oy,
                s,
                "M6 0h12a6 6 0 0 1 6 6v12a6 6 0 0 1-6 6H6a6 6 0 0 1-6-6V6a6 6 0 0 1 6-6z",
                hue(0x635bffff),
                None,
                1.,
            );
            paint_xf(window, ox, oy, s, STRIPE_D, hue(0xffffffff), 5., 5., 0.5833);
        }
        GLOBE => {
            ring_at(window, ox, oy, s, 12., 12., 8.5, 2., hue(0x4fb0feff));
            paint_at(window, ox, oy, s, "M3.5 12H20.5M12 3.5C14.2 6 15.3 8.9 15.3 12C15.3 15.1 14.2 18 12 20.5C9.8 18 8.7 15.1 8.7 12C8.7 8.9 9.8 6 12 3.5Z", hue(0x4fb0feff), Some(2.), 1.);
        }
        SEARCH => {
            ring_at(window, ox, oy, s, 11., 11., 6.5, 2.2, hue(0x13b3a0ff));
            paint_at(
                window,
                ox,
                oy,
                s,
                "M16 16L20 20",
                hue(0x13b3a0ff),
                Some(2.2),
                1.,
            );
        }
        _ => {}
    })
}

pub(super) fn send_icon(color: Hsla, size: f32) -> AnyElement {
    icon(size, 24., 24., move |ox, oy, s, window| {
        paint_at(window, ox, oy, s, "M12 5.5V19", color, Some(1.8), 1.);
        paint_at(
            window,
            ox,
            oy,
            s,
            "M18 11C18 11 13.5811 5.00001 12 5C10.4188 4.99999 6 11 6 11",
            color,
            Some(1.8),
            1.,
        );
    })
}

pub(super) fn close_icon(color: Hsla, size: f32) -> AnyElement {
    icon(size, 24., 24., move |ox, oy, s, window| {
        paint_at(
            window,
            ox,
            oy,
            s,
            "M18 6L6 18M6 6L18 18",
            color,
            Some(1.8),
            1.,
        );
    })
}

fn icon(
    size: f32,
    vbw: f32,
    vbh: f32,
    draw: impl Fn(f32, f32, f32, &mut Window) + 'static,
) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy, s) = fit(bounds, vbw, vbh);
            draw(ox, oy, s, window);
        },
    )
    .size(px(size))
    .into_any_element()
}

fn fit(bounds: Bounds<Pixels>, vbw: f32, vbh: f32) -> (f32, f32, f32) {
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let s = if vbw <= 0. || vbh <= 0. {
        1.
    } else {
        (w / vbw).min(h / vbh)
    };
    (
        bounds.origin.x.as_f32() + (w - vbw * s) * 0.5,
        bounds.origin.y.as_f32() + (h - vbh * s) * 0.5,
        s,
    )
}

fn paint_at(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    d: &str,
    color: Hsla,
    stroke: Option<f32>,
    alpha: f32,
) {
    let segs = parse(d);
    let map = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    paint(
        build(&segs, &map, s, s, stroke.map(|w| w * s)),
        color.opacity(alpha),
        window,
    );
}

fn paint_xf(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    d: &str,
    color: Hsla,
    dx: f32,
    dy: f32,
    sc: f32,
) {
    let segs = parse(d);
    let map = |x: f32, y: f32| point(px(ox + (dx + x * sc) * s), px(oy + (dy + y * sc) * s));
    paint(build(&segs, &map, s * sc, s * sc, None), color, window);
}

fn fill_rect(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Hsla,
) {
    let mut path = PathBuilder::fill();
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(p(x, y));
    path.line_to(p(x + w, y));
    path.line_to(p(x + w, y + h));
    path.line_to(p(x, y + h));
    path.close();
    paint(path, color, window);
}

fn ring_at(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    cx: f32,
    cy: f32,
    r: f32,
    width: f32,
    color: Hsla,
) {
    let mut path = stroke_pen(width * s);
    arc(&mut path, ox + cx * s, oy + cy * s, r * s, 0., TAU);
    paint(path, color, window);
}

fn arc(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let steps = ((a1 - a0).abs() / std::f32::consts::FRAC_PI_2)
        .ceil()
        .max(1.) as i32;
    let da = (a1 - a0) / steps as f32;
    for i in 0..steps {
        let a = a0 + da * i as f32;
        let b = a + da;
        let k = (4. / 3.) * (da / 4.).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x3, y3) = (cx + r * b.cos(), cy + r * b.sin());
        if i == 0 {
            path.move_to(point(px(x0), px(y0)));
        }
        path.cubic_bezier_to(
            point(px(x3), px(y3)),
            point(px(x0 - k * r * a.sin()), px(y0 + k * r * a.cos())),
            point(px(x3 + k * r * b.sin()), px(y3 - k * r * b.cos())),
        );
    }
}

fn stroke_pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn build(
    segs: &[Seg],
    map: &impl Fn(f32, f32) -> Point<Pixels>,
    sx: f32,
    sy: f32,
    stroke_w: Option<f32>,
) -> PathBuilder {
    let mut path = if let Some(w) = stroke_w {
        stroke_pen(w)
    } else {
        PathBuilder::fill()
    };
    for seg in segs {
        match *seg {
            Seg::M(x, y) => path.move_to(map(x, y)),
            Seg::L(x, y) => path.line_to(map(x, y)),
            Seg::C(x, y, c1x, c1y, c2x, c2y) => {
                path.cubic_bezier_to(map(x, y), map(c1x, c1y), map(c2x, c2y))
            }
            Seg::A(x, y, rx, ry, ang, large, sweep) => {
                if rx < 0.01 || ry < 0.01 {
                    path.line_to(map(x, y));
                } else {
                    path.arc_to(
                        point(px(rx * sx), px(ry * sy)),
                        px(ang),
                        large,
                        sweep,
                        map(x, y),
                    );
                }
            }
            Seg::Z => path.close(),
        }
    }
    if stroke_w.is_none() {
        path.close();
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[derive(Clone, Copy)]
enum Seg {
    M(f32, f32),
    L(f32, f32),
    C(f32, f32, f32, f32, f32, f32),
    A(f32, f32, f32, f32, f32, bool, bool),
    Z,
}

struct Scan<'a> {
    s: &'a [u8],
    i: usize,
}

impl Scan<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn skip(&mut self) {
        while matches!(self.peek(), Some(b' ' | b',' | b'\n' | b'\t' | b'\r')) {
            self.i += 1;
        }
    }
    fn num(&mut self) -> Option<f32> {
        self.skip();
        let start = self.i;
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.i += 1;
        }
        let mut digit = false;
        let mut dot = false;
        while let Some(c) = self.peek() {
            match c {
                b'0'..=b'9' => {
                    digit = true;
                    self.i += 1;
                }
                b'.' if !dot => {
                    dot = true;
                    self.i += 1;
                }
                b'e' | b'E' if digit => {
                    self.i += 1;
                    if matches!(self.peek(), Some(b'+' | b'-')) {
                        self.i += 1;
                    }
                    while matches!(self.peek(), Some(b'0'..=b'9')) {
                        self.i += 1;
                    }
                    break;
                }
                _ => break,
            }
        }
        if self.i == start || !digit && !dot {
            return None;
        }
        std::str::from_utf8(&self.s[start..self.i])
            .ok()
            .and_then(|t| t.parse().ok())
    }
    fn pair(&mut self) -> Option<(f32, f32)> {
        Some((self.num()?, self.num()?))
    }
}

fn is_cmd(c: u8) -> bool {
    matches!(
        c,
        b'M' | b'm'
            | b'L'
            | b'l'
            | b'H'
            | b'h'
            | b'V'
            | b'v'
            | b'C'
            | b'c'
            | b'S'
            | b's'
            | b'Q'
            | b'q'
            | b'T'
            | b't'
            | b'A'
            | b'a'
            | b'Z'
            | b'z'
    )
}

fn parse(d: &str) -> Vec<Seg> {
    let mut p = Scan {
        s: d.as_bytes(),
        i: 0,
    };
    let mut out = Vec::new();
    let mut cmd = b'M';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut quad: Option<(f32, f32)> = None;
    let mut cubic: Option<(f32, f32)> = None;
    p.skip();
    while p.i < p.s.len() {
        let before = p.i;
        p.skip();
        let Some(c) = p.peek() else { break };
        if is_cmd(c) {
            cmd = c;
            p.i += 1;
        } else if !matches!(c, b'+' | b'-' | b'.' | b'0'..=b'9') {
            break;
        }
        let ok = match cmd {
            b'M' | b'm' => p
                .pair()
                .map(|(x, y)| {
                    let (nx, ny) = if cmd == b'm' {
                        (cx + x, cy + y)
                    } else {
                        (x, y)
                    };
                    out.push(Seg::M(nx, ny));
                    cx = nx;
                    cy = ny;
                    sx = nx;
                    sy = ny;
                    cmd = if cmd == b'm' { b'l' } else { b'L' };
                    quad = None;
                    cubic = None;
                })
                .is_some(),
            b'L' | b'l' => p
                .pair()
                .map(|(x, y)| {
                    let (nx, ny) = if cmd == b'l' {
                        (cx + x, cy + y)
                    } else {
                        (x, y)
                    };
                    out.push(Seg::L(nx, ny));
                    cx = nx;
                    cy = ny;
                    quad = None;
                    cubic = None;
                })
                .is_some(),
            b'H' | b'h' => p
                .num()
                .map(|x| {
                    let nx = if cmd == b'h' { cx + x } else { x };
                    out.push(Seg::L(nx, cy));
                    cx = nx;
                    quad = None;
                    cubic = None;
                })
                .is_some(),
            b'V' | b'v' => p
                .num()
                .map(|y| {
                    let ny = if cmd == b'v' { cy + y } else { y };
                    out.push(Seg::L(cx, ny));
                    cy = ny;
                    quad = None;
                    cubic = None;
                })
                .is_some(),
            b'C' | b'c' => {
                let rel = cmd == b'c';
                match (p.pair(), p.pair(), p.pair()) {
                    (Some((x1, y1)), Some((x2, y2)), Some((x, y))) => {
                        let (c1x, c1y, c2x, c2y, nx, ny) = if rel {
                            (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                        } else {
                            (x1, y1, x2, y2, x, y)
                        };
                        out.push(Seg::C(nx, ny, c1x, c1y, c2x, c2y));
                        cubic = Some((c2x, c2y));
                        quad = None;
                        cx = nx;
                        cy = ny;
                        true
                    }
                    _ => false,
                }
            }
            b'S' | b's' => {
                let rel = cmd == b's';
                match (p.pair(), p.pair()) {
                    (Some((x2, y2)), Some((x, y))) => {
                        let (c2x, c2y, nx, ny) = if rel {
                            (cx + x2, cy + y2, cx + x, cy + y)
                        } else {
                            (x2, y2, x, y)
                        };
                        let (c1x, c1y) = cubic
                            .map(|(px, py)| (2. * cx - px, 2. * cy - py))
                            .unwrap_or((cx, cy));
                        out.push(Seg::C(nx, ny, c1x, c1y, c2x, c2y));
                        cubic = Some((c2x, c2y));
                        quad = None;
                        cx = nx;
                        cy = ny;
                        true
                    }
                    _ => false,
                }
            }
            b'Q' | b'q' => {
                let rel = cmd == b'q';
                match (p.pair(), p.pair()) {
                    (Some((x1, y1)), Some((x, y))) => {
                        let (qx, qy, nx, ny) = if rel {
                            (cx + x1, cy + y1, cx + x, cy + y)
                        } else {
                            (x1, y1, x, y)
                        };
                        out.push(quad_to(cx, cy, qx, qy, nx, ny));
                        quad = Some((qx, qy));
                        cubic = None;
                        cx = nx;
                        cy = ny;
                        true
                    }
                    _ => false,
                }
            }
            b'T' | b't' => p
                .pair()
                .map(|(x, y)| {
                    let (nx, ny) = if cmd == b't' {
                        (cx + x, cy + y)
                    } else {
                        (x, y)
                    };
                    let (qx, qy) = quad
                        .map(|(px, py)| (2. * cx - px, 2. * cy - py))
                        .unwrap_or((cx, cy));
                    out.push(quad_to(cx, cy, qx, qy, nx, ny));
                    quad = Some((qx, qy));
                    cubic = None;
                    cx = nx;
                    cy = ny;
                })
                .is_some(),
            b'A' | b'a' => {
                let rel = cmd == b'a';
                match (p.num(), p.num(), p.num(), p.num(), p.num(), p.pair()) {
                    (Some(rx), Some(ry), Some(ang), Some(large), Some(sweep), Some((x, y))) => {
                        let (nx, ny) = if rel { (cx + x, cy + y) } else { (x, y) };
                        out.push(Seg::A(
                            nx,
                            ny,
                            rx.abs(),
                            ry.abs(),
                            ang,
                            large >= 0.5,
                            sweep >= 0.5,
                        ));
                        quad = None;
                        cubic = None;
                        cx = nx;
                        cy = ny;
                        true
                    }
                    _ => false,
                }
            }
            b'Z' | b'z' => {
                out.push(Seg::Z);
                cx = sx;
                cy = sy;
                quad = None;
                cubic = None;
                true
            }
            _ => false,
        };
        if !ok || p.i == before {
            break;
        }
    }
    out
}

fn quad_to(x0: f32, y0: f32, qx: f32, qy: f32, x: f32, y: f32) -> Seg {
    Seg::C(
        x,
        y,
        x0 + 2. / 3. * (qx - x0),
        y0 + 2. / 3. * (qy - y0),
        x + 2. / 3. * (qx - x),
        y + 2. / 3. * (qy - y),
    )
}

const NOTION_D: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";
const GITHUB_D: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const HUBSPOT_D: &str = "M18.164 7.93V5.084a2.198 2.198 0 001.267-1.978v-.067A2.2 2.2 0 0017.238.845h-.067a2.2 2.2 0 00-2.193 2.193v.067a2.196 2.196 0 001.252 1.973l.013.006v2.852a6.22 6.22 0 00-2.969 1.31l.012-.01-7.828-6.095A2.497 2.497 0 104.3 4.656l-.012.006 7.697 5.991a6.176 6.176 0 00-1.038 3.446c0 1.343.425 2.588 1.147 3.607l-.013-.02-2.342 2.343a1.968 1.968 0 00-.58-.095h-.002a2.033 2.033 0 102.033 2.033 1.978 1.978 0 00-.1-.595l.005.014 2.317-2.317a6.247 6.247 0 104.782-11.134l-.036-.005zm-.964 9.378a3.206 3.206 0 113.215-3.207v.002a3.206 3.206 0 01-3.207 3.207z";
const STRIPE_D: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";

const BRANDS: [(&str, u8); 5] = [
    ("HubSpot", HUBSPOT),
    ("GitHub", GITHUB),
    ("Notion", NOTION),
    ("Stripe", STRIPE),
    ("Figma", FIGMA),
];
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
fn text_w(text: &str) -> f32 {
    let extra = BRANDS
        .iter()
        .filter(|(name, _)| text.contains(name))
        .count() as f32
        * 14.;
    (text.chars().count() as f32 * 6.4 + extra).clamp(24., 520.)
}
fn clip_label(label: &str, kind: u8) -> String {
    if kind == TOOL || kind == LINK || label.chars().count() <= 40 {
        return label.to_string();
    }
    let chars: Vec<char> = label.chars().collect();
    let keep = 16.min((40.0f32 / 2.5).floor() as usize);
    let head: String = chars.iter().take(40 - keep - 1).collect();
    let tail: String = chars[chars.len() - keep..].iter().collect();
    format!("{}\u{2026}{tail}", head.trim_end())
}
fn focus_saved(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) {
    g.collaboration_stream.focus_field();
    if let Some(handle) = g.collaboration_stream.field.borrow().clone() {
        handle.focus(window, cx);
    }
}
pub(super) fn rich(text: &str, sk: &Skin) -> AnyElement {
    let mut col = div().flex().flex_col();
    for line in text.split('\n') {
        col = col.child(rich_line(line, sk));
    }
    col.into_any_element()
}
fn rich_line(line: &str, sk: &Skin) -> AnyElement {
    let mut kids: Vec<AnyElement> = Vec::new();
    let mut rest = line;
    let mut plain = String::new();
    while !rest.is_empty() {
        let boundary = plain.chars().next_back().is_none_or(|c| !is_word(c));
        let brand = if boundary {
            BRANDS.into_iter().find(|(name, _)| {
                rest.starts_with(name)
                    && rest[name.len()..]
                        .chars()
                        .next()
                        .is_none_or(|c| !is_word(c))
            })
        } else {
            None
        };
        if let Some((name, brand)) = brand {
            push_words(&mut kids, &plain);
            plain.clear();
            kids.push(brand_chip(name, brand, sk));
            rest = &rest[name.len()..];
        } else {
            let ch = rest.chars().next().unwrap_or(' ');
            plain.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    push_words(&mut kids, &plain);
    if kids.is_empty() {
        kids.push(div().min_h(px(20.)).child("\u{00a0}").into_any_element());
    }
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .w(px(text_w(line)))
        .min_h(px(20.));
    for kid in kids {
        row = row.child(kid);
    }
    row.into_any_element()
}
fn push_words(kids: &mut Vec<AnyElement>, plain: &str) {
    if plain.is_empty() {
        return;
    }
    for word in plain.split_inclusive(' ') {
        kids.push(div().child(word.to_string()).into_any_element());
    }
}
fn brand_chip(name: &str, brand: u8, sk: &Skin) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .whitespace_nowrap()
        .child(
            div()
                .size(px(16.))
                .rounded(px(4.))
                .relative()
                .top(px(1.))
                .bg(sk.card)
                .shadow(card_shadow(sk.clean))
                .flex()
                .items_center()
                .justify_center()
                .child(brand_icon(brand, sk.ink, 10.)),
        )
        .child(name.to_string())
        .into_any_element()
}
fn tag(label: &str, bg: Hsla, fg: Hsla) -> AnyElement {
    div()
        .h(px(18.))
        .px(px(6.))
        .self_center()
        .rounded(px(5.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .whitespace_nowrap()
        .child(label.to_string())
        .into_any_element()
}
pub(super) fn head(
    state: &CollaborationStreamState,
    row: &Row,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = row.id;
    let mut line = div().flex().items_baseline().gap(px(6.)).min_w(px(0.));
    if !row.typing {
        line = line.child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.ink)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(who(row.from)),
        );
    }
    if row.kind == HANDOFF && !row.typing {
        line = line.child(tag("Handoff", sk.fill, sk.text));
    }
    if state.needs_you(
        id,
        row.kind,
        row.typing,
        row.all,
        &row.tos[..row.tn as usize],
    ) {
        line = line.child(tag("Needs you", sk.wait_bg, sk.wait_fg));
        let fill = sk.fill;
        let ink = sk.ink;
        line = line.child(
            div()
                .id(format!("cs-reply-{id}"))
                .h(px(18.))
                .px(px(6.))
                .self_center()
                .rounded(px(5.))
                .flex()
                .items_center()
                .text_size(px(11.))
                .line_height(px(18.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.text)
                .cursor_pointer()
                .hover(move |style| style.bg(fill).text_color(ink))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |g, _, window, cx| {
                        g.collaboration_stream.reply_to(id);
                        focus_saved(g, window, cx);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child("Reply"),
        );
    }
    if !row.typing && !row.at.is_empty() {
        line = line.child(
            div()
                .ml_auto()
                .pl(px(12.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.faint)
                .whitespace_nowrap()
                .child(row.at.to_string()),
        );
    }
    line.into_any_element()
}
pub(super) fn quote_el(
    quoted: &Row,
    show_to: bool,
    bg: Hsla,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    quote_box(
        quoted.id,
        quoted.from,
        quoted.text.to_string(),
        show_to,
        false,
        bg,
        sk,
        cx,
    )
}
fn quote_box(
    id: u32,
    from: i8,
    text: String,
    show_to: bool,
    draft: bool,
    bg: Hsla,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut name = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w(px(0.))
        .text_size(px(11.5))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.text);
    if show_to {
        name = name.child(
            div()
                .mr(px(-1.))
                .text_color(sk.muted)
                .font_weight(FontWeight::NORMAL)
                .child("to"),
        );
    }
    name = name
        .child(mark(&format!("q-{id}-{from}"), from, false, 0.8, sk.ink))
        .child(who(from));
    if draft {
        name = name.child(
            div()
                .id(format!("cs-unreply-{id}"))
                .ml_auto()
                .size(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.))
                .text_size(px(14.))
                .line_height(px(14.))
                .text_color(sk.muted)
                .cursor_pointer()
                .hover({
                    let fill = sk.fill;
                    let ink = sk.ink;
                    move |style| style.bg(fill).text_color(ink)
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |g, _, _, cx| {
                        g.collaboration_stream.reply = None;
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child("\u{00d7}"),
        );
    }
    let fill = sk.fill;
    let mut card = div()
        .id(format!("cs-q-{id}-{draft}"))
        .w_full()
        .pt(px(5.))
        .pr(px(10.))
        .pb(px(6.))
        .pl(px(8.))
        .rounded(px(8.))
        .bg(bg)
        .flex()
        .flex_col()
        .gap(px(1.))
        .hover(move |style| style.bg(fill))
        .child(name)
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(sk.muted)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(text),
        );
    if !draft {
        card = card.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |g, _, _, cx| {
                g.collaboration_stream.jump(id);
                cx.stop_propagation();
                cx.notify();
            }),
        );
    }
    card.into_any_element()
}
fn people(key: &str, ids: &[i8], gap: f32, who_ml: f32, sk: &Skin) -> Vec<AnyElement> {
    let n = ids.len();
    let show = if n > 3 { 2 } else { n.min(3) };
    let mut out = Vec::new();
    for id in ids.iter().take(show) {
        out.push(
            div()
                .ml(px(who_ml))
                .flex()
                .items_center()
                .gap(px(gap))
                .text_color(sk.text)
                .whitespace_nowrap()
                .child(mark(&format!("{key}-{id}"), *id, false, 0.8, sk.ink))
                .child(who(*id))
                .into_any_element(),
        );
    }
    if n > 3 {
        out.push(
            div()
                .ml(px(8.))
                .text_color(sk.muted)
                .child(format!("+{}", n - 2))
                .into_any_element(),
        );
    }
    out
}
pub(super) fn to_chip(row: &Row, bg: Hsla, sk: &Skin) -> AnyElement {
    let mut chip = div()
        .pt(px(4.))
        .pr(px(10.))
        .pb(px(4.))
        .pl(px(8.))
        .rounded(px(8.))
        .bg(bg)
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(11.5))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.text)
        .child(
            div()
                .mr(px(-1.))
                .text_color(sk.muted)
                .font_weight(FontWeight::NORMAL)
                .child("to"),
        );
    if row.all {
        chip = chip.child("Everyone");
    } else {
        for person in people(
            &format!("chip-{}", row.id),
            &row.tos[..row.tn as usize],
            6.,
            8.,
            sk,
        ) {
            chip = chip.child(person);
        }
    }
    chip.into_any_element()
}
pub(super) fn files(row: &Row, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut wrap = div().flex().flex_wrap().gap(px(6.)).pt(px(1.));
    for (ix, att_i) in row.atts.iter().copied().enumerate() {
        let Some(att) = ATTS.get(att_i as usize) else {
            continue;
        };
        let id = row.id;
        let ix = ix as u8;
        let kind = att.kind;
        let label = clip_label(att.label, kind);
        let fill = sk.fill;
        let ink = sk.ink;
        let mut chip = div()
            .id(format!("cs-file-{id}-{ix}"))
            .h(px(24.))
            .pl(px(7.))
            .pr(px(8.))
            .rounded(px(7.))
            .flex()
            .items_center()
            .gap(px(5.))
            .text_size(px(12.))
            .line_height(px(18.))
            .text_color(sk.text)
            .cursor_pointer();
        if sk.clean {
            chip = chip
                .bg(sk.well)
                .hover(move |style| style.bg(fill).text_color(ink));
        } else {
            let hot = hover_shadow(false);
            chip = chip
                .bg(sk.card)
                .shadow(card_shadow(false))
                .hover(move |style| style.shadow(hot).text_color(ink));
        }
        wrap = wrap.child(
            chip.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |g, _, window, cx| {
                    g.collaboration_stream.leave_field();
                    g.collaboration_stream.preview = Some((id, ix));
                    if let Some(handle) = g.collaboration_stream.pop.borrow().clone() {
                        handle.focus(window, cx);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(file_icon(kind, sk.muted, 12.))
            .child(label),
        );
    }
    wrap.into_any_element()
}
pub(super) fn details(row: &Row, open_n: u32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let id = row.id;
    let body = detail_body(row, sk);
    let card = div()
        .rounded(px(12.))
        .bg(sk.card)
        .shadow(pop_shadow(sk.clean))
        .pt(px(10.))
        .px(px(12.))
        .pb(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .mt(px(-2.))
        .w(px(560.))
        .child(body)
        .with_animation(
            format!("cs-det-{id}-{open_n}"),
            Animation::new(Duration::from_millis(260)),
            |el, t| {
                let y = ease_out(t);
                el.opacity(ease_std((t * 260. / 180.).min(1.)))
                    .mt(px(-2. - 4. * (1. - y)))
                    .w(px(560. * (0.98 + 0.02 * y)))
            },
        );
    div()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .child(card)
        .into_any_element()
}
fn detail_body(row: &Row, sk: &Skin) -> AnyElement {
    let mut col = div().flex().flex_col().gap(px(10.));
    if !row.facts.is_empty() {
        let mut facts = div().flex().flex_wrap().gap_x(px(20.)).gap_y(px(6.));
        for (label, value) in row.facts {
            facts = facts.child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(10.))
                            .line_height(px(16.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(sk.muted)
                            .child(label.to_uppercase()),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .line_height(px(18.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(sk.ink)
                            .child((*value).to_string()),
                    ),
            );
        }
        col = col.child(facts);
    }
    if !row.items.is_empty() {
        let mut list = div().flex().flex_col().gap(px(2.));
        if !row.facts.is_empty() {
            list = list
                .border_t(px(0.5))
                .border_color(hue(0x0000000f))
                .pt(px(8.));
        }
        for (label, detail, brand) in row.items {
            list = list.child(
                div()
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .min_w(px(0.))
                    .child(
                        div()
                            .size(px(20.))
                            .rounded(px(5.))
                            .bg(sk.card)
                            .shadow(card_shadow(sk.clean))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .child(brand_icon(*brand, sk.ink, 12.)),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(sk.ink)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child((*label).to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(12.))
                            .text_color(sk.muted)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child((*detail).to_string()),
                    ),
            );
        }
        col = col.child(list);
    }
    col.into_any_element()
}
pub(super) fn composer(
    state: &CollaborationStreamState,
    field: &FocusHandle,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let menu = state.menu();
    let mut box_el = div().relative().pt(px(if sk.clean { 6. } else { 4. }));
    let write = write_box(state, field, sk, cx);
    box_el = box_el.child(write);
    if !menu.is_empty() {
        box_el = box_el.child(mention_menu(&menu, state.menu_ix, sk, cx));
    }
    box_el.into_any_element()
}
fn mention_menu(menu: &[i8], menu_ix: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let count = menu.len();
    let n = count as f32;
    let height = 8. + n * 30. + (n - 1.).max(0.);
    let top = 2. - height;
    let mut list = div()
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(220.))
        .p(px(4.))
        .rounded(px(10.))
        .bg(sk.card)
        .shadow(pop_shadow(sk.clean))
        .flex()
        .flex_col()
        .gap(px(1.))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        );
    for (ix, agent) in menu.iter().copied().enumerate() {
        let on = ix == menu_ix.min(count.saturating_sub(1));
        let fill = sk.fill;
        list = list.child(
            div()
                .id(format!("cs-at-{agent}"))
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(12.5))
                .text_color(sk.ink)
                .cursor_pointer()
                .bg(if on { sk.fill } else { hsla(0., 0., 0., 0.) })
                .hover(move |style| style.bg(fill))
                .on_mouse_move(cx.listener(move |g, _: &MouseMoveEvent, _, cx| {
                    if g.collaboration_stream.menu_ix != ix {
                        g.collaboration_stream.menu_ix = ix;
                        cx.notify();
                    }
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |g, _, window, cx| {
                        g.collaboration_stream.insert_agent(agent);
                        focus_saved(g, window, cx);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child(mark(&format!("menu-{agent}"), agent, false, 1., sk.ink))
                .child(NAMES[agent as usize])
                .child(
                    div()
                        .ml_auto()
                        .text_size(px(11.5))
                        .text_color(sk.faint)
                        .child(MODELS[agent as usize]),
                ),
        );
    }
    list.with_animation(
        "cs-menu",
        Animation::new(Duration::from_millis(160)).with_easing(ease_std),
        |el, t| el.opacity(t),
    )
    .into_any_element()
}
fn write_box(
    state: &CollaborationStreamState,
    field: &FocusHandle,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut write = div()
        .id("cs-write")
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .rounded(px(16.))
        .pt(px(12.))
        .px(px(10.))
        .pb(px(10.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .cursor(CursorStyle::IBeam)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _, window, cx| {
                focus_saved(g, window, cx);
                cx.stop_propagation();
                cx.notify();
            }),
        );
    if let Some(id) = state.reply {
        let from = state.author(id).unwrap_or(YOU);
        let text = state.text_of(id).unwrap_or("").to_string();
        write = write.child(quote_box(id, from, text, true, true, sk.well, sk, cx));
    }
    write = write
        .child(field_el(state, field, sk, cx))
        .child(tools(state, sk, cx));
    write.into_any_element()
}
fn field_el(
    state: &CollaborationStreamState,
    field: &FocusHandle,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut el = div()
        .id("cs-field")
        .track_focus(field)
        .focusable()
        .min_h(px(40.))
        .max_h(px(120.))
        .px(px(4.))
        .flex()
        .flex_col()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            g.collaboration_stream.on_key(
                ev.keystroke.key.as_str(),
                ev.keystroke.modifiers.shift,
                ev.keystroke.modifiers.control,
                ev.keystroke.modifiers.platform,
                ev.keystroke.key_char.as_deref(),
            );
            cx.stop_propagation();
            cx.notify();
        }));
    if state.draft.is_empty() {
        let mut row = div().min_h(px(20.)).flex().items_center().gap(px(1.));
        if state.focused {
            row = row.child(caret(sk.accent));
        }
        row = row.child(div().text_color(sk.faint).child(placeholder(state)));
        el = el.child(row);
    } else {
        let lines: Vec<&str> = state.draft.split('\n').collect();
        let last = lines.len().saturating_sub(1);
        for (i, line) in lines.iter().enumerate() {
            let mut row = div()
                .min_h(px(20.))
                .flex()
                .items_center()
                .gap(px(1.))
                .text_color(sk.strong);
            row = row.child(if line.is_empty() {
                "\u{00a0}".to_string()
            } else {
                (*line).to_string()
            });
            if state.focused && i == last {
                row = row.child(caret(sk.accent));
            }
            el = el.child(row);
        }
    }
    el.into_any_element()
}
fn placeholder(state: &CollaborationStreamState) -> String {
    if let Some(id) = state.reply {
        format!("Answer {}\u{2026}", who(state.author(id).unwrap_or(YOU)))
    } else {
        "Message the agents \u{2013} @ to name one".to_string()
    }
}
fn caret(color: Hsla) -> AnyElement {
    div()
        .w(px(1.5))
        .h(px(16.))
        .bg(color)
        .flex_shrink_0()
        .with_animation(
            "cs-caret",
            Animation::new(Duration::from_millis(1000)).repeat(),
            |el, t| el.opacity(if t < 0.5 { 1. } else { 0. }),
        )
        .into_any_element()
}
fn tools(state: &CollaborationStreamState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let tos = state.draft_tos();
    let mut row = div().flex().items_center().gap(px(8.));
    let fill = sk.fill;
    let ink = sk.ink;
    row = row.child(
        div()
            .id("cs-at")
            .size(px(28.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(sk.muted)
            .cursor_pointer()
            .hover(move |style| style.bg(fill).text_color(ink))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|g, _, window, cx| {
                    g.collaboration_stream.toggle_at();
                    focus_saved(g, window, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child("@"),
    );
    let mut who_row = div()
        .flex_1()
        .flex()
        .items_center()
        .gap_x(px(8.))
        .gap_y(px(4.))
        .min_w(px(0.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(sk.muted);
    if tos.is_empty() {
        who_row = who_row.child("to everyone");
    } else {
        who_row = who_row.child("to");
        for person in people("rec", &tos, 5., 0., sk) {
            who_row = who_row.child(person);
        }
    }
    row = row.child(who_row);
    let empty = state.draft.trim().is_empty();
    let mut send = div()
        .id("cs-send")
        .ml_auto()
        .size(px(28.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0();
    if empty {
        send = send.bg(sk.fill).child(send_icon(sk.faint, 16.));
    } else {
        send = send
            .bg(sk.solid)
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|g, _, window, cx| {
                    g.collaboration_stream.send();
                    focus_saved(g, window, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(send_icon(sk.on_solid, 16.));
    }
    row.child(send).into_any_element()
}
pub(super) fn preview(
    state: &CollaborationStreamState,
    pop: &FocusHandle,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let (id, ix) = state.preview?;
    let listed = rows(state);
    let row = listed.iter().find(|row| row.id == id)?;
    let att = ATTS.get(*row.atts.get(ix as usize)? as usize)?;
    let from = row.from;
    let at = row.at.to_string();
    let label = att.label;
    let kind = att.kind;
    let meta = att.meta;
    let body = att.preview;
    let clean = sk.clean;
    let mut scrim = div()
        .id("cs-scrim")
        .occlude()
        .absolute()
        .inset_0()
        .bg(sk.scrim)
        .flex()
        .items_center()
        .justify_center()
        .py(px(24.))
        .px(px(16.))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _, _, cx| {
                g.collaboration_stream.preview = None;
                cx.stop_propagation();
                cx.notify();
            }),
        );
    if !clean {
        scrim = scrim.rounded(px(20.));
    }
    let window = div()
        .id("cs-pop")
        .track_focus(pop)
        .focusable()
        .w(px(560.))
        .max_h(px(440.))
        .rounded(px(14.))
        .bg(sk.card)
        .shadow(pop_shadow(sk.clean))
        .overflow_hidden()
        .flex()
        .flex_col()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key == "escape" {
                g.collaboration_stream.preview = None;
                cx.notify();
            }
            cx.stop_propagation();
        }))
        .child(preview_head(id, from, &at, label, kind, meta, sk, cx))
        .child(
            div()
                .id("cs-doc")
                .overflow_y_scroll()
                .max_h(px(360.))
                .pt(px(12.))
                .px(px(14.))
                .pb(px(14.))
                .child(document(kind, label, body, sk)),
        )
        .with_animation(
            format!("cs-pop-{id}-{ix}"),
            Animation::new(Duration::from_millis(260)).with_easing(ease_out),
            |el, t| {
                el.opacity(t)
                    .mt(px(6. * (1. - t)))
                    .w(px(560. * (0.98 + 0.02 * t)))
            },
        );
    Some(
        scrim
            .child(window)
            .with_animation(
                "cs-scrim",
                Animation::new(Duration::from_millis(180)).with_easing(ease_std),
                |el, t| el.opacity(t),
            )
            .into_any_element(),
    )
}
fn preview_head(
    id: u32,
    from: i8,
    at: &str,
    label: &str,
    kind: u8,
    meta: &str,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let fill = sk.fill;
    let ink = sk.ink;
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pt(px(12.))
        .pr(px(12.))
        .pb(px(12.))
        .pl(px(14.))
        .border_b(px(0.5))
        .border_color(sk.line)
        .child(
            div()
                .size(px(28.))
                .rounded(px(8.))
                .bg(sk.well)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(file_icon(kind, sk.muted, 14.)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(sk.ink)
                        .max_h(px(40.))
                        .overflow_hidden()
                        .whitespace_normal()
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(sk.muted)
                        .child(mark(&format!("pop-{id}"), from, false, 0.8, sk.ink))
                        .child(who(from))
                        .child(format!("\u{00b7} {at} \u{00b7} {meta}")),
                ),
        )
        .child(
            div()
                .id("cs-pop-x")
                .size(px(28.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .cursor_pointer()
                .hover(move |style| style.bg(fill).text_color(ink))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|g, _, _, cx| {
                        g.collaboration_stream.preview = None;
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child(close_icon(sk.muted, 16.)),
        )
        .into_any_element()
}
fn document(kind: u8, label: &str, body: &str, sk: &Skin) -> AnyElement {
    if body.is_empty() {
        return div()
            .w_full()
            .py(px(20.))
            .text_center()
            .text_color(sk.muted)
            .child(format!("No preview for {label}"))
            .into_any_element();
    }
    if kind == TABLE {
        return table_doc(body, sk);
    }
    if kind == FOLDER {
        return tree_doc(body, sk);
    }
    if kind == FILE && label.to_ascii_lowercase().ends_with(".md") {
        return md_doc(body, sk);
    }
    pre_doc(body, kind == TOOL || code_ext(label), sk)
}
fn code_ext(label: &str) -> bool {
    matches!(
        label
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "ts" | "tsx" | "js" | "jsx" | "json" | "css" | "py"
    )
}
fn table_doc(body: &str, sk: &Skin) -> AnyElement {
    let lines: Vec<&str> = body.lines().filter(|line| !line.is_empty()).collect();
    let mut col = div().flex().flex_col().w_full();
    for (i, line) in lines.iter().enumerate() {
        let mut row = div().flex();
        if i > 0 {
            row = row.border_t(px(0.5)).border_color(sk.line);
        }
        for (cell_i, cell) in line.split(',').enumerate() {
            let mut item = div().flex_1().min_w(px(0.)).pr(px(10.));
            if i == 0 {
                item = item
                    .pb(px(6.))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(sk.muted);
            } else {
                item = item.pt(px(7.)).pb(px(7.)).text_size(px(12.5));
                if cell_i == 0 {
                    item = item.font_weight(FontWeight::MEDIUM).text_color(sk.ink);
                } else {
                    item = item.text_color(sk.text);
                }
            }
            item = item.child(cell.trim().to_string());
            row = row.child(item);
        }
        col = col.child(row);
    }
    col.into_any_element()
}
fn tree_doc(body: &str, sk: &Skin) -> AnyElement {
    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .font_family("Menlo")
        .text_size(px(12.));
    for line in body.lines() {
        let folder = line.ends_with('/');
        col = col.child(
            div()
                .h(px(26.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(file_icon(if folder { FOLDER } else { FILE }, sk.muted, 12.))
                .child(div().text_color(sk.text).child(line.to_string())),
        );
    }
    col.into_any_element()
}
fn md_doc(body: &str, sk: &Skin) -> AnyElement {
    let mut col = div().flex().flex_col();
    let mut drop_blank = false;
    for line in body.split('\n') {
        if let Some(title) = heading(line) {
            col = col.child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(sk.ink)
                    .mb(px(4.))
                    .child(title.to_string()),
            );
            drop_blank = true;
            continue;
        }
        if line.is_empty() {
            if drop_blank {
                drop_blank = false;
                continue;
            }
            col = col.child(div().min_h(px(20.)).child("\u{00a0}"));
            continue;
        }
        drop_blank = false;
        col = col.child(
            div()
                .text_color(sk.text)
                .whitespace_normal()
                .child(line.to_string()),
        );
    }
    col.into_any_element()
}
fn heading(line: &str) -> Option<&str> {
    let bytes = line.as_bytes();
    let mut n = 0;
    while n < 3 && n < bytes.len() && bytes[n] == b'#' {
        n += 1;
    }
    if n == 0 || n == bytes.len() || !bytes[n].is_ascii_whitespace() {
        return None;
    }
    Some(line[n..].trim_start())
}
fn pre_doc(body: &str, code: bool, sk: &Skin) -> AnyElement {
    let mut el = div().whitespace_normal().text_color(sk.text);
    if code {
        el = el
            .font_family("Menlo")
            .text_size(px(12.))
            .line_height(px(19.));
    }
    el.child(body.to_string()).into_any_element()
}
