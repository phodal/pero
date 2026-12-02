//! Agent Fleet preview. Gallery calls `AgentFleetState::tick` every 50ms.
use super::gallery::Gallery;
use crate::look::Look;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;
const TICK: f32 = 50.;
const CAROUSEL: f32 = 4_200.;
const HOLD: f32 = 4.;
const LIST_GAP: f32 = 8.;
const VGAP: f32 = 10.;
const COL_GAP: f32 = 56.;
const INDENT: f32 = 32.;
const STAGGER: f32 = 50.;
const DRAW: f32 = 420.;
const LEAVE: f32 = 220.;
const RISE: f32 = 360.;
const RISE_LAG: f32 = 90.;
#[derive(Clone, Copy, PartialEq, Eq)]
enum St {
    Queued,
    Running,
    Waiting,
    Done,
    Failed,
    Stopped,
}
#[derive(Clone, Copy)]
enum Logo {
    Claude,
    OpenAi,
    Gemini,
    Notion,
    GitHub,
    Slack,
    Figma,
    HubSpot,
    Stripe,
}
struct Step {
    title: &'static str,
    tool: Logo,
    took: u16,
    st: St,
}
const fn step(title: &'static str, tool: Logo, took: u16, st: St) -> Step {
    Step {
        title,
        tool,
        took,
        st,
    }
}
#[derive(Clone, Copy)]
struct Node {
    id: &'static str,
    name: &'static str,
    model: &'static str,
    face: Logo,
    tools: &'static [Logo],
    task: &'static str,
    st: St,
    cost: f32,
    rate: f32,
    from_m: u16,
    to_m: Option<u16>,
    ask: &'static str,
    err: &'static str,
    steps: &'static [Step],
    kids: &'static [Node],
}
macro_rules! fleet { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
fleet! {
const TESTS: Node = Node { id: "tests", name: "Tester", model: "GPT-6 Mini", face: Logo::OpenAi, tools: &[Logo::GitHub, Logo::Stripe], task: "Run the checkout tests", st: St::Running, cost: 0.07, rate: 0.006, from_m: 3, to_m: None, ask: "", err: "", steps: &[
    step("Write 14 checkout tests", Logo::GitHub, 92, St::Done), step("Run them against Stripe test mode", Logo::Stripe, 0, St::Running), step("Report the results on the pull request", Logo::GitHub, 0, St::Queued)], kids: &[] };
const RESEARCH: Node = Node { id: "research", name: "Researcher", model: "Sonnet 5.5", face: Logo::Claude, tools: &[Logo::Notion, Logo::HubSpot], task: "Compare the pricing of five competitors", st: St::Done, cost: 0.31, rate: 0., from_m: 13, to_m: Some(6), ask: "", err: "", steps: &[
    step("Read the pricing pages of Linear and Notion", Logo::Notion, 84, St::Done), step("Pull win/loss notes on price from HubSpot", Logo::HubSpot, 112, St::Done), step("Compare seats, limits and annual discounts", Logo::Notion, 96, St::Done), step("Write the comparison table", Logo::Notion, 128, St::Done)], kids: &[] };
const WRITER: Node = Node { id: "copy", name: "Writer", model: "Sonnet 5.5", face: Logo::Claude, tools: &[Logo::Notion, Logo::Figma], task: "Write the copy for the three plans", st: St::Waiting, cost: 0.18, rate: 0., from_m: 12, to_m: None, ask: "Formal or friendly plan names? The friendly drafts are in Notion – approve to go with those.", err: "", steps: &[
    step("Draft names and taglines for the plans", Logo::Notion, 142, St::Done), step("Fit the copy into the Figma layout", Logo::Figma, 205, St::Done), step("Ask: formal or friendly plan names?", Logo::Slack, 0, St::Waiting)], kids: &[] };
const CODER: Node = Node { id: "build", name: "Coder", model: "GPT-6 Sol", face: Logo::OpenAi, tools: &[Logo::GitHub, Logo::Stripe, Logo::Figma], task: "Build the page and wire up checkout", st: St::Running, cost: 0.64, rate: 0.024, from_m: 11, to_m: None, ask: "", err: "", steps: &[
    step("Build the page from the Figma frames", Logo::Figma, 248, St::Done), step("Create the three prices in Stripe", Logo::Stripe, 61, St::Done), step("Wire the checkout buttons", Logo::GitHub, 174, St::Done), step("Open a pull request", Logo::GitHub, 0, St::Running)], kids: &[TESTS] };
const LAUNCH: Node = Node { id: "launch", name: "Launch lead", model: "Opus 5.5", face: Logo::Claude, tools: &[Logo::Slack, Logo::Notion, Logo::GitHub], task: "Launch the new pricing page by Friday", st: St::Running, cost: 0.42, rate: 0.012, from_m: 14, to_m: None, ask: "", err: "", steps: &[], kids: &[RESEARCH, WRITER, CODER] };
const TRIAGE: Node = Node { id: "triage", name: "Triage", model: "Gemini 3.8 Flash", face: Logo::Gemini, tools: &[Logo::HubSpot], task: "Sort the tickets by product and urgency", st: St::Done, cost: 0.04, rate: 0., from_m: 26, to_m: Some(21), ask: "", err: "", steps: &[
    step("Read the 48 new tickets", Logo::HubSpot, 64, St::Done), step("Tag them by product", Logo::HubSpot, 88, St::Done), step("Route 19 to billing, 11 to bugs", Logo::Slack, 37, St::Done)], kids: &[] };
const BILLING: Node = Node { id: "billing", name: "Billing", model: "Sonnet 5.5", face: Logo::Claude, tools: &[Logo::Stripe, Logo::HubSpot], task: "Reply to 19 questions about invoices", st: St::Running, cost: 0.38, rate: 0.018, from_m: 20, to_m: None, ask: "", err: "", steps: &[
    step("Look up 19 invoices in Stripe", Logo::Stripe, 142, St::Done), step("Refund 3 double charges", Logo::Stripe, 58, St::Done), step("Reply to 12 tickets", Logo::HubSpot, 316, St::Done), step("Reply to the last 7 tickets", Logo::HubSpot, 0, St::Running)], kids: &[] };
const BUGS: Node = Node { id: "bugs", name: "Bug reports", model: "GPT-6 Mini", face: Logo::OpenAi, tools: &[Logo::GitHub, Logo::HubSpot], task: "Reproduce and file 11 bug reports", st: St::Running, cost: 0.22, rate: 0.012, from_m: 18, to_m: None, ask: "", err: "", steps: &[
    step("Reproduce the export bug", Logo::GitHub, 204, St::Done), step("File 6 issues on GitHub", Logo::GitHub, 96, St::Done), step("Reproduce the last 5 reports", Logo::GitHub, 0, St::Running)], kids: &[] };
const ESCALATE: Node = Node { id: "escalate", name: "Escalation", model: "Sonnet 5.5", face: Logo::Claude, tools: &[Logo::Slack], task: "Hand upset customers to a human", st: St::Queued, cost: 0., rate: 0., from_m: 0, to_m: None, ask: "", err: "", steps: &[step("Wait for triage to flag upset customers", Logo::Slack, 0, St::Queued)], kids: &[] };
const SUPPORT: Node = Node { id: "support", name: "Support lead", model: "Sonnet 5.5", face: Logo::Claude, tools: &[Logo::HubSpot, Logo::Slack], task: "Answer the 48 open tickets in the queue", st: St::Running, cost: 0.12, rate: 0.006, from_m: 26, to_m: None, ask: "", err: "", steps: &[], kids: &[TRIAGE, BILLING, BUGS, ESCALATE] };
const NOTES: Node = Node { id: "notes", name: "Changelog", model: "Sonnet 5.5", face: Logo::Claude, tools: &[Logo::GitHub, Logo::Notion], task: "Write the release notes from 42 commits", st: St::Done, cost: 0.09, rate: 0., from_m: 37, to_m: Some(33), ask: "", err: "", steps: &[
    step("Read 42 commits since 2.3", Logo::GitHub, 71, St::Done), step("Group them into features and fixes", Logo::Notion, 54, St::Done), step("Write the notes in 8 languages", Logo::Notion, 118, St::Done)], kids: &[] };
const IOS: Node = Node { id: "ios", name: "iOS build", model: "GPT-6 Mini", face: Logo::OpenAi, tools: &[Logo::GitHub], task: "Sign and upload the iOS build", st: St::Failed, cost: 0.06, rate: 0., from_m: 32, to_m: Some(29), ask: "", err: "The signing certificate expired yesterday. A new one is in the keychain – retry to sign with it.", steps: &[
    step("Build the release archive", Logo::GitHub, 132, St::Done), step("Sign it – the certificate expired", Logo::GitHub, 4, St::Failed), step("Upload to App Store Connect", Logo::GitHub, 0, St::Stopped)], kids: &[] };
const SHOTS: Node = Node { id: "shots", name: "Screenshots", model: "Gemini 3.8 Flash", face: Logo::Gemini, tools: &[Logo::Figma], task: "Render the store screenshots in 8 languages", st: St::Done, cost: 0.15, rate: 0., from_m: 32, to_m: Some(24), ask: "", err: "", steps: &[
    step("Export the frames from Figma", Logo::Figma, 46, St::Done), step("Render 48 screenshots", Logo::Figma, 312, St::Done), step("Check text that runs over", Logo::Figma, 101, St::Done)], kids: &[] };
const RELEASE: Node = Node { id: "release", name: "Release manager", model: "GPT-6 Sol", face: Logo::OpenAi, tools: &[Logo::GitHub, Logo::Slack], task: "Ship version 2.4 to the App Store", st: St::Running, cost: 0.27, rate: 0.006, from_m: 38, to_m: None, ask: "", err: "", steps: &[], kids: &[NOTES, IOS, SHOTS] };
const SCRAPE: Node = Node { id: "scrape", name: "Scraper", model: "Gemini 3.8 Flash", face: Logo::Gemini, tools: &[Logo::Notion], task: "Read the changelogs of 12 competitors", st: St::Done, cost: 0.08, rate: 0., from_m: 122, to_m: Some(108), ask: "", err: "", steps: &[
    step("Read 12 changelogs", Logo::Notion, 512, St::Done), step("Save 31 changes to Notion", Logo::Notion, 288, St::Done)], kids: &[] };
const REVIEWS: Node = Node { id: "reviews", name: "Analyst", model: "Sonnet 5.5", face: Logo::Claude, tools: &[Logo::HubSpot, Logo::Notion], task: "Summarize 300 new reviews on G2", st: St::Done, cost: 0.34, rate: 0., from_m: 118, to_m: Some(95), ask: "", err: "", steps: &[
    step("Read 300 reviews", Logo::Notion, 702, St::Done), step("Match them to deals in HubSpot", Logo::HubSpot, 410, St::Done), step("Write the five themes", Logo::Notion, 268, St::Done)], kids: &[] };
const EDIT: Node = Node { id: "edit", name: "Editor", model: "Opus 5.5", face: Logo::Claude, tools: &[Logo::Notion, Logo::Slack], task: "Turn the notes into a two-page brief", st: St::Done, cost: 0.19, rate: 0., from_m: 94, to_m: Some(83), ask: "", err: "", steps: &[
    step("Write the two-page brief", Logo::Notion, 486, St::Done), step("Post it to #market", Logo::Slack, 3, St::Done)], kids: &[] };
const REPORT: Node = Node { id: "report", name: "Market analyst", model: "Gemini 3.8 Pro", face: Logo::Gemini, tools: &[Logo::Notion, Logo::Slack], task: "Write the weekly competitor report", st: St::Done, cost: 0.21, rate: 0., from_m: 124, to_m: Some(82), ask: "", err: "", steps: &[], kids: &[SCRAPE, REVIEWS, EDIT] };
const ROOTS: [Node; 4] = [LAUNCH, SUPPORT, RELEASE, REPORT];
}
struct Hit {
    id: &'static str,
    yes: bool,
    at: f32,
}
pub(super) struct AgentFleetState {
    pub(super) auto: bool,
    ms: f32,
    slot: u32,
    open: Option<usize>,
    shown: Option<usize>,
    prev: Option<usize>,
    leaving: bool,
    phase_ms: f32,
    leave_for: f32,
    epoch: u32,
    pop: Option<&'static str>,
    pop_gen: u32,
    hits: Vec<Hit>,
}
impl AgentFleetState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            ms: 0.,
            slot: 0,
            open: Some(0),
            shown: Some(0),
            prev: Some(0),
            leaving: false,
            phase_ms: 0.,
            leave_for: 0.,
            epoch: 1,
            pop: None,
            pop_gen: 1,
            hits: Vec::new(),
        }
    }
    pub(super) fn tick(&mut self) {
        self.ms += TICK;
        if self.leaving && self.ms - self.phase_ms >= self.leave_for + 40. {
            self.prev = self.shown;
            self.shown = self.open;
            self.leaving = false;
            self.phase_ms = self.ms;
            self.epoch = self.epoch.wrapping_add(1);
            self.pop = None;
        }
        if !self.auto {
            return;
        }
        let slot = (self.ms / CAROUSEL) as u32;
        if slot != self.slot {
            self.slot = slot;
            self.begin(Some(self.open.map(|i| (i + 1) % ROOTS.len()).unwrap_or(1)));
        }
    }
    fn begin(&mut self, next: Option<usize>) {
        self.open = next;
        self.pop = None;
        if next == self.shown {
            self.leaving = false;
            return;
        }
        if self.shown.is_none() {
            self.prev = next;
            self.shown = next;
            self.leaving = false;
            self.phase_ms = self.ms;
            self.epoch = self.epoch.wrapping_add(1);
            return;
        }
        let n = self.shown.map(|i| desc_count(&ROOTS[i])).unwrap_or(0);
        self.leave_for = LEAVE + (n.saturating_sub(1).min(8) as f32) * STAGGER;
        self.leaving = true;
        self.phase_ms = self.ms;
    }
    fn pick(&mut self, i: usize) {
        self.auto = false;
        self.begin(if self.open == Some(i) { None } else { Some(i) });
    }
    fn toggle_pop(&mut self, id: &'static str) {
        self.auto = false;
        if self.leaving {
            return;
        }
        if self.pop == Some(id) {
            self.pop = None;
        } else {
            self.pop = Some(id);
            self.pop_gen = self.pop_gen.wrapping_add(1);
        }
    }
    fn force_pop(&mut self, id: &'static str) {
        self.auto = false;
        if self.pop != Some(id) {
            self.pop = Some(id);
            self.pop_gen = self.pop_gen.wrapping_add(1);
        }
    }
    fn resolve(&mut self, id: &'static str, yes: bool) {
        self.auto = false;
        let at = self.ms / 1000.;
        if let Some(hit) = self.hits.iter_mut().find(|hit| hit.id == id) {
            *hit = Hit { id, yes, at };
        } else {
            self.hits.push(Hit { id, yes, at });
        }
    }
}
fn hue(c: u32) -> Hsla {
    rgba(c).into()
}
fn hit_of<'a>(state: &'a AgentFleetState, id: &str) -> Option<&'a Hit> {
    state.hits.iter().find(|hit| hit.id == id)
}
fn live_status(node: &Node, state: &AgentFleetState) -> St {
    let Some(hit) = hit_of(state, node.id) else {
        return node.st;
    };
    let elapsed = state.ms / 1000. - hit.at;
    if hit.yes {
        if elapsed < HOLD {
            St::Running
        } else {
            St::Done
        }
    } else {
        St::Stopped
    }
}
fn step_status(step: &Step, node: &Node, state: &AgentFleetState) -> St {
    let Some(hit) = hit_of(state, node.id) else {
        return step.st;
    };
    let done = hit.yes && state.ms / 1000. - hit.at >= HOLD;
    let mid = if !hit.yes {
        St::Stopped
    } else if done {
        St::Done
    } else {
        St::Running
    };
    match step.st {
        St::Waiting | St::Failed => mid,
        St::Stopped if hit.yes => {
            if done {
                St::Done
            } else {
                St::Queued
            }
        }
        other => other,
    }
}
fn quiet(st: St) -> bool {
    matches!(st, St::Queued | St::Stopped)
}
fn own_cost(node: &Node, state: &AgentFleetState) -> f32 {
    let e = state.ms / 1000.;
    let mut cost = node.cost;
    if node.st == St::Running {
        cost += node.rate * e;
    }
    if let Some(hit) = hit_of(state, node.id) {
        if hit.yes {
            cost += (e - hit.at).clamp(0., HOLD) * 0.01;
        }
    }
    cost
}
fn tree_cost(node: &Node, state: &AgentFleetState) -> f32 {
    own_cost(node, state)
        + node
            .kids
            .iter()
            .map(|kid| tree_cost(kid, state))
            .sum::<f32>()
}
fn any_running(node: &Node, state: &AgentFleetState) -> bool {
    live_status(node, state) == St::Running || node.kids.iter().any(|kid| any_running(kid, state))
}
fn duration_ms(node: &Node, state: &AgentFleetState) -> Option<f32> {
    if node.st == St::Queued {
        return None;
    }
    let from = node.from_m as f32 * 60_000.;
    if let Some(hit) = hit_of(state, node.id) {
        let at = hit.at * 1000.;
        let end = if live_status(node, state) == St::Running {
            state.ms
        } else {
            at + if hit.yes { HOLD * 1000. } else { 0. }
        };
        return Some(from + end);
    }
    if node.st == St::Running || node.st == St::Waiting || node.to_m.is_none() {
        return Some(from + state.ms);
    }
    Some((node.from_m as f32 - node.to_m.unwrap_or(node.from_m) as f32) * 60_000.)
}
fn desc_count(node: &Node) -> usize {
    node.kids.iter().map(|kid| 1 + desc_count(kid)).sum()
}
fn hang_h(node: &Node, card_h: f32) -> f32 {
    if node.kids.is_empty() {
        card_h
    } else {
        card_h + VGAP + stack_h(node.kids, card_h)
    }
}
fn stack_h(kids: &[Node], card_h: f32) -> f32 {
    let n = kids.len() as f32;
    kids.iter().map(|kid| hang_h(kid, card_h)).sum::<f32>() + (n - 1.).max(0.) * VGAP
}
fn tree_h(root: &Node, card_h: f32) -> f32 {
    if root.kids.is_empty() {
        0.
    } else {
        stack_h(root.kids, card_h)
    }
}
fn list_h(card_h: f32) -> f32 {
    ROOTS.len() as f32 * card_h + (ROOTS.len() - 1) as f32 * LIST_GAP
}
fn target_margin(which: Option<usize>, card_h: f32) -> f32 {
    let Some(i) = which else { return 0. };
    let side = tree_h(&ROOTS[i], card_h);
    let list = list_h(card_h);
    let center = i as f32 * (card_h + LIST_GAP) + card_h / 2.;
    (center - side / 2.).clamp(0., (list - side).max(0.))
}
fn slide_margin(state: &AgentFleetState, card_h: f32) -> f32 {
    let to = target_margin(state.shown, card_h);
    if state.leaving || state.prev == state.shown {
        return to;
    }
    let from = target_margin(state.prev, card_h);
    let t = ((state.ms - state.phase_ms) / DRAW).clamp(0., 1.);
    from + (to - from) * ease(t)
}
fn bez(t: f32, a: f32, b: f32) -> f32 {
    let u = 1. - t;
    3. * u * u * t * a + 3. * u * t * t * b + t * t * t
}
fn ease(x: f32) -> f32 {
    if x <= 0. {
        return 0.;
    }
    if x >= 1. {
        return 1.;
    }
    let mut lo = 0.;
    let mut hi = 1.;
    for _ in 0..10 {
        let mid = (lo + hi) * 0.5;
        if bez(mid, 0.32, 0.24) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    bez((lo + hi) * 0.5, 0.72, 1.)
}
fn link_p(state: &AgentFleetState, enter: f32, leave: f32) -> f32 {
    let e = state.ms - state.phase_ms;
    if state.leaving {
        let x = (e - leave) / LEAVE;
        if x <= 0. {
            1.
        } else {
            1. - ease(x.min(1.))
        }
    } else {
        let x = (e - enter) / DRAW;
        if x <= 0. {
            0.
        } else {
            ease(x.min(1.))
        }
    }
}
fn dot_a(state: &AgentFleetState) -> f32 {
    let e = state.ms - state.phase_ms;
    if state.leaving {
        let x = (e - (state.leave_for - LEAVE).max(0.)) / LEAVE;
        if x <= 0. {
            1.
        } else {
            1. - ease(x.min(1.))
        }
    } else {
        ease((e / 200.).min(1.))
    }
}
fn money(n: f32) -> String {
    if n < 0. {
        return format!("-{}", money(-n));
    }
    if n > 0. && n < 0.005 {
        return "<$0.01".into();
    }
    if n < 10. {
        format!("${n:.2}")
    } else {
        format!("${}", n.round() as i64)
    }
}
fn clock(ms: f32) -> String {
    let t = (ms / 1000.).round().max(0.) as i32;
    if t < 60 {
        return format!("{t}s");
    }
    let m = t / 60;
    if m < 60 {
        return format!("{m}m {:02}s", t % 60);
    }
    let h = m / 60;
    if h < 24 {
        format!("{h}h {:02}m", m % 60)
    } else {
        format!("{}d {}h", h / 24, h % 24)
    }
}
fn label_of(st: St) -> &'static str {
    match st {
        St::Queued => "Queued",
        St::Running => "Running",
        St::Waiting => "Needs you",
        St::Done => "Done",
        St::Failed => "Failed",
        St::Stopped => "Stopped",
    }
}
struct Seg {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    top: f32,
    wide: bool,
    muted: bool,
    p: f32,
}
struct Dot {
    x: f32,
    y: f32,
    muted: bool,
    a: f32,
}
fn connectors(state: &AgentFleetState, card_h: f32, main_w: f32, anchor: f32) -> (Vec<Seg>, Vec<Dot>) {
    let mut segs = Vec::new();
    let mut dots = Vec::new();
    let Some(si) = state.shown else {
        return (segs, dots);
    };
    let root = &ROOTS[si];
    if root.kids.is_empty() {
        return (segs, dots);
    }
    let margin = slide_margin(state, card_h);
    let ax = main_w;
    let ay = si as f32 * (card_h + LIST_GAP) + card_h / 2.;
    let mut idx = 0usize;
    walk(
        root.kids,
        main_w + COL_GAP,
        margin,
        ax,
        ay,
        true,
        &mut idx,
        desc_count(root),
        state,
        card_h,
        anchor,
        &mut segs,
        &mut dots,
    );
    (segs, dots)
}
fn walk(
    kids: &[Node],
    x: f32,
    mut y: f32,
    ax: f32,
    ay: f32,
    wide: bool,
    idx: &mut usize,
    n: usize,
    state: &AgentFleetState,
    card_h: f32,
    anchor: f32,
    segs: &mut Vec<Seg>,
    dots: &mut Vec<Dot>,
) {
    let mut live = false;
    for (i, kid) in kids.iter().enumerate() {
        if i > 0 {
            y += VGAP;
        }
        let st = live_status(kid, state);
        if !quiet(st) {
            live = true;
        }
        let ord = *idx;
        *idx += 1;
        let enter = (ord.min(8) as f32) * STAGGER;
        let leave = (n.saturating_sub(1).saturating_sub(ord).min(8) as f32) * STAGGER;
        segs.push(Seg {
            x0: ax,
            y0: ay,
            x1: x,
            y1: y + anchor,
            top: y,
            wide,
            muted: quiet(st),
            p: link_p(state, enter, leave),
        });
        if !kid.kids.is_empty() {
            walk(
                kid.kids,
                x + INDENT,
                y + card_h + VGAP,
                x + anchor,
                y + card_h,
                false,
                idx,
                n,
                state,
                card_h,
                anchor,
                segs,
                dots,
            );
        }
        y += hang_h(kid, card_h);
    }
    dots.push(Dot {
        x: ax,
        y: ay,
        muted: !live,
        a: dot_a(state),
    });
}
fn place<'a>(
    kids: &'a [Node],
    id: &str,
    x: f32,
    mut y: f32,
    card_h: f32,
) -> Option<(&'a Node, f32, f32)> {
    for (i, kid) in kids.iter().enumerate() {
        if i > 0 {
            y += VGAP;
        }
        if kid.id == id {
            return Some((kid, x, y));
        }
        if !kid.kids.is_empty() {
            if let Some(found) = place(kid.kids, id, x + INDENT, y + card_h + VGAP, card_h) {
                return Some(found);
            }
        }
        y += hang_h(kid, card_h);
    }
    None
}
struct Map {
    ox: f32,
    oy: f32,
    s: f32,
}
impl Map {
    fn new(bounds: Bounds<Pixels>, vb: f32) -> Self {
        Self {
            ox: bounds.origin.x.as_f32(),
            oy: bounds.origin.y.as_f32(),
            s: bounds.size.width.as_f32() / vb.max(0.001),
        }
    }
    fn p(&self, x: f32, y: f32) -> Point<Pixels> {
        point(px(self.ox + x * self.s), px(self.oy + y * self.s))
    }
    fn r(&self, v: f32) -> f32 {
        v * self.s
    }
}
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn arc_span(path: &mut PathBuilder, c: Point<Pixels>, r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    if r <= 0. || sweep.abs() < 0.01 {
        return;
    }
    let steps = ((sweep.abs() / FRAC_PI_2).ceil() as i32).clamp(1, 8);
    let da = sweep / steps as f32;
    path.move_to(point(c.x + px(r * a0.cos()), c.y + px(r * a0.sin())));
    let mut a = a0;
    for _ in 0..steps {
        let a2 = a + da;
        path.arc_to(
            point(px(r), px(r)),
            px(0.),
            da.abs() > FRAC_PI_2,
            da > 0.,
            point(c.x + px(r * a2.cos()), c.y + px(r * a2.sin())),
        );
        a = a2;
    }
}
fn disc(window: &mut Window, c: Point<Pixels>, r: f32, color: Hsla) {
    if r <= 0.2 {
        return;
    }
    let mut path = PathBuilder::fill();
    arc_span(&mut path, c, r, 0., TAU - 0.02);
    path.close();
    paint(path, color, window);
}
fn paint_spark(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let m = Map::new(bounds, 14.);
    let mut path = PathBuilder::fill();
    path.move_to(m.p(7., 1.2));
    path.cubic_bezier_to(m.p(11.8, 6.), m.p(7.4, 4.1), m.p(8.9, 5.6));
    path.cubic_bezier_to(m.p(7., 10.8), m.p(8.9, 6.4), m.p(7.4, 7.9));
    path.cubic_bezier_to(m.p(2.2, 6.), m.p(6.6, 7.9), m.p(5.1, 6.4));
    path.cubic_bezier_to(m.p(7., 1.2), m.p(5.1, 5.6), m.p(6.6, 4.1));
    path.close();
    paint(path, color, window);
    disc(window, m.p(11.6, 11.4), m.r(1.1), color.opacity(0.55));
}
fn paint_status(st: St, ms: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let m = Map::new(bounds, 24.);
    let c = m.p(12., 12.);
    match st {
        St::Running => {
            let mut track = PathBuilder::stroke(px(m.r(2.5)));
            arc_span(&mut track, c, m.r(8.5), 0., TAU - 0.02);
            paint(track, color.opacity(0.25), window);
            let a = (ms % 900.) / 900. * TAU;
            let mut arm = PathBuilder::stroke(px(m.r(2.5)));
            arc_span(&mut arm, c, m.r(8.5), -FRAC_PI_2 + a, a);
            paint(arm, color, window);
        }
        St::Done => stroke_xy(
            window,
            &m,
            &[(5., 14.), (8.5, 17.5), (19., 6.5)],
            2.4,
            color,
        ),
        St::Failed => {
            stroke_xy(
                window,
                &m,
                &[(12., 4.), (20.4, 19.4), (3.6, 19.4), (12., 4.)],
                2.,
                color,
            );
            stroke_xy(window, &m, &[(12., 9.), (12., 13.)], 2.2, color);
            disc(window, m.p(12., 16.9), m.r(1.3), color);
        }
        St::Waiting => {
            let mut ring = PathBuilder::stroke(px(m.r(2.)));
            arc_span(&mut ring, c, m.r(10.), 0., TAU - 0.02);
            paint(ring, color, window);
            stroke_xy(
                window,
                &m,
                &[(12., 7.5), (12., 12.), (14.5, 14.5)],
                2.,
                color,
            );
        }
        St::Stopped => {
            let mut path = PathBuilder::stroke(px(m.r(2.2)));
            rounded(&mut path, m.p(6., 6.), m.r(12.), m.r(12.), m.r(2.5));
            paint(path, color, window);
        }
        St::Queued => disc(window, c, m.r(3.5), color),
    }
}
fn stroke_xy(window: &mut Window, m: &Map, pts: &[(f32, f32)], width: f32, color: Hsla) {
    let mut path = PathBuilder::stroke(px(m.r(width)));
    for (i, (x, y)) in pts.iter().enumerate() {
        if i == 0 {
            path.move_to(m.p(*x, *y));
        } else {
            path.line_to(m.p(*x, *y));
        }
    }
    paint(path, color, window);
}
fn rounded(path: &mut PathBuilder, origin: Point<Pixels>, w: f32, h: f32, r: f32) {
    let r = r.min(w / 2.).min(h / 2.).max(0.);
    let x = origin.x.as_f32();
    let y = origin.y.as_f32();
    path.move_to(point(px(x + r), px(y)));
    path.line_to(point(px(x + w - r), px(y)));
    path.arc_to(
        point(px(r), px(r)),
        px(0.),
        false,
        true,
        point(px(x + w), px(y + r)),
    );
    path.line_to(point(px(x + w), px(y + h - r)));
    path.arc_to(
        point(px(r), px(r)),
        px(0.),
        false,
        true,
        point(px(x + w - r), px(y + h)),
    );
    path.line_to(point(px(x + r), px(y + h)));
    path.arc_to(
        point(px(r), px(r)),
        px(0.),
        false,
        true,
        point(px(x), px(y + h - r)),
    );
    path.line_to(point(px(x), px(y + r)));
    path.arc_to(
        point(px(r), px(r)),
        px(0.),
        false,
        true,
        point(px(x + r), px(y)),
    );
    path.close();
}
fn paint_logo(kind: Logo, bounds: Bounds<Pixels>, window: &mut Window) {
    let m = Map::new(bounds, 24.);
    let c = m.p(12., 12.);
    let ink = hue(0x111111ff);
    match kind {
        Logo::Claude => paint_spark(bounds, hue(0xd97757ff), window),
        Logo::OpenAi => {
            for i in 0..6 {
                let a = i as f32 * TAU / 6. - FRAC_PI_2;
                disc(
                    window,
                    point(c.x + px(m.r(4.4) * a.cos()), c.y + px(m.r(4.4) * a.sin())),
                    m.r(3.2),
                    ink,
                );
            }
        }
        Logo::Gemini => {
            star(window, c, m.r(9.), hue(0x1c69ffff));
            star(
                window,
                point(c.x + px(m.r(1.2)), c.y - px(m.r(0.6))),
                m.r(5.5),
                hue(0xb04dffff),
            );
        }
        Logo::Notion => {
            stroke_xy(window, &m, &[(7., 5.), (7., 19.)], 2.4, ink);
            stroke_xy(window, &m, &[(17., 5.), (17., 19.)], 2.4, ink);
            stroke_xy(window, &m, &[(7., 5.), (17., 19.)], 2.4, ink);
        }
        Logo::GitHub => {
            disc(window, m.p(12., 13.5), m.r(7.2), hue(0x181717ff));
            disc(window, m.p(8.2, 7.2), m.r(2.5), hue(0x181717ff));
            disc(window, m.p(15.8, 7.2), m.r(2.5), hue(0x181717ff));
        }
        Logo::Slack => {
            blob(window, &m, 8., 3.5, 10., 4.2, 2., hue(0x36c5f0ff));
            blob(window, &m, 16.2, 8., 4.2, 10., 2., hue(0x2eb67dff));
            blob(window, &m, 6., 16.2, 10., 4.2, 2., hue(0xe01e5aff));
            blob(window, &m, 3.5, 6., 4.2, 10., 2., hue(0xecb22eff));
        }
        Logo::Figma => {
            for (x, y, col) in [
                (8.2, 7., 0xf24e1eff),
                (15.8, 7., 0xff7262ff),
                (8.2, 14.6, 0xa259ffff),
                (15.8, 14.6, 0x1abcfeff),
                (12., 18.2, 0x0acf83ff),
            ] {
                disc(
                    window,
                    m.p(x, y),
                    m.r(if y > 17. { 3.4 } else { 3.6 }),
                    hue(col),
                );
            }
        }
        Logo::HubSpot => {
            disc(window, c, m.r(9.), hue(0xff7a59ff));
            disc(window, m.p(12., 13.5), m.r(3.2), hue(0xffffffff));
        }
        Logo::Stripe => {
            let mut path = PathBuilder::fill();
            rounded(&mut path, m.p(2., 4.), m.r(20.), m.r(16.), m.r(3.5));
            paint(path, hue(0x635bffff), window);
            let mut s = PathBuilder::stroke(px(m.r(1.7)));
            s.move_to(m.p(15.2, 8.2));
            s.cubic_bezier_to(m.p(9., 9.2), m.p(15., 6.4), m.p(9.4, 6.6));
            s.cubic_bezier_to(m.p(15.4, 16.4), m.p(8.6, 12.), m.p(15.2, 12.2));
            paint(s, hue(0xffffffff), window);
        }
    }
}
fn blob(window: &mut Window, m: &Map, x: f32, y: f32, w: f32, h: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    rounded(&mut path, m.p(x, y), m.r(w), m.r(h), m.r(r));
    paint(path, color, window);
}
fn star(window: &mut Window, c: Point<Pixels>, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    for i in 0..8 {
        let a = -FRAC_PI_2 + i as f32 * TAU / 8.;
        let rad = if i % 2 == 0 { r } else { r * 0.38 };
        let p = point(c.x + px(rad * a.cos()), c.y + px(rad * a.sin()));
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close();
    paint(path, color, window);
}
enum Cmd {
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
}
fn paint_seg(window: &mut Window, origin: Point<Pixels>, seg: &Seg, color: Hsla, width: f32) {
    if seg.p < 0.02 {
        return;
    }
    let cmds = seg_cmds(seg);
    let len = path_len(seg.x0, seg.y0, &cmds).max(1.);
    let mut path = if seg.p < 0.98 {
        PathBuilder::stroke(px(width)).dash_array(&[px(len * seg.p), px(len)])
    } else {
        PathBuilder::stroke(px(width))
    };
    let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    path.move_to(at(seg.x0, seg.y0));
    let mut x = seg.x0;
    let mut y = seg.y0;
    for cmd in &cmds {
        match *cmd {
            Cmd::Line(x1, y1) => {
                path.line_to(at(x1, y1));
                x = x1;
                y = y1;
            }
            Cmd::Quad(x1, y1, cx, cy) => {
                path.curve_to(at(x1, y1), at(cx, cy));
                x = x1;
                y = y1;
            }
        }
    }
    let _ = (x, y);
    paint(path, color, window);
}
fn seg_cmds(seg: &Seg) -> Vec<Cmd> {
    let mut cmds = Vec::new();
    if seg.wide {
        let dy = seg.y1 - seg.y0;
        if dy.abs() < 1. {
            cmds.push(Cmd::Line(seg.x1, seg.y0));
            return cmds;
        }
        let mid = (seg.x0 + (seg.x1 - seg.x0) / 2.).round();
        let rad = 8_f32
            .min(dy.abs() / 2.)
            .min((seg.x1 - seg.x0).abs() / 4.)
            .max(0.);
        let s = dy.signum();
        cmds.push(Cmd::Line(mid - rad, seg.y0));
        cmds.push(Cmd::Quad(mid, seg.y0 + s * rad, mid, seg.y0));
        cmds.push(Cmd::Line(mid, seg.y1 - s * rad));
        cmds.push(Cmd::Quad(mid + rad, seg.y1, mid, seg.y1));
        cmds.push(Cmd::Line(seg.x1, seg.y1));
    } else if seg.x1 - seg.x0 < 2. {
        cmds.push(Cmd::Line(seg.x0, seg.top));
    } else {
        let rad = 8_f32
            .min((seg.x1 - seg.x0) / 2.)
            .min((seg.y1 - seg.y0).abs() / 2.)
            .max(0.);
        cmds.push(Cmd::Line(seg.x0, seg.y1 - rad));
        cmds.push(Cmd::Quad(seg.x0 + rad, seg.y1, seg.x0, seg.y1));
        cmds.push(Cmd::Line(seg.x1, seg.y1));
    }
    cmds
}
fn path_len(x0: f32, y0: f32, cmds: &[Cmd]) -> f32 {
    let mut len = 0.;
    let mut x = x0;
    let mut y = y0;
    for cmd in cmds {
        match *cmd {
            Cmd::Line(x1, y1) => {
                len += (x1 - x).hypot(y1 - y);
                x = x1;
                y = y1;
            }
            Cmd::Quad(x1, y1, cx, cy) => {
                len += qlen(x, y, cx, cy, x1, y1);
                x = x1;
                y = y1;
            }
        }
    }
    len
}
fn qlen(x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) -> f32 {
    0.5 * ((x1 - x0).hypot(y1 - y0) + (cx - x0).hypot(cy - y0) + (x1 - cx).hypot(y1 - cy))
}
fn paint_dot(
    window: &mut Window,
    origin: Point<Pixels>,
    dot: &Dot,
    fill: Hsla,
    hot: Hsla,
    muted: Hsla,
    width: f32,
) {
    if dot.a < 0.02 {
        return;
    }
    let c = point(origin.x + px(dot.x), origin.y + px(dot.y));
    disc(window, c, 3.25, fill.opacity(dot.a));
    let mut path = PathBuilder::stroke(px(width));
    arc_span(&mut path, c, 3.25, 0., TAU - 0.02);
    paint(
        path,
        (if dot.muted { muted } else { hot }).opacity(dot.a),
        window,
    );
}
fn shade(y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), color)
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}
struct Skin {
    default: bool,
    card: Hsla,
    tray: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    chip: Hsla,
    accent: Hsla,
    link: Hsla,
    link_muted: Hsla,
    brand_bg: Hsla,
    brand_fg: Hsla,
    ok_bg: Hsla,
    ok_fg: Hsla,
    warn_bg: Hsla,
    warn_fg: Hsla,
    danger_bg: Hsla,
    danger_fg: Hsla,
    well: Hsla,
    solid: Hsla,
    on_solid: Hsla,
    shine: Hsla,
    line: Hsla,
    main_w: f32,
    card_w: f32,
    card_h: f32,
    anchor: f32,
    width: f32,
    radius: f32,
    inner_r: f32,
    avatar: f32,
    avatar_r: f32,
    logo: f32,
    head_h: f32,
    name: f32,
    name_lh: f32,
    model: f32,
    model_lh: f32,
    task: f32,
    task_h: f32,
    foot_h: f32,
    foot_pl: f32,
    foot_pr: f32,
    meta_pr: f32,
    status_h: f32,
    status_r: f32,
    status_pl: f32,
    status_pr: f32,
    status_gap: f32,
    weight: FontWeight,
    font: f32,
    say: f32,
    cost: f32,
    sum: f32,
    sum_lh: f32,
    sum_gap: f32,
    bar_mb: f32,
    bar_mx: f32,
    tool: f32,
    tool_r: f32,
    tool_icon: f32,
    tool_ml: f32,
    link_w: f32,
    pop_w: f32,
    pop_r: f32,
    btn_h: f32,
    btn_r: f32,
    btn_px: f32,
    btn_font: f32,
    step_h: f32,
    step_r: f32,
    step_px: f32,
    step_font: f32,
    end: f32,
    well_p: f32,
    well_r: f32,
    ask_font: f32,
    shadow: Vec<BoxShadow>,
    hover: Vec<BoxShadow>,
    pop_shadow: Vec<BoxShadow>,
    tool_shadow: Vec<BoxShadow>,
}
fn skin(look: Look) -> Skin {
    let d = look == Look::Default;
    let line = if d { hue(0xecececff) } else { hue(0x0000000f) };
    let ink = if d { hue(0x171717ff) } else { hue(0x000000e0) };
    let card = hue(0xffffffff);
    let edge = vec![shade(0., 0., 1., line), shade(1., 2., 0., hue(0x0000000a))];
    let clean = vec![
        shade(0., 0., 0.5, hue(0x0000000f)),
        shade(1., 1., -1., hue(0x0000001a)),
        shade(1., 2., 0., hue(0x0000000d)),
    ];
    Skin {
        default: d,
        card,
        tray: if d { hue(0xf0f0f0ff) } else { card },
        strong: if d { ink } else { hue(0x000000ff) },
        ink,
        text: if d { hue(0x6b6b6bff) } else { hue(0x0000009c) },
        muted: if d { hue(0x8a8a8aff) } else { hue(0x00000073) },
        faint: if d { hue(0xb8b8b8ff) } else { hue(0x00000045) },
        chip: if d { hue(0xf5f5f5ff) } else { hue(0x0000000f) },
        accent: if d { hue(0x4fb0feff) } else { hue(0x0060e2c3) },
        link: hue(0x83c7feff),
        link_muted: if d { hue(0xd6d6d6ff) } else { hue(0x0000001f) },
        brand_bg: if d { hue(0xeaf1ffff) } else { hue(0x008ff519) },
        brand_fg: if d { hue(0x2456d6ff) } else { hue(0x006dcbf2) },
        ok_bg: if d { hue(0xe6f6edff) } else { hue(0x00a43319) },
        ok_fg: if d { hue(0x1e8a4fff) } else { hue(0x007d2ee0) },
        warn_bg: if d { hue(0xfff1e0ff) } else { hue(0xff9c0029) },
        warn_fg: hue(0xb25e00ff),
        danger_bg: if d { hue(0xfdeceaff) } else { hue(0xf52b0018) },
        danger_fg: if d { hue(0xc4320aff) } else { hue(0xd72400da) },
        well: if d { hue(0xf5f5f5ff) } else { hue(0x00000009) },
        solid: if d { ink } else { hue(0x000000e0) },
        on_solid: if d { card } else { hue(0xfcfcfcff) },
        shine: if d { hue(0xc4c4c4ff) } else { hue(0x00000038) },
        line,
        main_w: if d { 300. } else { 288. },
        card_w: if d { 252. } else { 240. },
        card_h: if d { 112. } else { 96. },
        anchor: if d { 26. } else { 21. },
        width: if d { 640. } else { 616. },
        radius: if d { 16. } else { 10. },
        inner_r: if d { 12. } else { 8. },
        avatar: if d { 24. } else { 22. },
        avatar_r: if d { 8. } else { 6. },
        logo: if d { 14. } else { 13. },
        head_h: if d { 32. } else { 30. },
        name: if d { 13. } else { 13. },
        name_lh: if d { 17. } else { 16. },
        model: if d { 11.5 } else { 11. },
        model_lh: if d { 15. } else { 14. },
        task: if d { 12.5 } else { 12. },
        task_h: if d { 17. } else { 16. },
        foot_h: if d { 30. } else { 20. },
        foot_pl: if d { 8. } else { 0. },
        foot_pr: if d { 6. } else { 0. },
        meta_pr: if d { 4. } else { 0. },
        status_h: if d { 20. } else { 18. },
        status_r: if d { 999. } else { 4. },
        status_pl: if d { 5. } else { 4. },
        status_pr: if d { 7. } else { 6. },
        status_gap: if d { 3. } else { 4. },
        weight: if d {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        },
        font: if d { 14. } else { 13. },
        say: if d { 12. } else { 11. },
        cost: if d { 12. } else { 11. },
        sum: if d { 12.5 } else { 12. },
        sum_lh: if d { 18. } else { 16. },
        sum_gap: if d { 12. } else { 10. },
        bar_mb: if d { 18. } else { 16. },
        bar_mx: if d { 4. } else { 0. },
        tool: if d { 17. } else { 16. },
        tool_r: if d { 5. } else { 4. },
        tool_icon: 10.,
        tool_ml: if d { -5. } else { -4. },
        link_w: if d { 1.75 } else { 1.5 },
        pop_w: if d { 320. } else { 312. },
        pop_r: if d { 16. } else { 10. },
        btn_h: if d { 22. } else { 20. },
        btn_r: if d { 999. } else { 5. },
        btn_px: if d { 9. } else { 8. },
        btn_font: if d { 12. } else { 11. },
        step_h: if d { 30. } else { 28. },
        step_r: if d { 9. } else { 5. },
        step_px: if d { 7. } else { 6. },
        step_font: if d { 12.5 } else { 12. },
        end: if d { 12. } else { 11. },
        well_p: if d { 3. } else { 2. },
        well_r: if d { 12. } else { 7. },
        ask_font: if d { 12.5 } else { 12. },
        shadow: if d { edge.clone() } else { clean.clone() },
        hover: if d {
            vec![
                shade(0., 0., 1., hue(0xe0e0e0ff)),
                shade(4., 12., -4., hue(0x0000001a)),
            ]
        } else {
            vec![
                shade(0., 0., 0.5, hue(0x0000001a)),
                shade(2., 6., -2., hue(0x0000001f)),
            ]
        },
        pop_shadow: if d {
            vec![
                shade(0., 0., 1., line),
                shade(16., 32., -12., hue(0x00000033)),
            ]
        } else {
            vec![
                shade(0., 0., 0.5, hue(0x00000014)),
                shade(12., 28., -10., hue(0x0000002e)),
                shade(1., 2., 0., hue(0x0000000d)),
            ]
        },
        tool_shadow: if d {
            vec![shade(0., 0., 1., line), shade(1., 2., 0., hue(0x0000000f))]
        } else {
            clean
        },
    }
}
fn tone(st: St, sk: &Skin) -> (Hsla, Hsla) {
    match st {
        St::Running => (sk.brand_bg, sk.brand_fg),
        St::Waiting => (sk.warn_bg, sk.warn_fg),
        St::Done => (sk.ok_bg, sk.ok_fg),
        St::Failed => (sk.danger_bg, sk.danger_fg),
        St::Queued | St::Stopped => (sk.chip, sk.text),
    }
}
fn shine_color(base: Hsla, t: f32) -> Hsla {
    let w = (t * TAU).sin().abs();
    Hsla {
        h: base.h,
        s: base.s * (1. - 0.35 * w),
        l: base.l + (0.78 - base.l).max(0.) * 0.65 * w,
        a: base.a,
    }
}
fn icon(kind: Logo, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_logo(kind, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}
fn spark_el(color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_spark(bounds, color, window),
    )
    .size(px(14.))
    .into_any_element()
}
fn status_icon(st: St, ms: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_status(st, ms, color, bounds, window),
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}
fn ring_el(frac: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let m = Map::new(bounds, 12.);
            let c = m.p(6., 6.);
            let mut edge = PathBuilder::stroke(px(m.r(1.5)));
            arc_span(&mut edge, c, m.r(5.25), 0., TAU - 0.02);
            paint(edge, color, window);
            if frac > 0.01 {
                let mut pie = PathBuilder::stroke(px(m.r(3.5)));
                let a0 = -FRAC_PI_2;
                arc_span(&mut pie, c, m.r(1.75), a0, a0 + frac.min(0.999) * TAU);
                paint(pie, color, window);
            }
        },
    )
    .size(px(10.))
    .flex_shrink_0()
    .into_any_element()
}
fn clip(text: &str, size: f32, lh: f32, color: Hsla, weight: FontWeight) -> AnyElement {
    div()
        .h(px(lh))
        .min_w_0()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(lh))
        .text_color(color)
        .font_weight(weight)
        .child(text.to_string())
        .into_any_element()
}
fn live_text(
    text: String,
    id: String,
    color: Hsla,
    size: f32,
    lh: f32,
    weight: FontWeight,
) -> AnyElement {
    div()
        .h(px(lh))
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(weight)
        .whitespace_nowrap()
        .child(text)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(1100)).repeat(),
            move |el, t| el.text_color(shine_color(color, t)),
        )
        .into_any_element()
}
fn plain_text(text: String, color: Hsla, size: f32, lh: f32, weight: FontWeight) -> AnyElement {
    div()
        .h(px(lh))
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(weight)
        .whitespace_nowrap()
        .text_color(color)
        .child(text)
        .into_any_element()
}
fn amount(text: String, id: String, live: bool, sk: &Skin, size: f32, lh: f32) -> AnyElement {
    if live {
        live_text(text, id, sk.ink, size, lh, sk.weight)
    } else {
        plain_text(text, sk.ink, size, lh, sk.weight)
    }
}
fn chip(st: St, ms: f32, sk: &Skin) -> AnyElement {
    let (bg, fg) = tone(st, sk);
    div()
        .h(px(sk.status_h))
        .pl(px(sk.status_pl))
        .pr(px(sk.status_pr))
        .rounded(px(sk.status_r))
        .bg(bg)
        .flex()
        .items_center()
        .gap(px(sk.status_gap))
        .flex_shrink_0()
        .self_start()
        .text_size(px(11.))
        .line_height(px(sk.status_h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(status_icon(st, ms, fg))
        .child(label_of(st))
        .into_any_element()
}
fn avatar(kind: Logo, sk: &Skin) -> AnyElement {
    div()
        .size(px(sk.avatar))
        .rounded(px(sk.avatar_r))
        .bg(sk.card)
        .shadow(sk.tool_shadow.clone())
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(icon(kind, sk.logo))
        .into_any_element()
}
fn tools(list: &[Logo], fade: f32, sk: &Skin) -> AnyElement {
    let mut row = div().flex().items_center().flex_shrink_0();
    for (i, kind) in list.iter().enumerate() {
        let mut tile = div()
            .size(px(sk.tool))
            .rounded(px(sk.tool_r))
            .bg(sk.card)
            .shadow(sk.tool_shadow.clone())
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0();
        if i > 0 {
            tile = tile.ml(px(sk.tool_ml));
        }
        if fade < 1. {
            tile = tile.opacity(fade);
        }
        row = row.child(tile.child(icon(*kind, sk.tool_icon)));
    }
    row.into_any_element()
}
fn head(node: &Node, st: St, sk: &Skin, state: &AgentFleetState) -> AnyElement {
    div()
        .h(px(sk.head_h))
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .child(avatar(node.face, sk))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .child(clip(node.name, sk.name, sk.name_lh, sk.strong, sk.weight))
                .child(clip(
                    node.model,
                    sk.model,
                    sk.model_lh,
                    sk.muted,
                    FontWeight::NORMAL,
                )),
        )
        .child(chip(st, state.ms, sk))
        .into_any_element()
}
fn task_line(node: &Node, fade: f32, sk: &Skin) -> AnyElement {
    div()
        .h(px(sk.task_h))
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .child(tools(node.tools, fade, sk))
        .child(div().flex_1().min_w_0().child(clip(
            node.task,
            sk.task,
            sk.task_h,
            sk.text,
            FontWeight::NORMAL,
        )))
        .into_any_element()
}
fn cost_line(node: &Node, sk: &Skin, state: &AgentFleetState) -> AnyElement {
    let live = any_running(node, state);
    let mut row = div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .min_w_0()
        .child(amount(
            money(tree_cost(node, state)),
            format!("agf-cost-{}", node.id),
            live,
            sk,
            sk.cost,
            16.,
        ));
    if let Some(ms) = duration_ms(node, state) {
        row = row.child(
            div()
                .h(px(16.))
                .text_size(px(sk.cost))
                .line_height(px(16.))
                .text_color(sk.muted)
                .whitespace_nowrap()
                .child(format!(" · {}", clock(ms))),
        );
    }
    row.into_any_element()
}
fn say_of(node: &Node, state: &AgentFleetState) -> (String, f32) {
    let mut all = Vec::new();
    fn collect<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
        for kid in node.kids {
            out.push(kid);
            collect(kid, out);
        }
    }
    collect(node, &mut all);
    if all.is_empty() {
        return ("No sub-agents".into(), 0.);
    }
    let mut w = 0;
    let mut f = 0;
    let mut r = 0;
    let mut d = 0;
    let mut s = 0;
    for kid in &all {
        match live_status(kid, state) {
            St::Waiting => w += 1,
            St::Failed => f += 1,
            St::Running => r += 1,
            St::Done => d += 1,
            St::Stopped => s += 1,
            _ => {}
        }
    }
    let n = all.len();
    let text = if w > 0 {
        format!("{w} needs you")
    } else if f > 0 {
        format!("{f} failed")
    } else if r > 0 {
        format!("{r}/{n} running")
    } else if d == n {
        if n == 1 {
            "Done".into()
        } else {
            format!("All {n} done")
        }
    } else if n == 1 {
        "1 sub-agent".into()
    } else {
        format!("{n} sub-agents")
    };
    (text, (d + f + s) as f32 / n as f32)
}
fn say_line(node: &Node, sk: &Skin, state: &AgentFleetState) -> AnyElement {
    let (text, frac) = say_of(node, state);
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(5.))
        .min_w_0()
        .h(px(16.))
        .text_size(px(sk.say))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.muted);
    if !node.kids.is_empty() {
        row = row.child(ring_el(frac, sk.muted));
    }
    row.child(
        div()
            .h(px(16.))
            .min_w_0()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .line_height(px(16.))
            .child(text),
    )
    .into_any_element()
}
fn fade(el: AnyElement, quiet: bool) -> AnyElement {
    if quiet {
        div().opacity(0.6).w_full().child(el).into_any_element()
    } else {
        el
    }
}
fn shell(
    head: AnyElement,
    task: AnyElement,
    foot: AnyElement,
    quiet: bool,
    hot: bool,
    sub: bool,
    sk: &Skin,
) -> AnyElement {
    let lift = sk.hover.clone();
    let shadow = if hot { lift.clone() } else { sk.shadow.clone() };
    if sk.default {
        let inner = div()
            .rounded(px(sk.inner_r))
            .bg(sk.card)
            .shadow(shadow)
            .hover(move |el| el.shadow(lift))
            .pt(px(9.))
            .px(px(10.))
            .pb(px(10.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(head)
            .child(task);
        let inner = if quiet {
            div().opacity(0.6).child(inner).into_any_element()
        } else {
            inner.into_any_element()
        };
        let foot = if quiet {
            div().opacity(0.6).child(foot).into_any_element()
        } else {
            foot
        };
        div()
            .p(px(4.))
            .h(px(sk.card_h))
            .rounded(px(sk.radius))
            .bg(sk.tray)
            .child(inner)
            .child(foot)
            .into_any_element()
    } else {
        div()
            .h(px(sk.card_h))
            .pt(px(10.))
            .px(px(10.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .rounded(px(if sub { sk.radius - 2. } else { sk.radius }))
            .bg(sk.card)
            .shadow(shadow)
            .hover(move |el| el.shadow(lift))
            .child(fade(head, quiet))
            .child(fade(task, quiet))
            .child(fade(foot, quiet))
            .into_any_element()
    }
}
fn main_card(
    i: usize,
    node: &Node,
    sk: &Skin,
    state: &AgentFleetState,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let st = live_status(node, state);
    let visual = shell(
        head(node, st, sk, state),
        task_line(node, 1., sk),
        div()
            .h(px(sk.foot_h))
            .pl(px(sk.foot_pl))
            .pr(px(sk.foot_pr))
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w_0()
            .child(div().flex_1().min_w_0().child(say_line(node, sk, state)))
            .child(cost_line(node, sk, state))
            .into_any_element(),
        false,
        false,
        false,
        sk,
    );
    let dim = state.open.is_some() && state.open != Some(i);
    let mut el = div()
        .id(format!("agf-main-{}", node.id))
        .w(px(sk.main_w))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.agent_fleet.pick(i);
            cx.notify();
        }))
        .child(visual);
    if dim {
        el = el.opacity(0.5).hover(|card| card.opacity(0.85));
    }
    el.into_any_element()
}
fn sub_card(
    node: &Node,
    index: usize,
    total: usize,
    sk: &Skin,
    state: &AgentFleetState,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let st = live_status(node, state);
    let quiet_card = quiet(st);
    let popped = state.pop == Some(node.id) && !state.leaving;
    let waiting = st == St::Waiting || st == St::Failed;
    let id = node.id;
    let action = if waiting {
        pill(
            if st == St::Waiting {
                "answer"
            } else {
                "resolve"
            },
            if st == St::Waiting {
                "Answer"
            } else {
                "Resolve"
            },
            false,
            0,
            id,
            sk,
            cx,
        )
    } else if node.steps.is_empty() {
        div().into_any_element()
    } else {
        let n = node.steps.len();
        div()
            .h(px(16.))
            .text_size(px(sk.say))
            .line_height(px(16.))
            .text_color(sk.muted)
            .pr(px(if sk.default { 4. } else { 0. }))
            .child(if n == 1 {
                "1 task".to_string()
            } else {
                format!("{n} tasks")
            })
            .into_any_element()
    };
    let visual = shell(
        head(node, st, sk, state),
        task_line(node, 1., sk),
        div()
            .h(px(sk.foot_h))
            .pl(px(sk.foot_pl))
            .pr(px(sk.meta_pr))
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w_0()
            .child(cost_line(node, sk, state))
            .child(div().flex_1())
            .child(action)
            .into_any_element(),
        quiet_card,
        popped,
        true,
        sk,
    );
    let enter = (index.min(8) as f32) * STAGGER + RISE_LAG;
    let leave = (total.saturating_sub(1).saturating_sub(index).min(8) as f32) * STAGGER;
    let eid = if state.leaving {
        format!("agf-out-{}-{}", id, state.epoch)
    } else {
        format!("agf-in-{}-{}", id, state.epoch)
    };
    let el = div()
        .id(eid.clone())
        .w(px(sk.card_w))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.agent_fleet.toggle_pop(id);
            cx.notify();
        }))
        .child(visual);
    if state.leaving {
        let total_ms = leave + LEAVE;
        el.with_animation(
            eid,
            Animation::new(Duration::from_millis(total_ms as u64)),
            move |el, t| {
                let x = t * total_ms - leave;
                let p = if x <= 0. {
                    0.
                } else {
                    ease((x / LEAVE).min(1.))
                };
                el.opacity(1. - p)
            },
        )
        .into_any_element()
    } else {
        let total_ms = enter + RISE;
        el.with_animation(
            eid,
            Animation::new(Duration::from_millis(total_ms as u64)),
            move |el, t| {
                let x = t * total_ms - enter;
                let p = if x <= 0. {
                    0.
                } else {
                    ease((x / RISE).min(1.))
                };
                el.opacity(p)
            },
        )
        .into_any_element()
    }
}
fn hang(
    node: &Node,
    order: &mut usize,
    total: usize,
    sk: &Skin,
    state: &AgentFleetState,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let index = *order;
    *order += 1;
    let card = sub_card(node, index, total, sk, state, cx);
    if node.kids.is_empty() {
        return card;
    }
    let mut below = div()
        .ml(px(INDENT))
        .flex()
        .flex_col()
        .gap(px(VGAP))
        .items_start();
    for kid in node.kids {
        below = below.child(hang(kid, order, total, sk, state, cx));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(VGAP))
        .items_start()
        .child(card)
        .child(below)
        .into_any_element()
}
fn pill(
    key: &str,
    text: &'static str,
    primary: bool,
    act: u8,
    id: &'static str,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let base = div()
        .id(format!("agf-{key}-{id}"))
        .h(px(sk.btn_h))
        .px(px(sk.btn_px))
        .rounded(px(sk.btn_r))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(px(sk.btn_font))
        .line_height(px(sk.btn_h))
        .font_weight(FontWeight::MEDIUM)
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            match act {
                0 => g.agent_fleet.force_pop(id),
                1 => g.agent_fleet.resolve(id, true),
                _ => g.agent_fleet.resolve(id, false),
            }
            cx.notify();
        }));
    if primary {
        base.bg(sk.solid)
            .text_color(sk.on_solid)
            .hover(|el| el.opacity(0.88))
            .child(text)
            .into_any_element()
    } else {
        let fill = sk.chip;
        let mut el = base
            .bg(sk.card)
            .text_color(sk.ink)
            .shadow(sk.shadow.clone())
            .hover(move |el| el.bg(fill));
        if !sk.default && act == 0 {
            el = el.mr(px(-2.));
        }
        el.child(text).into_any_element()
    }
}
fn ask_block(node: &Node, st: St, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let waiting = st == St::Waiting;
    let text = if waiting {
        if node.ask.is_empty() {
            "It waits for your go-ahead."
        } else {
            node.ask
        }
    } else if node.err.is_empty() {
        "It stopped with an error."
    } else {
        node.err
    };
    let pad = if sk.default {
        (6., 8., 10.)
    } else {
        (4., 6., 8.)
    };
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .pt(px(pad.0))
        .px(px(pad.1))
        .pb(px(pad.2))
        .child(
            div()
                .text_size(px(if sk.default { 13. } else { 12. }))
                .line_height(px(if sk.default { 17. } else { 16. }))
                .font_weight(sk.weight)
                .text_color(sk.ink)
                .child(if waiting {
                    "Needs your answer"
                } else {
                    "Failed"
                }),
        )
        .child(
            div()
                .text_size(px(sk.ask_font))
                .line_height(px(if sk.default { 17. } else { 16. }))
                .text_color(sk.text)
                .whitespace_normal()
                .child(text.to_string()),
        )
        .child(
            div()
                .mt(px(6.))
                .flex()
                .justify_end()
                .gap(px(6.))
                .child(pill(
                    if waiting { "reject" } else { "dismiss" },
                    if waiting { "Reject" } else { "Dismiss" },
                    false,
                    2,
                    node.id,
                    sk,
                    cx,
                ))
                .child(pill(
                    if waiting { "approve" } else { "retry" },
                    if waiting { "Approve" } else { "Retry" },
                    true,
                    1,
                    node.id,
                    sk,
                    cx,
                )),
        )
        .into_any_element()
}
fn step_row(step: &Step, i: usize, node: &Node, sk: &Skin, state: &AgentFleetState) -> AnyElement {
    let st = step_status(step, node, state);
    let (title_c, title_w, end_c, end_w) = match st {
        St::Running | St::Waiting | St::Failed => (sk.strong, sk.weight, sk.ink, sk.weight),
        St::Queued | St::Stopped => (sk.faint, FontWeight::NORMAL, sk.faint, FontWeight::NORMAL),
        _ => (sk.text, FontWeight::NORMAL, sk.muted, FontWeight::NORMAL),
    };
    let end = match st {
        St::Done => plain_text(
            if step.took == 0 {
                "Done".into()
            } else {
                clock(step.took as f32 * 1000.)
            },
            end_c,
            sk.end,
            16.,
            end_w,
        ),
        St::Running => live_text(
            "Running".into(),
            format!("agf-run-{}-{i}", node.id),
            sk.ink,
            sk.end,
            16.,
            sk.weight,
        ),
        St::Stopped => plain_text("Skipped".into(), end_c, sk.end, 16., end_w),
        other => plain_text(label_of(other).into(), end_c, sk.end, 16., end_w),
    };
    let delay = 60. + (i.min(8) as f32) * 30.;
    let total = delay + 260.;
    div()
        .h(px(sk.step_h))
        .px(px(sk.step_px))
        .rounded(px(sk.step_r))
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .child(tools(&[step.tool], if quiet(st) { 0.5 } else { 1. }, sk))
        .child(div().flex_1().min_w_0().child(clip(
            step.title,
            sk.step_font,
            if sk.default { 17. } else { 16. },
            title_c,
            title_w,
        )))
        .child(end)
        .with_animation(
            format!("agf-step-{}-{i}-{}", node.id, state.pop_gen),
            Animation::new(Duration::from_millis(total as u64)),
            move |el, t| {
                let x = t * total - delay;
                let p = if x <= 0. {
                    0.
                } else {
                    ease((x / 260.).min(1.))
                };
                el.opacity(p).mt(px((1. - p) * -3.))
            },
        )
        .into_any_element()
}
fn steps_block(node: &Node, asked: bool, sk: &Skin, state: &AgentFleetState) -> AnyElement {
    let done = node
        .steps
        .iter()
        .filter(|step| step_status(step, node, state) == St::Done)
        .count();
    let mut rows = Vec::new();
    for (i, step) in node.steps.iter().enumerate() {
        rows.push(step_row(step, i, node, sk, state));
    }
    let mut head = div()
        .flex()
        .justify_between()
        .items_end()
        .px(px(if sk.default { 8. } else { 6. }))
        .pt(px(2.))
        .pb(px(6.));
    if asked {
        head = head
            .mt(px(2.))
            .pt(px(if sk.default { 10. } else { 8. }))
            .border_t(px(if sk.default { 1. } else { 0.5 }))
            .border_color(sk.line);
    }
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            head.child(
                div()
                    .h(px(if sk.default { 17. } else { 16. }))
                    .text_size(px(if sk.default { 13. } else { 12. }))
                    .line_height(px(if sk.default { 17. } else { 16. }))
                    .font_weight(sk.weight)
                    .text_color(sk.ink)
                    .child("Tasks"),
            )
            .child(
                div()
                    .h(px(if sk.default { 17. } else { 16. }))
                    .text_size(px(sk.end))
                    .line_height(px(if sk.default { 17. } else { 16. }))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(sk.muted)
                    .child(format!("{done}/{} done", node.steps.len())),
            ),
        )
        .child(
            div()
                .p(px(sk.well_p))
                .rounded(px(sk.well_r))
                .bg(sk.well)
                .flex()
                .flex_col()
                .children(rows),
        )
        .into_any_element()
}
fn popover(
    node: &Node,
    x: f32,
    y: f32,
    sk: &Skin,
    state: &AgentFleetState,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let st = live_status(node, state);
    let asked = st == St::Waiting || st == St::Failed;
    let eid = format!("agf-pop-{}-{}", node.id, state.pop_gen);
    let mut body = div().flex().flex_col().gap(px(2.));
    if asked {
        body = body.child(ask_block(node, st, sk, cx));
    }
    if !node.steps.is_empty() {
        body = body.child(steps_block(node, asked, sk, state));
    }
    let pop_w = sk.pop_w;
    div()
        .id(eid.clone())
        .absolute()
        .left(px(x))
        .top(px(y + sk.card_h + 6.))
        .w(px(pop_w))
        .rounded(px(sk.pop_r))
        .bg(sk.card)
        .shadow(sk.pop_shadow.clone())
        .p(px(6.))
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .child(body)
        .with_animation(
            eid,
            Animation::new(Duration::from_millis(220)),
            move |el, t| {
                let p = ease(t);
                el.opacity(p)
                    .mt(px((1. - p) * -4.))
                    .w(px(pop_w * (0.97 + 0.03 * p)))
            },
        )
        .into_any_element()
}
fn side_of(
    root: &Node,
    margin: f32,
    sk: &Skin,
    state: &AgentFleetState,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let total = desc_count(root);
    let mut order = 0usize;
    let mut tree = div().flex().flex_col().gap(px(VGAP)).items_start();
    for kid in root.kids {
        tree = tree.child(hang(kid, &mut order, total, sk, state, cx));
    }
    let mut side = div().relative().mt(px(margin)).ml(px(COL_GAP)).child(tree);
    if let Some(id) = state.pop {
        if let Some((node, x, y)) = place(root.kids, id, 0., 0., sk.card_h) {
            side = side.child(popover(node, x, y, sk, state, cx));
        }
    }
    side.into_any_element()
}
fn tally(state: &AgentFleetState) -> (usize, usize, usize, f32) {
    let mut subs = 0usize;
    let mut running = 0usize;
    let mut waiting = 0usize;
    let mut cost = 0.;
    for root in &ROOTS {
        subs += desc_count(root);
        cost += tree_cost(root, state);
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            match live_status(node, state) {
                St::Running => running += 1,
                St::Waiting => waiting += 1,
                _ => {}
            }
            stack.extend(node.kids.iter());
        }
    }
    (subs, running, waiting, cost)
}
pub(super) fn agent_fleet_view(
    state: &AgentFleetState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let (subs, running, waiting, cost) = tally(state);
    let margin = slide_margin(state, sk.card_h);
    let tree = state
        .shown
        .map(|i| tree_h(&ROOTS[i], sk.card_h))
        .unwrap_or(0.);
    let cover = list_h(sk.card_h).max(
        target_margin(state.prev, sk.card_h).max(target_margin(state.shown, sk.card_h)) + tree,
    );
    let (segs, dots) = connectors(state, sk.card_h, sk.main_w, sk.anchor);
    let link = sk.link;
    let link_muted = sk.link_muted;
    let link_w = sk.link_w;
    let fill = sk.card;
    let w = sk.width;
    let links = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            for seg in &segs {
                paint_seg(
                    window,
                    bounds.origin,
                    seg,
                    if seg.muted { link_muted } else { link },
                    link_w,
                );
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .w(px(w))
    .h(px(cover));
    let dots_el = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            for dot in &dots {
                paint_dot(window, bounds.origin, dot, fill, link, link_muted, link_w);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .w(px(w))
    .h(px(cover));
    let mut list = div()
        .w(px(sk.main_w))
        .flex()
        .flex_col()
        .gap(px(LIST_GAP))
        .flex_shrink_0();
    for (i, node) in ROOTS.iter().enumerate() {
        list = list.child(main_card(i, node, &sk, state, cx));
    }
    let row = if let Some(si) = state.shown {
        div()
            .flex()
            .items_start()
            .child(list)
            .child(side_of(&ROOTS[si], margin, &sk, state, cx))
            .into_any_element()
    } else {
        div().flex().items_start().child(list).into_any_element()
    };
    let mut sum = div()
        .ml_auto()
        .flex()
        .flex_wrap()
        .justify_end()
        .items_center()
        .gap_x(px(sk.sum_gap))
        .gap_y(px(4.))
        .text_size(px(sk.sum))
        .line_height(px(sk.sum_lh))
        .text_color(sk.muted)
        .child(format!("4 agents / {subs} sub-agents"));
    if running > 0 {
        sum = sum.child(format!("{running} running"));
    }
    if waiting > 0 {
        sum = sum.child(format!("{waiting} needs you"));
    }
    sum = sum.child(
        div()
            .min_w(px(if sk.default { 46. } else { 44. }))
            .flex()
            .justify_end()
            .child(amount(
                money(cost),
                "agf-total".into(),
                running > 0,
                &sk,
                sk.sum,
                sk.sum_lh,
            )),
    );
    div()
        .id("agent-fleet")
        .flex_shrink_0()
        .w(px(sk.width))
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(sk.text)
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_fleet.auto = false;
            if g.agent_fleet.pop.take().is_some() {
                cx.notify();
            }
        }))
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(8.))
                .mb(px(sk.bar_mb))
                .mx(px(sk.bar_mx))
                .child(
                    div()
                        .size(px(16.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .text_color(sk.accent)
                        .child(spark_el(sk.accent)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h(px(20.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(sk.font))
                        .line_height(px(20.))
                        .font_weight(sk.weight)
                        .text_color(sk.strong)
                        .child("Fleet"),
                )
                .child(sum),
        )
        .child(
            div()
                .relative()
                .w(px(sk.width))
                .pb(px(if state.pop.is_some() { 320. } else { 0. }))
                .child(links)
                .child(row)
                .child(dots_el),
        )
        .into_any_element()
}
