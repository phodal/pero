//! Icons and card shadows for the Memory Panel preview.
//! Path paint is in window coordinates (`bounds.origin` plus the viewBox scale).

use gpui_kit::prelude::*;
use gpui_kit::*;

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

#[derive(Clone, Copy)]
pub(super) enum Mark {
    Edit,
    Pause,
    Play,
    Trash,
    Undo,
    Plus,
    Search,
    Close,
    Info,
}

pub(super) fn icon(mark: Mark, size: f32, color: u32, clean: bool) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint_mark(
                mark,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                size,
                color,
                clean,
                window,
            );
        },
    )
    .size(px(size))
    .into_any_element()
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
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn knob_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x00000029)).blur_radius(px(2.)),
        ]
    } else {
        vec![BoxShadow::new(px(0.), px(1.), hue(0x0000002e)).blur_radius(px(2.))]
    }
}

fn paint_mark(mark: Mark, ox: f32, oy: f32, size: f32, color: u32, clean: bool, window: &mut Window) {
    let vb = if clean { 16. } else { 14. };
    let s = size / vb;
    if clean {
        match mark {
            Mark::Edit => stroke(window, C_EDIT, ox, oy, s, 1.1, color),
            Mark::Pause => fill(window, C_PAUSE, ox, oy, s, color, false),
            Mark::Play => fill(window, C_PLAY, ox, oy, s, color, false),
            Mark::Trash => stroke(window, C_TRASH, ox, oy, s, 1.1, color),
            Mark::Undo => stroke(window, C_UNDO, ox, oy, s, 1.1, color),
            Mark::Plus => stroke(window, C_PLUS, ox, oy, s, 1.1, color),
            Mark::Search => stroke(window, C_SEARCH, ox, oy, s, 1.1, color),
            Mark::Close => stroke(window, C_CLOSE, ox, oy, s, 1.1, color),
            Mark::Info => fill(window, C_INFO, ox, oy, s, color, true),
        }
    } else {
        match mark {
            Mark::Edit => stroke(window, EDIT, ox, oy, s, 1.4, color),
            Mark::Pause => stroke(window, PAUSE, ox, oy, s, 1.6, color),
            Mark::Play => stroke(window, PLAY, ox, oy, s, 1.4, color),
            Mark::Trash => stroke(window, TRASH, ox, oy, s, 1.4, color),
            Mark::Undo => stroke(window, UNDO, ox, oy, s, 1.4, color),
            Mark::Plus => stroke(window, PLUS, ox, oy, s, 1.4, color),
            Mark::Search => stroke(window, SEARCH, ox, oy, s, 1.4, color),
            Mark::Close => stroke(window, CLOSE, ox, oy, s, 1.4, color),
            Mark::Info => {
                stroke(window, INFO_RING, ox, oy, s, 1.4, color);
                stroke(window, INFO_MARK, ox, oy, s, 1.6, color);
            }
        }
    }
}

fn stroke(window: &mut Window, d: &str, ox: f32, oy: f32, s: f32, width: f32, color: u32) {
    let mut path = PathBuilder::stroke(px((width * s).max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    trace(d, &mut path, ox, oy, s, s);
    if let Ok(built) = path.build() {
        window.paint_path(built, hue(color));
    }
}

fn fill(window: &mut Window, d: &str, ox: f32, oy: f32, s: f32, color: u32, even: bool) {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(opt) = &mut path.style {
        opt.fill_rule = if even { FillRule::EvenOdd } else { FillRule::NonZero };
    }
    trace(d, &mut path, ox, oy, s, s);
    if let Ok(built) = path.build() {
        window.paint_path(built, hue(color));
    }
}

const EDIT: &str = "M8.6 3.1 10.9 5.4M2.8 11.2l.5-2.6 6-6a1.2 1.2 0 0 1 1.7 0l.6.6a1.2 1.2 0 0 1 0 1.7l-6 6-2.8.3Z";
const PAUSE: &str = "M5.3 3.8v6.4M8.7 3.8v6.4";
const PLAY: &str = "M4.8 3.6v6.8a.4.4 0 0 0 .6.3l5.2-3.4a.4.4 0 0 0 0-.6L5.4 3.3a.4.4 0 0 0-.6.3Z";
const TRASH: &str = "M2.8 4.2h8.4M5.6 4.2V3a.8.8 0 0 1 .8-.8h1.2a.8.8 0 0 1 .8.8v1.2M3.9 4.2l.5 6.6a1 1 0 0 0 1 .9h3.2a1 1 0 0 0 1-.9l.5-6.6";
const UNDO: &str = "M4.6 2.8 2.4 5l2.2 2.2M2.6 5h5.6a3.2 3.2 0 0 1 0 6.4H6";
const PLUS: &str = "M7 3v8M3 7h8";
const SEARCH: &str = "M6.2 2.6a3.6 3.6 0 1 1 0 7.2 3.6 3.6 0 0 1 0-7.2M8.9 8.9l2.4 2.4";
const CLOSE: &str = "m4 4 6 6m0-6-6 6";
const INFO_RING: &str = "M7 1.8a5.2 5.2 0 1 1 0 10.4 5.2 5.2 0 0 1 0-10.4";
const INFO_MARK: &str = "M7 6.4v3M7 4.6v.01";

const C_EDIT: &str = "M9.8 3.7l2.5 2.5M3 13l.6-3 6.9-6.9a1.4 1.4 0 0 1 2 0l.4.4a1.4 1.4 0 0 1 0 2L6 12.4 3 13Z";
const C_PAUSE: &str = "M4.5 3.5a1 1 0 0 1 1-1h1a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-1a1 1 0 0 1-1-1v-9Zm4 0a1 1 0 0 1 1-1h1a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-1a1 1 0 0 1-1-1v-9Z";
const C_PLAY: &str = "M4.5 3.4v9.2a.9.9 0 0 0 1.37.77l7.4-4.6a.9.9 0 0 0 0-1.54l-7.4-4.6a.9.9 0 0 0-1.37.77Z";
const C_TRASH: &str = "M2.5 4.5h11M6.5 4.5V3.2a.7.7 0 0 1 .7-.7h1.6a.7.7 0 0 1 .7.7v1.3M4 4.5l.6 8a1.1 1.1 0 0 0 1.1 1h4.6a1.1 1.1 0 0 0 1.1-1l.6-8M6.8 7.2v3.6M9.2 7.2v3.6";
const C_UNDO: &str = "M5.5 3.5 3 6l2.5 2.5M3.2 6h6.3a3.5 3.5 0 0 1 0 7H7";
const C_PLUS: &str = "M8 3.5v9M3.5 8h9";
const C_SEARCH: &str = "M7.2 11.9a4.7 4.7 0 1 0 0-9.4 4.7 4.7 0 0 0 0 9.4ZM10.6 10.6l2.9 2.9";
const C_CLOSE: &str = "m4.5 4.5 7 7m0-7-7 7";
const C_INFO: &str = "M8 1.5a6.5 6.5 0 1 1 0 13 6.5 6.5 0 0 1 0-13Zm0 5.4a.6.6 0 0 0-.6.6v3.6a.6.6 0 0 0 1.2 0V7.5a.6.6 0 0 0-.6-.6Zm0-2.3a.8.8 0 1 0 0 1.6.8.8 0 0 0 0-1.6Z";

fn trace(d: &str, path: &mut PathBuilder, ox: f32, oy: f32, sx: f32, sy: f32) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = 0u8;
    let mut cx = 0f32;
    let mut cy = 0f32;
    let mut sx0 = 0f32;
    let mut sy0 = 0f32;
    let mut ctrl = (0f32, 0f32);
    let mut cubic = false;
    let mut quad = false;
    let map = |x: f32, y: f32| point(px(ox + x * sx), px(oy + y * sy));
    while i < b.len() {
        skip(b, &mut i);
        if i >= b.len() {
            break;
        }
        if is_cmd(b[i]) {
            cmd = b[i];
            i += 1;
        } else if cmd == 0 || cmd == b'Z' || cmd == b'z' {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        match cmd {
            b'M' | b'm' => {
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.move_to(map(x, y));
                cx = x;
                cy = y;
                sx0 = x;
                sy0 = y;
                cubic = false;
                quad = false;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.line_to(map(x, y));
                cx = x;
                cy = y;
                cubic = false;
                quad = false;
            }
            b'H' | b'h' => {
                let Some(x) = read_num(b, &mut i) else { break };
                let x = if rel { cx + x } else { x };
                path.line_to(map(x, cy));
                cx = x;
                cubic = false;
                quad = false;
            }
            b'V' | b'v' => {
                let Some(y) = read_num(b, &mut i) else { break };
                let y = if rel { cy + y } else { y };
                path.line_to(map(cx, y));
                cy = y;
                cubic = false;
                quad = false;
            }
            b'C' | b'c' => {
                let Some((x1, y1)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x2, y2)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.cubic_bezier_to(map(x, y), map(x1, y1), map(x2, y2));
                ctrl = (x2, y2);
                cubic = true;
                quad = false;
                cx = x;
                cy = y;
            }
            b'S' | b's' => {
                let Some((x2, y2)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                let c1 = if cubic { (2. * cx - ctrl.0, 2. * cy - ctrl.1) } else { (cx, cy) };
                path.cubic_bezier_to(map(x, y), map(c1.0, c1.1), map(x2, y2));
                ctrl = (x2, y2);
                cubic = true;
                quad = false;
                cx = x;
                cy = y;
            }
            b'Q' | b'q' | b'T' | b't' => {
                let q = if cmd == b'T' || cmd == b't' {
                    if quad { (2. * cx - ctrl.0, 2. * cy - ctrl.1) } else { (cx, cy) }
                } else {
                    let Some(q) = pair(b, &mut i, rel, cx, cy) else { break };
                    q
                };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                let c1 = (cx + (q.0 - cx) * 2. / 3., cy + (q.1 - cy) * 2. / 3.);
                let c2 = (x + (q.0 - x) * 2. / 3., y + (q.1 - y) * 2. / 3.);
                path.cubic_bezier_to(map(x, y), map(c1.0, c1.1), map(c2.0, c2.1));
                ctrl = q;
                cubic = false;
                quad = true;
                cx = x;
                cy = y;
            }
            b'A' | b'a' => {
                let Some(rx) = read_num(b, &mut i) else { break };
                let Some(ry) = read_num(b, &mut i) else { break };
                let Some(rot) = read_num(b, &mut i) else { break };
                let Some(large) = read_flag(b, &mut i) else { break };
                let Some(sweep) = read_flag(b, &mut i) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                if rx.abs() < 1e-4 || ry.abs() < 1e-4 {
                    path.line_to(map(x, y));
                } else {
                    path.arc_to(
                        point(px(rx.abs() * sx.abs()), px(ry.abs() * sy.abs())),
                        px(rot),
                        large,
                        sweep,
                        map(x, y),
                    );
                }
                cx = x;
                cy = y;
                cubic = false;
                quad = false;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx0;
                cy = sy0;
                cubic = false;
                quad = false;
                cmd = 0;
            }
            _ => break,
        }
    }
}

fn pair(b: &[u8], i: &mut usize, rel: bool, cx: f32, cy: f32) -> Option<(f32, f32)> {
    let x = read_num(b, i)?;
    let y = read_num(b, i)?;
    if rel { Some((cx + x, cy + y)) } else { Some((x, y)) }
}

fn skip(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b',' | b'\n' | b'\t' | b'\r') {
        *i += 1;
    }
}

fn is_cmd(c: u8) -> bool {
    matches!(
        c,
        b'M' | b'm'
            | b'L'
            | b'l'
            | b'H'
            | b'h'
            | b'V'
            | b'v'
            | b'C'
            | b'c'
            | b'S'
            | b's'
            | b'Q'
            | b'q'
            | b'T'
            | b't'
            | b'A'
            | b'a'
            | b'Z'
            | b'z'
    )
}

fn read_flag(b: &[u8], i: &mut usize) -> Option<bool> {
    skip(b, i);
    if *i >= b.len() {
        return None;
    }
    match b[*i] {
        b'0' => {
            *i += 1;
            Some(false)
        }
        b'1' => {
            *i += 1;
            Some(true)
        }
        _ => None,
    }
}

fn read_num(b: &[u8], i: &mut usize) -> Option<f32> {
    skip(b, i);
    if *i >= b.len() {
        return None;
    }
    let start = *i;
    if b[*i] == b'+' || b[*i] == b'-' {
        *i += 1;
    }
    let digits = *i;
    while *i < b.len() && b[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i < b.len() && b[*i] == b'.' {
        *i += 1;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
    }
    if *i == digits {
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
    std::str::from_utf8(&b[start..*i]).ok().and_then(|text| text.parse().ok())
}
