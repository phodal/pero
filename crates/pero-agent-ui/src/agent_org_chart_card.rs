//! Cards, popover, and the reporting lines for the org chart preview.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_org_chart::*;

const EDGE: u32 = 0xc7c7c7;
const EDGE_STRONG: u32 = 0x737373;
const EDGE_DIM: u32 = 0xe6e6e6;
const ESC: u32 = 0xecb966;
const EDGES: [u8; 7] = [1, 3, 4, 2, 5, 6, 7];

#[derive(Clone, Copy)]
struct P {
    x: f32,
    y: f32,
}

#[derive(Clone, Copy)]
enum Seg {
    Line(P, P),
    Cubic(P, P, P, P),
}

fn dist(a: P, b: P) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

fn lerp(a: P, b: P, t: f32) -> P {
    P {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
    }
}

fn curve(a: P, c1: P, c2: P, b: P, t: f32) -> P {
    let u = 1. - t;
    P {
        x: u * u * u * a.x + 3. * u * u * t * c1.x + 3. * u * t * t * c2.x + t * t * t * b.x,
        y: u * u * u * a.y + 3. * u * u * t * c1.y + 3. * u * t * t * c2.y + t * t * t * b.y,
    }
}

fn round_path(pts: &[P], radius: f32) -> Vec<Seg> {
    if pts.len() < 2 {
        return Vec::new();
    }
    if pts.len() == 2 {
        return vec![Seg::Line(pts[0], pts[1])];
    }
    let mut segs = Vec::new();
    let mut prev = pts[0];
    for i in 1..pts.len() - 1 {
        let (a, b, c) = (pts[i - 1], pts[i], pts[i + 1]);
        let ab = dist(a, b);
        let bc = dist(b, c);
        let cut = radius.min(ab * 0.5).min(bc * 0.5);
        if ab < 0.01 || bc < 0.01 || cut < 0.01 {
            if dist(prev, b) > 0.01 {
                segs.push(Seg::Line(prev, b));
            }
            prev = b;
            continue;
        }
        let p1 = P {
            x: b.x - (b.x - a.x) / ab * cut,
            y: b.y - (b.y - a.y) / ab * cut,
        };
        let p2 = P {
            x: b.x + (c.x - b.x) / bc * cut,
            y: b.y + (c.y - b.y) / bc * cut,
        };
        if dist(prev, p1) > 0.01 {
            segs.push(Seg::Line(prev, p1));
        }
        let c1 = P {
            x: p1.x + (b.x - p1.x) * 2. / 3.,
            y: p1.y + (b.y - p1.y) * 2. / 3.,
        };
        let c2 = P {
            x: p2.x + (b.x - p2.x) * 2. / 3.,
            y: p2.y + (b.y - p2.y) * 2. / 3.,
        };
        segs.push(Seg::Cubic(p1, c1, c2, p2));
        prev = p2;
    }
    let end = pts[pts.len() - 1];
    if dist(prev, end) > 0.01 {
        segs.push(Seg::Line(prev, end));
    }
    segs
}

fn elbow(parent: Place, child: Place) -> Vec<P> {
    let x0 = parent.x + parent.w * 0.5;
    let y0 = parent.y + parent.h;
    let x1 = child.x + child.w * 0.5;
    let y1 = child.y;
    if (x0 - x1).abs() < 0.5 {
        vec![P { x: x0, y: y0 }, P { x: x1, y: y1 }]
    } else {
        let mid = y0 + (y1 - y0) * 0.5;
        vec![
            P { x: x0, y: y0 },
            P { x: x0, y: mid },
            P { x: x1, y: mid },
            P { x: x1, y: y1 },
        ]
    }
}

fn edge_segs(parent: Place, child: Place) -> (Vec<Seg>, P) {
    let raw = elbow(parent, child);
    let tip = raw[raw.len() - 1];
    let mut short = raw;
    if let Some(last) = short.last_mut() {
        last.y -= 6.;
    }
    (round_path(&short, 8.), tip)
}

fn esc_segs(places: &[Place; 8], from: u8) -> Vec<Seg> {
    let route = route_of(from);
    if route.len() < 2 {
        return Vec::new();
    }
    let mut pts = Vec::new();
    for pair in route.windows(2) {
        let mut part = elbow(places[pair[1] as usize], places[pair[0] as usize]);
        part.reverse();
        if let (Some(last), Some(first)) = (pts.last().copied(), part.first().copied()) {
            if dist(last, first) < 0.1 {
                part.remove(0);
            }
        }
        pts.extend(part);
    }
    round_path(&pts, 8.)
}

fn seg_len(seg: Seg) -> f32 {
    match seg {
        Seg::Line(a, b) => dist(a, b),
        Seg::Cubic(a, c1, c2, b) => {
            let mut len = 0.;
            let mut prev = a;
            for step in 1..=8 {
                let p = curve(a, c1, c2, b, step as f32 / 8.);
                len += dist(prev, p);
                prev = p;
            }
            len
        }
    }
}

fn path_len(segs: &[Seg]) -> f32 {
    segs.iter().copied().map(seg_len).sum()
}

fn flatten(segs: &[Seg]) -> (Vec<P>, Vec<f32>) {
    let mut pts = Vec::new();
    let mut cum = Vec::new();
    for seg in segs {
        match *seg {
            Seg::Line(a, b) => push_pt(&mut pts, &mut cum, a, b),
            Seg::Cubic(a, c1, c2, b) => {
                if pts.is_empty() {
                    pts.push(a);
                    cum.push(0.);
                }
                for step in 1..=8 {
                    push_pt(&mut pts, &mut cum, a, curve(a, c1, c2, b, step as f32 / 8.));
                }
            }
        }
    }
    (pts, cum)
}

fn push_pt(pts: &mut Vec<P>, cum: &mut Vec<f32>, start: P, next: P) {
    if pts.is_empty() {
        pts.push(start);
        cum.push(0.);
    }
    let last = *pts.last().unwrap();
    cum.push(cum.last().copied().unwrap_or(0.) + dist(last, next));
    pts.push(next);
}

fn span_pts(pts: &[P], cum: &[f32], d0: f32, d1: f32) -> Vec<P> {
    let Some(end) = cum.last().copied() else {
        return Vec::new();
    };
    if d1 <= 0. || d0 >= end {
        return Vec::new();
    }
    let d0 = d0.max(0.);
    let d1 = d1.min(end);
    if d1 - d0 < 0.4 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for i in 0..pts.len().saturating_sub(1) {
        let (a, b) = (cum[i], cum[i + 1]);
        if b < d0 || a > d1 {
            continue;
        }
        let sl = (b - a).max(0.001);
        let t0 = ((d0 - a) / sl).clamp(0., 1.);
        let t1 = ((d1 - a) / sl).clamp(0., 1.);
        if t1 <= t0 {
            continue;
        }
        let p0 = lerp(pts[i], pts[i + 1], t0);
        let p1 = lerp(pts[i], pts[i + 1], t1);
        if out.last().map(|p: &P| dist(*p, p0) > 0.2).unwrap_or(true) {
            out.push(p0);
        }
        out.push(p1);
    }
    out
}

fn at(origin: Point<Pixels>, p: P) -> Point<Pixels> {
    point(origin.x + px(p.x), origin.y + px(p.y))
}

fn pen(width: f32, dash: Option<(f32, f32)>, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let Some((on, off)) = dash {
        path = path.dash_array(&[px(on.max(0.2)), px(off)]);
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

fn paint(window: &mut Window, path: PathBuilder, color: Hsla) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint_segs(
    window: &mut Window,
    origin: Point<Pixels>,
    segs: &[Seg],
    width: f32,
    color: Hsla,
    reveal: f32,
    round: bool,
) {
    if segs.is_empty() || reveal <= 0.001 {
        return;
    }
    let len = path_len(segs).max(1.);
    let dash = if reveal >= 0.995 {
        None
    } else {
        Some((len * reveal, len + 64.))
    };
    let mut path = pen(width, dash, round);
    let mut started = false;
    for seg in segs {
        match *seg {
            Seg::Line(a, b) => {
                if !started {
                    path.move_to(at(origin, a));
                    started = true;
                }
                path.line_to(at(origin, b));
            }
            Seg::Cubic(a, c1, c2, b) => {
                if !started {
                    path.move_to(at(origin, a));
                    started = true;
                }
                path.cubic_bezier_to(at(origin, b), at(origin, c1), at(origin, c2));
            }
        }
    }
    paint(window, path, color);
}

fn paint_arrow(window: &mut Window, origin: Point<Pixels>, tip: P, color: Hsla) {
    let mut path = PathBuilder::fill();
    path.move_to(at(
        origin,
        P {
            x: tip.x - 4.,
            y: tip.y - 7.,
        },
    ));
    path.line_to(at(origin, tip));
    path.line_to(at(
        origin,
        P {
            x: tip.x + 4.,
            y: tip.y - 7.,
        },
    ));
    path.close();
    paint(window, path, color);
}

fn paint_light(window: &mut Window, origin: Point<Pixels>, segs: &[Seg], width: f32, elapsed: f32) {
    let (pts, cum) = flatten(segs);
    let len = cum.last().copied().unwrap_or(0.);
    if len < 1. || elapsed < 0. {
        return;
    }
    let cycle = (elapsed / 2300.).rem_euclid(1.);
    let moving = 1400. / 2300.;
    if cycle >= moving {
        return;
    }
    let lead = ease_bez(0.65, 0., 0.35, 1., cycle / moving) * (len + 96.);
    let color = hue(0xe08a0066);
    for i in 0..8 {
        let dash = 96. * (i as f32 + 1.) / 8.;
        let span = span_pts(&pts, &cum, lead - dash, lead);
        if span.len() < 2 {
            continue;
        }
        let mut path = pen(width, None, false);
        path.move_to(at(origin, span[0]));
        for p in span.iter().skip(1) {
            path.line_to(at(origin, *p));
        }
        paint(window, path, color);
    }
}

fn draw_reveal(draw_ms: f32, index: usize) -> f32 {
    let start = 160. + index as f32 * 60.;
    ease_ui(((draw_ms - start) / 620.).clamp(0., 1.))
}

fn arrow_reveal(draw_ms: f32, index: usize) -> f32 {
    let start = 640. + index as f32 * 60.;
    ease_std(((draw_ms - start) / 200.).clamp(0., 1.))
}

fn tip_esc(asks: &[(u8, f32)], child: u8) -> bool {
    asks.iter().any(|(from, _)| {
        let route = route_of(*from);
        route
            .split_last()
            .is_some_and(|(_, rest)| rest.contains(&child))
    })
}

struct Edge {
    index: usize,
    child: u8,
    segs: Vec<Seg>,
    tip: P,
}

#[derive(Clone)]
struct Snap {
    stroke: f32,
    card_h: f32,
    active: bool,
    chain: [bool; 8],
    asks: Vec<(u8, f32)>,
}

fn paint_chart(bounds: Bounds<Pixels>, snap: &Snap, now: f32, draw_ms: f32, window: &mut Window) {
    let origin = bounds.origin;
    let (places, _, _) = layout(snap.card_h);
    let mut edges = Vec::new();
    for (index, child) in EDGES.iter().copied().enumerate() {
        let parent = PARENT[child as usize].unwrap();
        let (segs, tip) = edge_segs(places[parent as usize], places[child as usize]);
        edges.push(Edge {
            index,
            child,
            segs,
            tip,
        });
    }
    for edge in &edges {
        let on = snap.chain[edge.child as usize];
        let rgb = if snap.active && !on {
            EDGE_DIM
        } else if on {
            EDGE_STRONG
        } else {
            EDGE
        };
        paint_segs(
            window,
            origin,
            &edge.segs,
            snap.stroke,
            solid(rgb),
            draw_reveal(draw_ms, edge.index),
            true,
        );
    }
    if snap.active {
        for edge in &edges {
            if snap.chain[edge.child as usize] {
                paint_segs(
                    window,
                    origin,
                    &edge.segs,
                    snap.stroke,
                    solid(EDGE_STRONG),
                    1.,
                    true,
                );
            }
        }
    }
    for (from, born) in &snap.asks {
        let segs = esc_segs(&places, *from);
        let grown = io_cubic(((now - born) / 1400.).clamp(0., 1.));
        paint_segs(window, origin, &segs, snap.stroke, solid(ESC), grown, true);
        paint_light(window, origin, &segs, snap.stroke, now - born);
    }
    for edge in &edges {
        let fade = arrow_reveal(draw_ms, edge.index);
        if fade <= 0.01 {
            continue;
        }
        let on = snap.chain[edge.child as usize];
        let rgb = if tip_esc(&snap.asks, edge.child) {
            ESC
        } else if on {
            EDGE_STRONG
        } else if snap.active {
            EDGE_DIM
        } else {
            EDGE
        };
        paint_arrow(window, origin, edge.tip, hue_a(rgb, fade));
    }
}

pub(super) fn plate(
    state: &AgentOrgChartState,
    skin: &Skin,
    chart_w: f32,
    chart_h: f32,
) -> AnyElement {
    let frame = (state.ms / 50.).floor() as u64;
    let ms = state.ms;
    let active = state.active();
    let snap = Snap {
        stroke: skin.stroke,
        card_h: skin.top_h + skin.foot_h,
        active: active.is_some(),
        chain: active.map(chain_of).unwrap_or([false; 8]),
        asks: state.asks.iter().map(|ask| (ask.from, ask.born)).collect(),
    };
    div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(chart_w))
        .h(px(chart_h))
        .with_animation(
            "aoc-draw",
            Animation::new(Duration::from_millis(1300)),
            move |el, draw_t| {
                let snap = snap.clone();
                el.child(div().with_animation(
                    format!("aoc-live-{frame}"),
                    Animation::new(Duration::from_millis(50)),
                    move |el, t| {
                        let now = ms + t * 50.;
                        let draw_ms = draw_t * 1300.;
                        let snap = snap.clone();
                        el.child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    paint_chart(bounds, &snap, now, draw_ms, window)
                                },
                            )
                            .w(px(chart_w))
                            .h(px(chart_h)),
                        )
                    },
                ))
            },
        )
        .into_any_element()
}

#[rustfmt::skip]
mod cards {
use std::time::Duration;
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::super::agent_org_chart::*;
use super::super::gallery::Gallery;
use super::{EDGE, EDGE_STRONG, ESC};

const LEAD_BG: [u32; 5] = [0xe3f3ff, 0xf5ecfd, 0xe5f7f5, 0xfdeaf4, 0xedf9f2];
const WASH: [u32; 5] = [0xe6f4ff, 0xf6eefe, 0xe7f7f6, 0xfdecf5, 0xeffaf3];
const PATTERN: [[u8; 9]; 5] = [
    [0, 0, 0, 1, 0, 1, 1, 1, 1],
    [1, 1, 1, 0, 1, 0, 1, 1, 1],
    [1, 0, 1, 1, 0, 1, 0, 1, 0],
    [1, 0, 1, 1, 0, 1, 1, 1, 1],
    [1, 1, 1, 0, 1, 0, 1, 1, 1],
];
const ALL_ON: [u8; 9] = [1; 9];
const PX_DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
#[derive(Clone, Copy, PartialEq, Eq)]
enum Size { Card, Small, Tiny, Stack }
pub(in super::super) struct PopAt {
    pub(in super::super) top: f32,
    pub(in super::super) left: f32,
    pub(in super::super) up: bool,
    pub(in super::super) est: f32,
}
enum Fact { Who(&'static str, u8), Line(&'static str, String) }
fn svg_mark(logo: Logo) -> &'static str {
    match logo {
        Logo::Claude => "<svg viewBox=\"0 0 24 24\"><path fill=\"#D97757\" d=\"M11.2 1h1.6l.4 6.3 4.5-4.5 1.1 1.1-4.5 4.5L23 9.2v1.6l-6.3.4 4.5 4.5-1.1 1.1-4.5-4.5-.4 6.3h-1.6l-.4-6.3-4.5 4.5-1.1-1.1 4.5-4.5L1 10.8V9.2l6.3-.4L2.8 4.3 3.9 3.2l4.5 4.5L11.2 1z\"/></svg>",
        Logo::OpenAi => "<svg viewBox=\"0 0 24 24\"><path fill=\"#000\" d=\"M12 2.4a4 4 0 0 1 3.5 2 4 4 0 0 1 3.4 1.5 4 4 0 0 1 1.3 3.6 4 4 0 0 1-.4 4 4 4 0 0 1-3 2.7 4 4 0 0 1-3.5 2 4 4 0 0 1-3.5-2 4 4 0 0 1-3.4-1.5 4 4 0 0 1-1.3-3.6 4 4 0 0 1 .4-4 4 4 0 0 1 3-2.7A4 4 0 0 1 12 2.4zm0 3.1 2 3.5h4l-2 3.5 2 3.5h-4L12 19.5l-2-3.5H6l2-3.5L6 9h4l2-3.5z\"/></svg>",
        Logo::Gemini => "<svg viewBox=\"0 0 24 24\"><path fill=\"#1C69FF\" d=\"M11 19.3Q12 21.5 12 24q0-2.5.9-4.7 1-2.2 2.6-3.8t3.8-2.6Q21.5 12 24 12q-2.5 0-4.7-.9a12 12 0 0 1-3.8-2.6A12 12 0 0 1 13 4.8Q12 2.5 12 0q0 2.5-1 4.7-1 2.2-2.6 3.8A12 12 0 0 1 4.7 11.1Q2.5 12 0 12q2.5 0 4.7 1 2.2.9 3.8 2.5t2.5 3.8\"/><path fill=\"#B04DFF\" d=\"M12 9.2 13.4 12 12 14.8 10.6 12z\"/></svg>",
        Logo::Linear => "<svg viewBox=\"0 0 24 24\"><path fill=\"#5E6AD2\" d=\"M2.9 4.2A12 12 0 0 1 12 0C18.6 0 24 5.4 24 12c0 3.6-1.6 6.9-4.2 9.1L2.9 4.2zM1.8 5.6l16.6 16.6c-.5.3-1.1.6-1.7.9L1 7.3c.2-.6.5-1.1.8-1.7zM.3 9.2 14.8 23.7c-.7.2-1.4.3-2.2.3L0 11.4c.1-.8.2-1.5.3-2.2z\"/></svg>",
        Logo::Slack => "<svg viewBox=\"0 0 24 24\"><path fill=\"#36C5F0\" d=\"M6 2a2 2 0 1 1 0 4H4a2 2 0 0 1 0-4h2zm0 6H2a2 2 0 0 0 0 4h4a2 2 0 0 0 0-4z\"/><path fill=\"#2EB67D\" d=\"M22 8a2 2 0 1 1-4 0V6a2 2 0 0 1 4 0v2zm-6 0V4a2 2 0 0 0-4 0v4a2 2 0 0 0 4 0z\"/><path fill=\"#E01E5A\" d=\"M18 22a2 2 0 1 1 0-4h2a2 2 0 0 1 0 4h-2zm0-6h4a2 2 0 0 0 0-4h-4a2 2 0 0 0 0 4z\"/><path fill=\"#ECB22E\" d=\"M2 16a2 2 0 1 1 4 0v2a2 2 0 0 1-4 0v-2zm6 0v4a2 2 0 0 0 4 0v-4a2 2 0 0 0-4 0z\"/></svg>",
        Logo::Notion => "<svg viewBox=\"0 0 24 24\"><path fill=\"#000\" d=\"M5 3h3.2l6.5 10.4V3H18v18h-3.2L8.3 10.4V21H5V3z\"/></svg>",
        Logo::Stripe => "<svg viewBox=\"0 0 24 24\"><rect width=\"24\" height=\"24\" rx=\"6\" fill=\"#635BFF\"/><path fill=\"#fff\" d=\"M12.2 7.2c-1.5 0-2.4.6-2.4 1.6 0 .9.8 1.4 2.4 1.9 1.6.5 2.6 1 2.6 2.2 0 1.1-.9 1.8-2.3 1.8-1.3 0-2.4-.5-3.2-1.1l-.6 1.5c.9.7 2.2 1.1 3.6 1.1 1.8 0 3.2-.9 3.2-2.5 0-1.2-.8-1.9-2.5-2.4-1.5-.5-2.5-.9-2.5-1.8 0-.8.7-1.3 1.9-1.3.9 0 1.8.3 2.4.7l.6-1.4c-.7-.4-1.7-.7-2.8-.7z\"/></svg>",
        Logo::GitHub => "<svg viewBox=\"0 0 24 24\"><path fill=\"#000\" d=\"M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.2-3.4-1.2-.4-1.1-1.1-1.4-1.1-1.4-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.4 1.1 3 .8.1-.6.4-1.1.6-1.3-2.2-.3-4.6-1.1-4.6-4.8 0-1.1.4-1.9 1-2.6-.1-.3-.4-1.3.1-2.6 0 0 .8-.3 2.8 1a9 9 0 0 1 5 0c2-1.3 2.7-1 2.7-1 .5 1.3.2 2.3.1 2.6.6.7 1 1.5 1 2.6 0 3.8-2.3 4.5-4.6 4.8.4.3.7 1 .7 1.9v2.6c0 .3.2.6.7.5A10 10 0 0 0 12 2z\"/></svg>",
        Logo::Vercel => "<svg viewBox=\"0 0 24 24\"><path fill=\"#000\" d=\"M12 3.5 22 20.5H2z\"/></svg>",
        Logo::Figma => "<svg viewBox=\"0 0 38 57\"><path fill=\"#1ABCFE\" d=\"M19 28.5a9.5 9.5 0 1 1 19 0 9.5 9.5 0 0 1-19 0z\"/><path fill=\"#0ACF83\" d=\"M0 47.5A9.5 9.5 0 0 1 9.5 38H19v9.5a9.5 9.5 0 1 1-19 0z\"/><path fill=\"#FF7262\" d=\"M19 0v19h9.5a9.5 9.5 0 1 0 0-19H19z\"/><path fill=\"#F24E1E\" d=\"M0 9.5A9.5 9.5 0 0 0 9.5 19H19V0H9.5A9.5 9.5 0 0 0 0 9.5z\"/><path fill=\"#A259FF\" d=\"M0 28.5A9.5 9.5 0 0 0 9.5 38H19V19H9.5A9.5 9.5 0 0 0 0 28.5z\"/></svg>",
        Logo::None => "",
    }
}
fn glyph(logo: Logo, size: f32) -> AnyElement {
    svg().data(svg_mark(logo).as_bytes()).size(px(size)).flex_shrink_0().into_any_element()
}
fn clip(text: &str, size: f32, lh: f32, weight: FontWeight, color: Hsla) -> AnyElement {
    div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap()
        .text_size(px(size)).line_height(px(lh)).font_weight(weight).text_color(color)
        .child(text.to_string()).into_any_element()
}
fn lead_box(size: Size, agent: bool, clean: bool) -> (f32, f32, f32) {
    let (side, scale) = match size {
        Size::Card => (if clean { 30. } else { 32. }, 1.),
        Size::Small => (if clean { 28. } else { 30. }, 1.),
        Size::Tiny => (18., 0.68),
        Size::Stack => (14., 0.58),
    };
    let radius = if !clean || !agent {
        side / 2.
    } else {
        match size {
            Size::Card | Size::Small => 8.,
            Size::Tiny => 5.,
            Size::Stack => 3.5,
        }
    };
    (side, radius, scale)
}
fn mark(cells: &[u8; 9], color: Hsla, busy: bool, idle: bool, scale: f32, site: &str) -> AnyElement {
    let cell = 3. * scale;
    let gap = 1.5 * scale;
    let origin = 2. * scale;
    let mut grid = div().relative().size(px(16. * scale));
    if idle { grid = grid.opacity(0.4); }
    for i in 0..9 {
        if cells[i] == 0 { continue; }
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        let bit = div().absolute()
            .left(px(origin + col * (cell + gap))).top(px(origin + row * (cell + gap)))
            .size(px(cell)).rounded(px(0.75 * scale)).bg(color);
        let bit = if busy {
            let delay = PX_DELAY[i];
            bit.with_animation(format!("aoc-px-{site}-{i}"), Animation::new(Duration::from_millis(1200)).repeat(), move |el, t| {
                let phase = (t + delay / 1200.).rem_euclid(1.);
                let up = phase >= 0.5;
                let u = ease_io(if up { (phase - 0.5) / 0.5 } else { phase / 0.5 });
                el.opacity(if up { 0.2 + 0.8 * u } else { 1. - 0.8 * u })
            }).into_any_element()
        } else { bit.into_any_element() };
        grid = grid.child(bit);
    }
    grid.into_any_element()
}
fn lead(id: u8, size: Size, site: &str, state: &AgentOrgChartState, skin: &Skin) -> AnyElement {
    let node = &NODES[id as usize];
    let (side, radius, scale) = lead_box(size, node.agent, skin.clean);
    let status = status_of(state, id);
    let (cells, color, busy, idle) = if node.agent {
        let ix = (id - 3) as usize;
        (&PATTERN[ix], hue_a(node.color, 1.), status == Status::Working && size != Size::Tiny, status == Status::Idle)
    } else { (&ALL_ON, hue(0x000000e0), false, false) };
    let bg = if node.agent { hue_a(LEAD_BG[(id - 3) as usize], 1.) } else { hue(0x7f7f7f1a) };
    let mut face = div().relative().flex_shrink_0().size(px(side)).rounded(px(radius)).bg(bg)
        .flex().items_center().justify_center().child(mark(cells, color, busy, idle, scale, site));
    if node.agent {
        face = face.shadow(vec![BoxShadow::new(px(0.), px(0.), hue_a(node.color, 0.32)).spread_radius(px(0.5)).inset()]);
    }
    let waiting = if node.agent { status == Status::Waiting } else { !asks_to(state, id).is_empty() };
    if size == Size::Card && waiting {
        let born = if node.agent {
            state.asks.iter().find(|ask| ask.from == id).map(|ask| ask.born).unwrap_or(0.)
        } else { asks_to(state, id).first().map(|ask| ask.born).unwrap_or(0.) };
        let (full, base, ring) = if node.agent { (9., -2., 2.) } else { (7., 0., 1.5) };
        let card = skin.card;
        face = face.child(div().absolute().bg(skin.amber)
            .shadow(vec![BoxShadow::new(px(0.), px(0.), card).spread_radius(px(ring))])
            .with_animation(format!("aoc-dot-{site}-{}", born as u32), Animation::new(Duration::from_millis(320)), move |el, t| {
                let p = ease_ui(t);
                let s = full * (0.4 + 0.6 * p);
                let inset = (full - s) / 2.;
                el.opacity(p).size(px(s)).rounded(px(s / 2.)).top(px(base + inset)).right(px(base + inset))
            }));
    }
    face.into_any_element()
}
fn text_col(id: u8, skin: &Skin, name_lh: f32) -> AnyElement {
    let node = &NODES[id as usize];
    let mut sub = div().flex().items_center().gap(px(4.)).min_w(px(0.));
    if node.agent && node.logo != Logo::None { sub = sub.child(glyph(node.logo, 12.)); }
    sub = sub.child(clip(node.sub, 12., 16., FontWeight::NORMAL, skin.muted));
    div().flex_1().min_w(px(0.)).flex().flex_col()
        .child(clip(node.name, 13., name_lh, skin.name_w, skin.strong)).child(sub).into_any_element()
}
fn status_chip(state: &AgentOrgChartState, id: u8, skin: &Skin, site: &str, badge: bool, listed: bool) -> AnyElement {
    let st = status_of(state, id);
    let word = status_word(st);
    let weight = if skin.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD };
    let mut chip = div().flex_shrink_0().whitespace_nowrap().font_weight(weight)
        .text_size(px(if badge { 12. } else { 11.5 })).flex().items_center();
    if listed { chip = chip.ml(px(4.)); } else if !badge { chip = chip.ml_auto(); }
    let mut fg = skin.text;
    let mut sheen = false;
    if badge {
        let pad = if !skin.clean && st == Status::Waiting { 8. } else { 6. };
        chip = chip.h(px(20.)).px(px(pad)).line_height(px(20.)).rounded(px(if skin.clean { 6. } else { 999. }));
        match st {
            Status::Waiting => {
                chip = chip.bg(hue(0xe08a0024));
                fg = if skin.clean { skin.amber_text } else { hue(0xffffffff) };
            }
            Status::Idle => { chip = chip.bg(hue(0x7f7f7f1a)); fg = skin.faint; }
            Status::Working => chip = chip.bg(hue(if skin.clean { 0x7f7f7f1a } else { 0x7f7f7f1f })),
        }
    } else if skin.clean {
        chip = chip.line_height(px(16.));
        match st {
            Status::Working => sheen = true,
            Status::Waiting => {
                chip = chip.h(px(18.)).px(px(5.)).mr(px(-4.)).rounded(px(5.)).line_height(px(18.)).bg(hue(0xe08a0024));
                fg = skin.amber_text;
            }
            Status::Idle => fg = skin.faint,
        }
    } else {
        chip = chip.h(px(20.)).px(px(8.)).mr(px(-4.)).rounded(px(999.)).line_height(px(20.));
        match st {
            Status::Working => {
                sheen = true;
                chip = chip.shadow(vec![BoxShadow::new(px(0.), px(0.), hue(0x7f7f7f33)).spread_radius(px(1.)).inset()]);
            }
            Status::Waiting => { chip = chip.bg(skin.amber); fg = hue(0xffffffff); }
            Status::Idle => { chip = chip.bg(hue(0x7f7f7f1f)); fg = skin.faint; }
        }
    }
    if sheen {
        chip.with_animation(format!("aoc-sheen-{site}"), Animation::new(Duration::from_millis(2400)).repeat(), |el, t| {
            let bump = (1. - ((t - 0.62).abs() / 0.07).min(1.)).powi(2);
            el.text_color(hue_a(0, 0.61 + 0.29 * bump))
        }).child(word).into_any_element()
    } else { chip.text_color(fg).child(word).into_any_element() }
}
fn tiles(tools: &[Tool], skin: &Skin) -> AnyElement {
    let n = tools.len().min(3);
    let radius = if skin.clean { 5. } else { 9. };
    let mut stack = div().relative().w(px(18. + (n.saturating_sub(1) as f32) * 13.)).h(px(18.));
    for i in (0..n).rev() {
        stack = stack.child(div().absolute().left(px(i as f32 * 13.)).size(px(18.)).rounded(px(radius))
            .bg(skin.card).flex().items_center().justify_center()
            .shadow(vec![
                BoxShadow::new(px(0.), px(0.), skin.tray).spread_radius(px(1.5)),
                BoxShadow::new(px(0.), px(0.), hue(0x0000001a)).spread_radius(px(0.5)).inset(),
            ])
            .child(glyph(tools[i].logo, 11.)));
    }
    let mut row = div().flex().items_center().flex_shrink_0().child(stack);
    if tools.len() > 3 {
        row = row.child(div().ml(px(4.)).text_size(px(11.5)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(skin.muted).child(format!("+{}", tools.len() - 3)));
    }
    row.into_any_element()
}

fn top_shade(agent: bool, asking: bool, color: u32, clean: bool) -> Vec<BoxShadow> {
    if asking {
        vec![BoxShadow::new(px(0.), px(0.), hue_a(0xe08a00, 0.35)).spread_radius(px(0.5)), BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.))]
    } else if agent {
        vec![BoxShadow::new(px(0.), px(0.), hue_a(color, 0.26)).spread_radius(px(0.5)), BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.))]
    } else if clean {
        vec![BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)), BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.))]
    } else {
        vec![BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(1.))]
    }
}

fn owns_phrase(agents: usize, people: usize) -> String {
    if agents > 0 { format!("Owns {agents} {}", if agents == 1 { "agent" } else { "agents" }) }
    else { format!("Leads {people} {}", if people == 1 { "person" } else { "people" }) }
}

fn ready_ask(state: &AgentOrgChartState, id: u8) -> Option<&Ask> {
    asks_to(state, id).into_iter().find(|ask| state.ms - ask.born >= 1400.)
}

fn foot_of(id: u8, state: &AgentOrgChartState, skin: &Skin) -> AnyElement {
    let node = &NODES[id as usize];
    let slug = node.slug;
    let mut foot = div().relative().h(px(skin.foot_h)).px(px(10.)).flex().items_center().gap(px(6.)).text_size(px(11.5)).line_height(px(16.));
    if node.agent {
        if node.tools.is_empty() {
            foot = foot.child(div().text_size(px(11.5)).line_height(px(16.)).text_color(skin.faint).child("No tools"));
        } else { foot = foot.child(tiles(node.tools, skin)); }
        return foot.child(status_chip(state, id, skin, &format!("c-{slug}"), false, false)).into_any_element();
    }
    if let Some(ask) = ready_ask(state, id) {
        let incoming = asks_to(state, id);
        let from = ask.from;
        let mut row = div().flex_1().min_w(px(0.)).flex().items_center().gap(px(6.))
            .with_animation(format!("aoc-ask-{slug}-{}", ask.id), Animation::new(Duration::from_millis(360)), |el, t| el.opacity(ease_std(t)))
            .child(lead(from, Size::Tiny, &format!("k-{slug}-{from}"), state, skin))
            .child(clip(&format!("{} asks", NODES[from as usize].name), 11.5, 16., FontWeight::MEDIUM, skin.amber_text));
        if incoming.len() > 1 {
            row = row.child(div().ml(px(4.)).text_size(px(11.5)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(skin.muted).child(format!("+{}", incoming.len() - 1)));
        }
        row = row.child(div().ml_auto().text_size(px(11.5)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(skin.amber_text).child("\u{2192}"));
        let sweep = div().absolute().top(px(0.)).h(px(skin.foot_h)).w(px(120.)).bg(hue(0xe08a001c))
            .with_animation(format!("aoc-sweep-{slug}-{}", ask.id), Animation::new(Duration::from_millis(1600)), |el, t| {
                el.left(px(-120. + ease_out(t) * 368.))
            });
        return foot.overflow_hidden().child(row).child(sweep).into_any_element();
    }
    let agents = owned(id);
    let people = people_kids(id);
    if agents.is_empty() && people.is_empty() {
        return foot.child(div().text_size(px(11.5)).line_height(px(16.)).text_color(skin.faint).child("No reports")).into_any_element();
    }
    let shown: &[u8] = if agents.is_empty() { &people } else { &agents };
    let mut stack = div().flex().items_center().gap(px(2.)).flex_shrink_0();
    for kid in shown.iter().take(3) { stack = stack.child(lead(*kid, Size::Stack, &format!("s-{slug}-{kid}"), state, skin)); }
    foot.child(stack).child(clip(&owns_phrase(agents.len(), people.len()), 11.5, 16., FontWeight::MEDIUM, skin.text)).into_any_element()
}

pub(in super::super) fn node_card(state: &AgentOrgChartState, skin: &Skin, place: Place, id: u8, dim: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let node = &NODES[id as usize];
    let slug = node.slug;
    let card_h = skin.top_h + skin.foot_h;
    let hot = state.hover == Some(id) || state.open == Some(id);
    let asking = !node.agent && ready_ask(state, id).is_some();
    let wash = if asking { hue(0xfbf1e0ff) } else if node.agent { hue_a(WASH[(id - 3) as usize], 1.) } else { skin.card };
    let top = div().h(px(skin.top_h)).px(px(10.)).flex().items_center().gap(px(9.)).rounded(px(skin.radius)).bg(wash)
        .shadow(top_shade(node.agent, asking, node.color, skin.clean))
        .child(lead(id, Size::Card, &format!("c-{slug}"), state, skin)).child(text_col(id, skin, 17.));
    let shadow = if hot { skin.hover_shadow.clone() } else { skin.node_shadow.clone() };
    let mut shell = div().relative().w(px(CARD_W)).h(px(card_h)).rounded(px(skin.radius)).bg(skin.tray).shadow(shadow)
        .child(top).child(foot_of(id, state, skin));
    if let Some(ask) = ready_ask(state, id).filter(|_| !node.agent) {
        let radius = skin.radius;
        shell = shell.child(div().absolute().top(px(0.)).left(px(0.)).right(px(0.)).bottom(px(0.)).rounded(px(radius))
            .with_animation(format!("aoc-ring-{slug}-{}", ask.id), Animation::new(Duration::from_millis(1400)), move |el, t| {
                let p = ease_out(t);
                el.shadow(vec![BoxShadow::new(px(0.), px(0.), hue_a(0xe08a00, (1. - p) * 0.28)).spread_radius(px(p * 5.))])
            }));
    }
    let index = enter_index(id) as f32;
    let delay = index * 50.;
    let total = delay + 420.;
    let shell = shell.with_animation(format!("aoc-in-{slug}"), Animation::new(Duration::from_millis(total as u64)), move |el, t| {
        let elapsed = t * total - delay;
        let p = if elapsed <= 0. { 0. } else { ease_ui((elapsed / 420.).min(1.)) };
        let lift = if p < 1. { (1. - p) * 4. } else if hot { -1. } else { 0. };
        el.opacity(if dim { p * 0.45 } else { p }).mt(px(lift))
    });
    let mut card = div().id(format!("aoc-{slug}")).absolute().left(px(place.x)).top(px(place.y)).w(px(CARD_W)).h(px(card_h)).cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on { g.agent_org_chart.hover = Some(id); }
            else if g.agent_org_chart.hover == Some(id) { g.agent_org_chart.hover = None; }
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.agent_org_chart.auto = false;
            if g.agent_org_chart.open == Some(id) { g.agent_org_chart.open = None; }
            else {
                g.agent_org_chart.open = Some(id);
                g.agent_org_chart.open_n = g.agent_org_chart.open_n.wrapping_add(1);
            }
            cx.notify();
        }))
        .child(shell);
    if !KIDS[id as usize].is_empty() { card = card.child(port(id, card_h, state, skin)); }
    card.into_any_element()
}

fn port(id: u8, card_h: f32, state: &AgentOrgChartState, skin: &Skin) -> AnyElement {
    let active = state.active();
    let chain = active.map(chain_of).unwrap_or([false; 8]);
    let esc = state.asks.iter().any(|ask| {
        let route = route_of(ask.from);
        route.len() > 1 && route[1..].contains(&id)
    });
    let on = KIDS[id as usize].iter().any(|kid| chain[*kid as usize]);
    let rgb = if esc { ESC } else if on { EDGE_STRONG } else { EDGE };
    let factor = if esc { 1. } else if active.is_some() && !chain[id as usize] { 0.5 } else { 1. };
    div().absolute().left(px(CARD_W / 2. - 3.25)).top(px(card_h - 3.25)).size(px(6.5)).rounded_full().bg(skin.card)
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue_a(rgb, 1.)).spread_radius(px(1.5 / 2.))])
        .with_animation(format!("aoc-port-{}", NODES[id as usize].slug), Animation::new(Duration::from_millis(440)), move |el, t| {
            let elapsed = t * 440. - 200.;
            let p = if elapsed <= 0. { 0. } else { ease_std((elapsed / 240.).min(1.)) };
            el.opacity(p * factor)
        }).into_any_element()
}

fn fact_list(state: &AgentOrgChartState, id: u8) -> Vec<Fact> {
    let node = &NODES[id as usize];
    let mut out = Vec::new();
    if node.agent {
        let parent = PARENT[id as usize];
        if let Some(who) = nearest_person(id) {
            if Some(who) != parent { out.push(Fact::Who("Owner", who)); }
        }
        if let Some(parent) = parent {
            out.push(Fact::Who(if NODES[parent as usize].agent { "Runs under" } else { "Owner" }, parent));
        }
        if !node.task.is_empty() { out.push(Fact::Line("Now", node.task.to_string())); }
        if let Some(ask) = state.asks.iter().find(|ask| ask.from == id) {
            let name = route_of(id).last().copied().map(|n| NODES[n as usize].name).unwrap_or("its owner");
            let text = if ask.label.is_empty() { name.to_string() } else { format!("{name} \u{2013} {}", ask.label) };
            out.push(Fact::Line("Asks", text));
        }
    } else if let Some(parent) = PARENT[id as usize] {
        out.push(Fact::Who("Reports to", parent));
    }
    out
}

fn report_ids(id: u8) -> Vec<u8> {
    if NODES[id as usize].agent { agent_kids(id) } else { owned(id) }
}

fn report_title(id: u8, n: usize) -> String {
    if NODES[id as usize].agent { format!("{n} {}", if n == 1 { "sub-agent" } else { "sub-agents" }) }
    else { format!("Owns {n} {}", if n == 1 { "agent" } else { "agents" }) }
}

pub(in super::super) fn pop_box(state: &AgentOrgChartState, _skin: &Skin, places: &[Place; 8], chart_w: f32, chart_h: f32, id: u8) -> Option<PopAt> {
    if id > 7 { return None; }
    let facts = fact_list(state, id).len();
    let tools = NODES[id as usize].tools.len();
    let owned = report_ids(id);
    let asks = asks_to(state, id).len();
    let mut est = 64.;
    est += asks as f32 * 140.;
    if facts > 0 { est += 28. + facts as f32 * 30.; }
    if tools > 0 { est += 56. + ((tools.min(8) + 1) / 2) as f32 * 28.; }
    if tools > 8 { est += 20.; }
    if !owned.is_empty() {
        est += 50. + owned.len().min(5) as f32 * 30.;
        if owned.len() > 5 { est += 20.; }
    }
    let place = places[id as usize];
    let below = chart_h - (place.y + place.h + 8.);
    let above = place.y - 8.;
    let up = below < est && above > below;
    let top = if up { place.y - est - 8. } else { place.y + place.h + 8. };
    let left = (place.x + 100. - 142.).clamp(-8., (chart_w - 276.).max(-8.));
    Some(PopAt { top, left, up, est })
}

fn action(label: &'static str, primary: bool, ask_id: u32, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut btn = div().id(format!("aoc-{}-{ask_id}", if primary { "ok" } else { "re" }))
        .h(px(skin.btn_h)).px(px(skin.btn_px)).rounded(px(skin.btn_r)).flex().items_center().cursor_pointer()
        .text_size(px(skin.btn_font)).font_weight(skin.btn_w);
    if primary {
        btn = btn.bg(skin.strong).text_color(skin.card).hover(|el| el.opacity(0.86));
    } else {
        let lift = skin.hover_shadow.clone();
        btn = btn.bg(skin.card).text_color(skin.strong).shadow(skin.btn_shadow.clone()).hover(move |el| el.shadow(lift.clone()));
    }
    btn.on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        g.agent_org_chart.auto = false;
        g.agent_org_chart.resolve(ask_id);
        cx.notify();
    })).child(label).into_any_element()
}

fn section_label(text: String, skin: &Skin) -> AnyElement {
    div().mt(px(10.)).pt(px(10.)).border_t(px(0.5)).border_color(skin.line).text_size(px(12.)).line_height(px(16.)).text_color(skin.muted).child(text).into_any_element()
}

fn tool_cell(tool: &Tool, skin: &Skin) -> AnyElement {
    let one = [Tool { name: tool.name, logo: tool.logo }];
    div().flex_1().min_w(px(0.)).h(px(20.)).flex().items_center().gap(px(7.))
        .child(tiles(&one, skin)).child(clip(tool.name, 12., 16., FontWeight::NORMAL, skin.ink)).into_any_element()
}

pub(in super::super) fn popover(state: &AgentOrgChartState, skin: &Skin, id: u8, at: PopAt, cx: &mut Context<Gallery>) -> AnyElement {
    let node = &NODES[id as usize];
    let slug = node.slug;
    let mut head = div().flex().items_center().gap(px(9.))
        .child(lead(id, Size::Small, &format!("p-{slug}"), state, skin)).child(text_col(id, skin, 18.));
    if node.agent { head = head.child(status_chip(state, id, skin, &format!("b-{slug}"), true, false)); }
    let mut col = div().id(format!("aoc-pop-{slug}")).on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .absolute().left(px(at.left)).w(px(284.)).p(px(12.)).rounded(px(skin.pop_r)).bg(skin.card)
        .shadow(skin.pop_shadow.clone()).flex().flex_col().child(head);
    for ask in asks_to(state, id) {
        let from = ask.from;
        let text = if ask.label.is_empty() { "Needs a hand".to_string() } else { ask.label.to_string() };
        col = col.child(div().mt(px(10.)).p(px(10.)).rounded(px(skin.ask_r)).bg(hue(0xfdf6ebff)).flex().flex_col().gap(px(4.))
            .shadow(vec![BoxShadow::new(px(0.), px(0.), hue_a(0xe08a00, 0.35)).spread_radius(px(0.5)).inset()])
            .child(div().flex().items_center().gap(px(6.))
                .child(lead(from, Size::Tiny, &format!("q-{slug}-{from}-{}", ask.id), state, skin))
                .child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(16.)).text_color(skin.amber_text).child(format!("{} asks", NODES[from as usize].name))))
            .child(div().text_size(px(13.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(skin.ink).child(text))
            .child(div().mt(px(8.)).flex().justify_end().gap(px(6.)).child(action("Reply", false, ask.id, skin, cx)).child(action("Approve", true, ask.id, skin, cx))));
    }
    let facts = fact_list(state, id);
    if !facts.is_empty() {
        let mut boxen = div().mt(px(10.)).pt(px(10.)).border_t(px(0.5)).border_color(skin.line).flex().flex_col().gap(px(6.));
        for fact in facts {
            let (title, value) = match fact {
                Fact::Who(title, who) => (title, div().flex_1().min_w(px(0.)).flex().items_center().gap(px(6.))
                    .child(lead(who, Size::Tiny, &format!("w-{slug}-{who}"), state, skin))
                    .child(clip(NODES[who as usize].name, 12., 18., FontWeight::NORMAL, skin.ink)).into_any_element()),
                Fact::Line(title, text) => (title, div().flex_1().min_w(px(0.)).text_size(px(12.)).line_height(px(18.)).text_color(skin.ink).child(text).into_any_element()),
            };
            boxen = boxen.child(div().flex().items_start().gap(px(8.))
                .child(div().w(px(76.)).flex_shrink_0().text_size(px(12.)).line_height(px(18.)).text_color(skin.muted).child(title))
                .child(value));
        }
        col = col.child(boxen);
    }
    if !node.tools.is_empty() {
        let shown = node.tools.len().min(8);
        let mut grid = div().mt(px(8.)).flex().flex_col().gap(px(6.));
        let mut i = 0;
        while i < shown {
            let mut row = div().flex().gap(px(10.)).child(tool_cell(&node.tools[i], skin));
            row = if i + 1 < shown { row.child(tool_cell(&node.tools[i + 1], skin)) } else { row.child(div().flex_1()) };
            grid = grid.child(row);
            i += 2;
        }
        col = col.child(section_label("Uses".to_string(), skin)).child(grid);
        if node.tools.len() > 8 {
            col = col.child(div().mt(px(4.)).text_size(px(12.)).line_height(px(16.)).text_color(skin.muted).child(format!("and {} more", node.tools.len() - 8)));
        }
    }
    let owned = report_ids(id);
    if !owned.is_empty() {
        let mut list = div().mt(px(6.)).flex().flex_col().gap(px(2.));
        for kid in owned.iter().take(5) {
            let child = &NODES[*kid as usize];
            let mut row = div().h(px(26.)).flex().items_center().gap(px(7.))
                .child(lead(*kid, Size::Tiny, &format!("l-{slug}-{kid}"), state, skin))
                .child(div().flex_1().min_w(px(0.)).child(clip(child.name, 12., 16., FontWeight::NORMAL, skin.ink)));
            if child.logo != Logo::None { row = row.child(div().flex_shrink_0().child(glyph(child.logo, 12.))); }
            list = list.child(row.child(status_chip(state, *kid, skin, &format!("ls-{slug}-{kid}"), false, true)));
        }
        col = col.child(section_label(report_title(id, owned.len()), skin)).child(list);
        if owned.len() > 5 {
            col = col.child(div().mt(px(4.)).text_size(px(12.)).line_height(px(16.)).text_color(skin.muted).child(format!("and {} more", owned.len() - 5)));
        }
    }
    let up = at.up;
    let top = at.top;
    col.with_animation(format!("aoc-pop-{slug}-{}", state.open_n), Animation::new(Duration::from_millis(180)), move |el, t| {
        let p = ease_ui(t);
        let dy = if up { (1. - p) * 4. } else { (1. - p) * -4. };
        el.opacity(p).top(px(top + dy))
    }).into_any_element()
}
}

pub(super) use cards::{node_card, pop_box, popover};
