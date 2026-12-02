//! Marks and bracket wires for Judge Bracket.
//! Path paint adds `bounds.origin`. Curves go through `cubic_bezier_to`.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease_jb(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.0)
}

pub(super) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.0)
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let mut u = t;
    for _ in 0..6 {
        let a = 1.0 - u;
        let x = 3.0 * a * a * u * x1 + 3.0 * a * u * u * x2 + u * u * u;
        let dx = 3.0 * a * a * x1 + 6.0 * a * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0.0, 1.0);
    }
    let a = 1.0 - u;
    3.0 * a * a * u * y1 + 3.0 * a * u * u * y2 + u * u * u
}

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) card: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) line: Hsla,
    pub(super) fill: Hsla,
    pub(super) tray: Hsla,
    pub(super) hint: Hsla,
    pub(super) dash: Hsla,
    pub(super) well: Hsla,
    pub(super) brand_bg: Hsla,
    pub(super) brand_fg: Hsla,
    pub(super) solid: Hsla,
    pub(super) on_solid: Hsla,
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn palette(clean: bool) -> Skin {
    if clean {
        Skin {
            clean,
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            fill: hue(0x0000000d),
            tray: hue(0x00000000),
            hint: hue(0x00000003),
            dash: hue(0x0000001f),
            well: hue(0x00000006),
            brand_bg: hue(0x008ff519),
            brand_fg: hue(0x006dcbf2),
            solid: hue(0x000000e0),
            on_solid: hue(0xfcfcfcff),
        }
    } else {
        Skin {
            clean,
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            line: hue(0xecececff),
            fill: hue(0xf2f2f2ff),
            tray: hue(0xf0f0f0ff),
            hint: hue(0xfcfcfcff),
            dash: hue(0xdcdcdfff),
            well: hue(0xf7f7f7ff),
            brand_bg: hue(0xeaf1ffff),
            brand_fg: hue(0x2f6bffff),
            solid: hue(0x171717ff),
            on_solid: hue(0xffffffff),
        }
    }
}

fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x0000000f),
            shade(1., 1., -1., 0x0000001a),
            shade(1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![shade(0., 0., 1., 0xecececff), shade(1., 2., 0., 0x0000000a)]
    }
}

pub(super) fn hover_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x0000001a),
            shade(2., 6., -2., 0x0000001f),
        ]
    } else {
        vec![
            shade(0., 0., 1., 0xe2e2e2ff),
            shade(2., 6., -2., 0x0000001f),
        ]
    }
}

pub(super) fn champ_shadow(clean: bool) -> Vec<BoxShadow> {
    let ring = if clean { 0.5 } else { 1. };
    vec![
        shade(0., 0., ring, 0x0190fe4d),
        shade(2., 8., -3., 0x0190fe40),
    ]
}

pub(super) fn lost_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0.5, 0x0000001a)]
    } else {
        Vec::new()
    }
}

pub(super) fn inset_line(color: Hsla) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), color)
            .spread_radius(px(0.5))
            .inset(),
    ]
}

fn maker_color(maker: u8, lost: bool, clean: bool) -> u32 {
    if lost {
        return if clean { 0x00000073 } else { 0x8a8a8aff };
    }
    match maker {
        0 => 0xd97757ff,
        2 => 0x1c69ffff,
        _ if clean => 0x000000ff,
        _ => 0x171717ff,
    }
}

fn text_rgb(clean: bool) -> u32 {
    if clean { 0x0000009c } else { 0x6b6b6bff }
}

pub(super) fn maker_tile(maker: u8, lost: bool, skin: Skin) -> AnyElement {
    div()
        .flex_shrink_0()
        .size(px(18.))
        .rounded(px(5.))
        .bg(skin.card)
        .shadow(card_shadow(skin.clean))
        .flex()
        .items_center()
        .justify_center()
        .opacity(if lost { 0.6 } else { 1. })
        .child(logo(maker, maker_color(maker, lost, skin.clean)))
        .into_any_element()
}

pub(super) fn pop_badge(label: &'static str, id: String, skin: Skin) -> AnyElement {
    div()
        .h(px(16.))
        .px(px(5.))
        .rounded(px(4.))
        .bg(skin.brand_bg)
        .flex()
        .flex_shrink_0()
        .items_center()
        .text_size(px(10.5))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.brand_fg)
        .whitespace_nowrap()
        .child(label)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(260)).with_easing(ease_jb),
            |el, t| {
                let h = 16. * (0.9 + 0.1 * t);
                el.opacity(t.max(0.001)).h(px(h)).line_height(px(h))
            },
        )
        .into_any_element()
}

pub(super) fn pop_cup(epoch: u32, skin: Skin) -> AnyElement {
    let fg = if skin.clean { 0x006dcbf2 } else { 0x2f6bffff };
    div()
        .size(px(18.))
        .rounded(px(5.))
        .bg(skin.brand_bg)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(trophy(fg))
        .with_animations(
            format!("jb-cup-{epoch}"),
            vec![
                Animation::new(Duration::from_millis(760)),
                Animation::new(Duration::from_millis(300)).with_easing(ease_jb),
            ],
            |el, ix, t| {
                let u = if ix == 0 { 0. } else { t };
                el.opacity(u.max(0.001)).size(px(18. * (0.9 + 0.1 * u)))
            },
        )
        .into_any_element()
}

pub(super) fn score_chip(value: f32, won: bool, height: f32, size: f32, skin: Skin) -> AnyElement {
    div()
        .flex_shrink_0()
        .h(px(height))
        .text_size(px(size))
        .line_height(px(height))
        .font_weight(if won {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .text_color(if won { skin.ink } else { skin.muted })
        .font_features(nums())
        .child(format!("{value:.1}"))
        .into_any_element()
}

pub(super) fn check_badge(skin: Skin) -> AnyElement {
    div()
        .flex_shrink_0()
        .size(px(14.))
        .rounded_full()
        .bg(skin.fill)
        .flex()
        .items_center()
        .justify_center()
        .child(check_icon(text_rgb(skin.clean)))
        .into_any_element()
}

pub(super) fn bracket_mark(color: Hsla) -> AnyElement {
    div()
        .relative()
        .size(px(16.))
        .flex_shrink_0()
        .child(mark_bar(2.0, 2.75, 3.5, 1.5, color))
        .child(mark_bar(4.75, 3.5, 1.5, 9.0, color))
        .child(mark_bar(2.0, 11.75, 3.5, 1.5, color))
        .child(mark_bar(5.5, 7.25, 3.5, 1.5, color))
        .child(
            div()
                .absolute()
                .left(px(9.5))
                .top(px(5.6))
                .w(px(5.))
                .h(px(4.8))
                .rounded(px(1.4))
                .bg(color),
        )
        .into_any_element()
}

fn mark_bar(x: f32, y: f32, w: f32, h: f32, color: Hsla) -> AnyElement {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .rounded(px(0.75))
        .bg(color)
        .opacity(0.45)
        .into_any_element()
}

pub(super) fn logo(maker: u8, color: u32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            match maker {
                0 => paint_fill(window, CLAUDE_D, ox, oy, 11., 1200., 1200., color),
                2 => paint_fill(window, GEMINI_D, ox, oy, 11., 24., 24., color),
                3 => {
                    paint_fill(window, GROK_A, ox, oy, 11., 33.4, 32., color);
                    paint_fill(window, GROK_B, ox, oy, 11., 33.4, 32., color);
                }
                _ => paint_fill(window, OPENAI_D, ox, oy, 11., 24., 24., color),
            }
        },
    )
    .size(px(11.))
    .into_any_element()
}

pub(super) fn check_icon(color: u32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint_stroke(
                window,
                CHECK_D,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                10.,
                24.,
                24.,
                3.,
                color,
            );
        },
    )
    .size(px(10.))
    .into_any_element()
}

pub(super) fn trophy(color: u32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            paint_fill(window, CUP_FILL, ox, oy, 12., 24., 24., color);
            paint_stroke(window, CUP_LINE, ox, oy, 12., 24., 24., 2., color);
        },
    )
    .size(px(12.))
    .into_any_element()
}

pub(super) fn spinner(color: u32) -> AnyElement {
    div()
        .size(px(10.))
        .flex_shrink_0()
        .with_animation(
            "jb-spin",
            Animation::new(Duration::from_millis(900)).repeat(),
            move |el, t| el.child(spin_disc(color, t)),
        )
        .into_any_element()
}

fn spin_disc(color: u32, turn: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let c = bounds.origin.x.as_f32() + 5.;
            let d = bounds.origin.y.as_f32() + 5.;
            let r = 8.5 * 10. / 24.;
            let w = 3. * 10. / 24.;
            let mut track = pen(w);
            ring(&mut track, c, d, r);
            if let Ok(built) = track.build() {
                window.paint_path(built, hue(with_alpha(color, 0.25)));
            }
            let a0 = turn * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let a1 = a0 + std::f32::consts::FRAC_PI_2;
            let mut arc = pen(w);
            arc.move_to(point(px(c + r * a0.cos()), px(d + r * a0.sin())));
            arc.arc_to(
                point(px(r), px(r)),
                px(0.),
                false,
                true,
                point(px(c + r * a1.cos()), px(d + r * a1.sin())),
            );
            if let Ok(built) = arc.build() {
                window.paint_path(built, hue(color));
            }
        },
    )
    .size(px(10.))
    .into_any_element()
}

fn with_alpha(color: u32, alpha: f32) -> u32 {
    let base = (color & 0xff) as f32;
    let byte = (base * alpha.clamp(0., 1.)).round() as u32;
    (color & 0xffff_ff00) | byte.min(255)
}

fn ring(path: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
    let k = 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k * r), p(cx + k * r, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k * r, cy + r), p(cx - r, cy + k * r));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k * r), p(cx - k * r, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k * r, cy - r), p(cx + r, cy - k * r));
    path.close();
}

pub(super) struct Elbow {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub kind: u8,
}

const RAIL: u32 = 0xe2e2e5ff;
const WON_INK: u32 = 0xb4b4baff;
const PATH_INK: u32 = 0x83c7feff;
const CURVE: f32 = 6.;

pub(super) fn rails(elbows: Vec<Elbow>, w: f32, h: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            for elbow in &elbows {
                let color = if elbow.kind == 1 { WON_INK } else { RAIL };
                let mut path = pen(1.5);
                if elbow.kind == 2 {
                    path = path.dash_array(&[px(2.), px(4.)]);
                }
                bend(&mut path, ox, oy, elbow.x0, elbow.y0, elbow.x1, elbow.y1);
                if let Ok(built) = path.build() {
                    window.paint_path(built, hue(color));
                }
            }
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(0.))
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

pub(super) fn trace_rail(
    id: impl Into<ElementId>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    delay: u64,
    w: f32,
    h: f32,
) -> AnyElement {
    let shell = div().absolute().left(px(0.)).top(px(0.)).w(px(w)).h(px(h));
    let draw = Animation::new(Duration::from_millis(420)).with_easing(ease_jb);
    if delay == 0 {
        shell
            .with_animation(id, draw, move |el, t| {
                el.child(rail_canvas(x0, y0, x1, y1, t, w, h))
            })
            .into_any_element()
    } else {
        shell
            .opacity(0.001)
            .with_animations(
                id,
                vec![Animation::new(Duration::from_millis(delay)), draw],
                move |el, ix, t| {
                    let p = if ix == 0 { 0. } else { t };
                    el.opacity(1.).child(rail_canvas(x0, y0, x1, y1, p, w, h))
                },
            )
            .into_any_element()
    }
}

fn rail_canvas(x0: f32, y0: f32, x1: f32, y1: f32, progress: f32, w: f32, h: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if progress < 0.02 {
                return;
            }
            let len = bend_len(x0, y0, x1, y1);
            let mut path = pen(1.5);
            if progress < 0.985 {
                path = path.dash_array(&[px((len * progress).max(0.4)), px(len)]);
            }
            bend(
                &mut path,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                x0,
                y0,
                x1,
                y1,
            );
            if let Ok(built) = path.build() {
                window.paint_path(built, hue(PATH_INK));
            }
        },
    )
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

fn bend(path: &mut PathBuilder, ox: f32, oy: f32, x0: f32, y0: f32, x1: f32, y1: f32) {
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    if (y0 - y1).abs() < 1. {
        path.move_to(p(x0, y0));
        path.line_to(p(x1, y1));
        return;
    }
    let mid = (x0 + x1) / 2.;
    let sign = if y1 > y0 { 1. } else { -1. };
    let radius = CURVE.min((y1 - y0).abs() / 2.).min((x1 - x0).abs() / 2.);
    path.move_to(p(x0, y0));
    path.line_to(p(mid - radius, y0));
    quad(
        path,
        p(mid - radius, y0),
        p(mid, y0),
        p(mid, y0 + sign * radius),
    );
    path.line_to(p(mid, y1 - sign * radius));
    quad(
        path,
        p(mid, y1 - sign * radius),
        p(mid, y1),
        p(mid + radius, y1),
    );
    path.line_to(p(x1, y1));
}

fn quad(path: &mut PathBuilder, from: Point<Pixels>, ctrl: Point<Pixels>, to: Point<Pixels>) {
    let mix = |a: Point<Pixels>, b: Point<Pixels>, t: f32| {
        point(
            px(a.x.as_f32() + (b.x.as_f32() - a.x.as_f32()) * t),
            px(a.y.as_f32() + (b.y.as_f32() - a.y.as_f32()) * t),
        )
    };
    path.cubic_bezier_to(to, mix(from, ctrl, 2. / 3.), mix(to, ctrl, 2. / 3.));
}

fn bend_len(x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    if dy < 1. {
        return dx.max(1.);
    }
    let radius = CURVE.min(dy / 2.).min(dx / 2.);
    let straight = (dx - 2. * radius).max(0.) + (dy - 2. * radius).max(0.);
    (straight + 2. * radius * std::f32::consts::FRAC_PI_2).max(1.)
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn fit(ox: f32, oy: f32, size: f32, vw: f32, vh: f32) -> (f32, f32, f32) {
    let s = size / vw.max(vh);
    (ox + (size - vw * s) * 0.5, oy + (size - vh * s) * 0.5, s)
}

fn paint_fill(
    window: &mut Window,
    d: &str,
    ox: f32,
    oy: f32,
    size: f32,
    vw: f32,
    vh: f32,
    color: u32,
) {
    let (x, y, s) = fit(ox, oy, size, vw, vh);
    let mut path = PathBuilder::fill();
    trace(d, &mut path, x, y, s, s);
    if !d.trim_end().ends_with(['z', 'Z']) {
        path.close();
    }
    if let Ok(built) = path.build() {
        window.paint_path(built, hue(color));
    }
}

fn paint_stroke(
    window: &mut Window,
    d: &str,
    ox: f32,
    oy: f32,
    size: f32,
    vw: f32,
    vh: f32,
    stroke: f32,
    color: u32,
) {
    let (x, y, s) = fit(ox, oy, size, vw, vh);
    let mut path = pen(stroke * s);
    trace(d, &mut path, x, y, s, s);
    if let Ok(built) = path.build() {
        window.paint_path(built, hue(color));
    }
}

const CHECK_D: &str = "M5 14.5C5 14.5 6.5 14.5 8.5 18C8.5 18 14.06 8.83 19 7";
const CUP_FILL: &str = "M7 4h10v5a5 5 0 0 1-10 0V4Z";
const CUP_LINE: &str =
    "M7 6H4.5v1.5A3.5 3.5 0 0 0 8 11M17 6h2.5v1.5A3.5 3.5 0 0 1 16 11M12 14v4M8.5 20h7";

fn trace(d: &str, path: &mut PathBuilder, ox: f32, oy: f32, sx: f32, sy: f32) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = 0u8;
    let mut cx = 0f32;
    let mut cy = 0f32;
    let mut sx0 = 0f32;
    let mut sy0 = 0f32;
    let mut ctrl = (0f32, 0f32);
    let mut cubic = false;
    let mut quad = false;
    let map = |x: f32, y: f32| point(px(ox + x * sx), px(oy + y * sy));
    while i < b.len() {
        skip(b, &mut i);
        if i >= b.len() {
            break;
        }
        if is_cmd(b[i]) {
            cmd = b[i];
            i += 1;
        } else if cmd == 0 || cmd == b'Z' || cmd == b'z' {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        match cmd {
            b'M' | b'm' => {
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                path.move_to(map(x, y));
                cx = x;
                cy = y;
                sx0 = x;
                sy0 = y;
                cubic = false;
                quad = false;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                path.line_to(map(x, y));
                cx = x;
                cy = y;
                cubic = false;
                quad = false;
            }
            b'H' | b'h' => {
                let Some(x) = read_num(b, &mut i) else { break };
                let x = if rel { cx + x } else { x };
                path.line_to(map(x, cy));
                cx = x;
                cubic = false;
                quad = false;
            }
            b'V' | b'v' => {
                let Some(y) = read_num(b, &mut i) else { break };
                let y = if rel { cy + y } else { y };
                path.line_to(map(cx, y));
                cy = y;
                cubic = false;
                quad = false;
            }
            b'C' | b'c' => {
                let Some((x1, y1)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                let Some((x2, y2)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                path.cubic_bezier_to(map(x, y), map(x1, y1), map(x2, y2));
                ctrl = (x2, y2);
                cubic = true;
                quad = false;
                cx = x;
                cy = y;
            }
            b'S' | b's' => {
                let Some((x2, y2)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                let c1 = if cubic {
                    (2. * cx - ctrl.0, 2. * cy - ctrl.1)
                } else {
                    (cx, cy)
                };
                path.cubic_bezier_to(map(x, y), map(c1.0, c1.1), map(x2, y2));
                ctrl = (x2, y2);
                cubic = true;
                quad = false;
                cx = x;
                cy = y;
            }
            b'Q' | b'q' | b'T' | b't' => {
                let q = if cmd == b'T' || cmd == b't' {
                    if quad {
                        (2. * cx - ctrl.0, 2. * cy - ctrl.1)
                    } else {
                        (cx, cy)
                    }
                } else {
                    let Some(q) = pair(b, &mut i, rel, cx, cy) else {
                        break;
                    };
                    q
                };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                let c1 = (cx + (q.0 - cx) * 2. / 3., cy + (q.1 - cy) * 2. / 3.);
                let c2 = (x + (q.0 - x) * 2. / 3., y + (q.1 - y) * 2. / 3.);
                path.cubic_bezier_to(map(x, y), map(c1.0, c1.1), map(c2.0, c2.1));
                ctrl = q;
                cubic = false;
                quad = true;
                cx = x;
                cy = y;
            }
            b'A' | b'a' => {
                let Some(rx) = read_num(b, &mut i) else { break };
                let Some(ry) = read_num(b, &mut i) else { break };
                let Some(rot) = read_num(b, &mut i) else {
                    break;
                };
                let Some(large) = read_flag(b, &mut i) else {
                    break;
                };
                let Some(sweep) = read_flag(b, &mut i) else {
                    break;
                };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else {
                    break;
                };
                if rx.abs() < 1e-4 || ry.abs() < 1e-4 {
                    path.line_to(map(x, y));
                } else {
                    path.arc_to(
                        point(px(rx.abs() * sx.abs()), px(ry.abs() * sy.abs())),
                        px(rot),
                        large,
                        sweep,
                        map(x, y),
                    );
                }
                cx = x;
                cy = y;
                cubic = false;
                quad = false;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx0;
                cy = sy0;
                cubic = false;
                quad = false;
                cmd = 0;
            }
            _ => break,
        }
    }
}

fn pair(b: &[u8], i: &mut usize, rel: bool, cx: f32, cy: f32) -> Option<(f32, f32)> {
    let x = read_num(b, i)?;
    let y = read_num(b, i)?;
    if rel {
        Some((cx + x, cy + y))
    } else {
        Some((x, y))
    }
}

fn skip(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b',' | b'\n' | b'\t' | b'\r') {
        *i += 1;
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

fn read_flag(b: &[u8], i: &mut usize) -> Option<bool> {
    skip(b, i);
    if *i >= b.len() {
        return None;
    }
    match b[*i] {
        b'0' => {
            *i += 1;
            Some(false)
        }
        b'1' => {
            *i += 1;
            Some(true)
        }
        _ => None,
    }
}

fn read_num(b: &[u8], i: &mut usize) -> Option<f32> {
    skip(b, i);
    if *i >= b.len() {
        return None;
    }
    let start = *i;
    if b[*i] == b'+' || b[*i] == b'-' {
        *i += 1;
    }
    let digits = *i;
    while *i < b.len() && b[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i < b.len() && b[*i] == b'.' {
        *i += 1;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
    }
    if *i == digits {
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
    std::str::from_utf8(&b[start..*i])
        .ok()
        .and_then(|text| text.parse().ok())
}

const CLAUDE_D: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const OPENAI_D: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const GEMINI_D: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81";
const GROK_A: &str = "M12.8734 20.5407L23.9549 12.3506C24.4982 11.9491 25.2747 12.1057 25.5336 12.7294C26.896 16.0185 26.2873 19.9712 23.5766 22.6851C20.866 25.3989 17.0944 25.9941 13.6471 24.6386L9.88123 26.3843C15.2826 30.0806 21.8416 29.1665 25.9403 25.0601C29.1914 21.8051 30.1983 17.3683 29.2568 13.3673L29.2653 13.3758C27.9 7.49809 29.601 5.14871 33.0853 0.344576C33.1677 0.230667 33.2502 0.116757 33.3327 0L28.7476 4.59055V4.57631L12.8706 20.5436";
const GROK_B: &str = "M10.5867 22.5312C6.70979 18.8234 7.37821 13.0852 10.6862 9.77618C13.1323 7.3271 17.14 6.32755 20.6385 7.79698L24.3959 6.05986C23.719 5.57005 22.8514 5.04322 21.8559 4.67301C17.3562 2.81914 11.969 3.7418 8.31115 7.40114C4.79271 10.9238 3.68626 16.3402 5.58628 20.9621C7.0056 24.4164 4.67893 26.8597 2.3352 29.3259C1.50465 30.2001 0.67126 31.0744 0 31.9999L10.5838 22.534";
