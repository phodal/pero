//! Layout, copy, and motion for Delegate Board. The state machine lives in the parent module.

use super::super::delegate_board_mark::{avatar, grip, hue, spark, spin, tool_icon, Mark, Tool};
use super::super::gallery::Gallery;
use crate::look::Look;
use super::{
    card_shadow, ease_css, ease_dbc, knob_shadow, lift_shadow, long_min, money, nums, pxm, shade, short_min, task_hover,
    when_label, AGENTS, Geom, Lite, Metrics, Over, Slot, TASKS,
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use super::DelegateBoardState;

pub(crate) fn delegate_board_view(state: &DelegateBoardState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = look == Look::Clean;
    state.look.set(clean);
    let sk = skin(clean);
    let m = pxm(clean);
    let focus = slot(&state.focus, cx);
    let hot = state.hot_agent();
    if state.hot_shown.get() != hot {
        state.hot_from.set(state.hot_shown.get());
        state.hot_shown.set(hot);
        state.hot_epoch.set(state.hot_epoch.get().wrapping_add(1));
    }
    if state.tip_shown.get() != state.tip {
        state.tip_shown.set(state.tip);
        state.tip_epoch.set(state.tip_epoch.get().wrapping_add(1));
    }
    let open = state.open();
    let queues: [Vec<u8>; 4] = std::array::from_fn(|i| state.queue(i as u8));
    let live = state.drag.as_ref().is_some_and(|drag| drag.live);
    let mut root = div()
        .id("delegate-board")
        .track_focus(&focus)
        .focusable()
        .relative()
        .w(px(720.))
        .font_family("Inter")
        .text_size(px(m.font))
        .line_height(px(20.))
        .text_color(sk.text)
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _: &MouseDownEvent, window, cx| {
            g.delegate_board.take_over();
            g.delegate_board.keys = true;
            focus_board(g, window, cx);
            cx.notify();
        }))
        .on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
            if g.delegate_board.drag.is_some() {
                g.delegate_board.pointer(ev.position.x.as_f32(), ev.position.y.as_f32());
                cx.notify();
            }
        }))
        .on_mouse_up(MouseButton::Left, cx.listener(|g, _: &MouseUpEvent, _, cx| {
            if g.delegate_board.drag.is_some() {
                g.delegate_board.end_drag();
                cx.notify();
            }
        }))
        .on_mouse_up_out(MouseButton::Left, cx.listener(|g, _: &MouseUpEvent, _, cx| {
            if g.delegate_board.drag.is_some() {
                g.delegate_board.end_drag();
                cx.notify();
            }
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if g.delegate_board.on_key(ev.keystroke.key.as_str()) {
                cx.stop_propagation();
            }
            cx.notify();
        }));
    if m.tray {
        root = root.p(px(4.)).rounded(px(20.)).bg(sk.tray);
    }
    if live {
        root = root.cursor(CursorStyle::ClosedHand);
    }
    let mut card = div().w_full().rounded(px(m.card_r)).bg(sk.card).shadow(card_shadow(clean)).flex().flex_col();
    if m.bar_line {
        card = card.child(bar(state, &sk, &m, cx).border_b(px(0.5)).border_color(sk.line));
    } else {
        card = card.child(bar(state, &sk, &m, cx));
    }
    card = card.child(body(state, &sk, &m, &open, &queues, hot, cx));
    root.child(watch(&state.geom, Slot::Origin)).child(card).children(drag_ghost(state, &sk, &m, cx)).into_any_element()
}

fn focus_board(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) {
    if let Some(focus) = g.delegate_board.focus.borrow().clone() {
        focus.focus(window, cx);
    }
}

fn bar(state: &DelegateBoardState, sk: &Skin, m: &Metrics, cx: &mut Context<Gallery>) -> Div {
    let hint = if state.mode_auto { "New tasks go to whoever is free first" } else { "Drag a task onto an agent" };
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pt(px(m.bar_t))
        .pr(px(m.bar_r))
        .pb(px(m.bar_b))
        .pl(px(m.bar_l))
        .child(div().size(px(16.)).flex_shrink_0().flex().items_center().justify_center().child(spark(sk.accent)))
        .child(div().flex_shrink_0().whitespace_nowrap().font_weight(m.title).text_color(sk.strong).child("Delegate"))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child(hint),
        )
        .child(auto_switch(state, sk, m, cx))
}

fn auto_switch(state: &DelegateBoardState, sk: &Skin, m: &Metrics, cx: &mut Context<Gallery>) -> AnyElement {
    let on = state.mode_auto;
    let epoch = state.mode_epoch;
    div()
        .id("dbc-auto")
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap(px(8.))
        .h(px(28.))
        .pl(px(6.))
        .pr(px(2.))
        .rounded(px(6.))
        .cursor_pointer()
        .child(auto_label(on, epoch, m, sk))
        .child(auto_track(on, epoch, m, sk))
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _: &MouseDownEvent, window, cx| {
            g.delegate_board.take_over();
            g.delegate_board.keys = true;
            let next = !g.delegate_board.mode_auto;
            g.delegate_board.mode_auto = next;
            g.delegate_board.mode_epoch = g.delegate_board.mode_epoch.wrapping_add(1);
            g.delegate_board.auto_wait = 0;
            g.delegate_board.hold_auto = false;
            focus_board(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .into_any_element()
}

fn auto_label(on: bool, epoch: u32, m: &Metrics, sk: &Skin) -> AnyElement {
    let label = div()
        .text_size(px(m.auto_font))
        .line_height(px(28.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.strong)
        .whitespace_nowrap()
        .child("Auto");
    if epoch == 0 {
        return label.opacity(if on { 1. } else { 0.45 }).into_any_element();
    }
    label
        .with_animation(format!("dbc-auto-label-{epoch}"), Animation::new(Duration::from_millis(200)).with_easing(ease_css), move |el, t| {
            el.opacity(if on { 0.45 + 0.55 * t } else { 1. - 0.55 * t })
        })
        .into_any_element()
}

fn auto_track(on: bool, epoch: u32, m: &Metrics, sk: &Skin) -> AnyElement {
    div()
        .relative()
        .w(px(m.sw_w))
        .h(px(m.sw_h))
        .rounded_full()
        .bg(sk.off)
        .child(track_wash(on, epoch, sk.accent))
        .child(knob(on, epoch, m, sk))
        .into_any_element()
}

fn track_wash(on: bool, epoch: u32, accent: Hsla) -> AnyElement {
    let wash = div().absolute().inset_0().rounded_full().bg(accent);
    if epoch == 0 {
        return wash.opacity(if on { 1. } else { 0. }).into_any_element();
    }
    wash.with_animation(format!("dbc-auto-track-{epoch}"), Animation::new(Duration::from_millis(220)).with_easing(ease_css), move |el, t| {
        el.opacity(if on { t } else { 1. - t })
    })
    .into_any_element()
}

fn knob(on: bool, epoch: u32, m: &Metrics, _sk: &Skin) -> AnyElement {
    let knob = div().absolute().top(px(2.)).size(px(m.knob)).rounded_full().bg(hue(0xffffffff)).shadow(knob_shadow());
    if epoch == 0 {
        return knob.left(px(if on { 14. } else { 2. })).into_any_element();
    }
    knob.with_animation(format!("dbc-knob-{epoch}"), Animation::new(Duration::from_millis(240)).with_easing(ease_dbc), move |el, t| {
        el.left(px(if on { 2. + 12. * t } else { 14. - 12. * t }))
    })
    .into_any_element()
}

fn body(state: &DelegateBoardState, sk: &Skin, m: &Metrics, open: &[u8], queues: &[Vec<u8>; 4], hot: Option<u8>, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .flex()
        .items_stretch()
        .child(pile(state, sk, m, open, cx))
        .child(roster(state, sk, m, queues, hot, cx))
        .into_any_element()
}

fn pile(state: &DelegateBoardState, sk: &Skin, m: &Metrics, open: &[u8], cx: &mut Context<Gallery>) -> AnyElement {
    let over = state.drag.as_ref().is_some_and(|drag| drag.live && drag.from_queue) && state.over == Some(Over::Pile);
    let mut lane = div()
        .relative()
        .rounded(px(m.pile_r))
        .bg(sk.lane)
        .pt(px(10.))
        .px(px(6.))
        .pb(px(6.))
        .flex()
        .flex_col()
        .child(watch(&state.geom, Slot::Pile))
        .child(head("Unassigned", Some(badge(open.len().to_string(), sk.text, sk)), None, 6., 4., sk));
    if over {
        lane = lane.shadow(vec![shade(0., 0., 0., 1., sk.line, true)]);
    }
    let mut tasks = div().flex().flex_col().gap(px(4.));
    if open.is_empty() {
        tasks = tasks.child(
            div()
                .min_h(px(52.))
                .px(px(10.))
                .py(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child("Everything is handed out"),
        );
    }
    for id in open {
        tasks = tasks.child(task_card(state, *id, sk, m, cx));
    }
    div().w(px(236.)).flex_shrink_0().pt(px(12.)).pb(px(12.)).pl(px(12.)).child(lane.child(tasks)).into_any_element()
}

fn roster(state: &DelegateBoardState, sk: &Skin, m: &Metrics, queues: &[Vec<u8>; 4], hot: Option<u8>, cx: &mut Context<Gallery>) -> AnyElement {
    let spend = state.spend();
    let cents = (spend * 100.).round() as i32;
    let spend_el = if spend > 0. {
        let epoch = bump_spend(state, cents);
        Some(rise(format!("dbc-spend-{epoch}"), format!("{} in queues", money(spend)), sk.muted, 12., FontWeight::NORMAL))
    } else {
        None
    };
    let mut list = div().flex().flex_col().gap(px(4.));
    for agent in 0..4u8 {
        list = list.child(agent_row(state, agent, &queues[agent as usize], sk, m, hot, cx));
    }
    div()
        .flex_1()
        .min_w(px(0.))
        .pt(px(14.))
        .px(px(12.))
        .pb(px(12.))
        .flex()
        .flex_col()
        .child(head("Agents", None, spend_el, 4., 4., sk))
        .child(list)
        .into_any_element()
}

fn head(title: &str, count: Option<AnyElement>, trail: Option<AnyElement>, ml: f32, mr: f32, sk: &Skin) -> AnyElement {
    let mut row = div()
        .ml(px(ml))
        .mr(px(mr))
        .mb(px(8.))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(sk.muted)
        .child(title.to_string());
    if let Some(count) = count {
        row = row.child(count);
    }
    if let Some(trail) = trail {
        row = row.child(div().ml_auto().child(trail));
    }
    row.into_any_element()
}

fn agent_row(state: &DelegateBoardState, agent: u8, queue: &[u8], sk: &Skin, m: &Metrics, hot: Option<u8>, cx: &mut Context<Gallery>) -> AnyElement {
    let spec = &AGENTS[agent as usize];
    let target = hot == Some(agent);
    let moving = state.moving();
    let preview = target && moving.is_some_and(|task| state.owner[task as usize] != Some(agent));
    let live = state.drag.as_ref().is_some_and(|drag| drag.live);
    let mut row = div()
        .relative()
        .p(px(m.pad))
        .rounded(px(m.agent_r))
        .flex()
        .items_start()
        .gap(px(m.col_gap))
        .child(watch(&state.geom, Slot::Agent(agent)))
        .child(hot_wash(state, agent, target, sk))
        .child(avatar_box(spec.mark, sk, m));
    if live {
        row = row.shadow(vec![shade(0., 0., 0., 0.5, sk.line, true)]);
    }
    let mut col = div().flex_1().min_w(px(0.)).flex().flex_col().child(who_load(state, agent, preview, moving, sk, m));
    if !queue.is_empty() {
        col = col.gap(px(m.row_gap)).child(queue_row(state, agent, queue, sk, m, cx));
    }
    row.child(col).into_any_element()
}

fn hot_wash(state: &DelegateBoardState, agent: u8, target: bool, sk: &Skin) -> AnyElement {
    let epoch = state.hot_epoch.get();
    let from = state.hot_from.get();
    let hot = state.hot_shown.get();
    let wash = div().absolute().inset_0().rounded(px(pxm(sk.clean).agent_r)).bg(sk.target_bg);
    if epoch > 0 && (from == Some(agent) || hot == Some(agent)) && from != hot {
        let on = target;
        wash.with_animation(format!("dbc-hot-{agent}-{epoch}"), Animation::new(Duration::from_millis(180)).with_easing(ease_css), move |el, t| {
            el.opacity(if on { t } else { 1. - t })
        })
        .into_any_element()
    } else if target {
        wash.into_any_element()
    } else {
        div().into_any_element()
    }
}

fn who_load(state: &DelegateBoardState, agent: u8, preview: bool, moving: Option<u8>, sk: &Skin, m: &Metrics) -> AnyElement {
    let spec = &AGENTS[agent as usize];
    let extra = if preview { moving } else { None };
    let until = extra.and_then(|task| state.until_ms(agent, Some(task)));
    let busy = if until.is_some() { None } else { state.until_ms(agent, None) };
    let price = extra.map(|task| spec.rate * TASKS[task as usize].estimate);
    let mut load = div().flex().items_center().gap(px(8.)).flex_shrink_0();
    if let Some(amount) = price {
        let epoch = bump_price(state, agent, true);
        load = load.child(rise(format!("dbc-price-{agent}-{epoch}"), format!("+{}", money(amount)), sk.brand_fg, 11., FontWeight::MEDIUM));
    } else {
        bump_price(state, agent, false);
    }
    load = load.child(status_tag(state, agent, preview, extra, until, busy, sk, m));
    div()
        .flex()
        .items_start()
        .gap(px(m.col_gap))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .min_w(px(0.))
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(sk.ink)
                                .child(spec.name),
                        )
                        .when(state.keys, |el| el.child(badge((agent + 1).to_string(), sk.muted, sk))),
                )
                .child(
                    div().flex().items_center().min_w(px(0.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child(
                        div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(spec.model),
                    ).child(
                        div().ml(px(6.)).flex_shrink_0().font_features(nums()).text_color(sk.faint).child(format!("{}/min", money(spec.rate))),
                    ),
                ),
        )
        .child(load)
        .into_any_element()
}

fn status_tag(state: &DelegateBoardState, agent: u8, preview: bool, extra: Option<u8>, until: Option<f64>, busy: Option<f64>, sk: &Skin, m: &Metrics) -> AnyElement {
    let (text, bg, fg, shadow, key) = if preview {
        let task = extra.unwrap_or(0);
        let label = format!("+{} until {}", short_min(TASKS[task as usize].estimate), when_label(until.unwrap_or(state.now), state.now));
        let key = 3_000_000 + u64::from(task) + u64::from(state.suggest_gen) * 16 + u64::from(state.drag_epoch.get()) * 128;
        (label, sk.card, sk.brand_fg, true, key)
    } else if let Some(ts) = busy {
        (format!("Busy until {}", when_label(ts, state.now)), sk.fill, sk.text, false, 2_000_000 + (ts as u64 / 1000))
    } else {
        ("Free".into(), sk.ok_bg, sk.ok_fg, false, 1)
    };
    let epoch = bump_tag(state, agent, key);
    tag(format!("dbc-tag-{agent}-{epoch}"), text, bg, fg, shadow, sk, m)
}

fn queue_row(state: &DelegateBoardState, agent: u8, queue: &[u8], sk: &Skin, m: &Metrics, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().flex().flex_wrap().gap(px(4.)).min_w(px(0.));
    for (i, id) in queue.iter().enumerate().take(3) {
        row = row.child(chip(state, agent, *id, i == 0, sk, m, cx));
    }
    if queue.len() > 3 {
        row = row.child(more_chip(state, agent, queue, sk, m, cx));
    }
    row.into_any_element()
}

fn task_card(state: &DelegateBoardState, task: u8, sk: &Skin, m: &Metrics, cx: &mut Context<Gallery>) -> AnyElement {
    let marked = state.marked(task);
    let dragging = state.drag.as_ref().is_some_and(|drag| drag.live && drag.task == task);
    let flight = flight_of(state, task);
    let mut card = div()
        .id(format!("dbc-task-{task}"))
        .relative()
        .w_full()
        .flex()
        .items_start()
        .gap(px(8.))
        .pt(px(m.task_pt))
        .pr(px(m.task_pr))
        .pb(px(m.task_pb))
        .pl(px(m.task_pl))
        .rounded(px(m.task_r))
        .bg(if marked { sk.target_bg } else { sk.card })
        .cursor(CursorStyle::OpenHand)
        .on_mouse_down(MouseButton::Left, cx.listener(move |g, ev: &MouseDownEvent, window, cx| {
            g.delegate_board.press(task, false, ev.position.x.as_f32(), ev.position.y.as_f32());
            focus_board(g, window, cx);
            cx.notify();
        }))
        .on_mouse_move(cx.listener(move |g, ev: &MouseMoveEvent, _, cx| {
            if g.delegate_board.drag.is_some() {
                g.delegate_board.pointer(ev.position.x.as_f32(), ev.position.y.as_f32());
                cx.notify();
            }
        }));
    if marked {
        card = card.shadow(picked_shadow(sk));
    } else if !dragging {
        card = card.shadow(card_shadow(sk.clean)).hover(move |style| style.shadow(task_hover()));
    } else {
        card = card.shadow(card_shadow(sk.clean));
    }
    let card = card.child(face(task, sk, false));
    motion(format!("dbc-task-motion-{task}"), flight, dragging, state.drag_epoch.get(), card)
        .into_parent(watch(&state.geom, Slot::Task(task)))
}

fn chip(state: &DelegateBoardState, agent: u8, task: u8, running: bool, sk: &Skin, m: &Metrics, cx: &mut Context<Gallery>) -> AnyElement {
    let dragging = state.drag.as_ref().is_some_and(|drag| drag.live && drag.task == task);
    let flight = flight_of(state, task);
    let mut el = div()
        .id(format!("dbc-chip-{agent}-{task}"))
        .relative()
        .h(px(m.chip_h))
        .max_w_full()
        .pl(px(m.chip_pl))
        .pr(px(m.chip_pr))
        .rounded(px(m.chip_r))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(12.))
        .line_height(px(m.chip_h))
        .cursor(CursorStyle::OpenHand)
        .on_mouse_down(MouseButton::Left, cx.listener(move |g, ev: &MouseDownEvent, window, cx| {
            g.delegate_board.press(task, true, ev.position.x.as_f32(), ev.position.y.as_f32());
            focus_board(g, window, cx);
            cx.notify();
        }))
        .on_mouse_move(cx.listener(move |g, ev: &MouseMoveEvent, _, cx| {
            if g.delegate_board.drag.is_some() {
                g.delegate_board.pointer(ev.position.x.as_f32(), ev.position.y.as_f32());
                cx.notify();
            }
        }));
    if running {
        el = el.bg(sk.brand_bg).text_color(sk.brand_fg).font_weight(FontWeight::MEDIUM).child(spinner(task, sk.brand_fg));
    } else {
        el = el.bg(sk.card).text_color(sk.text).shadow(card_shadow(sk.clean)).child(tools(TASKS[task as usize].tools, sk.text));
    }
    let el = el.child(
        div().max_w(px(150.)).min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(TASKS[task as usize].title),
    );
    motion(format!("dbc-chip-motion-{task}"), flight, dragging, state.drag_epoch.get(), el)
        .into_parent(watch(&state.geom, Slot::Task(task)))
}

fn more_chip(state: &DelegateBoardState, agent: u8, queue: &[u8], sk: &Skin, m: &Metrics, cx: &mut Context<Gallery>) -> AnyElement {
    let n = queue.len() - 3;
    let open = state.tip == Some(agent);
    let mut chip = div()
        .id(format!("dbc-more-{agent}"))
        .relative()
        .h(px(m.chip_h))
        .px(px(8.))
        .rounded(px(m.chip_r))
        .flex()
        .items_center()
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .text_size(px(12.))
        .line_height(px(m.chip_h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.text)
        .cursor(CursorStyle::Arrow)
        .child(format!("+{n}"))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.delegate_board.tip = Some(agent);
            } else if g.delegate_board.tip == Some(agent) {
                g.delegate_board.tip = None;
            }
            cx.notify();
        }));
    if open {
        chip = chip.child(tip(state, agent, queue, sk, m));
    }
    chip.into_any_element()
}

fn tip(state: &DelegateBoardState, agent: u8, queue: &[u8], sk: &Skin, m: &Metrics) -> AnyElement {
    let mut list = div().flex().flex_col().gap(px(2.));
    for id in queue.iter().skip(3).take(8) {
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(tools(TASKS[*id as usize].tools, sk.tip_fg))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(TASKS[*id as usize].title),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .font_features(nums())
                        .text_color(sk.tip_min)
                        .child(format!("~{}", long_min(TASKS[*id as usize].estimate))),
                ),
        );
    }
    if queue.len() > 11 {
        list = list.child(div().text_color(sk.tip_min).child(format!("+{} more", queue.len() - 11)));
    }
    let epoch = state.tip_epoch.get();
    let card = div()
        .flex_shrink_0()
        .max_w(px(320.))
        .pt(px(m.tip_pt))
        .px(px(m.tip_px))
        .pb(px(m.tip_pt))
        .rounded(px(m.tip_r))
        .bg(sk.tip_bg)
        .shadow(vec![shade(0., 8., 24., -8., hue(0x00000059), false)])
        .text_size(px(m.tip_font))
        .line_height(px(m.tip_lh))
        .text_color(sk.tip_fg)
        .child(list);
    div()
        .absolute()
        .bottom(px(m.chip_h + 6.))
        .left(px(0.))
        .right(px(0.))
        .flex()
        .justify_center()
        .child(card.with_animation(format!("dbc-tip-{agent}-{epoch}"), Animation::new(Duration::from_millis(160)).with_easing(ease_css), |el, t| {
            el.relative().opacity(t).top(px(3. * (1. - t)))
        }))
        .into_any_element()
}

fn face(task: u8, sk: &Skin, lift: bool) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap(px(8.))
        .w_full()
        .child(div().w(px(12.)).h(px(20.)).flex_shrink_0().flex().items_center().justify_center().child(grip(sk.faint)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(sk.ink)
                        .child(TASKS[task as usize].title),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(sk.muted)
                        .font_features(nums())
                        .child(tools(TASKS[task as usize].tools, sk.muted))
                        .child("~")
                        .child(long_min(TASKS[task as usize].estimate)),
                ),
        )
        .when(lift, |el| el)
        .into_any_element()
}

fn drag_ghost(state: &DelegateBoardState, sk: &Skin, m: &Metrics, cx: &mut Context<Gallery>) -> Option<AnyElement> {
    let drag = state.drag.as_ref().filter(|drag| drag.live)?;
    let (ox, oy) = state.geom.origin.get();
    let left = drag.x - drag.dx - ox - drag.w * 0.01;
    let top = drag.y - drag.dy - oy;
    let task = drag.task;
    Some(
        div()
            .id("dbc-drag-ghost")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(drag.w * 1.02))
            .pt(px(m.task_pt))
            .pr(px(m.task_pr))
            .pb(px(m.task_pb))
            .pl(px(m.task_pl))
            .rounded(px(m.task_r))
            .bg(sk.card)
            .shadow(lift_shadow(sk.clean))
            .cursor(CursorStyle::ClosedHand)
            .on_mouse_move(cx.listener(move |g, ev: &MouseMoveEvent, _, cx| {
                g.delegate_board.pointer(ev.position.x.as_f32(), ev.position.y.as_f32());
                cx.notify();
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|g, _: &MouseUpEvent, _, cx| {
                g.delegate_board.end_drag();
                cx.notify();
            }))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|g, _: &MouseUpEvent, _, cx| {
                g.delegate_board.end_drag();
                cx.notify();
            }))
            .child(face(task, sk, false))
            .into_any_element(),
    )
}

fn tools(list: &[Tool], ink: Hsla) -> AnyElement {
    let mut row = div().flex().items_center().gap(px(4.)).flex_shrink_0();
    for kind in list.iter().take(3) {
        row = row.child(tool_icon(*kind, ink));
    }
    row.into_any_element()
}

fn spinner(task: u8, color: Hsla) -> AnyElement {
    div()
        .size(px(12.))
        .flex_shrink_0()
        .with_animation(format!("dbc-spin-{task}"), Animation::new(Duration::from_millis(900)).repeat(), move |el, t| el.child(spin(color, t)))
        .into_any_element()
}

fn avatar_box(mark: Mark, sk: &Skin, m: &Metrics) -> AnyElement {
    div()
        .size(px(m.avatar))
        .rounded(px(m.avatar_r))
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .overflow_hidden()
        .child(avatar(mark, sk.strong))
        .into_any_element()
}

fn badge(text: String, color: Hsla, sk: &Skin) -> AnyElement {
    div()
        .min_w(px(16.))
        .h(px(16.))
        .px(px(4.))
        .rounded(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .bg(sk.card)
        .shadow(card_shadow(sk.clean))
        .text_size(px(10.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .font_features(nums())
        .text_color(color)
        .child(text)
        .into_any_element()
}

fn tag(id: String, text: String, bg: Hsla, fg: Hsla, shadow: bool, sk: &Skin, m: &Metrics) -> AnyElement {
    let mut el = div()
        .relative()
        .h(px(m.tag_h))
        .px(px(m.tag_px))
        .rounded(px(m.tag_r))
        .flex()
        .items_center()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(px(11.))
        .line_height(px(m.tag_h))
        .font_weight(FontWeight::MEDIUM)
        .font_features(nums())
        .bg(bg)
        .text_color(fg)
        .child(text);
    if shadow {
        el = el.shadow(card_shadow(sk.clean));
    }
    el.with_animation(id, Animation::new(Duration::from_millis(260)).with_easing(ease_dbc), |el, t| el.opacity(t).top(px(2. * (1. - t))))
        .into_any_element()
}

fn rise(id: String, text: String, color: Hsla, size: f32, weight: FontWeight) -> AnyElement {
    div()
        .relative()
        .flex_shrink_0()
        .whitespace_nowrap()
        .font_features(nums())
        .text_size(px(size))
        .line_height(px(16.))
        .font_weight(weight)
        .text_color(color)
        .child(text)
        .with_animation(id, Animation::new(Duration::from_millis(260)).with_easing(ease_dbc), |el, t| el.opacity(t).top(px(2. * (1. - t))))
        .into_any_element()
}

fn flight_of(state: &DelegateBoardState, task: u8) -> Option<(u32, f32, f32, bool)> {
    state.flight.as_ref().filter(|flight| flight.task == task && flight.clean == state.look.get()).map(|flight| (flight.epoch, flight.dx, flight.dy, flight.fade))
}

fn motion(id: impl AsRef<str>, flight: Option<(u32, f32, f32, bool)>, dragging: bool, drag_epoch: u32, el: Stateful<Div>) -> AnyElement {
    let id = id.as_ref();
    if let Some((epoch, dx, dy, fade)) = flight {
        el.with_animation(format!("dbc-flip-{id}-{epoch}"), Animation::new(Duration::from_millis(480)).with_easing(ease_dbc), move |el, t| {
            let k = 1. - t;
            let el = el.relative().left(px(dx * k)).top(px(dy * k));
            if fade { el.opacity(0.4 + 0.6 * t) } else { el }
        })
        .into_any_element()
    } else if dragging {
        el.with_animation(format!("dbc-drag-{id}-{drag_epoch}"), Animation::new(Duration::from_millis(160)).with_easing(ease_css), |el, t| {
            el.opacity(1. - 0.65 * t)
        })
        .into_any_element()
    } else {
        el.into_any_element()
    }
}

fn watch(geom: &Rc<Geom>, slot: Slot) -> AnyElement {
    let geom = geom.clone();
    canvas(
        move |bounds, _, _| {
            let lite = Lite {
                x: bounds.origin.x.as_f32(),
                y: bounds.origin.y.as_f32(),
                w: bounds.size.width.as_f32(),
                h: bounds.size.height.as_f32(),
            };
            match slot {
                Slot::Origin => geom.origin.set((lite.x, lite.y)),
                Slot::Pile => geom.pile.set(lite),
                Slot::Agent(i) => geom.agent[i as usize].set(lite),
                Slot::Task(i) => geom.task[i as usize].set(lite),
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn bump_tag(state: &DelegateBoardState, agent: u8, key: u64) -> u32 {
    let i = agent as usize;
    let mut keys = state.tag_key.get();
    let mut epochs = state.tag_epoch.get();
    if keys[i] != key {
        keys[i] = key;
        epochs[i] = epochs[i].wrapping_add(1);
        state.tag_key.set(keys);
        state.tag_epoch.set(epochs);
    }
    epochs[i]
}

fn bump_price(state: &DelegateBoardState, agent: u8, on: bool) -> u32 {
    let i = agent as usize;
    let mut shown = state.price_on.get();
    let mut epochs = state.price_epoch.get();
    if on && !shown[i] {
        epochs[i] = epochs[i].wrapping_add(1);
    }
    shown[i] = on;
    state.price_on.set(shown);
    state.price_epoch.set(epochs);
    epochs[i]
}

fn bump_spend(state: &DelegateBoardState, cents: i32) -> u32 {
    if state.spend_key.get() != cents {
        state.spend_key.set(cents);
        state.spend_epoch.set(state.spend_epoch.get().wrapping_add(1));
    }
    state.spend_epoch.get()
}

fn slot(cell: &RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
    if cell.borrow().is_none() {
        *cell.borrow_mut() = Some(cx.focus_handle());
    }
    cell.borrow().clone().expect("focus")
}

struct Skin {
    clean: bool,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    lane: Hsla,
    fill: Hsla,
    off: Hsla,
    accent: Hsla,
    brand_bg: Hsla,
    brand_fg: Hsla,
    ok_bg: Hsla,
    ok_fg: Hsla,
    target_bg: Hsla,
    target_edge: Hsla,
    tip_bg: Hsla,
    tip_fg: Hsla,
    tip_min: Hsla,
    tray: Hsla,
}

fn skin(clean: bool) -> Skin {
    if clean {
        Skin {
            clean,
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            lane: hue(0x00000009),
            fill: hue(0x0000000f),
            off: hue(0x0000001f),
            accent: hue(0x0060e2c3),
            brand_bg: hue(0x008ff519),
            brand_fg: hue(0x006dcbf2),
            ok_bg: hue(0x00a43319),
            ok_fg: hue(0x00713fde),
            target_bg: hue(0x0190fe0b),
            target_edge: hue(0x0060e24d),
            tip_bg: hue(0x18181beb),
            tip_fg: hue(0xffffffdb),
            tip_min: hue(0xffffff80),
            tray: hue(0xffffffff),
        }
    } else {
        Skin {
            clean,
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            line: hue(0xecececff),
            lane: hue(0xf4f4f5ff),
            fill: hue(0xecececff),
            off: hue(0xdcdcdfff),
            accent: hue(0x4fb0feff),
            brand_bg: hue(0x2f6bff14),
            brand_fg: hue(0x2f6bffff),
            ok_bg: hue(0xeaf6efff),
            ok_fg: hue(0x1e8a4fff),
            target_bg: hue(0x0190fe0b),
            target_edge: hue(0x0190fe52),
            tip_bg: hue(0x18181beb),
            tip_fg: hue(0xffffffdb),
            tip_min: hue(0xffffff80),
            tray: hue(0xf0f0f0ff),
        }
    }
}

fn picked_shadow(sk: &Skin) -> Vec<BoxShadow> {
    let mut shadows = vec![shade(0., 0., 0., 0.5, sk.target_edge, true)];
    shadows.extend(card_shadow(sk.clean));
    shadows
}

trait IntoParent {
    fn into_parent(self, probe: AnyElement) -> AnyElement;
}

impl IntoParent for AnyElement {
    fn into_parent(self, probe: AnyElement) -> AnyElement {
        div().relative().child(probe).child(self).into_any_element()
    }
}
