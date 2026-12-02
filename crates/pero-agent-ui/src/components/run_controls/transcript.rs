use gpui_kit::prelude::*;
use gpui_kit::*;

use super::skin::{Skin, card_shadow, ease_css, ease_out, icon, inset, mark, pulse};
use super::{Phase, RunAction, RunControls, RunControlsEvent, RunControlsSnapshot, Steer};

pub(super) fn log(view: &RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let listener = view.on_event.clone();
    let body = if state.prompt.is_none() {
        empty(state, sk)
    } else {
        turn(view, sk)
    };
    let mut scroll = div()
        .id("rcl-log")
        .h(px(252.))
        .overflow_y_scroll()
        .scrollbar_width(px(0.))
        .track_scroll(&state.scroll)
        .pt(px(16.))
        .px(px(16.))
        .pb(px(8.))
        .on_scroll(move |ev: &ScrollEvent, window, cx| {
            let y = match ev.delta {
                ScrollDelta::Pixels(p) => p.y.as_f32(),
                ScrollDelta::Lines(p) => p.y * 20.,
            };
            if let Some(listener) = &listener {
                listener(&RunControlsEvent::ScrollLog(y), window, cx);
            }
        })
        .child(body);
    if !sk.clean {
        scroll = scroll
            .rounded(px(16.))
            .bg(sk.card)
            .shadow(card_shadow(false));
    } else {
        scroll = scroll.rounded_tl(px(10.)).rounded_tr(px(10.));
    }
    let mut shell = div().relative().h(px(252.)).child(scroll);
    if sk.clean {
        shell = shell.child(mask(sk.card));
    }
    shell.into_any_element()
}
fn mask(color: Hsla) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(20.))
        .bg(linear_gradient(
            180.,
            linear_color_stop(color, 0.),
            linear_color_stop(color.opacity(0.), 1.),
        ))
        .into_any_element()
}
fn empty(state: &RunControlsSnapshot, sk: &Skin) -> AnyElement {
    div()
        .h(px(228.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .px(px(24.))
        .text_center()
        .child(mark(state.agent_mark, false, state.motion, sk.mark))
        .child(
            div()
                .text_color(sk.muted)
                .text_center()
                .child(state.copy.empty.clone()),
        )
        .into_any_element()
}
fn turn(view: &RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let u = ease_out(((state.motion - state.turn_at) / 420.).clamp(0., 1.));
    let prompt = state.prompt.clone().unwrap_or_default();
    div()
        .min_h(px(228.))
        .w_full()
        .flex()
        .flex_col()
        .opacity(u)
        .relative()
        .top(px((1. - u) * 6.))
        .child(bubble(&prompt, sk))
        .child(agent_row(state, sk))
        .child(answer(state, sk))
        .child(after(view, sk))
        .into_any_element()
}
fn bubble(text: &str, sk: &Skin) -> AnyElement {
    let radius = if sk.clean { 14. } else { 16. };
    let tip = if sk.clean { 4. } else { 5. };
    let mut bubble = div()
        .self_end()
        .max_w(relative(0.82))
        .px(px(if sk.clean { 12. } else { 13. }))
        .py(px(if sk.clean { 7. } else { 8. }))
        .rounded_tl(px(radius))
        .rounded_tr(px(radius))
        .rounded_bl(px(radius))
        .rounded_br(px(tip))
        .bg(sk.subtle)
        .text_color(sk.ink)
        .child(text.to_string());
    if sk.clean {
        bubble = bubble.shadow(vec![inset(0.5, sk.line)]);
    }
    bubble.into_any_element()
}
fn agent_row(state: &RunControlsSnapshot, sk: &Skin) -> AnyElement {
    let size = if sk.clean { 12. } else { 12.5 };
    let weight = if sk.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    div()
        .mt(px(14.))
        .h(px(20.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(mark(
            state.agent_mark,
            state.phase == Phase::Running,
            state.motion,
            sk.mark,
        ))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(size))
                .line_height(px(20.))
                .font_weight(weight)
                .text_color(sk.ink)
                .child(state.copy.agent.clone()),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(size))
                .line_height(px(20.))
                .text_color(sk.muted)
                .child(state.copy.status.clone()),
        )
        .into_any_element()
}
fn answer(state: &RunControlsSnapshot, sk: &Skin) -> AnyElement {
    let mut block = div()
        .mt(px(6.))
        .pl(px(24.))
        .w_full()
        .min_w(px(0.))
        .flex_grow_1()
        .flex_shrink_0()
        .flex()
        .flex_col();
    if state.answer.is_empty() {
        if state.phase == Phase::Running {
            block = block.child(dots(state.motion, sk.faint));
        }
        return block.into_any_element();
    }
    let rows = rows(&state.answer, &state.steers);
    let last = rows.len().saturating_sub(1);
    for (index, row) in rows.into_iter().enumerate() {
        let caret = index == last && state.phase == Phase::Running;
        let cut = index == last && state.phase == Phase::Stopped;
        block = block.child(answer_row(row, state, sk, caret, cut));
    }
    block.into_any_element()
}
enum Piece {
    Word(String),
    Chip(usize),
}
fn rows(answer: &str, steers: &[Steer]) -> Vec<Vec<Piece>> {
    let mut order: Vec<usize> = (0..steers.len())
        .filter(|&i| steers[i].at <= answer.len())
        .collect();
    order.sort_by_key(|&i| (steers[i].at, i));
    let mut lines = vec![Vec::new()];
    let mut word = String::new();
    let mut byte = 0usize;
    let mut si = 0usize;
    for ch in answer.chars() {
        while si < order.len() && steers[order[si]].at <= byte {
            if !word.is_empty() {
                lines
                    .last_mut()
                    .unwrap()
                    .push(Piece::Word(std::mem::take(&mut word)));
            }
            lines.last_mut().unwrap().push(Piece::Chip(order[si]));
            si += 1;
        }
        if ch == '\n' {
            if !word.is_empty() {
                lines
                    .last_mut()
                    .unwrap()
                    .push(Piece::Word(std::mem::take(&mut word)));
            }
            lines.push(Vec::new());
        } else if ch == ' ' || ch == '\t' {
            word.push('\u{00A0}');
            lines
                .last_mut()
                .unwrap()
                .push(Piece::Word(std::mem::take(&mut word)));
        } else {
            word.push(ch);
        }
        byte += ch.len_utf8();
    }
    while si < order.len() && steers[order[si]].at <= byte {
        if !word.is_empty() {
            lines
                .last_mut()
                .unwrap()
                .push(Piece::Word(std::mem::take(&mut word)));
        }
        lines.last_mut().unwrap().push(Piece::Chip(order[si]));
        si += 1;
    }
    if !word.is_empty() {
        lines.last_mut().unwrap().push(Piece::Word(word));
    }
    lines
}
fn answer_row(
    row: Vec<Piece>,
    state: &RunControlsSnapshot,
    sk: &Skin,
    caret: bool,
    cut: bool,
) -> AnyElement {
    let mut line = div()
        .w_full()
        .min_h(px(20.))
        .flex()
        .flex_wrap()
        .items_center();
    for piece in row {
        match piece {
            Piece::Word(text) => {
                line = line.child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(sk.font))
                        .line_height(px(20.))
                        .text_color(sk.ink)
                        .whitespace_nowrap()
                        .child(text),
                );
            }
            Piece::Chip(index) => {
                line = line.child(chip(
                    &state.steers[index],
                    state.motion,
                    &state.icons.steer,
                    sk,
                ))
            }
        }
    }
    if caret {
        let wave = pulse(state.motion, 0., 1_000.);
        line = line.child(
            div()
                .ml(px(2.))
                .w(px(7.))
                .h(px(14.))
                .rounded(px(2.))
                .bg(sk.ink)
                .opacity(1. - 0.75 * wave)
                .flex_shrink_0(),
        );
    }
    if cut {
        line = line.child(
            div()
                .ml(px(3.))
                .w(px(2.))
                .h(px(14.))
                .rounded(px(1.))
                .bg(sk.faint)
                .flex_shrink_0(),
        );
    }
    line.into_any_element()
}
fn chip(steer: &Steer, motion: f32, glyph: &SharedString, sk: &Skin) -> AnyElement {
    let u = ease_out(((motion - steer.born) / 560.).clamp(0., 1.));
    div()
        .h(px(20.))
        .ml(px(4.))
        .mr(px(4.))
        .pl(px(if sk.clean { 5. } else { 6. }))
        .pr(px(if sk.clean { 7. } else { 8. }))
        .max_w(relative(1.))
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .rounded(px(999.))
        .bg(sk.steer_bg)
        .opacity(u)
        .relative()
        .top(px((1. - u) * -10.))
        .child(icon(glyph, 14., sk.info))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(if sk.clean { 12. } else { 12.5 }))
                .line_height(px(20.))
                .text_color(sk.info)
                .child(steer.text.clone()),
        )
        .into_any_element()
}
fn dots(motion: f32, color: Hsla) -> AnyElement {
    let mut row = div().flex().items_end().gap(px(4.)).pt(px(6.));
    for delay in [0., 150., 300.] {
        let wave = pulse(motion, delay, 1_200.);
        row = row.child(
            div()
                .size(px(5.))
                .rounded(px(2.5))
                .bg(color)
                .opacity(0.3 + 0.7 * wave)
                .relative()
                .top(px(-2. * wave)),
        );
    }
    row.into_any_element()
}
fn after(view: &RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let u = ease_css(((state.motion - state.phase_at) / 240.).clamp(0., 1.));
    let mut row = div()
        .mt(px(10.))
        .pl(px(24.))
        .min_h(px(28.))
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .opacity(u);
    if state.phase == Phase::Running {
        row = row.child(esc_note(state, sk));
    } else if state.phase == Phase::Stopped || state.phase == Phase::Done {
        row = row
            .child(note_text(&state.copy.outcome, sk))
            .child(acts(view, sk));
    }
    row.into_any_element()
}
fn esc_note(state: &RunControlsSnapshot, sk: &Skin) -> AnyElement {
    div()
        .flex()
        .items_center()
        .min_w(px(0.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(sk.muted)
        .child(
            div()
                .h(px(16.))
                .min_w(px(20.))
                .px(px(4.))
                .mr(px(2.))
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .bg(sk.subtle)
                .shadow(vec![inset(0.5, sk.hair)])
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child(state.copy.escape.clone()),
        )
        .child(state.copy.escape_hint.clone())
        .into_any_element()
}
fn note_text(text: &str, sk: &Skin) -> AnyElement {
    div()
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(sk.muted)
        .child(text.to_string())
        .into_any_element()
}
fn acts(view: &RunControls, sk: &Skin) -> AnyElement {
    let state = &view.snapshot;
    let mut row = div().flex().flex_shrink_0().items_center().gap(px(2.));
    if state.phase == Phase::Stopped {
        row = row.child(act(
            "rcl-resume",
            &state.copy.resume,
            &state.icons.resume,
            true,
            sk,
            view,
            RunControlsEvent::Action(RunAction::Resume),
        ));
    }
    row = row.child(act(
        "rcl-retry",
        &state.copy.retry,
        &state.icons.retry,
        false,
        sk,
        view,
        RunControlsEvent::Action(RunAction::Retry),
    ));
    if state.phase == Phase::Stopped {
        row = row.child(act(
            "rcl-dismiss",
            &state.copy.dismiss,
            &state.icons.close,
            false,
            sk,
            view,
            RunControlsEvent::Dismiss,
        ));
    }
    row.into_any_element()
}
fn act(
    id: &'static str,
    label: &SharedString,
    glyph: &SharedString,
    main: bool,
    sk: &Skin,
    view: &RunControls,
    event: RunControlsEvent,
) -> AnyElement {
    let height = if sk.clean { 28. } else { 30. };
    let radius = if sk.clean { 7. } else { 999. };
    let mut button = div()
        .id(id)
        .h(px(height))
        .pl(px(if sk.clean { 7. } else { 9. }))
        .pr(px(if sk.clean { 9. } else { 11. }))
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_shrink_0()
        .rounded(px(radius))
        .text_size(px(if sk.clean { 12.5 } else { 13. }))
        .line_height(px(height))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(view.event(event, true));
    if main {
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
        .child(icon(glyph, 14., if main { sk.on_solid } else { sk.muted }))
        .child(label.clone())
        .into_any_element()
}
