//! Agent Crew — wide lead tree, project switcher, connector lights, and handoff floor.
//!
//! Gallery owns `AgentCrewState` and calls `tick` every 50ms. The script advances
//! only while `auto` is set. Opening a card or steering an agent clears `auto`.
//! The project menu does not. Switching projects replays that project's script.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_crew_draw::*;
use super::gallery::Gallery;
use crate::look::Look;

const TICK: f32 = 50.;
pub(super) const TREE: f32 = 760.;
const BLUE: u32 = 0x0060_e2c7;
const PALETTE: [u32; 6] = [
    0xa651_f0d9,
    0x14b3_f0d9,
    0x5fc8_8ae6,
    0xee3e_9ecc,
    0x5e6a_d2d9,
    0x14a0_96d9,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    Active,
    Idle,
    Paused,
    Waiting,
    Done,
    Failed,
}

#[derive(Clone, Copy)]
pub(super) enum Tool {
    Linear,
    Github,
    Notion,
    Vercel,
}

#[derive(Clone, Copy)]
pub(super) enum Act {
    Pause,
    Stop,
    Resume,
    Retry,
    Decline,
    Approve,
    Message,
    Send,
    Close,
}

#[derive(Clone, Copy)]
struct Patch {
    status: Option<Status>,
    activity: Option<&'static str>,
    context: Option<f32>,
}

#[derive(Clone, Copy)]
struct Beat {
    at: f32,
    hand: Option<(u8, u8, &'static str)>,
    a: Option<(u8, Patch)>,
    b: Option<(u8, Patch)>,
}

#[derive(Clone, Copy)]
pub(super) struct Member {
    pub(super) id: &'static str,
    pub(super) name: &'static str,
    pub(super) model: &'static str,
    pub(super) task: &'static str,
    pub(super) tools: &'static [Tool],
    pub(super) limit: f32,
    pub(super) price: f32,
    pub(super) parent: Option<u8>,
    pub(super) status: Status,
    pub(super) activity: &'static str,
    pub(super) context: f32,
}

pub(super) struct Project {
    pub(super) name: &'static str,
    pub(super) team: &'static [Member],
    pub(super) beats: &'static [Beat],
    pub(super) loop_ms: f32,
}

pub(super) struct Live {
    pub(super) status: Status,
    pub(super) activity: &'static str,
    pub(super) context: f32,
    pub(super) meter: f32,
    pub(super) started: Option<f32>,
    pub(super) ended: Option<f32>,
    pub(super) last_from: Option<String>,
    pub(super) last_text: Option<String>,
}

struct Over {
    status: Option<Status>,
    activity: Option<&'static str>,
    context: Option<f32>,
    last_from: Option<String>,
    last_text: Option<String>,
    finish_at: Option<f32>,
    finish_act: Option<&'static str>,
}

pub(super) struct Hop {
    pub(super) parent: u8,
    pub(super) child: u8,
    pub(super) back: bool,
    pub(super) delay: f32,
    pub(super) dur: f32,
}

pub(super) struct Flight {
    pub(super) key: u32,
    pub(super) hops: Vec<Hop>,
    pub(super) to: u8,
    pub(super) side: u8,
    pub(super) started: f32,
    pub(super) arrive: f32,
    pub(super) done: f32,
    pub(super) lit: bool,
}

pub(super) struct Floor {
    pub(super) key: u32,
    pub(super) agent: u8,
    pub(super) side: u8,
    pub(super) until: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Slot {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
}

const T_NONE: &[Tool] = &[];
const T_LIN_GH: &[Tool] = &[Tool::Linear, Tool::Github];
const T_LIN_NO: &[Tool] = &[Tool::Linear, Tool::Notion];
const T_GH_VE: &[Tool] = &[Tool::Github, Tool::Vercel];
const T_NO_LIN: &[Tool] = &[Tool::Notion, Tool::Linear];
const T_GH: &[Tool] = &[Tool::Github];
const T_NO: &[Tool] = &[Tool::Notion];
const T_VE: &[Tool] = &[Tool::Vercel];
const T_LIN: &[Tool] = &[Tool::Linear];

const fn act(activity: &'static str) -> Patch {
    Patch {
        status: None,
        activity: Some(activity),
        context: None,
    }
}
const fn ax(activity: &'static str, context: f32) -> Patch {
    Patch {
        status: None,
        activity: Some(activity),
        context: Some(context),
    }
}
const fn full(status: Status, activity: &'static str, context: f32) -> Patch {
    Patch {
        status: Some(status),
        activity: Some(activity),
        context: Some(context),
    }
}
const fn st(status: Status, activity: &'static str) -> Patch {
    Patch {
        status: Some(status),
        activity: Some(activity),
        context: None,
    }
}
const fn beat(
    at: f32,
    hand: Option<(u8, u8, &'static str)>,
    a: Option<(u8, Patch)>,
    b: Option<(u8, Patch)>,
) -> Beat {
    Beat { at, hand, a, b }
}

const CHECKOUT_TEAM: &[Member] = &[
    Member {
        id: "lead",
        name: "Lead",
        model: "Claude Opus",
        task: "Fix the checkout crash on empty carts, get it reviewed and merged",
        tools: T_LIN_GH,
        limit: 200_000.,
        price: 15.,
        parent: None,
        status: Status::Active,
        activity: "Planning the fix",
        context: 0.18,
    },
    Member {
        id: "research",
        name: "Researcher",
        model: "Claude Sonnet",
        task: "Find where and why empty carts crash the checkout",
        tools: T_LIN_NO,
        limit: 200_000.,
        price: 3.,
        parent: Some(0),
        status: Status::Idle,
        activity: "Waiting for work",
        context: 0.04,
    },
    Member {
        id: "web",
        name: "Web search",
        model: "Claude Haiku",
        task: "Look for known issues with empty payment sessions",
        tools: T_NONE,
        limit: 64_000.,
        price: 1.,
        parent: Some(1),
        status: Status::Idle,
        activity: "Idle",
        context: 0.02,
    },
    Member {
        id: "coder",
        name: "Coder",
        model: "Claude Sonnet",
        task: "Guard empty carts in cart.ts, add tests and open a pull request",
        tools: T_GH_VE,
        limit: 200_000.,
        price: 3.,
        parent: Some(0),
        status: Status::Idle,
        activity: "Waiting for work",
        context: 0.06,
    },
    Member {
        id: "lint",
        name: "Linter",
        model: "Claude Haiku",
        task: "Lint the changed files",
        tools: T_GH,
        limit: 32_000.,
        price: 1.,
        parent: Some(3),
        status: Status::Idle,
        activity: "Idle",
        context: 0.03,
    },
    Member {
        id: "tests",
        name: "Test runner",
        model: "Claude Haiku",
        task: "Run the checkout test suite",
        tools: T_GH,
        limit: 64_000.,
        price: 1.,
        parent: Some(3),
        status: Status::Idle,
        activity: "Idle",
        context: 0.05,
    },
    Member {
        id: "review",
        name: "Reviewer",
        model: "Claude Opus",
        task: "Review PR #482 before it merges",
        tools: T_GH,
        limit: 200_000.,
        price: 15.,
        parent: Some(0),
        status: Status::Idle,
        activity: "Waiting for work",
        context: 0.03,
    },
    Member {
        id: "docs",
        name: "Docs writer",
        model: "Claude Haiku",
        task: "Write the release note for 2.4.1",
        tools: T_NO,
        limit: 128_000.,
        price: 1.,
        parent: Some(6),
        status: Status::Idle,
        activity: "Idle",
        context: 0.05,
    },
];

const CHECKOUT_BEATS: &[Beat] = &[
    beat(
        1_400.,
        Some((0, 1, "Find where empty carts crash")),
        Some((0, ax("Delegating", 0.22))),
        Some((1, full(Status::Active, "Reading the bug report", 0.16))),
    ),
    beat(
        3_000.,
        Some((1, 2, "Known empty-session issues?")),
        Some((1, ax("Tracing cart.ts", 0.31))),
        Some((2, full(Status::Active, "Searching docs", 0.22))),
    ),
    beat(
        4_800.,
        Some((2, 1, "3 matching reports")),
        Some((2, full(Status::Done, "Found 3 matches", 0.41))),
        Some((1, ax("Comparing reports", 0.44))),
    ),
    beat(
        6_400.,
        Some((1, 0, "Root cause: cart.ts:142")),
        Some((1, full(Status::Done, "Found the cause", 0.52))),
        Some((0, ax("Assigning the patch", 0.29))),
    ),
    beat(
        7_800.,
        Some((0, 3, "Guard empty carts, add tests")),
        Some((0, act("Watching the patch"))),
        Some((3, full(Status::Active, "Editing cart.ts", 0.38))),
    ),
    beat(
        9_400.,
        Some((3, 4, "Lint 3 files")),
        Some((3, ax("Writing 2 tests", 0.56))),
        Some((4, full(Status::Active, "Linting 3 files", 0.4))),
    ),
    beat(
        10_800.,
        Some((4, 3, "All clean")),
        Some((4, full(Status::Done, "All clean", 0.46))),
        None,
    ),
    beat(
        11_400.,
        Some((3, 5, "Run the checkout suite")),
        Some((3, ax("Waiting on tests", 0.68))),
        Some((5, full(Status::Active, "182/214 passing", 0.58))),
    ),
    beat(13_000., None, Some((5, ax("214/214 passing", 0.74))), None),
    beat(
        13_600.,
        Some((5, 3, "214/214 pass")),
        Some((5, st(Status::Done, "All 214 pass"))),
        Some((3, ax("Opening PR #482", 0.83))),
    ),
    beat(
        15_200.,
        Some((3, 6, "Review PR #482")),
        Some((3, full(Status::Done, "Opened PR #482", 0.86))),
        Some((6, full(Status::Active, "Reading the diff", 0.34))),
    ),
    beat(
        17_000.,
        Some((6, 7, "Note the fix for 2.4.1")),
        Some((6, ax("Checking the tests", 0.47))),
        Some((7, full(Status::Active, "Writing the release note", 0.28))),
    ),
    beat(
        18_800.,
        Some((7, 6, "Release note ready")),
        Some((7, full(Status::Done, "Note written", 0.35))),
        None,
    ),
    beat(
        19_800.,
        Some((6, 0, "Approved – ready to merge")),
        Some((6, full(Status::Done, "Approved PR #482", 0.52))),
        Some((0, full(Status::Waiting, "Merge PR #482?", 0.33))),
    ),
];

const LAUNCH_TEAM: &[Member] = &[
    Member {
        id: "lead",
        name: "Editor",
        model: "Claude Opus",
        task: "Get the 2.4 launch post written, checked and ready to publish",
        tools: T_NO_LIN,
        limit: 200_000.,
        price: 15.,
        parent: None,
        status: Status::Active,
        activity: "Outlining the post",
        context: 0.12,
    },
    Member {
        id: "sources",
        name: "Researcher",
        model: "Claude Sonnet",
        task: "Collect what changed in 2.4 from the changelog and tickets",
        tools: T_LIN_GH,
        limit: 200_000.,
        price: 3.,
        parent: Some(0),
        status: Status::Idle,
        activity: "Waiting for work",
        context: 0.04,
    },
    Member {
        id: "writer",
        name: "Writer",
        model: "Claude Sonnet",
        task: "Draft the post – 800 words, friendly, with three examples",
        tools: T_NO,
        limit: 200_000.,
        price: 3.,
        parent: Some(0),
        status: Status::Idle,
        activity: "Waiting for work",
        context: 0.04,
    },
    Member {
        id: "facts",
        name: "Fact checker",
        model: "Claude Haiku",
        task: "Check every claim and number against the changelog",
        tools: T_GH,
        limit: 64_000.,
        price: 1.,
        parent: Some(2),
        status: Status::Idle,
        activity: "Idle",
        context: 0.02,
    },
    Member {
        id: "seo",
        name: "SEO",
        model: "Claude Haiku",
        task: "Title, description and links for search",
        tools: T_NO,
        limit: 32_000.,
        price: 1.,
        parent: Some(2),
        status: Status::Idle,
        activity: "Idle",
        context: 0.02,
    },
];

const LAUNCH_BEATS: &[Beat] = &[
    beat(
        1_200.,
        Some((0, 1, "What shipped in 2.4?")),
        Some((0, act("Delegating"))),
        Some((1, full(Status::Active, "Reading 42 tickets", 0.24))),
    ),
    beat(
        3_600.,
        Some((1, 0, "6 features, 14 fixes")),
        Some((1, full(Status::Done, "Listed 6 features", 0.48))),
        Some((0, ax("Briefing the writer", 0.2))),
    ),
    beat(
        5_000.,
        Some((0, 2, "Draft from the outline")),
        Some((2, full(Status::Active, "Writing the intro", 0.22))),
        None,
    ),
    beat(
        7_400.,
        None,
        Some((2, ax("Writing example 2 of 3", 0.46))),
        None,
    ),
    beat(
        9_200.,
        Some((2, 3, "Check the numbers")),
        Some((2, ax("Polishing", 0.58))),
        Some((3, full(Status::Active, "Checking 11 claims", 0.3))),
    ),
    beat(
        10_200.,
        Some((2, 4, "Title and description")),
        Some((4, full(Status::Active, "Writing the title", 0.2))),
        None,
    ),
    beat(
        11_800.,
        Some((4, 2, "Title: What's new in 2.4")),
        Some((4, full(Status::Done, "Title ready", 0.31))),
        None,
    ),
    beat(
        12_600.,
        Some((3, 2, "1 number fixed")),
        Some((3, full(Status::Done, "Fixed 1 number", 0.52))),
        None,
    ),
    beat(
        14_000.,
        Some((2, 0, "Draft ready – 812 words")),
        Some((2, full(Status::Done, "Draft ready", 0.64))),
        Some((0, full(Status::Waiting, "Publish the post?", 0.31))),
    ),
];

const MIGRATE_TEAM: &[Member] = &[
    Member {
        id: "lead",
        name: "Lead",
        model: "Claude Opus",
        task: "Move the production database to Postgres 17 without downtime",
        tools: T_GH_VE,
        limit: 200_000.,
        price: 15.,
        parent: None,
        status: Status::Active,
        activity: "Reading the runbook",
        context: 0.16,
    },
    Member {
        id: "plan",
        name: "Planner",
        model: "Claude Sonnet",
        task: "Plan the migration steps and the rollback",
        tools: T_LIN,
        limit: 200_000.,
        price: 3.,
        parent: Some(0),
        status: Status::Done,
        activity: "Plan with 7 steps",
        context: 0.38,
    },
    Member {
        id: "migrator",
        name: "Migrator",
        model: "Claude Sonnet",
        task: "Run the migration on a copy, then on production",
        tools: T_GH_VE,
        limit: 200_000.,
        price: 3.,
        parent: Some(0),
        status: Status::Idle,
        activity: "Waiting for work",
        context: 0.04,
    },
    Member {
        id: "backup",
        name: "Backup",
        model: "Claude Haiku",
        task: "Take and verify a snapshot before every step",
        tools: T_VE,
        limit: 32_000.,
        price: 1.,
        parent: Some(2),
        status: Status::Idle,
        activity: "Idle",
        context: 0.02,
    },
    Member {
        id: "verify",
        name: "Verifier",
        model: "Claude Haiku",
        task: "Compare row counts and checksums after each step",
        tools: T_GH,
        limit: 64_000.,
        price: 1.,
        parent: Some(2),
        status: Status::Idle,
        activity: "Idle",
        context: 0.02,
    },
    Member {
        id: "monitor",
        name: "Monitor",
        model: "Claude Haiku",
        task: "Watch errors and latency during the switch",
        tools: T_VE,
        limit: 64_000.,
        price: 1.,
        parent: Some(0),
        status: Status::Active,
        activity: "p95 at 84ms",
        context: 0.12,
    },
];

const MIGRATE_BEATS: &[Beat] = &[
    beat(
        1_200.,
        Some((0, 2, "Start with the copy")),
        Some((0, act("Watching the copy"))),
        Some((2, full(Status::Active, "Preparing the copy", 0.2))),
    ),
    beat(
        2_600.,
        Some((2, 3, "Snapshot first")),
        Some((3, full(Status::Active, "Snapshot 38%", 0.22))),
        None,
    ),
    beat(
        4_400.,
        Some((3, 2, "Snapshot verified")),
        Some((3, full(Status::Done, "Snapshot verified", 0.3))),
        Some((2, ax("Step 3 of 7", 0.44))),
    ),
    beat(
        6_400.,
        None,
        Some((2, ax("Step 6 of 7", 0.62))),
        Some((5, ax("p95 at 91ms", 0.2))),
    ),
    beat(
        7_600.,
        Some((2, 4, "Compare the tables")),
        Some((4, full(Status::Active, "Checking 64 tables", 0.34))),
        None,
    ),
    beat(
        9_800.,
        Some((4, 2, "All 64 tables match")),
        Some((4, full(Status::Done, "All tables match", 0.5))),
        Some((2, full(Status::Done, "Copy migrated", 0.7))),
    ),
    beat(
        10_800.,
        Some((2, 0, "Copy done – ready for production")),
        Some((0, full(Status::Waiting, "Switch production now?", 0.27))),
        None,
    ),
];

pub(super) const PROJECTS: &[Project] = &[
    Project {
        name: "Fix the checkout crash",
        team: CHECKOUT_TEAM,
        beats: CHECKOUT_BEATS,
        loop_ms: 25_000.,
    },
    Project {
        name: "Write the launch post",
        team: LAUNCH_TEAM,
        beats: LAUNCH_BEATS,
        loop_ms: 19_000.,
    },
    Project {
        name: "Migrate to Postgres 17",
        team: MIGRATE_TEAM,
        beats: MIGRATE_BEATS,
        loop_ms: 16_000.,
    },
];

pub(super) fn crew(project: usize) -> &'static Project {
    &PROJECTS[project.min(PROJECTS.len() - 1)]
}

fn kids(project: usize, parent: usize) -> Vec<usize> {
    crew(project)
        .team
        .iter()
        .enumerate()
        .filter(|(_, m)| m.parent == Some(parent as u8))
        .map(|(i, _)| i)
        .collect()
}

pub(super) fn depth(project: usize, index: usize) -> u8 {
    let mut d = 0;
    let mut parent = crew(project).team[index].parent;
    while let Some(next) = parent {
        d += 1;
        parent = crew(project).team[next as usize].parent;
        if d > 8 {
            break;
        }
    }
    d
}

fn span(project: usize, index: usize) -> u8 {
    let below = kids(project, index);
    if below.is_empty() {
        0
    } else {
        1 + below.iter().map(|k| span(project, *k)).max().unwrap_or(0)
    }
}

pub(super) fn node_h(clean: bool, depth: u8, foot: bool) -> f32 {
    if clean {
        if depth >= 2 {
            83.
        } else if foot {
            115.
        } else {
            91.
        }
    } else if depth >= 2 {
        94.
    } else if foot {
        130.
    } else {
        102.
    }
}

pub(super) fn show_foot(project: usize, index: usize, last: bool) -> bool {
    depth(project, index) < 2 && (!crew(project).team[index].tools.is_empty() || last)
}

fn place(
    project: usize,
    slots: &mut [Slot],
    heights: &[f32],
    index: usize,
    x: f32,
    y: f32,
    card_w: f32,
    indent: f32,
) {
    slots[index] = Slot {
        x,
        y,
        w: card_w,
        h: heights[index],
    };
    let mut child_y = y + heights[index] + 10.;
    for child in kids(project, index) {
        place(
            project,
            slots,
            heights,
            child,
            x + indent,
            child_y,
            card_w,
            indent,
        );
        child_y += heights[child] + 10.;
    }
}

pub(super) fn layout_of(project: usize, heights: &[f32], card_w: f32, indent: f32) -> Vec<Slot> {
    let mut slots = vec![
        Slot {
            x: 0.,
            y: 0.,
            w: card_w,
            h: 0.
        };
        heights.len()
    ];
    if heights.is_empty() {
        return slots;
    }
    slots[0] = Slot {
        x: (TREE - card_w - indent) / 2.,
        y: 0.,
        w: card_w,
        h: heights[0],
    };
    let children = kids(project, 0);
    if children.is_empty() {
        return slots;
    }
    let hangs: Vec<f32> = children
        .iter()
        .map(|k| card_w + indent * span(project, *k).max(1) as f32)
        .collect();
    let row = hangs.iter().sum::<f32>() + 8. * (children.len() - 1) as f32;
    let mut x = (TREE - row) / 2.;
    let y = heights[0] + 40.;
    for (child, hang) in children.into_iter().zip(hangs) {
        place(project, &mut slots, heights, child, x, y, card_w, indent);
        x += hang + 8.;
    }
    slots
}

pub(super) fn edge(parent: u8, child: u8, slots: &[Slot], hook: f32, join: f32) -> Vec<Seg> {
    let p = slots[parent as usize];
    let c = slots[child as usize];
    if parent == 0 {
        wide_segs(p.x + p.w * 0.5, p.y + p.h, c.x + c.w * 0.5, c.y)
    } else {
        side_segs(p.x, p.y + p.h, c.x, c.y, hook, join).0
    }
}

fn dot_at(parent: usize, slots: &[Slot], hook: f32) -> (f32, f32) {
    let p = slots[parent];
    if parent == 0 {
        (p.x + p.w * 0.5, p.y + p.h)
    } else {
        (p.x + hook, p.y + p.h)
    }
}

fn chain(project: usize, start: u8) -> Vec<u8> {
    let mut path = vec![start];
    while let Some(parent) = crew(project)
        .team
        .get(*path.last().unwrap() as usize)
        .and_then(|m| m.parent)
    {
        path.push(parent);
        if path.len() > 8 {
            break;
        }
    }
    path
}

fn route(project: usize, from: u8, to: u8) -> Vec<(u8, u8, bool)> {
    let up = chain(project, from);
    let down = chain(project, to);
    let lca = up.iter().copied().find(|n| down.contains(n)).unwrap_or(0);
    let mut hops = Vec::new();
    let mut i = 0;
    while up[i] != lca {
        hops.push((up[i + 1], up[i], true));
        i += 1;
    }
    let at = down.iter().position(|n| *n == lca).unwrap_or(0);
    let mut cursor = lca;
    for next in down[..at].iter().rev().copied() {
        hops.push((cursor, next, false));
        cursor = next;
    }
    hops
}

pub(super) fn colors_of(project: usize) -> Vec<u32> {
    let mut colors = vec![BLUE; crew(project).team.len()];
    for (i, child) in kids(project, 0).into_iter().enumerate() {
        paint_color(project, &mut colors, child, PALETTE[i % PALETTE.len()]);
    }
    colors
}

fn paint_color(project: usize, colors: &mut [u32], index: usize, color: u32) {
    colors[index] = color;
    for child in kids(project, index) {
        paint_color(project, colors, child, color);
    }
}

pub(super) fn walk_links(
    project: usize,
    parent: usize,
    slots: &[Slot],
    colors: &[u32],
    rest: &[bool],
    links: &mut Vec<LinkDraw>,
    dots: &mut Vec<DotDraw>,
    hook: f32,
    join: f32,
) {
    for child in kids(project, parent) {
        links.push(LinkDraw {
            segs: edge(parent as u8, child as u8, slots, hook, join),
            color: colors[parent],
            rest: rest[child],
        });
        let (x, y) = dot_at(parent, slots, hook);
        if let Some(dot) = dots
            .iter_mut()
            .find(|d| (d.x - x).abs() < 0.5 && (d.y - y).abs() < 0.5)
        {
            dot.color = colors[parent];
        } else {
            dots.push(DotDraw {
                x,
                y,
                color: colors[parent],
            });
        }
        walk_links(project, child, slots, colors, rest, links, dots, hook, join);
    }
}

fn seed_live(member: &Member, clock: f32) -> Live {
    let (started, ended) = match member.status {
        Status::Idle => (None, None),
        Status::Done => (Some(clock - 42_000.), Some(clock - 3_000.)),
        _ => (Some(clock - 4_000.), None),
    };
    Live {
        status: member.status,
        activity: member.activity,
        context: member.context,
        meter: member.context,
        started,
        ended,
        last_from: None,
        last_text: None,
    }
}

pub(super) fn resting(status: Status) -> bool {
    matches!(status, Status::Idle | Status::Done | Status::Paused)
}

pub(super) fn status_kind(status: Status) -> u8 {
    match status {
        Status::Active => 0,
        Status::Paused => 2,
        Status::Waiting => 3,
        Status::Done => 4,
        Status::Failed => 5,
        Status::Idle => 1,
    }
}

pub(super) fn status_label(status: Status) -> &'static str {
    match status {
        Status::Active => "Working",
        Status::Idle => "Idle",
        Status::Paused => "Paused",
        Status::Waiting => "Needs you",
        Status::Done => "Done",
        Status::Failed => "Failed",
    }
}

pub(super) fn tool_kind(tool: Tool) -> u8 {
    match tool {
        Tool::Linear => 0,
        Tool::Github => 1,
        Tool::Notion => 2,
        Tool::Vercel => 3,
    }
}

pub(super) fn tool_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Linear => "Linear",
        Tool::Github => "GitHub",
        Tool::Notion => "Notion",
        Tool::Vercel => "Vercel",
    }
}

pub(super) fn tokens(n: f32) -> String {
    if n >= 1_000_000. {
        let v = (n / 1_000_000. * 10.).round() / 10.;
        if (v - v.round()).abs() < 0.05 {
            format!("{}M", v.round() as i32)
        } else {
            format!("{v:.1}M")
        }
    } else if n >= 1_000. {
        format!("{}k", (n / 1_000.).round() as i32)
    } else {
        format!("{}", n.round() as i32)
    }
}

pub(super) fn money(v: f32) -> String {
    if v > 0. && v < 0.005 {
        "<$0.01".into()
    } else if v < 10. {
        format!("${v:.2}")
    } else {
        format!("${}", v.round() as i32)
    }
}

pub(super) fn elapsed(ms: f32) -> String {
    let t = (ms / 1000.).round().max(0.) as i32;
    if t < 60 {
        return format!("{t}s");
    }
    let m = t / 60;
    if m < 60 {
        return format!("{m}m {:02}s", t % 60);
    }
    let h = m / 60;
    if h < 24 {
        format!("{h}h {:02}m", m % 60)
    } else {
        format!("{}d {}h", h / 24, h % 24)
    }
}

pub(super) struct AgentCrewState {
    pub(super) auto: bool,
    pub(super) project: usize,
    pub(super) script: f32,
    pub(super) clock: f32,
    pub(super) applied: usize,
    pub(super) play: u32,
    pub(super) open: Option<usize>,
    pub(super) say: bool,
    pub(super) draft: String,
    pub(super) menu: bool,
    pub(super) menu_hi: usize,
    pub(super) hot: Option<usize>,
    pub(super) base: Vec<Live>,
    overs: Vec<Option<Over>>,
    pub(super) flights: Vec<Flight>,
    pub(super) floors: Vec<Floor>,
    pub(super) seq: u32,
}

impl AgentCrewState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            project: 0,
            script: 0.,
            clock: 0.,
            applied: 0,
            play: 1,
            open: None,
            say: false,
            draft: String::new(),
            menu: false,
            menu_hi: 0,
            hot: None,
            base: Vec::new(),
            overs: Vec::new(),
            flights: Vec::new(),
            floors: Vec::new(),
            seq: 1,
        };
        state.reseed(false);
        state
    }

    pub(super) fn tick(&mut self) {
        self.clock += TICK;
        self.finish_approves();
        if self.auto {
            self.script += TICK;
            let beats = crew(self.project).beats;
            while self.applied < beats.len() && self.script + 1. >= beats[self.applied].at {
                let index = self.applied;
                self.applied += 1;
                self.apply(index);
            }
            if self.script >= crew(self.project).loop_ms {
                self.reseed(true);
            }
        }
        let glide = 1. - (-TICK / 220.).exp();
        let targets: Vec<f32> = (0..self.base.len())
            .map(|i| self.shown_context(i))
            .collect();
        for (live, target) in self.base.iter_mut().zip(targets) {
            live.meter += (target - live.meter) * glide;
        }
        self.light_floors();
        let clock = self.clock;
        self.floors.retain(|floor| clock < floor.until);
        self.flights
            .retain(|flight| clock < flight.started + flight.done + 80.);
    }

    fn reseed(&mut self, keep_motion: bool) {
        let clock = self.clock;
        let team = crew(self.project).team;
        self.base = team.iter().map(|m| seed_live(m, clock)).collect();
        self.overs = (0..team.len()).map(|_| None).collect();
        self.script = 0.;
        self.applied = 0;
        if !keep_motion {
            self.flights.clear();
            self.floors.clear();
        }
    }

    fn apply(&mut self, index: usize) {
        let beat = crew(self.project).beats[index];
        if let Some((i, patch)) = beat.a {
            self.patch(i as usize, patch);
        }
        if let Some((i, patch)) = beat.b {
            self.patch(i as usize, patch);
        }
        if let Some((from, to, label)) = beat.hand {
            let name = crew(self.project).team[from as usize].name.to_string();
            let live = &mut self.base[to as usize];
            live.last_from = Some(name);
            live.last_text = Some(label.to_string());
            self.launch(from, to);
        }
    }

    fn patch(&mut self, index: usize, patch: Patch) {
        let clock = self.clock;
        let live = &mut self.base[index];
        if let Some(status) = patch.status {
            if status == Status::Active && live.started.is_none() {
                live.started = Some(clock);
                live.ended = None;
            }
            if status == Status::Done && live.started.is_some() && live.ended.is_none() {
                live.ended = Some(clock);
            }
            live.status = status;
        }
        if let Some(activity) = patch.activity {
            live.activity = activity;
        }
        if let Some(context) = patch.context {
            live.context = context;
        }
    }

    fn launch(&mut self, from: u8, to: u8) {
        let project = self.project;
        let hops_idx = route(project, from, to);
        if hops_idx.is_empty() {
            return;
        }
        let n = crew(project).team.len();
        let heights: Vec<f32> = (0..n)
            .map(|i| {
                node_h(
                    true,
                    depth(project, i),
                    show_foot(project, i, self.has_last(i)),
                )
            })
            .collect();
        let slots = layout_of(project, &heights, 208., 28.);
        let mut hops = Vec::new();
        let mut t = 0.;
        for (parent, child, back) in hops_idx {
            let len = segs_len(&edge(parent, child, &slots, 21., 21.)).max(1.);
            let dur = (len / 160. * 520.).clamp(380., 728.);
            hops.push(Hop {
                parent,
                child,
                back,
                delay: t,
                dur,
            });
            t += dur - 80.;
        }
        let done = hops.last().map(|h| h.delay + h.dur).unwrap_or(0.);
        let arrive = (t + 80. - 120.).max(0.);
        let side = match hops.last() {
            Some(h) if !h.back && h.parent == 0 => 1,
            Some(h) if !h.back => 2,
            _ => 0,
        };
        self.seq = self.seq.wrapping_add(1);
        let to_agent = to;
        self.flights.push(Flight {
            key: self.seq,
            hops,
            to: to_agent,
            side,
            started: self.clock,
            arrive,
            done,
            lit: false,
        });
    }

    fn light_floors(&mut self) {
        let mut born = Vec::new();
        for flight in &mut self.flights {
            if !flight.lit && self.clock >= flight.started + flight.arrive {
                flight.lit = true;
                born.push((flight.to, flight.side));
            }
        }
        for (agent, side) in born {
            self.floors.retain(|floor| floor.agent != agent);
            self.seq = self.seq.wrapping_add(1);
            self.floors.push(Floor {
                key: self.seq,
                agent,
                side,
                until: self.clock + 950.,
            });
        }
    }

    fn finish_approves(&mut self) {
        let clock = self.clock;
        for i in 0..self.overs.len() {
            let due = self.overs[i]
                .as_ref()
                .and_then(|o| o.finish_at)
                .is_some_and(|at| clock >= at);
            if !due {
                continue;
            }
            let act = self.overs[i].as_ref().and_then(|o| o.finish_act);
            if let Some(over) = self.overs[i].as_mut() {
                over.status = Some(Status::Done);
                if let Some(act) = act {
                    over.activity = Some(act);
                }
                over.finish_at = None;
                over.finish_act = None;
            }
        }
    }

    pub(super) fn shown_status(&self, i: usize) -> Status {
        self.overs
            .get(i)
            .and_then(|o| o.as_ref())
            .and_then(|o| o.status)
            .unwrap_or(self.base[i].status)
    }

    pub(super) fn shown_activity(&self, i: usize) -> &'static str {
        self.overs
            .get(i)
            .and_then(|o| o.as_ref())
            .and_then(|o| o.activity)
            .unwrap_or(self.base[i].activity)
    }

    pub(super) fn shown_context(&self, i: usize) -> f32 {
        self.overs
            .get(i)
            .and_then(|o| o.as_ref())
            .and_then(|o| o.context)
            .unwrap_or(self.base[i].context)
    }

    pub(super) fn shown_last(&self, i: usize) -> Option<(String, String)> {
        if let Some(over) = self.overs.get(i).and_then(|o| o.as_ref()) {
            if let (Some(from), Some(text)) = (&over.last_from, &over.last_text) {
                return Some((from.clone(), text.clone()));
            }
        }
        match (&self.base[i].last_from, &self.base[i].last_text) {
            (Some(from), Some(text)) => Some((from.clone(), text.clone())),
            _ => None,
        }
    }

    pub(super) fn has_last(&self, i: usize) -> bool {
        self.shown_last(i).is_some()
    }

    fn touch(&mut self, i: usize) -> &mut Over {
        if self.overs[i].is_none() {
            self.overs[i] = Some(Over {
                status: None,
                activity: None,
                context: None,
                last_from: None,
                last_text: None,
                finish_at: None,
                finish_act: None,
            });
        }
        self.overs[i].as_mut().unwrap()
    }

    pub(super) fn live_counts(&self) -> (usize, usize) {
        let mut working = 0;
        let mut needs = 0;
        for i in 0..self.base.len() {
            match self.shown_status(i) {
                Status::Active => working += 1,
                Status::Waiting => needs += 1,
                _ => {}
            }
        }
        (working, needs)
    }

    pub(super) fn open_card(&mut self, index: usize) {
        self.auto = false;
        self.menu = false;
        if self.open == Some(index) {
            self.open = None;
            self.say = false;
            self.draft.clear();
        } else {
            self.open = Some(index);
            self.say = false;
            self.draft.clear();
        }
    }

    pub(super) fn toggle_menu(&mut self) {
        self.menu = !self.menu;
        if self.menu {
            self.menu_hi = self.project;
        }
    }

    pub(super) fn on_proj_key(&mut self, key: &str) {
        if !self.menu {
            if key == "up" || key == "down" {
                self.menu = true;
                self.menu_hi = self.project;
            }
            return;
        }
        let n = PROJECTS.len();
        match key {
            "down" => self.menu_hi = (self.menu_hi + 1) % n,
            "up" => self.menu_hi = (self.menu_hi + n - 1) % n,
            "home" => self.menu_hi = 0,
            "end" => self.menu_hi = n - 1,
            "enter" | "space" => {
                let index = self.menu_hi;
                self.select_project(index);
            }
            "escape" | "tab" => self.menu = false,
            _ => {}
        }
    }

    pub(super) fn select_project(&mut self, index: usize) {
        self.menu = false;
        if index == self.project {
            return;
        }
        self.project = index;
        self.play = self.play.wrapping_add(1);
        self.open = None;
        self.say = false;
        self.draft.clear();
        self.hot = None;
        self.auto = true;
        self.reseed(false);
    }

    pub(super) fn steer(&mut self, index: usize, act: Act) {
        if index >= self.base.len() {
            return;
        }
        if !matches!(act, Act::Close) {
            self.auto = false;
        }
        match act {
            Act::Message => self.say = true,
            Act::Send => self.send(),
            Act::Close => {
                self.open = None;
                self.say = false;
                self.draft.clear();
            }
            Act::Resume | Act::Retry => self.overs[index] = None,
            Act::Pause => {
                let ctx = self.shown_context(index);
                let over = self.touch(index);
                over.status = Some(Status::Paused);
                over.activity = Some("Paused by you");
                over.context = Some(ctx);
                over.finish_at = None;
            }
            Act::Stop => {
                let ctx = self.shown_context(index);
                let over = self.touch(index);
                over.status = Some(Status::Idle);
                over.activity = Some("Stopped by you");
                over.context = Some(ctx);
                over.finish_at = None;
            }
            Act::Decline => {
                let over = self.touch(index);
                over.status = Some(Status::Idle);
                over.activity = Some("Declined by you");
                over.finish_at = None;
            }
            Act::Approve => {
                let (busy, done) = match self.project {
                    1 => ("Publishing the post", "Post published"),
                    2 => ("Switching production", "Production on Postgres 17"),
                    _ => ("Merging PR #482", "Merged PR #482"),
                };
                let finish = self.clock + 2_200.;
                let over = self.touch(index);
                over.status = Some(Status::Active);
                over.activity = Some(busy);
                over.finish_at = Some(finish);
                over.finish_act = Some(done);
            }
        }
    }

    fn send(&mut self) {
        let text = self.draft.trim().to_string();
        let Some(index) = self.open else { return };
        if text.is_empty() || index >= self.base.len() {
            return;
        }
        let over = self.touch(index);
        over.last_from = Some("You".into());
        over.last_text = Some(text);
        self.draft.clear();
        self.say = false;
    }

    pub(super) fn on_panel_key(&mut self, key: &str, text: Option<&str>, command: bool) {
        if key == "escape" {
            if self.say {
                self.say = false;
                self.draft.clear();
            } else {
                self.open = None;
            }
            return;
        }
        if !self.say {
            return;
        }
        self.auto = false;
        if key == "enter" {
            self.send();
            return;
        }
        if key == "backspace" || key == "delete" {
            self.draft.pop();
            return;
        }
        if command {
            return;
        }
        if let Some(ch) = text {
            if ch.chars().count() == 1 && ch != "\u{7f}" && self.draft.len() < 160 {
                self.draft.push_str(ch);
            }
        }
    }
}

pub(super) fn seed_counts(project: usize) -> (usize, usize) {
    let mut working = 0;
    let mut needs = 0;
    for member in crew(project).team {
        match member.status {
            Status::Active => working += 1,
            Status::Waiting => needs += 1,
            _ => {}
        }
    }
    (working, needs)
}

pub(super) fn agent_crew_view(
    state: &AgentCrewState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    super::agent_crew_view::render(state, look, cx)
}
