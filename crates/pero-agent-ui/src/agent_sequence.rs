//! Agent Sequence preview. Gallery calls `tick` every 50ms.
use super::agent_sequence_draw::*;
use super::gallery::Gallery;
use crate::look::Look;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    None,
    Actor(usize),
    Msg(usize),
}

#[derive(Clone, Copy)]
struct Bar {
    live: bool,
    from: f32,
    to: f32,
    at: f32,
    dur: f32,
}

impl Default for Bar {
    fn default() -> Self {
        Self {
            live: false,
            from: 0.,
            to: 0.,
            at: 0.,
            dur: 420.,
        }
    }
}

pub(super) struct AgentSequenceState {
    pub(super) auto: bool,
    clock: f32,
    play: u32,
    fading: bool,
    fade: f32,
    hover: bool,
    pick: Pick,
    bars: [Bar; 15],
}

impl AgentSequenceState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            play: 0,
            fading: false,
            fade: 0.,
            hover: false,
            pick: Pick::None,
            bars: [Bar::default(); 15],
        }
    }

    pub(super) fn tick(&mut self) {
        if self.fading {
            if !self.auto {
                return;
            }
            self.fade += 50.;
            if self.fade >= 400. {
                self.restart();
            }
            return;
        }
        if !self.auto {
            return;
        }
        self.clock += 50.;
        let end = play_ms() + HOLD;
        if self.clock > end {
            self.clock = end;
        }
        self.step_bars();
        if self.clock >= end && !self.hover && self.pick == Pick::None {
            self.fading = true;
            self.fade = 0.;
        }
    }

    fn restart(&mut self) {
        self.clock = 0.;
        self.fade = 0.;
        self.fading = false;
        self.play = self.play.wrapping_add(1);
        self.pick = Pick::None;
        self.bars = [Bar::default(); 15];
    }

    fn step_bars(&mut self) {
        let laid = scene(shown(self.clock));
        for spec in &laid.bars {
            let target = (spec.end - spec.top).max(0.);
            let bar = &mut self.bars[spec.msg];
            if !bar.live {
                *bar = Bar {
                    live: true,
                    from: 0.,
                    to: target,
                    at: self.clock + 380.,
                    dur: 420.,
                };
                continue;
            }
            if (bar.to - target).abs() <= 0.5 {
                continue;
            }
            if self.clock < bar.at {
                bar.to = target;
            } else if self.clock >= bar.at + bar.dur {
                bar.from = bar.to;
                bar.to = target;
                bar.at = self.clock;
                bar.dur = 360.;
            } else {
                bar.to = target;
            }
        }
    }
}

fn take(state: &mut AgentSequenceState) {
    state.auto = false;
    state.fading = false;
    state.fade = 0.;
}

fn grown(bar: &Bar, clock: f32, clean: bool) -> f32 {
    if !bar.live || clock <= bar.at {
        return bar.from;
    }
    let t = if bar.dur <= 0. {
        1.
    } else {
        ((clock - bar.at) / bar.dur).clamp(0., 1.)
    };
    let eased = if clean { ease_draw(t) } else { ease_soft(t) };
    bar.from + (bar.to - bar.from) * eased
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn agent_sequence_view(
    state: &AgentSequenceState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let count = shown(state.clock);
    let laid = scene(count);
    let running = count < MSGS.len();
    let root = div()
        .id(format!("asq-root-{}", state.play))
        .w(px(W))
        .relative()
        .font_family("Inter")
        .text_size(px(if skin.clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(hue(skin.text))
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.agent_sequence.hover = *on;
            cx.notify();
        }))
        .pb(px(if state.pick == Pick::None { 0. } else { 180. }))
        .child(header(count, running, &laid, &skin))
        .child(heads(state, running, &laid, &skin, cx))
        .child(body(state, count, running, &laid, &skin, cx))
        .child(card(state, count, running, &laid, &skin, cx));
    if state.fading {
        root.with_animation(
            format!("asq-fade-{}", state.play),
            Animation::new(Duration::from_millis(400)).with_easing(ease_fade),
            |el, t| el.opacity(1. - t),
        )
        .into_any_element()
    } else {
        root.into_any_element()
    }
}

fn header(count: usize, running: bool, laid: &Laid, skin: &Skin) -> AnyElement {
    let mut busy = [false; N];
    for bar in &laid.bars {
        if bar.open {
            busy[bar.col] = true;
        }
    }
    let working = busy.iter().filter(|on| **on).count();
    let failed = MSGS.iter().take(count).filter(|msg| msg.failed).count();
    let latest = MSGS.iter().take(count).map(|msg| msg.at).max();
    let mut sum = div()
        .ml_auto()
        .flex()
        .flex_wrap()
        .justify_end()
        .items_center()
        .gap_x(px(if skin.clean { 10. } else { 12. }))
        .gap_y(px(4.))
        .text_size(px(if skin.clean { 12. } else { 12.5 }))
        .line_height(px(if skin.clean { 16. } else { 18. }))
        .text_color(hue(skin.muted))
        .font_features(nums());
    if working > 0 && running {
        sum = sum.child(
            div()
                .text_color(hue(skin.brand))
                .child(format!("{working} working")),
        );
    } else if failed > 0 {
        sum = sum.child(
            div()
                .text_color(hue(skin.red))
                .child(plural(failed, "failure")),
        );
    }
    sum = sum.child(plural(count, "message"));
    if let Some(at) = latest {
        sum = sum.child(clock(at));
    }
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .mb(px(if skin.clean { 16. } else { 18. }))
        .mx(px(if skin.clean { 0. } else { 4. }))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(if skin.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(hue(skin.strong))
                .child("Fix the checkout crash"),
        )
        .child(sum)
        .into_any_element()
}

fn heads(
    state: &AgentSequenceState,
    running: bool,
    laid: &Laid,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let head_h = if skin.clean { 28. } else { 30. };
    let mut chips = Vec::new();
    for (i, actor) in ACTORS.iter().enumerate() {
        let open = state.pick == Pick::Actor(i);
        let busy = running && laid.bars.iter().any(|bar| bar.open && bar.col == i);
        let max_w = (col_w() - 6.).max(40.);
        let width = chip_w(actor.name, skin.clean).min(max_w);
        let left = life_x(i) - width / 2.;
        let color = actor_color(i, skin);
        let play = state.play;
        let chip = div()
            .id(format!("asq-head-{play}-{i}"))
            .absolute()
            .left(px(left))
            .top(px(0.))
            .h(px(head_h))
            .max_w(px(max_w))
            .pl(px(if skin.clean { 6. } else { 8. }))
            .pr(px(if skin.clean { 9. } else { 11. }))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(if skin.clean { 7. } else { 999. }))
            .bg(hue(skin.card))
            .text_color(hue(skin.ink))
            .text_size(px(if skin.clean { 12. } else { 12.5 }))
            .line_height(px(16.))
            .font_weight(if skin.clean {
                FontWeight::MEDIUM
            } else {
                FontWeight::SEMIBOLD
            })
            .shadow(chip_shadow(skin, open))
            .cursor_pointer()
            .hover({
                let lift = chip_shadow(skin, true);
                move |el| el.shadow(lift)
            })
            .on_click(cx.listener(move |g, _, _, cx| {
                take(&mut g.agent_sequence);
                g.agent_sequence.pick = if g.agent_sequence.pick == Pick::Actor(i) {
                    Pick::None
                } else {
                    Pick::Actor(i)
                };
                cx.notify();
            }))
            .child(face(i, busy, color, play, skin))
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(actor.name),
            );
        chips.push(chip.into_any_element());
    }
    div()
        .relative()
        .h(px(head_h))
        .mb(px(8.))
        .children(chips)
        .into_any_element()
}

fn face(actor: usize, busy: bool, color: u32, play: u32, skin: &Skin) -> AnyElement {
    if ACTORS[actor].logo != Logo::None {
        return div()
            .size(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(logo(ACTORS[actor].logo, hue(skin.strong)))
            .into_any_element();
    }
    let mut cells = Vec::new();
    for cell in 0..9 {
        let x = 2. + (cell % 3) as f32 * 4.5;
        let y = 2. + (cell / 3) as f32 * 4.5;
        let on = mark_on(actor, cell);
        let bit = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(3.))
            .rounded(px(0.75))
            .bg(hue(color));
        let drawn = if busy && ACTORS[actor].kind != Kind::Person {
            if !on {
                bit.opacity(0.16).into_any_element()
            } else {
                let delay = pixel_delay(cell);
                bit.with_animation(
                    format!("asq-px-{play}-{actor}-{cell}"),
                    Animation::new(Duration::from_millis(1200)).repeat(),
                    move |el, t| {
                        let shifted = (t - delay / 1200.).rem_euclid(1.);
                        let half = if shifted < 0.5 {
                            shifted * 2.
                        } else {
                            (shifted - 0.5) * 2.
                        };
                        let eased = ease_io(half);
                        let opacity = if shifted < 0.5 {
                            1. - 0.8 * eased
                        } else {
                            0.2 + 0.8 * eased
                        };
                        el.opacity(opacity)
                    },
                )
                .into_any_element()
            }
        } else {
            bit.opacity(if on { 1. } else { 0. }).into_any_element()
        };
        cells.push(drawn);
    }
    div()
        .relative()
        .size(px(16.))
        .flex_shrink_0()
        .children(cells)
        .into_any_element()
}

fn chip_shadow(skin: &Skin, lift: bool) -> Vec<BoxShadow> {
    if skin.clean {
        if lift {
            vec![
                shade(0., 0., 0., 0.5, 0x0000001a, false),
                shade(0., 2., 6., -2., 0x0000001f, false),
            ]
        } else {
            vec![
                shade(0., 0., 0., 0.5, skin.line, false),
                shade(0., 1., 1., -1., 0x0000001a, false),
                shade(0., 1., 2., 0., 0x0000000d, false),
            ]
        }
    } else if lift {
        vec![
            shade(0., 0., 0., 1., 0xe0e0e0ff, false),
            shade(0., 4., 12., -4., 0x0000001a, false),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., skin.line, false),
            shade(0., 1., 2., 0., 0x0000000a, false),
        ]
    }
}

fn body(
    state: &AgentSequenceState,
    count: usize,
    running: bool,
    laid: &Laid,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut frames = Vec::new();
    for frame in &laid.frames {
        frames.push(frame_box(frame, skin));
    }
    let mut bars = Vec::new();
    for spec in &laid.bars {
        bars.push(busy_bar(state, spec, running, skin));
    }
    let mut rows = Vec::new();
    for row in &laid.rows {
        rows.push(message(state, row, skin, cx));
    }
    let mut column = div().relative().h(px(laid.body)).mt(px(0.));
    column = column
        .children(frames)
        .child(lifelines(laid, skin.life))
        .children(bars);
    if count == 0 {
        column = column.child(
            div()
                .absolute()
                .top(px(16.))
                .left(px(GUTTER))
                .right(px(0.))
                .text_center()
                .text_size(px(12.))
                .text_color(hue(skin.muted))
                .child("No messages yet"),
        );
    } else {
        column = column.children(rows);
    }
    column.into_any_element()
}

fn frame_box(frame: &FrameBox, skin: &Skin) -> AnyElement {
    let left = life_x(frame.lo) - 22.;
    let span = life_x(frame.hi) - life_x(frame.lo);
    let extra = if frame.self_at_hi {
        col_w() * 0.5 + 30.
    } else {
        44.
    };
    let width = (span + extra).min(W - life_x(frame.lo) + 20.).max(24.);
    let label = frame.label.to_uppercase();
    div()
        .absolute()
        .left(px(left))
        .top(px(frame.top))
        .w(px(width))
        .h(px(frame.bottom - frame.top))
        .rounded(px(if skin.clean { 8. } else { 12. }))
        .bg(hue(skin.card))
        .shadow(vec![shade(
            0.,
            0.,
            0.,
            if skin.clean { 0.5 } else { 1. },
            if skin.clean { 0x0000001f } else { skin.line },
            true,
        )])
        .child(
            div()
                .absolute()
                .left(px(6.))
                .top(px(4.))
                .max_w(px((width - 12.).max(8.)))
                .px(px(if skin.clean { 5. } else { 7. }))
                .h(px(if skin.clean { 14. } else { 15. }))
                .flex()
                .items_center()
                .overflow_hidden()
                .rounded(px(if skin.clean { 4. } else { 999. }))
                .bg(hue(skin.card))
                .shadow(vec![shade(
                    0.,
                    0.,
                    0.,
                    if skin.clean { 0.5 } else { 1. },
                    if skin.clean { 0x0000001f } else { skin.line },
                    false,
                )])
                .text_size(px(10.))
                .line_height(px(if skin.clean { 14. } else { 15. }))
                .font_weight(if skin.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(hue(skin.muted))
                .whitespace_nowrap()
                .child(label),
        )
        .into_any_element()
}

fn busy_bar(state: &AgentSequenceState, spec: &BarSpec, running: bool, skin: &Skin) -> AnyElement {
    let color = actor_color(spec.col, skin);
    let height = grown(&state.bars[spec.msg], state.clock, skin.clean).max(0.);
    let open = spec.open && running;
    let mut bar = div()
        .absolute()
        .left(px(life_x(spec.col) - 3. + spec.depth as f32 * 4.))
        .top(px(spec.top))
        .w(px(6.))
        .h(px(height))
        .rounded(px(if skin.clean { 3. } else { 999. }))
        .bg(tint(color, 0.14))
        .overflow_hidden()
        .shadow(vec![BoxShadow::new(px(0.), px(0.), tint(color, 0.55))
            .spread_radius(px(0.5))
            .inset()]);
    if open && height > 2. {
        let travel = height + 96.;
        bar = bar.child(
            div()
                .absolute()
                .left(px(0.))
                .w(px(6.))
                .h(px(48.))
                .child(sweep_canvas(color))
                .with_animation(
                    format!("asq-sweep-{}-{}", state.play, spec.msg),
                    Animation::new(Duration::from_millis(1400)).repeat(),
                    move |el, t| el.top(px(-48. + t * travel)),
                ),
        );
    }
    bar.into_any_element()
}

fn message(
    state: &AgentSequenceState,
    row: &Row,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let msg = &MSGS[row.index];
    let index = row.index;
    let self_msg = msg.from == msg.to;
    let height = if self_msg { SELF_H } else { ROW_H };
    let dim = dimmed(state, index);
    let play = state.play;
    let row_el = div()
        .id(format!("asq-msg-{play}-{index}"))
        .group(format!("asq-row-{play}-{index}"))
        .absolute()
        .left(px(0.))
        .top(px(row.top))
        .w(px(W))
        .h(px(height))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            take(&mut g.agent_sequence);
            g.agent_sequence.pick = if g.agent_sequence.pick == Pick::Msg(index) {
                Pick::None
            } else {
                Pick::Msg(index)
            };
            cx.notify();
        }))
        .child(time_label(msg.at, self_msg, skin))
        .child(tag(state, row, skin))
        .child(if self_msg {
            loop_mark(state, row, skin)
        } else {
            arrow(state, row, skin)
        })
        .child(ripple(state, row, skin));
    if dim {
        row_el
            .with_animation(
                format!("asq-dim-{play}-{index}"),
                Animation::new(Duration::from_millis(200)),
                |el, t| el.opacity(1. - 0.72 * t),
            )
            .into_any_element()
    } else {
        row_el.into_any_element()
    }
}

fn dimmed(state: &AgentSequenceState, index: usize) -> bool {
    let Pick::Msg(open) = state.pick else {
        return false;
    };
    if index == open || MSGS[index].reply_to == Some(open) || MSGS[open].reply_to == Some(index) {
        return false;
    }
    true
}

fn time_label(at: u32, self_msg: bool, skin: &Skin) -> AnyElement {
    div()
        .absolute()
        .left(px(0.))
        .top(px(if self_msg { 10. } else { 17. }))
        .w(px(GUTTER - 10.))
        .text_right()
        .text_size(px(if skin.clean { 11. } else { 11.5 }))
        .line_height(px(16.))
        .text_color(hue(skin.faint))
        .font_features(nums())
        .child(clock(at))
        .into_any_element()
}

fn tag(state: &AgentSequenceState, row: &Row, skin: &Skin) -> AnyElement {
    let msg = &MSGS[row.index];
    let color = msg_color(row.index, skin);
    let open = state.pick == Pick::Msg(row.index);
    let (origin, body_top, width, _) = tag_box(row, skin);
    let top = body_top - row.top;
    let bg = mix(color, skin.card, 0.11);
    let hot = mix(color, skin.card, 0.17);
    let fg = mix(color, skin.strong, 0.72);
    let play = state.play;
    let index = row.index;
    let mut pill = div()
        .h(px(18.))
        .max_w(px(width))
        .px(px(if skin.clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .overflow_hidden()
        .rounded(px(if skin.clean { 5. } else { 999. }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.))
        .line_height(px(18.))
        .font_weight(if skin.clean {
            FontWeight::NORMAL
        } else {
            FontWeight::MEDIUM
        })
        .group_hover(format!("asq-row-{play}-{index}"), move |el| el.bg(hot));
    if open {
        pill = pill.shadow(vec![BoxShadow::new(px(0.), px(0.), tint(color, 0.45))
            .spread_radius(px(1.))
            .inset()]);
    }
    let pill = pill.child(
        div()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(msg.label),
    );
    let host = div().absolute().left(px(origin)).w(px(width)).child(pill);
    host.with_animations(
        format!("asq-tag-{play}-{index}"),
        vec![
            Animation::new(Duration::from_millis(120)),
            Animation::new(Duration::from_millis(320)).with_easing(ease_draw),
        ],
        move |el, step, t| {
            if step == 0 {
                el.top(px(top + 4.)).opacity(0.)
            } else {
                el.top(px(top + 4. * (1. - t))).opacity(t)
            }
        },
    )
    .into_any_element()
}

fn arrow(state: &AgentSequenceState, row: &Row, skin: &Skin) -> AnyElement {
    let msg = &MSGS[row.index];
    let right = msg.to > msg.from;
    let lo = msg.from.min(msg.to);
    let x0 = life_x(lo) + 4.;
    let full = (life_x(msg.from.max(msg.to)) - life_x(lo) - 8.).max(1.);
    let color = msg_color(row.index, skin);
    let reply = msg.reply_to.is_some();
    let failed = msg.failed;
    let play = state.play;
    let index = row.index;
    div()
        .absolute()
        .top(px(20.))
        .h(px(10.))
        .overflow_hidden()
        .with_animation(
            format!("asq-draw-{play}-{index}"),
            Animation::new(Duration::from_millis(460)).with_easing(ease_draw),
            move |el, t| {
                let vis = (full * t).max(0.);
                let shift = if right { 0. } else { full - vis };
                el.left(px(if right { x0 } else { x0 + shift }))
                    .w(px(vis.max(0.01)))
                    .child(
                        div()
                            .absolute()
                            .left(px(-shift))
                            .top(px(0.))
                            .w(px(full))
                            .h(px(10.))
                            .child(rule_canvas(full, reply, failed, right, color))
                            .child(tip(play, index, full, right, color))
                            .children(if failed {
                                let x = if right { full - 7. } else { 0. };
                                Some(
                                    div()
                                        .absolute()
                                        .left(px(x))
                                        .top(px(1.5))
                                        .child(cross_canvas(color)),
                                )
                            } else {
                                None
                            }),
                    )
            },
        )
        .into_any_element()
}

fn tip(play: u32, index: usize, full: f32, right: bool, color: u32) -> AnyElement {
    let glow = tint(color, 0.85);
    div()
        .absolute()
        .top(px(3.))
        .w(px(30.))
        .h(px(4.))
        .rounded(px(2.))
        .bg(if right {
            linear_gradient(
                90.,
                LinearColorStop {
                    color: hue(0),
                    percentage: 0.,
                },
                LinearColorStop {
                    color: glow,
                    percentage: 1.,
                },
            )
        } else {
            linear_gradient(
                90.,
                LinearColorStop {
                    color: glow,
                    percentage: 0.,
                },
                LinearColorStop {
                    color: hue(0),
                    percentage: 1.,
                },
            )
        })
        .shadow(vec![shade(0., 0., 1.5, 0., color, false)])
        .with_animation(
            format!("asq-tip-{play}-{index}"),
            Animation::new(Duration::from_millis(580)).with_easing(ease_draw),
            move |el, t| {
                let pos = if t < 0.85 { t / 0.85 } else { 1. };
                let opacity = if t < 0.25 {
                    t / 0.25
                } else if t < 0.85 {
                    1.
                } else {
                    (1. - (t - 0.85) / 0.15).max(0.)
                };
                let left = if right {
                    pos * full - 30.
                } else {
                    (1. - pos) * full
                };
                el.left(px(left)).opacity(opacity)
            },
        )
        .into_any_element()
}

fn loop_mark(state: &AgentSequenceState, row: &Row, skin: &Skin) -> AnyElement {
    let color = msg_color(row.index, skin);
    let left = life_x(MSGS[row.index].from) + 4.;
    div()
        .absolute()
        .left(px(left))
        .top(px(5.))
        .with_animation(
            format!("asq-loop-{}-{}", state.play, row.index),
            Animation::new(Duration::from_millis(460)).with_easing(ease_draw),
            move |el, t| el.child(loop_canvas(t, color)),
        )
        .into_any_element()
}

fn ripple(state: &AgentSequenceState, row: &Row, skin: &Skin) -> AnyElement {
    let msg = &MSGS[row.index];
    let color = msg_color(row.index, skin);
    let (cx, cy) = if msg.from == msg.to {
        (life_x(msg.from) + 5., 30.)
    } else if msg.to > msg.from {
        (life_x(msg.to) - 4., 25.)
    } else {
        (life_x(msg.to) + 4., 25.)
    };
    let fill = tint(color, 0.45);
    div()
        .absolute()
        .with_animations(
            format!("asq-rip-{}-{}", state.play, row.index),
            vec![
                Animation::new(Duration::from_millis(400)),
                Animation::new(Duration::from_millis(620)).with_easing(ease_ripple),
            ],
            move |el, step, t| {
                if step == 0 {
                    el.left(px(cx)).top(px(cy)).size(px(0.)).opacity(0.)
                } else {
                    let size = 14. * (0.4 + 2.2 * t);
                    el.left(px(cx - size / 2.))
                        .top(px(cy - size / 2.))
                        .size(px(size))
                        .rounded(px(size / 2.))
                        .bg(fill)
                        .opacity(0.7 * (1. - t))
                }
            },
        )
        .into_any_element()
}

fn card(
    state: &AgentSequenceState,
    count: usize,
    running: bool,
    laid: &Laid,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    match state.pick {
        Pick::Actor(index) => actor_card(state, index, count, running, laid, skin, cx),
        Pick::Msg(index) if index < count => msg_card(state, index, count, running, laid, skin, cx),
        _ => div().into_any_element(),
    }
}

fn actor_card(
    state: &AgentSequenceState,
    index: usize,
    count: usize,
    running: bool,
    laid: &Laid,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let actor = &ACTORS[index];
    let busy = running && laid.bars.iter().any(|bar| bar.open && bar.col == index);
    let color = actor_color(index, skin);
    let width = if skin.clean { 248. } else { 256. };
    let head_h = if skin.clean { 28. } else { 30. };
    let bar_h = if skin.clean { 36. } else { 38. };
    let left = (life_x(index) - width / 2.).clamp(8., W - width - 8.);
    let top = bar_h + head_h + 8.;
    let mut tags = vec![chip(
        kind_name(actor.kind),
        hue(skin.tag),
        hue(skin.text),
        skin,
        false,
    )];
    if actor.kind != Kind::Person {
        let (bg, fg, label) = if busy {
            (mix(skin.blue, skin.card, 0.12), hue(skin.brand), "Working")
        } else {
            (hue(skin.tag), hue(skin.text), "Idle")
        };
        tags.push(chip(label, bg, fg, skin, false));
    }
    if !actor.model.is_empty() {
        tags.push(chip(
            actor.model,
            hue(skin.tag),
            hue(skin.text),
            skin,
            false,
        ));
    }
    let sent = MSGS
        .iter()
        .take(count)
        .filter(|msg| msg.from == index && msg.to != index)
        .count();
    let got = MSGS
        .iter()
        .take(count)
        .filter(|msg| msg.to == index && msg.from != index)
        .count();
    let tasks = laid.bars.iter().filter(|bar| bar.col == index).count();
    let work = work_ms(index, count, laid);
    let mut stats = vec![
        stat("Sent", sent.to_string(), skin),
        stat("Received", got.to_string(), skin),
    ];
    if actor.kind != Kind::Person {
        stats.push(stat(
            if actor.kind == Kind::Tool {
                "Calls"
            } else {
                "Tasks"
            },
            tasks.to_string(),
            skin,
        ));
    }
    if let Some(ms) = work {
        stats.push(stat("Busy", dur(ms), skin));
    }
    let body = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(card_top(
            state,
            face(index, busy, color, state.play, skin),
            actor.name,
            skin,
            cx,
        ))
        .child(div().flex().flex_wrap().gap(px(4.)).children(tags))
        .child(
            div()
                .text_size(px(if skin.clean { 12. } else { 12.5 }))
                .line_height(px(if skin.clean { 16. } else { 17. }))
                .text_color(hue(skin.text))
                .line_clamp(3)
                .child(actor.about),
        )
        .child(stat_row(stats, skin));
    pop(state, "actor", index, left, top, width, skin, body)
}

fn msg_card(
    state: &AgentSequenceState,
    index: usize,
    count: usize,
    running: bool,
    laid: &Laid,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let msg = &MSGS[index];
    let row = laid.rows.iter().find(|row| row.index == index);
    let Some(row) = row else {
        return div().into_any_element();
    };
    let color = msg_color(index, skin);
    let width = if skin.clean { 248. } else { 256. };
    let (anchor_l, anchor_t, anchor_w, anchor_h) = tag_box(row, skin);
    let chrome = if skin.clean { 72. } else { 76. };
    let right = anchor_l + anchor_w + 10.;
    let left_side = anchor_l - 10. - width;
    let (left, top) = if right + width <= W - 8. {
        (right, chrome + anchor_t + anchor_h / 2. - 20.)
    } else if left_side >= 8. {
        (left_side, chrome + anchor_t + anchor_h / 2. - 20.)
    } else {
        (
            (anchor_l + anchor_w / 2. - width / 2.).clamp(8., W - width - 8.),
            chrome + anchor_t + anchor_h + 8.,
        )
    };
    let self_msg = msg.from == msg.to;
    let kind = if self_msg {
        "Note"
    } else if msg.reply_to.is_some() {
        "Reply"
    } else {
        "Call"
    };
    let mut tags = vec![chip(
        kind,
        mix(color, skin.card, 0.11),
        mix(color, skin.strong, 0.72),
        skin,
        false,
    )];
    if msg.failed {
        tags.push(chip(
            "Failed",
            mix(skin.red, skin.card, 0.12),
            hue(skin.red),
            skin,
            false,
        ));
    }
    if !msg.frame.is_empty() {
        tags.push(chip(
            msg.frame.to_uppercase(),
            hue(skin.tag),
            hue(skin.text),
            skin,
            true,
        ));
    }
    let mut block = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(route(state, index, skin, cx))
        .child(
            div()
                .text_size(px(if skin.clean { 13. } else { 13.5 }))
                .line_height(px(if skin.clean { 18. } else { 19. }))
                .font_weight(if skin.clean {
                    FontWeight::NORMAL
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(mix(color, skin.strong, 0.72))
                .child(msg.label),
        )
        .child(div().flex().flex_wrap().gap(px(4.)).children(tags));
    if !msg.detail.is_empty() {
        block = block.child(detail(state, index, skin));
    }
    let mut meta = vec![format!("Sent {}", clock(msg.at))];
    if let Some(line) = timing(index, count, running) {
        meta.push(line);
    }
    block = block.child(
        div()
            .flex()
            .flex_wrap()
            .gap_x(px(10.))
            .gap_y(px(2.))
            .text_color(hue(skin.muted))
            .font_features(nums())
            .children(meta.into_iter().map(|line| div().child(line))),
    );
    pop(
        state,
        "msg",
        index,
        left.clamp(8., W - width - 8.),
        top.max(8.),
        width,
        skin,
        block,
    )
}

fn tag_box(row: &Row, skin: &Skin) -> (f32, f32, f32, f32) {
    let msg = &MSGS[row.index];
    let text = (text_w(msg.label, skin.clean) + if skin.clean { 12. } else { 16. }).max(8.);
    if msg.from == msg.to {
        let on_end = msg.from + 1 == N;
        let max_w = if on_end {
            life_x(msg.from) - GUTTER - 14.
        } else {
            W - life_x(msg.from) - 36.
        };
        let width = text.min(max_w.max(8.));
        let left = if on_end {
            life_x(msg.from) - 10. - width
        } else {
            life_x(msg.from) + 30.
        };
        (left, row.top + 9., width, 18.)
    } else {
        let lo = msg.from.min(msg.to) as f32;
        let band_l = GUTTER + col_w() * lo;
        let band_w = col_w() * (msg.from.abs_diff(msg.to) as f32 + 1.);
        let width = text.min((band_w - 12.).max(8.));
        (band_l + (band_w - width) / 2., row.top + 2., width, 18.)
    }
}

fn route(
    state: &AgentSequenceState,
    index: usize,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let msg = &MSGS[index];
    let mut line = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_color(hue(skin.muted));
    line = line
        .child(face(
            msg.from,
            false,
            actor_color(msg.from, skin),
            state.play,
            skin,
        ))
        .child(who(ACTORS[msg.from].name, skin));
    if msg.from != msg.to {
        line = line
            .child(icon_to(hue(skin.muted)))
            .child(face(
                msg.to,
                false,
                actor_color(msg.to, skin),
                state.play,
                skin,
            ))
            .child(who(ACTORS[msg.to].name, skin));
    }
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_h(px(20.))
        .child(line)
        .child(close(state, skin, cx))
        .into_any_element()
}

fn who(name: &str, skin: &Skin) -> AnyElement {
    div()
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .font_weight(if skin.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        })
        .text_color(hue(skin.ink))
        .child(name.to_string())
        .into_any_element()
}

fn card_top(
    state: &AgentSequenceState,
    mark: AnyElement,
    name: &str,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_h(px(20.))
        .child(mark)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(if skin.clean { 13. } else { 13.5 }))
                .line_height(px(20.))
                .font_weight(if skin.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(hue(if skin.clean { skin.strong } else { skin.ink }))
                .child(name.to_string()),
        )
        .child(close(state, skin, cx))
        .into_any_element()
}

fn close(state: &AgentSequenceState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let size = if skin.clean { 22. } else { 24. };
    div()
        .id(format!("asq-close-{}", state.play))
        .ml_auto()
        .mt(px(if skin.clean { -2. } else { -3. }))
        .mr(px(-4.))
        .mb(px(if skin.clean { -2. } else { -3. }))
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(if skin.clean { 5. } else { 999. }))
        .text_color(hue(skin.muted))
        .cursor_pointer()
        .hover({
            let bg = hue(skin.tag);
            let fg = hue(skin.ink);
            move |el| el.bg(bg).text_color(fg)
        })
        .on_click(cx.listener(|g, _, _, cx| {
            take(&mut g.agent_sequence);
            g.agent_sequence.pick = Pick::None;
            cx.notify();
        }))
        .child(icon_x(hue(skin.muted)))
        .into_any_element()
}

fn detail(state: &AgentSequenceState, index: usize, skin: &Skin) -> AnyElement {
    let lines: Vec<_> = MSGS[index]
        .detail
        .split('\n')
        .map(|line| div().child(line.to_string()))
        .collect();
    let mut block = div()
        .id(format!("asq-detail-{}-{index}", state.play))
        .max_h(px(96.))
        .overflow_y_scroll()
        .p(px(if skin.clean { 6. } else { 8. }))
        .px(px(if skin.clean { 8. } else { 10. }))
        .rounded(px(if skin.clean { 6. } else { 10. }))
        .bg(hue(skin.tag))
        .text_color(hue(skin.ink))
        .font_family("Menlo")
        .text_size(px(11.))
        .line_height(px(16.))
        .flex()
        .flex_col();
    if !skin.clean {
        block = block.shadow(vec![shade(0., 0., 0., 1., skin.line, true)]);
    }
    block.children(lines).into_any_element()
}

fn chip(text: impl Into<SharedString>, bg: Hsla, fg: Hsla, skin: &Skin, frame: bool) -> AnyElement {
    let font = if frame {
        10.
    } else if skin.clean {
        11.
    } else {
        11.5
    };
    div()
        .px(px(if skin.clean { 6. } else { 8. }))
        .py(px(if skin.clean { 1. } else { 2. }))
        .rounded(px(if skin.clean { 5. } else { 999. }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(font))
        .line_height(px(16.))
        .font_weight(if frame || !skin.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .whitespace_nowrap()
        .child(text.into())
        .into_any_element()
}

fn stat(label: &str, value: String, skin: &Skin) -> AnyElement {
    div()
        .min_w(px(0.))
        .flex_1()
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(hue(skin.muted))
                .child(label.to_string()),
        )
        .child(
            div()
                .font_weight(if skin.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(hue(skin.ink))
                .font_features(nums())
                .child(value),
        )
        .into_any_element()
}

fn stat_row(stats: Vec<AnyElement>, skin: &Skin) -> AnyElement {
    div()
        .pt(px(if skin.clean { 8. } else { 10. }))
        .border_t(px(if skin.clean { 0.5 } else { 1. }))
        .border_color(hue(skin.line))
        .flex()
        .gap(px(6.))
        .children(stats)
        .into_any_element()
}

fn pop(
    state: &AgentSequenceState,
    kind: &str,
    index: usize,
    left: f32,
    top: f32,
    width: f32,
    skin: &Skin,
    body: impl IntoElement,
) -> AnyElement {
    let radius = if skin.clean { 8. } else { 16. };
    let shadow = if skin.clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014, false),
            shade(0., 12., 28., -10., 0x0000002e, false),
            shade(0., 1., 2., 0., 0x0000000d, false),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., skin.line, false),
            shade(0., 16., 32., -12., 0x00000033, false),
        ]
    };
    div()
        .absolute()
        .left(px(left))
        .w(px(width))
        .pt(px(if skin.clean { 10. } else { 12. }))
        .px(px(if skin.clean { 10. } else { 12. }))
        .pb(px(if skin.clean { 11. } else { 12. }))
        .rounded(px(radius))
        .bg(hue(skin.card))
        .shadow(shadow)
        .text_size(px(if skin.clean { 12. } else { 12.5 }))
        .line_height(px(if skin.clean { 16. } else { 17. }))
        .text_color(hue(skin.text))
        .child(body)
        .with_animation(
            format!("asq-pop-{}-{}-{index}", state.play, kind),
            Animation::new(Duration::from_millis(180)).with_easing(if skin.clean {
                ease_draw
            } else {
                ease_soft
            }),
            move |el, t| {
                let w = width * (0.98 + 0.02 * t);
                el.left(px(left + (width - w) / 2.))
                    .top(px(top - 3. * (1. - t)))
                    .opacity(t)
                    .w(px(w))
            },
        )
        .into_any_element()
}
