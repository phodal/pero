//! Deep Research Progress — sources on the left, the report on the right,
//! a wire from the page being read to the section it feeds.
//!
//! Matches the affectUI Clean and Default previews. Gallery calls `tick`
//! every 50ms. The script opens mid-run (four sources already read) and loops
//! after the report is ready. A click sets `auto` false.
use super::deep_research_progress_mark::{
    dash, ease_num, ease_rsh, hue, icon, icon_fill, logo_fill, logo_mark, nums, pixel, ring, shade,
    spin, tile, wire_layer, Icon, Logo, WireSpec,
};
use super::gallery::Gallery;
use crate::look::Look;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;
const GAP: f32 = 36.;
const HEAD: f32 = 24.;
const ROW: f32 = 36.;
const SEC_H: f32 = 61.;
const SEC_GAP: f32 = 6.;
const COL: f32 = HEAD + 4. + 5. * SEC_H + 4. * SEC_GAP;
const LIST_H: f32 = COL - HEAD - 4.;
const CARD_W: f32 = 720.;
const TITLES: [&str; 5] = [
    "Pricing models in use",
    "What the big platforms charge",
    "Paying per outcome",
    "Model costs and margins",
    "What to recommend",
];
struct Source {
    id: &'static str,
    title: &'static str,
    domain: &'static str,
    logo: Logo,
    full: bool,
    feeds: &'static [usize],
    quote: Option<&'static str>,
    mark: Option<&'static str>,
}
const CATALOG: [Source; 15] = [
    Source { id: "stripe", title: "Billing for AI products", domain: "stripe.com", logo: Logo::Stripe, full: true, feeds: &[0, 3], quote: Some("Most AI companies we work with now combine a platform fee with usage – credits that roll over keep customers from rationing the product."), mark: Some("a platform fee with usage") },
    Source { id: "github", title: "Premium requests in Copilot", domain: "github.blog", logo: Logo::GitHub, full: false, feeds: &[0, 1], quote: Some("Every plan includes a monthly allowance of premium requests; agent mode and the strongest models draw from it."), mark: Some("monthly allowance of premium requests") },
    Source { id: "figma", title: "AI credits on every plan", domain: "figma.com", logo: Logo::Figma, full: false, feeds: &[0], quote: Some("Seats come with AI credits each month, and teams can buy more when they run out."), mark: Some("AI credits each month") },
    Source { id: "vercel", title: "v0 moves to credits", domain: "vercel.com", logo: Logo::Vercel, full: false, feeds: &[0], quote: Some("Instead of message limits, v0 now charges by the tokens each generation uses, from a monthly credit balance."), mark: Some("charges by the tokens") },
    Source { id: "salesforce", title: "Agentforce pricing", domain: "salesforce.com", logo: Logo::Salesforce, full: false, feeds: &[1, 2], quote: Some("Customers pay per conversation the agent handles, or buy flex credits that cover every action it takes."), mark: Some("per conversation") },
    Source { id: "hubspot", title: "Breeze agents and credits", domain: "hubspot.com", logo: Logo::Hubspot, full: false, feeds: &[1], quote: Some("Breeze agents are included in paid hubs and draw from shared HubSpot credits."), mark: Some("shared HubSpot credits") },
    Source { id: "notion", title: "Notion AI in Business", domain: "notion.com", logo: Logo::Notion, full: false, feeds: &[1], quote: Some("AI agents are now part of the Business plan – no separate add-on."), mark: Some("part of the Business plan") },
    Source { id: "linear", title: "Agents in Linear", domain: "linear.app", logo: Logo::Linear, full: false, feeds: &[1], quote: Some("Agents are workspace members and don't take a paid seat."), mark: Some("don't take a paid seat") },
    Source { id: "medium", title: "10 pricing hacks for AI", domain: "medium.com", logo: Logo::Medium, full: true, feeds: &[0], quote: None, mark: None },
    Source { id: "intercom", title: "Fin's price per resolution", domain: "intercom.com", logo: Logo::Intercom, full: true, feeds: &[2], quote: Some("You pay only when Fin resolves a conversation – if the customer asks for a person, it's free."), mark: Some("only when Fin resolves") },
    Source { id: "report", title: "Agentic pricing report 2026", domain: "gartner.com · PDF", logo: Logo::Pdf, full: true, feeds: &[2, 4], quote: Some("By 2027, a third of agentic products will price at least part of their offer on outcomes rather than access."), mark: Some("on outcomes rather than access") },
    Source { id: "openai", title: "API pricing", domain: "openai.com", logo: Logo::OpenAi, full: false, feeds: &[3], quote: Some("Cached input is billed at a tenth of the regular input price."), mark: Some("a tenth") },
    Source { id: "claude", title: "Claude pricing", domain: "claude.com", logo: Logo::Claude, full: false, feeds: &[3], quote: Some("Batch requests cost half, and prompt caching cuts repeated context sharply."), mark: Some("Batch requests cost half") },
    Source { id: "gemini", title: "Gemini API pricing", domain: "ai.google.dev", logo: Logo::Gemini, full: false, feeds: &[3], quote: Some("Flash models are priced for high-volume agents that make many small calls."), mark: Some("high-volume agents") },
    Source { id: "yc", title: "Pricing AI agents like labor", domain: "ycombinator.com", logo: Logo::Yc, full: true, feeds: &[4], quote: Some("The winners price close to the work done, but keep a predictable base so buyers can budget."), mark: Some("a predictable base") },
];
#[derive(Clone, Copy)]
enum Step {
    Add(&'static [usize]),
    Read(usize, u32),
    Done(usize, &'static str),
    Skip(usize),
    End,
}
const SCRIPT: [Step; 23] = [
    Step::Add(&[0, 1, 2, 3, 4, 5]),
    Step::Read(0, 180),
    Step::Read(1, 150),
    Step::Read(2, 120),
    Step::Read(3, 130),
    Step::Done(0, "Seats give way to included credits plus usage"),
    Step::Add(&[6, 7, 8, 9, 10, 11, 12, 13, 14]),
    Step::Read(4, 170),
    Step::Read(5, 140),
    Step::Read(6, 110),
    Step::Read(7, 100),
    Step::Done(1, "Agents bundled into business plans, credits on top"),
    Step::Skip(8),
    Step::Read(9, 160),
    Step::Read(10, 190),
    Step::Done(2, "Per resolved task, still rare but growing"),
    Step::Read(11, 120),
    Step::Read(12, 130),
    Step::Read(13, 110),
    Step::Done(3, "Caching and batching keep model costs in check"),
    Step::Read(14, 240),
    Step::Done(4, "A base fee, credits included, outcomes on top"),
    Step::End,
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum SrcStatus {
    Queued,
    Reading,
    Read,
    Skipped,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum SecStatus {
    Queued,
    Writing,
    Done,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    Running,
    Done,
    Stopped,
}
struct LiveSrc {
    cat: usize,
    status: SrcStatus,
}
struct LiveSec {
    status: SecStatus,
    summary: Option<&'static str>,
    words: u32,
    cites: Vec<usize>,
    deeper: bool,
}
#[derive(Clone, Copy)]
struct Roll {
    from: f32,
    to: f32,
    at: u32,
}
struct Frame {
    body_w: f32,
    body_h: f32,
    pad_x: f32,
    pad_top: f32,
    left: f32,
    right: f32,
}
struct Skin {
    clean: bool,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    fill: Hsla,
    hover: Hsla,
    edge: Hsla,
    tag: Hsla,
    blue: Hsla,
    blue_fg: Hsla,
    blue_bg: Hsla,
    wire: Hsla,
    ok: Hsla,
    ok_bg: Hsla,
    mark_bg: Hsla,
    tray: Hsla,
}
pub(super) struct DeepResearchProgressState {
    pub(super) auto: bool,
    motion: u32,
    phase: u32,
    step: usize,
    epoch: u32,
    elapsed: u32,
    elapsed_ms: u32,
    run: Run,
    sources: Vec<LiveSrc>,
    sections: [LiveSec; 5],
    open: Option<usize>,
    hover: Option<usize>,
    hot_sec: Option<usize>,
    hot_deeper: Option<usize>,
    user_scrolled: bool,
    chase: Option<usize>,
    scroll: ScrollHandle,
    src_roll: Roll,
    cite_roll: Roll,
    word_roll: Roll,
    ring_roll: Roll,
}
impl DeepResearchProgressState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            motion: 0,
            phase: 0,
            step: 5,
            epoch: 0,
            elapsed: 74,
            elapsed_ms: 0,
            run: Run::Running,
            sources: Vec::new(),
            sections: blank_sections(),
            open: None,
            hover: None,
            hot_sec: None,
            hot_deeper: None,
            user_scrolled: false,
            chase: None,
            scroll: ScrollHandle::new(),
            src_roll: Roll {
                from: 0.,
                to: 0.,
                at: 0,
            },
            cite_roll: Roll {
                from: 0.,
                to: 0.,
                at: 0,
            },
            word_roll: Roll {
                from: 0.,
                to: 0.,
                at: 0,
            },
            ring_roll: Roll {
                from: 0.,
                to: 0.,
                at: 0,
            },
        };
        state.boot();
        let (sources, cites, words, ring) = state.totals();
        snap(&mut state.src_roll, sources);
        snap(&mut state.cite_roll, cites);
        snap(&mut state.word_roll, words);
        snap(&mut state.ring_roll, ring);
        state
    }
    pub(super) fn tick(&mut self) {
        self.motion = self.motion.wrapping_add(50);
        if self.auto && self.run == Run::Running {
            self.elapsed_ms += 50;
            if self.elapsed_ms >= 1000 {
                self.elapsed_ms -= 1000;
                self.elapsed += 1;
            }
        }
        if self.auto {
            self.phase = self.phase.wrapping_add(50);
            self.advance();
            if self.run == Run::Running {
                self.chase_scroll();
            }
        }
        self.sync_rolls();
    }
    fn advance(&mut self) {
        if self.run != Run::Running {
            let hold = if self.run == Run::Done { 5200 } else { 2600 };
            if self.phase >= hold {
                self.restart();
            }
            return;
        }
        let Some(step) = SCRIPT.get(self.step).copied() else {
            return;
        };
        match step {
            Step::Read(cat, words) => {
                if self.reading_cat() != Some(cat) {
                    if self.phase >= 380 {
                        self.begin_read(cat);
                        self.phase = 0;
                    }
                } else if self.phase >= 1700 {
                    self.finish_read(cat, words);
                    self.step += 1;
                    self.phase = 0;
                }
            }
            other => {
                if self.phase >= 650 {
                    self.apply(other);
                    self.step += 1;
                    self.phase = 0;
                }
            }
        }
    }
    fn boot(&mut self) {
        self.sources.clear();
        self.sections = blank_sections();
        self.run = Run::Running;
        for step in SCRIPT.iter().take(5).copied() {
            match step {
                Step::Read(cat, words) => self.finish_read(cat, words),
                other => self.apply(other),
            }
        }
        self.step = 5;
        self.phase = 0;
        self.elapsed = 74;
        self.elapsed_ms = 0;
    }
    fn restart(&mut self) {
        let motion = self.motion;
        let cur_s = shown(motion, self.src_roll, 520., ease_num);
        let cur_c = shown(motion, self.cite_roll, 520., ease_num);
        let cur_w = shown(motion, self.word_roll, 520., ease_num);
        let cur_r = shown(motion, self.ring_roll, 600., ease_rsh);
        self.epoch = self.epoch.wrapping_add(1);
        self.open = None;
        self.hover = None;
        self.hot_sec = None;
        self.hot_deeper = None;
        self.user_scrolled = false;
        self.chase = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.boot();
        let (sources, cites, words, ring) = self.totals();
        aim(&mut self.src_roll, sources, motion, cur_s);
        aim(&mut self.cite_roll, cites, motion, cur_c);
        aim(&mut self.word_roll, words, motion, cur_w);
        aim(&mut self.ring_roll, ring, motion, cur_r);
    }
    fn apply(&mut self, step: Step) {
        match step {
            Step::Add(ids) => {
                for cat in ids {
                    self.sources.push(LiveSrc {
                        cat: *cat,
                        status: SrcStatus::Queued,
                    });
                }
            }
            Step::Skip(cat) => {
                if let Some(src) = self.sources.iter_mut().find(|src| src.cat == cat) {
                    src.status = SrcStatus::Skipped;
                }
            }
            Step::Done(sec, summary) => {
                self.sections[sec].status = SecStatus::Done;
                self.sections[sec].summary = Some(summary);
            }
            Step::End => self.run = Run::Done,
            Step::Read(_, _) => {}
        }
    }
    fn begin_read(&mut self, cat: usize) {
        let target = self.open_feed(cat);
        if let Some(src) = self.sources.iter_mut().find(|src| src.cat == cat) {
            src.status = SrcStatus::Reading;
        }
        if let Some(sec) = target {
            if self.sections[sec].status == SecStatus::Queued {
                self.sections[sec].status = SecStatus::Writing;
                self.sections[sec].summary = None;
            }
        }
    }
    fn finish_read(&mut self, cat: usize, words: u32) {
        let target = self.open_feed(cat);
        if let Some(src) = self.sources.iter_mut().find(|src| src.cat == cat) {
            src.status = SrcStatus::Read;
        }
        for &sec in CATALOG[cat].feeds {
            let slot = &mut self.sections[sec];
            if !slot.cites.contains(&cat) {
                slot.cites.push(cat);
            }
            if Some(sec) == target {
                slot.words = slot.words.saturating_add(words);
                if slot.status == SecStatus::Queued {
                    slot.status = SecStatus::Writing;
                }
            }
        }
    }
    fn open_feed(&self, cat: usize) -> Option<usize> {
        CATALOG[cat]
            .feeds
            .iter()
            .copied()
            .find(|sec| self.sections[*sec].status != SecStatus::Done)
    }
    fn reading_ix(&self) -> Option<usize> {
        self.sources
            .iter()
            .position(|src| src.status == SrcStatus::Reading)
    }
    fn reading_cat(&self) -> Option<usize> {
        self.reading_ix().map(|ix| self.sources[ix].cat)
    }
    fn wire_sec(&self) -> Option<usize> {
        let cat = self.reading_cat()?;
        self.open_feed(cat).or_else(|| {
            self.sections
                .iter()
                .position(|sec| sec.status == SecStatus::Writing)
        })
    }
    fn totals(&self) -> (f32, f32, f32, f32) {
        let sources = self
            .sources
            .iter()
            .filter(|src| src.status == SrcStatus::Read)
            .count() as f32;
        let cites = self
            .sections
            .iter()
            .map(|sec| sec.cites.len())
            .sum::<usize>() as f32;
        let words = self.sections.iter().map(|sec| sec.words).sum::<u32>() as f32;
        let done = self
            .sections
            .iter()
            .filter(|sec| sec.status == SecStatus::Done)
            .count() as f32;
        (sources, cites, words, done / 5.)
    }
    fn sync_rolls(&mut self) {
        let (sources, cites, words, ring) = self.totals();
        let motion = self.motion;
        let cur_s = shown(motion, self.src_roll, 520., ease_num);
        let cur_c = shown(motion, self.cite_roll, 520., ease_num);
        let cur_w = shown(motion, self.word_roll, 520., ease_num);
        let cur_r = shown(motion, self.ring_roll, 600., ease_rsh);
        aim(&mut self.src_roll, sources, motion, cur_s);
        aim(&mut self.cite_roll, cites, motion, cur_c);
        aim(&mut self.word_roll, words, motion, cur_w);
        aim(&mut self.ring_roll, ring, motion, cur_r);
    }
    fn chase_scroll(&mut self) {
        let Some(ix) = self.reading_ix() else { return };
        if self.chase != Some(ix) {
            self.user_scrolled = false;
            self.chase = Some(ix);
        }
        if self.user_scrolled {
            return;
        }
        let max = (self.sources.len() as f32 * ROW - LIST_H).max(0.);
        if max <= 0. {
            self.scroll.set_offset(point(px(0.), px(0.)));
            return;
        }
        let row_top = ix as f32 * ROW;
        let cur = -self.scroll.offset().y.as_f32();
        if row_top >= cur - 1. && row_top + ROW <= cur + LIST_H + 1. {
            return;
        }
        let goal = (row_top - LIST_H * 0.5 + ROW * 0.5).clamp(0., max);
        let next = cur + (goal - cur) * 0.4;
        let next = if (goal - next).abs() < 0.8 {
            goal
        } else {
            next
        };
        self.scroll.set_offset(point(px(0.), px(-next)));
    }
    fn take_source(&mut self, ix: usize) {
        self.auto = false;
        self.open = if self.open == Some(ix) {
            None
        } else {
            Some(ix)
        };
    }
    fn stop_run(&mut self) {
        self.auto = false;
        self.run = Run::Stopped;
        for src in &mut self.sources {
            if src.status == SrcStatus::Reading {
                src.status = SrcStatus::Queued;
            }
        }
    }
    fn dig(&mut self, sec: usize) {
        self.auto = false;
        if let Some(sec) = self.sections.get_mut(sec) {
            sec.deeper = true;
        }
    }
    fn open_report(&mut self) {
        self.auto = false;
        self.restart();
    }
}
fn blank_sections() -> [LiveSec; 5] {
    std::array::from_fn(|_| LiveSec {
        status: SecStatus::Queued,
        summary: None,
        words: 0,
        cites: Vec::new(),
        deeper: false,
    })
}
fn snap(roll: &mut Roll, target: f32) {
    roll.from = target;
    roll.to = target;
    roll.at = 0;
}
fn aim(roll: &mut Roll, target: f32, motion: u32, current: f32) {
    if (roll.to - target).abs() < 0.05 {
        return;
    }
    roll.from = current;
    roll.to = target;
    roll.at = motion;
}
fn shown(motion: u32, roll: Roll, dur: f32, ease: fn(f32) -> f32) -> f32 {
    let t = (motion.wrapping_sub(roll.at) as f32 / dur).clamp(0., 1.);
    roll.from + (roll.to - roll.from) * ease(t)
}
fn skin(clean: bool) -> Skin {
    Skin {
        clean,
        card: hue(0xffffffff),
        strong: hue(0x000000ff),
        ink: hue(0x000000e0),
        text: hue(0x0000009c),
        muted: hue(0x00000073),
        faint: hue(0x00000047),
        line: hue(0x0000000f),
        fill: hue(0x00000008),
        hover: hue(0x0000000a),
        edge: hue(0x00000014),
        tag: hue(0x0000000d),
        blue: hue(0x0060e2c7),
        blue_fg: hue(0x0060e2ff),
        blue_bg: hue(0x0060e20f),
        wire: hue(0x0060e24d),
        ok: hue(0x346e4cff),
        ok_bg: hue(0x5fc88a29),
        mark_bg: hue(0xe8b00047),
        tray: hue(0xf0f0f2ff),
    }
}
fn frame_of(clean: bool) -> Frame {
    let tray = if clean { 0. } else { 4. };
    let body_w = CARD_W - tray * 2.;
    let pad_x = 14.;
    let pad_top = if clean { 12. } else { 14. };
    let pad_bot = if clean { 14. } else { 16. };
    let inner = body_w - pad_x * 2.;
    let left = (inner - GAP) / 2.3;
    Frame {
        body_w,
        body_h: pad_top + COL + pad_bot,
        pad_x,
        pad_top,
        left,
        right: inner - GAP - left,
    }
}
fn soft(line: Hsla) -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, line, false),
        shade(0., 1., 1., -1., hue(0x0000001a), false),
        shade(0., 1., 2., 0., hue(0x0000000d), false),
    ]
}
fn card_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, hue(0x0000000f), false),
        shade(0., 1., 2., -1., hue(0x0000000f), false),
        shade(0., 6., 20., -6., hue(0x00000014), false),
    ]
}
fn pop_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, hue(0x00000014), false),
        shade(0., 2., 6., -1., hue(0x0000000f), false),
        shade(0., 14., 32., -8., hue(0x0000002e), false),
    ]
}
pub(super) fn deep_research_progress_view(
    state: &DeepResearchProgressState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let frame = frame_of(sk.clean);
    let mut root = div()
        .id("deep-research")
        .w(px(CARD_W))
        .font_family("Inter")
        .text_size(px(if sk.clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(sk.text)
        .font_features(nums())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _, _, cx| {
                if g.deep_research_progress.open.take().is_some() {
                    cx.notify();
                }
            }),
        );
    root = if sk.clean {
        root.rounded(px(16.)).bg(sk.card).shadow(card_shadow())
    } else {
        root.rounded(px(20.)).bg(sk.tray).p(px(4.))
    };
    root.child(header(state, &sk, cx))
        .child(body(state, &frame, &sk, cx))
        .child(footer(state, &sk, cx))
        .into_any_element()
}
fn header(state: &DeepResearchProgressState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let label = match state.run {
        Run::Done => "Ready".to_string(),
        Run::Stopped => "Stopped".to_string(),
        Run::Running => clock_text(state.elapsed),
    };
    let mut badge = div()
        .flex_shrink_0()
        .text_size(px(12.))
        .font_features(nums())
        .child(label);
    badge = if state.run == Run::Done {
        badge
            .h(px(22.))
            .px(px(8.))
            .rounded(if sk.clean { px(6.) } else { px(999.) })
            .bg(sk.ok_bg)
            .text_color(sk.ok)
            .font_weight(FontWeight::MEDIUM)
            .line_height(px(22.))
            .flex()
            .items_center()
    } else if sk.clean {
        badge.text_color(sk.muted)
    } else {
        badge.text_color(sk.text).font_weight(FontWeight::SEMIBOLD)
    };
    let mut model = div()
        .h(px(22.))
        .line_height(px(22.))
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_shrink_0()
        .text_size(px(12.))
        .text_color(sk.text)
        .child(logo_mark(Logo::Claude, 12.))
        .child("Claude Opus 5.5");
    model = if sk.clean {
        model.pl(px(6.)).pr(px(7.)).rounded(px(6.)).bg(sk.tag)
    } else {
        model
            .pl(px(7.))
            .pr(px(9.))
            .rounded(px(999.))
            .bg(sk.card)
            .shadow(soft(sk.line))
            .font_weight(FontWeight::MEDIUM)
    };
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(if sk.clean { 14. } else { 10. }))
        .pl(px(if sk.clean { 18. } else { 14. }))
        .pt(px(if sk.clean { 14. } else { 10. }))
        .pb(px(if sk.clean { 0. } else { 10. }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(pixel(state.run == Run::Running, sk.blue))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(sk.strong)
                        .child("Research agent"),
                )
                .child(model),
        )
        .child(badge);
    if state.run == Run::Running {
        row = row.child(action(
            "dr-stop",
            "Stop",
            false,
            Some(icon(
                Icon::Stop,
                12.,
                if sk.clean { sk.ink } else { sk.card },
            )),
            sk,
            cx,
            |g| g.deep_research_progress.stop_run(),
        ));
    }
    row.into_any_element()
}
fn body(
    state: &DeepResearchProgressState,
    frame: &Frame,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let spec = wire_of(state, frame, sk);
    let mut column = div().relative().w(px(frame.body_w)).h(px(frame.body_h));
    if !sk.clean {
        column = column.rounded(px(16.)).bg(sk.card).shadow(soft(sk.line));
    }
    column
        .child(wire_layer(frame.body_w, frame.body_h, spec))
        .child(
            div()
                .absolute()
                .left(px(frame.pad_x))
                .top(px(frame.pad_top))
                .w(px(frame.body_w - frame.pad_x * 2.))
                .h(px(COL))
                .flex()
                .gap(px(GAP))
                .child(sources(state, frame, sk, cx))
                .child(report(state, frame, sk, cx)),
        )
        .into_any_element()
}
fn wire_of(state: &DeepResearchProgressState, frame: &Frame, sk: &Skin) -> Option<WireSpec> {
    if state.run != Run::Running {
        return None;
    }
    let ix = state.reading_ix()?;
    let sec = state.wire_sec()?;
    let scroll = state.scroll.offset().y.as_f32();
    let list_top = frame.pad_top + HEAD + 4.;
    let u = (list_top + ix as f32 * ROW + ROW * 0.5 + scroll)
        .clamp(list_top + 10., list_top + LIST_H - 10.);
    let d = frame.pad_x + frame.left + 8.;
    let f = frame.pad_x + frame.left + GAP;
    let p = list_top + sec as f32 * (SEC_H + SEC_GAP) + 22.;
    Some(WireSpec {
        d,
        u,
        f,
        p,
        dashed: !sk.clean,
        ms: state.motion,
        wire: sk.wire,
        blue: sk.blue,
        card: sk.card,
    })
}
fn sources(
    state: &DeepResearchProgressState,
    frame: &Frame,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let scroll = state.scroll.offset().y.as_f32();
    let shown = state.open.or(state.hover);
    let more = state.sources.len() as f32 * ROW + scroll - LIST_H > 4.;
    let mut head = div()
        .h(px(HEAD))
        .line_height(px(HEAD))
        .px(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .text_size(px(if sk.clean { 12. } else { 11. }))
        .text_color(sk.muted)
        .child(if sk.clean { "Sources" } else { "SOURCES" });
    if !sk.clean {
        head = head.font_weight(FontWeight::SEMIBOLD);
    }
    if state.reading_ix().is_some() && state.run == Run::Running {
        let mut pill = div()
            .h(px(18.))
            .line_height(px(18.))
            .px(px(6.))
            .flex()
            .items_center()
            .text_size(px(11.))
            .font_weight(FontWeight::MEDIUM)
            .child("Reading");
        pill = if sk.clean {
            pill.rounded(px(5.)).bg(sk.blue_bg).text_color(sk.blue_fg)
        } else {
            pill.rounded(px(999.))
                .bg(sk.blue_fg)
                .text_color(hue(0xffffffff))
        };
        head = head.child(pill);
    }
    let mut list = div()
        .id("dr-sources")
        .h(px(LIST_H))
        .overflow_y_scroll()
        .track_scroll(&state.scroll)
        .on_scroll(cx.listener(|g, ev: &ScrollEvent, _, _| {
            let y = match ev.delta {
                ScrollDelta::Pixels(p) => p.y.as_f32(),
                ScrollDelta::Lines(p) => p.y * ROW,
            };
            if y.abs() > 0.5 {
                g.deep_research_progress.user_scrolled = true;
            }
        }));
    if state.sources.is_empty() {
        list = list.child(
            div()
                .px(px(6.))
                .py(px(10.))
                .text_size(px(12.))
                .text_color(sk.muted)
                .child(if state.run == Run::Running {
                    "Searching the web…"
                } else {
                    "No sources"
                }),
        );
    } else {
        let mut rows = Vec::new();
        for ix in 0..state.sources.len() {
            rows.push(source_row(state, ix, sk, cx));
        }
        list = list.children(rows);
    }
    let mut col = div()
        .relative()
        .w(px(frame.left))
        .h(px(COL))
        .flex()
        .flex_col()
        .child(head)
        .child(
            div()
                .relative()
                .h(px(LIST_H))
                .mt(px(4.))
                .child(list)
                .when(more, |el| {
                    el.child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(px(22.))
                            .bg(linear_gradient(
                                180.,
                                LinearColorStop {
                                    color: hue(0x00000000),
                                    percentage: 0.,
                                },
                                LinearColorStop {
                                    color: sk.card,
                                    percentage: 1.,
                                },
                            )),
                    )
                }),
        );
    if let Some(ix) = shown {
        col = col.child(popover(state, ix, scroll, frame.left, sk, cx));
    }
    col.into_any_element()
}
fn source_row(
    state: &DeepResearchProgressState,
    ix: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let live = &state.sources[ix];
    let src = &CATALOG[live.cat];
    let reading = live.status == SrcStatus::Reading && state.run == Run::Running;
    let open = state.open == Some(ix);
    let mut row = div()
        .id(format!("dr-src-{}", src.id))
        .h(px(ROW))
        .w_full()
        .px(px(8.))
        .pl(px(6.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            let next = if *on {
                Some(ix)
            } else if g.deep_research_progress.hover == Some(ix) {
                None
            } else {
                g.deep_research_progress.hover
            };
            if g.deep_research_progress.hover != next {
                g.deep_research_progress.hover = next;
                cx.notify();
            }
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |g, _, _, cx| {
                g.deep_research_progress.take_source(ix);
                cx.stop_propagation();
                cx.notify();
            }),
        );
    row = match live.status {
        SrcStatus::Reading if state.run == Run::Running => {
            row = row.bg(sk.blue_bg);
            if !sk.clean {
                row = row.shadow(vec![shade(2., 0., 0., 0., sk.blue_fg, true)]);
            }
            row
        }
        SrcStatus::Queued => row.opacity(0.5),
        SrcStatus::Skipped => row.opacity(0.45),
        _ => row,
    };
    if (open || state.hover == Some(ix)) && !reading {
        row = row.bg(sk.hover);
    }
    let mut title = div()
        .min_w_0()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_color(sk.ink)
        .child(src.title);
    if !sk.clean {
        title = title.font_weight(FontWeight::MEDIUM);
    }
    if live.status == SrcStatus::Skipped {
        title.text_style().strikethrough = Some(StrikethroughStyle {
            thickness: px(1.),
            color: Some(sk.faint),
        });
    }
    let title = if reading {
        let ink = sk.text;
        let strong = sk.strong;
        title
            .with_animation(
                format!("dr-shine-{}", src.id),
                Animation::new(Duration::from_millis(2000)).repeat(),
                move |el, t| {
                    let w = 1. - (t * 2. - 1.).abs();
                    el.text_color(mix(ink, strong, w))
                },
            )
            .into_any_element()
    } else {
        title.into_any_element()
    };
    let mark = match live.status {
        SrcStatus::Read => icon(Icon::Check, 10., sk.ok),
        SrcStatus::Reading if state.run == Run::Running => spin(src.id, sk.blue),
        SrcStatus::Skipped => div()
            .text_size(px(11.))
            .text_color(sk.muted)
            .child("Skipped")
            .into_any_element(),
        _ => div().into_any_element(),
    };
    let row = row
        .child(tile(src.logo, src.full, false))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .line_height(px(15.))
                .child(title)
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(11.5))
                        .text_color(sk.muted)
                        .child(src.domain),
                ),
        )
        .child(
            div()
                .min_w(px(14.))
                .h(px(14.))
                .line_height(px(14.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(mark),
        );
    rise(
        format!("dr-in-{}-{}", src.id, state.epoch),
        true,
        row.into_any_element(),
    )
}
fn popover(
    state: &DeepResearchProgressState,
    ix: usize,
    scroll: f32,
    left: f32,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let live = &state.sources[ix];
    let src = &CATALOG[live.cat];
    let top = HEAD + 4. + ix as f32 * ROW + ROW + scroll + 6.;
    let width = left + 12.;
    let mut chips = Vec::new();
    for (sec_ix, sec) in state.sections.iter().enumerate() {
        if sec.cites.contains(&live.cat) {
            chips.push(
                div()
                    .max_w(px(160.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .h(px(18.))
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .rounded(if sk.clean { px(5.) } else { px(999.) })
                    .bg(sk.tag)
                    .text_color(sk.text)
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .child(TITLES[sec_ix])
                    .into_any_element(),
            );
        }
    }
    let foot = if !chips.is_empty() {
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(6.))
            .text_size(px(12.))
            .text_color(sk.muted)
            .child("Cited in")
            .children(chips)
            .into_any_element()
    } else {
        let note = match live.status {
            SrcStatus::Skipped => "Skipped – not relevant",
            SrcStatus::Reading => "Reading now",
            _ => "Not cited yet",
        };
        div()
            .text_size(px(12.))
            .text_color(sk.muted)
            .child(note)
            .into_any_element()
    };
    let mut card = div()
        .id(format!("dr-pop-{}", src.id))
        .occlude()
        .absolute()
        .left(px(-6.))
        .top(px(top))
        .w(px(width))
        .p(px(12.))
        .rounded(px(12.))
        .bg(sk.card)
        .shadow(pop_shadow())
        .flex()
        .flex_col()
        .gap(px(10.))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(tile(src.logo, src.full, false))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .line_height(px(16.))
                        .child(
                            div()
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(sk.strong)
                                .child(src.title),
                        )
                        .child(
                            div()
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .text_size(px(12.))
                                .text_color(sk.muted)
                                .child(src.domain),
                        ),
                ),
        );
    if let Some(quote) = src.quote {
        card = card.child(quote_block(quote, src.mark, sk));
    }
    card.child(foot)
        .with_animation(
            format!("dr-pop-{}-{}", src.id, state.epoch),
            Animation::new(Duration::from_millis(180)).with_easing(ease_rsh),
            move |el, t| {
                let s = 0.97 + 0.03 * t;
                let w = width * s;
                el.opacity(t)
                    .top(px(top - 4. * (1. - t)))
                    .left(px(-6. + (width - w) / 2.))
                    .w(px(w))
            },
        )
        .into_any_element()
}
fn quote_block(text: &str, mark: Option<&str>, sk: &Skin) -> AnyElement {
    let mut highlights = Vec::new();
    if let Some(mark) = mark {
        let lower = text.to_lowercase();
        if let Some(at) = lower.find(&mark.to_lowercase()) {
            highlights.push((
                at..at + mark.len(),
                HighlightStyle {
                    color: Some(sk.ink),
                    background_color: Some(sk.mark_bg),
                    ..Default::default()
                },
            ));
        }
    }
    div()
        .p(px(8.))
        .px(px(10.))
        .rounded(px(8.))
        .bg(sk.fill)
        .shadow(vec![shade(0., 0., 0., 0.5, sk.edge, true)])
        .text_size(px(12.5))
        .line_height(px(19.))
        .text_color(sk.ink)
        .max_h(px(111.))
        .overflow_hidden()
        .child(StyledText::new(text.to_string()).with_highlights(highlights))
        .into_any_element()
}
fn report(
    state: &DeepResearchProgressState,
    frame: &Frame,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut head = div()
        .h(px(HEAD))
        .line_height(px(HEAD))
        .px(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(if sk.clean { 12. } else { 11. }))
        .text_color(sk.muted)
        .child(icon(Icon::Doc, 14., sk.muted))
        .child(if sk.clean { "Report" } else { "REPORT" });
    if !sk.clean {
        head = head.font_weight(FontWeight::SEMIBOLD);
    }
    let mut sections = Vec::new();
    for ix in 0..5 {
        sections.push(section(state, ix, sk, cx));
    }
    div()
        .w(px(frame.right))
        .h(px(COL))
        .flex()
        .flex_col()
        .child(head)
        .child(
            div()
                .mt(px(4.))
                .flex()
                .flex_col()
                .gap(px(SEC_GAP))
                .children(sections),
        )
        .into_any_element()
}
fn section(
    state: &DeepResearchProgressState,
    ix: usize,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sec = &state.sections[ix];
    let running = state.run == Run::Running;
    let now = sec.status == SecStatus::Writing && running;
    let can_dig = running && sec.status != SecStatus::Done && !sec.deeper;
    let hot = state.hot_sec == Some(ix) || state.hot_deeper == Some(ix);
    let (bg, shadow) = section_chrome(sec.status, now, sk);
    let mut card = div()
        .id(format!("dr-sec-{}", ix))
        .relative()
        .h(px(SEC_H))
        .py(px(10.))
        .px(px(10.))
        .pl(px(12.))
        .rounded(px(if sk.clean { 10. } else { 12. }))
        .flex()
        .items_start()
        .gap(px(10.))
        .bg(bg)
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            let next = if *on {
                Some(ix)
            } else if g.deep_research_progress.hot_sec == Some(ix) {
                None
            } else {
                g.deep_research_progress.hot_sec
            };
            if g.deep_research_progress.hot_sec != next {
                g.deep_research_progress.hot_sec = next;
                cx.notify();
            }
        }));
    if let Some(shadow) = shadow {
        card = card.shadow(shadow);
    }
    let glyph = if sec.status == SecStatus::Done {
        let bg = if sk.clean { sk.ok_bg } else { sk.ok };
        let fg = if sk.clean { sk.ok } else { hue(0xffffffff) };
        div()
            .size(px(16.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(bg)
            .child(
                div()
                    .w(relative(0.625))
                    .h(relative(0.625))
                    .child(icon_fill(Icon::Check, fg)),
            )
            .with_animation(
                format!("dr-check-{ix}-{}", state.epoch),
                Animation::new(Duration::from_millis(360)).with_easing(ease_rsh),
                move |el, t| {
                    let s = 0.5 + 0.5 * t;
                    el.opacity(t).size(px(16. * s))
                },
            )
            .into_any_element()
    } else if now {
        spin(&format!("sec-{ix}"), sk.blue)
    } else {
        dash(sk.faint)
    };
    let title_ink = sk.text;
    let strong = sk.strong;
    let name = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_color(sk.ink)
        .font_weight(if sk.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        })
        .child(TITLES[ix]);
    let name = if now {
        name.with_animation(
            format!("dr-sec-shine-{ix}"),
            Animation::new(Duration::from_millis(2000)).repeat(),
            move |el, t| {
                let w = 1. - (t * 2. - 1.).abs();
                el.text_color(mix(title_ink, strong, w))
            },
        )
        .into_any_element()
    } else {
        name.into_any_element()
    };
    let words = if sec.words > 0 {
        format!("{} words", grouped(sec.words))
    } else {
        String::new()
    };
    let summary = if let Some(text) = sec.summary {
        text.to_string()
    } else if sec.status == SecStatus::Queued {
        "Waiting for sources".to_string()
    } else if now {
        "Writing…".to_string()
    } else {
        String::new()
    };
    let mut cites = Vec::new();
    let shown_cites: Vec<usize> = sec
        .cites
        .iter()
        .rev()
        .take(3)
        .copied()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let extra = sec.cites.len().saturating_sub(3);
    let ring_color = cite_ring(sec.status, now, sk);
    for (n, cat) in shown_cites.iter().enumerate() {
        let src = &CATALOG[*cat];
        let first = n == 0;
        let full = src.full;
        let tile_shadow = if full {
            vec![
                shade(0., 0., 0., 0.5, hue(0x0000001f), true),
                shade(0., 1., 2., 0., hue(0x0000000f), false),
            ]
        } else {
            vec![
                shade(0., 0., 0., 0.5, hue(0x00000014), false),
                shade(0., 1., 2., 0., hue(0x0000000f), false),
            ]
        };
        cites.push(
            div()
                .ml(px(if first { 0. } else { -5. }))
                .size(px(18.))
                .flex_shrink_0()
                .rounded(px(6.))
                .shadow(vec![shade(0., 0., 0., 1.5, ring_color, false)])
                .child(
                    div()
                        .size_full()
                        .rounded(px(5.))
                        .bg(hue(0xffffffff))
                        .overflow_hidden()
                        .shadow(tile_shadow)
                        .child(logo_fill(src.logo, full)),
                )
                .with_animation(
                    format!("dr-cite-{ix}-{}-{}", src.id, state.epoch),
                    Animation::new(Duration::from_millis(520)),
                    move |el, t| {
                        let (opacity, dx, dy, scale) = drop_pose(t);
                        el.opacity(opacity)
                            .ml(px(if first { dx } else { -5. + dx }))
                            .mt(px(dy))
                            .size(px(18. * scale))
                            .rounded(px(6. * scale))
                    },
                )
                .into_any_element(),
        );
    }
    if extra > 0 {
        cites.push(
            div()
                .ml(px(4.))
                .text_size(px(11.5))
                .text_color(sk.muted)
                .child(format!("+{extra}"))
                .into_any_element(),
        );
    }
    let mut text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(1.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w_0()
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(sk.muted)
                        .child(format!("{}", ix + 1)),
                )
                .child(name)
                .when(sec.deeper, |el| {
                    el.child(
                        div()
                            .flex_shrink_0()
                            .px(px(6.))
                            .rounded(if sk.clean { px(5.) } else { px(999.) })
                            .bg(if sk.clean { sk.blue_bg } else { sk.blue_fg })
                            .text_color(if sk.clean {
                                sk.blue_fg
                            } else {
                                hue(0xffffffff)
                            })
                            .h(px(18.))
                            .text_size(px(11.))
                            .line_height(px(18.))
                            .font_weight(FontWeight::MEDIUM)
                            .flex()
                            .items_center()
                            .child("Deeper"),
                    )
                })
                .child(
                    div()
                        .ml_auto()
                        .pl(px(6.))
                        .flex_shrink_0()
                        .text_size(px(12.))
                        .text_color(sk.muted)
                        .opacity(if can_dig && hot { 0. } else { 1. })
                        .child(words),
                ),
        )
        .child(
            div()
                .h(px(20.))
                .flex()
                .items_center()
                .gap(px(10.))
                .min_w_0()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(sk.muted)
                        .child(summary),
                )
                .children(if cites.is_empty() {
                    Vec::new()
                } else {
                    vec![div()
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .children(cites)
                        .into_any_element()]
                }),
        );
    if sec.status == SecStatus::Queued {
        text = text.opacity(0.6);
    }
    card = card
        .child(
            div()
                .w(px(16.))
                .h(px(20.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(glyph),
        )
        .child(text);
    if can_dig {
        let wash = sk.hover;
        card = card.child(
            div()
                .id(format!("dr-deeper-{ix}"))
                .absolute()
                .top(px(9.))
                .right(px(8.))
                .size(px(22.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_color(if hot { sk.ink } else { sk.muted })
                .opacity(if hot { 1. } else { 0. })
                .cursor_pointer()
                .hover(move |el| el.bg(wash))
                .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                    let next = if *on {
                        Some(ix)
                    } else if g.deep_research_progress.hot_deeper == Some(ix) {
                        None
                    } else {
                        g.deep_research_progress.hot_deeper
                    };
                    if g.deep_research_progress.hot_deeper != next {
                        g.deep_research_progress.hot_deeper = next;
                        cx.notify();
                    }
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |g, _, _, cx| {
                        g.deep_research_progress.dig(ix);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child(icon(Icon::Deeper, 13., if hot { sk.ink } else { sk.muted })),
        );
    }
    card.into_any_element()
}
fn section_chrome(status: SecStatus, now: bool, sk: &Skin) -> (Hsla, Option<Vec<BoxShadow>>) {
    if sk.clean {
        if status == SecStatus::Queued {
            return (
                hue(0x00000000),
                Some(vec![shade(0., 0., 0., 1., sk.line, true)]),
            );
        }
        if now {
            return (
                hue(0xf7fafefd),
                Some(vec![
                    shade(0., 0., 0., 0.5, hue(0x0060e23c), false),
                    shade(0., 2., 8., -2., hue(0x0060e224), false),
                ]),
            );
        }
        return (sk.card, Some(soft(sk.line)));
    }
    if status == SecStatus::Done {
        return (sk.ok_bg, None);
    }
    if now {
        return (
            sk.blue_bg,
            Some(vec![shade(0., 0., 0., 1.5, sk.blue, true)]),
        );
    }
    if status == SecStatus::Queued {
        return (
            hue(0x00000000),
            Some(vec![shade(0., 0., 0., 1., sk.edge, true)]),
        );
    }
    (sk.fill, None)
}
fn cite_ring(status: SecStatus, now: bool, sk: &Skin) -> Hsla {
    if sk.clean {
        return sk.card;
    }
    if status == SecStatus::Done {
        hue(0xe5f6ecff)
    } else if now {
        hue(0xeff5fdfb)
    } else {
        sk.fill
    }
}
fn footer(state: &DeepResearchProgressState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let motion = state.motion;
    let sources_n = shown(motion, state.src_roll, 520., ease_num)
        .round()
        .max(0.);
    let cites_n = shown(motion, state.cite_roll, 520., ease_num)
        .round()
        .max(0.);
    let words_n = shown(motion, state.word_roll, 520., ease_num);
    let ring_n = shown(motion, state.ring_roll, 600., ease_rsh).clamp(0., 1.);
    let kept = state
        .sources
        .iter()
        .filter(|src| src.status != SrcStatus::Skipped)
        .count();
    let done = state
        .sections
        .iter()
        .filter(|sec| sec.status == SecStatus::Done)
        .count();
    let weight = if sk.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let stats = div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap_x(px(if sk.clean { 18. } else { 6. }))
        .gap_y(px(6.))
        .min_w_0()
        .child(stat(
            Icon::Globe,
            "Sources",
            grouped(sources_n as u32),
            Some(format!(" / {}", grouped(kept as u32))),
            sk,
        ))
        .child(stat(
            Icon::Cite,
            "Citations",
            grouped(cites_n as u32),
            None,
            sk,
        ))
        .child(stat(Icon::Lines, "Words", words_text(words_n), None, sk));
    let side = if state.run == Run::Done {
        rise(
            format!("dr-open-{}", state.epoch),
            false,
            action("dr-open", "Open report", true, None, sk, cx, |g| {
                g.deep_research_progress.open_report()
            }),
        )
    } else {
        let mut ring_row = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_shrink_0()
            .child(ring(ring_n, sk.edge, sk.blue))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(weight)
                    .text_color(sk.strong)
                    .font_features(nums())
                    .child(format!("{done}/5")),
            )
            .child(div().text_size(px(12.)).child("sections"));
        if !sk.clean {
            ring_row = ring_row
                .h(px(26.))
                .line_height(px(26.))
                .pl(px(7.))
                .pr(px(10.))
                .rounded(px(999.))
                .bg(sk.card)
                .shadow(soft(sk.line));
        }
        ring_row.into_any_element()
    };
    let mut foot = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(stats)
        .child(side);
    foot = if sk.clean {
        foot.min_h(px(52.))
            .px(px(14.))
            .pl(px(18.))
            .py(px(8.))
            .border_t(px(0.5))
            .border_color(sk.line)
    } else {
        foot.pt(px(10.)).px(px(10.)).pb(px(6.))
    };
    foot.into_any_element()
}
fn stat(kind: Icon, label: &str, value: String, rest: Option<String>, sk: &Skin) -> AnyElement {
    let weight = if sk.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    };
    let glyph = icon(kind, 14., sk.muted);
    let glyph = if sk.clean {
        glyph
    } else {
        div()
            .ml(px(-2.))
            .flex_shrink_0()
            .child(glyph)
            .into_any_element()
    };
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .whitespace_nowrap()
        .child(glyph)
        .child(div().child(label.to_string()))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(weight)
                .text_color(sk.strong)
                .font_features(nums())
                .child(value)
                .when(rest.is_some(), |el| {
                    el.child(
                        div()
                            .font_weight(FontWeight::NORMAL)
                            .text_color(sk.muted)
                            .child(rest.clone().unwrap_or_default()),
                    )
                }),
        );
    if !sk.clean {
        row = row
            .h(px(26.))
            .line_height(px(26.))
            .px(px(10.))
            .rounded(px(999.))
            .bg(sk.card)
            .shadow(soft(sk.line));
    } else {
        row = row.items_baseline();
    }
    row.into_any_element()
}
fn action(
    id: &str,
    label: &'static str,
    primary: bool,
    mark: Option<AnyElement>,
    sk: &Skin,
    cx: &mut Context<Gallery>,
    apply: fn(&mut Gallery),
) -> AnyElement {
    let mut btn = div()
        .id(id.to_string())
        .h(px(if sk.clean { 28. } else { 30. }))
        .line_height(px(if sk.clean { 28. } else { 30. }))
        .px(px(if sk.clean { 10. } else { 14. }))
        .rounded(px(if sk.clean { 8. } else { 999. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .flex_shrink_0()
        .text_size(px(13.))
        .font_weight(if sk.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        })
        .cursor_pointer();
    let clean = sk.clean;
    let ink = sk.ink;
    if !sk.clean || primary {
        btn = btn.bg(sk.strong).text_color(sk.card).hover(move |el| {
            if clean {
                el.opacity(0.88)
            } else {
                el.bg(ink)
            }
        });
    } else {
        btn = btn
            .bg(sk.card)
            .text_color(sk.ink)
            .shadow(soft(sk.line))
            .hover(|el| {
                el.shadow(vec![
                    shade(0., 0., 0., 0.5, hue(0x00000024), false),
                    shade(0., 1., 2., 0., hue(0x00000014), false),
                ])
            });
    }
    if let Some(mark) = mark {
        btn = btn.child(mark);
    }
    btn.child(label)
        .on_click(cx.listener(move |g, _, _, cx| {
            apply(g);
            cx.notify();
        }))
        .into_any_element()
}
fn rise(id: String, wide: bool, child: AnyElement) -> AnyElement {
    let mut el = div().relative();
    if wide {
        el = el.w_full().h(px(ROW));
    }
    el.child(child)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(380)).with_easing(ease_rsh),
            move |el, t| el.opacity(t).top(px(-6. * (1. - t))),
        )
        .into_any_element()
}
fn drop_pose(t: f32) -> (f32, f32, f32, f32) {
    if t < 0.6 {
        let u = ease_rsh(t / 0.6);
        (u, -14. * (1. - u), -10. + 11. * u, 0.6 + 0.46 * u)
    } else {
        let u = ease_rsh(((t - 0.6) / 0.4).clamp(0., 1.));
        (1., 0., 1. - u, 1.06 - 0.06 * u)
    }
}
fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let a = Rgba::from(a);
    let b = Rgba::from(b);
    Hsla::from(Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    })
}
fn grouped(n: u32) -> String {
    let raw = n.to_string();
    let bytes = raw.as_bytes();
    let mut out = String::new();
    for (i, ch) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*ch as char);
    }
    out
}
fn words_text(n: f32) -> String {
    let n = n.round().max(0.) as u32;
    if n >= 10_000 {
        let text = format!("{:.1}", n as f32 / 1000.);
        let text = text.trim_end_matches('0').trim_end_matches('.');
        format!("{text}K")
    } else {
        grouped(n)
    }
}
fn clock_text(sec: u32) -> String {
    let h = sec / 3600;
    let m = (sec % 3600) / 60;
    let s = sec % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}
