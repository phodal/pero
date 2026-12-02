//! Keep the existing Host approval next to its tool; retain a fallback for early requests.
use crate::panel::ChatPanel;
use gpui_kit::{
    component::{Icon, button::*},
    prelude::*,
    *,
};
use pero_agent_ui::{
    PERMISSION_ACTION_HEIGHT, PERMISSION_ACTION_RADIUS, PERMISSION_CARD_RADIUS,
    PERMISSION_CARD_WIDTH, PermissionRequestHeading, PermissionRequestLayout, PermissionSurface,
    permission_action_face,
};
use pero_theme::{Chrome, TYPE_BODY, TYPE_CAPTION, feedback_actions};
use serde_json::json;

pub(crate) enum ApprovalPlacement<'a> {
    Thread,
    Tool(&'a str),
    ExpandedResult,
}

impl ChatPanel {
    pub(crate) fn approval(
        &self,
        thread: &str,
        placement: ApprovalPlacement<'_>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chats.iter().find(|chat| chat.id == thread)?;
        let permission = chat.permission.as_ref()?;
        // An early request may name a tool from an older turn. Keep that
        // request at the conversation footer instead of hiding it in history.
        let target = permission["toolCall"]["toolCallId"].as_str().filter(|target| {
            chat.timeline.iter().rev().take_while(|item| {
                !matches!(item, crate::conversation::StreamItem::Message(index) if chat.messages[*index].role == "user")
            }).any(|item| {
                matches!(item, crate::conversation::StreamItem::Tool(index) if chat.tools[*index].id == *target)
            })
        });
        if !match placement {
            ApprovalPlacement::Thread => target.is_none(),
            ApprovalPlacement::Tool(tool) => target == Some(tool),
            ApprovalPlacement::ExpandedResult => true,
        } {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let p = chrome.palette;
        let request = permission["permission_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let options = permission["options"].as_array().into_iter().flatten();
        // Only a single-use grant gets emphasis; persistent grants stay secondary.
        let primary = options
            .clone()
            .position(|option| option["kind"].as_str() == Some("allow_once"));
        let surface = PermissionSurface {
            background: if chrome.dark {
                p.surface_muted
            } else {
                p.surface
            },
            outline: p.border,
            shadow: black().opacity(if chrome.dark { 0.35 } else { 0.10 }),
        };
        let mark = PermissionSurface {
            background: if chrome.dark {
                p.surface
            } else {
                p.surface_muted
            },
            ..surface
        }
        .mark(
            Icon::default()
                .path("icons/shield.svg")
                .text_color(p.text)
                .size(px(16.))
                .into_any_element(),
        );
        let status = div()
            .text_size(chrome.text(TYPE_CAPTION))
            .text_color(p.text_muted)
            .child(self.t("chat.permission"))
            .into_any_element();
        let heading = match placement {
            ApprovalPlacement::Tool(_) => PermissionRequestHeading {
                label: status,
                detail: None,
                gap: px(2.),
            },
            _ => PermissionRequestHeading {
                label: div()
                    .whitespace_normal()
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.3))
                    .child(crate::tool_ui::display_tool_title(
                        permission["toolCall"]["title"].as_str().unwrap_or_default(),
                    ))
                    .into_any_element(),
                detail: Some(status),
                gap: px(2.),
            },
        };
        let content = div()
            .id("permission-status")
            .role(Role::Status)
            .flex()
            .items_start()
            .when(matches!(placement, ApprovalPlacement::Tool(_)), |el| {
                el.items_center()
            })
            .gap(px(10.))
            .px(px(16.))
            .py(px(12.))
            .child(mark)
            .child(div().flex_1().min_w_0().child(heading));
        let actions = options.enumerate().map(|(i, option)| {
            let option_id = option["optionId"].as_str().unwrap_or_default().to_owned();
            let label = option["name"].as_str().unwrap_or("Allow").to_owned();
            let thread = thread.to_owned();
            let request = request.clone();
            let emphasized = primary == Some(i);
            let (fill, ink, hover, pressed) = match (emphasized, chrome.dark) {
                (true, false) => (p.text, p.surface, p.text_muted, p.text),
                (true, true) => (p.surface_pressed, p.text, p.surface_hover, p.surface_pressed),
                (false, _) => (p.surface, p.text, p.surface_hover, p.surface_pressed),
            };
            let button = Button::new(("permission", i))
                .custom(
                    ButtonCustomVariant::new(cx)
                        .color(fill)
                        .foreground(ink)
                        .hover(hover)
                        .active(pressed),
                )
                .label(label.clone())
                .h(chrome.control(PERMISSION_ACTION_HEIGHT))
                .px(px(10.))
                .text_size(chrome.text(TYPE_BODY));
            permission_action_face(button, fill, ink, px(PERMISSION_ACTION_RADIUS))
                .when(!emphasized, |button| button.shadow(surface.shadows()))
                .min_w_0()
                .max_w_full()
                .tooltip(label)
                .relative()
                .children(chat.permission_bounds.get(i).map(|bounds| bounds.probe()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.command(json!({"action":"permission","thread_id":thread,"request_id":request,"option_id":option_id}), cx);
                    if let Some(chat) = this.chats.iter_mut().find(|chat| chat.id == thread) {
                        chat.permission = None;
                    }
                    cx.notify();
                }))
                .into_any_element()
        });
        let card = surface
            .paint(div(), px(PERMISSION_CARD_RADIUS))
            .text_color(p.text)
            .text_size(chrome.text(TYPE_BODY))
            .child(PermissionRequestLayout {
                content: content.into_any_element(),
                actions: feedback_actions(actions, chrome)
                    .justify_end()
                    .px(px(16.))
                    .py(px(10.))
                    .into_any_element(),
                divider: Some((px(0.5), p.border)),
            });
        Some(
            div()
                .w_full()
                .max_w(px(PERMISSION_CARD_WIDTH + 16.))
                .min_w_0()
                .mx_auto()
                .my(px(8.))
                .px(px(8.))
                .child(card)
                .into_any_element(),
        )
    }
}
