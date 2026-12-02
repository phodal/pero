//! Agent Handoff — relay paths, a scripted queue, and drag-to-reassign.
//! Gallery field `agent_handoff`. `tick` is 50ms. A click sets `auto = false`.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;

const TICK: f32 = 50.;
const WORK: f32 = 3_000.;
const GAP: f32 = 1_750.;
const IDLE_START: f32 = 1_400.;
const IDLE_RESET: f32 = 6_100.;
const HIDE: f32 = 850.;
const STREAK: f32 = 1_000.;
const RATES: [f32; 3] = [0.0031, 0.0017, 0.0011];
const BASE: [f32; 3] = [1.24, 0.57, 0.30];
const NOTES: [&str; 3] = ["Reading sources", "Drafting", "Checking claims"];
const QUOTES: &str = "Over the Writer's 32k context budget – summarized away before the handoff.";
const SOURCES: &str =
    "Only the draft went on – the sources behind its numbers stayed with the Researcher's notes.";
const EDGE: &str = "Cut when the replies were summarized – they were in the long tail.";
const ARROW: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 6h7M7 3.5 9.5 6 7 8.5"/></svg>"#;
const CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"><path d="m3.5 3.5 5 5m0-5-5 5"/></svg>"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TaskStatus {
    Todo,
    Working,
    Done,
    Warning,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Source,
    Fact,
    Decision,
    Note,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Logo {
    Claude,
    OpenAi,
    Gemini,
    Slack,
    Notion,
    Github,
    Linear,
    Sheets,
}

#[derive(Clone, Copy)]
struct Run {
    status: TaskStatus,
    agent: Option<u8>,
    note: Option<&'static str>,
}
#[derive(Clone, Copy)]
struct Item {
    id: &'static str,
    label: &'static str,
    kind: Kind,
    lost: bool,
    why: Option<&'static str>,
}
struct Handoff {
    key: u32,
    from: u8,
    to: u8,
    task: u8,
    items: Vec<Item>,
    born: f32,
}
#[derive(Clone, Copy)]
struct Job {
    task: u8,
    agent: u8,
    since: f32,
    billed: f32,
}
#[derive(Clone, Copy)]
struct Wake {
    task: u8,
    agent: u8,
    at: f32,
}
#[derive(Clone, Copy)]
struct Hold {
    hand: u32,
    task: u8,
    after: u8,
}
struct Drag {
    hand: u32,
    task: u8,
    after: u8,
    x: f32,
    y: f32,
    armed_x: f32,
    armed_y: f32,
    live: bool,
}

struct Origin {
    x: AtomicU32,
    y: AtomicU32,
    w: AtomicU32,
}
impl Origin {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            x: AtomicU32::new(0),
            y: AtomicU32::new(0),
            w: AtomicU32::new(0),
        })
    }
    fn set(&self, x: f32, y: f32, w: f32) {
        self.x.store(x.to_bits(), Ordering::Relaxed);
        self.y.store(y.to_bits(), Ordering::Relaxed);
        self.w.store(w.to_bits(), Ordering::Relaxed);
    }
    fn get(&self) -> (f32, f32, f32) {
        (
            f32::from_bits(self.x.load(Ordering::Relaxed)),
            f32::from_bits(self.y.load(Ordering::Relaxed)),
            f32::from_bits(self.w.load(Ordering::Relaxed)),
        )
    }
}

struct Tool {
    name: &'static str,
    logo: Logo,
    detail: &'static str,
}
struct Meta {
    title: &'static str,
    about: &'static str,
    logo: Logo,
    tools: &'static [Tool],
}
struct Agent {
    name: &'static str,
    model: &'static str,
    logo: Logo,
    about: &'static str,
}

const AGENTS: [Agent; 3] = [
    Agent {
        name: "Researcher",
        model: "Opus 5.5",
        logo: Logo::Claude,
        about: "Finds the sources, pulls the facts and decides the angle.",
    },
    Agent {
        name: "Writer",
        model: "GPT-5",
        logo: Logo::OpenAi,
        about: "Turns the brief into a first draft in the team’s voice.",
    },
    Agent {
        name: "Reviewer",
        model: "Gemini Pro",
        logo: Logo::Gemini,
        about: "Checks every claim against its source before it ships.",
    },
];
const MACRO_TOOLS: &[Tool] = &[
    Tool {
        name: "Read refund threads in #support",
        logo: Logo::Slack,
        detail: "50",
    },
    Tool {
        name: "Open the refund policy",
        logo: Logo::Notion,
        detail: "",
    },
];
const API_TOOLS: &[Tool] = &[
    Tool {
        name: "Read the merged pull requests",
        logo: Logo::Github,
        detail: "3",
    },
    Tool {
        name: "Look up the shipped issues",
        logo: Logo::Linear,
        detail: "5",
    },
    Tool {
        name: "Search the API docs",
        logo: Logo::Notion,
        detail: "",
    },
];
const ONBOARD_TOOLS: &[Tool] = &[
    Tool {
        name: "Read the first-run guide",
        logo: Logo::Notion,
        detail: "",
    },
    Tool {
        name: "Open the signup funnel sheet",
        logo: Logo::Sheets,
        detail: "",
    },
    Tool {
        name: "Search #feedback for onboarding",
        logo: Logo::Slack,
        detail: "14",
    },
];
const LOG_TOOLS: &[Tool] = &[
    Tool {
        name: "List the commits since v1",
        logo: Logo::Github,
        detail: "124",
    },
    Tool {
        name: "Read the closed issues",
        logo: Logo::Linear,
        detail: "38",
    },
    Tool {
        name: "Open the release template",
        logo: Logo::Notion,
        detail: "",
    },
];
const PRICE_TOOLS: &[Tool] = &[
    Tool {
        name: "Read the current pricing page",
        logo: Logo::Notion,
        detail: "",
    },
    Tool {
        name: "Open the plan comparison sheet",
        logo: Logo::Sheets,
        detail: "",
    },
    Tool {
        name: "Search #sales for objections",
        logo: Logo::Slack,
        detail: "12",
    },
];
const LAUNCH_TOOLS: &[Tool] = &[
    Tool {
        name: "Read the launch brief",
        logo: Logo::Notion,
        detail: "",
    },
    Tool {
        name: "Read the fallback pull request",
        logo: Logo::Github,
        detail: "",
    },
    Tool {
        name: "Open the latency numbers",
        logo: Logo::Sheets,
        detail: "",
    },
];
const CHURN_TOOLS: &[Tool] = &[
    Tool {
        name: "Read Acme’s support thread",
        logo: Logo::Slack,
        detail: "46",
    },
    Tool {
        name: "Look up the March incident",
        logo: Logo::Linear,
        detail: "",
    },
    Tool {
        name: "Read the postmortem",
        logo: Logo::Notion,
        detail: "",
    },
];
const META: [Meta; 7] = [
    Meta {
        title: "Support macro for refunds",
        about: "A saved reply for refund requests, in the tone of the last 50 good answers.",
        logo: Logo::Slack,
        tools: MACRO_TOOLS,
    },
    Meta {
        title: "API release notes",
        about: "Notes for the three endpoints shipped this week, with one example each.",
        logo: Logo::Github,
        tools: API_TOOLS,
    },
    Meta {
        title: "Onboarding email",
        about: "The first email a new team gets – one step, one link, no feature tour.",
        logo: Logo::Notion,
        tools: ONBOARD_TOOLS,
    },
    Meta {
        title: "Changelog v2",
        about: "Everything that changed since v1, grouped for people who skim.",
        logo: Logo::Github,
        tools: LOG_TOOLS,
    },
    Meta {
        title: "Pricing page copy",
        about: "New copy for the three plans – shorter, with the fallback feature up front.",
        logo: Logo::Notion,
        tools: PRICE_TOOLS,
    },
    Meta {
        title: "Launch post",
        about: "The routing API launch post – lead with fallback, back it with numbers.",
        logo: Logo::Notion,
        tools: LAUNCH_TOOLS,
    },
    Meta {
        title: "Reply to churned team",
        about: "Acme left after the outage in March – what happened and what changed since.",
        logo: Logo::Slack,
        tools: CHURN_TOOLS,
    },
];

fn kept(id: &'static str, label: &'static str, kind: Kind) -> Item {
    Item {
        id,
        label,
        kind,
        lost: false,
        why: None,
    }
}
fn dropped(id: &'static str, label: &'static str, kind: Kind, why: &'static str) -> Item {
    Item {
        id,
        label,
        kind,
        lost: true,
        why: Some(why),
    }
}
fn brief(task: u8) -> &'static str {
    match task {
        3 => "changelog-brief.md",
        4 => "pricing-brief.md",
        5 => "launch-brief.md",
        6 => "reply-brief.md",
        _ => "task-brief.md",
    }
}
fn fresh_items(stage: u8, task: u8, keep_quotes: bool, keep_sources: bool) -> Vec<Item> {
    if stage == 0 {
        vec![
            kept("brief", brief(task), Kind::File),
            kept("sources", "12 sources", Kind::Source),
            kept("angle", "Lead with fallback", Kind::Decision),
            if keep_quotes {
                kept("quotes", "3 user quotes", Kind::Note)
            } else {
                dropped("quotes", "3 user quotes", Kind::Note, QUOTES)
            },
        ]
    } else {
        vec![
            kept("draft", "Draft v1", Kind::File),
            kept("tone", "Tone: confident", Kind::Note),
            kept("p95", "p95 1.9s → 1.2s", Kind::Fact),
            if keep_sources {
                kept("sources2", "12 sources", Kind::Source)
            } else {
                dropped("sources2", "12 sources", Kind::Source, SOURCES)
            },
        ]
    }
}
fn seed() -> Vec<Handoff> {
    let born = -10_000.;
    let pass = |key, from, to, task, items| Handoff {
        key,
        from,
        to,
        task,
        items,
        born,
    };
    vec![
        pass(
            1,
            0,
            1,
            2,
            vec![
                kept("steps", "first-run.md", Kind::File),
                kept("drop", "Where teams drop off", Kind::Fact),
                kept("one", "One step only", Kind::Decision),
            ],
        ),
        pass(
            2,
            1,
            2,
            2,
            vec![
                kept("d0", "Email draft", Kind::File),
                kept("t0", "Tone: friendly", Kind::Note),
            ],
        ),
        pass(
            3,
            0,
            1,
            1,
            vec![
                kept("spec", "endpoints.yaml", Kind::File),
                kept("ex", "3 examples", Kind::Source),
                kept("aud", "Write for integrators", Kind::Decision),
            ],
        ),
        pass(
            4,
            0,
            1,
            0,
            vec![
                kept("good", "50 good replies", Kind::Source),
                kept("pol", "refund-policy.md", Kind::File),
                dropped("edge", "2 edge cases", Kind::Note, EDGE),
            ],
        ),
        pass(
            5,
            1,
            2,
            1,
            vec![
                kept("d", "Draft v2", Kind::File),
                kept("ex2", "3 examples", Kind::Source),
            ],
        ),
        pass(
            6,
            1,
            2,
            0,
            vec![
                kept("d2", "Macro draft", Kind::File),
                kept("t", "Tone: warm", Kind::Note),
            ],
        ),
    ]
}

fn hue(c: u32) -> Hsla {
    rgba(c).into()
}
fn sh(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

struct Skin {
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    well: Hsla,
    lane: Hsla,
    blue: Hsla,
    board_line: Hsla,
    board_ink: Hsla,
    board_text: Hsla,
    board_green: Hsla,
    board_amber: Hsla,
    link: Hsla,
    link_muted: Hsla,
    accent: Hsla,
    accent_bg: Hsla,
    glow: Hsla,
    red: Hsla,
    red_line: Hsla,
    red_bg: Hsla,
    tip: Hsla,
    tip_ink: Hsla,
    badge_bg: Hsla,
    agent_shadow: Vec<BoxShadow>,
    over_shadow: Vec<BoxShadow>,
    face_shadow: Vec<BoxShadow>,
    card_shadow: Vec<BoxShadow>,
    card_hot: Vec<BoxShadow>,
    peek_shadow: Vec<BoxShadow>,
    ghost_shadow: Vec<BoxShadow>,
    font: f32,
    agent_h: f32,
    top_h: f32,
    desc_h: f32,
    desc_size: f32,
    name_size: f32,
    model_size: f32,
    name_lh: f32,
    model_lh: f32,
    emphasis: FontWeight,
    status_h: f32,
    status_size: f32,
    status_radius: f32,
    now_h: f32,
    now_size: f32,
    now_px: f32,
    now_radius: f32,
    title_size: f32,
    agent_radius: f32,
    face_radius: f32,
    card_radius: f32,
    col_radius: f32,
    peek_radius: f32,
    item_h: f32,
    item_size: f32,
    item_radius: f32,
    why_radius: f32,
    lane_size: f32,
    top_gap: f32,
    title_lh: f32,
    tool_h: f32,
    count_size: f32,
    hairline: f32,
}

fn skin(look: Look) -> Skin {
    if look == Look::Default {
        Skin {
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xc2c2c2ff),
            well: hue(0xf5f5f5ff),
            lane: hue(0xf0f0f0ff),
            blue: hue(0x4fb0feff),
            board_line: hue(0xecececff),
            board_ink: hue(0x171717ff),
            board_text: hue(0x6b6b6bff),
            board_green: hue(0x1e8a4fff),
            board_amber: hue(0xe8b000ff),
            link: hue(0xa9d9ffff),
            link_muted: hue(0xd6d6d6ff),
            accent: hue(0x4fb0feff),
            accent_bg: hue(0xedf7ffff),
            glow: hue(0x0190fe73),
            red: hue(0xb25e00ff),
            red_line: hue(0xffb35cff),
            red_bg: hue(0xfdf1e3ff),
            tip: hue(0x171717ff),
            tip_ink: hue(0xffffffff),
            badge_bg: hue(0xa651f00f),
            agent_shadow: vec![sh(0., 0., 1., 0xecececff), sh(1., 2., 0., 0x0000000a)],
            over_shadow: vec![sh(0., 0., 1., 0xa9d9ffff), sh(12., 24., -12., 0x0060e224)],
            face_shadow: vec![sh(0., 0., 1., 0xecececff), sh(1., 2., 0., 0x0000000a)],
            card_shadow: vec![sh(0., 0., 1., 0xecececff), sh(1., 2., 0., 0xa651f00a)],
            card_hot: vec![sh(0., 0., 1., 0xdcdce1ff), sh(4., 14., -6., 0xa651f01f)],
            peek_shadow: vec![
                sh(0., 0., 1., 0xecececff),
                sh(18., 40., -14., 0xa651f047),
                sh(4., 10., -4., 0xa651f014),
            ],
            ghost_shadow: vec![sh(0., 0., 1., 0xecececff), sh(16., 32., -12., 0xa651f04d)],
            font: 14.,
            agent_h: 154.,
            top_h: 34.,
            desc_h: 40.,
            desc_size: 13.,
            name_size: 13.5,
            model_size: 12.,
            name_lh: 18.,
            model_lh: 16.,
            emphasis: FontWeight::SEMIBOLD,
            status_h: 20.,
            status_size: 11.5,
            status_radius: 6.,
            now_h: 34.,
            now_size: 13.,
            now_px: 10.,
            now_radius: 10.,
            title_size: 14.,
            agent_radius: 16.,
            face_radius: 8.,
            card_radius: 12.,
            col_radius: 16.,
            peek_radius: 18.,
            item_h: 26.,
            item_size: 13.,
            item_radius: 7.,
            why_radius: 10.,
            lane_size: 12.,
            top_gap: 6.,
            title_lh: 20.,
            tool_h: 28.,
            count_size: 12.,
            hairline: 1.,
        }
    } else {
        Skin {
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            well: hue(0x00000006),
            lane: hue(0xf4f4f5ff),
            blue: hue(0x4fb0feff),
            board_line: hue(0xe9e9ecff),
            board_ink: hue(0x1c1c1fff),
            board_text: hue(0x55555cff),
            board_green: hue(0x1e8a4fff),
            board_amber: hue(0xe8b000ff),
            link: hue(0x83c7feff),
            link_muted: hue(0x0000001f),
            accent: hue(0x0070d6ff),
            accent_bg: hue(0x0060e214),
            glow: hue(0x0060e273),
            red: hue(0xc4320aff),
            red_line: hue(0xf0443859),
            red_bg: hue(0xf044380d),
            tip: hue(0x18181bff),
            tip_ink: hue(0xffffffff),
            badge_bg: hue(0xa651f00f),
            agent_shadow: vec![
                sh(0., 0., 1., 0xefeeeeff),
                sh(10., 6., 0., 0x00000005),
                sh(5., 5., 0., 0x00000008),
                sh(1., 2., 0., 0x0000000a),
            ],
            over_shadow: vec![sh(0., 0., 1., 0x0060e252), sh(12., 24., -12., 0x0060e224)],
            face_shadow: vec![
                sh(0., 0., 0.5, 0x0000000f),
                sh(1., 1., -1., 0x0000001a),
                sh(1., 2., 0., 0x0000000d),
            ],
            card_shadow: vec![sh(0., 0., 1., 0xe9e9ecff), sh(1., 2., 0., 0xa651f00a)],
            card_hot: vec![sh(0., 0., 1., 0xdcdce1ff), sh(4., 14., -6., 0xa651f01f)],
            peek_shadow: vec![
                sh(0., 0., 1., 0xefeeeeff),
                sh(18., 40., -14., 0xa651f047),
                sh(4., 10., -4., 0xa651f014),
            ],
            ghost_shadow: vec![sh(0., 0., 1., 0xe9e9ecff), sh(16., 32., -12., 0xa651f04d)],
            font: 13.,
            agent_h: 144.,
            top_h: 30.,
            desc_h: 36.,
            desc_size: 12.5,
            name_size: 13.,
            model_size: 11.,
            name_lh: 16.,
            model_lh: 14.,
            emphasis: FontWeight::MEDIUM,
            status_h: 18.,
            status_size: 11.,
            status_radius: 4.,
            now_h: 32.,
            now_size: 12.,
            now_px: 9.,
            now_radius: 8.,
            title_size: 13.,
            agent_radius: 14.,
            face_radius: 7.,
            card_radius: 10.,
            col_radius: 14.,
            peek_radius: 16.,
            item_h: 24.,
            item_size: 12.,
            item_radius: 6.,
            why_radius: 8.,
            lane_size: 11.5,
            top_gap: 8.,
            title_lh: 18.,
            tool_h: 26.,
            count_size: 11.,
            hairline: 0.5,
        }
    }
}

pub(super) struct AgentHandoffState {
    pub(super) auto: bool,
    ms: f32,
    idle: f32,
    costs: [f32; 3],
    tasks: [Run; 7],
    handoffs: Vec<Handoff>,
    jobs: Vec<Job>,
    wakes: Vec<Wake>,
    next_key: u32,
    streak: [f32; 2],
    keep_quotes: bool,
    keep_sources: bool,
    open_card: Option<u32>,
    open_lost: Option<(u32, u8)>,
    peek: Option<u8>,
    hold: Option<Hold>,
    drag: Option<Drag>,
    over: Option<u8>,
    swallow: bool,
    origin: Arc<Origin>,
}

impl AgentHandoffState {
    pub(super) fn new() -> Self {
        let done = Run {
            status: TaskStatus::Done,
            agent: Some(2),
            note: Some("Looks good"),
        };
        let todo = Run {
            status: TaskStatus::Todo,
            agent: None,
            note: None,
        };
        Self {
            auto: true,
            ms: 160.,
            idle: 0.,
            costs: BASE,
            tasks: [done, done, done, todo, todo, todo, todo],
            handoffs: seed(),
            jobs: Vec::new(),
            wakes: Vec::new(),
            next_key: 7,
            streak: [0., 0.],
            keep_quotes: false,
            keep_sources: false,
            open_card: None,
            open_lost: None,
            peek: None,
            hold: None,
            drag: None,
            over: None,
            swallow: false,
            origin: Origin::new(),
        }
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.ms += TICK;
        let now = self.ms;
        let mut extra = [0f32; 3];
        for job in &mut self.jobs {
            while now - job.billed >= 100. {
                job.billed += 100.;
                extra[job.agent as usize] += RATES[job.agent as usize];
            }
        }
        for (cost, add) in self.costs.iter_mut().zip(extra) {
            *cost += add;
        }
        let due: Vec<usize> = self
            .jobs
            .iter()
            .enumerate()
            .filter(|(_, job)| now - job.since >= WORK)
            .map(|(i, _)| i)
            .collect();
        for index in due.into_iter().rev() {
            let job = self.jobs.remove(index);
            self.finish(job);
        }
        let due: Vec<usize> = self
            .wakes
            .iter()
            .enumerate()
            .filter(|(_, wake)| now >= wake.at)
            .map(|(i, _)| i)
            .collect();
        for index in due.into_iter().rev() {
            let wake = self.wakes.remove(index);
            self.begin(wake.task, wake.agent, false);
        }
        if self.busy() {
            return;
        }
        self.idle += TICK;
        if (self.idle - IDLE_START).abs() < 1. {
            if let Some(task) = self.last_todo() {
                self.begin(task, 0, true);
            }
        } else if self.idle >= IDLE_RESET && self.last_todo().is_none() {
            *self = Self::new();
        }
    }

    fn busy(&self) -> bool {
        !self.jobs.is_empty()
            || self
                .tasks
                .iter()
                .any(|task| task.status == TaskStatus::Working)
    }
    fn last_todo(&self) -> Option<u8> {
        self.tasks
            .iter()
            .enumerate()
            .rev()
            .find(|(_, task)| task.status == TaskStatus::Todo)
            .map(|(i, _)| i as u8)
    }
    fn next_todo(&self) -> Option<u8> {
        self.tasks
            .iter()
            .position(|task| task.status == TaskStatus::Todo)
            .map(|i| i as u8)
    }
    fn todo_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Todo)
            .count()
    }
    fn working(&self, agent: u8) -> Option<u8> {
        self.tasks
            .iter()
            .position(|task| task.status == TaskStatus::Working && task.agent == Some(agent))
            .map(|i| i as u8)
    }

    fn begin(&mut self, task: u8, agent: u8, reset_idle: bool) {
        self.jobs.retain(|job| job.task != task);
        self.wakes.retain(|wake| wake.task != task);
        self.tasks[task as usize] = Run {
            status: TaskStatus::Working,
            agent: Some(agent),
            note: Some(NOTES[agent as usize]),
        };
        self.jobs.push(Job {
            task,
            agent,
            since: self.ms,
            billed: self.ms,
        });
        if reset_idle {
            self.idle = 0.;
        }
        self.hold = None;
        self.drag = None;
        self.over = None;
    }

    fn finish(&mut self, job: Job) {
        if job.agent < 2 {
            let items = fresh_items(job.agent, job.task, self.keep_quotes, self.keep_sources);
            let key = self.next_key;
            self.next_key += 1;
            self.handoffs.push(Handoff {
                key,
                from: job.agent,
                to: job.agent + 1,
                task: job.task,
                items,
                born: self.ms,
            });
            self.streak[job.agent as usize] = self.ms;
            let run = &mut self.tasks[job.task as usize];
            run.agent = None;
            run.note = None;
            self.wakes.push(Wake {
                task: job.task,
                agent: job.agent + 1,
                at: self.ms + GAP,
            });
        } else {
            let warn = !self.keep_sources;
            let run = &mut self.tasks[job.task as usize];
            run.status = if warn {
                TaskStatus::Warning
            } else {
                TaskStatus::Done
            };
            run.note = Some(if warn {
                "2 claims unchecked"
            } else {
                "Looks good"
            });
        }
    }

    fn stop(&mut self) {
        self.auto = false;
    }

    fn press_card(&mut self, hand: u32, task: u8, after: u8, x: f32, y: f32, clicks: usize) {
        self.stop();
        if clicks >= 2 {
            self.open_card = if self.open_card == Some(hand) {
                None
            } else {
                Some(hand)
            };
            self.swallow = true;
            self.drag = None;
            self.hold = if self.hold.as_ref().is_some_and(|hold| hold.hand == hand) {
                None
            } else {
                Some(Hold { hand, task, after })
            };
            return;
        }
        self.drag = Some(Drag {
            hand,
            task,
            after,
            x,
            y,
            armed_x: x,
            armed_y: y,
            live: false,
        });
    }

    fn track(&mut self, x: f32, y: f32, agent_h: f32) {
        let (ox, oy, width) = self.origin.get();
        if width < 8. {
            return;
        }
        let hit = agent_at(x - ox, y - oy, width, agent_h);
        let after = self
            .drag
            .as_ref()
            .map(|drag| drag.after)
            .or_else(|| self.hold.as_ref().map(|hold| hold.after));
        self.over = hit.filter(|index| after.is_some_and(|after| *index > after));
        if let Some(drag) = &mut self.drag {
            let dx = x - drag.armed_x;
            let dy = y - drag.armed_y;
            if dx * dx + dy * dy > 25. {
                drag.live = true;
            }
            drag.x = x;
            drag.y = y;
        }
        if self.drag.as_ref().is_some_and(|drag| drag.live) {
            self.swallow = true;
        }
    }

    fn release(&mut self, x: f32, y: f32, agent_h: f32) {
        let drag = self.drag.take();
        if let Some(drag) = drag {
            if drag.live && self.over.is_some_and(|index| index > drag.after) {
                self.begin(drag.task, self.over.unwrap_or(0), true);
                return;
            }
        }
        self.track(x, y, agent_h);
    }

    fn click_card(&mut self, key: u32) {
        self.stop();
        if self.swallow {
            self.swallow = false;
            return;
        }
        self.open_card = if self.open_card == Some(key) {
            None
        } else {
            Some(key)
        };
        self.open_lost = None;
    }

    fn click_agent(&mut self, index: u8) {
        self.stop();
        if self.swallow {
            self.swallow = false;
            return;
        }
        if let Some(hold) = self.hold {
            if index > hold.after {
                self.begin(hold.task, index, true);
            }
            return;
        }
        let subject = self
            .working(index)
            .or(if index == 0 { self.next_todo() } else { None });
        if subject.is_some() {
            self.peek = if self.peek == Some(index) {
                None
            } else {
                Some(index)
            };
        }
    }

    fn toggle_lost(&mut self, key: u32, index: usize) {
        self.stop();
        let lost = self
            .handoffs
            .iter()
            .find(|hand| hand.key == key)
            .and_then(|hand| hand.items.get(index))
            .is_some_and(|item| item.lost);
        if !lost {
            return;
        }
        let mark = (key, index as u8);
        self.open_lost = if self.open_lost == Some(mark) {
            None
        } else {
            Some(mark)
        };
    }

    fn restore(&mut self, key: u32, index: usize) {
        self.stop();
        let id = self
            .handoffs
            .iter()
            .find(|hand| hand.key == key)
            .and_then(|hand| hand.items.get(index))
            .map(|item| item.id);
        if let Some(hand) = self.handoffs.iter_mut().find(|hand| hand.key == key) {
            if let Some(item) = hand.items.get_mut(index) {
                item.lost = false;
            }
        }
        match id {
            Some("quotes") => self.keep_quotes = true,
            Some("sources2") => self.keep_sources = true,
            _ => {}
        }
        self.open_lost = None;
    }

    fn column<'a>(&'a self, index: u8) -> Vec<&'a Handoff> {
        let mut rows: Vec<&Handoff> = self
            .handoffs
            .iter()
            .filter(|hand| hand.from == index && hand.to == index + 1)
            .collect();
        rows.reverse();
        rows.into_iter()
            .filter(|hand| self.ms - hand.born >= HIDE)
            .collect()
    }
}

fn agent_at(x: f32, y: f32, width: f32, agent_h: f32) -> Option<u8> {
    let third = width / 3.;
    for index in 0..3 {
        let card_w = (third - 16.).min(300.);
        let left = third * (index as f32 + 0.5) - card_w / 2.;
        if x >= left && x <= left + card_w && y >= 8. && y <= 8. + agent_h {
            return Some(index as u8);
        }
    }
    None
}
fn money(value: f32) -> String {
    if value > 0. && value < 0.001 {
        "<$0.001".into()
    } else if value < 0.01 {
        format!("${value:.3}")
    } else {
        format!("${value:.2}")
    }
}
fn plus(count: usize) -> String {
    if count > 999 {
        "+999+".into()
    } else {
        format!("+{count}")
    }
}
fn ui_ease(t: f32) -> f32 {
    bez(0.32, 0.72, 0.24, 1., t)
}
fn streak_ease(t: f32) -> f32 {
    bez(0.45, 0., 0.55, 1., t)
}
fn bez(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..5 {
        let u = 1. - t;
        let at = 3. * u * u * t * x1 + 3. * u * t * t * x2 + t * t * t;
        let dx = 3. * u * u * x1 + 6. * u * t * (x2 - x1) + 3. * t * t * (1. - x2);
        if dx.abs() < 1e-3 {
            break;
        }
        t = (t - (at - x) / dx).clamp(0., 1.);
    }
    let u = 1. - t;
    3. * u * u * t * y1 + 3. * u * t * t * y2 + t * t * t
}
fn comet(p: f32) -> f32 {
    if p <= 0. || p >= 1. {
        0.
    } else if p < 0.12 {
        p / 0.12
    } else if p > 0.85 {
        (1. - p) / 0.15
    } else {
        1.
    }
}

#[derive(Clone, Copy)]
struct RelayPaint {
    agent_h: f32,
    lifts: [f32; 3],
    passed: [bool; 2],
    age: [f32; 2],
    link: Hsla,
    muted: Hsla,
    accent: Hsla,
    glow: Hsla,
    card: Hsla,
}
enum Draw {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
}

fn bend(x0: f32, y0: f32, x1: f32, y1: f32, mid: f32) -> Vec<Draw> {
    let mut steps = vec![Draw::Move(x0, y0)];
    let dx = x1 - x0;
    if dx.abs() < 2. {
        steps.push(Draw::Line(x1, y1));
        return steps;
    }
    let a = 0_f32.max(
        10_f32
            .min(dx.abs() / 2.)
            .min((mid - y0).abs() - 1.)
            .min((y1 - mid).abs() - 1.),
    );
    let (o, s, c) = (dx.signum(), (mid - y0).signum(), (y1 - mid).signum());
    steps.push(Draw::Line(x0, mid - s * a));
    steps.push(Draw::Quad(x0 + o * a, mid, x0, mid));
    steps.push(Draw::Line(x1 - o * a, mid));
    steps.push(Draw::Quad(x1, mid + c * a, x1, mid));
    steps.push(Draw::Line(x1, y1));
    steps
}
struct Sample {
    x: f32,
    y: f32,
    d: f32,
}
fn samples(steps: &[Draw]) -> Vec<Sample> {
    let (mut out, mut x, mut y, mut d) = (Vec::new(), 0., 0., 0.);
    for step in steps {
        match *step {
            Draw::Move(px0, py0) => {
                x = px0;
                y = py0;
                out.push(Sample { x, y, d });
            }
            Draw::Line(x1, y1) => {
                d += (x1 - x).hypot(y1 - y);
                x = x1;
                y = y1;
                out.push(Sample { x, y, d });
            }
            Draw::Quad(x1, y1, cx, cy) => {
                for i in 1..=8 {
                    let t = i as f32 / 8.;
                    let u = 1. - t;
                    let nx = u * u * x + 2. * u * t * cx + t * t * x1;
                    let ny = u * u * y + 2. * u * t * cy + t * t * y1;
                    d += (nx - x).hypot(ny - y);
                    x = nx;
                    y = ny;
                    out.push(Sample { x, y, d });
                }
            }
        }
    }
    out
}
fn rounded(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(options) = &mut path.style {
        options.line_cap = LineCap::Round;
        options.line_join = LineJoin::Round;
    }
    path
}
fn paint_steps(steps: &[Draw], width: f32, color: Hsla, ox: f32, oy: f32, window: &mut Window) {
    let mut path = rounded(width);
    for step in steps {
        match *step {
            Draw::Move(x, y) => path.move_to(point(px(ox + x), px(oy + y))),
            Draw::Line(x, y) => path.line_to(point(px(ox + x), px(oy + y))),
            Draw::Quad(x, y, cx, cy) => path.curve_to(
                point(px(ox + x), px(oy + y)),
                point(px(ox + cx), px(oy + cy)),
            ),
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn paint_span(
    points: &[Sample],
    start: f32,
    end: f32,
    width: f32,
    color: Hsla,
    ox: f32,
    oy: f32,
    window: &mut Window,
) {
    if points.len() < 2 || end <= start {
        return;
    }
    let mut path = rounded(width);
    let mut pen = false;
    for pair in points.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let (from, to) = (a.d.max(start), b.d.min(end));
        if to <= from || (b.d - a.d).abs() < 0.001 {
            continue;
        }
        let (t0, t1) = ((from - a.d) / (b.d - a.d), (to - a.d) / (b.d - a.d));
        let (x0, y0) = (a.x + (b.x - a.x) * t0, a.y + (b.y - a.y) * t0);
        let (x1, y1) = (a.x + (b.x - a.x) * t1, a.y + (b.y - a.y) * t1);
        if !pen {
            path.move_to(point(px(ox + x0), px(oy + y0)));
            pen = true;
        }
        path.line_to(point(px(ox + x1), px(oy + y1)));
    }
    if pen {
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}
fn paint_comet(
    points: &[Sample],
    age: f32,
    delay: f32,
    accent: Hsla,
    glow: Hsla,
    ox: f32,
    oy: f32,
    window: &mut Window,
) {
    let local = age - delay;
    if !(0. < local && local < STREAK) || points.is_empty() {
        return;
    }
    let fade = comet(local / STREAK);
    if fade <= 0. {
        return;
    }
    let len = points.last().map(|point| point.d).unwrap_or(0.);
    let travel = streak_ease(local / STREAK);
    for i in 0..16 {
        let shift = i as f32 * 3.;
        let offset = (48. - shift) + ((-len - shift) - (48. - shift)) * travel;
        let alpha = (1. - (2. * i as f32 / 15. - 1.).abs()).max(0.06) * fade;
        paint_span(
            points,
            -offset,
            -offset + 3.4,
            5.,
            glow.opacity(alpha * 0.55),
            ox,
            oy,
            window,
        );
        paint_span(
            points,
            -offset,
            -offset + 3.4,
            2.,
            accent.opacity(alpha),
            ox,
            oy,
            window,
        );
    }
}
fn circle(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32) {
    let k = 0.55228475 * r;
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k), p(cx + k, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k, cy + r), p(cx - r, cy + k));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k), p(cx - k, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k, cy - r), p(cx + r, cy - k));
}
fn paint_dot(ox: f32, oy: f32, x: f32, y: f32, fill: Hsla, stroke: Hsla, window: &mut Window) {
    let mut body = PathBuilder::fill();
    circle(&mut body, ox, oy, x, y, 3.25);
    if let Ok(path) = body.build() {
        window.paint_path(path, fill);
    }
    let mut ring = rounded(1.5);
    circle(&mut ring, ox, oy, x, y, 3.25);
    if let Ok(path) = ring.build() {
        window.paint_path(path, stroke);
    }
}
fn paint_relay(bounds: Bounds<Pixels>, relay: RelayPaint, dots: bool, window: &mut Window) {
    let width = f32::from(bounds.size.width);
    if width < 8. {
        return;
    }
    let (ox, oy, third) = (
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        width / 3.,
    );
    let (floor, col_top) = (8. + relay.agent_h, 8. + relay.agent_h + 72.);
    for index in 0..2 {
        let (from_x, to_x, col_x) = (
            third * (index as f32 + 0.5),
            third * (index as f32 + 1.5),
            third * (index as f32 + 1.),
        );
        let (from_y, to_y) = (floor - relay.lifts[index], floor - relay.lifts[index + 1]);
        let mid = (from_y + (col_top - from_y) / 2.).round();
        let into = bend(from_x, from_y, col_x - 14., col_top, mid);
        let onward = bend(col_x + 14., col_top, to_x, to_y, mid);
        let color = if relay.passed[index] {
            relay.link
        } else {
            relay.muted
        };
        if dots {
            for (x, y) in [
                (from_x, from_y),
                (to_x, to_y),
                (col_x - 14., col_top),
                (col_x + 14., col_top),
            ] {
                paint_dot(ox, oy, x, y, relay.card, color, window);
            }
        } else {
            paint_steps(&into, 1.5, color, ox, oy, window);
            paint_steps(&onward, 1.5, color, ox, oy, window);
            if relay.passed[index] {
                paint_comet(
                    &samples(&into),
                    relay.age[index],
                    0.,
                    relay.accent,
                    relay.glow,
                    ox,
                    oy,
                    window,
                );
                paint_comet(
                    &samples(&onward),
                    relay.age[index],
                    HIDE,
                    relay.accent,
                    relay.glow,
                    ox,
                    oy,
                    window,
                );
            }
        }
    }
}

fn icon(svg_text: &str, size: f32, color: Hsla) -> AnyElement {
    svg()
        .data(svg_text.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(color)
        .into_any_element()
}
fn kind_icon(kind: Kind, lost: bool, sk: &Skin) -> AnyElement {
    let color = if lost { sk.red } else { sk.muted };
    if lost {
        return icon(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2"><circle cx="6" cy="6" r="4"/><path d="m3.2 8.8 5.6-5.6"/></svg>"#,
            12.,
            color,
        );
    }
    let path = match kind {
        Kind::File => {
            r#"<path d="M7 1.5H3.5a1 1 0 0 0-1 1v7a1 1 0 0 0 1 1h5a1 1 0 0 0 1-1V4Zm0 0V4h2.5"/>"#
        }
        Kind::Source => {
            r#"<path d="M5 7a1.8 1.8 0 0 0 2.6 0l1.4-1.4a1.8 1.8 0 0 0-2.6-2.6l-.4.4M7 5a1.8 1.8 0 0 0-2.6 0L3 6.4A1.8 1.8 0 0 0 5.6 9l.4-.4"/>"#
        }
        Kind::Fact => r#"<path d="M2.5 9.5v-3M5 9.5v-6M7.5 9.5V5M10 9.5V2.5"/>"#,
        Kind::Decision => r#"<path d="m3 6.2 2 2L9.2 4"/>"#,
        Kind::Note => r#"<path d="M2.5 3h7M2.5 6h7M2.5 9h4"/>"#,
    };
    icon(
        &format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round">{path}</svg>"#
        ),
        12.,
        color,
    )
}
fn status_icon(status: TaskStatus, key: u32, sk: &Skin) -> AnyElement {
    match status {
        TaskStatus::Todo => icon(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.4" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M6 1.6a4.4 4.4 0 0 1 0 8.8Z" fill="currentColor"/></svg>"#,
            11.,
            sk.blue,
        ),
        TaskStatus::Working => spinner(format!("ahc-st-{key}"), sk.blue, 11., 4.6, 1.6),
        TaskStatus::Warning => icon(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><path d="M6 1.6 11 10.2H1L6 1.6Z" fill="currentColor"/></svg>"#,
            11.,
            sk.board_amber,
        ),
        TaskStatus::Done => icon(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><circle cx="6" cy="6" r="3.4" fill="currentColor"/></svg>"#,
            11.,
            sk.board_green,
        ),
    }
}
fn spinner(id: impl Into<ElementId>, color: Hsla, side: f32, radius: f32, stroke: f32) -> AnyElement {
    let scale = side / 12.;
    let stroke_px = stroke * scale;
    let radius_px = radius * scale;
    let outer = (radius_px + stroke_px / 2.) * 2.;
    let inset = (side - outer) / 2.;
    div()
        .size(px(side))
        .relative()
        .flex_shrink_0()
        .child(
            div()
                .absolute()
                .top(px(inset))
                .left(px(inset))
                .size(px(outer))
                .rounded_full()
                .border(px(stroke_px))
                .border_color(color.opacity(0.25)),
        )
        .child(
            div()
                .absolute()
                .size(px(stroke_px))
                .rounded_full()
                .bg(color)
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(900)).repeat(),
                    move |dot, t| {
                        let angle = t * TAU;
                        let center = side / 2. - stroke_px / 2.;
                        dot.left(px(center + radius_px * angle.cos()))
                            .top(px(center + radius_px * angle.sin()))
                    },
                ),
        )
        .into_any_element()
}
fn quad(size: f32, colors: [u32; 4]) -> AnyElement {
    let dot = (size - 1.) / 2.;
    div()
        .size(px(size))
        .flex()
        .flex_wrap()
        .gap(px(1.))
        .child(div().size(px(dot)).rounded(px(1.)).bg(hue(colors[0])))
        .child(div().size(px(dot)).rounded(px(1.)).bg(hue(colors[1])))
        .child(div().size(px(dot)).rounded(px(1.)).bg(hue(colors[2])))
        .child(div().size(px(dot)).rounded(px(1.)).bg(hue(colors[3])))
        .into_any_element()
}
fn mark(logo: Logo, size: f32, tint: Hsla) -> AnyElement {
    match logo {
        Logo::Claude => div()
            .size(px(size))
            .rounded(px(size * 0.28))
            .bg(hue(0xd97757ff))
            .into_any_element(),
        Logo::OpenAi => div()
            .size(px(size))
            .rounded_full()
            .border_1()
            .border_color(tint)
            .into_any_element(),
        Logo::Gemini => quad(size, [0x4d8dffff, 0xff4d4dff, 0xf5c518ff, 0x1fa463ff]),
        Logo::Slack => quad(size, [0xe01e5aff, 0x36c5f0ff, 0x2eb67dff, 0xecb22eff]),
        Logo::Notion => div()
            .size(px(size))
            .rounded(px(2.))
            .bg(tint)
            .into_any_element(),
        Logo::Github => div()
            .size(px(size))
            .rounded_full()
            .bg(tint)
            .into_any_element(),
        Logo::Linear => div()
            .size(px(size))
            .rounded(px(size * 0.22))
            .bg(hue(0x5e6ad2ff))
            .into_any_element(),
        Logo::Sheets => div()
            .size(px(size))
            .rounded(px(2.))
            .bg(hue(0x1fa463ff))
            .into_any_element(),
    }
}
fn task_mark(logo: Logo, sk: &Skin) -> AnyElement {
    div()
        .w(px(14.))
        .h(px(18.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(mark(logo, 12., sk.blue))
        .into_any_element()
}
fn logo_box(logo: Logo, side: f32, glyph: f32, radius: f32, tint: Hsla, sk: &Skin) -> AnyElement {
    div()
        .size(px(side))
        .flex_shrink_0()
        .rounded(px(radius))
        .bg(sk.card)
        .shadow(sk.face_shadow.clone())
        .flex()
        .items_center()
        .justify_center()
        .child(mark(logo, glyph, tint))
        .into_any_element()
}
fn foot_word(state: &AgentHandoffState, task: u8, hand: u32) -> String {
    if state.hold.as_ref().is_some_and(|hold| hold.hand == hand) {
        return "Now tap an agent".into();
    }
    let run = &state.tasks[task as usize];
    match run.status {
        TaskStatus::Working => run
            .agent
            .map(|agent| format!("With {}", AGENTS[agent as usize].name))
            .unwrap_or_else(|| "Handing on".into()),
        TaskStatus::Todo => "Ready".into(),
        TaskStatus::Warning => run.note.unwrap_or("Needs attention").into(),
        TaskStatus::Done => run.note.unwrap_or("Done").into(),
    }
}

pub(super) fn agent_handoff_view(
    state: &AgentHandoffState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let agent_h = sk.agent_h;
    let width = state.origin.get().2;
    let narrow = width > 0. && width < 760.;
    let grabbing = state.drag.as_ref().is_some_and(|drag| drag.live);
    let holding = state.hold.is_some() || grabbing;
    let after = state
        .drag
        .as_ref()
        .map(|drag| drag.after)
        .or_else(|| state.hold.as_ref().map(|hold| hold.after));
    let mut lifts = [0., 0., 0.];
    if let Some(over) = state.over {
        lifts[over as usize] = 2.;
    }
    let passed = [
        state.handoffs.iter().any(|hand| hand.from == 0),
        state.handoffs.iter().any(|hand| hand.from == 1),
    ];
    let relay = RelayPaint {
        agent_h,
        lifts,
        passed,
        age: [state.ms - state.streak[0], state.ms - state.streak[1]],
        link: sk.link,
        muted: sk.link_muted,
        accent: sk.accent,
        glow: sk.glow,
        card: sk.card,
    };
    let origin = Arc::clone(&state.origin);
    let (back, front, col_top) = (relay, relay, 8. + agent_h + 72.);
    let mut root = div()
        .id("agent-handoff")
        .relative()
        .w_full()
        .h(px(col_top + 228.))
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(sk.text)
        .cursor(if grabbing {
            CursorStyle::ClosedHand
        } else {
            CursorStyle::Arrow
        })
        .on_mouse_move(cx.listener(move |gallery, event: &MouseMoveEvent, _, cx| {
            gallery.agent_handoff.track(
                f32::from(event.position.x),
                f32::from(event.position.y),
                agent_h,
            );
            cx.notify();
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |gallery, event: &MouseUpEvent, _, cx| {
                gallery.agent_handoff.release(
                    f32::from(event.position.x),
                    f32::from(event.position.y),
                    agent_h,
                );
                cx.notify();
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |gallery, event: &MouseUpEvent, _, cx| {
                gallery.agent_handoff.release(
                    f32::from(event.position.x),
                    f32::from(event.position.y),
                    agent_h,
                );
                cx.notify();
            }),
        )
        .child(
            div().absolute().inset_0().child(
                canvas(
                    move |bounds, _, _| {
                        origin.set(
                            f32::from(bounds.origin.x),
                            f32::from(bounds.origin.y),
                            f32::from(bounds.size.width),
                        )
                    },
                    move |bounds, _, window, _| paint_relay(bounds, back, false, window),
                )
                .size_full(),
            ),
        );
    let mut agents = div()
        .absolute()
        .top(px(8.))
        .left_0()
        .right_0()
        .h(px(agent_h))
        .flex();
    for index in 0..3u8 {
        agents = agents.child(agent_column(
            state,
            &sk,
            index,
            narrow,
            holding,
            after,
            lifts[index as usize],
            cx,
        ));
    }
    let mut columns = div()
        .absolute()
        .top(px(col_top))
        .left_0()
        .right_0()
        .h(px(228.))
        .flex()
        .child(div().w(relative(1. / 6.)).h_full().flex_shrink_0());
    for index in 0..2u8 {
        columns = columns.child(lane(state, &sk, index, cx));
    }
    columns = columns.child(div().flex_1().h_full());
    root = root.child(agents).child(columns).child(
        div().absolute().inset_0().child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| paint_relay(bounds, front, true, window),
            )
            .size_full(),
        ),
    );
    if let Some(drag) = &state.drag {
        if drag.live {
            let (ox, oy, _) = state.origin.get();
            let meta = &META[drag.task as usize];
            root = root.child(
                div()
                    .absolute()
                    .left(px(drag.x - ox - 28.))
                    .top(px(drag.y - oy - 16.))
                    .w(px(220.))
                    .py(px(10.))
                    .pl(px(10.))
                    .pr(px(12.))
                    .rounded(px(sk.card_radius))
                    .bg(sk.card)
                    .shadow(sk.ghost_shadow.clone())
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(task_mark(meta.logo, &sk))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(sk.title_size))
                            .line_height(px(sk.title_lh))
                            .font_weight(sk.emphasis)
                            .text_color(sk.board_ink)
                            .child(meta.title),
                    ),
            );
        }
    }
    root.into_any_element()
}

fn agent_column(
    state: &AgentHandoffState,
    sk: &Skin,
    index: u8,
    narrow: bool,
    holding: bool,
    after: Option<u8>,
    lift: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let working = state.working(index);
    let upcoming = if index == 0 { state.next_todo() } else { None };
    let blocked = holding && after.is_some_and(|after| index <= after);
    let cursor = if blocked {
        CursorStyle::OperationNotAllowed
    } else if holding {
        CursorStyle::DragCopy
    } else {
        CursorStyle::PointingHand
    };
    let mut card = div()
        .id(format!("ahc-agent-{index}"))
        .w_full()
        .max_w(px(300.))
        .h_full()
        .pt(px(14.))
        .pb(px(12.))
        .px(px(14.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(sk.agent_radius))
        .bg(sk.card)
        .shadow(if state.over == Some(index) {
            sk.over_shadow.clone()
        } else {
            sk.agent_shadow.clone()
        })
        .cursor(cursor)
        .on_click(cx.listener(move |gallery, _, _, cx| {
            gallery.agent_handoff.click_agent(index);
            cx.notify();
        }));
    if lift > 0. {
        card = card.mt(px(-lift));
    }
    if blocked {
        card = card.opacity(0.45);
    }
    card = card
        .child(agent_top(state, sk, index, working.is_some(), narrow))
        .child(agent_about(sk, index))
        .child(agent_now(state, sk, index, working, upcoming));
    let mut slot = div()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .px(px(8.))
        .flex()
        .justify_center()
        .child(card);
    if let Some(task) = working.or(upcoming).filter(|_| state.peek == Some(index)) {
        slot = slot.child(peek(state, sk, index, task, working.is_some(), cx));
    }
    slot.into_any_element()
}

fn agent_top(
    state: &AgentHandoffState,
    sk: &Skin,
    index: u8,
    live: bool,
    narrow: bool,
) -> AnyElement {
    let agent = &AGENTS[index as usize];
    let mut row = div()
        .h(px(sk.top_h))
        .flex()
        .items_center()
        .gap(px(sk.top_gap))
        .overflow_hidden()
        .child(logo_box(agent.logo, 26., 14., sk.face_radius, sk.ink, sk))
        .child(
            div()
                .flex_1()
                .min_w(px(sk.font * 3.))
                .child(
                    div()
                        .truncate()
                        .text_size(px(sk.name_size))
                        .line_height(px(sk.name_lh))
                        .font_weight(sk.emphasis)
                        .text_color(sk.strong)
                        .child(agent.name),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(sk.model_size))
                        .line_height(px(sk.model_lh))
                        .text_color(sk.muted)
                        .child(agent.model),
                ),
        )
        .child(cost_el(state, sk, index, live));
    if !(narrow && !live) {
        let mut badge = div()
            .h(px(sk.status_h))
            .flex_shrink_0()
            .rounded(px(sk.status_radius))
            .bg(if live { sk.accent_bg } else { sk.well })
            .flex()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .text_size(px(sk.status_size))
            .line_height(px(sk.status_h))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if live { sk.accent } else { sk.muted });
        badge = if narrow {
            badge.w(px(20.))
        } else {
            badge.px(px(6.))
        };
        if live {
            badge = badge.child(spinner(format!("ahc-spin-{index}"), sk.accent, 10., 4.25, 1.5));
        }
        if !narrow {
            badge = badge.child(if live { "Working" } else { "Idle" });
        }
        row = row.child(badge);
    }
    row.into_any_element()
}
fn cost_el(state: &AgentHandoffState, sk: &Skin, index: u8, live: bool) -> AnyElement {
    let text = div()
        .flex_shrink_0()
        .text_size(px(sk.status_size))
        .line_height(px(sk.model_lh))
        .text_color(sk.muted)
        .child(money(state.costs[index as usize]));
    if live {
        text.with_animation(
            format!("ahc-cost-{index}"),
            Animation::new(Duration::from_millis(1500)).repeat(),
            |el, t| el.opacity(0.62 + 0.38 * (t * TAU).sin().abs()),
        )
        .into_any_element()
    } else {
        text.into_any_element()
    }
}
fn agent_about(sk: &Skin, index: u8) -> AnyElement {
    div()
        .h(px(sk.desc_h))
        .overflow_hidden()
        .text_size(px(sk.desc_size))
        .line_height(px(sk.desc_h / 2.))
        .whitespace_normal()
        .text_color(sk.text)
        .child(AGENTS[index as usize].about)
        .into_any_element()
}
fn agent_now(
    state: &AgentHandoffState,
    sk: &Skin,
    index: u8,
    working: Option<u8>,
    upcoming: Option<u8>,
) -> AnyElement {
    let (key, body) = if let Some(task) = working {
        let note = state.tasks[task as usize].note.unwrap_or("");
        (
            format!("w-{task}-{note}"),
            now_body(
                sk,
                index,
                Some(META[task as usize].logo),
                META[task as usize].title,
                Some(note),
                true,
                None,
            ),
        )
    } else if let Some(task) = upcoming {
        (
            format!("u-{task}"),
            now_body(
                sk,
                index,
                Some(META[task as usize].logo),
                META[task as usize].title,
                None,
                false,
                Some(state.todo_count().saturating_sub(1)),
            ),
        )
    } else {
        (
            "idle".into(),
            div()
                .text_color(sk.faint)
                .child("Ready for a task")
                .into_any_element(),
        )
    };
    div()
        .h(px(sk.now_h))
        .px(px(sk.now_px))
        .overflow_hidden()
        .rounded(px(sk.now_radius))
        .bg(sk.lane)
        .flex()
        .items_center()
        .text_size(px(sk.now_size))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w_0()
                .with_animation(
                    format!("ahc-now-{index}-{key}"),
                    Animation::new(Duration::from_millis(380)).with_easing(ui_ease),
                    |el, t| el.opacity(t).mt(px((1. - t) * 14.)),
                )
                .child(body),
        )
        .into_any_element()
}
fn now_body(
    sk: &Skin,
    index: u8,
    logo: Option<Logo>,
    title: &str,
    note: Option<&str>,
    shine: bool,
    extra: Option<usize>,
) -> AnyElement {
    let mut row = div().w_full().flex().items_center().gap(px(6.)).min_w_0();
    if note.is_none() && extra.is_some() {
        row = row.child(div().flex_shrink_0().text_color(sk.faint).child("Up next"));
    }
    if let Some(logo) = logo {
        row = row.child(logo_box(logo, 16., 10., 4., sk.faint, sk));
    }
    row = row.child(
        div()
            .flex_shrink_0()
            .max_w(relative(0.55))
            .truncate()
            .font_weight(sk.emphasis)
            .text_color(sk.ink)
            .child(title.to_string()),
    );
    if let Some(note) = note {
        let note_el = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(sk.text)
            .child(note.to_string());
        row = row.child(if shine {
            note_el
                .with_animation(
                    format!("ahc-note-{index}"),
                    Animation::new(Duration::from_millis(1500)).repeat(),
                    |el, t| el.opacity(0.55 + 0.45 * (t * TAU).sin().abs()),
                )
                .into_any_element()
        } else {
            note_el.into_any_element()
        });
    }
    if let Some(extra) = extra {
        if extra > 0 {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .text_color(sk.muted)
                    .child(plus(extra)),
            );
        }
    }
    row.into_any_element()
}
fn peek(
    state: &AgentHandoffState,
    sk: &Skin,
    index: u8,
    task: u8,
    live: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let meta = &META[task as usize];
    let note = state.tasks[task as usize].note.unwrap_or("Working");
    let mut tools = div().flex().flex_col().gap(px(2.));
    for (tool_index, tool) in meta.tools.iter().enumerate() {
        let delay = tool_index as u64 * 40;
        let mut row = div()
            .h(px(sk.tool_h))
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(sk.item_size))
            .line_height(px(sk.tool_h))
            .child(logo_box(tool.logo, 16., 10., 4., sk.faint, sk))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .line_height(px(sk.tool_h))
                    .text_color(sk.ink)
                    .child(tool.name),
            );
        if !tool.detail.is_empty() {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .max_w(relative(0.45))
                    .truncate()
                    .line_height(px(sk.tool_h))
                    .text_color(sk.muted)
                    .child(tool.detail),
            );
        }
        tools = tools.child(row.with_animation(
            format!("ahc-tool-{index}-{tool_index}"),
            Animation::new(Duration::from_millis(260 + delay)).with_easing(move |t| {
                let start = delay as f32 / (260. + delay as f32);
                if t <= start {
                    0.
                } else {
                    ui_ease((t - start) / (1. - start))
                }
            }),
            |el, t| el.opacity(t).mt(px((1. - t) * 3.)),
        ));
    }
    div()
        .absolute()
        .top(px(sk.agent_h + 8.))
        .left(px(8.))
        .right(px(8.))
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .rounded(px(sk.peek_radius))
        .bg(sk.card)
        .shadow(sk.peek_shadow.clone())
        .with_animation(
            format!("ahc-peek-{index}"),
            Animation::new(Duration::from_millis(240)).with_easing(ui_ease),
            |el, t| el.opacity(t).mt(px((1. - t) * -4.)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .pl(px(2.))
                .child(logo_box(meta.logo, 16., 10., 4., sk.ink, sk))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(sk.title_size))
                        .line_height(px(sk.title_lh))
                        .font_weight(sk.emphasis)
                        .text_color(sk.strong)
                        .child(meta.title),
                )
                .child(
                    div()
                        .id(format!("ahc-peek-x-{index}"))
                        .size(px(22.))
                        .mt(px(-2.))
                        .mr(px(-2.))
                        .mb(px(-2.))
                        .rounded(px(sk.item_radius))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(sk.faint)
                        .cursor_pointer()
                        .on_click(cx.listener(move |gallery, _, _, cx| {
                            gallery.agent_handoff.stop();
                            gallery.agent_handoff.peek = None;
                            cx.notify();
                        }))
                        .child(icon(CLOSE, 12., sk.faint)),
                ),
        )
        .child(
            div()
                .pl(px(26.))
                .text_size(px(sk.item_size))
                .line_height(px(sk.name_lh))
                .text_color(sk.muted)
                .child(if live { note } else { "Up next" }),
        )
        .child(
            div()
                .mt(px(8.))
                .p(px(10.))
                .rounded(px(sk.card_radius))
                .bg(sk.lane)
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(sk.desc_size))
                        .line_height(px(sk.desc_h / 2.))
                        .whitespace_normal()
                        .text_color(sk.text)
                        .child(meta.about),
                )
                .child(
                    div()
                        .mt(px(4.))
                        .text_size(px(sk.count_size))
                        .line_height(px(sk.model_lh))
                        .font_weight(sk.emphasis)
                        .text_color(sk.faint)
                        .child("Tools"),
                )
                .child(tools),
        )
        .into_any_element()
}
fn lane(state: &AgentHandoffState, sk: &Skin, index: u8, cx: &mut Context<Gallery>) -> AnyElement {
    let rows = state.column(index);
    let count = rows.len();
    let (from, to) = (&AGENTS[index as usize], &AGENTS[index as usize + 1]);
    let mut cards = div().flex().flex_col().gap(px(4.));
    if rows.is_empty() {
        cards = cards.child(
            div()
                .pt(px(18.))
                .pb(px(20.))
                .text_size(px(sk.item_size))
                .text_center()
                .text_color(sk.faint)
                .child("Nothing handed over yet"),
        );
    }
    for hand in rows {
        cards = cards.child(card(state, sk, hand, index, cx));
    }
    div()
        .w(relative(1. / 3.))
        .h_full()
        .flex_shrink_0()
        .px(px(8.))
        .flex()
        .justify_center()
        .child(
            div()
                .relative()
                .w_full()
                .max_w(px(360.))
                .h_full()
                .p(px(4.))
                .overflow_hidden()
                .rounded(px(sk.col_radius))
                .bg(sk.lane)
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(30.))
                        .pl(px(8.))
                        .pr(px(6.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .min_w_0()
                                .text_size(px(sk.lane_size))
                                .font_weight(sk.emphasis)
                                .text_color(sk.muted)
                                .child(logo_box(from.logo, 16., 10., 4., sk.ink, sk))
                                .child(
                                    div()
                                        .min_w(px(sk.lane_size * 1.6))
                                        .max_w(relative(0.45))
                                        .truncate()
                                        .child(from.name),
                                )
                                .child(div().mx(px(2.)).child(icon(ARROW, 12., sk.faint)))
                                .child(logo_box(to.logo, 16., 10., 4., sk.ink, sk))
                                .child(
                                    div()
                                        .min_w(px(sk.lane_size * 1.6))
                                        .max_w(relative(0.45))
                                        .truncate()
                                        .child(to.name),
                                ),
                        )
                        .child(
                            div()
                                .h(px(18.))
                                .px(px(5.))
                                .min_w(px(20.))
                                .rounded(px(sk.item_radius))
                                .bg(sk.badge_bg)
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(sk.count_size))
                                .line_height(px(18.))
                                .font_weight(sk.emphasis)
                                .text_color(sk.text)
                                .child(count.to_string()),
                        ),
                )
                .child(cards)
                .child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(64.))
                        .bg(linear_gradient(
                            180.,
                            LinearColorStop {
                                color: sk.lane.opacity(0.),
                                percentage: 0.,
                            },
                            LinearColorStop {
                                color: sk.lane,
                                percentage: 1.,
                            },
                        )),
                ),
        )
        .into_any_element()
}
fn card(
    state: &AgentHandoffState,
    sk: &Skin,
    hand: &Handoff,
    after: u8,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (key, task) = (hand.key, hand.task);
    let open = state.open_card == Some(key);
    let held = state.hold.as_ref().is_some_and(|hold| hold.hand == key);
    let carried = state
        .drag
        .as_ref()
        .is_some_and(|drag| drag.live && drag.hand == key);
    let meta = &META[task as usize];
    let kept_labels: Vec<&str> = hand
        .items
        .iter()
        .filter(|item| !item.lost)
        .map(|item| item.label)
        .collect();
    let desc = if kept_labels.is_empty() {
        "All lost".into()
    } else {
        kept_labels.join(", ")
    };
    let word = foot_word(state, task, key);
    let mut header = div()
        .id(format!("ahc-card-{key}"))
        .w_full()
        .pt(px(9.))
        .pr(px(12.))
        .pb(px(9.))
        .pl(px(10.))
        .rounded(px(sk.card_radius))
        .flex()
        .flex_col()
        .gap(px(3.))
        .cursor(if carried {
            CursorStyle::ClosedHand
        } else {
            CursorStyle::OpenHand
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |gallery, event: &MouseDownEvent, _, cx| {
                gallery.agent_handoff.press_card(
                    key,
                    task,
                    after,
                    f32::from(event.position.x),
                    f32::from(event.position.y),
                    event.click_count,
                );
                cx.notify();
            }),
        )
        .on_click(cx.listener(move |gallery, _, _, cx| {
            gallery.agent_handoff.click_card(key);
            cx.notify();
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(task_mark(meta.logo, sk))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(sk.title_size))
                        .line_height(px(sk.title_lh))
                        .font_weight(sk.emphasis)
                        .text_color(sk.board_ink)
                        .child(meta.title),
                ),
        )
        .child(
            div()
                .pl(px(22.))
                .truncate()
                .text_size(px(sk.item_size))
                .line_height(px(sk.item_size + 5.))
                .text_color(sk.board_text)
                .child(desc),
        )
        .child(
            div()
                .mt(px(3.))
                .pl(px(22.))
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(sk.item_size))
                .text_color(sk.board_text)
                .child(status_icon(state.tasks[task as usize].status, key, sk))
                .child(div().flex_1().min_w_0().truncate().child(word)),
        );
    if carried {
        header = header.opacity(0.4);
    }
    if held {
        header = header.shadow(vec![
            BoxShadow::new(px(0.), px(0.), sk.link).spread_radius(px(1.5))
        ]);
    }
    let items = if open {
        items_block(state, sk, hand, cx)
    } else {
        div().h(px(0.)).overflow_hidden().into_any_element()
    };
    div()
        .w_full()
        .rounded(px(sk.card_radius))
        .bg(sk.card)
        .shadow(if open {
            sk.card_hot.clone()
        } else {
            sk.card_shadow.clone()
        })
        .with_animation(
            format!("ahc-drop-{key}"),
            Animation::new(Duration::from_millis(420)).with_easing(ui_ease),
            |el, t| el.opacity(t).mt(px((1. - t) * -6.)),
        )
        .child(header)
        .child(items)
        .into_any_element()
}
fn items_block(
    state: &AgentHandoffState,
    sk: &Skin,
    hand: &Handoff,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut list = div()
        .mx(px(10.))
        .mb(px(10.))
        .pt(px(8.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .border_t(px(sk.hairline))
        .border_color(sk.board_line);
    for (index, item) in hand.items.iter().enumerate() {
        let key = hand.key;
        let (lost, open) = (
            item.lost,
            item.lost && state.open_lost == Some((key, index as u8)),
        );
        let mut row = div()
            .id(format!("ahc-item-{key}-{index}"))
            .h(px(sk.item_h))
            .px(px(8.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(sk.item_radius))
            .bg(if lost { sk.red_bg } else { sk.well })
            .text_size(px(sk.item_size))
            .line_height(px(sk.item_h))
            .font_weight(sk.emphasis)
            .text_color(if lost { sk.text } else { sk.ink });
        if lost {
            row = row
                .cursor_pointer()
                .shadow(vec![BoxShadow::new(px(0.), px(0.), sk.red_line)
                    .spread_radius(px(sk.hairline))
                    .inset()])
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.agent_handoff.toggle_lost(key, index);
                    cx.notify();
                }));
        }
        let mut label = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .line_height(px(sk.item_h))
            .child(item.label);
        if lost {
            label = label.line_through();
        }
        let mut wrap = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(row.child(kind_icon(item.kind, lost, sk)).child(label));
        if open {
            let why = item.why.unwrap_or("It didn't make it to the next agent.");
            wrap = wrap.child(
                div()
                    .py(px(9.))
                    .px(px(10.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .rounded(px(sk.why_radius))
                    .bg(sk.tip)
                    .text_size(px(sk.item_size))
                    .line_height(px(sk.item_size + 5.))
                    .text_color(sk.tip_ink)
                    .whitespace_normal()
                    .with_animation(
                        format!("ahc-why-{key}-{index}"),
                        Animation::new(Duration::from_millis(160)),
                        |el, t| el.opacity(t),
                    )
                    .child(why)
                    .child(
                        div()
                            .id(format!("ahc-restore-{key}-{index}"))
                            .h(px(24.))
                            .px(px(9.))
                            .w_auto()
                            .self_start()
                            .flex()
                            .items_center()
                            .rounded(px(sk.item_radius))
                            .bg(hue(0xffffff24))
                            .text_size(px(sk.item_size))
                            .line_height(px(24.))
                            .font_weight(sk.emphasis)
                            .text_color(sk.tip_ink)
                            .cursor_pointer()
                            .on_click(cx.listener(move |gallery, _, _, cx| {
                                gallery.agent_handoff.restore(key, index);
                                cx.notify();
                            }))
                            .child("Add back"),
                    ),
            );
        }
        list = list.child(wrap);
    }
    list.with_animation(
        format!("ahc-fold-{}", hand.key),
        Animation::new(Duration::from_millis(360)).with_easing(ui_ease),
        |el, t| el.opacity(t),
    )
    .into_any_element()
}
