//! Live Session — the pricing launch, beside the team plan and shared context.
//!
//! The gallery calls `tick` every 50ms. Five messages are up at once; the rest
//! arrive every 1.5s, typing for 0.7s, and the run holds until 18s, then loops.
//! The plan follows the latest message. Context totals ease for 640ms. A click
//! sets `auto` false and freezes that clock. The spinner keeps turning.

macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::live_session_draw::*;

pub(crate) const YOU: i8 = -1;
pub(crate) const ALL: i8 = -2;
const SPAWN: u8 = 0;
const HANDOFF: u8 = 4;
const QUESTION: u8 = 5;
const STEP_S: f32 = 1.5;
const TYPE_S: f32 = 0.7;
const LOOP_S: f32 = 18.;
const ORIGIN_MS: f32 = 9. * 60_000.;
pub(crate) const BEAT_MS: f32 = 0.7 * 60_000.;
pub(crate) const LIMIT: f32 = 200_000.;
const NAMES: [&str; 4] = ["Orchestrator", "Researcher", "Writer", "Coder"];
pub(crate) const PARTS: [&str; 5] = ["System prompt", "Tools", "Files", "Conversation", "Memory"];
pub(crate) const MARKS: [[u8; 9]; 4] = [
    [1, 1, 1, 1, 0, 1, 1, 1, 1],
    [1, 1, 1, 0, 1, 0, 1, 0, 1],
    [1, 1, 1, 0, 0, 0, 1, 1, 1],
    [1, 0, 1, 1, 0, 1, 0, 1, 0],
];
pub(crate) const MARK_COLOR: [u32; 4] = [0x0060e2c7, 0xa651f0d9, 0x14b3f0cc, 0xf28a2ed1];
pub(crate) const DELAYS: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

#[derive(Clone, Copy)]
pub(crate) struct Note {
    pub(crate) from: i8,
    pub(crate) to: i8,
    pub(crate) kind: u8,
    pub(crate) text: &'static str,
    pub(crate) at: &'static str,
    pub(crate) reply: u8,
    pub(crate) atts: &'static [u8],
    pub(crate) facts: &'static [(&'static str, &'static str)],
    pub(crate) items: &'static [(&'static str, &'static str)],
}

#[derive(Clone, Copy)]
pub(crate) struct Att {
    pub(crate) label: &'static str,
    pub(crate) meta: &'static str,
    pub(crate) kind: u8,
    pub(crate) preview: &'static str,
}

#[derive(Clone, Copy)]
pub(crate) struct PlanStep {
    pub(crate) title: &'static str,
    pub(crate) agent: i8,
    pub(crate) from: u8,
    pub(crate) to: u8,
}

const NO_F: &[(&str, &str)] = &[];
const NO_A: &[u8] = &[];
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
const I4: &[(&str, &str)] = &[
    ("web_search", "6 searches – per-seat pricing 2026"),
    ("notion.com/pricing", "Plus $12 · Business $18 per seat"),
    ("figma.com/pricing", "Professional $15 per editor"),
    ("linear.app/pricing", "Basic $10 per user"),
];
const I9: &[(&str, &str)] = &[
    ("Pricing / Desktop", "Figma – 3 frames"),
    ("plans-copy.md", "Notion – Launch / Pricing copy"),
    ("feat/pricing-page", "GitHub – branch to build on"),
];
const I12: &[(&str, &str)] = &[
    ("price_team_12", "Stripe – $12 per seat, test mode"),
    ("price_team_15", "Stripe – $15 per seat, test mode"),
];

pub(crate) const ATTS: [Att; 6] = [
    Att { label: "web_search ×6", meta: "6 calls", kind: 3, preview: "\"linear pricing per seat 2026\"\n\"notion plus plan price per member\"\n\"figma professional seat price\"\n\"linear free plan limits\"\n\"notion free plan guest limit\"\n\"figma starter plan files limit\"" },
    Att { label: "pricing-table.csv", meta: "4 rows", kind: 2, preview: "Product,Free tier,Per seat,Annual\nLinear,250 issues,$10,$8\nNotion,10 guests,$12,$10\nFigma,3 files,$15,$12\nOurs,No seat limit,$12,$10" },
    Att { label: "plans-copy.md", meta: "1 KB", kind: 0, preview: "# Plans\n\nFree – Everything you need to start. No seat limit.\nPro – For people who ship every day. $12 per seat.\nTeam – Everything, together – for teams of 3 and more.\n\nFootnote: prices per seat and month, billed yearly." },
    Att { label: "src/billing/", meta: "6 items", kind: 1, preview: "plans/\ncheckout/\nprices.ts\nseats.ts\nstripe.ts\nREADME.md" },
    Att { label: "Pricing / Desktop", meta: "Figma", kind: 4, preview: "Pricing / Desktop – 1440 × 2200\nThree plan cards, the comparison table and the FAQ.\nLast edited by Writer at 14:05." },
    Att { label: "PR #482", meta: "+214 −38", kind: 4, preview: "Pricing page with per-seat plans\n\n– Plans, prices and copy from plans-copy.md\n– Seat picker in checkout, priced through Stripe\n– Free tier without a seat limit\nPreview deploy ready for review." },
];

pub(crate) const NOTES: [Note; 13] = [
    Note { from: YOU, to: 0, kind: 1, text: "Launch the new pricing page by Friday – per-seat plans, keep a free tier.", at: "14:02", reply: 0, atts: NO_A, facts: NO_F, items: NO_F },
    Note { from: 0, to: 1, kind: SPAWN, text: "Find out what Linear, Notion and Figma charge per seat, and what their free tiers allow.", at: "14:02", reply: 1, atts: NO_A, facts: NO_F, items: NO_F },
    Note { from: 0, to: 2, kind: SPAWN, text: "Draft the copy for Free, Pro and Team – short, one line per plan.", at: "14:02", reply: 1, atts: NO_A, facts: NO_F, items: NO_F },
    Note { from: 1, to: 0, kind: 2, text: "Linear $10, Notion $12, Figma $15 per seat. All three keep a free tier.", at: "14:04", reply: 2, atts: &[0, 1], facts: F4, items: I4 },
    Note { from: 2, to: 1, kind: 1, text: "Do any of them cap seats on the free tier? I'd like to say ours doesn't.", at: "14:04", reply: 3, atts: NO_A, facts: NO_F, items: NO_F },
    Note { from: 1, to: 2, kind: 3, text: "None cap seats – Notion limits guests to 10, Linear caps issues at 250.", at: "14:05", reply: 5, atts: NO_A, facts: NO_F, items: NO_F },
    Note { from: 2, to: 0, kind: 2, text: "Copy for the three plans is ready in Notion – Free says “no seat limit”.", at: "14:06", reply: 3, atts: &[2], facts: NO_F, items: NO_F },
    Note { from: 0, to: 3, kind: SPAWN, text: "Build /pricing from the copy and the competitor table.", at: "14:06", reply: 1, atts: NO_A, facts: NO_F, items: NO_F },
    Note { from: 0, to: 3, kind: HANDOFF, text: "Here's everything you need – copy, prices and the Figma frames.", at: "14:06", reply: 8, atts: &[3, 2, 1, 4], facts: F9, items: I9 },
    Note { from: 3, to: 2, kind: 1, text: "The Team line is two lines too long for its card – can you cut it?", at: "14:09", reply: 9, atts: NO_A, facts: NO_F, items: NO_F },
    Note { from: 2, to: 3, kind: 3, text: "“Everything, together – for teams of 3 and more.”", at: "14:09", reply: 10, atts: NO_A, facts: NO_F, items: NO_F },
    Note { from: 3, to: YOU, kind: QUESTION, text: "The brief says Team is $12, the table suggests $15. Which one do I ship? Both prices are ready in Stripe.", at: "14:11", reply: 1, atts: NO_A, facts: F12, items: I12 },
    Note { from: 0, to: ALL, kind: 2, text: "The pricing page is up for review on the preview deploy.", at: "14:12", reply: 0, atts: &[5], facts: NO_F, items: NO_F },
];

pub(crate) const STEPS: [PlanStep; 5] = [
    PlanStep { title: "Compare per-seat prices", agent: 1, from: 1, to: 3 },
    PlanStep { title: "Draft the copy for the three plans", agent: 2, from: 2, to: 6 },
    PlanStep { title: "Build /pricing with the seat picker", agent: 3, from: 7, to: 12 },
    PlanStep { title: "Pick the Team price", agent: YOU, from: 11, to: 12 },
    PlanStep { title: "Review the preview deploy", agent: 0, from: 12, to: 99 },
];

#[derive(Clone, Copy)]
pub(crate) struct Skin {
    pub(crate) clean: bool,
    pub(crate) tray: u32,
    pub(crate) card: u32,
    pub(crate) bubble: u32,
    pub(crate) bubble_hot: u32,
    pub(crate) ink: u32,
    pub(crate) strong: u32,
    pub(crate) text: u32,
    pub(crate) muted: u32,
    pub(crate) faint: u32,
    pub(crate) fill: u32,
    pub(crate) well: u32,
    pub(crate) you: u32,
    pub(crate) you_line: u32,
    pub(crate) line: u32,
    pub(crate) accent: u32,
    pub(crate) solid: u32,
    pub(crate) on_solid: u32,
    pub(crate) wait_bg: u32,
    pub(crate) wait_fg: u32,
    pub(crate) scrim: u32,
    pub(crate) font: f32,
    pub(crate) plan_text: u32,
    pub(crate) plan_muted: u32,
    pub(crate) rail: u32,
    pub(crate) chip: u32,
    pub(crate) cw_text: u32,
    pub(crate) cw_ink: u32,
    pub(crate) cw_muted: u32,
    pub(crate) free: u32,
    pub(crate) hot: u32,
    pub(crate) parts: [u32; 5],
}

pub(crate) struct LiveSessionState {
    pub(crate) auto: bool,
    pub(crate) clock: f32,
    pub(crate) age: f32,
    pub(crate) spin: f32,
    pub(crate) loop_n: u32,
    pub(crate) filter: Option<i8>,
    pub(crate) selected: Option<u8>,
    pub(crate) preview: Option<u8>,
    pub(crate) hover: Option<u8>,
    pub(crate) reply: Option<u8>,
    pub(crate) shown: [f32; 5],
    pub(crate) from: [f32; 5],
    pub(crate) goal: [u32; 5],
    pub(crate) lerp: f32,
    pub(crate) scroll: ScrollHandle,
    pub(crate) last_n: usize,
}

impl LiveSessionState {
    pub(super) fn new() -> Self {
        let goal = part_targets(0.);
        let shown = goal.map(|n| n as f32);
        Self {
            auto: true,
            clock: 0.,
            age: ORIGIN_MS,
            spin: 0.,
            loop_n: 0,
            filter: None,
            selected: None,
            preview: None,
            hover: None,
            reply: None,
            shown,
            from: shown,
            goal,
            lerp: 640.,
            scroll: ScrollHandle::new(),
            last_n: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.spin += 50.;
        if self.auto {
            self.clock += 0.05;
            self.age += 50.;
            if self.clock >= LOOP_S {
                self.clock = 0.;
                self.loop_n = self.loop_n.wrapping_add(1);
                self.filter = None;
                self.selected = None;
                self.preview = None;
                self.hover = None;
                self.reply = None;
            }
        }
        let goal = part_targets(self.clock);
        if goal != self.goal {
            self.from = self.shown;
            self.goal = goal;
            self.lerp = 0.;
        }
        self.lerp = (self.lerp + 50.).min(640.);
        let eased = ease_out4(self.lerp / 640.);
        for i in 0..5 {
            self.shown[i] = self.from[i] + (self.goal[i] as f32 - self.from[i]) * eased;
        }
        let n = shown_n(self.clock);
        if n != self.last_n {
            self.scroll.scroll_to_bottom();
            self.last_n = n;
        }
    }
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn ease_out4(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(4)
}

fn gate(clock: f32) -> usize {
    4 + (clock / STEP_S).floor() as usize
}

fn shown_n(clock: f32) -> usize {
    (gate(clock) + 1).min(NOTES.len())
}

pub(crate) fn cursor(clock: f32) -> usize {
    gate(clock).min(NOTES.len() - 1)
}

fn typing_at(clock: f32) -> Option<usize> {
    let g = gate(clock);
    if g < NOTES.len() && clock % STEP_S < TYPE_S {
        Some(g)
    } else {
        None
    }
}

fn part_targets(clock: f32) -> [u32; 5] {
    let n = shown_n(clock);
    let files: u32 = NOTES.iter().take(n).map(|note| note.atts.len() as u32).sum();
    [4_200, 12_800, files * 6_400, 3_600 * n as u32, 3_900]
}

pub(crate) fn who(id: i8) -> &'static str {
    if id == YOU {
        "You"
    } else if id == ALL {
        "everyone"
    } else {
        NAMES.get(id as usize).copied().unwrap_or("Agent")
    }
}

pub(crate) fn fmt_clock(ms: f32) -> String {
    let t = (ms.max(0.) / 1_000.).floor() as u32;
    if t < 60 {
        return format!("{t}s");
    }
    let m = t / 60;
    let s = t % 60;
    if m < 60 {
        format!("{m}m {s:02}s")
    } else {
        format!("{}h {:02}m", m / 60, m % 60)
    }
}

pub(crate) fn fmt_step(ms: f32) -> String {
    if ms < 60_000. {
        format!("{:.1}s", ms.max(0.) / 1_000.)
    } else {
        fmt_clock(ms)
    }
}

pub(crate) fn fmt_tok(n: f32) -> String {
    if n >= 1_000. {
        format!("{:.1}K", n / 1_000.).replace(".0K", "K")
    } else {
        format!("{}", n.round() as u32)
    }
}

pub(crate) fn phase_of(step: &PlanStep, j: usize) -> u8 {
    if j >= step.to as usize {
        2
    } else if j >= step.from as usize {
        1
    } else {
        0
    }
}

fn kept(note: &Note, index: usize, selected: Option<u8>, filter: Option<i8>) -> bool {
    if let Some(sel) = selected {
        return index == sel as usize;
    }
    let Some(agent) = filter else {
        return true;
    };
    note.from == agent || note.to == agent || (note.to == ALL && note.from != agent)
}

pub(crate) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(crate) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(12.), hue(0x0000002e))
                .blur_radius(px(28.))
                .spread_radius(px(-10.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xe8e8e8ff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(12.), hue(0x0000002e))
                .blur_radius(px(28.))
                .spread_radius(px(-10.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    }
}

pub(crate) fn hover_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x0000001a)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(2.), hue(0x0000001f)).blur_radius(px(6.)).spread_radius(px(-2.)),
    ]
}

fn skin(look: Look) -> Skin {
    if look == Look::Clean {
        Skin {
            clean: true,
            tray: 0xffffffff,
            card: 0xffffffff,
            bubble: 0xffffffff,
            bubble_hot: 0xffffffff,
            ink: 0x000000e0,
            strong: 0x000000ff,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            fill: 0x0000000d,
            well: 0x00000009,
            you: 0x00000006,
            you_line: 0x0000000d,
            line: 0x00000014,
            accent: 0x0060e2c3,
            solid: 0x000000e0,
            on_solid: 0xfcfcfcff,
            wait_bg: 0xff9c0029,
            wait_fg: 0xb25e00ff,
            scrim: 0xfafafab8,
            font: 13.,
            plan_text: 0x0000009c,
            plan_muted: 0x00000073,
            rail: 0x00000026,
            chip: 0x00000000,
            cw_text: 0x0000009c,
            cw_ink: 0x000000e0,
            cw_muted: 0x00000073,
            free: 0x0000000f,
            hot: 0x00000008,
            parts: [0x0060e2c3, 0x0060e280, 0x0060e242, 0xa651f0cc, 0xee3e9e9e],
        }
    } else {
        Skin {
            clean: false,
            tray: 0xf0f0f0ff,
            card: 0xffffffff,
            bubble: 0xf5f5f5ff,
            bubble_hot: 0xefefefff,
            ink: 0x171717ff,
            strong: 0x171717ff,
            text: 0x5f5f5fff,
            muted: 0x8a8a8aff,
            faint: 0xb8b8b8ff,
            fill: 0xebebebff,
            well: 0x0000000b,
            you: 0xffffffff,
            you_line: 0xe6e6e6ff,
            line: 0xecececff,
            accent: 0x4fb0feff,
            solid: 0x171717ff,
            on_solid: 0xffffffff,
            wait_bg: 0xfff1e0ff,
            wait_fg: 0xb25e00ff,
            scrim: 0xf0f0f0b8,
            font: 13.5,
            plan_text: 0x6b6b6bff,
            plan_muted: 0x8a8a8aff,
            rail: 0xd4d4d8ff,
            chip: 0xf5f5f5ff,
            cw_text: 0x404040ff,
            cw_ink: 0x171717ff,
            cw_muted: 0x8f8f8fff,
            free: 0xededf0ff,
            hot: 0xf4f4f5ff,
            parts: [0x26262bff, 0x8d8d95ff, 0xc4c4caff, 0x4fb0feff, 0xee3e9e9e],
        }
    }
}

pub(crate) fn shell(sk: &Skin, child: AnyElement) -> AnyElement {
    let card = div()
        .w_full()
        .rounded(px(if sk.clean { 10. } else { 16. }))
        .bg(hue(sk.card))
        .shadow(card_shadow(sk.clean))
        .overflow_hidden()
        .child(child);
    if sk.clean {
        card.into_any_element()
    } else {
        div()
            .w_full()
            .p(px(4.))
            .rounded(px(20.))
            .bg(hue(sk.tray))
            .child(card)
            .into_any_element()
    }
}

pub(super) fn live_session_view(
    state: &LiveSessionState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    div()
        .w(px(1016.))
        .flex()
        .items_start()
        .gap(px(16.))
        .font_family("Inter")
        .child(stream(state, &sk, cx))
        .child(
            div()
                .w(px(360.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(plan(state, &sk))
                .child(context(state, &sk, cx)),
        )
        .into_any_element()
}

fn stream(state: &LiveSessionState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut root = div()
        .id("live-session")
        .relative()
        .w(px(640.))
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(hue(sk.ink));
    if !sk.clean {
        root = root.p(px(4.)).rounded(px(20.)).bg(hue(sk.tray));
    }
    let mut panel = div().relative();
    if !sk.clean {
        panel = panel
            .rounded(px(16.))
            .bg(hue(sk.card))
            .shadow(card_shadow(false));
    }
    root.child(tabs(state, sk, cx))
        .child(panel.child(log(state, sk, cx)))
        .child(composer(state, sk, cx))
        .children(preview(state, sk, cx))
        .into_any_element()
}

fn tabs(state: &LiveSessionState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let n = shown_n(state.clock);
    let busy = typing_at(state.clock).map(|i| NOTES[i].from);
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .pb(px(10.))
        .when(!sk.clean, |row| row.pt(px(2.)).pr(px(12.)).pl(px(2.)))
        .min_w(px(0.));
    let mut bar = div()
        .flex()
        .flex_1()
        .gap(px(2.))
        .min_w(px(0.))
        .overflow_hidden();
    bar = if sk.clean { bar.ml(px(-8.)) } else { bar.p(px(2.)) };
    bar = bar.child(tab(None, state.filter.is_none(), false, "Everyone", sk, cx));
    let mut seen = Vec::new();
    for note in NOTES.iter().take(n) {
        if note.kind != SPAWN && !seen.contains(&note.from) {
            seen.push(note.from);
            bar = bar.child(tab(
                Some(note.from),
                state.filter == Some(note.from),
                busy == Some(note.from),
                who(note.from),
                sk,
                cx,
            ));
        }
    }
    row = row.child(bar);
    if gate(state.clock) < NOTES.len() {
        row = row.child(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(hue(sk.muted))
                .child(live_dot("ls-live", sk.accent, 1400))
                .child("Live"),
        );
    }
    row.into_any_element()
}

fn tab(
    agent: Option<i8>,
    on: bool,
    busy: bool,
    label: &'static str,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let key = agent.map(|id| id + 2).unwrap_or(0);
    let mut el = div()
        .id(format!("ls-tab-{key}"))
        .h(px(28.))
        .px(px(8.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(7.))
        .rounded(px(7.))
        .text_size(px(12.5))
        .line_height(px(28.))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.live_session.auto = false;
            g.live_session.filter = agent;
            g.live_session.selected = None;
            cx.stop_propagation();
            cx.notify();
        }));
    if on {
        el = el.text_color(hue(sk.ink)).bg(hue(if sk.clean {
            sk.fill
        } else {
            sk.card
        }));
        if !sk.clean {
            el = el.shadow(card_shadow(false));
        }
    } else {
        el = el.text_color(hue(sk.muted));
    }
    if let Some(agent) = agent {
        el = el.child(mark(&format!("tab-{key}"), agent, busy, 1., sk.ink));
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

pub(crate) fn live_dot(key: &'static str, color: u32, ms: u64) -> AnyElement {
    div()
        .size(px(6.))
        .rounded_full()
        .bg(hue(color))
        .flex_shrink_0()
        .with_animation(
            key,
            Animation::new(Duration::from_millis(ms)).repeat(),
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

fn log(state: &LiveSessionState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let n = shown_n(state.clock);
    let typing = typing_at(state.clock);
    let mut rows = Vec::new();
    for index in 0..n {
        rows.push(entry(state, index, typing, sk, cx));
    }
    div()
        .id("ls-log")
        .h(px(468.))
        .overflow_y_scroll()
        .track_scroll(&state.scroll)
        .pt(px(26.))
        .pb(px(20.))
        .px(px(if sk.clean { 8. } else { 12. }))
        .children(rows)
        .into_any_element()
}

fn entry(
    state: &LiveSessionState,
    index: usize,
    typing: Option<usize>,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let note = &NOTES[index];
    let picking = state.selected.is_some() || state.filter.is_some();
    let dim = if picking && !kept(note, index, state.selected, state.filter) {
        0.3
    } else {
        1.
    };
    let appear = if index < 5 {
        0.
    } else {
        (index as f32 - 4.) * STEP_S
    };
    let fresh = index >= 5 && state.clock >= appear && state.clock - appear < 0.42;
    let body = if note.kind == SPAWN {
        system_line(index, sk, cx)
    } else {
        message(state, index, typing, sk, cx)
    };
    arrive(body, fresh, dim, format!("ls-in-{index}-{}", state.loop_n))
}

fn arrive(el: Stateful<Div>, fresh: bool, dim: f32, key: String) -> AnyElement {
    if fresh {
        el.opacity(0.)
            .with_animation(
                key,
                Animation::new(Duration::from_millis(420)),
                move |el, t| el.opacity(dim * t),
            )
            .into_any_element()
    } else {
        el.opacity(dim).into_any_element()
    }
}

fn system_line(index: usize, sk: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let note = &NOTES[index];
    let target = who(note.to);
    div()
        .id(format!("ls-sys-{index}"))
        .h(px(30.))
        .mx(px(-8.))
        .pl(px(34.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            pick(g, index);
            cx.stop_propagation();
            cx.notify();
        }))
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(hue(sk.faint))
                .child(format!("{} started ", who(note.from))),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(hue(sk.muted))
                .child(target),
        )
}

fn message(
    state: &LiveSessionState,
    index: usize,
    typing: Option<usize>,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let note = &NOTES[index];
    let you = note.from == YOU;
    let is_typing = typing == Some(index);
    let prev_i = index.checked_sub(1);
    let same = prev_i.is_some_and(|p| {
        let prev = &NOTES[p];
        prev.kind != SPAWN
            && note.kind != SPAWN
            && prev.from == note.from
            && prev.to == note.to
            && typing != Some(p)
    });
    let show_quote = note.reply > 0 && index != note.reply as usize;
    let selected = state.selected == Some(index as u8);
    let mut bubble = div()
        .max_w(px(560.))
        .pt(px(10.))
        .px(px(12.))
        .pb(px(11.))
        .rounded(px(12.))
        .flex()
        .flex_col()
        .gap(px(7.));
    if you {
        bubble = bubble.bg(hue(if selected && !sk.clean { 0xfbfbfbff } else { sk.you })).shadow(vec![
            BoxShadow::new(px(0.), px(0.), hue(sk.you_line)).spread_radius(px(1.)).inset(),
        ]);
    } else if sk.clean {
        bubble = bubble.bg(hue(sk.card)).shadow(if selected { hover_shadow() } else { card_shadow(true) });
    } else {
        bubble = bubble.bg(hue(if selected { sk.bubble_hot } else { sk.bubble }));
    }
    if !same && !is_typing {
        bubble = bubble.child(head(index, sk, cx));
    }
    if show_quote && !is_typing {
        bubble = bubble.child(quote(note.reply as usize - 1, note.to == NOTES[note.reply as usize - 1].from, you, sk));
    } else if !same && !is_typing {
        bubble = bubble.child(to_line(note, sk));
    }
    if is_typing {
        bubble = bubble.child(writing(&format!("m-{index}"), sk.muted, sk.font));
    } else {
        let mut text = div()
            .text_size(px(sk.font))
            .line_height(px(20.))
            .text_color(hue(if selected { sk.ink } else { sk.text }))
            .whitespace_normal()
            .child(note.text);
        if !selected {
            text = text.max_h(px(60.)).overflow_hidden();
        }
        bubble = bubble.child(text);
        if !note.atts.is_empty() {
            bubble = bubble.child(chips(index, note, sk, cx));
        }
    }
    let mut col = div().min_w(px(0.)).flex().flex_col().gap(px(2.));
    if you {
        col = col.items_end();
    }
    col = col.child(bubble);
    if selected && (!note.facts.is_empty() || !note.items.is_empty()) {
        col = col.child(details(note, sk));
    }
    let mut row = div()
        .id(format!("ls-msg-{index}"))
        .py(px(4.))
        .rounded(px(14.))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            pick(g, index);
            cx.stop_propagation();
            cx.notify();
        }));
    if same {
        row = row.mt(px(-2.));
    }
    if you {
        row.flex().justify_end().child(col)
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
                &format!("side-{index}-{}", state.loop_n),
                note.from,
                is_typing,
                1.,
                sk.ink,
            ))
        };
        row.flex().items_start().gap(px(10.)).child(side).child(col)
    }
}

fn pick(g: &mut Gallery, index: usize) {
    let cur = g.live_session.selected;
    g.live_session.auto = false;
    g.live_session.filter = None;
    g.live_session.selected = if cur == Some(index as u8) {
        None
    } else {
        Some(index as u8)
    };
}

fn head(index: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let note = &NOTES[index];
    let mut line = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w(px(0.))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(sk.ink))
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(who(note.from)),
        );
    if note.kind == HANDOFF {
        line = line.child(tag("Handoff", sk.fill, sk.text, 5.));
    }
    if note.kind == QUESTION && note.to == YOU {
        line = line.child(tag("Needs you", sk.wait_bg, sk.wait_fg, 5.));
        line = line.child(
            div()
                .id(format!("ls-reply-{index}"))
                .h(px(18.))
                .px(px(6.))
                .flex()
                .items_center()
                .text_size(px(11.))
                .line_height(px(18.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(sk.text))
                .rounded(px(5.))
                .cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.live_session.auto = false;
                    g.live_session.reply = Some(index as u8);
                    g.live_session.selected = Some(index as u8);
                    cx.stop_propagation();
                    cx.notify();
                }))
                .child("Reply"),
        );
    }
    line.child(
        div()
            .ml_auto()
            .pl(px(12.))
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(hue(sk.faint))
            .whitespace_nowrap()
            .child(note.at),
    )
    .into_any_element()
}

fn tag(label: &'static str, bg: u32, fg: u32, radius: f32) -> AnyElement {
    div()
        .h(px(18.))
        .px(px(6.))
        .flex()
        .items_center()
        .rounded(px(radius))
        .bg(hue(bg))
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(fg))
        .child(label)
        .into_any_element()
}

fn quote(index: usize, show_to: bool, you: bool, sk: &Skin) -> AnyElement {
    let note = &NOTES[index];
    let mut name = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(11.5))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.text));
    if show_to {
        name = name.child(
            div()
                .mr(px(-1.))
                .font_weight(FontWeight::NORMAL)
                .text_color(hue(sk.muted))
                .child("to"),
        );
    }
    name = name
        .child(mark(&format!("q-{index}"), note.from, false, 0.8, sk.ink))
        .child(who(note.from));
    div()
        .w_full()
        .pt(px(5.))
        .pr(px(10.))
        .pb(px(6.))
        .pl(px(8.))
        .rounded(px(8.))
        .bg(hue(if sk.clean && you { sk.card } else { sk.well }))
        .flex()
        .flex_col()
        .gap(px(1.))
        .child(name)
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(hue(sk.muted))
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(note.text),
        )
        .into_any_element()
}
}
