//! Rate Limit Planner — the day's load, and Spread out to drop the peak.
//!
//! The gallery calls `tick` every 50ms. The demo waits 660ms, then slides Lead
//! research between 11:00 and 14:50 by 5 minutes every 110ms, holding 1.54s at
//! each end. The load lines chase that target the way the preview's frames do
//! (20% of the gap, three times per 50ms). A click or key sets `auto` off and
//! leaves the runs where they are. Spread out, Move to, and Add run glide the
//! bars for 700ms; a drag follows the pointer.

use std::cell::RefCell;
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::rate_limit_planner_draw::Spot;

pub(crate) const DAY: i32 = 1440;
pub(crate) const START: i32 = 6 * 60;
pub(crate) const NOW: i32 = 10 * 60 + 30;
pub(crate) const CHECK: i32 = 23 * 60;
pub(crate) const LIMIT: f64 = 120_000.;
pub(crate) const BUFFER: f64 = 0.8;
pub(crate) const CARD: f32 = 760.;
pub(crate) const WHO: f32 = 196.;
pub(crate) const CHART_W: f32 = 548.;
pub(crate) const CHART_H: f32 = 132.;
pub(crate) const LANE: f32 = 34.;
pub(crate) const SAMPLES: usize = 138;
const LO: i32 = 11 * 60;
const HI: i32 = 14 * 60 + 50;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Days {
    Daily,
    Weekdays,
    Weekend,
}

#[derive(Clone)]
pub(crate) struct Run {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) at: i32,
    pub(crate) peak: f64,
    pub(crate) rise: f64,
    pub(crate) half: f64,
    days: Days,
}

#[derive(Clone)]
struct Bar {
    id: String,
    from_l: f32,
    to_l: f32,
    from_w: f32,
    to_w: f32,
    started: f32,
}

#[derive(Clone)]
pub(crate) struct Drag {
    pub(crate) id: String,
    pub(crate) offset: f32,
}

pub(crate) struct Readout {
    pub(crate) count: usize,
    pub(crate) amount: f64,
    pub(crate) peak: f64,
    pub(crate) peak_at: i32,
    pub(crate) over: Vec<(i32, i32)>,
    pub(crate) over_without: bool,
    pub(crate) ratio: Option<f64>,
    pub(crate) forecast_peak: f64,
    pub(crate) forecast_at: i32,
    pub(crate) checkpoint_load: f64,
    pub(crate) fit: Option<i32>,
    pub(crate) name: String,
    pub(crate) missing: bool,
}

pub(super) struct RateLimitPlannerState {
    pub(super) auto: bool,
    pub(crate) runs: Vec<Run>,
    pub(crate) selected: String,
    pub(crate) actual: Vec<f64>,
    pub(crate) shown_total: Vec<f32>,
    pub(crate) shown_sel: Vec<f32>,
    bars: Vec<Bar>,
    pub(crate) clock: f32,
    pub(crate) script_acc: f32,
    pub(crate) script_at: i32,
    pub(crate) script_dir: i32,
    pub(crate) script_wait: u32,
    pub(crate) glide_until: f32,
    pub(crate) fresh: Option<(String, f32)>,
    pub(crate) leaving: Vec<(String, f32)>,
    pub(crate) editor: Option<String>,
    pub(crate) editor_at: f32,
    pub(crate) open_at: Option<(String, f32)>,
    pub(crate) field: Option<u8>,
    pub(crate) draft: String,
    pub(crate) hot: Option<String>,
    pub(crate) icon_hot: Option<String>,
    pub(crate) hold_editor: bool,
    pub(crate) drag: Option<Drag>,
    pub(crate) hover: Option<i32>,
    pub(crate) chart: Arc<Spot>,
    pub(crate) focus: RefCell<Option<FocusHandle>>,
    pub(crate) seq: u32,
}

impl RateLimitPlannerState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            runs: seed(),
            selected: "research".into(),
            actual: Vec::new(),
            shown_total: vec![0.; SAMPLES],
            shown_sel: vec![0.; SAMPLES],
            bars: Vec::new(),
            clock: 0.,
            script_acc: 0.,
            script_at: LO,
            script_dir: 1,
            script_wait: 6,
            glide_until: 0.,
            fresh: None,
            leaving: Vec::new(),
            editor: None,
            editor_at: 0.,
            open_at: None,
            field: None,
            draft: String::new(),
            hot: None,
            icon_hot: None,
            hold_editor: false,
            drag: None,
            hover: None,
            chart: Spot::new(),
            focus: RefCell::new(None),
            seq: 0,
        };
        state.actual = state.measured();
        state.sync_bars();
        state
    }

    pub(super) fn tick(&mut self) {
        self.clock += 50.;
        self.hold_editor = false;
        if self.auto {
            self.script_acc += 50.;
            while self.script_acc >= 110. {
                self.script_acc -= 110.;
                self.script_step();
            }
        }
        self.ease();
        self.expire();
        self.sync_bars();
    }

    fn script_step(&mut self) {
        if self.script_wait > 0 {
            self.script_wait -= 1;
            return;
        }
        self.script_at += self.script_dir * 5;
        if self.script_at >= HI || self.script_at <= LO {
            self.script_at = self.script_at.clamp(LO, HI);
            self.script_dir = -self.script_dir;
            self.script_wait = 14;
        }
        if let Some(run) = self.runs.iter_mut().find(|run| run.id == "research") {
            run.at = self.script_at;
        }
    }

    fn ease(&mut self) {
        let (total, selected) = self.series();
        blend(&mut self.shown_total, &sample(&total));
        blend(&mut self.shown_sel, &sample(&selected));
    }

    fn expire(&mut self) {
        let now = self.clock;
        let due: Vec<String> = self
            .leaving
            .iter()
            .filter(|(_, at)| now - at >= 240.)
            .map(|(id, _)| id.clone())
            .collect();
        if !due.is_empty() {
            self.runs.retain(|run| !due.iter().any(|id| id == &run.id));
            self.leaving
                .retain(|(id, _)| !due.iter().any(|item| item == id));
            self.glide_until = now + 900.;
            self.ensure_selected();
        }
        if self.fresh.as_ref().is_some_and(|(_, at)| now - at >= 600.) {
            self.fresh = None;
        }
        if let Some((id, at)) = self.open_at.clone() {
            if now >= at {
                self.open_at = None;
                self.open_editor(&id);
            }
        }
    }

    fn measured(&self) -> Vec<f64> {
        let (total, _) = self.series();
        (0..(NOW - START) as usize)
            .map(|n| {
                let t = n as f64;
                total[n] * (1.12 + 0.05 * (t / 7.).sin() + 0.03 * (t / 2.3).sin())
            })
            .collect()
    }

    pub(crate) fn series(&self) -> (Vec<f64>, Vec<f64>) {
        let mut total = vec![0.; DAY as usize];
        let mut selected = vec![0.; DAY as usize];
        for run in self.runs.iter().filter(|run| visible(run)) {
            let start = window_of(run.at);
            deposit(&mut total, run, start);
            if run.id == self.selected {
                deposit(&mut selected, run, start);
            }
        }
        (total, selected)
    }

    pub(crate) fn readout(&self) -> Readout {
        let (total, _) = self.series();
        let mut without = vec![0.; DAY as usize];
        for run in self
            .runs
            .iter()
            .filter(|run| visible(run) && run.id != self.selected)
        {
            deposit(&mut without, run, window_of(run.at));
        }
        let mut peak_i = 0usize;
        let mut amount = 0.;
        for (i, value) in total.iter().enumerate() {
            amount += value;
            if *value > total[peak_i] {
                peak_i = i;
            }
        }
        let mut over: Vec<(i32, i32)> = Vec::new();
        for (i, value) in total.iter().enumerate() {
            if *value <= LIMIT {
                continue;
            }
            let i = i as i32;
            if let Some(last) = over.last_mut() {
                if last.1 == i - 1 {
                    last.1 = i;
                    continue;
                }
            }
            over.push((i, i));
        }
        let over_without = without.iter().any(|value| *value > LIMIT);
        let now = window_of(NOW);
        let ratio = forecast(&self.actual, &total, now);
        let found = self
            .runs
            .iter()
            .find(|run| run.id == self.selected && visible(run));
        let name = found
            .map(|run| run.name.clone())
            .unwrap_or_else(|| "this run".into());
        let fit = found
            .filter(|run| !over.is_empty() && !over_without && !started(run.at))
            .and_then(|run| fit_at(run, &without));
        Readout {
            count: self.runs.iter().filter(|run| visible(run)).count(),
            amount,
            peak: total[peak_i],
            peak_at: peak_i as i32 + START,
            over,
            over_without,
            ratio: ratio.map(|(ratio, _, _)| ratio),
            forecast_peak: ratio.map(|(_, peak, _)| peak).unwrap_or(0.),
            forecast_at: ratio.map(|(_, _, at)| at + START).unwrap_or(0),
            checkpoint_load: total[window_of(CHECK) as usize],
            fit,
            missing: found.is_none(),
            name,
        }
    }

    fn sync_bars(&mut self) {
        let gliding = self.clock < self.glide_until;
        let mut next = Vec::new();
        for run in self.runs.iter().filter(|run| visible(run)) {
            let to_l = window_of(run.at) as f32;
            let to_w = tail(run).min(DAY - window_of(run.at)) as f32;
            if let Some(bar) = self.bars.iter().find(|bar| bar.id == run.id).cloned() {
                let mut bar = bar;
                let changed = (bar.to_l - to_l).abs() > 0.01 || (bar.to_w - to_w).abs() > 0.01;
                if gliding && changed {
                    let (left, width) = bar.visual(self.clock);
                    bar.from_l = left;
                    bar.from_w = width;
                    bar.to_l = to_l;
                    bar.to_w = to_w;
                    bar.started = self.clock;
                } else if !gliding {
                    bar.from_l = to_l;
                    bar.from_w = to_w;
                    bar.to_l = to_l;
                    bar.to_w = to_w;
                    bar.started = -1.;
                }
                next.push(bar);
            } else {
                next.push(Bar {
                    id: run.id.clone(),
                    from_l: to_l,
                    to_l,
                    from_w: to_w,
                    to_w,
                    started: -1.,
                });
            }
        }
        self.bars = next;
    }

    pub(crate) fn bar_minutes(&self, run: &Run) -> (f32, f32) {
        if let Some(bar) = self.bars.iter().find(|bar| bar.id == run.id) {
            return bar.visual(self.clock);
        }
        let start = window_of(run.at);
        (start as f32, tail(run).min(DAY - start) as f32)
    }

    pub(crate) fn set_window(&mut self, id: &str, raw: f32, glide: bool) {
        let Some(at_now) = self.runs.iter().find(|run| run.id == id).map(|run| run.at) else {
            return;
        };
        if started(at_now) {
            return;
        }
        let lo = div_ceil(window_of(NOW), 5) * 5;
        let snapped = ((raw / 5.).round() as i32 * 5).clamp(lo, 1380);
        let at = (snapped + START).rem_euclid(DAY);
        if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
            run.at = at;
        }
        self.glide_until = if glide { self.clock + 900. } else { self.clock };
        self.sync_bars();
    }

    pub(crate) fn spread(&mut self) {
        self.auto = false;
        let now = window_of(NOW);
        let original: Vec<(String, i32)> = self
            .runs
            .iter()
            .map(|run| (run.id.clone(), run.at))
            .collect();
        let movable: Vec<String> = self
            .runs
            .iter()
            .filter(|run| visible(run) && window_of(run.at) >= now)
            .map(|run| run.id.clone())
            .collect();
        if movable.is_empty() {
            return;
        }
        let mut abs = original.clone();
        for _ in 0..3 {
            for id in &movable {
                let mut others = vec![0.; DAY as usize];
                for run in &self.runs {
                    if !visible(run) || run.id == *id {
                        continue;
                    }
                    let at = abs
                        .iter()
                        .find(|(item, _)| item == &run.id)
                        .map(|(_, at)| *at)
                        .unwrap_or(run.at);
                    deposit(&mut others, run, window_of(at));
                }
                let run = self.runs.iter().find(|run| run.id == *id).unwrap().clone();
                let center = original
                    .iter()
                    .find(|(item, _)| item == id)
                    .map(|(_, at)| window_of(*at))
                    .unwrap_or(now);
                let best = search_slot(&run, &others, now, center, 180);
                if let Some(slot) = abs.iter_mut().find(|(item, _)| item == id) {
                    slot.1 = (best + START).rem_euclid(DAY);
                }
            }
        }
        for run in &mut self.runs {
            if let Some((_, at)) = abs.iter().find(|(item, _)| item == &run.id) {
                run.at = *at;
            }
        }
        self.glide_until = self.clock + 900.;
        self.sync_bars();
    }

    pub(crate) fn add(&mut self) {
        self.auto = false;
        let mut peaks: Vec<f64> = self
            .runs
            .iter()
            .filter(|run| visible(run))
            .map(|run| run.peak)
            .collect();
        peaks.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let peak = peaks
            .get(peaks.len() / 2)
            .copied()
            .unwrap_or((LIMIT / 3.).round());
        let run = Run {
            id: String::new(),
            name: "New run".into(),
            at: 0,
            peak,
            rise: 40.,
            half: 70.,
            days: Days::Weekdays,
        };
        let (total, _) = self.series();
        let now = div_ceil(window_of(NOW), 15) * 15;
        let dur = tail(&run);
        let mut found = -1;
        let mut cursor = now;
        while cursor <= DAY - dur && found < 0 {
            let mut ok = true;
            let mut i = cursor;
            while i < cursor + dur && ok {
                ok = total[i as usize] + curve(&run, i - cursor, run.peak) <= LIMIT * BUFFER;
                i += 1;
            }
            if ok {
                found = cursor;
            }
            cursor += 15;
        }
        if found < 0 {
            found = search_slot(&run, &total, now, now, DAY);
        }
        self.seq += 1;
        let id = format!("run-{}", self.seq);
        self.runs.push(Run {
            id: id.clone(),
            at: (found + START).rem_euclid(DAY),
            ..run
        });
        self.selected = id.clone();
        self.fresh = Some((id.clone(), self.clock));
        self.open_at = Some((id, self.clock + 320.));
        self.glide_until = self.clock + 900.;
        self.sync_bars();
    }

    pub(crate) fn remove(&mut self, id: &str) {
        self.auto = false;
        if self.leaving.iter().any(|(item, _)| item == id) {
            return;
        }
        if self.editor.as_deref() == Some(id) {
            self.editor = None;
            self.field = None;
        }
        self.leaving.push((id.to_string(), self.clock));
    }

    fn open_editor(&mut self, id: &str) {
        let Some(run) = self.runs.iter().find(|run| run.id == id) else {
            return;
        };
        self.draft = run.name.clone();
        self.field = Some(0);
        self.editor = Some(id.to_string());
        self.editor_at = self.clock;
        self.selected = id.to_string();
    }

    pub(crate) fn toggle_editor(&mut self, id: &str) {
        self.auto = false;
        self.hold_editor = true;
        if self.editor.as_deref() == Some(id) {
            self.editor = None;
            self.field = None;
            return;
        }
        self.open_editor(id);
    }

    pub(crate) fn focus_field(&mut self, id: &str, index: u8) {
        let Some(run) = self.runs.iter().find(|run| run.id == id).cloned() else {
            return;
        };
        self.hold_editor = true;
        self.field = Some(index);
        self.draft = match index {
            0 => run.name,
            1 => clock(run.at),
            2 => format!("{}", (run.peak / 1000.).round() as i64),
            3 => format!("{}", run.rise.round() as i64),
            _ => format!("{}", run.half.round() as i64),
        };
    }

    fn apply_draft(&mut self) {
        let (Some(index), Some(id)) = (self.field, self.editor.clone()) else {
            return;
        };
        match index {
            0 => {
                if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
                    run.name = self.draft.clone();
                }
            }
            1 => {
                if let Some(mins) = parse_time(&self.draft) {
                    self.set_window(&id, window_of(mins) as f32, true);
                }
            }
            2 => {
                if let Ok(n) = self.draft.parse::<i32>() {
                    if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
                        run.peak = n.max(1) as f64 * 1000.;
                    }
                }
            }
            3 => {
                if let Ok(n) = self.draft.parse::<f64>() {
                    if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
                        run.rise = n.max(1.);
                    }
                }
            }
            _ => {
                if let Ok(n) = self.draft.parse::<f64>() {
                    if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
                        run.half = n.max(5.);
                    }
                }
            }
        }
    }

    pub(crate) fn press_bar(&mut self, id: &str, x: f32) {
        self.auto = false;
        self.selected = id.to_string();
        self.editor = None;
        self.field = None;
        let Some(at) = self.runs.iter().find(|run| run.id == id).map(|run| run.at) else {
            return;
        };
        if started(at) {
            return;
        }
        let (ox, _, w, _) = self.chart.get();
        if w < 1. {
            return;
        }
        let pointer = (x - ox) / w * DAY as f32;
        self.drag = Some(Drag {
            id: id.to_string(),
            offset: pointer - window_of(at) as f32,
        });
    }

    pub(crate) fn pointer(&mut self, x: f32, y: f32) {
        if let Some(drag) = self.drag.clone() {
            self.hover = None;
            let (ox, _, w, _) = self.chart.get();
            if w >= 1. {
                let mins = (x - ox) / w * DAY as f32;
                self.set_window(&drag.id, mins - drag.offset, false);
            }
            return;
        }
        let (ox, oy, w, h) = self.chart.get();
        if w < 1. || x < ox || x > ox + w || y < oy || y > oy + h {
            self.hover = None;
            return;
        }
        let minute = ((x - ox) / w * DAY as f32).floor() as i32;
        self.hover = if (0..DAY).contains(&minute) {
            Some(minute)
        } else {
            None
        };
    }

    pub(crate) fn on_key(&mut self, key: &str, ch: Option<&str>, shift: bool) -> bool {
        self.auto = false;
        if self.editor.is_some() {
            if key == "escape" || key == "enter" {
                self.editor = None;
                self.field = None;
                return true;
            }
            if self.field.is_some() {
                if key == "backspace" || key == "delete" {
                    self.draft.pop();
                    self.apply_draft();
                    return true;
                }
                if let Some(text) = ch {
                    if !text.chars().any(|c| c.is_control()) && self.draft.chars().count() < 48 {
                        self.draft.push_str(text);
                        self.apply_draft();
                    }
                    return true;
                }
            }
        }
        let id = self.selected.clone();
        let Some(at) = self.runs.iter().find(|run| run.id == id).map(|run| run.at) else {
            return false;
        };
        if started(at) {
            return false;
        }
        let step = if shift { 60 } else { 15 };
        match key {
            "right" | "up" => self.set_window(&id, (window_of(at) + step) as f32, false),
            "left" | "down" => self.set_window(&id, (window_of(at) - step) as f32, false),
            "pageup" => self.set_window(&id, (window_of(at) + 60) as f32, false),
            "pagedown" => self.set_window(&id, (window_of(at) - 60) as f32, false),
            "home" => self.set_window(&id, 0., false),
            "end" => self.set_window(&id, DAY as f32, false),
            "enter" => self.open_editor(&id),
            "backspace" | "delete" => self.remove(&id),
            _ => return false,
        }
        true
    }

    fn ensure_selected(&mut self) {
        if self
            .runs
            .iter()
            .any(|run| visible(run) && run.id == self.selected)
        {
            return;
        }
        let now = window_of(NOW);
        let next = self
            .runs
            .iter()
            .find(|run| visible(run) && window_of(run.at) >= now)
            .or_else(|| self.runs.iter().find(|run| visible(run)));
        self.selected = next.map(|run| run.id.clone()).unwrap_or_default();
    }
}

impl Bar {
    fn visual(&self, clock: f32) -> (f32, f32) {
        if self.started < 0. {
            return (self.to_l, self.to_w);
        }
        let t = ease_css(((clock - self.started) / 700.).clamp(0., 1.));
        (
            self.from_l + (self.to_l - self.from_l) * t,
            self.from_w + (self.to_w - self.from_w) * t,
        )
    }
}

fn seed() -> Vec<Run> {
    vec![
        Run {
            id: "triage".into(),
            name: "Inbox triage".into(),
            at: 8 * 60,
            peak: 46_000.,
            rise: 45.,
            half: 70.,
            days: Days::Daily,
        },
        Run {
            id: "research".into(),
            name: "Lead research".into(),
            at: 11 * 60,
            peak: 82_000.,
            rise: 60.,
            half: 90.,
            days: Days::Daily,
        },
        Run {
            id: "report".into(),
            name: "Report writer".into(),
            at: 15 * 60 + 30,
            peak: 74_000.,
            rise: 55.,
            half: 100.,
            days: Days::Daily,
        },
        Run {
            id: "review".into(),
            name: "Code review".into(),
            at: 18 * 60 + 30,
            peak: 36_000.,
            rise: 30.,
            half: 60.,
            days: Days::Daily,
        },
        Run {
            id: "digest".into(),
            name: "Weekly digest".into(),
            at: 19 * 60 + 30,
            peak: 40_000.,
            rise: 40.,
            half: 80.,
            days: Days::Weekend,
        },
    ]
}

pub(crate) fn visible(run: &Run) -> bool {
    run.days != Days::Weekend
}

pub(crate) fn started(at: i32) -> bool {
    window_of(at) < window_of(NOW)
}

pub(crate) fn window_of(at: i32) -> i32 {
    (at - START).rem_euclid(DAY)
}

fn div_ceil(n: i32, d: i32) -> i32 {
    if n <= 0 { 0 } else { (n + d - 1) / d }
}

fn curve(run: &Run, dt: i32, peak: f64) -> f64 {
    if dt < 0 {
        return 0.;
    }
    let rise = run.rise.max(1.);
    let dt = dt as f64;
    if dt < rise {
        let e = dt / rise;
        return peak * e * e * (3. - 2. * e);
    }
    let i = dt - rise;
    peak * 0.5_f64.powf(((i * i + 784.).sqrt() - 28.) / run.half.max(1.))
}

pub(crate) fn tail(run: &Run) -> i32 {
    let mut t = run.rise.max(1.) as i32;
    while t < DAY && curve(run, t, 1.) > 0.12 {
        t += 5;
    }
    t
}

fn deposit(into: &mut [f64], run: &Run, start: i32) {
    let mut a = start;
    while a < DAY {
        let v = curve(run, a - start, run.peak);
        if v < run.peak * 0.002 && a - start > 60 {
            break;
        }
        if (0..DAY).contains(&a) {
            into[a as usize] += v;
        }
        a += 1;
    }
}

fn search_slot(run: &Run, others: &[f64], min_start: i32, current: i32, radius: i32) -> i32 {
    let mut best = current;
    let mut cost = f64::INFINITY;
    let lo = min_start.max(current - radius);
    let hi = (DAY - tail(run)).min(current + radius);
    let mut n = div_ceil(lo.max(0), 15) * 15;
    while n <= hi {
        let mut max_load = 0.0f64;
        let mut r = n;
        while r < DAY {
            let v = curve(run, r - n, run.peak);
            if v < run.peak * 0.01 && r - n > 60 {
                break;
            }
            max_load = max_load.max(others[r as usize] + v);
            r += 1;
        }
        let score = max_load + (n - current).abs() as f64 * 1e-6;
        if score < cost {
            cost = score;
            best = n;
        }
        n += 15;
    }
    best
}

fn fits(run: &Run, start: i32, without: &[f64]) -> bool {
    let mut r = start;
    while r < DAY {
        let v = curve(run, r - start, run.peak);
        if v < 1. && r - start > 60 {
            return true;
        }
        if without[r as usize] + v > LIMIT {
            return false;
        }
        r += 1;
    }
    true
}

fn fit_at(run: &Run, without: &[f64]) -> Option<i32> {
    let current = window_of(run.at);
    let now = window_of(NOW);
    let mut step = 5;
    while step < DAY {
        for cand in [current - step, current + step] {
            if cand >= now && cand < 1380 && fits(run, cand, without) {
                return Some((cand + START).rem_euclid(DAY));
            }
        }
        step += 5;
    }
    None
}

fn forecast(actual: &[f64], total: &[f64], now: i32) -> Option<(f64, f64, i32)> {
    if now < 30 || actual.is_empty() {
        return None;
    }
    let mut measured = 0.;
    let mut planned = 0.;
    for n in (now - 60).max(0)..now.min(actual.len() as i32) {
        measured += actual[n as usize];
        planned += total[n as usize];
    }
    if planned < 1. {
        return None;
    }
    let mut at = now;
    for i in now..DAY {
        if total[i as usize] > total[at as usize] {
            at = i;
        }
    }
    Some((
        measured / planned,
        total[at as usize] * measured / planned,
        at,
    ))
}

fn sample(values: &[f64]) -> Vec<f32> {
    (0..SAMPLES)
        .map(|i| {
            let minute = ((i as f32 / (SAMPLES - 1) as f32) * 1439.).round() as usize;
            (values[minute.min(1439)] / LIMIT) as f32
        })
        .collect()
}

fn blend(shown: &mut [f32], target: &[f32]) {
    for (slot, goal) in shown.iter_mut().zip(target) {
        let delta = goal - *slot;
        if delta.abs() <= 0.0005 {
            *slot = *goal;
        } else {
            *slot += delta * 0.488;
        }
    }
}

pub(crate) fn ease_css(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut u = x;
    for _ in 0..8 {
        let dx = bezier(u, 0.22, 0.36) - x;
        let slope = bezier_slope(u, 0.22, 0.36);
        if slope.abs() < 1e-5 {
            break;
        }
        u = (u - dx / slope).clamp(0., 1.);
    }
    bezier(u, 1., 1.)
}

fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let u = 1. - t;
    3. * u * u * t * p1 + 3. * u * t * t * p2 + t * t * t
}

fn bezier_slope(t: f32, p1: f32, p2: f32) -> f32 {
    let u = 1. - t;
    3. * u * u * p1 + 6. * u * t * (p2 - p1) + 3. * t * t * (1. - p2)
}

pub(crate) fn clock(mins: i32) -> String {
    let t = mins.rem_euclid(DAY);
    format!("{:02}:{:02}", t / 60, t % 60)
}

fn parse_time(text: &str) -> Option<i32> {
    let (h, m) = text.split_once(':')?;
    let h: i32 = h.parse().ok()?;
    let m: i32 = m.parse().ok()?;
    if (0..24).contains(&h) && (0..60).contains(&m) {
        Some(h * 60 + m)
    } else {
        None
    }
}

pub(super) fn rate_limit_planner_view(
    state: &RateLimitPlannerState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    super::rate_limit_planner_draw::view(state, look, cx)
}
