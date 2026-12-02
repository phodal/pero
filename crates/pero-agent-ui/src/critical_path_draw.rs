//! Canvas, marks, and logos for the Critical Path preview.
//!
//! Arrow geometry follows the affectUI demo. Bar fills are painted here; labels,
//! the end line, and the edited dot are divs so text and the pop can sit above.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

#[path = "review_center_mark.rs"]
mod review_marks;

pub(crate) const N: usize = 18;
pub(crate) const LANES_N: usize = 9;
pub(crate) const CARD_W: f32 = 880.;
pub(crate) const LAB: f32 = 168.;
pub(crate) const PLOT_X: f32 = LAB + 12.;
pub(crate) const PLOT_W: f32 = CARD_W - PLOT_X - 18.;
pub(crate) const AXIS: f32 = 28.;
pub(crate) const LANE_H: f32 = 36.;
pub(crate) const BAR_H: f32 = 22.;
pub(crate) const FOOT: f32 = 36.;
pub(crate) const BODY: f32 = AXIS + LANES_N as f32 * LANE_H + FOOT;
const CORNER: f32 = 6.;

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) struct Anchor {
    pub l: f32,
    pub r: f32,
    pub y: f32,
    pub lane: i32,
    pub deps: &'static [u8],
}

pub(crate) struct Edge {
    pub pts: Vec<(f32, f32)>,
    pub head: [(f32, f32); 3],
    pub critical: bool,
    pub dim: bool,
}

pub(crate) struct Dot {
    pub x: f32,
    pub y: f32,
    pub hot: bool,
    pub dim: bool,
}

pub(crate) struct Bar {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub fill: Hsla,
    pub edge: Hsla,
    pub stroke: f32,
}

pub(crate) struct Plot {
    pub ticks: Vec<(f32, bool)>,
    pub ghost: Option<(f32, f32)>,
    pub edges: Vec<Edge>,
    pub bars: Vec<Bar>,
    pub dots: Vec<Dot>,
    pub radius: f32,
    pub lines: f32,
    pub grid: Hsla,
    pub zero: Hsla,
    pub ghost_ink: Hsla,
    pub arrow: Hsla,
    pub arrow_hot: Hsla,
    pub card: Hsla,
}

pub(crate) fn connect(
    nodes: &[Anchor],
    kept: &[u32],
    chain: &[usize],
    selected: Option<usize>,
    dim: &[bool],
) -> (Vec<Edge>, Vec<Dot>) {
    let n = nodes.len();
    let mut crit_from = vec![false; n];
    let mut show_from = vec![false; n];
    let mut edges = Vec::new();
    for to in 0..n {
        for &from_u in nodes[to].deps {
            let from = from_u as usize;
            if from == to || from >= n {
                continue;
            }
            let x0 = nodes[from].r.round() + 0.5;
            let x1 = nodes[to].l.round() - 0.5;
            let y0 = nodes[from].y;
            let y1 = nodes[to].y;
            let same = (y0 - y1).abs() < 0.5;
            let critical = chain.windows(2).any(|pair| pair[0] == from && pair[1] == to);
            if critical {
                crit_from[from] = true;
            }
            let hidden = (kept[to] & (1u32 << from)) == 0 || (same && x1 - x0 < 14.);
            if hidden {
                continue;
            }
            show_from[from] = true;
            let head = [(x1 - 7., y1 - 4.), (x1, y1), (x1 - 7., y1 + 4.)];
            let room = (x1 - 7.) - (x0 + 3.);
            let (pts, head) = if same {
                (vec![(x0, y0), (x1 - 6., y1)], head)
            } else if room >= 4. {
                let elbow = bend(from, to, x0, x1, nodes);
                (vec![(x0, y0), (elbow, y0), (elbow, y1), (x1 - 6., y1)], head)
            } else {
                let dir = if y1 > y0 { 1. } else { -1. };
                let span_w = nodes[to].r - nodes[to].l;
                let nx = (x0 + 9.).max((x1 + 8.).min(x1 + span_w / 2.)).round() + 0.5;
                let tip = y1 - dir * (BAR_H / 2. + 0.5);
                (
                    vec![(x0, y0), (nx, y0), (nx, tip - dir * 6.)],
                    [(nx - 4., tip - dir * 7.), (nx, tip), (nx + 4., tip - dir * 7.)],
                )
            };
            edges.push(Edge {
                pts,
                head,
                critical,
                dim: selected.is_some_and(|sel| from != sel && to != sel),
            });
        }
    }
    let mut dots = Vec::new();
    for i in 0..n {
        if !show_from[i] {
            continue;
        }
        dots.push(Dot {
            x: nodes[i].r.round() + 0.5,
            y: nodes[i].y,
            hot: crit_from[i],
            dim: dim.get(i).copied().unwrap_or(false),
        });
    }
    (edges, dots)
}

fn bend(from: usize, to: usize, x0: f32, x1: f32, nodes: &[Anchor]) -> f32 {
    let room = (x1 - 7.) - (x0 + 3.);
    let s = CORNER.min(room / 2.);
    let m = x0 + 3. + s;
    let h = x1 - 7. - s;
    let mut ahead = f32::INFINITY;
    let mut behind = f32::NEG_INFINITY;
    for (i, node) in nodes.iter().enumerate() {
        if i != from && node.lane == nodes[from].lane && node.l >= x0 - 1. {
            ahead = ahead.min(node.l);
        }
        if i != to && node.lane == nodes[to].lane && node.r <= x1 + 1. {
            behind = behind.max(node.r);
        }
    }
    let g = m.max(behind + 2.);
    if g <= h.min(ahead - 2.) { g.round() + 0.5 } else { m.round() + 0.5 }
}

pub(crate) fn layer(origin: Rc<Cell<(f32, f32)>>, plot: Plot) -> AnyElement {
    canvas(
        move |bounds, _, _| origin.set((f32::from(bounds.origin.x), f32::from(bounds.origin.y))),
        move |bounds, _, window, _| paint_plot(bounds, &plot, window),
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn paint_plot(bounds: Bounds<Pixels>, plot: &Plot, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let y0 = oy + AXIS;
    let y1 = oy + AXIS + LANES_N as f32 * LANE_H;
    for &(x, zero) in &plot.ticks {
        vline(ox + x, y0, y1, 0.5, if zero { plot.zero } else { plot.grid }, window);
    }
    if let Some((x, op)) = plot.ghost {
        if op > 0.01 {
            let color = plot.ghost_ink.opacity(op);
            let mut y = oy + 24.;
            let end = oy + 24. + LANES_N as f32 * LANE_H + 10.;
            while y < end {
                vline(ox + x, y, (y + 3.).min(end), 1., color, window);
                y += 6.;
            }
        }
    }
    let fade = plot.lines;
    for edge in &plot.edges {
        let mut color = if edge.critical { plot.arrow_hot } else { plot.arrow };
        color = color.opacity(if edge.dim { fade * 0.25 } else { fade });
        stroke_round(ox, oy, &edge.pts, !edge.critical, color, window);
        fill_tri(ox, oy, edge.head, color, window);
    }
    for bar in &plot.bars {
        if bar.w < 0.4 {
            continue;
        }
        let x = ox + bar.x;
        let y = oy + bar.y;
        fill_round(x, y, bar.w, BAR_H, plot.radius, plot.card, window);
        fill_round(x, y, bar.w, BAR_H, plot.radius, bar.fill, window);
        stroke_inset(x, y, bar.w, BAR_H, plot.radius, bar.stroke, bar.edge, window);
    }
    for dot in &plot.dots {
        let a = if dot.dim { fade * 0.25 } else { fade };
        let stroke = if dot.hot { plot.arrow_hot } else { plot.arrow };
        disc(ox + dot.x, oy + dot.y, 3.25, plot.card.opacity(a), window);
        ring(ox + dot.x, oy + dot.y, 3.25, stroke.opacity(a), window);
    }
}

pub(crate) fn pixel(id: &str, color: Hsla) -> AnyElement {
    let bits = mark_bits(id);
    let mut grid = div().relative().size(px(16.)).flex_none();
    for i in 0..9 {
        if bits[i] == 0 {
            continue;
        }
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        grid = grid.child(
            div()
                .absolute()
                .left(px(2. + col * 4.5))
                .top(px(2. + row * 4.5))
                .size(px(3.))
                .rounded(px(0.75))
                .bg(color),
        );
    }
    grid.into_any_element()
}

fn mark_bits(id: &str) -> [u8; 9] {
    let mut t: u32 = 0;
    for byte in id.bytes() {
        t = t.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    for step in 0..64u32 {
        let n = (t >> (step % 26)) & 63;
        let mut bits = [0u8; 9];
        let mut on = 0u8;
        for row in 0..3u32 {
            let left = ((n >> (row * 2)) & 1) as u8;
            let mid = ((n >> (row * 2 + 1)) & 1) as u8;
            let at = row as usize * 3;
            bits[at] = left;
            bits[at + 1] = mid;
            bits[at + 2] = left;
            on += left + mid + left;
        }
        if on >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [1, 0, 1, 0, 1, 0, 1, 0, 1]
}

pub(crate) fn lane_logo(index: u8, size: f32, ink: Hsla) -> AnyElement {
    use review_marks::{self as review, Logo};
    match index {
        0 | 2 | 7 | 8 => review::logo(Logo::Claude, size, ink),
        1 | 6 => review::logo(Logo::Gemini, size, ink),
        _ => review::logo(Logo::OpenAi, size, ink),
    }
}

pub(crate) fn span_logo(index: usize, ink: u32) -> Option<AnyElement> {
    use super::reasoning_summary_mark::{self as reason, Logo as Mark};
    use review_marks::{self as review, Logo as Brand};
    Some(match index {
        1 => reason::logo(Mark::Linear, 12., ink),
        2 | 16 => reason::logo(Mark::GitHub, 12., ink),
        3 | 10 => reason::logo(Mark::Notion, 12., ink),
        6 | 7 | 8 | 9 => terminal(12.),
        14 => globe(12.),
        17 => review::logo(Brand::Slack, 12., hue(0xffffffff)),
        _ => return None,
    })
}

pub(crate) fn reset_icon(color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.;
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut pen = PathBuilder::stroke(px(1.8 * s));
            if let PathStyle::Stroke(ref mut opt) = pen.style {
                opt.line_cap = LineCap::Round;
                opt.line_join = LineJoin::Round;
            }
            pen.move_to(at(4.5, 12.));
            pen.arc_to(point(px(7.5 * s), px(7.5 * s)), px(0.), true, false, at(6.7, 6.7));
            pen.move_to(at(4.5, 4.5));
            pen.line_to(at(4.5, 8.5));
            pen.line_to(at(8.5, 8.5));
            paint(pen, color, window);
        },
    )
    .size(px(14.))
    .flex_none()
    .into_any_element()
}

fn terminal(size: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.;
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            fill_round(ox + 2.5 * s, oy + 4. * s, 19. * s, 16. * s, 3.5 * s, hue(0x1d1d1fff), window);
            let mut pen = PathBuilder::stroke(px(1.8 * s));
            if let PathStyle::Stroke(ref mut opt) = pen.style {
                opt.line_cap = LineCap::Round;
                opt.line_join = LineJoin::Round;
            }
            pen.move_to(at(7., 9.5));
            pen.line_to(at(10., 12.));
            pen.line_to(at(7., 14.5));
            pen.move_to(at(12.5, 15.));
            pen.line_to(at(17., 15.));
            paint(pen, hue(0xffffffff), window);
        },
    )
    .size(px(size))
    .flex_none()
    .into_any_element()
}

fn globe(size: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.;
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let color = hue(0x0a84ffff);
            let mut pen = PathBuilder::stroke(px(1.8 * s));
            if let PathStyle::Stroke(ref mut opt) = pen.style {
                opt.line_cap = LineCap::Round;
                opt.line_join = LineJoin::Round;
            }
            circle(&mut pen, ox + 12. * s, oy + 12. * s, 9. * s);
            pen.move_to(at(3.5, 12.));
            pen.line_to(at(20.5, 12.));
            pen.move_to(at(12., 3.));
            pen.cubic_bezier_to(at(8.5, 12.), at(9.6, 5.6), at(8.5, 8.6));
            pen.cubic_bezier_to(at(12., 21.), at(8.5, 15.4), at(9.6, 18.4));
            pen.cubic_bezier_to(at(15.5, 12.), at(14.4, 18.4), at(15.5, 15.4));
            pen.cubic_bezier_to(at(12., 3.), at(15.5, 8.6), at(14.4, 5.6));
            pen.close();
            paint(pen, color, window);
        },
    )
    .size(px(size))
    .flex_none()
    .into_any_element()
}

fn vline(x: f32, y0: f32, y1: f32, width: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(point(px(x), px(y0)));
    path.line_to(point(px(x), px(y1)));
    paint(path, color, window);
}

fn fill_round(x: f32, y: f32, w: f32, h: f32, r: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    round_rect(&mut path, x, y, w, h, r);
    paint(path, color, window);
}

fn stroke_inset(x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, color: Hsla, window: &mut Window) {
    let i = width * 0.5;
    if w <= width + 0.5 || h <= width + 0.5 {
        return;
    }
    let mut path = PathBuilder::stroke(px(width));
    round_rect(&mut path, x + i, y + i, w - width, h - width, (r - i).max(0.));
    paint(path, color, window);
}

fn stroke_round(ox: f32, oy: f32, pts: &[(f32, f32)], dashed: bool, color: Hsla, window: &mut Window) {
    let pts = simplify(pts);
    if pts.len() < 2 {
        return;
    }
    let mut path = PathBuilder::stroke(px(1.5));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    if dashed {
        path = path.dash_array(&[px(3.), px(4.)]);
    }
    let at = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    path.move_to(at(pts[0].0, pts[0].1));
    if pts.len() == 2 {
        path.line_to(at(pts[1].0, pts[1].1));
    } else {
        for i in 1..pts.len() - 1 {
            let (ax, ay) = pts[i - 1];
            let (bx, by) = pts[i];
            let (cx, cy) = pts[i + 1];
            let d1 = (bx - ax).hypot(by - ay).max(0.001);
            let d2 = (cx - bx).hypot(cy - by).max(0.001);
            let rad = CORNER
                .min(if i == 1 { d1 } else { d1 / 2. })
                .min(if i + 1 == pts.len() - 1 { d2 } else { d2 / 2. })
                .max(0.);
            path.line_to(at(bx - (bx - ax) / d1 * rad, by - (by - ay) / d1 * rad));
            path.curve_to(at(bx + (cx - bx) / d2 * rad, by + (cy - by) / d2 * rad), at(bx, by));
        }
        let last = pts[pts.len() - 1];
        path.line_to(at(last.0, last.1));
    }
    paint(path, color, window);
}

fn simplify(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for &p in pts {
        if out.last().is_none_or(|prev: &(f32, f32)| (prev.0 - p.0).hypot(prev.1 - p.1) > 0.01) {
            out.push(p);
        }
    }
    out
}

fn fill_tri(ox: f32, oy: f32, head: [(f32, f32); 3], color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    path.move_to(point(px(ox + head[0].0), px(oy + head[0].1)));
    path.line_to(point(px(ox + head[1].0), px(oy + head[1].1)));
    path.line_to(point(px(ox + head[2].0), px(oy + head[2].1)));
    path.close();
    paint(path, color, window);
}

fn disc(x: f32, y: f32, r: f32, fill: Hsla, window: &mut Window) {
    let mut body = PathBuilder::fill();
    circle(&mut body, x, y, r);
    paint(body, fill, window);
}

fn ring(x: f32, y: f32, r: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::stroke(px(1.5));
    circle(&mut path, x, y, r);
    paint(path, color, window);
}

fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
    let k = r * 0.552_284_8;
    let at = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}

fn round_rect(path: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.);
    let k = r * 0.552_284_8;
    let at = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(at(x + r, y));
    path.line_to(at(x + w - r, y));
    path.cubic_bezier_to(at(x + w, y + r), at(x + w - r + k, y), at(x + w, y + r - k));
    path.line_to(at(x + w, y + h - r));
    path.cubic_bezier_to(at(x + w - r, y + h), at(x + w, y + h - r + k), at(x + w - r + k, y + h));
    path.line_to(at(x + r, y + h));
    path.cubic_bezier_to(at(x, y + h - r), at(x + r - k, y + h), at(x, y + h - r + k));
    path.line_to(at(x, y + r));
    path.cubic_bezier_to(at(x + r, y), at(x, y + r - k), at(x + r - k, y));
    path.close();
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        let fill: Background = color.into();
        window.paint_path(path, fill);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind { Llm, Tool }

pub(crate) struct Span {
    pub name: &'static str,
    pub lane: u8,
    pub kind: Kind,
    pub start: f64,
    pub dur: f64,
    pub deps: &'static [u8],
    pub detail: &'static str,
}

pub(crate) struct Lane { pub id: &'static str, pub name: &'static str, pub model: &'static str }

pub(crate) const LANES: [Lane; LANES_N] = [
    Lane { id: "planner", name: "Planner", model: "Opus 5.5" },
    Lane { id: "researcher", name: "Researcher", model: "Gemini 3 Pro" },
    Lane { id: "coder", name: "Coder", model: "Sonnet 5" },
    Lane { id: "linter", name: "Linter", model: "GPT-5 nano" },
    Lane { id: "tests", name: "Test Runner", model: "GPT-5 mini" },
    Lane { id: "writer", name: "Writer", model: "GPT-5" },
    Lane { id: "translator", name: "Translator", model: "Gemini 3 Flash" },
    Lane { id: "shots", name: "Screenshot Bot", model: "Haiku 5" },
    Lane { id: "reviewer", name: "Reviewer", model: "Opus 5.5" },
];

pub(crate) const SPANS: [Span; N] = [
    Span { name: "plan", lane: 0, kind: Kind::Llm, start: 0., dur: 9_200., deps: &[], detail: "Split “Ship v2.4” into a code and a docs track" },
    Span { name: "read issue", lane: 0, kind: Kind::Tool, start: 10_000., dur: 4_600., deps: &[0], detail: "ENG-2481 · Retries ignore the budget" },
    Span { name: "search_code", lane: 1, kind: Kind::Tool, start: 12_400., dur: 11_400., deps: &[0], detail: "“retryBudget” in packages/router" },
    Span { name: "read docs", lane: 1, kind: Kind::Tool, start: 24_400., dur: 5_600., deps: &[0], detail: "Router docs · Retries" },
    Span { name: "write fix", lane: 2, kind: Kind::Llm, start: 27_000., dur: 34_500., deps: &[2, 1], detail: "router/retry.ts, router/budget.ts" },
    Span { name: "update types", lane: 2, kind: Kind::Llm, start: 62_100., dur: 6_000., deps: &[4], detail: "RetryBudget in the public types" },
    Span { name: "lint", lane: 3, kind: Kind::Tool, start: 64_700., dur: 4_200., deps: &[4], detail: "pnpm lint" },
    Span { name: "format", lane: 3, kind: Kind::Tool, start: 69_400., dur: 2_800., deps: &[6], detail: "pnpm format --check" },
    Span { name: "type check", lane: 4, kind: Kind::Tool, start: 64_900., dur: 6_400., deps: &[4], detail: "pnpm tsc --noEmit" },
    Span { name: "run tests", lane: 4, kind: Kind::Tool, start: 71_700., dur: 24_800., deps: &[4], detail: "pnpm test router – 412 tests" },
    Span { name: "fetch spec", lane: 5, kind: Kind::Tool, start: 12_200., dur: 6_800., deps: &[0], detail: "Release spec v2.4" },
    Span { name: "draft changelog", lane: 5, kind: Kind::Llm, start: 20_000., dur: 28_500., deps: &[10, 1], detail: "What changed in 2.4, for people who skim" },
    Span { name: "release notes", lane: 5, kind: Kind::Llm, start: 49_300., dur: 9_400., deps: &[11], detail: "The short version for the blog" },
    Span { name: "translate", lane: 6, kind: Kind::Llm, start: 51_700., dur: 22_000., deps: &[11], detail: "German, French and Japanese" },
    Span { name: "screenshots", lane: 7, kind: Kind::Tool, start: 76_900., dur: 21_200., deps: &[13, 4], detail: "6 screens of the new retry settings, in every language" },
    Span { name: "review", lane: 8, kind: Kind::Llm, start: 101_300., dur: 18_600., deps: &[9, 7, 14], detail: "Diff, test report and the changelog" },
    Span { name: "merge PR", lane: 8, kind: Kind::Tool, start: 120_400., dur: 3_200., deps: &[15], detail: "#1842 into main" },
    Span { name: "post release", lane: 8, kind: Kind::Tool, start: 124_100., dur: 2_100., deps: &[16], detail: "#releases" },
];

#[derive(Clone, Copy)]
pub(crate) struct Spot {
    pub l: f32, pub r: f32, pub y: f32, pub lane: i32,
    pub left: f32, pub top: f32, pub width: f32, pub grow: f32, pub end: f64,
}

pub(crate) struct Skin {
    pub clean: bool, pub card: Hsla, pub ink: Hsla, pub text: Hsla,
    pub muted: Hsla, pub faint: Hsla, pub line: Hsla,
}

pub(crate) fn x_of(ms: f64, scale: f64) -> f32 {
    (ms / scale * f64::from(PLOT_W)) as f32
}

fn trim_tenth(sec: f64) -> String {
    let text = format!("{sec:.1}");
    text.strip_suffix(".0").unwrap_or(&text).to_string()
}

pub(crate) fn fmt_span(ms: f64) -> String {
    let t = ms.max(0.) / 1000.;
    if t < 59.95 { return format!("{} s", trim_tenth(t)); }
    let n = t.round() as i64;
    let minutes = n / 60;
    if minutes < 60 { return format!("{minutes}m {:02}s", n % 60); }
    let hours = minutes / 60;
    if hours < 24 { return format!("{hours}h {:02}m", minutes % 60); }
    let days = hours / 24;
    if days < 1000 { format!("{days}d {}h", hours % 24) } else { format!("{days}d") }
}

fn fmt_tick(ms: f64) -> String {
    let t = (ms / 100.).round() / 10.;
    if t < 60. { return format!("{}s", trim_tenth(t)); }
    let n = t.round() as i64;
    if n < 3600 {
        return if n % 60 == 0 { format!("{}m", n / 60) } else { format!("{}m {}s", n / 60, n % 60) };
    }
    if n < 86400 {
        return if n % 3600 == 0 { format!("{}h", n / 3600) } else { format!("{}h {}m", n / 3600, (n % 3600) / 60) };
    }
    format!("{}d", (n as f64 / 86400.).round() as i64)
}

pub(crate) fn tick_marks(scale: f64) -> Vec<f64> {
    const STEPS: [f64; 20] = [
        0.5, 1., 2., 5., 10., 15., 20., 30., 60., 120., 300., 600., 900., 1800., 3600., 7200.,
        10800., 21600., 43200., 86400.,
    ];
    let slots = 2_f64.max((f64::from(PLOT_W) / 84.).floor());
    let sec = scale / 1000.;
    let step = STEPS.into_iter().find(|step| sec / step <= slots).unwrap_or_else(|| (sec / slots / 86400.).ceil() * 86400.);
    let mut marks = Vec::new();
    let mut t = 0.;
    while t <= scale + 1e-6 && marks.len() < 200 {
        marks.push(t);
        t += step * 1000.;
    }
    marks
}

pub(crate) fn nums() -> FontFeatures { FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])) }

pub(crate) fn lane_color(index: usize) -> u32 {
    const PAL: [u32; 6] = [0xa651f0d9, 0x14a096d9, 0xee3e9ecc, 0xde8714e0, 0x5e6ad2d9, 0x5fbe78e6];
    if index == 0 { 0x0060e2c7 } else { PAL[(index - 1) % 6] }
}

pub(crate) fn tone_color(kind: Kind) -> (u32, u32, u32) {
    match kind {
        Kind::Llm => (0x5b5bd61a, 0x5b5bd64d, 0x4a4ac2ff),
        Kind::Tool => (0x007bac16, 0x007bac47, 0x006a94ff),
    }
}

pub(crate) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    Skin {
        clean,
        card: hue(0xffffffff),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        faint: hue(if clean { 0x00000045 } else { 0xb4b4b4ff }),
        line: hue(if clean { 0x0000000f } else { 0xecececff }),
    }
}

pub(crate) fn shade(y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), color).blur_radius(px(blur)).spread_radius(px(spread))
}

pub(crate) fn shadow(clean: bool, line: Hsla, pop: bool) -> Vec<BoxShadow> {
    if clean && !pop {
        vec![shade(0., 0., 0.5, hue(0x0000000f)), shade(1., 1., -1., hue(0x0000001a)), shade(1., 2., 0., hue(0x0000000d))]
    } else if clean {
        vec![shade(0., 0., 0.5, hue(0x00000014)), shade(12., 28., -10., hue(0x0000002e)), shade(1., 2., 0., hue(0x0000000d))]
    } else if pop {
        vec![shade(0., 0., 1., line), shade(16., 32., -12., hue(0x00000033))]
    } else {
        vec![shade(0., 0., 1., line), shade(1., 2., 0., hue(0x0000000a))]
    }
}

pub(crate) fn weight(clean: bool) -> FontWeight {
    if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }
}

pub(crate) fn bar_face(index: usize, spot: Spot, label_op: f32, grip: f32, pop: Option<(f32, f32)>, ink: u32, card: Hsla) -> AnyElement {
    let clip = spot.grow < 0.999;
    let shell_w = if clip { (spot.width * spot.grow).max(0.) } else { spot.width };
    let mut shell = div().id(("crp-bar", index)).absolute().left(px(spot.left)).top(px(spot.top)).w(px(shell_w)).h(px(BAR_H));
    if clip { shell = shell.overflow_hidden(); }
    let mut logo = span_logo(index, ink);
    let mode = if spot.width < 18. { 0 } else if logo.is_some() && spot.width < 60. { 1 } else if spot.width < 42. { 0 } else { 2 };
    if mode == 0 { logo = None; }
    if mode > 0 {
        let (x, w, center) = if mode == 1 { (2., (spot.width - 4.).max(0.), true) } else { (6., (spot.width - 12.).max(0.), false) };
        let mut label = div().absolute().left(px(x)).top(px(0.)).w(px(w)).h(px(BAR_H))
            .flex().items_center().gap(px(5.)).overflow_hidden().opacity(label_op)
            .text_size(px(12.)).line_height(px(BAR_H)).text_color(hue(ink));
        if center { label = label.justify_center(); }
        if let Some(mark) = logo { label = label.child(mark); }
        if mode == 2 {
            label = label.child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(SPANS[index].name));
        }
        shell = shell.child(label);
    }
    if grip > 0.02 {
        shell = shell.child(div().absolute().left(px(spot.width - 1.)).top(px(5.)).w(px(2.)).h(px(12.))
            .rounded(px(1.)).bg(hue(ink)).opacity(grip));
    }
    if let Some((s, op)) = pop {
        let size = 7. * s;
        shell = shell.child(div().absolute().left(px(spot.width - 0.5 - 3.5 * s)).top(px(0.5 - 3.5 * s))
            .size(px(size.max(0.5))).rounded(px(size.max(0.5) / 2.)).bg(hue(0x0060e2c7)).opacity(op)
            .shadow(vec![shade(0., 0., 1.5 * s, card)]));
    }
    shell.into_any_element()
}

pub(crate) fn end_line(x: f32) -> AnyElement {
    div().absolute().left(px(x - 0.5)).top(px(24.)).w(px(1.)).h(px(LANES_N as f32 * LANE_H + 10.)).bg(hue(0x00000080))
        .child(div().absolute().left(px(-2.)).top(px(-2.)).size(px(5.)).rounded(px(2.5)).bg(hue(0x00000080)))
        .into_any_element()
}

pub(crate) fn hint(skin: &Skin, opacity: f32) -> AnyElement {
    let foot = AXIS + LANES_N as f32 * LANE_H;
    div().absolute().left(px(0.)).top(px(foot + 10.)).max_w(px(PLOT_W * 0.6)).opacity(opacity)
        .overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(16.)).text_color(skin.faint)
        .child("Try it: drag the end of translate to the left")
        .into_any_element()
}

pub(crate) fn pill(delta: f64, end_x: f32, y: f32, opacity: f32, text: Hsla, clean: bool) -> AnyElement {
    let (label, bg, fg) = if delta.abs() < 50. {
        ("Run ends at the same time".to_string(), hue(0x0000000f), text)
    } else if delta < 0. {
        (format!("Run ends {} earlier", fmt_span(-delta)), hue(0x00a43319), hue(0x007d2ee0))
    } else {
        (format!("Run ends {} later", fmt_span(delta)), hue(0xff9c0029), hue(0xb25e00ff))
    };
    let pad = if clean { 7. } else { 9. };
    let width = pill_w(&label, pad);
    let left = (end_x - width / 2.).clamp(0., (PLOT_W - width).max(0.));
    let foot = AXIS + LANES_N as f32 * LANE_H;
    div().absolute().left(px(left)).top(px(foot + 8. + y)).h(px(20.))
        .px(px(pad)).flex().items_center().justify_center().text_center()
        .rounded(px(if clean { 5. } else { 999. })).bg(bg).opacity(opacity)
        .text_size(px(12.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM).text_color(fg)
        .font_features(nums()).whitespace_nowrap().child(label)
        .into_any_element()
}

fn pill_w(text: &str, pad: f32) -> f32 {
    let mut w = pad * 2.;
    for ch in text.chars() {
        w += if ch.is_ascii_digit() { 7.2 } else if ch == ' ' || ch == '.' { 3.6 } else { 6.8 };
    }
    w
}

pub(crate) fn tick_labels(scale: f64, skin: &Skin) -> Vec<AnyElement> {
    tick_marks(scale).into_iter().filter_map(|ms| {
        let x = x_of(ms, scale);
        (x < PLOT_W - 34.).then(|| {
            div().absolute().left(px(x.round() + 5.)).top(px(6.)).text_size(px(12.)).line_height(px(16.))
                .text_color(skin.muted).font_features(nums()).child(fmt_tick(ms)).into_any_element()
        })
    }).collect()
}

pub(crate) fn card(
    index: usize, lane_now: u8, dur_now: f64, slack_ms: f64, on_crit: bool,
    left_x: f32, top_y: f32, skin: &Skin, op: f32, dy: f32,
) -> AnyElement {
    let span = &SPANS[index];
    let li = lane_now as usize;
    let lane = &LANES[li];
    let card_h = 210.;
    let below = top_y + BAR_H + 8.;
    let y = (if below + card_h < BODY { below } else { (top_y - card_h - 8.).max(8.) }) + dy;
    let left = left_x.clamp(0., (PLOT_W - 264.).max(0.));
    let slack = if on_crit {
        "None – it is on the critical path".to_string()
    } else if slack_ms < 50. {
        "None – as long as the critical path".to_string()
    } else {
        format!("Could take {} longer without delaying the run", fmt_span(slack_ms))
    };
    let after = span.deps.iter().map(|id| SPANS[*id as usize].name).collect::<Vec<_>>().join(", ");
    let unblocks = SPANS.iter().enumerate().filter(|(_, other)| other.deps.contains(&(index as u8))).map(|(_, other)| other.name).collect::<Vec<_>>().join(", ");
    let mut rows = vec![
        fact("Duration", duration_text(span.dur, dur_now, skin), skin),
        fact("Slack", div().text_color(skin.ink).child(slack).into_any_element(), skin),
    ];
    if !after.is_empty() { rows.push(fact("After", div().text_color(skin.ink).child(after).into_any_element(), skin)); }
    if !unblocks.is_empty() { rows.push(fact("Unblocks", div().text_color(skin.ink).child(unblocks).into_any_element(), skin)); }
    let mut who = div().flex().items_center().gap(px(6.)).mt(px(-4.)).text_color(skin.text)
        .child(pixel(lane.id, hue(lane_color(li))))
        .child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(lane.name))
        .child(div().flex_none().text_color(skin.faint).child("·"))
        .child(lane_logo(li as u8, 12., skin.ink))
        .child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(lane.model));
    if li != span.lane as usize {
        let pad = if skin.clean { 5. } else { 7. };
        who = who.child(div().ml_auto().h(px(16.)).flex_none().flex().items_center().px(px(pad))
            .rounded(px(if skin.clean { 4. } else { 999. })).bg(hue(0x0000000f))
            .text_size(px(11.)).line_height(px(16.)).text_color(skin.text)
            .child(format!("was {}", LANES[span.lane as usize].name)));
    }
    div().id(("crp-card", index)).absolute().left(px(left)).top(px(y)).w(px(264.)).opacity(op)
        .flex().flex_col().gap(px(8.))
        .px(px(if skin.clean { 12. } else { 14. }))
        .pt(px(if skin.clean { 10. } else { 12. })).pb(px(if skin.clean { 11. } else { 13. }))
        .rounded(px(if skin.clean { 10. } else { 14. })).bg(skin.card).shadow(shadow(skin.clean, skin.line, true))
        .text_size(px(12.)).line_height(px(16.))
        .child(div().flex().items_center().gap(px(8.))
            .child(div().flex_1().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap()
                .text_size(px(13.)).line_height(px(20.)).font_weight(weight(skin.clean)).text_color(skin.ink).child(span.name))
            .child(div().flex_none().text_color(skin.muted).child(if span.kind == Kind::Llm { "LLM call" } else { "Tool call" })))
        .child(who)
        .child(div().text_color(skin.muted).whitespace_normal().child(span.detail))
        .child(div().flex().flex_col().gap(px(4.)).pt(px(8.)).border_t(px(0.5)).border_color(skin.line).children(rows))
        .into_any_element()
}

fn fact(label: &'static str, value: AnyElement, skin: &Skin) -> AnyElement {
    div().flex().gap(px(8.))
        .child(div().w(px(64.)).flex_none().text_color(skin.muted).child(label))
        .child(div().flex_1().min_w(px(0.)).font_features(nums()).text_color(skin.ink).child(value))
        .into_any_element()
}

fn duration_text(base: f64, now: f64, skin: &Skin) -> AnyElement {
    if (now - base).abs() <= 0.5 {
        return div().text_color(skin.ink).child(fmt_span(now)).into_any_element();
    }
    div().flex().items_center()
        .child(div().text_color(skin.muted).line_through().text_decoration_color(skin.faint).child(fmt_span(base)))
        .child(div().text_color(skin.ink).child(format!(" → {}", fmt_span(now))))
        .into_any_element()
}
