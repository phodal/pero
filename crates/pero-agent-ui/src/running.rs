//! Running Now: the Acme header and the task popover under the pill.
//!
//! The gallery ticks every 50ms. While `auto` is set, 38 ticks are one 1900ms
//! step. The demo counter starts at 0, so the first advance is counter 1. A
//! positive multiple of 14 restores the opening snapshot; every other step
//! advances the running task at `counter % running`. A click clears `auto`.
//! Pie, tint, and text swaps sample `Instant` and keep a frame pump alive
//! between ticks. Pop, badge, and Open use GPUI's animation clock.

use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;
use std::time::{Duration, Instant};
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::gallery::Gallery;
use crate::look::Look;

const INTERVAL: u8 = 38;
const PERIOD: usize = 14;
const PIE_MS: f32 = 700.;
const TINT_MS: f32 = 400.;
const SWAP_MS: f32 = 340.;
const SWAP_HOLD: f32 = 360.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunState { Running, Needs, Paused, Done }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone { Orange, Amber, Teal, Blue, Muted }

struct Task {
    title: &'static str, steps: &'static [&'static str], ask_at: Option<u8>, ask: Option<&'static str>,
}
const TASKS: [Task; 5] = [
    Task { title: "Ingest pipeline", steps: &["Fetching 38 sources", "Parsing 1,284 files", "Embedding chunks", "Writing the index"], ask_at: None, ask: None },
    Task { title: "Refund review", steps: &["Reading the ticket", "Checking the order", "Sending the refund"], ask_at: None, ask: None },
    Task { title: "Weekly report", steps: &["Pulling metrics", "Drafting the summary", "Building 4 charts", "Checking numbers", "Formatting the PDF"], ask_at: None, ask: None },
    Task { title: "Dependency upgrade", steps: &["Reading changelogs", "Running 212 tests", "Fixing 3 type errors", "Opening a pull request"], ask_at: None, ask: None },
    Task { title: "Lead enrichment", steps: &["Loading 420 leads", "Matching companies", "Finding titles", "Scoring fit", "Writing to the CRM", "Posting a summary"], ask_at: Some(3), ask: Some("Which CRM field gets the score?") },
];

#[derive(Clone, Copy, PartialEq, Eq)]
struct Live { done: u8, state: RunState, step: &'static str }

fn listed(task: &Task, done: u8) -> &'static str {
    task.steps[usize::from(done).min(task.steps.len() - 1)]
}
fn opening() -> [Live; 5] {
    fn at(index: usize, done: u8, state: RunState, step: Option<&'static str>) -> Live {
        Live { done, state, step: step.unwrap_or(listed(&TASKS[index], done)) }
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
    let running: Vec<usize> = live.iter().enumerate().filter(|(_, item)| item.state == RunState::Running).map(|(index, _)| index).collect();
    if running.is_empty() { return; }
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
    if live.state == RunState::Done { return 1.; }
    let total = task.steps.len() as f32;
    if total == 0. { 0. } else { (f32::from(live.done) / total).clamp(0., 1.) }
}
fn tone_of(state: RunState, ratio: f32) -> Tone {
    if state == RunState::Done { Tone::Blue }
    else if state == RunState::Paused { Tone::Muted }
    else if ratio <= 0.25 { Tone::Orange }
    else if ratio <= 0.5 { Tone::Amber }
    else { Tone::Teal }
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
struct Glide { from: f32, to: f32, at: Instant }
#[derive(Clone, Copy)]
struct Tint { from: Tone, to: Tone, at: Instant }
struct Line { cur: String, prev: String, at: u32, when: Instant }
#[derive(Clone, Copy)]
struct Num { cur: u8, prev: u8, at: u32, on: bool, when: Instant }

fn age_ms(at: Instant) -> f32 { at.elapsed().as_secs_f32() * 1000. }
fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..6 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 { break; }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}
fn ease_clean(t: f32) -> f32 { bez(t, 0.22, 1., 0.36, 1.) }
fn ease_default(t: f32) -> f32 { bez(t, 0.32, 0.72, 0.24, 1.) }
fn ease_css(t: f32) -> f32 { bez(t, 0.25, 0.1, 0.25, 1.) }
fn ease_fn(clean: bool) -> fn(f32) -> f32 { if clean { ease_clean } else { ease_default } }
fn sample_glide(glide: Glide, ms: f32, ease: fn(f32) -> f32) -> f32 {
    if (glide.to - glide.from).abs() < 0.0001 { return glide.to; }
    let t = (age_ms(glide.at) / ms).clamp(0., 1.);
    if t >= 1. { glide.to } else { glide.from + (glide.to - glide.from) * ease(t) }
}

pub(super) struct RunningState {
    live: [Live; 5], ticks: u8, cursor: usize, auto: bool, open: bool, open_n: u16, now: u32,
    clean: Cell<bool>, still: Cell<bool>, lines: [Line; 5], pie: [Glide; 5], tint: [Tint; 5], was: [RunState; 5],
    badge_n: [u16; 5], mark_n: [u16; 5], run_n: Num, need_n: Num, pause_n: Num,
}

impl RunningState {
    pub(super) fn new() -> Self {
        let live = opening();
        let now = Instant::now();
        let (running, needs, _) = counts(&live);
        let mut state = Self {
            live, ticks: 0, cursor: 0, auto: true, open: true, open_n: 0, now: 0,
            clean: Cell::new(true), still: Cell::new(false),
            lines: std::array::from_fn(|_| Line { cur: String::new(), prev: String::new(), at: 0, when: now }),
            pie: [Glide { from: 0., to: 0., at: now }; 5],
            tint: [Tint { from: Tone::Orange, to: Tone::Orange, at: now }; 5],
            was: [RunState::Running; 5], badge_n: [0; 5], mark_n: [0; 5],
            run_n: Num { cur: running, prev: running, at: 0, on: running > 0, when: now },
            need_n: Num { cur: needs, prev: needs, at: 0, on: needs > 0, when: now },
            pause_n: Num { cur: 0, prev: 0, at: 0, on: false, when: now },
        };
        state.boot(now);
        state
    }
    fn boot(&mut self, now: Instant) {
        let (running, needs, paused) = counts(&self.live);
        self.run_n = Num { cur: running, prev: running, at: 0, on: running > 0, when: now };
        self.need_n = Num { cur: needs, prev: needs, at: 0, on: needs > 0, when: now };
        self.pause_n = Num { cur: paused, prev: paused, at: 0, on: running == 0 && needs == 0 && paused > 0, when: now };
        for index in 0..5 {
            let ratio = ratio_of(&self.live[index], &TASKS[index]);
            let tone = tone_of(self.live[index].state, ratio);
            self.pie[index] = Glide { from: ratio, to: ratio, at: now };
            self.tint[index] = Tint { from: tone, to: tone, at: now };
            let text = label_of(&self.live[index]);
            self.lines[index] = Line { prev: text.clone(), cur: text, at: 0, when: now };
            self.was[index] = self.live[index].state;
        }
    }
    pub(super) fn tick(&mut self) {
        self.now = self.now.saturating_add(50);
        if self.auto {
            self.ticks = self.ticks.saturating_add(1);
            if self.ticks >= INTERVAL {
                self.ticks = 0;
                self.cursor = self.cursor.wrapping_add(1);
                if self.cursor % PERIOD == 0 { self.live = opening(); } else { advance(&mut self.live, self.cursor); }
            }
        }
        self.sync_motion();
    }
    fn stop(&mut self) { self.auto = false; }
    fn toggle(&mut self) {
        self.auto = false;
        self.open = !self.open;
        if self.open { self.open_n = self.open_n.wrapping_add(1); }
    }
    fn pause_at(&mut self, index: usize) {
        self.auto = false;
        if self.live[index].state == RunState::Running { self.live[index].state = RunState::Paused; }
        self.sync_motion();
    }
    fn resume_at(&mut self, index: usize) {
        self.auto = false;
        if self.live[index].state == RunState::Paused {
            self.live[index].state = RunState::Running;
            self.live[index].step = listed(&TASKS[index], self.live[index].done);
        }
        self.sync_motion();
    }
    fn open_at(&mut self, index: usize) {
        self.auto = false;
        if self.live[index].state == RunState::Needs {
            self.live[index].state = RunState::Running;
            self.live[index].step = listed(&TASKS[index], self.live[index].done);
        }
        self.sync_motion();
    }
    fn sync_motion(&mut self) {
        let now_ms = self.now;
        let ease = ease_fn(self.clean.get());
        let (running, needs, paused) = counts(&self.live);
        note_num(&mut self.run_n, running, running > 0, now_ms);
        note_num(&mut self.need_n, needs, needs > 0, now_ms);
        note_num(&mut self.pause_n, paused, running == 0 && needs == 0 && paused > 0, now_ms);
        for index in 0..5 {
            let live = self.live[index];
            let ratio = ratio_of(&live, &TASKS[index]);
            let tone = tone_of(live.state, ratio);
            let mut moved = false;
            if tone != self.tint[index].to {
                self.tint[index].from = self.tint[index].to;
                self.tint[index].to = tone;
                self.tint[index].at = Instant::now();
                moved = true;
            }
            if (ratio - self.pie[index].to).abs() > 0.0001 {
                let shown = sample_glide(self.pie[index], PIE_MS, ease);
                self.pie[index] = Glide { from: shown, to: ratio, at: Instant::now() };
                moved = true;
            }
            if moved { self.mark_n[index] = self.mark_n[index].wrapping_add(1); }
            let text = label_of(&live);
            if text != self.lines[index].cur {
                self.lines[index].prev = std::mem::replace(&mut self.lines[index].cur, text);
                self.lines[index].at = now_ms;
                self.lines[index].when = Instant::now();
            }
            if live.state == RunState::Needs && self.was[index] != RunState::Needs {
                self.badge_n[index] = self.badge_n[index].wrapping_add(1);
            }
            self.was[index] = live.state;
        }
    }
}

fn note_num(slot: &mut Num, value: u8, on: bool, now: u32) {
    if !on {
        *slot = Num { cur: value, prev: value, at: 0, on: false, when: slot.when };
        return;
    }
    if !slot.on {
        *slot = Num { cur: value, prev: value, at: 0, on: true, when: Instant::now() };
        return;
    }
    if slot.cur != value {
        slot.prev = slot.cur;
        slot.cur = value;
        slot.at = now;
        slot.when = Instant::now();
    }
}

fn hue(color: u32) -> Hsla { rgba(color).into() }
fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    if t <= 0. { return a; }
    if t >= 1. { return b; }
    let a = Rgba::from(a);
    let b = Rgba::from(b);
    Hsla::from(Rgba { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: a.a + (b.a - a.a) * t })
}
fn nums() -> FontFeatures { FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}
fn lift(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}
fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 12., 28., -10., 0x00000029), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a), shade(0., 14., 32., -12., 0x0000002e)]
    }
}

#[derive(Clone, Copy)]
struct Skin {
    clean: bool, tray: Hsla, tray_hover: Hsla, card: Hsla, strong: Hsla, ink: Hsla, text: Hsla, muted: Hsla,
    faint: Hsla, icon: Hsla, line: Hsla, hover: Hsla, press: Hsla, word: Hsla, trigger_bg: Hsla, trigger_hover: Hsla,
    open_bg: Hsla, open_hover: Hsla, badge: Hsla, badge_wash: Hsla, teal: Hsla, amber: Hsla, orange: Hsla, blue: Hsla,
    panel_w: f32, panel_r: f32, bar_r: f32, trigger_h: f32, trigger_pl: f32, trigger_pr: f32, trigger_r: f32,
    head_h: f32, head_px: f32, head_pb: f32, row_r: f32, badge_h: f32, badge_px: f32, badge_font: f32, btn_r: f32,
    open_px: f32, foot_pl: f32, foot_pr: f32, foot_r: f32, label_size: f32, label_lh: f32, count_size: f32, pop_ms: u64,
}
fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let pick = |light: u32, solid: u32| hue(if clean { light } else { solid });
    let n = |a: f32, b: f32| if clean { a } else { b };
    Skin {
        clean, tray: pick(0xffffffff, 0xf0f0f0ff), tray_hover: pick(0xfafafaff, 0xe8e8e8ff), card: hue(0xffffffff),
        strong: pick(0x000000ff, 0x171717ff), ink: pick(0x000000e0, 0x171717ff), text: pick(0x0000009c, 0x6b6b6bff),
        muted: pick(0x00000073, 0x8a8a8aff), faint: pick(0x00000045, 0xb8b8b8ff), icon: pick(0x00000072, 0x8a8a8aff),
        line: pick(0x0000000f, 0xecececff), hover: pick(0x0000000a, 0xf5f5f5ff), press: pick(0x00000012, 0xedededff),
        word: pick(0x0000009c, 0x8a8a8aff), trigger_bg: pick(0xffffffff, 0xf0f0f0ff), trigger_hover: pick(0xfafafaff, 0xe8e8e8ff),
        open_bg: pick(0xffffffff, 0xf2f2f2ff), open_hover: pick(0xf7f7f7ff, 0xedededff), badge: hue(0x8f6c00ff),
        badge_wash: pick(0xe8b00024, 0xf9f1d6ff), teal: hue(0x13b3a0ff), amber: hue(0xe8b000ff), orange: hue(0xf28a2eff),
        blue: hue(0x0190feff), panel_w: n(340., 348.), panel_r: n(10., 16.), bar_r: n(10., 12.), trigger_h: n(28., 30.),
        trigger_pl: n(10., 11.), trigger_pr: n(8., 9.), trigger_r: n(6., 8.), head_h: n(28., 32.), head_px: n(8., 10.),
        head_pb: n(0., 2.), row_r: n(6., 8.), badge_h: n(18., 20.), badge_px: n(6., 7.), badge_font: n(11., 11.5),
        btn_r: n(6., 7.), open_px: n(8., 9.), foot_pl: n(9., 13.), foot_pr: n(8., 9.), foot_r: n(6., 10.),
        label_size: n(10., 13.), label_lh: n(16., 20.), count_size: n(10., 12.), pop_ms: if clean { 180 } else { 200 },
    }
}
fn tone_color(tone: Tone, sk: &Skin) -> Hsla {
    match tone { Tone::Orange => sk.orange, Tone::Amber => sk.amber, Tone::Teal => sk.teal, Tone::Blue => sk.blue, Tone::Muted => sk.muted }
}
fn tint_now(tint: Tint, sk: &Skin) -> Hsla {
    let to = tone_color(tint.to, sk);
    if tint.from == tint.to { return to; }
    let t = (age_ms(tint.at) / TINT_MS).clamp(0., 1.);
    if t >= 1. { to } else { mix(tone_color(tint.from, sk), to, ease_css(t)) }
}

pub(super) fn running_view(gallery: &Gallery, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    gallery.running.clean.set(look == Look::Clean);
    gallery.running.still.set(cx.reduce_motion());
    let sk = skin(look);
    let state = &gallery.running;
    let (running, needs, paused) = counts(&state.live);
    let open = state.open;
    let lift = 6. - (48. - sk.trigger_h) * 0.5;
    let mut root = div().w(px(720.)).flex().flex_col().font_family("Inter").text_size(px(13.)).line_height(px(20.))
        .font_weight(FontWeight::NORMAL).text_color(if sk.clean { sk.ink } else { sk.text })
        .child(bar(state, running, needs, paused, open, &sk, cx));
    if open {
        root = root.child(div().w_full().flex().justify_end().pr(px(10.)).mt(px(lift)).child(panel(state, &sk, cx)));
    }
    root.into_any_element()
}
fn bar(state: &RunningState, running: u8, needs: u8, paused: u8, open: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div().w_full().h(px(48.)).flex_shrink_0().pl(px(14.)).pr(px(10.)).flex().items_center().justify_between().gap(px(12.))
        .rounded(px(sk.bar_r)).bg(hue(0xffffffff)).shadow(lift(sk.clean))
        .child(brand()).child(trigger(state, running, needs, paused, open, sk, cx)).into_any_element()
}
fn brand() -> AnyElement {
    div().flex().items_center().gap(px(8.)).min_w(px(0.)).child(logo())
        .child(div().flex().items_center().min_w(px(0.)).overflow_hidden().whitespace_nowrap().text_size(px(13.)).line_height(px(20.)).text_color(hue(0x8a8a8aff))
            .child("Acme ").child(div().text_color(hue(0xc8c8c8ff)).child("/")).child(" ")
            .child(div().font_weight(FontWeight::MEDIUM).text_color(hue(0x171717ff)).child("Agents")))
        .into_any_element()
}
fn logo() -> AnyElement {
    div().relative().size(px(16.)).flex_shrink_0().rounded(px(4.)).bg(hue(0x171717ff))
        .child(div().absolute().left(px(3.75)).top(px(3.75)).child(brand_mark())).into_any_element()
}
fn trigger(state: &RunningState, running: u8, needs: u8, paused: u8, open: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let bg = if !sk.clean && open { sk.tray_hover } else { sk.trigger_bg };
    let hover = sk.trigger_hover;
    let icon = sk.icon;
    let chev = if open { CHEV_UP } else { CHEV_DOWN };
    let mut el = div().id("running-trigger").h(px(sk.trigger_h)).pl(px(sk.trigger_pl)).pr(px(sk.trigger_pr))
        .flex().flex_shrink_0().items_center().gap(px(8.)).rounded(px(sk.trigger_r)).bg(bg)
        .text_size(px(12.)).line_height(px(16.)).text_color(sk.word).cursor_pointer().whitespace_nowrap();
    if sk.clean { el = el.shadow(lift(true)); }
    el.hover(move |style| style.bg(hover))
        .on_click(cx.listener(|this, _, _, cx| { this.running.toggle(); cx.notify(); }))
        .child(summary(state, running, needs, paused, sk))
        .child(div().ml(px(-2.)).flex_shrink_0().child(glyph(&[chev], 12., icon)))
        .into_any_element()
}
fn summary(state: &RunningState, running: u8, needs: u8, paused: u8, sk: &Skin) -> AnyElement {
    let ease = ease_fn(sk.clean);
    let live = !state.still.get();
    if running > 0 || needs > 0 {
        let mut row = div().flex().items_center().gap(px(8.));
        if running > 0 { row = row.child(part(halo(sk.teal), Some(&state.run_n), "running", sk, ease, "run", live)); }
        if running > 0 && needs > 0 {
            row = row.child(div().flex_shrink_0().h(px(16.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.faint).child("·"));
        }
        if needs > 0 {
            let word = if needs == 1 { "needs you" } else { "need you" };
            row = row.child(part(dot(sk.amber), Some(&state.need_n), word, sk, ease, "need", live));
        }
        row.into_any_element()
    } else if paused > 0 {
        part(halo(sk.faint), Some(&state.pause_n), "paused", sk, ease, "pause", live)
    } else {
        part(halo(sk.faint), None, "No tasks running", sk, ease, "idle", live)
    }
}
fn part(mark: AnyElement, num: Option<&Num>, word: &'static str, sk: &Skin, ease: fn(f32) -> f32, slot: &'static str, live: bool) -> AnyElement {
    let mut row = div().flex().flex_shrink_0().items_center().gap(px(4.)).child(mark);
    if let Some(num) = num { row = row.child(num_slide(num, sk, ease, slot, live)); }
    row.child(div().flex_shrink_0().h(px(16.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.word).whitespace_nowrap().child(word))
        .into_any_element()
}
fn halo(color: Hsla) -> AnyElement {
    div().size(px(8.)).mr(px(2.)).flex_shrink_0().rounded_full()
        .shadow(vec![BoxShadow::new(px(0.), px(0.), color).spread_radius(px(1.5)).inset()]).into_any_element()
}
fn dot(color: Hsla) -> AnyElement {
    div().size(px(6.)).ml(px(1.)).mr(px(3.)).flex_shrink_0().rounded_full().bg(color).into_any_element()
}
fn num_slide(num: &Num, sk: &Skin, ease: fn(f32) -> f32, slot: &'static str, live: bool) -> AnyElement {
    let ty = Type { size: 12., h: 16., color: sk.ink, medium: true, nums: true, clip: false };
    slide(&num.cur.to_string(), &num.prev.to_string(), num.at, num.when, ease, ty, &format!("rn-{slot}"), live)
}
fn panel(state: &RunningState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let width = sk.panel_w;
    let easing = ease_fn(sk.clean);
    let ms = sk.pop_ms;
    let open_n = state.open_n;
    div().w(px(width)).flex().flex_shrink_0().flex_col().p(px(4.)).rounded(px(sk.panel_r))
        .bg(if sk.clean { sk.card } else { sk.tray }).shadow(pop_shadow(sk.clean))
        .child(head(TASKS.len(), sk)).child(body(state, sk, cx)).child(foot(sk, cx))
        .with_animation(format!("running-panel-{open_n}"), Animation::new(Duration::from_millis(ms)).with_easing(easing), move |el, t| {
            el.opacity(t.max(0.001)).w(px(width * (0.98 + 0.02 * t))).mt(px(-4. * (1. - t)))
        })
        .into_any_element()
}
fn head(count: usize, sk: &Skin) -> AnyElement {
    let label = if sk.clean { "BACKGROUND TASKS" } else { "Background tasks" };
    div().h(px(sk.head_h)).px(px(sk.head_px)).pb(px(sk.head_pb)).flex().items_center().gap(px(6.))
        .child(div().text_size(px(sk.label_size)).line_height(px(sk.label_lh)).font_weight(FontWeight::MEDIUM)
            .text_color(if sk.clean { sk.muted } else { sk.strong }).child(label))
        .child(div().text_size(px(sk.count_size)).line_height(px(16.))
            .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::NORMAL })
            .text_color(if sk.clean { sk.faint } else { sk.muted }).font_features(nums()).child(count.to_string()))
        .into_any_element()
}
fn body(state: &RunningState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let list = task_list(state, sk, cx);
    if sk.clean { list } else { div().p(px(4.)).rounded(px(12.)).bg(sk.card).shadow(lift(false)).child(list).into_any_element() }
}
fn task_list(state: &RunningState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut list = div().id("running-list").w_full().max_h(px(286.)).overflow_y_scroll().flex().flex_col();
    for index in 0..TASKS.len() { list = list.child(row(state, index, sk, cx)); }
    list.into_any_element()
}
fn row(state: &RunningState, index: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hover = sk.hover;
    div().w_full().h(px(52.)).rounded(px(sk.row_r)).flex().flex_none().items_center().hover(move |style| style.bg(hover))
        .child(main_cell(state, index, sk, cx)).child(act(state, index, sk, cx)).into_any_element()
}
fn main_cell(state: &RunningState, index: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let task = &TASKS[index];
    let item = &state.live[index];
    let total = task.steps.len() as u8;
    let shown = if item.state == RunState::Done { total } else { item.done.min(total) };
    let ease = ease_fn(sk.clean);
    let motion = !state.still.get();
    let ratio = if motion { sample_glide(state.pie[index], PIE_MS, ease) } else { state.pie[index].to };
    let color = if motion { tint_now(state.tint[index], sk) } else { tone_color(state.tint[index].to, sk) };
    let title_color = if item.state == RunState::Done { sk.text } else { sk.ink };
    let line = &state.lines[index];
    let step_ty = Type { size: 12., h: 16., color: sk.muted, medium: false, nums: false, clip: true };
    let pie_live = (state.pie[index].to - state.pie[index].from).abs() > 0.0001 && age_ms(state.pie[index].at) < PIE_MS;
    let tint_live = state.tint[index].from != state.tint[index].to && age_ms(state.tint[index].at) < TINT_MS;
    let mut cell = div().id(format!("running-row-{index}")).flex_1().min_w(px(0.)).h_full().pl(px(9.)).pr(px(6.))
        .flex().items_center().gap(px(10.)).cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| { this.running.open_at(index); cx.notify(); }))
        .child(mark_el(index, ratio, color, state.mark_n[index], motion && pie_live, motion && tint_live))
        .child(div().flex_1().min_w(px(0.)).flex().flex_col().overflow_hidden()
            .child(title_el(task.title, title_color))
            .child(slide(&line.cur, &line.prev, line.at, line.when, ease, step_ty, &format!("rn-step-{index}"), motion)));
    cell = if item.state == RunState::Needs { cell.child(badge(index, state.badge_n[index], sk)) } else { cell.child(fraction(shown, total, sk)) };
    cell.into_any_element()
}
fn title_el(title: &'static str, color: Hsla) -> AnyElement {
    div().w_full().h(px(20.)).overflow_hidden().whitespace_nowrap().text_ellipsis().text_size(px(13.)).line_height(px(20.))
        .font_weight(FontWeight::MEDIUM).text_color(color).child(title).into_any_element()
}
fn badge(index: usize, n: u16, sk: &Skin) -> AnyElement {
    let (h, font, pad, easing) = (sk.badge_h, sk.badge_font, sk.badge_px, ease_fn(sk.clean));
    div().h(px(h)).px(px(pad)).rounded(px(5.)).flex().flex_shrink_0().items_center().justify_center()
        .bg(sk.badge_wash).text_size(px(font)).line_height(px(h)).font_weight(FontWeight::MEDIUM)
        .text_color(sk.badge).text_center().whitespace_nowrap().child("Needs you")
        .with_animation(format!("running-badge-{index}-{n}"), Animation::new(Duration::from_millis(260)).with_easing(easing), move |el, t| {
            let s = 0.92 + 0.08 * t;
            el.opacity(t.max(0.001)).h(px(h * s)).px(px(pad * s)).text_size(px(font * s)).line_height(px(h * s))
        })
        .into_any_element()
}
fn fraction(shown: u8, total: u8, sk: &Skin) -> AnyElement {
    div().flex_shrink_0().h(px(16.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.muted)
        .font_features(nums()).whitespace_nowrap().child(format!("{shown}/{total}")).into_any_element()
}
fn act(state: &RunningState, index: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div().min_w(px(40.)).pr(px(6.)).flex().flex_shrink_0().items_center().justify_end()
        .child(action(state, index, sk, cx)).into_any_element()
}
fn action(state: &RunningState, index: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let live = &state.live[index];
    if live.state == RunState::Needs {
        open_button(index, state.badge_n[index], sk, cx)
    } else if live.state == RunState::Running || live.state == RunState::Paused {
        let paused = live.state == RunState::Paused;
        let (press, ink, mark) = (sk.press, sk.ink, sk.icon);
        let group = format!("running-toggle-{index}");
        let paths: &[&str] = if paused { &[PLAY] } else { &[PAUSE_LEFT, PAUSE_RIGHT] };
        div().id(group.clone()).group(group.clone()).size(px(28.)).rounded(px(sk.btn_r)).flex().items_center().justify_center()
            .flex_shrink_0().cursor_pointer().text_color(mark).hover(move |style| style.bg(press).text_color(ink))
            .on_click(cx.listener(move |this, _, _, cx| {
                if paused { this.running.resume_at(index); } else { this.running.pause_at(index); }
                cx.notify();
            }))
            .child(icon(paths, 14.).text_color(mark).group_hover(group, move |style| style.text_color(ink))).into_any_element()
    } else {
        div().size(px(28.)).rounded(px(sk.btn_r)).flex().items_center().justify_center().flex_shrink_0()
            .child(glyph(&[CHECK], 14., sk.blue)).into_any_element()
    }
}
fn open_button(index: usize, n: u16, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hover = sk.open_hover;
    let easing = ease_fn(sk.clean);
    let (h, font, pad, lh) = (28., 12., sk.open_px, 16.);
    let mut btn = div().id(format!("running-open-{index}")).h(px(h)).px(px(pad)).rounded(px(sk.btn_r))
        .flex().items_center().justify_center().flex_shrink_0().cursor_pointer().bg(sk.open_bg)
        .text_size(px(font)).line_height(px(lh)).font_weight(FontWeight::MEDIUM).text_color(sk.ink).text_center().whitespace_nowrap();
    if sk.clean { btn = btn.shadow(lift(true)); }
    btn.hover(move |style| style.bg(hover))
        .on_click(cx.listener(move |this, _, _, cx| { this.running.open_at(index); cx.notify(); }))
        .child("Open")
        .with_animation(format!("running-open-pop-{index}-{n}"), Animation::new(Duration::from_millis(260)).with_easing(easing), move |el, t| {
            let s = 0.92 + 0.08 * t;
            el.opacity(t.max(0.001)).h(px(h * s)).px(px(pad * s)).text_size(px(font * s)).line_height(px(lh * s))
        })
        .into_any_element()
}
fn foot(sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = sk.clean;
    let icon = sk.icon;
    let hover_bg = if clean { sk.hover } else { sk.tray_hover };
    let ink = sk.ink;
    let btn = div().id("running-all").group("running-all").w_full().h(px(32.)).pl(px(sk.foot_pl)).pr(px(sk.foot_pr)).flex().items_center().gap(px(8.))
        .rounded(px(sk.foot_r)).cursor_pointer().text_size(px(13.)).line_height(px(20.)).text_color(if clean { sk.ink } else { sk.text })
        .hover(move |style| { let style = style.bg(hover_bg); if clean { style } else { style.text_color(ink) } })
        .on_click(cx.listener(|this, _, _, cx| { this.running.stop(); cx.notify(); }))
        .child(glyph(&[CLIP_TOP, CLIP_LINES, CLIP_PAGE, CLIP_CHECK], 14., icon))
        .child(div().flex_1().line_height(px(20.))
            .font_weight(if clean { FontWeight::NORMAL } else { FontWeight::MEDIUM }).child("Open Tasks"))
        .child(div().group_hover("running-all", |el| el.ml(px(2.))).child(glyph(&[CHEV_RIGHT], 12., icon)));
    let mut wrap = div().w_full();
    wrap = if clean {
        wrap.mt(px(4.)).ml(px(-4.)).mr(px(-4.)).mb(px(-4.)).p(px(4.)).border_t(px(0.5)).border_color(sk.line)
    } else {
        wrap.pt(px(4.))
    };
    wrap.child(btn).into_any_element()
}

#[derive(Clone, Copy)]
struct Type { size: f32, h: f32, color: Hsla, medium: bool, nums: bool, clip: bool }
fn typed(text: &str, ty: Type, opacity: f32) -> Div {
    let mut el = div().h(px(ty.h)).text_size(px(ty.size)).line_height(px(ty.h)).text_color(ty.color).whitespace_nowrap().opacity(opacity.max(0.001));
    if ty.medium { el = el.font_weight(FontWeight::MEDIUM); }
    if ty.nums { el = el.font_features(nums()); }
    if ty.clip { el = el.w_full().min_w(px(0.)).overflow_hidden().text_ellipsis(); }
    el.child(text.to_string())
}
fn slide(cur: &str, prev: &str, at: u32, when: Instant, ease: fn(f32) -> f32, ty: Type, id: &str, live: bool) -> AnyElement {
    let age = age_ms(when);
    if !live || prev == cur || age >= SWAP_HOLD { return typed(cur, ty, 1.).into_any_element(); }
    let t = ease((age / SWAP_MS).min(1.));
    let y = ty.h * 0.6;
    let mut row = div().relative().h(px(ty.h)).flex().items_center().overflow_hidden();
    if ty.clip { row = row.w_full().min_w(px(0.)); } else { row = row.flex_shrink_0(); }
    let ghost = Type { color: hue(0x00000000), ..ty };
    let mut out = typed(prev, ty, (1. - t).max(0.001)).absolute().left(px(0.)).top(px(-y * t));
    let mut incoming = typed(cur, ty, t.max(0.001)).absolute().left(px(0.)).top(px(y * (1. - t)));
    if ty.clip { out = out.right(px(0.)); incoming = incoming.right(px(0.)); }
    row.child(typed(cur, ghost, 1.)).child(out).child(incoming)
        .with_animation(format!("{id}-swap-{at}"), Animation::new(Duration::from_millis(SWAP_HOLD as u64)), |el, _| el)
        .into_any_element()
}
fn mark_el(index: usize, ratio: f32, color: Hsla, n: u16, pie_live: bool, tint_live: bool) -> AnyElement {
    let drawn = ring(ratio, color);
    if !pie_live && !tint_live { return drawn; }
    let ms = if pie_live { 700 } else { 400 };
    div().flex_shrink_0().child(drawn)
        .with_animation(format!("rn-mark-{index}-{n}"), Animation::new(Duration::from_millis(ms)), |el, _| el)
        .into_any_element()
}
fn ring(ratio: f32, color: Hsla) -> AnyElement {
    let ratio = ratio.clamp(0., 1.);
    canvas(|_, _, _| {}, move |bounds, _, window, _| {
        let s = f32::from(bounds.size.width) / 14.;
        let c = point(bounds.origin.x + px(7. * s), bounds.origin.y + px(7. * s));
        let mut edge = PathBuilder::stroke(px(1.5 * s));
        arc_span(&mut edge, c, 6. * s, 0., TAU, true);
        edge.close();
        paint(edge, color, window);
        if ratio >= 0.999 {
            disc(window, c, 4. * s, color);
        } else if ratio > 0.001 {
            let mut pie = PathBuilder::fill();
            pie.move_to(c);
            arc_span(&mut pie, c, 4. * s, -FRAC_PI_2, -FRAC_PI_2 + TAU * ratio, false);
            pie.close();
            paint(pie, color, window);
        }
    }).size(px(14.)).flex_shrink_0().into_any_element()
}
fn arc_span(path: &mut PathBuilder, c: Point<Pixels>, r: f32, a0: f32, a1: f32, jump: bool) {
    let sweep = a1 - a0;
    if r <= 0. || sweep.abs() < 0.01 { return; }
    let steps = ((sweep.abs() / FRAC_PI_2).ceil() as i32).clamp(1, 8);
    let da = sweep / steps as f32;
    let start = point(c.x + px(r * a0.cos()), c.y + px(r * a0.sin()));
    if jump { path.move_to(start); } else { path.line_to(start); }
    let mut a = a0;
    for _ in 0..steps {
        let a2 = a + da;
        path.arc_to(point(px(r), px(r)), px(0.), da.abs() > FRAC_PI_2, da > 0., point(c.x + px(r * a2.cos()), c.y + px(r * a2.sin())));
        a = a2;
    }
}
fn disc(window: &mut Window, c: Point<Pixels>, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    arc_span(&mut path, c, r, 0., TAU, true);
    path.close();
    paint(path, color, window);
}
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() { window.paint_path(path, color); }
}
fn glyph(paths: &[&str], size: f32, color: Hsla) -> AnyElement {
    icon(paths, size).text_color(color).into_any_element()
}
fn icon(paths: &[&str], size: f32) -> Svg {
    let mut body = String::new();
    for path in paths { body.push_str(&format!(r#"<path d="{path}"/>"#)); }
    let data = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"##);
    svg().data(data.as_bytes()).size(px(size)).flex_shrink_0()
}
fn brand_mark() -> AnyElement {
    const DATA: &str = concat!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 107 107" fill="#000"><path d=""##,
        r##"M106.447 67.3367C106.447 69.7104 104.523 71.6348 102.149 71.6348H75.928C73.5542 71.6348 71.6299 73.5591 71.6299 75.9329V102.16C71.6299 104.534 69.7056 106.458 67.3318 106.458H35.8198C35.8185 106.458 35.8174 106.459 35.8174 106.46C35.8174 106.462 35.8163 106.463 35.8149 106.463H4.29811C1.92433 106.463 0 104.539 0 102.165V39.1262C0 36.7525 1.92433 34.8281 4.29811 34.8281H30.5193C32.8931 34.8281 34.8174 32.9038 34.8174 30.53V4.29812C34.8174 1.92433 36.7417 0 39.1155 0H102.149C104.523 0 106.447 1.92433 106.447 4.29811V67.3367ZM35.8174 66.3425C35.8174 68.7163 37.7417 70.6406 40.1155 70.6406H66.3318C68.7056 70.6406 70.6299 68.7163 70.6299 66.3425V40.1155C70.6299 37.7417 68.7056 35.8174 66.3318 35.8174H40.1155C37.7417 35.8174 35.8174 37.7417 35.8174 40.1155V66.3425Z"##,
        r##""/></svg>"##
    );
    svg().data(DATA.as_bytes()).size(px(8.5)).flex_shrink_0().text_color(hue(0xffffffff)).into_any_element()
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
    fn fire(state: &mut RunningState) { for _ in 0..usize::from(INTERVAL) { state.tick(); } }

    #[test]
    fn opening_snapshot_matches_the_demo() {
        let state = RunningState::new();
        assert!(state.auto && state.open);
        assert_eq!(state.live[0], Live { done: 2, state: RunState::Running, step: "Embedding chunks" });
        assert_eq!(state.live[1], Live { done: 1, state: RunState::Needs, step: "Approve a $240 refund to Acme" });
        assert_eq!(state.live[2], Live { done: 1, state: RunState::Running, step: "Drafting the summary" });
        assert_eq!(state.live[3], Live { done: 1, state: RunState::Paused, step: "Running 212 tests" });
        assert_eq!(state.live[4], Live { done: 0, state: RunState::Running, step: "Loading 420 leads" });
        assert_eq!(state.lines[3].cur, "Paused · Running 212 tests");
        assert_eq!(counts(&state.live), (3, 1, 1));
    }

    #[test]
    fn counter_steps_then_restores_on_the_fourteenth() {
        let mut state = RunningState::new();
        let start = state.live;
        for _ in 0..37 { state.tick(); }
        assert_eq!(state.cursor, 0);
        state.tick();
        assert_eq!(state.cursor, 1);
        assert_eq!((state.live[2].done, state.live[2].step), (2, "Building 4 charts"));
        assert_eq!(state.lines[2].prev, "Drafting the summary");
        assert_eq!(state.live[0], start[0]);
        for _ in 0..6 { fire(&mut state); }
        assert_eq!(state.cursor, 7);
        assert_eq!(state.live[0].state, RunState::Done);
        assert_eq!((state.live[4].done, state.live[4].state, state.live[4].step), (3, RunState::Needs, "Which CRM field gets the score?"));
        assert_eq!(counts(&state.live), (1, 2, 1));
        for _ in 0..7 { fire(&mut state); }
        assert_eq!((state.cursor, state.ticks), (14, 0));
        assert!(state.auto);
        assert_eq!(state.live, start);
        fire(&mut state);
        assert_eq!(state.cursor, 15);
        assert_eq!((state.live[0].done, state.live[0].step), (3, "Writing the index"));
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
        assert_eq!((live[4].done, live[4].state, live[4].step), (3, RunState::Needs, "Which CRM field gets the score?"));
    }

    #[test]
    fn clicks_hold_the_clock() {
        let mut state = RunningState::new();
        state.pause_at(0);
        assert!(!state.auto);
        assert_eq!(state.live[0].state, RunState::Paused);
        assert_eq!(state.live[0].step, "Embedding chunks");
        assert_eq!(state.lines[0].cur, "Paused · Embedding chunks");
        fire(&mut state);
        assert_eq!(state.cursor, 0);
        let mut state = RunningState::new();
        state.resume_at(3);
        assert!(!state.auto);
        assert_eq!((state.live[3].state, state.live[3].step), (RunState::Running, "Running 212 tests"));
        let mut state = RunningState::new();
        state.open_at(1);
        assert_eq!((state.live[1].state, state.live[1].step), (RunState::Running, "Checking the order"));
        let mut state = RunningState::new();
        state.toggle();
        assert!(!state.open && !state.auto);
        state.stop();
        assert!(!state.auto);
    }
}
