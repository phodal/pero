use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{
    AgentPlanEvent, AgentPlanSnapshot, Phase, PlanEvents, PlanRow,
    controls::retry_btn,
    marks::{
        CHECK, Mark, Skin, ease_css, ease_out, field, glyph, hue, nums, pop, precise, rise, shade,
        spinner,
    },
};

pub(super) fn list(
    state: &AgentPlanSnapshot,
    sk: &Skin,
    row_w: f32,
    events: &PlanEvents,
) -> AnyElement {
    let mut rows: Vec<AnyElement> = Vec::new();
    let mut dragged = None;
    for (index, step) in state.rows.iter().enumerate() {
        let row = step_row(state, sk, index, row_w, events);
        if step.dragging {
            dragged = Some(row);
        } else {
            rows.push(row);
        }
    }
    if let Some(row) = dragged {
        rows.push(row);
    }
    div().relative().w_full().h(px(state.list_height)).children(rows).into_any_element()
}

fn step_row(
    state: &AgentPlanSnapshot,
    sk: &Skin,
    index: usize,
    row_w: f32,
    events: &PlanEvents,
) -> AnyElement {
    let step = &state.rows[index];
    let (id, clean) = (step.id, sk.clean);
    let h = step.height;
    let dragging = step.dragging;
    let draft = state.draft;
    let focused = step.focused && draft;
    let mut row = div()
        .id(format!("plan-step-{id}"))
        .focusable()
        .group("agent-plan-row")
        .on_key_down(events.keystroke(move |key| AgentPlanEvent::RowKey { id, key }))
        .absolute()
        .left(px(6.))
        .top(px(step.top))
        .w(px(row_w))
        .h(px(h.max(0.)))
        .rounded(px(if clean { 6. } else { 10. }))
        .opacity(step.opacity);
    if step.leaving {
        row = row.overflow_hidden();
    }
    if dragging {
        row = row.bg(sk.card).shadow(if clean {
            vec![
                shade(0., 0., 0., 0.5, hue(0x00000014), false),
                shade(0., 12., 28., -10., hue(0x00000029), false),
                shade(0., 1., 2., 0., hue(0x0000000d), false),
            ]
        } else {
            vec![
                shade(0., 0., 0., 1., sk.line, true),
                shade(0., 1., 2., 0., hue(0x0000000f), false),
                shade(0., 12., 28., -10., hue(0x00000033), false),
            ]
        });
    } else if draft {
        row = row.hover(|el| el.bg(if clean { sk.wash } else { sk.fill }));
    }
    if focused && !dragging {
        row = row.shadow(vec![shade(0., 0., 0., 2., sk.focus, true)]);
    }
    let body = div()
        .relative()
        .size_full()
        .flex()
        .items_start()
        .pl(px(state.inset))
        .pr(px(10.))
        .pt(px(if clean { 8. } else { 10. }))
        .pb(px(if clean { 8. } else { 10. }))
        .gap(px(if clean { 10. } else { 12. }))
        .child(marker(step, index, draft, sk))
        .child(main_col(state, sk, index, events))
        .child(aside(state, sk, index, events))
        .children(rail(state, sk, index, h));
    let body = if step.arriving {
        rise(format!("ap-enter-{id}"), 380, 6., ease_out, body.into_any_element())
    } else {
        body.into_any_element()
    };
    let mut row = row.child(body);
    if draft && !step.leaving {
        row = row.child(grip(step, sk, events));
    }
    row.into_any_element()
}

fn grip(step: &PlanRow, sk: &Skin, events: &PlanEvents) -> AnyElement {
    let id = step.id;
    let clean = sk.clean;
    let pressed = if clean { sk.fill } else { sk.press };
    let mut button = div()
        .id(format!("plan-grip-{id}"))
        .absolute()
        .top(px(if clean { 8. } else { 9. }))
        .left(px(6.))
        .w(px(18.))
        .h(px(if clean { 20. } else { 22. }))
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .cursor(if step.dragging { CursorStyle::ClosedHand } else { CursorStyle::OpenHand })
        .on_mouse_down(
            MouseButton::Left,
            events.input(move |ev: &MouseDownEvent| AgentPlanEvent::GripDown {
                id,
                y: f32::from(ev.position.y),
            }),
        );
    if step.dragging {
        button = button.bg(pressed);
    } else {
        button = button.group("agent-plan-grip").hover(|el| el.bg(pressed));
    }
    if !step.dragging && !step.focused {
        button = button.opacity(0.).group_hover("agent-plan-row", |el| el.opacity(1.));
    }
    let hot = if clean { sk.icon } else { sk.text };
    button
        .child(hover_icon(
            "agent-plan-grip",
            Mark::Grip,
            if clean { 16. } else { 14. },
            1.,
            if step.dragging { hot } else { sk.faint },
            hot,
            sk.faint,
        ))
        .into_any_element()
}

fn hover_icon(
    group: &'static str,
    mark: Mark,
    size: f32,
    stroke: f32,
    rest: Hsla,
    hot: Hsla,
    ink: Hsla,
) -> AnyElement {
    div()
        .relative()
        .size(px(size))
        .child(
            div()
                .absolute()
                .inset_0()
                .group_hover(group, |el| el.opacity(0.))
                .child(glyph(mark, stroke, rest, ink, 1.)),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(0.)
                .group_hover(group, |el| el.opacity(1.))
                .child(glyph(mark, stroke, hot, ink, 1.)),
        )
        .into_any_element()
}

fn marker(step: &PlanRow, index: usize, draft: bool, sk: &Skin) -> AnyElement {
    let phase = step.phase;
    let pending = draft || phase == Phase::Pending;
    let (bg, color, shadow) = if pending {
        (
            sk.card,
            sk.muted,
            if sk.clean {
                vec![shade(0., 0., 0., 0.5, sk.ring, true), shade(0., 1., 1., -1., sk.ring, false)]
            } else {
                vec![shade(0., 0., 0., 1., sk.line, true)]
            },
        )
    } else if phase == Phase::Active {
        (sk.card, if sk.clean { sk.accent } else { sk.ink }, Vec::new())
    } else if phase == Phase::Done {
        (
            if sk.clean { sk.accent } else { sk.marker_done },
            if sk.clean { sk.on_accent } else { sk.ink },
            Vec::new(),
        )
    } else if phase == Phase::Failed {
        (
            sk.red_bg,
            sk.red,
            if sk.clean { Vec::new() } else { vec![shade(0., 0., 0., 1., sk.red_ring, true)] },
        )
    } else {
        (sk.card, sk.muted, Vec::new())
    };
    let mut mark = div()
        .size(px(20.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .ml(px(if sk.clean { 0. } else { 1. }))
        .mr(px(if sk.clean { 0. } else { 1. }))
        .bg(bg)
        .text_color(color)
        .text_size(px(11.))
        .line_height(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .font_features(nums());
    if !shadow.is_empty() {
        mark = mark.shadow(shadow);
    }
    if phase == Phase::Skipped && !draft {
        mark = mark.border_1().border_dashed().border_color(sk.faint);
    }
    let glyph_el = if pending {
        div().line_height(px(11.)).child(format!("{}", index + 1)).into_any_element()
    } else if phase == Phase::Active {
        pop(
            format!("ap-spinbox-{}", step.id),
            if sk.clean { 14. } else { 13. },
            spinner(&format!("s{}", step.id), if sk.clean { 1.4 } else { 1.7 }, color),
        )
    } else if phase == Phase::Done {
        pop(
            format!("ap-check-{}", step.id),
            if sk.clean { 12. } else { 11. },
            glyph(
                Mark::Check(CHECK),
                if sk.clean { 1.6 } else { 1.9 },
                color,
                color,
                step.check_reveal,
            ),
        )
    } else if phase == Phase::Failed {
        pop(
            format!("ap-bang-{}", step.id),
            if sk.clean { 12. } else { 11. },
            glyph(Mark::Bang(4.2, 8.6, 11.6), if sk.clean { 1.6 } else { 1.9 }, color, color, 1.),
        )
    } else {
        pop(
            format!("ap-skip-{}", step.id),
            if sk.clean { 12. } else { 11. },
            glyph(Mark::Minus, if sk.clean { 1.6 } else { 1.9 }, color, color, 1.),
        )
    };
    mark.child(glyph_el).into_any_element()
}

fn main_col(state: &AgentPlanSnapshot, sk: &Skin, index: usize, events: &PlanEvents) -> AnyElement {
    let step = &state.rows[index];
    let (id, draft, clean) = (step.id, state.draft, sk.clean);
    let name_color = if !draft && step.phase == Phase::Pending {
        sk.text
    } else if step.phase == Phase::Skipped && !draft {
        sk.muted
    } else {
        sk.ink
    };
    let name = if let Some((_, value)) = state.edit.as_ref().filter(|(row, _)| *row == id) {
        field(format!("ap-edit-{id}"), value, true, sk, clean)
    } else {
        let mut name = div()
            .id(format!("plan-name-{id}"))
            .font_weight(FontWeight::MEDIUM)
            .text_color(name_color)
            .line_height(px(20.))
            .on_mouse_down(
                MouseButton::Left,
                events.input(move |ev: &MouseDownEvent| AgentPlanEvent::NameDown {
                    id,
                    clicks: ev.click_count,
                }),
            );
        if draft {
            name = name.cursor(CursorStyle::IBeam);
        }
        if step.phase == Phase::Skipped && !draft {
            name.text_style().strikethrough =
                Some(StrikethroughStyle { thickness: px(1.), color: Some(sk.faint) });
        }
        name.child(step.title.clone()).into_any_element()
    };
    let mut col = div().flex_1().min_w(px(0.)).flex().flex_col().gap(px(2.)).child(name);
    if !step.detail.is_empty() || !step.tool.is_empty() {
        let mut sub = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(8.))
            .gap_y(px(if clean { 4. } else { 3. }))
            .text_size(px(if clean { 12. } else { 12.5 }))
            .line_height(px(if clean { 16. } else { 18. }))
            .text_color(sk.muted);
        if !step.detail.is_empty() {
            sub = sub.child(div().child(step.detail.clone()));
        }
        if !step.tool.is_empty() {
            let mut chip = div()
                .px(px(if clean { 5. } else { 6. }))
                .rounded(px(if clean { 5. } else { 6. }))
                .flex()
                .items_center()
                .max_w_full()
                .overflow_hidden()
                .bg(sk.chip)
                .text_color(if clean { sk.text } else { sk.chip_text })
                .font_family("Menlo")
                .text_size(px(11.))
                .line_height(px(16.))
                .whitespace_nowrap()
                .text_ellipsis()
                .child(step.tool.clone());
            chip = if clean { chip.h(px(16.)) } else { chip.py(px(1.)) };
            sub = sub.child(chip);
        }
        col = col.child(sub);
    }
    if !draft && step.phase == Phase::Failed {
        let message = if step.error.is_empty() {
            state.copy.step_failed.to_owned()
        } else {
            step.error.clone()
        };
        col = col.child(rise(
            format!("ap-fail-{id}"),
            360,
            3.,
            ease_out,
            div()
                .mt(px(4.))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(if clean { 12. } else { 12.5 }))
                        .line_height(px(if clean { 16. } else { 18. }))
                        .text_color(sk.red)
                        .child(message),
                )
                .child(retry_btn(id, state.copy.retry, sk, events))
                .into_any_element(),
        ));
    }
    col.into_any_element()
}

fn aside(state: &AgentPlanSnapshot, sk: &Skin, index: usize, events: &PlanEvents) -> AnyElement {
    let step = &state.rows[index];
    let (id, clean, draft) = (step.id, sk.clean, state.draft);
    let mut slot = div()
        .min_h(px(20.))
        .flex()
        .items_center()
        .flex_none()
        .whitespace_nowrap()
        .font_features(nums())
        .text_size(px(if clean { 12. } else { 12.5 }))
        .text_color(sk.muted);
    if draft {
        let color = if clean { sk.icon } else { sk.faint };
        let hover_bg = if clean { sk.wash } else { sk.press };
        let mut btn = div()
            .id(format!("plan-x-{id}"))
            .size(px(if clean { 28. } else { 24. }))
            .mt(px(if clean { -4. } else { -2. }))
            .mr(px(if clean { -6. } else { -4. }))
            .mb(px(if clean { -4. } else { 0. }))
            .rounded(px(if clean { 6. } else { 7. }))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .group("agent-plan-remove")
            .hover(|el| el.bg(hover_bg))
            .on_click(events.click(AgentPlanEvent::Remove(id)))
            .child(hover_icon(
                "agent-plan-remove",
                Mark::Cross,
                if clean { 16. } else { 14. },
                if clean { 1.1 } else { 1.6 },
                color,
                sk.ink,
                color,
            ));
        if !step.focused {
            btn = btn.opacity(0.).group_hover("agent-plan-row", |el| el.opacity(1.));
        }
        slot = slot.child(btn);
    } else if let Some(elapsed) = step.active_elapsed {
        slot = slot.child(rise(
            format!("ap-time-{id}-a"),
            300,
            3.,
            ease_css,
            div().text_color(sk.ink).child(precise(elapsed)).into_any_element(),
        ));
    } else if let Some(duration) = step.duration {
        slot = slot.child(rise(
            format!("ap-time-{id}-d"),
            300,
            3.,
            ease_css,
            div().child(precise(duration)).into_any_element(),
        ));
    } else if step.phase == Phase::Skipped {
        slot = slot.child(state.copy.skipped);
    }
    slot.into_any_element()
}

fn rail(state: &AgentPlanSnapshot, sk: &Skin, index: usize, h: f32) -> Option<AnyElement> {
    if index + 1 >= state.rows.len() {
        return None;
    }
    let step = &state.rows[index];
    let clean = sk.clean;
    let rail_top = if clean { 31. } else { 35. };
    let rail_h = (h - rail_top + 5.).max(0.);
    // Padding eases. The rule's `left` does not, so it uses the settled inset.
    let inset = if state.draft {
        30.
    } else if clean {
        10.
    } else {
        14.
    };
    let left = inset + if clean { 9.5 } else { 10.5 };
    let filled = matches!(step.phase, Phase::Done | Phase::Skipped);
    let key = step.rail_generation;
    let mut track = div()
        .absolute()
        .top(px(rail_top))
        .left(px(left))
        .w(px(1.))
        .h(px(rail_h))
        .bg(sk.rail_track)
        .overflow_hidden()
        .opacity(state.rail);
    if filled {
        let fill = sk.rail_fill;
        track = track.child(div().w(px(1.)).bg(fill).with_animation(
            format!("ap-rail-{}-{key}", step.id),
            Animation::new(std::time::Duration::from_millis(560)).with_easing(ease_out),
            move |el, t| el.h(px(rail_h * t)),
        ));
    }
    Some(track.into_any_element())
}
