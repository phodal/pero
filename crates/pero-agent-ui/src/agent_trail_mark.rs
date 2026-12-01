//! Vector marks for Agent Trail. Strokes are viewBox units; paint adds the
//! canvas origin, and curves go through `cubic_bezier_to`.

use std::f32::consts::PI;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::lanes::Look;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease(clean: bool, t: f32) -> f32 {
    if clean {
        bez(t, 0.22, 1.0, 0.36, 1.0)
    } else {
        bez(t, 0.32, 0.72, 0.24, 1.0)
    }
}

pub(super) fn ease_std(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.0)
}

fn ease_out(t: f32) -> f32 {
    bez(t, 0.0, 0.0, 0.58, 1.0)
}

fn ease_run(t: f32) -> f32 {
    if t >= 0.62 {
        1.0
    } else {
        bez(t / 0.62, 0.45, 0.0, 0.3, 1.0)
    }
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

pub(super) struct Skin {
    pub clean: bool,
    pub card: Hsla,
    pub tray: Hsla,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub divider: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub wash: Hsla,
    pub orange: Hsla,
    pub badge: Hsla,
    pub badge_wash: Hsla,
    pub red: Hsla,
    pub red_wash: Hsla,
    pub width: f32,
    pub font: f32,
    pub count: f32,
    pub sub_font: f32,
    pub outer_radius: f32,
    pub inner_radius: f32,
    pub shadow: Vec<BoxShadow>,
    pub logo_shadow: Vec<BoxShadow>,
    pub btn_shadow: Vec<BoxShadow>,
    pub btn_hot: Vec<BoxShadow>,
    pub need_shadow: Vec<BoxShadow>,
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let card = hue(0xffffffff);
    let line = hue(if clean { 0x0000001a } else { 0xe4e4e4ff });
    let divider = hue(if clean { 0x0000000f } else { 0xecececff });
    let logo = vec![
        BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.)),
    ];
    let shadow = if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), divider).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    };
    Skin {
        clean,
        card,
        tray: hue(if clean { 0xffffffff } else { 0xf0f0f0ff }),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        faint: hue(if clean { 0x00000045 } else { 0xb8b8b8ff }),
        line,
        divider,
        hover: hue(if clean { 0x00000009 } else { 0x00000008 }),
        accent: hue(0x0190feff),
        wash: hue(if clean { 0x0190fe1f } else { 0xe3f3ffff }),
        orange: hue(0xf28a2eff),
        badge: hue(0xb25e00ff),
        badge_wash: hue(0xf28a2e1f),
        red: hue(0xf04438ff),
        red_wash: hue(if clean { 0xf044381f } else { 0xfdeceaff }),
        width: if clean { 380. } else { 392. },
        font: if clean { 13. } else { 14. },
        count: if clean { 12. } else { 13. },
        sub_font: if clean { 12. } else { 13. },
        outer_radius: if clean { 12. } else { 16. },
        inner_radius: 12.,
        shadow,
        logo_shadow: logo,
        btn_shadow: vec![
            BoxShadow::new(px(0.), px(0.), divider).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000f)).blur_radius(px(2.)),
        ],
        btn_hot: vec![
            BoxShadow::new(px(0.), px(0.), line).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a)).blur_radius(px(3.)),
        ],
        need_shadow: vec![BoxShadow::new(px(0.), px(0.), hue(0xb25e004d))
            .spread_radius(px(1.))
            .inset()],
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Pending,
    Done,
    Running,
    Gate,
    Waiting,
    /// The checkout demo never fails a step. The mark is here so the state still paints.
    #[allow(dead_code)]
    Failed,
    Declined,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Brand {
    Claude,
    Linear,
    Vercel,
    GitHub,
    Notion,
}

pub(super) fn mark(kind: Kind, key: &str, skin: &Skin) -> AnyElement {
    let slot = div().relative().size(px(16.));
    match kind {
        Kind::Pending => slot
            .child(disc(skin.card, skin.line, 1.5))
            .into_any_element(),
        Kind::Done => slot
            .child(popped(key, skin, skin.wash, None))
            .child(check_layer(key, skin))
            .into_any_element(),
        Kind::Waiting => slot
            .child(popped(key, skin, skin.badge_wash, None))
            .child(icon_layer(pause_icon, skin.badge))
            .into_any_element(),
        Kind::Failed => slot
            .child(popped(key, skin, skin.red_wash, None))
            .child(icon_layer(cross_icon, skin.red))
            .into_any_element(),
        Kind::Declined => {
            let ring = BoxShadow::new(px(0.), px(0.), skin.divider)
                .spread_radius(px(1.))
                .inset();
            slot.child(popped(key, skin, skin.hover, Some(ring)))
                .child(icon_layer(minus_icon, skin.muted))
                .into_any_element()
        }
        Kind::Running => {
            let card = skin.card;
            let wash = skin.wash;
            let accent = skin.accent;
            let id = format!("atr-spin-{key}");
            slot.with_animation(
                id,
                Animation::new(Duration::from_millis(900)).repeat(),
                move |el, t| {
                    el.child(
                        canvas(
                            move |_, _, _| {},
                            move |bounds, _, window, _| {
                                paint_spin(t, card, wash, accent, bounds, window)
                            },
                        )
                        .size(px(16.)),
                    )
                },
            )
            .into_any_element()
        }
        Kind::Gate => {
            let card = skin.card;
            let orange = skin.orange;
            slot.child(
                canvas(
                    move |_, _, _| {},
                    move |bounds, _, window, _| paint_gate(card, orange, bounds, window),
                )
                .size(px(16.)),
            )
            .into_any_element()
        }
    }
}

fn disc(fill: Hsla, ring: Hsla, width: f32) -> AnyElement {
    div()
        .size(px(16.))
        .rounded_full()
        .bg(fill)
        .shadow(vec![BoxShadow::new(px(0.), px(0.), ring)
            .spread_radius(px(width))
            .inset()])
        .into_any_element()
}

fn popped(key: &str, skin: &Skin, fill: Hsla, ring: Option<BoxShadow>) -> AnyElement {
    let clean = skin.clean;
    let id = format!("atr-pop-{key}");
    let mut dot = div().rounded_full().bg(fill);
    if let Some(ring) = ring {
        dot = dot.shadow(vec![ring]);
    }
    div()
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .child(dot.with_animation(
            id,
            Animation::new(Duration::from_millis(380)),
            move |el, t| {
                let e = ease(clean, t);
                el.size(px(8. + 8. * e)).opacity(e.max(0.001))
            },
        ))
        .into_any_element()
}

fn check_layer(key: &str, skin: &Skin) -> AnyElement {
    let clean = skin.clean;
    let accent = skin.accent;
    let id = format!("atr-draw-{key}");
    div()
        .absolute()
        .inset_0()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(480)),
            move |el, t| {
                let u = ((t * 480. - 120.) / 360.).clamp(0., 1.);
                let reveal = ease(clean, u);
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_check(reveal, accent, bounds, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

fn icon_layer(paint_fn: fn(Hsla, Bounds<Pixels>, &mut Window), color: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| paint_fn(color, bounds, window),
            )
            .size_full(),
        )
        .into_any_element()
}

pub(super) fn logo(brand: Brand, size: f32, ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_logo(brand, ink, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn sub_dot(
    fill: Hsla,
    hollow: bool,
    ring: bool,
    faint: Hsla,
    card: Hsla,
    key: &str,
) -> AnyElement {
    let mut dot = div().relative().size(px(5.)).mr(px(2.5)).flex_shrink_0();
    if hollow {
        dot = dot.child(
            div()
                .size(px(5.))
                .rounded_full()
                .bg(card)
                .border_1()
                .border_color(faint),
        );
    } else {
        dot = dot.child(div().size(px(5.)).rounded_full().bg(fill));
    }
    if ring {
        let id = format!("atr-ring-{key}");
        dot = dot.child(
            div()
                .absolute()
                .left(px(-7.5))
                .top(px(-7.5))
                .size(px(20.))
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(2400)).repeat(),
                    move |el, t| {
                        let (opacity, scale) = ring_frame(t);
                        el.child(
                            canvas(
                                move |_, _, _| {},
                                move |bounds, _, window, _| {
                                    if opacity < 0.02 {
                                        return;
                                    }
                                    paint_ring(fill, opacity, scale, bounds, window);
                                },
                            )
                            .size_full(),
                        )
                    },
                ),
        );
    }
    dot.into_any_element()
}

pub(super) fn row_chevron(turn: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_row_chevron(turn, color, bounds, window),
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn need_chevron(turn: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_need_chevron(turn, color, bounds, window),
    )
    .size(px(10.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn branch(
    height: f32,
    out: bool,
    accent: f32,
    opacity: f32,
    line: Hsla,
    hot: Hsla,
) -> AnyElement {
    let h = height.max(14.);
    div()
        .w(px(28.))
        .h(px(h))
        .opacity(opacity)
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| paint_branch(h, out, accent, line, hot, bounds, window),
            )
            .size_full(),
        )
        .into_any_element()
}

pub(super) fn comet(end_y: f32, color: Hsla, key: String) -> AnyElement {
    let h = end_y + 2.;
    div()
        .w(px(28.))
        .h(px(h))
        .with_animation(
            key,
            Animation::new(Duration::from_millis(2400)).repeat(),
            move |el, t| {
                let eased = ease_run(t);
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_comet(end_y, eased, color, bounds, window)
                        },
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

pub(super) fn shine(text: String, color: Hsla, key: String) -> AnyElement {
    div()
        .relative()
        .h(px(16.))
        .overflow_hidden()
        .child(
            div()
                .h(px(16.))
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .whitespace_nowrap()
                .child(text),
        )
        .child(
            div()
                .absolute()
                .top(px(0.))
                .h(px(16.))
                .w(px(22.))
                .bg(linear_gradient(
                    90.,
                    LinearColorStop {
                        color: hue(0xffffff00),
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: hue(0xffffff73),
                        percentage: 1.,
                    },
                ))
                .with_animation(
                    key,
                    Animation::new(Duration::from_millis(1300)).repeat(),
                    |el, t| el.left(px(64. - t * 92.)),
                ),
        )
        .into_any_element()
}

fn ring_frame(t: f32) -> (f32, f32) {
    if t < 0.50 {
        return (0.0, 0.5);
    }
    let span = ((t - 0.50) / 0.35).clamp(0., 1.);
    let scale = 0.5 + 0.9 * ease_out(span);
    let opacity = if t < 0.56 {
        0.6 * ease_out((t - 0.50) / 0.06)
    } else if t < 0.85 {
        0.6 * (1. - ease_out((t - 0.56) / 0.29))
    } else {
        0.0
    };
    (opacity, scale)
}

fn paint_spin(
    t: f32,
    card: Hsla,
    wash: Hsla,
    accent: Hsla,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let (ox, oy) = origin(bounds);
    disc_at(window, ox, oy, 8., 8., 8., card);
    let mut track = pen(1.5, true, None);
    oval(&mut track, ox, oy, 8., 8., 6.25);
    track.close();
    paint(track, wash, window);
    let a0 = t * PI * 2.;
    let mut arc = pen(1.5, true, None);
    arc_path(&mut arc, ox, oy, 8., 8., 6.25, a0, a0 + 0.3 * PI * 2.);
    paint(arc, accent, window);
}

fn paint_gate(card: Hsla, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    disc_at(window, ox, oy, 8., 8., 8., card);
    let mut path = pen(1.5, true, Some((2.4, 2.5)));
    oval(&mut path, ox, oy, 8., 8., 6.25);
    path.close();
    paint(path, color, window);
}

fn paint_ring(color: Hsla, opacity: f32, scale: f32, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    let mut path = pen(1.5 * scale, true, None);
    oval(&mut path, ox, oy, 10., 10., 6.25 * scale);
    path.close();
    paint(path, color.opacity(opacity), window);
}

fn paint_check(reveal: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let pts: [(f32, f32); 3] = [(5.0, 8.3), (7.0, 10.2), (11.0, 6.0)];
    let (ox, oy) = origin(bounds);
    let mut acc = [0.0; 3];
    for i in 1..3 {
        let (dx, dy) = (pts[i].0 - pts[i - 1].0, pts[i].1 - pts[i - 1].1);
        acc[i] = acc[i - 1] + (dx * dx + dy * dy).sqrt();
    }
    let want = acc[2] * reveal;
    if want < 0.15 {
        return;
    }
    let mut path = pen(1.7, true, None);
    path.move_to(at(ox, oy, pts[0].0, pts[0].1));
    for i in 1..3 {
        if acc[i] <= want {
            path.line_to(at(ox, oy, pts[i].0, pts[i].1));
        } else {
            let f = ((want - acc[i - 1]) / (acc[i] - acc[i - 1])).clamp(0., 1.);
            let x = pts[i - 1].0 + (pts[i].0 - pts[i - 1].0) * f;
            let y = pts[i - 1].1 + (pts[i].1 - pts[i - 1].1) * f;
            path.line_to(at(ox, oy, x, y));
            break;
        }
    }
    paint(path, color, window);
}

fn pause_icon(color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    let mut path = pen(1.7, true, None);
    path.move_to(at(ox, oy, 6.4, 5.6));
    path.line_to(at(ox, oy, 6.4, 10.4));
    path.move_to(at(ox, oy, 9.6, 5.6));
    path.line_to(at(ox, oy, 9.6, 10.4));
    paint(path, color, window);
}

fn cross_icon(color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    let mut path = pen(1.7, true, None);
    path.move_to(at(ox, oy, 6., 6.));
    path.line_to(at(ox, oy, 10., 10.));
    path.move_to(at(ox, oy, 10., 6.));
    path.line_to(at(ox, oy, 6., 10.));
    paint(path, color, window);
}

fn minus_icon(color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    let mut path = pen(1.7, true, None);
    path.move_to(at(ox, oy, 5.5, 8.));
    path.line_to(at(ox, oy, 10.5, 8.));
    paint(path, color, window);
}

fn paint_branch(
    h: f32,
    out: bool,
    accent: f32,
    line: Hsla,
    hot: Hsla,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let (ox, oy) = origin(bounds);
    let spine_end = if out {
        (h - 14.).max(14.)
    } else {
        (h - 22.).max(14.)
    };
    stroke_branch(ox, oy, h, out, spine_end, line, window);
    if accent > 0.02 {
        stroke_branch(ox, oy, h, out, spine_end, hot.opacity(accent), window);
    }
}

fn stroke_branch(
    ox: f32,
    oy: f32,
    h: f32,
    out: bool,
    spine_end: f32,
    color: Hsla,
    window: &mut Window,
) {
    let mut path = pen(1.5, false, None);
    path.move_to(at(ox, oy, 9., 0.));
    path.cubic_bezier_to(
        at(ox, oy, 21., 14.),
        at(ox, oy, 9., 8.),
        at(ox, oy, 21., 6.),
    );
    if spine_end > 15. {
        path.line_to(at(ox, oy, 21., spine_end));
    }
    paint(path, color, window);
    if out {
        let y0 = h - 14.;
        let mut bend = pen(1.5, false, None);
        bend.move_to(at(ox, oy, 21., y0));
        bend.cubic_bezier_to(
            at(ox, oy, 9., y0 + 14.),
            at(ox, oy, 21., y0 + 8.),
            at(ox, oy, 9., y0 + 6.),
        );
        paint(bend, color, window);
    }
}

fn paint_comet(end_y: f32, eased: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let pts = sample_spark(end_y);
    let len = pts.last().map(|p| p.2).unwrap_or(0.);
    if len < 1. {
        return;
    }
    let (ox, oy) = origin(bounds);
    for i in 0..14 {
        let k = (14 - i) as f32 * 2.;
        let start = -k + (len + 28.) * eased;
        let end = start + 2.;
        if end <= 0. || start >= len {
            continue;
        }
        stroke_span(
            &pts,
            start.max(0.),
            end.min(len),
            color.opacity((i as f32 + 1.) / 14.),
            ox,
            oy,
            window,
        );
    }
}

fn sample_spark(end_y: f32) -> Vec<(f32, f32, f32)> {
    let (p0, p1, p2, p3) = ((9., 0.), (9., 8.), (21., 6.), (21., 14.));
    let mut pts = Vec::with_capacity(20);
    let mut dist = 0.;
    let mut prev = p0;
    pts.push((p0.0, p0.1, 0.));
    for i in 1..=16 {
        let t = i as f32 / 16.;
        let q = cubic(t, p0, p1, p2, p3);
        dist += hypot(q.0 - prev.0, q.1 - prev.1);
        pts.push((q.0, q.1, dist));
        prev = q;
    }
    if end_y > 14. {
        dist += end_y - 14.;
        pts.push((21., end_y, dist));
    }
    pts
}

fn stroke_span(
    pts: &[(f32, f32, f32)],
    a: f32,
    b: f32,
    color: Hsla,
    ox: f32,
    oy: f32,
    window: &mut Window,
) {
    let mut path = pen(1.5, false, None);
    let mut on = false;
    for pair in pts.windows(2) {
        let (x0, y0, d0) = pair[0];
        let (x1, y1, d1) = pair[1];
        if d1 < a || d0 > b {
            continue;
        }
        let seg = (d1 - d0).max(0.0001);
        let ta = ((a - d0) / seg).clamp(0., 1.);
        let tb = ((b - d0) / seg).clamp(0., 1.);
        if tb <= ta {
            continue;
        }
        let end = (x0 + (x1 - x0) * tb, y0 + (y1 - y0) * tb);
        if !on {
            let start = (x0 + (x1 - x0) * ta, y0 + (y1 - y0) * ta);
            path.move_to(at(ox, oy, start.0, start.1));
            on = true;
        }
        path.line_to(at(ox, oy, end.0, end.1));
    }
    if on {
        paint(path, color, window);
    }
}

fn paint_row_chevron(turn: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ang = -PI / 2. * (1. - turn);
    let pts = [
        rot(18., 9., ang),
        rot(18., 9., ang),
        rot(13.58, 15., ang),
        rot(12., 15., ang),
        rot(10.42, 15., ang),
        rot(6., 9., ang),
        rot(6., 9., ang),
    ];
    let (ox, oy, s) = fit24(bounds);
    let mut path = pen(1.8 * s, true, None);
    path.move_to(at(ox, oy, pts[0].0 * s, pts[0].1 * s));
    path.cubic_bezier_to(
        at(ox, oy, pts[3].0 * s, pts[3].1 * s),
        at(ox, oy, pts[1].0 * s, pts[1].1 * s),
        at(ox, oy, pts[2].0 * s, pts[2].1 * s),
    );
    path.cubic_bezier_to(
        at(ox, oy, pts[6].0 * s, pts[6].1 * s),
        at(ox, oy, pts[4].0 * s, pts[4].1 * s),
        at(ox, oy, pts[5].0 * s, pts[5].1 * s),
    );
    paint(path, color, window);
}

fn paint_need_chevron(turn: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ang = PI * turn;
    let pts = [rot(6., 9., ang), rot(12., 15., ang), rot(18., 9., ang)];
    let (ox, oy, s) = fit24(bounds);
    let mut path = pen(2.2 * s, true, None);
    path.move_to(at(ox, oy, pts[0].0 * s, pts[0].1 * s));
    path.line_to(at(ox, oy, pts[1].0 * s, pts[1].1 * s));
    path.line_to(at(ox, oy, pts[2].0 * s, pts[2].1 * s));
    paint(path, color, window);
}

fn paint_logo(brand: Brand, ink: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy, s) = fit24(bounds);
    let p = |x: f32, y: f32| at(ox, oy, x * s, y * s);
    match brand {
        Brand::Claude => {
            let mut path = PathBuilder::fill();
            path.move_to(p(12.0, 2.2));
            path.cubic_bezier_to(p(20.4, 10.2), p(12.8, 6.8), p(15.6, 9.4));
            path.cubic_bezier_to(p(12.0, 18.6), p(15.6, 11.0), p(12.8, 13.8));
            path.cubic_bezier_to(p(3.6, 10.2), p(11.2, 13.8), p(8.4, 11.0));
            path.cubic_bezier_to(p(12.0, 2.2), p(8.4, 9.4), p(11.2, 6.8));
            path.close();
            paint(path, hue(0xd97757ff), window);
        }
        Brand::Linear => {
            disc_at(window, ox, oy, 12. * s, 12. * s, 9. * s, hue(0x5e6ad2ff));
            let mut cut = pen(2.4 * s, true, None);
            cut.move_to(p(6.2, 16.4));
            cut.line_to(p(17.6, 7.2));
            paint(cut, hue(0xffffffff), window);
        }
        Brand::Vercel => {
            let mut path = PathBuilder::fill();
            path.move_to(p(12.0, 1.48));
            path.line_to(p(0.0, 22.53));
            path.line_to(p(24.0, 22.53));
            path.close();
            paint(path, ink, window);
        }
        Brand::GitHub => {
            disc_at(window, ox, oy, 12. * s, 13.2 * s, 6.4 * s, ink);
            disc_at(window, ox, oy, 8.0 * s, 7.2 * s, 2.2 * s, ink);
            disc_at(window, ox, oy, 16.0 * s, 7.2 * s, 2.2 * s, ink);
        }
        Brand::Notion => {
            let mut path = pen(1.8 * s, true, None);
            path.move_to(p(7.0, 3.5));
            path.line_to(p(7.0, 20.5));
            path.move_to(p(17.0, 3.5));
            path.line_to(p(17.0, 20.5));
            path.move_to(p(7.0, 3.5));
            path.line_to(p(17.0, 20.5));
            paint(path, ink, window);
        }
    }
}

fn disc_at(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    oval(&mut path, ox, oy, cx, cy, r);
    path.close();
    paint(path, color, window);
}

fn oval(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32) {
    let k = r * 0.552_284_8;
    path.move_to(at(ox, oy, cx + r, cy));
    path.cubic_bezier_to(
        at(ox, oy, cx, cy + r),
        at(ox, oy, cx + r, cy + k),
        at(ox, oy, cx + k, cy + r),
    );
    path.cubic_bezier_to(
        at(ox, oy, cx - r, cy),
        at(ox, oy, cx - k, cy + r),
        at(ox, oy, cx - r, cy + k),
    );
    path.cubic_bezier_to(
        at(ox, oy, cx, cy - r),
        at(ox, oy, cx - r, cy - k),
        at(ox, oy, cx - k, cy - r),
    );
    path.cubic_bezier_to(
        at(ox, oy, cx + r, cy),
        at(ox, oy, cx + k, cy - r),
        at(ox, oy, cx + r, cy - k),
    );
}

fn arc_path(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    let steps = ((sweep.abs() / (PI / 3.0)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    let mut a = a0;
    path.move_to(at(ox, oy, cx + r * a.cos(), cy + r * a.sin()));
    for _ in 0..steps {
        let b = a + da;
        let k = r * 4.0 / 3.0 * (da.abs() / 4.0).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * b.cos(), cy + r * b.sin());
        path.cubic_bezier_to(
            at(ox, oy, x1, y1),
            at(ox, oy, x0 - k * a.sin(), y0 + k * a.cos()),
            at(ox, oy, x1 + k * b.sin(), y1 - k * b.cos()),
        );
        a = b;
    }
}

fn rot(x: f32, y: f32, ang: f32) -> (f32, f32) {
    let (dx, dy) = (x - 12., y - 12.);
    let (c, s) = (ang.cos(), ang.sin());
    (12. + dx * c - dy * s, 12. + dx * s + dy * c)
}

fn cubic(t: f32, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32)) -> (f32, f32) {
    let u = 1. - t;
    let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
    (
        a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
        a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
    )
}

fn hypot(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

fn origin(bounds: Bounds<Pixels>) -> (f32, f32) {
    (bounds.origin.x.as_f32(), bounds.origin.y.as_f32())
}

fn fit24(bounds: Bounds<Pixels>) -> (f32, f32, f32) {
    (
        bounds.origin.x.as_f32(),
        bounds.origin.y.as_f32(),
        bounds.size.width.as_f32() / 24.,
    )
}

fn at(ox: f32, oy: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x), px(oy + y))
}

fn pen(width: f32, round: bool, dash: Option<(f32, f32)>) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let Some((on, off)) = dash {
        path = path.dash_array(&[px(on), px(off)]);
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

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
