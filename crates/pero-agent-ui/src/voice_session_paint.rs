//! Marks, lane paint, and shadows for the Voice Session preview.
//!
//! Sample geometry follows the demo: a bar every 90ms, 2px wide, 4.5px apart,
//! on an 84px track. A voice bar grows from the center. A thinking tick is a
//! 2px dash. The left 18% fades out, which is the canvas mask.

use std::f32::consts::TAU;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) const TRACK_W: f32 = 368.;
pub(super) const TRACK_H: f32 = 84.;

#[derive(Clone, Copy)]
pub(super) struct Bar {
    pub person: f32,
    pub agent: f32,
    pub think: bool,
    pub born: f32,
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn mix(from: u32, to: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let channel = |shift: u32| {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;
        (a + (b - a) * t).round() as u32
    };
    (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
}

pub(super) fn ease(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_css(t: f32) -> f32 {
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

pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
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
            BoxShadow::new(px(0.), px(1.), hue(0x00000008)).blur_radius(px(2.)),
            BoxShadow::new(px(0.), px(8.), hue(0x00000009)).blur_radius(px(24.)),
        ]
    }
}

pub(super) fn button_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        card_shadow(true)
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn button_shadow_hot(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000024)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xdcdcdcff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn menu_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(4.), hue(0x0000001a))
                .blur_radius(px(16.))
                .spread_radius(px(-2.)),
            BoxShadow::new(px(0.), px(2.), hue(0x0000000f))
                .blur_radius(px(4.))
                .spread_radius(px(-1.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xebebebff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(12.), hue(0x00000024))
                .blur_radius(px(32.))
                .spread_radius(px(-8.)),
            BoxShadow::new(px(0.), px(2.), hue(0x0000000d)).blur_radius(px(6.)),
        ]
    }
}

pub(super) fn glyph(paths: &[&str], size: f32, color: u32) -> AnyElement {
    let body: String = paths.iter().map(|d| format!(r#"<path d="{d}"/>"#)).collect();
    let data = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"##
    );
    svg()
        .data(data.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(hue(color))
        .into_any_element()
}

pub(super) const SETTINGS: &[&str] = &[
    "M3 7h3m0 0a2 2 0 1 0 4 0 2 2 0 0 0-4 0m4 0h11",
    "M3 17h11m0 0a2 2 0 1 0 4 0 2 2 0 0 0-4 0m4 0h3",
];
pub(super) const PAUSE: &[&str] = &[
    "M6 5.5A1.5 1.5 0 0 1 7.5 4h1A1.5 1.5 0 0 1 10 5.5v13a1.5 1.5 0 0 1-1.5 1.5h-1A1.5 1.5 0 0 1 6 18.5z",
    "M14 5.5A1.5 1.5 0 0 1 15.5 4h1A1.5 1.5 0 0 1 18 5.5v13a1.5 1.5 0 0 1-1.5 1.5h-1a1.5 1.5 0 0 1-1.5-1.5z",
];
pub(super) const PLAY: &[&str] = &[
    "M18.89 12.85c-.35 1.34-2.02 2.29-5.36 4.18-3.23 1.83-4.84 2.75-6.14 2.38a3.2 3.2 0 0 1-1.42-.83C5 17.6 5 15.74 5 12s0-5.6.97-6.58c.4-.4.89-.69 1.42-.83 1.3-.37 2.91.55 6.14 2.38 3.34 1.9 5.01 2.84 5.36 4.18.15.55.15 1.15 0 1.7z",
];
pub(super) const MIC: &[&str] = &[
    "M7 6.5a4.5 4.5 0 0 1 9 0v5a4.5 4.5 0 0 1-9 0z",
    "M11.5 19h-.42C7.57 19 4.58 16.46 4 13m7.5 6h.42c3.51 0 6.5-2.54 7.08-6m-7.5 6v3",
];
pub(super) const CLOCK: &[&str] = &["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z", "M12 7.5V12l3 2"];
pub(super) const TURNS: &[&str] = &[
    "M8 9h8M8 13h5",
    "M12 20.5c4.7 0 8.5-3.6 8.5-8s-3.8-8-8.5-8-8.5 3.6-8.5 8c0 1.6.5 3.1 1.3 4.3L4 20l3.9-.9a8.9 8.9 0 0 0 4.1 1.4z",
];
pub(super) const GAUGE: &[&str] = &[
    "M3.5 15a8.5 8.5 0 1 1 17 0",
    "M12 15l3.5-4.5",
    "M12 16a1 1 0 1 0 0-2 1 1 0 0 0 0 2z",
];
pub(super) const LINES: &[&str] = &["M4 6h16", "M4 12h11", "M4 18h7"];
pub(super) const NOISE: &[&str] = &["M3 12h2", "M7 8v8", "M11 5v14", "M15 9v6", "M19 11v2"];
pub(super) const RECORD: &[&str] = &[
    "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
    "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
];
pub(super) const COPY: &[&str] = &[
    "M9 9h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2v-9a2 2 0 0 1 2-2z",
    "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1",
];
pub(super) const DOWNLOAD: &[&str] = &[
    "M12 3v12",
    "M7 10l5 5 5-5",
    "M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2",
];
pub(super) const CHECK: &[&str] = &["M5 12.5l4.5 4.5L19 7.5"];
pub(super) const ENDPOINT: &[&str] = &[
    "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
    "M9.5 9.5h5v5h-5z",
];
pub(super) const MODEL: &[&str] = &[
    "M8 6h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z",
    "M9.5 3v3M14.5 3v3M9.5 18v3M14.5 18v3M3 9.5h3M3 14.5h3M18 9.5h3M18 14.5h3",
];
pub(super) const VOICE: &[&str] = &[
    "M4 9.5v5h3.5l4.5 4v-13l-4.5 4z",
    "M15.5 9a4 4 0 0 1 0 6",
    "M18 6.5a7.5 7.5 0 0 1 0 11",
];
pub(super) const NETWORK: &[&str] = &[
    "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
    "M3 12h18",
    "M12 3c2.4 2.6 3.6 5.6 3.6 9s-1.2 6.4-3.6 9c-2.4-2.6-3.6-5.6-3.6-9S9.6 5.6 12 3z",
];

pub(super) fn part_icon(index: usize) -> &'static [&'static str] {
    match index {
        0 => ENDPOINT,
        1 => LINES,
        2 => MODEL,
        3 => VOICE,
        _ => NETWORK,
    }
}

pub(super) fn pixels(busy: bool, clock: f32, color: u32) -> AnyElement {
    const DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
    let bits = atlas_bits();
    let mut col = div()
        .w(px(16.))
        .h(px(16.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(1.5));
    for row in 0..3 {
        let mut line = div().flex().gap(px(1.5));
        for col_i in 0..3 {
            let i = row * 3 + col_i;
            line = line.child(
                div()
                    .size(px(3.))
                    .rounded(px(0.75))
                    .bg(hue(color))
                    .opacity(pixel_op(bits[i], busy, DELAY[i], clock).max(0.001)),
            );
        }
        col = col.child(line);
    }
    col.into_any_element()
}

fn atlas_bits() -> [bool; 9] {
    let mut t: u32 = 0;
    for ch in "atlas".chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for i in 0..64u32 {
        let n = (t >> (i % 26)) & 63;
        let mut bits = [false; 9];
        let mut count = 0u32;
        for row in 0..3u32 {
            let left = (n >> (row * 2)) & 1 == 1;
            let mid = (n >> (row * 2 + 1)) & 1 == 1;
            bits[(row * 3) as usize] = left;
            bits[(row * 3 + 1) as usize] = mid;
            bits[(row * 3 + 2) as usize] = left;
            count += u32::from(left) * 2 + u32::from(mid);
        }
        if count >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

fn pixel_op(on: bool, busy: bool, delay: f32, clock: f32) -> f32 {
    if !on {
        return if busy { 0.16 } else { 0. };
    }
    if !busy || clock < delay {
        return 1.;
    }
    let phase = ((clock - delay) / 1_200.).rem_euclid(1.);
    0.6 + 0.4 * (phase * TAU).cos()
}

pub(super) fn wave_x(index: f32, head: i32, frac: f32, width: f32) -> f32 {
    width - 7. - (head as f32 - index + frac) * 4.5
}

pub(super) fn lanes(
    bars: Vec<Bar>,
    origin: i32,
    head: i32,
    frac: f32,
    now: f32,
    person: u32,
    agent: u32,
    dot: u32,
) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint_lanes(bounds, &bars, origin, head, frac, now, person, agent, dot, window);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .w(px(TRACK_W))
    .h(px(TRACK_H))
    .into_any_element()
}

fn paint_lanes(
    bounds: Bounds<Pixels>,
    bars: &[Bar],
    origin: i32,
    head: i32,
    frac: f32,
    now: f32,
    person: u32,
    agent: u32,
    dot: u32,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let width = TRACK_W;
    for (i, bar) in bars.iter().enumerate() {
        let index = origin + i as i32;
        let x = wave_x(index as f32, head, frac, width);
        if x < -4. || x > width {
            continue;
        }
        let fade = bar_fade(bar.born, now);
        let mask = ((x + 1.) / (width * 0.18)).clamp(0., 1.);
        paint_lane(ox, oy, x, 16.5, bar.person, fade, false, mask, person, dot, index, now, window);
        paint_lane(ox, oy, x, 68.5, bar.agent, fade, bar.think, mask, agent, dot, index, now, window);
    }
}

fn bar_fade(born: f32, now: f32) -> f32 {
    if born < -1e8 {
        return 1.;
    }
    let u = ((now - born) / 260.).clamp(0., 1.);
    1. - (1. - u).powi(3)
}

fn paint_lane(
    ox: f32,
    oy: f32,
    x: f32,
    cy: f32,
    level: f32,
    fade: f32,
    think: bool,
    mask: f32,
    color: u32,
    dot: u32,
    index: i32,
    now: f32,
    window: &mut Window,
) {
    let left = ox + x + 0.5;
    let mid = oy + cy;
    if think {
        let alpha = (0.2 + 0.65 * (now / 160. - index as f32 * 0.55).sin().max(0.)) * mask;
        fill_rect(left, mid - 1., 2., 2., hue(color).opacity(alpha), window);
        return;
    }
    let half = level * fade * 15.;
    if half < 1.2 {
        fill_rect(left, mid - 1., 2., 2., hue(dot).opacity(mask), window);
        return;
    }
    let alpha = (0.45 + 0.55 * level) * (0.4 + 0.6 * fade) * mask;
    fill_round(left, mid - half, 2., half * 2., 1., hue(color).opacity(alpha), window);
}

fn fill_rect(x: f32, y: f32, w: f32, h: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    path.move_to(point(px(x), px(y)));
    path.line_to(point(px(x + w), px(y)));
    path.line_to(point(px(x + w), px(y + h)));
    path.line_to(point(px(x), px(y + h)));
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn fill_round(x: f32, y: f32, w: f32, h: f32, r: f32, color: Hsla, window: &mut Window) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.);
    let k = r * 0.552_284_8;
    let mut path = PathBuilder::fill();
    let p = |x: f32, y: f32| point(px(x), px(y));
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
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
