//! Marks for Approval Gates. Paths are in the canvas box; paint adds
//! `bounds.origin`. Curves, including SVG arcs and quadratics, go through
//! `cubic_bezier_to`.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::lanes::Look;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

#[derive(Clone, Copy)]
pub(super) enum Mark {
    Stack,
    Lock,
    Check,
    Cross,
    Chevron(u8),
    Pencil,
    Claude,
    Spark,
}

pub(super) fn icon(mark: Mark, size: f32, color: u32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_mark(mark, bounds, color, window),
    )
    .size(px(size))
    .into_any_element()
}

fn paint_mark(mark: Mark, bounds: Bounds<Pixels>, color: u32, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let w = bounds.size.width.as_f32().max(1.);
    match mark {
        Mark::Stack => stack(ox, oy, w / 16., color, window),
        Mark::Lock => stroke_icon(ox, oy, w / 24., 2., color, window, LOCK),
        Mark::Check => stroke_icon(ox, oy, w / 24., 3., color, window, CHECK),
        Mark::Cross => stroke_icon(ox, oy, w / 24., 3., color, window, CROSS),
        Mark::Chevron(dir) => chevron(ox, oy, w / 24., dir, color, window),
        Mark::Pencil => stroke_icon(ox, oy, w / 24., 1.8, color, window, PENCIL),
        Mark::Claude => fill_icon(ox, oy, w / 1200., 0xd97757ff, window, CLAUDE),
        Mark::Spark => fill_icon(ox, oy, w / 24., 0x1c69ffff, window, SPARK),
    }
}

fn stack(ox: f32, oy: f32, s: f32, color: u32, window: &mut Window) {
    let at = move |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    for (opacity, x, y, w, h, r) in [
        (0.3, 3.4, 1.6, 9.2, 3.0, 1.2),
        (0.55, 2.2, 3.6, 11.6, 3.4, 1.3),
        (1., 1., 6.2, 14., 8.2, 2.),
    ] {
        let mut path = PathBuilder::fill();
        round_rect(&mut path, &at, x, y, w, h, r);
        paint(path, hue(scale_alpha(color, opacity)), window);
    }
}

fn stroke_icon(ox: f32, oy: f32, s: f32, width: f32, color: u32, window: &mut Window, d: &str) {
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = pen(width * s);
    trace(&mut path, d, &at);
    paint(path, hue(color), window);
}

fn fill_icon(ox: f32, oy: f32, s: f32, color: u32, window: &mut Window, d: &str) {
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = PathBuilder::fill();
    if trace(&mut path, d, &at) {
        path.close();
    }
    paint(path, hue(color), window);
}

fn chevron(ox: f32, oy: f32, s: f32, dir: u8, color: u32, window: &mut Window) {
    let at = |x: f32, y: f32| {
        let (x, y) = spin(dir, x, y);
        point(px(ox + x * s), px(oy + y * s))
    };
    let mut path = pen(1.8 * s);
    trace(&mut path, CHEVRON, &at);
    paint(path, hue(color), window);
}

fn spin(dir: u8, x: f32, y: f32) -> (f32, f32) {
    let deg: f32 = match dir {
        1 => 180.,
        2 => 90.,
        3 => -90.,
        _ => 0.,
    };
    if deg == 0. {
        return (x, y);
    }
    let r = deg.to_radians();
    let (c, s) = (r.cos(), r.sin());
    let (dx, dy) = (x - 12., y - 12.);
    (12. + dx * c - dy * s, 12. + dx * s + dy * c)
}

fn scale_alpha(color: u32, factor: f32) -> u32 {
    let a = ((color & 0xff) as f32 * factor).round().clamp(0., 255.) as u32;
    (color & 0xffff_ff00) | a
}

fn round_rect(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    path.move_to(at(x + r, y));
    path.line_to(at(x + w - r, y));
    path.cubic_bezier_to(at(x + w, y + r), at(x + w - k, y), at(x + w, y + k));
    path.line_to(at(x + w, y + h - r));
    path.cubic_bezier_to(
        at(x + w - r, y + h),
        at(x + w, y + h - k),
        at(x + w - k, y + h),
    );
    path.line_to(at(x + r, y + h));
    path.cubic_bezier_to(at(x, y + h - r), at(x + k, y + h), at(x, y + h - k));
    path.line_to(at(x, y + r));
    path.cubic_bezier_to(at(x + r, y), at(x, y + k), at(x + k, y));
    path.close();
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

fn trace(path: &mut PathBuilder, d: &str, at: &impl Fn(f32, f32) -> Point<Pixels>) -> bool {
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
    let mut open = false;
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
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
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
                open = true;
                cmd = if cmd == b'm' { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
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
                open = true;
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
                open = true;
            }
            b'S' | b's' => {
                let Some((mut x2, mut y2, mut x, mut y)) = read4(b, &mut i) else {
                    break;
                };
                let (x1, y1) = if cubic {
                    (2. * cx - lx, 2. * cy - ly)
                } else {
                    (cx, cy)
                };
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
                let Some((mut x1, mut y1, mut x, mut y)) = read4(b, &mut i) else {
                    break;
                };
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
                open = true;
            }
            b'T' | b't' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
                if cmd == b't' {
                    x += cx;
                    y += cy;
                }
                let (x1, y1) = if quad {
                    (2. * cx - qx, 2. * cy - qy)
                } else {
                    (cx, cy)
                };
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
                arc_cubic(
                    path,
                    at,
                    cx,
                    cy,
                    rx,
                    ry,
                    rot,
                    large >= 0.5,
                    sweep >= 0.5,
                    x,
                    y,
                );
                cx = x;
                cy = y;
                lx = x;
                ly = y;
                cubic = false;
                quad = false;
                open = true;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx;
                cy = sy;
                lx = cx;
                ly = cy;
                cubic = false;
                quad = false;
                open = false;
                need = true;
            }
            _ => break,
        }
    }
    open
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
    let mut dtheta = ang(
        (x1p - cxp) / rx,
        (y1p - cyp) / ry,
        (-x1p - cxp) / rx,
        (-y1p - cyp) / ry,
    );
    if !sweep && dtheta > 0. {
        dtheta -= std::f32::consts::TAU;
    }
    if sweep && dtheta < 0. {
        dtheta += std::f32::consts::TAU;
    }
    if dtheta.abs() < 1e-4 {
        path.line_to(at(x2, y2));
        return;
    }
    let segs = (dtheta.abs() / std::f32::consts::FRAC_PI_2)
        .ceil()
        .clamp(1., 8.) as i32;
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
    Some((
        num(b, i)?,
        num(b, i)?,
        num(b, i)?,
        num(b, i)?,
        num(b, i)?,
        num(b, i)?,
    ))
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

const LOCK: &str = "M4.27 18.84C4.49 20.52 5.88 21.82 7.56 21.9C8.98 21.97 10.42 22 12 22C13.58 22 15.02 21.97 16.44 21.9C18.12 21.82 19.51 20.52 19.73 18.84C19.88 17.75 20 16.64 20 15.5C20 14.36 19.88 13.25 19.73 12.16C19.51 10.49 18.12 9.18 16.44 9.1C15.02 9.03 13.58 9 12 9C10.42 9 8.98 9.03 7.56 9.1C5.88 9.18 4.49 10.49 4.27 12.16C4.12 13.25 4 14.36 4 15.5C4 16.64 4.12 17.75 4.27 18.84Z M7.5 9V6.5C7.5 4.01 9.51 2 12 2C14.49 2 16.5 4.01 16.5 6.5V9";
const CHECK: &str = "M5 14.5C5 14.5 6.5 14.5 8.5 18C8.5 18 14.06 8.83 19 7";
const CROSS: &str = "M18 6L6 18M6 6L18 18";
const CHEVRON: &str = "M18 9.00005C18 9.00005 13.5811 15 12 15C10.4188 15 6 9 6 9";
const PENCIL: &str = "M14.07 3.89C14.82 3.08 15.19 2.67 15.59 2.44C16.54 1.87 17.72 1.85 18.69 2.39C19.09 2.62 19.48 3.01 20.25 3.79C21.01 4.58 21.4 4.97 21.62 5.38C22.14 6.37 22.13 7.57 21.57 8.55C21.34 8.96 20.94 9.34 20.15 10.1L10.75 19.15C9.25 20.6 8.5 21.32 7.57 21.68C6.63 22.05 5.6 22.02 3.55 21.97L3.27 21.96C2.64 21.94 2.33 21.94 2.14 21.73C1.96 21.52 1.99 21.2 2.04 20.57L2.06 20.22C2.2 18.42 2.27 17.53 2.62 16.72C2.97 15.91 3.58 15.26 4.79 13.94L14.07 3.89Z M13 4L20 11";
const SPARK: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81";
const CLAUDE: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";

const MIGRATION: &str = "{\n  \"migration\": \"2026_11_05_add_seat_prices\",\n  \"database\": \"prod-eu-1\",\n  \"dry_run\": false\n}";
const EMAIL: &str = "Subject: New plans, same price for you\n\nHi {first_name}, we're changing our plans on Monday. As a trial user you keep today's price for a year.";
const BROWSER: &str = "Sign up for free trials at Linear, Notion and Figma with a fresh email and note what each checkout asks for.";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Open,
    Approved,
    Edited,
    Rejected,
}

impl Phase {
    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Open => "Blocking",
            Self::Approved => "Approved",
            Self::Edited => "Approved with changes",
            Self::Rejected => "Rejected",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Tool,
    File,
    Agent,
    Message,
}

impl Kind {
    pub(super) fn who(self) -> &'static str {
        match self {
            Self::Tool => "Tool call",
            Self::File => "File change",
            Self::Agent => "Sub-agent",
            Self::Message => "Message",
        }
    }
    pub(super) fn section(self) -> &'static str {
        match self {
            Self::Tool => "Arguments",
            Self::File => "Changes",
            Self::Agent => "Prompt",
            Self::Message => "Message",
        }
    }
}

pub(super) struct Line {
    pub(super) kind: u8,
    pub(super) text: &'static str,
}
pub(super) struct Patch {
    pub(super) file: &'static str,
    pub(super) lines: &'static [Line],
}
pub(super) struct Gate {
    pub(super) id: &'static str,
    pub(super) agent: &'static str,
    pub(super) logo: u8,
    pub(super) kind: Kind,
    pub(super) action: &'static str,
    pub(super) reason: &'static str,
    pub(super) at: &'static str,
    pub(super) input: Option<&'static str>,
    pub(super) diff: &'static [Patch],
    pub(super) files: &'static [&'static str],
    pub(super) context: &'static [&'static str],
    pub(super) holds: &'static [&'static str],
    pub(super) from: f32,
    pub(super) decide_at: f32,
    pub(super) initial: Phase,
    pub(super) script: Phase,
    pub(super) note: Option<&'static str>,
}

const PRICE_LINES: &[Line] = &[
    Line {
        kind: 0,
        text: "export const plans = {",
    },
    Line {
        kind: 1,
        text: "  pro: { seat: 8, currency: \"usd\" },",
    },
    Line {
        kind: 2,
        text: "  pro: { seat: 10, currency: \"usd\" },",
    },
    Line {
        kind: 1,
        text: "  team: { seat: 12, currency: \"usd\" },",
    },
    Line {
        kind: 2,
        text: "  team: { seat: 15, currency: \"usd\", minSeats: 3 },",
    },
    Line {
        kind: 0,
        text: "};",
    },
];
const PRICE_DIFF: &[Patch] = &[Patch {
    file: "src/billing/pricing.ts",
    lines: PRICE_LINES,
}];

pub(super) const GATES: &[Gate] = &[
    Gate {
        id: "migrate",
        agent: "Coder",
        logo: 1,
        kind: Kind::Tool,
        action: "Run the database migration",
        reason: "Writes to the production database",
        at: "6m ago",
        input: Some(MIGRATION),
        diff: &[],
        files: &["prices", "plans", "subscriptions"],
        context: &[
            "Wrote 2026_11_05_add_seat_prices.sql",
            "Dry run passed on staging",
        ],
        holds: &[],
        from: 0.,
        decide_at: 0.,
        initial: Phase::Approved,
        script: Phase::Approved,
        note: None,
    },
    Gate {
        id: "prices",
        agent: "Coder",
        logo: 1,
        kind: Kind::File,
        action: "Change prices in pricing.ts",
        reason: "Changes what customers pay from Monday",
        at: "1m ago",
        input: None,
        diff: PRICE_DIFF,
        files: &["src/billing/pricing.ts"],
        context: &[
            "Migration approved",
            "Created the Stripe prices in test mode",
            "Checkout tests passed",
        ],
        holds: &["Deploy to production", "Post to #launch"],
        from: 0.,
        decide_at: 3_600.,
        initial: Phase::Open,
        script: Phase::Approved,
        note: None,
    },
    Gate {
        id: "email",
        agent: "Growth agent",
        logo: 0,
        kind: Kind::Message,
        action: "Email 1,284 trial users",
        reason: "Sends to customers outside the team",
        at: "just now",
        input: Some(EMAIL),
        diff: &[],
        files: &[],
        context: &[
            "Exported 1,284 trial users from HubSpot",
            "Drafted the announcement",
        ],
        holds: &["Schedule the send"],
        from: 0.,
        decide_at: 7_400.,
        initial: Phase::Open,
        script: Phase::Edited,
        note: Some("Changed to: Subject: Our new plans \u{2013} your price stays"),
    },
    Gate {
        id: "browser",
        agent: "Researcher",
        logo: 2,
        kind: Kind::Agent,
        action: "Start a browser agent",
        reason: "Signs up for competitor trials on its own",
        at: "just now",
        input: Some(BROWSER),
        diff: &[],
        files: &[],
        context: &["Searched competitor pricing", "Read 3 pricing pages"],
        holds: &["Compare checkout flows"],
        from: 5_200.,
        decide_at: 10_600.,
        initial: Phase::Open,
        script: Phase::Rejected,
        note: Some("Rejected \u{2013} read public pages only, no sign-ups"),
    },
];

pub(super) fn ease(t: f32) -> f32 {
    bez(t.clamp(0., 1.), 0.32, 0.72, 0.24, 1.)
}
pub(super) fn ease_css(t: f32) -> f32 {
    bez(t.clamp(0., 1.), 0.25, 0.1, 0.25, 1.)
}
pub(super) fn ease_io(t: f32) -> f32 {
    bez(t.clamp(0., 1.), 0.42, 0., 0.58, 1.)
}
fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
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

pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) card: Hsla,
    pub(super) tray: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) line: Hsla,
    pub(super) fill: Hsla,
    pub(super) well: Hsla,
    pub(super) wait_bg: Hsla,
    pub(super) wait_fg: Hsla,
    pub(super) ok_bg: Hsla,
    pub(super) ok_fg: Hsla,
    pub(super) danger_bg: Hsla,
    pub(super) danger_fg: Hsla,
    pub(super) brand_bg: Hsla,
    pub(super) brand_fg: Hsla,
    pub(super) add_bg: Hsla,
    pub(super) add_fg: Hsla,
    pub(super) del_bg: Hsla,
    pub(super) del_fg: Hsla,
    pub(super) solid: Hsla,
    pub(super) on_solid: Hsla,
    pub(super) muted_u: u32,
    pub(super) faint_u: u32,
    pub(super) wait_u: u32,
    pub(super) ok_u: u32,
    pub(super) danger_u: u32,
    pub(super) summary_r: f32,
    pub(super) card_r: f32,
    pub(super) hair: f32,
    pub(super) card_shadow: Vec<BoxShadow>,
    pub(super) float_shadow: Vec<BoxShadow>,
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}
pub(super) fn inset_line(color: Hsla, spread: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color)
        .spread_radius(px(spread))
        .inset()
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        let card_shadow = vec![
            shade(0., 0., 0., 0.5, 0x0000000f),
            shade(0., 1., 1., -1., 0x0000001a),
            shade(0., 1., 2., 0., 0x0000000d),
        ];
        let float_shadow = vec![
            shade(0., 0., 0., 0.5, 0x00000012),
            shade(0., 1., 2., 0., 0x0000000d),
            shade(0., 10., 28., -12., 0x00000029),
        ];
        Skin {
            clean,
            card: hue(0xffffffff),
            tray: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            fill: hue(0x0000000d),
            well: hue(0x00000006),
            wait_bg: hue(0xff9c0029),
            wait_fg: hue(0xb25e00ff),
            ok_bg: hue(0x00a43319),
            ok_fg: hue(0x007d2ee0),
            danger_bg: hue(0xf52b0018),
            danger_fg: hue(0xd72400da),
            brand_bg: hue(0x008ff519),
            brand_fg: hue(0x006dcbf2),
            add_bg: hue(0x5fc88a14),
            add_fg: hue(0x145c35ff),
            del_bg: hue(0xf0443812),
            del_fg: hue(0xc4320aff),
            solid: hue(0x000000e0),
            on_solid: hue(0xfcfcfcff),
            muted_u: 0x00000073,
            faint_u: 0x00000045,
            wait_u: 0xb25e00ff,
            ok_u: 0x007d2ee0,
            danger_u: 0xd72400da,
            summary_r: 12.,
            card_r: 14.,
            hair: 0.5,
            card_shadow,
            float_shadow,
        }
    } else {
        let card_shadow = vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
        ];
        let float_shadow = vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
            shade(0., 10., 28., -12., 0x00000024),
        ];
        Skin {
            clean,
            card: hue(0xffffffff),
            tray: hue(0xf0f0f0ff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            line: hue(0xecececff),
            fill: hue(0xf2f2f2ff),
            well: hue(0xf7f7f7ff),
            wait_bg: hue(0xfff1e0ff),
            wait_fg: hue(0xb25e00ff),
            ok_bg: hue(0xe8f6eeff),
            ok_fg: hue(0x1e8a4fff),
            danger_bg: hue(0xfdeceaff),
            danger_fg: hue(0xc4320aff),
            brand_bg: hue(0xeaf1ffff),
            brand_fg: hue(0x2f6bffff),
            add_bg: hue(0xeaf7efff),
            add_fg: hue(0x1e8a4fff),
            del_bg: hue(0xfdeeecff),
            del_fg: hue(0xc4320aff),
            solid: hue(0x171717ff),
            on_solid: hue(0xffffffff),
            muted_u: 0x8a8a8aff,
            faint_u: 0xb8b8b8ff,
            wait_u: 0xb25e00ff,
            ok_u: 0x1e8a4fff,
            danger_u: 0xc4320aff,
            summary_r: 16.,
            card_r: 16.,
            hair: 1.,
            card_shadow,
            float_shadow,
        }
    }
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
pub(super) fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
pub(super) fn initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace() {
        let trimmed = word.trim_start_matches(|c: char| !c.is_alphanumeric());
        if let Some(ch) = trimmed.chars().next() {
            out.push(ch.to_ascii_uppercase());
            if out.chars().count() == 2 {
                break;
            }
        }
    }
    if out.is_empty() {
        "?".into()
    } else {
        out
    }
}
