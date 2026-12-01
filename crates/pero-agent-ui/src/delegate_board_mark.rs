//! Marks for Delegate Board. Paths are in the icon box; paint adds `bounds.origin`.
//! Curves, including SVG arcs, go through `cubic_bezier_to`.

use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Claude,
    OpenAi,
    Gemini,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Notion,
    GitHub,
    Stripe,
    Slack,
    Figma,
    Hubspot,
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn spark(color: Hsla) -> AnyElement {
    icon(14., move |bounds, window| {
        paint_svg(window, bounds, 14., 14., SPARK, color, 0., 0., 1.);
        let map = mapper(bounds, 14., 14., 0., 0., 1.);
        let mut dot = fill_pen();
        circle(&mut dot, 11.6, 11.4, 1.1, &map);
        paint(dot, color.opacity(0.55), window);
    })
}

pub(super) fn grip(color: Hsla) -> AnyElement {
    icon(12., move |bounds, window| {
        let map = mapper(bounds, 12., 12., 0., 0., 1.);
        let mut path = fill_pen();
        for (x, y) in [(4.3, 3.), (7.7, 3.), (4.3, 6.), (7.7, 6.), (4.3, 9.), (7.7, 9.)] {
            circle(&mut path, x, y, 0.95, &map);
        }
        paint(path, color, window);
    })
}

pub(super) fn spin(color: Hsla, turn: f32) -> AnyElement {
    icon(12., move |bounds, window| {
        let (ox, oy, s) = placed(bounds, 12., 12.);
        let map = move |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
        let mut track = pen(1.6 * s);
        circle(&mut track, 6., 6., 4.6, &map);
        paint(track, color.opacity(0.25), window);
        let a0 = -std::f32::consts::FRAC_PI_2 + turn * std::f32::consts::TAU;
        let a1 = a0 + std::f32::consts::FRAC_PI_2;
        let (x1, y1) = (6. + 4.6 * a0.cos(), 6. + 4.6 * a0.sin());
        let (x2, y2) = (6. + 4.6 * a1.cos(), 6. + 4.6 * a1.sin());
        let mut arc = pen(1.6 * s);
        arc.move_to(map(x1, y1));
        arc_to(&mut arc, &map, x1, y1, 4.6, 4.6, 0., false, true, x2, y2);
        paint(arc, color, window);
    })
}

pub(super) fn avatar(mark: Mark, ink: Hsla) -> AnyElement {
    match mark {
        Mark::Claude => icon(15., move |bounds, window| paint_svg(window, bounds, 1200., 1200., CLAUDE, hue(0xd97757ff), 0., 0., 1.)),
        Mark::OpenAi => icon(15., move |bounds, window| paint_svg(window, bounds, 24., 24., OPENAI, ink, 0., 0., 1.)),
        Mark::Gemini => icon(15., move |bounds, window| paint_svg(window, bounds, 24., 24., GEMINI, hue(0x1c69ffff), 0., 0., 1.)),
    }
}

pub(super) fn tool_icon(kind: Tool, ink: Hsla) -> AnyElement {
    icon(12., move |bounds, window| match kind {
        Tool::Notion => paint_svg(window, bounds, 24., 24., NOTION, ink, 0., 0., 1.),
        Tool::GitHub => paint_svg(window, bounds, 24., 24., GITHUB, ink, 0., 0., 1.),
        Tool::Hubspot => paint_svg(window, bounds, 24., 24., HUBSPOT, hue(0xff7a59ff), 0., 0., 1.),
        Tool::Stripe => {
            paint_svg(window, bounds, 24., 24., "M6 0h12a6 6 0 0 1 6 6v12a6 6 0 0 1-6 6H6a6 6 0 0 1-6-6V6a6 6 0 0 1 6-6z", hue(0x635bffff), 0., 0., 1.);
            paint_svg(window, bounds, 24., 24., STRIPE, hue(0xffffffff), 5., 5., 0.5833);
        }
        Tool::Slack => {
            let fills = [0x36c5f0ff, 0x36c5f0ff, 0x2eb67dff, 0x2eb67dff, 0xe01e5aff, 0xe01e5aff, 0xecb22eff, 0xecb22eff];
            let shifts = [(0., 0.), (0., 0.), (26.28, 0.), (26.28, 0.), (0., 26.28), (0., 26.28), (26.28, 26.28), (26.28, 26.28)];
            for i in 0..8 {
                paint_svg(window, bounds, 49.883, 49.883, SLACK[i], hue(fills[i]), shifts[i].0, shifts[i].1, 1.);
            }
        }
        Tool::Figma => {
            let fills = [0x1abcfeff, 0x0acf83ff, 0xff7262ff, 0xf24e1eff, 0xa259ffff];
            for i in 0..5 {
                paint_svg(window, bounds, 38., 57., FIGMA[i], hue(fills[i]), 0., 0., 1.);
            }
        }
    })
}

fn icon(size: f32, draw: impl FnOnce(Bounds<Pixels>, &mut Window) + 'static) -> AnyElement {
    canvas(|_, _, _| {}, move |bounds, _, window, _| draw(bounds, window)).size(px(size)).into_any_element()
}

fn placed(bounds: Bounds<Pixels>, vw: f32, vh: f32) -> (f32, f32, f32) {
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let s = if vw <= 0. || vh <= 0. { 1. } else { (w / vw).min(h / vh) };
    (bounds.origin.x.as_f32() + (w - vw * s) * 0.5, bounds.origin.y.as_f32() + (h - vh * s) * 0.5, s)
}

fn mapper(bounds: Bounds<Pixels>, vw: f32, vh: f32, dx: f32, dy: f32, sc: f32) -> impl Fn(f32, f32) -> Point<Pixels> {
    let (ox, oy, s) = placed(bounds, vw, vh);
    move |x: f32, y: f32| point(px(ox + (dx + x * sc) * s), px(oy + (dy + y * sc) * s))
}

fn paint_svg(window: &mut Window, bounds: Bounds<Pixels>, vw: f32, vh: f32, d: &str, color: Hsla, dx: f32, dy: f32, sc: f32) {
    let map = mapper(bounds, vw, vh, dx, dy, sc);
    let mut path = fill_pen();
    trace(&mut path, d, &map);
    paint(path, color, window);
}

fn fill_pen() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(ref mut opt) = path.style {
        opt.fill_rule = FillRule::NonZero;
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

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}
fn quad(path: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>, x0: f32, y0: f32, qx: f32, qy: f32, x: f32, y: f32) {
    let c1x = x0 + (qx - x0) * (2. / 3.);
    let c1y = y0 + (qy - y0) * (2. / 3.);
    let c2x = x + (qx - x) * (2. / 3.);
    let c2y = y + (qy - y) * (2. / 3.);
    path.cubic_bezier_to(at(x, y), at(c1x, c1y), at(c2x, c2y));
}

fn trace(path: &mut PathBuilder, d: &str, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = b'M';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut lx = 0.;
    let mut ly = 0.;
    let mut qx = 0.;
    let mut qy = 0.;
    let mut prev = b' ';
    let mut guard = 0;
    while i < b.len() && guard < 8000 {
        guard += 1;
        i = skip(b, i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        }
        let rel = cmd.is_ascii_lowercase();
        let smooth_c = matches!(prev, b'C' | b'c' | b'S' | b's');
        let smooth_q = matches!(prev, b'Q' | b'q' | b'T' | b't');
        let at_cmd = i;
        match cmd {
            b'M' | b'm' => {
                let Some((x, y, n)) = read2(b, i) else { break };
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
                while let Some((x, y, n)) = read2(b, i) {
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
                while let Some((x, y, n)) = read2(b, i) {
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
                while let Some((x, n)) = read1(b, i) {
                    i = n;
                    cx = if rel { cx + x } else { x };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'V' | b'v' => {
                while let Some((y, n)) = read1(b, i) {
                    i = n;
                    cy = if rel { cy + y } else { y };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'C' | b'c' => {
                while let Some((nums, n)) = read_n(b, i, 6) {
                    i = n;
                    let (x1, y1, x2, y2, x, y) = (nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]);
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
                while let Some((nums, n)) = read_n(b, i, 4) {
                    i = n;
                    let (x2, y2, x, y) = (nums[0], nums[1], nums[2], nums[3]);
                    let (c1x, c1y) = if smooth_c { (2. * cx - lx, 2. * cy - ly) } else { (cx, cy) };
                    let (c2x, c2y, ex, ey) = if rel { (cx + x2, cy + y2, cx + x, cy + y) } else { (x2, y2, x, y) };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'Q' | b'q' => {
                while let Some((nums, n)) = read_n(b, i, 4) {
                    i = n;
                    let (x1, y1, x, y) = (nums[0], nums[1], nums[2], nums[3]);
                    let (cpx, cpy, ex, ey) = if rel { (cx + x1, cy + y1, cx + x, cy + y) } else { (x1, y1, x, y) };
                    quad(path, at, cx, cy, cpx, cpy, ex, ey);
                    qx = cpx;
                    qy = cpy;
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'T' | b't' => {
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                    let (cpx, cpy) = if smooth_q { (2. * cx - qx, 2. * cy - qy) } else { (cx, cy) };
                    quad(path, at, cx, cy, cpx, cpy, ex, ey);
                    qx = cpx;
                    qy = cpy;
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'A' | b'a' => {
                while let Some((nums, n)) = read_n(b, i, 7) {
                    i = n;
                    let (rx, ry, phi, large, sweep, x, y) = (nums[0], nums[1], nums[2], nums[3] >= 0.5, nums[4] >= 0.5, nums[5], nums[6]);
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
    let mut dtheta = ang((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry);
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
        path.cubic_bezier_to(map(c1, s1), map(c0 - k * s0, s0 + k * c0), map(c1 + k * s1, s1 - k * c1));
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

fn skip(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b',') {
        i += 1;
    }
    i
}

fn read1(b: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(b, i);
    if i >= b.len() || b[i].is_ascii_alphabetic() {
        return None;
    }
    read_num(b, i)
}

fn read2(b: &[u8], i: usize) -> Option<(f32, f32, usize)> {
    let (x, i) = read1(b, i)?;
    let (y, i) = read1(b, i)?;
    Some((x, y, i))
}

fn read_n(b: &[u8], i: usize, n: usize) -> Option<(Vec<f32>, usize)> {
    let mut i = i;
    let mut nums = Vec::with_capacity(n);
    for _ in 0..n {
        let (v, next) = read1(b, i)?;
        nums.push(v);
        i = next;
    }
    Some((nums, i))
}

fn read_num(b: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(b, i);
    if i >= b.len() {
        return None;
    }
    let start = i;
    let mut i = i;
    if b[i] == b'+' || b[i] == b'-' {
        i += 1;
    }
    if i >= b.len() {
        return None;
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    while i < b.len() {
        let c = b[i];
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
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let exp = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp {
            i = j;
        }
    }
    let text = std::str::from_utf8(&b[start..i]).ok()?;
    Some((svg_num(text)?, i))
}

fn svg_num(text: &str) -> Option<f32> {
    if let Ok(v) = text.parse::<f32>() {
        return Some(v);
    }
    let fixed = if let Some(rest) = text.strip_prefix("-.") {
        format!("-0.{rest}")
    } else if let Some(rest) = text.strip_prefix("+.") {
        format!("0.{rest}")
    } else if let Some(rest) = text.strip_prefix('.') {
        format!("0.{rest}")
    } else {
        return None;
    };
    fixed.parse().ok()
}

const SPARK: &str = "M7 1.2c.4 2.9 1.9 4.4 4.8 4.8-2.9.4-4.4 1.9-4.8 4.8C6.6 7.9 5.1 6.4 2.2 6 5.1 5.6 6.6 4.1 7 1.2Z";
const CLAUDE: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const OPENAI: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const GEMINI: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81";
const NOTION: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";
const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const HUBSPOT: &str = "M18.164 7.93V5.084a2.198 2.198 0 001.267-1.978v-.067A2.2 2.2 0 0017.238.845h-.067a2.2 2.2 0 00-2.193 2.193v.067a2.196 2.196 0 001.252 1.973l.013.006v2.852a6.22 6.22 0 00-2.969 1.31l.012-.01-7.828-6.095A2.497 2.497 0 104.3 4.656l-.012.006 7.697 5.991a6.176 6.176 0 00-1.038 3.446c0 1.343.425 2.588 1.147 3.607l-.013-.02-2.342 2.343a1.968 1.968 0 00-.58-.095h-.002a2.033 2.033 0 102.033 2.033 1.978 1.978 0 00-.1-.595l.005.014 2.317-2.317a6.247 6.247 0 104.782-11.134l-.036-.005zm-.964 9.378a3.206 3.206 0 113.215-3.207v.002a3.206 3.206 0 01-3.207 3.207z";
const STRIPE: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";
const SLACK: [&str; 8] = [
    "M18.3549 10.4784C15.4713 10.4784 13.1157 8.12279 13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V10.4784H18.3549Z",
    "M18.3575 13.12C21.2411 13.12 23.5967 15.4756 23.5967 18.3592C23.5967 21.2428 21.2411 23.5984 18.3575 23.5984H5.2392C2.35561 23.5984 0 21.2428 0 18.3592C0 15.4756 2.35561 13.12 5.2392 13.12H18.3575Z",
    "M13.1244 18.3592C13.1244 15.4756 15.48 13.12 18.3636 13.12C21.2472 13.12 23.6028 15.4756 23.6028 18.3592C23.6028 21.2428 21.2472 23.5984 18.3636 23.5984H13.1244V18.3592Z",
    "M10.4785 18.3575C10.4785 21.2411 8.12286 23.5967 5.23927 23.5967C2.35568 23.5967 7.4362e-05 21.2411 7.4362e-05 18.3575V5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0C8.12286 0 10.4785 2.35561 10.4785 5.2392V18.3575Z",
    "M10.4784 5.2392C10.4784 8.12279 8.12279 10.4784 5.2392 10.4784C2.35561 10.4784 0 8.12279 0 5.2392C0 2.35561 2.35561 0 5.2392 0H10.4784V5.2392Z",
    "M13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V18.3575C23.5941 21.2411 21.2385 23.5967 18.3549 23.5967C15.4713 23.5967 13.1157 21.2411 13.1157 18.3575V5.2392Z",
    "M5.23927 13.1157C8.12286 13.1157 10.4785 15.4713 10.4785 18.3549C10.4785 21.2385 8.12286 23.5941 5.23927 23.5941C2.35568 23.5941 7.4362e-05 21.2385 7.4362e-05 18.3549V13.1157H5.23927Z",
    "M5.23927 10.4784C2.35568 10.4784 7.4362e-05 8.12279 7.4362e-05 5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0H18.3576C21.2412 0 23.5968 2.35561 23.5968 5.2392C23.5968 8.12279 21.2412 10.4784 18.3576 10.4784H5.23927Z",
];
const FIGMA: [&str; 5] = [
    "M19 28.5a9.5 9.5 0 1 1 19 0 9.5 9.5 0 0 1-19 0Z",
    "M0 47.5A9.5 9.5 0 0 1 9.5 38H19v9.5a9.5 9.5 0 1 1-19 0Z",
    "M19 0v19h9.5a9.5 9.5 0 1 0 0-19H19Z",
    "M0 9.5A9.5 9.5 0 0 0 9.5 19H19V0H9.5A9.5 9.5 0 0 0 0 9.5Z",
    "M0 28.5A9.5 9.5 0 0 0 9.5 38H19V19H9.5A9.5 9.5 0 0 0 0 28.5Z",
];
