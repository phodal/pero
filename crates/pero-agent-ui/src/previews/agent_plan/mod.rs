//! Agent Plan — review the steps, then watch them run.
//!
//! The script matches the affectUI demo: hold the draft, move the memo up,
//! run, fail slides once, retry, then loop. `tick` is the clock (50ms).
//! Pointer and key input set `auto` off and drop the scripted events.

mod geometry;
#[cfg(test)]
mod tests;

use crate::{
    components::agent_plan::{
        AgentPlanEvent, AgentPlanSnapshot, Phase, PlanCopy, PlanFooter, PlanFooterMode, PlanRow,
        ease_css, ease_out, reveal_at, whole,
    },
    look::Look,
};

use self::geometry::{drag_shift, dying_opacity, pad_top, row_top, shown_h};

const TITLE: &str = "Prepare the Q3 board update";
const LEAD: f32 = 350.;
const HOLD: f32 = 1700.;
const RETRY_LEAD: f32 = 250.;
const NONE: f32 = -1.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Draft,
    Running,
    Done,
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
        Self { from: value, to: value, at: NONE, ms: 420., delay: 0., css: false }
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
        *self = Self { from, to, at: clock, ms, delay, css };
    }
}

struct Step {
    id: u32,
    slug: &'static str,
    title: String,
    detail: &'static str,
    tool: &'static str,
    phase: Phase,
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

pub(crate) struct AgentPlanState {
    auto: bool,
    clock: f32,
    steps: Vec<Step>,
    next_id: u32,
    mode: Mode,
    events: Vec<When>,
    fail_armed: bool,
    run_at: f32,
    done_ms: f32,
    done_at: f32,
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
    drag: Option<Drag>,
    prev: Vec<u32>,
    prev_at: f32,
}

impl AgentPlanState {
    pub(crate) fn new() -> Self {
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
            drag: None,
            prev: Vec::new(),
            prev_at: NONE,
        };
        state.arm();
        state
    }

    pub(crate) fn snapshot(&self, look: Look) -> AgentPlanSnapshot {
        let clean = look == Look::Clean;
        let draft = self.mode == Mode::Draft;
        let draft_mix = self.inset.get(self.clock);
        let running_inset = if clean { 10. } else { 14. };
        let rows: Vec<_> = self
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| PlanRow {
                id: step.id,
                title: step.title.clone(),
                detail: step.detail.into(),
                tool: step.tool.into(),
                phase: step.phase,
                error: step.error.clone(),
                active_elapsed: (step.phase == Phase::Active && step.active_at >= 0.)
                    .then_some(self.clock - step.active_at),
                duration: (step.phase == Phase::Done && step.duration >= 0.)
                    .then_some(step.duration),
                check_reveal: reveal_at(self.clock, step.drew_at),
                rail_generation: step.drew_at.max(step.phase_at) as i32,
                top: row_top(self, index, clean),
                height: shown_h(step, self.clock, clean, draft_mix),
                opacity: dying_opacity(step, self.clock),
                dragging: self.drag.as_ref().is_some_and(|drag| drag.from == index),
                focused: self.focus == Some(step.id),
                arriving: step.born,
                leaving: step.dying_at >= 0.,
            })
            .collect();
        let body_height: f32 = self
            .drag
            .as_ref()
            .map(|drag| drag.heights.iter().sum())
            .unwrap_or_else(|| rows.iter().map(|row| row.height).sum());
        let count = rows.len();
        let noun = if count == 1 { "step" } else { "steps" };
        AgentPlanSnapshot {
            title: TITLE.into(),
            draft_estimate: Some("~2 min".into()),
            rows,
            draft,
            dragging: self.drag.is_some(),
            list_height: pad_top(clean) + body_height + 6.,
            inset: running_inset + (30. - running_inset) * draft_mix,
            rail: self.rail.get(self.clock),
            step_summary: format!("Plan · {count} {noun}"),
            edit: self.editing.map(|id| (id, self.edit.clone())),
            add: self.add.clone(),
            add_on: self.add_on,
            tail_height: self.tail_h.get(self.clock),
            tail_opacity: self.tail_o.get(self.clock),
            footer: self.footer(),
            copy: PlanCopy {
                add: "Add step",
                skipped: "Skipped",
                step_failed: "This step failed",
                run: "Run plan",
                cancel: "Cancel",
                again: "Run again",
                retry: "Retry from here",
                reorder_hint: "Drag to reorder · double-click to rename",
            },
        }
    }

    fn footer(&self) -> PlanFooter {
        let active = self.steps.iter().position(|step| step.phase == Phase::Active);
        let failed = self.steps.iter().position(|step| step.phase == Phase::Failed);
        let (mode, label) = match (self.mode, active, failed) {
            (Mode::Draft, _, _) => (PlanFooterMode::Draft, String::new()),
            (Mode::Done, _, _) => {
                (PlanFooterMode::Done, format!("Done in {}", whole(self.done_ms)))
            }
            (Mode::Running, None, Some(index)) => {
                (PlanFooterMode::Failed, format!("Stopped · step {} failed", index + 1))
            }
            (Mode::Running, active, _) => {
                let count = self.steps.len();
                let index = active.map(|index| index + 1).unwrap_or_else(|| {
                    let settled = self
                        .steps
                        .iter()
                        .filter(|step| matches!(step.phase, Phase::Done | Phase::Skipped))
                        .count();
                    (settled + 1).min(count.max(1))
                });
                (PlanFooterMode::Running, format!("Running · {index} of {count}"))
            }
        };
        PlanFooter {
            elapsed: (matches!(mode, PlanFooterMode::Running) && self.run_at >= 0.)
                .then(|| whole(self.clock - self.run_at)),
            mode,
            label,
            reveal: reveal_at(self.clock, self.done_at),
            can_run: !self.steps.is_empty(),
        }
    }

    pub(crate) fn apply(&mut self, event: &AgentPlanEvent, look: Look) {
        match event {
            AgentPlanEvent::TakeOver => self.take_over(),
            AgentPlanEvent::NameDown { id, clicks } => {
                self.pointer();
                self.focus = Some(*id);
                self.add_on = false;
                if *clicks >= 2 {
                    self.begin_edit(*id);
                }
            }
            AgentPlanEvent::RowKey { id, key } => {
                let key = &key.keystroke;
                self.on_step_key(
                    *id,
                    &key.key,
                    key.modifiers.alt,
                    key.modifiers.control || key.modifiers.platform,
                    key.key_char.as_deref(),
                );
            }
            AgentPlanEvent::AddDown => {
                self.pointer();
                self.add_on = true;
                self.focus = None;
            }
            AgentPlanEvent::AddKey(key) => {
                let key = &key.keystroke;
                self.on_add_key(
                    &key.key,
                    key.modifiers.control || key.modifiers.platform,
                    key.key_char.as_deref(),
                );
            }
            AgentPlanEvent::GripDown { id, y } => {
                self.pointer();
                self.start_drag(*id, *y, look == Look::Clean);
            }
            AgentPlanEvent::DragMove(y) => self.drag_to(*y),
            AgentPlanEvent::DragEnd => self.end_drag(),
            AgentPlanEvent::Remove(id) => {
                self.pointer();
                self.remove_step(*id);
            }
            AgentPlanEvent::Run => {
                self.pointer();
                self.start_run();
            }
            AgentPlanEvent::Cancel => {
                self.pointer();
                self.cancel();
            }
            AgentPlanEvent::Retry(id) => {
                self.pointer();
                self.retry(*id);
            }
        }
    }

    pub(crate) fn tick(&mut self) {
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
                if let Some(id) =
                    self.steps.iter().find(|step| step.phase == Phase::Failed).map(|step| step.id)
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
        self.events.retain(|event| !matches!(event.kind, Kind::Swap | Kind::Run));
        let t = self.clock;
        self.events.push(When { at: t + 1500., kind: Kind::Swap });
        self.events.push(When { at: t + 3000., kind: Kind::Run });
    }

    fn take_over(&mut self) {
        if !self.auto {
            return;
        }
        self.auto = false;
        self.events.retain(|event| {
            !matches!(event.kind, Kind::Swap | Kind::Run | Kind::RetryClick | Kind::Restart)
        });
        if self.mode == Mode::Done {
            self.events.push(When { at: self.clock + 1200., kind: Kind::Reset });
        }
    }

    fn pointer(&mut self) {
        self.take_over();
        if self.editing.is_some() {
            self.commit_edit(true);
        }
    }

    fn start_run(&mut self) {
        if !self.steps.iter().any(|step| step.dying_at < 0.) {
            return;
        }
        self.events.retain(|event| matches!(event.kind, Kind::Swap | Kind::Run));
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
        self.events.push(When { at: self.clock + LEAD, kind: Kind::Begin });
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
        self.events.push(When { at: clock + ms, kind: Kind::Finish });
    }

    fn finish(&mut self) {
        let Some(index) = self.steps.iter().position(|step| step.phase == Phase::Active) else {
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
                self.events.push(When { at: self.clock + HOLD, kind: Kind::RetryClick });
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
        self.done_ms = if self.run_at < 0. { 0. } else { self.clock - self.run_at };
        self.done_at = self.clock;
        self.sync_motion();
        let kind = if self.auto { Kind::Restart } else { Kind::Reset };
        let wait = if self.auto { 3600. } else { 3200. };
        self.events.push(When { at: self.clock + wait, kind });
    }

    fn retry(&mut self, id: u32) {
        self.events.retain(|event| matches!(event.kind, Kind::Swap | Kind::Run | Kind::Restart));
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
        self.events.push(When { at: clock + RETRY_LEAD, kind: Kind::Resume });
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
        self.prev_at = NONE;
        self.sync_motion();
        if self.auto {
            self.arm();
        }
    }

    fn reset_draft(&mut self) {
        self.events.retain(|event| matches!(event.kind, Kind::Swap | Kind::Run));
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

    fn cancel(&mut self) {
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
        self.inset.aim(if draft { 1. } else { 0. }, clock, 420., 0., false);
        self.tail_h.aim(if draft { 1. } else { 0. }, clock, 420., 0., false);
        self.tail_o.aim(if draft { 1. } else { 0. }, clock, 260., 0., true);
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
        self.steps.retain(|step| step.dying_at < 0. || clock - step.dying_at < 260.);
    }

    fn begin_edit(&mut self, id: u32) {
        if self.mode != Mode::Draft {
            return;
        }
        let Some(step) = self.steps.iter().find(|step| step.id == id && step.dying_at < 0.) else {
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
        let Some(index) = self.steps.iter().position(|step| step.id == id && step.dying_at < 0.)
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
        self.drag = Some(Drag { from, to: from, y0: y, dy: 0., tops, heights, clean });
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
            let old_y = old.iter().find(|(id, _)| *id == step.id).map(|(_, top)| *top).unwrap_or(y);
            step.nudge = old_y - y;
            step.nudge_at = clock;
            y += shown_h(step, clock, drag.clean, self.inset.get(clock));
        }
    }

    fn on_step_key(&mut self, id: u32, key: &str, alt: bool, control: bool, ch: Option<&str>) {
        self.take_over();
        if control || self.steps.iter().any(|step| step.id == id && step.dying_at >= 0.) {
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
            self.focus =
                self.steps.iter().rev().find(|step| step.dying_at < 0.).map(|step| step.id);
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
        ("slides", "Build the KPI slides", "Six charts in the board template", "slides.create"),
        ("memo", "Draft the board memo", "One page, wins, risks and asks", "docs.write"),
        ("email", "Send the draft to Maya for review", "", "gmail.draft"),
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
