//! Marks, logos, and wire paint for the Agent Workbench preview.
//!
//! Paths are the affectUI demo shapes. Paint adds the canvas origin, and
//! curves go through `cubic_bezier_to`. Quadratic elbows are converted to cubics.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn mix(a: u32, b: u32, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let av = ((a >> shift) & 0xff) as f32;
        let bv = ((b >> shift) & 0xff) as f32;
        (av + (bv - av) * t).round() as u32
    };
    hue((ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0))
}

pub(super) fn ease(clean: bool, t: f32) -> f32 {
    if clean {
        bez(t, 0.32, 0.72, 0.24, 1.)
    } else {
        bez(t, 0.22, 1., 0.36, 1.)
    }
}

pub(super) fn ease_std(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

pub(super) fn ease_in(t: f32) -> f32 {
    bez(t, 0.42, 0., 1., 1.)
}

fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

pub(super) struct Skin {
    pub clean: bool,
    pub font: f32,
    pub card: Hsla,
    pub strong: Hsla,
    pub strong_u: u32,
    pub ink: Hsla,
    pub text: Hsla,
    pub text_u: u32,
    pub muted: Hsla,
    pub fill: Hsla,
    pub edge: Hsla,
    pub blue_fg: Hsla,
    pub blue_bg: Hsla,
    pub ok: Hsla,
    pub ok_bg: Hsla,
    pub tag_bg: Hsla,
    pub shadow: Vec<BoxShadow>,
    pub lift: Vec<BoxShadow>,
    pub pop: Vec<BoxShadow>,
    pub radius: f32,
    pub msg: (f32, f32, f32, f32),
    pub work_r: f32,
    pub chip_r: f32,
    pub chip_px: f32,
    pub tag_r: f32,
    pub tag_px: f32,
    pub avatar_r: f32,
    pub logo_r: f32,
    pub file_r: f32,
    pub pop_r: f32,
    pub facts_r: f32,
    pub weight: FontWeight,
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let shadow = if clean {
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
    };
    let lift = if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014),
            shade(0., 2., 4., -1., 0x00000014),
            shade(0., 4., 12., -2., 0x0000000f),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 2., 8., 0., 0x00000012),
        ]
    };
    Skin {
        clean,
        font: if clean { 13. } else { 14. },
        card: hue(0xffffffff),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        strong_u: if clean { 0x000000ff } else { 0x171717ff },
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        text_u: if clean { 0x0000009c } else { 0x6b6b6bff },
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        fill: hue(if clean { 0x00000008 } else { 0xf7f7f7ff }),
        edge: hue(if clean { 0x00000014 } else { 0xecececff }),
        blue_fg: hue(0x0060e2ff),
        blue_bg: hue(0x0060e20f),
        ok: hue(0x346e4cff),
        ok_bg: hue(0x5fc88a24),
        tag_bg: hue(if clean { 0x0000000d } else { 0xf2f2f2ff }),
        shadow,
        lift,
        pop: vec![
            shade(0., 0., 0., 0.5, 0x00000014),
            shade(0., 2., 6., -1., 0x0000000f),
            shade(0., 14., 32., -8., 0x0000002e),
        ],
        radius: if clean { 12. } else { 16. },
        msg: if clean {
            (4., 10., 10., 10.)
        } else {
            (4., 14., 14., 14.)
        },
        work_r: if clean { 8. } else { 12. },
        chip_r: if clean { 6. } else { 999. },
        chip_px: if clean { 8. } else { 9. },
        tag_r: if clean { 5. } else { 999. },
        tag_px: if clean { 6. } else { 9. },
        avatar_r: if clean { 7. } else { 10. },
        logo_r: if clean { 8. } else { 10. },
        file_r: if clean { 6. } else { 8. },
        pop_r: if clean { 12. } else { 14. },
        facts_r: if clean { 8. } else { 10. },
        weight: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
    }
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

pub(super) fn inset(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), color)
        .spread_radius(px(0.5))
        .inset()]
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..8 {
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

#[derive(Clone, Copy)]
pub(super) enum Logo {
    Gmail,
    Calendar,
    Drive,
    Excel,
    Word,
    Pdf,
    Folder,
}

#[derive(Clone, Copy)]
pub(super) enum Ring {
    State,
    Step,
}

#[derive(Clone, Copy)]
enum Draw {
    Path(&'static str, u32),
    Rect(f32, f32, f32, f32, f32, u32),
    PathDown(&'static str, u32, u32),
    RectDown(f32, f32, f32, f32, f32, u32, u32),
}

#[derive(Clone, Copy)]
struct Map {
    ox: f32,
    oy: f32,
    vx: f32,
    vy: f32,
    s: f32,
    sx: f32,
    sy: f32,
}

impl Map {
    fn pt(&self, x: f32, y: f32) -> Point<Pixels> {
        let x = x + self.sx - self.vx;
        let y = y + self.sy - self.vy;
        point(px(self.ox + x * self.s), px(self.oy + y * self.s))
    }
}

pub(super) fn logo(kind: Logo, w: f32, h: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_logo(kind, bounds, window),
    )
    .w(px(w))
    .h(px(h))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn check_mark(color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_check(bounds, color, window),
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn spinner(id: String, ring: Ring) -> AnyElement {
    let ms = match ring {
        Ring::State => 900,
        Ring::Step => 800,
    };
    div()
        .size(px(12.))
        .flex_shrink_0()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(ms)).repeat(),
            move |el, t| {
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_spin(bounds, ring, t, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

const DELAYS: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

pub(super) fn pixel(id: &str, person: bool, busy: bool, epoch: u32, color: Hsla) -> AnyElement {
    let cells = if person { [1u8; 9] } else { cells_for(id) };
    let base = div().relative().size(px(16.)).flex_shrink_0();
    if !busy {
        let mut el = base;
        for i in 0..9 {
            if cells[i] == 1 {
                el = el.child(cell(i, color, 1.));
            }
        }
        return el.into_any_element();
    }
    let key = format!("awb-px-{id}-{epoch}");
    base.with_animation(
        key,
        Animation::new(Duration::from_millis(1200)).repeat(),
        move |el, t| {
            let mut el = el;
            for i in 0..9 {
                let phase = (t - DELAYS[i] / 1200.).rem_euclid(1.);
                el = el.child(cell(i, color, wave(phase)));
            }
            el
        },
    )
    .into_any_element()
}

fn cell(i: usize, color: Hsla, opacity: f32) -> AnyElement {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    div()
        .absolute()
        .left(px(2. + col * 4.5))
        .top(px(2. + row * 4.5))
        .size(px(3.))
        .rounded(px(0.75))
        .bg(color)
        .opacity(opacity)
        .into_any_element()
}

fn wave(phase: f32) -> f32 {
    let phase = phase.rem_euclid(1.);
    if phase < 0.5 {
        1. + (0.2 - 1.) * ease_io(phase / 0.5)
    } else {
        0.2 + (1. - 0.2) * ease_io((phase - 0.5) / 0.5)
    }
}

fn cells_for(id: &str) -> [u8; 9] {
    let mut t: u32 = 0;
    for ch in id.chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for attempt in 0..64 {
        let n = (t >> (attempt % 26)) & 63;
        let mut row = [0u8; 9];
        let mut on = 0u8;
        for e in 0..3 {
            let a = ((n >> (e * 2)) & 1) as u8;
            let b = ((n >> (e * 2 + 1)) & 1) as u8;
            row[e * 3] = a;
            row[e * 3 + 1] = b;
            row[e * 3 + 2] = a;
            on += a + b + a;
        }
        if on >= 5 {
            return row;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [1, 0, 1, 0, 1, 0, 1, 0, 1]
}

pub(super) fn shine(id: String, text: &'static str, from: u32, to: u32) -> AnyElement {
    div()
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(2000)).repeat(),
            move |el, t| {
                let u = (t * PI).sin();
                el.text_color(mix(from, to, u)).child(text)
            },
        )
        .into_any_element()
}

#[derive(Clone, Copy)]
pub(super) enum Seg {
    Line(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32, f32, f32),
}

pub(super) fn line(x0: f32, y0: f32, x1: f32, y1: f32) -> Seg {
    Seg::Line(x0, y0, x1, y1)
}

pub(super) fn bend(x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) -> Seg {
    Seg::Cubic(
        x0,
        y0,
        x0 + (cx - x0) * (2. / 3.),
        y0 + (cy - y0) * (2. / 3.),
        x1 + (cx - x1) * (2. / 3.),
        y1 + (cy - y1) * (2. / 3.),
        x1,
        y1,
    )
}

pub(super) fn segs_len(segs: &[Seg]) -> f32 {
    segs.iter().map(seg_len).sum()
}

pub(super) fn wires_canvas(items: Vec<(Vec<Seg>, Hsla)>) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
            for (segs, color) in &items {
                paint_segs(origin, segs, 1.25, true, *color, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

pub(super) fn comet(id: String, segs: Vec<Seg>, ms: u64) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(ms.max(1)))
                .with_easing(|t| bez(t, 0.45, 0., 0.25, 1.))
                .repeat(),
            move |el, t| {
                let segs = segs.clone();
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_comet(bounds, &segs, t, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

fn paint_comet(bounds: Bounds<Pixels>, segs: &[Seg], t: f32, window: &mut Window) {
    let len = segs_len(segs);
    if len < 1. {
        return;
    }
    let origin = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
    let span = 72_f32.min(len * 0.7);
    let travel = len + span;
    for n in 0..8 {
        let dash = span * (n as f32 + 1.) / 8.;
        let head = t * travel;
        let a = (head - dash).clamp(0., len);
        let b = head.clamp(0., len);
        if b - a < 0.5 {
            continue;
        }
        paint_span(origin, segs, a, b, 6., hue(0x0060E240), window);
        paint_span(origin, segs, a, b, 2., hue(0x0060E23C), window);
    }
}

fn paint_span(
    origin: (f32, f32),
    segs: &[Seg],
    a: f32,
    b: f32,
    width: f32,
    color: Hsla,
    window: &mut Window,
) {
    let steps = ((b - a) / 3.).ceil().max(1.) as usize;
    let mut path = stroke(width, false);
    path.move_to(at(origin, point_at(segs, a)));
    for i in 1..=steps {
        let d = a + (b - a) * (i as f32 / steps as f32);
        path.line_to(at(origin, point_at(segs, d)));
    }
    paint(path, color, window);
}

fn paint_segs(
    origin: (f32, f32),
    segs: &[Seg],
    width: f32,
    round: bool,
    color: Hsla,
    window: &mut Window,
) {
    if segs.is_empty() {
        return;
    }
    let mut path = stroke(width, round);
    path.move_to(at(origin, seg_start(&segs[0])));
    for seg in segs {
        match *seg {
            Seg::Line(_, _, x, y) => path.line_to(at(origin, (x, y))),
            Seg::Cubic(_, _, c1x, c1y, c2x, c2y, x, y) => {
                path.cubic_bezier_to(
                    at(origin, (x, y)),
                    at(origin, (c1x, c1y)),
                    at(origin, (c2x, c2y)),
                );
            }
        }
    }
    paint(path, color, window);
}

fn seg_start(seg: &Seg) -> (f32, f32) {
    match *seg {
        Seg::Line(x, y, _, _) | Seg::Cubic(x, y, _, _, _, _, _, _) => (x, y),
    }
}

fn seg_len(seg: &Seg) -> f32 {
    match *seg {
        Seg::Line(x0, y0, x1, y1) => dist(x0, y0, x1, y1),
        Seg::Cubic(x0, y0, c1x, c1y, c2x, c2y, x1, y1) => {
            cubic_len((x0, y0), (c1x, c1y), (c2x, c2y), (x1, y1))
        }
    }
}

fn point_at(segs: &[Seg], dist_along: f32) -> (f32, f32) {
    let mut left = dist_along.max(0.);
    for (i, seg) in segs.iter().enumerate() {
        let len = seg_len(seg);
        if left <= len || i + 1 == segs.len() {
            let t = if len < 1e-3 {
                0.
            } else {
                (left / len).clamp(0., 1.)
            };
            return seg_at(seg, t);
        }
        left -= len;
    }
    (0., 0.)
}

fn seg_at(seg: &Seg, u: f32) -> (f32, f32) {
    match *seg {
        Seg::Line(x0, y0, x1, y1) => (x0 + (x1 - x0) * u, y0 + (y1 - y0) * u),
        Seg::Cubic(x0, y0, c1x, c1y, c2x, c2y, x1, y1) => {
            let a = (x0, y0);
            let c1 = (c1x, c1y);
            let c2 = (c2x, c2y);
            let b = (x1, y1);
            let target = cubic_len(a, c1, c2, b) * u;
            let mut acc = 0.;
            let mut prev = a;
            for i in 1..=12 {
                let p = cubic_at(a, c1, c2, b, i as f32 / 12.);
                let step = dist(prev.0, prev.1, p.0, p.1);
                if acc + step >= target || i == 12 {
                    let f = if step < 1e-4 {
                        0.
                    } else {
                        ((target - acc) / step).clamp(0., 1.)
                    };
                    return (prev.0 + (p.0 - prev.0) * f, prev.1 + (p.1 - prev.1) * f);
                }
                acc += step;
                prev = p;
            }
            b
        }
    }
}

fn cubic_len(a: (f32, f32), c1: (f32, f32), c2: (f32, f32), b: (f32, f32)) -> f32 {
    let mut len = 0.;
    let mut prev = a;
    for i in 1..=12 {
        let p = cubic_at(a, c1, c2, b, i as f32 / 12.);
        len += dist(prev.0, prev.1, p.0, p.1);
        prev = p;
    }
    len
}

fn cubic_at(a: (f32, f32), c1: (f32, f32), c2: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1. - t;
    let (p0, p1, p2, p3) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
    (
        p0 * a.0 + p1 * c1.0 + p2 * c2.0 + p3 * b.0,
        p0 * a.1 + p1 * c1.1 + p2 * c2.1 + p3 * b.1,
    )
}

fn dist(x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let (dx, dy) = (x1 - x0, y1 - y0);
    (dx * dx + dy * dy).sqrt()
}

fn at(origin: (f32, f32), p: (f32, f32)) -> Point<Pixels> {
    point(px(origin.0 + p.0), px(origin.1 + p.1))
}

fn paint_logo(kind: Logo, bounds: Bounds<Pixels>, window: &mut Window) {
    let (view, shift, ops) = match kind {
        Logo::Gmail => ((52., 42., 88., 66.), (0., 0.), GMAIL),
        Logo::Calendar => ((0., 0., 200., 200.), (3.75, 3.75), CALENDAR),
        Logo::Drive => ((0., 0., 24., 24.), (0., 0.), DRIVE),
        Logo::Excel => ((0., 0., 32., 32.), (0., 0.), EXCEL),
        Logo::Word => ((0., 0., 32., 32.), (0., 0.), WORD),
        Logo::Pdf => ((0., 0., 24., 24.), (0., 0.), PDF),
        Logo::Folder => ((0., 0., 32., 26.), (0., 0.), FOLDER),
    };
    paint_ops(bounds, view, shift, ops, window);
}

fn paint_ops(
    bounds: Bounds<Pixels>,
    view: (f32, f32, f32, f32),
    shift: (f32, f32),
    ops: &[Draw],
    window: &mut Window,
) {
    let (bw, bh) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
    let (vx, vy, vw, vh) = view;
    let s = (bw / vw).min(bh / vh);
    let map = Map {
        ox: bounds.origin.x.as_f32() + (bw - vw * s) * 0.5,
        oy: bounds.origin.y.as_f32() + (bh - vh * s) * 0.5,
        vx,
        vy,
        s,
        sx: shift.0,
        sy: shift.1,
    };
    for op in ops {
        match *op {
            Draw::Path(d, color) => paint_d(d, hue(color), &map, window),
            Draw::Rect(x, y, w, h, r, color) => {
                paint_rrect(&map, x, y, w, h, r, hue(color), window)
            }
            Draw::PathDown(d, top, bottom) => paint_d(d, down(top, bottom), &map, window),
            Draw::RectDown(x, y, w, h, r, top, bottom) => {
                paint_rrect(&map, x, y, w, h, r, down(top, bottom), window)
            }
        }
    }
}

fn down(top: u32, bottom: u32) -> Background {
    linear_gradient(
        180.,
        linear_color_stop(hue(top), 0.),
        linear_color_stop(hue(bottom), 1.),
    )
}

fn paint_rrect(
    map: &Map,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: impl Into<Background>,
    window: &mut Window,
) {
    let mut path = PathBuilder::fill();
    let r = r.min(w * 0.5).min(h * 0.5).max(0.);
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

struct Pen {
    path: PathBuilder,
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

fn paint_d(d: &str, color: impl Into<Background>, map: &Map, window: &mut Window) {
    let b = d.as_bytes();
    let mut i = 0;
    let mut cmd = 0u8;
    let mut need_letter = true;
    let mut pen = Pen {
        path: PathBuilder::fill(),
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
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
            need_letter = false;
        } else if need_letter {
            break;
        }
        let ok = match cmd {
            b'M' | b'm' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
                if cmd == b'm' && pen.started {
                    x += pen.cx;
                    y += pen.cy;
                }
                pen.started = true;
                pen.move_to(map, x, y);
                cmd = if cmd == b'm' { b'l' } else { b'L' };
                true
            }
            b'L' | b'l' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
                if cmd == b'l' {
                    x += pen.cx;
                    y += pen.cy;
                }
                pen.line_to(map, x, y);
                true
            }
            b'H' | b'h' => {
                let Some(mut x) = num(b, &mut i) else { break };
                if cmd == b'h' {
                    x += pen.cx;
                }
                pen.line_to(map, x, pen.cy);
                true
            }
            b'V' | b'v' => {
                let Some(mut y) = num(b, &mut i) else { break };
                if cmd == b'v' {
                    y += pen.cy;
                }
                pen.line_to(map, pen.cx, y);
                true
            }
            b'C' | b'c' => {
                let Some((x1, y1, x2, y2, mut x, mut y)) = read6(b, &mut i) else {
                    break;
                };
                let (mut x1, mut y1, mut x2, mut y2) = (x1, y1, x2, y2);
                if cmd == b'c' {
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
                let Some((x2, y2, mut x, mut y)) = read4(b, &mut i) else {
                    break;
                };
                let (mut x2, mut y2) = (x2, y2);
                let (x1, y1) = if pen.curve {
                    (2. * pen.cx - pen.qx, 2. * pen.cy - pen.qy)
                } else {
                    (pen.cx, pen.cy)
                };
                if cmd == b's' {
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
                if cmd == b'a' {
                    x += pen.cx;
                    y += pen.cy;
                }
                if rx.abs() < 1e-4 || ry.abs() < 1e-4 {
                    pen.line_to(map, x, y);
                } else {
                    pen.arc(
                        map,
                        rx.abs(),
                        ry.abs(),
                        rot,
                        large.abs() > 0.5,
                        sweep.abs() > 0.5,
                        x,
                        y,
                    );
                }
                true
            }
            b'Z' | b'z' => {
                pen.close();
                need_letter = true;
                true
            }
            _ => break,
        };
        if !ok {
            break;
        }
    }
    if pen.open {
        pen.path.close();
    }
    paint(pen.path, color, window);
}

impl Pen {
    fn move_to(&mut self, map: &Map, x: f32, y: f32) {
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

    fn arc(
        &mut self,
        map: &Map,
        rx: f32,
        ry: f32,
        rot: f32,
        large: bool,
        sweep: bool,
        x: f32,
        y: f32,
    ) {
        if !self.open {
            self.move_to(map, x, y);
            return;
        }
        self.path.arc_to(
            point(px(rx * map.s), px(ry * map.s)),
            px(rot),
            large,
            sweep,
            map.pt(x, y),
        );
        self.cx = x;
        self.cy = y;
        self.curve = false;
    }

    fn close(&mut self) {
        if self.open {
            self.path.close();
            self.cx = self.sx;
            self.cy = self.sy;
            self.curve = false;
            self.open = false;
        }
    }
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
    while *i < b.len() {
        match b[*i] {
            b' ' | b'\n' | b'\t' | b'\r' | b',' => *i += 1,
            _ => break,
        }
    }
}

fn paint_check(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = stroke(2.4 * s, true);
    path.move_to(p(5., 13.));
    path.line_to(p(9., 17.));
    path.line_to(p(19., 7.));
    paint(path, color, window);
}

fn paint_spin(bounds: Bounds<Pixels>, ring: Ring, t: f32, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let c = bounds.size.width.as_f32() * 0.5;
    let (r, width, track, head) = match ring {
        Ring::State => (4.25, 1.25, 0x0060E240, 0x0060E2FF),
        Ring::Step => (5.25, 1.5, 0x0060E232, 0x0060E2C7),
    };
    let (cx, cy) = (ox + c, oy + c);
    let mut full = stroke(width, true);
    arc_px(&mut full, cx, cy, r, 0., TAU);
    full.close();
    paint(full, hue(track), window);
    let a0 = -PI * 0.5 + t * TAU;
    let mut head_path = stroke(width, true);
    arc_px(&mut head_path, cx, cy, r, a0, a0 + PI * 0.5);
    paint(head_path, hue(head), window);
}

fn arc_px(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    let steps = ((sweep.abs() / (PI / 3.)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    let mut a = a0;
    path.move_to(point(px(cx + r * a.cos()), px(cy + r * a.sin())));
    for _ in 0..steps {
        let b = a + da;
        let k = r * 4. / 3. * (da.abs() / 4.).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * b.cos(), cy + r * b.sin());
        path.cubic_bezier_to(
            point(px(x1), px(y1)),
            point(px(x0 - k * a.sin()), px(y0 + k * a.cos())),
            point(px(x1 + k * b.sin()), px(y1 - k * b.cos())),
        );
        a = b;
    }
}

fn stroke(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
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

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

const GMAIL: &[Draw] = &[
    Draw::Path("M58 108h14V74L52 59v43c0 3.32 2.69 6 6 6", 0x4285F4FF),
    Draw::Path("M120 108h14c3.32 0 6-2.69 6-6V59l-20 15", 0x34A853FF),
    Draw::Path("M120 48v26l20-15v-8c0-7.42-8.47-11.65-14.4-7.2", 0xFBBC04FF),
    Draw::Path("M72 74V48l24 18 24-18v26L96 92", 0xEA4335FF),
    Draw::Path(
        "M52 51v8l20 15V48l-5.6-4.2c-5.94-4.45-14.4-.22-14.4 7.2",
        0xC5221FFF,
    ),
];

const CALENDAR: &[Draw] = &[
    Draw::Path("M148.882 43.618l-47.368-5.263-57.895 5.263-5.264 52.632 5.263 52.632 52.632 6.579 52.632-6.579 5.263-53.947z", 0xFFFFFFFF),
    Draw::Path("M65.211 125.276c-3.934-2.658-6.658-6.539-8.145-11.671l9.132-3.763c.829 3.158 2.276 5.605 4.342 7.342 2.053 1.737 4.553 2.592 7.474 2.592 2.987 0 5.553-.908 7.697-2.724s3.224-4.132 3.224-6.934c0-2.868-1.132-5.211-3.395-7.026s-5.105-2.724-8.5-2.724h-5.276v-9.039H76.5c2.921 0 5.382-.789 7.382-2.368 2-1.579 3-3.737 3-6.487 0-2.447-.895-4.395-2.684-5.855s-4.053-2.197-6.803-2.197c-2.684 0-4.816.711-6.395 2.145s-2.724 3.197-3.447 5.276l-9.039-3.763c1.197-3.395 3.395-6.395 6.618-8.987 3.224-2.592 7.342-3.895 12.342-3.895 3.697 0 7.026.711 9.974 2.145 2.947 1.434 5.263 3.421 6.934 5.947 1.671 2.539 2.5 5.382 2.5 8.539 0 3.224-.776 5.947-2.329 8.184-1.553 2.237-3.461 3.947-5.724 5.145v.539c2.987 1.25 5.421 3.158 7.342 5.724 1.908 2.566 2.868 5.632 2.868 9.211s-.908 6.776-2.724 9.579c-1.816 2.803-4.329 5.013-7.513 6.618-3.197 1.605-6.789 2.421-10.776 2.421-4.618.013-8.881-1.316-12.815-3.974z", 0x1A73E8FF),
    Draw::Path("M121.25 79.961l-9.974 7.25-5.013-7.605 17.987-12.974h6.895v61.197h-9.895z", 0x1A73E8FF),
    Draw::Path("M148.882 196.25l47.368-47.368-23.684-10.526-23.684 10.526-10.526 23.684z", 0xEA4335FF),
    Draw::Path("M33.092 172.566l10.526 23.684h105.263v-47.368H43.618z", 0x34A853FF),
    Draw::Path("M11.974-3.75C3.25-3.75-3.75 3.25-3.75 11.974v136.908l23.684 10.526 23.684-10.526V43.618h105.263l10.526-23.684L148.882-3.75z", 0x4285F4FF),
    Draw::Path("M-3.75 148.882v31.579c0 8.724 7.066 15.789 15.789 15.789h31.579v-47.368z", 0x188038FF),
    Draw::Path("M148.882 43.618v105.263h47.368V43.618l-23.684-10.526z", 0xFBBC04FF),
    Draw::Path("M196.25 43.618V11.974c0-8.724-7.066-15.789-15.789-15.789h-31.579v47.368z", 0x1967D2FF),
];

const DRIVE: &[Draw] = &[
    Draw::Path("M12.01 1.485c-2.082 0-3.754.02-3.743.047.01.02 1.708 3.001 3.774 6.62l3.76 6.574h3.76c2.081 0 3.753-.02 3.742-.047-.005-.02-1.708-3.001-3.775-6.62l-3.76-6.574zm-4.76 1.73a789.828 789.861 0 0 0-3.63 6.319L0 15.868l1.89 3.298 1.885 3.297 3.62-6.335 3.618-6.33-1.88-3.287C8.1 4.704 7.255 3.22 7.25 3.214zm2.259 12.653-.203.348c-.114.198-.96 1.672-1.88 3.287a423.93 423.948 0 0 1-1.698 2.97c-.01.026 3.24.042 7.222.042h7.244l1.796-3.157c.992-1.734 1.85-3.23 1.906-3.323l.104-.167h-7.249z", 0x1FA463FF),
];

const EXCEL: &[Draw] = &[
    Draw::Path("M19.581 15.35 8.512 13.4v14.409A1.192 1.192 0 0 0 9.705 29h19.1A1.192 1.192 0 0 0 30 27.809V22.5Z", 0x185C37FF),
    Draw::Path("M19.581 3H9.705A1.192 1.192 0 0 0 8.512 4.191V9.5L19.581 16l5.861 1.95L30 16V9.5Z", 0x21A366FF),
    Draw::Path("M8.512 9.5h11.069V16H8.512Z", 0x107C41FF),
    Draw::Path("M28.806 3h-9.225v6.5H30V4.191A1.192 1.192 0 0 0 28.806 3Z", 0x33C481FF),
    Draw::Path("M19.581 16H30v6.5H19.581Z", 0x107C41FF),
    Draw::Rect(2., 8., 16., 16., 1.19, 0x107C41FF),
    Draw::Path("m5.9 20.4 3.27-5.07-3-5.04h2.4l1.64 3.2c.15.3.25.53.3.68h.02c.1-.24.22-.46.34-.7l1.75-3.18h2.21l-3.07 5.01 3.15 5.1h-2.36l-1.89-3.54a2.86 2.86 0 0 1-.22-.47h-.03a2.2 2.2 0 0 1-.22.46l-1.95 3.55Z", 0xFFFFFFFF),
];

const WORD: &[Draw] = &[
    Draw::Path("M28.806 3H9.705A1.192 1.192 0 0 0 8.512 4.191V9.5L19.581 12.75 30 9.5V4.191A1.192 1.192 0 0 0 28.806 3Z", 0x41A5EEFF),
    Draw::Path("M30 9.5H8.512V16l11.069 1.95L30 16Z", 0x2B7CD3FF),
    Draw::Path("M8.512 16v6.5l10.418 1.3L30 22.5V16Z", 0x185ABDFF),
    Draw::Path("M9.705 29h19.1A1.192 1.192 0 0 0 30 27.809V22.5H8.512v5.309A1.192 1.192 0 0 0 9.705 29Z", 0x103F91FF),
    Draw::Rect(2., 8., 16., 16., 1.19, 0x185ABDFF),
    Draw::Path("M7.05 19.1c.04.27.06.5.07.7h.03c.02-.19.05-.42.1-.69l.11-.6 1.24-5.33h1.6l1.29 5.25c.07.31.13.62.16.94h.03c.03-.31.07-.61.12-.91l1.03-5.28h1.46l-1.8 7.64h-1.71l-1.23-5.07a7.6 7.6 0 0 1-.12-.62 5.6 5.6 0 0 1-.06-.4h-.02l-.08.44c-.03.17-.07.36-.11.56l-1.15 5.09H6.39l-1.84-7.64h1.5l1.13 5.35c.03.11.05.25.07.42Z", 0xFFFFFFFF),
];

const PDF: &[Draw] = &[
    Draw::Rect(2., 2., 20., 20., 5., 0xB30B00FF),
    Draw::Path("M17.6 14.05c-.62-.63-2.3-.37-2.7-.32-.6-.57-1-1.27-1.15-1.52.21-.62.36-1.24.37-1.9 0-.57-.23-1.19-.87-1.19-.23 0-.45.14-.57.33-.28.48-.17 1.45.27 2.45a15.7 15.7 0 0 1-1.03 2.58c-.95.37-2.95 1.29-3.14 2.3-.06.3.04.6.27.79.23.18.5.25.78.25 1.13 0 2.26-1.55 3.03-2.89.65-.21 1.67-.52 2.69-.7 1.2 1.06 2.25 1.23 2.79 1.23.73 0 1-.32 1.08-.53.15-.37.03-.78-.1-.88Zm-.75.52c-.04.22-.26.37-.6.37-.08 0-.17-.01-.26-.04-.61-.15-1.18-.45-1.67-.85.41-.06 1.34-.15 2.01 0 .26.07.53.23.52.52Zm-4.22-5.13c.04-.07.12-.11.2-.11.21 0 .25.25.25.46-.02.48-.11.95-.27 1.41-.35-.92-.28-1.56-.18-1.76Zm-.04 4.39c.25-.48.6-1.37.73-1.74.28.47.75 1.02 1 1.27 0 .02-.98.21-1.73.47Zm-1.84 1.24c-.72 1.18-1.46 1.93-1.86 1.93a.38.38 0 0 1-.21-.06.32.32 0 0 1-.12-.28c.05-.43.88-1.05 2.19-1.59Z", 0xFFFFFFFF),
];

const FOLDER: &[Draw] = &[
    Draw::PathDown("M3.2 0h7.6c1.1 0 1.8.3 2.6 1l1.5 1.3c.6.5 1.2.7 2 .7h11.9A3.2 3.2 0 0 1 32 6.2v16.6a3.2 3.2 0 0 1-3.2 3.2H3.2A3.2 3.2 0 0 1 0 22.8V3.2A3.2 3.2 0 0 1 3.2 0Z", 0x3E9FDFFF, 0x2B88D2FF),
    Draw::RectDown(0., 5., 32., 21., 3.2, 0x74C9F9FF, 0x5BB6EEFF),
    Draw::Rect(0.6, 5.3, 30.8, 0.8, 0.4, 0xFFFFFF47),
    Draw::Rect(0., 21.2, 32., 0.7, 0., 0xFFFFFF38),
    Draw::Rect(0., 22.8, 32., 0.7, 0., 0xFFFFFF29),
];
