macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
// Geometry and paint for the Memory Graph ring.
// Path paint adds bounds.origin. Curves go through cubic_bezier_to.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::memory_graph::{
    body_lh, body_size, card_shadow, chip, ease_light, ease_node, ellipsis, inset, kind_line, name_size, nums, pop_shadow, shade, sub_size, weight, MemoryGraphState, Open, Skin, TOOLS,
};

pub(super) const STAGE_W: f32 = 760.;
pub(super) const ORDER: [usize; 6] = [2, 3, 1, 4, 0, 5];
const CARD_H: f32 = 74.;
const AGENT_W: f32 = 224.;
const AGENT_H: f32 = 100.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Git,
    Linear,
    Notion,
    Figma,
    Vercel,
    Slack,
    Gmail,
    Drive,
    Chat,
    Pdf,
    Doc,
    Sheet,
    Fig,
    Md,
    File,
    Trash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy)]
pub(super) struct Pt {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub(super) fn right(self) -> f32 {
        self.x + self.w
    }
    pub(super) fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub(super) fn cx(self) -> f32 {
        self.x + self.w / 2.
    }
    pub(super) fn cy(self) -> f32 {
        self.y + self.h / 2.
    }
}

#[derive(Clone, Copy)]
enum Seg {
    Line(Pt),
    Quad(Pt, Pt),
}

#[derive(Clone)]
pub(super) struct Curve {
    start: Pt,
    segs: Vec<Seg>,
}

pub(super) struct Card {
    pub id: &'static str,
    pub mem: bool,
    pub rect: Rect,
    pub more: Vec<&'static str>,
}

pub(super) struct Wire {
    pub id: &'static str,
    pub curve: Curve,
    pub from: Pt,
    pub side: Side,
}

pub(super) struct Ring {
    pub agent: Rect,
    pub h: f32,
    pub cards: Vec<Card>,
    pub wires: Vec<Wire>,
}

impl Ring {
    pub(super) fn card(&self, id: &str) -> Option<&Card> {
        self.cards.iter().find(|card| card.id == id || card.more.iter().any(|item| *item == id))
    }

    pub(super) fn wire(&self, id: &str) -> Option<&Wire> {
        let card = self.card(id)?;
        self.wires.iter().find(|wire| wire.id == card.id)
    }
}

pub(super) struct Ink {
    pub curve: Curve,
    pub rgb: u32,
    pub alpha: f32,
    pub width: f32,
    pub dash: Option<(f32, f32)>,
    pub phase: f32,
}

pub(super) struct Comet {
    pub curve: Curve,
    pub head: f32,
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn argb(rgb: u32, alpha: f32) -> Hsla {
    let a = (alpha.clamp(0., 1.) * 255.).round() as u32;
    hue((rgb << 8) | a)
}

pub(super) fn scene(assigned: &[(&'static str, usize)], overflow: &[&'static str], tools: &[&'static str]) -> Ring {
    let (agent, left, right, h) = ring(STAGE_W);
    let mut cards = Vec::new();
    for &(id, spot) in assigned {
        if spot < 6 {
            cards.push(Card { id, mem: true, rect: left[spot], more: Vec::new() });
        }
    }
    if !overflow.is_empty() {
        cards.push(Card {
            id: "more:mem",
            mem: true,
            rect: left[ORDER[5]],
            more: overflow.to_vec(),
        });
    }
    let shown = if tools.len() > 6 { 5 } else { tools.len() };
    for (index, &id) in tools.iter().take(shown).enumerate() {
        cards.push(Card { id, mem: false, rect: right[ORDER[index]], more: Vec::new() });
    }
    if tools.len() > 6 {
        cards.push(Card {
            id: "more:tool",
            mem: false,
            rect: right[ORDER[5]],
            more: tools[5..].to_vec(),
        });
    }
    let left_ix = side_indexes(&cards, &agent, true);
    let right_ix = side_indexes(&cards, &agent, false);
    let left_y = pins(agent, &left_ix);
    let right_y = pins(agent, &right_ix);
    let mut wires = Vec::new();
    for (index, card) in cards.iter().enumerate() {
        let (curve, from, side) = connect(&agent, card.rect, left_y[index], right_y[index]);
        wires.push(Wire { id: card.id, curve, from, side });
    }
    Ring { agent, h, cards, wires }
}

pub(super) fn travel(scene: &Ring, to: &str, via: Option<&str>) -> Curve {
    let Some(dest) = scene.wire(to) else { return Curve { start: Pt { x: 0., y: 0. }, segs: Vec::new() }; };
    if let Some(via) = via.and_then(|id| scene.wire(id)) {
        return chain(&rev(&via.curve), &dest.curve);
    }
    dest.curve.clone()
}

pub(super) fn curve_len(curve: &Curve) -> f32 {
    let pts = samples(curve);
    let mut len = 0.;
    for pair in pts.windows(2) {
        len += dist(pair[0], pair[1]);
    }
    len
}

pub(super) fn relate(a: Rect, b: Rect, index: usize) -> Curve {
    let elbow = a.x.min(b.x) - 14. - index as f32 * 7.;
    elbow_h(a.x, a.cy(), b.x, b.cy(), elbow)
}

pub(super) fn wire_layer(width: f32, height: f32, inks: Vec<Ink>, comets: Vec<Comet>) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            for ink in &inks {
                paint_ink(window, ox, oy, ink);
            }
            for comet in &comets {
                paint_comet(window, ox, oy, comet);
            }
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(0.))
    .w(px(width))
    .h(px(height))
    .into_any_element()
}

pub(super) fn icon(mark: Mark, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            paint_mark(
                window,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                size,
                mark,
            );
        },
    )
    .w(px(size))
    .h(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn ring(k: f32) -> (Rect, [Rect; 6], [Rect; 6], f32) {
    let n = ((k - AGENT_W) / 2.5).clamp(172., 208.).round();
    let rad = [30_f32, 60., 80., 100., 120., 150.].map(f32::to_radians);
    let mut gap = f32::MAX;
    for index in 0..5 {
        gap = gap.min(rad[index].cos() - rad[index + 1].cos());
    }
    let radius = (96. / gap).max(236.);
    let height = (2. * radius * rad[0].cos() + CARD_H + 8.).round();
    let mid_x = k / 2.;
    let mid_y = height / 2.;
    let reach = k / 2. - n / 2. - 2.;
    let agent = Rect {
        x: (mid_x - AGENT_W / 2.).round(),
        y: (mid_y - AGENT_H / 2.).round(),
        w: AGENT_W,
        h: AGENT_H,
    };
    let mut left = [Rect { x: 0., y: 0., w: n, h: CARD_H }; 6];
    let mut right = left;
    for index in 0..6 {
        let cy = mid_y - radius * rad[index].cos();
        let lx = mid_x - reach * rad[index].sin();
        let rx = mid_x + reach * rad[index].sin();
        left[index] = Rect { x: (lx - n / 2.).round(), y: (cy - CARD_H / 2.).round(), w: n, h: CARD_H };
        right[index] = Rect { x: (rx - n / 2.).round(), y: (cy - CARD_H / 2.).round(), w: n, h: CARD_H };
    }
    (agent, left, right, height)
}

fn side_indexes(cards: &[Card], agent: &Rect, left: bool) -> Vec<Option<usize>> {
    let mut hits = Vec::new();
    for (index, card) in cards.iter().enumerate() {
        let on_left = card.rect.right() <= agent.x - 16.;
        let on_right = card.rect.x >= agent.right() + 16.;
        if left && on_left || !left && on_right {
            hits.push(index);
        }
    }
    hits.sort_by(|&a, &b| cards[a].rect.y.total_cmp(&cards[b].rect.y));
    let mut slots = vec![None; cards.len()];
    for (order, index) in hits.into_iter().enumerate() {
        slots[index] = Some(order);
    }
    slots
}

fn pins(agent: Rect, slots: &[Option<usize>]) -> Vec<Option<f32>> {
    let count = slots.iter().filter(|slot| slot.is_some()).count();
    slots.iter().map(|slot| {
        let order = (*slot)?;
        let y = if count <= 1 {
            agent.y + agent.h / 2.
        } else {
            agent.y + 18. + order as f32 * (agent.h - 36.) / (count as f32 - 1.)
        };
        Some(y.round())
    }).collect()
}

fn connect(agent: &Rect, card: Rect, left_y: Option<f32>, right_y: Option<f32>) -> (Curve, Pt, Side) {
    if let Some(y) = left_y {
        let mid = (card.right() + (agent.x - card.right()) / 2.).round();
        let from = Pt { x: agent.x, y };
        return (elbow_h(agent.x, y, card.right(), card.cy(), mid), from, Side::Right);
    }
    if let Some(y) = right_y {
        let mid = (agent.right() + (card.x - agent.right()) / 2.).round();
        let from = Pt { x: agent.right(), y };
        return (elbow_h(agent.right(), y, card.x, card.cy(), mid), from, Side::Left);
    }
    let attach = card.cx().clamp(agent.x + 20., agent.right() - 20.).round();
    if card.bottom() <= agent.y {
        let elbow = (card.bottom() + 14.).min((card.bottom() + agent.y) / 2.).round();
        let from = Pt { x: attach, y: agent.y };
        return (elbow_v(attach, agent.y, card.cx(), card.bottom(), elbow), from, Side::Bottom);
    }
    let elbow = (card.y - 14.).max((agent.bottom() + card.y) / 2.).round();
    let from = Pt { x: attach, y: agent.bottom() };
    (elbow_v(attach, agent.bottom(), card.cx(), card.y, elbow), from, Side::Top)
}

fn sign(value: f32) -> f32 {
    if value < 0. { -1. } else { 1. }
}

fn elbow_h(x0: f32, y0: f32, x1: f32, y1: f32, elbow: f32) -> Curve {
    let start = Pt { x: x0, y: y0 };
    let dy = y1 - y0;
    if dy.abs() < 2. {
        return Curve { start, segs: vec![Seg::Line(Pt { x: x1, y: y0 })] };
    }
    let s = sign(elbow - x0);
    let c = sign(x1 - elbow);
    let l = sign(dy);
    let u = 8_f32.min(dy.abs() / 2.).min((elbow - x0).abs()).min((x1 - elbow).abs()).max(0.);
    let p1 = Pt { x: elbow - s * u, y: y0 };
    let p2 = Pt { x: elbow, y: y0 + l * u };
    let p3 = Pt { x: elbow, y: y1 - l * u };
    let p4 = Pt { x: elbow + c * u, y: y1 };
    Curve {
        start,
        segs: vec![
            Seg::Line(p1),
            Seg::Quad(Pt { x: elbow, y: y0 }, p2),
            Seg::Line(p3),
            Seg::Quad(Pt { x: elbow, y: y1 }, p4),
            Seg::Line(Pt { x: x1, y: y1 }),
        ],
    }
}

fn elbow_v(x0: f32, y0: f32, x1: f32, y1: f32, elbow: f32) -> Curve {
    let start = Pt { x: x0, y: y0 };
    let dx = x1 - x0;
    if dx.abs() < 2. {
        return Curve { start, segs: vec![Seg::Line(Pt { x: x0, y: y1 })] };
    }
    let s = sign(elbow - y0);
    let c = sign(y1 - elbow);
    let l = sign(dx);
    let u = 8_f32.min(dx.abs() / 2.).min((elbow - y0).abs()).min((y1 - elbow).abs()).max(0.);
    let p1 = Pt { x: x0, y: elbow - s * u };
    let p2 = Pt { x: x0 + l * u, y: elbow };
    let p3 = Pt { x: x1 - l * u, y: elbow };
    let p4 = Pt { x: x1, y: elbow + c * u };
    Curve {
        start,
        segs: vec![
            Seg::Line(p1),
            Seg::Quad(Pt { x: x0, y: elbow }, p2),
            Seg::Line(p3),
            Seg::Quad(Pt { x: x1, y: elbow }, p4),
            Seg::Line(Pt { x: x1, y: y1 }),
        ],
    }
}

fn rev(curve: &Curve) -> Curve {
    let mut points = vec![curve.start];
    let mut kinds = Vec::new();
    for seg in &curve.segs {
        match *seg {
            Seg::Line(to) => {
                kinds.push(None);
                points.push(to);
            }
            Seg::Quad(ctrl, to) => {
                kinds.push(Some(ctrl));
                points.push(to);
            }
        }
    }
    let Some(start) = points.last().copied() else { return curve.clone(); };
    let mut segs = Vec::new();
    for index in (0..kinds.len()).rev() {
        let to = points[index];
        segs.push(match kinds[index] {
            None => Seg::Line(to),
            Some(ctrl) => Seg::Quad(ctrl, to),
        });
    }
    Curve { start, segs }
}

fn chain(first: &Curve, second: &Curve) -> Curve {
    let mut segs = first.segs.clone();
    let end = curve_end(first);
    if dist(end, second.start) > 0.5 {
        segs.push(Seg::Line(second.start));
    }
    segs.extend(second.segs.iter().copied());
    Curve { start: first.start, segs }
}

fn curve_end(curve: &Curve) -> Pt {
    match curve.segs.last() {
        Some(Seg::Line(pt) | Seg::Quad(_, pt)) => *pt,
        None => curve.start,
    }
}

fn dist(a: Pt, b: Pt) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

fn quad(a: Pt, b: Pt, c: Pt, t: f32) -> Pt {
    let u = 1. - t;
    Pt {
        x: u * u * a.x + 2. * u * t * b.x + t * t * c.x,
        y: u * u * a.y + 2. * u * t * b.y + t * t * c.y,
    }
}

fn samples(curve: &Curve) -> Vec<Pt> {
    let mut pts = vec![curve.start];
    let mut cur = curve.start;
    for seg in &curve.segs {
        match *seg {
            Seg::Line(to) => {
                let steps = ((dist(cur, to) / 6.).ceil() as i32).max(1);
                for step in 1..=steps {
                    let t = step as f32 / steps as f32;
                    pts.push(Pt { x: cur.x + (to.x - cur.x) * t, y: cur.y + (to.y - cur.y) * t });
                }
                cur = to;
            }
            Seg::Quad(ctrl, to) => {
                for step in 1..=8 {
                    pts.push(quad(cur, ctrl, to, step as f32 / 8.));
                }
                cur = to;
            }
        }
    }
    pts
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn pen(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = if round { LineCap::Round } else { LineCap::Butt };
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn emit(path: &mut PathBuilder, curve: &Curve, ox: f32, oy: f32) {
    let map = |pt: Pt| at(ox + pt.x, oy + pt.y);
    path.move_to(map(curve.start));
    let mut cur = curve.start;
    for seg in &curve.segs {
        match *seg {
            Seg::Line(to) => path.line_to(map(to)),
            Seg::Quad(ctrl, to) => {
                let c1 = Pt { x: cur.x + (ctrl.x - cur.x) * 2. / 3., y: cur.y + (ctrl.y - cur.y) * 2. / 3. };
                let c2 = Pt { x: to.x + (ctrl.x - to.x) * 2. / 3., y: to.y + (ctrl.y - to.y) * 2. / 3. };
                path.cubic_bezier_to(map(to), map(c1), map(c2));
            }
        }
        cur = match *seg {
            Seg::Line(to) | Seg::Quad(_, to) => to,
        };
    }
}

fn paint_ink(window: &mut Window, ox: f32, oy: f32, ink: &Ink) {
    if ink.alpha <= 0.01 {
        return;
    }
    let color = argb(ink.rgb, ink.alpha);
    if ink.dash.is_none() {
        let mut path = pen(ink.width, true);
        emit(&mut path, &ink.curve, ox, oy);
        paint(path, color, window);
        return;
    }
    let (on, off) = ink.dash.unwrap();
    let period = (on + off).max(0.5);
    let pts = samples(&ink.curve);
    let mut path = pen(ink.width, true);
    let mut acc = 0.;
    let mut drawing = false;
    for pair in pts.windows(2) {
        let step = dist(pair[0], pair[1]);
        if step < 0.05 {
            continue;
        }
        let mid = acc + step * 0.5;
        let pos = (mid + ink.phase).rem_euclid(period);
        let hot = pos < on;
        if hot && !drawing {
            path.move_to(at(ox + pair[0].x, oy + pair[0].y));
            drawing = true;
        }
        if hot {
            path.line_to(at(ox + pair[1].x, oy + pair[1].y));
        } else {
            drawing = false;
        }
        acc += step;
    }
    paint(path, color, window);
}

fn paint_comet(window: &mut Window, ox: f32, oy: f32, comet: &Comet) {
    let pts = samples(&comet.curve);
    if pts.len() < 2 {
        return;
    }
    let mut acc = 0.;
    let tail = comet.head - 44.;
    for pair in pts.windows(2) {
        let step = dist(pair[0], pair[1]);
        let mid = acc + step * 0.5;
        if mid >= tail && mid <= comet.head + 2. {
            let u = ((mid - tail) / 44.).clamp(0., 1.);
            let mut path = pen(1.5, false);
            path.move_to(at(ox + pair[0].x, oy + pair[0].y));
            path.line_to(at(ox + pair[1].x, oy + pair[1].y));
            paint(path, argb(0x0190fe, 0.15 + 0.75 * u), window);
        }
        acc += step;
    }
}

fn disc(window: &mut Window, cx: f32, cy: f32, r: f32, color: Hsla) {
    let k = r * 0.552_284_8;
    let mut path = PathBuilder::fill();
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k * r, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k * r, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k * r, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k * r, cy - r), at(cx + r, cy - k));
    path.close();
    paint(path, color, window);
}

fn poly(window: &mut Window, pts: &[Pt], color: Hsla) {
    let Some(first) = pts.first() else { return; };
    let mut path = PathBuilder::fill();
    path.move_to(at(first.x, first.y));
    for pt in pts.iter().skip(1) {
        path.line_to(at(pt.x, pt.y));
    }
    path.close();
    paint(path, color, window);
}

fn stroke_line(window: &mut Window, a: Pt, b: Pt, width: f32, color: Hsla) {
    let mut path = pen(width, true);
    path.move_to(at(a.x, a.y));
    path.line_to(at(b.x, b.y));
    paint(path, color, window);
}

fn map(ox: f32, oy: f32, size: f32, x: f32, y: f32) -> Pt {
    Pt { x: ox + x / 24. * size, y: oy + y / 24. * size }
}

fn paint_mark(window: &mut Window, ox: f32, oy: f32, size: f32, mark: Mark) {
    let p = |x: f32, y: f32| map(ox, oy, size, x, y);
    let c = |rgb: u32| hue(rgb << 8 | 0xff);
    match mark {
        Mark::Git => disc(window, p(12., 12.).x, p(12., 12.).y, size * 0.42, c(0x181717)),
        Mark::Linear => {
            disc(window, p(12., 12.).x, p(12., 12.).y, size * 0.46, c(0x5e6ad2));
            stroke_line(window, p(7., 17.), p(17., 7.), size * 0.12, c(0xffffff));
        }
        Mark::Notion => {
            stroke_line(window, p(7., 4.), p(7., 20.), size * 0.09, c(0x111111));
            stroke_line(window, p(17., 4.), p(17., 20.), size * 0.09, c(0x111111));
            stroke_line(window, p(7., 4.), p(17., 20.), size * 0.09, c(0x111111));
        }
        Mark::Figma => {
            disc(window, p(8., 6.).x, p(8., 6.).y, size * 0.16, c(0xf24e1e));
            disc(window, p(16., 6.).x, p(16., 6.).y, size * 0.16, c(0xff7262));
            disc(window, p(8., 14.).x, p(8., 14.).y, size * 0.16, c(0xa259ff));
            disc(window, p(16., 14.).x, p(16., 14.).y, size * 0.16, c(0x1abcfe));
            disc(window, p(8., 20.).x, p(8., 20.).y, size * 0.14, c(0x0acf83));
        }
        Mark::Vercel => poly(window, &[p(12., 3.), p(3., 21.), p(21., 21.)], c(0x111111)),
        Mark::Slack => {
            disc(window, p(8., 8.).x, p(8., 8.).y, size * 0.16, c(0x36c5f0));
            disc(window, p(16., 8.).x, p(16., 8.).y, size * 0.16, c(0x2eb67d));
            disc(window, p(8., 16.).x, p(8., 16.).y, size * 0.16, c(0xe01e5a));
            disc(window, p(16., 16.).x, p(16., 16.).y, size * 0.16, c(0xecb22e));
        }
        Mark::Gmail => {
            poly(window, &[p(3., 6.), p(12., 13.), p(21., 6.), p(21., 19.), p(3., 19.)], c(0xea4335));
            poly(window, &[p(3., 6.), p(12., 13.), p(3., 19.)], c(0xc5221f));
            poly(window, &[p(21., 6.), p(12., 13.), p(21., 19.)], c(0xfbbc04));
        }
        Mark::Drive => {
            poly(window, &[p(8., 4.), p(16., 4.), p(20., 12.), p(12., 12.)], c(0xffba00));
            poly(window, &[p(2., 14.), p(6., 20.), p(14., 20.), p(10., 14.)], c(0x4285f4));
            poly(window, &[p(10., 14.), p(14., 20.), p(22., 20.), p(18., 14.)], c(0x0f9d58));
        }
        Mark::Chat => {
            disc(window, p(10., 11.).x, p(10., 11.).y, size * 0.28, c(0x00a1ff));
            disc(window, p(15., 14.).x, p(15., 14.).y, size * 0.22, c(0x3cc7ff));
        }
        Mark::Pdf => doc(window, ox, oy, size, 0xe5252a),
        Mark::Doc => doc(window, ox, oy, size, 0x2b579a),
        Mark::Sheet => doc(window, ox, oy, size, 0x107c41),
        Mark::Fig => paint_mark(window, ox, oy, size, Mark::Figma),
        Mark::Md => doc(window, ox, oy, size, 0x5c6b73),
        Mark::File => doc(window, ox, oy, size, 0x00a1ff),
        Mark::Trash => {
            let ink = c(0x171717);
            for (a, b) in [((6., 7.), (18., 7.)), ((8., 7.), (9.2, 19.)), ((16., 7.), (14.8, 19.)), ((9.2, 19.), (14.8, 19.)), ((10., 4.), (14., 4.))] {
                stroke_line(window, p(a.0, a.1), p(b.0, b.1), size * 0.08, ink);
            }
        }
    }
}

fn doc(window: &mut Window, ox: f32, oy: f32, size: f32, rgb: u32) {
    let p = |x: f32, y: f32| map(ox, oy, size, x, y);
    poly(
        window,
        &[p(5., 2.), p(14., 2.), p(19., 7.), p(19., 22.), p(5., 22.)],
        hue(rgb << 8 | 0xff),
    );
    poly(window, &[p(14., 2.), p(19., 7.), p(14., 7.)], hue(0xffffffff));
}

pub(super) fn wire_paint(state: &MemoryGraphState, placed: &Ring) -> AnyElement {
    let mut inks = Vec::new();
    let phase = (state.motion % 700.) / 700. * 20.;
    for wire in &placed.wires {
        let Some(card) = placed.cards.iter().find(|card| card.id == wire.id) else { continue };
        if card.more.is_empty() && card.mem && state.hidden(card.id) {
            continue;
        }
        let off = card.more.is_empty() && state.is_off(card.id);
        let hot = card.more.is_empty() && (if card.mem { state.mem_hot(card.id) } else { state.tool_hot(card.id) });
        let lit = !card.mem && card.more.is_empty() && open_via(state) == Some(card.id);
        let old = card.mem && card.more.is_empty() && state.outdated(card.id);
        let (rgb, alpha, dash, dash_phase) = if off {
            (0x83c7fe, 0.25, Some((2., 4.)), 0.)
        } else if hot {
            (0x0190fe, 1., Some((4., 6.)), phase)
        } else if lit {
            (0x4db1fe, 1., None, 0.)
        } else if old {
            (0x83c7fe, 0.45, None, 0.)
        } else {
            (0x83c7fe, 1., None, 0.)
        };
        inks.push(Ink { curve: wire.curve.clone(), rgb, alpha, width: 1.5, dash, phase: dash_phase });
    }
    if let Some(Open::Mem(id)) = state.open {
        for (index, (other, replace)) in state.links(id).into_iter().enumerate() {
            let Some(from) = placed.card(id) else { continue };
            let Some(to) = placed.card(other) else { continue };
            inks.push(Ink {
                curve: relate(from.rect, to.rect, index),
                rgb: if replace { 0xc77700 } else { 0x83c7fe },
                alpha: if replace { 0.7 } else { 1. },
                width: 1.5,
                dash: Some((3., 4.)),
                phase: 0.,
            });
        }
    }
    let mut comets = Vec::new();
    for beam in &state.beams {
        if state.motion - beam.at >= beam.dur {
            continue;
        }
        let curve = travel(placed, beam.to, beam.via);
        let len = curve_len(&curve);
        if len < 1. {
            continue;
        }
        let t = ease_light(((state.motion - beam.at) / beam.dur).clamp(0., 1.));
        comets.push(Comet { curve, head: t * (len + 44.) - 22. });
    }
    wire_layer(STAGE_W, placed.h, inks, comets)
}

pub(super) fn open_via(state: &MemoryGraphState) -> Option<&'static str> {
    match state.open {
        Some(Open::Mem(id)) => state.find(id).and_then(|mem| mem.via),
        _ => None,
    }
}

pub(super) fn popover(state: &MemoryGraphState, sk: &Skin, placed: &Ring, cx: &mut Context<Gallery>) -> (Option<AnyElement>, f32) {
    let Some(open) = state.open else { return (None, placed.h); };
    let (anchor, wide, estimate) = match open {
        Open::Mem(id) => (placed.card(id).map(|card| card.rect), 272., 340.),
        Open::Tool(id) => (placed.card(id).map(|card| card.rect), 272., 250.),
        Open::MoreMem => (placed.card("more:mem").map(|card| card.rect), 272., 280.),
        Open::MoreTool => (placed.card("more:tool").map(|card| card.rect), 272., 280.),
        Open::Add => (Some(placed.agent), 86., 40.),
        Open::AddWide => (Some(placed.agent), 264., 360.),
    };
    let Some(anchor) = anchor else { return (None, placed.h); };
    let gap = if matches!(open, Open::Add | Open::AddWide) { 6. } else { 8. };
    let below = anchor.bottom() + gap;
    let above = anchor.y - gap - estimate;
    let (top, up) = if below + estimate <= placed.h + 24. {
        (below, false)
    } else if above >= 8. {
        (above, true)
    } else {
        (below, false)
    };
    let t = ease_node(((state.motion - state.opened_at) / 180.).clamp(0., 1.), sk.clean);
    let shift = (1. - t) * if up { 3. } else { -3. };
    let width = wide * (0.98 + 0.02 * t);
    let mut left = anchor.cx() - width / 2.;
    left = left.clamp(8., STAGE_W - width - 8.);
    let body = match open {
        Open::Mem(id) => mem_pop(state, sk, id, cx),
        Open::Tool(id) => tool_pop(state, sk, id, cx),
        Open::MoreMem => more_pop(state, sk, true, cx),
        Open::MoreTool => more_pop(state, sk, false, cx),
        Open::Add => add_pop(state, sk, false, cx),
        Open::AddWide => add_pop(state, sk, true, cx),
    };
    let (pt, pr, pb, pl, radius) = match open {
        Open::Add if sk.clean => (2., 2., 2., 2., 8.),
        Open::Add => (3., 3., 3., 3., 999.),
        Open::AddWide if sk.clean => (8., 8., 9., 8., 8.),
        Open::AddWide => (10., 10., 10., 10., 16.),
        _ if sk.clean => (10., 10., 11., 10., 8.),
        _ => (12., 12., 12., 12., 16.),
    };
    let card = div().id("mg-pop").absolute().left(px(left)).top(px(top + shift)).w(px(width)).opacity(t.max(0.001)).pt(px(pt)).pr(px(pr)).pb(px(pb)).pl(px(pl)).rounded(px(radius)).text_size(px(body_size(sk.clean))).line_height(px(body_lh(sk.clean))).text_color(sk.text).bg(sk.card).shadow(if matches!(open, Open::Add) {
        let mut shadow = card_shadow(sk.clean);
        shadow.push(shade(0., if sk.clean { 4. } else { 6. }, if sk.clean { 10. } else { 14. }, if sk.clean { -6. } else { -8. }, if sk.clean { 0x0000001f } else { 0x00000024 }));
        shadow
    } else {
        pop_shadow(sk.clean)
    }).on_click(cx.listener(|_, _, _, cx| cx.stop_propagation())).child(body).into_any_element();
    (Some(card), top + shift + estimate + 8.)
}

fn mem_pop(state: &MemoryGraphState, sk: &Skin, id: &'static str, cx: &mut Context<Gallery>) -> AnyElement {
    let Some(mem) = state.find(id) else { return div().into_any_element(); };
    let old = state.outdated(id);
    let off = state.is_off(id);
    let hot = state.mem_hot(id);
    let mut tags = Vec::new();
    tags.push(chip(mem.tag, sk, false));
    if old { tags.push(chip("Outdated", sk, false)); }
    if off { tags.push(chip("Off", sk, false)); }
    if hot { tags.push(chip("Recalled now", sk, true)); }
    let mut body = div().flex().flex_col().gap(px(8.)).child(
        div().h(px(22.)).flex().items_center().gap(px(6.)).children(tags).child(close_btn(sk, cx)),
    ).child(div().text_size(px(name_size(sk.clean))).line_height(px(18.)).font_weight(weight(sk.clean)).text_color(if old { sk.muted } else { sk.strong }).child(mem.text.to_string())).child(
        div().py(px(if sk.clean { 7. } else { 8. })).px(px(if sk.clean { 8. } else { 10. })).rounded(px(if sk.clean { 6. } else { 12. })).flex().items_center().gap(px(8.)).bg(sk.tag).when(!sk.clean, |row| row.shadow(vec![inset(1., 0xecececff)])).child(icon(mem.kind, 22.)).child(
            div().min_w_0().flex_1().child(ellipsis(mem.file, body_size(sk.clean), body_lh(sk.clean), sk.ink, FontWeight::MEDIUM)).child(ellipsis(&kind_line(mem), 11., body_lh(sk.clean), sk.muted, FontWeight::NORMAL)),
        ),
    ).child(div().text_size(px(body_size(sk.clean))).line_height(px(body_lh(sk.clean))).text_color(sk.text).child(mem.source.to_string()));
    if let Some(next) = state.present().into_iter().find(|item| item.replaces == Some(id)) {
        let next_id = next.id;
        body = body.child(note_line(sk, "Replaced by", next.text, false, cx, move |g, _cx| g.memory_graph.toggle_mem(next_id)));
    } else if let Some(prev) = mem.replaces.and_then(|prev| state.find(prev)) {
        let prev_id = prev.id;
        body = body.child(note_line(sk, "Replaces", prev.text, true, cx, move |g, _cx| g.memory_graph.toggle_mem(prev_id)));
    }
    let links = state.links(id);
    let related: Vec<_> = links.iter().copied().filter(|(_, replace)| !replace).collect();
    if !related.is_empty() {
        let mut row = Vec::new();
        let chip_h = if sk.clean { 18. } else { 20. };
        row.push(div().h(px(chip_h)).flex().items_center().line_height(px(chip_h)).text_size(px(body_size(sk.clean))).text_color(sk.muted).mr(px(2.)).child("Linked to").into_any_element());
        for (rel, _) in related {
            if let Some(mem) = state.find(rel) {
                let rel_id = mem.id;
                row.push(link_btn(sk, mem.text, false, false, cx, move |g, _cx| g.memory_graph.toggle_mem(rel_id)));
            }
        }
        body = body.child(div().flex().flex_wrap().items_center().gap(px(4.)).children(row));
    }
    let on = !off;
    body = body.child(switch_row(sk, "Use this memory", on, cx, move |g, _cx| g.memory_graph.toggle_off(id)));
    let h = if sk.clean { 26. } else { 30. };
    body = body.child(
        div().pt(px(8.)).border_t(px(if sk.clean { 0.5 } else { 1. })).border_color(hue(if sk.clean { 0x0000000f } else { 0xecececff })).flex().items_center().gap(px(8.)).child(
            div().flex_1().flex().flex_wrap().gap_x(px(10.)).gap_y(px(2.)).text_size(px(body_size(sk.clean))).line_height(px(h)).text_color(sk.muted).font_features(nums()).child(format!("Learned {}", mem.learned)).child(format!("Used {}×", mem.uses)),
        ).child(forget_btn(sk, cx, id)),
    );
    body.into_any_element()
}

fn tool_pop(state: &MemoryGraphState, sk: &Skin, id: &'static str, cx: &mut Context<Gallery>) -> AnyElement {
    let Some(tool) = state.find_tool(id) else { return div().into_any_element(); };
    let hot = state.tool_hot(id);
    let off = state.is_off(id);
    let mut top = div().h(px(24.)).flex().items_center().gap(px(6.)).child(div().size(px(24.)).rounded(px(6.)).flex().items_center().justify_center().bg(sk.card).shadow(card_shadow(sk.clean)).child(icon(tool.mark, 13.))).child(ellipsis(tool.name, name_size(sk.clean), 18., sk.strong, weight(sk.clean)).flex_1());
    if hot { top = top.child(chip("In use", sk, true)); }
    top = top.child(close_btn(sk, cx));
    let mut body = div().flex().flex_col().gap(px(8.)).child(top).child(div().flex().flex_wrap().gap(px(4.)).child(chip(tool.access, sk, false)).child(chip(tool.scope, sk, false))).child(switch_row(sk, "Allow access", !off, cx, move |g, _cx| g.memory_graph.toggle_off(id)));
    let taught: Vec<_> = state.present().into_iter().filter(|mem| mem.via == Some(id)).collect();
    if !taught.is_empty() {
        let chip_h = if sk.clean { 18. } else { 20. };
        let mut row = vec![div().h(px(chip_h)).flex().items_center().line_height(px(chip_h)).text_size(px(body_size(sk.clean))).text_color(sk.muted).mr(px(2.)).child("Taught").into_any_element()];
        for mem in taught {
            let mem_id = mem.id;
            let old = state.outdated(mem.id);
            row.push(link_btn(sk, mem.text, old, false, cx, move |g, _cx| g.memory_graph.toggle_mem(mem_id)));
        }
        body = body.child(div().flex().flex_wrap().items_center().gap(px(4.)).children(row));
    }
    if tool.ago.is_some() || tool.calls.is_some() {
        let h = if sk.clean { 26. } else { 30. };
        let mut meta = div().flex().flex_wrap().gap_x(px(10.)).gap_y(px(2.)).text_size(px(body_size(sk.clean))).line_height(px(h)).text_color(sk.muted).font_features(nums());
        if let Some(ago) = tool.ago { meta = meta.child(format!("Used {ago}")); }
        if let Some(calls) = tool.calls { meta = meta.child(format!("{calls} calls")); }
        body = body.child(div().pt(px(8.)).border_t(px(if sk.clean { 0.5 } else { 1. })).border_color(hue(if sk.clean { 0x0000000f } else { 0xecececff })).flex().items_center().child(meta));
    }
    body.into_any_element()
}

fn more_pop(state: &MemoryGraphState, sk: &Skin, mem: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let title = if mem { "More memories" } else { "More tools" };
    let ids: Vec<&str> = state.layout().card(if mem { "more:mem" } else { "more:tool" }).map(|card| card.more.clone()).unwrap_or_default();
    let mut rows = Vec::new();
    for id in ids {
        if mem {
            if let Some(item) = state.find(id) {
                let item_id = item.id;
                rows.push(list_row(sk, item.kind, item.text, item.file, state.outdated(item.id), state.is_off(item.id), false, cx, move |g, _cx| g.memory_graph.toggle_mem(item_id)));
            }
        } else if let Some(tool) = state.find_tool(id) {
            let tool_id = tool.id;
            let what = format!("{} · {}", tool.access, tool.scope);
            rows.push(list_row(sk, tool.mark, tool.name, &what, false, state.is_off(tool.id), false, cx, move |g, _cx| g.memory_graph.toggle_tool(tool_id)));
        }
    }
    div().flex().flex_col().gap(px(8.)).child(
        div().h(px(22.)).flex().items_center().child(ellipsis(title, name_size(sk.clean), 18., sk.strong, weight(sk.clean)).flex_1()).child(close_btn(sk, cx)),
    ).child(div().flex().flex_col().gap(px(2.)).children(rows)).into_any_element()
}

fn add_pop(state: &MemoryGraphState, sk: &Skin, wide: bool, cx: &mut Context<Gallery>) -> AnyElement {
    if !wide {
        let h = 24.;
        let wash = if sk.clean { hue(0x0000000a) } else { hue(0xf5f5f5ff) };
        return div().id("mg-add-open").h(px(h)).pl(px(6.)).pr(px(9.)).flex().items_center().gap(px(4.)).rounded(px(if sk.clean { 6. } else { 999. })).text_size(px(12.)).line_height(px(h)).font_weight(weight(sk.clean)).text_color(sk.ink).cursor_pointer().hover(move |el| el.bg(wash)).on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.memory_graph.pick(Some(Open::AddWide));
            cx.notify();
        })).child(div().size(px(14.)).flex().items_center().justify_center().text_size(px(14.)).line_height(px(14.)).child("+")).child("Add").into_any_element();
    }
    let mut rows = Vec::new();
    for tool in TOOLS.iter().filter(|tool| tool.catalog && !state.added.contains(&tool.id)) {
        let id = tool.id;
        let what = format!("{} · {}", tool.access, tool.scope);
        rows.push(list_row(sk, tool.mark, tool.name, &what, false, false, true, cx, move |g, _cx| g.memory_graph.add_tool(id)));
    }
    let mut body = div().flex().flex_col().gap(px(8.)).child(
        div().h(px(22.)).flex().items_center().child(ellipsis("Add to Assistant", name_size(sk.clean), 18., sk.strong, weight(sk.clean)).flex_1()).child(close_btn(sk, cx)),
    ).child(
        div().id("mg-browse").px(px(10.)).py(px(8.)).rounded(px(if sk.clean { 7. } else { 12. })).flex().items_center().gap(px(8.)).bg(sk.card).border_1().border_dashed().border_color(argb(if sk.clean { 0x000000 } else { 0x171717 }, 0.18)).cursor_pointer().on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.memory_graph.add_file();
            cx.notify();
        })).child(div().size(px(18.)).flex().items_center().justify_center().child(icon(Mark::File, 16.))).child(
            div().flex().flex_wrap().items_center().gap_x(px(5.)).child(div().h(px(16.)).flex().items_center().text_size(px(12.)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(sk.strong).child("Drop a file")).child(div().h(px(16.)).flex().items_center().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child("or ").child(div().h(px(16.)).px(px(1.)).flex().items_center().font_weight(FontWeight::MEDIUM).text_color(sk.brand).child("browse"))),
        ),
    );
    if !rows.is_empty() {
        body = body.child(div().flex().flex_col().gap(px(6.)).child(div().h(px(16.)).px(px(2.)).flex().items_center().text_size(px(12.)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(sk.text).child("Connect a tool")).child(div().flex().flex_col().gap(px(2.)).children(rows)));
    }
    body.into_any_element()
}

fn close_btn(sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let (tag, ink) = (sk.tag, sk.ink);
    div().id("mg-close").ml_auto().mt(px(-2.)).mr(px(-4.)).mb(px(-2.)).size(px(22.)).rounded(px(if sk.clean { 5. } else { 999. })).flex().items_center().justify_center().text_size(px(12.)).line_height(px(22.)).text_color(sk.muted).cursor_pointer().hover(move |el| el.bg(tag).text_color(ink)).on_click(cx.listener(|g, _, _, cx| {
        cx.stop_propagation();
        g.memory_graph.pick(None);
        cx.notify();
    })).child("×").into_any_element()
}

fn forget_btn(sk: &Skin, cx: &mut Context<Gallery>, id: &'static str) -> AnyElement {
    let h = if sk.clean { 26. } else { 30. };
    let tag = sk.tag;
    div().id("mg-forget").h(px(h)).pl(px(if sk.clean { 7. } else { 10. })).pr(px(if sk.clean { 9. } else { 12. })).rounded(px(if sk.clean { 6. } else { 999. })).flex().items_center().gap(px(5.)).bg(sk.card).shadow(card_shadow(sk.clean)).text_size(px(if sk.clean { 12. } else { 12.5 })).line_height(px(h)).font_weight(weight(sk.clean)).text_color(sk.ink).cursor_pointer().hover(move |el| el.bg(tag)).on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        g.memory_graph.forget(id);
        cx.notify();
    })).child(icon(Mark::Trash, 14.)).child("Forget").into_any_element()
}

fn switch_row(sk: &Skin, label: &str, on: bool, cx: &mut Context<Gallery>, toggle: impl Fn(&mut Gallery, &mut Context<Gallery>) + 'static) -> AnyElement {
    let h = if sk.clean { 28. } else { 29. };
    div().id(format!("mg-switch-{label}")).h(px(h)).pr(px(2.)).flex().items_center().justify_between().gap(px(10.)).cursor_pointer().on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        toggle(g, cx);
        cx.notify();
    })).child(div().text_size(px(if sk.clean { 12. } else { 12.5 })).line_height(px(h)).text_color(sk.ink).child(label.to_string())).child(
        div().w(px(28.)).h(px(16.)).rounded_full().bg(if on { hue(0x0190feff) } else { argb(if sk.clean { 0x000000 } else { 0x171717 }, 0.16) }).relative().child(div().absolute().top(px(2.)).left(px(if on { 14. } else { 2. })).size(px(12.)).rounded_full().bg(hue(0xffffffff)).shadow(vec![shade(0., 1., 2., 0., 0x00000033)])),
    ).into_any_element()
}

fn link_btn(sk: &Skin, text: &str, old: bool, note: bool, cx: &mut Context<Gallery>, go: impl Fn(&mut Gallery, &mut Context<Gallery>) + 'static) -> AnyElement {
    let h = if note { 16. } else if sk.clean { 18. } else { 20. };
    let pad = if note { 5. } else if sk.clean { 7. } else { 8. };
    let wash = argb(if sk.clean { 0x000000 } else { 0x171717 }, 0.08);
    div().id(format!("mg-link-{text}")).h(px(h)).px(px(pad)).rounded(px(if sk.clean { 5. } else { 999. })).flex().items_center().bg(sk.tag).text_size(px(if sk.clean { 11. } else { 11.5 })).line_height(px(h)).font_weight(if sk.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM }).text_color(if old { sk.muted } else { sk.ink }).cursor_pointer().hover(move |el| el.bg(wash)).on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        go(g, cx);
        cx.notify();
    })).child(text.to_string()).into_any_element()
}

fn note_line(sk: &Skin, label: &str, text: &str, old: bool, cx: &mut Context<Gallery>, go: impl Fn(&mut Gallery, &mut Context<Gallery>) + 'static) -> AnyElement {
    div().flex().flex_wrap().items_center().gap(px(4.)).text_size(px(body_size(sk.clean))).line_height(px(body_lh(sk.clean))).text_color(sk.muted).child(label.to_string()).child(link_btn(sk, text, old, true, cx, go)).into_any_element()
}

fn list_row(sk: &Skin, mark: Mark, title: &str, sub: &str, old: bool, off: bool, plus: bool, cx: &mut Context<Gallery>, go: impl Fn(&mut Gallery, &mut Context<Gallery>) + 'static) -> AnyElement {
    let tag = sk.tag;
    let glyph = match mark {
        Mark::Chat | Mark::Pdf | Mark::Doc | Mark::Sheet | Mark::Fig | Mark::Md | Mark::File => 15.,
        _ => 14.,
    };
    div().id(format!("mg-row-{title}")).px(px(6.)).py(px(5.)).rounded(px(if sk.clean { 7. } else { 10. })).flex().items_center().gap(px(9.)).when(off, |row| row.opacity(0.45)).cursor_pointer().hover(move |el| el.bg(tag)).on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        go(g, cx);
        cx.notify();
    })).child(div().size(px(28.)).rounded(px(7.)).flex().items_center().justify_center().bg(sk.card).shadow(card_shadow(sk.clean)).child(icon(mark, glyph))).child(
        div().min_w_0().flex_1().child(ellipsis(title, name_size(sk.clean), 18., if old { sk.muted } else { sk.strong }, weight(sk.clean))).child(ellipsis(sub, sub_size(sk.clean), 16., sk.text, FontWeight::NORMAL)),
    ).when(plus, |row| row.child(div().size(px(24.)).flex().items_center().justify_center().text_size(px(14.)).line_height(px(24.)).text_color(sk.muted).child("+"))).into_any_element()
}
}
