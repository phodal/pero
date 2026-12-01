//! Agent Overview — the affectUI six-card dashboard.
//!
//! `script_ms` advances 50ms per gallery tick while `auto` is set and drives
//! every card's data. `elapsed` keeps moving so glides and CSS-timed motion
//! finish after a click or drag takes the script over.

use std::f32::consts::PI;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_overview_charts::{
    budget_card, glyph, latency_card, timesplit_card, transit_card, window_card, Glyph,
};
use super::gallery::Gallery;
use crate::look::Look;

pub(super) const CARD_W: f32 = 428.;
const FRAME_W: f32 = CARD_W * 2. + 12.;
const TOOLS: [&str; 5] = ["Web search", "Code runner", "Browser", "Email", "Database"];
const TOOL_COLOR: [u32; 5] = [0x0190feff, 0xee3e9eff, 0xa651f0ff, 0x14b3f0ff, 0xf28a2eff];
const GATE: [f64; 5] = [0.85, 0.7, 0.5, 0.3, 0.55];
const WEIGHT: [f64; 5] = [90., 60., 40., 12., 30.];
const FEED: [u8; 15] = [0, 0, 1, 0, 4, 1, 0, 2, 1, 0, 4, 0, 1, 2, 0];
const SPLIT_NAME: [&str; 4] = ["Working", "Tool calls", "Waiting on you", "Idle"];
const SPLIT_COLOR: [u32; 4] = [0x0190feff, 0xa651f0ff, 0xee3e9eff, 0xe8b000ff];
pub(super) const MODEL_NAME: [&str; 4] = ["Opus 5.5", "GPT-5", "Gemini Pro", "Haiku 5.5"];
pub(super) const MODEL_COLOR: [u32; 4] = [0x5fc88aff, 0x14b3f0ff, 0xa651f0ff, 0xe8b000ff];
const CYCLE: [u8; 8] = [0, 1, 0, 2, 3, 0, 1, 3];
pub(super) const TOKEN_LIMIT: f32 = 250_000.;
pub(super) const LATENCY_TARGET: f32 = 2_500.;
pub(super) const RANGE_LO: i32 = 510;
pub(super) const RANGE_HI: i32 = 690;
const DRAG_STEP: i32 = 5;
const TOOK_MS: f64 = 846_000.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Move,
    Start,
    End,
}

#[derive(Clone, Copy)]
pub(super) struct Drag {
    pub kind: Kind,
    pub x: f32,
    pub start: i32,
    pub end: i32,
}

#[derive(Clone, Copy)]
pub(super) struct Glide {
    pub id: i32,
    sx: f32,
    sh: f32,
    slo: f32,
    tx: f32,
    th: f32,
    tlo: f32,
    t0: f32,
    ms: f32,
    enter: bool,
}

#[derive(Clone, Copy)]
pub(super) struct RunPoint {
    pub id: i32,
    pub model: u8,
    pub tokens: i32,
}

#[derive(Clone, Copy)]
pub(super) struct HourPoint {
    pub id: i32,
    pub label: u8,
    pub p50: i32,
    pub p95: i32,
    pub runs: i32,
}

#[derive(Clone, Copy)]
struct Day {
    label: u8,
    counts: [i32; 5],
}

enum Motion {
    Budget,
    Latency,
}

pub(super) struct AgentOverviewState {
    pub(super) auto: bool,
    pub(super) elapsed: f32,
    pub(super) script_ms: f32,
    pub(super) dot_hover: Option<(u8, u8)>,
    pub(super) dot_pin: Option<(u8, u8)>,
    pub(super) split_hover: Option<u8>,
    pub(super) split_pin: Option<u8>,
    pub(super) run_hover: Option<u8>,
    pub(super) run_pin: Option<u8>,
    pub(super) hour_hover: Option<u8>,
    pub(super) hour_pin: Option<u8>,
    pub(super) open_hot: Option<u8>,
    pub(super) block_hot: bool,
    pub(super) win_start: i32,
    pub(super) win_end: i32,
    pub(super) win_sx: f32,
    pub(super) win_ex: f32,
    pub(super) win_tx: f32,
    pub(super) win_te: f32,
    pub(super) win_t0: f32,
    pub(super) drag: Option<Drag>,
    pub(super) runs: Vec<RunPoint>,
    pub(super) hours: Vec<HourPoint>,
    pub(super) budget: Vec<Glide>,
    pub(super) latency: Vec<Glide>,
    pub(super) budget_scale: f32,
    pub(super) latency_scale: f32,
}

impl AgentOverviewState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            elapsed: 0.,
            script_ms: 0.,
            dot_hover: None,
            dot_pin: None,
            split_hover: None,
            split_pin: None,
            run_hover: None,
            run_pin: None,
            hour_hover: None,
            hour_pin: None,
            open_hot: None,
            block_hot: false,
            win_start: 540,
            win_end: 600,
            win_sx: 540.,
            win_ex: 600.,
            win_tx: 540.,
            win_te: 600.,
            win_t0: 0.,
            drag: None,
            runs: Vec::new(),
            hours: Vec::new(),
            budget: Vec::new(),
            latency: Vec::new(),
            budget_scale: TOKEN_LIMIT,
            latency_scale: LATENCY_TARGET,
        };
        state.sync_charts();
        state
    }

    pub(super) fn tick(&mut self) {
        self.elapsed += 50.;
        if self.auto {
            self.script_ms += 50.;
        }
        self.sync_charts();
    }

    fn sync_charts(&mut self) {
        let step = script_step(self.script_ms);
        let runs = budget_runs(step);
        let hours = latency_hours(step);
        let (budget_targets, budget_scale) = budget_layout(&runs);
        let (latency_targets, latency_scale) = latency_layout(&hours);
        sync_slots(
            &mut self.budget,
            &budget_targets,
            self.elapsed,
            Motion::Budget,
        );
        sync_slots(
            &mut self.latency,
            &latency_targets,
            self.elapsed,
            Motion::Latency,
        );
        self.runs = runs;
        self.hours = hours;
        self.budget_scale = budget_scale;
        self.latency_scale = latency_scale;
    }
}

pub(super) fn stop_auto(gallery: &mut Gallery) {
    gallery.agent_overview.auto = false;
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease_css(t: f32) -> f32 {
    bez(t.clamp(0., 1.), 0.32, 0.72, 0.24, 1.)
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let mut u = t;
    for _ in 0..5 {
        let x = bez_c(u, x1, x2) - t;
        let d = bez_d(u, x1, x2);
        if d.abs() < 1e-4 {
            break;
        }
        u = (u - x / d).clamp(0., 1.);
    }
    bez_c(u, y1, y2)
}

fn bez_c(u: f32, c1: f32, c2: f32) -> f32 {
    let a = 1. - u;
    3. * a * a * u * c1 + 3. * a * u * u * c2 + u * u * u
}

fn bez_d(u: f32, c1: f32, c2: f32) -> f32 {
    let a = 1. - u;
    3. * a * a * c1 + 6. * a * u * (c2 - c1) + 3. * u * u * (1. - c2)
}

fn unit(i: f64) -> f64 {
    let t = (i * 9301. + 49297.).sin() * 233280.;
    t - t.floor()
}

pub(super) fn script_step(ms: f32) -> i32 {
    (ms / 700.).floor() as i32
}

pub(super) fn lane_w(skin: &Skin) -> f32 {
    CARD_W - skin.pad * 2. - 36.
}

pub(super) fn shell_w(skin: &Skin) -> f32 {
    CARD_W - skin.pad * 2.
}

pub(super) fn glide_sample(glide: &Glide, now: f32) -> (f32, f32, f32, f32) {
    if now < glide.t0 {
        return (glide.sx, glide.sh, glide.slo, 0.);
    }
    let u = ((now - glide.t0) / glide.ms.max(1.)).clamp(0., 1.);
    let e = ease_css(u);
    let opacity = if glide.enter { e } else { 1. };
    (
        glide.sx + (glide.tx - glide.sx) * e,
        glide.sh + (glide.th - glide.sh) * e,
        glide.slo + (glide.tlo - glide.slo) * e,
        opacity,
    )
}

fn sync_slots(slots: &mut Vec<Glide>, targets: &[(i32, f32, f32, f32)], now: f32, kind: Motion) {
    let count = targets.len();
    let mut next = Vec::with_capacity(count);
    for (index, &(id, x, h, lo)) in targets.iter().enumerate() {
        if let Some(prev) = slots.iter().copied().find(|glide| glide.id == id) {
            let changed = (prev.tx - x).abs() > 0.001
                || (prev.th - h).abs() > 0.001
                || (prev.tlo - lo).abs() > 0.001;
            if changed {
                let (cx, ch, clo, _) = glide_sample(&prev, now);
                next.push(Glide {
                    id,
                    sx: cx,
                    sh: ch,
                    slo: clo,
                    tx: x,
                    th: h,
                    tlo: lo,
                    t0: now,
                    ms: 620.,
                    enter: false,
                });
            } else {
                next.push(prev);
            }
        } else {
            let delay = match kind {
                Motion::Budget => (index as f32 - count as f32 + 24.).max(0.) * 22.,
                Motion::Latency => (index as f32 - count as f32 + 16.).max(0.) * 30.,
            };
            let start = match kind {
                Motion::Budget => h * 0.1,
                Motion::Latency => h * 0.2,
            };
            next.push(Glide {
                id,
                sx: x,
                sh: start,
                slo: lo,
                tx: x,
                th: h,
                tlo: lo,
                t0: now + delay,
                ms: 520.,
                enter: true,
            });
        }
    }
    *slots = next;
}

fn activity_days(step: i32) -> [Day; 14] {
    let mut days = [Day {
        label: 0,
        counts: [0; 5],
    }; 14];
    for t in 0..13 {
        let mut counts = [0; 5];
        for n in 0..5 {
            if unit((t * 7 + n) as f64) < GATE[n] {
                counts[n] = (WEIGHT[n] * (0.3 + unit((t * 11 + n + 3) as f64))).round() as i32;
            }
        }
        days[t] = Day {
            label: (13 + t) as u8,
            counts,
        };
    }
    let p = step.rem_euclid(FEED.len() as i32 * 6 + 8);
    let mut today = [0; 5];
    let n = p.min(FEED.len() as i32 * 6);
    for e in 0..n {
        today[FEED[(e as usize) % FEED.len()] as usize] += 4;
    }
    days[13] = Day {
        label: 26,
        counts: today,
    };
    days
}

pub(super) fn slices(step: i32) -> ([f64; 4], bool) {
    let x = (step / 2).rem_euclid(60);
    let waiting = x % 10 >= 7;
    let bump = if waiting { (x % 10 - 6) as f64 } else { 0. };
    let minute = 60_000.;
    let work = 88_080_000. + x as f64 * 7. * minute - bump * 7. * minute;
    let tools = 22_320_000. + x as f64 * 3. * minute;
    let wait = 38_460_000. + (x / 10) as f64 * 18. * minute + bump * 6. * minute;
    ([work, tools, wait, 13_140_000.], !waiting)
}

pub(super) fn spread(ms: [f64; 4], n: usize) -> [usize; 4] {
    let total = ms.iter().sum::<f64>();
    if total <= 0. {
        return [0; 4];
    }
    let exact = [
        ms[0] / total * n as f64,
        ms[1] / total * n as f64,
        ms[2] / total * n as f64,
        ms[3] / total * n as f64,
    ];
    let mut count = [0usize; 4];
    for i in 0..4 {
        if ms[i] > 0. {
            count[i] = (exact[i].floor() as usize).max(1);
        }
    }
    let mut left = n as i32 - count.iter().sum::<usize>() as i32;
    let mut order = [0usize, 1, 2, 3];
    order.sort_by(|&a, &b| {
        (exact[b] - exact[b].floor())
            .partial_cmp(&(exact[a] - exact[a].floor()))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut k = 0;
    while left > 0 && k < 8 {
        let i = order[k % 4];
        if ms[i] > 0. {
            count[i] += 1;
            left -= 1;
        }
        k += 1;
    }
    while left < 0 {
        let i = (0..4).max_by_key(|&i| count[i]).unwrap_or(0);
        if count[i] == 0 {
            break;
        }
        count[i] -= 1;
        left += 1;
    }
    count
}

fn budget_runs(step: i32) -> Vec<RunPoint> {
    let base = (step / 3).rem_euclid(200);
    (0..26)
        .map(|offset| {
            let id = base + offset;
            let model = CYCLE[(unit((id + 7) as f64) * 8.).floor() as usize % 8];
            let base_tokens = if model == 3 {
                60_000.
            } else if model == 0 {
                150_000.
            } else {
                120_000.
            };
            let extra = if unit((id + 31) as f64) > 0.86 {
                120_000. + unit((id + 3) as f64) * 60_000.
            } else {
                0.
            };
            RunPoint {
                id,
                model,
                tokens: (base_tokens + unit(id as f64) * 80_000. + extra).round() as i32,
            }
        })
        .collect()
}

fn latency_hours(step: i32) -> Vec<HourPoint> {
    let origin = 3 + (step / 4).rem_euclid(24);
    (0..16)
        .map(|offset| {
            let at = origin + offset;
            let hour = at.rem_euclid(24);
            let n = (-((hour as f64 - 13.).powi(2)) / 14.).exp();
            let p50 = 620. + n * 420. + unit(at as f64) * 180.;
            let spike = if hour == 15 { 1400. } else { 0. };
            let p95 = p50 + 900. + n * 900. + unit((at + 40) as f64) * 500. + spike;
            let runs = 180. + n * 640. + unit((at + 80) as f64) * 90.;
            HourPoint {
                id: hour,
                label: hour as u8,
                p50: p50.round() as i32,
                p95: p95.round() as i32,
                runs: runs.round() as i32,
            }
        })
        .collect()
}

fn p90(values: &[f32]) -> f32 {
    if values.is_empty() {
        return 0.;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let index = ((sorted.len() as f32) * 0.9).floor() as usize;
    sorted[index.min(sorted.len() - 1)]
}

fn budget_layout(runs: &[RunPoint]) -> (Vec<(i32, f32, f32, f32)>, f32) {
    let high = p90(&runs.iter().map(|run| run.tokens as f32).collect::<Vec<_>>());
    let scale = (TOKEN_LIMIT * 1.25).max(high * 1.2).max(1.);
    let n = runs.len().max(1) as f32;
    let targets = runs
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let h = ((run.tokens as f32).min(scale) / scale).max(0.03);
            (run.id, (index as f32 + 0.5) / n, h, 0.)
        })
        .collect();
    (targets, scale)
}

fn latency_layout(hours: &[HourPoint]) -> (Vec<(i32, f32, f32, f32)>, f32) {
    let high = p90(&hours.iter().map(|hour| hour.p95 as f32).collect::<Vec<_>>());
    let scale = (LATENCY_TARGET * 1.12).max(high * 1.25).max(1.);
    let n = hours.len().max(1) as f32;
    let targets = hours
        .iter()
        .enumerate()
        .map(|(index, hour)| {
            let lo = (hour.p50 as f32).min(scale) / scale;
            let hi = (hour.p95 as f32).min(scale) / scale;
            let h = (hi - lo).max(0.03);
            (hour.id, (index as f32 + 0.5) / n, h, lo)
        })
        .collect();
    (targets, scale)
}

pub(super) fn transit_progress(script_ms: f32) -> (f32, bool) {
    let j = script_ms % 17_500.;
    let done = j >= 14_000.;
    let covered = (j / 14_000.).min(1.);
    let progress = if done {
        1.
    } else {
        (covered - (covered * PI).sin() * 0.06).clamp(0., 1.)
    };
    (progress, done)
}

pub(super) fn window_now(script_ms: f32) -> f32 {
    520. + (script_ms % 20_000.) / 20_000. * 100.
}

pub(super) fn window_shown(state: &AgentOverviewState) -> (f32, f32) {
    let e = ease_css(((state.elapsed - state.win_t0) / 200.).clamp(0., 1.));
    (
        state.win_sx + (state.win_tx - state.win_sx) * e,
        state.win_ex + (state.win_te - state.win_ex) * e,
    )
}

pub(super) fn retarget_window(state: &mut AgentOverviewState) {
    let (sx, ex) = window_shown(state);
    state.win_sx = sx;
    state.win_ex = ex;
    state.win_tx = state.win_start as f32;
    state.win_te = state.win_end as f32;
    state.win_t0 = state.elapsed;
}

pub(super) fn apply_drag(
    kind: Kind,
    delta_px: f32,
    track: f32,
    origin_start: i32,
    origin_end: i32,
    start: &mut i32,
    end: &mut i32,
) {
    let span = origin_end - origin_start;
    let min_span = DRAG_STEP * 2;
    let delta = ((delta_px / track.max(1.) * (RANGE_HI - RANGE_LO) as f32) / DRAG_STEP as f32)
        .round() as i32
        * DRAG_STEP;
    match kind {
        Kind::Move => {
            let next = (origin_start + delta).clamp(RANGE_LO, RANGE_HI - span);
            *start = next;
            *end = next + span;
        }
        Kind::Start => {
            *start = (origin_start + delta).clamp(RANGE_LO, origin_end - min_span);
            *end = origin_end;
        }
        Kind::End => {
            *start = origin_start;
            *end = (origin_end + delta).clamp(origin_start + min_span, RANGE_HI);
        }
    }
}

pub(super) fn dur(ms: f64) -> String {
    let t = (ms.max(0.) / 1000.).round() as i32;
    if t < 60 {
        return format!("{t}s");
    }
    let minutes = t / 60;
    if minutes < 60 {
        return format!("{minutes}m {:02}s", t % 60);
    }
    let hours = minutes / 60;
    if hours < 100 {
        format!("{hours}h {:02}m", minutes % 60)
    } else {
        format!("{}d {:02}h", hours / 24, hours % 24)
    }
}

pub(super) fn span_min(minutes: i32) -> String {
    let t = minutes.max(0);
    if t < 60 {
        format!("{t}m")
    } else {
        format!("{}h {:02}m", t / 60, t % 60)
    }
}

pub(super) fn hhmm(minute: i32) -> String {
    let t = minute.rem_euclid(1440);
    format!("{:02}:{:02}", t / 60, t % 60)
}

fn commas(n: i32) -> String {
    let neg = n < 0;
    let digits = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let body: String = out.chars().rev().collect();
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

fn compact_count(n: i32) -> String {
    if n < 100_000 {
        commas(n)
    } else if n < 1_000_000 {
        format!("{}k", (n as f64 / 1000.).round() as i32)
    } else {
        let digits = if n < 10_000_000 { 2 } else { 1 };
        format!("{:.*}M", digits, n as f64 / 1_000_000.)
    }
}

pub(super) fn format_tokens(n: f64) -> String {
    if !n.is_finite() || n < 0. {
        return "–".into();
    }
    if n < 1_000. {
        return format!("{}", n.round() as i32);
    }
    if n < 1_000_000. {
        return if n < 10_000. {
            format!("{:.1}k", n / 1000.)
        } else {
            format!("{}k", (n / 1000.).round() as i32)
        };
    }
    let digits = if n < 10_000_000. { 1 } else { 0 };
    format!("{:.*}M", digits, n / 1_000_000.)
}

pub(super) fn format_ms(ms: f64) -> String {
    if ms < 1_000. {
        format!("{}ms", ms.round() as i32)
    } else if ms < 60_000. {
        let digits = if ms < 10_000. { 1 } else { 0 };
        format!("{:.*}s", digits, ms / 1000.)
    } else {
        format!("{}m", (ms / 60_000.).round() as i32)
    }
}

pub(super) fn format_range(p50: f64, p95: f64) -> String {
    if p95 >= 1_000. && p95 < 60_000. {
        format!("{:.1} – {:.1}s", p50 / 1000., p95 / 1000.)
    } else {
        format!("{} – {}", format_ms(p50), format_ms(p95))
    }
}

pub(super) fn mix_u32(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let av = ((a >> shift) & 255) as f32;
        let bv = ((b >> shift) & 255) as f32;
        (av + (bv - av) * t).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | 0xff
}

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub clean: bool,
    pub frame: Hsla,
    pub card: Hsla,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub pad: f32,
    pub radius: f32,
    pub panel: f32,
    pub btn: f32,
    pub font: f32,
    pub title: FontWeight,
    pub value: FontWeight,
}

pub(super) fn skin(look: Look) -> Skin {
    if look == Look::Clean {
        Skin {
            clean: true,
            frame: hue(0x00000005),
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            pad: 2.,
            radius: 12.,
            panel: 10.,
            btn: 6.,
            font: 13.,
            title: FontWeight::MEDIUM,
            value: FontWeight::MEDIUM,
        }
    } else {
        Skin {
            clean: false,
            frame: hue(0xf0f0f0ff),
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            line: hue(0xecececff),
            pad: 4.,
            radius: 16.,
            panel: 12.,
            btn: 999.,
            font: 14.,
            title: FontWeight::SEMIBOLD,
            value: FontWeight::SEMIBOLD,
        }
    }
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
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

pub(super) fn pop_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, 0x00000014),
        shade(0., 12., 28., -10., 0x0000002e),
        shade(0., 1., 2., 0., 0x0000000d),
    ]
}

pub(super) fn frame(skin: &Skin, head_el: impl IntoElement, body: impl IntoElement) -> AnyElement {
    let el = div()
        .w(px(CARD_W))
        .flex_shrink_0()
        .p(px(skin.pad))
        .rounded(px(skin.radius))
        .bg(skin.frame)
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .child(head_el)
        .child(body);
    if skin.clean {
        el.shadow(vec![BoxShadow::new(px(0.), px(0.), skin.line)
            .spread_radius(px(0.5))
            .inset()])
            .into_any_element()
    } else {
        el.into_any_element()
    }
}

pub(super) fn head(
    state: &AgentOverviewState,
    skin: &Skin,
    title: &'static str,
    icon: Glyph,
    icon_color: u32,
    slot: u8,
    cx: &mut Context<Gallery>,
) -> impl IntoElement + use<> {
    let hot = state.open_hot == Some(slot);
    div()
        .h(px(48.))
        .pl(px(12.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(28.))
                .flex_shrink_0()
                .rounded(px(8.))
                .bg(skin.card)
                .shadow(card_shadow(skin.clean))
                .flex()
                .items_center()
                .justify_center()
                .child(glyph(icon, hue(icon_color), 16.)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(14.))
                .font_weight(skin.title)
                .text_color(skin.strong)
                .whitespace_nowrap()
                .text_ellipsis()
                .child(title),
        )
        .child(
            div()
                .id(format!("aov-open-{slot}"))
                .h(px(28.))
                .pl(px(10.))
                .pr(px(8.))
                .flex_shrink_0()
                .rounded(px(skin.btn))
                .bg(if hot { hue(0xf4f4f4ff) } else { skin.card })
                .shadow(card_shadow(skin.clean))
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(13.))
                .line_height(px(28.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.strong)
                .cursor_pointer()
                .on_hover(cx.listener(move |gallery, on: &bool, _, cx| {
                    gallery.agent_overview.open_hot = if *on {
                        Some(slot)
                    } else if gallery.agent_overview.open_hot == Some(slot) {
                        None
                    } else {
                        gallery.agent_overview.open_hot
                    };
                    cx.notify();
                }))
                .on_click(cx.listener(|gallery, _, _, cx| {
                    stop_auto(gallery);
                    cx.notify();
                }))
                .child("Open")
                .child(div().ml(px(if hot { 2. } else { 0. })).child(glyph(
                    Glyph::Arrow,
                    skin.muted,
                    14.,
                ))),
        )
}

pub(super) fn panel(skin: &Skin) -> Div {
    div()
        .h(px(150.))
        .rounded(px(skin.panel))
        .bg(skin.card)
        .shadow(card_shadow(skin.clean))
}

pub(super) fn pill(
    skin: &Skin,
    label: &'static str,
    value: String,
    value_color: Hsla,
) -> impl IntoElement {
    div()
        .h(px(22.))
        .px(px(8.))
        .rounded(px(skin.btn))
        .bg(skin.card)
        .shadow(card_shadow(skin.clean))
        .flex()
        .items_center()
        .gap(px(4.))
        .text_size(px(10.))
        .line_height(px(22.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.ink)
        .whitespace_nowrap()
        .child(label)
        .child(div().text_color(skin.faint).child("·"))
        .child(div().text_color(value_color).child(value))
}

pub(super) fn agent_overview_view(
    state: &AgentOverviewState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    div()
        .id("agent-overview")
        .w(px(FRAME_W))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(row(
            activity_card(state, &skin, cx),
            timesplit_card(state, &skin, cx),
        ))
        .child(row(
            budget_card(state, &skin, cx),
            latency_card(state, &skin, cx),
        ))
        .child(row(
            transit_card(state, &skin, cx),
            window_card(state, &skin, cx),
        ))
        .into_any_element()
}

fn row(left: impl IntoElement, right: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .child(left)
        .child(right)
}

fn activity_card(state: &AgentOverviewState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let days = activity_days(script_step(state.script_ms));
    let mut maxes = [1; 5];
    let mut total = 0;
    for day in &days {
        for tool in 0..5 {
            maxes[tool] = maxes[tool].max(day.counts[tool]).max(1);
            total += day.counts[tool];
        }
    }
    let today: i32 = days[13].counts.iter().sum();
    let picked = state.dot_hover.or(state.dot_pin);
    let picking = picked.is_some();
    let every = ((days.len() * 24 + 99) / 100).max(2);
    let panel_w = shell_w(skin);
    let now_w = panel_w * 0.4;
    let plot_w = panel_w - now_w - 28.;
    frame(
        skin,
        head(state, skin, "Tool calls", Glyph::Bolt, 0xf28a2eff, 0, cx),
        panel(skin)
            .flex()
            .child(activity_now(skin, today, total, days.len()))
            .child(activity_chart(
                state, skin, &days, &maxes, picked, picking, every, plot_w, cx,
            )),
    )
}

fn activity_now(skin: &Skin, today: i32, total: i32, days: usize) -> impl IntoElement {
    div()
        .w(px(shell_w(skin) * 0.4))
        .h_full()
        .px(px(18.))
        .flex()
        .flex_col()
        .justify_center()
        .items_start()
        .gap(px(2.))
        .shadow(vec![BoxShadow::new(px(-0.5), px(0.), skin.line).inset()])
        .child(
            div()
                .mb(px(10.))
                .child(pill(skin, "TODAY", commas(today), hue(0xee3e9eff))),
        )
        .child(
            div()
                .text_size(px(18.))
                .line_height(px(24.))
                .font_weight(skin.value)
                .text_color(skin.strong)
                .whitespace_nowrap()
                .child(compact_count(total))
                .child(
                    div()
                        .ml(px(4.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(skin.muted)
                        .child("calls"),
                ),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.muted)
                .child(format!("{days} days · 5 tools")),
        )
}

fn activity_chart(
    _state: &AgentOverviewState,
    skin: &Skin,
    days: &[Day; 14],
    maxes: &[i32; 5],
    picked: Option<(u8, u8)>,
    picking: bool,
    every: usize,
    plot_w: f32,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let mut rows = Vec::new();
    for tool in 0..5 {
        let mut cells = Vec::new();
        for day in 0..14 {
            let count = days[day].counts[tool];
            let used = count > 0;
            let on = picked == Some((day as u8, tool as u8));
            let lit = picked.is_some_and(|(d, t)| d == day as u8 || t == tool as u8);
            let delay = (day + tool) as f32 * 14.;
            let total = delay + 360.;
            let color = if used {
                let alpha = 0.35 + 0.65 * (count as f32 / maxes[tool] as f32);
                hue((TOOL_COLOR[tool] & 0xffffff00) | (alpha * 255.).round() as u32)
            } else {
                hue(0x00000014)
            };
            cells.push(
                div()
                    .id(format!("aov-dot-{day}-{tool}"))
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_hover(cx.listener(move |gallery, hovered: &bool, _, cx| {
                        if *hovered {
                            gallery.agent_overview.dot_hover = Some((day as u8, tool as u8));
                        } else if gallery.agent_overview.dot_hover == Some((day as u8, tool as u8))
                        {
                            gallery.agent_overview.dot_hover = None;
                        }
                        cx.notify();
                    }))
                    .on_click(cx.listener(move |gallery, _, _, cx| {
                        let cell = (day as u8, tool as u8);
                        gallery.agent_overview.dot_pin =
                            if gallery.agent_overview.dot_pin == Some(cell) {
                                None
                            } else {
                                Some(cell)
                            };
                        stop_auto(gallery);
                        cx.notify();
                    }))
                    .child(div().rounded(px(99.)).bg(color).with_animation(
                        format!("aov-pop-{day}-{tool}-{}", used as u8),
                        Animation::new(std::time::Duration::from_millis(total as u64)),
                        move |el, t| {
                            let (scale, opacity) = pop_curve(t, delay, total, used);
                            let mul = if on && t >= 0.999 { 1.5 } else { 1. };
                            let dim = if picking && !lit { 0.3 } else { 1. };
                            el.size(px(7. * scale * mul)).opacity(opacity * dim)
                        },
                    ))
                    .into_any_element(),
            );
        }
        rows.push(div().flex_1().flex().children(cells).into_any_element());
    }
    let mut labels = Vec::new();
    for day in 0..14 {
        let show = (13 - day) % every == 0 || picked.is_some_and(|(d, _)| d == day as u8);
        let hide = picking && picked.is_some_and(|(d, _)| d != day as u8);
        let on = picked.is_some_and(|(d, _)| d == day as u8);
        labels.push(
            div()
                .flex_1()
                .text_center()
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(if on { skin.ink } else { skin.faint })
                .opacity(if hide || !show { 0. } else { 1. })
                .child(days[day].label.to_string())
                .into_any_element(),
        );
    }
    let tip = picked.and_then(|(day, tool)| {
        let count = days[day as usize].counts[tool as usize];
        Some(activity_tip(
            skin,
            plot_w,
            day,
            tool,
            TOOLS[tool as usize],
            days[day as usize].label,
            count,
        ))
    });
    div()
        .flex_1()
        .h_full()
        .px(px(14.))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(10.))
        .child(
            div()
                .relative()
                .h(px(82.))
                .flex()
                .flex_col()
                .children(rows)
                .children(tip),
        )
        .child(div().h(px(14.)).flex().children(labels))
}

fn pop_curve(t: f32, delay: f32, total: f32, used: bool) -> (f32, f32) {
    let ms = t * total;
    if ms < delay {
        return (0.3, 0.);
    }
    let u = ease_css(((ms - delay) / (total - delay).max(1.)).clamp(0., 1.));
    if !used {
        return (0.3 + 0.7 * u, u);
    }
    if u < 0.6 {
        let p = u / 0.6;
        (0.3 + 1.3 * p, p)
    } else {
        let p = (u - 0.6) / 0.4;
        (1.6 - 0.6 * p, 1.)
    }
}

fn activity_tip(
    skin: &Skin,
    plot_w: f32,
    day: u8,
    tool: u8,
    name: &str,
    label: u8,
    count: i32,
) -> AnyElement {
    let x = (day as f32 + 0.5) / 14. * plot_w;
    let y = (tool as f32 + 0.5) / 5. * 82.;
    let left = if day > 7 { (x - 160.).max(0.) } else { x + 12. };
    div()
        .absolute()
        .left(px(left))
        .top(px((y - 25.).max(0.)))
        .min_w(px(128.))
        .p(px(8.))
        .px(px(10.))
        .rounded(px(8.))
        .bg(skin.card)
        .shadow(pop_shadow())
        .text_size(px(12.))
        .line_height(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.ink)
                .child(
                    div()
                        .size(px(7.))
                        .rounded(px(4.))
                        .bg(hue(TOOL_COLOR[tool as usize])),
                )
                .child(name.to_string()),
        )
        .child(
            div()
                .mt(px(2.))
                .flex()
                .justify_between()
                .gap(px(12.))
                .text_color(skin.muted)
                .child(format!("Day {label}"))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child(format!("{} calls", commas(count))),
                ),
        )
        .into_any_element()
}
