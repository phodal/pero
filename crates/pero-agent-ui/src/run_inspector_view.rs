//! Run Inspector tree, call bars, and the open trace.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_tree_draw::{
    chevron, hue, logo as logo_el, node_shadow, paint_wires, stamp, tile_shadow, tool_mark,
    Chevron, Dot, Logo, Seg, Skin, Stamp, Tool, Wire,
};
use super::gallery::Gallery;
use super::run_inspector::{
    alive, calls_of, card_cost, card_lift, card_w, clip, done_at, dur_card, dur_fact, elapsed_sec,
    kid_x, link_of, money, natural_h, rise_of, started_count, Agent, Bars, Call, Mark,
    RunInspectorState, AGENTS, BESIDE, CALLS, CANVAS,
};

pub(crate) fn tree(
    state: &RunInspectorState,
    skin: &Skin,
    ink: &Bars,
    cx: &mut Context<Gallery>,
    t: f32,
    open: Option<u8>,
    clean: bool,
    orch: f32,
    shown: [f32; 5],
    live: [bool; 5],
    kids: &[usize],
    level_y: f32,
    tree_h: f32,
    leave: f32,
) -> AnyElement {
    let card = card_w(clean);
    let insp_x = orch + card + BESIDE;
    let (wires, dots) = wires_of(
        state, skin, clean, orch, shown, live, kids, level_y, leave, card, insp_x,
    );
    let link = skin.link;
    let width = skin.link_w;
    let paper = skin.paper;
    let dash = if live[4] {
        Some((
            orch + card,
            insp_x,
            (shown[0].min(shown[4]) / 2.).round(),
            link_of(state.born[4], clean),
        ))
    } else {
        None
    };
    let mut layer = div().relative().w(px(CANVAS)).h(px(tree_h)).child(
        div().absolute().inset_0().child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| {
                    paint_wires(bounds, &wires, &[], paper, width, window);
                    if let Some((x0, x1, y, alpha)) = dash {
                        paint_dash(bounds, x0, x1, y, link.opacity(alpha), width, window);
                    }
                },
            )
            .size_full(),
        ),
    );
    if live[0] {
        layer = layer.child(node_el(
            state, skin, ink, 0, orch, 0., shown[0], false, t, open, cx,
        ));
    }
    if live[4] {
        layer = layer.child(node_el(
            state, skin, ink, 4, insp_x, 0., shown[4], false, t, open, cx,
        ));
    }
    for (slot, &i) in kids.iter().enumerate() {
        let h = shown[i] * (1. - leave);
        if h < 1. {
            continue;
        }
        layer = layer.child(node_el(
            state,
            skin,
            ink,
            i as u8,
            kid_x(slot, clean),
            level_y,
            h,
            true,
            t,
            open,
            cx,
        ));
    }
    for dot in dots {
        layer = layer.child(dot_el(dot.0, dot.1, skin, dot.2));
    }
    layer.into_any_element()
}

fn wires_of(
    state: &RunInspectorState,
    skin: &Skin,
    clean: bool,
    orch: f32,
    shown: [f32; 5],
    live: [bool; 5],
    kids: &[usize],
    level_y: f32,
    leave: f32,
    card: f32,
    _insp_x: f32,
) -> (Vec<Wire>, Vec<(f32, f32, f32)>) {
    let mut wires = Vec::new();
    let mut dots = Vec::new();
    if kids.is_empty() || leave > 0.98 {
        return (wires, dots);
    }
    let cx = orch + card / 2.;
    let y0 = shown[0];
    let mid = ((y0.max(if live[4] { shown[4] } else { y0 }) + level_y) / 2.).round();
    let mut stem = 0_f32;
    let mut reveals = Vec::new();
    for &i in kids {
        let reveal = link_of(state.born[i], clean) * (1. - leave);
        stem = stem.max(reveal);
        reveals.push(reveal);
    }
    wires.push(Wire {
        segs: vec![Seg::M(cx, y0), Seg::L(cx, mid.max(y0))],
        color: skin.link,
        width: skin.link_w,
        reveal: stem,
    });
    for (slot, _) in kids.iter().enumerate() {
        let x1 = kid_x(slot, clean) + card / 2.;
        let y1 = level_y;
        wires.push(Wire {
            segs: branch(cx, mid, x1, y1),
            color: skin.link,
            width: skin.link_w,
            reveal: reveals[slot],
        });
    }
    if stem > 0.02 {
        dots.push((cx, y0, stem));
    }
    if live[4] {
        let y = (shown[0].min(shown[4]) / 2.).round();
        let alpha = link_of(state.born[4], clean);
        if alpha > 0.02 {
            dots.push((orch + card, y, alpha));
        }
    }
    (wires, dots)
}

fn branch(x0: f32, mid: f32, x1: f32, y1: f32) -> Vec<Seg> {
    let dx = x1 - x0;
    if dx.abs() < 12. {
        return vec![Seg::M(x0, mid), Seg::L(x0, y1)];
    }
    let sign = dx.signum();
    let adx = dx.abs();
    let g = 8_f32.min(adx / 2.).min(((y1 - mid) / 2.).max(0.));
    let v = 8_f32.min((adx / 2. - g).max(0.)).min(8.);
    vec![
        Seg::M(x0, (mid - v).max(0.)),
        Seg::Q(x0, mid, x0 + sign * v, mid),
        Seg::L(x1 - sign * g, mid),
        Seg::Q(x1, mid, x1, mid + g),
        Seg::L(x1, y1),
    ]
}

fn paint_dash(
    bounds: Bounds<Pixels>,
    x0: f32,
    x1: f32,
    y: f32,
    color: Hsla,
    width: f32,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let mut path = stroke(width);
    path.move_to(point(px(ox + x0), px(oy + y)));
    path.line_to(point(px(ox + x1), px(oy + y)));
    let path = path.dash_array(&[px(3.), px(4.)]);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn stop(color: Hsla, at: f32) -> LinearColorStop {
    LinearColorStop {
        color,
        percentage: at,
    }
}
fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn dot_el(x: f32, y: f32, skin: &Skin, alpha: f32) -> AnyElement {
    let (fill, color, w) = (skin.paper, skin.link, skin.link_w);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            paint_wires(
                bounds,
                &[],
                &[Dot {
                    x: 6.,
                    y: 6.,
                    color,
                    alpha,
                }],
                fill,
                w,
                window,
            );
        },
    )
    .absolute()
    .left(px(x - 6.))
    .top(px(y - 6.))
    .size(px(12.))
    .into_any_element()
}

fn node_el(
    state: &RunInspectorState,
    skin: &Skin,
    ink: &Bars,
    i: u8,
    x: f32,
    y: f32,
    h: f32,
    kid: bool,
    t: f32,
    open: Option<u8>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let delay = if kid { 0.16 } else { 0. };
    let rise = rise_of(state.born[i as usize], delay, clean);
    let leave = if kid {
        state.fold_p(0.28, false, clean)
    } else {
        0.
    };
    let opacity = rise * state.node_opacity(i as usize, clean) * (1. - leave);
    let natural = natural_h(i, t, state.more[i as usize], open, clean);
    let clip = rise < 0.995 || h + 0.6 < natural || leave > 0.01;
    let shift = (1. - rise) * 6.;
    let face = face_el(state, skin, ink, i, t, open, cx);
    let mut shell = div()
        .id(format!("rin-node-{}-{i}", state.wave))
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(card_w(clean)))
        .h(px(h.max(1.)))
        .opacity(opacity)
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.run_inspector.pick(i);
            cx.notify();
        }))
        .child(div().w_full().mt(px(shift)).child(face));
    if clip {
        shell = shell.overflow_hidden();
    }
    shell.into_any_element()
}

fn face_el(
    state: &RunInspectorState,
    skin: &Skin,
    ink: &Bars,
    i: u8,
    t: f32,
    open: Option<u8>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let top = top_row(state, skin, i, t);
    let task = task_row(skin, &AGENTS[i as usize]);
    let trace = trace_el(state, skin, ink, i, t, open, cx);
    let meta = meta_row(state, skin, i, t, cx);
    if skin.clean {
        let mut col = div()
            .w_full()
            .rounded(px(8.))
            .bg(skin.paper)
            .shadow(node_shadow(skin))
            .pt(px(10.))
            .px(px(10.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .hover({
                let lift = card_lift(true);
                move |el| el.shadow(lift.clone())
            })
            .child(top)
            .child(div().mt(px(6.)).child(task));
        if let Some(trace) = trace {
            let wide = div().pt(px(8.)).ml(px(-6.)).w(px(card_w(true) - 8.));
            col = col.child(wide.child(trace));
        }
        col.child(div().mt(px(6.)).child(meta)).into_any_element()
    } else {
        let inner = div()
            .w_full()
            .rounded(px(12.))
            .bg(skin.paper)
            .shadow(node_shadow(skin))
            .pt(px(9.))
            .px(px(10.))
            .pb(px(10.))
            .hover({
                let lift = card_lift(false);
                move |el| el.shadow(lift.clone())
            })
            .child(top)
            .child(div().mt(px(6.)).child(task));
        let mut col = div()
            .w_full()
            .rounded(px(16.))
            .bg(skin.tray)
            .py(px(4.))
            .px(px(4.))
            .flex()
            .flex_col()
            .child(inner);
        if let Some(trace) = trace {
            col = col.child(div().mt(px(4.)).child(trace));
        }
        col.child(meta).into_any_element()
    }
}

fn top_row(state: &RunInspectorState, skin: &Skin, i: u8, t: f32) -> AnyElement {
    let agent = &AGENTS[i as usize];
    let done = done_at(agent.at, agent.end, t);
    let name_lh = if skin.clean { 16. } else { 17. };
    let model_lh = if skin.clean { 14. } else { 15. };
    let model_size = if skin.clean { 11. } else { 11.5 };
    let weight = if skin.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    div()
        .h(px(if skin.clean { 30. } else { 32. }))
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(avatar(agent.logo, skin))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(clip(
                    agent.name,
                    13.,
                    name_lh,
                    if skin.clean { skin.strong } else { skin.ink },
                    weight,
                ))
                .child(clip(
                    agent.model,
                    model_size,
                    model_lh,
                    skin.muted,
                    FontWeight::NORMAL,
                )),
        )
        .child(status_chip(done, skin, format!("rin-{}-{i}", state.wave)))
        .into_any_element()
}

fn avatar(kind: Logo, skin: &Skin) -> AnyElement {
    let size = if skin.clean { 22. } else { 24. };
    div()
        .size(px(size))
        .rounded(px(if skin.clean { 6. } else { 8. }))
        .bg(skin.paper)
        .shadow(tile_shadow(skin))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(logo_el(kind, if skin.clean { 13. } else { 14. }))
        .into_any_element()
}

fn status_chip(done: bool, skin: &Skin, key: String) -> AnyElement {
    let (bg, fg, label, stamp_kind) = if done {
        (skin.ok_bg, skin.ok_fg, "Done", Stamp::Done)
    } else {
        (skin.brand_bg, skin.brand_fg, "Running", Stamp::Run)
    };
    let h = if skin.clean { 18. } else { 20. };
    div()
        .id(format!("rin-chip-{key}"))
        .h(px(h))
        .line_height(px(h))
        .self_start()
        .rounded(px(if skin.clean { 4. } else { 999. }))
        .pl(px(if skin.clean { 4. } else { 5. }))
        .pr(px(if skin.clean { 6. } else { 7. }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap(px(if skin.clean { 4. } else { 3. }))
        .child(stamp(stamp_kind, fg, key))
        .child(label)
        .into_any_element()
}

fn task_row(skin: &Skin, agent: &Agent) -> AnyElement {
    let size = if skin.clean { 12. } else { 12.5 };
    let lh = if skin.clean { 16. } else { 17. };
    div()
        .h(px(lh))
        .w_full()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(lh))
        .text_color(skin.text)
        .child(agent.task.to_string())
        .into_any_element()
}

fn meta_row(
    state: &RunInspectorState,
    skin: &Skin,
    i: u8,
    t: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let agent = &AGENTS[i as usize];
    let cost_size = if skin.clean { 11. } else { 12. };
    let weight = if skin.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let time = dur_card(elapsed_sec(agent, t) * 6000.);
    let mut row = div()
        .h(px(if skin.clean { 20. } else { 30. }))
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .when(!skin.clean, |el| el.pl(px(8.)).pr(px(4.)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .overflow_hidden()
                .child(
                    div()
                        .text_size(px(cost_size))
                        .line_height(px(16.))
                        .font_weight(weight)
                        .text_color(skin.ink)
                        .child(money(card_cost(i, t))),
                )
                .child(
                    div()
                        .text_size(px(cost_size))
                        .line_height(px(16.))
                        .text_color(skin.muted)
                        .child(format!(" \u{00b7} {time}")),
                ),
        );
    let n = [1usize, 2, 3].into_iter().filter(|&k| alive(k, t)).count();
    if i == 0 && n > 0 {
        let folded = state.folded;
        let label = if folded {
            format!("+{n}")
        } else {
            format!("{n}")
        };
        let h = if skin.clean { 20. } else { 22. };
        let hover_bg = skin.fold_hover;
        let hover_ink = skin.ink;
        let chev = if folded {
            Chevron::Right
        } else {
            Chevron::Down
        };
        row = row.child(
            div()
                .id(format!("rin-fold-{}", state.wave))
                .h(px(h))
                .line_height(px(h))
                .px(px(4.))
                .pl(px(6.))
                .when(!skin.clean, |el| el.mr(px(-2.)))
                .rounded(px(if skin.clean { 5. } else { 999. }))
                .flex()
                .items_center()
                .gap(px(2.))
                .text_size(px(if skin.clean { 11. } else { 11.5 }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if skin.clean { skin.muted } else { skin.text })
                .cursor_pointer()
                .hover(move |el| el.bg(hover_bg).text_color(hover_ink))
                .on_click(cx.listener(|g, _, _, cx| {
                    cx.stop_propagation();
                    g.run_inspector.toggle_fold();
                    cx.notify();
                }))
                .child(label)
                .child(chevron(
                    chev,
                    if skin.clean { skin.muted } else { skin.text },
                )),
        );
    }
    row.into_any_element()
}

fn trace_el(
    state: &RunInspectorState,
    skin: &Skin,
    ink: &Bars,
    agent: u8,
    t: f32,
    open: Option<u8>,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let ids = calls_of(agent, t, state.more[agent as usize]);
    if ids.is_empty() {
        return None;
    }
    let total = started_count(agent, t);
    let row_h = if skin.clean { 24. } else { 26. };
    let track_w = if skin.clean { 60. } else { 56. };
    let took_w = if skin.clean { 46. } else { 50. };
    let window = elapsed_sec(&AGENTS[agent as usize], t).max(1. / 6000.);
    let sheen_phase = (state.frame as f32 * 0.05).rem_euclid(1.3) / 1.3;
    let mut rows = Vec::new();
    for id in ids {
        rows.push(call_row(
            state,
            skin,
            ink,
            id,
            open == Some(id),
            row_h,
            track_w,
            took_w,
            window,
            sheen_phase,
            t,
            cx,
        ));
    }
    if total > 5 {
        let more = state.more[agent as usize];
        let label = if more {
            "Show less".to_string()
        } else {
            format!("+{} more", total - 4)
        };
        let h = if skin.clean { 22. } else { 24. };
        let ink_c = skin.ink;
        let muted = skin.muted;
        rows.push(
            div()
                .id(format!("rin-more-{}-{agent}", state.wave))
                .h(px(h))
                .line_height(px(h))
                .px(px(4.))
                .ml(px(2.))
                .rounded(px(if skin.clean { 5. } else { 6. }))
                .flex()
                .items_center()
                .text_size(px(if skin.clean { 11.5 } else { 12. }))
                .text_color(muted)
                .cursor_pointer()
                .hover(move |el| el.text_color(ink_c))
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    g.run_inspector.toggle_more(agent);
                    cx.notify();
                }))
                .child(label)
                .into_any_element(),
        );
    }
    let mut trace = div().w_full().flex().flex_col().gap(px(1.)).children(rows);
    if skin.clean {
        trace = trace
            .pt(px(6.))
            .shadow(vec![BoxShadow::new(px(0.), px(0.5), skin.line).inset()]);
    } else {
        trace = trace
            .p(px(4.))
            .rounded(px(12.))
            .bg(skin.paper)
            .shadow(node_shadow(skin));
    }
    Some(trace.into_any_element())
}

fn call_row(
    state: &RunInspectorState,
    skin: &Skin,
    ink: &Bars,
    id: u8,
    open: bool,
    row_h: f32,
    track_w: f32,
    took_w: f32,
    window: f32,
    sheen_phase: f32,
    t: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let call = &CALLS[id as usize];
    let finished = done_at(call.at, call.end, t);
    let running = !finished;
    let failed = finished && call.fail;
    let (fill, edge) = if failed {
        (ink.err, ink.err_edge)
    } else if call.llm {
        (ink.llm, ink.llm_edge)
    } else {
        (ink.tool, ink.tool_edge)
    };
    let dur = if finished {
        call.end - call.at
    } else {
        (t - call.at).max(0.)
    };
    let width_pct = (dur / window * 100.).max(2.5).min(100.);
    let left_pct =
        ((call.at - AGENTS[call.agent as usize].at) / window * 100.).clamp(0., 100. - width_pct);
    let bar_w = track_w * width_pct / 100.;
    let bar_x = track_w * left_pct / 100.;
    let took = if running {
        "\u{2026}".to_string()
    } else {
        dur_fact((call.end - call.at) * 6000.)
    };
    let name_color = if open { skin.ink } else { skin.text };
    let hover_bg = ink.hover;
    let clear = Hsla { a: 0., ..edge };
    let mut bar = div()
        .absolute()
        .left(px(bar_x))
        .top(px(0.))
        .w(px(bar_w.max(1.)))
        .h(px(8.))
        .rounded(px(3.))
        .bg(fill)
        .shadow(vec![BoxShadow::new(px(0.), px(0.), edge)
            .spread_radius(px(0.5))
            .inset()])
        .overflow_hidden();
    if running {
        let shine_x = -40. + sheen_phase * (bar_w + 80.);
        let sheen = ink.sheen;
        bar = bar
            .child(
                div()
                    .absolute()
                    .left(px(shine_x))
                    .top_0()
                    .w(px(40.))
                    .h(px(8.))
                    .bg(sheen),
            )
            .child(
                div()
                    .absolute()
                    .left(px((bar_w - 6.).max(0.)))
                    .top(px(0.))
                    .w(px(6.))
                    .h(px(8.))
                    .rounded(px(3.))
                    .bg(linear_gradient(90., stop(clear, 0.), stop(edge, 1.))),
            );
    }
    let group = format!("rin-row-{}-{id}", state.wave);
    let row_ink = skin.ink;
    let mut head = div()
        .id(group.clone())
        .group(group.clone())
        .h(px(row_h))
        .px(px(6.))
        .rounded(px(if skin.clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .bg(if open { ink.picked } else { hue(0x00000000) })
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.run_inspector.toggle_call(id);
            cx.notify();
        }))
        .child(icon(call.mark))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(if skin.clean { 12. } else { 12.5 }))
                .h(px(row_h))
                .line_height(px(row_h))
                .text_color(name_color)
                .group_hover(group, move |el| el.text_color(row_ink))
                .child(call.name.to_string()),
        )
        .child(
            div()
                .relative()
                .w(px(track_w))
                .h(px(8.))
                .rounded(px(3.))
                .bg(ink.track)
                .overflow_hidden()
                .flex_shrink_0()
                .child(bar),
        )
        .child(
            div()
                .w(px(took_w))
                .h(px(row_h))
                .flex()
                .items_center()
                .justify_end()
                .flex_shrink_0()
                .text_size(px(if skin.clean { 12. } else { 12.5 }))
                .line_height(px(row_h))
                .text_color(if failed { skin.bad_fg } else { skin.muted })
                .child(took),
        );
    if !open {
        head = head.hover(move |el| el.bg(hover_bg));
    }
    let mut item = div().w_full().flex().flex_col().child(head);
    if open {
        item = item.child(detail_el(state, skin, ink, call, t));
    }
    item.into_any_element()
}

fn detail_el(
    state: &RunInspectorState,
    skin: &Skin,
    ink: &Bars,
    call: &Call,
    t: f32,
) -> AnyElement {
    let u = state.open_u();
    let finished = done_at(call.at, call.end, t);
    let failed = finished && call.fail;
    let state_label = if !finished {
        "Running\u{2026}"
    } else if failed {
        "Failed"
    } else {
        "Done"
    };
    let body = if !finished {
        "Still running\u{2026}"
    } else if call.out.is_empty() {
        "No output"
    } else {
        call.out
    };
    let lh = if skin.clean { 17. } else { 18. };
    let size = if skin.clean { 12. } else { 12.5 };
    let mut body_el = div()
        .text_size(px(size))
        .line_height(px(lh))
        .whitespace_normal()
        .text_color(if failed { skin.bad_fg } else { skin.ink })
        .child(body.to_string());
    if !failed {
        body_el = body_el.max_h(px(lh * 3.));
    }
    let mut block = div()
        .mt(px(2. - 3. * (1. - u)))
        .mb(px(6.))
        .px(px(10.))
        .pt(px(8.))
        .pb(px(9.))
        .rounded(px(if skin.clean { 7. } else { 10. }))
        .bg(if skin.clean { ink.hover } else { skin.fill })
        .opacity(u)
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_family("Menlo")
                        .text_size(px(11.))
                        .line_height(px(lh))
                        .text_color(skin.muted)
                        .child(call.head.to_string()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(11.))
                        .line_height(px(lh))
                        .font_weight(if failed {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if failed { skin.bad_fg } else { skin.muted })
                        .child(state_label),
                ),
        )
        .child(body_el);
    if !call.args.is_empty() {
        let label = if call.prompt { "Prompt" } else { "Called with" };
        block = block.child(
            div()
                .flex()
                .items_center()
                .overflow_hidden()
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(11.))
                        .line_height(px(lh))
                        .text_color(ink.faint)
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_family("Menlo")
                        .text_size(px(11.))
                        .line_height(px(lh))
                        .text_color(skin.muted)
                        .child(format!(" {}", call.args)),
                ),
        );
    }
    block.into_any_element()
}

fn icon(mark: Mark) -> AnyElement {
    let inner = match mark {
        Mark::Claude => logo_el(Logo::Claude, 12.),
        Mark::Gpt => logo_el(Logo::OpenAi, 12.),
        Mark::Gem => logo_el(Logo::Gemini, 12.),
        Mark::Notion => tool_mark(Tool::Notion, 12.),
        Mark::Figma => tool_mark(Tool::Figma, 12.),
        Mark::Git => tool_mark(Tool::Git, 12.),
        Mark::Stripe => tool_mark(Tool::Stripe, 12.),
        Mark::Hub => tool_mark(Tool::Hub, 12.),
        Mark::Slack => tool_mark(Tool::Slack, 12.),
        other => glyph(other),
    };
    div()
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(inner)
        .into_any_element()
}

fn glyph(mark: Mark) -> AnyElement {
    let kind = match mark {
        Mark::Search => 0,
        Mark::Db => 1,
        Mark::Web => 2,
        _ => 3,
    };
    let color = match mark {
        Mark::Search => hue(0x13b3a0ff),
        Mark::Db => hue(0x0070d6ff),
        Mark::Web => hue(0x4fb0feff),
        _ => hue(0xa651f0ff),
    };
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_glyph(bounds, kind, color, window),
    )
    .size(px(12.))
    .into_any_element()
}

fn paint_glyph(bounds: Bounds<Pixels>, kind: u8, color: Hsla, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    match kind {
        0 => {
            let mut ring = stroke(2.2 * s);
            oval(&mut ring, ox, oy, 11. * s, 11. * s, 6.5 * s, 6.5 * s);
            paint(ring, color, window);
            let mut handle = stroke(2.2 * s);
            handle.move_to(at(16., 16.));
            handle.line_to(at(20., 20.));
            paint(handle, color, window);
        }
        1 => {
            let mut path = stroke(2. * s);
            oval(&mut path, ox, oy, 12. * s, 6. * s, 7.5 * s, 3. * s);
            path.move_to(at(4.5, 6.));
            path.line_to(at(4.5, 18.));
            oval(&mut path, ox, oy, 12. * s, 18. * s, 7.5 * s, 3. * s);
            path.move_to(at(4.5, 12.));
            oval(&mut path, ox, oy, 12. * s, 12. * s, 7.5 * s, 3. * s);
            paint(path, color, window);
        }
        2 => {
            let mut path = stroke(2. * s);
            oval(&mut path, ox, oy, 12. * s, 12. * s, 8.5 * s, 8.5 * s);
            path.move_to(at(3.5, 12.));
            path.line_to(at(20.5, 12.));
            path.move_to(at(12., 3.5));
            path.cubic_bezier_to(at(15.3, 12.), at(14.2, 6.), at(15.3, 8.9));
            path.cubic_bezier_to(at(12., 20.5), at(15.3, 15.1), at(14.2, 18.));
            path.move_to(at(12., 3.5));
            path.cubic_bezier_to(at(8.7, 12.), at(9.8, 6.), at(8.7, 8.9));
            path.cubic_bezier_to(at(12., 20.5), at(8.7, 15.1), at(9.8, 18.));
            paint(path, color, window);
        }
        _ => {
            let mut path = stroke(2. * s);
            path.move_to(at(12., 3.));
            path.line_to(at(19., 6.));
            path.line_to(at(19., 11.5));
            path.cubic_bezier_to(at(12., 20.5), at(19., 15.6), at(16.1, 19.3));
            path.cubic_bezier_to(at(5., 11.5), at(7.9, 19.3), at(5., 15.6));
            path.line_to(at(5., 6.));
            path.close();
            path.move_to(at(9., 12.));
            path.line_to(at(11., 14.));
            path.line_to(at(15., 10.));
            paint(path, color, window);
        }
    }
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn oval(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, rx: f32, ry: f32) {
    let kx = rx * 0.552_284_8;
    let ky = ry * 0.552_284_8;
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    path.move_to(p(cx + rx, cy));
    path.cubic_bezier_to(p(cx, cy + ry), p(cx + rx, cy + ky), p(cx + kx, cy + ry));
    path.cubic_bezier_to(p(cx - rx, cy), p(cx - kx, cy + ry), p(cx - rx, cy + ky));
    path.cubic_bezier_to(p(cx, cy - ry), p(cx - rx, cy - ky), p(cx - kx, cy - ry));
    path.cubic_bezier_to(p(cx + rx, cy), p(cx + kx, cy - ry), p(cx + rx, cy - ky));
}
