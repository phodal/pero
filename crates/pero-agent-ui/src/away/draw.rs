//! Marks, chevrons, and card shadows for Away Summary.
//!
//! A pop is size plus opacity. The spinner is a redrawn arc. Up and down
//! chevrons are separate paths.

use std::f32::consts::{PI, TAU};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{FADE_MS, Kind, Skin, hue};

pub(super) fn ease_sch(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

fn ease_out(t: f32) -> f32 {
    bez(t, 0., 0., 0.58, 1.)
}

pub(super) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn pop_scale(ms: u16) -> f32 {
    let t = (ms as f32 / 360.).clamp(0., 1.);
    if t <= 0.6 {
        0.4 + 0.72 * ease_sch(t / 0.6)
    } else {
        1.12 - 0.12 * ease_sch((t - 0.6) / 0.4)
    }
}

fn pop_fade(ms: u16) -> f32 {
    ease_sch((ms as f32 / 360.).clamp(0., 1.))
}

fn check_draw(ms: u16) -> f32 {
    if ms <= 120 {
        0.
    } else {
        ease_out(((ms - 120) as f32 / 360.).clamp(0., 1.))
    }
}

pub(super) fn detail_fade(ms: u16) -> f32 {
    ease_css((ms as f32 / FADE_MS as f32).clamp(0., 1.))
}

fn halo_pulse(ms: u32) -> (f32, f32) {
    let t = (ms % 2400) as f32 / 2400.;
    if t >= 0.7 {
        return (1.6, 0.);
    }
    let u = ease_out(t / 0.7);
    (1. + 0.6 * u, 0.35 * (1. - u))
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

pub(super) fn mark(kind: Kind, pop_ms: u16, breathe_ms: u32, skin: &Skin) -> AnyElement {
    let needs = skin.needs;
    let failed = skin.failed;
    let done = skin.done;
    div()
        .relative()
        .size(px(14.))
        .flex_shrink_0()
        .self_start()
        .mt(px(9.))
        .child(
            div()
                .absolute()
                .left(px(-4.))
                .top(px(-4.))
                .size(px(22.))
                .child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_mark(
                                kind, pop_ms, breathe_ms, needs, failed, done, bounds, window,
                            );
                        },
                    )
                    .size(px(22.)),
                ),
        )
        .into_any_element()
}

fn paint_mark(
    kind: Kind,
    pop_ms: u16,
    breathe_ms: u32,
    needs: u32,
    failed: u32,
    done: u32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let map = Map::mark(bounds);
    let k = pop_scale(pop_ms);
    let fade = pop_fade(pop_ms);
    if fade <= 0.001 || k <= 0.01 {
        return;
    }
    match kind {
        Kind::Needs => {
            let (halo_k, halo_a) = halo_pulse(breathe_ms);
            disc(
                7.,
                7.,
                5.25 * k * halo_k,
                hue(needs).opacity(halo_a * fade),
                &map,
                window,
            );
            let mut ring = map.pen(1.5 * k);
            circle(&mut ring, 7., 7., 5.25 * k, &map);
            paint(ring, hue(needs).opacity(fade), window);
            disc(7., 7., 2.25 * k, hue(needs).opacity(fade), &map, window);
        }
        Kind::Failed => {
            disc(7., 7., 6. * k, hue(failed).opacity(fade), &map, window);
            let mut stem = map.pen(1.5 * k);
            let (x0, y0) = around(7., 4., k);
            let (x1, y1) = around(7., 7.4, k);
            stem.move_to(map.pt(x0, y0));
            stem.line_to(map.pt(x1, y1));
            paint(stem, hue(0xffffffff).opacity(fade), window);
            let (dx, dy) = around(7., 9.8, k);
            disc(
                dx,
                dy,
                0.85 * k,
                hue(0xffffffff).opacity(fade),
                &map,
                window,
            );
        }
        Kind::Done => {
            disc(7., 7., 6. * k, hue(done).opacity(fade), &map, window);
            let drawn = check_draw(pop_ms);
            if drawn > 0. {
                let mut tick = map.pen(1.5 * k);
                grow_check(&mut tick, &map, k, drawn);
                paint(tick, hue(0xffffffff).opacity(fade), window);
            }
        }
    }
}

fn around(x: f32, y: f32, k: f32) -> (f32, f32) {
    (7. + (x - 7.) * k, 7. + (y - 7.) * k)
}

fn grow_check(path: &mut PathBuilder, map: &Map, k: f32, t: f32) {
    let pts = [(4.3_f32, 7.2_f32), (6.1, 9.0), (9.7, 5.2)];
    let mut lens = [0_f32; 2];
    let mut total = 0.;
    for index in 0..2 {
        let dx = pts[index + 1].0 - pts[index].0;
        let dy = pts[index + 1].1 - pts[index].1;
        lens[index] = (dx * dx + dy * dy).sqrt();
        total += lens[index];
    }
    let mut remain = t.clamp(0., 1.) * total;
    if remain <= 0. {
        return;
    }
    let p0 = around(pts[0].0, pts[0].1, k);
    path.move_to(map.pt(p0.0, p0.1));
    for index in 0..2 {
        if remain <= 0. {
            break;
        }
        let (x0, y0) = pts[index];
        let (x1, y1) = pts[index + 1];
        if remain >= lens[index] {
            let end = around(x1, y1, k);
            path.line_to(map.pt(end.0, end.1));
            remain -= lens[index];
        } else {
            let u = remain / lens[index];
            let end = around(x0 + (x1 - x0) * u, y0 + (y1 - y0) * u, k);
            path.line_to(map.pt(end.0, end.1));
            remain = 0.;
        }
    }
}

pub(super) fn chevron(up: bool, color: u32) -> AnyElement {
    let color = hue(color);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::fit(bounds, 24.);
            let mut path = map.pen(1.8);
            if up {
                path.move_to(map.pt(6., 14.99995));
                path.cubic_bezier_to(map.pt(12., 9.), map.pt(6., 14.99995), map.pt(10.4189, 9.));
                path.cubic_bezier_to(map.pt(18., 15.), map.pt(13.5812, 9.), map.pt(18., 15.));
            } else {
                path.move_to(map.pt(18., 9.00005));
                path.cubic_bezier_to(map.pt(12., 15.), map.pt(18., 9.00005), map.pt(13.5811, 15.));
                path.cubic_bezier_to(map.pt(6., 9.), map.pt(10.4188, 15.), map.pt(6., 9.));
            }
            paint(path, color, window);
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn check_icon(color: u32) -> AnyElement {
    let color = hue(color);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::fit(bounds, 24.);
            let mut path = map.pen(1.8);
            path.move_to(map.pt(5., 14.));
            path.line_to(map.pt(8.5, 17.5));
            path.line_to(map.pt(19., 6.5));
            paint(path, color, window);
        },
    )
    .size(px(14.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn send_icon() -> AnyElement {
    let color = hue(0xffffffff);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::fit(bounds, 24.);
            let mut path = map.pen(2.);
            path.move_to(map.pt(12., 19.));
            path.line_to(map.pt(12., 5.));
            path.move_to(map.pt(12., 5.));
            path.line_to(map.pt(6., 11.));
            path.move_to(map.pt(12., 5.));
            path.line_to(map.pt(18., 11.));
            paint(path, color, window);
        },
    )
    .size(px(14.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn spinner(spin_ms: u32, track: u32, head: u32) -> AnyElement {
    let track = hue(track);
    let head = hue(head);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let map = Map::fit(bounds, 12.);
            let mut ring = map.pen(1.5);
            circle(&mut ring, 6., 6., 5.25, &map);
            paint(ring, track, window);
            let rot = (spin_ms % 700) as f32 / 700. * TAU;
            let a0 = -3. * PI / 4. + rot;
            let mut arc_path = map.pen(1.5);
            if let PathStyle::Stroke(ref mut opt) = arc_path.style {
                opt.line_cap = LineCap::Butt;
            }
            arc(&mut arc_path, 6., 6., 5.25, a0, a0 + PI / 2., &map);
            paint(arc_path, head, window);
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

struct Map {
    ox: f32,
    oy: f32,
    s: f32,
}

impl Map {
    fn fit(bounds: Bounds<Pixels>, vb: f32) -> Self {
        let w = bounds.size.width.as_f32();
        let h = bounds.size.height.as_f32();
        let s = if vb <= 0. { 1. } else { (w / vb).min(h / vb) };
        Self {
            ox: bounds.origin.x.as_f32() + (w - vb * s) * 0.5,
            oy: bounds.origin.y.as_f32() + (h - vb * s) * 0.5,
            s,
        }
    }

    fn mark(bounds: Bounds<Pixels>) -> Self {
        let w = bounds.size.width.as_f32();
        let h = bounds.size.height.as_f32();
        Self {
            ox: bounds.origin.x.as_f32() + (w - 14.) * 0.5,
            oy: bounds.origin.y.as_f32() + (h - 14.) * 0.5,
            s: 1.,
        }
    }

    fn pt(&self, x: f32, y: f32) -> Point<Pixels> {
        point(px(self.ox + x * self.s), px(self.oy + y * self.s))
    }

    fn pen(&self, width: f32) -> PathBuilder {
        pen((width * self.s).max(0.4))
    }
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn disc(cx: f32, cy: f32, r: f32, color: Hsla, map: &Map, window: &mut Window) {
    if r <= 0.05 || color.a <= 0.001 {
        return;
    }
    let mut path = PathBuilder::fill();
    circle(&mut path, cx, cy, r, map);
    paint(path, color, window);
}

fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, map: &Map) {
    let k = r * 0.552_284_8;
    path.move_to(map.pt(cx + r, cy));
    path.cubic_bezier_to(
        map.pt(cx, cy + r),
        map.pt(cx + r, cy + k),
        map.pt(cx + k, cy + r),
    );
    path.cubic_bezier_to(
        map.pt(cx - r, cy),
        map.pt(cx - k, cy + r),
        map.pt(cx - r, cy + k),
    );
    path.cubic_bezier_to(
        map.pt(cx, cy - r),
        map.pt(cx - r, cy - k),
        map.pt(cx - k, cy - r),
    );
    path.cubic_bezier_to(
        map.pt(cx + r, cy),
        map.pt(cx + k, cy - r),
        map.pt(cx + r, cy - k),
    );
    path.close();
}

fn arc(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, map: &Map) {
    let mut a = a0;
    let step = PI / 2.;
    let dir = if a1 >= a0 { 1. } else { -1. };
    path.move_to(map.pt(cx + r * a.cos(), cy + r * a.sin()));
    while (a1 - a).abs() > 0.01 {
        let next = if (a1 - a).abs() <= step {
            a1
        } else {
            a + dir * step
        };
        let k = 0.552_284_8 * r * (next - a).abs() / (PI / 2.);
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * next.cos(), cy + r * next.sin());
        let c0 = (x0 - k * a.sin() * dir, y0 + k * a.cos() * dir);
        let c1 = (x1 + k * next.sin() * dir, y1 - k * next.cos() * dir);
        path.cubic_bezier_to(map.pt(x1, y1), map.pt(c0.0, c0.1), map.pt(c1.0, c1.1));
        a = next;
    }
}

pub(super) fn card_shadow(clean: bool, line: u32) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(line)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn lift_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
    ]
}

pub(super) fn composer_shadow() -> Vec<BoxShadow> {
    let mut shadows = lift_shadow();
    shadows.push(
        BoxShadow::new(px(0.), px(6.), hue(0x0000001f))
            .blur_radius(px(18.))
            .spread_radius(px(-10.)),
    );
    shadows
}

pub(super) fn thread(card: AnyElement) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(user_bubble())
        .child(agent_line())
        .child(card)
        .into_any_element()
}

fn user_bubble() -> impl IntoElement {
    div()
        .self_end()
        .max_w(relative(0.8))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(16.))
        .bg(hue(0x0000000d))
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(hue(0x0a0a0aff))
        .whitespace_normal()
        .child("Get ingest onto staging today – ping me if you need anything.")
}

fn agent_line() -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .child(avatar())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(hue(0x0a0a0aff))
                .whitespace_normal()
                .child("On it. I’ll split it into tasks and keep going while you’re out."),
        )
}

fn avatar() -> impl IntoElement {
    let on = [true, false, true, false, true, false, true, false, true];
    let mut face = div()
        .relative()
        .size(px(20.))
        .flex_shrink_0()
        .rounded(px(6.))
        .bg(hue(0xffffffff))
        .shadow(lift_shadow());
    for index in 0..9 {
        let x = 2.5 + (index % 3) as f32 * 5.5;
        let y = 2.5 + (index / 3) as f32 * 5.5;
        let color = if on[index] { 0xa651f0ff } else { 0xa651f040 };
        face = face.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(4.))
                .rounded(px(1.))
                .bg(hue(color)),
        );
    }
    face
}

pub(super) fn composer() -> AnyElement {
    div()
        .w_full()
        .h(px(48.))
        .pl(px(14.))
        .pr(px(10.))
        .rounded(px(14.))
        .bg(hue(0xffffffff))
        .shadow(composer_shadow())
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(hue(0x00000066))
                .child("Reply to the agent…"),
        )
        .child(
            div()
                .size(px(28.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(hue(0x171717ff))
                .opacity(0.25)
                .child(send_icon()),
        )
        .into_any_element()
}
