//! Handoff Relay. The baton walks triage → researcher → writer → reviewer.
//!
//! `tick` is the gallery's 50ms clock. The scripted run lasts 10.5s, holds
//! 4.2s, then replays. A click that takes over clears `auto` so the loop
//! does not resume under the user. Opening a card does not pause playback.

use std::cell::Cell;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::handoff_relay_card::{card, log};
use super::handoff_relay_mark::{
    agent_color, edge, format_cost, format_time, glyph, mark, mix, nums, pop,
    tile_shadow, tokens, Glyph, Logo, Tokens, TAIL,
};
use super::lanes::Look;

pub(super) const FRAME: f32 = 400.;
const END: f32 = 10_500.;
const HOLD: f32 = 4_200.;
pub(super) const ROWS: f32 = 5.;

pub(super) struct Agent {
    pub(super) id: &'static str,
    pub(super) name: &'static str,
    pub(super) role: &'static str,
    pub(super) model: &'static str,
    pub(super) doing: &'static str,
}

pub(super) const AGENTS: [Agent; 4] = [
    Agent { id: "triage", name: "Triage", role: "Router", model: "Haiku 5.5", doing: "classifying the request" },
    Agent { id: "researcher", name: "Researcher", role: "Analyst", model: "Opus 5.5", doing: "pulling 6 sources" },
    Agent { id: "writer", name: "Writer", role: "Author", model: "GPT-5", doing: "drafting the summary" },
    Agent { id: "reviewer", name: "Reviewer", role: "Approver", model: "Gemini Pro", doing: "checking the draft" },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    Approved,
    Failed,
}

pub(super) struct Step {
    pub(super) at: f32,
    pub(super) agent: usize,
    pub(super) to: Option<usize>,
    pub(super) text: &'static str,
    pub(super) note: Option<&'static str>,
    pub(super) logo: Option<Logo>,
    pub(super) fill: bool,
    pub(super) cost: f32,
    pub(super) end: Option<End>,
}

const fn step(
    at: f32,
    agent: usize,
    to: Option<usize>,
    text: &'static str,
    note: Option<&'static str>,
    logo: Option<Logo>,
    fill: bool,
    cost: f32,
    end: Option<End>,
) -> Step {
    Step { at, agent, to, text, note, logo, fill, cost, end }
}

pub(super) const EVENTS: [Step; 19] = [
    step(0., 0, None, "Run started", Some("from Intercom"), Some(Logo::Intercom), true, 0.0021, None),
    step(500., 0, None, "parsing request intent", None, None, false, 0.0021, None),
    step(900., 0, None, "scope: churn analysis", None, None, false, 0.0021, None),
    step(1400., 0, None, "picking research route", None, Some(Logo::Linear), false, 0.0021, None),
    step(1800., 0, Some(1), "classified as research", None, None, false, 0.0021, None),
    step(3000., 1, None, "querying Q2 ticket archive", None, Some(Logo::Intercom), true, 0.0384, None),
    step(3500., 1, None, "214 tickets matched", None, Some(Logo::Intercom), true, 0.0384, None),
    step(4100., 1, None, "clustering churn themes", None, None, false, 0.0384, None),
    step(4600., 1, None, "6 sources shortlisted", None, Some(Logo::Sheets), false, 0.0384, None),
    step(5100., 1, Some(2), "6 sources attached", None, None, false, 0.0384, None),
    step(5900., 2, None, "outlining summary", None, Some(Logo::Notion), false, 0.0217, None),
    step(6600., 2, None, "drafting 3 key drivers", None, Some(Logo::Notion), false, 0.0217, None),
    step(7100., 2, None, "citing sources", None, Some(Logo::Sheets), false, 0.0217, None),
    step(7600., 2, None, "attaching draft v1", None, Some(Logo::Notion), false, 0.0217, None),
    step(8000., 2, Some(3), "draft v1 attached", None, None, false, 0.0217, None),
    step(9100., 3, None, "checking citations", None, None, false, 0.0146, None),
    step(9600., 3, None, "policy scan clean", None, Some(Logo::Linear), false, 0.0146, None),
    step(10_000., 3, None, "posting to #cx-insights", None, Some(Logo::Slack), false, 0.0146, None),
    step(10_500., 3, None, "Approved", Some("Reviewer signed off"), None, false, 0.0146, Some(End::Approved)),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Idle,
    Running,
    Paused,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Face {
    Active,
    Done,
    Waiting,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Step,
    Handoff,
    End,
}

pub(super) struct Now {
    pub(super) n: usize,
    pub(super) holder: usize,
    pub(super) hops: usize,
    pub(super) visited: [bool; 4],
    pub(super) held: [f32; 4],
    pub(super) hop_from: usize,
    pub(super) hop_to: usize,
    pub(super) hop_at: f32,
    pub(super) hopped: bool,
    pub(super) done: bool,
    pub(super) failed: bool,
    pub(super) cost: f32,
    pub(super) phase: Phase,
    pub(super) end_at: f32,
    pub(super) end_text: &'static str,
}

pub(super) fn shown(clock: f32) -> usize {
    EVENTS.iter().position(|ev| ev.at > clock).unwrap_or(EVENTS.len())
}

fn now_at(clock: f32, playing: bool) -> Now {
    let n = shown(clock);
    let mut holder = 0usize;
    let mut hops = 0usize;
    let mut visited = [false; 4];
    visited[0] = true;
    let mut held = [0f32; 4];
    let mut started = 0f32;
    let mut hopped = false;
    let mut hop_from = 0usize;
    let mut hop_to = 0usize;
    let mut hop_at = 0f32;
    let mut done = false;
    let mut failed = false;
    let mut cost = 0f32;
    let mut end_at = END;
    let mut end_text = "Approved";
    for ev in EVENTS.iter().take(n) {
        cost += ev.cost;
        if let Some(end) = ev.end {
            done = true;
            failed = end == End::Failed;
            end_at = ev.at;
            end_text = ev.text;
            break;
        }
        if let Some(to) = ev.to {
            if to != holder {
                held[holder] += ev.at - started;
                hop_from = holder;
                holder = to;
                hop_to = to;
                started = ev.at;
                hop_at = ev.at;
                hopped = true;
                hops += 1;
                visited[holder] = true;
            }
        }
    }
    let until = if done { end_at } else { clock };
    held[holder] += (until - started).max(0.);
    let phase = if done {
        Phase::Done
    } else if playing {
        Phase::Running
    } else if clock > 0. {
        Phase::Paused
    } else {
        Phase::Idle
    };
    Now {
        n, holder, hops, visited, held, hop_from, hop_to, hop_at, hopped, done, failed, cost, phase,
        end_at, end_text,
    }
}

pub(super) fn face_of(index: usize, now: &Now) -> Face {
    if index == now.holder {
        if now.failed {
            Face::Failed
        } else if now.done {
            Face::Done
        } else if now.phase == Phase::Idle {
            Face::Waiting
        } else {
            Face::Active
        }
    } else if now.visited[index] && now.phase != Phase::Idle {
        Face::Done
    } else {
        Face::Waiting
    }
}

fn lit(index: usize, now: &Now) -> bool {
    let mut far = -1i32;
    for (i, on) in now.visited.iter().enumerate() {
        if *on {
            far = i as i32;
        }
    }
    (index as i32) < far && now.phase != Phase::Idle
}

fn burst_at(now: &Now, clock: f32) -> Option<usize> {
    if !now.hopped || now.phase != Phase::Running || clock - now.hop_at >= 1200. {
        return None;
    }
    let span = now.hop_from as i32 - now.hop_to as i32;
    if span.abs() != 1 {
        return None;
    }
    Some(now.hop_from.min(now.hop_to))
}

fn lit_at(index: usize) -> f32 {
    EVENTS.iter().find(|ev| ev.to == Some(index + 1)).map(|ev| ev.at).unwrap_or(0.)
}

pub(super) fn received(index: usize) -> f32 {
    if index == 0 {
        0.
    } else {
        EVENTS.iter().find(|ev| ev.to == Some(index)).map(|ev| ev.at).unwrap_or(0.)
    }
}

fn log_offset(clock: f32, row: f32) -> f32 {
    let n = shown(clock);
    if n == 0 {
        return 0.;
    }
    let goal = ((n as f32 - ROWS) * row).max(0.);
    let prev = ((n as f32 - ROWS - 1.) * row).max(0.);
    let u = ((clock - EVENTS[n - 1].at) / 320.).clamp(0., 1.);
    let eased = 1. - (1. - u).powi(3);
    prev + (goal - prev) * eased
}

pub(super) fn lane_inner(tray: f32) -> f32 {
    FRAME - tray * 2. - 16.
}

fn take_scale(t: f32, ease: fn(f32) -> f32) -> f32 {
    if t < 0.45 {
        1. + 0.12 * ease(t / 0.45)
    } else {
        1.12 - 0.12 * ease((t - 0.45) / 0.55)
    }
}

fn clear(color: Hsla) -> Hsla {
    let mut rgba = Rgba::from(color);
    rgba.a = 0.;
    Hsla::from(rgba)
}

fn spark_paint(color: Hsla) -> Background {
    linear_gradient(
        90.,
        LinearColorStop { color: clear(color), percentage: 0. },
        LinearColorStop { color, percentage: 1. },
    )
}

fn ambient(index: usize, elapsed: f32, width: f32) -> (f32, f32) {
    let delay = index as f32 * 1300. + 900.;
    if elapsed < delay {
        return (-TAIL, 0.);
    }
    let u = ((elapsed - delay) % 3400.) / 3400.;
    let left = if u < 0.30 {
        -TAIL + (width + TAIL) * (u / 0.30)
    } else {
        width
    };
    let op = if u < 0.04 {
        u / 0.04
    } else if u < 0.24 {
        1.
    } else if u < 0.30 {
        (0.30 - u) / 0.06
    } else {
        0.
    };
    (left, op)
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Idle => "idle",
        Phase::Running => "running",
        Phase::Paused => "paused",
        Phase::Done => "done",
    }
}

pub(super) struct HandoffRelayState {
    pub(super) auto: bool,
    pub(super) playing: bool,
    pub(super) clock: f32,
    pub(super) hold: f32,
    pub(super) epoch: u32,
    pub(super) open: Option<usize>,
    pub(super) open_n: u32,
    pub(super) follow: bool,
    pub(super) scroll: ScrollHandle,
    pub(super) row_h: Cell<f32>,
}

impl HandoffRelayState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            playing: true,
            clock: 0.,
            hold: 0.,
            epoch: 0,
            open: None,
            open_n: 0,
            follow: true,
            scroll: ScrollHandle::new(),
            row_h: Cell::new(32.),
        }
    }

    pub(super) fn tick(&mut self) {
        if self.playing {
            self.clock += 50.;
            if self.clock >= END {
                self.clock = END;
                self.playing = false;
                if self.auto {
                    self.hold = HOLD;
                }
            }
        } else if self.auto && self.hold > 0. {
            self.hold -= 50.;
            if self.hold <= 0. {
                self.replay(false);
            }
        }
        if self.follow {
            let y = log_offset(self.clock, self.row_h.get());
            self.scroll.set_offset(point(px(0.), px(-y)));
        }
    }

    fn tune(&mut self) {
        self.auto = false;
        self.hold = 0.;
    }

    fn replay(&mut self, user: bool) {
        if user {
            self.auto = false;
        }
        self.playing = true;
        self.clock = 0.;
        self.hold = 0.;
        self.epoch = self.epoch.wrapping_add(1);
        self.open = None;
        self.follow = true;
        self.scroll.set_offset(point(px(0.), px(0.)));
    }

    fn toggle(&mut self) {
        self.open = None;
        self.tune();
        if now_at(self.clock, self.playing).done {
            self.replay(true);
        } else {
            self.playing = !self.playing;
        }
    }

    fn restart(&mut self) {
        if now_at(self.clock, self.playing).phase == Phase::Idle {
            return;
        }
        self.replay(true);
    }

    pub(super) fn jump(&mut self, at: f32) {
        self.tune();
        self.clock = at.min(END);
        self.open = None;
        self.follow = true;
        let y = log_offset(self.clock, self.row_h.get());
        self.scroll.set_offset(point(px(0.), px(-y)));
    }

    fn open_agent(&mut self, index: usize) {
        self.tune();
        if self.open == Some(index) {
            self.open = None;
        } else {
            self.open = Some(index);
            self.open_n = self.open_n.wrapping_add(1);
        }
    }

    pub(super) fn close_card(&mut self) -> bool {
        if self.open.take().is_some() {
            self.tune();
            true
        } else {
            false
        }
    }
}

pub(super) fn handoff_relay_view(
    state: &HandoffRelayState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = tokens(look == Look::Clean);
    state.row_h.set(skin.row);
    if state.follow {
        let y = log_offset(state.clock, skin.row);
        state.scroll.set_offset(point(px(0.), px(-y)));
    }
    let now = now_at(state.clock, state.playing);
    let body = div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(head(state, &now, &skin))
        .child(lane(state, &now, &skin, cx))
        .child(log(state, &now, &skin, cx))
        .child(foot(state, &now, &skin, cx));
    let mut root = div()
        .id("hr-root")
        .relative()
        .w(px(FRAME))
        .flex_shrink_0()
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .on_click(cx.listener(|g, _, _, cx| {
            if g.handoff_relay.close_card() {
                cx.notify();
            }
        }));
    if skin.clean {
        root = root.rounded(px(skin.radius)).bg(skin.card).shadow(edge(true)).child(body);
    } else {
        root = root.p(px(skin.tray_pad)).rounded(px(skin.radius)).bg(skin.tray).child(
            div()
                .rounded(px(12.))
                .bg(skin.card)
                .shadow(edge(false))
                .overflow_hidden()
                .child(body),
        );
    }
    if let Some(index) = state.open {
        root = root.child(card(state, &now, index, &skin, cx));
    }
    root.into_any_element()
}

fn head(state: &HandoffRelayState, now: &Now, skin: &Tokens) -> AnyElement {
    let clock = if now.done { now.end_at } else { state.clock };
    let mut time = div()
        .font_features(nums())
        .font_weight(skin.sum_w)
        .child(format_time(clock));
    if !skin.clean {
        time = time.text_color(skin.ink);
    }
    let mut sum = div()
        .flex()
        .flex_shrink_0()
        .gap(px(skin.sum_gap))
        .pt(px(if skin.clean { 2. } else { 1. }))
        .text_size(px(skin.sum))
        .line_height(px(if skin.clean { 16. } else { 18. }))
        .text_color(skin.muted)
        .child(time);
    if EVENTS.iter().any(|ev| ev.cost > 0.) {
        sum = sum.child(div().font_features(nums()).child(format_cost(now.cost)));
    }
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .pt(px(skin.head_pt))
        .px(px(skin.head_px))
        .pb(px(skin.head_pb))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(skin.title_gap))
                .child(
                    div()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(skin.title))
                        .line_height(px(20.))
                        .font_weight(skin.title_w)
                        .text_color(skin.strong)
                        .child("Handoff Relay"),
                )
                .child(
                    div()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(skin.task))
                        .line_height(px(skin.task_lh))
                        .text_color(skin.muted)
                        .child("Summarize churn drivers from Q2 tickets"),
                ),
        )
        .child(sum)
        .into_any_element()
}

fn lane(
    state: &HandoffRelayState,
    now: &Now,
    skin: &Tokens,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let inner = lane_inner(skin.tray_pad);
    let col = inner / 4.;
    let seg_w = (col - skin.tile - skin.gap * 2.).max(1.);
    let block = skin.tile + 10. + skin.name_lh + skin.role_lh;
    let mut row = div().relative().w(px(inner)).h(px(block));
    for i in 0..3 {
        row = row.child(segment(state, now, i, seg_w, skin));
    }
    let mut agents = div().flex().flex_row().size_full();
    for i in 0..4 {
        agents = agents.child(agent_col(state, now, i, col, skin, cx));
    }
    row = row.child(agents);
    let rule = if skin.clean { -0.5 } else { -1. };
    div()
        .pt(px(skin.lane_top))
        .pb(px(skin.lane_bot))
        .px(px(8.))
        .shadow(vec![BoxShadow::new(px(0.), px(rule), skin.line).inset()])
        .child(row)
        .into_any_element()
}

fn segment(state: &HandoffRelayState, now: &Now, index: usize, width: f32, skin: &Tokens) -> AnyElement {
    let col = lane_inner(skin.tray_pad) / 4.;
    let left = (index as f32 + 0.5) * col + skin.tile / 2. + skin.gap;
    let top = skin.tile / 2. - skin.stroke / 2.;
    let mut rail = div().relative().size_full().bg(skin.rail).rounded(px(2.));
    if lit(index, now) {
        let link = skin.link;
        let ease = skin.ease;
        rail = rail.child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .h_full()
                .bg(link)
                .with_animation(
                    format!("hr-fill-{}-{index}", state.epoch),
                    Animation::new(Duration::from_millis(700)),
                    move |el, t| el.w(px((width * ease(t)).max(0.))),
                ),
        );
        let (spark_left, op) = ambient(index, state.clock - lit_at(index), width);
        rail = rail.child(streak(spark_left, op, skin.spark, if skin.clean { -0.25 } else { 0. }));
    }
    if burst_at(now, state.clock) == Some(index) {
        let ease = skin.ease;
        let color = skin.spark;
        let top_spark = if skin.clean { -0.25 } else { 0. };
        rail = rail.child(
            div()
                .absolute()
                .top(px(top_spark))
                .left(px(-TAIL))
                .w(px(TAIL))
                .h(px(2.))
                .rounded(px(2.))
                .opacity(0.)
                .bg(spark_paint(color))
                .with_animation(
                    format!("hr-burst-{}-{}", state.epoch, now.hops),
                    Animation::new(Duration::from_millis(700)),
                    move |el, t| {
                        let left = -TAIL + (width + TAIL) * ease(t);
                        let op = if t < 0.12 {
                            ease(t / 0.12)
                        } else if t < 0.80 {
                            1.
                        } else {
                            1. - ease((t - 0.80) / 0.20)
                        };
                        el.left(px(left)).opacity(op.max(0.))
                    },
                ),
        );
    }
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(skin.stroke))
        .overflow_hidden()
        .rounded(px(2.))
        .child(rail)
        .into_any_element()
}

fn streak(left: f32, op: f32, color: Hsla, top: f32) -> AnyElement {
    div()
        .absolute()
        .top(px(top))
        .left(px(left))
        .w(px(TAIL))
        .h(px(2.))
        .rounded(px(2.))
        .opacity(op)
        .bg(spark_paint(color))
        .into_any_element()
}

fn agent_col(
    state: &HandoffRelayState,
    now: &Now,
    index: usize,
    col: f32,
    skin: &Tokens,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let agent = &AGENTS[index];
    let face = face_of(index, now);
    let open = state.open == Some(index);
    let color = match face {
        Face::Waiting => skin.faint,
        Face::Failed => skin.failed_ink,
        _ => agent_color(index),
    };
    let busy = face == Face::Active && now.phase == Phase::Running;
    let shine = busy;
    let ease = skin.ease;
    let tile = skin.tile;
    let radius = skin.tile_r;
    let shadow = tile_shadow(skin.clean, open);
    let card = skin.card;
    let face_el = div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .size(px(tile))
        .rounded(px(radius))
        .flex()
        .items_center()
        .justify_center()
        .bg(card)
        .shadow(shadow)
        .child(mark(agent.id, color, busy, false, &format!("tile-{}-{}", state.epoch, index)));
    let face_el = if face == Face::Active {
        face_el
            .with_animation(
                format!("hr-take-{}-{index}", state.epoch),
                Animation::new(Duration::from_millis(520)),
                move |el, t| {
                    let s = take_scale(t, ease);
                    let side = tile * s;
                    let inset = (tile - side) / 2.;
                    el.left(px(inset)).top(px(inset)).size(px(side)).rounded(px(radius * s))
                },
            )
            .into_any_element()
    } else {
        face_el.into_any_element()
    };
    let role_color = if face == Face::Failed { skin.failed_ink } else { skin.muted };
    let role = if face == Face::Failed { "Failed" } else { agent.role };
    let mut column = div()
        .id(format!("hr-agent-{index}"))
        .w(px(col))
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .px(px(2.))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.handoff_relay.open_agent(index);
            cx.stop_propagation();
            cx.notify();
        }));
    if face == Face::Waiting && !open {
        column = column.opacity(0.45).hover(|style| style.opacity(1.));
    }
    column
        .child(
            div()
                .relative()
                .size(px(tile))
                .mb(px(10.))
                .flex_shrink_0()
                .child(face_el),
        )
        .child(name_line(agent.name, shine, skin, state.epoch, index))
        .child(clipped(role, skin.role, skin.role_lh, role_color, FontWeight::NORMAL))
        .into_any_element()
}

fn name_line(text: &'static str, shine: bool, skin: &Tokens, epoch: u32, index: usize) -> AnyElement {
    let el = div()
        .w_full()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_align(TextAlign::Center)
        .text_size(px(skin.name))
        .line_height(px(skin.name_lh))
        .text_color(skin.ink)
        .font_weight(skin.name_w)
        .child(text);
    if shine {
        let ink = skin.ink;
        let faint = skin.faint;
        el.with_animation(
            format!("hr-shine-{epoch}-{index}"),
            Animation::new(Duration::from_millis(1100)).repeat(),
            move |el, t| {
                let dist = (0.5 - (1. - t)).abs();
                let band = (1. - dist / 0.18).clamp(0., 1.);
                el.text_color(mix(ink, faint, band))
            },
        )
        .into_any_element()
    } else {
        el.into_any_element()
    }
}

fn clipped(text: &str, size: f32, lh: f32, color: Hsla, weight: FontWeight) -> AnyElement {
    div()
        .w_full()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_align(TextAlign::Center)
        .text_size(px(size))
        .line_height(px(lh))
        .text_color(color)
        .font_weight(weight)
        .child(text.to_string())
        .into_any_element()
}


pub(super) fn badge(text: &str, failed: bool, skin: &Tokens, key: String) -> AnyElement {
    let bg = if failed { skin.failed_bg } else { skin.approved_bg };
    let ink = if failed { skin.failed_ink } else { skin.approved_ink };
    let h = skin.badge_h;
    let pad = skin.badge_px;
    let font = skin.badge;
    let ease = skin.ease;
    div()
        .flex_shrink_0()
        .h(px(h))
        .px(px(pad))
        .rounded(px(skin.badge_r))
        .bg(bg)
        .text_color(ink)
        .text_size(px(font))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .child(text.to_string())
        .with_animation(key, Animation::new(Duration::from_millis(260)), move |el, t| {
            let u = ease(t);
            let s = 0.8 + 0.2 * u;
            el.h(px(h * s))
                .px(px(pad * s))
                .text_size(px(font * s))
                .line_height(px(h * s))
                .opacity(u.max(0.001))
        })
        .into_any_element()
}

pub(super) fn rise(el: Div, id: String, ease: fn(f32) -> f32) -> AnyElement {
    el.opacity(0.)
        .relative()
        .top(px(4.))
        .with_animation(id, Animation::new(Duration::from_millis(220)), move |el, t| {
            let u = ease(t);
            el.opacity(u.max(0.001)).top(px(4. * (1. - u)))
        })
        .into_any_element()
}

fn foot(
    state: &HandoffRelayState,
    now: &Now,
    skin: &Tokens,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let status = status_line(state, now, skin);
    let idle = now.phase == Phase::Idle;
    let mut controls = div().ml_auto().flex().flex_shrink_0().items_center().gap(px(4.));
    if now.phase != Phase::Done {
        let mut restart = div()
            .id("hr-restart")
            .size(px(skin.ctrl))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(skin.ctrl_r))
            .child(glyph(Glyph::Restart, 16., skin.muted));
        if idle {
            restart = restart.opacity(0.4);
        } else {
            let hover = skin.hover;
            let ink = skin.ink;
            restart = restart.cursor_pointer().hover(move |style| style.bg(hover).text_color(ink)).on_click(
                cx.listener(|g, _, _, cx| {
                    g.handoff_relay.restart();
                    cx.stop_propagation();
                    cx.notify();
                }),
            );
        }
        controls = controls.child(restart);
    }
    let (label, icon) = match now.phase {
        Phase::Running => ("Pause", Glyph::Pause),
        Phase::Done => ("Replay", Glyph::Restart),
        Phase::Paused => ("Resume", Glyph::Play),
        Phase::Idle => ("Start", Glyph::Play),
    };
    let mut play = div()
        .id("hr-play")
        .h(px(skin.btn_h))
        .pl(px(skin.btn_pl))
        .pr(px(skin.btn_pr))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(skin.btn_r))
        .bg(skin.card)
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.strong)
        .cursor_pointer()
        .on_click(cx.listener(|g, _, _, cx| {
            g.handoff_relay.toggle();
            cx.stop_propagation();
            cx.notify();
        }))
        .child(glyph(icon, 16., skin.muted))
        .child(label);
    if skin.clean {
        play = play.shadow(edge(true));
        let bg = mix(skin.card, skin.strong, 0.04);
        play = play.hover(move |style| style.bg(bg));
    } else {
        play = play.shadow(edge(false)).hover(|style| style.shadow(pop(false)));
    }
    controls = controls.child(play);
    let mut bar = div()
        .h(px(skin.foot_h))
        .pl(px(skin.foot_pl))
        .pr(px(skin.foot_pr))
        .pt(px(skin.foot_pt))
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(skin.foot))
        .child(status)
        .child(controls);
    if skin.foot_rule {
        bar = bar.shadow(vec![BoxShadow::new(px(0.), px(0.5), skin.line).inset()]);
    }
    bar.into_any_element()
}

fn status_line(state: &HandoffRelayState, now: &Now, skin: &Tokens) -> AnyElement {
    let mut line = div().flex().flex_1().min_w_0().items_center().overflow_hidden();
    match now.phase {
        Phase::Done => {
            let failed = now.failed;
            line = line.child(badge(
                now.end_text,
                failed,
                skin,
                format!("hr-fbadge-{}", state.epoch),
            ));
            line = line.child(div().ml(px(4.)).child("in "));
            line = line.child(
                div().font_features(nums()).child(format_time(now.end_at)),
            );
            if now.hops > 0 {
                let word = if now.hops == 1 { "handoff" } else { "handoffs" };
                line = line
                    .child(div().text_color(skin.faint).child(" · "))
                    .child(format!("{} {word}", now.hops));
            }
        }
        Phase::Paused => {
            line = line
                .child("Paused at ")
                .child(div().font_features(nums()).child(format_time(state.clock)));
        }
        Phase::Idle => {
            line = line.child("Ready to start");
        }
        Phase::Running => {
            let agent = &AGENTS[now.holder];
            line = line
                .child(
                    div()
                        .w(px(12.))
                        .h(px(20.))
                        .mr(px(8.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .child(mark(
                            agent.id,
                            agent_color(now.holder),
                            true,
                            true,
                            &format!("now-{}", state.epoch),
                        )),
                )
                .child(
                    div()
                        .text_color(skin.ink)
                        .font_weight(skin.hand_w)
                        .flex_shrink_0()
                        .child(agent.name),
                )
                .child(div().text_color(skin.faint).flex_shrink_0().child(" · "))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(agent.doing),
                );
        }
    }
    rise(
        line,
        format!("hr-status-{}-{}-{}", state.epoch, phase_name(now.phase), now.holder),
        skin.ease,
    )
}

