//! Parallel Attempts — three ways to fix the flaky checkout test. The highest score wins.
//!
//! The gallery calls `tick` every 50ms. The web demo samples real time every 100ms
//! and resets once the clock passes 15s, so each tick adds 50ms and the loop
//! wraps after 15.000s. A click sets `auto` off. Bar width, row wash, quiet
//! rows, and the Use control keep easing after that, the way the CSS transitions do.

use std::cell::Cell;
use std::time::Instant;

use gpui_kit::*;

const SPAN_MS: u32 = 15_000;
const STEP_MS: u32 = 50;
const SCALE: f32 = 17.;
const STOP: f32 = 0.62;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Logo {
    Claude,
    OpenAi,
    Gemini,
}

#[derive(Clone, Copy)]
pub(crate) struct Attempt {
    pub(crate) name: &'static str,
    pub(crate) logo: Logo,
    pub(crate) approach: &'static str,
    ends: u32,
    fails: bool,
    score: u32,
    steps: [(u32, &'static str); 3],
    note: &'static str,
    cost: f32,
}

pub(crate) const ATTEMPTS: [Attempt; 3] = [
    Attempt {
        name: "Opus 5.5",
        logo: Logo::Claude,
        approach: "Add a retry with backoff",
        ends: 9_200,
        fails: false,
        score: 78,
        steps: [
            (0, "Reading checkout.spec.ts"),
            (2_000, "Writing the retry"),
            (4_400, "Running tests"),
        ],
        note: "20/20 runs green · adds 1.4s per test",
        cost: 0.31,
    },
    Attempt {
        name: "GPT-6 Sol",
        logo: Logo::OpenAi,
        approach: "Mock the payment API",
        ends: 7_400,
        fails: false,
        score: 94,
        steps: [(0, "Reading payment.ts"), (1_600, "Writing the mock"), (3_600, "Running tests")],
        note: "20/20 runs green · suite 30% faster",
        cost: 0.27,
    },
    Attempt {
        name: "Gemini 3.8 Pro",
        logo: Logo::Gemini,
        approach: "Wait for the network to settle",
        ends: 6_100,
        fails: true,
        score: 0,
        steps: [
            (0, "Reading checkout.spec.ts"),
            (1_800, "Adding the waits"),
            (3_400, "Running tests"),
        ],
        note: "Still flaky – 3 of 20 runs failed",
        cost: 0.18,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Run,
    Done,
    Fail,
    Best,
}

pub(crate) struct Shot {
    pub(crate) phase: Phase,
    pub(crate) shown: f32,
    pub(crate) percent: u32,
    pub(crate) line: String,
    pub(crate) cost: f32,
    pub(crate) took: Option<String>,
    pub(crate) score: Option<u32>,
    pub(crate) best: bool,
}

impl Shot {
    fn tone(&self) -> Tone {
        if self.best {
            Tone::Best
        } else {
            match self.phase {
                Phase::Running => Tone::Run,
                Phase::Done => Tone::Done,
                Phase::Failed => Tone::Fail,
            }
        }
    }
}

pub(crate) struct Board {
    pub(crate) rows: [Shot; 3],
    pub(crate) done: usize,
    pub(crate) cost: f32,
    pub(crate) settled: bool,
    pub(crate) best: Option<usize>,
}

fn step_ms(ms: u32, auto: bool) -> u32 {
    if !auto {
        return ms;
    }
    let next = ms.saturating_add(STEP_MS);
    if next > SPAN_MS { 0 } else { next }
}

pub(crate) fn board(ms: u32) -> Board {
    let mut rows = ATTEMPTS.map(|attempt| shot(&attempt, ms));
    let settled = rows.iter().all(|row| row.phase != Phase::Running);
    let best = if settled { best_of(&rows) } else { None };
    if let Some(index) = best {
        rows[index].best = true;
    }
    let done = rows.iter().filter(|row| row.phase != Phase::Running).count();
    let cost = rows.iter().map(|row| row.cost).sum();
    Board { rows, done, cost, settled, best }
}

fn best_of(rows: &[Shot; 3]) -> Option<usize> {
    let mut best = None;
    let mut score = 0u32;
    for (index, row) in rows.iter().enumerate() {
        let Some(value) = row.score else { continue };
        if best.is_none() || value > score {
            best = Some(index);
            score = value;
        }
    }
    best
}

fn shot(attempt: &Attempt, ms: u32) -> Shot {
    let running = ms < attempt.ends;
    let phase = if running {
        Phase::Running
    } else if attempt.fails {
        Phase::Failed
    } else {
        Phase::Done
    };
    let progress = if running {
        let denom = if attempt.fails { attempt.ends as f32 / STOP } else { attempt.ends as f32 };
        ms as f32 / denom
    } else if attempt.fails {
        STOP
    } else {
        1.
    };
    let shown = if phase == Phase::Done { 1. } else { progress.clamp(0.03, 1.) };
    let line = if running { step_line(attempt, ms) } else { attempt.note.to_string() };
    let cost = if running { attempt.cost * (ms as f32 / attempt.ends as f32) } else { attempt.cost };
    let took = if running { None } else { Some(duration(attempt.ends as f32 * SCALE)) };
    Shot {
        phase,
        shown,
        percent: (shown * 100.).round() as u32,
        line,
        cost,
        took,
        score: if phase == Phase::Done { Some(attempt.score) } else { None },
        best: false,
    }
}

fn step_line(attempt: &Attempt, ms: u32) -> String {
    let mut label = attempt.steps[0].1;
    for (at, name) in attempt.steps {
        if ms >= at {
            label = name;
        }
    }
    if label != "Running tests" {
        return label.to_string();
    }
    let start = attempt.steps[2].0;
    let span = (attempt.ends - start) as f32;
    let n = (((ms - start) as f32 / span) * 20.).floor() as i32 + 1;
    format!("Running tests {}/20", n.clamp(1, 20))
}

pub(crate) fn money(value: f32) -> String {
    if value < 0. {
        return format!("-{}", money(-value));
    }
    if value == 0. {
        return "$0".into();
    }
    if value < 0.001 {
        return "<$0.001".into();
    }
    if value < 0.01 {
        return format!("${value:.3}");
    }
    if value < 100. {
        return format!("${value:.2}");
    }
    format!("${}", value.round() as i64)
}

fn duration(ms: f32) -> String {
    if ms < 1_000. {
        return format!("{}ms", ms.max(0.).round() as i64);
    }
    if ms < 10_000. {
        return format!("{:.1}s", ms / 1_000.);
    }
    let secs = (ms / 1_000.).round() as i64;
    if secs < 60 {
        return format!("{secs}s");
    }
    let mins = secs / 60;
    if mins < 60 {
        return format!("{mins}m {:02}s", secs % 60);
    }
    let hours = mins / 60;
    if hours < 24 {
        return format!("{hours}h {:02}m", mins % 60);
    }
    format!("{}d {}h", hours / 24, hours % 24)
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn mix(from: u32, to: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let channel = |shift: u32| {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;
        ((a + (b - a) * t).round() as u32) << shift
    };
    channel(24) | channel(16) | channel(8) | channel(0)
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

pub(crate) fn ease_default(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(crate) fn ease_clean(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(crate) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

pub(crate) fn ease_in_out(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

pub(crate) fn elapsed(at: Instant, now: Instant) -> f32 {
    now.saturating_duration_since(at).as_secs_f32() * 1_000.
}

#[derive(Clone, Copy)]
pub(crate) struct Motion {
    from: f32,
    to: f32,
    at: Instant,
}

impl Motion {
    fn at(value: f32, now: Instant) -> Self {
        Self { from: value, to: value, at: now }
    }

    pub(crate) fn shown(&self, now: Instant, ms: f32, ease: fn(f32) -> f32) -> f32 {
        let t = ease((elapsed(self.at, now) / ms).clamp(0., 1.));
        self.from + (self.to - self.from) * t
    }

    fn go(&mut self, now: Instant, next: f32, ms: f32, ease: fn(f32) -> f32) {
        if (next - self.to).abs() < 1e-4 {
            return;
        }
        self.from = self.shown(now, ms, ease);
        self.to = next;
        self.at = now;
    }

    fn snap(&mut self, value: f32, now: Instant) {
        *self = Self::at(value, now);
    }
}

pub(crate) struct RowMotion {
    pub(crate) bar: Motion,
    pub(crate) tone_from: Tone,
    pub(crate) tone_to: Tone,
    pub(crate) tone_at: Instant,
    pub(crate) wash: Motion,
    pub(crate) ring: Motion,
    pub(crate) quiet: Motion,
    pub(crate) meta: Motion,
    pub(crate) use_o: Motion,
}

impl RowMotion {
    fn idle(now: Instant) -> Self {
        Self {
            bar: Motion::at(0.03, now),
            tone_from: Tone::Run,
            tone_to: Tone::Run,
            tone_at: now,
            wash: Motion::at(0., now),
            ring: Motion::at(0., now),
            quiet: Motion::at(0., now),
            meta: Motion::at(1., now),
            use_o: Motion::at(0., now),
        }
    }
}

pub(super) struct ParallelAttemptsState {
    pub(super) auto: bool,
    pub(crate) ms: u32,
    pub(crate) epoch: u16,
    picked: Option<usize>,
    hover: Option<usize>,
    pub(crate) clean: Cell<bool>,
    pub(crate) rows: [RowMotion; 3],
}

impl ParallelAttemptsState {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        let mut state = Self {
            auto: true,
            ms: 0,
            epoch: 0,
            picked: None,
            hover: None,
            clean: Cell::new(true),
            rows: std::array::from_fn(|_| RowMotion::idle(now)),
        };
        state.snap(now);
        state
    }

    pub(super) fn tick(&mut self) {
        let now = Instant::now();
        if self.auto {
            let next = step_ms(self.ms, true);
            let wrapped = self.ms > 0 && next == 0;
            self.ms = next;
            if wrapped {
                self.epoch = self.epoch.wrapping_add(1);
                self.picked = None;
                self.hover = None;
                self.snap(now);
                return;
            }
        }
        self.follow(now);
    }

    pub(crate) fn hover(&mut self, index: usize, on: bool) {
        let next = if on {
            Some(index)
        } else if self.hover == Some(index) {
            None
        } else {
            return;
        };
        if next == self.hover {
            return;
        }
        self.hover = next;
        self.follow(Instant::now());
    }

    pub(crate) fn pick(&mut self, index: usize) {
        self.auto = false;
        self.picked = Some(index);
        self.follow(Instant::now());
    }

    pub(crate) fn chosen(&self, board: &Board) -> Option<usize> {
        self.picked.or(if board.settled { board.best } else { None })
    }

    pub(crate) fn width_ease(&self) -> fn(f32) -> f32 {
        if self.clean.get() { ease_clean } else { ease_default }
    }

    fn snap(&mut self, now: Instant) {
        let board = board(self.ms);
        for (motion, shot) in self.rows.iter_mut().zip(board.rows.iter()) {
            motion.bar.snap(shot.shown, now);
            motion.tone_from = shot.tone();
            motion.tone_to = shot.tone();
            motion.tone_at = now;
            motion.wash.snap(0., now);
            motion.ring.snap(0., now);
            motion.quiet.snap(0., now);
            motion.meta.snap(1., now);
            motion.use_o.snap(0., now);
        }
    }

    fn follow(&mut self, now: Instant) {
        let board = board(self.ms);
        let chosen = self.chosen(&board);
        let ease = self.width_ease();
        for index in 0..3 {
            let shot = &board.rows[index];
            let hot = self.hover == Some(index);
            let picked = chosen == Some(index);
            let motion = &mut self.rows[index];
            let tone = shot.tone();
            if tone != motion.tone_to {
                motion.tone_from = motion.tone_to;
                motion.tone_to = tone;
                motion.tone_at = now;
            }
            motion.bar.go(now, shot.shown, 600., ease);
            motion.wash.go(now, if picked { 1. } else { 0. }, 500., ease_css);
            motion.ring.go(now, if picked { 1. } else { 0. }, 300., ease_css);
            let quiet = board.settled && chosen.is_some() && !picked && !hot;
            motion.quiet.go(now, if quiet { 1. } else { 0. }, 320., ease_css);
            let data_hide = shot.phase == Phase::Done && (picked || board.settled);
            motion.meta.go(now, if data_hide && (hot || picked) { 0. } else { 1. }, 160., ease_css);
            let show = shot.phase == Phase::Done && board.settled && (picked || hot);
            motion.use_o.go(now, if show { 1. } else { 0. }, 160., ease_css);
        }
    }
}


pub(super) use super::parallel_attempts_draw::parallel_attempts_view;

#[cfg(test)]
mod script {
    use super::{board, duration, money, step_ms, Phase, SPAN_MS};

    #[test]
    fn clock_and_copy_match_the_web_demo() {
        assert_eq!(step_ms(0, true), 50);
        assert_eq!(step_ms(14_950, true), SPAN_MS);
        assert_eq!(step_ms(SPAN_MS, true), 0);
        assert_eq!(step_ms(4_000, false), 4_000);

        let start = board(0);
        assert!(!start.settled);
        assert_eq!(start.done, 0);
        assert!(start.best.is_none());
        assert_eq!(start.rows[0].line, "Reading checkout.spec.ts");
        assert_eq!(start.rows[0].percent, 3);
        assert_eq!(start.rows[1].line, "Reading payment.ts");
        assert_eq!(start.rows[2].line, "Reading checkout.spec.ts");
        assert_eq!(money(start.cost), "$0");

        assert_eq!(board(2_000).rows[0].line, "Writing the retry");
        assert_eq!(board(1_600).rows[1].line, "Writing the mock");
        assert_eq!(board(1_800).rows[2].line, "Adding the waits");
        assert_eq!(board(4_400).rows[0].line, "Running tests 1/20");
        assert_eq!(board(3_400).rows[2].line, "Running tests 1/20");

        let mid = board(6_100);
        assert_eq!(mid.rows[2].phase, Phase::Failed);
        assert!((mid.rows[2].shown - 0.62).abs() < 1e-4);
        assert_eq!(mid.rows[1].phase, Phase::Running);
        assert!(!mid.settled);
        assert!(mid.best.is_none());

        let gpt = board(7_400);
        assert_eq!(gpt.rows[1].phase, Phase::Done);
        assert_eq!(gpt.rows[1].score, Some(94));
        assert!(!gpt.rows[1].best);
        assert_eq!(gpt.done, 2);

        let almost = board(9_199);
        assert_eq!(almost.rows[0].phase, Phase::Running);
        assert_eq!(almost.rows[0].line, "Running tests 20/20");

        let done = board(9_200);
        assert!(done.settled);
        assert_eq!(done.done, 3);
        assert_eq!(done.best, Some(1));
        assert!(done.rows[1].best);
        assert!(!done.rows[0].best);
        assert_eq!(done.rows[0].line, "20/20 runs green · adds 1.4s per test");
        assert_eq!(done.rows[0].score, Some(78));
        assert_eq!(done.rows[0].took.as_deref(), Some("2m 36s"));
        assert_eq!(money(done.rows[0].cost), "$0.31");
        assert_eq!(done.rows[1].line, "20/20 runs green · suite 30% faster");
        assert_eq!(done.rows[1].took.as_deref(), Some("2m 06s"));
        assert_eq!(money(done.rows[1].cost), "$0.27");
        assert_eq!(done.rows[2].line, "Still flaky – 3 of 20 runs failed");
        assert_eq!(done.rows[2].took.as_deref(), Some("1m 44s"));
        assert_eq!(money(done.rows[2].cost), "$0.18");
        assert_eq!(money(done.cost), "$0.76");
        assert_eq!(duration(9_200. * 17.), "2m 36s");
        assert_eq!(board(SPAN_MS).best, Some(1));
    }
}
