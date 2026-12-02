//! Mission Timeline, matching the affectUI Clean and Default demos.
//!
//! The gallery calls `tick` every 50ms. The demo clock runs at 10×: a minute is
//! 60_000ms, the recap covers 45 minutes, the lanes cover the last 30, and a
//! live step lands every 2 minutes of sim time. The canvas is 1100 wide.
//! Clicks set `auto` to false. Needs-you marks pulse for 1600ms, running blocks
//! shimmer for 2200ms, a block pop fades in over 180ms, and a filter slides
//! rows over 420ms.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;

pub(crate) const C: f64 = 60_000.;
const SPEED: f64 = 10.;
pub(crate) const WINDOW: f64 = 45. * C;
const STEP: f64 = 2. * C;
const TICK_MS: f64 = 50.;
pub(crate) const LANE_SPAN: f64 = 30. * C;
const KEEP_TASK: f64 = 40. * C;
pub(crate) const ROOT: f32 = 1100.;
pub(crate) const SIDE: f32 = 340.;
const GAP: f32 = 16.;
pub(crate) const MAIN: f32 = ROOT - SIDE - GAP;
pub(crate) const NAMES: f32 = 196.;
pub(crate) const ROW: f32 = 48.;
pub(crate) const CHART_H: f32 = 96.;
const SIGMA: f32 = 0.022;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    Done,
    Running,
    Waiting,
    Failed,
}

impl Status {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::Running => "Running",
            Self::Waiting => "Needs you",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Done,
    Needs,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Running,
    Waiting,
    Failed,
}

impl Filter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Running => "Running",
            Self::Waiting => "Needs you",
            Self::Failed => "Failed",
        }
    }

    fn slug(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Failed => "failed",
        }
    }
}

const FILTERS: [Filter; 4] = [
    Filter::All,
    Filter::Running,
    Filter::Waiting,
    Filter::Failed,
];

#[derive(Clone, Copy)]
pub(crate) enum Mark {
    Claude,
    OpenAi,
    Gemini,
}

#[derive(Clone, Copy)]
pub(crate) enum Tool {
    Slack,
    Notion,
    Figma,
    GitHub,
    Hubspot,
    Stripe,
}

const SLACK: &[Tool] = &[Tool::Slack];
const NOTION: &[Tool] = &[Tool::Notion];
const GITHUB: &[Tool] = &[Tool::GitHub];
const HUB: &[Tool] = &[Tool::Hubspot];
const STRIPE: &[Tool] = &[Tool::Stripe];
const COPY_TOOLS: &[Tool] = &[Tool::Figma, Tool::Notion];
const KEY_TOOLS: &[Tool] = &[Tool::Stripe, Tool::GitHub];

pub(crate) struct Block {
    pub(crate) id: String,
    pub(crate) title: &'static str,
    pub(crate) status: Status,
    pub(crate) start: f64,
    pub(crate) end: Option<f64>,
    pub(crate) tools: &'static [Tool],
}

pub(crate) struct Agent {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) model: &'static str,
    pub(crate) mark: Mark,
    pub(crate) status: Status,
    pub(crate) task: &'static str,
    pub(crate) ask: Option<&'static str>,
    pub(crate) error: Option<&'static str>,
    pub(crate) started: f64,
    pub(crate) tasks: Vec<Block>,
}

impl Agent {
    fn matches(&self, filter: Filter) -> bool {
        match filter {
            Filter::All => true,
            Filter::Running => self.status == Status::Running,
            Filter::Waiting => matches!(self.status, Status::Waiting | Status::Failed),
            Filter::Failed => self.status == Status::Failed,
        }
    }
}

struct Ev {
    id: String,
    agent: &'static str,
    at: f64,
    kind: Kind,
    title: &'static str,
    count: Option<u32>,
}

#[derive(Clone, Copy)]
struct Beat {
    agent: &'static str,
    title: &'static str,
    count: Option<u32>,
    next: &'static str,
    tools: &'static [Tool],
}

const BEATS: [Beat; 3] = [
    Beat {
        agent: "support",
        title: "Answered support tickets",
        count: Some(6),
        next: "Answer the next tickets",
        tools: HUB,
    },
    Beat {
        agent: "writer",
        title: "Drafted the plan copy",
        count: None,
        next: "Tighten the FAQ",
        tools: COPY_TOOLS,
    },
    Beat {
        agent: "launch",
        title: "Shared the launch plan",
        count: None,
        next: "Coordinate the team",
        tools: SLACK,
    },
];

pub(super) struct MissionTimelineState {
    pub(crate) auto: bool,
    pub(crate) elapsed: f64,
    applied: u32,
    pub(crate) wall: f64,
    filter: Filter,
    agents: Vec<Agent>,
    events: Vec<Ev>,
    pub(crate) open_task: Option<String>,
    pub(crate) open_card: Option<&'static str>,
    pub(crate) scrub: Option<f32>,
    pub(crate) focus: RefCell<Option<String>>,
    pub(crate) chart_box: Rc<RefCell<(f32, f32)>>,
    pub(crate) shift: Vec<(&'static str, u16)>,
    pub(crate) shift_gen: u32,
}

impl MissionTimelineState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            elapsed: 0.,
            applied: 0,
            wall: wall_ms(),
            filter: Filter::All,
            agents: seed_agents(),
            events: seed_events(),
            open_task: None,
            open_card: None,
            scrub: None,
            focus: RefCell::new(None),
            chart_box: Rc::new(RefCell::new((0., 0.))),
            shift: Vec::new(),
            shift_gen: 0,
        }
    }

    fn note_rows(&mut self) {
        self.shift = self
            .agents
            .iter()
            .filter(|agent| agent.matches(self.filter))
            .enumerate()
            .map(|(i, agent)| (agent.id, i as u16))
            .collect();
        self.shift_gen = self.shift_gen.saturating_add(1);
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.elapsed += TICK_MS * SPEED;
        let due = (self.elapsed / STEP).floor() as u32;
        while self.applied < due {
            let at = (f64::from(self.applied) + 1.) * STEP;
            self.apply_beat(self.applied, at);
            self.applied += 1;
        }
    }

    fn apply_beat(&mut self, n: u32, at: f64) {
        let beat = BEATS[n as usize % BEATS.len()];
        let keep_tasks = at - KEEP_TASK;
        {
            let Some(agent) = self
                .agents
                .iter_mut()
                .find(|agent| agent.id == beat.agent && agent.status == Status::Running)
            else {
                return;
            };
            agent.tasks.retain(|block| match block.end {
                None => true,
                Some(end) => end > keep_tasks,
            });
            for block in &mut agent.tasks {
                if block.status == Status::Running {
                    block.status = Status::Done;
                    block.end = Some(at);
                }
            }
            agent.tasks.push(Block {
                id: format!("{}-{n}", beat.agent),
                title: beat.next,
                status: Status::Running,
                start: at,
                end: None,
                tools: beat.tools,
            });
        }
        let keep_events = at - WINDOW - C;
        self.events.retain(|event| event.at > keep_events);
        self.events.push(Ev {
            id: format!("live-{n}"),
            agent: beat.agent,
            at,
            kind: Kind::Done,
            title: beat.title,
            count: beat.count,
        });
    }

    pub(crate) fn decide(&mut self, id: &'static str, to: Status) {
        self.auto = false;
        self.note_rows();
        self.open_task = None;
        self.open_card = None;
        let running = to == Status::Running;
        {
            let Some(agent) = self.agents.iter_mut().find(|agent| agent.id == id) else {
                return;
            };
            if agent.status == to {
                return;
            }
            agent.status = to;
            agent.ask = None;
            agent.error = if running {
                None
            } else {
                Some("You rejected the request")
            };
            for block in &mut agent.tasks {
                if matches!(block.status, Status::Waiting | Status::Failed) {
                    if running {
                        block.status = Status::Running;
                        block.end = None;
                    } else {
                        block.status = Status::Failed;
                    }
                }
            }
        }
        if running {
            for event in &mut self.events {
                if event.agent == id && matches!(event.kind, Kind::Needs | Kind::Failed) {
                    event.kind = Kind::Done;
                }
            }
        }
    }
}

fn ago(minutes: f64) -> f64 {
    -minutes * C
}

fn block(
    id: &str,
    title: &'static str,
    status: Status,
    start_min: f64,
    end_min: Option<f64>,
    tools: &'static [Tool],
) -> Block {
    Block {
        id: id.into(),
        title,
        status,
        start: ago(start_min),
        end: end_min.map(ago),
        tools,
    }
}

fn seed_agents() -> Vec<Agent> {
    vec![
        Agent {
            id: "launch",
            name: "Launch lead",
            model: "Opus 5.5",
            mark: Mark::Claude,
            status: Status::Running,
            task: "Launch the new pricing page by Friday",
            ask: None,
            error: None,
            started: ago(26.),
            tasks: vec![
                block("plan", "Plan the launch", Status::Done, 26., Some(19.), NOTION),
                block("steer", "Coordinate the team", Status::Running, 18., None, SLACK),
            ],
        },
        Agent {
            id: "research",
            name: "Researcher",
            model: "Sonnet 5.5",
            mark: Mark::Claude,
            status: Status::Done,
            task: "Compare the pricing of five competitors",
            ask: None,
            error: None,
            started: ago(24.),
            tasks: vec![block("compare", "Competitor pricing", Status::Done, 24., Some(9.), NOTION)],
        },
        Agent {
            id: "writer",
            name: "Writer",
            model: "Sonnet 5.5",
            mark: Mark::Claude,
            status: Status::Running,
            task: "Write the copy for the three plans",
            ask: None,
            error: None,
            started: ago(18.),
            tasks: vec![block("copy", "Draft plan copy", Status::Running, 18., None, COPY_TOOLS)],
        },
        Agent {
            id: "release",
            name: "Release",
            model: "GPT-6 Sol",
            mark: Mark::OpenAi,
            status: Status::Waiting,
            task: "Merge the checkout fix",
            ask: Some("All 212 tests are green – merge to main?"),
            error: None,
            started: ago(14.),
            tasks: vec![block("merge", "Merge the checkout fix", Status::Waiting, 14., None, GITHUB)],
        },
        Agent {
            id: "support",
            name: "Support lead",
            model: "Sonnet 5.5",
            mark: Mark::Claude,
            status: Status::Running,
            task: "Answer the open tickets in the queue",
            ask: None,
            error: None,
            started: ago(29.),
            tasks: vec![block("queue", "Answer 38 tickets", Status::Running, 29., None, HUB)],
        },
        Agent {
            id: "billing",
            name: "Billing",
            model: "Sonnet 5.5",
            mark: Mark::Claude,
            status: Status::Failed,
            task: "Refund $240 to Acme Corp",
            ask: None,
            error: Some("Stripe declined the refund – the card on file expired"),
            started: ago(21.),
            tasks: vec![block("refund", "Refund Acme Corp", Status::Failed, 21., Some(17.), STRIPE)],
        },
        Agent {
            id: "ops",
            name: "Ops",
            model: "Gemini 3.8 Flash",
            mark: Mark::Gemini,
            status: Status::Waiting,
            task: "Rotate the API keys",
            ask: Some("Rotate the Stripe keys in production now?"),
            error: None,
            started: ago(11.),
            tasks: vec![
                block("crm", "Sync CRM", Status::Done, 28., Some(23.), HUB),
                block("keys", "Rotate API keys", Status::Waiting, 11., None, KEY_TOOLS),
            ],
        },
    ]
}

fn seed_events() -> Vec<Ev> {
    vec![
        Ev {
            id: "e1".into(),
            agent: "support",
            at: ago(40.),
            kind: Kind::Done,
            title: "Answered support tickets",
            count: Some(38),
        },
        Ev {
            id: "e6".into(),
            agent: "writer",
            at: ago(36.),
            kind: Kind::Done,
            title: "Drafted the plan names",
            count: Some(3),
        },
        Ev {
            id: "e3".into(),
            agent: "ops",
            at: ago(23.),
            kind: Kind::Done,
            title: "Synced the CRM",
            count: Some(1312),
        },
        Ev {
            id: "e4".into(),
            agent: "billing",
            at: ago(17.),
            kind: Kind::Failed,
            title: "Refund to Acme Corp",
            count: None,
        },
        Ev {
            id: "e5".into(),
            agent: "release",
            at: ago(14.),
            kind: Kind::Needs,
            title: "Merge the checkout fix",
            count: None,
        },
        Ev {
            id: "e7".into(),
            agent: "ops",
            at: ago(11.),
            kind: Kind::Needs,
            title: "Rotate the API keys",
            count: None,
        },
        Ev {
            id: "e2".into(),
            agent: "research",
            at: ago(9.),
            kind: Kind::Done,
            title: "Compared competitor pricing",
            count: None,
        },
    ]
}

fn wall_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64() * 1000.)
        .unwrap_or(0.)
}

pub(crate) fn format_ms(ms: f64) -> String {
    let minutes = (ms / C).round().max(0.) as i64;
    if minutes < 60 {
        return format!("{minutes}m");
    }
    let hours = minutes / 60;
    let rest = minutes % 60;
    if hours < 24 {
        return if rest == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {rest}m")
        };
    }
    let days = hours / 24;
    let hour = hours % 24;
    if hour == 0 {
        format!("{days}d")
    } else {
        format!("{days}d {hour}h")
    }
}

pub(crate) fn elapsed_label(ms: f64) -> String {
    let t = (ms / 1000.).floor().max(0.) as i64;
    if t < 60 {
        return format!("{t}s");
    }
    let minutes = t / 60;
    if minutes < 60 {
        return format!("{minutes}m {:02}s", t % 60);
    }
    let hours = minutes / 60;
    if hours < 24 {
        return format!("{hours}h {:02}m", minutes % 60);
    }
    format!("{}d {}h", hours / 24, hours % 24)
}

fn clock_label(ms: f64) -> String {
    let civil = crate::previews::permission_request::civil_from_ms(ms.round() as i64);
    let pm = civil.hour >= 12;
    let h = match civil.hour % 12 {
        0 => 12,
        hour => hour,
    };
    format!("{h}:{:02} {}", civil.min, if pm { "PM" } else { "AM" })
}

fn weight(kind: Kind, count: Option<u32>) -> f32 {
    match kind {
        Kind::Done => 0.7 + (count.unwrap_or(1) as f32 + 1.).log10() * 0.45,
        Kind::Needs | Kind::Failed => 1.05,
    }
}

fn curve(bumps: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let samples: Vec<f32> = (0..121)
        .map(|i| {
            let t = i as f32 / 120.;
            bumps
                .iter()
                .map(|(at, w)| w * (-(t - at).powi(2) / (2. * SIGMA * SIGMA)).exp())
                .sum::<f32>()
                + 0.04
        })
        .collect();
    let peak = samples.iter().copied().fold(0.2_f32, f32::max);
    samples
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f32 / 120., (98. - v / peak * 84.) / 100.))
        .collect()
}

fn y_at(pts: &[(f32, f32)], t: f32) -> f32 {
    if pts.is_empty() {
        return 0.9;
    }
    let i = (t.clamp(0., 1.) * 120.).round() as usize;
    pts[i.min(pts.len() - 1)].1
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn emphasis(clean: bool) -> FontWeight {
    if clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    }
}

pub(crate) fn line(
    text: impl Into<String>,
    h: f32,
    size: f32,
    weight: FontWeight,
    color: Hsla,
) -> Div {
    div()
        .h(px(h))
        .flex()
        .items_center()
        .line_height(px(h))
        .text_size(px(size))
        .font_weight(weight)
        .text_color(color)
        .child(text.into())
}

pub(crate) fn clip(
    text: impl Into<String>,
    h: f32,
    size: f32,
    weight: FontWeight,
    color: Hsla,
) -> Div {
    line(text, h, size, weight, color)
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
}

pub(crate) struct Skin {
    pub(crate) clean: bool,
    pub(crate) ink: Hsla,
    pub(crate) text: Hsla,
    pub(crate) muted: Hsla,
    pub(crate) faint: Hsla,
    pub(crate) strong: Hsla,
    pub(crate) card: Hsla,
    pub(crate) track: Hsla,
    pub(crate) line: Hsla,
    pub(crate) fill: Hsla,
    pub(crate) done: Hsla,
    pub(crate) solid: Hsla,
    pub(crate) on_solid: Hsla,
    pub(crate) run_bg: Hsla,
    pub(crate) run_fg: Hsla,
    pub(crate) run_edge: Hsla,
    pub(crate) warn_bg: Hsla,
    pub(crate) warn_fg: Hsla,
    pub(crate) danger_bg: Hsla,
    pub(crate) danger_fg: Hsla,
    pub(crate) tray: Hsla,
    pub(crate) spark: Hsla,
    pub(crate) area: Hsla,
    pub(crate) stroke: Hsla,
    pub(crate) grid: Hsla,
    pub(crate) dot: Hsla,
    pub(crate) dot_needs: Hsla,
    pub(crate) dot_failed: Hsla,
    pub(crate) cursor: Hsla,
    pub(crate) soft: Hsla,
    pub(crate) amber: Hsla,
    pub(crate) red: Hsla,
    pub(crate) tip: Hsla,
    pub(crate) tip_text: Hsla,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let c = |default: u32, clean_c: u32| hue(if clean { clean_c } else { default });
    Skin {
        clean,
        ink: c(0x171717ff, 0x000000e0),
        text: c(0x6b6b6bff, 0x0000009c),
        muted: c(0x8a8a8aff, 0x00000073),
        faint: c(0xb8b8b8ff, 0x00000045),
        strong: c(0x171717ff, 0x000000ff),
        card: hue(0xffffffff),
        track: c(0xf0f0f0ff, 0x0000000d),
        line: c(0xecececff, 0x0000000f),
        fill: c(0xecececff, 0x0000000f),
        done: c(0xf2f2f3ff, 0x0000000d),
        solid: c(0x171717ff, 0x000000e0),
        on_solid: c(0xffffffff, 0xfcfcfcff),
        run_bg: c(0x0190fe1a, 0x008ff519),
        run_fg: c(0x4fb0feff, 0x006dcbf2),
        run_edge: c(0x0190fe8c, 0x0060e280),
        warn_bg: c(0xfff1e0ff, 0xff9c0029),
        warn_fg: hue(0xb25e00ff),
        danger_bg: c(0xfdeceaff, 0xf52b0018),
        danger_fg: c(0xc4320aff, 0xd72400da),
        tray: c(0xf0f0f0ff, 0xf4f4f5ff),
        spark: hue(0x0060e2c3),
        area: c(0x1717170f, 0x00000012),
        stroke: c(0x8a8a8aff, 0x0000006b),
        grid: c(0xf0f0f0ff, 0x0000000b),
        dot: c(0x525252ff, 0x0000008c),
        dot_needs: c(0xe6730eff, 0xf28a2eff),
        dot_failed: c(0xb25e00ff, 0xf04438ff),
        cursor: c(0xd4d4d4ff, 0x00000038),
        soft: c(0xf4f4f4ff, 0x0000000d),
        amber: hue(0xe8b000ff),
        red: hue(0xf04438ff),
        tip: c(0x171717eb, 0x18181beb),
        tip_text: hue(0xfafafaff),
    }
}

pub(crate) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

/// Shadow the mission-timeline page puts on the recap and the lane card.
pub(crate) fn page_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        card_shadow(false)
    }
}

pub(crate) fn inbox_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xe9e9ecff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0xa651f00a)).blur_radius(px(2.)),
        ]
    } else {
        card_shadow(false)
    }
}

pub(crate) fn chip_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000f)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xe6e6e6ff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    }
}

fn shown<'a>(state: &'a MissionTimelineState) -> Vec<&'a Agent> {
    state
        .agents
        .iter()
        .filter(|agent| agent.matches(state.filter))
        .collect()
}

pub(crate) fn inbox_agents<'a>(state: &'a MissionTimelineState) -> Vec<&'a Agent> {
    shown(state)
        .into_iter()
        .filter(|agent| matches!(agent.status, Status::Waiting | Status::Failed))
        .collect()
}

fn agent_on(state: &MissionTimelineState, id: &str) -> bool {
    state
        .agents
        .iter()
        .any(|agent| agent.id == id && agent.matches(state.filter))
}

pub(crate) fn hot_agent(state: &MissionTimelineState) -> Option<&'static str> {
    let id = state.focus.borrow().clone()?;
    state
        .events
        .iter()
        .find(|event| event.id == id)
        .map(|event| event.agent)
}

pub(super) fn mission_timeline_view(
    state: &MissionTimelineState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let people = shown(state);
    let lane_h = (if sk.clean { 86.5 } else { 90. }) + people.len() as f32 * ROW;
    div()
        .w(px(ROOT))
        .flex()
        .flex_col()
        .gap(px(GAP))
        .font_family("Inter")
        .text_size(px(if sk.clean { 13. } else { 14. }))
        .text_color(sk.ink)
        .child(filter_bar(state, &sk, cx))
        .child(recap(state, &sk, cx))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(GAP))
                .child(super::mission_timeline_stage::lanes(
                    state, &people, &sk, cx,
                ))
                .child(super::mission_timeline_stage::inbox(state, lane_h, &sk, cx)),
        )
        .into_any_element()
}

fn filter_bar(state: &MissionTimelineState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut chips = Vec::new();
    for filter in FILTERS {
        let count = state
            .agents
            .iter()
            .filter(|agent| agent.matches(filter))
            .count();
        let on = state.filter == filter;
        let disabled = count == 0 && filter != Filter::All;
        let h = 28.;
        let mut chip = div()
            .id(format!("mt-filter-{}", filter.slug()))
            .h(px(h))
            .px(px(if sk.clean { 10. } else { 12. }))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .rounded(px(if sk.clean { 7. } else { 999. }))
            .text_size(px(12.5))
            .font_weight(FontWeight::MEDIUM)
            .child(chip_text(
                filter.label(),
                h,
                if on { sk.ink } else { sk.text },
            ))
            .child(chip_text(count.to_string(), h, sk.muted));
        if on {
            chip = chip.bg(sk.card).shadow(chip_shadow(sk.clean));
        }
        chips.push(if disabled {
            chip.opacity(0.45).into_any_element()
        } else {
            chip.cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.mission_timeline.note_rows();
                    g.mission_timeline.auto = false;
                    g.mission_timeline.filter = filter;
                    cx.notify();
                }))
                .into_any_element()
        });
    }
    div()
        .w(px(ROOT))
        .flex()
        .items_center()
        .gap(px(16.))
        .child(clip("Mission timeline", 22., 15., FontWeight::MEDIUM, sk.ink).flex_1())
        .child(
            div()
                .flex()
                .gap(px(2.))
                .p(px(if sk.clean { 2. } else { 3. }))
                .rounded(px(if sk.clean { 9. } else { 999. }))
                .bg(sk.track)
                .children(chips),
        )
        .into_any_element()
}

fn chip_text(label: impl Into<String>, h: f32, color: Hsla) -> AnyElement {
    div()
        .h(px(h))
        .flex()
        .items_center()
        .line_height(px(h))
        .text_color(color)
        .child(label.into())
        .into_any_element()
}

pub(crate) struct Plot {
    pub(crate) id: String,
    pub(crate) t: f32,
    pub(crate) y: f32,
    pub(crate) kind: Kind,
    pub(crate) label: String,
}

fn recap(state: &MissionTimelineState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let start = state.elapsed - WINDOW;
    let events: Vec<&Ev> = state
        .events
        .iter()
        .filter(|event| event.at >= start && agent_on(state, event.agent))
        .collect();
    let mut done = 0;
    let mut needs = 0;
    let mut failed = 0;
    for event in &events {
        match event.kind {
            Kind::Done => done += 1,
            Kind::Needs => needs += 1,
            Kind::Failed => failed += 1,
        }
    }
    let bumps: Vec<(f32, f32)> = events
        .iter()
        .map(|event| {
            let t = ((event.at - start) / WINDOW).clamp(0., 1.) as f32;
            (t, weight(event.kind, event.count))
        })
        .collect();
    let pts = curve(&bumps);
    let mut plots = Vec::new();
    for event in &events {
        let t = ((event.at - start) / WINDOW).clamp(0., 1.) as f32;
        plots.push(Plot {
            id: event.id.clone(),
            t,
            y: y_at(&pts, t),
            kind: event.kind,
            label: format!("{} · {}", clock_label(state.wall + event.at), event.title),
        });
    }
    let since = clock_label(state.wall + start);
    let until = clock_label(state.wall + state.elapsed);
    let head = super::mission_timeline_stage::recap_head(sk, &since, done, needs, failed);
    let chart = super::mission_timeline_stage::recap_chart(state, sk, pts, plots, cx);
    let ends = div()
        .mt(px(4.))
        .flex()
        .justify_between()
        .text_size(px(if sk.clean { 10.5 } else { 11. }))
        .line_height(px(14.))
        .text_color(if sk.clean { sk.faint } else { hue(0xb5b5b5ff) })
        .child(since)
        .child(until);
    let card = div()
        .pt(px(16.))
        .px(px(16.))
        .pb(px(12.))
        .rounded(px(if sk.clean { 14. } else { 16. }))
        .bg(sk.card)
        .shadow(page_shadow(sk.clean))
        .child(head)
        .child(chart)
        .child(ends);
    if sk.clean {
        card.w(px(ROOT)).into_any_element()
    } else {
        div()
            .w(px(ROOT))
            .p(px(4.))
            .rounded(px(20.))
            .bg(sk.tray)
            .child(card)
            .into_any_element()
    }
}
