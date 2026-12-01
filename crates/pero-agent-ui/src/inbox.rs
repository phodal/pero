//! Agent Inbox, matching the affectUI Clean and Default previews.
//!
//! The board is 860px, the docs frame. Each director delay starts when the
//! previous step fires. From a fresh board the waiting card opens at 700ms,
//! Approve lands at 3300ms, the card stays in Needs until it slides to Running
//! at 4200ms, it collapses at 4700ms, "Migrated 48,210 rows" appears at 7500ms,
//! the card slides to Done at 8400ms, and the board remounts at 11700ms.

macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
use std::cell::Cell;
use std::f32::consts::TAU;
use std::sync::Arc;
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::gallery::Gallery;
use super::lanes::Look;

const TICK_MS: u32 = 50;
const OPEN_MS: u32 = 700;
const APPROVE_MS: u32 = 2_600;
const COLLAPSE_MS: u32 = 1_400;
const RESET_MS: u32 = 7_000;
const FINISH_MS: u32 = 4_200;
const LANE_MS: u32 = 900;
const FOLD_MS: f32 = 460.;
const POP_MS: f32 = 360.;
const FLY_MS: f32 = 560.;
const FADE_MS: f32 = 320.;
const TINT_MS: f32 = 300.;
const SPIN_MS: u32 = 900;
const MINUTE: i64 = 60_000;
const BOARD_W: f32 = 860.;
const GAPS: [u32; 4] = [OPEN_MS, APPROVE_MS, COLLAPSE_MS, RESET_MS];
const EASE_CLEAN: [f32; 4] = [0.32, 0.72, 0.24, 1.];
const EASE_DEFAULT: [f32; 4] = [0.22, 1., 0.36, 1.];
const EASE_CSS: [f32; 4] = [0.25, 0.1, 0.25, 1.];
const EASE_FLY: [f32; 4] = [0.32, 0.72, 0.24, 1.];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status { Waiting = 0, Running = 1, Done = 2, Failed = 3 }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lane { Needs = 0, Running = 1, Done = 2 }
#[derive(Clone, Copy)]
enum Press { Approve, Reject, Retry, Open }
#[derive(Clone, Copy)]
enum Mark { Spark, Spin, Wait, Done, Fail, Search, Wrench, Board, List }

#[derive(Clone, Copy)]
struct Fold { from: f32, to: f32, op_from: f32, op_to: f32, at: u32 }
impl Fold {
    fn shut() -> Self { Self { from: 0., to: 0., op_from: 0., op_to: 0., at: 0 } }
}

struct Glide {
    hx: Cell<f32>, hy: Cell<f32>, dx: Cell<f32>, dy: Cell<f32>, at: Cell<u32>, on: Cell<bool>,
}
impl Glide {
    fn new() -> Self {
        Self { hx: Cell::new(0.), hy: Cell::new(0.), dx: Cell::new(0.), dy: Cell::new(0.), at: Cell::new(0), on: Cell::new(false) }
    }
}

struct Task {
    id: &'static str, title: &'static str, description: &'static str, agent: &'static str,
    status: Status, lane: Lane, lane_due: Option<u32>, tools: u32, sources: u32,
    live: bool, started: i64, elapsed: u32, steps: [(&'static str, &'static str); 8], step_n: u8,
    tint: Status, tint_at: u32, finish_at: Option<u32>, retry: bool,
}
impl Task {
    fn push(&mut self, label: &'static str) {
        let n = self.step_n as usize;
        if n < self.steps.len() {
            self.steps[n] = (label, "now");
            self.step_n += 1;
        }
    }
    fn retarget(&mut self, status: Status, now: u32) {
        if self.status != status {
            self.tint = self.status;
            self.tint_at = now;
            self.status = status;
        }
        let lane = lane_of(status);
        self.lane_due = (self.lane != lane).then_some(now.saturating_add(LANE_MS));
    }
    fn millis(&self, now: u32) -> i64 {
        if self.live && matches!(self.status, Status::Waiting | Status::Running) { now as i64 - self.started } else { self.elapsed as i64 }
    }
}

#[derive(Clone, Copy)]
struct Skin {
    clean: bool, ink: Hsla, text: Hsla, muted: Hsla, faint: Hsla, line: Hsla, card: Hsla,
    lane: Hsla, tray: Hsla, chip: Hsla, track: Hsla, blue: Hsla, amber: Hsla, green: Hsla, red: Hsla, white: Hsla,
}
#[derive(Clone, Copy)]
struct Geo {
    clean: bool, list: bool, col: f32, lane_gap: f32, card_gap: f32, head: f32, pad: f32,
    card_w: f32, narrow: bool, desc_w: f32, step_w: f32,
}

pub(super) struct InboxState {
    auto: bool, now: u32, list: bool, open: Option<&'static str>, script: u8, script_at: u32,
    tasks: [Task; 5], folds: [Fold; 5],
    ready: Cell<bool>, sig: Cell<u16>, clean_bit: Cell<bool>, glide: [Glide; 5],
}

impl InboxState {
    pub(super) fn new() -> Self {
        Self {
            auto: true, now: 0, list: false, open: None, script: 0, script_at: OPEN_MS,
            tasks: seed(), folds: [Fold::shut(); 5],
            ready: Cell::new(false), sig: Cell::new(0), clean_bit: Cell::new(false),
            glide: std::array::from_fn(|_| Glide::new()),
        }
    }
    pub(super) fn tick(&mut self) {
        self.now = self.now.saturating_add(TICK_MS);
        self.sync_lanes();
        self.finish_jobs();
        if !self.auto || self.now < self.script_at { return; }
        match self.script {
            0 => self.open_waiting(),
            1 => self.press_primary(),
            2 => self.collapse_open(),
            _ => { *self = Self::new(); return; }
        }
        self.script += 1;
        self.script_at = self.now.saturating_add(GAPS[self.script as usize]);
    }
    fn sync_lanes(&mut self) {
        let now = self.now;
        for task in &mut self.tasks {
            let Some(at) = task.lane_due else { continue };
            if now >= at { task.lane = lane_of(task.status); task.lane_due = None; }
        }
    }
    fn finish_jobs(&mut self) {
        let now = self.now;
        for task in &mut self.tasks {
            let Some(at) = task.finish_at else { continue };
            if now < at { continue; }
            let retry = task.retry;
            task.finish_at = None;
            task.live = false;
            if retry {
                task.elapsed = FINISH_MS;
                task.push("Merged 1,312 duplicates");
            } else {
                task.elapsed = 408_000;
                task.tools = 17;
                task.push("Migrated 48,210 rows");
            }
            task.retarget(Status::Done, now);
        }
    }
    fn open_waiting(&mut self) {
        if let Some(id) = self.tasks.iter().find(|task| task.status == Status::Waiting).map(|task| task.id) { self.toggle(id); }
    }
    fn press_primary(&mut self) {
        let Some(id) = self.open else { return };
        let Some(status) = self.tasks.iter().find(|task| task.id == id).map(|task| task.status) else { return };
        match status { Status::Waiting => self.approve(id), Status::Failed => self.retry(id), _ => {} }
    }
    fn collapse_open(&mut self) { if let Some(id) = self.open { self.toggle(id); } }
    fn user_toggle(&mut self, id: &'static str) { self.auto = false; self.toggle(id); }
    fn user_press(&mut self, id: &'static str, press: Press) {
        self.auto = false;
        match press { Press::Approve => self.approve(id), Press::Reject => self.reject(id), Press::Retry => self.retry(id), Press::Open => {} }
    }
    fn user_view(&mut self, list: bool) { self.auto = false; self.list = list; }
    fn toggle(&mut self, id: &'static str) {
        if self.idx(id).is_none() { return; }
        let closing = self.open == Some(id);
        if let Some(prev) = self.open { if prev != id { self.aim(prev, 0.); } }
        self.open = if closing { None } else { Some(id) };
        self.aim(id, if closing { 0. } else { 1. });
    }
    fn aim(&mut self, id: &'static str, to: f32) {
        let Some(i) = self.idx(id) else { return };
        let now = self.now;
        let h = sample_h(self.folds[i], now, self.clean_bit.get());
        let o = sample_o(self.folds[i], now);
        self.folds[i] = Fold { from: h, to, op_from: o, op_to: to, at: now };
    }
    fn approve(&mut self, id: &'static str) {
        let Some(i) = self.idx(id) else { return };
        let now = self.now;
        let task = &mut self.tasks[i];
        task.live = true;
        task.started = now as i64 - 6 * MINUTE;
        task.finish_at = Some(now.saturating_add(FINISH_MS));
        task.retry = false;
        task.push("Approved by you – running on production");
        task.retarget(Status::Running, now);
    }
    fn reject(&mut self, id: &'static str) {
        let Some(i) = self.idx(id) else { return };
        let now = self.now;
        let task = &mut self.tasks[i];
        task.finish_at = None;
        task.live = false;
        task.elapsed = (6 * MINUTE) as u32;
        task.push("Rejected by you");
        task.retarget(Status::Failed, now);
    }
    fn retry(&mut self, id: &'static str) {
        let Some(i) = self.idx(id) else { return };
        let now = self.now;
        let task = &mut self.tasks[i];
        task.live = true;
        task.started = now as i64;
        task.finish_at = Some(now.saturating_add(FINISH_MS));
        task.retry = true;
        task.push("Retrying with a slower pace");
        task.retarget(Status::Running, now);
    }
    fn idx(&self, id: &str) -> Option<usize> { self.tasks.iter().position(|task| task.id == id) }
}

fn seed() -> [Task; 5] {
    fn task(id: &'static str, title: &'static str, description: &'static str, agent: &'static str, status: Status, live: bool, started: i64, elapsed: u32, tools: u32, sources: u32, steps: &[(&'static str, &'static str)]) -> Task {
        let mut stored = [("", ""); 8];
        let n = steps.len().min(stored.len());
        stored[..n].copy_from_slice(&steps[..n]);
        Task { id, title, description, agent, status, lane: lane_of(status), lane_due: None, tools, sources, live, started, elapsed, steps: stored, step_n: n as u8, tint: status, tint_at: 0, finish_at: None, retry: false }
    }
    [
        task("migrate", "Migrate users table", "Split users into accounts and profiles on Postgres 17. The dry run on staging passed.", "Opus 5.5", Status::Waiting, true, -(6 * MINUTE + 12_000), 0, 14, 9, &[("Read schema and 14 migrations", "6m ago"), ("Wrote migration 0042_split_users", "4m ago"), ("Dry run on staging – no errors", "2m ago"), ("Wants to run it on production", "1m ago")]),
        task("crm", "Clean up CRM contacts", "Matched 1,312 likely duplicates, then the merge hit the API rate limit.", "Haiku 5.5", Status::Failed, false, 0, 161_000, 6, 2, &[("Loaded 18,240 contacts", "9m ago"), ("Matched 1,312 likely duplicates", "8m ago"), ("Merge stopped – API rate limit (429)", "7m ago")]),
        task("review", "Review PR #482", "Billing webhooks: reading the diff and the test run, writing comments.", "Sonnet 5.5", Status::Running, true, -(3 * MINUTE + 40_000), 0, 21, 12, &[("Read 12 changed files", "2m ago"), ("Ran the test suite – 214 passed", "1m ago"), ("Writing review comments", "now")]),
        task("notes", "Release notes v2.4", "Grouping 23 merged pull requests into features and fixes.", "Sonnet 5.5", Status::Running, true, -(MINUTE + 18_000), 0, 5, 23, &[("Collected 23 merged pull requests", "1m ago"), ("Drafting the highlights", "now")]),
        task("digest", "Weekly metrics digest", "Pulled numbers from three dashboards and posted the summary to #metrics.", "Haiku 5.5", Status::Done, false, 0, 252_000, 8, 3, &[("Pulled numbers from 3 dashboards", "22m ago"), ("Posted to #metrics", "18m ago")]),
    ]
}

fn lane_of(status: Status) -> Lane {
    match status { Status::Waiting | Status::Failed => Lane::Needs, Status::Running => Lane::Running, Status::Done => Lane::Done }
}
fn lane_name(lane: Lane) -> &'static str {
    match lane { Lane::Needs => "Needs you", Lane::Running => "Running", Lane::Done => "Done" }
}
fn timed(task: &Task) -> bool { task.status != Status::Failed && (task.status != Status::Done || task.elapsed > 0 || task.live) }
fn word(status: Status, timed: bool) -> &'static str {
    match status {
        Status::Done if timed => "Done in",
        Status::Done => "Done",
        Status::Failed => "Failed",
        Status::Waiting => "Waiting for you ·",
        Status::Running => "Running ·",
    }
}
fn show_word(status: Status, timed: bool, geo: &Geo) -> bool {
    if !geo.narrow { return true; }
    if geo.clean { !(timed && matches!(status, Status::Running | Status::Done)) } else { status == Status::Failed || !timed }
}
fn clock(ms: i64) -> String {
    if ms < 0 { return "—".into(); }
    let t = ms / 1000;
    if t < 60 { return format!("{t}s"); }
    let minutes = t / 60;
    if minutes < 60 { return format!("{minutes}m {:02}s", t % 60); }
    let hours = minutes / 60;
    if hours < 24 { return format!("{hours}h {:02}m", minutes % 60); }
    format!("{}d {}h", hours / 24, hours % 24)
}
fn bez(t: f32, e: [f32; 4]) -> f32 {
    let t = t.clamp(0., 1.);
    let (x1, y1, x2, y2) = (e[0], e[1], e[2], e[3]);
    let mut u = t;
    for _ in 0..5 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 { break; }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}
fn ease(clean: bool) -> [f32; 4] { if clean { EASE_CLEAN } else { EASE_DEFAULT } }
fn sample_h(fold: Fold, now: u32, clean: bool) -> f32 {
    let elapsed = now.saturating_sub(fold.at) as f32;
    if elapsed >= FOLD_MS { return fold.to; }
    fold.from + (fold.to - fold.from) * bez(elapsed / FOLD_MS, ease(clean))
}
fn sample_o(fold: Fold, now: u32) -> f32 {
    let elapsed = now.saturating_sub(fold.at);
    let opening = fold.op_to >= fold.op_from;
    let (delay, dur) = if opening { (100, 320) } else { (0, 240) };
    if elapsed <= delay { return fold.op_from; }
    let gone = elapsed - delay;
    if gone >= dur { return fold.op_to; }
    fold.op_from + (fold.op_to - fold.op_from) * bez(gone as f32 / dur as f32, EASE_CSS)
}
fn pop_of(now: u32, clean: bool) -> f32 { bez((now as f32 / POP_MS).clamp(0., 1.), ease(clean)) }
fn hue(color: u32) -> Hsla { rgba(color).into() }
fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    if t <= 0. { return a; }
    if t >= 1. { return b; }
    let a = Rgba::from(a);
    let b = Rgba::from(b);
    Hsla::from(Rgba { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: a.a + (b.a - a.a) * t })
}
fn nums() -> FontFeatures { FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(x), px(y), color).blur_radius(px(blur)).spread_radius(px(spread))
}
fn shadows(sk: Skin, lift: bool, tab: bool) -> Vec<BoxShadow> {
    let (a, b) = if tab {
        if sk.clean { (shade(0., 1., 2., 0., hue(0xa651f014)), shade(0., 0., 0., 1., hue(0xa651f00a))) }
        else { (shade(0., 1., 2., 0., hue(0x00000014)), shade(0., 0., 0., 1., hue(0x0000000a))) }
    } else if lift {
        if sk.clean { (shade(0., 0., 0., 1., hue(0xdcdce1ff)), shade(0., 4., 14., -6., hue(0xa651f01f))) }
        else { (shade(0., 0., 0., 1., hue(0xe0e0e0ff)), shade(0., 6., 16., -8., hue(0x00000024))) }
    } else if sk.clean { (shade(0., 0., 0., 1., sk.line), shade(0., 1., 2., 0., hue(0xa651f00a))) }
    else { (shade(0., 0., 0., 1., sk.line), shade(0., 1., 2., 0., hue(0x0000000a))) };
    vec![a, b]
}
fn skin(clean: bool) -> Skin {
    Skin {
        clean, ink: hue(if clean { 0x1c1c1fff } else { 0x171717ff }), text: hue(if clean { 0x55555cff } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x8e8e96ff } else { 0x8a8a8aff }), faint: hue(if clean { 0xb4b4bbff } else { 0xb8b8b8ff }),
        line: hue(if clean { 0xe9e9ecff } else { 0xecececff }), card: hue(0xffffffff), lane: hue(if clean { 0xf4f4f5ff } else { 0x00000000 }),
        tray: hue(0xf0f0f0ff), chip: hue(if clean { 0xf4f4f5ff } else { 0xf5f5f5ff }), track: hue(0xe6e6e6ff),
        blue: hue(0x4fb0feff), amber: hue(0xe8b000ff), green: hue(0x1e8a4fff), red: hue(0xf04438ff), white: hue(0xffffffff),
    }
}
fn geo(clean: bool, list: bool) -> Geo {
    let lanes_w = if clean { BOARD_W } else { BOARD_W - 8. };
    let lane_gap = if list || clean { 8. } else { 4. };
    let pad = if clean { 4. } else { 0. };
    let col = if list { lanes_w } else { (lanes_w - lane_gap * 2.) / 3. };
    let card_w = if clean { col - pad * 2. } else { col };
    let (inset_l, inset_r) = if clean { (12., 14.) } else { (14., 14.) };
    let content = card_w - inset_l - inset_r;
    let narrow = content < 300.;
    Geo {
        clean, list, col, lane_gap, card_gap: if clean { 6. } else { 4. }, head: if clean { 34. } else { 32. }, pad, card_w, narrow,
        desc_w: if narrow { content } else { content - 26. }, step_w: if clean { card_w - 38. } else { card_w - 42. },
    }
}
fn em(ch: char) -> f32 {
    const W: [u16; 95] = [281,288,466,633,642,982,644,300,365,365,501,662,288,460,288,360,631,407,610,618,646,608,620,566,619,620,288,302,662,662,662,511,966,690,654,730,722,601,590,746,743,269,571,672,565,903,753,765,639,765,644,642,646,744,690,985,682,679,629,365,360,365,471,456,323,562,612,571,612,583,370,613,591,242,242,549,242,876,591,600,612,612,376,528,327,591,562,818,546,562,552,426,333,426,662];
    let v = match ch as u32 { 32..=126 => W[(ch as usize) - 32], 0x2013 | 0x2014 => 500, 0x00B7 => 288, _ => 560 };
    v as f32 * 0.001
}
fn text_w(text: &str, size: f32) -> f32 { text.chars().map(|ch| em(ch) * size).sum() }
fn lines_of(text: &str, width: f32, size: f32) -> u32 {
    let width = width.max(8.);
    if text.is_empty() { return 1; }
    let mut count = 1u32;
    let mut cur = 0f32;
    for word in text.split(' ') {
        let wide: f32 = word.chars().map(|ch| em(ch) * size).sum();
        if wide > width {
            if cur > 0. { count += 1; cur = 0.; }
            for ch in word.chars() {
                let cw = em(ch) * size;
                if cur > 0. && cur + cw > width { count += 1; cur = cw; } else { cur += cw; }
            }
            continue;
        }
        let gap = if cur == 0. { 0. } else { em(' ') * size };
        if cur > 0. && cur + gap + wide > width { count += 1; cur = wide; } else { cur += gap + wide; }
    }
    count
}
fn spark_color(status: Status, sk: Skin) -> Hsla {
    match status { Status::Waiting => sk.amber, Status::Running => sk.blue, Status::Done => sk.green, Status::Failed => sk.red }
}
fn spark_now(task: &Task, sk: Skin, now: u32) -> Hsla {
    let t = bez((now.saturating_sub(task.tint_at) as f32 / TINT_MS).clamp(0., 1.), EASE_CSS);
    mix(spark_color(task.tint, sk), spark_color(task.status, sk), t)
}
fn lane_spark(lane: Lane, sk: Skin) -> Hsla {
    if sk.clean { return sk.blue.opacity(0.7); }
    match lane { Lane::Needs => sk.amber, Lane::Running => sk.blue, Lane::Done => sk.green }
}
fn pill_colors(status: Status, sk: Skin) -> (Hsla, Hsla) {
    if sk.clean { return (hue(0x00000000), sk.text); }
    match status {
        Status::Running => (hue(0xeaf1ffff), hue(0x2456d6ff)), Status::Waiting => (hue(0xfff1e0ff), hue(0xb25e00ff)),
        Status::Done => (hue(0xe6f6edff), hue(0x1e8a4fff)), Status::Failed => (hue(0xfdeceaff), hue(0xc4320aff)),
    }
}
fn icon_color(status: Status, sk: Skin) -> Hsla { if sk.clean { spark_color(status, sk) } else { pill_colors(status, sk).1 } }
fn sig_of(state: &InboxState) -> u16 {
    let mut sig = u16::from(state.list);
    for (i, task) in state.tasks.iter().enumerate() { sig |= (task.lane as u16) << (2 + i * 2); }
    sig
}
fn foot_h(task: &Task, geo: &Geo) -> f32 {
    if geo.clean && geo.narrow && task.status == Status::Waiting { 42. } else if geo.clean { 20. } else { 24. }
}
fn desc_lines(task: &Task, geo: &Geo, open: bool) -> u32 {
    let n = lines_of(task.description, geo.desc_w, 13.);
    if open { n.max(1) } else { n.clamp(1, 2) }
}
fn fold_full(task: &Task, geo: &Geo) -> f32 {
    let size = if geo.clean { 12.5 } else { 13. };
    let gap = if geo.clean { 5. } else { 6. };
    let start = (task.step_n as usize).saturating_sub(4);
    let mut body = 0.;
    let mut count = 0u32;
    for i in start..task.step_n as usize {
        let time_w = text_w(task.steps[i].1, size).min(geo.step_w * 0.45);
        let label_w = (geo.step_w - 10. - time_w).max(8.);
        if count > 0 { body += gap; }
        body += 18. * lines_of(task.steps[i].0, label_w, size) as f32;
        count += 1;
    }
    let steps = if count == 0 { 0. } else { (if geo.clean { 6. } else { 8. }) + body };
    let agent = if task.agent.is_empty() { 0. } else { 20. };
    let pad = if geo.clean { 10. + 12. } else { 12. + 14. };
    1. + pad + agent + steps + (if geo.clean { 10. } else { 12. }) + (if geo.clean { 28. } else { 32. })
}
fn fold_box(fold: Fold, now: u32, full: f32, clean: bool) -> (f32, f32, bool) {
    let h = sample_h(fold, now, clean);
    let o = sample_o(fold, now);
    if h <= 0.01 && o <= 0.01 { return (0., 0., true); }
    if h >= 0.999 { (full, o, false) } else { (full * h.max(0.), o, true) }
}
fn card_h(state: &InboxState, index: usize, geo: &Geo) -> f32 {
    let task = &state.tasks[index];
    let open = state.open == Some(task.id);
    let (pt, pb, gap, foot_mt) = if geo.clean { (12., 12., 6., 4.) } else { (14., 12., 6., 6.) };
    let main = pt + 20. + gap + desc_lines(task, geo, open) as f32 * 19. + gap + foot_mt + foot_h(task, geo) + pb;
    let (fold_h, _, _) = fold_box(state.folds[index], state.now, fold_full(task, geo), geo.clean);
    main + fold_h
}
fn spots(state: &InboxState, geo: &Geo) -> [(f32, f32); 5] {
    let mut pos = [(0., 0.); 5];
    let mut cursor = 0.;
    for lane_i in 0..3u8 {
        let mut ids = [0usize; 5];
        let mut n = 0;
        for i in 0..5 { if state.tasks[i].lane as u8 == lane_i { ids[n] = i; n += 1; } }
        let x0 = if geo.list { geo.pad } else { lane_i as f32 * (geo.col + geo.lane_gap) + geo.pad };
        let y0 = if geo.list { cursor + geo.pad + geo.head } else { geo.pad + geo.head };
        if n == 0 {
            if geo.list { cursor = y0 + 58. + geo.pad + geo.lane_gap; }
            continue;
        }
        let mut y = y0;
        for k in 0..n {
            pos[ids[k]] = (x0, y);
            y += card_h(state, ids[k], geo);
            if k + 1 != n { y += geo.card_gap; }
        }
        if geo.list { cursor = y + geo.pad + geo.lane_gap; }
    }
    pos
}
fn glide(state: &InboxState, geo: &Geo) -> [(f32, f32); 5] {
    if state.clean_bit.get() != geo.clean {
        state.clean_bit.set(geo.clean);
        state.ready.set(false);
        for slide in &state.glide { slide.on.set(false); }
    }
    let pos = spots(state, geo);
    let mut out = [(0., 0.); 5];
    if !state.ready.get() {
        state.ready.set(true);
        state.sig.set(sig_of(state));
        for (i, slide) in state.glide.iter().enumerate() { slide.hx.set(pos[i].0); slide.hy.set(pos[i].1); }
        return out;
    }
    let sig = sig_of(state);
    let changed = state.sig.get() != sig;
    if changed { state.sig.set(sig); }
    let now = state.now;
    for (i, slide) in state.glide.iter().enumerate() {
        if changed {
            let (vx, vy) = if slide.on.get() {
                let t = (now.saturating_sub(slide.at.get()) as f32 / FLY_MS).clamp(0., 1.);
                let k = 1. - bez(t, EASE_FLY);
                (slide.hx.get() + slide.dx.get() * k, slide.hy.get() + slide.dy.get() * k)
            } else { (slide.hx.get(), slide.hy.get()) };
            slide.dx.set(vx - pos[i].0);
            slide.dy.set(vy - pos[i].1);
            slide.at.set(now);
            slide.on.set(slide.dx.get().abs() > 0.5 || slide.dy.get().abs() > 0.5);
        }
        if slide.on.get() {
            let t = (now.saturating_sub(slide.at.get()) as f32 / FLY_MS).clamp(0., 1.);
            let k = 1. - bez(t, EASE_FLY);
            if t >= 1. { slide.on.set(false); } else { out[i] = (slide.dx.get() * k, slide.dy.get() * k); }
        }
        slide.hx.set(pos[i].0);
        slide.hy.set(pos[i].1);
    }
    out
}

pub(super) fn inbox_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = gallery.look == Look::Clean;
    let sk = skin(clean);
    let state = &gallery.inbox;
    let frame = geo(clean, state.list);
    let off = glide(state, &frame);
    let fade = 0.4 + 0.6 * bez((state.now as f32 / FADE_MS).clamp(0., 1.), EASE_CSS);
    let mut columns = Vec::new();
    for lane in [Lane::Needs, Lane::Running, Lane::Done] { columns.push(column(lane, state, &frame, &off, sk, cx)); }
    let mut lanes = div().w_full().flex().items_start().opacity(fade).gap(px(frame.lane_gap));
    lanes = if state.list { lanes.flex_col() } else { lanes };
    div().w(px(BOARD_W)).flex().flex_col().font_family("Inter").text_size(px(if clean { 13. } else { 14. })).line_height(px(20.)).text_color(sk.text)
        .when(!clean, |el| el.p(px(4.)).rounded(px(20.)).bg(sk.tray))
        .child(bar(state.list, sk, cx))
        .child(lanes.children(columns))
        .into_any_element()
}
fn bar(list: bool, sk: Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let mut head = div().w_full().flex().items_center().justify_between().gap(px(12.));
    head = if sk.clean { head.mb(px(12.)).px(px(2.)) } else { head.pt(px(8.)).pr(px(8.)).pb(px(10.)).pl(px(14.)) };
    head.child(heading(sk)).child(views(list, sk, cx))
}
fn heading(sk: Skin) -> impl IntoElement {
    div().flex().items_center().gap(px(if sk.clean { 10. } else { 8. })).min_w(px(0.)).text_size(px(14.))
        .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }).text_color(sk.ink).whitespace_nowrap()
        .child(div().font_weight(if sk.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM }).text_color(sk.muted).child("Agents"))
        .child(div().font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::NORMAL }).text_color(sk.faint).child("/"))
        .child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().child("Agent inbox"))
}
fn views(list: bool, sk: Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    div().flex().flex_shrink_0().items_center().p(px(3.)).when(sk.clean, |el| el.gap(px(2.)))
        .rounded(px(if sk.clean { 10. } else { 12. })).bg(if sk.clean { sk.lane } else { sk.track })
        .child(view_tab("Board", false, !list, sk, cx)).child(view_tab("List", true, list, sk, cx))
}
fn view_tab(label: &'static str, list: bool, on: bool, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let ink = sk.ink;
    let h = if sk.clean { 26. } else { 28. };
    let mut tab = div().id(format!("inbox-view-{label}")).h(px(h)).px(px(if sk.clean { 10. } else { 12. }))
        .rounded(px(if sk.clean { 7. } else { 9. })).flex().items_center().justify_center().gap(px(6.)).cursor_pointer()
        .text_size(px(if sk.clean { 12.5 } else { 13. })).line_height(px(h)).font_weight(FontWeight::MEDIUM).text_center()
        .bg(if on { sk.card } else { hue(0x00000000) }).text_color(if on { sk.ink } else { sk.muted });
    tab = if on { tab.shadow(shadows(sk, false, true)) } else { tab.hover(move |el| el.text_color(ink)) };
    tab.on_click(cx.listener(move |this, _, _, cx| { this.inbox.user_view(list); cx.notify(); }))
        .child(mark(if list { Mark::List } else { Mark::Board }, 13., if on { sk.ink } else { sk.muted }, 1., 0.)).child(label).into_any_element()
}
fn column(lane: Lane, state: &InboxState, geo: &Geo, off: &[(f32, f32); 5], sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut cards = div().w_full().flex().flex_col().gap(px(geo.card_gap));
    let mut any = false;
    let mut count = 0usize;
    for index in 0..state.tasks.len() {
        if state.tasks[index].lane != lane { continue; }
        any = true;
        count += 1;
        cards = cards.child(task_card(index, off[index], state, geo, sk, cx));
    }
    if !any { cards = cards.child(empty(sk)); }
    let mut lane_el = div().flex().flex_col().min_w(px(0.)).child(lane_head(lane, count, state.list, sk)).child(cards);
    lane_el = if state.list { lane_el.w_full() } else { lane_el.flex_1() };
    lane_el.when(sk.clean, |el| el.p(px(4.)).rounded(px(14.)).bg(sk.lane)).into_any_element()
}
fn lane_head(lane: Lane, count: usize, list: bool, sk: Skin) -> impl IntoElement {
    let name = if sk.clean { lane_name(lane).to_uppercase() } else { lane_name(lane).to_string() };
    let center = sk.clean && !list;
    div().w_full().h(px(if sk.clean { 34. } else { 32. })).when(sk.clean, |el| el.pl(px(10.)).pr(px(8.))).when(!sk.clean, |el| el.px(px(10.)))
        .flex().items_center().gap(px(if center { 0. } else if sk.clean { 4. } else { 8. }))
        .child(div().w(px(if sk.clean { 20. } else { 14. })).h(px(14.)).flex().items_center().flex_shrink_0().child(mark(Mark::Spark, 14., lane_spark(lane, sk), 1., 0.)))
        .child(div().when(center, |el| el.flex_1().min_w(px(0.)).text_center()).overflow_hidden().text_ellipsis().whitespace_nowrap()
            .text_size(px(if sk.clean { 11. } else { 13. })).font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
            .text_color(if sk.clean { sk.muted } else { sk.ink }).child(name))
        .child(count_badge(count, sk))
}
fn count_badge(count: usize, sk: Skin) -> impl IntoElement {
    let h = if sk.clean { 18. } else { 20. };
    div().h(px(h)).min_w(px(20.)).px(px(if sk.clean { 5. } else { 6. })).flex().items_center().justify_center().flex_shrink_0()
        .rounded(px(if sk.clean { 6. } else { 999. })).bg(if sk.clean { hue(0xa651f00f) } else { sk.card })
        .when(!sk.clean, |el| el.shadow(vec![shade(0., 0., 0., 1., sk.line)]))
        .text_size(px(if sk.clean { 11. } else { 11.5 })).line_height(px(h)).font_weight(FontWeight::MEDIUM).text_color(sk.text).text_center().font_features(nums())
        .child(if count > 999 { "999+".to_string() } else { count.to_string() })
}
fn empty(sk: Skin) -> AnyElement {
    div().pt(px(18.)).pb(px(20.)).text_center().text_size(px(if sk.clean { 12.5 } else { 13. })).line_height(px(20.)).text_color(if sk.clean { sk.faint } else { sk.muted })
        .when(!sk.clean, |el| el.rounded(px(16.)).shadow(vec![shade(0., 0., 0., 1., sk.track).inset()])).child("Nothing here").into_any_element()
}
fn task_card(index: usize, off: (f32, f32), state: &InboxState, geo: &Geo, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let task = &state.tasks[index];
    let open = state.open == Some(task.id);
    let (fh, fo, fixed) = fold_box(state.folds[index], state.now, fold_full(task, geo), sk.clean);
    let mut card = div().w_full().min_w(px(0.)).flex().flex_col().rounded(px(if sk.clean { 10. } else { 16. })).bg(sk.card).shadow(shadows(sk, open, false));
    if off.0.abs() > 0.2 || off.1.abs() > 0.2 { card = card.left(px(off.0)).top(px(off.1)); }
    if !open { let lift = sk; card = card.hover(move |el| el.shadow(shadows(lift, true, false))); }
    card.child(card_main(task, open, state.now, geo, sk, cx))
        .when(fh > 0.4 || fo > 0.01, |el| el.child(fold(task, fh, fo, fixed, geo, sk, cx)))
        .into_any_element()
}
fn card_main(task: &Task, open: bool, now: u32, geo: &Geo, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let id = task.id;
    let (bg, fg) = pill_colors(task.status, sk);
    let has_time = timed(task);
    let turn = (now % SPIN_MS) as f32 / SPIN_MS as f32;
    let pop = pop_of(now, sk.clean);
    let mut title = div().flex_1().min_w(px(0.)).text_size(px(14.)).line_height(px(20.))
        .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }).text_color(sk.ink).child(task.title);
    title = if open { title.whitespace_normal() } else { title.overflow_hidden().text_ellipsis().whitespace_nowrap() };
    let mut desc = div().w_full().when(!geo.narrow, |el| el.pl(px(26.))).text_size(px(13.)).line_height(px(19.)).text_color(sk.text).whitespace_normal().child(task.description);
    if !open { desc = desc.line_clamp(2).overflow_hidden(); }
    let h = if sk.clean { 20. } else { 24. };
    let mut state_row = div().min_w(px(0.)).flex().items_center().whitespace_nowrap().gap(px(if sk.clean { 8. } else { 6. })).font_features(nums());
    if !sk.clean { state_row = state_row.h(px(h)).pl(px(8.)).pr(px(10.)).rounded(px(999.)).bg(bg).font_weight(FontWeight::MEDIUM).line_height(px(h)); }
    if sk.clean && geo.narrow && task.status == Status::Waiting { state_row = state_row.flex_grow(1.).flex_shrink(1.).flex_basis(px(110.)); }
    state_row = state_row.text_size(px(12.5)).text_color(fg).child(mark(status_mark(task.status), 12., icon_color(task.status, sk), pop, turn));
    if show_word(task.status, has_time, geo) {
        state_row = state_row.child(div().min_w(px(32.5)).mr(px(if sk.clean { -4.5 } else { -2.5 })).overflow_hidden().text_ellipsis().whitespace_nowrap().child(word(task.status, has_time)));
    }
    if has_time { state_row = state_row.child(div().flex_shrink_0().whitespace_nowrap().child(clock(task.millis(now)))); }
    div().id(format!("inbox-card-{id}")).w_full().min_w(px(0.)).cursor_pointer()
        .pt(px(if sk.clean { 12. } else { 14. })).pr(px(14.)).pb(px(12.)).pl(px(if sk.clean { 12. } else { 14. }))
        .flex().flex_col().gap(px(6.))
        .on_click(cx.listener(move |this, _, _, cx| { this.inbox.user_toggle(id); cx.notify(); }))
        .child(div().w_full().flex().items_start().gap(px(10.)).min_w(px(0.))
            .child(div().w(px(16.)).h(px(20.)).flex().items_center().justify_center().flex_shrink_0().child(mark(Mark::Spark, 14., spark_now(task, sk, now), 1., 0.)))
            .child(title))
        .child(desc)
        .child(div().w_full().mt(px(if sk.clean { 4. } else { 6. })).when(!geo.narrow, |el| el.pl(px(26.)))
            .flex().items_center().justify_between().gap_x(px(10.)).when(sk.clean && geo.narrow, |el| el.flex_wrap().gap_y(px(2.))).min_w(px(0.))
            .child(state_row).child(meta(task, sk)))
        .into_any_element()
}
fn meta(task: &Task, sk: Skin) -> impl IntoElement {
    div().flex().flex_shrink_0().items_center().text_size(px(if sk.clean { 12. } else { 12.5 })).text_color(sk.muted).font_features(nums())
        .child(meta_item(Mark::Search, task.sources, false, sk)).child(meta_item(Mark::Wrench, task.tools, true, sk))
}
fn meta_item(kind: Mark, n: u32, rule: bool, sk: Skin) -> impl IntoElement {
    div().flex().items_center().gap(px(5.)).pl(px(9.)).pr(px(if rule { 0. } else { 9. })).when(rule, |el| el.border_l_1().border_color(sk.line))
        .child(mark(kind, 12., sk.muted, 1., 0.)).child(n.to_string())
}
fn fold(task: &Task, height: f32, opacity: f32, fixed: bool, geo: &Geo, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut clip = div().w_full().overflow_hidden().opacity(opacity.max(0.001));
    if fixed { clip = clip.h(px(height.max(0.))); }
    let start = (task.step_n as usize).saturating_sub(4);
    let end = task.step_n as usize;
    let size = if sk.clean { 12.5 } else { 13. };
    let mut steps = div().w_full().relative().mt(px(if sk.clean { 6. } else { 8. })).pl(px(if sk.clean { 12. } else { 14. })).flex().flex_col().gap(px(if sk.clean { 5. } else { 6. }));
    for i in start..end {
        let time_w = text_w(task.steps[i].1, size).min(geo.step_w * 0.45);
        let label_w = (geo.step_w - 10. - time_w).max(8.);
        let rows = lines_of(task.steps[i].0, label_w, size);
        steps = steps.child(step_row(task.steps[i], rows, i + 1 == end, sk));
    }
    clip.child(div().w_full().flex().flex_col().when(sk.clean, |el| el.ml(px(12.)).mr(px(14.))).when(!sk.clean, |el| el.mx(px(14.)))
        .pt(px(if sk.clean { 10. } else { 12. })).pb(px(if sk.clean { 12. } else { 14. })).border_t_1().border_color(sk.line)
        .child(div().h(px(20.)).text_size(px(if sk.clean { 12. } else { 12.5 })).line_height(px(20.)).font_weight(if sk.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM }).text_color(sk.muted).child(task.agent))
        .when(end > start, |el| el.child(steps)).child(actions(task, sk, cx))).into_any_element()
}
fn step_row(step: (&'static str, &'static str), rows: u32, last: bool, sk: Skin) -> impl IntoElement {
    let row_h = 18. * rows as f32;
    let over = if sk.clean { 8. } else { 9. };
    let dot = if sk.clean { 4. } else { 6. };
    let mut row = div().relative().w_full().min_h(px(row_h)).flex().items_start().justify_between().gap(px(10.))
        .text_size(px(if sk.clean { 12.5 } else { 13. })).line_height(px(18.)).text_color(sk.text)
        .child(div().absolute().left(px(if sk.clean { -12. } else { -14. })).top(px(if sk.clean { 7. } else { 6. })).size(px(dot)).rounded(px(dot / 2.)).bg(if last { sk.ink } else { sk.faint }));
    if !last {
        row = row.child(div().absolute().left(px(if sk.clean { -10.5 } else { -11.5 })).top(px(15.)).w(px(1.)).h(px((row_h - 15. + over).max(4.))).bg(sk.line));
    }
    row.child(div().flex_1().min_w(px(0.)).whitespace_normal().child(step.0))
        .child(div().flex_shrink_0().max_w(relative(0.45)).text_right().text_color(sk.muted).whitespace_nowrap().child(step.1))
}
fn actions(task: &Task, sk: Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let id = task.id;
    let mut row = div().w_full().mt(px(if sk.clean { 10. } else { 12. })).flex().justify_end().gap(px(6.));
    match task.status {
        Status::Waiting => row = row.child(button(id, Press::Reject, false, sk, cx)).child(button(id, Press::Approve, true, sk, cx)),
        Status::Failed => row = row.child(button(id, Press::Retry, true, sk, cx)),
        Status::Running | Status::Done => row = row.child(button(id, Press::Open, false, sk, cx)),
    }
    row
}
fn button(id: &'static str, press: Press, primary: bool, sk: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let (label, name) = match press { Press::Approve => ("Approve", "approve"), Press::Reject => ("Reject", "reject"), Press::Retry => ("Retry", "retry"), Press::Open => ("Open", "open") };
    let h = if sk.clean { 28. } else { 32. };
    let hover_bg = if primary { hue(0x33333aff) } else if sk.clean { sk.lane } else { sk.chip };
    let mut btn = div().id(format!("inbox-{name}-{id}")).h(px(h)).px(px(if sk.clean { 12. } else { 14. })).rounded(px(if sk.clean { 8. } else { 10. }))
        .flex().items_center().justify_center().flex_shrink_0().cursor_pointer().text_size(px(if sk.clean { 12.5 } else { 13.5 })).line_height(px(h)).text_center().font_weight(FontWeight::MEDIUM);
    btn = if primary {
        btn.bg(sk.ink).text_color(sk.white).when(sk.clean, move |el| el.hover(move |el| el.bg(hover_bg))).when(!sk.clean, |el| el.hover(|el| el.opacity(0.88)))
    } else {
        btn.bg(sk.card).text_color(sk.ink).shadow(if sk.clean { vec![shade(0., 0., 0., 1., sk.line).inset()] } else { shadows(sk, false, false) }).hover(move |el| el.bg(hover_bg))
    };
    btn.on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.inbox.user_press(id, press); cx.notify(); })).child(label).into_any_element()
}
fn status_mark(status: Status) -> Mark {
    match status { Status::Running => Mark::Spin, Status::Waiting => Mark::Wait, Status::Done => Mark::Done, Status::Failed => Mark::Fail }
}
fn mark(kind: Mark, size: f32, color: Hsla, pop: f32, turn: f32) -> AnyElement {
    canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_mark(kind, bounds, color, pop, turn, window)).size(px(size)).flex_shrink_0().opacity(pop.max(0.001)).into_any_element()
}
fn paint_mark(kind: Mark, bounds: Bounds<Pixels>, color: Hsla, pop: f32, turn: f32, window: &mut Window) {
    let vb = match kind { Mark::Spark | Mark::Board | Mark::List => 14., _ => 12. };
    let map = Map::fit(bounds, vb, pop);
    match kind {
        Mark::Spark => {
            let mut path = PathBuilder::fill();
            path.move_to(map.p(7., 1.2));
            cubs(&mut path, &map, &[(11.8, 6., 7.4, 4.1, 8.9, 5.6), (7., 10.8, 8.9, 6.4, 7.4, 7.9), (2.2, 6., 6.6, 7.9, 5.1, 6.4), (7., 1.2, 5.1, 5.6, 6.6, 4.1)]);
            path.close();
            paint(path, color, window);
            let mut dot = PathBuilder::fill();
            circle(&mut dot, &map, 11.6, 11.4, 1.1);
            paint(dot, color.opacity(0.55), window);
        }
        Mark::Spin => {
            let mut track = pen(map.r(1.6));
            circle(&mut track, &map, 6., 6., 4.6);
            paint(track, color.opacity(0.25), window);
            let (x0, y0) = turned(turn, 6., 1.4);
            let (x1, y1) = turned(turn, 10.6, 6.);
            let mut arc = pen(map.r(1.6));
            arc.move_to(map.p(x0, y0));
            arc.arc_to(point(px(map.r(4.6)), px(map.r(4.6))), px(0.), false, true, map.p(x1, y1));
            paint(arc, color, window);
        }
        Mark::Wait => { let mut path = PathBuilder::fill(); path.move_to(map.p(6., 1.6)); path.line_to(map.p(11., 10.2)); path.line_to(map.p(1., 10.2)); path.close(); paint(path, color, window); }
        Mark::Done => { let mut path = PathBuilder::fill(); circle(&mut path, &map, 6., 6., 3.4); paint(path, color, window); }
        Mark::Fail => {
            let mut disc = PathBuilder::fill();
            circle(&mut disc, &map, 6., 6., 4.8);
            paint(disc, color, window);
            let mut bang = pen(map.r(1.5));
            bang.move_to(map.p(6., 3.6)); bang.line_to(map.p(6., 6.4)); bang.move_to(map.p(6., 8.3)); bang.line_to(map.p(6., 8.4));
            paint(bang, hue(0xffffffff), window);
        }
        Mark::Search => { let mut path = pen(map.r(1.2)); circle(&mut path, &map, 5.2, 5.2, 3.3); path.move_to(map.p(7.7, 7.7)); path.line_to(map.p(10.3, 10.3)); paint(path, color, window); }
        Mark::Wrench => {
            let mut path = pen(map.r(1.2));
            path.move_to(map.p(7.6, 1.6));
            arc_at(&mut path, &map, 2.6, false, 5.2, 5.1);
            path.line_to(map.p(1.7, 8.6));
            arc_at(&mut path, &map, 1.1, false, 3.3, 10.2);
            path.line_to(map.p(6.8, 6.7));
            arc_at(&mut path, &map, 2.6, false, 10.3, 4.3);
            path.line_to(map.p(8.8, 5.4)); path.line_to(map.p(7.3, 5.)); path.line_to(map.p(6.9, 3.5)); path.line_to(map.p(8., 2.));
            path.cubic_bezier_to(map.p(7.6, 1.6), map.p(7.9, 2.), map.p(7.7, 1.6));
            path.close();
            paint(path, color, window);
        }
        Mark::Board => { let mut path = pen(map.r(1.2)); round_rect(&mut path, &map, 1.8, 2.2, 3.2, 9.6, 1.); round_rect(&mut path, &map, 8.9, 2.2, 3.2, 6.4, 1.); paint(path, color, window); }
        Mark::List => { let mut path = pen(map.r(1.2)); for y in [3.6, 7., 10.4] { path.move_to(map.p(2.2, y)); path.line_to(map.p(11.8, y)); } paint(path, color, window); }
    }
}
struct Map { ox: f32, oy: f32, s: f32, k: f32, c: f32 }
impl Map {
    fn fit(bounds: Bounds<Pixels>, vb: f32, pop: f32) -> Self {
        let w = bounds.size.width.as_f32();
        let h = bounds.size.height.as_f32();
        let s = (w / vb).min(h / vb);
        Self { ox: bounds.origin.x.as_f32() + (w - vb * s) * 0.5, oy: bounds.origin.y.as_f32() + (h - vb * s) * 0.5, s, k: 0.6 + 0.4 * pop, c: vb * 0.5 }
    }
    fn p(&self, x: f32, y: f32) -> Point<Pixels> {
        point(px(self.ox + (self.c + (x - self.c) * self.k) * self.s), px(self.oy + (self.c + (y - self.c) * self.k) * self.s))
    }
    fn r(&self, v: f32) -> f32 { (v * self.s * self.k).max(0.2) }
}
fn turned(turn: f32, x: f32, y: f32) -> (f32, f32) {
    let a = turn * TAU;
    let (dx, dy) = (x - 6., y - 6.);
    (6. + dx * a.cos() - dy * a.sin(), 6. + dx * a.sin() + dy * a.cos())
}
fn cubs(path: &mut PathBuilder, map: &Map, pts: &[(f32, f32, f32, f32, f32, f32)]) {
    for &(x, y, ax, ay, bx, by) in pts { path.cubic_bezier_to(map.p(x, y), map.p(ax, ay), map.p(bx, by)); }
}
fn arc_at(path: &mut PathBuilder, map: &Map, radius: f32, sweep: bool, x: f32, y: f32) {
    let r = map.r(radius);
    path.arc_to(point(px(r), px(r)), px(0.), false, sweep, map.p(x, y));
}
fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style { opt.line_cap = LineCap::Round; opt.line_join = LineJoin::Round; }
    path
}
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() { window.paint_path(path, color); }
}
fn circle(path: &mut PathBuilder, map: &Map, cx: f32, cy: f32, r: f32) {
    let k = r * 0.552_284_8;
    path.move_to(map.p(cx + r, cy));
    path.cubic_bezier_to(map.p(cx, cy + r), map.p(cx + r, cy + k), map.p(cx + k, cy + r));
    path.cubic_bezier_to(map.p(cx - r, cy), map.p(cx - k, cy + r), map.p(cx - r, cy + k));
    path.cubic_bezier_to(map.p(cx, cy - r), map.p(cx - r, cy - k), map.p(cx - k, cy - r));
    path.cubic_bezier_to(map.p(cx + r, cy), map.p(cx + k, cy - r), map.p(cx + r, cy - k));
    path.close();
}
fn round_rect(path: &mut PathBuilder, map: &Map, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    path.move_to(map.p(x + r, y)); path.line_to(map.p(x + w - r, y));
    path.cubic_bezier_to(map.p(x + w, y + r), map.p(x + w - r + k, y), map.p(x + w, y + r - k));
    path.line_to(map.p(x + w, y + h - r));
    path.cubic_bezier_to(map.p(x + w - r, y + h), map.p(x + w, y + h - r + k), map.p(x + w - r + k, y + h));
    path.line_to(map.p(x + r, y + h));
    path.cubic_bezier_to(map.p(x, y + h - r), map.p(x + r - k, y + h), map.p(x, y + h - r + k));
    path.line_to(map.p(x, y + r));
    path.cubic_bezier_to(map.p(x + r, y), map.p(x, y + r - k), map.p(x + r - k, y));
    path.close();
}
}
