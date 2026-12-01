//! Folder artwork and the Agent Finder window.
//! Paths are in a 64×64 or 24×24 box. Paint adds `bounds.origin`.
use super::agent_finder::{
    commas, file_state, folder_line, layout_at, listing, lookup, menu_of, money, pace_value,
    plural, rows, status_name, tally, AgentFinderState, Node, FILES, SUB, TITLE,
};
use super::gallery::Gallery;
use crate::look::Look;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;
pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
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
/// `cubic-bezier(0.32, 0.72, 0.24, 1)` — pop, look, menu, content, progress.
pub(super) fn ease_finder(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}
/// CSS `ease`, used by the Quick Look dim.
pub(super) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}
/// CSS `ease-in-out`, used by the pixel stamp and the indeterminate bar.
pub(super) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}
pub(super) struct Skin {
    pub clean: bool,
    pub font: &'static str,
    pub window: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub line: Hsla,
    pub hair: Hsla,
    pub zebra: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub icon_on: Hsla,
    pub back: Hsla,
    pub top: Hsla,
    pub bottom: Hsla,
    pub edge: Hsla,
    pub stamp: Hsla,
    pub stamp_light: Hsla,
    pub running: Hsla,
    pub track: Hsla,
    pub waiting: Hsla,
    pub failed: Hsla,
    pub done: Hsla,
    pub failed_ink: Hsla,
    pub bad_bg: Hsla,
    pub code: Hsla,
    pub dim: Hsla,
    pub page_top: Hsla,
    pub page: Hsla,
    pub page_ink: Hsla,
    pub fold: Hsla,
    pub disabled: Hsla,
    pub doc_ink: Hsla,
    pub title: FontWeight,
    pub head: FontWeight,
    pub window_r: f32,
    pub control_r: f32,
    pub view_r: f32,
    pub name_r: f32,
    pub name_px: f32,
    pub row_r: f32,
    pub look_r: f32,
    pub pre_r: f32,
    pub menu_r: f32,
    pub item_r: f32,
    pub search_px: f32,
    pub shadow: Vec<BoxShadow>,
    pub pop: Vec<BoxShadow>,
    pub raised: Vec<BoxShadow>,
}
pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let mut skin = Skin {
        clean,
        font: "-apple-system",
        window: hue(0xffffffff),
        ink: hue(0x000000d9),
        text: hue(0x00000099),
        muted: hue(0x0000006b),
        line: hue(0x0000001a),
        hair: hue(0x0000000f),
        zebra: hue(0x00000007),
        hover: hue(0x0000000d),
        accent: hue(0x0a64d6ff),
        on_accent: hue(0xffffffff),
        icon_on: hue(0x00000012),
        back: hue(0x3d9be9ff),
        top: hue(0x7ccbfaff),
        bottom: hue(0x4fb2f2ff),
        edge: hue(0xb6e3fdff),
        stamp: hue(0x2f88d2ff),
        stamp_light: hue(0xffffff73),
        running: hue(0x0a84ffff),
        track: hue(0x0000001a),
        waiting: hue(0xff9f0aff),
        failed: hue(0xff453aff),
        done: hue(0x30d158ff),
        failed_ink: hue(0xd72400ff),
        bad_bg: hue(0xf52b0012),
        code: hue(0x00000009),
        dim: hue(0x0000001f),
        page_top: hue(0xecececff),
        page: hue(0xf5f5f5ff),
        page_ink: hue(0xb6b6b6ff),
        fold: hue(0xe4e4e4ff),
        disabled: hue(0x00000038),
        doc_ink: hue(0x1d1d1fff),
        title: FontWeight::SEMIBOLD,
        head: FontWeight::MEDIUM,
        window_r: 14.,
        control_r: 7.,
        view_r: 5.,
        name_r: 4.,
        name_px: 5.,
        row_r: 5.,
        look_r: 12.,
        pre_r: 8.,
        menu_r: 12.,
        item_r: 8.,
        search_px: 9.,
        shadow: vec![
            shade(0., 0., 0., 0.5, 0x0000000f),
            shade(0., 1., 1., -1., 0x0000001a),
            shade(0., 1., 2., 0., 0x0000000d),
        ],
        pop: vec![
            shade(0., 0., 0., 0.5, 0x0000001a),
            shade(0., 18., 40., -12., 0x00000047),
            shade(0., 2., 6., 0., 0x0000000f),
        ],
        raised: vec![
            shade(0., 0., 0., 0.5, 0x00000014),
            shade(0., 1., 2., 0., 0x0000001f),
        ],
    };
    if !clean {
        skin.font = "Inter";
        skin.ink = hue(0x171717ff);
        skin.text = hue(0x6b6b6bff);
        skin.muted = hue(0x8a8a8aff);
        skin.line = hue(0xecececff);
        skin.title = FontWeight(650.);
        skin.head = FontWeight::SEMIBOLD;
        skin.window_r = 16.;
        skin.control_r = 999.;
        skin.view_r = 999.;
        skin.name_r = 999.;
        skin.name_px = 7.;
        skin.row_r = 8.;
        skin.look_r = 16.;
        skin.pre_r = 10.;
        skin.menu_r = 14.;
        skin.item_r = 999.;
        skin.search_px = 12.;
        skin.shadow = vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
        ];
        skin.pop = vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 16., 32., -12., 0x00000033),
        ];
    }
    skin
}
pub(super) fn status_color(kind: u8, sk: &Skin) -> Hsla {
    match kind {
        0 => sk.running,
        1 => sk.waiting,
        2 => sk.done,
        3 => sk.failed,
        _ => sk.muted,
    }
}
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}
fn at(ox: f32, oy: f32, s: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x * s), px(oy + y * s))
}
fn cub(
    path: &mut PathBuilder,
    p: impl Fn(f32, f32) -> Point<Pixels>,
    x: f32,
    y: f32,
    c1x: f32,
    c1y: f32,
    c2x: f32,
    c2y: f32,
) {
    path.cubic_bezier_to(p(x, y), p(c1x, c1y), p(c2x, c2y));
}
fn rrect(
    path: &mut PathBuilder,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    path.move_to(p(x + r, y));
    path.line_to(p(x + w - r, y));
    cub(path, p, x + w, y + r, x + w - k, y, x + w, y + k);
    path.line_to(p(x + w, y + h - r));
    cub(
        path,
        p,
        x + w - r,
        y + h,
        x + w,
        y + h - k,
        x + w - k,
        y + h,
    );
    path.line_to(p(x + r, y + h));
    cub(path, p, x, y + h - r, x + k, y + h, x, y + h - k);
    path.line_to(p(x, y + r));
    cub(path, p, x + r, y, x, y + k, x + k, y);
    path.close();
}
fn disc(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    if r <= 0.2 {
        return;
    }
    let k = r * 0.552_284_8;
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    let mut path = PathBuilder::fill();
    path.move_to(p(cx + r, cy));
    cub(&mut path, &p, cx, cy + r, cx + r, cy + k, cx + k, cy + r);
    cub(&mut path, &p, cx - r, cy, cx - k, cy + r, cx - r, cy + k);
    cub(&mut path, &p, cx, cy - r, cx - r, cy - k, cx - k, cy - r);
    cub(&mut path, &p, cx + r, cy, cx + k, cy - r, cx + r, cy - k);
    path.close();
    paint(path, color, window);
}
/// Nine-bit folder stamp. Same mixer as the web preview.
pub(super) fn stamp_bits(id: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for ch in id.chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for i in 0..64u32 {
        let n = (t >> (i % 26)) & 63;
        let mut bits = [false; 9];
        let mut count = 0u8;
        for e in 0..3u32 {
            let a = (n >> (e * 2)) & 1 == 1;
            let b = (n >> (e * 2 + 1)) & 1 == 1;
            let o = (e * 3) as usize;
            bits[o] = a;
            bits[o + 1] = b;
            bits[o + 2] = a;
            count += u8::from(a) + u8::from(b) + u8::from(a);
        }
        if count >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}
fn pixel_wave(t: f32) -> f32 {
    let t = t.rem_euclid(1.);
    let (u, from, to) = if t < 0.5 {
        (ease_io(t / 0.5), 1., 0.25)
    } else {
        (ease_io((t - 0.5) / 0.5), 0.25, 1.)
    };
    from + (to - from) * u
}
fn stamp_alpha(ms: f32, index: usize) -> f32 {
    const DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
    let t = ms - DELAY[index];
    if t < 0. {
        1.
    } else {
        pixel_wave(t / 1200.)
    }
}
fn folder_back(path: &mut PathBuilder, p: &impl Fn(f32, f32) -> Point<Pixels>) {
    path.move_to(p(6., 13.5));
    cub(path, p, 9.5, 10., 6., 11.6, 7.6, 10.);
    path.line_to(p(23.7, 10.));
    cub(path, p, 26.3, 11.1, 24.7, 10., 25.6, 10.4);
    path.line_to(p(28.9, 13.8));
    cub(path, p, 31.5, 14.9, 29.6, 14.5, 30.5, 14.9);
    path.line_to(p(54.5, 14.9));
    cub(path, p, 58., 18.4, 56.4, 14.9, 58., 16.5);
    path.line_to(p(58., 50.));
    cub(path, p, 54.5, 53.5, 58., 51.9, 56.4, 53.5);
    path.line_to(p(9.5, 53.5));
    cub(path, p, 6., 50., 7.6, 53.5, 6., 51.9);
    path.line_to(p(6., 13.5));
    path.close();
}
fn folder_front(path: &mut PathBuilder, p: &impl Fn(f32, f32) -> Point<Pixels>) {
    path.move_to(p(5., 21.8));
    cub(path, p, 8.5, 18.3, 5., 19.9, 6.6, 18.3);
    path.line_to(p(55.5, 18.3));
    cub(path, p, 59., 21.8, 57.4, 18.3, 59., 19.9);
    path.line_to(p(59., 50.5));
    cub(path, p, 55.5, 54., 59., 52.4, 57.4, 54.);
    path.line_to(p(8.5, 54.));
    cub(path, p, 5., 50.5, 6.6, 54., 5., 52.4);
    path.line_to(p(5., 21.8));
    path.close();
}
struct FolderInk {
    back: Hsla,
    top: Hsla,
    bottom: Hsla,
    edge: Hsla,
    stamp: Hsla,
    light: Hsla,
}
fn paint_folder(
    id: &str,
    bounds: Bounds<Pixels>,
    busy: bool,
    ms: f32,
    ink: &FolderInk,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let side = bounds.size.width.as_f32();
    let s = side / 64.;
    let p = |x: f32, y: f32| at(ox, oy, s, x, y);
    let small = side < 32.;
    if !small {
        let mut shadow = PathBuilder::fill();
        let q = |x: f32, y: f32| at(ox, oy + s, s, x, y);
        folder_front(&mut shadow, &q);
        paint(shadow, hue(0x0000001f), window);
    }
    let mut back = PathBuilder::fill();
    folder_back(&mut back, &p);
    paint(back, ink.back, window);
    let mut front = PathBuilder::fill();
    folder_front(&mut front, &p);
    if let Ok(path) = front.build() {
        window.paint_path(
            path,
            linear_gradient(
                180.,
                linear_color_stop(ink.top, 0.),
                linear_color_stop(ink.bottom, 1.),
            ),
        );
    }
    let mut edge = pen(s.max(0.6));
    edge.move_to(p(8.5, 18.8));
    edge.line_to(p(55.5, 18.8));
    paint(edge, ink.edge.opacity(0.7), window);
    if small {
        return;
    }
    let bits = stamp_bits(id);
    for i in 0..9 {
        if !bits[i] {
            continue;
        }
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        let x = 24.5 + col * 5.5;
        let y = 27.5 + row * 5.5;
        let alpha = if busy { stamp_alpha(ms, i) } else { 1. };
        let mut light = PathBuilder::fill();
        rrect(&mut light, &p, x, y + 0.6, 4., 4., 1.);
        paint(light, ink.light.opacity(alpha), window);
        let mut cell = PathBuilder::fill();
        rrect(&mut cell, &p, x, y, 4., 4., 1.);
        paint(cell, ink.stamp.opacity(alpha), window);
    }
}
fn page_path(path: &mut PathBuilder, p: &impl Fn(f32, f32) -> Point<Pixels>) {
    path.move_to(p(13.4, 4.6));
    path.line_to(p(37.1, 4.6));
    cub(path, p, 38.4, 5.1, 37.6, 4.6, 38.1, 4.8);
    path.line_to(p(51.9, 18.6));
    cub(path, p, 52.5, 20., 52.3, 19., 52.5, 19.5);
    path.line_to(p(52.5, 57.5));
    cub(path, p, 50.6, 59.4, 52.5, 58.55, 51.65, 59.4);
    path.line_to(p(13.4, 59.4));
    cub(path, p, 11.5, 57.5, 12.35, 59.4, 11.5, 58.35);
    path.line_to(p(11.5, 6.5));
    cub(path, p, 13.4, 4.6, 11.5, 5.45, 12.35, 4.6);
    path.close();
}
fn paint_page(
    logo: u8,
    bounds: Bounds<Pixels>,
    page: Hsla,
    page_top: Hsla,
    fold: Hsla,
    ink: Hsla,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let side = bounds.size.width.as_f32();
    let s = side / 64.;
    let p = |x: f32, y: f32| at(ox, oy, s, x, y);
    if side >= 32. {
        let q = |x: f32, y: f32| at(ox, oy + 0.7 * s, s, x, y);
        let mut shadow = PathBuilder::fill();
        page_path(&mut shadow, &q);
        paint(shadow, hue(0x00000033), window);
    }
    let mut sheet = PathBuilder::fill();
    page_path(&mut sheet, &p);
    if let Ok(path) = sheet.build() {
        window.paint_path(
            path,
            linear_gradient(
                180.,
                linear_color_stop(page_top, 0.),
                linear_color_stop(page, 0.35),
            ),
        );
    }
    let mut dog = PathBuilder::fill();
    dog.move_to(p(37.9, 4.9));
    dog.line_to(p(52.2, 19.2));
    dog.line_to(p(43.3, 19.2));
    cub(&mut dog, &p, 38.5, 14.4, 40.6, 19.2, 38.5, 17.1);
    dog.close();
    paint(dog, fold, window);
    if side < 32. {
        return;
    }
    let logo_side = side * 0.28;
    paint_logo(
        logo,
        ox + side * 0.5 - logo_side * 0.5,
        oy + side * 0.49 - logo_side * 0.5,
        logo_side,
        ink,
        window,
    );
}
fn paint_logo(kind: u8, ox: f32, oy: f32, side: f32, ink: Hsla, window: &mut Window) {
    let s = side / 24.;
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    match kind {
        0 => {
            let mut path = PathBuilder::fill();
            path.move_to(p(12., 2.2));
            cub(&mut path, &p, 20., 10.4, 12.6, 6.8, 15.2, 9.4);
            cub(&mut path, &p, 12., 18.6, 15.2, 11.4, 12.6, 14.);
            cub(&mut path, &p, 4., 10.4, 11.4, 14., 8.8, 11.4);
            cub(&mut path, &p, 12., 2.2, 8.8, 9.4, 11.4, 6.8);
            path.close();
            paint(path, hue(0xd97757ff), window);
        }
        1 => {
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6. - std::f32::consts::FRAC_PI_2;
                disc(
                    window,
                    ox,
                    oy,
                    12. * s + 4.2 * s * a.cos(),
                    12. * s + 4.2 * s * a.sin(),
                    3. * s,
                    ink,
                );
            }
            disc(window, ox, oy, 12. * s, 12. * s, 2.2 * s, ink);
        }
        2 => {
            star(window, ox, oy, 12. * s, 12. * s, 8.2 * s, hue(0x1c69ffff));
            star(window, ox, oy, 13.2 * s, 11. * s, 4.4 * s, hue(0xb04dffff));
        }
        3 => {
            let mut path = pen(1.7 * s);
            path.move_to(p(7., 4.));
            path.line_to(p(7., 20.));
            path.move_to(p(7., 6.));
            path.line_to(p(17., 18.));
            path.move_to(p(17., 4.));
            path.line_to(p(17., 20.));
            paint(path, ink, window);
        }
        4 => {
            disc(window, ox, oy, 12. * s, 12. * s, 8.4 * s, ink);
            disc(window, ox, oy, 9.1 * s, 10.6 * s, 1.35 * s, hue(0xffffffff));
            disc(
                window,
                ox,
                oy,
                14.9 * s,
                10.6 * s,
                1.35 * s,
                hue(0xffffffff),
            );
        }
        5 => {
            for (x0, y0, x1, y1, color) in [
                (5., 9., 12., 9., 0x36c5f0ff),
                (15., 4., 15., 11., 0x2eb67dff),
                (9., 13., 9., 20., 0xe01e5aff),
                (12., 15., 19., 15., 0xecb22eff),
            ] {
                let mut bar = pen(3. * s);
                bar.move_to(p(x0, y0));
                bar.line_to(p(x1, y1));
                paint(bar, hue(color), window);
            }
        }
        6 => {
            let mut tile = PathBuilder::fill();
            rrect(&mut tile, &p, 4., 4., 16., 16., 4.);
            paint(tile, hue(0x5e6ad2ff), window);
            let mut cut = pen(1.8 * s);
            cut.move_to(p(9., 8.));
            cut.line_to(p(9., 16.));
            cut.line_to(p(16., 16.));
            paint(cut, hue(0xffffffff), window);
        }
        7 => {
            let mut tile = PathBuilder::fill();
            rrect(&mut tile, &p, 2.5, 4., 19., 16., 3.5);
            paint(tile, hue(0x1d1d1fff), window);
            let mut cmd = pen(1.6 * s);
            cmd.move_to(p(7., 9.5));
            cmd.line_to(p(10., 12.));
            cmd.line_to(p(7., 14.5));
            cmd.move_to(p(12.5, 15.));
            cmd.line_to(p(17., 15.));
            paint(cmd, hue(0xffffffff), window);
        }
        _ => {
            let mut ring = pen(1.6 * s);
            let k = 8. * s * 0.552_284_8;
            ring.move_to(p(20., 12.));
            cub(&mut ring, &p, 12., 20., 20., 12. + k / s, 12. + k / s, 20.);
            cub(&mut ring, &p, 4., 12., 12. - k / s, 20., 4., 12. + k / s);
            cub(&mut ring, &p, 12., 4., 4., 12. - k / s, 12. - k / s, 4.);
            cub(&mut ring, &p, 20., 12., 12. + k / s, 4., 20., 12. - k / s);
            ring.move_to(p(4., 12.));
            ring.line_to(p(20., 12.));
            ring.move_to(p(12., 4.));
            cub(&mut ring, &p, 12., 20., 9.2, 8., 9.2, 16.);
            paint(ring, hue(0x0a84ffff), window);
        }
    }
}
fn star(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    for i in 0..8 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 8.;
        let rad = if i % 2 == 0 { r } else { r * 0.38 };
        let pt = point(px(ox + cx + rad * a.cos()), px(oy + cy + rad * a.sin()));
        if i == 0 {
            path.move_to(pt);
        } else {
            path.line_to(pt);
        }
    }
    path.close();
    paint(path, color, window);
}
#[derive(Clone, Copy)]
pub(super) enum Glyph {
    Back,
    Forward,
    Down,
    Grid,
    List,
    Search,
    Close,
    Eye,
    Info,
    Pause,
    Play,
    Again,
    Duplicate,
    Trash,
}
pub(super) fn folder(id: &str, _size: f32, busy: bool, ms: f32, sk: &Skin) -> AnyElement {
    let id = id.to_string();
    let ink = FolderInk {
        back: sk.back,
        top: sk.top,
        bottom: sk.bottom,
        edge: sk.edge,
        stamp: sk.stamp,
        light: sk.stamp_light,
    };
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_folder(&id, bounds, busy, ms, &ink, window),
    )
    .size_full()
    .into_any_element()
}
pub(super) fn page(ext: &str, logo: u8, size: f32, sk: &Skin) -> AnyElement {
    let logo_kind = logo;
    let page = sk.page;
    let page_top = sk.page_top;
    let fold = sk.fold;
    let ink = sk.doc_ink;
    let label = ext.to_string();
    let show = size >= 32.;
    let mut art = div().relative().size_full().child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| {
                paint_page(logo_kind, bounds, page, page_top, fold, ink, window)
            },
        )
        .size_full(),
    );
    if show && !label.is_empty() {
        art = art.child(
            div()
                .absolute()
                .bottom(px(size * 0.132))
                .left(px(0.))
                .right(px(0.))
                .text_size(px(size * 0.112))
                .line_height(px(size * 0.112 * 0.75))
                .text_align(TextAlign::Center)
                .text_color(sk.page_ink)
                .child(label),
        );
    }
    art.into_any_element()
}
pub(super) fn logo(kind: u8, _size: f32, ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            paint_logo(
                kind,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                bounds.size.width.as_f32(),
                ink,
                window,
            );
        },
    )
    .size_full()
    .into_any_element()
}
pub(super) fn glyph(kind: Glyph, _size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_glyph(kind, color, bounds, window),
    )
    .size_full()
    .into_any_element()
}
fn paint_glyph(kind: Glyph, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = pen(1.8 * s);
    match kind {
        Glyph::Back => {
            path.move_to(p(15., 6.));
            path.line_to(p(9., 12.));
            path.line_to(p(15., 18.));
        }
        Glyph::Forward => {
            path.move_to(p(9., 6.));
            path.line_to(p(15., 12.));
            path.line_to(p(9., 18.));
        }
        Glyph::Down => {
            path.move_to(p(6., 9.));
            path.line_to(p(12., 15.));
            path.line_to(p(18., 9.));
        }
        Glyph::Grid => {
            for (x, y) in [(4., 4.), (13.5, 4.), (4., 13.5), (13.5, 13.5)] {
                let mut tile = pen(1.6 * s);
                rrect(&mut tile, &p, x, y, 6.5, 6.5, 1.5);
                paint(tile, color, window);
            }
            return;
        }
        Glyph::List => {
            for y in [6., 12., 18.] {
                path.move_to(p(9., y));
                path.line_to(p(20., y));
                disc(window, ox, oy, 4.5 * s, y * s, 1.2 * s, color);
            }
        }
        Glyph::Search => {
            let k = 6.5 * 0.552_284_8;
            path.move_to(p(17.5, 11.));
            cub(&mut path, &p, 11., 17.5, 17.5, 11. + k, 11. + k, 17.5);
            cub(&mut path, &p, 4.5, 11., 11. - k, 17.5, 4.5, 11. + k);
            cub(&mut path, &p, 11., 4.5, 4.5, 11. - k, 11. - k, 4.5);
            cub(&mut path, &p, 17.5, 11., 11. + k, 4.5, 17.5, 11. - k);
            path.move_to(p(16., 16.));
            path.line_to(p(20., 20.));
        }
        Glyph::Close => {
            path.move_to(p(7., 7.));
            path.line_to(p(17., 17.));
            path.move_to(p(17., 7.));
            path.line_to(p(7., 17.));
        }
        Glyph::Eye => {
            path.move_to(p(3., 12.));
            cub(&mut path, &p, 21., 12., 7., 7., 17., 7.);
            cub(&mut path, &p, 3., 12., 17., 17., 7., 17.);
            paint(path, color, window);
            disc(window, ox, oy, 12. * s, 12. * s, 2.2 * s, color);
            return;
        }
        Glyph::Info => {
            let k = 7. * 0.552_284_8;
            path.move_to(p(19., 12.));
            cub(&mut path, &p, 12., 19., 19., 12. + k, 12. + k, 19.);
            cub(&mut path, &p, 5., 12., 12. - k, 19., 5., 12. + k);
            cub(&mut path, &p, 12., 5., 5., 12. - k, 12. - k, 5.);
            cub(&mut path, &p, 19., 12., 12. + k, 5., 19., 12. - k);
            path.move_to(p(12., 11.));
            path.line_to(p(12., 16.));
            paint(path, color, window);
            disc(window, ox, oy, 12. * s, 8. * s, 1.1 * s, color);
            return;
        }
        Glyph::Pause => {
            let mut bars = PathBuilder::fill();
            rrect(&mut bars, &p, 6., 5., 3.4, 14., 1.);
            rrect(&mut bars, &p, 14.6, 5., 3.4, 14., 1.);
            paint(bars, color, window);
            return;
        }
        Glyph::Play => {
            let mut tri = PathBuilder::fill();
            tri.move_to(p(8., 5.5));
            tri.line_to(p(18., 12.));
            tri.line_to(p(8., 18.5));
            tri.close();
            paint(tri, color, window);
            return;
        }
        Glyph::Again => {
            let k = 6. * 0.552_284_8;
            path.move_to(p(18., 12.));
            cub(&mut path, &p, 12., 18., 18., 12. + k, 12. + k, 18.);
            cub(&mut path, &p, 6., 12., 12. - k, 18., 6., 12. + k);
            cub(&mut path, &p, 12., 6., 6., 12. - k, 12. - k, 6.);
            path.line_to(p(16., 6.));
            path.move_to(p(13.5, 3.5));
            path.line_to(p(16.5, 6.));
            path.line_to(p(13.5, 8.5));
        }
        Glyph::Duplicate => {
            let mut a = pen(1.6 * s);
            rrect(&mut a, &p, 8., 8., 11., 11., 2.);
            paint(a, color, window);
            let mut b = pen(1.6 * s);
            b.move_to(p(8., 10.));
            b.line_to(p(6.5, 10.));
            cub(&mut b, &p, 5., 8.5, 6.5, 9.2, 5.8, 8.5);
            b.line_to(p(5., 6.5));
            cub(&mut b, &p, 8., 5., 5., 5.8, 6.2, 5.);
            b.line_to(p(14., 5.));
            cub(&mut b, &p, 16., 7., 15.2, 5., 16., 5.8);
            b.line_to(p(16., 8.));
            paint(b, color, window);
            return;
        }
        Glyph::Trash => {
            path.move_to(p(5., 7.));
            path.line_to(p(19., 7.));
            path.move_to(p(9., 7.));
            path.line_to(p(9.6, 5.));
            path.line_to(p(14.4, 5.));
            path.line_to(p(15., 7.));
            path.move_to(p(7., 7.));
            path.line_to(p(8., 19.));
            path.line_to(p(16., 19.));
            path.line_to(p(17., 7.));
        }
    }
    paint(path, color, window);
}
fn mark(kind: Glyph, size: f32, color: Hsla) -> AnyElement {
    div()
        .size(px(size))
        .flex_shrink_0()
        .child(glyph(kind, size, color))
        .into_any_element()
}
fn folder_box(id: &str, size: f32, busy: bool, ms: f32, sk: &Skin) -> AnyElement {
    div()
        .size(px(size))
        .flex_shrink_0()
        .child(folder(id, size, busy, ms, sk))
        .into_any_element()
}
fn page_box(ext: &str, kind: u8, size: f32, sk: &Skin) -> AnyElement {
    div()
        .size(px(size))
        .flex_shrink_0()
        .child(page(ext, kind, size, sk))
        .into_any_element()
}
fn logo_box(kind: u8, color: Hsla) -> AnyElement {
    div()
        .size(px(14.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(div().size(px(12.)).child(logo(kind, 12., color)))
        .into_any_element()
}
fn dot(status: u8, ring: bool, sk: &Skin) -> AnyElement {
    let mut el = div()
        .size(px(6.))
        .rounded_full()
        .flex_shrink_0()
        .bg(status_color(status, sk));
    if ring {
        el = el.shadow(vec![
            BoxShadow::new(px(0.), px(0.), sk.on_accent).spread_radius(px(1.))
        ]);
    }
    el.into_any_element()
}
fn meter(id: &str, width: f32, from: f32, to: f32, step: u8, on: bool, sk: &Skin) -> AnyElement {
    let track = if on { hue(0xffffff59) } else { sk.track };
    let fill = if on { sk.on_accent } else { sk.running };
    let (a, b) = (width * from.clamp(0.04, 1.), width * to.clamp(0.04, 1.));
    div()
        .relative()
        .w(px(width))
        .h(px(4.))
        .rounded(px(2.))
        .bg(track)
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .h(px(4.))
                .rounded(px(2.))
                .bg(fill)
                .w(px(b))
                .with_animation(
                    format!("afd-bar-{id}-{step}-{on}"),
                    Animation::new(Duration::from_millis(600)).with_easing(ease_finder),
                    move |el, t| el.w(px(a + (b - a) * t)),
                ),
        )
        .into_any_element()
}
fn bar_pair(id: &str, value: f32, step: u8, tick: u32) -> (f32, f32) {
    let to = value.clamp(0.04, 1.);
    if tick < 32 {
        return (to, to);
    }
    let prev = if step == 0 { 17 } else { step - 1 };
    (pace_value(id, prev).unwrap_or(value).clamp(0.04, 1.), to)
}
fn tool(
    id: &str,
    kind: Glyph,
    enabled: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
    go: impl Fn(&mut AgentFinderState) + 'static,
) -> AnyElement {
    let color = if enabled { sk.text } else { sk.disabled };
    let hover = sk.hover;
    let ink = sk.ink;
    let mut el = div()
        .id(id.to_string())
        .size(px(28.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .child(mark(kind, 16., color));
    if enabled {
        el = el
            .cursor_pointer()
            .hover(move |el| el.bg(hover).text_color(ink))
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_finder.take();
                go(&mut g.agent_finder);
                cx.notify();
            }));
    }
    el.into_any_element()
}
fn search_box(state: &AgentFinderState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hot = state.search_on;
    let query = state.query.clone();
    let empty = query.is_empty();
    let mut field = div()
        .id("afd-search")
        .flex()
        .items_center()
        .gap(px(6.))
        .w(px(170.))
        .min_w(px(110.))
        .h(px(28.))
        .px(px(sk.search_px))
        .rounded(px(sk.control_r))
        .bg(if hot { sk.window } else { sk.hover })
        .text_color(sk.muted)
        .flex_shrink_0()
        .focusable()
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_finder.take();
            g.agent_finder.search_on = true;
            cx.notify();
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.as_str();
            let mods = &ev.keystroke.modifiers;
            if key == "escape" {
                if g.agent_finder.query.is_empty() {
                    g.agent_finder.search_on = false;
                } else {
                    g.agent_finder.query.clear();
                    g.agent_finder.take();
                }
            } else if !(mods.control || mods.platform || mods.alt)
                && (key == "backspace" || key == "delete")
            {
                g.agent_finder.query.pop();
                g.agent_finder.take();
            } else if let Some(ch) = ev.keystroke.key_char.as_deref() {
                let plain =
                    ch.chars().count() == 1 && !ch.chars().next().unwrap_or('\0').is_control();
                if plain
                    && !mods.control
                    && !mods.platform
                    && !mods.alt
                    && g.agent_finder.query.chars().count() < 48
                {
                    g.agent_finder.query.push_str(ch);
                    g.agent_finder.take();
                }
            }
            cx.stop_propagation();
            cx.notify();
        }))
        .child(mark(Glyph::Search, 13., sk.muted))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(13.))
                .text_color(if empty { sk.muted } else { sk.ink })
                .child(if empty { "Search".to_string() } else { query }),
        );
    if hot {
        field = field
            .shadow(vec![
                BoxShadow::new(px(0.), px(0.), hue(0x0000002e))
                    .spread_radius(px(1.))
                    .inset(),
            ])
            .child(
                div().w(px(1.)).h(px(14.)).bg(sk.ink).with_animation(
                    "afd-caret",
                    Animation::new(Duration::from_millis(1000)).repeat(),
                    |el, t| el.opacity(if t < 0.5 { 1. } else { 0. }),
                ),
            );
    }
    if !empty {
        field = field.child(
            div()
                .id("afd-search-clear")
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(|g, _, _, cx| {
                    g.agent_finder.query.clear();
                    g.agent_finder.take();
                    g.agent_finder.search_on = true;
                    cx.stop_propagation();
                    cx.notify();
                }))
                .child(mark(Glyph::Close, 12., sk.muted)),
        );
    }
    field.into_any_element()
}
fn info(label: &str, value: AnyElement, sk: &Skin) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .min_h(px(26.))
        .w_full()
        .border_b(px(0.5))
        .border_color(sk.hair)
        .child(
            div()
                .text_size(px(12.))
                .text_color(sk.muted)
                .flex_shrink_0()
                .child(label.to_string()),
        )
        .child(value)
        .into_any_element()
}
fn label(text: &str, color: Hsla) -> AnyElement {
    div()
        .text_size(px(12.))
        .text_color(color)
        .text_ellipsis()
        .whitespace_nowrap()
        .overflow_hidden()
        .child(text.to_string())
        .into_any_element()
}
fn prose(text: &str, bad: bool, sk: &Skin) -> AnyElement {
    let color = if bad { sk.failed_ink } else { sk.ink };
    let mut block = div()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(sk.pre_r))
        .bg(if bad { sk.bad_bg } else { sk.code });
    for line in text.split('\n') {
        block = block.child(
            div()
                .font_family("Menlo")
                .text_size(px(11.5))
                .line_height(px(17.))
                .text_color(color)
                .child(if line.is_empty() {
                    " ".to_string()
                } else {
                    line.to_string()
                }),
        );
    }
    block.into_any_element()
}
fn chip(kind: u8, text: &str, color: Hsla, sk: &Skin) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .child(logo_box(kind, sk.ink))
        .child(label(text, color))
        .into_any_element()
}
fn icon_el(
    node: &Node,
    index: usize,
    spot: (f32, f32),
    on: bool,
    dragging: bool,
    epoch: u32,
    step: u8,
    tick: u32,
    ms: f32,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let key = node.key.clone();
    let key_r = key.clone();
    let (x, y) = spot;
    let menu_at = (x + 28., 52. + y + 48.);
    let drawn = if node.agent {
        folder_box(&node.stamp, 64., node.status == 0, ms, sk)
    } else {
        page_box(&node.ext, node.logo, 64., sk)
    };
    let mut plate = div()
        .relative()
        .size(px(76.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .child(drawn);
    if on && !dragging {
        plate = plate.bg(sk.icon_on);
    }
    if let Some(value) = node.bar {
        let (from, to) = bar_pair(&node.key, value, step, tick);
        plate = plate.child(
            div()
                .absolute()
                .bottom(px(3.))
                .left(px(12.))
                .child(meter(&node.key, 52., from, to, step, false, sk)),
        );
    }
    let show_dot = (node.agent && node.status != 4) || node.failed;
    let mut name = div()
        .flex()
        .items_center()
        .justify_center()
        .max_w(px(100.))
        .px(px(sk.name_px))
        .py(px(1.))
        .rounded(px(sk.name_r))
        .text_size(px(12.))
        .line_height(px(15.));
    if on {
        name = name.bg(sk.accent).text_color(sk.on_accent);
    } else {
        name = name.text_color(sk.ink);
    }
    if show_dot {
        name = name
            .child(dot(if node.agent { node.status } else { 3 }, on, sk))
            .child(div().w(px(4.)));
    }
    name = name.child(
        div()
            .px(px(1.5))
            .text_align(TextAlign::Center)
            .line_clamp(2)
            .child(node.name.clone()),
    );
    let mut el = div()
        .id(format!("afd-icon-{key}"))
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(104.))
        .h(px(118.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .pt(px(4.))
        .px(px(2.))
        .pb(px(6.))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |g, ev: &MouseDownEvent, _, cx| {
                g.agent_finder.pick(
                    &key,
                    ev.click_count,
                    false,
                    (x, y),
                    menu_at,
                    (ev.position.x.as_f32(), ev.position.y.as_f32()),
                    true,
                );
                cx.stop_propagation();
                cx.notify();
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |g, ev: &MouseDownEvent, _, cx| {
                g.agent_finder.pick(
                    &key_r,
                    ev.click_count,
                    true,
                    (x, y),
                    menu_at,
                    (ev.position.x.as_f32(), ev.position.y.as_f32()),
                    true,
                );
                cx.stop_propagation();
                cx.notify();
            }),
        )
        .child(plate)
        .child(name);
    if dragging {
        el = el
            .shadow(vec![
                BoxShadow::new(px(0.), px(8.), hue(0x00000029)).blur_radius(px(14.))
            ])
            .cursor(CursorStyle::ClosedHand);
    }
    let delay = index as f32 * 24.;
    let total = 300. + delay;
    el.with_animation(
        format!("afd-pop-{index}-{epoch}"),
        Animation::new(Duration::from_millis(total as u64)),
        move |el, t| {
            let u = ((t * total - delay) / 300.).clamp(0., 1.);
            let e = ease_finder(u);
            let s = 0.92 + 0.08 * e;
            el.opacity(e)
                .left(px(x + 104. * (1. - s) / 2.))
                .top(px(y + 118. * (1. - s) / 2.))
                .w(px(104. * s))
                .h(px(118. * s))
        },
    )
    .into_any_element()
}
/// Tracks at the 640px pane: `2.4fr 0.9fr 1.4fr 0.8fr` of the 620px row.
const LIST_NAME: f32 = 620. * 2.4 / 5.5;
const LIST_STATUS: f32 = 620. * 0.9 / 5.5;
const LIST_MODEL: f32 = 620. * 1.4 / 5.5;
const LIST_NUM: f32 = 620. - LIST_NAME - LIST_STATUS - LIST_MODEL;
fn list_row(
    node: &Node,
    depth: usize,
    index: usize,
    on: bool,
    odd: bool,
    opened: bool,
    step: u8,
    tick: u32,
    ms: f32,
    searching: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let key = node.key.clone();
    let key_r = key.clone();
    let key_d = key.clone();
    let y = 52. + 26. + index as f32 * 24.;
    let ink = if on { sk.on_accent } else { sk.ink };
    let text = if on { sk.on_accent } else { sk.text };
    let mut row = div()
        .id(format!("afd-row-{key}"))
        .h(px(24.))
        .mx(px(10.))
        .rounded(px(sk.row_r))
        .flex()
        .items_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |g, ev: &MouseDownEvent, _, cx| {
                g.agent_finder.pick(
                    &key,
                    ev.click_count,
                    false,
                    (0., 0.),
                    (48., y),
                    (0., 0.),
                    false,
                );
                cx.stop_propagation();
                cx.notify();
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |g, ev: &MouseDownEvent, _, cx| {
                g.agent_finder.pick(
                    &key_r,
                    ev.click_count,
                    true,
                    (0., 0.),
                    (48., y),
                    (0., 0.),
                    false,
                );
                cx.stop_propagation();
                cx.notify();
            }),
        );
    if on {
        row = row.bg(sk.accent).text_color(sk.on_accent);
    } else if odd {
        row = row.bg(sk.zebra);
    }
    let glyph_el = if node.agent {
        folder_box(&node.stamp, 16., node.status == 0, ms, sk)
    } else {
        page_box(&node.ext, node.logo, 16., sk)
    };
    let kids = node.agent && node.sub + node.docs > 0 && !searching;
    let disclose = if kids {
        div()
            .id(format!("afd-disclose-{key_d}"))
            .size(px(14.))
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |g, _: &MouseDownEvent, _, cx| {
                    g.agent_finder.take();
                    g.agent_finder.toggle(&key_d);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(mark(
                if opened { Glyph::Down } else { Glyph::Forward },
                10.,
                text,
            ))
            .into_any_element()
    } else {
        div().size(px(14.)).into_any_element()
    };
    let mut name = div()
        .w(px(LIST_NAME))
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(6. + depth as f32 * 16.))
        .pr(px(14.))
        .overflow_hidden()
        .text_color(ink)
        .child(disclose)
        .child(glyph_el)
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(node.name.clone()),
        );
    if node.agent && node.status != 4 {
        name = name.child(dot(node.status, on, sk));
    }
    let status = if let Some(value) = node.bar {
        let (from, to) = bar_pair(&node.key, value, step, tick);
        div()
            .w(px(LIST_STATUS))
            .px(px(14.))
            .child(meter(
                &format!("row-{}", node.key),
                64.,
                from,
                to,
                step,
                on,
                sk,
            ))
            .into_any_element()
    } else if node.agent {
        div()
            .w(px(LIST_STATUS))
            .px(px(14.))
            .child(label(status_name(node.status), text))
            .into_any_element()
    } else if node.failed {
        div()
            .w(px(LIST_STATUS))
            .px(px(14.))
            .flex()
            .items_center()
            .gap(px(6.))
            .text_color(text)
            .child(dot(3, on, sk))
            .child("Failed")
            .into_any_element()
    } else {
        div()
            .w(px(LIST_STATUS))
            .px(px(14.))
            .child(label(&node.kind, text))
            .into_any_element()
    };
    let num = if node.agent {
        commas(node.tokens)
    } else {
        node.size.clone()
    };
    row.child(name)
        .child(status)
        .child(
            div()
                .w(px(LIST_MODEL))
                .px(px(14.))
                .flex()
                .items_center()
                .gap(px(6.))
                .overflow_hidden()
                .text_color(text)
                .child(logo_box(node.logo, if on { sk.on_accent } else { sk.ink }))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(node.model.clone()),
                ),
        )
        .child(
            div()
                .w(px(LIST_NUM))
                .px(px(14.))
                .text_align(TextAlign::Right)
                .text_color(text)
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(num),
        )
        .into_any_element()
}
fn head(text: &str, w: f32, num: bool, sk: &Skin) -> AnyElement {
    let mut el = div()
        .w(px(w))
        .px(px(14.))
        .text_size(px(11.))
        .font_weight(sk.head)
        .text_color(sk.text)
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .border_l(px(0.5))
        .border_color(sk.hair);
    if num {
        el = el.text_align(TextAlign::Right);
    }
    el.child(text.to_string()).into_any_element()
}
fn status_line(status: u8, sk: &Skin) -> AnyElement {
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(12.))
        .text_color(sk.ink);
    if status != 4 {
        row = row.child(dot(status, false, sk));
    }
    row.child(status_name(status).to_string())
        .into_any_element()
}
fn preview(state: &AgentFinderState, nodes: &[Node], ms: f32, sk: &Skin) -> AnyElement {
    let selected = state.selection.as_deref().and_then(|k| lookup(state, k));
    let current = state.path.last().and_then(|id| lookup(state, id));
    let running = nodes.iter().filter(|n| n.agent && n.status == 0).count();
    let (art_key, busy, page_node) = if let Some(node) = &selected {
        if node.agent {
            (node.stamp.clone(), node.status == 0, None)
        } else {
            (String::new(), false, Some(node))
        }
    } else if let Some(node) = &current {
        (node.stamp.clone(), node.status == 0, None)
    } else {
        (TITLE.to_string(), false, None)
    };
    let name = selected
        .as_ref()
        .map(|n| n.name.clone())
        .or_else(|| current.as_ref().map(|n| n.name.clone()))
        .unwrap_or_else(|| TITLE.to_string());
    let kind = if let Some(node) = &selected {
        if node.agent {
            if node.sub + node.docs > 0 {
                format!("Agent · {}", folder_line(node.sub, node.docs))
            } else {
                "Agent".to_string()
            }
        } else if node.size.is_empty() {
            node.kind.clone()
        } else {
            format!("{} · {}", node.kind, node.size)
        }
    } else if let Some(node) = &current {
        folder_line(node.sub, node.docs)
    } else {
        let mut line = plural(nodes.len(), "agent", "agents");
        if running > 0 {
            line.push_str(&format!(", {running} running"));
        }
        line
    };
    let task = selected.as_ref().map(|n| n.task.clone()).or_else(|| {
        if current.is_none() {
            Some(SUB.to_string())
        } else {
            None
        }
    });
    let drawn = if let Some(node) = page_node {
        page(&node.ext, node.logo, 88., sk)
    } else {
        folder(&art_key, 88., busy, ms, sk)
    };
    let mut art = div()
        .h(px(108.))
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(div().size(px(88.)).child(drawn).with_animation(
            format!("afd-art-{art_key}-{}", state.epoch),
            Animation::new(Duration::from_millis(280)),
            |el, t| {
                let e = ease_finder(t);
                let s = 88. * (0.92 + 0.08 * e);
                el.opacity(e).size(px(s))
            },
        ));
    if let Some(node) = &selected {
        if let Some(value) = node.bar {
            let (from, to) = bar_pair(&node.key, value, state.step, state.tick);
            art = art.child(div().mt(px(6.)).child(meter(
                &format!("prev-{}", node.key),
                72.,
                from,
                to,
                state.step,
                false,
                sk,
            )));
        }
    }
    let mut column = div()
        .w_full()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .items_center()
        .gap(px(2.))
        .child(art);
    column = column
        .child(
            div()
                .mt(px(6.))
                .text_size(px(15.))
                .line_height(px(20.))
                .font_weight(sk.title)
                .text_align(TextAlign::Center)
                .line_clamp(2)
                .text_color(sk.ink)
                .child(name),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(sk.muted)
                .text_align(TextAlign::Center)
                .child(kind),
        );
    if let Some(task) = task.filter(|t| !t.is_empty()) {
        column = column.child(
            div()
                .mt(px(8.))
                .text_size(px(12.))
                .text_color(sk.text)
                .text_align(TextAlign::Center)
                .line_clamp(3)
                .child(task),
        );
    }
    let head_text = if selected.as_ref().is_some_and(|n| n.agent) {
        "Information"
    } else if selected.as_ref().is_some_and(|n| !n.agent) {
        "Tool call"
    } else if current.is_some() {
        "This folder"
    } else {
        "This run"
    };
    column = column
        .child(
            div()
                .w_full()
                .mt(px(14.))
                .pb(px(6.))
                .border_b(px(0.5))
                .border_color(sk.line)
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(sk.ink)
                .child(head_text.to_string()),
        );
    if let Some(node) = selected.as_ref().filter(|n| n.agent) {
        let failed = tally(state, Some(&node.key)).2;
        column = column
            .child(info("Status", status_line(node.status, sk), sk))
            .child(info("Model", chip(node.logo, &node.model, sk.ink, sk), sk));
        if failed > 0 {
            column = column.child(info(
                "Failed calls",
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_color(sk.failed_ink)
                    .child(dot(3, false, sk))
                    .child(failed.to_string())
                    .into_any_element(),
                sk,
            ));
        }
        column = column
            .child(info("Tokens", label(&commas(node.tokens), sk.ink), sk))
            .child(info("Cost", label(&money(node.cost), sk.ink), sk))
            .child(info("Last active", label(&node.updated, sk.ink), sk));
    } else if let Some(node) = selected.as_ref() {
        let result = if node.failed { "Failed" } else { "Succeeded" };
        column = column
            .child(info("Tool", chip(node.logo, &node.model, sk.ink, sk), sk))
            .child(info(
                "Result",
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_color(if node.failed { sk.failed_ink } else { sk.ink })
                    .child(dot(if node.failed { 3 } else { 2 }, false, sk))
                    .child(result.to_string())
                    .into_any_element(),
                sk,
            ))
            .child(info("Duration", label(&node.duration, sk.ink), sk))
            .child(info(
                "Called by",
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(folder_box(&node.owner, 14., false, ms, sk))
                    .child(label(&node.owner_name, sk.ink))
                    .into_any_element(),
                sk,
            ))
            .child(info("Called", label(&node.updated, sk.ink), sk));
    } else {
        let root = current.as_ref().map(|n| n.key.as_str());
        let (agents, calls, failed, tokens, cost) = tally(state, root);
        column = column
            .child(info("Agents", label(&commas(agents), sk.ink), sk))
            .child(info("Tool calls", label(&commas(calls), sk.ink), sk));
        if failed > 0 {
            column = column.child(info(
                "Failed calls",
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_color(sk.failed_ink)
                    .child(dot(3, false, sk))
                    .child(commas(failed))
                    .into_any_element(),
                sk,
            ));
        }
        column = column
            .child(info("Tokens", label(&commas(tokens), sk.ink), sk))
            .child(info("Cost", label(&money(cost), sk.ink), sk));
    }
    div()
        .w(px(220.))
        .h(px(362.))
        .flex_shrink_0()
        .border_l(px(0.5))
        .border_color(sk.line)
        .child(
            div()
                .id("afd-preview")
                .size_full()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .items_center()
                .px(px(16.))
                .pt(px(22.))
                .pb(px(14.))
                .child(column),
        )
        .into_any_element()
}
fn quick_look(state: &AgentFinderState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let Some(key) = state.look.clone() else {
        return div().into_any_element();
    };
    let Some(node) = lookup(state, &key) else {
        return div().into_any_element();
    };
    let Some(file) = FILES
        .iter()
        .find(|f| format!("{}/{}", f.owner, f.id) == key)
    else {
        return div().into_any_element();
    };
    let (failed, response, _) = file_state(state, file);
    let kind = if node.size.is_empty() {
        node.kind.clone()
    } else {
        format!("{} · {}", node.kind, node.size)
    };
    let wave = state.wave;
    let mut body = div()
        .id("afd-look-body")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .p(px(14.))
        .flex()
        .flex_col()
        .gap(px(14.));
    if !file.request.is_empty() {
        body = body.child(
            div()
                .child(
                    div()
                        .mb(px(6.))
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(sk.muted)
                        .child("Request"),
                )
                .child(prose(file.request, false, sk)),
        );
    }
    if !response.is_empty() {
        body = body.child(
            div()
                .child(
                    div()
                        .mb(px(6.))
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(sk.muted)
                        .child(if failed { "Error" } else { "Response" }),
                )
                .child(prose(response, failed, sk)),
        );
    }
    let result = if failed { "Failed" } else { "Succeeded" };
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .p(px(20.))
        .bg(sk.dim)
        .occlude()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _, _, cx| {
                g.agent_finder.take();
                g.agent_finder.look = None;
                cx.notify();
            }),
        )
        .with_animation(
            format!("afd-dim-{wave}"),
            Animation::new(Duration::from_millis(180)).with_easing(ease_css),
            |el, t| el.opacity(t),
        )
        .child(
            div()
                .w(px(480.))
                .max_h(px(400.))
                .rounded(px(sk.look_r))
                .bg(sk.window)
                .shadow(sk.pop.clone())
                .flex()
                .flex_col()
                .overflow_hidden()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|_, _, _, cx| cx.stop_propagation()),
                )
                .with_animation(
                    format!("afd-look-{wave}"),
                    Animation::new(Duration::from_millis(260)),
                    |el, t| {
                        let e = ease_finder(t);
                        el.opacity(e).w(px(480. * (0.94 + 0.06 * e)))
                    },
                )
                .child(
                    div()
                        .h(px(46.))
                        .pl(px(14.))
                        .pr(px(8.))
                        .border_b(px(0.5))
                        .border_color(sk.line)
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(page_box(&node.ext, node.logo, 18., sk))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .line_height(px(16.))
                                        .font_weight(sk.title)
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .child(node.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .line_height(px(14.))
                                        .text_color(sk.muted)
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .child(kind),
                                ),
                        )
                        .child(
                            div()
                                .id("afd-look-close")
                                .size(px(28.))
                                .rounded(px(6.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_click(cx.listener(|g, _, _, cx| {
                                    g.agent_finder.take();
                                    g.agent_finder.look = None;
                                    cx.notify();
                                }))
                                .child(mark(Glyph::Close, 16., sk.text)),
                        ),
                )
                .child(body)
                .child(
                    div()
                        .h(px(36.))
                        .px(px(14.))
                        .border_t(px(0.5))
                        .border_color(sk.line)
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(12.))
                        .text_color(sk.text)
                        .child(logo_box(node.logo, sk.ink))
                        .child(
                            div()
                                .flex_shrink_1()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(node.model.clone()),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_color(sk.muted)
                                .child(node.duration.clone()),
                        )
                        .child(
                            div()
                                .ml_auto()
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .text_color(if failed { sk.failed_ink } else { sk.text })
                                .child(dot(if failed { 3 } else { 2 }, false, sk))
                                .child(result.to_string()),
                        ),
                ),
        )
        .into_any_element()
}
fn menu_layer(state: &AgentFinderState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let Some(menu) = state.menu.clone() else {
        return div().into_any_element();
    };
    let cmds = menu_of(state, &menu.key);
    if cmds.is_empty() {
        return div().into_any_element();
    }
    let wave = state.wave;
    let mut panel = div()
        .absolute()
        .left(px(menu.x))
        .top(px(menu.y))
        .w(px(220.))
        .p(px(4.))
        .rounded(px(sk.menu_r))
        .bg(sk.window)
        .shadow(sk.pop.clone())
        .flex()
        .flex_col()
        .gap(px(1.));
    let mut at = 0usize;
    for cmd in cmds {
        if cmd.id == "sep" {
            panel = panel.child(div().h(px(0.5)).mx(px(6.)).my(px(4.)).bg(sk.line));
            continue;
        }
        let on = at == menu.at;
        at += 1;
        let id = cmd.id;
        let color = if cmd.danger {
            sk.failed_ink
        } else if on {
            sk.ink
        } else {
            sk.text
        };
        let icon = if cmd.danger || on { color } else { sk.muted };
        let mut item = div()
            .id(format!("afd-menu-{id}-{wave}"))
            .h(px(30.))
            .px(px(10.))
            .rounded(px(sk.item_r))
            .flex()
            .items_center()
            .gap(px(9.))
            .line_height(px(30.))
            .text_color(color)
            .on_click(cx.listener(move |g, _, _, cx| {
                if let Some(menu) = g.agent_finder.menu.clone() {
                    g.agent_finder.take();
                    g.agent_finder.selection = Some(menu.key);
                    g.agent_finder.run(id);
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .child(mark(cmd.mark, 16., icon))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(cmd.label.to_string()),
            );
        if on {
            item = item.bg(if cmd.danger { sk.bad_bg } else { sk.hover });
        }
        if !cmd.keys.is_empty() {
            item = item.child(
                div()
                    .ml(px(12.))
                    .text_size(px(12.))
                    .text_color(sk.muted)
                    .child(cmd.keys.to_string()),
            );
        }
        panel = panel.child(item);
    }
    div()
        .absolute()
        .inset_0()
        .occlude()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _, _, cx| {
                g.agent_finder.take();
                g.agent_finder.menu = None;
                cx.notify();
            }),
        )
        .child(panel.with_animation(
            format!("afd-menu-{wave}"),
            Animation::new(Duration::from_millis(180)),
            |el, t| {
                let e = ease_finder(t);
                el.opacity(e).w(px(220. * (0.96 + 0.04 * e)))
            },
        ))
        .into_any_element()
}
pub(super) fn finder_view(
    state: &AgentFinderState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let ms = state.tick as f32 * 50.;
    let parent = state.path.last().map(String::as_str);
    let nodes = listing(state, parent);
    let spots = layout_at(state, &nodes);
    let current = state.path.last().and_then(|id| lookup(state, id));
    let title = current
        .as_ref()
        .map(|n| n.name.clone())
        .unwrap_or_else(|| TITLE.to_string());
    let sub = current
        .as_ref()
        .map(|n| folder_line(n.sub, n.docs))
        .unwrap_or_else(|| SUB.to_string());
    let running = nodes.iter().filter(|n| n.agent && n.status == 0).count();
    let back = state.at > 0;
    let forward = state.at + 1 < state.hist.len();
    let mut bar = div()
        .h(px(52.))
        .px(px(10.))
        .pr(px(12.))
        .border_b(px(0.5))
        .border_color(sk.line)
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(tool("afd-back", Glyph::Back, back, &sk, cx, |s| {
                    if s.at > 0 {
                        s.history(s.at - 1);
                    }
                }))
                .child(tool("afd-forward", Glyph::Forward, forward, &sk, cx, |s| {
                    if s.at + 1 < s.hist.len() {
                        s.history(s.at + 1);
                    }
                })),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(15.))
                        .line_height(px(19.))
                        .font_weight(sk.title)
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(14.))
                        .text_color(sk.muted)
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(sub),
                ),
        );
    let mut views = div()
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(sk.control_r))
        .bg(sk.hover)
        .flex_shrink_0();
    for (list, kind, name) in [
        (false, Glyph::Grid, "afd-view-icons"),
        (true, Glyph::List, "afd-view-list"),
    ] {
        let on = state.view_list == list;
        let mut btn = div()
            .id(name)
            .size(px(30.))
            .h(px(24.))
            .rounded(px(sk.view_r))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_finder.set_list(list);
                cx.notify();
            }))
            .child(mark(kind, 16., if on { sk.ink } else { sk.text }));
        if on {
            btn = btn.bg(sk.window).shadow(sk.raised.clone());
        }
        views = views.child(btn);
    }
    bar = bar.child(views).child(search_box(state, &sk, cx));
    let searching = !state.query.trim().is_empty();
    let empty = if searching {
        format!("Nothing matching “{}”", state.query.trim())
    } else if !state.path.is_empty() {
        "This folder is empty".to_string()
    } else {
        "No agents".to_string()
    };
    let body = if state.view_list {
        let flat = rows(state);
        let mut scroller = div()
            .id(format!("afd-list-{}", state.epoch))
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .pb(px(8.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|g, _, _, cx| {
                    g.agent_finder.take();
                    g.agent_finder.search_on = false;
                    g.agent_finder.selection = None;
                    g.agent_finder.menu = None;
                    cx.notify();
                }),
            );
        for (index, (node, depth)) in flat.iter().enumerate() {
            let on = state.selection.as_deref() == Some(node.key.as_str());
            let opened = state.open.iter().any(|k| k == &node.key);
            scroller = scroller.child(list_row(
                node,
                *depth,
                index,
                on,
                index % 2 == 1,
                opened,
                state.step,
                state.tick,
                ms,
                searching,
                &sk,
                cx,
            ));
        }
        if flat.is_empty() {
            scroller = scroller.child(
                div()
                    .mt(px(362. * 0.4 - 26.))
                    .w_full()
                    .text_align(TextAlign::Center)
                    .text_color(sk.muted)
                    .child(empty.clone()),
            );
        }
        div()
            .w(px(640.))
            .h(px(362.))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(26.))
                    .px(px(10.))
                    .border_b(px(0.5))
                    .border_color(sk.line)
                    .flex()
                    .items_center()
                    .text_color(sk.text)
                    .child(
                        div()
                            .w(px(LIST_NAME))
                            .pl(px(28.))
                            .pr(px(14.))
                            .text_size(px(11.))
                            .font_weight(sk.head)
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child("Name"),
                    )
                    .child(head("Status", LIST_STATUS, false, &sk))
                    .child(head("Model", LIST_MODEL, false, &sk))
                    .child(head("Tokens", LIST_NUM, true, &sk)),
            )
            .child(scroller)
            .into_any_element()
    } else {
        let height = spots.iter().fold(18f32, |h, p| h.max(p.1 + 118.)) + 18.;
        let mut order: Vec<usize> = (0..nodes.len())
            .filter(|i| {
                state
                    .drag
                    .as_ref()
                    .map(|d| d.key != nodes[*i].key)
                    .unwrap_or(true)
            })
            .collect();
        if let Some(i) = nodes
            .iter()
            .position(|n| state.drag.as_ref().is_some_and(|d| d.key == n.key))
        {
            order.push(i);
        }
        let mut sheet = div()
            .id(format!("afd-icons-{}", state.epoch))
            .relative()
            .w(px(640.))
            .h(px(362.))
            .overflow_y_scroll()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|g, _, _, cx| {
                    g.agent_finder.take();
                    g.agent_finder.search_on = false;
                    g.agent_finder.selection = None;
                    g.agent_finder.menu = None;
                    cx.notify();
                }),
            )
            .child(div().w(px(1.)).h(px(height)));
        for i in order {
            let dragging = state
                .drag
                .as_ref()
                .is_some_and(|d| d.moved && d.key == nodes[i].key);
            let on = state.selection.as_deref() == Some(nodes[i].key.as_str());
            sheet = sheet.child(icon_el(
                &nodes[i],
                i,
                spots[i],
                on,
                dragging,
                state.epoch,
                state.step,
                state.tick,
                ms,
                &sk,
                cx,
            ));
        }
        if nodes.is_empty() {
            sheet = sheet.child(
                div()
                    .absolute()
                    .top(px(362. * 0.4))
                    .left(px(0.))
                    .right(px(0.))
                    .text_align(TextAlign::Center)
                    .text_color(sk.muted)
                    .child(empty),
            );
        }
        sheet.into_any_element()
    };
    let sheet = div()
        .w(px(640.))
        .h(px(362.))
        .overflow_hidden()
        .child(body)
        .with_animation(
            format!("afd-in-{}", state.epoch),
            Animation::new(Duration::from_millis(260)),
            |el, t| {
                let e = ease_finder(t);
                el.opacity(e).mt(px(8. * (1. - e)))
            },
        );
    let mut crumbs = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .items_center()
        .overflow_hidden();
    let trail: Vec<(String, usize)> = std::iter::once((TITLE.to_string(), 0))
        .chain(state.path.iter().enumerate().map(|(i, id)| {
            (
                lookup(state, id)
                    .map(|n| n.name)
                    .unwrap_or_else(|| id.clone()),
                i + 1,
            )
        }))
        .collect();
    let last = trail.len() - 1;
    for (i, (label_text, depth)) in trail.iter().enumerate() {
        if i > 0 {
            crumbs = crumbs.child(div().mx(px(2.)).child(mark(Glyph::Forward, 11., sk.muted)));
        }
        let current_crumb = i == last;
        let depth = *depth;
        let stamp = if depth == 0 {
            TITLE.to_string()
        } else {
            state
                .path
                .get(depth - 1)
                .cloned()
                .unwrap_or_else(|| TITLE.to_string())
        };
        let mut crumb = div()
            .id(format!("afd-crumb-{depth}"))
            .h(px(20.))
            .px(px(4.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .gap(px(4.))
            .min_w(px(0.))
            .text_color(if current_crumb { sk.ink } else { sk.text })
            .on_click(cx.listener(move |g, _, _, cx| {
                let next = g.agent_finder.path.iter().take(depth).cloned().collect();
                g.agent_finder.take();
                g.agent_finder.navigate(next, true);
                cx.notify();
            }))
            .child(folder_box(&stamp, 14., false, ms, &sk))
            .child(
                div()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(label_text.clone()),
            );
        if !current_crumb {
            let hover = sk.hover;
            crumb = crumb.cursor_pointer().hover(move |el| el.bg(hover));
        }
        crumbs = crumbs.child(crumb);
    }
    let count = if running > 0 {
        format!(
            "{}, {running} running",
            plural(nodes.len(), "item", "items")
        )
    } else {
        plural(nodes.len(), "item", "items")
    };
    let grabbing = state.drag.as_ref().is_some_and(|d| d.moved);
    let mut window = div()
        .id("afd-window")
        .occlude()
        .focusable()
        .relative()
        .w(px(860.))
        .h(px(440.))
        .overflow_hidden()
        .rounded(px(sk.window_r))
        .bg(sk.window)
        .shadow(sk.shadow.clone())
        .font_family(sk.font)
        .text_size(px(13.))
        .line_height(px(16.))
        .text_color(sk.ink)
        .flex()
        .flex_col()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            g.agent_finder.on_key(
                ev.keystroke.key.as_str(),
                ev.keystroke.modifiers.platform || ev.keystroke.modifiers.control,
            );
            cx.notify();
        }))
        .on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
            if g.agent_finder.drag.is_some() {
                g.agent_finder
                    .drag_to(ev.position.x.as_f32(), ev.position.y.as_f32());
                cx.notify();
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|g, _: &MouseUpEvent, _, cx| {
                g.agent_finder.end_drag();
                cx.notify();
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|g, _: &MouseUpEvent, _, cx| {
                g.agent_finder.end_drag();
                cx.notify();
            }),
        )
        .child(bar)
        .child(
            div()
                .flex()
                .flex_row()
                .child(sheet)
                .child(preview(state, &nodes, ms, &sk)),
        )
        .child(
            div()
                .h(px(26.))
                .px(px(12.))
                .border_t(px(0.5))
                .border_color(sk.line)
                .flex()
                .items_center()
                .gap(px(10.))
                .text_size(px(11.))
                .text_color(sk.text)
                .child(crumbs)
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(sk.muted)
                        .whitespace_nowrap()
                        .child(count),
                ),
        );
    if state.look.is_some() {
        window = window.child(quick_look(state, &sk, cx));
    }
    if state.menu.is_some() {
        window = window.child(menu_layer(state, &sk, cx));
    }
    if grabbing {
        window = window.cursor(CursorStyle::ClosedHand);
    }
    window.into_any_element()
}
