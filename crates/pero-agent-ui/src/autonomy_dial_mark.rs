//! Marks for Autonomy Dial. Paint adds `bounds.origin`. Curves go through
//! `cubic_bezier_to`; SVG arcs go through `arc_to`. Arc flags are a single
//! `0` or `1`, so a path like `a3.2 3.2 0 113.2-3.2` keeps both flags.

use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy)]
pub(super) enum Glyph {
    Spark,
    Notion,
    Mail,
    Hub,
    Drive,
    Pay,
    Risk,
    Danger,
    Locked,
    Unlocked,
}

pub(super) fn glyph(which: Glyph, ink: u32, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let side = bounds
                .size
                .width
                .as_f32()
                .min(bounds.size.height.as_f32())
                .max(1.);
            paint_glyph(which, ox, oy, side, ink, window);
        },
    )
    .size(px(size))
    .into_any_element()
}

fn paint_glyph(which: Glyph, ox: f32, oy: f32, side: f32, ink: u32, window: &mut Window) {
    match which {
        Glyph::Spark => spark(ox, oy, side, ink, window),
        Glyph::Notion => fill_vb(NOTION, ox, oy, side, 24., ink, window),
        Glyph::Mail => mail(ox, oy, side, window),
        Glyph::Hub => fill_vb(HUB, ox, oy, side, 24., 0xff7a59ff, window),
        Glyph::Drive => fill_vb(DRIVE, ox, oy, side, 24., 0x1fa463ff, window),
        Glyph::Pay => stripe(ox, oy, side, window),
        Glyph::Risk => strokes(&[RISK_SHAPE, RISK_BAR, RISK_DOT], ox, oy, side, ink, window),
        Glyph::Danger => strokes(
            &[DANGER_SHAPE, DANGER_BAR, DANGER_DOT],
            ox,
            oy,
            side,
            ink,
            window,
        ),
        Glyph::Locked => strokes(
            &[LOCK_KEY, LOCK_SHACKLE, LOCK_BODY],
            ox,
            oy,
            side,
            ink,
            window,
        ),
        Glyph::Unlocked => strokes(
            &[OPEN_KEY, OPEN_SHACKLE, OPEN_BODY],
            ox,
            oy,
            side,
            ink,
            window,
        ),
    }
}

fn spark(ox: f32, oy: f32, side: f32, ink: u32, window: &mut Window) {
    let (x0, y0, s) = fit(ox, oy, side, 14., 14.);
    let at = move |x: f32, y: f32| point(px(x0 + x * s), px(y0 + y * s));
    let mut path = filled();
    trace(&mut path, SPARK, &at, s);
    draw(path, hue(ink), window);
    let mut disc = filled();
    circle(&mut disc, &at, 11.6, 11.4, 1.1);
    draw(disc, hue(fade(ink, 0.55)), window);
}

fn mail(ox: f32, oy: f32, side: f32, window: &mut Window) {
    // The right panel and the flap are linear gradients. One path color each:
    // the green stop of the panel, and the red run of the flap.
    let (x0, y0, s) = fit(ox, oy, side, 56.4108, 44.8722);
    let at = move |x: f32, y: f32| point(px(x0 + x * s), px(y0 + y * s));
    for (d, color) in [
        (MAIL_RIGHT, 0x0ebc5fff),
        (MAIL_LEFT, 0xfc413dff),
        (MAIL_FLAP, 0xfc413dff),
    ] {
        let mut path = filled();
        trace(&mut path, d, &at, s);
        draw(path, hue(color), window);
    }
}

fn stripe(ox: f32, oy: f32, side: f32, window: &mut Window) {
    let s = side / 24.;
    let at = move |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut rect = filled();
    round_rect(&mut rect, &at, 0., 0., 24., 24., 6.);
    draw(rect, hue(0x635bffff), window);
    let mark = move |x: f32, y: f32| at(5. + x * 0.5833, 5. + y * 0.5833);
    let mut path = filled();
    trace(&mut path, PAY, &mark, s * 0.5833);
    draw(path, hue(0xffffffff), window);
}

fn fill_vb(d: &str, ox: f32, oy: f32, side: f32, vb: f32, color: u32, window: &mut Window) {
    let (x0, y0, s) = fit(ox, oy, side, vb, vb);
    let at = move |x: f32, y: f32| point(px(x0 + x * s), px(y0 + y * s));
    let mut path = filled();
    trace(&mut path, d, &at, s);
    draw(path, hue(color), window);
}

fn strokes(paths: &[&str], ox: f32, oy: f32, side: f32, color: u32, window: &mut Window) {
    let (x0, y0, s) = fit(ox, oy, side, 24., 24.);
    let at = move |x: f32, y: f32| point(px(x0 + x * s), px(y0 + y * s));
    for d in paths {
        let mut path = pen(1.5 * s);
        trace(&mut path, d, &at, s);
        draw(path, hue(color), window);
    }
}

fn fit(ox: f32, oy: f32, side: f32, vw: f32, vh: f32) -> (f32, f32, f32) {
    let s = side / vw.max(vh);
    (ox + (side - vw * s) * 0.5, oy + (side - vh * s) * 0.5, s)
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn fade(color: u32, t: f32) -> u32 {
    let a = ((color & 0xff) as f32 * t).round().clamp(0., 255.) as u32;
    (color & 0xffff_ff00) | a
}

fn filled() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(opt) = &mut path.style {
        opt.fill_rule = FillRule::NonZero;
    }
    path
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn draw(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    r: f32,
) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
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
    path.cubic_bezier_to(at(x + w, y + r), at(x + w - r + k, y), at(x + w, y + r - k));
    path.line_to(at(x + w, y + h - r));
    path.cubic_bezier_to(
        at(x + w - r, y + h),
        at(x + w, y + h - r + k),
        at(x + w - r + k, y + h),
    );
    path.line_to(at(x + r, y + h));
    path.cubic_bezier_to(at(x, y + h - r), at(x + r - k, y + h), at(x, y + h - r + k));
    path.line_to(at(x, y + r));
    path.cubic_bezier_to(at(x + r, y), at(x, y + r - k), at(x + r - k, y));
    path.close();
}

fn trace(path: &mut PathBuilder, d: &str, at: &impl Fn(f32, f32) -> Point<Pixels>, s: f32) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = 0u8;
    let mut cx = 0f32;
    let mut cy = 0f32;
    let mut sx = 0f32;
    let mut sy = 0f32;
    let mut lx = 0f32;
    let mut ly = 0f32;
    let mut cubic = false;
    let mut started = false;
    loop {
        skip(b, &mut i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        } else if cmd == 0 || cmd == b'Z' || cmd == b'z' {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        match cmd {
            b'M' | b'm' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
                if rel && started {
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
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some((mut x, mut y)) = read2(b, &mut i) else {
                    break;
                };
                if rel {
                    x += cx;
                    y += cy;
                }
                path.line_to(at(x, y));
                cx = x;
                cy = y;
                lx = x;
                ly = y;
                cubic = false;
            }
            b'H' | b'h' => {
                let Some(mut x) = num(b, &mut i) else { break };
                if rel {
                    x += cx;
                }
                path.line_to(at(x, cy));
                cx = x;
                lx = x;
                ly = cy;
                cubic = false;
            }
            b'V' | b'v' => {
                let Some(mut y) = num(b, &mut i) else { break };
                if rel {
                    y += cy;
                }
                path.line_to(at(cx, y));
                cy = y;
                lx = cx;
                ly = y;
                cubic = false;
            }
            b'C' | b'c' => {
                let Some((mut x1, mut y1, mut x2, mut y2, mut x, mut y)) = read6(b, &mut i) else {
                    break;
                };
                if rel {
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
                if rel {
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
            }
            b'A' | b'a' => {
                let Some(rx) = num(b, &mut i) else { break };
                let Some(ry) = num(b, &mut i) else { break };
                let Some(rot) = num(b, &mut i) else { break };
                let Some(large) = flag(b, &mut i) else { break };
                let Some(sweep) = flag(b, &mut i) else { break };
                let Some(mut x) = num(b, &mut i) else { break };
                let Some(mut y) = num(b, &mut i) else { break };
                if rel {
                    x += cx;
                    y += cy;
                }
                if rx.abs() < 1e-4
                    || ry.abs() < 1e-4
                    || ((x - cx).abs() < 1e-4 && (y - cy).abs() < 1e-4)
                {
                    if (x - cx).abs() >= 1e-4 || (y - cy).abs() >= 1e-4 {
                        path.line_to(at(x, y));
                    }
                } else {
                    path.arc_to(
                        point(px(rx.abs() * s), px(ry.abs() * s)),
                        px(rot),
                        large,
                        sweep,
                        at(x, y),
                    );
                }
                cx = x;
                cy = y;
                lx = x;
                ly = y;
                cubic = false;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx;
                cy = sy;
                lx = cx;
                ly = cy;
                cubic = false;
            }
            _ => break,
        }
    }
}

fn skip(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b',' | b'\n' | b'\r' | b'\t') {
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

fn flag(b: &[u8], i: &mut usize) -> Option<bool> {
    skip(b, i);
    if *i >= b.len() {
        return None;
    }
    let bit = match b[*i] {
        b'0' => false,
        b'1' => true,
        _ => return None,
    };
    *i += 1;
    Some(bit)
}

const RISK_SHAPE: &str = "M13.9248 21H10.0752C5.44476 21 3.12955 21 2.27636 19.4939C1.42317 17.9879 2.60736 15.9914 4.97574 11.9985L6.90057 8.75333C9.17559 4.91778 10.3131 3 12 3C13.6869 3 14.8244 4.91777 17.0994 8.75332L19.0243 11.9985C21.3926 15.9914 22.5768 17.9879 21.7236 19.4939C20.8704 21 18.5552 21 13.9248 21Z";
const RISK_BAR: &str = "M12 9V13";
const RISK_DOT: &str = "M12.125 16.75H12M12.25 16.75C12.25 16.8881 12.1381 17 12 17C11.8619 17 11.75 16.8881 11.75 16.75C11.75 16.6119 11.8619 16.5 12 16.5C12.1381 16.5 12.25 16.6119 12.25 16.75Z";
const DANGER_SHAPE: &str = "M5.92089 5.92089C8.15836 3.68342 9.2771 2.56468 10.5857 2.19562C11.5105 1.93479 12.4895 1.93479 13.4143 2.19562C14.7229 2.56468 15.8416 3.68342 18.0791 5.92089C20.3166 8.15836 21.4353 9.2771 21.8044 10.5857C22.0652 11.5105 22.0652 12.4895 21.8044 13.4143C21.4353 14.7229 20.3166 15.8416 18.0791 18.0791C15.8416 20.3166 14.7229 21.4353 13.4143 21.8044C12.4895 22.0652 11.5105 22.0652 10.5857 21.8044C9.2771 21.4353 8.15836 20.3166 5.92089 18.0791C3.68342 15.8416 2.56468 14.7229 2.19562 13.4143C1.93479 12.4895 1.93479 11.5105 2.19562 10.5857C2.56468 9.2771 3.68342 8.15836 5.92089 5.92089Z";
const DANGER_BAR: &str = "M12 8V12";
const DANGER_DOT: &str = "M12.125 15.75H12M12.25 15.75C12.25 15.8881 12.1381 16 12 16C11.8619 16 11.75 15.8881 11.75 15.75C11.75 15.6119 11.8619 15.5 12 15.5C12.1381 15.5 12.25 15.6119 12.25 15.75Z";
const LOCK_KEY: &str = "M12 14.5V17.5M13 14.5C13 15.0523 12.5523 15.5 12 15.5C11.4477 15.5 11 15.0523 11 14.5C11 13.9477 11.4477 13.5 12 13.5C12.5523 13.5 13 13.9477 13 14.5Z";
const LOCK_SHACKLE: &str =
    "M16.5 9V6.5C16.5 4.01472 14.4853 2 12 2C9.51471 2 7.49999 4.01472 7.49999 6.5V9";
const LOCK_BODY: &str = "M4.2678 18.8447C4.49268 20.515 5.87612 21.8235 7.55965 21.9009C8.97627 21.966 10.4153 22 12 22C13.5847 22 15.0237 21.966 16.4403 21.9009C18.1239 21.8235 19.5073 20.515 19.7322 18.8447C19.8789 17.7547 20 16.6376 20 15.5C20 14.3624 19.8789 13.2453 19.7322 12.1553C19.5073 10.485 18.1239 9.17649 16.4403 9.09909C15.0237 9.03397 13.5847 9 12 9C10.4153 9 8.97627 9.03397 7.55965 9.09909C5.87612 9.17649 4.49268 10.485 4.2678 12.1553C4.12104 13.2453 3.99999 14.3624 3.99999 15.5C3.99999 16.6376 4.12104 17.7547 4.2678 18.8447Z";
const OPEN_KEY: &str = "M12 14.5V17.5M13 14.5C13 15.0523 12.5523 15.5 12 15.5C11.4477 15.5 11 15.0523 11 14.5C11 13.9477 11.4477 13.5 12 13.5C12.5523 13.5 13 13.9477 13 14.5Z";
const OPEN_SHACKLE: &str = "M7.5 9V6.5C7.5 4.01472 9.51472 2 12 2C13.9593 2 15.8664 3.25221 16.5 5";
const OPEN_BODY: &str = "M4.26781 18.8447C4.49269 20.515 5.87613 21.8235 7.55966 21.9009C8.97627 21.966 10.4153 22 12 22C13.5847 22 15.0237 21.966 16.4403 21.9009C18.1239 21.8235 19.5073 20.515 19.7322 18.8447C19.879 17.7547 20 16.6376 20 15.5C20 14.3624 19.879 13.2453 19.7322 12.1553C19.5073 10.485 18.1239 9.17649 16.4403 9.09909C15.0237 9.03397 13.5847 9 12 9C10.4153 9 8.97627 9.03397 7.55966 9.09909C5.87613 9.17649 4.49269 10.485 4.26781 12.1553C4.12104 13.2453 4 14.3624 4 15.5C4 16.6376 4.12104 17.7547 4.26781 18.8447Z";
const SPARK: &str = "M7 1.2c.4 2.9 1.9 4.4 4.8 4.8-2.9.4-4.4 1.9-4.8 4.8C6.6 7.9 5.1 6.4 2.2 6 5.1 5.6 6.6 4.1 7 1.2Z";
const MAIL_RIGHT: &str = "M44.2255 5.76727H56.4051V41.0239C56.4051 43.148 54.683 44.8701 52.5589 44.8701H46.1486C45.8961 44.8701 45.646 44.8204 45.4127 44.7237C45.1794 44.6271 44.9674 44.4854 44.7888 44.3069C44.6102 44.1283 44.4686 43.9163 44.3719 43.683C44.2753 43.4497 44.2255 43.1996 44.2255 42.947V5.76727Z";
const MAIL_LEFT: &str = "M12.1796 5.76727H0V41.0239C0 43.148 1.72213 44.8701 3.84618 44.8701H10.2565C10.509 44.8701 10.7591 44.8204 10.9924 44.7237C11.2257 44.6271 11.4377 44.4854 11.6163 44.3069C11.7949 44.1283 11.9365 43.9163 12.0332 43.683C12.1298 43.4497 12.1796 43.1996 12.1796 42.947V5.76727Z";
const MAIL_FLAP: &str = "M10.0085 1.42778C7.43377 -0.736342 3.5924 -0.403647 1.42828 2.17105C-0.735843 4.74543 -0.403148 8.58681 2.17155 10.7512L26.5557 31.2479C27.0178 31.6362 27.602 31.8492 28.2056 31.8492C28.8091 31.8492 29.3934 31.6362 29.8554 31.2479L54.2396 10.7509C56.814 8.58681 57.1467 4.74543 54.9825 2.17073C52.8184 -0.403648 48.977 -0.736342 46.4027 1.42778L28.2054 16.724L10.0085 1.42778Z";
const NOTION: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";
const HUB: &str = "M18.164 7.93V5.084a2.198 2.198 0 001.267-1.978v-.067A2.2 2.2 0 0017.238.845h-.067a2.2 2.2 0 00-2.193 2.193v.067a2.196 2.196 0 001.252 1.973l.013.006v2.852a6.22 6.22 0 00-2.969 1.31l.012-.01-7.828-6.095A2.497 2.497 0 104.3 4.656l-.012.006 7.697 5.991a6.176 6.176 0 00-1.038 3.446c0 1.343.425 2.588 1.147 3.607l-.013-.02-2.342 2.343a1.968 1.968 0 00-.58-.095h-.002a2.033 2.033 0 102.033 2.033 1.978 1.978 0 00-.1-.595l.005.014 2.317-2.317a6.247 6.247 0 104.782-11.134l-.036-.005zm-.964 9.378a3.206 3.206 0 113.215-3.207v.002a3.206 3.206 0 01-3.207 3.207z";
const DRIVE: &str = "M12.01 1.485c-2.082 0-3.754.02-3.743.047.01.02 1.708 3.001 3.774 6.62l3.76 6.574h3.76c2.081 0 3.753-.02 3.742-.047-.005-.02-1.708-3.001-3.775-6.62l-3.76-6.574zm-4.76 1.73a789.828 789.861 0 0 0-3.63 6.319L0 15.868l1.89 3.298 1.885 3.297 3.62-6.335 3.618-6.33-1.88-3.287C8.1 4.704 7.255 3.22 7.25 3.214zm2.259 12.653-.203.348c-.114.198-.96 1.672-1.88 3.287a423.93 423.948 0 0 1-1.698 2.97c-.01.026 3.24.042 7.222.042h7.244l1.796-3.157c.992-1.734 1.85-3.23 1.906-3.323l.104-.167h-7.249z";
const PAY: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";
