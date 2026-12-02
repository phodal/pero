//! Mission Control — since you looked, the fleet, and what needs you.
//!
//! The gallery ticks every 50ms. Simulated time runs at 10×, so each tick
//! adds 500ms. A new done event lands every 2 simulated minutes while that
//! agent is still running. Clicks stop the script; the clock keeps moving.

macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
use std::sync::Arc;

use gpui_kit::*;

pub(super) use super::mission_control_board::mission_control_view;

const TICK_MS: u32 = 50;
const SIM_STEP: i64 = 500;
pub(crate) const MINUTE: i64 = 60_000;
pub(crate) const WINDOW: i64 = 45 * MINUTE;
const BEAT: i64 = 2 * MINUTE;
const KEEP: i64 = 46 * MINUTE;
pub(crate) const ROOT_W: f32 = 1000.;
pub(crate) const PANEL_W: f32 = 664.;
pub(crate) const MAIN_W: f32 = 312.;
pub(crate) const SUB_W: f32 = 272.;
pub(crate) const COL_GAP: f32 = 48.;
pub(crate) const LIST_GAP: f32 = 8.;
pub(crate) const KID_GAP: f32 = 10.;
pub(crate) const SIGMA: f32 = 0.022;
pub(crate) const SAMPLES: usize = 121;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Filter {
    All,
    Running,
    Needs,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    Running,
    Waiting,
    Done,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Done,
    Needs,
    Failed,
}

#[derive(Clone, Copy)]
pub(crate) enum Act {
    Approve,
    Reject,
    Retry,
    Dismiss,
}

#[derive(Clone, Copy)]
pub(crate) enum Logo {
    Claude,
    OpenAi,
    Gemini,
    Slack,
    Notion,
    Figma,
    HubSpot,
    Stripe,
    GitHub,
}

pub(crate) struct Node {
    pub name: &'static str,
    pub model: &'static str,
    pub face: Logo,
    pub tools: &'static [Logo],
    pub task: &'static str,
    pub ask: &'static str,
    pub err: &'static str,
    pub started: i64,
    pub ended: Option<i64>,
    pub parent: Option<u8>,
    pub kids: &'static [u8],
}

const NONE: [u8; 0] = [];
const LAUNCH_KIDS: [u8; 3] = [1, 2, 3];
const SUPPORT_KIDS: [u8; 1] = [5];
const SLACK_NOTION: [Logo; 2] = [Logo::Slack, Logo::Notion];
const NOTION: [Logo; 1] = [Logo::Notion];
const FIGMA: [Logo; 1] = [Logo::Figma];
const GITHUB: [Logo; 1] = [Logo::GitHub];
const HUB_SLACK: [Logo; 2] = [Logo::HubSpot, Logo::Slack];
const STRIPE: [Logo; 1] = [Logo::Stripe];
const STRIPE_GH: [Logo; 2] = [Logo::Stripe, Logo::GitHub];

const fn agent(
    name: &'static str, model: &'static str, face: Logo, tools: &'static [Logo], task: &'static str,
    ask: &'static str, err: &'static str, started: i64, ended: Option<i64>, parent: Option<u8>, kids: &'static [u8],
) -> Node {
    Node { name, model, face, tools, task, ask, err, started, ended, parent, kids }
}

pub(crate) const NODES: [Node; 7] = [
    agent("Launch lead", "Opus 5.5", Logo::Claude, &SLACK_NOTION, "Launch the new pricing page by Friday", "", "", -26 * MINUTE, None, None, &LAUNCH_KIDS),
    agent("Researcher", "Sonnet 5.5", Logo::Claude, &NOTION, "Compare the pricing of five competitors", "", "", -24 * MINUTE, Some(-9 * MINUTE), Some(0), &NONE),
    agent("Writer", "Sonnet 5.5", Logo::Claude, &FIGMA, "Write the copy for the three plans", "", "", -18 * MINUTE, None, Some(0), &NONE),
    agent("Release", "GPT-6 Sol", Logo::OpenAi, &GITHUB, "Merge the checkout fix", "All 212 tests are green – merge to main?", "", -14 * MINUTE, None, Some(0), &NONE),
    agent("Support lead", "Sonnet 5.5", Logo::Claude, &HUB_SLACK, "Answer the open tickets in the queue", "", "", -29 * MINUTE, None, None, &SUPPORT_KIDS),
    agent("Billing", "Sonnet 5.5", Logo::Claude, &STRIPE, "Refund $240 to Acme Corp", "", "Stripe declined the refund – the card on file expired", -21 * MINUTE, Some(-17 * MINUTE), Some(4), &NONE),
    agent("Ops", "Gemini 3.8 Flash", Logo::Gemini, &STRIPE_GH, "Rotate the API keys", "Rotate the Stripe keys in production now?", "", -11 * MINUTE, None, None, &NONE),
];

struct Beat {
    agent: u8,
    title: &'static str,
    detail: &'static str,
    count: Option<u32>,
}

const BEATS: [Beat; 3] = [
    Beat { agent: 4, title: "Answered support tickets", detail: "", count: Some(6) },
    Beat { agent: 2, title: "Drafted the plan copy", detail: "three plans", count: None },
    Beat { agent: 0, title: "Shared the launch plan", detail: "in #launch", count: None },
];

pub(crate) struct Ev {
    pub id: u32,
    pub agent: u8,
    pub at: i64,
    pub kind: Kind,
    pub title: &'static str,
    #[allow(dead_code)]
    pub detail: &'static str,
    pub count: Option<u32>,
    pub born: u32,
}

fn seed() -> Vec<Ev> {
    vec![
        Ev { id: 1, agent: 4, at: -40 * MINUTE, kind: Kind::Done, title: "Answered support tickets", detail: "first reply in 2 min", count: Some(38), born: 0 },
        Ev { id: 2, agent: 1, at: -9 * MINUTE, kind: Kind::Done, title: "Compared competitor pricing", detail: "5 companies", count: None, born: 0 },
        Ev { id: 3, agent: 6, at: -23 * MINUTE, kind: Kind::Done, title: "Synced the CRM", detail: "", count: Some(1312), born: 0 },
        Ev { id: 4, agent: 5, at: -17 * MINUTE, kind: Kind::Failed, title: "Refund to Acme Corp", detail: "card on file expired", count: None, born: 0 },
        Ev { id: 5, agent: 3, at: -14 * MINUTE, kind: Kind::Needs, title: "Merge the checkout fix", detail: "all 212 tests green", count: None, born: 0 },
        Ev { id: 6, agent: 2, at: -36 * MINUTE, kind: Kind::Done, title: "Drafted the plan names", detail: "", count: Some(3), born: 0 },
        Ev { id: 7, agent: 6, at: -11 * MINUTE, kind: Kind::Needs, title: "Rotate the API keys", detail: "production", count: None, born: 0 },
    ]
}

pub(super) struct MissionControlState {
    pub(super) auto: bool,
    pub(crate) ms: u32,
    pub(crate) sim: i64,
    pub(crate) filter: Filter,
    pub(crate) open: Option<u8>,
    pub(crate) goal: Option<u8>,
    pub(crate) shown: Option<u8>,
    pub(crate) leaving: bool,
    pub(crate) phase: u32,
    leave_for: u32,
    pub(crate) pop: Option<u8>,
    pub(crate) pop_at: u32,
    pub(crate) inbox: Option<u8>,
    pub(crate) inbox_shut: bool,
    pub(crate) inbox_at: u32,
    pub(crate) hover: Option<u8>,
    pub(crate) hover_ev: Option<u32>,
    pub(crate) hover_at: u32,
    pub(crate) status: [Status; 7],
    pub(crate) cost: [f32; 7],
    pub(crate) rejected: [bool; 7],
    pub(crate) events: Vec<Ev>,
    next_id: u32,
    beat: u32,
}

impl MissionControlState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            ms: 0,
            sim: 0,
            filter: Filter::All,
            open: Some(0),
            goal: Some(0),
            shown: Some(0),
            leaving: false,
            phase: 0,
            leave_for: 0,
            pop: None,
            pop_at: 0,
            inbox: None,
            inbox_shut: false,
            inbox_at: 0,
            hover: None,
            hover_ev: None,
            hover_at: 0,
            status: [
                Status::Running,
                Status::Done,
                Status::Running,
                Status::Waiting,
                Status::Running,
                Status::Failed,
                Status::Waiting,
            ],
            cost: [1.42, 0.18, 0.21, 0.34, 0.96, 0.06, 0.05],
            rejected: [false; 7],
            events: seed(),
            next_id: 8,
            beat: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.ms = self.ms.saturating_add(TICK_MS);
        self.sim = self.sim.saturating_add(SIM_STEP);
        if self.leaving && self.ms.saturating_sub(self.phase) >= self.leave_for {
            self.shown = self.goal;
            self.leaving = false;
            self.phase = self.ms;
        }
        if self.inbox_shut && self.ms.saturating_sub(self.inbox_at) >= 460 {
            self.inbox = None;
            self.inbox_shut = false;
        }
        self.sync_open();
        if !self.auto {
            return;
        }
        let due = (self.sim / BEAT) as u32;
        while self.beat < due {
            self.fire(self.beat);
            self.beat += 1;
        }
    }

    fn fire(&mut self, n: u32) {
        let beat = &BEATS[(n as usize) % BEATS.len()];
        if self.status[beat.agent as usize] != Status::Running {
            return;
        }
        self.cost[beat.agent as usize] += 0.04;
        let at = (n as i64 + 1) * BEAT;
        self.events.retain(|ev| ev.at > at - KEEP);
        self.events.push(Ev {
            id: self.next_id,
            agent: beat.agent,
            at,
            kind: Kind::Done,
            title: beat.title,
            detail: beat.detail,
            count: beat.count,
            born: self.ms,
        });
        self.next_id += 1;
    }

    fn sync_open(&mut self) {
        let target = self.hover.map(root_of).or(self.open);
        if target == self.goal {
            return;
        }
        self.goal = target;
        self.pop = None;
        if target == self.shown {
            self.leaving = false;
            return;
        }
        let kids = self.shown.map(|id| visible_kids(self, id).len()).unwrap_or(0);
        if kids == 0 {
            self.shown = target;
            self.leaving = false;
            self.phase = self.ms;
            return;
        }
        self.leaving = true;
        self.phase = self.ms;
        let extra = (kids - 1).min(8) as u32 * 50;
        self.leave_for = 220 + extra + 40;
    }

    pub(crate) fn pick(&mut self, i: u8) {
        self.auto = false;
        self.open = if self.open == Some(i) { None } else { Some(i) };
        self.sync_open();
    }

    pub(crate) fn point(&mut self, agent: Option<u8>, ev: Option<u32>) {
        if self.hover == agent && self.hover_ev == ev {
            return;
        }
        if self.hover_ev != ev {
            self.hover_at = self.ms;
        }
        self.hover = agent;
        self.hover_ev = ev;
        self.sync_open();
    }

    pub(crate) fn toggle_pop(&mut self, i: u8) {
        self.auto = false;
        if self.pop == Some(i) {
            self.pop = None;
        } else {
            self.pop = Some(i);
            self.pop_at = self.ms;
        }
    }

    pub(crate) fn toggle_inbox(&mut self, i: u8) {
        self.auto = false;
        if self.inbox == Some(i) && !self.inbox_shut {
            self.inbox_shut = true;
            self.inbox_at = self.ms;
        } else {
            self.inbox = Some(i);
            self.inbox_shut = false;
            self.inbox_at = self.ms;
        }
    }

    pub(crate) fn act(&mut self, i: u8, act: Act) {
        self.auto = false;
        self.pop = None;
        match act {
            Act::Approve | Act::Retry => {
                self.status[i as usize] = Status::Running;
                self.rejected[i as usize] = false;
            }
            Act::Reject => {
                self.status[i as usize] = Status::Failed;
                self.rejected[i as usize] = true;
            }
            Act::Dismiss => {
                self.status[i as usize] = Status::Done;
                self.rejected[i as usize] = false;
            }
        }
        if self.inbox == Some(i) {
            self.inbox_shut = true;
            self.inbox_at = self.ms;
        }
    }

    pub(crate) fn set_filter(&mut self, filter: Filter) {
        self.auto = false;
        self.filter = filter;
    }
}

pub(crate) fn node(i: u8) -> &'static Node {
    &NODES[i as usize]
}

pub(crate) fn root_of(i: u8) -> u8 {
    let mut c = i;
    while let Some(p) = NODES[c as usize].parent {
        c = p;
    }
    c
}

pub(crate) fn on_path(i: u8, hover: u8) -> bool {
    let mut c = hover;
    loop {
        if c == i {
            return true;
        }
        match NODES[c as usize].parent {
            Some(p) => c = p,
            None => return false,
        }
    }
}

pub(crate) fn self_ok(status: Status, filter: Filter) -> bool {
    match filter {
        Filter::All => true,
        Filter::Running => status == Status::Running,
        Filter::Needs => matches!(status, Status::Waiting | Status::Failed),
        Filter::Failed => status == Status::Failed,
    }
}

fn kept(state: &MissionControlState, i: u8) -> bool {
    self_ok(state.status[i as usize], state.filter)
        || NODES[i as usize].kids.iter().any(|&k| kept(state, k))
}

pub(crate) fn visible_kids(state: &MissionControlState, i: u8) -> Vec<u8> {
    NODES[i as usize] .kids .iter() .copied() .filter(|&k| kept(state, k)) .collect()
}

pub(crate) fn visible_roots(state: &MissionControlState) -> Vec<u8> {
    [0, 4, 6].into_iter().filter(|&i| kept(state, i)).collect()
}

fn walk(state: &MissionControlState, i: u8, out: &mut Vec<u8>) {
    out.push(i);
    for kid in visible_kids(state, i) {
        walk(state, kid, out);
    }
}

pub(crate) fn flat_visible(state: &MissionControlState) -> Vec<u8> {
    let mut out = Vec::new();
    for root in visible_roots(state) {
        walk(state, root, &mut out);
    }
    out
}

pub(crate) fn tally(state: &MissionControlState, filter: Filter) -> usize {
    (0..7).filter(|&i| self_ok(state.status[i], filter)).count()
}

pub(crate) fn tree_cost(state: &MissionControlState, i: u8) -> f32 {
    state.cost[i as usize]
        + visible_kids(state, i) .iter() .map(|&k| tree_cost(state, k)) .sum::<f32>()
}

pub(crate) fn shown_kind(state: &MissionControlState, ev: &Ev) -> Kind {
    let status = state.status[ev.agent as usize];
    if matches!(ev.kind, Kind::Needs | Kind::Failed)
        && !matches!(status, Status::Waiting | Status::Failed)
    {
        Kind::Done
    } else {
        ev.kind
    }
}

pub(crate) fn blame(state: &MissionControlState, i: u8) -> &'static str {
    match state.status[i as usize] {
        Status::Waiting => NODES[i as usize].ask,
        Status::Failed if state.rejected[i as usize] => "You rejected the request",
        Status::Failed => NODES[i as usize].err,
        _ => "",
    }
}

pub(crate) fn say(state: &MissionControlState, kids: &[u8]) -> String {
    if kids.is_empty() {
        return "No sub-agents".into();
    }
    let n = |status: Status| {
        kids.iter() .filter(|&&i| state.status[i as usize] == status) .count()
    };
    if n(Status::Waiting) > 0 {
        return format!("{} needs you", n(Status::Waiting));
    }
    if n(Status::Failed) > 0 {
        return format!("{} failed", n(Status::Failed));
    }
    if n(Status::Running) > 0 {
        return format!("{}/{} running", n(Status::Running), kids.len());
    }
    if n(Status::Done) == kids.len() {
        return if kids.len() == 1 {
            "Done".into()
        } else {
            format!("All {} done", kids.len())
        };
    }
    if kids.len() == 1 {
        "1 sub-agent".into()
    } else {
        format!("{} sub-agents", kids.len())
    }
}

pub(crate) fn ring_ratio(state: &MissionControlState, i: u8) -> Option<f32> {
    let kids = visible_kids(state, i);
    if kids.is_empty() {
        return None;
    }
    let done = kids .iter() .filter(|&&k| matches!(state.status[k as usize], Status::Done | Status::Failed)) .count();
    Some(done as f32 / kids.len() as f32)
}

pub(crate) struct Summary {
    pub head: String,
    pub running: Option<String>,
    pub needs: Option<String>,
    pub cost: String,
    pub live: bool,
}

pub(crate) fn summary(state: &MissionControlState) -> Summary {
    let roots = visible_roots(state);
    let flat = flat_visible(state);
    let subs = flat.len().saturating_sub(roots.len());
    let head = match (roots.len(), subs) {
        (1, 0) => "1 agent".into(),
        (1, 1) => "1 agent / 1 sub-agent".into(),
        (1, n) => format!("1 agent / {n} sub-agents"),
        (n, 0) => format!("{n} agents"),
        (n, 1) => format!("{n} agents / 1 sub-agent"),
        (n, s) => format!("{n} agents / {s} sub-agents"),
    };
    let running = flat .iter() .filter(|&&i| state.status[i as usize] == Status::Running) .count();
    let needs = flat .iter() .filter(|&&i| state.status[i as usize] == Status::Waiting) .count();
    let cost: f32 = roots.iter().map(|&i| tree_cost(state, i)).sum();
    Summary {
        head,
        running: (running > 0).then(|| format!("{running} running")),
        needs: (needs > 0).then(|| format!("{needs} needs you")),
        cost: money(cost),
        live: running > 0,
    }
}

pub(crate) fn money(v: f32) -> String {
    if v < 0. {
        return format!("-{}", money(-v));
    }
    if v > 0. && v < 0.005 {
        return "<$0.01".into();
    }
    if v < 10. {
        format!("${v:.2}")
    } else {
        format!("${}", v.round() as i64)
    }
}

fn fmt_dur(secs: i64) -> String {
    if secs < 60 {
        return format!("{secs}s");
    }
    let n = secs / 60;
    if n < 60 {
        return format!("{n}m {:02}s", secs % 60);
    }
    let r = n / 60;
    if r < 24 {
        return format!("{r}h {:02}m", n % 60);
    }
    format!("{}d {}h", r / 24, r % 24)
}

pub(crate) fn fleet_time(state: &MissionControlState, i: u8) -> String {
    let node = &NODES[i as usize];
    let until = if let Some(end) = node.ended {
        end
    } else if matches!(state.status[i as usize], Status::Running | Status::Waiting) {
        state.sim
    } else {
        node.started
    };
    let secs = ((until - node.started).max(0) as f64 / 1000.).round() as i64;
    fmt_dur(secs)
}

pub(crate) fn inbox_time(state: &MissionControlState, i: u8) -> String {
    let secs = (state.sim - NODES[i as usize].started).max(0) / 1000;
    fmt_dur(secs)
}

pub(crate) fn clock_at(at: i64) -> String {
    let mins = (9 * 60 + at.div_euclid(MINUTE)).rem_euclid(24 * 60);
    let h = mins / 60;
    let m = (mins % 60) as u32;
    let (h12, ap) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    format!("{h12}:{m:02} {ap}")
}

pub(crate) fn window_pill(state: &MissionControlState) -> String {
    let _ = state;
    let n = (WINDOW as f64 / MINUTE as f64).round() as i64;
    format!("{n}m")
}

pub(crate) fn status_word(status: Status) -> &'static str {
    match status {
        Status::Running => "Running",
        Status::Waiting => "Needs you",
        Status::Done => "Done",
        Status::Failed => "Failed",
    }
}

pub(crate) fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
}

pub(crate) fn child_in(state: &MissionControlState, index: usize, kids: usize) -> f32 {
    let elapsed = state.ms.saturating_sub(state.phase);
    if state.leaving {
        let delay = (kids.saturating_sub(1 + index)).min(8) as u32 * 50;
        1. - ease(elapsed.saturating_sub(delay) as f32 / 220.)
    } else {
        let delay = 90 + (index as u32).min(8) * 50;
        ease(elapsed.saturating_sub(delay) as f32 / 360.)
    }
}

pub(crate) fn link_in(state: &MissionControlState, index: usize, kids: usize) -> f32 {
    let elapsed = state.ms.saturating_sub(state.phase);
    if state.leaving {
        let delay = (kids.saturating_sub(1 + index)).min(8) as u32 * 50;
        1. - ease(elapsed.saturating_sub(delay) as f32 / 220.)
    } else {
        let delay = 90 + (index as u32).min(8) * 50;
        ease(elapsed.saturating_sub(delay) as f32 / 420.)
    }
}

pub(crate) fn pop_in(state: &MissionControlState) -> f32 {
    ease(state.ms.saturating_sub(state.pop_at) as f32 / 220.)
}

pub(crate) fn fold_in(state: &MissionControlState) -> f32 {
    let t = ease(state.ms.saturating_sub(state.inbox_at) as f32 / 460.);
    if state.inbox_shut { 1. - t } else { t }
}

pub(crate) fn dot_in(born: u32, ms: u32) -> f32 {
    if born == 0 {
        1.
    } else {
        ease(ms.saturating_sub(born) as f32 / 360.)
    }
}

pub(crate) fn tip_in(state: &MissionControlState) -> f32 {
    ease(state.ms.saturating_sub(state.hover_at) as f32 / 140.)
}

pub(crate) fn spin_phase(ms: u32) -> f32 {
    (ms % 900) as f32 / 900.
}

pub(crate) fn shine(color: Hsla, ms: u32, live: bool) -> Hsla {
    if !live {
        return color;
    }
    let t = (ms % 1100) as f32 / 1100.;
    let wave = (t * std::f32::consts::TAU).sin() * 0.5 + 0.5;
    color.opacity(0.72 + 0.28 * wave)
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(crate) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)) .blur_radius(px(blur)) .spread_radius(px(spread))
}

pub(crate) fn chip_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 1., 2., 0., 0x0000000f)]
    } else {
        vec![shade(0., 0., 0., 1., 0xe6e6e6ff), shade(0., 1., 2., 0., 0x0000000d)]
    }
}

pub(crate) fn stroke_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 1., 0x00000014), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}

pub(crate) fn mark_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        card_shadow(true)
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000f)]
    }
}

pub(crate) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000000f),
            shade(0., 1., 1., -1., 0x0000001a),
            shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        stroke_shadow(false)
    }
}

pub(crate) fn lift_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x0000001a), shade(0., 2., 6., -2., 0x0000001f)]
    } else {
        vec![shade(0., 0., 0., 1., 0xe0e0e0ff), shade(0., 4., 12., -4., 0x0000001a)]
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Skin {
    pub clean: bool,
    pub ink: Hsla,
    pub strong: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub track: Hsla,
    pub card: Hsla,
    pub soft: Hsla,
    pub lane: Hsla,
    pub accent: Hsla,
    pub link: Hsla,
    pub link_muted: Hsla,
    pub grid: Hsla,
    pub curve: Hsla,
    pub area: Hsla,
    pub dot: Hsla,
    pub dot_needs: Hsla,
    pub dot_failed: Hsla,
    pub cursor: Hsla,
    pub tip_bg: Hsla,
    pub tip_fg: Hsla,
    pub brand_bg: Hsla,
    pub brand_fg: Hsla,
    pub ok_bg: Hsla,
    pub ok_fg: Hsla,
    pub warn_bg: Hsla,
    pub warn_fg: Hsla,
    pub danger_bg: Hsla,
    pub danger_fg: Hsla,
    pub solid: Hsla,
    pub on_solid: Hsla,
    pub amber: Hsla,
    pub chip: Hsla,
}

pub(crate) fn skin(clean: bool) -> Skin {
    let h = hue;
    if clean {
        Skin {
            clean: true, ink: h(0x000000e0), strong: h(0x000000ff), text: h(0x0000009c), muted: h(0x00000073),
            faint: h(0x00000045), line: h(0x0000000f), track: h(0x0000000d), card: h(0xffffffff), soft: h(0x0000000d),
            lane: h(0xf4f4f5ff), accent: h(0x0060e2c3), link: h(0x83c7feff), link_muted: h(0x0000001f), grid: h(0x0000000b),
            curve: h(0x0000006b), area: h(0x00000012), dot: h(0x0000008c), dot_needs: h(0xf28a2eff), dot_failed: h(0xf04438ff),
            cursor: h(0x00000038), tip_bg: h(0x18181bff), tip_fg: h(0xfafafaff), brand_bg: h(0x008ff519), brand_fg: h(0x006dcbf2),
            ok_bg: h(0x00a43319), ok_fg: h(0x007d2ee0), warn_bg: h(0xff9c0029), warn_fg: h(0xb25e00ff), danger_bg: h(0xf52b0018),
            danger_fg: h(0xd72400da), solid: h(0x000000e0), on_solid: h(0xfcfcfcff), amber: h(0xe8b000ff), chip: h(0x0000000f),
        }
    } else {
        Skin {
            clean: false, ink: h(0x171717ff), strong: h(0x171717ff), text: h(0x6b6b6bff), muted: h(0x8a8a8aff),
            faint: h(0xb5b5b5ff), line: h(0xecececff), track: h(0xf0f0f0ff), card: h(0xffffffff), soft: h(0xf4f4f4ff),
            lane: h(0xf0f0f0ff), accent: h(0x4fb0feff), link: h(0x83c7feff), link_muted: h(0xd6d6d6ff), grid: h(0xf0f0f0ff),
            curve: h(0x8a8a8aff), area: h(0x1717170f), dot: h(0x525252ff), dot_needs: h(0xe6730eff), dot_failed: h(0xb25e00ff),
            cursor: h(0xd4d4d4ff), tip_bg: h(0x171717ff), tip_fg: h(0xfafafaff), brand_bg: h(0xeaf1ffff), brand_fg: h(0x2456d6ff),
            ok_bg: h(0xe6f6edff), ok_fg: h(0x1e8a4fff), warn_bg: h(0xfff1e0ff), warn_fg: h(0xb25e00ff), danger_bg: h(0xfdeceaff),
            danger_fg: h(0xc4320aff), solid: h(0x171717ff), on_solid: h(0xffffffff), amber: h(0xe8b000ff), chip: h(0xf5f5f5ff),
        }
    }
}

pub(crate) fn card_h(clean: bool) -> f32 {
    if clean { 96. } else { 112. }
}

pub(crate) fn elbow_pts(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<(f32, f32)> {
    let dy = y1 - y0;
    if dy.abs() < 1. {
        return vec![(x0, y0), (x1, y1)];
    }
    let mid = ((x0 + x1) * 0.5).round();
    let r = (dy.abs() * 0.5).min((x1 - x0).abs() * 0.25).min(8.).max(0.);
    let s = dy.signum();
    let mut pts = Vec::with_capacity(12);
    pts.push((x0, y0));
    pts.push((mid - r, y0));
    bend(&mut pts, mid - r, y0, mid, y0, mid, y0 + s * r);
    pts.push((mid, y1 - s * r));
    bend(&mut pts, mid, y1 - s * r, mid, y1, mid + r, y1);
    pts.push((x1, y1));
    pts
}

fn bend(pts: &mut Vec<(f32, f32)>, x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) {
    for i in 1..=4 {
        let t = i as f32 / 4.;
        let u = 1. - t;
        pts.push((u * u * x0 + 2. * u * t * cx + t * t * x1, u * u * y0 + 2. * u * t * cy + t * t * y1));
    }
}

pub(crate) fn stack_h(clean: bool, sub: bool) -> f32 {
    let line = if clean { 16. } else { 17. };
    if sub { 20. + line } else { 56. + line }
}

pub(crate) struct Branch {
    pub top: f32,
    pub body: f32,
    pub index: usize,
    pub kids: Vec<u8>,
}

pub(crate) fn branch(state: &MissionControlState, h: f32, empty_h: f32) -> Option<Branch> {
    let roots = visible_roots(state);
    let shown = state.shown?;
    let index = roots.iter().position(|&id| id == shown)?;
    let kids = visible_kids(state, shown);
    let n = roots.len().max(1) as f32;
    let list = n * h + (n - 1.) * LIST_GAP;
    let branch_h = if kids.is_empty() {
        empty_h
    } else {
        kids.len() as f32 * h + (kids.len().saturating_sub(1) as f32) * KID_GAP
    };
    let card = index as f32 * (h + LIST_GAP);
    let top = (card + h / 2. - branch_h / 2.).clamp(0., (list - branch_h).max(0.));
    Some(Branch {
        top,
        body: list.max(top + branch_h),
        index,
        kids,
    })
}
}
