//! Layout, ribbons, and marks for the Token Flow preview.
//!
//! Band geometry follows the web chart. Ribbons are sliced quads because GPUI
//! cannot fill a cubic path with a gradient. Paint adds `bounds.origin`.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) const SIDE: f32 = 164.;
pub(super) const MODEL_W: f32 = 188.;
const BASE: f32 = 12.;
const GAP: f32 = 8.;
const COL_OF: [&[usize]; 3] = [&[0, 1, 2, 3, 4, 5], &[6, 7, 8], &[9, 10, 11]];

#[derive(Clone, Copy)]
pub(super) enum Kind {
    System,
    User,
    Agent,
    Tool,
    File,
    Memory,
    Sonnet,
    Gpt,
    Flash,
    Done,
    Retry,
    Waste,
}

pub(super) struct Node {
    pub col: u8,
    pub label: &'static str,
    pub color: u32,
    pub price: f32,
    pub kind: Kind,
}

pub(super) struct Link {
    pub from: u8,
    pub to: u8,
    pub tokens: f32,
    pub t0: f32,
    pub t1: f32,
}

pub(super) const NODES: [Node; 12] = [
    Node { col: 0, label: "System prompt", color: 0xa651f0ff, price: 0., kind: Kind::System },
    Node { col: 0, label: "You", color: 0xee3e9eff, price: 0., kind: Kind::User },
    Node { col: 0, label: "Agent turns", color: 0x0190feff, price: 0., kind: Kind::Agent },
    Node { col: 0, label: "Tool results", color: 0x13b3a0ff, price: 0., kind: Kind::Tool },
    Node { col: 0, label: "Files", color: 0xe8b000ff, price: 0., kind: Kind::File },
    Node { col: 0, label: "Memory", color: 0x14b3f0ff, price: 0., kind: Kind::Memory },
    Node { col: 1, label: "Claude Sonnet 5.5", color: 0x00000052, price: 6., kind: Kind::Sonnet },
    Node { col: 1, label: "GPT-5.5", color: 0x00000052, price: 5., kind: Kind::Gpt },
    Node { col: 1, label: "Gemini 3 Flash", color: 0x00000052, price: 0.6, kind: Kind::Flash },
    Node { col: 2, label: "Answer delivered", color: 0x5fc88aff, price: 0., kind: Kind::Done },
    Node { col: 2, label: "Retried", color: 0xf28a2eff, price: 0., kind: Kind::Retry },
    Node { col: 2, label: "Cancelled", color: 0xf04438ff, price: 0., kind: Kind::Waste },
];

pub(super) const LINK: [Link; 24] = [
    Link { from: 0, to: 6, tokens: 9_000., t0: 0., t1: 0.08 },
    Link { from: 0, to: 7, tokens: 3_000., t0: 0.10, t1: 0.16 },
    Link { from: 0, to: 8, tokens: 2_000., t0: 0.18, t1: 0.22 },
    Link { from: 1, to: 6, tokens: 4_200., t0: 0., t1: 0.06 },
    Link { from: 1, to: 7, tokens: 1_200., t0: 0.10, t1: 0.14 },
    Link { from: 1, to: 8, tokens: 600., t0: 0.18, t1: 0.20 },
    Link { from: 3, to: 6, tokens: 104_000., t0: 0.08, t1: 0.90 },
    Link { from: 3, to: 7, tokens: 46_000., t0: 0.16, t1: 0.75 },
    Link { from: 3, to: 8, tokens: 32_000., t0: 0.22, t1: 0.70 },
    Link { from: 4, to: 6, tokens: 62_000., t0: 0.05, t1: 0.60 },
    Link { from: 4, to: 8, tokens: 34_000., t0: 0.20, t1: 0.55 },
    Link { from: 2, to: 6, tokens: 11_000., t0: 0.10, t1: 0.95 },
    Link { from: 2, to: 8, tokens: 4_000., t0: 0.30, t1: 0.70 },
    Link { from: 5, to: 6, tokens: 14_000., t0: 0.02, t1: 0.30 },
    Link { from: 5, to: 7, tokens: 8_000., t0: 0.12, t1: 0.35 },
    Link { from: 6, to: 9, tokens: 159_000., t0: 0.30, t1: 1. },
    Link { from: 6, to: 10, tokens: 33_200., t0: 0.15, t1: 0.55 },
    Link { from: 6, to: 11, tokens: 12_000., t0: 0.60, t1: 0.80 },
    Link { from: 7, to: 9, tokens: 31_200., t0: 0.40, t1: 0.95 },
    Link { from: 7, to: 10, tokens: 18_000., t0: 0.20, t1: 0.60 },
    Link { from: 7, to: 11, tokens: 9_000., t0: 0.65, t1: 0.85 },
    Link { from: 8, to: 9, tokens: 56_600., t0: 0.35, t1: 0.90 },
    Link { from: 8, to: 10, tokens: 6_000., t0: 0.30, t1: 0.50 },
    Link { from: 8, to: 11, tokens: 10_000., t0: 0.70, t1: 0.88 },
];

#[derive(Clone, Copy)]
pub(super) struct CardBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub dim: bool,
    pub on: bool,
}

#[derive(Clone)]
struct Ribbon {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    w: f32,
    c0: u32,
    a0: f32,
    c1: u32,
    a1: f32,
    fill: f32,
    dim: f32,
    lit: f32,
    wave_mul: f32,
    reveal: f32,
    fade: f32,
}

#[derive(Clone)]
pub(super) struct FlowScene {
    pub w: f32,
    pub h: f32,
    pub cards: [CardBox; 12],
    pub shares: [f32; 24],
    pub cols: [(f32, f32); 3],
    ribbons: Vec<Ribbon>,
    wave: f32,
    band_lit: f32,
    period: f32,
    age: f32,
}

pub(super) struct Skin {
    pub clean: bool,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub picked: Hsla,
    pub track: Hsla,
    pub line: Hsla,
    pub card: Hsla,
    pub good: Hsla,
    pub good_bg: Hsla,
    pub bad: Hsla,
    pub bad_bg: Hsla,
    pub tip: Hsla,
    pub tip_ink: Hsla,
    pub tip_muted: Hsla,
    pub ink_u: u32,
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn ease(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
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

pub(super) fn pop(clean: bool, t: f32) -> f32 {
    if clean {
        ease(t, 0.32, 0.72, 0.24, 1.)
    } else {
        ease(t, 0.22, 1., 0.36, 1.)
    }
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}

fn inset(spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread)).inset()
}

pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}

pub(super) fn lift_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 2., 6., -2., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xdcdcdcff), shade(0., 4., 12., -4., 0x00000024)]
    }
}

pub(super) fn tag_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 8., 20., -8., 0x00000024), shade(0., 2., 6., -2., 0x0000000f)]
    } else {
        vec![shade(0., 10., 24., -10., 0x00000066)]
    }
}

pub(super) fn open_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 18., 40., -12., 0x00000038), shade(0., 4., 10., -4., 0x00000014)]
    } else {
        vec![shade(0., 0., 0., 1., 0xe8e8e8ff), shade(0., 20., 44., -14., 0x00000047)]
    }
}

pub(super) fn checked_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 1., 2., 0., 0x00000014), shade(0., 0., 0., 1., 0x0000000a)]
}

pub(super) fn skin(clean: bool) -> Skin {
    let good = hue(0x1e8a4fff);
    let good_bg = hue(0x5fc88a29);
    let bad = hue(0xc4320aff);
    let bad_bg = hue(0xf044381c);
    if clean {
        Skin {
            clean,
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x0000002e),
            picked: hue(0x0000000f),
            track: hue(0x0000000d),
            line: hue(0x0000000f),
            card: hue(0xffffffff),
            good,
            good_bg,
            bad,
            bad_bg,
            tip: hue(0xffffffff),
            tip_ink: hue(0x000000e0),
            tip_muted: hue(0x00000073),
            ink_u: 0x000000e0,
        }
    } else {
        Skin {
            clean,
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x5c5c5cff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xd4d4d4ff),
            picked: hue(0xecececff),
            track: hue(0xf2f2f2ff),
            line: hue(0xe8e8e8ff),
            card: hue(0xffffffff),
            good,
            good_bg,
            bad,
            bad_bg,
            tip: hue(0x171717ff),
            tip_ink: hue(0xffffffff),
            tip_muted: hue(0xffffff9e),
            ink_u: 0x171717ff,
        }
    }
}

pub(super) fn tint(color: u32, alpha: f32) -> u32 {
    let a = ((color & 255) as f32 / 255. * alpha.clamp(0., 1.) * 255.).round() as u32;
    (color & 0xffff_ff00) | a.min(255)
}

pub(super) fn fmt_count(value: f32) -> String {
    let t = value.max(0.).round() as i64;
    if t < 1_000 {
        t.to_string()
    } else if t < 99_950 {
        format!("{:.1}K", t as f64 / 1e3)
    } else if t < 999_500 {
        format!("{}K", (t as f64 / 1e3).round() as i64)
    } else if t < 999_950_000 {
        format!("{:.1}M", t as f64 / 1e6)
    } else {
        format!("{:.1}B", t as f64 / 1e9)
    }
}

pub(super) fn fmt_compact(value: f32) -> String {
    let t = value.max(0.).round() as i64;
    if (1_000..1_000_000).contains(&t) {
        format!("{}K", (t as f64 / 1e3).round() as i64)
    } else {
        fmt_count(value)
    }
}

pub(super) fn fmt_money(value: f32) -> String {
    let t = value.max(0.) as f64;
    if t == 0. {
        "$0".into()
    } else if t < 0.01 {
        "<$0.01".into()
    } else if t < 100. {
        format!("${t:.2}")
    } else if t < 10_000. {
        format!("${}", grouped(t.round() as i64))
    } else if t < 1_000_000. {
        format!("${}K", trim_tenth(t / 1e3))
    } else {
        format!("${}M", trim_tenth(t / 1e6))
    }
}

pub(super) fn fmt_exact(value: f32) -> String {
    let t = value.max(0.) as f64;
    if t < 99.995 { format!("${t:.2}") } else { fmt_money(value) }
}

pub(super) fn fmt_rate(price: f32) -> String {
    let t = price as f64 / 1e3;
    if t <= 0. {
        "–".into()
    } else if t < 1e-4 {
        "<$0.0001".into()
    } else if t < 0.01 {
        format!("${t:.4}")
    } else {
        format!("${t:.3}")
    }
}

pub(super) fn fmt_share(value: f32) -> String {
    if !value.is_finite() || value <= 0. {
        "0%".into()
    } else if value < 0.01 {
        "<1%".into()
    } else {
        format!("{}%", (value * 100.).round() as i64)
    }
}

fn trim_tenth(value: f64) -> String {
    format!("{value:.1}").trim_end_matches(".0").to_string()
}

fn grouped(n: i64) -> String {
    let digits = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let body: String = out.chars().rev().collect();
    if n < 0 { format!("-{body}") } else { body }
}

pub(super) fn targets(progress: f32) -> ([f32; 24], [f32; 24]) {
    let mut tok = [0.; 24];
    let mut usd = [0.; 24];
    for (i, link) in LINK.iter().enumerate() {
        let grown = grown(link, progress);
        tok[i] = grown;
        usd[i] = grown * model_price(link) / 1e6;
    }
    (tok, usd)
}

fn grown(link: &Link, progress: f32) -> f32 {
    let span = link.t1 - link.t0;
    let t = if span <= 0. { 1. } else { ((progress - link.t0) / span).clamp(0., 1.) };
    (link.tokens * (1. - (1. - t) * (1. - t))).round()
}

fn model_price(link: &Link) -> f32 {
    let from = &NODES[link.from as usize];
    if from.col == 1 { from.price } else { NODES[link.to as usize].price }
}

pub(super) fn node_value(node: usize, values: &[f32; 24]) -> f32 {
    let mut incoming = 0.;
    let mut outgoing = 0.;
    for (i, link) in LINK.iter().enumerate() {
        if link.to as usize == node {
            incoming += values[i];
        }
        if link.from as usize == node {
            outgoing += values[i];
        }
    }
    incoming.max(outgoing)
}

pub(super) fn side_max(values: &[f32; 24]) -> f32 {
    let mut left = 0.;
    let mut right = 0.;
    for (i, link) in LINK.iter().enumerate() {
        if NODES[link.from as usize].col == 0 {
            left += values[i];
        } else {
            right += values[i];
        }
    }
    left.max(right)
}

fn mix_share(tok: &[f32; 24], usd: &[f32; 24], rtok: f32, rusd: f32, mix: f32) -> [f32; 24] {
    let lt = side_max(tok).max(rtok).max(1e-6);
    let ut = side_max(usd).max(rusd).max(1e-6);
    let mut share = [0.; 24];
    for i in 0..24 {
        share[i] = tok[i] / lt * (1. - mix) + usd[i] / ut * mix;
    }
    share
}

pub(super) fn layout(
    clean: bool,
    tok: &[f32; 24],
    usd: &[f32; 24],
    rtok: f32,
    rusd: f32,
    mix: f32,
    born: &[f32; 24],
    clock: f32,
    wave_age: f32,
    hot: Option<u8>,
    streaming: bool,
) -> FlowScene {
    let j = mix_share(tok, usd, rtok, rusd, mix);
    let chart_w = if clean { 768. } else { 764. };
    let reserve = if clean { 0. } else { 26. };
    let origin = if clean { 6. } else { 32. };
    let mut body = 400.0_f32;
    for (col, nodes) in COL_OF.iter().enumerate() {
        let min_h = if col == 1 { 72. } else { 64. };
        let count = nodes.len() as f32;
        let span = count * min_h + (count - 1.0_f32).max(0.0_f32) * GAP + BASE + 72.;
        body = body.max(span);
    }
    let vt = body - BASE;
    let mut weights = [1.; 3];
    for (col, nodes) in COL_OF.iter().enumerate() {
        let sum: f32 = nodes.iter().map(|&node| node_value(node, &j)).sum();
        if sum > 0. {
            weights[col] = 1. / sum;
        }
    }
    let heights_at = |scale: f32| -> [f32; 12] {
        let mut height = [0.; 12];
        for node in 0..12 {
            let col = NODES[node].col as usize;
            let raw = node_value(node, &j) * weights[col] * scale + BASE;
            let min_h = if col == 1 { 72. } else { 64. };
            let max_h = if col == 1 { 132. } else { 96. };
            height[node] = raw.clamp(min_h, max_h);
        }
        height
    };
    let span = |height: &[f32; 12], col: usize| -> f32 {
        let nodes = COL_OF[col];
        let count = COL_OF[col].len() as f32;
        nodes.iter().map(|&node| height[node]).sum::<f32>() + GAP * (count - 1.).max(0.)
    };
    let fits = |scale: f32| -> bool {
        let height = heights_at(scale);
        (0..3).all(|col| span(&height, col) <= vt + 0.01)
    };
    let mut scale = vt * 0.5;
    for node in 0..12 {
        let mass = node_value(node, &j);
        if mass <= 0. {
            continue;
        }
        let col = NODES[node].col as usize;
        let max_h = if col == 1 { 132. } else { 96. };
        scale = scale.min((max_h - BASE) / (mass * weights[col]));
    }
    if scale > 0. && !fits(scale) {
        let mut lo = 0.;
        let mut hi = scale;
        for _ in 0..24 {
            let mid = (lo + hi) * 0.5;
            if fits(mid) { lo = mid; } else { hi = mid; }
        }
        scale = lo;
    }
    let height = heights_at(scale);
    let mid = ((chart_w - MODEL_W) / 2.).round();
    let xs = [0., mid, chart_w - SIDE];
    let ws = [SIDE, MODEL_W, SIDE];
    let mut cards = [CardBox { x: 0., y: 0., w: 0., h: 0., dim: false, on: false }; 12];
    for (col, nodes) in COL_OF.iter().enumerate() {
        let used = span(&height, col);
        let mut y = origin + (vt - used).max(0.) / 2.;
        for &node in *nodes {
            cards[node] = CardBox { x: xs[col], y, w: ws[col], h: height[node], dim: false, on: false };
            y += height[node] + GAP;
        }
    }
    let content = (0..3).map(|col| span(&height, col)).fold(0., f32::max);
    let shrink = (vt - content).max(0.);
    for card in &mut cards {
        card.y -= shrink / 2.;
    }
    let chart_h = (reserve + body - shrink).ceil();
    let gain = flow_gain(hot, &j);
    for node in 0..12 {
        let linked = LINK.iter().enumerate().any(|(i, link)| {
            (link.from as usize == node || link.to as usize == node) && gain[i] > 0.
        });
        let hot_node = hot.map(|value| value as usize);
        cards[node].on = hot_node == Some(node);
        cards[node].dim = hot_node.is_some() && hot_node != Some(node) && !linked;
    }
    let mut y0 = [0.; 24];
    let mut y1 = [0.; 24];
    for node in 0..12 {
        let mut outgoing: Vec<usize> = (0..24).filter(|&i| LINK[i].from as usize == node).collect();
        outgoing.sort_by(|&a, &b| center(&cards, LINK[a].to as usize).total_cmp(&center(&cards, LINK[b].to as usize)));
        let mut y = cards[node].y + (cards[node].h - outgoing.iter().map(|&i| j[i]).sum::<f32>() * scale).max(0.) / 2.;
        for i in outgoing {
            y0[i] = y;
            y += j[i] * scale;
        }
        let mut incoming: Vec<usize> = (0..24).filter(|&i| LINK[i].to as usize == node).collect();
        incoming.sort_by(|&a, &b| center(&cards, LINK[a].from as usize).total_cmp(&center(&cards, LINK[b].from as usize)));
        y = cards[node].y + (cards[node].h - incoming.iter().map(|&i| j[i]).sum::<f32>() * scale).max(0.) / 2.;
        for i in incoming {
            y1[i] = y;
            y += j[i] * scale;
        }
    }
    let band = if clean { 0.24 } else { 0.30 };
    let band_lit = if clean { 0.40 } else { 0.50 };
    let active = hot.is_some();
    let mut ribbons = Vec::new();
    for i in 0..24 {
        let w = j[i] * scale;
        if w < 0.05 {
            continue;
        }
        let from = LINK[i].from as usize;
        let to = LINK[i].to as usize;
        let (reveal, fade) = reveal_of(born[i], clock, clean);
        let k = gain[i];
        let (fill, dim) = if !active {
            (band, 1.)
        } else if k >= 1. {
            (band_lit, 1.)
        } else {
            (band, 0.22)
        };
        ribbons.push(Ribbon {
            x0: cards[from].x + cards[from].w - 10.,
            y0: y0[i],
            x1: cards[to].x + 10.,
            y1: y1[i],
            w,
            c0: if NODES[from].col == 1 { NODES[to].color } else { NODES[from].color },
            a0: if NODES[from].col == 1 { 0.6 } else { 1. },
            c1: if NODES[to].col == 1 { NODES[from].color } else { NODES[to].color },
            a1: if NODES[to].col == 1 { 0.6 } else { 1. },
            fill,
            dim,
            lit: if active && k > 0. && k < 1. { w * k } else { 0. },
            wave_mul: if active && k <= 0. { 0.15 } else { 1. },
            reveal,
            fade,
        });
    }
    FlowScene {
        w: chart_w,
        h: chart_h,
        cards,
        shares: j,
        cols: [(0., SIDE), (mid, MODEL_W), (chart_w - SIDE, SIDE)],
        ribbons,
        wave: if clean { 0.42 } else { 0.50 },
        band_lit,
        period: if streaming { 3.8 } else { 7. },
        age: wave_age,
    }
}

fn center(cards: &[CardBox; 12], node: usize) -> f32 {
    cards[node].y + cards[node].h * 0.5
}

fn reveal_of(born: f32, clock: f32, clean: bool) -> (f32, f32) {
    if born < 0. {
        return (0., 0.);
    }
    let eased = pop(clean, ((clock - born) / 1.1).clamp(0., 1.));
    (eased, 0.3 + 0.7 * eased)
}

fn flow_gain(hot: Option<u8>, j: &[f32; 24]) -> [f32; 24] {
    let mut gain = [0.; 24];
    let Some(hot) = hot else { return gain };
    let hot = hot as usize;
    let col = NODES[hot].col;
    if col == 1 {
        for (i, link) in LINK.iter().enumerate() {
            if link.from as usize == hot || link.to as usize == hot {
                gain[i] = 1.;
            }
        }
        return gain;
    }
    if col == 0 {
        for (i, link) in LINK.iter().enumerate() {
            if link.from as usize != hot {
                continue;
            }
            gain[i] = 1.;
            let model = link.to as usize;
            let share = portion(j[i], mass(model, j, true));
            for (n, down) in LINK.iter().enumerate() {
                if down.from as usize == model {
                    gain[n] = (gain[n] + share).min(1.);
                }
            }
        }
    } else {
        for (i, link) in LINK.iter().enumerate() {
            if link.to as usize != hot {
                continue;
            }
            gain[i] = 1.;
            let model = link.from as usize;
            let share = portion(j[i], mass(model, j, false));
            for (n, up) in LINK.iter().enumerate() {
                if up.to as usize == model {
                    gain[n] = (gain[n] + share).min(1.);
                }
            }
        }
    }
    gain
}

fn mass(node: usize, j: &[f32; 24], incoming: bool) -> f32 {
    LINK.iter().enumerate().filter(|(_, link)| {
        if incoming { link.to as usize == node } else { link.from as usize == node }
    }).map(|(i, _)| j[i]).sum()
}

fn portion(part: f32, whole: f32) -> f32 {
    if whole > 0. { (part / whole).min(1.) } else { 0. }
}

pub(super) fn bands(scene: FlowScene) -> AnyElement {
    canvas(|_, _, _| {}, move |bounds, _, window, _| paint_scene(&scene, bounds.origin, window))
        .absolute()
        .inset_0()
        .into_any_element()
}

fn paint_scene(scene: &FlowScene, origin: Point<Pixels>, window: &mut Window) {
    for ribbon in &scene.ribbons {
        if ribbon.w < 0.05 || ribbon.reveal < 0.01 {
            continue;
        }
        fill_ribbon(origin, ribbon, ribbon.w, ribbon.fill * ribbon.dim, true, scene, window);
        if ribbon.lit > 0. {
            fill_ribbon(origin, ribbon, ribbon.lit, scene.band_lit, false, scene, window);
        }
    }
}

fn fill_ribbon(
    origin: Point<Pixels>,
    ribbon: &Ribbon,
    thick: f32,
    fill: f32,
    wave: bool,
    scene: &FlowScene,
    window: &mut Window,
) {
    let steps = 12;
    for step in 0..steps {
        let t0 = ribbon.reveal * step as f32 / steps as f32;
        let t1 = ribbon.reveal * (step + 1) as f32 / steps as f32;
        let (x0, y0) = curve(ribbon.x0, ribbon.y0, ribbon.x1, ribbon.y1, t0);
        let (x1, y1) = curve(ribbon.x0, ribbon.y0, ribbon.x1, ribbon.y1, t1);
        let (r, g, b, stop) = mix_stop(ribbon, (t0 + t1) * 0.5);
        let mut alpha = stop * fill * ribbon.fade;
        if wave {
            let mask = wave_mask((x0 + x1) * 0.5, scene.w, scene.period, scene.age);
            alpha += stop * scene.wave * mask * ribbon.wave_mul * ribbon.fade;
        }
        let alpha = alpha.clamp(0., 1.);
        if alpha < 0.004 {
            continue;
        }
        let mut path = PathBuilder::fill();
        path.move_to(at(origin, x0, y0));
        path.line_to(at(origin, x1, y1));
        path.line_to(at(origin, x1, y1 + thick));
        path.line_to(at(origin, x0, y0 + thick));
        path.close();
        paint(path, hue(pack(r, g, b, alpha)), window);
    }
}

fn curve(x0: f32, y0: f32, x1: f32, y1: f32, t: f32) -> (f32, f32) {
    let bend = (x1 - x0) * 0.5;
    let u = 1. - t;
    let b0 = u * u * u;
    let b1 = 3. * u * u * t;
    let b2 = 3. * u * t * t;
    let b3 = t * t * t;
    (b0 * x0 + b1 * (x0 + bend) + b2 * (x1 - bend) + b3 * x1, b0 * y0 + b1 * y0 + b2 * y1 + b3 * y1)
}

fn mix_stop(ribbon: &Ribbon, t: f32) -> (f32, f32, f32, f32) {
    let (r0, g0, b0, _) = channels(ribbon.c0);
    let (r1, g1, b1, _) = channels(ribbon.c1);
    (r0 + (r1 - r0) * t, g0 + (g1 - g0) * t, b0 + (b1 - b0) * t, ribbon.a0 + (ribbon.a1 - ribbon.a0) * t)
}

fn wave_mask(x: f32, width: f32, period: f32, age: f32) -> f32 {
    let span = (width * 0.42).round();
    if span < 1. || period <= 0. {
        return 0.;
    }
    let mut mask = 0.;
    let travel = width + span;
    for offset in [0., 0.5] {
        let t = (age / period + offset).rem_euclid(1.);
        let x0 = -span + t * travel;
        let u = (x - x0) / span;
        if (0. .. 1.).contains(&u) {
            let sample = if u < 0.55 { u / 0.55 } else { (1. - u) / 0.45 };
            mask += sample * (1. - mask);
        }
    }
    mask
}

fn channels(color: u32) -> (f32, f32, f32, f32) {
    (((color >> 24) & 255) as f32 / 255., ((color >> 16) & 255) as f32 / 255., ((color >> 8) & 255) as f32 / 255., (color & 255) as f32 / 255.)
}

fn pack(r: f32, g: f32, b: f32, a: f32) -> u32 {
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    (byte(r) << 24) | (byte(g) << 16) | (byte(b) << 8) | byte(a)
}

fn at(origin: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(px(origin.x.as_f32() + x), px(origin.y.as_f32() + y))
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub(super) fn head_mark(busy: bool, elapsed: f32) -> AnyElement {
    pixels(0x0060e2c7, busy, elapsed, false)
}

pub(super) fn mark(kind: Kind, list: bool, busy: bool, elapsed: f32, ink: u32) -> AnyElement {
    match kind {
        Kind::User => slot(pixels(ink, false, 0., true)),
        Kind::Agent => slot(pixels(0x0190feff, busy, elapsed, false)),
        Kind::File => slot(svg_wh(DOC_SVG, 16., 20.)),
        Kind::System => slot(svg_icon(GEAR_SVG, 16.)),
        Kind::Memory => slot(svg_icon(BRAIN_SVG, 16.)),
        Kind::Tool => slot(svg_icon(WRENCH_SVG, 16.)),
        Kind::Done => slot(svg_icon(DONE_SVG, 16.)),
        Kind::Retry => slot(svg_icon(RETRY_SVG, 16.)),
        Kind::Waste => slot(svg_icon(CANCEL_SVG, 16.)),
        Kind::Sonnet => logo(CLAUDE_SVG, list),
        Kind::Gpt => logo(OPENAI_SVG, list),
        Kind::Flash => logo(GEMINI_SVG, list),
    }
}

pub(super) fn apps(muted: Hsla) -> AnyElement {
    div()
        .flex()
        .items_center()
        .flex_none()
        .child(chip(GITHUB_SVG, true))
        .child(chip(LINEAR_SVG, false))
        .child(chip(NOTION_SVG, false))
        .child(div().ml(px(3.)).text_size(px(11.)).font_weight(FontWeight::MEDIUM).line_height(px(20.)).text_color(muted).child("+6"))
        .into_any_element()
}

fn pixels(color: u32, busy: bool, elapsed: f32, solid: bool) -> AnyElement {
    const ON: [bool; 9] = [true, false, true, true, true, true, false, true, false];
    const DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
    let mut mark = div().relative().size(px(16.)).flex_none();
    for i in 0..9 {
        if !solid && !ON[i] {
            continue;
        }
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        mark = mark.child(
            div()
                .absolute()
                .left(px(2. + col * 4.5))
                .top(px(2. + row * 4.5))
                .size(px(3.))
                .rounded(px(0.75))
                .bg(hue(color))
                .opacity(if busy { pixel_wave(elapsed, DELAY[i]) } else { 1. }),
        );
    }
    mark.into_any_element()
}

fn pixel_wave(elapsed: f32, delay: f32) -> f32 {
    if elapsed < delay {
        return 1.;
    }
    let p = ((elapsed - delay) / 1_200.).fract();
    let (u, from, to) = if p < 0.5 { (p / 0.5, 1., 0.2) } else { ((p - 0.5) / 0.5, 0.2, 1.) };
    from + (to - from) * ease(u, 0.42, 0., 0.58, 1.)
}

fn slot(child: AnyElement) -> AnyElement {
    div().w(px(18.)).h(px(20.)).flex_none().flex().items_center().justify_center().child(child).into_any_element()
}

fn logo(data: &'static str, list: bool) -> AnyElement {
    let tile = if list { 18. } else { 24. };
    let radius = if list { 5. } else { 6. };
    let glyph = if list { 11. } else { 14. };
    div()
        .size(px(tile))
        .flex_none()
        .rounded(px(radius))
        .bg(hue(0xffffffff))
        .flex()
        .items_center()
        .justify_center()
        .shadow(vec![inset(0.5, 0x0000001a), shade(0., 1., 1., 0., 0x0000000a)])
        .child(svg_icon(data, glyph))
        .into_any_element()
}

fn chip(data: &'static str, first: bool) -> AnyElement {
    let mut tile = div()
        .size(px(16.))
        .flex_none()
        .rounded(px(4.5))
        .bg(hue(0xffffffff))
        .flex()
        .items_center()
        .justify_center()
        .shadow(vec![shade(0., 0., 0., 1.5, 0xffffffff), inset(0.5, 0x0000001a)]);
    if !first {
        tile = tile.ml(px(-4.));
    }
    tile.child(svg_icon(data, 10.)).into_any_element()
}

fn svg_icon(data: &'static str, size: f32) -> AnyElement {
    svg().data(data.as_bytes()).size(px(size)).flex_none().into_any_element()
}

fn svg_wh(data: &'static str, w: f32, h: f32) -> AnyElement {
    svg().data(data.as_bytes()).w(px(w)).h(px(h)).flex_none().into_any_element()
}

const GEAR_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M15.5 12C15.5 13.933 13.933 15.5 12 15.5C10.067 15.5 8.5 13.933 8.5 12C8.5 10.067 10.067 8.5 12 8.5C13.933 8.5 15.5 10.067 15.5 12Z" fill="none" stroke="#a651f0" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><path d="M21.011 14.0965C21.5329 13.9558 21.7939 13.8854 21.8969 13.7508C22 13.6163 22 13.3998 22 12.9669V11.0332C22 10.6003 22 10.3838 21.8969 10.2493C21.7938 10.1147 21.5329 10.0443 21.011 9.90358C19.0606 9.37759 17.8399 7.33851 18.3433 5.40087C18.4817 4.86799 18.5509 4.60156 18.4848 4.44529C18.4187 4.28902 18.2291 4.18134 17.8497 3.96596L16.125 2.98673C15.7528 2.77539 15.5667 2.66972 15.3997 2.69222C15.2326 2.71472 15.0442 2.90273 14.6672 3.27873C13.208 4.73448 10.7936 4.73442 9.33434 3.27864C8.95743 2.90263 8.76898 2.71463 8.60193 2.69212C8.43489 2.66962 8.24877 2.77529 7.87653 2.98663L6.15184 3.96587C5.77253 4.18123 5.58287 4.28891 5.51678 4.44515C5.45068 4.6014 5.51987 4.86787 5.65825 5.4008C6.16137 7.3385 4.93972 9.37763 2.98902 9.9036C2.46712 10.0443 2.20617 10.1147 2.10308 10.2492C2 10.3838 2 10.6003 2 11.0332V12.9669C2 13.3998 2 13.6163 2.10308 13.7508C2.20615 13.8854 2.46711 13.9558 2.98902 14.0965C4.9394 14.6225 6.16008 16.6616 5.65672 18.5992C5.51829 19.1321 5.44907 19.3985 5.51516 19.5548C5.58126 19.7111 5.77092 19.8188 6.15025 20.0341L7.87495 21.0134C8.24721 21.2247 8.43334 21.3304 8.6004 21.3079C8.76746 21.2854 8.95588 21.0973 9.33271 20.7213C10.7927 19.2644 13.2088 19.2643 14.6689 20.7212C15.0457 21.0973 15.2341 21.2853 15.4012 21.3078C15.5682 21.3303 15.7544 21.2246 16.1266 21.0133L17.8513 20.034C18.2307 19.8187 18.4204 19.711 18.4864 19.5547C18.5525 19.3984 18.4833 19.132 18.3448 18.5991C17.8412 16.6616 19.0609 14.6226 21.011 14.0965Z" fill="none" stroke="#a651f0" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const BRAIN_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M16.998 7.12652C17.3182 7.04393 17.654 7 18 7C20.2091 7 22 8.79086 22 11C22 13.2091 20.2091 15 18 15C17.6451 15 17.3009 14.9538 16.9733 14.867M16.998 7.12652C16.9993 7.08451 17 7.04233 17 7C17 4.79086 15.2091 3 13 3C11.0824 3 9.47994 4.34939 9.09041 6.15043M16.998 7.12652C16.9769 7.80763 16.7854 8.44584 16.4649 9M16.9733 14.867C16.9909 14.7472 17 14.6247 17 14.5C17 13.2905 16.1411 12.2816 15 12.05M16.9733 14.867C16.7957 16.0737 15.756 17 14.5 17H14C11.7909 17 10 18.7909 10 21M9.09041 6.15043C8.74377 6.05243 8.37801 6 8 6C5.79086 6 4 7.79086 4 10C4 10.3886 4.05542 10.7643 4.15878 11.1195M9.09041 6.15043C10.1015 6.43625 10.9498 7.10965 11.4649 8M4.15878 11.1195C2.9114 11.4832 2 12.6352 2 14C2 15.6569 3.34315 17 5 17C6.30622 17 7.41746 16.1652 7.82929 15M4.15878 11.1195C4.24921 11.4303 4.37632 11.7255 4.53513 12" fill="none" stroke="#14b3f0" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><path d="M11.8361 11.7435C11.3257 12.2353 10.453 12.3202 9.70713 11.9008C8.9612 11.4814 8.58031 10.6917 8.73535 10" fill="none" stroke="#14b3f0" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const WRENCH_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M20.3584 13.3567C19.1689 14.546 16.9308 14.4998 13.4992 14.4998C11.2914 14.4998 9.50138 12.7071 9.50024 10.4993C9.50024 7.07001 9.454 4.83065 10.6435 3.64138C11.8329 2.45212 12.3583 2.50027 17.6274 2.50027C18.1366 2.49809 18.3929 3.11389 18.0329 3.47394L15.3199 6.18714C14.6313 6.87582 14.6294 7.99233 15.3181 8.68092C16.0068 9.36952 17.1234 9.36959 17.8122 8.68109L20.5259 5.96855C20.886 5.60859 21.5019 5.86483 21.4997 6.37395C21.4997 11.6422 21.5479 12.1675 20.3584 13.3567Z" fill="none" stroke="#13b3a0" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><path d="M13.5 14.5L7.32842 20.6716C6.22386 21.7761 4.433 21.7761 3.32843 20.6716C2.22386 19.567 2.22386 17.7761 3.32843 16.6716L9.5 10.5" fill="none" stroke="#13b3a0" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><path d="M5.50896 18.5H5.5" fill="none" stroke="#13b3a0" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const DONE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M22 12C22 6.47715 17.5228 2 12 2C6.47715 2 2 6.47715 2 12C2 17.5228 6.47715 22 12 22C17.5228 22 22 17.5228 22 12Z" fill="none" stroke="#5fc88a" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><path d="M8 12.5L10.5 15L16 9" fill="none" stroke="#5fc88a" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const RETRY_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M16.3884 3L17.3913 3.97574C17.8393 4.41165 18.0633 4.62961 17.9844 4.81481C17.9056 5 17.5888 5 16.9552 5H9.19422C5.22096 5 2 8.13401 2 12C2 13.4872 2.47668 14.8662 3.2895 16" fill="none" stroke="#f28a2e" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><path d="M7.61156 21L6.60875 20.0243C6.16074 19.5883 5.93673 19.3704 6.01557 19.1852C6.09441 19 6.4112 19 7.04478 19H14.8058C18.779 19 22 15.866 22 12C22 10.5128 21.5233 9.13383 20.7105 8" fill="none" stroke="#f28a2e" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const CANCEL_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M22 12C22 6.47715 17.5228 2 12 2C6.47715 2 2 6.47715 2 12C2 17.5228 6.47715 22 12 22C17.5228 22 22 17.5228 22 12Z" fill="none" stroke="#f04438" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><path d="M14.9994 15L9 9M9.00064 15L15 9" fill="none" stroke="#f04438" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const DOC_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 20"><path d="M3 1.25h6.6l4.15 4.15V17.5a1.25 1.25 0 0 1-1.25 1.25H3A1.25 1.25 0 0 1 1.75 17.5v-15A1.25 1.25 0 0 1 3 1.25Z" fill="#ffffff" stroke="rgba(0,0,0,0.2)" stroke-width="0.75"/><path d="M9.6 1.25v3.2a.95.95 0 0 0 .95.95h3.2" fill="#ececef" stroke="rgba(0,0,0,0.2)" stroke-width="0.75" stroke-linejoin="round"/><text x="7.75" y="15.6" text-anchor="middle" font-size="4.4" font-weight="700" fill="#c4320a" font-family="Inter">PDF</text></svg>"##;
const CLAUDE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 1200"><path fill="#D97757" d="M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z"/></svg>"##;
const OPENAI_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#000000" d="M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z"/></svg>"##;
const GEMINI_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><defs><linearGradient id="gm" x1="0" y1="24" x2="24" y2="0" gradientUnits="userSpaceOnUse"><stop stop-color="#1C7DFF"/><stop offset="0.52" stop-color="#1C69FF"/><stop offset="1" stop-color="#B04DFF"/></linearGradient></defs><path fill="url(#gm)" d="M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81"/></svg>"##;
const GITHUB_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#000000" d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"/></svg>"##;
const LINEAR_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#5E6AD2" d="M2.886 4.18A11.982 11.982 0 0 1 11.99 0C18.624 0 24 5.376 24 12.009c0 3.64-1.62 6.903-4.18 9.105L2.887 4.18ZM1.817 5.626l16.556 16.556c-.524.33-1.075.62-1.65.866L.951 7.277c.247-.575.537-1.126.866-1.65ZM.322 9.163l14.515 14.515c-.71.172-1.443.282-2.195.322L0 11.358a12 12 0 0 1 .322-2.195Zm-.17 4.862 9.823 9.824a12.02 12.02 0 0 1-9.824-9.824Z"/></svg>"##;
const NOTION_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#000000" d="M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z"/></svg>"##;
