//! Marks for the Trace Waterfall preview. Brand glyphs are simplified so they
//! stay readable at 12px; chrome marks follow the preview paths.

use std::f32::consts::TAU;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(crate) const LOGO_CLAUDE: u8 = 0;
pub(crate) const LOGO_SEARCH: u8 = 1;
pub(crate) const LOGO_DB: u8 = 2;
pub(crate) const LOGO_WEB: u8 = 3;
pub(crate) const LOGO_GEMINI: u8 = 4;
pub(crate) const LOGO_NOTION: u8 = 5;
pub(crate) const LOGO_FIGMA: u8 = 6;
pub(crate) const LOGO_OPENAI: u8 = 7;
pub(crate) const LOGO_GITHUB: u8 = 8;
pub(crate) const LOGO_STRIPE: u8 = 9;
pub(crate) const LOGO_HUB: u8 = 10;
pub(crate) const LOGO_SLACK: u8 = 11;

pub(crate) fn logo(id: u8, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_logo(id, bounds, window),
    )
    .size(px(size))
    .flex_none()
    .into_any_element()
}

pub(crate) fn spark(size: f32, color: Hsla) -> AnyElement {
    glyph(size, color, 0., false, Mark::Spark)
}

pub(crate) fn caret(size: f32, color: Hsla, right: bool) -> AnyElement {
    glyph(size, color, 0., right, Mark::Caret)
}

pub(crate) fn spin(size: f32, color: Hsla, turn: f32) -> AnyElement {
    glyph(size, color, turn, false, Mark::Spin)
}

pub(crate) fn cross(size: f32, color: Hsla) -> AnyElement {
    glyph(size, color, 0., false, Mark::Cross)
}

pub(crate) fn alert(size: f32, color: Hsla) -> AnyElement {
    glyph(size, color, 0., false, Mark::Alert)
}

enum Mark {
    Spark,
    Caret,
    Spin,
    Cross,
    Alert,
}

fn glyph(size: f32, color: Hsla, turn: f32, right: bool, mark: Mark) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_mark(mark, bounds, color, turn, right, window),
    )
    .size(px(size))
    .flex_none()
    .into_any_element()
}

fn paint_mark(
    mark: Mark,
    bounds: Bounds<Pixels>,
    color: Hsla,
    turn: f32,
    right: bool,
    window: &mut Window,
) {
    let vb = match mark {
        Mark::Spark => 14.,
        _ => 24.,
    };
    let at = mapper(bounds, vb);
    match mark {
        Mark::Spark => {
            let mut path = PathBuilder::fill();
            star(&mut path, &at);
            paint(path, color, window);
            let mut dot = PathBuilder::fill();
            disk(&mut dot, 11.6, 11.4, 1.1, &at);
            paint(dot, color.opacity(0.55), window);
        }
        Mark::Caret => {
            let mut path = pen(1.8, bounds, vb);
            if right {
                path.move_to(at(9., 6.));
                path.line_to(at(15., 12.));
                path.line_to(at(9., 18.));
            } else {
                path.move_to(at(6., 9.));
                path.line_to(at(12., 15.));
                path.line_to(at(18., 9.));
            }
            paint(path, color, window);
        }
        Mark::Spin => {
            let mut track = pen(2.5, bounds, vb);
            disk(&mut track, 12., 12., 8.5, &at);
            paint(track, color.opacity(0.25), window);
            let k = 8.5 * 0.552_284_8;
            let rot = |x: f32, y: f32| {
                let a = turn * TAU;
                let (dx, dy) = (x - 12., y - 12.);
                at(
                    12. + dx * a.cos() - dy * a.sin(),
                    12. + dx * a.sin() + dy * a.cos(),
                )
            };
            let mut arc = pen(2.5, bounds, vb);
            arc.move_to(rot(12., 3.5));
            arc.cubic_bezier_to(rot(20.5, 12.), rot(12. + k, 3.5), rot(20.5, 12. - k));
            paint(arc, color, window);
        }
        Mark::Cross => {
            let mut path = pen(1.8, bounds, vb);
            path.move_to(at(6., 6.));
            path.line_to(at(18., 18.));
            path.move_to(at(18., 6.));
            path.line_to(at(6., 18.));
            paint(path, color, window);
        }
        Mark::Alert => {
            let mut path = PathBuilder::fill();
            path.move_to(at(12., 3.2));
            path.line_to(at(21.2, 19.4));
            path.line_to(at(2.8, 19.4));
            path.close();
            paint(path, color, window);
            let mut bang = pen(1.8, bounds, vb);
            bang.move_to(at(12., 9.));
            bang.line_to(at(12., 14.));
            bang.move_to(at(12., 16.6));
            bang.line_to(at(12., 16.9));
            paint(bang, hue(0xffffffff), window);
        }
    }
}

fn paint_logo(id: u8, bounds: Bounds<Pixels>, window: &mut Window) {
    let at = mapper(bounds, 24.);
    match id {
        LOGO_CLAUDE => {
            let mut path = PathBuilder::fill();
            star14(&mut path, &at);
            paint(path, hue(0xd97757ff), window);
        }
        LOGO_SEARCH => {
            let mut path = pen(2.2, bounds, 24.);
            disk(&mut path, 10.5, 10.5, 6.2, &at);
            path.move_to(at(15.2, 15.2));
            path.line_to(at(20.2, 20.2));
            paint(path, hue(0x13b3a0ff), window);
        }
        LOGO_DB => {
            let mut path = pen(1.8, bounds, 24.);
            disk(&mut path, 12., 6.2, 7.2, &at);
            path.move_to(at(4.8, 6.2));
            path.line_to(at(4.8, 17.2));
            path.move_to(at(19.2, 6.2));
            path.line_to(at(19.2, 17.2));
            let mut lower = pen(1.8, bounds, 24.);
            disk(&mut lower, 12., 17.2, 7.2, &at);
            paint(path, hue(0x0070d6ff), window);
            paint(lower, hue(0x0070d6ff), window);
        }
        LOGO_WEB => {
            let mut path = pen(1.8, bounds, 24.);
            disk(&mut path, 12., 12., 8.2, &at);
            path.move_to(at(3.8, 12.));
            path.line_to(at(20.2, 12.));
            path.move_to(at(12., 3.8));
            path.cubic_bezier_to(at(12., 20.2), at(16.2, 8.), at(16.2, 16.));
            path.move_to(at(12., 3.8));
            path.cubic_bezier_to(at(12., 20.2), at(7.8, 8.), at(7.8, 16.));
            paint(path, hue(0x4fb0feff), window);
        }
        LOGO_GEMINI => {
            let mut path = PathBuilder::fill();
            star14(&mut path, &at);
            paint(path, hue(0x1c69ffff), window);
        }
        LOGO_NOTION => {
            let mut page = PathBuilder::fill();
            page.move_to(at(6., 3.));
            page.line_to(at(14.5, 3.));
            page.line_to(at(18.5, 7.));
            page.line_to(at(18.5, 21.));
            page.line_to(at(6., 21.));
            page.close();
            paint(page, hue(0x171717ff), window);
            let mut n = pen(1.4, bounds, 24.);
            n.move_to(at(9., 17.));
            n.line_to(at(9., 8.5));
            n.line_to(at(15., 17.));
            n.line_to(at(15., 8.5));
            paint(n, hue(0xffffffff), window);
        }
        LOGO_FIGMA => {
            block(1.5, 1.5, 9.5, 9.5, 2., hue(0xf24e1eff), &at, window);
            block(12.5, 1.5, 9.5, 9.5, 2., hue(0xff7262ff), &at, window);
            block(1.5, 12., 9.5, 9.5, 2., hue(0xa259ffff), &at, window);
            let mut dot = PathBuilder::fill();
            disk(&mut dot, 17.2, 16.6, 4.6, &at);
            paint(dot, hue(0x1abcfeff), window);
            block(1.5, 18.5, 9.5, 4.2, 2., hue(0x0acf83ff), &at, window);
        }
        LOGO_OPENAI => {
            let mut path = PathBuilder::fill();
            disk(&mut path, 12., 12., 3.1, &at);
            for i in 0..6 {
                let a = i as f32 * TAU / 6.;
                disk(
                    &mut path,
                    12. + a.cos() * 5.4,
                    12. + a.sin() * 5.4,
                    2.5,
                    &at,
                );
            }
            paint(path, hue(0x171717ff), window);
        }
        LOGO_GITHUB => {
            let mut path = PathBuilder::fill();
            disk(&mut path, 12., 13., 8.2, &at);
            disk(&mut path, 6.2, 6.4, 2.3, &at);
            disk(&mut path, 17.6, 6.2, 2.5, &at);
            paint(path, hue(0x181717ff), window);
        }
        LOGO_STRIPE => {
            block(2., 2., 20., 20., 4.5, hue(0x635bffff), &at, window);
            let mut s = pen(1.8, bounds, 24.);
            s.move_to(at(15., 8.));
            s.cubic_bezier_to(at(9., 6.5), at(13., 6.2), at(10.5, 6.2));
            s.cubic_bezier_to(at(15.5, 12.), at(8., 8.), at(9.5, 11.));
            s.cubic_bezier_to(at(9.2, 17.2), at(18., 13.2), at(15., 16.2));
            paint(s, hue(0xffffffff), window);
        }
        LOGO_HUB => {
            let mut path = PathBuilder::fill();
            disk(&mut path, 14.5, 13.5, 6.4, &at);
            disk(&mut path, 18.4, 4.6, 2.2, &at);
            paint(path, hue(0xff7a59ff), window);
            let mut arm = pen(1.6, bounds, 24.);
            arm.move_to(at(8.2, 8.2));
            arm.line_to(at(11.2, 11.));
            paint(arm, hue(0xff7a59ff), window);
        }
        _ => {
            let colors = [0x36c5f0ff, 0x2eb67dff, 0xecb22eff, 0xe01e5aff];
            let spots = [(7., 7.), (17., 7.), (7., 17.), (17., 17.)];
            for (i, (x, y)) in spots.iter().enumerate() {
                let mut path = PathBuilder::fill();
                disk(&mut path, *x, *y, 3.3, &at);
                paint(path, hue(colors[i]), window);
            }
        }
    }
}

fn star(path: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    path.move_to(at(7., 1.2));
    path.cubic_bezier_to(at(11.8, 6.), at(7.4, 4.1), at(8.9, 5.6));
    path.cubic_bezier_to(at(7., 10.8), at(8.9, 6.4), at(7.4, 7.9));
    path.cubic_bezier_to(at(2.2, 6.), at(6.6, 7.9), at(5.1, 6.4));
    path.cubic_bezier_to(at(7., 1.2), at(5.1, 5.6), at(6.6, 4.1));
    path.close();
}

fn star14(path: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let s = 24. / 14.;
    let p = |x: f32, y: f32| at(x * s, y * s);
    path.move_to(p(7., 1.2));
    path.cubic_bezier_to(p(11.8, 6.), p(7.4, 4.1), p(8.9, 5.6));
    path.cubic_bezier_to(p(7., 10.8), p(8.9, 6.4), p(7.4, 7.9));
    path.cubic_bezier_to(p(2.2, 6.), p(6.6, 7.9), p(5.1, 6.4));
    path.cubic_bezier_to(p(7., 1.2), p(5.1, 5.6), p(6.6, 4.1));
    path.close();
}

fn block(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: Hsla,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    window: &mut Window,
) {
    let mut path = PathBuilder::fill();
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
    paint(path, color, window);
}

fn mapper(bounds: Bounds<Pixels>, vb: f32) -> impl Fn(f32, f32) -> Point<Pixels> {
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let s = (w / vb).min(h / vb);
    let ox = bounds.origin.x.as_f32() + (w - vb * s) * 0.5;
    let oy = bounds.origin.y.as_f32() + (h - vb * s) * 0.5;
    move |x, y| point(px(ox + x * s), px(oy + y * s))
}

fn pen(width: f32, bounds: Bounds<Pixels>, vb: f32) -> PathBuilder {
    let s = (bounds.size.width.as_f32() / vb).min(bounds.size.height.as_f32() / vb);
    let mut path = PathBuilder::stroke(px((width * s).max(0.6)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn disk(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}
