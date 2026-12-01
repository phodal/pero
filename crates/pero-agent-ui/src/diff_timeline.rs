//! Diff Timeline — a pull request filling in on a clock.
//!
//! The gallery calls `tick` every 50ms. The run waits 600ms, then plays at
//! 18× until 3:46 and holds through 5:07 before the 600ms restart. A pointer
//! or key on the chart finishes the run and scrubs it. Any other click pauses
//! in place.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::diff_timeline_draw::{
    clean_shadow, clock_text, cumul, ease_css, ease_out, ease_soft, file_icon, file_kind, file_sum,
    glow_ease, grouped, hue, kind_color, last_file, mark_bits, minus, nums, paint_series, panel,
    pin_color, pixel_ease, plus, pop_shadow, round_u, sample, sample_at, signed, skin, split_path,
    tip_left, totals, visible, x_at, y_at, ADD, ADD_BG, ADD_INK, CARD, CHART_H, DEL, DEL_BG, DEL_INK,
    DURATION, EDITS, FILES, Ink, Line, PIECE_ADD, PIECE_DEL, Skin,
};
use super::gallery::Gallery;
use crate::look::Look;

const CAP: f32 = 226.;
const LOOP_AT: f32 = 307.;
const STEP: f32 = 0.05;
const SPEED: f32 = 18.;
const MAX_LINES: f32 = 91.;
const PHASE: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

#[derive(Clone, Copy)]
struct Bar {
    epoch: u16,
    from: f32,
    to: f32,
}

struct Origin {
    x: AtomicU32,
    y: AtomicU32,
    w: AtomicU32,
}

impl Origin {
    fn new() -> Arc<Self> {
        Arc::new(Self { x: AtomicU32::new(0), y: AtomicU32::new(0), w: AtomicU32::new(0) })
    }

    fn set(&self, x: f32, y: f32, w: f32) {
        self.x.store(x.to_bits(), Ordering::Relaxed);
        self.y.store(y.to_bits(), Ordering::Relaxed);
        self.w.store(w.to_bits(), Ordering::Relaxed);
    }

    fn get(&self) -> (f32, f32, f32) {
        (
            f32::from_bits(self.x.load(Ordering::Relaxed)),
            f32::from_bits(self.y.load(Ordering::Relaxed)),
            f32::from_bits(self.w.load(Ordering::Relaxed)),
        )
    }
}

pub(super) struct DiffTimelineState {
    pub(super) auto: bool,
    elapsed: f32,
    raw: f32,
    wait: f32,
    edit: Option<u16>,
    edit_from: Option<u16>,
    guide_epoch: u16,
    hover: Option<u8>,
    bars: [Bar; 7],
    wash_from: f32,
    wash_to: f32,
    wash_epoch: u16,
    wash_on: bool,
    wash_fade: bool,
    chart: Arc<Origin>,
}

impl DiffTimelineState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            elapsed: 0.,
            raw: 0.,
            wait: 0.6,
            edit: None,
            edit_from: None,
            guide_epoch: 0,
            hover: None,
            bars: [Bar { epoch: 0, from: 0., to: 0. }; 7],
            wash_from: 0.,
            wash_to: 0.,
            wash_epoch: 0,
            wash_on: false,
            wash_fade: false,
            chart: Origin::new(),
        };
        state.sync();
        state
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        if self.wait > 0. {
            if self.wait >= STEP {
                self.wait -= STEP;
                self.elapsed = 0.;
                self.sync();
                return;
            }
            let run = STEP - self.wait;
            self.wait = 0.;
            self.advance(run);
            return;
        }
        self.advance(STEP);
    }

    fn advance(&mut self, dt: f32) {
        self.raw += dt * SPEED;
        if self.raw >= LOOP_AT {
            let over = (self.raw - LOOP_AT) / SPEED;
            self.raw = 0.;
            self.wait = (0.6 - over).max(0.);
            self.elapsed = 0.;
        } else {
            self.elapsed = self.raw.min(CAP);
        }
        self.sync();
    }

    fn live(&self) -> bool {
        self.elapsed < CAP
    }

    fn take_over(&mut self) {
        self.auto = false;
        self.wait = 0.;
        if self.elapsed < CAP {
            self.raw = CAP;
            self.elapsed = CAP;
            self.sync();
        }
    }

    fn select(&mut self, next: Option<u16>) {
        if next == self.edit {
            return;
        }
        self.edit_from = if self.edit.is_none() { next } else { self.edit };
        self.edit = next;
        if next.is_some() {
            self.guide_epoch = self.guide_epoch.wrapping_add(1);
        }
    }

    fn scrub(&mut self, local_x: f32, width: f32) {
        // The chart picks among edits already on screen, then the run finishes.
        // Read that set before finishing.
        let shown = visible(self.elapsed);
        self.take_over();
        if width < 1. || shown == 0 {
            return;
        }
        let time = (local_x / width).clamp(0., 1.) * DURATION;
        let mut best = 0u16;
        let mut best_d = f32::MAX;
        for (i, edit) in EDITS.iter().take(shown).enumerate() {
            let d = (edit.at - time).abs();
            if d < best_d {
                best_d = d;
                best = i as u16;
            }
        }
        self.select(Some(best));
    }

    fn on_key(&mut self, key: &str) -> bool {
        let shown = visible(self.elapsed);
        self.take_over();
        if shown == 0 {
            return false;
        }
        let last = shown - 1;
        let cur = self.edit.map(|i| i as usize);
        let next = match key {
            "right" => Some(cur.map(|i| (i + 1).min(last)).unwrap_or(last)),
            "left" => Some(cur.map(|i| i.saturating_sub(1)).unwrap_or(last)),
            "home" => Some(0),
            "end" => Some(last),
            "escape" => None,
            _ => return false,
        };
        self.select(next.map(|i| i as u16));
        true
    }

    fn sync(&mut self) {
        for i in 0..7 {
            let (seen, added, removed) = file_sum(i as u8, self.elapsed);
            if !seen {
                self.bars[i] = Bar { epoch: 0, from: 0., to: 0. };
                continue;
            }
            let target = (u32::from(added) + u32::from(removed)).max(1) as f32 / MAX_LINES;
            let bar = self.bars[i];
            if bar.epoch == 0 || (bar.to - target).abs() > 0.0001 {
                self.bars[i] = Bar {
                    from: if bar.epoch == 0 { 0. } else { bar.to },
                    to: target,
                    epoch: bar.epoch.wrapping_add(1),
                };
            }
        }
        let next = if self.live() { last_file(self.elapsed) } else { None };
        match next {
            Some(index) if !self.wash_on => {
                self.wash_on = true;
                self.wash_fade = true;
                self.wash_from = index;
                self.wash_to = index;
                self.wash_epoch = self.wash_epoch.wrapping_add(1);
            }
            Some(index) if (self.wash_to - index).abs() > 0.01 => {
                self.wash_fade = false;
                self.wash_from = self.wash_to;
                self.wash_to = index;
                self.wash_epoch = self.wash_epoch.wrapping_add(1);
            }
            None => self.wash_on = false,
            _ => {}
        }
    }
}

pub(super) fn diff_timeline_view(state: &DiffTimelineState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let skin = skin(look);
    let head = header(state, &skin);
    let plot = plot(state, &skin, cx);
    let list = file_list(state, &skin, cx);
    let foot = footer(state, &skin);
    let mut root = div()
        .id("diff-timeline")
        .w(px(560.))
        .flex()
        .flex_col()
        .flex_shrink_0()
        .font_family("Inter")
        .font_features(nums())
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(hue(skin.ink))
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _: &MouseDownEvent, _, cx| {
            g.diff_timeline.auto = false;
            cx.notify();
        }));
    root = if skin.clean {
        root.rounded(px(10.))
            .bg(hue(CARD))
            .shadow(clean_shadow())
            .child(head)
            .child(plot)
            .child(div().mt(px(2.)).mx(px(8.)).mb(px(8.)).child(list))
            .child(foot)
    } else {
        root.p(px(4.))
            .rounded(px(20.))
            .bg(hue(skin.tray))
            .child(panel().child(head).child(plot))
            .child(panel().mt(px(4.)).p(px(6.)).child(list))
            .child(foot)
    };
    root.into_any_element()
}

fn header(state: &DiffTimelineState, skin: &Skin) -> AnyElement {
    let (added, removed, files, _) = totals(state.elapsed);
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pt(px(skin.head_pt))
        .px(px(16.))
        .child(mark(state.live(), skin))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(title(skin))
                .child(status(state, skin)),
        )
        .child(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.))
                .text_size(px(skin.totals))
                .line_height(px(16.))
                .text_color(hue(skin.muted))
                .child(badge(plus(added), true, skin))
                .child(badge(minus(removed), false, skin))
                .child(
                    div()
                        .ml(px(2.))
                        .child(format!("across {files} {}", if files == 1 { "file" } else { "files" })),
                ),
        )
        .into_any_element()
}

fn title(skin: &Skin) -> AnyElement {
    div()
        .flex()
        .overflow_hidden()
        .text_size(px(skin.title))
        .line_height(px(skin.title_lh))
        .child(div().flex_shrink_0().font_weight(skin.weight).text_color(hue(skin.ink)).child("Frontend agent"))
        .child(div().flex_shrink_0().font_weight(FontWeight::NORMAL).text_color(hue(skin.muted)).child(" · PR #214"))
        .into_any_element()
}

fn status(state: &DiffTimelineState, skin: &Skin) -> AnyElement {
    let n = visible(state.elapsed);
    let mut row = div()
        .flex()
        .min_w_0()
        .overflow_hidden()
        .items_center()
        .text_size(px(skin.status))
        .line_height(px(skin.status_lh))
        .text_color(hue(skin.muted));
    row = if state.live() && n > 0 {
        row.child(div().flex_shrink_0().mr(px(skin.status * 0.3)).child("Editing"))
            .child(path_text(FILES[EDITS[n - 1].file as usize], skin.status, skin.status_lh, hue(skin.ink), hue(skin.faint), FontWeight::NORMAL))
    } else if n > 0 {
        let word = if n == 1 { "edit" } else { "edits" };
        row.child(format!("Done · {n} {word} in {}", clock_text(state.elapsed)))
    } else if state.live() {
        row.child("Waiting for the first edit…")
    } else {
        row.child("No edits")
    };
    row.into_any_element()
}

fn mark(live: bool, skin: &Skin) -> AnyElement {
    let bits = mark_bits();
    let color = hue(skin.mark);
    let mut grid = div().relative().size(px(16.));
    for i in 0..9 {
        let cell = div()
            .absolute()
            .left(px(2. + (i % 3) as f32 * 4.5))
            .top(px(2. + (i / 3) as f32 * 4.5))
            .size(px(3.))
            .rounded(px(0.75))
            .bg(color);
        let cell = if live {
            let delay = PHASE[i];
            cell.with_animation(
                format!("dtl-px-{i}"),
                Animation::new(Duration::from_millis(1200)).repeat().with_easing(pixel_ease(delay)),
                |el, t| el.opacity(t.clamp(0., 1.)),
            )
            .into_any_element()
        } else {
            cell.opacity(if bits[i] { 1. } else { 0. }).into_any_element()
        };
        grid = grid.child(cell);
    }
    div().w(px(16.)).h(px(32.)).flex().items_center().justify_center().flex_shrink_0().child(grid).into_any_element()
}

fn plot(state: &DiffTimelineState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let width = skin.chart;
    let origin = state.chart.clone();
    let [add, del, net] = sample(state.elapsed, width);
    let now = if state.live() && visible(state.elapsed) > 0 { Some(x_at(state.elapsed, width)) } else { None };
    let ink = Ink {
        line: hue(skin.line),
        hair: hue(skin.hair),
        faint: hue(skin.faint),
        add: hue(ADD),
        del: hue(DEL),
        add_fill: hue(skin.add_fill),
        del_fill: hue(skin.del_fill),
    };
    let mut main = div()
        .id("dtl-plot")
        .relative()
        .w(px(width))
        .rounded(px(4.))
        .focusable()
        .cursor(CursorStyle::Crosshair)
        .on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
            let (x, _, w) = g.diff_timeline.chart.get();
            if w >= 1. {
                g.diff_timeline.scrub(f32::from(ev.position.x) - x, w);
            }
            cx.notify();
        }))
        .on_mouse_down(MouseButton::Left, cx.listener(|g, ev: &MouseDownEvent, _, cx| {
            let (x, _, w) = g.diff_timeline.chart.get();
            if w >= 1. {
                g.diff_timeline.scrub(f32::from(ev.position.x) - x, w);
            } else {
                g.diff_timeline.auto = false;
            }
            cx.notify();
        }))
        .on_hover(cx.listener(|g, over: &bool, _, cx| {
            if !*over {
                g.diff_timeline.select(None);
                cx.notify();
            }
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if g.diff_timeline.on_key(ev.keystroke.key.as_str()) {
                cx.stop_propagation();
            }
            cx.notify();
        }))
        .child(chart(state, width, origin, add, del, net, now, ink))
        .child(axis(width, skin));
    if state.edit.is_some() {
        main = main.child(guide(state, width, hue(skin.hair))).child(tip(state, width, skin));
    }
    div()
        .flex()
        .pt(px(22.))
        .pr(px(16.))
        .pb(px(skin.body_pb))
        .child(scale(skin))
        .child(main)
        .into_any_element()
}

fn chart(
    state: &DiffTimelineState,
    width: f32,
    origin: Arc<Origin>,
    add: Vec<(f32, f32)>,
    del: Vec<(f32, f32)>,
    net: Vec<(f32, f32)>,
    now: Option<f32>,
    ink: Ink,
) -> AnyElement {
    let mut layer = div().relative().w_full().h(px(CHART_H)).child(
        div().absolute().inset_0().child(
            canvas(
                move |bounds, _, _| {
                    origin.set(f32::from(bounds.origin.x), f32::from(bounds.origin.y), f32::from(bounds.size.width));
                },
                move |bounds, _, window, _| paint_series(bounds, &add, &del, &net, now, ink, window),
            )
            .size_full(),
        ),
    );
    let n = visible(state.elapsed);
    if n > 0 && state.edit.is_none() {
        let (a, r) = cumul(state.elapsed.min(DURATION), state.elapsed);
        let x = x_at(state.elapsed, width);
        layer = layer
            .child(dot(x, y_at(a - r, CHART_H), 5., ink.faint, None))
            .child(dot(x, y_at(r, CHART_H), 6., hue(DEL), glow(state.live(), hue(DEL), 0.4, "dtl-glow-del")))
            .child(dot(x, y_at(a, CHART_H), 6., hue(ADD), glow(state.live(), hue(ADD), 0., "dtl-glow-add")));
    }
    if n == 0 && state.live() {
        layer = layer.child(dot(0., CHART_H, 6., ink.faint, glow(true, ink.faint, 0., "dtl-glow-wait")));
    }
    if let Some(file) = state.hover {
        for (i, edit) in EDITS.iter().enumerate() {
            if edit.file == file && edit.at <= state.elapsed {
                layer = layer.child(pin(x_at(edit.at, width), pin_color(edit, ink.faint), i));
            }
        }
    }
    if let Some(index) = state.edit {
        let q = sample_at(index as usize, state.elapsed);
        let (a, r) = cumul(q, state.elapsed);
        let x = x_at(q, width);
        layer = layer
            .child(dot(x, y_at(r, CHART_H), 6., hue(DEL), None))
            .child(dot(x, y_at(a, CHART_H), 6., hue(ADD), None));
    }
    layer.into_any_element()
}

fn scale(skin: &Skin) -> AnyElement {
    let mut col = div().relative().w(px(40.)).h(px(CHART_H));
    for (i, value) in [400, 300, 200, 100, 0].into_iter().enumerate() {
        col = col.child(
            div()
                .absolute()
                .right(px(10.))
                .top(px(i as f32 * (CHART_H / 4.) - 8.))
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(hue(skin.faint))
                .font_features(nums())
                .child(value.to_string()),
        );
    }
    col.into_any_element()
}

fn axis(width: f32, skin: &Skin) -> AnyElement {
    let mut row = div().relative().w_full().h(px(24.));
    for time in [0., 60., 120., 180., 240.] {
        let label = div().text_size(px(11.)).line_height(px(16.)).text_color(hue(skin.faint)).font_features(nums()).child(clock_text(time));
        let tick = div().absolute().top(px(6.));
        let tick = if time == 0. {
            tick.left(px(0.)).child(label)
        } else if time >= DURATION {
            tick.right(px(0.)).child(label)
        } else {
            tick.left(px(x_at(time, width) - 16.)).w(px(32.)).text_center().child(label)
        };
        row = row.child(tick);
    }
    row.into_any_element()
}

fn file_list(state: &DiffTimelineState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut list = div().relative().w_full().h(px(skin.row * 7.));
    if state.wash_on {
        list = list.child(wash(state, skin));
    }
    let hot_file = state.edit.map(|i| EDITS[i as usize].file);
    let dimming = state.hover.is_some() || state.edit.is_some();
    for i in 0..7u8 {
        let (seen, added, removed) = file_sum(i, state.elapsed);
        let mut slot = div().id(format!("dtl-file-{i}")).relative().h(px(skin.row));
        if seen {
            let hot = state.hover == Some(i) || hot_file == Some(i);
            slot = slot.on_hover(cx.listener(move |g, over: &bool, _, cx| {
                if *over {
                    g.diff_timeline.hover = Some(i);
                } else if g.diff_timeline.hover == Some(i) {
                    g.diff_timeline.hover = None;
                }
                cx.notify();
            }));
            slot = slot.child(file_row(i, added, removed, state, skin, dimming && !hot, hot_file));
        }
        list = list.child(slot);
    }
    list.into_any_element()
}

fn file_row(file: u8, added: u16, removed: u16, state: &DiffTimelineState, skin: &Skin, dim: bool, hot_file: Option<u8>) -> AnyElement {
    let spec = state.bars[file as usize];
    let path = FILES[file as usize];
    let binary = added + removed == 0;
    let mut bar = div().h(px(skin.bar)).flex().items_center().gap(px(2.));
    for (index, edit) in EDITS.iter().enumerate() {
        if edit.file != file || edit.at > state.elapsed {
            continue;
        }
        let piece_dim = hot_file == Some(file) && state.edit.is_some_and(|sel| sel as usize != index);
        bar = bar.child(piece(index, piece_dim, skin));
    }
    let from = spec.from;
    let to = spec.to;
    let dur = if spec.epoch <= 1 { 700 } else { 600 };
    let bar = bar
        .with_animation(
            format!("dtl-bar-{file}-{}", spec.epoch),
            Animation::new(Duration::from_millis(dur)).with_easing(ease_soft),
            move |el, t| {
                let p = t.clamp(0., 1.);
                if binary { el.w(px(6. * p)) } else { el.w(relative(from + (to - from) * p)) }
            },
        )
        .into_any_element();
    let count = if binary {
        div().flex_shrink_0().font_weight(FontWeight::NORMAL).text_color(hue(skin.muted)).child("binary").into_any_element()
    } else {
        div()
            .flex()
            .flex_shrink_0()
            .gap(px(6.))
            .child(count_num(added, true, skin))
            .child(count_num(removed, false, skin))
            .into_any_element()
    };
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .h(px(skin.row))
        .px(px(skin.row_pad))
        .flex()
        .items_center()
        .gap(px(skin.row_gap))
        .rounded(px(skin.row_r))
        .child(div().w(px(16.)).flex().items_center().justify_center().flex_shrink_0().child(file_icon(file_kind(path), hue(kind_color(file_kind(path))))))
        .child(div().flex_grow(0.9).min_w_0().child(path_text(path, skin.path, 18., hue(skin.ink), hue(skin.faint), FontWeight::NORMAL)))
        .child(div().h_full().flex_grow(1.).min_w_0().flex().items_center().child(bar))
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .justify_end()
                .text_size(px(skin.count))
                .line_height(px(16.))
                .child(count),
        )
        .with_animation(
            format!("dtl-rise-{file}"),
            Animation::new(Duration::from_millis(520)).with_easing(ease_soft),
            move |el, t| {
                let p = t.clamp(0., 1.);
                el.top(px(6. * (1. - p))).opacity(p * if dim { 0.4 } else { 1. })
            },
        )
        .into_any_element()
}

fn piece(index: usize, dim: bool, skin: &Skin) -> AnyElement {
    let edit = &EDITS[index];
    if edit.added + edit.removed == 0 {
        return div()
            .w(px(6.))
            .h(px(skin.bar))
            .flex_shrink_0()
            .rounded(px(2.))
            .bg(hue(skin.faint))
            .with_animation(
                format!("dtl-bin-{index}"),
                Animation::new(Duration::from_millis(400)).with_easing(ease_css),
                move |el, t| el.opacity(t.clamp(0., 1.) * if dim { 0.3 } else { 1. }),
            )
            .into_any_element();
    }
    let weight = f32::from(edit.added + edit.removed);
    let mut el = div().h(px(skin.bar)).min_w(px(3.)).flex_shrink_0().overflow_hidden().rounded(px(skin.piece_r)).flex();
    if edit.added > 0 {
        el = el.child(div().h(px(skin.bar)).min_w(px(1.)).flex_grow(f32::from(edit.added)).bg(hue(PIECE_ADD)));
    }
    if edit.removed > 0 {
        el = el.child(div().h(px(skin.bar)).min_w(px(1.)).flex_grow(f32::from(edit.removed)).bg(hue(PIECE_DEL)));
    }
    el.with_animation(
        format!("dtl-edit-{index}"),
        Animation::new(Duration::from_millis(600)).with_easing(ease_soft),
        move |el, t| {
            let p = t.clamp(0., 1.);
            el.flex_grow(weight * p).opacity(p * if dim { 0.3 } else { 1. })
        },
    )
    .into_any_element()
}

fn wash(state: &DiffTimelineState, skin: &Skin) -> AnyElement {
    let row = skin.row;
    let from = state.wash_from * row;
    let to = state.wash_to * row;
    let fade = state.wash_fade;
    let epoch = state.wash_epoch;
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .h(px(row))
        .rounded(px(skin.row_r))
        .bg(hue(skin.subtle))
        .with_animation(format!("dtl-wash-{epoch}"), Animation::new(Duration::from_millis(420)), move |el, t| {
            let slide = ease_soft(t);
            let el = el.top(px(from + (to - from) * slide));
            if fade { el.opacity(ease_css((t * 420. / 300.).min(1.))) } else { el.opacity(1.) }
        })
        .into_any_element()
}

fn guide(state: &DiffTimelineState, width: f32, color: Hsla) -> AnyElement {
    let index = state.edit.unwrap() as usize;
    let from = state.edit_from.unwrap_or(state.edit.unwrap()) as usize;
    let x0 = x_at(sample_at(from, state.elapsed), width);
    let x1 = x_at(sample_at(index, state.elapsed), width);
    let epoch = state.guide_epoch;
    div()
        .absolute()
        .top(px(0.))
        .w(px(1.))
        .h(px(CHART_H))
        .bg(color)
        .with_animation(
            format!("dtl-guide-{epoch}"),
            Animation::new(Duration::from_millis(90)).with_easing(ease_out),
            move |el, t| el.left(px(x0 + (x1 - x0) * t - 0.5)),
        )
        .into_any_element()
}

fn tip(state: &DiffTimelineState, width: f32, skin: &Skin) -> AnyElement {
    let index = state.edit.unwrap() as usize;
    let from = state.edit_from.unwrap_or(state.edit.unwrap()) as usize;
    let left0 = tip_left(x_at(sample_at(from, state.elapsed), width), width);
    let left1 = tip_left(x_at(sample_at(index, state.elapsed), width), width);
    let epoch = state.guide_epoch;
    div()
        .absolute()
        .top(px(-10.))
        .w(px(236.))
        .child(tip_card(index, state.elapsed, skin))
        .with_animation(
            format!("dtl-tip-x-{epoch}"),
            Animation::new(Duration::from_millis(90)).with_easing(ease_out),
            move |el, t| el.left(px(left0 + (left1 - left0) * t)),
        )
        .into_any_element()
}

fn tip_card(index: usize, elapsed: f32, skin: &Skin) -> AnyElement {
    let edit = &EDITS[index];
    let q = sample_at(index, elapsed);
    let (added, removed) = cumul(q, elapsed);
    let (dir_ink, faint) = (hue(skin.ink), hue(skin.faint));
    let mut card = div()
        .rounded(px(skin.tip_r))
        .bg(hue(CARD))
        .shadow(pop_shadow(skin.clean))
        .pt(px(skin.tip_pt))
        .px(px(skin.tip_px))
        .pb(px(skin.tip_pb))
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(8.))
                .text_size(px(12.))
                .line_height(px(18.))
                .child(div().flex_1().min_w_0().child(path_text(FILES[edit.file as usize], 12., 18., dir_ink, faint, FontWeight::MEDIUM)))
                .child(div().flex_shrink_0().text_color(hue(skin.muted)).font_features(nums()).child(clock_text(edit.at))),
        )
        .child(div().mt(px(6.)).h(px(skin.rule)).bg(hue(skin.line)))
        .child(
            div()
                .mt(px(6.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(stat("Added", round_u(added), edit.added, true, skin))
                .child(stat("Removed", round_u(removed), edit.removed, false, skin)),
        );
    card = if edit.added + edit.removed == 0 {
        card.child(div().mt(px(8.)).text_size(px(11.5)).line_height(px(16.)).text_color(hue(skin.muted)).child("Binary file changed"))
    } else {
        card.child(diff_block(edit.diff, skin))
    };
    card.with_animation("dtl-tip-pop", Animation::new(Duration::from_millis(180)), |el, t| {
        let fade = ease_css((t * 180. / 140.).min(1.));
        let w = 236. * (0.98 + 0.02 * ease_soft(t));
        el.w(px(w)).ml(px((236. - w) * 0.5)).opacity(fade.clamp(0., 1.))
    })
    .into_any_element()
}

fn stat(label: &str, total: u32, delta: u16, add: bool, skin: &Skin) -> AnyElement {
    let bar = hue(if add { ADD } else { DEL });
    let delta_c = hue(if add { ADD_INK } else { DEL_INK });
    let delta_text = if add { plus(u32::from(delta)) } else { minus(u32::from(delta)) };
    div()
        .flex()
        .gap(px(7.))
        .child(div().w(px(2.)).bg(bar).flex_shrink_0())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().text_size(px(12.)).line_height(px(18.)).text_color(hue(skin.muted)).child(label.to_string()))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(div().text_size(px(13.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(hue(skin.ink)).font_features(nums()).child(grouped(total)))
                        .child(div().ml_auto().text_size(px(12.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(delta_c).font_features(nums()).child(delta_text)),
                ),
        )
        .into_any_element()
}

fn diff_block(lines: &[Line], skin: &Skin) -> AnyElement {
    let mut block = div()
        .mt(px(8.))
        .overflow_hidden()
        .flex()
        .flex_col()
        .rounded(px(skin.diff_r))
        .bg(hue(skin.subtle))
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(skin.line)).spread_radius(px(skin.rule)).inset()])
        .font_family("Menlo")
        .text_size(px(10.5))
        .line_height(px(18.));
    for line in lines.iter().take(4) {
        let (bg, fg, mark, mark_c) = match line.kind {
            1 => (Some(ADD_BG), skin.ink, "+", ADD_INK),
            2 => (Some(DEL_BG), skin.ink, "−", DEL_INK),
            _ => (None, skin.muted, " ", skin.faint),
        };
        let mut row = div().h(px(18.)).flex().items_center().overflow_hidden().pr(px(8.));
        if let Some(bg) = bg {
            row = row.bg(hue(bg));
        }
        block = block.child(
            row.child(div().w(px(18.)).flex_shrink_0().text_center().text_color(hue(mark_c)).child(mark))
                .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(hue(fg)).child(line.text)),
        );
    }
    block.into_any_element()
}

fn footer(state: &DiffTimelineState, skin: &Skin) -> AnyElement {
    let (added, removed, _, _) = totals(state.elapsed);
    let net = added as i32 - removed as i32;
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .pt(px(skin.foot_pt))
        .px(px(skin.foot_px))
        .pb(px(skin.foot_pb))
        .text_size(px(skin.foot))
        .line_height(px(16.))
        .text_color(hue(skin.muted))
        .child(legend(true, skin).child("Added"))
        .child(legend(false, skin).child("Removed"))
        .child(
            legend_net(skin).child("Net ").child(
                div().font_weight(skin.weight).text_color(hue(skin.ink)).font_features(nums()).child(signed(net)),
            ),
        )
        .into_any_element()
}

fn legend(add: bool, skin: &Skin) -> Div {
    div().flex().items_center().gap(px(6.)).child(
        div().w(px(12.)).h(px(2.)).rounded(px(1.)).bg(hue(if add { ADD } else { DEL })),
    )
}

fn legend_net(skin: &Skin) -> Div {
    div().flex().items_center().gap(px(6.)).child(
        div().w(px(12.)).h(px(0.)).border_t_1().border_dashed().border_color(hue(skin.faint)),
    )
}

fn badge(text: String, add: bool, skin: &Skin) -> AnyElement {
    let mut el = div()
        .h(px(skin.badge_h))
        .px(px(skin.badge_px))
        .flex()
        .items_center()
        .line_height(px(skin.badge_h))
        .font_weight(skin.weight)
        .font_features(nums())
        .bg(hue(if add { ADD_BG } else { DEL_BG }))
        .text_color(hue(if add { ADD_INK } else { DEL_INK }))
        .child(text);
    el = if skin.clean { el.rounded(px(5.)) } else { el.rounded_full() };
    el.into_any_element()
}

fn path_text(path: &str, size: f32, lh: f32, ink: Hsla, faint: Hsla, weight: FontWeight) -> AnyElement {
    let (dir, name) = split_path(path);
    let mut row = div().flex().min_w_0().overflow_hidden().text_size(px(size)).line_height(px(lh));
    if !dir.is_empty() {
        row = row.child(
            div()
                .flex_shrink(1000.)
                .min_w(px(size * 1.5))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(faint)
                .child(dir.to_string()),
        );
    }
    row.child(
        div()
            .flex_shrink(1.)
            .min_w(px(size * 2.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .font_weight(weight)
            .text_color(ink)
            .child(name.to_string()),
    )
    .into_any_element()
}

fn count_num(n: u16, add: bool, skin: &Skin) -> AnyElement {
    let color = if n == 0 { skin.faint } else if add { ADD_INK } else { DEL_INK };
    let text = if add { plus(u32::from(n)) } else { minus(u32::from(n)) };
    div().font_weight(skin.weight).text_color(hue(color)).font_features(nums()).child(text).into_any_element()
}

fn dot(x: f32, y: f32, size: f32, color: Hsla, glow: Option<AnyElement>) -> AnyElement {
    let mut el = div()
        .absolute()
        .left(px(x - size / 2.))
        .top(px(y - size / 2.))
        .size(px(size))
        .rounded_full()
        .bg(color)
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(CARD)).spread_radius(px(1.5))]);
    if let Some(glow) = glow {
        el = el.child(glow);
    }
    el.into_any_element()
}

fn glow(on: bool, color: Hsla, delay: f32, id: &'static str) -> Option<AnyElement> {
    if !on {
        return None;
    }
    Some(
        div()
            .absolute()
            .rounded_full()
            .bg(color)
            .with_animation(
                id,
                Animation::new(Duration::from_millis(1600)).repeat().with_easing(glow_ease(delay)),
                |el, t| {
                    let side = 14. * (0.4 + 0.9 * t);
                    let inset = (6. - side) / 2.;
                    el.left(px(inset)).top(px(inset)).size(px(side.max(0.))).opacity((0.35 * (1. - t)).clamp(0., 1.))
                },
            )
            .into_any_element(),
    )
}

fn pin(x: f32, color: Hsla, index: usize) -> AnyElement {
    div()
        .absolute()
        .left(px(x - 2.5))
        .top(px(CHART_H - 2.5))
        .size(px(5.))
        .rounded_full()
        .bg(color)
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(CARD)).spread_radius(px(2.))])
        .with_animation(
            format!("dtl-pin-{index}"),
            Animation::new(Duration::from_millis(200)).with_easing(ease_css),
            |el, t| el.opacity(t.clamp(0., 1.)),
        )
        .into_any_element()
}

