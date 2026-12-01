//! Fan-out Grid — one job, 240 leads, 16 researchers.
//!
//! The gallery calls `tick` every 50ms, and that step is real time, matching
//! the web demo. Cells wave in, running ones carry a shine, retries breathe,
//! and done or failed cells pop. The run lasts until the last lead lands
//! (~22.4s), holds 1.8s, retries the three failures for 1.4s, holds 4.5s,
//! then starts over. A click or key pauses that script.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::fan_out_grid_draw::{
    bar, card_shadow, ease_in_out, ease_std, foot, hue, shade, skin, tip_el, Skin,
};
use super::gallery::Gallery;
use super::lanes::Look;

pub(super) const TASKS: usize = 240;
const WORKERS: f32 = 16.;
pub(super) const CELL: f32 = 12.;
pub(super) const GAP: f32 = 4.;
const WIDTH: f32 = 720.;
const STEP: f32 = 50.;
const HOLD: f32 = 1_800.;
const RETRY_FOR: f32 = 1_400.;
const RESET_AFTER: f32 = 4_500.;

pub(super) const QUEUED: u8 = 0;
pub(super) const RUNNING: u8 = 1;
pub(super) const RETRYING: u8 = 2;
pub(super) const DONE: u8 = 3;
pub(super) const FAILED: u8 = 4;
pub(super) const LEGEND: [u8; 4] = [DONE, RUNNING, RETRYING, FAILED];

const NAMES: [&str; 16] = [
    "north", "blue", "bright", "silver", "cedar", "lumen", "vertex", "harbor", "pixel", "orbit",
    "maple", "atlas", "nimbus", "quartz", "river", "summit",
];
const WORDS: [&str; 15] = [
    "wind", "stack", "labs", "works", "flow", "forge", "grid", "scale", "loop", "field", "line",
    "base", "path", "sync", "ware",
];
const TLDS: [&str; 4] = [".io", ".com", ".ai", ".co"];

pub(super) struct Plan {
    pub(super) label: String,
    pub(super) worker: u8,
    pub(super) start: f32,
    pub(super) first: f32,
    pub(super) end: f32,
    pub(super) retry: bool,
    pub(super) fails: bool,
    pub(super) cost: f32,
    pub(super) result: u8,
    pub(super) error: u8,
}

struct Sched {
    plans: Vec<Plan>,
    max_end: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Snap {
    pub(super) phase: u8,
    pub(super) worker: Option<u8>,
    pub(super) start: Option<f32>,
    pub(super) end: Option<f32>,
    pub(super) cost: f32,
    pub(super) has_cost: bool,
    pub(super) attempts: u8,
    pub(super) error: bool,
    pub(super) result: bool,
}

pub(super) struct FanOutGridState {
    pub(super) auto: bool,
    pub(super) clock: f32,
    retry_at: Option<f32>,
    hover: Option<u16>,
    pinned: Option<u16>,
    cursor: Option<u16>,
    pub(super) filter: Option<u8>,
    pub(super) loop_n: u16,
    hot_n: u16,
    pub(super) fail_wave: u16,
    fail_open: bool,
    hot_at: Instant,
    from_hover: Option<u16>,
    from_tip: Option<u16>,
    phase: [u8; TASKS],
    pop_n: [u16; TASKS],
}

impl FanOutGridState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            clock: 0.,
            retry_at: None,
            hover: None,
            pinned: None,
            cursor: None,
            filter: None,
            loop_n: 0,
            hot_n: 0,
            fail_wave: 0,
            fail_open: false,
            hot_at: Instant::now(),
            from_hover: None,
            from_tip: None,
            phase: [QUEUED; TASKS],
            pop_n: [0; TASKS],
        };
        state.sync();
        state
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.clock += STEP;
        let max_end = schedule().max_end;
        if self.retry_at.is_none() && self.clock > max_end + HOLD {
            self.retry_at = Some(self.clock);
        }
        if let Some(at) = self.retry_at {
            if self.clock > at + RETRY_FOR + RESET_AFTER {
                self.clock = 0.;
                self.retry_at = None;
                self.loop_n = self.loop_n.wrapping_add(1);
            }
        }
        self.sync();
    }

    fn sync(&mut self) {
        let plans = &schedule().plans;
        let mut failed = 0u16;
        for (i, plan) in plans.iter().enumerate() {
            let phase = snap(plan, self.clock, self.retry_at).phase;
            if (phase == DONE || phase == FAILED) && self.phase[i] != phase {
                self.pop_n[i] = self.pop_n[i].wrapping_add(1);
            }
            if phase == FAILED {
                failed += 1;
            }
            self.phase[i] = phase;
        }
        if failed > 0 && !self.fail_open {
            self.fail_open = true;
            self.fail_wave = self.fail_wave.wrapping_add(1);
        } else if failed == 0 {
            self.fail_open = false;
        }
    }

    fn tip_index(&self) -> Option<u16> {
        self.pinned.or(self.hover).or(self.cursor)
    }

    fn retarget(&mut self) {
        self.from_hover = self.hover;
        self.from_tip = self.tip_index();
        self.hot_at = Instant::now();
        self.hot_n = self.hot_n.wrapping_add(1);
    }

    fn mix(&self, i: u16) -> f32 {
        let u = ease_std((self.hot_at.elapsed().as_secs_f32() * 1000. / 160.).clamp(0., 1.));
        let on = self.hover == Some(i) || self.tip_index() == Some(i);
        let was = self.from_hover == Some(i) || self.from_tip == Some(i);
        let from = if was { 1. } else { 0. };
        let to = if on { 1. } else { 0. };
        from + (to - from) * u
    }

    fn point(&mut self, i: u16, on: bool) {
        let next = if on {
            Some(i)
        } else if self.hover == Some(i) {
            None
        } else {
            return;
        };
        if next == self.hover {
            return;
        }
        self.retarget();
        self.hover = next;
    }

    fn pin(&mut self, i: u16) {
        self.auto = false;
        self.retarget();
        self.pinned = if self.pinned == Some(i) {
            None
        } else {
            Some(i)
        };
    }

    pub(super) fn pick_filter(&mut self, phase: u8) {
        self.auto = false;
        self.filter = if self.filter == Some(phase) {
            None
        } else {
            Some(phase)
        };
    }

    pub(super) fn retry_failed(&mut self) {
        self.auto = false;
        self.retry_at = Some(self.clock);
        self.sync();
    }

    fn on_key(&mut self, key: &str, cols: usize) -> bool {
        match key {
            "left" | "right" | "up" | "down" | "home" | "end" => {
                self.auto = false;
                let cur = self.cursor.unwrap_or(0) as i32;
                let delta: i32 = match key {
                    "left" => -1,
                    "right" => 1,
                    "down" => cols as i32,
                    "up" => -(cols as i32),
                    "home" => -cur,
                    _ => (TASKS as i32 - 1) - cur,
                };
                let next = if self.cursor.is_none() {
                    0
                } else {
                    (cur + delta).clamp(0, TASKS as i32 - 1) as u16
                };
                self.retarget();
                self.pinned = None;
                self.cursor = Some(next);
                true
            }
            "enter" | "space" => {
                self.pin(self.cursor.unwrap_or(0));
                true
            }
            "escape" => {
                self.auto = false;
                self.retarget();
                self.pinned = None;
                self.cursor = None;
                true
            }
            _ => false,
        }
    }
}

fn schedule() -> &'static Sched {
    static SCHED: OnceLock<Sched> = OnceLock::new();
    SCHED.get_or_init(|| {
        let mut free = [0f64; 16];
        let mut plans = Vec::with_capacity(TASKS);
        for n in 0..TASKS {
            let mut worker = 0usize;
            for i in 1..16 {
                if free[i] < free[worker] {
                    worker = i;
                }
            }
            let start = free[worker] + 60.;
            let span = 650. + unit(n as f64) * 1300.;
            let soft = unit(n as f64 + 500.) < 0.07;
            let fails = n == 61 || n == 143 || n == 208;
            let retry = soft || fails;
            let first = if retry {
                start + span * 0.55
            } else {
                start + span
            };
            let end = if retry { first + 450. + span } else { first };
            free[worker] = end;
            plans.push(Plan {
                label: format!("{}{}{}", NAMES[n % 16], WORDS[(n / 16) % 15], TLDS[n % 4]),
                worker: worker as u8,
                start: start as f32,
                first: first as f32,
                end: end as f32,
                retry,
                fails,
                cost: (0.006 + unit(n as f64 + 900.) * 0.014) as f32,
                result: (n % 6) as u8,
                error: ((n * 7) % 4) as u8,
            });
        }
        let max_end = plans.iter().map(|plan| plan.end).fold(0., f32::max);
        Sched { plans, max_end }
    })
}

fn unit(n: f64) -> f64 {
    let t = (n * 9301. + 49297.).sin() * 233280.;
    t - t.floor()
}

fn snap(plan: &Plan, now: f32, retry_at: Option<f32>) -> Snap {
    let base = Snap {
        phase: QUEUED,
        worker: Some(plan.worker),
        start: Some(plan.start),
        end: None,
        cost: plan.cost,
        has_cost: true,
        attempts: 1,
        error: false,
        result: false,
    };
    if now < plan.start {
        return Snap {
            phase: QUEUED,
            worker: None,
            start: None,
            end: None,
            cost: 0.,
            has_cost: false,
            attempts: 1,
            error: false,
            result: false,
        };
    }
    if now < plan.first {
        let span = (plan.first - plan.start).max(1.);
        return Snap {
            phase: RUNNING,
            cost: plan.cost * ((now - plan.start) / span),
            ..base
        };
    }
    if plan.retry && now < plan.end {
        return Snap {
            phase: RETRYING,
            attempts: 2,
            error: true,
            ..base
        };
    }
    if plan.fails {
        if retry_at.is_none_or(|at| now < at) {
            return Snap {
                phase: FAILED,
                end: Some(plan.end),
                attempts: 2,
                error: true,
                ..base
            };
        }
        let at = retry_at.unwrap_or(now);
        if now < at + RETRY_FOR {
            return Snap {
                phase: RUNNING,
                start: Some(at),
                attempts: 3,
                ..base
            };
        }
        return Snap {
            phase: DONE,
            start: Some(at),
            end: Some(at + RETRY_FOR),
            cost: plan.cost * 1.5,
            attempts: 3,
            result: true,
            ..base
        };
    }
    Snap {
        phase: DONE,
        end: Some(plan.end),
        attempts: if plan.retry { 2 } else { 1 },
        result: true,
        ..base
    }
}

pub(super) fn dollars(n: f32) -> String {
    if n == 0. {
        "$0".into()
    } else if n < 0.001 {
        "<$0.001".into()
    } else if n < 0.01 {
        format!("${n:.3}")
    } else if n < 100. {
        format!("${n:.2}")
    } else {
        format!("${}", grouped(n.round() as u32))
    }
}

pub(super) fn dur(ms: f32) -> String {
    let t = ms.max(0.);
    if t < 1_000. {
        return format!("{}ms", t.round() as i32);
    }
    if t < 10_000. {
        return format!("{:.1}s", t / 1_000.);
    }
    let n = (t / 1_000.).round() as i32;
    if n < 60 {
        return format!("{n}s");
    }
    let m = n / 60;
    if m < 60 {
        return format!("{m}m {:02}s", n % 60);
    }
    let h = m / 60;
    if h < 24 {
        return format!("{h}h {:02}m", m % 60);
    }
    format!("{}d {}h", h / 24, h % 24)
}

pub(super) fn grouped(n: u32) -> String {
    let raw = n.to_string();
    let bytes = raw.as_bytes();
    let mut out = String::new();
    for (i, ch) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*ch as char);
    }
    out
}

fn columns(width: f32) -> (usize, f32) {
    let n = ((width + GAP) / (CELL + GAP)).floor().max(1.) as usize;
    let extra = width - (n as f32 * CELL + (n.saturating_sub(1) as f32) * GAP);
    let gap = if n > 1 {
        GAP + extra.max(0.) / (n - 1) as f32
    } else {
        GAP
    };
    (n, gap)
}

fn place<E: Styled>(el: E, x: f32, y: f32, s: f32) -> E {
    let inset = (CELL - s) * 0.5;
    el.left(px(x + inset))
        .top(px(y + inset))
        .size(px(s.max(1.)))
}

fn pop_scale(t: f32, ease: fn(f32) -> f32) -> f32 {
    let u = ease(t);
    if u < 0.55 {
        0.7 + 0.48 * (u / 0.55)
    } else {
        1.18 - 0.18 * ((u - 0.55) / 0.45)
    }
}

pub(super) fn fan_out_grid_view(
    state: &FanOutGridState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look == Look::Clean);
    let plans = &schedule().plans;
    let snaps: Vec<Snap> = plans
        .iter()
        .map(|plan| snap(plan, state.clock, state.retry_at))
        .collect();
    let mut counts = [0u32; 5];
    let mut cost = 0f32;
    let mut durations = Vec::new();
    let mut finished_at = 0f32;
    for snap in &snaps {
        counts[snap.phase as usize] += 1;
        if snap.has_cost {
            cost += snap.cost;
        }
        if snap.phase == DONE {
            if let (Some(start), Some(end)) = (snap.start, snap.end) {
                durations.push(end - start);
            }
        }
        if let Some(end) = snap.end {
            finished_at = finished_at.max(end);
        }
    }
    let done = counts[DONE as usize];
    let failed = counts[FAILED as usize];
    let settled = done + failed;
    let finished = settled == TASKS as u32;
    let remaining = TASKS as u32 - settled;
    let avg = if durations.is_empty() {
        0.
    } else {
        durations.iter().sum::<f32>() / durations.len() as f32
    };
    let eta = (durations.len() >= 3 && remaining > 0).then(|| avg * remaining as f32 / WORKERS);
    let time = if finished {
        format!("Finished in {}", dur(finished_at))
    } else if let Some(left) = eta {
        format!("~{} left", dur(left))
    } else {
        format!("{} so far", dur(state.clock))
    };
    let panel_w = WIDTH - skin.tray_pad * 2.;
    let grid_w = panel_w - skin.pad_x * 2.;
    let (cols, col_gap) = columns(grid_w);
    let rows = TASKS.div_ceil(cols);
    let grid_h = rows as f32 * CELL + (rows - 1) as f32 * GAP;

    let bar_el = bar(&skin, done, cost, &time, finished);
    let grid_el = grid(state, &skin, &snaps, cols, col_gap, grid_w, grid_h, cx);
    let foot_el = foot(state, &skin, &counts, cx);
    let open = state.tip_index().map(|i| i as usize).filter(|i| *i < TASKS);
    let tip = open.map(|i| tip_el(state, &skin, &plans[i], snaps[i], i, cols, col_gap, panel_w));
    let mut root = div()
        .id("fan-out-grid")
        .relative()
        .w(px(WIDTH))
        .font_family("Inter")
        .text_size(px(skin.root))
        .line_height(px(20.))
        .text_color(hue(skin.text));
    if !skin.clean {
        root = root
            .p(px(skin.tray_pad))
            .rounded(px(skin.tray_r))
            .bg(hue(skin.tray));
    }
    let pump = div().absolute().w(px(0.)).h(px(0.)).with_animation(
        format!("fog-hot-{}", state.hot_n),
        Animation::new(Duration::from_millis(160)),
        |el, _| el,
    );
    if skin.clean {
        let mut panel = panel_shell(&skin, panel_w)
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(grid_el)
            .child(foot_el);
        if let Some(tip) = tip {
            panel = panel.child(tip);
        }
        root.child(bar_el)
            .child(panel)
            .child(pump)
            .into_any_element()
    } else {
        let mut panel = panel_shell(&skin, panel_w).child(grid_el);
        if let Some(tip) = tip {
            panel = panel.child(tip);
        }
        root.child(bar_el)
            .child(panel)
            .child(foot_el)
            .child(pump)
            .into_any_element()
    }
}

fn panel_shell(skin: &Skin, panel_w: f32) -> Div {
    div()
        .relative()
        .w(px(panel_w))
        .rounded(px(skin.panel_r))
        .bg(hue(skin.card))
        .shadow(card_shadow(skin.clean))
        .pt(px(skin.pad_t))
        .px(px(skin.pad_x))
        .pb(px(skin.pad_b))
}

fn grid(
    state: &FanOutGridState,
    skin: &Skin,
    snaps: &[Snap],
    cols: usize,
    col_gap: f32,
    grid_w: f32,
    grid_h: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut cells = Vec::with_capacity(TASKS);
    for i in 0..TASKS {
        let col = i % cols;
        let row = i / cols;
        let x = col as f32 * (CELL + col_gap);
        let y = row as f32 * (CELL + GAP);
        cells.push(cell_el(state, skin, i, x, y, snaps[i].phase, cx));
    }
    div()
        .id("fog-grid")
        .relative()
        .w(px(grid_w))
        .h(px(grid_h))
        .focusable()
        .on_key_down(cx.listener(move |g, ev: &KeyDownEvent, _, cx| {
            if g.fan_out_grid.on_key(ev.keystroke.key.as_str(), cols) {
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .children(cells)
        .into_any_element()
}

fn cell_el(
    state: &FanOutGridState,
    skin: &Skin,
    i: usize,
    x: f32,
    y: f32,
    phase: u8,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let index = i as u16;
    let tone = skin.tones[phase as usize];
    let mix = state.mix(index);
    let dim = state.filter.is_some_and(|filter| filter != phase);
    let pinned = state.pinned == Some(index);
    let hot = mix > 0.5 || pinned;
    let edge = if hot { tone.ink } else { tone.edge };
    let width = if hot { skin.hot_edge } else { skin.edge };
    let mut shadows = vec![shade(0., 0., 0., width, edge, true)];
    if pinned {
        shadows.push(shade(0., 0., 0., 2., skin.pin, false));
    }
    let mut base = div()
        .id(format!("fog-cell-{i}"))
        .absolute()
        .overflow_hidden()
        .rounded(px(skin.cell_r))
        .bg(hue(tone.bg))
        .shadow(shadows)
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.fan_out_grid.point(index, *on);
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.fan_out_grid.pin(index);
            cx.notify();
        }));
    if phase == RUNNING {
        base = base.child(shine(i, skin.shine, skin.shine_o));
    }
    let ease = skin.ease;
    let dim_o = if dim { skin.dim } else { 1. };
    let loop_n = state.loop_n;
    let pop_n = state.pop_n[i];
    let hover = CELL * (1. + 0.3 * mix);
    if phase == DONE || phase == FAILED {
        return base
            .opacity(dim_o)
            .with_animation(
                format!("fog-pop-{loop_n}-{i}-{pop_n}"),
                Animation::new(Duration::from_millis(420)),
                move |el, t| {
                    let scale = if t < 1. {
                        pop_scale(t, ease)
                    } else {
                        hover / CELL
                    };
                    place(el, x, y, CELL * scale)
                },
            )
            .into_any_element();
    }
    if phase == RETRYING {
        return place(base, x, y, hover)
            .with_animation(
                format!("fog-breathe-{loop_n}-{i}"),
                Animation::new(Duration::from_millis(2200)).repeat(),
                move |el, t| {
                    let p = if t < 0.5 { t * 2. } else { (1. - t) * 2. };
                    el.opacity(0.55 + 0.45 * ease_in_out(p))
                },
            )
            .into_any_element();
    }
    let delay = (i.min(240) * 2) as u64;
    let arrive = move |el: Stateful<Div>, t: f32| {
        if t < 1. {
            let u = ease(t);
            place(el, x, y, CELL * (0.6 + 0.4 * u)).opacity(u.max(0.001))
        } else {
            place(el, x, y, hover).opacity(dim_o)
        }
    };
    if delay == 0 {
        base.with_animation(
            format!("fog-in-{loop_n}-{i}-{pop_n}"),
            Animation::new(Duration::from_millis(420)),
            move |el, t| arrive(el, t),
        )
        .into_any_element()
    } else {
        base.with_animations(
            format!("fog-in-{loop_n}-{i}-{pop_n}"),
            vec![
                Animation::new(Duration::from_millis(delay)),
                Animation::new(Duration::from_millis(420)),
            ],
            move |el, ix, t| {
                if ix == 0 {
                    place(el, x, y, CELL * 0.6).opacity(0.001)
                } else {
                    arrive(el, t)
                }
            },
        )
        .into_any_element()
    }
}

fn shine(i: usize, color: u32, opacity: f32) -> AnyElement {
    let phase = (i as f32 * 97.).rem_euclid(1300.) / 1300.;
    let band = CELL * 1.5;
    let clear = hue(0xffffff00);
    let peak = hue(color);
    div()
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .w(px(band))
        .flex()
        .opacity(opacity)
        .child(div().flex_1().h_full().bg(linear_gradient(
            110.,
            LinearColorStop {
                color: clear,
                percentage: 0.,
            },
            LinearColorStop {
                color: peak,
                percentage: 1.,
            },
        )))
        .child(div().flex_1().h_full().bg(linear_gradient(
            110.,
            LinearColorStop {
                color: peak,
                percentage: 0.,
            },
            LinearColorStop {
                color: clear,
                percentage: 1.,
            },
        )))
        .with_animation(
            format!("fog-shine-{i}"),
            Animation::new(Duration::from_millis(1300))
                .repeat()
                .with_easing(move |t| (t + phase).rem_euclid(1.)),
            move |el, t| el.left(px(-1.25 * CELL + 3. * CELL * t)),
        )
        .into_any_element()
}
