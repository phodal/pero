//! Bars, hour labels, the tooltip, and the pulse and arrow marks.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::gallery::Gallery;
use super::{
    format_ms, glide_ease, mix_hsla, nums, pct, pop_shadow, shade, slot_x, Geom, Sample, Skin,
    COUNT, GLOW, PLOT, TARGET, TIP_H,
};

pub(super) fn bar_face(geom: &Geom, bar_w: f32, sk: Skin) -> AnyElement {
    let mut fill = div().absolute().inset_0().rounded(px(3.)).overflow_hidden();
    let base_h = geom.height * geom.cut;
    let grad_h = (geom.height - base_h).max(0.);
    if base_h > 0.2 {
        let overlap = if grad_h > 0.2 { 0.5 } else { 0. };
        fill = fill.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(base_h + overlap))
                .bg(if geom.now { sk.blue } else { sk.bar }),
        );
    }
    if grad_h > 0.2 {
        fill = fill.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .h(px(grad_h))
                .bg(linear_gradient(
                    0.,
                    linear_color_stop(sk.pink, 0.),
                    linear_color_stop(sk.orange, 1.),
                )),
        );
    }
    if geom.now && geom.opacity > 0.04 {
        fill = fill.shadow(vec![shade(0., 0., 10., -2., GLOW)]);
    }
    let mut shell = div()
        .absolute()
        .left(px(geom.x - bar_w * 0.5))
        .bottom(px(geom.bottom))
        .w(px(bar_w))
        .h(px(geom.height.max(0.)))
        .opacity(geom.opacity)
        .child(fill);
    if geom.clip && geom.height > 8. {
        shell = shell.child(clip_mark(bar_w, sk.card));
    }
    shell.into_any_element()
}

pub(super) fn hour_hit(
    index: usize,
    geom: &Geom,
    bar_w: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let width = bar_w + 10.;
    div()
        .id(format!("latency-hour-{index}"))
        .absolute()
        .left(px(geom.x - width * 0.5))
        .bottom(px(geom.bottom - 8.))
        .w(px(width))
        .h(px(geom.height + 16.))
        .cursor_pointer()
        .on_hover(cx.listener(move |this, on: &bool, _, cx| {
            this.latency.point(index, *on);
            cx.notify();
        }))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.latency.pin(index);
            cx.stop_propagation();
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn hour_label(index: usize, label: u8, x: f32, ink: f32, sk: Skin) -> AnyElement {
    let width = 22.;
    let last = index + 1 == COUNT;
    let left = if last {
        x + 4. - width
    } else {
        x - width * 0.5
    };
    let el = div()
        .absolute()
        .left(px(left))
        .top(px(0.))
        .w(px(width))
        .h(px(14.))
        .text_size(px(10.))
        .line_height(px(14.))
        .font_features(nums())
        .text_color(mix_hsla(sk.faint, sk.ink, ink));
    let el = if last {
        el.text_right()
    } else {
        el.text_center()
    };
    el.child(format!("{label:02}")).into_any_element()
}

pub(super) fn tooltip(
    tip_n: u32,
    point: &Sample,
    index: usize,
    domain: f32,
    plot_w: f32,
    sk: Skin,
) -> AnyElement {
    let x = slot_x(index as f32, plot_w);
    let y = pct(point.p95, domain) / 100. * PLOT;
    let above = point.p95 > TARGET;
    let on_left = index > COUNT / 2;
    let mut tip = div()
        .absolute()
        .bottom(px(y - TIP_H * 0.5))
        .min_w(px(116.))
        .h(px(TIP_H))
        .px(px(10.))
        .py(px(8.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .rounded(px(8.))
        .bg(sk.card)
        .shadow(pop_shadow())
        .text_size(px(12.))
        .line_height(px(16.))
        .child(tip_head(point, sk))
        .child(tip_row(
            "p95",
            format_ms(point.p95),
            if above { sk.pink } else { sk.ink },
            sk,
        ))
        .child(tip_row("p50", format_ms(point.p50), sk.ink, sk));
    tip = if on_left {
        tip.right(px((plot_w - x + 10.).max(0.)))
    } else {
        tip.left(px(x + 10.))
    };
    tip.with_animation(
        format!("latency-tip-{tip_n}"),
        Animation::new(Duration::from_millis(160)).with_easing(glide_ease),
        |el, t| el.opacity(t.max(0.001)),
    )
    .into_any_element()
}

pub(super) fn tip_head(point: &Sample, sk: Skin) -> AnyElement {
    div()
        .h(px(16.))
        .flex()
        .items_center()
        .whitespace_nowrap()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.ink)
                .font_features(nums())
                .child(format!("{:02}:00", point.label)),
        )
        .child(
            div()
                .font_weight(FontWeight::NORMAL)
                .text_color(sk.muted)
                .child(format!(" \u{00b7} {} runs", point.runs)),
        )
        .into_any_element()
}

pub(super) fn tip_row(name: &str, value: String, value_color: Hsla, sk: Skin) -> AnyElement {
    div()
        .h(px(16.))
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .text_color(sk.muted)
        .child(name.to_string())
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(value_color)
                .font_features(nums())
                .child(value),
        )
        .into_any_element()
}

pub(super) fn clip_mark(bar_w: f32, color: Hsla) -> AnyElement {
    let width = bar_w + 4.;
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let x = bounds.origin.x.as_f32();
            let y = bounds.origin.y.as_f32();
            let w = bounds.size.width.as_f32();
            let h = bounds.size.height.as_f32();
            let tan = (-20f32).to_radians().tan();
            let cx = x + w * 0.5;
            let cy = y + h * 0.5;
            let at = |px_x: f32, py: f32| point(px(px_x), px(py + (px_x - cx) * tan));
            let mut path = PathBuilder::fill();
            path.move_to(at(x, cy - 1.));
            path.line_to(at(x + w, cy - 1.));
            path.line_to(at(x + w, cy + 1.));
            path.line_to(at(x, cy + 1.));
            path.close();
            paint(path, color, window);
        },
    )
    .absolute()
    .top(px(3.))
    .left(px(-2.))
    .w(px(width))
    .h(px(6.))
    .into_any_element()
}

#[derive(Clone, Copy)]
pub(super) enum Mark {
    Pulse,
    Arrow,
}

pub(super) fn mark(kind: Mark, size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_mark(kind, bounds, color, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn paint_mark(kind: Mark, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let (vb, width) = match kind {
        Mark::Pulse => (16., 1.6),
        Mark::Arrow => (24., 1.8),
    };
    let s = (w / vb).min(h / vb);
    let ox = bounds.origin.x.as_f32() + (w - vb * s) * 0.5;
    let oy = bounds.origin.y.as_f32() + (h - vb * s) * 0.5;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = pen(width * s);
    match kind {
        Mark::Pulse => {
            path.move_to(at(1.5, 8.5));
            path.line_to(at(4.1, 8.5));
            path.line_to(at(5.7, 4.5));
            path.line_to(at(8.3, 12.5));
            path.line_to(at(10.1, 7.));
            path.line_to(at(11.1, 8.5));
            path.line_to(at(14.5, 8.5));
        }
        Mark::Arrow => {
            path.move_to(at(4., 12.));
            path.line_to(at(20., 12.));
            path.move_to(at(15., 7.));
            path.line_to(at(20., 12.));
            path.line_to(at(15., 17.));
        }
    }
    paint(path, color, window);
}

pub(super) fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

pub(super) fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
