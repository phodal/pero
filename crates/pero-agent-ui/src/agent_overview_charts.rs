//! Chart cards for the Agent Overview preview: time split, token budget,
//! response time, the migration bar, and the next-run window.
//!
//! Glyphs are the affectUI paths. Paint adds the canvas origin, and curves
//! go through `cubic_bezier_to`.
use super::agent_overview::*;
use super::gallery::Gallery;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;
const SPLIT_NAME: [&str; 4] = ["Working", "Tool calls", "Waiting on you", "Idle"];
const SPLIT_COLOR: [u32; 4] = [0x0190feff, 0xa651f0ff, 0xee3e9eff, 0xe8b000ff];
const PIXEL_DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
const TOOK_MS: f64 = 846_000.;
const KAPPA: f32 = 0.552_284_8;
#[derive(Clone, Copy)]
pub(super) enum Glyph {
    Bolt,
    Clock,
    Coil,
    Pulse,
    Route,
    Calendar,
    Arrow,
}
pub(super) fn glyph(kind: Glyph, color: Hsla, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_glyph(kind, color, bounds, window),
    )
    .size(px(size))
    .into_any_element()
}
fn paint_glyph(kind: Glyph, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let vb = if matches!(kind, Glyph::Arrow) {
        24.
    } else {
        16.
    };
    let s = bounds.size.width.as_f32() / vb;
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    match kind {
        Glyph::Bolt => paint_bolt(ox, oy, s, color, window),
        Glyph::Clock => paint_clock(ox, oy, s, color, window),
        Glyph::Coil => paint_coil(ox, oy, s, color, window),
        Glyph::Pulse => paint_pulse(ox, oy, s, color, window),
        Glyph::Route => paint_route(ox, oy, s, color, window),
        Glyph::Calendar => paint_calendar(ox, oy, s, color, window),
        Glyph::Arrow => paint_arrow(ox, oy, s, color, window),
    }
}
fn pt(ox: f32, oy: f32, s: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x * s), px(oy + y * s))
}
fn stroke(width: f32) -> PathBuilder {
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
fn ellipse(path: &mut PathBuilder, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, rx: f32, ry: f32) {
    let kx = rx * KAPPA;
    let ky = ry * KAPPA;
    path.move_to(pt(ox, oy, s, cx + rx, cy));
    path.cubic_bezier_to(
        pt(ox, oy, s, cx, cy + ry),
        pt(ox, oy, s, cx + rx, cy + ky),
        pt(ox, oy, s, cx + kx, cy + ry),
    );
    path.cubic_bezier_to(
        pt(ox, oy, s, cx - rx, cy),
        pt(ox, oy, s, cx - kx, cy + ry),
        pt(ox, oy, s, cx - rx, cy + ky),
    );
    path.cubic_bezier_to(
        pt(ox, oy, s, cx, cy - ry),
        pt(ox, oy, s, cx - rx, cy - ky),
        pt(ox, oy, s, cx - kx, cy - ry),
    );
    path.cubic_bezier_to(
        pt(ox, oy, s, cx + rx, cy),
        pt(ox, oy, s, cx + kx, cy - ry),
        pt(ox, oy, s, cx + rx, cy - ky),
    );
    path.close();
}
fn round_rect(
    path: &mut PathBuilder,
    ox: f32,
    oy: f32,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
) {
    let k = r * KAPPA;
    path.move_to(pt(ox, oy, s, x + r, y));
    path.line_to(pt(ox, oy, s, x + w - r, y));
    path.cubic_bezier_to(
        pt(ox, oy, s, x + w, y + r),
        pt(ox, oy, s, x + w - k, y),
        pt(ox, oy, s, x + w, y + k),
    );
    path.line_to(pt(ox, oy, s, x + w, y + h - r));
    path.cubic_bezier_to(
        pt(ox, oy, s, x + w - r, y + h),
        pt(ox, oy, s, x + w, y + h - k),
        pt(ox, oy, s, x + w - k, y + h),
    );
    path.line_to(pt(ox, oy, s, x + r, y + h));
    path.cubic_bezier_to(
        pt(ox, oy, s, x, y + h - r),
        pt(ox, oy, s, x + k, y + h),
        pt(ox, oy, s, x, y + h - k),
    );
    path.line_to(pt(ox, oy, s, x, y + r));
    path.cubic_bezier_to(
        pt(ox, oy, s, x + r, y),
        pt(ox, oy, s, x, y + k),
        pt(ox, oy, s, x + k, y),
    );
    path.close();
}
fn paint_bolt(ox: f32, oy: f32, s: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    path.move_to(pt(ox, oy, s, 9.2, 1.6));
    path.line_to(pt(ox, oy, s, 3.4, 9.));
    path.line_to(pt(ox, oy, s, 7.5, 9.));
    path.line_to(pt(ox, oy, s, 6.6, 14.4));
    path.line_to(pt(ox, oy, s, 12.6, 7.));
    path.line_to(pt(ox, oy, s, 8.4, 7.));
    path.close();
    paint(path, color, window);
}
fn paint_clock(ox: f32, oy: f32, s: f32, color: Hsla, window: &mut Window) {
    let mut ring = stroke(1.5 * s);
    ellipse(&mut ring, ox, oy, s, 8., 9., 5.25, 5.25);
    paint(ring, color, window);
    let mut hands = stroke(1.5 * s);
    hands.move_to(pt(ox, oy, s, 8., 6.5));
    hands.line_to(pt(ox, oy, s, 8., 9.));
    hands.line_to(pt(ox, oy, s, 9.6, 10.2));
    hands.move_to(pt(ox, oy, s, 6.5, 1.75));
    hands.line_to(pt(ox, oy, s, 9.5, 1.75));
    hands.move_to(pt(ox, oy, s, 12.2, 4.3));
    hands.line_to(pt(ox, oy, s, 13.1, 3.4));
    paint(hands, color, window);
}
fn paint_coil(ox: f32, oy: f32, s: f32, color: Hsla, window: &mut Window) {
    let mut body = stroke(1.5 * s);
    ellipse(&mut body, ox, oy, s, 8., 5., 5.25, 2.5);
    body.move_to(pt(ox, oy, s, 2.75, 5.));
    body.line_to(pt(ox, oy, s, 2.75, 11.));
    body.cubic_bezier_to(
        pt(ox, oy, s, 8., 13.5),
        pt(ox, oy, s, 2.75, 12.38),
        pt(ox, oy, s, 5.1, 13.5),
    );
    body.cubic_bezier_to(
        pt(ox, oy, s, 13.25, 11.),
        pt(ox, oy, s, 10.9, 13.5),
        pt(ox, oy, s, 13.25, 12.38),
    );
    body.line_to(pt(ox, oy, s, 13.25, 5.));
    body.move_to(pt(ox, oy, s, 2.75, 8.));
    body.cubic_bezier_to(
        pt(ox, oy, s, 8., 10.5),
        pt(ox, oy, s, 2.75, 9.38),
        pt(ox, oy, s, 5.1, 10.5),
    );
    body.cubic_bezier_to(
        pt(ox, oy, s, 13.25, 8.),
        pt(ox, oy, s, 10.9, 10.5),
        pt(ox, oy, s, 13.25, 9.38),
    );
    paint(body, color, window);
}
fn paint_pulse(ox: f32, oy: f32, s: f32, color: Hsla, window: &mut Window) {
    let pts = [
        (1.5, 8.5),
        (4.1, 8.5),
        (5.7, 4.5),
        (8.3, 12.5),
        (10.1, 7.),
        (11.1, 8.5),
        (14.5, 8.5),
    ];
    let mut path = stroke(1.6 * s);
    path.move_to(pt(ox, oy, s, pts[0].0, pts[0].1));
    for (x, y) in pts.iter().skip(1) {
        path.line_to(pt(ox, oy, s, *x, *y));
    }
    paint(path, color, window);
}
fn paint_route(ox: f32, oy: f32, s: f32, color: Hsla, window: &mut Window) {
    for (cx, cy) in [(3.5, 12.5), (12.5, 3.5)] {
        let mut disc = PathBuilder::fill();
        ellipse(&mut disc, ox, oy, s, cx, cy, 2., 2.);
        disc.close();
        paint(disc, color, window);
    }
    let mut path = stroke(1.4 * s);
    path.move_to(pt(ox, oy, s, 5.5, 12.5));
    path.line_to(pt(ox, oy, s, 10., 12.5));
    path.cubic_bezier_to(
        pt(ox, oy, s, 7.75, 10.25),
        pt(ox, oy, s, 8.757, 12.5),
        pt(ox, oy, s, 7.75, 11.493),
    );
    path.cubic_bezier_to(
        pt(ox, oy, s, 10., 8.),
        pt(ox, oy, s, 7.75, 9.007),
        pt(ox, oy, s, 8.757, 8.),
    );
    path.line_to(pt(ox, oy, s, 6., 8.));
    path.cubic_bezier_to(
        pt(ox, oy, s, 8.25, 5.75),
        pt(ox, oy, s, 7.243, 8.),
        pt(ox, oy, s, 8.25, 6.993),
    );
    path.cubic_bezier_to(
        pt(ox, oy, s, 6., 3.5),
        pt(ox, oy, s, 8.25, 4.507),
        pt(ox, oy, s, 7.243, 3.5),
    );
    path.line_to(pt(ox, oy, s, 10.5, 3.5));
    paint(path, color.opacity(0.55), window);
}
fn paint_calendar(ox: f32, oy: f32, s: f32, color: Hsla, window: &mut Window) {
    let mut body = stroke(1.5 * s);
    round_rect(&mut body, ox, oy, s, 2., 3., 12., 11., 2.5);
    body.move_to(pt(ox, oy, s, 5.25, 1.75));
    body.line_to(pt(ox, oy, s, 5.25, 4.25));
    body.move_to(pt(ox, oy, s, 10.75, 1.75));
    body.line_to(pt(ox, oy, s, 10.75, 4.25));
    body.move_to(pt(ox, oy, s, 2., 6.75));
    body.line_to(pt(ox, oy, s, 14., 6.75));
    paint(body, color, window);
    let mut mark = PathBuilder::fill();
    round_rect(&mut mark, ox, oy, s, 5., 9., 6., 2.5, 1.);
    paint(mark, color, window);
}
fn paint_arrow(ox: f32, oy: f32, s: f32, color: Hsla, window: &mut Window) {
    let mut path = stroke(1.8 * s);
    path.move_to(pt(ox, oy, s, 4., 12.));
    path.line_to(pt(ox, oy, s, 20., 12.));
    path.move_to(pt(ox, oy, s, 15., 7.));
    path.line_to(pt(ox, oy, s, 20., 12.));
    path.line_to(pt(ox, oy, s, 15., 17.));
    paint(path, color, window);
}
fn pixel_bits(id: &str) -> [bool; 9] {
    let mut hash = 0u32;
    for byte in id.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
    }
    for attempt in 0..64 {
        let n = (hash >> (attempt % 26)) & 63;
        let mut bits = [false; 9];
        let mut idx = 0;
        for row in 0..3 {
            let a = (n >> (row * 2)) & 1 == 1;
            let b = (n >> (row * 2 + 1)) & 1 == 1;
            for on in [a, b, a] {
                if idx < 9 {
                    bits[idx] = on;
                    idx += 1;
                }
            }
        }
        if bits.iter().filter(|&&on| on).count() >= 5 {
            return bits;
        }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}
fn pixel_grid(id: &str, busy: bool, prefix: &'static str) -> AnyElement {
    let bits = pixel_bits(id);
    let mut rows = Vec::new();
    for row in 0..3 {
        let mut cols = Vec::new();
        for col in 0..3 {
            cols.push(pixel_cell(row * 3 + col, bits[row * 3 + col], busy, prefix));
        }
        rows.push(div().flex().gap(px(1.)).children(cols).into_any_element());
    }
    div()
        .w(px(12.))
        .flex()
        .flex_col()
        .gap(px(1.))
        .children(rows)
        .into_any_element()
}
fn pixel_cell(index: usize, on: bool, busy: bool, prefix: &'static str) -> AnyElement {
    if !on {
        return div().size(px(2.5)).into_any_element();
    }
    let dot = div().size(px(2.5)).rounded(px(0.6)).bg(hue(0xffffffff));
    if !busy {
        return dot.into_any_element();
    }
    let delay = PIXEL_DELAY[index] / 1200.;
    dot.with_animation(
        format!("{prefix}-{index}"),
        Animation::new(Duration::from_millis(1200)).repeat(),
        move |el, t| el.opacity(0.625 + 0.375 * ((t + delay) * std::f32::consts::TAU).cos()),
    )
    .into_any_element()
}
fn sheen(id: &'static str, ms: u64, width: f32, peak: u32) -> AnyElement {
    div()
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .w(px((width * 0.45).max(28.)))
        .bg(linear_gradient(
            90.,
            LinearColorStop {
                color: hue(0xffffff00),
                percentage: 0.,
            },
            LinearColorStop {
                color: hue(peak),
                percentage: 1.,
            },
        ))
        .with_animation(
            id,
            Animation::new(Duration::from_millis(ms)).repeat(),
            move |el, t| el.left(px((1.15 - t * 2.3) * width)),
        )
        .into_any_element()
}
fn hover_clear(current: Option<u8>, slot: u8, on: bool) -> Option<u8> {
    if on {
        Some(slot)
    } else if current == Some(slot) {
        None
    } else {
        current
    }
}
pub(super) fn timesplit_card(
    state: &AgentOverviewState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (ms, live) = slices(script_step(state.script_ms));
    let total: f64 = ms.iter().sum();
    let counts = spread(ms, 60);
    let mut ticks = Vec::new();
    for (slice, &n) in counts.iter().enumerate() {
        for _ in 0..n {
            ticks.push(slice);
        }
    }
    let live_at = if live && counts[0] > 0 {
        Some(counts[0] - 1)
    } else {
        None
    };
    let picked = state.split_hover.or(state.split_pin);
    frame(
        skin,
        head(
            state,
            skin,
            "Time this week",
            Glyph::Clock,
            0xa651f0ff,
            1,
            cx,
        ),
        panel(skin)
            .px(px(18.))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(12.))
            .child(split_top(skin, total, picked))
            .child(split_strip(&ticks, live_at, picked))
            .child(split_parts(skin, ms, total, picked, cx)),
    )
}
fn split_top(skin: &Skin, total: f64, picked: Option<u8>) -> impl IntoElement {
    let mut legend = Vec::new();
    for index in 0..4 {
        let on = picked == Some(index as u8);
        legend.push(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(if on { skin.ink } else { skin.muted })
                .opacity(if picked.is_some() && !on { 0.4 } else { 1. })
                .child(
                    div()
                        .size(px(8.))
                        .rounded(px(2.))
                        .bg(hue(SPLIT_COLOR[index])),
                )
                .child(SPLIT_NAME[index])
                .into_any_element(),
        );
    }
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(18.))
                .line_height(px(24.))
                .font_weight(skin.value)
                .text_color(skin.strong)
                .child(if total > 0. {
                    dur(total)
                } else {
                    "No time yet".into()
                }),
        )
        .child(div().ml_auto().flex().gap(px(14.)).children(legend))
}
fn split_strip(ticks: &[usize], live_at: Option<usize>, picked: Option<u8>) -> impl IntoElement {
    let mut cells = Vec::new();
    for (index, &slice) in ticks.iter().enumerate() {
        let on = picked == Some(slice as u8);
        let dim = picked.is_some() && !on;
        let delay = index as f32 * 9.;
        let total = delay + 420.;
        let mut tick = div()
            .id(format!("aov-tick-{index}"))
            .relative()
            .flex_1()
            .rounded(px(1.5))
            .overflow_hidden()
            .bg(hue(SPLIT_COLOR[slice]));
        if live_at == Some(index) {
            tick = tick.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .right(px(0.))
                    .h(px(14.))
                    .bg(hue(0xffffffd9))
                    .with_animation(
                        "aov-split-shine",
                        Animation::new(Duration::from_millis(1300)).repeat(),
                        |el, t| el.top(px(18. - t * 36.)),
                    ),
            );
        }
        cells.push(
            tick.with_animation(
                format!("aov-tick-grow-{index}"),
                Animation::new(Duration::from_millis(total as u64)),
                move |el, t| {
                    let ms = t * total;
                    let u = if ms < delay {
                        0.
                    } else {
                        ease_css(((ms - delay) / 420.).clamp(0., 1.))
                    };
                    el.h(px(4. + 16. * u))
                        .opacity(if dim { 0.22 * u } else { u })
                },
            )
            .into_any_element(),
        );
    }
    div()
        .h(px(20.))
        .flex()
        .items_end()
        .gap(px(2.))
        .children(cells)
}
fn split_parts(
    skin: &Skin,
    ms: [f64; 4],
    total: f64,
    picked: Option<u8>,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let mut parts = Vec::new();
    for index in 0..4 {
        let on = picked == Some(index as u8);
        let share = if total <= 0. {
            "0".into()
        } else if ms[index] > 0. && ms[index] / total < 0.01 {
            "<1".into()
        } else {
            format!("{}", (ms[index] / total * 100.).round() as i32)
        };
        parts.push(
            div()
                .id(format!("aov-part-{index}"))
                .flex_1()
                .min_w_0()
                .relative()
                .pl(px(10.))
                .opacity(if picked.is_some() && !on { 0.4 } else { 1. })
                .cursor_pointer()
                .on_hover(cx.listener(move |gallery, hovered: &bool, _, cx| {
                    gallery.agent_overview.split_hover =
                        hover_clear(gallery.agent_overview.split_hover, index as u8, *hovered);
                    cx.notify();
                }))
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    let slot = index as u8;
                    gallery.agent_overview.split_pin =
                        if gallery.agent_overview.split_pin == Some(slot) {
                            None
                        } else {
                            Some(slot)
                        };
                    stop_auto(gallery);
                    cx.notify();
                }))
                .child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(2.))
                        .bottom(px(2.))
                        .w(px(1.5))
                        .rounded(px(1.))
                        .bg(hue(SPLIT_COLOR[index])),
                )
                .child(
                    div()
                        .text_size(px(skin.font))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(dur(ms[index])),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(14.))
                        .text_color(skin.muted)
                        .child(format!("{share}%")),
                )
                .into_any_element(),
        );
    }
    div().flex().gap(px(12.)).children(parts)
}
pub(super) fn transit_card(
    state: &AgentOverviewState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (progress, done) = transit_progress(state.script_ms);
    let lane = lane_w(skin);
    let fill_w = 22_f32.max(progress * lane);
    let eta = TOOK_MS * (1. - progress as f64);
    let (label, value, value_color) = if done {
        ("DONE", dur(TOOK_MS), hue(0x007d2ee0))
    } else {
        ("ETA", dur(eta), hue(0xee3e9eff))
    };
    frame(
        skin,
        head(
            state,
            skin,
            "Customer migration",
            Glyph::Route,
            0x14b3f0ff,
            4,
            cx,
        ),
        panel(skin)
            .px(px(18.))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(18.))
            .child(transit_ends(skin, label, value, value_color, done))
            .child(transit_bar(skin, fill_w, progress, done)),
    )
}
fn transit_tip(progress: f32) -> u32 {
    let p = progress.clamp(0.05, 1.);
    if p < 0.55 {
        mix_u32(0x14b3f0ff, 0x0190feff, p / 0.55)
    } else {
        mix_u32(0x0190feff, 0xa651f0ff, (p - 0.55) / 0.45)
    }
}
fn transit_ends(
    skin: &Skin,
    label: &'static str,
    value: String,
    value_color: Hsla,
    done: bool,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .child(place(skin, "Postgres", "prod-eu-1", false))
        .child(
            div()
                .flex_1()
                .h(px(24.))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .right(px(0.))
                        .top(px(12.))
                        .h(px(0.5))
                        .bg(skin.faint),
                )
                .child(
                    div()
                        .with_animation(
                            format!("aov-transit-pill-{done}"),
                            Animation::new(Duration::from_millis(260)),
                            |el, t| el.opacity(ease_css(t)),
                        )
                        .child(pill(skin, label, value, value_color)),
                ),
        )
        .child(place(skin, "Supabase", "eu-central-1", true))
}
fn place(skin: &Skin, code: &'static str, label: &'static str, end: bool) -> impl IntoElement {
    let mut col = div().min_w_0().flex().flex_col();
    if end {
        col = col.items_end();
    }
    col.child(
        div()
            .text_size(px(18.))
            .line_height(px(24.))
            .font_weight(skin.value)
            .text_color(skin.strong)
            .whitespace_nowrap()
            .text_ellipsis()
            .child(code),
    )
    .child(
        div()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(skin.muted)
            .whitespace_nowrap()
            .text_ellipsis()
            .child(label),
    )
}
fn transit_bar(skin: &Skin, fill_w: f32, progress: f32, done: bool) -> impl IntoElement {
    let tip = transit_tip(progress);
    let mut fill = div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .bottom(px(0.))
        .w(px(fill_w))
        .rounded(px(11.))
        .overflow_hidden()
        .bg(linear_gradient(
            90.,
            LinearColorStop {
                color: hue(0x14b3f0ff),
                percentage: 0.,
            },
            LinearColorStop {
                color: hue(tip),
                percentage: 1.,
            },
        ))
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f))
                .spread_radius(px(0.5))
                .inset(),
            BoxShadow::new(px(0.), px(0.), hue(0x0190feff).opacity(0.55))
                .blur_radius(px(12.))
                .spread_radius(px(-2.)),
        ]);
    if !done {
        fill = fill.child(sheen("aov-transit-sweep", 2200, fill_w, 0xffffff73));
    }
    fill = fill.child(
        div()
            .absolute()
            .right(px(0.))
            .top(px(0.))
            .size(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .child(transit_glow(done))
            .child(pixel_grid("migrator", !done, "aov-tr")),
    );
    div()
        .relative()
        .h(px(22.))
        .rounded(px(11.))
        .bg(hue(0x00000009))
        .shadow(vec![BoxShadow::new(px(0.), px(0.), skin.line)
            .spread_radius(px(0.5))
            .inset()])
        .child(fill)
}
fn transit_glow(done: bool) -> AnyElement {
    if done {
        return div().into_any_element();
    }
    div()
        .absolute()
        .rounded(px(99.))
        .bg(hue(0xffffff38))
        .with_animation(
            "aov-transit-glow",
            Animation::new(Duration::from_millis(1600)).repeat(),
            |el, t| {
                let k = (1. + (t * std::f32::consts::TAU).cos()) * 0.5;
                let scale = 0.85 + 0.25 * (1. - k);
                el.size(px(16. * scale))
                    .left(px(11. - 8. * scale))
                    .top(px(11. - 8. * scale))
                    .opacity(0.4 + 0.6 * (1. - k))
            },
        )
        .into_any_element()
}
pub(super) fn budget_card(
    state: &AgentOverviewState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let scale = state.budget_scale.max(1.);
    let count = state.runs.len().max(1);
    let avg = if state.runs.is_empty() {
        0.
    } else {
        state.runs.iter().map(|run| run.tokens as f64).sum::<f64>() / state.runs.len() as f64
    };
    let over = state
        .runs
        .iter()
        .filter(|run| run.tokens as f32 > TOKEN_LIMIT)
        .count();
    let state_text = if state.runs.is_empty() {
        "No runs yet".into()
    } else if over > 0 {
        format!("{over} over budget")
    } else {
        "All within budget".into()
    };
    let picked = state.run_hover.or(state.run_pin);
    let plot_w = (lane_w(skin) - 32.).max(40.);
    frame(
        skin,
        head(
            state,
            skin,
            "Tokens per run",
            Glyph::Coil,
            0x3db872ff,
            2,
            cx,
        ),
        panel(skin)
            .px(px(18.))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(8.))
            .child(budget_top(skin, avg, &state_text, over > 0))
            .child(budget_chart(state, skin, scale, count, plot_w, picked, cx))
            .child(budget_legend(skin)),
    )
}
fn budget_top(skin: &Skin, avg: f64, state_text: &str, over: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(18.))
                .line_height(px(24.))
                .font_weight(skin.value)
                .text_color(skin.strong)
                .whitespace_nowrap()
                .child(format_tokens(avg))
                .child(
                    div()
                        .ml(px(4.))
                        .text_size(px(12.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(skin.muted)
                        .child("avg / run"),
                ),
        )
        .child(
            div()
                .flex_1()
                .relative()
                .h(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .right(px(0.))
                        .top(px(12.))
                        .h(px(0.5))
                        .bg(skin.faint),
                )
                .child(pill(
                    skin,
                    "LIMIT",
                    format_tokens(TOKEN_LIMIT as f64),
                    hue(0xee3e9eff),
                )),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(if over { hue(0xee3e9eff) } else { skin.muted })
                .whitespace_nowrap()
                .child(state_text.to_string()),
        )
}
fn budget_chart(
    state: &AgentOverviewState,
    skin: &Skin,
    scale: f32,
    count: usize,
    plot_w: f32,
    picked: Option<u8>,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let limit_at = (TOKEN_LIMIT / scale).min(1.);
    let mut bars = Vec::new();
    for (index, run) in state.runs.iter().enumerate() {
        let glide = state.budget.get(index).copied();
        let (x, h, _, opacity) = glide
            .map(|glide| glide_sample(&glide, state.elapsed))
            .unwrap_or((0., 0., 0., 0.));
        let on = picked == Some(index as u8);
        let dim = if picked.is_some() && !on { 0.3 } else { 1. };
        let cut = if (run.tokens as f32) > TOKEN_LIMIT {
            (limit_at / h.max(0.001)).clamp(0., 1.)
        } else {
            1.
        };
        let base = hue(MODEL_COLOR[run.model as usize]).opacity(if on { 1. } else { 0.7 });
        bars.push(slot_bar(
            cx,
            "aov-run",
            index,
            x * plot_w,
            0.,
            h * 56.,
            5.,
            2.5,
            1.,
            cut,
            base,
            hue(0xee3e9eff),
            None,
            run.tokens as f32 > scale,
            skin.card,
            opacity * dim,
            false,
        ));
    }
    let tip = picked.and_then(|index| {
        state
            .runs
            .get(index as usize)
            .map(|run| budget_tip(skin, plot_w, count, index, run, scale))
    });
    div()
        .relative()
        .h(px(56.))
        .pl(px(32.))
        .child(
            div()
                .absolute()
                .left(px(0.))
                .bottom(px(limit_at * 56. - 6.))
                .w(px(26.))
                .text_size(px(10.))
                .line_height(px(12.))
                .text_color(hue(0xee3e9eff))
                .child(format_tokens(TOKEN_LIMIT as f64)),
        )
        .child(
            div()
                .absolute()
                .left(px(0.))
                .bottom(px(-6.))
                .text_size(px(10.))
                .line_height(px(12.))
                .text_color(skin.faint)
                .child("0"),
        )
        .child(
            div()
                .relative()
                .h_full()
                .child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .right(px(0.))
                        .bottom(px(limit_at * 56.))
                        .h(px(1.))
                        .bg(hue(0xee3e9e80)),
                )
                .children(bars)
                .children(tip),
        )
}
fn budget_tip(
    skin: &Skin,
    plot_w: f32,
    count: usize,
    index: u8,
    run: &RunPoint,
    scale: f32,
) -> AnyElement {
    let x = (index as f32 + 0.5) / count as f32 * plot_w;
    let y = ((run.tokens as f32).min(scale) / scale * 56.).min(56.);
    let left = if index as usize > count / 2 {
        (x - 150.).max(0.)
    } else {
        x + 10.
    };
    let mut tip = div()
        .absolute()
        .left(px(left))
        .bottom(px((y - if run.tokens as f32 > TOKEN_LIMIT { 34. } else { 25. }).max(0.)))
        .min_w(px(132.))
        .p(px(8.))
        .px(px(10.))
        .rounded(px(8.))
        .bg(skin.card)
        .shadow(pop_shadow())
        .text_size(px(12.))
        .line_height(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.ink)
                .whitespace_nowrap()
                .child(
                    div()
                        .size(px(7.))
                        .rounded(px(4.))
                        .bg(hue(MODEL_COLOR[run.model as usize])),
                )
                .child(format!("Run #{}", 1200 + run.id))
                .child(
                    div()
                        .font_weight(FontWeight::NORMAL)
                        .text_color(skin.muted)
                        .child(format!(" · {}", MODEL_NAME[run.model as usize])),
                ),
        )
        .child(tip_row(
            skin,
            "Tokens",
            format_tokens(run.tokens as f64),
            skin.ink,
        ));
    if run.tokens as f32 > TOKEN_LIMIT {
        tip = tip.child(tip_row(
            skin,
            "Over by",
            format_tokens(run.tokens as f64 - TOKEN_LIMIT as f64),
            hue(0xee3e9eff),
        ));
    }
    tip.with_animation(
        format!("aov-run-tip-{index}"),
        Animation::new(Duration::from_millis(160)),
        |el, t| el.opacity(ease_css(t)),
    )
    .into_any_element()
}
fn budget_legend(skin: &Skin) -> impl IntoElement {
    let mut keys = Vec::new();
    for index in 0..4 {
        keys.push(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.muted)
                .whitespace_nowrap()
                .child(
                    div()
                        .size(px(8.))
                        .rounded(px(2.))
                        .bg(hue(MODEL_COLOR[index])),
                )
                .child(MODEL_NAME[index])
                .into_any_element(),
        );
    }
    div()
        .mt(px(8.))
        .pl(px(32.))
        .h(px(16.))
        .flex()
        .gap(px(16.))
        .overflow_hidden()
        .children(keys)
}
pub(super) fn latency_card(
    state: &AgentOverviewState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let latest = state.hours.last().copied();
    let above = latest.is_some_and(|hour| hour.p95 as f32 > LATENCY_TARGET);
    let picked = state.hour_hover.or(state.hour_pin);
    let plot_w = (shell_w(skin) * 0.6 - 28.).max(40.);
    frame(
        skin,
        head(
            state,
            skin,
            "Response time",
            Glyph::Pulse,
            0xee3e9eff,
            3,
            cx,
        ),
        panel(skin)
            .flex()
            .child(latency_now(skin, latest, above))
            .child(latency_chart(state, skin, plot_w, picked, cx)),
    )
}
fn latency_now(skin: &Skin, latest: Option<HourPoint>, above: bool) -> impl IntoElement {
    let (pill_value, value, state_text) = if let Some(hour) = latest {
        (
            format_ms(hour.p95 as f64),
            format_range(hour.p50 as f64, hour.p95 as f64),
            if above {
                format!("Above the {} target", format_ms(LATENCY_TARGET as f64))
            } else {
                "Stable range".into()
            },
        )
    } else {
        (
            "–".into(),
            "No runs yet".into(),
            "Waiting for the first hour".into(),
        )
    };
    div()
        .w(px(shell_w(skin) * 0.4))
        .h_full()
        .px(px(18.))
        .flex()
        .flex_col()
        .justify_center()
        .items_start()
        .gap(px(2.))
        .shadow(vec![BoxShadow::new(px(-0.5), px(0.), skin.line).inset()])
        .child(
            div()
                .mb(px(10.))
                .child(pill(skin, "NOW", pill_value, hue(0xee3e9eff))),
        )
        .child(
            div()
                .text_size(px(18.))
                .line_height(px(24.))
                .font_weight(skin.value)
                .text_color(skin.strong)
                .whitespace_nowrap()
                .text_ellipsis()
                .child(value),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(if above { hue(0xee3e9eff) } else { skin.muted })
                .child(state_text),
        )
}
fn latency_chart(
    state: &AgentOverviewState,
    skin: &Skin,
    plot_w: f32,
    picked: Option<u8>,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let scale = state.latency_scale.max(1.);
    let goal = LATENCY_TARGET.min(scale) / scale;
    let count = state.hours.len().max(1);
    let stride = 4usize;
    let mut bars = Vec::new();
    let mut labels = Vec::new();
    for (index, hour) in state.hours.iter().enumerate() {
        let glide = state.latency.get(index).copied();
        let (x, h, lo, opacity) = glide
            .map(|glide| glide_sample(&glide, state.elapsed))
            .unwrap_or((0., 0., 0., 0.));
        let on = picked == Some(index as u8);
        let dim = if picked.is_some() && !on { 0.35 } else { 1. };
        let now_bar = index + 1 == state.hours.len();
        let cut = ((goal - lo) / h.max(0.001)).clamp(0., 1.);
        let base = if now_bar {
            hue(0x0190feff)
        } else {
            hue(0x14b3f04d)
        };
        bars.push(slot_bar(
            cx,
            "aov-hour",
            index,
            x * plot_w,
            lo * 96.,
            h * 96.,
            6.,
            3.,
            3.,
            cut,
            base,
            hue(0xee3e9eff),
            Some(hue(0xf28a2eff)),
            hour.p95 as f32 > scale,
            skin.card,
            opacity * dim,
            now_bar,
        ));
        let show = (count - 1 - index) % stride == 0 || on;
        let hide = picked.is_some() && !on;
        labels.push(
            div()
                .absolute()
                .left(px(x * plot_w - 8.))
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(if on { skin.ink } else { skin.faint })
                .opacity(if hide || !show { 0. } else { 1. })
                .child(format!("{:02}", hour.label))
                .into_any_element(),
        );
    }
    let tip = picked.and_then(|index| {
        state
            .hours
            .get(index as usize)
            .map(|hour| latency_tip(skin, plot_w, count, index, hour, scale))
    });
    div()
        .flex_1()
        .h_full()
        .px(px(14.))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(8.))
        .child(
            div()
                .relative()
                .h(px(96.))
                .child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .right(px(0.))
                        .bottom(px(goal * 96.))
                        .h(px(1.))
                        .bg(hue(0xee3e9e73)),
                )
                .children(bars)
                .children(tip),
        )
        .child(div().relative().h(px(14.)).children(labels))
}
fn latency_tip(
    skin: &Skin,
    plot_w: f32,
    count: usize,
    index: u8,
    hour: &HourPoint,
    scale: f32,
) -> AnyElement {
    let x = (index as f32 + 0.5) / count as f32 * plot_w;
    let y = ((hour.p95 as f32).min(scale) / scale * 96.).min(96.);
    let left = if index as usize > count / 2 {
        (x - 140.).max(0.)
    } else {
        x + 10.
    };
    let above = hour.p95 as f32 > LATENCY_TARGET;
    div()
        .absolute()
        .left(px(left))
        .bottom(px((y - 34.).max(0.)))
        .min_w(px(116.))
        .p(px(8.))
        .px(px(10.))
        .rounded(px(8.))
        .bg(skin.card)
        .shadow(pop_shadow())
        .text_size(px(12.))
        .line_height(px(16.))
        .with_animation(
            format!("aov-hour-tip-{index}"),
            Animation::new(Duration::from_millis(160)),
            |el, t| el.opacity(ease_css(t)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.ink)
                .whitespace_nowrap()
                .child(format!("{:02}:00", hour.label))
                .child(
                    div()
                        .font_weight(FontWeight::NORMAL)
                        .text_color(skin.muted)
                        .child(format!(" · {} runs", hour.runs)),
                ),
        )
        .child(tip_row(
            skin,
            "p95",
            format_ms(hour.p95 as f64),
            if above { hue(0xee3e9eff) } else { skin.ink },
        ))
        .child(tip_row(skin, "p50", format_ms(hour.p50 as f64), skin.ink))
        .into_any_element()
}
fn tip_row(skin: &Skin, label: &'static str, value: String, color: Hsla) -> impl IntoElement {
    div()
        .mt(px(2.))
        .flex()
        .justify_between()
        .gap(px(12.))
        .text_color(skin.muted)
        .child(label)
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(value),
        )
}
fn slot_bar(
    cx: &mut Context<Gallery>,
    prefix: &'static str,
    index: usize,
    center: f32,
    bottom: f32,
    height: f32,
    width: f32,
    radius: f32,
    bottom_radius: f32,
    cut: f32,
    base: Hsla,
    at_cut: Hsla,
    at_top: Option<Hsla>,
    clip: bool,
    card: Hsla,
    opacity: f32,
    glow: bool,
) -> AnyElement {
    let top_h = height * (1. - cut);
    let base_h = (height - top_h).max(0.);
    let mut stack = div()
        .absolute()
        .left(px((14. - width) / 2.))
        .bottom(px(0.))
        .w(px(width))
        .h(px(height.max(1.)))
        .rounded_tl(px(radius))
        .rounded_tr(px(radius))
        .rounded_bl(px(bottom_radius))
        .rounded_br(px(bottom_radius))
        .overflow_hidden()
        .flex()
        .flex_col();
    if top_h > 0.4 {
        let band = div().h(px(top_h)).w_full();
        stack = stack.child(match at_top {
            Some(at_top) => band
                .bg(linear_gradient(
                    0.,
                    LinearColorStop {
                        color: at_cut,
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: at_top,
                        percentage: 1.,
                    },
                ))
                .into_any_element(),
            None => band.bg(at_cut).into_any_element(),
        });
    }
    if base_h > 0.4 {
        stack = stack.child(div().h(px(base_h)).w_full().bg(base));
    }
    if glow {
        stack = stack.shadow(vec![BoxShadow::new(px(0.), px(0.), hue(0x0190fe99))
            .blur_radius(px(10.))
            .spread_radius(px(-2.))]);
    }
    let mut hit = div()
        .id(format!("{prefix}-{index}"))
        .absolute()
        .left(px(center - 7.))
        .bottom(px(bottom))
        .w(px(14.))
        .h(px((height + 8.).max(16.)))
        .opacity(opacity)
        .cursor_pointer()
        .on_hover(cx.listener(move |gallery, hovered: &bool, _, cx| {
            let slot = index as u8;
            if prefix == "aov-run" {
                gallery.agent_overview.run_hover =
                    hover_clear(gallery.agent_overview.run_hover, slot, *hovered);
            } else {
                gallery.agent_overview.hour_hover =
                    hover_clear(gallery.agent_overview.hour_hover, slot, *hovered);
            }
            cx.notify();
        }))
        .on_click(cx.listener(move |gallery, _, _, cx| {
            let slot = index as u8;
            if prefix == "aov-run" {
                gallery.agent_overview.run_pin = if gallery.agent_overview.run_pin == Some(slot) {
                    None
                } else {
                    Some(slot)
                };
            } else {
                gallery.agent_overview.hour_pin = if gallery.agent_overview.hour_pin == Some(slot) {
                    None
                } else {
                    Some(slot)
                };
            }
            stop_auto(gallery);
            cx.notify();
        }))
        .child(stack);
    if clip {
        hit = hit.child(
            div()
                .absolute()
                .left(px((14. - width) / 2. - 2.))
                .bottom(px((height - 7.).max(0.)))
                .w(px(width + 4.))
                .h(px(2.))
                .bg(card),
        );
    }
    hit.into_any_element()
}
pub(super) fn window_card(
    state: &AgentOverviewState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    frame(
        skin,
        head(state, skin, "Next run", Glyph::Calendar, 0xf04438ff, 5, cx),
        panel(skin)
            .px(px(18.))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(6.))
            .child(window_times(state, skin))
            .child(window_track(state, skin, cx))
            .child(window_foot(state, skin)),
    )
}
fn along(minute: f32, track: f32) -> f32 {
    (minute - RANGE_LO as f32) / (RANGE_HI - RANGE_LO) as f32 * track
}
fn window_times(state: &AgentOverviewState, skin: &Skin) -> impl IntoElement {
    let track = lane_w(skin);
    let span = (RANGE_HI - RANGE_LO) as f32;
    let narrow = ((state.win_end - state.win_start) as f32) < span * 0.16;
    let margin = span * 0.12;
    let (shown_s, shown_e) = window_shown(state);
    let mut cells = Vec::new();
    if (state.win_start as f32 - RANGE_LO as f32) >= margin {
        cells.push(time_label(
            along(RANGE_LO as f32, track),
            hhmm(RANGE_LO),
            false,
            1,
            skin,
        ));
    }
    if narrow {
        let mid = (shown_s + shown_e) / 2.;
        let j = (mid - RANGE_LO as f32) / span * 100.;
        let edge = if j < 14. {
            1
        } else if j > 86. {
            2
        } else {
            0
        };
        cells.push(time_label(
            along(mid, track),
            format!("{}–{}", hhmm(state.win_start), hhmm(state.win_end)),
            true,
            edge,
            skin,
        ));
    } else {
        cells.push(time_label(
            along(shown_s, track),
            hhmm(state.win_start),
            true,
            edge_of(shown_s, span),
            skin,
        ));
        cells.push(time_label(
            along(shown_e, track),
            hhmm(state.win_end),
            true,
            edge_of(shown_e, span),
            skin,
        ));
    }
    let mid = (state.win_start + state.win_end) as f32 / 2.;
    let hide_end = (RANGE_HI as f32 - state.win_end as f32) < margin
        || (narrow && RANGE_HI as f32 - mid < span * 0.2);
    if !hide_end {
        cells.push(time_label(
            along(RANGE_HI as f32, track),
            hhmm(RANGE_HI),
            false,
            2,
            skin,
        ));
    }
    div().relative().h(px(26.)).children(cells)
}
fn edge_of(minute: f32, span: f32) -> u8 {
    let j = (minute - RANGE_LO as f32) / span * 100.;
    if j < 6. {
        1
    } else if j > 94. {
        2
    } else {
        0
    }
}
fn time_label(x: f32, text: String, strong: bool, edge: u8, skin: &Skin) -> AnyElement {
    let w = text.chars().count() as f32 * 6.2;
    let (left, tick) = match edge {
        1 => (x, 0.),
        2 => (x - w, w - 1.),
        _ => (x - w / 2., w / 2. - 0.5),
    };
    div()
        .absolute()
        .top(px(0.))
        .left(px(left.max(0.)))
        .pb(px(8.))
        .text_size(px(11.))
        .line_height(px(14.))
        .whitespace_nowrap()
        .text_color(if strong { skin.ink } else { skin.muted })
        .font_weight(if strong {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .child(text)
        .child(
            div()
                .absolute()
                .bottom(px(0.))
                .left(px(tick))
                .w(px(1.))
                .h(px(5.))
                .bg(if strong { skin.ink } else { skin.faint }),
        )
        .into_any_element()
}
fn window_track(
    state: &AgentOverviewState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let track = lane_w(skin);
    let (shown_s, shown_e) = window_shown(state);
    let now = window_now(state.script_ms);
    let phase = if now < state.win_start as f32 {
        0
    } else if now < state.win_end as f32 {
        1
    } else {
        2
    };
    let left = along(shown_s, track);
    let width = (along(shown_e, track) - left).max(4.);
    let cut = if phase == 1 {
        ((now - shown_s) / (shown_e - shown_s).max(1.)).clamp(0., 1.)
    } else if phase == 2 {
        1.
    } else {
        0.
    };
    let mut minors = Vec::new();
    let mut minute = RANGE_LO;
    while minute <= RANGE_HI {
        let hour = minute % 60 == 0;
        let x = along(minute as f32, track);
        minors.push(
            div()
                .absolute()
                .left(px(x))
                .top(px(if hour { 10. } else { 13. }))
                .w(px(1.))
                .h(px(if hour { 18. } else { 12. }))
                .bg(hue(0x0000001a))
                .into_any_element(),
        );
        minute += 15;
    }
    div()
        .id("aov-window-track")
        .relative()
        .h(px(38.))
        .rounded(px(8.))
        .on_mouse_move(cx.listener(|gallery, event: &MouseMoveEvent, _, cx| {
            let Some(drag) = gallery.agent_overview.drag else {
                return;
            };
            let width = lane_w(&crate::agent_overview::skin(gallery.look));
            apply_drag(
                drag.kind,
                f32::from(event.position.x) - drag.x,
                width,
                drag.start,
                drag.end,
                &mut gallery.agent_overview.win_start,
                &mut gallery.agent_overview.win_end,
            );
            retarget_window(&mut gallery.agent_overview);
            cx.notify();
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|gallery, _: &MouseUpEvent, _, cx| {
                gallery.agent_overview.drag = None;
                cx.notify();
            }),
        )
        .child(
            div()
                .absolute()
                .left(px(track * 0.08))
                .right(px(track * 0.08))
                .top(px(0.))
                .bottom(px(0.))
                .rounded(px(8.))
                .bg(hue(0x00000008)),
        )
        .children(minors)
        .child(window_block(state, skin, phase, left, width, cut, cx))
        .child(
            div()
                .absolute()
                .left(px(along(now, track) - 0.75))
                .top(px(-4.))
                .bottom(px(-4.))
                .w(px(1.5))
                .rounded(px(1.))
                .bg(skin.ink),
        )
}
fn window_block(
    state: &AgentOverviewState,
    _skin: &Skin,
    phase: u8,
    left: f32,
    width: f32,
    cut: f32,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let mut fill = div()
        .absolute()
        .inset_0()
        .rounded(px(7.))
        .overflow_hidden()
        .bg(linear_gradient(
            90.,
            LinearColorStop {
                color: hue(0xee3e9eff),
                percentage: 0.,
            },
            LinearColorStop {
                color: hue(0xf04438ff),
                percentage: 1.,
            },
        ))
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f))
                .spread_radius(px(0.5))
                .inset(),
            BoxShadow::new(px(0.), px(4.), hue(0xf04438ff).opacity(0.7))
                .blur_radius(px(14.))
                .spread_radius(px(-6.)),
        ])
        .opacity(if phase == 2 { 0.75 } else { 1. });
    if phase == 1 {
        fill = fill
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .left(px(width * cut))
                    .right(px(0.))
                    .bg(hue(0xffffff6b)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .left(px(0.))
                    .w(px((width * cut).max(0.)))
                    .overflow_hidden()
                    .child(sheen("aov-window-sweep", 2000, width * cut, 0xffffff80)),
            );
    }
    div()
        .id("aov-window-block")
        .absolute()
        .top(px(2.))
        .bottom(px(2.))
        .left(px(left))
        .w(px(width))
        .rounded(px(7.))
        .cursor(CursorStyle::OpenHand)
        .on_hover(cx.listener(|gallery, on: &bool, _, cx| {
            gallery.agent_overview.block_hot = *on;
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|gallery, event: &MouseDownEvent, _, cx| {
                begin_drag(gallery, Kind::Move, f32::from(event.position.x));
                cx.notify();
            }),
        )
        .child(fill)
        .child(window_who(phase == 1, width))
        .child(window_grip(true, state.block_hot, cx))
        .child(window_grip(false, true, cx))
}
fn begin_drag(gallery: &mut Gallery, kind: Kind, x: f32) {
    gallery.agent_overview.drag = Some(Drag {
        kind,
        x,
        start: gallery.agent_overview.win_start,
        end: gallery.agent_overview.win_end,
    });
    stop_auto(gallery);
}
fn window_who(busy: bool, _width: f32) -> impl IntoElement {
    div()
        .absolute()
        .left(px(14.))
        .right(px(22.))
        .top(px(0.))
        .bottom(px(0.))
        .flex()
        .items_center()
        .gap(px(7.))
        .overflow_hidden()
        .child(pixel_grid("indexer", busy, "aov-wn"))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .line_height(px(16.))
                .text_color(hue(0xffffffff))
                .text_ellipsis()
                .child("Indexer"),
        )
}
fn window_grip(start: bool, shown: bool, cx: &mut Context<Gallery>) -> impl IntoElement {
    let kind = if start { Kind::Start } else { Kind::End };
    let mut grip = div()
        .id(if start {
            "aov-grip-start"
        } else {
            "aov-grip-end"
        })
        .absolute()
        .top(px(4.))
        .w(px(14.))
        .h(px(26.))
        .rounded(px(4.))
        .cursor(CursorStyle::ResizeLeftRight)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |gallery, event: &MouseDownEvent, _, cx| {
                begin_drag(gallery, kind, f32::from(event.position.x));
                cx.notify();
            }),
        );
    grip = if start {
        grip.left(px(2.))
    } else {
        grip.right(px(2.))
    };
    grip.child(
        div()
            .absolute()
            .top(px(5.))
            .bottom(px(5.))
            .left(px(5.5))
            .w(px(3.))
            .rounded(px(2.))
            .bg(hue(0xffffffff))
            .shadow(grip_mark_shadow())
            .opacity(if shown {
                if start {
                    0.85
                } else {
                    1.
                }
            } else {
                0.
            }),
    )
}
fn grip_mark_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x00000026)).blur_radius(px(2.)),
    ]
}
fn window_foot(state: &AgentOverviewState, skin: &Skin) -> impl IntoElement {
    let now = window_now(state.script_ms);
    let phase = if now < state.win_start as f32 {
        0
    } else if now < state.win_end as f32 {
        1
    } else {
        2
    };
    let status = match phase {
        0 => format!(
            "Starts in {}",
            span_min((state.win_start as f32 - now).round().max(0.) as i32)
        ),
        1 => format!(
            "Running · {} left",
            span_min((state.win_end as f32 - now).round().max(0.) as i32)
        ),
        _ => "Done".into(),
    };
    div()
        .mt(px(4.))
        .flex()
        .items_center()
        .gap(px(12.))
        .min_w_0()
        .text_size(px(12.))
        .line_height(px(16.))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .text_ellipsis()
                .child(div().text_color(skin.ink).child("Reindex search"))
                .child(div().text_color(skin.faint).child(" · "))
                .child(
                    div()
                        .text_color(skin.muted)
                        .child(span_min(state.win_end - state.win_start)),
                ),
        )
        .child(
            div()
                .id(format!("aov-status-{phase}"))
                .flex_shrink_0()
                .text_color(if phase == 1 {
                    hue(0xee3e9eff)
                } else {
                    skin.muted
                })
                .whitespace_nowrap()
                .with_animation(
                    format!("aov-status-in-{phase}"),
                    Animation::new(Duration::from_millis(220)),
                    |el, t| el.opacity(ease_css(t)),
                )
                .child(status),
        )
}
