//! Spark and stat marks for Scheduled Runs.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::StatIcon;

pub(super) fn spark(color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy, s) = fit(bounds, 16.);
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut path = fill_pen();
            path.move_to(at(8., 1.75));
            path.cubic_bezier_to(at(12.25, 6.), at(8.3, 4.65), at(9.35, 5.7));
            path.cubic_bezier_to(at(8., 10.25), at(9.35, 6.3), at(8.3, 7.35));
            path.cubic_bezier_to(at(3.75, 6.), at(7.7, 7.35), at(6.65, 6.3));
            path.cubic_bezier_to(at(8., 1.75), at(6.65, 5.7), at(7.7, 4.65));
            path.close();
            path.move_to(at(12.25, 9.5));
            path.cubic_bezier_to(at(14.15, 11.4), at(12.4, 10.8), at(12.85, 11.25));
            path.cubic_bezier_to(at(12.25, 13.3), at(12.85, 11.55), at(12.4, 12.));
            path.cubic_bezier_to(at(10.35, 11.4), at(12.1, 12.), at(11.65, 11.55));
            path.cubic_bezier_to(at(12.25, 9.5), at(11.65, 11.25), at(12.1, 10.8));
            path.close();
            paint(path, color, window);
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn stat_icon(kind: StatIcon, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy, s) = fit(bounds, 16.);
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut path = pen(1.4 * s);
            match kind {
                StatIcon::Files => {
                    path.move_to(at(4., 2.5));
                    path.line_to(at(9., 2.5));
                    path.line_to(at(12., 5.5));
                    path.line_to(at(12., 13.5));
                    path.line_to(at(4., 13.5));
                    path.close();
                    path.move_to(at(9., 2.5));
                    path.line_to(at(9., 5.5));
                    path.line_to(at(12., 5.5));
                }
                StatIcon::Pr => {
                    circle(&mut path, 4.5, 3.75, 1.5, &at);
                    circle(&mut path, 4.5, 12.25, 1.5, &at);
                    circle(&mut path, 11.5, 12.25, 1.5, &at);
                    path.move_to(at(4.5, 5.25));
                    path.line_to(at(4.5, 10.75));
                    path.move_to(at(11.5, 10.75));
                    path.line_to(at(11.5, 8.));
                    path.cubic_bezier_to(at(9.5, 6.), at(11.5, 6.895), at(10.605, 6.));
                    path.line_to(at(7.5, 6.));
                }
                StatIcon::Tests => {
                    circle(&mut path, 8., 8., 5.5, &at);
                    path.move_to(at(5.75, 8.25));
                    path.line_to(at(7.25, 9.75));
                    path.line_to(at(10.25, 6.5));
                }
                StatIcon::Messages => {
                    path.move_to(at(3., 3.5));
                    path.line_to(at(13., 3.5));
                    path.line_to(at(13., 11.));
                    path.line_to(at(7.5, 11.));
                    path.line_to(at(4.5, 13.5));
                    path.line_to(at(4.5, 11.));
                    path.line_to(at(3., 11.));
                    path.close();
                }
                StatIcon::Issues => {
                    circle(&mut path, 8., 8., 5.5, &at);
                    paint(path, color, window);
                    let mut dot = pen(1.4 * s);
                    circle(&mut dot, 8., 8., 1., &at);
                    paint(dot, color, window);
                    let mut fill = fill_pen();
                    circle(&mut fill, 8., 8., 1., &at);
                    paint(fill, color, window);
                    return;
                }
                StatIcon::Links => {
                    path.move_to(at(6.5, 9.5));
                    path.line_to(at(9.5, 6.5));
                    path.move_to(at(5.75, 7.25));
                    path.line_to(at(4.75, 8.25));
                    path.cubic_bezier_to(at(4.75, 11.25), at(3.92, 9.08), at(3.92, 10.42));
                    path.cubic_bezier_to(at(7.75, 11.25), at(5.58, 12.08), at(6.92, 12.08));
                    path.line_to(at(8.75, 10.25));
                    path.move_to(at(10.25, 8.75));
                    path.line_to(at(11.25, 7.75));
                    path.cubic_bezier_to(at(11.25, 4.75), at(12.08, 6.92), at(12.08, 5.58));
                    path.cubic_bezier_to(at(8.25, 4.75), at(10.42, 3.92), at(9.08, 3.92));
                    path.line_to(at(7.25, 5.75));
                }
            }
            paint(path, color, window);
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

fn fit(bounds: Bounds<Pixels>, vb: f32) -> (f32, f32, f32) {
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let s = if vb <= 0. { 1. } else { (w / vb).min(h / vb) };
    (
        bounds.origin.x.as_f32() + (w - vb * s) * 0.5,
        bounds.origin.y.as_f32() + (h - vb * s) * 0.5,
        s,
    )
}

fn fill_pen() -> PathBuilder {
    PathBuilder::fill()
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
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
