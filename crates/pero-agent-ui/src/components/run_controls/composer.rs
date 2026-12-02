use gpui_kit::prelude::*;
use gpui_kit::*;
use pero_agent_ui::StopGlyph;

use super::skin::{Skin, card_shadow, ease_out, icon, inset, nums, pop_shadow, ring, write_shadow};
use super::{Mode, Perm, Phase, RunAction, RunControls, RunControlsEvent, RunControlsSnapshot};

pub(super) fn composer(view: RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let mut column = div().flex().flex_col();
    if sk.clean {
        column = column.p(px(4.)).rounded(px(10.)).bg(sk.tray);
    }
    if !state.queue.is_empty() {
        column = column.child(queue(&view, sk));
    }
    column.child(write(view, sk)).into_any_element()
}
fn queue(view: &RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let mut list = div()
        .id("rcl-queue")
        .max_h(px(128.))
        .overflow_y_scroll()
        .scrollbar_width(px(0.))
        .pt(px(2.))
        .pb(px(4.))
        .px(px(if sk.clean { 4. } else { 6. }))
        .flex()
        .flex_col();
    for item in &state.queue {
        let u = ease_out(((state.motion - item.born) / 360.).clamp(0., 1.));
        let id = item.id;
        list = list.child(
            div()
                .h(px(30.))
                .pl(px(8.))
                .pr(px(2.))
                .flex()
                .items_center()
                .gap(px(8.))
                .opacity(u)
                .relative()
                .top(px((1. - u) * 6.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(12.5))
                        .line_height(px(30.))
                        .text_color(sk.ink)
                        .child(item.text.clone()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(11.5))
                        .line_height(px(30.))
                        .font_features(nums())
                        .text_color(sk.faint)
                        .child(item.label.clone()),
                )
                .child(
                    div()
                        .id(("rcl-unqueue", id as usize))
                        .size(px(24.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(view.event(RunControlsEvent::RemoveQueued(id), true))
                        .hover({
                            let wash = sk.wash;
                            let ink = sk.ink;
                            move |el| el.bg(wash).text_color(ink)
                        })
                        .child(icon(&state.icons.close, 14., sk.muted)),
                ),
        );
    }
    list.into_any_element()
}
fn write(view: RunControls, sk: &Skin) -> AnyElement {
    let controls = tools(&view, sk);
    div()
        .id("rcl-write")
        .pt(px(if sk.clean { 10. } else { 12. }))
        .px(px(if sk.clean { 8. } else { 10. }))
        .pb(px(if sk.clean { 8. } else { 10. }))
        .rounded(px(if sk.clean { 8. } else { 16. }))
        .bg(sk.card)
        .shadow(write_shadow(sk.clean))
        .on_click(view.event(RunControlsEvent::FocusComposer, false))
        .child(view.snapshot.composer)
        .child(controls)
        .into_any_element()
}
fn tools(view: &RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let age = state.control_age;
    let has_draft = state.has_draft;
    let mut modes = div()
        .p(px(2.))
        .rounded(px(7.))
        .flex()
        .items_center()
        .bg(sk.subtle)
        .shadow(vec![inset(if sk.clean { 0.5 } else { 1. }, sk.line)]);
    for (index, mode) in [Mode::Chat, Mode::Act].into_iter().enumerate() {
        let on = state.mode == mode;
        let mut button = div()
            .id(("rcl-mode", index))
            .h(px(24.))
            .px(px(10.))
            .rounded(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(if sk.clean { 12.5 } else { 13. }))
            .line_height(px(24.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .on_click(view.event(RunControlsEvent::SelectMode(mode), true));
        if on {
            button = button
                .bg(sk.card)
                .text_color(sk.ink)
                .shadow(card_shadow(sk.clean));
        } else {
            button = button.text_color(sk.muted);
        }
        modes = modes.child(button.child(state.copy.modes[index].clone()));
    }
    let mut right = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .flex_shrink_0()
        .child(context_chip(state, sk));
    if state.phase == Phase::Running && has_draft {
        right = right.child(text_btn(
            "rcl-queue",
            &state.copy.queue,
            &state.icons.queue,
            false,
            age,
            sk,
            view,
            RunAction::Queue,
        ));
        right = right.child(text_btn(
            "rcl-steer",
            &state.copy.steer,
            &state.icons.steer,
            true,
            age,
            sk,
            view,
            RunAction::Steer,
        ));
    } else if state.phase == Phase::Running {
        right = right.child(round_btn("rcl-stop", true, age, sk, view, RunAction::Stop));
    } else {
        right = right.child(round_btn(
            "rcl-send",
            has_draft,
            age,
            sk,
            view,
            RunAction::Steer,
        ));
    }
    div()
        .mt(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w(px(0.))
                .child(modes)
                .child(perm(view, sk)),
        )
        .child(right)
        .into_any_element()
}
fn perm(view: &RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let option = &state.copy.permissions[state.perm.index()];
    let chat = state.mode == Mode::Chat;
    let alert = state.perm == Perm::Full;
    let color = if alert { sk.alert } else { sk.muted };
    let mut button = div()
        .id("rcl-perm")
        .h(px(28.))
        .px(px(8.))
        .max_w(relative(1.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(7.))
        .text_size(px(12.5))
        .line_height(px(28.))
        .text_color(color)
        .whitespace_nowrap();
    if chat {
        button = button.opacity(0.45);
    } else {
        button = button
            .cursor_pointer()
            .on_click(view.event(RunControlsEvent::TogglePermissions, true));
        let wash = if alert { sk.alert_soft } else { sk.wash };
        let ink = if alert { sk.alert } else { sk.ink };
        let hover_ink = sk.ink;
        button = button.hover(move |el| el.bg(wash).text_color(hover_ink));
        if state.menu {
            button = button.bg(wash).text_color(ink);
        }
    }
    let mut wrap = div().relative().min_w(px(0.)).child(
        button
            .child(icon(&option.icon, 16., color))
            .child(div().line_height(px(28.)).child(option.label.clone()))
            .child(icon(&state.icons.disclosure, 12., color)),
    );
    if state.menu && !chat {
        wrap = wrap.child(menu(view, sk));
    }
    wrap.into_any_element()
}
fn menu(view: &RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let u = ease_out(((state.motion - state.menu_at) / 180.).clamp(0., 1.));
    let mut list = div()
        .id("rcl-menu")
        .absolute()
        .bottom(px(34. - (1. - u) * 4.))
        .left_0()
        .w(px(272.))
        .p(px(if sk.clean { 4. } else { 5. }))
        .rounded(px(if sk.clean { 10. } else { 16. }))
        .bg(sk.pop)
        .shadow(pop_shadow(sk.clean))
        .opacity(u)
        .flex()
        .flex_col()
        .on_click(|_, _, cx| cx.stop_propagation());
    for (index, perm) in [Perm::Ask, Perm::Edits, Perm::Full].into_iter().enumerate() {
        let option = &state.copy.permissions[index];
        let on = state.perm == perm;
        let hot = state.menu_index == index;
        let icon_color = if perm == Perm::Full {
            sk.alert
        } else {
            sk.muted
        };
        let mut item = div()
            .id(("rcl-item", index))
            .px(px(if sk.clean { 8. } else { 9. }))
            .py(px(if sk.clean { 6. } else { 7. }))
            .rounded(px(if sk.clean { 6. } else { 11. }))
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .on_click(view.event(RunControlsEvent::SelectPermission(perm), true));
        if hot {
            item = item.bg(sk.wash);
        } else {
            let wash = sk.wash;
            item = item.hover(move |el| el.bg(wash));
        }
        list = list.child(
            item.child(
                div()
                    .size(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(&option.icon, 16., icon_color)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .text_color(sk.ink)
                            .child(option.label.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(sk.muted)
                            .child(option.hint.clone()),
                    ),
            )
            .child(
                div()
                    .size(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(on.then(|| icon(&state.icons.check, 14., sk.ink))),
            ),
        );
    }
    list.into_any_element()
}
fn context_chip(state: &RunControlsSnapshot, sk: &Skin) -> AnyElement {
    let ratio = state.context;
    let high = ratio >= 0.8;
    let color = if high { sk.warn } else { sk.muted };
    let percent = (ratio * 100.).round() as i32;
    div()
        .h(px(28.))
        .px(px(6.))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(12.))
        .line_height(px(28.))
        .font_features(nums())
        .text_color(color)
        .child(ring(state.ring, sk.line, color))
        .child(format!("{percent}%"))
        .into_any_element()
}
fn text_btn(
    id: &'static str,
    label: &SharedString,
    glyph: &SharedString,
    solid: bool,
    age: f32,
    sk: &Skin,
    view: &RunControls,
    action: RunAction,
) -> AnyElement {
    let height = if sk.clean { 28. } else { 30. };
    let u = ease_out((age / 260.).clamp(0., 1.));
    let mut button = div()
        .id(id)
        .h(px(height))
        .pl(px(if sk.clean { 8. } else { 10. }))
        .pr(px(if sk.clean { 10. } else { 12. }))
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_shrink_0()
        .rounded(px(if sk.clean { 7. } else { 999. }))
        .opacity(u)
        .text_size(px(if sk.clean { 12.5 } else { 13. }))
        .line_height(px(height))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(view.event(RunControlsEvent::Action(action), true));
    if solid {
        button = button
            .bg(sk.solid)
            .text_color(sk.on_solid)
            .hover(|el| el.opacity(0.88));
    } else {
        let wash = sk.wash;
        let ink = sk.ink;
        button = button
            .text_color(sk.muted)
            .hover(move |el| el.bg(wash).text_color(ink));
    }
    button
        .child(icon(glyph, 14., if solid { sk.on_solid } else { sk.muted }))
        .child(label.clone())
        .into_any_element()
}
fn round_btn(
    id: &'static str,
    enabled: bool,
    age: f32,
    sk: &Skin,
    view: &RunControls,
    action: RunAction,
) -> AnyElement {
    let slot = if sk.clean { 28. } else { 30. };
    let u = ease_out((age / 260.).clamp(0., 1.));
    let side = slot * (0.9 + 0.1 * u);
    let color = if enabled { sk.on_solid } else { sk.faint };
    let face = if action == RunAction::Stop {
        StopGlyph { color }.into_any_element()
    } else {
        icon(&view.snapshot.icons.send, 16., color)
    };
    let mut hit = div()
        .id(id)
        .size(px(slot))
        .flex()
        .items_center()
        .justify_center();
    if enabled {
        hit = hit
            .cursor_pointer()
            .on_click(view.event(RunControlsEvent::Action(action), true));
    }
    hit.child(
        div()
            .size(px(side))
            .rounded(px(side / 2.))
            .flex()
            .items_center()
            .justify_center()
            .opacity(u)
            .bg(if enabled { sk.solid } else { sk.wash })
            .child(face),
    )
    .into_any_element()
}
