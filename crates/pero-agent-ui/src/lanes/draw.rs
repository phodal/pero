//! Marks and motion for Agent Lanes.
//!
//! Pulse is 1600ms ease-in-out, holding opacity 0.55 at the midpoint.
//! The running shimmer is a half-width band crossing the block in 2200ms.
//! Live handoffs march a 3px dash forward by one period every 900ms.
//! The left fade is the clip mask: transparent at 0, opaque by 40px.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::actions::{self, OpenTask};
use super::{hue, wall_ms, x_px, Agent, Frame, Mark, Paint, Status, Task, Tool, ROW, SPAN};
use crate::gallery::Gallery;
use crate::look::Look;

const FADE: f32 = 40.;

pub(super) fn raised(look: Look) -> Vec<BoxShadow> {
    if look == Look::Clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn header(
    look: Look,
    frame: &Frame,
    paint: &Paint,
    running: usize,
    needs: usize,
) -> impl IntoElement {
    div()
        .w(px(frame.card_w()))
        .flex()
        .items_center()
        .gap(px(10.))
        .pt(px(frame.bar_top))
        .pb(px(frame.bar_bottom))
        .pl(px(frame.bar_x))
        .pr(px(frame.bar_right))
        .when(frame.bar_line, |el| el.border_b(px(0.5)).border_color(paint.line))
        .child(spark(paint.spark))
        .child(
            div()
                .font_weight(if look == Look::Clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(paint.strong)
                .child("Agents"),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .items_center()
                .gap(px(12.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(paint.muted)
                .child(summary_count(paint.run_fg, paint.muted, format!("{running} running"), false))
                .when(needs > 0, |el| {
                    let word = if needs == 1 { "needs" } else { "need" };
                    el.child(summary_count(
                        paint.warn_fg,
                        paint.warn_fg,
                        format!("{needs} {word} you"),
                        true,
                    ))
                }),
        )
        .child(window_badge(look, frame, paint))
}

fn summary_count(dot: Hsla, text: Hsla, label: String, pulse: bool) -> AnyElement {
    let mark = div().size(px(6.)).rounded(px(3.)).flex_shrink_0().bg(dot);
    let mark = if pulse {
        mark.with_animation(
            "lane-needs-dot",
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
        .text_color(text)
        .line_height(px(16.))
        .child(mark)
        .child(label)
        .into_any_element()
}

fn window_badge(look: Look, frame: &Frame, paint: &Paint) -> impl IntoElement {
    let h = if frame.window_pill { 22. } else { 20. };
    div()
        .h(px(h))
        .px(px(if frame.window_pill { 10. } else { 8. }))
        .rounded(px(if frame.window_pill { 999. } else { 6. }))
        .bg(if frame.window_pill { paint.card } else { paint.fill })
        .when(frame.window_pill, |el| el.shadow(raised(look)))
        .flex()
        .items_center()
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(paint.text)
        .child("Last 30m")
}

pub(super) fn agent_column(
    look: Look,
    frame: &Frame,
    paint: &Paint,
    people: &[Agent],
    tasks: &[Task],
) -> impl IntoElement {
    div()
        .flex_shrink_0()
        .w(px(frame.names))
        .children(people.iter().map(|agent| {
            let active = tasks.iter().find(|task| {
                task.agent == agent.id && matches!(task.status, Status::Running | Status::Waiting)
            });
            let waiting = active.is_some_and(|task| task.status == Status::Waiting);
            let show_state = !active.is_some_and(|task| task.status == Status::Running);
            div()
                .h(px(ROW))
                .px(px(12.))
                .pl(px(16.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(avatar(look, frame, paint, agent.mark))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .min_w_0()
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(paint.ink)
                                        .child(agent.name),
                                )
                                .when(show_state, |el| {
                                    el.child(state_chip(
                                        if waiting { "Needs you" } else { "Idle" },
                                        if waiting { paint.warn_bg } else { paint.fill },
                                        if waiting { paint.warn_fg } else { paint.text },
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(paint.muted)
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(agent.model),
                        ),
                )
        }))
}

fn state_chip(label: &'static str, bg: Hsla, fg: Hsla) -> impl IntoElement {
    div()
        .ml(px(6.))
        .h(px(16.))
        .px(px(5.))
        .rounded(px(4.))
        .bg(bg)
        .flex()
        .items_center()
        .text_size(px(11.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(label)
}

fn avatar(look: Look, frame: &Frame, paint: &Paint, mark: Mark) -> impl IntoElement {
    div()
        .size(px(frame.avatar))
        .rounded(px(frame.avatar_radius))
        .bg(paint.card)
        .shadow(raised(look))
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .child(logo(mark, 14., paint.strong))
}

pub(super) fn tool_row(tools: &[Tool], strong: Hsla, id: &str) -> AnyElement {
    let mut row = div().flex().flex_shrink_0().items_center().gap(px(4.)).mr(px(6.));
    for (index, tool) in tools.iter().take(3).enumerate() {
        row = row.child(
            div()
                .id(format!("lane-tool-{id}-{index}"))
                .size(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .child(tool_icon(*tool, 12., strong)),
        );
    }
    row.into_any_element()
}

pub(super) fn shimmer(width: f32, id: &str) -> AnyElement {
    let band = (width * 0.5).max(1.);
    let half = band * 0.5;
    let peak = hue(0xffffffff).opacity(0.55);
    let clear = peak.opacity(0.);
    div()
        .absolute()
        .top_0()
        .h_full()
        .w(px(band))
        .flex()
        .child(div().w(px(half)).h_full().bg(linear_gradient(
            90.,
            linear_color_stop(clear, 0.),
            linear_color_stop(peak, 1.),
        )))
        .child(div().w(px(half)).h_full().bg(linear_gradient(
            90.,
            linear_color_stop(peak, 0.),
            linear_color_stop(clear, 1.),
        )))
        .with_animation(
            format!("lane-shimmer-{id}"),
            Animation::new(Duration::from_millis(2200)).repeat(),
            move |el, t| el.left(px(-band + (width + band) * ease_io(t))),
        )
        .into_any_element()
}

pub(super) fn flag(look: Look, paint: &Paint, id: &str) -> AnyElement {
    div()
        .absolute()
        .right(px(4.))
        .top(px(5.))
        .h(px(18.))
        .px(px(6.))
        .rounded(px(4.))
        .bg(paint.card)
        .shadow(raised(look))
        .flex()
        .items_center()
        .gap(px(4.))
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(paint.warn_fg)
        .child(mask(&filled("0 0 12 12", ALERT), 12., paint.warn_fg))
        .child("Needs you")
        .with_animation(
            format!("lane-flag-{id}"),
            Animation::new(Duration::from_millis(1600)).repeat(),
            |el, t| el.opacity(pulse_opacity(t)),
        )
        .into_any_element()
}

/// Card wash over the left 40px, then the row rules. A canvas has no hitbox,
/// so the wash does not take clicks, and the rules stay crisp over the wash.
pub(super) fn veil(card: Hsla, line: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let width = bounds.size.width;
            let height = bounds.size.height;
            window.paint_quad(fill(
                Bounds {
                    origin,
                    size: size(px(FADE).min(width), height),
                },
                linear_gradient(
                    90.,
                    linear_color_stop(card, 0.),
                    linear_color_stop(card.opacity(0.), 1.),
                ),
            ));
            for row in 1..=4 {
                window.paint_quad(fill(
                    Bounds {
                        origin: point(origin.x, origin.y + px(row as f32 * ROW - 0.5)),
                        size: size(width, px(0.5)),
                    },
                    line,
                ));
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

pub(super) fn tick_labels(ticks: &[f64], now: f64, track_w: f32, color: Hsla) -> Vec<AnyElement> {
    ticks
        .iter()
        .map(|ago| {
            let x = x_px(now - ago, now, track_w);
            div()
                .absolute()
                .left(px(x - 20.))
                .top(px(-20.))
                .w(px(40.))
                .h(px(14.))
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(color)
                .font_features(FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
                .text_center()
                .child(format!("−{}", super::format_ms(*ago)))
                .into_any_element()
        })
        .collect()
}

pub(super) fn now_badge(paint: &Paint) -> impl IntoElement {
    div()
        .absolute()
        .top(px(-20.))
        .right_0()
        .h(px(14.))
        .px(px(5.))
        .rounded(px(4.))
        .bg(paint.run_bg)
        .flex()
        .items_center()
        .text_size(px(10.))
        .line_height(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(paint.run_fg)
        .child("now")
}

pub(super) fn paint_track(
    bounds: Bounds<Pixels>,
    height: f32,
    width: f32,
    curves: &[(f32, f32, f32, f32, bool)],
    ticks: &[f64],
    now: f64,
    phase: f32,
    line: Hsla,
    rail: Hsla,
    edge: Hsla,
    window: &mut Window,
) {
    let origin = bounds.origin;
    for ago in ticks {
        // border-left grows to the right of the tick; a stroke is centered on the path.
        let x = origin.x + px(x_px(now - ago, now, width) + 0.25);
        let mut path = PathBuilder::stroke(px(0.5)).dash_array(&[px(3.), px(3.)]);
        path.move_to(point(x, origin.y));
        path.line_to(point(x, origin.y + px(height)));
        if let Ok(path) = path.build() {
            window.paint_path(path, line);
        }
    }
    for (x0, y0, x1, y1, live) in curves {
        paint_curve(
            origin,
            *x0,
            *y0,
            *x1,
            *y1,
            width,
            if *live { phase } else { 0. },
            if *live { edge } else { rail },
            window,
        );
    }
}

fn paint_curve(
    origin: Point<Pixels>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    width: f32,
    phase: f32,
    color: Hsla,
    window: &mut Window,
) {
    let bend = (24. / 1000. * width).max((x1 - x0).abs() / 2.);
    const STEPS: usize = 180;
    let mut pts = [(0f32, 0f32); STEPS + 1];
    for step in 0..=STEPS {
        let t = step as f32 / STEPS as f32;
        pts[step] = (
            bezier(t, x0, x0 + bend, x1 - bend, x1),
            bezier(t, y0, y0, y1, y1),
        );
    }
    let mut dist = 0.;
    for step in 0..STEPS {
        let (ax, ay) = pts[step];
        let (bx, by) = pts[step + 1];
        let len = (bx - ax).hypot(by - ay);
        if len < 0.05 {
            continue;
        }
        if (dist + len * 0.5 - phase).rem_euclid(6.) < 3. {
            let mut path = PathBuilder::stroke(px(1.));
            path.move_to(point(origin.x + px(ax), origin.y + px(ay)));
            path.line_to(point(origin.x + px(bx), origin.y + px(by)));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        }
        dist += len;
    }
}

pub(super) fn popover(
    task: &Task,
    people: &[Agent],
    now: f64,
    track_w: f32,
    track_h: f32,
    paint: &Paint,
    frame: &Frame,
    look: Look,
    on_open: Option<OpenTask>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let Some(row) = people.iter().position(|agent| agent.id == task.agent) else {
        return div().into_any_element();
    };
    let end = task.end.unwrap_or(now);
    let up = row >= people.len() / 2;
    let body = if task.status == Status::Waiting {
        ask_card(task, paint, frame, look, now, cx)
    } else {
        tip_card(task, people, paint, frame, look, end, on_open, cx)
    };
    let (x, w) = if task.status == Status::Waiting {
        let right = x_px(end, now, track_w);
        ((right - frame.ask_w).max(8.), frame.ask_w)
    } else {
        let mid = x_px(task.start, now, track_w)
            + ((end - task.start) / SPAN * f64::from(track_w)) as f32 / 2.;
        let w = frame.tip_w;
        let center = mid.clamp(track_w * 0.14, track_w * 0.86);
        (center - w / 2., w)
    };
    let top = (row as f32 + 1.) * ROW - 6.;
    let bottom = track_h - (row as f32 * ROW + 6.);
    let id = task.id;
    div()
        .absolute()
        .left(px(x))
        .w(px(w))
        .child(body)
        .with_animation(
            format!("lane-pop-{id}"),
            Animation::new(Duration::from_millis(180)),
            move |el, t| {
                let eased = css_ease(t).clamp(0., 1.);
                let dy = 3. * (1. - eased);
                let el = el.opacity(eased.max(0.001));
                if up {
                    el.bottom(px(bottom - dy))
                } else {
                    el.top(px(top - dy))
                }
            },
        )
        .into_any_element()
}

fn ask_card(
    task: &Task,
    paint: &Paint,
    frame: &Frame,
    look: Look,
    now: f64,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = task.id;
    div()
        .id(format!("lane-ask-{id}"))
        .p(px(frame.ask_pad))
        .rounded(px(frame.ask_radius))
        .bg(paint.card)
        .shadow(pop_shadow(look))
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(paint.strong)
                .child(task.title),
        )
        .when_some(task.ask, |el, ask| {
            el.child(
                div()
                    .mt(px(2.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(paint.text)
                    .whitespace_normal()
                    .child(ask),
            )
        })
        .child(
            div()
                .mt(px(10.))
                .flex()
                .justify_end()
                .gap(px(6.))
                .child(decision_button(id, false, "Reject", paint, frame, look, now, cx))
                .child(decision_button(id, true, "Approve", paint, frame, look, now, cx)),
        )
        .into_any_element()
}

fn decision_button(
    id: &'static str,
    approve: bool,
    label: &'static str,
    paint: &Paint,
    frame: &Frame,
    look: Look,
    now: f64,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let wash = paint.wash;
    div()
        .id(format!("lane-decide-{label}-{id}"))
        .tab_index(0)
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                cx.stop_propagation();
                let now = this.lanes.virtual_now().max(now);
                this.lanes.decide(id, approve, now);
                cx.notify();
            }
        }))
        .h(px(frame.btn_h))
        .px(px(frame.btn_px))
        .rounded(px(frame.btn_radius))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(px(13.))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .bg(if approve { paint.solid } else { paint.card })
        .text_color(if approve { paint.on_solid } else { paint.strong })
        .when(!approve, |el| el.shadow(raised(look)))
        .hover(move |el| el.bg(if approve { hue(0x33333aff) } else { wash }))
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            let now = this.lanes.virtual_now().max(now);
            this.lanes.decide(id, approve, now);
            cx.notify();
        }))
        .child(label)
}

fn tip_card(
    task: &Task,
    people: &[Agent],
    paint: &Paint,
    frame: &Frame,
    look: Look,
    end: f64,
    on_open: Option<OpenTask>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let name = people
        .iter()
        .find(|agent| agent.id == task.agent)
        .map(|agent| agent.name)
        .unwrap_or("");
    let shadow_y = if look == Look::Clean { 8. } else { 10. };
    let shadow_blur = if look == Look::Clean { 24. } else { 28. };
    div()
        .id(format!("lane-tip-{}", task.id))
        .py(px(frame.tip_py))
        .px(px(frame.tip_px))
        .rounded(px(frame.tip_radius))
        .bg(paint.tip_bg)
        .line_height(px(frame.tip_line))
        .shadow(vec![
            BoxShadow::new(px(0.), px(shadow_y), hue(0x00000059))
                .blur_radius(px(shadow_blur))
                .spread_radius(px(-8.)),
        ])
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .child(
            div()
                .flex()
                .gap(px(4.))
                .whitespace_nowrap()
                .text_size(px(frame.tip_head))
                .text_color(paint.tip_head)
                .child(name)
                .child(format!(
                    "· {} · {}",
                    task.status.label(),
                    super::format_ms(end - task.start)
                )),
        )
        .child(if task.summary.is_empty() {
            div()
                .mt(px(4.))
                .text_size(px(frame.tip_font))
                .line_height(px(frame.tip_line))
                .text_color(hue(0xffffffff))
                .child(task.title)
                .into_any_element()
        } else {
            div()
                .mt(px(4.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .children(task.summary.iter().map(|line| {
                    div()
                        .flex()
                        .pl(px(1.))
                        .gap(px(6.))
                        .text_size(px(frame.tip_font))
                        .line_height(px(frame.tip_line))
                        .text_color(paint.tip_text)
                        .child(
                            div()
                                .mt(px(if look == Look::Clean { 7. } else { 8. }))
                                .size(px(3.))
                                .rounded(px(2.))
                                .bg(hue(0xffffff80)),
                        )
                        .child(div().flex_1().whitespace_normal().child(*line))
                }))
                .into_any_element()
        })
        .when_some(on_open, |el, open| {
            el.child(actions::open_button(task, open, frame.tip_font, cx))
        })
        .into_any_element()
}

fn logo(mark: Mark, _size: f32, ink: Hsla) -> AnyElement {
    let brand = match mark {
        Mark::Claude => crate::lanes_mark::Brand::Claude,
        Mark::OpenAi => crate::lanes_mark::Brand::OpenAi,
        Mark::Gemini => crate::lanes_mark::Brand::Gemini,
    };
    crate::lanes_mark::logo(brand, ink)
}

fn pop_shadow(look: Look) -> Vec<BoxShadow> {
    if look == Look::Clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(12.), hue(0x0000002e))
                .blur_radius(px(28.))
                .spread_radius(px(-10.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(16.), hue(0x00000038))
                .blur_radius(px(36.))
                .spread_radius(px(-12.)),
        ]
    }
}

fn tool_icon(tool: Tool, size: f32, strong: Hsla) -> AnyElement {
    match tool {
        Tool::Google => {
            let paths = [
                filled("0 0 24 24", GOOGLE_B),
                filled("0 0 24 24", GOOGLE_G),
                filled("0 0 24 24", GOOGLE_Y),
                filled("0 0 24 24", GOOGLE_R),
            ];
            let colors = [0x4285f4ff, 0x34a853ff, 0xfbbc05ff, 0xea4335ff];
            let layers: Vec<(&str, u32)> = paths
                .iter()
                .zip(colors)
                .map(|(path, color)| (path.as_str(), color))
                .collect();
            stack(size, &layers)
        }
        Tool::Notion => mask(&filled("0 0 24 24", NOTION), size, strong),
        Tool::Slack => slack(size),
        Tool::Figma => figma(size),
        Tool::Linear => mask(&filled("0 0 24 24", LINEAR), size, hue(0x5e6ad2ff)),
        Tool::GitHub => mask(&filled("0 0 24 24", GITHUB), size, strong),
        Tool::Hubspot => mask(&filled("0 0 24 24", HUBSPOT), size, hue(0xff7a59ff)),
        Tool::Stripe => stripe(size),
    }
}

fn spark(color: Hsla) -> AnyElement {
    div()
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(mask(&spark_svg(), 14., color))
        .into_any_element()
}

fn slack(size: f32) -> AnyElement {
    let groups = [
        (0., 0., 0x36c5f0ff, SLACK_0, SLACK_1),
        (26.28, 0., 0x2eb67dff, SLACK_2, SLACK_3),
        (0., 26.28, 0xe01e5aff, SLACK_4, SLACK_5),
        (26.28, 26.28, 0xecb22eff, SLACK_6, SLACK_7),
    ];
    let mut layers = Vec::with_capacity(4);
    for (x, y, color, a, b) in groups {
        let data = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 49.883 49.877"><g transform="translate({x} {y})"><path fill="#000" d="{a}"/><path fill="#000" d="{b}"/></g></svg>"##
        );
        layers.push((data, color));
    }
    let borrowed: Vec<(&str, u32)> = layers.iter().map(|(data, color)| (data.as_str(), *color)).collect();
    stack(size, &borrowed)
}

fn figma(size: f32) -> AnyElement {
    let height = size;
    let width = size * 38. / 57.;
    let paths = [FIGMA_0, FIGMA_1, FIGMA_2, FIGMA_3, FIGMA_4];
    let colors = [0x1abcfeff, 0x0acf83ff, 0xff7262ff, 0xf24e1eff, 0xa259ffff];
    let mut mark = div().relative().w(px(width)).h(px(height)).flex_shrink_0();
    for index in 0..5 {
        mark = mark.child(
            svg()
                .data(filled("0 0 38 57", paths[index]).as_bytes())
                .absolute()
                .top_0()
                .left_0()
                .w(px(width))
                .h(px(height))
                .text_color(hue(colors[index])),
        );
    }
    div()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(mark)
        .into_any_element()
}

fn stripe(size: f32) -> AnyElement {
    let plate = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="6" fill="#000"/></svg>"##;
    let mark = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#000" transform="translate(5 5) scale(0.5833)" d="{STRIPE}"/></svg>"##
    );
    stack(size, &[(plate, 0x635bffff), (mark.as_str(), 0xffffffff)])
}

fn stack(size: f32, layers: &[(&str, u32)]) -> AnyElement {
    let mut pile = div().relative().size(px(size)).flex_shrink_0();
    for (data, color) in layers {
        pile = pile.child(
            svg()
                .data(data.as_bytes())
                .absolute()
                .top_0()
                .left_0()
                .size(px(size))
                .text_color(hue(*color)),
        );
    }
    pile.into_any_element()
}

fn mask(data: &str, size: f32, color: Hsla) -> AnyElement {
    svg()
        .data(data.as_bytes())
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
        .text_color(color)
        .into_any_element()
}

fn filled(view: &str, d: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}"><path fill="#000" d="{d}"/></svg>"##
    )
}

fn spark_svg() -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path fill="#000" d="{SPARK}"/><circle cx="11.6" cy="11.4" r="1.1" fill="#000" opacity="0.55"/></svg>"##
    )
}

fn pulse_opacity(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let (from, to, local) = if t < 0.5 {
        (1., 0.55, t / 0.5)
    } else {
        (0.55, 1., (t - 0.5) / 0.5)
    };
    from + (to - from) * ease_io(local)
}

fn ease_io(t: f32) -> f32 {
    curve(t, 0.42, 0., 0.58, 1.)
}

fn css_ease(t: f32) -> f32 {
    curve(t, 0.25, 0.1, 0.25, 1.)
}

fn curve(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..6 {
        let u = 1. - t;
        let xt = 3. * u * u * t * x1 + 3. * u * t * t * x2 + t * t * t;
        let dx = 3. * u * u * x1 + 6. * u * t * (x2 - x1) + 3. * t * t * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        t = (t - (xt - x) / dx).clamp(0., 1.);
    }
    let u = 1. - t;
    3. * u * u * t * y1 + 3. * u * t * t * y2 + t * t * t
}

fn bezier(t: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    let u = 1. - t;
    u * u * u * p0 + 3. * u * u * t * p1 + 3. * u * t * t * p2 + t * t * t * p3
}

fn dash_phase(reduced: bool) -> f32 {
    if reduced {
        0.
    } else {
        ((wall_ms() % 900.) / 900. * 6.) as f32
    }
}

pub(super) fn flow_phase(reduced: bool) -> f32 {
    dash_phase(reduced)
}

const ALERT: &str = "M6 1.8 10.8 10H1.2L6 1.8Z";
const SPARK: &str = "M7 1.2c.4 2.9 1.9 4.4 4.8 4.8-2.9.4-4.4 1.9-4.8 4.8C6.6 7.9 5.1 6.4 2.2 6 5.1 5.6 6.6 4.1 7 1.2Z";
const GOOGLE_B: &str = "M23.5 12.27c0-.85-.08-1.67-.22-2.45H12v4.64h6.45a5.52 5.52 0 0 1-2.39 3.62v3h3.87c2.26-2.08 3.57-5.15 3.57-8.81Z";
const GOOGLE_G: &str = "M12 24c3.24 0 5.96-1.07 7.94-2.9l-3.87-3c-1.08.72-2.45 1.15-4.07 1.15-3.13 0-5.78-2.11-6.73-4.95H1.27v3.1A12 12 0 0 0 12 24Z";
const GOOGLE_Y: &str = "M5.27 14.3a7.2 7.2 0 0 1 0-4.6V6.6h-4a12 12 0 0 0 0 10.8l4-3.1Z";
const GOOGLE_R: &str = "M12 4.75c1.76 0 3.34.6 4.59 1.8l3.43-3.43A11.5 11.5 0 0 0 12 0 12 12 0 0 0 1.27 6.6l4 3.1C6.22 6.86 8.87 4.75 12 4.75Z";
const FIGMA_0: &str = "M19 28.5a9.5 9.5 0 1 1 19 0 9.5 9.5 0 0 1-19 0Z";
const FIGMA_1: &str = "M0 47.5A9.5 9.5 0 0 1 9.5 38H19v9.5a9.5 9.5 0 1 1-19 0Z";
const FIGMA_2: &str = "M19 0v19h9.5a9.5 9.5 0 1 0 0-19H19Z";
const FIGMA_3: &str = "M0 9.5A9.5 9.5 0 0 0 9.5 19H19V0H9.5A9.5 9.5 0 0 0 0 9.5Z";
const FIGMA_4: &str = "M0 28.5A9.5 9.5 0 0 0 9.5 38H19V19H9.5A9.5 9.5 0 0 0 0 28.5Z";
const LINEAR: &str = "M2.886 4.18A11.982 11.982 0 0 1 11.99 0C18.624 0 24 5.376 24 12.009c0 3.64-1.62 6.903-4.18 9.105L2.887 4.18ZM1.817 5.626l16.556 16.556c-.524.33-1.075.62-1.65.866L.951 7.277c.247-.575.537-1.126.866-1.65ZM.322 9.163l14.515 14.515c-.71.172-1.443.282-2.195.322L0 11.358a12 12 0 0 1 .322-2.195Zm-.17 4.862 9.823 9.824a12.02 12.02 0 0 1-9.824-9.824Z";

const NOTION: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";
const SLACK_0: &str = "M18.3549 10.4784C15.4713 10.4784 13.1157 8.12279 13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V10.4784H18.3549Z";
const SLACK_1: &str = "M18.3575 13.12C21.2411 13.12 23.5967 15.4756 23.5967 18.3592C23.5967 21.2428 21.2411 23.5984 18.3575 23.5984H5.2392C2.35561 23.5984 0 21.2428 0 18.3592C0 15.4756 2.35561 13.12 5.2392 13.12H18.3575Z";
const SLACK_2: &str = "M13.1244 18.3592C13.1244 15.4756 15.48 13.12 18.3636 13.12C21.2472 13.12 23.6028 15.4756 23.6028 18.3592C23.6028 21.2428 21.2472 23.5984 18.3636 23.5984H13.1244V18.3592Z";
const SLACK_3: &str = "M10.4785 18.3575C10.4785 21.2411 8.12286 23.5967 5.23927 23.5967C2.35568 23.5967 7.4362e-05 21.2411 7.4362e-05 18.3575V5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0C8.12286 0 10.4785 2.35561 10.4785 5.2392V18.3575Z";
const SLACK_4: &str = "M10.4784 5.2392C10.4784 8.12279 8.12279 10.4784 5.2392 10.4784C2.35561 10.4784 0 8.12279 0 5.2392C0 2.35561 2.35561 0 5.2392 0H10.4784V5.2392Z";
const SLACK_5: &str = "M13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V18.3575C23.5941 21.2411 21.2385 23.5967 18.3549 23.5967C15.4713 23.5967 13.1157 21.2411 13.1157 18.3575V5.2392Z";
const SLACK_6: &str = "M5.23927 13.1157C8.12286 13.1157 10.4785 15.4713 10.4785 18.3549C10.4785 21.2385 8.12286 23.5941 5.23927 23.5941C2.35568 23.5941 7.4362e-05 21.2385 7.4362e-05 18.3549V13.1157H5.23927Z";
const SLACK_7: &str = "M5.23927 10.4784C2.35568 10.4784 7.4362e-05 8.12279 7.4362e-05 5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0H18.3576C21.2412 0 23.5968 2.35561 23.5968 5.2392C23.5968 8.12279 21.2412 10.4784 18.3576 10.4784H5.23927Z";
const HUBSPOT: &str = "M18.164 7.93V5.084a2.198 2.198 0 001.267-1.978v-.067A2.2 2.2 0 0017.238.845h-.067a2.2 2.2 0 00-2.193 2.193v.067a2.196 2.196 0 001.252 1.973l.013.006v2.852a6.22 6.22 0 00-2.969 1.31l.012-.01-7.828-6.095A2.497 2.497 0 104.3 4.656l-.012.006 7.697 5.991a6.176 6.176 0 00-1.038 3.446c0 1.343.425 2.588 1.147 3.607l-.013-.02-2.342 2.343a1.968 1.968 0 00-.58-.095h-.002a2.033 2.033 0 102.033 2.033 1.978 1.978 0 00-.1-.595l.005.014 2.317-2.317a6.247 6.247 0 104.782-11.134l-.036-.005zm-.964 9.378a3.206 3.206 0 113.215-3.207v.002a3.206 3.206 0 01-3.207 3.207z";
const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const STRIPE: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";
