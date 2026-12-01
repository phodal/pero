use gpui_kit::prelude::*;
use gpui_kit::*;

fn hue(c: u32) -> Hsla { rgba(c).into() }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Glyph {
    Search, Close, Chevron, Play, Retry, Claude, OpenAi, Gemini, GitHub, Notion, Slack, Linear, Shell,
}

pub(crate) fn glyph(kind: Glyph, color: Hsla, size: f32) -> impl IntoElement {
    canvas(|_, _, _| {}, move |bounds, _, window, _| paint_glyph(kind, color, bounds, window)).w(px(size)).h(px(size))
}
fn paint_glyph(kind: Glyph, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);
    let s = f32::from(bounds.size.width) / 24.;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut pen = stroke(1.8 * s);
    match kind {
        Glyph::Search => {
            let mut pen = stroke(2. * s);
            circle(&mut pen, 11., 11., 9., &at);
            pen.move_to(at(17.5, 17.5)); pen.line_to(at(22., 22.));
            paint(pen, color, window);
        }
        Glyph::Close => {
            let mut pen = stroke(2.2 * s);
            pen.move_to(at(19., 5.)); pen.line_to(at(5., 19.));
            pen.move_to(at(5., 5.)); pen.line_to(at(19., 19.));
            paint(pen, color, window);
        }
        Glyph::Chevron => {
            let mut pen = stroke(2. * s);
            pen.move_to(at(9., 6.));
            pen.cubic_bezier_to(at(15., 12.), at(9., 6.), at(15., 10.4189));
            pen.cubic_bezier_to(at(9., 18.), at(15., 13.5812), at(9., 18.));
            paint(pen, color, window);
        }
        Glyph::Play => {
            let mut pen = stroke(2. * s);
            pen.move_to(at(18.8906, 12.846));
            pen.cubic_bezier_to(at(13.5257, 17.0361), at(18.5371, 14.189), at(16.8667, 15.138));
            pen.cubic_bezier_to(at(7.37983, 19.4196), at(10.296, 18.8709), at(8.6812, 19.7884));
            pen.cubic_bezier_to(at(5.95624, 18.5787), at(6.8418, 19.2671), at(6.35159, 18.9776));
            pen.cubic_bezier_to(at(5., 12.), at(5., 17.6139), at(5., 15.7426));
            pen.cubic_bezier_to(at(5.95624, 5.42132), at(5., 8.2574), at(5., 6.3861));
            pen.cubic_bezier_to(at(7.37983, 4.58042), at(6.35159, 5.02245), at(6.8418, 4.73288));
            pen.cubic_bezier_to(at(13.5257, 6.96393), at(8.6812, 4.21165), at(10.296, 5.12907));
            pen.cubic_bezier_to(at(18.8906, 11.154), at(16.8667, 8.86197), at(18.5371, 9.811));
            pen.cubic_bezier_to(at(18.8906, 12.846), at(19.0365, 11.7084), at(19.0365, 12.2916));
            pen.close();
            paint(pen, color, window);
        }
        Glyph::Retry => {
            let mut pen = stroke(1.8 * s);
            pen.move_to(at(20.4879, 15.));
            pen.cubic_bezier_to(at(12., 21.), at(19.2524, 18.4956), at(15.9187, 21.));
            pen.cubic_bezier_to(at(3., 12.), at(7.02944, 21.), at(3., 16.9706));
            pen.cubic_bezier_to(at(12., 3.), at(3., 7.02944), at(7.02944, 3.));
            pen.cubic_bezier_to(at(20.2941, 8.5), at(15.7292, 3.), at(18.9286, 5.26806));
            pen.move_to(at(15., 9.)); pen.line_to(at(18., 9.));
            pen.cubic_bezier_to(at(20.5607, 8.56066), at(19.4142, 9.), at(20.1213, 9.));
            pen.cubic_bezier_to(at(21., 6.), at(21., 8.12132), at(21., 7.41421));
            pen.line_to(at(21., 3.));
            paint(pen, color, window);
        }
        Glyph::Claude => {
            pen = stroke(2.2 * s);
            for (x, y) in [(12., 3.), (19., 6.), (21., 12.), (19., 18.), (12., 21.), (5., 18.), (3., 12.), (5., 6.)] {
                pen.move_to(at(12., 12.)); pen.line_to(at(x, y));
            }
            paint(pen, hue(0xd97757ff), window);
        }
        Glyph::OpenAi => { circle(&mut pen, 12., 12., 8., &at); circle(&mut pen, 12., 12., 3.2, &at); paint(pen, color, window); }
        Glyph::Gemini => {
            let mut fill = PathBuilder::fill();
            fill.move_to(at(12., 2.));
            for (x, y) in [(14.2, 9.8), (22., 12.), (14.2, 14.2), (12., 22.), (9.8, 14.2), (2., 12.), (9.8, 9.8)] { fill.line_to(at(x, y)); }
            fill.close();
            paint(fill, hue(0x1c69ffff), window);
        }
        Glyph::GitHub => { let mut fill = PathBuilder::fill(); circle(&mut fill, 12., 12., 9., &at); paint(fill, color, window); }
        Glyph::Notion => {
            pen.move_to(at(7., 4.)); pen.line_to(at(7., 20.)); pen.move_to(at(7., 4.)); pen.line_to(at(17., 20.));
            pen.move_to(at(17., 4.)); pen.line_to(at(17., 20.));
            paint(pen, color, window);
        }
        Glyph::Slack => {
            for (x0, y0, x1, y1, paint_c) in [(4., 9., 12., 9., 0x36c5f0ff), (15., 4., 15., 12., 0x2eb67dff), (9., 12., 9., 20., 0xe01e5aff), (12., 15., 20., 15., 0xecb22eff)] {
                let mut bar = stroke(3.2 * s);
                bar.move_to(at(x0, y0)); bar.line_to(at(x1, y1));
                paint(bar, hue(paint_c), window);
            }
        }
        Glyph::Linear => { circle(&mut pen, 12., 12., 8., &at); pen.move_to(at(7., 14.)); pen.line_to(at(17., 8.)); paint(pen, hue(0x5e6ad2ff), window); }
        Glyph::Shell => {
            let mut fill = PathBuilder::fill();
            fill.move_to(at(4., 5.)); fill.line_to(at(20., 5.)); fill.line_to(at(20., 16.));
            fill.cubic_bezier_to(at(17., 19.), at(20., 19.), at(18.5, 19.));
            fill.line_to(at(7., 19.)); fill.cubic_bezier_to(at(4., 16.), at(4., 19.), at(4., 17.5)); fill.close();
            paint(fill, hue(0x3a3a3cff), window);
            let mut prompt = stroke(1.8 * s);
            prompt.move_to(at(7., 9.)); prompt.line_to(at(10., 12.)); prompt.line_to(at(7., 15.));
            prompt.move_to(at(12., 15.)); prompt.line_to(at(17., 15.));
            paint(prompt, hue(0xffffffff), window);
        }
    }
}
fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(ref mut opt) = path.style { opt.line_cap = LineCap::Round; opt.line_join = LineJoin::Round; }
    path
}
fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k)); path.close();
}
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() { window.paint_path(path, color); }
}
