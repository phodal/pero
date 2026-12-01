//! Layout for the Tool Calls Network preview.

use std::cell::Cell;
use std::f32::consts::PI;
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::tool_calls_network::*;

pub(crate) fn render(
    state: &ToolCallsNetworkState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let all = project(state.clock);
    let counts = tally(&all);
    let shown = order(
        all.iter().copied().filter(|it| keep(it, state.filter, &state.query, state.brush)).collect(),
        state.sort,
        state.dir,
    );
    let (lane, lanes_n) = lanes(&all, &mut state.lanes.borrow_mut(), state.view_range.max(1.));
    let target = span_of(state.clock, state.brush, state.trailing());
    let focus = focus_of(&state.focus, cx);
    let strip = state.strip.clone();
    let mut card = div().id("tool-calls-network").track_focus(&focus).tab_index(-1).w(px(CARD)).flex().flex_col().overflow_hidden()
        .rounded(px(sk.card)).bg(hue(0xffffffff)).shadow(card_shadow(&sk)).font_family("Inter").font_features(nums()).text_size(px(13.))
        .line_height(px(20.)).text_color(hue(sk.text)).on_mouse_down(MouseButton::Left, cx.listener(|g, _: &MouseDownEvent, window, cx| {
            g.tool_calls_network.auto = false;
            g.tool_calls_network.typing = false;
            if let Some(handle) = g.tool_calls_network.focus.borrow().clone() {
                handle.focus(window, cx);
            }
        })).on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
            if g.tool_calls_network.drag.is_some() {
                g.tool_calls_network.drag_to(ev.position.x.as_f32());
                cx.notify();
            }
        })).on_mouse_up(MouseButton::Left, cx.listener(|g, ev: &MouseUpEvent, _, cx| {
            if g.tool_calls_network.drag.is_some() {
                g.tool_calls_network.end_drag(ev.position.x.as_f32());
                cx.notify();
            }
        })).on_mouse_up_out(MouseButton::Left, cx.listener(|g, ev: &MouseUpEvent, _, cx| {
            if g.tool_calls_network.drag.is_some() {
                g.tool_calls_network.end_drag(ev.position.x.as_f32());
                cx.notify();
            }
        })).on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            let mods = &ev.keystroke.modifiers;
            g.tool_calls_network.on_key(
                ev.keystroke.key.as_str(),
                ev.keystroke.key_char.as_deref(),
                mods.shift,
                mods.platform || mods.control || mods.alt,
            );
            cx.notify();
        })).child(toolbar(state, &counts, &sk, cx)).child(overview(state, &all, &lane, lanes_n, &target, strip, &sk, cx));
    card = card.child(body(state, &all, &shown, &target, &sk, cx)).child(footer(state, &all, &shown, &target, &sk));
    card.into_any_element()
}

fn toolbar(state: &ToolCallsNetworkState, counts: &[usize; 5], sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let labels = ["All", "LLM", "Tools", "Errors", "Retries"];
    let mut filters = div().flex().flex_shrink_0().items_center().gap(px(2.)).p(px(2.)).rounded(px(if sk.clean { 8. } else { 999. })).bg(hue(sk.track));
    for (i, label) in labels.iter().enumerate() {
        let on = state.filter == i as u8;
        filters = filters.child(
            div().id(format!("tcn-filter-{i}")).flex().items_center().gap(px(5.)).h(px(24.)).px(px(sk.seg_x)).rounded(px(sk.seg))
                .cursor_pointer().text_size(px(12.)).font_weight(if on { sk.head } else { FontWeight::MEDIUM })
                .text_color(hue(if on { sk.ink } else { sk.text })).bg(hue(if on { 0xffffffff } else { 0x00000000 }))
                .when(on, |el| el.shadow(raised(sk))).hover(|el| el.text_color(hue(sk.ink))).on_click(cx.listener(move |g, _, _, cx| {
                    g.tool_calls_network.auto = false;
                    g.tool_calls_network.typing = false;
                    g.tool_calls_network.filter = i as u8;
                    g.tool_calls_network.retarget();
                    cx.notify();
                })).child(div().h(px(24.)).line_height(px(24.)).child(*label))
                .child(div().h(px(24.)).line_height(px(24.)).font_weight(FontWeight::NORMAL).text_color(hue(sk.muted)).child(counts[i].to_string())),
        );
    }
    let focused = state.typing;
    let mut search = div().id("tcn-search").ml_auto().flex().items_center().gap(px(6.)).w(px(240.)).h(px(28.)).pl(px(sk.search_l))
        .pr(px(sk.search_r)).rounded(px(sk.search)).bg(hue(if focused { 0xffffffff } else { sk.track })).cursor(CursorStyle::IBeam)
        .when(focused, |el| el.shadow(vec![inset(0x0000002e, 1.)])).on_click(cx.listener(|g, _, window, cx| {
            g.tool_calls_network.auto = false;
            g.tool_calls_network.typing = true;
            if let Some(handle) = g.tool_calls_network.focus.borrow().clone() {
                handle.focus(window, cx);
            }
            cx.notify();
        })).child(glyph(Glyph::Search, sk.muted, 14.)).child(
            div().flex_1().min_w_0().h(px(28.)).line_height(px(28.)).text_size(px(13.)).overflow_hidden().text_ellipsis()
                .whitespace_nowrap().text_color(hue(if state.query.is_empty() { sk.muted } else { sk.ink }))
                .child(if state.query.is_empty() { "Filter calls".to_string() } else { state.query.clone() }),
        );
    if !state.query.is_empty() {
        search = search.child(
            div().id("tcn-clear").size(px(20.)).rounded(px(if sk.clean { 5. } else { 999. })).flex().items_center().justify_center()
                .cursor_pointer().on_click(cx.listener(|g, _, _, cx| {
                    g.tool_calls_network.auto = false;
                    g.tool_calls_network.query.clear();
                    g.tool_calls_network.retarget();
                    cx.notify();
                })).child(glyph(Glyph::Close, sk.muted, 12.)),
        );
    }
    div().flex().items_center().gap(px(8.)).px(px(12.)).py(px(10.)).child(filters).child(search).into_any_element()
}

fn overview(
    state: &ToolCallsNetworkState, all: &[Item], lane: &[u8], lanes_n: usize, target: &Span,
    strip_pos: Arc<Cell<(f32, f32)>>, sk: &Skin, cx: &mut Context<Gallery>,
) -> AnyElement {
    let range = state.view_range.max(1.);
    let steps = [1_000., 2_000., 5_000., 10_000., 15_000., 20_000., 30_000., 60_000., 120_000., 300_000.];
    let step = steps.into_iter().find(|s| range / s <= 8.).unwrap_or(range / 8.);
    let n = lanes_n as f32;
    let pitch = (28. / n).min(7.);
    let top0 = 19. + (28. - n * pitch) / 2.;
    let height = (pitch - 2.5).max(1.);
    let mut bins = div().absolute().inset_0().overflow_hidden().rounded(px(sk.strip));
    let mut at = step;
    while at < range - step * 0.35 && (at / step) < 12. {
        let x = at / range * STRIP;
        bins = bins.child(
            div().absolute().left(px(x)).top(px(0.)).h(px(52.)).w(px(0.5)).bg(hue(sk.line)).child(
                div().absolute().left(px(5.)).top(px(3.)).text_size(px(11.)).line_height(px(14.)).text_color(hue(sk.muted)).font_features(nums()).child(tick_label(at)),
            ),
        );
        at += step;
    }
    for it in all {
        let c = &CALLS[it.ix as usize];
        let color = if it.status == 3 { 0xd7240080 } else if c.kind == 0 { 0x5b5bd66b } else { 0x007bac5c };
        let x = it.first / range * STRIP;
        let w = ((it.end - it.first) / range * STRIP).max(2.);
        bins = bins.child(
            div().absolute().left(px(x)).top(px(top0 + lane[it.ix as usize] as f32 * pitch)).w(px(w)).h(px(height)).rounded(px(1.5))
                .bg(hue(color)).opacity(risen(state.born[it.ix as usize], state.motion, 360.)),
        );
    }
    if target.window {
        let x = state.view_from / range * STRIP;
        let w = state.view_span / range * STRIP;
        bins = bins.child(
            div().absolute().left(px(x)).top(px(0.)).w(px(w)).h(px(52.)).rounded(px(4.)).bg(hue(0x00000009)).shadow(vec![inset(0x00000024, 0.5)]),
        );
    }
    if target.live {
        bins = bins.child(div().absolute().left(px(state.clock / range * STRIP)).top(px(0.)).w(px(1.)).h(px(52.)).bg(hue(0x0060e273)));
    }
    if let Some((a, b)) = state.brush {
        let ax = a / range * STRIP;
        let bx = b / range * STRIP;
        bins = bins.child(div().absolute().left(px(0.)).top(px(0.)).w(px(ax.max(0.))).h(px(52.)).bg(hue(0xffffff9e)))
            .child(div().absolute().left(px(bx)).top(px(0.)).w(px((STRIP - bx).max(0.))).h(px(52.)).bg(hue(0xffffff9e))).child(
                div().absolute().left(px(ax)).top(px(0.)).w(px((bx - ax).max(2.))).h(px(52.)).rounded(px(4.))
                    .shadow(vec![inset(0x00000038, 1.)])
                    .child(div().absolute().left(px(-2.)).top(px(18.)).w(px(4.)).h(px(16.)).rounded(px(2.)).bg(hue(0xffffffff)).shadow(grip_shadow()).cursor(CursorStyle::ResizeLeftRight))
                    .child(div().absolute().right(px(-2.)).top(px(18.)).w(px(4.)).h(px(16.)).rounded(px(2.)).bg(hue(0xffffffff)).shadow(grip_shadow()).cursor(CursorStyle::ResizeLeftRight)),
            );
    }
    let strip = div().id("tcn-strip").relative().h(px(52.)).rounded(px(sk.strip)).bg(hue(0x00000008)).shadow(vec![inset(sk.line, 0.5)])
        .cursor(CursorStyle::Crosshair).overflow_hidden().on_mouse_down(MouseButton::Left, cx.listener(|g, ev: &MouseDownEvent, _, cx| {
            g.tool_calls_network.begin(ev.position.x.as_f32());
            cx.notify();
        })).child(
            canvas(move |bounds, _, _| strip_pos.set((bounds.origin.x.as_f32(), bounds.size.width.as_f32())), |_, _, _, _| {}).absolute()
                .inset_0(),
        ).child(bins);
    let mut wrap = div().relative().px(px(12.)).pb(px(10.)).child(strip);
    if let Some((a, b)) = state.brush {
        let fade = if state.brush_at < 0. { 1. } else { ease(((state.motion - state.brush_at) / 200.).clamp(0., 1.)) };
        wrap = wrap.child(
            div().id("tcn-chip").absolute().top(px(5.)).right(px(17.)).flex().items_center().gap(px(6.)).h(px(22.)).pl(px(8.)).pr(px(4.))
                .rounded(px(sk.chip)).bg(hue(0xffffffff)).shadow(raised(sk)).opacity(fade).text_size(px(12.)).line_height(px(22.))
                .text_color(hue(sk.text)).font_features(nums()).cursor_pointer().on_click(cx.listener(|g, _, _, cx| {
                    g.tool_calls_network.auto = false;
                    g.tool_calls_network.set_brush(None);
                    cx.notify();
                })).child(format!("{} \u{2013} {}", tick_label(a), tick_label(b))).child(
                    div().flex().items_center().gap(px(3.)).h(px(16.)).px(px(5.)).rounded(px(if sk.clean { 4. } else { 999. }))
                        .bg(hue(sk.track)).text_size(px(12.)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(hue(sk.ink))
                        .child("Clear").child(glyph(Glyph::Close, sk.ink, 11.)),
                ),
        );
    }
    wrap.into_any_element()
}

fn body(
    state: &ToolCallsNetworkState, all: &[Item], shown: &[Item], target: &Span, sk: &Skin, cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut head = div().flex().items_center().h(px(ROW)).pl(px(10.)).pr(px(12.)).gap(px(10.)).shadow(edge_rule(-0.5, sk.line));
    head = head.child(div().w(px(16.)).flex_shrink_0());
    head = head.child(sort_head("Name", 0, true, state, sk, cx));
    head = head.child(div().w(px(116.)).flex_shrink_0().h(px(ROW)).line_height(px(ROW)).text_size(px(12.)).font_weight(sk.head).text_color(hue(sk.muted)).child("Agent"));
    head = head.child(sort_head("Size", 1, false, state, sk, cx));
    head = head.child(sort_head("Time", 2, false, state, sk, cx));
    head = head.child(
        div().id("tcn-waterfall").w(px(WF)).flex_shrink_0().on_hover(cx.listener(|g, on: &bool, _, cx| {
                g.tool_calls_network.legend = *on;
                if !on { g.tool_calls_network.legend_ms = 0.; }
                cx.notify();
            })).child(sort_head("Waterfall", 3, false, state, sk, cx)),
    );
    let mut rows: Vec<AnyElement> = Vec::new();
    for (index, it) in shown.iter().enumerate() {
        rows.push(row_el(state, all, it, index, target, sk, cx));
    }
    let mut scroll = div().id("tcn-scroll").h(px(VIEW_H)).overflow_y_scroll().track_scroll(&state.scroll)
        .on_scroll(cx.listener(|g, ev: &ScrollEvent, _, cx| {
            let y = match ev.delta {
                ScrollDelta::Pixels(p) => p.y.as_f32(),
                ScrollDelta::Lines(p) => p.y * 18.,
            };
            if g.tool_calls_network.hold == 0 && y > 0.5 {
                g.tool_calls_network.follow = false;
            }
            cx.notify();
        }));
    if shown.is_empty() {
        scroll = scroll.child(empty(all.is_empty(), sk, cx));
    } else {
        scroll = scroll.child(div().flex().flex_col().children(rows));
    }
    let mut column = div().relative().shadow(edge_rule(0.5, sk.line)).child(head).child(scroll);
    let legend_o = ((state.legend_ms - 240.) / 160.).clamp(0., 1.);
    if state.legend && legend_o > 0. {
        column = column.child(legend(legend_o, sk));
    }
    if state.pending > 0 && state.open.is_none() && state.closing.is_none() {
        let fade = ease(((state.motion - state.pending_at) / 240.).clamp(0., 1.));
        column = column.child(
            div().id("tcn-new").absolute().bottom(px(10.)).left(px(410.)).flex().items_center().gap(px(5.)).h(px(26.)).pl(px(8.))
                .pr(px(10.)).rounded(px(13.)).bg(hue(0xffffffff)).shadow(pop(sk)).opacity(fade).text_size(px(12.)).line_height(px(26.))
                .font_weight(FontWeight::MEDIUM).text_color(hue(sk.ink)).cursor_pointer().on_click(cx.listener(|g, _, _, cx| {
                    g.tool_calls_network.auto = false;
                    g.tool_calls_network.follow = true;
                    g.tool_calls_network.pending = 0;
                    g.tool_calls_network.hold = 6;
                    g.tool_calls_network.scroll.scroll_to_bottom();
                    cx.notify();
                })).child(glyph(Glyph::ArrowDown, sk.ink, 12.)).child(format!("{} new", state.pending)),
        );
    }
    if let Some((ix, opacity, _)) = panel_slot(state) {
        if let Some(it) = all.iter().find(|it| it.ix == ix) {
            column = column.child(panel(state, it, opacity, sk, cx));
        }
    }
    column.into_any_element()
}

fn sort_head(label: &str, key: u8, flex: bool, state: &ToolCallsNetworkState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let on = state.sort == key;
    let hit = div().id(format!("tcn-sort-{key}")).flex().items_center().h(px(20.)).gap(px(3.)).px(px(5.)).mx(px(-5.))
        .rounded(px(if sk.clean { 5. } else { 999. })).text_size(px(12.)).line_height(px(20.)).font_weight(sk.head)
        .text_color(hue(if on { sk.ink } else { sk.muted })).cursor_pointer().hover(|el| el.bg(hue(sk.track)).text_color(hue(sk.ink)))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.tool_calls_network.sort_by(key);
            cx.notify();
        })).child(label.to_string())
        .child(div().opacity(if on { 0.7 } else { 0. }).child(glyph(if on && state.dir > 0 { Glyph::ChevUp } else { Glyph::ChevDown }, sk.ink, 10.)));
    let mut col = div().flex().items_center();
    col = if flex {
        col.flex_1().min_w_0().justify_start()
    } else if key == 3 {
        col.w(px(WF)).flex_shrink_0().justify_start()
    } else {
        col.w(px(if key == 1 { 64. } else { 52. })).flex_shrink_0().justify_end()
    };
    col.child(hit).into_any_element()
}

fn row_el(
    state: &ToolCallsNetworkState, all: &[Item], it: &Item, _index: usize, target: &Span, sk: &Skin, cx: &mut Context<Gallery>,
) -> AnyElement {
    let c = &CALLS[it.ix as usize];
    let open = state.open == Some(it.ix);
    let hot = state.hot == Some(it.ix);
    let bg = if open { sk.selected } else if hot { sk.hover } else { 0x00000000 };
    let enter = risen(state.born[it.ix as usize], state.motion, 380.);
    let grow = risen(state.born[it.ix as usize] + 60., state.motion, 520.);
    let ix = it.ix;
    let dot = if it.status == 3 { 0xe5371bff } else if it.retried { 0xf29100ff } else if it.status == 1 { 0x0060e2c7 } else { 0x00000033 };
    let mut name = div().flex_1().min_w_0().flex().items_center().gap(px(8.)).overflow_hidden().child(icon_box(brand(c.name), 18., 11., sk.icon, sk));
    let mut label = div().min_w_0().flex().items_baseline().gap(px(6.)).overflow_hidden().child(
        div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(hue(sk.ink)).child(c.name.to_string()),
    );
    if !c.detail.is_empty() {
        label = label.child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).text_color(hue(sk.muted)).child(c.detail.to_string()));
    }
    name = name.child(label);
    if it.status == 3 || it.retried {
        let (text, fg, wash) = if it.status == 3 {
            (c.code.to_string(), 0xd72400da, 0xf52b0018)
        } else {
            ("\u{00d7}2".to_string(), 0xb25e00ff, 0xff9c0029)
        };
        name = name.child(
            div().flex_shrink_0().h(px(16.)).px(px(sk.badge_x)).rounded(px(sk.badge)).flex().items_center().bg(hue(wash)).text_size(px(11.))
                .line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(hue(fg)).child(text),
        );
    }
    let busy = all.iter().any(|other| CALLS[other.ix as usize].agent == c.agent && other.busy);
    let size = if c.kind == 0 && it.tokens > 0 {
        Some(format!("{} tok", compact(it.tokens)))
    } else if it.bytes_on {
        Some(byte_label(c.bytes))
    } else {
        None
    };
    div().id(format!("tcn-row-{ix}")).flex().items_center().h(px(ROW)).pl(px(10.)).pr(px(12.)).gap(px(10.)).bg(hue(bg)).opacity(enter)
        .cursor_pointer().on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on { g.tool_calls_network.hot = Some(ix); }
            else if g.tool_calls_network.hot == Some(ix) { g.tool_calls_network.hot = None; }
            cx.notify();
        })).on_click(cx.listener(move |g, _, _, cx| {
            g.tool_calls_network.toggle(ix);
            cx.notify();
        })).child(div().w(px(16.)).flex_shrink_0().flex().items_center().justify_center().child(dot_el(it, dot, state.motion, sk.faint))).child(name)
        .child(
            div().w(px(116.)).flex_shrink_0().flex().items_center().gap(px(6.)).overflow_hidden()
                .child(pixel(c.agent, busy, state.motion, 16.))
                .child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.text)).child(AGENTS[c.agent as usize].to_string())),
        ).child(num_cell(size.as_deref().unwrap_or("\u{2013}"), size.is_none(), false, 64., sk))
        .child(num_cell(&dur_label(it.dur), false, it.status == 3, 52., sk)).child(track(state, it, c, grow, open || hot, target, sk))
        .into_any_element()
}

fn dot_el(it: &Item, color: u32, motion: f32, faint: u32) -> AnyElement {
    let mut dot = div().size(px(6.)).rounded(px(3.));
    if it.status == 0 {
        dot = dot.shadow(vec![inset(faint, 1.)]);
    } else {
        dot = dot.bg(hue(color)).opacity(if it.status == 1 { breathe(motion) } else { 1. });
    }
    dot.into_any_element()
}

fn num_cell(text: &str, faint: bool, failed: bool, width: f32, sk: &Skin) -> AnyElement {
    div().w(px(width)).flex_shrink_0().h(px(ROW)).flex().items_center().justify_end().text_size(px(12.)).line_height(px(16.))
        .font_features(nums()).whitespace_nowrap().text_color(hue(if failed { 0xd72400da } else if faint { sk.faint } else { sk.text }))
        .child(text.to_string()).into_any_element()
}

fn track(state: &ToolCallsNetworkState, it: &Item, c: &Call, grow: f32, thick: bool, target: &Span, sk: &Skin) -> AnyElement {
    let span = state.view_span.max(1.);
    let from = state.view_from;
    let (bg, edge, hatch) = if it.status == 3 {
        (0xf52b0018, 0xd7240057, 0xd7240057)
    } else if c.kind == 0 {
        (0x5b5bd61a, 0x5b5bd64d, 0x5b5bd633)
    } else {
        (0x007bac16, 0x007bac47, 0x007bac2e)
    };
    let mut cell = div().relative().w(px(WF)).flex_shrink_0().h(px(ROW)).overflow_hidden();
    if it.retried && c.retry > 0. {
        let x = (c.retry - from) / span * WF;
        let w = (320. / span * WF).max(3.);
        cell = cell.child(div().absolute().left(px(x)).top(px(8.)).w(px(w)).h(px(12.)).rounded(px(4.)).bg(hue(0xf52b0018)).shadow(vec![inset(0xd7240057, 0.5)]));
        let gap = it.start - (c.retry + 320.);
        if gap > 0. {
            cell = cell.child(dashed((c.retry + 320. - from) / span * WF, gap / span * WF, sk.faint));
        }
    }
    if it.q > 0. {
        cell = cell.child(div().absolute().left(px((it.start - from) / span * WF)).top(px(13.5)).w(px(it.q / span * WF)).h(px(1.)).bg(hue(sk.faint)));
    }
    if it.status != 0 && it.w + it.rest > 0. {
        let x = (it.start + it.q - from) / span * WF;
        let full = ((it.w + it.rest) / span * WF).max(3.);
        let bar_w = full * grow;
        let mut bar = div().absolute().left(px(x)).top(px(8.)).w(px(bar_w)).h(px(12.)).rounded(px(4.)).overflow_hidden().bg(hue(bg)).shadow(vec![inset(edge, if thick { 1. } else { 0.5 })]);
        if it.w > 0. {
            bar = bar.child(div().absolute().left(px(0.)).top(px(0.)).h(px(12.)).w(px(bar_w * it.w / (it.w + it.rest))).bg(slash(hatch)));
        }
        if it.status == 1 {
            let phase = (state.motion / 1500.).rem_euclid(1.);
            let sweep_x = -60. + (bar_w + 120.) * phase;
            let glow = 0.45 + 0.55 * (1. - ((state.motion / 1100.).rem_euclid(2.) * PI).cos()) * 0.5;
            let edge_c = hue(edge);
            bar = bar.child(div().absolute().left(px(sweep_x)).top(px(0.)).w(px(60.)).h(px(12.)).bg(hue(0xffffffb3)))
                .child(div().absolute().right(px(0.)).top(px(0.)).w(px(bar_w.min(24.))).h(px(12.)).opacity(glow)
                    .bg(linear_gradient(90., linear_color_stop(hue(edge & 0xffff_ff00), 0.), linear_color_stop(edge_c, 1.))));
        }
        cell = cell.child(bar);
    }
    if target.live {
        let x = (state.clock - from) / span * WF;
        if (0. ..WF).contains(&x) {
            cell = cell.child(div().absolute().left(px(x)).top(px(0.)).w(px(1.)).h(px(ROW)).bg(hue(0x0060e273)).opacity(0.55));
        }
    }
    cell.into_any_element()
}

fn dashed(x: f32, w: f32, color: u32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32() + bounds.size.height.as_f32() * 0.5;
            let mut path = PathBuilder::stroke(px(1.)).dash_array(&[px(2.), px(2.)]);
            path.move_to(point(px(ox + x), px(oy)));
            path.line_to(point(px(ox + x + w.max(0.)), px(oy)));
            if let Ok(path) = path.build() {
                window.paint_path(path, hue(color));
            }
        },
    ).absolute().inset_0().into_any_element()
}

fn empty(none: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut block = div().h(px(VIEW_H)).flex().flex_col().items_center().justify_center().gap(px(8.)).child(
        div().font_weight(sk.head).text_color(hue(sk.ink)).child(if none { "No calls yet" } else { "No calls match" }),
    );
    if none {
        block = block.child(div().mt(px(-6.)).text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.muted)).child("Calls show up here as the agents make them."));
    } else {
        block = block.child(
            div().id("tcn-clear-filters").h(px(28.)).px(px(if sk.clean { 10. } else { 14. })).rounded(px(if sk.clean { 6. } else { 999. }))
                .flex().items_center().bg(hue(sk.track)).text_size(px(13.)).line_height(px(28.)).font_weight(FontWeight::MEDIUM)
                .text_color(hue(sk.ink)).cursor_pointer().on_click(cx.listener(|g, _, _, cx| {
                    g.tool_calls_network.auto = false;
                    g.tool_calls_network.filter = 0;
                    g.tool_calls_network.query.clear();
                    g.tool_calls_network.set_brush(None);
                    cx.notify();
                })).child("Clear filters"),
        );
    }
    block.into_any_element()
}

fn legend(opacity: f32, sk: &Skin) -> AnyElement {
    let rows = [
        ("Queued", 0u8),
        ("Waiting / TTFT", 1),
        ("Streaming", 2),
        ("Tool exec", 3),
        ("Failed", 4),
    ];
    let mut box_ = div().absolute().top(px(26.)).right(px(12.)).flex().flex_col().gap(px(6.)).px(px(12.)).py(px(10.)).rounded(px(sk.legend)).bg(hue(0xffffffff)).shadow(pop(sk)).opacity(opacity);
    for (label, kind) in rows {
        box_ = box_.child(
            div().flex().items_center().gap(px(8.)).child(swatch(kind, sk.faint)).child(div().text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.text)).child(label)),
        );
    }
    box_.into_any_element()
}

fn swatch(kind: u8, faint: u32) -> AnyElement {
    if kind == 0 {
        return div().w(px(22.)).h(px(1.)).bg(hue(faint)).into_any_element();
    }
    let (bg, edge, hatch) = match kind {
        1 => (0x5b5bd61a, 0x5b5bd64d, true),
        2 => (0x5b5bd61a, 0x5b5bd64d, false),
        3 => (0x007bac16, 0x007bac47, false),
        _ => (0xf52b0018, 0xd7240057, false),
    };
    let mut el = div().w(px(22.)).h(px(10.)).rounded(px(3.)).bg(hue(bg)).shadow(vec![inset(edge, 0.5)]);
    if hatch {
        el = el.child(div().absolute().inset_0().bg(slash(0x5b5bd633)));
    }
    el.into_any_element()
}

fn panel_slot(state: &ToolCallsNetworkState) -> Option<(u16, f32, bool)> {
    if let Some(ix) = state.open {
        return Some((ix, risen(state.open_at, state.motion, 260.), false));
    }
    if let Some((ix, at)) = state.closing {
        let age = state.motion - at;
        if age < 170. {
            return Some((ix, (1. - age / 170.).max(0.), true));
        }
    }
    None
}

fn panel_name(c: &Call, sk: &Skin) -> AnyElement {
    let mut row = div().flex().items_center().overflow_hidden().line_height(px(18.)).font_weight(sk.head).text_color(hue(sk.ink)).whitespace_nowrap()
        .child(div().flex_shrink_0().child(c.name.to_string()));
    if !c.detail.is_empty() {
        row = row.child(
            div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().font_weight(FontWeight::NORMAL).text_color(hue(sk.muted)).child(format!(" {}", c.detail)),
        );
    }
    row.into_any_element()
}

fn panel(state: &ToolCallsNetworkState, it: &Item, opacity: f32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let c = &CALLS[it.ix as usize];
    let tabs = ["Request", "Response", "Timing", "Retries"];
    let status = ["Queued", "Running", "Done", "Failed"][it.status as usize];
    let (pill_bg, pill_fg) = match it.status {
        0 => (sk.fill, sk.text),
        1 => (0x008ff519, 0x006dcbf2),
        3 => (0xf52b0018, 0xd72400da),
        _ => (0x00a43319, 0x007d2ee0),
    };
    let meta = format!(
        "{} \u{00b7} {}{} \u{00b7} {}",
        if c.kind == 0 { "LLM call" } else { "Tool call" },
        AGENTS[c.agent as usize],
        if it.busy { String::new() } else { format!(" \u{00b7} {}", c.code) },
        dur_label(it.dur),
    );
    let mut tab_row = div().flex().flex_shrink_0().gap(px(2.)).p(px(2.)).ml(px(14.)).mt(px(2.)).mb(px(10.)).rounded(px(if sk.clean { 8. } else { 999. })).bg(hue(sk.track));
    for (i, label) in tabs.iter().enumerate() {
        let on = state.tab == i as u8;
        let mut tab = div().id(format!("tcn-tab-{i}")).flex().items_center().gap(px(5.)).h(px(24.)).px(px(sk.seg_x)).rounded(px(sk.seg))
            .cursor_pointer().text_size(px(12.)).line_height(px(24.)).font_weight(if on { sk.head } else { FontWeight::MEDIUM })
            .text_color(hue(if on { sk.ink } else { sk.text })).bg(hue(if on { 0xffffffff } else { 0x00000000 }))
            .when(on, |el| el.shadow(raised(sk))).on_click(cx.listener(move |g, _, _, cx| {
                g.tool_calls_network.auto = false;
                g.tool_calls_network.tab = i as u8;
                cx.notify();
            })).child(*label);
        if i == 3 && it.retried {
            tab = tab.child(div().text_color(hue(sk.muted)).font_weight(FontWeight::NORMAL).child("1"));
        }
        tab_row = tab_row.child(tab);
    }
    let copied = state.motion - state.copied_at < 1400.;
    div().absolute().top(px(0.)).right(px(0.)).w(px(440.)).h(px(ROW + VIEW_H)).flex().flex_col().bg(hue(0xffffffff)).shadow(panel_shadow())
        .opacity(opacity).child(
            div().flex().items_center().gap(px(10.)).pt(px(10.)).pb(px(8.)).pl(px(14.)).pr(px(8.))
                .child(icon_box(brand(c.name), 26., 14., sk.icon_lg, sk)).child(
                    div().flex_1().min_w_0().flex().flex_col()
                        .child(panel_name(c, sk))
                        .child(div().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.muted)).font_features(nums()).child(meta)),
                ).child(
                    div().flex_shrink_0().h(px(20.)).px(px(7.)).rounded(px(sk.pill)).flex().items_center().bg(hue(pill_bg)).text_size(px(12.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM).text_color(hue(pill_fg)).child(status),
                ).child(
                    div().id("tcn-close").size(px(28.)).rounded(px(6.)).flex().items_center().justify_center().cursor_pointer()
                        .on_click(cx.listener(|g, _, _, cx| {
                            g.tool_calls_network.auto = false;
                            if let Some(ix) = g.tool_calls_network.open.take() {
                                g.tool_calls_network.closing = Some((ix, g.tool_calls_network.motion));
                            }
                            cx.notify();
                        })).child(glyph(Glyph::Close, sk.muted, 14.)),
                ),
        ).child(tab_row).child(panel_body(state, it, c, copied, sk, cx)).into_any_element()
}

fn panel_body(state: &ToolCallsNetworkState, it: &Item, c: &Call, copied: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let body = match state.tab {
        0 => code_block(&request_of(c), "Request", false, copied, sk, cx),
        1 => response_tab(it, c, copied, sk, cx),
        2 => timing_tab(state, it, c, sk),
        _ => retries_tab(it, c, sk),
    };
    div().id("tcn-panel-body").flex_1().min_h_0().px(px(14.)).pb(px(14.)).overflow_y_scroll().child(body).into_any_element()
}

fn response_tab(it: &Item, c: &Call, copied: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    if it.status == 3 {
        let mut col = div().flex().flex_col();
        if !c.error.is_empty() {
            col = col.child(div().mb(px(8.)).px(px(10.)).py(px(8.)).rounded(px(sk.code)).bg(hue(0xf52b0018)).text_size(px(12.)).line_height(px(16.)).text_color(hue(0xd72400da)).whitespace_normal().child(c.error.to_string()));
        }
        let text = if c.res.is_empty() && c.body.is_empty() { String::new() } else { response_of(c) };
        if text.is_empty() && c.error.is_empty() {
            col = col.child(note("The call failed without a response.", sk));
        } else if !text.is_empty() {
            col = col.child(code_block(&text, "Response", true, copied, sk, cx));
        }
        return col.into_any_element();
    }
    if it.busy {
        return note("Waiting for the response\u{2026}", sk);
    }
    let text = response_of(c);
    if text.is_empty() { note("No response body.", sk) } else { code_block(&text, "Response", false, copied, sk, cx) }
}

fn note(text: &str, sk: &Skin) -> AnyElement {
    div().py(px(18.)).w_full().text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.muted)).text_center().child(text.to_string()).into_any_element()
}

fn code_block(text: &str, label: &str, bad: bool, copied: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let owned = text.to_string();
    let label = label.to_string();
    div().relative().child(
            div().w_full().pt(px(10.)).pb(px(10.)).pl(px(12.)).pr(px(40.)).rounded(px(sk.code)).bg(hue(if bad { 0xf52b0018 } else { 0x00000008 }))
                .shadow(vec![inset(if bad { 0xd7240057 } else { sk.line }, 0.5)]).font_family("Menlo").text_size(px(12.))
                .line_height(px(18.)).text_color(hue(if bad { 0xd72400da } else { sk.ink })).whitespace_normal().child(owned.clone()),
        ).child(
            div().id(format!("tcn-copy-{label}")).absolute().top(px(6.)).right(px(6.)).size(px(26.))
                .rounded(px(6.)).flex().items_center().justify_center().cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.tool_calls_network.auto = false;
                    g.tool_calls_network.copied_at = g.tool_calls_network.motion;
                    cx.write_to_clipboard(ClipboardItem::new_string(owned.clone()));
                    cx.notify();
                })).child(glyph(if copied { Glyph::Check } else { Glyph::Copy }, sk.muted, 13.)),
        ).into_any_element()
}

fn timing_tab(state: &ToolCallsNetworkState, it: &Item, c: &Call, sk: &Skin) -> AnyElement {
    let phases = if c.kind == 0 {
        vec![("Queued", it.q, it.start, true, false), ("Waiting (TTFT)", it.w, it.start + it.q, false, true), ("Streaming", it.rest, it.start + it.q + it.w, false, false)]
    } else {
        vec![("Queued", it.q, it.start, true, false), ("Tool exec", it.rest, it.start + it.q, false, false)]
    };
    let dur = it.dur.max(1.);
    let grow = risen(state.open_at, state.motion, 480.);
    let mut col = div().flex().flex_col().gap(px(2.)).child(
        div().mb(px(6.)).text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.muted)).font_features(nums()).child(format!("Started at +{} into the run", dur_label(it.start))),
    );
    for (label, ms, at, queued, hatch) in phases {
        col = col.child(phase_row(label, ms, at, it.start, dur, grow, queued, hatch, it, c, false, sk));
    }
    let note = if c.kind == 0 && it.tokens > 0 {
        let tout = it.tokens.saturating_sub(c.tin.min(it.tokens));
        let tin = it.tokens - tout;
        let mut text = format!("{} in \u{00b7} {} out", compact(tin), compact(tout));
        if it.rest > 300. && tout > 0 {
            let rate = (tout as f32 / (it.rest / 1000.)).round() as u32;
            text.push_str(&format!(" \u{00b7} {} tok/s", compact(rate)));
        }
        text
    } else if c.kind == 1 && it.bytes_on {
        byte_label(c.bytes)
    } else {
        String::new()
    };
    col.child(
        div().flex().items_center().h(px(33.)).shadow(edge_rule(0.5, sk.line)).mt(px(4.)).pt(px(4.))
            .child(div().w(px(112.)).text_size(px(12.)).line_height(px(16.)).font_weight(sk.head).text_color(hue(sk.ink)).child("Total"))
            .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).text_color(hue(sk.muted)).font_features(nums()).child(note))
            .child(div().w(px(56.)).text_size(px(12.)).line_height(px(16.)).font_weight(sk.head).text_color(hue(sk.ink)).text_right().font_features(nums()).child(dur_label(it.dur))),
    ).into_any_element()
}

fn phase_row(
    label: &str, ms: f32, at: f32, start: f32, dur: f32, grow: f32, queued: bool, hatch: bool, it: &Item, c: &Call, _total: bool, sk: &Skin,
) -> AnyElement {
    let failed = it.status == 3;
    let (bg, edge) = if failed { (0xf52b0018, 0xd7240057) } else if c.kind == 0 { (0x5b5bd61a, 0x5b5bd64d) } else { (0x007bac16, 0x007bac47) };
    let hatch_c = if failed { 0xd7240057 } else if c.kind == 0 { 0x5b5bd633 } else { 0x007bac2e };
    let track_w = 224.;
    let left = ((at - start) / dur).clamp(0., 1.) * track_w;
    let width = ((ms / dur).clamp(0., 1.) * track_w).max(if queued { 0. } else { 2. }) * grow;
    let mut bar = div().absolute().left(px(left)).w(px(width));
    if queued {
        bar = bar.top(px(5.5)).h(px(1.)).bg(hue(sk.faint));
    } else {
        bar = bar.top(px(0.)).h(px(12.)).rounded(px(4.)).bg(hue(bg)).shadow(vec![inset(edge, 0.5)]);
        if hatch {
            bar = bar.child(div().absolute().inset_0().bg(slash(hatch_c)));
        }
    }
    div().flex().items_center().gap(px(10.)).h(px(28.))
        .child(div().w(px(112.)).text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.text)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(label.to_string()))
        .child(div().relative().w(px(track_w)).h(px(12.)).child(bar))
        .child(div().w(px(56.)).text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.ink)).text_right().font_features(nums()).child(dur_label(ms)))
        .into_any_element()
}

fn retries_tab(it: &Item, c: &Call, sk: &Skin) -> AnyElement {
    if !it.retried {
        return note("No retries – it went through on the first try.", sk);
    }
    let attempts = [
        (c.retry, 320., "429", c.error, false),
        (it.start, it.dur, if it.busy { "\u{2026}" } else { c.code }, if it.status == 3 { c.error } else { "" }, true),
    ];
    let mut list = div().flex().flex_col().gap(px(10.));
    for (i, (start, dur, code, error, last)) in attempts.iter().enumerate() {
        let failed = !last || it.status == 3;
        let (wash, fg) = if !failed { (0x00a43319, 0x007d2ee0) } else if *last { (0xf52b0018, 0xd72400da) } else { (0xff9c0029, 0xb25e00ff) };
        let what = if !error.is_empty() {
            (*error).to_string()
        } else if *last && it.busy {
            "In flight".to_string()
        } else if *last && it.status == 3 {
            "Failed".to_string()
        } else if *last {
            "Went through".to_string()
        } else {
            "Failed".to_string()
        };
        let next = if i + 1 < attempts.len() { attempts[i + 1].0 } else { start + dur };
        let gap = next - (start + dur);
        let mut when = format!("+{} \u{00b7} took {}", dur_label(*start), dur_label(*dur));
        if gap > 0. {
            when.push_str(&format!(" \u{00b7} waited {}", dur_label(gap)));
        }
        list = list.child(
            div().flex().gap(px(10.))
                .child(div().size(px(20.)).rounded(px(10.)).flex().items_center().justify_center().bg(hue(sk.track)).text_size(px(11.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM).text_color(hue(sk.text)).child(format!("{}", i + 1)))
                .child(
                    div().flex().flex_col().gap(px(2.)).min_w_0().child(
                            div().flex().items_center().gap(px(8.)).min_h(px(20.))
                                .child(div().h(px(16.)).px(px(sk.badge_x)).rounded(px(sk.badge)).flex().items_center().bg(hue(wash)).text_size(px(11.)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(hue(fg)).child(*code))
                                .child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(hue(sk.ink)).child(what)),
                        ).child(div().text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.muted)).font_features(nums()).child(when)),
                ),
        );
    }
    list.into_any_element()
}

fn footer(state: &ToolCallsNetworkState, all: &[Item], shown: &[Item], target: &Span, sk: &Skin) -> AnyElement {
    let filtered = shown.len() != all.len();
    let source = if filtered { shown } else { all };
    let failed = source.iter().filter(|it| it.status == 3).count();
    let tokens: u32 = source.iter().map(|it| it.tokens).sum();
    let calls = if filtered { format!("{}/{}", shown.len(), all.len()) } else { all.len().to_string() };
    let unit = if all.len() == 1 { "call" } else { "calls" };
    let elapsed = if target.live { state.clock } else { all.iter().map(|it| it.end).fold(0., f32::max) };
    let mut summary = div().flex().flex_1().flex_wrap().items_center().gap_x(px(13.)).gap_y(px(4.)).text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.muted)).font_features(nums());
    summary = summary.child(stat(Glyph::Swap, &format!("{calls} {unit}"), sk.muted, sk))
        .child(stat(Glyph::Fail, &format!("{failed} failed"), if failed > 0 { 0xe5371bff } else { sk.muted }, sk))
        .child(stat(Glyph::Db, &format!("{} tokens", compact(tokens)), sk.muted, sk))
        .child(stat(Glyph::Clock, &dur_label(elapsed), sk.muted, sk));
    let mut foot = div().flex().items_center().gap(px(10.)).min_h(px(40.)).pl(px(14.)).pr(px(12.)).py(px(8.)).shadow(edge_rule(0.5, sk.line)).child(summary);
    if target.live {
        foot = foot.child(
            div().ml_auto().h(px(20.)).px(px(7.)).rounded(px(sk.pill)).flex().items_center().gap(px(5.)).bg(hue(0x008ff519)).text_size(px(12.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM).text_color(hue(0x006dcbf2))
                .child(div().size(px(6.)).rounded(px(3.)).bg(hue(0x006dcbf2)).opacity(breathe(state.motion))).child("Live"),
        );
    }
    foot.into_any_element()
}

fn stat(kind: Glyph, text: &str, icon: u32, sk: &Skin) -> AnyElement {
    div().flex().items_center().gap(px(5.)).whitespace_nowrap().child(glyph(kind, icon, 14.)).child(div().text_color(hue(sk.muted)).child(text.to_string())).into_any_element()
}

fn icon_box(kind: u8, size: f32, glyph_size: f32, radius: f32, sk: &Skin) -> AnyElement {
    let glyph_kind = match kind {
        0 => Glyph::Claude,
        1 => Glyph::OpenAi,
        2 => Glyph::Gemini,
        3 => Glyph::GitHub,
        4 => Glyph::Notion,
        5 => Glyph::Slack,
        6 => Glyph::Linear,
        7 => Glyph::Shell,
        _ => Glyph::Browser,
    };
    div().size(px(size)).flex_shrink_0().rounded(px(radius)).bg(hue(0xffffffff)).shadow(raised(sk)).flex().items_center().justify_center()
        .child(glyph(glyph_kind, sk.ink, glyph_size)).into_any_element()
}

fn pixel(agent: u8, busy: bool, motion: f32, size: f32) -> AnyElement {
    let bits = MARKS[agent as usize];
    let cell = size * 3. / 16.;
    let gap = size * 1.5 / 16.;
    let origin = (size - (3. * cell + 2. * gap)) / 2.;
    let mut grid = div().relative().size(px(size)).flex_shrink_0();
    for i in 0..9 {
        if !bits[i] && !busy {
            continue;
        }
        let x = origin + (i % 3) as f32 * (cell + gap);
        let y = origin + (i / 3) as f32 * (cell + gap);
        let opacity = if busy {
            let local = ((motion - PIXEL[i]) / 1200.).rem_euclid(1.);
            1. - 0.8 * (local * PI).sin()
        } else {
            1.
        };
        grid = grid.child(div().absolute().left(px(x)).top(px(y)).size(px(cell)).rounded(px(0.75)).bg(hue(AGENT_INK[agent as usize])).opacity(opacity));
    }
    grid.into_any_element()
}

#[derive(Clone, Copy)]
enum Glyph {
    Claude, OpenAi, Gemini, GitHub, Notion, Slack, Linear, Shell, Browser, Search, Close, ChevDown, ChevUp, ArrowDown, Copy, Check, Swap, Fail, Db, Clock,
}

fn glyph(kind: Glyph, color: u32, size: f32) -> AnyElement {
    canvas(|_, _, _| {}, move |bounds, _, window, _| paint_glyph(kind, hue(color), bounds, window)).w(px(size)).h(px(size)).into_any_element()
}

fn paint_glyph(kind: Glyph, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut pen = stroke(1.8 * s);
    match kind {
        Glyph::Search => { ring(&mut pen, 11., 11., 9., &at); pen.move_to(at(17.5, 17.5)); pen.line_to(at(22., 22.)); paint(pen, color, window); }
        Glyph::Close => { pen.move_to(at(19., 5.)); pen.line_to(at(5., 19.)); pen.move_to(at(5., 5.)); pen.line_to(at(19., 19.)); paint(pen, color, window); }
        Glyph::ChevDown => { chevron(&mut pen, 2.4 * s, false, &at); paint(pen, color, window); }
        Glyph::ChevUp => { chevron(&mut pen, 2.4 * s, true, &at); paint(pen, color, window); }
        Glyph::ArrowDown => { arrow_down(&mut pen, 2. * s, &at); paint(pen, color, window); }
        Glyph::Copy => { copy_icon(&mut pen, &at); paint(pen, color, window); }
        Glyph::Check => { pen = stroke(2. * s); pen.move_to(at(5., 14.)); pen.line_to(at(8.5, 17.5)); pen.line_to(at(19., 6.5)); paint(pen, color, window); }
        Glyph::Swap => { swap_icon(&mut pen, &at); paint(pen, color, window); }
        Glyph::Fail => {
            ring(&mut pen, 12., 12., 9.25, &at);
            pen.move_to(at(14.5, 9.5)); pen.line_to(at(9.5, 14.5)); pen.move_to(at(9.5, 9.5)); pen.line_to(at(14.5, 14.5));
            paint(pen, color, window);
        }
        Glyph::Db => { db_icon(&mut pen, &at); paint(pen, color, window); }
        Glyph::Clock => { ring(&mut pen, 12., 12., 9.25, &at); pen.move_to(at(12., 8.)); pen.line_to(at(12., 12.)); pen.line_to(at(14.5, 14.5)); paint(pen, color, window); }
        Glyph::Claude => {
            pen = stroke(2.2 * s);
            for (x, y) in [(12., 3.), (19., 6.), (21., 12.), (19., 18.), (12., 21.), (5., 18.), (3., 12.), (5., 6.)] {
                pen.move_to(at(12., 12.)); pen.line_to(at(x, y));
            }
            paint(pen, hue(0xd97757ff), window);
        }
        Glyph::OpenAi => { ring(&mut pen, 12., 12., 8., &at); ring(&mut pen, 12., 12., 3.2, &at); paint(pen, color, window); }
        Glyph::Gemini => {
            let mut fill = PathBuilder::fill();
            fill.move_to(at(12., 2.));
            for (x, y) in [(14.2, 9.8), (22., 12.), (14.2, 14.2), (12., 22.), (9.8, 14.2), (2., 12.), (9.8, 9.8)] { fill.line_to(at(x, y)); }
            fill.close();
            paint(fill, hue(0x1c69ffff), window);
        }
        Glyph::GitHub => { let mut fill = PathBuilder::fill(); ring(&mut fill, 12., 12., 9., &at); paint(fill, color, window); }
        Glyph::Notion => {
            pen.move_to(at(7., 4.)); pen.line_to(at(7., 20.)); pen.move_to(at(7., 4.)); pen.line_to(at(17., 20.)); pen.move_to(at(17., 4.)); pen.line_to(at(17., 20.));
            paint(pen, color, window);
        }
        Glyph::Slack => {
            for (x0, y0, x1, y1, paint_c) in [(4., 9., 12., 9., 0x36c5f0ff), (15., 4., 15., 12., 0x2eb67dff), (9., 12., 9., 20., 0xe01e5aff), (12., 15., 20., 15., 0xecb22eff)] {
                let mut bar = stroke(3.2 * s);
                bar.move_to(at(x0, y0)); bar.line_to(at(x1, y1));
                paint(bar, hue(paint_c), window);
            }
        }
        Glyph::Linear => { ring(&mut pen, 12., 12., 8., &at); pen.move_to(at(7., 14.)); pen.line_to(at(17., 8.)); paint(pen, hue(0x5e6ad2ff), window); }
        Glyph::Shell => {
            let mut fill = PathBuilder::fill();
            rounded_box(&mut fill, 2.5, 4., 21.5, 20., 3.5, &at);
            paint(fill, hue(0x3a3a3cff), window);
            let mut prompt = stroke(1.8 * s);
            prompt.move_to(at(7., 9.5)); prompt.line_to(at(10., 12.)); prompt.line_to(at(7., 14.5));
            prompt.move_to(at(12.5, 15.)); prompt.line_to(at(17., 15.));
            paint(prompt, hue(0xffffffff), window);
        }
        Glyph::Browser => { browser_icon(&mut pen, &at); paint(pen, hue(0x0a84ffff), window); }
    }
}

fn chevron(pen: &mut PathBuilder, width: f32, up: bool, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    *pen = stroke(width);
    let (a, b, c, d) = if up { (6., 15., 18., 9.) } else { (18., 9., 6., 15.) };
    let (c1x, c2x) = if up { (10.4189, 13.5812) } else { (13.5811, 10.4188) };
    pen.move_to(at(a, b));
    pen.cubic_bezier_to(at(12., d), at(a, b), at(c1x, d));
    pen.cubic_bezier_to(at(c, b), at(c2x, d), at(c, b));
}

fn arrow_down(pen: &mut PathBuilder, width: f32, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    *pen = stroke(width);
    pen.move_to(at(12., 4.)); pen.line_to(at(12., 20.));
    pen.move_to(at(17., 15.));
    pen.cubic_bezier_to(at(12., 20.), at(17., 15.), at(13.3176, 20.));
    pen.cubic_bezier_to(at(7., 15.), at(10.6824, 20.), at(7., 15.));
}

fn copy_icon(pen: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    pen.move_to(at(9., 15.));
    pen.cubic_bezier_to(at(9.87868, 9.87868), at(9., 12.1716), at(9., 10.7574));
    pen.cubic_bezier_to(at(15., 9.), at(10.7574, 9.), at(12.1716, 9.));
    pen.line_to(at(16., 9.));
    pen.cubic_bezier_to(at(21.1213, 9.87868), at(18.8284, 9.), at(20.2426, 9.));
    pen.cubic_bezier_to(at(22., 15.), at(22., 10.7574), at(22., 12.1716));
    pen.line_to(at(22., 16.));
    pen.cubic_bezier_to(at(21.1213, 21.1213), at(22., 18.8284), at(22., 20.2426));
    pen.cubic_bezier_to(at(16., 22.), at(20.2426, 22.), at(18.8284, 22.));
    pen.line_to(at(15., 22.));
    pen.cubic_bezier_to(at(9.87868, 21.1213), at(12.1716, 22.), at(10.7574, 22.));
    pen.cubic_bezier_to(at(9., 16.), at(9., 20.2426), at(9., 18.8284));
    pen.close();
    pen.move_to(at(16.9999, 9.));
    pen.cubic_bezier_to(at(16.092, 3.46243), at(16.9975, 6.04291), at(16.9528, 4.51121));
    pen.cubic_bezier_to(at(15.5376, 2.90796), at(15.9258, 3.25989), at(15.7401, 3.07418));
    pen.cubic_bezier_to(at(9.5, 2.), at(14.4312, 2.), at(12.7875, 2.));
    pen.cubic_bezier_to(at(3.46243, 2.90796), at(6.21252, 2.), at(4.56878, 2.));
    pen.cubic_bezier_to(at(2.90796, 3.46243), at(3.25989, 3.07417), at(3.07418, 3.25989));
    pen.cubic_bezier_to(at(2., 9.5), at(2., 4.56878), at(2., 6.21252));
    pen.cubic_bezier_to(at(2.90796, 15.5376), at(2., 12.7875), at(2., 14.4312));
    pen.cubic_bezier_to(at(3.46243, 16.092), at(3.07417, 15.7401), at(3.25989, 15.9258));
    pen.cubic_bezier_to(at(9., 16.9999), at(4.51121, 16.9528), at(6.04291, 16.9975));
}

fn swap_icon(pen: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    pen.move_to(at(19., 9.)); pen.line_to(at(6.65856, 9.));
    pen.cubic_bezier_to(at(5.02472, 8.69134), at(5.65277, 9.), at(5.14987, 9.));
    pen.cubic_bezier_to(at(5.96637, 7.29289), at(4.89957, 8.38268), at(5.25517, 8.01942));
    pen.line_to(at(8.21091, 5.));
    pen.move_to(at(5., 15.)); pen.line_to(at(17.3414, 15.));
    pen.cubic_bezier_to(at(18.9753, 15.3087), at(18.3472, 15.), at(18.8501, 15.));
    pen.cubic_bezier_to(at(18.0336, 16.7071), at(19.1004, 15.6173), at(18.7448, 15.9806));
    pen.line_to(at(15.7891, 19.));
}

fn db_icon(pen: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    oval(pen, 12., 6.5, 7.5, 3., at);
    pen.move_to(at(4.5, 6.5)); pen.line_to(at(4.5, 12.));
    pen.cubic_bezier_to(at(12., 15.), at(4.5, 13.66), at(7.86, 15.));
    pen.cubic_bezier_to(at(19.5, 12.), at(16.14, 15.), at(19.5, 13.66));
    pen.line_to(at(19.5, 6.5));
    pen.move_to(at(4.5, 12.)); pen.line_to(at(4.5, 17.5));
    pen.cubic_bezier_to(at(12., 20.5), at(4.5, 19.16), at(7.86, 20.5));
    pen.cubic_bezier_to(at(19.5, 17.5), at(16.14, 20.5), at(19.5, 19.16));
    pen.line_to(at(19.5, 12.));
}

fn browser_icon(pen: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    ring(pen, 12., 12., 9., at);
    pen.move_to(at(3.5, 12.)); pen.line_to(at(20.5, 12.));
    pen.move_to(at(12., 3.));
    pen.cubic_bezier_to(at(8.5, 12.), at(9.6, 5.6), at(8.5, 8.6));
    pen.cubic_bezier_to(at(12., 21.), at(8.5, 15.4), at(9.6, 18.4));
    pen.cubic_bezier_to(at(15.5, 12.), at(14.4, 18.4), at(15.5, 15.4));
    pen.cubic_bezier_to(at(12., 3.), at(15.5, 8.6), at(14.4, 5.6));
    pen.close();
}

fn slash(color: u32) -> Background {
    // The slash shader shortens spacing by sin(45°). Scale so the band matches CSS px.
    let s = std::f32::consts::SQRT_2;
    pattern_slash(hue(color), 1.5 * s, 2.5 * s)
}

fn edge_rule(y: f32, color: u32) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(y), hue(color)).inset()]
}

fn rounded_box(path: &mut PathBuilder, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let k = r * 0.552_284_8;
    path.move_to(at(x0 + r, y0));
    path.line_to(at(x1 - r, y0));
    path.cubic_bezier_to(at(x1, y0 + r), at(x1 - r + k, y0), at(x1, y0 + r - k));
    path.line_to(at(x1, y1 - r));
    path.cubic_bezier_to(at(x1 - r, y1), at(x1, y1 - r + k), at(x1 - r + k, y1));
    path.line_to(at(x0 + r, y1));
    path.cubic_bezier_to(at(x0, y1 - r), at(x0 + r - k, y1), at(x0, y1 - r + k));
    path.line_to(at(x0, y0 + r));
    path.cubic_bezier_to(at(x0 + r, y0), at(x0, y0 + r - k), at(x0 + r - k, y0));
    path.close();
}

fn oval(path: &mut PathBuilder, cx: f32, cy: f32, rx: f32, ry: f32, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let kx = rx * 0.552_284_8;
    let ky = ry * 0.552_284_8;
    path.move_to(at(cx + rx, cy));
    path.cubic_bezier_to(at(cx, cy + ry), at(cx + rx, cy + ky), at(cx + kx, cy + ry));
    path.cubic_bezier_to(at(cx - rx, cy), at(cx - kx, cy + ry), at(cx - rx, cy + ky));
    path.cubic_bezier_to(at(cx, cy - ry), at(cx - rx, cy - ky), at(cx - kx, cy - ry));
    path.cubic_bezier_to(at(cx + rx, cy), at(cx + kx, cy - ry), at(cx + rx, cy - ky));
    path.close();
}

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn ring(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

