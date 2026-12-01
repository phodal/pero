//! Collaboration Stream. `tick` is the 50ms clock.
//!
//! The script reveals a message every 1.5s after the opening five, types for
//! 700ms, and loops at 18s. Focusing the composer, Reply, and Send set `auto`
//! false. Blurring an empty composer with nothing sent restarts the clock.

use std::cell::RefCell;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::collaboration_stream_mark::{
    composer, details, ease_io, ease_out, ease_std, files, head, hue, mark, preview, quote_el,
    rich, to_chip, writing, FIGMA, FILE, FOLDER, GITHUB, GLOBE, LINK, NOTION, SEARCH, STRIPE,
    TABLE, TOOL,
};
use super::gallery::Gallery;
use crate::look::Look;

pub(super) const YOU: i8 = -1;
const ALL: i8 = -2;
const SPAWN: u8 = 0;
const ASK: u8 = 1;
const SHARE: u8 = 2;
const REPLY_K: u8 = 3;
pub(super) const HANDOFF: u8 = 4;
pub(super) const QUESTION: u8 = 5;
pub(super) const NAMES: [&str; 4] = ["Orchestrator", "Researcher", "Writer", "Coder"];
pub(super) const MODELS: [&str; 4] = ["Gemini 3.8", "Gemini 3.8 Flash", "Sonnet 5.5", "Opus 5.5"];
const STEP: f32 = 1500.;
const LOOP: f32 = 18000.;

pub(super) struct Att {
    pub(super) label: &'static str,
    pub(super) kind: u8,
    pub(super) meta: &'static str,
    pub(super) preview: &'static str,
}

struct Note {
    from: i8,
    to: i8,
    kind: u8,
    text: &'static str,
    at: &'static str,
    reply: u8,
    atts: &'static [u8],
    facts: &'static [(&'static str, &'static str)],
    items: &'static [(&'static str, &'static str, u8)],
}

const F4: &[(&str, &str)] = &[
    ("Model", "Gemini 3.8 Flash"),
    ("Tokens", "41.2k"),
    ("Cost", "$0.02"),
    ("Took", "1m 48s"),
];
const F9: &[(&str, &str)] = &[
    ("From", "Orchestrator"),
    ("To", "Coder"),
    ("Context", "18.4k tokens"),
];
const F12: &[(&str, &str)] = &[
    ("Model", "Opus 5.5"),
    ("Waiting", "2m"),
    ("Holds", "Deploy"),
];
const I4: &[(&str, &str, u8)] = &[
    ("web_search", "6 searches – per-seat pricing 2026", SEARCH),
    (
        "notion.com/pricing",
        "Plus $12 · Business $18 per seat",
        NOTION,
    ),
    ("figma.com/pricing", "Professional $15 per editor", FIGMA),
    ("linear.app/pricing", "Basic $10 per user", GLOBE),
];
const I9: &[(&str, &str, u8)] = &[
    ("Pricing / Desktop", "Figma – 3 frames", FIGMA),
    ("plans-copy.md", "Notion – Launch / Pricing copy", NOTION),
    ("feat/pricing-page", "GitHub – branch to build on", GITHUB),
];
const I12: &[(&str, &str, u8)] = &[
    ("price_team_12", "Stripe – $12 per seat, test mode", STRIPE),
    ("price_team_15", "Stripe – $15 per seat, test mode", STRIPE),
];

pub(super) const ATTS: [Att; 6] = [
    Att { label: "web_search ×6", kind: TOOL, meta: "6 calls", preview: "\"linear pricing per seat 2026\"\n\"notion plus plan price per member\"\n\"figma professional seat price\"\n\"linear free plan limits\"\n\"notion free plan guest limit\"\n\"figma starter plan files limit\"" },
    Att { label: "pricing-table.csv", kind: TABLE, meta: "4 rows", preview: "Product,Free tier,Per seat,Annual\nLinear,250 issues,$10,$8\nNotion,10 guests,$12,$10\nFigma,3 files,$15,$12\nOurs,No seat limit,$12,$10" },
    Att { label: "plans-copy.md", kind: FILE, meta: "1 KB", preview: "# Plans\n\nFree – Everything you need to start. No seat limit.\nPro – For people who ship every day. $12 per seat.\nTeam – Everything, together – for teams of 3 and more.\n\nFootnote: prices per seat and month, billed yearly." },
    Att { label: "src/billing/", kind: FOLDER, meta: "6 items", preview: "plans/\ncheckout/\nprices.ts\nseats.ts\nstripe.ts\nREADME.md" },
    Att { label: "Pricing / Desktop", kind: LINK, meta: "Figma", preview: "Pricing / Desktop – 1440 × 2200\nThree plan cards, the comparison table and the FAQ.\nLast edited by Writer at 14:05." },
    Att { label: "PR #482", kind: LINK, meta: "+214 −38", preview: "Pricing page with per-seat plans\n\n– Plans, prices and copy from plans-copy.md\n– Seat picker in checkout, priced through Stripe\n– Free tier without a seat limit\nPreview deploy ready for review." },
];

const SCRIPT: [Note; 13] = [
    Note { from: YOU, to: 0, kind: ASK, text: "Launch the new pricing page by Friday – per-seat plans, keep a free tier.", at: "14:02", reply: 0, atts: &[], facts: &[], items: &[] },
    Note { from: 0, to: 1, kind: SPAWN, text: "Find out what Linear, Notion and Figma charge per seat, and what their free tiers allow.", at: "14:02", reply: 1, atts: &[], facts: &[], items: &[] },
    Note { from: 0, to: 2, kind: SPAWN, text: "Draft the copy for Free, Pro and Team – short, one line per plan.", at: "14:02", reply: 1, atts: &[], facts: &[], items: &[] },
    Note { from: 1, to: 0, kind: SHARE, text: "Linear $10, Notion $12, Figma $15 per seat. All three keep a free tier.", at: "14:04", reply: 2, atts: &[0, 1], facts: F4, items: I4 },
    Note { from: 2, to: 1, kind: ASK, text: "Do any of them cap seats on the free tier? I'd like to say ours doesn't.", at: "14:04", reply: 3, atts: &[], facts: &[], items: &[] },
    Note { from: 1, to: 2, kind: REPLY_K, text: "None cap seats – Notion limits guests to 10, Linear caps issues at 250.", at: "14:05", reply: 5, atts: &[], facts: &[], items: &[] },
    Note { from: 2, to: 0, kind: SHARE, text: "Copy for the three plans is ready in Notion – Free says “no seat limit”.", at: "14:06", reply: 3, atts: &[2], facts: &[], items: &[] },
    Note { from: 0, to: 3, kind: SPAWN, text: "Build /pricing from the copy and the competitor table.", at: "14:06", reply: 1, atts: &[], facts: &[], items: &[] },
    Note { from: 0, to: 3, kind: HANDOFF, text: "Here's everything you need – copy, prices and the Figma frames.", at: "14:06", reply: 8, atts: &[3, 2, 1, 4], facts: F9, items: I9 },
    Note { from: 3, to: 2, kind: ASK, text: "The Team line is two lines too long for its card – can you cut it?", at: "14:09", reply: 9, atts: &[], facts: &[], items: &[] },
    Note { from: 2, to: 3, kind: REPLY_K, text: "“Everything, together – for teams of 3 and more.”", at: "14:09", reply: 10, atts: &[], facts: &[], items: &[] },
    Note { from: 3, to: YOU, kind: QUESTION, text: "The brief says Team is $12, the table suggests $15. Which one do I ship? Both prices are ready in Stripe.", at: "14:11", reply: 1, atts: &[], facts: F12, items: I12 },
    Note { from: 0, to: ALL, kind: SHARE, text: "The pricing page is up for review on the preview deploy.", at: "14:12", reply: 0, atts: &[5], facts: &[], items: &[] },
];

struct Sent {
    id: u32,
    from: i8,
    tos: Vec<i8>,
    all: bool,
    text: String,
    at: String,
    reply: u32,
    typing: bool,
    born: f32,
}

pub(super) struct Row<'a> {
    pub(super) id: u32,
    pub(super) from: i8,
    pub(super) tos: [i8; 4],
    pub(super) tn: u8,
    pub(super) all: bool,
    pub(super) kind: u8,
    pub(super) text: &'a str,
    pub(super) at: &'a str,
    pub(super) reply: u32,
    pub(super) typing: bool,
    pub(super) atts: &'static [u8],
    pub(super) facts: &'static [(&'static str, &'static str)],
    pub(super) items: &'static [(&'static str, &'static str, u8)],
}

pub(super) struct CollaborationStreamState {
    pub(super) auto: bool,
    clock: f32,
    ui: f32,
    loop_n: u32,
    sent: Vec<Sent>,
    next_id: u32,
    pub(super) draft: String,
    pub(super) focused: bool,
    pub(super) reply: Option<u32>,
    selected: Option<u32>,
    filter: Option<i8>,
    flash: Option<u32>,
    flash_until: f32,
    flash_n: u32,
    open_n: u32,
    pub(super) preview: Option<(u32, u8)>,
    pub(super) at_open: bool,
    menu_hold: bool,
    pub(super) menu_ix: usize,
    scroll: ScrollHandle,
    follow: bool,
    pending: usize,
    last_n: usize,
    last_typing: bool,
    unpin_until: f32,
    reveal_at: f32,
    reveal_ix: Option<usize>,
    seen: Vec<(u32, f32)>,
    pub(super) field: RefCell<Option<FocusHandle>>,
    pub(super) pop: RefCell<Option<FocusHandle>>,
}

impl CollaborationStreamState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            ui: 0.,
            loop_n: 0,
            sent: Vec::new(),
            next_id: 100,
            draft: String::new(),
            focused: false,
            reply: None,
            selected: None,
            filter: None,
            flash: None,
            flash_until: 0.,
            flash_n: 0,
            open_n: 0,
            preview: None,
            at_open: false,
            menu_hold: false,
            menu_ix: 0,
            scroll: ScrollHandle::new(),
            follow: true,
            pending: 0,
            last_n: 0,
            last_typing: false,
            unpin_until: 0.,
            reveal_at: 0.,
            reveal_ix: None,
            seen: Vec::new(),
            field: RefCell::new(None),
            pop: RefCell::new(None),
        }
    }

    pub(super) fn tick(&mut self) {
        self.ui += 50.;
        for note in &mut self.sent {
            if note.typing && self.ui - note.born >= 1400. {
                note.typing = false;
            }
        }
        if self.flash.is_some() && self.ui >= self.flash_until {
            self.flash = None;
        }
        if self.reveal_ix.is_some() && self.ui >= self.reveal_at {
            if let Some(ix) = self.reveal_ix.take() {
                self.scroll.scroll_to_item(ix);
            }
        }
        let running =
            self.auto && self.sent.is_empty() && self.draft.trim().is_empty() && !self.focused;
        if running {
            self.clock += 50.;
            if self.clock >= LOOP {
                self.clock = 0.;
                self.loop_n = self.loop_n.wrapping_add(1);
                self.follow = true;
                self.pending = 0;
                self.seen.clear();
            }
        }
        self.note_seen();
        if !self.follow && self.ui >= self.unpin_until && near(&self.scroll) {
            self.follow = true;
            self.pending = 0;
        }
        let n = shown_n(self.clock) + self.sent.len();
        let typing = self.tail_typing();
        if n != self.last_n || typing != self.last_typing {
            let grew = n.saturating_sub(self.last_n);
            if self.follow {
                self.scroll.scroll_to_bottom();
                self.pending = 0;
            } else if grew > 0 {
                self.pending += grew;
            }
            self.last_n = n;
            self.last_typing = typing;
        }
    }

    fn note_seen(&mut self) {
        let now = self.ui;
        let n = shown_n(self.clock);
        for i in 5..n {
            self.stamp((i as u32) + 1, now);
        }
        let ids: Vec<u32> = self.sent.iter().map(|s| s.id).collect();
        for id in ids {
            self.stamp(id, now);
        }
    }

    fn stamp(&mut self, id: u32, now: f32) {
        if !self.seen.iter().any(|(seen, _)| *seen == id) {
            self.seen.push((id, now));
        }
    }

    fn arriving(&self, id: u32) -> bool {
        self.seen
            .iter()
            .find(|(seen, _)| *seen == id)
            .is_some_and(|(_, at)| self.ui - at < 480.)
    }

    fn tail_typing(&self) -> bool {
        if let Some(note) = self.sent.last() {
            return note.typing;
        }
        typing_ix(self.clock).is_some()
    }

    fn ids(&self) -> Vec<u32> {
        let mut ids: Vec<u32> = (1..=shown_n(self.clock) as u32).collect();
        ids.extend(self.sent.iter().map(|s| s.id));
        ids
    }

    pub(super) fn author(&self, id: u32) -> Option<i8> {
        if let Some(note) = self.sent.iter().find(|s| s.id == id) {
            return Some(note.from);
        }
        SCRIPT
            .get(id.wrapping_sub(1) as usize)
            .map(|note| note.from)
    }

    pub(super) fn text_of(&self, id: u32) -> Option<&str> {
        if let Some(note) = self.sent.iter().find(|s| s.id == id) {
            return Some(note.text.as_str());
        }
        SCRIPT
            .get(id.wrapping_sub(1) as usize)
            .map(|note| note.text)
    }

    pub(super) fn leave_field(&mut self) {
        let was = self.focused;
        self.focused = false;
        self.at_open = false;
        self.menu_hold = false;
        if was && self.draft.trim().is_empty() && self.sent.is_empty() {
            self.auto = true;
            self.clock = 0.;
            self.follow = true;
            self.pending = 0;
        }
    }

    pub(super) fn focus_field(&mut self) {
        self.selected = None;
        self.focused = true;
        self.auto = false;
    }

    pub(super) fn toggle_at(&mut self) {
        self.at_open = !self.at_open;
        self.menu_hold = false;
        self.menu_ix = 0;
        self.focus_field();
    }

    fn pick(&mut self, id: u32) {
        self.leave_field();
        self.filter = None;
        if !self.ids().contains(&id) {
            self.selected = None;
            return;
        }
        if self.selected == Some(id) {
            self.selected = None;
            return;
        }
        self.selected = Some(id);
        self.open_n = self.open_n.wrapping_add(1);
        if has_details(id) {
            if let Some(ix) = self.ids().iter().position(|item| *item == id) {
                self.reveal_ix = Some(ix);
                self.reveal_at = self.ui + 340.;
            }
        }
    }

    pub(super) fn jump(&mut self, id: u32) {
        self.leave_field();
        if let Some(ix) = self.ids().iter().position(|item| *item == id) {
            self.scroll.scroll_to_item(ix);
            self.flash = Some(id);
            self.flash_until = self.ui + 1400.;
            self.flash_n = self.flash_n.wrapping_add(1);
        }
    }

    pub(super) fn reply_to(&mut self, id: u32) {
        self.reply = Some(id);
        self.selected = None;
        self.focused = true;
        self.auto = false;
        self.at_open = false;
        self.menu_ix = 0;
    }

    fn query(&self) -> Option<String> {
        let chars: Vec<char> = self.draft.chars().collect();
        let mut at = None;
        for (i, c) in chars.iter().enumerate() {
            if *c == '@' && (i == 0 || chars[i - 1].is_whitespace()) {
                at = Some(i);
            }
        }
        let rest: String = chars[at? + 1..].iter().collect();
        if rest.chars().any(|c| c.is_whitespace() || c == '@') {
            None
        } else {
            Some(rest)
        }
    }

    pub(super) fn menu(&self) -> Vec<i8> {
        if self.menu_hold || !self.focused {
            return Vec::new();
        }
        if self.at_open {
            return vec![0, 1, 2, 3];
        }
        let Some(q) = self.query() else {
            return Vec::new();
        };
        let q = q.to_lowercase();
        (0..4i8)
            .filter(|i| NAMES[*i as usize].to_lowercase().contains(&q))
            .collect()
    }

    pub(super) fn insert_agent(&mut self, agent: i8) {
        let name = NAMES[agent as usize];
        if self.at_open {
            if self
                .draft
                .chars()
                .next_back()
                .is_some_and(|c| !c.is_whitespace())
            {
                self.draft.push(' ');
            }
            self.draft.push('@');
            self.draft.push_str(name);
            self.draft.push(' ');
        } else if let Some(q) = self.query() {
            let drop_n = q.chars().count() + 1;
            let keep = self.draft.chars().count().saturating_sub(drop_n);
            self.draft = self.draft.chars().take(keep).collect();
            self.draft.push('@');
            self.draft.push_str(name);
            self.draft.push(' ');
        }
        self.at_open = false;
        self.menu_hold = false;
        self.menu_ix = 0;
        self.focused = true;
        self.auto = false;
    }

    pub(super) fn draft_tos(&self) -> Vec<i8> {
        let mut tos = Vec::new();
        if let Some(id) = self.reply {
            if let Some(from) = self.author(id) {
                if from != YOU {
                    tos.push(from);
                }
            }
        }
        let low = self.draft.to_lowercase();
        for i in 0..4 {
            let needle = format!("@{}", NAMES[i].to_lowercase());
            if low.contains(&needle) && !tos.contains(&(i as i8)) {
                tos.push(i as i8);
            }
        }
        tos
    }

    pub(super) fn send(&mut self) {
        let text = self.draft.trim().to_string();
        if text.is_empty() {
            return;
        }
        let tos = self.draft_tos();
        let all = tos.is_empty();
        let speaker = if all { 0 } else { tos[0] };
        let at = local_hhmm();
        let you_id = self.next_id;
        self.next_id += 1;
        let re_id = self.next_id;
        self.next_id += 1;
        let reply = self.reply.unwrap_or(0);
        let born = self.ui;
        self.sent.push(Sent {
            id: you_id,
            from: YOU,
            tos: tos.clone(),
            all,
            text,
            at: at.clone(),
            reply,
            typing: false,
            born,
        });
        self.sent.push(Sent {
            id: re_id,
            from: speaker,
            tos: vec![YOU],
            all: false,
            text: canned(speaker).into(),
            at,
            reply: you_id,
            typing: true,
            born,
        });
        self.stamp(you_id, born);
        self.stamp(re_id, born);
        self.draft.clear();
        self.reply = None;
        self.at_open = false;
        self.auto = false;
        self.focused = true;
    }

    pub(super) fn needs_you(&self, id: u32, kind: u8, typing: bool, all: bool, tos: &[i8]) -> bool {
        kind == QUESTION
            && !typing
            && (all || tos.contains(&YOU))
            && !self
                .sent
                .iter()
                .any(|note| note.from == YOU && note.reply == id)
    }

    pub(super) fn on_key(
        &mut self,
        key: &str,
        shift: bool,
        control: bool,
        platform: bool,
        ch: Option<&str>,
    ) {
        if self.preview.is_some() && key == "escape" {
            self.preview = None;
            return;
        }
        if !self.focused {
            return;
        }
        let menu = self.menu();
        let open = !menu.is_empty();
        if open && (key == "down" || key == "up") {
            let n = menu.len();
            self.menu_ix = if key == "down" {
                (self.menu_ix + 1) % n
            } else {
                (self.menu_ix + n - 1) % n
            };
            return;
        }
        if open && (key == "enter" || key == "tab") {
            let ix = self.menu_ix.min(menu.len() - 1);
            self.insert_agent(menu[ix]);
            return;
        }
        if open && key == "escape" {
            self.at_open = false;
            self.menu_hold = true;
            return;
        }
        if key == "escape" && self.reply.is_some() {
            self.reply = None;
            return;
        }
        if key == "enter" && !shift {
            self.send();
            return;
        }
        if key == "enter" && shift {
            self.draft.push('\n');
            self.at_open = false;
            self.menu_hold = false;
            return;
        }
        if key == "backspace" {
            self.draft.pop();
            self.at_open = false;
            self.menu_hold = false;
            self.menu_ix = 0;
            return;
        }
        if control || platform {
            return;
        }
        let Some(ch) = ch else { return };
        let mut chars = ch.chars();
        let Some(c) = chars.next() else { return };
        if chars.next().is_some() || c.is_control() || self.draft.chars().count() >= 400 {
            return;
        }
        self.draft.push(c);
        self.at_open = false;
        self.menu_hold = false;
        self.menu_ix = 0;
    }
}

fn shown_n(clock: f32) -> usize {
    (5 + (clock / STEP).floor() as usize).min(SCRIPT.len())
}

fn typing_ix(clock: f32) -> Option<usize> {
    let s = 4 + (clock / STEP).floor() as usize;
    if s < SCRIPT.len() && s >= 4 && clock % STEP < 700. {
        Some(s)
    } else {
        None
    }
}

fn live(state: &CollaborationStreamState) -> bool {
    !state.sent.is_empty() || 4 + ((state.clock / STEP).floor() as usize) < SCRIPT.len()
}

fn near(scroll: &ScrollHandle) -> bool {
    let max = scroll.max_offset().y.as_f32();
    let off = scroll.offset().y.as_f32();
    max < 8. || (off + max).abs() < 24.
}

fn has_details(id: u32) -> bool {
    SCRIPT
        .get(id.wrapping_sub(1) as usize)
        .is_some_and(|note| !note.facts.is_empty() || !note.items.is_empty())
}

pub(super) fn who(id: i8) -> &'static str {
    if id == YOU {
        "You"
    } else if id == ALL {
        "everyone"
    } else {
        NAMES.get(id as usize).copied().unwrap_or("everyone")
    }
}

fn canned(agent: i8) -> &'static str {
    match agent {
        1 => "On it – I'll check that against the competitor pages.",
        2 => "Sure – I'll rework the copy and send it to Coder.",
        3 => "Done – switching it over and rebuilding the preview.",
        _ => "Got it – I'll pass that on and keep everyone on it.",
    }
}

pub(super) fn rows(state: &CollaborationStreamState) -> Vec<Row<'_>> {
    let n = shown_n(state.clock);
    let typing = typing_ix(state.clock);
    let mut out = Vec::with_capacity(n + state.sent.len());
    for i in 0..n {
        let note = &SCRIPT[i];
        let all = note.to == ALL;
        let mut tos = [0; 4];
        let tn = if all {
            0
        } else {
            tos[0] = note.to;
            1
        };
        out.push(Row {
            id: (i as u32) + 1,
            from: note.from,
            tos,
            tn,
            all,
            kind: note.kind,
            text: note.text,
            at: note.at,
            reply: note.reply as u32,
            typing: typing == Some(i),
            atts: note.atts,
            facts: note.facts,
            items: note.items,
        });
    }
    for note in &state.sent {
        let mut tos = [0; 4];
        let tn = note.tos.len().min(4) as u8;
        for (i, who) in note.tos.iter().take(4).enumerate() {
            tos[i] = *who;
        }
        out.push(Row {
            id: note.id,
            from: note.from,
            tos,
            tn,
            all: note.all,
            kind: REPLY_K,
            text: note.text.as_str(),
            at: note.at.as_str(),
            reply: note.reply,
            typing: note.typing,
            atts: &[],
            facts: &[],
            items: &[],
        });
    }
    out
}

fn local_hhmm() -> String {
    #[cfg(unix)]
    unsafe {
        #[repr(C)]
        struct Tm {
            sec: i32,
            min: i32,
            hour: i32,
            mday: i32,
            mon: i32,
            year: i32,
            wday: i32,
            yday: i32,
            isdst: i32,
            gmtoff: i64,
            zone: *const u8,
        }
        unsafe extern "C" {
            fn time(tloc: *mut i64) -> i64;
            fn localtime_r(clock: *const i64, result: *mut Tm) -> *mut Tm;
        }
        let mut secs: i64 = 0;
        time(&mut secs);
        let mut tm = std::mem::zeroed::<Tm>();
        if localtime_r(&secs, &mut tm).is_null() {
            return "00:00".into();
        }
        return format!("{:02}:{:02}", tm.hour, tm.min);
    }
    #[cfg(not(unix))]
    "00:00".into()
}

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) card: Hsla,
    pub(super) tray: Hsla,
    pub(super) bubble: Hsla,
    pub(super) bubble_hot: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) fill: Hsla,
    pub(super) well: Hsla,
    pub(super) you: Hsla,
    pub(super) you_line: Hsla,
    pub(super) you_hot: Hsla,
    pub(super) line: Hsla,
    pub(super) scrim: Hsla,
    pub(super) accent: Hsla,
    pub(super) solid: Hsla,
    pub(super) on_solid: Hsla,
    pub(super) wait_bg: Hsla,
    pub(super) wait_fg: Hsla,
    pub(super) focus: Hsla,
    pub(super) font: f32,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            card: hue(0xffffffff),
            tray: hue(0xffffffff),
            bubble: hue(0xffffffff),
            bubble_hot: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            fill: hue(0x0000000d),
            well: hue(0x00000009),
            you: hue(0x00000006),
            you_line: hue(0x0000000d),
            you_hot: hue(0x00000010),
            line: hue(0x00000014),
            scrim: hue(0xfafafab8),
            accent: hue(0x0060e2c3),
            solid: hue(0x000000e0),
            on_solid: hue(0xfcfcfcff),
            wait_bg: hue(0xff9c0029),
            wait_fg: hue(0xb25e00ff),
            focus: hue(0x0060e2b3),
            font: 13.,
        }
    } else {
        Skin {
            clean,
            card: hue(0xffffffff),
            tray: hue(0xf0f0f0ff),
            bubble: hue(0xf5f5f5ff),
            bubble_hot: hue(0xefefefff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x5f5f5fff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            fill: hue(0xebebefff),
            well: hue(0x0000000b),
            you: hue(0xffffffff),
            you_line: hue(0xe6e6e6ff),
            you_hot: hue(0xfbfbfbff),
            line: hue(0xecececff),
            scrim: hue(0xf0f0f0b8),
            accent: hue(0x4fb0feff),
            solid: hue(0x171717ff),
            on_solid: hue(0xffffffff),
            wait_bg: hue(0xfff1e0ff),
            wait_fg: hue(0xb25e00ff),
            focus: hue(0x0060e2b3),
            font: 13.5,
        }
    }
}

fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x0000000f),
            shade(1., 1., -1., 0x0000001a),
            shade(1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![shade(0., 0., 1., 0xecececff), shade(1., 2., 0., 0x0000000a)]
    }
}

pub(super) fn hover_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x0000001a),
            shade(2., 6., -2., 0x0000001f),
        ]
    } else {
        vec![
            shade(0., 0., 1., 0xe2e2e2ff),
            shade(2., 6., -2., 0x0000001a),
        ]
    }
}

pub(super) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x00000014),
            shade(12., 28., -10., 0x0000002e),
            shade(1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![
            shade(0., 0., 1., 0xe8e8e8ff),
            shade(12., 28., -10., 0x0000002e),
            shade(1., 2., 0., 0x0000000d),
        ]
    }
}

fn new_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x00000014),
            shade(6., 16., -6., 0x00000033),
        ]
    } else {
        pop_shadow(false)
    }
}

fn body_bg(sk: &Skin, you: bool, hot: bool) -> Hsla {
    if you {
        if hot {
            sk.you_hot
        } else {
            sk.you
        }
    } else if sk.clean {
        sk.card
    } else if hot {
        sk.bubble_hot
    } else {
        sk.bubble
    }
}

fn body_shadow(sk: &Skin, you: bool, hot: bool) -> Vec<BoxShadow> {
    if you {
        vec![BoxShadow::new(px(0.), px(0.), sk.you_line)
            .spread_radius(px(1.))
            .inset()]
    } else if sk.clean {
        if hot {
            hover_shadow(true)
        } else {
            card_shadow(true)
        }
    } else {
        vec![]
    }
}

fn slot(cell: &RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
    if cell.borrow().is_none() {
        *cell.borrow_mut() = Some(cx.focus_handle());
    }
    cell.borrow().clone().expect("focus")
}

pub(super) fn collaboration_stream_view(
    state: &CollaborationStreamState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let field = slot(&state.field, cx);
    let pop = slot(&state.pop, cx);
    let rows = rows(state);
    let picking = state.selected.is_some() || state.filter.is_some();
    let mut root = div()
        .id("collaboration-stream")
        .relative()
        .w(px(800.))
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(sk.ink)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _, _, cx| {
                g.collaboration_stream.selected = None;
                g.collaboration_stream.leave_field();
                cx.notify();
            }),
        );
    if !sk.clean {
        root = root.p(px(4.)).rounded(px(20.)).bg(sk.tray);
    }
    root.child(top_bar(state, &rows, &sk, cx))
        .child(log(state, &rows, picking, &sk, cx))
        .child(composer(state, &field, &sk, cx))
        .children(preview(state, &pop, &sk, cx))
        .into_any_element()
}

fn top_bar(
    state: &CollaborationStreamState,
    rows: &[Row],
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut speakers = Vec::new();
    for row in rows {
        if row.kind != SPAWN && !speakers.contains(&row.from) {
            speakers.push(row.from);
        }
    }
    let mut tabs = div().flex().flex_1().gap(px(2.)).min_w(px(0.));
    if sk.clean {
        tabs = tabs.ml(px(-8.));
    } else {
        tabs = tabs.p(px(2.));
    }
    tabs = tabs.child(tab_btn(None, state.filter.is_none(), "Everyone", sk, cx));
    for who in speakers {
        tabs = tabs.child(tab_btn(
            Some(who),
            state.filter == Some(who),
            who_name(who),
            sk,
            cx,
        ));
    }
    let mut bar = div().flex().items_center().gap(px(12.));
    if sk.clean {
        bar = bar.pb(px(4.));
    } else {
        bar = bar.pt(px(2.)).pr(px(12.)).pb(px(6.)).pl(px(2.));
    }
    bar = bar.child(tabs);
    if live(state) {
        bar = bar.child(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child(live_dot(sk.accent))
                .child("Live"),
        );
    }
    bar.into_any_element()
}

fn who_name(id: i8) -> &'static str {
    who(id)
}

fn tab_btn(
    agent: Option<i8>,
    on: bool,
    label: &'static str,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut el = div()
        .id(format!("cs-tab-{}", agent.map(|id| id + 2).unwrap_or(0)))
        .h(px(28.))
        .px(px(8.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(7.))
        .rounded(px(7.))
        .text_size(px(12.5))
        .line_height(px(16.))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |g, _, _, cx| {
                g.collaboration_stream.leave_field();
                g.collaboration_stream.selected = None;
                g.collaboration_stream.filter = agent;
                cx.stop_propagation();
                cx.notify();
            }),
        );
    if on {
        el = el
            .text_color(sk.ink)
            .bg(if sk.clean { sk.fill } else { sk.card });
        if !sk.clean {
            el = el.shadow(card_shadow(false));
        }
    } else {
        el = el
            .text_color(sk.muted)
            .hover(|style| style.text_color(sk.text));
    }
    if let Some(agent) = agent {
        el = el.child(mark(&format!("tab-{agent}"), agent, false, 1., sk.ink));
    }
    el.child(
        div()
            .max_w(px(160.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(label),
    )
    .into_any_element()
}

fn live_dot(accent: Hsla) -> AnyElement {
    div()
        .size(px(6.))
        .rounded_full()
        .bg(accent)
        .flex_shrink_0()
        .with_animation(
            "cs-live",
            Animation::new(Duration::from_millis(1400))
                .repeat()
                .with_easing(ease_io),
            |el, t| {
                let o = if t < 0.5 {
                    1. - 0.65 * (t / 0.5)
                } else {
                    0.35 + 0.65 * ((t - 0.5) / 0.5)
                };
                el.opacity(o)
            },
        )
        .into_any_element()
}

fn log(
    state: &CollaborationStreamState,
    rows: &[Row],
    picking: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut list = Vec::new();
    for index in 0..rows.len() {
        list.push(message(state, rows, index, picking, sk, cx));
    }
    let mut scroll = div()
        .id("cs-log")
        .h(px(500.))
        .overflow_y_scroll()
        .track_scroll(&state.scroll)
        .pt(px(18.))
        .pb(px(20.))
        .on_scroll(cx.listener(|g, ev: &ScrollEvent, _, cx| {
            let y = match ev.delta {
                ScrollDelta::Pixels(p) => p.y.as_f32(),
                ScrollDelta::Lines(p) => p.y * 18.,
            };
            if y > 0.5 {
                g.collaboration_stream.follow = false;
                g.collaboration_stream.unpin_until = g.collaboration_stream.ui + 160.;
            }
            cx.notify();
        }));
    if sk.clean {
        scroll = scroll.mx(px(-8.)).px(px(8.));
    } else {
        scroll = scroll.px(px(12.));
    }
    if list.is_empty() {
        scroll = scroll.child(
            div()
                .py(px(20.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child(if live(state) {
                    "Waiting for the first message…"
                } else {
                    "No messages in this run"
                }),
        );
    } else {
        scroll = scroll.children(list);
    }
    let mut panel = div().relative();
    if !sk.clean {
        panel = panel
            .rounded(px(16.))
            .bg(sk.card)
            .shadow(card_shadow(false));
    }
    panel = panel.child(scroll);
    if state.pending > 0 {
        let n = state.pending;
        panel = panel.child(
            div()
                .absolute()
                .bottom(px(8.))
                .left(px(0.))
                .right(px(0.))
                .flex()
                .justify_center()
                .child(
                    div()
                        .id("cs-new")
                        .h(px(26.))
                        .px(px(10.))
                        .rounded(px(13.))
                        .bg(sk.card)
                        .shadow(new_shadow(sk.clean))
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(sk.ink)
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |g, _, _, cx| {
                                g.collaboration_stream.follow = true;
                                g.collaboration_stream.pending = 0;
                                g.collaboration_stream.scroll.scroll_to_bottom();
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        )
                        .child(format!("{n} new ↓"))
                        .with_animation(
                            "cs-new-in",
                            Animation::new(Duration::from_millis(260)).with_easing(ease_std),
                            |el, t| el.opacity(t),
                        ),
                ),
        );
    }
    panel.into_any_element()
}

fn kept(row: &Row, selected: Option<u32>, filter: Option<i8>) -> bool {
    if let Some(id) = selected {
        return row.id == id;
    }
    let Some(agent) = filter else { return true };
    row.from == agent
        || (!row.all && row.tos[..row.tn as usize].contains(&agent))
        || (row.all && row.from != agent)
}

fn message(
    state: &CollaborationStreamState,
    rows: &[Row],
    index: usize,
    picking: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let row = &rows[index];
    let id = row.id;
    let you = row.from == YOU;
    let prev = index.checked_sub(1).map(|i| &rows[i]);
    let same = prev.is_some_and(|prev| {
        prev.kind != SPAWN
            && row.kind != SPAWN
            && prev.from == row.from
            && prev.all == row.all
            && prev.tn == row.tn
            && prev.tos == row.tos
            && !prev.typing
    });
    let dim = if picking && !kept(row, state.selected, state.filter) {
        0.3
    } else {
        1.
    };
    let fresh = state.arriving(id);
    if row.kind == SPAWN {
        let target = if row.all { "everyone" } else { who(row.tos[0]) };
        let line = div()
            .id(format!("cs-sys-{id}"))
            .h(px(30.))
            .mx(px(-8.))
            .pl(px(34.))
            .pr(px(8.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |g, _, _, cx| {
                    g.collaboration_stream.pick(id);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(sk.faint)
                    .whitespace_nowrap()
                    .child(format!("{} started ", who(row.from))),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(sk.muted)
                    .whitespace_nowrap()
                    .child(target),
            );
        return finish(line, fresh, dim, id, state.loop_n);
    }
    let selected = state.selected == Some(id);
    let flashing = state.flash == Some(id) && state.ui < state.flash_until;
    let group = format!("cs-m-{id}");
    let quote = row.reply;
    let quote_row = if quote != 0 && prev.is_none_or(|prev| prev.id != quote) {
        rows.iter().find(|item| item.id == quote)
    } else {
        None
    };
    let mut body = div()
        .max_w(px(560.))
        .pt(px(10.))
        .px(px(12.))
        .pb(px(11.))
        .rounded(px(12.))
        .flex()
        .flex_col()
        .gap(px(7.))
        .bg(body_bg(sk, you, selected))
        .shadow(body_shadow(sk, you, selected))
        .group_hover(group.clone(), {
            let hot_bg = body_bg(sk, you, true);
            let hot = body_shadow(sk, you, true);
            move |style| style.bg(hot_bg).shadow(hot)
        });
    if !same {
        body = body.child(head(state, row, sk, cx));
    }
    let quote_bg = if you && sk.clean { sk.card } else { sk.well };
    if let Some(quoted) = quote_row {
        let show_to = !row.all && row.tos[..row.tn as usize].contains(&quoted.from);
        body = body.child(quote_el(quoted, show_to, quote_bg, sk, cx));
    } else if !same {
        body = body.child(to_chip(row, quote_bg, sk));
    }
    if row.typing && row.kind != SPAWN {
        body = body.child(writing(&format!("m-{id}"), sk.muted, sk.font));
    } else if !row.text.is_empty() {
        let ink = sk.ink;
        let color = if selected { sk.ink } else { sk.text };
        let mut block = div()
            .text_color(color)
            .group_hover(group.clone(), move |style| style.text_color(ink))
            .child(rich(row.text, sk));
        if !selected {
            block = block.max_h(px(60.)).overflow_hidden();
        }
        body = body.child(block);
    }
    if !row.typing && !row.atts.is_empty() {
        body = body.child(files(row, sk, cx));
    }
    let body = if flashing {
        let clean = sk.clean;
        let focus = sk.focus;
        let n = state.flash_n;
        body.with_animation(
            format!("cs-flash-{id}-{n}"),
            Animation::new(Duration::from_millis(1400)).with_easing(ease_std),
            move |el, t| {
                let on = (0.2..=0.6).contains(&t);
                let shadow = if on {
                    vec![BoxShadow::new(px(0.), px(0.), focus).spread_radius(px(2.))]
                } else if clean {
                    card_shadow(true)
                } else {
                    vec![]
                };
                el.shadow(shadow)
            },
        )
        .into_any_element()
    } else {
        body.into_any_element()
    };
    let mut col = div()
        .min_w(px(0.))
        .max_w(px(560.))
        .flex()
        .flex_col()
        .gap(px(0.));
    if you {
        col = col.items_end();
    }
    col = col.child(body);
    if selected && (!row.facts.is_empty() || !row.items.is_empty()) {
        col = col.child(details(row, state.open_n, sk, cx));
    }
    let mut line = div()
        .id(format!("cs-msg-{id}"))
        .group(group)
        .mx(px(-8.))
        .px(px(8.))
        .py(px(4.))
        .rounded(px(14.))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |g, _, _, cx| {
                g.collaboration_stream.pick(id);
                cx.stop_propagation();
                cx.notify();
            }),
        );
    if same {
        line = line.mt(px(-2.));
    }
    if you {
        line = line.flex().justify_end().child(col);
    } else {
        let side = div()
            .w(px(16.))
            .h(px(38.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center();
        let side = if same {
            side
        } else {
            side.child(mark(
                &format!("side-{id}"),
                row.from,
                row.typing,
                1.,
                sk.ink,
            ))
        };
        line = line
            .flex()
            .gap(px(10.))
            .items_start()
            .child(side)
            .child(col);
    }
    finish(line, fresh, dim, id, state.loop_n)
}

fn finish(el: Stateful<Div>, fresh: bool, dim: f32, id: u32, loop_n: u32) -> AnyElement {
    if fresh {
        el.opacity(0.)
            .relative()
            .top(px(6.))
            .with_animation(
                format!("cs-in-{id}-{loop_n}"),
                Animation::new(Duration::from_millis(420)).with_easing(ease_out),
                move |el, t| el.opacity(dim * t).top(px(6. * (1. - t))),
            )
            .into_any_element()
    } else {
        el.opacity(dim).into_any_element()
    }
}
