//! Agent State Machine preview. Gallery calls `tick` every 50ms.
//!
//! The script, copy, and timing follow the affectUI live demo. Clicks pause it.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_state_machine_draw::*;
use super::gallery::Gallery;
use crate::look::Look;

const FRAMES: [(&str, f32); 18] = [
    ("plan", 2000.),
    ("mem", 1600.),
    ("plan", 1400.),
    ("tool", 1600.),
    ("read", 1600.),
    ("plan", 1400.),
    ("delegate", 2000.),
    ("read", 1600.),
    ("plan", 1400.),
    ("ask", 3400.),
    ("tool", 1400.),
    ("tool", 1600.),
    ("read", 1600.),
    ("tests", 1800.),
    ("fix", 1800.),
    ("tests", 1600.),
    ("write", 2200.),
    ("done", 3800.),
];

const BUDGET: [f32; 10] = [
    6000., 3000., 12000., 41000., 38000., 7000., 26000., 9000., 12000., 0.,
];
const FULL: [u32; 10] = [4, 1, 3, 1, 1, 3, 2, 1, 1, 1];
const ATLAS: [bool; 9] = [false, false, false, true, false, true, true, true, true];
const LAG: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Normal,
    Waiting,
    Error,
    Final,
}

pub(super) struct Tool {
    pub(super) name: &'static str,
    pub(super) logo: Logo,
}

pub(super) struct Node {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    pub(super) kind: Kind,
    pub(super) color: u32,
    pub(super) blurb: &'static str,
    pub(super) tools: &'static [Tool],
}

const PLAN_TOOLS: [Tool; 2] = [
    Tool {
        name: "Linear – the task",
        logo: Logo::Linear,
    },
    Tool {
        name: "Notion – the runbook",
        logo: Logo::Notion,
    },
];
const MEM_TOOLS: [Tool; 1] = [Tool {
    name: "Notion – notes from past runs",
    logo: Logo::Notion,
}];
const TOOL_TOOLS: [Tool; 3] = [
    Tool {
        name: "GitHub – search_code, read_file",
        logo: Logo::GitHub,
    },
    Tool {
        name: "Linear – related issues",
        logo: Logo::Linear,
    },
    Tool {
        name: "Slack – #billing",
        logo: Logo::Slack,
    },
];
const ASK_TOOLS: [Tool; 1] = [Tool {
    name: "Slack – asks you in a DM",
    logo: Logo::Slack,
}];
const DELEGATE_TOOLS: [Tool; 2] = [
    Tool {
        name: "Scout – a sub-agent on Claude Sonnet",
        logo: Logo::Claude,
    },
    Tool {
        name: "GitHub – the repo it may read",
        logo: Logo::GitHub,
    },
];
const READ_TOOLS: [Tool; 2] = [
    Tool {
        name: "GitHub – the matches",
        logo: Logo::GitHub,
    },
    Tool {
        name: "Notion – billing rules",
        logo: Logo::Notion,
    },
];
const TEST_TOOLS: [Tool; 1] = [Tool {
    name: "GitHub Actions – the test suite",
    logo: Logo::GitHub,
}];
const FIX_TOOLS: [Tool; 2] = [
    Tool {
        name: "GitHub – the failing test",
        logo: Logo::GitHub,
    },
    Tool {
        name: "Linear – files a note",
        logo: Logo::Linear,
    },
];
const WRITE_TOOLS: [Tool; 2] = [
    Tool {
        name: "GitHub – opens the pull request",
        logo: Logo::GitHub,
    },
    Tool {
        name: "Slack – posts the summary",
        logo: Logo::Slack,
    },
];

pub(super) const STATES: [Node; 10] = [
    Node {
        id: "plan",
        label: "Planning",
        kind: Kind::Normal,
        color: 0x8b5cf6ff,
        blurb: "Works out the next step from the task and what it has found so far.",
        tools: &PLAN_TOOLS,
    },
    Node {
        id: "mem",
        label: "Recalling memory",
        kind: Kind::Normal,
        color: 0x6366f1ff,
        blurb: "Looks up what it learned the last time it touched billing.",
        tools: &MEM_TOOLS,
    },
    Node {
        id: "tool",
        label: "Calling tool",
        kind: Kind::Normal,
        color: 0x0ea5e9ff,
        blurb: "Runs search_code, read_file or the test suite – retries once on a timeout.",
        tools: &TOOL_TOOLS,
    },
    Node {
        id: "ask",
        label: "Waiting for you",
        kind: Kind::Waiting,
        color: 0xe8a200ff,
        blurb: "Needs your OK before it changes billing code.",
        tools: &ASK_TOOLS,
    },
    Node {
        id: "delegate",
        label: "Delegating",
        kind: Kind::Normal,
        color: 0xf97316ff,
        blurb: "Hands the search through old invoices to Scout and waits for its findings.",
        tools: &DELEGATE_TOOLS,
    },
    Node {
        id: "read",
        label: "Reading results",
        kind: Kind::Normal,
        color: 0x14b8a6ff,
        blurb: "Decides whether what came back is enough to go on.",
        tools: &READ_TOOLS,
    },
    Node {
        id: "tests",
        label: "Running tests",
        kind: Kind::Normal,
        color: 0x84cc16ff,
        blurb: "Runs the billing tests against the change.",
        tools: &TEST_TOOLS,
    },
    Node {
        id: "fix",
        label: "Fixing error",
        kind: Kind::Error,
        color: 0xe5484dff,
        blurb: "A test failed – reads the error and patches the change.",
        tools: &FIX_TOOLS,
    },
    Node {
        id: "write",
        label: "Writing answer",
        kind: Kind::Normal,
        color: 0xec4899ff,
        blurb: "Drafts the fix and the summary for the pull request.",
        tools: &WRITE_TOOLS,
    },
    Node {
        id: "done",
        label: "Done",
        kind: Kind::Final,
        color: 0x1fa855ff,
        blurb: "",
        tools: &[],
    },
];

pub(super) const LABEL: [&str; 16] = [
    "recall",
    "found notes",
    "needs data",
    "timeout, retry",
    "tool result",
    "not enough",
    "needs approval",
    "approved",
    "too big alone",
    "Scout reported",
    "code changed",
    "failing",
    "patched",
    "all green",
    "has the answer",
    "sent",
];
pub(super) const DETAIL: [&str; 16] = [
    "",
    "",
    "",
    "The test runner timed out after 30s – tried once more.",
    "",
    "The first search found the caller, not the rounding itself.",
    "",
    "",
    "",
    "",
    "",
    "test_invoice_totals: expected 104.99, got 105.00",
    "",
    "",
    "",
    "",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Open {
    None,
    State(u8),
    Edge(u8),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Curtain {
    Clear,
    Out,
    In,
}

pub(super) struct AgentStateMachineState {
    pub(super) auto: bool,
    frame: usize,
    into: f32,
    age: f32,
    curtain: Curtain,
    fade: f32,
    hover: Option<u8>,
    hot_count: Option<u8>,
    pub(super) open: Open,
    pub(super) open_n: u32,
    light: Option<u8>,
    light_at: f32,
    drew: [f32; 16],
    veil: f32,
}

impl AgentStateMachineState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            frame: 0,
            into: 0.,
            age: 0.,
            curtain: Curtain::Clear,
            fade: 0.,
            hover: None,
            hot_count: None,
            open: Open::None,
            open_n: 0,
            light: None,
            light_at: 0.,
            drew: [-1.; 16],
            veil: 0.,
        }
    }

    pub(super) fn tick(&mut self) {
        self.age += 50.;
        let goal = if self.hover.is_some() || matches!(self.open, Open::State(_)) {
            1.
        } else {
            0.
        };
        let step = 50. / 280.;
        if self.veil < goal {
            self.veil = (self.veil + step).min(goal);
        } else {
            self.veil = (self.veil - step).max(goal);
        }
        self.sync();
        if !self.auto {
            return;
        }
        match self.curtain {
            Curtain::Out => {
                self.fade += 50.;
                if self.fade >= 420. {
                    self.frame = 0;
                    self.into = 0.;
                    self.light = None;
                    self.curtain = Curtain::In;
                    self.fade = 0.;
                    self.sync();
                }
            }
            Curtain::In => {
                self.fade += 50.;
                if self.fade >= 400. {
                    self.curtain = Curtain::Clear;
                    self.fade = 0.;
                }
                self.advance();
            }
            Curtain::Clear => self.advance(),
        }
    }

    fn advance(&mut self) {
        self.into += 50.;
        let dur = FRAMES[self.frame].1;
        if self.into < dur {
            return;
        }
        if self.frame + 1 >= FRAMES.len() {
            self.into = dur;
            self.curtain = Curtain::Out;
            self.fade = 0.;
            return;
        }
        let from = FRAMES[self.frame].0;
        self.into -= dur;
        self.frame += 1;
        if let Some(i) = link(from, FRAMES[self.frame].0) {
            self.light = Some(i as u8);
            self.light_at = self.age;
        }
        self.sync();
    }

    fn sync(&mut self) {
        let n = counts(self.frame);
        for i in 0..16 {
            if n[i] == 0 {
                self.drew[i] = -1.;
            } else if self.drew[i] < 0. {
                self.drew[i] = self.age;
            }
        }
    }

    pub(super) fn take(&mut self) {
        self.auto = false;
        self.curtain = Curtain::Clear;
        self.fade = 0.;
    }

    fn pick_state(&mut self, id: u8) {
        self.take();
        if self.open == Open::State(id) {
            self.open = Open::None;
        } else {
            self.open_n = self.open_n.wrapping_add(1);
            self.open = Open::State(id);
        }
    }

    fn pick_edge(&mut self, id: u8) {
        self.take();
        if self.open == Open::Edge(id) {
            self.open = Open::None;
        } else {
            self.open_n = self.open_n.wrapping_add(1);
            self.open = Open::Edge(id);
        }
    }

    pub(super) fn approve(&mut self) {
        self.take();
        if FRAMES[self.frame].0 == "ask" {
            let next = self.frame + 1;
            if next < FRAMES.len() {
                let to = FRAMES[next].0;
                self.frame = next;
                self.into = 0.;
                if let Some(i) = link("ask", to) {
                    self.light = Some(i as u8);
                    self.light_at = self.age;
                }
            }
        }
        self.open = Open::None;
        self.sync();
    }

    pub(super) fn reject(&mut self) {
        self.take();
        self.frame = 0;
        self.into = 0.;
        self.light = None;
        self.open = Open::None;
        self.sync();
    }
}

fn sid(name: &str) -> usize {
    STATES.iter().position(|state| state.id == name).unwrap()
}

fn link(from: &str, to: &str) -> Option<usize> {
    let a = sid(from) as u8;
    let b = sid(to) as u8;
    LINK.iter().position(|&(from, to)| from == a && to == b)
}

fn counts(frame: usize) -> [u32; 16] {
    let mut n = [0; 16];
    for i in 1..=frame {
        if let Some(edge) = link(FRAMES[i - 1].0, FRAMES[i].0) {
            n[edge] += 1;
        }
    }
    n
}

fn visits(frame: usize) -> [u32; 10] {
    let mut n = [0; 10];
    for i in 0..=frame {
        n[sid(FRAMES[i].0)] += 1;
    }
    n
}

fn joined(a: u8, b: u8) -> bool {
    LINK.iter()
        .any(|&(from, to)| (from == a && to == b) || (from == b && to == a))
}

pub(super) fn grouped(n: u32) -> String {
    let raw = n.to_string();
    let mut out = String::new();
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if n >= 10_000 {
        let v = n as f32 / 1000.;
        let text = format!("{v:.1}");
        format!("{}K", text.trim_end_matches('0').trim_end_matches('.'))
    } else {
        out
    }
}

pub(super) fn clock(ms: f32) -> String {
    let t = (ms / 1000.).round().max(0.) as u32;
    if t < 60 {
        format!("{t}s")
    } else if t < 3600 {
        format!("{}m {:02}s", t / 60, t % 60)
    } else {
        format!("{}h {:02}m", t / 3600, (t / 60) % 60)
    }
}

pub(super) fn spent(index: usize, n: u32) -> Option<f32> {
    if n == 0 {
        None
    } else {
        Some(n as f32 * BUDGET[index] / FULL[index] as f32)
    }
}

fn meta_line(index: usize, n: u32, now: bool) -> String {
    let mut parts = Vec::new();
    if let Some(ms) = spent(index, n) {
        parts.push(clock(ms));
    }
    if n > 0 {
        parts.push(format!("{}×", grouped(n)));
    }
    if parts.is_empty() {
        if now {
            "Now".to_string()
        } else {
            "Not reached".to_string()
        }
    } else {
        parts.join(" · ")
    }
}

fn played(age: f32, delay: f32, dur: f32, ease: impl Fn(f32) -> f32) -> f32 {
    let t = (age - delay) / dur;
    if t <= 0. {
        0.
    } else {
        ease(t.min(1.))
    }
}

fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    Hsla {
        h: a.h + (b.h - a.h) * t,
        s: a.s + (b.s - a.s) * t,
        l: a.l + (b.l - a.l) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

pub(super) fn text_w(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|ch| {
            size * match ch {
                ' ' | '·' => 0.33,
                'i' | 'l' | 'j' | '.' | ',' => 0.28,
                '×' | '–' | '-' => 0.55,
                ch if ch.is_ascii_uppercase() => 0.68,
                ch if ch.is_ascii_digit() => 0.58,
                _ => 0.56,
            }
        })
        .sum()
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn shade(y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), color)
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn ask_shadow(t: f32) -> Vec<BoxShadow> {
    let mid = if t < 0.5 {
        ease_io(t / 0.5)
    } else {
        ease_io((1. - t) / 0.5)
    };
    let alpha = ((1. - mid) * 153.).round() as u32;
    vec![
        shade(0., 0., 1., hue(0xe8a20099)),
        shade(0., 0., 1. + 3. * mid, hue(0xe8a20000 | alpha.min(255))),
    ]
}

pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) line: Hsla,
    pub(super) tag: Hsla,
    pub(super) edge: Hsla,
    pub(super) edge_never: Hsla,
    pub(super) edge_strong: Hsla,
    pub(super) agent_line: Hsla,
    pub(super) run_fg: Hsla,
    pub(super) run_bg: Hsla,
    pub(super) ok_fg: Hsla,
    pub(super) ok_bg: Hsla,
    pub(super) warn_fg: Hsla,
    pub(super) warn_bg: Hsla,
    pub(super) bad_fg: Hsla,
    pub(super) bad_bg: Hsla,
    pub(super) rest: Vec<BoxShadow>,
    pub(super) on: Vec<BoxShadow>,
    pub(super) pop: Vec<BoxShadow>,
    pub(super) tile: Vec<BoxShadow>,
    pub(super) heading: FontWeight,
    pub(super) state_r: f32,
    pub(super) chip_r: f32,
    pub(super) btn_r: f32,
    pub(super) tile_r: f32,
    pub(super) pop_r: f32,
    pub(super) btn_px: f32,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let line = hue(if clean { 0x0000000f } else { 0xecececff });
    Skin {
        clean,
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        faint: hue(0x00000045),
        line,
        tag: hue(if clean { 0x0000000a } else { 0xf3f3f3ff }),
        edge: hue(0x0000004d),
        edge_never: hue(0x00000029),
        edge_strong: hue(0x00000080),
        agent_line: hue(0x0060e28b),
        run_fg: hue(0x006dcbf2),
        run_bg: hue(0x0060e214),
        ok_fg: hue(0x007d2ee0),
        ok_bg: hue(0x00a43319),
        warn_fg: hue(0xb25e00ff),
        warn_bg: hue(0xff9c0029),
        bad_fg: hue(0xd72400da),
        bad_bg: hue(0xf52b0018),
        rest: if clean {
            vec![
                shade(0., 0., 0.5, hue(0x0000000f)),
                shade(1., 1., -1., hue(0x0000001a)),
                shade(1., 2., 0., hue(0x0000000d)),
            ]
        } else {
            vec![shade(0., 0., 1., line), shade(1., 2., 0., hue(0x0000000a))]
        },
        on: if clean {
            vec![
                shade(0., 0., 0.5, hue(0x00000024)),
                shade(1., 1., -1., hue(0x0000001f)),
                shade(2., 4., 0., hue(0x0000000f)),
            ]
        } else {
            vec![
                shade(0., 0., 1., hue(0xd6d6d6ff)),
                shade(2., 6., 0., hue(0x0000000f)),
            ]
        },
        pop: if clean {
            vec![
                shade(0., 0., 0.5, hue(0x00000014)),
                shade(12., 28., -10., hue(0x0000002e)),
                shade(1., 2., 0., hue(0x0000000d)),
            ]
        } else {
            vec![
                shade(0., 0., 1., line),
                shade(16., 32., -12., hue(0x00000033)),
            ]
        },
        tile: vec![
            shade(0., 0., 0.5, hue(0x0000001a)),
            shade(1., 2., 0., hue(0x00000014)),
        ],
        heading: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        state_r: if clean { 9. } else { 14. },
        chip_r: if clean { 5. } else { 999. },
        btn_r: if clean { 6. } else { 999. },
        tile_r: if clean { 5. } else { 6. },
        pop_r: if clean { 8. } else { 14. },
        btn_px: if clean { 10. } else { 14. },
    }
}

pub(super) fn agent_state_machine_view(
    state: &AgentStateMachineState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let scene = layout();
    let tally = counts(state.frame);
    let seen = visits(state.frame);
    let cur = sid(FRAMES[state.frame].0) as u8;
    let focus = match state.open {
        Open::State(id) => Some(id),
        _ => state.hover,
    };
    let moves: u32 = tally.iter().sum();
    let (ink, start) = paints(state, &skin, &scene, &tally, cur, focus);
    let at = pop_at(state, &scene, &tally, skin.clean);
    let extra = at.as_ref().map(|at| at.extra).unwrap_or(0.);
    let mut track = div().relative().w(px(TRACK_W)).h(px(TRACK_H + extra));
    if state.open != Open::None {
        track = track.child(
            div()
                .id("asm-dismiss")
                .absolute()
                .inset_0()
                .on_click(cx.listener(|g, _, _, cx| {
                    g.agent_state_machine.take();
                    g.agent_state_machine.open = Open::None;
                    cx.stop_propagation();
                    cx.notify();
                })),
        );
    }
    let scene_paint = layout();
    track = track.child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| paint_scene(bounds, &scene_paint, &ink, start, window),
        )
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .w(px(TRACK_W))
        .h(px(TRACK_H)),
    );
    let mut cards = Vec::with_capacity(10);
    for i in 0..10 {
        cards.push(state_card(state, &skin, i, cur, seen[i], focus, cx));
    }
    let mut dots = Vec::with_capacity(16);
    let mut chips = Vec::with_capacity(16);
    for i in 0..16 {
        dots.push(dot(state, &skin, &scene, i, tally[i], focus));
        chips.push(count_chip(state, &skin, &scene, i, tally[i], focus, cx));
    }
    track = track.children(cards).children(dots).children(chips);
    if let Some(at) = at {
        track = track.child(popover(state, &skin, &scene, &tally, &seen, cur, at, cx));
    }
    let root = div()
        .id("agent-state-machine")
        .w(px(830.))
        .pt(px(20.))
        .px(px(22.))
        .pb(px(18.))
        .flex()
        .flex_col()
        .gap(px(18.))
        .rounded(px(if skin.clean { 14. } else { 16. }))
        .bg(hue(0xffffffff))
        .shadow(skin.rest.clone())
        .font_family("Inter")
        .text_size(px(if skin.clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(skin.text)
        .child(header(state, &skin, cur, moves))
        .child(track);
    let curtain = state.curtain;
    let fade = state.fade;
    root.with_animation(
        "asm-curtain",
        Animation::new(Duration::from_millis(400)).repeat(),
        move |el, _t| {
            let eased = ease_css((fade / 400.).clamp(0., 1.));
            let opacity = match curtain {
                Curtain::Out => 1. - eased,
                Curtain::In => eased,
                Curtain::Clear => 1.,
            };
            el.opacity(opacity)
        },
    )
    .into_any_element()
}

fn paints(
    state: &AgentStateMachineState,
    skin: &Skin,
    scene: &Board,
    tally: &[u32; 16],
    cur: u8,
    focus: Option<u8>,
) -> ([EdgePaint; 16], StartPaint) {
    let mut ink = [EdgePaint {
        color: hue(0),
        head: 0.,
        reveal: -1.,
        light: -1.,
        fade: 1.,
    }; 16];
    for i in 0..16 {
        let wire = scene.wires[i];
        let now = state.light == Some(i as u8) && wire.to == cur;
        let lit = focus.is_some_and(|id| wire.from == id || wire.to == id);
        let dashed = tally[i] == 0;
        let base = if now {
            skin.agent_line
        } else if dashed {
            skin.edge_never
        } else {
            skin.edge
        };
        let fade = if focus.is_some() && !lit {
            1. - 0.7 * state.veil
        } else {
            1.
        };
        let color = if lit {
            mix(base, skin.edge_strong, state.veil)
        } else {
            base
        };
        let reveal = if dashed {
            -1.
        } else if state.drew[i] < 0. {
            1.
        } else {
            played(
                state.age,
                state.drew[i] + 140. + i as f32 * 50.,
                560.,
                |t| ease_ui(skin.clean, t),
            )
        };
        let light = if state.light == Some(i as u8) {
            let dur = (wire.len * 4.5).clamp(520., 1300.);
            let t = (state.age - state.light_at) / dur;
            if t >= 1. {
                -1.
            } else {
                ease_light(t.max(0.))
            }
        } else {
            -1.
        };
        ink[i] = EdgePaint {
            color: color.opacity(fade),
            head: played(state.age, 560. + i as f32 * 50., 240., ease_css),
            reveal,
            light,
            fade,
        };
    }
    let fade = if focus.is_some() {
        1. - 0.7 * state.veil
    } else {
        1.
    };
    let start = StartPaint {
        line: skin.edge.opacity(fade),
        dot: skin.edge_strong.opacity(fade),
        reveal: played(state.age, 140., 560., |t| ease_ui(skin.clean, t)),
        head: played(state.age, 560., 240., ease_css),
    };
    (ink, start)
}

fn header(state: &AgentStateMachineState, skin: &Skin, cur: u8, moves: u32) -> AnyElement {
    let node = &STATES[cur as usize];
    let running = node.kind == Kind::Normal;
    let (word, bg, fg) = match node.kind {
        Kind::Final => ("Done", skin.ok_bg, skin.ok_fg),
        Kind::Waiting => ("Waiting for you", skin.warn_bg, skin.warn_fg),
        Kind::Error => ("Failed", skin.bad_bg, skin.bad_fg),
        Kind::Normal => ("Running", skin.run_bg, skin.run_fg),
    };
    let badge = if running && node.label != word {
        format!("{word} · {}", node.label)
    } else {
        word.to_string()
    };
    let mut status = div()
        .h(px(20.))
        .px(px(if skin.clean { 7. } else { 8. }))
        .rounded(px(skin.chip_r))
        .flex()
        .items_center()
        .gap(px(5.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .overflow_hidden();
    if running {
        status = status.child(
            div()
                .size(px(6.))
                .rounded_full()
                .bg(fg)
                .flex_shrink_0()
                .with_animation(
                    "asm-pulse",
                    Animation::new(Duration::from_millis(1600)).repeat(),
                    |el, t| {
                        let mid = if t < 0.5 {
                            ease_io(t / 0.5)
                        } else {
                            ease_io((1. - t) / 0.5)
                        };
                        el.opacity(1. - 0.65 * mid)
                    },
                ),
        );
    }
    let _ = state;
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(pixels(running, true, "h"))
                .child(
                    div()
                        .font_weight(skin.heading)
                        .text_color(skin.strong)
                        .whitespace_nowrap()
                        .child("Atlas"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .text_size(px(12.))
                        .text_color(skin.muted)
                        .whitespace_nowrap()
                        .child(tile(Logo::Claude, skin.strong, skin))
                        .child("Claude Opus 5.5"),
                ),
        )
        .child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap(px(10.))
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(skin.muted)
                        .font_features(nums())
                        .whitespace_nowrap()
                        .child(format!(
                            "{} {}",
                            grouped(moves),
                            if moves == 1 {
                                "transition"
                            } else {
                                "transitions"
                            }
                        )),
                )
                .child(status.child(badge)),
        )
        .into_any_element()
}

fn pixels(busy: bool, big: bool, key: &str) -> AnyElement {
    let (box_px, cell, gap) = if big { (16., 3., 1.5) } else { (12., 2.5, 1.) };
    let span = cell * 3. + gap * 2.;
    let origin = (box_px - span) / 2.;
    let mut grid = div().relative().size(px(box_px)).flex_shrink_0();
    for i in 0..9 {
        let x = origin + (i % 3) as f32 * (cell + gap);
        let y = origin + (i / 3) as f32 * (cell + gap);
        let dot = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(cell))
            .rounded(px(0.75))
            .bg(hue(0x0060e2c7));
        let el = if busy {
            let lag = LAG[i] / 1200.;
            dot.with_animation(
                format!("asm-px-{key}-{i}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| {
                    let phase = (t + lag) % 1.;
                    let mid = if phase < 0.5 {
                        ease_io(phase / 0.5)
                    } else {
                        ease_io((1. - phase) / 0.5)
                    };
                    el.opacity(1. - 0.8 * mid)
                },
            )
            .into_any_element()
        } else {
            dot.opacity(if ATLAS[i] { 1. } else { 0. })
                .into_any_element()
        };
        grid = grid.child(el);
    }
    grid.into_any_element()
}

fn state_card(
    state: &AgentStateMachineState,
    skin: &Skin,
    index: usize,
    cur: u8,
    visits: u32,
    focus: Option<u8>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = index as u8;
    let node = &STATES[index];
    let now = cur == id;
    let seen = visits > 0 || now;
    let dim = focus.is_some_and(|focus| focus != id && !joined(focus, id));
    let hot = state.hover == Some(id) || matches!(state.open, Open::State(open) if open == id);
    let ask = now && node.kind == Kind::Waiting;
    let (x, y) = NODES[index];
    let shadow = if now {
        match node.kind {
            Kind::Waiting => vec![shade(0., 0., 1., hue(0xe8a20099))],
            Kind::Error => vec![shade(0., 0., 1., hue(0xe5484d8c))],
            Kind::Final => vec![shade(0., 0., 1., hue(0x1fa85573))],
            Kind::Normal => vec![
                shade(0., 0., 1., hue(0x0060e26d)),
                shade(4., 14., -4., hue(0x0060e250)),
            ],
        }
    } else if hot {
        skin.on.clone()
    } else {
        skin.rest.clone()
    };
    let icon = if now && node.kind == Kind::Normal {
        pixels(true, false, &format!("c{id}"))
    } else {
        glyph(
            mark_of(node.kind),
            now && node.kind == Kind::Final,
            glyph_ink(node.kind, now, node.color, skin),
        )
    };
    let mut card = div()
        .id(format!("asm-st-{id}"))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_state_machine.pick_state(id);
            cx.stop_propagation();
            cx.notify();
        }))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.agent_state_machine.hover = Some(id);
            } else if g.agent_state_machine.hover == Some(id) {
                g.agent_state_machine.hover = None;
            }
            cx.notify();
        }))
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(CARD_W))
        .h(px(CARD_H))
        .pl(px(11.))
        .pr(px(10.))
        .rounded(px(skin.state_r))
        .bg(hue(0xffffffff))
        .shadow(shadow)
        .cursor_pointer()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(4.))
        .opacity(if dim { 1. - 0.55 * state.veil } else { 1. })
        .child(if now {
            wash(node.kind)
        } else {
            div().into_any_element()
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w(px(0.))
                .child(icon)
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(name_ink(now, seen, skin))
                        .child(node.label),
                ),
        )
        .child(
            div()
                .h(px(18.))
                .pl(px(18.))
                .flex()
                .items_center()
                .gap(px(6.))
                .overflow_hidden()
                .child(
                    div()
                        .flex_shrink_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(11.))
                        .line_height(px(14.))
                        .text_color(meta_ink(node.kind, now, skin))
                        .font_features(nums())
                        .child(meta_line(index, visits, now)),
                )
                .child(tiles(node.tools, skin)),
        );
    if now && node.kind == Kind::Normal {
        card = card.overflow_hidden().child(sheen(id));
    } else if now {
        card = card.overflow_hidden();
    }
    let clean = skin.clean;
    let delay = 60. + index as f32 * 60.;
    let total = delay + 360.;
    let start = delay / total;
    card.with_animations(
        format!("asm-in-{id}"),
        vec![
            Animation::new(Duration::from_millis(total.round() as u64)).with_easing(move |t| {
                if t <= start {
                    0.
                } else {
                    ease_ui(clean, (t - start) / (1. - start))
                }
            }),
            Animation::new(Duration::from_millis(2000)).repeat(),
        ],
        move |el, ix, t| {
            if ix == 0 {
                let scale = 0.96 + 0.04 * t;
                let w = CARD_W * scale;
                let h = CARD_H * scale;
                el.left(px(x + (CARD_W - w) / 2.))
                    .top(px(y + (CARD_H - h) / 2.))
                    .w(px(w))
                    .h(px(h))
                    .opacity(t)
            } else if ask {
                el.shadow(ask_shadow(t))
            } else {
                el
            }
        },
    )
    .into_any_element()
}

fn wash(kind: Kind) -> AnyElement {
    if kind == Kind::Normal {
        div()
            .absolute()
            .inset_0()
            .bg(linear_gradient(
                135.,
                LinearColorStop {
                    color: hue(0x0060e220),
                    percentage: 0.,
                },
                LinearColorStop {
                    color: hue(0x0060e200),
                    percentage: 1.,
                },
            ))
            .into_any_element()
    } else {
        let color = match kind {
            Kind::Waiting => hue(0xff9c0029),
            Kind::Error => hue(0xf52b0018),
            Kind::Final => hue(0x00a43319),
            Kind::Normal => hue(0),
        };
        div().absolute().inset_0().bg(color).into_any_element()
    }
}

fn sheen(id: u8) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .w(px(70.))
                .bg(linear_gradient(
                    100.,
                    LinearColorStop {
                        color: hue(0x0060e200),
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: hue(0x0060e228),
                        percentage: 1.,
                    },
                ))
                .with_animation(
                    format!("asm-sheen-{id}"),
                    Animation::new(Duration::from_millis(1800))
                        .repeat()
                        .with_easing(ease_io),
                    move |el, t| el.left(px(-80. + t * 240.)),
                ),
        )
        .into_any_element()
}

fn tiles(tools: &[Tool], skin: &Skin) -> AnyElement {
    if tools.is_empty() {
        return div().into_any_element();
    }
    let show = if tools.len() > 3 { 2 } else { tools.len() };
    let mut row = div()
        .ml_auto()
        .flex()
        .items_center()
        .flex_shrink_0()
        .overflow_hidden()
        .py(px(2.))
        .pl(px(2.))
        .pr(px(1.));
    for i in 0..show {
        let mut item = tile(tools[i].logo, skin.strong, skin);
        if i > 0 {
            item = item.ml(px(-5.));
        }
        if i % 2 == 1 {
            item = item.mt(px(-1.));
        }
        row = row.child(item);
    }
    if tools.len() > 3 {
        row = row.child(
            div()
                .ml(px(-5.))
                .h(px(18.))
                .min_w(px(18.))
                .px(px(3.))
                .rounded(px(skin.tile_r))
                .bg(hue(0xffffffff))
                .shadow(skin.tile.clone())
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(9.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.text)
                .child(format!("+{}", tools.len() - 2)),
        );
    }
    row.into_any_element()
}

pub(super) fn tile(kind: Logo, ink: Hsla, skin: &Skin) -> Div {
    div()
        .size(px(18.))
        .rounded(px(skin.tile_r))
        .bg(hue(0xffffffff))
        .shadow(skin.tile.clone())
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(logo(kind, 11., ink))
}

fn dot(
    state: &AgentStateMachineState,
    skin: &Skin,
    scene: &Board,
    index: usize,
    n: u32,
    focus: Option<u8>,
) -> AnyElement {
    let wire = scene.wires[index];
    let lit = focus.is_some_and(|id| wire.from == id || wire.to == id);
    let base = if n == 0 { skin.edge_never } else { skin.edge };
    let color = if lit {
        mix(base, skin.edge_strong, state.veil)
    } else {
        base
    };
    let fade = if focus.is_some() && !lit {
        1. - 0.7 * state.veil
    } else {
        1.
    };
    div()
        .absolute()
        .left(px(wire.dot.0 - 3.25))
        .top(px(wire.dot.1 - 3.25))
        .size(px(6.5))
        .rounded_full()
        .bg(hue(0xffffffff))
        .border(px(1.5))
        .border_color(color)
        .opacity(fade)
        .into_any_element()
}

fn count_chip(
    state: &AgentStateMachineState,
    skin: &Skin,
    scene: &Board,
    index: usize,
    n: u32,
    focus: Option<u8>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = index as u8;
    let wire = scene.wires[index];
    let label = format!("{}×", grouped(n));
    let full = 10. + text_w(&label, 11.);
    let hot = state.hot_count == Some(id) || matches!(state.open, Open::Edge(open) if open == id);
    let lit = focus.is_some_and(|focus| wire.from == focus || wire.to == focus);
    let fade = if focus.is_some() && !lit {
        1. - 0.65 * state.veil
    } else {
        1.
    };
    let (cx0, cy) = wire.chip;
    let clean = skin.clean;
    let delay = 0.7;
    div()
        .id(format!("asm-ct-{id}"))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_state_machine.pick_edge(id);
            cx.stop_propagation();
            cx.notify();
        }))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.agent_state_machine.hot_count = Some(id);
            } else if g.agent_state_machine.hot_count == Some(id) {
                g.agent_state_machine.hot_count = None;
            }
            cx.notify();
        }))
        .absolute()
        .h(px(18.))
        .px(px(5.))
        .rounded(px(9.))
        .bg(hue(0xffffffff))
        .shadow(if hot {
            skin.on.clone()
        } else {
            skin.rest.clone()
        })
        .text_color(if n == 0 {
            skin.faint
        } else if hot {
            skin.ink
        } else {
            skin.text
        })
        .text_size(px(11.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(div().font_features(nums()).child(label).with_animation(
            format!("asm-num-{id}-{n}"),
            Animation::new(Duration::from_millis(420)).with_easing(move |t| ease_ui(clean, t)),
            |el, t| el.opacity(t).mt(px(5. * (1. - t))),
        ))
        .with_animation(
            format!("asm-chip-{id}"),
            Animation::new(Duration::from_millis(1000)).with_easing(move |t| {
                if t <= delay {
                    0.
                } else {
                    ease_ui(clean, (t - delay) / (1. - delay))
                }
            }),
            move |el, t| {
                let scale = 0.85 + 0.15 * t;
                let w = full * scale;
                let h = 18. * scale;
                el.opacity(t * fade)
                    .w(px(w))
                    .h(px(h))
                    .left(px(cx0 - w * 0.5))
                    .top(px(cy - h * 0.5))
            },
        )
        .into_any_element()
}

fn mark_of(kind: Kind) -> Mark {
    match kind {
        Kind::Normal => Mark::Normal,
        Kind::Waiting => Mark::Waiting,
        Kind::Error => Mark::Error,
        Kind::Final => Mark::Final,
    }
}

fn glyph_ink(kind: Kind, now: bool, color: u32, skin: &Skin) -> Hsla {
    if now {
        match kind {
            Kind::Waiting => skin.warn_fg,
            Kind::Error => skin.bad_fg,
            Kind::Final => skin.ok_fg,
            Kind::Normal => hue(color),
        }
    } else {
        hue(color)
    }
}

fn meta_ink(kind: Kind, now: bool, skin: &Skin) -> Hsla {
    if !now {
        return skin.muted;
    }
    match kind {
        Kind::Waiting => skin.warn_fg,
        Kind::Error => skin.bad_fg,
        Kind::Final => skin.ok_fg,
        Kind::Normal => skin.run_fg,
    }
}

fn name_ink(now: bool, seen: bool, skin: &Skin) -> Hsla {
    if now {
        skin.strong
    } else if seen {
        skin.ink
    } else {
        skin.text
    }
}
