use std::f32::consts::TAU;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{
    LLM, N, Phase, ROOT_W, SPANS, Skin, Snap, TOOL, TraceWaterfallState, appear, axis_label,
    card_shadow, depth, ease, ease_io, fmt_axis, fmt_cost, fmt_dur, fmt_tok, fold_vis, hide_vis,
    icon_box, inner_w, inset_line, io_block, kids, kind_name, lane_x, nums, phase_clock,
    phase_name, phase_of, pill, pop_shadow, row_h, shown_cost, skin, snap, ticks, tint, track_w,
};
use crate::gallery::Gallery;
use crate::look::Look;
use crate::trace_waterfall_draw as mark;

pub(super) fn trace_waterfall_view(
    state: &TraceWaterfallState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let picture = snap(state);
    let head = header(&picture, &sk);
    let numbers = stat_row(&picture, &sk);
    let chart = body(state, &picture, &sk, cx);
    let mut root = div()
        .id("trace-waterfall")
        .w(px(ROOT_W))
        .flex()
        .flex_col()
        .font_family("Inter")
        .text_size(px(if sk.clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(sk.text)
        .cursor_pointer()
        .on_click(cx.listener(|g, _, _, cx| {
            g.trace_waterfall.pause();
            cx.notify();
        }));
    root = if sk.clean {
        root.rounded(px(12.))
            .bg(sk.card)
            .shadow(card_shadow(true))
            .child(head)
            .child(numbers)
            .child(chart)
    } else {
        root.p(px(4.))
            .rounded(px(20.))
            .bg(sk.tray)
            .child(head)
            .child(
                div()
                    .rounded(px(16.))
                    .bg(sk.card)
                    .shadow(card_shadow(false))
                    .child(numbers)
                    .child(chart),
            )
    };
    root.into_any_element()
}

fn header(snap: &Snap, sk: &Skin) -> AnyElement {
    let phase = if snap.running {
        Phase::Run
    } else {
        Phase::Done
    };
    let mut head = div().flex().items_center().gap(px(8.)).min_w(px(0.));
    head = if sk.clean {
        head.pt(px(12.))
            .pr(px(14.))
            .pb(px(12.))
            .pl(px(16.))
            .border_b(px(0.5))
            .border_color(sk.line)
    } else {
        head.pt(px(8.)).pr(px(8.)).pb(px(12.)).pl(px(12.))
    };
    head.child(
        div()
            .size(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .child(mark::spark(14., sk.accent)),
    )
    .child(
        div()
            .flex_none()
            .font_weight(if sk.clean {
                FontWeight::MEDIUM
            } else {
                FontWeight::SEMIBOLD
            })
            .text_color(sk.strong)
            .child("Trace"),
    )
    .child(
        div()
            .flex_1()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_size(px(if sk.clean { 13. } else { 13. }))
            .text_color(sk.muted)
            .child(SPANS[0].input),
    )
    .child(pill(
        sk,
        phase_name(phase, true),
        phase,
        true,
        phase == Phase::Run,
    ))
    .into_any_element()
}

fn stat_row(snap: &Snap, sk: &Skin) -> AnyElement {
    let items = [
        ("Duration", fmt_dur(snap.dur), snap.running, false),
        ("Cost", fmt_cost(snap.cost), snap.running, false),
        ("Tokens", fmt_tok(snap.tokens), snap.running, false),
        ("LLM calls", snap.llms.to_string(), false, false),
        ("Tool calls", snap.tools.to_string(), false, false),
        ("Errors", snap.errors.to_string(), false, snap.errors > 0),
    ];
    let mut row = div()
        .flex()
        .border_b(px(if sk.clean { 0.5 } else { 1. }))
        .border_color(sk.line)
        .py(px(if sk.clean { 12. } else { 14. }));
    let n = items.len();
    for (i, (name, value, live, bad)) in items.into_iter().enumerate() {
        let mut cell = div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(16.));
        if i == 0 {
            cell = cell.pl(px(22.));
        }
        if i + 1 == n {
            cell = cell.pr(px(10.));
        }
        if i > 0 {
            cell = cell
                .border_l(px(if sk.clean { 0.5 } else { 1. }))
                .border_color(sk.line);
        }
        let title = if sk.clean {
            name.to_uppercase()
        } else {
            name.to_string()
        };
        let shine = if live {
            0.62 + 0.38 * (phase_clock(1.1) * TAU).cos().abs()
        } else {
            1.
        };
        row = row.child(
            cell.child(
                div()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(if sk.clean { 10. } else { 12. }))
                    .line_height(px(16.))
                    .font_weight(if sk.clean {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(sk.muted)
                    .child(title),
            )
            .child(
                div()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(if sk.clean { 15. } else { 16. }))
                    .line_height(px(if sk.clean { 24. } else { 22. }))
                    .font_weight(if sk.clean {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::SEMIBOLD
                    })
                    .text_color(if bad { sk.err_fg } else { sk.ink })
                    .font_features(nums())
                    .opacity(shine)
                    .child(value),
            ),
        );
    }
    row.into_any_element()
}

fn body(
    state: &TraceWaterfallState,
    snap: &Snap,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let track = track_w(sk);
    let range = state.range_now().max(1.);
    let mut heights = [0f32; N];
    let mut rows = Vec::new();
    for i in 0..N {
        if !snap.lives[i].on {
            continue;
        }
        heights[i] = row_h(state, i, sk.row, sk.clean);
        rows.push(span_row(state, snap, sk, i, track, range, cx));
    }
    let rows_h: f32 = heights.iter().sum();
    let layer_h = sk.axis + 4. + rows_h + 18.;
    let mut chart = div().relative().pb(px(18.));
    chart = chart.child(grid(snap, sk, track, range, layer_h));
    chart = chart.child(axis_label(sk));
    chart = chart.child(div().pt(px(4.)).children(rows));
    chart = chart.child(placed_pop(state, snap, sk, &heights, false, cx));
    if let Some(id) = state.closing {
        if state.open != Some(id) {
            chart = chart.child(placed_pop(state, snap, sk, &heights, true, cx));
        }
    }
    chart.into_any_element()
}

fn grid(snap: &Snap, sk: &Skin, track: f32, range: f32, layer_h: f32) -> AnyElement {
    let mut layer = div()
        .absolute()
        .left(px(lane_x(sk)))
        .top(px(0.))
        .w(px(track))
        .h(px(layer_h))
        .overflow_hidden();
    for v in ticks(range, track) {
        let x = v / range * track;
        layer = layer.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(0.))
                .w(px(if sk.clean { 0.5 } else { 1. }))
                .h(px(layer_h))
                .bg(if v == 0. { sk.zero } else { sk.grid })
                .child(
                    div()
                        .absolute()
                        .top(px(if sk.clean { 7. } else { 8. }))
                        .left(px(6.))
                        .text_size(px(if sk.clean { 12. } else { 11. }))
                        .line_height(px(if sk.clean { 16. } else { 14. }))
                        .text_color(sk.muted)
                        .font_features(nums())
                        .whitespace_nowrap()
                        .child(fmt_axis(v)),
                ),
        );
    }
    if snap.running {
        let x = (snap.now / range * track).clamp(0., track);
        let (dot, dx, dy) = if sk.clean { (5., 2., 2.5) } else { (6., 2.5, 3.) };
        layer = layer.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(0.))
                .w(px(1.))
                .h(px(layer_h))
                .bg(sk.now),
        );
        layer = layer.child(
            div()
                .absolute()
                .left(px(x - dx))
                .top(px(sk.axis - dy))
                .size(px(dot))
                .rounded(px(dot))
                .bg(sk.accent)
                .shadow(vec![
                    BoxShadow::new(px(0.), px(0.), sk.card).spread_radius(px(3.)),
                ]),
        );
    }
    layer.into_any_element()
}

fn span_row(
    state: &TraceWaterfallState,
    snap: &Snap,
    sk: &Skin,
    i: usize,
    track: f32,
    range: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let span = &SPANS[i];
    let open = state.open == Some(i as u8);
    let kids_on: Vec<usize> = kids(i).filter(|k| snap.lives[*k].on).collect();
    let fold = if kids_on.is_empty() {
        0.
    } else {
        fold_vis(state, i, sk.clean)
    };
    let h = row_h(state, i, sk.row, sk.clean);
    let fade = (appear(state, i, sk.clean) * hide_vis(state, i, sk.clean)).clamp(0., 1.);
    let id = i as u8;
    let wave = state.wave;
    let chev = if kids_on.is_empty() {
        div()
            .w(px(16.))
            .h(px(20.))
            .mr(px(4.))
            .flex_none()
            .into_any_element()
    } else {
        let chip = sk.chip;
        div()
            .id(format!("trw-fold-{wave}-{id}"))
            .w(px(16.))
            .h(px(20.))
            .mr(px(4.))
            .rounded(px(if sk.clean { 4. } else { 5. }))
            .flex_none()
            .relative()
            .cursor_pointer()
            .hover(move |el| el.bg(chip))
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                g.trace_waterfall.toggle_fold(id);
                cx.notify();
            }))
            .child(
                div()
                    .absolute()
                    .opacity((1. - fold).max(0.001))
                    .child(mark::caret(12., sk.muted, false)),
            )
            .child(
                div()
                    .absolute()
                    .opacity(fold.max(0.001))
                    .child(mark::caret(12., sk.muted, true)),
            )
            .into_any_element()
    };
    let phase = phase_of(snap, i);
    let mut name = div()
        .w(px(sk.name))
        .h(px(sk.row))
        .line_height(px(sk.row))
        .flex()
        .items_center()
        .flex_none()
        .min_w(px(0.))
        .overflow_hidden();
    let levels = depth(i).min(8);
    if levels > 0 {
        let mut guides = div().flex().h(px(sk.row)).flex_none();
        for _ in 0..levels {
            guides = guides.child(
                div().relative().w(px(14.)).h(px(sk.row)).child(
                    div()
                        .absolute()
                        .left(px(if sk.clean { 7.75 } else { 7.5 }))
                        .top(px(0.))
                        .w(px(if sk.clean { 0.5 } else { 1. }))
                        .h(px(sk.row))
                        .bg(sk.guide),
                ),
            );
        }
        name = name.child(guides);
    }
    name = name.child(chev).child(icon_box(
        sk,
        span.logo,
        20.,
        if sk.clean { 5. } else { 6. },
        12.,
    ));
    let title_color = if sk.clean && !kids_on.is_empty() {
        sk.strong
    } else {
        sk.ink
    };
    name = name.child(
        div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .items_center()
            .gap(px(6.))
            .overflow_hidden()
            .child(
                div()
                    .flex_none()
                    .max_w_full()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(13.))
                    .text_color(title_color)
                    .font_weight(if kids_on.is_empty() {
                        FontWeight::NORMAL
                    } else {
                        FontWeight::MEDIUM
                    })
                    .child(span.name),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(12.))
                    .text_color(sk.muted)
                    .child(span.detail),
            ),
    );
    if fold > 0.02 && !kids_on.is_empty() {
        let n = desc_on(snap, i);
        let chip_h = 18. * (0.9 + 0.1 * fold);
        name = name.child(
            div()
                .ml(px(6.))
                .h(px(chip_h))
                .px(px(if sk.clean { 5. } else { 6. }))
                .flex_none()
                .flex()
                .items_center()
                .rounded(px(if sk.clean { 4. } else { 999. }))
                .bg(sk.chip)
                .text_size(px(11. * (0.9 + 0.1 * fold)))
                .line_height(px(chip_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.text)
                .font_features(nums())
                .opacity(fold.max(0.001))
                .child(format!("+{n}")),
        );
    }
    if phase == Phase::Run && kids_on.is_empty() {
        let turn = phase_clock(0.9);
        name = name.child(
            div()
                .ml(px(4.))
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .child(mark::spin(12., sk.brand_fg, turn)),
        );
    } else if phase == Phase::Fail {
        name = name.child(
            div()
                .ml(px(4.))
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .child(mark::alert(12., sk.err_fg)),
        );
    }
    let mut row = div()
        .id(format!("trw-row-{wave}-{id}"))
        .h(px(h))
        .overflow_hidden()
        .flex()
        .items_center()
        .pl(px(10.))
        .pr(px(16.))
        .cursor_pointer()
        .opacity(fade.max(0.001))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.trace_waterfall.toggle_open(id);
            cx.notify();
        }));
    if open {
        row = row.bg(sk.selected);
    } else {
        let hover = sk.hover;
        row = row.hover(move |el| el.bg(hover));
    }
    row.child(name)
        .child(track_el(state, snap, sk, i, track, range, open, fold))
        .into_any_element()
}

fn desc_on(snap: &Snap, i: usize) -> usize {
    let mut n = 0;
    for k in kids(i) {
        if snap.lives[k].on {
            n += 1 + desc_on(snap, k);
        }
    }
    n
}

fn track_el(
    state: &TraceWaterfallState,
    snap: &Snap,
    sk: &Skin,
    i: usize,
    track: f32,
    range: f32,
    open: bool,
    fold: f32,
) -> AnyElement {
    let live = snap.lives[i];
    let span = &SPANS[i];
    let paint = tint(sk.clean, span.kind, live.done && span.fail);
    let born = state.born[i].unwrap_or_else(Instant::now);
    let wait = state.delay_ms[i] as f32 / 1000.;
    let age = (born.elapsed().as_secs_f32() - wait - 0.06).max(0.);
    let wipe = ease((age / 0.56).min(1.), sk.clean);
    let full = (live.dur / range * track).max(3.);
    let width = full * wipe;
    let x = live.start / range * track;
    let running = !live.done;
    let edge = if open || !sk.clean { 1. } else { 0.5 };
    let edge_c = if open { paint.mark } else { paint.edge };
    let mut bar = div()
        .absolute()
        .left(px(x))
        .top(px((sk.row - sk.bar) / 2.))
        .w(px(width.max(0.)))
        .h(px(sk.bar))
        .rounded(px(if sk.clean { 4. } else { 5. }))
        .overflow_hidden()
        .bg(paint.bg)
        .opacity((1. - 0.25 * fold).max(0.001))
        .shadow(vec![inset_line(edge, edge_c)]);
    if !open {
        let hot = paint.mark;
        bar = bar.hover(move |el| el.shadow(vec![inset_line(1., hot)]));
    }
    if running && width > 2. {
        let t = (born.elapsed().as_secs_f32() % 1.5) / 1.5;
        let sweep_x = -60. + (width + 60.) * t;
        let card = sk.card;
        bar = bar.child(
            div()
                .absolute()
                .left(px(sweep_x))
                .top(px(0.))
                .w(px(60.))
                .h(px(sk.bar))
                .flex()
                .opacity(0.7)
                .child(div().w(px(30.)).h(px(sk.bar)).bg(linear_gradient(
                    90.,
                    linear_color_stop(card.opacity(0.), 0.),
                    linear_color_stop(card.opacity(1.), 1.),
                )))
                .child(div().w(px(30.)).h(px(sk.bar)).bg(linear_gradient(
                    90.,
                    linear_color_stop(card.opacity(1.), 0.),
                    linear_color_stop(card.opacity(0.), 1.),
                ))),
        );
        let glow = 0.45 + 0.55 * (0.5 + 0.5 * (phase_clock(1.1) * TAU).cos());
        let edge_c = paint.edge;
        bar = bar.child(
            div()
                .absolute()
                .right(px(0.))
                .top(px(0.))
                .w(px(width.min(28.)))
                .h(px(sk.bar))
                .opacity(glow)
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(edge_c.opacity(0.), 0.),
                    linear_color_stop(edge_c, 1.),
                )),
        );
    }
    let mut lane = div()
        .flex_1()
        .min_w(px(0.))
        .h(px(sk.row))
        .ml(px(14.))
        .relative()
        .overflow_hidden()
        .child(bar);
    if fold > 0.04 {
        lane = lane.child(folded_marks(snap, sk, i, track, range, fold));
    }
    lane = lane.child(tag(state, snap, sk, i, track, open, x, width));
    lane.into_any_element()
}

fn folded_marks(snap: &Snap, sk: &Skin, i: usize, track: f32, range: f32, fold: f32) -> AnyElement {
    let mut host = div().absolute().inset_0();
    let mut marks = Vec::new();
    collect_marks(snap, i, &mut marks);
    let h = if sk.clean { 5. } else { 6. };
    for k in marks {
        let live = snap.lives[k];
        let paint = tint(sk.clean, SPANS[k].kind, live.done && SPANS[k].fail);
        let x = live.start / range * track;
        let w = (live.dur / range * track).max(2.);
        host = host.child(
            div()
                .absolute()
                .left(px(x))
                .top(px((sk.row - h * (0.2 + 0.8 * fold)) / 2.))
                .w(px(w))
                .h(px(h * (0.2 + 0.8 * fold)))
                .rounded(px(if sk.clean { 1.5 } else { 2. }))
                .bg(paint.mark)
                .opacity((fold * if sk.clean { 0.9 } else { 0.85 }).max(0.001)),
        );
    }
    host.into_any_element()
}

fn collect_marks(snap: &Snap, i: usize, out: &mut Vec<usize>) {
    for k in kids(i) {
        if !snap.lives[k].on {
            continue;
        }
        if SPANS[k].kind == LLM || SPANS[k].kind == TOOL {
            out.push(k);
        }
        collect_marks(snap, k, out);
    }
}

fn tag(
    state: &TraceWaterfallState,
    snap: &Snap,
    sk: &Skin,
    i: usize,
    track: f32,
    open: bool,
    x: f32,
    width: f32,
) -> AnyElement {
    let live = snap.lives[i];
    let cost = shown_cost(snap, i);
    let mut text = fmt_dur(live.dur);
    if let Some(c) = cost {
        text.push_str(" · ");
        text.push_str(&fmt_cost(c));
    }
    let slow = state.slow == Some(i as u8);
    let label_w = text.chars().count() as f32 * 6.4 + if slow { 58. } else { 0. } + 8.;
    let end = x + width;
    let side = if end + 6. + label_w <= track {
        0
    } else if width >= label_w + 10. {
        1
    } else if x >= label_w + 6. {
        2
    } else {
        1
    };
    let failed = live.done && SPANS[i].fail;
    let color = if failed {
        sk.err_fg
    } else if side == 1 {
        tint(sk.clean, SPANS[i].kind, false).ink
    } else {
        sk.text
    };
    let pop = if slow {
        ease(
            (state.slow_at.elapsed().as_secs_f32() / 0.26).min(1.),
            sk.clean,
        )
    } else {
        1.
    };
    let mut chip = div()
        .absolute()
        .top(px((sk.row - 18.) / 2.))
        .h(px(18.))
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(4.))
        .rounded(px(if sk.clean { 4. } else { 5. }))
        .text_size(px(if sk.clean { 12. } else { 11.5 }))
        .line_height(px(18.))
        .text_color(color)
        .font_features(nums())
        .whitespace_nowrap();
    if side == 0 {
        chip = chip.left(px(end + 2.));
    } else if side == 2 {
        chip = chip.left(px((x - 2. - label_w).max(0.))).flex_row_reverse();
    } else {
        chip = chip
            .left(px((end - 2. - label_w).max(0.)))
            .flex_row_reverse();
    }
    if side != 1 && !open {
        chip = chip.bg(sk.card);
    }
    let amount = if !live.done {
        0.62 + 0.38 * (phase_clock(1.1) * TAU).cos().abs()
    } else {
        1.
    };
    chip = chip.child(div().opacity(amount).line_height(px(18.)).child(text));
    if slow {
        let h = 16. * (0.9 + 0.1 * pop);
        let word = if sk.clean { "SLOWEST" } else { "Slowest" };
        chip = chip.child(
            div()
                .h(px(h))
                .px(px(5.))
                .flex()
                .items_center()
                .rounded(px(4.))
                .bg(sk.slow_bg)
                .text_size(px((if sk.clean { 10. } else { 10.5 }) * (0.9 + 0.1 * pop)))
                .line_height(px(h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.slow_fg)
                .opacity(pop.max(0.001))
                .child(word),
        );
    }
    chip.into_any_element()
}

fn placed_pop(
    state: &TraceWaterfallState,
    snap: &Snap,
    sk: &Skin,
    heights: &[f32; N],
    closing: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let Some(id) = (if closing { state.closing } else { state.open }) else {
        return div().into_any_element();
    };
    let i = id as usize;
    if i >= N || !snap.lives[i].on {
        return div().into_any_element();
    }
    let mut y = 0.;
    for k in 0..i {
        y += heights[k];
    }
    let pop_w = if sk.clean { 320_f32 } else { 330. };
    let pop_w = pop_w.min(inner_w(sk) - 16.);
    let guess = 240.;
    let below = sk.axis + 4. + y + heights[i] + 6.;
    let above = sk.axis + 4. + y - guess - 6.;
    let room = sk.axis + 4. + heights.iter().sum::<f32>() + 18.;
    let top = if below + guess > room + 24. && above > 0. {
        above
    } else {
        below
    };
    let alpha = if closing {
        let t = state
            .close_at
            .map(|at| at.elapsed().as_secs_f32())
            .unwrap_or(0.16)
            / 0.16;
        1. - ease_io(t.min(1.))
    } else {
        let t = state
            .open_at
            .map(|at| at.elapsed().as_secs_f32())
            .unwrap_or(0.)
            / 0.22;
        ease(t, sk.clean)
    };
    let rise = -4. * (1. - alpha);
    let bar_x = lane_x(sk) + snap.lives[i].start / state.range_now().max(1.) * track_w(sk);
    let left = bar_x.clamp(8., inner_w(sk) - pop_w - 8.);
    div()
        .id(format!("trw-pop-{}-{id}-{}", state.wave, closing as u8))
        .absolute()
        .left(px(left))
        .top(px(top + rise))
        .w(px(pop_w))
        .opacity(alpha.max(0.001))
        .cursor_default()
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.trace_waterfall.auto = false;
            cx.notify();
        }))
        .child(pop_card(state, snap, sk, i, pop_w, cx))
        .into_any_element()
}

fn pop_card(
    state: &TraceWaterfallState,
    snap: &Snap,
    sk: &Skin,
    i: usize,
    pop_w: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let span = &SPANS[i];
    let live = snap.lives[i];
    let phase = phase_of(snap, i);
    let extra = if !span.model.is_empty() {
        span.model
    } else {
        span.detail
    };
    let who = if extra.is_empty() {
        kind_name(span.kind).to_string()
    } else {
        format!("{} · {}", kind_name(span.kind), extra)
    };
    let id = i as u8;
    let close = div()
        .id(format!("trw-x-{}-{id}", state.wave))
        .size(px(28.))
        .mt(px(-2.))
        .mr(px(-4.))
        .ml(px(4.))
        .rounded(px(if sk.clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .cursor_pointer()
        .hover({
            let chip = sk.chip;
            move |el| el.bg(chip)
        })
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.trace_waterfall.pause();
            cx.notify();
        }))
        .child(mark::cross(14., sk.muted));
    let mut facts: Vec<(&'static str, String)> = vec![
        ("Duration", fmt_dur(live.dur)),
        ("Started", format!("+{}", fmt_dur(live.start))),
    ];
    if let Some(c) = shown_cost(snap, i) {
        facts.push(("Cost", fmt_cost(c)));
    }
    if live.tin > 0 {
        facts.push(("Tokens in", fmt_tok(live.tin)));
    }
    if live.tout > 0 {
        facts.push(("Tokens out", fmt_tok(live.tout)));
    }
    let descendants = desc_on(snap, i);
    if descendants > 0 {
        facts.push(("Spans", descendants.to_string()));
    }
    let gap = 8.;
    let pad_x = if sk.clean { 10. } else { 12. };
    let cell_w = (pop_w - 24. - pad_x * 2. - gap * 2.) / 3.;
    let mut grid = div()
        .flex()
        .flex_wrap()
        .gap(px(gap))
        .px(px(pad_x))
        .py(px(if sk.clean { 8. } else { 10. }))
        .rounded(px(if sk.clean { 8. } else { 10. }))
        .bg(sk.wash);
    if sk.clean {
        grid = grid.shadow(vec![inset_line(0.5, sk.line)]);
    }
    for (name, value) in facts {
        let title = if sk.clean {
            name.to_uppercase()
        } else {
            name.to_string()
        };
        grid = grid.child(
            div()
                .w(px(cell_w.max(40.)))
                .child(
                    div()
                        .text_size(px(if sk.clean { 10. } else { 11. }))
                        .line_height(px(if sk.clean { 16. } else { 14. }))
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(sk.muted)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(if sk.clean { 13. } else { 13. }))
                        .line_height(px(if sk.clean { 20. } else { 18. }))
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(sk.ink)
                        .font_features(nums())
                        .child(value),
                ),
        );
    }
    let mut card = div()
        .w(px(pop_w))
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(if sk.clean { 10. } else { 16. }))
        .bg(sk.card)
        .shadow(pop_shadow(sk.clean))
        .child(
            div()
                .flex()
                .items_center()
                .min_w(px(0.))
                .child(icon_box(
                    sk,
                    span.logo,
                    28.,
                    if sk.clean { 6. } else { 8. },
                    15.,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_size(px(if sk.clean { 13. } else { 13.5 }))
                                .line_height(px(18.))
                                .font_weight(if sk.clean {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::SEMIBOLD
                                })
                                .text_color(sk.strong)
                                .child(span.name),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(sk.muted)
                                .child(who),
                        ),
                )
                .child(pill(sk, phase_name(phase, false), phase, false, false))
                .child(close),
        )
        .child(grid);
    if live.done && !span.error.is_empty() {
        card = card.child(
            div()
                .flex()
                .gap(px(8.))
                .p(px(8.))
                .px(px(10.))
                .rounded(px(if sk.clean { 8. } else { 10. }))
                .bg(sk.err_bg)
                .text_size(px(if sk.clean { 12. } else { 12.5 }))
                .line_height(px(if sk.clean { 16. } else { 17. }))
                .text_color(sk.err_fg)
                .child(div().mt(px(if sk.clean { 2. } else { 2.5 })).flex_none().child(mark::alert(12., sk.err_fg)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .whitespace_normal()
                        .child(span.error),
                ),
        );
    }
    card = card.child(io_block(sk, "Input", span.input));
    if live.done && !span.output.is_empty() {
        card = card.child(io_block(sk, "Output", span.output));
    }
    card.into_any_element()
}
