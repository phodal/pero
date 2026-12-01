//! Trace Waterfall — where the time and money of a launch run go.
//!
//! The gallery ticks every 50ms. One demo second is 300 trace milliseconds
//! (the preview's ×6 clock). The run plays for 13.6s, holds until 17s, then
//! loops. At 6.9s Researcher folds, at 8.3s Writer folds, and from 8.9s to
//! 10.9s the failed checkout span is open. A click sets `auto` false.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;
use super::trace_waterfall_draw as mark;

const N: usize = 23;
const LOOP: u32 = 340;
const DONE_STEP: u32 = 272;
const FOLD_RESEARCH: u32 = 138;
const FOLD_WRITER: u32 = 166;
const OPEN_AT: u32 = 178;
const CLOSE_AT: u32 = 218;
const RESEARCH: usize = 2;
const WRITER: usize = 8;
const TESTS: u8 = 17;
const ROOT_W: f32 = 860.;
const AGENT: u8 = 0;
const SUB: u8 = 1;
const LLM: u8 = 2;
const TOOL: u8 = 3;

struct Span {
    parent: u8,
    name: &'static str,
    kind: u8,
    detail: &'static str,
    model: &'static str,
    at: f32,
    end: f32,
    tin: u32,
    tout: u32,
    cost: f32,
    fail: bool,
    logo: u8,
    input: &'static str,
    output: &'static str,
    error: &'static str,
}

#[rustfmt::skip]
const SPANS: [Span; N] = [
    Span { parent: 255, name: "Orchestrator", kind: AGENT, detail: "Opus 5.5", model: "Opus 5.5", at: 0., end: 13.6, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_CLAUDE, input: "Launch the new pricing page by Friday", output: "Pricing page is live behind a flag – PR #482 open, copy in Notion, plans in HubSpot, #launch told", error: "" },
    Span { parent: 0, name: "Plan the launch", kind: LLM, detail: "Opus 5.5", model: "Opus 5.5", at: 0.15, end: 1.3, tin: 3240, tout: 880, cost: 0.115, fail: false, logo: mark::LOGO_CLAUDE, input: "Split “launch the new pricing page” into research, copy and build", output: "3 sub-agents: Researcher, Writer, Coder – Slack and HubSpot at the end", error: "" },
    Span { parent: 0, name: "Researcher", kind: SUB, detail: "Sonnet 5.5", model: "Sonnet 5.5", at: 1.35, end: 6.3, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_CLAUDE, input: "Compare the pricing of five competitors", output: "Most charge per seat; two have a free tier – summary in Notion", error: "" },
    Span { parent: 2, name: "web_search", kind: TOOL, detail: "Linear pricing", model: "", at: 1.5, end: 2.4, tin: 0, tout: 0, cost: 0.005, fail: false, logo: mark::LOGO_SEARCH, input: "linear.app pricing per seat 2026", output: "8 results – linear.app/pricing first", error: "" },
    Span { parent: 2, name: "web_search", kind: TOOL, detail: "Notion pricing", model: "", at: 1.55, end: 2.75, tin: 0, tout: 0, cost: 0.005, fail: false, logo: mark::LOGO_SEARCH, input: "notion pricing plans business", output: "10 results – notion.com/pricing first", error: "" },
    Span { parent: 2, name: "Query plan usage", kind: TOOL, detail: "Postgres", model: "", at: 1.62, end: 2.2, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_DB, input: "select plan, count(*) from workspaces group by plan", output: "Free 8,412 · Pro 1,906 · Team 311", error: "" },
    Span { parent: 2, name: "Read G2 reviews", kind: TOOL, detail: "120 pages", model: "", at: 2.5, end: 4.6, tin: 0, tout: 0, cost: 0.02, fail: false, logo: mark::LOGO_WEB, input: "g2.com reviews that mention price, last 12 months", output: "120 reviews read – 38 mention per-seat pricing", error: "" },
    Span { parent: 2, name: "Summarize findings", kind: LLM, detail: "Gemini 3.8 Flash", model: "Gemini 3.8 Flash", at: 4.65, end: 6.2, tin: 41200, tout: 1350, cost: 0.018, fail: false, logo: mark::LOGO_GEMINI, input: "5 pricing pages, 120 reviews, our plan usage", output: "Per seat wins; keep a free tier; Team at $12 undercuts Linear", error: "" },
    Span { parent: 0, name: "Writer", kind: SUB, detail: "Sonnet 5.5", model: "Sonnet 5.5", at: 1.9, end: 8.1, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_CLAUDE, input: "Write the copy for the three plans", output: "Copy for Free, Pro and Team – saved in Notion", error: "" },
    Span { parent: 8, name: "Read brand voice", kind: TOOL, detail: "Notion", model: "", at: 2., end: 2.6, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_NOTION, input: "Brand / Voice and tone", output: "2 pages, 1,840 words", error: "" },
    Span { parent: 8, name: "Read pricing frames", kind: TOOL, detail: "Figma", model: "", at: 2.05, end: 2.9, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_FIGMA, input: "Pricing / Desktop, Pricing / Mobile", output: "3 frames – 6 text slots per plan", error: "" },
    Span { parent: 8, name: "Draft plan copy", kind: LLM, detail: "Sonnet 5.5", model: "Sonnet 5.5", at: 3., end: 6.9, tin: 9800, tout: 4100, cost: 0.091, fail: false, logo: mark::LOGO_CLAUDE, input: "Voice guide, research summary, 3 frames with 6 slots each", output: "Free: “Start for free” · Pro: “For growing teams” · Team: “Everything, together”", error: "" },
    Span { parent: 8, name: "Save draft", kind: TOOL, detail: "Notion", model: "", at: 7., end: 7.6, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_NOTION, input: "Launch / Pricing copy v1", output: "Page updated – 3 sections", error: "" },
    Span { parent: 0, name: "Coder", kind: SUB, detail: "GPT-6 Sol", model: "GPT-6 Sol", at: 2.6, end: 12.4, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_OPENAI, input: "Build the page and wire up checkout", output: "PR #482 – pricing page, Stripe prices, checkout tests green", error: "" },
    Span { parent: 13, name: "Create branch", kind: TOOL, detail: "GitHub", model: "", at: 2.7, end: 3.05, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_GITHUB, input: "feat/pricing-page from main", output: "Branch created", error: "" },
    Span { parent: 13, name: "Write pricing page", kind: LLM, detail: "GPT-6 Sol", model: "GPT-6 Sol", at: 3.1, end: 6.4, tin: 18400, tout: 6200, cost: 0.162, fail: false, logo: mark::LOGO_OPENAI, input: "Figma frames, plan copy, the existing /pricing route", output: "pricing/page.tsx, PlanCard.tsx, 3 more files – 412 lines", error: "" },
    Span { parent: 13, name: "Create prices", kind: TOOL, detail: "Stripe", model: "", at: 6.5, end: 7., tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_STRIPE, input: "Pro $8 / seat / month, Team $12 / seat / month", output: "2 prices created in test mode", error: "" },
    Span { parent: 13, name: "Run checkout tests", kind: TOOL, detail: "GitHub", model: "", at: 7.1, end: 8.5, tin: 0, tout: 0, cost: -1., fail: true, logo: mark::LOGO_GITHUB, input: "pnpm test checkout", output: "", error: "2 of 14 checkout tests fail – coupon codes aren't applied to seat prices" },
    Span { parent: 13, name: "Fix coupon handling", kind: LLM, detail: "GPT-6 Sol", model: "GPT-6 Sol", at: 8.6, end: 9.9, tin: 12600, tout: 1900, cost: 0.072, fail: false, logo: mark::LOGO_OPENAI, input: "The two failing tests and checkout/coupon.ts", output: "Apply the coupon per seat, not to the total – 1 file changed", error: "" },
    Span { parent: 13, name: "Run checkout tests", kind: TOOL, detail: "retry", model: "", at: 10., end: 11.2, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_GITHUB, input: "pnpm test checkout", output: "14 of 14 passed", error: "" },
    Span { parent: 13, name: "Open pull request", kind: TOOL, detail: "#482", model: "", at: 11.3, end: 12.2, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_GITHUB, input: "feat/pricing-page → main", output: "PR #482 opened, 2 reviewers asked", error: "" },
    Span { parent: 0, name: "Update plans", kind: TOOL, detail: "HubSpot", model: "", at: 12.45, end: 13., tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_HUB, input: "Products: Free, Pro, Team", output: "3 products updated", error: "" },
    Span { parent: 0, name: "Post to #launch", kind: TOOL, detail: "Slack", model: "", at: 12.5, end: 13.3, tin: 0, tout: 0, cost: -1., fail: false, logo: mark::LOGO_SLACK, input: "Pricing page is ready for review – PR #482", output: "Posted, 3 reactions", error: "" },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Run,
    Done,
    Fail,
}

#[derive(Clone, Copy)]
struct Live {
    on: bool,
    done: bool,
    start: f32,
    dur: f32,
    tin: u32,
    tout: u32,
    cost: Option<f32>,
}

struct Snap {
    lives: [Live; N],
    now: f32,
    running: bool,
    slow: Option<usize>,
    dur: f32,
    cost: f32,
    tokens: u32,
    llms: u32,
    tools: u32,
    errors: u32,
}

struct Skin {
    clean: bool,
    tray: Hsla,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    line: Hsla,
    grid: Hsla,
    zero: Hsla,
    guide: Hsla,
    hover: Hsla,
    selected: Hsla,
    chip: Hsla,
    wash: Hsla,
    accent: Hsla,
    now: Hsla,
    brand_bg: Hsla,
    brand_fg: Hsla,
    ok_bg: Hsla,
    ok_fg: Hsla,
    err_bg: Hsla,
    err_fg: Hsla,
    slow_bg: Hsla,
    slow_fg: Hsla,
    name: f32,
    row: f32,
    bar: f32,
    axis: f32,
}

pub(super) struct TraceWaterfallState {
    pub(super) auto: bool,
    steps: u32,
    wave: u32,
    synced: u32,
    folded: [bool; N],
    was_folded: [bool; N],
    fold_at: [Option<Instant>; N],
    open: Option<u8>,
    open_prev: Option<u8>,
    open_at: Option<Instant>,
    closing: Option<u8>,
    close_at: Option<Instant>,
    born: [Option<Instant>; N],
    delay_ms: [u16; N],
    hide_at: [Option<Instant>; N],
    show_at: [Option<Instant>; N],
    was_hidden: [bool; N],
    range_from: f32,
    range_to: f32,
    range_at: Option<Instant>,
    slow: Option<u8>,
    slow_at: Instant,
}

impl TraceWaterfallState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            steps: 0,
            wave: 0,
            synced: u32::MAX,
            folded: [false; N],
            was_folded: [false; N],
            fold_at: [None; N],
            open: None,
            open_prev: None,
            open_at: None,
            closing: None,
            close_at: None,
            born: [None; N],
            delay_ms: [0; N],
            hide_at: [None; N],
            show_at: [None; N],
            was_hidden: [false; N],
            range_from: 10_000.,
            range_to: 10_000.,
            range_at: None,
            slow: None,
            slow_at: Instant::now(),
        };
        state.sync();
        state
    }

    pub(super) fn tick(&mut self) {
        if self.auto {
            self.steps += 1;
            if self.steps >= LOOP {
                self.reset();
            }
            self.script();
        }
        self.sync();
    }

    fn reset(&mut self) {
        self.steps = 0;
        self.wave = self.wave.wrapping_add(1);
        self.folded = [false; N];
        self.was_folded = [false; N];
        self.fold_at = [None; N];
        self.open = None;
        self.open_prev = None;
        self.open_at = None;
        self.closing = None;
        self.close_at = None;
        self.born = [None; N];
        self.delay_ms = [0; N];
        self.hide_at = [None; N];
        self.show_at = [None; N];
        self.was_hidden = [false; N];
        self.range_from = 10_000.;
        self.range_to = 10_000.;
        self.range_at = None;
        self.slow = None;
    }

    fn script(&mut self) {
        self.folded = [false; N];
        self.folded[RESEARCH] = self.steps >= FOLD_RESEARCH;
        self.folded[WRITER] = self.steps >= FOLD_WRITER;
        self.open = if (OPEN_AT..CLOSE_AT).contains(&self.steps) {
            Some(TESTS)
        } else {
            None
        };
    }

    fn pause(&mut self) {
        self.auto = false;
        if self.open.is_some() {
            self.open = None;
        }
        self.sync();
    }

    fn toggle_open(&mut self, id: u8) {
        self.auto = false;
        self.open = if self.open == Some(id) {
            None
        } else {
            Some(id)
        };
        self.sync();
    }

    fn toggle_fold(&mut self, id: u8) {
        self.auto = false;
        let i = id as usize;
        self.folded[i] = !self.folded[i];
        self.sync();
    }

    fn sync(&mut self) {
        let now = Instant::now();
        let fresh = self.synced != self.wave;
        if fresh {
            self.synced = self.wave;
        }
        let mut batch = 0u16;
        for i in 0..N {
            let on = started(self, i);
            let hid = on && ancestor_folded(self, i);
            if on && self.born[i].is_none() {
                let base = if fresh && self.wave == 0 { 60 } else { 0 };
                self.delay_ms[i] = (base + batch * 36).min(400);
                batch += 1;
                self.born[i] = Some(now);
                if hid {
                    self.hide_at[i] = Some(now - Duration::from_millis(400));
                    self.was_hidden[i] = true;
                    continue;
                }
            }
            if on && hid && !self.was_hidden[i] {
                self.hide_at[i] = Some(now);
                self.show_at[i] = None;
            } else if on && !hid && self.was_hidden[i] {
                self.show_at[i] = Some(now);
                self.hide_at[i] = None;
            }
            self.was_hidden[i] = on && hid;
            if self.folded[i] != self.was_folded[i] {
                self.fold_at[i] = Some(now);
                self.was_folded[i] = self.folded[i];
            }
        }
        let picture = snap(self);
        let target = pick_range(picture.now, &picture.lives);
        if (target - self.range_to).abs() > 0.5 {
            self.range_from = self.range_now();
            self.range_to = target;
            self.range_at = Some(now);
        }
        let slow = picture.slow.map(|i| i as u8);
        if slow != self.slow {
            self.slow = slow;
            self.slow_at = now;
        }
        if self.open != self.open_prev {
            if let Some(prev) = self.open_prev {
                self.closing = Some(prev);
                self.close_at = Some(now);
            }
            if self.open.is_some() {
                self.open_at = Some(now);
            }
            self.open_prev = self.open;
        }
        if self
            .close_at
            .is_some_and(|at| at.elapsed().as_secs_f32() > 0.2)
        {
            self.closing = None;
            self.close_at = None;
        }
    }

    fn range_now(&self) -> f32 {
        let Some(at) = self.range_at else {
            return self.range_to;
        };
        let t = (at.elapsed().as_secs_f32() / 0.72).min(1.);
        if t >= 1. {
            return self.range_to;
        }
        self.range_from + (self.range_to - self.range_from) * ease_io(t)
    }
}

fn started(state: &TraceWaterfallState, i: usize) -> bool {
    demo(state) + 1e-3 >= SPANS[i].at
}

fn demo(state: &TraceWaterfallState) -> f32 {
    state.steps.min(DONE_STEP) as f32 * 0.05
}

fn ancestor_folded(state: &TraceWaterfallState, i: usize) -> bool {
    let mut p = SPANS[i].parent;
    while p != 255 {
        if state.folded[p as usize] {
            return true;
        }
        p = SPANS[p as usize].parent;
    }
    false
}

fn kids(i: usize) -> impl Iterator<Item = usize> {
    (0..N).filter(move |k| SPANS[*k].parent == i as u8)
}

fn depth(i: usize) -> usize {
    let mut n = 0;
    let mut p = SPANS[i].parent;
    while p != 255 {
        n += 1;
        p = SPANS[p as usize].parent;
    }
    n
}

fn snap(state: &TraceWaterfallState) -> Snap {
    let d = demo(state);
    let now = (d as f64 * 6000.).round() as f32;
    let lives = std::array::from_fn(|i| {
        let span = &SPANS[i];
        let on = d + 1e-3 >= span.at;
        let done = d + 1e-3 >= span.end;
        let start = (span.at as f64 * 6000.).round() as f32;
        let end = (span.end as f64 * 6000.).round() as f32;
        let dur = if !on {
            0.
        } else if done {
            (end - start).max(0.)
        } else {
            (now - start).max(0.)
        };
        let a = if done {
            1.
        } else {
            ((d - span.at) / (span.end - span.at)).clamp(0., 1.)
        };
        let cost = if span.cost < 0. {
            None
        } else if span.kind == LLM {
            Some(span.cost * (0.25 + 0.75 * a))
        } else if done {
            Some(span.cost)
        } else {
            None
        };
        Live {
            on,
            done,
            start,
            dur,
            tin: if on { span.tin } else { 0 },
            tout: if on && span.tout > 0 {
                (span.tout as f32 * a).round() as u32
            } else {
                0
            },
            cost,
        }
    });
    let mut running = false;
    let mut llms = 0;
    let mut tools = 0;
    let mut errors = 0;
    for i in 0..N {
        if !lives[i].on {
            continue;
        }
        if !lives[i].done {
            running = true;
        }
        if SPANS[i].kind == LLM {
            llms += 1;
        }
        if SPANS[i].kind == TOOL {
            tools += 1;
        }
        if lives[i].done && SPANS[i].fail {
            errors += 1;
        }
    }
    let (tin, tout) = roll_tok(&lives, 0);
    Snap {
        dur: lives[0].dur,
        cost: roll_cost(&lives, 0),
        tokens: tin + tout,
        slow: slowest(&lives),
        lives,
        now,
        running,
        llms,
        tools,
        errors,
    }
}

fn roll_cost(lives: &[Live; N], i: usize) -> f32 {
    let own = lives[i].cost.unwrap_or(0.);
    kids(i)
        .filter(|k| lives[*k].on)
        .fold(own, |sum, k| sum + roll_cost(lives, k))
}

fn roll_tok(lives: &[Live; N], i: usize) -> (u32, u32) {
    let mut tin = lives[i].tin;
    let mut tout = lives[i].tout;
    for k in kids(i) {
        if lives[k].on {
            let (a, b) = roll_tok(lives, k);
            tin += a;
            tout += b;
        }
    }
    (tin, tout)
}

fn slowest(lives: &[Live; N]) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    let mut n = 0;
    for i in 0..N {
        if !lives[i].on || !lives[i].done {
            continue;
        }
        if SPANS[i].kind != LLM && SPANS[i].kind != TOOL {
            continue;
        }
        n += 1;
        let dur = lives[i].dur;
        if best.map(|(_, was)| dur > was).unwrap_or(true) {
            best = Some((i, dur));
        }
    }
    if n > 1 { best.map(|(i, _)| i) } else { None }
}

fn pick_range(now: f32, lives: &[Live; N]) -> f32 {
    let mut far = 0_f32;
    let mut running = false;
    for live in lives {
        if !live.on {
            continue;
        }
        far = far.max(live.start + live.dur);
        if !live.done {
            running = true;
        }
    }
    if running {
        far = far.max(now);
    }
    let need = 10_000_f32.max(far * 1.2);
    const STEPS: [f32; 20] = [
        5_000., 10_000., 15_000., 20_000., 30_000., 45_000., 60_000., 90_000., 120_000., 180_000.,
        300_000., 450_000., 600_000., 900_000., 1_200_000., 1_800_000., 2_700_000., 3_600_000.,
        5_400_000., 7_200_000.,
    ];
    STEPS
        .into_iter()
        .find(|step| *step >= need)
        .unwrap_or_else(|| (need / 3_600_000.).ceil() * 3_600_000.)
}

fn ticks(range: f32, track: f32) -> Vec<f32> {
    let slots = (track / 96.).round().clamp(3., 8.);
    const STEPS: [f32; 15] = [
        1_000., 2_000., 3_000., 5_000., 10_000., 15_000., 20_000., 30_000., 60_000., 120_000.,
        300_000., 600_000., 900_000., 1_800_000., 3_600_000.,
    ];
    let step = STEPS
        .into_iter()
        .find(|step| range / *step <= slots)
        .unwrap_or(range / slots);
    let mut out = Vec::new();
    let mut v = 0.;
    while v < range - 1. && out.len() < 12 {
        out.push(v);
        v += step;
    }
    out
}

fn fmt_cost(n: f32) -> String {
    if n == 0. {
        "$0".into()
    } else if n < 0.001 {
        "<$0.001".into()
    } else if n < 0.01 {
        format!("${n:.3}")
    } else if n < 10. {
        format!("${n:.2}")
    } else {
        format!("${}", n.round() as i64)
    }
}

fn fmt_dur(ms: f32) -> String {
    if ms < 1000. {
        return format!("{}ms", ms.max(0.).round() as i32);
    }
    if ms < 10_000. {
        return format!("{:.1}s", ms / 1000.);
    }
    let t = (ms / 1000.).round() as i32;
    if t < 60 {
        return format!("{t}s");
    }
    let m = t / 60;
    if m < 60 {
        return format!("{m}m {:02}s", t % 60);
    }
    let h = m / 60;
    if h < 24 {
        return format!("{h}h {:02}m", m % 60);
    }
    format!("{}d {}h", h / 24, h % 24)
}

fn fmt_tok(n: u32) -> String {
    let n = n as f32;
    if n < 1000. {
        format!("{}", n.round() as u32)
    } else if n < 100_000. {
        format!("{:.1}k", n / 1000.)
    } else if n < 999_500. {
        format!("{}k", (n / 1000.).round() as u32)
    } else {
        format!("{:.1}M", n / 1_000_000.)
    }
}

fn fmt_axis(ms: f32) -> String {
    let t = (ms / 1000.).round() as i32;
    if t < 60 {
        format!("{t}s")
    } else if t >= 3600 {
        let h = t / 3600;
        let m = (t % 3600) / 60;
        if m == 0 {
            format!("{h}h")
        } else {
            format!("{h}h {m}m")
        }
    } else if t % 60 != 0 {
        format!("{}m {}s", t / 60, t % 60)
    } else {
        format!("{}m", t / 60)
    }
}

fn shown_cost(snap: &Snap, i: usize) -> Option<f32> {
    let branched = kids(i).any(|k| snap.lives[k].on);
    let value = if branched {
        Some(roll_cost(&snap.lives, i))
    } else {
        snap.lives[i].cost
    };
    match value {
        Some(v) if v > 0. && (SPANS[i].kind != TOOL || SPANS[i].cost >= 0.) => Some(v),
        _ => None,
    }
}

fn phase_of(snap: &Snap, i: usize) -> Phase {
    if !snap.lives[i].done {
        Phase::Run
    } else if SPANS[i].fail {
        Phase::Fail
    } else {
        Phase::Done
    }
}

fn kind_name(kind: u8) -> &'static str {
    match kind {
        SUB => "Sub-agent",
        LLM => "LLM call",
        TOOL => "Tool call",
        _ => "Agent run",
    }
}

fn phase_name(phase: Phase, header: bool) -> &'static str {
    match phase {
        Phase::Run if header => "Live",
        Phase::Run => "Running",
        Phase::Done => "Done",
        Phase::Fail => "Failed",
    }
}

fn ease(t: f32, clean: bool) -> f32 {
    let curve = if clean {
        [0.32, 0.72, 0.24, 1.]
    } else {
        [0.22, 1., 0.36, 1.]
    };
    bez(t, curve)
}

fn ease_io(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t < 0.5 {
        4. * t * t * t
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}

fn bez(t: f32, e: [f32; 4]) -> f32 {
    let t = t.clamp(0., 1.);
    let (x1, y1, x2, y2) = (e[0], e[1], e[2], e[3]);
    let mut u = t;
    for _ in 0..5 {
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

fn phase_clock(period: f32) -> f32 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f32())
        .unwrap_or(0.);
    (secs % period) / period
}

fn appear(state: &TraceWaterfallState, i: usize, clean: bool) -> f32 {
    let Some(born) = state.born[i] else {
        return 0.;
    };
    let wait = state.delay_ms[i] as f32 / 1000.;
    ease((born.elapsed().as_secs_f32() - wait) / 0.42, clean)
}

fn hide_vis(state: &TraceWaterfallState, i: usize, clean: bool) -> f32 {
    if ancestor_folded(state, i) {
        match state.hide_at[i] {
            Some(at) => 1. - ease((at.elapsed().as_secs_f32() / 0.36).min(1.), clean),
            None => 0.,
        }
    } else {
        match state.show_at[i] {
            Some(at) => ease((at.elapsed().as_secs_f32() / 0.36).min(1.), clean),
            None => 1.,
        }
    }
}

fn fold_vis(state: &TraceWaterfallState, i: usize, clean: bool) -> f32 {
    let Some(at) = state.fold_at[i] else {
        return if state.folded[i] { 1. } else { 0. };
    };
    let t = ease((at.elapsed().as_secs_f32() / 0.24).min(1.), clean);
    if state.folded[i] { t } else { 1. - t }
}

fn row_h(state: &TraceWaterfallState, i: usize, full: f32, clean: bool) -> f32 {
    (full * appear(state, i, clean) * hide_vis(state, i, clean)).max(0.)
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn inset_line(width: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color)
        .spread_radius(px(width))
        .inset()
}

fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x0000000f),
            shade(1., 1., -1., 0x0000001a),
            shade(1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![shade(0., 0., 1., 0xecececff), shade(1., 2., 0., 0x0000000a)]
    }
}

fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x00000014),
            shade(12., 28., -10., 0x0000002e),
            shade(1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![
            shade(0., 0., 1., 0xecececff),
            shade(16., 36., -12., 0x00000038),
        ]
    }
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    Skin {
        clean,
        tray: hue(0xf0f0f0ff),
        card: hue(0xffffffff),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        line: hue(if clean { 0x0000000f } else { 0xecececff }),
        grid: hue(if clean { 0x0000000b } else { 0xf1f1f1ff }),
        zero: hue(if clean { 0x0000001a } else { 0xecececff }),
        guide: hue(if clean { 0x00000014 } else { 0xe6e6e6ff }),
        hover: hue(if clean { 0x00000005 } else { 0x00000006 }),
        selected: hue(if clean { 0x0060e20d } else { 0x0190fe0d }),
        chip: hue(if clean { 0x0000000f } else { 0xf5f5f5ff }),
        wash: hue(if clean { 0x00000006 } else { 0xf7f7f7ff }),
        accent: hue(if clean { 0x0060e2c3 } else { 0x4fb0feff }),
        now: hue(if clean { 0x0060e273 } else { 0x0190fe8c }),
        brand_bg: hue(if clean { 0x008ff519 } else { 0xeaf1ffff }),
        brand_fg: hue(if clean { 0x006dcbf2 } else { 0x2456d6ff }),
        ok_bg: hue(if clean { 0x00a43319 } else { 0xe6f6edff }),
        ok_fg: hue(if clean { 0x007d2ee0 } else { 0x1e8a4fff }),
        err_bg: hue(if clean { 0xf52b0018 } else { 0xfde8e5ff }),
        err_fg: hue(if clean { 0xd72400da } else { 0xc4320aff }),
        slow_bg: hue(if clean { 0xff9c0029 } else { 0xfff1e0ff }),
        slow_fg: hue(0xb25e00ff),
        name: if clean { 232. } else { 236. },
        row: if clean { 30. } else { 32. },
        bar: if clean { 14. } else { 16. },
        axis: 30.,
    }
}

struct Tint {
    bg: Hsla,
    edge: Hsla,
    ink: Hsla,
    mark: Hsla,
}

fn tint(clean: bool, kind: u8, fail: bool) -> Tint {
    let (bg, edge, ink, mark_c) = if fail {
        if clean {
            (0xf52b0018, 0xf0443857, 0xd72400da, 0xf044389e)
        } else {
            (0xfde8e5ff, 0xff8a7aff, 0xc4320aff, 0xf04438ff)
        }
    } else if kind == LLM {
        if clean {
            (0xa651f01a, 0xa651f04d, 0x8a35d6ff, 0xa651f0b8)
        } else {
            (0xf5eefdff, 0xddc5f8ff, 0x8a35d6ff, 0xb98af0ff)
        }
    } else if kind == TOOL {
        if clean {
            (0x14b3f016, 0x14b3f047, 0x08658cff, 0x14b3f09e)
        } else {
            (0xe4f5f3ff, 0xa9ddd6ff, 0x0b8576ff, 0x4fc3b4ff)
        }
    } else if clean {
        (0x0000000c, 0x0000001a, 0x0000009c, 0x0000004d)
    } else {
        (0xeef0f3ff, 0xd3d8e0ff, 0x4b5363ff, 0x9aa3b2ff)
    };
    Tint {
        bg: hue(bg),
        edge: hue(edge),
        ink: hue(ink),
        mark: hue(mark_c),
    }
}

fn inner_w(sk: &Skin) -> f32 {
    if sk.clean { ROOT_W } else { ROOT_W - 8. }
}

fn track_w(sk: &Skin) -> f32 {
    inner_w(sk) - 10. - sk.name - 14. - 16.
}

fn lane_x(sk: &Skin) -> f32 {
    10. + sk.name + 14.
}

fn icon_box(sk: &Skin, logo: u8, box_px: f32, radius: f32, glyph: f32) -> AnyElement {
    div()
        .size(px(box_px))
        .mr(px(if box_px > 22. { 10. } else { 8. }))
        .rounded(px(radius))
        .bg(sk.card)
        .shadow(if sk.clean {
            card_shadow(true)
        } else {
            vec![shade(0., 0., 1., 0xecececff), shade(1., 2., 0., 0x0000000f)]
        })
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .child(mark::logo(logo, glyph))
        .into_any_element()
}

fn io_block(sk: &Skin, name: &str, body: &str) -> AnyElement {
    let title = if sk.clean {
        name.to_uppercase()
    } else {
        name.to_string()
    };
    let line = if sk.clean { 16. } else { 17. };
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(if sk.clean { 10. } else { 11. }))
                .line_height(px(if sk.clean { 16. } else { 14. }))
                .font_weight(if sk.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(sk.muted)
                .child(title),
        )
        .child(
            div()
                .max_h(px(line * 3.))
                .overflow_hidden()
                .whitespace_normal()
                .text_size(px(if sk.clean { 12. } else { 12.5 }))
                .line_height(px(line))
                .text_color(sk.text)
                .child(body.to_string()),
        )
        .into_any_element()
}

fn pill(sk: &Skin, text: &str, phase: Phase, header: bool, pulse: bool) -> AnyElement {
    let (fg, bg) = match phase {
        Phase::Run => (sk.brand_fg, sk.brand_bg),
        Phase::Done => (sk.ok_fg, sk.ok_bg),
        Phase::Fail => (sk.err_fg, sk.err_bg),
    };
    let (h, radius, fill, shadow) = if sk.clean {
        let h = if header { 20. } else { 18. };
        (h, if header { 5. } else { 4. }, bg, false)
    } else if header {
        (22., 999., sk.card, true)
    } else {
        (20., 999., bg, false)
    };
    let mut el = div()
        .h(px(h))
        .px(px(if sk.clean {
            if header { 7. } else { 6. }
        } else if header {
            9.
        } else {
            7.
        }))
        .ml(px(if header { 0. } else { 8. }))
        .gap(px(if sk.clean { 5. } else { 6. }))
        .rounded(px(radius))
        .flex()
        .items_center()
        .flex_none()
        .bg(fill)
        .text_size(px(if header { 12. } else { 11. }))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap();
    if shadow {
        el = el.shadow(card_shadow(false));
    }
    if pulse {
        let dot = 0.675 + 0.325 * (phase_clock(1.4) * TAU).cos();
        el = el.child(
            div()
                .size(px(6.))
                .rounded(px(3.))
                .bg(fg)
                .opacity(dot.clamp(0.2, 1.))
                .flex_none(),
        );
    }
    el.child(text.to_string()).into_any_element()
}

fn axis_label(sk: &Skin) -> AnyElement {
    div()
        .h(px(sk.axis))
        .pl(px(16.))
        .flex()
        .items_center()
        .border_b(px(if sk.clean { 0.5 } else { 1. }))
        .border_color(sk.line)
        .text_size(px(if sk.clean { 10. } else { 11. }))
        .line_height(px(if sk.clean { 16. } else { 14. }))
        .font_weight(if sk.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .text_color(sk.muted)
        .child(if sk.clean { "SPAN" } else { "Span" })
        .into_any_element()
}

#[path = "trace_waterfall_view.rs"]
mod view;

pub(super) fn trace_waterfall_view(
    state: &TraceWaterfallState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    view::trace_waterfall_view(state, look, cx)
}
