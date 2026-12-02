//! Approval Gates — open requests stacked like toasts, decided ones listed under them.
//!
//! The demo clock matches the web preview: prices is approved at 3.6s, the trial
//! email is edited at 7.4s, a browser request arrives at 5.2s and is rejected at
//! 10.6s, then the loop restarts at 14s. `tick` is 50ms. A click sets `auto` false.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::approval_gates_mark::{
    ease, ease_css, ease_io, icon, initials, inset_line, nums, plural, skin, Gate, Kind, Mark,
    Phase, Skin, GATES,
};
use super::gallery::Gallery;
use crate::look::Look;

const TICK: f32 = 50.;
const LOOP: f32 = 14_000.;
const LIVE_UNTIL: f32 = 10_600.;
const W: f32 = 560.;
const PEEK: f32 = 11.;
const FLOOR: f32 = 372.;
const TASK: &str = "Launch the new pricing page";

struct Call {
    phase: Phase,
    note: Option<String>,
    order: u16,
}
struct Leave {
    index: u8,
    phase: Phase,
    until: f32,
}

pub(super) struct ApprovalGatesState {
    pub(super) auto: bool,
    clock: f32,
    ui: f32,
    loop_n: u32,
    user: [Option<Call>; 4],
    pick: Option<u8>,
    editing: bool,
    draft: String,
    full: bool,
    fold_n: u32,
    row: Option<u8>,
    row_n: u32,
    leave: Option<Leave>,
    orders: u16,
    pager_on: bool,
    pager_left: bool,
    pager_n: u32,
}

impl ApprovalGatesState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            ui: 0.,
            loop_n: 0,
            user: [None, None, None, None],
            pick: None,
            editing: false,
            draft: String::new(),
            full: false,
            fold_n: 0,
            row: None,
            row_n: 0,
            leave: None,
            orders: 0,
            pager_on: true,
            pager_left: false,
            pager_n: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.ui += TICK;
        if self
            .leave
            .as_ref()
            .is_some_and(|leave| self.ui >= leave.until)
        {
            self.leave = None;
        }
        if !self.auto {
            return;
        }
        let prev = self.clock;
        self.clock += TICK;
        if self.clock >= LOOP {
            self.reboot();
            return;
        }
        if let Some(front) = self.front_at(prev) {
            let now = self.phase_at(front, self.clock);
            if self.phase_at(front, prev) == Phase::Open
                && now != Phase::Open
                && self.user[front].is_none()
            {
                self.leave = Some(Leave {
                    index: front as u8,
                    phase: now,
                    until: self.ui + 360.,
                });
                self.editing = false;
                self.full = false;
                if self.pick == Some(front as u8) {
                    self.pick = None;
                }
            }
        }
        self.note_pager();
    }

    fn note_pager(&mut self) {
        let on = self.open_ids().len() > 1;
        if on == self.pager_on {
            return;
        }
        if !on {
            self.pager_left = true;
        }
        self.pager_n = self.pager_n.wrapping_add(1);
        self.pager_on = on;
    }

    fn reboot(&mut self) {
        *self = Self {
            ui: self.ui,
            loop_n: self.loop_n.wrapping_add(1),
            ..Self::new()
        };
    }

    fn present(&self, i: usize) -> bool {
        self.clock >= GATES[i].from
    }
    fn phase_at(&self, i: usize, clock: f32) -> Phase {
        if let Some(call) = &self.user[i] {
            return call.phase;
        }
        let gate = &GATES[i];
        if gate.decide_at > 0. && clock >= gate.decide_at {
            gate.script
        } else {
            gate.initial
        }
    }
    fn phase(&self, i: usize) -> Phase {
        self.phase_at(i, self.clock)
    }
    fn open_ids(&self) -> Vec<usize> {
        (0..GATES.len())
            .filter(|&i| self.present(i) && self.phase(i) == Phase::Open)
            .collect()
    }
    fn stack(&self) -> Vec<usize> {
        let open = self.open_ids();
        if open.is_empty() {
            return open;
        }
        let pos = self
            .pick
            .and_then(|p| open.iter().position(|&i| i == p as usize))
            .unwrap_or(0);
        (0..open.len())
            .map(|k| open[(pos + k) % open.len()])
            .collect()
    }
    fn front_at(&self, clock: f32) -> Option<usize> {
        let open: Vec<usize> = (0..GATES.len())
            .filter(|&i| clock >= GATES[i].from && self.phase_at(i, clock) == Phase::Open)
            .collect();
        if open.is_empty() {
            return None;
        }
        let pos = self
            .pick
            .and_then(|p| open.iter().position(|&i| i == p as usize))
            .unwrap_or(0);
        Some(open[pos])
    }
    fn decided(&self) -> Vec<usize> {
        let mut rows = Vec::new();
        let mut rank_i = 0i32;
        for i in 0..GATES.len() {
            if self.present(i) && self.phase(i) != Phase::Open {
                let rank = self.user[i]
                    .as_ref()
                    .map(|call| 10_000 + call.order as i32)
                    .unwrap_or(rank_i);
                rows.push((rank, i));
                rank_i += 1;
            }
        }
        rows.sort_by(|a, b| b.0.cmp(&a.0));
        rows.into_iter().map(|(_, i)| i).collect()
    }
    fn at_of(&self, i: usize) -> &'static str {
        let gate = &GATES[i];
        if self.user[i].is_some() || (gate.decide_at > 0. && self.clock >= gate.decide_at) {
            "just now"
        } else {
            gate.at
        }
    }
    fn note_of(&self, i: usize) -> Option<String> {
        if let Some(call) = &self.user[i] {
            return call.note.clone();
        }
        let gate = &GATES[i];
        if gate.decide_at > 0. && self.clock >= gate.decide_at {
            gate.note.map(str::to_string)
        } else {
            None
        }
    }
    fn live(&self) -> bool {
        self.clock < LIVE_UNTIL
    }
    fn arrived_in_front(&self, index: usize) -> bool {
        let born = GATES[index].from;
        if born <= 0. {
            return false;
        }
        !(0..GATES.len())
            .any(|i| i != index && born >= GATES[i].from && self.phase_at(i, born) == Phase::Open)
    }
    fn decide(&mut self, index: usize, phase: Phase, note: Option<String>) {
        self.auto = false;
        let order = self.orders;
        self.orders = self.orders.saturating_add(1);
        self.user[index] = Some(Call { phase, note, order });
        self.leave = Some(Leave {
            index: index as u8,
            phase,
            until: self.ui + 360.,
        });
        self.editing = false;
        self.full = false;
        self.draft.clear();
        if self.pick == Some(index as u8) {
            self.pick = None;
        }
        self.note_pager();
    }
    fn approve(&mut self, index: usize) {
        self.decide(index, Phase::Approved, None);
    }
    fn reject(&mut self, index: usize) {
        self.decide(index, Phase::Rejected, None);
    }
    fn begin_edit(&mut self, index: usize) {
        self.auto = false;
        self.editing = true;
        let gate = &GATES[index];
        self.draft = if gate.kind == Kind::File {
            String::new()
        } else {
            gate.input.unwrap_or("").to_string()
        };
    }
    fn cancel_edit(&mut self) {
        self.auto = false;
        self.editing = false;
        self.draft.clear();
    }
    fn commit_edit(&mut self) {
        let Some(index) = self.stack().first().copied() else {
            return;
        };
        let text = self.draft.clone();
        if text.trim().is_empty() {
            return;
        }
        let note = if GATES[index].kind == Kind::File {
            format!("Asked for: {text}")
        } else {
            format!("Changed to: {text}")
        };
        self.decide(index, Phase::Edited, Some(note));
    }
    fn page(&mut self, dir: i32) {
        let open = self.open_ids();
        if open.len() < 2 {
            return;
        }
        self.auto = false;
        let pos = self
            .pick
            .and_then(|p| open.iter().position(|&i| i == p as usize))
            .unwrap_or(0) as i32;
        let next = (pos + dir).rem_euclid(open.len() as i32) as usize;
        self.pick = Some(open[next] as u8);
        self.editing = false;
        self.full = false;
        self.draft.clear();
    }
    fn bring(&mut self, index: usize) {
        self.auto = false;
        self.pick = Some(index as u8);
        self.editing = false;
        self.full = false;
        self.draft.clear();
    }
    fn toggle_full(&mut self) {
        self.auto = false;
        self.full = !self.full;
        self.fold_n = self.fold_n.wrapping_add(1);
    }
    fn toggle_row(&mut self, index: usize) {
        self.auto = false;
        self.row = if self.row == Some(index as u8) {
            None
        } else {
            Some(index as u8)
        };
        self.row_n = self.row_n.wrapping_add(1);
    }
    fn on_edit_key(&mut self, key: &str, ch: Option<&str>, command: bool) {
        self.auto = false;
        if key == "escape" {
            self.cancel_edit();
            return;
        }
        if key == "enter" && command {
            self.commit_edit();
            return;
        }
        if key == "enter" {
            self.draft.push('\n');
            return;
        }
        if key == "backspace" || key == "delete" {
            self.draft.pop();
            return;
        }
        if command {
            return;
        }
        if let Some(ch) = ch {
            let plain = ch.chars().count() == 1 && !ch.chars().next().unwrap_or('\0').is_control();
            if plain && self.draft.chars().count() < 800 {
                self.draft.push_str(ch);
            }
        }
    }
}

pub(super) fn approval_gates_view(
    state: &ApprovalGatesState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let open = state.open_ids();
    let decided = state.decided();
    let stopped = decided
        .iter()
        .copied()
        .find(|&i| state.phase(i) == Phase::Rejected)
        .map(|i| GATES[i].action);
    let holds: usize = open.iter().map(|&i| GATES[i].holds.len()).sum();
    let run = run_line(stopped, open.len(), holds, state.live(), state.present(0));
    let mode = if stopped.is_some() {
        3
    } else if !open.is_empty() {
        0
    } else if state.live() {
        1
    } else {
        2
    };
    div()
        .id("approval-gates")
        .w(px(W))
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(sk.text)
        .focusable()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if g.approval_gates.editing {
                return;
            }
            let key = ev.keystroke.key.as_str();
            if key == "left" || key == "right" {
                g.approval_gates.page(if key == "right" { 1 } else { -1 });
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .child(summary(state, &open, &decided, &run, mode, &sk))
        .child(pile(state, &sk, cx))
        .child(after(state, &open, &sk, cx))
        .child(done(state, &decided, &sk, cx))
        .into_any_element()
}

fn run_line(stopped: Option<&str>, open: usize, holds: usize, live: bool, any: bool) -> String {
    if let Some(action) = stopped {
        return format!("Stopped at \u{201c}{action}\u{201d}");
    }
    if open > 0 {
        let gates = plural(open, "gate", "gates");
        if holds > 0 {
            let verb = if holds == 1 { "waits" } else { "wait" };
            return format!(
                "Paused \u{2013} {} {verb} on {gates}",
                plural(holds, "step", "steps")
            );
        }
        return format!("Paused \u{2013} the run waits on {gates}");
    }
    if live {
        "Running \u{2013} nothing waits".into()
    } else if any {
        "Every gate is through".into()
    } else {
        "No approvals in this run".into()
    }
}

fn summary(
    state: &ApprovalGatesState,
    open: &[usize],
    decided: &[usize],
    run: &str,
    mode: u8,
    sk: &Skin,
) -> impl IntoElement {
    let (bg, fg, label) = match mode {
        0 => (sk.wait_bg, sk.wait_fg, "Waiting on you"),
        1 => (sk.brand_bg, sk.brand_fg, "Running"),
        3 => (sk.danger_bg, sk.danger_fg, "Stopped"),
        _ => (sk.ok_bg, sk.ok_fg, "Done"),
    };
    let mut pill = div()
        .h(px(20.))
        .px(px(7.))
        .ml_auto()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(5.))
        .rounded(px(5.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(20.))
        .whitespace_nowrap();
    if mode == 0 || mode == 1 {
        pill = pill.child(pulse(fg));
    }
    pill = pill.child(label);
    let present = (0..GATES.len()).filter(|&i| state.present(i)).count();
    let stats = div()
        .pt(px(9.))
        .pb(px(10.))
        .flex()
        .w_full()
        .child(stat("Waiting on you", open.len().to_string(), false, sk))
        .child(stat(
            "Decided",
            format!("{}/{}", decided.len(), present),
            true,
            sk,
        ))
        .child(stat("Run", run.to_string(), true, sk));
    let bar = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .pl(px(if sk.clean { 12. } else { 8. }))
        .pr(px(if sk.clean { 10. } else { 6. }))
        .pt(px(if sk.clean { 9. } else { 5. }))
        .pb(px(if sk.clean { 9. } else { 8. }))
        .child(icon(Mark::Stack, 16., sk.muted_u))
        .child(
            div()
                .flex_shrink_0()
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.strong)
                .whitespace_nowrap()
                .child("Approvals"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(sk.muted)
                .child(TASK),
        )
        .child(pill);
    let mut shell = div().w(px(W)).mb(px(14.)).rounded(px(sk.summary_r));
    if sk.clean {
        shell = shell
            .bg(sk.card)
            .shadow(sk.card_shadow.clone())
            .child(bar.border_b(px(sk.hair)).border_color(sk.line))
            .child(stats);
    } else {
        shell = shell.p(px(4.)).bg(sk.tray).child(bar).child(
            stats
                .rounded(px(12.))
                .bg(sk.card)
                .shadow(sk.card_shadow.clone()),
        );
    }
    shell
}

fn stat(label: &str, value: String, rule: bool, sk: &Skin) -> Div {
    let grow = match label {
        "Run" => 2.,
        "Decided" => 0.6,
        _ => 0.8,
    };
    let mut col = div()
        .flex_grow(grow)
        .flex_shrink(1.)
        .flex_basis(px(0.))
        .min_w(px(0.))
        .px(px(12.))
        .flex()
        .flex_col()
        .gap(px(1.));
    if rule {
        col = col.border_l(px(sk.hair)).border_color(sk.line);
    }
    col.child(
        div()
            .overflow_hidden()
            .text_ellipsis()
            .text_size(px(10.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(px(16.))
            .text_color(sk.muted)
            .whitespace_nowrap()
            .child(label.to_uppercase()),
    )
    .child(
        div()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(px(20.))
            .text_color(sk.ink)
            .font_features(nums())
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(value),
    )
}

fn pulse(color: Hsla) -> AnyElement {
    div()
        .size(px(6.))
        .rounded_full()
        .bg(color)
        .with_animation(
            "ag-pulse",
            Animation::new(Duration::from_millis(1400)).repeat(),
            |el, t| {
                let u = if t < 0.5 { t / 0.5 } else { (1. - t) / 0.5 };
                let e = ease_io(u);
                el.opacity(if t < 0.5 {
                    1. - 0.65 * e
                } else {
                    0.35 + 0.65 * e
                })
            },
        )
        .into_any_element()
}

fn pile(state: &ApprovalGatesState, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let stack = state.stack();
    let mut pile = div().relative().w(px(W)).pt(px(PEEK * 2.));
    for (slot, index) in stack.iter().skip(1).take(2).enumerate() {
        pile = pile.child(back_card(state, *index, slot, sk, cx));
    }
    if let Some(&index) = stack.first() {
        pile = pile.child(front_card(state, index, sk, cx));
    } else {
        pile = pile.child(empty_card(state, sk));
    }
    if let Some(leave) = &state.leave {
        pile = pile.child(leaving(state, leave, sk));
    }
    pile
}

fn back_card(
    state: &ApprovalGatesState,
    index: usize,
    slot: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let k = (slot + 1) as f32;
    let rest_top = PEEK * (2. - k);
    let scale = 1. - 0.05 * k;
    let op = 1. - 0.22 * k;
    let inset = W * (1. - scale) * 0.5;
    let gate = &GATES[index];
    let fresh = gate.from > 0.;
    let card = div()
        .id(format!("ag-back-{}-{}-{}", gate.id, state.loop_n, slot))
        .absolute()
        .top(px(rest_top))
        .left(px(inset))
        .right(px(inset))
        .h(px(46.))
        .rounded(px(sk.card_r))
        .bg(if sk.clean { sk.card } else { sk.tray })
        .shadow(sk.card_shadow.clone())
        .opacity(op)
        .cursor_pointer()
        .hover(|s| s.opacity(1.))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.approval_gates.bring(index);
            cx.notify();
        }));
    if !fresh {
        return card.into_any_element();
    }
    let from_top = rest_top - 12.;
    card.with_animation(
        format!("ag-behind-{}-{}", gate.id, state.loop_n),
        Animation::new(Duration::from_millis(420)).with_easing(ease),
        move |el, t| {
            let s = 0.9 + (scale - 0.9) * t;
            let pad = W * (1. - s) * 0.5;
            el.top(px(from_top + (rest_top - from_top) * t))
                .left(px(pad))
                .right(px(pad))
                .opacity(op * t)
        },
    )
    .into_any_element()
}

fn leaving(state: &ApprovalGatesState, leave: &Leave, sk: &Skin) -> AnyElement {
    let gate = &GATES[leave.index as usize];
    let rejected = leave.phase == Phase::Rejected;
    let body = leave_body(gate, leave.phase, sk);
    let id = format!(
        "ag-leave-{}-{}-{}",
        gate.id, state.loop_n, leave.until as u32
    );
    if rejected {
        body.with_animation(
            id,
            Animation::new(Duration::from_millis(360)),
            move |el, t| {
                let (x, y, opacity, scale) = shake(t);
                let pad = W * (1. - scale) * 0.5;
                el.top(px(PEEK * 2. + y))
                    .left(px(pad + x))
                    .right(px(pad - x))
                    .opacity(opacity)
            },
        )
        .into_any_element()
    } else {
        body.with_animation(
            id,
            Animation::new(Duration::from_millis(360)).with_easing(ease),
            |el, t| {
                let scale = 1. - 0.04 * t;
                let pad = W * (1. - scale) * 0.5;
                el.top(px(PEEK * 2. + 36. * t))
                    .left(px(pad))
                    .right(px(pad))
                    .opacity(1. - t)
            },
        )
        .into_any_element()
    }
}

fn shake(t: f32) -> (f32, f32, f32, f32) {
    if t < 0.2 {
        let e = ease(t / 0.2);
        (-4. * e, 0., 1., 1.)
    } else if t < 0.4 {
        let e = ease((t - 0.2) / 0.2);
        (-4. + 7. * e, 0., 1., 1.)
    } else {
        let e = ease((t - 0.4) / 0.6);
        (3. * (1. - e), 36. * e, 1. - e, 1. - 0.04 * e)
    }
}

fn leave_body(gate: &Gate, phase: Phase, sk: &Skin) -> Div {
    let (bg, fg, bits) = if phase == Phase::Rejected {
        (sk.danger_bg, sk.danger_fg, sk.danger_u)
    } else {
        (sk.ok_bg, sk.ok_fg, sk.ok_u)
    };
    let top = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(avatar(gate, sk))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.))
                .text_color(sk.muted)
                .child(gate.agent),
        )
        .child(badge(phase.word(), bg, fg, bits, None));
    let action = div()
        .text_size(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(22.))
        .text_color(sk.strong)
        .whitespace_normal()
        .child(gate.action);
    let card = div()
        .absolute()
        .top(px(PEEK * 2.))
        .left(px(0.))
        .right(px(0.))
        .rounded(px(sk.card_r))
        .shadow(sk.float_shadow.clone());
    if sk.clean {
        card.bg(sk.card)
            .p(px(14.))
            .px(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(top)
            .child(action)
    } else {
        card.bg(sk.tray)
            .p(px(4.))
            .flex()
            .flex_col()
            .child(top.pl(px(6.)).pr(px(4.)).pt(px(4.)).pb(px(8.)))
            .child(
                div()
                    .p(px(12.))
                    .rounded(px(12.))
                    .bg(sk.card)
                    .shadow(sk.card_shadow.clone())
                    .child(action),
            )
    }
}

fn empty_card(state: &ApprovalGatesState, sk: &Skin) -> AnyElement {
    let stopped = state
        .decided()
        .into_iter()
        .find(|&i| state.phase(i) == Phase::Rejected);
    let (title, sub, mark, bg, fg, bits) = if let Some(index) = stopped {
        (
            "The run stopped",
            format!(
                "\u{201c}{}\u{201d} was rejected \u{2013} nothing after it runs",
                GATES[index].action
            ),
            Mark::Cross,
            sk.danger_bg,
            sk.danger_fg,
            sk.danger_u,
        )
    } else if state.live() {
        (
            "Nothing waits for you",
            "New requests show up here as the agents ask".into(),
            Mark::Check,
            sk.ok_bg,
            sk.ok_fg,
            sk.ok_u,
        )
    } else if (0..GATES.len()).any(|i| state.present(i)) {
        (
            "Every gate is through",
            "The run needed you for nothing else".into(),
            Mark::Check,
            sk.ok_bg,
            sk.ok_fg,
            sk.ok_u,
        )
    } else {
        (
            "No approvals in this run",
            "The run needed you for nothing else".into(),
            Mark::Check,
            sk.ok_bg,
            sk.ok_fg,
            sk.ok_u,
        )
    };
    let card = div()
        .min_h(px(FLOOR))
        .w(px(W))
        .rounded(px(sk.card_r))
        .bg(sk.well)
        .px(px(16.))
        .py(px(22.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .child(
            div()
                .size(px(26.))
                .mb(px(4.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(bg)
                .text_color(fg)
                .child(icon(mark, 12., bits)),
        )
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.ink)
                .child(title),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(sk.muted)
                .text_align(TextAlign::Center)
                .whitespace_normal()
                .child(sub),
        );
    rise(card, format!("ag-empty-{}", state.loop_n), false)
}

fn front_card(
    state: &ApprovalGatesState,
    index: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let gate = &GATES[index];
    let into = state.arrived_in_front(index);
    let card = shell(state, gate, index, sk, cx);
    rise(
        card,
        format!(
            "ag-{}-{}-{}",
            if into { "in" } else { "rise" },
            gate.id,
            state.loop_n
        ),
        into,
    )
}

fn rise(card: Div, id: String, into: bool) -> AnyElement {
    let ms = if into { 420 } else { 380 };
    card.relative()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(ms)).with_easing(ease),
            move |el, t| {
                let (o0, y0, s0) = if into {
                    (0., -14., 0.97)
                } else {
                    (0.6, -PEEK, 0.96)
                };
                let s = s0 + (1. - s0) * t;
                el.opacity(o0 + (1. - o0) * t)
                    .top(px(y0 * (1. - t)))
                    .w(px(W * s))
                    .ml(px(W * (1. - s) * 0.5))
            },
        )
        .into_any_element()
}

fn shell(
    state: &ApprovalGatesState,
    gate: &Gate,
    index: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> Div {
    let top = card_top(gate, state.at_of(index), sk);
    let mid = middle(state, gate, index, sk, cx);
    let actions = actions(state, gate, index, sk, cx);
    if sk.clean {
        div()
            .min_h(px(FLOOR))
            .w(px(W))
            .rounded(px(sk.card_r))
            .bg(sk.card)
            .shadow(sk.float_shadow.clone())
            .pt(px(14.))
            .pb(px(14.))
            .px(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(top)
            .children(mid)
            .child(actions.mt_auto().pt(px(4.)))
    } else {
        div()
            .min_h(px(FLOOR))
            .w(px(W))
            .rounded(px(sk.card_r))
            .bg(sk.tray)
            .shadow(sk.float_shadow.clone())
            .p(px(4.))
            .flex()
            .flex_col()
            .child(top.pl(px(6.)).pr(px(4.)).pt(px(4.)).pb(px(8.)))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .p(px(12.))
                    .rounded(px(12.))
                    .bg(sk.card)
                    .shadow(sk.card_shadow.clone())
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .children(mid),
            )
            .child(actions.px(px(2.)).pt(px(6.)).pb(px(2.)))
    }
}

fn card_top(gate: &Gate, at: &str, sk: &Skin) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .child(avatar(gate, sk))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .overflow_hidden()
                .text_size(px(12.))
                .line_height(px(16.))
                .child(div().flex_shrink_0().text_color(sk.text).child(gate.agent))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_color(sk.muted)
                        .child(format!(" \u{00b7} {} \u{00b7} {at}", gate.kind.who())),
                ),
        )
        .child(badge(
            "Blocking",
            sk.wait_bg,
            sk.wait_fg,
            sk.wait_u,
            Some(Mark::Lock),
        ))
}

fn avatar(gate: &Gate, sk: &Skin) -> Div {
    let mut face = div()
        .size(px(20.))
        .rounded(px(5.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(sk.card)
        .shadow(sk.card_shadow.clone());
    face = match gate.logo {
        1 => face.child(icon(Mark::Claude, 12., 0)),
        2 => face.child(icon(Mark::Spark, 12., 0)),
        _ => face
            .text_size(px(9.))
            .line_height(px(9.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(sk.text)
            .child(initials(gate.agent)),
    };
    face
}

fn badge(label: &str, bg: Hsla, fg: Hsla, bits: u32, mark: Option<Mark>) -> Div {
    let mut el = div()
        .h(px(20.))
        .px(px(7.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(4.))
        .rounded(px(5.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(20.))
        .whitespace_nowrap();
    if let Some(mark) = mark {
        el = el.child(icon(mark, 11., bits));
    }
    el.child(label.to_string())
}

fn middle(
    state: &ApprovalGatesState,
    gate: &Gate,
    index: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> Vec<AnyElement> {
    let mut parts = Vec::new();
    parts.push(
        div()
            .text_size(px(15.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(px(22.))
            .text_color(sk.strong)
            .whitespace_normal()
            .child(gate.action)
            .into_any_element(),
    );
    parts.push(
        div()
            .mt(px(-6.))
            .text_size(px(12.5))
            .line_height(px(18.))
            .text_color(sk.text)
            .whitespace_normal()
            .child(gate.reason)
            .into_any_element(),
    );
    let label = if state.editing && gate.kind == Kind::File {
        "What should change?"
    } else {
        gate.kind.section()
    };
    let mut section = div().flex().flex_col().gap(px(6.)).child(kicker(label, sk));
    if state.editing {
        section = section.child(editor(state, gate, sk, cx));
    } else if !gate.diff.is_empty() {
        section = section.child(diff_block(
            gate,
            state.full,
            if state.full { 260. } else { 128. },
            &format!("ag-diff-{}-{}", gate.id, state.loop_n),
            sk,
        ));
    } else if let Some(input) = gate.input {
        section = section.child(prose(
            input,
            gate.kind == Kind::Tool,
            if state.full { 260. } else { 128. },
            &format!("ag-in-{}-{}", gate.id, state.loop_n),
            sk,
        ));
    }
    parts.push(section.into_any_element());
    if !gate.context.is_empty() || !gate.files.is_empty() {
        parts.push(extra(state, gate, index, sk, cx));
    }
    parts
}

fn extra(
    state: &ApprovalGatesState,
    gate: &Gate,
    _index: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let open = state.full;
    let fill = sk.fill;
    let ink = sk.ink;
    let chev = icon(Mark::Chevron(if open { 1 } else { 0 }), 12., sk.faint_u);
    let button = div()
        .id(format!("ag-more-{}-{}", gate.id, state.loop_n))
        .h(px(22.))
        .pl(px(6.))
        .pr(px(6.))
        .ml(px(-6.))
        .mt(px(-2.))
        .mb(px(-4.))
        .self_start()
        .flex()
        .items_center()
        .gap(px(4.))
        .rounded(px(5.))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(16.))
        .text_color(sk.text)
        .cursor_pointer()
        .hover(move |s| s.bg(fill).text_color(ink))
        .on_click(cx.listener(|g, _, _, cx| {
            g.approval_gates.toggle_full();
            cx.notify();
        }))
        .child(if open { "Less context" } else { "Full context" })
        .child(chev);
    let mut block = div().flex().flex_col().child(button);
    if open {
        let h = extra_h(gate);
        let body = extra_body(gate, sk);
        block = block.child(
            div()
                .overflow_hidden()
                .with_animation(
                    format!("ag-fold-{}-{}", gate.id, state.fold_n),
                    Animation::new(Duration::from_millis(300)).with_easing(ease),
                    move |el, t| el.h(px(h * t)).opacity(t),
                )
                .child(body),
        );
    }
    block.into_any_element()
}

fn extra_h(gate: &Gate) -> f32 {
    let mut h = 10.;
    if !gate.context.is_empty() {
        h += 22. + gate.context.len() as f32 * 20.;
    }
    if !gate.files.is_empty() {
        h += 28. + 22.;
    }
    h
}

fn extra_body(gate: &Gate, sk: &Skin) -> Div {
    let mut body = div().pt(px(10.)).flex().flex_col().gap(px(10.));
    if !gate.context.is_empty() {
        let mut list = div().flex().flex_col().gap(px(2.));
        for (n, step) in gate.context.iter().enumerate() {
            list = list.child(
                div()
                    .flex()
                    .gap(px(6.))
                    .child(
                        div()
                            .w(px(14.))
                            .text_align(TextAlign::Right)
                            .text_size(px(11.))
                            .line_height(px(18.))
                            .text_color(sk.faint)
                            .font_features(nums())
                            .child(format!("{}", n + 1)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(12.))
                            .line_height(px(18.))
                            .text_color(sk.text)
                            .whitespace_normal()
                            .child(*step),
                    ),
            );
        }
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(kicker("Before this", sk))
                .child(list),
        );
    }
    if !gate.files.is_empty() {
        let mut chips = div().flex().flex_wrap().gap(px(6.));
        for file in gate.files {
            chips = chips.child(
                div()
                    .max_w(px(W - 48.))
                    .h(px(20.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .px(px(7.))
                    .flex()
                    .items_center()
                    .rounded(px(5.))
                    .bg(sk.fill)
                    .font_family("Menlo")
                    .text_size(px(11.5))
                    .line_height(px(20.))
                    .text_color(sk.text)
                    .child(*file),
            );
        }
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(kicker("Touches", sk))
                .child(chips),
        );
    }
    body
}

fn kicker(label: &str, sk: &Skin) -> Div {
    div()
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(16.))
        .text_color(sk.muted)
        .child(label.to_uppercase())
}

fn diff_block(gate: &Gate, _full: bool, max_h: f32, id: &str, sk: &Skin) -> impl IntoElement {
    let mut block = div()
        .id(id.to_string())
        .max_h(px(max_h))
        .overflow_y_scroll()
        .rounded(px(8.))
        .bg(sk.well)
        .shadow(vec![inset_line(sk.line, sk.hair)])
        .py(px(6.))
        .flex()
        .flex_col()
        .gap(px(8.));
    for patch in gate.diff {
        let mut lines = div()
            .font_family("Menlo")
            .text_size(px(11.5))
            .line_height(px(18.));
        for line in patch.lines {
            let (bg, fg, sign) = match line.kind {
                2 => (Some(sk.add_bg), sk.add_fg, "+"),
                1 => (Some(sk.del_bg), sk.del_fg, "\u{2212}"),
                _ => (None, sk.ink, " "),
            };
            let mut row = div()
                .flex()
                .items_start()
                .pl(px(8.))
                .pr(px(10.))
                .text_color(fg);
            if let Some(bg) = bg {
                row = row.bg(bg);
            }
            let sign_color = if line.kind == 0 { sk.faint } else { fg };
            lines = lines.child(
                row.child(
                    div()
                        .w(px(14.))
                        .flex_shrink_0()
                        .text_color(sign_color)
                        .child(sign),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_normal()
                        .child(line.text),
                ),
            );
        }
        block = block.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .px(px(10.))
                        .font_family("Menlo")
                        .text_size(px(11.))
                        .line_height(px(16.))
                        .text_color(sk.muted)
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(patch.file),
                )
                .child(lines),
        );
    }
    block
}

fn prose(text: &str, mono: bool, max_h: f32, id: &str, sk: &Skin) -> impl IntoElement {
    let mut block = div()
        .id(id.to_string())
        .max_h(px(max_h))
        .overflow_y_scroll()
        .rounded(px(8.))
        .bg(sk.well)
        .shadow(vec![inset_line(sk.line, sk.hair)])
        .p(px(8.))
        .px(px(10.))
        .text_size(px(if mono { 11.5 } else { 12. }))
        .line_height(px(18.))
        .text_color(sk.ink);
    if mono {
        block = block.font_family("Menlo");
    }
    for line in text.split('\n') {
        block = block.child(
            div()
                .min_h(px(18.))
                .whitespace_normal()
                .child(if line.is_empty() {
                    " ".to_string()
                } else {
                    line.to_string()
                }),
        );
    }
    block
}

fn editor(
    state: &ApprovalGatesState,
    gate: &Gate,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let draft = state.draft.clone();
    let empty = draft.is_empty();
    let placeholder = gate.kind == Kind::File;
    let rows = if gate.kind == Kind::File {
        72.
    } else {
        let n = draft.split('\n').count().clamp(2, 8) + 1;
        (n as f32 * 18. + 16.).max(72.)
    };
    let mut field = div()
        .id(format!("ag-edit-{}-{}", gate.id, state.loop_n))
        .min_h(px(rows))
        .w_full()
        .p(px(8.))
        .px(px(10.))
        .rounded(px(8.))
        .bg(sk.card)
        .shadow(vec![inset_line(sk.faint, sk.hair)])
        .text_size(px(if gate.kind == Kind::Tool { 11.5 } else { 12. }))
        .line_height(px(18.))
        .text_color(sk.ink)
        .focusable()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.clone();
            let ch = ev.keystroke.key_char.clone();
            let command = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
            g.approval_gates.on_edit_key(&key, ch.as_deref(), command);
            cx.stop_propagation();
            cx.notify();
        }));
    if gate.kind == Kind::Tool {
        field = field.font_family("Menlo");
    }
    if empty && placeholder {
        field = field.child(
            div()
                .text_color(sk.faint)
                .whitespace_normal()
                .child("e.g. Keep the old price for existing customers"),
        );
    } else if empty {
        field = field.child(div().min_h(px(18.)).child(" "));
    } else {
        let lines: Vec<&str> = draft.split('\n').collect();
        let last = lines.len().saturating_sub(1);
        for (n, line) in lines.iter().enumerate() {
            let mut row = div()
                .min_h(px(18.))
                .whitespace_normal()
                .child(if line.is_empty() {
                    " ".to_string()
                } else {
                    (*line).to_string()
                });
            if n == last {
                row = row.flex().items_center().child(caret(sk));
            }
            field = field.child(row);
        }
    }
    field
}

fn caret(sk: &Skin) -> AnyElement {
    div()
        .ml(px(1.))
        .w(px(1.))
        .h(px(14.))
        .bg(sk.ink)
        .with_animation(
            "ag-caret",
            Animation::new(Duration::from_millis(1000)).repeat(),
            |el, t| el.opacity(if t < 0.5 { 1. } else { 0. }),
        )
        .into_any_element()
}

fn actions(
    state: &ApprovalGatesState,
    gate: &Gate,
    index: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> Div {
    if state.editing {
        let ready = !state.draft.trim().is_empty();
        return div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_wrap()
            .child(div().flex_1())
            .child(press(
                format!("ag-cancel-{}", gate.id),
                "Cancel".into(),
                2,
                None,
                true,
                sk,
                cx,
                |s| s.cancel_edit(),
            ))
            .child(press(
                format!("ag-save-{}", gate.id),
                "Approve with changes".into(),
                1,
                None,
                ready,
                sk,
                cx,
                |s| s.commit_edit(),
            ));
    }
    let ask = if gate.kind == Kind::File {
        "Ask for changes"
    } else {
        "Edit"
    };
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .flex_wrap()
        .child(press(
            format!("ag-edit-btn-{}", gate.id),
            ask.into(),
            2,
            Some(Mark::Pencil),
            true,
            sk,
            cx,
            move |s| s.begin_edit(index),
        ))
        .child(div().flex_1())
        .child(press(
            format!("ag-no-{}", gate.id),
            "Reject".into(),
            0,
            None,
            true,
            sk,
            cx,
            move |s| s.reject(index),
        ))
        .child(press(
            format!("ag-yes-{}", gate.id),
            "Approve".into(),
            1,
            None,
            true,
            sk,
            cx,
            move |s| s.approve(index),
        ))
}

fn press(
    id: String,
    label: String,
    kind: u8,
    mark: Option<Mark>,
    enabled: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
    go: impl Fn(&mut ApprovalGatesState) + 'static,
) -> AnyElement {
    let mut el = div()
        .id(id)
        .h(px(30.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(7.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(16.))
        .whitespace_nowrap();
    el = if kind == 2 {
        el.pl(px(6.)).pr(px(8.))
    } else {
        el.px(px(12.))
    };
    el = match kind {
        1 => el.bg(sk.solid).text_color(sk.on_solid),
        2 => el.text_color(sk.text),
        _ => el
            .bg(sk.card)
            .text_color(sk.ink)
            .shadow(sk.card_shadow.clone()),
    };
    if let Some(mark) = mark {
        el = el.child(icon(mark, 14., sk.muted_u));
    }
    el = el.child(label);
    if !enabled {
        return el.opacity(0.4).into_any_element();
    }
    let fill = sk.fill;
    let ink = sk.ink;
    let well = sk.well;
    el = el.cursor_pointer();
    el = match kind {
        1 => el.hover(|s| s.opacity(0.88)),
        2 => el.hover(move |s| s.bg(fill).text_color(ink)),
        _ => el.hover(move |s| s.bg(well)),
    };
    el.on_click(cx.listener(move |g, _, _, cx| {
        go(&mut g.approval_gates);
        cx.notify();
    }))
    .into_any_element()
}

fn after(
    state: &ApprovalGatesState,
    open: &[usize],
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let n = open.len();
    let pos = if n == 0 {
        0
    } else {
        state
            .pick
            .and_then(|p| open.iter().position(|&i| i == p as usize))
            .unwrap_or(0)
            + 1
    };
    let on = n > 1;
    let pager = div()
        .flex()
        .items_center()
        .gap(px(2.))
        .flex_shrink_0()
        .mt(px(-4.))
        .mr(px(-2.))
        .mb(px(-4.))
        .child(page_btn("ag-prev", -1, sk, cx))
        .child(
            div()
                .min_w(px(44.))
                .text_align(TextAlign::Center)
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .font_features(nums())
                .child(format!("{pos} of {n}")),
        )
        .child(page_btn("ag-next", 1, sk, cx));
    let pager = if on && !state.pager_left {
        pager.opacity(1.).into_any_element()
    } else {
        let start = if on { 0. } else { 1. };
        let end = if on { 1. } else { 0. };
        let n = state.pager_n;
        pager
            .with_animation(
                format!("ag-pager-{on}-{}-{n}", state.loop_n),
                Animation::new(Duration::from_millis(200)).with_easing(ease_css),
                move |el, t| el.opacity(start + (end - start) * t),
            )
            .into_any_element()
    };
    let mut row = div()
        .w(px(W))
        .min_h(px(36.))
        .pt(px(10.))
        .px(px(2.))
        .flex()
        .items_center()
        .gap(px(12.));
    if let Some(&index) = state.stack().first() {
        let holds = GATES[index].holds;
        if !holds.is_empty() {
            let names = holds.join(", ");
            let line = div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.wait_fg)
                .child(icon(Mark::Lock, 11., sk.wait_u))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .overflow_hidden()
                        .child(
                            div()
                                .flex_shrink_0()
                                .whitespace_nowrap()
                                .child(format!(
                                    "Holds {}: ",
                                    plural(holds.len(), "step", "steps")
                                )),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .text_color(sk.muted)
                                .child(names),
                        ),
                );
            row = row.child(line.with_animation(
                format!("ag-holds-{}-{}", GATES[index].id, state.loop_n),
                Animation::new(Duration::from_millis(300)).with_easing(ease_css),
                |el, t| el.opacity(t),
            ));
        }
    }
    row.child(pager)
}

fn page_btn(id: &str, dir: i32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let fill = sk.fill;
    let ink = sk.ink;
    div()
        .id(id.to_string())
        .size(px(24.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(sk.muted)
        .cursor_pointer()
        .hover(move |s| s.bg(fill).text_color(ink))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.approval_gates.page(dir);
            cx.notify();
        }))
        .child(icon(
            Mark::Chevron(if dir < 0 { 2 } else { 3 }),
            12.,
            sk.muted_u,
        ))
        .into_any_element()
}

fn done(
    state: &ApprovalGatesState,
    decided: &[usize],
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    if decided.is_empty() {
        return div().into_any_element();
    }
    let mut rows = div().flex().flex_col().gap(px(3.));
    for index in decided {
        rows = rows.child(decided_row(state, *index, sk, cx));
    }
    let label = kicker("Decided", sk);
    let mut block = div().w(px(W)).mt(px(6.));
    if sk.clean {
        block = block.flex().flex_col().gap(px(6.)).child(label).child(rows);
    } else {
        block = block
            .p(px(4.))
            .rounded(px(14.))
            .bg(sk.tray)
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(label.px(px(8.)).pt(px(2.)))
            .child(rows);
    }
    block.into_any_element()
}

fn decided_row(
    state: &ApprovalGatesState,
    index: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let gate = &GATES[index];
    let phase = state.phase(index);
    let open = state.row == Some(index as u8);
    let rejected = phase == Phase::Rejected;
    let well = sk.well;
    let (mark_bg, mark_u, mark) = if rejected {
        (sk.danger_bg, sk.danger_u, Mark::Cross)
    } else {
        (sk.fill, sk.muted_u, Mark::Check)
    };
    let head = div()
        .id(format!("ag-row-{}-{}", gate.id, state.loop_n))
        .h(px(32.))
        .px(px(9.))
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(9.))
        .cursor_pointer()
        .hover(move |s| s.bg(well))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.approval_gates.toggle_row(index);
            cx.notify();
        }))
        .child(
            div()
                .size(px(14.))
                .rounded_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(mark_bg)
                .child(icon(mark, 10., mark_u)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.))
                .line_height(px(32.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.ink)
                .child(gate.action),
        )
        .child(
            div()
                .flex_shrink_0()
                .max_w(px(120.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(11.5))
                .line_height(px(32.))
                .text_color(sk.muted)
                .child(gate.agent),
        )
        .child(outcome(phase, state.at_of(index), sk))
        .child(icon(
            Mark::Chevron(if open { 1 } else { 0 }),
            12.,
            sk.faint_u,
        ));
    let mut row = div()
        .rounded(px(9.))
        .bg(sk.card)
        .shadow(sk.card_shadow.clone())
        .child(head);
    if open {
        let note = state.note_of(index);
        let h = row_h(gate, note.is_some());
        row = row.child(
            div()
                .overflow_hidden()
                .with_animation(
                    format!("ag-row-open-{}-{}", gate.id, state.row_n),
                    Animation::new(Duration::from_millis(300)).with_easing(ease),
                    move |el, t| el.h(px(h * t)).opacity(t),
                )
                .child(row_body(gate, phase, note, sk)),
        );
    }
    if let Some(call) = &state.user[index] {
        let order = call.order;
        return row
            .with_animations(
                format!("ag-land-{}-{}-{}", gate.id, order, state.loop_n),
                vec![
                    Animation::new(Duration::from_millis(120)),
                    Animation::new(Duration::from_millis(420)).with_easing(ease),
                ],
                |el, ix, t| {
                    if ix == 0 {
                        el.opacity(0.).mt(px(-10.))
                    } else {
                        el.opacity(t).mt(px(-10. * (1. - t))).mx(px(8. * (1. - t)))
                    }
                },
            )
            .into_any_element();
    }
    row.into_any_element()
}

fn outcome(phase: Phase, at: &str, sk: &Skin) -> Div {
    let mut el = div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .text_size(px(11.5))
        .line_height(px(32.))
        .text_color(sk.text);
    if phase == Phase::Rejected {
        el = el.child(
            div()
                .h(px(18.))
                .px(px(6.))
                .flex()
                .items_center()
                .rounded(px(5.))
                .bg(sk.danger_bg)
                .text_color(sk.danger_fg)
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .line_height(px(18.))
                .child("Stopped the run"),
        );
    } else {
        el = el.child(phase.word());
    }
    el.child(
        div()
            .line_height(px(32.))
            .text_color(sk.faint)
            .child(format!(" \u{00b7} {at}")),
    )
}

fn row_h(gate: &Gate, note: bool) -> f32 {
    let mut h = 46.;
    if note {
        h += 62.;
    }
    if gate.input.is_some() || !gate.diff.is_empty() {
        h += 130.;
    }
    h
}

fn row_body(gate: &Gate, phase: Phase, note: Option<String>, sk: &Skin) -> Div {
    let mut body = div()
        .pb(px(10.))
        .pl(px(31.))
        .pr(px(10.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(sk.text)
                .whitespace_normal()
                .child(gate.reason),
        );
    if let Some(note) = note {
        let bad = phase == Phase::Rejected;
        body = body.child(
            div()
                .p(px(8.))
                .px(px(10.))
                .rounded(px(8.))
                .bg(if bad { sk.danger_bg } else { sk.well })
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(if bad { sk.danger_fg } else { sk.text })
                .whitespace_normal()
                .child(note),
        );
    }
    if !gate.diff.is_empty() {
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(kicker(gate.kind.section(), sk))
                .child(diff_block(
                    gate,
                    false,
                    88.,
                    &format!("ag-row-diff-{}", gate.id),
                    sk,
                )),
        );
    } else if let Some(input) = gate.input {
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(kicker(gate.kind.section(), sk))
                .child(prose(
                    input,
                    gate.kind == Kind::Tool,
                    88.,
                    &format!("ag-row-in-{}", gate.id),
                    sk,
                )),
        );
    }
    body
}
