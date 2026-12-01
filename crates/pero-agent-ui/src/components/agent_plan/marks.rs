//! Vector marks for Agent Plan. Strokes are viewBox units on a 16px icon;
//! paint adds the canvas origin, and curves go through cubic_bezier_to.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(crate) fn ease_out(t: f32) -> f32 {
    bez(t, 0.22, 1.0, 0.36, 1.0)
}

pub(crate) fn ease_css(t: f32) -> f32 {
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

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla, inset: bool) -> BoxShadow {
    let shadow = BoxShadow::new(px(x), px(y), color)
        .blur_radius(px(blur))
        .spread_radius(px(spread));
    if inset {
        shadow.inset()
    } else {
        shadow
    }
}

pub(crate) fn reveal_at(clock: f32, at: f32) -> f32 {
    if at < 0.0 {
        return 1.0;
    }
    let t = ((clock - at) / 420.0).clamp(0.0, 1.0);
    let delay = 80.0 / 420.0;
    if t <= delay {
        0.0
    } else {
        ease_out((t - delay) / (1.0 - delay))
    }
}

pub(super) fn pop(id: String, size: f32, mark: AnyElement) -> AnyElement {
    div()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .child(div().relative().child(mark).with_animation(
            id,
            Animation::new(Duration::from_millis(360)).with_easing(ease_out),
            move |el, t| {
                let s = 0.5 + 0.5 * t;
                el.opacity(t).size(px(size * s))
            },
        ))
        .into_any_element()
}

pub(super) fn rise(
    id: String,
    ms: u64,
    dy: f32,
    ease: fn(f32) -> f32,
    child: AnyElement,
) -> AnyElement {
    div()
        .relative()
        .w_full()
        .child(child)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(ms)).with_easing(ease),
            move |el, t| el.opacity(t).top(px((1.0 - t) * dy)),
        )
        .into_any_element()
}

#[derive(Clone, Copy)]
pub(super) enum Mark {
    List,
    Clock,
    Grip,
    Plus,
    Play,
    Retry,
    Minus,
    Check([(f32, f32); 3]),
    Cross,
    Bang(f32, f32, f32),
    Seal {
        r: f32,
        filled: bool,
        check: [(f32, f32); 3],
    },
    SealBang {
        r: f32,
        filled: bool,
        y0: f32,
        y1: f32,
        dot: f32,
    },
}

pub(super) const CHECK: [(f32, f32); 3] = [(4.2, 8.4), (6.8, 11.0), (11.8, 5.4)];
pub(super) const CHECK_CLEAN: [(f32, f32); 3] = [(5.2, 8.2), (7.1, 10.0), (10.8, 6.0)];
pub(super) const CHECK_DEFAULT: [(f32, f32); 3] = [(5.4, 8.2), (7.2, 10.0), (10.6, 6.2)];

pub(super) fn glyph(mark: Mark, stroke: f32, color: Hsla, ink: Hsla, reveal: f32) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| {
                    paint_mark(mark, stroke, color, ink, reveal, bounds, window)
                },
            )
            .w_full()
            .h_full(),
        )
        .into_any_element()
}

pub(super) fn spinner(key: &str, stroke: f32, color: Hsla) -> AnyElement {
    let mut icon = div().absolute().inset_0();
    for i in 0..8 {
        let color = color;
        icon = icon.child(
            div()
                .absolute()
                .inset_0()
                .child(ray(i, stroke, color))
                .with_animation(
                    format!("ap-ray-{key}-{i}"),
                    Animation::new(Duration::from_millis(800)).repeat(),
                    move |el, t| el.opacity(ray_alpha(i, t)),
                ),
        );
    }
    icon.into_any_element()
}

fn ray_alpha(i: usize, t: f32) -> f32 {
    let phase = (t + (8 - i) as f32 * 0.125) % 1.0;
    1.0 - phase * 0.82
}

fn ray(i: usize, stroke: f32, color: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| {
                    let (ox, oy, s) = fit(bounds);
                    let a = (i as f32) * 45.0 * PI / 180.0;
                    let rot = |x: f32, y: f32| {
                        let (dx, dy) = (x - 8.0, y - 8.0);
                        (
                            8.0 + dx * a.cos() - dy * a.sin(),
                            8.0 + dx * a.sin() + dy * a.cos(),
                        )
                    };
                    let (x0, y0) = rot(8.0, 1.75);
                    let (x1, y1) = rot(8.0, 4.75);
                    let mut path = pen(stroke * s);
                    path.move_to(at(ox, oy, s, x0, y0));
                    path.line_to(at(ox, oy, s, x1, y1));
                    paint(path, color, window);
                },
            )
            .w_full()
            .h_full(),
        )
        .into_any_element()
}

fn paint_mark(
    mark: Mark,
    stroke: f32,
    color: Hsla,
    ink: Hsla,
    reveal: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let (ox, oy, s) = fit(bounds);
    let p = |x: f32, y: f32| at(ox, oy, s, x, y);
    match mark {
        Mark::List => {
            for (y, r) in [(4.5, 0.6), (8.0, 0.6), (11.5, 0.6)] {
                disc(window, ox, oy, s, 3.25, y, r, color);
                let mut path = pen(stroke * s);
                path.move_to(p(6.5, y));
                path.line_to(p(13.5, y));
                paint(path, color, window);
            }
        }
        Mark::Clock => {
            ring(window, ox, oy, s, 8.0, 8.0, 6.0, stroke, color);
            let mut path = pen(stroke * s);
            path.move_to(p(8.0, 5.0));
            path.line_to(p(8.0, 8.2));
            path.line_to(p(10.0, 9.5));
            paint(path, color, window);
        }
        Mark::Grip => {
            for (x, y) in [
                (6.0, 4.0),
                (10.0, 4.0),
                (6.0, 8.0),
                (10.0, 8.0),
                (6.0, 12.0),
                (10.0, 12.0),
            ] {
                disc(window, ox, oy, s, x, y, 1.1, color);
            }
        }
        Mark::Plus => {
            let mut path = pen(stroke * s);
            path.move_to(p(8.0, 4.5));
            path.line_to(p(8.0, 11.5));
            path.move_to(p(4.5, 8.0));
            path.line_to(p(11.5, 8.0));
            paint(path, color, window);
        }
        Mark::Play => {
            let mut path = PathBuilder::fill();
            path.move_to(p(5.5, 3.8));
            path.line_to(p(5.5, 12.2));
            path.line_to(p(12.0, 8.0));
            path.close();
            paint(path, color, window);
        }
        Mark::Retry => {
            let mut path = pen(stroke * s);
            path.move_to(p(13.0, 8.0));
            ellip(&mut path, &p, 13.0, 8.0, 5.0, 5.0, true, true, 11.4, 4.3);
            paint(path, color, window);
            let mut head = pen(stroke * s);
            head.move_to(p(13.0, 3.0));
            head.line_to(p(13.0, 5.6));
            head.line_to(p(10.4, 5.6));
            paint(head, color, window);
        }
        Mark::Minus => {
            let mut path = pen(stroke * s);
            path.move_to(p(5.0, 8.0));
            path.line_to(p(11.0, 8.0));
            paint(path, color, window);
        }
        Mark::Cross => {
            let mut path = pen(stroke * s);
            path.move_to(p(4.5, 4.5));
            path.line_to(p(11.5, 11.5));
            path.move_to(p(11.5, 4.5));
            path.line_to(p(4.5, 11.5));
            paint(path, color, window);
        }
        Mark::Check(pts) => stroke_poly(window, &p, stroke * s, color, &pts, reveal),
        Mark::Bang(y0, y1, dot) => bang(window, ox, oy, s, stroke, color, y0, y1, dot),
        Mark::Seal { r, filled, check } => {
            if filled {
                disc(window, ox, oy, s, 8.0, 8.0, r, color);
            } else {
                ring(window, ox, oy, s, 8.0, 8.0, r, stroke, color);
            }
            stroke_poly(window, &p, stroke * s, ink, &check, reveal);
        }
        Mark::SealBang {
            r,
            filled,
            y0,
            y1,
            dot,
        } => {
            if filled {
                disc(window, ox, oy, s, 8.0, 8.0, r, color);
            } else {
                ring(window, ox, oy, s, 8.0, 8.0, r, stroke, color);
            }
            bang(window, ox, oy, s, stroke, ink, y0, y1, dot);
        }
    }
}

fn bang(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    stroke: f32,
    color: Hsla,
    y0: f32,
    y1: f32,
    dot: f32,
) {
    let mut path = pen(stroke * s);
    path.move_to(at(ox, oy, s, 8.0, y0));
    path.line_to(at(ox, oy, s, 8.0, y1));
    paint(path, color, window);
    disc(window, ox, oy, s, 8.0, dot, stroke * 0.5, color);
}

fn stroke_poly(
    window: &mut Window,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
    width: f32,
    color: Hsla,
    pts: &[(f32, f32)],
    reveal: f32,
) {
    if pts.len() < 2 || reveal <= 0.001 {
        return;
    }
    let mut lens = vec![0.0];
    for pair in pts.windows(2) {
        let d = ((pair[1].0 - pair[0].0).powi(2) + (pair[1].1 - pair[0].1).powi(2)).sqrt();
        lens.push(lens.last().copied().unwrap_or(0.0) + d);
    }
    let goal = lens.last().copied().unwrap_or(0.0) * reveal.min(1.0);
    let mut path = pen(width);
    path.move_to(p(pts[0].0, pts[0].1));
    for i in 1..pts.len() {
        if lens[i] <= goal + 0.01 {
            path.line_to(p(pts[i].0, pts[i].1));
            continue;
        }
        let span = (lens[i] - lens[i - 1]).max(0.001);
        let u = ((goal - lens[i - 1]) / span).clamp(0.0, 1.0);
        let x = pts[i - 1].0 + (pts[i].0 - pts[i - 1].0) * u;
        let y = pts[i - 1].1 + (pts[i].1 - pts[i - 1].1) * u;
        path.line_to(p(x, y));
        break;
    }
    paint(path, color, window);
}

fn ellip(
    path: &mut PathBuilder,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
    x1: f32,
    y1: f32,
    mut rx: f32,
    mut ry: f32,
    large: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) {
    let (x1p, y1p) = ((x1 - x2) / 2.0, (y1 - y2) / 2.0);
    let lam = x1p * x1p / (rx * rx) + y1p * y1p / (ry * ry);
    if lam > 1.0 {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }
    let sign = if large == sweep { -1.0 } else { 1.0 };
    let num = (rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p).max(0.0);
    let den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    let root = if den == 0.0 { 0.0 } else { (num / den).sqrt() };
    let (cxp, cyp) = (sign * root * rx * y1p / ry, sign * root * -ry * x1p / rx);
    let (cx, cy) = (cxp + (x1 + x2) / 2.0, cyp + (y1 + y2) / 2.0);
    let theta = ang(1.0, 0.0, (x1 - cx) / rx, (y1 - cy) / ry);
    let mut delta = ang(
        (x1 - cx) / rx,
        (y1 - cy) / ry,
        (x2 - cx) / rx,
        (y2 - cy) / ry,
    );
    if !sweep && delta > 0.0 {
        delta -= TAU;
    }
    if sweep && delta < 0.0 {
        delta += TAU;
    }
    let steps = ((delta.abs() / (PI / 2.0)).ceil() as i32).max(1);
    let da = delta / steps as f32;
    for i in 0..steps {
        let a = theta + da * i as f32;
        let b = a + da;
        let k = (4.0 / 3.0) * (da / 4.0).tan();
        let (x0, y0) = (cx + rx * a.cos(), cy + ry * a.sin());
        let (x3, y3) = (cx + rx * b.cos(), cy + ry * b.sin());
        let c1 = (x0 - k * rx * a.sin(), y0 + k * ry * a.cos());
        let c2 = (x3 + k * rx * b.sin(), y3 - k * ry * b.cos());
        if i == 0 {
            path.move_to(p(x0, y0));
        }
        path.cubic_bezier_to(p(x3, y3), p(c1.0, c1.1), p(c2.0, c2.1));
    }
}

fn ang(ux: f32, uy: f32, vx: f32, vy: f32) -> f32 {
    let dot = (ux * vx + uy * vy) / ((ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt());
    let a = dot.clamp(-1.0, 1.0).acos();
    if ux * vy - uy * vx < 0.0 {
        -a
    } else {
        a
    }
}

const TAU: f32 = PI * 2.0;

fn fit(bounds: Bounds<Pixels>) -> (f32, f32, f32) {
    (
        bounds.origin.x.as_f32(),
        bounds.origin.y.as_f32(),
        bounds.size.width.as_f32() / 16.0,
    )
}

fn at(ox: f32, oy: f32, s: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x * s), px(oy + y * s))
}

fn pen(width: f32) -> PathBuilder {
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

fn disc(window: &mut Window, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    oval(&mut path, &|x, y| at(ox, oy, s, x, y), cx, cy, r, r);
    path.close();
    paint(path, color, window);
}

fn ring(
    window: &mut Window,
    ox: f32,
    oy: f32,
    s: f32,
    cx: f32,
    cy: f32,
    r: f32,
    stroke: f32,
    color: Hsla,
) {
    let mut path = pen(stroke * s);
    oval(&mut path, &|x, y| at(ox, oy, s, x, y), cx, cy, r, r);
    path.close();
    paint(path, color, window);
}

fn oval(
    path: &mut PathBuilder,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
) {
    let (kx, ky) = (rx * 0.552_284_8, ry * 0.552_284_8);
    path.move_to(p(cx + rx, cy));
    path.cubic_bezier_to(p(cx, cy + ry), p(cx + rx, cy + ky), p(cx + kx, cy + ry));
    path.cubic_bezier_to(p(cx - rx, cy), p(cx - kx, cy + ry), p(cx - rx, cy + ky));
    path.cubic_bezier_to(p(cx, cy - ry), p(cx - rx, cy - ky), p(cx - kx, cy - ry));
    path.cubic_bezier_to(p(cx + rx, cy), p(cx + kx, cy - ry), p(cx + rx, cy - ky));
}

pub(super) fn caret(id: String, color: Hsla) -> AnyElement {
    div()
        .w(px(1.))
        .h(px(14.))
        .ml(px(1.))
        .bg(color)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(1000)).repeat(),
            |el, t| el.opacity(if t < 0.5 { 1.0 } else { 0.0 }),
        )
        .into_any_element()
}

pub(super) fn sweep(text: String, muted: Hsla, shine: Hsla) -> AnyElement {
    div()
        .relative()
        .h(px(20.))
        .text_size(px(13.))
        .line_height(px(20.))
        .font_features(nums())
        .overflow_hidden()
        .child(div().text_color(muted).whitespace_nowrap().child(text))
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(42.))
                .bg(linear_gradient(
                    90.,
                    LinearColorStop {
                        color: shine.opacity(0.0),
                        percentage: 0.0,
                    },
                    LinearColorStop {
                        color: shine,
                        percentage: 1.0,
                    },
                ))
                .with_animation(
                    "ap-sweep",
                    Animation::new(Duration::from_millis(1600)).repeat(),
                    |el, t| el.left(px(210.0 * (1.0 - t) - 42.0)),
                ),
        )
        .into_any_element()
}

pub(crate) fn whole(ms: f32) -> String {
    let secs = ((ms.max(0.) / 1000.).round() as u32).max(1);
    if secs < 60 {
        format!("{secs}s")
    } else {
        long(secs)
    }
}

pub(super) fn precise(ms: f32) -> String {
    let t = ms.max(0.) / 1000.;
    if t < 10. {
        let n = (t * 10.).round() as i32;
        format!("{}.{}s", n / 10, n.unsigned_abs() % 10)
    } else if t < 60. {
        format!("{}s", t.round() as u32)
    } else {
        long(t.round() as u32)
    }
}

fn long(secs: u32) -> String {
    let minutes = secs / 60;
    if minutes < 60 {
        return format!("{minutes}m {:02}s", secs % 60);
    }
    let hours = minutes / 60;
    if hours < 24 {
        return format!("{hours}h {:02}m", minutes % 60);
    }
    format!("{}d {}h", hours / 24, hours % 24)
}

pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) card: Hsla,
    pub(super) ink: Hsla,
    pub(super) strong: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) icon: Hsla,
    pub(super) line: Hsla,
    pub(super) ring: Hsla,
    pub(super) rail_track: Hsla,
    pub(super) rail_fill: Hsla,
    pub(super) fill: Hsla,
    pub(super) wash: Hsla,
    pub(super) chip: Hsla,
    pub(super) chip_text: Hsla,
    pub(super) accent: Hsla,
    pub(super) on_accent: Hsla,
    pub(super) red: Hsla,
    pub(super) red_bg: Hsla,
    pub(super) red_ring: Hsla,
    pub(super) primary: Hsla,
    pub(super) primary_hover: Hsla,
    pub(super) on_primary: Hsla,
    pub(super) raise: Hsla,
    pub(super) shine: Hsla,
    pub(super) focus: Hsla,
    pub(super) tray: Hsla,
    pub(super) marker_done: Hsla,
    pub(super) quiet_hover: Hsla,
    pub(super) press: Hsla,
}

pub(super) fn skin_of(clean: bool) -> Skin {
    // `rgba` is RRGGBBAA. Six-digit white (`0xffffff`) is opaque cyan.
    if clean {
        Skin {
            clean,
            card: hue(0xffffffff),
            ink: hue(0x000000e0),
            strong: hue(0x000000ff),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            icon: hue(0x00000072),
            line: hue(0x0000000f),
            ring: hue(0x0000001a),
            rail_track: hue(0x00000014),
            rail_fill: hue(0x0060e2c3),
            fill: hue(0x0000000f),
            wash: hue(0x00000008),
            chip: hue(0x0000000b),
            chip_text: hue(0x0000009c),
            accent: hue(0x0060e2c3),
            on_accent: hue(0xffffffff),
            red: hue(0xf04438ff),
            red_bg: hue(0xf0443814),
            red_ring: hue(0xf0443814),
            primary: hue(0x000000e0),
            primary_hover: hue(0x000000c7),
            on_primary: hue(0xfcfcfcff),
            raise: hue(0xfafafaff),
            shine: hue(0xffffffd1),
            focus: hue(0x0060e2b3),
            tray: hue(0xffffffff),
            marker_done: hue(0x0060e2c3),
            quiet_hover: hue(0xfafafaff),
            press: hue(0x0000000f),
        }
    } else {
        Skin {
            clean,
            card: hue(0xffffffff),
            ink: hue(0x171717ff),
            strong: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            icon: hue(0x8a8a8aff),
            line: hue(0xecececff),
            ring: hue(0xecececff),
            rail_track: hue(0xecececff),
            rail_fill: hue(0xc4c4c8ff),
            fill: hue(0xf6f6f6ff),
            wash: hue(0xf6f6f6ff),
            chip: hue(0xf3f3f3ff),
            chip_text: hue(0x555555ff),
            accent: hue(0x171717ff),
            on_accent: hue(0xffffffff),
            red: hue(0xc4320aff),
            red_bg: hue(0xfdf2f1ff),
            red_ring: hue(0xf0443852),
            primary: hue(0x171717ff),
            primary_hover: hue(0x171717ff),
            on_primary: hue(0xffffffff),
            raise: hue(0xffffffff),
            shine: hue(0xffffffd1),
            focus: hue(0x0060e2b3),
            tray: hue(0xf0f0f0ff),
            marker_done: hue(0xf0f0f0ff),
            quiet_hover: hue(0xe4e4e5ff),
            press: hue(0x1717170d),
        }
    }
}

pub(super) fn card_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![
            shade(0., 0., 0., 0.5, sk.line, false),
            shade(0., 1., 1., -1., sk.ring, false),
            shade(0., 1., 2., 0., hue(0x0000000d), false),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., sk.line, false),
            shade(0., 1., 2., 0., hue(0x0000000a), false),
        ]
    }
}

pub(super) fn field(id: String, value: &str, step: bool, sk: &Skin, clean: bool) -> AnyElement {
    let shadow = if clean {
        vec![shade(0., 0., 0., 0.5, sk.faint, false)]
    } else {
        vec![shade(0., 0., 0., 1., sk.rail_fill, true)]
    };
    div()
        .h(px(if step {
            if clean {
                28.
            } else {
                26.
            }
        } else {
            20.
        }))
        .ml(px(if step { -7. } else { 0. }))
        .mr(px(if step { -7. } else { 0. }))
        .mt(px(if step {
            if clean {
                -4.
            } else {
                -3.
            }
        } else {
            0.
        }))
        .mb(px(if step {
            if clean {
                -4.
            } else {
                -3.
            }
        } else {
            0.
        }))
        .px(px(6.))
        .rounded(px(if clean { 6. } else { 7. }))
        .bg(sk.card)
        .shadow(shadow)
        .flex()
        .items_center()
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.ink)
        .child(value.to_string())
        .child(caret(id, sk.ink))
        .into_any_element()
}

pub(super) fn icon_box(size: f32, mark: AnyElement) -> AnyElement {
    div()
        .size(px(size))
        .relative()
        .flex_none()
        .child(mark)
        .into_any_element()
}
