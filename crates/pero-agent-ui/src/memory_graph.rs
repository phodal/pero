macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
// Memory Graph ring. The gallery clock follows the affectUI demo; a click freezes the script.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::memory_graph_draw::*;

const TITLE: &str = "What Assistant knows and can reach";
const RESET_AT: f32 = 17_950.;
const FADE_AT: f32 = 17_500.;

pub(super) struct Mem {
    pub id: &'static str,
    pub tag: &'static str,
    pub text: &'static str,
    pub source: &'static str,
    pub file: &'static str,
    pub kind: Mark,
    pub via: Option<&'static str>,
    pub related: &'static [&'static str],
    pub replaces: Option<&'static str>,
    pub learned: &'static str,
    pub uses: u16,
    tier: u8,
}

pub(super) struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub access: &'static str,
    pub scope: &'static str,
    pub note: &'static str,
    pub ago: Option<&'static str>,
    pub calls: Option<u16>,
    pub mark: Mark,
    pub catalog: bool,
}

struct Step {
    at: f32,
    using: Option<&'static [&'static str]>,
    recall: Option<&'static [&'static str]>,
    learn: Option<&'static str>,
}

const MEMS: [Mem; 7] = [
    Mem { id: "f1", tag: "Preference", text: "Prefers short answers", source: "You asked for it twice", file: "Chat · Feedback", kind: Mark::Chat, via: None, related: &[], replaces: None, learned: "Sep 5", uses: 63, tier: 0 },
    Mem { id: "y1", tag: "About you", text: "Product designer at Lumen", source: "From your profile", file: "maya-cv.pdf", kind: Mark::Pdf, via: None, related: &[], replaces: None, learned: "Sep 2", uses: 41, tier: 0 },
    Mem { id: "p1", tag: "Project", text: "Redesign ships Dec 4", source: "From the kickoff notes", file: "kickoff-notes.docx", kind: Mark::Doc, via: Some("notion"), related: &[], replaces: None, learned: "Oct 6", uses: 17, tier: 0 },
    Mem { id: "p5", tag: "Project", text: "Q4 design budget €48k", source: "From the budget sheet", file: "budget-q4.xlsx", kind: Mark::Sheet, via: None, related: &["p1"], replaces: None, learned: "Oct 28", uses: 5, tier: 0 },
    Mem { id: "f4", tag: "Preference", text: "Likes dark mockups", source: "Picked in the last three drafts", file: "redesign-drafts.fig", kind: Mark::Fig, via: Some("figma"), related: &[], replaces: None, learned: "Nov 15", uses: 0, tier: 1 },
    Mem { id: "p4", tag: "Project", text: "Redesign ships Dec 11", source: "Lea moved it in today's standup", file: "standup-nov-14.md", kind: Mark::Md, via: Some("notion"), related: &["p5"], replaces: Some("p1"), learned: "Nov 15", uses: 0, tier: 2 },
    Mem { id: "file-added", tag: "File", text: "lumen notes", source: "You added it just now", file: "lumen-notes.md", kind: Mark::Md, via: None, related: &[], replaces: None, learned: "Dec 1", uses: 0, tier: 3 },
];

pub(super) const TOOLS: [Tool; 8] = [
    Tool { id: "github", name: "GitHub", access: "Read & write", scope: "lumen/web", note: "Opened PR #482", ago: Some("42m ago"), calls: Some(318), mark: Mark::Git, catalog: false },
    Tool { id: "linear", name: "Linear", access: "Read", scope: "Redesign", note: "Listed the redesign issues", ago: Some("3h ago"), calls: Some(96), mark: Mark::Linear, catalog: false },
    Tool { id: "notion", name: "Notion", access: "Read", scope: "Design wiki", note: "Read the standup notes", ago: Some("1d ago"), calls: Some(71), mark: Mark::Notion, catalog: false },
    Tool { id: "figma", name: "Figma", access: "Read", scope: "Lumen files", note: "Looked at the latest drafts", ago: Some("5h ago"), calls: Some(44), mark: Mark::Figma, catalog: false },
    Tool { id: "vercel", name: "Vercel", access: "Deploy", scope: "Previews", note: "Deployed a preview", ago: Some("2d ago"), calls: Some(23), mark: Mark::Vercel, catalog: false },
    Tool { id: "slack", name: "Slack", access: "Read", scope: "#redesign", note: "Just connected", ago: None, calls: None, mark: Mark::Slack, catalog: true },
    Tool { id: "gmail", name: "Gmail", access: "Read", scope: "Inbox", note: "Just connected", ago: None, calls: None, mark: Mark::Gmail, catalog: true },
    Tool { id: "drive", name: "Google Drive", access: "Read", scope: "Lumen", note: "Just connected", ago: None, calls: None, mark: Mark::Drive, catalog: true },
];

const STEPS: [Step; 10] = [
    Step { at: 900., using: Some(&["linear"]), recall: Some(&["f1"]), learn: None },
    Step { at: 3_000., using: Some(&[]), recall: Some(&[]), learn: None },
    Step { at: 3_600., using: Some(&["figma"]), recall: None, learn: None },
    Step { at: 4_700., using: None, recall: None, learn: Some("f4") },
    Step { at: 5_600., using: Some(&[]), recall: None, learn: None },
    Step { at: 7_200., using: Some(&["notion"]), recall: None, learn: None },
    Step { at: 8_300., using: None, recall: None, learn: Some("p4") },
    Step { at: 9_200., using: Some(&[]), recall: None, learn: None },
    Step { at: 11_400., using: Some(&["github"]), recall: Some(&["p4", "p5"]), learn: None },
    Step { at: 14_200., using: Some(&[]), recall: Some(&[]), learn: None },
];

const PIXELS: [bool; 9] = [false, true, false, true, true, true, true, false, true];
const PIXEL_DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

pub(super) struct Beam {
    pub to: &'static str,
    pub via: Option<&'static str>,
    pub learn: bool,
    pub hide: bool,
    pub at: f32,
    pub dur: f32,
    pub glowed: bool,
}

struct Glow {
    id: &'static str,
    at: f32,
    side: Side,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Open {
    Mem(&'static str),
    Tool(&'static str),
    MoreMem,
    MoreTool,
    Add,
    AddWide,
}

pub(super) struct MemoryGraphState {
    pub(super) auto: bool,
    clock: f32,
    pub(super) motion: f32,
    step: usize,
    using: Vec<&'static str>,
    recall: Vec<&'static str>,
    extra: u8,
    file: bool,
    gone: Vec<&'static str>,
    off: Vec<&'static str>,
    pub(super) added: Vec<&'static str>,
    mem_at: Vec<(&'static str, usize)>,
    pub(super) beams: Vec<Beam>,
    glows: Vec<Glow>,
    pub(super) open: Option<Open>,
    pub(super) opened_at: f32,
}

impl MemoryGraphState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            clock: 0.,
            motion: 0.,
            step: 0,
            using: Vec::new(),
            recall: Vec::new(),
            extra: 0,
            file: false,
            gone: Vec::new(),
            off: Vec::new(),
            added: Vec::new(),
            mem_at: Vec::new(),
            beams: Vec::new(),
            glows: Vec::new(),
            open: None,
            opened_at: 0.,
        };
        state.reassign();
        state
    }

    pub(super) fn tick(&mut self) {
        self.motion += 50.;
        self.settle();
        if !self.auto {
            return;
        }
        self.clock += 50.;
        if self.clock >= RESET_AT {
            *self = Self::new();
            return;
        }
        self.apply();
    }

    fn settle(&mut self) {
        let placed = self.layout();
        let mut born = Vec::new();
        for beam in &mut self.beams {
            if beam.glowed || self.motion - beam.at < beam.dur * 0.88 {
                continue;
            }
            beam.glowed = true;
            if let Some(card) = placed.card(beam.to) {
                let side = placed.wire(beam.to).map(|wire| wire.side).unwrap_or(Side::Left);
                born.push(Glow { id: card.id, at: beam.at + beam.dur * 0.88, side });
            }
        }
        self.glows.extend(born);
        let motion = self.motion;
        self.glows.retain(|glow| motion - glow.at < 950.);
        self.beams.retain(|beam| motion - beam.at < beam.dur.max(beam.dur * 0.88 + 420.));
    }

    fn apply(&mut self) {
        while self.step < STEPS.len() && self.clock >= STEPS[self.step].at {
            let step = &STEPS[self.step];
            if let Some(list) = step.using {
                for id in list {
                    if !self.using.contains(id) {
                        self.spawn(id, None, false, false);
                    }
                }
                self.using = list.to_vec();
            }
            if let Some(list) = step.recall {
                self.recall = list.to_vec();
            }
            if let Some(id) = step.learn {
                self.learn(id);
            }
            self.step += 1;
        }
    }

    fn learn(&mut self, id: &'static str) {
        if id == "f4" {
            self.extra = self.extra.max(1);
        }
        if id == "p4" {
            self.extra = self.extra.max(2);
        }
        self.reassign();
        let via = MEMS.iter().find(|mem| mem.id == id).and_then(|mem| mem.via);
        self.spawn(id, via, true, true);
    }

    fn spawn(&mut self, to: &'static str, via: Option<&'static str>, learn: bool, hide: bool) {
        let placed = self.layout();
        let curve = travel(&placed, to, via);
        let dur = (380. + curve_len(&curve) * 1.6).clamp(520., 1300.);
        self.beams.push(Beam { to, via, learn, hide, at: self.motion, dur, glowed: false });
    }

    fn reassign(&mut self) {
        let ids = self.memory_ids();
        let overflow = ids.len() > 6;
        let hold = ORDER[5];
        let mut taken = [false; 6];
        if overflow {
            taken[hold] = true;
        }
        let mut next = Vec::new();
        for (id, spot) in self.mem_at.clone() {
            if ids.contains(&id) && !(overflow && spot == hold) && spot < 6 && !taken[spot] {
                taken[spot] = true;
                next.push((id, spot));
            }
        }
        for id in ids {
            if next.iter().any(|(kept, _)| *kept == id) {
                continue;
            }
            if let Some(spot) = ORDER.into_iter().find(|spot| !taken[*spot]) {
                taken[spot] = true;
                next.push((id, spot));
            }
        }
        self.mem_at = next;
    }

    fn memory_ids(&self) -> Vec<&'static str> {
        MEMS.iter().filter(|mem| self.born(mem) && !self.gone.contains(&mem.id)).map(|mem| mem.id).collect()
    }

    fn tool_ids(&self) -> Vec<&'static str> {
        let mut ids: Vec<_> = TOOLS.iter().filter(|tool| !tool.catalog).map(|tool| tool.id).collect();
        ids.extend(self.added.iter().copied());
        ids
    }

    fn born(&self, mem: &Mem) -> bool {
        match mem.tier {
            0 => true,
            1 => self.extra >= 1,
            2 => self.extra >= 2,
            _ => self.file,
        }
    }

    pub(super) fn present(&self) -> Vec<&'static Mem> {
        MEMS.iter().filter(|mem| self.born(mem) && !self.gone.contains(&mem.id)).collect()
    }

    fn tools(&self) -> Vec<&'static Tool> {
        self.tool_ids().iter().filter_map(|id| TOOLS.iter().find(|tool| tool.id == *id)).collect()
    }

    pub(super) fn find(&self, id: &str) -> Option<&'static Mem> {
        self.present().into_iter().find(|mem| mem.id == id)
    }

    pub(super) fn find_tool(&self, id: &str) -> Option<&'static Tool> {
        self.tools().into_iter().find(|tool| tool.id == id)
    }

    pub(super) fn layout(&self) -> Ring {
        let ids = self.memory_ids();
        let overflow: Vec<_> = ids.iter().copied().filter(|id| !self.mem_at.iter().any(|(kept, _)| kept == id)).collect();
        scene(&self.mem_at, &overflow, &self.tool_ids())
    }

    fn memory_count(&self) -> usize {
        self.present().iter().filter(|mem| !self.outdated(mem.id)).count()
    }

    pub(super) fn outdated(&self, id: &str) -> bool {
        self.present().iter().any(|mem| mem.replaces == Some(id))
    }

    pub(super) fn is_off(&self, id: &str) -> bool {
        self.off.contains(&id)
    }

    pub(super) fn hidden(&self, id: &str) -> bool {
        self.beams.iter().any(|beam| beam.hide && beam.to == id && !beam.glowed)
    }

    pub(super) fn mem_hot(&self, id: &str) -> bool {
        self.recall.contains(&id) && !self.is_off(id) && self.find(id).is_some()
    }

    pub(super) fn tool_hot(&self, id: &str) -> bool {
        self.using.contains(&id) && !self.is_off(id) && self.find_tool(id).is_some()
    }

    fn learning(&self) -> bool {
        self.beams.iter().any(|beam| beam.learn && self.motion - beam.at < beam.dur)
    }

    fn agent_line(&self) -> String {
        let using: Vec<_> = self.using.iter().copied().filter(|id| self.tool_hot(id)).collect();
        let recall: Vec<_> = self.recall.iter().copied().filter(|id| self.mem_hot(id)).collect();
        if !using.is_empty() {
            let names = using.iter().filter_map(|id| self.find_tool(id).map(|tool| tool.name)).collect::<Vec<_>>().join(", ");
            format!("Using {names}")
        } else if !recall.is_empty() {
            let word = if recall.len() == 1 { "memory" } else { "memories" };
            format!("Recalling {} {word}", recall.len())
        } else if self.learning() {
            "Learning…".to_string()
        } else {
            "Personal assistant".to_string()
        }
    }

    fn live(&self) -> bool {
        self.agent_line() != "Personal assistant"
    }

    fn fade(&self) -> f32 {
        if self.clock < FADE_AT {
            1.
        } else {
            let t = ((self.clock - FADE_AT) / 400.).clamp(0., 1.);
            1. - bez(t, 0.25, 0.1, 0.25, 1.)
        }
    }

    pub(super) fn links(&self, id: &str) -> Vec<(&'static str, bool)> {
        let Some(mem) = self.find(id) else { return Vec::new(); };
        let mut out = Vec::new();
        let push = |item: &'static str, list: &mut Vec<(&'static str, bool)>, open: &Mem| {
            if item == open.id || list.iter().any(|(kept, _)| *kept == item) || self.find(item).is_none() {
                return;
            }
            let other = MEMS.iter().find(|mem| mem.id == item);
            let replace = open.replaces == Some(item) || other.is_some_and(|mem| mem.replaces == Some(open.id));
            list.push((item, replace));
        };
        for rel in mem.related {
            push(rel, &mut out, mem);
        }
        if let Some(rep) = mem.replaces {
            push(rep, &mut out, mem);
        }
        for other in self.present() {
            if other.related.contains(&mem.id) || other.replaces == Some(mem.id) {
                push(other.id, &mut out, mem);
            }
        }
        out
    }

    pub(super) fn pick(&mut self, open: Option<Open>) {
        self.auto = false;
        if self.open != open {
            self.opened_at = self.motion;
        }
        self.open = open;
    }

    pub(super) fn toggle_mem(&mut self, id: &'static str) {
        let next = match self.open {
            Some(Open::Mem(current)) if current == id => None,
            _ => Some(Open::Mem(id)),
        };
        self.pick(next);
    }

    pub(super) fn toggle_tool(&mut self, id: &'static str) {
        let next = match self.open {
            Some(Open::Tool(current)) if current == id => None,
            _ => Some(Open::Tool(id)),
        };
        self.pick(next);
    }

    pub(super) fn toggle_off(&mut self, id: &'static str) {
        self.auto = false;
        if let Some(index) = self.off.iter().position(|item| *item == id) {
            self.off.remove(index);
        } else {
            self.off.push(id);
        }
    }

    pub(super) fn forget(&mut self, id: &'static str) {
        self.auto = false;
        if !self.gone.contains(&id) {
            self.gone.push(id);
        }
        self.reassign();
        self.open = None;
    }

    pub(super) fn add_tool(&mut self, id: &'static str) {
        self.auto = false;
        if !self.added.contains(&id) {
            self.added.push(id);
            self.spawn(id, None, false, true);
        }
        self.open = None;
    }

    pub(super) fn add_file(&mut self) {
        self.auto = false;
        if !self.file {
            self.file = true;
            self.reassign();
            self.spawn("file-added", None, true, true);
        }
        self.open = None;
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn argb(rgb: u32, alpha: f32) -> Hsla {
    hue((rgb << 8) | ((alpha.clamp(0., 1.) * 255.).round() as u32))
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..6 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}

pub(super) fn ease_node(t: f32, clean: bool) -> f32 {
    if clean { bez(t, 0.32, 0.72, 0.24, 1.) } else { bez(t, 0.22, 1., 0.36, 1.) }
}

pub(super) fn ease_light(t: f32) -> f32 {
    bez(t, 0.45, 0., 0.3, 1.)
}

fn ease_floor(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

fn floor_op(age: f32) -> f32 {
    let eased = ease_floor((age / 950.).clamp(0., 1.));
    if eased <= 0.3 { 1. } else { (1. - (eased - 0.3) / 0.7).clamp(0., 1.) }
}

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}

pub(super) fn inset(spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread)).inset()
}

pub(super) struct Skin {
    pub clean: bool,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub tag: Hsla,
    pub card: Hsla,
    pub brand: Hsla,
    pub hot_bg: Hsla,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    Skin {
        clean,
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        tag: hue(if clean { 0x0000000a } else { 0xf5f5f5ff }),
        card: hue(0xffffffff),
        brand: hue(if clean { 0x006dcbf2 } else { 0x2456d6ff }),
        hot_bg: hue(0xedf7ffff),
    }
}

pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}

fn face(sk: &Skin, hot: bool, open: bool, old: bool, linked: bool) -> (Hsla, Vec<BoxShadow>) {
    if hot {
        let shadow = if sk.clean {
            vec![inset(0.5, 0x0190fe80), shade(0., 0., 0., 2., 0x0190fe17)]
        } else {
            vec![inset(1., 0x0190fe73), shade(0., 0., 0., 2., 0x0190fe1a)]
        };
        return (sk.hot_bg, shadow);
    }
    if open {
        let shadow = if sk.clean {
            vec![inset(0.5, 0x0190fe99), shade(0., 2., 6., -2., 0x0000001f)]
        } else {
            vec![inset(1., 0x0190fe8c), shade(0., 4., 12., -4., 0x0000001a)]
        };
        return (sk.card, shadow);
    }
    if linked {
        return (sk.card, hover_shadow(sk.clean));
    }
    if old {
        let shadow = if sk.clean {
            vec![shade(0., 0., 0., 0.5, 0x00000009), shade(0., 1., 1., -1., 0x0000000f), shade(0., 1., 2., 0., 0x0000000a)]
        } else {
            vec![shade(0., 0., 0., 1., 0xf2f2f2ff), shade(0., 1., 2., 0., 0x00000008)]
        };
        return (sk.card, shadow);
    }
    (sk.card, card_shadow(sk.clean))
}

fn hover_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x0000001a), shade(0., 2., 6., -2., 0x0000001f)]
    } else {
        vec![shade(0., 0., 0., 1., 0xe0e0e0ff), shade(0., 4., 12., -4., 0x0000001a)]
    }
}

fn agent_shadow(clean: bool, open: bool) -> Vec<BoxShadow> {
    if open {
        return face(&skin(if clean { Look::Clean } else { Look::Default }), false, true, false, false).1;
    }
    let mut shadow = card_shadow(clean);
    shadow.push(if clean { shade(0., 6., 18., -8., 0x00000029) } else { shade(0., 8., 20., -10., 0x00000024) });
    shadow
}

pub(super) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 12., 28., -10., 0x0000002e), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 16., 32., -12., 0x00000033)]
    }
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn weight(clean: bool) -> FontWeight {
    if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }
}

pub(super) fn name_size(clean: bool) -> f32 {
    if clean { 13. } else { 13.5 }
}

pub(super) fn sub_size(clean: bool) -> f32 {
    if clean { 12. } else { 12.5 }
}

pub(super) fn body_size(clean: bool) -> f32 {
    if clean { 12. } else { 12.5 }
}

pub(super) fn body_lh(clean: bool) -> f32 {
    if clean { 16. } else { 17. }
}

fn radius(clean: bool) -> f32 {
    if clean { 8. } else { 14. }
}

pub(super) fn ellipsis(text: &str, size: f32, lh: f32, color: Hsla, font: FontWeight) -> Div {
    div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(size)).line_height(px(lh)).font_weight(font).text_color(color).child(text.to_string())
}

pub(super) fn chip(text: &str, sk: &Skin, run: bool) -> AnyElement {
    let h = if sk.clean { 18. } else { 20. };
    let pad = if sk.clean { 6. } else { 8. };
    div().h(px(h)).px(px(pad)).rounded(px(if sk.clean { 5. } else { 999. })).flex().items_center().text_size(px(if sk.clean { 11. } else { 11.5 })).line_height(px(h)).font_weight(if sk.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM }).bg(if run { hue(0xe6f0fcf8) } else { sk.tag }).text_color(if run { sk.brand } else { sk.text }).child(text.to_string()).into_any_element()
}

pub(super) fn kind_line(mem: &Mem) -> String {
    let mut line = match mem.kind {
        Mark::Chat => "Chat",
        Mark::Pdf => "PDF",
        Mark::Doc => "Word",
        Mark::Sheet => "Excel",
        Mark::Fig | Mark::Figma => "Figma",
        Mark::Md => "Markdown",
        _ => "File",
    }.to_string();
    if let Some(via) = mem.via.and_then(|id| TOOLS.iter().find(|tool| tool.id == id)) {
        line.push_str(" · via ");
        line.push_str(via.name);
    }
    line
}

fn rise_t(state: &MemoryGraphState, id: &str, clean: bool) -> Option<f32> {
    let beam = state.beams.iter().find(|beam| beam.hide && beam.to == id && beam.glowed)?;
    let age = state.motion - (beam.at + beam.dur * 0.88);
    if age >= 420. {
        None
    } else {
        Some(ease_node((age / 420.).clamp(0., 1.), clean))
    }
}

fn placed_box(rect: Rect, pop: Option<f32>) -> (f32, f32, f32, f32, f32) {
    let Some(t) = pop else { return (rect.x, rect.y, rect.w, rect.h, 1.); };
    let scale = 0.96 + 0.04 * t;
    let dw = rect.w * (1. - scale);
    let dh = rect.h * (1. - scale);
    (rect.x + dw / 2., rect.y + dh / 2., (rect.w * scale).max(1.), (rect.h * scale).max(1.), t.max(0.001))
}

fn glow_for(state: &MemoryGraphState, id: &str) -> Option<(f32, Side)> {
    let glow = state.glows.iter().rev().find(|glow| glow.id == id)?;
    let age = state.motion - glow.at;
    (age >= 0. && age < 950.).then_some((floor_op(age), glow.side))
}

pub(super) fn memory_graph_view(state: &MemoryGraphState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look);
    let placed = state.layout();
    let (pop, pop_bottom) = popover(state, &sk, &placed, cx);
    let stage_h = placed.h.max(pop_bottom);
    let mut nodes = Vec::new();
    nodes.push(wire_paint(state, &placed));
    nodes.push(agent_card(state, &sk, &placed, cx));
    for card in &placed.cards {
        if state.hidden(card.id) && card.more.is_empty() {
            continue;
        }
        nodes.push(if card.more.is_empty() && card.mem {
            memory_card(state, &sk, card, cx)
        } else if card.more.is_empty() {
            tool_card(state, &sk, card, cx)
        } else {
            more_card(state, &sk, card, cx)
        });
    }
    nodes.extend(dots(state, &sk, &placed));
    if let Some(pop) = pop {
        nodes.push(pop);
    }
    let count = state.memory_count();
    let mem_label = match count {
        0 => "Nothing remembered yet".to_string(),
        1 => "1 memory".to_string(),
        n => format!("{n} memories"),
    };
    let tools = state.tool_ids().len();
    let tool_label = match tools {
        1 => "1 tool".to_string(),
        n => format!("{n} tools"),
    };
    let sum_lh = if sk.clean { 16. } else { 18. };
    div()
        .id("memory-graph")
        .w(px(STAGE_W))
        .font_family("Inter")
        .text_size(px(if sk.clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(sk.text)
        .opacity(state.fade().max(0.001))
        .child(
            div().flex().items_center().gap(px(8.)).mb(px(12.)).child(
                ellipsis(TITLE, if sk.clean { 13. } else { 14. }, 20., if sk.clean { sk.strong } else { sk.ink }, weight(sk.clean)).flex_1(),
            ).child(
                div().ml_auto().flex().items_center().gap_x(px(10.)).gap_y(px(4.)).text_size(px(if sk.clean { 12. } else { 12.5 })).line_height(px(sum_lh)).text_color(sk.muted).font_features(nums()).child(div().h(px(sum_lh)).flex().items_center().line_height(px(sum_lh)).child(mem_label)).when(tools > 0, |row| row.child(div().h(px(sum_lh)).flex().items_center().line_height(px(sum_lh)).child(tool_label))),
            ),
        )
        .child(div().relative().w(px(STAGE_W)).h(px(stage_h)).children(nodes))
        .into_any_element()
}

fn dots(state: &MemoryGraphState, sk: &Skin, placed: &Ring) -> Vec<AnyElement> {
    let mut seen = Vec::new();
    let mut dots = Vec::new();
    for wire in &placed.wires {
        let Some(card) = placed.cards.iter().find(|card| card.id == wire.id) else { continue };
        if card.more.is_empty() && card.mem && state.hidden(card.id) {
            continue;
        }
        let key = ((wire.from.x * 2.).round() as i32, (wire.from.y * 2.).round() as i32);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        dots.push(
            div().absolute().left(px(wire.from.x - 3.75)).top(px(wire.from.y - 3.75)).size(px(7.5)).rounded_full().bg(sk.card).border(px(1.5)).border_color(hue(0x83c7feff)).into_any_element(),
        );
    }
    dots
}

fn frame(id: String, box_: (f32, f32, f32, f32, f32), radius: f32, bg: Hsla, shadow: Vec<BoxShadow>, hover: Option<Vec<BoxShadow>>, hover_opacity: Option<f32>) -> Stateful<Div> {
    let mut node = div().id(id).absolute().left(px(box_.0)).top(px(box_.1)).w(px(box_.2)).h(px(box_.3)).opacity(box_.4).rounded(px(radius)).overflow_hidden().bg(bg).shadow(shadow).cursor_pointer();
    if let Some(over) = hover {
        node = node.hover(move |el| {
            let el = if let Some(op) = hover_opacity { el.opacity(op) } else { el };
            el.shadow(over)
        });
    } else if let Some(op) = hover_opacity {
        node = node.hover(move |el| el.opacity(op));
    }
    node
}

fn floor_band(rect: Rect, side: Side, op: f32) -> AnyElement {
    let mut band = div().absolute().bg(argb(0x0190fe, 0.28)).opacity(op.max(0.001));
    band = match side {
        Side::Left => band.left(px(0.)).top(px(0.)).w(px(rect.w * 0.42)).h(px(rect.h)),
        Side::Right => band.left(px(rect.w * 0.58)).top(px(0.)).w(px(rect.w * 0.42)).h(px(rect.h)),
        Side::Top => band.left(px(0.)).top(px(0.)).w(px(rect.w)).h(px(rect.h * 0.45)),
        Side::Bottom => band.left(px(0.)).top(px(rect.h * 0.55)).w(px(rect.w)).h(px(rect.h * 0.45)),
    };
    band.into_any_element()
}

fn memory_card(state: &MemoryGraphState, sk: &Skin, card: &Card, cx: &mut Context<Gallery>) -> AnyElement {
    let Some(mem) = state.find(card.id) else { return div().into_any_element(); };
    let id = mem.id;
    let hot = state.mem_hot(id);
    let open = state.open == Some(Open::Mem(id));
    let old = state.outdated(id);
    let off = state.is_off(id);
    let linked = state.open.and_then(|open| match open {
        Open::Mem(current) => Some(current),
        _ => None,
    }).is_some_and(|current| state.links(current).iter().any(|(item, _)| *item == id));
    let (bg, shadow) = face(sk, hot, open, old, linked);
    let pop = rise_t(state, id, sk.clean);
    let mut box_ = placed_box(card.rect, pop);
    if off {
        box_.4 = (box_.4 * if open { 0.6 } else { 0.38 }).max(0.001);
    }
    let mut node = frame(format!("mg-mem-{id}"), box_, radius(sk.clean), bg, shadow, Some(hover_shadow(sk.clean)), (off && !open).then_some(0.6));
    if let Some((op, side)) = glow_for(state, id) {
        node = node.child(floor_band(card.rect, side, op));
    }
    let title = if old { sk.muted } else { sk.strong };
    node = node.on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        g.memory_graph.toggle_mem(id);
        cx.notify();
    })).child(
        div().relative().size_full().px(px(11.)).flex().flex_col().justify_center().gap(px(2.)).child(ellipsis(mem.text, name_size(sk.clean), 18., title, weight(sk.clean))).child(ellipsis(mem.source, sub_size(sk.clean), 16., sk.muted, FontWeight::NORMAL)).child(
            div().mt(px(3.)).h(px(18.)).flex().items_center().gap(px(6.)).child(div().opacity(if old { 0.45 } else { 1. }).child(icon(mem.kind, 16.))).child(ellipsis(mem.file, sub_size(sk.clean), 18., sk.text, FontWeight::NORMAL).flex_1()),
        ),
    );
    node.into_any_element()
}

fn tool_card(state: &MemoryGraphState, sk: &Skin, card: &Card, cx: &mut Context<Gallery>) -> AnyElement {
    let Some(tool) = state.find_tool(card.id) else { return div().into_any_element(); };
    let id = tool.id;
    let hot = state.tool_hot(id);
    let open = state.open == Some(Open::Tool(id));
    let off = state.is_off(id);
    let linked = open_via(state) == Some(id);
    let (bg, shadow) = face(sk, hot, open, false, linked);
    let pop = rise_t(state, id, sk.clean);
    let mut box_ = placed_box(card.rect, pop);
    if off {
        box_.4 = (box_.4 * if open { 0.6 } else { 0.38 }).max(0.001);
    }
    let when = if off { "Off".to_string() } else if hot { "In use".to_string() } else { tool.ago.unwrap_or("").to_string() };
    let what = format!("{} · {}", tool.access, tool.scope);
    let pulse = if hot { live_op(state.motion) } else { 1. };
    let mut node = frame(format!("mg-tool-{id}"), box_, radius(sk.clean), bg, shadow, Some(hover_shadow(sk.clean)), (off && !open).then_some(0.6));
    if let Some((op, side)) = glow_for(state, id) {
        node = node.child(floor_band(card.rect, side, op));
    }
    node = node.on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        g.memory_graph.toggle_tool(id);
        cx.notify();
    })).child(
        div().relative().size_full().px(px(11.)).flex().flex_col().justify_center().gap(px(2.)).child(
            div().h(px(18.)).flex().items_center().gap(px(6.)).child(icon(tool.mark, 14.)).child(ellipsis(tool.name, name_size(sk.clean), 18., sk.strong, weight(sk.clean)).flex_1()).child(div().h(px(18.)).flex().items_center().text_size(px(11.)).line_height(px(18.)).text_color(sk.muted).font_features(nums()).opacity(pulse).child(when)),
        ).child(ellipsis(&what, sub_size(sk.clean), 16., sk.text, FontWeight::NORMAL)).child(ellipsis(tool.note, sub_size(sk.clean), 16., sk.muted, FontWeight::NORMAL)),
    );
    node.into_any_element()
}

fn more_card(state: &MemoryGraphState, sk: &Skin, card: &Card, cx: &mut Context<Gallery>) -> AnyElement {
    let mem = card.mem;
    let open = state.open == Some(if mem { Open::MoreMem } else { Open::MoreTool });
    let (_, shadow) = face(sk, false, open, false, false);
    let n = card.more.len();
    let label = format!("+{n} more");
    let sub = if mem { if n == 1 { "memory" } else { "memories" } } else if n == 1 { "tool" } else { "tools" };
    let mut logos = Vec::new();
    for (index, id) in card.more.iter().take(3).enumerate() {
        let mark = if mem { state.find(id).map(|mem| mem.kind).unwrap_or(Mark::File) } else { state.find_tool(id).map(|tool| tool.mark).unwrap_or(Mark::File) };
        let r = if sk.clean { 7. } else { 999. };
        logos.push(div().ml(px(if index == 0 { 0. } else { -9. })).size(px(28.)).rounded(px(r)).flex().items_center().justify_center().bg(sk.card).shadow(card_shadow(sk.clean)).child(icon(mark, 14.)).into_any_element());
    }
    let id = card.id;
    let mut node = frame(format!("mg-{id}"), (card.rect.x, card.rect.y, card.rect.w, card.rect.h, 1.), radius(sk.clean), argb(0xffffff, 0.7), shadow, Some(hover_shadow(sk.clean)), None).on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        let next = if mem { Open::MoreMem } else { Open::MoreTool };
        let open = if g.memory_graph.open == Some(next) { None } else { Some(next) };
        g.memory_graph.pick(open);
        cx.notify();
    }));
    if let Some((op, side)) = glow_for(state, id) {
        node = node.child(floor_band(card.rect, side, op));
    }
    node.child(
        div().relative().size_full().px(px(11.)).flex().items_center().gap(px(10.)).child(div().flex().items_center().children(logos)).child(
            div().min_w_0().child(ellipsis(&label, name_size(sk.clean), 18., sk.strong, weight(sk.clean))).child(ellipsis(sub, sub_size(sk.clean), 16., sk.muted, FontWeight::NORMAL)),
        ),
    ).into_any_element()
}

fn agent_card(state: &MemoryGraphState, sk: &Skin, placed: &Ring, cx: &mut Context<Gallery>) -> AnyElement {
    let agent = placed.agent;
    let open = matches!(state.open, Some(Open::Add | Open::AddWide));
    let line = state.agent_line();
    let live = state.live();
    let busy = live;
    let mut tools = state.tools();
    let extra = if tools.len() > 6 {
        tools.sort_by_key(|tool| !state.tool_hot(tool.id));
        let extra = tools.len() - 5;
        tools.truncate(5);
        extra
    } else {
        0
    };
    let mut row = Vec::new();
    for tool in &tools {
        let on = state.tool_hot(tool.id);
        let off = state.is_off(tool.id);
        let mut chip = div().size(px(22.)).rounded(px(if sk.clean { 6. } else { 999. })).flex().items_center().justify_center().bg(if on { hue(0xe8f5ffff) } else { sk.card }).opacity(if off { 0.12 } else if on { 1. } else { 0.35 }).child(icon(tool.mark, 12.));
        if on {
            chip = chip.shadow(vec![inset(0.5, 0x0190fe80)]);
        } else {
            chip = chip.shadow(card_shadow(sk.clean));
        }
        row.push(chip.into_any_element());
    }
    if extra > 0 {
        row.push(div().size(px(22.)).rounded(px(if sk.clean { 6. } else { 999. })).flex().items_center().justify_center().bg(sk.card).shadow(card_shadow(sk.clean)).text_size(px(10.)).line_height(px(22.)).font_weight(FontWeight::MEDIUM).text_color(sk.muted).font_features(nums()).child(format!("+{extra}")).into_any_element());
    }
    let pulse = if live { live_op(state.motion) } else { 1. };
    div().id("mg-agent").absolute().left(px(agent.x)).top(px(agent.y)).w(px(agent.w)).h(px(agent.h)).rounded(px(radius(sk.clean))).overflow_hidden().bg(sk.card).shadow(agent_shadow(sk.clean, open)).cursor_pointer().pt(px(16.)).pb(px(16.)).pl(px(if sk.clean { 15. } else { 16. })).pr(px(if sk.clean { 16. } else { 18. })).flex().flex_col().justify_between().on_click(cx.listener(|g, _, _, cx| {
        cx.stop_propagation();
        let next = if g.memory_graph.open == Some(Open::Add) || g.memory_graph.open == Some(Open::AddWide) { None } else { Some(Open::Add) };
        g.memory_graph.pick(next);
        cx.notify();
    })).child(
        div().flex().items_center().gap(px(9.)).child(div().size(px(30.)).rounded(px(if sk.clean { 8. } else { 10. })).flex().items_center().justify_center().bg(sk.card).shadow(card_shadow(sk.clean)).child(pixel_mark(busy, state.motion))).child(
            div().min_w_0().child(ellipsis("Assistant", name_size(sk.clean), 18., sk.strong, weight(sk.clean))).child(ellipsis(&line, sub_size(sk.clean), 16., sk.muted, FontWeight::NORMAL).opacity(pulse)),
        ),
    ).child(div().flex().items_center().gap(px(5.)).pl(px(1.)).children(row)).into_any_element()
}

fn pixel_mark(busy: bool, motion: f32) -> AnyElement {
    let mut mark = div().size(px(16.)).relative();
    for index in 0..9 {
        let op = pixel_op(PIXELS[index], busy, PIXEL_DELAY[index], motion);
        if op <= 0.01 {
            continue;
        }
        let col = (index % 3) as f32;
        let row = (index / 3) as f32;
        mark = mark.child(div().absolute().left(px(2. + col * 4.5)).top(px(2. + row * 4.5)).size(px(3.)).rounded(px(0.8)).bg(hue(0x0060e2c7)).opacity(op));
    }
    mark.into_any_element()
}

fn pixel_op(on: bool, busy: bool, delay: f32, motion: f32) -> f32 {
    if !busy { return if on { 1. } else { 0. }; }
    if !on { return 0.16; }
    let t = (motion - delay).rem_euclid(1200.) / 1200.;
    let wave = (1. - (t * std::f32::consts::TAU).cos()) * 0.5;
    1. - 0.8 * wave
}

fn live_op(motion: f32) -> f32 {
    let t = (motion % 2_000.) / 2_000.;
    let wave = (1. - (t * std::f32::consts::TAU).cos()) * 0.5;
    0.72 + 0.28 * (1. - wave)
}


#[cfg(test)]
mod script {
    use super::{MemoryGraphState, Side, TITLE, TOOLS, MEMS};

    fn at(ms: f32) -> MemoryGraphState {
        let mut state = MemoryGraphState::new();
        for _ in 0..(ms / 50.).round() as i32 { state.tick(); }
        state
    }

    fn same(got: &[&str], want: &[&str]) -> bool { got == want }

    #[test]
    fn demo_clock_matches_the_web_script() {
        assert_eq!(MEMS[0].text, "Prefers short answers");
        assert_eq!(MEMS[0].source, "You asked for it twice");
        assert_eq!(MEMS[0].file, "Chat · Feedback");
        assert_eq!(MEMS[3].text, "Q4 design budget €48k");
        assert_eq!(MEMS[4].text, "Likes dark mockups");
        assert_eq!(MEMS[4].via, Some("figma"));
        assert_eq!(MEMS[5].text, "Redesign ships Dec 11");
        assert_eq!(MEMS[5].replaces, Some("p1"));
        assert_eq!(MEMS[5].source, "Lea moved it in today's standup");
        assert_eq!(TOOLS[0].ago, Some("42m ago"));
        assert_eq!(TOOLS[1].name, "Linear");
        assert_eq!(TOOLS[2].note, "Read the standup notes");
        assert_eq!(TITLE, "What Assistant knows and can reach");
        let s = at(0.);
        assert_eq!(s.memory_count(), 4);
        assert_eq!(s.agent_line(), "Personal assistant");
        assert!(s.using.is_empty());
        let s = at(900.);
        assert!(same(&s.using, &["linear"]) && same(&s.recall, &["f1"]));
        assert_eq!(s.agent_line(), "Using Linear");
        assert!(s.mem_hot("f1"));
        let s = at(3_000.);
        assert!(s.using.is_empty() && s.memory_count() == 4);
        assert_eq!(s.agent_line(), "Personal assistant");
        let s = at(3_600.);
        assert_eq!(s.agent_line(), "Using Figma");
        let s = at(4_700.);
        assert!(s.hidden("f4") && s.memory_count() == 5 && !s.outdated("p1"));
        assert_eq!(s.agent_line(), "Using Figma");
        let s = at(7_200.);
        assert_eq!(s.agent_line(), "Using Notion");
        let s = at(8_300.);
        assert!(s.hidden("p4") && s.outdated("p1") && s.memory_count() == 5);
        assert_eq!(s.agent_line(), "Using Notion");
        let s = at(11_400.);
        assert!(same(&s.using, &["github"]) && same(&s.recall, &["p4", "p5"]));
        assert_eq!(s.agent_line(), "Using GitHub");
        assert!(s.mem_hot("p4") && s.mem_hot("p5"));
        let s = at(14_200.);
        assert!(s.using.is_empty() && !s.hidden("p4") && s.memory_count() == 5);
        assert_eq!(s.agent_line(), "Personal assistant");
        let s = at(17_900.);
        assert!(s.fade() < 0.02 && s.memory_count() == 5);
        let s = at(17_950.);
        assert_eq!(s.memory_count(), 4);
        assert!(s.using.is_empty());
        assert_eq!(s.agent_line(), "Personal assistant");
    }

    #[test]
    fn ring_puts_vercel_above_and_memories_on_the_left() {
        let state = MemoryGraphState::new();
        let placed = state.layout();
        let vercel = placed.card("vercel").unwrap();
        assert!(vercel.rect.bottom() <= placed.agent.y);
        assert_eq!(placed.wire("vercel").unwrap().side, Side::Bottom);
        let f1 = placed.card("f1").unwrap();
        assert!(f1.rect.right() <= placed.agent.x - 16.);
        assert_eq!(placed.wire("f1").unwrap().side, Side::Right);
        let github = placed.card("github").unwrap();
        assert!(github.rect.x >= placed.agent.right() + 16.);
        assert_eq!(state.tool_ids().len(), 5);
        assert_eq!(placed.h.round(), 592.);
    }
}
}
