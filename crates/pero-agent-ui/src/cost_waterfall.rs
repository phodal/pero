//! Cost Waterfall — the report run as a nested waterfall.
//!
//! Gallery ticks are 50ms. The picture loops every 17.5s. Numbers freeze at
//! 11.1s while the clock keeps going. Researcher folds at 5.4s. From 11.75s
//! to 13.9s the report row is open, and from 14.35s to 16.7s the bars measure
//! tokens. A click sets `auto` off: the run keeps playing, and the script
//! stops moving the switch, the folds and the open row.

use std::cell::Cell;
use std::time::Instant;

const N: usize = 12;
const LOOP_MS: u32 = 17_500;
const RUN_MS: u32 = 11_100;
const FOLD_MS: u32 = 5_400;
const OPEN_LO: u32 = 11_700;
const OPEN_HI: u32 = 13_900;
const TOKEN_LO: u32 = 14_300;
const TOKEN_HI: u32 = 16_700;
pub(crate) const TIME_SCALE: f64 = 2.5;
pub(crate) const WIDTH: f32 = 920.;
pub(crate) const NAME: f32 = 228.;
pub(crate) const PAD_X: f32 = 10.;
pub(crate) const END_X: f32 = 16.;
pub(crate) const COL_GAP: f32 = 12.;
pub(crate) const IN_W: f32 = 44.;
pub(crate) const OUT_W: f32 = 44.;
pub(crate) const COST_W: f32 = 52.;
pub(crate) const TIME_W: f32 = 50.;
pub(crate) const ROW: f32 = 32.;
pub(crate) const HEAD: f32 = 30.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Agent,
    Llm,
    Tool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Claude,
    Gemini,
    Search,
    Globe,
    Notion,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Copy)]
pub(crate) struct Step {
    pub(crate) id: &'static str,
    pub(crate) parent: Option<&'static str>,
    pub(crate) name: &'static str,
    pub(crate) kind: Kind,
    pub(crate) model: &'static str,
    pub(crate) detail: &'static str,
    pub(crate) at: u32,
    pub(crate) end: u32,
    tin: Option<f64>,
    tout: Option<f64>,
    price: Option<f64>,
    pub(crate) fails: bool,
    pub(crate) mark: Mark,
    pub(crate) input: &'static str,
    pub(crate) output: &'static str,
    pub(crate) error: &'static str,
}

pub(crate) const STEPS: [Step; N] = [
    Step { id: "plan", parent: None, name: "Plan the report", kind: Kind::Llm, model: "Opus 5.5", detail: "", at: 200, end: 1_400, tin: Some(4120.), tout: Some(960.), price: None, fails: false, mark: Mark::Claude, input: "Write a report on what LLM APIs cost in 2026 – compare the five big providers, with batch and cache discounts.", output: "1. Research prices and discounts\n2. Write the report\n3. Review facts and links\n4. Save to Notion", error: "" },
    Step { id: "research", parent: None, name: "Researcher", kind: Kind::Agent, model: "Gemini 3.8 Flash", detail: "", at: 1_500, end: 4_900, tin: None, tout: None, price: None, fails: false, mark: Mark::Gemini, input: "Find current API prices and discounts for the five big providers", output: "Prices for 14 models, batch and cache discounts – sources attached", error: "" },
    Step { id: "s1", parent: Some("research"), name: "web_search", kind: Kind::Tool, model: "", detail: "API prices 2026", at: 1_500, end: 2_000, tin: None, tout: None, price: Some(0.01), fails: false, mark: Mark::Search, input: "{ \"query\": \"LLM API pricing per million tokens 2026\" }", output: "10 results – 5 official pricing pages", error: "" },
    Step { id: "s2", parent: Some("research"), name: "web_search", kind: Kind::Tool, model: "", detail: "cache discounts", at: 2_050, end: 2_500, tin: None, tout: None, price: Some(0.01), fails: false, mark: Mark::Search, input: "{ \"query\": \"prompt caching batch API discount\" }", output: "8 results – 4 provider docs", error: "" },
    Step { id: "read", parent: Some("research"), name: "fetch_pages", kind: Kind::Tool, model: "", detail: "9 pages", at: 2_550, end: 3_400, tin: None, tout: None, price: None, fails: false, mark: Mark::Globe, input: "{ \"urls\": 9, \"max_chars\": 20000 }", output: "9 pages read – 61,400 characters", error: "" },
    Step { id: "sum", parent: Some("research"), name: "Summarize sources", kind: Kind::Llm, model: "Gemini 3.8 Flash", detail: "", at: 3_450, end: 4_900, tin: Some(38400.), tout: Some(1250.), price: None, fails: false, mark: Mark::Gemini, input: "Nine pricing pages and docs. Pull out price per million input and output tokens, batch and cache discounts.", output: "14 models in a table – batch saves 50% everywhere, cache reads cost 10% of input", error: "" },
    Step { id: "write", parent: None, name: "Write the report", kind: Kind::Llm, model: "Opus 5.5", detail: "", at: 5_000, end: 8_000, tin: Some(21800.), tout: Some(5600.), price: None, fails: false, mark: Mark::Claude, input: "Write a 1,500-word report from this research table. Lead with what a typical agent run costs, then compare providers.", output: "“A typical agent run of 120k tokens costs between $0.04 and $0.90 – the model you pick matters ten times more than the provider…”", error: "" },
    Step { id: "review", parent: None, name: "Reviewer", kind: Kind::Agent, model: "Haiku 5.5", detail: "", at: 8_100, end: 9_400, tin: None, tout: None, price: None, fails: false, mark: Mark::Claude, input: "Check every number and link in the report", output: "2 dead links – numbers match the sources", error: "" },
    Step { id: "facts", parent: Some("review"), name: "Check facts", kind: Kind::Llm, model: "Haiku 5.5", detail: "", at: 8_100, end: 8_900, tin: Some(26000.), tout: Some(700.), price: None, fails: false, mark: Mark::Claude, input: "Compare every price in the report against the research table.", output: "All 28 numbers match the sources.", error: "" },
    Step { id: "links", parent: Some("review"), name: "check_links", kind: Kind::Tool, model: "", detail: "31 links", at: 8_950, end: 9_400, tin: None, tout: None, price: None, fails: true, mark: Mark::Globe, input: "{ \"links\": 31, \"timeout_ms\": 5000 }", output: "", error: "2 of 31 links return 404 – the Gemini and Mistral pricing pages moved" },
    Step { id: "fix", parent: None, name: "Apply review", kind: Kind::Llm, model: "Sonnet 5.5", detail: "", at: 9_500, end: 10_600, tin: Some(24500.), tout: Some(1900.), price: None, fails: false, mark: Mark::Claude, input: "Replace the two dead links with the new pricing pages and keep everything else.", output: "2 links replaced – report ready", error: "" },
    Step { id: "save", parent: None, name: "Save report", kind: Kind::Tool, model: "", detail: "Notion", at: 10_650, end: 11_000, tin: None, tout: None, price: None, fails: false, mark: Mark::Notion, input: "{ \"page\": \"Research / LLM pricing 2026\" }", output: "Page created – 1,540 words", error: "" },
];

pub(crate) struct Bar {
    pub(crate) index: usize,
    pub(crate) depth: u8,
    pub(crate) start: f64,
    pub(crate) size: f64,
    pub(crate) split: f64,
    pub(crate) credit: bool,
}

pub(crate) struct Dear {
    pub(crate) index: usize,
    pub(crate) cost: f64,
    pub(crate) flag: bool,
}

pub(crate) struct Snap {
    pub(crate) index: usize,
    pub(crate) start: f64,
    pub(crate) size: f64,
    pub(crate) split: f64,
    pub(crate) range: f64,
}

struct Ctrl {
    tokens: bool,
    research: bool,
    review: bool,
    open: Option<&'static str>,
}

pub(super) struct CostWaterfallState {
    pub(super) auto: bool,
    ms: u32,
    tokens: bool,
    research_folded: bool,
    review_folded: bool,
    open: Option<&'static str>,
    open_at: Option<Instant>,
    closing: Option<&'static str>,
    close_at: Option<Instant>,
    wave: u8,
    synced: u8,
    born: [Option<Instant>; N],
    delay_ms: [u16; N],
    research_from: f32,
    research_to: f32,
    research_at: Option<Instant>,
    review_from: f32,
    review_to: f32,
    review_at: Option<Instant>,
    research_shown: Cell<f32>,
    review_shown: Cell<f32>,
    thumb_from: f32,
    thumb_to: f32,
    thumb_at: Option<Instant>,
    thumb_shown: Cell<f32>,
    range_from: f64,
    range_to: f64,
    range_at: Option<Instant>,
    range_ready: bool,
    switch_at: Option<Instant>,
    snap: Vec<Snap>,
    tick_at: Instant,
    flag_id: Option<&'static str>,
    flag_at: Instant,
    hot: Option<&'static str>,
    phase_was: [u8; N],
    phase_prev: [u8; N],
    phase_at: [Option<Instant>; N],
}

impl CostWaterfallState {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        Self {
            auto: true, ms: 0, tokens: false, research_folded: false, review_folded: false, open: None,
            open_at: None, closing: None, close_at: None, wave: 0, synced: 255, born: [None; N], delay_ms: [0; N],
            research_from: 0., research_to: 0., research_at: None, review_from: 0., review_to: 0., review_at: None,
            research_shown: Cell::new(0.), review_shown: Cell::new(0.), thumb_from: 0., thumb_to: 0., thumb_at: None,
            thumb_shown: Cell::new(0.), range_from: 0.1, range_to: 0.1, range_at: None, range_ready: false,
            switch_at: None, snap: Vec::new(), tick_at: now, flag_id: None, flag_at: now, hot: None,
            phase_was: [0; N], phase_prev: [0; N], phase_at: [None; N],
        }
    }

    pub(super) fn tick(&mut self) {
        self.ms = self.ms.saturating_add(50);
        if self.ms >= LOOP_MS {
            self.ms = 0;
            self.rewind();
        }
        if self.auto {
            self.follow();
        }
        self.sync();
    }

    fn rewind(&mut self) {
        self.wave = self.wave.wrapping_add(1);
        self.born = [None; N];
        self.delay_ms = [0; N];
        self.phase_was = [0; N];
        self.phase_prev = [0; N];
        self.phase_at = [None; N];
        self.closing = None;
        self.close_at = None;
        self.flag_id = None;
        self.snap.clear();
        self.switch_at = None;
    }

    fn follow(&mut self) {
        let next = script(self.ms);
        let t = self.picture();
        if next.tokens != self.tokens {
            self.capture(t);
            self.tokens = next.tokens;
            self.aim_thumb();
            self.jump_range(t);
        }
        if next.research != self.research_folded {
            self.aim_fold(true, next.research);
        }
        if next.review != self.review_folded {
            self.aim_fold(false, next.review);
        }
        if next.open != self.open {
            self.aim_open(next.open);
        }
    }

    fn sync(&mut self) {
        let t = self.picture();
        self.note_born(t);
        self.note_phases(t);
        self.note_flag(t);
        self.glide_range(t);
        if self.close_at.is_some_and(|at| at.elapsed().as_secs_f32() >= 0.24) {
            self.closing = None;
            self.close_at = None;
        }
    }

    fn note_born(&mut self, t: u32) {
        let fresh = self.synced != self.wave;
        if fresh {
            self.synced = self.wave;
        }
        let mut batch = 0u16;
        for i in 0..N {
            if t >= STEPS[i].at && self.born[i].is_none() {
                let base: u16 = if fresh && self.wave == 0 { 60 } else { 0 };
                self.delay_ms[i] = (base + batch * 36).min(400);
                batch += 1;
                let now = Instant::now();
                self.born[i] = Some(now);
                if self.open == Some(STEPS[i].id) {
                    self.open_at = Some(now);
                }
            }
        }
    }

    fn note_phases(&mut self, t: u32) {
        for i in 0..N {
            if t < STEPS[i].at {
                continue;
            }
            let code = if t < STEPS[i].end { 1 } else if STEPS[i].fails { 3 } else { 2 };
            if self.phase_was[i] != code {
                if self.phase_was[i] != 0 {
                    self.phase_prev[i] = self.phase_was[i];
                    self.phase_at[i] = Some(Instant::now());
                }
                self.phase_was[i] = code;
            }
        }
    }

    fn note_flag(&mut self, t: u32) {
        let id = dearest(t).filter(|dear| dear.flag).map(|dear| STEPS[dear.index].id);
        if id != self.flag_id {
            self.flag_id = id;
            self.flag_at = Instant::now();
        }
    }

    fn capture(&mut self, t: u32) {
        let (bars, _) = layout(t, self.tokens);
        let range = self.range_now().max(1e-9);
        self.snap = bars.into_iter().map(|bar| Snap {
            index: bar.index, start: bar.start, size: bar.size, split: bar.split, range,
        }).collect();
        self.switch_at = Some(Instant::now());
    }

    fn aim_thumb(&mut self) {
        self.thumb_from = self.thumb_shown.get();
        self.thumb_to = if self.tokens { 1. } else { 0. };
        self.thumb_at = Some(Instant::now());
    }

    fn aim_fold(&mut self, research: bool, folded: bool) {
        let to = if folded { 1. } else { 0. };
        if research {
            if self.research_folded == folded { return; }
            self.research_from = self.research_shown.get();
            self.research_to = to;
            self.research_at = Some(Instant::now());
            self.research_folded = folded;
        } else if self.review_folded != folded {
            self.review_from = self.review_shown.get();
            self.review_to = to;
            self.review_at = Some(Instant::now());
            self.review_folded = folded;
        }
    }

    fn aim_open(&mut self, next: Option<&'static str>) {
        if self.open == next { return; }
        if let Some(prev) = self.open {
            self.closing = Some(prev);
            self.close_at = Some(Instant::now());
        }
        self.open = next;
        if next.is_some() {
            self.open_at = Some(Instant::now());
        }
    }

    fn jump_range(&mut self, t: u32) {
        let target = target_range(t, self.tokens);
        if self.range_ready && (target - self.range_to).abs() > 1e-4 {
            self.tick_at = Instant::now();
        }
        self.range_from = target;
        self.range_to = target;
        self.range_at = None;
        self.range_ready = true;
    }

    fn glide_range(&mut self, t: u32) {
        let target = target_range(t, self.tokens);
        if !self.range_ready {
            self.range_from = target;
            self.range_to = target;
            self.range_at = None;
            self.range_ready = true;
            return;
        }
        if (target - self.range_to).abs() <= 1e-4 {
            return;
        }
        self.range_from = self.range_now();
        self.range_to = target;
        self.range_at = Some(Instant::now());
        self.tick_at = Instant::now();
    }

    fn picture(&self) -> u32 { self.ms.min(RUN_MS) }

    pub(crate) fn picture_ms(&self) -> u32 { self.picture() }
    pub(crate) fn clock_ms(&self) -> u32 { self.ms }
    pub(crate) fn tokens(&self) -> bool { self.tokens }
    pub(crate) fn research_folded(&self) -> bool { self.research_folded }
    pub(crate) fn review_folded(&self) -> bool { self.review_folded }
    pub(crate) fn open_id(&self) -> Option<&'static str> { self.open }
    pub(crate) fn closing_id(&self) -> Option<&'static str> { self.closing }
    pub(crate) fn hot_id(&self) -> Option<&'static str> { self.hot }
    pub(crate) fn open_at(&self) -> Option<Instant> { self.open_at }
    pub(crate) fn close_at(&self) -> Option<Instant> { self.close_at }
    pub(crate) fn flag_at(&self) -> Instant { self.flag_at }
    pub(crate) fn switch_at(&self) -> Option<Instant> { self.switch_at }
    pub(crate) fn snaps(&self) -> &[Snap] { &self.snap }
    pub(crate) fn tick_at(&self) -> Instant { self.tick_at }
    pub(crate) fn born(&self, i: usize) -> Option<Instant> { self.born[i] }
    pub(crate) fn delay_of(&self, i: usize) -> u16 { self.delay_ms[i] }
    pub(crate) fn phase_prev(&self, i: usize) -> u8 { self.phase_prev[i] }
    pub(crate) fn phase_at(&self, i: usize) -> Option<Instant> { self.phase_at[i] }
    pub(crate) fn range_to(&self) -> f64 { self.range_to }
    pub(crate) fn range_now(&self) -> f64 {
        let Some(at) = self.range_at else { return self.range_to };
        let u = (at.elapsed().as_secs_f32() / 0.72).min(1.);
        if u >= 1. { return self.range_to; }
        self.range_from + (self.range_to - self.range_from) * f64::from(ease_cubic(u))
    }
    pub(crate) fn fold_ends(&self, research: bool) -> (f32, f32, Option<Instant>) {
        if research { (self.research_from, self.research_to, self.research_at) }
        else { (self.review_from, self.review_to, self.review_at) }
    }
    pub(crate) fn thumb_ends(&self) -> (f32, f32, Option<Instant>) {
        (self.thumb_from, self.thumb_to, self.thumb_at)
    }
    pub(crate) fn remember(&self, research: f32, review: f32, thumb: f32) {
        self.research_shown.set(research);
        self.review_shown.set(review);
        self.thumb_shown.set(thumb);
    }
    pub(crate) fn pick_mode(&mut self, tokens: bool) {
        if self.tokens == tokens { return; }
        self.auto = false;
        let t = self.picture();
        self.capture(t);
        self.tokens = tokens;
        self.aim_thumb();
        self.jump_range(t);
    }
    pub(crate) fn toggle_open(&mut self, id: &'static str) {
        self.auto = false;
        let next = if self.open == Some(id) { None } else { Some(id) };
        self.aim_open(next);
    }
    pub(crate) fn toggle_fold(&mut self, id: &'static str) {
        self.auto = false;
        if id == "research" { self.aim_fold(true, !self.research_folded); }
        if id == "review" { self.aim_fold(false, !self.review_folded); }
    }
    pub(crate) fn reveal(&mut self, id: &'static str) {
        self.auto = false;
        let mut cursor = Some(id);
        while let Some(current) = cursor {
            cursor = STEPS.iter().find(|step| step.id == current).and_then(|step| step.parent);
            if cursor == Some("research") { self.aim_fold(true, false); }
            if cursor == Some("review") { self.aim_fold(false, false); }
        }
        self.aim_open(Some(id));
    }
    pub(crate) fn hover(&mut self, id: &'static str, on: bool) {
        if on { self.hot = Some(id); } else if self.hot == Some(id) { self.hot = None; }
    }
}

fn script(ms: u32) -> Ctrl {
    Ctrl {
        tokens: ms > TOKEN_LO && ms < TOKEN_HI,
        research: ms >= FOLD_MS,
        review: false,
        open: if ms > OPEN_LO && ms < OPEN_HI { Some("write") } else { None },
    }
}

fn target_range(t: u32, tokens: bool) -> f64 {
    let (_, peak) = layout(t, tokens);
    axis_max(peak, tokens)
}

pub(crate) fn curve(t: f32, clean: bool) -> f32 {
    let t = t.clamp(0., 1.);
    if clean { bez(t, 0.32, 0.72, 0.24, 1.) } else { bez(t, 0.22, 1., 0.36, 1.) }
}

pub(crate) fn ease_std(t: f32) -> f32 { bez(t.clamp(0., 1.), 0.25, 0.1, 0.25, 1.) }
pub(crate) fn ease_io(t: f32) -> f32 { bez(t.clamp(0., 1.), 0.42, 0., 0.58, 1.) }

fn ease_cubic(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t < 0.5 { 4. * t * t * t } else { 1. - (-2. * t + 2.).powi(3) / 2. }
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let mut u = t;
    for _ in 0..6 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 { break; }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}

pub(crate) fn money(value: f64) -> String {
    if value < -1e-9 { return format!("\u{2212}{}", money(-value)); }
    if value.abs() < 1e-9 { return "$0".into(); }
    if value < 0.001 { return "<$0.001".into(); }
    if value < 0.01 { return format!("${}", fixed(value, 3)); }
    if value < 10. { return format!("${}", fixed(value, 2)); }
    let digits = (value.round() as i64).abs().to_string();
    let mut grouped = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { grouped.push(','); }
        grouped.push(ch);
    }
    format!("${}", grouped.chars().rev().collect::<String>())
}

pub(crate) fn token_text(value: f64) -> String {
    if value < 1000. { return format!("{}", value.round() as i64); }
    if value < 100_000. { return format!("{}k", fixed(value / 1000., 1)); }
    if value < 999_500. { return format!("{}k", (value / 1000.).round() as i64); }
    format!("{}M", fixed(value / 1_000_000., 1))
}

pub(crate) fn time_text(ms: f64) -> String {
    if ms < 1000. { return format!("{}ms", ms.max(0.).round() as i64); }
    if ms < 10_000. { return format!("{}s", fixed(ms / 1000., 1)); }
    let secs = (ms / 1000.).round() as i64;
    if secs < 60 { return format!("{secs}s"); }
    format!("{}m {:02}s", secs / 60, secs % 60)
}

pub(crate) fn duration_of(step: &Step, t: u32) -> f64 {
    (f64::from(t.min(step.end).saturating_sub(step.at)) * TIME_SCALE).round()
}

fn fixed(value: f64, digits: u32) -> String {
    let raw = format!("{:.20}", value.abs());
    let (ip, frac) = raw.split_once('.').unwrap_or((raw.as_str(), ""));
    let mut buf: Vec<u8> = ip.bytes().collect();
    if digits > 0 {
        buf.push(b'.');
        buf.extend(frac.bytes().chain(std::iter::repeat(b'0')).take(digits as usize));
    }
    if frac.bytes().nth(digits as usize).unwrap_or(b'0') >= b'5' {
        let mut i = buf.len();
        loop {
            if i == 0 { buf.insert(0, b'1'); break; }
            i -= 1;
            if buf[i] == b'.' { continue; }
            if buf[i] < b'9' { buf[i] += 1; break; }
            buf[i] = b'0';
        }
    }
    let text = String::from_utf8(buf).unwrap();
    if value < 0.0 { format!("-{text}") } else { text }
}

fn rate(model: &str) -> (f64, f64) {
    match model {
        "Opus 5.5" => (5., 25.),
        "Sonnet 5.5" => (3., 15.),
        "Haiku 5.5" => (1., 5.),
        "GPT-6 Sol" => (2.5, 15.),
        "Gemini 3.8 Flash" => (0.3, 2.5),
        _ => (0., 0.),
    }
}

pub(crate) fn child_indexes(id: &str) -> &'static [usize] {
    match id {
        "research" => &[2, 3, 4, 5],
        "review" => &[8, 9],
        _ => &[],
    }
}

fn progress(step: &Step, t: u32) -> f64 {
    if t >= step.end || step.end <= step.at { 1. }
    else { f64::from(t.saturating_sub(step.at)) / f64::from(step.end - step.at) }
}

fn own_tokens(i: usize, t: u32) -> (f64, f64) {
    let step = &STEPS[i];
    if t < step.at { return (0., 0.); }
    let inn = step.tin.unwrap_or(0.).max(0.);
    let out = step.tout.map(|tout| (tout * progress(step, t)).round().max(0.)).unwrap_or(0.);
    (inn, out)
}

fn own_cost(i: usize, t: u32) -> Option<f64> {
    let step = &STEPS[i];
    if t < step.at { return None; }
    if step.kind == Kind::Llm {
        let (inn, out_rate) = rate(step.model);
        let tout = step.tout.map(|tout| (tout * progress(step, t)).round()).unwrap_or(0.);
        return Some((step.tin.unwrap_or(0.) * inn + tout * out_rate) / 1_000_000.);
    }
    step.price.filter(|_| t >= step.end)
}

pub(crate) fn rolled_tokens(i: usize, t: u32) -> (f64, f64) {
    let (mut inn, mut out) = own_tokens(i, t);
    for child in child_indexes(STEPS[i].id) {
        if t >= STEPS[*child].at {
            let (a, b) = rolled_tokens(*child, t);
            inn += a;
            out += b;
        }
    }
    (inn, out)
}

pub(crate) fn rolled_cost(i: usize, t: u32) -> f64 {
    let mut sum = own_cost(i, t).unwrap_or(0.);
    for child in child_indexes(STEPS[i].id) {
        if t >= STEPS[*child].at { sum += rolled_cost(*child, t); }
    }
    sum
}

pub(crate) fn has_cost(i: usize, t: u32) -> bool {
    if own_cost(i, t).is_some() { return true; }
    child_indexes(STEPS[i].id).iter().any(|child| t >= STEPS[*child].at && has_cost(*child, t))
}

pub(crate) fn phase_of(i: usize, t: u32) -> Phase {
    let step = &STEPS[i];
    if t < step.end { Phase::Running } else if step.fails { Phase::Failed } else { Phase::Done }
}

pub(crate) fn busy(i: usize, t: u32) -> bool {
    if t < STEPS[i].at { return false; }
    if phase_of(i, t) == Phase::Running { return true; }
    child_indexes(STEPS[i].id).iter().any(|child| busy(*child, t))
}

pub(crate) fn descendants(id: &str, t: u32) -> usize {
    let mut count = 0;
    for child in child_indexes(id) {
        if t >= STEPS[*child].at { count += 1 + descendants(STEPS[*child].id, t); }
    }
    count
}

fn measure(i: usize, t: u32, tokens: bool) -> f64 {
    if tokens {
        let (inn, out) = own_tokens(i, t);
        inn.max(0.) + out.max(0.)
    } else {
        own_cost(i, t).unwrap_or(0.)
    }
}

fn walk(i: usize, depth: u8, t: u32, tokens: bool, z: &mut f64, peak: &mut f64, out: &mut Vec<Bar>) {
    if t < STEPS[i].at { return; }
    let start = *z;
    *z += measure(i, t, tokens);
    *peak = peak.max(*z);
    let mut nested = Vec::new();
    for child in child_indexes(STEPS[i].id) {
        walk(*child, depth + 1, t, tokens, z, peak, &mut nested);
    }
    let (inn, out_tok) = rolled_tokens(i, t);
    let end = *z;
    out.push(Bar {
        index: i, depth, start: start.min(end).max(0.), size: (end - start).abs(),
        split: if tokens && inn + out_tok > 0. { out_tok / (inn + out_tok) } else { 0. },
        credit: end < start,
    });
    out.extend(nested);
}

pub(crate) fn layout(t: u32, tokens: bool) -> (Vec<Bar>, f64) {
    let mut bars = Vec::new();
    let mut z = 0.;
    let mut peak = 0.;
    for (i, step) in STEPS.iter().enumerate() {
        if step.parent.is_none() { walk(i, 0, t, tokens, &mut z, &mut peak, &mut bars); }
    }
    (bars, peak)
}

pub(crate) fn dearest(t: u32) -> Option<Dear> {
    let mut best: Option<(usize, f64)> = None;
    let mut count = 0usize;
    for (i, step) in STEPS.iter().enumerate() {
        if t < step.at || step.kind == Kind::Agent { continue; }
        if let Some(cost) = own_cost(i, t) {
            if cost > 0. {
                count += 1;
                if best.as_ref().is_none_or(|(_, so_far)| cost > *so_far) { best = Some((i, cost)); }
            }
        }
    }
    best.map(|(index, cost)| Dear { index, cost, flag: count > 1 })
}

pub(crate) fn totals(t: u32) -> (f64, f64, f64) {
    let mut cost = 0.;
    let mut inn = 0.;
    let mut out = 0.;
    for (i, step) in STEPS.iter().enumerate() {
        if step.parent.is_none() && t >= step.at {
            cost += rolled_cost(i, t);
            let (a, b) = rolled_tokens(i, t);
            inn += a;
            out += b;
        }
    }
    (cost, inn, out)
}

fn nice_ceil(value: f64) -> f64 {
    if value <= 0. { return 1.; }
    let base = 10f64.powf(value.log10().floor());
    for mark in [1., 1.2, 1.5, 2., 2.5, 3., 4., 5., 6., 8., 10.] {
        if mark * base >= value - 1e-12 { return mark * base; }
    }
    10. * base
}

fn nice_step(span: f64, count: f64) -> f64 {
    let rough = (span / count).max(1e-9);
    let base = 10f64.powf(rough.log10().floor());
    for mark in [1., 2., 5., 10.] {
        if mark * base >= rough - 1e-12 { return mark * base; }
    }
    10. * base
}

pub(crate) fn axis_max(peak: f64, tokens: bool) -> f64 {
    let floor = if tokens { 10_000.0_f64 } else { 0.1 };
    nice_ceil(floor.max(peak * 1.08))
}

pub(crate) fn tick_values(span: f64, track: f32) -> Vec<f64> {
    let count = (f64::from(track) / 90.).round().clamp(2., 6.);
    let step = nice_step(span, count);
    let mut values = Vec::new();
    let mut cursor = 0.;
    while cursor < span - step * 0.01 && values.len() < 12 {
        values.push(cursor);
        cursor += step;
    }
    if values.is_empty() { values.push(0.); }
    values
}

pub(crate) fn track_width(clean: bool) -> f32 {
    let left = PAD_X + NAME + COL_GAP;
    let right = END_X + COL_GAP + IN_W + COL_GAP + OUT_W + COL_GAP + COST_W + COL_GAP + TIME_W;
    (if clean { WIDTH } else { WIDTH - 8. }) - left - right
}

pub(crate) fn run_phase(clock: u32, t: u32) -> Phase {
    if clock < RUN_MS { return Phase::Running; }
    let mut last = None;
    let mut any_fail = false;
    let mut any_run = false;
    for (i, step) in STEPS.iter().enumerate() {
        if t < step.at { continue; }
        if phase_of(i, t) == Phase::Failed { any_fail = true; }
        if busy(i, t) { any_run = true; }
        if step.parent.is_none() { last = Some(i); }
    }
    if any_run { Phase::Running }
    else if any_fail && last.is_some_and(|i| phase_of(i, t) == Phase::Failed) { Phase::Failed }
    else { Phase::Done }
}

pub(super) use super::cost_waterfall_view::cost_waterfall_view;
