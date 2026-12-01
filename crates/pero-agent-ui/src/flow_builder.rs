//! Flow Builder preview. The gallery clock drives one test run down Self-serve.

macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::time::Duration;
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::flow_builder_mark::*;
use super::gallery::Gallery;
use crate::look::Look;

const CANVAS_W: f32 = 620.;
const CANVAS_H: f32 = 420.;
const TOP: f32 = 24.;
const BOT: f32 = 28.;
const LINK: f32 = 48.;
const LANE_LINK: f32 = 36.;
const END: f32 = 40.;
const END_RUN: f32 = 16.;
const STEM: f32 = 18.;
const LANE_PAD: f32 = 18.;
const HEAD: f32 = 36.;
const FOOT: f32 = 36.;
const ROOT: &str = "root";
const NAME: &str = "Onboard new signups";

#[derive(Clone, Copy, PartialEq, Eq)] enum Kind { Trigger, Action, Agent, Branch, Wait }
#[derive(Clone, Copy, PartialEq, Eq)] enum Tone { Running, Done, #[allow(dead_code)] Failed, Skipped }
#[derive(Clone)] struct Lane { id: String, label: String, steps: Vec<Step> }
#[derive(Clone)] struct Step { id: String, kind: Kind, icon: Option<Glyph>, title: String, detail: String, note: String, paths: Vec<Lane> }
struct Beat { id: String, start: f32, end: f32, skip: Vec<String> }
#[derive(Clone)] struct Menu { lane: String, index: usize, trigger: bool, cursor: usize }
struct Node { id: String, y: f32, h: f32 }
struct Spot { lane: String, index: usize, cx: f32, top: f32, size: f32 }
struct Map { height: f32, nodes: Vec<Node>, spots: Vec<Spot> }
struct Template { kind: Kind, icon: Option<Glyph>, title: &'static str, detail: &'static str, note: &'static str, paths: &'static [&'static str] }

const TEMPLATES: &[Template] = &[
    Template { kind: Kind::Agent, icon: None, title: "Ask an agent", detail: "Reads, sorts, writes", note: "Tell it what to do in a sentence", paths: &[] },
    Template { kind: Kind::Action, icon: Some(Glyph::Mail), title: "Send email", detail: "Gmail", note: "Sends one email", paths: &[] },
    Template { kind: Kind::Action, icon: Some(Glyph::Slack), title: "Post message", detail: "Slack", note: "Posts to a channel", paths: &[] },
    Template { kind: Kind::Action, icon: Some(Glyph::Database), title: "Update record", detail: "Database", note: "Changes one row", paths: &[] },
    Template { kind: Kind::Action, icon: Some(Glyph::Http), title: "HTTP request", detail: "Any API", note: "Calls a URL and keeps the answer", paths: &[] },
    Template { kind: Kind::Branch, icon: None, title: "If / else", detail: "Split into two paths", note: "", paths: &["Yes", "No"] },
    Template { kind: Kind::Wait, icon: None, title: "Wait", detail: "1 hour", note: "", paths: &[] },
];
const TRIGGERS: &[Template] = &[
    Template { kind: Kind::Trigger, icon: Some(Glyph::Webhook), title: "Webhook", detail: "When a request comes in", note: "", paths: &[] },
    Template { kind: Kind::Trigger, icon: Some(Glyph::Schedule), title: "Schedule", detail: "Every day at 9:00", note: "", paths: &[] },
    Template { kind: Kind::Trigger, icon: Some(Glyph::Form), title: "Form submitted", detail: "When someone fills in a form", note: "", paths: &[] },
];

pub(super) struct FlowBuilderState {
    pub(super) auto: bool, clock: f32, scripted: bool, steps: Vec<Step>,
    status: HashMap<String, Tone>, timers: HashMap<String, (f32, Option<f32>)>, beats: Vec<Beat>,
    run_at: f32, running: bool, followed: Option<String>, selected: Option<String>, menu: Option<Menu>,
    removed: Option<(String, f32)>, history: Vec<Vec<Step>>, seq: u32, hot: Option<String>,
    scroll: ScrollHandle, focus: RefCell<Option<FocusHandle>>, clean: Cell<bool>,
}

impl FlowBuilderState {
    pub(super) fn new() -> Self {
        Self {
            auto: true, clock: 0., scripted: false, steps: seed(), status: HashMap::new(), timers: HashMap::new(),
            beats: Vec::new(), run_at: 0., running: false, followed: None, selected: None, menu: None, removed: None,
            history: Vec::new(), seq: 0, hot: None, scroll: ScrollHandle::new(), focus: RefCell::new(None), clean: Cell::new(true),
        }
    }

    pub(super) fn tick(&mut self) {
        self.clock += 50.;
        if self.removed.as_ref().is_some_and(|(_, at)| self.clock - *at >= 6000.) { self.removed = None; }
        if self.running {
            self.advance();
        } else if self.auto && !self.scripted && self.clock >= 1200. && self.flat().len() >= 2 {
            self.scripted = true;
            self.start();
        }
    }

    fn advance(&mut self) {
        let elapsed = self.clock - self.run_at;
        let mut live = false;
        let mut current = None;
        for i in 0..self.beats.len() {
            let id = self.beats[i].id.clone();
            let start = self.beats[i].start;
            let end = self.beats[i].end;
            let skip = self.beats[i].skip.clone();
            if elapsed >= end {
                self.status.insert(id.clone(), Tone::Done);
                self.timers.insert(id, (self.run_at + start, Some(self.run_at + end)));
                for skipped in skip {
                    self.status.insert(skipped.clone(), Tone::Skipped);
                    self.timers.remove(&skipped);
                }
            } else if elapsed >= start {
                live = true;
                current = Some(id.clone());
                self.status.insert(id.clone(), Tone::Running);
                self.timers.insert(id, (self.run_at + start, None));
            } else {
                live = true;
            }
        }
        if !live { self.running = false; }
        if current != self.followed {
            self.followed = current.clone();
            if let Some(id) = current { self.follow(&id); }
        }
    }

    fn start(&mut self) {
        if self.flat().len() < 2 { return; }
        self.scripted = true;
        self.running = true;
        self.run_at = self.clock;
        self.beats = schedule(&self.steps);
        self.status.clear();
        self.timers.clear();
        self.followed = None;
        self.menu = None;
    }

    fn stop(&mut self) {
        self.running = false;
        self.beats.clear();
        self.status.retain(|_, tone| *tone != Tone::Running);
        self.timers.retain(|id, _| self.status.contains_key(id));
        self.followed = None;
    }

    fn busy(&self) -> bool { self.status.values().any(|tone| *tone == Tone::Running) }

    fn flat(&self) -> Vec<String> {
        let mut out = Vec::new();
        step_ids(&self.steps, &mut out);
        out
    }

    fn follow(&self, id: &str) {
        let sk = skin(self.clean.get());
        let map = layout(&self.steps, &sk, self.busy());
        let Some(node) = map.nodes.iter().find(|node| node.id == id) else { return };
        let off = -self.scroll.offset().y.as_f32();
        let bottom = node.y + node.h;
        let next = if bottom > off + CANVAS_H - 24. { bottom - CANVAS_H + 56. } else if node.y < off + 24. { (node.y - 24.).max(0.) } else { off };
        self.scroll.set_offset(point(px(0.), px(-next.clamp(0., (map.height - CANVAS_H).max(0.)))));
    }

    fn remember(&mut self) {
        self.history.push(self.steps.clone());
        if self.history.len() > 20 { self.history.remove(0); }
        self.running = false;
        self.beats.clear();
        self.status.clear();
        self.timers.clear();
        self.followed = None;
        self.menu = None;
    }

    fn insert(&mut self, lane: String, index: usize, tpl: &Template) {
        self.removed = None;
        self.remember();
        self.seq += 1;
        let sid = format!("{}-{:x}{:x}", kind_key(tpl.kind), self.clock as u32, self.seq);
        let mut step = Step { id: sid.clone(), kind: tpl.kind, icon: tpl.icon, title: tpl.title.into(), detail: tpl.detail.into(), note: tpl.note.into(), paths: Vec::new() };
        if tpl.kind == Kind::Branch {
            let names: &[&str] = if tpl.paths.is_empty() { &["Yes", "No"] } else { tpl.paths };
            step.paths = names.iter().enumerate().map(|(i, label)| Lane { id: format!("{sid}-p{i}"), label: (*label).into(), steps: Vec::new() }).collect();
        }
        let Some(list) = lane_mut(&mut self.steps, &lane) else { return };
        let index = index.min(list.len());
        if step.kind == Kind::Branch {
            let tail = list.split_off(index);
            if let Some(first) = step.paths.first_mut() { first.steps = tail; }
            list.push(step);
        } else {
            list.insert(index, step);
        }
        self.selected = Some(sid);
    }

    fn remove(&mut self, id: &str) {
        if self.busy() { return; }
        let Some((lane, index)) = locate(&self.steps, id) else { return };
        if lane == ROOT && index == 0 && self.steps.len() > 1 { return; }
        let title = find(&self.steps, id).map(|step| step.title.clone()).unwrap_or_else(|| "Step".into());
        let id = id.to_string();
        self.remember();
        if let Some(list) = lane_mut(&mut self.steps, &lane) {
            if index < list.len() {
                let gone = list.remove(index);
                let nested = gone.paths.into_iter().next().map(|path| path.steps).unwrap_or_default();
                for (offset, child) in nested.into_iter().enumerate() { list.insert(index + offset, child); }
            }
        }
        self.removed = Some((title, self.clock));
        if self.selected.as_deref() == Some(id.as_str()) { self.selected = None; }
    }

    fn shift(&mut self, dir: isize) {
        if self.busy() { return; }
        let Some(id) = self.selected.clone() else { return };
        let Some((lane, index)) = locate(&self.steps, &id) else { return };
        let Some(list) = lane_ref(&self.steps, &lane) else { return };
        let next = index as isize + dir;
        if next < 0 || next >= list.len() as isize { return; }
        let next = next as usize;
        if lane == ROOT && (index == 0 || next == 0) { return; }
        if list[index].kind == Kind::Branch || list[next].kind == Kind::Branch { return; }
        self.remember();
        if let Some(list) = lane_mut(&mut self.steps, &lane) { list.swap(index, next); }
    }

    fn undo(&mut self) {
        if self.busy() { return; }
        let Some(prev) = self.history.pop() else { return };
        self.steps = prev;
        self.removed = None;
        self.menu = None;
        self.running = false;
        self.beats.clear();
        self.status.clear();
        self.timers.clear();
        self.followed = None;
        if self.selected.as_ref().is_some_and(|id| find(&self.steps, id).is_none()) { self.selected = None; }
    }

    fn select_delta(&mut self, dir: isize) {
        let ids = self.flat();
        if ids.is_empty() { return; }
        let cur = self.selected.as_ref().and_then(|id| ids.iter().position(|item| item == id));
        let next = match cur {
            Some(i) => (i as isize + dir).clamp(0, ids.len() as isize - 1) as usize,
            None => if dir < 0 { ids.len() - 1 } else { 0 },
        };
        self.selected = Some(ids[next].clone());
    }

    fn select_edge(&mut self, first: bool) {
        let ids = self.flat();
        if let Some(id) = if first { ids.first() } else { ids.last() } { self.selected = Some(id.clone()); }
    }

    fn open_menu(&mut self, lane: String, index: usize, trigger: bool) {
        self.auto = false;
        if self.busy() { return; }
        self.menu = Some(Menu { lane, index, trigger, cursor: 0 });
    }

    fn menu_len(&self) -> usize { self.menu.as_ref().map(|menu| if menu.trigger { TRIGGERS.len() } else { TEMPLATES.len() }).unwrap_or(0) }

    fn menu_move(&mut self, dir: isize) {
        let n = self.menu_len() as isize;
        if n == 0 { return; }
        if let Some(menu) = &mut self.menu { menu.cursor = (menu.cursor as isize + dir).rem_euclid(n) as usize; }
    }

    fn menu_pick(&mut self, cursor: usize) {
        let Some(menu) = self.menu.clone() else { return };
        let rows = if menu.trigger { TRIGGERS } else { TEMPLATES };
        let Some(tpl) = rows.get(cursor) else { return };
        self.insert(menu.lane, menu.index, tpl);
    }

    fn pick(&mut self, id: String) {
        self.auto = false;
        self.menu = None;
        self.selected = if self.selected.as_deref() == Some(id.as_str()) { None } else { Some(id) };
    }

    fn on_key(&mut self, key: &str, alt: bool, command: bool, shift: bool) -> bool {
        if self.menu.is_some() {
            self.auto = false;
            match key {
                "up" => self.menu_move(-1),
                "down" => self.menu_move(1),
                "home" => { if let Some(menu) = &mut self.menu { menu.cursor = 0; } }
                "end" => { let last = self.menu_len().saturating_sub(1); if let Some(menu) = &mut self.menu { menu.cursor = last; } }
                "enter" | "space" => { let cursor = self.menu.as_ref().map(|menu| menu.cursor).unwrap_or(0); self.menu_pick(cursor); }
                "escape" | "tab" => self.menu = None,
                _ => return false,
            }
            return true;
        }
        if command && !shift && key == "z" && !self.busy() { self.auto = false; self.undo(); return true; }
        match key {
            "escape" => self.selected.take().is_some().then(|| self.auto = false).is_some(),
            "up" | "down" if alt => { if !self.busy() { self.auto = false; self.shift(if key == "up" { -1 } else { 1 }); } true }
            "up" => { self.auto = false; self.select_delta(-1); true }
            "down" => { self.auto = false; self.select_delta(1); true }
            "home" => { self.auto = false; self.select_edge(true); true }
            "end" => { self.auto = false; self.select_edge(false); true }
            "backspace" | "delete" => { if !self.busy() { if let Some(id) = self.selected.clone() { self.auto = false; self.remove(&id); } } true }
            _ => false,
        }
    }
}

fn seed() -> Vec<Step> {
    vec![
        step("signup", Kind::Trigger, Some(Glyph::Form), "New signup", "Signup form", "Someone signs up on the website", vec![]),
        step("research", Kind::Agent, None, "Research the company", "Claude · web search", "Reads their site, finds size and industry", vec![]),
        step("size", Kind::Branch, None, "Company size", "employees > 200", "", vec![
            lane("enterprise", "Enterprise", vec![
                step("ping", Kind::Action, Some(Glyph::Slack), "Tell sales", "Slack · #new-accounts", "Posts the company brief for sales", vec![]),
                step("deal", Kind::Action, Some(Glyph::Database), "Create deal", "CRM · Inbound pipeline", "Adds a deal with the research attached", vec![]),
            ]),
            lane("self", "Self-serve", vec![
                step("welcome", Kind::Action, Some(Glyph::Mail), "Send welcome email", "Gmail · from Flo", "A personal welcome, written from the research", vec![]),
                step("wait", Kind::Wait, None, "Wait", "2 days", "Gives them time to look around", vec![]),
                step("tips", Kind::Action, Some(Glyph::Mail), "Send tips email", "Gmail · 3 quick wins", "Three things worth trying first", vec![]),
            ]),
        ]),
    ]
}

fn step(id: &str, kind: Kind, icon: Option<Glyph>, title: &str, detail: &str, note: &str, paths: Vec<Lane>) -> Step {
    Step { id: id.into(), kind, icon, title: title.into(), detail: detail.into(), note: note.into(), paths }
}
fn lane(id: &str, label: &str, steps: Vec<Step>) -> Lane { Lane { id: id.into(), label: label.into(), steps } }

fn schedule(steps: &[Step]) -> Vec<Beat> {
    let mut raw = Vec::new();
    walk_beats(steps, &mut raw);
    let mut t = 300f32;
    raw.into_iter().map(|(id, dur, skip)| { let start = t; t += dur; let end = t; t += 120.; Beat { id, start, end, skip } }).collect()
}

fn walk_beats(steps: &[Step], out: &mut Vec<(String, f32, Vec<String>)>) {
    for step in steps {
        let dur = match step.kind { Kind::Agent => 1700., Kind::Wait => 1000., _ => 650. };
        let n = step.paths.len();
        let chosen = if n == 0 { None } else { Some(n.min(2) - 1) };
        let mut skip = Vec::new();
        if let Some(ix) = chosen {
            for (i, path) in step.paths.iter().enumerate() {
                if i == ix { continue; }
                skip.push(path.id.clone());
                step_ids(&path.steps, &mut skip);
            }
        }
        out.push((step.id.clone(), dur, skip));
        if let Some(ix) = chosen { walk_beats(&step.paths[ix].steps, out); }
    }
}

fn step_ids(steps: &[Step], out: &mut Vec<String>) {
    for step in steps { out.push(step.id.clone()); for path in &step.paths { step_ids(&path.steps, out); } }
}

fn find<'a>(steps: &'a [Step], id: &str) -> Option<&'a Step> {
    for step in steps {
        if step.id == id { return Some(step); }
        for path in &step.paths { if let Some(found) = find(&path.steps, id) { return Some(found); } }
    }
    None
}

fn locate(steps: &[Step], id: &str) -> Option<(String, usize)> {
    fn walk(steps: &[Step], lane: &str, id: &str) -> Option<(String, usize)> {
        for (i, step) in steps.iter().enumerate() {
            if step.id == id { return Some((lane.to_string(), i)); }
            for path in &step.paths { if let Some(found) = walk(&path.steps, &path.id, id) { return Some(found); } }
        }
        None
    }
    walk(steps, ROOT, id)
}

fn lane_ref<'a>(steps: &'a [Step], lane: &str) -> Option<&'a [Step]> {
    if lane == ROOT { return Some(steps); }
    for step in steps {
        for path in &step.paths {
            if path.id == lane { return Some(&path.steps); }
            if let Some(found) = lane_ref(&path.steps, lane) { return Some(found); }
        }
    }
    None
}

fn lane_mut<'a>(steps: &'a mut Vec<Step>, lane: &str) -> Option<&'a mut Vec<Step>> {
    if lane == ROOT { return Some(steps); }
    for step in steps.iter_mut() {
        let hit = step.paths.iter().position(|path| path.id == lane);
        if let Some(i) = hit { return Some(&mut step.paths[i].steps); }
        for path in &mut step.paths { if let Some(found) = lane_mut(&mut path.steps, lane) { return Some(found); } }
    }
    None
}

fn kind_key(kind: Kind) -> &'static str {
    match kind { Kind::Trigger => "trigger", Kind::Action => "action", Kind::Agent => "agent", Kind::Branch => "branch", Kind::Wait => "wait" }
}
fn kind_label(kind: Kind, trigger: bool) -> &'static str {
    if trigger { return "Trigger"; }
    match kind { Kind::Trigger => "Trigger", Kind::Action => "Action", Kind::Agent => "Agent", Kind::Branch => "If / else", Kind::Wait => "Wait" }
}
fn blurb(step: &Step, trigger: bool) -> String {
    if trigger { "Starts the flow".into() }
    else if step.kind == Kind::Branch {
        if step.paths.is_empty() { "Splits the flow".into() }
        else {
            let text = step.paths.iter().enumerate().map(|(i, path)| if path.label.is_empty() { format!("Path {}", i + 1) } else { path.label.clone() }).collect::<Vec<_>>().join(" or ");
            format!("Goes on as {text}")
        }
    } else if step.kind == Kind::Wait { "Holds, then carries on".into() }
    else if step.kind == Kind::Agent { "Reads, decides, writes".into() }
    else { "Runs one action".into() }
}
fn plural(n: usize, word: &str) -> String { if n == 1 { format!("{n} {word}") } else { format!("{n} {word}s") } }
fn clock_text(ms: f32) -> String {
    let t = (ms / 1000.).max(0.);
    if t < 10. { format!("{t:.1}s") } else if t < 60. { format!("{}s", t.round() as i32) } else { format!("{}m {:02}s", (t / 60.).floor() as i32, (t % 60.).round() as i32) }
}
fn order_of(steps: &[Step]) -> HashMap<String, usize> {
    fn walk(steps: &[Step], map: &mut HashMap<String, usize>, n: &mut usize) {
        for step in steps { map.insert(step.id.clone(), *n); *n += 1; for path in &step.paths { walk(&path.steps, map, n); } }
    }
    let mut map = HashMap::new();
    let mut n = 0usize;
    walk(steps, &mut map, &mut n);
    map
}
fn span(steps: &[Step], sk: &Skin) -> f32 {
    let mut wide = sk.w;
    for step in steps {
        if step.paths.is_empty() { continue; }
        wide = wide.max(step.paths.iter().map(|path| span(&path.steps, sk) + 28.).sum());
    }
    wide
}
fn layout(steps: &[Step], sk: &Skin, busy: bool) -> Map {
    let mut map = Map { height: 0., nodes: Vec::new(), spots: Vec::new() };
    map.height = place(steps, ROOT, 0., CANVAS_W, TOP, true, sk, busy, &mut map) + BOT;
    map
}
fn place(steps: &[Step], lane: &str, x: f32, col_w: f32, mut y: f32, root: bool, sk: &Skin, busy: bool, map: &mut Map) -> f32 {
    let center = x + col_w / 2.;
    for (i, step) in steps.iter().enumerate() {
        if !root || i > 0 {
            let h = if !root && i == 0 { LANE_LINK } else { LINK };
            map.spots.push(Spot { lane: lane.into(), index: i, cx: center, top: y + (h - sk.plus) / 2., size: sk.plus });
            y += h;
        }
        map.nodes.push(Node { id: step.id.clone(), y, h: sk.card_h() });
        y += sk.card_h();
        if !step.paths.is_empty() { y = place_fork(step, center, y, sk, busy, map); }
    }
    let show_end = if root { steps.last().is_some_and(|step| step.paths.is_empty()) } else { steps.last().map(|step| step.paths.is_empty()).unwrap_or(true) };
    if show_end {
        let h = if busy { END_RUN } else { END };
        map.spots.push(Spot { lane: lane.into(), index: steps.len(), cx: center, top: y + h - sk.plus, size: sk.plus });
        y += h;
    }
    y
}
fn place_fork(step: &Step, center: f32, y: f32, sk: &Skin, busy: bool, map: &mut Map) -> f32 {
    let y = y + STEM;
    let widths: Vec<f32> = step.paths.iter().map(|path| span(&path.steps, sk) + 28.).collect();
    let total: f32 = widths.iter().sum();
    let mut x = center - total / 2.;
    let mut bottom = y;
    for (path, outer) in step.paths.iter().zip(widths) {
        bottom = bottom.max(place(&path.steps, &path.id, x, outer, y + LANE_PAD + sk.pill_h(), false, sk, busy, map));
        x += outer;
    }
    bottom
}
fn rail_kind(i: usize, n: usize) -> Rail {
    if n <= 1 { Rail::Only } else if i == 0 { Rail::First } else if i + 1 == n { Rail::Last } else { Rail::Mid }
}
fn focus_handle(cell: &RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
    if cell.borrow().is_none() { *cell.borrow_mut() = Some(cx.focus_handle()); }
    cell.borrow().clone().unwrap()
}

struct View<'a> { state: &'a FlowBuilderState, sk: &'a Skin, order: &'a HashMap<String, usize>, busy: bool, flat_len: usize }

pub(super) fn flow_builder_view(state: &FlowBuilderState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    state.clean.set(look == Look::Clean);
    let sk = skin(state.clean.get());
    let order = order_of(&state.steps);
    let view = View { state, sk: &sk, order: &order, busy: state.busy(), flat_len: state.flat().len() };
    let focus = focus_handle(&state.focus, cx);
    let map = layout(&state.steps, &sk, view.busy);
    let mut root = div().id("flow-builder").relative().w(px(CANVAS_W)).font_family("Inter").text_size(px(sk.font)).line_height(px(20.)).text_color(sk.text)
        .track_focus(&focus).tab_index(-1)
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _: &MouseDownEvent, window, cx| {
            if let Some(handle) = g.flow_builder.focus.borrow().clone() { handle.focus(window, cx); }
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            let mods = &ev.keystroke.modifiers;
            if g.flow_builder.on_key(ev.keystroke.key.as_str(), mods.alt, mods.platform || mods.control, mods.shift) { cx.stop_propagation(); cx.notify(); }
        }))
        .child(view.head(cx)).child(view.canvas(cx)).child(view.foot(cx));
    if let Some(menu) = view.menu_el(&map, cx) { root = root.child(menu); }
    root.into_any_element()
}

impl<'a> View<'a> {
    fn head(&self, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        div().flex().items_center().justify_between().gap(px(12.)).min_h(px(32.)).mb(px(4.))
            .child(div().flex().items_baseline().gap(px(8.)).min_w_0()
                .child(clip(NAME, sk.name, sk.strong, true).min_w_0())
                .child(div().flex_shrink_0().text_size(px(sk.count)).text_color(sk.muted).font_features(nums()).child(plural(self.flat_len, "step"))))
            .child(self.run_btn(cx)).into_any_element()
    }

    fn run_btn(&self, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let (pl, pr) = if sk.clean { (8., 10.) } else { (11., 14.) };
        let btn = div().h(px(sk.run_h)).pl(px(pl)).pr(px(pr)).gap(px(6.)).flex().items_center().rounded(px(sk.run_r)).text_size(px(sk.run_font)).font_weight(FontWeight::MEDIUM);
        if self.busy {
            let fill = sk.fill;
            return btn.id("flb-stop").bg(sk.card).shadow(card_shadow(sk)).text_color(sk.ink).cursor_pointer().hover(move |el| el.bg(fill))
                .on_click(cx.listener(|g, _, _, cx| { cx.stop_propagation(); g.flow_builder.auto = false; g.flow_builder.stop(); cx.notify(); }))
                .child(glyph(Glyph::Square, 12., sk.ink)).child("Stop").into_any_element();
        }
        let mut btn = btn.id("flb-run").bg(sk.solid).text_color(sk.on_solid).child(glyph(Glyph::Play, 13., sk.on_solid)).child("Run test");
        if self.flat_len >= 2 {
            btn = btn.cursor_pointer().hover(|el| el.opacity(0.88)).on_click(cx.listener(|g, _, _, cx| { cx.stop_propagation(); g.flow_builder.auto = false; g.flow_builder.start(); cx.notify(); }));
        } else { btn = btn.opacity(0.4); }
        btn.into_any_element()
    }

    fn canvas(&self, cx: &mut Context<Gallery>) -> AnyElement {
        let mut flow = div().flex().flex_col().items_center().w_full().min_w(px(CANVAS_W)).pt(px(TOP)).pb(px(BOT)).px(px(16.));
        if self.state.steps.is_empty() { flow = flow.child(self.start_btn(cx)); }
        else { for child in self.nodes(&self.state.steps, ROOT, true, cx) { flow = flow.child(child); } }
        div().id("flb-canvas").w(px(CANVAS_W)).h(px(CANVAS_H)).overflow_y_scroll().track_scroll(&self.state.scroll)
            .on_click(cx.listener(|g, _, _, cx| { g.flow_builder.auto = false; g.flow_builder.selected = None; g.flow_builder.menu = None; cx.notify(); }))
            .child(flow).into_any_element()
    }

    fn nodes(&self, steps: &'a [Step], lane: &str, root: bool, cx: &mut Context<Gallery>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        for (i, step) in steps.iter().enumerate() {
            let mut item = div().flex().flex_col().items_center();
            if !root || i > 0 { item = item.child(self.link_el(lane, i, false, Some(&step.id), cx)); }
            item = item.child(self.step_el(step, i, root, cx));
            if !step.paths.is_empty() { item = item.child(self.fork_el(step, cx)); }
            out.push(item.into_any_element());
        }
        let show_end = if root { steps.last().is_some_and(|step| step.paths.is_empty()) } else { steps.last().map(|step| step.paths.is_empty()).unwrap_or(true) };
        if show_end { out.push(self.link_el(lane, steps.len(), true, None, cx)); }
        out
    }

    fn link_el(&self, lane: &str, index: usize, end: bool, flow: Option<&str>, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let h = if end { if self.busy { END_RUN } else { END } } else if lane != ROOT && index == 0 { LANE_LINK } else { LINK };
        let tone = flow.and_then(|id| self.state.status.get(id).copied());
        let (color, dashed, live) = match tone {
            Some(Tone::Skipped) => (sk.link, true, false),
            Some(Tone::Running) => (sk.hot, false, true),
            Some(Tone::Done) | Some(Tone::Failed) => (sk.hot, false, false),
            _ => (sk.link, false, false),
        };
        let len = if end { (h - 12.).max(2.) } else { h };
        let delay = flow.and_then(|id| self.order.get(id).copied()).unwrap_or(self.flat_len) as u64 * 45;
        let mut link = div().relative().w(px(24.)).h(px(h)).flex().justify_center();
        link = if end { link.items_end() } else { link.items_center() };
        link = link.child(rule(format!("flb-rule-{lane}-{index}-{}", len as i32), delay + 120, len, color, dashed));
        if live { link = link.child(comet(format!("flb-comet-{lane}-{index}"), 48., sk.light)); }
        if lane == ROOT || index > 0 { link = link.child(dot(format!("flb-dot-{lane}-{index}"), delay + 80, 12., sk.card, sk.link)); }
        link.child(self.plus_btn(lane, index, delay + 200, cx)).into_any_element()
    }

    fn plus_btn(&self, lane: &str, index: usize, delay: u64, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let key = format!("p:{lane}:{index}");
        let open = self.state.menu.as_ref().is_some_and(|menu| menu.lane == lane && menu.index == index);
        let hot = open || self.state.hot.as_deref() == Some(key.as_str());
        let plus = sk.plus;
        let lane_id = lane.to_string();
        let hover_key = key.clone();
        let btn = div().id(format!("flb-plus-{lane}-{index}"))
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                let next = if *on { Some(hover_key.clone()) } else { None };
                if g.flow_builder.hot != next { g.flow_builder.hot = next; cx.notify(); }
            }))
            .on_click(cx.listener(move |g, _, _, cx| { cx.stop_propagation(); g.flow_builder.open_menu(lane_id.clone(), index, false); cx.notify(); }))
            .cursor_pointer().flex().items_center().justify_center().rounded_full().bg(sk.card).shadow(plus_shadow(sk, hot))
            .child(glyph(Glyph::Plus, 12., if hot { sk.brand_fg } else { sk.muted }))
            .with_animations(format!("flb-plus-in-{lane}-{index}"), chain(delay, 300, ease_flb), move |el, ix, t| {
                let u = u_at(delay, ix, t);
                el.opacity(u.max(0.001)).size(px(plus * (if hot { 1.15 } else { 1. }) * (0.5 + 0.5 * u)))
            }).into_any_element();
        if self.busy { div().opacity(0.).child(btn).into_any_element() } else { btn }
    }

    fn step_el(&self, step: &'a Step, index: usize, root: bool, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let trigger = root && index == 0;
        let tone = self.state.status.get(&step.id).copied();
        let skipped = tone == Some(Tone::Skipped);
        let selected = self.state.selected.as_deref() == Some(step.id.as_str());
        let dim = self.state.selected.is_some() && !self.busy && !selected;
        let delay = self.order.get(&step.id).copied().unwrap_or(0) as u64 * 45;
        let id = step.id.clone();
        let mut card = div().id(format!("flb-card-{id}"))
            .on_click(cx.listener(move |g, _, _, cx| { cx.stop_propagation(); g.flow_builder.pick(id.clone()); cx.notify(); }))
            .cursor_pointer().w(px(sk.w)).rounded(px(sk.radius));
        if !sk.clean { card = if skipped { card.p(px(sk.pad)).shadow(inset_line(sk.line)) } else { card.p(px(sk.pad)).bg(sk.tray) }; }
        card = card.child(self.face(step, trigger, tone, selected, skipped));
        let mut body = div().relative().w(px(sk.w)).child(card);
        if selected && !self.busy && !(trigger && self.state.steps.len() > 1) { body = body.child(self.remove_btn(&step.id, cx)); }
        let mut outer = div().relative().w(px(sk.w));
        if dim { outer = outer.opacity(0.5); }
        outer.child(rise(format!("flb-in-{}", step.id), delay, body.into_any_element())).into_any_element()
    }

    fn face(&self, step: &Step, trigger: bool, tone: Option<Tone>, selected: bool, skipped: bool) -> AnyElement {
        let sk = self.sk;
        let mut face = div().relative().w_full().h(px(sk.face)).rounded(px(sk.face_r)).overflow_hidden().flex().flex_col().gap(px(6.))
            .pt(px(if sk.clean { 10. } else { 9. })).px(px(10.)).pb(px(if sk.clean { 9. } else { 10. }));
        if skipped { face = face.shadow(inset_line(sk.line)); }
        else {
            face = face.bg(sk.card).shadow(face_shadow(sk, selected, false));
            if !selected { let over = face_shadow(sk, false, true); face = face.hover(move |el| el.shadow(over)); }
        }
        if tone == Some(Tone::Running) { face = face.child(floor(format!("flb-floor-{}", step.id), sk.wave, sk.veil)); }
        face.child(self.top_row(step, trigger, tone, skipped)).child(self.act_line(step, trigger, tone)).child(self.meter(step, tone)).into_any_element()
    }

    fn top_row(&self, step: &Step, trigger: bool, tone: Option<Tone>, skipped: bool) -> AnyElement {
        let sk = self.sk;
        let detail = if step.detail.is_empty() { kind_label(step.kind, trigger).to_string() } else { step.detail.clone() };
        div().h(px(30.)).flex().items_center().gap(px(8.))
            .child(self.tile(step, trigger, tone, skipped))
            .child(div().flex_1().min_w_0().overflow_hidden().flex().flex_col()
                .child(clip(step.title.clone(), sk.title, sk.strong, true).line_height(px(sk.title_lh)))
                .child(clip(detail, sk.detail, sk.muted, false).line_height(px(sk.detail_lh))))
            .child(self.tag(step, trigger, tone)).into_any_element()
    }

    fn tile(&self, step: &Step, trigger: bool, tone: Option<Tone>, skipped: bool) -> AnyElement {
        let sk = self.sk;
        let mut tile = div().size(px(sk.tile)).flex_shrink_0().rounded(px(sk.tile_r)).flex().items_center().justify_center();
        if skipped { tile = tile.shadow(inset_line(sk.line)); }
        else if trigger { tile = tile.bg(sk.solid); }
        else { tile = tile.bg(sk.card).shadow(tile_shadow(sk)); }
        let mark = if step.kind == Kind::Agent { pixels(&step.id, tone == Some(Tone::Running), sk.mark) } else { glyph(step_glyph(step), 14., if trigger && !skipped { sk.on_solid } else { sk.ink }) };
        tile.child(mark).into_any_element()
    }

    fn tag(&self, step: &Step, trigger: bool, tone: Option<Tone>) -> AnyElement {
        let sk = self.sk;
        let (label, bg, fg, icon) = match tone {
            Some(Tone::Running) => ("Running", sk.brand_bg, sk.brand_fg, Some(Glyph::Play)),
            Some(Tone::Done) => ("Passed", sk.ok_bg, sk.ok_fg, Some(Glyph::Check)),
            Some(Tone::Failed) => ("Failed", sk.danger_bg, sk.danger_fg, Some(Glyph::Close)),
            Some(Tone::Skipped) => ("Skipped", sk.fill, sk.text, None),
            None => (kind_label(step.kind, trigger), sk.fill, sk.text, None),
        };
        let pad_r = if sk.clean { 6. } else { 7. };
        let pad_l = if icon.is_some() { if sk.clean { 4. } else { 5. } } else { pad_r };
        let mut tag = div().h(px(18.)).pl(px(pad_l)).pr(px(pad_r)).gap(px(4.)).flex_shrink_0().flex().items_center().rounded(px(sk.tag_r)).bg(bg).text_size(px(11.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(fg);
        if tone == Some(Tone::Running) { tag = tag.child(spin(format!("flb-spin-{}", step.id), fg)); }
        else if let Some(icon) = icon { if icon != Glyph::Play { tag = tag.child(glyph(icon, 11., fg)); } }
        fade_in(format!("flb-tag-{}", step.id), 320, tag.child(label).into_any_element())
    }

    fn act_line(&self, step: &Step, trigger: bool, tone: Option<Tone>) -> AnyElement {
        let sk = self.sk;
        let text = if step.note.is_empty() { blurb(step, trigger) } else { step.note.clone() };
        let line = clip(text, sk.act, if tone == Some(Tone::Failed) { sk.danger_fg } else { sk.text }, false).line_height(px(sk.act_lh));
        if tone == Some(Tone::Running) {
            line.with_animation(format!("flb-shine-{}", step.id), Animation::new(Duration::from_millis(2000)).repeat(), |el, t| {
                el.opacity(if t < 0.5 { 1. - 0.35 * (t / 0.5) } else { 0.65 + 0.35 * ((t - 0.5) / 0.5) })
            }).into_any_element()
        } else { line.into_any_element() }
    }

    fn meter(&self, step: &Step, tone: Option<Tone>) -> AnyElement {
        let sk = self.sk;
        let num = if let Some((start, end)) = self.state.timers.get(&step.id) { clock_text(end.unwrap_or(self.state.clock) - *start) }
            else if matches!(tone, None | Some(Tone::Skipped)) { "–".into() } else { String::new() };
        let mut bar = div().flex_1().h(px(3.)).rounded(px(2.)).bg(sk.fill).overflow_hidden().relative();
        match tone {
            Some(Tone::Running) => {
                let travel = (sk.w - 56.).max(48.);
                let clear = Hsla { a: 0., ..sk.light };
                bar = bar.child(div().absolute().top_0().h(px(3.)).w(px(travel * 0.5))
                    .bg(linear_gradient(90., LinearColorStop { color: clear, percentage: 0. }, LinearColorStop { color: sk.light, percentage: 1. }))
                    .with_animation(format!("flb-sweep-{}", step.id), Animation::new(Duration::from_millis(1100)).repeat().with_easing(ease_io), move |el, t| el.left(px(-travel * 0.5 + t * travel * 1.5))));
            }
            Some(Tone::Done) => bar = bar.child(div().absolute().inset_0().bg(sk.link)),
            Some(Tone::Failed) => bar = bar.child(div().absolute().inset_0().bg(sk.danger)),
            _ => {}
        }
        div().h(px(14.)).flex().items_center().gap(px(8.)).child(bar)
            .child(div().min_w(px(22.)).text_size(px(11.)).line_height(px(14.)).text_color(sk.muted).text_right().font_features(nums()).child(num))
            .into_any_element()
    }

    fn remove_btn(&self, id: &str, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let key = format!("r:{id}");
        let hot = self.state.hot.as_deref() == Some(key.as_str());
        let hover_key = key.clone();
        let remove_id = id.to_string();
        let click_id = remove_id.clone();
        div().id(format!("flb-remove-{remove_id}"))
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                let next = if *on { Some(hover_key.clone()) } else { None };
                if g.flow_builder.hot != next { g.flow_builder.hot = next; cx.notify(); }
            }))
            .on_click(cx.listener(move |g, _, _, cx| { cx.stop_propagation(); g.flow_builder.auto = false; g.flow_builder.remove(&click_id); cx.notify(); }))
            .absolute().top(px(-8.)).right(px(-8.)).size(px(22.)).rounded_full().flex().items_center().justify_center().bg(sk.pop).shadow(pop_shadow(sk)).cursor_pointer()
            .child(glyph(Glyph::Trash, 12., if hot { sk.danger_fg } else { sk.muted }))
            .with_animation(format!("flb-remove-in-{remove_id}"), Animation::new(Duration::from_millis(220)).with_easing(ease_flb), |el, t| el.opacity(t.max(0.001)).size(px(22. * (0.5 + 0.5 * t))))
            .into_any_element()
    }

    fn fork_el(&self, step: &'a Step, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let n = step.paths.len();
        let delay = self.order.get(&step.id).copied().unwrap_or(0) as u64 * 45;
        let mut lanes = div().flex().items_start();
        for (i, path) in step.paths.iter().enumerate() {
            let outer = span(&path.steps, sk) + 28.;
            let skipped = self.state.status.get(&path.id) == Some(&Tone::Skipped);
            let mut lane = div().relative().w(px(outer)).pt(px(LANE_PAD)).px(px(14.)).flex().flex_col().items_center();
            if skipped { lane = lane.opacity(0.5); }
            lane = lane.child(rail(format!("flb-rail-{}-{i}", step.id), delay + 120, outer, rail_kind(i, n), sk.link));
            let mut pill = div().h(px(sk.pill_h())).px(px(if sk.clean { 7. } else { 9. })).flex().items_center().rounded_full().bg(sk.brand_bg).text_size(px(sk.path)).line_height(px(sk.pill_h())).font_weight(FontWeight::MEDIUM).text_color(sk.brand_fg)
                .child(if path.label.is_empty() { format!("Path {}", i + 1) } else { path.label.clone() });
            if skipped { pill = pill.line_through(); }
            lane = lane.child(div().child(pill).with_animations(format!("flb-pill-{}", path.id), chain(200, 300, ease_flb), |el, ix, t| el.opacity(u_at(200, ix, t).max(0.001))));
            for child in self.nodes(&path.steps, &path.id, false, cx) { lane = lane.child(child); }
            lanes = lanes.child(lane);
        }
        div().flex().flex_col().items_center()
            .child(div().relative().w(px(7.)).h(px(STEM)).flex().justify_center().items_start()
                .child(grow(format!("flb-stem-{}", step.id), delay + 120, STEM, div().w(px(1.5)).h(px(STEM)).bg(sk.link).into_any_element()))
                .child(dot(format!("flb-fork-dot-{}", step.id), delay + 80, 3.5, sk.card, sk.link)))
            .child(lanes).into_any_element()
    }

    fn start_btn(&self, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let card = sk.card;
        let link = sk.link;
        div().id("flb-start").on_click(cx.listener(|g, _, _, cx| { cx.stop_propagation(); g.flow_builder.open_menu(ROOT.into(), 0, true); cx.notify(); }))
            .w(px(sk.w)).h(px(sk.start_h)).pl(px(10.)).pr(px(12.)).gap(px(10.)).flex().items_center().rounded(px(sk.radius)).border_1().border_dashed().border_color(sk.hair).cursor_pointer()
            .hover(move |el| el.bg(card).border_color(link))
            .child(div().size(px(sk.tile)).rounded(px(sk.tile_r)).flex().items_center().justify_center().bg(sk.card).shadow(tile_shadow(sk)).child(glyph(Glyph::Plus, 14., sk.ink)))
            .child(div().flex().flex_col().min_w_0()
                .child(div().text_size(px(sk.title)).line_height(px(sk.title_lh)).font_weight(FontWeight::MEDIUM).text_color(sk.strong).child("Add a trigger"))
                .child(div().text_size(px(sk.detail)).line_height(px(sk.detail_lh)).text_color(sk.muted).child("What starts this workflow")))
            .into_any_element()
    }

    fn foot(&self, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let mut foot = div().flex().items_center().justify_between().gap(px(8.)).h(px(32.)).mt(px(4.)).text_size(px(12.)).text_color(sk.muted);
        if let Some((title, _)) = &self.state.removed {
            if !self.busy {
                return foot.child(fade_in(format!("flb-note-removed-{title}"), 240, div().flex().items_center().gap(px(8.)).min_w_0().child("Removed ")
                    .child(clip(title.clone(), 12., sk.ink, true)).into_any_element())).child(self.undo_btn(cx)).into_any_element();
            }
        }
        if let Some(note) = self.summary() { foot = foot.child(note); }
        foot.into_any_element()
    }

    fn summary(&self) -> Option<AnyElement> {
        let sk = self.sk;
        let ids = self.state.flat();
        let running = ids.iter().find(|id| self.state.status.get(id.as_str()) == Some(&Tone::Running)).cloned();
        let failed = ids.iter().find(|id| self.state.status.get(id.as_str()) == Some(&Tone::Failed)).cloned();
        let passed = !self.busy && !ids.is_empty() && ids.iter().all(|id| self.state.status.contains_key(id));
        let (key, badge, text, bg, fg) = if let Some(id) = running {
            ("run", "Running", find(&self.state.steps, &id).map(|step| step.title.clone()).unwrap_or_default(), sk.brand_bg, sk.brand_fg)
        } else if let Some(id) = failed {
            ("fail", "Failed", format!("at {}", find(&self.state.steps, &id).map(|step| step.title.clone()).unwrap_or_default()), sk.danger_bg, sk.danger_fg)
        } else if passed {
            let n = ids.iter().filter(|id| self.state.status.get(id.as_str()) == Some(&Tone::Done)).count();
            ("pass", "Passed", format!("{} ran", plural(n, "step")), sk.ok_bg, sk.ok_fg)
        } else if self.state.selected.is_some() { return Some(fade_in("flb-note-keys", 240, self.keys().into_any_element())); }
        else if ids.is_empty() { return Some(fade_in("flb-note-empty", 240, div().child("Start with what sets it off").into_any_element())); }
        else { return Some(fade_in("flb-note-hint", 240, div().child("Add steps with the + on each line").into_any_element())); };
        let pad = if sk.clean { 6. } else { 7. };
        Some(fade_in(format!("flb-note-{key}"), 240, div().flex().items_center().gap(px(8.)).min_w_0()
            .child(div().flex_shrink_0().h(px(18.)).px(px(pad)).flex().items_center().rounded(px(sk.tag_r)).line_height(px(18.)).text_size(px(11.)).font_weight(FontWeight::MEDIUM).bg(bg).text_color(fg).child(badge))
            .child(clip(text, 12., sk.muted, false).min_w_0()).into_any_element()))
    }

    fn keys(&self) -> Div {
        let sk = self.sk;
        div().flex().items_center().text_color(sk.muted).child(self.kbd("⌥")).child(self.kbd("↑↓")).child(" moves · ").child(self.kbd("⌫")).child(" removes · ").child(self.kbd("Esc")).child(" deselects")
    }
    fn kbd(&self, text: &str) -> Div {
        let sk = self.sk;
        div().min_w(px(18.)).h(px(16.)).px(px(4.)).mr(px(2.)).rounded(px(4.)).flex().items_center().justify_center().bg(sk.card)
            .shadow(if sk.clean { card_shadow(sk) } else { vec![shade(0., 0., 0., 1., sk.line, false)] }).text_size(px(11.)).line_height(px(16.)).text_color(sk.muted).child(text.to_string())
    }

    fn undo_btn(&self, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let fill = sk.fill;
        let (pl, pr) = if sk.clean { (7., 9.) } else { (9., 12.) };
        div().id("flb-undo").on_click(cx.listener(|g, _, _, cx| { cx.stop_propagation(); g.flow_builder.auto = false; g.flow_builder.undo(); cx.notify(); }))
            .h(px(sk.undo_h)).pl(px(pl)).pr(px(pr)).gap(px(5.)).flex().items_center().rounded(px(sk.undo_r)).bg(sk.card).shadow(card_shadow(sk))
            .text_size(px(if sk.clean { 12. } else { 13. })).font_weight(FontWeight::MEDIUM).text_color(sk.ink).cursor_pointer().hover(move |el| el.bg(fill))
            .child(glyph(Glyph::Undo, 13., sk.ink)).child("Undo").into_any_element()
    }

    fn menu_el(&self, map: &Map, cx: &mut Context<Gallery>) -> Option<AnyElement> {
        let menu = self.state.menu.as_ref()?;
        let spot = map.spots.iter().find(|spot| spot.lane == menu.lane && spot.index == menu.index)?;
        let sk = self.sk;
        let rows = if menu.trigger { TRIGGERS } else { TEMPLATES };
        let scroll_y = -self.state.scroll.offset().y.as_f32();
        let button_top = HEAD + spot.top - scroll_y;
        let button_bottom = button_top + spot.size;
        let section_h = HEAD + CANVAS_H + FOOT;
        let want = (rows.len() as f32 * 44. + 8.).min(300.);
        let below = (section_h - button_bottom - 14.).max(0.);
        let above = (button_top - 14.).max(0.);
        let up = below < want && above > below;
        let max_h = want.min(if up { above } else { below }).clamp(80., 300.);
        let top = if up { button_top - 6. - max_h } else { button_bottom + 6. };
        let menu_w = 248f32.min(CANVAS_W - 16.);
        let left = (spot.cx - menu_w / 2.).clamp(8., CANVAS_W - menu_w - 8.);
        let cursor = menu.cursor;
        let mut list = div().id("flb-menu").absolute().left(px(left)).w(px(menu_w)).max_h(px(max_h)).overflow_y_scroll().p(px(4.)).rounded(px(sk.menu_r)).bg(sk.pop).shadow(pop_shadow(sk));
        for (i, tpl) in rows.iter().enumerate() { list = list.child(self.menu_item(tpl, i, i == cursor, cx)); }
        Some(list.with_animation(format!("flb-menu-in-{}-{}", menu.lane, menu.index), Animation::new(Duration::from_millis(180)).with_easing(ease_flb), move |el, t| {
            el.opacity(t.max(0.001)).top(px(top + (1. - t) * -4.))
        }).into_any_element())
    }

    fn menu_item(&self, tpl: &Template, index: usize, on: bool, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = self.sk;
        let wash = sk.wash;
        div().id(format!("flb-item-{index}-{}", tpl.title))
            .on_hover(cx.listener(move |g, over: &bool, _, cx| {
                if *over { if let Some(menu) = &mut g.flow_builder.menu { if menu.cursor != index { menu.cursor = index; cx.notify(); } } }
            }))
            .on_click(cx.listener(move |g, _, _, cx| { cx.stop_propagation(); g.flow_builder.auto = false; g.flow_builder.menu_pick(index); cx.notify(); }))
            .min_h(px(40.)).px(px(8.)).py(px(4.)).gap(px(10.)).flex().items_center().rounded(px(6.)).bg(if on { wash } else { Hsla::default() }).hover(move |el| el.bg(wash)).cursor_pointer()
            .child(self.menu_icon(tpl))
            .child(div().min_w_0().flex().flex_col()
                .child(clip(tpl.title, sk.menu_title, sk.strong, false).line_height(px(18.)))
                .child(clip(tpl.detail, 11., sk.muted, false).line_height(px(14.))))
            .into_any_element()
    }

    fn menu_icon(&self, tpl: &Template) -> AnyElement {
        let sk = self.sk;
        let mark = if tpl.kind == Kind::Agent { pixels(tpl.title, false, sk.mark) } else { glyph(template_glyph(tpl), 16., sk.ink) };
        div().size(px(24.)).flex_shrink_0().rounded(px(7.)).flex().items_center().justify_center().bg(sk.card).shadow(tile_shadow(sk)).child(mark).into_any_element()
    }
}

fn clip(text: impl Into<String>, size: f32, color: Hsla, medium: bool) -> Div {
    let mut line = div().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(size)).text_color(color);
    if medium { line = line.font_weight(FontWeight::MEDIUM); }
    line.child(text.into())
}
fn step_glyph(step: &Step) -> Glyph {
    step.icon.unwrap_or(match step.kind { Kind::Branch => Glyph::Branch, Kind::Wait => Glyph::Wait, Kind::Trigger => Glyph::Flash, _ => Glyph::Task })
}
fn template_glyph(tpl: &Template) -> Glyph {
    tpl.icon.unwrap_or(match tpl.kind { Kind::Branch => Glyph::Branch, Kind::Wait => Glyph::Wait, Kind::Trigger => Glyph::Flash, _ => Glyph::Task })
}

#[cfg(test)]
mod offsets {
    use super::{schedule, seed};
    #[test]
    fn self_serve_offsets() {
        let beats = schedule(&seed());
        let want = [("signup", 300., 950.), ("research", 1070., 2770.), ("size", 2890., 3540.), ("welcome", 3660., 4310.), ("wait", 4430., 5430.), ("tips", 5550., 6200.)];
        assert_eq!(beats.len(), want.len());
        for (beat, (id, start, end)) in beats.iter().zip(want) {
            assert_eq!(beat.id, id);
            assert_eq!(beat.start, start);
            assert_eq!(beat.end, end);
        }
        assert_eq!(beats[2].skip, ["enterprise", "ping", "deal"]);
    }
}
}
