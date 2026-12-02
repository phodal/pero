//! Agent graph — affectUI Clean and Default. A 14s script after a 1.5s hold, orthogonal edges, traveling pulses.
use super::gallery::Gallery;
use crate::look::Look;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::f32::consts::{PI, TAU};
use std::time::Duration;
const TICK: f32 = 50.;
const DELAY: f32 = 1.5;
const CYCLE: f32 = 14.;
const STAGE_W: f32 = 680.;
const STAGE_H: f32 = 440.;
const REQ: u8 = 0;
const ASK: u8 = 1;
const RES: u8 = 2;
const ASKRES: u8 = 3;
const ERR: u8 = 4;
const IDLE: u8 = 0;
const WORKING: u8 = 1;
const WAITING: u8 = 2;
const ST_ERR: u8 = 3;
const DONE: u8 = 4;
const AGENT: u8 = 0;
const TOOL: u8 = 1;
const USER: u8 = 2;
const STATUS: [&str; 5] = ["Idle", "Working", "Needs you", "Error", "Done"];
const IDS: [&str; 13] = [
    "lead", "research", "analyst", "coder", "writer", "web", "notion", "hubspot", "db", "github",
    "stripe", "slack", "you",
];
struct Node {
    name: &'static str,
    short: &'static str,
    kind: u8,
    detail: &'static str,
    doing: &'static str,
}
const NODES: [Node; 13] = [
    Node {
        name: "Orchestrator",
        short: "Lead",
        kind: AGENT,
        detail: "Opus 5.5",
        doing: "",
    },
    Node {
        name: "Researcher",
        short: "Research",
        kind: AGENT,
        detail: "Sonnet 5.5",
        doing: "",
    },
    Node {
        name: "Analyst",
        short: "",
        kind: AGENT,
        detail: "Gemini 3.8 Pro",
        doing: "",
    },
    Node {
        name: "Coder",
        short: "",
        kind: AGENT,
        detail: "GPT-6 Sol",
        doing: "",
    },
    Node {
        name: "Writer",
        short: "",
        kind: AGENT,
        detail: "Sonnet 5.5",
        doing: "",
    },
    Node {
        name: "Web search",
        short: "Search",
        kind: TOOL,
        detail: "Search API",
        doing: "",
    },
    Node {
        name: "Notion",
        short: "",
        kind: TOOL,
        detail: "Launch workspace",
        doing: "",
    },
    Node {
        name: "HubSpot",
        short: "",
        kind: TOOL,
        detail: "CRM",
        doing: "",
    },
    Node {
        name: "Database",
        short: "DB",
        kind: TOOL,
        detail: "Postgres, read-only",
        doing: "",
    },
    Node {
        name: "GitHub",
        short: "",
        kind: TOOL,
        detail: "acme/web",
        doing: "",
    },
    Node {
        name: "Stripe",
        short: "",
        kind: TOOL,
        detail: "Payments, test mode",
        doing: "",
    },
    Node {
        name: "Slack",
        short: "",
        kind: TOOL,
        detail: "#launch",
        doing: "",
    },
    Node {
        name: "You",
        short: "",
        kind: USER,
        detail: "",
        doing: "Asked for the pricing launch",
    },
];
// from, to, at, dur, label, err. Indices 26 and 27 move earlier on Default.
const CALLS: [(u8, u8, f32, f32, &str, bool); 38] = [
    (12, 0, 0., 12.2, "Ship the new pricing page", false),
    (0, 1, 0.5, 5.6, "Compare competitor pricing", false),
    (0, 3, 0.8, 10.4, "Build the page and checkout", false),
    (0, 2, 1.1, 6., "Pull plan usage numbers", false),
    (0, 4, 1.4, 9.5, "Write and announce the copy", false),
    (1, 5, 1.2, 0.9, "pricing linear.app", false),
    (1, 5, 1.9, 0.8, "pricing notion.so", false),
    (1, 5, 2.6, 0.9, "pricing vercel.com", false),
    (1, 5, 3.3, 0.7, "G2 reviews about price", false),
    (1, 5, 4., 0.8, "pricing figma.com", false),
    (1, 6, 4.8, 0.7, "Save the comparison", false),
    (1, 6, 5.5, 0.6, "Add the sources", false),
    (2, 8, 1.7, 0.9, "Seats per plan", false),
    (2, 7, 2.1, 0.9, "Deals lost on price", false),
    (2, 8, 2.6, 0.8, "Revenue per seat", false),
    (2, 8, 3.4, 1., "Churn by plan", false),
    (2, 7, 4.1, 0.8, "Top objections", false),
    (2, 8, 4.7, 0.8, "Upgrades in 90 days", false),
    (2, 7, 6.2, 0.7, "Tag the lost deals", false),
    (3, 9, 1.5, 0.8, "Create branch pricing-v2", false),
    (3, 9, 2.8, 1., "Read PricingTable.tsx", false),
    (3, 9, 4., 0.9, "Commit the new layout", false),
    (3, 10, 5.3, 0.8, "Create three prices", false),
    (3, 10, 6.1, 0.7, "Create coupon LAUNCH20", false),
    (3, 10, 7., 0.8, "Test a checkout session", false),
    (3, 9, 8., 1., "Run the checkout tests", true),
    (3, 9, 10.6, 0.8, "Fix the coupon, run again", false),
    (3, 9, 11.5, 0.7, "Open PR #482", false),
    (4, 6, 2.4, 0.7, "Read the brief", false),
    (4, 6, 3.6, 0.8, "Draft the plan copy", false),
    (4, 6, 5., 0.8, "Draft the announcement", false),
    (4, 6, 6.1, 0.7, "Add the Analyst's numbers", false),
    (4, 12, 7., 2.2, "Post the announcement to #launch?", false),
    (4, 11, 9.6, 0.7, "Post to #launch", false),
    (4, 11, 10.4, 0.6, "Ping @design for the hero", false),
    (0, 11, 12.3, 0.6, "Summary to #team", false),
    (2, 8, 12.8, 0.8, "Refresh the dashboard", false),
    (1, 5, 13.2, 0.6, "Check annual discounts", false),
];
const EDGES: [(u8, u8); 15] = [
    (12, 0),
    (0, 1),
    (0, 2),
    (0, 3),
    (0, 4),
    (0, 11),
    (1, 5),
    (1, 6),
    (2, 8),
    (2, 7),
    (3, 9),
    (3, 10),
    (4, 6),
    (4, 11),
    (4, 12),
];
const LEAD: [(f32, u8, &str); 3] = [
    (0., WORKING, "Splitting the launch into four jobs"),
    (2., WORKING, "Waiting on four agents"),
    (12.4, DONE, "Sent you the summary"),
];
const RESEARCH: [(f32, u8, &str); 4] = [
    (0., IDLE, "Waiting for a job"),
    (1., WORKING, "Reading the pricing pages of five competitors"),
    (4.7, WORKING, "Saving the comparison to Notion"),
    (6.2, DONE, "The comparison is in Notion"),
];
const ANALYST: [(f32, u8, &str); 4] = [
    (0., IDLE, "Waiting for a job"),
    (1.5, WORKING, "Counting seats and upgrades per plan"),
    (4., WORKING, "Reading lost deals in HubSpot"),
    (7., DONE, "Sent the usage summary to the Orchestrator"),
];
const CODER_C: [(f32, u8, &str); 7] = [
    (0., IDLE, "Waiting for a job"),
    (1.3, WORKING, "Building the pricing page on a new branch"),
    (5., WORKING, "Setting up prices and a coupon in Stripe"),
    (7.9, WORKING, "Running the checkout tests"),
    (
        9.,
        ST_ERR,
        "2 of 14 checkout tests fail – the coupon isn't applied",
    ),
    (
        10.6,
        WORKING,
        "Fixing the coupon and running the tests again",
    ),
    (12.2, DONE, "Opened PR #482"),
];
const CODER_D: [(f32, u8, &str); 7] = [
    (0., IDLE, "Waiting for a job"),
    (1.3, WORKING, "Building the pricing page on a new branch"),
    (5., WORKING, "Setting up prices and a coupon in Stripe"),
    (7.9, WORKING, "Running the checkout tests"),
    (
        9.,
        ST_ERR,
        "2 of 14 checkout tests fail – the coupon isn't applied",
    ),
    (
        9.5,
        WORKING,
        "Fixing the coupon and running the tests again",
    ),
    (11.3, DONE, "Opened PR #482"),
];
const WRITER: [(f32, u8, &str); 5] = [
    (0., IDLE, "Waiting for a job"),
    (1.9, WORKING, "Drafting the copy for the three plans"),
    (7., WAITING, "Asks you: post the announcement to #launch?"),
    (9.2, WORKING, "Posting the announcement"),
    (11., DONE, "The announcement is live in #launch"),
];
#[derive(Clone, Copy)]
struct Body {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    on: bool,
}
pub(super) struct AgentGraphState {
    pub(super) auto: bool,
    pub(super) selected: Option<&'static str>,
    hover: Option<u8>,
    ms: f32,
    open_n: u32,
    bodies: [Body; 13],
}
impl AgentGraphState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            selected: None,
            hover: None,
            ms: 0.,
            open_n: 0,
            bodies: [Body {
                x: 0.,
                y: 0.,
                vx: 0.,
                vy: 0.,
                on: false,
            }; 13],
        };
        state.step(0.);
        state
    }
    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.ms += TICK;
        self.step(0.05);
    }
    fn step(&mut self, dt: f32) {
        let e = script_secs(self.ms);
        let lay = layout(stripe_on(e));
        for i in 0..13 {
            if let Some(spot) = lay.spots[i] {
                if !self.bodies[i].on {
                    let (x, y) = if i == 10 && self.bodies[3].on {
                        (self.bodies[3].x, self.bodies[3].y)
                    } else {
                        (spot.x, spot.y)
                    };
                    self.bodies[i] = Body {
                        x,
                        y,
                        vx: 0.,
                        vy: 0.,
                        on: true,
                    };
                } else if dt > 0. {
                    let mut left = dt;
                    while left > 1e-4 {
                        let h = left.min(0.016);
                        spring(&mut self.bodies[i], spot.x, spot.y, h);
                        left -= h;
                    }
                }
            } else if i == 10 && stripe_alpha(e) <= 0. {
                self.bodies[i].on = false;
            }
        }
    }
}
fn spring(b: &mut Body, tx: f32, ty: f32, dt: f32) {
    b.vx += (49. * (tx - b.x) - 14. * b.vx) * dt;
    b.vy += (49. * (ty - b.y) - 14. * b.vy) * dt;
    b.x += b.vx * dt;
    b.y += b.vy * dt;
}
fn script_secs(ms: f32) -> f32 {
    (ms / 1000. - DELAY).max(0.)
}
fn phase_of(e: f32) -> f32 {
    e.rem_euclid(CYCLE)
}
fn stripe_on(e: f32) -> bool {
    let r = phase_of(e);
    r >= 4.8 && r < 13.4
}
fn stripe_alpha(e: f32) -> f32 {
    let r = phase_of(e);
    if stripe_on(e) {
        1.
    } else if r >= 13.4 && r < 13.82 {
        1. - (r - 13.4) / 0.42
    } else {
        0.
    }
}
fn up(id: u8, e: f32) -> bool {
    id != 10 || stripe_on(e)
}
fn sign(v: f32) -> f32 {
    if v > 0. {
        1.
    } else if v < 0. {
        -1.
    } else {
        0.
    }
}
fn ease_out(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}
fn ease_sine(t: f32) -> f32 {
    -((t.clamp(0., 1.) * PI).cos() - 1.) / 2.
}
fn hue(c: u32) -> Hsla {
    rgba(c).into()
}
fn ink(rgb: u32, alpha: f32) -> Hsla {
    hue((rgb << 8) | ((alpha.clamp(0., 1.) * 255.).round() as u32))
}
fn name_lt(a: u8, b: u8) -> bool {
    IDS[a as usize] < IDS[b as usize]
}
fn when(i: usize, default: bool) -> (f32, f32) {
    if default && i == 26 {
        (9.5, 0.9)
    } else if default && i == 27 {
        (10.5, 0.7)
    } else {
        (CALLS[i].2, CALLS[i].3)
    }
}
fn cost_of(i: usize) -> f32 {
    match CALLS[i].0 {
        12 => 0.,
        0 => 0.021,
        _ => 0.004 + ((i * 37) % 7) as f32 * 0.001,
    }
}
fn beats(id: u8, default: bool) -> &'static [(f32, u8, &'static str)] {
    match id {
        0 => &LEAD,
        1 => &RESEARCH,
        2 => &ANALYST,
        3 => {
            if default {
                &CODER_D
            } else {
                &CODER_C
            }
        }
        4 => &WRITER,
        _ => &[],
    }
}
fn agent_at(id: u8, e: f32, default: bool) -> Option<(u8, &'static str)> {
    let rows = beats(id, default);
    if rows.is_empty() {
        return None;
    }
    let r = phase_of(e);
    let mut cur = rows[0];
    for beat in rows {
        if r >= beat.0 {
            cur = *beat;
        }
    }
    Some((cur.1, cur.2))
}
fn money(v: f32) -> String {
    let t = v.abs();
    let n = if t > 0. && t < 0.005 {
        "<$0.01".to_string()
    } else if t < 10. {
        format!("${t:.2}")
    } else {
        format!("${}", t.round() as i64)
    };
    if v < 0. && n != "$0.00" {
        format!("-{n}")
    } else {
        n
    }
}
fn dur_text(ms: f32) -> String {
    if ms < 1000. {
        format!("{}ms", ms.round() as i32)
    } else if ms < 60_000. {
        format!("{:.1}s", ms / 1000.)
    } else {
        let m = (ms / 60_000.).floor() as i32;
        format!("{m}m {:02}s", ((ms / 1000.) as i32) % 60)
    }
}
fn costs(e: f32, default: bool) -> [f32; 13] {
    let n = (e / CYCLE).floor();
    let r = phase_of(e);
    let (mut base, mut part) = ([0f32; 13], [0f32; 13]);
    for i in 0..CALLS.len() {
        let oe = cost_of(i);
        base[CALLS[i].0 as usize] += oe;
        if when(i, default).0 <= r {
            part[CALLS[i].0 as usize] += oe;
        }
    }
    let mut out = [0f32; 13];
    for i in 0..13 {
        out[i] = n * base[i] + part[i];
    }
    out
}
struct Past {
    from: u8,
    to: u8,
    label: &'static str,
    ms: f32,
    st: u8,
    f: f32,
}
fn history(e: f32, default: bool) -> Vec<Past> {
    let hi = (e / CYCLE).floor() as i32;
    let mut rows = Vec::new();
    for cyc in (hi - 4).max(0)..=hi {
        for i in 0..CALLS.len() {
            let (at, dur) = when(i, default);
            let f = cyc as f32 * CYCLE + at;
            if f > e || !up(CALLS[i].0, e) || !up(CALLS[i].1, e) {
                continue;
            }
            let st = if e + 1e-3 < f + dur {
                1
            } else if CALLS[i].5 {
                3
            } else {
                2
            };
            rows.push(Past {
                from: CALLS[i].0,
                to: CALLS[i].1,
                label: CALLS[i].4,
                ms: dur * 1000.,
                st,
                f,
            });
        }
    }
    rows.sort_by(|a, b| a.f.total_cmp(&b.f));
    rows
}
fn circ_mean(vals: &[f32]) -> f32 {
    let (s, c) = vals.iter().fold((0f32, 0f32), |(s, c), v| {
        (s + (v * TAU).sin(), c + (v * TAU).cos())
    });
    (s.atan2(c) / TAU).rem_euclid(1.)
}
fn ellipse_at(cx: f32, cy: f32, rx: f32, ry: f32, t: f32) -> (f32, f32) {
    let mut cum = [0f32; 241];
    let (mut px, mut py) = (cx, cy - ry);
    for s in 1..=240 {
        let th = -PI / 2. + s as f32 / 240. * TAU;
        let (x, y) = (cx + rx * th.cos(), cy + ry * th.sin());
        cum[s] = cum[s - 1] + (x - px).hypot(y - py);
        px = x;
        py = y;
    }
    let dist = t.rem_euclid(1.) * cum[240].max(1.);
    let mut i = 1;
    while i < 240 && cum[i] < dist {
        i += 1;
    }
    let f = (dist - cum[i - 1]) / (cum[i] - cum[i - 1]).max(1e-4);
    let th = -PI / 2. + (i as f32 - 1. + f) / 240. * TAU;
    (cx + rx * th.cos(), cy + ry * th.sin())
}
#[derive(Clone, Copy)]
struct Spot {
    x: f32,
    y: f32,
    ring: u8,
}
struct Lay {
    spots: [Option<Spot>; 13],
    size: [f32; 13],
    pop: [f32; 13],
    draw: [f32; 13],
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    ix: f32,
    iy: f32,
}
fn layout(stripe: bool) -> Lay {
    let (w, h, narrow) = (STAGE_W, STAGE_H, STAGE_W < 520.);
    let (lead_s, agent_s, tool_s, user_s) = if narrow {
        (42., 34., 28., 28.)
    } else {
        (56., 46., 34., 34.)
    };
    let pad = if narrow { 28. } else { 48. };
    let inset = tool_s / 2. + pad;
    let top = tool_s / 2. + if narrow { 40. } else { 46. };
    let (cx, rx) = (w / 2., (w / 2. - inset).max(40.));
    let ry = ((h - top * 2.) / 2.).max(40.);
    let cy = top + ry;
    let (ix, iy) = (0.5, if narrow { 0.64 } else { 0.5 });
    let mut spots: [Option<Spot>; 13] = [None; 13];
    let mut size = [tool_s; 13];
    let mut pop = [0f32; 13];
    let mut draw = [0f32; 13];
    spots[0] = Some(Spot {
        x: cx,
        y: cy,
        ring: 0,
    });
    draw[0] = -1.;
    size[0] = lead_s;
    size[12] = user_s;
    let agents = [1u8, 2, 3, 4];
    let mut ang = [0f32; 13];
    for (i, id) in agents.iter().enumerate() {
        let t = (i as f32 + 0.5) / agents.len() as f32;
        ang[*id as usize] = t;
        let (x, y) = ellipse_at(cx, cy, rx * ix, ry * iy, t);
        spots[*id as usize] = Some(Spot { x, y, ring: 1 });
        draw[*id as usize] = 140. + i as f32 * 90.;
        pop[*id as usize] = draw[*id as usize] + 260.;
        size[*id as usize] = agent_s;
    }
    let leaves: Vec<u8> = [5u8, 6, 7, 8, 9, 10, 11, 12]
        .into_iter()
        .filter(|id| *id != 10 || stripe)
        .collect();
    let mut prefs = Vec::new();
    for (i, id) in leaves.iter().enumerate() {
        let mut angs = Vec::new();
        for &(a, b) in &EDGES {
            let other = if a == *id {
                b
            } else if b == *id {
                a
            } else {
                continue;
            };
            if (1..5).contains(&other) {
                angs.push(ang[other as usize]);
            }
        }
        let pref = if !angs.is_empty() {
            circ_mean(&angs)
        } else if NODES[*id as usize].kind == USER {
            0.
        } else {
            (i as f32 + 0.5) / leaves.len().max(1) as f32
        };
        prefs.push((*id, pref, i));
    }
    prefs.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)));
    let count = prefs.len();
    if count > 0 {
        let shift = circ_mean(
            &prefs
                .iter()
                .enumerate()
                .map(|(i, leaf)| leaf.1 - i as f32 / count as f32)
                .collect::<Vec<_>>(),
        );
        for (i, leaf) in prefs.iter().enumerate() {
            let (x, y) = ellipse_at(cx, cy, rx, ry, shift + i as f32 / count as f32);
            spots[leaf.0 as usize] = Some(Spot { x, y, ring: 2 });
        }
        let mut order: Vec<(u8, f32)> = prefs
            .iter()
            .enumerate()
            .map(|(i, leaf)| (leaf.0, (shift + i as f32 / count as f32).rem_euclid(1.)))
            .collect();
        order.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (i, (id, _)) in order.iter().enumerate() {
            draw[*id as usize] = 620. + i as f32 * 70.;
            pop[*id as usize] = draw[*id as usize] + 260.;
        }
    }
    let sep = if narrow { (64., 76.) } else { (96., 84.) };
    let gap = (w * 0.12).min(96.);
    let clear = |spots: &[Option<Spot>; 13], id: usize, p: (f32, f32), sx: f32, sy: f32| {
        spots.iter().enumerate().all(|(n, s)| {
            n == id
                || s.map(|s| (s.x - p.0).abs() > sx || (s.y - p.1).abs() > sy)
                    .unwrap_or(true)
        })
    };
    for id in leaves.clone() {
        let Some(mut spot) = spots[id as usize] else {
            continue;
        };
        if clear(
            &spots,
            id as usize,
            (spot.x, spot.y),
            sep.0 * 0.8,
            sep.1 * 0.8,
        ) {
            continue;
        }
        let ang = (spot.y - cy).atan2(spot.x - cx);
        'search: for step in 1..=15 {
            let dist = step as f32 * 8.;
            for off in [0., 0.5, -0.5, 1., -1., 1.6, -1.6] {
                let cand = (
                    spot.x + (ang + off).cos() * dist,
                    spot.y + (ang + off).sin() * dist,
                );
                if cand.0 < inset
                    || cand.0 > w - inset
                    || cand.1 < top
                    || cand.1 > h - top
                    || !clear(&spots, id as usize, cand, sep.0 * 0.8, sep.1 * 0.8)
                {
                    continue;
                }
                spot.x = cand.0;
                spot.y = cand.1;
                break 'search;
            }
        }
        spots[id as usize] = Some(spot);
    }
    for id in leaves {
        let Some(mut spot) = spots[id as usize] else {
            continue;
        };
        let mut parent = None;
        for &(a, b) in &EDGES {
            let other = if a == id {
                b
            } else if b == id {
                a
            } else {
                continue;
            };
            if let Some(s) = spots[other as usize] {
                if s.ring == 1 {
                    parent = Some(s);
                    break;
                }
                if s.ring == 0 && parent.is_none() {
                    parent = Some(s);
                }
            }
        }
        let Some(parent) = parent else { continue };
        let free = |p: (f32, f32)| clear(&spots, id as usize, p, sep.0, sep.1);
        let (dx, dy) = ((spot.x - parent.x).abs(), (spot.y - parent.y).abs());
        if dx < 8. || (dx < gap && free((parent.x, spot.y))) {
            spot.x = parent.x;
        } else if dy < 8. || (dy < gap && free((spot.x, parent.y))) {
            spot.y = parent.y;
        }
        spots[id as usize] = Some(spot);
    }
    Lay {
        spots,
        size,
        pop,
        draw,
        cx,
        cy,
        rx,
        ry,
        ix,
        iy,
    }
}
#[derive(Clone, Copy)]
struct Samp {
    pts: [(f32, f32); 16],
    n: usize,
    cum: [f32; 16],
    len: f32,
    curved: bool,
    a: (f32, f32),
    b: (f32, f32),
    m: (f32, f32),
    c1: (f32, f32),
    c2: (f32, f32),
    z: (f32, f32),
}
impl Samp {
    fn at(&self, t: f32) -> (f32, f32) {
        if self.n < 2 {
            return self.a;
        }
        let dist = t.clamp(0., 1.) * self.len;
        let mut i = 1;
        while i + 1 < self.n && self.cum[i] < dist {
            i += 1;
        }
        let f =
            ((dist - self.cum[i - 1]) / (self.cum[i] - self.cum[i - 1]).max(1e-4)).clamp(0., 1.);
        let (p, q) = (self.pts[i - 1], self.pts[i]);
        (p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f)
    }
}
fn push_pt(s: &mut Samp, p: (f32, f32)) {
    if s.n >= 16 {
        return;
    }
    if s.n > 0 {
        let prev = s.pts[s.n - 1];
        s.cum[s.n] = s.cum[s.n - 1] + (p.0 - prev.0).hypot(p.1 - prev.1);
    }
    s.pts[s.n] = p;
    s.n += 1;
    s.len = s.cum[s.n - 1];
}
fn ortho(start: (f32, f32), end: (f32, f32), vh: bool) -> Samp {
    let mut s = Samp {
        pts: [(0., 0.); 16],
        n: 0,
        cum: [0.; 16],
        len: 0.,
        curved: false,
        a: start,
        b: start,
        m: end,
        c1: start,
        c2: end,
        z: end,
    };
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let rad = 8f32.min(dx.abs()).min(dy.abs());
    if dx.abs() < 1. || dy.abs() < 1. || rad < 0.5 {
        push_pt(&mut s, start);
        push_pt(&mut s, end);
        return s;
    }
    let (sx, sy) = (sign(dx), sign(dy));
    let corner = if vh {
        (start.0, end.1)
    } else {
        (end.0, start.1)
    };
    let before = if vh {
        (corner.0, corner.1 - sy * rad)
    } else {
        (corner.0 - sx * rad, corner.1)
    };
    let after = if vh {
        (corner.0 + sx * rad, corner.1)
    } else {
        (corner.0, corner.1 + sy * rad)
    };
    s.curved = true;
    s.b = before;
    s.m = after;
    s.z = end;
    s.c1 = (
        before.0 + (2. / 3.) * (corner.0 - before.0),
        before.1 + (2. / 3.) * (corner.1 - before.1),
    );
    s.c2 = (
        after.0 + (2. / 3.) * (corner.0 - after.0),
        after.1 + (2. / 3.) * (corner.1 - after.1),
    );
    push_pt(&mut s, start);
    push_pt(&mut s, before);
    for step in 1..=6 {
        let t = step as f32 / 6.;
        let u = 1. - t;
        push_pt(
            &mut s,
            (
                u * u * before.0 + 2. * u * t * corner.0 + t * t * after.0,
                u * u * before.1 + 2. * u * t * corner.1 + t * t * after.1,
            ),
        );
    }
    push_pt(&mut s, end);
    s
}
struct Route {
    a: u8,
    b: u8,
    samp: Samp,
}
fn build_routes(
    pos: &[Option<(f32, f32, u8)>; 13],
    size: &[f32; 13],
    center: (f32, f32),
) -> Vec<Route> {
    struct Plan {
        src: u8,
        dst: u8,
        p: (f32, f32),
        q: (f32, f32),
        turn: u8,
        op: f32,
        oq: f32,
    }
    struct Fan {
        node: u8,
        side: u8,
        plan: usize,
        end_p: bool,
        order: f32,
    }
    let mut plans = Vec::new();
    let mut fans = Vec::new();
    let hits = |poly: [(f32, f32); 3], skip_a: u8, skip_b: u8| {
        let mut n = 0;
        for i in 0..13 {
            if i as u8 == skip_a || i as u8 == skip_b {
                continue;
            }
            let Some((x, y, _)) = pos[i] else { continue };
            let rad = size[i] / 2. + 6.;
            for seg in poly.windows(2) {
                let (a, b) = (seg[0], seg[1]);
                if x > a.0.min(b.0) - rad
                    && x < a.0.max(b.0) + rad
                    && y > a.1.min(b.1) - rad
                    && y < a.1.max(b.1) + rad
                {
                    n += 1;
                }
            }
        }
        n
    };
    for &(a, b) in &EDGES {
        let (Some(pa), Some(pb)) = (pos[a as usize], pos[b as usize]) else {
            continue;
        };
        let forward = pa.2 < pb.2 || (pa.2 == pb.2 && name_lt(a, b));
        let (src, dst, p, q) = if forward {
            (a, b, (pa.0, pa.1), (pb.0, pb.1))
        } else {
            (b, a, (pb.0, pb.1), (pa.0, pa.1))
        };
        let p_ring = if forward { pa.2 } else { pb.2 };
        let q_ring = if forward { pb.2 } else { pa.2 };
        let turn = if (q.0 - p.0).abs() < 1. {
            0
        } else if (q.1 - p.1).abs() < 1. {
            1
        } else {
            let outward = sign(q.0 - p.0) == sign(p.0 - center.0) || (p.0 - center.0).abs() < 1.;
            let prefer = if p_ring == 0 {
                2
            } else if p_ring == q_ring || outward {
                3
            } else {
                2
            };
            let alt = if prefer == 2 { 3 } else { 2 };
            let poly = |mode: u8| {
                let mid = if mode == 2 { (p.0, q.1) } else { (q.0, p.1) };
                [p, mid, q]
            };
            if hits(poly(prefer), src, dst) > hits(poly(alt), src, dst) {
                alt
            } else {
                prefer
            }
        };
        let vertical_first = turn == 0 || turn == 2;
        let vertical_into = turn == 0 || turn == 3;
        let src_len = if vertical_first {
            (q.1 - p.1).abs()
        } else {
            (q.0 - p.0).abs()
        };
        let dst_len = if vertical_first {
            (q.0 - p.0).abs()
        } else {
            (q.1 - p.1).abs()
        };
        let src_sign = if turn <= 1 {
            0.
        } else if vertical_first {
            sign(q.0 - p.0)
        } else {
            sign(q.1 - p.1)
        };
        let dst_sign = if turn <= 1 {
            0.
        } else if vertical_into {
            sign(p.0 - q.0)
        } else {
            sign(p.1 - q.1)
        };
        let src_side = if vertical_first {
            if q.1 > p.1 {
                2
            } else {
                0
            }
        } else if q.0 > p.0 {
            1
        } else {
            3
        };
        let dst_side = if vertical_into {
            if p.1 > q.1 {
                2
            } else {
                0
            }
        } else if p.0 > q.0 {
            1
        } else {
            3
        };
        let plan = plans.len();
        plans.push(Plan {
            src,
            dst,
            p,
            q,
            turn,
            op: 0.,
            oq: 0.,
        });
        fans.push(Fan {
            node: src,
            side: src_side,
            plan,
            end_p: true,
            order: src_sign * (1e5 - src_len),
        });
        fans.push(Fan {
            node: dst,
            side: dst_side,
            plan,
            end_p: false,
            order: dst_sign * (1e5 - dst_len),
        });
    }
    fans.sort_by(|a, b| {
        a.node
            .cmp(&b.node)
            .then(a.side.cmp(&b.side))
            .then(a.order.total_cmp(&b.order))
    });
    let mut i = 0;
    while i < fans.len() {
        let mut j = i + 1;
        while j < fans.len() && fans[j].node == fans[i].node && fans[j].side == fans[i].side {
            j += 1;
        }
        if j - i >= 2 {
            let step = 8f32.min(size[fans[i].node as usize] * 0.6 / (j - i - 1) as f32);
            for (k, fan) in fans[i..j].iter().enumerate() {
                let off = (k as f32 - (j - i - 1) as f32 / 2.) * step;
                if fan.end_p {
                    plans[fan.plan].op = off;
                } else {
                    plans[fan.plan].oq = off;
                }
            }
        }
        i = j;
    }
    plans
        .into_iter()
        .map(|plan| {
            let samp = match plan.turn {
                0 => {
                    let x = plan.p.0 + if plan.op != 0. { plan.op } else { plan.oq };
                    ortho((x, plan.p.1), (x, plan.q.1), true)
                }
                1 => {
                    let y = plan.p.1 + if plan.op != 0. { plan.op } else { plan.oq };
                    ortho((plan.p.0, y), (plan.q.0, y), false)
                }
                2 => ortho(
                    (plan.p.0 + plan.op, plan.p.1),
                    (plan.q.0, plan.q.1 + plan.oq),
                    true,
                ),
                _ => ortho(
                    (plan.p.0, plan.p.1 + plan.op),
                    (plan.q.0 + plan.oq, plan.q.1),
                    false,
                ),
            };
            Route {
                a: plan.src,
                b: plan.dst,
                samp,
            }
        })
        .collect()
}
struct Pulse {
    from: u8,
    to: u8,
    kind: u8,
    start: f32,
    dur: f32,
    then: u8,
    call: u32,
}
struct Ripple {
    node: u8,
    kind: u8,
    start: f32,
}
struct Fx {
    pulses: Vec<Pulse>,
    ripples: Vec<Ripple>,
    hot: Vec<(u8, u8, f32)>,
    flash: [f32; 13],
}
fn pulse_dur(from: u8, to: u8, at: f32, off: &Lay, on: &Lay) -> f32 {
    let lay = if stripe_on(at) { on } else { off };
    let (Some(a), Some(b)) = (lay.spots[from as usize], lay.spots[to as usize]) else {
        return 800.;
    };
    ((a.x - b.x).hypot(a.y - b.y) * 1.15 / 0.3).clamp(520., 1200.)
}
fn simulate(now: f32, default: bool) -> Fx {
    let e = script_secs(now);
    let (off, on) = (layout(false), layout(true));
    let hi = (e / CYCLE).floor() as i32;
    struct Ev {
        t: f32,
        finish: bool,
        cyc: i32,
        idx: u16,
    }
    let mut events = Vec::new();
    for cyc in (hi - 4).max(0)..=hi {
        for i in 0..CALLS.len() {
            let (at, dur) = when(i, default);
            let f = cyc as f32 * CYCLE + at;
            if f > e || !up(CALLS[i].0, f) || !up(CALLS[i].1, f) {
                continue;
            }
            let start = (DELAY + f) * 1000.;
            let end = (DELAY + f + dur) * 1000.;
            if f <= 0. {
                if f + dur <= e {
                    events.push(Ev {
                        t: end,
                        finish: true,
                        cyc,
                        idx: i as u16,
                    });
                }
            } else {
                events.push(Ev {
                    t: start,
                    finish: false,
                    cyc,
                    idx: i as u16,
                });
                if f + dur <= e {
                    events.push(Ev {
                        t: end,
                        finish: true,
                        cyc,
                        idx: i as u16,
                    });
                }
            }
        }
    }
    events.sort_by(|a, b| a.t.total_cmp(&b.t).then(a.finish.cmp(&b.finish)));
    let mut live: Vec<Pulse> = Vec::new();
    let mut ripples = Vec::new();
    let mut hot = Vec::new();
    let mut flash = [0f32; 13];
    let mut ei = 0;
    let mut guard = 0;
    while guard < 4000 {
        guard += 1;
        let ev_t = events.get(ei).map(|ev| ev.t).unwrap_or(f32::MAX);
        let mut pulse_i = None;
        let mut pulse_t = f32::MAX;
        for (i, pulse) in live.iter().enumerate() {
            let end = pulse.start + pulse.dur;
            if end < pulse_t {
                pulse_t = end;
                pulse_i = Some(i);
            }
        }
        if ev_t.min(pulse_t) > now + 60. {
            break;
        }
        if pulse_t < ev_t {
            let pulse = live.remove(pulse_i.unwrap());
            let t = pulse.start + pulse.dur;
            if t > now - 800. {
                ripples.push(Ripple {
                    node: pulse.to,
                    kind: pulse.kind,
                    start: t,
                });
            }
            if pulse.kind == ERR && t + 1500. > now {
                hot.push((pulse.from, pulse.to, t + 1500.));
                if default {
                    flash[pulse.to as usize] = t + 1500.;
                }
            }
            if (pulse.kind == REQ || pulse.kind == ASK) && pulse.then != 0 {
                let back = if pulse.then == 3 {
                    ERR
                } else if pulse.to == 12 {
                    ASKRES
                } else {
                    RES
                };
                let start = t + 90.;
                live.push(Pulse {
                    from: pulse.to,
                    to: pulse.from,
                    kind: back,
                    start,
                    dur: pulse_dur(pulse.to, pulse.from, script_secs(start), &off, &on),
                    then: 0,
                    call: pulse.call,
                });
            }
        } else {
            let ev = &events[ei];
            let key = ((ev.cyc as u32) << 8) | ev.idx as u32;
            let call = CALLS[ev.idx as usize];
            let (at, _) = when(ev.idx as usize, default);
            let f = ev.cyc as f32 * CYCLE + at;
            if ev.finish {
                let st = if call.5 { 3 } else { 2 };
                if let Some(pulse) = live
                    .iter_mut()
                    .find(|p| p.call == key && (p.kind == REQ || p.kind == ASK))
                {
                    pulse.then = st;
                } else {
                    let back = if st == 3 {
                        ERR
                    } else if call.1 == 12 {
                        ASKRES
                    } else {
                        RES
                    };
                    live.push(Pulse {
                        from: call.1,
                        to: call.0,
                        kind: back,
                        start: ev.t,
                        dur: pulse_dur(call.1, call.0, script_secs(ev.t), &off, &on),
                        then: 0,
                        call: key,
                    });
                }
            } else {
                let kind = if call.1 == 12 { ASK } else { REQ };
                live.push(Pulse {
                    from: call.0,
                    to: call.1,
                    kind,
                    start: ev.t,
                    dur: pulse_dur(call.0, call.1, f, &off, &on),
                    then: 0,
                    call: key,
                });
            }
            ei += 1;
        }
    }
    live.retain(|p| p.start < now + 60. && now < p.start + p.dur + 20.);
    ripples.retain(|r| now < r.start + 720. && r.start <= now + 60.);
    hot.retain(|h| h.2 > now);
    Fx {
        pulses: live,
        ripples,
        hot,
        flash,
    }
}
struct Skin {
    default: bool,
    panel: Hsla,
    card: Hsla,
    tray: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    fill: Hsla,
    link: u32,
    link_a: f32,
    pulse: u32,
    ok: u32,
    warn: u32,
    danger: u32,
    warn_bg: Hsla,
    warn_fg: Hsla,
    danger_bg: Hsla,
    danger_fg: Hsla,
    ok_bg: Hsla,
    ok_fg: Hsla,
    brand_bg: Hsla,
    brand_fg: Hsla,
    user_bg: Hsla,
    user_fg: Hsla,
    breath: u32,
    breath_a: f32,
    breath_out: f32,
    shadow: Vec<BoxShadow>,
    lift: Vec<BoxShadow>,
    pop: Vec<BoxShadow>,
    radius: f32,
    title: FontWeight,
}
fn sh(y: f32, blur: f32, spread: f32, c: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(c))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}
fn skin(look: Look) -> Skin {
    let d = look == Look::Default;
    if d {
        Skin {
            default: true,
            panel: hue(0xffffffff),
            card: hue(0xffffffff),
            tray: hue(0xf0f0f0ff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0x8a8a8aff),
            line: hue(0xecececff),
            fill: hue(0xf5f5f5ff),
            link: 0x83c7fe,
            link_a: 1.,
            pulse: 0x4fb0fe,
            ok: 0x1e8a4f,
            warn: 0xe8b000,
            danger: 0xf04438,
            warn_bg: hue(0xfff1e0ff),
            warn_fg: hue(0xb25e00ff),
            danger_bg: hue(0xfdeceaff),
            danger_fg: hue(0xc4320aff),
            ok_bg: hue(0xe6f6edff),
            ok_fg: hue(0x1e8a4fff),
            brand_bg: hue(0xeaf1ffff),
            brand_fg: hue(0x2456d6ff),
            user_bg: hue(0x171717ff),
            user_fg: hue(0xffffffff),
            breath: 0x0190fe,
            breath_a: 0.17,
            breath_out: 0.03,
            shadow: vec![sh(0., 0., 1., 0xecececff), sh(1., 2., 0., 0x0000000a)],
            lift: vec![
                sh(0., 0., 4., 0xf0f0f0ff),
                sh(0., 0., 5., 0xecececff),
                sh(4., 12., -4., 0x00000024),
            ],
            pop: vec![sh(0., 0., 1., 0xecececff), sh(16., 32., -12., 0x00000033)],
            radius: 16.,
            title: FontWeight::SEMIBOLD,
        }
    } else {
        Skin {
            default: false,
            panel: hue(0xffffffff),
            card: hue(0xffffffff),
            tray: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            fill: hue(0x0000000f),
            link: 0x000000,
            link_a: 0.07,
            pulse: 0x0060e2,
            ok: 0x30a465,
            warn: 0xe6c24d,
            danger: 0xf04438,
            warn_bg: hue(0xff9c0029),
            warn_fg: hue(0xb25e00ff),
            danger_bg: hue(0xf52b0018),
            danger_fg: hue(0xd72400da),
            ok_bg: hue(0x00a43319),
            ok_fg: hue(0x007d2ee0),
            brand_bg: hue(0x008ff519),
            brand_fg: hue(0x006dcbf2),
            user_bg: hue(0x000000e0),
            user_fg: hue(0xfcfcfcff),
            breath: 0x0060e2,
            breath_a: 0.12,
            breath_out: 0.02,
            shadow: vec![
                sh(0., 0., 0.5, 0x0000000f),
                sh(1., 1., -1., 0x0000001a),
                sh(1., 2., 0., 0x0000000d),
            ],
            lift: vec![
                sh(0., 0., 0.5, 0x00000014),
                sh(1., 2., 0., 0x0000000f),
                sh(4., 12., -4., 0x0000001f),
            ],
            pop: vec![
                sh(0., 0., 0.5, 0x00000014),
                sh(12., 28., -10., 0x0000002e),
                sh(1., 2., 0., 0x0000000d),
            ],
            radius: 10.,
            title: FontWeight::MEDIUM,
        }
    }
}
fn pt(origin: Point<Pixels>, p: (f32, f32)) -> Point<Pixels> {
    point(origin.x + px(p.0), origin.y + px(p.1))
}
fn rounded(mut path: PathBuilder) -> PathBuilder {
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}
fn paint(window: &mut Window, path: PathBuilder, color: Hsla) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn add_oval(path: &mut PathBuilder, origin: Point<Pixels>, c: (f32, f32), rx: f32, ry: f32) {
    let (kx, ky) = (0.55228475 * rx, 0.55228475 * ry);
    let p = |x: f32, y: f32| pt(origin, (c.0 + x, c.1 + y));
    path.move_to(p(rx, 0.));
    path.cubic_bezier_to(p(0., ry), p(rx, ky), p(kx, ry));
    path.cubic_bezier_to(p(-rx, 0.), p(-kx, ry), p(-rx, ky));
    path.cubic_bezier_to(p(0., -ry), p(-rx, -ky), p(-kx, -ry));
    path.cubic_bezier_to(p(rx, 0.), p(kx, -ry), p(rx, -ky));
    path.close();
}
fn add_circle(path: &mut PathBuilder, origin: Point<Pixels>, c: (f32, f32), r: f32) {
    add_oval(path, origin, c, r, r);
}
fn mark_rgb(kind: u8, res_ok: bool, sk: &Skin) -> u32 {
    match kind {
        ASK | ASKRES => sk.warn,
        ERR => sk.danger,
        RES if res_ok => sk.ok,
        _ => sk.pulse,
    }
}
fn paint_graph(
    bounds: Bounds<Pixels>,
    now: f32,
    bodies: [Body; 13],
    focus: Option<u8>,
    sk: &Skin,
    window: &mut Window,
) {
    let e = script_secs(now);
    let lay = layout(stripe_on(e));
    let origin = bounds.origin;
    let mut pos: [Option<(f32, f32, u8)>; 13] = [None; 13];
    for i in 0..13 {
        if let Some(spot) = lay.spots[i] {
            let b = bodies[i];
            pos[i] = Some((
                if b.on { b.x } else { spot.x },
                if b.on { b.y } else { spot.y },
                spot.ring,
            ));
        }
    }
    if pos[10].is_none() && bodies[10].on && stripe_alpha(e) > 0. {
        pos[10] = Some((bodies[10].x, bodies[10].y, 2));
    }
    let halo = ease_out((now / 1200.).clamp(0., 1.));
    if halo > 0.01 {
        let mut fill = PathBuilder::fill();
        add_oval(
            &mut fill,
            origin,
            (lay.cx, lay.cy),
            lay.rx * lay.ix * 0.9,
            lay.ry * lay.iy * 0.9,
        );
        paint(
            window,
            fill,
            ink(0x0190fe, (if sk.default { 0.20 } else { 0.16 }) * halo),
        );
    }
    let routes = build_routes(&pos, &lay.size, (lay.cx, lay.cy));
    let fx = simulate(now, sk.default);
    let rows = history(e, sk.default);
    let mut heat = [0i32; 15];
    let mut last = [-1e9f32; 15];
    let mut max_heat = 1i32;
    for (ei, &(a, b)) in EDGES.iter().enumerate() {
        for row in &rows {
            if (row.from == a && row.to == b) || (row.from == b && row.to == a) {
                last[ei] = last[ei].max(row.f);
                if row.f > e - 20. {
                    heat[ei] += 1;
                }
            }
        }
        max_heat = max_heat.max(heat[ei]);
    }
    for (ei, route) in routes.iter().enumerate() {
        let (a, b) = (route.a, route.b);
        let key = EDGES
            .iter()
            .position(|&(u, v)| (u == a && v == b) || (u == b && v == a))
            .unwrap_or(ei.min(14));
        let ask = agent_at(a, e, sk.default).map(|s| s.0) == Some(WAITING)
            && NODES[b as usize].kind == USER
            || agent_at(b, e, sk.default).map(|s| s.0) == Some(WAITING)
                && NODES[a as usize].kind == USER;
        let err = fx
            .hot
            .iter()
            .any(|h| now < h.2 && ((h.0 == a && h.1 == b) || (h.0 == b && h.1 == a)));
        let live = fx
            .pulses
            .iter()
            .any(|p| (p.from == a && p.to == b) || (p.from == b && p.to == a));
        let mut alpha = if sk.default { 0.75 } else { 1. };
        let mut rgb = sk.link;
        let mut width = if sk.default { 1.25 } else { 1.5 };
        if sk.default && heat[key] > 0 {
            width = 1.25 + 2.75 * (heat[key] as f32 / max_heat as f32).sqrt();
        }
        if sk.default && (last[key] < 0. || e - last[key] > 6.) {
            alpha = 0.38;
        }
        if live && sk.default {
            alpha = 1.;
        }
        if ask {
            rgb = sk.warn;
            alpha = 0.9;
        }
        if err {
            rgb = sk.danger;
            alpha = 1.;
        }
        if focus.is_some() {
            alpha = if focus == Some(a) || focus == Some(b) {
                1.
            } else {
                0.1
            };
        }
        let delay = if a == 10 || b == 10 {
            (DELAY + (e / CYCLE).floor() * CYCLE + 4.8) * 1000.
        } else {
            lay.draw[a as usize].max(lay.draw[b as usize]).max(0.)
        };
        let mut reveal = ((now - delay) / 560.).clamp(0., 1.);
        if (a == 10 || b == 10) && !stripe_on(e) {
            reveal = stripe_alpha(e);
        }
        if reveal <= 0. || route.samp.len < 0.5 {
            continue;
        }
        let shown = (route.samp.len * ease_out(reveal)).max(0.4);
        let mut path = if reveal >= 0.999 {
            rounded(PathBuilder::stroke(px(width)))
        } else {
            rounded(PathBuilder::stroke(px(width)).dash_array(&[px(shown), px(8000.)]))
        };
        path.move_to(pt(origin, route.samp.a));
        if route.samp.curved {
            path.line_to(pt(origin, route.samp.b));
            path.cubic_bezier_to(
                pt(origin, route.samp.m),
                pt(origin, route.samp.c1),
                pt(origin, route.samp.c2),
            );
            path.line_to(pt(origin, route.samp.z));
        } else {
            path.line_to(pt(origin, route.samp.z));
        }
        let coat = if rgb == sk.link { sk.link_a } else { 1. };
        paint(window, path, ink(rgb, coat * alpha));
    }
    let dim = if focus.is_some() { 0.25 } else { 1. };
    for pulse in &fx.pulses {
        let s = (now - pulse.start) / pulse.dur;
        if !(0. ..1.).contains(&s) {
            continue;
        }
        let Some(route) = routes.iter().find(|r| {
            (r.a == pulse.from && r.b == pulse.to) || (r.a == pulse.to && r.b == pulse.from)
        }) else {
            continue;
        };
        let op = (1f32)
            .min(s * 7.)
            .min((1. - s) * if sk.default { 7. } else { 4. })
            * dim;
        if sk.default {
            paint_dots(window, origin, route, pulse, s, op, sk);
        } else {
            paint_streak(window, origin, route, pulse, s, op, sk);
        }
    }
    for ripple in &fx.ripples {
        let age = (now - ripple.start) / 720.;
        if !(0. ..1.).contains(&age) {
            continue;
        }
        let Some((x, y, _)) = pos[ripple.node as usize] else {
            continue;
        };
        let g = ease_out(age);
        let r = lay.size[ripple.node as usize] / 2. + 1. + g * 13.;
        let width = if ripple.kind == ERR {
            if sk.default {
                2.
            } else {
                1.5
            }
        } else if sk.default {
            1.25
        } else {
            1.
        };
        let mut path = rounded(PathBuilder::stroke(px(width)));
        add_circle(&mut path, origin, (x, y), r);
        let rgb = mark_rgb(ripple.kind, !sk.default, sk);
        let coat = if !sk.default && rgb == sk.pulse { 0.8 } else { 1. };
        paint(window, path, ink(rgb, 0.55 * (1. - g) * dim * coat));
    }
    if !sk.default {
        let turn = (now / 1200.).rem_euclid(1.) * TAU;
        for i in 0..5 {
            let Some((st, _)) = agent_at(i as u8, e, false) else {
                continue;
            };
            if st != WAITING && st != ST_ERR {
                continue;
            }
            let Some((x, y, _)) = pos[i] else { continue };
            let mut path = rounded(PathBuilder::stroke(px(1.)));
            let radius = lay.size[i] / 2.;
            for step in 0..=28 {
                let a = turn + 40f32.to_radians() + 320f32.to_radians() * step as f32 / 28.;
                let p = (x + radius * a.cos(), y + radius * a.sin());
                if step == 0 {
                    path.move_to(pt(origin, p));
                } else {
                    path.line_to(pt(origin, p));
                }
            }
            paint(
                window,
                path,
                ink(if st == WAITING { sk.warn } else { sk.danger }, 0.95),
            );
        }
    }
}
fn paint_streak(
    window: &mut Window,
    origin: Point<Pixels>,
    route: &Route,
    pulse: &Pulse,
    s: f32,
    op: f32,
    sk: &Skin,
) {
    let h = ease_sine(s);
    let tail = (36. / (route.samp.len.max(1.) * 1.15)).min(0.3);
    let head = h * (1. + tail);
    let (a, b) = ((head - tail).max(0.), head.min(1.));
    let forward = route.a == pulse.from;
    let mut pts = [(0f32, 0f32); 13];
    for i in 0..13 {
        let u = a + (b - a) * (i as f32 / 12.);
        pts[i] = route.samp.at(if forward { u } else { 1. - u });
    }
    let rgb = mark_rgb(pulse.kind, true, sk);
    for pass in 0..2 {
        let (width, mul) = if pass == 0 { (4., 0.2) } else { (2., 1.) };
        for i in 0..12 {
            let mut path = rounded(PathBuilder::stroke(px(width)));
            path.move_to(pt(origin, pts[i]));
            path.line_to(pt(origin, pts[i + 1]));
            paint(
                window,
                path,
                ink(
                    rgb,
                    (i as f32 / 12.) * mul * op * if rgb == sk.pulse { 0.8 } else { 1. },
                ),
            );
        }
    }
}
fn paint_dots(
    window: &mut Window,
    origin: Point<Pixels>,
    route: &Route,
    pulse: &Pulse,
    s: f32,
    op: f32,
    sk: &Skin,
) {
    let reply = matches!(pulse.kind, RES | ASKRES | ERR);
    let h = ease_sine(s);
    let forward = route.a == pulse.from;
    let along = |lag: f32| {
        let t = (h - lag).clamp(0., 1.);
        route.samp.at(if forward { t } else { 1. - t })
    };
    let rgb = mark_rgb(pulse.kind, false, sk);
    let mut glow = PathBuilder::fill();
    add_circle(&mut glow, origin, along(0.), 8.);
    paint(window, glow, ink(rgb, 0.16 * op));
    let tails: &[(f32, f32)] = if reply {
        &[(1.7, 0.45), (1.3, 0.28), (0.9, 0.14)]
    } else {
        &[(3., 0.5), (2.4, 0.34), (1.8, 0.2), (1.2, 0.1)]
    };
    for (i, (r, alpha)) in tails.iter().enumerate() {
        let mut dot = PathBuilder::fill();
        add_circle(&mut dot, origin, along((i as f32 + 1.) * 0.03), *r);
        paint(window, dot, ink(rgb, alpha * op));
    }
    let head = along(0.);
    let hr = if reply { 3.4 } else { 3.8 };
    if reply {
        let mut dot = PathBuilder::fill();
        add_circle(&mut dot, origin, head, hr);
        paint(window, dot, ink(0xffffff, op));
        let mut ring = rounded(PathBuilder::stroke(px(1.75)));
        add_circle(&mut ring, origin, head, hr);
        paint(window, ring, ink(rgb, op));
    } else {
        let mut dot = PathBuilder::fill();
        add_circle(&mut dot, origin, head, hr);
        paint(window, dot, ink(rgb, op));
    }
}
fn glyph(i: u8, s: f32) -> AnyElement {
    let raw: &[u8] = match i {
        0 | 1 | 4 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path fill='#D97757' d='M12 2.4c.5 2.4 1.5 4.2 3.2 5.8S19.2 10 21.6 10.4c-2.4.5-4.2 1.5-5.8 3.2S13.6 18 13.2 20.4c-.4-2.4-1.4-4.2-3.1-5.8S4.8 12 2.4 11.6c2.4-.5 4.2-1.5 5.8-3.2S11.6 4.8 12 2.4z'/></svg>"#,
        2 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path fill='#1C69FF' d='M12 1.5 13.4 8.2 20.2 9.6 13.4 11 12 17.8 10.6 11 3.8 9.6 10.6 8.2Z'/><path fill='#B04DFF' d='M12 6.2 12.7 9.6 16 10.4 12.7 11.2 12 14.6 11.3 11.2 8 10.4 11.3 9.6Z'/></svg>"#,
        3 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path fill='#171717' d='M8.2 4.2h3.2v6.2h2.4l-1.2 2.2H11.4v7.2H8.2v-7.2H5.6L8.2 4.2zm7.2 2.2c1.6 0 2.6 1 2.6 2.4S17 11.2 15.4 11.2h-.8v2.2h3.6v2.2h-3.6V20h-2.4V6.4h4.2z'/></svg>"#,
        5 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'><circle cx='11' cy='11' r='6.2' stroke='#4fb0fe' stroke-width='2'/><path d='M15.6 15.6 20.2 20.2' stroke='#4fb0fe' stroke-width='2' stroke-linecap='round'/></svg>"#,
        6 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path fill='#171717' d='M7 4.2h8.2L18 7v12.8H7V4.2zm2.2 3v9.4h1.8v-4.2l2.2 4.2h1.8V7.2h-1.8v4.4L11 7.2H9.2z'/></svg>"#,
        7 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='16.2' cy='7.6' r='3' fill='#FF7A59'/><circle cx='7.4' cy='14.2' r='2.1' fill='#FF7A59'/><path d='M9.2 13.2 14.2 9.2' stroke='#FF7A59' stroke-width='1.8'/></svg>"#,
        8 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'><ellipse cx='12' cy='7' rx='6.2' ry='2.3' stroke='#13b3a0' stroke-width='1.8'/><path d='M5.8 7v9.6c0 1.3 2.8 2.4 6.2 2.4s6.2-1.1 6.2-2.4V7M5.8 12c0 1.3 2.8 2.4 6.2 2.4s6.2-1.1 6.2-2.4' stroke='#13b3a0' stroke-width='1.8'/></svg>"#,
        9 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path fill='#171717' d='M12 3a9 9 0 0 0-2.8 17.6c.4.1.6-.2.6-.4v-1.4c-2.2.5-2.7-1-2.7-1-.4-.9-.9-1.2-.9-1.2-.7-.5.1-.5.1-.5.8.1 1.2.8 1.2.8.7 1.2 1.9.9 2.3.7.1-.5.3-.9.5-1.1-1.8-.2-3.6-.9-3.6-4 0-.9.3-1.6.8-2.2-.1-.2-.4-1 .1-2.1 0 0 .7-.2 2.2.8a7.6 7.6 0 0 1 4 0c1.5-1 2.2-.8 2.2-.8.4 1.1.2 1.9.1 2.1.5.6.8 1.3.8 2.2 0 3.1-1.9 3.8-3.7 4 .3.3.6.8.6 1.5v2.2c0 .2.2.5.6.4A9 9 0 0 0 12 3z'/></svg>"#,
        10 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><rect width='24' height='24' rx='6' fill='#635BFF'/><path fill='#fff' d='M11.3 9.7c-1.1-.4-1.7-.7-1.7-1.2s.4-.7 1-.7c1.1 0 2.2.4 3 .8l.4-2.2c-.7-.3-1.8-.6-3-.6-2 .0-3.4 1.2-3.4 2.8 0 2 1.2 2.8 3.2 3.6 1.2.4 1.7.8 1.7 1.3s-.4.8-1.2.8c-1 0-2.4-.5-3.4-1.1l-.4 2.3c.8.4 2 .8 3.4.8 2.2 0 3.7-1.2 3.7-3.1 0-2-1.3-2.9-3.6-3.7z'/></svg>"#,
        11 => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'><rect x='1' y='5' width='6' height='6' rx='1.2' fill='#36C5F0'/><rect x='9' y='1' width='6' height='6' rx='1.2' fill='#2EB67D'/><rect x='1' y='9' width='6' height='6' rx='1.2' fill='#E01E5A'/><rect x='9' y='9' width='6' height='6' rx='1.2' fill='#ECB22E'/></svg>"#,
        _ => br#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'><circle cx='12' cy='9' r='3.1' stroke='#fcfcfc' stroke-width='1.8'/><path d='M6.4 18.8c1.1-2.6 3.1-3.8 5.6-3.8s4.5 1.2 5.6 3.8' stroke='#fcfcfc' stroke-width='1.8' stroke-linecap='round'/></svg>"#,
    };
    svg().data(raw).size(px(s)).into_any_element()
}
fn mark(color: u32, alpha: f32) -> AnyElement {
    let hex = format!("#{color:06x}");
    let line = 0.5 * alpha;
    let raw = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' fill='none'><path d='M8 8.4 3.2 4M8 8.4l5-4.2M8 8.4l4.4 4' stroke='{hex}' stroke-width='1.2' stroke-linecap='round' opacity='{line}'/><circle cx='8' cy='8.4' r='2.4' fill='{hex}' opacity='{alpha}'/><circle cx='3.2' cy='4' r='1.6' fill='{hex}' opacity='{alpha}'/><circle cx='13' cy='4.2' r='1.6' fill='{hex}' opacity='{alpha}'/><circle cx='12.4' cy='12.4' r='1.6' fill='{hex}' opacity='{alpha}'/></svg>");
    svg().data(raw.as_bytes()).size(px(16.)).into_any_element()
}
fn badge_glyph(st: u8, fg: u32, s: f32) -> AnyElement {
    let hex = format!("#{fg:06x}");
    let raw = if st == WAITING {
        format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'><path d='M12 6.5V12L15 14.5' stroke='{hex}' stroke-width='2.8' stroke-linecap='round' stroke-linejoin='round'/></svg>")
    } else if st == ST_ERR {
        format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'><path d='M12 7V13' stroke='{hex}' stroke-width='3' stroke-linecap='round'/><path d='M12 17.5V17.6' stroke='{hex}' stroke-width='3.4' stroke-linecap='round'/></svg>")
    } else {
        format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'><path d='M5 14 8.5 17.5 19 6.5' stroke='{hex}' stroke-width='3' stroke-linecap='round' stroke-linejoin='round'/></svg>")
    };
    svg().data(raw.as_bytes()).size(px(s)).into_any_element()
}
fn arrow(out: bool, color: u32, alpha: f32) -> AnyElement {
    let (shaft, head) = if out {
        (
            "M20 12L4 12",
            "M15 17C15 17 20 13.3176 20 12C20 10.6824 15 7 15 7",
        )
    } else {
        (
            "M4 12L20 12",
            "M9 17C9 17 4 13.3176 4 12C4 10.6824 9 7 9 7",
        )
    };
    let hex = format!("#{color:06x}");
    let raw = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'><path d='{shaft}' stroke='{hex}' stroke-width='2' stroke-linecap='round' stroke-linejoin='round' opacity='{alpha}'/><path d='{head}' stroke='{hex}' stroke-width='2' stroke-linecap='round' stroke-linejoin='round' opacity='{alpha}'/></svg>");
    svg().data(raw.as_bytes()).size(px(12.)).into_any_element()
}
fn cross(color: u32, alpha: f32) -> AnyElement {
    let hex = format!("#{color:06x}");
    let raw = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'><path d='M19 5 5 19M5 5l14 14' stroke='{hex}' stroke-width='1.8' stroke-linecap='round' stroke-linejoin='round' opacity='{alpha}'/></svg>");
    svg().data(raw.as_bytes()).size(px(14.)).into_any_element()
}
fn stat(n: i32, one: &str, many: &str, sk: &Skin) -> AnyElement {
    let lh = if sk.default { 18. } else { 16. };
    div()
        .h(px(lh))
        .flex()
        .items_center()
        .line_height(px(lh))
        .child(
            div()
                .font_weight(sk.title)
                .text_color(sk.ink)
                .line_height(px(lh))
                .child(n.to_string()),
        )
        .child(
            div()
                .ml(px(4.))
                .text_color(sk.muted)
                .line_height(px(lh))
                .child(if n == 1 { one } else { many }.to_string()),
        )
        .into_any_element()
}
fn pop_at(t: f32, delay: f32) -> f32 {
    let elapsed = t * (delay + 560.);
    if elapsed < delay {
        0.
    } else {
        ease_out((elapsed - delay) / 560.)
    }
}
fn disc_shadow(kind: u8, st: Option<u8>, sk: &Skin) -> Vec<BoxShadow> {
    if sk.default && kind == AGENT {
        let edge = if st == Some(WAITING) {
            ink(sk.warn, 1.)
        } else if st == Some(ST_ERR) {
            ink(sk.danger, 1.)
        } else {
            sk.line
        };
        let w = if matches!(st, Some(WAITING | ST_ERR)) {
            5.5
        } else {
            5.
        };
        let mut v = vec![
            sh(0., 0., 4., 0xf0f0f0ff),
            BoxShadow::new(px(0.), px(0.), edge).spread_radius(px(w)),
            sh(4., 12., -4., 0x00000024),
        ];
        if st == Some(ST_ERR) {
            v.push(BoxShadow::new(px(0.), px(0.), ink(sk.danger, 0.16)).spread_radius(px(8.)));
        }
        v
    } else if sk.default && kind == USER {
        vec![sh(2., 6., -2., 0x00000040)]
    } else if sk.default {
        vec![sh(0., 0., 1., 0xecececff), sh(2., 6., -2., 0x0000001a)]
    } else if kind == USER {
        vec![sh(1., 2., 0., 0x00000029)]
    } else {
        let mut v = if kind == AGENT {
            sk.lift.clone()
        } else {
            sk.shadow.clone()
        };
        let tint = if st == Some(WAITING) {
            Some(sk.warn_bg)
        } else if st == Some(ST_ERR) {
            Some(sk.danger_bg)
        } else {
            None
        };
        if let Some(tint) = tint {
            v.insert(
                0,
                BoxShadow::new(px(0.), px(0.), tint)
                    .spread_radius(px(999.))
                    .inset(),
            );
        }
        v
    }
}
pub(super) fn agent_graph_view(
    state: &AgentGraphState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let e = script_secs(state.ms);
    let lay = layout(stripe_on(e));
    let spent = costs(e, sk.default);
    let rows = history(e, sk.default);
    let calls_min = rows.iter().filter(|r| r.f > e - 60.).count() as i32;
    let tools = (0..13)
        .filter(|&i| NODES[i].kind == TOOL && up(i as u8, e))
        .count() as i32;
    let total: f32 = spent[..5].iter().sum();
    let focus = state.hover.or_else(|| {
        state
            .selected
            .and_then(|id| IDS.iter().position(|n| *n == id).map(|i| i as u8))
    });
    let frame = (state.ms / TICK).round() as u32;
    let (bodies, ms, look_paint, focus_paint, auto) =
        (state.bodies, state.ms, look, focus, state.auto);
    let plate = div()
        .absolute()
        .inset_0()
        .w(px(STAGE_W))
        .h(px(STAGE_H))
        .child(if auto {
            div()
                .with_animation(
                    format!("agg-plate-{frame}"),
                    Animation::new(Duration::from_millis(50)),
                    move |el, t| {
                        let now = ms + t * TICK;
                        let (bodies, focus, look) = (bodies, focus_paint, look_paint);
                        el.child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    paint_graph(bounds, now, bodies, focus, &skin(look), window)
                                },
                            )
                            .w(px(STAGE_W))
                            .h(px(STAGE_H)),
                        )
                    },
                )
                .into_any_element()
        } else {
            div()
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_graph(bounds, ms, bodies, focus_paint, &skin(look_paint), window)
                        },
                    )
                    .w(px(STAGE_W))
                    .h(px(STAGE_H)),
                )
                .into_any_element()
        })
        .child(
            div()
                .id("agg-back")
                .absolute()
                .inset_0()
                .w(px(STAGE_W))
                .h(px(STAGE_H))
                .on_click(cx.listener(|g, _, _, cx| {
                    g.agent_graph.auto = false;
                    g.agent_graph.selected = None;
                    cx.notify();
                })),
        );
    let fx = simulate(state.ms, sk.default);
    let mut nodes = Vec::new();
    for i in 0..13u8 {
        let alpha = if i == 10 { stripe_alpha(e) } else { 1. };
        if alpha <= 0. {
            continue;
        }
        let Some(spot) = lay.spots[i as usize].or(if i == 10 && state.bodies[10].on {
            Some(Spot {
                x: state.bodies[10].x,
                y: state.bodies[10].y,
                ring: 2,
            })
        } else {
            None
        }) else {
            continue;
        };
        let b = state.bodies[i as usize];
        let (x, y) = if b.on { (b.x, b.y) } else { (spot.x, spot.y) };
        nodes.push(node_el(i, x, y, alpha, e, &lay, &fx, focus, state, &sk, cx));
    }
    let mut chips = Vec::new();
    for i in 0..5u8 {
        let Some((st, _)) = agent_at(i, e, sk.default) else {
            continue;
        };
        if st != WAITING && st != ST_ERR {
            continue;
        }
        let id = IDS[i as usize];
        let name = if NODES[i as usize].short.is_empty() {
            NODES[i as usize].name
        } else {
            NODES[i as usize].short
        };
        let (bg, fg, text, hex) = if st == WAITING {
            (
                sk.warn_bg,
                sk.warn_fg,
                format!("{name} needs you"),
                0xb25e00,
            )
        } else {
            (
                sk.danger_bg,
                sk.danger_fg,
                format!("{name} failed"),
                if sk.default { 0xc4320a } else { 0xd72400 },
            )
        };
        let chip_h = if sk.default { 24. } else { 22. };
        let chip_my = if sk.default { -3. } else { -2. };
        let chip = div()
            .id(format!("agg-chip-{id}"))
            .h(px(chip_h))
            .pl(px(if sk.default { 6. } else { 5. }))
            .pr(px(if sk.default { 9. } else { 7. }))
            .mb(px(chip_my))
            .rounded(px(if sk.default { 999. } else { 5. }))
            .bg(bg)
            .text_size(px(12.))
            .line_height(px(chip_h))
            .font_weight(FontWeight::MEDIUM)
            .text_color(fg)
            .flex()
            .items_center()
            .gap(px(4.))
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_graph.auto = false;
                g.agent_graph.open_n = g.agent_graph.open_n.wrapping_add(1);
                g.agent_graph.selected = Some(id);
                cx.notify();
            }))
            .child(badge_glyph(st, hex, if sk.default { 14. } else { 13. }))
            .child(text);
        chips.push(
            chip.with_animation(
                format!("agg-chip-{id}-{}", (e / CYCLE).floor() as i32),
                Animation::new(Duration::from_millis(320)),
                move |el, t| el.opacity(t).mt(px(chip_my + (1. - t) * 4.)),
            )
            .into_any_element(),
        );
    }
    let selected = state
        .selected
        .and_then(|id| IDS.iter().position(|n| *n == id).map(|i| i as u8))
        .filter(|&i| up(i, e) || (i == 10 && stripe_alpha(e) > 0.));
    let card = if let Some(id) = selected {
        detail(id, e, &rows, &spent, &lay, state, &sk, cx)
    } else {
        div().into_any_element()
    };
    let sum_lh = if sk.default { 18. } else { 16. };
    let bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.))
        .gap_y(px(4.))
        .mb(px(if sk.default { 0. } else { 16. }))
        .px(px(if sk.default { 12. } else { 0. }))
        .pt(px(if sk.default { 7. } else { 0. }))
        .pb(px(if sk.default { 9. } else { 0. }))
        .child(mark(sk.pulse, if sk.default { 1. } else { 0.8 }))
        .child(
            div()
                .font_weight(sk.title)
                .text_color(if sk.default { sk.ink } else { sk.strong })
                .text_size(px(if sk.default { 14. } else { 13. }))
                .line_height(px(20.))
                .child("Agent graph"),
        )
        .when(!chips.is_empty(), move |bar| {
            bar.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .children(chips),
            )
        })
        .child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap_x(px(if sk.default { 14. } else { 12. }))
                .gap_y(px(2.))
                .text_size(px(if sk.default { 12.5 } else { 12. }))
                .line_height(px(sum_lh))
                .text_color(sk.muted)
                .child(stat(5, "agent", "agents", &sk))
                .child(stat(tools, "tool", "tools", &sk))
                .child(stat(calls_min, "calls/min", "calls/min", &sk))
                .child(
                    div()
                        .h(px(sum_lh))
                        .min_w(px(if sk.default { 42. } else { 40. }))
                        .font_weight(sk.title)
                        .text_color(sk.ink)
                        .text_align(TextAlign::Right)
                        .line_height(px(sum_lh))
                        .child(money(total)),
                ),
        );
    let stage = div()
        .relative()
        .w(px(STAGE_W))
        .h(px(STAGE_H))
        .child(plate)
        .children(nodes)
        .child(card);
    let panel = div()
        .relative()
        .overflow_hidden()
        .rounded(px(sk.radius))
        .bg(sk.panel)
        .shadow(sk.shadow.clone())
        .child(stage)
        .child(legend(&sk));
    let root = if sk.default {
        div()
            .w(px(STAGE_W + 8.))
            .p(px(4.))
            .rounded(px(20.))
            .bg(sk.tray)
            .font_family("Inter")
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(sk.text)
            .child(bar)
            .child(panel)
    } else {
        div()
            .w(px(STAGE_W))
            .font_family("Inter")
            .text_size(px(13.))
            .line_height(px(20.))
            .text_color(sk.text)
            .child(bar)
            .child(panel)
    };
    root.into_any_element()
}
fn legend(sk: &Skin) -> AnyElement {
    let item = |swatch: AnyElement, label: &str| {
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(if sk.default { 11.5 } else { 11. }))
            .line_height(px(16.))
            .text_color(sk.muted)
            .child(swatch)
            .child(label.to_string())
            .into_any_element()
    };
    let bar = |rgb: u32, alpha: f32| {
        div()
            .w(px(16.))
            .h(px(2.))
            .rounded_full()
            .bg(linear_gradient(
                90.,
                linear_color_stop(ink(rgb, 0.), 0.),
                linear_color_stop(ink(rgb, alpha), 1.),
            ))
            .into_any_element()
    };
    let dot = |rgb: u32, r: f32, alpha: f32| {
        div()
            .size(px(r * 2.))
            .rounded_full()
            .bg(ink(rgb, alpha))
            .into_any_element()
    };
    if sk.default {
        div()
            .flex()
            .flex_wrap()
            .justify_center()
            .items_center()
            .gap_x(px(16.))
            .gap_y(px(4.))
            .px(px(12.))
            .pb(px(12.))
            .line_height(px(16.))
            .child(item(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .child(dot(sk.pulse, 1.1, 0.2))
                    .child(dot(sk.pulse, 1.8, 0.4))
                    .child(dot(sk.pulse, 3.2, 1.))
                    .into_any_element(),
                "Call",
            ))
            .child(item(
                div()
                    .size(px(7.6))
                    .rounded_full()
                    .border(px(1.6))
                    .border_color(ink(sk.pulse, 1.))
                    .bg(sk.panel)
                    .into_any_element(),
                "Answer",
            ))
            .child(item(
                div()
                    .w(px(22.))
                    .h(px(3.5))
                    .rounded(px(2.))
                    .bg(ink(sk.link, 1.))
                    .into_any_element(),
                "Busier link",
            ))
            .child(item(dot(sk.warn, 3.5, 1.), "Needs you"))
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_wrap()
            .justify_center()
            .items_center()
            .gap_x(px(14.))
            .gap_y(px(4.))
            .px(px(10.))
            .pb(px(10.))
            .line_height(px(16.))
            .child(item(bar(sk.pulse, 0.8), "Call"))
            .child(item(bar(sk.ok, 1.), "Answer"))
            .child(item(bar(sk.warn, 1.), "Needs you"))
            .child(item(bar(sk.danger, 1.), "Failed"))
            .into_any_element()
    }
}
fn node_el(
    i: u8,
    x: f32,
    y: f32,
    alpha: f32,
    e: f32,
    lay: &Lay,
    fx: &Fx,
    focus: Option<u8>,
    state: &AgentGraphState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let d = lay.size[i as usize];
    let kind = NODES[i as usize].kind;
    let id = IDS[i as usize];
    let st = agent_at(i, e, sk.default).map(|s| s.0);
    let dim = focus.is_some()
        && focus != Some(i)
        && !EDGES
            .iter()
            .any(|&(a, b)| (a == i && focus == Some(b)) || (b == i && focus == Some(a)));
    let mut bg = if kind == USER { sk.user_bg } else { sk.card };
    let flash = sk.default && fx.flash[i as usize] > state.ms && {
        let age = state.ms - (fx.flash[i as usize] - 1500.);
        age >= 0. && (age / 250.).floor() as i32 % 2 == 0
    };
    if flash {
        bg = sk.danger_bg;
    }
    let hot = state.hover == Some(i) || state.selected == Some(id);
    let delay = if i == 10 { 0. } else { lay.pop[i as usize] };
    let icon = d * if kind == USER {
        0.38
    } else if kind == AGENT {
        if sk.default {
            0.46
        } else {
            0.44
        }
    } else if sk.default {
        0.48
    } else {
        0.46
    };
    let pop_id = if i == 10 {
        format!("agg-pop-stripe-{}", (e / CYCLE).floor() as i32)
    } else {
        format!("agg-pop-{id}")
    };
    let disc = div()
        .id(format!("agg-node-{id}"))
        .absolute()
        .bg(bg)
        .shadow(disc_shadow(kind, st, sk))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on, _, cx| {
            if *on {
                g.agent_graph.hover = Some(i);
            } else if g.agent_graph.hover == Some(i) {
                g.agent_graph.hover = None;
            }
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_graph.auto = false;
            g.agent_graph.open_n = g.agent_graph.open_n.wrapping_add(1);
            g.agent_graph.selected = if g.agent_graph.selected == Some(id) {
                None
            } else {
                Some(id)
            };
            cx.notify();
        }))
        .child(glyph(i, icon))
        .with_animation(
            pop_id,
            Animation::new(Duration::from_millis((delay + 560.) as u64)),
            move |el, t| {
                let p = pop_at(t, delay);
                let s = d * (0.4 + 0.6 * p) * if hot { 1.06 } else { 1. };
                el.left(px(-s / 2.))
                    .top(px(-s / 2.))
                    .size(px(s))
                    .rounded(px(s * 0.27))
                    .opacity(p)
            },
        );
    let mut stack = Vec::new();
    if st == Some(WORKING) || (sk.default && st == Some(WAITING)) {
        let period = if st == Some(WAITING) { 1500u64 } else { 2600 };
        let (rgb, a0, a1, b0, b1) = if st == Some(WAITING) {
            (sk.warn, 0.22, 0.04, 6., 13.)
        } else {
            (
                sk.breath,
                sk.breath_a,
                sk.breath_out,
                if sk.default { 6. } else { 5. },
                if sk.default { 13. } else { 11. },
            )
        };
        stack.push(
            div()
                .absolute()
                .with_animation(
                    format!("agg-breathe-{id}"),
                    Animation::new(Duration::from_millis(period)).repeat(),
                    move |el, t| {
                        let wave = (t * PI).sin();
                        let spread = b0 + (b1 - b0) * wave;
                        el.left(px(-d / 2. - spread))
                            .top(px(-d / 2. - spread))
                            .size(px(d + spread * 2.))
                            .rounded(px((d + spread * 2.) * 0.27))
                            .bg(ink(rgb, a0 + (a1 - a0) * wave))
                    },
                )
                .into_any_element(),
        );
    }
    stack.push(disc.into_any_element());
    if kind == AGENT && matches!(st, Some(WAITING | ST_ERR | DONE)) {
        let st = st.unwrap();
        let (bbg, bfg) = if st == WAITING {
            (ink(sk.warn, 1.), 0xffffff)
        } else if st == ST_ERR {
            (ink(sk.danger, 1.), 0xffffff)
        } else if sk.default {
            (ink(sk.ok, 1.), 0xffffff)
        } else {
            (ink(0xdaefe3, 1.), sk.ok)
        };
        let badge = if sk.default { 16. } else { 14. };
        stack.push(
            div()
                .absolute()
                .left(px(d / 2. - 9.))
                .top(px(-d / 2. - 6.))
                .rounded_full()
                .bg(bbg)
                .flex()
                .items_center()
                .justify_center()
                .shadow(vec![
                    BoxShadow::new(px(0.), px(0.), sk.panel).spread_radius(px(2.))
                ])
                .with_animation(
                    format!("agg-badge-{id}-{st}-{}", (e / CYCLE).floor() as i32),
                    Animation::new(Duration::from_millis(360)),
                    move |el, t| {
                        let p = ease_out(t);
                        let s = badge * (0.4 + 0.6 * p);
                        el.size(px(s)).opacity(p)
                    },
                )
                .child(badge_glyph(st, bfg, if sk.default { 11. } else { 10. }))
                .into_any_element(),
        );
    }
    let line = if kind == AGENT {
        Some(if matches!(st, Some(WAITING | ST_ERR)) {
            STATUS[st.unwrap() as usize]
        } else {
            NODES[i as usize].detail
        })
    } else {
        None
    };
    let line_color = if st == Some(WAITING) {
        sk.warn_fg
    } else if st == Some(ST_ERR) {
        sk.danger_fg
    } else {
        sk.muted
    };
    let above = kind != AGENT && y < lay.cy - lay.ry * 0.45;
    let gap = if kind == AGENT {
        if sk.default {
            7.
        } else {
            6.
        }
    } else {
        5.
    };
    let name_lh = if sk.default { 15. } else { 16. };
    let pad_y = if sk.default { 1. } else { 0. };
    let block = pad_y * 2. + name_lh + if line.is_some() { 14. } else { 0. };
    let label_top = if above {
        -(d / 2. + gap + block)
    } else {
        d / 2. + gap
    };
    let name_color = if kind == AGENT {
        if sk.default {
            sk.ink
        } else {
            sk.strong
        }
    } else {
        sk.text
    };
    let name_w = if kind == AGENT {
        sk.title
    } else if sk.default {
        FontWeight::MEDIUM
    } else {
        FontWeight::NORMAL
    };
    stack.push(
        div()
            .absolute()
            .left(px(-75.))
            .top(px(label_top))
            .w(px(150.))
            .px(px(if sk.default { 6. } else { 5. }))
            .py(px(pad_y))
            .rounded(px(if sk.default { 7. } else { 5. }))
            .text_align(TextAlign::Center)
            .bg(sk.panel)
            .shadow(vec![BoxShadow::new(px(0.), px(0.), sk.panel)
                .blur_radius(px(6.))
                .spread_radius(px(2.))])
            .child(
                div()
                    .text_size(px(if sk.default && kind == AGENT {
                        12.5
                    } else {
                        12.
                    }))
                    .line_height(px(name_lh))
                    .font_weight(name_w)
                    .text_color(name_color)
                    .child(NODES[i as usize].name.to_string()),
            )
            .children(line.map(|text| {
                div()
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .font_weight(if matches!(st, Some(WAITING | ST_ERR)) {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(line_color)
                    .child(text.to_string())
                    .into_any_element()
            }))
            .into_any_element(),
    );
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .size(px(0.))
        .opacity(if dim { 0.3 } else { alpha })
        .children(stack)
        .into_any_element()
}
fn detail(
    i: u8,
    e: f32,
    rows: &[Past],
    spent: &[f32; 13],
    lay: &Lay,
    state: &AgentGraphState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let node = &NODES[i as usize];
    let spot = lay.spots[i as usize].unwrap_or(Spot {
        x: state.bodies[i as usize].x,
        y: state.bodies[i as usize].y,
        ring: 2,
    });
    let (x, y) = if state.bodies[i as usize].on {
        (state.bodies[i as usize].x, state.bodies[i as usize].y)
    } else {
        (spot.x, spot.y)
    };
    let d = lay.size[i as usize];
    let card_w = if sk.default { 264. } else { 260. };
    let left = (if x < STAGE_W / 2. {
        x + d / 2. + 18.
    } else {
        x - d / 2. - 18. - card_w
    })
    .clamp(8., STAGE_W - card_w - 8.);
    let st = agent_at(i, e, sk.default);
    let doing = st
        .map(|s| s.1)
        .filter(|t| !t.is_empty())
        .unwrap_or(node.doing);
    let mut near = Vec::new();
    for &(a, b) in &EDGES {
        let other = if a == i {
            b
        } else if b == i {
            a
        } else {
            continue;
        };
        if up(other, e) {
            near.push(NODES[other as usize].name);
        }
    }
    let calls: Vec<&Past> = rows.iter().filter(|r| r.from == i || r.to == i).collect();
    let start = calls.len().saturating_sub(4);
    let mut call_rows = Vec::new();
    let row_h = if sk.default { 26. } else { 28. };
    let end_size = if sk.default { 11.5 } else { 11. };
    let (dir_rgb, dir_a) = if sk.default {
        (0x8a8a8a, 1.)
    } else {
        (0x000000, 0.27)
    };
    for (n, call) in calls[start..].iter().rev().enumerate() {
        let outgoing = call.from == i;
        let other = if outgoing { call.to } else { call.from };
        let end = if call.st == 1 {
            div()
                .text_size(px(end_size))
                .line_height(px(row_h))
                .text_color(sk.brand_fg)
                .child("···")
                .into_any_element()
        } else if call.st == 3 {
            div()
                .text_size(px(end_size))
                .line_height(px(row_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.danger_fg)
                .child("Failed")
                .into_any_element()
        } else {
            div()
                .text_size(px(end_size))
                .line_height(px(row_h))
                .text_color(sk.muted)
                .child(dur_text(call.ms))
                .into_any_element()
        };
        let mut row = div()
            .h(px(row_h))
            .px(px(if sk.default { 6. } else { 0. }))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(if sk.default { 8. } else { 0. }))
            .text_size(px(12.))
            .line_height(px(row_h))
            .bg(if sk.default && n == 0 {
                sk.card
            } else {
                hue(0x00000000)
            })
            .shadow(if sk.default && n == 0 {
                vec![BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(1.))]
            } else {
                vec![]
            });
        if !sk.default && n > 0 {
            row = row.border_t(px(0.5)).border_color(sk.line);
        }
        call_rows.push(
            row.child(arrow(outgoing, dir_rgb, dir_a))
                .child(
                    div()
                        .size(px(16.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(glyph(other, 13.)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h(px(row_h))
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .line_height(px(row_h))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(12.))
                                .line_height(px(row_h))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(sk.ink)
                                .child(NODES[other as usize].name.to_string()),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(px(12.))
                                .line_height(px(row_h))
                                .text_color(sk.muted)
                                .child(format!(" · {}", call.label)),
                        ),
                )
                .child(end)
                .into_any_element(),
        );
    }
    let minute = rows
        .iter()
        .filter(|r| (r.from == i || r.to == i) && r.f > e - 60.)
        .count();
    let (pill_bg, pill_fg, pill) = match st.map(|s| s.0) {
        Some(WORKING) => (sk.brand_bg, sk.brand_fg, "Working"),
        Some(WAITING) => (sk.warn_bg, sk.warn_fg, "Needs you"),
        Some(ST_ERR) => (sk.danger_bg, sk.danger_fg, "Error"),
        Some(DONE) => (sk.ok_bg, sk.ok_fg, "Done"),
        Some(IDLE) => (sk.fill, sk.text, "Idle"),
        _ => (sk.fill, sk.text, ""),
    };
    let icon_box = if sk.default { 30. } else { 28. };
    div()
        .absolute()
        .left(px(left))
        .top(px((y - 110.).clamp(8., (STAGE_H - 250.).max(8.))))
        .w(px(card_w))
        .p(px(if sk.default { 12. } else { 10. }))
        .rounded(px(sk.radius))
        .bg(sk.card)
        .shadow(sk.pop.clone())
        .flex()
        .flex_col()
        .gap(px(10.))
        .with_animation(
            format!("agg-card-{i}-{}", state.open_n),
            Animation::new(Duration::from_millis(220)),
            |el, t| {
                let p = ease_out(t);
                el.opacity(p).mt(px((1. - p) * 4.))
            },
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(if sk.default { 9. } else { 8. }))
                .child(
                    div()
                        .size(px(icon_box))
                        .rounded(px(8.))
                        .bg(if node.kind == USER {
                            sk.user_bg
                        } else {
                            sk.card
                        })
                        .shadow(if node.kind == USER {
                            vec![]
                        } else if sk.default {
                            vec![
                                BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(1.)),
                                sh(1., 2., 0., 0x0000000f),
                            ]
                        } else {
                            sk.shadow.clone()
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(glyph(i, if sk.default { 15. } else { 14. })),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(if sk.default { 13.5 } else { 13. }))
                                .line_height(px(if sk.default { 17. } else { 16. }))
                                .font_weight(sk.title)
                                .text_color(if sk.default { sk.ink } else { sk.strong })
                                .text_ellipsis()
                                .child(node.name.to_string()),
                        )
                        .children(if node.detail.is_empty() {
                            None
                        } else {
                            Some(
                                div()
                                    .text_size(px(if sk.default { 11.5 } else { 11. }))
                                    .line_height(px(if sk.default { 15. } else { 14. }))
                                    .text_color(sk.muted)
                                    .text_ellipsis()
                                    .child(node.detail.to_string()),
                            )
                        }),
                )
                .children(if pill.is_empty() {
                    None
                } else {
                    let pill_h = if sk.default { 20. } else { 18. };
                    Some(
                        div()
                            .h(px(pill_h))
                            .px(px(if sk.default { 7. } else { 6. }))
                            .rounded(px(if sk.default { 999. } else { 4. }))
                            .bg(pill_bg)
                            .text_size(px(11.))
                            .line_height(px(pill_h))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(pill_fg)
                            .flex()
                            .items_center()
                            .child(pill.to_string()),
                    )
                })
                .child(
                    div()
                        .id("agg-close")
                        .mt(px(if sk.default { -4. } else { -3. }))
                        .mr(px(if sk.default { -4. } else { -3. }))
                        .mb(px(if sk.default { -4. } else { -3. }))
                        .ml(px(-2.))
                        .size(px(24.))
                        .rounded(px(if sk.default { 999. } else { 6. }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|g, _, _, cx| {
                            g.agent_graph.auto = false;
                            g.agent_graph.selected = None;
                            cx.notify();
                        }))
                        .child(cross(
                            if sk.default { 0x8a8a8a } else { 0x000000 },
                            if sk.default { 1. } else { 0.45 },
                        )),
                ),
        )
        .child(if !doing.is_empty() {
            div()
                .text_size(px(if sk.default { 12.5 } else { 12. }))
                .line_height(px(if sk.default { 17. } else { 16. }))
                .text_color(sk.text)
                .whitespace_normal()
                .child(doing.to_string())
                .into_any_element()
        } else if !near.is_empty() {
            div()
                .text_size(px(if sk.default { 12.5 } else { 12. }))
                .line_height(px(if sk.default { 17. } else { 16. }))
                .text_color(sk.text)
                .whitespace_normal()
                .child(format!(
                    "{}{}",
                    if node.kind == AGENT {
                        "Works with "
                    } else {
                        "Used by "
                    },
                    near.join(", ")
                ))
                .into_any_element()
        } else {
            div().into_any_element()
        })
        .children(if call_rows.is_empty() {
            None
        } else if sk.default {
            Some(
                div()
                    .p(px(4.))
                    .rounded(px(12.))
                    .bg(sk.tray)
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .children(call_rows)
                    .into_any_element(),
            )
        } else {
            Some(
                div()
                    .border_t(px(0.5))
                    .border_b(px(0.5))
                    .border_color(sk.line)
                    .children(call_rows)
                    .into_any_element(),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(if sk.default { 2. } else { 0. }))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .children(if node.kind == AGENT {
                    Some(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .font_weight(sk.title)
                            .text_color(sk.ink)
                            .child(money(spent[i as usize]))
                            .into_any_element(),
                    )
                } else {
                    None
                })
                .child(format!(
                    "{minute} {} in the last minute",
                    if minute == 1 { "call" } else { "calls" }
                )),
        )
        .into_any_element()
}
