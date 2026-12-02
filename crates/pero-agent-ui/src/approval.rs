//! Approval Card, matching the affectUI preview for the newsletter send.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::look::Look;

const LINE: u32 = 0xecececff;
const INK: u32 = 0x171717ff;
const TEXT: u32 = 0x6b6b6bff;
const MUTED: u32 = 0x8a8a8aff;
const WHITE: u32 = 0xffffffff;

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

fn ring(spread: f32, color: u32, inset: bool) -> BoxShadow {
    let shadow = BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread));
    if inset { shadow.inset() } else { shadow }
}

fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![ring(1., LINE, true)]
    } else {
        vec![
            ring(1., LINE, false),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

fn glyph(data: &'static str, size: f32, color: u32) -> AnyElement {
    svg()
        .data(data.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(hue(color))
        .into_any_element()
}

pub(super) fn approval_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = gallery.look == Look::Clean;
    let phase = gallery.approval.phase;
    let always = gallery.approval.always;
    let mut shell = div()
        .w_full()
        .rounded(px(if clean { 16. } else { 20. }))
        .font_family("Inter");
    shell = if clean {
        shell.p(px(0.))
    } else {
        shell.p(px(4.)).bg(hue(0xf0f0f0ff))
    };
    let body = match phase {
        ApprovalPhase::Pending => pending(clean, always, cx),
        ApprovalPhase::Approved | ApprovalPhase::Denied => resolved(clean, phase, always),
    };
    let mut frame = div().w(px(420.)).font_family("Inter").child(shell.child(body));
    if phase != ApprovalPhase::Pending {
        frame = frame.child(replay(cx));
    }
    frame.into_any_element()
}

fn pending(clean: bool, always: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut card = div()
        .p(px(16.))
        .rounded(px(16.))
        .bg(hue(WHITE))
        .shadow(card_shadow(clean))
        .child(head(clean))
        .child(preview(clean));
    if clean {
        card.child(foot(true, always, cx)).into_any_element()
    } else {
        div()
            .child(card.child(always_toggle(always, 14., cx)))
            .child(foot(false, always, cx))
            .into_any_element()
    }
}

fn head(clean: bool) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .child(icon(clean))
        .child(titles())
        .child(risk(clean))
}

fn icon(clean: bool) -> impl IntoElement {
    let mut tile = div()
        .size(px(32.))
        .flex_shrink_0()
        .rounded(px(9.))
        .flex()
        .items_center()
        .justify_center()
        .shadow(vec![ring(1., LINE, true)]);
    if !clean {
        tile = tile.bg(hue(0xf4f4f4ff));
    }
    tile.child(glyph(MAIL, 16., INK))
}

fn titles() -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .pt(px(1.))
        .child(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight(550.))
                .text_color(hue(INK))
                .text_ellipsis()
                .child("Send campaign email"),
        )
        .child(
            div()
                .mt(px(1.))
                .text_size(px(13.))
                .line_height(px(18.))
                .text_color(hue(TEXT))
                .child("October product update · Newsletter"),
        )
}

fn risk(clean: bool) -> impl IntoElement {
    let mut badge = div()
        .mt(px(1.))
        .h(px(22.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .rounded(px(if clean { 6. } else { 999. }))
        .bg(hue(0xfbf5e2ff))
        .text_size(px(12.))
        .line_height(px(22.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(0x8f6c00ff));
    if clean {
        badge = badge.px(px(7.));
    } else {
        badge = badge.pl(px(8.)).pr(px(9.)).child(
            div()
                .size(px(6.))
                .flex_none()
                .rounded(px(3.))
                .bg(hue(0x8f6c00ff))
                .opacity(0.8),
        );
    }
    badge.child("Medium")
}

fn preview(clean: bool) -> impl IntoElement {
    let mut block = div().mt(px(14.)).flex().flex_col().gap(px(12.));
    block = if clean {
        block.pt(px(14.)).border_t_1().border_color(hue(LINE))
    } else {
        block
            .p(px(12.))
            .rounded(px(10.))
            .bg(hue(0xfafafaff))
            .shadow(vec![ring(1., LINE, true)])
    };
    block.child(people()).child(facts(clean))
}

fn people() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .min_w_0()
        .child(avatars())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w_0()
                .child(copy("Mia, Jonas, Sara, Alex", INK, false))
                .child(copy("+38 more", MUTED, true)),
        )
}

fn copy(text: &'static str, color: u32, fixed: bool) -> impl IntoElement {
    let mut line = div()
        .min_w_0()
        .text_size(px(13.))
        .line_height(px(18.85))
        .text_color(hue(color));
    if fixed {
        line = line.flex_none();
    }
    line.child(text)
}

fn avatars() -> impl IntoElement {
    const FACE: [u32; 4] = [0xede4f7ff, 0xe2eef7ff, 0xf6eadcff, 0xe2f1e8ff];
    div().flex().flex_none().children(
        ["M", "J", "S", "A"].into_iter().enumerate().map(|(index, letter)| {
            div()
                .ml(px(if index == 0 { 0. } else { -6. }))
                .size(px(24.))
                .rounded(px(12.))
                .bg(hue(FACE[index]))
                .shadow(vec![ring(2., 0xfafafaff, false)])
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(10.5))
                .line_height(px(24.))
                .font_weight(FontWeight(600.))
                .text_color(hue(0x3d3d3dff))
                .child(letter)
        }),
    )
}

fn facts(clean: bool) -> impl IntoElement {
    let mut grid = div().grid().grid_cols_max_content(2).gap_x(px(16.)).gap_y(px(6.));
    if clean {
        grid = grid.pt(px(2.));
    } else {
        grid = grid.pt(px(12.)).border_t_1().border_color(hue(LINE));
    }
    grid.child(fact("Subject", true))
        .child(fact("What's new in October", false))
        .child(fact("Send", true))
        .child(fact("Today, 9:00 AM", false))
}

fn fact(text: &'static str, label: bool) -> impl IntoElement {
    div()
        .min_w_0()
        .text_size(px(13.))
        .line_height(px(18.85))
        .text_color(hue(if label { MUTED } else { INK }))
        .child(text)
}

fn foot(clean: bool, always: bool, cx: &mut Context<Gallery>) -> impl IntoElement {
    let mut row = div().flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(6.));
    if clean {
        row = row
            .mt(px(16.))
            .pt(px(14.))
            .border_t_1()
            .border_color(hue(LINE))
            .child(always_toggle(always, 0., cx));
    } else {
        row = row.min_h(px(44.)).pt(px(6.)).pr(px(2.)).pb(px(2.)).pl(px(10.));
    }
    row.child(actions(cx))
}

fn always_toggle(always: bool, margin_top: f32, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .id("approval-always")
        .mt(px(margin_top))
        .flex()
        .items_start()
        .gap(px(8.))
        .min_w_0()
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| {
            this.approval.always = !this.approval.always;
            cx.notify();
        }))
        .child(check_box(always))
        .child(
            div()
                .min_w_0()
                .text_size(px(13.))
                .line_height(px(18.85))
                .text_color(hue(TEXT))
                .child("Always allow this action"),
        )
}

fn check_box(on: bool) -> impl IntoElement {
    let mut box_el = div()
        .mt(px(1.5))
        .size(px(16.))
        .flex_none()
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(if on { INK } else { WHITE }))
        .shadow(vec![ring(1., if on { INK } else { 0xd4d4d4ff }, true)]);
    if on {
        box_el = box_el.child(glyph(CHECK, 16., WHITE));
    } else {
        box_el = box_el.hover(|el| el.shadow(vec![ring(1., 0xb5b5b5ff, true)]));
    }
    box_el
}

fn actions(cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .ml_auto()
        .flex()
        .flex_wrap()
        .justify_end()
        .gap(px(4.))
        .min_w_0()
        .child(choice(false, "Deny", "Esc", cx))
        .child(choice(true, "Approve", "⌘↵", cx))
}

fn choice(
    approve: bool,
    label: &'static str,
    keys: &'static str,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let mut button = div()
        .h(px(34.))
        .pl(px(12.))
        .pr(px(8.))
        .rounded(px(10.))
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .text_size(px(13.))
        .line_height(px(34.))
        .font_weight(FontWeight::MEDIUM)
        .bg(hue(if approve { INK } else { 0x00000000 }))
        .text_color(hue(if approve { WHITE } else { INK }));
    if approve {
        button = button.shadow(vec![
            BoxShadow::new(px(0.), px(1.), hue(0x0000001f)).blur_radius(px(2.)),
        ]);
    }
    button
        .id(format!("approval-{label}"))
        .hover(move |el| el.bg(hue(if approve { 0x2e2e2eff } else { 0xe4e4e5ff })))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.approval.phase = if approve {
                ApprovalPhase::Approved
            } else {
                ApprovalPhase::Denied
            };
            cx.notify();
        }))
        .child(label)
        .child(kbd(approve, keys))
}

fn kbd(approve: bool, keys: &'static str) -> impl IntoElement {
    div()
        .min_w(px(20.))
        .h(px(20.))
        .px(px(5.))
        .rounded(px(6.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .text_size(px(11.))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .bg(hue(if approve { 0xffffff24 } else { 0x0000000e }))
        .text_color(hue(if approve { 0xffffffb8 } else { MUTED }))
        .child(keys)
}

fn resolved(clean: bool, phase: ApprovalPhase, always: bool) -> AnyElement {
    let approved = phase == ApprovalPhase::Approved;
    div()
        .min_h(px(48.))
        .py(px(12.))
        .px(px(14.))
        .rounded(px(16.))
        .bg(hue(WHITE))
        .shadow(card_shadow(clean))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(22.))
                .flex_none()
                .rounded(px(11.))
                .bg(hue(if approved { 0xe9f6eeff } else { 0xf2f2f2ff }))
                .flex()
                .items_center()
                .justify_center()
                .child(glyph(
                    if approved { OK } else { NO },
                    14.,
                    if approved { 0x1e8a4fff } else { TEXT },
                )),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(13.5))
                .line_height(px(19.575))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(INK))
                .text_ellipsis()
                .child("Send campaign email"),
        )
        .child(
            div()
                .flex_none()
                .text_size(px(13.))
                .line_height(px(18.85))
                .text_color(hue(MUTED))
                .child(if approved {
                    if always { "Approved · Always" } else { "Approved" }
                } else {
                    "Denied"
                }),
        )
        .into_any_element()
}

fn replay(cx: &mut Context<Gallery>) -> impl IntoElement {
    div().mt(px(14.)).flex().justify_center().child(
        div()
            .id("approval-replay")
            .px(px(10.))
            .py(px(4.))
            .rounded(px(8.))
            .flex()
            .items_center()
            .cursor_pointer()
            .font_family("Inter")
            .text_size(px(12.5))
            .line_height(px(18.125))
            .font_weight(FontWeight::NORMAL)
            .text_color(hue(MUTED))
            .hover(|el| el.text_color(hue(INK)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.approval.phase = ApprovalPhase::Pending;
                cx.notify();
            }))
            .child("Replay"),
    )
}

const MAIL: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6.5h16v11H4z"/><path d="m4.5 7 7.5 6 7.5-6"/></svg>"##;
const CHECK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8.3 6.8 11 12 5.2"/></svg>"##;
const OK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4.2 8.4 6.9 11 11.8 5.6"/></svg>"##;
const NO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M5.2 5.2 10.8 10.8M10.8 5.2 5.2 10.8"/></svg>"##;
