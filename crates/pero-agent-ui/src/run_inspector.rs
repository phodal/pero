//! Run Inspector — who started whom, each agent's calls as bars, and the
//! failed checkout test one click under the row that made it.
//!
//! The gallery ticks every 50ms. One tick is 50ms of the demo. The run plays
//! to 13.6s, holds until 17.6s, then starts again. From 8.6s to 12.6s the
//! demo selects Coder and opens the failed test. A click stops the clock.
//! Displayed times are demo seconds × 6, matching the preview's `now`.

use std::cell::Cell;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_tree_draw::{Logo, Skin, ease_glide, ease_ui, hue, node_shadow, shade, spark};
use super::gallery::Gallery;
use super::lanes::Look;

pub(crate) const CANVAS: f32 = 1100.;
const DETAILS: f32 = 680.;
const LOOP: u32 = 352;
const HOLD: u32 = 272;
const FOCUS_ON: u32 = 172;
const FOCUS_OFF: u32 = 252;
pub(crate) const BESIDE: f32 = 56.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Claude,
    Gpt,
    Gem,
    Search,
    Db,
    Web,
    Notion,
    Figma,
    Git,
    Stripe,
    Hub,
    Slack,
    Shield,
}

#[derive(Clone, Copy)]
pub(crate) struct Agent {
    pub(crate) name: &'static str,
    pub(crate) model: &'static str,
    pub(crate) task: &'static str,
    pub(crate) at: f32,
    pub(crate) end: f32,
    pub(crate) logo: Logo,
}

#[rustfmt::skip]
pub(crate) const AGENTS: [Agent; 5] = [
    Agent { name: "Orchestrator", model: "Opus 5.5", task: "Launch the new pricing page by Friday", at: 0., end: 13.6, logo: Logo::Claude },
    Agent { name: "Researcher", model: "Sonnet 5.5", task: "Compare the pricing of five competitors", at: 1.35, end: 6.3, logo: Logo::Claude },
    Agent { name: "Writer", model: "Sonnet 5.5", task: "Write the copy for the three plans", at: 1.9, end: 8.1, logo: Logo::Claude },
    Agent { name: "Coder", model: "GPT-6 Sol", task: "Build the page and wire up checkout", at: 2.6, end: 12.4, logo: Logo::OpenAi },
    Agent { name: "Inspector", model: "Haiku 5.5", task: "Watches cost, errors and what reaches main", at: 0.1, end: 13.4, logo: Logo::Claude },
];

#[derive(Clone, Copy)]
pub(crate) struct Call {
    pub(crate) agent: u8,
    pub(crate) name: &'static str,
    pub(crate) llm: bool,
    pub(crate) mark: Mark,
    pub(crate) head: &'static str,
    pub(crate) at: f32,
    pub(crate) end: f32,
    pub(crate) cost: f32,
    pub(crate) tin: u32,
    pub(crate) tout: u32,
    pub(crate) fail: bool,
    pub(crate) prompt: bool,
    pub(crate) args: &'static str,
    pub(crate) out: &'static str,
}

#[rustfmt::skip]
pub(crate) const CALLS: [Call; 23] = [
    Call { agent: 0, name: "Plan the launch", llm: true, mark: Mark::Claude, head: "Opus 5.5", at: 0.15, end: 1.3, cost: 0.115, tin: 3240, tout: 880, fail: false, prompt: true, args: "Split \u{201c}launch the new pricing page\u{201d} into research, copy and build", out: "3 sub-agents: Researcher, Writer, Coder \u{2013} Slack and HubSpot at the end" },
    Call { agent: 1, name: "Search Linear pricing", llm: false, mark: Mark::Search, head: "web_search", at: 1.5, end: 2.4, cost: 0.005, tin: 0, tout: 0, fail: false, prompt: false, args: "{query: \"linear.app pricing per seat 2026\", limit: 8}", out: "{results: 8, top: \"linear.app/pricing\"}" },
    Call { agent: 1, name: "Search Notion pricing", llm: false, mark: Mark::Search, head: "web_search", at: 1.55, end: 2.75, cost: 0.005, tin: 0, tout: 0, fail: false, prompt: false, args: "{query: \"notion pricing plans business\", limit: 10}", out: "{results: 10, top: \"notion.com/pricing\"}" },
    Call { agent: 1, name: "Query plan usage", llm: false, mark: Mark::Db, head: "sql_query", at: 1.62, end: 2.2, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{sql: \"select plan, count(*) from workspaces group by plan\"}", out: "[{plan: \"Free\", count: 8412}, {plan: \"Pro\", count: 1906}, {plan: \"Team\", count: 311}]" },
    Call { agent: 1, name: "Read G2 reviews", llm: false, mark: Mark::Web, head: "fetch_pages", at: 2.5, end: 4.6, cost: 0.02, tin: 0, tout: 0, fail: false, prompt: false, args: "{site: \"g2.com\", filter: \"mentions price\", since: \"12 months\"}", out: "{read: 120, perSeat: 38}" },
    Call { agent: 1, name: "Summarize findings", llm: true, mark: Mark::Gem, head: "Gemini 3.8 Flash", at: 4.65, end: 6.2, cost: 0.018, tin: 41200, tout: 1350, fail: false, prompt: true, args: "5 pricing pages, 120 reviews, our plan usage", out: "Per seat wins; keep a free tier; Team at $12 undercuts Linear" },
    Call { agent: 2, name: "Read brand voice", llm: false, mark: Mark::Notion, head: "notion.get_page", at: 2., end: 2.6, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{page: \"Brand / Voice and tone\"}", out: "{pages: 2, words: 1840}" },
    Call { agent: 2, name: "Read pricing frames", llm: false, mark: Mark::Figma, head: "figma.get_frames", at: 2.05, end: 2.9, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{frames: [\"Pricing / Desktop\", \"Pricing / Mobile\"]}", out: "{frames: 3, slotsPerPlan: 6}" },
    Call { agent: 2, name: "Draft plan copy", llm: true, mark: Mark::Claude, head: "Sonnet 5.5", at: 3., end: 6.9, cost: 0.091, tin: 9800, tout: 4100, fail: false, prompt: true, args: "Voice guide, research summary, 3 frames with 6 slots each", out: "Free: \u{201c}Start for free\u{201d} \u{00b7} Pro: \u{201c}For growing teams\u{201d} \u{00b7} Team: \u{201c}Everything, together\u{201d}" },
    Call { agent: 2, name: "Save draft", llm: false, mark: Mark::Notion, head: "notion.update_page", at: 7., end: 7.6, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{page: \"Launch / Pricing copy v1\", sections: 3}", out: "Page updated \u{2013} 3 sections" },
    Call { agent: 3, name: "Create branch", llm: false, mark: Mark::Git, head: "git.create_branch", at: 2.7, end: 3.05, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{name: \"feat/pricing-page\", from: \"main\"}", out: "Branch created" },
    Call { agent: 3, name: "Write pricing page", llm: true, mark: Mark::Gpt, head: "GPT-6 Sol", at: 3.1, end: 6.4, cost: 0.162, tin: 18400, tout: 6200, fail: false, prompt: true, args: "Figma frames, plan copy, the existing /pricing route", out: "pricing/page.tsx, PlanCard.tsx, 3 more files \u{2013} 412 lines" },
    Call { agent: 3, name: "Create prices", llm: false, mark: Mark::Stripe, head: "stripe.create_price", at: 6.5, end: 7., cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "[{plan: \"Pro\", unit_amount: 800, per: \"seat / month\"}, {plan: \"Team\", unit_amount: 1200, per: \"seat / month\"}]", out: "{created: 2, mode: \"test\"}" },
    Call { agent: 3, name: "Run checkout tests", llm: false, mark: Mark::Git, head: "run_tests", at: 7.1, end: 8.5, cost: 0., tin: 0, tout: 0, fail: true, prompt: false, args: "{command: \"pnpm test checkout\"}", out: "2 of 14 checkout tests fail \u{2013} coupon codes aren't applied to seat prices" },
    Call { agent: 3, name: "Fix coupon handling", llm: true, mark: Mark::Gpt, head: "GPT-6 Sol", at: 8.6, end: 9.9, cost: 0.072, tin: 12600, tout: 1900, fail: false, prompt: true, args: "The two failing tests and checkout/coupon.ts", out: "Apply the coupon per seat, not to the total \u{2013} 1 file changed" },
    Call { agent: 3, name: "Run checkout tests", llm: false, mark: Mark::Git, head: "run_tests", at: 10., end: 11.2, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{command: \"pnpm test checkout\"}", out: "{passed: 14, failed: 0}" },
    Call { agent: 3, name: "Open pull request", llm: false, mark: Mark::Git, head: "git.open_pr", at: 11.3, end: 12.2, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{head: \"feat/pricing-page\", base: \"main\", reviewers: 2}", out: "{pr: 482, url: \"github.com/acme/web/pull/482\"}" },
    Call { agent: 0, name: "Update plans", llm: false, mark: Mark::Hub, head: "hubspot.update_products", at: 12.45, end: 13., cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{products: [\"Free\", \"Pro\", \"Team\"]}", out: "{updated: 3}" },
    Call { agent: 0, name: "Post to #launch", llm: false, mark: Mark::Slack, head: "slack.post_message", at: 12.5, end: 13.3, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{channel: \"#launch\", text: \"Pricing page is ready for review \u{2013} PR #482\"}", out: "{ok: true, reactions: 3}" },
    Call { agent: 4, name: "Check budget", llm: false, mark: Mark::Shield, head: "budget.check", at: 1., end: 1.4, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{limit: \"$2.00\", spent: \"$0.12\"}", out: "Within budget \u{2013} 6% used" },
    Call { agent: 4, name: "Scan for secrets", llm: false, mark: Mark::Git, head: "scan_secrets", at: 6.6, end: 7., cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{branch: \"feat/pricing-page\"}", out: "No secrets found in 5 files" },
    Call { agent: 4, name: "Review failed tests", llm: true, mark: Mark::Claude, head: "Haiku 5.5", at: 8.55, end: 9.3, cost: 0.004, tin: 4200, tout: 310, fail: false, prompt: true, args: "2 failing checkout tests and the coder's plan to fix them", out: "Retry allowed \u{2013} the fix only touches checkout/coupon.ts" },
    Call { agent: 4, name: "Check PR diff", llm: false, mark: Mark::Shield, head: "review_diff", at: 12.25, end: 12.7, cost: 0., tin: 0, tout: 0, fail: false, prompt: false, args: "{pr: 482}", out: "412 lines, no risky files" },
];

struct Glide {
    from: Cell<f32>,
    to: Cell<f32>,
    at: Cell<Option<Instant>>,
}

impl Glide {
    fn new() -> Self {
        Self {
            from: Cell::new(0.),
            to: Cell::new(0.),
            at: Cell::new(None),
        }
    }

    fn reset(&self) {
        self.from.set(0.);
        self.to.set(0.);
        self.at.set(None);
    }

    fn shown(&self) -> f32 {
        let Some(at) = self.at.get() else {
            return self.to.get();
        };
        let u = ease_glide((at.elapsed().as_secs_f32() / 0.42).min(1.));
        self.from.get() + (self.to.get() - self.from.get()) * u
    }

    fn toward(&self, target: f32) -> f32 {
        if self.at.get().is_none() && self.to.get() == 0. && self.from.get() == 0. {
            self.from.set(target);
            self.to.set(target);
            return target;
        }
        if (self.to.get() - target).abs() > 0.4 {
            self.from.set(self.shown());
            self.to.set(target);
            self.at.set(Some(Instant::now()));
        }
        self.shown()
    }
}

pub(crate) struct RunInspectorState {
    pub(super) auto: bool,
    steps: u32,
    pub(crate) frame: u32,
    pub(crate) wave: u16,
    user: bool,
    picked: Option<u8>,
    call: Option<u8>,
    pub(crate) more: [bool; 5],
    pub(crate) folded: bool,
    fold_at: Option<Instant>,
    pick_at: Option<Instant>,
    open_at: Option<Instant>,
    prev_dim: u8,
    pub(crate) born: [Option<Instant>; 5],
    heights: [Glide; 5],
    orch_x: Glide,
}

impl RunInspectorState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            steps: 0,
            frame: 0,
            wave: 0,
            user: false,
            picked: None,
            call: None,
            more: [false; 5],
            folded: false,
            fold_at: None,
            pick_at: None,
            open_at: None,
            prev_dim: 0,
            born: [Some(Instant::now()), None, None, None, None],
            heights: [
                Glide::new(),
                Glide::new(),
                Glide::new(),
                Glide::new(),
                Glide::new(),
            ],
            orch_x: Glide::new(),
        }
    }

    pub(super) fn tick(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        if !self.auto {
            return;
        }
        let sel = self.selection();
        let open = self.open_call();
        self.steps += 1;
        if self.steps >= LOOP {
            self.steps = 0;
            self.wave = self.wave.wrapping_add(1);
            self.born = [None; 5];
            self.more = [false; 5];
            self.folded = false;
            self.fold_at = None;
            for height in &self.heights {
                height.reset();
            }
            self.orch_x.reset();
        }
        self.note_born();
        if self.selection() != sel {
            self.prev_dim = dim_mask(sel);
            self.pick_at = Some(Instant::now());
        }
        if self.open_call() != open {
            self.open_at = Some(Instant::now());
        }
    }

    fn note_born(&mut self) {
        let t = self.run_sec();
        for i in 0..5 {
            if self.born[i].is_none() && t + 1e-4 >= AGENTS[i].at {
                self.born[i] = Some(Instant::now());
            }
        }
    }

    fn run_sec(&self) -> f32 {
        self.steps.min(HOLD) as f32 * 0.05
    }

    fn selection(&self) -> Option<u8> {
        if self.user {
            self.picked
        } else if self.steps >= FOCUS_ON && self.steps < FOCUS_OFF {
            Some(3)
        } else {
            None
        }
    }

    fn open_call(&self) -> Option<u8> {
        if self.user {
            self.call
        } else if self.steps >= FOCUS_ON && self.steps < FOCUS_OFF {
            CALLS.iter().position(|call| call.fail).map(|i| i as u8)
        } else {
            None
        }
    }

    fn take_over(&mut self) {
        if !self.user {
            self.picked = self.selection();
            self.call = self.open_call();
            self.user = true;
        }
        self.auto = false;
    }

    pub(crate) fn pick(&mut self, id: u8) {
        let cur = self.selection();
        self.prev_dim = dim_mask(cur);
        self.take_over();
        self.picked = if cur == Some(id) || id == 0 {
            None
        } else {
            Some(id)
        };
        self.pick_at = Some(Instant::now());
    }

    pub(crate) fn toggle_call(&mut self, id: u8) {
        let cur = self.open_call();
        self.take_over();
        let next = if cur == Some(id) { None } else { Some(id) };
        if self.call != next {
            self.open_at = Some(Instant::now());
        }
        self.call = next;
    }

    pub(crate) fn toggle_fold(&mut self) {
        self.take_over();
        self.folded = !self.folded;
        self.fold_at = Some(Instant::now());
    }

    pub(crate) fn toggle_more(&mut self, agent: u8) {
        self.take_over();
        let i = agent as usize;
        self.more[i] = !self.more[i];
    }

    pub(crate) fn fold_p(&self, dur: f32, glide: bool, clean: bool) -> f32 {
        let Some(at) = self.fold_at else {
            return if self.folded { 1. } else { 0. };
        };
        let t = (at.elapsed().as_secs_f32() / dur).min(1.);
        let eased = if glide {
            ease_glide(t)
        } else {
            ease_ui(clean, t)
        };
        if self.folded { eased } else { 1. - eased }
    }

    pub(crate) fn node_opacity(&self, i: usize, _clean: bool) -> f32 {
        let now = dim_mask(self.selection()) & (1 << i) != 0;
        let was = self.prev_dim & (1 << i) != 0;
        let u = self
            .pick_at
            .map(|at| ease_std((at.elapsed().as_secs_f32() / 0.24).min(1.)))
            .unwrap_or(1.);
        let from = if was { 0.4 } else { 1. };
        let to = if now { 0.4 } else { 1. };
        from + (to - from) * u
    }

    pub(crate) fn open_u(&self) -> f32 {
        self.open_at
            .map(|at| ease_ui(false, (at.elapsed().as_secs_f32() / 0.26).min(1.)))
            .unwrap_or(1.)
    }
}

fn dim_mask(sel: Option<u8>) -> u8 {
    match sel {
        Some(i) => ((1u8 << 5) - 1) ^ (1 << i),
        None => 0,
    }
}

fn ease_std(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..5 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-3 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}

pub(crate) fn alive(i: usize, t: f32) -> bool {
    t + 1e-4 >= AGENTS[i].at
}

pub(crate) fn done_at(at: f32, end: f32, t: f32) -> bool {
    t + 1e-4 >= end && t + 1e-4 >= at
}

fn progress(call: &Call, t: f32) -> f32 {
    if done_at(call.at, call.end, t) {
        1.
    } else {
        ((t - call.at) / (call.end - call.at)).clamp(0., 1.)
    }
}

fn cost_now(call: &Call, t: f32) -> f32 {
    if call.cost <= 0. || t + 1e-4 < call.at {
        return 0.;
    }
    if call.llm {
        call.cost * (0.25 + 0.75 * progress(call, t))
    } else if done_at(call.at, call.end, t) {
        call.cost
    } else {
        0.
    }
}

fn tokens_now(call: &Call, t: f32) -> u32 {
    if (call.tin == 0 && call.tout == 0) || t + 1e-4 < call.at {
        return 0;
    }
    call.tin + (call.tout as f32 * progress(call, t)).round() as u32
}

fn direct_cost(agent: u8, t: f32) -> f32 {
    CALLS
        .iter()
        .filter(|call| call.agent == agent)
        .map(|call| cost_now(call, t))
        .sum()
}

pub(crate) fn card_cost(agent: u8, t: f32) -> f32 {
    let mut sum = direct_cost(agent, t);
    if agent == 0 {
        for kid in 1..4 {
            sum += direct_cost(kid, t);
        }
    }
    sum
}

pub(crate) fn elapsed_sec(agent: &Agent, t: f32) -> f32 {
    let end = if done_at(agent.at, agent.end, t) {
        agent.end
    } else {
        t.max(agent.at)
    };
    (end - agent.at).max(0.)
}

pub(crate) fn money(value: f32) -> String {
    if value < 0.000_5 {
        "$0".into()
    } else if value < 0.01 {
        format!("${value:.3}")
    } else {
        format!("${value:.2}")
    }
}

fn tokens_text(n: u32) -> String {
    if n >= 1_000_000 {
        let digits = if n >= 10_000_000 { 0 } else { 1 };
        format!("{:.*}M", digits, n as f32 / 1_000_000.)
    } else if n >= 1_000 {
        let digits = if n >= 10_000 { 0 } else { 1 };
        format!("{:.*}k", digits, n as f32 / 1_000.)
    } else {
        n.to_string()
    }
}

fn clock_text(total: i32) -> String {
    if total < 60 {
        format!("{total}s")
    } else if total < 3600 {
        format!("{}m {:02}s", total / 60, total % 60)
    } else {
        let minutes = total / 60;
        format!("{}h {:02}m", minutes / 60, minutes % 60)
    }
}

pub(crate) fn dur_card(ms: f32) -> String {
    clock_text((ms / 1000.).round().max(0.) as i32)
}

pub(crate) fn dur_fact(ms: f32) -> String {
    if ms < 10_000. {
        return format!("{:.1}s", (ms / 1000.).max(0.));
    }
    let total = (ms / 1000.).round().max(0.) as i32;
    if total < 60 {
        format!("{total}s")
    } else if total < 600 {
        format!("{}m {:02}s", total / 60, total % 60)
    } else if total < 3600 {
        format!("{}m", total / 60)
    } else {
        let minutes = total / 60;
        format!("{}h {:02}m", minutes / 60, minutes % 60)
    }
}

pub(crate) fn card_w(clean: bool) -> f32 {
    if clean { 292. } else { 300. }
}

fn indent_of(clean: bool) -> f32 {
    if clean { 32. } else { 24. }
}

pub(crate) fn kid_x(slot: usize, clean: bool) -> f32 {
    let hang = card_w(clean) + indent_of(clean);
    let start = (CANVAS - (hang * 3. + 16.)) / 2.;
    start + slot as f32 * (hang + 8.)
}

fn anchor_x(clean: bool, spread: bool) -> f32 {
    let pad = if spread { indent_of(clean) } else { 0. };
    (CANVAS - pad - card_w(clean)) / 2.
}

pub(crate) fn rise_of(born: Option<Instant>, delay: f32, clean: bool) -> f32 {
    let Some(at) = born else { return 0. };
    let t = (at.elapsed().as_secs_f32() - delay) / 0.36;
    if t <= 0. {
        0.
    } else {
        ease_ui(clean, t.min(1.))
    }
}

pub(crate) fn link_of(born: Option<Instant>, clean: bool) -> f32 {
    let Some(at) = born else { return 0. };
    ease_ui(clean, (at.elapsed().as_secs_f32() / 0.42).min(1.))
}

pub(crate) fn calls_of(agent: u8, t: f32, more: bool) -> Vec<u8> {
    let mut ids: Vec<u8> = CALLS
        .iter()
        .enumerate()
        .filter(|(_, call)| call.agent == agent && t + 1e-4 >= call.at)
        .map(|(i, _)| i as u8)
        .collect();
    if !more && ids.len() > 5 {
        ids.truncate(4);
    }
    ids
}

pub(crate) fn started_count(agent: u8, t: f32) -> usize {
    CALLS
        .iter()
        .filter(|call| call.agent == agent && t + 1e-4 >= call.at)
        .count()
}

fn wrapped(text: &str) -> f32 {
    let n = text.chars().count().max(1);
    ((n + 33) / 34).clamp(1, 3) as f32
}

fn detail_h(call: &Call, t: f32, clean: bool) -> f32 {
    let lh = if clean { 17. } else { 18. };
    let body_lines = if done_at(call.at, call.end, t) {
        wrapped(call.out)
    } else {
        1.
    };
    let mut height = 8. + 17. + 16. + 2. + body_lines * lh;
    if !call.args.is_empty() {
        height += 2. + 16.;
    }
    height + 4.
}

fn trace_body(agent: u8, t: f32, more: bool, open: Option<u8>, clean: bool) -> f32 {
    let ids = calls_of(agent, t, more);
    if ids.is_empty() {
        return 0.;
    }
    let row = if clean { 24. } else { 26. };
    let mut body = 0.;
    for (n, id) in ids.iter().enumerate() {
        if n > 0 {
            body += 1.;
        }
        body += row;
        if open == Some(*id) {
            body += detail_h(&CALLS[*id as usize], t, clean);
        }
    }
    let total = started_count(agent, t);
    if total > 5 {
        body += 1. + if clean { 22. } else { 24. };
    }
    body
}

pub(crate) fn natural_h(agent: u8, t: f32, more: bool, open: Option<u8>, clean: bool) -> f32 {
    let trace = trace_body(agent, t, more, open, clean);
    if clean {
        if trace > 0. { 110. + trace } else { 96. }
    } else if trace > 0. {
        124. + trace
    } else {
        112.
    }
}

fn in_scope(agent: u8, sel: Option<u8>) -> bool {
    match sel {
        None => agent != 4,
        Some(i) => agent == i || (i == 0 && agent != 4),
    }
}

fn scope_agent(sel: Option<u8>) -> u8 {
    sel.unwrap_or(0)
}

#[derive(Clone, Copy)]
pub(crate) struct Bars {
    pub(crate) track: Hsla,
    pub(crate) picked: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) llm: Hsla,
    pub(crate) llm_edge: Hsla,
    pub(crate) tool: Hsla,
    pub(crate) tool_edge: Hsla,
    pub(crate) err: Hsla,
    pub(crate) err_edge: Hsla,
    pub(crate) faint: Hsla,
    pub(crate) sheen: Hsla,
}

fn bars(clean: bool) -> Bars {
    if clean {
        Bars {
            track: hue(0x0000000a),
            picked: hue(0x0060e20f),
            hover: hue(0x0000000d),
            llm: hue(0xa651f024),
            llm_edge: hue(0xa651f061),
            tool: hue(0x14b3f01f),
            tool_edge: hue(0x14b3f057),
            err: hue(0xf52b0020),
            err_edge: hue(0xf044386b),
            faint: hue(0x00000045),
            sheen: hue(0xffffffb3),
        }
    } else {
        Bars {
            track: hue(0xf3f3f3ff),
            picked: hue(0xeaf6ffff),
            hover: hue(0xf5f5f5ff),
            llm: hue(0xf1e9fbff),
            llm_edge: hue(0xd0b7eeff),
            tool: hue(0xe2f1f6ff),
            tool_edge: hue(0xa9d2e2ff),
            err: hue(0xfdeceaff),
            err_edge: hue(0xff8a7aff),
            faint: hue(0xb8b8b8ff),
            sheen: hue(0xffffffcc),
        }
    }
}

fn plate(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 1., 0x00000014),
            shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        node_shadow(&tree_skin(false))
    }
}

fn tree_skin(clean: bool) -> Skin {
    super::agent_tree_draw::skin(if clean { Look::Clean } else { Look::Default })
}

pub(crate) fn card_lift(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000001a),
            shade(0., 2., 6., -2., 0x0000001f),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xe0e0e0ff),
            shade(0., 4., 12., -4., 0x0000001a),
        ]
    }
}

pub(super) fn run_inspector_view(
    state: &RunInspectorState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = look == Look::Clean;
    let skin = tree_skin(clean);
    let ink = bars(clean);
    let t = state.run_sec();
    let open = state.open_call();
    let sel = state.selection();
    let leave = state.fold_p(0.28, false, clean);
    let mut shown = [0.; 5];
    let mut live = [false; 5];
    for i in 0..5 {
        live[i] = alive(i, t);
        if live[i] {
            let target = natural_h(i as u8, t, state.more[i], open, clean);
            shown[i] = state.heights[i].toward(target);
        }
    }
    let kids: Vec<usize> = [1, 2, 3].into_iter().filter(|&i| live[i]).collect();
    let spread = !kids.is_empty() && !state.folded;
    let orch = state.orch_x.toward(anchor_x(clean, spread));
    let root_h = shown[0].max(if live[4] { shown[4] } else { 0. });
    let gap = if kids.is_empty() {
        0.
    } else {
        40. * (1. - leave)
    };
    let level_y = root_h + gap;
    let mut kid_h = 0_f32;
    for &i in &kids {
        kid_h = kid_h.max(shown[i] * (1. - leave));
    }
    let tree_h = if kids.is_empty() {
        root_h
    } else {
        level_y + kid_h
    } + 16.;
    let title = AGENTS[0].task;
    div()
        .id("run-inspector")
        .w(px(CANVAS))
        .font_family("Inter")
        .text_size(px(if clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(skin.text)
        .flex()
        .flex_col()
        .items_center()
        .when(!clean, |el| el.pt(px(4.)).pb(px(4.)))
        .child(title_bar(&skin, t, title))
        .child(facts(&skin, t, sel))
        .child(super::run_inspector_view::tree(
            state, &skin, &ink, cx, t, open, clean, orch, shown, live, &kids, level_y, tree_h,
            leave,
        ))
        .into_any_element()
}

fn title_bar(skin: &Skin, t: f32, title: &str) -> AnyElement {
    let mut agents = 0;
    let mut running = 0;
    for i in 0..5 {
        if !alive(i, t) {
            continue;
        }
        agents += 1;
        if !done_at(AGENTS[i].at, AGENTS[i].end, t) {
            running += 1;
        }
    }
    let sum_size = if skin.clean { 12. } else { 12.5 };
    let sum_lh = if skin.clean { 16. } else { 18. };
    let weight = if skin.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let mut sum = div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(if skin.clean { 10. } else { 12. }))
        .text_size(px(sum_size))
        .line_height(px(sum_lh))
        .text_color(skin.muted)
        .child(if agents == 1 {
            "1 agent".to_string()
        } else {
            format!("{agents} agents")
        });
    if running > 0 {
        sum = sum.child(
            div()
                .text_color(skin.brand_fg)
                .child(format!("{running} running")),
        );
    }
    sum = sum.child(
        div()
            .min_w(px(if skin.clean { 44. } else { 46. }))
            .flex()
            .justify_end()
            .child(
                div()
                    .font_weight(weight)
                    .text_color(skin.ink)
                    .child(money(card_cost(0, t))),
            ),
    );
    div()
        .w(px(DETAILS))
        .mb(px(if skin.clean { 16. } else { 18. }))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(spark(skin.accent)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(weight)
                .text_color(if skin.clean { skin.strong } else { skin.ink })
                .child(title.to_string()),
        )
        .child(sum)
        .into_any_element()
}

fn facts(skin: &Skin, t: f32, sel: Option<u8>) -> AnyElement {
    let root = scope_agent(sel);
    let agent = &AGENTS[root as usize];
    let mut cost = 0.;
    let mut tokens = 0u32;
    let mut models = 0;
    let mut tools = 0;
    let mut errors = 0;
    for call in &CALLS {
        if !in_scope(call.agent, sel) || t + 1e-4 < call.at {
            continue;
        }
        cost += cost_now(call, t);
        tokens += tokens_now(call, t);
        if call.llm {
            models += 1;
        } else {
            tools += 1;
        }
        if call.fail && done_at(call.at, call.end, t) {
            errors += 1;
        }
    }
    let cells = [
        ("Duration", dur_fact(elapsed_sec(agent, t) * 6000.), false),
        ("Cost", money(cost), false),
        ("Tokens", tokens_text(tokens), false),
        ("Model calls", models.to_string(), false),
        ("Tool calls", tools.to_string(), false),
        ("Errors", errors.to_string(), errors > 0),
    ];
    let mut row = div().flex().gap(px(28.)).w_full();
    for (label, value, bad) in cells {
        row = row.child(fact(label, &value, bad, skin));
    }
    let head = div()
        .w_full()
        .px(px(if skin.clean { 20. } else { 18. }))
        .py(px(12.))
        .when(!skin.clean, |el| {
            el.rounded(px(12.)).bg(skin.paper).shadow(node_shadow(skin))
        })
        .child(row);
    let mut card = div().w(px(DETAILS)).mb(px(24.));
    if skin.clean {
        card = card
            .rounded(px(10.))
            .bg(skin.paper)
            .shadow(plate(true))
            .child(head);
    } else {
        card = card.rounded(px(16.)).bg(skin.tray).p(px(4.)).child(head);
    }
    card.into_any_element()
}

fn fact(label: &str, value: &str, bad: bool, skin: &Skin) -> AnyElement {
    let dt = if skin.clean { 11. } else { 12. };
    let dd = if skin.clean { 13. } else { 14. };
    let lh = if skin.clean { 18. } else { 20. };
    div()
        .flex_1()
        .min_w(px(0.))
        .child(
            div()
                .text_size(px(dt))
                .line_height(px(16.))
                .text_color(skin.muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .text_size(px(dd))
                .line_height(px(lh))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if bad { skin.bad_fg } else { skin.ink })
                .child(value.to_string()),
        )
        .into_any_element()
}

pub(crate) fn clip(text: &str, size: f32, lh: f32, color: Hsla, weight: FontWeight) -> AnyElement {
    div()
        .h(px(lh))
        .line_height(px(lh))
        .text_size(px(size))
        .font_weight(weight)
        .text_color(color)
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .child(text.to_string())
        .into_any_element()
}
