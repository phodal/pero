//! Vector paint for the Agent Loop preview: logos, status marks, return arcs, sparks.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0.0, 0.58, 1.0)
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

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn pt(ox: f32, oy: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x), px(oy + y))
}

fn stroke(width: f32, cap: LineCap) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = cap;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn quad(
    path: &mut PathBuilder,
    ox: f32,
    oy: f32,
    x0: f32,
    y0: f32,
    cx: f32,
    cy: f32,
    x1: f32,
    y1: f32,
) {
    let c1x = x0 + (cx - x0) * 2.0 / 3.0;
    let c1y = y0 + (cy - y0) * 2.0 / 3.0;
    let c2x = x1 + (cx - x1) * 2.0 / 3.0;
    let c2y = y1 + (cy - y1) * 2.0 / 3.0;
    path.cubic_bezier_to(
        pt(ox, oy, x1, y1),
        pt(ox, oy, c1x, c1y),
        pt(ox, oy, c2x, c2y),
    );
}

fn disc(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    if r <= 0.2 {
        return;
    }
    let mut path = PathBuilder::fill();
    ring(&mut path, ox, oy, cx, cy, r);
    path.close();
    paint(path, color, window);
}

fn ring(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32) {
    let k = r * 0.552_284_8;
    path.move_to(pt(ox, oy, cx + r, cy));
    path.cubic_bezier_to(
        pt(ox, oy, cx, cy + r),
        pt(ox, oy, cx + r, cy + k),
        pt(ox, oy, cx + k, cy + r),
    );
    path.cubic_bezier_to(
        pt(ox, oy, cx - r, cy),
        pt(ox, oy, cx - k, cy + r),
        pt(ox, oy, cx - r, cy + k),
    );
    path.cubic_bezier_to(
        pt(ox, oy, cx, cy - r),
        pt(ox, oy, cx - r, cy - k),
        pt(ox, oy, cx - k, cy - r),
    );
    path.cubic_bezier_to(
        pt(ox, oy, cx + r, cy),
        pt(ox, oy, cx + k, cy - r),
        pt(ox, oy, cx + r, cy - k),
    );
}

fn arc(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    let steps = ((sweep.abs() / (PI / 3.0)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    let mut a = a0;
    for _ in 0..steps {
        let b = a + da;
        let k = r * 4.0 / 3.0 * (da.abs() / 4.0).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * b.cos(), cy + r * b.sin());
        let c1 = (x0 - k * a.sin(), y0 + k * a.cos());
        let c2 = (x1 + k * b.sin(), y1 - k * b.cos());
        path.cubic_bezier_to(
            pt(ox, oy, x1, y1),
            pt(ox, oy, c1.0, c1.1),
            pt(ox, oy, c2.0, c2.1),
        );
        a = b;
    }
}

#[derive(Clone, Copy)]
pub(super) enum Logo {
    Claude,
    OpenAi,
    Gemini,
    GitHub,
    Linear,
    Notion,
    Vercel,
    Chrome,
    Sentry,
}

pub(super) fn logo(kind: Logo, size: f32, ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_logo(kind, ink, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn paint_logo(kind: Logo, ink: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.0;
    let at = |x: f32, y: f32| pt(ox, oy, x * s, y * s);
    match kind {
        Logo::Claude => {
            let mut path = PathBuilder::fill();
            path.move_to(at(12.0, 2.0));
            path.cubic_bezier_to(at(20.2, 10.3), at(12.7, 7.0), at(15.3, 9.6));
            path.cubic_bezier_to(at(12.0, 18.5), at(15.3, 11.0), at(12.7, 13.6));
            path.cubic_bezier_to(at(3.8, 10.3), at(11.3, 13.6), at(8.7, 11.0));
            path.cubic_bezier_to(at(12.0, 2.0), at(8.7, 9.6), at(11.3, 7.0));
            path.close();
            paint(path, hue(0xd97757ff), window);
        }
        Logo::OpenAi => {
            for i in 0..6 {
                let a = i as f32 * TAU / 6.0 - PI / 2.0;
                disc(
                    window,
                    ox,
                    oy,
                    12.0 * s + 4.4 * s * a.cos(),
                    12.0 * s + 4.4 * s * a.sin(),
                    3.1 * s,
                    ink,
                );
            }
        }
        Logo::Gemini => {
            star(window, ox, oy, 12.0 * s, 12.0 * s, 9.0 * s, hue(0x1c69ffff));
            star(window, ox, oy, 13.2 * s, 11.2 * s, 5.2 * s, hue(0xb04dffff));
        }
        Logo::GitHub => {
            disc(window, ox, oy, 12.0 * s, 13.4 * s, 6.6 * s, ink);
            disc(window, ox, oy, 8.2 * s, 7.4 * s, 2.3 * s, ink);
            disc(window, ox, oy, 15.8 * s, 7.4 * s, 2.3 * s, ink);
        }
        Logo::Linear => {
            disc(window, ox, oy, 12.0 * s, 12.0 * s, 8.2 * s, hue(0x5e6ad2ff));
            let mut cut = stroke(2.2 * s, LineCap::Round);
            cut.move_to(at(6.5, 16.0));
            cut.line_to(at(17.5, 7.5));
            paint(cut, hue(0xffffffff), window);
        }
        Logo::Notion => {
            let mut pen = stroke(2.2 * s, LineCap::Round);
            pen.move_to(at(7.0, 4.0));
            pen.line_to(at(7.0, 20.0));
            pen.move_to(at(17.0, 4.0));
            pen.line_to(at(17.0, 20.0));
            pen.move_to(at(7.0, 4.0));
            pen.line_to(at(17.0, 20.0));
            paint(pen, ink, window);
        }
        Logo::Vercel => {
            let mut path = PathBuilder::fill();
            path.move_to(at(12.0, 4.0));
            path.line_to(at(20.5, 20.0));
            path.line_to(at(3.5, 20.0));
            path.close();
            paint(path, ink, window);
        }
        Logo::Chrome => paint_chrome(ox, oy, s, window),
        Logo::Sentry => {
            let mut path = PathBuilder::fill();
            path.move_to(at(5.0, 5.0));
            path.line_to(at(19.0, 12.0));
            path.line_to(at(5.0, 19.0));
            path.line_to(at(8.5, 12.0));
            path.close();
            paint(path, ink, window);
        }
    }
}

fn star(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    for i in 0..8 {
        let a = -PI / 2.0 + i as f32 * TAU / 8.0;
        let rad = if i % 2 == 0 { r } else { r * 0.38 };
        let p = pt(ox, oy, cx + rad * a.cos(), cy + rad * a.sin());
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close();
    paint(path, color, window);
}

fn paint_chrome(ox: f32, oy: f32, s: f32, window: &mut Window) {
    let wedge = |a0: f32, a1: f32, color: u32, window: &mut Window| {
        let mut path = PathBuilder::fill();
        let a0 = a0 * PI / 180.0;
        let a1 = a1 * PI / 180.0;
        path.move_to(pt(ox, oy, 12.0 * s, 12.0 * s));
        path.line_to(pt(
            ox,
            oy,
            12.0 * s + 11.0 * s * a0.cos(),
            12.0 * s + 11.0 * s * a0.sin(),
        ));
        arc(&mut path, ox, oy, 12.0 * s, 12.0 * s, 11.0 * s, a0, a1);
        path.close();
        paint(path, hue(color), window);
    };
    wedge(210.0, 330.0, 0xea4335ff, window);
    wedge(330.0, 450.0, 0xfbbc04ff, window);
    wedge(90.0, 210.0, 0x34a853ff, window);
    disc(
        window,
        ox,
        oy,
        12.0 * s,
        12.0 * s,
        5.25 * s,
        hue(0xffffffff),
    );
    disc(window, ox, oy, 12.0 * s, 12.0 * s, 4.1 * s, hue(0x1a73e8ff));
}

#[derive(Clone, Copy)]
pub(super) enum Stamp {
    Queued,
    Done,
}

pub(super) fn icon_status(stamp: Stamp, color: Hsla, hole: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.0;
            match stamp {
                Stamp::Queued => {
                    let mut path =
                        stroke(2.0 * s, LineCap::Butt).dash_array(&[px(3.5 * s), px(3.2 * s)]);
                    ring(&mut path, ox, oy, 12.0 * s, 12.0 * s, 9.0 * s);
                    paint(path, color, window);
                }
                Stamp::Done => {
                    disc(window, ox, oy, 12.0 * s, 12.0 * s, 10.0 * s, color);
                    let mut pen = stroke(2.4 * s, LineCap::Round);
                    pen.move_to(pt(ox, oy, 7.5 * s, 12.5 * s));
                    pen.line_to(pt(ox, oy, 10.5 * s, 15.5 * s));
                    pen.line_to(pt(ox, oy, 16.5 * s, 9.0 * s));
                    paint(pen, hole, window);
                }
            }
        },
    )
    .size(px(12.0))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn icon_close(color: Hsla) -> AnyElement {
    glyph(2.0, color, |pen, at| {
        pen.move_to(at(6.0, 6.0));
        pen.line_to(at(18.0, 18.0));
        pen.move_to(at(18.0, 6.0));
        pen.line_to(at(6.0, 18.0));
    })
}

pub(super) fn icon_arrow(color: Hsla) -> AnyElement {
    glyph(1.8, color, |pen, at| {
        pen.move_to(at(5.0, 12.0));
        pen.line_to(at(19.0, 12.0));
        pen.move_to(at(14.0, 7.0));
        pen.line_to(at(19.0, 12.0));
        pen.line_to(at(14.0, 17.0));
    })
}

fn glyph(
    width: f32,
    color: Hsla,
    draw: impl Fn(&mut PathBuilder, &dyn Fn(f32, f32) -> Point<Pixels>) + 'static,
) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.0;
            let at = |x: f32, y: f32| pt(ox, oy, x * s, y * s);
            let mut pen = stroke(width * s, LineCap::Round);
            draw(&mut pen, &at);
            paint(pen, color, window);
        },
    )
    .size(px(12.0))
    .flex_shrink_0()
    .into_any_element()
}

const PIXEL_DELAY: [f32; 9] = [0.0, 120.0, 240.0, 120.0, 240.0, 360.0, 240.0, 360.0, 480.0];

const fn mask(id: &[u8]) -> [bool; 9] {
    let mut t: u32 = 0;
    let mut i = 0;
    while i < id.len() {
        t = t.wrapping_mul(31).wrapping_add(id[i] as u32);
        i += 1;
    }
    let mut round = 0;
    while round < 64 {
        let n = (t >> (round % 26)) & 63;
        let mut bits = [false; 9];
        let mut ons = 0u8;
        let mut col = 0u32;
        let mut k = 0;
        while col < 3 {
            let b0 = ((n >> (col * 2)) & 1) == 1;
            let b1 = ((n >> (col * 2 + 1)) & 1) == 1;
            bits[k] = b0;
            k += 1;
            bits[k] = b1;
            k += 1;
            bits[k] = b0;
            k += 1;
            if b0 {
                ons += 1;
            }
            if b1 {
                ons += 1;
            }
            if b0 {
                ons += 1;
            }
            col += 1;
        }
        if ons >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        round += 1;
    }
    [true, false, true, false, true, false, true, false, true]
}

const PLANNER: [bool; 9] = mask(b"planner");
const BUILDER: [bool; 9] = mask(b"builder");
const QA_BOT: [bool; 9] = mask(b"qa-bot");
const REVIEWER: [bool; 9] = mask(b"reviewer");
const SEC: [bool; 9] = mask(b"sec");
const _: () = assert!(
    PLANNER[0]
        && PLANNER[1]
        && PLANNER[2]
        && !PLANNER[3]
        && PLANNER[4]
        && !PLANNER[5]
        && !PLANNER[6]
        && PLANNER[7]
        && !PLANNER[8]
);
const _: () = assert!(BUILDER[0] && !BUILDER[3] && BUILDER[6] && !BUILDER[7] && BUILDER[8]);
const _: () = assert!(QA_BOT[0] && !QA_BOT[1] && QA_BOT[3] && QA_BOT[8]);
const _: () = assert!(
    REVIEWER[0] && !REVIEWER[1] && REVIEWER[4] && !REVIEWER[6] && REVIEWER[7] && !REVIEWER[8]
);
const _: () = assert!(SEC[0] && SEC[2] && !SEC[3] && SEC[6] && !SEC[7] && SEC[8]);

pub(super) fn pixels(
    slot: &str,
    agent: &str,
    busy: bool,
    color: Hsla,
    box_px: f32,
    gap: f32,
) -> AnyElement {
    let bits = mask(agent.as_bytes());
    let cell = 3.0;
    let inner = cell * 3.0 + gap * 2.0;
    let origin = (box_px - inner) / 2.0;
    let mut mark = div().relative().size(px(box_px)).flex_shrink_0();
    for i in 0..9 {
        let x = origin + (i % 3) as f32 * (cell + gap);
        let y = origin + (i / 3) as f32 * (cell + gap);
        let on = bits[i];
        let dot = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(cell))
            .rounded(px(0.75))
            .bg(color);
        let drawn = if busy && on {
            let delay = PIXEL_DELAY[i];
            dot.with_animation(
                format!("alp-px-{slot}-{i}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| {
                    let phase = (t - delay / 1200.0).rem_euclid(1.0);
                    el.opacity(0.6 + 0.4 * (phase * TAU).cos())
                },
            )
            .into_any_element()
        } else if busy {
            dot.opacity(0.16).into_any_element()
        } else if on {
            dot.into_any_element()
        } else {
            dot.opacity(0.0).into_any_element()
        };
        mark = mark.child(drawn);
    }
    mark.into_any_element()
}

pub(super) fn sheen(id: String, width: f32, color: Hsla, ms: u64) -> AnyElement {
    let band = width * 0.42;
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(band))
                .bg(color)
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(ms)).repeat(),
                    move |el, t| el.left(px(width - ease_io(t) * (width + band))),
                ),
        )
        .into_any_element()
}

pub(super) fn bar_shine(id: String, width: f32) -> AnyElement {
    let band = (width * 0.55).max(6.0);
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(band))
        .bg(hue(0xffffff8c))
        .with_animation(
            id,
            Animation::new(Duration::from_millis(1600)).repeat(),
            move |el, t| el.left(px(-band + ease_io(t) * (width + band))),
        )
        .into_any_element()
}

pub(super) fn pulse(color: Hsla) -> AnyElement {
    div()
        .size(px(6.0))
        .rounded_full()
        .bg(color)
        .flex_shrink_0()
        .with_animation(
            "alp-pulse",
            Animation::new(Duration::from_millis(1600)).repeat(),
            |el, t| el.opacity(0.675 + 0.325 * (t * TAU).cos()),
        )
        .into_any_element()
}

pub(super) fn shot(phone: bool, broken: bool) -> AnyElement {
    let radius = if phone { 8.0 } else { 6.0 };
    let mut win = div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(hue(0xffffffff))
        .rounded_t(px(radius))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(0.0), hue(0x00000012)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.0), px(1.0), hue(0x0000000a)).blur_radius(px(2.0)),
        ]);
    win = if phone {
        win.w(relative(0.38))
            .h_full()
            .flex_grow(0.0)
            .flex_shrink(0.0)
    } else {
        win.flex_1().min_w(px(0.0)).h_full()
    };
    let mut dots = div()
        .h(px(11.0))
        .px(px(6.0))
        .flex()
        .items_center()
        .gap(px(3.0))
        .flex_shrink_0()
        .shadow(vec![
            BoxShadow::new(px(0.0), px(-0.5), hue(0x00000012)).inset(),
        ]);
    for _ in 0..3 {
        dots = dots.child(div().size(px(3.5)).rounded_full().bg(hue(0x0000001a)));
    }
    div()
        .absolute()
        .inset_0()
        .flex()
        .justify_center()
        .pt(px(12.0))
        .px(px(12.0))
        .child(win.child(dots).child(checkout(phone, broken)))
        .into_any_element()
}

fn bar(width: f32) -> AnyElement {
    div()
        .h(px(4.0))
        .w(relative(width))
        .rounded(px(2.0))
        .bg(hue(0x0000000f))
        .flex_shrink_0()
        .into_any_element()
}

fn checkout(phone: bool, broken: bool) -> AnyElement {
    let img_h = if phone { 14.0 } else { 24.0 };
    let left = div()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex_grow(1.4)
        .flex_shrink(1.0)
        .flex_basis(px(0.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(bar(0.46))
        .child(
            div()
                .h(px(img_h))
                .w_full()
                .rounded(px(3.0))
                .bg(hue(0x0000000f)),
        )
        .child(bar(0.80))
        .child(bar(0.62));
    let mut pay = div()
        .relative()
        .mt(px(if broken { 8.0 } else { 4.0 }))
        .h(px(9.0))
        .w_full()
        .rounded(px(3.0))
        .bg(hue(0x0000001a));
    if broken {
        pay = pay.child(
            div()
                .absolute()
                .top(px(-3.0))
                .left(px(-3.0))
                .right(px(-3.0))
                .bottom(px(-3.0))
                .rounded(px(6.0))
                .border_1()
                .border_color(hue(0xe5484db3)),
        );
    }
    let side = div()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .flex_basis(px(0.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(bar(0.40))
        .child(
            div()
                .h(px(8.0))
                .w_full()
                .rounded(px(3.0))
                .shadow(vec![BoxShadow::new(px(0.0), px(0.0), hue(0x0000001a))
                    .spread_radius(px(0.5))
                    .inset()]),
        )
        .child(pay);
    let mut page = div()
        .flex_1()
        .min_h_0()
        .flex()
        .gap(px(if phone { 4.0 } else { 8.0 }));
    page = if phone {
        page.p(px(7.0))
    } else {
        page.pt(px(8.0)).pb(px(8.0)).px(px(9.0))
    };
    page = if phone { page.flex_col() } else { page };
    page.child(left).child(side).into_any_element()
}

pub(super) fn log_view(
    lines: &'static [&'static str],
    limit: usize,
    big: bool,
    text: Hsla,
    muted: Hsla,
    ok: Hsla,
    bad: Hsla,
    hair: Hsla,
) -> AnyElement {
    let start = lines.len().saturating_sub(limit);
    let mut col = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(1.0))
        .px(px(8.0))
        .pt(px(7.0))
        .pb(px(7.0))
        .bg(hue(0xffffffff))
        .rounded_t(px(6.0))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(0.0), hair).spread_radius(px(0.5)),
            BoxShadow::new(px(0.0), px(1.0), hue(0x0000000a)).blur_radius(px(2.0)),
        ])
        .font_family("Menlo")
        .text_size(px(if big { 11.0 } else { 8.5 }))
        .line_height(px(if big { 16.0 } else { 12.0 }));
    for line in &lines[start..] {
        let trimmed = line.trim_start();
        let lower = trimmed.to_ascii_lowercase();
        let marked =
            trimmed.starts_with('✓') || lower.starts_with("pass") || lower.starts_with("ok ");
        let failed = trimmed.starts_with('✗')
            || trimmed.starts_with('×')
            || lower.starts_with("fail")
            || lower.starts_with("err");
        let color = if !big {
            muted
        } else if marked {
            ok
        } else if failed {
            bad
        } else {
            text
        };
        col = col.child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(color)
                .child(*line),
        );
    }
    let mut pad = div()
        .absolute()
        .inset_0()
        .pt(px(12.0))
        .px(px(12.0))
        .flex()
        .flex_col();
    if !big {
        pad = pad.justify_end();
    }
    pad.child(col).into_any_element()
}

#[derive(Clone, Copy)]
pub(super) struct ArcPaint {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    pub on: bool,
    pub reveal: f32,
    pub head: f32,
    pub focus: bool,
    pub lit: bool,
}

#[derive(Clone, Copy)]
pub(super) struct LinkPaint {
    pub x: f32,
    pub hot: bool,
    pub head: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Spark {
    pub arc: u8,
    pub d: f32,
    pub op: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Scene {
    pub arcs: [ArcPaint; 3],
    pub links: [LinkPaint; 4],
    pub sparks: [Option<Spark>; 5],
    pub edge: Hsla,
    pub never: Hsla,
    pub strong: Hsla,
    pub spark: Hsla,
}

pub(super) fn arc_length(x0: f32, x1: f32, y: f32) -> f32 {
    poly_len(&arc_points(x0, x1, y))
}

pub(super) fn board_lines(scene: Scene, w: f32, h: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_scene(bounds, scene, window),
    )
    .absolute()
    .top_0()
    .left_0()
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

fn paint_scene(bounds: Bounds<Pixels>, scene: Scene, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    for arc in &scene.arcs {
        let base = if arc.on { scene.edge } else { scene.never };
        let color = if arc.focus && arc.lit {
            scene.strong
        } else if arc.focus {
            base.opacity(0.3)
        } else {
            base
        };
        if !(arc.on && arc.reveal < 0.02) {
            let pts = arc_points(arc.x0, arc.x1, arc.y);
            let len = poly_len(&pts).max(1.0);
            let mut path = if !arc.on {
                stroke(1.5, LineCap::Butt).dash_array(&[px(3.0), px(4.0)])
            } else if arc.reveal < 0.999 {
                stroke(1.5, LineCap::Butt).dash_array(&[px(len * arc.reveal.max(0.01)), px(len)])
            } else {
                stroke(1.5, LineCap::Butt)
            };
            path.move_to(pt(ox, oy, arc.x0, 98.0));
            path.line_to(pt(ox, oy, arc.x0, arc.y - 5.0));
            quad(
                &mut path,
                ox,
                oy,
                arc.x0,
                arc.y - 5.0,
                arc.x0,
                arc.y,
                arc.x0 - 5.0,
                arc.y,
            );
            path.line_to(pt(ox, oy, arc.x1 + 5.0, arc.y));
            quad(
                &mut path,
                ox,
                oy,
                arc.x1 + 5.0,
                arc.y,
                arc.x1,
                arc.y,
                arc.x1,
                arc.y - 5.0,
            );
            path.line_to(pt(ox, oy, arc.x1, 104.0));
            paint(path, color, window);
        }
        if arc.head > 0.02 {
            paint(
                tri(
                    ox,
                    oy,
                    &[(arc.x1 - 3.5, 104.0), (arc.x1, 98.0), (arc.x1 + 3.5, 104.0)],
                ),
                color.opacity(arc.head),
                window,
            );
        }
    }
    for link in &scene.links {
        if link.head < 0.02 {
            continue;
        }
        let color = if link.hot { scene.edge } else { scene.never };
        paint(
            tri(
                ox,
                oy,
                &[
                    (link.x - 2.5, 42.0),
                    (link.x + 3.0, 46.0),
                    (link.x - 2.5, 50.0),
                ],
            ),
            color.opacity(link.head),
            window,
        );
    }
    for spark in scene.sparks.into_iter().flatten() {
        let arc = scene.arcs[spark.arc as usize];
        paint_spark(
            window,
            ox,
            oy,
            &arc_points(arc.x0, arc.x1, arc.y),
            spark,
            scene.spark,
        );
    }
}

fn tri(ox: f32, oy: f32, pts: &[(f32, f32)]) -> PathBuilder {
    let mut path = PathBuilder::fill();
    path.move_to(pt(ox, oy, pts[0].0, pts[0].1));
    path.line_to(pt(ox, oy, pts[1].0, pts[1].1));
    path.line_to(pt(ox, oy, pts[2].0, pts[2].1));
    path.close();
    path
}

fn paint_spark(
    window: &mut Window,
    ox: f32,
    oy: f32,
    pts: &[(f32, f32)],
    spark: Spark,
    color: Hsla,
) {
    if spark.op < 0.02 || pts.len() < 2 {
        return;
    }
    let cum = cum_len(pts);
    let len = *cum.last().unwrap_or(&0.0);
    if len < 4.0 {
        return;
    }
    let seg = 46.0_f32.min(len * 0.6);
    let travel = spark.d * (len + seg);
    let head = travel.min(len);
    let tail = (travel - seg).clamp(0.0, len);
    if head - tail < 0.5 {
        return;
    }
    for i in 0..4 {
        let a = tail + (head - tail) * (i as f32) / 4.0;
        let b = tail + (head - tail) * (i as f32 + 1.0) / 4.0;
        let part = slice(pts, &cum, a, b);
        let mut path = stroke(2.0, LineCap::Round);
        path.move_to(pt(ox, oy, part[0].0, part[0].1));
        for p in part.iter().skip(1) {
            path.line_to(pt(ox, oy, p.0, p.1));
        }
        paint(
            path,
            color.opacity(spark.op * (i as f32 + 1.0) / 4.0),
            window,
        );
    }
}

fn arc_points(x0: f32, x1: f32, y: f32) -> Vec<(f32, f32)> {
    let mut pts = vec![(x0, 98.0), (x0, y - 5.0)];
    push_quad(&mut pts, x0, y - 5.0, x0, y, x0 - 5.0, y);
    pts.push((x1 + 5.0, y));
    push_quad(&mut pts, x1 + 5.0, y, x1, y, x1, y - 5.0);
    pts.push((x1, 104.0));
    pts
}

fn push_quad(pts: &mut Vec<(f32, f32)>, x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) {
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let u = 1.0 - t;
        pts.push((
            u * u * x0 + 2.0 * u * t * cx + t * t * x1,
            u * u * y0 + 2.0 * u * t * cy + t * t * y1,
        ));
    }
}

fn poly_len(pts: &[(f32, f32)]) -> f32 {
    pts.windows(2)
        .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
        .sum()
}

fn cum_len(pts: &[(f32, f32)]) -> Vec<f32> {
    let mut cum = Vec::with_capacity(pts.len());
    cum.push(0.0);
    for w in pts.windows(2) {
        cum.push(cum.last().copied().unwrap_or(0.0) + (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1));
    }
    cum
}

fn point_at(pts: &[(f32, f32)], cum: &[f32], dist: f32) -> (f32, f32) {
    if dist <= 0.0 {
        return pts[0];
    }
    let total = *cum.last().unwrap_or(&0.0);
    if dist >= total {
        return *pts.last().unwrap();
    }
    for i in 0..pts.len() - 1 {
        if cum[i + 1] >= dist {
            let span = (cum[i + 1] - cum[i]).max(0.001);
            let t = (dist - cum[i]) / span;
            return (
                pts[i].0 + (pts[i + 1].0 - pts[i].0) * t,
                pts[i].1 + (pts[i + 1].1 - pts[i].1) * t,
            );
        }
    }
    *pts.last().unwrap()
}

fn slice(pts: &[(f32, f32)], cum: &[f32], a: f32, b: f32) -> Vec<(f32, f32)> {
    let mut out = vec![point_at(pts, cum, a)];
    for (i, p) in pts.iter().enumerate() {
        if cum[i] > a + 0.2 && cum[i] < b - 0.2 {
            out.push(*p);
        }
    }
    out.push(point_at(pts, cum, b));
    out
}
