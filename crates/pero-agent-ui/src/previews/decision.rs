//! Scripted Decision preview. Gallery advances it on its 50 ms loop.

use std::{sync::Arc, time::Instant};

use crate::look::Look;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::components::decision::{
    DecisionBlock, DecisionContent, DecisionCopy, DecisionEvent, DecisionIcons, DecisionKind,
    DecisionOption, DecisionPagination, DecisionSnapshot, ShownDecision,
};

const STEP_MS: u64 = 50;
const ANSWER_MS: u64 = 3_400;
const RESTART_MS: u64 = 2_600;
const STATUS: &str = "Three tasks wait on you – everything else keeps running.";

const PREV: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6C15 6 9 10.42 9 12C9 13.58 15 18 15 18"/></svg>"#;
const NEXT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6C9 6 15 10.42 15 12C15 13.58 9 18 9 18"/></svg>"#;
const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="currentColor"><path d="M8 2.5c.28 0 .5.22.5.5v4.5H13a.5.5 0 0 1 0 1H8.5V13a.5.5 0 0 1-1 0V8.5H3a.5.5 0 0 1 0-1h4.5V3c0-.28.22-.5.5-.5Z"/></svg>"#;
const CHEVRON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M18 9.00005C18 9.00005 13.5811 15 12 15C10.4188 15 6 9 6 9"/></svg>"#;
const MIC: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7 6.5C7 4.01472 9.01472 2 11.5 2C13.9853 2 16 4.01472 16 6.5V11.5C16 13.9853 13.9853 16 11.5 16C9.01472 16 7 13.9853 7 11.5V6.5Z"/><path d="M11.5 19H11.0828C7.57267 19 4.57706 16.4623 4 13M11.5 19H11.9172C15.4273 19 18.4229 16.4623 19 13M11.5 19V22"/></svg>"#;
const UP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5.5V19"/><path d="M18 11C18 11 13.5811 5.00001 12 5C10.4188 4.99999 6 11 6 11"/></svg>"#;
const SEND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5.5V19"/><path d="M18 11C18 11 13.58 5 12 5C10.42 5 6 11 6 11"/></svg>"#;
const HAND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 68.155 68.155" fill="none" stroke="currentColor" stroke-width="4.7" stroke-linecap="round" stroke-linejoin="round"><path d="M52.5305 32.6557V24.8463C52.5305 22.1016 54.7555 19.8766 57.5001 19.8766C60.2448 19.8766 62.4698 22.1016 62.4698 24.8463V42.027C62.4698 53.3194 53.3154 62.4735 42.0233 62.4735H34.2388M22.7127 39.7552L15.94 31.8537C14.8314 30.5602 13.2129 29.8159 11.5094 29.8159H11.1235C8.11379 29.8159 5.67395 32.2558 5.67395 35.2655C5.67395 36.3412 5.99241 37.393 6.58919 38.2881L16.4118 53.0221C20.3482 58.9269 26.9753 62.4735 34.0719 62.4735"/><path d="M52.534 24.1378V16.3284C52.534 13.5837 50.3091 11.3588 47.5644 11.3588C44.8197 11.3588 42.5948 13.5837 42.5948 16.3284V29.8174"/><path d="M42.5958 29.8198V10.6513C42.5958 7.90661 40.3708 5.68163 37.6262 5.68163C34.8815 5.68163 32.6565 7.90661 32.6565 10.6513V28.4"/><path d="M32.6576 28.3975V16.3284C32.6576 13.5837 30.4326 11.3588 27.6879 11.3588C24.9433 11.3588 22.7183 13.5837 22.7183 16.3284V39.7567"/></svg>"#;

const fn block(x: f32, y: f32, w: f32, h: f32, r: f32, tone: u8) -> DecisionBlock {
    DecisionBlock { x, y, w, h, r, tone }
}

const ILLUSTRATION: &[DecisionBlock] = &[
    block(48., 16., 24., 20., 5., 1),
    block(34., 44., 52., 4., 2., 1),
    block(42., 52., 36., 3., 2., 0),
    block(50., 61., 20., 7., 3., 2),
];
const CHECKLIST: &[DecisionBlock] = &[
    block(12., 12., 44., 5., 2., 1),
    block(12., 22., 96., 3., 1.5, 0),
    block(12., 22., 32., 3., 1.5, 2),
    block(12., 34., 8., 8., 4., 2),
    block(26., 36., 54., 4., 2., 1),
    block(12., 48., 8., 8., 4., 0),
    block(26., 50., 46., 4., 2., 0),
    block(12., 62., 8., 8., 4., 0),
    block(26., 64., 38., 4., 2., 0),
];
const SAMPLE: &[DecisionBlock] = &[
    block(14., 46., 10., 22., 2., 0),
    block(30., 36., 10., 32., 2., 0),
    block(46., 50., 10., 18., 2., 0),
    block(62., 28., 10., 40., 2., 0),
    block(78., 40., 10., 28., 2., 0),
    block(94., 22., 10., 46., 2., 0),
    block(34., 12., 52., 12., 6., 2),
];

fn cards() -> [DecisionContent; 3] {
    [
        DecisionContent {
            task: "Ingest pipeline".into(),
            question: "Which queue should the ingest service use?".into(),
            kind: DecisionKind::Choice,
            facts: Default::default(),
            options: Arc::from([
                DecisionOption {
                    title: "Kafka".into(),
                    summary: "A durable log – a day of events to replay after a bad deploy".into(),
                    recommended: true,
                    blocks: Default::default(),
                },
                DecisionOption {
                    title: "SQS".into(),
                    summary: "Managed, nothing to run – but no replay".into(),
                    recommended: false,
                    blocks: Default::default(),
                },
                DecisionOption {
                    title: "Postgres queue".into(),
                    summary: "The database you already have – won't keep up with the bursts".into(),
                    recommended: false,
                    blocks: Default::default(),
                },
                DecisionOption {
                    title: "NATS JetStream".into(),
                    summary: "Light, with replay – a smaller community".into(),
                    recommended: false,
                    blocks: Default::default(),
                },
            ]),
        },
        DecisionContent {
            task: "Client dashboard".into(),
            question: "Which empty state for the dashboard?".into(),
            kind: DecisionKind::Pick,
            facts: Default::default(),
            options: Arc::from([
                DecisionOption {
                    title: "Illustration".into(),
                    summary: "".into(),
                    recommended: false,
                    blocks: ILLUSTRATION.into(),
                },
                DecisionOption {
                    title: "Setup checklist".into(),
                    summary: "".into(),
                    recommended: true,
                    blocks: CHECKLIST.into(),
                },
                DecisionOption {
                    title: "Sample data".into(),
                    summary: "".into(),
                    recommended: false,
                    blocks: SAMPLE.into(),
                },
            ]),
        },
        DecisionContent {
            task: "Weekly update".into(),
            question: "Send the weekly update to Northwind?".into(),
            kind: DecisionKind::Approval,
            options: Arc::from([
                DecisionOption {
                    title: "Approve".into(),
                    summary: "".into(),
                    recommended: false,
                    blocks: Default::default(),
                },
                DecisionOption {
                    title: "Decline".into(),
                    summary: "".into(),
                    recommended: false,
                    blocks: Default::default(),
                },
            ]),
            facts: Arc::from([
                ("To".into(), "Dana Reyes, Northwind".into()),
                ("Subject".into(), "Week 45: ingest is live, dashboard in review".into()),
                (
                    "Body".into(),
                    "Ingest runs on staging and took Tuesday's spike without losing an event…"
                        .into(),
                ),
            ]),
        },
    ]
}

pub(crate) struct DecisionState {
    cards: [DecisionContent; 3],
    open: Vec<u8>,
    shown: Option<u8>,
    folded: bool,
    auto: bool,
    wait: u64,
    status: String,
    field: bool,
    cursor: u8,
    rows: bool,
    drafts: [String; 3],
    focus: Option<FocusHandle>,
    play: u32,
    pulse: u32,
    pulse_at: Option<Instant>,
    shell: u32,
    leaving: bool,
    held: Option<u8>,
    pop_on: [bool; 3],
    pop_n: [u8; 3],
}

impl DecisionState {
    pub(crate) fn new(focus: Option<FocusHandle>) -> Self {
        Self {
            cards: cards(),
            open: vec![0, 1, 2],
            shown: None,
            folded: false,
            auto: true,
            wait: 0,
            status: STATUS.to_string(),
            field: false,
            cursor: 0,
            rows: false,
            drafts: [String::new(), String::new(), String::new()],
            focus,
            play: 0,
            pulse: 0,
            pulse_at: None,
            shell: 0,
            leaving: false,
            held: None,
            pop_on: [false; 3],
            pop_n: [0; 3],
        }
    }

    pub(crate) fn frame(&self, look: Look, card: impl IntoElement) -> AnyElement {
        let mut frame = div()
            .id("decision-preview")
            .w(px(600.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .font_family("Inter")
            .text_size(px(13.))
            .line_height(px(20.))
            .child(status_line(
                self.status.clone().into(),
                match look {
                    Look::Clean => 0x00000073,
                    Look::Default => 0x8a8a8aff,
                },
            ))
            .child(card)
            .child(composer());
        if let Some(focus) = self.focus.clone() {
            frame = frame.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                focus.focus(window, cx);
            });
        }
        frame.into_any_element()
    }

    pub(crate) fn snapshot(&self) -> DecisionSnapshot {
        let card = if self.leaving { self.held } else { self.current() }.map(|id| {
            let count = if self.leaving { 1 } else { self.open.len() };
            let place = self.open.iter().position(|item| *item == id).unwrap_or(0) + 1;
            let content = self.cards[id as usize].clone();
            let title = if self.folded {
                if count == 1 {
                    "1 decision waiting".into()
                } else {
                    format!("{count} decisions waiting").into()
                }
            } else {
                content.task.clone()
            };
            ShownDecision {
                id,
                title,
                content,
                folded: self.folded,
                pagination: (!self.folded && count > 1).then(|| DecisionPagination {
                    label: format!("{place} of {count}").into(),
                    widest: format!("{count} of {count}").len(),
                }),
                selected: self.rows.then_some(self.cursor as usize),
                editing: self.field,
                draft: self.drafts[id as usize].clone(),
                play: self.play,
                send_visible: self.pop_on[id as usize],
                send_animation: self.pop_n[id as usize],
            }
        });
        DecisionSnapshot {
            card,
            focus: self.focus.clone(),
            shell: self.shell,
            leaving: self.leaving,
            pulse: self.pulse_at.map(|at| (self.pulse, at)),
            copy: DecisionCopy {
                waiting: "Needs you",
                later: "Later",
                show: "Show",
                recommended: "Recommended",
                placeholder: "Something else…",
            },
            icons: DecisionIcons { previous: PREV, next: NEXT, send: SEND },
        }
    }

    pub(crate) fn apply(&mut self, event: &DecisionEvent) {
        match event {
            DecisionEvent::Pick { card, option } => self.pick(*card, *option),
            DecisionEvent::Page { next } => self.page(if *next { 1 } else { -1 }),
            DecisionEvent::Later => self.later(),
            DecisionEvent::Show => self.show(),
            DecisionEvent::EditDraft => self.arm_field(true),
            DecisionEvent::SendDraft => self.send_draft(),
            DecisionEvent::KeyDown(event) => {
                let key = &event.keystroke;
                let mods = &key.modifiers;
                self.on_key(
                    &key.key,
                    key.key_char.as_deref(),
                    mods.platform || mods.control || mods.alt,
                );
            }
        }
    }

    pub(crate) fn tick(&mut self) {
        self.wait = self.wait.saturating_add(STEP_MS);
        if self.open.is_empty() {
            if self.wait >= RESTART_MS {
                self.restart();
            }
            return;
        }
        if self.auto && self.wait >= ANSWER_MS {
            self.answer_front();
        }
    }

    fn restart(&mut self) {
        self.open = vec![0, 1, 2];
        self.shown = None;
        self.folded = false;
        self.auto = true;
        self.wait = 0;
        self.status = STATUS.to_string();
        self.field = false;
        self.cursor = 0;
        self.rows = true;
        self.drafts = [String::new(), String::new(), String::new()];
        self.pop_on = [false; 3];
        self.pop_n = [0; 3];
        self.leaving = false;
        self.held = None;
        self.play = self.play.wrapping_add(1);
        self.pulse = self.pulse.wrapping_add(1);
        self.pulse_at = Some(Instant::now());
        self.shell = self.shell.wrapping_add(1);
    }

    fn current(&self) -> Option<u8> {
        if self.open.is_empty() {
            return None;
        }
        if let Some(id) = self.shown {
            if self.open.contains(&id) {
                return Some(id);
            }
        }
        Some(self.open[0])
    }

    fn land(&mut self, rows: bool) {
        self.cursor = self
            .current()
            .and_then(|id| {
                self.cards[id as usize].options.iter().position(|option| option.recommended)
            })
            .unwrap_or(0) as u8;
        self.rows = rows;
        self.field = false;
        self.play = self.play.wrapping_add(1);
    }

    fn page(&mut self, dir: i32) {
        let Some(cur) = self.current() else { return };
        let n = self.open.len() as i32;
        if n < 2 {
            return;
        }
        self.auto = false;
        let i = self.open.iter().position(|id| *id == cur).unwrap_or(0) as i32;
        self.shown = Some(self.open[(i + dir).rem_euclid(n) as usize]);
        self.land(false);
    }

    fn later(&mut self) {
        if self.open.is_empty() {
            return;
        }
        self.auto = false;
        self.folded = true;
        self.field = false;
        self.rows = false;
        self.play = self.play.wrapping_add(1);
    }

    fn show(&mut self) {
        self.auto = false;
        self.folded = false;
        self.land(true);
    }

    fn arm_field(&mut self, stop: bool) {
        if self.current().is_none() {
            return;
        }
        if stop {
            self.auto = false;
        }
        self.field = true;
        self.rows = false;
    }

    fn pick(&mut self, id: u8, index: usize) {
        let line = if id == 2 {
            if index == 0 { "Approved – on it." } else { "Declined – on it." }
        } else {
            return self
                .decide(id, format!("{} – on it.", self.cards[id as usize].options[index].title));
        };
        self.decide(id, line.to_string());
    }

    fn send_draft(&mut self) {
        let Some(id) = self.current() else { return };
        let text = self.drafts[id as usize].trim().to_string();
        if text.is_empty() {
            return;
        }
        self.decide(id, format!("“{text}” – on it."));
    }

    fn decide(&mut self, id: u8, line: String) {
        let Some(pos) = self.open.iter().position(|item| *item == id) else {
            return;
        };
        let before = self.current();
        let next = if pos + 1 < self.open.len() {
            Some(self.open[pos + 1])
        } else if pos > 0 {
            Some(self.open[pos - 1])
        } else {
            None
        };
        self.open.remove(pos);
        self.shown = next;
        self.status = line;
        self.auto = false;
        self.wait = 0;
        self.field = false;
        self.drafts[id as usize].clear();
        self.sync_pop(id);
        if self.open.is_empty() {
            self.begin_leave(id);
        } else if self.current() != before {
            self.land(false);
        }
    }

    fn answer_front(&mut self) {
        let Some(&id) = self.open.first() else { return };
        let before = self.current();
        self.open.remove(0);
        if before == Some(id) {
            self.shown = self.open.first().copied();
        }
        self.status = script_line(id).to_string();
        self.wait = 0;
        self.drafts[id as usize].clear();
        self.sync_pop(id);
        if self.open.is_empty() {
            self.begin_leave(id);
        } else if self.current() != before {
            self.land(false);
        } else {
            self.field = false;
        }
    }

    fn begin_leave(&mut self, id: u8) {
        self.held = Some(id);
        self.leaving = true;
        self.field = false;
        self.rows = false;
        self.shell = self.shell.wrapping_add(1);
    }

    fn sync_pop(&mut self, id: u8) {
        let shown = !self.drafts[id as usize].trim().is_empty();
        if self.pop_on[id as usize] != shown {
            self.pop_on[id as usize] = shown;
            self.pop_n[id as usize] = self.pop_n[id as usize].wrapping_add(1);
        }
    }

    fn on_key(&mut self, key: &str, ch: Option<&str>, mods: bool) -> bool {
        if self.open.is_empty() || mods || self.folded {
            return false;
        }
        if key == "escape" {
            self.later();
            return true;
        }
        let Some(id) = self.current() else {
            return false;
        };
        let len = self.cards[id as usize].options.len();
        let pick = self.cards[id as usize].kind == DecisionKind::Pick;
        if self.field {
            if key == "enter" {
                self.send_draft();
                return true;
            }
            if matches!(key, "up" | "arrowup") && self.drafts[id as usize].is_empty() {
                self.field = false;
                self.rows = true;
                self.cursor = len.saturating_sub(1) as u8;
                return true;
            }
            if key == "space" {
                self.drafts[id as usize].push(' ');
                self.sync_pop(id);
                return true;
            }
            if key == "backspace" {
                pop_char(&mut self.drafts[id as usize]);
                self.sync_pop(id);
                return true;
            }
            if let Some(ch) = ch.filter(|ch| !ch.chars().any(|c| c.is_control())) {
                self.drafts[id as usize].push_str(ch);
                self.sync_pop(id);
                return true;
            }
            return false;
        }
        if let Some(n) =
            key.parse::<usize>().ok().or_else(|| ch.and_then(|value| value.parse().ok()))
        {
            if (1..=len).contains(&n) {
                self.pick(id, n - 1);
                return true;
            }
            if n == len + 1 {
                self.arm_field(false);
                return true;
            }
        }
        let dir = match key {
            "down" | "arrowdown" => 1,
            "up" | "arrowup" => -1,
            "right" | "arrowright" => 2,
            "left" | "arrowleft" => -2,
            _ => 0,
        };
        if dir == 1 && self.cursor as usize + 1 == len {
            self.arm_field(false);
            return true;
        }
        if dir == 1 || (dir == 2 && pick) {
            self.cursor = (self.cursor as usize + 1).min(len - 1) as u8;
            self.rows = true;
            return true;
        }
        if dir == -1 || (dir == -2 && pick) {
            self.cursor = self.cursor.saturating_sub(1);
            self.rows = true;
            return true;
        }
        if key == "home" {
            self.cursor = 0;
            self.rows = true;
            return true;
        }
        if key == "end" {
            self.cursor = len.saturating_sub(1) as u8;
            self.rows = true;
            return true;
        }
        if matches!(key, "enter" | "space" | " ") {
            self.pick(id, self.cursor as usize);
            return true;
        }
        false
    }
}

fn script_line(id: u8) -> &'static str {
    match id {
        0 => "Kafka – on it.",
        1 => "Setup checklist – on it.",
        _ => "Approved – on it.",
    }
}

fn pop_char(text: &mut String) {
    if let Some((index, _)) = text.char_indices().next_back() {
        text.truncate(index);
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn glyph(data: &str, size: f32, color: u32) -> AnyElement {
    svg()
        .data(data.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(hue(color))
        .into_any_element()
}

fn status_line(text: SharedString, muted: u32) -> AnyElement {
    div()
        .mb(px(8.))
        .px(px(12.))
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(hue(muted))
        .child(mark())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(text),
        )
        .into_any_element()
}

fn mark() -> AnyElement {
    let mut grid = div()
        .size(px(20.))
        .rounded(px(6.))
        .bg(hue(0xffffffff))
        .relative()
        .flex_shrink_0()
        .shadow(vec![shadow(0., 0., 0.5, 0x00000014), shadow(1., 2., 0., 0x0000000d)]);
    for index in 0..9 {
        let col = (index % 3) as f32;
        let row = (index / 3) as f32;
        grid = grid.child(
            div()
                .absolute()
                .left(px(2.5 + col * 5.5))
                .top(px(2.5 + row * 5.5))
                .size(px(4.))
                .rounded(px(1.))
                .bg(hue(0xa651f0ff))
                .opacity(if index % 2 == 0 { 1. } else { 0.25 }),
        );
    }
    grid.into_any_element()
}

fn composer() -> AnyElement {
    let icon = 0x00000072;
    let ink = 0x000000e0;
    let muted = 0x00000073;
    div()
        .rounded(px(16.))
        .bg(hue(0xffffffff))
        .shadow(vec![
            shadow(0., 0., 0.5, 0x0000000f),
            shadow(1., 1., -1., 0x0000001a),
            shadow(1., 2., 0., 0x0000000d),
        ])
        .pt(px(14.))
        .px(px(10.))
        .pb(px(10.))
        .child(
            div()
                .h(px(40.))
                .px(px(4.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(hue(0x0000005c))
                .child("Ask for anything…"),
        )
        .child(
            div()
                .mt(px(14.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div().flex().items_center().gap(px(4.)).child(icon_btn(PLUS, icon)).child(
                        div()
                            .h(px(28.))
                            .pl(px(8.))
                            .pr(px(10.))
                            .rounded(px(8.))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .text_color(hue(muted))
                            .child(glyph(HAND, 16., icon))
                            .child("Request approval"),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            div()
                                .h(px(28.))
                                .pl(px(8.))
                                .pr(px(6.))
                                .rounded(px(8.))
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .text_size(px(13.))
                                .line_height(px(20.))
                                .text_color(hue(ink))
                                .child("Auto")
                                .child(
                                    div()
                                        .size(px(16.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(glyph(CHEVRON, 14., icon)),
                                ),
                        )
                        .child(icon_btn(MIC, icon))
                        .child(
                            div()
                                .ml(px(2.))
                                .size(px(28.))
                                .rounded(px(8.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(hue(0x0000000f))
                                .child(glyph(UP, 16., 0x00000045)),
                        ),
                ),
        )
        .into_any_element()
}

fn icon_btn(data: &str, color: u32) -> AnyElement {
    div()
        .size(px(28.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(hue(color))
        .hover(|el| el.bg(hue(0x00000008)))
        .child(glyph(data, 16., color))
        .into_any_element()
}

fn shadow(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}

#[cfg(test)]
mod tests {
    use super::{DecisionEvent, DecisionState, STATUS};

    fn advance(state: &mut DecisionState, steps: u64) {
        for _ in 0..steps {
            state.tick();
        }
    }

    #[test]
    fn clock_answers_then_restarts() {
        let mut state = DecisionState::new(None);
        advance(&mut state, 67);
        assert_eq!(state.open, vec![0, 1, 2]);
        state.tick();
        assert_eq!(state.open, vec![1, 2]);
        assert_eq!(state.status, "Kafka – on it.");
        assert_eq!(state.current(), Some(1));
        assert!(state.auto);
        advance(&mut state, 68);
        assert_eq!(state.open, vec![2]);
        assert_eq!(state.status, "Setup checklist – on it.");
        advance(&mut state, 68);
        assert!(state.open.is_empty());
        assert_eq!(state.status, "Approved – on it.");
        assert!(state.leaving);
        assert_eq!(state.held, Some(2));
        advance(&mut state, 51);
        assert!(state.open.is_empty());
        state.tick();
        assert_eq!(state.open, vec![0, 1, 2]);
        assert_eq!(state.status, STATUS);
        assert!(state.auto);
        assert!(!state.folded);
        assert!(!state.leaving);
        assert_eq!(state.pulse, 1);
    }

    #[test]
    fn clicks_stop_the_clock_until_the_queue_restarts() {
        let mut state = DecisionState::new(None);
        state.apply(&DecisionEvent::Page { next: false });
        assert!(!state.auto);
        assert_eq!(state.current(), Some(2));
        let card = state.snapshot().card.unwrap();
        assert_eq!(card.title.as_ref(), "Weekly update");
        assert_eq!(card.pagination.unwrap().label.as_ref(), "3 of 3");
        advance(&mut state, 80);
        assert_eq!(state.open, vec![0, 1, 2]);
        state.apply(&DecisionEvent::Pick { card: 0, option: 1 });
        assert_eq!(state.status, "SQS – on it.");
        assert_eq!(state.open, vec![1, 2]);
        state.apply(&DecisionEvent::Later);
        assert!(state.snapshot().card.unwrap().folded);
        state.apply(&DecisionEvent::Show);
        assert!(!state.folded);
        state.apply(&DecisionEvent::Pick { card: 1, option: 0 });
        state.apply(&DecisionEvent::Pick { card: 2, option: 1 });
        assert!(state.open.is_empty());
        assert_eq!(state.status, "Declined – on it.");
        advance(&mut state, 52);
        assert!(state.auto);
        assert_eq!(state.open, vec![0, 1, 2]);
        assert_eq!(state.status, STATUS);
    }

    #[test]
    fn keys_follow_the_rows_and_the_field() {
        let mut state = DecisionState::new(None);
        assert!(!state.on_key("down", None, true));
        assert!(state.on_key("down", None, false));
        assert_eq!(state.cursor, 1);
        assert!(state.auto);
        assert!(state.on_key("enter", None, false));
        assert_eq!(state.status, "SQS – on it.");
        assert_eq!(state.open, vec![1, 2]);
        assert!(!state.auto);
        let mut fresh = DecisionState::new(None);
        assert!(fresh.on_key("5", None, false));
        assert!(fresh.field);
        assert!(fresh.auto);
        assert!(fresh.on_key("a", Some("a"), false));
        assert!(fresh.auto);
        assert!(fresh.on_key("enter", None, false));
        assert!(!fresh.auto);
        assert_eq!(fresh.status, "“a” – on it.");
        assert_eq!(fresh.current(), Some(1));
    }
}
