//! Running Now: the Acme header and the task popover under the pill.
//!
//! The gallery ticks every 50ms. While `auto` is set, 38 ticks are one 1900ms
//! step. The demo counter starts at 0, so the first advance is counter 1. A
//! positive multiple of 14 restores the opening snapshot; every other step
//! advances the running task at `counter % running`. A click clears `auto`.
//! Pie, tint, and text swaps sample `Instant` and keep a frame pump alive
//! between ticks. Pop, badge, and Open use GPUI's animation clock.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, FontWeight, Hsla, SharedString, div, px, rgba, svg};

use crate::components::running_now::{
    ProgressMark, ProgressTone as Tone, RunningCount, RunningNowEvent, RunningNowIcons,
    RunningNowSnapshot, RunningStatus as RunState, RunningSummary, RunningTask, TextSwap, ease_css,
    ease_fn,
};
use crate::look::Look;

const INTERVAL: u8 = 38;
const PERIOD: usize = 14;
const PIE_MS: f32 = 700.;
const TINT_MS: f32 = 400.;
const SWAP_MS: f32 = 340.;
const SWAP_HOLD: f32 = 360.;

struct Task {
    title: &'static str,
    steps: &'static [&'static str],
    ask_at: Option<u8>,
    ask: Option<&'static str>,
}
const TASKS: [Task; 5] = [
    Task {
        title: "Ingest pipeline",
        steps: &[
            "Fetching 38 sources",
            "Parsing 1,284 files",
            "Embedding chunks",
            "Writing the index",
        ],
        ask_at: None,
        ask: None,
    },
    Task {
        title: "Refund review",
        steps: &[
            "Reading the ticket",
            "Checking the order",
            "Sending the refund",
        ],
        ask_at: None,
        ask: None,
    },
    Task {
        title: "Weekly report",
        steps: &[
            "Pulling metrics",
            "Drafting the summary",
            "Building 4 charts",
            "Checking numbers",
            "Formatting the PDF",
        ],
        ask_at: None,
        ask: None,
    },
    Task {
        title: "Dependency upgrade",
        steps: &[
            "Reading changelogs",
            "Running 212 tests",
            "Fixing 3 type errors",
            "Opening a pull request",
        ],
        ask_at: None,
        ask: None,
    },
    Task {
        title: "Lead enrichment",
        steps: &[
            "Loading 420 leads",
            "Matching companies",
            "Finding titles",
            "Scoring fit",
            "Writing to the CRM",
            "Posting a summary",
        ],
        ask_at: Some(3),
        ask: Some("Which CRM field gets the score?"),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Live {
    done: u8,
    state: RunState,
    step: &'static str,
}

fn listed(task: &Task, done: u8) -> &'static str {
    task.steps[usize::from(done).min(task.steps.len() - 1)]
}
fn opening() -> [Live; 5] {
    fn at(index: usize, done: u8, state: RunState, step: Option<&'static str>) -> Live {
        Live {
            done,
            state,
            step: step.unwrap_or(listed(&TASKS[index], done)),
        }
    }
    [
        at(0, 2, RunState::Running, None),
        at(1, 1, RunState::Needs, Some("Approve a $240 refund to Acme")),
        at(2, 1, RunState::Running, None),
        at(3, 1, RunState::Paused, None),
        at(4, 0, RunState::Running, None),
    ]
}
fn advance(live: &mut [Live; 5], step: usize) {
    let running: Vec<usize> = live
        .iter()
        .enumerate()
        .filter(|(_, item)| item.state == RunState::Running)
        .map(|(index, _)| index)
        .collect();
    if running.is_empty() {
        return;
    }
    let index = running[step % running.len()];
    let task = &TASKS[index];
    let item = &mut live[index];
    let next = item.done.saturating_add(1);
    if next >= task.steps.len() as u8 {
        item.done = task.steps.len() as u8;
        item.state = RunState::Done;
        item.step = task.steps[task.steps.len() - 1];
        return;
    }
    item.done = next;
    if task.ask_at == Some(next) {
        item.state = RunState::Needs;
        item.step = task.ask.unwrap_or(listed(task, next));
        return;
    }
    item.step = task.steps[usize::from(next)];
}
fn ratio_of(live: &Live, task: &Task) -> f32 {
    if live.state == RunState::Done {
        return 1.;
    }
    let total = task.steps.len() as f32;
    if total == 0. {
        0.
    } else {
        (f32::from(live.done) / total).clamp(0., 1.)
    }
}
fn tone_of(state: RunState, ratio: f32) -> Tone {
    if state == RunState::Done {
        Tone::Blue
    } else if state == RunState::Paused {
        Tone::Muted
    } else if ratio <= 0.25 {
        Tone::Orange
    } else if ratio <= 0.5 {
        Tone::Amber
    } else {
        Tone::Teal
    }
}
fn label_of(live: &Live) -> String {
    match live.state {
        RunState::Done => "Done".to_string(),
        RunState::Paused => format!("Paused · {}", live.step),
        RunState::Running | RunState::Needs => live.step.to_string(),
    }
}
fn counts(live: &[Live; 5]) -> (u8, u8, u8) {
    let (mut running, mut needs, mut paused) = (0u8, 0u8, 0u8);
    for item in live {
        match item.state {
            RunState::Running => running += 1,
            RunState::Needs => needs += 1,
            RunState::Paused => paused += 1,
            RunState::Done => {}
        }
    }
    (running, needs, paused)
}

#[derive(Clone, Copy)]
struct Glide {
    from: f32,
    to: f32,
    at: Instant,
}
#[derive(Clone, Copy)]
struct Tint {
    from: Tone,
    to: Tone,
    at: Instant,
}
struct Line {
    cur: String,
    prev: String,
    at: u32,
    when: Instant,
}
#[derive(Clone, Copy)]
struct Num {
    cur: u8,
    prev: u8,
    at: u32,
    on: bool,
    when: Instant,
}

fn age_ms(frame: Instant, at: Instant) -> f32 {
    frame.saturating_duration_since(at).as_secs_f32() * 1000.
}

fn sample_glide(glide: Glide, now: Instant, ease: fn(f32) -> f32) -> f32 {
    if (glide.to - glide.from).abs() < 0.0001 {
        return glide.to;
    }
    let t = (age_ms(now, glide.at) / PIE_MS).clamp(0., 1.);
    if t >= 1. {
        glide.to
    } else {
        glide.from + (glide.to - glide.from) * ease(t)
    }
}

pub(crate) struct RunningState {
    live: [Live; 5],
    ticks: u8,
    cursor: usize,
    auto: bool,
    open: bool,
    open_n: u16,
    now: u32,
    clean: Cell<bool>,
    lines: [Line; 5],
    pie: [Glide; 5],
    tint: [Tint; 5],
    was: [RunState; 5],
    badge_n: [u16; 5],
    mark_n: [u16; 5],
    run_n: Num,
    need_n: Num,
    pause_n: Num,
}

impl RunningState {
    pub(crate) fn new() -> Self {
        let live = opening();
        let now = Instant::now();
        let (running, needs, _) = counts(&live);
        let mut state = Self {
            live,
            ticks: 0,
            cursor: 0,
            auto: true,
            open: true,
            open_n: 0,
            now: 0,
            clean: Cell::new(true),
            lines: std::array::from_fn(|_| Line {
                cur: String::new(),
                prev: String::new(),
                at: 0,
                when: now,
            }),
            pie: [Glide {
                from: 0.,
                to: 0.,
                at: now,
            }; 5],
            tint: [Tint {
                from: Tone::Orange,
                to: Tone::Orange,
                at: now,
            }; 5],
            was: [RunState::Running; 5],
            badge_n: [0; 5],
            mark_n: [0; 5],
            run_n: Num {
                cur: running,
                prev: running,
                at: 0,
                on: running > 0,
                when: now,
            },
            need_n: Num {
                cur: needs,
                prev: needs,
                at: 0,
                on: needs > 0,
                when: now,
            },
            pause_n: Num {
                cur: 0,
                prev: 0,
                at: 0,
                on: false,
                when: now,
            },
        };
        state.boot(now);
        state
    }
    fn boot(&mut self, now: Instant) {
        let (running, needs, paused) = counts(&self.live);
        self.run_n = Num {
            cur: running,
            prev: running,
            at: 0,
            on: running > 0,
            when: now,
        };
        self.need_n = Num {
            cur: needs,
            prev: needs,
            at: 0,
            on: needs > 0,
            when: now,
        };
        self.pause_n = Num {
            cur: paused,
            prev: paused,
            at: 0,
            on: running == 0 && needs == 0 && paused > 0,
            when: now,
        };
        for index in 0..5 {
            let ratio = ratio_of(&self.live[index], &TASKS[index]);
            let tone = tone_of(self.live[index].state, ratio);
            self.pie[index] = Glide {
                from: ratio,
                to: ratio,
                at: now,
            };
            self.tint[index] = Tint {
                from: tone,
                to: tone,
                at: now,
            };
            let text = label_of(&self.live[index]);
            self.lines[index] = Line {
                prev: text.clone(),
                cur: text,
                at: 0,
                when: now,
            };
            self.was[index] = self.live[index].state;
        }
    }
    pub(crate) fn tick(&mut self) {
        self.now = self.now.saturating_add(50);
        if self.auto {
            self.ticks = self.ticks.saturating_add(1);
            if self.ticks >= INTERVAL {
                self.ticks = 0;
                self.cursor = self.cursor.wrapping_add(1);
                if self.cursor % PERIOD == 0 {
                    self.live = opening();
                } else {
                    advance(&mut self.live, self.cursor);
                }
            }
        }
        self.sync_motion(Instant::now());
    }
    pub(crate) fn apply(&mut self, event: &RunningNowEvent) {
        match *event {
            RunningNowEvent::TogglePanel => self.toggle(),
            RunningNowEvent::Pause(index) => self.pause_at(index),
            RunningNowEvent::Resume(index) => self.resume_at(index),
            RunningNowEvent::OpenTask(index) => self.open_at(index),
            RunningNowEvent::OpenTasks => self.auto = false,
        }
    }

    fn toggle(&mut self) {
        self.auto = false;
        self.open = !self.open;
        if self.open {
            self.open_n = self.open_n.wrapping_add(1);
        }
    }
    fn pause_at(&mut self, index: usize) {
        self.auto = false;
        if self.live[index].state == RunState::Running {
            self.live[index].state = RunState::Paused;
        }
        self.sync_motion(Instant::now());
    }
    fn resume_at(&mut self, index: usize) {
        self.auto = false;
        if self.live[index].state == RunState::Paused {
            self.live[index].state = RunState::Running;
            self.live[index].step = listed(&TASKS[index], self.live[index].done);
        }
        self.sync_motion(Instant::now());
    }
    fn open_at(&mut self, index: usize) {
        self.auto = false;
        if self.live[index].state == RunState::Needs {
            self.live[index].state = RunState::Running;
            self.live[index].step = listed(&TASKS[index], self.live[index].done);
        }
        self.sync_motion(Instant::now());
    }
    fn sync_motion(&mut self, frame: Instant) {
        let now_ms = self.now;
        let ease = ease_fn(self.clean.get());
        let (running, needs, paused) = counts(&self.live);
        note_num(&mut self.run_n, running, running > 0, now_ms, frame);
        note_num(&mut self.need_n, needs, needs > 0, now_ms, frame);
        note_num(
            &mut self.pause_n,
            paused,
            running == 0 && needs == 0 && paused > 0,
            now_ms,
            frame,
        );
        for index in 0..5 {
            let live = self.live[index];
            let ratio = ratio_of(&live, &TASKS[index]);
            let tone = tone_of(live.state, ratio);
            let mut moved = false;
            if tone != self.tint[index].to {
                self.tint[index].from = self.tint[index].to;
                self.tint[index].to = tone;
                self.tint[index].at = frame;
                moved = true;
            }
            if (ratio - self.pie[index].to).abs() > 0.0001 {
                let shown = sample_glide(self.pie[index], frame, ease);
                self.pie[index] = Glide {
                    from: shown,
                    to: ratio,
                    at: frame,
                };
                moved = true;
            }
            if moved {
                self.mark_n[index] = self.mark_n[index].wrapping_add(1);
            }
            let text = label_of(&live);
            if text != self.lines[index].cur {
                self.lines[index].prev = std::mem::replace(&mut self.lines[index].cur, text);
                self.lines[index].at = now_ms;
                self.lines[index].when = frame;
            }
            if live.state == RunState::Needs && self.was[index] != RunState::Needs {
                self.badge_n[index] = self.badge_n[index].wrapping_add(1);
            }
            self.was[index] = live.state;
        }
    }
    pub(crate) fn snapshot(&self, look: Look, reduce_motion: bool) -> RunningNowSnapshot {
        let clean = look == Look::Clean;
        self.clean.set(clean);
        let ease = ease_fn(clean);
        let frame = Instant::now();
        let animate = !reduce_motion;

        let count = |num: Num, label: &'static str| {
            num.on.then(|| RunningCount {
                value: TextSwap {
                    current: num.cur.to_string().into(),
                    previous: num.prev.to_string().into(),
                    generation: num.at,
                    blend: swap_blend(frame, num.when, animate && num.cur != num.prev, ease),
                    pump: Duration::from_millis(SWAP_HOLD as u64),
                },
                label: label.into(),
            })
        };
        let summary = RunningSummary {
            running: count(self.run_n, "running"),
            needs: count(
                self.need_n,
                if self.need_n.cur == 1 {
                    "needs you"
                } else {
                    "need you"
                },
            ),
            paused: count(self.pause_n, "paused"),
            idle: "No tasks running".into(),
        };
        let tasks = TASKS
            .iter()
            .enumerate()
            .map(|(index, task)| {
                let item = self.live[index];
                let total = task.steps.len() as u8;
                let line = &self.lines[index];
                let pie = self.pie[index];
                let tint = self.tint[index];
                let tint_age = age_ms(frame, tint.at);
                let pie_active =
                    animate && (pie.to - pie.from).abs() > 0.0001 && age_ms(frame, pie.at) < PIE_MS;
                let tint_active = animate && tint.from != tint.to && tint_age < TINT_MS;
                let pump = if pie_active {
                    Some(Duration::from_millis(PIE_MS as u64))
                } else if tint_active {
                    Some(Duration::from_millis(TINT_MS as u64))
                } else {
                    None
                };
                RunningTask {
                    id: index,
                    title: task.title.into(),
                    status: item.state,
                    completed: if item.state == RunState::Done {
                        total
                    } else {
                        item.done.min(total)
                    },
                    total,
                    step: TextSwap {
                        current: line.cur.clone().into(),
                        previous: line.prev.clone().into(),
                        generation: line.at,
                        blend: swap_blend(frame, line.when, animate && line.cur != line.prev, ease),
                        pump: Duration::from_millis(SWAP_HOLD as u64),
                    },
                    mark: ProgressMark {
                        ratio: if reduce_motion {
                            pie.to
                        } else {
                            sample_glide(pie, frame, ease)
                        },
                        from: tint.from,
                        to: tint.to,
                        tint_blend: if reduce_motion || tint.from == tint.to {
                            1.
                        } else {
                            ease_css((tint_age / TINT_MS).min(1.))
                        },
                        pump,
                        generation: self.mark_n[index],
                    },
                    attention_generation: self.badge_n[index],
                }
            })
            .collect();

        RunningNowSnapshot {
            brand: brand(),
            icons: icons(),
            open: self.open,
            open_generation: self.open_n,
            summary,
            tasks,
            heading: if clean {
                "BACKGROUND TASKS"
            } else {
                "Background tasks"
            }
            .into(),
            needs_badge: "Needs you".into(),
            open_task: "Open".into(),
            open_tasks: "Open Tasks".into(),
        }
    }
}

fn swap_blend(frame: Instant, when: Instant, animate: bool, ease: fn(f32) -> f32) -> Option<f32> {
    let age = age_ms(frame, when);
    (animate && age < SWAP_HOLD).then(|| ease((age / SWAP_MS).min(1.)))
}

fn note_num(slot: &mut Num, value: u8, on: bool, now: u32, frame: Instant) {
    if !on {
        *slot = Num {
            cur: value,
            prev: value,
            at: 0,
            on: false,
            when: slot.when,
        };
        return;
    }
    if !slot.on {
        *slot = Num {
            cur: value,
            prev: value,
            at: 0,
            on: true,
            when: frame,
        };
        return;
    }
    if slot.cur != value {
        slot.prev = slot.cur;
        slot.cur = value;
        slot.at = now;
        slot.when = frame;
    }
}

fn brand() -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w(px(0.))
        .child(logo())
        .child(
            div()
                .flex()
                .items_center()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .h(px(48.))
                .text_size(px(13.))
                .line_height(px(48.))
                .text_color(hue(0x8a8a8aff))
                .child("Acme ")
                .child(
                    div()
                        .line_height(px(48.))
                        .text_color(hue(0xc8c8c8ff))
                        .child("/"),
                )
                .child(" ")
                .child(
                    div()
                        .line_height(px(48.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(hue(0x171717ff))
                        .child("Agents"),
                ),
        )
        .into_any_element()
}
fn logo() -> AnyElement {
    div()
        .relative()
        .size(px(16.))
        .flex_shrink_0()
        .rounded(px(4.))
        .bg(hue(0x171717ff))
        .child(
            div()
                .absolute()
                .left(px(3.75))
                .top(px(3.75))
                .child(brand_mark()),
        )
        .into_any_element()
}

fn brand_mark() -> AnyElement {
    const DATA: &str = concat!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 107 107" fill="#000"><path d=""##,
        r##"M106.447 67.3367C106.447 69.7104 104.523 71.6348 102.149 71.6348H75.928C73.5542 71.6348 71.6299 73.5591 71.6299 75.9329V102.16C71.6299 104.534 69.7056 106.458 67.3318 106.458H35.8198C35.8185 106.458 35.8174 106.459 35.8174 106.46C35.8174 106.462 35.8163 106.463 35.8149 106.463H4.29811C1.92433 106.463 0 104.539 0 102.165V39.1262C0 36.7525 1.92433 34.8281 4.29811 34.8281H30.5193C32.8931 34.8281 34.8174 32.9038 34.8174 30.53V4.29812C34.8174 1.92433 36.7417 0 39.1155 0H102.149C104.523 0 106.447 1.92433 106.447 4.29811V67.3367ZM35.8174 66.3425C35.8174 68.7163 37.7417 70.6406 40.1155 70.6406H66.3318C68.7056 70.6406 70.6299 68.7163 70.6299 66.3425V40.1155C70.6299 37.7417 68.7056 35.8174 66.3318 35.8174H40.1155C37.7417 35.8174 35.8174 37.7417 35.8174 40.1155V66.3425Z"##,
        r##""/></svg>"##
    );
    svg()
        .data(DATA.as_bytes())
        .size(px(8.5))
        .flex_shrink_0()
        .text_color(hue(0xffffffff))
        .into_any_element()
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn icons() -> RunningNowIcons {
    RunningNowIcons {
        expanded: icon(&[CHEV_UP]),
        collapsed: icon(&[CHEV_DOWN]),
        pause: icon(&[PAUSE_LEFT, PAUSE_RIGHT]),
        resume: icon(&[PLAY]),
        done: icon(&[CHECK]),
        open_tasks: icon(&[CLIP_TOP, CLIP_LINES, CLIP_PAGE, CLIP_CHECK]),
        disclose_tasks: icon(&[CHEV_RIGHT]),
    }
}

fn icon(paths: &[&str]) -> SharedString {
    let mut body = String::new();
    for path in paths {
        body.push_str(&format!(r#"<path d="{path}"/>"#));
    }
    let data = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"##
    );
    data.into()
}

const PAUSE_LEFT: &str = "M4 7C4 5.59 4 4.88 4.44 4.44C4.88 4 5.59 4 7 4C8.41 4 9.12 4 9.56 4.44C10 4.88 10 5.59 10 7V17C10 18.41 10 19.12 9.56 19.56C9.12 20 8.41 20 7 20C5.59 20 4.88 20 4.44 19.56C4 19.12 4 18.41 4 17V7Z";
const PAUSE_RIGHT: &str = "M14 7C14 5.59 14 4.88 14.44 4.44C14.88 4 15.59 4 17 4C18.41 4 19.12 4 19.56 4.44C20 4.88 20 5.59 20 7V17C20 18.41 20 19.12 19.56 19.56C19.12 20 18.41 20 17 20C15.59 20 14.88 20 14.44 19.56C14 19.12 14 18.41 14 17V7Z";
const PLAY: &str = "M18.89 12.85C18.54 14.19 16.87 15.14 13.53 17.04C10.3 18.87 8.68 19.79 7.38 19.42C6.84 19.27 6.35 18.98 5.96 18.58C5 17.61 5 15.74 5 12C5 8.26 5 6.39 5.96 5.42C6.35 5.02 6.84 4.73 7.38 4.58C8.68 4.21 10.3 5.13 13.53 6.96C16.87 8.86 18.54 9.81 18.89 11.15C19.04 11.71 19.04 12.29 18.89 12.85Z";
const CHECK: &str = "M5 14L8.5 17.5L19 6.5";
const CHEV_DOWN: &str = "M18 9C18 9 13.58 15 12 15C10.42 15 6 9 6 9";
const CHEV_UP: &str = "M18 15C18 15 13.58 9 12 9C10.42 9 6 15 6 15";
const CHEV_RIGHT: &str = "M9 6C9 6 15 10.42 15 12C15 13.58 9 18 9 18";
const CLIP_TOP: &str = "M13.5 2H8.5C7.67 2 7 2.67 7 3.5C7 4.33 7.67 5 8.5 5H13.5C14.33 5 15 4.33 15 3.5C15 2.67 14.33 2 13.5 2Z";
const CLIP_LINES: &str = "M7 15H10.43M7 11H15";
const CLIP_PAGE: &str = "M19 13.5V9.48C19 6.65 19 5.24 18.12 4.36C17.48 3.72 16.55 3.55 15 3.5M12 22L9 22C6.17 22 4.76 22 3.88 21.12C3 20.24 3 18.83 3 16L3 9.48C3 6.65 3 5.24 3.88 4.36C4.52 3.72 5.44 3.55 7 3.5";
const CLIP_CHECK: &str = "M14 20C14 20 15 20 16 22C16 22 18.17 17 21 16";

#[cfg(test)]
mod tests {
    use super::*;
    fn fire(state: &mut RunningState) {
        for _ in 0..usize::from(INTERVAL) {
            state.tick();
        }
    }

    #[test]
    fn opening_snapshot_matches_the_demo() {
        let state = RunningState::new();
        assert!(state.auto && state.open);
        assert_eq!(
            state.live[0],
            Live {
                done: 2,
                state: RunState::Running,
                step: "Embedding chunks"
            }
        );
        assert_eq!(
            state.live[1],
            Live {
                done: 1,
                state: RunState::Needs,
                step: "Approve a $240 refund to Acme"
            }
        );
        assert_eq!(
            state.live[2],
            Live {
                done: 1,
                state: RunState::Running,
                step: "Drafting the summary"
            }
        );
        assert_eq!(
            state.live[3],
            Live {
                done: 1,
                state: RunState::Paused,
                step: "Running 212 tests"
            }
        );
        assert_eq!(
            state.live[4],
            Live {
                done: 0,
                state: RunState::Running,
                step: "Loading 420 leads"
            }
        );
        assert_eq!(state.lines[3].cur, "Paused · Running 212 tests");
        assert_eq!(counts(&state.live), (3, 1, 1));
    }

    #[test]
    fn counter_steps_then_restores_on_the_fourteenth() {
        let mut state = RunningState::new();
        let start = state.live;
        for _ in 0..37 {
            state.tick();
        }
        assert_eq!(state.cursor, 0);
        state.tick();
        assert_eq!(state.cursor, 1);
        assert_eq!(
            (state.live[2].done, state.live[2].step),
            (2, "Building 4 charts")
        );
        assert_eq!(state.lines[2].prev, "Drafting the summary");
        assert_eq!(state.live[0], start[0]);
        for _ in 0..6 {
            fire(&mut state);
        }
        assert_eq!(state.cursor, 7);
        assert_eq!(state.live[0].state, RunState::Done);
        assert_eq!(
            (state.live[4].done, state.live[4].state, state.live[4].step),
            (3, RunState::Needs, "Which CRM field gets the score?")
        );
        assert_eq!(counts(&state.live), (1, 2, 1));
        for _ in 0..7 {
            fire(&mut state);
        }
        assert_eq!((state.cursor, state.ticks), (14, 0));
        assert!(state.auto);
        assert_eq!(state.live, start);
        fire(&mut state);
        assert_eq!(state.cursor, 15);
        assert_eq!(
            (state.live[0].done, state.live[0].step),
            (3, "Writing the index")
        );
    }

    #[test]
    fn lead_ask_uses_the_completed_count() {
        let mut live = opening();
        live[0].state = RunState::Paused;
        live[2].state = RunState::Paused;
        advance(&mut live, 1);
        assert_eq!((live[4].done, live[4].step), (1, "Matching companies"));
        advance(&mut live, 1);
        assert_eq!(live[4].step, "Finding titles");
        advance(&mut live, 1);
        assert_eq!(
            (live[4].done, live[4].state, live[4].step),
            (3, RunState::Needs, "Which CRM field gets the score?")
        );
    }

    #[test]
    fn clicks_hold_the_clock() {
        let mut state = RunningState::new();
        state.apply(&RunningNowEvent::Pause(0));
        assert!(!state.auto);
        assert_eq!(state.live[0].state, RunState::Paused);
        assert_eq!(state.live[0].step, "Embedding chunks");
        assert_eq!(state.lines[0].cur, "Paused · Embedding chunks");
        fire(&mut state);
        assert_eq!(state.cursor, 0);
        let mut state = RunningState::new();
        state.apply(&RunningNowEvent::Resume(3));
        assert!(!state.auto);
        assert_eq!(
            (state.live[3].state, state.live[3].step),
            (RunState::Running, "Running 212 tests")
        );
        let mut state = RunningState::new();
        state.apply(&RunningNowEvent::OpenTask(1));
        assert_eq!(
            (state.live[1].state, state.live[1].step),
            (RunState::Running, "Checking the order")
        );
        let mut state = RunningState::new();
        state.apply(&RunningNowEvent::TogglePanel);
        assert!(!state.open && !state.auto);
        state.apply(&RunningNowEvent::TogglePanel);
        assert!(state.open && !state.auto && state.open_n == 1);
        let mut state = RunningState::new();
        state.apply(&RunningNowEvent::OpenTasks);
        assert!(!state.auto);
    }
}
