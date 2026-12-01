//! Delegate Board — drag a task onto an agent, or leave Auto on and it goes to whoever is free first.
//!
//! Gallery calls `tick` every 50ms. The script suggests, assigns, then turns Auto on and loops.
//! A click or key sets `auto` false and the script stops.

use super::delegate_board_mark::{hue, Mark, Tool};
use gpui_kit::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "delegate_board_view.rs"]
mod view;

pub(super) use view::delegate_board_view;

const RESEARCH: u8 = 0;
const WRITER: u8 = 1;
const CODER: u8 = 2;
const OPS: u8 = 3;
const SDK: u8 = 2;
const NOTES: u8 = 3;
const FLAKY: u8 = 4;

struct Agent {
    name: &'static str,
    model: &'static str,
    mark: Mark,
    current: Option<f32>,
    rate: f32,
}

struct Task {
    title: &'static str,
    estimate: f32,
    tools: &'static [Tool],
}

const AGENTS: [Agent; 4] = [
    Agent { name: "Researcher", model: "Opus 5.5", mark: Mark::Claude, current: Some(6.), rate: 0.08 },
    Agent { name: "Writer", model: "Sonnet 5.5", mark: Mark::Claude, current: None, rate: 0.03 },
    Agent { name: "Coder", model: "GPT-6 Sol", mark: Mark::OpenAi, current: Some(14.), rate: 0.06 },
    Agent { name: "Ops", model: "Gemini 3.8 Flash", mark: Mark::Gemini, current: None, rate: 0.01 },
];

const TASKS: [Task; 8] = [
    Task { title: "Competitor scan", estimate: 10., tools: &[Tool::Notion] },
    Task { title: "Refactor auth", estimate: 20., tools: &[Tool::GitHub] },
    Task { title: "Upgrade Stripe SDK", estimate: 8., tools: &[Tool::Stripe, Tool::GitHub] },
    Task { title: "Write release notes", estimate: 12., tools: &[Tool::Notion, Tool::GitHub] },
    Task { title: "Fix flaky checkout test", estimate: 20., tools: &[Tool::GitHub] },
    Task { title: "Summarize churn calls", estimate: 15., tools: &[Tool::Slack, Tool::Notion] },
    Task { title: "Update pricing page", estimate: 10., tools: &[Tool::Figma] },
    Task { title: "Clean up CRM duplicates", estimate: 18., tools: &[Tool::Hubspot] },
];

const HOME: [Option<u8>; 8] = [Some(RESEARCH), Some(CODER), Some(CODER), None, None, None, None, None];

#[derive(Clone, Copy, Default)]
struct Lite {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

struct Geom {
    origin: Cell<(f32, f32)>,
    pile: Cell<Lite>,
    agent: [Cell<Lite>; 4],
    task: [Cell<Lite>; 8],
}

#[derive(Clone, Copy)]
struct Drag {
    task: u8,
    from_queue: bool,
    x: f32,
    y: f32,
    sx: f32,
    sy: f32,
    dx: f32,
    dy: f32,
    w: f32,
    h: f32,
    live: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Over {
    Pile,
    Agent(u8),
}

struct Flight {
    task: u8,
    dx: f32,
    dy: f32,
    fade: bool,
    age: u32,
    fresh: bool,
    epoch: u32,
    clean: bool,
}

#[derive(Clone, Copy)]
enum Slot {
    Origin,
    Pile,
    Agent(u8),
    Task(u8),
}

pub(super) struct DelegateBoardState {
    pub(super) auto: bool,
    clock: u32,
    now: f64,
    mode_auto: bool,
    mode_epoch: u32,
    hold_auto: bool,
    auto_wait: u32,
    owner: [Option<u8>; 8],
    moved: [u8; 8],
    moved_n: u8,
    suggestion: Option<(u8, u8)>,
    suggest_gen: u32,
    picked: Option<u8>,
    pick_i: u8,
    focus_task: Option<u8>,
    keys: bool,
    tip: Option<u8>,
    drag: Option<Drag>,
    over: Option<Over>,
    drop_at: Option<Lite>,
    flight: Option<Flight>,
    flight_epoch: u32,
    look: Cell<bool>,
    focus: RefCell<Option<FocusHandle>>,
    geom: Rc<Geom>,
    tag_key: Cell<[u64; 4]>,
    tag_epoch: Cell<[u32; 4]>,
    price_on: Cell<[bool; 4]>,
    price_epoch: Cell<[u32; 4]>,
    spend_key: Cell<i32>,
    spend_epoch: Cell<u32>,
    hot_shown: Cell<Option<u8>>,
    hot_from: Cell<Option<u8>>,
    hot_epoch: Cell<u32>,
    drag_epoch: Cell<u32>,
    tip_shown: Cell<Option<u8>>,
    tip_epoch: Cell<u32>,
}

impl DelegateBoardState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0,
            now: now_ms(),
            mode_auto: false,
            mode_epoch: 0,
            hold_auto: false,
            auto_wait: 0,
            owner: HOME,
            moved: [0; 8],
            moved_n: 0,
            suggestion: None,
            suggest_gen: 0,
            picked: None,
            pick_i: 0,
            focus_task: None,
            keys: false,
            tip: None,
            drag: None,
            over: None,
            drop_at: None,
            flight: None,
            flight_epoch: 0,
            look: Cell::new(true),
            focus: RefCell::new(None),
            geom: Rc::new(Geom {
                origin: Cell::new((0., 0.)),
                pile: Cell::new(Lite::default()),
                agent: std::array::from_fn(|_| Cell::new(Lite::default())),
                task: std::array::from_fn(|_| Cell::new(Lite::default())),
            }),
            tag_key: Cell::new([0; 4]),
            tag_epoch: Cell::new([0; 4]),
            price_on: Cell::new([false; 4]),
            price_epoch: Cell::new([0; 4]),
            spend_key: Cell::new(0),
            spend_epoch: Cell::new(0),
            hot_shown: Cell::new(None),
            hot_from: Cell::new(None),
            hot_epoch: Cell::new(0),
            drag_epoch: Cell::new(0),
            tip_shown: Cell::new(None),
            tip_epoch: Cell::new(0),
        }
    }

    pub(super) fn tick(&mut self) {
        self.now = now_ms();
        if self.auto {
            self.clock = self.clock.saturating_add(50);
            if self.clock >= 13_500 {
                self.reset_board();
                return;
            }
            self.play();
        }
        self.pump();
        self.age_flight();
    }

    fn reset_board(&mut self) {
        if self.mode_auto {
            self.mode_epoch = self.mode_epoch.wrapping_add(1);
        }
        self.clock = 0;
        self.mode_auto = false;
        self.hold_auto = false;
        self.auto_wait = 0;
        self.owner = HOME;
        self.moved = [0; 8];
        self.moved_n = 0;
        self.suggestion = None;
        self.picked = None;
        self.pick_i = 0;
        self.focus_task = None;
        self.drag = None;
        self.over = None;
        self.drop_at = None;
        self.flight = None;
        self.tip = None;
    }

    fn play(&mut self) {
        let next = if (1200..2300).contains(&self.clock) {
            Some((NOTES, WRITER))
        } else if (3200..4300).contains(&self.clock) {
            Some((FLAKY, CODER))
        } else if (5200..6300).contains(&self.clock) {
            Some((SDK, OPS))
        } else {
            None
        };
        if next != self.suggestion {
            if next.is_some() {
                self.suggest_gen = self.suggest_gen.wrapping_add(1);
            }
            self.suggestion = next;
        }
        if self.clock >= 2300 {
            self.hand(NOTES, Some(WRITER));
        }
        if self.clock >= 4300 {
            self.hand(FLAKY, Some(CODER));
        }
        if self.clock >= 6300 {
            self.hand(SDK, Some(OPS));
        }
        if self.clock >= 7200 && !self.mode_auto {
            self.mode_auto = true;
            self.mode_epoch = self.mode_epoch.wrapping_add(1);
            self.auto_wait = 0;
            self.hold_auto = true;
        }
    }

    fn pump(&mut self) {
        if !self.mode_auto || self.drag.as_ref().is_some_and(|drag| drag.live) {
            self.auto_wait = 0;
            return;
        }
        if self.hold_auto {
            self.hold_auto = false;
            return;
        }
        if self.open().is_empty() {
            self.auto_wait = 0;
            return;
        }
        self.auto_wait += 50;
        if self.auto_wait >= 900 {
            self.auto_wait = 0;
            self.assign_least();
        }
    }

    fn age_flight(&mut self) {
        let Some(flight) = self.flight.as_mut() else { return };
        if flight.fresh {
            flight.fresh = false;
            return;
        }
        flight.age += 50;
        if flight.age > 480 {
            self.flight = None;
        }
    }

    fn take_over(&mut self) {
        if self.auto {
            self.auto = false;
            self.suggestion = None;
        }
    }

    fn assign_least(&mut self) {
        let Some(task) = self.open().first().copied() else { return };
        self.hand(task, Some(self.least()));
    }

    fn hand(&mut self, task: u8, agent: Option<u8>) {
        let dropped = self.drop_at.take();
        if self.owner[task as usize] == agent {
            return;
        }
        let clean = self.look.get();
        let before = self.place(clean);
        self.reseat(task);
        self.owner[task as usize] = agent;
        let after = self.place(clean);
        let from = if let Some(at) = dropped {
            at
        } else {
            let (ox, oy) = self.geom.origin.get();
            let measured = self.geom.task[task as usize].get();
            if measured.w > 1. {
                Lite { x: measured.x - ox, y: measured.y - oy, w: measured.w, h: measured.h }
            } else {
                before[task as usize]
            }
        };
        let to = after[task as usize];
        if (from.x - to.x).abs() < 1. && (from.y - to.y).abs() < 1. {
            return;
        }
        let epoch = self.flight_epoch;
        self.flight_epoch = self.flight_epoch.wrapping_add(1);
        self.flight = Some(Flight {
            task,
            dx: from.x - to.x,
            dy: from.y - to.y,
            fade: (from.w - to.w).abs() > 8. || (from.h - to.h).abs() > 4.,
            age: 0,
            fresh: true,
            epoch,
            clean,
        });
    }

    fn reseat(&mut self, task: u8) {
        if let Some(pos) = self.moved[..self.moved_n as usize].iter().position(|&id| id == task) {
            let n = self.moved_n as usize;
            self.moved.copy_within(pos + 1..n, pos);
            self.moved_n -= 1;
        }
        self.moved[self.moved_n as usize] = task;
        self.moved_n += 1;
    }

    fn press(&mut self, task: u8, from_queue: bool, x: f32, y: f32) {
        self.take_over();
        self.keys = true;
        self.focus_task = Some(task);
        let bounds = self.geom.task[task as usize].get();
        self.drag = Some(Drag {
            task,
            from_queue,
            x,
            y,
            sx: x,
            sy: y,
            dx: x - bounds.x,
            dy: y - bounds.y,
            w: bounds.w.max(200.),
            h: bounds.h,
            live: false,
        });
    }

    fn pointer(&mut self, x: f32, y: f32) {
        let start = {
            let Some(drag) = self.drag.as_mut() else { return };
            drag.x = x;
            drag.y = y;
            if drag.live {
                false
            } else {
                let dx = x - drag.sx;
                let dy = y - drag.sy;
                if dx * dx + dy * dy < 16. {
                    return;
                }
                let bounds = self.geom.task[drag.task as usize].get();
                if bounds.w > 1. {
                    drag.w = bounds.w.max(200.);
                    drag.h = bounds.h;
                    drag.dx = drag.sx - bounds.x;
                    drag.dy = drag.sy - bounds.y;
                }
                drag.live = true;
                true
            }
        };
        if start {
            self.drag_epoch.set(self.drag_epoch.get().wrapping_add(1));
            self.picked = None;
        }
        self.over = self.hit(x, y);
    }

    fn end_drag(&mut self) {
        let Some(drag) = self.drag.take() else { return };
        let over = self.over.take();
        if !drag.live {
            return;
        }
        if self.mode_auto {
            self.hold_auto = true;
            self.auto_wait = 0;
        }
        let (ox, oy) = self.geom.origin.get();
        let from = Lite { x: drag.x - drag.dx - ox, y: drag.y - drag.dy - oy, w: drag.w, h: drag.h.max(1.) };
        match over {
            Some(Over::Pile) => {
                self.drop_at = Some(from);
                self.hand(drag.task, None);
            }
            Some(Over::Agent(agent)) => {
                self.drop_at = Some(from);
                self.hand(drag.task, Some(agent));
            }
            None => {}
        }
    }

    fn on_key(&mut self, key: &str) -> bool {
        self.take_over();
        self.keys = true;
        self.drag = None;
        self.over = None;
        let Some(task) = self.focused() else { return false };
        self.focus_task = Some(task);
        if let Ok(n) = key.parse::<u8>() {
            if (1..=4).contains(&n) {
                self.picked = None;
                self.hand(task, Some(n - 1));
                return true;
            }
        }
        let picked = self.picked == Some(task);
        match key {
            "up" | "down" if picked => {
                let step = if key == "down" { 1 } else { 3 };
                self.pick_i = (self.pick_i + step) % 4;
                true
            }
            "enter" | "space" if picked => {
                let agent = self.pick_i;
                self.picked = None;
                self.hand(task, Some(agent));
                true
            }
            "escape" if picked => {
                self.picked = None;
                true
            }
            "enter" | "space" => {
                self.picked = Some(task);
                self.pick_i = 0;
                true
            }
            _ => false,
        }
    }

    fn focused(&self) -> Option<u8> {
        self.focus_task.or_else(|| self.open().first().copied()).or_else(|| self.sorted().into_iter().next())
    }

    fn hit(&self, x: f32, y: f32) -> Option<Over> {
        for agent in 0..4u8 {
            if contains(self.geom.agent[agent as usize].get(), x, y) {
                return Some(Over::Agent(agent));
            }
        }
        if contains(self.geom.pile.get(), x, y) {
            Some(Over::Pile)
        } else {
            None
        }
    }

    fn rank(&self, id: u8) -> i16 {
        self.moved[..self.moved_n as usize].iter().position(|&item| item == id).map(|i| i as i16).unwrap_or(-1)
    }

    fn sorted(&self) -> [u8; 8] {
        let mut ids = [0, 1, 2, 3, 4, 5, 6, 7];
        ids.sort_by_key(|&id| self.rank(id));
        ids
    }

    fn open(&self) -> Vec<u8> {
        self.sorted().into_iter().filter(|&id| self.owner[id as usize].is_none()).collect()
    }

    fn queue(&self, agent: u8) -> Vec<u8> {
        self.sorted().into_iter().filter(|&id| self.owner[id as usize] == Some(agent)).collect()
    }

    fn load_min(&self, agent: u8, extra: Option<u8>) -> Option<f32> {
        let mut queue = self.queue(agent);
        if let Some(task) = extra {
            queue.retain(|&id| id != task);
        }
        if queue.is_empty() && extra.is_none() {
            return None;
        }
        let head = if queue.is_empty() { 0. } else { AGENTS[agent as usize].current.unwrap_or(TASKS[queue[0] as usize].estimate) };
        let rest: f32 = queue.iter().skip(1).map(|&id| TASKS[id as usize].estimate).sum();
        let add = extra.map(|id| TASKS[id as usize].estimate).unwrap_or(0.);
        Some(head + rest + add)
    }

    fn until_ms(&self, agent: u8, extra: Option<u8>) -> Option<f64> {
        self.load_min(agent, extra).map(|mins| self.now + f64::from(mins) * 60_000.)
    }

    fn least(&self) -> u8 {
        let mut ids = [0u8, 1, 2, 3];
        ids.sort_by(|&a, &b| {
            let left = self.until_ms(a, None).unwrap_or(self.now);
            let right = self.until_ms(b, None).unwrap_or(self.now);
            left.total_cmp(&right)
        });
        ids[0]
    }

    fn spend(&self) -> f32 {
        (0..4u8).map(|agent| AGENTS[agent as usize].rate * self.load_min(agent, None).unwrap_or(0.)).sum()
    }

    fn moving(&self) -> Option<u8> {
        if let Some(drag) = &self.drag {
            if drag.live {
                return Some(drag.task);
            }
        }
        self.picked.or_else(|| self.suggestion.map(|(task, _)| task))
    }

    fn hot_agent(&self) -> Option<u8> {
        if let Some(drag) = &self.drag {
            if drag.live {
                return match self.over {
                    Some(Over::Agent(agent)) => Some(agent),
                    _ => None,
                };
            }
        }
        if self.picked.is_some() {
            return Some(self.pick_i);
        }
        self.suggestion.map(|(_, agent)| agent)
    }

    fn marked(&self, task: u8) -> bool {
        self.picked == Some(task) || self.suggestion.is_some_and(|(id, _)| id == task)
    }

    fn place(&self, clean: bool) -> [Lite; 8] {
        let m = pxm(clean);
        let mut rect = [Lite::default(); 8];
        let open = self.open();
        for (i, id) in open.iter().enumerate() {
            rect[*id as usize] = Lite {
                x: m.task_x,
                y: m.task_y0 + i as f32 * (m.task_h + 4.),
                w: m.task_w,
                h: m.task_h,
            };
        }
        let mut y = m.agent_y0;
        for agent in 0..4u8 {
            let queue = self.queue(agent);
            let chip_x = m.agent_x + m.pad + m.avatar + m.col_gap;
            let chip_y = y + m.pad + 36. + if queue.is_empty() { 0. } else { m.row_gap };
            let mut x = 0.;
            let mut row = 0.;
            for (i, id) in queue.iter().enumerate() {
                let w = if i < 3 { chip_w(*id, i == 0, clean) } else { 36. };
                if x > 0. && x + w > m.queue_w {
                    x = 0.;
                    row += m.chip_h + 4.;
                }
                let at = Lite { x: chip_x + x, y: chip_y + row, w, h: m.chip_h };
                if i < 3 {
                    rect[*id as usize] = at;
                    x += w + 4.;
                } else {
                    for rest in queue.iter().skip(3) {
                        rect[*rest as usize] = at;
                    }
                    break;
                }
            }
            let queue_h = if queue.is_empty() { 0. } else { row + m.chip_h };
            let h = if queue.is_empty() { m.pad * 2. + 36. } else { m.pad + 36. + m.row_gap + queue_h + m.pad };
            y += h + 4.;
        }
        rect
    }
}

fn contains(r: Lite, x: f32, y: f32) -> bool {
    r.w > 1. && x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
}

fn chip_w(task: u8, running: bool, clean: bool) -> f32 {
    let title = (TASKS[task as usize].title.chars().count() as f32 * 6.4).min(150.);
    let icons = if running {
        12.
    } else {
        let n = TASKS[task as usize].tools.len().min(3) as f32;
        if n == 0. { 0. } else { n * 12. + (n - 1.) * 4. }
    };
    let (pl, pr) = if clean { (6., 8.) } else { (7., 10.) };
    let gap = if icons > 0. { 5. } else { 0. };
    pl + icons + gap + title + pr
}

struct Metrics {
    font: f32,
    title: FontWeight,
    card_r: f32,
    pile_r: f32,
    task_r: f32,
    agent_r: f32,
    avatar: f32,
    avatar_r: f32,
    chip_h: f32,
    chip_r: f32,
    chip_pl: f32,
    chip_pr: f32,
    tag_h: f32,
    tag_r: f32,
    tag_px: f32,
    sw_w: f32,
    sw_h: f32,
    knob: f32,
    auto_font: f32,
    tip_r: f32,
    tip_font: f32,
    tip_lh: f32,
    tip_pt: f32,
    tip_px: f32,
    col_gap: f32,
    row_gap: f32,
    pad: f32,
    task_pt: f32,
    task_pr: f32,
    task_pb: f32,
    task_pl: f32,
    bar_t: f32,
    bar_r: f32,
    bar_b: f32,
    bar_l: f32,
    bar_line: bool,
    tray: bool,
    task_h: f32,
    task_w: f32,
    task_x: f32,
    task_y0: f32,
    agent_x: f32,
    agent_y0: f32,
    queue_w: f32,
}

fn pxm(clean: bool) -> Metrics {
    if clean {
        Metrics {
            font: 13.,
            title: FontWeight::MEDIUM,
            card_r: 10.,
            pile_r: 10.,
            task_r: 8.,
            agent_r: 8.,
            avatar: 28.,
            avatar_r: 7.,
            chip_h: 24.,
            chip_r: 6.,
            chip_pl: 6.,
            chip_pr: 8.,
            tag_h: 20.,
            tag_r: 5.,
            tag_px: 7.,
            sw_w: 28.,
            sw_h: 16.,
            knob: 12.,
            auto_font: 12.,
            tip_r: 8.,
            tip_font: 12.,
            tip_lh: 16.,
            tip_pt: 8.,
            tip_px: 10.,
            col_gap: 10.,
            row_gap: 6.,
            pad: 8.,
            task_pt: 8.,
            task_pr: 10.,
            task_pb: 8.,
            task_pl: 6.,
            bar_t: 12.,
            bar_r: 12.,
            bar_b: 12.,
            bar_l: 16.,
            bar_line: true,
            tray: false,
            task_h: 54.,
            task_w: 212.,
            task_x: 18.,
            task_y0: 98.5,
            agent_x: 248.,
            agent_y0: 90.5,
            queue_w: 406.,
        }
    } else {
        Metrics {
            font: 13.5,
            title: FontWeight::SEMIBOLD,
            card_r: 16.,
            pile_r: 14.,
            task_r: 12.,
            agent_r: 12.,
            avatar: 30.,
            avatar_r: 15.,
            chip_h: 26.,
            chip_r: 999.,
            chip_pl: 7.,
            chip_pr: 10.,
            tag_h: 22.,
            tag_r: 999.,
            tag_px: 9.,
            sw_w: 30.,
            sw_h: 18.,
            knob: 14.,
            auto_font: 13.,
            tip_r: 12.,
            tip_font: 12.5,
            tip_lh: 17.,
            tip_pt: 10.,
            tip_px: 12.,
            col_gap: 12.,
            row_gap: 8.,
            pad: 10.,
            task_pt: 10.,
            task_pr: 12.,
            task_pb: 10.,
            task_pl: 8.,
            bar_t: 8.,
            bar_r: 6.,
            bar_b: 10.,
            bar_l: 14.,
            bar_line: false,
            tray: true,
            task_h: 58.,
            task_w: 212.,
            task_x: 22.,
            task_y0: 96.,
            agent_x: 252.,
            agent_y0: 88.,
            queue_w: 390.,
        }
    }
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla, inset: bool) -> BoxShadow {
    let shadow = BoxShadow::new(px(x), px(y), color).blur_radius(px(blur)).spread_radius(px(spread));
    if inset { shadow.inset() } else { shadow }
}

fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, hue(0x0000000f), false), shade(0., 1., 1., -1., hue(0x0000001a), false), shade(0., 1., 2., 0., hue(0x0000000d), false)]
    } else {
        vec![shade(0., 0., 0., 1., hue(0xecececff), false), shade(0., 1., 2., 0., hue(0x0000000a), false)]
    }
}

fn lift_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, hue(0x00000014), false), shade(0., 16., 32., -12., hue(0x00000040), false), shade(0., 2., 6., 0., hue(0x0000000f), false)]
    } else {
        vec![shade(0., 0., 0., 1., hue(0xe4e4e7ff), false), shade(0., 18., 36., -12., hue(0x00000047), false), shade(0., 2., 6., 0., hue(0x0000000f), false)]
    }
}

fn task_hover() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, hue(0x0000001a), false), shade(0., 2., 6., -2., hue(0x0000001f), false)]
}

fn knob_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 1., 2., 0., hue(0x0000002e), false), shade(0., 0., 0., 0.5, hue(0x0000000a), false)]
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn money(v: f32) -> String {
    if v > 0. && v < 0.01 {
        return "<$0.01".into();
    }
    if v < 100. {
        format!("${v:.2}")
    } else {
        format!("${}", v.round() as i64)
    }
}

fn long_min(mins: f32) -> String {
    if mins < 60. { format!("{} min", mins.round() as i32) } else { clock_span(mins) }
}

fn short_min(mins: f32) -> String {
    if mins < 60. { format!("{}m", mins.round() as i32) } else { clock_span(mins) }
}

fn clock_span(mins: f32) -> String {
    let total = mins.round() as i32;
    let hours = total / 60;
    if hours < 24 { format!("{hours}h {:02}m", total % 60) } else { format!("{}d {}h", hours / 24, hours % 24) }
}

fn when_label(ts: f64, now: f64) -> String {
    let Some((y, m, d, h, min, wday)) = parts(ts) else { return "--:--".into() };
    let hm = format!("{h:02}:{min:02}");
    let Some((ny, nm, nd, _, _, _)) = parts(now) else { return hm };
    let delta = days_from_civil(y, m, d) - days_from_civil(ny, nm, nd);
    if delta <= 0 {
        hm
    } else if delta < 7 {
        format!("{} {hm}", WEEK[wday.clamp(0, 6) as usize])
    } else {
        format!("{} {d}", MONTH[(m - 1).clamp(0, 11) as usize])
    }
}

fn days_from_civil(y: i32, m: i32, d: i32) -> i32 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u32;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp as u32 + 2) / 5 + d as u32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i32 - 719_468
}

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.).unwrap_or(0.)
}

fn parts(ms: f64) -> Option<(i32, i32, i32, i32, i32, i32)> {
    let secs = (ms / 1000.).floor() as i64;
    let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
    if unsafe { localtime_r(&secs, &mut tm) }.is_null() {
        return None;
    }
    Some((tm.year + 1900, tm.mon + 1, tm.mday, tm.hour, tm.min, tm.wday))
}

const WEEK: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTH: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

#[repr(C)]
#[allow(dead_code)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: i64,
    zone: *const u8,
}

unsafe extern "C" {
    fn localtime_r(time: *const i64, out: *mut Tm) -> *mut Tm;
}

fn ease_dbc(t: f32) -> f32 {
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

