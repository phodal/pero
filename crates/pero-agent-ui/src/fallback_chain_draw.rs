//! Painted links, marks, and the Clean / Default palette for Fallback Chain.
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;

pub(super) const LINK_W: f32 = 48.;
pub(super) const COL_H: f32 = 270.;

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub clean: bool,
    pub card: u32,
    pub strong: u32,
    pub ink: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub line: u32,
    pub link: u32,
    pub fill: u32,
    pub idle: u32,
    pub wait: u32,
    pub area: u32,
    pub grid: u32,
    pub accent: u32,
    pub accent_soft: u32,
    pub accent_bg: u32,
    pub ok: u32,
    pub ok_soft: u32,
    pub ok_bg: u32,
    pub fail: u32,
    pub fail_soft: u32,
    pub fail_bg: u32,
    pub tray: u32,
}

pub(super) fn skin(clean: bool) -> Skin {
    if clean {
        Skin {
            clean,
            card: 0xffffffff,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            line: 0x0000000f,
            link: 0x00000024,
            fill: 0x0000000d,
            idle: 0xf4f4f5ff,
            wait: 0xf9f9faff,
            area: 0xfbfbfbff,
            grid: 0x0000000d,
            accent: 0x0070d6ff,
            accent_soft: 0x0060e24d,
            accent_bg: 0x0060e212,
            ok: 0x1e8a4fff,
            ok_soft: 0x5fc88a57,
            ok_bg: 0x5fc88a12,
            fail: 0xc4320aff,
            fail_soft: 0xf0443861,
            fail_bg: 0xf0443812,
            tray: 0xffffffff,
        }
    } else {
        Skin {
            clean,
            card: 0xffffffff,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            faint: 0xc2c2c2ff,
            line: 0xecececff,
            link: 0xd6d6d6ff,
            fill: 0xf2f2f2ff,
            idle: 0xf5f5f5ff,
            wait: 0xfafafaff,
            area: 0xffffffff,
            grid: 0xedededff,
            accent: 0x4fb0feff,
            accent_soft: 0xa9d9ffff,
            accent_bg: 0xedf7ffff,
            ok: 0x1e8a4fff,
            ok_soft: 0x9fd9b7ff,
            ok_bg: 0xe6f6edff,
            fail: 0xb25e00ff,
            fail_soft: 0xffb35cff,
            fail_bg: 0xfdf1e3ff,
            tray: 0xf0f0f0ff,
        }
    }
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn alpha(color: u32, opacity: f32) -> u32 {
    let a = (opacity.clamp(0., 1.) * 255.).round() as u32;
    (color & 0xffff_ff00) | a
}

pub(super) fn mul_a(color: u32, factor: f32) -> u32 {
    let a = ((color & 0xff) as f32 * factor.clamp(0., 1.)).round() as u32;
    (color & 0xffff_ff00) | a.min(255)
}

fn bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..6 {
        let u = 1. - t;
        let xt = 3. * u * u * t * x1 + 3. * u * t * t * x2 + t * t * t;
        let dx = 3. * u * u * x1 + 6. * u * t * (x2 - x1) + 3. * t * t * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        t = (t - (xt - x) / dx).clamp(0., 1.);
    }
    let u = 1. - t;
    3. * u * u * t * y1 + 3. * u * t * t * y2 + t * t * t
}

pub(super) fn ease_soft(t: f32) -> f32 {
    bezier(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_css(t: f32) -> f32 {
    bezier(t, 0.25, 0.1, 0.25, 1.)
}

pub(super) fn ease_io(t: f32) -> f32 {
    bezier(t, 0.42, 0., 0.58, 1.)
}

fn ease_light(t: f32) -> f32 {
    bezier(t, 0.45, 0., 0.55, 1.)
}

fn layer(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            layer(0., 0., 0., 0.5, 0x0000000f),
            layer(0., 1., 1., -1., 0x0000001a),
            layer(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![
            layer(0., 0., 0., 1., 0xecececff),
            layer(0., 1., 2., 0., 0x0000000a),
        ]
    }
}

pub(super) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            layer(0., 0., 0., 0.5, 0x00000014),
            layer(0., 4., 12., -4., 0x0000001f),
            layer(0., 16., 32., -12., 0x00000029),
        ]
    } else {
        vec![
            layer(0., 0., 0., 1., 0xecececff),
            layer(0., 8., 24., -6., 0x00000029),
        ]
    }
}

pub(super) fn badge_shadow(clean: bool) -> Vec<BoxShadow> {
    let line = if clean { 0x0000000f } else { 0xecececff };
    vec![
        layer(0., 0., 0., 0.5, line),
        layer(0., 1., 2., 0., 0x00000014),
    ]
}

pub(super) fn halo(clean: bool, soft: u32, bg: u32, keep: bool) -> Vec<BoxShadow> {
    let (ring, glow) = if clean { (1., 4.) } else { (1.5, 5.) };
    let mut rings = vec![layer(0., 0., 0., ring, soft), layer(0., 0., 0., glow, bg)];
    if keep {
        rings.extend(card_shadow(clean));
    }
    rings
}

pub(super) fn fail_ring(clean: bool, soft: u32) -> Vec<BoxShadow> {
    let mut rings = vec![layer(0., 0., 0., 1., soft)];
    rings.extend(card_shadow(clean));
    rings
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Glyph {
    Route,
    Bubble,
    BubbleOn,
    Clock,
    Claude,
    Openai,
    Gemini,
    Grok,
    Amazon,
    Microsoft,
    Google,
    Hubspot,
    Slack,
}

pub(super) fn glyph(kind: Glyph, size: f32, ink: u32, alt: u32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint_glyph(
                kind,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                size,
                ink,
                alt,
                window,
            );
        },
    )
    .w(px(size))
    .h(px(size))
    .into_any_element()
}

fn paint_glyph(kind: Glyph, ox: f32, oy: f32, size: f32, ink: u32, alt: u32, window: &mut Window) {
    match kind {
        Glyph::Route => {
            let (x, y, s) = fit(ox, oy, size, 16., 16.);
            paint_disk(window, x + 3.5 * s, y + 3.5 * s, 1.75 * s, alpha(ink, 0.45));
            paint_disk(window, x + 12.5 * s, y + 8. * s, 1.75 * s, alpha(ink, 0.45));
            paint_disk(window, x + 3.5 * s, y + 12.5 * s, 2.25 * s, ink);
            paint_stroke(window, ROUTE_D, x, y, s, 1.3, alpha(ink, 0.7));
        }
        Glyph::Bubble | Glyph::BubbleOn => {
            let on = kind == Glyph::BubbleOn;
            let (x, y, s) = fit(ox, oy, size, 16., 16.);
            if on {
                paint_fill(window, BUBBLE_D, x, y, s, 0., 0., ink);
            }
            paint_stroke(window, BUBBLE_D, x, y, s, 1.3, ink);
            paint_stroke(window, BUBBLE_L, x, y, s, 1.3, if on { alt } else { ink });
        }
        Glyph::Clock => {
            let (x, y, s) = fit(ox, oy, size, 12., 12.);
            let mut path = stroke_pen(1.2 * s);
            disk(&mut path, x + 6. * s, y + 6. * s, 4.6 * s);
            path.move_to(point(px(x + 6. * s), px(y + 3.6 * s)));
            path.line_to(point(px(x + 6. * s), px(y + 6. * s)));
            path.line_to(point(px(x + 7.6 * s), px(y + 7. * s)));
            if let Ok(built) = path.build() {
                window.paint_path(built, hue(ink));
            }
        }
        Glyph::Claude => {
            let (x, y, s) = fit(ox, oy, size, 1200., 1200.);
            paint_fill(window, CLAUDE_D, x, y, s, 0., 0., 0xd97757ff);
        }
        Glyph::Openai => {
            let (x, y, s) = fit(ox, oy, size, 24., 24.);
            paint_fill(window, OPENAI_D, x, y, s, 0., 0., ink);
        }
        Glyph::Gemini => {
            let (x, y, s) = fit(ox, oy, size, 24., 24.);
            paint_fill(window, GEMINI_D, x, y, s, 0., 0., 0x1c69ffff);
        }
        Glyph::Grok => {
            let (x, y, s) = fit(ox, oy, size, 33.4, 32.);
            paint_fill(window, GROK_A, x, y, s, 0., 0., ink);
            paint_fill(window, GROK_B, x, y, s, 0., 0., ink);
        }
        Glyph::Amazon => {
            let (x, y, s) = fit(ox, oy, size, 24., 24.);
            paint_fill(window, AWS_D, x, y, s, 0., 0., ink);
        }
        Glyph::Microsoft => {
            let (x, y, s) = fit(ox, oy, size, 24., 24.);
            paint_fill(window, MS_0, x, y, s, 0., 0., 0xf25022ff);
            paint_fill(window, MS_1, x, y, s, 0., 0., 0x7fba00ff);
            paint_fill(window, MS_2, x, y, s, 0., 0., 0x00a4efff);
            paint_fill(window, MS_3, x, y, s, 0., 0., 0xffb900ff);
        }
        Glyph::Google => {
            let (x, y, s) = fit(ox, oy, size, 24., 24.);
            paint_fill(window, GOOG_0, x, y, s, 0., 0., 0x4285f4ff);
            paint_fill(window, GOOG_1, x, y, s, 0., 0., 0x34a853ff);
            paint_fill(window, GOOG_2, x, y, s, 0., 0., 0xfbbc05ff);
            paint_fill(window, GOOG_3, x, y, s, 0., 0., 0xea4335ff);
        }
        Glyph::Hubspot => {
            let (x, y, s) = fit(ox, oy, size, 24., 24.);
            paint_fill(window, HUB_D, x, y, s, 0., 0., 0xff7a59ff);
        }
        Glyph::Slack => {
            let (x, y, s) = fit(ox, oy, size, 49.883, 49.877);
            let marks = [
                (SLACK_0, 0x36c5f0ff, 0., 0.),
                (SLACK_1, 0x36c5f0ff, 0., 0.),
                (SLACK_2, 0x2eb67dff, 26.28, 0.),
                (SLACK_3, 0x2eb67dff, 26.28, 0.),
                (SLACK_4, 0xe01e5aff, 0., 26.28),
                (SLACK_5, 0xe01e5aff, 0., 26.28),
                (SLACK_6, 0xecb22eff, 26.28, 26.28),
                (SLACK_7, 0xecb22eff, 26.28, 26.28),
            ];
            for (d, color, dx, dy) in marks {
                paint_fill(window, d, x, y, s, dx, dy, color);
            }
        }
    }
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
    s: f32,
    dx: f32,
    dy: f32,
    color: u32,
) {
    let mut path = fill_pen();
    trace(d, &mut path, ox + dx * s, oy + dy * s, s, s);
    if !d.trim_end().ends_with(['z', 'Z']) {
        path.close();
    }
    if let Ok(built) = path.build() {
        window.paint_path(built, hue(color));
    }
}

fn paint_stroke(window: &mut Window, d: &str, ox: f32, oy: f32, s: f32, width: f32, color: u32) {
    let mut path = stroke_pen(width * s);
    trace(d, &mut path, ox, oy, s, s);
    if let Ok(built) = path.build() {
        window.paint_path(built, hue(color));
    }
}

fn paint_disk(window: &mut Window, cx: f32, cy: f32, r: f32, color: u32) {
    let mut path = fill_pen();
    disk(&mut path, cx, cy, r);
    if let Ok(built) = path.build() {
        window.paint_path(built, hue(color));
    }
}

pub(super) fn dot_field(w: f32, h: f32, color: u32, r: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let mut path = fill_pen();
            let mut y = 0.;
            while y < h {
                let mut x = 0.;
                while x < w {
                    disk(&mut path, ox + x, oy + y, r);
                    x += 12.;
                }
                y += 12.;
            }
            if let Ok(built) = path.build() {
                window.paint_path(built, hue(color));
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

#[derive(Clone, Copy)]
pub(super) struct Dash {
    pub y0: f32,
    pub y1: f32,
    pub color: u32,
    pub width: f32,
    pub on: f32,
    pub off: f32,
}

#[derive(Clone, Copy)]
enum BendMode {
    Dash(f32, f32),
    Draw(f32),
}

pub(super) fn dash_layer(rows: Vec<Dash>) -> AnyElement {
    if rows.is_empty() {
        return div().into_any_element();
    }
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            for row in &rows {
                paint_bend(
                    window,
                    ox,
                    oy,
                    row.y0,
                    row.y1,
                    row.color,
                    row.width,
                    BendMode::Dash(row.on, row.off),
                );
            }
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(0.))
    .w(px(LINK_W))
    .h(px(COL_H))
    .into_any_element()
}

pub(super) fn draw_link(
    id: impl Into<ElementId>,
    y0: f32,
    y1: f32,
    color: u32,
    width: f32,
    delay: u64,
    dur: u64,
) -> AnyElement {
    let shell = div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(LINK_W))
        .h(px(COL_H));
    let id = id.into();
    if delay == 0 {
        shell
            .with_animation(
                id,
                Animation::new(Duration::from_millis(dur)).with_easing(ease_soft),
                move |el, t| el.child(bend_canvas(y0, y1, color, width, BendMode::Draw(t))),
            )
            .into_any_element()
    } else {
        shell
            .opacity(0.001)
            .with_animations(
                id,
                vec![
                    Animation::new(Duration::from_millis(delay)),
                    Animation::new(Duration::from_millis(dur)).with_easing(ease_soft),
                ],
                move |el, ix, t| {
                    let p = if ix == 0 { 0. } else { t };
                    el.opacity(1.)
                        .child(bend_canvas(y0, y1, color, width, BendMode::Draw(p)))
                },
            )
            .into_any_element()
    }
}

pub(super) fn fade_link(
    id: impl Into<ElementId>,
    y0: f32,
    y1: f32,
    color: u32,
    width: f32,
    on: f32,
    off: f32,
) -> AnyElement {
    div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(LINK_W))
        .h(px(COL_H))
        .with_animation(
            id,
            Animation::new(Duration::from_millis(500)).with_easing(ease_css),
            move |el, t| {
                el.opacity(t.max(0.001)).child(bend_canvas(
                    y0,
                    y1,
                    color,
                    width,
                    BendMode::Dash(on, off),
                ))
            },
        )
        .into_any_element()
}

pub(super) fn light_link(id: &str, y0: f32, y1: f32, color: u32) -> AnyElement {
    let travel = div().w(px(LINK_W)).h(px(COL_H)).with_animation(
        format!("{id}-run"),
        Animation::new(Duration::from_millis(1400))
            .repeat()
            .with_easing(ease_light),
        move |el, t| el.child(light_canvas(y0, y1, color, t)),
    );
    div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(LINK_W))
        .h(px(COL_H))
        .opacity(0.001)
        .child(travel)
        .with_animations(
            format!("{id}-in"),
            vec![
                Animation::new(Duration::from_millis(300)),
                Animation::new(Duration::from_millis(400)).with_easing(ease_css),
            ],
            |el, ix, t| {
                if ix == 0 {
                    el.opacity(0.001)
                } else {
                    el.opacity(t.max(0.001))
                }
            },
        )
        .into_any_element()
}

fn bend_canvas(y0: f32, y1: f32, color: u32, width: f32, mode: BendMode) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint_bend(
                window,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                y0,
                y1,
                color,
                width,
                mode,
            );
        },
    )
    .w(px(LINK_W))
    .h(px(COL_H))
    .into_any_element()
}

fn light_canvas(y0: f32, y1: f32, color: u32, travel: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint_light(
                window,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                y0,
                y1,
                color,
                travel,
            );
        },
    )
    .w(px(LINK_W))
    .h(px(COL_H))
    .into_any_element()
}

fn paint_bend(
    window: &mut Window,
    ox: f32,
    oy: f32,
    y0: f32,
    y1: f32,
    color: u32,
    width: f32,
    mode: BendMode,
) {
    let len = bend_len(y0, y1);
    let mut path = stroke_pen(width);
    match mode {
        BendMode::Draw(p) if p < 0.02 => return,
        BendMode::Draw(p) if p < 0.985 => {
            path = path.dash_array(&[px((len * p).max(0.4)), px(len)]);
        }
        BendMode::Dash(on, off) => {
            path = path.dash_array(&[px((len * on).max(0.4)), px((len * off).max(0.4))]);
        }
        BendMode::Draw(_) => {}
    }
    emit_bend(&mut path, ox, oy, y0, y1);
    if let Ok(built) = path.build() {
        window.paint_path(built, hue(color));
    }
}

fn paint_light(window: &mut Window, ox: f32, oy: f32, y0: f32, y1: f32, color: u32, travel: f32) {
    let span = (LINK_W * 0.7).min(120.);
    let origin = -span + travel.clamp(0., 1.) * (LINK_W + span);
    for step in 0..5 {
        let x0 = origin + span * (step as f32) / 5.;
        let x1 = origin + span * (step as f32 + 1.) / 5.;
        let lo = x0.max(0.);
        let hi = x1.min(LINK_W);
        if hi - lo < 0.6 {
            continue;
        }
        let u = (step as f32 + 0.5) / 5.;
        let tent = if u < 0.5 { u * 2. } else { (1. - u) * 2. };
        if tent < 0.05 {
            continue;
        }
        let t0 = t_at_x(y0, y1, lo);
        let t1 = t_at_x(y0, y1, hi);
        if t1 - t0 < 0.004 {
            continue;
        }
        let piece = sub_bend(y0, y1, t0, t1);
        let mut path = stroke_pen(2.5);
        let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
        path.move_to(p(piece[0].0, piece[0].1));
        path.cubic_bezier_to(
            p(piece[3].0, piece[3].1),
            p(piece[1].0, piece[1].1),
            p(piece[2].0, piece[2].1),
        );
        if let Ok(built) = path.build() {
            window.paint_path(built, hue(alpha(color, tent)));
        }
    }
}

fn emit_bend(path: &mut PathBuilder, ox: f32, oy: f32, y0: f32, y1: f32) {
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    path.move_to(p(0., y0));
    path.cubic_bezier_to(p(LINK_W, y1), p(LINK_W * 0.55, y0), p(LINK_W * 0.45, y1));
}

fn bend_at(y0: f32, y1: f32, t: f32) -> (f32, f32) {
    let u = 1. - t;
    let w = LINK_W;
    let x = 3. * u * u * t * (0.55 * w) + 3. * u * t * t * (0.45 * w) + t * t * t * w;
    let y = u * u * u * y0 + 3. * u * u * t * y0 + 3. * u * t * t * y1 + t * t * t * y1;
    (x, y)
}

fn bend_len(y0: f32, y1: f32) -> f32 {
    let mut len = 0.;
    let mut prev = (0., y0);
    for step in 1..=16 {
        let next = bend_at(y0, y1, step as f32 / 16.);
        let dx = next.0 - prev.0;
        let dy = next.1 - prev.1;
        len += (dx * dx + dy * dy).sqrt();
        prev = next;
    }
    len.max(1.)
}

fn t_at_x(y0: f32, y1: f32, x: f32) -> f32 {
    let x = x.clamp(0., LINK_W);
    let mut lo = 0f32;
    let mut hi = 1f32;
    for _ in 0..18 {
        let mid = (lo + hi) * 0.5;
        if bend_at(y0, y1, mid).0 < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) * 0.5
}

fn sub_bend(y0: f32, y1: f32, t0: f32, t1: f32) -> [(f32, f32); 4] {
    let p0 = (0., y0);
    let p1 = (LINK_W * 0.55, y0);
    let p2 = (LINK_W * 0.45, y1);
    let p3 = (LINK_W, y1);
    let (_, right) = split_cubic(p0, p1, p2, p3, t0.clamp(0., 0.999));
    let u = ((t1 - t0) / (1. - t0).max(0.001)).clamp(0., 1.);
    let (left, _) = split_cubic(right[0], right[1], right[2], right[3], u);
    left
}

fn split_cubic(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    t: f32,
) -> ([(f32, f32); 4], [(f32, f32); 4]) {
    let mix = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    let a = mix(p0, p1);
    let b = mix(p1, p2);
    let c = mix(p2, p3);
    let d = mix(a, b);
    let e = mix(b, c);
    let f = mix(d, e);
    ([p0, a, d, f], [f, e, c, p3])
}

fn disk(path: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
    let k = 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k * r), p(cx + k * r, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k * r, cy + r), p(cx - r, cy + k * r));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k * r), p(cx - k * r, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k * r, cy - r), p(cx + r, cy - k * r));
    path.close();
}

fn stroke_pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn fill_pen() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(opt) = &mut path.style {
        opt.fill_rule = FillRule::NonZero;
    }
    path
}

#[rustfmt::skip]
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
        if i >= b.len() { break; }
        if is_cmd(b[i]) { cmd = b[i]; i += 1; }
        else if cmd == 0 || cmd == b'Z' || cmd == b'z' { break; }
        let rel = cmd.is_ascii_lowercase();
        match cmd {
            b'M' | b'm' => {
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.move_to(map(x, y));
                cx = x; cy = y; sx0 = x; sy0 = y; cubic = false; quad = false;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.line_to(map(x, y));
                cx = x; cy = y; cubic = false; quad = false;
            }
            b'H' | b'h' => {
                let Some(x) = read_num(b, &mut i) else { break };
                let x = if rel { cx + x } else { x };
                path.line_to(map(x, cy));
                cx = x; cubic = false; quad = false;
            }
            b'V' | b'v' => {
                let Some(y) = read_num(b, &mut i) else { break };
                let y = if rel { cy + y } else { y };
                path.line_to(map(cx, y));
                cy = y; cubic = false; quad = false;
            }
            b'C' | b'c' => {
                let Some((x1, y1)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x2, y2)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.cubic_bezier_to(map(x, y), map(x1, y1), map(x2, y2));
                ctrl = (x2, y2); cubic = true; quad = false; cx = x; cy = y;
            }
            b'S' | b's' => {
                let Some((x2, y2)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                let c1 = if cubic { (2. * cx - ctrl.0, 2. * cy - ctrl.1) } else { (cx, cy) };
                path.cubic_bezier_to(map(x, y), map(c1.0, c1.1), map(x2, y2));
                ctrl = (x2, y2); cubic = true; quad = false; cx = x; cy = y;
            }
            b'Q' | b'q' | b'T' | b't' => {
                let q = if cmd == b'T' || cmd == b't' {
                    if quad { (2. * cx - ctrl.0, 2. * cy - ctrl.1) } else { (cx, cy) }
                } else {
                    let Some(q) = pair(b, &mut i, rel, cx, cy) else { break };
                    q
                };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                let c1 = (cx + (q.0 - cx) * 2. / 3., cy + (q.1 - cy) * 2. / 3.);
                let c2 = (x + (q.0 - x) * 2. / 3., y + (q.1 - y) * 2. / 3.);
                path.cubic_bezier_to(map(x, y), map(c1.0, c1.1), map(c2.0, c2.1));
                ctrl = q; cubic = false; quad = true; cx = x; cy = y;
            }
            b'A' | b'a' => {
                let Some(rx) = read_num(b, &mut i) else { break };
                let Some(ry) = read_num(b, &mut i) else { break };
                let Some(rot) = read_num(b, &mut i) else { break };
                let Some(large) = read_flag(b, &mut i) else { break };
                let Some(sweep) = read_flag(b, &mut i) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                if rx.abs() < 1e-4 || ry.abs() < 1e-4 {
                    path.line_to(map(x, y));
                } else {
                    path.arc_to(point(px(rx.abs() * sx.abs()), px(ry.abs() * sy.abs())), px(rot), large, sweep, map(x, y));
                }
                cx = x; cy = y; cubic = false; quad = false;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx0; cy = sy0; cubic = false; quad = false; cmd = 0;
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

const ROUTE_D: &str = "M5.2 3.5h4.3a3 3 0 0 1 0 6H6.3a1.5 1.5 0 0 0 0 3";
const BUBBLE_D: &str = "M3 4.5A1.5 1.5 0 0 1 4.5 3h7A1.5 1.5 0 0 1 13 4.5v5a1.5 1.5 0 0 1-1.5 1.5H8l-3 2.5V11h-.5A1.5 1.5 0 0 1 3 9.5v-5Z";
const BUBBLE_L: &str = "M5.75 6.25h4.5M5.75 8.25h2.75";
const CLAUDE_D: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const OPENAI_D: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const GEMINI_D: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81";
const GROK_A: &str = "M12.8734 20.5407L23.9549 12.3506C24.4982 11.9491 25.2747 12.1057 25.5336 12.7294C26.896 16.0185 26.2873 19.9712 23.5766 22.6851C20.866 25.3989 17.0944 25.9941 13.6471 24.6386L9.88123 26.3843C15.2826 30.0806 21.8416 29.1665 25.9403 25.0601C29.1914 21.8051 30.1983 17.3683 29.2568 13.3673L29.2653 13.3758C27.9 7.49809 29.601 5.14871 33.0853 0.344576C33.1677 0.230667 33.2502 0.116757 33.3327 0L28.7476 4.59055V4.57631L12.8706 20.5436";
const GROK_B: &str = "M10.5867 22.5312C6.70979 18.8234 7.37821 13.0852 10.6862 9.77618C13.1323 7.3271 17.14 6.32755 20.6385 7.79698L24.3959 6.05986C23.719 5.57005 22.8514 5.04322 21.8559 4.67301C17.3562 2.81914 11.969 3.7418 8.31115 7.40114C4.79271 10.9238 3.68626 16.3402 5.58628 20.9621C7.0056 24.4164 4.67893 26.8597 2.3352 29.3259C1.50465 30.2001 0.67126 31.0744 0 31.9999L10.5838 22.534";
const AWS_D: &str = "M6.763 10.036c0 .296.032.535.088.71.064.176.144.368.256.576.04.063.056.127.056.183 0 .08-.048.16-.152.24l-.503.335a.383.383 0 0 1-.208.072c-.08 0-.16-.04-.239-.112a2.47 2.47 0 0 1-.287-.375 6.18 6.18 0 0 1-.248-.471c-.622.734-1.405 1.101-2.347 1.101-.67 0-1.205-.191-1.596-.574-.391-.384-.59-.894-.59-1.533 0-.678.239-1.23.726-1.644.487-.415 1.133-.623 1.955-.623.272 0 .551.024.846.064.296.04.6.104.918.176v-.583c0-.607-.127-1.03-.375-1.277-.255-.248-.686-.367-1.3-.367-.28 0-.568.031-.863.103-.295.072-.583.16-.862.272a2.287 2.287 0 0 1-.28.104.488.488 0 0 1-.127.023c-.112 0-.168-.08-.168-.247v-.391c0-.128.016-.224.056-.28a.597.597 0 0 1 .224-.167c.279-.144.614-.264 1.005-.36a4.84 4.84 0 0 1 1.246-.151c.95 0 1.644.216 2.091.647.439.43.662 1.085.662 1.963v2.586zm-3.24 1.214c.263 0 .534-.048.822-.144.287-.096.543-.271.758-.51.128-.152.224-.32.272-.512.047-.191.08-.423.08-.694v-.335a6.66 6.66 0 0 0-.735-.136 6.02 6.02 0 0 0-.75-.048c-.535 0-.926.104-1.19.32-.263.215-.39.518-.39.917 0 .375.095.655.295.846.191.2.47.296.838.296zm6.41.862c-.144 0-.24-.024-.304-.08-.064-.048-.12-.16-.168-.311L7.586 5.55a1.398 1.398 0 0 1-.072-.32c0-.128.064-.2.191-.2h.783c.151 0 .255.025.31.08.065.048.113.16.16.312l1.342 5.284 1.245-5.284c.04-.16.088-.264.151-.312a.549.549 0 0 1 .32-.08h.638c.152 0 .256.025.32.08.063.048.12.16.151.312l1.261 5.348 1.381-5.348c.048-.16.104-.264.16-.312a.52.52 0 0 1 .311-.08h.743c.127 0 .2.065.2.2 0 .04-.009.08-.017.128a1.137 1.137 0 0 1-.056.2l-1.923 6.17c-.048.16-.104.263-.168.311a.51.51 0 0 1-.303.08h-.687c-.151 0-.255-.024-.32-.08-.063-.056-.119-.16-.15-.32l-1.238-5.148-1.23 5.14c-.04.16-.087.264-.15.32-.065.056-.177.08-.32.08zm10.256.215c-.415 0-.83-.048-1.229-.143-.399-.096-.71-.2-.918-.32-.128-.071-.215-.151-.247-.223a.563.563 0 0 1-.048-.224v-.407c0-.167.064-.247.183-.247.048 0 .096.008.144.024.048.016.12.048.2.08.271.12.566.215.878.279.319.064.63.096.95.096.502 0 .894-.088 1.165-.264a.86.86 0 0 0 .415-.758.777.777 0 0 0-.215-.559c-.144-.151-.416-.287-.807-.415l-1.157-.36c-.583-.183-1.014-.454-1.277-.813a1.902 1.902 0 0 1-.4-1.158c0-.335.073-.63.216-.886.144-.255.335-.479.575-.654.24-.184.51-.32.83-.415.32-.096.655-.136 1.006-.136.175 0 .359.008.535.032.183.024.35.056.518.088.16.04.312.08.455.127.144.048.256.096.336.144a.69.69 0 0 1 .24.2.43.43 0 0 1 .071.263v.375c0 .168-.064.256-.184.256a.83.83 0 0 1-.303-.096 3.652 3.652 0 0 0-1.532-.311c-.455 0-.815.071-1.062.223-.248.152-.375.383-.375.71 0 .224.08.416.24.567.159.152.454.304.877.44l1.134.358c.574.184.99.44 1.237.767.247.327.367.702.367 1.117 0 .343-.072.655-.207.926-.144.272-.336.511-.583.703-.248.2-.543.343-.886.447-.36.111-.734.167-1.142.167zM21.698 16.207c-2.626 1.94-6.442 2.969-9.722 2.969-4.598 0-8.74-1.7-11.87-4.526-.247-.223-.024-.527.272-.351 3.384 1.963 7.559 3.153 11.877 3.153 2.914 0 6.114-.607 9.06-1.852.439-.2.814.287.383.607zM22.792 14.961c-.336-.43-2.22-.207-3.074-.103-.255.032-.295-.192-.063-.36 1.5-1.053 3.967-.75 4.254-.399.287.36-.08 2.826-1.485 4.007-.215.184-.423.088-.327-.151.32-.79 1.03-2.57.695-2.994z";
const MS_0: &str = "M1 1h10.5v10.5H1z";
const MS_1: &str = "M12.5 1H23v10.5H12.5z";
const MS_2: &str = "M1 12.5h10.5V23H1z";
const MS_3: &str = "M12.5 12.5H23V23H12.5z";
const GOOG_0: &str = "M23.5 12.27c0-.85-.08-1.67-.22-2.45H12v4.64h6.45a5.52 5.52 0 0 1-2.39 3.62v3h3.87c2.26-2.08 3.57-5.15 3.57-8.81Z";
const GOOG_1: &str = "M12 24c3.24 0 5.96-1.07 7.94-2.9l-3.87-3c-1.08.72-2.45 1.15-4.07 1.15-3.13 0-5.78-2.11-6.73-4.95H1.27v3.1A12 12 0 0 0 12 24Z";
const GOOG_2: &str = "M5.27 14.3a7.2 7.2 0 0 1 0-4.6V6.6h-4a12 12 0 0 0 0 10.8l4-3.1Z";
const GOOG_3: &str = "M12 4.75c1.76 0 3.34.6 4.59 1.8l3.43-3.43A11.5 11.5 0 0 0 12 0 12 12 0 0 0 1.27 6.6l4 3.1C6.22 6.86 8.87 4.75 12 4.75Z";
const HUB_D: &str = "M18.164 7.93V5.084a2.198 2.198 0 001.267-1.978v-.067A2.2 2.2 0 0017.238.845h-.067a2.2 2.2 0 00-2.193 2.193v.067a2.196 2.196 0 001.252 1.973l.013.006v2.852a6.22 6.22 0 00-2.969 1.31l.012-.01-7.828-6.095A2.497 2.497 0 104.3 4.656l-.012.006 7.697 5.991a6.176 6.176 0 00-1.038 3.446c0 1.343.425 2.588 1.147 3.607l-.013-.02-2.342 2.343a1.968 1.968 0 00-.58-.095h-.002a2.033 2.033 0 102.033 2.033 1.978 1.978 0 00-.1-.595l.005.014 2.317-2.317a6.247 6.247 0 104.782-11.134l-.036-.005zm-.964 9.378a3.206 3.206 0 113.215-3.207v.002a3.206 3.206 0 01-3.207 3.207z";
const SLACK_0: &str = "M18.3549 10.4784C15.4713 10.4784 13.1157 8.12279 13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V10.4784H18.3549Z";
const SLACK_1: &str = "M18.3575 13.12C21.2411 13.12 23.5967 15.4756 23.5967 18.3592C23.5967 21.2428 21.2411 23.5984 18.3575 23.5984H5.2392C2.35561 23.5984 0 21.2428 0 18.3592C0 15.4756 2.35561 13.12 5.2392 13.12H18.3575Z";
const SLACK_2: &str = "M13.1244 18.3592C13.1244 15.4756 15.48 13.12 18.3636 13.12C21.2472 13.12 23.6028 15.4756 23.6028 18.3592C23.6028 21.2428 21.2472 23.5984 18.3636 23.5984H13.1244V18.3592Z";
const SLACK_3: &str = "M10.4785 18.3575C10.4785 21.2411 8.12286 23.5967 5.23927 23.5967C2.35568 23.5967 7.4362e-05 21.2411 7.4362e-05 18.3575V5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0C8.12286 0 10.4785 2.35561 10.4785 5.2392V18.3575Z";
const SLACK_4: &str = "M10.4784 5.2392C10.4784 8.12279 8.12279 10.4784 5.2392 10.4784C2.35561 10.4784 0 8.12279 0 5.2392C0 2.35561 2.35561 0 5.2392 0H10.4784V5.2392Z";
const SLACK_5: &str = "M13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V18.3575C23.5941 21.2411 21.2385 23.5967 18.3549 23.5967C15.4713 23.5967 13.1157 21.2411 13.1157 18.3575V5.2392Z";
const SLACK_6: &str = "M5.23927 13.1157C8.12286 13.1157 10.4785 15.4713 10.4785 18.3549C10.4785 21.2385 8.12286 23.5941 5.23927 23.5941C2.35568 23.5941 7.4362e-05 21.2385 7.4362e-05 18.3549V13.1157H5.23927Z";
const SLACK_7: &str = "M5.23927 10.4784C2.35568 10.4784 7.4362e-05 8.12279 7.4362e-05 5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0H18.3576C21.2412 0 23.5968 2.35561 23.5968 5.2392C23.5968 8.12279 21.2412 10.4784 18.3576 10.4784H5.23927Z";
