//! Lanes, the inbox, and the review curve beside the mission clock.
//!
//! Pulse is 1600ms ease-in-out. The running shimmer crosses in 2200ms.
//! A block pop fades and rises 3px over 180ms. Filter changes slide rows
//! over 420ms with cubic-bezier(0.32, 0.72, 0.24, 1).

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes_mark::{logo, Brand};
use super::mission_timeline::*;
use super::mission_timeline_motion::row_slide;
use super::mission_timeline_motion::*;

fn hour_marks(since: f64, until: f64) -> Vec<f32> {
    let span = (until - since).max(1.);
    let hour = 3_600_000.;
    let mut t = (since / hour).floor() * hour + hour;
    let mut marks = Vec::new();
    while t < until && marks.len() < 4 {
        marks.push(((t - since) / span) as f32);
        t += hour;
    }
    marks
}

fn place(start: f64, end: f64, now: f64, track: f32) -> (f32, f32) {
    let width = f64::from(track);
    let left = (start - now) / LANE_SPAN * width + width;
    let size = (end - start) / LANE_SPAN * width;
    (left as f32, size as f32)
}

fn nearest<'a>(plots: &'a [Plot], t: f32) -> Option<&'a Plot> {
    let mut best = None;
    let mut dist = 0.025_f32;
    for plot in plots {
        let gap = (plot.t - t).abs();
        if gap < dist {
            dist = gap;
            best = Some(plot);
        }
    }
    best
}

pub(crate) fn recap_chart(
    state: &MissionTimelineState,
    sk: &Skin,
    pts: Vec<(f32, f32)>,
    plots: Vec<Plot>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let width = if sk.clean { ROOT - 32. } else { ROOT - 40. };
    let hours = hour_marks(state.wall + state.elapsed - WINDOW, state.wall + state.elapsed);
    let hit = state.scrub.and_then(|t| nearest(&plots, t));
    *state.focus.borrow_mut() = hit.map(|plot| plot.id.clone());
    let cursor_t = state.scrub.map(|t| hit.map(|plot| plot.t).unwrap_or(t));
    let area = sk.area;
    let stroke = sk.stroke;
    let grid = sk.grid;
    let chart_box = state.chart_box.clone();
    let grow = if sk.clean { 1.6 } else { 1.5 };
    let mut dots = Vec::new();
    for plot in &plots {
        let hot = hit.is_some_and(|item| item.id == plot.id);
        let base = if sk.clean { 5. } else { 6. };
        let size = if hot { base * grow } else { base };
        let color = match plot.kind {
            Kind::Done => sk.dot,
            Kind::Needs => sk.dot_needs,
            Kind::Failed => sk.dot_failed,
        };
        let ring = if sk.clean { 1.5 } else { 2. };
        dots.push(
            div()
                .absolute()
                .left(px(plot.t * width - size / 2.))
                .top(px(plot.y * CHART_H - size / 2.))
                .size(px(size))
                .rounded_full()
                .bg(color)
                .shadow(vec![
                    BoxShadow::new(px(0.), px(0.), sk.card).spread_radius(px(ring)),
                ])
                .into_any_element(),
        );
    }
    let cursor = cursor_t.map(|t| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(t * width))
            .w(px(1.))
            .bg(sk.cursor)
            .into_any_element()
    });
    let tip = hit.map(|plot| {
        let x = plot.t * width;
        let y = plot.y * CHART_H;
        let tip_w = (plot.label.len() as f32 * 6.4).clamp(80., 280.);
        let left = if plot.t < 0.15 {
            x - 12.
        } else if plot.t > 0.85 {
            x - tip_w + 12.
        } else {
            x - tip_w / 2.
        };
        let left = left.clamp(0., (width - tip_w).max(0.));
        let tip_h = if sk.clean { 22. } else { 24. };
        let top = (y - 12. - tip_h).max(0.);
        let label = plot.label.clone();
        clip(label, tip_h, if sk.clean { 11.5 } else { 12. }, FontWeight::NORMAL, sk.tip_text)
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(tip_w))
            .px(px(if sk.clean { 8. } else { 9. }))
            .rounded(px(if sk.clean { 6. } else { 8. }))
            .bg(if sk.clean { hue(0x18181bff) } else { hue(0x171717ff) })
            .with_animation(
                "mt-chart-tip",
                Animation::new(Duration::from_millis(140)),
                |el, t| el.opacity(css_ease(t).max(0.001)),
            )
            .into_any_element()
    });
    div()
        .relative()
        .mt(px(14.))
        .w(px(width))
        .h(px(CHART_H))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    *chart_box.borrow_mut() = (bounds.origin.x.as_f32(), bounds.size.width.as_f32());
                    paint_chart(bounds, &pts, &hours, area, stroke, grid, window);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .w(px(width))
            .h(px(CHART_H)),
        )
        .children(cursor)
        .children(dots)
        .child(
            div()
                .id("mt-chart")
                .absolute()
                .inset_0()
                .bg(hue(0x00000000))
                .cursor(CursorStyle::Crosshair)
                .on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
                    let (origin, span) = *g.mission_timeline.chart_box.borrow();
                    if span < 1. {
                        return;
                    }
                    let t = ((ev.position.x.as_f32() - origin) / span).clamp(0., 1.);
                    g.mission_timeline.scrub = Some(t);
                    cx.notify();
                }))
                .on_hover(cx.listener(|g, on: &bool, _, cx| {
                    if !*on {
                        g.mission_timeline.scrub = None;
                        *g.mission_timeline.focus.borrow_mut() = None;
                        cx.notify();
                    }
                })),
        )
        .children(tip)
        .into_any_element()
}

pub(crate) fn lanes(
    state: &MissionTimelineState,
    people: &[&Agent],
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let card_w = if sk.clean { MAIN } else { MAIN - 8. };
    let track = card_w - NAMES - 16.;
    let now = state.elapsed;
    let hot = hot_agent(state);
    let mut running = 0;
    let mut waiting = 0;
    for agent in people {
        for block in &agent.tasks {
            if block.status == Status::Running {
                running += 1;
            }
            if block.status == Status::Waiting {
                waiting += 1;
            }
        }
    }
    let mut names = Vec::new();
    let mut blocks = Vec::new();
    let mut opened = None;
    for (row, agent) in people.iter().enumerate() {
        names.push(agent_row(agent, row, hot, sk, state));
        for block in &agent.tasks {
            let end = block.end.unwrap_or(now);
            if end <= now - LANE_SPAN {
                continue;
            }
            let (left, mut width) = place(block.start, end, now, track);
            if width <= 0. || left >= track || left + width <= 0. {
                continue;
            }
            if !matches!(block.status, Status::Running | Status::Waiting) {
                width = width.max(6.);
            }
            if state.open_task.as_deref() == Some(block.id.as_str()) {
                opened = Some(OpenBlock {
                    row,
                    rows: people.len(),
                    agent: agent.id,
                    name: agent.name,
                    title: block.title,
                    ask: agent.ask,
                    status: block.status,
                    start: block.start,
                    end: block.end,
                    left,
                    width,
                });
            }
            blocks.push(task_block(block, agent.id, row, left, width, hot, sk, state, cx));
        }
    }
    let ticks = lane_ticks(track);
    let tick_x: Vec<f32> = ticks.iter().map(|(x, _)| *x).collect();
    let line = sk.line;
    let rows = people.len();
    let track_h = rows as f32 * ROW;
    let card = div().w(px(card_w)).rounded(px(if sk.clean { 10. } else { 16. })).bg(sk.card)
        .shadow(page_shadow(sk.clean)).child(lane_header(sk, running, waiting)).child(
            div().flex().pt(px(26.)).pr(px(16.)).pb(px(12.)).child(
                    div().relative().w(px(NAMES)).h(px(track_h)).flex_shrink_0().children(names),
                ).child(
                    div().relative().w(px(track)).h(px(track_h)).child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    paint_track(bounds, rows, &tick_x, line, window);
                                },
                            ).absolute().top_0().left_0().w(px(track)).h(px(track_h)),
                        ).children(tick_labels(&ticks, sk)).child(now_badge(sk)).child(
                            div().absolute().inset_0().overflow_hidden().children(blocks),
                        ).child(fade_veil(track, track_h, sk.card)).children(
                            opened.map(|open| open_pop(&open, track, now, sk, cx)),
                        )
                ),
        );
    if sk.clean {
        card.into_any_element()
    } else {
        div().w(px(MAIN)).p(px(4.)).rounded(px(20.)).bg(sk.tray).child(card).into_any_element()
    }
}

fn lane_header(sk: &Skin, running: usize, waiting: usize) -> AnyElement {
    let mut summary = div().flex_1().flex().items_center().gap(px(12.))
        .child(summary_bit(sk.run_fg, sk.muted, format!("{running} running"), false));
    if waiting > 0 {
        let word = if waiting == 1 { "needs" } else { "need" };
        summary = summary.child(summary_bit(
            sk.warn_fg,
            sk.warn_fg,
            format!("{waiting} {word} you"),
            true,
        ));
    }
    let h = if sk.clean { 20. } else { 22. };
    let mut window = line(
        format!("Last {}", format_ms(LANE_SPAN)),
        h,
        12.,
        FontWeight::MEDIUM,
        sk.text,
    ).px(px(if sk.clean { 8. } else { 10. })).justify_center()
    .rounded(px(if sk.clean { 6. } else { 999. })).bg(if sk.clean { sk.fill } else { sk.card });
    if !sk.clean {
        window = window.shadow(card_shadow(false));
    }
    div().flex().items_center().gap(px(10.)).pt(px(if sk.clean { 14. } else { 10. }))
        .pb(px(if sk.clean { 14. } else { 12. })).pl(px(if sk.clean { 16. } else { 14. }))
        .pr(px(if sk.clean { 16. } else { 10. }))
        .when(sk.clean, |el| el.border_b(px(0.5)).border_color(sk.line)).child(spark_box(sk.spark, 16., 16.))
        .child(line(
            "Agents",
            20.,
            if sk.clean { 13. } else { 14. },
            emphasis(sk.clean),
            sk.strong,
        )).child(summary).child(window).into_any_element()
}

fn summary_bit(dot: Hsla, text: Hsla, label: String, pulse: bool) -> AnyElement {
    let mark = div().size(px(6.)).rounded_full().flex_shrink_0().bg(dot);
    let mark = if pulse {
        mark.with_animation(
            "mt-needs-dot",
            Animation::new(Duration::from_millis(1600)).repeat(),
            |el, t| el.opacity(pulse_opacity(t)),
        )
        .into_any_element()
    } else {
        mark.into_any_element()
    };
    div()
        .h(px(16.))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(mark)
        .child(line(label, 16., 12., FontWeight::NORMAL, text))
        .into_any_element()
}

fn spark_box(color: Hsla, w: f32, h: f32) -> AnyElement {
    div()
        .w(px(w))
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(
            svg()
                .data(SPARK.as_bytes())
                .size(px(14.))
                .flex_shrink_0()
                .text_color(color),
        )
        .into_any_element()
}

fn agent_row(
    agent: &Agent,
    row: usize,
    hot: Option<&str>,
    sk: &Skin,
    state: &MissionTimelineState,
) -> AnyElement {
    let active = agent
        .tasks
        .iter()
        .find(|block| matches!(block.status, Status::Running | Status::Waiting));
    let waiting = active.is_some_and(|block| block.status == Status::Waiting);
    let show = !active.is_some_and(|block| block.status == Status::Running);
    let avatar = if sk.clean { 24. } else { 26. };
    let faded = hot.is_some_and(|id| id != agent.id);
    let brand = match agent.mark {
        Mark::Claude => Brand::Claude,
        Mark::OpenAi => Brand::OpenAi,
        Mark::Gemini => Brand::Gemini,
    };
    let row_el = div()
        .absolute()
        .left_0()
        .right_0()
        .h(px(ROW))
        .pl(px(16.))
        .pr(px(12.))
        .flex()
        .items_center()
        .gap(px(10.))
        .opacity(if faded { 0.4 } else { 1. })
        .child(
            div()
                .size(px(avatar))
                .flex_shrink_0()
                .rounded(px(if sk.clean { 6. } else { avatar / 2. }))
                .bg(sk.card)
                .shadow(card_shadow(sk.clean))
                .flex()
                .items_center()
                .justify_center()
                .child(logo(brand, sk.ink)),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .min_w(px(0.))
                        .child(clip(
                            agent.name,
                            if sk.clean { 20. } else { 18. },
                            13.,
                            FontWeight::MEDIUM,
                            sk.ink,
                        ))
                        .when(show, |el| {
                            el.child(
                                line(
                                    if waiting { "Needs you" } else { "Idle" },
                                    16.,
                                    11.,
                                    FontWeight::MEDIUM,
                                    if waiting { sk.warn_fg } else { sk.text },
                                )
                                .ml(px(6.))
                                .px(px(5.))
                                .flex_shrink_0()
                                .justify_center()
                                .rounded(px(4.))
                                .bg(if waiting { sk.warn_bg } else { sk.fill }),
                            )
                        }),
                )
                .child(clip(agent.model, 16., 12., FontWeight::NORMAL, sk.muted)),
        );
    row_slide!(row_el, agent.id, agent.id, row, 0., state)
}

fn task_block(
    block: &Block,
    agent: &'static str,
    row: usize,
    left: f32,
    width: f32,
    hot: Option<&str>,
    sk: &Skin,
    state: &MissionTimelineState,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (bg, fg) = match block.status {
        Status::Running => (sk.run_bg, sk.run_fg),
        Status::Waiting => (sk.warn_bg, sk.warn_fg),
        Status::Failed => (sk.danger_bg, sk.danger_fg),
        Status::Done => (sk.done, sk.text),
    };
    let inset = if sk.clean { 8. } else { 10. };
    let pad_l = if left < 0. && block.end.is_none() {
        -left + 40.
    } else {
        inset
    };
    let waiting = block.status == Status::Waiting;
    let running = block.status == Status::Running;
    let done = block.status == Status::Done;
    let id = block.id.clone();
    let click_id = id.clone();
    let tools = block.tools;
    let title = block.title;
    let faded = hot.is_some_and(|hot_id| hot_id != agent);
    let open = state.open_task.as_deref() == Some(id.as_str());
    let fill = sk.fill;
    let edge = sk.run_edge;
    let el = div()
        .id(format!("mt-block-{id}"))
        .absolute()
        .left(px(left))
        .w(px(width))
        .h(px(28.))
        .opacity(if faded { 0.4 } else { 1. })
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.mission_timeline.auto = false;
            g.mission_timeline.open_task =
                if g.mission_timeline.open_task.as_deref() == Some(click_id.as_str()) {
                    None
                } else {
                    Some(click_id.clone())
                };
            cx.notify();
        }))
        .child(
            div()
                .relative()
                .size_full()
                .rounded(px(if sk.clean { 6. } else { 8. }))
                .bg(bg)
                .overflow_hidden()
                .flex()
                .items_center()
                .pl(px(pad_l))
                .pr(px(inset))
                .when(open, |el| el.opacity(0.97))
                .when(!tools.is_empty(), |el| el.child(tool_row(&id, tools)))
                .child(
                    line(title, 28., 12., FontWeight::MEDIUM, fg)
                        .min_w(px(0.))
                        .flex_1()
                        .overflow_hidden()
                        .whitespace_nowrap(),
                )
                .when(running, |el| el.child(shimmer(width, &id)))
                .when(running, |el| {
                    el.child(div().absolute().right_0().top_0().bottom_0().w(px(2.)).bg(edge))
                })
                .when(done, move |el| el.hover(move |el| el.bg(fill))),
        )
        .when(waiting, |el| el.child(needs_flag(&id, sk)));
    row_slide!(el, &id, agent, row, 10., state)
}

struct OpenBlock {
    row: usize,
    rows: usize,
    agent: &'static str,
    name: &'static str,
    title: &'static str,
    ask: Option<&'static str>,
    status: Status,
    start: f64,
    end: Option<f64>,
    left: f32,
    width: f32,
}

fn open_pop(
    open: &OpenBlock,
    track: f32,
    now: f64,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let up = open.row * 2 >= open.rows;
    let top = if up {
        (open.row as f32 * ROW + 6. - if open.status == Status::Waiting { 108. } else { 58. }).max(4.)
    } else {
        (open.row as f32 + 1.) * ROW - 6.
    };
    if open.status == Status::Waiting {
        let pop_w = if sk.clean { 280. } else { 290. };
        let end_x = open.left + open.width;
        let left = (end_x - pop_w).clamp(0., (track - pop_w).max(0.));
        let agent = open.agent;
        div().id(format!("mt-ask-{agent}")).absolute().left(px(left)).top(px(top)).w(px(pop_w))
            .on_click(cx.listener(|g, _, _, cx| {
                cx.stop_propagation();
                g.mission_timeline.auto = false;
                cx.notify();
            })).p(px(if sk.clean { 12. } else { 14. }))
            .rounded(px(if sk.clean { 10. } else { 14. })).bg(sk.card).shadow(pop_shadow(sk.clean))
            .child(line(
                open.title,
                20.,
                if sk.clean { 13. } else { 14. },
                FontWeight::MEDIUM,
                sk.strong,
            ))
            .children(open.ask.map(|ask| {
                div().mt(px(2.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.text)
                    .whitespace_normal().child(ask).into_any_element()
            })).child(
                div().mt(px(8.)).flex().justify_end().gap(px(6.)).child(action(
                        format!("mt-lane-reject-{agent}"),
                        "Reject",
                        false,
                        if sk.clean { 28. } else { 30. },
                        sk,
                        agent,
                        Status::Failed,
                        cx,
                    )).child(action(
                        format!("mt-lane-approve-{agent}"),
                        "Approve",
                        true,
                        if sk.clean { 28. } else { 30. },
                        sk,
                        agent,
                        Status::Running,
                        cx,
                    )),
            )
            .with_animation(
                format!("mt-ask-in-{}", open.agent),
                Animation::new(Duration::from_millis(180)),
                move |el, t| {
                    let e = css_ease(t).clamp(0., 1.);
                    el.top(px(top + 3. * (1. - e))).opacity(e.max(0.001))
                },
            )
            .into_any_element()
    } else {
        let pop_w = if sk.clean { 220. } else { 230. };
        let left = (open.left + open.width / 2. - pop_w / 2.).clamp(0., (track - pop_w).max(0.));
        let span = format_ms((open.end.unwrap_or(now) - open.start).max(0.));
        div().id(format!("mt-tip-{}", open.agent)).absolute().left(px(left)).top(px(top))
            .w(px(pop_w)).px(px(if sk.clean { 10. } else { 12. })).py(px(if sk.clean { 8. } else { 10. }))
            .rounded(px(if sk.clean { 8. } else { 12. })).bg(sk.tip)
            .on_click(cx.listener(|g, _, _, cx| {
                cx.stop_propagation();
                g.mission_timeline.auto = false;
                cx.notify();
            }))            .child(clip(
                format!("{} · {} · {span}", open.name, open.status.label()),
                if sk.clean { 16. } else { 17. },
                if sk.clean { 11. } else { 11.5 },
                FontWeight::NORMAL,
                hue(0xffffffff).opacity(0.55),
            )).child(
                div().mt(px(4.)).text_size(px(if sk.clean { 12. } else { 12.5 }))
                    .line_height(px(if sk.clean { 16. } else { 17. })).text_color(hue(0xffffffff))
                    .whitespace_normal().child(open.title),
            )
            .with_animation(
                format!("mt-tip-in-{}", open.agent),
                Animation::new(Duration::from_millis(180)),
                move |el, t| {
                    let e = css_ease(t).clamp(0., 1.);
                    el.top(px(top + 3. * (1. - e))).opacity(e.max(0.001))
                },
            )
            .into_any_element()
    }
}

fn lane_ticks(track: f32) -> Vec<(f32, String)> {
    let step = 5. * C;
    let mut ago = LANE_SPAN - step;
    let mut ticks = Vec::new();
    while ago > 0. {
        let x = ((LANE_SPAN - ago) / LANE_SPAN) as f32 * track;
        ticks.push((x, format!("−{}", format_ms(ago))));
        ago -= step;
    }
    ticks
}

fn tick_labels(ticks: &[(f32, String)], sk: &Skin) -> Vec<AnyElement> {
    ticks
        .iter().map(|(x, label)| {
            line(label.clone(), 14., 11., FontWeight::NORMAL, sk.faint).absolute().left(px(x - 18.))
                .top(px(-20.)).w(px(36.)).justify_center().into_any_element()
        }).collect()
}

fn now_badge(sk: &Skin) -> AnyElement {
    line("now", 14., 10., FontWeight::MEDIUM, sk.run_fg).absolute().right(px(0.)).top(px(-20.))
        .px(px(5.)).justify_center().rounded(px(4.)).bg(sk.run_bg).into_any_element()
}

pub(crate) fn inbox(
    state: &MissionTimelineState,
    min_h: f32,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let cards = inbox_agents(state);
    let hot = hot_agent(state).filter(|id| cards.iter().any(|agent| agent.id == *id));
    let mut items = Vec::new();
    if cards.is_empty() {
        let mut empty = div().pt(px(18.)).pb(px(20.)).flex().justify_center()
            .text_size(px(if sk.clean { 12.5 } else { 13. }))
            .text_color(if sk.clean { hue(0xb4b4bbff) } else { sk.muted })
            .child("Nothing here");
        if !sk.clean {
            empty = empty.rounded(px(16.)).shadow(vec![
                BoxShadow::new(px(0.), px(0.), hue(0xe6e6e6ff)).spread_radius(px(1.)).inset(),
            ]);
        }
        items.push(empty.into_any_element());
    }
    for agent in &cards {
        items.push(inbox_card(state, agent, hot, sk, cx));
    }
    let head_h = if sk.clean { 34. } else { 32. };
    let spark_c = if sk.clean { hue(0x4fb0feb3) } else { sk.amber };
    let spark = spark_box(spark_c, 14., 14.);
    let mut head = div().h(px(head_h)).flex().items_center();
    head = if sk.clean {
        head.pl(px(10.)).pr(px(8.)).child(div().w(px(20.)).flex().items_center().child(spark))
    } else {
        head.px(px(10.)).gap(px(8.)).child(spark)
    };
    div().w(px(SIDE)).min_h(px(min_h)).p(px(4.)).rounded(px(if sk.clean { 14. } else { 20. }))
        .bg(sk.tray).child(
            head.child(
                    div().h(px(head_h)).flex().items_center().line_height(px(head_h))
                        .text_size(px(if sk.clean { 11. } else { 13. }))
                        .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
                        .text_color(if sk.clean { hue(0x8e8e96ff) } else { sk.ink })
                        .when(sk.clean, |el| el.flex_1().justify_center())
                        .child(if sk.clean { "NEEDS YOU" } else { "Needs you" }),
                ).child(count_pill(cards.len(), sk)),
        ).child(
            div().flex().flex_col().gap(px(if sk.clean { 6. } else { 4. })).children(items),
        ).into_any_element()
}

fn count_pill(n: usize, sk: &Skin) -> AnyElement {
    let h = if sk.clean { 18. } else { 20. };
    let mut pill = div().h(px(h)).min_w(px(20.)).px(px(if sk.clean { 5. } else { 6. })).flex()
        .items_center().justify_center().line_height(px(h))
        .rounded(px(if sk.clean { 6. } else { 999. }))
        .bg(if sk.clean { hue(0xa651f00f) } else { sk.card })
        .text_size(px(if sk.clean { 11. } else { 11.5 }))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if sk.clean { hue(0x55555cff) } else { sk.text }).child(n.to_string());
    if !sk.clean {
        pill = pill.shadow(vec![
            BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(1.)),
        ]);
    }
    pill.into_any_element()
}

fn inbox_card(
    state: &MissionTimelineState,
    agent: &Agent,
    hot: Option<&str>,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let open = state.open_card == Some(agent.id);
    let waiting = agent.status == Status::Waiting;
    let spark = if waiting { sk.amber } else { sk.red };
    let foot = if waiting {
        format!(
            "Waiting for you · {}",
            elapsed_label(state.elapsed - agent.started)
        )
    } else {
        "Failed".to_string()
    };
    let who = if waiting {
        format!("Asked by {}", agent.name)
    } else {
        format!("Stopped in {}", agent.name)
    };
    let id = agent.id;
    let faded = hot.is_some_and(|hot_id| hot_id != agent.id);
    let desc = agent.ask.or(agent.error);
    let ink = if sk.clean { hue(0x1c1c1fff) } else { sk.strong };
    let body = if sk.clean { hue(0x55555cff) } else { sk.text };
    let muted = if sk.clean { hue(0x8e8e96ff) } else { sk.muted };
    let mut card = div().rounded(px(if sk.clean { 10. } else { 16. })).bg(sk.card)
        .shadow(inbox_shadow(sk.clean)).opacity(if faded { 0.4 } else { 1. }).child(
            div().id(format!("mt-card-{id}")).px(px(12.)).py(px(10.)).cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    g.mission_timeline.auto = false;
                    g.mission_timeline.open_card = if g.mission_timeline.open_card == Some(id) {
                        None
                    } else {
                        Some(id)
                    };
                    cx.notify();
                })).child(
                    div().flex().items_center().gap(px(10.)).child(spark_box(spark, 16., 20.)).child(
                            clip(agent.task, 18., 13., emphasis(sk.clean), ink).flex_1(),
                        ),
                ).children(desc.map(|copy| {
                    div().mt(px(4.)).pl(px(26.)).text_size(px(if sk.clean { 12. } else { 12.5 }))
                        .line_height(px(if sk.clean { 16. } else { 17. })).text_color(body)
                        .whitespace_normal().child(copy).into_any_element()
                })).child(status_foot(&foot, waiting, sk)),
        );
    if open {
        let h = 26.;
        let mut bar = div().mx(px(10.)).mb(px(10.)).pl(px(10.)).pr(px(6.)).py(px(6.)).flex()
            .items_center().gap(px(10.)).rounded(px(if sk.clean { 8. } else { 8. })).bg(sk.track)
            .child(clip(
                who,
                h,
                if sk.clean { 12. } else { 12.5 },
                if sk.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM },
                muted,
            ).flex_1());
        if waiting {
            bar = bar
                .child(action(
                    format!("mt-in-reject-{id}"),
                    "Reject",
                    false,
                    h,
                    sk,
                    id,
                    Status::Failed,
                    cx,
                )).child(action(
                    format!("mt-in-approve-{id}"),
                    "Approve",
                    true,
                    h,
                    sk,
                    id,
                    Status::Running,
                    cx,
                ));
        } else {
            bar = bar.child(action(
                format!("mt-in-retry-{id}"),
                "Retry",
                true,
                h,
                sk,
                id,
                Status::Running,
                cx,
            ));
        }
        card = card.child(
            div()
                .overflow_hidden()
                .with_animation(
                    format!("mt-fold-{id}"),
                    Animation::new(Duration::from_millis(460)),
                    |el, t| {
                        let e = glide(t);
                        let shown = ((t * 460. - 100.) / 320.).clamp(0., 1.);
                        el.h(px(48. * e)).opacity(glide(shown).max(0.001))
                    },
                )
                .child(bar),
        );
    }
    card.into_any_element()
}

fn status_foot(label: &str, waiting: bool, sk: &Skin) -> AnyElement {
    let icon = if waiting {
        if sk.clean { hue(0xe8b000ff) } else { sk.warn_fg }
    } else if sk.clean {
        sk.red
    } else {
        sk.danger_fg
    };
    let text = if sk.clean { hue(0x55555cff) } else { icon };
    let h = if sk.clean { 16. } else { 24. };
    let mark = if waiting {
        svg().data(TRI.as_bytes()).size(px(12.)).flex_shrink_0().text_color(icon).into_any_element()
    } else {
        div().size(px(12.)).rounded_full().flex_shrink_0().bg(icon).into_any_element()
    };
    let mut foot = div().mt(px(6.)).ml(px(26.)).h(px(h)).flex().items_center()
        .gap(px(if sk.clean { 8. } else { 6. })).child(mark).child(line(
            label,
            h,
            12.5,
            if sk.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM },
            text,
        ));
    if !sk.clean {
        foot = foot.pl(px(8.)).pr(px(10.)).rounded(px(999.))
            .bg(if waiting { sk.warn_bg } else { sk.danger_bg });
    }
    foot.into_any_element()
}

fn action(
    id: String,
    label: &'static str,
    primary: bool,
    h: f32,
    sk: &Skin,
    agent: &'static str,
    to: Status,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let lane = h > 26.;
    let pad = if lane && !sk.clean { 12. } else { 10. };
    let size = if lane { 13. } else { 12. };
    let radius = match (lane, sk.clean) {
        (true, true) => 6.,
        (true, false) => 9.,
        (false, true) => 8.,
        (false, false) => 10.,
    };
    let ink = if sk.clean && !lane { hue(0x1c1c1fff) } else { sk.strong };
    let solid = if sk.clean && !lane { hue(0x1c1c1fff) } else { sk.solid };
    let on_solid = if sk.clean && !lane { hue(0xffffffff) } else { sk.on_solid };
    let mut btn = div().id(id).h(px(h)).px(px(pad)).flex().items_center().justify_center()
        .line_height(px(h)).rounded(px(radius)).text_size(px(size))
        .font_weight(FontWeight::MEDIUM).cursor_pointer();
    btn = if primary {
        let hover = hue(0x33333aff);
        let btn = btn.bg(solid).text_color(on_solid);
        if lane || sk.clean {
            btn.hover(move |el| el.bg(hover))
        } else {
            btn.hover(|el| el.opacity(0.88))
        }
    } else {
        let wash = if lane {
            if sk.clean { hue(0x00000008) } else { hue(0xf6f6f6ff) }
        } else if sk.clean {
            hue(0xf4f4f5ff)
        } else {
            hue(0xf5f5f5ff)
        };
        let shadow = if !lane && sk.clean {
            vec![BoxShadow::new(px(0.), px(0.), hue(0xe9e9ecff)).spread_radius(px(1.)).inset()]
        } else {
            card_shadow(sk.clean)
        };
        btn.bg(sk.card).text_color(ink).shadow(shadow).hover(move |el| el.bg(wash))
    };
    btn.on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        g.mission_timeline.decide(agent, to);
        cx.notify();
    })).child(label).into_any_element()
}

pub(crate) fn recap_head(sk: &Skin, since: &str, done: usize, needs: usize, failed: usize) -> AnyElement {
    let weight = emphasis(sk.clean);
    let count_size = if sk.clean { 12. } else { 12.5 };
    let mut counts = Vec::new();
    for (kind, n, word) in [
        (Kind::Done, done, "done"),
        (Kind::Needs, needs, "need you"),
        (Kind::Failed, failed, "failed"),
    ] {
        counts.push(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(kind_glyph(kind, sk.muted, if sk.clean { 14. } else { 15. }))
                .child(line(n.to_string(), 16., count_size, weight, sk.ink))
                .child(line(word, 16., count_size, FontWeight::NORMAL, sk.muted))
                .into_any_element(),
        );
    }
    let pill_h = if sk.clean { 18. } else { 20. };
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.))
        .child(
            div()
                .child(line(
                    "Since you looked",
                    20.,
                    if sk.clean { 13. } else { 14. },
                    weight,
                    sk.strong,
                ))
                .child(
                    div()
                        .mt(px(2.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(count_size))
                        .text_color(sk.muted)
                        .child(line(format!("Since {since}"), 18., count_size, FontWeight::NORMAL, sk.muted))
                        .child(
                            line(
                                format_ms(WINDOW),
                                pill_h,
                                if sk.clean { 11.5 } else { 12. },
                                FontWeight::MEDIUM,
                                sk.text,
                            )
                            .px(px(if sk.clean { 6. } else { 7. }))
                            .justify_center()
                            .rounded(px(if sk.clean { 5. } else { 6. }))
                            .bg(sk.soft),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .gap(px(if sk.clean { 12. } else { 14. }))
                .pt(px(if sk.clean { 4. } else { 3. }))
                .children(counts),
        )
        .into_any_element()
}

fn kind_glyph(kind: Kind, color: Hsla, mark: f32) -> AnyElement {
    div()
        .size(px(mark))
        .flex()
        .items_center()
        .justify_center()
        .line_height(px(mark))
        .text_size(px(11.))
        .text_color(color)
        .child(match kind {
            Kind::Done => "✓",
            Kind::Needs => "◎",
            Kind::Failed => "△",
        })
        .into_any_element()
}
