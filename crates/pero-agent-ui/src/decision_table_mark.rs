//! Logos, ticks, and crosses for the decision table.
//!
//! Paint adds `bounds.origin`. Curves, including SVG arcs, go through
//! `cubic_bezier_to`.

use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    Stripe,
    Slack,
    Gmail,
    Linear,
    Intercom,
}

pub(super) fn logo(kind: Logo, size: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| draw_logo(kind, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn check_icon(color: Hsla, size: f32) -> AnyElement {
    stroke_icon("M5 13l4 4L19 7", size, color)
}

pub(super) fn cross_icon(color: Hsla, size: f32) -> AnyElement {
    stroke_icon("M18 6L6 18M6 6l12 12", size, color)
}

fn stroke_icon(d: &'static str, size: f32, color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint(d, bounds, 0., 0., 24., 24., color, Some(3.), false, window);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn draw_logo(kind: Logo, bounds: Bounds<Pixels>, window: &mut Window) {
    match kind {
        Logo::Stripe => paint(
            STRIPE,
            bounds,
            0.,
            0.,
            24.,
            24.,
            hue(0x635bffff),
            None,
            false,
            window,
        ),
        Logo::Slack => {
            for (d, color) in SLACK {
                paint(d, bounds, 0., 0., 24., 24., hue(color), None, false, window);
            }
        }
        Logo::Gmail => {
            for (d, color) in GMAIL {
                paint(
                    d,
                    bounds,
                    52.,
                    42.,
                    88.,
                    66.,
                    hue(color),
                    None,
                    false,
                    window,
                );
            }
        }
        Logo::Linear => paint(
            LINEAR,
            bounds,
            0.,
            0.,
            24.,
            24.,
            hue(0x5e6ad2ff),
            None,
            false,
            window,
        ),
        Logo::Intercom => paint(
            INTERCOM,
            bounds,
            0.,
            0.,
            24.,
            24.,
            hue(0x1f8dedff),
            None,
            true,
            window,
        ),
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn paint(
    d: &str,
    bounds: Bounds<Pixels>,
    min_x: f32,
    min_y: f32,
    vw: f32,
    vh: f32,
    color: Hsla,
    stroke: Option<f32>,
    holes: bool,
    window: &mut Window,
) {
    let (ox, oy, scale) = fit(bounds, min_x, min_y, vw, vh);
    let at = |x: f32, y: f32| point(px(ox + x * scale), px(oy + y * scale));
    let mut path = match stroke {
        Some(width) => pen(width * scale),
        None => fill_pen(holes),
    };
    trace(&mut path, d, &at);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn fit(bounds: Bounds<Pixels>, min_x: f32, min_y: f32, vw: f32, vh: f32) -> (f32, f32, f32) {
    let bw = bounds.size.width.as_f32();
    let bh = bounds.size.height.as_f32();
    let scale = (bw / vw).min(bh / vh);
    let ox = bounds.origin.x.as_f32() + (bw - vw * scale) * 0.5 - min_x * scale;
    let oy = bounds.origin.y.as_f32() + (bh - vh * scale) * 0.5 - min_y * scale;
    (ox, oy, scale)
}

fn fill_pen(holes: bool) -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(ref mut opt) = path.style {
        opt.fill_rule = if holes {
            FillRule::EvenOdd
        } else {
            FillRule::NonZero
        };
    }
    path
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn trace(path: &mut PathBuilder, d: &str, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let bytes = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = b'M';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut lx = 0.;
    let mut ly = 0.;
    let mut prev = b' ';
    let mut guard = 0;
    while i < bytes.len() && guard < 8000 {
        guard += 1;
        i = skip(bytes, i);
        if i >= bytes.len() {
            break;
        }
        if bytes[i].is_ascii_alphabetic() {
            cmd = bytes[i];
            i += 1;
        }
        let rel = cmd.is_ascii_lowercase();
        let smooth = matches!(prev, b'C' | b'c' | b'S' | b's');
        let at_cmd = i;
        match cmd {
            b'M' | b'm' => {
                let Some((x, y, n)) = read2(bytes, i) else {
                    break;
                };
                i = n;
                if rel {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                path.move_to(at(cx, cy));
                sx = cx;
                sy = cy;
                lx = cx;
                ly = cy;
                while let Some((x, y, n)) = read2(bytes, i) {
                    i = n;
                    if rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                while let Some((x, y, n)) = read2(bytes, i) {
                    i = n;
                    if rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'H' | b'h' => {
                while let Some((x, n)) = read1(bytes, i) {
                    i = n;
                    cx = if rel { cx + x } else { x };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'V' | b'v' => {
                while let Some((y, n)) = read1(bytes, i) {
                    i = n;
                    cy = if rel { cy + y } else { y };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'C' | b'c' => {
                while let Some((nums, n)) = read_n(bytes, i, 6) {
                    i = n;
                    let (x1, y1, x2, y2, x, y) =
                        (nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]);
                    let (c1x, c1y, c2x, c2y, ex, ey) = if rel {
                        (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                    } else {
                        (x1, y1, x2, y2, x, y)
                    };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'S' | b's' => {
                while let Some((nums, n)) = read_n(bytes, i, 4) {
                    i = n;
                    let (x2, y2, x, y) = (nums[0], nums[1], nums[2], nums[3]);
                    let (c1x, c1y) = if smooth {
                        (2. * cx - lx, 2. * cy - ly)
                    } else {
                        (cx, cy)
                    };
                    let (c2x, c2y, ex, ey) = if rel {
                        (cx + x2, cy + y2, cx + x, cy + y)
                    } else {
                        (x2, y2, x, y)
                    };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'A' | b'a' => {
                while let Some((nums, n)) = read_n(bytes, i, 7) {
                    i = n;
                    let (rx, ry, phi, large, sweep, x, y) = (
                        nums[0],
                        nums[1],
                        nums[2],
                        nums[3] >= 0.5,
                        nums[4] >= 0.5,
                        nums[5],
                        nums[6],
                    );
                    let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                    arc_to(path, at, cx, cy, rx, ry, phi, large, sweep, ex, ey);
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx;
                cy = sy;
                lx = cx;
                ly = cy;
                prev = cmd;
            }
            _ => break,
        }
        if i == at_cmd && cmd != b'Z' && cmd != b'z' {
            break;
        }
    }
}

fn arc_to(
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
        let scale = lam.sqrt();
        rx *= scale;
        ry *= scale;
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

fn skip(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
        i += 1;
    }
    i
}

fn read1(bytes: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(bytes, i);
    if i >= bytes.len() || bytes[i].is_ascii_alphabetic() {
        return None;
    }
    read_num(bytes, i)
}

fn read2(bytes: &[u8], i: usize) -> Option<(f32, f32, usize)> {
    let (x, i) = read1(bytes, i)?;
    let (y, i) = read1(bytes, i)?;
    Some((x, y, i))
}

fn read_n(bytes: &[u8], i: usize, n: usize) -> Option<(Vec<f32>, usize)> {
    let mut i = i;
    let mut nums = Vec::with_capacity(n);
    for _ in 0..n {
        let (v, next) = read1(bytes, i)?;
        nums.push(v);
        i = next;
    }
    Some((nums, i))
}

fn read_num(bytes: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(bytes, i);
    if i >= bytes.len() {
        return None;
    }
    let start = i;
    let mut i = i;
    if bytes[i] == b'+' || bytes[i] == b'-' {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_digit() {
            saw_digit = true;
            i += 1;
        } else if c == b'.' && !saw_dot {
            saw_dot = true;
            i += 1;
        } else {
            break;
        }
    }
    if !saw_digit {
        return None;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp {
            i = j;
        }
    }
    let text = std::str::from_utf8(&bytes[start..i]).ok()?;
    Some((svg_num(text)?, i))
}

fn svg_num(text: &str) -> Option<f32> {
    if let Ok(v) = text.parse::<f32>() {
        return Some(v);
    }
    let fixed = if let Some(rest) = text.strip_prefix("-.") {
        format!("-0.{rest}")
    } else if let Some(rest) = text.strip_prefix('.') {
        format!("0.{rest}")
    } else {
        return None;
    };
    fixed.parse().ok()
}

const STRIPE: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";

const SLACK: [(&str, u32); 4] = [
    ("M5.04 15.17a2.53 2.53 0 0 1-2.52 2.52A2.53 2.53 0 0 1 0 15.17a2.53 2.53 0 0 1 2.52-2.53h2.52zm1.27 0a2.53 2.53 0 0 1 2.53-2.53 2.53 2.53 0 0 1 2.52 2.53v6.31A2.53 2.53 0 0 1 8.84 24a2.53 2.53 0 0 1-2.53-2.52z", 0xe01e5aff),
    ("M8.84 5.04a2.53 2.53 0 0 1-2.53-2.52A2.53 2.53 0 0 1 8.84 0a2.53 2.53 0 0 1 2.52 2.52v2.52zm0 1.27a2.53 2.53 0 0 1 2.52 2.53 2.53 2.53 0 0 1-2.52 2.52H2.52A2.53 2.53 0 0 1 0 8.84a2.53 2.53 0 0 1 2.52-2.53z", 0x36c5f0ff),
    ("M18.96 8.84a2.53 2.53 0 0 1 2.52-2.53A2.53 2.53 0 0 1 24 8.84a2.53 2.53 0 0 1-2.52 2.52h-2.52zm-1.27 0a2.53 2.53 0 0 1-2.53 2.52 2.53 2.53 0 0 1-2.52-2.52V2.52A2.53 2.53 0 0 1 15.16 0a2.53 2.53 0 0 1 2.53 2.52z", 0x2eb67dff),
    ("M15.16 18.96a2.53 2.53 0 0 1 2.53 2.52A2.53 2.53 0 0 1 15.16 24a2.53 2.53 0 0 1-2.52-2.52v-2.52zm0-1.27a2.53 2.53 0 0 1-2.52-2.53 2.53 2.53 0 0 1 2.52-2.52h6.32A2.53 2.53 0 0 1 24 15.16a2.53 2.53 0 0 1-2.52 2.53z", 0xecb22eff),
];

const LINEAR: &str = "M2.886 4.18A11.982 11.982 0 0 1 11.99 0C18.624 0 24 5.376 24 12.009c0 3.64-1.62 6.903-4.18 9.105L2.887 4.18ZM1.817 5.626l16.556 16.556c-.524.33-1.075.62-1.65.866L.951 7.277c.247-.575.537-1.126.866-1.65ZM.322 9.163l14.515 14.515c-.71.172-1.443.282-2.195.322L0 11.358a12 12 0 0 1 .322-2.195Zm-.17 4.862 9.823 9.824a12.02 12.02 0 0 1-9.824-9.824Z";

const GMAIL: [(&str, u32); 5] = [
    ("M58 108h14V74L52 59v43c0 3.32 2.69 6 6 6", 0x4285f4ff),
    ("M120 108h14c3.32 0 6-2.69 6-6V59l-20 15", 0x34a853ff),
    ("M120 48v26l20-15v-8c0-7.42-8.47-11.65-14.4-7.2", 0xfbbc04ff),
    ("M72 74V48l24 18 24-18v26L96 92", 0xea4335ff),
    (
        "M52 51v8l20 15V48l-5.6-4.2c-5.94-4.45-14.4-.22-14.4 7.2",
        0xc5221fff,
    ),
];

const INTERCOM: &str = "M21 0H3C1.343 0 0 1.343 0 3v18c0 1.658 1.343 3 3 3h18c1.658 0 3-1.342 3-3V3c0-1.657-1.342-3-3-3zm-5.801 4.399c0-.44.36-.8.802-.8.44 0 .8.36.8.8v10.688c0 .442-.36.801-.8.801-.443 0-.802-.359-.802-.801V4.399zM11.2 3.994c0-.44.357-.799.8-.799s.8.359.8.799v11.602c0 .44-.357.8-.8.8s-.8-.36-.8-.8V3.994zm-4 .405c0-.44.359-.8.799-.8.443 0 .802.36.802.8v10.688c0 .442-.36.801-.802.801-.44 0-.799-.359-.799-.801V4.399zM3.199 6c0-.442.36-.8.802-.8.44 0 .799.358.799.8v7.195c0 .441-.359.8-.799.8-.443 0-.802-.36-.802-.8V6zM20.52 18.202c-.123.105-3.086 2.593-8.52 2.593-5.433 0-8.397-2.486-8.521-2.593-.335-.288-.375-.792-.086-1.128.285-.334.79-.375 1.125-.09.047.041 2.693 2.211 7.481 2.211 4.848 0 7.456-2.186 7.479-2.207.334-.289.839-.25 1.128.086.289.336.25.84-.086 1.128zm.281-5.007c0 .441-.36.8-.801.8-.441 0-.801-.36-.801-.8V6c0-.442.361-.8.801-.8.441 0 .801.357.801.8v7.195z";
