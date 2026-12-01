//! Agent Steering — queue a note for the next step or interrupt now.
//!
//! Gallery wiring: clicks and typing update `Gallery::steering`
//! (`draft`, `queue`, `run_status`, `auto_play`, `steps`, and demo timing).

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;

const TICK_MS: f32 = 50.;
const TITLE: &str = "Migrate users table";
const AGENT: &str = "Opus 5.5";
const NOTE_C: &str = "Use Postgres 16 syntax – prod isn't on 17 yet";
const NOTE_L: &str = "Keep the old users view for a week";
const WRITE_TITLE: &str = "Write migration 0042 for Postgres 16";
const PLACEHOLDER: &str = "Steer the agent…";

const STEP_DUR: [f32; 5] = [1_400., 4_600., 5_200., 2_600., 1_800.];

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunStatus {
    Running,
    Paused,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StepStatus {
    Pending,
    Active,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Picked {
    Now,
    Next,
}

struct PlanNote {
    id: u32,
    text: &'static str,
    picked: Option<Picked>,
    glide: bool,
}

struct Step {
    title: &'static str,
    status: StepStatus,
    done_ms: Option<f32>,
    active_ms: f32,
    notes: Vec<PlanNote>,
}

struct Queued {
    id: u32,
    text: &'static str,
}

struct Typing {
    full: &'static str,
    at: usize,
    wait: f32,
    after_send: f32,
    sent: bool,
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn fade(color: u32, factor: f32) -> u32 {
    let a = ((color & 0xff) as f32 * factor).round() as u32;
    (color & 0xffff_ff00) | a.min(255)
}

/// Clean card: `0 0 0 0.5px` line, `0 1px 1px -1px rgba(0,0,0,.1)`, `0 1px 2px rgba(0,0,0,.05)`.
/// Default card: `0 0 0 1px` line, `0 1px 2px rgba(0,0,0,.04)`.
fn card_shadow(clean: bool, line: u32) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(line)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(line)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

fn inset_rule(spread: f32, color: u32) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), hue(color))
        .spread_radius(px(spread))
        .inset()]
}

fn ring(spread: f32, color: u32) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread))]
}

fn steer_ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let c1 = 0.32_f32;
    let c3 = 0.24_f32;
    1. + (c3 - 1.) * (2. * t).powi(2) + (c1 - c3) * (2. * t).powi(3) / 2.
}

fn fmt_elapsed(ms: f32) -> String {
    let t = (ms.max(0.) / 1_000.).floor() as u32;
    if t < 60 {
        return format!("{t}s");
    }
    let m = t / 60;
    let s = t % 60;
    if m < 60 {
        return format!("{m}m {s:02}s");
    }
    let h = m / 60;
    format!("{h}h {:02}m", m % 60)
}

fn fmt_step(ms: f32) -> String {
    if ms < 6_000. {
        return format!("{:.1}s", (ms.max(0.) / 1_000.));
    }
    fmt_elapsed(ms)
}

pub(super) struct SteeringState {
    pub(super) draft: String,
    pub(super) auto_play: bool,
    pub(super) steps: [Step; 5],
    pub(super) queue: Vec<Queued>,
    run_status: RunStatus,
    pub(super) run_ms: f32,
    pub(super) active: Option<usize>,
    next_id: u32,
    typing: Option<Typing>,
    demo_t: f32,
    demo_phase: u8,
    done_wait: f32,
    live: String,
    pending_start: Option<(usize, f32)>,
}

impl SteeringState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            draft: String::new(),
            auto_play: true,
            steps: [
                Step {
                    title: "Read schema and 14 migrations",
                    status: StepStatus::Done,
                    done_ms: Some(1_400.),
                    active_ms: 0.,
                    notes: vec![],
                },
                Step {
                    title: "Plan the split into accounts and profiles",
                    status: StepStatus::Pending,
                    done_ms: None,
                    active_ms: 0.,
                    notes: vec![],
                },
                Step {
                    title: "Write migration 0042_split_users",
                    status: StepStatus::Pending,
                    done_ms: None,
                    active_ms: 0.,
                    notes: vec![],
                },
                Step {
                    title: "Dry run on staging",
                    status: StepStatus::Pending,
                    done_ms: None,
                    active_ms: 0.,
                    notes: vec![],
                },
                Step {
                    title: "Open a pull request for review",
                    status: StepStatus::Pending,
                    done_ms: None,
                    active_ms: 0.,
                    notes: vec![],
                },
            ],
            queue: Vec::new(),
            run_status: RunStatus::Running,
            run_ms: 126_000.,
            active: None,
            next_id: 1,
            typing: None,
            demo_t: 0.,
            demo_phase: 0,
            done_wait: 0.,
            live: String::new(),
            pending_start: None,
        };
        state.schedule_step(1, 200.);
        state
    }

    pub(super) fn status(&self) -> RunStatus {
        self.run_status
    }

    pub(super) fn tick(&mut self) {
        self.demo_t += TICK_MS;
        if self.run_status == RunStatus::Running {
            self.run_ms += TICK_MS;
        }
        self.tick_typing();
        if self.active.is_none() {
            if let Some((index, wait)) = self.pending_start {
                let left = wait - TICK_MS;
                if left <= 0. {
                    self.pending_start = None;
                    self.begin_step(index);
                } else {
                    self.pending_start = Some((index, left));
                }
            }
        }
        if let Some(index) = self.active {
            if self.run_status == RunStatus::Running {
                self.steps[index].active_ms += TICK_MS;
                if self.steps[index].active_ms >= STEP_DUR[index] {
                    self.finish_step(index);
                }
            }
        } else if self.run_status == RunStatus::Done {
            self.done_wait += TICK_MS;
            if self.done_wait >= 4_000. {
                self.reset_demo();
            }
        }
        if self.auto_play {
            self.tick_demo();
        }
    }

    fn reset_inner(&mut self) {
        self.steps = [
            Step {
                title: "Read schema and 14 migrations",
                status: StepStatus::Done,
                done_ms: Some(1_400.),
                active_ms: 0.,
                notes: vec![],
            },
            Step {
                title: "Plan the split into accounts and profiles",
                status: StepStatus::Pending,
                done_ms: None,
                active_ms: 0.,
                notes: vec![],
            },
            Step {
                title: "Write migration 0042_split_users",
                status: StepStatus::Pending,
                done_ms: None,
                active_ms: 0.,
                notes: vec![],
            },
            Step {
                title: "Dry run on staging",
                status: StepStatus::Pending,
                done_ms: None,
                active_ms: 0.,
                notes: vec![],
            },
            Step {
                title: "Open a pull request for review",
                status: StepStatus::Pending,
                done_ms: None,
                active_ms: 0.,
                notes: vec![],
            },
        ];
        self.queue.clear();
        self.draft.clear();
        self.run_status = RunStatus::Running;
        self.run_ms = 126_000.;
        self.active = None;
        self.typing = None;
        self.demo_t = 0.;
        self.demo_phase = 0;
        self.done_wait = 0.;
        self.live.clear();
        self.pending_start = None;
        self.schedule_step(1, 200.);
    }

    fn reset_demo(&mut self) {
        self.reset_inner();
    }

    fn schedule_step(&mut self, index: usize, delay: f32) {
        self.pending_start = Some((index, delay));
    }

    fn tick_demo(&mut self) {
        match self.demo_phase {
            0 if self.demo_t >= 900. => {
                self.start_typing(NOTE_C);
                self.demo_phase = 1;
            }
            1 if self.queue.iter().any(|q| q.text == NOTE_C) => {
                let at = 200. + STEP_DUR[1] + 900.;
                if self.demo_t >= at {
                    self.start_typing(NOTE_L);
                    self.demo_phase = 2;
                }
            }
            2 if self.queue.iter().any(|q| q.text == NOTE_L) => {
                let at = 200. + STEP_DUR[1] + 900. + 1_292. + 1_400.;
                if self.demo_t >= at {
                    if let Some(q) = self.queue.iter().find(|q| q.text == NOTE_L).map(|q| q.id) {
                        self.interrupt_queued(q);
                    }
                    self.demo_phase = 3;
                }
            }
            _ => {}
        }
    }

    fn start_typing(&mut self, full: &'static str) {
        self.typing = Some(Typing {
            full,
            at: 0,
            wait: 0.,
            after_send: 420.,
            sent: false,
        });
        self.draft.clear();
    }

    fn tick_typing(&mut self) {
        let Some(mut typing) = self.typing.take() else {
            return;
        };
        if typing.at < typing.full.len() {
            typing.wait += TICK_MS;
            if typing.wait >= 38. {
                typing.wait = 0.;
                let ch = typing.full[typing.at..].chars().next().unwrap();
                typing.at += ch.len_utf8();
                self.draft.push(ch);
            }
            self.typing = Some(typing);
            return;
        }
        if !typing.sent {
            typing.after_send -= TICK_MS;
            if typing.after_send <= 0. {
                self.queue_draft(false);
                typing.sent = true;
            }
            self.typing = Some(typing);
            return;
        }
    }

    fn begin_step(&mut self, index: usize) {
        if index >= self.steps.len() {
            self.run_status = RunStatus::Done;
            self.active = None;
            self.done_wait = 0.;
            return;
        }
        self.steps[index].status = StepStatus::Active;
        self.steps[index].active_ms = 0.;
        self.active = Some(index);
    }

    fn finish_step(&mut self, index: usize) {
        self.steps[index].status = StepStatus::Done;
        self.steps[index].done_ms = Some(self.steps[index].active_ms);
        self.active = None;

        let next = index + 1;
        if next < self.steps.len() {
            if !self.queue.is_empty() {
                let notes: Vec<PlanNote> = self
                    .queue
                    .drain(..)
                    .map(|q| PlanNote {
                        id: q.id,
                        text: q.text,
                        picked: Some(Picked::Next),
                        glide: true,
                    })
                    .collect();
                self.steps[next].notes.extend(notes);
                if next == 2 {
                    self.steps[next].title = WRITE_TITLE;
                }
                for n in &self.steps[next].notes {
                    self.live = format!("{} picked up: {}", AGENT, n.text);
                }
            }
            self.schedule_step(next, 120.);
        } else {
            self.run_status = RunStatus::Done;
            self.done_wait = 0.;
        }
    }

    pub(super) fn queue_draft(&mut self, interrupt: bool) {
        let text = self.draft.trim();
        if text.is_empty() || self.run_status != RunStatus::Running {
            return;
        }
        self.auto_play = false;
        self.typing = None;
        if interrupt {
            if let Some(index) = self.active {
                let id = self.next_id;
                self.next_id += 1;
                self.steps[index].notes.push(PlanNote {
                    id,
                    text: if text == NOTE_C {
                        NOTE_C
                    } else if text == NOTE_L {
                        NOTE_L
                    } else {
                        NOTE_C
                    },
                    picked: Some(Picked::Now),
                    glide: true,
                });
                self.live = format!("Interrupting: {}", text);
                self.draft.clear();
                self.steps[index].active_ms = 0.;
                return;
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        let stored = if text == NOTE_C {
            NOTE_C
        } else if text == NOTE_L {
            NOTE_L
        } else {
            NOTE_C
        };
        self.queue.push(Queued { id, text: stored });
        self.live = format!("Queued for the next step: {}", stored);
        self.draft.clear();
    }

    pub(super) fn interrupt_queued(&mut self, id: u32) {
        let Some(index) = self.active else {
            return;
        };
        self.auto_play = false;
        let pos = self.queue.iter().position(|q| q.id == id);
        let Some(pos) = pos else { return };
        let q = self.queue.remove(pos);
        self.steps[index].notes.push(PlanNote {
            id: q.id,
            text: q.text,
            picked: Some(Picked::Now),
            glide: true,
        });
        self.live = format!("Interrupting: {}", q.text);
        self.steps[index].active_ms = 0.;
    }

    pub(super) fn remove_queued(&mut self, id: u32) {
        self.auto_play = false;
        self.queue.retain(|q| q.id != id);
    }

    pub(super) fn pause(&mut self) {
        self.auto_play = false;
        self.run_status = RunStatus::Paused;
        if self.active.is_none() {
            self.pending_start = None;
        }
    }

    pub(super) fn resume(&mut self) {
        self.run_status = RunStatus::Running;
        if self.active.is_none() {
            let next = self
                .steps
                .iter()
                .position(|s| s.status == StepStatus::Pending)
                .unwrap_or(1);
            self.schedule_step(next, 200.);
        }
    }

    pub(super) fn stop_auto(&mut self) {
        self.auto_play = false;
        self.typing = None;
        self.draft.clear();
    }
}

#[derive(Clone, Copy)]
struct Palette {
    card: u32,
    tray: u32,
    strong: u32,
    ink: u32,
    text: u32,
    muted: u32,
    faint: u32,
    line: u32,
    rail: u32,
    wash: u32,
    fill: u32,
    solid: u32,
    on_solid: u32,
    accent: u32,
    accent_bg: u32,
    amber: u32,
    green: u32,
    icon: u32,
    land: u32,
    chip: u32,
    hover: u32,
}

fn palette(look: Look) -> Palette {
    match look {
        Look::Clean => Palette {
            card: 0xffffffff,
            tray: 0x00000000,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            line: 0x0000000f,
            rail: 0x00000026,
            wash: 0x00000008,
            fill: 0x0000000f,
            solid: 0x000000e0,
            on_solid: 0xfcfcfcff,
            accent: 0x0060e2c3,
            accent_bg: 0x0060e20f,
            amber: 0xe8b000ff,
            green: 0x1e8a4fff,
            icon: 0x00000072,
            land: 0x0060e259,
            chip: 0xffffffff,
            hover: 0x00000008,
        },
        Look::Default => Palette {
            card: 0xffffffff,
            tray: 0xf0f0f0ff,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            faint: 0xb8b8b8ff,
            line: 0xecececff,
            rail: 0xd4d4d8ff,
            wash: 0xf5f5f5ff,
            fill: 0xe4e4e5ff,
            solid: 0x171717ff,
            on_solid: 0xffffffff,
            accent: 0x4fb0feff,
            accent_bg: 0x0190fe14,
            amber: 0xe8b000ff,
            green: 0x1e8a4fff,
            icon: 0x8a8a8aff,
            land: 0x0190fe14,
            chip: 0xf5f5f5ff,
            hover: 0xe4e4e5ff,
        },
    }
}

pub(super) fn steering_view(
    state: &SteeringState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let p = palette(look);
    let clean = look == Look::Clean;
    let status = state.status();
    let running = status == RunStatus::Running;
    let done = status == RunStatus::Done;
    let paused = status == RunStatus::Paused;

    let accent = match status {
        RunStatus::Running => p.accent,
        RunStatus::Paused => p.amber,
        RunStatus::Done => p.green,
    };

    let done_steps = state
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Done)
        .count();
    let total = state.steps.len();
    let count_label = if done {
        if total == 1 {
            "1 step".to_string()
        } else {
            format!("{total} steps")
        }
    } else {
        let step_no = (done_steps + 1).min(total);
        format!("Step {step_no} of {total}")
    };
    let state_label = if done {
        format!("Done in {}", fmt_elapsed(state.run_ms))
    } else if paused {
        "Paused".to_string()
    } else {
        format!("Running · {}", fmt_elapsed(state.run_ms))
    };

    let outer = div()
        .w(px(460.))
        .font_family("Inter")
        .text_size(px(if clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(hue(p.text));

    let card = div()
        .overflow_hidden()
        .rounded(px(if clean { 10. } else { 16. }))
        .bg(hue(p.card))
        .shadow(card_shadow(clean, p.line))
        .child(head(
            p,
            accent,
            state_label,
            count_label,
            running,
            paused,
            cx,
        ))
        .child(plan(state, p, clean, running, cx))
        .when(!state.queue.is_empty(), |el| {
            el.child(queue(state, p, clean, running, cx))
        })
        .child(compose(state, p, clean, running, done, cx));

    if clean {
        outer.child(card).into_any_element()
    } else {
        outer
            .p(px(4.))
            .overflow_hidden()
            .rounded(px(20.))
            .bg(hue(p.tray))
            .child(card)
            .into_any_element()
    }
}

fn head(
    p: Palette,
    accent: u32,
    state_label: String,
    count_label: String,
    running: bool,
    paused: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let clean = p.tray == 0;
    let state_h = if clean { 16. } else { 26. };
    div()
        .pl(px(if clean { 14. } else { 16. }))
        .pr(px(if clean { 12. } else { 14. }))
        .pt(px(if clean { 12. } else { 14. }))
        .pb(px(12.))
        .flex()
        .items_center()
        .gap(px(if clean { 10. } else { 12. }))
        .child(
            div()
                .w(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Mark::Spark, accent)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(if clean { 13. } else { 14. }))
                        .line_height(px(20.))
                        .font_weight(if clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(hue(p.strong))
                        .text_ellipsis()
                        .child(TITLE),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .min_w_0()
                        .text_size(px(if clean { 12. } else { 12.5 }))
                        .line_height(px(if clean { 16. } else { 18. }))
                        .text_color(hue(p.muted))
                        .child(
                            div()
                                .min_w_0()
                                .text_ellipsis()
                                .text_size(px(if clean { 12. } else { 12.5 }))
                                .line_height(px(if clean { 16. } else { 18. }))
                                .text_color(hue(p.muted))
                                .child(AGENT),
                        )
                        .child(
                            div()
                                .flex_none()
                                .mx(px(6.))
                                .text_size(px(if clean { 12. } else { 12.5 }))
                                .line_height(px(if clean { 16. } else { 18. }))
                                .text_color(hue(p.faint))
                                .child("·"),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(if clean { 12. } else { 12.5 }))
                                .line_height(px(if clean { 16. } else { 18. }))
                                .text_color(hue(p.muted))
                                .child(count_label),
                        ),
                ),
        )
        .child({
            let mut pill = div()
                .flex()
                .items_center()
                .gap(px(7.))
                .h(px(state_h))
                .line_height(px(state_h))
                .text_size(px(if clean { 12. } else { 12.5 }))
                .text_color(hue(p.text));
            if !clean {
                pill = pill
                    .px(px(10.))
                    .rounded(px(999.))
                    .bg(hue(p.chip))
                    .font_weight(FontWeight::MEDIUM);
            }
            let mut label = div()
                .h(px(state_h))
                .flex()
                .items_center()
                .text_size(px(if clean { 12. } else { 12.5 }))
                .line_height(px(state_h))
                .text_color(hue(p.text));
            if !clean {
                label = label.font_weight(FontWeight::MEDIUM);
            }
            pill.child(pulse_dot(accent)).child(label.child(state_label))
        })
        .when(running || paused, |el| {
            el.child(if running {
                icon_btn("steering-pause", p, cx, true).into_any_element()
            } else {
                icon_btn("steering-resume", p, cx, false).into_any_element()
            })
        })
}

fn pulse_dot(accent: u32) -> AnyElement {
    div()
        .size(px(6.))
        .rounded(px(3.))
        .bg(hue(accent))
        .flex_none()
        .into_any_element()
}

fn icon_btn(
    id: &'static str,
    p: Palette,
    cx: &mut Context<Gallery>,
    pause: bool,
) -> impl IntoElement {
    let clean = p.tray == 0;
    let hover_bg = if clean { p.wash } else { p.chip };
    let mut btn = div()
        .id(id)
        .size(px(if clean { 28. } else { 30. }))
        .rounded(px(if clean { 6. } else { 9. }))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|el| el.bg(hue(hover_bg)))
        .on_click(cx.listener(move |this, _, _, cx| {
            if pause {
                this.steering.pause();
            } else {
                this.steering.resume();
            }
            cx.notify();
        }))
        .child(icon(if pause { Mark::Pause } else { Mark::Play }, p.icon));
    if clean {
        btn = btn.bg(hue(p.card)).shadow(card_shadow(true, p.line));
    } else {
        btn = btn.shadow(inset_rule(1., p.line));
    }
    btn
}

fn plan(
    state: &SteeringState,
    p: Palette,
    clean: bool,
    running: bool,
    _cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let last = state.steps.len().saturating_sub(1);
    let mut rows = Vec::new();
    for (index, step) in state.steps.iter().enumerate() {
        rows.push(step_block(step, index != last, p, clean, running).into_any_element());
    }
    let mut block = div()
        .pt(px(10.))
        .pr(px(if clean { 14. } else { 16. }))
        .pb(px(if clean { 12. } else { 14. }))
        .pl(px(if clean { 14. } else { 16. }))
        .flex()
        .flex_col();
    block = if clean {
        block.border_t(px(0.5))
    } else {
        block.border_t(px(1.))
    };
    block.border_color(hue(p.line)).children(rows)
}

fn step_block(
    step: &Step,
    rail: bool,
    p: Palette,
    clean: bool,
    running: bool,
) -> impl IntoElement {
    let time = match step.status {
        StepStatus::Done => step.done_ms.map(fmt_step).unwrap_or_default(),
        StepStatus::Active if running => fmt_step(step.active_ms),
        _ => String::new(),
    };
    let mut notes = Vec::new();
    for note in &step.notes {
        notes.push(plan_note(note, p, clean).into_any_element());
    }
    let mut block = div()
        .relative()
        .w_full()
        .flex()
        .flex_col()
        .py(px(if clean { 5. } else { 6. }))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(if clean { 10. } else { 12. }))
                .child(step_icon(step.status, p, clean))
                .child(step_title(step, p, clean))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(if clean { 12. } else { 12.5 }))
                        .line_height(px(20.))
                        .text_color(hue(p.faint))
                        .child(time),
                ),
        )
        .children(notes);
    if rail {
        block = block.child(
            div()
                .absolute()
                .top(px(if clean { 25. } else { 27. }))
                .bottom(px(-3.))
                .left(px(7.5))
                .w(px(if clean { 0.5 } else { 1. }))
                .bg(hue(p.rail)),
        );
    }
    block
}

fn step_title(step: &Step, p: Palette, clean: bool) -> impl IntoElement {
    let title_color = match step.status {
        StepStatus::Done => p.text,
        StepStatus::Pending => p.muted,
        StepStatus::Active => p.ink,
    };
    div()
        .flex_1()
        .min_w_0()
        .text_ellipsis()
        .text_size(px(if clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(hue(title_color))
        .when(step.status == StepStatus::Active, |el| {
            el.font_weight(FontWeight::MEDIUM)
        })
        .child(step.title)
}

fn step_icon(status: StepStatus, p: Palette, clean: bool) -> AnyElement {
    let color = match status {
        StepStatus::Done if !clean => p.ink,
        StepStatus::Done | StepStatus::Active => p.accent,
        StepStatus::Pending => p.faint,
    };
    let mark = match status {
        StepStatus::Done => Mark::Done,
        StepStatus::Active => Mark::Active,
        StepStatus::Pending => Mark::Pending,
    };
    icon(mark, color)
}

fn plan_note(note: &PlanNote, p: Palette, clean: bool) -> AnyElement {
    let tag = note.picked.map(|picked| match picked {
        Picked::Now => "Interrupted",
        Picked::Next => "Picked up",
    });
    let dur = if note.glide { 620 } else { 360 };
    // Landed notes hold the accent wash for the first 30% of the 1400ms
    // keyframes (420ms) while the move itself runs for 620ms.
    let land_until = if note.glide { 420. / 620. } else { 0. };
    let accent_bg = p.accent_bg;
    let land = p.land;
    let line = p.line;
    let note_lh = if clean { 16. } else { 18. };
    let mut row = div()
        .ml(px(if clean { 26. } else { 28. }))
        .mt(px(if clean { 4. } else { 6. }))
        .mb(px(2.))
        .pt(px(if clean { 4. } else { 6. }))
        .pb(px(if clean { 4. } else { 6. }))
        .pr(px(if clean { 8. } else { 10. }))
        .pl(px(if clean { 6. } else { 8. }))
        .rounded(px(if clean { 6. } else { 10. }))
        .bg(hue(if clean { p.wash } else { p.chip }))
        .flex()
        .items_start()
        .gap(px(6.))
        .text_size(px(if clean { 12. } else { 13. }))
        .line_height(px(note_lh))
        .text_color(hue(p.ink));
    if clean {
        row = row.shadow(inset_rule(0.5, p.line));
    }
    row = row
        .child(
            div()
                .mt(px(if clean { 2. } else { 3. }))
                .flex_none()
                .child(icon(Mark::Note, p.muted)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .whitespace_normal()
                .text_size(px(if clean { 12. } else { 13. }))
                .line_height(px(note_lh))
                .text_color(hue(p.ink))
                .child(note.text),
        );
    if let Some(label) = tag {
        row = row.child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(3.))
                .text_size(px(12.))
                .line_height(px(note_lh))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(p.accent))
                .child(icon(Mark::Tick, p.accent))
                .child(label),
        );
    }
    row.with_animation(
        format!("steer-glide-{}", note.id),
        Animation::new(Duration::from_millis(dur)).with_easing(steer_ease),
        move |el, delta| {
            let rest = if clean { 4. } else { 6. };
            let shown = el.opacity(delta).mt(px(rest + 6. * (1. - delta)));
            if delta < land_until {
                let spread = if clean { 0.5 } else { 1. };
                let edge = if clean { land } else { accent_bg };
                shown.bg(hue(accent_bg)).shadow(inset_rule(spread, edge))
            } else if clean {
                shown.shadow(inset_rule(0.5, line))
            } else {
                shown.shadow(vec![])
            }
        },
    )
    .into_any_element()
}

fn queue(
    state: &SteeringState,
    p: Palette,
    clean: bool,
    running: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let mut chips = Vec::new();
    for q in &state.queue {
        chips.push(chip(q, p, clean, running, cx).into_any_element());
    }
    let badge_h = if clean { 16. } else { 18. };
    let mut label = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(if clean { 10. } else { 12. }))
        .line_height(px(if clean { 16. } else { 20. }))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(p.muted))
        .child(if clean {
            "QUEUED FOR THE NEXT STEP"
        } else {
            "Queued for the next step"
        })
        .child(
            div()
                .min_w(px(badge_h))
                .h(px(badge_h))
                .px(px(if clean { 4. } else { 5. }))
                .rounded(px(if clean { 4. } else { 6. }))
                .bg(hue(p.fill))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(if clean { 10. } else { 12. }))
                .line_height(px(badge_h))
                .text_color(hue(p.text))
                .child(format!("{}", state.queue.len())),
        );
    label = if clean {
        label.mb(px(6.))
    } else {
        label.mx(px(4.)).mb(px(8.))
    };
    let mut section = div()
        .pt(px(if clean { 10. } else { 12. }))
        .pr(px(if clean { 12. } else { 8. }))
        .pb(px(if clean { 2. } else { 0. }))
        .pl(px(if clean { 14. } else { 8. }))
        .child(label)
        .child(div().flex().flex_col().gap(px(6.)).children(chips));
    if clean {
        section = section.border_t(px(0.5)).border_color(hue(p.line));
    }
    section
}

fn chip(
    q: &Queued,
    p: Palette,
    clean: bool,
    running: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let id = q.id;
    let btn_h = if clean { 24. } else { 28. };
    let btn_r = if clean { 6. } else { 8. };
    let bar_r = if clean { 2. } else { 3. };
    div()
        .relative()
        .min_h(px(if clean { 32. } else { 36. }))
        .pt(px(4.))
        .pb(px(4.))
        .pr(px(4.))
        .pl(px(if clean { 10. } else { 12. }))
        .rounded(px(if clean { 8. } else { 12. }))
        .bg(hue(p.card))
        .shadow(card_shadow(clean, p.line))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(if clean { 8. } else { 9. }))
                .bottom(px(if clean { 8. } else { 9. }))
                .w(px(bar_r))
                .rounded_tr(px(bar_r))
                .rounded_br(px(bar_r))
                .bg(hue(p.accent)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(if clean { 12.5 } else { 13. }))
                .line_height(px(18.))
                .text_color(hue(p.ink))
                .whitespace_normal()
                .child(q.text),
        )
        .when(running, |el| {
            el.child(
                div()
                    .id(format!("steering-chip-now-{id}"))
                    .h(px(btn_h))
                    .pl(px(if clean { 6. } else { 8. }))
                    .pr(px(if clean { 8. } else { 10. }))
                    .rounded(px(btn_r))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .text_size(px(if clean { 12. } else { 12.5 }))
                    .line_height(px(btn_h))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(hue(p.text))
                    .hover(|s| s.bg(hue(p.accent_bg)).text_color(hue(p.accent)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.steering.interrupt_queued(id);
                        cx.notify();
                    }))
                    .child(icon(Mark::Bolt, p.text))
                    .child("Now"),
            )
            .child(
                div()
                    .id(format!("steering-chip-remove-{id}"))
                    .size(px(btn_h))
                    .rounded(px(btn_r))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(hue(if clean { p.wash } else { p.chip })))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.steering.remove_queued(id);
                        cx.notify();
                    }))
                    .child(icon(Mark::Close, p.faint)),
            )
        })
        .with_animation(
            format!("steer-queue-in-{id}"),
            Animation::new(Duration::from_millis(360)).with_easing(steer_ease),
            |el, delta| el.opacity(delta).mt(px(6. * (1. - delta))),
        )
}

fn compose(
    state: &SteeringState,
    p: Palette,
    clean: bool,
    running: bool,
    done: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let enabled = running;
    let draft = if state.draft.is_empty() {
        if done {
            "The run has finished".to_string()
        } else {
            PLACEHOLDER.to_string()
        }
    } else {
        state.draft.clone()
    };
    let placeholder = state.draft.is_empty();
    let dim = if clean { 0.18 } else { 0.16 };
    let field_my = if clean { 4. } else { 6. };
    let mut field = div()
        .id("steering-compose")
        .pt(px(if clean { 4. } else { 5. }))
        .pb(px(if clean { 4. } else { 5. }))
        .pr(px(if clean { 4. } else { 5. }))
        .pl(px(if clean { 10. } else { 14. }))
        .min_h(px(if clean { 36. } else { 42. }))
        .rounded(px(if clean { 8. } else { 14. }))
        .bg(hue(if clean { p.wash } else { p.card }))
        .flex()
        .items_end()
        .gap(px(8.))
        .when(done, |el| el.opacity(0.6))
        .child(
            div()
                .id("steering-draft")
                .flex_1()
                .mt(px(field_my))
                .mb(px(field_my))
                .text_size(px(if clean { 13. } else { 14. }))
                .line_height(px(20.))
                .text_color(if placeholder {
                    hue(p.muted)
                } else {
                    hue(p.strong)
                })
                .whitespace_normal()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.steering.stop_auto();
                    cx.notify();
                }))
                .child(draft),
        )
        .child(
            div()
                .id("steering-send")
                .size(px(if clean { 28. } else { 32. }))
                .rounded(px(if clean { 6. } else { 10. }))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .bg(hue(p.solid))
                .opacity(if !done && !placeholder { 1. } else { dim })
                .cursor_pointer()
                .when(enabled && !placeholder, |el| {
                    el.on_click(cx.listener(|this, _, _, cx| {
                        this.steering.queue_draft(false);
                        cx.notify();
                    }))
                })
                .child(icon(Mark::Send, p.on_solid)),
        );
    field = if clean {
        field.shadow(inset_rule(0.5, p.line))
    } else {
        field.shadow(card_shadow(false, p.line))
    };
    let mut hint = div()
        .mt(px(8.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(14.))
        .gap_y(px(4.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(p.muted));
    if !clean {
        hint = hint.mx(px(6.)).mb(px(2.));
    }
    hint = if done {
        hint.child(
            div()
                .h(px(16.))
                .flex()
                .items_center()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(hue(p.muted))
                .child("Notes still in the queue were not used"),
        )
    } else {
        hint.child(hint_keys(&["↵"], " next step", p))
            .child(hint_keys(&["⌘", "↵"], " interrupt now", p))
    };
    let mut section = div()
        .pt(px(10.))
        .pr(px(if clean { 12. } else { 8. }))
        .pb(px(if clean { 10. } else { 8. }))
        .pl(px(if clean { 14. } else { 8. }))
        .child(field)
        .child(hint);
    if clean {
        section = section.border_t(px(0.5)).border_color(hue(p.line));
    }
    section
}

fn hint_keys(keys: &[&'static str], label: &'static str, p: Palette) -> impl IntoElement {
    let mut row = div().flex().items_center().gap(px(3.));
    for key in keys {
        row = row.child(kbd_key(key, p));
    }
    row.child(
        div()
            .h(px(16.))
            .flex()
            .items_center()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(hue(p.muted))
            .child(label),
    )
}

fn kbd_key(key: &'static str, p: Palette) -> impl IntoElement {
    let clean = p.tray == 0;
    let h = if clean { 16. } else { 18. };
    let mut chip = div()
        .min_w(px(h))
        .h(px(h))
        .px(px(if clean { 3. } else { 4. }))
        .rounded(px(if clean { 4. } else { 5. }))
        .bg(hue(p.card))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(if clean { 10. } else { 10.5 }))
        .line_height(px(h))
        .text_color(hue(p.text))
        .child(key);
    if clean {
        chip = chip.shadow(card_shadow(true, p.line));
    } else {
        chip = chip.shadow(ring(1., p.line));
    }
    chip
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Spark,
    Done,
    Active,
    Pending,
    Pause,
    Play,
    Bolt,
    Close,
    Send,
    Note,
    Tick,
}

fn icon(mark: Mark, color: u32) -> AnyElement {
    let vb = match mark {
        Mark::Spark => 14.,
        Mark::Bolt | Mark::Close | Mark::Note | Mark::Tick => 12.,
        _ => 16.,
    };
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_mark(mark, color, vb, bounds, window),
    )
    .size(px(vb))
    .flex_none()
    .into_any_element()
}

fn paint_mark(mark: Mark, color: u32, vb: f32, bounds: Bounds<Pixels>, window: &mut Window) {
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let s = if vb <= 0. { 1. } else { (w / vb).min(h / vb) };
    let ox = bounds.origin.x.as_f32() + (w - vb * s) * 0.5;
    let oy = bounds.origin.y.as_f32() + (h - vb * s) * 0.5;
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let ink = hue(color);
    match mark {
        Mark::Spark => {
            let mut star = PathBuilder::fill();
            star.move_to(p(7., 1.2));
            star.cubic_bezier_to(p(11.8, 6.), p(7.4, 4.1), p(8.9, 5.6));
            star.cubic_bezier_to(p(7., 10.8), p(8.9, 6.4), p(7.4, 7.9));
            star.cubic_bezier_to(p(2.2, 6.), p(6.6, 7.9), p(5.1, 6.4));
            star.cubic_bezier_to(p(7., 1.2), p(5.1, 5.6), p(6.6, 4.1));
            star.close();
            paint(star, ink, window);
            let mut dot = PathBuilder::fill();
            ellipse(&mut dot, 11.6, 11.4, 1.1, &p);
            paint(dot, hue(fade(color, 0.55)), window);
        }
        Mark::Done => {
            let mut disc = PathBuilder::fill();
            ellipse(&mut disc, 8., 8., 6.5, &p);
            paint(disc, ink, window);
            let mut check = stroke(1.5 * s, true);
            check.move_to(p(5.4, 8.2));
            check.line_to(p(7.2, 10.));
            check.line_to(p(10.6, 6.3));
            paint(check, hue(0xffffffff), window);
        }
        Mark::Active => {
            let mut track = stroke(1.6 * s, false);
            ellipse(&mut track, 8., 8., 5.8, &p);
            paint(track, hue(fade(color, 0.2)), window);
            let mut arc = stroke(1.6 * s, true);
            arc.move_to(p(8., 2.2));
            arc.arc_to(
                point(px(5.8 * s), px(5.8 * s)),
                px(0.),
                false,
                true,
                p(13.8, 8.),
            );
            paint(arc, ink, window);
        }
        Mark::Pending => {
            let mut ring = stroke(1.2 * s, false).dash_array(&[px(2. * s), px(2.2 * s)]);
            ellipse(&mut ring, 8., 8., 5.8, &p);
            paint(ring, ink, window);
        }
        Mark::Pause => {
            for x in [4.2_f32, 9.2] {
                let mut bar = PathBuilder::fill();
                round_rect(&mut bar, x, 3.4, 2.6, 9.2, 0.9, &p);
                paint(bar, ink, window);
            }
        }
        Mark::Play => {
            let mut tri = PathBuilder::fill();
            tri.move_to(p(5., 3.6));
            tri.line_to(p(5., 12.4));
            tri.cubic_bezier_to(p(6.1, 13.), p(5., 13.), p(5.6, 13.3));
            tri.line_to(p(12.7, 8.6));
            tri.arc_to(
                point(px(0.7 * s), px(0.7 * s)),
                px(0.),
                false,
                false,
                p(12.7, 7.4),
            );
            tri.line_to(p(6.1, 3.));
            tri.cubic_bezier_to(p(5., 3.6), p(5.6, 2.7), p(5., 3.));
            tri.close();
            paint(tri, ink, window);
        }
        Mark::Bolt => {
            let mut bolt = PathBuilder::fill();
            bolt.move_to(p(6.9, 1.));
            bolt.line_to(p(2.6, 6.6));
            bolt.line_to(p(5.6, 6.6));
            bolt.line_to(p(5.1, 11.));
            bolt.line_to(p(9.4, 5.4));
            bolt.line_to(p(6.4, 5.4));
            bolt.line_to(p(6.9, 1.));
            bolt.close();
            paint(bolt, ink, window);
        }
        Mark::Close => {
            let mut x = stroke(1.4 * s, true);
            x.move_to(p(3.4, 3.4));
            x.line_to(p(8.6, 8.6));
            x.move_to(p(8.6, 3.4));
            x.line_to(p(3.4, 8.6));
            paint(x, ink, window);
        }
        Mark::Send => {
            let mut arrow = stroke(1.6 * s, true);
            arrow.move_to(p(8., 12.6));
            arrow.line_to(p(8., 3.6));
            arrow.move_to(p(4.2, 7.2));
            arrow.line_to(p(8., 3.4));
            arrow.line_to(p(11.8, 7.2));
            paint(arrow, ink, window);
        }
        Mark::Note => {
            let mut arrow = stroke(1.2 * s, true);
            arrow.move_to(p(3., 2.4));
            arrow.line_to(p(3., 5.8));
            arrow.cubic_bezier_to(p(4.6, 7.4), p(3., 6.7), p(3.7, 7.4));
            arrow.line_to(p(9.2, 7.4));
            arrow.move_to(p(7.6, 5.6));
            arrow.line_to(p(9.4, 7.4));
            arrow.line_to(p(7.6, 9.2));
            paint(arrow, ink, window);
        }
        Mark::Tick => {
            let mut tick = stroke(1.5 * s, true);
            tick.move_to(p(2.8, 6.2));
            tick.line_to(p(4.8, 8.2));
            tick.line_to(p(9.2, 3.6));
            paint(tick, ink, window);
        }
    }
}

fn stroke(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = if round { LineCap::Round } else { LineCap::Butt };
        opt.line_join = if round { LineJoin::Round } else { LineJoin::Miter };
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn ellipse(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, p: &impl Fn(f32, f32) -> Point<Pixels>) {
    let k = r * 0.552_284_8;
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k), p(cx + k, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k, cy + r), p(cx - r, cy + k));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k), p(cx - k, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k, cy - r), p(cx + r, cy - k));
    path.close();
}

fn round_rect(
    path: &mut PathBuilder,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    path.move_to(p(x + r, y));
    path.line_to(p(x + w - r, y));
    path.cubic_bezier_to(p(x + w, y + r), p(x + w - r + k, y), p(x + w, y + r - k));
    path.line_to(p(x + w, y + h - r));
    path.cubic_bezier_to(p(x + w - r, y + h), p(x + w, y + h - r + k), p(x + w - k, y + h));
    path.line_to(p(x + r, y + h));
    path.cubic_bezier_to(p(x, y + h - r), p(x + r - k, y + h), p(x, y + h - k));
    path.line_to(p(x, y + r));
    path.cubic_bezier_to(p(x + r, y), p(x, y + r - k), p(x + k, y));
    path.close();
}
