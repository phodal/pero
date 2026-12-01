//! Agent Tree — orchestrator, sub-agents, rolled-up cost, and fold.
//!
//! The gallery calls `tick` every 50ms. One demo second is eight agent-seconds.
//! The picture holds from 16s to 18.5s, then the loop starts again. A click
//! stops the clock. Clean and Default follow the two affectUI stylesheets.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_tree_chrome::{bar, node_el, popover};
use super::agent_tree_draw::*;
use super::gallery::Gallery;
use super::lanes::Look;

const TREE: f32 = 760.;
const HOLD: f32 = 16.;
const LOOP_STEPS: u32 = 370;
const SCALE: f32 = 8.;
pub(super) const RISE: f32 = 0.36;
const DRAW: f32 = 0.42;
pub(super) const LEAVE: f32 = 0.28;
const GLIDE: f32 = 0.42;

const LEAD_TOOLS: [Tool; 3] = [Tool::Slack, Tool::Notion, Tool::Git];
const RESEARCH_TOOLS: [Tool; 2] = [Tool::Notion, Tool::Slack];
const SCRAPE_TOOLS: [Tool; 1] = [Tool::Notion];
const REVIEW_TOOLS: [Tool; 2] = [Tool::Hub, Tool::Notion];
const COPY_TOOLS: [Tool; 2] = [Tool::Notion, Tool::Figma];
const BUILD_TOOLS: [Tool; 3] = [Tool::Git, Tool::Stripe, Tool::Figma];
const TEST_TOOLS: [Tool; 1] = [Tool::Git];
const RETRY_TOOLS: [Tool; 2] = [Tool::Git, Tool::Stripe];

pub(super) struct Node {
    pub(super) name: &'static str,
    pub(super) model: &'static str,
    pub(super) task: &'static str,
    pub(super) parent: u8,
    pub(super) at: f32,
    pub(super) end: f32,
    pub(super) outcome: Phase,
    pub(super) rate: f32,
    pub(super) wait: Option<(f32, f32)>,
    pub(super) ask: &'static str,
    pub(super) error: &'static str,
    pub(super) logo: Logo,
    pub(super) tools: &'static [Tool],
}

pub(super) const NODES: [Node; 8] = [
    Node {
        name: "Orchestrator",
        model: "Opus 5.5",
        task: "Launch the new pricing page by Friday",
        parent: 255,
        at: 0.,
        end: 12.6,
        outcome: Phase::Done,
        rate: 0.011,
        wait: None,
        ask: "",
        error: "",
        logo: Logo::Claude,
        tools: &LEAD_TOOLS,
    },
    Node {
        name: "Researcher",
        model: "Sonnet 5.5",
        task: "Compare the pricing of five competitors",
        parent: 0,
        at: 0.8,
        end: 6.4,
        outcome: Phase::Done,
        rate: 0.004,
        wait: None,
        ask: "",
        error: "",
        logo: Logo::Claude,
        tools: &RESEARCH_TOOLS,
    },
    Node {
        name: "Scraper",
        model: "Gemini 3.8 Flash",
        task: "Read the pricing pages of Linear, Notion and three more",
        parent: 1,
        at: 1.8,
        end: 4.6,
        outcome: Phase::Done,
        rate: 0.0012,
        wait: None,
        ask: "",
        error: "",
        logo: Logo::Gemini,
        tools: &SCRAPE_TOOLS,
    },
    Node {
        name: "Analyst",
        model: "Sonnet 5.5",
        task: "Summarize 120 G2 reviews that mention price",
        parent: 1,
        at: 2.6,
        end: 6.,
        outcome: Phase::Done,
        rate: 0.003,
        wait: None,
        ask: "",
        error: "",
        logo: Logo::Claude,
        tools: &REVIEW_TOOLS,
    },
    Node {
        name: "Writer",
        model: "Sonnet 5.5",
        task: "Write the copy for the three plans",
        parent: 0,
        at: 1.4,
        end: 10.,
        outcome: Phase::Done,
        rate: 0.0035,
        wait: Some((5.6, 7.4)),
        ask: "Formal or friendly for the plan names? Both drafts are in Notion.",
        error: "",
        logo: Logo::Claude,
        tools: &COPY_TOOLS,
    },
    Node {
        name: "Coder",
        model: "GPT-6 Sol",
        task: "Build the page and wire up checkout",
        parent: 0,
        at: 2.,
        end: 12.,
        outcome: Phase::Done,
        rate: 0.006,
        wait: None,
        ask: "",
        error: "",
        logo: Logo::OpenAi,
        tools: &BUILD_TOOLS,
    },
    Node {
        name: "Tester",
        model: "GPT-6 Mini",
        task: "Write and run the checkout tests",
        parent: 5,
        at: 3.6,
        end: 7.,
        outcome: Phase::Failed,
        rate: 0.0016,
        wait: None,
        ask: "",
        error: "2 of 14 checkout tests fail \u{2013} coupon codes aren't applied",
        logo: Logo::OpenAi,
        tools: &TEST_TOOLS,
    },
    Node {
        name: "Tester",
        model: "GPT-6 Mini",
        task: "Fix the coupon test and run all again",
        parent: 5,
        at: 7.6,
        end: 10.8,
        outcome: Phase::Done,
        rate: 0.0016,
        wait: None,
        ask: "",
        error: "",
        logo: Logo::OpenAi,
        tools: &RETRY_TOOLS,
    },
];

fn child_ids(i: usize) -> &'static [usize] {
    match i {
        0 => &[1, 4, 5],
        1 => &[2, 3],
        5 => &[6, 7],
        _ => &[],
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Running,
    Waiting,
    Done,
    Failed,
    Stopped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Needs,
    Failed,
}

#[derive(Clone, Copy)]
pub(super) struct Leave {
    pub(super) start: Instant,
    pub(super) delay: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Slot {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
}

struct Slide {
    seen: Cell<bool>,
    from_x: Cell<f32>,
    from_y: Cell<f32>,
    to_x: Cell<f32>,
    to_y: Cell<f32>,
    start: Cell<Instant>,
}

impl Slide {
    fn fresh() -> Self {
        Self {
            seen: Cell::new(false),
            from_x: Cell::new(0.),
            from_y: Cell::new(0.),
            to_x: Cell::new(0.),
            to_y: Cell::new(0.),
            start: Cell::new(Instant::now()),
        }
    }
}

pub(super) struct AgentTreeState {
    pub(super) auto: bool,
    steps: u32,
    pub(super) clock: f32,
    pub(super) user_fold: bool,
    pub(super) folded: [bool; 8],
    pub(super) resolved: [bool; 8],
    pub(super) open: Option<Kind>,
    pub(super) open_wave: u16,
    was: [bool; 8],
    enter: [Option<Instant>; 8],
    pub(super) enter_delay: [f32; 8],
    pub(super) enter_wave: [u16; 8],
    pub(super) leave: [Option<Leave>; 8],
    pub(super) leave_wave: [u16; 8],
    slide: [Slide; 8],
}

impl AgentTreeState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            steps: 0,
            clock: 0.,
            user_fold: false,
            folded: [false; 8],
            resolved: [false; 8],
            open: None,
            open_wave: 0,
            was: [false; 8],
            enter: [None; 8],
            enter_delay: [0.; 8],
            enter_wave: [0; 8],
            leave: [None; 8],
            leave_wave: [0; 8],
            slide: std::array::from_fn(|_| Slide::fresh()),
        };
        state.sync();
        state
    }

    pub(super) fn tick(&mut self) {
        if self.auto {
            self.steps += 1;
            if self.steps >= LOOP_STEPS {
                self.steps = 0;
                self.resolved = [false; 8];
                self.open = None;
            }
            self.clock = self.steps as f32 * 0.05;
            if !self.user_fold {
                self.folded[1] = (180..320).contains(&self.steps);
            }
        }
        self.sync();
    }

    pub(super) fn sync(&mut self) {
        for i in 0..8 {
            if let Some(leave) = self.leave[i] {
                if leave.start.elapsed().as_secs_f32() >= leave.delay + LEAVE + 0.03 {
                    self.leave[i] = None;
                    self.enter[i] = None;
                }
            }
        }
        let alive = std::array::from_fn(|i| self.is_alive(i));
        let mut removed = Vec::new();
        gather_removed(0, &self.was, &alive, &mut removed);
        removed.reverse();
        for (n, i) in removed.into_iter().enumerate() {
            if self.leave[i].is_none() {
                self.leave[i] = Some(Leave {
                    start: Instant::now(),
                    delay: n as f32 * 0.06,
                });
                self.leave_wave[i] = self.leave_wave[i].wrapping_add(1);
                self.enter[i] = None;
            }
        }
        for i in 0..8 {
            if alive[i] && self.leave[i].is_some() {
                self.leave[i] = None;
            }
        }
        let mut fresh = Vec::new();
        walk_fresh(0, &alive, self, &mut fresh);
        let mut n = 0u32;
        for i in fresh {
            let delay = if i == 0 { 0. } else { 0.16 + n as f32 * 0.06 };
            if i != 0 {
                n += 1;
            }
            self.enter_delay[i] = delay;
            self.enter[i] = Some(Instant::now());
            self.enter_wave[i] = self.enter_wave[i].wrapping_add(1);
        }
        for i in 0..8 {
            if !(alive[i] || self.leave[i].is_some()) {
                self.slide[i].seen.set(false);
            }
        }
        self.was = alive;
    }

    fn is_alive(&self, i: usize) -> bool {
        if sample(self.clock) + 0.002 < NODES[i].at {
            return false;
        }
        let mut parent = NODES[i].parent;
        while parent != 255 {
            if self.folded[parent as usize] {
                return false;
            }
            parent = NODES[parent as usize].parent;
        }
        true
    }

    fn visible(&self, i: usize) -> bool {
        self.is_alive(i) || self.leave[i].is_some()
    }

    pub(super) fn face_now(&self, i: usize) -> f32 {
        let now = sample(self.clock);
        if self.leave[i].is_some() && now + 0.002 < NODES[i].at {
            HOLD
        } else {
            now
        }
    }

    pub(super) fn rise_u(&self, i: usize) -> f32 {
        let Some(start) = self.enter[i] else {
            return 1.;
        };
        ((start.elapsed().as_secs_f32() - self.enter_delay[i]) / RISE).clamp(0., 1.)
    }

    fn leave_u(&self, i: usize) -> f32 {
        let Some(leave) = self.leave[i] else {
            return 1.;
        };
        ((leave.start.elapsed().as_secs_f32() - leave.delay) / LEAVE).clamp(0., 1.)
    }

    fn displayed(&self, i: usize, x: f32, y: f32) -> (f32, f32) {
        let slide = &self.slide[i];
        if !slide.seen.get() {
            slide.seen.set(true);
            slide.from_x.set(x);
            slide.from_y.set(y);
            slide.to_x.set(x);
            slide.to_y.set(y);
            slide.start.set(Instant::now());
            return (x, y);
        }
        let (cx, cy) = glide_at(slide);
        if (slide.to_x.get() - x).abs() > 0.5 || (slide.to_y.get() - y).abs() > 0.5 {
            slide.from_x.set(cx);
            slide.from_y.set(cy);
            slide.to_x.set(x);
            slide.to_y.set(y);
            slide.start.set(Instant::now());
            return (cx, cy);
        }
        (cx, cy)
    }

    fn sliding(&self, i: usize) -> bool {
        let slide = &self.slide[i];
        if !slide.seen.get() {
            return false;
        }
        let dx = (slide.to_x.get() - slide.from_x.get()).abs();
        let dy = (slide.to_y.get() - slide.from_y.get()).abs();
        (dx > 0.5 || dy > 0.5) && slide.start.get().elapsed().as_secs_f32() < GLIDE
    }
}

fn glide_at(slide: &Slide) -> (f32, f32) {
    let t = (slide.start.get().elapsed().as_secs_f32() / GLIDE).clamp(0., 1.);
    let e = ease_glide(t);
    let x = slide.from_x.get() + (slide.to_x.get() - slide.from_x.get()) * e;
    let y = slide.from_y.get() + (slide.to_y.get() - slide.from_y.get()) * e;
    (x, y)
}

pub(super) fn sample(clock: f32) -> f32 {
    clock.min(HOLD)
}

pub(super) fn born(i: usize, now: f32) -> bool {
    now + 0.002 >= NODES[i].at
}

fn gather_removed(parent: usize, was: &[bool; 8], alive: &[bool; 8], out: &mut Vec<usize>) {
    for &child in child_ids(parent) {
        if !was[child] {
            continue;
        }
        if alive[child] {
            gather_removed(child, was, alive, out);
        } else {
            preorder(child, was, out);
        }
    }
}

fn preorder(i: usize, was: &[bool; 8], out: &mut Vec<usize>) {
    if !was[i] {
        return;
    }
    out.push(i);
    for &child in child_ids(i) {
        preorder(child, was, out);
    }
}

fn walk_fresh(i: usize, alive: &[bool; 8], state: &AgentTreeState, out: &mut Vec<usize>) {
    if alive[i] && state.enter[i].is_none() && state.leave[i].is_none() {
        out.push(i);
    }
    for &child in child_ids(i) {
        walk_fresh(child, alive, state, out);
    }
}

pub(super) fn phase_of(i: usize, now: f32, resolved: &[bool; 8]) -> Phase {
    let node = &NODES[i];
    let mut phase = if now + 0.002 >= node.end {
        node.outcome
    } else if let Some((start, end)) = node.wait {
        if now + 0.002 >= start && now < end {
            Phase::Waiting
        } else {
            Phase::Running
        }
    } else {
        Phase::Running
    };
    if phase == Phase::Waiting && resolved[i] {
        phase = Phase::Running;
    }
    if phase == Phase::Failed && resolved[i] {
        phase = Phase::Stopped;
    }
    phase
}

fn active(i: usize, now: f32) -> f32 {
    let node = &NODES[i];
    if now < node.at {
        return 0.;
    }
    let span = now.min(node.end) - node.at;
    let pause = node
        .wait
        .map(|(a, b)| (now.min(b) - a).max(0.))
        .unwrap_or(0.);
    (span - pause).max(0.)
}

pub(super) fn cost_of(i: usize, now: f32) -> f32 {
    if !born(i, now) {
        return 0.;
    }
    let mut sum = active(i, now) * NODES[i].rate * SCALE;
    for &child in child_ids(i) {
        if born(child, now) {
            sum += cost_of(child, now);
        }
    }
    sum
}

pub(super) fn elapsed(i: usize, now: f32, phase: Phase) -> f32 {
    let node = &NODES[i];
    let end = if matches!(phase, Phase::Running | Phase::Waiting) {
        now
    } else {
        node.end
    };
    (end - node.at).max(0.) * SCALE
}

pub(super) fn money(value: f32) -> String {
    if value > 0. && value < 0.005 {
        return "<$0.01".into();
    }
    if value < 10. {
        format!("${value:.2}")
    } else {
        format!("${:.0}", value.round())
    }
}

pub(super) fn dur(secs: f32) -> String {
    let t = secs.max(0.).round() as i32;
    if t < 60 {
        return format!("{t}s");
    }
    let minutes = t / 60;
    if minutes < 60 {
        return format!("{minutes}m {:02}s", t % 60);
    }
    let hours = minutes / 60;
    if hours < 24 {
        format!("{hours}h {:02}m", minutes % 60)
    } else {
        format!("{}d {}h", hours / 24, hours % 24)
    }
}

pub(super) fn label(phase: Phase) -> &'static str {
    match phase {
        Phase::Running => "Running",
        Phase::Waiting => "Needs you",
        Phase::Done => "Done",
        Phase::Failed => "Failed",
        Phase::Stopped => "Stopped",
    }
}

pub(super) fn stamp_of(phase: Phase) -> Stamp {
    match phase {
        Phase::Running => Stamp::Run,
        Phase::Waiting => Stamp::Wait,
        Phase::Done => Stamp::Done,
        Phase::Failed => Stamp::Fail,
        Phase::Stopped => Stamp::Stop,
    }
}

pub(super) fn direct_n(i: usize, now: f32) -> usize {
    child_ids(i)
        .iter()
        .filter(|child| born(**child, now))
        .count()
}

pub(super) fn desc_n(i: usize, now: f32) -> usize {
    child_ids(i)
        .iter()
        .filter(|child| born(**child, now))
        .map(|child| 1 + desc_n(*child, now))
        .sum()
}

pub(super) fn running_under(i: usize, now: f32, resolved: &[bool; 8]) -> bool {
    if !born(i, now) {
        return false;
    }
    if phase_of(i, now, resolved) == Phase::Running {
        return true;
    }
    child_ids(i)
        .iter()
        .any(|child| running_under(*child, now, resolved))
}

fn layout(vis: &[bool; 8], card: f32, indent: f32, h: f32) -> ([Option<Slot>; 8], f32) {
    let mut slots: [Option<Slot>; 8] = [None; 8];
    if !vis[0] {
        return (slots, h);
    }
    let kids = shown_kids(0, vis);
    let margin = if kids.is_empty() { 0. } else { indent };
    slots[0] = Some(Slot {
        x: (TREE - card - margin) / 2.,
        y: 0.,
        w: card,
        h,
    });
    if !kids.is_empty() {
        let widths: Vec<f32> = kids.iter().map(|k| hang_w(*k, vis, card, indent)).collect();
        let total = widths.iter().sum::<f32>() + 8. * (kids.len() - 1) as f32;
        let mut x = (TREE - total) / 2.;
        let y = h + 40.;
        for (k, w) in kids.iter().zip(widths) {
            place(*k, x, y, vis, card, indent, h, &mut slots);
            x += w + 8.;
        }
    }
    let bottom = slots
        .iter()
        .flatten()
        .map(|slot| slot.y + slot.h)
        .fold(h, f32::max);
    (slots, bottom)
}

fn shown_kids(i: usize, vis: &[bool; 8]) -> Vec<usize> {
    child_ids(i).iter().copied().filter(|k| vis[*k]).collect()
}

fn depth_of(i: usize, vis: &[bool; 8]) -> i32 {
    shown_kids(i, vis)
        .iter()
        .map(|k| depth_of(*k, vis) + 1)
        .max()
        .unwrap_or(0)
}

fn hang_w(i: usize, vis: &[bool; 8], card: f32, indent: f32) -> f32 {
    card + indent * depth_of(i, vis).max(1) as f32
}

fn place(
    i: usize,
    x: f32,
    y: f32,
    vis: &[bool; 8],
    card: f32,
    indent: f32,
    h: f32,
    slots: &mut [Option<Slot>; 8],
) {
    slots[i] = Some(Slot { x, y, w: card, h });
    let mut cy = y + h + 12.;
    for (n, k) in shown_kids(i, vis).into_iter().enumerate() {
        if n > 0 {
            cy += 12.;
        }
        place(k, x + indent, cy, vis, card, indent, h, slots);
        cy += hang_span(k, vis, h);
    }
}

fn hang_span(i: usize, vis: &[bool; 8], h: f32) -> f32 {
    let kids = shown_kids(i, vis);
    if kids.is_empty() {
        return h;
    }
    let mut span = h + 12.;
    for (n, k) in kids.iter().enumerate() {
        if n > 0 {
            span += 12.;
        }
        span += hang_span(*k, vis, h);
    }
    span
}

pub(super) fn pose(state: &AgentTreeState, i: usize, slot: Slot, clean: bool) -> Slot {
    if let Some(leave) = state.leave[i] {
        let u = ((leave.start.elapsed().as_secs_f32() - leave.delay) / LEAVE).clamp(0., 1.);
        let e = ease_ui(clean, u);
        return scale_about(slot, 1. - 0.03 * e, 4. * e);
    }
    let u = state.rise_u(i);
    if u >= 1. {
        return slot;
    }
    let e = ease_ui(clean, u);
    scale_about(slot, 0.98 + 0.02 * e, (1. - e) * 6.)
}

fn scale_about(slot: Slot, sc: f32, dy: f32) -> Slot {
    let w = slot.w * sc;
    let h = slot.h * sc;
    Slot {
        x: slot.x + (slot.w - w) / 2.,
        y: slot.y + dy + (slot.h - h) / 2.,
        w,
        h,
    }
}

pub(super) fn node_opacity(state: &AgentTreeState, i: usize, clean: bool) -> f32 {
    let now = state.face_now(i);
    let base = if phase_of(i, now, &state.resolved) == Phase::Stopped {
        0.6
    } else {
        1.
    };
    if let Some(leave) = state.leave[i] {
        let u = ((leave.start.elapsed().as_secs_f32() - leave.delay) / LEAVE).clamp(0., 1.);
        return (1. - ease_ui(clean, u)) * base;
    }
    let u = state.rise_u(i);
    if u >= 1. {
        base
    } else {
        ease_ui(clean, u) * base
    }
}

fn link_reveal(state: &AgentTreeState, i: usize, clean: bool) -> f32 {
    if let Some(leave) = state.leave[i] {
        let u = ((leave.start.elapsed().as_secs_f32() - leave.delay) / LEAVE).clamp(0., 1.);
        return 1. - ease_ui(clean, u);
    }
    let Some(start) = state.enter[i] else {
        return 1.;
    };
    let delay = (state.enter_delay[i] - 0.16).max(0.);
    let u = ((start.elapsed().as_secs_f32() - delay) / DRAW).clamp(0., 1.);
    ease_ui(clean, u)
}

fn dot_alpha(state: &AgentTreeState, i: usize, clean: bool) -> f32 {
    let Some(leave) = state.leave[i] else {
        return 1.;
    };
    let u = ((leave.start.elapsed().as_secs_f32() - leave.delay) / LEAVE).clamp(0., 1.);
    1. - ease_ui(clean, u)
}

fn connect(
    shown: &[Option<Slot>; 8],
    state: &AgentTreeState,
    skin: &Skin,
) -> (Vec<Wire>, Vec<Dot>) {
    let mut wires = Vec::new();
    let mut dots = Vec::new();
    let level_y = skin.node_h + 40.;
    let mut stem_reveal = 0_f32;
    let mut stem_loud = false;
    let mut stem_any = false;
    let mut stem_segs = Vec::new();
    for i in 0..8 {
        let Some(parent) = shown[i] else { continue };
        let parent_v = pose(state, i, parent, skin.clean);
        for &child in child_ids(i) {
            let Some(raw) = shown[child] else { continue };
            let child_v = pose(state, child, raw, skin.clean);
            let reveal = link_reveal(state, child, skin.clean);
            let muted = phase_of(child, state.face_now(child), &state.resolved) == Phase::Stopped;
            let color = if muted { skin.link_dim } else { skin.link };
            let (segs, dx, dy) = if i == 0 {
                wide(parent_v, child_v, level_y, muted)
            } else {
                elbow(parent_v, child_v)
            };
            wires.push(Wire {
                segs,
                color,
                width: skin.link_w,
                reveal,
            });
            push_dot(
                &mut dots,
                dx,
                dy,
                color,
                dot_alpha(state, child, skin.clean),
                !muted,
            );
            if i == 0 {
                if !stem_any {
                    stem_segs = stem_path(parent_v, level_y);
                }
                stem_any = true;
                stem_reveal = stem_reveal.max(reveal);
                stem_loud |= !muted;
            }
        }
    }
    if stem_any {
        let color = if stem_loud { skin.link } else { skin.link_dim };
        wires.push(Wire {
            segs: stem_segs,
            color,
            width: skin.link_w,
            reveal: stem_reveal,
        });
    }
    (wires, dots)
}

fn wide(parent: Slot, child: Slot, level_y: f32, muted: bool) -> (Vec<Seg>, f32, f32) {
    let px = parent.x + parent.w / 2.;
    let py = parent.y + parent.h;
    let cx = child.x + child.w / 2.;
    let top = child.y;
    let mid = (py + (level_y - py) / 2.).round();
    let h = cx - px;
    let mut segs = Vec::new();
    if h.abs() < 12. {
        if muted {
            segs.push(Seg::M(px, mid));
            segs.push(Seg::L(px, top));
        } else {
            segs.push(Seg::M(px, py));
            segs.push(Seg::L(px, top));
        }
        return (segs, px, py);
    }
    let g = 0_f32.max(8_f32.min(h.abs() / 2.).min((top - mid) / 2.));
    let sign = if h >= 0. { 1. } else { -1. };
    let v = 0_f32.max(8_f32.min((h.abs() / 2. - g).max(0.)).min((mid - py) / 2.));
    if muted {
        segs.push(Seg::M(px + sign * v, mid));
    } else {
        segs.push(Seg::M(px, py));
        segs.push(Seg::L(px, mid - v));
        segs.push(Seg::Q(px, mid, px + sign * v, mid));
    }
    segs.push(Seg::L(cx - sign * g, mid));
    segs.push(Seg::Q(cx, mid, cx, mid + g));
    segs.push(Seg::L(cx, top));
    (segs, px, py)
}

fn stem_path(parent: Slot, level_y: f32) -> Vec<Seg> {
    let px = parent.x + parent.w / 2.;
    let py = parent.y + parent.h;
    let mid = (py + (level_y - py) / 2.).round();
    vec![Seg::M(px, py), Seg::L(px, mid)]
}

fn elbow(parent: Slot, child: Slot) -> (Vec<Seg>, f32, f32) {
    let x0 = parent.x + 21.;
    let y0 = parent.y + parent.h;
    let x1 = child.x;
    let y1 = child.y + 20.;
    let rad = 0_f32.max(8_f32.min((x1 - x0) / 2.).min((y1 - y0) / 2.));
    let mut segs = vec![Seg::M(x0, y0)];
    if x1 - x0 < 2. {
        segs.push(Seg::L(x0, child.y));
    } else {
        segs.push(Seg::L(x0, y1 - rad));
        segs.push(Seg::Q(x0, y1, x0 + rad, y1));
        segs.push(Seg::L(x1, y1));
    }
    (segs, x0, y0)
}

fn push_dot(dots: &mut Vec<Dot>, x: f32, y: f32, color: Hsla, alpha: f32, loud: bool) {
    for dot in dots.iter_mut() {
        if (dot.x - x).abs() < 1.5 && (dot.y - y).abs() < 1.5 {
            if loud {
                dot.color = color;
            }
            if alpha > dot.alpha {
                dot.alpha = alpha;
            }
            return;
        }
    }
    dots.push(Dot { x, y, color, alpha });
}

pub(super) fn agent_tree_view(
    state: &AgentTreeState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let vis = std::array::from_fn(|i| state.visible(i));
    let (targets, height) = layout(&vis, skin.card_w, skin.indent, skin.node_h);
    let mut shown: [Option<Slot>; 8] = [None; 8];
    let mut hot = false;
    for i in 0..8 {
        let Some(slot) = targets[i] else { continue };
        let (x, y) = state.displayed(i, slot.x, slot.y);
        shown[i] = Some(Slot {
            x,
            y,
            w: slot.w,
            h: slot.h,
        });
        let leaving = state.leave[i].is_some() && state.leave_u(i) < 1.;
        let rising = state.enter[i].is_some() && state.rise_u(i) < 1.;
        if state.sliding(i) || leaving || rising {
            hot = true;
        }
    }
    let (wires, dots) = connect(&shown, state, &skin);
    let mut nodes = Vec::new();
    for i in 0..8 {
        if let Some(slot) = shown[i] {
            nodes.push(node_el(i, slot, state, &skin, cx));
        }
    }
    let wire_paint = wires.clone();
    let stroke = skin.link_w;
    let fill = skin.paper;
    let mut tree = div()
        .id("agt-tree")
        .relative()
        .w_full()
        .h(px(height))
        .child(
            div().absolute().inset_0().child(
                canvas(
                    move |_, _, _| {},
                    move |bounds, _, window, _| {
                        paint_wires(bounds, &wire_paint, &[], fill, stroke, window)
                    },
                )
                .size_full(),
            ),
        )
        .children(nodes)
        .child(
            div().absolute().inset_0().child(
                canvas(
                    move |_, _, _| {},
                    move |bounds, _, window, _| {
                        paint_wires(bounds, &[], &dots, fill, stroke, window)
                    },
                )
                .size_full(),
            ),
        );
    if state.open.is_some() {
        tree = tree.child(
            div()
                .id("agt-dismiss")
                .absolute()
                .inset_0()
                .occlude()
                .on_click(cx.listener(|g, _, _, cx| {
                    g.agent_tree.auto = false;
                    g.agent_tree.open = None;
                    cx.notify();
                })),
        );
    }
    let mut root = div()
        .id("agent-tree")
        .relative()
        .w(px(TREE))
        .font_family("Inter")
        .text_size(px(if skin.clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(skin.text);
    if !skin.clean {
        root = root.pt(px(4.)).pb(px(4.));
    }
    root = root.child(bar(state, &skin, cx)).child(tree);
    if let Some(kind) = state.open {
        let now = sample(state.clock);
        let items: Vec<usize> = (0..8)
            .filter(|&i| born(i, now) && matches_kind(phase_of(i, now, &state.resolved), kind))
            .collect();
        if !items.is_empty() {
            root = root.child(popover(kind, &items, state, &skin, cx));
        }
    }
    if hot {
        root = root.child(div().absolute().size(px(0.)).with_animation(
            "agt-pump",
            Animation::new(Duration::from_millis(32)).repeat(),
            |el, _| el,
        ));
    }
    root.into_any_element()
}

pub(super) fn matches_kind(phase: Phase, kind: Kind) -> bool {
    match kind {
        Kind::Needs => phase == Phase::Waiting,
        Kind::Failed => phase == Phase::Failed,
    }
}
