//! Nodes, lane labels, and popover cards for Handoff Swimlanes.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{
    duration, hue, inset_ring, lane_at, lane_busy, live_shadow, mix, over, pop_shadow, round_px, wash,
    shadow_of, status_name, tone, HandoffSwimlanesState, Kind, Lane, LaneKind, Node, Pick, Scene,
    Skin, Status, BAD_BG, BAD_FG, BOX, EDGE, EDGE_NEXT, FAINT, LABEL, LANES, LANE_H, RUN_BG, RUN_FG,
    WARN, WARN_BG, WARN_FG,
};
use crate::gallery::Gallery;
use crate::handoff_swimlanes_draw::*;

pub(super) fn node_el(node: &Node, state: &HandoffSwimlanesState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let id = node.id;
    let open = state.open == Some(Pick::Task(id));
    let ease = ease_of(skin.clean);
    let delay = 80 + node.col as u64 * 70;
    let x = node.x;
    let y = node.y;
    let w = node.w;
    let h = node.h;
    let body = div()
        .id(format!("hs-node-{id}"))
        .absolute()
        .left(px(x))
        .top(px(y - h * 0.5))
        .w(px(w))
        .h(px(h))
        .cursor_pointer()
        .child(node_face(node, open, skin))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.handoff_swimlanes.toggle(Pick::Task(id));
            cx.notify();
        }));
    body.with_animations(format!("hs-in-{id}"), chain(delay, 360, ease), move |el, ix, t| {
        let u = if delay > 0 && ix == 0 { 0. } else { t };
        let s = 0.94 + 0.06 * u;
        let nw = w * s;
        let nh = h * s;
        el.opacity(u).left(px(x + (w - nw) * 0.5)).top(px(y - h * 0.5 + (h - nh) * 0.5)).w(px(nw)).h(px(nh))
    })
    .into_any_element()
}

pub(super) fn node_dot(node: &Node, color: Hsla, cx: &mut Context<Gallery>) -> AnyElement {
    let id = node.id;
    let delay = 80 + node.col as u64 * 70;
    let left = node.x + node.w - 5.;
    let top = node.y - 5.;
    div()
        .id(format!("hs-dot-{id}"))
        .absolute()
        .left(px(left))
        .top(px(top))
        .size(px(10.))
        .child(dot_mark(color))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.handoff_swimlanes.toggle(Pick::Task(id));
            cx.notify();
        }))
        .with_animations(format!("hs-dot-in-{id}"), chain(delay, 240, ease_css), move |el, ix, t| {
            let shown = if delay > 0 && ix == 0 { 0. } else { t };
            el.opacity(shown)
        })
        .into_any_element()
}

fn node_face(node: &Node, open: bool, skin: &Skin) -> AnyElement {
    match node.kind {
        Kind::Task => task_face(node, open, skin),
        Kind::Gate => gate_face(node, open, skin),
        Kind::Start | Kind::End => event_face(node, skin),
    }
}

fn task_face(node: &Node, open: bool, skin: &Skin) -> AnyElement {
    let lane = &LANES[node.lane];
    let bg = match node.status {
        Status::Active => wash(node.color, 0.10),
        Status::Done => wash(node.color, 0.07),
        Status::Waiting => over(WARN_BG),
        Status::Failed => over(BAD_BG),
        _ => hue(BOX),
    };
    let fg = match node.status {
        Status::Active => skin.strong,
        Status::Done => skin.text,
        Status::Waiting => WARN_FG,
        Status::Failed => BAD_FG,
        _ => skin.muted,
    };
    let shadow = if node.status == Status::Active {
        live_shadow(node.color)
    } else if open {
        shadow_of(skin.clean, true)
    } else {
        shadow_of(skin.clean, false)
    };
    let mut row = div()
        .size_full()
        .px(px(10.))
        .flex()
        .items_center()
        .overflow_hidden()
        .rounded(px(skin.task_r))
        .bg(bg)
        .shadow(shadow)
        .text_size(px(12.))
        .line_height(px(15.))
        .text_color(hue(fg));
    if node.status != Status::Active {
        let on = shadow_of(skin.clean, true);
        row = row.hover(move |el| el.shadow(on.clone()));
    }
    let mut text = div().min_w(px(0.)).flex_1().line_clamp(2);
    if node.status == Status::Skipped {
        text = text.line_through();
        if let Some(line) = text.text_style().strikethrough.as_mut() {
            line.color = Some(hue(FAINT));
        }
    }
    text = text.child(node.title);
    let mut body = div().min_w(px(0.)).flex_1().flex().items_start().gap(px(5.));
    if node.status == Status::Active {
        let mark = if lane.logo {
            logo(12., 12., hue(skin.strong))
        } else {
            pixels(lane.id, &format!("box-{}", node.id), 12., 2.5, 1., true, hue(lane.color), lane.kind == LaneKind::Person)
        };
        body = body.child(div().mt(px(1.5)).flex_shrink_0().child(mark));
    } else if let Some(mark) = status_mark(node.status) {
        let color = if node.status == Status::Done { node.color } else { fg };
        body = body.child(div().mt(px(1.5)).flex_shrink_0().child(glyph(mark, hue(color))));
    }
    row.child(body.child(text)).into_any_element()
}

fn status_mark(status: Status) -> Option<Mark> {
    match status {
        Status::Done => Some(Mark::Check),
        Status::Failed => Some(Mark::Cross),
        Status::Waiting => Some(Mark::Clock),
        Status::Skipped => Some(Mark::Dash),
        _ => None,
    }
}

fn gate_chrome(skin: &Skin, on: bool) -> (Hsla, f32, Option<(f32, u32)>) {
    if skin.clean && on {
        (hue(0x00000024), 0.5, Some((2., 0x0000000f)))
    } else if skin.clean {
        (hue(0x0000000f), 0.5, Some((1., 0x0000000d)))
    } else if on {
        (hue(0xd6d6d6ff), 1., Some((2., 0x0000000f)))
    } else {
        (hue(skin.line), 1., Some((1., 0x0000000a)))
    }
}

fn gate_face(node: &Node, open: bool, skin: &Skin) -> AnyElement {
    let waiting = node.status == Status::Waiting;
    let failed = node.status == Status::Failed;
    let fill = if waiting { over(WARN_BG) } else if failed { over(BAD_BG) } else { hue(BOX) };
    let (ring, ring_w, shade) = if waiting { (mix(WARN, 0.55), 1., None) } else { gate_chrome(skin, open) };
    let glyph_color = if waiting { WARN_FG } else if failed { BAD_FG } else { skin.muted };
    let (label_bg, label_fg, label_shadow) = if waiting {
        (over(WARN_BG), WARN_FG, false)
    } else if failed {
        (over(BAD_BG), BAD_FG, false)
    } else if node.status == Status::Queued {
        (hue(BOX), skin.muted, true)
    } else {
        (hue(BOX), skin.text, true)
    };
    let gem = if waiting {
        let id = node.id;
        div()
            .absolute()
            .top(px(-5.))
            .left(px(-5.))
            .size(px(36.))
            .with_animation(format!("hs-ask-{id}"), Animation::new(Duration::from_millis(2000)).repeat(), move |el, t| {
                el.child(diamond(fill, ring, ring_w, ask_amount(t), None))
            })
            .into_any_element()
    } else {
        div()
            .absolute()
            .top(px(-5.))
            .left(px(-5.))
            .size(px(36.))
            .child(diamond(fill, ring, ring_w, 0., shade))
            .into_any_element()
    };
    let mut label = div()
        .max_w(px(96.))
        .h(px(18.))
        .px(px(skin.chip_px))
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(label_fg))
        .bg(label_bg);
    label = round_px(label, 5., skin.pill);
    if label_shadow {
        label = label.shadow(shadow_of(skin.clean, false));
    }
    let label = div()
        .absolute()
        .top(px(30.))
        .left(px(-35.))
        .w(px(96.))
        .flex()
        .justify_center()
        .child(label.child(node.title));
    div()
        .relative()
        .size_full()
        .child(gem)
        .child(div().absolute().inset_0().flex().items_center().justify_center().child(glyph_if(node.status, glyph_color)))
        .child(label)
        .into_any_element()
}

fn glyph_if(status: Status, color: u32) -> AnyElement {
    if let Some(mark) = status_mark(status) {
        glyph(mark, hue(color))
    } else {
        div().into_any_element()
    }
}

fn event_face(node: &Node, skin: &Skin) -> AnyElement {
    let end = node.kind == Kind::End;
    let (width, color) = if end && node.status == Status::Done {
        (3., skin.ink)
    } else if end {
        (3., EDGE_NEXT)
    } else {
        (1.5, EDGE)
    };
    let hover_w = if end { 3. } else { 1.5 };
    let hover = inset_ring(skin.ink, hover_w);
    div()
        .size_full()
        .rounded_full()
        .bg(hue(BOX))
        .shadow(inset_ring(color, width))
        .hover(move |el| el.shadow(hover.clone()))
        .into_any_element()
}

pub(super) fn lane_el(index: usize, lane: &Lane, _state: &HandoffSwimlanesState, scene: &Scene, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let id = lane.id;
    let busy = lane_busy(scene, index);
    let mark = if lane.logo {
        logo(16., 14., hue(skin.strong))
    } else {
        pixels(lane.id, &format!("lane-{id}"), 16., 3., 1.5, busy, hue(lane.color), lane.kind == LaneKind::Person)
    };
    let strong = hue(skin.strong);
    div()
        .id(format!("hs-lane-{id}"))
        .absolute()
        .left(px(0.))
        .top(px(index as f32 * LANE_H))
        .w(px(LABEL))
        .h(px(LANE_H))
        .pl(px(2.))
        .pr(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(6.))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.handoff_swimlanes.toggle(Pick::Lane(id));
            cx.notify();
        }))
        .child(mark)
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .child(
                    div()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_weight(skin.title)
                        .text_color(hue(skin.ink))
                        .line_height(px(20.))
                        .hover(move |el| el.text_color(strong))
                        .child(lane.name),
                )
                .child(
                    div()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(hue(skin.muted))
                        .child(lane.role),
                ),
        )
        .into_any_element()
}

pub(super) fn card_el(state: &HandoffSwimlanesState, scene: &Scene, skin: &Skin, cx: &mut Context<Gallery>) -> Option<AnyElement> {
    let (left, edge, above, body) = match state.open? {
        Pick::Task(id) => {
            let node = scene.nodes.iter().find(|node| node.id == id)?;
            let left = (node.x + node.w * 0.5 - 128.).clamp(8., (scene.width - 256. - 8.).max(8.));
            let above = node.lane >= 4;
            let edge = if above { scene.height - (node.y - node.h * 0.5 - 8.) } else { node.y + node.h * 0.5 + 8. };
            (left, edge, above, task_card(node, scene, skin, cx))
        }
        Pick::Lane(id) => {
            let index = lane_at(id);
            let above = index >= 4;
            let center = index as f32 * LANE_H + LANE_H * 0.5;
            let edge = if above { scene.height - (center - 30. - 8.) } else { center + 30. + 8. };
            (8., edge, above, lane_card(index, scene, skin, cx))
        }
    };
    let ease = ease_of(skin.clean);
    let pop = state.pop;
    let mut shell = div()
        .id("hs-card")
        .absolute()
        .left(px(left))
        .w(px(256.))
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.handoff_swimlanes.poke();
            cx.notify();
        }))
        .child(body);
    shell = if above { shell.bottom(px(edge)) } else { shell.top(px(edge)) };
    Some(
        shell
            .with_animation(format!("hs-pop-{pop}"), Animation::new(Duration::from_millis(180)).with_easing(ease), move |el, t| {
                let o = t.max(0.001);
                if above {
                    el.opacity(o).bottom(px(edge - 3. * (1. - t)))
                } else {
                    el.opacity(o).top(px(edge - 3. * (1. - t)))
                }
            })
            .into_any_element(),
    )
}

fn card_shell(skin: &Skin) -> Div {
    div()
        .w(px(256.))
        .pt(px(skin.card_pad))
        .px(px(skin.card_pad))
        .pb(px(skin.card_pad + 1.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .rounded(px(skin.card_r))
        .bg(hue(BOX))
        .shadow(pop_shadow(skin.clean))
        .font_family("Inter")
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(skin.text))
}

fn chip(label: &str, bg: u32, fg: u32, skin: &Skin) -> AnyElement {
    let el = div()
        .h(px(18.))
        .px(px(skin.chip_px))
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(11.))
        .line_height(px(18.))
        .text_color(hue(fg))
        .bg(hue(bg));
    round_px(el, 5., skin.pill).child(label.to_string()).into_any_element()
}

fn close_btn(skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id("hs-close")
        .ml_auto()
        .mt(px(-2.))
        .mr(px(-4.))
        .mb(px(-2.))
        .size(px(22.))
        .flex_shrink_0()
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover({
            let tag = hue(skin.tag);
            move |el| el.bg(tag)
        })
        .child(glyph(Mark::Close, hue(skin.muted)))
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.handoff_swimlanes.poke();
            g.handoff_swimlanes.open = None;
            cx.notify();
        }))
        .into_any_element()
}

fn who(lane: usize, busy: bool, anim: &str, box_px: f32, cell: f32, gap: f32, skin: &Skin) -> AnyElement {
    let lane = &LANES[lane];
    let mark = if lane.logo {
        logo(box_px.max(16.), 14., hue(skin.strong))
    } else {
        pixels(lane.id, anim, box_px, cell, gap, busy, hue(lane.color), lane.kind == LaneKind::Person)
    };
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .min_w(px(0.))
        .text_color(hue(skin.ink))
        .font_weight(FontWeight::MEDIUM)
        .child(mark)
        .child(div().overflow_hidden().whitespace_nowrap().text_ellipsis().child(lane.name))
        .into_any_element()
}

fn task_card(node: &Node, scene: &Scene, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let lane = &LANES[node.lane];
    let kind = match node.kind {
        Kind::Gate => "Approval",
        Kind::Start => "Start",
        Kind::End => "End",
        Kind::Task => "Task",
    };
    let (inn, out) = ends(scene, node);
    let mut body = card_shell(skin).child(card_top(kind, node, skin, cx)).child(
        div().text_size(px(13.)).line_height(px(18.)).font_weight(skin.title).text_color(hue(skin.strong)).child(node.title),
    );
    let busy = node.status == Status::Active;
    let mut row = div().flex().items_center().gap(px(8.)).min_w(px(0.)).child(who(node.lane, busy, &format!("who-{}", node.id), 14., 2.5, 1.25, skin));
    if !lane.role.is_empty() {
        row = row.child(div().min_w(px(0.)).overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(hue(skin.muted)).child(lane.role));
    }
    body = body.child(row);
    if let Some(detail) = node.detail {
        body = body.child(div().line_clamp(4).child(detail));
    }
    if !inn.is_empty() || !out.is_empty() {
        body = body.child(flow_block(&inn, &out, scene, skin));
    }
    if node.kind == Kind::Gate && node.status == Status::Waiting {
        body = body.child(actions(skin, cx));
    }
    body.into_any_element()
}

fn card_top(kind: &str, node: &Node, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut top = div().flex().items_center().gap(px(6.)).min_h(px(20.)).min_w(px(0.)).child(chip(kind, skin.tag, skin.text, skin));
    if node.kind == Kind::Task || node.kind == Kind::Gate {
        let (bg, fg) = tone(node.status, skin);
        top = top.child(chip(status_name(node.status), bg, fg, skin));
    }
    if let Some(time) = duration(node.id, node.status) {
        top = top.child(div().text_color(hue(skin.muted)).whitespace_nowrap().child(time));
    }
    top.child(close_btn(skin, cx)).into_any_element()
}

fn ends(scene: &Scene, node: &Node) -> (Vec<usize>, Vec<usize>) {
    let index = scene.nodes.iter().position(|item| item.id == node.id).unwrap_or(0);
    let mut inn = Vec::new();
    let mut out = Vec::new();
    for wire in &scene.wires {
        if wire.to == index {
            inn.push(wire.from);
        }
        if wire.from == index {
            out.push(wire.to);
        }
    }
    (inn, out)
}

fn flow_block(inn: &[usize], out: &[usize], scene: &Scene, skin: &Skin) -> AnyElement {
    let mut block = div().flex().flex_col().gap(px(6.)).pt(px(8.)).border_t(px(0.5)).border_color(hue(skin.line));
    if !inn.is_empty() {
        block = block.child(flow_row("From", false, unique_lanes(inn, scene), skin));
    }
    if !out.is_empty() {
        block = block.child(flow_row("To", true, unique_lanes(out, scene), skin));
    }
    block.into_any_element()
}

fn unique_lanes(nodes: &[usize], scene: &Scene) -> Vec<usize> {
    let mut out = Vec::new();
    for index in nodes {
        let lane = scene.nodes[*index].lane;
        if !out.contains(&lane) {
            out.push(lane);
        }
    }
    out
}

fn flow_row(label: &str, arrow: bool, lanes: Vec<usize>, skin: &Skin) -> AnyElement {
    let mut tags = div().flex().flex_wrap().gap_x(px(10.)).gap_y(px(2.)).min_w(px(0.));
    for lane in lanes {
        tags = tags.child(who(lane, false, &format!("flow-{label}-{}", LANES[lane].id), 14., 2.5, 1.25, skin));
    }
    let mut name = div()
        .w(px(40.))
        .h(px(18.))
        .flex()
        .items_center()
        .gap(px(3.))
        .line_height(px(18.))
        .text_color(hue(skin.muted))
        .child(label.to_string());
    if arrow {
        name = name.child(glyph(Mark::Arrow, hue(skin.muted)));
    }
    div().flex().items_start().gap(px(6.)).child(name).child(tags).into_any_element()
}

fn actions(skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let reject = round_px(
        div()
            .h(px(28.))
            .px(px(skin.btn_px))
            .flex()
            .items_center()
            .text_size(px(13.))
            .line_height(px(28.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .bg(hue(BOX))
            .text_color(hue(skin.strong))
            .shadow(shadow_of(skin.clean, false)),
        6.,
        skin.pill,
    );
    let on = shadow_of(skin.clean, true);
    let reject = reject.hover(move |el| el.shadow(on.clone())).child("Reject");
    let approve = round_px(
        div()
            .h(px(28.))
            .px(px(skin.btn_px))
            .flex()
            .items_center()
            .text_size(px(13.))
            .line_height(px(28.))
            .font_weight(skin.primary)
            .cursor_pointer()
            .bg(hue(skin.strong))
            .text_color(hue(BOX))
            .hover(|el| el.opacity(0.88))
            .child("Approve"),
        6.,
        skin.pill,
    );
    div()
        .flex()
        .justify_end()
        .gap(px(6.))
        .pt(px(8.))
        .border_t(px(0.5))
        .border_color(hue(skin.line))
        .child(reject.id("hs-reject").on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.handoff_swimlanes.jump(0);
            cx.notify();
        })))
        .child(approve.id("hs-approve").on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.handoff_swimlanes.jump(5);
            cx.notify();
        })))
        .into_any_element()
}

fn lane_card(index: usize, scene: &Scene, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let lane = &LANES[index];
    let busy = lane_busy(scene, index);
    let (tasks, done, inn, out) = traffic(scene, index);
    let kind = match lane.kind {
        LaneKind::Person => "Person",
        LaneKind::Agent => "Agent",
        LaneKind::Tool => "Tool",
    };
    let mut tags = div()
        .flex()
        .flex_wrap()
        .gap(px(4.))
        .child(chip(kind, skin.tag, skin.text, skin))
        .child(chip(lane.role, skin.tag, skin.text, skin));
    if lane.kind != LaneKind::Person {
        let (bg, fg, label) = if busy { (RUN_BG, RUN_FG, "Working") } else { (skin.tag, skin.text, "Idle") };
        tags = tags.child(chip(label, bg, fg, skin));
    }
    let mut body = card_shell(skin)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_h(px(20.))
                .child(if lane.logo {
                    logo(16., 14., hue(skin.strong))
                } else {
                    pixels(lane.id, &format!("card-lane-{}", lane.id), 16., 3., 1.5, busy, hue(lane.color), lane.kind == LaneKind::Person)
                })
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(13.))
                        .line_height(px(20.))
                        .font_weight(skin.title)
                        .text_color(hue(skin.strong))
                        .child(lane.name),
                )
                .child(close_btn(skin, cx)),
        )
        .child(tags);
    if let Some(detail) = lane.detail {
        body = body.child(div().line_clamp(4).child(detail));
    }
    body.child(
        div()
            .grid()
            .grid_cols(2)
            .gap(px(6.))
            .pt(px(8.))
            .border_t(px(0.5))
            .border_color(hue(skin.line))
            .child(stat("Tasks", tasks, skin))
            .child(stat("Done", done, skin))
            .child(stat("Handed to it", inn, skin))
            .child(stat("Handed on", out, skin)),
    )
    .into_any_element()
}

fn stat(label: &str, value: usize, skin: &Skin) -> AnyElement {
    div()
        .min_w(px(0.))
        .child(div().text_size(px(11.)).line_height(px(14.)).text_color(hue(skin.muted)).child(label.to_string()))
        .child(div().font_weight(FontWeight::MEDIUM).text_color(hue(skin.ink)).child(value.to_string()))
        .into_any_element()
}

fn traffic(scene: &Scene, lane: usize) -> (usize, usize, usize, usize) {
    let mut tasks = 0;
    let mut done = 0;
    for node in &scene.nodes {
        if node.lane != lane || (node.kind != Kind::Task && node.kind != Kind::Gate) {
            continue;
        }
        tasks += 1;
        if node.status == Status::Done {
            done += 1;
        }
    }
    let mut inn = 0;
    let mut out = 0;
    for wire in &scene.wires {
        let a = scene.nodes[wire.from].lane;
        let b = scene.nodes[wire.to].lane;
        if b == lane && a != lane {
            inn += 1;
        }
        if a == lane && b != lane {
            out += 1;
        }
    }
    (tasks, done, inn, out)
}
