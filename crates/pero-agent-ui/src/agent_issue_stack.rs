//! Agent Issue Stack — affectUI stack and cycle preview.
//!
//! Gallery field: `Gallery::agent_issue_stack`. `tick` is the 50ms clock.
//! Card offset and opacity move through `with_animation`.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;

const TICK: f32 = 50.;
const INTERVAL: f32 = 3_200.;
const CARD_H: f32 = 164.;
const STRIP_H: f32 = 44.;
const STEP: f32 = 10.;
const PAD: f32 = 30.;
const DECK_STACK: f32 = 194.;
const DECK_CYCLE: f32 = 268.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Stack,
    Cycle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Pr,
    Merged,
    Branch,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Prio {
    Urgent,
    High,
    Medium,
    Low,
}

impl Prio {
    fn label(self) -> &'static str {
        match self {
            Self::Urgent => "Urgent",
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
        }
    }
    fn level(self) -> u8 {
        match self {
            Self::Urgent => 4,
            Self::High => 3,
            Self::Medium => 2,
            Self::Low => 1,
        }
    }
}

/// Cycle slots, in the web component's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Above = 0,
    Top = 1,
    Open = 2,
    Bottom = 3,
    Below = 4,
}

struct Issue {
    id: &'static str,
    title: &'static str,
    text: &'static str,
    time: &'static str,
    prio: Prio,
    kind: Kind,
    label: &'static str,
    users: u32,
    add: i32,
    del: i32,
    owner: &'static str,
    who: &'static str,
    working: bool,
    tint: u32,
    mark: u32,
}

const ISSUES: [Issue; 6] = [
    Issue { id: "auth", title: "Fix sign-up after the auth key rotation", text: "New accounts failed to create sessions once the signing key rotated. Triage found the cause and is testing the fix.", time: "4 min ago", prio: Prio::High, kind: Kind::Pr, label: "#412", users: 78, add: -1, del: 0, owner: "Triage", who: "triage", working: true, tint: 0xee3e9eff, mark: 0x0060e2c7 },
    Issue { id: "csv", title: "Add CSV export to the billing page", text: "Customers asked to download their invoices in bulk. Coder is adding an export with date range and currency.", time: "18 min ago", prio: Prio::Medium, kind: Kind::Branch, label: "feat/csv-export", users: 0, add: 214, del: 12, owner: "Coder", who: "coder", working: true, tint: 0xf28a2eff, mark: 0xa651f0d9 },
    Issue { id: "react", title: "Upgrade the app to React 19.2", text: "Moves the forms to actions and drops two polyfills. Waiting on a review before it goes to staging.", time: "32 min ago", prio: Prio::Medium, kind: Kind::Pr, label: "#415", users: 0, add: 96, del: 131, owner: "Upkeep", who: "upkeep", working: false, tint: 0x0190feff, mark: 0xf28a2ee6 },
    Issue { id: "docs", title: "API docs updated for v2.4", text: "Every new endpoint has an example now, and the old pagination guide points to the cursor version.", time: "1 h ago", prio: Prio::Low, kind: Kind::Merged, label: "#405", users: 0, add: 540, del: 310, owner: "Docs", who: "docs", working: false, tint: 0x22a55bff, mark: 0x22a55be6 },
    Issue { id: "loop", title: "Researcher loops on a rate-limited tool", text: "github.search_code returns 429 and the Researcher retries without backing off – 2,400 calls in ten minutes.", time: "Just now", prio: Prio::Urgent, kind: Kind::Branch, label: "fix/tool-backoff", users: 0, add: -1, del: 0, owner: "Watchdog", who: "watchdog", working: true, tint: 0xa651f0ff, mark: 0xe84855d9 },
    Issue { id: "invoice", title: "Round invoice totals once, not per line", text: "Some totals were a cent off from the PDF. The fix rounds the sum and adds tests for 14 currencies.", time: "2 h ago", prio: Prio::Medium, kind: Kind::Pr, label: "#409", users: 207, add: -1, del: 0, owner: "Ledger", who: "ledger", working: true, tint: 0x13b3a0ff, mark: 0x13b3a0e6 },
];

#[derive(Clone, Copy)]
struct Shift {
    epoch: u32,
    from: usize,
    to: usize,
    leave: Option<usize>,
    parked: Option<usize>,
    dir: i8,
    slide_x: f32,
}

impl Shift {
    fn settled() -> Self {
        Self {
            epoch: 0,
            from: 0,
            to: 0,
            leave: None,
            parked: None,
            dir: 0,
            slide_x: 0.,
        }
    }
}

#[derive(Clone, Copy)]
struct Pointer {
    x: f32,
    y: f32,
}

pub(super) struct AgentIssueStackState {
    pub(super) auto: bool,
    pub(super) index: usize,
    mode: Mode,
    clock: f32,
    leave_ms: f32,
    shift: Shift,
    drag: Option<Pointer>,
    hover: bool,
    armed: bool,
    drag_x: f32,
    recoil_from: f32,
    recoil_gen: u32,
    recoil_ms: f32,
}

impl AgentIssueStackState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            index: 0,
            mode: Mode::Stack,
            clock: 0.,
            leave_ms: 0.,
            shift: Shift::settled(),
            drag: None,
            hover: false,
            armed: false,
            drag_x: 0.,
            recoil_from: 0.,
            recoil_gen: 0,
            recoil_ms: 0.,
        }
    }

    pub(super) fn tick(&mut self) {
        if self.shift.leave.is_some() {
            self.leave_ms += TICK;
            if self.leave_ms >= 280. {
                self.shift.parked = self.shift.leave.take();
                self.leave_ms = 0.;
            }
        }
        if self.recoil_from != 0. && self.drag.is_none() {
            self.recoil_ms += TICK;
            if self.recoil_ms >= 420. {
                self.recoil_from = 0.;
                self.recoil_ms = 0.;
            }
        }
        if self.drag.is_some() || self.hover || !self.auto {
            return;
        }
        self.clock += TICK;
        if self.clock >= INTERVAL {
            self.clock = 0.;
            let next = self.index + 1;
            self.go(next, 1);
        }
    }

    fn go(&mut self, next: usize, dir: i8) {
        let n = ISSUES.len();
        if n < 2 {
            return;
        }
        let next = next % n;
        if next == self.index {
            return;
        }
        let from = self.index;
        self.shift = Shift {
            epoch: self.shift.epoch.wrapping_add(1),
            from,
            to: next,
            leave: if self.mode == Mode::Stack && dir > 0 {
                Some(from)
            } else {
                None
            },
            parked: None,
            dir,
            slide_x: self.drag_x,
        };
        self.index = next;
        self.clock = 0.;
        self.leave_ms = 0.;
        self.drag = None;
        self.armed = false;
        self.drag_x = 0.;
        self.recoil_from = 0.;
    }

    fn set_mode(&mut self, mode: Mode) {
        if self.mode == mode {
            return;
        }
        let auto = self.auto;
        *self = Self::new();
        self.mode = mode;
        self.auto = auto;
    }

    fn drag_to(&mut self, x: f32, y: f32) {
        let Some(origin) = self.drag else { return };
        let dx = x - origin.x;
        let dy = y - origin.y;
        if !self.armed {
            if dx.abs() <= 6. || dx.abs() <= dy.abs() {
                return;
            }
            self.armed = true;
        }
        self.drag_x = dx;
    }

    fn end_drag(&mut self) {
        if self.drag.is_none() {
            return;
        }
        let armed = self.armed;
        let x = self.drag_x;
        self.drag = None;
        self.armed = false;
        self.auto = false;
        if !armed {
            let next = self.index + 1;
            self.go(next, 1);
            return;
        }
        if x <= -60. {
            self.drag_x = x;
            let next = self.index + 1;
            self.go(next, 1);
        } else if x >= 60. {
            self.drag_x = x;
            let prev = self.index + ISSUES.len() - 1;
            self.go(prev, -1);
        } else {
            self.recoil_from = x;
            self.recoil_gen = self.recoil_gen.wrapping_add(1);
            self.recoil_ms = 0.;
            self.drag_x = 0.;
        }
    }
}

fn hue(c: u32) -> Hsla {
    rgba(c).into()
}

fn wash(rgb: u32) -> Hsla {
    hue((rgb & 0xffff_ff00) | 0x1f)
}

struct Skin {
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    bars: Hsla,
    urgent: Hsla,
    title: FontWeight,
    name: FontWeight,
    card_radius: f32,
    strip_radius: f32,
    open_radius: f32,
    tile_radius: f32,
    btn_radius: f32,
    shadow: Vec<BoxShadow>,
    front: Vec<BoxShadow>,
}

fn skin(look: Look) -> Skin {
    let default = look == Look::Default;
    let line = hue(if default { 0xecececff } else { 0x0000000f });
    let ring = if default { 1. } else { 0.5 };
    let soft = hue(if default { 0x0000000a } else { 0x0000000d });
    let lift = hue(0x00000029);
    let ring_shadow = BoxShadow::new(px(0.), px(0.), if default { line } else { hue(0x00000012) })
        .spread_radius(px(ring));
    Skin {
        card: hue(0xffffffff),
        strong: hue(if default { 0x171717ff } else { 0x000000ff }),
        ink: hue(if default { 0x171717ff } else { 0x000000e0 }),
        text: hue(if default { 0x6b6b6bff } else { 0x0000009c }),
        muted: hue(if default { 0x8a8a8aff } else { 0x00000073 }),
        bars: hue(if default { 0x6b6b6bff } else { 0x0000009e }),
        urgent: hue(0xe5533dff),
        title: if default {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        },
        name: if default {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        },
        card_radius: if default { 16. } else { 14. },
        strip_radius: if default { 12. } else { 11. },
        open_radius: if default { 16. } else { 14. },
        tile_radius: if default { 8. } else { 7. },
        btn_radius: if default { 999. } else { 6. },
        shadow: if default {
            vec![
                BoxShadow::new(px(0.), px(0.), line).spread_radius(px(ring)),
                BoxShadow::new(px(0.), px(1.), soft).blur_radius(px(2.)),
            ]
        } else {
            vec![
                BoxShadow::new(px(0.), px(0.), line).spread_radius(px(ring)),
                BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                    .blur_radius(px(1.))
                    .spread_radius(px(-1.)),
                BoxShadow::new(px(0.), px(1.), soft).blur_radius(px(2.)),
            ]
        },
        front: vec![
            ring_shadow,
            BoxShadow::new(px(0.), px(if default { 12. } else { 10. }), lift)
                .blur_radius(px(28.))
                .spread_radius(px(-12.)),
            BoxShadow::new(px(0.), px(1.), soft).blur_radius(px(2.)),
        ],
    }
}

#[derive(Clone, Copy)]
struct Pose {
    top: f32,
    inset: f32,
    h: f32,
    radius: f32,
    opacity: f32,
    x: f32,
}

fn pose_on(el: Stateful<Div>, p: Pose) -> Stateful<Div> {
    el.top(px(p.top))
        .left(px(p.inset + p.x))
        .right(px(p.inset - p.x))
        .h(px(p.h))
        .rounded(px(p.radius))
        .opacity(p.opacity)
}

fn mix(a: Pose, b: Pose, g: f32, o: f32) -> Pose {
    Pose {
        top: a.top + (b.top - a.top) * g,
        inset: a.inset + (b.inset - a.inset) * g,
        h: a.h + (b.h - a.h) * g,
        radius: a.radius + (b.radius - a.radius) * g,
        opacity: a.opacity + (b.opacity - a.opacity) * o,
        x: a.x + (b.x - a.x) * g,
    }
}

fn curve(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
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

fn stack_ease(t: f32) -> f32 {
    curve(t, 0.32, 0.72, 0., 1.)
}

fn css_ease(t: f32) -> f32 {
    curve(t, 0.25, 0.1, 0.25, 1.)
}

fn ease_io(t: f32) -> f32 {
    if t < 0.5 {
        2. * t * t
    } else {
        let x = -2. * t + 2.;
        1. - x * x / 2.
    }
}

fn offset_of(card: usize, front: usize, n: usize) -> usize {
    (card + n - front) % n
}

fn slot_of(offset: usize, n: usize) -> Slot {
    if offset == 0 {
        Slot::Open
    } else if offset == 1 {
        Slot::Top
    } else if n >= 4 && offset == n - 1 {
        Slot::Bottom
    } else if n >= 3 && offset == (if n >= 4 { n - 2 } else { n - 1 }) {
        Slot::Below
    } else {
        Slot::Above
    }
}

fn wraps(dir: i8, from: Slot, to: Slot) -> bool {
    let (a, b) = (from as i8, to as i8);
    (dir > 0 && b < a) || (dir < 0 && b > a)
}

fn stack_pose(offset: usize, radius: f32) -> Pose {
    let d = (offset as f32).min(3.);
    let scale = 1. - d * 0.05;
    Pose {
        top: PAD - d * STEP,
        inset: (1. - scale) * 180.,
        h: CARD_H * scale,
        radius,
        opacity: match offset.min(4) {
            0 => 1.,
            1 => 0.85,
            2 => 0.6,
            3 => 0.35,
            _ => 0.,
        },
        x: 0.,
    }
}

fn leave_to(radius: f32) -> Pose {
    let scale = 0.96;
    Pose {
        top: PAD + 28.,
        inset: (1. - scale) * 180.,
        h: CARD_H * scale,
        radius,
        opacity: 0.,
        x: 0.,
    }
}

fn cycle_pose(slot: Slot, sk: &Skin) -> Pose {
    let (top, inset, h, open, opacity) = match slot {
        Slot::Above => (-22., 24., STRIP_H, false, 0.),
        Slot::Top => (0., 14., STRIP_H, false, 1.),
        Slot::Open => (52., 0., CARD_H, true, 1.),
        Slot::Bottom => (224., 14., STRIP_H, false, 1.),
        Slot::Below => (246., 24., STRIP_H, false, 0.),
    };
    Pose {
        top,
        inset,
        h,
        radius: if open {
            sk.open_radius
        } else {
            sk.strip_radius
        },
        opacity,
        x: 0.,
    }
}

fn paint_rank(i: usize, state: &AgentIssueStackState) -> i32 {
    let n = ISSUES.len();
    if state.mode == Mode::Stack {
        if state.shift.leave == Some(i) {
            100
        } else {
            -(offset_of(i, state.index, n) as i32)
        }
    } else {
        match slot_of(offset_of(i, state.index, n), n) {
            Slot::Above | Slot::Below => 0,
            Slot::Top | Slot::Bottom => 1,
            Slot::Open => 2,
        }
    }
}

fn glyph(data: &'static str, size: f32, color: Hsla) -> Svg {
    svg()
        .data(data.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(color)
}

fn issue_svg(id: &str) -> &'static str {
    match id {
        "auth" => KEY,
        "csv" => CARD_ICON,
        "react" => UP,
        "docs" => DOC,
        "loop" => LOOP,
        _ => RECEIPT,
    }
}

fn ref_svg(kind: Kind) -> &'static str {
    match kind {
        Kind::Pr => PR,
        Kind::Merged => MERGED,
        Kind::Branch => BRANCH,
    }
}

fn mark_bits(who: &str) -> [u8; 9] {
    match who {
        "triage" => [0, 0, 0, 1, 0, 1, 1, 1, 1],
        "coder" => [1, 0, 1, 1, 0, 1, 0, 1, 0],
        "upkeep" => [1, 0, 1, 0, 0, 0, 1, 1, 1],
        "docs" => [1, 1, 1, 0, 1, 0, 1, 1, 1],
        "watchdog" => [1, 0, 1, 1, 1, 1, 0, 0, 0],
        "ledger" => [1, 1, 1, 1, 1, 1, 1, 0, 1],
        _ => [1, 0, 1, 0, 1, 0, 1, 0, 1],
    }
}

fn twinkle(t: f32, delay: f32) -> f32 {
    let phase = (t - delay / 1200.).rem_euclid(1.);
    0.2 + 0.8 * ease_io((phase - 0.5).abs() * 2.)
}

fn pixel_mark(who: &str, color: Hsla, working: bool) -> Div {
    let bits = mark_bits(who);
    let mut col = div()
        .w(px(16.))
        .h(px(16.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(1.5));
    for row in 0..3 {
        let mut line = div().flex().gap(px(1.5));
        for col_i in 0..3 {
            let i = row * 3 + col_i;
            let on = bits[i] == 1;
            let dot = div().size(px(3.)).rounded(px(0.75)).bg(color);
            line = line.child(if working && on {
                let delay = ((i / 3 + i % 3) * 120) as f32;
                dot.with_animation(
                    format!("ais-px-{who}-{i}"),
                    Animation::new(Duration::from_millis(1200)).repeat_synced(),
                    move |el, t| el.opacity(twinkle(t, delay)),
                )
                .into_any_element()
            } else if working {
                dot.opacity(0.16).into_any_element()
            } else if on {
                dot.into_any_element()
            } else {
                dot.opacity(0.).into_any_element()
            });
        }
        col = col.child(line);
    }
    col
}

fn bars(prio: Prio, sk: &Skin) -> Div {
    let color = if prio == Prio::Urgent {
        sk.urgent
    } else {
        sk.bars
    };
    let mut row = div()
        .w(px(14.))
        .h(px(14.))
        .pb(px(1.))
        .flex_shrink_0()
        .flex()
        .items_end()
        .justify_center()
        .gap(px(1.));
    for (i, h) in [4., 7., 10.].into_iter().enumerate() {
        row = row.child(
            div()
                .w(px(3.))
                .h(px(h))
                .rounded(px(0.9))
                .bg(color)
                .opacity(if (i as u8) < prio.level() { 1. } else { 0.3 }),
        );
    }
    row
}

fn tile(issue: &Issue, sk: &Skin, small: bool) -> Div {
    let (box_size, icon) = if small { (26., 15.) } else { (24., 14.) };
    div()
        .size(px(box_size))
        .flex_shrink_0()
        .rounded(px(sk.tile_radius))
        .flex()
        .items_center()
        .justify_center()
        .bg(wash(issue.tint))
        .child(glyph(issue_svg(issue.id), icon, hue(issue.tint)))
}

fn reference(issue: &Issue, sk: &Skin, narrow: bool) -> Div {
    let mut row = div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.muted)
        .child(glyph(ref_svg(issue.kind), 14., sk.muted))
        .child(div().min_w_0().truncate().child(issue.label));
    if narrow {
        row = row.max_w(relative(0.42));
    }
    row
}

fn full_body(issue: &Issue, sk: &Skin) -> Div {
    let who = if issue.working {
        format!("{} is on it", issue.owner)
    } else {
        issue.owner.to_string()
    };
    div()
        .w_full()
        .h(px(CARD_H))
        .flex()
        .flex_col()
        .px(px(16.))
        .pt(px(14.))
        .child(
            div()
                .h(px(24.))
                .mb(px(10.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(tile(issue, sk, false))
                .child(reference(issue, sk, false))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_right()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(sk.muted)
                        .child(issue.time),
                ),
        )
        .child(
            div()
                .truncate()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(sk.title)
                .text_color(sk.strong)
                .child(issue.title),
        )
        .child(
            div()
                .mt(px(4.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(sk.text)
                .line_clamp(2)
                .child(issue.text),
        )
        .child(
            div()
                .mt_auto()
                .mb(px(14.))
                .h(px(20.))
                .flex()
                .items_center()
                .gap(px(10.))
                .text_size(px(12.))
                .line_height(px(16.))
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_color(sk.text)
                        .child(bars(issue.prio, sk))
                        .child(issue.prio.label()),
                )
                .child(stat(issue, sk))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(6.))
                        .text_color(sk.muted)
                        .child(div().min_w_0().truncate().child(who))
                        .child(pixel_mark(issue.who, hue(issue.mark), issue.working)),
                ),
        )
}

fn stat(issue: &Issue, sk: &Skin) -> AnyElement {
    if issue.users > 0 {
        div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(4.))
            .text_color(sk.text)
            .child(glyph(USERS, 14., sk.muted))
            .child(format!("{}", issue.users))
            .into_any_element()
    } else if issue.add >= 0 {
        div()
            .flex_shrink_0()
            .flex()
            .gap(px(6.))
            .text_color(sk.text)
            .child(format!("+{}", issue.add))
            .child(format!("−{}", issue.del))
            .into_any_element()
    } else {
        div().into_any_element()
    }
}

fn strip(issue: &Issue, sk: &Skin) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(STRIP_H))
        .pl(px(9.))
        .pr(px(12.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(tile(issue, sk, true))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(sk.name)
                .text_color(sk.ink)
                .child(issue.title),
        )
        .child(reference(issue, sk, true))
}

fn fade(el: Div, id: String, from: f32, to: f32, ms: u64) -> AnyElement {
    if (from - to).abs() < 0.01 {
        el.opacity(to).into_any_element()
    } else {
        el.with_animation(
            id,
            Animation::new(Duration::from_millis(ms)),
            move |node, t| node.opacity(from + (to - from) * css_ease(t)),
        )
        .into_any_element()
    }
}

fn play(el: Stateful<Div>, id: String, ms: u64, from: Pose, to: Pose, fade_at: f32) -> AnyElement {
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(ms)),
        move |node, t| {
            pose_on(
                node,
                mix(from, to, stack_ease(t), css_ease((t / fade_at).min(1.))),
            )
        },
    )
    .into_any_element()
}

fn still(el: Stateful<Div>, pose: Pose) -> AnyElement {
    pose_on(el, pose).into_any_element()
}

#[derive(Clone, Copy)]
enum FadeKind {
    Steady(f32),
    ToOpen,
    FromOpen,
}

fn span(t: f32, clock: f32, start_ms: f32, dur_ms: f32) -> f32 {
    ((t - start_ms / clock) / (dur_ms / clock)).clamp(0., 1.)
}

fn strip_alpha(kind: FadeKind, t: f32) -> f32 {
    match kind {
        FadeKind::Steady(v) => v,
        FadeKind::ToOpen => 1. - css_ease(span(t, 640., 0., 160.)),
        FadeKind::FromOpen => {
            if t <= 240. / 640. {
                0.
            } else {
                css_ease(span(t, 640., 240., 260.))
            }
        }
    }
}

fn full_alpha(kind: FadeKind, t: f32) -> f32 {
    match kind {
        FadeKind::Steady(v) => v,
        FadeKind::ToOpen => {
            if t <= 180. / 660. {
                0.
            } else {
                css_ease(span(t, 660., 180., 380.))
            }
        }
        FadeKind::FromOpen => 1. - css_ease(span(t, 660., 0., 200.)),
    }
}

fn full_shift(kind: FadeKind, t: f32) -> f32 {
    match kind {
        // 180ms delay + 480ms, which runs 20ms past the 640ms card morph.
        FadeKind::ToOpen => 6. * (1. - stack_ease(span(t, 660., 180., 480.))),
        FadeKind::FromOpen => 6. * css_ease(span(t, 660., 0., 200.)),
        FadeKind::Steady(_) => 0.,
    }
}

fn track_drag(mut el: Stateful<Div>, cx: &mut Context<Gallery>) -> Stateful<Div> {
    el = el.on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
        if g.agent_issue_stack.drag.is_none() {
            return;
        }
        g.agent_issue_stack
            .drag_to(f32::from(ev.position.x), f32::from(ev.position.y));
        cx.notify();
    }));
    el = el.on_mouse_up(
        MouseButton::Left,
        cx.listener(|g, _: &MouseUpEvent, _, cx| {
            g.agent_issue_stack.end_drag();
            cx.notify();
        }),
    );
    el.on_mouse_up_out(
        MouseButton::Left,
        cx.listener(|g, _: &MouseUpEvent, _, cx| {
            g.agent_issue_stack.end_drag();
            cx.notify();
        }),
    )
}

pub(super) fn agent_issue_stack_view(
    state: &AgentIssueStackState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let n = ISSUES.len();
    let deck_h = if state.mode == Mode::Stack {
        DECK_STACK
    } else {
        DECK_CYCLE
    };
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|i| paint_rank(*i, state));
    let mut cards = Vec::with_capacity(n);
    for i in order {
        cards.push(card(i, state, &sk, cx));
    }
    let deck = track_drag(
        div()
            .id("ais-deck")
            .relative()
            .w_full()
            .h(px(deck_h))
            .children(cards),
        cx,
    );
    let mut column = div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(14.))
        .child(deck);
    if state.mode == Mode::Stack && n > 1 {
        column = column.child(nav(state, &sk, cx));
    }
    div()
        .id("agent-issue-stack")
        .w(px(360.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(24.))
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(sk.text)
        .child(mode_switch(state, cx))
        .child(column)
        .on_mouse_move(cx.listener(|g, _: &MouseMoveEvent, _, cx| {
            if !g.agent_issue_stack.hover {
                g.agent_issue_stack.hover = true;
                cx.notify();
            }
        }))
        .on_mouse_exit(cx.listener(|g, _: &MouseExitEvent, _, cx| {
            if g.agent_issue_stack.hover {
                g.agent_issue_stack.hover = false;
                g.agent_issue_stack.clock = 0.;
                cx.notify();
            }
        }))
        .into_any_element()
}

fn card(
    i: usize,
    state: &AgentIssueStackState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let n = ISSUES.len();
    let issue = &ISSUES[i];
    let shift = state.shift;
    let from_off = offset_of(i, shift.from, n);
    let to_off = offset_of(i, shift.to, n);
    let leaving = shift.leave == Some(i);
    let parked = shift.parked == Some(i);
    let moving = shift.from != shift.to && !leaving && !parked;
    let front = to_off == 0;
    let mut shell = div()
        .id(format!("ais-{}", issue.id))
        .absolute()
        .bg(sk.card)
        .shadow(if lifted(state, i, to_off) {
            sk.front.clone()
        } else {
            sk.shadow.clone()
        });
    if state.mode == Mode::Stack && front && !leaving {
        shell = track_drag(shell.cursor_pointer(), cx);
        shell = shell.on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, ev: &MouseDownEvent, _, cx| {
                if g.agent_issue_stack.mode != Mode::Stack {
                    return;
                }
                g.agent_issue_stack.drag = Some(Pointer {
                    x: f32::from(ev.position.x),
                    y: f32::from(ev.position.y),
                });
                g.agent_issue_stack.armed = false;
                g.agent_issue_stack.drag_x = 0.;
                cx.notify();
            }),
        );
    } else if clickable(state, to_off) {
        shell = shell
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_issue_stack.auto = false;
                if g.agent_issue_stack.mode == Mode::Cycle {
                    let n = ISSUES.len();
                    let slot = slot_of(offset_of(i, g.agent_issue_stack.index, n), n);
                    if slot == Slot::Top {
                        let next = g.agent_issue_stack.index + 1;
                        g.agent_issue_stack.go(next, 1);
                    } else if slot == Slot::Bottom {
                        let prev = g.agent_issue_stack.index + n - 1;
                        g.agent_issue_stack.go(prev, -1);
                    }
                } else {
                    g.agent_issue_stack.go(i, -1);
                }
                cx.notify();
            }));
    }
    if state.mode == Mode::Cycle {
        cycle_shell(
            shell.overflow_hidden(),
            issue,
            state,
            sk,
            from_off,
            to_off,
            moving,
        )
    } else {
        stack_shell(
            shell, i, issue, state, sk, from_off, to_off, leaving, parked, moving, front,
        )
    }
}

fn lifted(state: &AgentIssueStackState, i: usize, to_off: usize) -> bool {
    state.shift.leave == Some(i)
        || if state.mode == Mode::Stack {
            to_off == 0
        } else {
            slot_of(to_off, ISSUES.len()) == Slot::Open
        }
}

fn clickable(state: &AgentIssueStackState, to_off: usize) -> bool {
    if state.mode == Mode::Cycle {
        matches!(slot_of(to_off, ISSUES.len()), Slot::Top | Slot::Bottom)
    } else {
        (1..4).contains(&to_off)
    }
}

fn stack_shell(
    shell: Stateful<Div>,
    i: usize,
    issue: &Issue,
    state: &AgentIssueStackState,
    sk: &Skin,
    from_off: usize,
    to_off: usize,
    leaving: bool,
    parked: bool,
    moving: bool,
    front: bool,
) -> AnyElement {
    let radius = sk.card_radius;
    let from_body = if from_off == 0 { 1. } else { 0. };
    let to_body = if to_off == 0 || leaving { 1. } else { 0. };
    let body = fade(
        full_body(issue, sk),
        format!("ais-b-{}-{}", issue.id, state.shift.epoch),
        if parked { to_body } else { from_body },
        to_body,
        240,
    );
    let shell = shell.child(
        div()
            .w_full()
            .h_full()
            .overflow_hidden()
            .rounded(px(radius))
            .child(body),
    );
    if state.armed && state.drag.is_some() && front {
        let mut pose = stack_pose(0, radius);
        pose.x = state.drag_x;
        return still(shell, pose);
    }
    if leaving {
        let mut from = stack_pose(0, radius);
        from.x = state.shift.slide_x;
        return play(
            shell,
            format!("ais-leave-{}-{}", issue.id, state.shift.epoch),
            280,
            from,
            leave_to(radius),
            220. / 280.,
        );
    }
    if state.shift.from == state.shift.to && state.recoil_from != 0. && front {
        let mut from = stack_pose(0, radius);
        from.x = state.recoil_from;
        return play(
            shell,
            format!("ais-recoil-{}", state.recoil_gen),
            420,
            from,
            stack_pose(0, radius),
            320. / 420.,
        );
    }
    let mut from = stack_pose(from_off, radius);
    if i == state.shift.from {
        from.x = state.shift.slide_x;
    }
    let to = stack_pose(to_off, radius);
    if moving && (from.top != to.top || (from.opacity - to.opacity).abs() > 0.01 || from.x != 0.) {
        play(
            shell,
            format!("ais-mv-{}-{}", issue.id, state.shift.epoch),
            420,
            from,
            to,
            320. / 420.,
        )
    } else {
        still(shell, to)
    }
}

fn cycle_shell(
    shell: Stateful<Div>,
    issue: &Issue,
    state: &AgentIssueStackState,
    sk: &Skin,
    from_off: usize,
    to_off: usize,
    moving: bool,
) -> AnyElement {
    let n = ISSUES.len();
    let from_slot = slot_of(from_off, n);
    let to_slot = slot_of(to_off, n);
    let snap = moving && wraps(state.shift.dir, from_slot, to_slot);
    let kind = if !moving || snap || from_slot == to_slot {
        FadeKind::Steady(if to_slot == Slot::Open { 1. } else { 0. })
    } else if to_slot == Slot::Open {
        FadeKind::ToOpen
    } else if from_slot == Slot::Open {
        FadeKind::FromOpen
    } else {
        FadeKind::Steady(0.)
    };
    let strip_el = if matches!(kind, FadeKind::Steady(_)) {
        strip(issue, sk)
            .opacity(if to_slot == Slot::Open { 0. } else { 1. })
            .into_any_element()
    } else {
        strip(issue, sk)
            .with_animation(
                format!("ais-strip-{}-{}", issue.id, state.shift.epoch),
                Animation::new(Duration::from_millis(640)),
                move |el, t| el.opacity(strip_alpha(kind, t)),
            )
            .into_any_element()
    };
    let full = if let FadeKind::Steady(v) = kind {
        full_body(issue, sk).opacity(v).into_any_element()
    } else {
        full_body(issue, sk)
            .with_animation(
                format!("ais-full-{}-{}", issue.id, state.shift.epoch),
                Animation::new(Duration::from_millis(660)),
                move |el, t| el.opacity(full_alpha(kind, t)).mt(px(full_shift(kind, t))),
            )
            .into_any_element()
    };
    let shell = shell.child(
        div()
            .relative()
            .w_full()
            .h_full()
            .overflow_hidden()
            .child(strip_el)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(relative(0.5))
                    .ml(px(-180.))
                    .w(px(360.))
                    .child(full),
            ),
    );
    let from = cycle_pose(from_slot, sk);
    let to = cycle_pose(to_slot, sk);
    if moving && !snap && from_slot != to_slot {
        play(
            shell,
            format!("ais-cy-{}-{}", issue.id, state.shift.epoch),
            640,
            from,
            to,
            360. / 640.,
        )
    } else {
        still(shell, to)
    }
}

fn nav(state: &AgentIssueStackState, sk: &Skin, cx: &mut Context<Gallery>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(arrow("ais-prev", true, sk, cx))
        .child(
            div()
                .min_w(px(44.))
                .text_center()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child(format!("{} / {}", state.index + 1, ISSUES.len())),
        )
        .child(arrow("ais-next", false, sk, cx))
}

fn arrow(id: &'static str, prev: bool, sk: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let ink = sk.ink;
    let rest = sk.text;
    div()
        .id(id)
        .group(id)
        .size(px(28.))
        .rounded(px(sk.btn_radius))
        .bg(sk.card)
        .shadow(sk.shadow.clone())
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(rest)
        .hover(move |el| el.text_color(ink))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_issue_stack.auto = false;
            let n = ISSUES.len();
            if prev {
                g.agent_issue_stack
                    .go(g.agent_issue_stack.index + n - 1, -1);
            } else {
                g.agent_issue_stack.go(g.agent_issue_stack.index + 1, 1);
            }
            cx.notify();
        }))
        .child(
            svg()
                .data((if prev { LEFT } else { RIGHT }).as_bytes())
                .size(px(16.))
                .flex_shrink_0()
                .text_color(rest)
                .group_hover(id, move |el| el.text_color(ink)),
        )
}

fn mode_switch(state: &AgentIssueStackState, cx: &mut Context<Gallery>) -> Div {
    div()
        .flex()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(8.))
        .bg(hue(0x0000000a))
        .child(mode_opt("ais-mode-stack", "Stack", Mode::Stack, state, cx))
        .child(mode_opt("ais-mode-cycle", "Cycle", Mode::Cycle, state, cx))
}

fn mode_opt(
    id: &'static str,
    label: &'static str,
    mode: Mode,
    state: &AgentIssueStackState,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let on = state.mode == mode;
    let mut btn = div()
        .id(id)
        .h(px(24.))
        .px(px(12.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_issue_stack.set_mode(mode);
            cx.notify();
        }));
    btn = if on {
        btn.bg(hue(0xffffffff))
            .text_color(hue(0x000000e0))
            .shadow(vec![
                BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
                BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.)),
            ])
    } else {
        btn.text_color(hue(0x00000080))
            .hover(|el| el.text_color(hue(0x000000e0)))
    };
    btn.child(label)
}

const KEY: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="15" r="4"/><path d="M11 12l8.5-8.5M16.5 6.5l2.5 2.5M14.5 8.5l2 2"/></svg>"##;
const CARD_ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="3"/><path d="M3 10h18M7 15h5"/></svg>"##;
const UP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19V6M6.5 11.5L12 6l5.5 5.5"/><path d="M5 21h14"/></svg>"##;
const DOC: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 3.5h7l4.5 4.5V20a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V4.5a1 1 0 0 1 1-1z"/><path d="M9 12h7M9 16h7M9 8h3"/></svg>"##;
const LOOP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3"/><path d="M19.5 4.5v4h-4"/></svg>"##;
const RECEIPT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 3.5h12v16l-2-1.3-2 1.3-2-1.3-2 1.3-2-1.3L6 19.5z"/><path d="M9 8h6M9 12h6M9 16h4"/></svg>"##;
const PR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="5.5" r="2.5"/><circle cx="6" cy="18.5" r="2.5"/><circle cx="18" cy="18.5" r="2.5"/><path d="M6 8v8M18 16V9.5a3 3 0 0 0-3-3h-4"/><path d="M13 4l-2.5 2.5L13 9"/></svg>"##;
const MERGED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="5.5" r="2.5"/><circle cx="6" cy="18.5" r="2.5"/><circle cx="18" cy="12" r="2.5"/><path d="M6 8v8M6 8c0 2.5 2 4 4.5 4h5"/></svg>"##;
const BRANCH: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="18.5" r="2.5"/><circle cx="18" cy="5.5" r="2.5"/><circle cx="6" cy="5.5" r="2.5"/><path d="M6 8v8M18 8c0 5-6 4.5-11 9"/></svg>"##;
const USERS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#000"><circle cx="12" cy="7.5" r="3.5"/><path d="M5.5 19.2c.4-3.3 3.1-5.7 6.5-5.7s6.1 2.4 6.5 5.7c.1.7-.5 1.3-1.2 1.3H6.7c-.7 0-1.3-.6-1.2-1.3z"/><circle cx="5.2" cy="9.3" r="2.4" opacity=".7"/><circle cx="18.8" cy="9.3" r="2.4" opacity=".7"/></svg>"##;
const LEFT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6l-6 6 6 6"/></svg>"##;
const RIGHT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6-6 6"/></svg>"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn script_advances_then_a_stopped_clock_holds() {
        let mut state = AgentIssueStackState::new();
        for _ in 0..63 {
            state.tick();
        }
        assert_eq!(state.index, 0);
        state.tick();
        assert_eq!(state.index, 1);
        assert_eq!(state.shift.leave, Some(0));
        for _ in 0..5 {
            state.tick();
        }
        assert_eq!(state.shift.leave, Some(0));
        state.tick();
        assert_eq!(state.shift.parked, Some(0));
        state.go(0, -1);
        assert!(state.shift.leave.is_none());
        state.auto = false;
        for _ in 0..80 {
            state.tick();
        }
        assert_eq!(state.index, 0);
    }

    #[::core::prelude::v1::test]
    fn cycle_slots_and_stack_depth() {
        assert_eq!(slot_of(0, 6), Slot::Open);
        assert_eq!(slot_of(1, 6), Slot::Top);
        assert_eq!(slot_of(5, 6), Slot::Bottom);
        assert_eq!(slot_of(4, 6), Slot::Below);
        assert_eq!(slot_of(3, 6), Slot::Above);
        assert!(wraps(1, Slot::Below, Slot::Above));
        assert!(!wraps(1, Slot::Open, Slot::Bottom));
        let front = stack_pose(0, 14.);
        let back = stack_pose(3, 14.);
        assert!(
            back.top < front.top
                && back.h < front.h
                && back.inset > front.inset
                && back.opacity < front.opacity
        );
        assert!(
            stack_ease(0.).abs() < 1e-3
                && (stack_ease(1.) - 1.).abs() < 1e-3
                && stack_ease(0.4) > 0.7
        );
    }
}
