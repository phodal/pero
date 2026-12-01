use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::gallery::Gallery;

use super::draw::Mark;
use super::{ease_std, hue, Mem, MemoryPanelState, Skin};

pub(super) fn item_el(state: &MemoryPanelState, mem: &Mem, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let id = mem.id.clone();
    let editing = state.editing.as_deref() == Some(id.as_str());
    let hot = state.hot.as_deref() == Some(id.as_str());
    let hover_id = id.clone();
    let click_id = id.clone();
    let mut item = div()
        .id(format!("mp-mem-{id}"))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.memory_panel.set_hot(Some(hover_id.clone()));
            } else if g.memory_panel.hot.as_deref() == Some(hover_id.as_str()) && g.memory_panel.editing.as_deref() != Some(hover_id.as_str()) {
                g.memory_panel.set_hot(None);
            }
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, window, cx| {
            g.memory_panel.set_hot(Some(click_id.clone()));
            super::view::arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .w_full()
        .pt(px(sk.pad_t))
        .px(px(sk.pad_x))
        .pb(px(if editing && sk.clean { 8. } else { sk.pad_b }))
        .rounded(px(if sk.clean { 8. } else { 10. }));
    if hot || editing {
        item = item.bg(hue(sk.well));
    }
    let body = if editing {
        super::view::draft_block(&state.draft, if sk.clean { sk.strong } else { sk.ink }, None, sk.faint)
    } else {
        super::view::draft_block(&mem.text, if mem.paused { sk.muted } else { sk.ink }, None, sk.faint)
    };
    item.child(body).child(meta_el(state, mem, sk, editing, cx)).into_any_element()
}

fn meta_el(state: &MemoryPanelState, mem: &Mem, sk: &Skin, editing: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let row_h = if editing && sk.clean { 4. + 28. } else { sk.meta_h };
    let mut row = div().mt(px(sk.meta_mt)).h(px(row_h)).w_full().flex().items_center().gap(px(6.));
    row = row.child(source_el(&mem.source, &mem.date, row_h, sk));
    if mem.paused {
        row = row.child(tag_el(mem, sk));
    }
    row.child(acts_el(state, mem, sk, editing, cx)).into_any_element()
}

fn source_el(source: &str, date: &str, lh: f32, sk: &Skin) -> AnyElement {
    let dot = if sk.clean { sk.faint } else { sk.muted };
    let mut row = div().flex().min_w_0().items_center().overflow_hidden();
    if !source.is_empty() {
        row = row.child(meta_text(source, lh, sk.muted, true));
    }
    if !source.is_empty() && !date.is_empty() {
        row = row.child(meta_text(" · ", lh, dot, false));
    }
    if !date.is_empty() {
        row = row.child(meta_text(date, lh, sk.muted, false));
    }
    row.into_any_element()
}

fn meta_text(text: &str, lh: f32, color: u32, shrink: bool) -> AnyElement {
    let mut el = div().text_size(px(12.)).line_height(px(lh)).text_color(hue(color)).whitespace_nowrap();
    if shrink {
        el = el.min_w_0().overflow_hidden().text_ellipsis();
    } else {
        el = el.flex_shrink_0();
    }
    el.child(text.to_string()).into_any_element()
}

fn tag_el(mem: &Mem, sk: &Skin) -> AnyElement {
    let font = if sk.clean { 11. } else { 11.5 };
    let ease = sk.ease;
    let tag = div()
        .h(px(18.))
        .px(px(6.))
        .rounded(px(5.))
        .bg(hue(sk.tag_bg))
        .flex()
        .flex_shrink_0()
        .items_center()
        .text_size(px(font))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.tag))
        .child("Paused");
    if mem.pause_n == 0 {
        return tag.into_any_element();
    }
    let id = mem.id.clone();
    let n = mem.pause_n;
    tag.with_animation(format!("mp-tag-{id}-{n}"), Animation::new(Duration::from_millis(280)).with_easing(ease), move |el, t| {
        el.opacity(t.max(0.001)).text_size(px(font * (0.9 + 0.1 * t)))
    })
    .into_any_element()
}

fn acts_el(state: &MemoryPanelState, mem: &Mem, sk: &Skin, editing: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut acts = div().ml_auto().flex_shrink_0().flex().items_center();
    if editing {
        acts = acts.gap(px(if sk.clean { 4. } else { 2. }));
        if sk.clean {
            acts = acts.mt(px(4.)).mr(px(-2.));
        } else {
            acts = acts.my(px(-1.)).mr(px(-4.));
        }
        let id = mem.id.clone();
        let cancel_id = id.clone();
        acts = acts
            .child(super::view::text_btn(format!("mp-cancel-{id}"), "Cancel", false, true, sk).on_click(cx.listener(move |g, _, window, cx| {
                g.memory_panel.cancel_edit();
                super::view::arm(g, window, cx);
                cx.stop_propagation();
                cx.notify();
            })))
            .child(super::view::text_btn(format!("mp-save-{cancel_id}"), "Save", true, true, sk).on_click(cx.listener(move |g, _, window, cx| {
                g.memory_panel.save_edit();
                super::view::arm(g, window, cx);
                cx.stop_propagation();
                cx.notify();
            })));
    } else {
        acts = acts.gap(px(2.));
        if sk.clean {
            acts = acts.mt(px(-4.)).mr(px(-6.)).mb(px(-4.));
        } else {
            acts = acts.my(px(-1.)).mr(px(-4.));
        }
        let icon_hot = state.icon_hot.as_deref();
        acts = acts.child(edit_btn(mem, icon_hot, sk, cx)).child(pause_btn(mem, icon_hot, sk, cx)).child(forget_btn(mem, icon_hot, sk, cx));
    }
    let shown = editing || state.hot.as_deref() == Some(mem.id.as_str());
    if !shown {
        return acts.opacity(0.).into_any_element();
    }
    if state.hot_n == 0 {
        return acts.into_any_element();
    }
    let id = mem.id.clone();
    let n = state.hot_n;
    let ms = if sk.clean { 120 } else { 180 };
    acts.with_animation(format!("mp-acts-{id}-{n}"), Animation::new(Duration::from_millis(ms)).with_easing(ease_std), |el, t| el.opacity(t.max(0.001))).into_any_element()
}

fn edit_btn(mem: &Mem, state_hot: Option<&str>, sk: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let key = format!("edit-{}", mem.id);
    let hot = state_hot == Some(key.as_str());
    row_icon(&mem.id, "edit", Mark::Edit, hot, false, 0, sk, cx).on_click({
        let id = mem.id.clone();
        cx.listener(move |g, _, window, cx| {
            g.memory_panel.start_edit(&id);
            super::view::arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        })
    })
}

fn pause_btn(mem: &Mem, state_hot: Option<&str>, sk: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let key = format!("pause-{}", mem.id);
    let hot = state_hot == Some(key.as_str());
    let mark = if mem.paused { Mark::Play } else { Mark::Pause };
    row_icon(&mem.id, "pause", mark, hot, false, mem.pause_n, sk, cx).on_click({
        let id = mem.id.clone();
        cx.listener(move |g, _, window, cx| {
            g.memory_panel.toggle_pause(&id);
            super::view::arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        })
    })
}

fn forget_btn(mem: &Mem, state_hot: Option<&str>, sk: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let key = format!("forget-{}", mem.id);
    let hot = state_hot == Some(key.as_str());
    row_icon(&mem.id, "forget", Mark::Trash, hot, true, 0, sk, cx).on_click({
        let id = mem.id.clone();
        cx.listener(move |g, _, window, cx| {
            g.memory_panel.begin_leave(&id);
            super::view::arm(g, window, cx);
            cx.stop_propagation();
            cx.notify();
        })
    })
}

fn row_icon(id: &str, name: &str, mark: Mark, hot: bool, forget: bool, pop_n: u32, sk: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let bg = if forget { sk.red_bg } else if sk.clean { sk.fill } else { sk.hover };
    let color = if forget && hot { sk.red } else if hot { sk.ink } else { sk.icon };
    super::view::glyph_btn(&format!("mp-{name}-{id}"), mark, &format!("{name}-{id}"), hot, sk.icon_btn, sk.glyph, bg, color, pop_n, sk, cx)
}
