//! Drawing for the Token Flow preview.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::gallery::Gallery;
use crate::look::Look;
use crate::token_flow_draw::*;

use super::*;

pub(crate) fn token_flow_view(state: &TokenFlowState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let scene = layout(
        sk.clean,
        &state.tok,
        &state.usd,
        state.rtok,
        state.rusd,
        state.mix,
        &state.born,
        state.clock,
        state.clock - state.wave_at,
        state.hover.or(state.open),
        state.streaming(),
    );
    let mut root = div()
        .id("token-flow")
        .focusable()
        .on_click(cx.listener(|g, _, _, cx| {
            g.token_flow.auto = false;
            cx.notify();
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key.as_str() == "escape" {
                g.token_flow.auto = false;
                g.token_flow.open = None;
                g.token_flow.hover = None;
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .w(px(800.))
        .bg(hue(0xffffffff))
        .rounded(px(if sk.clean { 10. } else { 12. }))
        .overflow_hidden()
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .font_weight(FontWeight::NORMAL)
        .text_color(sk.text)
        .opacity(state.opacity);
    if sk.clean {
        root = root.pt(px(14.)).px(px(16.)).pb(px(12.));
    } else {
        root = root.pb(px(16.));
    }
    root.child(column(&sk, state, &scene, cx)).into_any_element()
}

fn column(sk: &Skin, state: &TokenFlowState, scene: &FlowScene, cx: &mut Context<Gallery>) -> AnyElement {
    let mut body = div().flex().flex_col();
    if sk.clean {
        body = body
            .child(head_row(sk, state, cx))
            .child(div().mt(px(6.)).child(sum_row(sk, state)))
            .child(div().mt(px(12.)).child(chart(sk, state, scene, cx)));
    } else {
        body = body
            .child(head_row(sk, state, cx))
            .child(div().px(px(18.)).mt(px(12.)).child(sum_row(sk, state)))
            .child(div().px(px(18.)).mt(px(10.)).child(chart(sk, state, scene, cx)));
    }
    body.into_any_element()
}

fn head_row(sk: &Skin, state: &TokenFlowState, cx: &mut Context<Gallery>) -> AnyElement {
    let title = if sk.clean {
        div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(13.)).line_height(px(28.)).font_weight(FontWeight::MEDIUM).text_color(sk.strong).child("Answer a refund question")
    } else {
        div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(14.)).line_height(px(52.)).font_weight(FontWeight::SEMIBOLD).text_color(sk.strong).child("Answer a refund question")
    };
    let mut row = div().w_full().flex().items_center().gap(px(if sk.clean { 8. } else { 10. })).child(head_mark(state.streaming(), state.elapsed())).child(title).child(switch(sk, state, cx));
    if sk.clean {
        row = row.min_h(px(28.));
    } else {
        row = row.h(px(52.)).pl(px(18.)).pr(px(14.)).border_b_1().border_color(sk.line);
    }
    row.into_any_element()
}

fn switch(sk: &Skin, state: &TokenFlowState, cx: &mut Context<Gallery>) -> AnyElement {
    let h = if sk.clean { 24. } else { 26. };
    let min_w = if sk.clean { 28. } else { 30. };
    let pad = if sk.clean { 8. } else { 10. };
    let radius = if sk.clean { 6. } else { 7. };
    let mut row = div().ml_auto().flex().flex_none().gap(px(2.));
    if !sk.clean {
        row = row.p(px(2.)).rounded(px(9.)).bg(sk.track);
    }
    row.child(opt("token-flow-tokens", "Tokens", !state.unit_cost, false, h, min_w, pad, radius, sk, cx))
        .child(opt("token-flow-cost", "$", state.unit_cost, true, h, min_w, pad, radius, sk, cx))
        .into_any_element()
}

fn opt(id: &'static str, label: &'static str, on: bool, cost: bool, h: f32, min_w: f32, pad: f32, radius: f32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut button = div()
        .id(id)
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.token_flow.auto = false;
            g.token_flow.unit_cost = cost;
            cx.notify();
        }))
        .h(px(h))
        .min_w(px(min_w))
        .px(px(pad))
        .rounded(px(radius))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(h))
        .cursor_pointer();
    if on {
        button = button.text_color(sk.ink);
        button = if sk.clean { button.bg(sk.picked) } else { button.bg(sk.card).shadow(checked_shadow()) };
    } else {
        let ink = sk.ink;
        button = button.text_color(if sk.clean { sk.text } else { sk.muted }).hover(move |style| style.text_color(ink));
    }
    button.child(label).into_any_element()
}

fn sum_row(sk: &Skin, state: &TokenFlowState) -> AnyElement {
    let (raw_t, raw_c) = targets(state.progress());
    let shown_t = side_max(&state.ntok);
    let shown_c = side_max(&state.nusd);
    let raw_total = if state.unit_cost { side_max(&raw_c) } else { side_max(&raw_t) };
    let prev = if state.unit_cost { PREV_COST } else { PREV_TOKENS };
    let big = if state.unit_cost { fmt_money(shown_c) } else { fmt_compact(shown_t) };
    let unit = if state.unit_cost {
        "spent".to_string()
    } else if shown_t.round() == 1. {
        "token".to_string()
    } else {
        "tokens".to_string()
    };
    let other = if state.unit_cost { format!("{} tokens", fmt_compact(shown_t)) } else { fmt_money(shown_c) };
    let streaming = state.streaming();
    let pct = if prev > 0. { (raw_total - prev) / prev } else { 0. };
    let delta = if streaming {
        format!("Last run {}", if state.unit_cost { fmt_money(prev) } else { fmt_count(prev) })
    } else if pct.abs() <= 0.005 {
        "Same as last run".into()
    } else {
        let n = ((pct.abs() * 100.).round() as i64).min(999);
        format!("{}{n}% vs last run", if pct > 0. { "+" } else { "−" })
    };
    let up = !streaming && pct > 0.005;
    let flat = streaming || pct.abs() <= 0.005;
    let (bg, fg) = if up { (sk.bad_bg, sk.bad) } else if flat { (sk.track, sk.text) } else { (sk.good_bg, sk.good) };
    let badge_h = if sk.clean { 20. } else { 22. };
    let fade = ease(((state.clock - state.badge_at) / 0.24).clamp(0., 1.), 0.25, 0.1, 0.25, 1.);
    let big_size = if sk.clean { 22. } else { 24. };
    let big_lh = if sk.clean { 30. } else { 32. };
    let big_w = if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.))
        .gap_y(px(4.))
        .child(div().text_size(px(big_size)).line_height(px(big_lh)).font_weight(big_w).text_color(sk.strong).font_features(nums()).child(big))
        .child(div().ml(px(-4.)).text_size(px(12.)).line_height(px(20.)).text_color(sk.muted).child(unit))
        .child(
            div()
                .flex()
                .items_center()
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(sk.muted)
                .font_features(nums())
                .child(div().w(px(1.)).h(px(12.)).mr(px(8.)).bg(sk.faint))
                .child(other),
        )
        .child(
            div()
                .h(px(badge_h))
                .px(px(if sk.clean { 6. } else { 9. }))
                .rounded(px(if sk.clean { 5. } else { 999. }))
                .bg(bg)
                .text_color(fg)
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .line_height(px(badge_h))
                .flex()
                .items_center()
                .whitespace_nowrap()
                .font_features(nums())
                .opacity(fade)
                .child(delta),
        )
        .into_any_element()
}

fn chart(sk: &Skin, state: &TokenFlowState, scene: &FlowScene, cx: &mut Context<Gallery>) -> AnyElement {
    let mut cards = Vec::new();
    for index in 0..12 {
        cards.push(card(sk, state, scene, index as u8, cx));
    }
    let tip = tooltip(sk, state, scene);
    let detail = detail(sk, state, scene, cx);
    let mut board = div().relative().w(px(scene.w)).h(px(scene.h));
    if !sk.clean {
        for (i, label) in ["Sources", "Models", "Outcomes"].iter().enumerate() {
            let (x, w) = scene.cols[i];
            board = board.child(
                div()
                    .absolute()
                    .top(px(2.))
                    .left(px(x))
                    .w(px(w))
                    .h(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(px(16.))
                    .text_color(sk.muted)
                    .whitespace_nowrap()
                    .child(label.to_uppercase()),
            );
        }
    }
    board = board.child(bands(scene.clone())).children(cards);
    if let Some(tip) = tip {
        board = board.child(tip);
    }
    if let Some(detail) = detail {
        board = board.child(detail);
    }
    board.into_any_element()
}

fn card(sk: &Skin, state: &TokenFlowState, scene: &FlowScene, index: u8, cx: &mut Context<Gallery>) -> AnyElement {
    let node = index as usize;
    let box_ = scene.cards[node];
    let spec = &NODES[node];
    let model = spec.col == 1;
    let tokens = node_value(node, &state.ntok);
    let cost = node_value(node, &state.nusd);
    let primary = if state.unit_cost { fmt_exact(cost) } else { fmt_count(tokens) };
    let secondary = if state.unit_cost { format!("{} tokens", fmt_count(tokens)) } else { fmt_exact(cost) };
    let apps_here = spec.kind as u8 == Kind::Tool as u8;
    let total = if state.unit_cost { side_max(&state.nusd) } else { side_max(&state.ntok) };
    let unit = if state.unit_cost { cost } else { tokens };
    let share = if total > 0. { (unit / total).min(1.) } else { 0. };
    let name_w = if model && sk.clean {
        FontWeight::MEDIUM
    } else if model {
        FontWeight::SEMIBOLD
    } else {
        FontWeight::NORMAL
    };
    let mut numbers = div().flex().items_center().min_w_0().child(
        div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().font_features(nums()).child(primary),
    );
    if !apps_here {
        numbers = numbers
            .child(div().w(px(1.)).h(px(10.)).mx(px(6.)).bg(sk.faint).flex_none())
            .child(div().whitespace_nowrap().font_features(nums()).child(secondary));
    }
    let mut meta = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.))
        .w_full()
        .text_size(px(11.))
        .line_height(px(16.))
        .text_color(sk.muted)
        .child(numbers);
    if apps_here {
        meta = meta.child(apps(sk.muted));
    }
    let extra = if model {
        let mut split = div().flex_1().h(px(4.)).min_w_0().rounded(px(2.)).overflow_hidden().flex().gap(px(1.5)).bg(sk.track);
        let mut weight = 0_f32;
        let mut parts = Vec::new();
        for (i, link) in LINK.iter().enumerate() {
            if link.from != index || scene.shares[i] <= 0. {
                continue;
            }
            parts.push((scene.shares[i], NODES[link.to as usize].color));
            weight += scene.shares[i];
        }
        for (share, color) in parts {
            split = split.child(div().h_full().min_w(px(2.)).flex_grow(share / weight.max(1e-6_f32)).bg(hue(tint(color, 0.8))));
        }
        Some(
            div()
                .mt(px(5.))
                .flex()
                .items_center()
                .gap(px(8.))
                .w_full()
                .child(split)
                .child(div().flex_none().text_size(px(11.)).line_height(px(16.)).text_color(sk.muted).whitespace_nowrap().font_features(nums()).child(format!("{} / 1K", fmt_rate(spec.price))))
                .into_any_element(),
        )
    } else {
        Some(
            div()
                .mt(px(5.))
                .flex()
                .items_center()
                .gap(px(8.))
                .w_full()
                .child(
                    div()
                        .flex_1()
                        .h(px(4.))
                        .min_w_0()
                        .rounded(px(2.))
                        .overflow_hidden()
                        .bg(sk.track)
                        .child(div().h_full().w(relative(share)).rounded(px(2.)).bg(hue(tint(spec.color, if sk.clean { 0.75 } else { 1. })))),
                )
                .child(div().flex_none().text_size(px(11.)).line_height(px(16.)).text_color(sk.muted).whitespace_nowrap().font_features(nums()).child(format!("{} of all", fmt_share(share))))
                .into_any_element(),
        )
    };
    let mut text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .justify_center()
        .child(div().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(13.)).line_height(px(18.)).font_weight(name_w).text_color(sk.ink).child(spec.label))
        .child(meta);
    if let Some(extra) = extra {
        text = text.child(extra);
    }
    let content = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .px(px(if model { if sk.clean { 12. } else { 14. } } else if sk.clean { 10. } else { 0. }))
        .pl(px(if !model && !sk.clean { 14. } else { if model { if sk.clean { 12. } else { 14. } } else { 10. } }))
        .pr(px(if !model && !sk.clean { 12. } else { if model { if sk.clean { 12. } else { 14. } } else { 10. } }))
        .flex()
        .items_center()
        .gap(px(8.))
        .opacity(if box_.dim { 0.4 } else { 1. })
        .child(mark(spec.kind, false, spec.kind as u8 == Kind::Agent as u8 && state.streaming(), state.elapsed(), sk.ink_u))
        .child(text);
    let radius = if model { if sk.clean { 10. } else { 12. } } else if sk.clean { 8. } else { 10. };
    let mut face = div().relative().flex().w(px(box_.w)).h(px(box_.h)).rounded(px(radius)).overflow_hidden();
    face = if model && !sk.clean {
        face.bg(linear_gradient(180., linear_color_stop(hue(0xffffffff), 0.), linear_color_stop(hue(0xf7f7f7ff), 1.)))
    } else {
        face.bg(hue(0xffffffff))
    };
    if !model && !sk.clean {
        face = face.child(div().absolute().left(px(0.)).top(px(0.)).w(px(3.)).h(px(box_.h)).bg(hue(spec.color)));
    }
    face = face.child(content);
    div()
        .id(format!("token-flow-card-{index}"))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                if g.token_flow.hover != Some(index) {
                    g.token_flow.hover = Some(index);
                    g.token_flow.hover_at = g.token_flow.clock;
                }
            } else if g.token_flow.hover == Some(index) {
                g.token_flow.hover = None;
            }
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.token_flow.auto = false;
            if g.token_flow.open == Some(index) {
                g.token_flow.open = None;
            } else {
                g.token_flow.open = Some(index);
                g.token_flow.opened_at = g.token_flow.clock;
            }
            cx.notify();
        }))
        .absolute()
        .left(px(box_.x))
        .top(px(box_.y))
        .w(px(box_.w))
        .h(px(box_.h))
        .rounded(px(radius))
        .cursor_pointer()
        .shadow(if box_.on { lift_shadow(sk.clean) } else { card_shadow(sk.clean) })
        .hover({
            let clean = sk.clean;
            move |style| style.shadow(lift_shadow(clean))
        })
        .child(face)
        .into_any_element()
}

fn tooltip(sk: &Skin, state: &TokenFlowState, scene: &FlowScene) -> Option<AnyElement> {
    if state.open.is_some() {
        return None;
    }
    let index = state.hover?;
    let node = index as usize;
    if NODES[node].col != 1 {
        return None;
    }
    let card = scene.cards[node];
    let (raw_t, raw_c) = targets(state.progress());
    let tokens = node_value(node, &raw_t);
    let cost = node_value(node, &raw_c);
    let total = side_max(&raw_t);
    let share = if total > 0. { (tokens / total).min(1.) } else { 0. };
    let right = card.x + card.w + 230. < scene.w;
    let x = if right { card.x + card.w + 10. } else { card.x - 10. };
    let y = (card.y + card.h * 0.5).clamp(30., scene.h - 30.) - if sk.clean { 22.5 } else { 23.5 };
    let fade = ease(((state.clock - state.hover_at) / 0.14).clamp(0., 1.), 0.25, 0.1, 0.25, 1.);
    let weight = if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD };
    let num = if sk.clean { sk.text } else { sk.tip_ink };
    let mut tip = div()
        .absolute()
        .top(px(y))
        .max_w(px(260.))
        .px(px(10.))
        .pt(px(if sk.clean { 6. } else { 7. }))
        .pb(px(if sk.clean { 7. } else { 8. }))
        .rounded(px(8.))
        .bg(sk.tip)
        .shadow(tag_shadow(sk.clean))
        .opacity(fade)
        .whitespace_nowrap()
        .child(div().text_size(px(12.)).line_height(px(16.)).font_weight(weight).text_color(sk.tip_ink).overflow_hidden().text_ellipsis().child(NODES[node].label))
        .child(
            div()
                .flex()
                .items_center()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.tip_muted)
                .font_features(nums())
                .child(div().font_weight(weight).text_color(num).child(fmt_count(tokens)))
                .child(" tokens · ")
                .child(div().font_weight(weight).text_color(num).child(fmt_money(cost)))
                .child(" · ")
                .child(fmt_share(share)),
        );
    tip = if right { tip.left(px(x)) } else { tip.right(px(scene.w - x)) };
    Some(tip.into_any_element())
}

struct FlowRow {
    node: usize,
    tokens: f32,
    cost: f32,
}

fn detail(sk: &Skin, state: &TokenFlowState, scene: &FlowScene, cx: &mut Context<Gallery>) -> Option<AnyElement> {
    let index = state.open?;
    let node = index as usize;
    let spec = &NODES[node];
    let card = scene.cards[node];
    let col = spec.col;
    let mut lists: Vec<(&str, Vec<FlowRow>)> = Vec::new();
    if col != 0 {
        lists.push(("From", flow_rows(state, node, true)));
    }
    if col != 2 {
        lists.push(("To", flow_rows(state, node, false)));
    }
    let shown = lists.iter().map(|(_, rows)| rows.len().min(3) + usize::from(rows.len() > 3)).sum::<usize>() as f32;
    let guess = 104. + if col == 1 { 44. } else { 0. } + lists.len() as f32 * 26. + shown * 26.;
    let top_min: f32 = if sk.clean { 6. } else { 26. };
    let center = card.y + card.h * 0.5;
    let top = top_min.max((scene.h - guess.min(scene.h - top_min - 4.) - 4.).min(center - 56.));
    let full_w = (scene.w - 16.).min(256.);
    let mid = ((scene.w - MODEL_W) / 2.).round();
    let x = if col == 0 {
        SIDE + 12.
    } else if col == 2 {
        scene.w - SIDE - 12. - full_w
    } else if mid + MODEL_W + 12. + full_w < scene.w {
        mid + MODEL_W + 12.
    } else {
        mid - 12. - full_w
    };
    let eased = pop(sk.clean, ((state.clock - state.opened_at) / 0.18).clamp(0., 1.));
    let width = full_w * (0.98 + 0.02 * eased);
    let left = x + (full_w - width) * 0.5;
    let tokens = node_value(node, &state.ntok);
    let cost = node_value(node, &state.nusd);
    let total = if state.unit_cost { side_max(&state.nusd) } else { side_max(&state.ntok) };
    let unit = if state.unit_cost { cost } else { tokens };
    let share = if total > 0. { (unit / total).min(1.) } else { 0. };
    let weight = if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD };
    let mut stats = vec![
        ("Tokens", fmt_count(tokens)),
        ("Cost", fmt_money(cost)),
        ("Share", fmt_share(share)),
    ];
    if col == 1 {
        stats.push(("$ / 1K", fmt_rate(spec.price)));
    }
    let cell_w = (width - 24. - 6.) / 2.;
    let mut stat_row = if sk.clean {
        div().w_full().flex().gap(px(8.)).py(px(8.)).shadow(vec![
            BoxShadow::new(px(0.), px(0.5), sk.picked).inset(),
            BoxShadow::new(px(0.), px(-0.5), sk.picked).inset(),
        ])
    } else {
        div().w_full().flex().flex_wrap().gap(px(6.))
    };
    for (label, value) in stats {
        let mut cell = div().flex().flex_col();
        cell = if sk.clean { cell.flex_1() } else { cell.w(px(cell_w)).p(px(6.)).px(px(8.)).rounded(px(8.)).bg(sk.track) };
        stat_row = stat_row.child(
            cell.child(div().text_size(px(10.)).line_height(px(16.)).font_weight(weight).text_color(sk.muted).whitespace_nowrap().child(label.to_uppercase()))
                .child(div().text_size(px(13.)).line_height(px(20.)).font_weight(weight).text_color(sk.ink).whitespace_nowrap().font_features(nums()).child(value)),
        );
    }
    let mut panel = div()
        .id("token-flow-detail")
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.token_flow.auto = false;
            cx.notify();
        }))
        .overflow_y_scroll()
        .absolute()
        .left(px(left))
        .top(px(top - 4. * (1. - eased)))
        .w(px(width))
        .max_h(px((scene.h - top_min - 4.).max(80.)))
        .flex()
        .flex_col()
        .gap(px(10.))
        .px(px(12.))
        .pb(px(10.))
        .pt(px(if sk.clean { 12. } else { 0. }))
        .rounded(px(12.))
        .bg(hue(0xffffffff))
        .shadow(open_shadow(sk.clean))
        .opacity(eased);
    let mut head = div().flex().items_center().gap(px(8.)).min_w_0().child(mark(spec.kind, false, false, 0., sk.ink_u)).child(
        div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(13.)).line_height(px(if sk.clean { 20. } else { 44. })).font_weight(weight).text_color(sk.strong).child(spec.label),
    );
    if !sk.clean {
        head = head.h(px(44.)).mx(px(-12.)).px(px(12.)).border_b_1().border_color(sk.line).bg(sk.track);
    }
    panel = panel.child(head).child(stat_row);
    for (title, rows) in lists {
        panel = panel.child(flow_list(sk, state, title, &rows));
    }
    Some(panel.into_any_element())
}

fn flow_rows(state: &TokenFlowState, node: usize, incoming: bool) -> Vec<FlowRow> {
    let mut rows = Vec::new();
    for (i, link) in LINK.iter().enumerate() {
        let hit = if incoming { link.to as usize == node } else { link.from as usize == node };
        if !hit {
            continue;
        }
        rows.push(FlowRow {
            node: if incoming { link.from as usize } else { link.to as usize },
            tokens: state.ntok[i],
            cost: state.nusd[i],
        });
    }
    rows.sort_by(|a, b| {
        let (left, right) = if state.unit_cost { (a.cost, b.cost) } else { (a.tokens, b.tokens) };
        right.total_cmp(&left)
    });
    rows
}

fn flow_list(sk: &Skin, state: &TokenFlowState, title: &str, rows: &[FlowRow]) -> AnyElement {
    let total: f32 = rows.iter().map(|row| if state.unit_cost { row.cost } else { row.tokens }).sum();
    let mut list = div().flex().flex_col().gap(px(2.)).child(
        div().text_size(px(10.)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(sk.muted).child(title.to_uppercase()),
    );
    for row in rows.iter().take(3) {
        let value = if state.unit_cost { row.cost } else { row.tokens };
        let share = if total > 0. { (value / total).min(1.) } else { 0. };
        let number = if state.unit_cost { fmt_money(row.cost) } else { fmt_count(row.tokens) };
        list = list.child(
            div()
                .h(px(24.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(mark(NODES[row.node].kind, true, false, 0., sk.ink_u))
                .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(24.)).text_color(sk.ink).child(NODES[row.node].label))
                .child(
                    div()
                        .w(px(44.))
                        .h(px(4.))
                        .flex_none()
                        .rounded(px(2.))
                        .overflow_hidden()
                        .bg(sk.track)
                        .child(div().h_full().w(relative(share.max(0.02))).rounded(px(2.)).bg(hue(tint(NODES[row.node].color, if sk.clean { 0.70 } else { 1. })))),
                )
                .child(div().min_w(px(42.)).flex_none().text_size(px(12.)).line_height(px(24.)).text_color(sk.muted).text_right().whitespace_nowrap().font_features(nums()).child(number)),
        );
    }
    if rows.len() > 3 {
        list = list.child(div().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child(format!("and {} more", rows.len() - 3)));
    }
    list.into_any_element()
}
