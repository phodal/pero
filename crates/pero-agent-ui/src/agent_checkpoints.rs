//! Agent Checkpoints — a git-style rewind line for one agent run.
//!
//! Gallery field: `Gallery::agent_checkpoints`. `tick` is 50ms. The script
//! steps every 720ms: a running row settles, then the next checkpoint is
//! pushed. After the failing test, the run rewinds to checkpoint c4 and the
//! second attempt forks onto its own lane. The abandoned rows stay, faded.
//! A rewind click sets `auto` off so the loop no longer resets itself; the
//! branch that was just started still plays out.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_checkpoints_draw::*;
use super::gallery::Gallery;
use crate::look::Look;

const TICK_MS: f32 = 50.;
const STEP_MS: f32 = 720.;
const LANE_X: f32 = 22.;
const LANE_GAP: f32 = 14.;
const REWIND_SEQ: u32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Running,
    Done,
    Failed,
    Stopped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Head,
    Live,
    Idle,
}

#[derive(Clone, Copy)]
struct Job {
    tool: Tool,
    title: &'static str,
    files: Option<u32>,
    cost: f32,
    took: f32,
    fail: bool,
}

struct Cp {
    seq: u32,
    parent: Option<usize>,
    tool: Tool,
    title: &'static str,
    files: Option<u32>,
    cost: f32,
    at: f32,
    status: Status,
    fail: bool,
    role: Role,
    role_from: Role,
    role_at: f32,
}

struct Slot {
    lane: u32,
    from: Option<usize>,
    from_lane: u32,
    attempt: Option<u32>,
}

const OPEN: [Job; 6] = [
    Job {
        tool: Tool::Slack,
        title: "Read the brief",
        files: None,
        cost: 0.02,
        took: 9_000.,
        fail: false,
    },
    Job {
        tool: Tool::Github,
        title: "Scaffolded the pricing page",
        files: Some(4),
        cost: 0.06,
        took: 21_000.,
        fail: false,
    },
    Job {
        tool: Tool::Notion,
        title: "Wrote the plan copy",
        files: Some(1),
        cost: 0.05,
        took: 17_000.,
        fail: false,
    },
    Job {
        tool: Tool::Figma,
        title: "Built the pricing table",
        files: Some(3),
        cost: 0.11,
        took: 34_000.,
        fail: false,
    },
    Job {
        tool: Tool::Stripe,
        title: "Added Stripe checkout",
        files: Some(5),
        cost: 0.14,
        took: 41_000.,
        fail: false,
    },
    Job {
        tool: Tool::Github,
        title: "Tests failing – 4 of 12",
        files: None,
        cost: 0.04,
        took: 26_000.,
        fail: true,
    },
];

const RECOVER: [Job; 3] = [
    Job {
        tool: Tool::Stripe,
        title: "Switched to Stripe Elements",
        files: Some(3),
        cost: 0.12,
        took: 38_000.,
        fail: false,
    },
    Job {
        tool: Tool::Github,
        title: "Tests pass – 12 of 12",
        files: None,
        cost: 0.04,
        took: 24_000.,
        fail: false,
    },
    Job {
        tool: Tool::Github,
        title: "Opened the pull request",
        files: Some(1),
        cost: 0.03,
        took: 11_000.,
        fail: false,
    },
];

pub(super) struct AgentCheckpointsState {
    pub(super) auto: bool,
    pub(super) head: usize,
    pub(super) checkpoints: Vec<Cp>,
    queue: Vec<Job>,
    clock: f32,
    now: f32,
    step: f32,
    n: u32,
    hold: u32,
    epoch: u32,
    span_from: usize,
    pad_from: f32,
    pad_at: f32,
    lanes: u32,
    hot: Option<usize>,
}

impl AgentCheckpointsState {
    pub(super) fn new() -> Self {
        let mut state = Self::blank();
        state.push_next();
        state.span_from = state.checkpoints.len();
        state
    }

    pub(super) fn tick(&mut self) {
        self.now += TICK_MS;
        self.settle_pad();
        self.step += TICK_MS;
        if self.step < STEP_MS {
            return;
        }
        self.step -= STEP_MS;
        self.advance();
    }

    pub(super) fn rewind(&mut self, index: usize) {
        if index >= self.checkpoints.len() || index == self.head {
            return;
        }
        self.auto = false;
        self.rewind_to(index);
    }

    fn blank() -> Self {
        Self {
            auto: true,
            head: 0,
            checkpoints: Vec::new(),
            queue: OPEN.to_vec(),
            clock: 0.,
            now: 0.,
            step: 0.,
            n: 0,
            hold: 0,
            epoch: 0,
            span_from: 1,
            pad_from: gutter(1),
            pad_at: -1_000.,
            lanes: 1,
            hot: None,
        }
    }

    fn advance(&mut self) {
        let running = self
            .checkpoints
            .get(self.head)
            .is_some_and(|cp| cp.status == Status::Running);
        if running {
            let fail = self.checkpoints[self.head].fail;
            self.checkpoints[self.head].status = if fail { Status::Failed } else { Status::Done };
            return;
        }
        if !self.queue.is_empty() {
            self.push_next();
            return;
        }
        if !self.auto {
            return;
        }
        let failed = self.checkpoints.get(self.head).is_some_and(|cp| cp.fail);
        if failed {
            if let Some(index) = self.checkpoints.iter().position(|cp| cp.seq == REWIND_SEQ) {
                self.rewind_to(index);
            }
            return;
        }
        self.hold += 1;
        if self.hold >= 6 {
            self.reset();
        }
    }

    fn rewind_to(&mut self, index: usize) {
        if let Some(cp) = self.checkpoints.get_mut(self.head) {
            if cp.status == Status::Running {
                cp.status = Status::Stopped;
            }
        }
        self.head = index;
        self.queue = RECOVER.to_vec();
        self.push_next();
    }

    fn push_next(&mut self) {
        let Some(job) = self.queue.first().copied() else {
            return;
        };
        self.queue.remove(0);
        self.span_from = self.checkpoints.len();
        let parent = if self.checkpoints.is_empty() {
            None
        } else {
            Some(self.head)
        };
        self.n += 1;
        self.clock += job.took;
        self.checkpoints.push(Cp {
            seq: self.n,
            parent,
            tool: job.tool,
            title: job.title,
            files: job.files,
            cost: job.cost,
            at: self.clock,
            status: Status::Running,
            fail: job.fail,
            role: Role::Head,
            role_from: Role::Head,
            role_at: -10_000.,
        });
        self.head = self.checkpoints.len() - 1;
        self.retune();
        self.relane();
    }

    fn reset(&mut self) {
        let span_from = self.checkpoints.len().max(1);
        self.epoch = self.epoch.wrapping_add(1);
        self.auto = true;
        self.checkpoints.clear();
        self.queue = OPEN.to_vec();
        self.clock = 0.;
        self.step = 0.;
        self.n = 0;
        self.hold = 0;
        self.head = 0;
        self.lanes = 1;
        self.pad_from = gutter(1);
        self.pad_at = -1_000.;
        self.hot = None;
        self.push_next();
        self.span_from = span_from;
    }

    fn retune(&mut self) {
        let roles = roles(&self.checkpoints, self.head);
        let now = self.now;
        for (cp, role) in self.checkpoints.iter_mut().zip(roles) {
            if cp.role != role {
                cp.role_from = cp.role;
                cp.role = role;
                cp.role_at = now;
            }
        }
    }

    fn relane(&mut self) {
        let lanes = lane_count(&self.checkpoints);
        if lanes != self.lanes {
            self.pad_from = gutter(self.lanes);
            self.lanes = lanes;
            self.pad_at = self.now;
        }
    }

    fn point(&mut self, index: usize, on: bool) -> bool {
        let next = if on {
            Some(index)
        } else if self.hot == Some(index) {
            None
        } else {
            return false;
        };
        if self.hot == next {
            return false;
        }
        self.hot = next;
        true
    }

    fn settle_pad(&mut self) {
        let target = gutter(self.lanes);
        if (self.pad_from - target).abs() > 0.1 && self.now - self.pad_at >= 240. {
            self.pad_from = target;
        }
    }
}

fn roles(cps: &[Cp], head: usize) -> Vec<Role> {
    let mut on = vec![false; cps.len()];
    let mut index = Some(head);
    let mut guard = 0;
    while let Some(i) = index {
        if i >= cps.len() || on[i] || guard > cps.len() {
            break;
        }
        on[i] = true;
        index = cps[i].parent;
        guard += 1;
    }
    on.into_iter()
        .enumerate()
        .map(|(i, live)| {
            if i == head && live {
                Role::Head
            } else if live {
                Role::Live
            } else {
                Role::Idle
            }
        })
        .collect()
}

fn placed(cps: &[Cp]) -> Vec<Slot> {
    let mut lane_row: Vec<i32> = Vec::new();
    let mut used = vec![false; cps.len()];
    let mut out: Vec<Slot> = Vec::with_capacity(cps.len());
    let mut attempt = 1u32;
    for (row, cp) in cps.iter().enumerate() {
        let parent = cp.parent.filter(|&p| p < row);
        let cont = parent.is_some_and(|p| {
            !used[p] && lane_row.get(out[p].lane as usize).copied().unwrap_or(-1) == p as i32
        });
        let (lane, att) = if cont {
            (out[parent.expect("parent")].lane, None)
        } else {
            let at = parent.unwrap_or(row) as i32;
            let mut lane = 0u32;
            while lane_row.get(lane as usize).copied().unwrap_or(-1) >= at {
                lane += 1;
            }
            let att = if row > 0 {
                attempt += 1;
                Some(attempt)
            } else {
                None
            };
            (lane, att)
        };
        if let Some(p) = parent {
            used[p] = true;
        }
        if lane_row.len() <= lane as usize {
            lane_row.resize(lane as usize + 1, -1);
        }
        lane_row[lane as usize] = row as i32;
        let from_lane = parent.map(|p| out[p].lane).unwrap_or(0);
        out.push(Slot {
            lane,
            from: parent,
            from_lane,
            attempt: att,
        });
    }
    out
}

fn lane_count(cps: &[Cp]) -> u32 {
    placed(cps).iter().map(|slot| slot.lane).max().unwrap_or(0) + 1
}

fn gutter(lanes: u32) -> f32 {
    LANE_X + lanes.saturating_sub(1) as f32 * LANE_GAP + 16.
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn money(v: f32) -> String {
    if v != 0. && v.abs() < 0.005 {
        format!("{}<$0.01", if v < 0. { "-" } else { "" })
    } else {
        format!("${v:.2}")
    }
}

fn stamp(ms: f32) -> String {
    let t = (ms / 1000.).round().max(0.) as u32;
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, (t % 3600) / 60, t % 60)
    } else {
        format!("{}:{:02}", t / 60, t % 60)
    }
}

fn summary(n: usize, attempts: usize, cost: f32, priced: bool) -> String {
    let mut text = plural(n, "checkpoint");
    if attempts > 1 {
        text.push_str(" · ");
        text.push_str(&plural(attempts, "attempt"));
    }
    if priced {
        text.push_str(" · ");
        text.push_str(&money(cost));
    }
    text
}

fn unit(now: f32, at: f32) -> f32 {
    if at < 0. {
        1.
    } else {
        ease_std(((now - at) / 200.).clamp(0., 1.))
    }
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

struct Skin {
    clean: bool,
    card: Hsla,
    tray: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    hover: Hsla,
    chip: Hsla,
    link: Hsla,
    rail: Hsla,
    dot: Hsla,
    head: Hsla,
    accent: Hsla,
    fail_bg: Hsla,
    fail_ink: Hsla,
    shadow: Vec<BoxShadow>,
    width: f32,
    radius: f32,
    inner_r: f32,
    font: f32,
    title_w: FontWeight,
    sum: f32,
    sum_lh: f32,
    row: f32,
    pad_top: f32,
    pad_bottom: f32,
    max_h: f32,
    head_pad: (f32, f32, f32, f32),
    icon: f32,
    icon_r: f32,
    glyph: f32,
    chip_h: f32,
    chip_px: f32,
    chip_font: f32,
    meta: f32,
    meta_lh: f32,
    files_w: f32,
    hover_r: f32,
    rewind_r: f32,
    rewind_right: f32,
    rewind_w: FontWeight,
    rewind_pl: f32,
    rewind_pr: f32,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            card: hue(0xffffffff),
            tray: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            hover: hue(0x00000006),
            chip: hue(0x0000000d),
            link: hue(0x83c7feff),
            rail: hue(0x0000001f),
            dot: hue(0x83c7feff),
            head: hue(0x0070d6ff),
            accent: hue(0x00000073),
            fail_bg: hue(0xf0443814),
            fail_ink: hue(0xc4320aff),
            shadow: vec![
                shade(0., 0., 0., 0.5, 0x0000000f),
                shade(0., 1., 1., -1., 0x0000001a),
                shade(0., 1., 2., 0., 0x0000000d),
            ],
            width: 480.,
            radius: 12.,
            inner_r: 12.,
            font: 13.,
            title_w: FontWeight::MEDIUM,
            sum: 12.,
            sum_lh: 16.,
            row: 30.,
            pad_top: 0.,
            pad_bottom: 10.,
            max_h: 420.,
            head_pad: (12., 16., 6., 14.),
            icon: 18.,
            icon_r: 5.,
            glyph: 11.,
            chip_h: 18.,
            chip_px: 6.,
            chip_font: 11.,
            meta: 12.,
            meta_lh: 16.,
            files_w: 58.,
            hover_r: 7.,
            rewind_r: 6.,
            rewind_right: 8.,
            rewind_w: FontWeight::MEDIUM,
            rewind_pl: 7.,
            rewind_pr: 9.,
        }
    } else {
        Skin {
            clean,
            card: hue(0xffffffff),
            tray: hue(0xf0f0f0ff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            hover: hue(0x00000008),
            chip: hue(0xf5f5f5ff),
            link: hue(0x83c7feff),
            rail: hue(0xd6d6d6ff),
            dot: hue(0x83c7feff),
            head: hue(0x4fb0feff),
            accent: hue(0x4fb0feff),
            fail_bg: hue(0xfdeceaff),
            fail_ink: hue(0xc4320aff),
            shadow: vec![
                shade(0., 0., 0., 1., 0xecececff),
                shade(0., 1., 2., 0., 0x0000000a),
            ],
            width: 520.,
            radius: 16.,
            inner_r: 12.,
            font: 14.,
            title_w: FontWeight::SEMIBOLD,
            sum: 12.5,
            sum_lh: 18.,
            row: 32.,
            pad_top: 4.,
            pad_bottom: 4.,
            max_h: 456.,
            head_pad: (8., 10., 10., 10.),
            icon: 20.,
            icon_r: 6.,
            glyph: 12.,
            chip_h: 20.,
            chip_px: 8.,
            chip_font: 11.5,
            meta: 12.5,
            meta_lh: 18.,
            files_w: 62.,
            hover_r: 8.,
            rewind_r: 999.,
            rewind_right: 9.,
            rewind_w: FontWeight::SEMIBOLD,
            rewind_pl: 8.,
            rewind_pr: 10.,
        }
    }
}

pub(super) fn agent_checkpoints_view(
    state: &AgentCheckpointsState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let slots = placed(&state.checkpoints);
    let lanes = slots.iter().map(|slot| slot.lane).max().unwrap_or(0) + 1;
    let attempts = 1 + slots.iter().filter(|slot| slot.attempt.is_some()).count();
    let cost = state.checkpoints.iter().map(|cp| cp.cost).sum();
    let header = bar(state, attempts, cost, !state.checkpoints.is_empty(), &skin);
    let body = if state.checkpoints.is_empty() {
        empty(&skin)
    } else {
        list(state, &slots, lanes, &skin, cx)
    };
    let mut root = div()
        .id("agent-checkpoints")
        .w(px(skin.width))
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text);
    if skin.clean {
        root = root
            .rounded(px(skin.radius))
            .bg(skin.card)
            .shadow(skin.shadow.clone());
    } else {
        root = root.p(px(4.)).rounded(px(skin.radius)).bg(skin.tray);
    }
    root.child(header).child(body).into_any_element()
}

fn bar(
    state: &AgentCheckpointsState,
    attempts: usize,
    cost: f32,
    priced: bool,
    skin: &Skin,
) -> AnyElement {
    let mark = if skin.clean { skin.muted } else { skin.accent };
    let (t, r, b, l) = skin.head_pad;
    div()
        .pt(px(t))
        .pr(px(r))
        .pb(px(b))
        .pl(px(l))
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w(px(0.))
        .child(
            div()
                .size(px(16.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(fork_mark(mark)),
        )
        .child(
            div()
                .flex_grow_0()
                .flex_shrink_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(skin.title_w)
                .text_color(skin.strong)
                .child("Checkpoints"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(skin.muted)
                .child("Ship the pricing page"),
        )
        .child(
            div()
                .ml_auto()
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_size(px(skin.sum))
                .line_height(px(skin.sum_lh))
                .text_color(skin.muted)
                .font_features(nums())
                .child(summary(state.checkpoints.len(), attempts, cost, priced)),
        )
        .into_any_element()
}

fn empty(skin: &Skin) -> AnyElement {
    let mut el = div()
        .px(px(16.))
        .py(px(28.))
        .text_center()
        .text_color(skin.muted)
        .child("No checkpoints yet");
    if !skin.clean {
        el = el
            .rounded(px(skin.inner_r))
            .bg(skin.card)
            .shadow(skin.shadow.clone())
            .text_size(px(12.5));
    }
    el.into_any_element()
}

fn list(
    state: &AgentCheckpointsState,
    slots: &[Slot],
    lanes: u32,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let len = state.checkpoints.len();
    let pad = skin.pad_top + skin.pad_bottom;
    let from_h = pad + state.span_from as f32 * skin.row;
    let to_h = pad + len as f32 * skin.row;
    let max_h = skin.max_h;
    let rail_w = LANE_X + lanes as f32 * LANE_GAP;
    let rail_h = len as f32 * skin.row;
    let y = |row: usize| row as f32 * skin.row + skin.row * 0.5;
    let x = |lane: u32| LANE_X + lane as f32 * LANE_GAP;
    let mut kids: Vec<AnyElement> = Vec::new();
    if skin.pad_top > 0. {
        kids.push(div().h(px(skin.pad_top)).flex_shrink_0().into_any_element());
    }
    for (i, slot) in slots.iter().enumerate() {
        let Some(from) = slot.from else { continue };
        let fork = slot.lane != slot.from_lane;
        kids.push(wire(
            format!("ack-line-{}-{i}", state.epoch),
            skin.pad_top,
            rail_w,
            rail_h,
            Wire {
                x0: x(slot.from_lane),
                y0: y(from),
                x1: x(slot.lane),
                y1: y(i),
                row: skin.row,
                fork,
                color: line_color(&state.checkpoints[i], state.now, skin),
            },
        ));
    }
    for (i, slot) in slots.iter().enumerate() {
        let cp = &state.checkpoints[i];
        let head = cp.role == Role::Head;
        let radius = if head { 4.5 } else { 3.5 };
        kids.push(bead(
            format!("ack-pop-{}-{i}", state.epoch),
            head.then(|| format!("ack-glint-{}-{i}", state.epoch)),
            x(slot.lane),
            skin.pad_top + y(i),
            radius,
            dot_fill(cp, state.now, skin),
            dot_ring(cp, state.now, skin),
        ));
    }
    let pad_to = gutter(lanes);
    for i in 0..len {
        kids.push(row(state, &slots[i], i, pad_to, skin, cx));
    }
    if skin.pad_bottom > 0. {
        kids.push(
            div()
                .h(px(skin.pad_bottom))
                .flex_shrink_0()
                .into_any_element(),
        );
    }
    let mut frame = div().id("ack-list").relative().w_full().flex().flex_col();
    if to_h > max_h {
        frame = frame.overflow_y_scroll();
    } else {
        frame = frame.overflow_hidden();
    }
    let list = frame.with_animation(
        format!("ack-h-{}-{len}", state.epoch),
        Animation::new(Duration::from_millis(220)).with_easing(ease),
        move |el, t| el.h(px((from_h + (to_h - from_h) * t).min(max_h))),
    );
    let list = kids.into_iter().fold(list, |el, child| el.child(child));
    if skin.clean {
        list.into_any_element()
    } else {
        div()
            .rounded(px(skin.inner_r))
            .bg(skin.card)
            .shadow(skin.shadow.clone())
            .overflow_hidden()
            .child(list)
            .into_any_element()
    }
}

fn row(
    state: &AgentCheckpointsState,
    slot: &Slot,
    index: usize,
    pad_to: f32,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let cp = &state.checkpoints[index];
    let group = format!("ackg-{}-{index}", state.epoch);
    let dim = dim_of(cp, state.now);
    let rewindable = index != state.head;
    let pad_from = state.pad_from;
    let mut bar = div()
        .h_full()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .pr(px(14.));
    if cp.role == Role::Idle {
        bar = bar
            .opacity(dim)
            .group_hover(group.clone(), |style| style.opacity(0.8));
    } else if (dim - 1.).abs() > 0.01 {
        bar = bar.opacity(dim);
    }
    bar = bar.child(
        div()
            .size(px(skin.icon))
            .mr(px(-1.))
            .rounded(px(skin.icon_r))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(skin.card)
            .shadow(skin.shadow.clone())
            .child(tool_mark(cp.tool, skin.glyph, skin.strong)),
    );
    bar = bar.child(name_el(cp, index, state.epoch, skin));
    if let Some(n) = slot.attempt {
        bar = bar.child(pill(format!("Attempt {n}"), false, skin));
    }
    if cp.status == Status::Failed {
        bar = bar.child(pill("Failed".to_string(), true, skin));
    }
    bar = bar.child(meta(cp, rewindable, &group, skin));
    let bar = bar.with_animation(
        format!("ack-pad-{}-{}-{index}", state.epoch, state.lanes),
        Animation::new(Duration::from_millis(240)).with_easing(ease),
        move |el, t| el.pl(px(pad_from + (pad_to - pad_from) * t)),
    );
    let mut line = div()
        .id(format!("ack-row-{}-{index}", state.epoch))
        .group(group.clone())
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if g.agent_checkpoints.point(index, *on) {
                cx.notify();
            }
        }))
        .relative()
        .w_full()
        .h(px(skin.row))
        .flex_shrink_0()
        .child(
            div()
                .absolute()
                .top(px(2.))
                .bottom(px(2.))
                .left(px(6.))
                .right(px(6.))
                .rounded(px(skin.hover_r))
                .bg(skin.hover)
                .opacity(0.)
                .group_hover(group.clone(), |style| style.opacity(1.)),
        )
        .child(bar);
    if rewindable {
        line = line.child(rewind_btn(
            index,
            state.hot == Some(index),
            &group,
            skin,
            cx,
        ));
    }
    line.with_animation(
        format!("ack-rise-{}-{index}", state.epoch),
        Animation::new(Duration::from_millis(180)).with_easing(ease),
        |el, t| el.opacity(t).top(px(4. * (1. - t))),
    )
    .into_any_element()
}

fn name_el(cp: &Cp, index: usize, epoch: u32, skin: &Skin) -> AnyElement {
    if cp.status == Status::Running {
        shine(
            format!("ack-shine-{epoch}-{index}"),
            cp.title,
            skin.ink,
            cover(skin.card, skin.faint),
        )
    } else {
        let color = if cp.status == Status::Stopped {
            skin.muted
        } else {
            skin.ink
        };
        div()
            .flex_grow_0()
            .flex_shrink_1()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_color(color)
            .child(cp.title)
            .into_any_element()
    }
}

fn shine(id: String, text: &'static str, ink: Hsla, faint: Hsla) -> AnyElement {
    div()
        .flex_grow_0()
        .flex_shrink_1()
        .min_w(px(0.))
        .relative()
        .overflow_hidden()
        .child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(ink)
                .child(text),
        )
        .child(
            div()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .overflow_hidden()
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(800)).repeat(),
                    move |el, t| {
                        let x = 220. * (1. - t) - 40.;
                        el.left(px(x)).w(px(44.)).child(
                            div()
                                .absolute()
                                .left(px(-x))
                                .top(px(0.))
                                .whitespace_nowrap()
                                .text_color(faint)
                                .child(text),
                        )
                    },
                ),
        )
        .into_any_element()
}

fn meta(cp: &Cp, rewindable: bool, group: &str, skin: &Skin) -> AnyElement {
    let mut el = div()
        .ml_auto()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .whitespace_nowrap()
        .text_size(px(skin.meta))
        .line_height(px(skin.meta_lh))
        .text_color(skin.muted)
        .font_features(nums());
    if cp.status == Status::Stopped {
        el = el.child(div().text_color(skin.faint).child("Stopped"));
    }
    if let Some(files) = cp.files.filter(|n| *n > 0) {
        el = el.child(
            div()
                .w(px(skin.files_w))
                .flex()
                .items_center()
                .gap(px(4.))
                .text_color(skin.faint)
                .child(folder_mark(skin.muted))
                .child(plural(files as usize, "file")),
        );
    }
    el = el.child(div().min_w(px(30.)).text_right().child(stamp(cp.at)));
    if rewindable {
        el = el.group_hover(group.to_string(), |style| style.opacity(0.));
    }
    el.into_any_element()
}

fn rewind_btn(
    index: usize,
    armed: bool,
    group: &str,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut btn = div()
        .id(format!("ack-rw-{index}"))
        .absolute()
        .right(px(skin.rewind_right))
        .top(px((skin.row - 22.) * 0.5))
        .h(px(22.))
        .pl(px(skin.rewind_pl))
        .pr(px(skin.rewind_pr))
        .flex()
        .items_center()
        .gap(px(5.))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(skin.rewind_w)
        .text_color(skin.ink)
        .opacity(0.)
        .group_hover(group.to_string(), |style| style.opacity(1.))
        .child(rewind_mark(skin.muted))
        .child("Rewind");
    if armed {
        btn = btn
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_checkpoints.rewind(index);
                cx.notify();
            }));
    }
    btn = if skin.rewind_r > 100. {
        btn.rounded_full()
    } else {
        btn.rounded(px(skin.rewind_r))
    };
    btn.into_any_element()
}

fn pill(label: String, fail: bool, skin: &Skin) -> AnyElement {
    let el = div()
        .h(px(skin.chip_h))
        .px(px(skin.chip_px))
        .flex()
        .items_center()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(px(skin.chip_font))
        .line_height(px(skin.chip_h))
        .font_weight(FontWeight::MEDIUM);
    let el = if skin.clean {
        el.rounded(px(5.))
    } else {
        el.rounded_full()
    };
    let el = if fail {
        el.bg(skin.fail_bg).text_color(skin.fail_ink)
    } else {
        el.bg(skin.chip).text_color(skin.text)
    };
    el.child(label).into_any_element()
}

fn line_color(cp: &Cp, now: f32, skin: &Skin) -> Hsla {
    let u = unit(now, cp.role_at);
    let from = if cp.role_from == Role::Idle {
        skin.rail
    } else {
        skin.link
    };
    let to = if cp.role == Role::Idle {
        skin.rail
    } else {
        skin.link
    };
    mix(from, to, u)
}

fn dot_fill(cp: &Cp, now: f32, skin: &Skin) -> Hsla {
    mix(
        role_fill(cp.role_from, skin),
        role_fill(cp.role, skin),
        unit(now, cp.role_at),
    )
}

fn dot_ring(cp: &Cp, now: f32, skin: &Skin) -> Hsla {
    mix(
        role_ring(cp.role_from, skin),
        role_ring(cp.role, skin),
        unit(now, cp.role_at),
    )
}

fn role_fill(role: Role, skin: &Skin) -> Hsla {
    match role {
        Role::Head => skin.head,
        Role::Live => skin.dot,
        Role::Idle => skin.card,
    }
}

fn role_ring(role: Role, skin: &Skin) -> Hsla {
    match role {
        Role::Idle => skin.rail,
        _ => skin.card,
    }
}

fn dim_of(cp: &Cp, now: f32) -> f32 {
    let u = unit(now, cp.role_at);
    let start = if cp.role_from == Role::Idle { 0.5 } else { 1. };
    let end = if cp.role == Role::Idle { 0.5 } else { 1. };
    start + (end - start) * u
}
