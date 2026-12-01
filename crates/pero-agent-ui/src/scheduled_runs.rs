//! Scheduled Runs — a week of sessions with a usage limit, matching the affectUI preview.
//!
//! Gallery ticks are 50ms. Auto waits 1200ms, then flies one stack card into its session
//! over 640ms and waits 160ms before the next. After the last card lands the board holds
//! 3200ms and loops. Hovering during the hold restarts that pause. A click sets `auto`
//! false and the script stays put.
//!
//! Clean (`.ui-srn`) and Default (`.ui-sch`) share the script. Default is the tray,
//! heavier type, and rounder cards from the second half of its stylesheet.

use std::sync::Arc;

use gpui_kit::*;

#[path = "scheduled_runs_view.rs"]
mod view;

pub(super) use view::scheduled_runs_view;

const TICK: f32 = 50.;
const DELAY: f32 = 1_200.;
const FLY: f32 = 640.;
const GAP: f32 = 160.;
const STRIDE: f32 = FLY + GAP;
const HOLD: f32 = 3_200.;
const STACK_N: usize = 6;
const DONE: f32 = DELAY + (STACK_N as f32 - 1.) * STRIDE + FLY + GAP;
const CYCLE: f32 = DONE + HOLD;

const LIMIT: u16 = 100;
const MIN_PIECE: u16 = 15;
const NOW: u8 = 1;
const COL: f32 = 188.;
const TIME_W: f32 = 34.;
const GUT: f32 = 4.;
const STACK_W: f32 = 220.;
const WEEK_W: f32 = TIME_W + GUT * 3. + COL * 3.;
const WEEK_H: f32 = 30. + GUT * 3. + 156. * 3.;
const CHIP_H: f32 = 64.;
const CHIP_GAP: f32 = 3.;
const SLOT_H: f32 = 68.;
const TILE_X: f32 = 4.;
const TILE_W: f32 = 212.;
const DAYS: [(&str, &str); 3] = [("Tue", "27"), ("Wed", "28"), ("Thu", "29")];
const TIMES: [&str; 3] = ["07:00", "12:00", "17:00"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Agent {
    Claude,
    Codex,
    Gemini,
}

impl Agent {
    fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Gemini => "Gemini CLI",
        }
    }

    fn slug(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Gemini => "gemini",
        }
    }

    fn name_w(self) -> f32 {
        match self {
            Self::Claude => 78.,
            Self::Codex => 40.,
            Self::Gemini => 70.,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    GitHub,
    Sheets,
    Linear,
    Notion,
    Slack,
}

#[derive(Clone, Copy)]
enum StatIcon {
    Files,
    Pr,
    Tests,
    Messages,
    Issues,
    Links,
}

struct Stat {
    icon: StatIcon,
    value: u16,
    label: &'static str,
}

struct Task {
    title: &'static str,
    agent: Agent,
    detail: &'static str,
    usage: u16,
    mark: Mark,
    stats: &'static [Stat],
    at: Option<(u8, u8)>,
}

macro_rules! stats {
    ($(($icon:ident, $n:expr, $label:literal)),* $(,)?) => {
        &[$(Stat { icon: StatIcon::$icon, value: $n, label: $label }),*]
    };
}

const TASKS: [Task; 11] = [
    Task {
        title: "Upgrade to React 19",
        agent: Agent::Claude,
        detail: "Bump every package and fix the breaking changes across the app",
        usage: 30,
        mark: Mark::GitHub,
        stats: stats![(Files, 48, "Files changed"), (Pr, 1, "Pull request")],
        at: Some((0, 0)),
    },
    Task {
        title: "Q4 metrics report",
        agent: Agent::Claude,
        detail: "Signups, activation and churn with a one-page summary for the board",
        usage: 40,
        mark: Mark::Sheets,
        stats: stats![(Files, 6, "Sheets"), (Messages, 3, "Comments")],
        at: Some((0, 1)),
    },
    Task {
        title: "Triage 120 open issues",
        agent: Agent::Codex,
        detail: "Label, size and route every issue older than 30 days",
        usage: 25,
        mark: Mark::Linear,
        stats: stats![(Issues, 120, "Issues")],
        at: Some((1, 0)),
    },
    Task {
        title: "Rebuild help center search",
        agent: Agent::Gemini,
        detail: "Index 340 articles and tune ranking on the top 50 queries",
        usage: 20,
        mark: Mark::Notion,
        stats: stats![(Files, 340, "Articles"), (Links, 50, "Queries")],
        at: Some((1, 2)),
    },
    Task {
        title: "Ship the v3.0 release",
        agent: Agent::Claude,
        detail: "Changelog, migration guide, tags and the npm publish",
        usage: 60,
        mark: Mark::GitHub,
        stats: stats![(Pr, 14, "Pull requests"), (Files, 22, "Files changed")],
        at: Some((2, 0)),
    },
    Task {
        title: "Migrate auth to OAuth 2.1",
        agent: Agent::Claude,
        detail: "Move every login to PKCE and keep the old tokens working",
        usage: 140,
        mark: Mark::GitHub,
        stats: stats![(Files, 63, "Files changed"), (Tests, 210, "Tests")],
        at: None,
    },
    Task {
        title: "Public API reference",
        agent: Agent::Codex,
        detail: "Every endpoint with a curl and an SDK example",
        usage: 45,
        mark: Mark::Notion,
        stats: stats![(Files, 38, "Pages"), (Links, 52, "Endpoints")],
        at: None,
    },
    Task {
        title: "Fix the flaky checkout suite",
        agent: Agent::Claude,
        detail: "Find why 12 tests fail one run in twenty and fix them",
        usage: 35,
        mark: Mark::GitHub,
        stats: stats![(Tests, 12, "Flaky tests"), (Pr, 1, "Pull request")],
        at: None,
    },
    Task {
        title: "Support themes for October",
        agent: Agent::Gemini,
        detail: "Cluster 480 tickets into themes, with quotes for each",
        usage: 25,
        mark: Mark::Slack,
        stats: stats![(Messages, 480, "Tickets")],
        at: None,
    },
    Task {
        title: "Split billing into a service",
        agent: Agent::Claude,
        detail: "Move invoices, usage and webhooks out of the monolith",
        usage: 90,
        mark: Mark::Linear,
        stats: stats![(Files, 112, "Files changed"), (Pr, 3, "Pull requests")],
        at: None,
    },
    Task {
        title: "November changelog",
        agent: Agent::Gemini,
        detail: "Everything merged since November 1, grouped for skimmers",
        usage: 20,
        mark: Mark::Notion,
        stats: stats![(Pr, 46, "Pull requests")],
        at: None,
    },
];

const CREW: [Agent; 3] = [Agent::Claude, Agent::Codex, Agent::Gemini];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Piece {
    task: u8,
    cell: u8,
    usage: u16,
    part: u8,
    parts: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    Stack(u8),
    Chip(u8, u8),
}

struct Chip {
    piece: Piece,
    hidden: bool,
    drop: f32,
}

struct Fly {
    task: u8,
    p: f32,
    cell: u8,
    index: u8,
}

struct Live {
    slots: [f32; STACK_N],
    waiting: usize,
    empty: f32,
    meters: [f32; 9],
    chips: Vec<Chip>,
    fly: Option<Fly>,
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
    lane: Hsla,
    well: Hsla,
    meter: Hsla,
    track: Hsla,
    now: Hsla,
    track2: Hsla,
    count_bg: Hsla,
    line: Hsla,
    cell_edge: Hsla,
    inset: f32,
    font: f32,
    title_w: FontWeight,
    note: f32,
    tile_title: f32,
    tile_meta: f32,
    day: f32,
    r_stack: f32,
    r_tile: f32,
    r_day: f32,
    r_cell: f32,
    r_info: f32,
    r_tag: f32,
    r_count: f32,
    r_mode: f32,
    r_mode_btn: f32,
    mode_h: f32,
    mode_font: f32,
    mode_pad: f32,
    mode_px: f32,
    mode_bg: Hsla,
    bar_h: f32,
    bar_gap: f32,
    body_pad: f32,
    root_pad: f32,
}

struct Met {
    w: f32,
    stack_x: f32,
    stack_y: f32,
    week_x: f32,
    week_y: f32,
}

pub(super) struct ScheduledRunsState {
    pub(super) auto: bool,
    clock: f32,
    motion: f32,
    hot: bool,
    manual: bool,
    agent: Option<Agent>,
    agent_prev: Option<Agent>,
    agent_at: Option<f32>,
    open: Option<Open>,
    open_at: f32,
}

impl ScheduledRunsState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            motion: 0.,
            hot: false,
            manual: false,
            agent: None,
            agent_prev: None,
            agent_at: None,
            open: None,
            open_at: 0.,
        }
    }

    pub(super) fn tick(&mut self) {
        self.motion += TICK;
        if !self.auto {
            return;
        }
        if self.hot && self.clock >= DONE {
            self.clock = DONE;
            return;
        }
        self.clock += TICK;
        if self.clock >= CYCLE {
            self.clock = 0.;
        }
    }

    fn stop(&mut self) {
        self.auto = false;
    }

    fn dismiss(&mut self) {
        self.stop();
        self.open = None;
    }

    fn toggle_agent(&mut self, agent: Agent) {
        self.stop();
        self.open = None;
        if self.agent == Some(agent) {
            self.agent_prev = Some(agent);
            self.agent = None;
        } else {
            self.agent_prev = self.agent;
            self.agent = Some(agent);
        }
        self.agent_at = Some(self.motion);
    }

    fn set_manual(&mut self, manual: bool) {
        self.stop();
        self.open = None;
        self.manual = manual;
    }

    fn toggle_open(&mut self, next: Open) {
        self.stop();
        if self.open == Some(next) {
            self.open = None;
        } else {
            self.open = Some(next);
            self.open_at = self.motion;
        }
    }

    fn spread(&self) -> f32 {
        let Some(at) = self.agent_at else { return 0. };
        let p = ease_sch((self.motion - at) / 380.);
        if self.agent.is_some() {
            if self.agent_prev.is_some() {
                1.
            } else {
                p
            }
        } else {
            1. - p
        }
    }

    fn name_mix(&self, agent: Agent, ms: f32, curve: fn(f32) -> f32) -> f32 {
        let Some(at) = self.agent_at else { return 0. };
        let p = curve((self.motion - at) / ms);
        let on = self.agent == Some(agent);
        let was = self.agent_prev == Some(agent) && !on;
        if on && self.agent_prev == Some(agent) {
            1.
        } else if on {
            p
        } else if was {
            1. - p
        } else {
            0.
        }
    }

    fn tile_opacity(&self, agent: Agent) -> f32 {
        let Some(at) = self.agent_at else { return 1. };
        let p = ease_css((self.motion - at) / 240.);
        let was = self.agent_prev.is_some() && self.agent_prev != Some(agent);
        let now = self.agent.is_some() && self.agent != Some(agent);
        let amount = match (was, now) {
            (true, true) => 1.,
            (false, true) => p,
            (true, false) => 1. - p,
            (false, false) => 0.,
        };
        1. - 0.65 * amount
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn ease_sch(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..6 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000000f),
            shade(0., 1., 1., -1., 0x0000001a),
            shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
        ]
    }
}

fn mode_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        card_shadow(true)
    } else {
        vec![
            shade(0., 0., 0., 1., 0xe4e4e4ff),
            shade(0., 1., 2., 0., 0x0000000f),
        ]
    }
}

fn info_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014),
            shade(0., 14., 32., -10., 0xa651f03d),
            shade(0., 2., 6., 0., 0xa651f00d),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 14., 32., -10., 0xa651f038),
        ]
    }
}

fn open_shadow(clean: bool, drop: Hsla) -> Vec<BoxShadow> {
    let mut shadows = vec![BoxShadow::new(px(0.), px(0.), drop).spread_radius(px(1.5))];
    shadows.extend(card_shadow(clean));
    shadows
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mix_rgba(from: u32, to: u32, t: f32) -> u32 {
    let chan = |shift: u32| {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;
        (a + (b - a) * t).round().clamp(0., 255.) as u32
    };
    (chan(24) << 24) | (chan(16) << 16) | (chan(8) << 8) | chan(0)
}

fn fly_shadow(p: f32) -> Vec<BoxShadow> {
    // Flier keyframes at offsets 0, 0.55, and 1.
    let p = p.clamp(0., 1.);
    let (y, blur, spread, drop, y2, blur2, spread2, ring) = if p <= 0.55 {
        let t = (p / 0.55).clamp(0., 1.);
        (
            lerp(12., 16., t),
            lerp(28., 32., t),
            lerp(-10., -12., t),
            mix_rgba(0xa651f047, 0xa651f04d, t),
            0.,
            0.,
            1.,
            0xa651f00f,
        )
    } else {
        let t = ((p - 0.55) / 0.45).clamp(0., 1.);
        (
            lerp(16., 0., t),
            lerp(32., 0., t),
            lerp(-12., 0.5, t),
            mix_rgba(0xa651f04d, 0x0000000f, t),
            lerp(0., 1., t),
            lerp(0., 2., t),
            lerp(1., 0., t),
            mix_rgba(0xa651f00f, 0x0000000d, t),
        )
    };
    vec![
        shade(0., y, blur, spread, drop),
        shade(0., y2, blur2, spread2, ring),
    ]
}

fn skin(clean: bool) -> Skin {
    Skin {
        clean,
        tray: hue(0xf0f0f0ff),
        card: hue(0xffffffff),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        faint: hue(if clean { 0x00000045 } else { 0xb5b5b5ff }),
        lane: hue(if clean { 0xf4f4f5ff } else { 0xf4f4f4ff }),
        well: hue(if clean { 0x00000006 } else { 0xfafafaff }),
        meter: hue(if clean { 0xc8c8ceff } else { 0xc2c2c2ff }),
        track: hue(if clean { 0x0000000b } else { 0xedededff }),
        now: hue(0xf04438ff),
        track2: hue(if clean { 0x0000000d } else { 0x0000000f }),
        count_bg: hue(0xa651f00f),
        line: hue(if clean { 0x0000000f } else { 0xecececff }),
        cell_edge: hue(if clean { 0x0000000f } else { 0xf0f0f0ff }),
        inset: if clean { 0.5 } else { 1. },
        font: if clean { 13. } else { 14. },
        title_w: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        note: if clean { 12. } else { 12.5 },
        tile_title: if clean { 11.5 } else { 12. },
        tile_meta: if clean { 10.5 } else { 11.5 },
        day: if clean { 10. } else { 10.5 },
        r_stack: if clean { 14. } else { 12. },
        r_tile: if clean { 7. } else { 10. },
        r_day: if clean { 8. } else { 10. },
        r_cell: if clean { 10. } else { 12. },
        r_info: if clean { 10. } else { 14. },
        r_tag: if clean { 4. } else { 999. },
        r_count: if clean { 6. } else { 999. },
        r_mode: if clean { 8. } else { 10. },
        r_mode_btn: if clean { 6. } else { 7. },
        mode_h: if clean { 24. } else { 26. },
        mode_font: if clean { 12.5 } else { 13. },
        mode_pad: if clean { 2. } else { 3. },
        mode_px: if clean { 10. } else { 11. },
        mode_bg: hue(if clean { 0x0000000d } else { 0x0000000f }),
        bar_h: if clean { 28. } else { 48. },
        bar_gap: if clean { 12. } else { 0. },
        body_pad: if clean { 0. } else { 10. },
        root_pad: if clean { 0. } else { 4. },
    }
}

fn metrics(sk: &Skin) -> Met {
    let stack_x = sk.root_pad + sk.body_pad;
    let stack_y = sk.root_pad + sk.bar_h + sk.bar_gap + sk.body_pad;
    Met {
        w: sk.root_pad * 2. + sk.body_pad * 2. + STACK_W + 12. + WEEK_W,
        stack_x,
        stack_y,
        week_x: stack_x + STACK_W + 12.,
        week_y: stack_y,
    }
}

fn carve(
    usage: u16,
    start: usize,
    used: &[u16; 9],
    count: &[u8; 9],
    booked: bool,
) -> Option<Vec<(usize, u16)>> {
    let mut left = usage.max(1);
    let whole = left <= LIMIT;
    let mut out = Vec::new();
    for cell in start..9 {
        if left == 0 {
            break;
        }
        let room = LIMIT.saturating_sub(used[cell]);
        let take = if booked && cell == start {
            if whole {
                left
            } else {
                left.min(room.max(MIN_PIECE))
            }
        } else if count[cell] < 2 && room > 0 {
            if whole {
                if room >= left {
                    left
                } else {
                    0
                }
            } else if room >= MIN_PIECE.min(left) {
                room.min(left)
            } else {
                0
            }
        } else {
            0
        };
        if take == 0 {
            continue;
        }
        out.push((cell, take));
        left -= take;
    }
    if left > 0 && !booked {
        None
    } else {
        Some(out)
    }
}

fn schedule() -> (Vec<Piece>, Vec<Vec<Piece>>) {
    let mut used = [0u16; 9];
    let mut count = [0u8; 9];
    let mut booked = Vec::new();
    let mut auto = Vec::new();
    for (index, task) in TASKS.iter().enumerate() {
        let Some((day, session)) = task.at else {
            continue;
        };
        let cell = day as usize * 3 + session as usize;
        let Some(parts) = carve(task.usage, cell, &used, &count, true) else {
            continue;
        };
        push_parts(&mut booked, index, &parts, &mut used, &mut count);
    }
    for (index, task) in TASKS.iter().enumerate() {
        if task.at.is_some() {
            continue;
        }
        let Some(parts) = carve(task.usage, NOW as usize, &used, &count, false) else {
            continue;
        };
        let mut group = Vec::new();
        push_parts(&mut group, index, &parts, &mut used, &mut count);
        auto.push(group);
    }
    (booked, auto)
}

fn push_parts(
    into: &mut Vec<Piece>,
    index: usize,
    parts: &[(usize, u16)],
    used: &mut [u16; 9],
    count: &mut [u8; 9],
) {
    let n = parts.len() as u8;
    for (i, (cell, usage)) in parts.iter().enumerate() {
        used[*cell] += usage;
        count[*cell] += 1;
        into.push(Piece {
            task: index as u8,
            cell: *cell as u8,
            usage: *usage,
            part: i as u8 + 1,
            parts: n,
        });
    }
}

fn task_start(index: usize) -> f32 {
    DELAY + index as f32 * STRIDE
}

fn usage_at(cell: u8, t: f32) -> f32 {
    let (booked, auto) = schedule();
    let mut used = 0u16;
    for piece in &booked {
        if piece.cell == cell {
            used += piece.usage;
        }
    }
    for (index, parts) in auto.iter().enumerate() {
        if t < task_start(index) + FLY {
            continue;
        }
        for piece in parts {
            if piece.cell == cell {
                used += piece.usage;
            }
        }
    }
    (used as f32).min(100.)
}

fn meter_at(cell: u8, t: f32) -> f32 {
    let now = usage_at(cell, t);
    let mut at = 0.;
    let mut prev = usage_at(cell, 0.);
    for index in 0..STACK_N {
        let end = task_start(index) + FLY;
        if end > t {
            break;
        }
        let before = usage_at(cell, end - 1.);
        let after = usage_at(cell, end);
        if (after - before).abs() > 0.5 {
            at = end;
            prev = before;
        }
    }
    if at == 0. {
        return now;
    }
    prev + (now - prev) * ease_sch((t - at) / 520.)
}

fn slot_h(start: f32, t: f32) -> f32 {
    if t < start {
        return SLOT_H;
    }
    let elapsed = t - start;
    if elapsed < 140. {
        return SLOT_H;
    }
    SLOT_H * (1. - ease_sch((elapsed - 140.) / 420.))
}

fn live_at(t: f32) -> Live {
    let (booked, auto) = schedule();
    let mut chips = Vec::new();
    for piece in booked {
        chips.push(Chip {
            piece,
            hidden: false,
            drop: 1.,
        });
    }
    let mut slots = [SLOT_H; STACK_N];
    let mut waiting = 0;
    let mut fly = None;
    for (index, parts) in auto.iter().enumerate() {
        let start = task_start(index);
        slots[index] = slot_h(start, t);
        if t < start {
            waiting += 1;
            continue;
        }
        let end = start + FLY;
        if t < end {
            let index_in_cell = chips
                .iter()
                .filter(|chip| chip.piece.cell == parts[0].cell)
                .count() as u8;
            chips.push(Chip {
                piece: parts[0],
                hidden: true,
                drop: 1.,
            });
            fly = Some(Fly {
                task: parts[0].task,
                p: ease_sch((t - start) / FLY),
                cell: parts[0].cell,
                index: index_in_cell,
            });
        } else {
            for (n, piece) in parts.iter().enumerate() {
                let drop = if n == 0 {
                    1.
                } else {
                    ease_sch((t - end) / 460.)
                };
                chips.push(Chip {
                    piece: *piece,
                    hidden: false,
                    drop,
                });
            }
        }
    }
    let empty = if waiting > 0 {
        0.
    } else {
        let age = t - task_start(STACK_N - 1);
        if age < 300. {
            0.
        } else {
            ease_css((age - 300.) / 300.)
        }
    };
    let mut meters = [0.; 9];
    for cell in 0..9 {
        meters[cell] = meter_at(cell as u8, t);
    }
    Live {
        slots,
        waiting,
        empty,
        meters,
        chips,
        fly,
    }
}

fn manual_board() -> Live {
    let (booked, _) = schedule();
    let chips: Vec<Chip> = booked
        .into_iter()
        .map(|piece| Chip {
            piece,
            hidden: false,
            drop: 1.,
        })
        .collect();
    let mut meters = [0.; 9];
    for cell in 0..9 {
        meters[cell] = chips
            .iter()
            .filter(|chip| chip.piece.cell == cell as u8)
            .map(|chip| chip.piece.usage as f32)
            .sum::<f32>()
            .min(100.);
    }
    Live {
        slots: [SLOT_H; STACK_N],
        waiting: STACK_N,
        empty: 0.,
        meters,
        chips,
        fly: None,
    }
}

fn stack_tasks() -> Vec<usize> {
    TASKS
        .iter()
        .enumerate()
        .filter(|(_, task)| task.at.is_none())
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod placement {
    use super::{live_at, schedule, Piece};

    fn cells(parts: &[Piece]) -> Vec<(u8, u16)> {
        parts
            .iter()
            .map(|piece| (piece.cell, piece.usage))
            .collect()
    }

    #[test]
    fn sorts_the_demo_week() {
        let (booked, auto) = schedule();
        assert_eq!(booked.len(), 5);
        assert_eq!(auto.len(), 6);
        assert_eq!(cells(&auto[0]), vec![(1, 60), (2, 80)]);
        assert_eq!(cells(&auto[1]), vec![(3, 45)]);
        assert_eq!(cells(&auto[2]), vec![(4, 35)]);
        assert_eq!(cells(&auto[3]), vec![(4, 25)]);
        assert_eq!(cells(&auto[4]), vec![(7, 90)]);
        assert_eq!(cells(&auto[5]), vec![(2, 20)]);
        let start = live_at(0.);
        assert_eq!(start.waiting, 6);
        assert_eq!(start.meters[0], 30.);
        assert_eq!(start.meters[1], 40.);
        assert!(live_at(1_200.).fly.is_some());
        assert!(live_at(1_900.).fly.is_none());
        assert_eq!(live_at(2_000.).slots[0], 0.);
        let settled = live_at(7_000.);
        assert_eq!(settled.waiting, 0);
        assert!(settled.empty > 0.99);
        assert_eq!(
            settled.meters.map(|meter| meter.round() as i32),
            [30, 100, 100, 70, 60, 20, 60, 90, 0]
        );
    }
}
