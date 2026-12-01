//! Geometry, color, and vector paint for the Agent Sequence preview.
//!
//! Layout follows the affectUI sequence: a time gutter, even columns, 36px
//! rows, 44px self-loops, and 22px / 8px frame padding. Curves are cubics.
//! Path paint adds the canvas origin.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::lanes::Look;

pub(super) const W: f32 = 760.;
pub(super) const GUTTER: f32 = 40.;
pub(super) const N: usize = 6;
pub(super) const ROW_H: f32 = 36.;
pub(super) const SELF_H: f32 = 44.;
pub(super) const HOLD: f32 = 4200.;
pub(super) const GAPS: [f32; 15] = [
    600., 900., 800., 350., 800., 800., 900., 900., 900., 900., 1000., 900., 1000., 900., 900.,
];

const PALETTE: [u32; 6] = [
    0xa651f0d9, 0x14b3f0d9, 0x5fc88ae6, 0xee3e9ecc, 0x5e6ad2d9, 0x14a096d9,
];
const PIXEL: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Person,
    Agent,
    Tool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    None,
    GitHub,
    Vercel,
}

pub(super) struct Actor {
    pub name: &'static str,
    pub kind: Kind,
    pub model: &'static str,
    pub about: &'static str,
    pub logo: Logo,
}

pub(super) struct Msg {
    pub from: usize,
    pub to: usize,
    pub label: &'static str,
    pub at: u32,
    pub reply_to: Option<usize>,
    pub failed: bool,
    pub frame: &'static str,
    pub detail: &'static str,
}

pub(super) const ACTORS: [Actor; N] = [
    Actor {
        name: "You",
        kind: Kind::Person,
        model: "",
        about: "Asked for the fix and merges it",
        logo: Logo::None,
    },
    Actor {
        name: "Lead",
        kind: Kind::Agent,
        model: "Claude Opus",
        about: "Splits the fix into steps and hands them out",
        logo: Logo::None,
    },
    Actor {
        name: "Researcher",
        kind: Kind::Agent,
        model: "Claude Sonnet",
        about: "Finds where and why empty carts crash the checkout",
        logo: Logo::None,
    },
    Actor {
        name: "Coder",
        kind: Kind::Agent,
        model: "Claude Sonnet",
        about: "Writes the patch, deploys a preview and opens the pull request",
        logo: Logo::None,
    },
    Actor {
        name: "GitHub",
        kind: Kind::Tool,
        model: "",
        about: "MCP server – code search, branches and pull requests in shop/web",
        logo: Logo::GitHub,
    },
    Actor {
        name: "Vercel",
        kind: Kind::Tool,
        model: "",
        about: "MCP server – preview deployments",
        logo: Logo::Vercel,
    },
];

pub(super) const MSGS: [Msg; 15] = [
    Msg { from: 0, to: 1, label: "Fix the checkout crash", at: 0, reply_to: None, failed: false, frame: "", detail: "" },
    Msg { from: 1, to: 1, label: "Plan: find, patch, preview", at: 2_000, reply_to: None, failed: false, frame: "", detail: "1. Find the cause (Researcher)\n2. Prepare a branch (Coder)\n3. Patch, preview, open a PR" },
    Msg { from: 1, to: 2, label: "Find the cause", at: 3_000, reply_to: None, failed: false, frame: "par", detail: "Checkout crashes when the cart is empty – find where and why" },
    Msg { from: 1, to: 3, label: "Prepare a branch", at: 3_000, reply_to: None, failed: false, frame: "par", detail: "" },
    Msg { from: 2, to: 4, label: "search_code(\"emptyCart\")", at: 5_000, reply_to: None, failed: false, frame: "par", detail: "{ \"query\": \"emptyCart\", \"repo\": \"shop/web\" }" },
    Msg { from: 4, to: 2, label: "3 matches", at: 6_000, reply_to: Some(4), failed: false, frame: "par", detail: "src/cart.ts:42\nsrc/checkout.ts:118\ntest/cart.test.ts:9" },
    Msg { from: 3, to: 1, label: "fix/empty-cart ready", at: 8_000, reply_to: Some(3), failed: false, frame: "par", detail: "" },
    Msg { from: 2, to: 1, label: "Null total in cart.ts:42", at: 11_000, reply_to: Some(2), failed: false, frame: "par", detail: "total() returns undefined for an empty cart; checkout reads total.amount" },
    Msg { from: 1, to: 3, label: "Guard empty carts", at: 12_000, reply_to: None, failed: false, frame: "", detail: "Return 0 for an empty cart in total(), add a test, open a PR" },
    Msg { from: 3, to: 5, label: "deploy_preview()", at: 31_000, reply_to: None, failed: false, frame: "retry", detail: "{ \"branch\": \"fix/empty-cart\" }" },
    Msg { from: 5, to: 3, label: "Build failed", at: 49_000, reply_to: Some(9), failed: true, frame: "retry", detail: "cart.test.ts:14 – expected 0, received undefined" },
    Msg { from: 3, to: 5, label: "deploy_preview()", at: 52_000, reply_to: None, failed: false, frame: "retry", detail: "" },
    Msg { from: 5, to: 3, label: "Preview ready", at: 68_000, reply_to: Some(11), failed: false, frame: "retry", detail: "shop-web-git-fix-empty-cart.vercel.app" },
    Msg { from: 3, to: 1, label: "PR #482 opened", at: 70_000, reply_to: Some(8), failed: false, frame: "", detail: "fix: guard empty carts in total() · +12 −2 · 1 test added" },
    Msg { from: 1, to: 0, label: "Fixed – PR #482 ready to merge", at: 72_000, reply_to: Some(0), failed: false, frame: "", detail: "" },
];

const MARKS: [[bool; 9]; 4] = [
    [true; 9],
    [false, false, false, true, true, true, true, false, true],
    [true, true, true, false, true, false, true, false, true],
    [true, false, true, true, false, true, false, true, false],
];

const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const VERCEL: &str = "M24 22.525H0l12-21.05 12 21.05z";

pub(super) struct Skin {
    pub clean: bool,
    pub card: u32,
    pub strong: u32,
    pub ink: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub line: u32,
    pub life: u32,
    pub tag: u32,
    pub blue: u32,
    pub person: u32,
    pub tool: u32,
    pub brand: u32,
    pub amber: u32,
    pub red: u32,
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            card: 0xffffffff,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x0000004d,
            line: 0x0000000f,
            life: 0x00000024,
            tag: 0x00000009,
            blue: 0x0060e2c7,
            person: 0x000000e0,
            tool: 0x00000073,
            brand: 0x006dcbf2,
            amber: 0xe08a00ff,
            red: 0xf04438ff,
        }
    } else {
        Skin {
            clean,
            card: 0xffffffff,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            faint: 0xb0b0b0ff,
            line: 0xecececff,
            life: 0xd9d9d9ff,
            tag: 0xf5f5f5ff,
            blue: 0x0060e2c7,
            person: 0x171717ff,
            tool: 0x8a8a8aff,
            brand: 0x2456d6ff,
            amber: 0xe08a00ff,
            red: 0xf04438ff,
        }
    }
}

pub(super) struct Row {
    pub index: usize,
    pub top: f32,
    pub from: usize,
    pub to: usize,
}

pub(super) struct FrameBox {
    pub label: &'static str,
    pub top: f32,
    pub bottom: f32,
    pub lo: usize,
    pub hi: usize,
    pub self_at_hi: bool,
}

pub(super) struct BarSpec {
    pub msg: usize,
    pub col: usize,
    pub top: f32,
    pub end: f32,
    pub depth: u8,
    pub open: bool,
}

pub(super) struct Laid {
    pub rows: Vec<Row>,
    pub frames: Vec<FrameBox>,
    pub bars: Vec<BarSpec>,
    pub body: f32,
}

struct DraftFrame {
    label: &'static str,
    top: f32,
    bottom: f32,
    lo: usize,
    hi: i32,
    self_at_hi: bool,
}

pub(super) fn play_ms() -> f32 {
    GAPS.iter().sum()
}

pub(super) fn shown(clock: f32) -> usize {
    let mut t = 0.;
    for (i, gap) in GAPS.iter().enumerate() {
        t += gap;
        if clock < t {
            return i;
        }
    }
    MSGS.len()
}

pub(super) fn col_w() -> f32 {
    (W - GUTTER) / N as f32
}

pub(super) fn life_x(index: usize) -> f32 {
    GUTTER + col_w() * (index as f32 + 0.5)
}

pub(super) fn scene(count: usize) -> Laid {
    let count = count.min(MSGS.len());
    let mut rows = Vec::new();
    let mut frames: Vec<DraftFrame> = Vec::new();
    let mut y = 0.;
    for i in 0..count {
        let msg = &MSGS[i];
        let prev = i.checked_sub(1).map(|p| MSGS[p].frame);
        let next = MSGS.get(i + 1).map(|m| m.frame);
        let framed = !msg.frame.is_empty();
        let start = framed && prev != Some(msg.frame);
        let end = framed && next != Some(msg.frame);
        if start {
            y += 22.;
            frames.push(DraftFrame {
                label: msg.frame,
                top: y - 18.,
                bottom: 0.,
                lo: usize::MAX,
                hi: -1,
                self_at_hi: false,
            });
        }
        rows.push(Row {
            index: i,
            top: y,
            from: msg.from,
            to: msg.to,
        });
        if framed {
            let frame = frames.last_mut().unwrap();
            frame.lo = frame.lo.min(msg.from).min(msg.to);
            let mx = msg.from.max(msg.to) as i32;
            if mx >= frame.hi {
                frame.self_at_hi = if mx > frame.hi {
                    msg.from == msg.to
                } else {
                    frame.self_at_hi || msg.from == msg.to
                };
                frame.hi = mx;
            }
        }
        y += if msg.from == msg.to { SELF_H } else { ROW_H };
        if end {
            let frame = frames.last_mut().unwrap();
            frame.bottom = y + 2.;
            y += 8.;
        }
    }
    let ee = y;
    let mut drafts: Vec<(usize, usize, f32, Option<f32>, u8)> = Vec::new();
    for row in &rows {
        let msg = &MSGS[row.index];
        if msg.reply_to.is_some() || row.from == row.to {
            continue;
        }
        let reply = rows
            .iter()
            .find(|other| other.index > row.index && MSGS[other.index].reply_to == Some(row.index));
        let top = row.top + 25.;
        let bottom = reply.map(|other| other.top + 25.);
        let depth = drafts
            .iter()
            .filter(|bar| {
                bar.1 == row.to && bar.2 < top && bar.3.map(|end| end > top).unwrap_or(true)
            })
            .count()
            .min(3) as u8;
        drafts.push((row.index, row.to, top, bottom, depth));
    }
    let bars = drafts
        .into_iter()
        .map(|(msg, col, top, bottom, depth)| BarSpec {
            msg,
            col,
            top,
            end: bottom.unwrap_or_else(|| ee.max(top + 20.) + 4.),
            depth,
            open: bottom.is_none(),
        })
        .collect();
    let frames = frames
        .into_iter()
        .filter(|frame| frame.bottom > frame.top && frame.hi >= 0)
        .map(|frame| FrameBox {
            label: frame.label,
            top: frame.top,
            bottom: frame.bottom,
            lo: frame.lo,
            hi: frame.hi as usize,
            self_at_hi: frame.self_at_hi,
        })
        .collect();
    Laid {
        rows,
        frames,
        bars,
        body: ee.max(56.) + 12.,
    }
}

pub(super) fn actor_color(index: usize, skin: &Skin) -> u32 {
    let mut agents = 0;
    for (i, actor) in ACTORS.iter().enumerate() {
        if actor.kind != Kind::Agent {
            continue;
        }
        if i == index {
            return if agents == 0 {
                skin.blue
            } else {
                PALETTE[(agents - 1) % PALETTE.len()]
            };
        }
        agents += 1;
    }
    match ACTORS[index].kind {
        Kind::Person => skin.person,
        Kind::Tool => skin.tool,
        Kind::Agent => skin.blue,
    }
}

pub(super) fn msg_color(index: usize, skin: &Skin) -> u32 {
    if MSGS[index].failed {
        skin.red
    } else {
        actor_color(MSGS[index].from, skin)
    }
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn channels(color: u32) -> (f32, f32, f32, f32) {
    let ch = |shift: u32| ((color >> shift) & 255) as f32 / 255.;
    (ch(24), ch(16), ch(8), ch(0))
}

fn pack(r: f32, g: f32, b: f32, a: f32) -> u32 {
    let u = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    (u(r) << 24) | (u(g) << 16) | (u(b) << 8) | u(a)
}

pub(super) fn mix(first: u32, second: u32, weight: f32) -> Hsla {
    let (ar, ag, ab, aa) = channels(first);
    let (br, bg, bb, ba) = channels(second);
    let alpha = weight * aa + (1. - weight) * ba;
    if alpha <= 0.001 {
        return hue(0);
    }
    let ch = |a: f32, b: f32| (weight * aa * a + (1. - weight) * ba * b) / alpha;
    hue(pack(ch(ar, br), ch(ag, bg), ch(ab, bb), alpha))
}

pub(super) fn tint(color: u32, weight: f32) -> Hsla {
    mix(color, 0, weight)
}

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32, inset: bool) -> BoxShadow {
    let shadow = BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread));
    if inset {
        shadow.inset()
    } else {
        shadow
    }
}

pub(super) fn text_w(text: &str, clean: bool) -> f32 {
    let (upper, lower) = if clean { (7.7, 6.6) } else { (8.1, 6.9) };
    text.chars()
        .map(|ch| if ch.is_uppercase() { upper } else { lower })
        .sum()
}

pub(super) fn chip_w(name: &str, clean: bool) -> f32 {
    let pad = if clean { 15. } else { 19. };
    pad + 22. + text_w(name, clean)
}

pub(super) fn pixel_delay(cell: usize) -> f32 {
    PIXEL[cell]
}

pub(super) fn mark_on(actor: usize, cell: usize) -> bool {
    actor < MARKS.len() && MARKS[actor][cell]
}

pub(super) fn ease_draw(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn ease_soft(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_ripple(t: f32) -> f32 {
    bez(t, 0.2, 0.7, 0.3, 1.)
}

pub(super) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

pub(super) fn ease_fade(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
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

pub(super) fn clock(ms: u32) -> String {
    let t = ms / 1000;
    let minutes = t / 60;
    let seconds = t % 60;
    if minutes < 60 {
        format!("{minutes}:{seconds:02}")
    } else {
        format!("{}:{:02}:{seconds:02}", minutes / 60, minutes % 60)
    }
}

pub(super) fn dur(ms: u32) -> String {
    let t = (ms as f32 / 1000.).round().max(0.) as u32;
    if t < 60 {
        format!("{t}s")
    } else if t < 3600 {
        format!("{}m {:02}s", t / 60, t % 60)
    } else {
        format!("{}h {:02}m", t / 3600, (t / 60) % 60)
    }
}

pub(super) fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

struct Seg {
    x: f32,
    y0: f32,
    y1: f32,
}

pub(super) fn lifelines(scene: &Laid, color: u32) -> AnyElement {
    let mut segs = Vec::new();
    for col in 0..N {
        let mut spans: Vec<(f32, f32)> = scene
            .bars
            .iter()
            .filter(|bar| bar.col == col)
            .map(|bar| (bar.top, bar.end))
            .collect();
        spans.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut cursor = -8.;
        let x = life_x(col);
        for (start, end) in spans {
            if start > cursor + 0.5 {
                segs.push(Seg {
                    x,
                    y0: cursor,
                    y1: start,
                });
            }
            cursor = cursor.max(end);
        }
        if scene.body > cursor + 0.5 {
            segs.push(Seg {
                x,
                y0: cursor,
                y1: scene.body,
            });
        }
    }
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            for seg in &segs {
                if seg.y1 <= seg.y0 {
                    continue;
                }
                let x = bounds.origin.x + px(seg.x);
                let y0 = bounds.origin.y + px(seg.y0 + 8.);
                let y1 = bounds.origin.y + px(seg.y1 + 8.);
                let mut path = PathBuilder::stroke(px(1.)).dash_array(&[px(3.), px(4.)]);
                path.move_to(point(x, y0));
                path.line_to(point(x, y1));
                paint(window, path, hue(color));
            }
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(-8.))
    .w(px(W))
    .h(px(scene.body + 8.))
    .into_any_element()
}

pub(super) fn rule_canvas(
    full: f32,
    reply: bool,
    failed: bool,
    right: bool,
    color: u32,
) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            paint_rule(bounds, full, reply, failed, right, color, window);
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(0.))
    .w(px(full))
    .h(px(10.))
    .into_any_element()
}

fn paint_rule(
    bounds: Bounds<Pixels>,
    full: f32,
    reply: bool,
    failed: bool,
    right: bool,
    color: u32,
    window: &mut Window,
) {
    let (r, g, b, a) = channels(color);
    let ink_a = a * 0.85;
    let inset = if failed { 9. } else { 0. };
    let x0 = if right { 0. } else { inset };
    let x1 = if right { full - inset } else { full };
    let span = (x1 - x0).max(0.01);
    let step = if reply { 3. } else { 2. };
    let ox = bounds.origin.x.as_f32();
    let y = bounds.origin.y + px(5.);
    let mut x = x0;
    let mut on = true;
    while x < x1 - 0.05 {
        let next = (x + step).min(x1);
        if !reply || on {
            let mid = (x + next) * 0.5;
            let along = (mid - x0) / span;
            let mask = if right {
                0.12 + 0.88 * along
            } else {
                0.12 + 0.88 * (1. - along)
            };
            let mut path = PathBuilder::stroke(px(1.));
            path.move_to(point(px(ox + x), y));
            path.line_to(point(px(ox + next), y));
            paint(window, path, hue(pack(r, g, b, ink_a * mask)));
        }
        on = !on;
        x = next;
    }
}

pub(super) fn cross_canvas(color: u32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let (r, g, b, a) = channels(color);
            let ink = hue(pack(r, g, b, a * 0.85));
            let mut path = pen(1.25);
            path.move_to(point(px(ox + 1.), px(oy + 1.)));
            path.line_to(point(px(ox + 6.), px(oy + 6.)));
            path.move_to(point(px(ox + 6.), px(oy + 1.)));
            path.line_to(point(px(ox + 1.), px(oy + 6.)));
            paint(window, path, ink);
        },
    )
    .absolute()
    .size(px(7.))
    .into_any_element()
}

pub(super) fn loop_canvas(progress: f32, color: u32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            paint_loop(bounds, progress, color, window);
        },
    )
    .w(px(18.))
    .h(px(26.))
    .into_any_element()
}

fn paint_loop(bounds: Bounds<Pixels>, progress: f32, color: u32, window: &mut Window) {
    // M0 1H10 a6 6 0 0 1 6 6 V19 a6 6 0 0 1 -6 6 H1. Quarter arcs are cubics.
    let k = 0.5522848 * 6.;
    let segs: [(f32, f32, f32, f32, f32, f32, f32, f32, f32); 6] = [
        (0., 1., 0., 1., 10., 1., 10., 1., 10.),
        (10., 1., 10. + k, 1., 16., 7. - k, 16., 7., 9.4248),
        (16., 7., 16., 7., 16., 13., 16., 13., 6.),
        (16., 13., 16., 13., 16., 19., 16., 19., 6.),
        (16., 19., 16., 19. + k, 10. + k, 25., 10., 25., 9.4248),
        (10., 25., 10., 25., 1., 25., 1., 25., 9.),
    ];
    let total: f32 = segs.iter().map(|seg| seg.8).sum();
    let mut left = progress.clamp(0., 1.) * total;
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let (r, g, b, a) = channels(color);
    for seg in segs {
        if left <= 0.05 {
            break;
        }
        let (x0, y0, c1x, c1y, c2x, c2y, x1, y1, len) = seg;
        let t = (left / len).clamp(0., 1.);
        let line = (c1x - x0).abs() < 0.01
            && (c1y - y0).abs() < 0.01
            && (c2x - x1).abs() < 0.01
            && (c2y - y1).abs() < 0.01;
        let (ex, ey, a1x, a1y, a2x, a2y) = if line {
            (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, x0, y0, x1, y1)
        } else {
            let (p0, c1, c2, p3) = ((x0, y0), (c1x, c1y), (c2x, c2y), (x1, y1));
            let cut = curve_cut(p0, c1, c2, p3, t);
            (cut.3 .0, cut.3 .1, cut.1 .0, cut.1 .1, cut.2 .0, cut.2 .1)
        };
        let y = (y0 + ey) * 0.5;
        let alpha = a * (0.15 + 0.70 * ((y - 1.) / 24.).clamp(0., 1.));
        let mut path = pen(1.);
        path.move_to(point(px(ox + x0), px(oy + y0)));
        if line {
            path.line_to(point(px(ox + ex), px(oy + ey)));
        } else {
            path.cubic_bezier_to(
                point(px(ox + ex), px(oy + ey)),
                point(px(ox + a1x), px(oy + a1y)),
                point(px(ox + a2x), px(oy + a2y)),
            );
        }
        paint(window, path, hue(pack(r, g, b, alpha)));
        left -= len;
    }
}

fn curve_cut(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    t: f32,
) -> ((f32, f32), (f32, f32), (f32, f32), (f32, f32)) {
    let mix = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    let a = mix(p0, p1);
    let b = mix(p1, p2);
    let c = mix(p2, p3);
    let d = mix(a, b);
    let e = mix(b, c);
    (p0, a, d, mix(d, e))
}

pub(super) fn sweep_canvas(color: u32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let (r, g, b, a) = channels(color);
            for i in 0..8 {
                let t = (i as f32 + 0.5) / 8.;
                let fade = (1. - (t - 0.5).abs() * 2.).max(0.);
                let mut path = PathBuilder::fill();
                let y = oy + i as f32 * 6.;
                path.move_to(point(px(ox), px(y)));
                path.line_to(point(px(ox + 6.), px(y)));
                path.line_to(point(px(ox + 6.), px(y + 6.)));
                path.line_to(point(px(ox), px(y + 6.)));
                path.close();
                paint(window, path, hue(pack(r, g, b, a * 0.55 * fade)));
            }
        },
    )
    .size(px(6.))
    .h(px(48.))
    .into_any_element()
}

pub(super) fn logo(kind: Logo, ink: Hsla) -> AnyElement {
    let d: &'static str = match kind {
        Logo::GitHub => GITHUB,
        Logo::Vercel => VERCEL,
        Logo::None => "",
    };
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            if d.is_empty() {
                return;
            }
            let scale = bounds.size.width.as_f32() / 24.;
            let mut path = PathBuilder::fill();
            trace(
                &mut path,
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                scale,
                d,
            );
            if !d.ends_with('z') && !d.ends_with('Z') {
                path.close();
            }
            paint(window, path, ink);
        },
    )
    .size(px(14.))
    .into_any_element()
}

pub(super) fn icon_x(ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let s = bounds.size.width.as_f32() / 24.;
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let mut path = pen(2. * s);
            path.move_to(point(px(ox + 18. * s), px(oy + 6. * s)));
            path.line_to(point(px(ox + 6. * s), px(oy + 18. * s)));
            path.move_to(point(px(ox + 6. * s), px(oy + 6. * s)));
            path.line_to(point(px(ox + 18. * s), px(oy + 18. * s)));
            paint(window, path, ink);
        },
    )
    .size(px(12.))
    .into_any_element()
}

pub(super) fn icon_to(ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let s = bounds.size.width.as_f32() / 24.;
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let mut path = pen(1.8 * s);
            path.move_to(point(px(ox + 5. * s), px(oy + 12. * s)));
            path.line_to(point(px(ox + 19. * s), px(oy + 12. * s)));
            path.move_to(point(px(ox + 14. * s), px(oy + 7. * s)));
            path.line_to(point(px(ox + 19. * s), px(oy + 12. * s)));
            path.line_to(point(px(ox + 14. * s), px(oy + 17. * s)));
            paint(window, path, ink);
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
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

fn trace(path: &mut PathBuilder, ox: f32, oy: f32, scale: f32, d: &str) {
    let b = d.as_bytes();
    let mut i = 0;
    let mut cmd = 0u8;
    let mut x = 0.;
    let mut y = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let pt = |x: f32, y: f32| point(px(ox + x * scale), px(oy + y * scale));
    while i < b.len() {
        while i < b.len() && (b[i] == b' ' || b[i] == b',') {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        }
        if cmd == 0 {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        match cmd.to_ascii_lowercase() {
            b'z' => {
                x = sx;
                y = sy;
                path.close();
                cmd = 0;
            }
            b'm' => {
                let Some(dx) = svg_num(b, &mut i) else { break };
                let Some(dy) = svg_num(b, &mut i) else { break };
                if rel {
                    x += dx;
                    y += dy;
                } else {
                    x = dx;
                    y = dy;
                }
                path.move_to(pt(x, y));
                sx = x;
                sy = y;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'l' => {
                let Some(dx) = svg_num(b, &mut i) else { break };
                let Some(dy) = svg_num(b, &mut i) else { break };
                if rel {
                    x += dx;
                    y += dy;
                } else {
                    x = dx;
                    y = dy;
                }
                path.line_to(pt(x, y));
            }
            b'h' => {
                let Some(v) = svg_num(b, &mut i) else { break };
                x = if rel { x + v } else { v };
                path.line_to(pt(x, y));
            }
            b'v' => {
                let Some(v) = svg_num(b, &mut i) else { break };
                y = if rel { y + v } else { v };
                path.line_to(pt(x, y));
            }
            b'c' => {
                let mut p = [0.; 6];
                let mut ok = true;
                for slot in &mut p {
                    if let Some(v) = svg_num(b, &mut i) {
                        *slot = v;
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    break;
                }
                if rel {
                    p[0] += x;
                    p[1] += y;
                    p[2] += x;
                    p[3] += y;
                    p[4] += x;
                    p[5] += y;
                }
                path.cubic_bezier_to(pt(p[4], p[5]), pt(p[0], p[1]), pt(p[2], p[3]));
                x = p[4];
                y = p[5];
            }
            _ => break,
        }
    }
}

pub(super) fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Person => "Person",
        Kind::Agent => "Agent",
        Kind::Tool => "Tool",
    }
}

pub(super) fn work_ms(actor: usize, count: usize, laid: &Laid) -> Option<u32> {
    if ACTORS[actor].kind == Kind::Person {
        return None;
    }
    let latest = MSGS.iter().take(count).map(|msg| msg.at).max()?;
    let mut total = 0u32;
    let mut any = false;
    for bar in &laid.bars {
        if bar.col != actor {
            continue;
        }
        let start = MSGS[bar.msg].at;
        let end = MSGS
            .iter()
            .take(count)
            .find(|msg| msg.reply_to == Some(bar.msg))
            .map(|msg| msg.at)
            .unwrap_or(latest);
        total = total.saturating_add(end.saturating_sub(start));
        any = true;
    }
    any.then_some(total)
}

pub(super) fn timing(index: usize, count: usize, running: bool) -> Option<String> {
    let msg = &MSGS[index];
    if let Some(source) = msg.reply_to {
        if source < count {
            return Some(format!(
                "Took {}",
                dur(msg.at.saturating_sub(MSGS[source].at))
            ));
        }
    }
    if let Some(reply) = MSGS
        .iter()
        .take(count)
        .find(|other| other.reply_to == Some(index))
    {
        return Some(format!(
            "Answered in {}",
            dur(reply.at.saturating_sub(msg.at))
        ));
    }
    if msg.reply_to.is_none() && msg.from != msg.to && running {
        return Some("Waiting for the reply".into());
    }
    None
}

fn svg_num(b: &[u8], i: &mut usize) -> Option<f32> {
    let n = b.len();
    while *i < n && (b[*i] == b' ' || b[*i] == b',' || b[*i] == b'\n') {
        *i += 1;
    }
    if *i >= n || b[*i].is_ascii_alphabetic() {
        return None;
    }
    let start = *i;
    if b[*i] == b'+' || b[*i] == b'-' {
        *i += 1;
    }
    let mut dot = false;
    let mut digits = false;
    while *i < n {
        let c = b[*i];
        if c.is_ascii_digit() {
            digits = true;
            *i += 1;
        } else if c == b'.' && !dot {
            dot = true;
            *i += 1;
        } else {
            break;
        }
    }
    if !digits {
        *i = start;
        return None;
    }
    std::str::from_utf8(&b[start..*i]).ok()?.parse().ok()
}
