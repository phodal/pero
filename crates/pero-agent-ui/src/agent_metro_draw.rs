//! Metro geometry and path paint for the Agent Metro Map preview.
//!
//! Routes bend on 45° elbows, sit side by side when they share an edge, and
//! pass through each station. Corners that are not stations become cubics.

use std::f32::consts::PI;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(crate) const N_LINES: usize = 6;
pub(crate) const N_STOPS: usize = 21;
pub(crate) const BELOW: u8 = 0;
pub(crate) const ABOVE: u8 = 1;
pub(crate) const AHEAD: u8 = 0;
pub(crate) const NOW: u8 = 1;
pub(crate) const PASSED: u8 = 2;
pub(crate) const WAIT: u8 = 3;
pub(crate) const FAIL: u8 = 4;
pub(crate) const PALETTE: [u32; N_LINES] = [
    0x0060e2d9, 0xa651f0ff, 0x14b3a0ff, 0xf28a2eff, 0xee3e9eff, 0x5e6ad2ff,
];
const HUB: u32 = 0x0000008c;
const WARN: u32 = 0xe8a200ff;
const BAD: u32 = 0xe5484dff;
const BOX: u32 = 0xffffffff;
const CARD: u32 = 0xffffffff;
const SIDES: [&[i32]; 8] = [&[1, 2, 3], &[5, 6, 7], &[0], &[4], &[1], &[3], &[7], &[5]];

#[derive(Clone, Copy)]
pub(crate) struct StopIn {
    pub id: &'static str,
    pub label: &'static str,
    pub col: i32,
    pub row: i32,
    pub prefer: u8,
}

#[derive(Clone, Copy)]
pub(crate) struct LineIn {
    pub id: &'static str,
    pub stops: &'static [&'static str],
}

#[derive(Clone, Copy)]
pub(crate) struct Pt {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct GlidePaint {
    pub from: u8,
    pub to: u8,
    pub ms: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct FramePaint {
    pub clock: f32,
    pub focus: bool,
    pub lit_line: [bool; N_LINES],
    pub lit_stop: [bool; N_STOPS],
    pub open_stop: [bool; N_STOPS],
    pub kind: [u8; N_STOPS],
    pub solid: [u8; N_LINES],
    pub glide: [Option<GlidePaint>; N_LINES],
}

pub(crate) struct Place {
    pub id: &'static str,
    pub x: f32,
    pub y: f32,
    pub lx: f32,
    pub ly: f32,
    pub lw: f32,
    pub lines: Vec<usize>,
}

struct Route {
    pts: Vec<Pt>,
    idx: Vec<usize>,
}

pub(crate) struct MapGeom {
    pub width: f32,
    pub height: f32,
    pub places: Vec<Place>,
    routes: Vec<Route>,
    keep: Vec<Pt>,
}

#[derive(Clone, Copy)]
enum Seg {
    Line(Pt),
    Quad(Pt, Pt),
}

struct Curve {
    start: Pt,
    segs: Vec<Seg>,
}

#[derive(Clone, Copy)]
pub(crate) enum Logo {
    Claude,
    OpenAi,
    Gemini,
    Notion,
    GitHub,
    Slack,
    Linear,
    Vercel,
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn over_white(color: u32, p: f32) -> u32 {
    let a = ((color & 0xff) as f32 / 255.) * p;
    let ch = |shift: u32| {
        let c = ((color >> shift) & 0xff) as f32;
        (c * a + 255. * (1. - a)).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | 0xff
}

pub(crate) fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..8 {
        let x = spline(u, x1, x2) - t;
        let dx = spline_d(u, x1, x2);
        if dx.abs() < 1e-5 {
            break;
        }
        u = (u - x / dx).clamp(0., 1.);
    }
    spline(u, y1, y2)
}

fn spline(u: f32, a: f32, b: f32) -> f32 {
    let o = 1. - u;
    3. * o * o * u * a + 3. * o * u * u * b + u * u * u
}

fn spline_d(u: f32, a: f32, b: f32) -> f32 {
    let o = 1. - u;
    3. * o * o * a + 6. * o * u * (b - a) + 3. * u * u * (1. - b)
}

pub(crate) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn ease_in_out(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

pub(crate) fn ease_cubic(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t < 0.5 {
        4. * t * t * t
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}

pub(crate) fn fade_in(clock: f32, delay: f32, dur: f32) -> f32 {
    if clock <= delay {
        0.
    } else {
        ease_css(((clock - delay) / dur).min(1.))
    }
}

pub(crate) fn pixels(id: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for ch in id.chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for i in 0..64u32 {
        let n = (t >> (i % 26)) & 63;
        let mut cell = [false; 9];
        let mut on = 0u8;
        for row in 0..3u32 {
            let b = (n >> (row * 2)) & 1 == 1;
            let c = (n >> (row * 2 + 1)) & 1 == 1;
            cell[(row * 3) as usize] = b;
            cell[(row * 3 + 1) as usize] = c;
            cell[(row * 3 + 2) as usize] = b;
            on += u8::from(b) + u8::from(c) + u8::from(b);
        }
        if on >= 5 {
            return cell;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12345);
    }
    [true, false, true, false, true, false, true, false, true]
}

pub(crate) fn mark(
    id: &'static str,
    salt: &'static str,
    color: Hsla,
    busy: bool,
    big: bool,
) -> AnyElement {
    let (box_s, cell, gap) = if big { (16., 3., 1.5) } else { (11., 2.5, 1.) };
    let grid = cell * 3. + gap * 2.;
    let origin = (box_s - grid) / 2.;
    let bits = pixels(id);
    let mut root = div().relative().size(px(box_s));
    for i in 0..9 {
        let x = origin + (i % 3) as f32 * (cell + gap);
        let y = origin + (i / 3) as f32 * (cell + gap);
        let dot = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(cell))
            .rounded(px(0.75))
            .bg(color);
        let child = if busy {
            let delay = [0., 120., 240., 120., 240., 360., 240., 360., 480.][i];
            dot.with_animation(
                format!("amm-px-{salt}-{id}-{i}"),
                Animation::new(std::time::Duration::from_millis(1200)).repeat(),
                move |el, t| {
                    let local = (t - delay / 1200.).rem_euclid(1.);
                    let (u, a, b) = if local < 0.5 {
                        (local / 0.5, 1., 0.2)
                    } else {
                        ((local - 0.5) / 0.5, 0.2, 1.)
                    };
                    el.opacity(a + (b - a) * ease_in_out(u))
                },
            )
            .into_any_element()
        } else if bits[i] {
            dot.into_any_element()
        } else {
            dot.opacity(0.).into_any_element()
        };
        root = root.child(child);
    }
    root.into_any_element()
}

pub(crate) fn logo(kind: Logo) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint_logo(kind, bounds, window),
    )
    .w(px(11.))
    .h(px(11.))
    .into_any_element()
}

pub(crate) fn layout(stops: &[StopIn], lines: &[LineIn], track: f32) -> MapGeom {
    let min_c = stops.iter().map(|s| s.col).min().unwrap_or(0);
    let max_c = stops.iter().map(|s| s.col).max().unwrap_or(0);
    let min_r = stops.iter().map(|s| s.row).min().unwrap_or(0);
    let max_r = stops.iter().map(|s| s.row).max().unwrap_or(0);
    let span_c = max_c - min_c;
    let span_r = max_r - min_r;
    let pitch = if span_c == 0 {
        128.
    } else {
        76_f32.max(128_f32.min((track - 68.) / span_c as f32))
    };
    let width = 68. + span_c as f32 * pitch;
    let top = 22.
        + if stops.iter().any(|s| s.row == min_r && s.prefer == ABOVE) {
            30.
        } else {
            0.
        };
    let bot = 22.
        + if stops.iter().any(|s| s.row == max_r && (s.prefer == BELOW)) {
            30.
        } else {
            0.
        };
    let height = top + span_r as f32 * 88. + bot;
    let at = |col: i32, row: i32| Pt {
        x: (34. + (col - min_c) as f32 * pitch).round(),
        y: (top + (row - min_r) as f32 * 88.).round(),
    };
    let pos: Vec<Pt> = stops.iter().map(|s| at(s.col, s.row)).collect();
    let mut edges: Vec<((&str, &str), Vec<&str>)> = Vec::new();
    for line in lines {
        for i in 1..line.stops.len() {
            let k = pair(line.stops[i - 1], line.stops[i]);
            if let Some(slot) = edges.iter_mut().find(|e| e.0 == k) {
                if !slot.1.contains(&line.id) {
                    slot.1.push(line.id);
                }
            } else {
                edges.push((k, vec![line.id]));
            }
        }
    }
    let inter = |id: &str| lines.iter().filter(|line| line.stops.contains(&id)).count() > 1;
    let mut routes = Vec::new();
    for line in lines {
        let mut pts = vec![pos[index_of(stops, line.stops[0])]];
        let mut idx = vec![0usize];
        for i in 1..line.stops.len() {
            let prev = line.stops[i - 1];
            let next = line.stops[i];
            let (c, f) = pair(prev, next);
            let mode = if inter(f) {
                "last"
            } else if inter(c) {
                "first"
            } else {
                "middle"
            };
            let mut bend = elbow(pos[index_of(stops, c)], pos[index_of(stops, f)], mode);
            let group = edges
                .iter()
                .find(|e| e.0 == (c, f))
                .map(|e| e.1.as_slice())
                .unwrap_or(&[]);
            let slot = group.iter().position(|id| *id == line.id).unwrap_or(0) as f32;
            bend = offset(&bend, (slot - (group.len() as f32 - 1.) / 2.) * 3.5);
            if prev != c {
                bend.reverse();
            }
            if pts
                .last()
                .map(|p| p.x != bend[0].x || p.y != bend[0].y)
                .unwrap_or(true)
            {
                pts.push(bend[0]);
            }
            pts.extend_from_slice(&bend[1..]);
            idx.push(pts.len() - 1);
        }
        routes.push(Route { pts, idx });
    }
    let mut occ = vec![Vec::<i32>::new(); stops.len()];
    for (li, route) in routes.iter().enumerate() {
        for (n, sid) in lines[li].stops.iter().enumerate() {
            let si = index_of(stops, sid);
            let here = route.pts[route.idx[n]];
            for dir in [-1, 1] {
                let mut a = route.idx[n] as i32 + dir;
                while (a as usize) < route.pts.len()
                    && a >= 0
                    && dist(route.pts[a as usize], here) < 14.
                {
                    a += dir;
                }
                if a >= 0 && (a as usize) < route.pts.len() {
                    let o = route.pts[a as usize];
                    occ[si].push(octant(o.x - here.x, o.y - here.y));
                }
            }
        }
    }
    let dots: Vec<(f32, f32, f32, f32)> =
        pos.iter().map(|p| (p.x - 6., p.y - 6., 12., 12.)).collect();
    let mut taken = Vec::new();
    let mut places = Vec::new();
    for (ti, stop) in stops.iter().enumerate() {
        let mut order = vec![stop.prefer];
        order.extend((0..8).filter(|side| *side != stop.prefer));
        let free = |side: u8| {
            SIDES[side as usize]
                .iter()
                .all(|oct| !occ[ti].contains(oct))
        };
        let clear = |side: u8| {
            let r = label_box(pos[ti], stop.label, side);
            !taken.iter().any(|b| boxes(*b, r))
                && dots
                    .iter()
                    .enumerate()
                    .all(|(n, d)| n == ti || !inside(r, *d))
        };
        let side = order
            .iter()
            .copied()
            .find(|side| free(*side) && clear(*side))
            .or_else(|| order.iter().copied().find(|side| free(*side)))
            .unwrap_or(stop.prefer);
        let (lx, ly, lw, _) = label_box(pos[ti], stop.label, side);
        taken.push((lx, ly, lw, 16.));
        let mut through = Vec::new();
        for (li, line) in lines.iter().enumerate() {
            if line.stops.contains(&stop.id) {
                through.push(li);
            }
        }
        places.push(Place {
            id: stop.id,
            x: pos[ti].x,
            y: pos[ti].y,
            lx,
            ly,
            lw,
            lines: through,
        });
    }
    MapGeom {
        width,
        height,
        places,
        routes,
        keep: pos,
    }
}

fn index_of(stops: &[StopIn], id: &str) -> usize {
    stops.iter().position(|s| s.id == id).unwrap_or(0)
}

fn pair<'a>(a: &'a str, b: &'a str) -> (&'a str, &'a str) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

fn dist(a: Pt, b: Pt) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn octant(dx: f32, dy: f32) -> i32 {
    ((dy.atan2(dx) / (PI / 4.)).round() as i32).rem_euclid(8)
}

fn label_box(p: Pt, label: &str, side: u8) -> (f32, f32, f32, f32) {
    let w = (label.len() as f32 * 6.6 + 6.).min(126.);
    let (x, y) = match side {
        ABOVE => (p.x - w / 2., p.y - 28.),
        2 => (p.x + 14., p.y - 8.),
        3 => (p.x - 14. - w, p.y - 8.),
        4 => (p.x + 6., p.y + 8.),
        5 => (p.x - 6. - w, p.y + 8.),
        6 => (p.x + 6., p.y - 24.),
        7 => (p.x - 6. - w, p.y - 24.),
        _ => (p.x - w / 2., p.y + 12.),
    };
    (x, y, w, 16.)
}

fn boxes(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.0 < b.0 + b.2 + 4. && b.0 < a.0 + a.2 + 4. && a.1 < b.1 + b.3 + 2. && b.1 < a.1 + a.3 + 2.
}

fn inside(r: (f32, f32, f32, f32), d: (f32, f32, f32, f32)) -> bool {
    r.0 < d.0 + d.2 && d.0 < r.0 + r.2 && r.1 < d.1 + d.3 && d.1 < r.1 + r.3
}

fn elbow(start: Pt, end: Pt, mode: &str) -> Vec<Pt> {
    let (dx, dy) = (end.x - start.x, end.y - start.y);
    if dy.abs() < 0.5 || dx.abs() < 0.5 || (dx.abs() - dy.abs()).abs() < 24. {
        return vec![start, end];
    }
    let leg = dx.abs().min(dy.abs());
    let sx = if dx > 0. { 1. } else { -1. };
    if dx.abs() >= dy.abs() && mode == "first" {
        return vec![
            start,
            Pt {
                x: start.x + sx * leg,
                y: end.y,
            },
            end,
        ];
    }
    if dx.abs() >= dy.abs() && mode == "last" {
        return vec![
            start,
            Pt {
                x: end.x - sx * leg,
                y: start.y,
            },
            end,
        ];
    }
    if dx.abs() >= dy.abs() {
        let mid = (start.x + end.x) / 2.;
        return vec![
            start,
            Pt {
                x: mid - sx * leg / 2.,
                y: start.y,
            },
            Pt {
                x: mid + sx * leg / 2.,
                y: end.y,
            },
            end,
        ];
    }
    let sy = if dy > 0. { 1. } else { -1. };
    let mid = (start.y + end.y) / 2.;
    vec![
        start,
        Pt {
            x: start.x,
            y: mid - sy * leg / 2.,
        },
        Pt {
            x: end.x,
            y: mid + sy * leg / 2.,
        },
        end,
    ]
}

fn offset(pts: &[Pt], by: f32) -> Vec<Pt> {
    if by == 0. || pts.len() < 2 {
        return pts.to_vec();
    }
    let norm = |a: Pt, b: Pt| {
        let n = dist(a, b).max(1.);
        Pt {
            x: -(b.y - a.y) / n,
            y: (b.x - a.x) / n,
        }
    };
    pts.iter()
        .enumerate()
        .map(|(i, p)| {
            let prev = if i > 0 {
                Some(norm(pts[i - 1], *p))
            } else {
                None
            };
            let next = if i + 1 < pts.len() {
                Some(norm(*p, pts[i + 1]))
            } else {
                None
            };
            let Some((a, b)) = prev.zip(next) else {
                let n = prev.or(next).unwrap_or(Pt { x: 0., y: 0. });
                return Pt {
                    x: p.x + n.x * by,
                    y: p.y + n.y * by,
                };
            };
            let sum = Pt {
                x: a.x + b.x,
                y: a.y + b.y,
            };
            let mag = dist(sum, Pt { x: 0., y: 0. }).max(1.);
            let denom = (sum.x / mag) * a.x + (sum.y / mag) * a.y;
            let scale = by / if denom == 0. { 1. } else { denom };
            Pt {
                x: p.x + sum.x / mag * scale,
                y: p.y + sum.y / mag * scale,
            }
        })
        .collect()
}

fn smooth(pts: &[Pt], keep: &[Pt]) -> Curve {
    let mut raw = Vec::new();
    for p in pts {
        if raw
            .last()
            .map(|q: &Pt| q.x != p.x || q.y != p.y)
            .unwrap_or(true)
        {
            raw.push(*p);
        }
    }
    if raw.is_empty() {
        return Curve {
            start: Pt { x: 0., y: 0. },
            segs: Vec::new(),
        };
    }
    let start = raw[0];
    if raw.len() == 1 {
        return Curve {
            start,
            segs: Vec::new(),
        };
    }
    let mut segs = Vec::new();
    let mut pen = start;
    for i in 1..raw.len() - 1 {
        let (a, s, c) = (raw[i - 1], raw[i], raw[i + 1]);
        let d1 = dist(a, s);
        let d2 = dist(s, c);
        let cross = (s.x - a.x) * (c.y - s.y) - (s.y - a.y) * (c.x - s.x);
        let kept = keep.iter().any(|k| dist(*k, s) < 0.2);
        if cross.abs() < 0.01 || d1 == 0. || d2 == 0. || kept {
            if s.x != pen.x || s.y != pen.y {
                segs.push(Seg::Line(s));
                pen = s;
            }
            continue;
        }
        let m = 10_f32.min(d1 / 2.).min(d2 / 2.);
        let p1 = Pt {
            x: s.x - (s.x - a.x) / d1 * m,
            y: s.y - (s.y - a.y) / d1 * m,
        };
        let p2 = Pt {
            x: s.x + (c.x - s.x) / d2 * m,
            y: s.y + (c.y - s.y) / d2 * m,
        };
        if p1.x != pen.x || p1.y != pen.y {
            segs.push(Seg::Line(p1));
        }
        segs.push(Seg::Quad(s, p2));
        pen = p2;
    }
    let last = *raw.last().unwrap();
    if last.x != pen.x || last.y != pen.y {
        segs.push(Seg::Line(last));
    }
    Curve { start, segs }
}

fn quad(a: Pt, c: Pt, b: Pt, t: f32) -> Pt {
    let u = 1. - t;
    Pt {
        x: u * u * a.x + 2. * u * t * c.x + t * t * b.x,
        y: u * u * a.y + 2. * u * t * c.y + t * t * b.y,
    }
}

fn seg_end(seg: Seg) -> Pt {
    match seg {
        Seg::Line(b) | Seg::Quad(_, b) => b,
    }
}

fn seg_len(a: Pt, seg: Seg) -> f32 {
    match seg {
        Seg::Line(b) => dist(a, b),
        Seg::Quad(c, b) => {
            let mut len = 0.;
            let mut p = a;
            for i in 1..=8 {
                let q = quad(a, c, b, i as f32 / 8.);
                len += dist(p, q);
                p = q;
            }
            len
        }
    }
}

fn curve_len(curve: &Curve) -> f32 {
    let mut len = 0.;
    let mut p = curve.start;
    for seg in &curve.segs {
        len += seg_len(p, *seg);
        p = seg_end(*seg);
    }
    len
}

fn point_at(curve: &Curve, dist_along: f32) -> Pt {
    let mut left = dist_along.max(0.);
    let mut p = curve.start;
    for (i, seg) in curve.segs.iter().enumerate() {
        let len = seg_len(p, *seg);
        if left <= len || i + 1 == curve.segs.len() {
            return point_on(p, *seg, left.min(len));
        }
        left -= len;
        p = seg_end(*seg);
    }
    p
}

fn point_on(a: Pt, seg: Seg, along: f32) -> Pt {
    let len = seg_len(a, seg).max(0.001);
    match seg {
        Seg::Line(b) => {
            let t = (along / len).clamp(0., 1.);
            Pt {
                x: a.x + (b.x - a.x) * t,
                y: a.y + (b.y - a.y) * t,
            }
        }
        Seg::Quad(c, b) => {
            let mut lo = 0.;
            let mut hi = 1.;
            for _ in 0..10 {
                let mid = (lo + hi) / 2.;
                let mut walked = 0.;
                let mut p = a;
                for i in 1..=8 {
                    let q = quad(a, c, b, mid * i as f32 / 8.);
                    walked += dist(p, q);
                    p = q;
                }
                if walked < along {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            quad(a, c, b, (lo + hi) / 2.)
        }
    }
}

fn slice_curve(route: &Route, from: usize, to: usize, keep: &[Pt]) -> Curve {
    let (a, b) = (route.idx[from], route.idx[to]);
    let (a, b) = if a <= b { (a, b) } else { (b, a) };
    smooth(&route.pts[a..=b], keep)
}

fn until_curve(route: &Route, station: usize, keep: &[Pt]) -> Curve {
    smooth(&route.pts[..=route.idx[station]], keep)
}

pub(crate) fn parked(geom: &MapGeom, line: usize, station: usize) -> Pt {
    let route = &geom.routes[line];
    route.pts[route.idx[station]]
}

pub(crate) fn riding(geom: &MapGeom, line: usize, from: usize, to: usize, ms: f32) -> Pt {
    let curve = slice_curve(&geom.routes[line], from, to, &geom.keep);
    point_at(&curve, curve_len(&curve) * ease_cubic(ms / 1100.))
}

pub(crate) fn paint_map(
    bounds: Bounds<Pixels>,
    geom: &MapGeom,
    frame: &FramePaint,
    window: &mut Window,
) {
    let origin = bounds.origin;
    for (i, route) in geom.routes.iter().enumerate() {
        let intro = fade_in(frame.clock, 80. + i as f32 * 90., 500.);
        let dim = if frame.focus && !frame.lit_line[i] {
            0.25
        } else {
            1.
        };
        let fade = intro * dim;
        let color = hue(PALETTE[i]);
        let full = smooth(&route.pts, &geom.keep);
        paint_curve(window, origin, &full, color.opacity(0.24 * fade), None);
        let end = frame.solid[i] as usize;
        if end > 0 {
            let solid = until_curve(route, end.min(route.idx.len() - 1), &geom.keep);
            if !solid.segs.is_empty() {
                paint_curve(window, origin, &solid, color.opacity(fade), None);
            }
        }
        if let Some(glide) = frame.glide[i] {
            let grow = slice_curve(route, glide.from as usize, glide.to as usize, &geom.keep);
            let len = curve_len(&grow);
            let shown = ease_in_out((glide.ms / 1100.).clamp(0., 1.)) * len;
            if shown > 0.4 {
                paint_curve(window, origin, &grow, color.opacity(fade), Some(shown));
            }
            paint_light(window, origin, &grow, glide.ms, fade);
        }
    }
    for (i, place) in geom.places.iter().enumerate() {
        if frame.kind[i] == WAIT {
            continue;
        }
        let intro = fade_in(frame.clock, 300., 400.);
        let dim = if frame.focus && !frame.lit_stop[i] {
            0.35
        } else {
            1.
        };
        let scale = if frame.lit_stop[i] || frame.open_stop[i] {
            1.15
        } else {
            1.
        };
        let color = if place.lines.len() == 1 {
            PALETTE[place.lines[0]]
        } else {
            HUB
        };
        let (fill, width, stroke) = match frame.kind[i] {
            WAIT => (mix(WARN, BOX, 0.18), 2., WARN),
            FAIL => (mix(BAD, BOX, 0.14), 2., BAD),
            AHEAD if place.lines.len() > 1 => (BOX, 2., mix(HUB, CARD, 0.40)),
            AHEAD => (BOX, 2., mix(color, CARD, 0.30)),
            _ => (BOX, 2., color),
        };
        ring(
            window,
            origin,
            Pt {
                x: place.x,
                y: place.y,
            },
            5. * scale,
            width * scale,
            hue(fill).opacity(intro * dim),
            hue(stroke).opacity(intro * dim),
        );
    }
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let ca = ((a >> shift) & 0xff) as f32;
        let cb = ((b >> shift) & 0xff) as f32;
        (ca * t + cb * (1. - t)).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn pen(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if round {
        if let PathStyle::Stroke(opt) = &mut path.style {
            opt.line_cap = LineCap::Round;
            opt.line_join = LineJoin::Round;
        }
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint_curve(
    window: &mut Window,
    origin: Point<Pixels>,
    curve: &Curve,
    color: Hsla,
    shown: Option<f32>,
) {
    if curve.segs.is_empty() {
        return;
    }
    let len = curve_len(curve).max(1.);
    let mut path = pen(2.25, true);
    if let Some(shown) = shown {
        let shown = shown.clamp(0.4, len);
        path = path.dash_array(&[px(shown), px(len + 8.)]);
    }
    let at = |p: Pt| point(origin.x + px(p.x), origin.y + px(p.y));
    path.move_to(at(curve.start));
    let mut cur = curve.start;
    for seg in &curve.segs {
        match *seg {
            Seg::Line(b) => path.line_to(at(b)),
            Seg::Quad(ctrl, b) => {
                let c1 = Pt {
                    x: cur.x + (ctrl.x - cur.x) * (2. / 3.),
                    y: cur.y + (ctrl.y - cur.y) * (2. / 3.),
                };
                let c2 = Pt {
                    x: b.x + (ctrl.x - b.x) * (2. / 3.),
                    y: b.y + (ctrl.y - b.y) * (2. / 3.),
                };
                path.cubic_bezier_to(at(b), at(c1), at(c2));
            }
        }
        cur = seg_end(*seg);
    }
    paint(path, color, window);
}

fn paint_light(window: &mut Window, origin: Point<Pixels>, curve: &Curve, ms: f32, fade: f32) {
    let len = curve_len(curve);
    if len < 1. || fade < 0.01 {
        return;
    }
    let head = (len + 64.) * bez((ms / 1300.).clamp(0., 1.), 0.45, 0., 0.3, 1.);
    let color = hue(0xffffffff).opacity(0.28 * fade);
    for tail in [8., 16., 24., 32., 40., 48., 56., 64.] {
        let a = (head - tail).max(0.);
        let b = head.min(len);
        if b - a < 1. {
            continue;
        }
        let mut path = pen(2.25, false);
        let steps = ((b - a) / 4.).ceil().max(1.) as i32;
        for i in 0..=steps {
            let p = point_at(curve, a + (b - a) * i as f32 / steps as f32);
            let q = point(origin.x + px(p.x), origin.y + px(p.y));
            if i == 0 {
                path.move_to(q);
            } else {
                path.line_to(q);
            }
        }
        paint(path, color, window);
    }
}

fn ring(
    window: &mut Window,
    origin: Point<Pixels>,
    c: Pt,
    r: f32,
    stroke: f32,
    fill: Hsla,
    color: Hsla,
) {
    let mut body = PathBuilder::fill();
    circle(&mut body, origin, c, r);
    paint(body, fill, window);
    let mut edge = pen(stroke, true);
    circle(&mut edge, origin, c, r);
    paint(edge, color, window);
}

fn circle(path: &mut PathBuilder, origin: Point<Pixels>, c: Pt, r: f32) {
    let k = r * 0.552_284_8;
    let at = |x: f32, y: f32| point(origin.x + px(c.x + x), origin.y + px(c.y + y));
    path.move_to(at(r, 0.));
    path.cubic_bezier_to(at(0., r), at(r, k), at(k, r));
    path.cubic_bezier_to(at(-r, 0.), at(-k, r), at(-r, k));
    path.cubic_bezier_to(at(0., -r), at(-r, -k), at(-k, -r));
    path.cubic_bezier_to(at(r, 0.), at(k, -r), at(r, -k));
    path.close();
}

fn paint_logo(kind: Logo, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let disc = |cx: f32, cy: f32, r: f32, color: u32, window: &mut Window| {
        let mut fill = PathBuilder::fill();
        circle(
            &mut fill,
            bounds.origin,
            Pt {
                x: cx * s,
                y: cy * s,
            },
            r * s,
        );
        paint(fill, hue(color), window);
    };
    match kind {
        Logo::Claude => {
            let mut path = PathBuilder::fill();
            path.move_to(at(12., 2.));
            path.cubic_bezier_to(at(18., 8.), at(16., 3.), at(18., 5.));
            path.cubic_bezier_to(at(22., 14.), at(20., 10.), at(22., 12.));
            path.cubic_bezier_to(at(12., 22.), at(20., 18.), at(16., 22.));
            path.cubic_bezier_to(at(2., 14.), at(8., 22.), at(4., 18.));
            path.cubic_bezier_to(at(6., 8.), at(2., 12.), at(4., 10.));
            path.cubic_bezier_to(at(12., 2.), at(8., 5.), at(8., 3.));
            path.close();
            paint(path, hue(0xd97757ff), window);
        }
        Logo::OpenAi => {
            for i in 0..6 {
                let a = i as f32 * PI / 3. - PI / 2.;
                disc(
                    12. + 4.2 * a.cos(),
                    12. + 4.2 * a.sin(),
                    3.1,
                    0x111111ff,
                    window,
                );
            }
        }
        Logo::Gemini => {
            let mut star = PathBuilder::fill();
            star.move_to(at(12., 1.5));
            for (x, y) in [
                (14.2, 9.6),
                (22.5, 12.),
                (14.2, 14.4),
                (12., 22.5),
                (9.8, 14.4),
                (1.5, 12.),
                (9.8, 9.6),
            ] {
                star.line_to(at(x, y));
            }
            star.close();
            paint(star, hue(0x1c69ffff), window);
            let mut spark = PathBuilder::fill();
            spark.move_to(at(16., 4.));
            spark.line_to(at(17., 7.));
            spark.line_to(at(20., 8.));
            spark.line_to(at(17., 9.));
            spark.line_to(at(16., 12.));
            spark.line_to(at(15., 9.));
            spark.line_to(at(12., 8.));
            spark.line_to(at(15., 7.));
            spark.close();
            paint(spark, hue(0xb04dffff), window);
        }
        Logo::Notion => {
            let mut path = pen(2.2 * s, true);
            path.move_to(at(7., 4.));
            path.line_to(at(7., 20.));
            path.move_to(at(17., 4.));
            path.line_to(at(17., 20.));
            path.move_to(at(7., 4.));
            path.line_to(at(17., 20.));
            paint(path, hue(0x111111ff), window);
        }
        Logo::GitHub => {
            disc(12., 13.2, 7.4, 0x181717ff, window);
            disc(8.4, 7.4, 2.3, 0x181717ff, window);
            disc(15.6, 7.4, 2.3, 0x181717ff, window);
        }
        Logo::Slack => {
            for (x, y, w, h, color) in [
                (7.5, 2.5, 4., 9.5, 0x36c5f0ff),
                (12., 7.5, 9.5, 4., 0x2eb67dff),
                (7.5, 12., 4., 9.5, 0xe01e5aff),
                (2.5, 7.5, 9.5, 4., 0xecb22eff),
            ] {
                let mut blob = PathBuilder::fill();
                blob.move_to(at(x + 2., y));
                blob.line_to(at(x + w - 2., y));
                blob.cubic_bezier_to(at(x + w, y + 2.), at(x + w - 0.4, y), at(x + w, y + 0.4));
                blob.line_to(at(x + w, y + h - 2.));
                blob.cubic_bezier_to(
                    at(x + w - 2., y + h),
                    at(x + w, y + h - 0.4),
                    at(x + w - 0.4, y + h),
                );
                blob.line_to(at(x + 2., y + h));
                blob.cubic_bezier_to(at(x, y + h - 2.), at(x + 0.4, y + h), at(x, y + h - 0.4));
                blob.line_to(at(x, y + 2.));
                blob.cubic_bezier_to(at(x + 2., y), at(x, y + 0.4), at(x + 0.4, y));
                blob.close();
                paint(blob, hue(color), window);
            }
        }
        Logo::Linear => {
            disc(12., 12., 9., 0x5e6ad2ff, window);
            let mut cut = pen(2.4 * s, true);
            cut.move_to(at(7., 15.));
            cut.line_to(at(17., 8.));
            paint(cut, hue(0xffffffff), window);
        }
        Logo::Vercel => {
            let mut path = PathBuilder::fill();
            path.move_to(at(12., 3.));
            path.line_to(at(22., 21.));
            path.line_to(at(2., 21.));
            path.close();
            paint(path, hue(0x111111ff), window);
        }
    }
}
