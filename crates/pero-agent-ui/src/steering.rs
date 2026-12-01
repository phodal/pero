//! Agent Steering — queue a note for the next step or interrupt now.
//!
//! Gallery wiring: clicks and typing update `Gallery::steering`
//! (`draft`, `queue`, `run_status`, `auto_play`, `steps`, and demo timing).

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;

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
            land: 0x0190fe40,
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
    let sub = format!(
        "{} · Step {} of 5",
        AGENT,
        done_steps.min(4) + usize::from(running || paused)
    );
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
        .text_size(px(13.))
        .text_color(hue(p.text));

    let card = div()
        .overflow_hidden()
        .rounded(px(if clean { 10. } else { 16. }))
        .bg(hue(p.card))
        .shadow(vec![BoxShadow::new(
            px(0.),
            px(1.),
            hue(if clean { 0x0000000d } else { 0x0000000a }),
        )
        .blur_radius(px(if clean { 2. } else { 4. }))])
        .border_1()
        .border_color(hue(p.line))
        .child(head(p, accent, state_label, sub, running, paused, cx))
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
    sub: String,
    running: bool,
    paused: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    div()
        .px(px(14.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(10.))
        .border_b_1()
        .border_color(hue(p.line))
        .child(
            div()
                .w(px(16.))
                .text_color(hue(accent))
                .text_size(px(14.))
                .child("✦"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(if p.tray == 0 { 13. } else { 14. }))
                        .font_weight(if p.tray == 0 {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(hue(p.ink))
                        .text_ellipsis()
                        .child(TITLE),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(hue(p.muted))
                        .text_ellipsis()
                        .child(sub),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .h(px(if p.tray == 0 { 16. } else { 26. }))
                .when(p.tray != 0, |el| {
                    el.px(px(10.)).rounded(px(999.)).bg(hue(p.chip))
                })
                .child(pulse_dot(accent, running))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(hue(p.text))
                        .child(state_label),
                ),
        )
        .when(running || paused, |el| {
            el.child(if running {
                icon_btn("steering-pause", "Pause", p, cx, true).into_any_element()
            } else {
                icon_btn("steering-resume", "Resume", p, cx, false).into_any_element()
            })
        })
}

fn pulse_dot(accent: u32, running: bool) -> AnyElement {
    let dot = div().size(px(6.)).rounded(px(3.)).bg(hue(accent));
    if running {
        dot.with_animation(
            "steer-pulse",
            Animation::new(Duration::from_millis(1_600)).repeat(),
            |el, delta| {
                let wave = (delta * std::f32::consts::TAU).sin().abs();
                el.opacity(0.55 + 0.45 * wave)
            },
        )
        .into_any_element()
    } else {
        dot.into_any_element()
    }
}

fn icon_btn(
    id: &'static str,
    _label: &'static str,
    p: Palette,
    cx: &mut Context<Gallery>,
    pause: bool,
) -> impl IntoElement {
    div()
        .id(id)
        .size(px(if p.tray == 0 { 28. } else { 30. }))
        .rounded(px(if p.tray == 0 { 6. } else { 9. }))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_size(px(11.))
        .text_color(hue(p.icon))
        .when(p.tray == 0, |el| {
            el.bg(hue(p.card)).shadow(vec![
                BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.))
            ])
        })
        .when(p.tray != 0, |el| el.border_1().border_color(hue(p.line)))
        .hover(|el| el.bg(hue(p.hover)))
        .on_click(cx.listener(move |this, _, _, cx| {
            if pause {
                this.steering.pause();
            } else {
                this.steering.resume();
            }
            cx.notify();
        }))
        .child(if pause { "❚❚" } else { "▶" })
}

fn plan(
    state: &SteeringState,
    p: Palette,
    clean: bool,
    running: bool,
    _cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let mut rows = Vec::new();
    for (index, step) in state.steps.iter().enumerate() {
        rows.push(
            step_row(
                index,
                step,
                p,
                clean,
                running,
                state.active == Some(index) && running,
            )
            .into_any_element(),
        );
        for note in &step.notes {
            rows.push(plan_note(note, p, clean).into_any_element());
        }
    }
    div()
        .px(px(if clean { 14. } else { 16. }))
        .py(px(if clean { 10. } else { 12. }))
        .border_b_1()
        .border_color(hue(p.line))
        .flex()
        .flex_col()
        .children(rows)
}

fn step_row(
    index: usize,
    step: &Step,
    p: Palette,
    clean: bool,
    running: bool,
    live_active: bool,
) -> impl IntoElement {
    let time = match step.status {
        StepStatus::Done => step.done_ms.map(fmt_step).unwrap_or_default(),
        StepStatus::Active if running => fmt_step(step.active_ms),
        _ => String::new(),
    };
    div()
        .py(px(if clean { 5. } else { 6. }))
        .flex()
        .items_center()
        .gap(px(if clean { 10. } else { 12. }))
        .child(step_icon(step.status, p, index, live_active && running))
        .child(step_title(index, step, p, live_active && running))
        .child(
            div()
                .text_size(px(12.))
                .text_color(hue(p.faint))
                .child(time),
        )
}

fn step_title(index: usize, step: &Step, p: Palette, shimmer: bool) -> AnyElement {
    let title_color = match step.status {
        StepStatus::Done => p.text,
        StepStatus::Pending => p.muted,
        StepStatus::Active => p.ink,
    };
    let base = div()
        .flex_1()
        .min_w_0()
        .text_ellipsis()
        .text_color(hue(title_color))
        .when(step.status == StepStatus::Active, |el| {
            el.font_weight(FontWeight::MEDIUM)
        })
        .child(step.title);
    if shimmer {
        base.with_animation(
            format!("steer-shimmer-{index}"),
            Animation::new(Duration::from_millis(2_200)).repeat(),
            |el, delta| {
                let wave = (delta * std::f32::consts::TAU).sin();
                el.opacity(0.72 + 0.28 * ((wave + 1.) * 0.5))
            },
        )
        .into_any_element()
    } else {
        base.into_any_element()
    }
}

fn step_icon(status: StepStatus, p: Palette, index: usize, live: bool) -> AnyElement {
    let size = px(16.);
    match status {
        StepStatus::Done => div()
            .size(size)
            .rounded(px(8.))
            .bg(hue(p.accent))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(10.))
            .text_color(hue(0xffffffff))
            .child("✓")
            .into_any_element(),
        StepStatus::Active => {
            let ring = div()
                .size(size)
                .rounded(px(8.))
                .border_2()
                .border_color(hue(p.accent))
                .opacity(0.35);
            if live {
                ring.with_animation(
                    format!("steer-spin-{index}"),
                    Animation::new(Duration::from_millis(900)).repeat(),
                    |el, delta| el.opacity(0.2 + 0.8 * delta),
                )
                .into_any_element()
            } else {
                ring.into_any_element()
            }
        }
        StepStatus::Pending => div()
            .size(size)
            .rounded(px(8.))
            .border_1()
            .border_color(hue(p.faint))
            .into_any_element(),
    }
}

fn plan_note(note: &PlanNote, p: Palette, clean: bool) -> AnyElement {
    let tag = note.picked.map(|picked| match picked {
        Picked::Now => "Interrupted",
        Picked::Next => "Picked up",
    });
    let dur = if note.glide { 620 } else { 360 };
    let accent_bg = p.accent_bg;
    let land = p.land;
    let mut row = div()
        .ml(px(if clean { 26. } else { 28. }))
        .my(px(if clean { 4. } else { 6. }))
        .px(px(if clean { 8. } else { 10. }))
        .py(px(if clean { 4. } else { 6. }))
        .rounded(px(if clean { 6. } else { 10. }))
        .bg(hue(if clean { p.wash } else { p.chip }))
        .border_1()
        .border_color(hue(p.line))
        .flex()
        .items_start()
        .gap(px(6.))
        .text_size(px(if clean { 12. } else { 13. }))
        .text_color(hue(p.ink))
        .child(
            div()
                .mt(px(2.))
                .text_color(hue(p.muted))
                .text_size(px(11.))
                .child("↳"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .whitespace_normal()
                .child(note.text),
        );
    if let Some(label) = tag {
        row = row.child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(p.accent))
                .child(label),
        );
    }
    row.with_animation(
        format!("steer-glide-{}", note.id),
        Animation::new(Duration::from_millis(dur)).with_easing(steer_ease),
        move |el, delta| {
            let shown = el.opacity(delta.max(0.15)).mt(px(8. * (1. - delta)));
            if delta < 0.3 {
                shown.bg(hue(accent_bg)).border_color(hue(land))
            } else {
                shown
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
    div()
        .px(px(if clean { 14. } else { 8. }))
        .pt(px(if clean { 10. } else { 12. }))
        .pb(px(2.))
        .border_b_1()
        .border_color(hue(p.line))
        .child(
            div()
                .mb(px(6.))
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(if clean { 10. } else { 12. }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(p.muted))
                .child(if clean {
                    "QUEUED FOR THE NEXT STEP"
                } else {
                    "Queued for the next step"
                })
                .child(
                    div()
                        .min_w(px(16.))
                        .h(px(16.))
                        .px(px(4.))
                        .rounded(px(4.))
                        .bg(hue(p.fill))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(11.))
                        .text_color(hue(p.text))
                        .child(format!("{}", state.queue.len())),
                ),
        )
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(chips)
}

fn chip(
    q: &Queued,
    p: Palette,
    clean: bool,
    running: bool,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let id = q.id;
    div()
        .relative()
        .min_h(px(if clean { 32. } else { 36. }))
        .px(px(if clean { 10. } else { 12. }))
        .py(px(4.))
        .rounded(px(if clean { 8. } else { 12. }))
        .bg(hue(p.card))
        .border_1()
        .border_color(hue(p.line))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(if clean { 8. } else { 9. }))
                .bottom(px(if clean { 8. } else { 9. }))
                .w(px(if clean { 2. } else { 3. }))
                .rounded(px(2.))
                .bg(hue(p.accent)),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(if clean { 12.5 } else { 13. }))
                .text_color(hue(p.ink))
                .child(q.text),
        )
        .when(running, |el| {
            el.child(
                div()
                    .id(format!("steering-chip-now-{id}"))
                    .h(px(if clean { 24. } else { 28. }))
                    .px(px(8.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(hue(p.text))
                    .hover(|s| s.bg(hue(p.accent_bg)).text_color(hue(p.accent)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.steering.interrupt_queued(id);
                        cx.notify();
                    }))
                    .child("⚡")
                    .child("Now"),
            )
            .child(
                div()
                    .id(format!("steering-chip-remove-{id}"))
                    .size(px(if clean { 24. } else { 28. }))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_color(hue(p.faint))
                    .hover(|s| s.bg(hue(p.hover)).text_color(hue(p.ink)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.steering.remove_queued(id);
                        cx.notify();
                    }))
                    .child("×"),
            )
        })
        .with_animation(
            format!("steer-queue-in-{id}"),
            Animation::new(Duration::from_millis(360)).with_easing(steer_ease),
            |el, delta| el.opacity(delta.max(0.2)).mt(px(6. * (1. - delta))),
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
        if enabled {
            PLACEHOLDER.to_string()
        } else {
            "The run has finished".to_string()
        }
    } else {
        state.draft.clone()
    };
    let placeholder = state.draft.is_empty();
    div()
        .px(px(if clean { 14. } else { 8. }))
        .py(px(10.))
        .child(
            div()
                .id("steering-compose")
                .px(px(if clean { 10. } else { 14. }))
                .py(px(4.))
                .min_h(px(if clean { 36. } else { 42. }))
                .rounded(px(if clean { 8. } else { 14. }))
                .bg(hue(if clean { p.wash } else { p.card }))
                .border_1()
                .border_color(hue(p.line))
                .flex()
                .items_end()
                .gap(px(8.))
                .when(!enabled, |el| el.opacity(0.6))
                .child(
                    div()
                        .id("steering-draft")
                        .flex_1()
                        .py(px(6.))
                        .text_size(px(if clean { 13. } else { 14. }))
                        .text_color(if placeholder {
                            hue(p.muted)
                        } else {
                            hue(p.ink)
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
                        .items_center()
                        .justify_center()
                        .bg(hue(p.solid))
                        .text_color(hue(p.on_solid))
                        .opacity(if enabled && !placeholder { 1. } else { 0.18 })
                        .cursor_pointer()
                        .when(enabled && !placeholder, |el| {
                            el.on_click(cx.listener(|this, _, _, cx| {
                                this.steering.queue_draft(false);
                                cx.notify();
                            }))
                        })
                        .child("↑"),
                ),
        )
        .child(
            div()
                .mt(px(8.))
                .flex()
                .flex_wrap()
                .gap(px(14.))
                .text_size(px(12.))
                .text_color(hue(p.muted))
                .child(hint_kbd("↵", "next step", p))
                .when(running, |el| el.child(hint_kbd("⌘↵", "interrupt now", p)))
                .when(done, |el| {
                    el.child("Notes still in the queue were not used")
                }),
        )
}

fn hint_kbd(keys: &'static str, label: &'static str, p: Palette) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(3.))
        .child(
            div()
                .px(px(3.))
                .h(px(16.))
                .rounded(px(4.))
                .bg(hue(p.card))
                .border_1()
                .border_color(hue(p.line))
                .text_size(px(10.))
                .flex()
                .items_center()
                .child(keys),
        )
        .child(label)
}
