//! Tool Access Map. The agent sits in the middle; tools light up on either side.
//!
//! The gallery calls `tick` every 50ms. The script steps every 900ms, starts a
//! call on even steps, and lets that call run for `ticks` steps. After the last
//! call the map holds 3.6s and replays. A click clears `auto`. A call already
//! running still finishes, and the spinner keeps turning on the motion clock.

use std::borrow::Cow;
use std::cell::RefCell;
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::tool_access_map_draw::{self as draw, Mark, Skin};

const STEP_MS: f32 = 900.;
const ORIGIN: u32 = 190_000;
const STEP_CLOCK: u32 = 2_600;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Status {
    Queued,
    Running,
    Waiting,
    Done,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Face {
    Blocked,
    Idle,
    Used,
    Running,
    Failed,
}

struct Tool {
    name: &'static str,
    desc: &'static str,
    mark: Mark,
}

const TOOLS: [Tool; 9] = [
    Tool { name: "GitHub", desc: "acme/web", mark: Mark::Github },
    Tool { name: "Terminal", desc: "Sandbox shell", mark: Mark::Terminal },
    Tool { name: "Stripe", desc: "Test mode", mark: Mark::Stripe },
    Tool { name: "Figma", desc: "Pricing file", mark: Mark::Figma },
    Tool { name: "Database", desc: "Postgres replica", mark: Mark::Db },
    Tool { name: "Web search", desc: "Search API", mark: Mark::Web },
    Tool { name: "Notion", desc: "Launch workspace", mark: Mark::Notion },
    Tool { name: "Slack", desc: "#launch, #pricing", mark: Mark::Slack },
    Tool { name: "HubSpot", desc: "CRM, read only", mark: Mark::Hubspot },
];

struct Agent {
    name: &'static str,
    model: &'static str,
    task: &'static str,
    base: Status,
    tools: &'static [u8],
    mark: Mark,
}

const AGENTS: [Agent; 4] = [
    Agent { name: "Researcher", model: "Sonnet 5.5", task: "Compare the pricing of five competitors", base: Status::Running, tools: &[5, 6, 8, 7, 4], mark: Mark::Claude },
    Agent { name: "Coder", model: "GPT-6 Sol", task: "Build the pricing page and wire up checkout", base: Status::Running, tools: &[0, 1, 2, 3, 4, 5], mark: Mark::Gpt },
    Agent { name: "Writer", model: "Sonnet 5.5", task: "Write the copy for the three plans", base: Status::Waiting, tools: &[6, 7, 3, 5], mark: Mark::Claude },
    Agent { name: "Analyst", model: "Gemini 3.8 Pro", task: "Sum up 120 G2 reviews that mention price", base: Status::Running, tools: &[8, 4, 6], mark: Mark::Gemini },
];

struct Seed {
    agent: u8,
    tool: u8,
    summary: &'static str,
    pretty: &'static str,
    output: &'static str,
    error: Option<&'static str>,
    at: u32,
    dur: u32,
}

struct Beat {
    agent: u8,
    tool: u8,
    summary: &'static str,
    pretty: &'static str,
    output: &'static str,
    ticks: u8,
}

#[derive(Clone)]
struct Call {
    id: u16,
    status: Status,
    summary: Cow<'static, str>,
    pretty: Cow<'static, str>,
    output: Cow<'static, str>,
    error: Option<Cow<'static, str>>,
    at: u32,
    duration: Option<u32>,
    left: u8,
    replay: bool,
}

const SEEDS: [Seed; 14] = [
    Seed { agent: 0, tool: 5, summary: "query: \"linear pricing per seat\"", pretty: "{\n  \"query\": \"linear pricing per seat\"\n}", output: "{\n  \"results\": 8,\n  \"top\": \"linear.app/pricing\"\n}", error: None, at: 41_000, dur: 880 },
    Seed { agent: 0, tool: 5, summary: "query: \"notion plans 2026\"", pretty: "{\n  \"query\": \"notion plans 2026\"\n}", output: "{\n  \"results\": 6,\n  \"top\": \"notion.com/pricing\"\n}", error: None, at: 63_000, dur: 920 },
    Seed { agent: 0, tool: 6, summary: "query: \"Competitor pricing\"", pretty: "{\n  \"query\": \"Competitor pricing\"\n}", output: "{\n  \"pages\": [\n    \"Pricing teardown\",\n    \"Q3 win/loss\"\n  ]\n}", error: None, at: 88_000, dur: 610 },
    Seed { agent: 0, tool: 8, summary: "stage: \"closed lost\", reason: \"price\"", pretty: "{\n  \"stage\": \"closed lost\",\n  \"reason\": \"price\"\n}", output: "{\n  \"deals\": 38,\n  \"avg_seats\": 12\n}", error: None, at: 120_000, dur: 1_400 },
    Seed { agent: 0, tool: 4, summary: "sql: \"select plan, count(*) from accounts group by plan\"", pretty: "{\n  \"sql\": \"select plan, count(*) from accounts group by plan\"\n}", output: "", error: Some("permission denied for table accounts"), at: 151_000, dur: 340 },
    Seed { agent: 1, tool: 0, summary: "branch: \"pricing-page\", from: \"main\"", pretty: "{\n  \"branch\": \"pricing-page\",\n  \"from\": \"main\"\n}", output: "{\n  \"ref\": \"refs/heads/pricing-page\"\n}", error: None, at: 52_000, dur: 450 },
    Seed { agent: 1, tool: 0, summary: "path: \"app/pricing/page.tsx\", lines: 184", pretty: "{\n  \"path\": \"app/pricing/page.tsx\",\n  \"lines\": 184\n}", output: "{\n  \"sha\": \"4b1e09a\"\n}", error: None, at: 140_000, dur: 520 },
    Seed { agent: 1, tool: 1, summary: "cmd: \"npm test -- checkout\"", pretty: "{\n  \"cmd\": \"npm test -- checkout\"\n}", output: "", error: Some("2 of 14 tests failed – coupon codes aren't applied"), at: 182_000, dur: 21_400 },
    Seed { agent: 1, tool: 2, summary: "product: \"prod_pro\", active: true", pretty: "{\n  \"product\": \"prod_pro\",\n  \"active\": true\n}", output: "[\n  {\n    \"id\": \"price_monthly\",\n    \"unit_amount\": 1900\n  },\n  {\n    \"id\": \"price_yearly\",\n    \"unit_amount\": 18000\n  }\n]", error: None, at: 97_000, dur: 730 },
    Seed { agent: 1, tool: 3, summary: "frame: \"Pricing / Desktop\"", pretty: "{\n  \"frame\": \"Pricing / Desktop\"\n}", output: "{\n  \"node\": \"412:96\",\n  \"layers\": 38\n}", error: None, at: 70_000, dur: 1_200 },
    Seed { agent: 1, tool: 4, summary: "sql: \"select count(*) from coupons where active\"", pretty: "{\n  \"sql\": \"select count(*) from coupons where active\"\n}", output: "[\n  {\n    \"count\": 3\n  }\n]", error: None, at: 164_000, dur: 280 },
    Seed { agent: 2, tool: 6, summary: "page: \"Plan names\"", pretty: "{\n  \"page\": \"Plan names\"\n}", output: "{\n  \"blocks\": 14,\n  \"comments\": 3\n}", error: None, at: 76_000, dur: 540 },
    Seed { agent: 2, tool: 7, summary: "channel: \"#launch\", text: \"Formal or friendly plan names? Both drafts are in Notion.\"", pretty: "{\n  \"channel\": \"#launch\",\n  \"text\": \"Formal or friendly plan names? Both drafts are in Notion.\"\n}", output: "{\n  \"ok\": true,\n  \"ts\": \"1730.4211\"\n}", error: None, at: 133_000, dur: 390 },
    Seed { agent: 3, tool: 8, summary: "tickets: \"tag:pricing\", limit: 120", pretty: "{\n  \"tickets\": \"tag:pricing\",\n  \"limit\": 120\n}", output: "{\n  \"tickets\": 120,\n  \"negative\": 41\n}", error: None, at: 58_000, dur: 2_100 },
];

const BEATS: [Beat; 10] = [
    Beat { agent: 1, tool: 1, ticks: 4, summary: "cmd: \"npm test -- checkout\"", pretty: "{\n  \"cmd\": \"npm test -- checkout\"\n}", output: "{\n  \"passed\": 14,\n  \"failed\": 0\n}" },
    Beat { agent: 0, tool: 5, ticks: 2, summary: "query: \"vercel pro plan price per seat\"", pretty: "{\n  \"query\": \"vercel pro plan price per seat\"\n}", output: "{\n  \"results\": 7,\n  \"top\": \"vercel.com/pricing\"\n}" },
    Beat { agent: 3, tool: 4, ticks: 3, summary: "sql: \"select theme, count(*) from reviews group by theme\"", pretty: "{\n  \"sql\": \"select theme, count(*) from reviews group by theme\"\n}", output: "[\n  {\n    \"theme\": \"price\",\n    \"count\": 41\n  },\n  {\n    \"theme\": \"seats\",\n    \"count\": 22\n  }\n]" },
    Beat { agent: 1, tool: 0, ticks: 2, summary: "commit: \"Apply coupon codes at checkout\", files: 3", pretty: "{\n  \"commit\": \"Apply coupon codes at checkout\",\n  \"files\": 3\n}", output: "{\n  \"sha\": \"9f3c2e1\"\n}" },
    Beat { agent: 2, tool: 6, ticks: 2, summary: "page: \"Plan names\", text: \"Starter, Team, Scale\"", pretty: "{\n  \"page\": \"Plan names\",\n  \"text\": \"Starter, Team, Scale\"\n}", output: "{\n  \"ok\": true\n}" },
    Beat { agent: 0, tool: 7, ticks: 2, summary: "channel: \"#pricing\", text: \"Teardown of five competitors is in Notion\"", pretty: "{\n  \"channel\": \"#pricing\",\n  \"text\": \"Teardown of five competitors is in Notion\"\n}", output: "{\n  \"ok\": true,\n  \"ts\": \"1730.4388\"\n}" },
    Beat { agent: 1, tool: 2, ticks: 2, summary: "coupon: \"LAUNCH20\", percent_off: 20, duration: \"once\"", pretty: "{\n  \"coupon\": \"LAUNCH20\",\n  \"percent_off\": 20,\n  \"duration\": \"once\"\n}", output: "{\n  \"id\": \"LAUNCH20\",\n  \"valid\": true\n}" },
    Beat { agent: 3, tool: 6, ticks: 2, summary: "page: \"Review summary\", blocks: 9", pretty: "{\n  \"page\": \"Review summary\",\n  \"blocks\": 9\n}", output: "{\n  \"url\": \"notion.so/review-summary\"\n}" },
    Beat { agent: 2, tool: 3, ticks: 2, summary: "layer: \"Plan / Name\", text: \"Scale\"", pretty: "{\n  \"layer\": \"Plan / Name\",\n  \"text\": \"Scale\"\n}", output: "{\n  \"updated\": 3\n}" },
    Beat { agent: 1, tool: 0, ticks: 3, summary: "pull_request: \"Pricing page\", base: \"main\"", pretty: "{\n  \"pull_request\": \"Pricing page\",\n  \"base\": \"main\"\n}", output: "{\n  \"number\": 482,\n  \"checks\": \"passing\"\n}" },
];

fn blank() -> [[Vec<Call>; 9]; 4] {
    std::array::from_fn(|_| std::array::from_fn(|_| Vec::new()))
}

fn fresh() -> ([[Vec<Call>; 9]; 4], u16) {
    let mut calls = blank();
    let mut id = 1u16;
    for seed in &SEEDS {
        calls[seed.agent as usize][seed.tool as usize].push(Call {
            id,
            status: if seed.error.is_some() { Status::Failed } else { Status::Done },
            summary: Cow::Borrowed(seed.summary),
            pretty: Cow::Borrowed(seed.pretty),
            output: Cow::Borrowed(seed.output),
            error: seed.error.map(Cow::Borrowed),
            at: seed.at,
            duration: Some(seed.dur),
            left: 0,
            replay: false,
        });
        id += 1;
    }
    (calls, id)
}

pub(super) struct ToolAccessMapState {
    pub(super) auto: bool,
    motion: f32,
    acc: f32,
    tick_n: u32,
    beat: usize,
    idle: u8,
    next_id: u16,
    agent: usize,
    open: Option<usize>,
    closing: bool,
    open_at: f32,
    close_at: f32,
    agent_at: f32,
    live_on: bool,
    live_n: u8,
    live_at: f32,
    stage_from: f32,
    stage_to: f32,
    stage_at: f32,
    map_hide: bool,
    map_at: f32,
    detail_at: f32,
    selected: Option<u16>,
    draft: Option<String>,
    focus_tool: usize,
    calls: [[Vec<Call>; 9]; 4],
    focus: RefCell<Option<FocusHandle>>,
}

impl ToolAccessMapState {
    pub(super) fn new() -> Self {
        let (calls, next_id) = fresh();
        Self {
            auto: true,
            motion: 0.,
            acc: 0.,
            tick_n: 0,
            beat: 0,
            idle: 0,
            next_id,
            agent: 1,
            open: None,
            closing: false,
            open_at: 0.,
            close_at: 0.,
            agent_at: 0.,
            live_on: false,
            live_n: 1,
            live_at: -200.,
            stage_from: draw::MAP_H,
            stage_to: draw::MAP_H,
            stage_at: 0.,
            map_hide: false,
            map_at: -200.,
            detail_at: 0.,
            selected: None,
            draft: None,
            focus_tool: 0,
            calls,
            focus: RefCell::new(None),
        }
    }

    pub(super) fn tick(&mut self) {
        self.motion += 50.;
        if self.closing && self.motion - self.close_at >= 289. {
            self.closing = false;
            self.open = None;
            self.draft = None;
            self.sync_stage();
            self.sync_map();
        }
        if self.auto || self.any_running() {
            self.acc += 50.;
            while self.acc >= STEP_MS {
                self.acc -= STEP_MS;
                self.step();
            }
        }
    }

    fn step(&mut self) {
        self.tick_n += 1;
        let now = ORIGIN + self.tick_n * STEP_CLOCK;
        let mut hot = false;
        for agent in &mut self.calls {
            for calls in agent.iter_mut() {
                for call in calls.iter_mut() {
                    if call.status != Status::Running {
                        continue;
                    }
                    if call.left > 1 {
                        call.left -= 1;
                        hot = true;
                    } else {
                        call.status = Status::Done;
                        call.duration = Some(call.duration.unwrap_or(0) + now.saturating_sub(call.at));
                        call.left = 0;
                    }
                }
            }
        }
        if self.auto && self.tick_n % 2 == 0 && self.beat < BEATS.len() {
            self.spawn(now);
            hot = true;
        }
        if self.auto && self.beat >= BEATS.len() && !hot {
            self.idle += 1;
            if self.idle >= 5 {
                self.reset();
            }
        }
        self.sync_live();
    }

    fn spawn(&mut self, now: u32) {
        let beat = &BEATS[self.beat];
        let id = self.next_id;
        self.next_id += 1;
        self.calls[beat.agent as usize][beat.tool as usize].push(Call {
            id,
            status: Status::Running,
            summary: Cow::Borrowed(beat.summary),
            pretty: Cow::Borrowed(beat.pretty),
            output: Cow::Borrowed(beat.output),
            error: None,
            at: now,
            duration: None,
            left: beat.ticks,
            replay: false,
        });
        self.beat += 1;
    }

    fn reset(&mut self) {
        let (calls, next_id) = fresh();
        self.calls = calls;
        self.next_id = next_id;
        self.tick_n = 0;
        self.beat = 0;
        self.idle = 0;
    }

    fn any_running(&self) -> bool {
        self.calls.iter().any(|agent| agent.iter().any(|calls| calls.iter().any(|call| call.status == Status::Running)))
    }

    fn running_tools(&self) -> u8 {
        (0..9).filter(|tool| face(&self.calls[self.agent][*tool], access(self.agent, *tool)) == Face::Running).count() as u8
    }

    fn reachable(&self) -> usize {
        (0..9).filter(|tool| access(self.agent, *tool)).count()
    }

    fn call_count(&self) -> usize {
        self.calls[self.agent].iter().map(|calls| calls.len()).sum()
    }

    fn agent_status(&self) -> Status {
        if self.running_tools() > 0 {
            return Status::Running;
        }
        let base = AGENTS[self.agent].base;
        let pending = BEATS[self.beat..].iter().any(|beat| beat.agent as usize == self.agent);
        if base == Status::Running && !pending && self.beat >= BEATS.len() { Status::Done } else { base }
    }

    fn sync_live(&mut self) {
        let n = self.running_tools();
        let on = n > 0;
        if on {
            self.live_n = n;
        }
        if on != self.live_on {
            self.live_on = on;
            self.live_at = self.motion;
        }
    }

    fn sync_stage(&mut self) {
        let target = if self.open.is_some() { draw::PANEL_H } else { draw::MAP_H };
        if (self.stage_to - target).abs() < 0.5 {
            return;
        }
        self.stage_from = self.stage_h();
        self.stage_to = target;
        self.stage_at = self.motion;
    }

    fn sync_map(&mut self) {
        let hide = self.open.is_some() && !self.closing;
        if hide != self.map_hide {
            self.map_hide = hide;
            self.map_at = self.motion;
        }
    }

    fn stage_h(&self) -> f32 {
        let t = draw::curve(((self.motion - self.stage_at) / 260.).clamp(0., 1.));
        self.stage_from + (self.stage_to - self.stage_from) * t
    }

    fn map_alpha(&self) -> f32 {
        let t = draw::curve_std(((self.motion - self.map_at) / 200.).clamp(0., 1.));
        if self.map_hide { 1. - t } else { t }
    }

    fn live_vis(&self) -> (f32, f32) {
        let op = draw::curve_std(((self.motion - self.live_at) / 200.).clamp(0., 1.));
        let sc = draw::curve(((self.motion - self.live_at) / 200.).clamp(0., 1.));
        if self.live_on { (op, 0.96 + 0.04 * sc) } else { (1. - op, 0.96 + 0.04 * (1. - sc)) }
    }

    fn first_access(&self) -> usize {
        (0..9).find(|tool| access(self.agent, *tool)).unwrap_or(0)
    }

    fn pick_agent(&mut self, index: usize) {
        self.auto = false;
        if self.agent == index {
            return;
        }
        self.agent = index;
        self.open = None;
        self.closing = false;
        self.draft = None;
        self.selected = None;
        self.agent_at = self.motion;
        self.focus_tool = self.first_access();
        self.map_hide = false;
        self.map_at = self.motion - 200.;
        self.sync_stage();
        self.sync_live();
    }

    fn open_tool(&mut self, tool: usize) {
        self.auto = false;
        if !access(self.agent, tool) {
            return;
        }
        self.open = Some(tool);
        self.closing = false;
        self.open_at = self.motion;
        self.detail_at = self.motion;
        self.selected = None;
        self.draft = None;
        self.sync_stage();
        self.sync_map();
    }

    fn begin_close(&mut self) {
        if self.open.is_none() || self.closing {
            return;
        }
        self.auto = false;
        self.closing = true;
        self.close_at = self.motion;
        self.draft = None;
        self.sync_map();
    }

    fn choose(&mut self, id: u16) {
        self.auto = false;
        if self.selected != Some(id) {
            self.detail_at = self.motion;
        }
        self.selected = Some(id);
        self.draft = None;
    }

    fn edit(&mut self) {
        self.auto = false;
        let Some(tool) = self.open else { return };
        let Some(call) = chosen(&self.calls[self.agent][tool], self.selected) else { return };
        if call.status == Status::Running {
            return;
        }
        self.draft = Some(call.pretty.as_ref().to_string());
    }

    fn replay(&mut self) {
        self.auto = false;
        let Some(tool) = self.open else { return };
        let agent = self.agent;
        let draft = self.draft.clone();
        let selected = self.selected;
        let source = {
            let calls = &self.calls[agent][tool];
            let Some(call) = chosen(calls, selected) else { return };
            if call.status == Status::Running {
                return;
            }
            if draft.as_ref().is_some_and(|text| !json_ok(text)) {
                return;
            }
            let (summary, pretty) = if let Some(text) = draft.clone() {
                (Cow::Owned(collapse(&text)), Cow::Owned(text))
            } else {
                (call.summary.clone(), call.pretty.clone())
            };
            let output = if call.output.as_ref().is_empty() { Cow::Borrowed("{\n  \"ok\": true\n}") } else { call.output.clone() };
            (summary, pretty, output)
        };
        let id = self.next_id;
        self.next_id += 1;
        self.calls[agent][tool].push(Call {
            id,
            status: Status::Running,
            summary: source.0,
            pretty: source.1,
            output: source.2,
            error: None,
            at: ORIGIN + self.tick_n * STEP_CLOCK,
            duration: None,
            left: 2,
            replay: true,
        });
        self.selected = None;
        self.draft = None;
        self.detail_at = self.motion;
        self.sync_live();
    }

    fn nudge_call(&mut self, dir: i32) {
        let Some(tool) = self.open else { return };
        let calls = &self.calls[self.agent][tool];
        if calls.is_empty() {
            return;
        }
        let rev: Vec<u16> = calls.iter().rev().map(|call| call.id).collect();
        let current = self.selected.unwrap_or(rev[0]);
        let index = rev.iter().position(|id| *id == current).unwrap_or(0);
        let next = (index as i32 + dir).clamp(0, rev.len() as i32 - 1) as usize;
        self.choose(rev[next]);
    }

    fn move_focus(&mut self, dir: i32) {
        let mut index = self.focus_tool as i32;
        for _ in 0..9 {
            index = (index + dir + 9) % 9;
            if access(self.agent, index as usize) {
                self.focus_tool = index as usize;
                return;
            }
        }
    }

    fn on_key(&mut self, key: &Keystroke) -> bool {
        let name = key.key.as_str();
        let command = key.modifiers.platform || key.modifiers.control;
        if self.draft.is_some() {
            if name == "escape" {
                self.draft = None;
            } else if name == "enter" && command {
                self.replay();
            } else if name == "enter" {
                if let Some(draft) = &mut self.draft {
                    draft.push('\n');
                }
            } else if name == "backspace" {
                if let Some(draft) = &mut self.draft {
                    pop_char(draft);
                }
            } else if name != "tab" && !command && !key.modifiers.alt {
                if let Some(ch) = key.key_char.as_deref() {
                    if ch.chars().all(|c| !c.is_control()) {
                        if let Some(draft) = &mut self.draft {
                            draft.push_str(ch);
                        }
                    }
                }
            }
            self.auto = false;
            return true;
        }
        if self.open.is_some() && !self.closing {
            match name {
                "escape" => self.begin_close(),
                "arrowup" | "up" => self.nudge_call(-1),
                "arrowdown" | "down" => self.nudge_call(1),
                "home" => self.nudge_call(-100),
                "end" => self.nudge_call(100),
                "enter" if command => self.replay(),
                _ => return false,
            }
            self.auto = false;
            return true;
        }
        match name {
            "arrowleft" | "left" => self.pick_agent((self.agent + 3) % 4),
            "arrowright" | "right" => self.pick_agent((self.agent + 1) % 4),
            "home" => self.pick_agent(0),
            "end" => self.pick_agent(3),
            "enter" => self.open_tool(self.focus_tool),
            "tab" => {
                self.move_focus(if key.modifiers.shift { -1 } else { 1 });
                self.auto = false;
            }
            _ => return false,
        }
        true
    }
}

fn access(agent: usize, tool: usize) -> bool {
    AGENTS[agent].tools.contains(&(tool as u8))
}

fn face(calls: &[Call], allowed: bool) -> Face {
    if !allowed {
        return Face::Blocked;
    }
    if calls.iter().any(|call| call.status == Status::Running) {
        return Face::Running;
    }
    if calls.is_empty() {
        return Face::Idle;
    }
    if calls.last().is_some_and(|call| call.status == Status::Failed) { Face::Failed } else { Face::Used }
}

fn chosen(calls: &[Call], selected: Option<u16>) -> Option<&Call> {
    if calls.is_empty() {
        return None;
    }
    selected.and_then(|id| calls.iter().find(|call| call.id == id)).or(calls.last())
}

fn status_label(status: Status) -> &'static str {
    match status {
        Status::Queued => "Queued",
        Status::Running => "Running",
        Status::Waiting => "Needs you",
        Status::Done => "Done",
        Status::Failed => "Failed",
    }
}

fn status_colors(sk: &Skin, status: Status) -> (u32, u32) {
    match status {
        Status::Running => (sk.brand_bg, sk.brand_fg),
        Status::Waiting => (sk.warn_bg, sk.warn_fg),
        Status::Done => (sk.ok_bg, sk.ok_fg),
        Status::Failed => (sk.danger_bg, sk.danger_fg),
        Status::Queued => (sk.fill, sk.text),
    }
}

fn dur_label(ms: u32) -> String {
    if ms < 1_000 {
        return format!("{ms}ms");
    }
    if ms < 10_000 {
        return format!("{:.1}s", ms as f32 / 1_000.);
    }
    let secs = (ms as f32 / 1_000.).round() as u32;
    if secs < 60 { format!("{secs}s") } else { format!("{}m {:02}s", secs / 60, secs % 60) }
}

fn clock_label(ms: u32) -> String {
    let t = (ms as f32 / 1_000.).round() as u32;
    if t >= 3_600 { format!("{}:{:02}:{:02}", t / 3_600, (t % 3_600) / 60, t % 60) } else { format!("{}:{:02}", t / 60, t % 60) }
}

fn units(n: usize, word: &str) -> String {
    if n == 1 { format!("{n} {word}") } else { format!("{n} {word}s") }
}

fn call_time(call: &Call) -> String {
    if call.status == Status::Running {
        "…".into()
    } else if let Some(ms) = call.duration {
        dur_label(ms)
    } else {
        clock_label(call.at)
    }
}

fn last_label(call: &Call) -> String {
    match call.duration {
        Some(ms) => format!("Last call {}", dur_label(ms)),
        None => "Last call done".into(),
    }
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pop_char(text: &mut String) {
    if let Some((index, _)) = text.char_indices().next_back() {
        text.truncate(index);
    }
}

fn json_ok(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    fn skip(bytes: &[u8], i: &mut usize) {
        while bytes.get(*i).is_some_and(|c| c.is_ascii_whitespace()) {
            *i += 1;
        }
    }
    fn lit(bytes: &[u8], i: &mut usize, word: &[u8]) -> bool {
        if bytes[*i..].starts_with(word) {
            *i += word.len();
            true
        } else {
            false
        }
    }
    fn num(bytes: &[u8], i: &mut usize) -> bool {
        if bytes.get(*i) == Some(&b'-') {
            *i += 1;
        }
        let start = *i;
        while bytes.get(*i).is_some_and(|c| c.is_ascii_digit()) {
            *i += 1;
        }
        if *i == start {
            return false;
        }
        if bytes.get(*i) == Some(&b'.') {
            *i += 1;
            let frac = *i;
            while bytes.get(*i).is_some_and(|c| c.is_ascii_digit()) {
                *i += 1;
            }
            if *i == frac {
                return false;
            }
        }
        true
    }
    fn string(bytes: &[u8], i: &mut usize) -> bool {
        if bytes.get(*i) != Some(&b'"') {
            return false;
        }
        *i += 1;
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => {
                    *i += 1;
                    return true;
                }
                b'\\' => *i += 2,
                _ => *i += 1,
            }
        }
        false
    }
    fn value(bytes: &[u8], i: &mut usize) -> bool {
        skip(bytes, i);
        match bytes.get(*i) {
            Some(b'{') => object(bytes, i),
            Some(b'[') => array(bytes, i),
            Some(b'"') => string(bytes, i),
            Some(b't') => lit(bytes, i, b"true"),
            Some(b'f') => lit(bytes, i, b"false"),
            Some(b'n') => lit(bytes, i, b"null"),
            Some(b'-' | b'0'..=b'9') => num(bytes, i),
            _ => false,
        }
    }
    fn object(bytes: &[u8], i: &mut usize) -> bool {
        *i += 1;
        skip(bytes, i);
        if bytes.get(*i) == Some(&b'}') {
            *i += 1;
            return true;
        }
        loop {
            skip(bytes, i);
            if !string(bytes, i) {
                return false;
            }
            skip(bytes, i);
            if bytes.get(*i) != Some(&b':') {
                return false;
            }
            *i += 1;
            if !value(bytes, i) {
                return false;
            }
            skip(bytes, i);
            match bytes.get(*i) {
                Some(b',') => *i += 1,
                Some(b'}') => {
                    *i += 1;
                    return true;
                }
                _ => return false,
            }
        }
    }
    fn array(bytes: &[u8], i: &mut usize) -> bool {
        *i += 1;
        skip(bytes, i);
        if bytes.get(*i) == Some(&b']') {
            *i += 1;
            return true;
        }
        loop {
            if !value(bytes, i) {
                return false;
            }
            skip(bytes, i);
            match bytes.get(*i) {
                Some(b',') => *i += 1,
                Some(b']') => {
                    *i += 1;
                    return true;
                }
                _ => return false,
            }
        }
    }
    value(bytes, &mut i) && {
        skip(bytes, &mut i);
        i == bytes.len()
    }
}

#[path = "tool_access_map_view.rs"]
mod view;

pub(super) use view::tool_access_map_view;

#[cfg(test)]
mod tests {
    use super::*;
    // `super` glob-imports gpui, which also exports an attribute macro named
    // `test`. Its expansion writes a plain `#[test]`, so an unqualified one
    // would expand into itself; name the builtin again.
    use ::core::prelude::v1::test;

    #[test]
    fn coder_opens_on_six_calls() {
        let state = ToolAccessMapState::new();
        assert_eq!(state.agent, 1);
        assert_eq!(state.call_count(), 6);
        assert_eq!(state.reachable(), 6);
        assert_eq!(state.agent_status(), Status::Running);
        assert_eq!(state.running_tools(), 0);
        assert_eq!(dur_label(880), "880ms");
        assert_eq!(dur_label(1_400), "1.4s");
        assert_eq!(dur_label(21_400), "21s");
        assert_eq!(dur_label(5_200), "5.2s");
        assert_eq!(dur_label(10_400), "10s");
        assert_eq!(clock_label(41_000), "0:41");
        assert_eq!(clock_label(120_000), "2:00");
        assert_eq!(units(1, "call"), "1 call");
        assert_eq!(units(6, "tool"), "6 tools");
        assert!(json_ok("{\n  \"ok\": true\n}"));
        assert!(!json_ok("{"));
    }

    #[test]
    fn terminal_runs_four_steps_then_reads_ten_seconds() {
        let mut state = ToolAccessMapState::new();
        state.step();
        assert!(state.calls[1][1].iter().all(|call| call.status != Status::Running));
        state.step();
        let started = state.calls[1][1].last().unwrap();
        assert_eq!(started.status, Status::Running);
        assert_eq!(started.left, 4);
        for _ in 0..4 {
            state.step();
        }
        let done = state.calls[1][1].last().unwrap();
        assert_eq!(done.status, Status::Done);
        assert_eq!(done.duration, Some(10_400));
    }

    #[test]
    fn middle_tool_meets_the_card() {
        let placed = draw::place(660.);
        assert!((placed.slots[0].y - 14.).abs() < 0.1);
        assert!((placed.slots[2].y - 130.).abs() < 0.1);
        assert!((placed.slots[2].pts[0].1 - placed.cy).abs() < 1.);
        assert!((placed.slots[5].y - 43.).abs() < 0.1);
        assert!((placed.card_x - 230.).abs() < 0.1);
    }
}
