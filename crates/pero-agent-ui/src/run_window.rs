//! Run Window: when an agent may run, on a time ruler with pixel mark and now line.
//!
//! Gallery field `run_window` (`RunWindowState`):
//! - `start`, `end`: mutated by dragging the block (`run-window-block` move),
//!   the start grip (`run-window-grip-start`), or the end grip (`run-window-grip-end`);
//!   pointer session lives in `drag` until mouse up on the track.
//! - `phase_ms`: advanced by `tick()` only (demo clock and motion).
//! Open (`run-window-open`) matches the preview: no state change.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;

const TITLE: &str = "Nightly reindex";
const LABEL: &str = "Reindex search";
const AGENT_ID: &str = "indexer";
const AGENT_NAME: &str = "Indexer";
const RANGE_START: i32 = 510;
const RANGE_END: i32 = 690;
const STEP: i32 = 5;
const BASE_NOW: f32 = 520.0;
const CYCLE_MS: f32 = 20_000.0;
const CARD_W: f32 = 560.;
const TICK_STEP: i32 = 15;
const PIXEL_MS: [u32; 9] = [0, 120, 240, 120, 240, 360, 240, 360, 480];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RunPhase {
    Ahead,
    Running,
    Done,
}

#[derive(Clone, Copy)]
pub(super) enum DragKind {
    Move,
    Start,
    End,
}

#[derive(Clone, Copy)]
pub(super) struct DragSession {
    pub kind: DragKind,
    pub origin_x: f32,
    pub start: i32,
    pub end: i32,
}

pub(super) struct RunWindowState {
    pub start: i32,
    pub end: i32,
    pub phase_ms: f32,
    pub drag: Option<DragSession>,
}

impl RunWindowState {
    pub(super) fn new() -> Self {
        Self {
            start: 540,
            end: 600,
            phase_ms: 0.0,
            drag: None,
        }
    }

    pub(super) fn tick(&mut self) {
        self.phase_ms = (self.phase_ms + 50.0) % CYCLE_MS;
    }

    fn now(&self) -> f32 {
        BASE_NOW + (self.phase_ms / CYCLE_MS) * 100.0
    }

    fn span(&self) -> i32 {
        self.end - self.start
    }

    fn phase(&self) -> RunPhase {
        let now = self.now();
        if now < self.start as f32 {
            RunPhase::Ahead
        } else if now < self.end as f32 {
            RunPhase::Running
        } else {
            RunPhase::Done
        }
    }
}

fn commit_drag(session: DragSession, delta_px: f32, track: f32, start: &mut i32, end: &mut i32) {
    let min_span = STEP * 2;
    let span = session.end - session.start;
    let delta = ((delta_px / track * range_len() as f32) / STEP as f32).round() as i32 * STEP;
    match session.kind {
        DragKind::Move => {
            let next = (session.start + delta).clamp(RANGE_START, RANGE_END - span);
            *start = next;
            *end = next + span;
        }
        DragKind::Start => {
            *start = (session.start + delta).clamp(RANGE_START, session.end - min_span);
            *end = session.end;
        }
        DragKind::End => {
            *start = session.start;
            *end = (session.end + delta).clamp(session.start + min_span, RANGE_END);
        }
    }
}

struct Tokens {
    frame: Hsla,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    rail: Hsla,
    tick: Hsla,
    pink: Hsla,
    icon: Hsla,
    from: Hsla,
    to: Hsla,
    ahead: Hsla,
    frame_pad: f32,
    body: f32,
    frame_radius: f32,
    panel_radius: f32,
    btn_radius: f32,
    title_weight: FontWeight,
    card_shadow: Vec<BoxShadow>,
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn frame_pad_of(look: Look) -> f32 {
    if look == Look::Clean {
        2.
    } else {
        4.
    }
}

/// Panel content width: card minus frame padding and the 18px panel padding on each side.
fn track_w(frame_pad: f32) -> f32 {
    CARD_W - frame_pad * 2. - 36.
}

fn tokens(look: Look) -> Tokens {
    if look == Look::Clean {
        Tokens {
            frame: hue(0x00000005),
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            rail: hue(0x00000008),
            tick: hue(0x0000001a),
            pink: hue(0xee3e9eff),
            icon: hue(0xf04438ff),
            from: hue(0xee3e9eff),
            to: hue(0xf04438ff),
            ahead: hue(0xffffff6b),
            frame_pad: frame_pad_of(Look::Clean),
            body: 13.,
            frame_radius: 12.,
            panel_radius: 10.,
            btn_radius: 6.,
            title_weight: FontWeight::MEDIUM,
            card_shadow: vec![
                BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
                BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                    .blur_radius(px(1.))
                    .spread_radius(px(-1.)),
                BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
            ],
        }
    } else {
        Tokens {
            frame: hue(0xf0f0f0ff),
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            line: hue(0xecececff),
            rail: hue(0x00000008),
            tick: hue(0x0000001a),
            pink: hue(0xee3e9eff),
            icon: hue(0xf04438ff),
            from: hue(0xee3e9eff),
            to: hue(0xf04438ff),
            ahead: hue(0xffffff6b),
            frame_pad: frame_pad_of(Look::Default),
            body: 14.,
            frame_radius: 16.,
            panel_radius: 12.,
            btn_radius: 999.,
            title_weight: FontWeight::SEMIBOLD,
            card_shadow: vec![
                BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
                BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
            ],
        }
    }
}

fn range_len() -> i32 {
    RANGE_END - RANGE_START
}

fn pct(minute: i32) -> f32 {
    (minute - RANGE_START) as f32 / range_len() as f32 * 100.0
}

fn format_clock(minute: i32) -> String {
    let t = ((minute % 1440) + 1440) % 1440;
    format!("{:02}:{:02}", t / 60, t % 60)
}

fn format_len(minutes: i32) -> String {
    if minutes < 60 {
        format!("{minutes}m")
    } else {
        format!("{}h {:02}m", minutes / 60, minutes % 60)
    }
}

fn pixel_pattern(id: &str) -> [bool; 9] {
    let mut hash = 0u32;
    for byte in id.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
    }
    for attempt in 0..64 {
        let n = (hash >> (attempt % 26)) & 63;
        let mut bits = [false; 9];
        let mut idx = 0;
        for i in 0..3 {
            let a = (n >> (i * 2)) & 1 == 1;
            let b = (n >> (i * 2 + 1)) & 1 == 1;
            for on in [a, b, a] {
                if idx < 9 {
                    bits[idx] = on;
                    idx += 1;
                }
            }
        }
        if bits.iter().filter(|&&on| on).count() >= 5 {
            return bits;
        }
        hash = hash.wrapping_mul(1103515245).wrapping_add(12345);
    }
    [true, false, true, false, true, false, true, false, true]
}

fn status_text(state: &RunWindowState, phase: RunPhase) -> String {
    let now = state.now();
    match phase {
        RunPhase::Ahead => format!(
            "Starts in {}",
            format_len((state.start as f32 - now).round() as i32)
        ),
        RunPhase::Running => format!(
            "Running · {} left",
            format_len((state.end as f32 - now).round() as i32)
        ),
        RunPhase::Done => "Done".into(),
    }
}

pub(super) fn run_window_view(
    state: &RunWindowState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let tok = tokens(look);
    let phase = state.phase();
    let now = state.now();
    let busy = phase == RunPhase::Running && now >= state.start as f32 && now < state.end as f32;
    let pattern = pixel_pattern(AGENT_ID);
    let width = track_w(tok.frame_pad);
    let a_pct = pct(state.start);
    let b_pct = pct(state.end);
    let block_w = (b_pct - a_pct) / 100.0 * width;
    let block_l = a_pct / 100.0 * width;
    let cut = if phase == RunPhase::Running {
        ((now - state.start as f32) / state.span() as f32).clamp(0., 1.)
    } else if phase == RunPhase::Done {
        1.0
    } else {
        0.0
    };
    let status = status_text(state, phase);
    let status_el = div()
        .id(format!("run-window-status-{phase:?}"))
        .flex_shrink_0()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(if phase == RunPhase::Running {
            tok.pink
        } else {
            tok.muted
        })
        .with_animation(
            "run-window-status-in",
            Animation::new(Duration::from_millis(220)),
            |el, t| {
                let eased = 1.0 - (1.0 - t).powi(3);
                el.opacity(eased)
            },
        )
        .child(status);

    div()
        .w(px(CARD_W))
        .p(px(tok.frame_pad))
        .rounded(px(tok.frame_radius))
        .bg(tok.frame)
        .when(look == Look::Clean, |el| {
            el.shadow(vec![BoxShadow::new(px(0.), px(0.), tok.line)
                .spread_radius(px(0.5))
                .inset()])
        })
        .font_family("Inter")
        .text_size(px(tok.body))
        .line_height(px(20.))
        .text_color(tok.text)
        .child(head(&tok, cx))
        .child(panel(
            state, &tok, phase, busy, &pattern, block_l, block_w, cut, now, status_el, cx,
        ))
        .into_any_element()
}

fn head(tok: &Tokens, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .h(px(48.))
        .px(px(12.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(28.))
                .rounded(px(8.))
                .bg(tok.card)
                .shadow(tok.card_shadow.clone())
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(16.))
                .line_height(px(28.))
                .text_color(tok.icon)
                .child("▦"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(14.))
                .line_height(px(48.))
                .font_weight(tok.title_weight)
                .text_color(tok.strong)
                .text_ellipsis()
                .child(TITLE),
        )
        .child(
            div()
                .id("run-window-open")
                .h(px(28.))
                .pl(px(10.))
                .pr(px(8.))
                .rounded(px(tok.btn_radius))
                .bg(tok.card)
                .shadow(tok.card_shadow.clone())
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(13.))
                .line_height(px(28.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tok.strong)
                .cursor_pointer()
                .on_click(cx.listener(|_, _, _, cx| cx.notify()))
                .child("Open")
                .child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(28.))
                        .text_color(tok.muted)
                        .child("→"),
                ),
        )
}

fn panel(
    state: &RunWindowState,
    tok: &Tokens,
    phase: RunPhase,
    busy: bool,
    pattern: &[bool; 9],
    block_l: f32,
    block_w: f32,
    cut: f32,
    now: f32,
    status_el: impl IntoElement,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    div()
        .h(px(150.))
        .px(px(18.))
        .rounded(px(tok.panel_radius))
        .bg(tok.card)
        .shadow(tok.card_shadow.clone())
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(6.))
        .child(times_row(state, tok))
        .child(track(
            state, tok, phase, busy, pattern, block_l, block_w, cut, now, cx,
        ))
        .child(foot(state, tok, status_el))
}

fn times_row(state: &RunWindowState, tok: &Tokens) -> impl IntoElement {
    let width = track_w(tok.frame_pad);
    let span = range_len();
    let narrow = state.span() < (span as f32 * 0.16) as i32;
    let margin = (span as f32 * 0.12) as i32;
    let mut cells: Vec<AnyElement> = Vec::new();
    let hide_start_edge = state.start - RANGE_START < margin;
    let hide_end_edge = RANGE_END - state.end < margin;
    if !hide_start_edge {
        cells.push(time_label(
            pct(RANGE_START),
            format_clock(RANGE_START),
            false,
            "start",
            tok,
            width,
        ));
    }
    if narrow {
        let mid = (state.start + state.end) / 2;
        cells.push(time_label(
            pct(mid),
            format!("{}–{}", format_clock(state.start), format_clock(state.end)),
            true,
            edge_align(mid),
            tok,
            width,
        ));
    } else {
        cells.push(time_label(
            pct(state.start),
            format_clock(state.start),
            true,
            edge_align(state.start),
            tok,
            width,
        ));
        cells.push(time_label(
            pct(state.end),
            format_clock(state.end),
            true,
            edge_align(state.end),
            tok,
            width,
        ));
    }
    if !(hide_end_edge
        || narrow && RANGE_END - (state.start + state.end) / 2 < (span as f32 * 0.2) as i32)
    {
        cells.push(time_label(
            pct(RANGE_END),
            format_clock(RANGE_END),
            false,
            "end",
            tok,
            width,
        ));
    }
    div().relative().h(px(26.)).children(cells)
}

fn time_label(
    x_pct: f32,
    text: String,
    strong: bool,
    edge: &str,
    tok: &Tokens,
    width: f32,
) -> AnyElement {
    let x = x_pct / 100.0 * width;
    let w = estimate_text(&text);
    let left = match edge {
        "start" => x,
        "end" => x - w,
        _ => x - w / 2.,
    };
    let tick_left = match edge {
        "start" => 0.,
        "end" => w - 1.,
        _ => w / 2.,
    };
    div()
        .absolute()
        .top(px(0.))
        .left(px(left.max(0.)))
        .pb(px(8.))
        .text_size(px(11.))
        .line_height(px(14.))
        .text_color(if strong { tok.ink } else { tok.muted })
        .font_weight(if strong {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .child(text)
        .child(
            div()
                .absolute()
                .bottom(px(0.))
                .left(px(tick_left))
                .w(px(1.))
                .h(px(5.))
                .bg(if strong { tok.ink } else { tok.faint }),
        )
        .into_any_element()
}

fn edge_align(minute: i32) -> &'static str {
    let j = pct(minute);
    if j < 6.0 {
        "start"
    } else if j > 94.0 {
        "end"
    } else {
        "mid"
    }
}

fn estimate_text(text: &str) -> f32 {
    text.len() as f32 * 6.2
}

fn track(
    state: &RunWindowState,
    tok: &Tokens,
    phase: RunPhase,
    busy: bool,
    pattern: &[bool; 9],
    block_l: f32,
    block_w: f32,
    cut: f32,
    now: f32,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let width = track_w(tok.frame_pad);
    let mut minors = Vec::new();
    let mut tick = ((RANGE_START + TICK_STEP - 1) / TICK_STEP) * TICK_STEP;
    while tick <= RANGE_END {
        let hour = tick % 60 == 0;
        let x = pct(tick) / 100.0 * width;
        minors.push(
            div()
                .absolute()
                .left(px(x))
                .top(px(if hour { 10. } else { 13. }))
                .w(px(1.))
                .h(px(if hour { 18. } else { 12. }))
                .bg(tok.tick),
        );
        tick += TICK_STEP;
    }

    let now_x = pct(now.round() as i32) / 100.0 * width;
    let show_now = now >= RANGE_START as f32 && now <= RANGE_END as f32;

    div()
        .id("run-window-track")
        .relative()
        .h(px(38.))
        .rounded(px(8.))
        .child(
            div().absolute().inset_0().rounded(px(8.)).child(
                div()
                    .absolute()
                    .left(px(width * 0.08))
                    .right(px(width * 0.08))
                    .top(px(0.))
                    .bottom(px(0.))
                    .bg(tok.rail),
            ),
        )
        .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
            let Some(session) = this.run_window.drag else {
                return;
            };
            let delta_px = f32::from(event.position.x) - session.origin_x;
            commit_drag(
                session,
                delta_px,
                track_w(frame_pad_of(this.look)),
                &mut this.run_window.start,
                &mut this.run_window.end,
            );
            cx.notify();
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _: &MouseUpEvent, _, cx| {
                this.run_window.drag = None;
                cx.notify();
            }),
        )
        .children(minors)
        .child(window_block(
            state, tok, phase, busy, pattern, block_l, block_w, cut, cx,
        ))
        .when(show_now, |el| {
            el.child(
                div()
                    .absolute()
                    .left(px(now_x - 0.75))
                    .top(px(-4.))
                    .bottom(px(-4.))
                    .w(px(1.5))
                    .rounded(px(1.))
                    .bg(tok.ink),
            )
        })
}

fn window_block(
    state: &RunWindowState,
    tok: &Tokens,
    phase: RunPhase,
    busy: bool,
    pattern: &[bool; 9],
    block_l: f32,
    block_w: f32,
    cut: f32,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let done = phase == RunPhase::Done;
    let fill = div()
        .absolute()
        .inset_0()
        .rounded(px(7.))
        .overflow_hidden()
        .bg(linear_gradient(
            90.,
            LinearColorStop {
                color: tok.from,
                percentage: 0.,
            },
            LinearColorStop {
                color: tok.to,
                percentage: 1.,
            },
        ))
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f))
                .spread_radius(px(0.5))
                .inset(),
            BoxShadow::new(px(0.), px(4.), tok.to.alpha(0.7))
                .blur_radius(px(14.))
                .spread_radius(px(-6.)),
        ])
        .opacity(if done { 0.75 } else { 1. })
        .when(phase == RunPhase::Running, |el| {
            el.child(
                div()
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .left(px(block_w * cut))
                    .right(px(0.))
                    .bg(tok.ahead),
            )
            .child(sweep_overlay(state.phase_ms))
        });

    div()
        .id("run-window-block")
        .group("run-window-block")
        .absolute()
        .top(px(2.))
        .bottom(px(2.))
        .left(px(block_l))
        .w(px(block_w.max(4.)))
        .rounded(px(7.))
        .cursor(CursorStyle::OpenHand)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.run_window.drag = Some(DragSession {
                    kind: DragKind::Move,
                    origin_x: f32::from(event.position.x),
                    start: this.run_window.start,
                    end: this.run_window.end,
                });
                cx.notify();
            }),
        )
        .child(fill)
        .child(who_bar(pattern, busy, block_w))
        .child(grip("run-window-grip-start", true, cx))
        .child(grip("run-window-grip-end", false, cx))
}

fn sweep_overlay(phase_ms: f32) -> impl IntoElement {
    let sweep = (phase_ms % 2000.0) / 2000.0;
    let x = (1.2 - sweep * 2.4) * 100.0;
    div()
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .left(px(x))
        .w(px(48.))
        .bg(linear_gradient(
            100.,
            LinearColorStop {
                color: hue(0xffffff00),
                percentage: 0.3,
            },
            LinearColorStop {
                color: hue(0xffffff80),
                percentage: 0.5,
            },
        ))
        .opacity(0.7)
}

fn pixel_dot(index: usize, on: bool, busy: bool) -> AnyElement {
    if !on {
        return div().size(px(2.5)).into_any_element();
    }
    if busy {
        let delay = PIXEL_MS[index] as f32 / 1200.0;
        div()
            .size(px(2.5))
            .rounded(px(0.6))
            .bg(hue(0xffffffff))
            .with_animation(
                format!("run-window-pixel-{index}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |dot, t| {
                    let wave = ((t + delay) * std::f32::consts::TAU).sin();
                    dot.opacity((0.625 + 0.375 * wave).clamp(0.25, 1.))
                },
            )
            .into_any_element()
    } else {
        div()
            .size(px(2.5))
            .rounded(px(0.6))
            .bg(hue(0xffffffff))
            .into_any_element()
    }
}

fn who_bar(pattern: &[bool; 9], busy: bool, block_w: f32) -> impl IntoElement {
    let mut rows = Vec::new();
    for row in 0..3 {
        let mut cols = Vec::new();
        for col in 0..3 {
            let index = row * 3 + col;
            cols.push(pixel_dot(index, pattern[index], busy));
        }
        rows.push(div().flex().gap(px(1.)).children(cols).into_any_element());
    }
    div()
        .absolute()
        .left(px(14.))
        .right(px(22.))
        .top(px(0.))
        .bottom(px(0.))
        .flex()
        .items_center()
        .gap(px(7.))
        .overflow_hidden()
        .child(
            div()
                .size(px(12.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(div().flex().flex_col().gap(px(1.)).children(rows)),
        )
        .when(block_w > 80., |el| {
            el.child(
                div()
                    .min_w_0()
                    .flex_1()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px(34.))
                    .text_color(hue(0xffffffff))
                    .text_ellipsis()
                    .child(AGENT_NAME),
            )
        })
}

fn grip(id: &'static str, start: bool, cx: &mut Context<Gallery>) -> impl IntoElement {
    let kind = if start {
        DragKind::Start
    } else {
        DragKind::End
    };
    div()
        .id(id)
        .absolute()
        .top(px(4.))
        .map(|el| {
            if start {
                el.left(px(2.))
            } else {
                el.right(px(2.))
            }
        })
        .w(px(14.))
        .h(px(26.))
        .rounded(px(4.))
        .cursor(CursorStyle::ResizeLeftRight)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                this.run_window.drag = Some(DragSession {
                    kind,
                    origin_x: f32::from(event.position.x),
                    start: this.run_window.start,
                    end: this.run_window.end,
                });
                cx.notify();
            }),
        )
        .child({
            let bar = div()
                .absolute()
                .top(px(5.))
                .bottom(px(5.))
                .left(px(5.5))
                .w(px(3.))
                .rounded(px(2.))
                .bg(hue(0xffffffff))
                .shadow(vec![
                    BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
                    BoxShadow::new(px(0.), px(1.), hue(0x00000026)).blur_radius(px(2.)),
                ]);
            if start {
                bar.opacity(0.)
                    .group_hover("run-window-block", |el| el.opacity(0.85))
            } else {
                bar
            }
        })
}

fn foot(state: &RunWindowState, tok: &Tokens, status_el: impl IntoElement) -> impl IntoElement {
    div()
        .mt(px(4.))
        .flex()
        .items_center()
        .gap(px(12.))
        .min_w_0()
        .text_size(px(12.))
        .line_height(px(16.))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .gap(px(0.))
                .text_ellipsis()
                .child(div().text_color(tok.ink).child(LABEL))
                .child(div().text_color(tok.faint).child(" · "))
                .child(div().text_color(tok.muted).child(format_len(state.span()))),
        )
        .child(status_el)
}
