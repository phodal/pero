//! Drawing for the Tool Access Map preview.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::gallery::Gallery;
use crate::lanes::Look;
use crate::tool_access_map_draw::{self as draw, Mark, Skin};

use super::*;

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn focus_handle(cell: &RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
    if cell.borrow().is_none() {
        *cell.borrow_mut() = Some(cx.focus_handle());
    }
    cell.borrow().clone().unwrap()
}

fn focus_now(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) {
    if let Some(handle) = g.tool_access_map.focus.borrow().clone() {
        handle.focus(window, cx);
    }
}

pub(crate) fn tool_access_map_view(state: &ToolAccessMapState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = draw::skin(look == Look::Clean);
    let focus = focus_handle(&state.focus, cx);
    let mut root = div()
        .id("tool-access-map")
        .track_focus(&focus)
        .tab_index(-1)
        .w(px(draw::OUTER))
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(draw::hue(sk.text))
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _: &MouseDownEvent, window, cx| {
            focus_now(g, window, cx);
            g.tool_access_map.auto = false;
            cx.notify();
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if g.tool_access_map.on_key(&ev.keystroke) {
                cx.notify();
            }
        }))
        .child(head(state, &sk));
    if sk.clean {
        root = root.child(tabs(state, &sk, cx)).child(stage(state, &sk, cx));
    } else {
        root = root.p(px(4.)).rounded(px(16.)).bg(draw::hue(sk.tray)).child(head_gap()).child(
            div()
                .pt(px(10.))
                .px(px(6.))
                .pb(px(6.))
                .rounded(px(12.))
                .bg(draw::hue(sk.card))
                .shadow(draw::card_shadow(false))
                .child(tabs(state, &sk, cx))
                .child(stage(state, &sk, cx)),
        );
    }
    // The head is already attached above. For the default tray the head sits on the tray, so rebuild.
    let _ = head_gap;
    root.into_any_element()
}

fn head_gap() -> AnyElement {
    div().into_any_element()
}

fn head(state: &ToolAccessMapState, sk: &Skin) -> AnyElement {
    let (alpha, scale) = state.live_vis();
    let phase = (state.motion / 900.).rem_euclid(1.);
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .pt(px(sk.head_pt))
        .px(px(sk.head_px))
        .pb(px(sk.head_pb))
        .child(draw::mark(Mark::Nodes, 16., draw::hue(sk.accent)))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(sk.title_w())
                .text_color(draw::hue(sk.strong))
                .child("Tool access"),
        )
        .child(
            div().ml_auto().h(px(sk.live_h)).flex().items_center().opacity(alpha.max(0.001)).child(
                div()
                    .h(px(sk.live_h * scale))
                    .pl(px(sk.live_pl))
                    .pr(px(sk.live_pr))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .rounded(px(sk.live_radius))
                    .bg(draw::hue(sk.brand_bg))
                    .text_size(px(sk.live_font))
                    .line_height(px(sk.live_h * scale))
                    .font_weight(sk.heavy())
                    .text_color(draw::hue(sk.brand_fg))
                    .font_features(nums())
                    .child(draw::spinner(10. * scale, phase, draw::hue(sk.brand_fg)))
                    .child(format!("{} running", state.live_n)),
            ),
        )
        .child(
            div().flex().items_center().flex_shrink_0().text_size(px(sk.sum)).line_height(px(sk.sum_lh)).text_color(draw::hue(sk.muted)).font_features(nums()).child(
                div().min_w(px(68.)).flex().justify_end().child(format!("{}/9 tools", state.reachable())),
            ).child(
                div().min_w(px(66.)).pl(px(4.)).flex().justify_end().child(format!("· {}", units(state.call_count(), "call"))),
            ),
        )
        .into_any_element()
}

fn tabs(state: &ToolAccessMapState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().flex().gap(px(6.)).pt(px(1.)).px(px(1.)).pb(px(4.));
    for (index, agent) in AGENTS.iter().enumerate() {
        let on = index == state.agent;
        let fill = sk.fill;
        let card = sk.card;
        let ink = sk.ink;
        let text = sk.text;
        let clean = sk.clean;
        row = row.child(
            div()
                .id(format!("tam-agent-{index}"))
                .h(px(sk.tab_h))
                .pl(px(5.))
                .pr(px(sk.tab_pr))
                .flex()
                .items_center()
                .gap(px(6.))
                .flex_shrink_0()
                .rounded(px(sk.tab_radius))
                .bg(draw::hue(if on { card } else { fill }))
                .text_size(px(sk.tab_font))
                .line_height(px(sk.tab_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(draw::hue(if on { ink } else { text }))
                .when(on, |el| el.shadow(draw::card_shadow(clean)))
                .cursor_pointer()
                .hover(move |el| el.text_color(draw::hue(ink)))
                .on_click(cx.listener(move |g, _, window, cx| {
                    focus_now(g, window, cx);
                    g.tool_access_map.pick_agent(index);
                    cx.notify();
                }))
                .child(avatar(sk.av_tab, sk.av_tab_r, 11., agent.mark, draw::hue(sk.text), sk.clean))
                .child(
                    div().max_w(px(160.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(agent.name),
                ),
        );
    }
    row.into_any_element()
}

fn stage(state: &ToolAccessMapState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let width = draw::stage_w(sk.clean);
    let placed = draw::place(width);
    let mut map = div().absolute().inset_0().opacity(state.map_alpha().max(0.001));
    let grow: Vec<f32> = placed.slots.iter().map(|slot| draw::reveal(state.motion - state.agent_at, slot.k as f32 * 45., 460.)).collect();
    let linked: Vec<bool> = (0..9).map(|tool| access(state.agent, tool)).collect();
    let running: Vec<bool> = (0..9).map(|tool| face(&state.calls[state.agent][tool], access(state.agent, tool)) == Face::Running).collect();
    let age = state.motion - state.agent_at;
    let glints: Vec<f32> = running
        .iter()
        .map(|&on| {
            if on && age >= 460. {
                ((age - 460.) / 1300.).rem_euclid(1.)
            } else {
                -1.
            }
        })
        .collect();
    let base_a = draw::curve_std((state.motion / 300.).clamp(0., 1.));
    let joint_a = draw::curve_std((state.motion / 200.).clamp(0., 1.));
    map = map
        .child(draw::lines(
            &placed, &grow, &linked, &running, &glints, base_a, joint_a, sk,
        ))
        .child(card(state, sk, &placed));
    for (index, slot) in placed.slots.iter().enumerate() {
        map = map.child(tool_node(state, sk, index, slot, cx));
    }
    let mut body = div().id("tam-stage").relative().w_full().h(px(state.stage_h())).overflow_hidden().child(map);
    if let Some(tool) = state.open {
        if let Some(slot) = placed.slots.get(tool) {
            body = body.child(panel(state, sk, tool, slot, width, cx));
        }
    }
    body.into_any_element()
}

fn card(state: &ToolAccessMapState, sk: &Skin, placed: &draw::Place) -> AnyElement {
    let agent = &AGENTS[state.agent];
    let pop = draw::curve(((state.motion - state.agent_at) / 300.).clamp(0., 1.));
    let swap = draw::curve(((state.motion - state.agent_at) / 340.).clamp(0., 1.));
    let scale = 0.96 + 0.04 * pop;
    let w = draw::CARD_W * scale;
    let h = draw::CARD_H * scale;
    let x = placed.card_x + (draw::CARD_W - w) / 2.;
    let y = placed.card_y + (draw::CARD_H - h) / 2.;
    let status = state.agent_status();
    let (bg, fg) = status_colors(sk, status);
    let phase = (state.motion / 900.).rem_euclid(1.);
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .overflow_hidden()
        .rounded(px(sk.card_r * scale))
        .bg(draw::hue(sk.card))
        .shadow(draw::card_shadow(sk.clean))
        .opacity(pop.max(0.001))
        .child(
            div().pt(px(10.)).px(px(10.)).pb(px(9.)).opacity(swap.max(0.001)).mt(px((1. - swap) * 10.)).flex().flex_col().gap(px(6.)).child(
                div().h(px(30.)).flex().items_center().gap(px(8.)).min_w_0().child(avatar(22., 6., 13., agent.mark, draw::hue(sk.text), sk.clean)).child(
                    div().flex_1().min_w_0().flex().flex_col().child(
                        div().h(px(16.)).overflow_hidden().text_ellipsis().whitespace_nowrap().font_weight(FontWeight::MEDIUM).line_height(px(16.)).text_color(draw::hue(sk.strong)).child(agent.name),
                    ).child(
                        div().h(px(14.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(11.)).line_height(px(14.)).text_color(draw::hue(sk.muted)).child(agent.model),
                    ),
                ).child(status_pill(status_label(status), bg, fg, status == Status::Running, phase, sk)),
            ).child(
                div().h(px(32.)).overflow_hidden().whitespace_normal().text_size(px(12.)).line_height(px(16.)).text_color(draw::hue(sk.text)).child(agent.task),
            ),
        )
        .into_any_element()
}

fn tool_node(state: &ToolAccessMapState, sk: &Skin, index: usize, slot: &draw::Slot, cx: &mut Context<Gallery>) -> AnyElement {
    let calls = &state.calls[state.agent][index];
    let allowed = access(state.agent, index);
    let kind = face(calls, allowed);
    let shown = draw::reveal(state.motion, 140. + slot.k as f32 * 45., 440.);
    let shift = if slot.left { -14. } else { 14. };
    let blocked = kind == Face::Blocked;
    let clean = sk.clean;
    let mut node = div()
        .id(format!("tam-tool-{index}"))
        .absolute()
        .left(px(slot.x + (1. - shown) * shift))
        .top(px(slot.y))
        .w(px(draw::TOOL_W))
        .h(px(draw::TOOL_H))
        .px(px(8.))
        .pr(px(10.))
        .rounded(px(sk.tool_r))
        .bg(draw::hue(if blocked { sk.blocked_bg } else { sk.card }))
        .shadow(if blocked { draw::off_shadow(clean) } else { draw::card_shadow(clean) })
        .opacity(shown.max(0.001))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(2.));
    if blocked || state.open.is_some() {
        node = node.cursor_default();
    } else {
        node = node.cursor_pointer().hover(move |el| el.shadow(draw::hover_shadow(clean))).on_click(cx.listener(move |g, _, window, cx| {
            focus_now(g, window, cx);
            g.tool_access_map.open_tool(index);
            cx.notify();
        }));
    }
    let ink = if blocked { draw::hue(sk.muted) } else { draw::hue(sk.ink) };
    node.child(
        div().opacity(if blocked { 0.45 } else { 1. }).flex().flex_col().gap(px(2.)).child(
            div().flex().items_center().gap(px(6.)).min_w_0().child(tile(TOOLS[index].mark, ink, sk.clean)).child(
                div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(sk.tool_font)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(draw::hue(sk.ink)).child(TOOLS[index].name),
            ).children(if calls.is_empty() { None } else { Some(div().flex_shrink_0().text_size(px(11.)).line_height(px(16.)).text_color(draw::hue(sk.muted)).font_features(nums()).child(format!("{}×", calls.len()))) }),
        ).child(tool_meta(kind, calls.last(), state.motion, sk)),
    )
    .into_any_element()
}

fn tool_meta(kind: Face, last: Option<&Call>, motion: f32, sk: &Skin) -> AnyElement {
    let mut row = div().h(px(16.)).pl(px(22.)).flex().items_center().overflow_hidden().text_size(px(11.)).line_height(px(16.)).text_color(draw::hue(sk.muted)).font_features(nums());
    row = match kind {
        Face::Running => row.child(badge("Running", sk.brand_bg, sk.brand_fg, sk)),
        Face::Failed => row.child(badge("Failed", sk.danger_bg, sk.danger_fg, sk)),
        Face::Used => row.child(last.map(last_label).unwrap_or_else(|| "Last call done".into())),
        Face::Idle => row.child("Not used yet"),
        Face::Blocked => row.child("No access"),
    };
    let _ = motion;
    row.into_any_element()
}

fn panel(state: &ToolAccessMapState, sk: &Skin, tool: usize, slot: &draw::Slot, stage_w: f32, cx: &mut Context<Gallery>) -> AnyElement {
    let stage_h = state.stage_h();
    let from = (slot.x, slot.y, draw::TOOL_W, draw::TOOL_H, sk.tool_r);
    let to = (0., 8., stage_w, (stage_h - 8.).max(draw::TOOL_H), 12.);
    let dur = if state.closing { 289. } else { 340. };
    let start = if state.closing { state.close_at } else { state.open_at };
    let mut t = draw::curve(((state.motion - start) / dur).clamp(0., 1.));
    if state.closing {
        t = 1. - t;
    }
    let x = from.0 + (to.0 - from.0) * t;
    let y = from.1 + (to.1 - from.1) * t;
    let w = from.2 + (to.2 - from.2) * t;
    let h = from.3 + (to.3 - from.3) * t;
    let radius = from.4 + (to.4 - from.4) * t;
    let fade = if state.closing {
        1. - draw::curve_std(((state.motion - state.close_at) / 120.).clamp(0., 1.))
    } else if state.motion < state.open_at + 120. {
        0.
    } else {
        draw::curve_std(((state.motion - state.open_at - 120.) / 220.).clamp(0., 1.))
    };
    let calls = &state.calls[state.agent][tool];
    let body_h = (h - 52.).max(0.);
    let mut column = div()
        .id("tam-panel")
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .overflow_hidden()
        .pt(px(4.))
        .px(px(12.))
        .pb(px(12.))
        .rounded(px(radius))
        .bg(draw::hue(sk.card))
        .shadow(draw::card_shadow(sk.clean))
        .flex()
        .flex_col()
        .child(panel_head(state, sk, tool, calls.len(), cx));
    if fade > 0.01 {
        if calls.is_empty() {
            column = column.child(
                div().opacity(fade).py(px(28.)).px(px(16.)).text_align_center().text_color(draw::hue(sk.muted)).child(format!("{} hasn't called it yet", AGENTS[state.agent].name)),
            );
        } else {
            column = column.child(panel_body(state, sk, tool, calls, stage_w, body_h, fade, cx));
        }
    }
    column.into_any_element()
}

fn panel_head(state: &ToolAccessMapState, sk: &Skin, tool: usize, count: usize, cx: &mut Context<Gallery>) -> AnyElement {
    let fill = sk.fill;
    let ink = sk.ink;
    div()
        .h(px(36.))
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .child(
            div()
                .id("tam-back")
                .size(px(24.))
                .ml(px(-2.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .text_color(draw::hue(sk.muted))
                .cursor_pointer()
                .hover(move |el| el.bg(draw::hue(fill)).text_color(draw::hue(ink)))
                .on_click(cx.listener(|g, _, window, cx| {
                    focus_now(g, window, cx);
                    g.tool_access_map.begin_close();
                    cx.notify();
                }))
                .child(draw::mark(Mark::Chevron, 12., draw::hue(sk.muted))),
        )
        .child(tile(TOOLS[tool].mark, draw::hue(sk.text), sk.clean))
        .child(div().flex_shrink_0().font_weight(FontWeight::MEDIUM).text_color(draw::hue(sk.strong)).whitespace_nowrap().child(TOOLS[tool].name))
        .child(
            div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(draw::hue(sk.muted)).child(TOOLS[tool].desc),
        )
        .child(div().ml_auto().flex_shrink_0().text_size(px(12.)).line_height(px(16.)).text_color(draw::hue(sk.muted)).font_features(nums()).child(units(count, "call")))
        .into_any_element()
}

fn panel_body(state: &ToolAccessMapState, sk: &Skin, tool: usize, calls: &[Call], stage_w: f32, body_h: f32, fade: f32, cx: &mut Context<Gallery>) -> AnyElement {
    let inner = (stage_w - 24.).max(160.);
    let left_w = (inner - 12.) * 0.45;
    let current = chosen(calls, state.selected);
    let mut list = div().id("tam-calls").w(px(left_w)).h(px(body_h)).overflow_y_scroll().p(px(2.)).flex().flex_col().gap(px(2.));
    for call in calls.iter().rev() {
        list = list.child(call_row(state, sk, call, current.is_some_and(|item| item.id == call.id), cx));
    }
    let detail = current.map(|call| detail(state, sk, call, fade, cx)).unwrap_or_else(|| div().into_any_element());
    div().flex().gap(px(12.)).h(px(body_h)).opacity(fade.max(0.001)).child(list).child(div().flex_1().min_w_0().h(px(body_h)).child(detail)).into_any_element()
}

fn call_row(state: &ToolAccessMapState, sk: &Skin, call: &Call, on: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let id = call.id;
    let well = sk.well;
    let fill = if on { sk.fill } else { 0 };
    let mut row = div()
        .id(format!("tam-call-{id}"))
        .h(px(30.))
        .w_full()
        .pl(px(6.))
        .pr(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(7.))
        .bg(draw::hue(fill))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, window, cx| {
            focus_now(g, window, cx);
            g.tool_access_map.choose(id);
            cx.notify();
        }));
    if !on {
        row = row.hover(move |el| el.bg(draw::hue(well)));
    }
    let icon_color = if call.status == Status::Failed { draw::hue(sk.danger_fg) } else { draw::hue(sk.muted) };
    let icon = match call.status {
        Status::Running => draw::spinner(10., (state.motion / 900.).rem_euclid(1.), icon_color),
        Status::Failed => draw::mark(Mark::Warn, 12., icon_color),
        _ => draw::mark(Mark::Check, 12., icon_color),
    };
    row.child(div().w(px(14.)).flex().items_center().justify_center().child(icon))
        .child(
            div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().font_family("Menlo").text_size(px(11.5)).line_height(px(16.)).text_color(draw::hue(sk.ink)).child(call.summary.to_string()),
        )
        .children(if call.replay { Some(chip("Replay", sk)) } else { None })
        .child(div().min_w(px(34.)).flex().justify_end().text_size(px(11.)).line_height(px(16.)).text_color(draw::hue(sk.muted)).font_features(nums()).child(call_time(call)))
        .into_any_element()
}

fn detail(state: &ToolAccessMapState, sk: &Skin, call: &Call, _fade: f32, cx: &mut Context<Gallery>) -> AnyElement {
    let alpha = draw::curve_std(((state.motion - state.detail_at) / 180.).clamp(0., 1.));
    let editing = state.draft.as_deref();
    let invalid = editing.is_some_and(|text| !json_ok(text));
    let running = call.status == Status::Running;
    let failed = call.status == Status::Failed;
    let output = if failed {
        call.error.as_deref().unwrap_or(if call.output.as_ref().is_empty() { "Failed" } else { call.output.as_ref() })
    } else if call.output.as_ref().is_empty() {
        "No output"
    } else {
        call.output.as_ref()
    };
    let mut column = div().h_full().flex().flex_col().gap(px(6.)).pt(px(2.)).opacity(alpha.max(0.001)).child(field_label("INPUT", Some(clock_label(call.at)), sk));
    if let Some(draft) = editing {
        column = column.child(code_block(format!("tam-edit-{}", call.id), draft, false, true, invalid, state.motion, sk));
    } else {
        column = column.child(code_block(format!("tam-in-{}", call.id), call.pretty.as_ref(), false, false, false, state.motion, sk));
    }
    let out_meta = call.duration.map(dur_label);
    column = column.child(field_label(if failed { "ERROR" } else { "OUTPUT" }, out_meta, sk));
    if running {
        column = column.child(waiting(state.motion, sk));
    } else {
        column = column.child(code_block(format!("tam-out-{}", call.id), output, failed, false, false, state.motion, sk));
    }
    column.child(actions(state, sk, running, editing.is_some(), invalid, cx)).into_any_element()
}

fn actions(state: &ToolAccessMapState, sk: &Skin, running: bool, editing: bool, invalid: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().mt_auto().pt(px(4.)).flex().items_center().justify_end().gap(px(6.));
    if editing && invalid {
        row = row.child(div().mr_auto().text_size(px(12.)).text_color(draw::hue(sk.danger_fg)).child("Not valid JSON"));
    }
    if editing {
        row = row.child(action("tam-cancel", "Cancel", false, false, true, sk, cx, |state| {
            state.auto = false;
            state.draft = None;
        }));
        row = row.child(action("tam-run", "Run", true, true, !invalid && !running, sk, cx, |state| state.replay()));
    } else {
        row = row.child(action("tam-edit", "Edit input", false, false, !running, sk, cx, |state| state.edit()));
        row = row.child(action("tam-replay", "Replay", true, true, !running, sk, cx, |state| state.replay()));
    }
    let _ = state;
    row.into_any_element()
}

fn action(id: &'static str, label: &'static str, primary: bool, icon: bool, enabled: bool, sk: &Skin, cx: &mut Context<Gallery>, apply: impl Fn(&mut ToolAccessMapState) + 'static) -> AnyElement {
    let h = sk.btn_h;
    let clean = sk.clean;
    let well = sk.well;
    let solid = sk.solid;
    let on_solid = sk.on_solid;
    let ink = sk.ink;
    let card = sk.card;
    let mut el = div()
        .id(id)
        .h(px(h))
        .pl(px(if primary { sk.btn_pl } else { sk.btn_px }))
        .pr(px(sk.btn_px))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(sk.btn_radius))
        .text_size(px(13.))
        .line_height(px(h))
        .font_weight(sk.heavy())
        .opacity(if enabled { 1. } else { 0.4 });
    if primary {
        el = el.bg(draw::hue(solid)).text_color(draw::hue(on_solid));
        if enabled {
            el = el.cursor_pointer().hover(|el| el.opacity(0.88));
        }
    } else {
        el = el.bg(draw::hue(card)).text_color(draw::hue(ink)).shadow(draw::card_shadow(clean));
        if enabled {
            el = el.cursor_pointer().hover(move |el| el.bg(draw::hue(well)));
        }
    }
    if enabled {
        el = el.on_click(cx.listener(move |g, _, window, cx| {
            focus_now(g, window, cx);
            apply(&mut g.tool_access_map);
            cx.notify();
        }));
    } else {
        drop(apply);
        el = el.cursor_default();
    }
    if icon {
        el = el.child(draw::mark(Mark::Replay, 12., draw::hue(if primary { on_solid } else { ink })));
    }
    el.child(label).into_any_element()
}

fn field_label(title: &str, meta: Option<String>, sk: &Skin) -> AnyElement {
    let mut row = div().h(px(16.)).flex().items_center().gap(px(6.)).text_size(px(10.)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(draw::hue(sk.muted)).child(title.to_string());
    if let Some(meta) = meta {
        row = row.child(div().ml_auto().text_size(px(11.)).line_height(px(16.)).font_weight(FontWeight::NORMAL).text_color(draw::hue(sk.faint)).font_features(nums()).child(meta));
    }
    row.into_any_element()
}

fn code_block(id: String, text: &str, error: bool, edit: bool, invalid: bool, motion: f32, sk: &Skin) -> AnyElement {
    let edge = if edit && invalid { sk.danger_fg } else if edit { sk.rail } else { sk.line };
    let mut block = div()
        .id(id)
        .w_full()
        .min_h(px(if edit { 108. } else { 34. }))
        .max_h(px(if edit { 148. } else { 96. }))
        .py(px(8.))
        .px(px(10.))
        .rounded(px(7.))
        .overflow_y_scroll()
        .bg(draw::hue(if edit { sk.card } else { sk.well }))
        .shadow(draw::inset(edge))
        .font_family("Menlo")
        .text_size(px(11.5))
        .line_height(px(17.))
        .text_color(draw::hue(if error { sk.danger_fg } else { sk.ink }));
    for line in text.split('\n') {
        block = block.child(div().min_h(px(17.)).whitespace_normal().child(if line.is_empty() { " ".to_string() } else { line.to_string() }));
    }
    if edit {
        let blink = if (motion / 530.).floor() as i32 % 2 == 0 { 1. } else { 0. };
        block = block.child(div().w(px(1.)).h(px(13.)).bg(draw::hue(sk.brand_fg)).opacity(blink));
    }
    block.into_any_element()
}

fn waiting(motion: f32, sk: &Skin) -> AnyElement {
    let wave = ((motion / 1_000.).rem_euclid(1.) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
    div()
        .id("tam-waiting")
        .min_h(px(34.))
        .py(px(8.))
        .px(px(10.))
        .rounded(px(7.))
        .bg(draw::hue(sk.well))
        .shadow(draw::inset(sk.line))
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(draw::hue(draw::mix(sk.muted, sk.faint, wave)))
        .child("Waiting for the result")
        .into_any_element()
}

fn badge(text: &str, bg: u32, fg: u32, sk: &Skin) -> AnyElement {
    div()
        .h(px(16.))
        .px(px(sk.badge_px))
        .flex()
        .items_center()
        .rounded(px(sk.badge_r))
        .bg(draw::hue(bg))
        .text_size(px(10.5))
        .line_height(px(16.))
        .font_weight(sk.heavy())
        .text_color(draw::hue(fg))
        .child(text.to_string())
        .into_any_element()
}

fn chip(text: &str, sk: &Skin) -> AnyElement {
    div()
        .h(px(16.))
        .px(px(sk.chip_px))
        .flex()
        .items_center()
        .rounded(px(sk.chip_r))
        .bg(draw::hue(sk.fill))
        .text_size(px(10.5))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(draw::hue(sk.text))
        .child(text.to_string())
        .into_any_element()
}

fn status_pill(text: &str, bg: u32, fg: u32, spin: bool, phase: f32, sk: &Skin) -> AnyElement {
    let mut pill = div()
        .h(px(sk.status_h))
        .pl(px(if spin { 4. } else { sk.status_px }))
        .pr(px(sk.status_px))
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .self_start()
        .rounded(px(sk.status_radius))
        .bg(draw::hue(bg))
        .text_size(px(sk.status_font))
        .line_height(px(sk.status_h))
        .font_weight(sk.heavy())
        .text_color(draw::hue(fg));
    if spin {
        pill = pill.child(draw::spinner(10., phase, draw::hue(fg)));
    }
    pill.child(text.to_string()).into_any_element()
}

fn avatar(size: f32, radius: f32, logo: f32, kind: Mark, ink: Hsla, clean: bool) -> AnyElement {
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .bg(draw::hue(0xffffffff))
        .shadow(draw::card_shadow(clean))
        .child(draw::mark(kind, logo, ink))
        .into_any_element()
}

fn tile(kind: Mark, ink: Hsla, clean: bool) -> AnyElement {
    div()
        .size(px(16.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .bg(draw::hue(0xffffffff))
        .shadow(draw::card_shadow(clean))
        .child(draw::mark(kind, 10., ink))
        .into_any_element()
}

fn text_align_center(el: Div) -> Div {
    el.flex().justify_center()
}

trait Align {
    fn text_align_center(self) -> Div;
}

impl Align for Div {
    fn text_align_center(self) -> Div {
        text_align_center(self)
    }
}

