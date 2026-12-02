use gpui_kit::prelude::*;
use gpui_kit::*;

use super::skin::{Skin, hue, scope_shadow, soft_shadow};
use super::{
    PermissionAnswer, PermissionRequestEvent, PermissionRequestHandler, PermissionScope, Risk,
    Scope, click, ease_of, rise,
};

pub(super) fn answer(
    id: u32,
    answer: PermissionAnswer,
    skin: &Skin,
    on_event: &Option<PermissionRequestHandler>,
) -> AnyElement {
    let mut block = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .pt(px(12.))
        .px(px(if skin.clean { 16. } else { 8. }))
        .pb(px(if skin.clean { 16. } else { 8. }))
        .child(scopes(id, answer.scopes, answer.selected, skin, on_event));
    if skin.clean {
        block = block.border_t(px(0.5)).border_color(skin.line);
    }
    if let Some(hint) = answer.hint {
        block = block.child(
            div()
                .mt(px(-6.))
                .mx(px(if skin.clean { 0. } else { 4. }))
                .text_size(px(if skin.clean { 11. } else { 12. }))
                .line_height(px(16.))
                .text_color(skin.muted)
                .child(hint),
        );
    }
    block
        .child(buttons(
            id,
            answer.risk,
            answer.deny.text,
            answer.deny.shortcut,
            answer.allow.text,
            answer.allow.shortcut,
            skin,
            on_event,
        ))
        .into_any_element()
}

fn scopes(
    id: u32,
    scopes: Vec<PermissionScope>,
    selected: Scope,
    skin: &Skin,
    on_event: &Option<PermissionRequestHandler>,
) -> AnyElement {
    let mut row = div().flex().items_center();
    if skin.clean {
        row = row.gap(px(8.));
    } else {
        row = row.p(px(3.)).rounded(px(skin.scope_track_r)).bg(skin.track);
    }
    let mut buttons = Vec::new();
    for PermissionScope { scope, label } in scopes {
        let on = scope == selected;
        let h = skin.scope_h;
        let mut button = div()
            .id(format!("pr-scope-{id}-{}", scope_key(scope)))
            .flex_1()
            .h(px(h))
            .px(px(if skin.clean { 8. } else { 10. }))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(skin.scope_r))
            .text_size(px(skin.scope_font))
            .line_height(px(h))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .cursor_pointer()
            .on_click(click(
                on_event,
                PermissionRequestEvent::Choose { id, scope },
            ))
            .child(label);
        if on {
            button = button
                .bg(skin.card)
                .text_color(if skin.clean { skin.strong } else { skin.ink })
                .shadow(if skin.clean {
                    soft_shadow(true)
                } else {
                    scope_shadow()
                });
        } else if skin.clean {
            let ink = skin.ink;
            let hover_bg = hue(0x00000014);
            button = button
                .bg(skin.fill)
                .text_color(skin.text)
                .hover(move |el| el.bg(hover_bg).text_color(ink));
        } else {
            let ink = skin.ink;
            button = button
                .text_color(skin.muted)
                .hover(move |el| el.text_color(ink));
        }
        buttons.push(button.into_any_element());
    }
    row.children(buttons).into_any_element()
}

fn buttons(
    id: u32,
    risk: Risk,
    deny: String,
    deny_key: String,
    allow: String,
    allow_key: String,
    skin: &Skin,
    on_event: &Option<PermissionRequestHandler>,
) -> AnyElement {
    let mut row = div().flex().items_center().gap(px(8.));
    if skin.clean {
        row = row.justify_end();
    }
    row.child(action_button(
        format!("pr-deny-{id}"),
        deny,
        &deny_key,
        false,
        false,
        if skin.clean { 0. } else { 1. },
        skin,
        click(on_event, PermissionRequestEvent::Deny(id)),
    ))
    .child(action_button(
        format!("pr-allow-{id}"),
        allow,
        &allow_key,
        true,
        risk == Risk::Destructive,
        if skin.clean { 0. } else { 1.4 },
        skin,
        click(on_event, PermissionRequestEvent::Allow(id)),
    ))
    .into_any_element()
}

fn action_button(
    id: String,
    label: String,
    key: &str,
    primary: bool,
    danger: bool,
    grow: f32,
    skin: &Skin,
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let h = skin.btn_h;
    let mut button = div()
        .id(id.clone())
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .rounded(px(skin.btn_r))
        .text_size(px(skin.btn_font))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer();
    if skin.clean {
        button = button.pl(px(12.)).pr(px(8.));
    } else {
        button = button
            .px(px(14.))
            .flex_grow(grow)
            .flex_shrink(1.)
            .flex_basis(px(0.));
    }
    let (kbd_bg, kbd_fg) = if primary {
        button = button
            .bg(if danger { skin.danger_fg } else { skin.primary })
            .text_color(skin.on_primary)
            .hover(|el| el.opacity(0.88));
        (hue(0xffffff29), hue(0xffffffb8))
    } else {
        let hover = skin.deny_hover;
        button = button
            .bg(skin.card)
            .text_color(skin.ink)
            .shadow(soft_shadow(skin.clean))
            .hover(move |el| el.bg(hover));
        (if skin.clean { skin.fill } else { skin.chip }, skin.muted)
    };
    let text = div()
        .h(px(h))
        .flex()
        .items_center()
        .whitespace_nowrap()
        .line_height(px(h))
        .child(label.clone());
    let text = if primary {
        rise(
            text,
            format!("{id}-{}", label.replace(' ', "-")),
            220,
            2.,
            ease_of(skin.clean),
        )
    } else {
        text.into_any_element()
    };
    let kh = skin.kbd_h;
    button
        .on_click(click)
        .child(text)
        .child(
            div()
                .min_w(px(if skin.clean { 18. } else { 20. }))
                .h(px(kh))
                .px(px(if skin.clean { 4. } else { 5. }))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(skin.kbd_r))
                .bg(kbd_bg)
                .text_color(kbd_fg)
                .text_size(px(skin.kbd_font))
                .line_height(px(kh))
                .font_weight(FontWeight::MEDIUM)
                .child(key.to_string()),
        )
        .into_any_element()
}

fn scope_key(scope: Scope) -> &'static str {
    match scope {
        Scope::Once => "once",
        Scope::Timed => "timed",
        Scope::Always => "always",
    }
}
