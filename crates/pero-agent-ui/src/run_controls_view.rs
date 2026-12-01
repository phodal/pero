//! Clean and Default chrome for Run Controls. Motion comes from the 50ms gallery clock.
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::gallery::Gallery;
use super::lanes::Look;
use super::run_controls::{
    agent_id, agent_name, apply_run_action, ease_css, ease_io, ease_out, format_clock, pixel_bits, word_like, Mode,
    Perm, Phase, Queued, RunAction, RunControlsState, Steer, BOLT, CHECK, CHEVRON, CLOSE, PENCIL_A, PENCIL_B, PLAY,
    QUEUE_A, QUEUE_B, QUEUE_C, RETRY, SEND_A, SEND_B, SHIELD, STEER_A, STEER_B,
};
const DELAYS: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
struct Skin {
    clean: bool,
    tray: Hsla,
    card: Hsla,
    pop: Hsla,
    ink: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    hair: Hsla,
    subtle: Hsla,
    solid: Hsla,
    on_solid: Hsla,
    info: Hsla,
    warn: Hsla,
    alert: Hsla,
    alert_soft: Hsla,
    mark: Hsla,
    wash: Hsla,
    steer_bg: Hsla,
    font: f32,
}
pub(crate) fn view(
    state: &RunControlsState,
    input: &Entity<InputState>,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let draft = input.read(cx).value();
    let has_draft = !draft.trim().is_empty();
    let kind = if state.phase == Phase::Running { if has_draft { 1 } else { 0 } } else { 2 };
    let age = state.control_age(kind);
    let mut root = div()
        .id("run-controls")
        .w(px(520.))
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(sk.ink)
        .flex()
        .flex_col();
    if sk.clean {
        root = root.rounded(px(10.)).bg(sk.card).shadow(card_shadow(true));
    } else {
        root = root.gap(px(4.)).p(px(4.)).rounded(px(20.)).bg(sk.tray);
    }
    root.on_mouse_down(MouseButton::Left, cx.listener(|g, _, _, cx| {
        g.run_controls.nudge();
        cx.notify();
    }))
    .on_click(cx.listener(|g, _, _, cx| {
        g.run_controls.nudge();
        g.run_controls.close_menu();
        cx.notify();
    }))
    .capture_key_down(cx.listener(|g, ev: &KeyDownEvent, window, cx| {
        g.run_controls.nudge();
        let key = ev.keystroke.key.as_str();
        if g.run_controls.menu {
            let handled = match key {
                "up" => { g.run_controls.menu_move(-1); true }
                "down" => { g.run_controls.menu_move(1); true }
                "home" => { g.run_controls.menu_edge(false); true }
                "end" => { g.run_controls.menu_edge(true); true }
                "enter" => { g.run_controls.menu_pick(); true }
                "escape" | "tab" => { g.run_controls.close_menu(); true }
                _ => false,
            };
            if handled {
                cx.stop_propagation();
                cx.notify();
                return;
            }
        }
        if key == "escape" && g.run_controls.phase == Phase::Running {
            g.run_controls.stop_run();
            cx.stop_propagation();
        } else if key == "enter" && ev.keystroke.modifiers.alt {
            cx.stop_propagation();
            apply_run_action(g, RunAction::Queue, window, cx);
            return;
        }
        cx.notify();
    }))
    .child(log(state, &sk, cx))
    .child(composer(state, input, has_draft, age, &sk, cx))
    .into_any_element()
}
fn log(state: &RunControlsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let body = if state.prompt.is_none() { empty(state, sk) } else { turn(state, sk, cx) };
    let mut scroll = div()
        .id("rcl-log")
        .h(px(252.))
        .overflow_y_scroll()
        .scrollbar_width(px(0.))
        .track_scroll(&state.scroll)
        .pt(px(16.))
        .px(px(16.))
        .pb(px(8.))
        .on_scroll(cx.listener(|g, ev: &ScrollEvent, _, cx| {
            let y = match ev.delta {
                ScrollDelta::Pixels(p) => p.y.as_f32(),
                ScrollDelta::Lines(p) => p.y * 20.,
            };
            g.run_controls.on_log_scroll(y);
            cx.notify();
        }))
        .child(body);
    if !sk.clean {
        scroll = scroll.rounded(px(16.)).bg(sk.card).shadow(card_shadow(false));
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
        .bg(linear_gradient(180., linear_color_stop(color, 0.), linear_color_stop(color.opacity(0.), 1.)))
        .into_any_element()
}
fn empty(state: &RunControlsState, sk: &Skin) -> AnyElement {
    div()
        .h(px(228.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .px(px(24.))
        .text_center()
        .child(mark(false, state.motion, sk.mark))
        .child(
            div()
                .text_color(sk.muted)
                .text_center()
                .child(format!("Ask {} anything – steer it or stop it while it works.", agent_name())),
        )
        .into_any_element()
}
fn turn(state: &RunControlsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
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
        .child(after(state, sk, cx))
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
fn agent_row(state: &RunControlsState, sk: &Skin) -> AnyElement {
    let size = if sk.clean { 12. } else { 12.5 };
    let weight = if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD };
    div()
        .mt(px(14.))
        .h(px(20.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(mark(state.phase == Phase::Running, state.motion, sk.mark))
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
                .child(agent_name().to_string()),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(size))
                .line_height(px(20.))
                .text_color(sk.muted)
                .child(status(state).to_string()),
        )
        .into_any_element()
}
fn status(state: &RunControlsState) -> &'static str {
    match state.phase {
        Phase::Running if state.answer.is_empty() => "Thinking",
        Phase::Running if state.steers.iter().any(|steer| steer.at <= state.answer.len()) => "Writing · steered",
        Phase::Running => "Writing",
        Phase::Stopped => "Stopped",
        Phase::Done => "Done",
        Phase::Idle => "",
    }
}
fn answer(state: &RunControlsState, sk: &Skin) -> AnyElement {
    let mut block = div().mt(px(6.)).pl(px(24.)).w_full().min_w(px(0.)).flex_grow_1().flex_shrink_0().flex().flex_col();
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
    let mut order: Vec<usize> = (0..steers.len()).filter(|&i| steers[i].at <= answer.len()).collect();
    order.sort_by_key(|&i| (steers[i].at, i));
    let mut lines = vec![Vec::new()];
    let mut word = String::new();
    let mut byte = 0usize;
    let mut si = 0usize;
    for ch in answer.chars() {
        while si < order.len() && steers[order[si]].at <= byte {
            if !word.is_empty() {
                lines.last_mut().unwrap().push(Piece::Word(std::mem::take(&mut word)));
            }
            lines.last_mut().unwrap().push(Piece::Chip(order[si]));
            si += 1;
        }
        if ch == '\n' {
            if !word.is_empty() {
                lines.last_mut().unwrap().push(Piece::Word(std::mem::take(&mut word)));
            }
            lines.push(Vec::new());
        } else if ch == ' ' || ch == '\t' {
            word.push('\u{00A0}');
            lines.last_mut().unwrap().push(Piece::Word(std::mem::take(&mut word)));
        } else {
            word.push(ch);
        }
        byte += ch.len_utf8();
    }
    while si < order.len() && steers[order[si]].at <= byte {
        if !word.is_empty() {
            lines.last_mut().unwrap().push(Piece::Word(std::mem::take(&mut word)));
        }
        lines.last_mut().unwrap().push(Piece::Chip(order[si]));
        si += 1;
    }
    if !word.is_empty() {
        lines.last_mut().unwrap().push(Piece::Word(word));
    }
    lines
}
fn answer_row(row: Vec<Piece>, state: &RunControlsState, sk: &Skin, caret: bool, cut: bool) -> AnyElement {
    let mut line = div().w_full().min_h(px(20.)).flex().flex_wrap().items_center();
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
            Piece::Chip(index) => line = line.child(chip(&state.steers[index], state.motion, sk)),
        }
    }
    if caret {
        let wave = pulse(state.motion, 0., 1_000.);
        line = line.child(
            div().ml(px(2.)).w(px(7.)).h(px(14.)).rounded(px(2.)).bg(sk.ink).opacity(1. - 0.75 * wave).flex_shrink_0(),
        );
    }
    if cut {
        line = line.child(div().ml(px(3.)).w(px(2.)).h(px(14.)).rounded(px(1.)).bg(sk.faint).flex_shrink_0());
    }
    line.into_any_element()
}
fn chip(steer: &Steer, motion: f32, sk: &Skin) -> AnyElement {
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
        .child(icon(&[STEER_A, STEER_B], 14., sk.info))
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
            div().size(px(5.)).rounded(px(2.5)).bg(color).opacity(0.3 + 0.7 * wave).relative().top(px(-2. * wave)),
        );
    }
    row.into_any_element()
}
fn after(state: &RunControlsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let u = ease_css(((state.motion - state.phase_at) / 240.).clamp(0., 1.));
    let mut row = div().mt(px(10.)).pl(px(24.)).min_h(px(28.)).w_full().flex().items_center().justify_between().gap(px(8.)).opacity(u);
    if state.phase == Phase::Running {
        row = row.child(esc_note(sk));
    } else if state.phase == Phase::Stopped || state.phase == Phase::Done {
        row = row.child(note_text(&stopped_or_done(state), sk)).child(acts(state, sk, cx));
    }
    row.into_any_element()
}
fn stopped_or_done(state: &RunControlsState) -> String {
    if state.phase == Phase::Done {
        return match state.took {
            Some(seconds) => format!("Done in {}", format_clock(seconds)),
            None => "Done".to_string(),
        };
    }
    let count = word_like(&state.answer);
    if count == 0 {
        "Stopped before it answered".to_string()
    } else if count == 1 {
        "Stopped at 1 word".to_string()
    } else {
        format!("Stopped at {count} words")
    }
}
fn esc_note(sk: &Skin) -> AnyElement {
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
                .child("Esc"),
        )
        .child(" to stop")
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
fn acts(state: &RunControlsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().flex().flex_shrink_0().items_center().gap(px(2.));
    if state.phase == Phase::Stopped {
        row = row.child(act("rcl-resume", "Resume", &[PLAY], true, sk, cx, Click::Run(RunAction::Resume)));
    }
    row = row.child(act("rcl-retry", "Retry", &[RETRY], false, sk, cx, Click::Run(RunAction::Retry)));
    if state.phase == Phase::Stopped {
        row = row.child(act("rcl-dismiss", "Dismiss", &[CLOSE], false, sk, cx, Click::Dismiss));
    }
    row.into_any_element()
}
#[derive(Clone, Copy)]
enum Click {
    Run(RunAction),
    Dismiss,
}
fn act(id: &'static str, label: &'static str, paths: &'static [&str], main: bool, sk: &Skin, cx: &mut Context<Gallery>, click: Click) -> AnyElement {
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
        .on_click(cx.listener(move |g, _, window, cx| {
            cx.stop_propagation();
            match click {
                Click::Dismiss => {
                    g.run_controls.dismiss();
                    cx.notify();
                }
                Click::Run(action) => apply_run_action(g, action, window, cx),
            }
        }));
    if main {
        button = button.bg(sk.solid).text_color(sk.on_solid).hover(|el| el.opacity(0.88));
    } else {
        let wash = sk.wash;
        let ink = sk.ink;
        button = button.text_color(sk.muted).hover(move |el| el.bg(wash).text_color(ink));
    }
    button.child(icon(paths, 14., if main { sk.on_solid } else { sk.muted })).child(label).into_any_element()
}
fn composer(
    state: &RunControlsState,
    input: &Entity<InputState>,
    has_draft: bool,
    age: f32,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut column = div().flex().flex_col();
    if sk.clean {
        column = column.p(px(4.)).rounded(px(10.)).bg(sk.tray);
    }
    if !state.queue.is_empty() {
        column = column.child(queue(&state.queue, state.motion, sk, cx));
    }
    column.child(write(state, input, has_draft, age, sk, cx)).into_any_element()
}
fn queue(items: &std::collections::VecDeque<Queued>, motion: f32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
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
    for (index, item) in items.iter().enumerate() {
        let u = ease_out(((motion - item.born) / 360.).clamp(0., 1.));
        let id = item.id;
        let label = if index == 0 { "Next".to_string() } else { format!("#{}", index + 1) };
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
                        .child(label),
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
                        .on_click(cx.listener(move |g, _, _, cx| {
                            cx.stop_propagation();
                            g.run_controls.unqueue(id);
                            cx.notify();
                        }))
                        .hover({
                            let wash = sk.wash;
                            let ink = sk.ink;
                            move |el| el.bg(wash).text_color(ink)
                        })
                        .child(icon(&[CLOSE], 14., sk.muted)),
                ),
        );
    }
    list.into_any_element()
}
fn write(
    state: &RunControlsState,
    input: &Entity<InputState>,
    has_draft: bool,
    age: f32,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let field = Styled::h(
        Input::new(input)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .text_size(px(sk.font))
            .text_color(sk.ink)
            .line_height(px(20.))
            .px(px(4.))
            .py(px(0.)),
        px(40.),
    );
    div()
        .id("rcl-write")
        .pt(px(if sk.clean { 10. } else { 12. }))
        .px(px(if sk.clean { 8. } else { 10. }))
        .pb(px(if sk.clean { 8. } else { 10. }))
        .rounded(px(if sk.clean { 8. } else { 16. }))
        .bg(sk.card)
        .shadow(write_shadow(sk.clean))
        .on_click(cx.listener(|g, _, window, cx| {
            g.run_controls_input.read(cx).focus_handle(cx).focus(window, cx);
        }))
        .child(field)
        .child(tools(state, has_draft, age, sk, cx))
        .into_any_element()
}
fn tools(state: &RunControlsState, has_draft: bool, age: f32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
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
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                g.run_controls.set_mode(mode);
                cx.notify();
            }));
        if on {
            button = button.bg(sk.card).text_color(sk.ink).shadow(card_shadow(sk.clean));
        } else {
            button = button.text_color(sk.muted);
        }
        modes = modes.child(button.child(if mode == Mode::Chat { "Chat" } else { "Act" }));
    }
    let mut right = div().flex().items_center().gap(px(6.)).flex_shrink_0().child(context_chip(state, sk));
    if state.phase == Phase::Running && has_draft {
        right = right.child(text_btn("rcl-queue", "Queue", &[QUEUE_A, QUEUE_B, QUEUE_C], false, age, sk, cx, RunAction::Queue));
        right = right.child(text_btn("rcl-steer", "Steer", &[STEER_A, STEER_B], true, age, sk, cx, RunAction::Steer));
    } else if state.phase == Phase::Running {
        right = right.child(round_btn("rcl-stop", true, age, sk, cx, RunAction::Stop));
    } else {
        right = right.child(round_btn("rcl-send", has_draft, age, sk, cx, RunAction::Steer));
    }
    div().mt(px(8.)).flex().items_center().justify_between().gap(px(8.)).child(div().flex().items_center().gap(px(6.)).min_w(px(0.)).child(modes).child(perm(state, sk, cx))).child(right).into_any_element()
}
fn perm(state: &RunControlsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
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
        button = button.cursor_pointer().on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.run_controls.toggle_menu();
            cx.notify();
        }));
        let wash = if alert { sk.alert_soft } else { sk.wash };
        let ink = if alert { sk.alert } else { sk.ink };
        button = button.hover(move |el| el.bg(wash).text_color(ink));
        if state.menu {
            button = button.bg(wash).text_color(ink);
        }
    }
    let mut wrap = div().relative().min_w(px(0.)).child(
        button.child(perm_icon(state.perm, 16., color)).child(div().line_height(px(28.)).child(state.perm.label())).child(icon(&[CHEVRON], 12., color)),
    );
    if state.menu && !chat {
        wrap = wrap.child(menu(state, sk, cx));
    }
    wrap.into_any_element()
}
fn menu(state: &RunControlsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let u = ease_out(((state.motion - state.menu_at) / 180.).clamp(0., 1.));
    let mut list = div()
        .id("rcl-menu")
        .absolute()
        .bottom(px(34. + (1. - u) * 4.))
        .left_0()
        .w(px(272.))
        .p(px(if sk.clean { 4. } else { 5. }))
        .rounded(px(if sk.clean { 10. } else { 16. }))
        .bg(sk.pop)
        .shadow(pop_shadow(sk.clean))
        .opacity(u)
        .flex()
        .flex_col()
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()));
    for (index, perm) in [Perm::Ask, Perm::Edits, Perm::Full].into_iter().enumerate() {
        let on = state.perm == perm;
        let hot = state.menu_index == index;
        let icon_color = if perm == Perm::Full { sk.alert } else { sk.muted };
        let mut item = div()
            .id(("rcl-item", index))
            .px(px(if sk.clean { 8. } else { 9. }))
            .py(px(if sk.clean { 6. } else { 7. }))
            .rounded(px(if sk.clean { 6. } else { 11. }))
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                g.run_controls.set_perm(perm);
                cx.notify();
            }));
        if hot {
            item = item.bg(sk.wash);
        } else {
            let wash = sk.wash;
            item = item.hover(move |el| el.bg(wash));
        }
        list = list.child(
            item.child(div().size(px(16.)).flex().items_center().justify_center().child(perm_icon(perm, 16., icon_color)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .child(div().text_size(px(13.)).line_height(px(18.)).text_color(sk.ink).child(perm.label()))
                        .child(div().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child(perm.hint())),
                )
                .child(div().size(px(16.)).flex().items_center().justify_center().children(on.then(|| icon(&[CHECK], 14., sk.ink)))),
        );
    }
    list.into_any_element()
}
fn context_chip(state: &RunControlsState, sk: &Skin) -> AnyElement {
    let ratio = state.context();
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
        .child(ring(state.ring(), sk.line, color))
        .child(format!("{percent}%"))
        .into_any_element()
}
fn text_btn(
    id: &'static str,
    label: &'static str,
    paths: &'static [&str],
    solid: bool,
    age: f32,
    sk: &Skin,
    cx: &mut Context<Gallery>,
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
        .on_click(cx.listener(move |g, _, window, cx| {
            cx.stop_propagation();
            apply_run_action(g, action, window, cx);
        }));
    if solid {
        button = button.bg(sk.solid).text_color(sk.on_solid).hover(|el| el.opacity(0.88));
    } else {
        let wash = sk.wash;
        let ink = sk.ink;
        button = button.text_color(sk.muted).hover(move |el| el.bg(wash).text_color(ink));
    }
    button.child(icon(paths, 14., if solid { sk.on_solid } else { sk.muted })).child(label).into_any_element()
}
fn round_btn(id: &'static str, enabled: bool, age: f32, sk: &Skin, cx: &mut Context<Gallery>, action: RunAction) -> AnyElement {
    let slot = if sk.clean { 28. } else { 30. };
    let u = ease_out((age / 260.).clamp(0., 1.));
    let side = slot * (0.9 + 0.1 * u);
    let color = if enabled { sk.on_solid } else { sk.faint };
    let face = if action == RunAction::Stop {
        stop_icon(color)
    } else {
        icon(&[SEND_A, SEND_B], 16., color)
    };
    let mut hit = div().id(id).size(px(slot)).flex().items_center().justify_center();
    if enabled {
        hit = hit.cursor_pointer().on_click(cx.listener(move |g, _, window, cx| {
            cx.stop_propagation();
            apply_run_action(g, action, window, cx);
        }));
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
fn mark(busy: bool, motion: f32, color: Hsla) -> AnyElement {
    let bits = pixel_bits(agent_id());
    let mut col = div().size(px(16.)).flex().flex_col().items_center().justify_center().gap(px(1.5)).flex_shrink_0();
    for row in 0..3 {
        let mut line = div().flex().gap(px(1.5));
        for col_i in 0..3 {
            let i = row * 3 + col_i;
            line = line.child(
                div().size(px(3.)).rounded(px(0.75)).bg(color).opacity(pixel_opacity(bits[i], busy, DELAYS[i], motion)),
            );
        }
        col = col.child(line);
    }
    col.into_any_element()
}
fn pixel_opacity(on: bool, busy: bool, delay: f32, motion: f32) -> f32 {
    if !on {
        return if busy { 0.16 } else { 0. };
    }
    if !busy || motion < delay {
        return 1.;
    }
    1. - 0.8 * pulse(motion, delay, 1_200.)
}
fn pulse(motion: f32, delay: f32, period: f32) -> f32 {
    if motion < delay {
        return 0.;
    }
    let phase = ((motion - delay) % period) / period;
    let t = if phase < 0.5 { phase / 0.5 } else { (1. - phase) / 0.5 };
    ease_io(t)
}
fn ring(ratio: f32, track: Hsla, fill: Hsla) -> AnyElement {
    let ratio = ratio.clamp(0., 1.);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let mut back = stroke(2.);
            arc(&mut back, origin, 8., 8., 6., -PI / 2., -PI / 2. + TAU);
            paint(back, track, window);
            if ratio > 0.001 {
                let mut fore = stroke(2.);
                arc(&mut fore, origin, 8., 8., 6., -PI / 2., -PI / 2. + TAU * ratio);
                paint(fore, fill, window);
            }
        },
    )
    .size(px(16.))
    .flex_shrink_0()
    .into_any_element()
}
fn perm_icon(perm: Perm, size: f32, color: Hsla) -> AnyElement {
    match perm {
        Perm::Ask => icon(&[SHIELD], size, color),
        Perm::Edits => icon(&[PENCIL_A, PENCIL_B], size, color),
        Perm::Full => icon(&[BOLT], size, color),
    }
}
fn icon(paths: &[&str], size: f32, color: Hsla) -> AnyElement {
    let body: String = paths.iter().map(|d| format!(r#"<path d="{d}"/>"#)).collect();
    let data = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"##
    );
    svg().data(data.as_bytes()).size(px(size)).flex_shrink_0().text_color(color).into_any_element()
}
fn stop_icon(color: Hsla) -> AnyElement {
    div().size(px(16.)).flex().items_center().justify_center().child(div().size(px(8.)).rounded(px(2.)).bg(color)).into_any_element()
}
fn skin(clean: bool) -> Skin {
    Skin {
        clean,
        tray: hue(if clean { 0xf6f6f6ff } else { 0xf0f0f0ff }),
        card: hue(0xffffffff),
        pop: hue(0xffffffff),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        muted: hue(if clean { 0x00000073 } else { 0x8f8f8fff }),
        faint: hue(if clean { 0x0000004d } else { 0xb5b5b5ff }),
        line: hue(if clean { 0x00000014 } else { 0xe6e6e8ff }),
        hair: hue(if clean { 0x00000021 } else { 0xd4d4d8ff }),
        subtle: hue(if clean { 0x00000008 } else { 0xf0f0f0ff }),
        solid: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        on_solid: hue(0xffffffff),
        info: hue(0x0070d6ff),
        warn: hue(0xf28a2eff),
        alert: hue(0xc4320aff),
        alert_soft: hue(0xf044381a),
        mark: hue(0x0060e2c7),
        wash: hue(if clean { 0x0000000b } else { 0x1717170f }),
        steer_bg: hue(if clean { 0x0190fe1a } else { 0x0190fe1c }),
        font: if clean { 13. } else { 14. },
    }
}
fn hue(color: u32) -> Hsla {
    rgba(color).into()
}
fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}
fn inset(spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color).spread_radius(px(spread)).inset()
}
fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}
fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 8., 24., -6., 0x00000024), shade(0., 2., 6., -2., 0x0000000f)]
    } else {
        vec![shade(0., 0., 0., 1., 0x0000000f), shade(0., 18., 40., -12., 0x0000002e), shade(0., 4., 12., -4., 0x0000000f)]
    }
}
fn write_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean { vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 1., 2., 0., 0x0000000a)] } else { card_shadow(false) }
}
fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn arc(path: &mut PathBuilder, origin: Point<Pixels>, cx: f32, cy: f32, r: f32, mut a: f32, a1: f32) {
    let pt = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    let step = PI / 2.;
    let dir = if a1 >= a { 1. } else { -1. };
    path.move_to(pt(cx + r * a.cos(), cy + r * a.sin()));
    while (a1 - a).abs() > 0.01 {
        let next = if (a1 - a).abs() <= step { a1 } else { a + dir * step };
        let k = 0.552_284_8 * r * (next - a).abs() / (PI / 2.);
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * next.cos(), cy + r * next.sin());
        path.cubic_bezier_to(pt(x1, y1), pt(x0 - k * a.sin() * dir, y0 + k * a.cos() * dir), pt(x1 + k * next.sin() * dir, y1 - k * next.cos() * dir));
        a = next;
    }
}
