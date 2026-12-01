//! Marks and the Clean / Default skin for the Agent Ledger.
//!
//! Paths are the preview SVGs. Paint is in window coordinates. Fills use the
//! SVG nonzero rule.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::lanes::Look;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Doc,
    Undo,
    Redo,
    Lock,
    Github,
    Vercel,
    Stripe,
    Notion,
    Slack,
    Hubspot,
}

pub(super) fn glyph(mark: Mark, size: f32, current: u32, gray: bool) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint_mark(mark, bounds, current, gray, window),
    )
    .size(px(size))
    .flex_shrink_0()
}

fn paint_mark(mark: Mark, bounds: Bounds<Pixels>, current: u32, gray: bool, window: &mut Window) {
    let (vw, vh) = match mark {
        Mark::Doc => (16., 16.),
        Mark::Slack => (49.883, 49.877),
        _ => (24., 24.),
    };
    let bw = f32::from(bounds.size.width);
    let bh = f32::from(bounds.size.height);
    if bw < 1. || bh < 1. {
        return;
    }
    let s = (bw / vw).min(bh / vh);
    let ox = f32::from(bounds.origin.x) + (bw - vw * s) * 0.5;
    let oy = f32::from(bounds.origin.y) + (bh - vh * s) * 0.5;
    for part in parts(mark) {
        paint_part(*part, ox, oy, s, current, gray, window);
    }
}

fn tone(color: u32, gray: bool) -> u32 {
    if !gray {
        return color;
    }
    let r = ((color >> 24) & 255) as f32;
    let g = ((color >> 16) & 255) as f32;
    let b = ((color >> 8) & 255) as f32;
    let a = color & 255;
    let y = (0.2126 * r + 0.7152 * g + 0.0722 * b).round() as u32;
    (y << 24) | (y << 16) | (y << 8) | a
}

fn paint_part(part: Part, ox: f32, oy: f32, s: f32, current: u32, gray: bool, window: &mut Window) {
    let color = hue(tone(
        if part.color == 0 { current } else { part.color },
        gray,
    ));
    let map = |x: f32, y: f32| {
        point(
            px(ox + (part.tx + x * part.sx) * s),
            px(oy + (part.ty + y * part.sx) * s),
        )
    };
    let unit = part.sx * s;
    let mut path = if part.stroke > 0. {
        stroke(part.stroke * unit)
    } else {
        fill()
    };
    if part.w > 0. {
        round_rect(&mut path, &map, part.x, part.y, part.w, part.h, part.rx);
    } else if !part.d.is_empty() {
        trace(&mut path, part.d, &map, unit);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn fill() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(opt) = &mut path.style {
        opt.fill_rule = FillRule::NonZero;
    }
    path
}

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn round_rect(
    path: &mut PathBuilder,
    map: &impl Fn(f32, f32) -> Point<Pixels>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rx: f32,
) {
    let rx = rx.min(w * 0.5).min(h * 0.5);
    if rx <= 0. {
        path.move_to(map(x, y));
        path.line_to(map(x + w, y));
        path.line_to(map(x + w, y + h));
        path.line_to(map(x, y + h));
        path.close();
        return;
    }
    let c = rx * 0.55228475;
    path.move_to(map(x + rx, y));
    path.line_to(map(x + w - rx, y));
    path.cubic_bezier_to(
        map(x + w, y + rx),
        map(x + w - rx + c, y),
        map(x + w, y + rx - c),
    );
    path.line_to(map(x + w, y + h - rx));
    path.cubic_bezier_to(
        map(x + w - rx, y + h),
        map(x + w, y + h - rx + c),
        map(x + w - rx + c, y + h),
    );
    path.line_to(map(x + rx, y + h));
    path.cubic_bezier_to(
        map(x, y + h - rx),
        map(x + rx - c, y + h),
        map(x, y + h - rx + c),
    );
    path.line_to(map(x, y + rx));
    path.cubic_bezier_to(map(x + rx, y), map(x, y + rx - c), map(x + rx - c, y));
    path.close();
}

struct Pen {
    x: f32,
    y: f32,
    sx: f32,
    sy: f32,
    cx: f32,
    cy: f32,
    cubic: bool,
    quad: bool,
}

fn trace(path: &mut PathBuilder, d: &str, map: &impl Fn(f32, f32) -> Point<Pixels>, unit: f32) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = 0u8;
    let mut pen = Pen {
        x: 0.,
        y: 0.,
        sx: 0.,
        sy: 0.,
        cx: 0.,
        cy: 0.,
        cubic: false,
        quad: false,
    };
    while i < b.len() {
        i = skip(b, i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        } else if cmd == 0 {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        match cmd {
            b'Z' | b'z' => {
                path.close();
                pen.x = pen.sx;
                pen.y = pen.sy;
                pen.cubic = false;
                pen.quad = false;
                cmd = 0;
            }
            b'M' | b'm' => {
                let Some((x, y, n)) = pair(b, i) else { break };
                i = n;
                let (x, y) = if rel { (pen.x + x, pen.y + y) } else { (x, y) };
                path.move_to(map(x, y));
                pen.x = x;
                pen.y = y;
                pen.sx = x;
                pen.sy = y;
                pen.cubic = false;
                pen.quad = false;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some((x, y, n)) = pair(b, i) else { break };
                i = n;
                let (x, y) = if rel { (pen.x + x, pen.y + y) } else { (x, y) };
                path.line_to(map(x, y));
                pen.x = x;
                pen.y = y;
                pen.cubic = false;
                pen.quad = false;
            }
            b'H' | b'h' => {
                let Some((x, n)) = num(b, i) else { break };
                i = n;
                let x = if rel { pen.x + x } else { x };
                path.line_to(map(x, pen.y));
                pen.x = x;
                pen.cubic = false;
                pen.quad = false;
            }
            b'V' | b'v' => {
                let Some((y, n)) = num(b, i) else { break };
                i = n;
                let y = if rel { pen.y + y } else { y };
                path.line_to(map(pen.x, y));
                pen.y = y;
                pen.cubic = false;
                pen.quad = false;
            }
            b'C' | b'c' => {
                let Some((c1x, c1y, n)) = pair(b, i) else {
                    break;
                };
                let Some((c2x, c2y, n)) = pair(b, n) else {
                    break;
                };
                let Some((x, y, n)) = pair(b, n) else { break };
                i = n;
                let (c1x, c1y, c2x, c2y, x, y) = if rel {
                    (
                        pen.x + c1x,
                        pen.y + c1y,
                        pen.x + c2x,
                        pen.y + c2y,
                        pen.x + x,
                        pen.y + y,
                    )
                } else {
                    (c1x, c1y, c2x, c2y, x, y)
                };
                path.cubic_bezier_to(map(x, y), map(c1x, c1y), map(c2x, c2y));
                pen.cx = c2x;
                pen.cy = c2y;
                pen.x = x;
                pen.y = y;
                pen.cubic = true;
                pen.quad = false;
            }
            b'S' | b's' => {
                let Some((c2x, c2y, n)) = pair(b, i) else {
                    break;
                };
                let Some((x, y, n)) = pair(b, n) else { break };
                i = n;
                let (c1x, c1y) = if pen.cubic {
                    (2. * pen.x - pen.cx, 2. * pen.y - pen.cy)
                } else {
                    (pen.x, pen.y)
                };
                let (c2x, c2y, x, y) = if rel {
                    (pen.x + c2x, pen.y + c2y, pen.x + x, pen.y + y)
                } else {
                    (c2x, c2y, x, y)
                };
                path.cubic_bezier_to(map(x, y), map(c1x, c1y), map(c2x, c2y));
                pen.cx = c2x;
                pen.cy = c2y;
                pen.x = x;
                pen.y = y;
                pen.cubic = true;
                pen.quad = false;
            }
            b'Q' | b'q' => {
                let Some((cx, cy, n)) = pair(b, i) else { break };
                let Some((x, y, n)) = pair(b, n) else { break };
                i = n;
                let (cx, cy, x, y) = if rel {
                    (pen.x + cx, pen.y + cy, pen.x + x, pen.y + y)
                } else {
                    (cx, cy, x, y)
                };
                path.curve_to(map(x, y), map(cx, cy));
                pen.cx = cx;
                pen.cy = cy;
                pen.x = x;
                pen.y = y;
                pen.quad = true;
                pen.cubic = false;
            }
            b'T' | b't' => {
                let Some((x, y, n)) = pair(b, i) else { break };
                i = n;
                let (cx, cy) = if pen.quad {
                    (2. * pen.x - pen.cx, 2. * pen.y - pen.cy)
                } else {
                    (pen.x, pen.y)
                };
                let (x, y) = if rel { (pen.x + x, pen.y + y) } else { (x, y) };
                path.curve_to(map(x, y), map(cx, cy));
                pen.cx = cx;
                pen.cy = cy;
                pen.x = x;
                pen.y = y;
                pen.quad = true;
                pen.cubic = false;
            }
            b'A' | b'a' => {
                let Some((rx, n)) = num(b, i) else { break };
                let Some((ry, n)) = num(b, n) else { break };
                let Some((rot, n)) = num(b, n) else { break };
                let Some((large, n)) = flag(b, n) else { break };
                let Some((sweep, n)) = flag(b, n) else { break };
                let Some((x, n)) = num(b, n) else { break };
                let Some((y, n)) = num(b, n) else { break };
                i = n;
                let (x, y) = if rel { (pen.x + x, pen.y + y) } else { (x, y) };
                path.arc_to(
                    point(px(rx.abs() * unit), px(ry.abs() * unit)),
                    px(rot),
                    large,
                    sweep,
                    map(x, y),
                );
                pen.x = x;
                pen.y = y;
                pen.cubic = false;
                pen.quad = false;
            }
            _ => break,
        }
    }
}

fn skip(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && matches!(b[i], b' ' | b',' | b'\n' | b'\r' | b'\t') {
        i += 1;
    }
    i
}

fn num(b: &[u8], mut i: usize) -> Option<(f32, usize)> {
    i = skip(b, i);
    if i >= b.len() {
        return None;
    }
    let start = i;
    if b[i] == b'+' || b[i] == b'-' {
        i += 1;
    }
    let mut saw = false;
    while i < b.len() && b[i].is_ascii_digit() {
        saw = true;
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            saw = true;
            i += 1;
        }
    }
    if !saw {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let e = i;
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let digits = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == digits {
            i = e;
        }
    }
    let text = std::str::from_utf8(&b[start..i]).ok()?;
    Some((text.parse().ok()?, i))
}

fn pair(b: &[u8], i: usize) -> Option<(f32, f32, usize)> {
    let (x, i) = num(b, i)?;
    let (y, i) = num(b, i)?;
    Some((x, y, i))
}

fn flag(b: &[u8], mut i: usize) -> Option<(bool, usize)> {
    i = skip(b, i);
    if i >= b.len() {
        return None;
    }
    match b[i] {
        b'0' => Some((false, i + 1)),
        b'1' => Some((true, i + 1)),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct Part {
    d: &'static str,
    color: u32,
    stroke: f32,
    tx: f32,
    ty: f32,
    sx: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rx: f32,
}

const fn path(d: &'static str, color: u32, stroke: f32, tx: f32, ty: f32, sx: f32) -> Part {
    Part {
        d,
        color,
        stroke,
        tx,
        ty,
        sx,
        x: 0.,
        y: 0.,
        w: 0.,
        h: 0.,
        rx: 0.,
    }
}

const fn rect(x: f32, y: f32, w: f32, h: f32, rx: f32, color: u32, stroke: f32) -> Part {
    Part {
        d: "",
        color,
        stroke,
        tx: 0.,
        ty: 0.,
        sx: 1.,
        x,
        y,
        w,
        h,
        rx,
    }
}

const DOC: &[Part] = &[
    rect(2., 1.8, 12., 12.4, 2.6, 0, 1.3),
    path("M5 5.4h6M5 8h6M5 10.6h3.6", 0, 1.3, 0., 0., 1.),
];
const UNDO: &[Part] = &[path(
    "M4 7H15C18.3137 7 21 9.68629 21 13C21 16.3137 18.3137 19 15 19H8M8 3L4 7L8 11",
    0,
    1.8,
    0.,
    0.,
    1.,
)];
const REDO: &[Part] = &[path(
    "M20 7H9C5.68629 7 3 9.68629 3 13C3 16.3137 5.68629 19 9 19H16M16 3L20 7L16 11",
    0,
    1.8,
    0.,
    0.,
    1.,
)];
const LOCK: &[Part] = &[path(
    "M4.26781 18.8447C4.49269 20.515 5.87613 21.8235 7.55966 21.9009C8.97627 21.966 10.4153 22 12 22C13.5847 22 15.0237 21.966 16.4403 21.9009C18.1239 21.8235 19.5073 20.515 19.7322 18.8447C19.879 17.7547 20 16.6376 20 15.5C20 14.3624 19.879 13.2453 19.7322 12.1553C19.5073 10.485 18.1239 9.17649 16.4403 9.09909C15.0237 9.03397 13.5847 9 12 9C10.4153 9 8.97627 9.03397 7.55966 9.09909C5.87613 9.17649 4.49269 10.485 4.26781 12.1553C4.12104 13.2453 4 14.3624 4 15.5C4 16.6376 4.12104 17.7547 4.26781 18.8447ZM7.5 9V6.5C7.5 4.01472 9.51472 2 12 2C14.4853 2 16.5 4.01472 16.5 6.5V9",
    0,
    1.8,
    0.,
    0.,
    1.,
)];
const GITHUB: &[Part] = &[path(
    "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12z",
    0,
    0.,
    0.,
    0.,
    1.,
)];
const VERCEL: &[Part] = &[path("M24 22.525H0l12-21.05 12 21.05z", 0, 0., 0., 0., 1.)];
const STRIPE: &[Part] = &[
    rect(0., 0., 24., 24., 6., 0x635bffff, 0.),
    path(
        "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z",
        0xffffffff,
        0.,
        5.,
        5.,
        0.5833,
    ),
];
const NOTION: &[Part] = &[path(
    "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z",
    0,
    0.,
    0.,
    0.,
    1.,
)];
const HUBSPOT: &[Part] = &[path(
    "M18.164 7.93V5.084a2.198 2.198 0 001.267-1.978v-.067A2.2 2.2 0 0017.238.845h-.067a2.2 2.2 0 00-2.193 2.193v.067a2.196 2.196 0 001.252 1.973l.013.006v2.852a6.22 6.22 0 00-2.969 1.31l.012-.01-7.828-6.095A2.497 2.497 0 104.3 4.656l-.012.006 7.697 5.991a6.176 6.176 0 00-1.038 3.446c0 1.343.425 2.588 1.147 3.607l-.013-.02-2.342 2.343a1.968 1.968 0 00-.58-.095h-.002a2.033 2.033 0 102.033 2.033 1.978 1.978 0 00-.1-.595l.005.014 2.317-2.317a6.247 6.247 0 104.782-11.134l-.036-.005zm-.964 9.378a3.206 3.206 0 113.215-3.207v.002a3.206 3.206 0 01-3.207 3.207z",
    0xff7a59ff,
    0.,
    0.,
    0.,
    1.,
)];
const SLACK: &[Part] = &[
    path(
        "M18.3549 10.4784C15.4713 10.4784 13.1157 8.12279 13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V10.4784H18.3549Z",
        0x36c5f0ff,
        0.,
        0.,
        0.,
        1.,
    ),
    path(
        "M18.3575 13.12C21.2411 13.12 23.5967 15.4756 23.5967 18.3592C23.5967 21.2428 21.2411 23.5984 18.3575 23.5984H5.2392C2.35561 23.5984 0 21.2428 0 18.3592C0 15.4756 2.35561 13.12 5.2392 13.12H18.3575Z",
        0x36c5f0ff,
        0.,
        0.,
        0.,
        1.,
    ),
    path(
        "M13.1244 18.3592C13.1244 15.4756 15.48 13.12 18.3636 13.12C21.2472 13.12 23.6028 15.4756 23.6028 18.3592C23.6028 21.2428 21.2472 23.5984 18.3636 23.5984H13.1244V18.3592Z",
        0x2eb67dff,
        0.,
        26.28,
        0.,
        1.,
    ),
    path(
        "M10.4785 18.3575C10.4785 21.2411 8.12286 23.5967 5.23927 23.5967C2.35568 23.5967 7.4362e-05 21.2411 7.4362e-05 18.3575V5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0C8.12286 0 10.4785 2.35561 10.4785 5.2392V18.3575Z",
        0x2eb67dff,
        0.,
        26.28,
        0.,
        1.,
    ),
    path(
        "M10.4784 5.2392C10.4784 8.12279 8.12279 10.4784 5.2392 10.4784C2.35561 10.4784 0 8.12279 0 5.2392C0 2.35561 2.35561 0 5.2392 0H10.4784V5.2392Z",
        0xe01e5aff,
        0.,
        0.,
        26.28,
        1.,
    ),
    path(
        "M13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V18.3575C23.5941 21.2411 21.2385 23.5967 18.3549 23.5967C15.4713 23.5967 13.1157 21.2411 13.1157 18.3575V5.2392Z",
        0xe01e5aff,
        0.,
        0.,
        26.28,
        1.,
    ),
    path(
        "M5.23927 13.1157C8.12286 13.1157 10.4785 15.4713 10.4785 18.3549C10.4785 21.2385 8.12286 23.5941 5.23927 23.5941C2.35568 23.5941 7.4362e-05 21.2385 7.4362e-05 18.3549V13.1157H5.23927Z",
        0xecb22eff,
        0.,
        26.28,
        26.28,
        1.,
    ),
    path(
        "M5.23927 10.4784C2.35568 10.4784 7.4362e-05 8.12279 7.4362e-05 5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0H18.3576C21.2412 0 23.5968 2.35561 23.5968 5.2392C23.5968 8.12279 21.2412 10.4784 18.3576 10.4784H5.23927Z",
        0xecb22eff,
        0.,
        26.28,
        26.28,
        1.,
    ),
];

fn parts(mark: Mark) -> &'static [Part] {
    match mark {
        Mark::Doc => DOC,
        Mark::Undo => UNDO,
        Mark::Redo => REDO,
        Mark::Lock => LOCK,
        Mark::Github => GITHUB,
        Mark::Vercel => VERCEL,
        Mark::Stripe => STRIPE,
        Mark::Notion => NOTION,
        Mark::Slack => SLACK,
        Mark::Hubspot => HUBSPOT,
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) tray: Hsla,
    pub(super) card: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) line: Hsla,
    pub(super) fill: Hsla,
    pub(super) hover: Hsla,
    pub(super) undo_bg: Hsla,
    pub(super) also_bg: Hsla,
    pub(super) also_chip: Hsla,
    pub(super) also_fg: Hsla,
    pub(super) kept_bg: Hsla,
    pub(super) kept_chip: Hsla,
    pub(super) kept_fg: Hsla,
    pub(super) strike: Hsla,
    pub(super) act_preview: Hsla,
    pub(super) logo: u32,
    pub(super) accent_c: u32,
    pub(super) ink_c: u32,
    pub(super) also_c: u32,
    pub(super) kept_c: u32,
    pub(super) shadow: Vec<BoxShadow>,
    pub(super) lift: Vec<BoxShadow>,
    pub(super) row: f32,
    pub(super) py: f32,
    pub(super) icon: f32,
    pub(super) icon_r: f32,
    pub(super) svg: f32,
    pub(super) row_r: f32,
    pub(super) panel_r: f32,
    pub(super) panel_p: f32,
    pub(super) font: f32,
    pub(super) title: FontWeight,
    pub(super) action: FontWeight,
    pub(super) sum_w: FontWeight,
    pub(super) sum: f32,
    pub(super) sum_lh: f32,
    pub(super) agent: f32,
    pub(super) change: f32,
    pub(super) change_lh: f32,
    pub(super) time: f32,
    pub(super) time_lh: f32,
    pub(super) flag: f32,
    pub(super) flag_h: f32,
    pub(super) flag_r: f32,
    pub(super) flag_px: f32,
    pub(super) flag_gap: f32,
    pub(super) act_h: f32,
    pub(super) act_font: f32,
    pub(super) act_r: f32,
    pub(super) act_gap: f32,
    pub(super) act_pl: f32,
    pub(super) act_pr: f32,
    pub(super) act_right: f32,
    pub(super) end_min: f32,
    pub(super) sep: f32,
    pub(super) sep_y: f32,
    pub(super) sep_h: f32,
    pub(super) strike_h: f32,
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            tray: hue(0xffffffff),
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            fill: hue(0x0000000f),
            hover: hue(0x00000004),
            undo_bg: hue(0x0060e20f),
            also_bg: hue(0x0060e20b),
            also_chip: hue(0x0060e217),
            also_fg: hue(0x0070d6ff),
            kept_bg: hue(0xff9c0014),
            kept_chip: hue(0xff9c0026),
            kept_fg: hue(0xb25e00ff),
            strike: hue(0x00000073),
            act_preview: hue(0x0060e217),
            logo: 0x000000ff,
            accent_c: 0x0060e2c3,
            ink_c: 0x000000e0,
            also_c: 0x0070d6ff,
            kept_c: 0xb25e00ff,
            shadow: vec![
                shade(0., 0., 0., 0.5, 0x0000000f),
                shade(0., 1., 1., -1., 0x0000001a),
                shade(0., 1., 2., 0., 0x0000000d),
            ],
            lift: vec![],
            row: 56.,
            py: 9.,
            icon: 28.,
            icon_r: 7.,
            svg: 14.,
            row_r: 7.,
            panel_r: 10.,
            panel_p: 4.,
            font: 13.,
            title: FontWeight::MEDIUM,
            action: FontWeight::MEDIUM,
            sum_w: FontWeight::MEDIUM,
            sum: 12.,
            sum_lh: 16.,
            agent: 13.,
            change: 12.,
            change_lh: 17.,
            time: 12.,
            time_lh: 16.,
            flag: 11.5,
            flag_h: 20.,
            flag_r: 5.,
            flag_px: 7.,
            flag_gap: 4.,
            act_h: 24.,
            act_font: 12.,
            act_r: 6.,
            act_gap: 5.,
            act_pl: 7.,
            act_pr: 7.,
            act_right: -6.,
            end_min: 108.,
            sep: 50.,
            sep_y: -0.25,
            sep_h: 0.5,
            strike_h: 1.,
        }
    } else {
        Skin {
            clean,
            tray: hue(0xf0f0f0ff),
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xc2c2c2ff),
            line: hue(0xf0f0f0ff),
            fill: hue(0x0000000d),
            hover: hue(0xfafafaff),
            undo_bg: hue(0xf2f6ffff),
            also_bg: hue(0xf5f8ffff),
            also_chip: hue(0xe3f3ffff),
            also_fg: hue(0x0190feff),
            kept_bg: hue(0xfff7eeff),
            kept_chip: hue(0xffecd6ff),
            kept_fg: hue(0xb25e00ff),
            strike: hue(0x8a8a8aff),
            act_preview: hue(0xffffffff),
            logo: 0x171717ff,
            accent_c: 0x4fb0feff,
            ink_c: 0x171717ff,
            also_c: 0x0190feff,
            kept_c: 0xb25e00ff,
            shadow: vec![
                shade(0., 0., 0., 1., 0xecececff),
                shade(0., 1., 2., 0., 0x0000000a),
            ],
            lift: vec![
                shade(0., 0., 0., 1., 0xe2e2e2ff),
                shade(0., 2., 6., 0., 0x00000014),
            ],
            row: 62.,
            py: 10.,
            icon: 32.,
            icon_r: 9.,
            svg: 16.,
            row_r: 11.,
            panel_r: 16.,
            panel_p: 6.,
            font: 14.,
            title: FontWeight::SEMIBOLD,
            action: FontWeight::SEMIBOLD,
            sum_w: FontWeight::SEMIBOLD,
            sum: 13.,
            sum_lh: 18.,
            agent: 13.,
            change: 13.,
            change_lh: 19.,
            time: 13.,
            time_lh: 18.,
            flag: 12.5,
            flag_h: 24.,
            flag_r: 999.,
            flag_px: 10.,
            flag_gap: 5.,
            act_h: 28.,
            act_font: 13.,
            act_r: 999.,
            act_gap: 6.,
            act_pl: 9.,
            act_pr: 11.,
            act_right: -4.,
            end_min: 120.,
            sep: 54.,
            sep_y: 0.,
            sep_h: 1.,
            strike_h: 1.5,
        }
    }
}
