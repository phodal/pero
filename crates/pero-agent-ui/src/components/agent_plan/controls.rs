//! Footer and action controls for Agent Plan.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::marks::{
    card_shadow, ease_out, glyph, hue, icon_box, nums, rise, shade, spinner, sweep, Mark, Skin,
    CHECK_CLEAN, CHECK_DEFAULT,
};
use super::{AgentPlanEvent, PlanCopy, PlanEvents, PlanFooter, PlanFooterMode};

pub(super) fn foot(
    footer: &PlanFooter,
    copy: &PlanCopy,
    sk: &Skin,
    events: &PlanEvents,
) -> AnyElement {
    let clean = sk.clean;
    let phase = match footer.mode {
        PlanFooterMode::Draft => "draft",
        PlanFooterMode::Running => "running",
        PlanFooterMode::Failed => "failed",
        PlanFooterMode::Done => "done",
    };
    let body = if matches!(footer.mode, PlanFooterMode::Draft) {
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(12.))
                    .child(copy.reorder_hint),
            )
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .gap(px(8.))
                    .flex_none()
                    .child(cancel_btn(copy.cancel, sk, events))
                    .child(run_btn(copy.run, footer.can_run, sk, events)),
            )
            .into_any_element()
    } else {
        let mut row = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(status_line(footer, sk));
        if let Some(elapsed) = footer
            .elapsed
            .as_ref()
            .filter(|_| matches!(footer.mode, PlanFooterMode::Running))
        {
            row = row.child(
                div()
                    .ml_auto()
                    .pr(px(6.))
                    .text_color(if clean { sk.faint } else { sk.muted })
                    .whitespace_nowrap()
                    .font_features(nums())
                    .child(elapsed.clone()),
            );
        } else if matches!(footer.mode, PlanFooterMode::Done) {
            row = row.child(div().ml_auto().child(again_btn(copy.again, sk, events)));
        }
        row.into_any_element()
    };
    let mut bar = div()
        .min_h(px(if clean { 48. } else { 46. }))
        .pl(px(if clean { 16. } else { 12. }))
        .pr(px(if clean { 10. } else { 6. }))
        .flex()
        .items_center()
        .text_size(px(if clean { 12. } else { 12.5 }))
        .line_height(px(if clean { 16. } else { 20. }))
        .text_color(sk.muted);
    if clean {
        bar = bar.border_t(px(0.5)).border_color(sk.line);
    }
    bar.child(rise(format!("ap-foot-{phase}"), 320, 3., ease_out, body))
        .into_any_element()
}

fn status_line(footer: &PlanFooter, sk: &Skin) -> AnyElement {
    let clean = sk.clean;
    let icon = if matches!(footer.mode, PlanFooterMode::Running) {
        let mark = spinner(
            "foot",
            if clean { 1.4 } else { 1.7 },
            if clean { sk.accent } else { sk.ink },
        );
        if clean {
            div()
                .size(px(16.))
                .relative()
                .flex_none()
                .child(
                    div()
                        .absolute()
                        .top(px(1.))
                        .left(px(1.))
                        .size(px(14.))
                        .child(mark),
                )
                .into_any_element()
        } else {
            icon_box(13., mark)
        }
    } else if matches!(footer.mode, PlanFooterMode::Done) {
        if clean {
            icon_box(
                16.,
                glyph(
                    Mark::Seal {
                        r: 7.,
                        filled: true,
                        check: CHECK_CLEAN,
                    },
                    1.4,
                    sk.accent,
                    sk.on_accent,
                    footer.reveal,
                ),
            )
        } else {
            icon_box(
                13.,
                glyph(
                    Mark::Seal {
                        r: 6.5,
                        filled: false,
                        check: CHECK_DEFAULT,
                    },
                    1.5,
                    sk.ink,
                    sk.ink,
                    footer.reveal,
                ),
            )
        }
        .into_any_element()
    } else if clean {
        icon_box(
            16.,
            glyph(
                Mark::SealBang {
                    r: 7.,
                    filled: true,
                    y0: 4.8,
                    y1: 8.6,
                    dot: 11.2,
                },
                1.6,
                sk.red_bg,
                sk.red,
                1.,
            ),
        )
        .into_any_element()
    } else {
        icon_box(
            13.,
            glyph(
                Mark::SealBang {
                    r: 6.5,
                    filled: false,
                    y0: 4.9,
                    y1: 8.5,
                    dot: 11.,
                },
                1.5,
                sk.red,
                sk.red,
                1.,
            ),
        )
        .into_any_element()
    };
    let text_color = if matches!(footer.mode, PlanFooterMode::Failed) {
        sk.red
    } else if matches!(footer.mode, PlanFooterMode::Running) && clean {
        sk.muted
    } else {
        sk.ink
    };
    let text = if matches!(footer.mode, PlanFooterMode::Running) && clean {
        sweep(footer.label.clone(), sk.muted, sk.shine)
    } else {
        div()
            .whitespace_nowrap()
            .text_ellipsis()
            .overflow_hidden()
            .font_weight(if matches!(footer.mode, PlanFooterMode::Done) && clean {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .text_size(px(if clean { 13. } else { 12.5 }))
            .line_height(px(20.))
            .font_features(nums())
            .text_color(text_color)
            .child(footer.label.clone())
            .into_any_element()
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w(px(0.))
        .text_color(if matches!(footer.mode, PlanFooterMode::Failed) {
            sk.red
        } else {
            sk.ink
        })
        .child(icon)
        .child(text)
        .into_any_element()
}

fn run_btn(label: &'static str, enabled: bool, sk: &Skin, events: &PlanEvents) -> AnyElement {
    let clean = sk.clean;
    let mut btn = div()
        .id("plan-run")
        .h(px(if clean { 28. } else { 32. }))
        .pl(px(if clean { 10. } else { 13. }))
        .pr(px(if clean { 8. } else { 11. }))
        .rounded(px(if clean { 6. } else { 9. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .flex_none()
        .bg(sk.primary)
        .text_color(sk.on_primary)
        .text_size(px(13.))
        .line_height(px(if clean { 28. } else { 32. }))
        .font_weight(FontWeight::MEDIUM)
        .opacity(if enabled { 1. } else { 0.4 });
    if !clean {
        btn = btn.shadow(vec![shade(0., 1., 2., 0., hue(0x0000001f), false)]);
    }
    if enabled {
        btn = btn
            .cursor_pointer()
            .on_click(events.click(AgentPlanEvent::Run));
        btn = if clean {
            btn.hover(|el| el.bg(sk.primary_hover))
        } else {
            btn.hover(|el| el.opacity(0.88))
        };
    }
    btn.child(label)
        .child(icon_box(
            if clean { 16. } else { 12. },
            glyph(Mark::Play, 1., sk.on_primary, sk.on_primary, 1.),
        ))
        .into_any_element()
}

fn again_btn(label: &'static str, sk: &Skin, events: &PlanEvents) -> AnyElement {
    const HOVER_GROUP: &str = "plan-again";
    let clean = sk.clean;
    let icon = if clean {
        icon_box(16., glyph(Mark::Retry, 1.1, sk.icon, sk.icon, 1.))
    } else {
        div()
            .size(px(13.))
            .relative()
            .flex_none()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .group_hover(HOVER_GROUP, |el| el.opacity(0.))
                    .child(glyph(Mark::Retry, 1.6, sk.text, sk.icon, 1.)),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(0.)
                    .group_hover(HOVER_GROUP, |el| el.opacity(1.))
                    .child(glyph(Mark::Retry, 1.6, sk.ink, sk.icon, 1.)),
            )
            .into_any_element()
    };
    let mut btn = div()
        .id("plan-again")
        .group(HOVER_GROUP)
        .h(px(if clean { 28. } else { 32. }))
        .pl(px(if clean { 8. } else { 11. }))
        .pr(px(if clean { 10. } else { 11. }))
        .rounded(px(if clean { 6. } else { 9. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .text_size(px(13.))
        .line_height(px(if clean { 28. } else { 32. }))
        .font_weight(FontWeight::MEDIUM);
    btn = if clean {
        btn.bg(sk.card)
            .text_color(sk.strong)
            .shadow(card_shadow(sk))
            .hover(|el| el.bg(sk.raise))
    } else {
        btn.text_color(sk.text)
            .hover(|el| el.bg(sk.quiet_hover).text_color(sk.ink))
    };
    btn.on_click(events.click(AgentPlanEvent::Run))
        .child(icon)
        .child(label)
        .into_any_element()
}

fn cancel_btn(label: &'static str, sk: &Skin, events: &PlanEvents) -> AnyElement {
    let clean = sk.clean;
    let mut btn = div()
        .id("plan-cancel")
        .h(px(if clean { 28. } else { 32. }))
        .px(px(if clean { 10. } else { 11. }))
        .rounded(px(if clean { 6. } else { 9. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .text_size(px(13.))
        .line_height(px(if clean { 28. } else { 32. }))
        .font_weight(FontWeight::MEDIUM);
    btn = if clean {
        btn.bg(sk.card)
            .text_color(sk.strong)
            .shadow(card_shadow(sk))
            .hover(|el| el.bg(sk.raise))
    } else {
        btn.text_color(sk.text)
            .hover(|el| el.bg(sk.quiet_hover).text_color(sk.ink))
    };
    btn.on_click(events.click(AgentPlanEvent::Cancel))
        .child(label)
        .into_any_element()
}

pub(super) fn retry_btn(id: u32, label: &str, sk: &Skin, events: &PlanEvents) -> AnyElement {
    let clean = sk.clean;
    let icon = icon_box(
        if clean { 16. } else { 13. },
        glyph(
            Mark::Retry,
            if clean { 1.1 } else { 1.6 },
            if clean { sk.icon } else { sk.ink },
            sk.icon,
            1.,
        ),
    );
    let mut btn = div()
        .id(format!("plan-retry-{id}"))
        .h(px(28.))
        .pl(px(if clean { 8. } else { 9. }))
        .pr(px(10.))
        .rounded(px(if clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .text_size(px(if clean { 13. } else { 12.5 }))
        .line_height(px(28.))
        .font_weight(FontWeight::MEDIUM)
        .on_click(events.click(AgentPlanEvent::Retry(id)))
        .child(icon)
        .child(label.to_string());
    btn = if clean {
        btn.bg(sk.card)
            .text_color(sk.strong)
            .shadow(card_shadow(sk))
            .hover(|el| el.bg(sk.raise))
    } else {
        btn.bg(sk.card)
            .text_color(sk.ink)
            .shadow(vec![
                shade(0., 0., 0., 1., sk.line, true),
                shade(0., 1., 2., 0., hue(0x0000000a), false),
            ])
            .hover(|el| el.bg(sk.fill))
    };
    btn.into_any_element()
}
