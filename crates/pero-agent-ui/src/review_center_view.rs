//! Review Center chrome for the Clean and Default looks.
//! Motion is read from the wall clock in `tick`, so a click can stop the
//! script without freezing a fade that is already running.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::data::{meta, sla, wait_label};
use super::mark::{icon, logo, Icon};
use super::skin::{
    avatar_shadow, card_shadow, ease_css, ease_of, inset, nums, primary_shadow, raised_shadow, skin, Skin,
};
use super::stage::pane;
use super::{Filter, Id, Mode, ReviewCenterState, Slot, Sla, REASONS};
use crate::gallery::Gallery;
use crate::look::Look;

pub(crate) fn review_center_view(
    state: &ReviewCenterState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let ease = ease_of(sk.clean);
    let mut root = div()
        .id("review-center")
        .w(px(860.))
        .font_family("Inter")
        .font_features(nums())
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(sk.text)
        .flex()
        .flex_col()
        .on_click(cx.listener(|g, _, _, cx| {
            g.review_center.halt();
            cx.notify();
        }))
        .child(header(state, &sk, ease, cx))
        .child(board(state, &sk, ease, cx));
    root = if sk.clean {
        root.rounded(px(12.)).overflow_hidden().bg(sk.card).shadow(card_shadow(&sk))
    } else {
        root.p(px(4.)).rounded(px(20.)).bg(sk.tray)
    };
    root.into_any_element()
}

fn header(state: &ReviewCenterState, sk: &Skin, ease: fn(f32) -> f32, cx: &mut Context<Gallery>) -> AnyElement {
    let (reviewed, total) = state.progress();
    let mut head = div()
        .min_h(px(sk.head))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(8.))
        .child(div().w(px(16.)).mr(px(-4.)).flex().items_center().justify_center().child(icon(Icon::Badge, 16., sk.accent)))
        .child(
            div()
                .font_weight(sk.weight)
                .text_color(sk.strong)
                .whitespace_nowrap()
                .child("Review center"),
        )
        .child(progress(state, reviewed, total, sk, ease))
        .children(oldest(state, sk));
    if sk.clean {
        head = head.pt(px(10.)).pr(px(12.)).pb(px(10.)).pl(px(16.)).border_b(px(sk.rule)).border_color(sk.line);
    } else {
        head = head.pt(px(4.)).pr(px(6.)).pb(px(8.)).pl(px(12.));
    }
    if let Some(chip) = undo_chip(state, sk, ease, cx) {
        head = head.child(chip);
    }
    head.into_any_element()
}

fn progress(state: &ReviewCenterState, reviewed: u32, total: u32, sk: &Skin, ease: fn(f32) -> f32) -> AnyElement {
    let live = state.counts().0 > 0;
    let width = shown_frac(state, ease) * sk.track_w;
    let mut fill = div()
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .w(px(width.max(0.)))
        .rounded(px(sk.track_h / 2.))
        .overflow_hidden()
        .bg(sk.bar_bg)
        .shadow(vec![inset(if sk.clean { 0.5 } else { 1. }, sk.bar_edge)]);
    if live && width > 2. {
        fill = fill.child(gleam(width, sk.card)).child(glow(sk.bar_mark));
    }
    let mut track = div()
        .relative()
        .w(px(sk.track_w))
        .h(px(sk.track_h))
        .rounded(px(sk.track_h / 2.))
        .overflow_hidden()
        .bg(sk.track)
        .child(fill);
    if sk.track_inset {
        track = track.shadow(vec![inset(1., sk.line)]);
    }
    let age = state.wall.saturating_sub(state.count_at);
    let tick = ease((age as f32 / 420.).clamp(0., 1.));
    let line = if sk.clean { sk.progress + 4. } else { 20. };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(sk.progress))
        .line_height(px(line))
        .text_color(sk.muted)
        .whitespace_nowrap()
        .child(track)
        .child(
            div().flex().items_center().child(
                div().h(px(line)).overflow_hidden().child(
                    div()
                        .mt(px(-6. * (1. - tick)))
                        .opacity(tick.max(0.001))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(sk.ink)
                        .child(format!("{reviewed}")),
                ),
            )
            .child(format!(" of {total} reviewed")),
        )
        .into_any_element()
}

fn oldest(state: &ReviewCenterState, sk: &Skin) -> Option<AnyElement> {
    let age = state.oldest()?;
    let color = match sla(age) {
        Sla::Near => sk.mid_fg,
        Sla::Over => sk.high_fg,
        Sla::Ok => sk.text,
    };
    let line = if sk.clean { sk.oldest + 4. } else { 20. };
    Some(
        div()
            .ml(px(-4.))
            .flex()
            .items_center()
            .text_size(px(sk.oldest))
            .line_height(px(line))
            .text_color(sk.muted)
            .whitespace_nowrap()
            .child(div().mr(px(8.)).text_color(sk.faint).child("·"))
            .child("oldest ")
            .child(div().font_weight(FontWeight::MEDIUM).text_color(color).child(wait_label(age)))
            .into_any_element(),
    )
}

fn undo_chip(state: &ReviewCenterState, sk: &Skin, ease: fn(f32) -> f32, cx: &mut Context<Gallery>) -> Option<AnyElement> {
    let undo = state.undo?;
    let age = state.wall.saturating_sub(undo.at);
    let inn = if age >= 360 { 1. } else { ease(age as f32 / 360.) };
    let out = if age < 5_700 { 1. } else { 1. - ease_css(((age - 5_700) as f32 / 300.).clamp(0., 1.)) };
    let fg = if undo.approved { sk.low_fg } else { sk.high_fg };
    let text = if undo.approved && undo.edited {
        "Approved with edits".to_string()
    } else if undo.approved {
        "Approved".to_string()
    } else if let Some(reason) = undo.reason {
        format!("Rejected · {}", REASONS[reason as usize])
    } else {
        "Rejected".to_string()
    };
    let pressed = state.pressing(7);
    let undo_h = if pressed { sk.undo_btn * 0.97 } else { sk.undo_btn };
    let button = div()
        .id("rvc-undo")
        .ml(px(if sk.clean { 4. } else { 6. }))
        .h(px(undo_h))
        .pl(px(if sk.clean { 6. } else { 8. }))
        .pr(px(4.))
        .rounded(px(sk.undo_btn_r))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(if sk.clean { 12. } else { 12.5 }))
        .line_height(px(undo_h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if sk.clean { sk.strong } else { sk.ink })
        .cursor_pointer()
        .hover({
            let shadow = card_shadow(sk);
            let card = sk.card;
            move |el| el.bg(card).shadow(shadow)
        })
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.review_center.undo();
            cx.notify();
        }))
        .child(icon(Icon::Undo, 14., sk.icon))
        .child("Undo")
        .child(kbd("Z", false, !sk.clean, sk));
    Some(
        div().ml_auto().child(
            div()
                .id("rvc-undo-chip")
                .ml(px(8. * (1. - inn) + 6. * (1. - out)))
                .h(px(sk.undo))
                .pl(px(4.))
                .pr(px(if sk.clean { 0. } else { 2. }))
                .rounded(px(sk.undo_r))
                .flex()
                .items_center()
                .gap(px(2.))
                .bg(if sk.clean { sk.card } else { sk.tray })
                .opacity((inn * out).max(0.001))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .text_size(px(if sk.clean { 12. } else { 12.5 }))
                        .text_color(sk.muted)
                        .whitespace_nowrap()
                        .child(icon(if undo.approved { Icon::Check } else { Icon::Cross }, 14., fg))
                        .child(text),
                )
                .child(button),
        )
        .into_any_element(),
    )
}

fn board(state: &ReviewCenterState, sk: &Skin, ease: fn(f32) -> f32, cx: &mut Context<Gallery>) -> AnyElement {
    let grid = div()
        .w_full()
        .h(px(sk.card_h))
        .flex()
        .overflow_hidden()
        .bg(sk.card)
        .child(queue(state, sk, ease, cx))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .flex()
                .flex_col()
                .child(pane(state, sk, ease, cx))
                .child(actions(state, sk, ease, cx)),
        );
    if sk.clean {
        grid.into_any_element()
    } else {
        div()
            .w_full()
            .h(px(sk.card_h))
            .rounded(px(16.))
            .overflow_hidden()
            .bg(sk.card)
            .shadow(card_shadow(sk))
            .child(grid)
            .into_any_element()
    }
}

fn queue(state: &ReviewCenterState, sk: &Skin, ease: fn(f32) -> f32, cx: &mut Context<Gallery>) -> AnyElement {
    let rows = state.rows();
    let pending = state.counts().0;
    let mut list = div()
        .id("rvc-list")
        .flex_1()
        .min_h(px(0.))
        .p(px(8.))
        .overflow_y_scroll()
        .track_scroll(&state.scroll);
    if rows.is_empty() {
        list = list.child(
            div()
                .h(px(120.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(if sk.clean { 12. } else { 12.5 }))
                .text_color(sk.faint)
                .child(if pending > 0 { "Nothing matches this filter" } else { "Nothing waiting" }),
        );
    } else {
        for (index, slot) in rows.into_iter().enumerate() {
            list = list.child(queue_row(state, index, slot, sk, ease, cx));
        }
    }
    div()
        .w(px(sk.queue_w))
        .h_full()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .bg(sk.queue)
        .border_r(px(sk.rule))
        .border_color(sk.line)
        .child(filters(state, sk, cx))
        .child(list)
        .into_any_element()
}

fn filters(state: &ReviewCenterState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let (all, high, unsure) = state.counts();
    let choices = [
        (Filter::All, "all", "All", all),
        (Filter::High, "high", "High risk", high),
        (Filter::Unsure, "unsure", "Unsure", unsure),
    ];
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .p(px(8.))
        .bg(sk.card)
        .border_b(px(sk.rule))
        .border_color(sk.line);
    for (filter, slug, label, count) in choices {
        let on = state.filter == filter;
        let h = if sk.clean { 24. } else { 26. };
        let mut button = div()
            .id(format!("rvc-filter-{slug}"))
            .h(px(h))
            .px(px(10.))
            .rounded(px(if sk.clean { 6. } else { 8. }))
            .flex()
            .items_center()
            .gap(px(if sk.clean { 5. } else { 6. }))
            .text_size(px(if sk.clean { 12. } else { 12.5 }))
            .line_height(px(h))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if on { sk.ink } else { sk.muted })
            .cursor_pointer()
            .hover({
                let ink = sk.ink;
                move |el| el.text_color(ink)
            })
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                g.review_center.set_filter(filter);
                cx.notify();
            }))
            .child(label)
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(h))
                    .text_color(if on { sk.muted } else { sk.faint })
                    .child(format!("{count}")),
            );
        if on {
            button = button.bg(sk.card).shadow(if sk.clean { card_shadow(sk) } else { raised_shadow(sk) });
        }
        row = row.child(button);
    }
    row.into_any_element()
}

fn queue_row(
    state: &ReviewCenterState,
    index: usize,
    slot: Slot,
    sk: &Skin,
    ease: fn(f32) -> f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (id, leaving, approved) = match slot {
        Slot::Live(id) => (id, None, false),
        Slot::Leave(ghost) => (ghost.id, Some(ghost), ghost.approved),
    };
    let item = meta(id);
    let current = leaving.is_none() && state.current() == Some(id);
    let full = sk.row + sk.slot;
    let (height, opacity, shift) = row_motion(state, id, index, leaving, full, ease);
    let age = state.age(id);
    let wait_color = match sla(age) {
        Sla::Near => sk.mid_fg,
        Sla::Over => sk.high_fg,
        Sla::Ok => {
            if sk.clean {
                sk.faint
            } else {
                sk.muted
            }
        }
    };
    let mut face = div()
        .h(px(sk.row))
        .px(px(10.))
        .rounded(px(if sk.clean { 8. } else { 10. }))
        .mt(px(shift))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(avatar(item.logo, sk.avatar, sk.avatar_r, sk.avatar_icon, sk));
    let main = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(if sk.clean { 2. } else { 3. }))
        .opacity(if leaving.is_some() { 0.5 } else { 1. })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(sk.ink)
                        .child(item.title),
                )
                .child(row_mark(state, id, leaving, approved, wait_color, age, sk, ease)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .text_size(px(sk.meta))
                .line_height(px(16.))
                .text_color(sk.muted)
                .whitespace_nowrap()
                .child(
                    div()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(item.kind),
                )
                .when(state.skipped[id as usize], |row| row.child(div().text_color(sk.faint).child("· skipped"))),
        );
    face = face.child(main);
    if current {
        face = face.bg(sk.card).shadow(if sk.clean { card_shadow(sk) } else { raised_shadow(sk) });
    } else if leaving.is_none() {
        let wash = state.fresh(id).map(|born| wash_opacity(born, sk.arrive)).unwrap_or(0.);
        if wash > 0.01 {
            face = face.bg(sk.fresh.opacity(wash));
        } else {
            let hover = sk.hover;
            face = face.hover(move |el| el.bg(hover));
        }
    }
    let item_el = div()
        .h(px(height.max(0.)))
        .mx(px(-4.))
        .px(px(4.))
        .py(px(sk.slot / 2. * (height / full.max(1.))))
        .overflow_hidden()
        .opacity(opacity)
        .child(face);
    if leaving.is_none() {
        item_el
            .id(format!("rvc-row-{}", id as u8))
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                g.review_center.select(id);
                cx.notify();
            }))
            .into_any_element()
    } else {
        item_el.into_any_element()
    }
}

fn row_mark(
    state: &ReviewCenterState,
    id: Id,
    leaving: Option<super::Ghost>,
    approved: bool,
    wait_color: Hsla,
    age: u32,
    sk: &Skin,
    ease: fn(f32) -> f32,
) -> AnyElement {
    if let Some(ghost) = leaving {
        let (bg, _, fg) = if approved { (sk.low_bg, sk.low_edge, sk.low_fg) } else { (sk.high_bg, sk.high_edge, sk.high_fg) };
        let t = ease((state.wall.saturating_sub(ghost.at) as f32 / 160.).clamp(0., 1.));
        div()
            .size(px(sk.done))
            .rounded(px(sk.done_r))
            .bg(bg)
            .flex()
            .items_center()
            .justify_center()
            .opacity(t.max(0.001))
            .child(icon(if approved { Icon::Check } else { Icon::Cross }, 12., fg))
            .into_any_element()
    } else {
        div()
            .text_size(px(sk.wait))
            .line_height(px(16.))
            .text_color(wait_color)
            .child(wait_label(state.age(id).max(age)))
            .into_any_element()
    }
}

fn actions(state: &ReviewCenterState, sk: &Skin, ease: fn(f32) -> f32, cx: &mut Context<Gallery>) -> AnyElement {
    let age = state.wall.saturating_sub(state.mode_at);
    let swap = ease((age as f32 / 220.).clamp(0., 1.));
    let idle = state.current().is_none();
    let editable = state.current().is_some_and(super::data::editable);
    let can_skip = state.queue().len() >= 2;
    let mut buttons = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .opacity(swap.max(0.001))
        .mt(px(6. * (1. - swap)));
    match state.mode {
        Mode::View => {
            buttons = buttons
                .child(action("rvc-approve", "Approve", Icon::Check, "A", Btn::Primary, idle, state.pressing(1), sk, cx, |s| s.approve_click()))
                .child(action("rvc-edit", "Edit", Icon::Pencil, "E", Btn::Plain, idle || !editable, state.pressing(2), sk, cx, |s| s.edit_click()))
                .child(action("rvc-reject", "Reject", Icon::Cross, "R", Btn::Danger, idle, state.pressing(3), sk, cx, |s| s.reject_click()))
                .child(action("rvc-skip", "Skip", Icon::Chevron, "S", Btn::Plain, !can_skip, state.pressing(4), sk, cx, |s| s.skip_click()));
        }
        Mode::Reject => {
            buttons = buttons.child(
                div()
                    .mr(px(2.))
                    .text_size(px(13.))
                    .line_height(px(sk.btn))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if sk.clean { sk.strong } else { sk.ink })
                    .child("Why?"),
            );
            for (index, reason) in REASONS.iter().enumerate() {
                buttons = buttons.child(reason_button(index as u8, reason, state.pressing(10 + index as u8), sk, cx));
            }
            buttons = buttons.child(cancel(sk, cx));
        }
        Mode::Edit => {
            buttons = buttons
                .child(action("rvc-save", "Approve with edits", Icon::Check, "⌘↵", Btn::Primary, idle, state.pressing(5), sk, cx, |s| s.save_click()))
                .child(cancel(sk, cx));
        }
    }
    div()
        .min_h(px(if sk.clean { 52. } else { 60. }))
        .px(px(16.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(12.))
        .border_t(px(sk.rule))
        .border_color(sk.line)
        .bg(sk.card)
        .child(buttons)
        .into_any_element()
}

#[derive(Clone, Copy)]
enum Btn {
    Primary,
    Danger,
    Plain,
}

fn action(
    id: &'static str,
    label: &'static str,
    mark: Icon,
    key: &'static str,
    kind: Btn,
    disabled: bool,
    pressed: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
    call: fn(&mut ReviewCenterState),
) -> AnyElement {
    let down = pressed && !disabled;
    let primary = matches!(kind, Btn::Primary);
    let (bg, fg, shadow, glyph) = if down {
        let (bg, edge, fg) = match kind {
            Btn::Primary => (sk.low_bg, sk.low_edge, sk.low_fg),
            Btn::Danger => (sk.high_bg, sk.high_edge, sk.high_fg),
            Btn::Plain => (sk.wash, sk.line, if sk.clean { sk.strong } else { sk.ink }),
        };
        (bg, fg, vec![inset(if sk.clean { 0.5 } else { 1. }, edge)], fg)
    } else if primary {
        (sk.primary, sk.on_primary, primary_shadow(sk), sk.on_primary)
    } else {
        (sk.card, if sk.clean { sk.strong } else { sk.ink }, card_shadow(sk), sk.icon)
    };
    let h = if down { sk.btn * 0.97 } else { sk.btn };
    let mut button = div()
        .id(id)
        .h(px(h))
        .pl(px(if primary { if sk.clean { 6. } else { 11. } } else if sk.clean { 6. } else { 10. }))
        .pr(px(if sk.clean { 6. } else { 7. }))
        .rounded(px(sk.btn_r))
        .flex()
        .items_center()
        .gap(px(if sk.clean { 6. } else { 7. }))
        .bg(bg)
        .text_size(px(13.))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .shadow(shadow)
        .opacity(if disabled { 0.45 } else { 1. })
        .child(icon(mark, 16., glyph))
        .child(div().mr(px(if sk.clean { 2. } else { 0. })).child(label))
        .child(kbd(key, primary && !down, false, sk));
    if !disabled && !down {
        let primary_hover = sk.primary_hover;
        let raised = raised_shadow(sk);
        button = button.hover(move |el| if primary { el.bg(primary_hover) } else { el.shadow(raised) });
    }
    if !disabled {
        button = button.cursor_pointer().on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            call(&mut g.review_center);
            cx.notify();
        }));
    }
    button.into_any_element()
}

fn reason_button(index: u8, label: &'static str, pressed: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let h = if pressed { sk.btn * 0.97 } else { sk.btn };
    let mut button = div()
        .id(format!("rvc-reason-{index}"))
        .h(px(h))
        .pl(px(if sk.clean { 6. } else { 7. }))
        .pr(px(if sk.clean { 10. } else { 11. }))
        .rounded(px(sk.btn_r))
        .flex()
        .items_center()
        .gap(px(if sk.clean { 6. } else { 7. }))
        .text_size(px(13.))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(kbd(&format!("{}", index + 1), false, false, sk))
        .child(label);
    let clean = sk.clean;
    let edge = sk.high_edge;
    button = if pressed {
        button.bg(sk.high_bg).text_color(sk.high_fg).shadow(vec![inset(if clean { 0.5 } else { 1. }, edge)])
    } else {
        let drop = BoxShadow::new(px(0.), px(1.), rgba(0x0000000d).into()).blur_radius(px(2.));
        button
            .bg(sk.card)
            .text_color(if clean { sk.strong } else { sk.ink })
            .shadow(card_shadow(sk))
            .cursor_pointer()
            .hover(move |el| {
                if clean {
                    el.shadow(vec![inset(0.5, edge), drop])
                } else {
                    el.shadow(vec![inset(1., edge)])
                }
            })
    };
    button
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.review_center.reject_reason(index);
            cx.notify();
        }))
        .into_any_element()
}

fn cancel(sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id("rvc-cancel")
        .h(px(sk.btn))
        .px(px(8.))
        .rounded(px(if sk.clean { sk.btn_r } else { sk.btn_r - 2. }))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .line_height(px(sk.btn))
        .text_color(sk.muted)
        .cursor_pointer()
        .hover({
            let ink = sk.ink;
            move |el| el.text_color(ink)
        })
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.review_center.cancel();
            cx.notify();
        }))
        .child("Esc")
        .into_any_element()
}

fn kbd(label: &str, on_primary: bool, pill: bool, sk: &Skin) -> AnyElement {
    let h = sk.kbd;
    div()
        .min_w(px(h))
        .h(px(h))
        .px(px(4.))
        .rounded(px(if pill { sk.undo_btn_r } else { sk.kbd_r }))
        .bg(if on_primary { sk.kbd_on } else { sk.chip })
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(if sk.clean { 10. } else { 10.5 }))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if on_primary { sk.kbd_on_fg } else { sk.muted })
        .child(label.to_string())
        .into_any_element()
}

fn avatar(kind: super::mark::Logo, size: f32, radius: f32, glyph: f32, sk: &Skin) -> AnyElement {
    div()
        .size(px(size))
        .rounded(px(radius))
        .flex()
        .items_center()
        .justify_center()
        .bg(sk.card)
        .shadow(if sk.clean { card_shadow(sk) } else { avatar_shadow(sk) })
        .flex_shrink_0()
        .child(logo(kind, glyph, sk.ink))
        .into_any_element()
}

fn row_motion(state: &ReviewCenterState, id: Id, index: usize, leaving: Option<super::Ghost>, full: f32, ease: fn(f32) -> f32) -> (f32, f32, f32) {
    if let Some(ghost) = leaving {
        let age = state.wall.saturating_sub(ghost.at);
        if age < 180 {
            return (full, 1., 0.);
        }
        let t = ease(((age - 180) as f32 / 300.).clamp(0., 1.));
        return (full * (1. - t), (1. - t).max(0.001), 0.);
    }
    if let Some(born) = state.fresh(id) {
        if born < 520 {
            let t = ease((born as f32 / 520.).clamp(0., 1.));
            return ((full * t).max(0.), t.max(0.001), 0.);
        }
    }
    let age = state.cycle_age();
    let delay = (80 + index as u32 * 50).min(420);
    if age >= delay + 460 {
        (full, 1., 0.)
    } else if age <= delay {
        (full, 0.001, 6.)
    } else {
        let t = ease((age - delay) as f32 / 460.);
        (full, t.max(0.001), 6. * (1. - t))
    }
}

fn wash_opacity(age: u32, dur: f32) -> f32 {
    let u = (age as f32 / dur).clamp(0., 1.);
    if u <= 0.4 { 1. } else { 1. - (u - 0.4) / 0.6 }
}

fn shown_frac(state: &ReviewCenterState, ease: fn(f32) -> f32) -> f32 {
    let t = ease((state.wall.saturating_sub(state.frac_at) as f32 / 700.).clamp(0., 1.));
    state.frac_from + (state.frac_goal - state.frac_from) * t
}

fn gleam(width: f32, card: Hsla) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .h_full()
        .w(px(40.))
        .flex()
        .child(
            div().w(px(20.)).h_full().bg(linear_gradient(
                90.,
                linear_color_stop(card.opacity(0.), 0.),
                linear_color_stop(card, 1.),
            )),
        )
        .child(
            div().w(px(20.)).h_full().bg(linear_gradient(
                90.,
                linear_color_stop(card, 0.),
                linear_color_stop(card.opacity(0.), 1.),
            )),
        )
        .with_animation(
            "rvc-sweep",
            Animation::new(Duration::from_millis(1800)).repeat(),
            move |el, t| el.left(px(-40. + (width + 80.) * t)).opacity(0.7),
        )
        .into_any_element()
}

fn glow(mark: Hsla) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .right_0()
        .bottom_0()
        .w(px(18.))
        .bg(linear_gradient(90., linear_color_stop(mark.opacity(0.), 0.), linear_color_stop(mark, 1.)))
        .with_animation(
            "rvc-glow",
            Animation::new(Duration::from_millis(2200)).repeat(),
            |el, t| {
                let tri = if t < 0.5 { t * 2. } else { 2. - t * 2. };
                let eased = tri * tri * (3. - 2. * tri);
                el.opacity(0.25 + 0.45 * eased)
            },
        )
        .into_any_element()
}

