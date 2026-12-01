//! Approval Card, matching the affectUI preview for the newsletter send.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ApprovalPhase {
    Pending,
    Approved,
    Denied,
}

pub(super) struct ApprovalState {
    pub(super) phase: ApprovalPhase,
    always: bool,
}

impl ApprovalState {
    pub(super) fn new() -> Self {
        Self {
            phase: ApprovalPhase::Pending,
            always: false,
        }
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn approval_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let phase = gallery.approval.phase;
    let always = gallery.approval.always;
    div()
        .w(px(460.))
        .p(px(4.))
        .rounded(px(20.))
        .bg(hue(0xf0f0f0ff))
        .font_family("Inter")
        .child(match phase {
            ApprovalPhase::Pending => pending(always, cx).into_any_element(),
            ApprovalPhase::Approved | ApprovalPhase::Denied => resolved(phase, always, cx),
        })
        .into_any_element()
}

fn pending(always: bool, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .p(px(16.))
        .rounded(px(16.))
        .bg(hue(0xffffffff))
        .border_1()
        .border_color(hue(0xecececff))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.))
                .child(
                    div()
                        .size(px(32.))
                        .rounded(px(9.))
                        .border_1()
                        .border_color(hue(0xecececff))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(14.))
                        .text_color(hue(0x171717ff))
                        .child("✉"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(hue(0x171717ff))
                                .text_ellipsis()
                                .child("Send campaign email"),
                        )
                        .child(
                            div()
                                .mt(px(1.))
                                .text_size(px(13.))
                                .text_color(hue(0x6b6b6bff))
                                .child("October product update · Newsletter"),
                        ),
                )
                .child(
                    div()
                        .h(px(22.))
                        .px(px(7.))
                        .rounded(px(6.))
                        .bg(hue(0xfbf5e2ff))
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(hue(0x8f6c00ff))
                        .flex()
                        .items_center()
                        .child("Medium"),
                ),
        )
        .child(
            div()
                .mt(px(14.))
                .pt(px(14.))
                .border_t_1()
                .border_color(hue(0xecececff))
                .child(detail("Subject", "What's new in October"))
                .child(detail("Send", "Today, 9:00 AM"))
                .child(
                    div()
                        .mt(px(12.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(avatars())
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(hue(0x171717ff))
                                .child("Mia, Jonas, Sara, Alex"),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(hue(0x8a8a8aff))
                                .child("+38 more"),
                        ),
                ),
        )
        .child(
            div()
                .mt(px(16.))
                .pt(px(14.))
                .border_t_1()
                .border_color(hue(0xecececff))
                .flex()
                .items_center()
                .child(
                    div()
                        .id("approval-always")
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.approval.always = !this.approval.always;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .size(px(16.))
                                .rounded(px(4.))
                                .border_1()
                                .border_color(hue(if always { 0x171717ff } else { 0xd4d4d4ff }))
                                .bg(if always {
                                    hue(0x171717ff)
                                } else {
                                    hue(0xffffffff)
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(10.))
                                .text_color(hue(0xffffffff))
                                .child(if always { "✓" } else { "" }),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(hue(0x6b6b6bff))
                                .child("Always allow this action"),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_end()
                        .gap(px(4.))
                        .child(choice(false, "Deny", "Esc", cx))
                        .child(choice(true, "Approve", "⌘↵", cx)),
                ),
        )
}

fn detail(label: &'static str, value: &'static str) -> impl IntoElement {
    div()
        .flex()
        .gap(px(16.))
        .mt(px(6.))
        .child(
            div()
                .w(px(72.))
                .text_size(px(13.))
                .text_color(hue(0x8a8a8aff))
                .child(label),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(hue(0x171717ff))
                .child(value),
        )
}

fn avatars() -> impl IntoElement {
    div().flex().children(
        ["M", "J", "S", "A"]
            .into_iter()
            .enumerate()
            .map(|(index, letter)| {
                div()
                    .ml(px(if index == 0 { 0. } else { -6. }))
                    .size(px(22.))
                    .rounded(px(11.))
                    .bg(hue(0xf4f4f4ff))
                    .border_1()
                    .border_color(hue(0xffffffff))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(10.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(hue(0x171717ff))
                    .child(letter)
            }),
    )
}

fn choice(
    approve: bool,
    label: &'static str,
    keys: &'static str,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    div()
        .id(format!("approval-{label}"))
        .h(px(34.))
        .px(px(12.))
        .rounded(px(10.))
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .bg(if approve {
            hue(0x171717ff)
        } else {
            hue(0x00000000)
        })
        .text_color(if approve {
            hue(0xffffffff)
        } else {
            hue(0x171717ff)
        })
        .hover(|el| el.opacity(0.85))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.approval.phase = if approve {
                ApprovalPhase::Approved
            } else {
                ApprovalPhase::Denied
            };
            cx.notify();
        }))
        .child(label)
        .child(
            div()
                .h(px(20.))
                .px(px(5.))
                .rounded(px(6.))
                .bg(if approve {
                    hue(0xffffff24)
                } else {
                    hue(0x0000000e)
                })
                .text_size(px(11.))
                .text_color(if approve {
                    hue(0xffffffb8)
                } else {
                    hue(0x8a8a8aff)
                })
                .flex()
                .items_center()
                .child(keys),
        )
}

fn resolved(phase: ApprovalPhase, always: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let approved = phase == ApprovalPhase::Approved;
    div()
        .h(px(52.))
        .px(px(14.))
        .rounded(px(16.))
        .bg(hue(0xffffffff))
        .border_1()
        .border_color(hue(0xecececff))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(22.))
                .rounded(px(11.))
                .bg(if approved {
                    hue(0xe9f6eeff)
                } else {
                    hue(0xf2f2f2ff)
                })
                .text_color(if approved {
                    hue(0x1e8a4fff)
                } else {
                    hue(0x6b6b6bff)
                })
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .child(if approved { "✓" } else { "✕" }),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(0x171717ff))
                .child("Send campaign email"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(hue(0x6b6b6bff))
                .child(if approved {
                    if always {
                        "Approved · Always"
                    } else {
                        "Approved"
                    }
                } else {
                    "Denied"
                }),
        )
        .child(
            div()
                .id("approval-replay")
                .h(px(28.))
                .px(px(10.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(0x171717ff))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.approval.phase = ApprovalPhase::Pending;
                    cx.notify();
                }))
                .child("Replay"),
        )
        .into_any_element()
}
