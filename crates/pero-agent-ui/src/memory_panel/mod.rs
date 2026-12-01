//! Memory Panel preview.
//!
//! The gallery calls `tick` every 50ms. The demo clock matches the web script:
//! 700ms pause `short`, 2700ms forget `ts`, 2600ms undo, 2200ms the Projects
//! chip, 2400ms the All chip, then 1800ms pause `short` again. After that
//! cycle the first delay becomes 1800ms. A click sets `auto` to false and
//! drops the pending step. The 320ms forget, the 5s undo, and the 520ms
//! count glide keep running.

mod draw;
mod row;
mod view;

pub(super) use view::memory_panel_view;

use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::*;

use crate::look::Look;

const TICK_MS: u32 = 50;
const DELAYS: [u32; 6] = [700, 2700, 2600, 2200, 2400, 1800];
const NOTE: &str = "The assistant won't use or save memories in new chats. Nothing here is deleted.";

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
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

fn ease_ink(t: f32) -> f32 {
    bezier(t, 0.32, 0.72, 0.24, 1.)
}

fn ease_clean(t: f32) -> f32 {
    bezier(t, 0.22, 1., 0.36, 1.)
}

fn ease_std(t: f32) -> f32 {
    bezier(t, 0.25, 0.1, 0.25, 1.)
}

fn ease_quart(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(4)
}

fn linear(t: f32) -> f32 {
    t
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

#[derive(Clone, Copy)]
struct Skin {
    clean: bool,
    tray: u32,
    card: u32,
    line: u32,
    ink: u32,
    strong: u32,
    text: u32,
    muted: u32,
    faint: u32,
    icon: u32,
    well: u32,
    fill: u32,
    hover: u32,
    track_off: u32,
    track_on: u32,
    red: u32,
    red_bg: u32,
    tag: u32,
    tag_bg: u32,
    solid: u32,
    on_solid: u32,
    width: f32,
    radius: f32,
    rule: f32,
    text_w: f32,
    pad_t: f32,
    pad_b: f32,
    pad_x: f32,
    meta_h: f32,
    meta_mt: f32,
    group_h: f32,
    note_h: f32,
    empty_h: f32,
    form_h: f32,
    icon_btn: f32,
    glyph: f32,
    ease: fn(f32) -> f32,
}

fn skin(look: Look) -> Skin {
    if look == Look::Clean {
        Skin {
            clean: true,
            tray: 0xffffffff,
            card: 0xffffffff,
            line: 0x0000000f,
            ink: 0x000000e0,
            strong: 0x000000ff,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            icon: 0x00000072,
            well: 0x00000008,
            fill: 0x0000000f,
            hover: 0x0000000f,
            track_off: 0x0000001a,
            track_on: 0x0060e2c3,
            red: 0xf04438ff,
            red_bg: 0xf0443814,
            tag: 0x8f6c00ff,
            tag_bg: 0xe8b0001f,
            solid: 0x000000e0,
            on_solid: 0xfcfcfcff,
            width: 400.,
            radius: 10.,
            rule: 0.5,
            text_w: 368.,
            pad_t: 8.,
            pad_b: 7.,
            pad_x: 10.,
            meta_h: 20.,
            meta_mt: 2.,
            group_h: 32.,
            note_h: 58.,
            empty_h: 54.,
            form_h: 66.,
            icon_btn: 28.,
            glyph: 16.,
            ease: ease_clean,
        }
    } else {
        Skin {
            clean: false,
            tray: 0xf0f0f0ff,
            card: 0xffffffff,
            line: 0xecececff,
            ink: 0x171717ff,
            strong: 0x171717ff,
            text: 0x404040ff,
            muted: 0x8f8f8fff,
            faint: 0x8f8f8fff,
            icon: 0x8f8f8fff,
            well: 0xf4f4f5ff,
            fill: 0xf4f4f5ff,
            hover: 0xececeeff,
            track_off: 0xdcdce0ff,
            track_on: 0x171717ff,
            red: 0xc4320aff,
            red_bg: 0xf044381a,
            tag: 0x5f5f66ff,
            tag_bg: 0x6e6e781a,
            solid: 0x171717ff,
            on_solid: 0xffffffff,
            width: 380.,
            radius: 16.,
            rule: 1.,
            text_w: 344.,
            pad_t: 6.,
            pad_b: 5.,
            pad_x: 8.,
            meta_h: 24.,
            meta_mt: 0.,
            group_h: 30.,
            note_h: 62.,
            empty_h: 50.,
            form_h: 70.,
            icon_btn: 26.,
            glyph: 14.,
            ease: ease_ink,
        }
    }
}

#[derive(Clone)]
struct Mem {
    id: String,
    text: String,
    category: String,
    source: String,
    date: String,
    paused: bool,
    pause_n: u32,
}

struct Leave {
    id: String,
    age: u32,
    n: u32,
}

struct Undo {
    mem: Mem,
    index: usize,
    age: u32,
    key: u32,
}

pub(super) struct MemoryPanelState {
    pub(super) auto: bool,
    mems: Vec<Mem>,
    on: bool,
    switch_n: u32,
    switch_age: u32,
    switch_hot: bool,
    filter: Option<String>,
    prev_filter: Option<String>,
    query: String,
    prev_query: String,
    filter_n: u32,
    filter_age: u32,
    hot: Option<String>,
    hot_n: u32,
    icon_hot: Option<String>,
    chip_hot: Option<String>,
    cat_hot: Option<String>,
    list_hot: bool,
    add_hot: bool,
    searching: bool,
    search_n: u32,
    search_age: u32,
    editing: Option<String>,
    draft: String,
    adding: bool,
    add_text: String,
    add_cat: String,
    add_n: u32,
    add_age: u32,
    leaving: Vec<Leave>,
    leave_seq: u32,
    undo: Option<Undo>,
    born: Option<String>,
    born_n: u32,
    born_age: u32,
    glide_total_from: f32,
    glide_total_to: f32,
    glide_paused_from: f32,
    glide_paused_to: f32,
    glide_age: u32,
    step: usize,
    wait: u32,
    cycled: bool,
    mint: u32,
    seq: u32,
    cap: RefCell<String>,
    cap_n: Cell<u32>,
    focus: RefCell<Option<FocusHandle>>,
}

impl MemoryPanelState {
    pub(super) fn new() -> Self {
        let mems = seed();
        let total = mems.len() as f32;
        Self {
            auto: true,
            mems,
            on: true,
            switch_n: 0,
            switch_age: 1_000,
            switch_hot: false,
            filter: None,
            prev_filter: None,
            query: String::new(),
            prev_query: String::new(),
            filter_n: 0,
            filter_age: 1_000,
            hot: None,
            hot_n: 0,
            icon_hot: None,
            chip_hot: None,
            cat_hot: None,
            list_hot: false,
            add_hot: false,
            searching: false,
            search_n: 0,
            search_age: 1_000,
            editing: None,
            draft: String::new(),
            adding: false,
            add_text: String::new(),
            add_cat: String::new(),
            add_n: 0,
            add_age: 1_000,
            leaving: Vec::new(),
            leave_seq: 0,
            undo: None,
            born: None,
            born_n: 0,
            born_age: 1_000,
            glide_total_from: total,
            glide_total_to: total,
            glide_paused_from: 0.,
            glide_paused_to: 0.,
            glide_age: 1_000,
            step: 0,
            wait: 0,
            cycled: false,
            mint: 0,
            seq: 0,
            cap: RefCell::new("rest".into()),
            cap_n: Cell::new(0),
            focus: RefCell::new(None),
        }
    }

    pub(super) fn tick(&mut self) {
        self.switch_age = self.switch_age.saturating_add(TICK_MS);
        self.filter_age = self.filter_age.saturating_add(TICK_MS);
        self.search_age = self.search_age.saturating_add(TICK_MS);
        self.add_age = self.add_age.saturating_add(TICK_MS);
        self.born_age = self.born_age.saturating_add(TICK_MS);
        self.glide_age = self.glide_age.saturating_add(TICK_MS);
        for leave in &mut self.leaving {
            leave.age = leave.age.saturating_add(TICK_MS);
        }
        if let Some(undo) = &mut self.undo {
            undo.age = undo.age.saturating_add(TICK_MS);
        }
        if self.undo.as_ref().is_some_and(|undo| undo.age >= 5_000) {
            self.undo = None;
        }
        self.finish_leaves();
        if !self.auto {
            return;
        }
        self.wait = self.wait.saturating_add(TICK_MS);
        if self.wait >= self.delay() {
            self.fire();
            self.step += 1;
            if self.step >= DELAYS.len() {
                self.step = 0;
                self.cycled = true;
            }
            self.wait = 0;
        }
    }

    fn delay(&self) -> u32 {
        if self.step == 0 && self.cycled { 1_800 } else { DELAYS[self.step.min(DELAYS.len() - 1)] }
    }

    fn fire(&mut self) {
        match self.step {
            0 | 5 => self.toggle_pause("short"),
            1 => self.begin_leave("ts"),
            2 => self.restore(),
            3 => self.pick(4),
            4 => self.pick(1),
            _ => {}
        }
    }

    fn finish_leaves(&mut self) {
        let done: Vec<String> = self.leaving.iter().filter(|leave| leave.age >= 320).map(|leave| leave.id.clone()).collect();
        if done.is_empty() {
            return;
        }
        self.leaving.retain(|leave| leave.age < 320);
        for id in done {
            let Some(idx) = self.mems.iter().position(|mem| mem.id == id) else { continue };
            let mem = self.mems.remove(idx);
            self.seq = self.seq.wrapping_add(1);
            self.undo = Some(Undo { mem, index: idx, age: 0, key: self.seq });
        }
    }

    fn toggle_pause(&mut self, id: &str) {
        let Some(pos) = self.mems.iter().position(|mem| mem.id == id) else { return };
        self.mems[pos].paused = !self.mems[pos].paused;
        self.mems[pos].pause_n = self.mems[pos].pause_n.wrapping_add(1);
        self.set_hot(Some(id.to_string()));
        self.retarget();
    }

    fn begin_leave(&mut self, id: &str) {
        if self.is_leaving(id) || !self.mems.iter().any(|mem| mem.id == id) {
            return;
        }
        if self.editing.as_deref() == Some(id) {
            self.editing = None;
        }
        self.set_hot(None);
        self.leave_seq = self.leave_seq.wrapping_add(1);
        self.leaving.push(Leave { id: id.to_string(), age: 0, n: self.leave_seq });
        self.bump_view();
        self.retarget();
    }

    fn restore(&mut self) {
        let Some(undo) = self.undo.take() else { return };
        let idx = undo.index.min(self.mems.len());
        let cat = undo.mem.category.clone();
        let id = undo.mem.id.clone();
        self.mems.insert(idx, undo.mem);
        if self.filter.as_ref().is_some_and(|filter| filter != &cat) {
            self.set_filter(None);
        }
        self.born = Some(id);
        self.born_n = self.born_n.wrapping_add(1);
        self.born_age = 0;
        self.retarget();
    }

    fn pick(&mut self, nth: usize) {
        let Some(cat) = self.chip_keys().get(nth.wrapping_sub(1)).cloned() else { return };
        self.set_filter(cat);
    }

    fn set_filter(&mut self, next: Option<String>) {
        if self.filter == next {
            return;
        }
        self.bump_view();
        self.filter = next;
    }

    fn set_query(&mut self, next: String) {
        if self.query == next {
            return;
        }
        self.bump_view();
        self.query = next;
    }

    fn bump_view(&mut self) {
        self.prev_filter = self.filter.clone();
        self.prev_query = self.query.clone();
        self.filter_n = self.filter_n.wrapping_add(1);
        self.filter_age = 0;
    }

    fn set_hot(&mut self, id: Option<String>) {
        if self.hot == id {
            return;
        }
        self.hot = id;
        self.hot_n = self.hot_n.wrapping_add(1);
    }

    fn open_search(&mut self) {
        self.set_filter(None);
        if self.searching {
            return;
        }
        self.searching = true;
        self.search_n = self.search_n.wrapping_add(1);
        self.search_age = 0;
    }

    fn close_search(&mut self) {
        self.searching = false;
        self.search_n = self.search_n.wrapping_add(1);
        self.search_age = 0;
        self.set_query(String::new());
    }

    fn open_add(&mut self) {
        self.editing = None;
        self.draft.clear();
        self.add_text.clear();
        self.add_cat = self.filter.clone().unwrap_or_else(|| self.default_cat());
        self.adding = true;
        self.add_n = self.add_n.wrapping_add(1);
        self.add_age = 0;
    }

    fn cancel_add(&mut self) {
        self.adding = false;
        self.add_n = self.add_n.wrapping_add(1);
        self.add_age = 0;
    }

    fn save_add(&mut self) {
        let text = squash(&self.add_text);
        if text.is_empty() {
            return;
        }
        let cat = if self.add_cat.is_empty() { self.default_cat() } else { self.add_cat.clone() };
        if self.filter.as_ref().is_some_and(|filter| filter != &cat) {
            self.set_filter(None);
        }
        if !self.query.trim().is_empty() {
            self.set_query(String::new());
        }
        self.mint = self.mint.wrapping_add(1);
        let id = format!("m-{}", self.mint);
        self.mems.push(Mem {
            id: id.clone(),
            text,
            category: cat,
            source: "You added".into(),
            date: today(),
            paused: false,
            pause_n: 0,
        });
        self.born = Some(id);
        self.born_n = self.born_n.wrapping_add(1);
        self.born_age = 0;
        self.add_text.clear();
        self.adding = false;
        self.add_n = self.add_n.wrapping_add(1);
        self.add_age = 0;
        self.retarget();
    }

    fn start_edit(&mut self, id: &str) {
        let Some(text) = self.mems.iter().find(|mem| mem.id == id).map(|mem| mem.text.clone()) else { return };
        self.draft = text;
        self.editing = Some(id.to_string());
        self.set_hot(Some(id.to_string()));
    }

    fn save_edit(&mut self) {
        let Some(id) = self.editing.clone() else { return };
        let text = squash(&self.draft);
        self.editing = None;
        if text.is_empty() {
            return;
        }
        if let Some(mem) = self.mems.iter_mut().find(|mem| mem.id == id) {
            if mem.text != text {
                mem.text = text;
            }
        }
    }

    fn cancel_edit(&mut self) {
        self.editing = None;
    }

    fn on_key(&mut self, key: &str, ch: Option<&str>, shift: bool) -> bool {
        if self.editing.is_some() {
            return self.type_into(key, ch, shift, true);
        }
        if self.adding {
            return self.type_into(key, ch, shift, false);
        }
        if self.searching {
            if key == "escape" {
                self.close_search();
                return true;
            }
            if key == "backspace" || key == "delete" {
                let mut next = self.query.clone();
                pop_char(&mut next);
                self.set_query(next);
                return true;
            }
            if let Some(text) = typed(key, ch) {
                let mut next = self.query.clone();
                next.push_str(&text);
                self.set_query(next);
                return true;
            }
        }
        false
    }

    fn type_into(&mut self, key: &str, ch: Option<&str>, shift: bool, edit: bool) -> bool {
        if key == "enter" && !shift {
            if edit { self.save_edit(); } else { self.save_add(); }
            return true;
        }
        if key == "escape" {
            if edit { self.cancel_edit(); } else { self.cancel_add(); }
            return true;
        }
        let slot = if edit { &mut self.draft } else { &mut self.add_text };
        if key == "enter" && shift {
            slot.push('\n');
            return true;
        }
        if key == "backspace" || key == "delete" {
            pop_char(slot);
            return true;
        }
        if let Some(text) = typed(key, ch) {
            slot.push_str(&text);
            return true;
        }
        false
    }

    fn live_counts(&self) -> (f32, f32) {
        let mut total = 0.;
        let mut paused = 0.;
        for mem in &self.mems {
            if self.is_leaving(&mem.id) {
                continue;
            }
            total += 1.;
            if mem.paused {
                paused += 1.;
            }
        }
        (total, paused)
    }

    fn shown_counts(&self) -> (f32, f32) {
        let k = ease_quart((self.glide_age as f32 / 520.).clamp(0., 1.));
        (
            self.glide_total_from + (self.glide_total_to - self.glide_total_from) * k,
            self.glide_paused_from + (self.glide_paused_to - self.glide_paused_from) * k,
        )
    }

    fn retarget(&mut self) {
        let (total, paused) = self.live_counts();
        if (total - self.glide_total_to).abs() < 0.01 && (paused - self.glide_paused_to).abs() < 0.01 {
            return;
        }
        let (from_total, from_paused) = self.shown_counts();
        self.glide_total_from = from_total;
        self.glide_paused_from = from_paused;
        self.glide_total_to = total;
        self.glide_paused_to = paused;
        self.glide_age = 0;
    }

    fn is_leaving(&self, id: &str) -> bool {
        self.leaving.iter().any(|leave| leave.id == id)
    }

    fn leave_n(&self, id: &str) -> u32 {
        self.leaving.iter().find(|leave| leave.id == id).map(|leave| leave.n).unwrap_or(0)
    }

    fn matched(&self, mem: &Mem, prev: bool) -> bool {
        if !prev && self.is_leaving(&mem.id) {
            return false;
        }
        let filter = if prev { &self.prev_filter } else { &self.filter };
        let query = if prev { self.prev_query.as_str() } else { self.query.as_str() };
        if let Some(cat) = filter {
            if mem.category != *cat {
                return false;
            }
        }
        let q = query.trim().to_lowercase();
        q.is_empty() || mem.text.to_lowercase().contains(&q) || mem.category.to_lowercase().contains(&q)
    }

    fn categories(&self) -> Vec<String> {
        let mut out = Vec::new();
        for mem in &self.mems {
            if !out.contains(&mem.category) {
                out.push(mem.category.clone());
            }
        }
        out
    }

    fn chip_keys(&self) -> Vec<Option<String>> {
        let mut out = vec![None];
        for cat in self.categories() {
            out.push(Some(cat));
        }
        out
    }

    fn chip_count(&self, cat: Option<&str>) -> usize {
        self.mems.iter().filter(|mem| !self.is_leaving(&mem.id) && cat.map(|name| mem.category == name).unwrap_or(true)).count()
    }

    fn default_cat(&self) -> String {
        self.categories().into_iter().next().unwrap_or_else(|| "General".into())
    }

    fn form_cats(&self) -> Vec<String> {
        let cats = self.categories();
        if cats.is_empty() { vec!["General".into()] } else { cats }
    }

    fn group_open(&self, cat: &str, prev: bool) -> bool {
        self.mems.iter().any(|mem| mem.category == cat && self.matched(mem, prev))
    }

    fn any_visible(&self, prev: bool) -> bool {
        self.mems.iter().any(|mem| self.matched(mem, prev))
    }

    fn listed(&self, mem: &Mem, cat: &str, closing: bool) -> bool {
        if mem.category != cat {
            return false;
        }
        if closing {
            return self.matched(mem, true);
        }
        if self.matched(mem, false) || (self.is_leaving(&mem.id) && self.matched(mem, true)) {
            return true;
        }
        self.filter_n > 0 && self.filter_age < 500 && self.matched(mem, true)
    }

    fn row_h(&self, mem: &Mem, sk: &Skin) -> f32 {
        let editing = self.editing.as_deref() == Some(mem.id.as_str());
        let text = if editing { self.draft.as_str() } else { mem.text.as_str() };
        let pad_b = if editing && sk.clean { 8. } else { sk.pad_b };
        let meta = if editing && sk.clean { 4. + 28. } else { sk.meta_h };
        sk.pad_t + row_lines(text, sk.text_w) as f32 * 20. + sk.meta_mt + meta + pad_b
    }

    fn group_h(&self, cat: &str, closing: bool, sk: &Skin) -> f32 {
        let mut height = sk.group_h;
        for mem in &self.mems {
            if self.listed(mem, cat, closing) {
                height += self.row_h(mem, sk);
            }
        }
        height
    }

    fn cap_kind(&self) -> String {
        if let Some(undo) = &self.undo {
            return format!("forgot-{}", undo.key);
        }
        if self.editing.is_some() {
            return "editing".into();
        }
        if self.adding {
            return "adding".into();
        }
        if let Some(id) = &self.hot {
            if let Some(mem) = self.mems.iter().find(|mem| &mem.id == id) {
                return format!("hot-{}-{}-{}", mem.id, u8::from(mem.paused), u8::from(self.on));
            }
        }
        if !self.on {
            return "off".into();
        }
        "rest".into()
    }

    fn sync_caption(&self) {
        let kind = self.cap_kind();
        let mut slot = self.cap.borrow_mut();
        if *slot != kind {
            if !slot.is_empty() {
                self.cap_n.set(self.cap_n.get().wrapping_add(1));
            }
            *slot = kind;
        }
    }
}

fn seed() -> Vec<Mem> {
    const ROWS: &[(&str, &str, &str, &str, &str)] = &[
        ("ts", "Prefers TypeScript examples over plain JavaScript", "Preferences", "From chat", "Oct 12"),
        ("short", "Likes short answers first, details only when asked", "Preferences", "You added", "Oct 2"),
        ("inter", "Designs with Inter and a 4px spacing grid", "Preferences", "From Figma", "Oct 7"),
        ("role", "Product designer and front-end developer at a small studio", "Work", "From chat", "Sep 28"),
        ("stack", "Ships with React, Vite and Tailwind; deploys on Vercel", "Work", "From chat", "Oct 3"),
        ("notes", "Sends release notes to clients every Friday", "Work", "From chat", "Oct 9"),
        ("fintech", "Redesigning the onboarding flow for a fintech client, due Oct 24", "Projects", "From chat", "Oct 11"),
        ("tokens", "Keeps design tokens in one tokens.json shared with the code", "Projects", "From chat", "Oct 5"),
    ];
    ROWS.iter()
        .map(|(id, text, category, source, date)| Mem {
            id: (*id).into(),
            text: (*text).into(),
            category: (*category).into(),
            source: (*source).into(),
            date: (*date).into(),
            paused: false,
            pause_n: 0,
        })
        .collect()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pop_char(text: &mut String) {
    if let Some((index, _)) = text.char_indices().next_back() {
        text.truncate(index);
    }
}

fn typed(key: &str, ch: Option<&str>) -> Option<String> {
    if let Some(ch) = ch {
        let mut chars = ch.chars();
        if let Some(first) = chars.next() {
            if chars.next().is_none() && !first.is_control() {
                return Some(ch.to_string());
            }
        }
    }
    if key == "space" { Some(" ".into()) } else { None }
}

fn today() -> String {
    let days = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0) as i64;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    const NAME: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {day}", NAME[(month as usize).saturating_sub(1)])
}

pub(super) fn row_lines(text: &str, width: f32) -> u32 {
    let width = (width - 8.).max(40.);
    let mut total = 0u32;
    for piece in text.split('\n') {
        total += wrap_piece(piece, width).max(1);
    }
    total.max(1)
}

fn wrap_piece(text: &str, width: f32) -> u32 {
    if text.is_empty() {
        return 1;
    }
    let mut lines = 1u32;
    let mut cursor = 0.;
    for word in text.split(' ') {
        let word_w = text_px(word, 13.);
        let gap = if cursor == 0. { 0. } else { 13. * 0.33 };
        if cursor > 0. && cursor + gap + word_w > width {
            lines += 1;
            cursor = word_w;
        } else {
            cursor += gap + word_w;
        }
    }
    lines
}

fn text_px(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|ch| {
            size * match ch {
                ' ' => 0.33,
                'i' | 'l' | 'I' | 'j' | 't' | 'f' | 'r' | '.' | ',' | '\'' | '’' => 0.32,
                'm' | 'w' | 'M' | 'W' => 0.92,
                ch if ch.is_uppercase() => 0.70,
                _ => 0.54,
            }
        })
        .sum()
}

