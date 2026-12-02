//! One-off canvas artwork for the Response Stream preview.

use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Glyph {
    Stop,
    Play,
    Retry,
    Close,
    Copy,
    Check,
    Steer,
    Clock,
    Alert,
}

pub(super) fn rule(dashed: bool, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let y = f32::from(bounds.origin.y) + f32::from(bounds.size.height) / 2.;
            let x0 = f32::from(bounds.origin.x);
            let x1 = x0 + f32::from(bounds.size.width);
            let mut path = stroke(0.5);
            if dashed {
                path = path.dash_array(&[px(2.5), px(2.5)]);
            }
            path.move_to(point(px(x0), px(y)));
            path.line_to(point(px(x1), px(y)));
            paint(path, color, window);
        },
    )
    .flex_1()
    .min_w(px(24.))
    .h(px(8.))
    .into_any_element()
}

pub(super) fn glyph(kind: Glyph, color: Hsla, size: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint_glyph(kind, color, bounds, window),
    )
    .w(px(size))
    .h(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn paint_glyph(kind: Glyph, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);
    let s = f32::from(bounds.size.width) / 24.;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut pen = stroke(1.6 * s);
    match kind {
        Glyph::Stop => round_rect(&mut pen, 5.6, 5.6, 12.8, 12.8, 3.2, &at),
        Glyph::Play => {
            pen.move_to(at(8.2, 6.2));
            pen.line_to(at(17.6, 12.));
            pen.line_to(at(8.2, 17.8));
            pen.close();
        }
        Glyph::Retry => {
            let (cx, cy, r) = (12., 12., 7.4);
            let k = r * 0.552_284_8;
            pen.move_to(at(cx + r * 0.55, cy - r * 0.84));
            pen.cubic_bezier_to(at(cx + r, cy), at(cx + r * 0.9, cy - r), at(cx + r, cy - k));
            pen.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
            pen.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
            pen.cubic_bezier_to(
                at(cx, cy - r * 0.15),
                at(cx - r, cy - k),
                at(cx - k, cy - r),
            );
            pen.move_to(at(20., 4.2));
            pen.line_to(at(20., 8.8));
            pen.line_to(at(15.4, 8.8));
        }
        Glyph::Close => {
            pen.move_to(at(6., 6.));
            pen.line_to(at(18., 18.));
            pen.move_to(at(18., 6.));
            pen.line_to(at(6., 18.));
        }
        Glyph::Copy => {
            round_rect(&mut pen, 9., 3.2, 10.2, 11.4, 1.8, &at);
            round_rect(&mut pen, 4.2, 8.4, 10.2, 11.4, 1.8, &at);
        }
        Glyph::Check => {
            pen.move_to(at(5., 12.8));
            pen.line_to(at(9.2, 17.));
            pen.line_to(at(19., 7.2));
        }
        Glyph::Steer => {
            let k = 6. * 0.552_284_8;
            pen.move_to(at(4., 20.));
            pen.line_to(at(4., 15.));
            pen.cubic_bezier_to(at(10., 9.), at(4., 15. - k), at(10. - k, 9.));
            pen.line_to(at(20., 9.));
            pen.move_to(at(16., 5.));
            pen.line_to(at(20., 9.));
            pen.line_to(at(16., 13.));
        }
        Glyph::Clock => {
            circle(&mut pen, 12., 12., 9., &at);
            pen.move_to(at(12., 8.));
            pen.line_to(at(12., 12.));
            pen.line_to(at(14.2, 14.2));
        }
        Glyph::Alert => {
            circle(&mut pen, 12., 12., 9., &at);
            pen.move_to(at(12., 8.));
            pen.line_to(at(12., 13.));
            pen.move_to(at(12., 16.5));
            pen.line_to(at(12.01, 16.5));
        }
    }
    paint(pen, color, window);
}

fn stroke(width: f32) -> PathBuilder {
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

fn circle(
    path: &mut PathBuilder,
    cx: f32,
    cy: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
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
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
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
