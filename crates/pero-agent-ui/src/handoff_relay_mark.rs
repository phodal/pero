//! Marks, tool logos, control icons, and Clean / Default tokens for Handoff Relay.
//!
//! Path paint adds `bounds.origin`. Curves, including SVG arcs, go through
//! `cubic_bezier_to`. Pop is size plus opacity; there is no element scale.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) const TAIL: f32 = 20.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    Intercom,
    Linear,
    Sheets,
    Notion,
    Slack,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Glyph {
    Pause,
    Play,
    Restart,
    Close,
    Jump,
}

pub(super) struct Tokens {
    pub clean: bool,
    pub ease: fn(f32) -> f32,
    pub card: Hsla,
    pub tray: Hsla,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub hover: Hsla,
    pub rail: Hsla,
    pub link: Hsla,
    pub spark: Hsla,
    pub approved_bg: Hsla,
    pub approved_ink: Hsla,
    pub failed_bg: Hsla,
    pub failed_ink: Hsla,
    pub chip_bg: Hsla,
    pub run_bg: Hsla,
    pub run_ink: Hsla,
    pub radius: f32,
    pub tray_pad: f32,
    pub font: f32,
    pub title: f32,
    pub title_w: FontWeight,
    pub task: f32,
    pub task_lh: f32,
    pub title_gap: f32,
    pub sum: f32,
    pub sum_gap: f32,
    pub sum_w: FontWeight,
    pub head_pt: f32,
    pub head_px: f32,
    pub head_pb: f32,
    pub lane_top: f32,
    pub lane_bot: f32,
    pub tile: f32,
    pub tile_r: f32,
    pub gap: f32,
    pub name: f32,
    pub name_lh: f32,
    pub name_w: FontWeight,
    pub role: f32,
    pub role_lh: f32,
    pub row: f32,
    pub icon: f32,
    pub icon_r: f32,
    pub badge_h: f32,
    pub badge_px: f32,
    pub badge_r: f32,
    pub badge: f32,
    pub foot_h: f32,
    pub foot_pl: f32,
    pub foot_pr: f32,
    pub foot_pt: f32,
    pub foot: f32,
    pub foot_rule: bool,
    pub ctrl: f32,
    pub ctrl_r: f32,
    pub btn_h: f32,
    pub btn_pl: f32,
    pub btn_pr: f32,
    pub btn_r: f32,
    pub card_w: f32,
    pub card_pad: f32,
    pub card_r: f32,
    pub card_font: f32,
    pub card_lh: f32,
    pub card_title: f32,
    pub card_title_lh: f32,
    pub card_title_w: FontWeight,
    pub chip_h: f32,
    pub chip_px: f32,
    pub chip_r: f32,
    pub chip: f32,
    pub who: f32,
    pub who_r: f32,
    pub rule: f32,
    pub stroke: f32,
    pub hand_w: FontWeight,
    pub stat_w: FontWeight,
}

pub(super) fn tokens(clean: bool) -> Tokens {
    let ease = if clean { ease_clean } else { ease_soft };
    Tokens {
        clean, ease,
        card: hue(0xffffffff),
        tray: hue(if clean { 0xffffffff } else { 0xf0f0f0ff }),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        faint: hue(if clean { 0x00000045 } else { 0xb8b8b8ff }),
        line: hue(if clean { 0x0000000f } else { 0xecececff }),
        hover: hue(if clean { 0x0000000a } else { 0x0000000d }),
        rail: hue(if clean { 0x0000001a } else { 0xe3e3e3ff }),
        link: hue(if clean { 0x83c7feff } else { 0xa9d9ffff }),
        spark: hue(if clean { 0x0090feff } else { 0x0190feff }),
        approved_bg: hue(if clean { 0x5fc88a33 } else { 0xddf2e6ff }),
        approved_ink: hue(if clean { 0x007d2ee0 } else { 0x1e8a4fff }),
        failed_bg: hue(if clean { 0xf52b002e } else { 0xfde3dfff }),
        failed_ink: hue(if clean { 0xd72400da } else { 0xc4320aff }),
        chip_bg: hue(if clean { 0x0000000a } else { 0xf5f5f5ff }),
        run_bg: hue(if clean { 0x83c7fe42 } else { 0xe3f3ffff }),
        run_ink: hue(0x0070d6ff),
        radius: if clean { 12. } else { 16. },
        tray_pad: if clean { 0. } else { 4. },
        font: if clean { 13. } else { 14. },
        title: if clean { 13. } else { 14. },
        title_w: if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD },
        task: if clean { 12. } else { 12.5 },
        task_lh: if clean { 16. } else { 18. },
        title_gap: if clean { 2. } else { 1. },
        sum: if clean { 12. } else { 12.5 },
        sum_gap: if clean { 10. } else { 12. },
        sum_w: if clean { FontWeight::NORMAL } else { FontWeight::SEMIBOLD },
        head_pt: if clean { 14. } else { 8. },
        head_px: if clean { 16. } else { 10. },
        head_pb: if clean { 0. } else { 12. },
        lane_top: if clean { 30. } else { 28. },
        lane_bot: if clean { 26. } else { 24. },
        tile: if clean { 38. } else { 40. },
        tile_r: if clean { 9. } else { 12. },
        gap: 6.,
        name: if clean { 12. } else { 13. },
        name_lh: if clean { 16. } else { 18. },
        name_w: if clean { FontWeight::NORMAL } else { FontWeight::MEDIUM },
        role: 12.,
        role_lh: 16.,
        row: if clean { 32. } else { 34. },
        icon: if clean { 20. } else { 22. },
        icon_r: if clean { 6. } else { 7. },
        badge_h: if clean { 18. } else { 20. },
        badge_px: if clean { 6. } else { 8. },
        badge_r: if clean { 5. } else { 999. },
        badge: if clean { 11. } else { 11.5 },
        foot_h: if clean { 44. } else { 46. },
        foot_pl: if clean { 16. } else { 10. },
        foot_pr: if clean { 8. } else { 4. },
        foot_pt: if clean { 0. } else { 4. },
        foot: 13.,
        foot_rule: clean,
        ctrl: if clean { 28. } else { 32. },
        ctrl_r: if clean { 6. } else { 999. },
        btn_h: if clean { 28. } else { 32. },
        btn_pl: if clean { 6. } else { 10. },
        btn_pr: if clean { 10. } else { 14. },
        btn_r: if clean { 6. } else { 999. },
        card_w: if clean { 264. } else { 276. },
        card_pad: if clean { 10. } else { 12. },
        card_r: if clean { 8. } else { 14. },
        card_font: if clean { 12. } else { 12.5 },
        card_lh: if clean { 16. } else { 18. },
        card_title: if clean { 13. } else { 14. },
        card_title_lh: if clean { 18. } else { 20. },
        card_title_w: if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD },
        chip_h: if clean { 18. } else { 20. },
        chip_px: if clean { 6. } else { 8. },
        chip_r: if clean { 5. } else { 999. },
        chip: if clean { 11. } else { 11.5 },
        who: if clean { 32. } else { 34. },
        who_r: if clean { 8. } else { 10. },
        rule: if clean { 0.5 } else { 1. },
        stroke: if clean { 1.5 } else { 2. },
        hand_w: if clean { FontWeight::NORMAL } else { FontWeight::MEDIUM },
        stat_w: if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD },
    }
}


pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let a = Rgba::from(a);
    let b = Rgba::from(b);
    Hsla::from(Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    })
}

pub(super) fn ease_clean(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn ease_soft(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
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

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn format_time(ms: f32) -> String {
    let t = ms.max(0.) / 1000.;
    if t < 60. {
        return format!("{t:.1}s");
    }
    let mins = (t / 60.).floor() as u32;
    if mins < 60 {
        format!("{mins}m {:02}s", (t % 60.).floor() as u32)
    } else {
        format!("{}h {:02}m", mins / 60, mins % 60)
    }
}

pub(super) fn format_cost(amount: f32) -> String {
    if amount == 0. {
        "$0.00".into()
    } else if amount < 0.01 {
        "<$0.01".into()
    } else if amount < 1000. {
        format!("${amount:.2}")
    } else {
        format!("${}", amount.round() as i64)
    }
}

pub(super) fn agent_color(index: usize) -> Hsla {
    const COLORS: [u32; 4] = [0x0060e2c7, 0xa651f0ff, 0xf28a2eff, 0x5fc88aff];
    hue(COLORS[index % COLORS.len()])
}

pub(super) fn edge(clean: bool) -> Vec<BoxShadow> {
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
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn pop(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(12.), hue(0x0000002e))
                .blur_radius(px(28.))
                .spread_radius(px(-10.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(16.), hue(0x00000038))
                .blur_radius(px(36.))
                .spread_radius(px(-12.)),
        ]
    }
}

pub(super) fn tile_shadow(clean: bool, open: bool) -> Vec<BoxShadow> {
    let mut shadows = edge(clean);
    if open {
        let (y, blur, spread, color) = if clean {
            (4., 12., -4., 0x00000029)
        } else {
            (6., 14., -6., 0x00000033)
        };
        shadows.push(
            BoxShadow::new(px(0.), px(y), hue(color))
                .blur_radius(px(blur))
                .spread_radius(px(spread)),
        );
    }
    shadows
}

const DELAYS: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

pub(super) fn pixel_bits(id: &str) -> [bool; 9] {
    let mut hash = 0u32;
    for byte in id.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
    }
    for attempt in 0..64 {
        let n = (hash >> (attempt % 26)) & 63;
        let mut bits = [false; 9];
        let mut idx = 0;
        for i in 0..3 {
            let a = (n >> (i * 2)) & 1 == 1;
            let b = (n >> (i * 2 + 1)) & 1 == 1;
            for on in [a, b, a] {
                if idx < 9 {
                    bits[idx] = on;
                    idx += 1;
                }
            }
        }
        if bits.iter().filter(|on| **on).count() >= 5 {
            return bits;
        }
        hash = hash.wrapping_mul(1103515245).wrapping_add(12345);
    }
    [true, false, true, false, true, false, true, false, true]
}

pub(super) fn mark(id: &str, color: Hsla, busy: bool, small: bool, site: &str) -> AnyElement {
    let bits = pixel_bits(id);
    let (box_px, cell, gap, radius) = if small {
        (12., 2.5, 1., 0.75)
    } else {
        (16., 3., 1.5, 0.75)
    };
    let origin = (box_px - (cell * 3. + gap * 2.)) * 0.5;
    let mut grid = div().relative().flex_shrink_0().size(px(box_px));
    for i in 0..9 {
        if !bits[i] {
            continue;
        }
        let x = origin + (i % 3) as f32 * (cell + gap);
        let y = origin + (i / 3) as f32 * (cell + gap);
        let dot = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(cell))
            .rounded(px(radius))
            .bg(color);
        let dot = if busy {
            let delay = DELAYS[i];
            dot.with_animation(
                format!("hr-px-{site}-{i}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| {
                    let phase = (t + delay / 1200.).rem_euclid(1.);
                    let (u, down) = if phase < 0.5 {
                        (ease_io(phase / 0.5), true)
                    } else {
                        (ease_io((phase - 0.5) / 0.5), false)
                    };
                    el.opacity(if down { 1. - 0.8 * u } else { 0.2 + 0.8 * u })
                },
            )
            .into_any_element()
        } else {
            dot.into_any_element()
        };
        grid = grid.child(dot);
    }
    grid.into_any_element()
}

pub(super) fn logo(kind: Logo, side: f32, ink: Hsla) -> AnyElement {
    div().size(px(side)).flex_shrink_0().child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| paint_logo(kind, ink, bounds, window),
        )
        .size_full(),
    )
    .into_any_element()
}

pub(super) fn glyph(kind: Glyph, side: f32, color: Hsla) -> AnyElement {
    div().size(px(side)).flex_shrink_0().child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| paint_glyph(kind, color, bounds, window),
        )
        .size_full(),
    )
    .into_any_element()
}

fn paint_logo(kind: Logo, ink: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    match kind {
        Logo::Intercom => {
            fill_bounds(bounds, hue(0x1f8dedff), window);
            fill_rect(bounds, VB_INTERCOM, 2.2, 2.2, 19.6, 19.6, hue(0xffffffff), window);
            paint_d(bounds, VB_INTERCOM, INTERCOM, hue(0x1f8dedff), None, 0., 0., window);
        }
        Logo::Linear => paint_d(bounds, VB_24, LINEAR, hue(0x5e6ad2ff), None, 0., 0., window),
        Logo::Sheets => paint_d(bounds, VB_24, SHEETS, hue(0x1fa463ff), None, 0., 0., window),
        Logo::Notion => paint_d(bounds, VB_24, NOTION, ink, None, 0., 0., window),
        Logo::Slack => {
            for (color, dx, dy, d) in SLACK {
                paint_d(bounds, VB_SLACK, d, hue(color), None, dx, dy, window);
            }
        }
    }
}

fn paint_glyph(kind: Glyph, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let side = bounds.size.width.as_f32().max(1.);
    let stroke = Some(1.8 * side / 24.);
    match kind {
        Glyph::Pause => paint_d(bounds, VB_24, PAUSE, color, None, 0., 0., window),
        Glyph::Play => paint_d(bounds, VB_24, PLAY, color, None, 0., 0., window),
        Glyph::Restart => paint_d(bounds, VB_24, RESTART, color, stroke, 0., 0., window),
        Glyph::Close => paint_d(bounds, VB_24, CLOSE, color, stroke, 0., 0., window),
        Glyph::Jump => paint_d(bounds, VB_24, JUMP, color, stroke, 0., 0., window),
    }
}

struct Vb {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

const VB_24: Vb = Vb { x: 0., y: 0., w: 24., h: 24. };
const VB_INTERCOM: Vb = Vb { x: -6.35, y: -6.35, w: 36.7, h: 36.7 };
const VB_SLACK: Vb = Vb { x: 0., y: 0., w: 49.883, h: 49.877 };

fn fill_bounds(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let mut path = PathBuilder::fill();
    path.move_to(point(px(ox), px(oy)));
    path.line_to(point(px(ox + w), px(oy)));
    path.line_to(point(px(ox + w), px(oy + h)));
    path.line_to(point(px(ox), px(oy + h)));
    path.close();
    paint(path, color, window);
}

fn fill_rect(
    bounds: Bounds<Pixels>,
    vb: Vb,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Hsla,
    window: &mut Window,
) {
    let at = mapper(bounds, vb, 0., 0.);
    let mut path = PathBuilder::fill();
    path.move_to(at(x, y));
    path.line_to(at(x + w, y));
    path.line_to(at(x + w, y + h));
    path.line_to(at(x, y + h));
    path.close();
    paint(path, color, window);
}

fn paint_d(
    bounds: Bounds<Pixels>,
    vb: Vb,
    d: &str,
    color: Hsla,
    stroke: Option<f32>,
    dx: f32,
    dy: f32,
    window: &mut Window,
) {
    let at = mapper(bounds, vb, dx, dy);
    let mut path = if let Some(width) = stroke {
        pen(width)
    } else {
        PathBuilder::fill()
    };
    trace(&mut path, d, &at);
    paint(path, color, window);
}

fn mapper(
    bounds: Bounds<Pixels>,
    vb: Vb,
    dx: f32,
    dy: f32,
) -> impl Fn(f32, f32) -> Point<Pixels> {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let bw = bounds.size.width.as_f32().max(1.);
    let bh = bounds.size.height.as_f32().max(1.);
    let s = (bw / vb.w).min(bh / vb.h);
    let ox = ox + (bw - vb.w * s) * 0.5 - vb.x * s;
    let oy = oy + (bh - vb.h * s) * 0.5 - vb.y * s;
    move |x, y| point(px(ox + (x + dx) * s), px(oy + (y + dy) * s))
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.6)));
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

fn trace(path: &mut PathBuilder, d: &str, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = 0u8;
    let mut need = true;
    let mut cx = 0f32;
    let mut cy = 0f32;
    let mut sx = 0f32;
    let mut sy = 0f32;
    let mut lx = 0f32;
    let mut ly = 0f32;
    let mut qx = 0f32;
    let mut qy = 0f32;
    let mut cubic = false;
    let mut quad = false;
    let mut started = false;
    loop {
        skip(b, &mut i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
            need = false;
        } else if need {
            break;
        }
        match cmd {
            b'M' | b'm' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else { break };
                if cmd == b'm' && started {
                    x += cx;
                    y += cy;
                }
                started = true;
                path.move_to(at(x, y));
                cx = x;
                cy = y;
                sx = x;
                sy = y;
                lx = x;
                ly = y;
                cubic = false;
                quad = false;
                cmd = if cmd == b'm' { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else { break };
                if cmd == b'l' {
                    x += cx;
                    y += cy;
                }
                path.line_to(at(x, y));
                cx = x;
                cy = y;
                lx = x;
                ly = y;
                cubic = false;
                quad = false;
            }
            b'H' | b'h' => {
                let Some(mut x) = num(b, &mut i) else { break };
                if cmd == b'h' {
                    x += cx;
                }
                path.line_to(at(x, cy));
                cx = x;
                lx = x;
                ly = cy;
                cubic = false;
                quad = false;
            }
            b'V' | b'v' => {
                let Some(mut y) = num(b, &mut i) else { break };
                if cmd == b'v' {
                    y += cy;
                }
                path.line_to(at(cx, y));
                cy = y;
                lx = cx;
                ly = y;
                cubic = false;
                quad = false;
            }
            b'C' | b'c' => {
                let Some((mut x1, mut y1, mut x2, mut y2, mut x, mut y)) = read6(b, &mut i) else {
                    break;
                };
                if cmd == b'c' {
                    x1 += cx;
                    y1 += cy;
                    x2 += cx;
                    y2 += cy;
                    x += cx;
                    y += cy;
                }
                path.cubic_bezier_to(at(x, y), at(x1, y1), at(x2, y2));
                lx = x2;
                ly = y2;
                cx = x;
                cy = y;
                cubic = true;
                quad = false;
            }
            b'S' | b's' => {
                let Some((mut x2, mut y2, mut x, mut y)) = read4(b, &mut i) else { break };
                let (x1, y1) = if cubic { (2. * cx - lx, 2. * cy - ly) } else { (cx, cy) };
                if cmd == b's' {
                    x2 += cx;
                    y2 += cy;
                    x += cx;
                    y += cy;
                }
                path.cubic_bezier_to(at(x, y), at(x1, y1), at(x2, y2));
                lx = x2;
                ly = y2;
                cx = x;
                cy = y;
                cubic = true;
                quad = false;
            }
            b'Q' | b'q' => {
                let Some((mut x1, mut y1, mut x, mut y)) = read4(b, &mut i) else { break };
                if cmd == b'q' {
                    x1 += cx;
                    y1 += cy;
                    x += cx;
                    y += cy;
                }
                quad_to(path, at, cx, cy, x1, y1, x, y);
                qx = x1;
                qy = y1;
                cx = x;
                cy = y;
                quad = true;
                cubic = false;
            }
            b'T' | b't' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else { break };
                if cmd == b't' {
                    x += cx;
                    y += cy;
                }
                let (x1, y1) = if quad { (2. * cx - qx, 2. * cy - qy) } else { (cx, cy) };
                quad_to(path, at, cx, cy, x1, y1, x, y);
                qx = x1;
                qy = y1;
                cx = x;
                cy = y;
                quad = true;
                cubic = false;
            }
            b'A' | b'a' => {
                let Some(rx) = num(b, &mut i) else { break };
                let Some(ry) = num(b, &mut i) else { break };
                let Some(rot) = num(b, &mut i) else { break };
                let Some(large) = num(b, &mut i) else { break };
                let Some(sweep) = num(b, &mut i) else { break };
                let Some(mut x) = num(b, &mut i) else { break };
                let Some(mut y) = num(b, &mut i) else { break };
                if cmd == b'a' {
                    x += cx;
                    y += cy;
                }
                arc_cubic(path, at, cx, cy, rx, ry, rot, large >= 0.5, sweep >= 0.5, x, y);
                cx = x;
                cy = y;
                lx = x;
                ly = y;
                cubic = false;
                quad = false;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx;
                cy = sy;
                lx = cx;
                ly = cy;
                cubic = false;
                quad = false;
                need = true;
            }
            _ => break,
        }
    }
}

fn quad_to(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x0: f32,
    y0: f32,
    qx: f32,
    qy: f32,
    x: f32,
    y: f32,
) {
    let c1x = x0 + (qx - x0) * (2. / 3.);
    let c1y = y0 + (qy - y0) * (2. / 3.);
    let c2x = x + (qx - x) * (2. / 3.);
    let c2y = y + (qy - y) * (2. / 3.);
    path.cubic_bezier_to(at(x, y), at(c1x, c1y), at(c2x, c2y));
}

fn arc_cubic(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x1: f32,
    y1: f32,
    mut rx: f32,
    mut ry: f32,
    phi_deg: f32,
    large: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) {
    if (x1 - x2).abs() < 1e-5 && (y1 - y2).abs() < 1e-5 {
        return;
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-5 || ry < 1e-5 {
        path.line_to(at(x2, y2));
        return;
    }
    let phi = phi_deg.to_radians();
    let (sp, cp) = (phi.sin(), phi.cos());
    let (dx, dy) = ((x1 - x2) / 2., (y1 - y2) / 2.);
    let x1p = cp * dx + sp * dy;
    let y1p = -sp * dx + cp * dy;
    let lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lam > 1. {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }
    let (rx2, ry2) = (rx * rx, ry * ry);
    let num = (rx2 * ry2 - rx2 * y1p * y1p - ry2 * x1p * x1p).max(0.);
    let den = (rx2 * y1p * y1p + ry2 * x1p * x1p).max(1e-12);
    let coef = (if large == sweep { -1. } else { 1. }) * (num / den).sqrt();
    let cxp = coef * rx * y1p / ry;
    let cyp = coef * -ry * x1p / rx;
    let cx = cp * cxp - sp * cyp + (x1 + x2) / 2.;
    let cy = sp * cxp + cp * cyp + (y1 + y2) / 2.;
    let theta1 = ang(1., 0., (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut dtheta = ang((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry);
    if !sweep && dtheta > 0. {
        dtheta -= TAU;
    }
    if sweep && dtheta < 0. {
        dtheta += TAU;
    }
    if dtheta.abs() < 1e-4 {
        path.line_to(at(x2, y2));
        return;
    }
    let segs = (dtheta.abs() / std::f32::consts::FRAC_PI_2).ceil().clamp(1., 8.) as i32;
    let dt = dtheta / segs as f32;
    let mut t0 = theta1;
    for _ in 0..segs {
        let t1 = t0 + dt;
        let k = (4. / 3.) * (dt / 4.).tan();
        let (c0, s0) = (t0.cos(), t0.sin());
        let (c1, s1) = (t1.cos(), t1.sin());
        let map = |x: f32, y: f32| {
            let (x, y) = (x * rx, y * ry);
            at(cx + cp * x - sp * y, cy + sp * x + cp * y)
        };
        path.cubic_bezier_to(
            map(c1, s1),
            map(c0 - k * s0, s0 + k * c0),
            map(c1 + k * s1, s1 - k * c1),
        );
        t0 = t1;
    }
    path.line_to(at(x2, y2));
}

fn ang(ux: f32, uy: f32, vx: f32, vy: f32) -> f32 {
    let ul = (ux * ux + uy * uy).sqrt();
    let vl = (vx * vx + vy * vy).sqrt();
    if ul < 1e-6 || vl < 1e-6 {
        return 0.;
    }
    let dot = ((ux * vx + uy * vy) / (ul * vl)).clamp(-1., 1.);
    let mut a = dot.acos();
    if ux * vy - uy * vx < 0. {
        a = -a;
    }
    a
}

fn skip(b: &[u8], i: &mut usize) {
    while *i < b.len() && (b[*i].is_ascii_whitespace() || b[*i] == b',') {
        *i += 1;
    }
}

fn read2(b: &[u8], i: &mut usize) -> Option<(f32, f32)> {
    Some((num(b, i)?, num(b, i)?))
}

fn read4(b: &[u8], i: &mut usize) -> Option<(f32, f32, f32, f32)> {
    Some((num(b, i)?, num(b, i)?, num(b, i)?, num(b, i)?))
}

fn read6(b: &[u8], i: &mut usize) -> Option<(f32, f32, f32, f32, f32, f32)> {
    Some((num(b, i)?, num(b, i)?, num(b, i)?, num(b, i)?, num(b, i)?, num(b, i)?))
}

fn num(b: &[u8], i: &mut usize) -> Option<f32> {
    skip(b, i);
    if *i >= b.len() || b[*i].is_ascii_alphabetic() {
        return None;
    }
    let start = *i;
    if b[*i] == b'+' || b[*i] == b'-' {
        *i += 1;
    }
    let mut saw = false;
    let mut dot = false;
    while *i < b.len() {
        let c = b[*i];
        if c.is_ascii_digit() {
            saw = true;
            *i += 1;
        } else if c == b'.' && !dot {
            dot = true;
            *i += 1;
        } else {
            break;
        }
    }
    if !saw {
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
    std::str::from_utf8(&b[start..*i]).ok()?.parse().ok()
}

const PAUSE: &str = "M4 7C4 5.58579 4 4.87868 4.43934 4.43934C4.87868 4 5.58579 4 7 4C8.41421 4 9.12132 4 9.56066 4.43934C10 4.87868 10 5.58579 10 7V17C10 18.4142 10 19.1213 9.56066 19.5607C9.12132 20 8.41421 20 7 20C5.58579 20 4.87868 20 4.43934 19.5607C4 19.1213 4 18.4142 4 17V7Z M14 7C14 5.58579 14 4.87868 14.4393 4.43934C14.8787 4 15.5858 4 17 4C18.4142 4 19.1213 4 19.5607 4.43934C20 4.87868 20 5.58579 20 7V17C20 18.4142 20 19.1213 19.5607 19.5607C19.1213 20 18.4142 20 17 20C15.5858 20 14.8787 20 14.4393 19.5607C14 19.1213 14 18.4142 14 17V7Z";
const PLAY: &str = "M18.8906 12.846C18.5371 14.189 16.8667 15.138 13.5257 17.0361C10.296 18.8709 8.6812 19.7884 7.37983 19.4196C6.8418 19.2671 6.35159 18.9776 5.95624 18.5787C5 17.6139 5 15.7426 5 12C5 8.2574 5 6.3861 5.95624 5.42132C6.35159 5.02245 6.8418 4.73288 7.37983 4.58042C8.6812 4.21165 10.296 5.12907 13.5257 6.96393C16.8667 8.86197 18.5371 9.811 18.8906 11.154C19.0365 11.7084 19.0365 12.2916 18.8906 12.846Z";
const RESTART: &str = "M3.99984 2V5.13219C3.99984 5.42605 4.36724 5.55908 4.55534 5.33333C6.38644 3.2875 9.04734 2 12.0091 2C17.532 2 22.0091 6.47715 22.0091 12C22.0091 17.5228 17.532 22 12.0091 22C6.48624 22 2.00909 17.5228 2.00909 12";
const CLOSE: &str = "M18 6L6 18M6 6L18 18";
const JUMP: &str = "M20 12L4 12M20 12L15 17M20 12L15 7";
const LINEAR: &str = "M2.886 4.18A11.982 11.982 0 0 1 11.99 0C18.624 0 24 5.376 24 12.009c0 3.64-1.62 6.903-4.18 9.105L2.887 4.18ZM1.817 5.626l16.556 16.556c-.524.33-1.075.62-1.65.866L.951 7.277c.247-.575.537-1.126.866-1.65ZM.322 9.163l14.515 14.515c-.71.172-1.443.282-2.195.322L0 11.358a12 12 0 0 1 .322-2.195Zm-.17 4.862 9.823 9.824a12.02 12.02 0 0 1-9.824-9.824Z";
const SHEETS: &str = "M12.01 1.485c-2.082 0-3.754.02-3.743.047.01.02 1.708 3.001 3.774 6.62l3.76 6.574h3.76c2.081 0 3.753-.02 3.742-.047-.005-.02-1.708-3.001-3.775-6.62l-3.76-6.574zm-4.76 1.73a789.828 789.861 0 0 0-3.63 6.319L0 15.868l1.89 3.298 1.885 3.297 3.62-6.335 3.618-6.33-1.88-3.287C8.1 4.704 7.255 3.22 7.25 3.214zm2.259 12.653-.203.348c-.114.198-.96 1.672-1.88 3.287a423.93 423.948 0 0 1-1.698 2.97c-.01.026 3.24.042 7.222.042h7.244l1.796-3.157c.992-1.734 1.85-3.23 1.906-3.323l.104-.167h-7.249z";
const NOTION: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";
const INTERCOM: &str = "M21 0H3C1.343 0 0 1.343 0 3v18c0 1.658 1.343 3 3 3h18c1.658 0 3-1.342 3-3V3c0-1.657-1.342-3-3-3zm-5.801 4.399c0-.44.36-.8.802-.8.44 0 .8.36.8.8v10.688c0 .442-.36.801-.8.801-.443 0-.802-.359-.802-.801V4.399zM11.2 3.994c0-.44.357-.799.8-.799s.8.359.8.799v11.602c0 .44-.357.8-.8.8s-.8-.36-.8-.8V3.994zm-4 .405c0-.44.359-.8.799-.8.443 0 .802.36.802.8v10.688c0 .442-.36.801-.802.801-.44 0-.799-.359-.799-.801V4.399zM3.199 6c0-.442.36-.8.802-.8.44 0 .799.358.799.8v7.195c0 .441-.359.8-.799.8-.443 0-.802-.36-.802-.8V6zM20.52 18.202c-.123.105-3.086 2.593-8.52 2.593-5.433 0-8.397-2.486-8.521-2.593-.335-.288-.375-.792-.086-1.128.285-.334.79-.375 1.125-.09.047.041 2.693 2.211 7.481 2.211 4.848 0 7.456-2.186 7.479-2.207.334-.289.839-.25 1.128.086.289.336.25.84-.086 1.128zm.281-5.007c0 .441-.36.8-.801.8-.441 0-.801-.36-.801-.8V6c0-.442.361-.8.801-.8.441 0 .801.357.801.8v7.195z";

const SLACK: [(u32, f32, f32, &str); 8] = [
    (0x36c5f0ff, 0., 0., "M18.3549 10.4784C15.4713 10.4784 13.1157 8.12279 13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V10.4784H18.3549Z"),
    (0x36c5f0ff, 0., 0., "M18.3575 13.12C21.2411 13.12 23.5967 15.4756 23.5967 18.3592C23.5967 21.2428 21.2411 23.5984 18.3575 23.5984H5.2392C2.35561 23.5984 0 21.2428 0 18.3592C0 15.4756 2.35561 13.12 5.2392 13.12H18.3575Z"),
    (0x2eb67dff, 26.28, 0., "M13.1244 18.3592C13.1244 15.4756 15.48 13.12 18.3636 13.12C21.2472 13.12 23.6028 15.4756 23.6028 18.3592C23.6028 21.2428 21.2472 23.5984 18.3636 23.5984H13.1244V18.3592Z"),
    (0x2eb67dff, 26.28, 0., "M10.4785 18.3575C10.4785 21.2411 8.12286 23.5967 5.23927 23.5967C2.35568 23.5967 7.4362e-05 21.2411 7.4362e-05 18.3575V5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0C8.12286 0 10.4785 2.35561 10.4785 5.2392V18.3575Z"),
    (0xe01e5aff, 0., 26.28, "M10.4784 5.2392C10.4784 8.12279 8.12279 10.4784 5.2392 10.4784C2.35561 10.4784 0 8.12279 0 5.2392C0 2.35561 2.35561 0 5.2392 0H10.4784V5.2392Z"),
    (0xe01e5aff, 0., 26.28, "M13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V18.3575C23.5941 21.2411 21.2385 23.5967 18.3549 23.5967C15.4713 23.5967 13.1157 21.2411 13.1157 18.3575V5.2392Z"),
    (0xecb22eff, 26.28, 26.28, "M5.23927 13.1157C8.12286 13.1157 10.4785 15.4713 10.4785 18.3549C10.4785 21.2385 8.12286 23.5941 5.23927 23.5941C2.35568 23.5941 7.4362e-05 21.2385 7.4362e-05 18.3549V13.1157H5.23927Z"),
    (0xecb22eff, 26.28, 26.28, "M5.23927 10.4784C2.35568 10.4784 7.4362e-05 8.12279 7.4362e-05 5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0H18.3576C21.2412 0 23.5968 2.35561 23.5968 5.2392C23.5968 8.12279 21.2412 10.4784 18.3576 10.4784H5.23927Z"),
];
