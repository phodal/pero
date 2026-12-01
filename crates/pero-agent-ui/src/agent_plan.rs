//! Agent Plan — review the steps, then watch them run.
//!
//! The script matches the affectUI demo: hold the draft, move the memo up,
//! run, fail slides once, retry, then loop. `tick` is the clock (50ms).
//! Pointer and key input set `auto` off and drop the scripted events.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_plan_mark::{
    card_shadow, caret, ease_css, ease_out, field, foot, glyph, hue, icon_box, nums, pop, precise,
    retry_btn, reveal_at, rise, shade, skin_of, spinner, Mark, Skin, CHECK,
};
use super::gallery::Gallery;
use super::lanes::Look;

const TITLE: &str = "Prepare the Q3 board update";
const LEAD: f32 = 350.;
const HOLD: f32 = 1700.;
const RETRY_LEAD: f32 = 250.;
const NONE: f32 = -1.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Draft,
    Running,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Pending,
    Active,
    Failed,
    Done,
    Skipped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Swap,
    Run,
    RetryClick,
    Begin,
    Finish,
    Resume,
    Restart,
    Reset,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hot {
    None,
    Step(u32),
    Grip(u32),
    Remove(u32),
    Add,
    Again,
}

struct When {
    at: f32,
    kind: Kind,
}

struct Fade {
    from: f32,
    to: f32,
    at: f32,
    ms: f32,
    delay: f32,
    css: bool,
}

impl Fade {
    fn hold(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            at: NONE,
            ms: 420.,
            delay: 0.,
            css: false,
        }
    }
    fn get(&self, clock: f32) -> f32 {
        if self.at < 0. {
            return self.to;
        }
        let t = ((clock - self.at - self.delay) / self.ms.max(1.)).clamp(0., 1.);
        let eased = if self.css { ease_css(t) } else { ease_out(t) };
        self.from + (self.to - self.from) * eased
    }
    fn aim(&mut self, to: f32, clock: f32, ms: f32, delay: f32, css: bool) {
        let from = self.get(clock);
        *self = Self {
            from,
            to,
            at: clock,
            ms,
            delay,
            css,
        };
    }
}

pub(super) struct Step {
    id: u32,
    slug: &'static str,
    title: String,
    detail: &'static str,
    tool: &'static str,
    pub(super) phase: Phase,
    prev_phase: Phase,
    error: String,
    duration: f32,
    active_at: f32,
    drew_at: f32,
    phase_at: f32,
    nudge: f32,
    nudge_at: f32,
    born: bool,
    dying_at: f32,
}

impl Step {
    fn new(
        id: u32,
        slug: &'static str,
        title: &str,
        detail: &'static str,
        tool: &'static str,
    ) -> Self {
        Self {
            id,
            slug,
            title: title.to_string(),
            detail,
            tool,
            phase: Phase::Pending,
            prev_phase: Phase::Pending,
            error: String::new(),
            duration: NONE,
            active_at: NONE,
            drew_at: NONE,
            phase_at: NONE,
            nudge: 0.,
            nudge_at: NONE,
            born: false,
            dying_at: NONE,
        }
    }
    fn bare(id: u32, title: String) -> Self {
        let mut step = Self::new(id, "", &title, "", "");
        step.born = true;
        step
    }
    fn clear_exec(&mut self) {
        self.phase = Phase::Pending;
        self.prev_phase = Phase::Pending;
        self.phase_at = NONE;
        self.error.clear();
        self.duration = NONE;
        self.active_at = NONE;
        self.drew_at = NONE;
    }
}

struct Drag {
    from: usize,
    to: usize,
    y0: f32,
    dy: f32,
    tops: Vec<f32>,
    heights: Vec<f32>,
    clean: bool,
}

pub(super) struct AgentPlanState {
    pub(super) auto: bool,
    pub(super) clock: f32,
    pub(super) steps: Vec<Step>,
    next_id: u32,
    pub(super) mode: Mode,
    events: Vec<When>,
    fail_armed: bool,
    pub(super) run_at: f32,
    pub(super) done_ms: f32,
    pub(super) done_at: f32,
    retry_id: u32,
    on_draft: bool,
    inset: Fade,
    tail_h: Fade,
    tail_o: Fade,
    rail: Fade,
    editing: Option<u32>,
    edit: String,
    edit_all: bool,
    add: String,
    add_on: bool,
    focus: Option<u32>,
    hot: Hot,
    drag: Option<Drag>,
    prev: Vec<u32>,
    prev_at: f32,
}

impl AgentPlanState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            clock: 0.,
            steps: seed(),
            next_id: 6,
            mode: Mode::Draft,
            events: Vec::new(),
            fail_armed: true,
            run_at: NONE,
            done_ms: 0.,
            done_at: NONE,
            retry_id: 0,
            on_draft: true,
            inset: Fade::hold(1.),
            tail_h: Fade::hold(1.),
            tail_o: Fade::hold(1.),
            rail: Fade::hold(0.),
            editing: None,
            edit: String::new(),
            edit_all: false,
            add: String::new(),
            add_on: false,
            focus: None,
            hot: Hot::None,
            drag: None,
            prev: Vec::new(),
            prev_at: NONE,
        };
        state.arm();
        state
    }

    pub(super) fn tick(&mut self) {
        self.clock += 50.;
        self.sweep();
        for _ in 0..12 {
            let Some(index) = self.due() else { break };
            let kind = self.events.remove(index).kind;
            self.dispatch(kind);
        }
    }

    fn due(&self) -> Option<usize> {
        self.events
            .iter()
            .enumerate()
            .filter(|(_, event)| event.at <= self.clock)
            .min_by(|a, b| a.1.at.total_cmp(&b.1.at))
            .map(|(index, _)| index)
    }

    fn dispatch(&mut self, kind: Kind) {
        match kind {
            Kind::Swap => self.swap_memo(),
            Kind::Run => self.start_run(),
            Kind::RetryClick => {
                if let Some(id) = self
                    .steps
                    .iter()
                    .find(|step| step.phase == Phase::Failed)
                    .map(|step| step.id)
                {
                    self.retry(id);
                }
            }
            Kind::Begin => {
                if !self.steps.is_empty() {
                    self.activate(0);
                }
            }
            Kind::Finish => self.finish(),
            Kind::Resume => self.resume(),
            Kind::Restart => self.restart(),
            Kind::Reset => self.reset_draft(),
        }
    }

    fn arm(&mut self) {
        self.events
            .retain(|event| !matches!(event.kind, Kind::Swap | Kind::Run));
        let t = self.clock;
        self.events.push(When {
            at: t + 1500.,
            kind: Kind::Swap,
        });
        self.events.push(When {
            at: t + 3000.,
            kind: Kind::Run,
        });
    }

    fn take_over(&mut self) {
        if !self.auto {
            return;
        }
        self.auto = false;
        self.events.retain(|event| {
            !matches!(
                event.kind,
                Kind::Swap | Kind::Run | Kind::RetryClick | Kind::Restart
            )
        });
        if self.mode == Mode::Done {
            self.events.push(When {
                at: self.clock + 1200.,
                kind: Kind::Reset,
            });
        }
    }

    pub(super) fn pointer(&mut self) {
        self.take_over();
        if self.editing.is_some() {
            self.commit_edit(true);
        }
    }

    pub(super) fn hot_again(&self) -> bool {
        matches!(self.hot, Hot::Again)
    }

    pub(super) fn hover_again(&mut self, on: bool) {
        if on {
            self.hot = Hot::Again;
        } else if matches!(self.hot, Hot::Again) {
            self.hot = Hot::None;
        }
    }

    pub(super) fn start_run(&mut self) {
        if !self.steps.iter().any(|step| step.dying_at < 0.) {
            return;
        }
        self.events
            .retain(|event| matches!(event.kind, Kind::Swap | Kind::Run));
        self.steps.retain(|step| step.dying_at < 0.);
        self.fail_armed = true;
        for step in &mut self.steps {
            step.clear_exec();
        }
        self.run_at = self.clock;
        self.done_ms = 0.;
        self.done_at = NONE;
        self.editing = None;
        self.add_on = false;
        self.drag = None;
        self.mode = Mode::Running;
        self.sync_motion();
        self.events.push(When {
            at: self.clock + LEAD,
            kind: Kind::Begin,
        });
    }

    fn activate(&mut self, index: usize) {
        let Some(step) = self.steps.get_mut(index) else {
            return;
        };
        let ms = step_ms(step.slug);
        let clock = self.clock;
        set_phase(step, Phase::Active, clock);
        step.error.clear();
        step.active_at = clock;
        self.events.retain(|event| event.kind != Kind::Finish);
        self.events.push(When {
            at: clock + ms,
            kind: Kind::Finish,
        });
    }

    fn finish(&mut self) {
        let Some(index) = self
            .steps
            .iter()
            .position(|step| step.phase == Phase::Active)
        else {
            return;
        };
        let slug = self.steps[index].slug;
        if slug == "slides" && self.fail_armed {
            self.fail_armed = false;
            let clock = self.clock;
            let step = &mut self.steps[index];
            set_phase(step, Phase::Failed, clock);
            step.error = "Slides API timed out after 30s".into();
            step.active_at = NONE;
            if self.auto {
                self.events.push(When {
                    at: self.clock + HOLD,
                    kind: Kind::RetryClick,
                });
            }
            return;
        }
        let clock = self.clock;
        let step = &mut self.steps[index];
        let started = step.active_at;
        set_phase(step, Phase::Done, clock);
        step.duration = if started < 0. { 0. } else { clock - started };
        step.drew_at = clock;
        step.error.clear();
        if index + 1 >= self.steps.len() {
            self.complete();
        } else {
            self.activate(index + 1);
        }
    }

    fn complete(&mut self) {
        self.mode = Mode::Done;
        self.done_ms = if self.run_at < 0. {
            0.
        } else {
            self.clock - self.run_at
        };
        self.done_at = self.clock;
        self.sync_motion();
        let kind = if self.auto {
            Kind::Restart
        } else {
            Kind::Reset
        };
        let wait = if self.auto { 3600. } else { 3200. };
        self.events.push(When {
            at: self.clock + wait,
            kind,
        });
    }

    pub(super) fn retry(&mut self, id: u32) {
        self.events
            .retain(|event| matches!(event.kind, Kind::Swap | Kind::Run | Kind::Restart));
        let Some(index) = self.steps.iter().position(|step| step.id == id) else {
            return;
        };
        let clock = self.clock;
        for step in self.steps.iter_mut().skip(index) {
            if step.phase != Phase::Pending {
                set_phase(step, Phase::Pending, clock);
            }
            step.error.clear();
            step.duration = NONE;
            step.active_at = NONE;
            step.drew_at = NONE;
        }
        self.retry_id = id;
        self.mode = Mode::Running;
        self.events.push(When {
            at: clock + RETRY_LEAD,
            kind: Kind::Resume,
        });
    }

    fn resume(&mut self) {
        let Some(index) = self.steps.iter().position(|step| step.id == self.retry_id) else {
            return;
        };
        self.activate(index);
    }

    fn restart(&mut self) {
        self.events.clear();
        self.steps = seed();
        self.next_id = 6;
        self.mode = Mode::Draft;
        self.run_at = NONE;
        self.done_ms = 0.;
        self.done_at = NONE;
        self.editing = None;
        self.edit.clear();
        self.add.clear();
        self.add_on = false;
        self.focus = None;
        self.drag = None;
        self.hot = Hot::None;
        self.prev_at = NONE;
        self.sync_motion();
        if self.auto {
            self.arm();
        }
    }

    fn reset_draft(&mut self) {
        self.events
            .retain(|event| matches!(event.kind, Kind::Swap | Kind::Run));
        for step in &mut self.steps {
            step.clear_exec();
        }
        self.mode = Mode::Draft;
        self.run_at = NONE;
        self.done_ms = 0.;
        self.done_at = NONE;
        self.drag = None;
        self.sync_motion();
    }

    pub(super) fn cancel(&mut self) {
        self.events.clear();
        self.steps = seed();
        self.next_id = 6;
        self.mode = Mode::Draft;
        self.run_at = NONE;
        self.done_ms = 0.;
        self.done_at = NONE;
        self.editing = None;
        self.edit.clear();
        self.add.clear();
        self.add_on = false;
        self.focus = None;
        self.drag = None;
        self.prev_at = NONE;
        self.hot = Hot::None;
        self.sync_motion();
    }

    fn swap_memo(&mut self) {
        let Some(from) = self.steps.iter().position(|step| step.slug == "memo") else {
            return;
        };
        self.relocate(from, from.saturating_sub(1));
    }

    fn relocate(&mut self, from: usize, to: usize) {
        if from == to || from >= self.steps.len() || to >= self.steps.len() {
            return;
        }
        self.prev = self.steps.iter().map(|step| step.id).collect();
        self.prev_at = self.clock;
        for step in &mut self.steps {
            step.nudge = 0.;
            step.nudge_at = NONE;
        }
        let step = self.steps.remove(from);
        self.steps.insert(to, step);
    }

    fn sync_motion(&mut self) {
        let draft = self.mode == Mode::Draft;
        if draft == self.on_draft {
            return;
        }
        let clock = self.clock;
        self.inset
            .aim(if draft { 1. } else { 0. }, clock, 420., 0., false);
        self.tail_h
            .aim(if draft { 1. } else { 0. }, clock, 420., 0., false);
        self.tail_o
            .aim(if draft { 1. } else { 0. }, clock, 260., 0., true);
        self.rail.aim(
            if draft { 0. } else { 1. },
            clock,
            300.,
            if draft { 0. } else { 240. },
            true,
        );
        self.on_draft = draft;
    }

    fn sweep(&mut self) {
        let clock = self.clock;
        self.steps
            .retain(|step| step.dying_at < 0. || clock - step.dying_at < 260.);
    }

    fn begin_edit(&mut self, id: u32) {
        if self.mode != Mode::Draft {
            return;
        }
        let Some(step) = self
            .steps
            .iter()
            .find(|step| step.id == id && step.dying_at < 0.)
        else {
            return;
        };
        self.edit = step.title.clone();
        self.edit_all = true;
        self.editing = Some(id);
        self.add_on = false;
        self.focus = Some(id);
    }

    fn commit_edit(&mut self, keep: bool) {
        let Some(id) = self.editing.take() else {
            return;
        };
        if !keep {
            return;
        }
        let title = self.edit.trim().to_string();
        if title.is_empty() {
            return;
        }
        if let Some(step) = self.steps.iter_mut().find(|step| step.id == id) {
            step.title = title;
        }
    }

    fn commit_add(&mut self) {
        let title = self.add.trim().to_string();
        if title.is_empty() || self.mode != Mode::Draft {
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.steps.push(Step::bare(id, title));
        self.add.clear();
        self.focus = Some(id);
    }

    fn remove_step(&mut self, id: u32) {
        if self.mode != Mode::Draft {
            return;
        }
        let Some(index) = self
            .steps
            .iter()
            .position(|step| step.id == id && step.dying_at < 0.)
        else {
            return;
        };
        self.steps[index].dying_at = self.clock;
        if self.editing == Some(id) {
            self.editing = None;
        }
        if self.focus == Some(id) {
            self.focus = self
                .steps
                .get(index + 1)
                .or_else(|| self.steps.get(index.wrapping_sub(1)))
                .map(|step| step.id);
        }
    }

    fn start_drag(&mut self, id: u32, y: f32, clean: bool) {
        if self.mode != Mode::Draft
            || self.editing.is_some()
            || self.steps.iter().any(|step| step.dying_at >= 0.)
        {
            return;
        }
        let Some(from) = self.steps.iter().position(|step| step.id == id) else {
            return;
        };
        let mut tops = Vec::new();
        let mut heights = Vec::new();
        let mut cursor = pad_top(clean);
        for step in &self.steps {
            tops.push(cursor);
            let h = shown_h(step, self.clock, clean, self.inset.get(self.clock));
            heights.push(h);
            cursor += h;
        }
        self.prev_at = NONE;
        for step in &mut self.steps {
            step.nudge = 0.;
            step.nudge_at = NONE;
        }
        self.drag = Some(Drag {
            from,
            to: from,
            y0: y,
            dy: 0.,
            tops,
            heights,
            clean,
        });
    }

    fn drag_to(&mut self, y: f32) {
        let Some(drag) = &mut self.drag else { return };
        let n = drag.tops.len();
        if n == 0 {
            return;
        }
        let from = drag.from;
        let min = drag.tops[0] - drag.tops[from];
        let last = n - 1;
        let max = drag.tops[last] + drag.heights[last] - (drag.tops[from] + drag.heights[from]);
        drag.dy = (y - drag.y0).clamp(min, max);
        let center = drag.tops[from] + drag.dy + drag.heights[from] / 2.;
        let mut to = 0;
        for index in 0..n {
            if index != from && drag.tops[index] + drag.heights[index] / 2. < center {
                to += 1;
            }
        }
        drag.to = to;
    }

    fn end_drag(&mut self) {
        let Some(drag) = self.drag.take() else { return };
        if drag.to == drag.from || drag.tops.len() != self.steps.len() {
            return;
        }
        let old: Vec<(u32, f32)> = self
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| (step.id, drag.tops[index] + drag_shift(&drag, index)))
            .collect();
        let step = self.steps.remove(drag.from);
        self.steps.insert(drag.to, step);
        self.prev_at = NONE;
        let mut y = pad_top(drag.clean);
        let clock = self.clock;
        for step in &mut self.steps {
            let old_y = old
                .iter()
                .find(|(id, _)| *id == step.id)
                .map(|(_, top)| *top)
                .unwrap_or(y);
            step.nudge = old_y - y;
            step.nudge_at = clock;
            y += shown_h(step, clock, drag.clean, self.inset.get(clock));
        }
    }

    fn on_step_key(&mut self, id: u32, key: &str, alt: bool, control: bool, ch: Option<&str>) {
        self.take_over();
        if control
            || self
                .steps
                .iter()
                .any(|step| step.id == id && step.dying_at >= 0.)
        {
            return;
        }
        if self.editing == Some(id) {
            if key == "enter" {
                self.commit_edit(true);
            } else if key == "escape" {
                self.commit_edit(false);
            } else {
                type_into(&mut self.edit, &mut self.edit_all, key, ch);
            }
            return;
        }
        if self.mode != Mode::Draft {
            return;
        }
        if alt && (key == "up" || key == "down") {
            if let Some(index) = self.steps.iter().position(|step| step.id == id) {
                let to = if key == "up" {
                    index.saturating_sub(1)
                } else {
                    (index + 1).min(self.steps.len().saturating_sub(1))
                };
                self.relocate(index, to);
            }
        } else if key == "enter" || key == "f2" {
            self.begin_edit(id);
        } else if key == "backspace" || key == "delete" {
            self.remove_step(id);
        }
    }

    fn on_add_key(&mut self, key: &str, control: bool, ch: Option<&str>) {
        self.take_over();
        if control {
            return;
        }
        self.commit_edit(true);
        self.add_on = true;
        if self.mode != Mode::Draft {
            return;
        }
        if key == "enter" {
            self.commit_add();
            return;
        }
        if key == "escape" {
            self.add.clear();
            return;
        }
        if key == "up" && self.add.is_empty() {
            self.add_on = false;
            self.focus = self
                .steps
                .iter()
                .rev()
                .find(|step| step.dying_at < 0.)
                .map(|step| step.id);
            return;
        }
        let mut all = false;
        type_into(&mut self.add, &mut all, key, ch);
    }
}

fn set_phase(step: &mut Step, phase: Phase, clock: f32) {
    if step.phase == phase {
        return;
    }
    step.prev_phase = step.phase;
    step.phase = phase;
    step.phase_at = clock;
}

fn type_into(buf: &mut String, all: &mut bool, key: &str, ch: Option<&str>) {
    if key == "backspace" || key == "delete" {
        if *all {
            buf.clear();
            *all = false;
        } else {
            buf.pop();
        }
        return;
    }
    let Some(ch) = ch else { return };
    let mut chars = ch.chars();
    let Some(c) = chars.next() else { return };
    if chars.next().is_some() || c.is_control() {
        return;
    }
    if *all {
        buf.clear();
        *all = false;
    }
    if buf.chars().count() < 160 {
        buf.push(c);
    }
}

fn seed() -> Vec<Step> {
    const ROWS: &[(&str, &str, &str, &str)] = &[
        (
            "revenue",
            "Pull Q3 revenue and ARR",
            "Monthly revenue, ARR and net retention",
            "stripe.query",
        ),
        (
            "launches",
            "Summarize product launches",
            "Shipped projects and adoption",
            "linear.search",
        ),
        (
            "slides",
            "Build the KPI slides",
            "Six charts in the board template",
            "slides.create",
        ),
        (
            "memo",
            "Draft the board memo",
            "One page, wins, risks and asks",
            "docs.write",
        ),
        (
            "email",
            "Send the draft to Maya for review",
            "",
            "gmail.draft",
        ),
    ];
    ROWS.iter()
        .enumerate()
        .map(|(index, row)| Step::new(index as u32 + 1, row.0, row.1, row.2, row.3))
        .collect()
}

fn step_ms(slug: &str) -> f32 {
    match slug {
        "revenue" => 1300.,
        "launches" => 1100.,
        "slides" => 1400.,
        "memo" => 1250.,
        "email" => 900.,
        _ => 1200.,
    }
}

fn pad_top(clean: bool) -> f32 {
    if clean {
        0.
    } else {
        2.
    }
}

fn row_base(step: &Step, clean: bool) -> f32 {
    let bare = step.detail.is_empty() && step.tool.is_empty();
    if clean {
        if bare {
            36.
        } else {
            54.
        }
    } else if bare {
        40.
    } else {
        60.
    }
}

fn phase_h(step: &Step, phase: Phase, clean: bool) -> f32 {
    let extra = if phase == Phase::Failed {
        if clean {
            58.
        } else {
            60.
        }
    } else {
        0.
    };
    row_base(step, clean) + extra
}

fn shown_h(step: &Step, clock: f32, clean: bool, draft_t: f32) -> f32 {
    let now = phase_h(step, step.phase, clean);
    let prev = phase_h(step, step.prev_phase, clean);
    let grown = if step.phase_at < 0. {
        now
    } else {
        let t = ease_out(((clock - step.phase_at) / 260.).clamp(0., 1.));
        prev + (now - prev) * t
    };
    // Default's remove control is 24px tall with margin-top -2px, so a bare
    // draft row is 2px taller than the 20px title line.
    let bare = step.detail.is_empty() && step.tool.is_empty();
    let full = grown + if !clean && bare { 2. * draft_t } else { 0. };
    if step.dying_at < 0. {
        return full;
    }
    full * (1. - ease_out(((clock - step.dying_at) / 260.).clamp(0., 1.)))
}

fn dying_opacity(step: &Step, clock: f32) -> f32 {
    if step.dying_at < 0. {
        1.
    } else {
        1. - ease_css(((clock - step.dying_at) / 180.).clamp(0., 1.))
    }
}

fn nudge_off(step: &Step, clock: f32) -> f32 {
    if step.nudge_at < 0. {
        return 0.;
    }
    step.nudge * (1. - ease_out(((clock - step.nudge_at) / 420.).clamp(0., 1.)))
}

fn order_off(state: &AgentPlanState, id: u32, clean: bool) -> f32 {
    if state.prev_at < 0. {
        return 0.;
    }
    let t = ease_out(((state.clock - state.prev_at) / 420.).clamp(0., 1.));
    if t >= 1. {
        return 0.;
    }
    let Some(old) = state.prev.iter().position(|item| *item == id) else {
        return 0.;
    };
    let Some(new) = state.steps.iter().position(|step| step.id == id) else {
        return 0.;
    };
    (y_of(&state.prev, old, state, clean) - y_of_now(new, state, clean)) * (1. - t)
}

fn y_of(order: &[u32], index: usize, state: &AgentPlanState, clean: bool) -> f32 {
    order
        .iter()
        .take(index)
        .filter_map(|id| state.steps.iter().find(|step| step.id == *id))
        .map(|step| shown_h(step, state.clock, clean, state.inset.get(state.clock)))
        .sum()
}

fn y_of_now(index: usize, state: &AgentPlanState, clean: bool) -> f32 {
    state
        .steps
        .iter()
        .take(index)
        .map(|step| shown_h(step, state.clock, clean, state.inset.get(state.clock)))
        .sum()
}

fn drag_shift(drag: &Drag, index: usize) -> f32 {
    if index == drag.from {
        return drag.dy;
    }
    let h = drag.heights.get(drag.from).copied().unwrap_or(0.);
    if drag.from < drag.to && index > drag.from && index <= drag.to {
        -h
    } else if drag.to < drag.from && index >= drag.to && index < drag.from {
        h
    } else {
        0.
    }
}

fn row_top(state: &AgentPlanState, index: usize, clean: bool) -> f32 {
    if let Some(drag) = &state.drag {
        return drag.tops.get(index).copied().unwrap_or(0.) + drag_shift(drag, index);
    }
    let step = &state.steps[index];
    pad_top(clean)
        + y_of_now(index, state, clean)
        + order_off(state, step.id, clean)
        + nudge_off(step, state.clock)
}

pub(super) fn agent_plan_view(
    state: &AgentPlanState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = look == Look::Clean;
    let sk = skin_of(clean);
    let card_w = if clean { 440. } else { 452. };
    let row_w = card_w - 12.;
    let inset = (if clean { 10. } else { 14. })
        + (30. - if clean { 10. } else { 14. }) * state.inset.get(state.clock);
    let mut root = div()
        .id("agent-plan")
        .w(px(if clean { 440. } else { 460. }))
        .relative()
        .font_family("Inter")
        .text_size(px(if clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(if clean { sk.ink } else { sk.text })
        .focusable()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _, _, cx| {
                g.agent_plan.take_over();
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
            if g.agent_plan.drag.is_some() {
                g.agent_plan.drag_to(f32::from(ev.position.y));
                cx.notify();
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|g, _: &MouseUpEvent, _, cx| {
                if g.agent_plan.drag.is_some() {
                    g.agent_plan.end_drag();
                    cx.notify();
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|g, _: &MouseUpEvent, _, cx| {
                if g.agent_plan.drag.is_some() {
                    g.agent_plan.end_drag();
                    cx.notify();
                }
            }),
        )
        .on_key_down(cx.listener(|g, _, _, cx| {
            g.agent_plan.take_over();
            cx.notify();
        }));
    if !clean {
        root = root.p(px(4.)).rounded(px(20.)).bg(sk.tray);
    }
    if state.drag.is_some() {
        root = root.cursor(CursorStyle::ClosedHand);
    }
    let card = div()
        .w(px(card_w))
        .rounded(px(if clean { 10. } else { 16. }))
        .bg(sk.card)
        .shadow(card_shadow(&sk))
        .flex()
        .flex_col()
        .child(head(state, &sk))
        .child(list(state, &sk, row_w, inset, cx))
        .child(tail(state, &sk, inset, cx))
        .child(foot(state, &sk, cx));
    root = root.child(card);
    if state.drag.is_some() {
        root = root.child(
            div()
                .id("plan-drag")
                .absolute()
                .inset_0()
                .bg(hue(0x00000000))
                .on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
                    g.agent_plan.drag_to(f32::from(ev.position.y));
                    cx.notify();
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|g, _: &MouseUpEvent, _, cx| {
                        g.agent_plan.end_drag();
                        cx.notify();
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|g, _: &MouseUpEvent, _, cx| {
                        g.agent_plan.end_drag();
                        cx.notify();
                    }),
                ),
        );
    }
    root.into_any_element()
}

fn head(state: &AgentPlanState, sk: &Skin) -> AnyElement {
    let n = state.steps.len();
    let word = if n == 1 { "step" } else { "steps" };
    let icon = if sk.clean { 16. } else { 13. };
    let mut meta = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .min_h(px(if sk.clean { 16. } else { 18. }))
        .text_size(px(if sk.clean { 12. } else { 12.5 }))
        .line_height(px(if sk.clean { 16. } else { 18. }))
        .text_color(sk.muted)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(if sk.clean { 6. } else { 7. }))
                .flex_none()
                .font_features(nums())
                .child(icon_box(
                    icon,
                    glyph(
                        Mark::List,
                        if sk.clean { 1.1 } else { 1.5 },
                        sk.icon,
                        sk.icon,
                        1.,
                    ),
                ))
                .child(format!("Plan · {n} {word}")),
        );
    if state.mode == Mode::Draft {
        meta = meta.child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap(px(if sk.clean { 6. } else { 5. }))
                .flex_none()
                .font_features(nums())
                .child(icon_box(
                    icon,
                    glyph(
                        Mark::Clock,
                        if sk.clean { 1.1 } else { 1.4 },
                        sk.icon,
                        sk.icon,
                        1.,
                    ),
                ))
                .child("~2 min"),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(if sk.clean { 16. } else { 18. }))
        .pt(px(16.))
        .pb(px(if sk.clean { 10. } else { 8. }))
        .child(meta)
        .child(
            div()
                .text_size(px(15.))
                .line_height(px(if sk.clean { 24. } else { 22. }))
                .font_weight(if sk.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(if sk.clean { sk.strong } else { sk.ink })
                .child(TITLE),
        )
        .into_any_element()
}

fn list(
    state: &AgentPlanState,
    sk: &Skin,
    row_w: f32,
    inset: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = sk.clean;
    let body: f32 = if let Some(drag) = &state.drag {
        drag.heights.iter().sum()
    } else {
        state
            .steps
            .iter()
            .map(|step| shown_h(step, state.clock, clean, state.inset.get(state.clock)))
            .sum()
    };
    let mut rows: Vec<AnyElement> = Vec::new();
    let mut dragged = None;
    let drag_at = state.drag.as_ref().map(|drag| drag.from);
    for index in 0..state.steps.len() {
        let row = step_row(
            state,
            sk,
            index,
            row_top(state, index, clean),
            row_w,
            inset,
            cx,
        );
        if drag_at == Some(index) {
            dragged = Some(row);
        } else {
            rows.push(row);
        }
    }
    if let Some(row) = dragged {
        rows.push(row);
    }
    div()
        .relative()
        .w_full()
        .h(px(pad_top(clean) + body + 6.))
        .children(rows)
        .into_any_element()
}

fn step_row(
    state: &AgentPlanState,
    sk: &Skin,
    index: usize,
    top: f32,
    row_w: f32,
    inset: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let step = &state.steps[index];
    let (id, clean, clock) = (step.id, sk.clean, state.clock);
    let h = shown_h(step, clock, clean, state.inset.get(clock));
    let dragging = state.drag.as_ref().is_some_and(|drag| drag.from == index);
    let hot = matches!(state.hot, Hot::Step(x) | Hot::Grip(x) | Hot::Remove(x) if x == id);
    let focused = state.focus == Some(id) && state.mode == Mode::Draft;
    let draft = state.mode == Mode::Draft;
    let mut row = div()
        .id(format!("plan-step-{id}"))
        .focusable()
        .on_key_down(cx.listener(move |g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.as_str();
            let mods = &ev.keystroke.modifiers;
            g.agent_plan.on_step_key(
                id,
                key,
                mods.alt,
                mods.control || mods.platform,
                ev.keystroke.key_char.as_deref(),
            );
            cx.stop_propagation();
            cx.notify();
        }))
        .absolute()
        .left(px(6.))
        .top(px(top))
        .w(px(row_w))
        .h(px(h.max(0.)))
        .rounded(px(if clean { 6. } else { 10. }))
        .opacity(dying_opacity(step, clock))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                if !matches!(g.agent_plan.hot, Hot::Grip(x) | Hot::Remove(x) if x == id) {
                    g.agent_plan.hot = Hot::Step(id);
                }
            } else if matches!(g.agent_plan.hot, Hot::Step(x) if x == id) {
                g.agent_plan.hot = Hot::None;
            }
            cx.notify();
        }));
    if step.dying_at >= 0. {
        row = row.overflow_hidden();
    }
    if dragging {
        row = row.bg(sk.card).shadow(if clean {
            vec![
                shade(0., 0., 0., 0.5, hue(0x00000014), false),
                shade(0., 12., 28., -10., hue(0x00000029), false),
                shade(0., 1., 2., 0., hue(0x0000000d), false),
            ]
        } else {
            vec![
                shade(0., 0., 0., 1., sk.line, true),
                shade(0., 1., 2., 0., hue(0x0000000f), false),
                shade(0., 12., 28., -10., hue(0x00000033), false),
            ]
        });
    } else if draft && hot {
        row = row.bg(if clean { sk.wash } else { sk.fill });
    }
    if focused && !dragging {
        row = row.shadow(vec![shade(0., 0., 0., 2., sk.focus, true)]);
    }
    let body = div()
        .relative()
        .size_full()
        .flex()
        .items_start()
        .pl(px(inset))
        .pr(px(10.))
        .pt(px(if clean { 8. } else { 10. }))
        .pb(px(if clean { 8. } else { 10. }))
        .gap(px(if clean { 10. } else { 12. }))
        .child(marker(step, index, draft, clock, sk))
        .child(main_col(state, sk, index, cx))
        .child(aside(state, sk, index, cx))
        .children(rail(state, sk, index, h));
    let body = if step.born {
        rise(
            format!("ap-enter-{id}"),
            380,
            6.,
            ease_out,
            body.into_any_element(),
        )
    } else {
        body.into_any_element()
    };
    let mut row = row.child(body);
    if draft && step.dying_at < 0. {
        row = row.child(grip(state, sk, id, dragging, cx));
    }
    row.into_any_element()
}

fn grip(
    state: &AgentPlanState,
    sk: &Skin,
    id: u32,
    dragging: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let shown = dragging
        || state.focus == Some(id)
        || matches!(state.hot, Hot::Step(x) | Hot::Grip(x) | Hot::Remove(x) if x == id);
    let gripped = matches!(state.hot, Hot::Grip(x) if x == id) || dragging;
    let clean = sk.clean;
    let mut el = div()
        .id(format!("plan-grip-{id}"))
        .absolute()
        .top(px(if clean { 8. } else { 9. }))
        .left(px(6.))
        .w(px(18.))
        .h(px(if clean { 20. } else { 22. }))
        .rounded(px(if clean { 5. } else { 5. }))
        .flex()
        .items_center()
        .justify_center()
        .opacity(if shown { 1. } else { 0. })
        .cursor(if dragging {
            CursorStyle::ClosedHand
        } else {
            CursorStyle::OpenHand
        })
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.agent_plan.hot = Hot::Grip(id);
            } else if matches!(g.agent_plan.hot, Hot::Grip(x) if x == id) {
                g.agent_plan.hot = Hot::Step(id);
            }
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |g, ev: &MouseDownEvent, _, cx| {
                let clean = g.look == Look::Clean;
                g.agent_plan.pointer();
                g.agent_plan.start_drag(id, f32::from(ev.position.y), clean);
                cx.notify();
            }),
        )
        .child(icon_box(
            if clean { 16. } else { 14. },
            glyph(
                Mark::Grip,
                1.,
                if gripped {
                    if clean {
                        sk.icon
                    } else {
                        sk.text
                    }
                } else {
                    sk.faint
                },
                sk.faint,
                1.,
            ),
        ));
    if gripped {
        el = el.bg(if clean { sk.fill } else { sk.press });
    }
    el.into_any_element()
}

fn marker(step: &Step, index: usize, draft: bool, clock: f32, sk: &Skin) -> AnyElement {
    let phase = step.phase;
    let pending = draft || phase == Phase::Pending;
    let (bg, color, shadow) = if pending {
        (
            sk.card,
            sk.muted,
            if sk.clean {
                vec![
                    shade(0., 0., 0., 0.5, sk.ring, true),
                    shade(0., 1., 1., -1., sk.ring, false),
                ]
            } else {
                vec![shade(0., 0., 0., 1., sk.line, true)]
            },
        )
    } else if phase == Phase::Active {
        (
            sk.card,
            if sk.clean { sk.accent } else { sk.ink },
            Vec::new(),
        )
    } else if phase == Phase::Done {
        (
            if sk.clean { sk.accent } else { sk.marker_done },
            if sk.clean { sk.on_accent } else { sk.ink },
            Vec::new(),
        )
    } else if phase == Phase::Failed {
        (
            sk.red_bg,
            sk.red,
            if sk.clean {
                Vec::new()
            } else {
                vec![shade(0., 0., 0., 1., sk.red_ring, true)]
            },
        )
    } else {
        (sk.card, sk.muted, Vec::new())
    };
    let mut mark = div()
        .size(px(20.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .ml(px(if sk.clean { 0. } else { 1. }))
        .mr(px(if sk.clean { 0. } else { 1. }))
        .bg(bg)
        .text_color(color)
        .text_size(px(11.))
        .line_height(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .font_features(nums());
    if !shadow.is_empty() {
        mark = mark.shadow(shadow);
    }
    if phase == Phase::Skipped && !draft {
        mark = mark.border_1().border_dashed().border_color(sk.faint);
    }
    let glyph_el = if pending {
        div()
            .line_height(px(11.))
            .child(format!("{}", index + 1))
            .into_any_element()
    } else if phase == Phase::Active {
        pop(
            format!("ap-spinbox-{}", step.id),
            if sk.clean { 14. } else { 13. },
            spinner(
                &format!("s{}", step.id),
                if sk.clean { 1.4 } else { 1.7 },
                color,
            ),
        )
    } else if phase == Phase::Done {
        pop(
            format!("ap-check-{}", step.id),
            if sk.clean { 12. } else { 11. },
            glyph(
                Mark::Check(CHECK),
                if sk.clean { 1.6 } else { 1.9 },
                color,
                color,
                reveal_at(clock, step.drew_at),
            ),
        )
    } else if phase == Phase::Failed {
        pop(
            format!("ap-bang-{}", step.id),
            if sk.clean { 12. } else { 11. },
            glyph(
                Mark::Bang(4.2, 8.6, 11.6),
                if sk.clean { 1.6 } else { 1.9 },
                color,
                color,
                1.,
            ),
        )
    } else {
        pop(
            format!("ap-skip-{}", step.id),
            if sk.clean { 12. } else { 11. },
            glyph(
                Mark::Minus,
                if sk.clean { 1.6 } else { 1.9 },
                color,
                color,
                1.,
            ),
        )
    };
    mark.child(glyph_el).into_any_element()
}

fn main_col(
    state: &AgentPlanState,
    sk: &Skin,
    index: usize,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let step = &state.steps[index];
    let (id, draft, clean) = (step.id, state.mode == Mode::Draft, sk.clean);
    let name_color = if !draft && step.phase == Phase::Pending {
        sk.text
    } else if step.phase == Phase::Skipped && !draft {
        sk.muted
    } else {
        sk.ink
    };
    let name = if state.editing == Some(id) {
        field(format!("ap-edit-{id}"), &state.edit, true, sk, clean)
    } else {
        let mut name = div()
            .id(format!("plan-name-{id}"))
            .font_weight(FontWeight::MEDIUM)
            .text_color(name_color)
            .line_height(px(20.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |g, ev: &MouseDownEvent, _, cx| {
                    g.agent_plan.pointer();
                    g.agent_plan.focus = Some(id);
                    g.agent_plan.add_on = false;
                    if ev.click_count >= 2 {
                        g.agent_plan.begin_edit(id);
                    }
                    cx.notify();
                }),
            );
        if draft {
            name = name.cursor(CursorStyle::IBeam);
        }
        if step.phase == Phase::Skipped && !draft {
            name.text_style().strikethrough = Some(StrikethroughStyle {
                thickness: px(1.),
                color: Some(sk.faint),
            });
        }
        name.child(step.title.clone()).into_any_element()
    };
    let mut col = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(name);
    if !step.detail.is_empty() || !step.tool.is_empty() {
        let mut sub = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(8.))
            .gap_y(px(if clean { 4. } else { 3. }))
            .text_size(px(if clean { 12. } else { 12.5 }))
            .line_height(px(if clean { 16. } else { 18. }))
            .text_color(sk.muted);
        if !step.detail.is_empty() {
            sub = sub.child(div().child(step.detail.to_string()));
        }
        if !step.tool.is_empty() {
            let mut chip = div()
                .px(px(if clean { 5. } else { 6. }))
                .rounded(px(if clean { 5. } else { 6. }))
                .flex()
                .items_center()
                .max_w_full()
                .overflow_hidden()
                .bg(sk.chip)
                .text_color(if clean { sk.text } else { sk.chip_text })
                .font_family("Menlo")
                .text_size(px(11.))
                .line_height(px(16.))
                .whitespace_nowrap()
                .text_ellipsis()
                .child(step.tool.to_string());
            chip = if clean {
                chip.h(px(16.))
            } else {
                chip.py(px(1.))
            };
            sub = sub.child(chip);
        }
        col = col.child(sub);
    }
    if !draft && step.phase == Phase::Failed {
        let message = if step.error.is_empty() {
            "This step failed".to_string()
        } else {
            step.error.clone()
        };
        col = col.child(rise(
            format!("ap-fail-{id}"),
            360,
            3.,
            ease_out,
            div()
                .mt(px(4.))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(if clean { 12. } else { 12.5 }))
                        .line_height(px(if clean { 16. } else { 18. }))
                        .text_color(sk.red)
                        .child(message),
                )
                .child(retry_btn(id, sk, cx))
                .into_any_element(),
        ));
    }
    col.into_any_element()
}

fn aside(state: &AgentPlanState, sk: &Skin, index: usize, cx: &mut Context<Gallery>) -> AnyElement {
    let step = &state.steps[index];
    let (id, clean, draft) = (step.id, sk.clean, state.mode == Mode::Draft);
    let mut slot = div()
        .min_h(px(20.))
        .flex()
        .items_center()
        .flex_none()
        .whitespace_nowrap()
        .font_features(nums())
        .text_size(px(if clean { 12. } else { 12.5 }))
        .text_color(sk.muted);
    if draft {
        let shown = state.focus == Some(id)
            || matches!(state.hot, Hot::Step(x) | Hot::Grip(x) | Hot::Remove(x) if x == id);
        let hot = matches!(state.hot, Hot::Remove(x) if x == id);
        let color = if hot {
            sk.ink
        } else if clean {
            sk.icon
        } else {
            sk.faint
        };
        let mut btn = div()
            .id(format!("plan-x-{id}"))
            .size(px(if clean { 28. } else { 24. }))
            .mt(px(if clean { -4. } else { -2. }))
            .mr(px(if clean { -6. } else { -4. }))
            .mb(px(if clean { -4. } else { 0. }))
            .rounded(px(if clean { 6. } else { 7. }))
            .flex()
            .items_center()
            .justify_center()
            .opacity(if shown { 1. } else { 0. })
            .cursor_pointer()
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                if *on {
                    g.agent_plan.hot = Hot::Remove(id);
                } else if matches!(g.agent_plan.hot, Hot::Remove(x) if x == id) {
                    g.agent_plan.hot = Hot::Step(id);
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_plan.pointer();
                g.agent_plan.remove_step(id);
                cx.notify();
            }))
            .child(icon_box(
                if clean { 16. } else { 14. },
                glyph(Mark::Cross, if clean { 1.1 } else { 1.6 }, color, color, 1.),
            ));
        if hot {
            btn = btn.bg(if clean { sk.wash } else { sk.press });
        }
        slot = slot.child(btn);
    } else if step.phase == Phase::Active && step.active_at >= 0. {
        slot = slot.child(rise(
            format!("ap-time-{id}-a"),
            300,
            3.,
            ease_css,
            div()
                .text_color(sk.ink)
                .child(precise(state.clock - step.active_at))
                .into_any_element(),
        ));
    } else if step.phase == Phase::Done && step.duration >= 0. {
        slot = slot.child(rise(
            format!("ap-time-{id}-d"),
            300,
            3.,
            ease_css,
            div().child(precise(step.duration)).into_any_element(),
        ));
    } else if step.phase == Phase::Skipped {
        slot = slot.child("Skipped");
    }
    slot.into_any_element()
}

fn rail(state: &AgentPlanState, sk: &Skin, index: usize, h: f32) -> Option<AnyElement> {
    if index + 1 >= state.steps.len() {
        return None;
    }
    let step = &state.steps[index];
    let clean = sk.clean;
    let rail_top = if clean { 31. } else { 35. };
    let rail_h = (h - rail_top + 5.).max(0.);
    // Padding eases. The rule's `left` does not, so it uses the settled inset.
    let inset = if state.mode == Mode::Draft {
        30.
    } else if clean {
        10.
    } else {
        14.
    };
    let left = inset + if clean { 9.5 } else { 10.5 };
    let filled = matches!(step.phase, Phase::Done | Phase::Skipped);
    let key = step.drew_at.max(step.phase_at) as i32;
    let mut track = div()
        .absolute()
        .top(px(rail_top))
        .left(px(left))
        .w(px(1.))
        .h(px(rail_h))
        .bg(sk.rail_track)
        .overflow_hidden()
        .opacity(state.rail.get(state.clock));
    if filled {
        let fill = sk.rail_fill;
        track = track.child(div().w(px(1.)).bg(fill).with_animation(
            format!("ap-rail-{}-{key}", step.id),
            Animation::new(std::time::Duration::from_millis(560)).with_easing(ease_out),
            move |el, t| el.h(px(rail_h * t)),
        ));
    }
    Some(track.into_any_element())
}

fn tail(state: &AgentPlanState, sk: &Skin, inset: f32, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = sk.clean;
    let full = if clean { 36. } else { 44. };
    let h = full * state.tail_h.get(state.clock);
    let mut boxen = div().h(px(h)).opacity(state.tail_o.get(state.clock));
    if h < full - 1. {
        boxen = boxen.overflow_hidden();
    }
    let icon = if clean { 16. } else { 12. };
    let mut plus = div()
        .size(px(if clean { 20. } else { 22. }))
        .flex()
        .items_center()
        .justify_center()
        .flex_none();
    if !clean {
        plus = plus
            .rounded_full()
            .border_1()
            .border_dashed()
            .border_color(sk.faint);
    }
    plus = plus.child(icon_box(
        icon,
        glyph(
            Mark::Plus,
            if clean { 1.1 } else { 1.6 },
            if clean { sk.icon } else { sk.muted },
            sk.icon,
            1.,
        ),
    ));
    let empty = state.add.is_empty();
    let add = div()
        .id("plan-add")
        .ml(px(6.))
        .mr(px(6.))
        .mb(px(8.))
        .mt(px(if clean { -4. } else { 0. }))
        .pl(px(inset))
        .pr(px(10.))
        .py(px(if clean { 6. } else { 7. }))
        .rounded(px(if clean { 6. } else { 10. }))
        .flex()
        .items_center()
        .gap(px(if clean { 10. } else { 12. }))
        .focusable()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.as_str();
            let mods = &ev.keystroke.modifiers;
            g.agent_plan.on_add_key(
                key,
                mods.control || mods.platform,
                ev.keystroke.key_char.as_deref(),
            );
            cx.stop_propagation();
            cx.notify();
        }))
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.agent_plan.hot = if *on { Hot::Add } else { Hot::None };
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _, _, cx| {
                g.agent_plan.pointer();
                g.agent_plan.add_on = true;
                g.agent_plan.focus = None;
                cx.notify();
            }),
        )
        .child(plus)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h(px(if clean { 20. } else { 22. }))
                .flex()
                .items_center()
                .line_height(px(if clean { 20. } else { 22. }))
                .text_color(if empty && !state.add_on {
                    if clean {
                        sk.faint
                    } else {
                        sk.muted
                    }
                } else {
                    sk.ink
                })
                .child(if empty && !state.add_on {
                    "Add step".to_string()
                } else {
                    state.add.clone()
                })
                .children(state.add_on.then(|| caret("ap-add-caret".into(), sk.ink))),
        );
    let add = if state.hot == Hot::Add || state.add_on {
        add.bg(if clean { sk.wash } else { sk.fill })
    } else {
        add
    };
    boxen.child(add).into_any_element()
}
