//! Paint and layout for the Tool Access Map preview.
//!
//! Lines are sampled elbows. A growing prefix stands in for SVG dashoffset,
//! and a redrawn arc stands in for the spinning icon.

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(crate) const OUTER: f32 = 680.;
pub(crate) const TOOL_W: f32 = 130.;
pub(crate) const TOOL_H: f32 = 46.;
pub(crate) const CARD_W: f32 = 200.;
pub(crate) const CARD_H: f32 = 87.;
pub(crate) const MAP_H: f32 = 306.;
pub(crate) const PANEL_H: f32 = 320.;

pub(crate) struct Skin {
    pub clean: bool,
    pub tray: u32,
    pub card: u32,
    pub strong: u32,
    pub ink: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub fill: u32,
    pub well: u32,
    pub accent: u32,
    pub used: u32,
    pub glint: u32,
    pub off: u32,
    pub rail: u32,
    pub line: u32,
    pub brand_bg: u32,
    pub brand_fg: u32,
    pub ok_bg: u32,
    pub ok_fg: u32,
    pub warn_bg: u32,
    pub warn_fg: u32,
    pub danger_bg: u32,
    pub danger_fg: u32,
    pub solid: u32,
    pub on_solid: u32,
    pub blocked_bg: u32,
    pub font: f32,
    pub sum: f32,
    pub sum_lh: f32,
    pub live_h: f32,
    pub live_font: f32,
    pub live_radius: f32,
    pub live_pl: f32,
    pub live_pr: f32,
    pub tab_h: f32,
    pub tab_font: f32,
    pub tab_radius: f32,
    pub tab_pr: f32,
    pub av_tab: f32,
    pub av_tab_r: f32,
    pub status_h: f32,
    pub status_font: f32,
    pub status_radius: f32,
    pub status_px: f32,
    pub card_r: f32,
    pub tool_r: f32,
    pub tool_font: f32,
    pub badge_r: f32,
    pub badge_px: f32,
    pub chip_r: f32,
    pub chip_px: f32,
    pub btn_h: f32,
    pub btn_radius: f32,
    pub btn_px: f32,
    pub btn_pl: f32,
    pub head_pt: f32,
    pub head_px: f32,
    pub head_pb: f32,
}

impl Skin {
    pub(crate) fn title_w(&self) -> FontWeight {
        if self.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }
    }
    pub(crate) fn heavy(&self) -> FontWeight {
        if self.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }
    }
}

pub(crate) fn skin(clean: bool) -> Skin {
    if clean {
        Skin {
            clean,
            tray: 0x00000000,
            card: 0xffffffff,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            fill: 0x0000000d,
            well: 0x00000006,
            accent: 0x00000073,
            used: 0x83c7feff,
            glint: 0x4fb0feff,
            off: 0xd9d9dcff,
            rail: 0x00000021,
            line: 0x0000000f,
            brand_bg: 0x008ff519,
            brand_fg: 0x006dcbf2,
            ok_bg: 0x00a43319,
            ok_fg: 0x007d2ee0,
            warn_bg: 0xff9c0029,
            warn_fg: 0xb25e00ff,
            danger_bg: 0xf52b0018,
            danger_fg: 0xd72400da,
            solid: 0x000000e0,
            on_solid: 0xfcfcfcff,
            blocked_bg: 0x00000000,
            font: 13.,
            sum: 12.,
            sum_lh: 16.,
            live_h: 18.,
            live_font: 11.,
            live_radius: 4.,
            live_pl: 4.,
            live_pr: 6.,
            tab_h: 28.,
            tab_font: 12.,
            tab_radius: 7.,
            tab_pr: 10.,
            av_tab: 18.,
            av_tab_r: 5.,
            status_h: 18.,
            status_font: 11.,
            status_radius: 4.,
            status_px: 6.,
            card_r: 10.,
            tool_r: 9.,
            tool_font: 12.,
            badge_r: 4.,
            badge_px: 5.,
            chip_r: 4.,
            chip_px: 5.,
            btn_h: 28.,
            btn_radius: 6.,
            btn_px: 10.,
            btn_pl: 9.,
            head_pt: 0.,
            head_px: 2.,
            head_pb: 10.,
        }
    } else {
        Skin {
            clean,
            tray: 0xf0f0f0ff,
            card: 0xffffffff,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            faint: 0xb8b8b8ff,
            fill: 0xf2f2f2ff,
            well: 0xf7f7f7ff,
            accent: 0x4fb0feff,
            used: 0x83c7feff,
            glint: 0x4fb0feff,
            off: 0xd6d6d6ff,
            rail: 0xd6d6d6ff,
            line: 0xecececff,
            brand_bg: 0xeaf1ffff,
            brand_fg: 0x2f6bffff,
            ok_bg: 0xe8f6eeff,
            ok_fg: 0x1e8a4fff,
            warn_bg: 0xfff1e0ff,
            warn_fg: 0xb25e00ff,
            danger_bg: 0xfdeceaff,
            danger_fg: 0xc4320aff,
            solid: 0x171717ff,
            on_solid: 0xffffffff,
            blocked_bg: 0xf7f7f7ff,
            font: 14.,
            sum: 12.5,
            sum_lh: 18.,
            live_h: 20.,
            live_font: 11.5,
            live_radius: 999.,
            live_pl: 6.,
            live_pr: 8.,
            tab_h: 30.,
            tab_font: 13.,
            tab_radius: 999.,
            tab_pr: 12.,
            av_tab: 20.,
            av_tab_r: 999.,
            status_h: 20.,
            status_font: 11.5,
            status_radius: 999.,
            status_px: 8.,
            card_r: 12.,
            tool_r: 10.,
            tool_font: 13.,
            badge_r: 999.,
            badge_px: 6.,
            chip_r: 999.,
            chip_px: 6.,
            btn_h: 30.,
            btn_radius: 999.,
            btn_px: 12.,
            btn_pl: 10.,
            head_pt: 8.,
            head_px: 10.,
            head_pb: 10.,
        }
    }
}

pub(crate) fn stage_w(clean: bool) -> f32 {
    if clean { OUTER } else { OUTER - 20. }
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn mix(from: u32, to: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;
        ((a + (b - a) * t).round() as u32) << shift
    };
    ch(24) | ch(16) | ch(8) | ch(0)
}

fn layer(x: f32, y: f32, blur: f32, spread: f32, color: u32, inset: bool) -> BoxShadow {
    let mut shadow = BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread));
    if inset {
        shadow = shadow.inset();
    }
    shadow
}

pub(crate) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x0000000f, false), layer(0., 1., 1., -1., 0x0000001a, false), layer(0., 1., 2., 0., 0x0000000d, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0xecececff, false), layer(0., 1., 2., 0., 0x0000000a, false)]
    }
}

pub(crate) fn hover_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x0000001a, false), layer(0., 2., 6., -2., 0x0000001f, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0xe2e2e2ff, false), layer(0., 2., 6., -2., 0x0000001f, false)]
    }
}

pub(crate) fn off_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean { vec![layer(0., 0., 0., 0.5, 0x0000001a, false)] } else { vec![layer(0., 0., 0., 1., 0xecececff, false)] }
}

pub(crate) fn inset(color: u32) -> Vec<BoxShadow> {
    vec![layer(0., 0., 0., 0.5, color, true)]
}

pub(crate) fn curve(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(crate) fn curve_std(t: f32) -> f32 {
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

pub(crate) fn reveal(now: f32, delay: f32, dur: f32) -> f32 {
    if now <= delay { 0. } else { curve(((now - delay) / dur).clamp(0., 1.)) }
}

pub(crate) struct Slot {
    pub x: f32,
    pub y: f32,
    pub left: bool,
    pub k: usize,
    pub pts: Vec<(f32, f32)>,
    pub len: f32,
}

pub(crate) struct Place {
    pub stage_w: f32,
    pub card_x: f32,
    pub card_y: f32,
    pub cy: f32,
    pub slots: Vec<Slot>,
}

pub(crate) fn place(stage_w: f32) -> Place {
    let left_n = 5;
    let mut slots = Vec::with_capacity(9);
    for i in 0..9 {
        let left = i < left_n;
        let k = if left { i } else { i - left_n };
        let count = if left { left_n } else { 4 };
        let span = count as f32 * TOOL_H + (count - 1) as f32 * 12.;
        let y = (MAP_H - span) / 2. + k as f32 * 58.;
        let x = if left { 0. } else { stage_w - TOOL_W };
        let d = if left { TOOL_W } else { stage_w - TOOL_W };
        let f = if left { stage_w / 2. - CARD_W / 2. } else { stage_w / 2. + CARD_W / 2. };
        let pts = elbow(d, y + TOOL_H / 2., f, MAP_H / 2.);
        let len = length(&pts);
        slots.push(Slot { x, y, left, k, pts, len });
    }
    let card_x = stage_w / 2. - CARD_W / 2.;
    Place { stage_w, card_x, card_y: MAP_H / 2. - CARD_H / 2., cy: MAP_H / 2., slots }
}

fn elbow(d: f32, p: f32, f: f32, y: f32) -> Vec<(f32, f32)> {
    if (y - p).abs() < 1. {
        return vec![(d, p), (f, p)];
    }
    let m = ((d + f) / 2.).round();
    let h = (f - d).signum();
    let sg = (y - p).signum();
    let v = 8_f32.min((y - p).abs() / 2.).min((m - d).abs());
    let mut pts = Vec::new();
    segment(&mut pts, (d, p), (m - h * v, p), 6);
    bend(&mut pts, (m - h * v, p), (m, p), (m, p + sg * v), 8);
    segment(&mut pts, (m, p + sg * v), (m, y - sg * v), 8);
    bend(&mut pts, (m, y - sg * v), (m, y), (m + h * v, y), 8);
    segment(&mut pts, (m + h * v, y), (f, y), 6);
    pts
}

fn segment(pts: &mut Vec<(f32, f32)>, a: (f32, f32), b: (f32, f32), n: usize) {
    let start = usize::from(!pts.is_empty());
    for i in start..=n {
        let t = i as f32 / n as f32;
        pts.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
    }
}

fn bend(pts: &mut Vec<(f32, f32)>, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), n: usize) {
    let start = usize::from(!pts.is_empty());
    for i in start..=n {
        let t = i as f32 / n as f32;
        let u = 1. - t;
        pts.push((u * u * p0.0 + 2. * u * t * p1.0 + t * t * p2.0, u * u * p0.1 + 2. * u * t * p1.1 + t * t * p2.1));
    }
}

fn length(pts: &[(f32, f32)]) -> f32 {
    pts.windows(2).map(|w| dist(w[0], w[1])).sum()
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    (dx * dx + dy * dy).sqrt()
}

pub(crate) fn lines(place: &Place, grow: &[f32], linked: &[bool], running: &[bool], glint: &[f32], base_a: f32, joint_a: f32, sk: &Skin) -> AnyElement {
    let wires: Vec<(Vec<(f32, f32)>, f32, f32, bool, bool, f32)> = place
        .slots
        .iter()
        .enumerate()
        .map(|(i, slot)| {
            (
                slot.pts.clone(),
                slot.len,
                grow.get(i).copied().unwrap_or(1.),
                linked.get(i).copied().unwrap_or(false),
                running.get(i).copied().unwrap_or(false),
                glint.get(i).copied().unwrap_or(-1.),
            )
        })
        .collect();
    let left_on = place.slots.iter().enumerate().any(|(i, slot)| slot.left && linked.get(i).copied().unwrap_or(false));
    let right_on = place.slots.iter().enumerate().any(|(i, slot)| !slot.left && linked.get(i).copied().unwrap_or(false));
    let (stage_w, map_h, card_x, cy) = (place.stage_w, MAP_H, place.card_x, place.cy);
    let (used, glint_c, off, card) = (sk.used, sk.glint, sk.off, sk.card);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            for (pts, len, _, _, _, _) in &wires {
                dashes(origin, pts, *len, 1.5, hue(off).opacity(base_a), window);
            }
            for (pts, len, grown, on, _, _) in &wires {
                if *on && *grown > 0. {
                    stroke_span(origin, pts, 0., *len * *grown, 1.5, hue(used), true, window);
                }
            }
            for (frac, alpha) in [(0.28, 0.25), (0.16, 0.5), (0.07, 1.)] {
                for (pts, len, _, _, on, phase) in &wires {
                    if !*on || *phase < 0. {
                        continue;
                    }
                    let pos = 1. - *phase * 1.3;
                    let a = (pos.max(0.)) * *len;
                    let b = ((pos + frac).min(1.)) * *len;
                    if b > a + 0.4 {
                        stroke_span(origin, pts, a, b, 1.5, hue(glint_c).opacity(alpha), true, window);
                    }
                }
            }
            joint(origin, card_x, cy, left_on, joint_a, used, off, card, window);
            joint(origin, card_x + CARD_W, cy, right_on, joint_a, used, off, card, window);
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(0.))
    .w(px(stage_w))
    .h(px(map_h))
    .into_any_element()
}

fn joint(origin: Point<Pixels>, x: f32, y: f32, on: bool, alpha: f32, used: u32, off: u32, card: u32, window: &mut Window) {
    let c = at(origin, x, y);
    let mut fill = PathBuilder::fill();
    circle(&mut fill, c.x.as_f32(), c.y.as_f32(), 3.);
    paint(fill, hue(card).opacity(alpha), window);
    let mut ring = pen(1.5, true);
    circle(&mut ring, c.x.as_f32(), c.y.as_f32(), 3.);
    paint(ring, hue(if on { used } else { off }).opacity(alpha), window);
}

fn dashes(origin: Point<Pixels>, pts: &[(f32, f32)], len: f32, width: f32, color: Hsla, window: &mut Window) {
    if len < 1. {
        return;
    }
    let dash = len * 0.012;
    let gap = len * 0.024;
    let mut dist = 0.;
    while dist < len {
        stroke_span(origin, pts, dist, (dist + dash).min(len), width, color, false, window);
        dist += dash + gap;
    }
}

fn stroke_span(origin: Point<Pixels>, pts: &[(f32, f32)], a: f32, b: f32, width: f32, color: Hsla, round: bool, window: &mut Window) {
    let cum = cumulative(pts);
    let span = subpath(pts, &cum, a, b);
    if span.len() < 2 {
        return;
    }
    let mut path = pen(width, round);
    path.move_to(at(origin, span[0].0, span[0].1));
    for p in span.iter().skip(1) {
        path.line_to(at(origin, p.0, p.1));
    }
    paint(path, color, window);
}

fn cumulative(pts: &[(f32, f32)]) -> Vec<f32> {
    let mut cum = Vec::with_capacity(pts.len());
    let mut n = 0.;
    cum.push(0.);
    for w in pts.windows(2) {
        n += dist(w[0], w[1]);
        cum.push(n);
    }
    cum
}

fn subpath(pts: &[(f32, f32)], cum: &[f32], a: f32, b: f32) -> Vec<(f32, f32)> {
    if pts.len() < 2 || b <= a {
        return Vec::new();
    }
    let mut out = vec![at_dist(pts, cum, a)];
    for i in 1..pts.len() - 1 {
        if cum[i] > a && cum[i] < b {
            out.push(pts[i]);
        }
    }
    out.push(at_dist(pts, cum, b));
    out
}

fn at_dist(pts: &[(f32, f32)], cum: &[f32], d: f32) -> (f32, f32) {
    if d <= 0. {
        return pts[0];
    }
    let last = *cum.last().unwrap_or(&0.);
    if d >= last {
        return *pts.last().unwrap();
    }
    let i = cum.partition_point(|c| *c < d).saturating_sub(1).min(pts.len() - 2);
    let span = (cum[i + 1] - cum[i]).max(0.001);
    let t = (d - cum[i]) / span;
    (pts[i].0 + (pts[i + 1].0 - pts[i].0) * t, pts[i].1 + (pts[i + 1].1 - pts[i].1) * t)
}

fn at(origin: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(origin.x + px(x), origin.y + px(y))
}

fn pen(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if round {
        if let PathStyle::Stroke(style) = &mut path.style {
            style.line_cap = LineCap::Round;
            style.line_join = LineJoin::Round;
        }
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
    let k = r * 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k), p(cx + k, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k, cy + r), p(cx - r, cy + k));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k), p(cx - k, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k, cy - r), p(cx + r, cy - k));
    path.close();
}

fn ellipse(path: &mut PathBuilder, cx: f32, cy: f32, rx: f32, ry: f32) {
    let kx = rx * 0.55228475;
    let ky = ry * 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(cx + rx, cy));
    path.cubic_bezier_to(p(cx, cy + ry), p(cx + rx, cy + ky), p(cx + kx, cy + ry));
    path.cubic_bezier_to(p(cx - rx, cy), p(cx - kx, cy + ry), p(cx - rx, cy + ky));
    path.cubic_bezier_to(p(cx, cy - ry), p(cx - rx, cy - ky), p(cx - kx, cy - ry));
    path.cubic_bezier_to(p(cx + rx, cy), p(cx + kx, cy - ry), p(cx + rx, cy - ky));
    path.close();
}

fn round_rect(path: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.55228475;
    let p = |a: f32, b: f32| point(px(a), px(b));
    path.move_to(p(x + r, y));
    path.line_to(p(x + w - r, y));
    path.cubic_bezier_to(p(x + w, y + r), p(x + w - r + k, y), p(x + w, y + r - k));
    path.line_to(p(x + w, y + h - r));
    path.cubic_bezier_to(p(x + w - r, y + h), p(x + w, y + h - r + k), p(x + w - r + k, y + h));
    path.line_to(p(x + r, y + h));
    path.cubic_bezier_to(p(x, y + h - r), p(x + r - k, y + h), p(x, y + h - r + k));
    path.line_to(p(x, y + r));
    path.cubic_bezier_to(p(x + r, y), p(x, y + r - k), p(x + r - k, y));
    path.close();
}

#[derive(Clone, Copy)]
pub(crate) enum Mark {
    Nodes,
    Claude,
    Gpt,
    Gemini,
    Web,
    Notion,
    Slack,
    Hubspot,
    Db,
    Github,
    Terminal,
    Stripe,
    Figma,
    Check,
    Warn,
    Chevron,
    Replay,
}

pub(crate) fn mark(kind: Mark, size: f32, ink: Hsla) -> AnyElement {
    canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_mark(kind, ink, bounds, window)).size(px(size)).flex_shrink_0().into_any_element()
}

pub(crate) fn spinner(size: f32, phase: f32, color: Hsla) -> AnyElement {
    canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_spin(bounds, phase, color, window)).size(px(size)).flex_shrink_0().into_any_element()
}

fn paint_spin(bounds: Bounds<Pixels>, phase: f32, color: Hsla, window: &mut Window) {
    let s = bounds.size.width.as_f32() / 24.;
    let (ox, oy) = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
    arc(window, ox, oy, s, 12., 12., 8.5, 0., std::f32::consts::TAU, 3., color.opacity(0.25));
    let a0 = -std::f32::consts::PI * 0.5 + phase * std::f32::consts::TAU;
    arc(window, ox, oy, s, 12., 12., 8.5, a0, a0 + std::f32::consts::PI * 0.5, 3., color);
}

fn paint_mark(kind: Mark, ink: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let vb = if matches!(kind, Mark::Nodes) { 16. } else { 24. };
    let s = bounds.size.width.as_f32() / vb;
    let (ox, oy) = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
    match kind {
        Mark::Nodes => nodes(window, ox, oy, s, ink),
        Mark::Claude => lobes(window, ox, oy, s, hue(0xd97757ff)),
        Mark::Gpt => flower(window, ox, oy, s, ink),
        Mark::Gemini => star(window, ox, oy, s, hue(0x1c69ffff)),
        Mark::Web => search(window, ox, oy, s),
        Mark::Notion => letter_n(window, ox, oy, s, ink),
        Mark::Slack => slack(window, ox, oy, s),
        Mark::Hubspot => hub(window, ox, oy, s),
        Mark::Db => cylinder(window, ox, oy, s),
        Mark::Github => cat(window, ox, oy, s, ink),
        Mark::Terminal => shell(window, ox, oy, s, ink),
        Mark::Stripe => stripe(window, ox, oy, s),
        Mark::Figma => figma(window, ox, oy, s),
        Mark::Check => check(window, ox, oy, s, ink),
        Mark::Warn => warn(window, ox, oy, s, ink),
        Mark::Chevron => chevron(window, ox, oy, s, ink),
        Mark::Replay => replay(window, ox, oy, s, ink),
    }
}

fn disc(window: &mut Window, ox: f32, oy: f32, s: f32, x: f32, y: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    circle(&mut path, ox + x * s, oy + y * s, r * s);
    paint(path, color, window);
}

fn line(window: &mut Window, ox: f32, oy: f32, s: f32, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, color: Hsla) {
    let mut path = pen(width * s, true);
    path.move_to(point(px(ox + x0 * s), px(oy + y0 * s)));
    path.line_to(point(px(ox + x1 * s), px(oy + y1 * s)));
    paint(path, color, window);
}

fn fill_round(window: &mut Window, ox: f32, oy: f32, s: f32, x: f32, y: f32, w: f32, h: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    round_rect(&mut path, ox + x * s, oy + y * s, w * s, h * s, r * s);
    paint(path, color, window);
}

fn stroke_round(window: &mut Window, ox: f32, oy: f32, s: f32, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, color: Hsla) {
    let mut path = pen(width * s, true);
    round_rect(&mut path, ox + x * s, oy + y * s, w * s, h * s, r * s);
    paint(path, color, window);
}

fn arc(window: &mut Window, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, width: f32, color: Hsla) {
    let sweep = a1 - a0;
    if sweep.abs() < 0.01 {
        return;
    }
    let steps = ((sweep.abs() / (std::f32::consts::PI / 3.)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    let mut path = pen(width * s, true);
    let mut a = a0;
    let pt = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(pt(cx + r * a.cos(), cy + r * a.sin()));
    for _ in 0..steps {
        let b = a + da;
        let k = r * 4. / 3. * (da.abs() / 4.).tan() * da.signum();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * b.cos(), cy + r * b.sin());
        path.cubic_bezier_to(pt(x1, y1), pt(x0 - k * a.sin(), y0 + k * a.cos()), pt(x1 + k * b.sin(), y1 - k * b.cos()));
        a = b;
    }
    paint(path, color, window);
}

fn nodes(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    let faint = ink.opacity(0.45);
    line(window, ox, oy, s, 5.6, 8., 2.8, 8., 1.5, faint);
    line(window, ox, oy, s, 10.4, 8., 13.2, 8., 1.5, faint);
    line(window, ox, oy, s, 8., 5.6, 8., 3., 1.5, faint);
    line(window, ox, oy, s, 8., 10.4, 8., 13., 1.5, faint);
    fill_round(window, ox, oy, s, 5.2, 5.2, 5.6, 5.6, 1.6, ink);
    disc(window, ox, oy, s, 2.2, 8., 1.4, ink);
    disc(window, ox, oy, s, 13.8, 8., 1.4, ink);
}

fn lobes(window: &mut Window, ox: f32, oy: f32, s: f32, color: Hsla) {
    disc(window, ox, oy, s, 12., 12., 4.8, color);
    for (dx, dy) in [(0., -4.8), (0., 4.8), (-4.8, 0.), (4.8, 0.)] {
        disc(window, ox, oy, s, 12. + dx, 12. + dy, 3.7, color);
    }
}

fn flower(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::PI / 3.;
        disc(window, ox, oy, s, 12. + 5.1 * a.cos(), 12. + 5.1 * a.sin(), 3.15, ink);
    }
    disc(window, ox, oy, s, 12., 12., 2.3, hue(0xffffffff));
}

fn star(window: &mut Window, ox: f32, oy: f32, s: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(p(12., 1.5));
    path.cubic_bezier_to(p(22.5, 12.), p(12., 8.), p(16., 12.));
    path.cubic_bezier_to(p(12., 22.5), p(16., 12.), p(12., 16.));
    path.cubic_bezier_to(p(1.5, 12.), p(12., 16.), p(8., 12.));
    path.cubic_bezier_to(p(12., 1.5), p(8., 12.), p(12., 8.));
    path.close();
    paint(path, color, window);
}

fn search(window: &mut Window, ox: f32, oy: f32, s: f32) {
    let color = hue(0x4fb0feff);
    arc(window, ox, oy, s, 10.5, 10.5, 6.5, 0., std::f32::consts::TAU, 2., color);
    line(window, ox, oy, s, 15.2, 15.2, 21., 21., 2., color);
}

fn letter_n(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    line(window, ox, oy, s, 7., 19., 7., 5., 2.4, ink);
    line(window, ox, oy, s, 7., 5., 17., 19., 2.4, ink);
    line(window, ox, oy, s, 17., 19., 17., 5., 2.4, ink);
}

fn slack(window: &mut Window, ox: f32, oy: f32, s: f32) {
    fill_round(window, ox, oy, s, 2., 7., 10., 4.2, 2.1, hue(0x36c5f0ff));
    fill_round(window, ox, oy, s, 13.8, 2., 4.2, 10., 2.1, hue(0x2eb67dff));
    fill_round(window, ox, oy, s, 6., 12., 4.2, 10., 2.1, hue(0xe01e5aff));
    fill_round(window, ox, oy, s, 12., 12.8, 10., 4.2, 2.1, hue(0xecb22eff));
}

fn hub(window: &mut Window, ox: f32, oy: f32, s: f32) {
    let color = hue(0xff7a59ff);
    disc(window, ox, oy, s, 12., 14., 4.6, color);
    disc(window, ox, oy, s, 12., 5.2, 2.2, color);
    disc(window, ox, oy, s, 5.2, 18.2, 2., color);
    disc(window, ox, oy, s, 18.8, 18.2, 2., color);
    line(window, ox, oy, s, 12., 7.2, 12., 10., 1.6, color);
    line(window, ox, oy, s, 8.4, 16.4, 6.6, 17.4, 1.6, color);
    line(window, ox, oy, s, 15.6, 16.4, 17.4, 17.4, 1.6, color);
}

fn cylinder(window: &mut Window, ox: f32, oy: f32, s: f32) {
    let color = hue(0x13b3a0ff);
    let mut top = pen(2. * s, true);
    ellipse(&mut top, ox + 12. * s, oy + 6. * s, 7. * s, 2.6 * s);
    paint(top, color, window);
    line(window, ox, oy, s, 5., 6., 5., 16., 2., color);
    line(window, ox, oy, s, 19., 6., 19., 16., 2., color);
    let mut bot = pen(2. * s, true);
    let (cx, cy, rx, ry) = (ox + 12. * s, oy + 16. * s, 7. * s, 2.6 * s);
    let ky = ry * 0.55228475;
    let kx = rx * 0.55228475;
    bot.move_to(point(px(cx - rx), px(cy)));
    bot.cubic_bezier_to(point(px(cx + rx), px(cy)), point(px(cx - kx), px(cy + ky)), point(px(cx + kx), px(cy + ky)));
    paint(bot, color, window);
}

fn cat(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    disc(window, ox, oy, s, 12., 13.4, 6.2, ink);
    disc(window, ox, oy, s, 8., 8.2, 2.35, ink);
    disc(window, ox, oy, s, 16., 8.2, 2.35, ink);
}

fn shell(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    stroke_round(window, ox, oy, s, 3., 4., 18., 16., 3.5, 2., ink);
    line(window, ox, oy, s, 7., 9., 11., 12., 2., ink);
    line(window, ox, oy, s, 11., 12., 7., 15., 2., ink);
    line(window, ox, oy, s, 13., 15., 17., 15., 2., ink);
}

fn stripe(window: &mut Window, ox: f32, oy: f32, s: f32) {
    fill_round(window, ox, oy, s, 3., 3., 18., 18., 4.5, hue(0x635bffff));
    let mut path = pen(2.1 * s, true);
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(p(15.2, 8.2));
    path.cubic_bezier_to(p(8.6, 10.6), p(15.2, 6.4), p(8.6, 7.2));
    path.cubic_bezier_to(p(15.4, 15.8), p(8.6, 12.4), p(15.4, 13.2));
    paint(path, hue(0xffffffff), window);
}

fn figma(window: &mut Window, ox: f32, oy: f32, s: f32) {
    let dots = [(6.2, 5.2, 0xf24e1eff), (16.4, 5.2, 0xff7262ff), (6.2, 12., 0xa259ffff), (16.4, 12., 0x1abcfeff), (6.2, 18.8, 0x0acf83ff)];
    for (x, y, color) in dots {
        disc(window, ox, oy, s, x, y, 4.3, hue(color));
    }
}

fn check(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    let mut path = pen(2.4 * s, true);
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(p(5., 14.));
    path.line_to(p(8.5, 17.5));
    path.line_to(p(19., 6.5));
    paint(path, ink, window);
}

fn warn(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    let mut path = pen(2. * s, true);
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(p(12., 4.));
    path.line_to(p(21., 20.));
    path.line_to(p(3., 20.));
    path.close();
    paint(path, ink, window);
    line(window, ox, oy, s, 12., 10., 12., 15., 2.2, ink);
    disc(window, ox, oy, s, 12., 17.6, 0.9, ink);
}

fn chevron(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    let mut path = pen(2. * s, true);
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(p(14.5, 6.));
    path.line_to(p(8.5, 12.));
    path.line_to(p(14.5, 18.));
    paint(path, ink, window);
}

fn replay(window: &mut Window, ox: f32, oy: f32, s: f32, ink: Hsla) {
    arc(window, ox, oy, s, 12., 12., 7., 0.6, 5.6, 1.8, ink);
    line(window, ox, oy, s, 5.4, 4.2, 5.4, 8.2, 1.8, ink);
    line(window, ox, oy, s, 5.4, 4.2, 9.2, 4.2, 1.8, ink);
}
