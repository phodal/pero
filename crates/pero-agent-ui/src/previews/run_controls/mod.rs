//! Run Controls, matching the affectUI Clean and Default previews.
//!
//! The gallery ticks every 50ms. The script waits 900ms, then reveals one
//! token per tick. A click or key sets `auto` off, which skips only the
//! scripted "Keep it to three days" steer. Streaming and the queue keep going.

use std::cell::Cell;
use std::collections::VecDeque;

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Entity, ScrollHandle, Styled, px};

use crate::components::run_controls::{
    Mode, Perm, Phase, RunAction, RunControlsKey, RunControlsSnapshot, Steer, composer_text_style,
    ease_out,
};
use crate::look::Look;

mod copy;
use copy::{PACK, PACK_ASK, PLAN, PROMPT, STEER, THREE, first_pass};

#[cfg(test)]
mod tests;
const TICK_MS: f32 = 50.;
const FIRST_MS: f32 = 900.;
const TOKEN_MS: f32 = 50.;
const QUEUE_MS: f32 = 1_100.;
const RING_MS: f32 = 400.;

#[derive(Clone, Debug)]
pub(crate) struct Queued {
    pub(crate) id: u32,
    pub(crate) text: String,
    pub(crate) born: f32,
}

pub(crate) enum KeyEffect {
    Bubble,
    Consume,
    Queue,
}

pub(crate) struct RunControlsState {
    pub(crate) motion: f32,
    pub(crate) phase: Phase,
    pub(crate) phase_at: f32,
    pub(crate) turn_at: f32,
    pub(crate) answer: String,
    pub(crate) steers: Vec<Steer>,
    pub(crate) prompt: Option<String>,
    pub(crate) queue: VecDeque<Queued>,
    pub(crate) mode: Mode,
    pub(crate) perm: Perm,
    pub(crate) menu: bool,
    pub(crate) menu_index: usize,
    pub(crate) menu_at: f32,
    pub(crate) took: Option<f32>,
    pub(crate) follow: bool,
    pub(crate) scroll: ScrollHandle,
    pub(crate) auto: bool,
    tokens: VecDeque<String>,
    plan: bool,
    wait: f32,
    queue_left: f32,
    run_started: f32,
    next_id: u32,
    drawn: usize,
    ring_from: f32,
    ring_goal: f32,
    ring_t: f32,
    controls: Cell<u8>,
    controls_at: Cell<f32>,
}

impl RunControlsState {
    pub(crate) fn new() -> Self {
        Self {
            motion: 0.,
            phase: Phase::Running,
            phase_at: 0.,
            turn_at: 0.,
            answer: String::new(),
            steers: Vec::new(),
            prompt: Some(PROMPT.to_string()),
            queue: VecDeque::from([Queued {
                id: 1,
                text: PACK_ASK.to_string(),
                born: 0.,
            }]),
            mode: Mode::Act,
            perm: Perm::Ask,
            menu: false,
            menu_index: 0,
            menu_at: 0.,
            took: None,
            follow: true,
            scroll: ScrollHandle::new(),
            auto: true,
            tokens: tokenize(PLAN),
            plan: true,
            wait: FIRST_MS,
            queue_left: -1.,
            run_started: 0.,
            next_id: 2,
            drawn: 0,
            ring_from: 0.34,
            ring_goal: 0.34,
            ring_t: 0.,
            controls: Cell::new(255),
            controls_at: Cell::new(0.),
        }
    }

    /// Composer hint. The demo textarea uses the steer sentence only while a
    /// run is in progress (`status === "running"`); every other phase asks.
    pub(crate) fn composer_placeholder(&self) -> &'static str {
        if self.phase == Phase::Running {
            "Steer the agent, or queue what's next\u{2026}"
        } else {
            "Ask the agent\u{2026}"
        }
    }

    pub(crate) fn tick(&mut self) {
        self.motion += TICK_MS;
        if self.phase == Phase::Running {
            self.wait -= TICK_MS;
            if self.wait <= 0. {
                if let Some(token) = self.tokens.pop_front() {
                    self.answer.push_str(&token);
                    self.maybe_auto_steer();
                    self.sync_ring();
                    self.wait = TOKEN_MS;
                } else {
                    self.finish();
                }
            }
        } else if self.phase == Phase::Done && self.queue_left >= 0. {
            self.queue_left -= TICK_MS;
            if self.queue_left <= 0. {
                self.queue_left = -1.;
                if let Some(item) = self.queue.pop_front() {
                    self.send(item.text);
                }
            }
        }
        if self.answer.len() != self.drawn {
            if self.follow {
                self.scroll.scroll_to_bottom();
            }
            self.drawn = self.answer.len();
        }
    }

    pub(crate) fn apply(&mut self, action: RunAction, draft: &str) -> bool {
        self.nudge();
        let draft = draft.trim();
        match action {
            RunAction::Stop => self.stop_run(),
            RunAction::Resume => self.resume_run(),
            RunAction::Retry => self.retry_run(),
            RunAction::Steer if !draft.is_empty() => {
                self.submit(draft);
                return true;
            }
            RunAction::Queue if !draft.is_empty() => {
                self.enqueue(draft);
                return true;
            }
            _ => {}
        }
        false
    }

    pub(crate) fn nudge(&mut self) {
        self.auto = false;
    }

    pub(crate) fn key_down(&mut self, key: RunControlsKey) -> KeyEffect {
        self.nudge();
        if self.menu {
            let handled = match key {
                RunControlsKey::Up => {
                    self.menu_move(-1);
                    true
                }
                RunControlsKey::Down => {
                    self.menu_move(1);
                    true
                }
                RunControlsKey::Home => {
                    self.menu_edge(false);
                    true
                }
                RunControlsKey::End => {
                    self.menu_edge(true);
                    true
                }
                RunControlsKey::Enter { .. } => {
                    self.menu_pick();
                    true
                }
                RunControlsKey::Escape | RunControlsKey::Tab => {
                    self.close_menu();
                    true
                }
                RunControlsKey::Other => false,
            };
            if handled {
                return KeyEffect::Consume;
            }
        }
        match key {
            RunControlsKey::Escape if self.phase == Phase::Running => {
                self.stop_run();
                KeyEffect::Consume
            }
            RunControlsKey::Enter { alt: true } => KeyEffect::Queue,
            _ => KeyEffect::Bubble,
        }
    }

    pub(crate) fn snapshot(&self, composer: AnyElement, has_draft: bool) -> RunControlsSnapshot {
        let kind = if self.phase == Phase::Running {
            u8::from(has_draft)
        } else {
            2
        };
        RunControlsSnapshot {
            composer,
            has_draft,
            motion: self.motion,
            phase: self.phase,
            phase_at: self.phase_at,
            turn_at: self.turn_at,
            answer: self.answer.clone(),
            steers: self.steers.clone(),
            prompt: self.prompt.clone(),
            queue: copy::queue(&self.queue),
            mode: self.mode,
            perm: self.perm,
            menu: self.menu,
            menu_index: self.menu_index,
            menu_at: self.menu_at,
            scroll: self.scroll.clone(),
            control_age: self.control_age(kind),
            context: self.context(),
            ring: self.ring(),
            agent_mark: copy::pixel_bits(copy::AGENT_ID),
            copy: copy::labels(self),
            icons: copy::icons(),
        }
    }

    pub(crate) fn stop_run(&mut self) {
        self.menu = false;
        if self.phase == Phase::Running {
            self.phase = Phase::Stopped;
            self.phase_at = self.motion;
        }
    }

    pub(crate) fn resume_run(&mut self) {
        self.menu = false;
        if self.phase != Phase::Stopped {
            return;
        }
        self.phase = Phase::Running;
        self.phase_at = self.motion;
        self.wait = if self.answer.is_empty() {
            FIRST_MS
        } else {
            TOKEN_MS
        };
    }

    pub(crate) fn retry_run(&mut self) {
        self.menu = false;
        if self.phase == Phase::Running {
            return;
        }
        if let Some(prompt) = self.prompt.clone() {
            self.send(prompt);
        }
    }

    pub(crate) fn dismiss(&mut self) {
        self.nudge();
        self.menu = false;
        self.tokens.clear();
        self.prompt = None;
        self.answer.clear();
        self.steers.clear();
        self.plan = false;
        self.phase = Phase::Idle;
        self.phase_at = self.motion;
        self.took = None;
        self.queue_left = -1.;
        self.sync_ring();
    }

    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.nudge();
        self.mode = mode;
        self.menu = false;
    }

    pub(crate) fn set_perm(&mut self, perm: Perm) {
        self.nudge();
        self.menu = false;
        if self.mode != Mode::Chat {
            self.perm = perm;
        }
    }

    pub(crate) fn toggle_menu(&mut self) {
        self.nudge();
        if self.mode == Mode::Chat {
            self.menu = false;
            return;
        }
        self.menu = !self.menu;
        if self.menu {
            self.menu_at = self.motion;
            self.menu_index = self.perm.index();
        }
    }

    pub(crate) fn close_menu(&mut self) {
        self.menu = false;
    }

    pub(crate) fn menu_move(&mut self, delta: i32) {
        if self.menu {
            self.menu_index = (self.menu_index as i32 + delta).rem_euclid(3) as usize;
        }
    }

    pub(crate) fn menu_edge(&mut self, end: bool) {
        if self.menu {
            self.menu_index = if end { 2 } else { 0 };
        }
    }

    pub(crate) fn menu_pick(&mut self) {
        if self.menu {
            self.set_perm(Perm::at(self.menu_index));
        }
    }

    pub(crate) fn unqueue(&mut self, id: u32) {
        self.nudge();
        self.menu = false;
        self.queue.retain(|item| item.id != id);
        if self.phase == Phase::Done {
            self.queue_left = if self.queue.is_empty() { -1. } else { QUEUE_MS };
        }
    }

    pub(crate) fn on_log_scroll(&mut self, delta_y: f32) {
        if delta_y > 0.5 {
            self.follow = false;
        }
        let max = self.scroll.max_offset().y.as_f32();
        let gap = self.scroll.offset().y.as_f32() + max;
        if max < 8. || gap < 24. {
            self.follow = true;
        }
    }

    pub(crate) fn control_age(&self, kind: u8) -> f32 {
        if self.controls.get() != kind {
            self.controls.set(kind);
            self.controls_at.set(self.motion);
        }
        self.motion - self.controls_at.get()
    }

    pub(crate) fn ring(&self) -> f32 {
        let u = ease_out(((self.motion - self.ring_t) / RING_MS).clamp(0., 1.));
        self.ring_from + (self.ring_goal - self.ring_from) * u
    }

    pub(crate) fn context(&self) -> f32 {
        context_ratio(&self.answer)
    }

    fn submit(&mut self, text: &str) {
        self.menu = false;
        if self.phase == Phase::Running {
            self.insert_steer(text);
        } else {
            self.send(text.to_string());
        }
    }

    fn enqueue(&mut self, text: &str) {
        self.menu = false;
        self.queue.push_back(Queued {
            id: self.next_id,
            text: text.to_string(),
            born: self.motion,
        });
        self.next_id += 1;
        if self.phase == Phase::Done {
            self.queue_left = QUEUE_MS;
        }
    }

    fn send(&mut self, text: String) {
        let fresh = self.prompt.is_none();
        self.menu = false;
        self.plan = text == PROMPT;
        let script = if text == PROMPT {
            PLAN.to_string()
        } else if text == PACK_ASK {
            PACK.to_string()
        } else {
            first_pass(&text)
        };
        self.prompt = Some(text);
        self.answer.clear();
        self.steers.clear();
        self.tokens = tokenize(&script);
        self.took = None;
        self.phase = Phase::Running;
        self.phase_at = self.motion;
        self.wait = FIRST_MS;
        self.run_started = self.motion;
        self.follow = true;
        self.queue_left = -1.;
        if fresh {
            self.turn_at = self.motion;
        }
        self.sync_ring();
    }

    fn insert_steer(&mut self, text: &str) {
        self.steers.push(Steer {
            at: self.answer.len(),
            text: text.to_string(),
            born: self.motion,
        });
        let next = if text == STEER {
            THREE.to_string()
        } else {
            let rest: String = self.tokens.iter().cloned().collect();
            let cleaned = text.trim_end_matches(['.', '!']);
            format!(" Noted – {}. {rest}", cleaned.to_lowercase())
        };
        self.tokens = tokenize(&next);
    }

    fn maybe_auto_steer(&mut self) {
        if self.auto
            && self.plan
            && self.answer.chars().count() > 100
            && self.answer.ends_with("\n\n")
        {
            self.plan = false;
            self.insert_steer(STEER);
        }
    }

    fn finish(&mut self) {
        self.phase = Phase::Done;
        self.phase_at = self.motion;
        self.took = Some((self.motion - self.run_started) / 1_000.);
        self.queue_left = if self.queue.is_empty() { -1. } else { QUEUE_MS };
    }

    fn sync_ring(&mut self) {
        let goal = context_ratio(&self.answer);
        if (goal - self.ring_goal).abs() < 0.000_5 {
            return;
        }
        self.ring_from = self.ring();
        self.ring_goal = goal;
        self.ring_t = self.motion;
    }
}

pub(crate) fn context_ratio(answer: &str) -> f32 {
    let words = if answer.trim().is_empty() {
        0.
    } else {
        answer.split_whitespace().count() as f32
    };
    (0.34 + words * 0.0021).min(0.96)
}

fn tokenize(text: &str) -> VecDeque<String> {
    let mut out = VecDeque::new();
    let mut chars = text.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        let word = !ch.is_whitespace();
        let mut end = start + ch.len_utf8();
        if word {
            while let Some(&(i, c)) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                chars.next();
                end = i + c.len_utf8();
            }
        }
        while let Some(&(i, c)) = chars.peek() {
            if !c.is_whitespace() {
                break;
            }
            chars.next();
            end = i + c.len_utf8();
        }
        out.push_back(text[start..end].to_string());
    }
    out
}

pub(crate) fn composer_field(input: &Entity<InputState>, look: Look) -> AnyElement {
    let (font, ink) = composer_text_style(look);
    Styled::h(
        Input::new(input)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .text_size(font)
            .text_color(ink)
            .line_height(px(20.))
            .px(px(4.))
            .py(px(0.)),
        px(40.),
    )
    .into_any_element()
}
