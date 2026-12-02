//! Conflict Radar — a column per agent, a row per file, then a way to merge.
//!
//! Gallery calls `tick` every 50ms. The web demo samples every 200ms; the
//! thresholds are the same real times. Edits enter at each `from`, agents
//! finish at 10.5s / 11.5s / 14s, auto-resolve lands at 16.5s and 19.5s, and
//! the loop restarts once the clock passes 26s. A click clears `auto`.
//!
//! Motion follows the stylesheets: grow 520ms and draw 560ms on
//! cubic-bezier(0.22, 1, 0.36, 1), lost bars ease to 12px over 300ms, sheen
//! 1300ms linear, sweep 1600ms ease-in-out alternate, breathe 1400ms
//! ease-in-out alternate, swap 320ms (ways 360ms), kept badge 380ms, tooltips
//! wait 80ms then fade over 140ms. A way click keeps the row for 700ms.

macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::conflict_radar_mark::{Logo, check, logo, radar};
use super::gallery::Gallery;
use crate::look::Look;

const STEP_MS: u32 = 50;
const LOOP_MS: u32 = 26_000;
const COL: f32 = 104.;
const COLS: f32 = COL * 3.;
const ROW: f32 = 36.;
const HEAD: f32 = 32.;
const ROOT: f32 = 560.;
const BARS: usize = 18;
const KPI_W: f32 = 232.;

struct Agent { id: &'static str, name: &'static str, model: &'static str, logo: Logo, done: u32 }
struct Edit { path: &'static str, agent: &'static str, a: u16, b: u16, from: u32, to: u32, summary: Option<&'static str> }

const AGENTS: [Agent; 3] = [
    Agent { id: "fix", name: "Checkout", model: "Opus 5.5 · fix/flaky-checkout", logo: Logo::Claude, done: 10_500 },
    Agent { id: "stripe", name: "Stripe v2", model: "GPT-5 · chore/stripe-v2", logo: Logo::OpenAi, done: 11_500 },
    Agent { id: "retry", name: "Retries", model: "Grok 4 · feat/payment-retry", logo: Logo::Grok, done: 14_000 },
];
const FILES: [&str; 6] = [
    "src/checkout/payment.ts", "src/checkout/receipt.tsx", "tests/checkout.spec.ts",
    "src/lib/stripe.ts", "src/lib/retry.ts", "package.json",
];
const EDITS: [Edit; 10] = [
    Edit { path: "src/lib/stripe.ts", agent: "stripe", a: 1, b: 120, from: 600, to: 5_000, summary: None },
    Edit { path: "src/checkout/receipt.tsx", agent: "fix", a: 12, b: 30, from: 1_000, to: 3_500, summary: None },
    Edit { path: "src/lib/retry.ts", agent: "retry", a: 1, b: 48, from: 1_500, to: 6_000, summary: None },
    Edit { path: "package.json", agent: "stripe", a: 18, b: 18, from: 2_000, to: 2_800, summary: None },
    Edit { path: "src/checkout/payment.ts", agent: "fix", a: 40, b: 68, from: 3_000, to: 7_000, summary: Some("Waits for the charge to settle before the receipt renders") },
    Edit { path: "src/checkout/payment.ts", agent: "stripe", a: 52, b: 80, from: 5_500, to: 11_000, summary: Some("Moves to PaymentIntents.confirm with an idempotency key") },
    Edit { path: "tests/checkout.spec.ts", agent: "fix", a: 20, b: 44, from: 6_500, to: 10_000, summary: Some("Waits for the payment before it looks for the receipt") },
    Edit { path: "src/checkout/payment.ts", agent: "retry", a: 44, b: 58, from: 7_500, to: 12_000, summary: Some("Wraps the charge in three retries with backoff") },
    Edit { path: "tests/checkout.spec.ts", agent: "retry", a: 30, b: 52, from: 9_000, to: 13_000, summary: Some("Adds a case where the first two charges fail") },
    Edit { path: "src/checkout/receipt.tsx", agent: "retry", a: 90, b: 104, from: 12_000, to: 13_500, summary: None },
];
const RESOLVE: [(u32, &str, &str); 2] = [
    (16_500, "src/checkout/payment.ts", "stripe"),
    (19_500, "tests/checkout.spec.ts", "retry"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Clean, Conflict, Settled }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role { None, Edit, Conflict, Kept, Lost }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hot { Head(u8), Row(u8), Cell(u8, u8) }

#[derive(Clone, Copy)]
struct Overlap { ids: [&'static str; 3], n: u8, from: u16, to: u16 }
impl Overlap {
    fn has(self, id: &str) -> bool { self.ids[..self.n as usize].iter().any(|agent| *agent == id) }
    fn list(self) -> Vec<&'static str> { self.ids[..self.n as usize].to_vec() }
}
#[derive(Clone, Copy)]
struct ShownEdit { agent: &'static str, a: u16, b: u16, from: u32, summary: Option<&'static str>, active: bool }
struct Shown { path: &'static str, edits: Vec<ShownEdit>, overlap: Option<Overlap>, pick: Option<&'static str>, kind: Kind }

#[derive(Clone, Copy)]
struct Skin {
    clean: bool, tray: Hsla, card: Hsla, strong: Hsla, ink: Hsla, text: Hsla, muted: Hsla, faint: Hsla,
    line: Hsla, fill: Hsla, wash: Hsla, select: Hsla, zebra: Hsla, pressed: Hsla,
    edit_bg: Hsla, edit_edge: Hsla, edit_ink: Hsla, hit_bg: Hsla, hit_edge: Hsla, hit: Hsla, hit_row: Hsla,
    ok_bg: Hsla, ok_edge: Hsla, ok: Hsla, ok_tag: Hsla, ok_tag_bg: Hsla, chip: Hsla, chip_ink: Hsla, radar: Hsla,
    font: f32, radius: f32, bar_h: f32, merge_h: f32, merge_px: f32, merge_font: f32, merge_r: f32,
    pick_h: f32, way_r: f32, rule: f32, weight: FontWeight,
}

pub(super) struct ConflictRadarState {
    pub(super) auto: bool,
    ms: u32,
    loop_n: u32,
    merge_code: u16,
    merge_n: u32,
    picks: [Option<&'static str>; 6],
    focus: Option<&'static str>,
    /// Way-click highlight. The web clears it 700ms later so the panel moves on.
    hold: u16,
    hot: Option<Hot>,
    hot_n: u32,
    shown: Option<&'static str>,
    shown_n: u32,
    settled_born: [Option<Instant>; 6],
    bar_from: [f32; BARS],
    bar_to: [f32; BARS],
    bar_born: [Instant; BARS],
    bar_dur: [u16; BARS],
    bar_n: [u16; BARS],
}

impl ConflictRadarState {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        Self {
            auto: true, ms: 0, loop_n: 0, merge_code: 0, merge_n: 0,
            picks: [None; 6], focus: None, hold: 0, hot: None, hot_n: 0, shown: None, shown_n: 0,
            settled_born: [None; 6],
            bar_from: [4.; BARS], bar_to: [4.; BARS], bar_born: [now; BARS], bar_dur: [300; BARS], bar_n: [0; BARS],
        }
    }

    pub(super) fn tick(&mut self) {
        if self.hold > 0 {
            self.hold = self.hold.saturating_sub(STEP_MS as u16);
            if self.hold == 0 { self.focus = None; }
        }
        if self.auto {
            self.ms = self.ms.saturating_add(STEP_MS);
            if self.ms > LOOP_MS {
                self.ms = 0;
                self.picks = [None; 6];
                self.loop_n = self.loop_n.wrapping_add(1);
                self.snap_bars();
            }
        }
        self.sync_bars();
        self.refresh_chrome();
    }

    fn snap_bars(&mut self) {
        let now = Instant::now();
        self.bar_from = [4.; BARS];
        self.bar_to = [4.; BARS];
        self.bar_born = [now; BARS];
        self.bar_dur = [300; BARS];
        self.bar_n = [0; BARS];
        self.settled_born = [None; 6];
    }

    fn sync_bars(&mut self) {
        let files = snapshot(self);
        for (fi, file) in files.iter().enumerate() {
            for (ai, agent) in AGENTS.iter().enumerate() {
                let ix = fi * 3 + ai;
                let target = width_target(file, agent.id);
                if (self.bar_to[ix] - target).abs() <= 0.5 { continue; }
                let from = if self.bar_to[ix] <= 4.5 && target >= 16. { 0. } else { self.bar_to[ix] };
                self.bar_from[ix] = from;
                self.bar_dur[ix] = if from < 1. { 520 } else { 300 };
                self.bar_to[ix] = target;
                self.bar_born[ix] = Instant::now();
                self.bar_n[ix] = self.bar_n[ix].wrapping_add(1);
            }
        }
    }

    fn refresh_chrome(&mut self) {
        let files = snapshot(self);
        let token = panel_at(&files, self.focus).map(|i| files[i].path);
        if token != self.shown {
            self.shown = token;
            self.shown_n = self.shown_n.wrapping_add(1);
        }
        let open = files.iter().filter(|file| file.kind == Kind::Conflict).count();
        let running = running_n(self.ms);
        let touched = touched_n(self.ms);
        let ready = open == 0 && running == 0 && touched > 0;
        let code = if ready { 1000 } else if open > 0 { open as u16 } else { 0 };
        if code != self.merge_code {
            self.merge_code = code;
            self.merge_n = self.merge_n.wrapping_add(1);
        }
        for (i, file) in files.iter().enumerate() {
            if file.kind == Kind::Settled {
                if self.settled_born[i].is_none() { self.settled_born[i] = Some(Instant::now()); }
            } else {
                self.settled_born[i] = None;
            }
        }
    }

    fn set_hot(&mut self, hot: Hot, on: bool) {
        if on {
            if self.hot != Some(hot) {
                self.hot = Some(hot);
                self.hot_n = self.hot_n.wrapping_add(1);
            }
        } else if self.hot == Some(hot) {
            self.hot = None;
        }
    }

    fn focus_row(&mut self, path: &'static str) {
        self.auto = false;
        self.focus = Some(path);
        self.refresh_chrome();
    }

    fn choose(&mut self, path: &'static str, agent: &'static str) {
        self.auto = false;
        self.focus = Some(path);
        self.hold = 700;
        if let Some(i) = FILES.iter().position(|file| *file == path) { self.picks[i] = Some(agent); }
        self.sync_bars();
        self.refresh_chrome();
    }
}

fn hue(color: u32) -> Hsla { rgba(color).into() }
fn nums() -> FontFeatures { FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }
fn curve(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..6 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 { break; }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    (3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u).clamp(0., 1.)
}
fn ease(t: f32) -> f32 { curve(t, 0.22, 1., 0.36, 1.) }
fn css_ease(t: f32) -> f32 { curve(t, 0.25, 0.1, 0.25, 1.) }
fn io(t: f32) -> f32 { curve(t, 0.42, 0., 0.58, 1.) }
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}
fn card_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}
fn pop_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 4., 12., -2., 0x0000001f), shade(0., 1., 3., 0., 0x0000000f)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 8., 24., -6., 0x00000029)]
    }
}
fn skin(look: Look) -> Skin {
    let c = look == Look::Clean;
    let p = |a: u32, b: u32| hue(if c { a } else { b });
    Skin {
        clean: c, tray: p(0xffffffff, 0xf0f0f0ff), card: hue(0xffffffff), strong: p(0x000000ff, 0x171717ff),
        ink: p(0x000000e0, 0x171717ff), text: p(0x0000009c, 0x6b6b6bff), muted: p(0x00000073, 0x8a8a8aff),
        faint: p(0x00000045, 0xc2c2c2ff), line: p(0x0000000f, 0xecececff), fill: p(0x0000000f, 0x0000000d),
        wash: p(0x00000006, 0xfafafaff), select: p(0x0000000a, 0xf5f5f5ff), zebra: p(0x00000003, 0xfcfcfcff),
        pressed: p(0x0000000e, 0xf2f2f2ff), edit_bg: p(0x0060e21f, 0xe3f3ffff), edit_edge: p(0x0060e252, 0xa9d9ffff),
        edit_ink: p(0x0190fee6, 0x0190feff), hit_bg: p(0xf28a2e38, 0xfde8cfff), hit_edge: p(0xf28a2e99, 0xffb35cff),
        hit: hue(0xb25e00ff), hit_row: p(0xf28a2e0f, 0xfff8efff), ok_bg: p(0x5fc88a33, 0xddf2e6ff),
        ok_edge: p(0x5fc88a66, 0x9fd9b7ff), ok: hue(0x1e8a4fff), ok_tag: p(0x2ea865ff, 0x1e8a4fff),
        ok_tag_bg: p(0x5fc88a1a, 0xe6f6edff), chip: p(0x000000e0, 0x171717ff), chip_ink: p(0xfcfcfcff, 0xffffffff),
        radar: p(0x0060e2c3, 0x4fb0feff), font: if c { 13. } else { 14. }, radius: if c { 10. } else { 16. },
        bar_h: if c { 52. } else { 44. }, merge_h: if c { 24. } else { 26. }, merge_px: if c { 8. } else { 10. },
        merge_font: if c { 12. } else { 13. }, merge_r: if c { 6. } else { 9. }, pick_h: if c { 164. } else { 168. },
        way_r: if c { 8. } else { 12. }, rule: if c { 0.5 } else { 1. },
        weight: if c { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD },
    }
}
fn inner_w(sk: &Skin) -> f32 { if sk.clean { ROOT } else { ROOT - 8. } }

fn snapshot(state: &ConflictRadarState) -> Vec<Shown> {
    let mut files = Vec::with_capacity(FILES.len());
    for (index, path) in FILES.iter().copied().enumerate() {
        let mut edits = Vec::new();
        for edit in &EDITS {
            if edit.path == path && state.ms >= edit.from {
                edits.push(ShownEdit { agent: edit.agent, a: edit.a, b: edit.b, from: edit.from, summary: edit.summary, active: state.ms < edit.to });
            }
        }
        let overlap = overlap_of(&edits);
        let raw = state.picks[index].or(script_pick(path, state.ms));
        let pick = overlap.and_then(|item| raw.filter(|id| item.has(id)));
        let kind = match (overlap.is_some(), pick.is_some()) {
            (false, _) => Kind::Clean,
            (true, true) => Kind::Settled,
            (true, false) => Kind::Conflict,
        };
        files.push(Shown { path, edits, overlap, pick, kind });
    }
    files
}
fn overlap_of(edits: &[ShownEdit]) -> Option<Overlap> {
    let mut ids = [""; 3];
    let mut n = 0u8;
    let mut from = u16::MAX;
    let mut to = 0u16;
    let mut hit = false;
    for i in 0..edits.len() {
        for j in i + 1..edits.len() {
            let (a, b) = (edits[i], edits[j]);
            if a.agent == b.agent || a.a > b.b || b.a > a.b { continue; }
            hit = true;
            for id in [a.agent, b.agent] {
                if n < 3 && !ids[..n as usize].iter().any(|have| *have == id) { ids[n as usize] = id; n += 1; }
            }
            from = from.min(a.a.min(b.a));
            to = to.max(a.b.max(b.b));
        }
    }
    hit.then_some(Overlap { ids, n, from, to })
}
fn script_pick(path: &str, ms: u32) -> Option<&'static str> {
    let mut pick = None;
    for (at, file, agent) in RESOLVE { if file == path && ms >= at { pick = Some(agent); } }
    pick
}
fn panel_at(files: &[Shown], focus: Option<&str>) -> Option<usize> {
    if let Some(path) = focus {
        if let Some(i) = files.iter().position(|file| file.path == path && file.overlap.is_some()) { return Some(i); }
    }
    files.iter().position(|file| file.kind == Kind::Conflict).or_else(|| files.iter().rposition(|file| file.overlap.is_some()))
}
fn width_target(file: &Shown, agent: &str) -> f32 {
    if !file.edits.iter().any(|edit| edit.agent == agent) { return 4.; }
    let inside = file.overlap.is_some_and(|overlap| overlap.has(agent));
    if role_of(true, inside, file.pick, agent) == Role::Lost { 12. } else { 32. }
}
fn row_hot(hot: Option<Hot>, index: usize) -> bool {
    match hot { Some(Hot::Row(i) | Hot::Cell(i, _)) => i as usize == index, _ => false }
}
fn plural(n: usize, one: &str, many: &str) -> String { format!("{n} {}", if n == 1 { one } else { many }) }
fn lines_of(a: u16, b: u16) -> String { if a == b { format!("line {a}") } else { format!("lines {a}–{b}") } }
fn lines_cap(a: u16, b: u16) -> String {
    let text = lines_of(a, b);
    let mut chars = text.chars();
    match chars.next() { Some(c) => c.to_uppercase().to_string() + chars.as_str(), None => text }
}
fn split_path(path: &str) -> (&str, &str) { match path.rfind('/') { Some(i) => (&path[..=i], &path[i + 1..]), None => ("", path) } }
fn agent_by(id: &str) -> Option<&'static Agent> { AGENTS.iter().find(|agent| agent.id == id) }
fn agent_ix(id: &str) -> usize { AGENTS.iter().position(|agent| agent.id == id).unwrap_or(0) }
fn running_n(ms: u32) -> usize { AGENTS.iter().filter(|agent| ms < agent.done).count() }
fn touched_n(ms: u32) -> usize { AGENTS.iter().filter(|agent| EDITS.iter().any(|edit| edit.agent == agent.id && ms >= edit.from)).count() }
fn merge_label(open: usize, running: usize, touched: usize) -> String {
    if open > 0 { format!("{} to settle", plural(open, "conflict", "conflicts")) }
    else if running > 0 { format!("Waiting for {}", plural(running, "agent", "agents")) }
    else if touched > 0 { format!("Merge {}", plural(touched, "branch", "branches")) }
    else { "Nothing to merge".to_string() }
}
fn calm_label(running: usize, touched: usize) -> String {
    if running > 0 { format!("Watching {} for overlaps", plural(running, "agent", "agents")) }
    else if touched > 1 { "No overlaps – the branches merge cleanly".to_string() }
    else if touched == 1 { "No overlaps – the branch merges cleanly".to_string() }
    else { "No changes yet".to_string() }
}
fn role_of(edit: bool, inside: bool, pick: Option<&str>, agent: &str) -> Role {
    if !edit { return Role::None; }
    if inside {
        if let Some(pick) = pick { return if pick == agent { Role::Kept } else { Role::Lost }; }
        return Role::Conflict;
    }
    Role::Edit
}
fn tone(role: Role, sk: &Skin) -> (Hsla, Option<Hsla>) {
    match role {
        Role::Conflict => (sk.hit_bg, Some(sk.hit_edge)),
        Role::Kept => (sk.ok_bg, Some(sk.ok_edge)),
        Role::Lost | Role::None => (sk.fill, None),
        Role::Edit => (sk.edit_bg, Some(sk.edit_edge)),
    }
}
fn tip_tone(role: Role, sk: &Skin) -> (Hsla, Hsla) {
    match role {
        Role::Conflict => (sk.hit_bg, sk.hit),
        Role::Kept => (sk.ok_tag_bg, sk.ok_tag),
        Role::Lost => (sk.fill, sk.text),
        _ => (sk.edit_bg, sk.edit_ink),
    }
}
fn role_word(role: Role, writing: bool) -> &'static str {
    if writing { "Writing…" } else { match role { Role::Conflict => "Conflict", Role::Kept => "Kept", Role::Lost => "Left out", _ => "Changed" } }
}
fn lost_opacity(state: &ConflictRadarState, ix: usize) -> f32 {
    let age = state.bar_born[ix].elapsed().as_secs_f32() * 1000.;
    1. - 0.5 * css_ease((age / 300.).min(1.))
}
fn settle_age(state: &ConflictRadarState, index: usize) -> f32 {
    state.settled_born[index].map(|born| born.elapsed().as_secs_f32() * 1000.).unwrap_or(0.)
}
fn watch(id: String, hot: Hot, cx: &mut Context<Gallery>) -> Stateful<Div> {
    div().id(id).on_hover(cx.listener(move |g, on: &bool, _, cx| { g.conflict_radar.set_hot(hot, *on); cx.notify(); }))
}
fn focus_click(el: Stateful<Div>, path: &'static str, cx: &mut Context<Gallery>) -> Stateful<Div> {
    el.cursor_pointer().on_click(cx.listener(move |g, _, _, cx| { g.conflict_radar.focus_row(path); cx.notify(); }))
}
fn gloss(w: f32, color: Hsla) -> Div {
    let clear = color.opacity(0.);
    let half = w * 0.5;
    div().absolute().top_0().bottom_0().w(px(w)).flex()
        .child(div().w(px(half)).h_full().bg(linear_gradient(90., linear_color_stop(clear, 0.), linear_color_stop(color, 1.))))
        .child(div().w(px(half)).h_full().bg(linear_gradient(90., linear_color_stop(color, 0.), linear_color_stop(clear, 1.))))
}
fn arrive(el: Div, id: String, w: f32, edge: f32, bottom: bool) -> AnyElement {
    el.w(px(w)).with_animations(id, vec![Animation::new(Duration::from_millis(80)), Animation::new(Duration::from_millis(180))], move |el, step, t| {
        let k = if step == 0 { 1. } else { 1. - ease(t) };
        let o = if step == 0 { 0.001 } else { css_ease((t * (180. / 140.)).min(1.)).max(0.001) };
        let y = edge - 3. * k;
        if bottom { el.bottom(px(y)).opacity(o) } else { el.top(px(y)).opacity(o) }
    }).into_any_element()
}
fn fade_swap(el: Div, id: String, ms: u64) -> AnyElement {
    el.with_animation(id, Animation::new(Duration::from_millis(ms)).with_easing(ease), |el, t| {
        el.opacity(t.max(0.001)).mt(px(3. * (1. - t)))
    }).into_any_element()
}

pub(super) fn conflict_radar_view(state: &ConflictRadarState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look);
    let files = snapshot(state);
    let running = running_n(state.ms);
    let touched = touched_n(state.ms);
    let open = files.iter().filter(|file| file.kind == Kind::Conflict).count();
    let ready = open == 0 && running == 0 && touched > 0;
    let label = merge_label(open, running, touched);
    let panel = panel_at(&files, state.focus);
    let bar = header(&label, ready, state.merge_n, &sk, cx);
    let matrix = grid(&files, panel, state, &sk, cx);
    let pick = footer(panel, &files, running, touched, state, &sk, cx);
    let mut root = div().id("conflict-radar").w(px(ROOT)).font_family("Inter").text_size(px(sk.font)).line_height(px(20.)).text_color(sk.text);
    if sk.clean {
        root = root.child(div().w_full().rounded(px(sk.radius)).bg(sk.card).shadow(card_shadow(&sk)).overflow_hidden()
            .child(bar).child(matrix).child(pick));
    } else {
        root = root.p(px(4.)).rounded(px(20.)).bg(sk.tray).child(bar)
            .child(div().w_full().rounded(px(sk.radius)).bg(sk.card).shadow(card_shadow(&sk)).child(matrix))
            .child(div().mt(px(4.)).w_full().rounded(px(sk.radius)).bg(sk.card).shadow(card_shadow(&sk)).overflow_hidden().child(pick));
    }
    root.into_any_element()
}

fn header(label: &str, ready: bool, swap: u32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let title_lh = if sk.clean { sk.bar_h } else { sk.bar_h - 4. };
    let mut bar = div().flex().items_center().gap(px(10.)).h(px(sk.bar_h)).w_full();
    if sk.clean { bar = bar.pl(px(16.)).pr(px(12.)).border_b(px(sk.rule)).border_color(sk.line); }
    else { bar = bar.pl(px(14.)).pr(px(8.)).pb(px(4.)); }
    bar.child(radar(sk.radar)).child(div().flex_1().min_w(px(0.)).h(px(title_lh)).overflow_hidden().text_ellipsis().whitespace_nowrap()
        .font_weight(sk.weight).text_color(sk.strong).line_height(px(title_lh)).child("Parallel work"))
        .child(merge_btn(label, ready, swap, sk, cx)).into_any_element()
}
fn merge_btn(label: &str, ready: bool, swap: u32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let font = sk.merge_font;
    let h = sk.merge_h;
    let mut btn = div().id("crc-merge").h(px(h)).px(px(sk.merge_px)).flex().items_center().justify_center().flex_shrink_0()
        .whitespace_nowrap().line_height(px(h)).rounded(px(sk.merge_r)).text_size(px(font)).font_weight(sk.weight)
        .on_click(cx.listener(|g, _, _, cx| { g.conflict_radar.auto = false; cx.notify(); }));
    if ready { btn = btn.bg(sk.chip).text_color(sk.chip_ink).cursor_pointer().hover(|el| el.opacity(0.9)); }
    else { btn = btn.bg(sk.card).text_color(sk.muted).shadow(card_shadow(sk)).cursor_default(); }
    let text = label.to_string();
    btn.child(div().line_height(px(h)).child(text).with_animation(
        format!("crc-merge-{swap}"),
        Animation::new(Duration::from_millis(320)).with_easing(ease),
        move |el, t| el.opacity(t.max(0.001)).relative().top(px(3. * (1. - t))),
    )).into_any_element()
}
fn grid(files: &[Shown], panel: Option<usize>, state: &ConflictRadarState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut rows = vec![head_row(state, sk, cx)];
    for (index, file) in files.iter().enumerate() { rows.push(file_row(index, file, panel == Some(index), state, sk, cx)); }
    let mut g = div().relative().w_full().flex().flex_col().children(rows);
    if let Some(Hot::Head(index)) = state.hot { g = g.child(kpi(index as usize, files, state, sk)); }
    g.into_any_element()
}
fn head_row(state: &ConflictRadarState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut heads = Vec::new();
    for (ai, agent) in AGENTS.iter().enumerate() {
        heads.push(watch(format!("crc-head-{ai}"), Hot::Head(ai as u8), cx).w(px(COL)).h(px(HEAD)).flex().items_center().justify_center()
            .gap(px(6.)).px(px(12.)).border_l(px(sk.rule)).border_color(sk.line)
            .child(avatar(agent, state.ms < agent.done, state.loop_n, sk))
            .child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(HEAD)).text_color(sk.muted).child(agent.name))
            .into_any_element());
    }
    let mut row = div().flex().items_center().w_full().h(px(HEAD))
        .child(div().flex_1().min_w(px(0.)).h(px(HEAD)).pl(px(16.)).pr(px(12.)).flex().items_center().overflow_hidden().child(legend(sk)))
        .child(div().w(px(COLS)).h(px(HEAD)).flex().flex_shrink_0().children(heads));
    if !sk.clean { row = row.rounded_tl(px(sk.radius)).rounded_tr(px(sk.radius)); }
    row.into_any_element()
}
fn file_row(index: usize, file: &Shown, pressed: bool, state: &ConflictRadarState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let bg = if pressed && file.kind == Kind::Conflict { Some(sk.hit_row) }
        else if pressed { Some(sk.pressed) }
        else if row_hot(state.hot, index) && file.kind != Kind::Clean { Some(sk.select) }
        else if index % 2 == 1 { Some(sk.zebra) } else { None };
    let dot = match file.kind { Kind::Conflict => sk.hit, Kind::Settled => sk.ok, Kind::Clean => sk.fill };
    let mut label = watch(format!("crc-file-{index}"), Hot::Row(index as u8), cx).flex_1().min_w(px(0.)).h(px(ROW)).pl(px(16.)).pr(px(12.))
        .flex().items_center().gap(px(10.));
    if file.kind != Kind::Clean { label = focus_click(label, file.path, cx); }
    let mut row = div().flex().items_center().w_full().h(px(ROW)).border_t(px(sk.rule)).border_color(sk.line);
    if let Some(bg) = bg { row = row.bg(bg); }
    if !sk.clean && index + 1 == FILES.len() { row = row.rounded_bl(px(sk.radius)).rounded_br(px(sk.radius)); }
    row.child(label.child(div().size(px(6.)).rounded(px(3.)).bg(dot).flex_shrink_0()).child(path_text(file, sk)))
        .child(cells(index, file, state, sk, cx)).into_any_element()
}
fn path_text(file: &Shown, sk: &Skin) -> AnyElement {
    let (dir, name) = split_path(file.path);
    let ink = if file.kind == Kind::Clean { sk.text } else { sk.ink };
    let mut row = div().flex().flex_1().min_w(px(0.)).items_center().h(px(ROW)).overflow_hidden();
    if !dir.is_empty() {
        row = row.child(div().min_w(px(0.)).flex_shrink(1000.).overflow_hidden().text_ellipsis().whitespace_nowrap()
            .text_color(sk.faint).line_height(px(ROW)).child(dir.to_string()));
    }
    row.child(div().min_w(px(0.)).flex_shrink(1.).overflow_hidden().text_ellipsis().whitespace_nowrap()
        .text_color(ink).line_height(px(ROW)).child(name.to_string())).into_any_element()
}
fn cells(index: usize, file: &Shown, state: &ConflictRadarState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut cols = Vec::new();
    for (ai, agent) in AGENTS.iter().enumerate() { cols.push(cell(index, ai, file, agent, state, sk, cx)); }
    let mut wrap = div().relative().w(px(COLS)).h(px(ROW)).flex_shrink_0();
    if let Some(overlap) = file.overlap {
        if let Some((a, b)) = span_cols(overlap) {
            let age = state.ms.saturating_sub(overlap_start(file, overlap));
            wrap = wrap.child(link(index, a, b, file.kind == Kind::Settled, age, settle_age(state, index), state.loop_n, sk));
        }
    }
    wrap = wrap.child(div().flex().size_full().children(cols));
    if let Some(Hot::Cell(row, col)) = state.hot {
        if row as usize == index {
            if let Some(agent) = AGENTS.get(col as usize) {
                if let Some(edit) = file.edits.iter().copied().find(|item| item.agent == agent.id) {
                    wrap = wrap.child(tip(col as usize, agent, edit, file, state.hot_n, sk));
                }
            }
        }
    }
    wrap.into_any_element()
}
fn span_cols(overlap: Overlap) -> Option<(usize, usize)> {
    let mut min = usize::MAX;
    let mut max = 0usize;
    let mut n = 0usize;
    for id in overlap.list() {
        if let Some(i) = AGENTS.iter().position(|agent| agent.id == id) { min = min.min(i); max = max.max(i); n += 1; }
    }
    (n > 1).then_some((min, max))
}
fn overlap_start(file: &Shown, overlap: Overlap) -> u32 {
    file.edits.iter().filter(|edit| overlap.has(edit.agent)).map(|edit| edit.from).max().unwrap_or(0)
}
fn link(index: usize, a: usize, b: usize, settled: bool, age: u32, fade: f32, loop_n: u32, sk: &Skin) -> AnyElement {
    let left0 = (a as f32 + 0.5) / 3. * COLS;
    let full = ((b - a) as f32 / 3. * COLS).max(1.);
    let faded = settled && fade >= 300.;
    let grown = age >= 560;
    let mut line = div().absolute().top(px(ROW / 2. - 0.75)).h(px(1.5)).overflow_hidden().bg(sk.hit_edge);
    if faded {
        return line.left(px(left0)).w(px(full)).opacity(0.001).into_any_element();
    }
    line = line.child(gloss(32., sk.hit).with_animation(
        format!("crc-sweep-{loop_n}-{index}-{a}-{b}"),
        Animation::new(Duration::from_millis(3_200)).repeat(),
        |el, t| {
            let p = if t <= 0.5 { t * 2. } else { (1. - t) * 2. };
            el.left(px(-32. + io(p) * 240.))
        },
    ));
    let id = if settled { format!("crc-link-off-{loop_n}-{index}") } else { format!("crc-link-{loop_n}-{index}-{a}-{b}") };
    let ms = if settled { 300 } else { 560 };
    line.with_animation(id, Animation::new(Duration::from_millis(ms)), move |el, t| {
        if settled {
            let o = if fade >= 300. { 0.001 } else { (1. - css_ease(t)).max(0.001) };
            el.left(px(left0)).w(px(full)).opacity(o)
        } else if grown {
            el.left(px(left0)).w(px(full)).opacity(1.)
        } else {
            let w = (full * ease(t)).max(1.);
            el.left(px(left0 + (full - w) * 0.5)).w(px(w)).opacity(1.)
        }
    }).into_any_element()
}
fn cell(index: usize, ai: usize, file: &Shown, agent: &Agent, state: &ConflictRadarState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let edit = file.edits.iter().copied().find(|item| item.agent == agent.id);
    let inside = file.overlap.is_some_and(|overlap| overlap.has(agent.id));
    let role = role_of(edit.is_some(), inside, file.pick, agent.id);
    let writing = edit.is_some_and(|item| item.active) && file.pick.is_none();
    let mut box_ = watch(format!("crc-cell-{index}-{ai}"), Hot::Cell(index as u8, ai as u8), cx).relative().w(px(COL)).h(px(ROW))
        .flex().items_center().justify_center().border_l(px(sk.rule)).border_color(sk.line);
    if file.kind != Kind::Clean { box_ = focus_click(box_, file.path, cx); }
    box_.child(mark(index * 3 + ai, role, writing, state, sk)).into_any_element()
}
fn mark(ix: usize, role: Role, writing: bool, state: &ConflictRadarState, sk: &Skin) -> AnyElement {
    if role == Role::None {
        return div().relative().size(px(4.)).rounded(px(2.)).overflow_hidden().bg(sk.card)
            .child(div().absolute().inset_0().bg(sk.fill)).into_any_element();
    }
    let (fill, edge) = tone(role, sk);
    let mut tint = div().absolute().inset_0().bg(fill);
    if let Some(edge) = edge {
        tint = tint.shadow(vec![BoxShadow::new(px(0.), px(0.), edge).spread_radius(px(0.5)).inset()]);
    }
    let mut bar = div().relative().h(px(8.)).rounded(px(4.)).overflow_hidden().bg(sk.card).child(tint);
    if writing { bar = bar.child(sheen(ix, state.loop_n, sk)); }
    let born = state.bar_born[ix];
    let from = state.bar_from[ix];
    let to = state.bar_to[ix];
    let dur = state.bar_dur[ix] as f32;
    bar.with_animation(
        format!("crc-w-{}-{ix}-{}", state.loop_n, state.bar_n[ix]),
        Animation::new(Duration::from_millis(state.bar_dur[ix] as u64)).with_easing(ease),
        move |el, t| {
            let age = born.elapsed().as_secs_f32() * 1000.;
            let u = if age >= dur { 1. } else { t };
            el.w(px((from + (to - from) * u).max(1.)))
        },
    ).into_any_element()
}
fn sheen(ix: usize, loop_n: u32, sk: &Skin) -> AnyElement {
    gloss(14., sk.card.opacity(0.8)).with_animation(
        format!("crc-sheen-{loop_n}-{ix}"),
        Animation::new(Duration::from_millis(1_300)).repeat(),
        |el, t| el.left(px(-14. + 54. * t)),
    ).into_any_element()
}
fn legend(sk: &Skin) -> AnyElement {
    let mut row = div().flex().items_center().gap(px(12.)).h(px(HEAD)).overflow_hidden();
    for (role, label) in [(Role::Edit, "Changed"), (Role::Conflict, "Conflict"), (Role::Kept, "Kept")] {
        row = row.child(div().flex().items_center().gap(px(5.)).flex_shrink_0().child(swatch(role, sk))
            .child(div().text_size(px(11.)).line_height(px(HEAD)).text_color(sk.muted).child(label)));
    }
    row.into_any_element()
}
fn swatch(role: Role, sk: &Skin) -> AnyElement {
    let (fill, edge) = tone(role, sk);
    let mut tint = div().absolute().inset_0().bg(fill);
    if let Some(edge) = edge {
        tint = tint.shadow(vec![BoxShadow::new(px(0.), px(0.), edge).spread_radius(px(0.5)).inset()]);
    }
    div().relative().w(px(12.)).h(px(6.)).rounded(px(3.)).overflow_hidden().bg(sk.card).child(tint).into_any_element()
}
fn avatar(agent: &Agent, live: bool, loop_n: u32, sk: &Skin) -> AnyElement {
    let mark = div().size(px(18.)).rounded(px(5.)).overflow_hidden().flex().items_center().justify_center().flex_shrink_0()
        .bg(sk.card).shadow(card_shadow(sk)).child(logo(agent.logo, sk.strong, 11.));
    if !live { return mark.into_any_element(); }
    let id = agent.id;
    mark.with_animation(format!("crc-live-{id}-{loop_n}"), Animation::new(Duration::from_millis(2_800)).repeat(), |el, t| {
        let p = if t <= 0.5 { t * 2. } else { (1. - t) * 2. };
        el.opacity(0.5 + 0.5 * io(p))
    }).into_any_element()
}
fn pill(label: &str, bg: Hsla, fg: Hsla, tuck: bool, sk: &Skin) -> AnyElement {
    let mut el = div().h(px(18.)).px(px(6.)).flex().items_center().flex_shrink_0().rounded(px(5.)).bg(bg).text_color(fg)
        .text_size(px(11.)).font_weight(sk.weight).line_height(px(18.)).whitespace_nowrap();
    if tuck { el = el.mr(px(-3.)); }
    el.child(label.to_string()).into_any_element()
}
fn tip_w(name: &str, badge: &str, meta: &str) -> f32 {
    let top = (name.chars().count() + badge.chars().count()) as f32 * 7.2 + 37.;
    let body = meta.chars().count() as f32 * 6.4 + 20.;
    top.max(body).min(240.)
}
fn tip(ai: usize, agent: &Agent, edit: ShownEdit, file: &Shown, hot_n: u32, sk: &Skin) -> AnyElement {
    let inside = file.overlap.is_some_and(|overlap| overlap.has(agent.id));
    let role = role_of(true, inside, file.pick, agent.id);
    let writing = edit.active && file.pick.is_none();
    let (bg, fg) = tip_tone(role, sk);
    let badge = role_word(role, writing);
    let mut meta = lines_cap(edit.a, edit.b);
    if file.pick.is_none() && inside {
        let mut names = Vec::new();
        if let Some(overlap) = file.overlap {
            for id in overlap.list() {
                if id != agent.id { if let Some(other) = agent_by(id) { names.push(other.name); } }
            }
        }
        if !names.is_empty() { meta = format!("{meta} · overlaps {}", names.join(", ")); }
    }
    let w = tip_w(agent.name, badge, &meta);
    let last = ai + 1 == AGENTS.len();
    let left = if last { COLS - 8. - w } else { ai as f32 * COL + (COL - w) * 0.5 };
    let body = div().absolute().bottom(px(ROW / 2. + 10.)).left(px(left)).px(px(10.)).pt(px(7.)).pb(px(8.)).rounded(px(8.))
        .bg(sk.card).shadow(pop_shadow(sk)).flex().flex_col().gap(px(3.))
        .child(div().flex().items_center().gap(px(8.)).child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap()
            .font_weight(sk.weight).text_color(sk.ink).text_size(px(12.)).line_height(px(16.)).child(agent.name))
            .child(pill(badge, bg, fg, true, sk)))
        .child(div().text_size(px(11.)).line_height(px(16.)).text_color(sk.muted).whitespace_normal().child(meta));
    arrive(body, format!("crc-tip-{hot_n}"), w, ROW / 2. + 10., true)
}
fn footer(panel: Option<usize>, files: &[Shown], running: usize, touched: usize, state: &ConflictRadarState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut box_ = div().h(px(sk.pick_h)).w_full().flex().flex_col().overflow_hidden();
    if sk.clean { box_ = box_.border_t(px(sk.rule)).border_color(sk.line); }
    if let Some(index) = panel {
        if let Some(file) = files.get(index) {
            if file.overlap.is_some() {
                return box_.child(pick_head(file, state.shown_n, sk)).child(ways(index, file, state, sk, cx)).into_any_element();
            }
        }
    }
    let calm = calm_label(running, touched);
    box_.child(fade_swap(
        div().flex_1().flex().items_center().justify_center().text_size(px(12.)).line_height(px(20.)).text_color(sk.muted).child(calm),
        format!("crc-calm-{}", state.shown_n),
        320,
    )).into_any_element()
}
fn pick_head(file: &Shown, swap: u32, sk: &Skin) -> AnyElement {
    let title = if file.kind == Kind::Settled { "Settled" } else { "Pick a way" };
    let where_ = file.overlap.map(|overlap| format!("{} · {}", split_path(file.path).1, lines_of(overlap.from, overlap.to))).unwrap_or_default();
    fade_swap(div().flex().items_baseline().gap(px(8.)).px(px(16.)).pt(px(14.)).pb(px(8.)).min_w(px(0.))
        .child(div().flex_shrink_0().font_weight(sk.weight).text_color(sk.ink).line_height(px(20.)).child(title))
        .child(div().flex_1().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child(where_)),
        format!("crc-phead-{swap}"), 320)
}
fn ways(index: usize, file: &Shown, state: &ConflictRadarState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let Some(overlap) = file.overlap else { return div().into_any_element(); };
    let mut cards = Vec::new();
    for id in overlap.list() { if let Some(agent) = agent_by(id) { cards.push(way(index, file, agent, state, sk, cx)); } }
    fade_swap(div().flex().flex_1().gap(px(8.)).px(px(12.)).pt(px(2.)).pb(px(12.)).min_h(px(0.)).children(cards),
        format!("crc-ways-{}", state.shown_n), 360)
}
fn way(index: usize, file: &Shown, agent: &Agent, state: &ConflictRadarState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let picked = file.pick == Some(agent.id);
    let lost = file.pick.is_some() && !picked;
    let edit = file.edits.iter().copied().find(|item| item.agent == agent.id);
    let summary = match (edit.and_then(|item| item.summary), edit) {
        (Some(text), _) => text.to_string(),
        (None, Some(item)) => format!("Changes {}", lines_of(item.a, item.b)),
        (None, None) => "Changes this file".to_string(),
    };
    let select = sk.select;
    let path = file.path;
    let id = agent.id;
    let ix = index * 3 + agent_ix(id);
    let mut card = div().id(format!("crc-way-{index}-{id}")).flex_1().min_w(px(0.)).h(px(104.)).p(px(12.)).flex().flex_col().gap(px(8.))
        .rounded(px(sk.way_r)).bg(if picked { sk.card } else { sk.wash }).shadow(card_shadow(sk)).overflow_hidden();
    if lost {
        card = card.opacity(lost_opacity(state, ix)).cursor_pointer().hover(move |el| el.opacity(0.8).bg(select));
    } else if picked {
        card = card.cursor_default();
    } else {
        card = card.cursor_pointer().hover(move |el| el.bg(select));
    }
    let mut top = div().flex().items_center().gap(px(8.)).min_w(px(0.)).child(avatar(agent, false, state.loop_n, sk))
        .child(div().flex_1().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().font_weight(sk.weight).text_color(sk.ink).line_height(px(20.)).child(agent.name));
    if picked { top = top.child(kept(path, id, state, sk)); }
    card.on_click(cx.listener(move |g, _, _, cx| { g.conflict_radar.choose(path, id); cx.notify(); }))
        .child(top).child(div().text_size(px(12.)).line_height(px(18.)).text_color(sk.text).whitespace_normal().line_clamp(3).child(summary))
        .into_any_element()
}
fn kept(path: &str, agent: &str, state: &ConflictRadarState, sk: &Skin) -> AnyElement {
    let h = 18.;
    div().h(px(h)).pl(px(4.)).pr(px(6.)).mr(px(-3.)).flex().items_center().gap(px(3.)).flex_shrink_0().rounded(px(5.)).bg(sk.ok_tag_bg)
        .text_color(sk.ok_tag).text_size(px(11.)).font_weight(sk.weight).line_height(px(h)).whitespace_nowrap()
        .child(check(sk.ok_tag)).child("Kept")
        .with_animation(format!("crc-kept-{}-{}-{path}-{agent}", state.loop_n, state.shown_n), Animation::new(Duration::from_millis(380)).with_easing(ease), move |el, t| {
            el.opacity(t.max(0.001)).relative().top(px(6. * (1. - t)))
        }).into_any_element()
}
fn kpi(index: usize, files: &[Shown], state: &ConflictRadarState, sk: &Skin) -> AnyElement {
    let Some(agent) = AGENTS.get(index) else { return div().into_any_element(); };
    let mine: Vec<&Shown> = files.iter().filter(|file| file.edits.iter().any(|edit| edit.agent == agent.id)).collect();
    let files_n = mine.len();
    let conflicts = mine.iter().filter(|file| file.kind == Kind::Conflict && file.overlap.is_some_and(|o| o.has(agent.id))).count();
    let kept_n = mine.iter().filter(|file| file.pick == Some(agent.id)).count();
    let inner = inner_w(sk);
    let cols_left = inner - COLS;
    let last = index + 1 == AGENTS.len();
    let left = if last { inner - 6. - KPI_W } else { cols_left + index as f32 * COL + (COL - KPI_W) * 0.5 };
    let (bg, fg, word) = if state.ms < agent.done { (sk.edit_bg, sk.edit_ink, "Working") } else { (sk.fill, sk.text, "Done") };
    let body = div().absolute().top(px(HEAD - 2.)).left(px(left)).pt(px(10.)).px(px(12.)).pb(px(12.)).rounded(px(10.)).bg(sk.card)
        .shadow(pop_shadow(sk)).flex().flex_col().gap(px(2.))
        .child(div().flex().items_start().gap(px(8.)).child(avatar(agent, false, state.loop_n, sk))
            .child(div().flex_1().min_w(px(0.)).font_weight(sk.weight).text_color(sk.ink).text_size(px(13.)).line_height(px(20.)).whitespace_normal().child(agent.name))
            .child(pill(word, bg, fg, false, sk)))
        .child(div().pl(px(26.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(11.)).line_height(px(16.)).text_color(sk.muted).child(agent.model))
        .child(div().flex().gap(px(6.)).mt(px(8.))
            .child(stat(files_n, if files_n == 1 { "File" } else { "Files" }, sk.ink, sk))
            .child(stat(conflicts, if conflicts == 1 { "Conflict" } else { "Conflicts" }, if conflicts == 0 { sk.ink } else { sk.hit }, sk))
            .child(stat(kept_n, "Kept", if kept_n == 0 { sk.ink } else { sk.ok_tag }, sk)));
    arrive(body, format!("crc-kpi-{}", state.hot_n), KPI_W, HEAD - 2., false)
}
fn stat(n: usize, word: &str, color: Hsla, sk: &Skin) -> AnyElement {
    div().flex_1().min_w(px(0.)).h(px(24.)).px(px(6.)).flex().items_baseline().justify_center().gap(px(4.)).rounded(px(6.)).bg(sk.wash)
        .shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(sk.rule)).inset()]).whitespace_nowrap()
        .child(div().text_size(px(12.)).font_weight(sk.weight).line_height(px(24.)).text_color(color).font_features(nums()).child(n.to_string()))
        .child(div().text_size(px(11.)).line_height(px(24.)).text_color(sk.muted).child(word.to_string())).into_any_element()
}
}
