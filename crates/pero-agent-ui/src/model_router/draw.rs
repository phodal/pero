//! Painted routes, marks, fallback, and the Clean / Default palette.
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::gallery::Gallery;
use super::{hue, money, ModelRouterState, Pick, Streak, MODELS, ROW, TOP};

#[derive(Clone, Copy)]
pub(super) enum Mark {
    Claude,
    OpenAi,
    Gemini,
    Grok,
}

#[derive(Clone, Copy)]
enum Icon {
    Chevron,
    Arrow,
    Check,
}

pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) card: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) line: Hsla,
    pub(super) fill: Hsla,
    pub(super) sel: Hsla,
    pub(super) track: Hsla,
    pub(super) blue: Hsla,
    pub(super) good: Hsla,
    pub(super) good_bg: Hsla,
    pub(super) bad: Hsla,
    pub(super) bad_bg: Hsla,
    pub(super) warn: Hsla,
    pub(super) live: Hsla,
    pub(super) button: Hsla,
    pub(super) on_button: Hsla,
    pub(super) base: f32,
    pub(super) weight: FontWeight,
}

#[derive(Clone, Copy)]
pub(super) struct Geom {
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) port: f32,
    pub(super) end: f32,
    pub(super) knot: f32,
    pub(super) handle: f32,
}

struct Poly {
    pts: Vec<(f32, f32)>,
    cum: Vec<f32>,
    len: f32,
}

pub(super) fn fallback_bar(state: &ModelRouterState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = skin.clean;
    let knob = state.knob(clean);
    div()
        .w_full()
        .mt(px(10.))
        .px(px(10.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(if skin.clean { 10. } else { 14. }))
        .bg(skin.fill)
        .shadow(vec![shade(0., 0., 0., if skin.clean { 0.5 } else { 1. }, skin.line, true)])
        .child(
            div()
                .id("mr-switch")
                .relative()
                .w(px(28.))
                .h(px(16.))
                .flex_shrink_0()
                .rounded_full()
                .bg(if knob > 0.5 { skin.blue } else { hue(0x00000029) })
                .cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    g.model_router.toggle_fallback(clean);
                    cx.notify();
                }))
                .child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .left(px(2. + 12. * knob))
                        .size(px(12.))
                        .rounded_full()
                        .bg(hue(0xffffffff))
                        .shadow(vec![shade(0., 1., 2., 0., hue(0x00000033), false)]),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(skin.base))
                .line_height(px(26.))
                .font_weight(skin.weight)
                .text_color(skin.strong)
                .child("Fallback"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .justify_end()
                .gap(px(6.))
                .opacity(if state.fallback { 1. } else { 0.5 })
                .child(pick_button(state, skin, Pick::From, cx))
                .child(icon(Icon::Arrow, 14., skin.muted))
                .child(pick_button(state, skin, Pick::To, cx)),
        )
        .into_any_element()
}

fn pick_button(state: &ModelRouterState, skin: &Skin, which: Pick, cx: &mut Context<Gallery>) -> AnyElement {
    let index = match which {
        Pick::From => state.from,
        Pick::To => state.to,
    };
    let id = match which {
        Pick::From => "mr-pick-from",
        Pick::To => "mr-pick-to",
    };
    let mut button = div()
        .id(id)
        .h(px(26.))
        .pl(px(if skin.clean { 7. } else { 9. }))
        .pr(px(if skin.clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(if skin.clean { 7. } else { 999. }))
        .bg(skin.card)
        .shadow(card_shadow(skin));
    if state.fallback {
        button = button.cursor_pointer();
    }
    let button = button
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.model_router.open_pick(which);
            cx.notify();
        }))
        .child(logo(MODELS[index].mark, skin.strong))
        .child(
            div()
                .max_w(px(148.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(skin.base))
                .line_height(px(26.))
                .text_color(skin.ink)
                .child(MODELS[index].name),
        )
        .child(icon(Icon::Chevron, 12., skin.muted))
        .into_any_element();
    let mut wrap = div().relative().flex_shrink_0().child(button);
    if state.menu == Some(which) {
        wrap = wrap.child(pick_menu(state, skin, which, cx));
    }
    wrap.into_any_element()
}

fn pick_menu(state: &ModelRouterState, skin: &Skin, which: Pick, cx: &mut Context<Gallery>) -> AnyElement {
    let t = ((state.clock - state.menu_at) / 160.).clamp(0., 1.);
    let eased = if skin.clean { ease_clean(t) } else { ease_default(t) };
    let selected = match which {
        Pick::From => state.from,
        Pick::To => state.to,
    };
    let label = match which {
        Pick::From => "If this model fails",
        Pick::To => "Retry on",
    };
    let mut items = Vec::new();
    for i in 0..4 {
        let on = i == selected;
        let mark = MODELS[i].mark;
        let name = MODELS[i].name;
        let cost = money(MODELS[i].cost);
        let sel = skin.sel;
        let mut check = div().w(px(14.)).h(px(14.)).flex_shrink_0().flex().items_center().justify_center();
        if on {
            check = check.child(icon(Icon::Check, 13., skin.blue));
        }
        items.push(
            div()
                .id(format!("mr-item-{}-{i}", if which == Pick::From { "from" } else { "to" }))
                .h(px(30.))
                .px(px(8.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(if skin.clean { 6. } else { 8. }))
                .cursor_pointer()
                .hover(move |el| el.bg(sel))
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    g.model_router.pick_model(which, i);
                    cx.notify();
                }))
                .child(logo(mark, skin.strong))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(skin.base))
                        .line_height(px(30.))
                        .text_color(skin.ink)
                        .child(name),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(30.))
                        .text_color(skin.muted)
                        .font_features(nums())
                        .child(cost),
                )
                .child(check)
                .into_any_element(),
        );
    }
    div()
        .id("mr-menu")
        .absolute()
        .left(px(0.))
        .bottom(px(32. - 4. * (1. - eased)))
        .min_w(px(220.))
        .p(px(4.))
        .flex()
        .flex_col()
        .rounded(px(if skin.clean { 10. } else { 14. }))
        .bg(skin.card)
        .shadow(pop_shadow(skin))
        .opacity(eased.max(0.001))
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .child(
            div()
                .px(px(8.))
                .pt(px(4.))
                .pb(px(4.))
                .text_size(px(11.))
                .line_height(px(20.))
                .text_color(skin.muted)
                .child(label),
        )
        .children(items)
        .into_any_element()
}

pub(super) fn footer(state: &ModelRouterState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let enabled = state.dirty() && !state.deploying;
    let clean = skin.clean;
    let dot = if state.deploying {
        (skin.blue, pulse(state.clock))
    } else if state.dirty() {
        (skin.warn, 1.)
    } else {
        (skin.live, 1.)
    };
    let mut deploy = div()
        .id("mr-deploy")
        .h(px(30.))
        .px(px(if skin.clean { 12. } else { 14. }))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(if skin.clean { 8. } else { 999. }))
        .bg(skin.button)
        .text_size(px(skin.base))
        .line_height(px(30.))
        .font_weight(skin.weight)
        .text_color(skin.on_button)
        .whitespace_nowrap()
        .opacity(if enabled { 1. } else { 0.35 });
    if enabled {
        deploy = deploy.cursor_pointer();
    }
    if state.deploying {
        deploy = deploy.child(spinner((state.clock / 800.).fract(), skin.on_button));
    } else if state.deployed && !state.dirty() {
        deploy = deploy.child(icon(Icon::Check, 13., skin.on_button));
    }
    let deploy = deploy
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.model_router.deploy();
            cx.notify();
        }))
        .child(state.deploy_label())
        .into_any_element();
    let mut foot = div()
        .w_full()
        .mt(px(14.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h(px(30.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().size(px(6.)).flex_shrink_0().rounded_full().bg(dot.0).opacity(dot.1))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .line_height(px(30.))
                        .text_color(skin.muted)
                        .child(state.status_line()),
                ),
        );
    if state.dirty() && !state.deploying {
        let fill = skin.sel;
        let ink = skin.ink;
        foot = foot.child(
            div()
                .id("mr-revert")
                .h(px(30.))
                .px(px(if skin.clean { 12. } else { 14. }))
                .flex_shrink_0()
                .flex()
                .items_center()
                .rounded(px(if skin.clean { 8. } else { 999. }))
                .text_size(px(skin.base))
                .line_height(px(30.))
                .text_color(skin.text)
                .whitespace_nowrap()
                .cursor_pointer()
                .hover(move |el| el.bg(fill).text_color(ink))
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    g.model_router.revert(clean);
                    cx.notify();
                }))
                .child("Revert"),
        );
    }
    foot.child(deploy).into_any_element()
}

pub(super) fn logo(mark: Mark, ink: Hsla) -> AnyElement {
    div()
        .size(px(16.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(
            canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_mark(mark, bounds, ink, window)).size(px(14.)),
        )
        .into_any_element()
}

fn icon(kind: Icon, size: f32, color: Hsla) -> AnyElement {
    canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_icon(kind, bounds, color, window))
        .size(px(size))
        .flex_shrink_0()
        .into_any_element()
}

fn spinner(phase: f32, color: Hsla) -> AnyElement {
    canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_spinner(bounds, phase, color, window))
        .size(px(12.))
        .flex_shrink_0()
        .into_any_element()
}

pub(super) fn paint_flow(
    origin: Point<Pixels>,
    g: Geom,
    streaks: &[Streak],
    lens: [f32; 4],
    shown: [f32; 4],
    hover: Option<usize>,
    clock: f32,
    card: Hsla,
    muted: Hsla,
    window: &mut Window,
) {
    let ox = origin.x.as_f32();
    let oy = origin.y.as_f32();
    let polys: Vec<Poly> = (0..4).map(|i| route_poly(&g, i)).collect();
    for i in 0..4 {
        let fade = match hover {
            Some(h) if h != i => 0.3,
            _ => 1.,
        };
        let color = hue(MODELS[i].color);
        let y = TOP + i as f32 * ROW;
        stroke_pts(&polys[i].pts, 2. + shown[i] * 16., ox, oy, color.opacity(0.11 * fade), true, window);
        stroke_pts(&polys[i].pts, 1.25, ox, oy, color.opacity(0.38 * fade), false, window);
        disk(ox, oy, g.end, y, 3.5, color.opacity(fade), window);
        ring(ox, oy, g.end, y, 3.5, 1.5, card.opacity(fade), window);
    }
    for streak in streaks {
        let model = streak.model as usize;
        let dur = (lens[model] + 36.) * streak.factor;
        let elapsed = clock - streak.t0;
        if elapsed < 0. || elapsed > dur || lens[model] <= 0. {
            continue;
        }
        let travel = elapsed / dur * (lens[model] + 36.) - 18.;
        let center = travel / lens[model] * polys[model].len;
        let fade = match hover {
            Some(h) if h != model => 0.15,
            _ => 1.,
        };
        let color = hue(MODELS[model].color).opacity(0.14 * fade);
        for layer in 0..12 {
            let dash = 36. * (layer as f32 + 1.) / 12.;
            let pts = slice(&polys[model], center - dash / 2., center + dash / 2.);
            stroke_pts(&pts, 2.75, ox, oy, color, false, window);
        }
    }
    disk(ox, oy, 4., g.port, 3.5, card, window);
    ring(ox, oy, 4., g.port, 3.5, 1.5, muted, window);
}

fn paint_mark(mark: Mark, bounds: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    match mark {
        Mark::Claude => spark(ox, oy, s, 12., 12., 9., hue(0xd97757ff), window),
        Mark::OpenAi => {
            for i in 0..6 {
                let angle = i as f32 * TAU / 6. - FRAC_PI_2;
                disk(ox, oy, (12. + 4.2 * angle.cos()) * s, (12. + 4.2 * angle.sin()) * s, 2.6 * s, ink, window);
            }
        }
        Mark::Gemini => {
            spark(ox, oy, s, 12., 12., 9., hue(0x1c7dffff), window);
            spark(ox, oy, s, 13.6, 10.6, 5.2, hue(0xb04dffff), window);
        }
        Mark::Grok => {
            let mut path = stroke_pen(3.2 * s);
            path.move_to(p(5., 18.));
            path.cubic_bezier_to(p(19., 5.), p(7., 16.), p(16., 7.));
            path.move_to(p(14., 19.));
            path.line_to(p(19., 14.));
            paint(path, ink, window);
        }
    }
}

fn paint_icon(kind: Icon, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let width = match kind {
        Icon::Chevron => 2.,
        Icon::Arrow => 1.8,
        Icon::Check => 2.2,
    };
    let mut path = stroke_pen(width * s);
    match kind {
        Icon::Chevron => {
            path.move_to(p(6., 9.));
            path.line_to(p(12., 15.));
            path.line_to(p(18., 9.));
        }
        Icon::Arrow => {
            path.move_to(p(4., 12.));
            path.line_to(p(20., 12.));
            path.move_to(p(14., 6.));
            path.line_to(p(20., 12.));
            path.line_to(p(14., 18.));
        }
        Icon::Check => {
            path.move_to(p(5., 13.));
            path.line_to(p(9., 17.));
            path.line_to(p(19., 7.));
        }
    }
    paint(path, color, window);
}

fn paint_spinner(bounds: Bounds<Pixels>, phase: f32, color: Hsla, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    ring(ox, oy, 12. * s, 12. * s, 8.5 * s, 2.5 * s, color.opacity(0.3), window);
    let mut path = stroke_pen(2.5 * s);
    quarter(&mut path, ox, oy, 12. * s, 12. * s, 8.5 * s, -FRAC_PI_2 + phase * TAU);
    paint(path, color, window);
}

fn spark(ox: f32, oy: f32, s: f32, cx: f32, cy: f32, r: f32, color: Hsla, window: &mut Window) {
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = PathBuilder::fill();
    path.move_to(p(cx, cy - r));
    path.cubic_bezier_to(p(cx + r * 0.45, cy), p(cx + r * 0.15, cy - r), p(cx + r * 0.45, cy - r * 0.15));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r * 0.15, cy + r * 0.15), p(cx + r * 0.45, cy + r));
    path.cubic_bezier_to(p(cx - r * 0.45, cy), p(cx - r * 0.15, cy + r), p(cx - r * 0.45, cy + r * 0.15));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r * 0.45, cy - r * 0.15), p(cx - r * 0.15, cy - r));
    path.close();
    paint(path, color, window);
}

fn quarter(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, angle: f32) {
    let a1 = angle + FRAC_PI_2;
    let (x0, y0) = (cx + r * angle.cos(), cy + r * angle.sin());
    let (x1, y1) = (cx + r * a1.cos(), cy + r * a1.sin());
    let k = 0.55228475 * r;
    let c1 = (x0 - k * angle.sin(), y0 + k * angle.cos());
    let c2 = (x1 + k * a1.sin(), y1 - k * a1.cos());
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    path.move_to(p(x0, y0));
    path.cubic_bezier_to(p(x1, y1), p(c1.0, c1.1), p(c2.0, c2.1));
}

fn circle(path: &mut PathBuilder, ox: f32, oy: f32, x: f32, y: f32, r: f32) {
    let k = r * 0.55228475;
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    path.move_to(p(x + r, y));
    path.cubic_bezier_to(p(x, y + r), p(x + r, y + k), p(x + k, y + r));
    path.cubic_bezier_to(p(x - r, y), p(x - k, y + r), p(x - r, y + k));
    path.cubic_bezier_to(p(x, y - r), p(x - r, y - k), p(x - k, y - r));
    path.cubic_bezier_to(p(x + r, y), p(x + k, y - r), p(x + r, y - k));
    path.close();
}

fn disk(ox: f32, oy: f32, x: f32, y: f32, r: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    circle(&mut path, ox, oy, x, y, r);
    paint(path, color, window);
}

fn ring(ox: f32, oy: f32, x: f32, y: f32, r: f32, width: f32, color: Hsla, window: &mut Window) {
    let mut path = stroke_pen(width);
    circle(&mut path, ox, oy, x, y, r);
    paint(path, color, window);
}

fn stroke_pts(pts: &[(f32, f32)], width: f32, ox: f32, oy: f32, color: Hsla, round: bool, window: &mut Window) {
    if pts.len() < 2 {
        return;
    }
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if round {
        if let PathStyle::Stroke(opt) = &mut path.style {
            opt.line_cap = LineCap::Round;
            opt.line_join = LineJoin::Round;
        }
    }
    path.move_to(point(px(ox + pts[0].0), px(oy + pts[0].1)));
    for p in &pts[1..] {
        path.line_to(point(px(ox + p.0), px(oy + p.1)));
    }
    paint(path, color, window);
}

fn stroke_pen(width: f32) -> PathBuilder {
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

fn route_poly(g: &Geom, index: usize) -> Poly {
    let y = TOP + index as f32 * ROW;
    let p0 = (g.knot, g.port);
    let p1 = (g.knot + g.handle * 0.55, g.port);
    let p2 = (g.knot + g.handle * 0.45, y);
    let p3 = (g.knot + g.handle, y);
    let mut pts = Vec::new();
    let n = ((g.knot - 4.) / 4.).ceil().max(1.) as i32;
    for step in 0..=n {
        push_pt(&mut pts, 4. + (g.knot - 4.) * step as f32 / n as f32, g.port);
    }
    for step in 1..=16 {
        let (x, yy) = cubic(p0, p1, p2, p3, step as f32 / 16.);
        push_pt(&mut pts, x, yy);
    }
    let x0 = g.knot + g.handle;
    let n = ((g.end - x0) / 4.).ceil().max(1.) as i32;
    for step in 1..=n {
        push_pt(&mut pts, x0 + (g.end - x0) * step as f32 / n as f32, y);
    }
    poly_from(pts)
}

fn push_pt(pts: &mut Vec<(f32, f32)>, x: f32, y: f32) {
    if let Some(prev) = pts.last() {
        let dx = x - prev.0;
        let dy = y - prev.1;
        if dx * dx + dy * dy < 0.25 {
            return;
        }
    }
    pts.push((x, y));
}

fn poly_from(pts: Vec<(f32, f32)>) -> Poly {
    let mut cum = Vec::with_capacity(pts.len());
    let mut len = 0.;
    for (i, p) in pts.iter().enumerate() {
        if i > 0 {
            let dx = p.0 - pts[i - 1].0;
            let dy = p.1 - pts[i - 1].1;
            len += (dx * dx + dy * dy).sqrt();
        }
        cum.push(len);
    }
    Poly { pts, cum, len: len.max(1.) }
}

fn slice(poly: &Poly, start: f32, end: f32) -> Vec<(f32, f32)> {
    let start = start.clamp(0., poly.len);
    let end = end.clamp(0., poly.len);
    if end - start < 0.6 || poly.pts.len() < 2 {
        return Vec::new();
    }
    let mut out = vec![at(poly, start)];
    for (i, p) in poly.pts.iter().enumerate().skip(1) {
        if poly.cum[i] > start && poly.cum[i] < end {
            out.push(*p);
        }
    }
    out.push(at(poly, end));
    out
}

fn at(poly: &Poly, dist: f32) -> (f32, f32) {
    let dist = dist.clamp(0., poly.len);
    let mut i = poly.cum.partition_point(|&d| d < dist);
    if i == 0 {
        i = 1;
    }
    i = i.min(poly.pts.len() - 1);
    let d0 = poly.cum[i - 1];
    let d1 = poly.cum[i];
    let t = if d1 - d0 < 1e-4 { 0. } else { (dist - d0) / (d1 - d0) };
    let a = poly.pts[i - 1];
    let b = poly.pts[i];
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1. - t;
    let uu = u * u;
    let tt = t * t;
    (
        uu * u * p0.0 + 3. * uu * t * p1.0 + 3. * u * tt * p2.0 + tt * t * p3.0,
        uu * u * p0.1 + 3. * uu * t * p1.1 + 3. * u * tt * p2.1 + tt * t * p3.1,
    )
}

pub(super) fn geom(w: f32) -> Geom {
    let name = (w * 0.44).clamp(118., 186.);
    let end = (w - name).max(90.);
    let knot = (4. + (end - 4.) * 0.26).round();
    let handle = ((end - knot) * 0.4).min(64.);
    Geom { w, h: TOP + 4. * ROW + 8., port: TOP + 1.5 * ROW, end, knot, handle }
}

pub(super) fn content_w(clean: bool) -> f32 {
    if clean { 444. } else { 440. }
}

pub(super) fn lens_for(w: f32) -> [f32; 4] {
    let g = geom(w);
    std::array::from_fn(|i| route_poly(&g, i).len)
}

fn pulse(clock: f32) -> f32 {
    let t = (clock / 900.).fract();
    let wave = 0.5 - 0.5 * (t * TAU).cos();
    1. - 0.65 * wave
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

pub(super) fn morph(t: f32) -> f32 {
    bez(t, 0.65, 0., 0.35, 1.)
}

pub(super) fn ease_clean(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn ease_default(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla, inset: bool) -> BoxShadow {
    let shadow = BoxShadow::new(px(x), px(y), color).blur_radius(px(blur)).spread_radius(px(spread));
    if inset { shadow.inset() } else { shadow }
}

pub(super) fn card_shadow(skin: &Skin) -> Vec<BoxShadow> {
    if skin.clean {
        vec![
            shade(0., 0., 0., 0.5, skin.line, false),
            shade(0., 1., 1., -1., hue(0x0000001a), false),
            shade(0., 1., 2., 0., hue(0x0000000d), false),
        ]
    } else {
        vec![shade(0., 0., 0., 1., skin.line, false), shade(0., 1., 2., 0., hue(0x0000000a), false)]
    }
}

fn pop_shadow(skin: &Skin) -> Vec<BoxShadow> {
    if skin.clean {
        vec![
            shade(0., 0., 0., 0.5, hue(0x00000014), false),
            shade(0., 2., 6., -1., hue(0x0000000f), false),
            shade(0., 14., 32., -8., hue(0x0000002e), false),
        ]
    } else {
        vec![shade(0., 0., 0., 1., skin.line, false), shade(0., 16., 32., -12., hue(0x00000033), false)]
    }
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn skin(clean: bool) -> Skin {
    let (strong, ink, text, muted, line, fill, sel, track, button) = if clean {
        (
            hue(0x000000ff),
            hue(0x000000e0),
            hue(0x0000009c),
            hue(0x00000073),
            hue(0x0000000f),
            hue(0x00000008),
            hue(0x0000000f),
            hue(0x00000012),
            hue(0x000000ff),
        )
    } else {
        (
            hue(0x171717ff),
            hue(0x171717ff),
            hue(0x6b6b6bff),
            hue(0x8a8a8aff),
            hue(0xecececff),
            hue(0xf7f7f7ff),
            hue(0xf0f0f0ff),
            hue(0xf0f0f0ff),
            hue(0x171717ff),
        )
    };
    Skin {
        clean,
        card: hue(0xffffffff),
        strong,
        ink,
        text,
        muted,
        line,
        fill,
        sel,
        track,
        blue: hue(0x0060e2ff),
        good: hue(0x1a7f45ff),
        good_bg: hue(0x1fa8551a),
        bad: hue(0xc2341fff),
        bad_bg: hue(0xf044381a),
        warn: hue(0xe8b000ff),
        live: hue(0x2fb36aff),
        button,
        on_button: hue(0xffffffff),
        base: if clean { 13. } else { 14. },
        weight: if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD },
    }
}
