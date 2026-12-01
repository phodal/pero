use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::gallery::Gallery;
use crate::look::Look;
use super::draw::{card_shadow, icon, knob_shadow, Mark};
use super::{ease_std, hue, linear, nums, skin, MemoryPanelState, Skin, NOTE};

pub fn memory_panel_view(state: &MemoryPanelState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look);
    state.sync_caption();
    let focus = focus_handle(&state.focus, cx);
    let card = card_el(state, &sk, cx);
    let mut root = div()
        .id("memory-panel")
        .track_focus(&focus)
        .tab_index(-1)
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.to_string();
            let ch = ev.keystroke.key_char.as_ref().map(|value| value.to_string());
            if g.memory_panel.on_key(&key, ch.as_deref(), ev.keystroke.modifiers.shift) {
                g.memory_panel.auto = false;
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .on_click(cx.listener(|g, _, window, cx| {
            arm(g, window, cx);
            cx.notify();
        }))
        .w(px(sk.width))
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(hue(if sk.clean { sk.ink } else { sk.text }));
    if sk.clean {
        root = root.child(card);
    } else {
        root = root.p(px(4.)).rounded(px(20.)).bg(hue(sk.tray)).child(card).child(foot_el(state, &sk, cx));
    }
    root.into_any_element()
}

fn card_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let note_play = state.switch_n > 0 && state.switch_age < 500;
    let mut card = div()
        .w_full()
        .rounded(px(sk.radius))
        .bg(hue(sk.card))
        .shadow(card_shadow(sk.clean))
        .child(head_el(state, sk, cx))
        .child(fold(format!("mp-note-{}", state.switch_n), !state.on, note_play, sk.note_h, sk.ease, note_body(sk)))
        .child(filters_el(state, sk, cx))
        .child(list_wrap(state, sk, cx))
        .child(rule(sk))
        .child(bottom_el(state, sk, cx));
    if sk.clean {
        card = card.child(rule(sk)).child(foot_el(state, sk, cx));
    }
    card.into_any_element()
}

fn head_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().w_full().flex().items_center().gap(px(8.));
    if sk.clean {
        row = row.pt(px(12.)).pr(px(10.)).pl(px(16.));
    } else {
        row = row.h(px(48.)).pr(px(12.)).pl(px(14.));
    }
    let title_size = if sk.clean { 15. } else { 13.5 };
    let title_lh = if sk.clean { 24. } else { 20. };
    let (total, _) = state.shown_counts();
    let count = total.round().max(0.) as u32;
    let badge_h = if sk.clean { 18. } else { 20. };
    row.child(
        div()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_size(px(title_size))
            .line_height(px(title_lh))
            .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
            .text_color(hue(if sk.clean { sk.strong } else { sk.ink }))
            .child("Memory"),
    )
    .child(
        div()
            .flex_shrink_0()
            .h(px(badge_h))
            .min_w(px(20.))
            .px(px(if sk.clean { 5. } else { 6. }))
            .rounded(px(5.))
            .bg(hue(if sk.clean { sk.fill } else { sk.well }))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(if sk.clean { 11. } else { 12. }))
            .line_height(px(badge_h))
            .font_weight(FontWeight::MEDIUM)
            .text_color(hue(if sk.clean { sk.text } else { sk.muted }))
            .font_features(nums())
            .child(count.to_string()),
    )
    .child(switch_el(state, sk, cx))
    .into_any_element()
}

fn switch_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let label_c = if state.switch_hot && sk.clean { sk.ink } else { sk.text };
    let mut sw = div()
        .id("mp-switch")
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.memory_panel.switch_hot = *on;
            cx.notify();
        }))
        .on_click(cx.listener(|g, _, window, cx| {
            g.memory_panel.on = !g.memory_panel.on;
            g.memory_panel.switch_n = g.memory_panel.switch_n.wrapping_add(1);
            g.memory_panel.switch_age = 0;
            arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .ml_auto()
        .flex_shrink_0()
        .h(px(28.))
        .pl(px(8.))
        .pr(px(if sk.clean { 6. } else { 2. }))
        .gap(px(8.))
        .rounded(px(if sk.clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .cursor_pointer();
    if state.switch_hot {
        sw = sw.bg(hue(sk.well));
    }
    sw.child(
        div()
            .text_size(px(if sk.clean { 13. } else { 12.5 }))
            .line_height(px(28.))
            .text_color(hue(label_c))
            .child("Use memory"),
    )
    .child(track_el(state.on, state.switch_n, state.switch_age, sk))
    .into_any_element()
}

fn track_el(on: bool, n: u32, age: u32, sk: &Skin) -> AnyElement {
    let w = if sk.clean { 26. } else { 28. };
    let r = if sk.clean { 5. } else { 8. };
    let travel = if sk.clean { 10. } else { 12. };
    let knob_ms = if sk.clean { 260 } else { 280 };
    let track_ms = if sk.clean { 220 } else { 240 };
    let knob_r = if sk.clean { 3.5 } else { 6. };
    let ease = sk.ease;
    let on_color = sk.track_on;
    let play_knob = n > 0 && age < knob_ms as u32 + 80;
    let play_track = n > 0 && age < track_ms as u32 + 80;
    let knob = div()
        .absolute()
        .top(px(2.))
        .size(px(12.))
        .rounded(px(knob_r))
        .bg(hue(0xffffffff))
        .shadow(knob_shadow(sk.clean));
    let knob = if play_knob {
        knob.with_animation(
            format!("mp-knob-{n}"),
            Animation::new(Duration::from_millis(knob_ms)).with_easing(ease),
            move |el, t| {
                let x = if on { 2. + travel * t } else { 2. + travel * (1. - t) };
                el.left(px(x))
            },
        )
        .into_any_element()
    } else {
        knob.left(px(if on { 2. + travel } else { 2. })).into_any_element()
    };
    let wash = div().absolute().inset_0().rounded(px(r)).bg(hue(on_color));
    let wash = if play_track {
        wash.with_animation(
            format!("mp-track-{n}"),
            Animation::new(Duration::from_millis(track_ms)).with_easing(ease_std),
            move |el, t| el.opacity(if on { t.max(0.001) } else { (1. - t).max(0.001) }),
        )
        .into_any_element()
    } else {
        wash.opacity(if on { 1. } else { 0. }).into_any_element()
    };
    div()
        .relative()
        .flex_shrink_0()
        .w(px(w))
        .h(px(16.))
        .rounded(px(r))
        .bg(hue(sk.track_off))
        .child(wash)
        .child(knob)
        .into_any_element()
}

fn note_body(sk: &Skin) -> AnyElement {
    let size = if sk.clean { 12. } else { 12.5 };
    let lh = if sk.clean { 16. } else { 18. };
    let mut note = div()
        .flex()
        .items_start()
        .gap(px(8.))
        .rounded(px(if sk.clean { 8. } else { 10. }))
        .bg(hue(sk.well))
        .pt(px(8.))
        .pr(px(10.))
        .pb(px(8.))
        .pl(px(10.));
    if sk.clean {
        note = note.mt(px(10.)).mr(px(12.)).ml(px(16.));
    } else {
        note = note.mx(px(12.)).mb(px(10.));
    }
    let mut glyph = div().flex_shrink_0();
    if !sk.clean {
        glyph = glyph.mt(px(2.));
    }
    note.child(glyph.child(icon(Mark::Info, sk.glyph, if sk.clean { sk.icon } else { sk.muted }, sk.clean)))
        .child(
            div()
                .flex_1()
                .text_size(px(size))
                .line_height(px(lh))
                .text_color(hue(sk.text))
                .child(NOTE),
        )
        .into_any_element()
}

fn filters_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let play = state.search_n > 0 && state.search_age < 280;
    let show = state.searching;
    let mut inner = div().relative().w_full().min_w_0().flex().items_center().gap(px(if sk.clean { 8. } else { 4. }));
    inner = inner
        .child(opacity_shell(chips_el(state, sk, cx), !show, play, format!("mp-chips-{}", state.search_n), true, false))
        .child(opacity_shell(search_button(state, sk, cx), !show, play, format!("mp-search-btn-{}", state.search_n), false, false));
    if show || play {
        inner = inner.child(opacity_shell(search_bar(state, sk, cx), show, play, format!("mp-search-bar-{}", state.search_n), false, true));
    }
    let mut outer = div().w_full().child(inner);
    if sk.clean {
        outer = outer.pt(px(12.)).pr(px(10.)).pb(px(12.)).pl(px(16.));
    } else {
        outer = outer.pr(px(10.)).pb(px(10.)).pl(px(12.));
    }
    let mut block = div().w_full().child(outer);
    if sk.clean {
        block = block.child(rule(sk));
    }
    dim(block, state.on, false, state.switch_n, state.switch_age, "filters")
}

fn chips_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().flex().items_center().gap(px(4.)).w_full();
    row = row.child(chip_el(state, sk, None, cx));
    for cat in state.categories() {
        row = row.child(chip_el(state, sk, Some(cat), cx));
    }
    row.into_any_element()
}

fn chip_el(state: &MemoryPanelState, sk: &Skin, cat: Option<String>, cx: &mut Context<Gallery>) -> AnyElement {
    let key = cat.clone().unwrap_or_else(|| "all".into());
    let label = cat.clone().unwrap_or_else(|| "All".into());
    let selected = state.filter == cat;
    let linked = cat.as_ref().is_some_and(|name| {
        state.hot.as_ref().is_some_and(|id| state.mems.iter().any(|mem| &mem.id == id && &mem.category == name))
    });
    let hovered = state.chip_hot.as_deref() == Some(key.as_str());
    let count = state.chip_count(cat.as_deref());
    let h = if sk.clean { 28. } else { 26. };
    let mut chip = div()
        .id(format!("mp-chip-{key}"))
        .h(px(h))
        .px(px(if sk.clean { 10. } else { 8. }))
        .gap(px(if sk.clean { 6. } else { 5. }))
        .rounded(px(if sk.clean { 6. } else { 8. }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .cursor_pointer()
        .text_size(px(if sk.clean { 13. } else { 12.5 }))
        .line_height(px(h))
        .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::NORMAL })
        .text_color(hue(if selected || linked { sk.ink } else { sk.text }))
        .whitespace_nowrap();
    let bg = if selected {
        Some(if sk.clean { sk.fill } else { sk.well })
    } else if (linked && !sk.clean) || hovered {
        Some(sk.well)
    } else {
        None
    };
    if let Some(bg) = bg {
        chip = chip.bg(hue(bg));
    }
    if sk.clean || selected {
        let spread = if sk.clean { 0.5 } else { 1. };
        chip = chip.shadow(vec![BoxShadow::new(px(0.), px(0.), hue(sk.line)).spread_radius(px(spread)).inset()]);
    }
    let key_hover = key.clone();
    let cat_click = cat.clone();
    chip.on_hover(cx.listener(move |g, on: &bool, _, cx| {
        let next = if *on {
            Some(key_hover.clone())
        } else if g.memory_panel.chip_hot.as_deref() == Some(key_hover.as_str()) {
            None
        } else {
            g.memory_panel.chip_hot.clone()
        };
        if g.memory_panel.chip_hot != next {
            g.memory_panel.chip_hot = next;
            cx.notify();
        }
    }))
    .on_click(cx.listener(move |g, _, window, cx| {
        g.memory_panel.set_filter(cat_click.clone());
        arm(g, window, cx);
        cx.stop_propagation();
        cx.notify();
    }))
    .child(label)
    .child(
        div()
            .text_size(px(if sk.clean { 12. } else { 11.5 }))
            .line_height(px(h))
            .font_weight(FontWeight::NORMAL)
            .text_color(hue(if selected && sk.clean { sk.text } else { sk.muted }))
            .font_features(nums())
            .child(count.to_string()),
    )
    .into_any_element()
}

fn search_button(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hot = state.icon_hot.as_deref() == Some("search-open");
    let bg = if sk.clean { sk.well } else { sk.hover };
    let mut btn = glyph_btn("mp-search-open", Mark::Search, "search-open", hot, sk.icon_btn, sk.glyph, bg, if hot { sk.ink } else { sk.icon }, 0, sk, cx);
    if !state.searching {
        btn = btn.on_click(cx.listener(|g, _, window, cx| {
            g.memory_panel.open_search();
            arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }));
    }
    btn.into_any_element()
}

fn search_bar(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hot = state.icon_hot.as_deref() == Some("search-close");
    let size = if sk.clean { 13. } else { 12.5 };
    let placeholder = state.query.is_empty();
    let color = if placeholder {
        if sk.clean { sk.faint } else { sk.muted }
    } else if sk.clean {
        sk.strong
    } else {
        sk.ink
    };
    let text = if placeholder { "Search memories".to_string() } else { state.query.clone() };
    let close_bg = if sk.clean { sk.well } else { sk.hover };
    let close = glyph_btn("mp-search-close", Mark::Close, "search-close", hot, 24., if sk.clean { 16. } else { 12. }, close_bg, if hot { sk.ink } else { sk.icon }, 0, sk, cx)
        .on_click(cx.listener(|g, _, window, cx| {
            g.memory_panel.close_search();
            arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }));
    let mut bar = div()
        .id("mp-search")
        .on_click(cx.listener(|g, _, window, cx| {
            arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .w_full()
        .h(px(28.))
        .pl(px(8.))
        .pr(px(2.))
        .gap(px(6.))
        .rounded(px(if sk.clean { 6. } else { 8. }))
        .bg(hue(sk.well))
        .flex()
        .items_center();
    if sk.clean {
        bar = bar.shadow(vec![BoxShadow::new(px(0.), px(0.), hue(sk.line)).spread_radius(px(0.5)).inset()]);
    }
    bar.child(icon(Mark::Search, sk.glyph, sk.icon, sk.clean))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(size))
                .line_height(px(28.))
                .text_color(hue(color))
                .child(text),
        )
        .child(close)
        .into_any_element()
}

fn list_wrap(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let lifted = state.list_hot || state.hot.is_some() || state.editing.is_some() || state.adding || state.searching;
    let mut block = div().w_full();
    if !sk.clean {
        block = block.child(rule(sk));
    }
    block = block.child(list_el(state, sk, cx));
    dim(block, state.on, lifted, state.switch_n, state.switch_age, "list")
}

fn list_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let mut col = div()
        .id("mp-list")
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.memory_panel.list_hot = *on;
            if !*on {
                g.memory_panel.set_hot(None);
            }
            cx.notify();
        }))
        .flex()
        .flex_col()
        .w_full()
        .max_h(px(360.))
        .overflow_y_scroll()
        .pt(px(2.))
        .px(px(6.))
        .pb(px(6.));
    for cat in state.categories() {
        col = col.child(group_el(state, sk, &cat, cx));
    }
    let open = !state.any_visible(false);
    let was = !state.any_visible(true);
    let play = state.filter_n > 0 && state.filter_age < 500 && open != was;
    col.child(fold(format!("mp-empty-{}", state.filter_n), open, play, sk.empty_h, sk.ease, empty_body(state, sk)))
}

fn group_el(state: &MemoryPanelState, sk: &Skin, cat: &str, cx: &mut Context<Gallery>) -> AnyElement {
    let open = state.group_open(cat, false);
    let was = state.group_open(cat, true);
    let play = state.filter_n > 0 && state.filter_age < 500 && open != was;
    let closing = play && !open;
    let mut body = div().w_full().child(group_label(cat, sk));
    let indexes: Vec<usize> = state.mems.iter().enumerate().filter(|(_, mem)| state.listed(mem, cat, closing)).map(|(index, _)| index).collect();
    for index in indexes {
        body = body.child(row_el(state, sk, index, play, cx));
    }
    fold(format!("mp-group-{cat}-{}", state.filter_n), open, play, state.group_h(cat, closing, sk), sk.ease, body.into_any_element())
}

fn group_label(cat: &str, sk: &Skin) -> AnyElement {
    div()
        .pt(px(if sk.clean { 12. } else { 10. }))
        .pb(px(if sk.clean { 4. } else { 2. }))
        .px(px(if sk.clean { 10. } else { 8. }))
        .text_size(px(if sk.clean { 10. } else { 12. }))
        .line_height(px(if sk.clean { 16. } else { 18. }))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.muted))
        .child(if sk.clean { cat.to_uppercase() } else { cat.to_string() })
        .into_any_element()
}

fn empty_body(state: &MemoryPanelState, sk: &Skin) -> AnyElement {
    let copy = if state.mems.is_empty() {
        "Nothing remembered yet".to_string()
    } else if !state.query.trim().is_empty() {
        format!("No memory mentions “{}”", state.query.trim())
    } else {
        "No memories here".to_string()
    };
    div()
        .w_full()
        .pt(px(if sk.clean { 20. } else { 18. }))
        .pb(px(if sk.clean { 14. } else { 12. }))
        .px(px(8.))
        .text_center()
        .text_size(px(if sk.clean { 13. } else { 12.5 }))
        .line_height(px(20.))
        .text_color(hue(sk.muted))
        .child(copy)
        .into_any_element()
}

fn row_el(state: &MemoryPanelState, sk: &Skin, index: usize, group_play: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mem = state.mems[index].clone();
    let item = super::row::item_el(state, &mem, sk, cx);
    let height = state.row_h(&mem, sk);
    if group_play {
        return item;
    }
    if state.is_leaving(&mem.id) {
        return leave_fold(format!("mp-leave-{}-{}", mem.id, state.leave_n(&mem.id)), height, sk.ease, item);
    }
    if state.born.as_deref() == Some(mem.id.as_str()) && state.born_age < 480 {
        return fold(format!("mp-born-{}-{}", mem.id, state.born_n), true, true, height, sk.ease, item);
    }
    let visible = state.matched(&mem, false);
    let was = state.matched(&mem, true);
    if state.filter_n > 0 && state.filter_age < 500 && visible != was {
        return fold(format!("mp-row-{}-{}", mem.id, state.filter_n), visible, true, height, sk.ease, item);
    }
    if visible { item } else { div().h(px(0.)).into_any_element() }
}


pub(super) fn glyph_btn(id: &str, mark: Mark, key: &str, hot: bool, box_size: f32, glyph: f32, bg: u32, color: u32, pop_n: u32, sk: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let child = if pop_n > 0 {
        pop_glyph(mark, glyph, color, sk.clean, format!("{id}-pop-{pop_n}"))
    } else {
        icon(mark, glyph, color, sk.clean)
    };
    let mut btn = div()
        .id(id.to_string())
        .size(px(box_size))
        .rounded(px(if sk.clean { 6. } else { 8. }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(child);
    if hot {
        btn = btn.bg(hue(bg));
    }
    let key = key.to_string();
    btn.on_hover(cx.listener(move |g, on: &bool, _, cx| {
        let next = if *on {
            Some(key.clone())
        } else if g.memory_panel.icon_hot.as_deref() == Some(key.as_str()) {
            None
        } else {
            g.memory_panel.icon_hot.clone()
        };
        if g.memory_panel.icon_hot != next {
            g.memory_panel.icon_hot = next;
            cx.notify();
        }
    }))
}

fn pop_glyph(mark: Mark, size: f32, color: u32, clean: bool, id: String) -> AnyElement {
    div().size(px(size)).flex().items_center().justify_center().with_animation(
        id,
        Animation::new(Duration::from_millis(260)).with_easing(ease_std),
        move |el, t| el.opacity(t.max(0.001)).child(icon(mark, size * (0.9 + 0.1 * t), color, clean)),
    ).into_any_element()
}

pub(super) fn text_btn(id: String, label: &str, main: bool, enabled: bool, sk: &Skin) -> Stateful<Div> {
    let h = if sk.clean { 28. } else { 26. };
    let hover_bg = sk.hover;
    let ink = sk.ink;
    let mut btn = div()
        .id(id)
        .h(px(h))
        .px(px(if sk.clean { 10. } else { 9. }))
        .rounded(px(if sk.clean { 6. } else { 8. }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .text_size(px(if sk.clean { 13. } else { 12.5 }))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(label.to_string());
    if main {
        btn = btn.bg(hue(sk.solid)).text_color(hue(sk.on_solid));
        if enabled {
            let fade = if sk.clean { 0.88 } else { 0.86 };
            btn = btn.cursor_pointer().hover(move |el| el.opacity(fade));
        } else {
            btn = btn.opacity(if sk.clean { 0.3 } else { 0.35 });
        }
    } else {
        btn = btn.text_color(hue(sk.text)).cursor_pointer().hover(move |el| el.bg(hue(hover_bg)).text_color(hue(ink)));
    }
    btn
}

pub(super) fn draft_block(text: &str, color: u32, placeholder: Option<&str>, placeholder_color: u32) -> AnyElement {
    if text.is_empty() {
        let shown = placeholder.unwrap_or(" ");
        let paint = if placeholder.is_some() { placeholder_color } else { color };
        return div().w_full().min_h(px(20.)).text_size(px(13.)).line_height(px(20.)).text_color(hue(paint)).child(shown.to_string()).into_any_element();
    }
    let mut col = div().w_full().flex().flex_col();
    for line in text.split('\n') {
        let shown = if line.is_empty() { " ".to_string() } else { line.to_string() };
        col = col.child(div().w_full().min_h(px(20.)).text_size(px(13.)).line_height(px(20.)).text_color(hue(color)).child(shown));
    }
    col.into_any_element()
}

fn bottom_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let play = state.add_n > 0 && state.add_age < 500;
    let mut bottom = div().w_full();
    if sk.clean {
        bottom = bottom.p(px(6.));
    } else {
        bottom = bottom.pt(px(4.)).px(px(6.)).pb(px(6.));
    }
    bottom
        .child(fold(format!("mp-add-fold-{}", state.add_n), !state.adding, play, 32., sk.ease, add_button(state, sk, cx)))
        .child(fold(format!("mp-form-fold-{}", state.add_n), state.adding, play, sk.form_h, sk.ease, form_el(state, sk, cx)))
        .into_any_element()
}

fn add_button(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hot = state.add_hot;
    let color = if hot { sk.ink } else if sk.clean { sk.text } else { sk.muted };
    let icon_c = if hot { sk.ink } else if sk.clean { sk.icon } else { sk.muted };
    let mut btn = div()
        .id("mp-add")
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.memory_panel.add_hot = *on;
            cx.notify();
        }))
        .on_click(cx.listener(|g, _, window, cx| {
            g.memory_panel.open_add();
            arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .w_full()
        .h(px(32.))
        .px(px(if sk.clean { 10. } else { 8. }))
        .gap(px(8.))
        .rounded(px(if sk.clean { 6. } else { 10. }))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(px(13.))
        .line_height(px(32.))
        .text_color(hue(color));
    if hot {
        btn = btn.bg(hue(sk.well));
    }
    btn.child(icon(Mark::Plus, sk.glyph, icon_c, sk.clean)).child("New memory").into_any_element()
}

fn form_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let color = if sk.clean { sk.strong } else { sk.ink };
    let ph = if sk.clean { sk.faint } else { sk.muted };
    let mut form = div().id("mp-new").on_click(cx.listener(|g, _, window, cx| {
        arm(g, window, cx);
        cx.stop_propagation();
        cx.notify();
    })).w_full();
    if sk.clean {
        form = form.pt(px(6.)).pr(px(4.)).pb(px(2.)).pl(px(10.));
    } else {
        form = form.mt(px(2.)).pt(px(8.)).px(px(8.)).pb(px(6.)).rounded(px(10.)).bg(hue(sk.well));
    }
    let ready = !super::squash(&state.add_text).is_empty();
    let mut cats = div().flex().flex_1().min_w_0().items_center().gap(px(4.)).overflow_hidden();
    for cat in state.form_cats() {
        cats = cats.child(cat_btn(state, sk, cat, cx));
    }
    let mut row = div().w_full().flex().items_center();
    if sk.clean {
        row = row.mt(px(10.)).gap(px(8.));
    } else {
        row = row.mt(px(8.)).gap(px(6.)).flex_wrap().justify_end();
    }
    let cancel = text_btn("mp-cancel-add".into(), "Cancel", false, true, sk).on_click(cx.listener(|g, _, window, cx| {
        g.memory_panel.cancel_add();
        arm(g, window, cx);
        cx.stop_propagation();
        cx.notify();
    }));
    let mut save = text_btn("mp-save-add".into(), "Save", true, ready, sk);
    if ready {
        save = save.on_click(cx.listener(|g, _, window, cx| {
            g.memory_panel.save_add();
            arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }));
    }
    let mut acts = div().flex().flex_shrink_0().items_center();
    if sk.clean {
        acts = acts.gap(px(4.));
    } else {
        acts = acts.gap(px(2.)).my(px(-1.)).mr(px(-4.)).ml_auto();
    }
    form.child(draft_block(&state.add_text, color, Some("Something the assistant should remember…"), ph))
        .child(row.child(cats).child(acts.child(cancel).child(save)))
        .into_any_element()
}

fn cat_btn(state: &MemoryPanelState, sk: &Skin, cat: String, cx: &mut Context<Gallery>) -> AnyElement {
    let selected = state.add_cat == cat;
    let hovered = state.cat_hot.as_deref() == Some(cat.as_str());
    let h = if sk.clean { 28. } else { 24. };
    let mut btn = div()
        .id(format!("mp-cat-{cat}"))
        .h(px(h))
        .px(px(8.))
        .rounded(px(6.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .cursor_pointer()
        .text_size(px(12.))
        .line_height(px(h))
        .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::NORMAL })
        .whitespace_nowrap()
        .text_color(hue(if selected { sk.ink } else if hovered && !sk.clean { sk.ink } else if sk.clean { sk.text } else { sk.muted }));
    if sk.clean {
        btn = btn.shadow(vec![BoxShadow::new(px(0.), px(0.), hue(sk.line)).spread_radius(px(0.5)).inset()]);
    }
    if selected {
        btn = if sk.clean { btn.bg(hue(sk.fill)) } else { btn.bg(hue(sk.card)).shadow(card_shadow(false)) };
    } else if hovered && sk.clean {
        btn = btn.bg(hue(sk.well));
    }
    let name = cat.clone();
    let hover = cat.clone();
    btn.on_hover(cx.listener(move |g, on: &bool, _, cx| {
        let next = if *on { Some(hover.clone()) } else if g.memory_panel.cat_hot.as_deref() == Some(hover.as_str()) { None } else { g.memory_panel.cat_hot.clone() };
        if g.memory_panel.cat_hot != next {
            g.memory_panel.cat_hot = next;
            cx.notify();
        }
    }))
    .on_click(cx.listener(move |g, _, window, cx| {
        g.memory_panel.add_cat = name.clone();
        arm(g, window, cx);
        cx.stop_propagation();
        cx.notify();
    }))
    .child(cat)
    .into_any_element()
}

fn foot_el(state: &MemoryPanelState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut foot = div().w_full().flex().items_center().gap(px(8.)).flex_shrink_0();
    if sk.clean {
        foot = foot.min_h(px(44.)).pl(px(16.)).pr(px(8.));
    } else {
        foot = foot.min_h(px(38.)).pt(px(4.)).pr(px(4.)).pl(px(10.));
    }
    foot = foot.child(caption_el(state, sk));
    if let Some(undo) = &state.undo {
        foot = foot.child(undo_btn(undo.key, sk, cx));
    }
    foot.into_any_element()
}

fn caption_el(state: &MemoryPanelState, sk: &Skin) -> AnyElement {
    let n = state.cap_n.get();
    let shell = div().flex_1().min_w_0().overflow_hidden().child(caption_body(state, sk));
    if n == 0 {
        return shell.into_any_element();
    }
    shell.with_animation(format!("mp-cap-{n}"), Animation::new(Duration::from_millis(320)).with_easing(ease_std), |el, t| el.opacity(t.max(0.001))).into_any_element()
}

fn caption_body(state: &MemoryPanelState, sk: &Skin) -> AnyElement {
    let size = if sk.clean { 12. } else { 12.5 };
    let lh = if sk.clean { 16. } else { 20. };
    if let Some(undo) = &state.undo {
        return forgot(&undo.mem.text, size, lh, sk);
    }
    if state.editing.is_some() {
        return plain("Enter to save · Esc to cancel", size, lh, sk.muted, false);
    }
    if state.adding {
        return plain("Pick a category · Enter to save", size, lh, sk.muted, false);
    }
    if let Some(id) = &state.hot {
        if let Some(mem) = state.mems.iter().find(|mem| &mem.id == id) {
            let phrase = if !state.on {
                "memory is off"
            } else if mem.paused {
                "paused, not used in answers"
            } else {
                "used in answers"
            };
            return div()
                .flex()
                .items_center()
                .min_w_0()
                .overflow_hidden()
                .child(bold(&mem.category, size, lh, sk.ink))
                .child(plain(" · ", size, lh, sk.muted, false))
                .child(plain(phrase, size, lh, sk.muted, true))
                .into_any_element();
        }
    }
    if !state.on {
        return plain("Memory is off", size, lh, sk.muted, false);
    }
    let (total, paused) = state.shown_counts();
    let total_n = total.round().max(0.) as u32;
    let paused_n = paused.round().max(0.) as u32;
    let actual = state.live_counts().1.round().max(0.) as u32;
    let mut row = div()
        .flex()
        .items_center()
        .min_w_0()
        .child(bold(&total_n.to_string(), size, lh, sk.ink))
        .child(plain(if total_n == 1 { " memory" } else { " memories" }, size, lh, sk.muted, false));
    if paused_n > 0 || actual > 0 {
        row = row
            .child(plain(" · ", size, lh, sk.muted, false))
            .child(bold(&paused_n.to_string(), size, lh, sk.ink))
            .child(plain(" paused", size, lh, sk.muted, false));
    }
    row.into_any_element()
}

fn forgot(text: &str, size: f32, lh: f32, sk: &Skin) -> AnyElement {
    div()
        .flex()
        .items_center()
        .min_w_0()
        .overflow_hidden()
        .child(plain("Forgot “", size, lh, sk.muted, false))
        .child(bold(text, size, lh, sk.ink))
        .child(plain("”", size, lh, sk.muted, false))
        .into_any_element()
}

fn bold(text: &str, size: f32, lh: f32, color: u32) -> AnyElement {
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(color))
        .font_features(nums())
        .child(text.to_string())
        .into_any_element()
}

fn plain(text: &str, size: f32, lh: f32, color: u32, shrink: bool) -> AnyElement {
    let mut el = div().whitespace_nowrap().text_size(px(size)).line_height(px(lh)).text_color(hue(color));
    if shrink {
        el = el.min_w_0().overflow_hidden().text_ellipsis();
    } else {
        el = el.flex_shrink_0();
    }
    el.child(text.to_string()).into_any_element()
}

fn undo_btn(key: u32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let h = if sk.clean { 28. } else { 26. };
    let hover_bg = if sk.clean { 0xfafafaff } else { sk.card };
    let label = if sk.clean { sk.strong } else { sk.ink };
    div()
        .id("mp-undo")
        .on_click(cx.listener(|g, _, window, cx| {
            g.memory_panel.restore();
            arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .h(px(h))
        .pl(px(if sk.clean { 8. } else { 7. }))
        .pr(px(if sk.clean { 10. } else { 9. }))
        .gap(px(if sk.clean { 6. } else { 5. }))
        .rounded(px(if sk.clean { 6. } else { 10. }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .cursor_pointer()
        .bg(hue(sk.card))
        .shadow(card_shadow(sk.clean))
        .text_size(px(if sk.clean { 13. } else { 12.5 }))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(label))
        .whitespace_nowrap()
        .hover(move |el| el.bg(hue(hover_bg)))
        .child(icon(Mark::Undo, if sk.clean { 16. } else { 12. }, label, sk.clean))
        .child("Undo")
        .with_animation(format!("mp-undo-in-{key}"), Animation::new(Duration::from_millis(300)).with_easing(ease_std), |el, t| el.opacity(t.max(0.001)))
        .into_any_element()
}

fn fold(id: String, open: bool, play: bool, height: f32, ease: fn(f32) -> f32, body: AnyElement) -> AnyElement {
    let shell = div().w_full().overflow_hidden().child(body);
    if !play {
        return if open { shell.into_any_element() } else { shell.h(px(0.)).opacity(0.).into_any_element() };
    }
    shell
        .with_animation(id, Animation::new(Duration::from_millis(420)).with_easing(linear), move |el, t| {
            let grown = ease(t);
            let fade_t = if open { ((t * 420. - 80.) / 320.).clamp(0., 1.) } else { (t * 420. / 220.).min(1.) };
            let alpha = if open { ease_std(fade_t) } else { 1. - ease_std(fade_t) };
            let px_h = if open { height * grown } else { height * (1. - grown) };
            el.h(px(px_h.max(0.))).opacity(alpha.max(0.001))
        })
        .into_any_element()
}

fn leave_fold(id: String, height: f32, ease: fn(f32) -> f32, body: AnyElement) -> AnyElement {
    div()
        .w_full()
        .overflow_hidden()
        .child(body)
        .with_animation(id, Animation::new(Duration::from_millis(320)).with_easing(linear), move |el, t| {
            let gone = ease(t);
            el.h(px((height * (1. - gone)).max(0.))).opacity((1. - ease_std((t * 320. / 200.).min(1.))).max(0.001))
        })
        .into_any_element()
}

fn opacity_shell(el: AnyElement, show: bool, play: bool, id: String, grow: bool, cover: bool) -> AnyElement {
    let mut shell = div().child(el);
    if cover {
        shell = shell.absolute().inset_0().flex().items_center();
    } else if grow {
        shell = shell.flex_1().min_w_0().overflow_hidden();
    } else {
        shell = shell.flex_shrink_0();
    }
    if !play {
        return shell.opacity(if show { 1. } else { 0. }).into_any_element();
    }
    shell
        .with_animation(id, Animation::new(Duration::from_millis(220)).with_easing(ease_std), move |el, t| {
            el.opacity((if show { t } else { 1. - t }).max(0.001))
        })
        .into_any_element()
}

fn dim<E>(el: E, on: bool, lifted: bool, n: u32, age: u32, slot: &str) -> AnyElement
where
    E: Styled + IntoElement + 'static,
{
    let target = if on { 1. } else if lifted { 0.85 } else { 0.5 };
    if n == 0 || age > 360 {
        return el.opacity(target).into_any_element();
    }
    let id = format!("mp-dim-{slot}-{n}");
    el.with_animation(id, Animation::new(Duration::from_millis(300)).with_easing(ease_std), move |el, t| {
        let a = if on { 0.5 + 0.5 * t } else { 1. - 0.5 * t };
        el.opacity(a.max(0.001))
    })
    .into_any_element()
}

fn rule(sk: &Skin) -> AnyElement {
    div().w_full().h(px(sk.rule)).flex_shrink_0().bg(hue(sk.line)).into_any_element()
}

pub(super) fn arm(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) {
    g.memory_panel.auto = false;
    if let Some(handle) = g.memory_panel.focus.borrow().clone() {
        handle.focus(window, cx);
    }
}

fn focus_handle(cell: &std::cell::RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
    if cell.borrow().is_none() {
        *cell.borrow_mut() = Some(cx.focus_handle());
    }
    cell.borrow().clone().unwrap()
}

