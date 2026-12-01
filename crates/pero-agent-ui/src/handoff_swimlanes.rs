//! Handoff Swimlanes — Ship the billing fix.
//!
//! The gallery ticks every 50ms. Holds match the web script:
//! 2200, 2000, 2400, 2600, 4200, 2600, 3600. The last frame fades for 420ms
//! (the opacity transition is 400ms) and then loops. A click sets `auto` off.
//! The timeout already queued still fires once; Approve and Reject replace
//! that timeout, so they jump and stop.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::handoff_swimlanes_draw::*;
use crate::look::Look;

#[path = "handoff_swimlanes_card.rs"]
mod card;

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

const EDGE: u32 = 0x0000004d;
const EDGE_NEXT: u32 = 0x00000029;
const BOX: u32 = 0xffffffff;
const WARN: u32 = 0xe8a200ff;
const WARN_FG: u32 = 0xb25e00ff;
const WARN_BG: u32 = 0xff9c0029;
const BAD_FG: u32 = 0xd72400da;
const BAD_BG: u32 = 0xf52b0018;
const FAINT: u32 = 0x00000045;
const RUN_FG: u32 = 0x006dcbf2;
const RUN_BG: u32 = 0x0060e214;
const OK_FG: u32 = 0x007d2ee0;
const OK_BG: u32 = 0x00a43319;
const STAGE_W: f32 = 920.;
const LANE_H: f32 = 60.;
const LABEL: f32 = 112.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum LaneKind {
    Person,
    Agent,
    Tool,
}

struct Lane {
    id: &'static str,
    name: &'static str,
    kind: LaneKind,
    role: &'static str,
    detail: Option<&'static str>,
    color: u32,
    logo: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Start,
    Task,
    Gate,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Queued,
    Active,
    Waiting,
    Done,
    Failed,
    Skipped,
}

struct Task {
    id: &'static str,
    lane: &'static str,
    title: &'static str,
    kind: Kind,
    after: &'static [&'static str],
    detail: Option<&'static str>,
}

struct Frame {
    done: &'static [&'static str],
    active: &'static [&'static str],
    waiting: &'static [&'static str],
}

// Person stays ink. The first agent is blue; later agents take the palette
// in order (coder, writer, reviewer). The tool stays muted.
const LANES: [Lane; 6] = [
    Lane { id: "you", name: "You", kind: LaneKind::Person, role: "Owner", detail: None, color: 0x000000e0, logo: false },
    Lane { id: "planner", name: "Planner", kind: LaneKind::Agent, role: "Splits the work", detail: Some("Turns a request into tasks and hands each to the agent that fits it best."), color: 0x0060e2c7, logo: false },
    Lane { id: "coder", name: "Coder", kind: LaneKind::Agent, role: "Writes code", detail: Some("Claude Code on the billing repo – opens a pull request per task."), color: 0xa651f0d9, logo: false },
    Lane { id: "writer", name: "Writer", kind: LaneKind::Agent, role: "Docs & changelog", detail: Some("Keeps the changelog and the help center in step with what ships."), color: 0x14b3f0d9, logo: false },
    Lane { id: "reviewer", name: "Reviewer", kind: LaneKind::Agent, role: "Reviews PRs", detail: Some("Reads every pull request against the team's checklist before a person looks at it."), color: 0x5fc88ae6, logo: false },
    Lane { id: "vercel", name: "Vercel", kind: LaneKind::Tool, role: "Deploys", detail: None, color: 0x00000073, logo: true },
];

const TASKS: [Task; 8] = [
    Task { id: "start", lane: "you", title: "Ship the billing fix", kind: Kind::Start, after: &[], detail: None },
    Task { id: "plan", lane: "planner", title: "Split into tasks", kind: Kind::Task, after: &["start"], detail: Some("Two tasks: fix the rounding in invoice totals, and a changelog entry for it.") },
    Task { id: "fix", lane: "coder", title: "Fix invoice rounding", kind: Kind::Task, after: &["plan"], detail: Some("Rounds once per invoice instead of per line – PR #482, 3 files, tests added.") },
    Task { id: "notes", lane: "writer", title: "Draft the changelog", kind: Kind::Task, after: &["plan"], detail: Some("“Invoice totals now match your line items to the cent.”") },
    Task { id: "review", lane: "reviewer", title: "Review PR #482", kind: Kind::Task, after: &["fix"], detail: Some("Checklist passed – one suggestion on a test name, applied.") },
    Task { id: "approve", lane: "you", title: "Approve deploy", kind: Kind::Gate, after: &["notes", "review"], detail: Some("PR #482 and the changelog are ready to go out together.") },
    Task { id: "deploy", lane: "vercel", title: "Deploy to production", kind: Kind::Task, after: &["approve"], detail: Some("billing-web · production · build 1m 12s") },
    Task { id: "end", lane: "you", title: "Shipped", kind: Kind::End, after: &["deploy"], detail: None },
];

const FRAMES: [Frame; 7] = [
    Frame { done: &["start"], active: &["plan"], waiting: &[] },
    Frame { done: &["start", "plan"], active: &["fix", "notes"], waiting: &[] },
    Frame { done: &["start", "plan", "notes"], active: &["fix"], waiting: &[] },
    Frame { done: &["start", "plan", "notes", "fix"], active: &["review"], waiting: &[] },
    Frame { done: &["start", "plan", "notes", "fix", "review"], active: &[], waiting: &["approve"] },
    Frame { done: &["start", "plan", "notes", "fix", "review", "approve"], active: &["deploy"], waiting: &[] },
    Frame { done: &["start", "plan", "notes", "fix", "review", "approve", "deploy", "end"], active: &[], waiting: &[] },
];

const HOLDS: [f32; 7] = [2200., 2000., 2400., 2600., 4200., 2600., 3600.];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Task(&'static str),
    Lane(&'static str),
}

pub(super) struct HandoffSwimlanesState {
    pub(super) auto: bool,
    clock: f32,
    frame: usize,
    fading: bool,
    fade: f32,
    back: bool,
    latch: bool,
    loops: u32,
    open: Option<Pick>,
    pop: u32,
    hot: [bool; 8],
    waves: [u16; 8],
}

impl HandoffSwimlanesState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            clock: 0.,
            frame: 0,
            fading: false,
            fade: 0.,
            back: false,
            latch: false,
            loops: 0,
            open: None,
            pop: 0,
            hot: [false; 8],
            waves: [0; 8],
        };
        state.mark_edges();
        state
    }

    pub(super) fn tick(&mut self) {
        if self.fading {
            self.fade += 50.;
            if self.fade >= 420. {
                self.frame = 0;
                self.clock = 0.;
                self.fading = false;
                self.back = true;
                self.loops = self.loops.wrapping_add(1);
                self.latch = self.auto;
                self.mark_edges();
            }
            return;
        }
        if !self.auto && !self.latch {
            return;
        }
        self.clock += 50.;
        if self.back && self.clock >= 400. {
            self.back = false;
        }
        if self.clock >= HOLDS[self.frame] {
            self.clock = 0.;
            if self.frame + 1 == HOLDS.len() {
                self.fading = true;
                self.fade = 0.;
            } else {
                self.frame += 1;
                if !self.auto {
                    self.latch = false;
                }
                self.mark_edges();
            }
        }
    }

    fn mark_edges(&mut self) {
        let hot = hot_now(self.frame);
        for i in 0..8 {
            if hot[i] && !self.hot[i] {
                self.waves[i] = self.waves[i].wrapping_add(1);
            }
            self.hot[i] = hot[i];
        }
    }

    fn poke(&mut self) {
        if self.auto {
            self.auto = false;
            self.latch = true;
        }
    }

    fn blank(&mut self) {
        self.poke();
        self.open = None;
    }

    fn toggle(&mut self, pick: Pick) {
        self.poke();
        if self.open == Some(pick) {
            self.open = None;
        } else {
            self.open = Some(pick);
            self.pop = self.pop.wrapping_add(1);
        }
    }

    fn jump(&mut self, frame: usize) {
        self.auto = false;
        self.latch = false;
        self.fading = false;
        self.fade = 0.;
        self.back = false;
        self.frame = frame;
        self.clock = 0.;
        self.open = None;
        self.mark_edges();
    }
}

fn status_of(id: &str, frame: usize) -> Status {
    let frame = &FRAMES[frame];
    if frame.done.contains(&id) {
        Status::Done
    } else if frame.active.contains(&id) {
        Status::Active
    } else if frame.waiting.contains(&id) {
        Status::Waiting
    } else {
        Status::Queued
    }
}

fn hot_now(frame: usize) -> [bool; 8] {
    let mut hot = [false; 8];
    for (i, (from, to)) in links().iter().enumerate() {
        if i >= 8 {
            break;
        }
        let a = status_of(TASKS[*from].id, frame);
        let b = status_of(TASKS[*to].id, frame);
        hot[i] = (a == Status::Done || a == Status::Skipped) && b != Status::Queued;
    }
    hot
}

fn task_at(id: &str) -> usize {
    TASKS.iter().position(|task| task.id == id).unwrap_or(0)
}

fn lane_at(id: &str) -> usize {
    LANES.iter().position(|lane| lane.id == id).unwrap_or(0)
}

fn links() -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (i, task) in TASKS.iter().enumerate() {
        for prev in task.after {
            out.push((task_at(prev), i));
        }
    }
    out
}

fn duration(id: &str, status: Status) -> Option<&'static str> {
    if status != Status::Done {
        return None;
    }
    match id {
        "plan" => Some("14s"),
        "fix" => Some("2m 40s"),
        "notes" => Some("38s"),
        "review" => Some("1m 05s"),
        "approve" => Some("4s"),
        "deploy" => Some("1m 12s"),
        _ => None,
    }
}

struct Node {
    id: &'static str,
    title: &'static str,
    detail: Option<&'static str>,
    lane: usize,
    kind: Kind,
    status: Status,
    col: usize,
    color: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Next,
    Live,
    Done,
}

struct Wire {
    index: usize,
    from: usize,
    to: usize,
    phase: Phase,
    col: usize,
    color: u32,
    pts: Vec<(f32, f32)>,
    tip: (f32, f32),
}

struct Scene {
    nodes: Vec<Node>,
    wires: Vec<Wire>,
    width: f32,
    height: f32,
}

fn layout(frame: usize) -> Scene {
    let mut memo = [None; 8];
    for i in 0..TASKS.len() {
        col_of(i, &mut memo);
    }
    let cols = memo.iter().flatten().copied().max().unwrap_or(0) + 1;
    let mut width = vec![30_f32; cols];
    for (i, task) in TASKS.iter().enumerate() {
        let c = memo[i].unwrap_or(0);
        width[c] = width[c].max(match task.kind {
            Kind::Start => 30.,
            Kind::End => 64.,
            Kind::Gate => 64.,
            Kind::Task => 136.,
        });
    }
    let sum: f32 = width.iter().sum();
    let need = LABEL + 8. + sum + 4.;
    let room = STAGE_W - 36.;
    let n = cols as f32;
    if n > 0. && room - 2. > need {
        let add = (room - 2. - need).min(n * 72.) / n;
        for w in &mut width {
            *w += add;
        }
    }
    let wide = width.iter().filter(|w| **w >= 136.).count();
    let mut shrink = 0.;
    if room < need && wide > 0 {
        shrink = ((need - room + 2.) / wide as f32).min(12.);
        for w in &mut width {
            if *w >= 136. {
                *w -= shrink;
            }
        }
    }
    let box_w = 104. - shrink * 0.75;
    let mut left = Vec::with_capacity(cols);
    let mut acc = LABEL + 8.;
    for w in &width {
        left.push(acc);
        acc += *w;
    }
    let canvas = if cols == 0 { LABEL + 160. } else { left[cols - 1] + width[cols - 1] + 4. };
    let mut nodes = Vec::with_capacity(TASKS.len());
    for (i, task) in TASKS.iter().enumerate() {
        let col = memo[i].unwrap_or(0);
        let lane = lane_at(task.lane);
        let (w, h) = match task.kind {
            Kind::Start | Kind::End => (18., 18.),
            Kind::Gate => (26., 26.),
            Kind::Task => (box_w, 40.),
        };
        let x = match task.kind {
            Kind::Start => left[col],
            Kind::End => left[col] + width[col] - w - 2.,
            _ => left[col] + (width[col] - w) * 0.5,
        };
        nodes.push(Node {
            id: task.id,
            title: task.title,
            detail: task.detail,
            lane,
            kind: task.kind,
            status: status_of(task.id, frame),
            col,
            color: LANES[lane].color,
            x,
            y: lane as f32 * LANE_H + LANE_H * 0.5,
            w,
            h,
        });
    }
    let mut wires = Vec::new();
    for (index, (from, to)) in links().iter().enumerate() {
        let a = &nodes[*from];
        let b = &nodes[*to];
        let handed = a.status == Status::Done || a.status == Status::Skipped;
        let phase = if handed && (b.status == Status::Active || b.status == Status::Waiting) {
            Phase::Live
        } else if handed && b.status != Status::Queued {
            Phase::Done
        } else {
            Phase::Next
        };
        let (pts, tip) = route(a.x + a.w, a.y, b.x - 1., b.y, (b.col as f32 - a.col as f32).max(1.));
        wires.push(Wire {
            index,
            from: *from,
            to: *to,
            phase,
            col: a.col,
            color: if b.status == Status::Waiting { WARN } else { b.color },
            pts,
            tip,
        });
    }
    Scene { nodes, wires, width: canvas, height: LANES.len() as f32 * LANE_H }
}

fn col_of(id: usize, memo: &mut [Option<usize>; 8]) -> usize {
    if let Some(col) = memo[id] {
        return col;
    }
    let mut best = 0;
    for prev in TASKS[id].after {
        best = best.max(col_of(task_at(prev), memo) + 1);
    }
    memo[id] = Some(best);
    best
}

fn route(x0: f32, y0: f32, x1: f32, y1: f32, cols: f32) -> (Vec<(f32, f32)>, (f32, f32)) {
    let end_x = x1 - 6.;
    let mut pts = vec![(x0, y0)];
    if (y0 - y1).abs() < 1. {
        pts.push((end_x, y0));
        return (pts, (x1, y1));
    }
    let dir = if y1 > y0 { 1. } else { -1. };
    let span = x1 - x0;
    let bend = span.min(28_f32.max(span / cols));
    let lx = (x0 + 5.).max(x1 - 24_f32.max(bend * 0.5));
    line_to(&mut pts, lx - 4., y0);
    quad(&mut pts, lx - 4., y0, lx, y0, lx, y0 + dir * 4.);
    line_to(&mut pts, lx, y1 - dir * 4.);
    quad(&mut pts, lx, y1 - dir * 4., lx, y1, lx + 4., y1);
    line_to(&mut pts, end_x, y1);
    (pts, (x1, y1))
}

fn line_to(pts: &mut Vec<(f32, f32)>, x: f32, y: f32) {
    if let Some(last) = pts.last() {
        if (last.0 - x).abs() < 0.2 && (last.1 - y).abs() < 0.2 {
            return;
        }
    }
    pts.push((x, y));
}

fn quad(pts: &mut Vec<(f32, f32)>, x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) {
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let u = 1. - t;
        pts.push((u * u * x0 + 2. * u * t * cx + t * t * x1, u * u * y0 + 2. * u * t * cy + t * t * y1));
    }
}

struct Skin {
    clean: bool,
    strong: u32,
    ink: u32,
    text: u32,
    muted: u32,
    line: u32,
    tag: u32,
    title: FontWeight,
    primary: FontWeight,
    radius: f32,
    pad_t: f32,
    pad_x: f32,
    pad_b: f32,
    task_r: f32,
    card_r: f32,
    card_pad: f32,
    chip_px: f32,
    state_px: f32,
    btn_px: f32,
    pill: bool,
}

fn skin_of(look: Look) -> Skin {
    if look == Look::Clean {
        Skin {
            clean: true,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            line: 0x0000000f,
            tag: 0x0000000a,
            title: FontWeight::MEDIUM,
            primary: FontWeight::MEDIUM,
            radius: 14.,
            pad_t: 16.,
            pad_x: 18.,
            pad_b: 14.,
            task_r: 8.,
            card_r: 8.,
            card_pad: 10.,
            chip_px: 6.,
            state_px: 7.,
            btn_px: 10.,
            pill: false,
        }
    } else {
        Skin {
            clean: false,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            line: 0xecececff,
            tag: 0xf3f3f3ff,
            title: FontWeight::SEMIBOLD,
            primary: FontWeight::SEMIBOLD,
            radius: 16.,
            pad_t: 18.,
            pad_x: 18.,
            pad_b: 16.,
            task_r: 12.,
            card_r: 14.,
            card_pad: 12.,
            chip_px: 8.,
            state_px: 8.,
            btn_px: 14.,
            pill: true,
        }
    }
}

fn wash(color: u32, amount: f32) -> Hsla {
    rgba(BOX).blend(rgba(color).opacity(amount)).into()
}

fn over(color: u32) -> Hsla {
    rgba(BOX).blend(rgba(color)).into()
}

fn mix(color: u32, factor: f32) -> Hsla {
    rgba(color).opacity(factor).into()
}

fn hair(spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread))
}

fn drop(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}

fn shadow_of(clean: bool, on: bool) -> Vec<BoxShadow> {
    if clean && on {
        vec![hair(0.5, 0x00000024), drop(1., 1., -1., 0x0000001f), drop(2., 4., 0., 0x0000000f)]
    } else if clean {
        vec![hair(0.5, 0x0000000f), drop(1., 1., -1., 0x0000001a), drop(1., 2., 0., 0x0000000d)]
    } else if on {
        vec![hair(1., 0xd6d6d6ff), drop(2., 6., 0., 0x0000000f)]
    } else {
        vec![hair(1., 0xecececff), drop(1., 2., 0., 0x0000000a)]
    }
}

fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![hair(0.5, 0x00000014), drop(12., 28., -10., 0x0000002e), drop(1., 2., 0., 0x0000000d)]
    } else {
        vec![hair(1., 0xecececff), drop(16., 32., -12., 0x00000033)]
    }
}

fn live_shadow(color: u32) -> Vec<BoxShadow> {
    let tint = rgba(color);
    vec![
        BoxShadow::new(px(0.), px(0.), tint.opacity(0.55).into()).spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(2.), tint.opacity(0.35).into()).blur_radius(px(8.)).spread_radius(px(-2.)),
    ]
}

fn inset_ring(color: u32, width: f32) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(width)).inset()]
}

fn round_px(el: Div, radius: f32, pill: bool) -> Div {
    if pill { el.rounded_full() } else { el.rounded(px(radius)) }
}

fn tone(status: Status, skin: &Skin) -> (u32, u32) {
    match status {
        Status::Active => (RUN_BG, RUN_FG),
        Status::Waiting => (WARN_BG, WARN_FG),
        Status::Done => (OK_BG, OK_FG),
        Status::Failed => (BAD_BG, BAD_FG),
        _ => (skin.tag, skin.text),
    }
}

fn status_name(status: Status) -> &'static str {
    match status {
        Status::Active => "Running",
        Status::Waiting => "Waiting",
        Status::Done => "Done",
        Status::Failed => "Failed",
        Status::Skipped => "Skipped",
        Status::Queued => "Queued",
    }
}

fn run_name(status: Status) -> &'static str {
    match status {
        Status::Active => "Running",
        Status::Waiting => "Waiting for you",
        Status::Done => "Done",
        Status::Failed => "Failed",
        _ => "Not started",
    }
}

fn summary(scene: &Scene) -> (usize, usize, Status) {
    let mut total = 0;
    let mut done = 0;
    let mut waiting = false;
    let mut active = false;
    let mut failed = false;
    for (i, node) in scene.nodes.iter().enumerate() {
        if node.kind != Kind::Task && node.kind != Kind::Gate {
            continue;
        }
        total += 1;
        let sent = scene.wires.iter().any(|wire| wire.from == i && scene.nodes[wire.to].status != Status::Queued);
        if node.status == Status::Done || node.status == Status::Skipped || (node.status == Status::Failed && sent) {
            done += 1;
        }
        failed |= node.status == Status::Failed && !sent;
        waiting |= node.status == Status::Waiting;
        active |= node.status == Status::Active;
    }
    let run = if failed {
        Status::Failed
    } else if waiting {
        Status::Waiting
    } else if active {
        Status::Active
    } else if total > 0 && done == total {
        Status::Done
    } else {
        Status::Queued
    };
    (done, total, run)
}

fn lane_busy(scene: &Scene, lane: usize) -> bool {
    scene.nodes.iter().any(|node| {
        node.lane == lane && node.status == Status::Active && (node.kind == Kind::Task || node.kind == Kind::Gate)
    })
}

pub(super) fn handoff_swimlanes_view(state: &HandoffSwimlanesState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let skin = skin_of(look);
    let scene = layout(state.frame);
    let ease = ease_css;
    let root = div()
        .id("hs-root")
        .w(px(STAGE_W))
        .pt(px(skin.pad_t))
        .px(px(skin.pad_x))
        .pb(px(skin.pad_b))
        .flex()
        .flex_col()
        .gap(px(12.))
        .rounded(px(skin.radius))
        .bg(hue(BOX))
        .shadow(shadow_of(skin.clean, false))
        .font_family("Inter")
        .text_size(px(if skin.clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(hue(skin.text))
        .on_click(cx.listener(|g, _, _, cx| {
            g.handoff_swimlanes.blank();
            cx.notify();
        }))
        .child(header(&scene, &skin))
        .child(stage(state, &scene, &skin, cx));
    if state.fading {
        root.with_animation(format!("hs-out-{}", state.loops), Animation::new(Duration::from_millis(400)).with_easing(ease), |el, t| el.opacity(1. - t))
            .into_any_element()
    } else if state.back {
        root.with_animation(format!("hs-in-{}", state.loops), Animation::new(Duration::from_millis(400)).with_easing(ease), |el, t| el.opacity(t.max(0.001)))
            .into_any_element()
    } else {
        root.into_any_element()
    }
}

fn header(scene: &Scene, skin: &Skin) -> AnyElement {
    let (done, total, run) = summary(scene);
    let (bg, fg) = tone(run, skin);
    let mut pill = div()
        .h(px(20.))
        .px(px(skin.state_px))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(12.))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(fg))
        .bg(hue(bg));
    pill = round_px(pill, 5., skin.pill);
    if run == Status::Active {
        pill = pill.child(pulse_dot(hue(fg)));
    }
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .min_w(px(0.))
        .child(
            div()
                .flex_1()
                .min_w(px(140.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_weight(skin.title)
                .text_color(hue(skin.strong))
                .child("Ship the billing fix"),
        )
        .child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap(px(10.))
                .text_size(px(12.))
                .line_height(px(16.))
                .child(div().text_color(hue(skin.muted)).child(format!("{done} of {total}")))
                .child(pill.child(run_name(run))),
        )
        .into_any_element()
}

fn stage(state: &HandoffSwimlanesState, scene: &Scene, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut board = div().id("hs-stage").relative().w(px(scene.width)).h(px(scene.height));
    for i in 0..LANES.len() {
        board = board.child(
            div().absolute().left(px(0.)).top(px(i as f32 * LANE_H)).w(px(scene.width)).h(px(0.5)).bg(hue(skin.line)),
        );
    }
    board = board.child(dash_layer(scene)).children(wire_layers(state, scene, skin.clean)).child(ink_layer(scene));
    for (index, node) in scene.nodes.iter().enumerate() {
        board = board.child(card::node_el(node, state, skin, cx));
        if let Some(color) = dot_stroke(scene, index) {
            board = board.child(card::node_dot(node, color, cx));
        }
    }
    for (i, lane) in LANES.iter().enumerate() {
        board = board.child(card::lane_el(i, lane, state, scene, skin, cx));
    }
    if let Some(popover) = card::card_el(state, scene, skin, cx) {
        board = board.child(popover);
    }
    board.into_any_element()
}

fn dash_layer(scene: &Scene) -> AnyElement {
    let dashes = scene
        .wires
        .iter()
        .filter(|wire| wire.phase == Phase::Next)
        .map(|wire| DashInk { pts: wire.pts.clone(), color: hue(EDGE_NEXT) })
        .collect();
    div().absolute().inset_0().child(dash_board(dashes, scene.width, scene.height)).into_any_element()
}

fn dot_stroke(scene: &Scene, index: usize) -> Option<Hsla> {
    let node = &scene.nodes[index];
    if node.kind != Kind::Task {
        return None;
    }
    let mut any = false;
    for wire in &scene.wires {
        if wire.from != index {
            continue;
        }
        any = true;
        if wire.phase == Phase::Live {
            return Some(mix(wire.color, 0.7));
        }
    }
    if !any {
        return None;
    }
    if node.status == Status::Done || node.status == Status::Skipped {
        Some(hue(EDGE))
    } else {
        Some(hue(EDGE_NEXT))
    }
}

fn ink_layer(scene: &Scene) -> AnyElement {
    let dots: Vec<DotInk> = Vec::new();
    let heads: Vec<HeadInk> = scene
        .wires
        .iter()
        .map(|wire| {
            let color = match wire.phase {
                Phase::Live => mix(wire.color, 0.7),
                Phase::Done => hue(EDGE),
                Phase::Next => hue(EDGE_NEXT),
            };
            HeadInk { tip: wire.tip, col: wire.col, color }
        })
        .collect();
    let w = scene.width;
    let h = scene.height;
    let card = hue(BOX);
    div()
        .absolute()
        .inset_0()
        .with_animation("hs-ink", Animation::new(Duration::from_millis(2000)), move |el, t| {
            el.child(ink_board(dots.clone(), heads.clone(), t, card, w, h))
        })
        .into_any_element()
}

fn wire_layers(state: &HandoffSwimlanesState, scene: &Scene, clean: bool) -> Vec<AnyElement> {
    let mut layers = Vec::new();
    let ease = ease_of(clean);
    for wire in &scene.wires {
        if wire.phase == Phase::Next {
            continue;
        }
        let pts = wire.pts.clone();
        let color = if wire.phase == Phase::Live { mix(wire.color, 0.7) } else { hue(EDGE) };
        let delay = 120 + wire.col as u64 * 70;
        let wave = state.waves[wire.index];
        let index = wire.index;
        let w = scene.width;
        let h = scene.height;
        layers.push(
            div()
                .absolute()
                .inset_0()
                .with_animations(format!("hs-wire-{index}-{wave}"), chain(delay, 520, ease), move |el, ix, t| {
                    let reveal = if delay > 0 && ix == 0 { 0. } else { t };
                    el.child(line_board(pts.clone(), reveal, color, w, h))
                })
                .into_any_element(),
        );
        if wire.phase != Phase::Live {
            continue;
        }
        let comet = wire.pts.clone();
        let light = hue(wire.color);
        let len = path_len(&wire.pts);
        let dur = (len * 6.).clamp(700., 1600.);
        let period = (dur + 700.).round();
        let lag = (wire.index % 3) as u64 * 300;
        let loops = state.loops;
        layers.push(
            div().absolute().inset_0().with_animations(
                format!("hs-light-{index}-{wave}-{loops}"),
                repeat_chain(lag, period as u64),
                move |el, ix, t| {
                    let travel = if lag > 0 && ix == 0 {
                        -1.
                    } else {
                        let local = t * period;
                        if local >= dur { -1. } else { ease_light(local / dur) }
                    };
                    if travel < 0. {
                        el
                    } else {
                        el.child(comet_board(comet.clone(), travel, light, w, h))
                    }
                },
            )
            .into_any_element(),
        );
    }
    layers
}
