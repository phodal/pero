//! The handoff log and the agent card opened from a tile.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::handoff_relay::{
    badge, face_of, lane_inner, received, rise, shown, Agent, End, Face, Kind, Now, Phase, Step,
    HandoffRelayState, AGENTS, EVENTS, FRAME, ROWS,
};
use super::handoff_relay_mark::{
    agent_color, edge, format_cost, format_time, glyph, logo, mark, mix, nums, pop, Glyph, Tokens,
};

pub(super) fn log(
    state: &HandoffRelayState,
    now: &Now,
    skin: &Tokens,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut list = div()
        .id("hr-log")
        .h(px(skin.row * ROWS))
        .my(px(8.))
        .overflow_y_scroll()
        .track_scroll(&state.scroll)
        .on_scroll(cx.listener(|g, ev: &ScrollEvent, _, _| {
            let dy = match ev.delta {
                ScrollDelta::Pixels(delta) => delta.y.as_f32(),
                ScrollDelta::Lines(delta) => delta.y * g.handoff_relay.row_h.get(),
            };
            if dy.abs() <= 0.5 {
                return;
            }
            let row = g.handoff_relay.row_h.get();
            let n = shown(g.handoff_relay.clock);
            let max = ((n as f32 - ROWS) * row).max(0.);
            let cur = -g.handoff_relay.scroll.offset().y.as_f32();
            g.handoff_relay.follow = max - cur < 12.;
        }));
    if now.n == 0 {
        let mut quiet = div()
            .h(px(skin.row * ROWS))
            .flex()
            .items_center()
            .justify_center()
            .text_color(skin.faint);
        if !skin.clean {
            quiet = quiet.text_size(px(12.5));
        }
        list = list.child(
            quiet.child(if EVENTS.is_empty() { "Nothing logged yet" } else { "Waiting for the first step" }),
        );
    }
    for (index, ev) in EVENTS.iter().take(now.n).enumerate() {
        list = list.child(log_row(ev, index, state.epoch, skin));
    }
    list.into_any_element()
}

fn log_row(ev: &Step, index: usize, epoch: u32, skin: &Tokens) -> AnyElement {
    let kind = if ev.end.is_some() {
        Kind::End
    } else if ev.to.is_some() {
        Kind::Handoff
    } else {
        Kind::Step
    };
    let mark_ix = ev.to.unwrap_or(ev.agent);
    let icon_color = if kind == Kind::Step && ev.logo.is_none() {
        skin.faint
    } else {
        agent_color(mark_ix)
    };
    let graphic = if kind == Kind::Step {
        if let Some(logo_kind) = ev.logo {
            let side = if ev.fill { skin.icon } else { (skin.icon - 8.).max(10.) };
            logo(logo_kind, side, skin.strong)
        } else {
            mark(&AGENTS[mark_ix].id, icon_color, false, true, &format!("log-{epoch}-{index}"))
        }
    } else {
        mark(&AGENTS[mark_ix].id, icon_color, false, true, &format!("log-{epoch}-{index}"))
    };
    let icon = div()
        .size(px(skin.icon))
        .flex_shrink_0()
        .rounded(px(skin.icon_r))
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .bg(skin.card)
        .shadow(edge(skin.clean))
        .child(graphic);
    let mut line = div().flex().flex_1().min_w_0().items_center().overflow_hidden();
    match kind {
        Kind::Handoff => {
            let from = ev.agent;
            let to = ev.to.unwrap_or(from);
            line = line
                .child(ink_name(AGENTS[from].name, skin))
                .child(div().mx(px(5.)).text_color(skin.faint).flex_shrink_0().child("→"))
                .child(ink_name(AGENTS[to].name, skin))
                .child(note_span(ev.text, skin));
        }
        Kind::End => {
            let failed = ev.end == Some(End::Failed);
            line = line.child(badge(ev.text, failed, skin, format!("hr-badge-{epoch}-{index}")));
            if let Some(note) = ev.note {
                line = line.child(note_span(note, skin));
            }
        }
        Kind::Step => {
            line = line.child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(ev.text),
            );
            if let Some(note) = ev.note {
                line = line.child(note_span(note, skin));
            }
        }
    }
    let at_size = if skin.clean { 12. } else { 12.5 };
    let at_lh = if skin.clean { 16. } else { 18. };
    let at_min = if skin.clean { 34. } else { 36. };
    let row = div()
        .h(px(skin.row))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(10.))
        .min_w_0()
        .child(icon)
        .child(line)
        .child(
            div()
                .min_w(px(at_min))
                .flex_shrink_0()
                .text_align(TextAlign::Right)
                .text_size(px(at_size))
                .line_height(px(at_lh))
                .text_color(skin.muted)
                .font_features(nums())
                .child(format_time(ev.at)),
        );
    rise(row, format!("hr-row-{epoch}-{index}"), skin.ease)
}

fn ink_name(text: &str, skin: &Tokens) -> AnyElement {
    div()
        .flex_shrink_0()
        .text_color(skin.ink)
        .font_weight(skin.hand_w)
        .child(text.to_string())
        .into_any_element()
}

fn note_span(text: &str, skin: &Tokens) -> AnyElement {
    div()
        .ml(px(4.))
        .min_w_0()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_color(skin.muted)
        .child(text.to_string())
        .into_any_element()
}

pub(super) fn card(
    state: &HandoffRelayState,
    now: &Now,
    index: usize,
    skin: &Tokens,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let agent = &AGENTS[index];
    let face = face_of(index, now);
    let busy = face == Face::Active && now.phase == Phase::Running;
    let revealed = received(index) <= state.clock && face != Face::Waiting;
    let (chip_text, chip_bg, chip_ink) = match face {
        Face::Active => ("Working", skin.run_bg, skin.run_ink),
        Face::Done => ("Done", skin.approved_bg, skin.approved_ink),
        Face::Failed => ("Failed", skin.failed_bg, skin.failed_ink),
        Face::Waiting => ("Waiting", skin.chip_bg, skin.text),
    };
    let (left0, top0) = card_origin(index, skin);
    let ease = skin.ease;
    let card_w = skin.card_w;
    let tools = tool_row(index, now.n, skin);
    let from = incoming(index, now.n);
    let to = outgoing(index, now.n);
    let steps = EVENTS.iter().take(now.n).filter(|ev| ev.agent == index && ev.to.is_none() && ev.end.is_none()).count();
    let cost: f32 = EVENTS.iter().take(now.n).filter(|ev| ev.agent == index).map(|ev| ev.cost).sum();
    let any_cost = EVENTS.iter().any(|ev| ev.cost > 0.);
    let held = if revealed { format_time(now.held[index]) } else { "–".into() };
    let step_text = if revealed { steps.to_string() } else { "–".into() };
    let cost_text = if revealed && any_cost { format_cost(cost) } else { "–".into() };
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(card_top(index, chip_text, chip_bg, chip_ink, skin, cx))
        .child(card_who(agent, index, busy, state.epoch, tools, skin));
    if from.is_some() || to.is_some() {
        body = body.child(card_links(from, to, skin));
    }
    body = body
        .child(card_stats(&held, &step_text, &cost_text, skin))
        .child(jump_btn(index, skin, cx));
    let open_n = state.open_n;
    div()
        .id(format!("hr-card-{open_n}"))
        .absolute()
        .w(px(card_w))
        .p(px(skin.card_pad))
        .rounded(px(skin.card_r))
        .bg(skin.card)
        .shadow(pop(skin.clean))
        .text_size(px(skin.card_font))
        .line_height(px(skin.card_lh))
        .text_color(skin.text)
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .child(body)
        .with_animation(
            format!("hr-card-pop-{open_n}"),
            Animation::new(Duration::from_millis(180)),
            move |el, t| {
                let u = ease(t);
                let w = card_w * (0.98 + 0.02 * u);
                let left = left0 + (card_w - w) * 0.5;
                el.left(px(left))
                    .top(px(top0 - 4. * (1. - u)))
                    .w(px(w))
                    .opacity(u.max(0.001))
            },
        )
        .into_any_element()
}

fn card_origin(index: usize, skin: &Tokens) -> (f32, f32) {
    let col = lane_inner(skin.tray_pad) / 4.;
    let center = skin.tray_pad + 8. + (index as f32 + 0.5) * col;
    let max_left = (FRAME - 8. - skin.card_w).max(8.);
    let left = (center - skin.card_w / 2.).clamp(8., max_left);
    let head = skin.head_pt + 20. + skin.title_gap + skin.task_lh + skin.head_pb;
    let block = skin.tile + 10. + skin.name_lh + skin.role_lh;
    let top = skin.tray_pad + head + skin.lane_top + block + 6.;
    (left, top)
}

fn card_top(
    index: usize,
    chip_text: &'static str,
    bg: Hsla,
    ink: Hsla,
    skin: &Tokens,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let side = if skin.clean { 22. } else { 24. };
    let radius = if skin.clean { 5. } else { 999. };
    let hover = skin.hover;
    let hot = skin.ink;
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_h(px(if skin.clean { 20. } else { 22. }))
        .child(
            div()
                .h(px(skin.chip_h))
                .px(px(skin.chip_px))
                .rounded(px(skin.chip_r))
                .bg(bg)
                .text_color(ink)
                .text_size(px(skin.chip))
                .line_height(px(skin.chip_h))
                .font_weight(FontWeight::MEDIUM)
                .flex_shrink_0()
                .child(chip_text),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(skin.muted)
                .child(format!("Agent {} of {}", index + 1, AGENTS.len())),
        )
        .child(
            div()
                .id("hr-close")
                .ml_auto()
                .size(px(side))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius))
                .cursor_pointer()
                .hover(move |style| style.bg(hover).text_color(hot))
                .on_click(cx.listener(|g, _, _, cx| {
                    g.handoff_relay.close_card();
                    cx.stop_propagation();
                    cx.notify();
                }))
                .child(glyph(Glyph::Close, 14., skin.muted)),
        )
        .into_any_element()
}

fn card_who(
    agent: &Agent,
    index: usize,
    busy: bool,
    epoch: u32,
    tools: AnyElement,
    skin: &Tokens,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .min_w_0()
        .child(
            div()
                .size(px(skin.who))
                .flex_shrink_0()
                .rounded(px(skin.who_r))
                .flex()
                .items_center()
                .justify_center()
                .bg(skin.card)
                .shadow(edge(skin.clean))
                .child(mark(agent.id, agent_color(index), busy, false, &format!("who-{epoch}-{index}"))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(skin.card_title))
                        .line_height(px(skin.card_title_lh))
                        .font_weight(skin.card_title_w)
                        .text_color(skin.strong)
                        .child(agent.name),
                )
                .child(
                    div()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_color(skin.muted)
                        .child(format!("{} · {}", agent.role, agent.model)),
                ),
        )
        .child(tools)
        .into_any_element()
}

fn tool_row(index: usize, n: usize, skin: &Tokens) -> AnyElement {
    let mut seen = Vec::new();
    for ev in EVENTS.iter().take(n) {
        if ev.agent != index {
            continue;
        }
        if let Some(kind) = ev.logo {
            if !seen.iter().any(|(have, _)| *have == kind) {
                seen.push((kind, ev.fill));
            }
        }
    }
    let mut row = div().flex().flex_shrink_0();
    for (i, (kind, fill)) in seen.iter().enumerate() {
        let side = if *fill { skin.icon } else { (skin.icon - 8.).max(10.) };
        let mut icon = div()
            .size(px(skin.icon))
            .flex_shrink_0()
            .rounded(px(skin.icon_r))
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .bg(skin.card)
            .shadow(ringed(skin.clean, skin.card))
            .child(logo(*kind, side, skin.strong));
        if i > 0 {
            icon = icon.ml(px(-4.));
        }
        row = row.child(icon);
    }
    row.into_any_element()
}

fn ringed(clean: bool, card: Hsla) -> Vec<BoxShadow> {
    let mut shadows = edge(clean);
    let spread = if clean { 1.5 } else { 2. };
    shadows.push(BoxShadow::new(px(0.), px(0.), card).spread_radius(px(spread)));
    shadows
}

fn incoming(index: usize, n: usize) -> Option<&'static Step> {
    if index == 0 {
        return None;
    }
    EVENTS.iter().take(n).find(|ev| ev.to == Some(index) && ev.agent != index)
}

fn outgoing(index: usize, n: usize) -> Option<&'static Step> {
    EVENTS.iter().take(n).find(|ev| ev.agent == index && ev.to.is_some() && ev.to != Some(index))
}

fn card_links(from: Option<&Step>, to: Option<&Step>, skin: &Tokens) -> AnyElement {
    let label_w = if skin.clean { 30. } else { 32. };
    let pad = if skin.clean { 8. } else { 10. };
    let mut list = div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .pt(px(pad))
        .border_t(px(skin.rule))
        .border_color(skin.line);
    if let Some(ev) = from {
        list = list.child(link_line("From", AGENTS[ev.agent].name, ev.text, label_w, skin));
    }
    if let Some(ev) = to {
        let ix = ev.to.unwrap_or(ev.agent);
        list = list.child(link_line("To", AGENTS[ix].name, ev.text, label_w, skin));
    }
    list.into_any_element()
}

fn link_line(label: &str, name: &str, text: &str, label_w: f32, skin: &Tokens) -> AnyElement {
    div()
        .flex()
        .items_baseline()
        .gap(px(6.))
        .min_w_0()
        .child(
            div()
                .w(px(label_w))
                .flex_shrink_0()
                .text_color(skin.muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_color(skin.ink)
                .font_weight(FontWeight::MEDIUM)
                .child(name.to_string()),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(skin.muted)
                .child(text.to_string()),
        )
        .into_any_element()
}

fn card_stats(held: &str, steps: &str, cost: &str, skin: &Tokens) -> AnyElement {
    let pad = if skin.clean { 8. } else { 10. };
    div()
        .flex()
        .gap(px(6.))
        .pt(px(pad))
        .border_t(px(skin.rule))
        .border_color(skin.line)
        .child(stat("Held it", held, skin))
        .child(stat("Steps", steps, skin))
        .child(stat("Cost", cost, skin))
        .into_any_element()
}

fn stat(label: &str, value: &str, skin: &Tokens) -> AnyElement {
    let size = if skin.clean { 11. } else { 11.5 };
    let lh = if skin.clean { 14. } else { 16. };
    div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(size))
                .line_height(px(lh))
                .text_color(skin.muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(skin.ink)
                .font_weight(skin.stat_w)
                .font_features(nums())
                .child(value.to_string()),
        )
        .into_any_element()
}

fn jump_btn(index: usize, skin: &Tokens, cx: &mut Context<Gallery>) -> AnyElement {
    let at = received(index);
    let label = format!("Jump to {}", format_time(at));
    let mut btn = div()
        .id(format!("hr-jump-{index}"))
        .h(px(if skin.clean { 28. } else { 32. }))
        .w_full()
        .rounded(px(if skin.clean { 6. } else { 999. }))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.strong)
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.handoff_relay.jump(at);
            cx.stop_propagation();
            cx.notify();
        }))
        .child(glyph(Glyph::Jump, 12., skin.muted))
        .child(label);
    if skin.clean {
        let bg = mix(skin.card, skin.strong, 0.04);
        btn = btn.bg(skin.card).shadow(edge(true)).hover(move |style| style.bg(bg));
    } else {
        let hover = skin.hover;
        btn = btn.bg(skin.chip_bg).hover(move |style| style.bg(hover));
    }
    btn.into_any_element()
}
