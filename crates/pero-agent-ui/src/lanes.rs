//! Agent Lanes, matching the affectUI Clean and Default previews.
//!
//! Time placement follows the preview: a 30 minute window pinned to now,
//! 5 minute ticks, and the demo clock that runs 30× until someone interacts.

use gpui_kit::prelude::*;
use gpui_kit::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

mod actions;
mod draw;
use actions::OpenTask;

use super::gallery::Gallery;

pub(super) const MINUTE: f64 = 60_000.0;
pub(super) const SPAN: f64 = 30.0 * MINUTE;
const SPEED: f64 = 30.0;
const ROW: f32 = 48.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    Clean,
    Default,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Status {
    Done,
    Running,
    Waiting,
    Failed,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::Running => "Running",
            Self::Waiting => "Needs you",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Mark {
    Claude,
    OpenAi,
    Gemini,
}

pub(crate) struct Agent {
    id: &'static str,
    name: &'static str,
    model: &'static str,
    mark: Mark,
}

#[derive(Clone)]
pub(crate) struct Task {
    pub(super) id: &'static str,
    agent: &'static str,
    title: &'static str,
    pub(super) status: Status,
    start: f64,
    end: Option<f64>,
    handoff: Option<&'static str>,
    summary: &'static [&'static str],
    ask: Option<&'static str>,
    tools: &'static [Tool],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tool {
    Google,
    Notion,
    Slack,
    Figma,
    Linear,
    GitHub,
    Hubspot,
    Stripe,
}

pub(super) struct Override {
    id: &'static str,
    status: Status,
    end: Option<f64>,
}

pub(crate) struct LanesDemo {
    origin: f64,
    real_origin: f64,
    auto: bool,
    open: Option<&'static str>,
    details: Option<&'static str>,
    focus: RefCell<HashMap<&'static str, FocusHandle>>,
    overrides: Vec<Override>,
}

pub(crate) struct Paint {
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    rail: Hsla,
    wash: Hsla,
    fill: Hsla,
    done: Hsla,
    solid: Hsla,
    on_solid: Hsla,
    run_bg: Hsla,
    run_fg: Hsla,
    run_edge: Hsla,
    warn_bg: Hsla,
    warn_fg: Hsla,
    danger_bg: Hsla,
    danger_fg: Hsla,
    spark: Hsla,
    tip_bg: Hsla,
    tip_text: Hsla,
    tip_head: Hsla,
    tray: Hsla,
}

pub(crate) struct Frame {
    outer: f32,
    inset: f32,
    card_radius: f32,
    tray_radius: f32,
    names: f32,
    pad_r: f32,
    pad_t: f32,
    pad_b: f32,
    avatar: f32,
    avatar_radius: f32,
    font: f32,
    block_radius: f32,
    block_pad: f32,
    bar_top: f32,
    bar_x: f32,
    bar_bottom: f32,
    bar_right: f32,
    bar_line: bool,
    window_pill: bool,
    ask_w: f32,
    ask_pad: f32,
    ask_radius: f32,
    tip_w: f32,
    tip_px: f32,
    tip_py: f32,
    tip_radius: f32,
    tip_font: f32,
    tip_line: f32,
    tip_head: f32,
    btn_h: f32,
    btn_px: f32,
    btn_radius: f32,
}

impl Frame {
    fn card_w(&self) -> f32 {
        self.outer - self.inset * 2.
    }

    fn track_w(&self) -> f32 {
        self.card_w() - self.names - self.pad_r
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn wall_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64() * 1000.)
        .unwrap_or(0.)
}

fn format_ms(ms: f64) -> String {
    let minutes = (ms / MINUTE).round().max(0.) as i64;
    if minutes < 60 {
        return format!("{minutes}m");
    }
    let hours = minutes / 60;
    let rest = minutes % 60;
    if hours < 24 {
        return if rest == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {rest}m")
        };
    }
    let days = hours / 24;
    let hour = hours % 24;
    if hour == 0 {
        format!("{days}d")
    } else {
        format!("{days}d {hour}h")
    }
}

pub(super) fn tick_agos(span: f64) -> Vec<f64> {
    const STEPS: [f64; 11] = [1., 5., 10., 15., 30., 60., 120., 180., 360., 720., 1440.];
    let step_min = STEPS
        .into_iter()
        .find(|step| span / (step * MINUTE) <= 6.)
        .unwrap_or_else(|| (span / (8640. * MINUTE)).ceil() * 1440.);
    let step = step_min * MINUTE;
    let mut ago = Vec::new();
    let mut n = span - step;
    while n > 0. {
        ago.push(n);
        n -= step;
    }
    ago
}

pub(super) fn x_px(time: f64, now: f64, width: f32) -> f32 {
    ((time - (now - SPAN)) / SPAN * f64::from(width)) as f32
}

fn paint_of(look: Look) -> Paint {
    match look {
        Look::Clean => Paint {
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            rail: hue(0x00000026),
            wash: hue(0x00000008),
            fill: hue(0x0000000f),
            done: hue(0x0000000d),
            solid: hue(0x000000e0),
            on_solid: hue(0xfcfcfcff),
            run_bg: hue(0x008ff519),
            run_fg: hue(0x006dcbf2),
            run_edge: hue(0x0060e280),
            warn_bg: hue(0xff9c0029),
            warn_fg: hue(0xb25e00ff),
            danger_bg: hue(0xf52b0018),
            danger_fg: hue(0xd72400da),
            spark: hue(0x0060e2c3),
            tip_bg: hue(0x18181beb),
            tip_text: hue(0xffffffdb),
            tip_head: hue(0xffffff8c),
            tray: hue(0x00000000),
        },
        Look::Default => Paint {
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            line: hue(0xecececff),
            rail: hue(0xc4c4c8ff),
            wash: hue(0xf6f6f6ff),
            fill: hue(0xecececff),
            done: hue(0xf2f2f3ff),
            solid: hue(0x171717ff),
            on_solid: hue(0xffffffff),
            run_bg: hue(0x0190fe1a),
            run_fg: hue(0x4fb0feff),
            run_edge: hue(0x0190fe8c),
            warn_bg: hue(0xfff1e0ff),
            warn_fg: hue(0xb25e00ff),
            danger_bg: hue(0xfdeceaff),
            danger_fg: hue(0xc4320aff),
            spark: hue(0x0060e2c3),
            tip_bg: hue(0x171717eb),
            tip_text: hue(0xffffffdb),
            tip_head: hue(0xffffff8c),
            tray: hue(0xf0f0f0ff),
        },
    }
}

fn frame_of(look: Look) -> Frame {
    match look {
        Look::Clean => Frame {
            outer: 760.,
            inset: 0.,
            card_radius: 10.,
            tray_radius: 10.,
            names: 168.,
            pad_r: 16.,
            pad_t: 26.,
            pad_b: 12.,
            avatar: 24.,
            avatar_radius: 6.,
            font: 13.,
            block_radius: 6.,
            block_pad: 8.,
            bar_top: 14.,
            bar_x: 16.,
            bar_bottom: 14.,
            bar_right: 16.,
            bar_line: true,
            window_pill: false,
            ask_w: 280.,
            ask_pad: 12.,
            ask_radius: 10.,
            tip_w: 220.,
            tip_px: 10.,
            tip_py: 8.,
            tip_radius: 8.,
            tip_font: 12.,
            tip_line: 16.,
            tip_head: 11.,
            btn_h: 28.,
            btn_px: 10.,
            btn_radius: 6.,
        },
        Look::Default => Frame {
            outer: 760.,
            inset: 4.,
            card_radius: 16.,
            tray_radius: 20.,
            names: 168.,
            pad_r: 16.,
            pad_t: 26.,
            pad_b: 12.,
            avatar: 26.,
            avatar_radius: 13.,
            font: 14.,
            block_radius: 8.,
            block_pad: 10.,
            bar_top: 10.,
            bar_x: 14.,
            bar_bottom: 12.,
            bar_right: 10.,
            bar_line: false,
            window_pill: true,
            ask_w: 290.,
            ask_pad: 14.,
            ask_radius: 14.,
            tip_w: 230.,
            tip_px: 12.,
            tip_py: 10.,
            tip_radius: 12.,
            tip_font: 12.5,
            tip_line: 17.,
            tip_head: 11.5,
            btn_h: 30.,
            btn_px: 12.,
            btn_radius: 9.,
        },
    }
}

fn agents() -> &'static [Agent] {
    &[
        Agent {
            id: "research",
            name: "Researcher",
            model: "Opus 5.5",
            mark: Mark::Claude,
        },
        Agent {
            id: "writer",
            name: "Writer",
            model: "Sonnet 5.5",
            mark: Mark::Claude,
        },
        Agent {
            id: "review",
            name: "Reviewer",
            model: "GPT-6 Sol",
            mark: Mark::OpenAi,
        },
        Agent {
            id: "ops",
            name: "Ops",
            model: "Gemini 3.8 Flash",
            mark: Mark::Gemini,
        },
    ]
}

fn task(
    id: &'static str,
    agent: &'static str,
    title: &'static str,
    status: Status,
    start: f64,
    end: Option<f64>,
    handoff: Option<&'static str>,
    summary: &'static [&'static str],
    ask: Option<&'static str>,
    tools: &'static [Tool],
) -> Task {
    Task {
        id,
        agent,
        title,
        status,
        start,
        end,
        handoff,
        summary,
        ask,
        tools,
    }
}

pub(super) fn tasks_at(origin: f64, now: f64, auto: bool, overrides: &[Override]) -> Vec<Task> {
    let minutes = (now - origin) / MINUTE;
    let w1_done = minutes >= 4.;
    let r2_done = minutes >= 13.;
    let mut tasks = vec![
        task(
            "r1",
            "research",
            "Competitor pricing",
            Status::Done,
            origin - 27. * MINUTE,
            Some(origin - 16. * MINUTE),
            Some("w1"),
            &[
                "Checked 6 competitors",
                "Collected plans and prices",
                "Handed the table to the Writer",
            ],
            None,
            &[Tool::Google, Tool::Notion],
        ),
        task(
            "r2",
            "research",
            "Customer interviews",
            if r2_done {
                Status::Done
            } else {
                Status::Running
            },
            origin - 9. * MINUTE,
            r2_done.then_some(origin + 13. * MINUTE),
            None,
            &["Read 14 interview notes", "Grouping quotes by theme"],
            None,
            &[Tool::Notion, Tool::Slack],
        ),
        task(
            "w1",
            "writer",
            "Draft pricing page",
            if w1_done {
                Status::Done
            } else {
                Status::Running
            },
            origin - 15. * MINUTE,
            w1_done.then_some(origin + 4. * MINUTE),
            Some("v2"),
            &["Outlined the page", "Wrote plan copy and FAQ"],
            None,
            &[Tool::Figma, Tool::Notion],
        ),
        task(
            "v1",
            "review",
            "PR #482 billing",
            Status::Done,
            origin - 29. * MINUTE,
            Some(origin - 19. * MINUTE),
            None,
            &[
                "Read 12 changed files",
                "214 tests passed",
                "Left 3 comments",
            ],
            None,
            &[Tool::GitHub, Tool::Linear],
        ),
    ];
    if minutes >= 4. {
        tasks.push(task(
            "v2",
            "review",
            "Review pricing copy",
            Status::Running,
            origin + 4. * MINUTE,
            None,
            None,
            &["Checking tone and claims"],
            None,
            &[Tool::Figma],
        ));
    }
    tasks.push(task(
        "o1",
        "ops",
        "Sync CRM",
        Status::Failed,
        origin - 27. * MINUTE,
        Some(origin - 20.5 * MINUTE),
        None,
        &["Loaded 18,240 contacts", "Stopped at the API rate limit"],
        None,
        &[Tool::Hubspot],
    ));
    let o2 = if auto && minutes >= 9. {
        Status::Running
    } else {
        Status::Waiting
    };
    tasks.push(task(
        "o2",
        "ops",
        "Rotate API keys",
        o2,
        origin - 12. * MINUTE,
        None,
        None,
        &["Waiting for approval"],
        Some("Rotate the production Stripe and OpenAI keys? Jobs reconnect in ~30 s."),
        &[Tool::Stripe, Tool::GitHub],
    ));
    for change in overrides {
        if let Some(task) = tasks.iter_mut().find(|task| task.id == change.id) {
            task.status = change.status;
            task.end = change.end;
        }
    }
    let window = now - SPAN;
    tasks.retain(|task| task.end.unwrap_or(now) > window);
    tasks
}

impl LanesDemo {
    pub(super) fn new() -> Self {
        let now = wall_ms();
        Self {
            origin: now,
            real_origin: now,
            auto: true,
            open: None,
            details: None,
            focus: RefCell::default(),
            overrides: Vec::new(),
        }
    }

    fn virtual_now(&self) -> f64 {
        self.origin + (wall_ms() - self.real_origin) * SPEED
    }

    pub(super) fn tick(&mut self) {
        let minutes = (self.virtual_now() - self.origin) / MINUTE;
        if self.auto && minutes >= 17. {
            let wall = wall_ms();
            self.origin = wall;
            self.real_origin = wall;
            self.overrides.clear();
            self.open = None;
        }
    }

    fn interact(&mut self) {
        self.auto = false;
    }

    fn toggle(&mut self, id: &'static str) {
        self.interact();
        self.open = if self.open == Some(id) {
            None
        } else {
            Some(id)
        };
    }

    fn decide(&mut self, id: &'static str, approved: bool, now: f64) {
        self.interact();
        self.open = None;
        self.overrides.retain(|change| change.id != id);
        self.overrides.push(Override {
            id,
            status: if approved {
                Status::Running
            } else {
                Status::Failed
            },
            end: if approved { None } else { Some(now) },
        });
    }
}

pub(super) fn lanes_view(
    gallery: &Gallery,
    on_open: Option<OpenTask>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let look = gallery.look;
    let paint = paint_of(look);
    let frame = frame_of(look);
    let now = gallery.lanes.virtual_now();
    let tasks = tasks_at(
        gallery.lanes.origin,
        now,
        gallery.lanes.auto,
        &gallery.lanes.overrides,
    );
    let people = agents();
    let running = tasks
        .iter()
        .filter(|task| task.status == Status::Running)
        .count();
    let needs = tasks
        .iter()
        .filter(|task| task.status == Status::Waiting)
        .count();
    let open = gallery.lanes.open;
    let track_w = frame.track_w();
    let rows = people.len() as f32;
    let track_h = rows * ROW;

    let curves: Vec<(f32, f32, f32, f32, bool)> = tasks
        .iter()
        .filter_map(|task| {
            let next = task
                .handoff
                .and_then(|id| tasks.iter().find(|other| other.id == id))?;
            let from = people.iter().position(|agent| agent.id == task.agent)?;
            let to = people.iter().position(|agent| agent.id == next.agent)?;
            let x0 = x_px(task.end.unwrap_or(now), now, track_w);
            let x1 = x_px(next.start, now, track_w);
            Some((
                x0,
                from as f32 * ROW + ROW / 2.,
                x1,
                to as f32 * ROW + ROW / 2.,
                next.status == Status::Running,
            ))
        })
        .collect();
    let ticks = tick_agos(SPAN);
    let line = paint.line;
    let rail = paint.rail;
    let edge = paint.run_edge;
    let drawn = curves.clone();
    let tick_marks = ticks.clone();

    let mut card = div()
        .w(px(frame.card_w()))
        .rounded(px(frame.card_radius))
        .bg(paint.card)
        .shadow(draw::raised(look))
        .text_size(px(frame.font))
        .line_height(px(20.))
        .font_weight(FontWeight::NORMAL)
        .text_color(paint.text)
        .when(frame.inset == 0., |card| {
            card.child(draw::header(look, &frame, &paint, running, needs))
        })
        .child(
            div()
                .flex()
                .pt(px(frame.pad_t))
                .pr(px(frame.pad_r))
                .pb(px(frame.pad_b))
                .child(draw::agent_column(look, &frame, &paint, people, &tasks))
                .child(
                    div()
                        .flex_shrink_0()
                        .relative()
                        .w(px(track_w))
                        .h(px(track_h))
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, cx| {
                                    draw::paint_track(
                                        bounds,
                                        track_h,
                                        track_w,
                                        &drawn,
                                        &tick_marks,
                                        now,
                                        draw::flow_phase(cx.reduce_motion()),
                                        line,
                                        rail,
                                        edge,
                                        window,
                                    );
                                },
                            )
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(track_w))
                            .h(px(track_h)),
                        )
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .w(px(track_w))
                                .h(px(track_h))
                                .overflow_hidden()
                                .children(tasks.iter().map(|task| {
                                    block(
                                        task,
                                        people,
                                        now,
                                        track_w,
                                        look,
                                        &frame,
                                        &paint,
                                        gallery.lanes.task_focus(task.id, cx),
                                        cx,
                                    )
                                }))
                                .child(draw::veil(paint.card, paint.line)),
                        )
                        .children(draw::tick_labels(&ticks, now, track_w, paint.faint))
                        .child(draw::now_badge(&paint))
                        .children(
                            open.and_then(|id| tasks.iter().find(|task| task.id == id))
                                .map(|task| {
                                    draw::popover(
                                        task, people, now, track_w, track_h, &paint, &frame, look,
                                        on_open, cx,
                                    )
                                }),
                        ),
                ),
        );

    if frame.inset > 0. {
        card = div()
            .flex()
            .flex_col()
            .p(px(frame.inset))
            .rounded(px(frame.tray_radius))
            .bg(paint.tray)
            .w(px(frame.outer))
            .text_size(px(frame.font))
            .line_height(px(20.))
            .font_weight(FontWeight::NORMAL)
            .text_color(paint.text)
            .child(draw::header(look, &frame, &paint, running, needs))
            .child(card);
    }

    div()
        .id("agent-lanes")
        .on_click(cx.listener(|this, _, _, cx| {
            this.lanes.interact();
            this.lanes.open = None;
            cx.notify();
        }))
        .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
            if ev.keystroke.key == "escape" && this.lanes.dismiss(window, cx) {
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .child(card)
        .children(
            gallery
                .lanes
                .details
                .and_then(|id| tasks.iter().find(|task| task.id == id))
                .map(|task| actions::details(task, &paint, cx)),
        )
        .into_any_element()
}


fn block(
    task: &Task,
    people: &[Agent],
    now: f64,
    track_w: f32,
    look: Look,
    frame: &Frame,
    paint: &Paint,
    focus: FocusHandle,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let Some(row) = people.iter().position(|agent| agent.id == task.agent) else {
        return div().into_any_element();
    };
    let end = task.end.unwrap_or(now);
    let raw = x_px(task.start, now, track_w);
    let mut left = raw;
    let mut width = ((end - task.start) / SPAN * f64::from(track_w)) as f32;
    if left < 0. {
        width += left;
        left = 0.;
    }
    if width <= 0. || left >= track_w {
        return div().into_any_element();
    }
    if !matches!(task.status, Status::Running | Status::Waiting) {
        width = width.max(6.);
    }
    let pad_l = if raw < 0. && task.end.is_none() {
        40.
    } else {
        frame.block_pad
    };
    let pad_r = frame.block_pad;
    let (bg, fg) = match task.status {
        Status::Running => (paint.run_bg, paint.run_fg),
        Status::Waiting => (paint.warn_bg, paint.warn_fg),
        Status::Failed => (paint.danger_bg, paint.danger_fg),
        Status::Done => (paint.done, paint.text),
    };
    let id = task.id;
    let fill = paint.fill;
    let running = task.status == Status::Running;
    div()
        .absolute()
        .left(px(left))
        .top(px(row as f32 * ROW + 10.))
        .w(px(width.max(0.)))
        .h(px(28.))
        .child(
            div()
                .id(format!("lane-task-{id}"))
                .track_focus(&focus)
                .tab_index(0)
                .relative()
                .size_full()
                .overflow_hidden()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    focus.focus(window, cx);
                    this.lanes.toggle(id);
                    cx.notify();
                }))
                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        cx.stop_propagation();
                        this.lanes.toggle(id);
                        cx.notify();
                    }
                }))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(frame.block_radius))
                        .bg(bg)
                        .pl(px(pad_l))
                        .pr(px(pad_r))
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .when(task.status == Status::Done, move |el| {
                            el.hover(move |el| el.bg(fill))
                        })
                        .child(draw::tool_row(task.tools, paint.strong, id))
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .whitespace_nowrap()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(fg)
                                .child(task.title),
                        )
                        .when(running, |el| el.child(draw::shimmer(width, id)))
                        .when(running, |el| {
                            el.child(
                                div()
                                    .absolute()
                                    .right_0()
                                    .top_0()
                                    .bottom_0()
                                    .w(px(2.))
                                    .bg(paint.run_edge),
                            )
                        }),
                )
                .when(task.status == Status::Waiting, |el| {
                    el.child(draw::flag(look, paint, id))
                }),
        )
        .into_any_element()
}
