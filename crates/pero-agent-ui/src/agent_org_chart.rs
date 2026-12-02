//! Operations org chart. People own agents; an ask travels the reporting line.
//!
//! Clean and Default follow the affectUI previews. The script is the demo clock:
//! refund ask, docs start, flaky test, then both asks clear and the chart resets.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_org_chart_card::{node_card, plate, pop_box, popover};
use super::gallery::Gallery;
use crate::look::Look;

pub(super) const CARD_W: f32 = 200.;
const GAP: f32 = 14.;
const VGAP: f32 = 36.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    None,
    Claude,
    OpenAi,
    Gemini,
    Linear,
    Slack,
    Notion,
    Stripe,
    GitHub,
    Vercel,
    Figma,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    Working,
    Waiting,
    Idle,
}

pub(super) struct Tool {
    pub(super) name: &'static str,
    pub(super) logo: Logo,
}

pub(super) struct Node {
    pub(super) slug: &'static str,
    pub(super) name: &'static str,
    pub(super) sub: &'static str,
    pub(super) agent: bool,
    pub(super) logo: Logo,
    pub(super) task: &'static str,
    pub(super) tools: &'static [Tool],
    pub(super) color: u32,
}

const NONE: &[Tool] = &[];
const TRIAGE: &[Tool] = &[
    Tool {
        name: "Linear",
        logo: Logo::Linear,
    },
    Tool {
        name: "Slack",
        logo: Logo::Slack,
    },
    Tool {
        name: "Notion",
        logo: Logo::Notion,
    },
];
const REFUNDS: &[Tool] = &[
    Tool {
        name: "Stripe",
        logo: Logo::Stripe,
    },
    Tool {
        name: "Slack",
        logo: Logo::Slack,
    },
];
const REVIEW: &[Tool] = &[
    Tool {
        name: "GitHub",
        logo: Logo::GitHub,
    },
    Tool {
        name: "Linear",
        logo: Logo::Linear,
    },
    Tool {
        name: "Vercel",
        logo: Logo::Vercel,
    },
    Tool {
        name: "Slack",
        logo: Logo::Slack,
    },
];
const TESTS: &[Tool] = &[
    Tool {
        name: "GitHub Actions",
        logo: Logo::GitHub,
    },
    Tool {
        name: "Vercel preview",
        logo: Logo::Vercel,
    },
];
const DOCS: &[Tool] = &[
    Tool {
        name: "Notion",
        logo: Logo::Notion,
    },
    Tool {
        name: "Figma",
        logo: Logo::Figma,
    },
    Tool {
        name: "GitHub",
        logo: Logo::GitHub,
    },
];

pub(super) const NODES: [Node; 8] = [
    Node {
        slug: "lena",
        name: "Lena Hoffmann",
        sub: "Operations lead",
        agent: false,
        logo: Logo::None,
        task: "",
        tools: NONE,
        color: 0,
    },
    Node {
        slug: "noah",
        name: "Noah Bennett",
        sub: "Support lead",
        agent: false,
        logo: Logo::None,
        task: "",
        tools: NONE,
        color: 0,
    },
    Node {
        slug: "mara",
        name: "Mara Lindqvist",
        sub: "Engineering lead",
        agent: false,
        logo: Logo::None,
        task: "",
        tools: NONE,
        color: 0,
    },
    Node {
        slug: "triage",
        name: "Triage",
        sub: "Haiku 4.5",
        agent: true,
        logo: Logo::Claude,
        task: "Sorting 38 new tickets by urgency",
        tools: TRIAGE,
        color: 0x0190fe,
    },
    Node {
        slug: "refunds",
        name: "Refunds",
        sub: "Sonnet 4.5",
        agent: true,
        logo: Logo::Claude,
        task: "Order #48213 \u{2013} charged twice",
        tools: REFUNDS,
        color: 0xa651f0,
    },
    Node {
        slug: "review",
        name: "Code review",
        sub: "GPT-5",
        agent: true,
        logo: Logo::OpenAi,
        task: "Reviewing PR #482 \u{2013} checkout rounding",
        tools: REVIEW,
        color: 0x13b3a0,
    },
    Node {
        slug: "tests",
        name: "Test runner",
        sub: "Gemini 2.5",
        agent: true,
        logo: Logo::Gemini,
        task: "Running 214 tests on PR #482",
        tools: TESTS,
        color: 0xee3e9e,
    },
    Node {
        slug: "docs",
        name: "Docs writer",
        sub: "Sonnet 4.5",
        agent: true,
        logo: Logo::Claude,
        task: "Changelog for v2.4",
        tools: DOCS,
        color: 0x5fc88a,
    },
];

pub(super) const PARENT: [Option<u8>; 8] = [
    None,
    Some(0),
    Some(0),
    Some(1),
    Some(1),
    Some(2),
    Some(5),
    Some(5),
];
pub(super) const KIDS: [&[u8]; 8] = [&[1, 2], &[3, 4], &[5], &[], &[], &[6, 7], &[], &[]];
const ORDER: [u8; 8] = [0, 1, 3, 4, 2, 5, 6, 7];

#[derive(Clone, Copy)]
pub(super) struct Ask {
    pub(super) id: u32,
    pub(super) key: &'static str,
    pub(super) from: u8,
    pub(super) label: &'static str,
    pub(super) born: f32,
}

#[derive(Clone, Copy)]
enum Act {
    Add(&'static str, u8, &'static str),
    DocsOn,
    Drop(&'static str),
    DropIdle,
    Reset,
}

struct Step {
    wait: f32,
    act: Act,
}

const SCRIPT: [Step; 6] = [
    Step {
        wait: 1600.,
        act: Act::Add("e1", 4, "Refund \u{20ac}640 for order #48213?"),
    },
    Step {
        wait: 3400.,
        act: Act::DocsOn,
    },
    Step {
        wait: 2800.,
        act: Act::Add("e2", 6, "One flaky test \u{2013} rerun or skip?"),
    },
    Step {
        wait: 4200.,
        act: Act::Drop("e1"),
    },
    Step {
        wait: 3200.,
        act: Act::DropIdle,
    },
    Step {
        wait: 3400.,
        act: Act::Reset,
    },
];

pub(super) struct AgentOrgChartState {
    pub(super) auto: bool,
    pub(super) hover: Option<u8>,
    pub(super) open: Option<u8>,
    pub(super) open_n: u32,
    pub(super) ms: f32,
    pub(super) asks: Vec<Ask>,
    pub(super) working_roll: f32,
    pub(super) waiting_roll: f32,
    pub(super) badge_home: u8,
    pub(super) badge_n: u32,
    cursor: usize,
    waited: f32,
    status: [Status; 5],
    seen_working: u8,
    seen_waiting: u8,
    seq: u32,
}

impl AgentOrgChartState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            hover: None,
            open: None,
            open_n: 0,
            ms: 0.,
            asks: Vec::new(),
            working_roll: 0.,
            waiting_roll: 0.,
            badge_home: 0,
            badge_n: 0,
            cursor: 0,
            waited: 0.,
            status: [
                Status::Working,
                Status::Working,
                Status::Working,
                Status::Working,
                Status::Idle,
            ],
            seen_working: 4,
            seen_waiting: 0,
            seq: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.ms += 50.;
        if self.auto {
            self.waited += 50.;
            let step = &SCRIPT[self.cursor % SCRIPT.len()];
            if self.waited >= step.wait {
                let act = step.act;
                self.waited = 0.;
                self.cursor = (self.cursor + 1) % SCRIPT.len();
                self.apply(act);
            }
        }
        self.note_counts();
    }

    pub(super) fn resolve(&mut self, id: u32) {
        if let Some(from) = self
            .asks
            .iter()
            .find(|ask| ask.id == id)
            .map(|ask| ask.from)
        {
            if let Some(slot) = agent_slot(from) {
                self.status[slot] = Status::Working;
            }
        }
        self.asks.retain(|ask| ask.id != id);
        self.note_counts();
    }

    pub(super) fn active(&self) -> Option<u8> {
        self.hover.or(self.open)
    }

    pub(super) fn working_n(&self) -> u8 {
        (3..8u8)
            .filter(|id| status_of(self, *id) == Status::Working)
            .count() as u8
    }

    pub(super) fn waiting_n(&self) -> u8 {
        (3..8u8)
            .filter(|id| status_of(self, *id) == Status::Waiting)
            .count() as u8
    }

    fn apply(&mut self, act: Act) {
        match act {
            Act::Add(key, from, label) => {
                self.seq = self.seq.wrapping_add(1);
                self.asks.push(Ask {
                    id: self.seq,
                    key,
                    from,
                    label,
                    born: self.ms,
                });
            }
            Act::DocsOn => self.status[4] = Status::Working,
            Act::Drop(key) => self.asks.retain(|ask| ask.key != key),
            Act::DropIdle => {
                self.asks.retain(|ask| ask.key != "e2");
                self.status[4] = Status::Idle;
                self.status[0] = Status::Idle;
            }
            Act::Reset => {
                self.status = [
                    Status::Working,
                    Status::Working,
                    Status::Working,
                    Status::Working,
                    Status::Idle,
                ];
                self.asks.clear();
            }
        }
    }

    fn note_counts(&mut self) {
        let working = self.working_n();
        let waiting = self.waiting_n();
        if working != self.seen_working {
            if working != 4 {
                self.working_roll = self.ms;
            }
            self.seen_working = working;
        }
        if waiting != self.seen_waiting {
            if self.seen_waiting == 0 && waiting > 0 {
                self.badge_home = waiting;
                self.badge_n = self.badge_n.wrapping_add(1);
            } else if waiting > 0 && waiting != self.badge_home {
                self.waiting_roll = self.ms;
            }
            self.seen_waiting = waiting;
        }
    }
}

pub(super) fn agent_slot(id: u8) -> Option<usize> {
    if (3..=7).contains(&id) {
        Some((id - 3) as usize)
    } else {
        None
    }
}

pub(super) fn status_of(state: &AgentOrgChartState, id: u8) -> Status {
    if state.asks.iter().any(|ask| ask.from == id) {
        return Status::Waiting;
    }
    agent_slot(id)
        .map(|slot| state.status[slot])
        .unwrap_or(Status::Idle)
}

pub(super) fn status_word(status: Status) -> &'static str {
    match status {
        Status::Working => "Working",
        Status::Waiting => "Waiting",
        Status::Idle => "Idle",
    }
}

pub(super) fn chain_of(id: u8) -> [bool; 8] {
    let mut on = [false; 8];
    let mut cur = Some(id);
    while let Some(node) = cur {
        on[node as usize] = true;
        cur = PARENT[node as usize];
    }
    on
}

pub(super) fn route_of(from: u8) -> Vec<u8> {
    let mut chain = vec![from];
    let mut cur = PARENT[from as usize];
    while let Some(node) = cur {
        chain.push(node);
        cur = PARENT[node as usize];
    }
    let Some(pos) = chain
        .iter()
        .skip(1)
        .position(|id| !NODES[*id as usize].agent)
    else {
        return Vec::new();
    };
    chain.truncate(pos + 2);
    chain
}

pub(super) fn asks_to(state: &AgentOrgChartState, id: u8) -> Vec<&Ask> {
    state
        .asks
        .iter()
        .filter(|ask| route_of(ask.from).last().copied() == Some(id))
        .collect()
}

pub(super) fn nearest_person(id: u8) -> Option<u8> {
    let mut cur = PARENT[id as usize];
    while let Some(node) = cur {
        if !NODES[node as usize].agent {
            return Some(node);
        }
        cur = PARENT[node as usize];
    }
    None
}

pub(super) fn owned(id: u8) -> Vec<u8> {
    let mut out = Vec::new();
    fn walk(id: u8, out: &mut Vec<u8>) {
        for kid in KIDS[id as usize] {
            if NODES[*kid as usize].agent {
                out.push(*kid);
                walk(*kid, out);
            }
        }
    }
    walk(id, &mut out);
    out
}

pub(super) fn agent_kids(id: u8) -> Vec<u8> {
    KIDS[id as usize]
        .iter()
        .copied()
        .filter(|kid| NODES[*kid as usize].agent)
        .collect()
}

pub(super) fn people_kids(id: u8) -> Vec<u8> {
    KIDS[id as usize]
        .iter()
        .copied()
        .filter(|kid| !NODES[*kid as usize].agent)
        .collect()
}

pub(super) fn enter_index(id: u8) -> usize {
    ORDER.iter().position(|node| *node == id).unwrap_or(0)
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn hue_a(rgb: u32, alpha: f32) -> Hsla {
    let a = (alpha.clamp(0., 1.) * 255.).round() as u32;
    hue((rgb << 8) | a)
}

pub(super) fn solid(rgb: u32) -> Hsla {
    hue_a(rgb, 1.)
}

pub(super) fn ease_bez(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t <= 0. {
        return 0.;
    }
    if t >= 1. {
        return 1.;
    }
    let mut u = t;
    for _ in 0..8 {
        let x = bez(u, x1, x2) - t;
        let slope = bez_slope(u, x1, x2);
        if slope.abs() < 1e-5 {
            break;
        }
        u = (u - x / slope).clamp(0., 1.);
    }
    bez(u, y1, y2)
}

fn bez(u: f32, a: f32, b: f32) -> f32 {
    let o = 1. - u;
    3. * o * o * u * a + 3. * o * u * u * b + u * u * u
}

fn bez_slope(u: f32, a: f32, b: f32) -> f32 {
    let o = 1. - u;
    3. * o * o * a + 6. * o * u * (b - a) + 3. * u * u * (1. - b)
}

pub(super) fn ease_ui(t: f32) -> f32 {
    ease_bez(0.32, 0.72, 0.24, 1., t)
}

pub(super) fn ease_std(t: f32) -> f32 {
    ease_bez(0.25, 0.1, 0.25, 1., t)
}

pub(super) fn ease_out(t: f32) -> f32 {
    ease_bez(0., 0., 0.58, 1., t)
}

pub(super) fn ease_io(t: f32) -> f32 {
    ease_bez(0.42, 0., 0.58, 1., t)
}

pub(super) fn io_cubic(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t < 0.5 {
        4. * t * t * t
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}

#[derive(Clone, Copy)]
pub(super) struct Place {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
}

fn width_of(id: u8) -> f32 {
    let kids = KIDS[id as usize];
    if kids.is_empty() {
        return CARD_W;
    }
    let sum = kids.iter().map(|kid| width_of(*kid)).sum::<f32>() + GAP * (kids.len() - 1) as f32;
    sum.max(CARD_W)
}

pub(super) fn layout(card_h: f32) -> ([Place; 8], f32, f32) {
    fn place(id: u8, x: f32, y: f32, card_h: f32, out: &mut [Place; 8]) -> f32 {
        let width = width_of(id);
        out[id as usize] = Place {
            x: x + (width - CARD_W) * 0.5,
            y,
            w: CARD_W,
            h: card_h,
        };
        let kids = KIDS[id as usize];
        if kids.is_empty() {
            return card_h;
        }
        let row =
            kids.iter().map(|kid| width_of(*kid)).sum::<f32>() + GAP * (kids.len() - 1) as f32;
        let mut cursor = x + (width - row) * 0.5;
        let mut height = card_h;
        for kid in kids {
            let child = place(*kid, cursor, y + card_h + VGAP, card_h, out);
            height = height.max(card_h + VGAP + child);
            cursor += width_of(*kid) + GAP;
        }
        height
    }
    let mut places = [Place {
        x: 0.,
        y: 0.,
        w: CARD_W,
        h: card_h,
    }; 8];
    let width = width_of(0);
    let height = place(0, 0., 0., card_h, &mut places);
    (places, width, height)
}

#[derive(Clone)]
pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) card: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) tray: Hsla,
    pub(super) amber: Hsla,
    pub(super) amber_text: Hsla,
    pub(super) line: Hsla,
    pub(super) node_shadow: Vec<BoxShadow>,
    pub(super) hover_shadow: Vec<BoxShadow>,
    pub(super) pop_shadow: Vec<BoxShadow>,
    pub(super) btn_shadow: Vec<BoxShadow>,
    pub(super) radius: f32,
    pub(super) top_h: f32,
    pub(super) foot_h: f32,
    pub(super) font: f32,
    pub(super) count: f32,
    pub(super) stroke: f32,
    pub(super) pop_r: f32,
    pub(super) ask_r: f32,
    pub(super) btn_h: f32,
    pub(super) btn_r: f32,
    pub(super) btn_px: f32,
    pub(super) btn_font: f32,
    pub(super) name_w: FontWeight,
    pub(super) title_w: FontWeight,
    pub(super) btn_w: FontWeight,
}

fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let card = hue(0xffffffff);
    let node_shadow = if clean {
        vec![
            shade(0., 0., 0.5, 0x00000014),
            shade(1., 1., -1., 0x0000001a),
            shade(1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![shade(0., 0., 1., 0x00000014), shade(1., 2., 0., 0x0000000a)]
    };
    let hover_shadow = if clean {
        vec![
            shade(0., 0., 0.5, 0x0000001a),
            shade(6., 16., -6., 0x00000029),
            shade(2., 4., -1., 0x0000000d),
        ]
    } else {
        vec![
            shade(0., 0., 1., 0x0000001f),
            shade(8., 18., -8., 0x00000033),
        ]
    };
    Skin {
        clean,
        card,
        strong: hue(0x000000ff),
        ink: hue(0x000000e0),
        text: hue(0x0000009c),
        muted: hue(0x00000073),
        faint: hue(0x00000045),
        tray: hue(if clean { 0xf4f4f5ff } else { 0xf0f0f2ff }),
        amber: hue(0xe08a00ff),
        amber_text: hue(0xb25e00ff),
        line: hue(0x0000000f),
        node_shadow,
        hover_shadow,
        pop_shadow: vec![
            shade(0., 0., 0.5, 0x00000014),
            shade(16., 36., -12., 0x00000038),
            shade(4., 10., -4., 0x00000014),
        ],
        btn_shadow: vec![
            shade(0., 0., 0.5, 0x0000000f),
            shade(1., 1., -1., 0x0000001a),
            shade(1., 2., 0., 0x0000000d),
        ],
        radius: if clean { 10. } else { 14. },
        top_h: if clean { 52. } else { 54. },
        foot_h: if clean { 28. } else { 30. },
        font: if clean { 13. } else { 14. },
        count: if clean { 12. } else { 12.5 },
        stroke: if clean { 1.5 } else { 1.75 },
        pop_r: if clean { 12. } else { 16. },
        ask_r: if clean { 9. } else { 12. },
        btn_h: if clean { 24. } else { 26. },
        btn_r: if clean { 5. } else { 999. },
        btn_px: if clean { 7. } else { 9. },
        btn_font: if clean { 12. } else { 12.5 },
        name_w: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        title_w: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        btn_w: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
    }
}

fn roll_num(
    n: u8,
    size: f32,
    lh: f32,
    color: Hsla,
    live: bool,
    stamp: f32,
    key: &str,
) -> AnyElement {
    let num = div()
        .h(px(lh))
        .text_size(px(size))
        .line_height(px(lh))
        .text_color(color);
    let num = if live {
        let stamp = stamp as u32;
        num.with_animation(
            format!("aoc-roll-{key}-{n}-{stamp}"),
            Animation::new(Duration::from_millis(360)),
            move |el, t| {
                let p = ease_ui(t);
                el.opacity(0.35 + 0.65 * p).mt(px((1. - p) * 7.))
            },
        )
        .child(n.to_string())
        .into_any_element()
    } else {
        num.child(n.to_string()).into_any_element()
    };
    div()
        .h(px(lh))
        .overflow_hidden()
        .child(num)
        .into_any_element()
}

pub(super) fn header(state: &AgentOrgChartState, skin: &Skin) -> AnyElement {
    let people = NODES.iter().filter(|node| !node.agent).count() as u8;
    let agents = NODES.iter().filter(|node| node.agent).count() as u8;
    let working = state.working_n();
    let waiting = state.waiting_n();
    let roll_w = working != 4 && state.working_roll > 0. && state.ms - state.working_roll < 400.;
    let roll_a = waiting != state.badge_home
        && state.waiting_roll > 0.
        && state.ms - state.waiting_roll < 400.;
    let mut group = div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_shrink_0();
    if waiting > 0 {
        let tone = if skin.clean {
            skin.amber_text
        } else {
            hue(0xffffffff)
        };
        let badge_h = if skin.clean { 20. } else { 22. };
        let badge = div()
            .h(px(badge_h))
            .px(px(if skin.clean { 7. } else { 9. }))
            .rounded(px(if skin.clean { 6. } else { 999. }))
            .flex()
            .items_center()
            .flex_shrink_0()
            .bg(if skin.clean {
                hue(0xe08a0024)
            } else {
                skin.amber
            })
            .text_size(px(12.))
            .line_height(px(badge_h))
            .font_weight(if skin.clean {
                FontWeight::MEDIUM
            } else {
                FontWeight::SEMIBOLD
            })
            .text_color(tone)
            .child(roll_num(
                waiting,
                12.,
                badge_h,
                tone,
                roll_a,
                state.waiting_roll,
                "a",
            ))
            .child(
                div()
                    .line_height(px(badge_h))
                    .text_color(tone)
                    .child(" waiting"),
            )
            .with_animation(
                format!("aoc-badge-{}", state.badge_n),
                Animation::new(Duration::from_millis(240)),
                |el, t| el.opacity(ease_std(t)),
            );
        group = group.child(badge);
    }
    let count = div()
        .flex()
        .items_center()
        .whitespace_nowrap()
        .overflow_hidden()
        .text_size(px(skin.count))
        .line_height(px(16.))
        .text_color(skin.muted)
        .child(div().text_color(skin.muted).child(format!(
            "{people} {} \u{00b7} ",
            if people == 1 { "person" } else { "people" }
        )))
        .child(roll_num(
            working,
            skin.count,
            16.,
            skin.muted,
            roll_w,
            state.working_roll,
            "n",
        ))
        .child(
            div()
                .text_color(skin.muted)
                .child(format!("/{agents} working")),
        );
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_h(px(20.))
        .mb(px(18.))
        .child(
            div()
                .flex_shrink_0()
                .max_w(relative(0.6))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(skin.title_w)
                .text_color(skin.strong)
                .child("Operations"),
        )
        .child(group.child(count))
        .into_any_element()
}

pub(super) fn agent_org_chart_view(
    state: &AgentOrgChartState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let card_h = skin.top_h + skin.foot_h;
    let (places, chart_w, chart_h) = layout(card_h);
    let pop = state
        .open
        .and_then(|id| pop_box(state, &skin, &places, chart_w, chart_h, id));
    let shift = pop.as_ref().map(|at| (-at.top).max(0.)).unwrap_or(0.);
    let extra = pop
        .as_ref()
        .map(|at| (at.top + at.est - chart_h).max(0.))
        .unwrap_or(0.);
    let active = state.active();
    let chain = active.map(chain_of).unwrap_or([false; 8]);
    let mut chart = div()
        .id("aoc-chart")
        .relative()
        .mt(px(shift))
        .w(px(chart_w))
        .h(px(chart_h + extra))
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            if !*on && g.agent_org_chart.hover.take().is_some() {
                cx.notify();
            }
        }))
        .child(plate(state, &skin, chart_w, chart_h));
    if state.open.is_some() {
        chart = chart.child(
            div()
                .id("aoc-gap")
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .w(px(chart_w))
                .h(px(chart_h + extra))
                .on_click(cx.listener(|g, _, _, cx| {
                    g.agent_org_chart.auto = false;
                    g.agent_org_chart.open = None;
                    cx.notify();
                })),
        );
    }
    let mut back = Vec::new();
    let mut front = Vec::new();
    for id in ORDER {
        let dim = active.is_some() && !chain[id as usize];
        let card = node_card(state, &skin, places[id as usize], id, dim, cx);
        if state.hover == Some(id) || state.open == Some(id) {
            front.push(card);
        } else {
            back.push(card);
        }
    }
    chart = chart.children(back).children(front);
    if let (Some(id), Some(at)) = (state.open, pop) {
        chart = chart.child(popover(state, &skin, id, at, cx));
    }
    let mut root = div()
        .id("agent-org-chart")
        .w(px(chart_w + 32.))
        .pt(px(14.))
        .px(px(16.))
        .pb(px(16.))
        .flex()
        .flex_col()
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .child(header(state, &skin))
        .child(chart);
    if state.open.is_some() {
        root = root.on_click(cx.listener(|g, _, _, cx| {
            g.agent_org_chart.auto = false;
            g.agent_org_chart.open = None;
            cx.notify();
        }));
    }
    root.into_any_element()
}
