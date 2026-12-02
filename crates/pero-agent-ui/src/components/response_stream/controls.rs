use gpui_kit::prelude::*;
use gpui_kit::*;

use super::skin::{Skin, face_hover, face_shadow, inset_ring, nums};
use super::{
    ResponseChip, ResponseChipTone, ResponseControl, ResponseFooter, ResponseHandler, click,
};

pub(super) fn chips(
    chips: Vec<ResponseChip>,
    sk: &Skin,
    on_event: &Option<ResponseHandler>,
) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.))
        .children(chips.into_iter().map(|item| chip(item, sk, on_event)))
        .into_any_element()
}

fn chip(chip: ResponseChip, sk: &Skin, on_event: &Option<ResponseHandler>) -> AnyElement {
    let (fg, bg) = match chip.tone {
        ResponseChipTone::Steer => (sk.blue, sk.blue_bg),
        ResponseChipTone::Next => (sk.text, sk.fill),
    };
    let u = chip.opacity;
    let wash = sk.wash;
    div()
        .w_full()
        .h(px(sk.chip_h))
        .pl(px(sk.chip_pl))
        .pr(px(sk.chip_pr))
        .rounded(px(sk.chip_r))
        .flex()
        .items_center()
        .gap(px(8.))
        .bg(sk.card)
        .shadow(face_shadow(sk.clean))
        .opacity(u)
        .top(px((1. - u) * 4.))
        .child(chip.mark)
        .child(pill(sk, chip.label, fg, bg, None))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.font))
                .line_height(px(sk.chip_h))
                .text_color(sk.text)
                .child(chip.text),
        )
        .child(
            div()
                .id(chip.event.id())
                .size(px(sk.x))
                .rounded(px(sk.x_r))
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |el| el.bg(wash))
                .on_click(click(on_event, chip.event, true))
                .child(chip.close),
        )
        .into_any_element()
}

fn pill(
    sk: &Skin,
    label: SharedString,
    fg: Hsla,
    bg: Hsla,
    mark: Option<AnyElement>,
) -> AnyElement {
    let mut badge = div()
        .h(px(sk.badge_h))
        .px(px(sk.badge_px))
        .rounded(px(sk.badge_r))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(4.))
        .bg(bg);
    if let Some(mark) = mark {
        badge = badge.child(mark);
    }
    badge
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(sk.badge_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .whitespace_nowrap()
                .child(label),
        )
        .into_any_element()
}

pub(super) fn footer(
    footer: ResponseFooter,
    sk: &Skin,
    on_event: &Option<ResponseHandler>,
) -> AnyElement {
    let mut row = div()
        .mt(px(sk.foot_mt))
        .pl(px(24.))
        .min_h(px(sk.foot_h))
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.));
    if let Some(failure) = footer.failure {
        row = row.child(pill(
            sk,
            failure.label,
            sk.red,
            sk.red_bg,
            Some(failure.mark),
        ));
    }
    row = row.children(
        footer
            .controls
            .into_iter()
            .map(|item| control(item, sk, on_event)),
    );
    if let Some(meta) = footer.metadata {
        row = row.child(
            div()
                .ml(px(6.))
                .text_size(px(12.))
                .line_height(px(sk.foot_h))
                .text_color(sk.muted)
                .font_features(nums())
                .whitespace_nowrap()
                .child(meta),
        );
    }
    row.into_any_element()
}

fn control(control: ResponseControl, sk: &Skin, on_event: &Option<ResponseHandler>) -> AnyElement {
    let ResponseControl {
        event,
        label,
        shortcut,
        mark,
    } = control;
    let mut btn = div().id(event.id()).flex().items_center().cursor_pointer();
    if label.is_none() {
        let wash = sk.wash;
        btn = btn
            .size(px(sk.icon_btn))
            .rounded(px(sk.icon_r))
            .justify_center()
            .hover(move |el| el.bg(wash))
            .child(mark);
    } else {
        let clean = sk.clean;
        let h = sk.btn_h;
        btn = btn
            .h(px(h))
            .pl(px(sk.btn_pl))
            .pr(px(sk.btn_pr))
            .gap(px(6.))
            .rounded(px(sk.btn_r))
            .bg(sk.card)
            .shadow(face_shadow(clean))
            .hover(move |el| el.shadow(face_hover(clean)))
            .child(mark)
            .child(
                div()
                    .text_size(px(13.))
                    .line_height(px(h))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(sk.strong)
                    .whitespace_nowrap()
                    .child(label.unwrap_or_default()),
            );
        if let Some(key) = shortcut {
            btn = btn.child(kbd_el(sk, key));
        }
    }
    btn.on_click(click(on_event, event, true))
        .into_any_element()
}

fn kbd_el(sk: &Skin, label: SharedString) -> AnyElement {
    let spread = if sk.clean { 0.5 } else { 1. };
    div()
        .h(px(18.))
        .px(px(sk.kbd_px))
        .rounded(px(sk.kbd_r))
        .flex()
        .items_center()
        .bg(sk.wash)
        .shadow(vec![inset_ring(spread, sk.line)])
        .text_size(px(11.))
        .line_height(px(18.))
        .text_color(sk.muted)
        .child(label)
        .into_any_element()
}
