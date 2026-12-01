//! Agent Cursors. `tick` is the 50ms clock. Accept, reject, resolve, reply, and Accept all set `auto` false. Following a face does not. Doc / Table restarts that tab.

use gpui_kit::prelude::*;
use gpui_kit::*;
use std::collections::HashMap;
use std::time::Duration;

use super::agent_cursors_mark::{
    arrow_mark, check_icon, doc_icon, ease, flow, hue, logo, money, pen, plus_icon, shimmer, skin,
    spin_ring, Hit, Key, Run, Skin, SugBit,
};
use super::gallery::Gallery;
use crate::look::Look;

const TICK: f32 = 50.;
const TITLE: &str = "Pulse 2.0 \u{2013} launch brief";
const WHY: &str = "Teams lose about 40% of their week to status updates. Pulse turns that work into a short daily brief, so nobody has to write one.";
const BESIDE: &str = "The hero is the brief itself: one calm screen a team lead reads on Monday morning. Short, current and written from the work, so the week starts without a status meeting.";
const CODE: &str =
    "const rollout = {\n  waitlist: \"Nov 3\",\n  everyone: \"second week of November\",\n};";
const SHIP: &str = "Launch week: one short post, a demo video and an email to the waitlist.";
const NOTE_N0: &str =
    "Should waitlist and everyone share one date format? I'd use \"Nov 3\" everywhere.";
const NOTE_N1: &str = "Q3 survey of 1,240 teams: 38%, not 40%.";
const TASKS: &str = "Pulse 2.0 \u{2013} launch tasks";
const NOTE_Q: &str = "Draft is in \u{2013} ready for review today.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Title,
    Para,
    Head,
    Item,
    Code,
    Image,
    Table,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Gray,
    Blue,
    Amber,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum LocKind {
    Block(&'static str),
    Cell(u16, u16),
    Add,
    Note(&'static str),
}

#[derive(Clone, Copy)]
struct Pose {
    loc: LocKind,
    at: u16,
    inside: Option<&'static str>,
    select: u16,
    corner: bool,
    held: bool,
    press: bool,
    typing: bool,
    doing: &'static str,
}

fn pose(loc: LocKind, at: u16, doing: &'static str) -> Pose {
    Pose {
        loc,
        at,
        inside: None,
        select: 0,
        corner: false,
        held: false,
        press: false,
        typing: false,
        doing,
    }
}

struct Cell {
    text: String,
    tone: Option<Tone>,
    born: f32,
}
struct Block {
    id: &'static str,
    kind: Kind,
    text: String,
    float_left: bool,
    w0: f32,
    w1: f32,
    w_at: f32,
    rows: Vec<Vec<Cell>>,
    add: bool,
}
#[derive(Clone)]
struct Sug {
    id: &'static str,
    agent: &'static str,
    loc: LocKind,
    at: usize,
    remove: usize,
    insert: String,
    note: &'static str,
}
struct Note {
    id: &'static str,
    agent: &'static str,
    loc: LocKind,
    x: f32,
    y: f32,
    at: Option<u16>,
    text: String,
    open: bool,
    shut: f32,
}
struct Who {
    id: &'static str,
    name: &'static str,
    logo: u8,
    rate: f32,
    pose: Option<Pose>,
    prev: Option<Pose>,
    wave: u32,
    arrive: u32,
    gone: f32,
    cost: Option<f32>,
}
struct Page {
    who: Vec<Who>,
    blocks: Vec<Block>,
    sugs: Vec<Sug>,
    notes: Vec<Note>,
}

pub(super) struct AgentCursorsState {
    pub(super) auto: bool,
    pub(super) following: Option<&'static str>,
    pub(super) tab: usize,
    pub(super) accepted: Vec<&'static str>,
    ms: f32,
    ui: f32,
    cost_at: f32,
    loop_n: u32,
    applied: usize,
    did_accept: bool,
    did_clear: bool,
    doc: Page,
    table: Page,
    hover_sug: Option<&'static str>,
    sug_until: f32,
    hover_note: Option<&'static str>,
    note_until: f32,
    tip: Option<&'static str>,
    reply: String,
}

impl AgentCursorsState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            following: None,
            tab: 0,
            accepted: Vec::new(),
            ms: 0.,
            ui: 0.,
            cost_at: 0.,
            loop_n: 0,
            applied: 0,
            did_accept: false,
            did_clear: false,
            doc: fresh_doc(),
            table: fresh_table(),
            hover_sug: None,
            sug_until: f32::MAX,
            hover_note: None,
            note_until: f32::MAX,
            tip: None,
            reply: String::new(),
        }
    }

    pub(super) fn tick(&mut self) {
        self.ui += TICK;
        if self.ui >= self.sug_until {
            self.hover_sug = None;
        }
        if self.ui >= self.note_until {
            self.hover_note = None;
        }
        let ui = self.ui;
        accrue(
            if self.tab == 0 {
                &mut self.doc
            } else {
                &mut self.table
            },
            ui,
            &mut self.cost_at,
        );
        if !self.auto {
            return;
        }
        self.ms += TICK;
        let ms = self.ms;
        let tab = self.tab;
        let ev = events(tab == 1);
        let mut applied = self.applied;
        {
            let page = if tab == 0 {
                &mut self.doc
            } else {
                &mut self.table
            };
            while applied < ev.len() && ev[applied].0 <= ms {
                apply(page, ev[applied].1, ms, ui);
                applied += 1;
            }
        }
        self.applied = applied;
        if !self.did_accept && ms >= 7600. {
            self.did_accept = true;
            let id = if tab == 0 { "r1" } else { "p1" };
            let ok = accept(
                if tab == 0 {
                    &mut self.doc
                } else {
                    &mut self.table
                },
                id,
            );
            if ok {
                self.accepted.push(id);
            }
        }
        if !self.did_clear && self.ms >= 12800. {
            self.did_clear = true;
            let page = if self.tab == 0 {
                &mut self.doc
            } else {
                &mut self.table
            };
            for w in &mut page.who {
                if let Some(p) = w.pose.take() {
                    w.prev = Some(p);
                    w.gone = ui;
                    w.wave = w.wave.wrapping_add(1);
                }
            }
        }
        if self.ms >= 14400. {
            self.restart();
        }
    }

    fn restart(&mut self) {
        let (following, tab, ui, loop_n) = (
            self.following,
            self.tab,
            self.ui,
            self.loop_n.wrapping_add(1),
        );
        *self = Self::new();
        self.following = following;
        self.tab = tab;
        self.ui = ui;
        self.cost_at = ui;
        self.loop_n = loop_n;
    }

    fn page(&self) -> &Page {
        if self.tab == 0 {
            &self.doc
        } else {
            &self.table
        }
    }
}

fn who(id: &'static str, name: &'static str, logo: u8, rate: f32) -> Who {
    Who {
        id,
        name,
        logo,
        rate,
        pose: None,
        prev: None,
        wave: 0,
        arrive: 0,
        gone: -1.,
        cost: None,
    }
}
fn block(id: &'static str, kind: Kind, text: &str) -> Block {
    Block {
        id,
        kind,
        text: text.to_string(),
        float_left: false,
        w0: 0.,
        w1: 0.,
        w_at: -1.,
        rows: Vec::new(),
        add: false,
    }
}
fn cell(text: &str, tone: Option<Tone>, born: f32) -> Cell {
    Cell {
        text: text.to_string(),
        tone,
        born,
    }
}

fn fresh_doc() -> Page {
    let mut hero = block("hero", Kind::Image, "");
    hero.float_left = true;
    hero.w0 = 0.5;
    hero.w1 = 0.5;
    Page {
        who: vec![
            who("research", "Researcher", 0, 0.011),
            who("designer", "Designer", 1, 0.016),
            who("coder", "Coder", 2, 0.008),
            who("writer", "Writer", 3, 0.006),
        ],
        blocks: vec![
            block("title", Kind::Title, TITLE),
            block("why", Kind::Para, WHY),
            hero,
            block("beside", Kind::Para, BESIDE),
            block("h-roll", Kind::Head, "Rollout"),
            block("code", Kind::Code, CODE),
            block("ship", Kind::Para, SHIP),
            block("h-what", Kind::Head, "What ships"),
            block(
                "i1",
                Kind::Item,
                "Daily briefs for every project, written from the work itself",
            ),
            block(
                "i2",
                Kind::Item,
                "Nudges when a task has been quiet for too long",
            ),
        ],
        sugs: Vec::new(),
        notes: vec![Note {
            id: "n0",
            agent: "coder",
            loc: LocKind::Block("code"),
            x: 0.025,
            y: 12.,
            at: None,
            text: NOTE_N0.into(),
            open: false,
            shut: -1e6,
        }],
    }
}

fn fresh_table() -> Page {
    let mut tasks = block("tasks", Kind::Table, "");
    tasks.add = true;
    let b = |t, tone, born| cell(t, tone, born);
    tasks.rows = vec![
        vec![
            b("Task", None, -1.),
            b("Owner", None, -1.),
            b("Due", None, -1.),
            b("Status", None, -1.),
        ],
        vec![
            b("Write the launch post", None, 0.),
            b("Writer", None, 0.),
            b("Nov 3", None, 0.),
            b("Doing", Some(Tone::Blue), 0.),
        ],
        vec![
            b("Record the demo video", None, 0.),
            b("Designer", None, 0.),
            b("Nov 5", None, 0.),
            b("To do", Some(Tone::Gray), 0.),
        ],
        vec![
            b("Email the waitlist", None, 0.),
            b("Ops", None, 0.),
            b("Nov 12", None, 0.),
            b("To do", Some(Tone::Gray), 0.),
        ],
        vec![
            b("Live Q&A", None, 0.),
            b("\u{2014}", None, 0.),
            b("Nov 14", None, 0.),
            b("Idea", Some(Tone::Amber), 0.),
        ],
    ];
    Page {
        who: vec![
            who("planner", "Planner", 1, 0.012),
            who("analyst", "Analyst", 0, 0.009),
            who("ops", "Ops", 2, 0.007),
            who("reviewer", "Reviewer", 3, 0.005),
        ],
        blocks: vec![block("t-title", Kind::Title, TASKS), tasks],
        sugs: Vec::new(),
        notes: Vec::new(),
    }
}

#[derive(Clone, Copy)]
enum Ev {
    Go(&'static str, Pose),
    Bye(&'static str),
    Wide(&'static str, f32),
    OpenSug(
        &'static str,
        &'static str,
        LocKind,
        usize,
        usize,
        &'static str,
        &'static str,
    ),
    TypeSug(&'static str, &'static str, &'static str, u16, &'static str),
    OpenNote(
        &'static str,
        &'static str,
        LocKind,
        f32,
        f32,
        Option<u16>,
        &'static str,
    ),
    TypeNote(&'static str, &'static str, &'static str, u16, &'static str),
    Fold(&'static str),
    Add(u16),
    TypeCell(u16, u16, &'static str, &'static str, u16, &'static str),
    Arm(&'static str, bool),
}

fn at_of(text: &str, needle: &str) -> usize {
    text.find(needle)
        .map(|b| text[..b].chars().count())
        .unwrap_or(0)
}

fn events(table: bool) -> Vec<(f32, Ev)> {
    let mut ev = Vec::new();
    if !table {
        let (why, code, title, hero) = (
            LocKind::Block("why"),
            LocKind::Block("code"),
            LocKind::Block("title"),
            LocKind::Block("hero"),
        );
        let (a40, brief, date) = (
            at_of(WHY, "about 40%") as u16,
            at_of(TITLE, "brief") as u16,
            at_of(CODE, "second week of November") as u16,
        );
        ev.push((
            400.,
            Ev::Go("research", pose(why, a40, "Checking the numbers")),
        ));
        ev.push((
            650.,
            Ev::Go("designer", pose(hero, 0, "Waiting for the render")),
        ));
        ev.push((
            900.,
            Ev::Go("coder", pose(code, date, "Reading the config")),
        ));
        ev.push((
            1150.,
            Ev::Go("writer", pose(title, brief, "Reading the brief")),
        ));
        let mut sel = pose(why, a40, "Checking the numbers");
        sel.select = 9;
        ev.push((1600., Ev::Go("research", sel)));
        let mut sel = pose(code, date, "Fixing the date");
        sel.select = 23;
        ev.push((2000., Ev::Go("coder", sel)));
        let mut sel = pose(title, brief, "Finding a sharper title");
        sel.select = 5;
        ev.push((2400., Ev::Go("writer", sel)));
        type_sug(
            &mut ev,
            2600.,
            "research",
            "r1",
            why,
            at_of(WHY, "about 40%"),
            9,
            "Q3 survey of 1,240 teams",
            "38%",
            "Fixing the number",
            170.,
        );
        let mut corner = pose(hero, 0, "Resizing the hero");
        corner.corner = true;
        ev.push((2700., Ev::Go("designer", corner)));
        corner.held = true;
        ev.push((3200., Ev::Go("designer", corner)));
        type_sug(
            &mut ev,
            3300.,
            "coder",
            "c1",
            code,
            at_of(CODE, "second week of November"),
            23,
            "Matches the launch calendar",
            "Nov 10",
            "Fixing the date",
            120.,
        );
        ev.push((3550., Ev::Wide("hero", 0.36)));
        type_sug(
            &mut ev,
            4200.,
            "writer",
            "w1",
            title,
            at_of(TITLE, "brief"),
            5,
            "It's a plan with dates now, not a brief",
            "plan",
            "Renaming",
            120.,
        );
        ev.push((4300., Ev::Go("designer", pose(hero, 0, "Looks right"))));
        ev.push((5150., Ev::Bye("writer")));
        type_note(
            &mut ev,
            5400.,
            "research",
            "n1",
            why,
            0.025,
            12.,
            None,
            NOTE_N1,
            "Adding the source",
            36.,
        );
        ev.push((5600., Ev::Bye("designer")));
        ev.push((
            6300.,
            Ev::Go(
                "coder",
                pose(code, at_of(CODE, "waitlist") as u16, "Checking the rest"),
            ),
        ));
        ev.push((8064., Ev::Fold("n1")));
        ev.push((
            8300.,
            Ev::Go(
                "research",
                pose(why, at_of(WHY, "daily brief") as u16, "Done"),
            ),
        ));
        ev.push((8600., Ev::Bye("coder")));
        ev.push((9600., Ev::Bye("research")));
    } else {
        type_sug(
            &mut ev,
            2500.,
            "planner",
            "p1",
            LocKind::Cell(3, 2),
            0,
            6,
            "Matches the rollout config",
            "Nov 10",
            "Fixing the date",
            120.,
        );
        type_sug(
            &mut ev,
            3000.,
            "analyst",
            "a1",
            LocKind::Cell(4, 1),
            0,
            1,
            "Maya ran the last two",
            "Maya",
            "Assigning",
            110.,
        );
        type_sug(
            &mut ev,
            3500.,
            "ops",
            "o1",
            LocKind::Cell(2, 3),
            0,
            5,
            "The shoot is booked for Tuesday",
            "Doing",
            "Updating the status",
            110.,
        );
        ev.push((
            400.,
            Ev::Go(
                "planner",
                pose(LocKind::Cell(3, 2), 0, "Checking the dates"),
            ),
        ));
        ev.push((
            650.,
            Ev::Go("analyst", pose(LocKind::Cell(4, 1), 0, "Finding an owner")),
        ));
        ev.push((
            900.,
            Ev::Go("ops", pose(LocKind::Cell(2, 3), 0, "Updating the status")),
        ));
        ev.push((
            1150.,
            Ev::Go(
                "reviewer",
                pose(LocKind::Cell(1, 0), 6, "Reading the tasks"),
            ),
        ));
        let mut sel = pose(LocKind::Cell(3, 2), 0, "Fixing the date");
        sel.select = 6;
        ev.push((1600., Ev::Go("planner", sel)));
        let mut sel = pose(LocKind::Cell(4, 1), 0, "Finding an owner");
        sel.select = 1;
        ev.push((1900., Ev::Go("analyst", sel)));
        let mut sel = pose(LocKind::Cell(2, 3), 0, "Updating the status");
        sel.select = 5;
        ev.push((2200., Ev::Go("ops", sel)));
        type_note(
            &mut ev,
            3600.,
            "reviewer",
            "q1",
            LocKind::Cell(1, 0),
            -1.,
            0.,
            Some(6),
            NOTE_Q,
            "Leaving a note",
            38.,
        );
        type_row(
            &mut ev,
            4900.,
            "analyst",
            5,
            ["Press kit", "Designer", "Nov 8", "To do"],
            55.,
        );
        ev.push((
            6200.,
            Ev::Go("reviewer", pose(LocKind::Cell(2, 0), 7, "Reading on")),
        ));
        ev.push((
            6300.,
            Ev::Go(
                "planner",
                pose(LocKind::Cell(4, 2), 0, "Checking the Q&A date"),
            ),
        ));
        ev.push((6304., Ev::Fold("q1")));
        ev.push((7000., Ev::Bye("ops")));
        type_row(
            &mut ev,
            7200.,
            "planner",
            6,
            ["Partner email", "Ops", "Nov 11", "To do"],
            50.,
        );
        ev.push((9000., Ev::Bye("reviewer")));
        ev.push((10200., Ev::Bye("analyst")));
        ev.push((12200., Ev::Bye("planner")));
    }
    ev.sort_by(|a, b| a.0.total_cmp(&b.0));
    ev
}

fn type_sug(
    ev: &mut Vec<(f32, Ev)>,
    t: f32,
    agent: &'static str,
    id: &'static str,
    loc: LocKind,
    at: usize,
    remove: usize,
    note: &'static str,
    text: &'static str,
    doing: &'static str,
    step: f32,
) {
    ev.push((t, Ev::OpenSug(id, agent, loc, at, remove, note, doing)));
    for i in 1..=text.chars().count() {
        ev.push((
            t + 260. + (i as f32 - 1.) * step,
            Ev::TypeSug(id, agent, text, i as u16, doing),
        ));
    }
}
fn type_note(
    ev: &mut Vec<(f32, Ev)>,
    t: f32,
    agent: &'static str,
    id: &'static str,
    loc: LocKind,
    x: f32,
    y: f32,
    at: Option<u16>,
    text: &'static str,
    doing: &'static str,
    step: f32,
) {
    ev.push((t, Ev::OpenNote(id, agent, loc, x, y, at, doing)));
    for i in 1..=text.chars().count() {
        ev.push((
            t + 360. + (i as f32 - 1.) * step,
            Ev::TypeNote(id, agent, text, i as u16, doing),
        ));
    }
}
fn type_row(
    ev: &mut Vec<(f32, Ev)>,
    t0: f32,
    agent: &'static str,
    row: u16,
    cells: [&'static str; 4],
    step: f32,
) {
    ev.push((t0, Ev::Arm(agent, false)));
    ev.push((t0 + 650., Ev::Arm(agent, true)));
    ev.push((t0 + 800., Ev::Add(row)));
    let mut s = t0 + 1300.;
    for (col, text) in cells.iter().enumerate() {
        let n = text.chars().count();
        let mut p = pose(LocKind::Cell(row, col as u16), 0, "Adding a task");
        p.typing = true;
        ev.push((s, Ev::Go(agent, p)));
        for i in 1..=n {
            ev.push((
                s + 120. + (i as f32 - 1.) * step,
                Ev::TypeCell(row, col as u16, agent, text, i as u16, "Adding a task"),
            ));
        }
        s += 120. + n as f32 * step + 260.;
    }
    ev.push((s, Ev::Go(agent, pose(LocKind::Cell(row, 0), 0, "Done"))));
}

fn set_pose(page: &mut Page, agent: &str, pose: Pose) {
    let Some(w) = page.who.iter_mut().find(|w| w.id == agent) else {
        return;
    };
    let moved = w.pose.is_none_or(|p| {
        p.loc != pose.loc || p.at != pose.at || p.inside != pose.inside || p.corner != pose.corner
    });
    if w.pose.is_none() {
        w.arrive = w.arrive.wrapping_add(1);
        w.prev = None;
    } else if moved {
        w.prev = w.pose;
    }
    if moved {
        w.wave = w.wave.wrapping_add(1);
    }
    w.pose = Some(pose);
    w.gone = -1.;
}

fn apply(page: &mut Page, ev: Ev, ms: f32, ui: f32) {
    match ev {
        Ev::Go(agent, pose) => set_pose(page, agent, pose),
        Ev::Bye(agent) => {
            if let Some(w) = page.who.iter_mut().find(|w| w.id == agent) {
                if let Some(p) = w.pose.take() {
                    w.prev = Some(p);
                    w.gone = ui;
                    w.wave = w.wave.wrapping_add(1);
                }
            }
        }
        Ev::Wide(id, w) => {
            if let Some(b) = page.blocks.iter_mut().find(|b| b.id == id) {
                b.w0 = b.w1;
                b.w1 = w;
                b.w_at = ms;
            }
        }
        Ev::OpenSug(id, agent, loc, at, remove, note, doing) => {
            page.sugs.push(Sug {
                id,
                agent,
                loc,
                at,
                remove,
                insert: String::new(),
                note,
            });
            let mut p = pose(loc, 0, doing);
            p.inside = Some(id);
            p.typing = true;
            set_pose(page, agent, p);
        }
        Ev::TypeSug(id, agent, text, n, doing) => {
            let loc = page.sugs.iter_mut().find(|s| s.id == id).map(|s| {
                s.insert = text.chars().take(n as usize).collect();
                s.loc
            });
            if let Some(loc) = loc {
                let mut p = pose(loc, n, doing);
                p.inside = Some(id);
                p.typing = true;
                set_pose(page, agent, p);
            }
        }
        Ev::OpenNote(id, agent, loc, x, y, at, doing) => {
            page.notes.push(Note {
                id,
                agent,
                loc,
                x,
                y,
                at,
                text: String::new(),
                open: true,
                shut: -1.,
            });
            let mut p = pose(LocKind::Note(id), 0, doing);
            p.typing = true;
            set_pose(page, agent, p);
        }
        Ev::TypeNote(id, agent, text, n, doing) => {
            if let Some(note) = page.notes.iter_mut().find(|note| note.id == id) {
                note.text = text.chars().take(n as usize).collect();
            } else {
                return;
            }
            let mut p = pose(LocKind::Note(id), n, doing);
            p.typing = true;
            set_pose(page, agent, p);
        }
        Ev::Fold(id) => {
            if let Some(n) = page.notes.iter_mut().find(|n| n.id == id) {
                n.open = false;
                n.shut = ui;
            }
        }
        Ev::Add(row) => {
            if let Some(table) = page.blocks.iter_mut().find(|b| b.kind == Kind::Table) {
                while table.rows.len() <= row as usize {
                    table.rows.push(vec![
                        Cell {
                            text: String::new(),
                            tone: None,
                            born: ms,
                        },
                        Cell {
                            text: String::new(),
                            tone: None,
                            born: ms,
                        },
                        Cell {
                            text: String::new(),
                            tone: None,
                            born: ms,
                        },
                        Cell {
                            text: String::new(),
                            tone: Some(Tone::Gray),
                            born: ms,
                        },
                    ]);
                }
            }
            for w in &mut page.who {
                if let Some(p) = w.pose.as_mut().filter(|p| p.loc == LocKind::Add) {
                    p.press = false;
                }
            }
        }
        Ev::TypeCell(row, col, agent, text, n, doing) => {
            if let Some(cell) = page
                .blocks
                .iter_mut()
                .find(|b| b.kind == Kind::Table)
                .and_then(|b| b.rows.get_mut(row as usize))
                .and_then(|r| r.get_mut(col as usize))
            {
                cell.text = text.chars().take(n as usize).collect();
            }
            let mut p = pose(LocKind::Cell(row, col), n, doing);
            p.typing = true;
            set_pose(page, agent, p);
        }
        Ev::Arm(agent, press) => {
            let mut p = pose(LocKind::Add, 0, "Adding a task");
            p.press = press;
            set_pose(page, agent, p);
        }
    }
}

fn accept(page: &mut Page, id: &str) -> bool {
    let Some(sug) = page.sugs.iter().find(|s| s.id == id).cloned() else {
        return false;
    };
    if let Some(slot) = text_slot(page, sug.loc) {
        *slot = splice(slot, sug.at, sug.remove, &sug.insert);
    }
    let delta = sug.insert.chars().count() as isize - sug.remove as isize;
    page.sugs.retain(|s| s.id != id);
    for s in &mut page.sugs {
        if s.loc == sug.loc && s.at >= sug.at + sug.remove {
            s.at = (s.at as isize + delta).max(0) as usize;
        }
    }
    true
}
fn text_slot(page: &mut Page, loc: LocKind) -> Option<&mut String> {
    match loc {
        LocKind::Block(id) => page
            .blocks
            .iter_mut()
            .find(|b| b.id == id)
            .map(|b| &mut b.text),
        LocKind::Cell(r, c) => page
            .blocks
            .iter_mut()
            .find(|b| b.kind == Kind::Table)
            .and_then(|b| b.rows.get_mut(r as usize))
            .and_then(|row| row.get_mut(c as usize))
            .map(|cell| &mut cell.text),
        _ => None,
    }
}
fn splice(text: &str, at: usize, remove: usize, insert: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let at = at.min(chars.len());
    let end = (at + remove).min(chars.len());
    let mut out: String = chars[..at].iter().collect();
    out.push_str(insert);
    out.extend(chars[end..].iter());
    out
}
fn accrue(page: &mut Page, ui: f32, cost_at: &mut f32) {
    while ui >= *cost_at + 500. {
        *cost_at += 500.;
        let step = *cost_at;
        for w in &mut page.who {
            let Some(pose) = w.pose else { continue };
            let add = w.rate * if pose.typing { 1.8 } else { 1. };
            let base = w.cost.unwrap_or_else(|| 0.04 + unit(w.id, step) * 0.1);
            w.cost = Some(base + add);
        }
    }
}
fn unit(id: &str, step: f32) -> f32 {
    let mut h = step.to_bits();
    for b in id.bytes() {
        h = h.wrapping_mul(16777619).wrapping_add(b as u32);
    }
    (h % 1000) as f32 / 1000.
}

struct Frame {
    loc: LocKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    kind: u8,
    born: f32,
}
struct NoteLay {
    id: &'static str,
    ax: f32,
    ay: f32,
    runs: Vec<Run>,
    hits: Vec<Hit>,
    open_h: f32,
    open_w: f32,
}
struct Laid {
    runs: Vec<Run>,
    hits: Vec<(LocKind, Hit)>,
    frames: Vec<Frame>,
    tops: Vec<(&'static str, f32)>,
    notes: Vec<NoteLay>,
}
#[derive(Clone, Copy)]
struct Spot {
    x: f32,
    y: f32,
    h: f32,
    free: bool,
}

fn shown_frac(b: &Block, ms: f32, clean: bool) -> f32 {
    if b.w_at < 0. {
        return b.w1.clamp(0.2, 1.);
    }
    let t = ((ms - b.w_at) / 620.).clamp(0., 1.);
    (b.w0 + (b.w1 - b.w0) * ease(clean, t)).clamp(0.2, 1.)
}
fn bits_for(page: &Page, loc: LocKind) -> Vec<SugBit<'_>> {
    page.sugs
        .iter()
        .filter(|s| s.loc == loc)
        .map(|s| SugBit {
            id: s.id,
            at: s.at,
            remove: s.remove,
            insert: s.insert.as_str(),
        })
        .collect()
}
fn gap_before(prev: Option<Kind>, kind: Kind, sk: &Skin) -> f32 {
    match (prev, kind) {
        (None, _) => 0.,
        (Some(Kind::Item), Kind::Item) => 4.,
        (Some(Kind::Title), _) => 12.,
        (Some(Kind::Head), _) => 8.,
        (_, Kind::Head) => sk.gap + 10.,
        _ => sk.gap,
    }
}

fn place(page: &Page, sk: &Skin, ms: f32, ts: &TextSystem) -> Laid {
    let mut cache = HashMap::new();
    let mut laid = Laid {
        runs: Vec::new(),
        hits: Vec::new(),
        frames: Vec::new(),
        tops: Vec::new(),
        notes: Vec::new(),
    };
    let content_w = sk.w - sk.pad_x * 2.;
    let mut y = sk.bar + sk.pad_t;
    let mut prev = None;
    let mut i = 0;
    while i < page.blocks.len() {
        let kind = page.blocks[i].kind;
        let id = page.blocks[i].id;
        if kind == Kind::Image && page.blocks[i].float_left {
            y += gap_before(prev, kind, sk);
            let frac = shown_frac(&page.blocks[i], ms, sk.clean);
            let img_w = frac * content_w;
            let beside_w = (content_w - img_w - 24.).max(80.);
            let text_h = if i + 1 < page.blocks.len() {
                let nid = page.blocks[i + 1].id;
                let nkind = page.blocks[i + 1].kind;
                let ntext = page.blocks[i + 1].text.clone();
                lay_text(
                    &mut laid,
                    page,
                    nid,
                    &ntext,
                    nkind,
                    sk.pad_x + img_w + 24.,
                    y,
                    beside_w,
                    sk,
                    ts,
                    &mut cache,
                )
            } else {
                80.
            };
            let ih = text_h.max(48.);
            laid.frames.push(Frame {
                loc: LocKind::Block(id),
                x: sk.pad_x,
                y,
                w: img_w,
                h: ih,
                kind: 1,
                born: -1.,
            });
            laid.tops.push((id, y));
            y += ih;
            i += 1 + usize::from(page.blocks.get(i + 1).is_some());
            prev = Some(Kind::Para);
            continue;
        }
        if kind == Kind::Table {
            y += gap_before(prev, kind, sk);
            laid.tops.push((id, y));
            y += lay_table(
                &mut laid, page, i, sk.pad_x, y, content_w, sk, ts, &mut cache,
            );
            prev = Some(kind);
            i += 1;
            continue;
        }
        y += gap_before(prev, kind, sk);
        laid.tops.push((id, y));
        let text = page.blocks[i].text.clone();
        if kind == Kind::Code {
            let h = lay_text(
                &mut laid,
                page,
                id,
                &text,
                kind,
                sk.pad_x + sk.code_pad_x,
                y + sk.code_pad_y,
                content_w - sk.code_pad_x * 2.,
                sk,
                ts,
                &mut cache,
            );
            let total = h + sk.code_pad_y * 2.;
            laid.frames.push(Frame {
                loc: LocKind::Block(id),
                x: sk.pad_x,
                y,
                w: content_w,
                h: total,
                kind: 2,
                born: -1.,
            });
            y += total;
        } else if kind == Kind::Item {
            laid.runs.push(Run {
                x: sk.pad_x + 2.,
                y,
                w: 12.,
                h: sk.body_lh,
                text: "•".into(),
                kind: 0,
                sug: None,
                face: 0,
                color: if sk.clean { 4 } else { 3 },
                pill: 0,
            });
            y += lay_text(
                &mut laid,
                page,
                id,
                &text,
                kind,
                sk.pad_x + 20.,
                y,
                content_w - 20.,
                sk,
                ts,
                &mut cache,
            );
        } else {
            y += lay_text(
                &mut laid, page, id, &text, kind, sk.pad_x, y, content_w, sk, ts, &mut cache,
            );
        }
        prev = Some(kind);
        i += 1;
    }
    for note in &page.notes {
        lay_note(&mut laid, note, sk, ts, &mut cache);
    }
    laid
}

fn face_of(kind: Kind, sk: &Skin) -> (u8, u8, &'static str, f32, FontWeight, f32) {
    match kind {
        Kind::Title => (1, 1, "Inter", sk.title_px, sk.title_w, sk.title_lh),
        Kind::Head => (2, 1, "Inter", sk.head_px, sk.head_w, sk.head_lh),
        Kind::Code => (3, 2, "Menlo", sk.code_px, FontWeight::NORMAL, sk.code_lh),
        _ => (0, 0, "Inter", sk.body, FontWeight::NORMAL, sk.body_lh),
    }
}
fn lay_text(
    laid: &mut Laid,
    page: &Page,
    id: &'static str,
    text: &str,
    kind: Kind,
    x: f32,
    y: f32,
    max_w: f32,
    sk: &Skin,
    ts: &TextSystem,
    cache: &mut HashMap<(usize, u32, char), f32>,
) -> f32 {
    let (face, color, family, size, weight, lh) = face_of(kind, sk);
    let flowed = flow(
        text,
        &bits_for(page, LocKind::Block(id)),
        x,
        y,
        max_w,
        lh,
        ts,
        pen(ts, family, weight, size),
        size,
        face,
        color,
        0,
        cache,
    );
    let h = flowed.h;
    for hit in flowed.hits {
        laid.hits.push((LocKind::Block(id), hit));
    }
    laid.runs.extend(flowed.runs);
    h
}
fn lay_table(
    laid: &mut Laid,
    page: &Page,
    index: usize,
    x: f32,
    y: f32,
    w: f32,
    sk: &Skin,
    ts: &TextSystem,
    cache: &mut HashMap<(usize, u32, char), f32>,
) -> f32 {
    let rows = page.blocks[index].rows.len();
    let add = page.blocks[index].add;
    let cols = page.blocks[index]
        .rows
        .first()
        .map(|r| r.len())
        .unwrap_or(4)
        .max(1);
    let c0 = w * 0.38;
    let rest = (w - c0) / (cols - 1).max(1) as f32;
    laid.frames.push(Frame {
        loc: LocKind::Block(page.blocks[index].id),
        x,
        y,
        w,
        h: rows as f32 * sk.row_h + if add { sk.foot_h } else { 0. },
        kind: 3,
        born: -1.,
    });
    for ri in 0..rows {
        let born = page.blocks[index].rows[ri]
            .first()
            .map(|c| c.born)
            .unwrap_or(-1.);
        let ry = y + ri as f32 * sk.row_h;
        laid.frames.push(Frame {
            loc: LocKind::Cell(ri as u16, 0),
            x,
            y: ry,
            w,
            h: sk.row_h,
            kind: 4,
            born,
        });
        let mut cx = x;
        for ci in 0..page.blocks[index].rows[ri].len() {
            let cw = if ci == 0 { c0 } else { rest };
            let tone = page.blocks[index].rows[ri][ci].tone;
            let text = page.blocks[index].rows[ri][ci].text.clone();
            let (face, color, pill, size, weight, lh) = cell_face(ri, tone, sk);
            let pad = if pill > 0 {
                if sk.clean {
                    7.
                } else {
                    8.
                }
            } else {
                0.
            };
            let font_id = pen(ts, "Inter", weight, size);
            let loc = LocKind::Cell(ri as u16, ci as u16);
            let flowed = flow(
                &text,
                &bits_for(page, loc),
                cx + 12. + pad,
                ry + (sk.row_h - lh) / 2.,
                (cw - 24.).max(20.),
                lh,
                ts,
                font_id,
                size,
                face,
                color,
                pill,
                cache,
            );
            if text.is_empty() && pill > 0 {
                laid.runs.push(Run {
                    x: cx + 12. + pad,
                    y: ry + (sk.row_h - lh) / 2.,
                    w: 18.,
                    h: lh,
                    text: String::new(),
                    kind: 0,
                    sug: None,
                    face,
                    color,
                    pill,
                });
            }
            for hit in flowed.hits {
                laid.hits.push((loc, hit));
            }
            laid.runs.extend(flowed.runs);
            cx += cw;
        }
    }
    let body = rows as f32 * sk.row_h;
    if add {
        laid.frames.push(Frame {
            loc: LocKind::Add,
            x,
            y: y + body,
            w,
            h: sk.foot_h,
            kind: 5,
            born: -1.,
        });
        laid.hits.push((
            LocKind::Add,
            Hit {
                key: Key::At(0),
                x: x + 32.,
                y: y + body + (sk.foot_h - 20.) / 2.,
                w: 0.,
                h: 20.,
                sug: None,
                kind: 0,
            },
        ));
    }
    body + if add { sk.foot_h } else { 0. }
}
fn cell_face(ri: usize, tone: Option<Tone>, sk: &Skin) -> (u8, u8, u8, f32, FontWeight, f32) {
    if let Some(tone) = tone {
        let (color, pill) = match tone {
            Tone::Blue => (6, 2),
            Tone::Amber => (8, 3),
            Tone::Gray => (9, 1),
        };
        return (
            6,
            color,
            pill,
            if sk.clean { 11.5 } else { 12. },
            FontWeight::MEDIUM,
            if sk.clean { 20. } else { 22. },
        );
    }
    if ri == 0 {
        (
            7,
            3,
            0,
            if sk.clean { 12. } else { 12.5 },
            if sk.clean {
                FontWeight::NORMAL
            } else {
                FontWeight::MEDIUM
            },
            20.,
        )
    } else {
        (
            4,
            2,
            0,
            if sk.clean { 13. } else { 13.5 },
            FontWeight::NORMAL,
            20.,
        )
    }
}
fn lay_note(
    laid: &mut Laid,
    note: &Note,
    sk: &Skin,
    ts: &TextSystem,
    cache: &mut HashMap<(usize, u32, char), f32>,
) {
    let (ax, ay) = note_anchor(laid, note, sk);
    let open_w = (sk.w - 16.).clamp(160., 248.);
    let shift = if note.open {
        (8. - ax).max((sk.w - 8. - (ax + open_w)).min(0.))
    } else {
        0.
    };
    let text_x = if sk.clean { 11. } else { 12. };
    let text_y = if sk.clean { 27. } else { 30. };
    let flowed = flow(
        &note.text,
        &[],
        text_x,
        text_y,
        open_w - if sk.clean { 20. } else { 22. },
        if sk.clean { 20. } else { 19. },
        ts,
        pen(ts, "Inter", FontWeight::NORMAL, 13.),
        13.,
        5,
        5,
        0,
        cache,
    );
    let hits = flowed
        .hits
        .into_iter()
        .map(|mut hit| {
            hit.x += ax + shift;
            hit.y += ay - sk.pin;
            hit
        })
        .collect();
    laid.notes.push(NoteLay {
        id: note.id,
        ax,
        ay,
        runs: flowed.runs,
        hits,
        open_h: flowed.h + if sk.clean { 72. } else { 80. },
        open_w,
    });
}
fn note_anchor(laid: &Laid, note: &Note, sk: &Skin) -> (f32, f32) {
    if let Some(at) = note.at {
        if let Some((_, hit)) = laid
            .hits
            .iter()
            .find(|(loc, hit)| *loc == note.loc && matches!(hit.key, Key::At(i) if i == at))
        {
            return (hit.x, hit.y + 3. + note.y);
        }
    }
    let top = match note.loc {
        LocKind::Block(id) => laid.tops.iter().find(|(n, _)| *n == id).map(|(_, y)| *y),
        _ => None,
    }
    .unwrap_or(sk.bar + sk.pad_t);
    (
        if note.x < 0. {
            24.
        } else {
            sk.w * note.x.clamp(0., 1.)
        },
        top + note.y,
    )
}
fn spot_of(laid: &Laid, pose: &Pose) -> Option<Spot> {
    if let LocKind::Block(id) = pose.loc {
        if let Some(f) = laid
            .frames
            .iter()
            .find(|f| f.kind == 1 && f.loc == LocKind::Block(id))
        {
            return Some(if pose.corner {
                Spot {
                    x: f.x + f.w,
                    y: f.y + f.h,
                    h: 0.,
                    free: true,
                }
            } else {
                Spot {
                    x: f.x + f.w * 0.55,
                    y: f.y + f.h * 0.5,
                    h: 0.,
                    free: true,
                }
            });
        }
    }
    caret_hit(laid, pose.loc, pose.at, pose.inside).map(|(x, y, h)| Spot {
        x,
        y,
        h,
        free: false,
    })
}
fn caret_hit(laid: &Laid, loc: LocKind, at: u16, inside: Option<&str>) -> Option<(f32, f32, f32)> {
    let owned: Vec<&Hit> = if let LocKind::Note(id) = loc {
        laid.notes
            .iter()
            .find(|n| n.id == id)
            .map(|n| n.hits.iter().collect())
            .unwrap_or_default()
    } else {
        laid.hits
            .iter()
            .filter(|(l, _)| *l == loc)
            .map(|(_, h)| h)
            .collect()
    };
    if let Some(id) = inside {
        let ins: Vec<&Hit> = owned
            .iter()
            .copied()
            .filter(|h| matches!(h.key, Key::In(i, _) if i == id))
            .collect();
        let pick = if ins.is_empty() {
            owned
                .iter()
                .copied()
                .filter(|h| h.sug == Some(id) && h.kind == 1)
                .last()
        } else {
            Some(ins[(at as usize).min(ins.len() - 1)])
        };
        if let Some(h) = pick {
            return Some((
                if ins.is_empty() || at as usize >= ins.len() {
                    h.x + h.w
                } else {
                    h.x
                },
                h.y,
                h.h,
            ));
        }
    }
    if let Some(h) = owned
        .iter()
        .copied()
        .find(|h| matches!(h.key, Key::At(i) if i == at))
    {
        return Some((h.x, h.y, h.h));
    }
    owned
        .iter()
        .copied()
        .rev()
        .find(|h| matches!(h.key, Key::At(_)))
        .map(|h| (h.x + h.w, h.y, h.h))
}
fn in_row(frames: &[Frame], y: f32) -> bool {
    frames
        .iter()
        .any(|f| f.kind == 4 && y >= f.y && y < f.y + f.h)
}

pub(super) fn agent_cursors_view(
    state: &AgentCursorsState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let page = state.page();
    let laid = place(page, &sk, state.ms, cx.text_system().as_ref());
    div()
        .id("agent-cursors")
        .w(px(sk.w))
        .font_family("Inter")
        .text_size(px(sk.body))
        .text_color(sk.text)
        .child(tabs(state, &sk, cx))
        .child({
            let mut stage = div()
                .relative()
                .w(px(sk.w))
                .h(px(sk.h))
                .child(sheet(state, page, &laid, &sk, cx));
            for note in &page.notes {
                if let Some(lay) = laid.notes.iter().find(|n| n.id == note.id) {
                    stage = stage.child(pin_el(state, page, note, lay, &sk, cx));
                }
            }
            for w in &page.who {
                if let Some(el) = cursor_el(state, w, &laid, &sk) {
                    stage = stage.child(el);
                }
            }
            if let Some(pop) = pop_el(state, page, &laid, &sk, cx) {
                stage = stage.child(pop);
            }
            stage
        })
        .into_any_element()
}

fn pop_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(12.), hue(0x0000002e))
                .blur_radius(px(28.))
                .spread_radius(px(-10.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(16.), hue(0x00000038))
                .blur_radius(px(32.))
                .spread_radius(px(-12.)),
        ]
    }
}
fn pin_shadow(sk: &Skin, open: bool) -> Vec<BoxShadow> {
    let (y, blur, spread, color) = if open {
        (16., 32., -14., 0x00000066)
    } else {
        (8., 20., -8., 0x00000073)
    };
    vec![
        BoxShadow::new(px(0.), px(0.), sk.soft).spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(y), hue(color))
            .blur_radius(px(blur))
            .spread_radius(px(spread)),
    ]
}
fn clean_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
            .blur_radius(px(1.))
            .spread_radius(px(-1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
    ]
}
fn tab_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        clean_shadow()
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), sk.stroke)
                .spread_radius(px(1.))
                .inset(),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    }
}
fn sheet_shadow(sk: &Skin) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), sk.stroke).spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(1.), hue(if sk.clean { 0x0000000b } else { 0x0000000d }))
            .blur_radius(px(2.)),
        BoxShadow::new(px(0.), px(2.), hue(if sk.clean { 0x0000000d } else { 0x0000000e }))
            .blur_radius(px(10.)),
    ]
}
fn tabs(state: &AgentCursorsState, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .flex()
        .gap(px(6.))
        .mb(px(6.))
        .child(tab_btn("Doc", 0, state, sk, cx))
        .child(tab_btn("Table", 1, state, sk, cx))
}
fn tab_btn(
    label: &'static str,
    tab: usize,
    state: &AgentCursorsState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let on = state.tab == tab;
    div()
        .id(format!("agc-tab-{tab}"))
        .h(px(if sk.clean { 28. } else { 30. }))
        .px(px(if sk.clean { 10. } else { 12. }))
        .rounded(px(if sk.clean { 6. } else { 9. }))
        .flex()
        .items_center()
        .bg(if on { sk.card } else { hue(0x0000000d) })
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if on { sk.ink } else { sk.muted })
        .shadow(if on { tab_shadow(sk) } else { vec![] })
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            if g.agent_cursors.tab != tab {
                g.agent_cursors.tab = tab;
                g.agent_cursors.restart();
            }
            cx.notify();
        }))
        .child(label)
        .into_any_element()
}

fn sheet(
    state: &AgentCursorsState,
    page: &Page,
    laid: &Laid,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut shell = div()
        .absolute()
        .inset_0()
        .rounded(px(sk.sheet_r))
        .bg(sk.sheet)
        .overflow_hidden()
        .shadow(sheet_shadow(sk))
        .child(bar(state, page, sk, cx));
    if !sk.clean {
        shell = shell.child(
            div()
                .absolute()
                .top(px(sk.bar))
                .left(px(4.))
                .right(px(4.))
                .bottom(px(4.))
                .rounded(px(sk.paper_r))
                .bg(sk.card)
                .shadow(vec![
                    BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(1.)),
                    BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
                ]),
        );
    }
    let mut body = div().absolute().inset_0();
    for frame in &laid.frames {
        body = body.child(match frame.kind {
            4 => row_el(state, page, frame, laid, sk, cx),
            _ => frame_el(state, page, frame, sk),
        });
    }
    for (loc, hit) in &laid.hits {
        if in_row(&laid.frames, hit.y) {
            continue;
        }
        if let Some(el) = mark_el(page, *loc, hit, state.following, sk, 0.) {
            body = body.child(el);
        }
    }
    for (i, run) in laid.runs.iter().enumerate() {
        if in_row(&laid.frames, run.y) {
            continue;
        }
        body = body.child(run_el(state, run, i, 0., sk, cx));
    }
    body = body.child(fade(sk));
    let clean = sk.clean;
    shell
        .child(body.with_animation(
            format!("agc-view-{}-{}", state.tab, state.loop_n),
            Animation::new(Duration::from_millis(380)).with_easing(move |t| ease(clean, t)),
            |el, t| el.opacity(t).top(px(4. * (1. - t))),
        ))
        .into_any_element()
}
fn fade(sk: &Skin) -> AnyElement {
    let mut stack = div()
        .absolute()
        .left_0()
        .right_0()
        .top(px(sk.h * 0.5))
        .h(px(sk.h * 0.5));
    for i in 0..6 {
        stack = stack.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(sk.h * 0.5 * i as f32 / 6.))
                .h(px(sk.h * 0.5 / 6. + 1.))
                .bg(sk.page)
                .opacity((i as f32 / 5.).powf(1.35)),
        );
    }
    stack.into_any_element()
}

fn bar(state: &AgentCursorsState, page: &Page, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let n_sug = page.sugs.len();
    let n_type = page
        .who
        .iter()
        .filter(|w| w.pose.is_some_and(|p| p.typing))
        .count();
    let n_here = page.who.iter().filter(|w| w.pose.is_some()).count();
    let label = if n_sug > 0 {
        format!("{n_sug} suggestion{}", if n_sug == 1 { "" } else { "s" })
    } else if n_type > 0 {
        format!("{n_type} typing")
    } else {
        format!("{n_here} here")
    };
    let spent = page
        .who
        .iter()
        .any(|w| w.cost.is_some())
        .then(|| page.who.iter().map(|w| w.cost.unwrap_or(0.)).sum::<f32>());
    let mut people = div().flex().items_center();
    for (i, w) in page.who.iter().enumerate() {
        people = people.child(face_el(state, w, i == 0, sk, cx));
    }
    let mut row = div()
        .relative()
        .h(px(sk.bar))
        .pl(px(if sk.clean { 14. } else { 16. }))
        .pr(px(if sk.clean { 10. } else { 12. }))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(doc_icon(sk.doc))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(if sk.clean { 13. } else { 13.5 }))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.muted)
                .child("Product / Launches"),
        )
        .child(people)
        .child(
            div()
                .flex()
                .items_center()
                .text_size(px(if sk.clean { 12. } else { 12.5 }))
                .line_height(px(if sk.clean { 16. } else { 20. }))
                .text_color(sk.muted)
                .child(label)
                .children(spent.map(|v| {
                    div()
                        .ml(px(8.))
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(sk.strong)
                        .opacity(if v == 0. { 0.35 } else { 1. })
                        .child(money(v))
                })),
        )
        .child(
            div()
                .id("agc-accept-all")
                .h(px(28.))
                .px(px(if sk.clean { 10. } else { 11. }))
                .rounded(px(if sk.clean { 6. } else { 9. }))
                .flex()
                .items_center()
                .bg(sk.solid)
                .text_size(px(if sk.clean { 13. } else { 12.5 }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.on_solid)
                .opacity(if n_sug == 0 { 0.2 } else { 1. })
                .cursor_pointer()
                .on_click(cx.listener(|g, _, _, cx| {
                    let mut got = Vec::new();
                    {
                        let page = if g.agent_cursors.tab == 0 {
                            &mut g.agent_cursors.doc
                        } else {
                            &mut g.agent_cursors.table
                        };
                        let ids: Vec<&str> = page.sugs.iter().map(|s| s.id).collect();
                        for id in ids {
                            if accept(page, id) {
                                got.push(id);
                            }
                        }
                    }
                    if !got.is_empty() {
                        for id in got {
                            if !g.agent_cursors.accepted.contains(&id) {
                                g.agent_cursors.accepted.push(id);
                            }
                        }
                        g.agent_cursors.hover_sug = None;
                        g.agent_cursors.auto = false;
                    }
                    cx.notify();
                }))
                .child("Accept all"),
        );
    if sk.clean {
        row = row.border_b(px(0.5)).border_color(sk.line);
    }
    row.into_any_element()
}

fn face_el(
    state: &AgentCursorsState,
    w: &Who,
    first: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let here = w.pose.is_some();
    let pressed = state.following == Some(w.id);
    let id = w.id;
    let doing = w.pose.map(|p| p.doing).unwrap_or("");
    let name = w.name;
    let mut face = div()
        .id(format!("agc-face-{id}"))
        .relative()
        .ml(px(if first {
            0.
        } else if sk.clean {
            3.
        } else {
            4.
        }))
        .size(px(sk.face))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(if pressed { sk.wash } else { sk.card })
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), if sk.clean { sk.card } else { sk.tray })
                .spread_radius(px(if sk.clean { 1.5 } else { 2. })),
            BoxShadow::new(px(0.), px(0.), if sk.clean { sk.chip } else { sk.line })
                .spread_radius(px(if sk.clean { 1. } else { 1.5 }))
                .inset(),
        ])
        .opacity(if here { 1. } else { 0.4 })
        .top(px(if pressed || state.tip == Some(id) {
            -1.
        } else {
            0.
        }))
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.agent_cursors.tip = if *on {
                Some(id)
            } else if g.agent_cursors.tip == Some(id) {
                None
            } else {
                g.agent_cursors.tip
            };
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_cursors.following = if g.agent_cursors.following == Some(id) {
                None
            } else {
                Some(id)
            };
            cx.notify();
        }));
    if here {
        face = face.child(spin_ring(
            format!("agc-spin-{id}-{}", state.loop_n),
            sk.agent,
        ));
    }
    face = face.child(logo(w.logo, sk.logo));
    if state.tip == Some(id) {
        let sub = if !doing.is_empty() {
            doing
        } else if here {
            "In the document"
        } else {
            "Away"
        };
        face = face.child(
            div()
                .absolute()
                .top(px(sk.face + 8.))
                .right(px(-6.))
                .px(px(if sk.clean { 8. } else { 9. }))
                .py(px(if sk.clean { 4. } else { 5. }))
                .rounded(px(if sk.clean { 6. } else { 8. }))
                .bg(sk.solid)
                .flex()
                .flex_col()
                .gap(px(1.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.on_solid)
                .child(
                    div()
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .child(name),
                )
                .child(div().opacity(0.75).child(sub)),
        );
    }
    face.into_any_element()
}

fn frame_el(state: &AgentCursorsState, page: &Page, frame: &Frame, sk: &Skin) -> AnyElement {
    match frame.kind {
        1 => image_el(page, frame, sk, state.loop_n),
        2 => div()
            .absolute()
            .left(px(frame.x))
            .top(px(frame.y))
            .w(px(frame.w))
            .h(px(frame.h))
            .rounded(px(sk.code_r))
            .bg(sk.code_bg)
            .shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line)
                .spread_radius(px(if sk.clean { 0.5 } else { 1. }))
                .inset()])
            .into_any_element(),
        3 => div()
            .absolute()
            .left(px(frame.x))
            .top(px(frame.y))
            .w(px(frame.w))
            .h(px(frame.h))
            .rounded(px(if sk.clean { 10. } else { 12. }))
            .bg(sk.card)
            .overflow_hidden()
            .shadow(if sk.clean {
                clean_shadow()
            } else {
                vec![
                    BoxShadow::new(px(0.), px(0.), sk.line)
                        .spread_radius(px(1.))
                        .inset(),
                    BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
                ]
            })
            .into_any_element(),
        5 => add_el(page, frame, sk),
        _ => div().into_any_element(),
    }
}
fn image_el(page: &Page, frame: &Frame, sk: &Skin, loop_n: u32) -> AnyElement {
    let held = page
        .who
        .iter()
        .any(|w| w.pose.is_some_and(|p| p.loc == frame.loc && p.held));
    let mut el = div()
        .absolute()
        .left(px(frame.x))
        .top(px(frame.y))
        .w(px(frame.w))
        .h(px(frame.h))
        .rounded(px(sk.img_r))
        .bg(sk.shimmer)
        .overflow_hidden();
    if held {
        el = el.shadow(vec![BoxShadow::new(px(0.), px(0.), sk.agent)
            .spread_radius(px(if sk.clean { 1.5 } else { 2. }))]);
    }
    el = el.child(shimmer(format!("agc-shimmer-{loop_n}"), sk.shine));
    if held {
        let s = if sk.clean { 8. } else { 10. };
        let o = -s / 2.;
        for (dx, dy) in [
            (o, o),
            (frame.w + o, o),
            (o, frame.h + o),
            (frame.w + o, frame.h + o),
        ] {
            el = el.child(
                div()
                    .absolute()
                    .left(px(dx))
                    .top(px(dy))
                    .size(px(s))
                    .rounded(px(if sk.clean { 2. } else { 3. }))
                    .bg(sk.card)
                    .shadow(if sk.clean {
                        vec![
                            BoxShadow::new(px(0.), px(0.), sk.agent).spread_radius(px(1.)),
                            BoxShadow::new(px(0.), px(1.), hue(0x00000029)).blur_radius(px(2.)),
                        ]
                    } else {
                        vec![
                            BoxShadow::new(px(0.), px(0.), sk.agent).spread_radius(px(1.5)),
                            BoxShadow::new(px(0.), px(1.), hue(0x0000002e)).blur_radius(px(3.)),
                        ]
                    }),
            );
        }
        el = el.child(
            div()
                .absolute()
                .bottom(px(10.))
                .left(px(frame.w / 2. - 40.))
                .h(px(if sk.clean { 18. } else { 20. }))
                .px(px(7.))
                .rounded(px(if sk.clean { 4. } else { 6. }))
                .flex()
                .items_center()
                .bg(sk.agent)
                .text_size(px(if sk.clean { 11. } else { 11.5 }))
                .line_height(px(if sk.clean { 18. } else { 20. }))
                .font_weight(if sk.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(hue(0xffffffff))
                .child(format!(
                    "{} \u{00d7} {}",
                    (frame.w.round() as i32) * 2,
                    (frame.h.round() as i32) * 2
                )),
        );
    }
    el.into_any_element()
}
fn row_el(
    state: &AgentCursorsState,
    page: &Page,
    frame: &Frame,
    laid: &Laid,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut el = div()
        .absolute()
        .left(px(frame.x))
        .top(px(frame.y))
        .w(px(frame.w))
        .h(px(frame.h))
        .overflow_hidden();
    if sk.clean
        || laid
            .frames
            .iter()
            .any(|f| f.kind == 4 && f.y < frame.y - 1.)
    {
        el = el
            .border_t(px(if sk.clean { 0.5 } else { 1. }))
            .border_color(if sk.clean { sk.line } else { sk.grid });
    }
    if !sk.clean {
        let c0 = frame.w * 0.38;
        let rest = (frame.w - c0) / 3.;
        el = el.child(
            div()
                .absolute()
                .left(px(c0))
                .top_0()
                .bottom_0()
                .w(px(1.))
                .bg(sk.grid),
        );
        el = el.child(
            div()
                .absolute()
                .left(px(c0 + rest))
                .top_0()
                .bottom_0()
                .w(px(1.))
                .bg(sk.grid),
        );
        el = el.child(
            div()
                .absolute()
                .left(px(c0 + rest * 2.))
                .top_0()
                .bottom_0()
                .w(px(1.))
                .bg(sk.grid),
        );
    }
    for (loc, hit) in &laid.hits {
        if hit.y < frame.y || hit.y >= frame.y + frame.h {
            continue;
        }
        if let Some(mark) = mark_el(page, *loc, hit, state.following, sk, frame.y) {
            el = el.child(mark);
        }
    }
    for (i, run) in laid.runs.iter().enumerate() {
        if run.y < frame.y || run.y >= frame.y + frame.h {
            continue;
        }
        el = el.child(run_el(state, run, i, frame.y, sk, cx));
    }
    if frame.born >= 0. {
        let y = frame.y;
        let clean = sk.clean;
        return el
            .with_animation(
                format!("agc-row-{}-{}", state.loop_n, frame.y as i32),
                Animation::new(Duration::from_millis(420)).with_easing(move |t| ease(clean, t)),
                move |el, t| el.opacity(t).top(px(y - 6. * (1. - t))),
            )
            .into_any_element();
    }
    el.into_any_element()
}
fn add_el(page: &Page, frame: &Frame, sk: &Skin) -> AnyElement {
    let hot = page
        .who
        .iter()
        .any(|w| w.pose.is_some_and(|p| p.loc == LocKind::Add));
    let press = page
        .who
        .iter()
        .any(|w| w.pose.is_some_and(|p| p.loc == LocKind::Add && p.press));
    div()
        .absolute()
        .left(px(frame.x))
        .top(px(frame.y))
        .w(px(frame.w))
        .h(px(if press { sk.foot_h * 0.97 } else { sk.foot_h }))
        .border_t(px(if sk.clean { 0.5 } else { 1. }))
        .border_color(if sk.clean { sk.line } else { sk.grid })
        .flex()
        .items_center()
        .pl(px(6.))
        .child(
            div()
                .h(px(if sk.clean { 28. } else { 30. }))
                .px(px(if sk.clean { 8. } else { 10. }))
                .rounded(px(if sk.clean { 6. } else { 8. }))
                .flex()
                .items_center()
                .gap(px(8.))
                .bg(if press {
                    hue(0x00000014)
                } else if hot {
                    hue(0x0000000a)
                } else {
                    hue(0x00000000)
                })
                .text_color(if hot { sk.ink } else { sk.muted })
                .text_size(px(if sk.clean { 13. } else { 13.5 }))
                .font_weight(FontWeight::MEDIUM)
                .child(plus_icon(if hot { sk.ink } else { sk.muted }))
                .child("Add row"),
        )
        .into_any_element()
}
fn mark_el(
    page: &Page,
    loc: LocKind,
    hit: &Hit,
    follow: Option<&str>,
    sk: &Skin,
    origin: f32,
) -> Option<AnyElement> {
    if hit.w < 0.4 || !matches!(hit.key, Key::At(_)) {
        return None;
    }
    let Key::At(i) = hit.key else { return None };
    let agent = page.who.iter().find(|w| {
        w.pose.is_some_and(|p| {
            p.loc == loc
                && p.inside.is_none()
                && p.select > 0
                && i >= p.at
                && (i as usize) < p.at as usize + p.select as usize
        })
    })?;
    let dim = follow.is_some() && follow != Some(agent.id);
    Some(
        div()
            .absolute()
            .left(px(hit.x - 1.))
            .top(px(hit.y - origin))
            .w(px(hit.w + 2.))
            .h(px(hit.h))
            .rounded(px(3.))
            .bg(sk.mark)
            .opacity(if dim { 0.25 } else { 1. })
            .into_any_element(),
    )
}
fn run_el(
    state: &AgentCursorsState,
    run: &Run,
    index: usize,
    origin: f32,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (family, size, weight) = run_font(run.face, sk);
    let hot = run.sug.is_some_and(|id| state.hover_sug == Some(id));
    let mut el = div()
        .absolute()
        .left(px(run.x))
        .top(px(run.y - origin))
        .w(px((run.w + 1.).max(1.)))
        .h(px(run.h))
        .text_size(px(size))
        .font_family(family)
        .font_weight(weight)
        .line_height(px(run.h))
        .whitespace_nowrap()
        .text_color(run_color(sk, run.color, run.kind));
    if run.kind == 2 || (run.kind == 1 && hot) {
        let fill = if run.kind == 2 {
            if hot { sk.ins_hot } else { sk.ins }
        } else {
            sk.del_hot
        };
        el = el.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(-1.))
                .h(px(run.h + 2.))
                .rounded(px(3.))
                .bg(fill),
        );
    }
    if run.pill > 0 {
        let pad = if sk.clean { 7. } else { 8. };
        let ph = if sk.clean { 20. } else { 22. };
        el = el.child(
            div()
                .absolute()
                .left(px(-pad))
                .top(px((run.h - ph) / 2.))
                .w(px(run.w + pad * 2.))
                .h(px(ph))
                .rounded(px(if sk.clean { 5. } else { 999. }))
                .bg(pill_bg(run.pill)),
        );
    }
    if run.kind == 2 {
        el.text_style().underline = Some(UnderlineStyle {
            thickness: px(sk.ul),
            color: Some(sk.agent),
            wavy: false,
        });
    }
    if run.kind == 1 {
        el.text_style().strikethrough = Some(StrikethroughStyle {
            thickness: px(sk.ul),
            color: Some(sk.agent),
        });
    }
    if !run.text.is_empty() {
        el = el.child(run.text.clone());
    }
    if let Some(id) = run.sug {
        return el
            .id(format!("agc-sug-{id}-{index}"))
            .cursor_pointer()
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                if *on {
                    g.agent_cursors.hover_sug = Some(id);
                    g.agent_cursors.sug_until = f32::MAX;
                } else if g.agent_cursors.hover_sug == Some(id) {
                    g.agent_cursors.sug_until = g.agent_cursors.ui + 140.;
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_cursors.hover_sug = Some(id);
                g.agent_cursors.sug_until = f32::MAX;
                cx.notify();
            }))
            .into_any_element();
    }
    el.into_any_element()
}
fn run_font(face: u8, sk: &Skin) -> (&'static str, f32, FontWeight) {
    match face {
        1 => ("Inter", sk.title_px, sk.title_w),
        2 => ("Inter", sk.head_px, sk.head_w),
        3 => ("Menlo", sk.code_px, FontWeight::NORMAL),
        4 => (
            "Inter",
            if sk.clean { 13. } else { 13.5 },
            FontWeight::NORMAL,
        ),
        5 => ("Inter", 13., FontWeight::NORMAL),
        6 => (
            "Inter",
            if sk.clean { 11.5 } else { 12. },
            FontWeight::MEDIUM,
        ),
        7 => (
            "Inter",
            if sk.clean { 12. } else { 12.5 },
            if sk.clean {
                FontWeight::NORMAL
            } else {
                FontWeight::MEDIUM
            },
        ),
        _ => ("Inter", sk.body, FontWeight::NORMAL),
    }
}
fn run_color(sk: &Skin, color: u8, kind: u8) -> Hsla {
    if kind == 1 {
        return if sk.clean { sk.faint } else { sk.muted };
    }
    match color {
        1 => sk.strong,
        2 => sk.ink,
        3 => sk.muted,
        4 => sk.faint,
        5 => sk.flag_ink,
        6 => hue(0x0190feff),
        8 => hue(0xb25e00ff),
        9 => hue(0x6b6b6bff),
        _ => sk.text,
    }
}
fn pill_bg(pill: u8) -> Hsla {
    match pill {
        2 => hue(0xeaf6ffff),
        3 => hue(0xfff1e0ff),
        _ => hue(0x0000000d),
    }
}

fn pin_el(
    state: &AgentCursorsState,
    page: &Page,
    note: &Note,
    lay: &NoteLay,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let open = note.open || state.hover_note == Some(note.id);
    let closing = !open && state.ui - note.shut < 420.;
    let id = note.id;
    let shift = if open {
        (8. - lay.ax).max((sk.w - 8. - (lay.ax + lay.open_w)).min(0.))
    } else {
        0.
    };
    let up = lay.ay + 190. > sk.h;
    let (w0, h0, w1, h1) = if open {
        (sk.pin, sk.pin, lay.open_w, lay.open_h)
    } else if closing {
        (lay.open_w, lay.open_h, sk.pin, sk.pin)
    } else {
        (sk.pin, sk.pin, sk.pin, sk.pin)
    };
    let rc = if sk.clean { 14. } else { 15. };
    let ro = if sk.clean { 10. } else { 14. };
    let (clean, pin) = (sk.clean, sk.pin);
    let mut box_el = div()
        .absolute()
        .left(px(shift))
        .overflow_hidden()
        .bg(sk.flag)
        .text_color(sk.flag_ink)
        .shadow(pin_shadow(sk, open));
    if open || closing {
        let who = page.who.iter().find(|w| w.id == note.agent);
        box_el = box_el.child(
            div()
                .absolute()
                .top(px(if sk.clean { 9. } else { 10. }))
                .left(px(if sk.clean { 11. } else { 12. }))
                .right(px(if sk.clean { 9. } else { 10. }))
                .flex()
                .items_center()
                .pl(px(if sk.clean { 19. } else { 22. }))
                .text_size(px(12.))
                .line_height(px(16.))
                .child(
                    div()
                        .flex_1()
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .child(who.map(|w| w.name).unwrap_or("Agent")),
                )
                .child(div().opacity(0.5).child("now")),
        );
        for run in &lay.runs {
            box_el = box_el.child(
                div()
                    .absolute()
                    .left(px(run.x))
                    .top(px(run.y))
                    .text_size(px(13.))
                    .line_height(px(if sk.clean { 20. } else { 19. }))
                    .opacity(0.86)
                    .text_color(sk.flag_ink)
                    .child(run.text.clone()),
            );
        }
        if open {
            let reply = if state.hover_note == Some(id) {
                state.reply.clone()
            } else {
                String::new()
            };
            box_el = box_el.child(
                div()
                    .absolute()
                    .left(px(if sk.clean { 11. } else { 12. }))
                    .right(px(if sk.clean { 9. } else { 10. }))
                    .bottom(px(if sk.clean { 9. } else { 10. }))
                    .flex()
                    .gap(px(6.))
                    .child(reply_el(id, reply, sk, cx))
                    .child(resolve_el(id, sk, cx)),
            );
        }
    }
    let mark = if open {
        if sk.clean {
            12.
        } else {
            14.
        }
    } else {
        if sk.clean {
            14.
        } else {
            16.
        }
    };
    box_el = box_el.child(
        div()
            .absolute()
            .top(px(if open {
                if sk.clean {
                    10.
                } else {
                    11.
                }
            } else {
                7.
            }))
            .left(px(if open {
                if sk.clean {
                    11.
                } else {
                    12.
                }
            } else {
                7.
            }))
            .child(logo(
                page.who
                    .iter()
                    .find(|w| w.id == note.agent)
                    .map(|w| w.logo)
                    .unwrap_or(0),
                mark,
            )),
    );
    let box_el =
        box_el
            .id(format!("agc-pin-{id}"))
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                if *on {
                    g.agent_cursors.hover_note = Some(id);
                    g.agent_cursors.note_until = f32::MAX;
                } else if g.agent_cursors.hover_note == Some(id) {
                    let ui = g.agent_cursors.ui;
                    g.agent_cursors.note_until = ui + 160.;
                    let page = if g.agent_cursors.tab == 0 {
                        &mut g.agent_cursors.doc
                    } else {
                        &mut g.agent_cursors.table
                    };
                    if let Some(n) = page.notes.iter_mut().find(|n| n.id == id) {
                        n.shut = ui;
                    }
                }
                cx.notify();
            }));
    let animated = if open || closing {
        box_el
            .with_animation(
                format!("agc-pin-box-{id}-{}-{}", open as u8, state.loop_n),
                Animation::new(Duration::from_millis(340)).with_easing(move |t| ease(clean, t)),
                move |el, t| {
                    let h = h0 + (h1 - h0) * t;
                    let r = if open {
                        rc + (ro - rc) * t
                    } else {
                        ro + (rc - ro) * t
                    };
                    let bl = if open {
                        3. + (ro - 3.) * t
                    } else {
                        ro + (3. - ro) * t
                    };
                    el.top(px(if up { -h } else { -pin }))
                        .w(px(w0 + (w1 - w0) * t))
                        .h(px(h))
                        .rounded_tl(px(r))
                        .rounded_tr(px(r))
                        .rounded_br(px(r))
                        .rounded_bl(px(bl))
                },
            )
            .into_any_element()
    } else {
        box_el
            .top(px(-pin))
            .w(px(pin))
            .h(px(pin))
            .rounded_tl(px(rc))
            .rounded_tr(px(rc))
            .rounded_br(px(rc))
            .rounded_bl(px(3.))
            .into_any_element()
    };
    div()
        .absolute()
        .left(px(lay.ax))
        .top(px(lay.ay))
        .child(animated)
        .into_any_element()
}
fn reply_el(id: &'static str, reply: String, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id(format!("agc-reply-{id}"))
        .flex_1()
        .h(px(if sk.clean { 28. } else { 30. }))
        .px(px(if sk.clean { 9. } else { 10. }))
        .rounded(px(if sk.clean { 6. } else { 9. }))
        .bg(sk.soft)
        .shadow(vec![BoxShadow::new(px(0.), px(0.), sk.soft)
            .spread_radius(px(1.))
            .inset()])
        .text_color(sk.flag_ink)
        .text_size(px(13.))
        .flex()
        .items_center()
        .focusable()
        .on_key_down(cx.listener(move |g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.as_str();
            if key == "escape" {
                g.agent_cursors.hover_note = None;
                g.agent_cursors.hover_sug = None;
            } else if key == "enter" {
                if !g.agent_cursors.reply.trim().is_empty() {
                    g.agent_cursors.reply.clear();
                    g.agent_cursors.auto = false;
                }
            } else if key == "backspace" {
                g.agent_cursors.reply.pop();
            } else if let Some(ch) = ev.keystroke.key_char.as_deref() {
                if !ev.keystroke.modifiers.control && !ev.keystroke.modifiers.platform {
                    g.agent_cursors.reply.push_str(ch);
                }
            }
            cx.stop_propagation();
            cx.notify();
        }))
        .child(if reply.is_empty() {
            div().opacity(0.45).child("Reply")
        } else {
            div().child(reply)
        })
        .into_any_element()
}
fn resolve_el(id: &'static str, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id(format!("agc-resolve-{id}"))
        .size(px(if sk.clean { 28. } else { 30. }))
        .rounded(px(if sk.clean { 6. } else { 9. }))
        .bg(sk.flag_ink)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            if g.agent_cursors.tab == 0 {
                g.agent_cursors.doc.notes.retain(|n| n.id != id);
            } else {
                g.agent_cursors.table.notes.retain(|n| n.id != id);
            }
            g.agent_cursors.hover_note = None;
            g.agent_cursors.auto = false;
            cx.notify();
        }))
        .child(check_icon(sk.flag))
        .into_any_element()
}

fn cursor_el(state: &AgentCursorsState, w: &Who, laid: &Laid, sk: &Skin) -> Option<AnyElement> {
    let alive = w.pose.or(w.prev)?;
    let spot = spot_of(laid, &alive)?;
    let prev = w.prev.and_then(|p| spot_of(laid, &p)).unwrap_or(spot);
    let gone = w.pose.is_none();
    let arrive = w.pose.is_some() && w.prev.is_none();
    let drag = w.pose.is_some_and(|p| p.corner && p.held);
    let typing = w.pose.is_some_and(|p| p.typing);
    let dim = state.following.is_some() && state.following != Some(w.id);
    let in_note = matches!(alive.loc, LocKind::Note(_));
    let fade = ((sk.h * 0.97 - spot.y) / (sk.h * 0.47)).clamp(0., 1.);
    let base = (if dim { 0.22 } else { 1. }) * fade;
    let mut inner = div();
    if !spot.free {
        inner = inner.child(caret_el(
            format!("agc-blink-{}", w.id),
            sk.agent,
            sk.caret_w,
            spot.h.max(14.),
            sk.caret_x,
            typing,
        ));
    }
    let (ay, ax) = if spot.free {
        (
            if sk.clean { -0.55 } else { -0.6 },
            if sk.clean { -2.05 } else { -2.3 },
        )
    } else {
        (spot.h - 6., 0.)
    };
    let press = if w.pose.is_some_and(|p| p.press) {
        0.82
    } else {
        1.
    };
    inner = inner.child(
        div()
            .absolute()
            .left(px(ax))
            .top(px(ay))
            .child(arrow_mark(sk.agent, sk.arrow_w, sk.arrow_h, press)),
    );
    if !in_note {
        inner = inner.child(flag_el(w, spot, sk, dim));
    }
    let shown = if gone {
        inner
            .opacity(base)
            .with_animation(
                format!("agc-gone-{}-{}", w.id, w.wave),
                Animation::new(Duration::from_millis(260)),
                move |el, t| el.opacity(base * (1. - t)),
            )
            .into_any_element()
    } else if arrive {
        let clean = sk.clean;
        inner
            .opacity(0.)
            .with_animations(
                format!("agc-pop-{}-{}", w.id, w.arrive),
                vec![
                    Animation::new(Duration::from_millis(40)),
                    Animation::new(Duration::from_millis(300)).with_easing(move |t| ease(clean, t)),
                ],
                move |el, ix, t| {
                    if ix == 0 {
                        el.opacity(0.)
                    } else {
                        el.opacity(base * t)
                    }
                },
            )
            .into_any_element()
    } else {
        inner.opacity(base).into_any_element()
    };
    let shell = div().absolute().child(shown);
    let (x0, y0, x1, y1, clean) = (prev.x, prev.y, spot.x, spot.y, sk.clean);
    Some(if drag || arrive || gone {
        shell.left(px(x1)).top(px(y1)).into_any_element()
    } else if typing {
        shell
            .with_animation(
                format!("agc-mv-{}-{}", w.id, w.wave),
                Animation::new(Duration::from_millis(110)),
                move |el, t| el.left(px(x0 + (x1 - x0) * t)).top(px(y0 + (y1 - y0) * t)),
            )
            .into_any_element()
    } else {
        shell
            .with_animation(
                format!("agc-mv-{}-{}", w.id, w.wave),
                Animation::new(Duration::from_millis(560)).with_easing(move |t| ease(clean, t)),
                move |el, t| el.left(px(x0 + (x1 - x0) * t)).top(px(y0 + (y1 - y0) * t)),
            )
            .into_any_element()
    })
}
fn caret_el(id: String, color: Hsla, w: f32, h: f32, x: f32, typing: bool) -> AnyElement {
    let bar = div()
        .absolute()
        .left(px(x))
        .top(px(0.))
        .w(px(w))
        .h(px(h))
        .rounded(px(1.))
        .bg(color);
    if typing {
        bar.into_any_element()
    } else {
        bar.with_animation(
            id,
            Animation::new(Duration::from_millis(1100)).repeat(),
            |el, t| el.opacity(if t < 0.55 { 1. } else { 0. }),
        )
        .into_any_element()
    }
}
fn flag_el(w: &Who, spot: Spot, sk: &Skin, dim: bool) -> AnyElement {
    let top = if spot.free {
        if sk.clean {
            19.
        } else {
            21.
        }
    } else {
        spot.h + if sk.clean { 13. } else { 15. }
    };
    let left = if spot.free {
        if sk.clean {
            13.
        } else {
            14.
        }
    } else {
        if sk.clean {
            15.
        } else {
            16.
        }
    };
    let fw = (if sk.clean { 18. } else { 20. })
        + w.name.len() as f32 * 6.6
        + if w.cost.is_some() { 58. } else { 0. };
    let shift = (8. - (spot.x + 16.))
        .min(0.)
        .max((sk.w - 8. - (spot.x + 16. + fw)).min(0.));
    let doing = w.pose.map(|p| p.doing).unwrap_or("");
    let mut flag = div()
        .absolute()
        .top(px(top))
        .left(px(left + shift))
        .px(px(if sk.clean { 9. } else { 10. }))
        .py(px(if sk.clean { 5. } else { 6. }))
        .rounded(px(if sk.clean { 8. } else { 10. }))
        .bg(sk.flag)
        .text_color(sk.flag_ink)
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(if sk.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        })
        .shadow(vec![
            BoxShadow::new(px(0.), px(8.), hue(0xee3e9e55))
                .blur_radius(px(18.))
                .spread_radius(px(-8.)),
            BoxShadow::new(px(0.), px(2.), hue(0x0000004d))
                .blur_radius(px(6.))
                .spread_radius(px(-2.)),
        ])
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(div().child(w.name.to_string()))
                .children(w.cost.map(|c| {
                    div()
                        .h(px(16.))
                        .px(px(5.))
                        .rounded(px(if sk.clean { 4. } else { 5. }))
                        .flex()
                        .items_center()
                        .bg(sk.soft)
                        .text_size(px(10.5))
                        .line_height(px(16.))
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .child(money(c))
                })),
        );
    if !doing.is_empty() && !dim {
        let clean = sk.clean;
        let id = w.id;
        let op = if clean { 0.88 } else { 0.9 };
        flag = flag.child(
            div()
                .text_size(px(11.5))
                .line_height(px(16.))
                .font_weight(if clean {
                    FontWeight::NORMAL
                } else {
                    FontWeight::MEDIUM
                })
                .with_animation(
                    format!("agc-do-{id}-{doing}"),
                    Animation::new(Duration::from_millis(320)).with_easing(move |t| ease(clean, t)),
                    move |el, t| el.h(px(17. * t)).opacity(op * t),
                )
                .child(doing),
        );
    }
    flag.child(
        div()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .h(px(1.))
            .flex()
            .child(div().flex_1().bg(hue(0xf06db5ff)))
            .child(div().flex_1().bg(hue(0xb98af0ff)))
            .child(div().flex_1().bg(hue(0x4fb0feff))),
    )
    .into_any_element()
}

fn pop_el(
    state: &AgentCursorsState,
    page: &Page,
    laid: &Laid,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let id = state.hover_sug?;
    let sug = page.sugs.iter().find(|s| s.id == id)?;
    let mut x0 = f32::MAX;
    let mut y1 = 0f32;
    let mut any = false;
    for run in laid.runs.iter().filter(|r| r.sug == Some(id)) {
        any = true;
        x0 = x0.min(run.x);
        y1 = y1.max(run.y + run.h);
    }
    if !any {
        return None;
    }
    let width = 260f32.min(sk.w);
    let left = x0.clamp(0., (sk.w - width).max(0.));
    let top = y1 + 6.;
    let who = page.who.iter().find(|w| w.id == sug.agent);
    let verb = if sug.remove > 0 && !sug.insert.is_empty() {
        "suggests a rewrite"
    } else if sug.remove > 0 {
        "suggests removing"
    } else {
        "suggests adding"
    };
    let clean = sk.clean;
    let sid = sug.id;
    Some(
        div()
            .id(format!("agc-pop-{sid}"))
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .p(px(10.))
            .rounded(px(if sk.clean { 10. } else { 14. }))
            .bg(sk.card)
            .shadow(pop_shadow(sk))
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                if *on {
                    g.agent_cursors.hover_sug = Some(sid);
                    g.agent_cursors.sug_until = f32::MAX;
                } else if g.agent_cursors.hover_sug == Some(sid) {
                    g.agent_cursors.sug_until = g.agent_cursors.ui + 140.;
                }
                cx.notify();
            }))
            .with_animation(
                format!("agc-rise-{sid}"),
                Animation::new(Duration::from_millis(180)).with_easing(move |t| ease(clean, t)),
                move |el, t| el.opacity(t).top(px(top - 4. * (1. - t))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(if sk.clean { 12. } else { 12.5 }))
                    .line_height(px(if sk.clean { 16. } else { 18. }))
                    .text_color(sk.muted)
                    .child(logo(
                        who.map(|w| w.logo).unwrap_or(0),
                        if sk.clean { 12. } else { 14. },
                    ))
                    .child(
                        div()
                            .font_weight(if sk.clean {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight::SEMIBOLD
                            })
                            .text_color(sk.strong)
                            .child(who.map(|w| w.name).unwrap_or("Agent")),
                    )
                    .child(verb),
            )
            .child(
                div()
                    .mt(px(if sk.clean { 4. } else { 6. }))
                    .text_size(px(if sk.clean { 13. } else { 12.5 }))
                    .line_height(px(if sk.clean { 20. } else { 18. }))
                    .text_color(sk.text)
                    .child(sug.note),
            )
            .child(
                div()
                    .mt(px(if sk.clean { 6. } else { 8. }))
                    .flex()
                    .gap(px(6.))
                    .justify_end()
                    .child(pop_btn(sid, false, sk, cx))
                    .child(pop_btn(sid, true, sk, cx)),
            )
            .into_any_element(),
    )
}
fn pop_btn(id: &'static str, keep: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id(format!("agc-pop-{}-{id}", if keep { "ok" } else { "no" }))
        .h(px(if sk.clean { 28. } else { 30. }))
        .px(px(if sk.clean { 10. } else { 12. }))
        .rounded(px(if sk.clean { 6. } else { 9. }))
        .flex()
        .items_center()
        .bg(if keep { sk.solid } else { sk.card })
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if keep { sk.on_solid } else { sk.ink })
        .shadow(if keep {
            vec![]
        } else if sk.clean {
            clean_shadow()
        } else {
            vec![
                BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(1.)),
                BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
            ]
        })
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            if keep {
                let ok = accept(
                    if g.agent_cursors.tab == 0 {
                        &mut g.agent_cursors.doc
                    } else {
                        &mut g.agent_cursors.table
                    },
                    id,
                );
                if ok && !g.agent_cursors.accepted.contains(&id) {
                    g.agent_cursors.accepted.push(id);
                }
            } else if g.agent_cursors.tab == 0 {
                g.agent_cursors.doc.sugs.retain(|s| s.id != id);
            } else {
                g.agent_cursors.table.sugs.retain(|s| s.id != id);
            }
            g.agent_cursors.hover_sug = None;
            g.agent_cursors.auto = false;
            cx.notify();
        }))
        .child(if keep { "Accept" } else { "Reject" })
        .into_any_element()
}
