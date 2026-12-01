//! Fork rail, checkpoint dots, and the tool marks for Agent Checkpoints.
//!
//! Paths are in the canvas box; paint adds `bounds.origin`. Curves go through
//! `cubic_bezier_to`, including SVG arcs. There is no element rotate or scale.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn cover(base: Hsla, ink: Hsla) -> Hsla {
    let base = Rgba::from(base);
    let ink = Rgba::from(ink);
    let a = ink.a.clamp(0., 1.);
    Hsla::from(Rgba {
        r: ink.r * a + base.r * (1. - a),
        g: ink.g * a + base.g * (1. - a),
        b: ink.b * a + base.b * (1. - a),
        a: 1.,
    })
}

pub(super) fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let a = Rgba::from(a);
    let b = Rgba::from(b);
    Hsla::from(Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    })
}

pub(super) fn ease(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

pub(super) fn ease_std(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Slack,
    Github,
    Notion,
    Figma,
    Stripe,
}

#[derive(Clone, Copy)]
pub(super) struct Wire {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub row: f32,
    pub fork: bool,
    pub color: Hsla,
}

pub(super) fn wire(id: String, top: f32, width: f32, height: f32, item: Wire) -> AnyElement {
    let ms = if item.fork { 380 } else { 220 };
    div()
        .absolute()
        .left(px(0.))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .with_animation(
            id,
            Animation::new(Duration::from_millis(ms)).with_easing(ease),
            move |el, t| {
                let item = item;
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_wire(bounds, &item, t, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

pub(super) fn bead(
    id: String,
    glint: Option<String>,
    cx: f32,
    cy: f32,
    radius: f32,
    fill: Hsla,
    ring: Hsla,
) -> AnyElement {
    let outer = (radius + 0.75) * 2.;
    let mut dot = div().absolute().child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| paint_bead(bounds, fill, ring, radius, window),
        )
        .size_full(),
    );
    if let Some(glint) = glint {
        dot = dot.child(glint_el(glint));
    }
    dot.with_animation(
        id,
        Animation::new(Duration::from_millis(180)).with_easing(ease),
        move |el, t| {
            let d = outer * (0.4 + 0.6 * t);
            el.left(px(cx - d * 0.5))
                .top(px(cy - d * 0.5))
                .size(px(d))
                .opacity(t)
        },
    )
    .into_any_element()
}

pub(super) fn fork_mark(color: Hsla) -> AnyElement {
    icon(16., move |bounds, window| {
        let map = Map::fit(bounds, 16., 16.);
        stroke(&map, "M5 2.5v11", 1.5, color.opacity(0.45), window);
        stroke(
            &map,
            "M5 8c0 2 1.6 2.6 3.2 2.6H9",
            1.5,
            color.opacity(0.45),
            window,
        );
        disc(&map, 5., 5., 2.25, color, window);
        disc(&map, 11.25, 10.6, 2.25, color, window);
    })
}

pub(super) fn folder_mark(color: Hsla) -> AnyElement {
    icon(12., move |bounds, window| {
        let map = Map::fit(bounds, 12., 12.);
        fill(&map, "M1.4 3.1c0-.72.58-1.3 1.3-1.3h1.72c.38 0 .73.19.94.5l.6.9h3.34c.72 0 1.3.58 1.3 1.3V6H1.4Z", color, window);
        fill(
            &map,
            "M1 6.95C.86 6.3 1.36 5.7 2.02 5.7h7.96c.66 0 1.16.6 1.02 1.25l-.5 2.4a1.3 1.3 0 0 1-1.27 1.05H2.77A1.3 1.3 0 0 1 1.5 9.35Z",
            color.opacity(0.45),
            window,
        );
    })
}

pub(super) fn rewind_mark(color: Hsla) -> AnyElement {
    icon(12., move |bounds, window| {
        let map = Map::fit(bounds, 12., 12.);
        stroke(&map, "M2.6 3.6A4 4 0 1 1 2 6.4", 1.4, color, window);
        stroke(&map, "M2.2 1.6v2.4h2.4", 1.4, color, window);
    })
}

pub(super) fn tool_mark(tool: Tool, size: f32, ink: Hsla) -> AnyElement {
    icon(size, move |bounds, window| match tool {
        Tool::Slack => slack(bounds, window),
        Tool::Github => {
            let map = Map::fit(bounds, 24., 24.);
            fill(&map, GITHUB, ink, window);
        }
        Tool::Notion => {
            let map = Map::fit(bounds, 24., 24.);
            fill(&map, NOTION, ink, window);
        }
        Tool::Figma => figma(bounds, window),
        Tool::Stripe => stripe(bounds, window),
    })
}

fn icon(size: f32, paint: impl Fn(Bounds<Pixels>, &mut Window) + 'static) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint(bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn glint_el(id: String) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(820)),
            move |el, t| {
                let start = 120. / 820.;
                let u = if t <= start {
                    0.
                } else {
                    ease_io((t - start) / (1. - start))
                };
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_glint(bounds, u, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

fn paint_wire(bounds: Bounds<Pixels>, item: &Wire, t: f32, window: &mut Window) {
    if t <= 0.01 {
        return;
    }
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    let (x0, y0, x1, y1) = (item.x0, item.y0, item.x1, item.y1);
    let mut path = stroke_px(1.5);
    let len = if (x0 - x1).abs() < 0.1 {
        path.move_to(p(x0, y0));
        path.line_to(p(x1, y1));
        (y1 - y0).abs()
    } else {
        let row = item.row;
        let elbow = y0 + row * 0.85;
        let c1 = (x0, y0 + row * 0.5);
        let c2 = (x1, elbow - row * 0.45);
        path.move_to(p(x0, y0));
        path.cubic_bezier_to(p(x1, elbow), p(c1.0, c1.1), p(c2.0, c2.1));
        path.line_to(p(x1, y1));
        cubic_len((x0, y0), c1, c2, (x1, elbow)) + (y1 - elbow).abs()
    };
    if len < 0.5 {
        return;
    }
    let path = path.dash_array(&[px((len * t).max(0.2)), px(len + 8.)]);
    paint(path, item.color, window);
}

fn paint_bead(bounds: Bounds<Pixels>, fill: Hsla, ring: Hsla, radius: f32, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let d = bounds.size.width.as_f32();
    let c = d * 0.5;
    // The 1.5 stroke is centered on the radius, so the fill stops 0.75 inside it.
    let inner = c * ((radius - 0.75) / (radius + 0.75));
    oval_px(window, ox, oy, c, c, c, c, 0., ring);
    oval_px(window, ox, oy, c, c, inner, inner, 0., fill);
}

fn paint_glint(bounds: Bounds<Pixels>, u: f32, window: &mut Window) {
    let alpha = (u * PI).sin() * 0.55;
    if alpha < 0.02 {
        return;
    }
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let d = bounds.size.width.as_f32();
    let c = d * 0.5;
    // A rotated bar clipped to the head. No circle clip, so the oval stays inside the fill.
    let x = c + (u * 2. - 1.) * d * 0.12;
    oval_px(
        window,
        ox,
        oy,
        x,
        c,
        d * 0.1,
        d * 0.26,
        20_f32.to_radians(),
        hue(0xffffffff).opacity(alpha),
    );
}

fn cubic_len(p0: (f32, f32), c1: (f32, f32), c2: (f32, f32), p1: (f32, f32)) -> f32 {
    let at = |t: f32| {
        let u = 1. - t;
        let (b0, b1, b2, b3) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
        (
            b0 * p0.0 + b1 * c1.0 + b2 * c2.0 + b3 * p1.0,
            b0 * p0.1 + b1 * c1.1 + b2 * c2.1 + b3 * p1.1,
        )
    };
    let mut len = 0.;
    let mut prev = p0;
    for i in 1..=16 {
        let p = at(i as f32 / 16.);
        let (dx, dy) = (p.0 - prev.0, p.1 - prev.1);
        len += (dx * dx + dy * dy).sqrt();
        prev = p;
    }
    len
}

fn oval_px(
    window: &mut Window,
    ox: f32,
    oy: f32,
    cx: f32,
    cy: f32,
    a: f32,
    b: f32,
    rot: f32,
    color: Hsla,
) {
    if a < 0.2 || b < 0.2 {
        return;
    }
    let (s, c) = (rot.sin(), rot.cos());
    let p = |x: f32, y: f32| point(px(ox + cx + x * c - y * s), px(oy + cy + x * s + y * c));
    let k = 0.552_284_8;
    let mut path = PathBuilder::fill();
    path.move_to(p(a, 0.));
    path.cubic_bezier_to(p(0., b), p(a, k * b), p(k * a, b));
    path.cubic_bezier_to(p(-a, 0.), p(-k * a, b), p(-a, k * b));
    path.cubic_bezier_to(p(0., -b), p(-a, -k * b), p(-k * a, -b));
    path.cubic_bezier_to(p(a, 0.), p(k * a, -b), p(a, -k * b));
    path.close();
    paint(path, color, window);
}

fn slack(bounds: Bounds<Pixels>, window: &mut Window) {
    let base = Map::fit(bounds, 49.883, 49.877);
    for (d, color, tx, ty) in SLACK {
        let mut map = base;
        map.tx = tx;
        map.ty = ty;
        fill(&map, d, hue(color), window);
    }
}

fn figma(bounds: Bounds<Pixels>, window: &mut Window) {
    let map = Map::fit(bounds, 38., 57.);
    for (d, color) in FIGMA {
        fill(&map, d, hue(color), window);
    }
}

fn stripe(bounds: Bounds<Pixels>, window: &mut Window) {
    let map = Map::fit(bounds, 24., 24.);
    round_rect(&map, 0., 0., 24., 24., 6., hue(0x635bffff), window);
    let mut glyph = map;
    glyph.k = 0.5833;
    glyph.tx = 5.;
    glyph.ty = 5.;
    fill(&glyph, STRIPE, hue(0xffffffff), window);
}

fn round_rect(map: &Map, x: f32, y: f32, w: f32, h: f32, r: f32, color: Hsla, window: &mut Window) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.);
    let mut path = filled();
    if r < 0.05 {
        path.move_to(map.pt(x, y));
        path.line_to(map.pt(x + w, y));
        path.line_to(map.pt(x + w, y + h));
        path.line_to(map.pt(x, y + h));
    } else {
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
    }
    path.close();
    paint(path, color, window);
}

#[derive(Clone, Copy)]
struct Map {
    ox: f32,
    oy: f32,
    s: f32,
    tx: f32,
    ty: f32,
    k: f32,
}

impl Map {
    fn fit(bounds: Bounds<Pixels>, vw: f32, vh: f32) -> Self {
        let (bw, bh) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
        let s = (bw / vw).min(bh / vh);
        Self {
            ox: bounds.origin.x.as_f32() + (bw - vw * s) * 0.5,
            oy: bounds.origin.y.as_f32() + (bh - vh * s) * 0.5,
            s,
            tx: 0.,
            ty: 0.,
            k: 1.,
        }
    }

    fn pt(self, x: f32, y: f32) -> Point<Pixels> {
        let x = x * self.k + self.tx;
        let y = y * self.k + self.ty;
        point(px(self.ox + x * self.s), px(self.oy + y * self.s))
    }
}

fn disc(map: &Map, cx: f32, cy: f32, r: f32, color: Hsla, window: &mut Window) {
    let k = 0.552_284_8;
    let p = |x: f32, y: f32| map.pt(cx + x, cy + y);
    let mut path = filled();
    path.move_to(p(r, 0.));
    path.cubic_bezier_to(p(0., r), p(r, r * k), p(r * k, r));
    path.cubic_bezier_to(p(-r, 0.), p(-r * k, r), p(-r, r * k));
    path.cubic_bezier_to(p(0., -r), p(-r, -r * k), p(-r * k, -r));
    path.cubic_bezier_to(p(r, 0.), p(r * k, -r), p(r, -r * k));
    path.close();
    paint(path, color, window);
}

fn fill(map: &Map, d: &str, color: Hsla, window: &mut Window) {
    paint_path(d, map, None, color, window);
}

fn stroke(map: &Map, d: &str, width: f32, color: Hsla, window: &mut Window) {
    paint_path(d, map, Some(width), color, window);
}

fn filled() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(opt) = &mut path.style {
        opt.fill_rule = FillRule::NonZero;
    }
    path
}

fn stroke_px(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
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

struct Pen {
    path: PathBuilder,
    fill: bool,
    cx: f32,
    cy: f32,
    sx: f32,
    sy: f32,
    qx: f32,
    qy: f32,
    curve: bool,
    open: bool,
    started: bool,
}

fn paint_path(d: &str, map: &Map, width: Option<f32>, color: Hsla, window: &mut Window) {
    let b = d.as_bytes();
    let mut i = 0;
    let mut cmd = 0u8;
    let mut need = true;
    let mut pen = Pen {
        path: if let Some(width) = width {
            stroke_px(width * map.s)
        } else {
            filled()
        },
        fill: width.is_none(),
        cx: 0.,
        cy: 0.,
        sx: 0.,
        sy: 0.,
        qx: 0.,
        qy: 0.,
        curve: false,
        open: false,
        started: false,
    };
    loop {
        skip(b, &mut i);
        if i >= b.len() {
            break;
        }
        let before = i;
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
            need = false;
        } else if need {
            break;
        }
        let kind = cmd;
        let ok = match kind {
            b'M' | b'm' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
                if kind == b'm' && pen.started {
                    x += pen.cx;
                    y += pen.cy;
                }
                pen.started = true;
                pen.move_to(map, x, y);
                cmd = if kind == b'm' { b'l' } else { b'L' };
                true
            }
            b'L' | b'l' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
                if kind == b'l' {
                    x += pen.cx;
                    y += pen.cy;
                }
                pen.line_to(map, x, y);
                true
            }
            b'H' | b'h' => {
                let Some(mut x) = num(b, &mut i) else { break };
                if kind == b'h' {
                    x += pen.cx;
                }
                pen.line_to(map, x, pen.cy);
                true
            }
            b'V' | b'v' => {
                let Some(mut y) = num(b, &mut i) else { break };
                if kind == b'v' {
                    y += pen.cy;
                }
                pen.line_to(map, pen.cx, y);
                true
            }
            b'C' | b'c' => {
                let Some((mut x1, mut y1, mut x2, mut y2, mut x, mut y)) = read6(b, &mut i) else {
                    break;
                };
                if kind == b'c' {
                    x1 += pen.cx;
                    y1 += pen.cy;
                    x2 += pen.cx;
                    y2 += pen.cy;
                    x += pen.cx;
                    y += pen.cy;
                }
                pen.cubic(map, x1, y1, x2, y2, x, y);
                true
            }
            b'S' | b's' => {
                let Some((mut x2, mut y2, mut x, mut y)) = read4(b, &mut i) else {
                    break;
                };
                let (x1, y1) = if pen.curve {
                    (2. * pen.cx - pen.qx, 2. * pen.cy - pen.qy)
                } else {
                    (pen.cx, pen.cy)
                };
                if kind == b's' {
                    x2 += pen.cx;
                    y2 += pen.cy;
                    x += pen.cx;
                    y += pen.cy;
                }
                pen.cubic(map, x1, y1, x2, y2, x, y);
                true
            }
            b'A' | b'a' => {
                let Some(rx) = num(b, &mut i) else { break };
                let Some(ry) = num(b, &mut i) else { break };
                let Some(rot) = num(b, &mut i) else { break };
                let Some(large) = num(b, &mut i) else { break };
                let Some(sweep) = num(b, &mut i) else { break };
                let Some(mut x) = num(b, &mut i) else { break };
                let Some(mut y) = num(b, &mut i) else { break };
                if kind == b'a' {
                    x += pen.cx;
                    y += pen.cy;
                }
                if !pen.open {
                    pen.move_to(map, x, y);
                } else if rx.abs() < 1e-4 || ry.abs() < 1e-4 {
                    pen.line_to(map, x, y);
                } else {
                    arc_cubics(
                        &mut pen.path,
                        map,
                        pen.cx,
                        pen.cy,
                        rx.abs(),
                        ry.abs(),
                        rot,
                        large.abs() > 0.5,
                        sweep.abs() > 0.5,
                        x,
                        y,
                    );
                    pen.cx = x;
                    pen.cy = y;
                    pen.curve = false;
                }
                true
            }
            b'Z' | b'z' => {
                pen.close_path();
                need = true;
                true
            }
            _ => false,
        };
        if !ok || i == before {
            break;
        }
    }
    if pen.fill && pen.open {
        pen.path.close();
    }
    paint(pen.path, color, window);
}

impl Pen {
    fn move_to(&mut self, map: &Map, x: f32, y: f32) {
        if self.fill && self.open {
            self.path.close();
        }
        self.path.move_to(map.pt(x, y));
        self.cx = x;
        self.cy = y;
        self.sx = x;
        self.sy = y;
        self.curve = false;
        self.open = true;
    }

    fn line_to(&mut self, map: &Map, x: f32, y: f32) {
        if !self.open {
            self.move_to(map, x, y);
            return;
        }
        self.path.line_to(map.pt(x, y));
        self.cx = x;
        self.cy = y;
        self.curve = false;
    }

    fn cubic(&mut self, map: &Map, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        if !self.open {
            self.move_to(map, x, y);
            return;
        }
        self.path
            .cubic_bezier_to(map.pt(x, y), map.pt(x1, y1), map.pt(x2, y2));
        self.qx = x2;
        self.qy = y2;
        self.cx = x;
        self.cy = y;
        self.curve = true;
    }

    fn close_path(&mut self) {
        if self.open {
            self.path.close();
            self.cx = self.sx;
            self.cy = self.sy;
            self.curve = false;
            self.open = false;
        }
    }
}

fn arc_cubics(
    path: &mut PathBuilder,
    map: &Map,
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
    let phi = phi_deg.to_radians();
    let (sp, cp) = (phi.sin(), phi.cos());
    let (dx, dy) = ((x1 - x2) / 2., (y1 - y2) / 2.);
    let x1p = cp * dx + sp * dy;
    let y1p = -sp * dx + cp * dy;
    let lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lam > 1. {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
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
        dtheta -= TAU;
    }
    if sweep && dtheta < 0. {
        dtheta += TAU;
    }
    if dtheta.abs() < 1e-4 {
        path.line_to(map.pt(x2, y2));
        return;
    }
    let segs = (dtheta.abs() / (PI / 2.)).ceil().clamp(1., 8.) as i32;
    let dt = dtheta / segs as f32;
    let mut t0 = theta1;
    for _ in 0..segs {
        let t1 = t0 + dt;
        let k = (4. / 3.) * (dt / 4.).tan();
        let (c0, s0) = (t0.cos(), t0.sin());
        let (c1, s1) = (t1.cos(), t1.sin());
        let at = |x: f32, y: f32| {
            let (x, y) = (x * rx, y * ry);
            map.pt(cx + cp * x - sp * y, cy + sp * x + cp * y)
        };
        path.cubic_bezier_to(
            at(c1, s1),
            at(c0 - k * s0, s0 + k * c0),
            at(c1 + k * s1, s1 - k * c1),
        );
        t0 = t1;
    }
    path.line_to(map.pt(x2, y2));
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

fn read2(b: &[u8], i: &mut usize) -> Option<(f32, f32)> {
    Some((num(b, i)?, num(b, i)?))
}

fn read4(b: &[u8], i: &mut usize) -> Option<(f32, f32, f32, f32)> {
    Some((num(b, i)?, num(b, i)?, num(b, i)?, num(b, i)?))
}

fn read6(b: &[u8], i: &mut usize) -> Option<(f32, f32, f32, f32, f32, f32)> {
    Some((
        num(b, i)?,
        num(b, i)?,
        num(b, i)?,
        num(b, i)?,
        num(b, i)?,
        num(b, i)?,
    ))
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
    let mut dot = false;
    while *i < b.len() {
        let c = b[*i];
        if c.is_ascii_digit() {
            saw = true;
            *i += 1;
        } else if c == b'.' && !dot {
            dot = true;
            *i += 1;
        } else {
            break;
        }
    }
    if !saw {
        *i = start;
        return None;
    }
    if *i < b.len() && (b[*i] == b'e' || b[*i] == b'E') {
        let mark = *i;
        *i += 1;
        if *i < b.len() && (b[*i] == b'+' || b[*i] == b'-') {
            *i += 1;
        }
        let exp = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        if *i == exp {
            *i = mark;
        }
    }
    std::str::from_utf8(&b[start..*i]).ok()?.parse().ok()
}

fn skip(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b'\n' | b'\t' | b'\r' | b',') {
        *i += 1;
    }
}

const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";

const NOTION: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";

const STRIPE: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";

const FIGMA: [(&str, u32); 5] = [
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

const SLACK: [(&str, u32, f32, f32); 8] = [
    ("M18.3549 10.4784C15.4713 10.4784 13.1157 8.12279 13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V10.4784H18.3549Z", 0x36c5f0ff, 0., 0.),
    ("M18.3575 13.12C21.2411 13.12 23.5967 15.4756 23.5967 18.3592C23.5967 21.2428 21.2411 23.5984 18.3575 23.5984H5.2392C2.35561 23.5984 0 21.2428 0 18.3592C0 15.4756 2.35561 13.12 5.2392 13.12H18.3575Z", 0x36c5f0ff, 0., 0.),
    ("M13.1244 18.3592C13.1244 15.4756 15.48 13.12 18.3636 13.12C21.2472 13.12 23.6028 15.4756 23.6028 18.3592C23.6028 21.2428 21.2472 23.5984 18.3636 23.5984H13.1244V18.3592Z", 0x2eb67dff, 26.28, 0.),
    ("M10.4785 18.3575C10.4785 21.2411 8.12286 23.5967 5.23927 23.5967C2.35568 23.5967 7.4362e-05 21.2411 7.4362e-05 18.3575V5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0C8.12286 0 10.4785 2.35561 10.4785 5.2392V18.3575Z", 0x2eb67dff, 26.28, 0.),
    ("M10.4784 5.2392C10.4784 8.12279 8.12279 10.4784 5.2392 10.4784C2.35561 10.4784 0 8.12279 0 5.2392C0 2.35561 2.35561 0 5.2392 0H10.4784V5.2392Z", 0xe01e5aff, 0., 26.28),
    ("M13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V18.3575C23.5941 21.2411 21.2385 23.5967 18.3549 23.5967C15.4713 23.5967 13.1157 21.2411 13.1157 18.3575V5.2392Z", 0xe01e5aff, 0., 26.28),
    ("M5.23927 13.1157C8.12286 13.1157 10.4785 15.4713 10.4785 18.3549C10.4785 21.2385 8.12286 23.5941 5.23927 23.5941C2.35568 23.5941 7.4362e-05 21.2385 7.4362e-05 18.3549V13.1157H5.23927Z", 0xecb22eff, 26.28, 26.28),
    ("M5.23927 10.4784C2.35568 10.4784 7.4362e-05 8.12279 7.4362e-05 5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0H18.3576C21.2412 0 23.5968 2.35561 23.5968 5.2392C23.5968 8.12279 21.2412 10.4784 18.3576 10.4784H5.23927Z", 0xecb22eff, 26.28, 26.28),
];
