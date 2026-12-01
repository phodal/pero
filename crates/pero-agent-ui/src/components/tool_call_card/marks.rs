//! Icons and motion curves for Tool Call Card.
//!
//! Paths follow the affectUI demo SVGs. A pop is a size change plus opacity:
//! GPUI has no scale transform. A spinner is a redrawn arc. A chevron is
//! redrawn at an angle. A check is a polyline drawn out to a fraction.

use std::f32::consts::{PI, TAU};

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

use super::ToolCallIcon;

pub(super) struct Tone {
    pub clean: bool,
    pub strong: u32,
    pub ink: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub icon: u32,
    pub line: u32,
    pub hover: u32,
    pub wash: u32,
    pub tile: u32,
    pub code: u32,
    pub red: u32,
    pub red_bg: u32,
    pub red_line: u32,
    pub key: u32,
    pub string: u32,
    pub number: u32,
    pub literal: u32,
    pub accent: u32,
    pub radius: f32,
    pub name: f32,
    pub summary: f32,
    pub status: f32,
    pub root: f32,
    pub root_lh: f32,
}

pub(super) fn tone(look: Look) -> Tone {
    if look == Look::Clean {
        Tone {
            clean: true,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            icon: 0x00000072,
            line: 0x0000000f,
            hover: 0x00000008,
            wash: 0x00000004,
            tile: 0xffffffff,
            code: 0xfafafaff,
            red: 0xf04438ff,
            red_bg: 0xf044380a,
            red_line: 0xf0443824,
            key: 0x000000e0,
            string: 0x14b3f0e6,
            number: 0xb25e00ff,
            literal: 0xa651f0ff,
            accent: 0x0060e2c3,
            radius: 10.,
            name: 12.,
            summary: 13.,
            status: 12.,
            root: 13.,
            root_lh: 20.,
        }
    } else {
        Tone {
            clean: false,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            faint: 0x8a8a8aff,
            icon: 0x171717ff,
            line: 0xe7e7e7ff,
            hover: 0xfafafaff,
            wash: 0xfafafaff,
            tile: 0xf5f5f5ff,
            code: 0xfafafaff,
            red: 0xc4320aff,
            red_bg: 0xf044380f,
            red_line: 0xf0443829,
            key: 0x171717ff,
            string: 0x0b8576ff,
            number: 0xb25e00ff,
            literal: 0x8a35d6ff,
            accent: 0x171717ff,
            radius: 12.,
            name: 12.5,
            summary: 13.5,
            status: 12.5,
            root: 13.5,
            root_lh: 18.9,
        }
    }
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn mix(from: u32, to: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let channel = |shift: u32| {
        let a = (from >> shift) & 0xff;
        let b = (to >> shift) & 0xff;
        (f32::from(a as u8) + (f32::from(b as u8) - f32::from(a as u8)) * t).round() as u32
    };
    (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

pub(crate) fn ease(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(crate) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

pub(super) fn ease_pop(t: f32) -> f32 {
    bez(t, 0.34, 1.56, 0.64, 1.)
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

pub(super) fn card_shadow(clean: bool, line: u32) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(line))
                .spread_radius(px(1.))
                .inset(),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn stack_shadow(clean: bool, line: u32) -> Vec<BoxShadow> {
    if clean {
        card_shadow(true, line)
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(line))
                .spread_radius(px(1.))
                .inset(),
            BoxShadow::new(px(0.), px(0.), hue(0xffffffff)).spread_radius(px(2.)),
        ]
    }
}

pub(super) fn code_shadow(clean: bool, line: u32) -> Vec<BoxShadow> {
    let spread = if clean { 0.5 } else { 1. };
    vec![
        BoxShadow::new(px(0.), px(0.), hue(line))
            .spread_radius(px(spread))
            .inset(),
    ]
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn tool_glyph(kind: ToolCallIcon, size: f32, stroke: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            draw_tool(kind, stroke, color, bounds, window);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn spinner(motion: f32, clean: bool, track: Hsla, head: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::new(bounds, 16.);
            let r = if clean { 6. } else { 5.75 };
            let mut ring = map.pen(1.6);
            circle(&mut ring, 8., 8., r, &map);
            paint(ring, track, window);
            let rot = (motion.rem_euclid(800.) / 800.) * TAU;
            let mut arc = map.pen(1.6);
            arc_span(&mut arc, 8., 8., r, rot - PI / 2., rot, &map);
            paint(arc, head, window);
        },
    )
    .size(px(14.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn check_mark(age: f32, clean: bool, accent: Hsla, ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let delay = if clean { 160. } else { 80. };
            let drawn = ease(((age - delay) / 360.).clamp(0., 1.));
            let map = Map::new(bounds, 16.);
            if clean {
                let pop = ease_pop((age / 460.).clamp(0., 1.));
                let fade = ease((age / 460.).clamp(0., 1.)).clamp(0., 1.);
                let scale = 0.6 + 0.4 * pop;
                let mut disc = PathBuilder::fill();
                circle(&mut disc, 8., 8., 7. * scale, &map);
                paint(disc, accent.opacity(fade), window);
                let mut path = map.pen(1.5);
                grow(
                    &mut path,
                    &[(5.1, 8.2), (7.1, 10.1), (10.9, 6.)],
                    drawn,
                    scale,
                    &map,
                );
                paint(path, hue(0xffffffff).opacity(fade), window);
            } else if drawn > 0. {
                let mut path = map.pen(1.8);
                grow(
                    &mut path,
                    &[(3.5, 8.4), (6.6, 11.3), (12.5, 4.9)],
                    drawn,
                    1.,
                    &map,
                );
                paint(path, ink, window);
            }
        },
    )
    .size(px(14.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn error_mark(size: f32, clean: bool, red: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::new(bounds, 16.);
            if clean {
                let mut disc = PathBuilder::fill();
                circle(&mut disc, 8., 8., 7., &map);
                paint(disc, red, window);
                let mut path = map.pen(1.6);
                path.move_to(map.pt(8., 4.9));
                path.line_to(map.pt(8., 8.4));
                path.move_to(map.pt(8., 10.9));
                path.line_to(map.pt(8., 11.));
                paint(path, hue(0xffffffff), window);
            } else {
                let mut ring = map.pen(1.5);
                circle(&mut ring, 8., 8., 6., &map);
                paint(ring, red, window);
                let mut path = map.pen(1.5);
                path.move_to(map.pt(8., 5.));
                path.line_to(map.pt(8., 8.4));
                path.move_to(map.pt(8., 10.9));
                path.line_to(map.pt(8., 11.));
                paint(path, red, window);
            }
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn chevron(angle: f32, clean: bool, color: Hsla) -> AnyElement {
    let size = if clean { 12. } else { 14. };
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let vb = if clean { 12. } else { 16. };
            let map = Map::new(bounds, vb);
            let (pts, width, cx, cy) = if clean {
                ([(3.5, 5.25), (6., 7.75), (8.5, 5.25)], 1.2, 6., 6.)
            } else {
                ([(4.5, 6.25), (8., 9.75), (11.5, 6.25)], 1.5, 8., 8.)
            };
            let mut path = map.pen(width);
            let p0 = turn(pts[0].0, pts[0].1, cx, cy, angle);
            let p1 = turn(pts[1].0, pts[1].1, cx, cy, angle);
            let p2 = turn(pts[2].0, pts[2].1, cx, cy, angle);
            path.move_to(map.pt(p0.0, p0.1));
            path.line_to(map.pt(p1.0, p1.1));
            path.line_to(map.pt(p2.0, p2.1));
            paint(path, color, window);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn copy_pages(size: f32, stroke: f32, color: Hsla, filled: bool) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::new(bounds, 16.);
            if filled {
                let mut front = PathBuilder::fill();
                round_rect(&mut front, 5.5, 5.5, 8.5, 8.5, 2., &map);
                paint(front, color, window);
            }
            let mut back = map.pen(stroke);
            back.move_to(map.pt(10.6, 5.2));
            back.line_to(map.pt(10.6, 3.6));
            back.line_to(map.pt(3.4, 3.6));
            back.line_to(map.pt(3.4, 10.6));
            back.line_to(map.pt(5.4, 10.6));
            paint(back, color, window);
            if !filled {
                let mut front = map.pen(stroke);
                round_rect(&mut front, 5.25, 5.25, 8., 8., 2., &map);
                paint(front, color, window);
            }
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn copy_tick(size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::new(bounds, 16.);
            let mut path = map.pen(1.7);
            path.move_to(map.pt(3.5, 8.4));
            path.line_to(map.pt(6.6, 11.3));
            path.line_to(map.pt(12.5, 4.9));
            paint(path, color, window);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn retry_arrow(size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::new(bounds, 16.);
            let mut arc = map.pen(1.5);
            arc_span(&mut arc, 8., 8., 5.25, PI * 0.15, PI * 1.72, &map);
            paint(arc, color, window);
            let mut arrow = map.pen(1.5);
            arrow.move_to(map.pt(2.5, 2.5));
            arrow.line_to(map.pt(2.5, 5.25));
            arrow.line_to(map.pt(5.25, 5.25));
            paint(arrow, color, window);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn draw_tool(
    kind: ToolCallIcon,
    stroke: f32,
    color: Hsla,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let map = Map::new(bounds, 16.);
    let mut path = map.pen(stroke);
    match kind {
        ToolCallIcon::Search => {
            circle(&mut path, 7., 7., 4.25, &map);
            path.move_to(map.pt(10.25, 10.25));
            path.line_to(map.pt(13.25, 13.25));
        }
        ToolCallIcon::Page => {
            path.move_to(map.pt(4., 2.75));
            path.line_to(map.pt(9., 2.75));
            path.line_to(map.pt(12., 5.75));
            path.line_to(map.pt(12., 13.25));
            path.line_to(map.pt(4., 13.25));
            path.close();
            path.move_to(map.pt(9., 2.75));
            path.line_to(map.pt(9., 5.75));
            path.line_to(map.pt(12., 5.75));
            path.move_to(map.pt(6., 9.));
            path.line_to(map.pt(10., 9.));
            path.move_to(map.pt(6., 11.));
            path.line_to(map.pt(9., 11.));
        }
        ToolCallIcon::Deals => {
            ellipse(&mut path, 8., 4., 4.75, 1.75, &map);
            path.move_to(map.pt(3.25, 4.));
            path.line_to(map.pt(3.25, 12.));
            path.move_to(map.pt(12.75, 4.));
            path.line_to(map.pt(12.75, 12.));
            bowl(&mut path, 8., 12., 4.75, 1.75, &map);
            bowl(&mut path, 8., 8., 4.75, 1.75, &map);
        }
    }
    paint(path, color, window);
}

fn grow(path: &mut PathBuilder, pts: &[(f32, f32)], t: f32, scale: f32, map: &Map) {
    if pts.len() < 2 || t <= 0. {
        return;
    }
    let mut lens = Vec::new();
    let mut total = 0.;
    for pair in pts.windows(2) {
        let d = dist(pair[0], pair[1]);
        lens.push(d);
        total += d;
    }
    if total <= 0. {
        return;
    }
    let mut left = total * t.clamp(0., 1.);
    let start = placed(pts[0], scale);
    path.move_to(map.pt(start.0, start.1));
    for (i, len) in lens.iter().enumerate() {
        if left <= 0. {
            break;
        }
        let end = if left >= *len {
            left -= *len;
            pts[i + 1]
        } else {
            let u = left / *len;
            left = 0.;
            (
                pts[i].0 + (pts[i + 1].0 - pts[i].0) * u,
                pts[i].1 + (pts[i + 1].1 - pts[i].1) * u,
            )
        };
        let at = placed(end, scale);
        path.line_to(map.pt(at.0, at.1));
    }
}

fn placed(p: (f32, f32), scale: f32) -> (f32, f32) {
    (8. + (p.0 - 8.) * scale, 8. + (p.1 - 8.) * scale)
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

fn turn(x: f32, y: f32, cx: f32, cy: f32, deg: f32) -> (f32, f32) {
    let a = deg.to_radians();
    let (dx, dy) = (x - cx, y - cy);
    let (c, s) = (a.cos(), a.sin());
    (cx + dx * c - dy * s, cy + dx * s + dy * c)
}

struct Map {
    ox: f32,
    oy: f32,
    s: f32,
}

impl Map {
    fn new(bounds: Bounds<Pixels>, vb: f32) -> Self {
        let w = bounds.size.width.as_f32();
        let h = bounds.size.height.as_f32();
        let s = if vb <= 0. { 1. } else { (w / vb).min(h / vb) };
        Self {
            ox: bounds.origin.x.as_f32() + (w - vb * s) * 0.5,
            oy: bounds.origin.y.as_f32() + (h - vb * s) * 0.5,
            s,
        }
    }

    fn pt(&self, x: f32, y: f32) -> Point<Pixels> {
        point(px(self.ox + x * self.s), px(self.oy + y * self.s))
    }

    fn pen(&self, width: f32) -> PathBuilder {
        pen((width * self.s).max(0.4))
    }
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

fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, map: &Map) {
    ellipse(path, cx, cy, r, r, map);
}

fn ellipse(path: &mut PathBuilder, cx: f32, cy: f32, rx: f32, ry: f32, map: &Map) {
    let kx = rx * 0.552_284_8;
    let ky = ry * 0.552_284_8;
    path.move_to(map.pt(cx + rx, cy));
    path.cubic_bezier_to(
        map.pt(cx, cy + ry),
        map.pt(cx + rx, cy + ky),
        map.pt(cx + kx, cy + ry),
    );
    path.cubic_bezier_to(
        map.pt(cx - rx, cy),
        map.pt(cx - kx, cy + ry),
        map.pt(cx - rx, cy + ky),
    );
    path.cubic_bezier_to(
        map.pt(cx, cy - ry),
        map.pt(cx - rx, cy - ky),
        map.pt(cx - kx, cy - ry),
    );
    path.cubic_bezier_to(
        map.pt(cx + rx, cy),
        map.pt(cx + kx, cy - ry),
        map.pt(cx + rx, cy - ky),
    );
    path.close();
}

fn bowl(path: &mut PathBuilder, cx: f32, cy: f32, rx: f32, ry: f32, map: &Map) {
    let kx = rx * 0.552_284_8;
    let ky = ry * 0.552_284_8;
    path.move_to(map.pt(cx - rx, cy));
    path.cubic_bezier_to(
        map.pt(cx, cy + ry),
        map.pt(cx - rx, cy + ky),
        map.pt(cx - kx, cy + ry),
    );
    path.cubic_bezier_to(
        map.pt(cx + rx, cy),
        map.pt(cx + kx, cy + ry),
        map.pt(cx + rx, cy + ky),
    );
}

fn arc_span(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, map: &Map) {
    let mut a = a0;
    let step = PI / 2.;
    let dir = if a1 >= a0 { 1. } else { -1. };
    path.move_to(map.pt(cx + r * a.cos(), cy + r * a.sin()));
    while (a1 - a).abs() > 0.01 {
        let next = if (a1 - a).abs() <= step {
            a1
        } else {
            a + dir * step
        };
        let k = 0.552_284_8 * r * (next - a).abs() / (PI / 2.);
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * next.cos(), cy + r * next.sin());
        let c0 = (x0 - k * a.sin() * dir, y0 + k * a.cos() * dir);
        let c1 = (x1 + k * next.sin() * dir, y1 - k * next.cos() * dir);
        path.cubic_bezier_to(map.pt(x1, y1), map.pt(c0.0, c0.1), map.pt(c1.0, c1.1));
        a = next;
    }
}

fn round_rect(path: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32, map: &Map) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    path.move_to(map.pt(x + r, y));
    path.line_to(map.pt(x + w - r, y));
    path.cubic_bezier_to(
        map.pt(x + w, y + r),
        map.pt(x + w - r + k, y),
        map.pt(x + w, y + r - k),
    );
    path.line_to(map.pt(x + w, y + h - r));
    path.cubic_bezier_to(
        map.pt(x + w - r, y + h),
        map.pt(x + w, y + h - r + k),
        map.pt(x + w - r + k, y + h),
    );
    path.line_to(map.pt(x + r, y + h));
    path.cubic_bezier_to(
        map.pt(x, y + h - r),
        map.pt(x + r - k, y + h),
        map.pt(x, y + h - r + k),
    );
    path.line_to(map.pt(x, y + r));
    path.cubic_bezier_to(map.pt(x + r, y), map.pt(x, y + r - k), map.pt(x + r - k, y));
    path.close();
}
