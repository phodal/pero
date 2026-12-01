//! Agent Timing — one signal line per participant, hand-offs between rows.
//!
//! The "Fix the cart total" demo runs at 3×. `tick` is 50ms. After 46s of
//! timeline the run holds finished until 55.6s, then loops. A click sets
//! `auto` off and leaves the clock where it is.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_timing_draw::*;
use super::gallery::Gallery;
use super::lanes::Look;

const SEG_COUNT: usize = 17;
const HAND_COUNT: usize = 11;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hot {
    Seg(usize),
    Hand(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Plain,
    Tool,
    Wait,
    Idle,
}

pub(super) struct AgentTimingState {
    pub(super) auto: bool,
    clock: f32,
    play: u32,
    hot: Option<Hot>,
    tip: u32,
    seg_dim: [f32; SEG_COUNT],
    hand_dim: [f32; HAND_COUNT],
}

impl AgentTimingState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            play: 0,
            hot: None,
            tip: 0,
            seg_dim: [0.; SEG_COUNT],
            hand_dim: [0.; HAND_COUNT],
        }
    }

    pub(super) fn tick(&mut self) {
        if self.auto {
            self.clock += 0.05 * SPEED;
            if self.clock >= LOOP_AT {
                self.clock = 0.;
                self.play = self.play.wrapping_add(1);
                self.hot = None;
                self.tip = self.tip.wrapping_add(1);
                self.seg_dim = [0.; SEG_COUNT];
                self.hand_dim = [0.; HAND_COUNT];
            }
        }
        let hot = self.hot;
        for i in 0..SEG_COUNT {
            step_dim(&mut self.seg_dim[i], hot, Hot::Seg(i));
        }
        for i in 0..HAND_COUNT {
            step_dim(&mut self.hand_dim[i], hot, Hot::Hand(i));
        }
    }
}

fn step_dim(dim: &mut f32, hot: Option<Hot>, item: Hot) {
    let target = if hot.is_some() && hot != Some(item) {
        1.
    } else {
        0.
    };
    if *dim < target {
        *dim = (*dim + 0.25).min(target);
    } else if *dim > target {
        *dim = (*dim - 0.25).max(target);
    }
}

fn shown_fade(dim: f32) -> f32 {
    1. - 0.7 * ease_css(dim)
}

fn pause(g: &mut Gallery, cx: &mut Context<Gallery>) {
    g.agent_timing.auto = false;
    cx.notify();
}

pub(super) fn agent_timing_view(
    state: &AgentTimingState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = look == Look::Clean;
    let width = if clean { 566. } else { 558. };
    let now = if state.clock >= SPAN {
        None
    } else {
        Some(state.clock)
    };
    let mut scene = layout(now, width);
    for seg in &mut scene.segs {
        seg.fade = shown_fade(state.seg_dim[seg.index]);
    }
    for hand in &mut scene.hands {
        hand.fade = shown_fade(state.hand_dim[hand.index]);
    }
    let painted = scene.clone();
    let head = bar(clean, state.play, &scene);
    let body = board(state, clean, &scene, painted, cx);
    let root = div()
        .id("agent-timing")
        .on_click(cx.listener(|g, _, _, cx| pause(g, cx)))
        .w(px(720.))
        .font_family("Inter")
        .text_size(px(if clean { 13. } else { 14. }))
        .line_height(px(20.))
        .font_weight(FontWeight::NORMAL)
        .text_color(hue(TEXT));
    if clean {
        root.pt(px(14.))
            .pr(px(18.))
            .pb(px(10.))
            .pl(px(16.))
            .rounded(px(10.))
            .bg(hue(WHITE))
            .shadow(card_shadow())
            .child(head)
            .child(body)
            .into_any_element()
    } else {
        root.p(px(4.))
            .rounded(px(20.))
            .bg(hue(TRAY))
            .child(head)
            .child(
                div()
                    .rounded(px(16.))
                    .bg(hue(WHITE))
                    .shadow(card_shadow())
                    .pt(px(16.))
                    .pr(px(18.))
                    .pb(px(8.))
                    .pl(px(16.))
                    .child(body),
            )
            .into_any_element()
    }
}

fn bar(clean: bool, play: u32, scene: &Diagram) -> AnyElement {
    let weight = if clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .min_h(px(20.));
    row = if clean {
        row.mb(px(8.))
    } else {
        row.pt(px(9.)).pr(px(12.)).pb(px(11.)).pl(px(12.))
    };
    let waiting = open_count(scene, Phase::Waiting);
    let tools = open_count(scene, Phase::Tool);
    let mut sum = div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(12.))
        .flex_shrink_0()
        .font_features(nums())
        .text_size(px(if clean { 12. } else { 13. }))
        .line_height(px(if clean { 16. } else { 18. }))
        .text_color(hue(MUTED))
        .whitespace_nowrap();
    if waiting > 0 {
        let label = if waiting == 1 {
            "Waiting on you".to_string()
        } else {
            format!("{waiting} waiting on you")
        };
        sum = sum.child(wait_badge(clean, play, label));
    }
    if tools > 0 {
        let word = if tools == 1 {
            "tool call"
        } else {
            "tool calls"
        };
        sum = sum.child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .text_color(hue(MUTED))
                .child(
                    div()
                        .font_weight(weight)
                        .text_color(hue(INK))
                        .child(tools.to_string()),
                )
                .child(word),
        );
    }
    sum = sum.child(
        div()
            .min_w(px(32.))
            .text_right()
            .font_weight(weight)
            .text_color(hue(INK))
            .child(clock_text(scene.now.unwrap_or(scene.extent))),
    );
    row.child(
        div()
            .flex_1()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .font_weight(weight)
            .text_color(hue(STRONG))
            .child("Fix the cart total"),
    )
    .child(sum)
    .into_any_element()
}

fn wait_badge(clean: bool, play: u32, label: String) -> AnyElement {
    let (h, pad, radius, size, weight, bg, fg) = if clean {
        (
            20.,
            7.,
            6.,
            11.5,
            FontWeight::MEDIUM,
            mix(AMBER, 0x00000000, 0.14),
            hue(AMBER),
        )
    } else {
        (
            22.,
            9.,
            999.,
            12.,
            FontWeight::SEMIBOLD,
            hue(AMBER),
            hue(WHITE),
        )
    };
    div()
        .h(px(h))
        .px(px(pad))
        .rounded(px(radius))
        .bg(bg)
        .text_size(px(size))
        .line_height(px(h))
        .font_weight(weight)
        .text_color(fg)
        .whitespace_nowrap()
        .with_animation(
            format!("at-wait-{play}"),
            Animation::new(Duration::from_millis(240)).with_easing(ease_css),
            |el, t| el.opacity(t),
        )
        .child(label)
        .into_any_element()
}

fn open_count(scene: &Diagram, phase: Phase) -> usize {
    scene
        .segs
        .iter()
        .filter(|seg| seg.end.is_none() && seg.phase == phase)
        .count()
}

fn board(
    state: &AgentTimingState,
    clean: bool,
    scene: &Diagram,
    painted: Diagram,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    div()
        .flex()
        .items_start()
        .child(names(clean, scene))
        .child(column(state, clean, scene, painted, cx))
        .into_any_element()
}

fn names(clean: bool, scene: &Diagram) -> AnyElement {
    let waiting = open_count(scene, Phase::Waiting);
    let mut rows = Vec::new();
    for i in 0..NAMES.len() {
        rows.push(who_row(clean, scene, i, waiting));
    }
    div()
        .w(px(120.))
        .pr(px(16.))
        .flex_shrink_0()
        .children(rows)
        .into_any_element()
}

fn who_row(clean: bool, scene: &Diagram, index: usize, waiting: usize) -> AnyElement {
    let color = actor_color(index);
    let busy = !PERSON[index]
        && scene
            .segs
            .iter()
            .any(|seg| seg.who == index && seg.end.is_none());
    let open = scene
        .segs
        .iter()
        .rev()
        .find(|seg| seg.who == index && seg.end.is_none())
        .map(|seg| seg.index);
    let mut row = div()
        .relative()
        .h(px(PITCH))
        .w_full()
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(16.))
                .size(px(16.))
                .child(mark(index, color, busy, open.unwrap_or(0))),
        )
        .child(
            div()
                .absolute()
                .left(px(24.))
                .top(px(15.))
                .w(px(80.))
                .h(px(18.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(if clean { 12.5 } else { 13.5 }))
                .line_height(px(18.))
                .font_weight(if clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(hue(INK))
                .child(NAMES[index]),
        );
    if let Some((text, tone)) = actor_status(scene, index, waiting) {
        row = row.child(status_el(clean, &text, tone, color));
    }
    row.into_any_element()
}

fn actor_status(scene: &Diagram, who: usize, waiting: usize) -> Option<(String, Tone)> {
    if PERSON[who] {
        return if waiting > 0 {
            Some(("Your turn".to_string(), Tone::Wait))
        } else {
            None
        };
    }
    if let Some(seg) = scene
        .segs
        .iter()
        .rev()
        .find(|seg| seg.who == who && seg.end.is_none())
    {
        return Some(match seg.phase {
            Phase::Waiting => ("Waiting".to_string(), Tone::Wait),
            Phase::Tool => (
                (if seg.label.is_empty() {
                    "Tool call"
                } else {
                    seg.label
                })
                .to_string(),
                Tone::Tool,
            ),
            Phase::Thinking => (
                (if seg.label.is_empty() {
                    "Thinking"
                } else {
                    seg.label
                })
                .to_string(),
                Tone::Plain,
            ),
        });
    }
    if scene.now.is_some() {
        return Some(("Idle".to_string(), Tone::Idle));
    }
    let busy = busy_secs(who);
    if busy > 0. {
        Some((format!("{} busy", dur_text(busy)), Tone::Idle))
    } else {
        None
    }
}

fn status_el(clean: bool, text: &str, tone: Tone, color: u32) -> AnyElement {
    let (bg, fg) = status_colors(clean, tone, color);
    let mut el = div()
        .absolute()
        .left(px(24.))
        .top(px(if clean { 33. } else { 34. }))
        .max_w(px(80.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_color(fg);
    if clean {
        el = el.h(px(16.)).text_size(px(11.5)).line_height(px(16.));
    } else {
        el = el
            .h(px(17.))
            .px(px(7.))
            .rounded(px(999.))
            .text_size(px(11.))
            .line_height(px(17.))
            .font_weight(FontWeight::SEMIBOLD);
        if let Some(bg) = bg {
            el = el.bg(bg);
        }
    }
    el.child(text.to_string()).into_any_element()
}

fn status_colors(clean: bool, tone: Tone, color: u32) -> (Option<Hsla>, Hsla) {
    if clean {
        let fg = match tone {
            Tone::Plain => hue(TEXT),
            Tone::Tool => mix(color, STRONG, 0.75),
            Tone::Wait => hue(AMBER),
            Tone::Idle => hue(FAINT),
        };
        return (None, fg);
    }
    match tone {
        Tone::Wait => (Some(mix(AMBER, WHITE, 0.16)), hue(AMBER)),
        Tone::Idle => (Some(hue(0x7f7f7f1a)), hue(MUTED)),
        Tone::Plain | Tone::Tool => (Some(mix(color, WHITE, 0.12)), mix(color, STRONG, 0.75)),
    }
}

fn mark(actor: usize, color: u32, busy: bool, open: usize) -> AnyElement {
    let mut cells = Vec::new();
    for cell in 0..9 {
        if MARKS[actor][cell] == 0 {
            continue;
        }
        let x = 2. + (cell % 3) as f32 * 4.5;
        let y = 2. + (cell / 3) as f32 * 4.5;
        let bit = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(3.))
            .rounded(px(0.75))
            .bg(hue(color));
        let drawn = if busy {
            let delay = PIXEL_MS[cell];
            bit.with_animation(
                format!("at-px-{actor}-{open}-{cell}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| el.opacity(pixel_opacity(t, delay)),
            )
            .into_any_element()
        } else {
            bit.into_any_element()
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

fn pixel_opacity(t: f32, delay_ms: f32) -> f32 {
    let local = (t - delay_ms / 1200.).rem_euclid(1.);
    let (u, from, to) = if local < 0.5 {
        (local / 0.5, 1., 0.2)
    } else {
        ((local - 0.5) / 0.5, 0.2, 1.)
    };
    from + (to - from) * ease_io(u)
}

fn column(
    state: &AgentTimingState,
    clean: bool,
    scene: &Diagram,
    painted: Diagram,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let plot = scene.plot;
    div()
        .relative()
        .w(px(plot))
        .flex_shrink_0()
        .child(plot_layer(state, clean, scene, painted, cx))
        .child(axis(scene, clean))
        .into_any_element()
}

fn plot_layer(
    state: &AgentTimingState,
    clean: bool,
    scene: &Diagram,
    painted: Diagram,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let plot = scene.plot;
    let mut layer = div().relative().w(px(plot)).h(px(plot_h())).child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| paint_plot(bounds, &painted, clean, window),
        )
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .w(px(plot))
        .h(px(plot_h() + 4.)),
    );
    if scene.segs.is_empty() && scene.hands.is_empty() {
        layer = layer.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .text_color(hue(MUTED))
                .child("Nothing happened yet"),
        );
    }
    let mut heads = Vec::new();
    let mut steps = Vec::new();
    for seg in &scene.segs {
        if seg.geom.open {
            let (x, y, fade, color) = (seg.geom.x1, seg.geom.y, seg.fade, seg.color);
            heads.push(pulse(seg.index, x, y, color, fade));
            heads.push(head_dot(x, y, color, fade));
        }
        steps.push(step_hit(clean, seg, cx));
    }
    let mut hands = Vec::new();
    for hand in &scene.hands {
        hands.push(hand_hit(hand, cx));
        if hand.reveal >= 1. - 1e-4 {
            hands.push(hand_dot(
                state.play, hand.index, clean, hand.x, hand.y1, hand.color, hand.fade,
            ));
        }
    }
    layer = layer.children(heads).children(steps).children(hands);
    if let Some(now) = scene.now {
        layer = layer.child(now_line(clean, scene.x(now)));
    }
    if let Some(tip) = tooltip(state, scene, clean) {
        layer = layer.child(tip);
    }
    layer.into_any_element()
}

fn pulse(index: usize, x: f32, y: f32, color: u32, fade: f32) -> AnyElement {
    div()
        .absolute()
        .rounded_full()
        .bg(hue(color))
        .with_animation(
            format!("at-pulse-{index}"),
            Animation::new(Duration::from_millis(1800))
                .with_easing(ease_draw)
                .repeat(),
            move |el, t| {
                let d = 6. * (1. + 2.2 * t);
                el.left(px(x - d / 2.))
                    .top(px(y - d / 2.))
                    .size(px(d.max(0.5)))
                    .opacity(0.45 * (1. - t) * fade)
            },
        )
        .into_any_element()
}

fn head_dot(x: f32, y: f32, color: u32, fade: f32) -> AnyElement {
    let d = 4.5;
    div()
        .absolute()
        .left(px(x - d / 2.))
        .top(px(y - d / 2.))
        .size(px(d))
        .rounded_full()
        .bg(hue(color))
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), hue(WHITE)).spread_radius(px(1.5))
        ])
        .opacity(fade)
        .into_any_element()
}

fn step_hit(clean: bool, seg: &SegView, cx: &mut Context<Gallery>) -> AnyElement {
    let index = seg.index;
    let hot = Hot::Seg(index);
    let geom = seg.geom;
    let box_w = (geom.x1 - geom.x0).max(4.);
    let box_h = (geom.base - geom.y + 3.).max(2.);
    let label = if !seg.label.is_empty() {
        seg.label
    } else if seg.phase == Phase::Waiting {
        "Waiting on you"
    } else {
        ""
    };
    let mut step = div()
        .id(format!("at-seg-{index}"))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| hover(g, *on, hot, cx)))
        .on_click(cx.listener(|g, _, _, cx| pause(g, cx)))
        .absolute()
        .left(px(geom.x0))
        .top(px(geom.y - 3.))
        .w(px(box_w))
        .h(px(box_h))
        .rounded_t(px(4.));
    if !label.is_empty() && box_w > 40. {
        step = step.child(
            div()
                .absolute()
                .left(px(7.))
                .top(px(6.))
                .w(px((box_w - 13.).max(0.)))
                .h(px(15.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(if clean { 11. } else { 11.5 }))
                .line_height(px(15.))
                .font_weight(label_weight(clean, seg.phase))
                .text_color(label_color(seg.phase, seg.color))
                .opacity(seg.fade)
                .child(label),
        );
    }
    step.into_any_element()
}

fn label_weight(clean: bool, phase: Phase) -> FontWeight {
    match (clean, phase) {
        (true, Phase::Thinking) => FontWeight::NORMAL,
        (true, _) => FontWeight::MEDIUM,
        (false, Phase::Thinking) => FontWeight::MEDIUM,
        (false, _) => FontWeight::SEMIBOLD,
    }
}

fn label_color(phase: Phase, color: u32) -> Hsla {
    if phase == Phase::Thinking {
        hue(TEXT)
    } else {
        mix(color, STRONG, 0.72)
    }
}

fn hand_hit(hand: &HandView, cx: &mut Context<Gallery>) -> AnyElement {
    let index = hand.index;
    let hot = Hot::Hand(index);
    let top = hand.y0.min(hand.y1) - 4.;
    let height = (hand.y1 - hand.y0).abs() + 8.;
    div()
        .id(format!("at-hand-{index}"))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| hover(g, *on, hot, cx)))
        .on_click(cx.listener(|g, _, _, cx| pause(g, cx)))
        .absolute()
        .left(px(hand.x - 5.))
        .top(px(top))
        .w(px(10.))
        .h(px(height))
        .rounded(px(4.))
        .into_any_element()
}

fn hover(g: &mut Gallery, on: bool, hot: Hot, cx: &mut Context<Gallery>) {
    if on {
        if g.agent_timing.hot != Some(hot) {
            g.agent_timing.tip = g.agent_timing.tip.wrapping_add(1);
        }
        g.agent_timing.hot = Some(hot);
    } else if g.agent_timing.hot == Some(hot) {
        g.agent_timing.hot = None;
    }
    cx.notify();
}

fn hand_dot(
    play: u32,
    index: usize,
    clean: bool,
    x: f32,
    y: f32,
    color: u32,
    fade: f32,
) -> AnyElement {
    let (inner, spread, fill, ring) = if clean {
        (3.75, 1.25, hue(WHITE), hue(color))
    } else {
        (3.5, 1.5, hue(color), hue(WHITE))
    };
    div()
        .absolute()
        .left(px(x - inner / 2.))
        .top(px(y - inner / 2.))
        .size(px(inner))
        .rounded_full()
        .bg(fill)
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), ring).spread_radius(px(spread))
        ])
        .with_animation(
            format!("at-hdot-{play}-{index}"),
            Animation::new(Duration::from_millis(200)).with_easing(ease_css),
            move |el, t| el.opacity(t * fade),
        )
        .into_any_element()
}

fn now_line(clean: bool, x: f32) -> AnyElement {
    let width = if clean { 1. } else { 1.5 };
    let height = plot_h() + 6.;
    let mut line = div()
        .absolute()
        .left(px(x - width / 2.))
        .top(px(0.))
        .w(px(width))
        .h(px(height))
        .flex()
        .flex_col();
    if clean {
        let end = mix(BLUE, 0x00000000, 0.6);
        line = line
            .child(
                div()
                    .w(px(width))
                    .h(px(24.))
                    .flex_shrink_0()
                    .bg(linear_gradient(
                        180.,
                        LinearColorStop {
                            color: hue(0x00000000),
                            percentage: 0.,
                        },
                        LinearColorStop {
                            color: end,
                            percentage: 1.,
                        },
                    )),
            )
            .child(div().w(px(width)).h(px((height - 24.).max(0.))).bg(end));
    } else {
        line = line.bg(hue(BLUE));
    }
    line.into_any_element()
}

fn axis(scene: &Diagram, clean: bool) -> AnyElement {
    let size = if clean { 11. } else { 11.5 };
    let mut row = div()
        .relative()
        .h(px(26.))
        .w(px(scene.plot))
        .font_features(nums());
    for tick in &scene.ticks {
        let label = clock_text(*tick);
        let w = text_w(&label, size);
        let x = scene.x(*tick);
        let left = if *tick == 0. {
            x
        } else if x > scene.plot - 24. {
            x - w
        } else {
            x - w / 2.
        };
        let hide = scene.now.is_some_and(|now| (x - scene.x(now)).abs() < 34.);
        row = row.child(
            div()
                .absolute()
                .left(px(left))
                .top(px(6.))
                .text_size(px(size))
                .line_height(px(16.))
                .text_color(hue(FAINT))
                .whitespace_nowrap()
                .opacity(if hide { 0. } else { 1. })
                .child(label),
        );
    }
    if let Some(now) = scene.now {
        row = row.child(now_pill(clean, scene.x(now), clock_text(now)));
    }
    row.into_any_element()
}

fn now_pill(clean: bool, x: f32, label: String) -> AnyElement {
    let (h, pad, radius, size, weight, bg, fg) = if clean {
        (
            18.,
            6.,
            5.,
            11.,
            FontWeight::MEDIUM,
            mix(BLUE, WHITE, 0.12),
            hue(BRAND),
        )
    } else {
        (
            20.,
            8.,
            999.,
            11.5,
            FontWeight::SEMIBOLD,
            hue(BLUE),
            hue(WHITE),
        )
    };
    let w = text_w(&label, size) + pad * 2.;
    div()
        .absolute()
        .left(px(x - w / 2.))
        .top(px(5.))
        .h(px(h))
        .px(px(pad))
        .rounded(px(radius))
        .bg(bg)
        .text_size(px(size))
        .line_height(px(h))
        .font_weight(weight)
        .text_color(fg)
        .font_features(nums())
        .whitespace_nowrap()
        .child(label)
        .into_any_element()
}

fn tooltip(state: &AgentTimingState, scene: &Diagram, clean: bool) -> Option<AnyElement> {
    match state.hot? {
        Hot::Seg(index) => {
            let seg = scene.segs.iter().find(|seg| seg.index == index)?;
            Some(seg_tip(state.tip, scene, clean, seg))
        }
        Hot::Hand(index) => {
            let hand = scene.hands.iter().find(|hand| hand.index == index)?;
            Some(hand_tip(state.tip, scene, clean, hand))
        }
    }
}

fn seg_tip(token: u32, scene: &Diagram, clean: bool, seg: &SegView) -> AnyElement {
    let name_size = if clean { 12.5 } else { 13.5 };
    let pill_size = if clean { 11. } else { 12. };
    let label_size = if clean { 12. } else { 13. };
    let meta_size = if clean { 11.5 } else { 12.5 };
    let pill = seg.phase.name();
    let pill_w = text_w(pill, pill_size) + if clean { 12. } else { 16. };
    let head_w = 16. + 6. + text_w(NAMES[seg.who], name_size) + 6. + pill_w;
    let end_label = if seg.end.is_none() {
        "now".to_string()
    } else {
        clock_text(seg.end.unwrap())
    };
    let span = if seg.end.is_none() {
        format!("{} so far", dur_text((seg.moment - seg.start).max(0.)))
    } else {
        dur_text((seg.end.unwrap() - seg.start).max(0.))
    };
    let meta = format!("{} – {} · {}", clock_text(seg.start), end_label, span);
    let (bg, fg) = if seg.phase == Phase::Waiting {
        (mix(AMBER, WHITE, 0.14), hue(AMBER))
    } else {
        (
            mix(actor_color(seg.who), WHITE, 0.11),
            mix(actor_color(seg.who), STRONG, 0.72),
        )
    };
    let head = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w(px(0.))
        .child(mark(seg.who, actor_color(seg.who), false, 0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(NAMES[seg.who]),
        )
        .child(state_pill(clean, pill, bg, fg));
    let anchor = (seg.geom.x0 + seg.geom.x1) / 2.;
    finish_tip(
        token,
        scene,
        clean,
        anchor,
        seg.geom.y - 4.,
        seg.geom.base,
        head_w,
        seg.label,
        label_size,
        &meta,
        meta_size,
        head.into_any_element(),
    )
}

fn hand_tip(token: u32, scene: &Diagram, clean: bool, hand: &HandView) -> AnyElement {
    let name_size = if clean { 12.5 } else { 13.5 };
    let label_size = if clean { 12. } else { 13. };
    let meta_size = if clean { 11.5 } else { 12.5 };
    let head_w = text_w(NAMES[hand.from], name_size)
        + 6.
        + text_w("→", name_size)
        + 6.
        + text_w(NAMES[hand.to], name_size);
    let meta = format!("Handed over at {}", clock_text(hand.at));
    let head = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w(px(0.))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(NAMES[hand.from]),
        )
        .child(
            div()
                .flex_shrink_0()
                .font_weight(FontWeight::NORMAL)
                .text_color(hue(MUTED))
                .child("→"),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(NAMES[hand.to]),
        );
    let above = hand.y0.min(hand.y1) - 32.;
    let below = hand.y0.max(hand.y1);
    finish_tip(
        token,
        scene,
        clean,
        hand.x,
        above,
        below,
        head_w,
        hand.label,
        label_size,
        &meta,
        meta_size,
        head.into_any_element(),
    )
}

fn state_pill(clean: bool, text: &str, bg: Hsla, fg: Hsla) -> AnyElement {
    let (h, pad, radius, size, weight) = if clean {
        (18., 6., 4., 11., FontWeight::MEDIUM)
    } else {
        (20., 8., 999., 12., FontWeight::SEMIBOLD)
    };
    div()
        .flex_shrink_0()
        .h(px(h))
        .px(px(pad))
        .rounded(px(radius))
        .bg(bg)
        .text_size(px(size))
        .line_height(px(h))
        .font_weight(weight)
        .text_color(fg)
        .whitespace_nowrap()
        .child(text.to_string())
        .into_any_element()
}

fn finish_tip(
    token: u32,
    scene: &Diagram,
    clean: bool,
    anchor_x: f32,
    above: f32,
    below: f32,
    head_w: f32,
    label: &str,
    label_size: f32,
    meta: &str,
    meta_size: f32,
    head: AnyElement,
) -> AnyElement {
    let pad_x = if clean { 24. } else { 28. };
    let content = head_w
        .max(text_w(meta, meta_size))
        .max(text_w(label, label_size));
    let width = (content + pad_x).clamp(170., 270.);
    let inner = (width - pad_x).max(1.);
    let lines = if label.is_empty() {
        0
    } else {
        ((text_w(label, label_size) / inner).ceil() as i32).clamp(1, 3)
    };
    let head_h = if clean { 17. } else { 19. };
    let label_h = if clean { 16. } else { 18. };
    let meta_h = if clean { 15. } else { 17. };
    let pad_y = if clean { 19. } else { 21. };
    let gaps = if lines > 0 { 6. } else { 3. };
    let height = pad_y + head_h + gaps + lines as f32 * label_h + meta_h;
    let top = if below + 8. + height <= plot_h() + 30. {
        below + 8.
    } else {
        above - height - 8.
    };
    let origin_x = if clean { 136. } else { 140. };
    let left = (anchor_x - width / 2.).clamp(4. - origin_x, scene.plot - width);
    let label_text = label.to_string();
    let meta_text = meta.to_string();
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(3.))
        .w(px(width))
        .pt(px(if clean { 9. } else { 10. }))
        .pr(px(if clean { 12. } else { 14. }))
        .pb(px(if clean { 10. } else { 11. }))
        .pl(px(if clean { 12. } else { 14. }))
        .rounded(px(if clean { 10. } else { 14. }))
        .bg(hue(WHITE))
        .shadow(pop_shadow())
        .text_size(px(if clean { 12.5 } else { 13.5 }))
        .line_height(px(if clean { 17. } else { 19. }))
        .font_weight(if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        })
        .text_color(hue(INK))
        .child(head);
    if lines > 0 {
        body = body.child(
            div()
                .max_h(px(label_h * 3.))
                .overflow_hidden()
                .text_size(px(label_size))
                .line_height(px(label_h))
                .font_weight(FontWeight::NORMAL)
                .text_color(hue(TEXT))
                .child(label_text),
        );
    }
    body = body.child(
        div()
            .text_size(px(meta_size))
            .line_height(px(meta_h))
            .font_weight(FontWeight::NORMAL)
            .text_color(hue(MUTED))
            .font_features(nums())
            .child(meta_text),
    );
    body.absolute()
        .with_animation(
            format!("at-tip-{token}"),
            Animation::new(Duration::from_millis(160)).with_easing(ease_draw),
            move |el, t| el.left(px(left)).top(px(top + 3. * (1. - t))).opacity(t),
        )
        .into_any_element()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn text_w(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|ch| {
            if ch.is_ascii_digit() {
                size * 0.62
            } else if ch.is_ascii_uppercase() || ch == '#' {
                size * 0.72
            } else if ch == ' ' {
                size * 0.33
            } else if matches!(ch, ':' | '.' | '\'' | ',') {
                size * 0.32
            } else if matches!(ch, '·' | '–' | '-' | '→') {
                size * 0.55
            } else {
                size * 0.58
            }
        })
        .sum()
}

fn clock_text(seconds: f32) -> String {
    let total = seconds.max(0.).round() as i32;
    let hours = total / 3600;
    let mins = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours}:{mins:02}:{secs:02}")
    } else {
        format!("{mins}:{secs:02}")
    }
}

fn dur_text(seconds: f32) -> String {
    let seconds = seconds.max(0.);
    if seconds < 10. {
        let raw = format!("{seconds:.1}");
        let trimmed = raw.strip_suffix(".0").unwrap_or(raw.as_str());
        format!("{trimmed}s")
    } else if seconds < 60. {
        format!("{}s", seconds.round() as i32)
    } else if seconds < 3600. {
        let mins = (seconds / 60.).floor() as i32;
        let secs = (seconds % 60.).round() as i32;
        format!("{mins}m {secs:02}s")
    } else {
        let hours = (seconds / 3600.).floor() as i32;
        let mins = ((seconds % 3600.) / 60.).floor() as i32;
        format!("{hours}h {mins:02}m")
    }
}

fn card_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
            .blur_radius(px(1.))
            .spread_radius(px(-1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
    ]
}

fn pop_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(8.), hue(0x0000001f))
            .blur_radius(px(20.))
            .spread_radius(px(-8.)),
        BoxShadow::new(px(0.), px(2.), hue(0x0000000d))
            .blur_radius(px(6.))
            .spread_radius(px(-2.)),
    ]
}
