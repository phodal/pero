use gpui_kit::prelude::*;
use gpui_kit::*;
use pero_agent_ui::{PermissionRequestHeading, PermissionRequestLayout};

use super::answer;
use super::skin::{Skin, avatar_shadow, clean_surface, nums, soft_shadow};
use super::{
    PermissionHeading, PermissionItems, PermissionMetadata, PermissionPrompt,
    PermissionRequestEvent, PermissionRequestHandler, PermissionRow, Risk, click, ease_of,
    rise_later,
};

pub(super) fn ask_panel(
    id: u32,
    stamp: u32,
    request: PermissionPrompt,
    skin: &Skin,
    on_event: &Option<PermissionRequestHandler>,
) -> Div {
    let mut body = div()
        .flex()
        .flex_col()
        .child(head(request.heading, skin))
        .child(why(request.reason, skin))
        .child(preview(id, stamp, request.items, skin, on_event));
    if !skin.clean {
        body = body
            .rounded(px(skin.card_r))
            .bg(skin.card)
            .shadow(soft_shadow(false));
    }
    div().child(PermissionRequestLayout {
        content: body.into_any_element(),
        actions: answer::answer(id, request.answer, skin, on_event),
        divider: skin.clean.then_some((px(0.5), skin.line)),
    })
}

fn head(request: PermissionHeading, skin: &Skin) -> AnyElement {
    let PermissionHeading {
        name,
        action,
        title_link,
        detail,
        risk,
        risk_label,
        avatar: avatar_mark,
        tool,
        badge,
    } = request;
    let subtitle = div()
        .h(px(skin.sub_lh))
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(5.))
        .child(tool)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h(px(skin.sub_lh))
                .flex()
                .items_center()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(skin.sub))
                .line_height(px(skin.sub_lh))
                .text_color(skin.muted)
                .child(detail),
        );
    div()
        .pt(px(skin.head_top))
        .pl(px(skin.head_left))
        .pr(px(skin.head_right))
        .flex()
        .items_center()
        .gap(px(skin.head_gap))
        .child(avatar(avatar_mark, skin))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(PermissionRequestHeading {
                    label: title(name, action, title_link, skin),
                    detail: Some(subtitle.into_any_element()),
                    gap: px(0.),
                }),
        )
        .child(risk_badge(risk, risk_label, badge, skin))
        .into_any_element()
}

fn avatar(mark: AnyElement, skin: &Skin) -> AnyElement {
    if skin.clean {
        return clean_surface(skin.card).mark(mark);
    }
    div()
        .size(px(skin.avatar))
        .flex_shrink_0()
        .rounded(px(skin.avatar_r))
        .bg(skin.card)
        .shadow(avatar_shadow(skin.clean))
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .child(mark)
        .into_any_element()
}

fn title(name: String, action: String, title_link: String, skin: &Skin) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .child(bold(name, skin))
        .child(title_link)
        .child(bold(action, skin))
        .into_any_element()
}

fn bold(text: String, skin: &Skin) -> AnyElement {
    div()
        .h(px(20.))
        .flex()
        .items_center()
        .font_weight(skin.bold)
        .text_color(skin.strong)
        .line_height(px(20.))
        .child(text)
        .into_any_element()
}

fn why(reason: String, skin: &Skin) -> AnyElement {
    div()
        .mt(px(12.))
        .ml(px(skin.why_left))
        .mr(px(16.))
        .pl(px(10.))
        .border_l(px(2.))
        .border_color(if skin.clean { skin.fill } else { skin.line })
        .text_size(px(skin.why))
        .line_height(px(skin.why_lh))
        .text_color(skin.text)
        .whitespace_normal()
        .child(reason)
        .into_any_element()
}

fn preview(
    id: u32,
    stamp: u32,
    items: PermissionItems,
    skin: &Skin,
    on_event: &Option<PermissionRequestHandler>,
) -> AnyElement {
    let PermissionItems {
        heading,
        total,
        rows,
        expanded,
        disclosure,
    } = items;
    let mut list = div().id(format!("pr-list-{id}-{stamp}")).flex().flex_col();
    if expanded {
        list = list.max_h(px(320.)).overflow_y_scroll();
    }
    let mut items = Vec::new();
    for (i, row) in rows.into_iter().enumerate() {
        let delay = (i.min(12) as u64) * 40;
        items.push(rise_later(
            item_row(row, skin),
            format!("pr-item-{id}-{stamp}-{i}"),
            260,
            delay,
            3.,
            ease_of(skin.clean),
        ));
    }
    let mut block = div()
        .mt(px(14.))
        .pt(px(12.))
        .px(px(if skin.clean { 10. } else { 8. }))
        .pb(px(if skin.clean { 4. } else { 6. }))
        .border_t(px(if skin.clean { 0.5 } else { 1. }))
        .border_color(skin.line)
        .child(preview_label(heading, total, skin))
        .child(list.children(items));
    if let Some(label) = disclosure {
        let h = skin.label_lh + 4.;
        block = block.child(
            div()
                .id(format!("pr-more-{id}"))
                .ml(px(if skin.clean { 32. } else { 34. }))
                .mb(px(if skin.clean { 4. } else { 6. }))
                .h(px(h))
                .flex()
                .items_center()
                .text_size(px(skin.label))
                .line_height(px(h))
                .font_weight(if skin.clean {
                    FontWeight::NORMAL
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(skin.muted)
                .cursor_pointer()
                .hover({
                    let ink = skin.ink;
                    move |el| el.text_color(ink)
                })
                .on_click(click(on_event, PermissionRequestEvent::ToggleDetails(id)))
                .child(label),
        );
    }
    block.into_any_element()
}

fn preview_label(title: String, total: usize, skin: &Skin) -> AnyElement {
    div()
        .mx(px(if skin.clean { 6. } else { 8. }))
        .mb(px(4.))
        .h(px(skin.label_lh))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(skin.label))
        .line_height(px(skin.label_lh))
        .font_weight(if skin.clean {
            FontWeight::NORMAL
        } else {
            FontWeight::MEDIUM
        })
        .text_color(skin.muted)
        .child(title)
        .child(count_badge(total, skin))
        .into_any_element()
}

fn count_badge(total: usize, skin: &Skin) -> AnyElement {
    let mut badge = div()
        .min_w(px(skin.count_h))
        .h(px(skin.count_h))
        .px(px(if skin.clean { 4. } else { 5. }))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(skin.count_r))
        .text_size(px(skin.count))
        .line_height(px(skin.count_h))
        .text_color(skin.text)
        .font_features(nums())
        .child(total.to_string());
    if skin.clean {
        badge = badge
            .bg(skin.card)
            .font_weight(FontWeight::MEDIUM)
            .shadow(soft_shadow(true));
    } else {
        badge = badge.bg(skin.chip);
    }
    badge.into_any_element()
}

fn item_row(row: PermissionRow, skin: &Skin) -> Div {
    let PermissionRow { label, meta, icon } = row;
    let h = skin.item_h;
    let mut row = div()
        .h(px(h))
        .px(px(if skin.clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(skin.item_r))
        .child(icon)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h(px(h))
                .flex()
                .items_center()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(skin.item))
                .line_height(px(h))
                .text_color(skin.ink)
                .child(label),
        );
    if !matches!(meta, PermissionMetadata::None) {
        row = row.child(meta_el(meta, skin));
    }
    row
}

fn meta_el(meta: PermissionMetadata, skin: &Skin) -> AnyElement {
    let h = skin.item_h;
    match meta {
        PermissionMetadata::None => div().into_any_element(),
        PermissionMetadata::Text(text) => meta_span(&text, skin.muted, skin.meta, h),
        PermissionMetadata::Diff { add, del } => div()
            .h(px(h))
            .flex()
            .items_center()
            .gap(px(4.))
            .font_features(nums())
            .child(meta_span(&format!("+{add}"), skin.ok, skin.meta, h))
            .child(meta_span(
                &format!("\u{2212}{del}"),
                skin.danger_fg,
                skin.meta,
                h,
            ))
            .into_any_element(),
    }
}

fn meta_span(text: &str, color: Hsla, size: f32, h: f32) -> AnyElement {
    div()
        .h(px(h))
        .flex()
        .items_center()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(h))
        .text_color(color)
        .font_features(nums())
        .child(text.to_string())
        .into_any_element()
}

fn risk_badge(risk: Risk, label: String, badge: AnyElement, skin: &Skin) -> AnyElement {
    let (bg, fg) = match risk {
        Risk::Risky => (skin.warn_bg, skin.warn_fg),
        Risk::Destructive => (skin.danger_bg, skin.danger_fg),
    };
    let h = skin.risk_h;
    div()
        .h(px(h))
        .mt(px(1.))
        .pl(px(if skin.clean { 4. } else { 6. }))
        .pr(px(if skin.clean { 6. } else { 8. }))
        .flex_shrink_0()
        .self_start()
        .flex()
        .items_center()
        .gap(px(if skin.clean { 3. } else { 4. }))
        .rounded(px(skin.risk_r))
        .bg(bg)
        .text_size(px(skin.risk_font))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(badge)
        .child(label)
        .into_any_element()
}
