//! Agent Trail — done steps, a live branch, and an approval with a dashed ring.
//!
//! The script is the affectUI checkout demo. `tick` is 50ms. A click sets
//! `auto` off and leaves the script where the person took it.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_trail_mark::{
    branch, comet, ease, ease_std, logo, mark, need_chevron, row_chevron, shine, skin, sub_dot,
    Brand, Kind, Skin,
};
use super::gallery::Gallery;
use crate::look::Look;

const PATCH: [(&str, &str); 4] = [
    ("Found the empty-cart case", "cart.ts:142"),
    ("Added a guard and 2 tests", "+18 −3"),
    ("Running the test suite", "182/214"),
    ("All tests pass", "214/214"),
];
const NOTES: [(&str, &str); 2] = [
    ("Added a 2.4.1 entry", "CHANGELOG.md"),
    ("Linked issue #318", ""),
];
const ASK: &str =
    "Open PR #482 “Fix crash on empty cart” against main – 3 files, 214 tests passing";
const ASK_H: f32 = 78.;

struct Beat {
    ms: f32,
    patch: u8,
    patch_done: bool,
    notes: u8,
    notes_done: bool,
    wait: bool,
}

const BEATS: [Beat; 6] = [
    Beat {
        ms: 5200.,
        patch: 2,
        patch_done: false,
        notes: 0,
        notes_done: false,
        wait: false,
    },
    Beat {
        ms: 7400.,
        patch: 3,
        patch_done: false,
        notes: 0,
        notes_done: false,
        wait: false,
    },
    Beat {
        ms: 2600.,
        patch: 4,
        patch_done: false,
        notes: 0,
        notes_done: false,
        wait: false,
    },
    Beat {
        ms: 5000.,
        patch: 4,
        patch_done: true,
        notes: 1,
        notes_done: false,
        wait: false,
    },
    Beat {
        ms: 5000.,
        patch: 4,
        patch_done: true,
        notes: 2,
        notes_done: false,
        wait: false,
    },
    Beat {
        ms: 14000.,
        patch: 4,
        patch_done: true,
        notes: 2,
        notes_done: true,
        wait: true,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Pending,
    Running,
    Waiting,
    Done,
    Declined,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Auto,
    Approved,
    Opened,
    Declined,
}

struct Step {
    title: &'static str,
    tool: Brand,
    phase: Phase,
    gate: bool,
    status: &'static str,
    dur: f32,
    started: f32,
    subs: u8,
    ask: bool,
}

pub(super) struct AgentTrailState {
    pub(super) auto: bool,
    clock: f32,
    frame: usize,
    frame_at: f32,
    run: u32,
    outcome: Outcome,
    outcome_at: f32,
    patch_at: f32,
    notes_at: f32,
    pr_at: f32,
    open_over: [Option<bool>; 5],
    ask: bool,
    ask_at: f32,
    open_now: [bool; 5],
    open_from: [bool; 5],
    open_at: [f32; 5],
    link_on: [bool; 4],
    link_at: [f32; 4],
    phase: [Phase; 5],
    phase_at: [f32; 5],
    sub_born: [[f32; 4]; 5],
}

impl AgentTrailState {
    pub(super) fn new() -> Self {
        Self::primed(0., 0)
    }

    pub(super) fn tick(&mut self) {
        self.clock += 50.;
        if self.outcome == Outcome::Approved && self.clock - self.outcome_at >= 2600. {
            self.outcome = Outcome::Opened;
        }
        if self.auto
            && self.outcome == Outcome::Auto
            && self.clock - self.frame_at >= BEATS[self.frame].ms
        {
            self.frame += 1;
            if self.frame >= BEATS.len() {
                let clock = self.clock;
                let run = self.run.wrapping_add(1);
                *self = Self::primed(clock, run);
                return;
            }
            self.frame_at = self.clock;
        }
        self.sync();
    }

    fn primed(clock: f32, run: u32) -> Self {
        let mut sub_born = [[1e9_f32; 4]; 5];
        sub_born[2][0] = -1e6;
        sub_born[2][1] = -1e6;
        Self {
            auto: true,
            clock,
            frame: 0,
            frame_at: clock,
            run,
            outcome: Outcome::Auto,
            outcome_at: -1.,
            patch_at: clock - 21000.,
            notes_at: -1.,
            pr_at: -1.,
            open_over: [None; 5],
            ask: false,
            ask_at: -1e6,
            open_now: [false, false, true, false, false],
            open_from: [false, false, true, false, false],
            open_at: [-1e6; 5],
            link_on: [true, true, false, false],
            link_at: [-1e6; 4],
            phase: [
                Phase::Done,
                Phase::Done,
                Phase::Running,
                Phase::Pending,
                Phase::Pending,
            ],
            phase_at: [-1e6; 5],
            sub_born,
        }
    }

    fn toggle(&mut self, index: usize) {
        self.auto = false;
        self.open_over[index] = Some(!self.open_now[index]);
        self.sync();
    }

    fn toggle_ask(&mut self) {
        self.auto = false;
        self.ask = !self.ask;
        self.ask_at = self.clock;
    }

    fn approve(&mut self) {
        self.auto = false;
        self.ask = false;
        self.ask_at = self.clock;
        self.outcome = Outcome::Approved;
        self.outcome_at = self.clock;
        self.pr_at = self.clock;
        self.sync();
    }

    fn decline(&mut self) {
        self.auto = false;
        self.ask = false;
        self.ask_at = self.clock;
        self.outcome = Outcome::Declined;
        self.outcome_at = self.clock;
        self.sync();
    }

    fn scene(&self) -> [Step; 5] {
        if self.outcome != Outcome::Auto {
            return [
                done_step("Read the bug report", Brand::Linear, 8000.),
                done_step("Reproduce the crash", Brand::Vercel, 34000.),
                patch_step(4, true, self.patch_at),
                notes_step(2, true, self.notes_at),
                pr_step(self),
            ];
        }
        let beat = &BEATS[self.frame];
        [
            done_step("Read the bug report", Brand::Linear, 8000.),
            done_step("Reproduce the crash", Brand::Vercel, 34000.),
            patch_step(beat.patch, beat.patch_done, self.patch_at),
            notes_step(beat.notes, beat.notes_done, self.notes_at),
            pr_step(self),
        ]
    }

    fn sync(&mut self) {
        let scene = self.scene();
        for i in 0..5 {
            if scene[i].phase != self.phase[i] {
                let leaving_pending = self.phase[i] == Phase::Pending;
                if (self.phase[i] == Phase::Running) != (scene[i].phase == Phase::Running) {
                    self.open_over[i] = None;
                }
                self.phase[i] = scene[i].phase;
                if leaving_pending {
                    self.phase_at[i] = self.clock;
                }
            }
        }
        if self.phase[3] == Phase::Running && self.notes_at < 0. {
            self.notes_at = self.clock;
        }
        if self.phase[4] != Phase::Waiting {
            self.ask = false;
        }
        let scene = self.scene();
        for i in 0..5 {
            let want =
                self.open_over[i].unwrap_or(scene[i].subs > 0 && scene[i].phase == Phase::Running);
            if want != self.open_now[i] {
                self.open_from[i] = self.open_now[i];
                self.open_now[i] = want;
                self.open_at[i] = self.clock;
            }
            for s in 0..scene[i].subs as usize {
                if self.sub_born[i][s] > 1e8 {
                    self.sub_born[i][s] = self.clock;
                }
            }
        }
        for i in 0..4 {
            let on = scene[i].phase == Phase::Done && scene[i + 1].phase != Phase::Pending;
            if on != self.link_on[i] {
                self.link_on[i] = on;
                self.link_at[i] = self.clock;
            }
        }
    }
}

fn done_step(title: &'static str, tool: Brand, dur: f32) -> Step {
    Step {
        title,
        tool,
        phase: Phase::Done,
        gate: false,
        status: "",
        dur,
        started: -1.,
        subs: 0,
        ask: false,
    }
}

fn patch_step(n: u8, done: bool, started: f32) -> Step {
    Step {
        title: "Patch the checkout form",
        tool: Brand::GitHub,
        phase: if done { Phase::Done } else { Phase::Running },
        gate: false,
        status: if n == 3 { "Testing" } else { "Editing" },
        dur: if done { 52000. } else { 0. },
        started: if done { -1. } else { started },
        subs: n,
        ask: false,
    }
}

fn notes_step(n: u8, done: bool, started: f32) -> Step {
    let phase = if n == 0 {
        Phase::Pending
    } else if done {
        Phase::Done
    } else {
        Phase::Running
    };
    Step {
        title: "Write the release note",
        tool: Brand::Notion,
        phase,
        gate: false,
        status: "Writing",
        dur: if done { 11000. } else { 0. },
        started: if phase == Phase::Running {
            started
        } else {
            -1.
        },
        subs: n,
        ask: false,
    }
}

fn pr_step(state: &AgentTrailState) -> Step {
    let (phase, status, dur, started) = match state.outcome {
        Outcome::Approved => (Phase::Running, "Opening", 0., state.pr_at),
        Outcome::Opened => (Phase::Done, "", 6000., -1.),
        Outcome::Declined => (Phase::Declined, "", 0., -1.),
        Outcome::Auto if BEATS[state.frame].wait => (Phase::Waiting, "", 0., -1.),
        Outcome::Auto => (Phase::Pending, "", 0., -1.),
    };
    Step {
        title: "Open a pull request",
        tool: Brand::GitHub,
        phase,
        gate: matches!(phase, Phase::Pending | Phase::Waiting),
        status,
        dur,
        started,
        subs: 0,
        ask: phase == Phase::Waiting,
    }
}

pub(super) fn agent_trail_view(
    state: &AgentTrailState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let scene = state.scene();
    let done = scene
        .iter()
        .filter(|step| step.phase == Phase::Done)
        .count();
    let mut list = div().flex().flex_col();
    if skin.clean {
        list = list.pt(px(6.));
    }
    for i in 0..5 {
        list = list.child(step_el(state, &scene[i], i, &skin, cx));
    }
    let header = head(done, &skin);
    let root = if skin.clean {
        div()
            .w(px(skin.width))
            .pt(px(4.))
            .px(px(8.))
            .pb(px(10.))
            .rounded(px(skin.outer_radius))
            .bg(skin.card)
            .shadow(skin.shadow.clone())
            .child(header)
            .child(list)
    } else {
        div()
            .w(px(skin.width))
            .p(px(4.))
            .rounded(px(skin.outer_radius))
            .bg(skin.tray)
            .child(header)
            .child(
                div()
                    .w_full()
                    .pt(px(6.))
                    .px(px(4.))
                    .pb(px(6.))
                    .rounded(px(skin.inner_radius))
                    .bg(skin.card)
                    .shadow(skin.shadow.clone())
                    .child(list),
            )
    };
    root.id("agent-trail")
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.ink)
        .into_any_element()
}

fn head(done: usize, skin: &Skin) -> AnyElement {
    let mut bar = div().h(px(36.)).flex().items_center().gap(px(12.));
    bar = if skin.clean {
        bar.ml(px(-8.)).mr(px(-8.)).px(px(16.))
    } else {
        bar.w_full().px(px(12.)).pb(px(2.))
    };
    bar.child(
        div()
            .flex_1()
            .min_w(px(0.))
            .truncate()
            .font_weight(FontWeight::MEDIUM)
            .text_color(skin.strong)
            .child("Fix the checkout crash"),
    )
    .child(
        div()
            .h(px(22.))
            .pl(px(7.))
            .pr(px(8.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(5.))
            .bg(skin.hover)
            .text_size(px(12.))
            .line_height(px(22.))
            .text_color(skin.text)
            .child(logo(Brand::Claude, 12., skin.strong))
            .child(div().truncate().child("Claude Code")),
    )
    .child(
        div()
            .flex_shrink_0()
            .text_size(px(skin.count))
            .line_height(px(16.))
            .text_color(skin.muted)
            .font_features(nums())
            .child(format!("{done}/5")),
    )
    .into_any_element()
}

fn step_el(
    state: &AgentTrailState,
    step: &Step,
    index: usize,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let open = shown(
        state.clock,
        state.open_at[index],
        420.,
        state.open_from[index],
        state.open_now[index],
        |t| ease(clean, t),
    );
    let link_below = if index < 4 {
        shown(
            state.clock,
            state.link_at[index],
            400.,
            !state.link_on[index],
            state.link_on[index],
            ease_std,
        )
    } else {
        0.
    };
    let link_above = if index > 0 {
        shown(
            state.clock,
            state.link_at[index - 1],
            400.,
            !state.link_on[index - 1],
            state.link_on[index - 1],
            ease_std,
        )
    } else {
        0.
    };
    let prev_open = if index > 0 {
        shown(
            state.clock,
            state.open_at[index - 1],
            420.,
            state.open_from[index - 1],
            state.open_now[index - 1],
            |t| ease(clean, t),
        )
    } else {
        0.
    };
    let group = format!("atr-g-{}-{index}", state.run);
    let mut row = div()
        .id(format!("atr-row-{}-{index}", state.run))
        .group(group.clone())
        .relative()
        .h(px(32.))
        .w_full()
        .px(px(8.))
        .flex()
        .items_center()
        .line_height(px(32.))
        .rounded(px(6.));
    if step.subs > 0 {
        let slot = index;
        row = row
            .cursor_pointer()
            .hover({
                let hover = skin.hover;
                move |el| el.bg(hover)
            })
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_trail.toggle(slot);
                cx.notify();
            }));
    }
    if index > 0 {
        row = row.child(stub(true, link_above, prev_open, skin));
    }
    if index < 4 {
        row = row.child(stub(false, link_below, open, skin));
    }
    let key = format!("{}-{}-{:?}", state.run, index, step.phase);
    row = row.child(
        div()
            .w(px(18.))
            .h(px(16.))
            .mr(px(14.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(mark(mark_kind(step), &key, skin)),
    );
    let tool_op = tool_opacity(step.phase, state.phase_at[index], state.clock);
    row = row.child(
        div()
            .size(px(20.))
            .mr(px(6.))
            .flex_shrink_0()
            .rounded_full()
            .bg(skin.card)
            .shadow(skin.logo_shadow.clone())
            .flex()
            .items_center()
            .justify_center()
            .opacity(tool_op)
            .child(logo(step.tool, 11., skin.strong)),
    );
    let mut title = div()
        .min_w(px(0.))
        .flex_shrink_1()
        .truncate()
        .line_height(px(32.))
        .text_color(title_color(step, skin));
    if step.phase == Phase::Declined {
        title.text_style().strikethrough = Some(StrikethroughStyle {
            thickness: px(1.),
            color: Some(skin.faint),
        });
    }
    row = row.child(title.child(step.title));
    if step.subs > 0 {
        let turn = shown(
            state.clock,
            state.open_at[index],
            200.,
            state.open_from[index],
            state.open_now[index],
            |t| ease(clean, t),
        );
        row = row.child(
            div()
                .ml(px(4.))
                .opacity(0.)
                .group_hover(group, |el| el.opacity(1.))
                .child(row_chevron(turn, skin.faint)),
        );
    }
    if let Some(meta) = meta_el(state, step, index, skin, cx) {
        row = row.child(meta);
    }
    let mut host = div().relative().flex().flex_col().w_full();
    if step.subs > 0 {
        let subs_h = (4. + 24. * step.subs as f32) * open;
        let wire_h = 16. + subs_h;
        host = host.child(div().absolute().left(px(8.)).top(px(24.)).child(branch(
            wire_h,
            index < 4,
            link_below,
            open,
            skin.line,
            skin.accent,
        )));
        if state.open_now[index] {
            if let Some(at) = running_sub(step) {
                host = host.child(div().absolute().left(px(8.)).top(px(24.)).child(comet(
                    22. + 24. * at as f32,
                    skin.accent,
                    format!("atr-comet-{}-{index}-{at}", state.run),
                )));
            }
        }
    }
    host = host.child(row);
    if step.subs > 0 {
        host = host.child(subs_el(state, step, index, skin));
    }
    if step.ask {
        host = host.child(ask_el(state, skin, cx));
    }
    host.into_any_element()
}

fn subs_el(state: &AgentTrailState, step: &Step, index: usize, skin: &Skin) -> AnyElement {
    let clean = skin.clean;
    let open = shown(
        state.clock,
        state.open_at[index],
        420.,
        state.open_from[index],
        state.open_now[index],
        |t| ease(clean, t),
    );
    let mut rows = div().pt(px(2.)).pb(px(2.)).flex().flex_col();
    let pairs: &[(&str, &str)] = if index == 2 { &PATCH } else { &NOTES };
    for s in 0..step.subs as usize {
        let phase = sub_phase(step.phase, s, step.subs as usize);
        let parent = shown(
            state.clock,
            state.open_at[index],
            260.,
            state.open_from[index],
            state.open_now[index],
            ease_std,
        );
        let born = state.sub_born[index][s];
        let birth = if born < 0. {
            1.
        } else {
            ease_std(((state.clock - born) / 260.).clamp(0., 1.))
        };
        let fade = if state.open_at[index] >= 0. && (born - state.open_at[index]).abs() < 80. {
            parent
        } else {
            parent * birth
        };
        let slide_p = shown(
            state.clock,
            state.open_at[index],
            360.,
            state.open_from[index],
            state.open_now[index],
            |t| ease(clean, t),
        );
        let birth_slide = if born < 0. {
            1.
        } else {
            ease(clean, ((state.clock - born) / 360.).clamp(0., 1.))
        };
        let slide = if state.open_at[index] >= 0. && (born - state.open_at[index]).abs() < 80. {
            slide_p
        } else {
            slide_p.min(birth_slide)
        };
        let (fill, hollow, ring) = dot_look(step.phase, phase);
        let color = if hollow {
            skin.faint
        } else if ring {
            skin.text
        } else {
            skin.muted
        };
        let key = format!("{}-{index}-{s}", state.run);
        let mut line = div()
            .relative()
            .h(px(24.))
            .pl(px(26.5))
            .pr(px(8.))
            .flex()
            .items_center()
            .line_height(px(24.))
            .gap(px(12.))
            .opacity(fade)
            .top(px(-4. * (1. - slide)))
            .child(sub_dot(
                if ring || fill {
                    skin.accent
                } else {
                    skin.faint
                },
                hollow,
                ring,
                skin.faint,
                skin.card,
                &key,
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .flex_shrink_1()
                    .truncate()
                    .text_size(px(skin.sub_font))
                    .line_height(px(24.))
                    .text_color(color)
                    .child(pairs[s].0),
            );
        if !pairs[s].1.is_empty() {
            line = line.child(
                div()
                    .ml_auto()
                    .flex_shrink_0()
                    .max_w(relative(0.45))
                    .truncate()
                    .text_size(px(11.))
                    .line_height(px(24.))
                    .text_color(skin.faint)
                    .font_features(nums())
                    .child(clip_detail(pairs[s].1)),
            );
        }
        rows = rows.child(line);
    }
    div()
        .h(px((4. + 24. * step.subs as f32) * open))
        .overflow_hidden()
        .child(rows)
        .into_any_element()
}

fn ask_el(state: &AgentTrailState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = skin.clean;
    let p = ask_amount(state, 360., |t| ease(clean, t));
    if p < 0.01 && !state.ask {
        return div().into_any_element();
    }
    let fade = ask_amount(state, 220., ease_std);
    let slide = ask_amount(state, 320., |t| ease(clean, t));
    let decline_shadow = skin.btn_shadow.clone();
    let decline_hot = skin.btn_hot.clone();
    let decline = ask_btn(
        "atr-decline",
        "Decline",
        false,
        skin,
        decline_shadow,
        decline_hot,
        cx,
        |g, cx| {
            g.agent_trail.decline();
            cx.notify();
        },
    );
    let approve = ask_btn(
        "atr-approve",
        "Approve",
        true,
        skin,
        Vec::new(),
        Vec::new(),
        cx,
        |g, cx| {
            g.agent_trail.approve();
            cx.notify();
        },
    );
    div()
        .h(px(ASK_H * p))
        .overflow_hidden()
        .child(
            div()
                .relative()
                .pl(px(40.))
                .pr(px(8.))
                .opacity(fade)
                .top(px(-4. * (1. - slide)))
                .child(
                    div()
                        .mt(px(2.))
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .text_color(skin.text)
                        .whitespace_normal()
                        .child(ASK),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(6.))
                        .pt(px(8.))
                        .pb(px(8.))
                        .child(decline)
                        .child(approve),
                ),
        )
        .into_any_element()
}

fn ask_btn(
    id: &'static str,
    label: &'static str,
    approve: bool,
    skin: &Skin,
    shadow: Vec<BoxShadow>,
    hot: Vec<BoxShadow>,
    cx: &mut Context<Gallery>,
    act: impl Fn(&mut Gallery, &mut Context<Gallery>) + 'static,
) -> AnyElement {
    let mut btn = div()
        .id(id)
        .h(px(26.))
        .px(px(10.))
        .rounded(px(7.))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM);
    btn = if approve {
        let _kept = (shadow, hot);
        btn.bg(skin.ink)
            .text_color(skin.card)
            .hover(|el| el.opacity(0.86))
    } else {
        btn.bg(skin.card)
            .text_color(skin.ink)
            .shadow(shadow)
            .hover(move |el| el.shadow(hot))
    };
    btn.on_click(cx.listener(move |g, _, _, cx| act(g, cx)))
        .child(label)
        .into_any_element()
}

fn meta_el(
    state: &AgentTrailState,
    step: &Step,
    index: usize,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let clean = skin.clean;
    let inner = match step.phase {
        Phase::Running => div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(shine(
                step.status.into(),
                skin.accent,
                format!("atr-shine-{}-{index}", state.run),
            ))
            .child(
                div()
                    .min_w(px(22.71))
                    .text_right()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(skin.faint)
                    .font_features(nums())
                    .child(live(state.clock, step.started)),
            )
            .into_any_element(),
        Phase::Waiting => needs_btn(state, skin, cx),
        Phase::Pending if step.gate => badge("Approval", false, 0., skin).into_any_element(),
        Phase::Declined => div()
            .text_size(px(12.))
            .line_height(px(16.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(skin.muted)
            .child("Declined")
            .into_any_element(),
        Phase::Done if step.dur > 0. => div()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(skin.faint)
            .font_features(nums())
            .child(dur(step.dur))
            .into_any_element(),
        _ => return None,
    };
    let id = format!("atr-meta-{}-{index}", state.run);
    Some(
        div()
            .relative()
            .ml_auto()
            .pl(px(12.))
            .max_w(relative(0.4))
            .flex_shrink_0()
            .child(inner)
            .with_animation(
                id,
                Animation::new(Duration::from_millis(260)),
                move |el, t| {
                    let e = ease(clean, t);
                    el.opacity(e.max(0.001)).top(px(3. * (1. - e)))
                },
            )
            .into_any_element(),
    )
}

fn needs_btn(state: &AgentTrailState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let turn = ask_amount(state, 200., |t| ease(skin.clean, t));
    let mut btn = badge("Needs you", true, turn, skin)
        .id(format!("atr-needs-{}", state.run))
        .cursor_pointer();
    let ring = skin.need_shadow.clone();
    btn = if state.ask {
        btn.shadow(ring)
    } else {
        btn.hover(move |el| el.shadow(ring))
    };
    btn.on_click(cx.listener(|g, _, _, cx| {
        g.agent_trail.toggle_ask();
        cx.notify();
    }))
    .into_any_element()
}

fn badge(label: &'static str, chevron: bool, turn: f32, skin: &Skin) -> Div {
    let mut el = div()
        .h(px(20.))
        .px(px(7.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(4.))
        .bg(skin.badge_wash)
        .text_size(px(12.))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.badge)
        .child(label);
    if chevron {
        el = el.child(need_chevron(turn, skin.badge));
    }
    el
}

fn stub(top: bool, accent: f32, hide: f32, skin: &Skin) -> AnyElement {
    let mut el = div()
        .absolute()
        .left(px(16.25))
        .w(px(1.5))
        .h(px(8.))
        .bg(skin.line)
        .opacity((1. - hide).max(0.));
    el = if top {
        el.top(px(0.))
    } else {
        el.bottom(px(0.))
    };
    if accent > 0.02 {
        let color = skin.accent;
        el = el.child(div().absolute().inset_0().bg(color).opacity(accent));
    }
    el.into_any_element()
}

fn mark_kind(step: &Step) -> Kind {
    match step.phase {
        Phase::Done => Kind::Done,
        Phase::Declined => Kind::Declined,
        Phase::Running => Kind::Running,
        Phase::Waiting => Kind::Waiting,
        Phase::Pending if step.gate => Kind::Gate,
        Phase::Pending => Kind::Pending,
    }
}

fn title_color(step: &Step, skin: &Skin) -> Hsla {
    match step.phase {
        Phase::Running | Phase::Waiting => skin.ink,
        Phase::Pending | Phase::Declined => skin.muted,
        Phase::Done => skin.text,
    }
}

fn sub_phase(parent: Phase, index: usize, count: usize) -> Phase {
    if parent == Phase::Done || index + 1 < count {
        Phase::Done
    } else {
        Phase::Running
    }
}

fn running_sub(step: &Step) -> Option<usize> {
    if step.phase == Phase::Running && step.subs > 0 {
        Some(step.subs as usize - 1)
    } else {
        None
    }
}

fn dot_look(parent: Phase, phase: Phase) -> (bool, bool, bool) {
    match phase {
        Phase::Pending => (false, true, false),
        Phase::Running => (true, false, true),
        Phase::Done if parent == Phase::Done => (true, false, false),
        _ => (false, false, false),
    }
}

fn tool_opacity(phase: Phase, at: f32, clock: f32) -> f32 {
    if phase == Phase::Pending {
        return 0.55;
    }
    if at < 0. {
        return 1.;
    }
    0.55 + 0.45 * ease_std(((clock - at) / 300.).clamp(0., 1.))
}

fn shown(
    clock: f32,
    at: f32,
    ms: f32,
    from_on: bool,
    on: bool,
    ease_fn: impl Fn(f32) -> f32,
) -> f32 {
    let to = if on { 1. } else { 0. };
    let from = if from_on { 1. } else { 0. };
    if at < 0. {
        return to;
    }
    from + (to - from) * ease_fn(((clock - at) / ms).clamp(0., 1.))
}

fn ask_amount(state: &AgentTrailState, ms: f32, ease_fn: impl Fn(f32) -> f32) -> f32 {
    let to = if state.ask { 1. } else { 0. };
    if state.ask_at < 0. {
        return to;
    }
    let from = 1. - to;
    from + (to - from) * ease_fn(((state.clock - state.ask_at) / ms).clamp(0., 1.))
}

fn live(clock: f32, started: f32) -> String {
    let elapsed = (clock - started).max(0.);
    dur((elapsed / 1000.).floor() * 1000.)
}

fn dur(ms: f32) -> String {
    if !ms.is_finite() || ms < 0. {
        return String::new();
    }
    let t = (ms / 1000.).round() as i32;
    if t < 1 {
        return "<1s".into();
    }
    if t < 60 {
        return format!("{t}s");
    }
    let minutes = t / 60;
    if minutes < 60 {
        let secs = t % 60;
        return if secs == 0 {
            format!("{minutes}m")
        } else {
            format!("{minutes}m {secs}s")
        };
    }
    let hours = minutes / 60;
    if hours < 24 {
        let rest = minutes % 60;
        return if rest == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {rest}m")
        };
    }
    let days = hours / 24;
    let rest = hours % 24;
    if rest == 0 {
        format!("{days}d")
    } else {
        format!("{days}d {rest}h")
    }
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn clip_detail(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= 22 {
        return text.to_string();
    }
    let tail = (22.0_f32 * 0.62).ceil() as usize;
    let head = 22 - tail - 1;
    let start: String = chars[..head].iter().collect();
    let end: String = chars[chars.len() - tail..].iter().collect();
    format!("{start}…{end}")
}
