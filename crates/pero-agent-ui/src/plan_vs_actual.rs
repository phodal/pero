//! Plan vs Actual — planned ghosts against the run, overruns in amber.
//!
//! The gallery clock follows the affectUI demo: simulated time runs at 10×,
//! holds four real seconds at the finish, then loops. A click freezes that
//! script. The spinner, the bar glow, and an ease already in flight keep moving.
//! Clean and Default ship the same stylesheet, so both looks paint this card.

pub(super) use super::plan_vs_actual_view::plan_vs_actual_view;

const TICK: f32 = 50.;
const SPEED: f32 = 10.;
const STEP_MS: f32 = TICK * SPEED;
const HOLD: f32 = 4_000. * SPEED;
pub(crate) const OVER: f32 = 1_500.;
pub(crate) const WIDTH: f32 = 740.;
pub(crate) const PAD: f32 = 16.;
pub(crate) const NAME_W: f32 = 188.;
pub(crate) const COL_GAP: f32 = 14.;
pub(crate) const END_PAD: f32 = 16.;
pub(crate) const TRACK: f32 = WIDTH - PAD - NAME_W - COL_GAP - END_PAD;
pub(crate) const TRACK_X: f32 = PAD + NAME_W + COL_GAP;
pub(crate) const AXIS: f32 = 30.;
pub(crate) const ROW_H: f32 = 32.;
pub(crate) const BAR_H: f32 = 14.;
pub(crate) const BAR_Y: f32 = (ROW_H - BAR_H) / 2.;
pub(crate) const FOOT_H: f32 = 40.;
pub(crate) const GAP_Y: f32 = 4.;
pub(crate) const N: usize = 7;
pub(crate) const BODY: f32 = AXIS + ROW_H * N as f32 + GAP_Y + FOOT_H;
pub(crate) const LINE_H: f32 = BODY - (FOOT_H - 6.) - AXIS;
pub(crate) const TICK_H: f32 = BODY - FOOT_H;
pub(crate) const NOW_H: f32 = BODY - FOOT_H - AXIS;
pub(crate) const GAP_H: f32 = BODY - (FOOT_H - 1.) - AXIS;

pub(crate) const CARD: u32 = 0xffff_ffff;
pub(crate) const STRONG: u32 = 0x0000_00ff;
pub(crate) const INK: u32 = 0x0000_00e0;
pub(crate) const TEXT: u32 = 0x0000_009c;
pub(crate) const MUTED: u32 = 0x0000_0073;
pub(crate) const FAINT: u32 = 0x0000_0045;
pub(crate) const LINE: u32 = 0x0000_000f;
pub(crate) const GRID: u32 = 0x0000_000a;
pub(crate) const HOVER: u32 = 0x0000_0005;
pub(crate) const ACCENT: u32 = 0x0060_e2c3;
pub(crate) const NOW_C: u32 = 0x0060_e266;
pub(crate) const GHOST_C: u32 = 0x0000_0042;
pub(crate) const LINK_C: u32 = 0x0000_0080;
pub(crate) const ACTUAL_BG: u32 = 0xa651_f01a;
pub(crate) const ACTUAL_EDGE: u32 = 0xa651_f04d;
pub(crate) const ACTUAL_MARK: u32 = 0xa651_f0b8;
pub(crate) const OVER_BG: u32 = 0xf28a_2e26;
pub(crate) const OVER_EDGE: u32 = 0xf28a_2e6b;
pub(crate) const OVER_INK: u32 = 0xb25e_00ff;
pub(crate) const FORE_BG: u32 = 0x0000_0009;
pub(crate) const FORE_EDGE: u32 = 0x0000_0012;
pub(crate) const EARLY_INK: u32 = 0x007d_2ee0;
pub(crate) const EARLY_FILL: u32 = 0x5fc8_8a1a;
pub(crate) const LATE_BG: u32 = 0xf28a_2e12;
pub(crate) const EARLY_BG: u32 = 0x5fc8_8a0f;
pub(crate) const EARLY_EDGE: u32 = 0x5fc8_8a73;
pub(crate) const SUBTLE: u32 = 0x0000_000b;

pub(crate) struct Step {
    pub(crate) id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) plan: f32,
    pub(crate) took: f32,
    pub(crate) plan_cost: f32,
    pub(crate) spent: f32,
    pub(crate) deps: &'static [&'static str],
}

pub(crate) const STEPS: [Step; N] = [
    Step { id: "brief", title: "Read the brief", plan: 20_000., took: 16_000., plan_cost: 0.04, spent: 0.03, deps: &[] },
    Step { id: "copy", title: "Draft the copy", plan: 40_000., took: 52_000., plan_cost: 0.18, spent: 0.23, deps: &["brief"] },
    Step { id: "layout", title: "Build the layout", plan: 60_000., took: 85_000., plan_cost: 0.32, spent: 0.47, deps: &["brief"] },
    Step { id: "tests", title: "Write the tests", plan: 30_000., took: 28_000., plan_cost: 0.10, spent: 0.09, deps: &["copy"] },
    Step { id: "stripe", title: "Wire up Stripe", plan: 45_000., took: 38_000., plan_cost: 0.16, spent: 0.14, deps: &["layout"] },
    Step { id: "run", title: "Run tests and fix", plan: 35_000., took: 55_000., plan_cost: 0.20, spent: 0.31, deps: &["stripe", "tests"] },
    Step { id: "pr", title: "Open the pull request", plan: 15_000., took: 14_000., plan_cost: 0.03, spent: 0.03, deps: &["run"] },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Waiting,
    Running,
    Done,
}

#[derive(Clone, Copy)]
struct Live {
    start: Option<f32>,
    end: Option<f32>,
    cost: Option<f32>,
}

#[derive(Clone, Copy)]
pub(crate) struct Row {
    pub(crate) status: Status,
    pub(crate) ps: f32,
    pub(crate) pe: f32,
    pub(crate) as_: f32,
    pub(crate) ae: f32,
    pub(crate) elapsed: f32,
    pub(crate) over: bool,
    pub(crate) show_diff: bool,
    pub(crate) delta: f32,
    pub(crate) cost: Option<f32>,
}

pub(crate) struct Scene {
    pub(crate) rows: [Row; N],
    pub(crate) planned: f32,
    pub(crate) eta: f32,
    pub(crate) done: bool,
    pub(crate) range: f32,
    pub(crate) spent: f32,
    pub(crate) budget: f32,
}

pub(crate) struct Present {
    pub(crate) scene: Scene,
    pub(crate) eta_line: f32,
    pub(crate) range: f32,
}

pub(crate) struct Tag {
    pub(crate) time: String,
    pub(crate) diff: Option<String>,
    pub(crate) cost: Option<String>,
    pub(crate) late: bool,
    pub(crate) waiting: bool,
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

pub(crate) fn ease_pvac(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

pub(crate) fn fade(age: f32, ms: f32) -> f32 {
    ease_css((age / ms).clamp(0., 1.))
}

pub(crate) fn popped(age: f32, ms: f32) -> f32 {
    ease_pvac((age / ms).clamp(0., 1.))
}

pub(crate) fn step_index(id: &str) -> usize {
    STEPS.iter().position(|step| step.id == id).expect("dep")
}

fn actual_bounds() -> [(f32, f32); N] {
    let mut ends = [0f32; N];
    let mut out = [(0f32, 0f32); N];
    for i in 0..N {
        let mut start: f32 = 0.;
        let mut any = false;
        for dep in STEPS[i].deps {
            let end = ends[step_index(dep)] + 1_000.;
            start = if any { start.max(end) } else { end };
            any = true;
        }
        if !any {
            start = 0.;
        }
        let end = start + STEPS[i].took;
        ends[i] = end;
        out[i] = (start, end);
    }
    out
}

fn run_end() -> f32 {
    actual_bounds().into_iter().map(|(_, end)| end).fold(0., f32::max)
}

fn live_steps(now: f32) -> [Live; N] {
    let bounds = actual_bounds();
    let mut out = [Live { start: None, end: None, cost: None }; N];
    for i in 0..N {
        let (start, end) = bounds[i];
        let started = start <= now;
        out[i] = Live {
            start: if started { Some(start) } else { None },
            end: if end <= now { Some(end) } else { None },
            cost: if started {
                Some(STEPS[i].spent * ((now - start) / STEPS[i].took).clamp(0., 1.))
            } else {
                None
            },
        };
    }
    out
}

fn axis_step(span: f32, j: f32) -> f32 {
    const SERIES: [f32; 15] = [
        30_000., 60_000., 120_000., 300_000., 600_000., 900_000., 1_800_000., 3_600_000., 7_200_000.,
        10_800_000., 21_600_000., 43_200_000., 86_400_000., 172_800_000., 604_800_000.,
    ];
    let mut step = if span > 240_000. { 60_000. } else { 30_000. };
    for candidate in SERIES {
        if candidate > step && j / step > 10. {
            step = candidate;
        }
    }
    step
}

fn range_of(planned: f32, eta: f32, now: f32) -> f32 {
    let j = planned.max(eta).max(now) * 1.22;
    let step = axis_step(planned.max(eta), j);
    let n = (j / step).ceil() * step;
    if n == 0. { step } else { n }
}

fn walk(i: usize, now: f32, live: &[Live; N], rows: &mut [Option<Row>; N]) -> Row {
    if let Some(row) = rows[i] {
        return row;
    }
    let step = &STEPS[i];
    let mut ps: f32 = 0.;
    let mut dep_end = now;
    let mut any = false;
    for dep in step.deps {
        let parent = walk(step_index(dep), now, live, rows);
        if any {
            ps = ps.max(parent.pe);
            dep_end = dep_end.max(parent.ae);
        } else {
            ps = parent.pe;
            dep_end = parent.ae;
            any = true;
        }
    }
    if any {
        ps = ps.max(0.);
        dep_end = dep_end.max(now);
    }
    let pe = ps + step.plan;
    let slot = live[i];
    let status = if slot.end.is_some() {
        Status::Done
    } else if slot.start.is_some() {
        Status::Running
    } else {
        Status::Waiting
    };
    let (as_, ae) = match status {
        Status::Done => (slot.start.unwrap_or(slot.end.unwrap_or(pe) - step.plan), slot.end.unwrap_or(pe)),
        Status::Running => {
            let as_ = slot.start.unwrap_or(0.);
            (as_, now.max(as_ + step.plan))
        }
        Status::Waiting => {
            let as_ = if any { dep_end } else { now };
            (as_, as_ + step.plan)
        }
    };
    let elapsed = match status {
        Status::Done => ae - as_,
        Status::Running => now - as_,
        Status::Waiting => 0.,
    };
    let over = status != Status::Waiting && elapsed - step.plan >= OVER;
    let delta = if status == Status::Done || over { elapsed - step.plan } else { 0. };
    let row = Row {
        status,
        ps,
        pe,
        as_,
        ae,
        elapsed,
        over,
        show_diff: (status == Status::Done || over) && delta.abs() >= OVER,
        delta,
        cost: slot.cost,
    };
    rows[i] = Some(row);
    row
}

fn place(now: f32) -> Scene {
    let live = live_steps(now);
    let mut slots = [None; N];
    for i in 0..N {
        walk(i, now, &live, &mut slots);
    }
    let rows = slots.map(|row| row.expect("step"));
    let planned = rows.iter().map(|row| row.pe).fold(0., f32::max);
    let eta = rows.iter().map(|row| row.ae).fold(0., f32::max);
    let spent = rows.iter().map(|row| row.cost.unwrap_or(0.)).sum::<f32>();
    let budget = STEPS.iter().map(|step| step.plan_cost).sum::<f32>();
    Scene {
        done: rows.iter().all(|row| row.status == Status::Done),
        range: range_of(planned, eta, now),
        rows,
        planned,
        eta,
        spent,
        budget,
    }
}

fn fmt_secs(sec: i64) -> String {
    if sec >= 86_400 {
        format!("{}d {}h", sec / 86_400, (sec % 86_400) / 3_600)
    } else if sec >= 3_600 {
        format!("{}:{:02}:{:02}", sec / 3_600, (sec % 3_600) / 60, sec % 60)
    } else {
        format!("{}:{:02}", sec / 60, sec % 60)
    }
}

pub(crate) fn fmt_ms(ms: f32) -> String {
    fmt_secs((ms.max(0.) / 1_000.).round() as i64)
}

fn diff_body(ms: f32) -> String {
    let t = (ms.abs() / 1_000.).round() as i64;
    if t < 60 { format!("{t}s") } else { fmt_secs(t) }
}

fn fmt_diff(ms: f32) -> String {
    format!("{}{}", if ms < 0. { "\u{2212}" } else { "+" }, diff_body(ms))
}

pub(crate) fn money(v: f32) -> String {
    if v != 0. && v.abs() < 0.005 {
        return format!("{}<$0.01", if v < 0. { "-" } else { "" });
    }
    let cents = (v.abs() * 100.).round() as i64;
    format!("{}${}.{:02}", if v < 0. { "-" } else { "" }, cents / 100, cents % 100)
}

pub(crate) fn verdict(scene: &Scene) -> String {
    let h = scene.eta - scene.planned;
    if h.abs() < OVER {
        return "On plan".into();
    }
    if h > 0. {
        format!("{} {}", fmt_diff(h), if scene.done { "late" } else { "behind" })
    } else {
        format!("{} {}", diff_body(h), if scene.done { "early" } else { "ahead" })
    }
}

pub(crate) fn verdict_state(scene: &Scene) -> &'static str {
    let h = scene.eta - scene.planned;
    if h.abs() < OVER { "on" } else if h > 0. { "late" } else { "early" }
}

pub(crate) fn tag_of(i: usize, row: &Row, focused: bool) -> Tag {
    if row.status == Status::Waiting {
        return Tag {
            time: fmt_ms(STEPS[i].plan),
            diff: None,
            cost: None,
            late: false,
            waiting: true,
        };
    }
    Tag {
        time: fmt_ms(row.elapsed),
        diff: if row.show_diff { Some(fmt_diff(row.delta)) } else { None },
        cost: if focused { row.cost.map(money) } else { None },
        late: row.delta > 0.,
        waiting: false,
    }
}

pub(crate) fn text_px(text: &str) -> f32 {
    text.chars()
        .map(|c| match c {
            ' ' => 3.4,
            ':' | '.' | '\u{2212}' | '+' | '$' => 4.4,
            '1' => 6.2,
            _ => 7.15,
        })
        .sum()
}

pub(crate) fn tag_width(tag: &Tag) -> f32 {
    let mut w = text_px(&tag.time) + 8.;
    if let Some(diff) = &tag.diff {
        w += 5. + text_px(diff) + 8.;
    }
    if let Some(cost) = &tag.cost {
        w += 5. + text_px("·") + 5. + text_px(cost);
    }
    w
}

pub(crate) fn tag_left(t0: f32, t1: f32, width: f32, range: f32) -> f32 {
    let width = width.min(TRACK);
    let right = t1 / range;
    let mut before = right > 0.8;
    let after_space = TRACK - right * TRACK - 3.;
    let before_space = t0 / range * TRACK - 3.;
    if !before && width > after_space && before_space > after_space {
        before = true;
    } else if before && width > before_space && after_space > before_space {
        before = false;
    }
    let room = (TRACK - width).max(0.);
    if before {
        let right_css = (TRACK - t0 / range * TRACK + 3.).clamp(0., room);
        TRACK - right_css - width
    } else {
        (t1 / range * TRACK + 3.).clamp(0., room)
    }
}

pub(crate) fn at(range: f32, t: f32) -> f32 {
    t / range * TRACK
}

pub(crate) fn span_w(start: f32, end: f32, range: f32) -> f32 {
    ((end - start).max(0.) / range * TRACK).max(2.)
}

pub(crate) fn bar_end(row: &Row, now: f32) -> f32 {
    if row.status == Status::Running { now } else { row.ae }
}

pub(crate) fn on_white(color: u32) -> u32 {
    let r = ((color >> 24) & 0xff) as f32;
    let g = ((color >> 16) & 0xff) as f32;
    let b = ((color >> 8) & 0xff) as f32;
    let a = (color & 0xff) as f32 / 255.;
    let mix = |c: f32| -> u32 { (c * a + 255. * (1. - a)).round() as u32 };
    (mix(r) << 24) | (mix(g) << 16) | (mix(b) << 8) | 0xff
}

fn ease_to(shown: &mut f32, hot: &mut bool, target: f32, threshold: f32) {
    let delta = (target - *shown).abs();
    if delta > threshold {
        *hot = true;
    }
    if !*hot || delta < threshold * 0.04 {
        *hot = false;
        *shown = target;
    } else {
        let k = 1. - (-TICK / 110.).exp();
        *shown += (target - *shown) * k;
    }
}



pub(crate) fn glow_pulse(motion: f32) -> f32 {
    let t = (motion / 1_100.).rem_euclid(2.);
    let u = if t <= 1. { t } else { 2. - t };
    0.45 + 0.55 * bez(u, 0.42, 0., 0.58, 1.)
}

pub(crate) fn depends(a: usize, b: usize) -> bool {
    STEPS[a].deps.contains(&STEPS[b].id)
}

fn blend_ink(toward_over: bool, age: f32) -> u32 {
    let t = fade(age, 300.);
    let (from, to) = if toward_over { (INK, OVER_INK) } else { (OVER_INK, INK) };
    let channel = |shift: u32| -> u32 {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;
        (a + (b - a) * t).round() as u32
    };
    (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

pub(super) struct PlanVsActualState {
    pub(super) auto: bool,
    sim: f32,
    pub(crate) motion: f32,
    pub(crate) focus: Option<usize>,
    pub(crate) focus_at: f32,
    as_s: [f32; N],
    ae_s: [f32; N],
    hot_as: [bool; N],
    hot_ae: [bool; N],
    eta_s: f32,
    hot_eta: bool,
    range_from: f32,
    range_to: f32,
    range_at: f32,
    status: [Status; N],
    pub(crate) pop_at: [f32; N],
    wait_on: [bool; N],
    pub(crate) wait_at: [f32; N],
    over_on: [bool; N],
    pub(crate) over_at: [f32; N],
    diff_on: [bool; N],
    pub(crate) diff_at: [f32; N],
    pub(crate) gap_on: bool,
    pub(crate) gap_at: f32,
    pub(crate) tick_on: [bool; 8],
    pub(crate) tick_at: [f32; 8],
    hold_over: bool,
    shade_from: [f32; N],
    shade_to: [f32; N],
    shade_at: [f32; N],
    time_over: bool,
    time_at: f32,
    cost_over: bool,
    cost_at: f32,
}

impl PlanVsActualState {
    pub(super) fn new() -> Self {
        let scene = place(0.);
        let mut state = Self {
            auto: true,
            sim: 0.,
            motion: 0.,
            focus: None,
            focus_at: 0.,
            as_s: [0.; N],
            ae_s: [0.; N],
            hot_as: [false; N],
            hot_ae: [false; N],
            eta_s: scene.eta,
            hot_eta: false,
            range_from: scene.range,
            range_to: scene.range,
            range_at: 0.,
            status: [Status::Waiting; N],
            pop_at: [0.; N],
            wait_on: [false; N],
            wait_at: [0.; N],
            over_on: [false; N],
            over_at: [0.; N],
            diff_on: [false; N],
            diff_at: [0.; N],
            gap_on: false,
            gap_at: 0.,
            tick_on: [false; 8],
            tick_at: [0.; 8],
            hold_over: false,
            shade_from: [1.; N],
            shade_to: [1.; N],
            shade_at: [0.; N],
            time_over: false,
            time_at: -300.,
            cost_over: scene.budget > 0. && scene.spent > scene.budget,
            cost_at: -300.,
        };
        for i in 0..N {
            state.as_s[i] = scene.rows[i].as_;
            state.ae_s[i] = scene.rows[i].ae;
            state.status[i] = scene.rows[i].status;
            state.wait_on[i] = scene.rows[i].status == Status::Waiting;
        }
        for i in 0..8 {
            let on = 30_000. * (i as f32 + 1.) < scene.range;
            state.tick_on[i] = on;
        }
        state
    }

    pub(super) fn tick(&mut self) {
        self.motion += TICK;
        if self.auto {
            // The frame that passes the hold still paints the finish. The next
            // sample starts one tick in, the way the demo resets its origin.
            if self.hold_over {
                self.sim = STEP_MS;
                self.hold_over = false;
            } else {
                self.sim += STEP_MS;
                if self.sim > run_end() + HOLD {
                    self.hold_over = true;
                }
            }
        }
        self.relax();
    }

    pub(crate) fn now(&self) -> f32 {
        self.sim.min(run_end())
    }

    fn shown_range(&self) -> f32 {
        let t = ((self.motion - self.range_at) / 700.).clamp(0., 1.);
        if t >= 1. {
            self.range_to
        } else {
            self.range_from + (self.range_to - self.range_from) * ease_pvac(t)
        }
    }

    fn relax(&mut self) {
        let scene = place(self.now());
        let threshold = scene.range * 0.012;
        for i in 0..N {
            ease_to(&mut self.as_s[i], &mut self.hot_as[i], scene.rows[i].as_, threshold);
            ease_to(&mut self.ae_s[i], &mut self.hot_ae[i], scene.rows[i].ae, threshold);
            if self.status[i] != scene.rows[i].status {
                self.status[i] = scene.rows[i].status;
                self.pop_at[i] = self.motion;
            }
            let waiting = scene.rows[i].status == Status::Waiting;
            if waiting && !self.wait_on[i] {
                self.wait_at[i] = self.motion;
            }
            self.wait_on[i] = waiting;
            if scene.rows[i].over && !self.over_on[i] {
                self.over_at[i] = self.motion;
            }
            self.over_on[i] = scene.rows[i].over;
            if scene.rows[i].show_diff && !self.diff_on[i] {
                self.diff_at[i] = self.motion;
            }
            self.diff_on[i] = scene.rows[i].show_diff;
        }
        ease_to(&mut self.eta_s, &mut self.hot_eta, scene.eta, threshold);
        if (scene.range - self.range_to).abs() > 1. {
            self.range_from = self.shown_range();
            self.range_to = scene.range;
            self.range_at = self.motion;
        }
        let gap = (scene.eta - scene.planned).abs() >= OVER;
        if gap && !self.gap_on {
            self.gap_at = self.motion;
        }
        self.gap_on = gap;
        for i in 0..8 {
            let on = 30_000. * (i as f32 + 1.) < scene.range;
            if on && !self.tick_on[i] {
                self.tick_at[i] = self.motion;
            }
            self.tick_on[i] = on;
        }
        let time_over = !scene.done && self.now() > scene.planned;
        if time_over != self.time_over {
            self.time_over = time_over;
            self.time_at = self.motion;
        }
        let cost_over = scene.budget > 0. && scene.spent > scene.budget;
        if cost_over != self.cost_over {
            self.cost_over = cost_over;
            self.cost_at = self.motion;
        }
    }

    pub(crate) fn present(&self) -> Present {
        let mut scene = place(self.now());
        for i in 0..N {
            if scene.rows[i].status == Status::Waiting {
                scene.rows[i].as_ = self.as_s[i];
                scene.rows[i].ae = self.ae_s[i];
            }
        }
        Present { eta_line: self.eta_s, range: self.shown_range().max(1.), scene }
    }

    pub(crate) fn point(&mut self, index: usize, on: bool) {
        let changed = if on {
            if self.focus != Some(index) {
                self.focus = Some(index);
                self.focus_at = self.motion;
                true
            } else {
                false
            }
        } else if self.focus == Some(index) {
            self.focus = None;
            true
        } else {
            false
        };
        if changed {
            self.retarget_shade();
        }
    }

    pub(crate) fn shade(&self, index: usize) -> f32 {
        let t = fade(self.motion - self.shade_at[index], 200.);
        self.shade_from[index] + (self.shade_to[index] - self.shade_from[index]) * t
    }

    pub(crate) fn time_ink(&self) -> u32 {
        blend_ink(self.time_over, self.motion - self.time_at)
    }

    pub(crate) fn cost_ink(&self) -> u32 {
        blend_ink(self.cost_over, self.motion - self.cost_at)
    }

    fn retarget_shade(&mut self) {
        for i in 0..N {
            let lit = self.focus.is_none_or(|focus| focus == i || depends(focus, i) || depends(i, focus));
            let target = if self.focus.is_none() || lit { 1. } else { 0.45 };
            if (target - self.shade_to[i]).abs() < 0.001 {
                continue;
            }
            let t = fade(self.motion - self.shade_at[i], 200.);
            self.shade_from[i] = self.shade_from[i] + (self.shade_to[i] - self.shade_from[i]) * t;
            self.shade_to[i] = target;
            self.shade_at[i] = self.motion;
        }
    }

    pub(crate) fn pause(&mut self) {
        self.auto = false;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: f32) -> Scene {
        place(ms)
    }

    #[test]
    fn schedule_and_copy_follow_the_demo() {
        assert_eq!(run_end(), 212_000.);
        let start = at(0.);
        assert_eq!(verdict(&start), "On plan");
        assert_eq!(fmt_ms(0.), "0:00");
        assert_eq!(fmt_ms(start.planned), "2:55");
        assert_eq!(money(start.spent), "$0.00");
        assert_eq!(money(start.budget), "$1.03");
        assert_eq!(start.range, 240_000.);
        assert_eq!(start.rows[0].status, Status::Running);
        assert_eq!(tag_of(1, &start.rows[1], false).time, "0:40");

        let early = at(16_000.);
        assert_eq!(verdict(&early), "4s ahead");
        assert_eq!(tag_of(0, &early.rows[0], false).diff.as_deref(), Some("−4s"));

        let late = at(102_000.);
        assert_eq!(verdict(&late), "+22s behind");
        assert_eq!(late.range, 270_000.);
        assert_eq!(tag_of(2, &late.rows[2], false).time, "1:25");
        assert_eq!(tag_of(2, &late.rows[2], false).diff.as_deref(), Some("+25s"));

        let done = at(212_000.);
        assert_eq!(verdict(&done), "+37s late");
        assert_eq!(fmt_ms(done.eta), "3:32");
        assert!(done.done);
        assert_eq!(money(done.spent), "$1.30");
        assert!(tag_of(6, &done.rows[6], false).diff.is_none());
        assert_eq!(tag_of(6, &done.rows[6], false).time, "0:14");
    }

    #[test]
    fn clock_holds_then_loops_and_a_click_stops_the_script() {
        let mut state = PlanVsActualState::new();
        for _ in 0..424 {
            state.tick();
        }
        assert_eq!(state.now(), 212_000.);
        for _ in 0..80 {
            state.tick();
        }
        assert_eq!(state.now(), 212_000.);
        state.tick();
        assert_eq!(state.now(), 212_000.);
        state.tick();
        assert_eq!(state.now(), 500.);

        let mut state = PlanVsActualState::new();
        for _ in 0..32 {
            state.tick();
        }
        assert_eq!(state.now(), 16_000.);
        let mid = state.as_s[1];
        assert!(mid > 16_000. && mid < 20_000., "{mid}");
        let motion = state.motion;
        state.pause();
        state.tick();
        assert_eq!(state.now(), 16_000.);
        assert!(state.motion > motion);
        assert!(state.as_s[1] < mid - 100.);
    }
}
