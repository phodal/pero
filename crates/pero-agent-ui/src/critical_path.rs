//! Critical Path. Bars grow in from the left, then a what-if drag keeps the
//! original idle gap and folds the chain again. Clean and Default share this
//! clock; only the skin changes.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::critical_path_draw::{
    self as draw, AXIS, BAR_H, BODY, CARD_W, LAB, LANE_H, LANES, LANES_N, N, PLOT_W, PLOT_X, SPANS,
    Skin, Spot, bar_face, card, end_line, fmt_span, hint, lane_color, nums, pill, shade, shadow,
    skin, tick_labels, tick_marks, tone_color, weight, x_of,
};
use super::gallery::Gallery;
use crate::look::Look;

struct Frame { id: usize, ps: Vec<usize>, i: usize, kept: Vec<usize> }
struct Sched {
    start: [f64; N], slack: [f64; N], delay: [f64; N],
    crit: [bool; N], pred: [u32; N], succ: [u32; N], chain: Vec<usize>, end_at: f64,
}
struct Model { base: Sched, now: Sched, dur: [f64; N], lanes: [u8; N] }

/// Deps, then the previous span on the lane. A what-if keeps the original idle gap.
/// The chain walks back from the latest finish; a tie keeps the earlier predecessor.
fn schedule(dur: &[f64; N], lanes: &[u8; N], hold: Option<&[f64; N]>) -> Sched {
    let mut order: Vec<usize> = (0..N).collect();
    order.sort_by(|&a, &b| SPANS[a].start.total_cmp(&SPANS[b].start).then(a.cmp(&b)));
    let mut lane_at: [Option<usize>; LANES_N] = [None; LANES_N];
    let mut prev = [None; N];
    for id in order {
        let lane = lanes[id] as usize;
        prev[id] = lane_at[lane];
        lane_at[lane] = Some(id);
    }
    let preds = |id: usize| {
        let mut out = Vec::new();
        for &dep in SPANS[id].deps {
            let dep = dep as usize;
            if dep != id && dep < N && !out.contains(&dep) {
                out.push(dep);
            }
        }
        if let Some(earlier) = prev[id]
            && !out.contains(&earlier)
        {
            out.push(earlier);
        }
        out
    };
    let mut color = [0u8; N];
    let mut kept: [Vec<usize>; N] = std::array::from_fn(|_| Vec::new());
    let mut topo = Vec::new();
    for start in 0..N {
        if color[start] != 0 {
            continue;
        }
        color[start] = 1;
        let mut stack = vec![Frame { id: start, ps: preds(start), i: 0, kept: Vec::new() }];
        while let Some(last) = stack.len().checked_sub(1) {
            if stack[last].i < stack[last].ps.len() {
                let pred = stack[last].ps[stack[last].i];
                stack[last].i += 1;
                if color[pred] == 1 {
                    continue;
                }
                stack[last].kept.push(pred);
                if color[pred] == 0 {
                    color[pred] = 1;
                    stack.push(Frame { id: pred, ps: preds(pred), i: 0, kept: Vec::new() });
                }
            } else {
                let frame = stack.pop().unwrap();
                color[frame.id] = 2;
                kept[frame.id] = frame.kept;
                topo.push(frame.id);
            }
        }
    }
    let mut start_at = [0.; N];
    let mut end_at = [0.; N];
    let mut delay = [0.; N];
    for &id in &topo {
        let earliest = kept[id].iter().fold(0f64, |max: f64, &pred| max.max(end_at[pred]));
        let wait = match hold {
            Some(held) => held[id],
            None => (SPANS[id].start - earliest).max(0.),
        };
        delay[id] = wait;
        start_at[id] = earliest + wait;
        end_at[id] = earliest + wait + dur[id];
    }
    let finish = end_at.iter().copied().fold(0f64, f64::max);
    let mut succ = [0u32; N];
    let mut pred_bits = [0u32; N];
    for id in 0..N {
        for &pred in &kept[id] {
            succ[pred] |= 1 << id;
            pred_bits[id] |= 1 << pred;
        }
    }
    let mut latest = [finish; N];
    for &id in topo.iter().rev() {
        let mut bits = succ[id];
        while bits != 0 {
            let child = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            latest[id] = latest[id].min(latest[child] - dur[child] - delay[child]);
        }
    }
    let slack = std::array::from_fn(|id| (latest[id] - end_at[id]).max(0.));
    let mut cursor = topo.first().copied();
    for &id in &topo {
        if let Some(best) = cursor
            && end_at[id] > end_at[best] + 1e-6
        {
            cursor = Some(id);
        }
    }
    let mut chain = Vec::new();
    while let Some(id) = cursor {
        chain.push(id);
        let ps = &kept[id];
        cursor = ps.first().copied().map(|first| {
            ps.iter().skip(1).fold(first, |best, &pred| {
                if end_at[pred] > end_at[best] + 1e-6 { pred } else { best }
            })
        });
    }
    chain.reverse();
    let mut crit = [false; N];
    for &id in &chain {
        crit[id] = true;
    }
    Sched { start: start_at, slack, delay, crit, pred: pred_bits, succ, chain, end_at: finish }
}

fn scale_of(base_end: f64, cur_end: f64) -> f64 {
    1000_f64.max(base_end * 1.18).max(cur_end * 1.06)
}

fn ease(kind: u8, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    match kind {
        0 => 1. - (1. - t).powi(3),
        1 => 1. - (1. - t).powi(4),
        2 => cubic(t, 0.25, 0.1, 0.25, 1.),
        _ => cubic(t, 0.32, 0.72, 0.24, 1.),
    }
}

fn cubic(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let mut lo = 0.;
    let mut hi = 1.;
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        if bez(mid, x1, x2) < x { lo = mid; } else { hi = mid; }
    }
    bez((lo + hi) * 0.5, y1, y2)
}

fn bez(u: f32, a: f32, b: f32) -> f32 {
    let v = 1. - u;
    3. * v * v * u * a + 3. * v * u * u * b + u * u * u
}

fn hue(color: u32) -> Hsla { rgba(color).into() }

fn linked(selected: usize, index: usize) -> bool {
    selected == index || SPANS[selected].deps.contains(&(index as u8)) || SPANS[index].deps.contains(&(selected as u8))
}

fn intro_of(start: &[f64; N]) -> [u32; N] {
    let mut order: Vec<usize> = (0..N).collect();
    order.sort_by(|&a, &b| start[a].total_cmp(&start[b]).then(a.cmp(&b)));
    let mut out = [0u32; N];
    for (step, id) in order.into_iter().enumerate() {
        out[id] = (80 + step as u32 * 32).min(700);
    }
    out
}

#[derive(Clone, Copy)]
struct Pose { s: f64, d: f64, y: f64 }
#[derive(Clone, Copy)]
struct Tw { from: Pose, to: Pose, t0: Instant, delay: u32, ms: u32, ease: u8 }
#[derive(Clone, Copy)]
struct Slide { from: f64, to: f64, t0: Instant, ms: u32, ease: u8 }
#[derive(Clone, Copy)]
struct Ink { from: [f32; 3], to: [f32; 3], t0: Instant, delay: u32, ms: u32 }
#[derive(Clone, Copy, PartialEq)]
enum Mode { Edge, Lane }
#[derive(Clone, Copy)]
struct Drag {
    index: usize, mode: Mode, x0: f32, y0: f32, d0: f64, lane0: f64, y: f64,
    max_ms: f64, px_per_ms: f32, moved: bool, last: f64,
}

fn pose_near(a: Pose, b: Pose) -> bool {
    (a.s - b.s).abs() < 0.001 && (a.d - b.d).abs() < 0.001 && (a.y - b.y).abs() < 1e-4
}

fn sample_slide(slide: Slide, now: Instant) -> f64 {
    if slide.ms == 0 { return slide.to; }
    let t = now.saturating_duration_since(slide.t0).as_secs_f32() * 1000.;
    if t <= 0. { return slide.from; }
    if t >= slide.ms as f32 { return slide.to; }
    let u = ease(slide.ease, t / slide.ms as f32);
    slide.from + (slide.to - slide.from) * f64::from(u)
}

fn slide_to(slot: &mut Slide, to: f64, now: Instant, ms: u32, ease: u8) {
    if (slot.to - to).abs() <= 1e-4 { return; }
    let from = sample_slide(*slot, now);
    *slot = Slide { from, to, t0: now, ms, ease };
}

fn sample_pose(tw: Tw, now: Instant) -> Pose {
    if tw.ms == 0 { return tw.to; }
    let t = now.saturating_duration_since(tw.t0).as_secs_f32() * 1000. - tw.delay as f32;
    if t <= 0. { return tw.from; }
    if t >= tw.ms as f32 { return tw.to; }
    let u = ease(tw.ease, t / tw.ms as f32);
    Pose {
        s: tw.from.s + (tw.to.s - tw.from.s) * f64::from(u),
        d: tw.from.d + (tw.to.d - tw.from.d) * f64::from(u),
        y: tw.from.y + (tw.to.y - tw.from.y) * f64::from(u),
    }
}

fn sample_ink(ink: Ink, now: Instant) -> [f32; 3] {
    if ink.ms == 0 { return ink.to; }
    let t = now.saturating_duration_since(ink.t0).as_secs_f32() * 1000. - ink.delay as f32;
    if t <= 0. { return ink.from; }
    if t >= ink.ms as f32 { return ink.to; }
    let u = ease(2, t / ink.ms as f32);
    std::array::from_fn(|i| ink.from[i] + (ink.to[i] - ink.from[i]) * u)
}

fn grow_at(born: Instant, delay: u32, now: Instant) -> f32 {
    let t = now.saturating_duration_since(born).as_secs_f32() * 1000. - delay as f32;
    if t <= 0. { 0. } else if t >= 560. { 1. } else { ease(3, t / 560.) }
}

fn lines_at(born: Instant, now: Instant) -> f32 {
    let t = now.saturating_duration_since(born).as_secs_f32() * 1000. - 520.;
    if t <= 0. { 0. } else if t >= 400. { 1. } else { ease(2, t / 400.) }
}

fn hint_op(at: Option<Instant>, now: Instant) -> f32 {
    let Some(at) = at else { return 1. };
    let t = now.saturating_duration_since(at).as_secs_f32() * 1000.;
    if t >= 300. { 0. } else { 1. - ease(2, t / 300.) }
}

fn card_in(at: Instant, now: Instant) -> (f32, f32) {
    let t = now.saturating_duration_since(at).as_secs_f32() * 1000.;
    let op = if t >= 140. { 1. } else { ease(2, t / 140.) };
    let y = if t >= 160. { 0. } else { 3. * (1. - ease(3, t / 160.)) };
    (op, y)
}

fn pop_vis(at: Instant, now: Instant) -> (f32, f32) {
    let t = now.saturating_duration_since(at).as_secs_f32() * 1000.;
    if t >= 220. { return (1., 1.); }
    let e = ease(3, t / 220.);
    (0.4 + 0.6 * e, e)
}

fn depths(succ: &[u32; N], focus: usize) -> [u8; N] {
    let mut out: [Option<u8>; N] = [None; N];
    out[focus] = Some(0);
    let mut queue = [0usize; N];
    queue[0] = focus;
    let mut n = 1usize;
    let mut head = 0usize;
    while head < n {
        let id = queue[head];
        head += 1;
        let d = out[id].unwrap_or(0);
        let mut bits = succ[id];
        while bits != 0 {
            let child = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            if child < N && out[child].is_none() {
                out[child] = Some(d.saturating_add(1));
                if n < N {
                    queue[n] = child;
                    n += 1;
                }
            }
        }
    }
    std::array::from_fn(|i| out[i].unwrap_or(1))
}

pub(super) struct CriticalPathState {
    pub(super) auto: bool,
    over: [Option<f64>; N],
    lane: [Option<u8>; N],
    selected: Option<usize>,
    hot: Option<usize>,
    grip: bool,
    drag: Option<Drag>,
    frozen: Option<f64>,
    hint_at: Option<Instant>,
    pop: [Option<Instant>; N],
    tweens: [Tw; N],
    scale: Slide,
    ink: [Ink; N],
    grip_tw: [Slide; N],
    ghost: Slide,
    pill_op: Slide,
    pill_y: Slide,
    reset_op: Slide,
    drop_op: Slide,
    drop_on: Option<u8>,
    drop_lane: u8,
    card_at: Option<Instant>,
    intro: [u32; N],
    origin: Rc<Cell<(f32, f32)>>,
    born: Cell<Instant>,
    seen: Cell<Instant>,
}

impl CriticalPathState {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        let base_dur = std::array::from_fn(|i| SPANS[i].dur);
        let base_lanes = std::array::from_fn(|i| SPANS[i].lane);
        let base = schedule(&base_dur, &base_lanes, None);
        let intro = intro_of(&base.start);
        let scale0 = scale_of(base.end_at, base.end_at);
        let tweens = std::array::from_fn(|i| {
            let pose = Pose { s: base.start[i], d: SPANS[i].dur, y: f64::from(SPANS[i].lane) };
            Tw { from: pose, to: pose, t0: now, delay: 0, ms: 0, ease: 1 }
        });
        let ink = std::array::from_fn(|i| {
            let tone = if base.crit[i] { [1., 1., 1.] } else { [0.5, 0.6, 0.5] };
            Ink { from: tone, to: tone, t0: now, delay: 0, ms: 0 }
        });
        let still = Slide { from: 0., to: 0., t0: now, ms: 0, ease: 2 };
        Self {
            auto: true,
            over: [None; N],
            lane: [None; N],
            selected: None,
            hot: None,
            grip: false,
            drag: None,
            frozen: None,
            hint_at: None,
            pop: [None; N],
            tweens,
            scale: Slide { from: scale0, to: scale0, t0: now, ms: 0, ease: 1 },
            ink,
            grip_tw: [still; N],
            ghost: still,
            pill_op: still,
            pill_y: Slide { from: -3., to: -3., t0: now, ms: 0, ease: 3 },
            reset_op: Slide { from: 0.45, to: 0.45, t0: now, ms: 0, ease: 2 },
            drop_op: still,
            drop_on: None,
            drop_lane: 0,
            card_at: None,
            intro,
            origin: Rc::new(Cell::new((0., 0.))),
            born: Cell::new(now),
            seen: Cell::new(now - Duration::from_secs(8)),
        }
    }

    /// The demo has no playhead. Gallery redraws sample `Instant` while this is open.
    pub(super) fn tick(&mut self) {
        let _ = self.auto;
    }

    fn note_seen(&self, now: Instant) {
        if now.saturating_duration_since(self.seen.get()) > Duration::from_millis(700) {
            self.born.set(now);
        }
        self.seen.set(now);
    }

    fn model(&self) -> Model {
        let dur = std::array::from_fn(|i| self.over[i].unwrap_or(SPANS[i].dur));
        let lanes = std::array::from_fn(|i| self.lane[i].unwrap_or(SPANS[i].lane));
        let base_dur = std::array::from_fn(|i| SPANS[i].dur);
        let base_lanes = std::array::from_fn(|i| SPANS[i].lane);
        let base = schedule(&base_dur, &base_lanes, None);
        let now = schedule(&dur, &lanes, Some(&base.delay));
        Model { base, now, dur, lanes }
    }

    fn span_edited(&self, index: usize) -> bool {
        self.over[index].is_some_and(|dur| (dur - SPANS[index].dur).abs() > 0.5)
            || self.lane[index].is_some_and(|lane| lane != SPANS[index].lane)
    }

    fn any_edited(&self) -> bool { (0..N).any(|i| self.span_edited(i)) }

    fn note_changed(&mut self, now: Instant) {
        let mut any = false;
        for i in 0..N {
            if self.span_edited(i) {
                any = true;
                if self.pop[i].is_none() { self.pop[i] = Some(now); }
            } else {
                self.pop[i] = None;
            }
        }
        if any && self.hint_at.is_none() { self.hint_at = Some(now); }
    }

    fn shown(&self, index: usize, now: Instant) -> Pose {
        let mut pose = sample_pose(self.tweens[index], now);
        if let Some(drag) = self.drag.filter(|drag| drag.index == index) {
            if drag.mode == Mode::Edge {
                pose.d = self.over[index].unwrap_or(SPANS[index].dur);
            } else {
                pose.y = drag.y;
            }
        }
        pose
    }

    fn scale_at(&self, now: Instant) -> f64 { sample_slide(self.scale, now) }

    fn spot(&self, index: usize, scale: f64, now: Instant) -> Spot {
        let pose = self.shown(index, now);
        let l = x_of(pose.s, scale);
        let r = x_of(pose.s + pose.d, scale);
        let left = l.round();
        let y = AXIS + pose.y as f32 * LANE_H + LANE_H / 2.;
        Spot {
            l, r, y,
            lane: pose.y.round() as i32,
            left,
            top: (y - BAR_H / 2.).round(),
            width: (r.round() - left).max(3.),
            grow: grow_at(self.born.get(), self.intro[index], now),
            end: pose.s + pose.d,
        }
    }

    fn local(&self, x: f32, y: f32) -> (f32, f32) {
        let (ox, oy) = self.origin.get();
        (x - ox, y - oy)
    }

    fn hit(&self, x: f32, y: f32, now: Instant) -> Option<(usize, bool)> {
        let (lx, ly) = self.local(x, y);
        let scale = self.scale_at(now);
        let mut order: Vec<usize> = (0..N).rev().collect();
        if let Some(drag) = self.drag.filter(|drag| drag.moved && drag.mode == Mode::Lane) {
            order.retain(|&i| i != drag.index);
            order.insert(0, drag.index);
        }
        for index in order {
            let spot = self.spot(index, scale, now);
            let vis = spot.width * spot.grow;
            let on_grip = spot.grow > 0.98
                && ly >= spot.top - 4. && ly <= spot.top + BAR_H + 4.
                && lx >= spot.left + spot.width - 6. && lx <= spot.left + spot.width + 6.;
            if on_grip { return Some((index, true)); }
            if spot.grow > 0.02 && ly >= spot.top && ly <= spot.top + BAR_H && lx >= spot.left && lx <= spot.left + vis {
                return Some((index, false));
            }
        }
        None
    }

    fn pointer_down(&mut self, x: f32, y: f32) {
        self.auto = false;
        let now = Instant::now();
        if let Some((index, grip)) = self.hit(x, y, now) {
            let model = self.model();
            let scale = self.scale.to;
            let dur = self.over[index].unwrap_or(SPANS[index].dur);
            let lane = f64::from(self.lane[index].unwrap_or(SPANS[index].lane));
            self.frozen = Some(scale);
            self.drag = Some(Drag {
                index,
                mode: if grip { Mode::Edge } else { Mode::Lane },
                x0: x, y0: y, d0: dur, lane0: lane, y: lane,
                max_ms: dur + (scale * 0.995 - model.now.end_at).max(0.),
                px_per_ms: (PLOT_W / scale as f32).max(1e-6),
                moved: false, last: dur,
            });
            self.hot = Some(index);
            self.grip = grip;
            self.sync(now);
        } else {
            self.drag = None;
            self.frozen = None;
            let changed = self.selected.take().is_some();
            self.card_at = None;
            self.hot = None;
            self.grip = false;
            if changed { self.sync(now); }
        }
    }

    fn pointer_move(&mut self, x: f32, y: f32) -> bool {
        let now = Instant::now();
        let dragged = self.drag_to(x, y, now);
        let hit = self.hit(x, y, now);
        let hot = hit.map(|(index, _)| index);
        let grip = hit.is_some_and(|(_, grip)| grip);
        let changed = hot != self.hot || grip != self.grip;
        self.hot = hot;
        self.grip = grip;
        if changed { self.sync(now); }
        dragged || changed
    }

    fn pointer_up(&mut self) -> bool {
        self.finish(Instant::now())
    }

    fn drag_to(&mut self, x: f32, y: f32, now: Instant) -> bool {
        let Some(drag) = self.drag else { return false };
        match drag.mode {
            Mode::Edge => {
                let dx = x - drag.x0;
                if !drag.moved && dx.abs() < 3. { return false; }
                let raw = drag.d0 + f64::from(dx / drag.px_per_ms);
                let snapped = ((raw / 100.).round() * 100.).clamp(0., drag.max_ms);
                if drag.moved && (snapped - drag.last).abs() < 0.5 { return false; }
                if !drag.moved { self.selected = None; self.card_at = None; }
                self.over[drag.index] = ((snapped - SPANS[drag.index].dur).abs() >= 0.5).then_some(snapped);
                if let Some(slot) = &mut self.drag { slot.moved = true; slot.last = snapped; }
                self.retarget(now, true, Some(drag.index));
                true
            }
            Mode::Lane => {
                let dy = y - drag.y0;
                if !drag.moved && dy.abs() < 6. { return false; }
                let ny = (drag.lane0 + f64::from(dy / LANE_H)).clamp(0., (LANES_N - 1) as f64);
                if drag.moved && (ny - drag.y).abs() < 1e-4 { return false; }
                if !drag.moved { self.selected = None; self.card_at = None; }
                if let Some(slot) = &mut self.drag { slot.moved = true; slot.y = ny; }
                self.sync(now);
                true
            }
        }
    }

    fn finish(&mut self, now: Instant) -> bool {
        let Some(drag) = self.drag.take() else { return false };
        self.frozen = None;
        if !drag.moved {
            self.toggle(drag.index, now);
            self.sync(now);
            return true;
        }
        if drag.mode == Mode::Lane {
            let mut pose = sample_pose(self.tweens[drag.index], now);
            pose.y = drag.y;
            self.tweens[drag.index] = Tw { from: pose, to: pose, t0: now, delay: 0, ms: 0, ease: 0 };
            let rounded = drag.y.round().clamp(0., (LANES_N - 1) as f64) as u8;
            self.lane[drag.index] = (rounded != SPANS[drag.index].lane).then_some(rounded);
            self.retarget(now, false, Some(drag.index));
        } else {
            self.retarget(now, false, None);
        }
        true
    }

    fn toggle(&mut self, index: usize, now: Instant) {
        if self.selected == Some(index) {
            self.selected = None;
            self.card_at = None;
        } else {
            self.selected = Some(index);
            self.card_at = Some(now);
        }
    }

    fn reset(&mut self, now: Instant) {
        self.auto = false;
        self.over = [None; N];
        self.lane = [None; N];
        self.drag = None;
        self.frozen = None;
        self.retarget(now, false, None);
    }

    fn retarget(&mut self, now: Instant, follow: bool, focus: Option<usize>) {
        let model = self.model();
        let depth = if follow { focus.map(|id| depths(&model.now.succ, id)).unwrap_or([1; N]) } else { [1; N] };
        let targets: [Pose; N] = std::array::from_fn(|i| Pose {
            s: model.now.start[i], d: model.dur[i], y: f64::from(model.lanes[i]),
        });
        let mut changed = Vec::new();
        for i in 0..N {
            if !pose_near(self.tweens[i].to, targets[i]) { changed.push(i); }
        }
        changed.sort_by(|&a, &b| targets[a].s.total_cmp(&targets[b].s).then(a.cmp(&b)));
        for (order, &i) in changed.iter().enumerate() {
            let mut from = sample_pose(self.tweens[i], now);
            if follow && focus == Some(i) { from.d = targets[i].d; }
            let (delay, ms, ease_k) = if follow {
                (0u32, 170 + u32::from(depth[i]) * 45, 0u8)
            } else {
                (if focus == Some(i) { 0 } else { (order as u32 * 46).min(500) }, 560u32, 1u8)
            };
            self.tweens[i] = Tw { from, to: targets[i], t0: now, delay, ms, ease: ease_k };
        }
        let scale_target = self.frozen.unwrap_or_else(|| scale_of(model.base.end_at, model.now.end_at));
        slide_to(&mut self.scale, scale_target, now, 560, 1);
        self.note_changed(now);
        self.sync_with(&model, now);
    }

    fn sync(&mut self, now: Instant) {
        let model = self.model();
        self.sync_with(&model, now);
    }

    fn sync_with(&mut self, model: &Model, now: Instant) {
        self.sync_ink(model, now);
        self.sync_grip(now);
        self.sync_chrome(model, now);
        self.sync_drop(now);
    }

    fn sync_ink(&mut self, model: &Model, now: Instant) {
        let dragging = self.drag.is_some_and(|drag| drag.moved);
        for i in 0..N {
            let crit = model.now.crit[i];
            let selected = self.selected == Some(i);
            let grabbed = self.drag.is_some_and(|drag| drag.moved && drag.index == i);
            let hot = self.hot == Some(i) && !dragging;
            let dim = self.selected.is_some_and(|sel| !linked(sel, i));
            let engaged = hot || selected || grabbed;
            let full = engaged || (crit && !dim);
            let fill = if full { 1. } else if dim && crit { 0.5 } else if dim { 0.22 } else { 0.5 };
            let label = if full { 1. } else if dim && crit { 0.6 } else if dim { 0.3 } else { 0.6 };
            let stroke = if crit || selected { 1. } else { 0.5 };
            let delay = if crit && !dim && !engaged {
                model.now.chain.iter().position(|&id| id == i).unwrap_or(0) as u32 * 45
            } else { 0 };
            let to = [fill, label, stroke];
            if self.ink[i].to.iter().zip(to).all(|(a, b)| (a - b).abs() < 0.001) { continue; }
            let from = sample_ink(self.ink[i], now);
            self.ink[i] = Ink { from, to, t0: now, delay, ms: 320 };
        }
    }

    fn sync_grip(&mut self, now: Instant) {
        for i in 0..N {
            let edge = self.drag.is_some_and(|drag| drag.moved && drag.mode == Mode::Edge && drag.index == i);
            let to = if self.hot == Some(i) || self.selected == Some(i) || edge { 0.55 } else { 0. };
            slide_to(&mut self.grip_tw[i], to, now, 140, 2);
        }
    }

    fn sync_chrome(&mut self, model: &Model, now: Instant) {
        let edited = self.any_edited();
        let delta = model.now.end_at - model.base.end_at;
        let ghost = if edited && delta.abs() >= 50. { 1. } else { 0. };
        slide_to(&mut self.ghost, ghost, now, 240, 2);
        slide_to(&mut self.pill_op, if edited { 1. } else { 0. }, now, 200, 2);
        slide_to(&mut self.pill_y, if edited { 0. } else { -3. }, now, 200, 3);
        slide_to(&mut self.reset_op, if edited { 1. } else { 0.45 }, now, 200, 2);
    }

    fn sync_drop(&mut self, now: Instant) {
        let next = self.drag.and_then(|drag| {
            if drag.moved && drag.mode == Mode::Lane {
                let rounded = drag.y.round().clamp(0., (LANES_N - 1) as f64);
                (rounded != drag.lane0).then_some(rounded as u8)
            } else { None }
        });
        if next == self.drop_on { return; }
        let to = if next.is_some() { 1. } else { 0. };
        let from = if next.is_some() && self.drop_on.is_some() { 1. } else { sample_slide(self.drop_op, now) };
        self.drop_op = Slide {
            from, to, t0: now,
            ms: if (from - to).abs() < 1e-3 { 0 } else { 160 },
            ease: 2,
        };
        if let Some(lane) = next { self.drop_lane = lane; }
        self.drop_on = next;
    }
}

pub(super) fn critical_path_view(state: &CriticalPathState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let now = Instant::now();
    state.note_seen(now);
    let skin = skin(look);
    let model = state.model();
    let mut root = div().id("critical-path").w(px(CARD_W)).relative()
        .rounded(px(if skin.clean { 14. } else { 16. })).bg(skin.card)
        .shadow(shadow(skin.clean, skin.line, false))
        .font_family("Inter").text_size(px(13.)).line_height(px(20.)).text_color(skin.text)
        .on_mouse_down(MouseButton::Left, cx.listener(|g, ev: &MouseDownEvent, _, cx| {
            g.critical_path.pointer_down(f32::from(ev.position.x), f32::from(ev.position.y));
            cx.notify();
        }))
        .on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
            if g.critical_path.pointer_move(f32::from(ev.position.x), f32::from(ev.position.y)) { cx.notify(); }
        }))
        .on_mouse_up(MouseButton::Left, cx.listener(|g, _: &MouseUpEvent, _, cx| {
            if g.critical_path.pointer_up() { cx.notify(); }
        }))
        .on_mouse_up_out(MouseButton::Left, cx.listener(|g, _: &MouseUpEvent, _, cx| {
            if g.critical_path.pointer_up() { cx.notify(); }
        }));
    if let Some(drag) = state.drag.filter(|drag| drag.moved) {
        root = root.cursor(if drag.mode == Mode::Edge { CursorStyle::ResizeLeftRight } else { CursorStyle::ClosedHand });
    } else if state.grip {
        root = root.cursor(CursorStyle::ResizeLeftRight);
    } else if state.hot.is_some() {
        root = root.cursor_pointer();
    }
    root.child(head(state, &model, &skin, now, cx)).child(chart(state, &model, &skin, now)).into_any_element()
}

fn head(state: &CriticalPathState, model: &Model, skin: &Skin, now: Instant, cx: &mut Context<Gallery>) -> AnyElement {
    let n = model.now.chain.len();
    let word = if n == 1 { "span" } else { "spans" };
    let busy: f64 = model.now.chain.iter().map(|&id| model.dur[id]).sum();
    let summary = format!(" · {n} {word} · {} of {}", fmt_span(busy), fmt_span(model.now.end_at));
    let edited = state.any_edited();
    let mut reset = div().id("crp-reset").h(px(28.)).flex_none().flex().items_center().justify_center().gap(px(6.))
        .pl(px(if skin.clean { 8. } else { 10. })).pr(px(if skin.clean { 10. } else { 12. }))
        .rounded(px(if skin.clean { 6. } else { 999. })).bg(skin.card).shadow(shadow(skin.clean, skin.line, false))
        .text_size(px(13.)).line_height(px(28.)).font_weight(FontWeight::MEDIUM).text_color(skin.ink)
        .opacity(sample_slide(state.reset_op, now) as f32)
        .child(draw::reset_icon(skin.muted))
        .child("Reset");
    if edited {
        reset = reset.cursor_pointer().hover(|el| el.bg(hue(0x0000000a))).on_mouse_down(MouseButton::Left, cx.listener(|g, _, _, cx| {
            g.critical_path.reset(Instant::now());
            cx.stop_propagation();
            cx.notify();
        }));
    }
    div().flex().items_center().gap(px(12.)).pt(px(12.)).pb(px(12.)).pl(px(16.)).pr(px(12.))
        .border_b(px(0.5)).border_color(skin.line)
        .child(div().flex_1().min_w(px(0.))
            .child(div().overflow_hidden().text_ellipsis().whitespace_nowrap().font_weight(weight(skin.clean))
                .text_color(skin.ink).line_height(px(20.)).child("Ship v2.4"))
            .child(div().flex().items_center().overflow_hidden().text_size(px(12.)).line_height(px(16.))
                .text_color(skin.muted).font_features(nums())
                .child(div().flex_none().text_color(skin.text).child("Critical path"))
                .child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(summary))))
        .child(reset)
        .into_any_element()
}

fn chart(state: &CriticalPathState, model: &Model, skin: &Skin, now: Instant) -> AnyElement {
    let scale = state.scale_at(now);
    let spots: [Spot; N] = std::array::from_fn(|i| state.spot(i, scale, now));
    let drop_op = sample_slide(state.drop_op, now) as f32;
    let mut lanes = Vec::new();
    for (index, lane) in LANES.iter().enumerate() {
        let mut row = div().absolute().left(px(0.)).right(px(0.)).top(px(AXIS + index as f32 * LANE_H))
            .h(px(LANE_H)).border_t(px(0.5)).border_color(skin.line);
        if index + 1 == LANES_N { row = row.border_b(px(0.5)).border_color(skin.line); }
        if index as u8 == state.drop_lane && drop_op > 0.01 {
            row = row.child(div().absolute().inset_0().bg(hue(0x0060e20d)).opacity(drop_op));
        }
        lanes.push(row.child(div().w(px(LAB)).h(px(LANE_H)).flex().items_center().gap(px(8.)).pl(px(16.)).pr(px(10.))
            .child(draw::pixel(lane.id, hue(lane_color(index))))
            .child(div().flex_1().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap()
                .line_height(px(LANE_H)).text_color(skin.ink).child(lane.name))
            .child(draw::lane_logo(index as u8, 14., skin.ink)))
            .into_any_element());
    }
    let anchors: [draw::Anchor; N] = std::array::from_fn(|i| draw::Anchor {
        l: spots[i].l, r: spots[i].r, y: spots[i].y, lane: spots[i].lane, deps: SPANS[i].deps,
    });
    let dim: [bool; N] = std::array::from_fn(|i| state.selected.is_some_and(|sel| !linked(sel, i)));
    let (edges, dots) = draw::connect(&anchors, &model.now.pred, &model.now.chain, state.selected, &dim);
    let mut order: Vec<usize> = (0..N).collect();
    if let Some(drag) = state.drag.filter(|drag| drag.moved && drag.mode == Mode::Lane) {
        order.retain(|&i| i != drag.index);
        order.push(drag.index);
    }
    let mut bars = Vec::new();
    let mut faces = Vec::new();
    for &index in &order {
        let ink = sample_ink(state.ink[index], now);
        let (bg, edge, fg) = tone_color(SPANS[index].kind);
        let spot = spots[index];
        bars.push(draw::Bar {
            x: spot.left, y: spot.top, w: spot.width * spot.grow,
            fill: hue(bg).opacity(ink[0]), edge: hue(edge).opacity(ink[0]), stroke: ink[2],
        });
        faces.push(bar_face(index, spot, ink[1], sample_slide(state.grip_tw[index], now) as f32, state.pop[index].map(|at| pop_vis(at, now)), fg, skin.card));
    }
    let end_ms = spots.iter().fold(0f64, |max: f64, spot| max.max(spot.end));
    let end_x = x_of(end_ms, scale).round();
    let ghost_op = sample_slide(state.ghost, now) as f32;
    let plot_paint = draw::Plot {
        ticks: tick_marks(scale).into_iter().map(|ms| (x_of(ms, scale).round(), ms == 0.)).collect(),
        ghost: (ghost_op > 0.01).then_some((x_of(model.base.end_at, scale).round(), ghost_op)),
        edges, bars, dots,
        radius: if skin.clean { 4. } else { 6. },
        lines: lines_at(state.born.get(), now),
        grid: hue(0x0000000b), zero: hue(0x0000001a), ghost_ink: hue(0x00000038),
        arrow: hue(0x0000002e), arrow_hot: hue(0x00000080), card: skin.card,
    };
    let mut plot = div().absolute().left(px(PLOT_X)).top(px(0.)).w(px(PLOT_W)).h(px(BODY));
    if let Some(drag) = state.drag.filter(|drag| drag.moved && drag.mode == Mode::Lane) {
        let spot = spots[drag.index];
        plot = plot.child(div().absolute().left(px(spot.left)).top(px(spot.top)).w(px(spot.width)).h(px(BAR_H))
            .rounded(px(if skin.clean { 4. } else { 6. })).bg(skin.card)
            .shadow(vec![shade(6., 16., -6., hue(0x00000038))]));
    }
    plot = plot.child(draw::layer(state.origin.clone(), plot_paint)).children(tick_labels(scale, skin)).children(faces)
        .child(end_line(end_x))
        .child(hint(skin, hint_op(state.hint_at, now)))
        .child(pill(model.now.end_at - model.base.end_at, end_x, sample_slide(state.pill_y, now) as f32, sample_slide(state.pill_op, now) as f32, skin.text, skin.clean));
    if let Some(index) = state.selected {
        let (op, dy) = card_in(state.card_at.unwrap_or(now), now);
        let spot = spots[index];
        plot = plot.child(card(index, model.lanes[index], model.dur[index], model.now.slack[index], model.now.crit[index], spot.left, spot.top, skin, op, dy));
    }
    div().relative().h(px(BODY))
        .child(div().absolute().left(px(0.)).top(px(0.)).w(px(LAB)).h(px(AXIS)).flex().items_center().pl(px(16.))
            .text_size(px(10.)).line_height(px(AXIS)).font_weight(FontWeight::MEDIUM).text_color(skin.muted).child("AGENT"))
        .children(lanes)
        .child(plot)
        .into_any_element()
}
