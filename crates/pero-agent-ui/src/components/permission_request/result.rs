use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::skin::{Skin, nums, soft_shadow};
use super::{PermissionRequestEvent, PermissionRequestHandler, PermissionResult, click, ease_of};

pub(super) fn result_row(
    id: u32,
    stamp: u32,
    verdict: PermissionResult,
    skin: &Skin,
    on_event: &Option<PermissionRequestHandler>,
) -> Stateful<Div> {
    let head_color = if skin.clean { skin.strong } else { skin.ink };
    let mut row = div()
        .id(format!("pr-status-{id}"))
        .relative()
        .min_h(px(if skin.clean { 56. } else { 60. }))
        .pt(px(10.))
        .pb(px(10.))
        .pl(px(16.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(if skin.clean { 10. } else { 12. }));
    if !skin.clean {
        row = row
            .overflow_hidden()
            .rounded(px(skin.card_r))
            .bg(skin.card)
            .shadow(soft_shadow(false));
    }
    row = row
        .child(pop_icon(
            verdict.icon,
            skin.icon_slot,
            skin.clean,
            format!("pr-pop-{id}-{stamp}"),
        ))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(20.))
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .child(clip(
                            verdict.head,
                            skin.font,
                            20.,
                            head_color,
                            skin.bold,
                            false,
                        ))
                        .child(clip(
                            verdict.action_suffix,
                            skin.font,
                            20.,
                            skin.muted,
                            FontWeight::NORMAL,
                            true,
                        )),
                )
                .child(
                    clip(
                        verdict.note,
                        skin.note,
                        skin.note_lh,
                        skin.muted,
                        FontWeight::NORMAL,
                        true,
                    )
                    .font_features(nums()),
                ),
        )
        .child(ghost(id, verdict.button, skin, on_event));
    if let Some(frac) = verdict.drain {
        row = row.child(drain(frac, skin));
    }
    row
}

fn clip(text: String, size: f32, h: f32, color: Hsla, weight: FontWeight, ellipsis: bool) -> Div {
    let line = div()
        .h(px(h))
        .min_w(px(0.))
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(h))
        .text_color(color)
        .font_weight(weight)
        .child(text);
    if ellipsis {
        line.flex_1().text_ellipsis()
    } else {
        line.flex_shrink_0()
    }
}

fn ghost(
    id: u32,
    label: String,
    skin: &Skin,
    on_event: &Option<PermissionRequestHandler>,
) -> AnyElement {
    let h = skin.ghost_h;
    let mut button = div()
        .id(format!("pr-clear-{id}"))
        .h(px(h))
        .px(px(if skin.clean { 10. } else { 12. }))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(skin.ghost_r))
        .text_size(px(skin.ghost_font))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(click(on_event, PermissionRequestEvent::Clear(id)))
        .child(label);
    if skin.clean {
        let fill = skin.fill;
        let ink = skin.ink;
        button = button
            .text_color(skin.text)
            .hover(move |el| el.bg(fill).text_color(ink));
    } else {
        let line = skin.line;
        button = button
            .bg(skin.chip)
            .text_color(skin.ink)
            .hover(move |el| el.bg(line));
    }
    button.into_any_element()
}

fn drain(frac: f32, skin: &Skin) -> AnyElement {
    let frac = frac.clamp(0., 1.);
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .bottom(px(0.))
        .h(px(if skin.clean { 2. } else { 3. }))
        .flex()
        .bg(if skin.clean { skin.wash } else { skin.chip })
        .child(
            div()
                .h_full()
                .flex_grow(frac)
                .bg(skin.ok)
                .opacity(if skin.clean { 0.7 } else { 0.6 }),
        )
        .child(div().h_full().flex_grow((1. - frac).max(0.)))
        .into_any_element()
}

fn pop_icon(icon: AnyElement, slot: f32, clean: bool, id: String) -> AnyElement {
    div()
        .relative()
        .size(px(slot))
        .flex_shrink_0()
        .child(div().absolute().child(icon).with_animation(
            id,
            Animation::new(Duration::from_millis(360)),
            move |el, t| {
                let (scale, opacity) = pop_frame(ease_of(clean)(t));
                let side = (slot * scale).max(1.);
                let inset = (slot - side) * 0.5;
                el.left(px(inset))
                    .top(px(inset))
                    .size(px(side))
                    .opacity(opacity.max(0.001))
            },
        ))
        .into_any_element()
}

fn pop_frame(u: f32) -> (f32, f32) {
    if u <= 0.6 {
        let k = u / 0.6;
        (0.5 + 0.62 * k, k)
    } else {
        let k = ((u - 0.6) / 0.4).clamp(0., 1.);
        (1.12 - 0.12 * k, 1.)
    }
}
