//! Agent Monitor preview. One card follows the affectUI demo: a release run,
//! then a support run, with the live clock, cost, strip, and both looks.
use super::agent_monitor_marks::{mark, mark_w, owns_color, Mark};
use super::gallery::Gallery;
use crate::look::Look;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Read,
    Search,
    Edit,
    Run,
    Web,
}
#[derive(Clone, Copy)]
struct Fail {
    error: &'static str,
    label: &'static str,
    detail: &'static str,
}
#[derive(Clone, Copy)]
struct Work {
    kind: Kind,
    logo: Option<Mark>,
    tool: &'static str,
    doing: &'static str,
    did: &'static str,
    ms: f32,
    detail: &'static str,
    output: Option<&'static str>,
    fail: Option<Fail>,
}
#[derive(Clone, Copy)]
enum Phase {
    Work(Work),
    Ask {
        title: &'static str,
        command: &'static str,
        icon: Mark,
    },
}
struct Scenario {
    name: &'static str,
    role: &'static str,
    mark: Mark,
    rate: f32,
    note: &'static str,
    phases: &'static [Phase],
}
const fn work(
    kind: Kind,
    logo: Option<Mark>,
    tool: &'static str,
    doing: &'static str,
    did: &'static str,
    ms: f32,
    detail: &'static str,
    output: Option<&'static str>,
    fail: Option<Fail>,
) -> Phase {
    Phase::Work(Work {
        kind,
        logo,
        tool,
        doing,
        did,
        ms,
        detail,
        output,
        fail,
    })
}
const RELEASE: &[Phase] = &[
    work(
        Kind::Read,
        Some(Mark::Linear),
        "Linear",
        "Collecting the v3.2 issues",
        "Collected 14 issues",
        1700.,
        "Everything closed in the v3.2 cycle – 9 features and 5 fixes, 2 left for v3.3.",
        Some("cycle:v3.2 status:done"),
        None,
    ),
    work(
        Kind::Search,
        Some(Mark::GitHub),
        "GitHub",
        "Comparing v3.1…main",
        "Compared 38 commits",
        2300.,
        "38 commits from 6 people since the v3.1 tag, each matched to one of the issues.",
        Some("git log v3.1..main --oneline"),
        None,
    ),
    work(
        Kind::Edit,
        Some(Mark::Notion),
        "Notion",
        "Drafting the release notes",
        "Drafted the release notes",
        2800.,
        "Grouped by area and written for people who skim – the two breaking changes up top.",
        Some("Releases / v3.2"),
        None,
    ),
    work(
        Kind::Run,
        None,
        "Terminal",
        "Building the preview",
        "Built the preview in 41s",
        2600.,
        "Built without warnings and checked the three busiest routes on the preview.",
        Some("npm run build && npm run smoke"),
        None,
    ),
    Phase::Ask {
        title: "Ready to ship",
        command: "gh release create v3.2.0 --latest",
        icon: Mark::GitHub,
    },
    work(
        Kind::Run,
        Some(Mark::GitHub),
        "GitHub",
        "Publishing v3.2.0",
        "Published v3.2.0",
        1600.,
        "Tagged main and published the release with the notes attached.",
        Some("gh release create v3.2.0 --latest"),
        None,
    ),
    work(
        Kind::Web,
        Some(Mark::Slack),
        "Slack",
        "Announcing in #releases",
        "Announced in #releases",
        1300.,
        "Posted the highlights and a link to the notes, and pinned it.",
        Some("#releases"),
        None,
    ),
];
const SUPPORT: &[Phase] = &[
    work(
        Kind::Read,
        Some(Mark::Slack),
        "Slack",
        "Reading the customer thread",
        "Read the customer thread",
        1900.,
        "12 messages – the customer was charged twice for a single order.",
        Some("#support › Maria Lopez"),
        None,
    ),
    work(
        Kind::Search,
        Some(Mark::Notion),
        "Notion",
        "Looking up the refund policy",
        "Found the refund policy",
        2000.,
        "Double charges are refunded in full, no approval needed.",
        Some("Policies / Refunds"),
        None,
    ),
    work(
        Kind::Read,
        Some(Mark::Drive),
        "Google Drive",
        "Checking the orders sheet",
        "Matched order #20931",
        2100.,
        "Order #20931 shows two charges of $129 a minute apart.",
        Some("Orders 2026 › October"),
        Some(Fail {
            error: "The orders sheet is locked",
            label: "Orders sheet was locked",
            detail:
                "Someone else had the sheet open for editing – it tried again a few seconds later.",
        }),
    ),
    work(
        Kind::Edit,
        None,
        "",
        "Writing the reply",
        "Wrote the reply",
        2700.,
        "A short apology, the refund of $129 and when it lands – 3 to 5 days.",
        None,
        None,
    ),
    work(
        Kind::Web,
        Some(Mark::Linear),
        "Linear",
        "Closing SUP-4821",
        "Closed SUP-4821",
        1200.,
        "Linked the refund to the ticket and closed it.",
        Some("SUP-4821"),
        None,
    ),
];
const RUNS: [Scenario; 2] = [
    Scenario {
        name: "Claude Opus 5.5",
        role: "Release agent · web-app v3.2",
        mark: Mark::Claude,
        rate: 0.0058,
        note: "v3.2.0 is live · 14 changes",
        phases: RELEASE,
    },
    Scenario {
        name: "GPT-5",
        role: "Support agent · ticket #4821",
        mark: Mark::OpenAi,
        rate: 0.0036,
        note: "Refund sent · ticket closed",
        phases: SUPPORT,
    },
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Running,
    Waiting,
    Paused,
    Failed,
    Finished,
    Cancelled,
    Idle,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum StepState {
    Queued,
    Running,
    Done,
    Failed,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ctrl {
    None,
    Answer,
    Retry,
    Steer,
}
#[derive(Clone, Copy, PartialEq)]
enum WellSnap {
    Idle,
    Task {
        label: &'static str,
        mark: Mark,
    },
    Ask {
        title: &'static str,
        command: &'static str,
        mark: Mark,
    },
    Paused {
        label: &'static str,
    },
    Finished {
        ms: f32,
        note: &'static str,
    },
    Failed {
        error: &'static str,
    },
    Cancelled {
        ms: f32,
    },
}
#[derive(Clone, Copy)]
struct Live {
    key: u32,
    phase: u8,
    tool: &'static str,
    mark: Mark,
    label: &'static str,
    detail: &'static str,
    output: Option<&'static str>,
    state: StepState,
    since: f32,
    took: f32,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    Allow,
    Decline,
    Pause,
    Cancel,
    Retry,
    Log,
    Fold,
    Open,
    Close,
}
pub(super) struct AgentMonitorState {
    pub(super) auto: bool,
    run: usize,
    phase: usize,
    mode: Mode,
    prev_mode: Mode,
    mode_at: f32,
    mode_gen: u32,
    now: f32,
    fx: f32,
    since: f32,
    until: f32,
    phase_at: f32,
    cost: f32,
    hold_until: f32,
    tripped: bool,
    steps: Vec<Live>,
    error: &'static str,
    folded: bool,
    fold_gen: u32,
    open: Option<u32>,
    open_bar: bool,
    hot: Option<u32>,
    hot_until: f32,
    tool_hot: Option<u8>,
    tool_until: f32,
    seq: u32,
    epoch: u32,
    well: WellSnap,
    prev_well: WellSnap,
    well_at: f32,
    well_gen: u32,
    ctrl: Ctrl,
    prev_ctrl: Ctrl,
    ctrl_at: f32,
    ctrl_gen: u32,
    list_n: u32,
    list_from: u32,
    list_at: f32,
    list_gen: u32,
}
impl AgentMonitorState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            run: 0,
            phase: 0,
            mode: Mode::Idle,
            prev_mode: Mode::Idle,
            mode_at: 0.,
            mode_gen: 0,
            now: 0.,
            fx: 0.,
            since: 0.,
            until: 0.,
            phase_at: 0.,
            cost: 0.,
            hold_until: 0.,
            tripped: false,
            steps: Vec::new(),
            error: "",
            folded: false,
            fold_gen: 0,
            open: None,
            open_bar: false,
            hot: None,
            hot_until: 0.,
            tool_hot: None,
            tool_until: 0.,
            seq: 1,
            epoch: 0,
            well: WellSnap::Idle,
            prev_well: WellSnap::Idle,
            well_at: 0.,
            well_gen: 0,
            ctrl: Ctrl::None,
            prev_ctrl: Ctrl::None,
            ctrl_at: 0.,
            ctrl_gen: 0,
            list_n: 0,
            list_from: 0,
            list_at: 0.,
            list_gen: 0,
        };
        state.begin();
        state.prev_mode = state.mode;
        state.prev_well = state.well;
        state.prev_ctrl = state.ctrl;
        state.mode_at = -1_000.;
        state.well_at = -1_000.;
        state.ctrl_at = -1_000.;
        state
    }
    pub(super) fn tick(&mut self) {
        self.fx += 50.;
        self.release_hover();
        if !self.auto || self.mode == Mode::Paused {
            return;
        }
        self.now += 50.;
        let rate = RUNS[self.run].rate;
        match self.mode {
            Mode::Running => self.cost += rate * 0.05,
            Mode::Waiting => self.cost += rate * 0.05 * 0.15,
            _ => {}
        }
        match self.mode {
            Mode::Running => self.tick_run(),
            Mode::Waiting => {
                if self.now >= self.hold_until {
                    self.enter(self.phase + 1);
                }
            }
            Mode::Failed => {
                if self.now >= self.hold_until {
                    self.enter(self.phase);
                }
            }
            Mode::Finished | Mode::Cancelled => {
                if self.now >= self.hold_until {
                    self.steps.clear();
                    self.cost = 0.;
                    self.error = "";
                    self.set_mode(Mode::Idle);
                    self.hold_until = self.now + 2400.;
                    self.touch();
                }
            }
            Mode::Idle => {
                if self.hold_until > 0. && self.now >= self.hold_until {
                    self.hold_until = 0.;
                    self.run ^= 1;
                    self.begin();
                }
            }
            Mode::Paused => {}
        }
    }
    fn tick_run(&mut self) {
        let Some(Phase::Work(work)) = RUNS[self.run].phases.get(self.phase).copied() else {
            return;
        };
        if self.now - self.phase_at < work.ms {
            return;
        }
        if let Some(fail) = work.fail {
            if !self.tripped {
                self.tripped = true;
                self.settle(StepState::Failed, fail.label, Some(fail.detail));
                self.error = fail.error;
                self.set_mode(Mode::Failed);
                self.hold_until = self.now + 4000.;
                self.touch();
                return;
            }
        }
        self.settle(StepState::Done, work.did, None);
        let phase = self.phase as u8;
        self.steps
            .retain(|step| !(step.state == StepState::Queued && step.phase == phase));
        self.enter(self.phase + 1);
    }
    fn settle(&mut self, state: StepState, label: &'static str, detail: Option<&'static str>) {
        if let Some(step) = self
            .steps
            .iter_mut()
            .find(|step| step.state == StepState::Running)
        {
            step.took = (self.now - step.since).max(0.);
            step.state = state;
            step.label = label;
            if let Some(detail) = detail {
                step.detail = detail;
            }
        }
    }
    fn begin(&mut self) {
        self.tripped = false;
        self.cost = 0.;
        self.error = "";
        self.since = self.now;
        self.until = self.now;
        self.epoch = self.epoch.wrapping_add(1);
        self.steps.clear();
        for (index, phase) in RUNS[self.run].phases.iter().enumerate() {
            if let Phase::Work(work) = phase {
                let step = self.spawn(index as u8, work, StepState::Queued);
                self.steps.push(step);
            }
        }
        self.enter(0);
    }
    fn enter(&mut self, index: usize) {
        self.phase = index;
        self.phase_at = self.now;
        match RUNS[self.run].phases.get(index).copied() {
            None => {
                for step in &mut self.steps {
                    if step.state == StepState::Running {
                        step.took = (self.now - step.since).max(0.);
                        step.state = StepState::Done;
                    }
                }
                self.until = self.now;
                self.set_mode(Mode::Finished);
                self.hold_until = self.now + 5200.;
                self.touch();
            }
            Some(Phase::Ask { .. }) => {
                self.set_mode(Mode::Waiting);
                self.hold_until = self.now + 6500.;
                self.touch();
            }
            Some(Phase::Work(work)) => {
                let phase = index as u8;
                let running = self.spawn(phase, &work, StepState::Running);
                let mut next = Vec::new();
                for step in self.steps.iter().copied() {
                    if step.state == StepState::Done || step.state == StepState::Failed {
                        next.push(step);
                    }
                }
                next.push(running);
                for step in self.steps.iter().copied() {
                    if step.state == StepState::Queued && step.phase != phase {
                        next.push(step);
                    }
                }
                self.steps = next;
                self.error = "";
                self.set_mode(Mode::Running);
                self.touch();
            }
        }
    }
    fn spawn(&mut self, phase: u8, work: &Work, state: StepState) -> Live {
        let key = self.seq;
        self.seq = self.seq.wrapping_add(1);
        Live {
            key,
            phase,
            tool: if work.tool.is_empty() {
                kind_name(work.kind)
            } else {
                work.tool
            },
            mark: work.logo.unwrap_or(kind_mark(work.kind)),
            label: work.doing,
            detail: work.detail,
            output: work.output,
            state,
            since: self.now,
            took: 0.,
        }
    }
    fn allow(&mut self) {
        if self.mode == Mode::Waiting {
            self.auto = false;
            self.enter(self.phase + 1);
        }
    }
    fn decline(&mut self) {
        if self.mode != Mode::Waiting {
            return;
        }
        self.auto = false;
        self.until = self.now;
        self.set_mode(Mode::Cancelled);
        self.hold_until = self.now + 4000.;
        self.touch();
    }
    fn pause_or_resume(&mut self) {
        if self.mode == Mode::Running {
            self.auto = false;
            self.set_mode(Mode::Paused);
            self.touch();
        } else if self.mode == Mode::Paused {
            self.auto = false;
            self.set_mode(Mode::Running);
            self.touch();
        }
    }
    fn cancel(&mut self) {
        if !matches!(self.mode, Mode::Running | Mode::Paused | Mode::Waiting) {
            return;
        }
        self.auto = false;
        for step in &mut self.steps {
            if step.state == StepState::Running {
                step.took = (self.now - step.since).max(0.);
                step.state = StepState::Done;
            }
        }
        self.steps.retain(|step| step.state != StepState::Queued);
        self.until = self.now;
        self.set_mode(Mode::Cancelled);
        self.hold_until = self.now + 4000.;
        self.touch();
    }
    fn retry(&mut self) {
        if self.mode == Mode::Failed {
            self.auto = false;
            self.enter(self.phase);
        }
    }
    fn set_mode(&mut self, mode: Mode) {
        if mode == self.mode {
            return;
        }
        self.prev_mode = self.mode;
        self.mode = mode;
        self.mode_at = self.fx;
        self.mode_gen += 1;
        let ctrl = ctrl_of(mode);
        if ctrl != self.ctrl {
            self.prev_ctrl = self.ctrl;
            self.ctrl = ctrl;
            self.ctrl_at = self.fx;
            self.ctrl_gen += 1;
        }
    }
    fn touch(&mut self) {
        let next = self.snap();
        if next != self.well {
            self.prev_well = self.well;
            self.well = next;
            self.well_at = self.fx;
            self.well_gen += 1;
        }
        let rows = self
            .steps
            .iter()
            .filter(|step| matches!(step.state, StepState::Done | StepState::Failed))
            .count() as u32;
        let shown = rows.min(3);
        if shown != self.list_n {
            self.list_from = self.list_n;
            self.list_n = shown;
            self.list_at = self.fx;
            self.list_gen += 1;
        }
        let live = |key: u32| {
            self.steps
                .iter()
                .any(|step| step.key == key && step.state != StepState::Queued)
        };
        if self.open.is_some_and(|key| !live(key)) {
            self.open = None;
        }
        if self.hot.is_some_and(|key| !live(key)) {
            self.hot = None;
            self.hot_until = 0.;
        }
    }
    fn snap(&self) -> WellSnap {
        let run = &RUNS[self.run];
        match self.mode {
            Mode::Running => {
                let step = self
                    .steps
                    .iter()
                    .find(|step| step.state == StepState::Running);
                WellSnap::Task {
                    label: step.map(|step| step.label).unwrap_or(""),
                    mark: step.map(|step| step.mark).unwrap_or(Mark::Read),
                }
            }
            Mode::Waiting => match run.phases.get(self.phase) {
                Some(Phase::Ask {
                    title,
                    command,
                    icon,
                }) => WellSnap::Ask {
                    title,
                    command,
                    mark: *icon,
                },
                _ => WellSnap::Ask {
                    title: "Waiting on you",
                    command: "",
                    mark: Mark::GitHub,
                },
            },
            Mode::Paused => WellSnap::Paused {
                label: self
                    .steps
                    .iter()
                    .find(|step| step.state == StepState::Running)
                    .map(|step| step.label)
                    .unwrap_or(""),
            },
            Mode::Finished => WellSnap::Finished {
                ms: (self.until - self.since).max(0.),
                note: run.note,
            },
            Mode::Failed => WellSnap::Failed {
                error: if self.error.is_empty() {
                    "Something went wrong"
                } else {
                    self.error
                },
            },
            Mode::Cancelled => WellSnap::Cancelled {
                ms: (self.until - self.since).max(0.),
            },
            Mode::Idle => WellSnap::Idle,
        }
    }
    fn release_hover(&mut self) {
        if self.hot_until > 0. && self.fx >= self.hot_until {
            self.hot = None;
            self.hot_until = 0.;
        }
        if self.tool_until > 0. && self.fx >= self.tool_until {
            self.tool_hot = None;
            self.tool_until = 0.;
        }
    }
    fn point(&mut self, key: u32, on: bool) {
        if on {
            self.hot = Some(key);
            self.hot_until = -1.;
        } else if self.hot == Some(key) {
            self.hot_until = self.fx + 70.;
        }
    }
    fn point_tool(&mut self, mark: u8, on: bool) {
        if on {
            self.tool_hot = Some(mark);
            self.tool_until = -1.;
        } else if self.tool_hot == Some(mark) {
            self.tool_until = self.fx + 70.;
        }
    }
    fn toggle_open(&mut self, key: u32, from_bar: bool) {
        if self.open == Some(key) {
            self.open = None;
        } else {
            self.open = Some(key);
            self.open_bar = from_bar;
        }
    }
}
fn apply(state: &mut AgentMonitorState, action: Act) {
    match action {
        Act::Allow => state.allow(),
        Act::Decline => state.decline(),
        Act::Pause => state.pause_or_resume(),
        Act::Cancel => state.cancel(),
        Act::Retry => state.retry(),
        Act::Log => {}
        Act::Fold => {
            state.folded = !state.folded;
            state.fold_gen += 1;
        }
        Act::Open => {
            if state.folded {
                state.folded = false;
                state.fold_gen += 1;
            }
        }
        Act::Close => state.open = None,
    }
}
fn ctrl_of(mode: Mode) -> Ctrl {
    match mode {
        Mode::Waiting => Ctrl::Answer,
        Mode::Failed => Ctrl::Retry,
        Mode::Running | Mode::Paused => Ctrl::Steer,
        _ => Ctrl::None,
    }
}
fn kind_mark(kind: Kind) -> Mark {
    match kind {
        Kind::Read => Mark::Read,
        Kind::Search => Mark::Search,
        Kind::Edit => Mark::Edit,
        Kind::Run => Mark::Run,
        Kind::Web => Mark::Web,
    }
}
fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Read => "Read",
        Kind::Search => "Search",
        Kind::Edit => "Edit",
        Kind::Run => "Terminal",
        Kind::Web => "Web",
    }
}
fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::Running => "Running",
        Mode::Waiting => "Needs you",
        Mode::Paused => "Paused",
        Mode::Failed => "Failed",
        Mode::Finished => "Finished",
        Mode::Cancelled => "Cancelled",
        Mode::Idle => "Idle",
    }
}
fn hue(color: u32) -> Hsla {
    rgba(color).into()
}
fn bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..6 {
        let u = 1. - t;
        let xt = 3. * u * u * t * x1 + 3. * u * t * t * x2 + t * t * t;
        let dx = 3. * u * u * x1 + 6. * u * t * (x2 - x1) + 3. * t * t * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        t = (t - (xt - x) / dx).clamp(0., 1.);
    }
    let u = 1. - t;
    3. * u * u * t * y1 + 3. * u * t * t * y2 + t * t * t
}
fn ease(x: f32) -> f32 {
    bezier(x, 0.32, 0.72, 0.24, 1.)
}
fn ease_out(x: f32) -> f32 {
    bezier(x, 0., 0., 0.58, 1.)
}
fn ease_io(x: f32) -> f32 {
    bezier(x, 0.42, 0., 0.58, 1.)
}
fn play(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms)).with_easing(ease)
}
fn clock(ms: f32) -> String {
    let total = (ms / 1000.).floor().max(0.) as u32;
    let (hours, minutes, seconds) = (total / 3600, (total % 3600) / 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}
fn took(ms: f32) -> String {
    let total = (ms / 1000.).floor().max(0.) as u32;
    if total < 60 {
        format!("{total}s")
    } else {
        format!("{}m {:02}s", total / 60, total % 60)
    }
}
fn short(ms: f32) -> String {
    if ms < 10_000. {
        format!("{:.1}s", ms.max(0.) / 1000.)
    } else {
        took(ms)
    }
}
fn money(cost: f32) -> String {
    if cost > 0. && cost < 0.001 {
        "<$0.001".into()
    } else if cost < 1. {
        format!("${cost:.3}")
    } else {
        format!("${cost:.2}")
    }
}
fn elapsed(state: &AgentMonitorState) -> f32 {
    let end = if matches!(state.mode, Mode::Finished | Mode::Cancelled) {
        state.until
    } else {
        state.now
    };
    (end - state.since).max(0.)
}
fn step_ms(state: &AgentMonitorState, step: &Live) -> f32 {
    if step.state == StepState::Running {
        (state.now - step.since).max(0.)
    } else {
        step.took
    }
}
fn active(state: &AgentMonitorState) -> Vec<Live> {
    state
        .steps
        .iter()
        .copied()
        .filter(|step| step.state != StepState::Queued)
        .collect()
}
fn settled(state: &AgentMonitorState) -> Vec<Live> {
    let mut rows: Vec<Live> = state
        .steps
        .iter()
        .copied()
        .filter(|step| matches!(step.state, StepState::Done | StepState::Failed))
        .collect();
    rows.reverse();
    rows
}
fn pointed(state: &AgentMonitorState) -> Option<u32> {
    state.hot.or(state.open)
}
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32, inset: bool) -> BoxShadow {
    let mut shadow = BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread));
    if inset {
        shadow = shadow.inset();
    }
    shadow
}
struct Skin {
    clean: bool,
    tray: Hsla,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    edge: Hsla,
    lane: Hsla,
    fill: Hsla,
    accent: Hsla,
    accent_bg: Hsla,
    green: Hsla,
    green_bg: Hsla,
    red: Hsla,
    red_bg: Hsla,
    amber: Hsla,
    amber_bg: Hsla,
    seg: Hsla,
    live: Hsla,
    hot: Hsla,
    quiet: Hsla,
    cost: Hsla,
    card_shadow: Vec<BoxShadow>,
    face_shadow: Vec<BoxShadow>,
    tile_shadow: Vec<BoxShadow>,
    info_shadow: Vec<BoxShadow>,
    chip_shadow: Vec<BoxShadow>,
    tip_shadow: Vec<BoxShadow>,
    btn_shadow: Vec<BoxShadow>,
    width: f32,
    radius: f32,
    card_r: f32,
    gap: f32,
    font: f32,
    pad_t: f32,
    pad_b: f32,
    top_h: f32,
    name_h: f32,
    name_w: FontWeight,
    role_font: f32,
    role_h: f32,
    face: f32,
    face_r: f32,
    face_icon: f32,
    pill_h: f32,
    pill_r: f32,
    pill_gap: f32,
    pill_font: f32,
    well_h: f32,
    well_r: f32,
    well_gap: f32,
    roll_gap: f32,
    well_font: f32,
    pad_l: f32,
    pad_r: f32,
    pad_quiet: f32,
    tile: f32,
    tile_r: f32,
    tile_icon: f32,
    code_h: f32,
    code_r: f32,
    code_px: f32,
    code_font: f32,
    clock_font: f32,
    cost_font: f32,
    strip_h: f32,
    strip_gap: f32,
    strip_r: f32,
    seg_min: f32,
    wait_w: f32,
    row_h: f32,
    row_r: f32,
    row_gap: f32,
    row_font: f32,
    row_icon: f32,
    row_icon_r: f32,
    row_glyph: f32,
    info_x: f32,
    info_r: f32,
}
fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let c = |a: u32, b: u32| hue(if clean { a } else { b });
    let n = |a: f32, b: f32| if clean { a } else { b };
    let card = hue(0xffffffff);
    let edge = c(0xefeeeeff, 0xecececff);
    let line = c(0x0000000f, 0xecececff);
    let tray = hue(0xf0f0f0ff);
    let tile = if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000000f, false),
            shade(0., 1., 1., -1., 0x0000001a, false),
            shade(0., 1., 2., 0., 0x0000000d, false),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff, false),
            shade(0., 1., 2., 0., 0x0000000a, false),
        ]
    };
    let soft = vec![
        shade(0., 0., 0., 1., 0xecececff, false),
        shade(0., 1., 2., 0., 0x0000000a, false),
    ];
    Skin {
        clean,
        tray,
        card,
        edge,
        line,
        tile_shadow: tile.clone(),
        strong: c(0x000000ff, 0x171717ff),
        ink: c(0x000000e0, 0x171717ff),
        text: c(0x0000009c, 0x6b6b6bff),
        muted: c(0x00000073, 0x8a8a8aff),
        faint: c(0x00000045, 0xb8b8b8ff),
        lane: c(0xf4f4f5ff, 0xf5f5f5ff),
        fill: c(0x0000000d, 0xe4e4e5ff),
        accent: c(0x0070d6ff, 0x4fb0feff),
        accent_bg: c(0x0060e214, 0x0190fe14),
        green: hue(0x1e8a4fff),
        green_bg: c(0x5fc88a17, 0x5fc88a1a),
        red: c(0xc4320aff, 0xf04438ff),
        red_bg: c(0xf0443812, 0xf0443814),
        amber: hue(0xb25e00ff),
        amber_bg: c(0xe8b00021, 0xe8b00024),
        seg: c(0x00000014, 0xe6e6e7ff),
        live: c(0x0060e247, 0x2f6bff4d),
        hot: c(0x0000004d, 0xa3a3a8ff),
        quiet: c(0x00000045, 0x8a8a8aff),
        cost: c(0x00000073, 0x6b6b6bff),
        card_shadow: if clean {
            vec![
                shade(0., 0., 0., 1., 0xefeeeeff, false),
                shade(0., 10., 6., 0., 0x00000005, false),
                shade(0., 5., 5., 0., 0x00000008, false),
                shade(0., 1., 2., 0., 0x0000000a, false),
            ]
        } else {
            soft.clone()
        },
        face_shadow: if clean {
            tile.clone()
        } else {
            vec![shade(0., 0., 0., 1., 0xecececff, true)]
        },
        info_shadow: if clean {
            vec![
                shade(0., 0., 0., 1., 0xefeeeeff, false),
                shade(0., 12., 24., -8., 0x00000024, false),
                shade(0., 4., 8., -4., 0x0000000f, false),
            ]
        } else {
            vec![
                shade(0., 0., 0., 1., 0xecececff, false),
                shade(0., 12., 24., -8., 0x00000029, false),
                shade(0., 4., 8., -4., 0x0000000f, false),
            ]
        },
        tip_shadow: if clean {
            vec![
                shade(0., 0., 0., 1., 0xefeeeeff, false),
                shade(0., 12., 24., -8., 0x00000029, false),
                shade(0., 4., 8., -4., 0x0000000f, false),
            ]
        } else {
            vec![
                shade(0., 0., 0., 1., 0xecececff, false),
                shade(0., 12., 24., -8., 0x00000029, false),
                shade(0., 4., 8., -4., 0x0000000f, false),
            ]
        },
        chip_shadow: if clean {
            vec![
                shade(0., 0., 0., 1., 0xefeeeeff, true),
                shade(0., 0., 0., 2., 0xffffffff, false),
                shade(0., 1., 3., 1., 0x0000000f, false),
            ]
        } else {
            vec![
                shade(0., 0., 0., 1., 0xecececff, true),
                shade(0., 0., 0., 2., 0xf0f0f0ff, false),
            ]
        },
        btn_shadow: soft,
        width: n(340., 372.),
        radius: n(14., 20.),
        card_r: n(14., 16.),
        gap: n(10., 12.),
        font: n(13., 14.),
        pad_t: 14.,
        pad_b: n(10., 12.),
        top_h: n(30., 35.),
        name_h: n(16., 18.),
        name_w: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        role_font: n(11., 12.5),
        role_h: n(14., 17.),
        face: n(26., 30.),
        face_r: n(7., 9.),
        face_icon: n(14., 16.),
        pill_h: n(18., 26.),
        pill_r: n(4., 999.),
        pill_gap: n(5., 6.),
        pill_font: n(11., 12.5),
        well_h: n(36., 44.),
        well_r: n(8., 12.),
        well_gap: n(8., 10.),
        roll_gap: n(7., 8.),
        well_font: n(12., 13.),
        pad_l: n(6., 8.),
        pad_r: n(10., 12.),
        pad_quiet: n(10., 12.),
        tile: n(24., 28.),
        tile_r: n(6., 8.),
        tile_icon: n(14., 15.),
        code_h: n(20., 22.),
        code_r: n(5., 7.),
        code_px: n(6., 7.),
        code_font: n(11., 11.5),
        clock_font: n(12., 12.5),
        cost_font: n(11., 12.5),
        strip_h: n(6., 8.),
        strip_gap: n(2., 3.),
        strip_r: n(3., 4.),
        seg_min: n(3., 4.),
        wait_w: n(12., 14.),
        row_h: n(26., 30.),
        row_r: n(7., 9.),
        row_gap: n(8., 10.),
        row_font: n(12., 13.),
        row_icon: n(18., 20.),
        row_icon_r: n(5., 6.),
        row_glyph: n(11., 12.),
        info_x: n(10., 12.),
        info_r: n(12., 14.),
    }
}
fn pill_colors(mode: Mode, skin: &Skin) -> (Hsla, Hsla) {
    match mode {
        Mode::Running => (skin.accent_bg, skin.accent),
        Mode::Waiting => (skin.amber_bg, skin.amber),
        Mode::Finished => (skin.green_bg, skin.green),
        Mode::Failed => (skin.red_bg, skin.red),
        _ => (
            if skin.clean {
                hue(0x00000006)
            } else {
                skin.lane
            },
            if skin.clean { skin.muted } else { skin.text },
        ),
    }
}
pub(super) fn agent_monitor_view(
    state: &AgentMonitorState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    if state.folded {
        folded(state, &skin, cx)
    } else {
        opened(state, &skin, cx)
    }
}
fn opened(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let stack = stack(state, skin, cx);
    let foot = foot(state, skin, cx);
    let info = info(state, skin, cx);
    let rev = state.fold_gen;
    let width = skin.width;
    if skin.clean {
        let mut card = div()
            .id(format!("agm-card-{rev}"))
            .relative()
            .pt(px(skin.pad_t))
            .px(px(14.))
            .pb(px(skin.pad_b))
            .rounded(px(skin.radius))
            .bg(skin.card)
            .shadow(skin.card_shadow.clone())
            .flex()
            .flex_col()
            .gap(px(skin.gap))
            .text_size(px(skin.font))
            .line_height(px(20.))
            .text_color(skin.text)
            .font_family("Inter")
            .child(stack)
            .child(foot);
        if let Some(info) = info {
            card = card.child(info);
        }
        card.with_animation(format!("agm-open-{rev}"), play(340), move |el, t| {
            el.opacity(t).w(px(width * (0.92 + 0.08 * t)))
        })
        .into_any_element()
    } else {
        let card = div()
            .rounded(px(skin.card_r))
            .bg(skin.card)
            .shadow(skin.card_shadow.clone())
            .pt(px(skin.pad_t))
            .px(px(14.))
            .pb(px(skin.pad_b))
            .flex()
            .flex_col()
            .gap(px(skin.gap))
            .child(stack);
        let mut panel = div()
            .id(format!("agm-panel-{rev}"))
            .relative()
            .p(px(4.))
            .rounded(px(skin.radius))
            .bg(skin.tray)
            .flex()
            .flex_col()
            .text_size(px(skin.font))
            .line_height(px(20.))
            .text_color(skin.text)
            .font_family("Inter")
            .child(card)
            .child(foot);
        if let Some(info) = info {
            panel = panel.child(info);
        }
        panel
            .with_animation(format!("agm-open-{rev}"), play(340), move |el, t| {
                el.opacity(t).w(px(width * (0.92 + 0.08 * t)))
            })
            .into_any_element()
    }
}
fn stack(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> Div {
    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(skin.gap))
        .min_w_0()
        .child(top(state, skin, cx))
        .child(well(state, skin));
    if state
        .steps
        .iter()
        .any(|step| step.state != StepState::Queued)
    {
        col = col.child(strip(state, skin, cx));
    }
    if state.list_n > 0 || (state.list_from > 0 && state.fx - state.list_at < 420.) {
        col = col.child(steps(state, skin, cx));
    }
    col
}
fn top(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let run = &RUNS[state.run];
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .child(face(run.mark, skin, false))
        .child(
            div()
                .flex_1()
                .min_w(px(skin.font * 3.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .truncate()
                        .line_height(px(skin.name_h))
                        .font_weight(skin.name_w)
                        .text_color(skin.strong)
                        .child(run.name),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(skin.role_font))
                        .line_height(px(skin.role_h))
                        .text_color(skin.muted)
                        .child(run.role),
                ),
        );
    if state.mode != Mode::Idle {
        row = row.child(cost_el(state, skin));
    }
    row = row.child(pill(state, skin));
    let fold = icon_btn(
        "agm-fold",
        Mark::Fold,
        if skin.clean { 22. } else { 28. },
        12.,
        Act::Fold,
        skin,
        cx,
    );
    let fold = if skin.clean {
        div()
            .mt(px(-2.))
            .mr(px(-4.))
            .mb(px(-2.))
            .ml(px(-2.))
            .child(fold)
    } else {
        div().mr(px(-4.)).child(fold)
    };
    row.child(fold).into_any_element()
}
fn face(kind: Mark, skin: &Skin, folded: bool) -> AnyElement {
    let lane = !skin.clean && folded;
    let mut el = div()
        .size(px(skin.face))
        .rounded(px(skin.face_r))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(if lane { skin.lane } else { skin.card });
    if !lane {
        el = el.shadow(skin.face_shadow.clone());
    }
    if !skin.clean {
        el = el.mr(px(2.));
    }
    el.child(mark(kind, skin.strong, skin.face_icon, true))
        .into_any_element()
}
fn cost_el(state: &AgentMonitorState, skin: &Skin) -> AnyElement {
    let live = matches!(state.mode, Mode::Running | Mode::Waiting);
    let text = money(state.cost);
    let color = if live { skin.ink } else { skin.cost };
    let weight = if skin.clean {
        FontWeight::NORMAL
    } else {
        FontWeight::MEDIUM
    };
    let line = if skin.clean { Some(14.) } else { None };
    let body = if live {
        shimmer(
            text,
            "agm-cost-shine".into(),
            color,
            skin.cost_font,
            weight,
            line,
            90.,
            false,
        )
    } else {
        words(text, skin.cost_font, weight, color, line, false)
    };
    div()
        .flex_none()
        .child(body)
        .with_animation("agm-cost", play(380), |el, t| el.opacity(t))
        .into_any_element()
}
fn pill(state: &AgentMonitorState, skin: &Skin) -> AnyElement {
    let (bg, fg) = pill_colors(state.mode, skin);
    let (prev_bg, prev_fg) = pill_colors(state.prev_mode, skin);
    let rolling = state.mode != state.prev_mode && state.fx - state.mode_at < 380.;
    let live = matches!(state.mode, Mode::Running | Mode::Waiting);
    let mut el = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(skin.pill_gap))
        .h(px(skin.pill_h))
        .pl(px(if skin.clean { 6. } else { 9. }))
        .pr(px(if skin.clean { 6. } else { 10. }))
        .rounded(px(skin.pill_r))
        .bg(bg)
        .text_color(fg)
        .relative();
    if rolling {
        let rev = state.mode_gen;
        el = el.child(
            div()
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .right(px(0.))
                .bottom(px(0.))
                .bg(prev_bg)
                .with_animation(format!("agm-pill-bg-{rev}"), play(300), |el, t| {
                    el.opacity(1. - t)
                }),
        );
    }
    el.child(dot(live, fg, skin))
        .child(pill_label(state, fg, prev_fg, skin, rolling))
        .into_any_element()
}
fn dot(live: bool, color: Hsla, skin: &Skin) -> AnyElement {
    let shape = div().size(px(6.)).flex_none().bg(color);
    let shape = if skin.clean {
        shape.rounded(px(2.))
    } else {
        shape.rounded_full()
    };
    if !live {
        return shape
            .opacity(if skin.clean { 0.55 } else { 0.6 })
            .into_any_element();
    }
    if skin.clean {
        return shape
            .with_animation(
                "agm-breathe",
                Animation::new(Duration::from_millis(1400)).repeat(),
                |el, t| {
                    let wave = (t * std::f32::consts::TAU).cos();
                    el.opacity(0.675 + 0.325 * wave)
                },
            )
            .into_any_element();
    }
    div()
        .relative()
        .size(px(6.))
        .flex_none()
        .child(
            div().absolute().rounded_full().bg(color).with_animation(
                "agm-pulse",
                Animation::new(Duration::from_millis(1600))
                    .with_easing(ease_out)
                    .repeat(),
                |el, t| {
                    let s = 7.2 + 14.4 * t;
                    el.size(px(s))
                        .left(px((6. - s) / 2.))
                        .top(px((6. - s) / 2.))
                        .opacity(0.45 * (1. - t))
                },
            ),
        )
        .child(shape)
        .into_any_element()
}
fn pill_label(
    state: &AgentMonitorState,
    fg: Hsla,
    prev_fg: Hsla,
    skin: &Skin,
    rolling: bool,
) -> AnyElement {
    let h = skin.pill_h;
    let size = skin.pill_font;
    let current = mode_label(state.mode);
    let mut slot = div().h(px(h)).relative().overflow_hidden().flex_none();
    if rolling {
        let rev = state.mode_gen;
        let previous = mode_label(state.prev_mode);
        slot = slot.child(
            div()
                .absolute()
                .left(px(0.))
                .h(px(h))
                .flex()
                .items_center()
                .text_size(px(size))
                .line_height(px(h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(prev_fg)
                .whitespace_nowrap()
                .child(previous.to_string())
                .with_animation(format!("agm-pill-out-{rev}"), play(380), move |el, t| {
                    el.top(px(-0.7 * h * t)).opacity(1. - t)
                }),
        );
        slot = slot.child(
            div()
                .relative()
                .h(px(h))
                .flex()
                .items_center()
                .text_size(px(size))
                .line_height(px(h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .whitespace_nowrap()
                .child(current.to_string())
                .with_animation(format!("agm-pill-in-{rev}"), play(380), move |el, t| {
                    el.top(px(0.7 * h * (1. - t))).opacity(t)
                }),
        );
    } else {
        slot = slot.child(
            div()
                .h(px(h))
                .flex()
                .items_center()
                .text_size(px(size))
                .line_height(px(h))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .child(current.to_string()),
        );
    }
    slot.into_any_element()
}
fn well(state: &AgentMonitorState, skin: &Skin) -> AnyElement {
    let tiled = matches!(state.well, WellSnap::Task { .. } | WellSnap::Ask { .. });
    let bg = if state.mode == Mode::Waiting {
        skin.amber_bg
    } else {
        skin.lane
    };
    let mut el = div()
        .h(px(skin.well_h))
        .pl(px(if tiled { skin.pad_l } else { skin.pad_quiet }))
        .pr(px(skin.pad_r))
        .rounded(px(skin.well_r))
        .bg(bg)
        .flex()
        .items_center()
        .gap(px(skin.well_gap))
        .overflow_hidden()
        .child(roll(state, skin));
    if matches!(
        state.mode,
        Mode::Running | Mode::Paused | Mode::Waiting | Mode::Failed
    ) {
        el = el.child(
            div()
                .flex_none()
                .text_size(px(skin.clock_font))
                .text_color(skin.muted)
                .child(clock(elapsed(state)))
                .with_animation("agm-clock", play(380), |el, t| el.opacity(t)),
        );
    }
    el.into_any_element()
}
fn roll(state: &AgentMonitorState, skin: &Skin) -> AnyElement {
    let h = skin.well_h;
    let rolling = state.well != state.prev_well && state.fx - state.well_at < 380.;
    let mut slot = div()
        .flex_1()
        .min_w_0()
        .h(px(h))
        .relative()
        .overflow_hidden();
    if rolling {
        let rev = state.well_gen;
        slot = slot.child(
            well_layer(state.prev_well, rev.wrapping_sub(1), skin).with_animation(
                format!("agm-well-out-{rev}"),
                play(380),
                move |el, t| el.top(px(-0.7 * h * t)).opacity(1. - t),
            ),
        );
        slot = slot.child(well_layer(state.well, rev, skin).with_animation(
            format!("agm-well-in-{rev}"),
            play(380),
            move |el, t| el.top(px(0.7 * h * (1. - t))).opacity(t),
        ));
    } else {
        slot = slot.child(well_layer(state.well, state.well_gen, skin));
    }
    slot.into_any_element()
}
fn well_layer(snap: WellSnap, rev: u32, skin: &Skin) -> Div {
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .top(px(0.))
        .h(px(skin.well_h))
        .flex()
        .items_center()
        .gap(px(skin.roll_gap))
        .overflow_hidden()
        .child(well_body(snap, rev, skin))
}
fn well_body(snap: WellSnap, rev: u32, skin: &Skin) -> AnyElement {
    let size = skin.well_font;
    match snap {
        WellSnap::Task { label, mark: kind } => div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(skin.roll_gap))
            .child(tile(kind, skin))
            .child(shimmer(
                label.into(),
                format!("agm-shine-{rev}"),
                skin.ink,
                size,
                FontWeight::MEDIUM,
                None,
                220.,
                true,
            ))
            .into_any_element(),
        WellSnap::Ask {
            title,
            command,
            mark: kind,
        } => div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(skin.roll_gap))
            .child(tile(kind, skin))
            .child(words(
                title.into(),
                size,
                FontWeight::MEDIUM,
                skin.ink,
                None,
                false,
            ))
            .child(
                div()
                    .flex_grow(0.)
                    .flex_shrink(1.)
                    .min_w_0()
                    .h(px(skin.code_h))
                    .px(px(skin.code_px))
                    .rounded(px(skin.code_r))
                    .bg(skin.card)
                    .shadow(skin.tile_shadow.clone())
                    .flex()
                    .items_center()
                    .font_family("Menlo")
                    .text_size(px(skin.code_font))
                    .line_height(px(skin.code_h))
                    .text_color(skin.ink)
                    .truncate()
                    .child(command.to_string()),
            )
            .into_any_element(),
        WellSnap::Paused { label } => words(
            if label.is_empty() {
                "Paused".into()
            } else {
                format!("Paused · {label}")
            },
            size,
            FontWeight::NORMAL,
            skin.quiet,
            None,
            true,
        ),
        WellSnap::Finished { ms, note } => div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(skin.roll_gap))
            .child(words(
                format!("Finished in {}", took(ms)),
                size,
                FontWeight::MEDIUM,
                skin.ink,
                None,
                false,
            ))
            .child(words(
                note.into(),
                size,
                FontWeight::NORMAL,
                skin.muted,
                None,
                false,
            ))
            .into_any_element(),
        WellSnap::Failed { error } => div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(skin.roll_gap))
            .child(flag(skin))
            .child(words(
                error.into(),
                size,
                FontWeight::MEDIUM,
                skin.ink,
                None,
                true,
            ))
            .into_any_element(),
        WellSnap::Cancelled { ms } => words(
            format!("Cancelled after {}", took(ms)),
            size,
            FontWeight::NORMAL,
            skin.quiet,
            None,
            true,
        ),
        WellSnap::Idle => words(
            "No task yet".into(),
            size,
            FontWeight::NORMAL,
            skin.quiet,
            None,
            true,
        ),
    }
}
fn tile(kind: Mark, skin: &Skin) -> AnyElement {
    div()
        .size(px(skin.tile))
        .rounded(px(skin.tile_r))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(skin.card)
        .shadow(skin.tile_shadow.clone())
        .child(mark(
            kind,
            if owns_color(kind) {
                skin.strong
            } else {
                skin.text
            },
            skin.tile_icon,
            owns_color(kind),
        ))
        .into_any_element()
}
fn flag(skin: &Skin) -> AnyElement {
    let el = div().size(px(6.)).flex_none().bg(skin.red);
    (if skin.clean {
        el.rounded(px(2.))
    } else {
        el.rounded_full()
    })
    .into_any_element()
}
fn words(
    text: String,
    size: f32,
    weight: FontWeight,
    color: Hsla,
    line: Option<f32>,
    grow: bool,
) -> AnyElement {
    let mut el = div()
        .truncate()
        .min_w_0()
        .text_size(px(size))
        .font_weight(weight)
        .text_color(color)
        .child(text);
    if let Some(line) = line {
        el = el.line_height(px(line));
    }
    el = if grow { el.flex_1() } else { el.flex_none() };
    el.into_any_element()
}
fn shimmer(
    text: String,
    id: String,
    color: Hsla,
    size: f32,
    weight: FontWeight,
    line: Option<f32>,
    travel: f32,
    grow: bool,
) -> AnyElement {
    let mut label = div()
        .truncate()
        .text_size(px(size))
        .font_weight(weight)
        .text_color(color)
        .child(text);
    if let Some(line) = line {
        label = label.line_height(px(line));
    }
    let mut el = div()
        .relative()
        .overflow_hidden()
        .min_w_0()
        .child(label)
        .child(
            div()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .w(px(22.))
                .bg(hue(0xffffff8c))
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(1500)).repeat(),
                    move |el, t| el.left(px(-24. + t * travel)),
                ),
        );
    if grow {
        el = el.flex_1();
    }
    el.into_any_element()
}
fn strip(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let steps = active(state);
    let mut row = div()
        .id("agm-strip")
        .mt(px(2.))
        .mb(px(2.))
        .h(px(skin.strip_h))
        .flex()
        .gap(px(skin.strip_gap));
    for step in &steps {
        row = row.child(seg(state, step, skin, cx));
    }
    if state.mode == Mode::Waiting {
        row = row.child(wait_pip(skin));
    }
    row.into_any_element()
}
fn seg(
    state: &AgentMonitorState,
    step: &Live,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let key = step.key;
    let weight = step_ms(state, step).max(1.);
    let opacity = seg_opacity(state, step);
    let min = skin.seg_min;
    let mut el = div()
        .relative()
        .h(px(skin.strip_h))
        .rounded(px(skin.strip_r))
        .overflow_hidden()
        .bg(seg_bg(state, step, skin));
        if step.state == StepState::Failed {
        el = el.child(hatch(skin.red_bg));
    }
    if step.state == StepState::Running && state.mode == Mode::Running {
        el = el.child(sheen(key));
    }
    bind_step(el, format!("agm-seg-{key}"), key, true, cx)
        .with_animation(format!("agm-grow-{key}"), play(420), move |el, t| {
            el.flex_grow(weight * t).min_w(px(min * t)).opacity(opacity)
        })
        .into_any_element()
}
fn seg_opacity(state: &AgentMonitorState, step: &Live) -> f32 {
    let hot = pointed(state);
    if hot.is_some() && hot != Some(step.key) {
        return 0.35;
    }
    if state.mode == Mode::Paused && step.state == StepState::Running {
        return 0.45;
    }
    1.
}
fn seg_bg(state: &AgentMonitorState, step: &Live, skin: &Skin) -> Hsla {
    let hot = pointed(state) == Some(step.key);
    if step.state == StepState::Failed {
        skin.seg
    } else if hot && step.state != StepState::Running {
        skin.hot
    } else if state.mode == Mode::Finished {
        skin.green_bg
    } else if step.state == StepState::Running {
        skin.live
    } else {
        skin.seg
    }
}
fn sheen(key: u32) -> AnyElement {
    div()
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .w(px(16.))
        .bg(hue(0xffffffbf))
        .with_animation(
            format!("agm-sheen-{key}"),
            Animation::new(Duration::from_millis(1600))
                .with_easing(ease_io)
                .repeat(),
            |el, t| el.left(px(-20. + t * 280.)),
        )
        .into_any_element()
}
fn hatch(color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = f32::from(bounds.origin.x);
            let oy = f32::from(bounds.origin.y);
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height).max(1.);
            let mut x = -height;
            while x < width + height {
                let mut path = PathBuilder::stroke(px(2.));
                path.move_to(point(px(ox + x), px(oy + height)));
                path.line_to(point(px(ox + x + height), px(oy)));
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
                x += 4. * std::f32::consts::SQRT_2;
            }
        },
    )
    .absolute()
    .top(px(0.))
    .left(px(0.))
    .right(px(0.))
    .bottom(px(0.))
    .into_any_element()
}
fn wait_pip(skin: &Skin) -> AnyElement {
    let width = skin.wait_w;
    let height = skin.strip_h;
    div()
        .id("agm-wait")
        .flex_none()
        .h(px(height))
        .overflow_hidden()
        .rounded(px(skin.strip_r))
        .child(
            div()
                .w(px(width))
                .h(px(height))
                .rounded(px(skin.strip_r))
                .bg(skin.amber)
                .with_animation(
                    "agm-wait-breathe",
                    Animation::new(Duration::from_millis(1600)).repeat(),
                    |el, t| {
                        let wave = (t * std::f32::consts::TAU).cos();
                        el.opacity(0.475 + 0.125 * wave)
                    },
                ),
        )
        .with_animation("agm-wait-grow", play(420), move |el, t| el.w(px(width * t)))
        .into_any_element()
}
fn steps(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let rows = settled(state);
    let from = state.list_from as f32 * skin.row_h;
    let to = state.list_n as f32 * skin.row_h;
    let rev = state.list_gen;
    let mut list = div()
        .id("agm-steps")
        .overflow_y_scroll()
        .mt(px(-2.))
        .ml(px(-6.))
        .mr(px(-6.))
        .flex()
        .flex_col();
    for row in &rows {
        list = list.child(step_row(state, row, skin, cx));
    }
    list.with_animation(format!("agm-list-{rev}"), play(420), move |el, t| {
        el.h(px(from + (to - from) * t))
    })
    .into_any_element()
}
fn step_row(
    state: &AgentMonitorState,
    step: &Live,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let key = step.key;
    let opacity = seg_opacity(state, step);
    let hot = pointed(state) == Some(key);
    let failed = step.state == StepState::Failed;
    let h = skin.row_h;
    let time = if failed {
        "Failed".into()
    } else {
        short(step_ms(state, step))
    };
    let mut el = div()
        .h(px(h))
        .px(px(8.))
        .rounded(px(skin.row_r))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(skin.row_gap))
        .text_size(px(skin.row_font))
        .line_height(px(h));
    if hot {
        el = el.bg(skin.lane);
    }
    el = el
        .child(
            div()
                .size(px(skin.row_icon))
                .rounded(px(skin.row_icon_r))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .bg(skin.card)
                .shadow(skin.tile_shadow.clone())
                .child(mark(
                    step.mark,
                    if owns_color(step.mark) {
                        skin.strong
                    } else {
                        skin.muted
                    },
                    skin.row_glyph,
                    owns_color(step.mark),
                )),
        )
        .child(words(
            step.label.into(),
            skin.row_font,
            FontWeight::NORMAL,
            skin.text,
            Some(h),
            true,
        ))
        .child(
            div()
                .flex_none()
                .h(px(h))
                .flex()
                .items_center()
                .text_size(px(if skin.clean { skin.row_font } else { 12.5 }))
                .line_height(px(h))
                .text_color(if failed { skin.red } else { skin.faint })
                .child(time),
        );
    bind_step(el, format!("agm-row-{key}"), key, false, cx)
        .with_animation(format!("agm-drop-{key}"), play(460), move |el, t| {
            el.mt(px(-h * (1. - t))).opacity(t * opacity)
        })
        .into_any_element()
}
fn info(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> Option<AnyElement> {
    let key = state.open?;
    let step = state
        .steps
        .iter()
        .copied()
        .find(|step| step.key == key && step.state != StepState::Queued)?;
    let steps = active(state);
    let total = steps
        .iter()
        .map(|item| step_ms(state, item).max(1.))
        .sum::<f32>()
        .max(1.);
    let mine = step_ms(state, &step).max(1.);
    let share = ((mine / total) * 100.).round().max(1.) as u32;
    let state_color = match step.state {
        StepState::Running => skin.accent,
        StepState::Failed => skin.red,
        _ => skin.ink,
    };
    let state_word = match step.state {
        StepState::Running => "Running",
        StepState::Failed => "Failed",
        _ => "Done",
    };
    let top = anchor(state, skin, state.open_bar, key);
    let close = icon_btn(
        "agm-info-close",
        Mark::Close,
        if skin.clean { 22. } else { 26. },
        11.,
        Act::Close,
        skin,
        cx,
    );
    let close = if skin.clean {
        div().mt(px(-2.)).mr(px(-4.)).child(close)
    } else {
        div().mt(px(-2.)).mr(px(-2.)).child(close)
    };
    let mut card = div()
        .absolute()
        .left(px(skin.info_x))
        .right(px(skin.info_x))
        .top(px(top))
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(12.))
        .rounded(px(skin.info_r))
        .bg(skin.card)
        .shadow(skin.info_shadow.clone())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .min_w_0()
                .child(tile(step.mark, skin))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .truncate()
                                .text_size(px(if skin.clean { 13. } else { 14. }))
                                .line_height(px(18.))
                                .font_weight(if skin.clean {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::SEMIBOLD
                                })
                                .text_color(skin.strong)
                                .child(step.label.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(if skin.clean { 11. } else { 12. }))
                                .line_height(px(if skin.clean { 14. } else { 16. }))
                                .text_color(skin.muted)
                                .child(step.tool.to_string()),
                        ),
                )
                .child(close),
        )
        .child(facts(
            &[
                (
                    "Started",
                    format!("+{}", clock((step.since - state.since).max(0.))),
                    skin.ink,
                ),
                ("Took", short(step_ms(state, &step)), skin.ink),
                ("Share", format!("{share}%"), skin.ink),
                ("State", state_word.into(), state_color),
            ],
            skin,
        ))
        .child(
            div()
                .text_size(px(if skin.clean { 12. } else { 13. }))
                .line_height(px(if skin.clean { 18. } else { 19. }))
                .text_color(skin.text)
                .child(step.detail.to_string()),
        );
    if let Some(output) = step.output {
        card = card.child(
            div()
                .px(px(if skin.clean { 8. } else { 9. }))
                .py(px(if skin.clean { 5. } else { 6. }))
                .rounded(px(if skin.clean { 6. } else { 8. }))
                .bg(skin.lane)
                .font_family("Menlo")
                .text_size(px(if skin.clean { 11. } else { 11.5 }))
                .line_height(px(16.))
                .text_color(skin.ink)
                .truncate()
                .child(output.to_string()),
        );
    }
    Some(
        card.with_animation(format!("agm-pop-{key}"), play(260), |el, t| {
            el.opacity(t).mt(px(-4. * (1. - t)))
        })
        .into_any_element(),
    )
}
fn facts(items: &[(&str, String, Hsla)], skin: &Skin) -> AnyElement {
    let mut row = div().flex().gap(px(if skin.clean { 1. } else { 4. }));
    if skin.clean {
        row = row.rounded(px(8.)).overflow_hidden().bg(skin.line).shadow(vec![
            shade(0., 0., 0., 1., 0x0000000f, false),
        ]);
    }
    for (label, value, color) in items {
        let mut cell = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(1.))
            .px(px(8.))
            .py(px(6.));
        cell = if skin.clean {
            cell.bg(skin.card)
        } else {
            cell.rounded(px(9.)).bg(skin.lane)
        };
        row = row.child(
            cell.child(
                div()
                    .text_size(px(if skin.clean { 10.5 } else { 11. }))
                    .line_height(px(14.))
                    .text_color(skin.muted)
                    .child(label.to_string()),
            )
            .child(
                div()
                    .truncate()
                    .text_size(px(if skin.clean { 12. } else { 12.5 }))
                    .line_height(px(if skin.clean { 16. } else { 17. }))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(*color)
                    .child(value.clone()),
            ),
        );
    }
    row.into_any_element()
}
fn anchor(state: &AgentMonitorState, skin: &Skin, from_bar: bool, key: u32) -> f32 {
    let origin = if skin.clean { 0. } else { 4. };
    let has_strip = state
        .steps
        .iter()
        .any(|step| step.state != StepState::Queued);
    let strip_bottom = origin
        + skin.pad_t
        + skin.top_h
        + skin.gap
        + skin.well_h
        + if has_strip {
            skin.gap + 2. + skin.strip_h
        } else {
            0.
        };
    let in_rows = state
        .steps
        .iter()
        .any(|step| step.key == key && matches!(step.state, StepState::Done | StepState::Failed));
    if from_bar || !in_rows {
        return strip_bottom + 6.;
    }
    let row_top = if has_strip {
        strip_bottom + skin.gap
    } else {
        strip_bottom + skin.gap - 2.
    };
    let mut visual = 0usize;
    for (index, row) in settled(state).iter().enumerate() {
        if row.key == key {
            visual = index;
        }
    }
    row_top + (visual.min(2) as f32 + 1.) * skin.row_h + 6.
}
fn foot(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let shown = state
        .steps
        .iter()
        .filter(|step| step.state != StepState::Queued)
        .count();
    let total = state.steps.len();
    let text = if state.mode != Mode::Idle && total > 0 {
        format!("{shown}/{total}")
    } else {
        String::new()
    };
    let mut el = div()
        .flex()
        .items_center()
        .gap(px(if skin.clean { 4. } else { 6. }));
    el = if skin.clean {
        el.h(px(28.)).ml(px(-4.)).mr(px(-4.))
    } else {
        el.h(px(46.)).pt(px(8.)).pr(px(6.)).pb(px(4.)).pl(px(4.))
    };
    el.child(controls(state, skin, cx))
        .child(
            div()
                .flex_1()
                .text_right()
                .pr(px(4.))
                .text_size(px(if skin.clean { 11. } else { 12. }))
                .text_color(if skin.clean { skin.faint } else { skin.muted })
                .child(text),
        )
        .child(button(
            "agm-log",
            Btn::Quiet,
            Some(Mark::External),
            true,
            "Log",
            None,
            Act::Log,
            skin,
            cx,
            true,
        ))
        .into_any_element()
}
fn controls(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let rev = state.ctrl_gen;
    let show_prev = state.ctrl != state.prev_ctrl && state.fx - state.ctrl_at < 380.;
    let mut slot = div().relative().h(px(if skin.clean { 26. } else { 32. }));
    if show_prev {
        slot = slot.child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .child(cluster(state.prev_mode, skin, cx, false))
                .with_animation(format!("agm-ctrl-out-{rev}"), play(240), |el, t| {
                    el.opacity(1. - t)
                }),
        );
    }
    slot.child(
        div()
            .child(cluster(state.mode, skin, cx, true))
            .with_animation(format!("agm-ctrl-in-{rev}"), play(380), |el, t| {
                el.opacity(t)
            }),
    )
    .into_any_element()
}
fn cluster(mode: Mode, skin: &Skin, cx: &mut Context<Gallery>, live: bool) -> AnyElement {
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(if skin.clean { 4. } else { 6. }));
    if skin.clean && matches!(mode, Mode::Running | Mode::Paused) {
        row = row.ml(px(4.));
    }
    match mode {
        Mode::Waiting => {
            row = row.child(button(
                "agm-decline",
                Btn::Plain,
                None,
                false,
                "Decline",
                Some("Esc"),
                Act::Decline,
                skin,
                cx,
                live,
            ));
            row = row.child(button(
                "agm-allow",
                Btn::Go,
                None,
                false,
                "Allow",
                Some("⏎"),
                Act::Allow,
                skin,
                cx,
                live,
            ));
        }
        Mode::Failed => {
            row = row.child(button(
                "agm-retry",
                Btn::Go,
                Some(Mark::Retry),
                false,
                "Try again",
                None,
                Act::Retry,
                skin,
                cx,
                live,
            ))
        }
        Mode::Running => {
            row = row.child(button(
                "agm-pause",
                Btn::Seg,
                Some(Mark::Pause),
                false,
                "Pause",
                None,
                Act::Pause,
                skin,
                cx,
                live,
            ));
            row = row.child(button(
                "agm-cancel",
                Btn::Seg,
                Some(Mark::Close),
                false,
                "Cancel",
                None,
                Act::Cancel,
                skin,
                cx,
                live,
            ));
        }
        Mode::Paused => {
            row = row.child(button(
                "agm-pause",
                Btn::Seg,
                Some(Mark::Play),
                false,
                "Resume",
                None,
                Act::Pause,
                skin,
                cx,
                live,
            ));
            row = row.child(button(
                "agm-cancel",
                Btn::Seg,
                Some(Mark::Close),
                false,
                "Cancel",
                None,
                Act::Cancel,
                skin,
                cx,
                live,
            ));
        }
        _ => {}
    }
    row.into_any_element()
}
#[derive(Clone, Copy)]
enum Btn {
    Plain,
    Go,
    Quiet,
    Seg,
}
fn button(
    id: &'static str,
    kind: Btn,
    icon: Option<Mark>,
    icon_after: bool,
    text: &'static str,
    key: Option<&'static str>,
    action: Act,
    skin: &Skin,
    cx: &mut Context<Gallery>,
    live: bool,
) -> AnyElement {
    let clean = skin.clean;
    let go = matches!(kind, Btn::Go);
    let quiet = matches!(kind, Btn::Quiet);
    let seg = matches!(kind, Btn::Seg);
    let height = if quiet && !clean {
        30.
    } else if seg && clean {
        24.
    } else if clean {
        26.
    } else {
        32.
    };
    let font = if seg && clean {
        11.5
    } else if clean {
        12.
    } else {
        13.
    };
    let (bg, fg) = match kind {
        Btn::Go => (skin.strong, skin.card),
        Btn::Seg if clean => (skin.lane, skin.text),
        Btn::Plain if clean => (hue(0x00000000), skin.text),
        Btn::Quiet => (hue(0x00000000), if clean { skin.muted } else { skin.text }),
        _ => (skin.card, skin.ink),
    };
    let mut el = div()
        .h(px(height))
        .rounded(px(if clean { 7. } else { 10. }))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(if seg && clean { 4. } else { 5. }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(font))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer();
    el = if seg && clean {
        el.pl(px(7.)).pr(px(9.))
    } else if go && !clean {
        el.pl(px(12.)).pr(px(10.))
    } else if seg && !clean {
        el.pl(px(10.)).pr(px(12.))
    } else {
        el.px(px(if go || !clean && !quiet {
            if clean {
                10.
            } else {
                12.
            }
        } else {
            8.
        }))
    };
    if !clean && !go && !quiet {
        el = el.shadow(skin.btn_shadow.clone());
    }
    let click = live.then(|| {
        cx.listener(move |gallery, _, _, cx| {
            apply(&mut gallery.agent_monitor, action);
            cx.notify();
        })
    });
    let fill = skin.fill;
    let lane = skin.lane;
    let seg_bg = skin.seg;
    let ink = skin.ink;
    el = if go {
        el.hover(|style| style.opacity(0.86))
    } else if quiet || (clean && !seg) {
        el.hover(move |style| style.bg(fill).text_color(ink))
    } else if clean && seg {
        el.hover(move |style| style.bg(seg_bg).text_color(ink))
    } else {
        el.hover(move |style| style.bg(lane))
    };
    let glyph_px = match icon {
        Some(Mark::Pause | Mark::Play | Mark::Close) => 11.,
        _ => 12.,
    };
    let glyph = icon.map(|kind| {
        mark(
            kind,
            if go {
                skin.card
            } else if seg {
                skin.muted
            } else {
                fg
            },
            glyph_px,
            false,
        )
        .into_any_element()
    });
    if let Some(glyph) = glyph {
        if !icon_after {
            el = el.child(glyph);
        } else {
            el = el.child(text.to_string());
            el = el.child(glyph);
        }
    }
    if icon.is_none() || !icon_after {
        el = el.child(text.to_string());
    }
    if let Some(key) = key {
        el = el.child(kbd(key, go, skin));
    }
    if let Some(click) = click {
        el.id(id).on_click(click).into_any_element()
    } else {
        el.into_any_element()
    }
}
fn kbd(text: &str, go: bool, skin: &Skin) -> AnyElement {
    let mut el = div()
        .px(px(4.))
        .rounded(px(if skin.clean { 4. } else { 5. }))
        .text_size(px(if skin.clean { 10. } else { 10.5 }))
        .line_height(px(if skin.clean { 15. } else { 18. }))
        .flex()
        .items_center()
        .justify_center()
        .child(text.to_string());
    if !skin.clean {
        el = el
            .h(px(18.))
            .min_w(px(18.))
            .font_weight(FontWeight::NORMAL);
    }
    if go {
        el = el
            .bg(hue(if skin.clean { 0xffffff2e } else { 0xffffff29 }))
            .text_color(hue(0xffffffcc));
    } else if skin.clean {
        el = el.bg(skin.fill).text_color(skin.muted);
    } else {
        el = el
            .bg(skin.card)
            .text_color(skin.muted)
            .shadow(vec![shade(0., 0., 0., 1., 0xecececff, false)]);
    }
    el.into_any_element()
}
fn icon_btn(
    id: &'static str,
    glyph: Mark,
    size: f32,
    icon: f32,
    action: Act,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let hover_bg = if skin.clean { skin.fill } else { skin.lane };
    let ink = skin.ink;
    let color = if skin.clean || action == Act::Close {
        skin.faint
    } else {
        skin.muted
    };
    let radius = if skin.clean {
        6.
    } else if action == Act::Fold {
        9.
    } else {
        8.
    };
    let mut el = div()
        .id(id)
        .size(px(size))
        .rounded(px(radius))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(cx.listener(move |gallery, _, _, cx| {
            apply(&mut gallery.agent_monitor, action);
            cx.notify();
        }))
        .hover(move |style| style.bg(hover_bg).text_color(ink));
    if !skin.clean && action == Act::Fold {
        el = el.shadow(vec![shade(0., 0., 0., 1., 0xecececff, true)]);
    }
    el.child(mark(glyph, color, icon, false)).into_any_element()
}
fn bind_step(
    el: Div,
    id: String,
    key: u32,
    from_bar: bool,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    el.id(id)
        .cursor_pointer()
        .on_click(cx.listener(move |gallery, _, _, cx| {
            gallery.agent_monitor.toggle_open(key, from_bar);
            cx.notify();
        }))
        .on_hover(cx.listener(move |gallery, on, _, cx| {
            gallery.agent_monitor.point(key, *on);
            cx.notify();
        }))
}
struct Chip {
    mark: Mark,
    title: &'static str,
    sub: String,
    tone: u8,
}
fn collect_chips(state: &AgentMonitorState) -> Vec<Chip> {
    let mut chips: Vec<Chip> = Vec::new();
    for step in state
        .steps
        .iter()
        .filter(|step| step.state != StepState::Queued)
    {
        let tone = if step.state == StepState::Running && state.mode == Mode::Running {
            1
        } else {
            0
        };
        let sub = format!(
            "{} · {}",
            step.tool,
            if step.state == StepState::Failed {
                "Failed".into()
            } else {
                short(step_ms(state, step))
            }
        );
        if let Some(chip) = chips.iter_mut().find(|chip| chip.mark == step.mark) {
            chip.title = step.label;
            chip.sub = sub;
            if tone != 0 {
                chip.tone = tone;
            }
        } else {
            chips.push(Chip {
                mark: step.mark,
                title: step.label,
                sub,
                tone,
            });
        }
    }
    if state.mode == Mode::Waiting {
        if let Some(Phase::Ask { title, icon, .. }) = RUNS[state.run].phases.get(state.phase) {
            let sub = "Waiting on you".to_string();
            if let Some(chip) = chips.iter_mut().find(|chip| chip.mark == *icon) {
                chip.title = title;
                chip.sub = sub;
                chip.tone = 2;
            } else {
                chips.push(Chip {
                    mark: *icon,
                    title,
                    sub,
                    tone: 2,
                });
            }
        }
    }
    chips
}
fn folded(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let run = &RUNS[state.run];
    let height = if skin.clean { 44. } else { 48. };
    let rev = state.fold_gen;
    let mut bar = div()
        .id(format!("agm-bar-{rev}"))
        .relative()
        .flex()
        .items_center()
        .gap(px(12.))
        .cursor_pointer()
        .on_click(cx.listener(|gallery, _, _, cx| {
            apply(&mut gallery.agent_monitor, Act::Open);
            cx.notify();
        }));
    if skin.clean {
        bar = bar
            .pl(px(9.))
            .pr(px(12.))
            .rounded(px(13.))
            .bg(skin.card)
            .shadow(skin.card_shadow.clone())
            .child(face(run.mark, skin, true))
            .child(
                div()
                    .max_w(px(140.))
                    .ml(px(-4.))
                    .truncate()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(skin.strong)
                    .child(run.name),
            );
    } else {
        bar = bar
            .p(px(4.))
            .pr(px(14.))
            .rounded(px(16.))
            .bg(skin.tray)
            .child(
                div()
                    .h(px(40.))
                    .pl(px(5.))
                    .pr(px(12.))
                    .rounded(px(12.))
                    .bg(skin.card)
                    .shadow(skin.btn_shadow.clone())
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(face(run.mark, skin, true))
                    .child(
                        div()
                            .max_w(px(140.))
                            .truncate()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(skin.strong)
                            .child(run.name),
                    ),
            );
    }
    bar = bar.child(tool_row(state, skin, cx)).child(
        div().flex_none().child(fold_end(state, skin)),
    );
    bar.with_animation(format!("agm-bar-open-{rev}"), play(300), move |el, t| {
        el.opacity(t).h(px(height * (0.92 + 0.08 * t)))
    })
    .into_any_element()
}
fn fold_end(state: &AgentMonitorState, skin: &Skin) -> AnyElement {
    match state.mode {
        Mode::Finished => done_tag(
            Mark::Check,
            took(elapsed(state)),
            skin.green_bg,
            skin.green,
            1.8,
            skin,
        ),
        Mode::Waiting => done_tag(
            Mark::Warn,
            mode_label(state.mode).into(),
            skin.amber_bg,
            skin.amber,
            1.5,
            skin,
        ),
        Mode::Failed => done_tag(
            Mark::Close,
            mode_label(state.mode).into(),
            skin.red_bg,
            skin.red,
            1.8,
            skin,
        ),
        _ => fold_meta(state, skin),
    }
}
fn done_tag(
    kind: Mark,
    text: String,
    bg: Hsla,
    fg: Hsla,
    weight: f32,
    skin: &Skin,
) -> AnyElement {
    let h = if skin.clean { 22. } else { 26. };
    div()
        .h(px(h))
        .pl(px(if skin.clean { 6. } else { 8. }))
        .pr(px(if skin.clean { 8. } else { 10. }))
        .rounded(px(if skin.clean { 6. } else { 999. }))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(if skin.clean { 4. } else { 5. }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(if skin.clean { 12. } else { 12.5 }))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(mark_w(kind, fg, 11., false, weight))
        .child(text)
        .into_any_element()
}
fn fold_meta(state: &AgentMonitorState, skin: &Skin) -> AnyElement {
    let clocking = matches!(state.mode, Mode::Running | Mode::Paused);
    let text = if clocking {
        clock(elapsed(state))
    } else {
        mode_label(state.mode).to_string()
    };
    let color = if matches!(state.mode, Mode::Idle | Mode::Paused | Mode::Cancelled) {
        skin.muted
    } else {
        skin.ink
    };
    let size = if skin.clean { 12. } else { 13. };
    let body = if state.mode == Mode::Running {
        shimmer(
            text,
            format!("agm-bar-shine-{}", state.epoch),
            color,
            size,
            FontWeight::MEDIUM,
            None,
            80.,
            false,
        )
    } else {
        words(text, size, FontWeight::MEDIUM, color, None, false)
    };
    div()
        .min_w(px(if skin.clean { 34. } else { 36. }))
        .child(body)
        .into_any_element()
}
fn tool_row(state: &AgentMonitorState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let chips = collect_chips(state);
    let hidden = chips.len().saturating_sub(4);
    let mut row = div().flex().items_center();
    if hidden > 0 {
        row = row.child(
            div()
                .mr(px(4.))
                .text_size(px(if skin.clean { 10. } else { 11. }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if skin.clean { skin.faint } else { skin.muted })
                .child(format!("+{hidden}")),
        );
    }
    for (index, chip) in chips.iter().enumerate().skip(hidden) {
        row = row.child(tool_chip(state, chip, index == hidden, skin, cx));
    }
    row.into_any_element()
}
fn tool_chip(
    state: &AgentMonitorState,
    chip: &Chip,
    first: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let live = chip.tone != 0 || state.mode == Mode::Finished;
    let hot = state.tool_hot == Some(chip.mark as u8);
    let size = if skin.clean { 24. } else { 26. };
    let icon = if skin.clean { 12. } else { 13. };
    let margin = if first { 0. } else { -6. };
    let radius = if skin.clean { 7. } else { 8. };
    let mark_id = chip.mark as u8;
    let epoch = state.epoch;
    let mut shadow = skin.chip_shadow.clone();
    if hot {
        shadow.push(shade(0., 6., 12., -2., 0x00000024, false));
    }
    let mut el = div()
        .id(format!("agm-tool-{epoch}-{mark_id}"))
        .h(px(size))
        .rounded(px(radius))
        .flex_none()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .bg(skin.card)
        .shadow(shadow)
        .on_hover(cx.listener(move |gallery, on, _, cx| {
            gallery.agent_monitor.point_tool(mark_id, *on);
            cx.notify();
        }));
    if chip.tone == 2 {
        el = el.child(
            div()
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .right(px(0.))
                .bottom(px(0.))
                .rounded(px(radius))
                .bg(skin.amber_bg),
        );
    }
    el = el.child(div().opacity(if live { 1. } else { 0.4 }).child(mark(
        chip.mark,
        if live { skin.strong } else { skin.muted },
        icon,
        live && owns_color(chip.mark),
    )));
    if hot {
        el = el.child(
            div()
                .absolute()
                .bottom(px(size + 10.))
                .left(px(-30.))
                .w(px(180.))
                .px(px(if skin.clean { 10. } else { 11. }))
                .py(px(if skin.clean { 7. } else { 8. }))
                .rounded(px(if skin.clean { 9. } else { 11. }))
                .bg(skin.card)
                .shadow(skin.tip_shadow.clone())
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .truncate()
                        .text_size(px(if skin.clean { 12. } else { 13. }))
                        .line_height(px(if skin.clean { 16. } else { 18. }))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.strong)
                        .child(chip.title.to_string()),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(if skin.clean { 11. } else { 12. }))
                        .line_height(px(if skin.clean { 14. } else { 16. }))
                        .text_color(skin.muted)
                        .child(chip.sub.clone()),
                ),
        );
    }
    el.with_animation(
        format!("agm-join-{epoch}-{mark_id}"),
        Animation::new(Duration::from_millis(480)),
        move |el, t| {
            let eased = ease(t);
            let fade = if t < 0.4 { 0. } else { (t - 0.4) / 0.6 };
            el.w(px((size * eased).max(0.01)))
                .opacity(fade)
                .mt(px(if hot { -4. } else { 0. }))
                .ml(px(margin * eased))
        },
    )
    .into_any_element()
}
