//! Summary bar, agent cards, and the needs-you popover for Agent Tree.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_tree::{
    born, cost_of, desc_n, direct_n, dur, elapsed, label, matches_kind, money, node_opacity,
    phase_of, pose, running_under, sample, stamp_of, AgentTreeState, Kind, Node, Phase, Slot,
    LEAVE, NODES, RISE,
};
use super::agent_tree_draw::*;
use super::gallery::Gallery;

pub(super) fn tone(skin: &Skin, phase: Phase) -> (Hsla, Hsla) {
    match phase {
        Phase::Running => (skin.brand_bg, skin.brand_fg),
        Phase::Waiting => (skin.warn_bg, skin.warn_fg),
        Phase::Done => (skin.ok_bg, skin.ok_fg),
        Phase::Failed => (skin.bad_bg, skin.bad_fg),
        Phase::Stopped => (skin.chip, skin.text),
    }
}

pub(super) fn bar(state: &AgentTreeState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let now = sample(state.clock);
    let mut agents = 0;
    let mut running = 0;
    let mut waiting = 0;
    let mut failed = 0;
    for i in 0..8 {
        if !born(i, now) {
            continue;
        }
        agents += 1;
        match phase_of(i, now, &state.resolved) {
            Phase::Running => running += 1,
            Phase::Waiting => waiting += 1,
            Phase::Failed => failed += 1,
            _ => {}
        }
    }
    let title_w = if skin.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let title_c = if skin.clean { skin.strong } else { skin.ink };
    let sum_size = if skin.clean { 12. } else { 12.5 };
    let sum_lh = if skin.clean { 16. } else { 18. };
    let sum_gap = if skin.clean { 10. } else { 12. };
    let mut sum = div()
        .ml_auto()
        .flex()
        .flex_wrap()
        .justify_end()
        .items_center()
        .gap_x(px(sum_gap))
        .gap_y(px(4.))
        .text_size(px(sum_size))
        .line_height(px(sum_lh))
        .text_color(skin.muted)
        .child(if agents == 1 {
            "1 agent".to_string()
        } else {
            format!("{agents} agents")
        });
    if running > 0 {
        sum = sum.child(
            div()
                .text_color(skin.brand_fg)
                .child(format!("{running} running")),
        );
    }
    if waiting > 0 {
        sum = sum.child(sum_btn(
            Kind::Needs,
            waiting,
            state.open == Some(Kind::Needs),
            skin,
            cx,
        ));
    }
    if failed > 0 {
        sum = sum.child(sum_btn(
            Kind::Failed,
            failed,
            state.open == Some(Kind::Failed),
            skin,
            cx,
        ));
    }
    let live = running > 0;
    let cost_w = if skin.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    sum = sum.child(
        div()
            .min_w(px(if skin.clean { 44. } else { 46. }))
            .flex()
            .justify_end()
            .child(amount(
                money(cost_of(0, now)),
                live,
                "bar",
                skin.ink,
                cost_w,
                sum_size,
                sum_lh,
            )),
    );
    let mut head = div()
        .relative()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .mb(px(if skin.clean { 16. } else { 18. }))
        .child(
            div()
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(spark(skin.accent)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(title_w)
                .text_color(title_c)
                .child("Agents"),
        )
        .child(sum);
    if !skin.clean {
        head = head.mx(px(4.));
    }
    head.into_any_element()
}

fn sum_btn(
    kind: Kind,
    count: usize,
    open: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (bg, fg, word, id) = match kind {
        Kind::Needs => (skin.warn_bg, skin.warn_fg, "needs you", "agt-sum-wait"),
        Kind::Failed => (skin.bad_bg, skin.bad_fg, "failed", "agt-sum-fail"),
    };
    let h = if skin.clean { 22. } else { 24. };
    let radius = if skin.clean { 5. } else { 999. };
    let size = if skin.clean { 12. } else { 12.5 };
    div()
        .id(id)
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_tree.auto = false;
            if g.agent_tree.open == Some(kind) {
                g.agent_tree.open = None;
            } else {
                g.agent_tree.open = Some(kind);
                g.agent_tree.open_wave = g.agent_tree.open_wave.wrapping_add(1);
            }
            cx.notify();
        }))
        .h(px(h))
        .mt(px(-3.))
        .mb(px(-3.))
        .pl(px(if skin.clean { 7. } else { 9. }))
        .pr(px(if skin.clean { 4. } else { 6. }))
        .rounded(px(radius))
        .bg(bg)
        .text_color(fg)
        .text_size(px(size))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .flex()
        .items_center()
        .gap(px(2.))
        .flex_shrink_0()
        .cursor_pointer()
        .child(format!("{count} {word}"))
        .child(chevron(if open { Chevron::Up } else { Chevron::Down }, fg))
        .into_any_element()
}

pub(super) fn popover(
    kind: Kind,
    items: &[usize],
    state: &AgentTreeState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let wave = state.open_wave;
    let mut rows = Vec::new();
    for (n, &i) in items.iter().enumerate() {
        rows.push(pop_item(i, n > 0, kind, skin, cx));
    }
    let clean = skin.clean;
    let top = if clean { 28. } else { 32. };
    let right = if clean { 0. } else { 4. };
    let width = if clean { 300. } else { 310. };
    div()
        .id(format!("agt-pop-scroll-{wave}"))
        .overflow_y_scroll()
        .occlude()
        .max_h(px(440.))
        .w(px(width))
        .p(px(6.))
        .rounded(px(if clean { 10. } else { 16. }))
        .bg(skin.paper)
        .shadow(pop_shadow(skin))
        .flex()
        .flex_col()
        .gap(px(4.))
        .children(rows)
        .with_animation(
            format!("agt-pop-{wave}"),
            Animation::new(Duration::from_millis(200)),
            move |el, t| {
                let e = ease_ui(clean, t);
                let sc = 0.98 + 0.02 * e;
                el.absolute()
                    .right(px(right))
                    .top(px(top - 4. * (1. - e)))
                    .w(px(width * sc))
                    .opacity(e)
            },
        )
        .into_any_element()
}

fn pop_item(
    i: usize,
    ruled: bool,
    kind: Kind,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let phase = if kind == Kind::Needs {
        Phase::Waiting
    } else {
        Phase::Failed
    };
    let node = &NODES[i];
    let note = if kind == Kind::Needs {
        node.ask
    } else {
        node.error
    };
    let name_w = if skin.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let name_c = if skin.clean { skin.strong } else { skin.ink };
    let mut item = div()
        .p(px(if skin.clean { 8. } else { 10. }))
        .flex()
        .flex_col()
        .gap(px(4.));
    if ruled {
        item = item
            .border_t(px(if skin.clean { 0.5 } else { 1. }))
            .border_color(skin.line);
    }
    if skin.clean {
        if ruled {
            item = item.rounded_bl(px(7.)).rounded_br(px(7.));
        } else {
            item = item.rounded(px(7.));
        }
    }
    item = item.child(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w(px(0.))
            .child(status_chip(i, phase, skin, true))
            .child(
                div()
                    .min_w(px(0.))
                    .flex_shrink_1()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .font_weight(name_w)
                    .text_color(name_c)
                    .child(node.name.to_string()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(if skin.clean { 12. } else { 12.5 }))
                    .text_color(skin.muted)
                    .child(node.task.to_string()),
            ),
    );
    if !note.is_empty() {
        item = item.child(
            div()
                .pl(px(if skin.clean { 28. } else { 30. }))
                .text_size(px(if skin.clean { 12. } else { 12.5 }))
                .line_height(px(if skin.clean { 16. } else { 17. }))
                .text_color(skin.text)
                .whitespace_normal()
                .child(note.to_string()),
        );
    }
    let secondary = if kind == Kind::Needs {
        "Reject"
    } else {
        "Dismiss"
    };
    let primary = if kind == Kind::Needs {
        "Approve"
    } else {
        "Retry"
    };
    item.child(
        div()
            .flex()
            .justify_end()
            .gap(px(6.))
            .mt(px(if skin.clean { 4. } else { 6. }))
            .child(action_btn(i, kind, secondary, false, skin, cx))
            .child(action_btn(i, kind, primary, true, skin, cx)),
    )
    .into_any_element()
}

fn action_btn(
    i: usize,
    kind: Kind,
    text: &'static str,
    primary: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let h = if skin.clean { 28. } else { 32. };
    let radius = if skin.clean { 6. } else { 10. };
    let pad = if skin.clean { 10. } else { 14. };
    let size = if skin.clean { 13. } else { 13.5 };
    let id = format!(
        "agt-act-{i}-{}-{}",
        kind_key(kind),
        if primary { "p" } else { "s" }
    );
    let mut btn = div()
        .id(id)
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_tree.auto = false;
            let now = sample(g.agent_tree.clock);
            let before = (0..8)
                .filter(|&n| {
                    born(n, now) && matches_kind(phase_of(n, now, &g.agent_tree.resolved), kind)
                })
                .count();
            g.agent_tree.resolved[i] = true;
            if before <= 1 {
                g.agent_tree.open = None;
            }
            cx.notify();
        }))
        .h(px(h))
        .px(px(pad))
        .rounded(px(radius))
        .text_size(px(size))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .cursor_pointer();
    if primary {
        btn = btn
            .bg(skin.solid)
            .text_color(skin.on_solid)
            .hover(|el| el.opacity(0.88));
    } else {
        let hover = if skin.clean { skin.fill } else { skin.chip };
        btn = btn
            .bg(skin.paper)
            .text_color(skin.ink)
            .shadow(btn_shadow(skin))
            .hover(move |el| el.bg(hover));
    }
    btn.child(text).into_any_element()
}

fn kind_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Needs => "need",
        Kind::Failed => "fail",
    }
}

pub(super) fn node_el(
    i: usize,
    full: Slot,
    state: &AgentTreeState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let visual = pose(state, i, full, skin.clean);
    let opacity = node_opacity(state, i, skin.clean);
    let face = face_el(i, state, skin, cx);
    let dw = full.w - visual.w;
    let dh = full.h - visual.h;
    let mut shell = div()
        .absolute()
        .left(px(visual.x))
        .top(px(visual.y))
        .w(px(visual.w))
        .h(px(visual.h))
        .opacity(opacity);
    if dw > 0.4 || dh > 0.4 {
        shell = shell.relative().overflow_hidden().child(
            div()
                .absolute()
                .left(px(-dw / 2.))
                .top(px(-dh / 2.))
                .w(px(full.w))
                .h(px(full.h))
                .child(face),
        );
    } else {
        shell = shell.child(face);
    }
    let leaving = state.leave[i].is_some();
    let rising = !leaving && state.rise_u(i) < 1.;
    if leaving || rising {
        let (id, ms) = if leaving {
            let delay = state.leave[i].map(|leave| leave.delay).unwrap_or(0.);
            (
                format!("agt-leave-{i}-{}", state.leave_wave[i]),
                ((delay + LEAVE + 0.04) * 1000.) as u64,
            )
        } else {
            (
                format!("agt-rise-{i}-{}", state.enter_wave[i]),
                ((state.enter_delay[i] + RISE + 0.04) * 1000.) as u64,
            )
        };
        shell
            .with_animation(id, Animation::new(Duration::from_millis(ms)), |el, _| el)
            .into_any_element()
    } else {
        shell.into_any_element()
    }
}

fn face_el(i: usize, state: &AgentTreeState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let now = state.face_now(i);
    let phase = phase_of(i, now, &state.resolved);
    let top = top_row(i, phase, skin);
    let task = task_row(i, skin);
    let meta = meta_row(i, state, skin, cx);
    if skin.clean {
        div()
            .w_full()
            .h_full()
            .flex()
            .rounded(px(8.))
            .bg(skin.paper)
            .shadow(node_shadow(skin))
            .child(hsp(10.))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(vsp(10.))
                    .child(top)
                    .child(vsp(6.))
                    .child(task)
                    .child(vsp(6.))
                    .child(meta)
                    .child(vsp(8.)),
            )
            .child(hsp(10.))
            .into_any_element()
    } else {
        div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .rounded(px(16.))
            .bg(skin.tray)
            .child(vsp(4.))
            .child(
                div()
                    .h(px(91.))
                    .w_full()
                    .flex()
                    .flex_shrink_0()
                    .child(hsp(4.))
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .min_w(px(0.))
                            .rounded(px(12.))
                            .bg(skin.paper)
                            .shadow(node_shadow(skin))
                            .flex()
                            .child(hsp(10.))
                            .child(
                                div()
                                    .flex_1()
                                    .h_full()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .child(vsp(9.))
                                    .child(top)
                                    .child(vsp(6.))
                                    .child(task)
                                    .child(vsp(10.)),
                            )
                            .child(hsp(10.)),
                    )
                    .child(hsp(4.)),
            )
            .child(meta)
            .child(vsp(4.))
            .into_any_element()
    }
}

fn top_row(i: usize, phase: Phase, skin: &Skin) -> AnyElement {
    let node = &NODES[i];
    let h = if skin.clean { 30. } else { 32. };
    div()
        .h(px(h))
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_shrink_0()
        .child(avatar(node.logo, skin))
        .child(who(node, skin))
        .child(status_chip(i, phase, skin, false))
        .into_any_element()
}

fn avatar(kind: Logo, skin: &Skin) -> AnyElement {
    let size = if skin.clean { 22. } else { 24. };
    let radius = if skin.clean { 6. } else { 8. };
    let mark = if skin.clean { 13. } else { 14. };
    div()
        .size(px(size))
        .rounded(px(radius))
        .bg(skin.paper)
        .shadow(tile_shadow(skin))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(logo(kind, mark))
        .into_any_element()
}

fn who(node: &Node, skin: &Skin) -> AnyElement {
    let name_lh = if skin.clean { 16. } else { 17. };
    let name_w = if skin.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let name_c = if skin.clean { skin.strong } else { skin.ink };
    let model_lh = if skin.clean { 14. } else { 15. };
    let model_size = if skin.clean { 11. } else { 11.5 };
    div()
        .flex_col()
        .flex_1()
        .min_w(px(0.))
        .child(
            div()
                .w_full()
                .min_w(px(0.))
                .h(px(name_lh))
                .line_height(px(name_lh))
                .text_size(px(13.))
                .font_weight(name_w)
                .text_color(name_c)
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(node.name.to_string()),
        )
        .child(
            div()
                .w_full()
                .min_w(px(0.))
                .h(px(model_lh))
                .line_height(px(model_lh))
                .text_size(px(model_size))
                .text_color(skin.muted)
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(node.model.to_string()),
        )
        .into_any_element()
}

fn status_chip(i: usize, phase: Phase, skin: &Skin, icon_only: bool) -> AnyElement {
    let (bg, fg) = tone(skin, phase);
    let h = if skin.clean { 18. } else { 20. };
    let mut chip = div()
        .h(px(h))
        .self_start()
        .rounded(px(if skin.clean { 4. } else { 999. }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap(px(if skin.clean { 4. } else { 3. }))
        .child(stamp(
            stamp_of(phase),
            fg,
            format!("{i}-{}", if icon_only { "p" } else { "c" }),
        ));
    if icon_only {
        chip = chip
            .w(px(if skin.clean { 20. } else { 22. }))
            .justify_center();
    } else {
        chip = chip
            .pl(px(if skin.clean { 4. } else { 5. }))
            .pr(px(if skin.clean { 6. } else { 7. }))
            .child(label(phase));
    }
    chip.into_any_element()
}

fn task_row(i: usize, skin: &Skin) -> AnyElement {
    let node = &NODES[i];
    let h = if skin.clean { 32. } else { 34. };
    let size = if skin.clean { 12. } else { 12.5 };
    let lh = if skin.clean { 16. } else { 17. };
    let mut row = div().h(px(h)).w_full().flex().items_start().flex_shrink_0();
    if !node.tools.is_empty() {
        row = row.child(tools(node.tools, skin));
    }
    row.child(
        div()
            .flex_1()
            .min_w(px(0.))
            .h(px(h))
            .text_size(px(size))
            .line_height(px(lh))
            .text_color(skin.text)
            .line_clamp(2)
            .child(node.task.to_string()),
    )
    .into_any_element()
}

fn tools(list: &[Tool], skin: &Skin) -> AnyElement {
    let tile = if skin.clean { 16. } else { 17. };
    let overlap = if skin.clean { -4. } else { -5. };
    let radius = if skin.clean { 4. } else { 5. };
    let shadow = tile_shadow(skin);
    let mut row = div().flex().flex_shrink_0().mr(px(6.));
    for (n, tool) in list.iter().enumerate() {
        let mut tile_el = div()
            .size(px(tile))
            .rounded(px(radius))
            .bg(skin.paper)
            .shadow(shadow.clone())
            .flex()
            .items_center()
            .justify_center()
            .child(tool_mark(*tool, 10.));
        if n > 0 {
            tile_el = tile_el.ml(px(overlap));
        }
        row = row.child(tile_el);
    }
    row.into_any_element()
}

fn meta_row(
    i: usize,
    state: &AgentTreeState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let face = state.face_now(i);
    let phase = phase_of(i, face, &state.resolved);
    let live = running_under(i, face, &state.resolved);
    let weight = if skin.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let size = if skin.clean { 11. } else { 12. };
    let h = if skin.clean { 20. } else { 30. };
    let cost = div()
        .flex_1()
        .min_w(px(0.))
        .h(px(h))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(amount(
            money(cost_of(i, face)),
            live,
            &format!("c{i}"),
            skin.ink,
            weight,
            size,
            if skin.clean { 16. } else { 16. },
        ))
        .child(
            div()
                .h(px(16.))
                .line_height(px(16.))
                .font_weight(FontWeight::NORMAL)
                .text_size(px(size))
                .text_color(skin.muted)
                .child(format!(" · {}", dur(elapsed(i, face, phase)))),
        );
    let mut row = div()
        .h(px(h))
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .flex_shrink_0();
    if skin.clean {
        row = row.child(cost);
    } else {
        row = row.pl(px(12.)).pr(px(8.)).child(cost);
    }
    let direct = direct_n(i, face);
    if direct > 0 {
        let folded = state.folded[i];
        let text = if folded {
            format!("+{}", desc_n(i, face))
        } else {
            direct.to_string()
        };
        let dir = if folded {
            Chevron::Right
        } else {
            Chevron::Down
        };
        let color = if skin.clean { skin.muted } else { skin.text };
        let hover_bg = skin.fold_hover;
        let hover_ink = skin.ink;
        let fold_h = if skin.clean { 20. } else { 22. };
        let mut btn = div()
            .id(format!("agt-fold-{i}"))
            .h(px(fold_h))
            .line_height(px(fold_h))
            .pl(px(6.))
            .pr(px(4.))
            .rounded(px(if skin.clean { 5. } else { 999. }))
            .text_size(px(if skin.clean { 11. } else { 11.5 }))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color)
            .flex()
            .items_center()
            .gap(px(2.))
            .flex_shrink_0()
            .child(text)
            .child(chevron(dir, color));
        if !skin.clean {
            btn = btn.mr(px(-2.));
        }
        if state.leave[i].is_none() {
            btn = btn
                .cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.agent_tree.auto = false;
                    g.agent_tree.user_fold = true;
                    g.agent_tree.folded[i] = !g.agent_tree.folded[i];
                    g.agent_tree.sync();
                    cx.notify();
                }))
                .hover(move |el| el.bg(hover_bg).text_color(hover_ink));
        }
        row = row.child(btn);
    }
    row.into_any_element()
}

pub(super) fn amount(
    text: String,
    live: bool,
    key: &str,
    color: Hsla,
    weight: FontWeight,
    size: f32,
    lh: f32,
) -> AnyElement {
    let mut row = div()
        .relative()
        .overflow_hidden()
        .h(px(lh))
        .line_height(px(lh))
        .text_size(px(size))
        .font_weight(weight)
        .text_color(color)
        .child(text);
    if live {
        let id = format!("agt-shine-{key}");
        row = row.child(
            div()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .w(px(18.))
                .bg(hue(0xffffffa6))
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(1100)).repeat(),
                    |el, t| el.left(px(-20. + t * 88.)),
                ),
        );
    }
    row.into_any_element()
}

fn vsp(n: f32) -> AnyElement {
    div().h(px(n)).w_full().flex_shrink_0().into_any_element()
}

fn hsp(n: f32) -> AnyElement {
    div().w(px(n)).h_full().flex_shrink_0().into_any_element()
}
