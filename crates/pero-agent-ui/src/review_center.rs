//! Review Center preview.
//!
//! The gallery calls `tick` every 50ms. While `auto` is set the demo follows
//! the affectUI script, then restarts at 26s:
//! 0.9s peek 0, 3.2s peek 1, 4.4s hide, 4.6s reject, 5.3s “Too risky”,
//! 6.3s peek 0, 7.6s edit, 7.9s the invoice arrives,
//! 8.3/8.47/8.64/8.81s the clause draft, 9.6s save,
//! 10.8s peek 0, 12s reject, 12.7s “Not allowed”,
//! 13.9s peek 0, 15.3s skip, 16.4s peek 0,
//! 17.8s then 18.9, 19.8, 20.6, 21.4 and 22.3s approve.
//! A click sets `auto` to false. The 6s undo chip, the 220ms press,
//! and the 700ms progress glide keep running.

#[path = "review_center_mark.rs"]
mod mark;
#[path = "review_center_skin.rs"]
mod skin;
#[path = "review_center_data.rs"]
mod data;
#[path = "review_center_view.rs"]
mod view;
#[path = "review_center_stage.rs"]
mod stage;

use data::{editable, meta};

pub(super) use view::review_center_view;

use gpui_kit::*;

use mark::Logo;

const TICK: u32 = 50;
const CYCLE: u32 = 26_000;
const REVIEWED: u32 = 24;
const CLOSE_HOLD: u32 = 180 + 300 + 80;

pub(crate) const REASONS: [&str; 4] = ["Incorrect", "Too risky", "Not allowed", "Other"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Id {
    Retry = 0,
    Clause,
    Migration,
    Rotate,
    Refund,
    Triage,
    Bump,
    Notes,
    Invoice,
}

const IDS: [Id; 9] = [
    Id::Retry,
    Id::Clause,
    Id::Migration,
    Id::Rotate,
    Id::Refund,
    Id::Triage,
    Id::Bump,
    Id::Notes,
    Id::Invoice,
];

impl Id {
    fn ix(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Risk {
    High,
    Medium,
    Low,
}

impl Risk {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::High => "High risk",
            Self::Medium => "Medium risk",
            Self::Low => "Low risk",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::High => 0,
            Self::Medium => 1,
            Self::Low => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Filter {
    All,
    High,
    Unsure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    View,
    Reject,
    Edit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Enter {
    First,
    Decide,
    Down,
    Up,
    Fade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sla {
    Ok,
    Near,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dec {
    Approved,
    Rejected(u8),
}

#[derive(Clone, Copy)]
pub(crate) struct Undo {
    pub approved: bool,
    pub edited: bool,
    pub reason: Option<u8>,
    pub at: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ghost {
    pub id: Id,
    pub index: usize,
    pub at: u32,
    pub approved: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Live(Id),
    Leave(Ghost),
}

#[derive(Clone, Copy)]
enum Act {
    Peek(Option<u8>),
    OpenReject,
    Reject(u8),
    Edit,
    Arrive,
    Draft(u8),
    Save,
    Skip,
    Approve,
}

const SCRIPT: [(u32, Act); 25] = [
    (900, Act::Peek(Some(0))),
    (3_200, Act::Peek(Some(1))),
    (4_400, Act::Peek(None)),
    (4_600, Act::OpenReject),
    (5_300, Act::Reject(1)),
    (6_300, Act::Peek(Some(0))),
    (7_600, Act::Edit),
    (7_900, Act::Arrive),
    (8_300, Act::Draft(1)),
    (8_470, Act::Draft(2)),
    (8_640, Act::Draft(3)),
    (8_810, Act::Draft(4)),
    (9_600, Act::Save),
    (10_800, Act::Peek(Some(0))),
    (12_000, Act::OpenReject),
    (12_700, Act::Reject(2)),
    (13_900, Act::Peek(Some(0))),
    (15_300, Act::Skip),
    (16_400, Act::Peek(Some(0))),
    (17_800, Act::Approve),
    (18_900, Act::Approve),
    (19_800, Act::Approve),
    (20_600, Act::Approve),
    (21_400, Act::Approve),
    (22_300, Act::Approve),
];

pub(crate) struct Meta {
    pub title: &'static str,
    pub agent: &'static str,
    pub model: &'static str,
    pub kind: &'static str,
    pub risk: Risk,
    pub confidence: u16,
    pub age0: u32,
    pub why: &'static str,
    pub logo: Logo,
}

pub(super) struct ReviewCenterState {
    pub(super) auto: bool,
    pub(crate) wall: u32,
    ms: u32,
    pub(crate) epoch: u32,
    cycle_wall: u32,
    invoice: bool,
    invoice_wall: u32,
    decided: [Option<Dec>; 9],
    pub(crate) skipped: [bool; 9],
    selected: Option<Id>,
    hint: usize,
    pub(crate) shown: Option<Id>,
    pub(crate) filter: Filter,
    pub(crate) mode: Mode,
    pub(crate) draft: u8,
    pub(crate) peek: Option<u8>,
    pub(crate) hover: Option<u8>,
    pub(crate) peek_at: u32,
    pub(crate) undo: Option<Undo>,
    pub(crate) press: u8,
    pub(crate) press_at: u32,
    pub(crate) mode_at: u32,
    pub(crate) enter: Enter,
    pub(crate) enter_at: u32,
    pub(crate) count_at: u32,
    pub(crate) frac_from: f32,
    pub(crate) frac_goal: f32,
    pub(crate) frac_at: u32,
    leaving: Vec<Ghost>,
    stack: Vec<Id>,
    pub(crate) scroll: ScrollHandle,
}

impl ReviewCenterState {
    pub(super) fn new() -> Self {
        let frac = 24. / 32.;
        Self {
            auto: true,
            wall: 0,
            ms: 0,
            epoch: 0,
            cycle_wall: 0,
            invoice: false,
            invoice_wall: 0,
            decided: [None; 9],
            skipped: [false; 9],
            selected: Some(Id::Retry),
            hint: 0,
            shown: Some(Id::Retry),
            filter: Filter::All,
            mode: Mode::View,
            draft: 0,
            peek: None,
            hover: None,
            peek_at: 0,
            undo: None,
            press: 0,
            press_at: 0,
            mode_at: 0,
            enter: Enter::First,
            enter_at: 0,
            count_at: 0,
            frac_from: frac,
            frac_goal: frac,
            frac_at: 0,
            leaving: Vec::new(),
            stack: Vec::new(),
            scroll: ScrollHandle::new(),
        }
    }

    pub(super) fn tick(&mut self) {
        self.wall = self.wall.saturating_add(TICK);
        self.expire();
        if !self.auto {
            return;
        }
        let prev = self.ms;
        self.ms = self.ms.saturating_add(TICK);
        if self.ms >= CYCLE {
            self.reset();
            return;
        }
        for (at, act) in SCRIPT {
            if prev < at && self.ms >= at {
                self.play(act);
            }
        }
    }

    pub(crate) fn halt(&mut self) {
        self.auto = false;
    }

    pub(crate) fn approve_click(&mut self) {
        self.auto = false;
        self.approve();
    }

    pub(crate) fn edit_click(&mut self) {
        self.auto = false;
        self.edit();
    }

    pub(crate) fn reject_click(&mut self) {
        self.auto = false;
        self.open_reject();
    }

    pub(crate) fn skip_click(&mut self) {
        self.auto = false;
        self.skip();
    }

    pub(crate) fn save_click(&mut self) {
        self.auto = false;
        self.save();
    }

    pub(crate) fn cancel(&mut self) {
        self.auto = false;
        if self.mode != Mode::View {
            self.draft = 0;
            self.set_mode(Mode::View);
        }
    }

    pub(crate) fn reject_reason(&mut self, reason: u8) {
        self.auto = false;
        if let Some(id) = self.current() {
            self.press(10 + reason);
            self.decide(id, Dec::Rejected(reason), false);
        }
    }

    pub(crate) fn undo(&mut self) {
        self.auto = false;
        let Some(id) = self.stack.pop() else { return };
        self.press(7);
        self.decided[id.ix()] = None;
        self.leaving.retain(|ghost| ghost.id != id);
        self.undo = None;
        self.selected = Some(id);
        if !self.passes(id) {
            self.filter = Filter::All;
        }
        self.count_at = self.wall;
        self.bump_frac();
        self.sync(Enter::Up);
    }

    pub(crate) fn select(&mut self, id: Id) {
        self.auto = false;
        let queue = self.queue();
        let Some(index) = queue.iter().position(|item| *item == id) else { return };
        if self.current() == Some(id) {
            return;
        }
        let current = self.current().and_then(|item| queue.iter().position(|row| *row == item)).unwrap_or(0);
        let kind = if index > current { Enter::Down } else { Enter::Up };
        self.selected = Some(id);
        self.hint = index;
        self.sync(kind);
    }

    pub(crate) fn set_filter(&mut self, filter: Filter) {
        self.auto = false;
        if self.filter == filter {
            return;
        }
        self.filter = filter;
        self.enter = Enter::Fade;
        self.enter_at = self.wall;
        self.sync(Enter::Fade);
    }

    pub(crate) fn show_flag(&mut self, index: u8) {
        self.auto = false;
        self.peek_to(Some(index));
    }

    pub(crate) fn hover(&mut self, index: u8, on: bool) {
        let next = if on {
            Some(index)
        } else if self.hover == Some(index) {
            None
        } else {
            self.hover
        };
        if next != self.hover {
            self.hover = next;
            if on {
                self.peek_at = self.wall;
            }
        }
    }

    pub(crate) fn current(&self) -> Option<Id> {
        let queue = self.queue();
        if queue.is_empty() {
            return None;
        }
        if let Some(id) = self.selected {
            if queue.contains(&id) {
                return Some(id);
            }
        }
        Some(queue[self.hint.min(queue.len() - 1)])
    }

    pub(crate) fn queue(&self) -> Vec<Id> {
        let mut ids: Vec<Id> = IDS.into_iter().filter(|id| self.alive(*id) && self.passes(*id)).collect();
        ids.sort_by_key(|id| (meta(*id).risk.rank(), u32::MAX - self.age(*id)));
        ids
    }

    pub(crate) fn rows(&self) -> Vec<Slot> {
        let mut rows: Vec<Slot> = self.queue().into_iter().map(Slot::Live).collect();
        let mut ghosts: Vec<Ghost> = self.leaving.clone();
        ghosts.sort_by_key(|ghost| ghost.index);
        for ghost in ghosts {
            let at = ghost.index.min(rows.len());
            rows.insert(at, Slot::Leave(ghost));
        }
        rows
    }

    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        let pending: Vec<Id> = IDS.into_iter().filter(|id| self.alive(*id)).collect();
        let high = pending.iter().filter(|id| meta(**id).risk == Risk::High).count();
        let unsure = pending.iter().filter(|id| meta(**id).confidence < 700).count();
        (pending.len(), high, unsure)
    }

    pub(crate) fn progress(&self) -> (u32, u32) {
        let done = self.decided.iter().filter(|item| item.is_some()).count() as u32;
        let pending = IDS.iter().filter(|id| self.alive(**id)).count() as u32;
        let reviewed = REVIEWED + done;
        (reviewed, reviewed + pending)
    }

    pub(crate) fn oldest(&self) -> Option<u32> {
        IDS.into_iter().filter(|id| self.alive(*id)).map(|id| self.age(id)).max()
    }

    pub(crate) fn age(&self, id: Id) -> u32 {
        if id == Id::Invoice {
            return self.wall.saturating_sub(self.invoice_wall);
        }
        meta(id).age0 + self.wall.saturating_sub(self.cycle_wall)
    }

    pub(crate) fn cycle_age(&self) -> u32 {
        self.wall.saturating_sub(self.cycle_wall)
    }

    pub(crate) fn fresh(&self, id: Id) -> Option<u32> {
        if id == Id::Invoice && self.invoice {
            Some(self.wall.saturating_sub(self.invoice_wall))
        } else {
            None
        }
    }

    pub(crate) fn tip_index(&self) -> Option<u8> {
        self.hover.or(self.peek)
    }

    pub(crate) fn pressing(&self, code: u8) -> bool {
        self.press == code && self.wall.saturating_sub(self.press_at) < 220
    }

    fn alive(&self, id: Id) -> bool {
        if id == Id::Invoice && !self.invoice {
            return false;
        }
        self.decided[id.ix()].is_none()
    }

    fn passes(&self, id: Id) -> bool {
        match self.filter {
            Filter::All => true,
            Filter::High => meta(id).risk == Risk::High,
            Filter::Unsure => meta(id).confidence < 700,
        }
    }

    fn reset(&mut self) {
        self.ms = 0;
        self.epoch = self.epoch.wrapping_add(1);
        self.cycle_wall = self.wall;
        self.invoice = false;
        self.decided = [None; 9];
        self.skipped = [false; 9];
        self.selected = Some(Id::Retry);
        self.hint = 0;
        self.shown = Some(Id::Retry);
        self.filter = Filter::All;
        self.mode = Mode::View;
        self.draft = 0;
        self.peek = None;
        self.hover = None;
        self.undo = None;
        self.press = 0;
        self.leaving.clear();
        self.stack.clear();
        self.enter = Enter::First;
        self.enter_at = self.wall;
        self.mode_at = self.wall;
        self.count_at = self.wall;
        self.bump_frac();
        self.scroll.set_offset(point(px(0.), px(0.)));
    }

    fn play(&mut self, act: Act) {
        match act {
            Act::Peek(index) => self.peek_to(index),
            Act::OpenReject => self.open_reject(),
            Act::Reject(reason) => {
                if let Some(id) = self.current() {
                    self.press(10 + reason);
                    self.decide(id, Dec::Rejected(reason), false);
                }
            }
            Act::Edit => self.edit(),
            Act::Arrive => {
                if !self.invoice {
                    self.invoice = true;
                    self.invoice_wall = self.wall;
                }
            }
            Act::Draft(step) => {
                if self.mode == Mode::Edit {
                    self.draft = step;
                }
            }
            Act::Save => self.save(),
            Act::Skip => self.skip(),
            Act::Approve => self.approve(),
        }
    }

    fn approve(&mut self) {
        if self.mode == Mode::Edit {
            self.save();
            return;
        }
        let Some(id) = self.current() else { return };
        self.press(1);
        self.decide(id, Dec::Approved, false);
    }

    fn edit(&mut self) {
        let Some(id) = self.current() else { return };
        if !editable(id) {
            return;
        }
        self.press(2);
        self.peek_to(None);
        self.draft = 0;
        self.set_mode(Mode::Edit);
    }

    fn open_reject(&mut self) {
        self.peek_to(None);
        if self.current().is_none() {
            return;
        }
        self.press(3);
        let next = if self.mode == Mode::Reject { Mode::View } else { Mode::Reject };
        self.set_mode(next);
    }

    fn save(&mut self) {
        if self.mode != Mode::Edit {
            return;
        }
        let Some(id) = self.current() else { return };
        self.press(5);
        self.decide(id, Dec::Approved, self.draft > 0);
    }

    fn skip(&mut self) {
        let queue = self.queue();
        if queue.len() < 2 {
            return;
        }
        let Some(id) = self.current() else { return };
        let Some(index) = queue.iter().position(|item| *item == id) else { return };
        self.press(4);
        self.peek_to(None);
        self.skipped[id.ix()] = true;
        let next = queue[(index + 1) % queue.len()];
        self.selected = Some(next);
        self.hint = (index + 1) % queue.len();
        self.sync(Enter::Down);
    }

    fn decide(&mut self, id: Id, dec: Dec, edited: bool) {
        let queue = self.queue();
        let index = queue.iter().position(|item| *item == id).unwrap_or(self.hint);
        self.hint = index;
        self.decided[id.ix()] = Some(dec);
        self.stack.push(id);
        self.leaving.push(Ghost { id, index, at: self.wall, approved: matches!(dec, Dec::Approved) });
        self.undo = Some(Undo {
            approved: matches!(dec, Dec::Approved),
            edited,
            reason: match dec {
                Dec::Rejected(reason) => Some(reason),
                Dec::Approved => None,
            },
            at: self.wall,
        });
        self.count_at = self.wall;
        self.bump_frac();
        self.selected = None;
        self.draft = 0;
        self.peek = None;
        self.hover = None;
        self.set_mode(Mode::View);
        self.sync(Enter::Decide);
    }

    fn sync(&mut self, kind: Enter) {
        let next = self.current();
        if next != self.shown {
            self.shown = next;
            self.enter = kind;
            self.enter_at = self.wall;
            self.set_mode(Mode::View);
            self.peek = None;
            self.hover = None;
            self.draft = 0;
        }
        if let Some(id) = next {
            self.selected = Some(id);
            if let Some(index) = self.queue().iter().position(|item| *item == id) {
                self.hint = index;
            }
        }
        self.follow();
    }

    fn follow(&mut self) {
        let top = self.hint as f32 * 64.;
        let y = if top + 64. > 470. { top + 72. - 470. } else { 0. };
        self.scroll.set_offset(point(px(0.), px(-y)));
    }

    fn set_mode(&mut self, mode: Mode) {
        if self.mode != mode {
            self.mode = mode;
            self.mode_at = self.wall;
        }
    }

    fn peek_to(&mut self, index: Option<u8>) {
        if self.peek != index {
            self.peek = index;
            self.peek_at = self.wall;
        }
    }

    fn press(&mut self, code: u8) {
        self.press = code;
        self.press_at = self.wall;
    }

    fn expire(&mut self) {
        if self.undo.is_some_and(|undo| self.wall.saturating_sub(undo.at) >= 6_000) {
            self.undo = None;
        }
        if self.press != 0 && self.wall.saturating_sub(self.press_at) >= 220 {
            self.press = 0;
        }
        let wall = self.wall;
        self.leaving.retain(|ghost| wall.saturating_sub(ghost.at) < CLOSE_HOLD);
    }

    fn bump_frac(&mut self) {
        let target = {
            let (reviewed, total) = self.progress();
            if total == 0 { 0. } else { reviewed as f32 / total as f32 }
        };
        if (target - self.frac_goal).abs() < 0.000_1 {
            return;
        }
        let age = (self.wall.saturating_sub(self.frac_at) as f32 / 700.).clamp(0., 1.);
        self.frac_from += (self.frac_goal - self.frac_from) * age;
        self.frac_goal = target;
        self.frac_at = self.wall;
    }
}
