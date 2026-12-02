//! Agent Loop — the shop coupon run, matching the affectUI preview clock.
//!
//! Twelve beats, a 4.2s hold, a 420ms fade, then the run starts again.
//! Gallery ticks every 50ms. A click pauses the script; hover does not.
use super::agent_loop_draw::{
    arc_length, bar_shine, board_lines, hue, icon_arrow, icon_close, icon_status, log_view, logo,
    pixels, pulse, sheen, shot, ArcPaint, LinkPaint, Logo, Scene, Spark, Stamp,
};
use super::gallery::Gallery;
use crate::look::Look;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;

struct Step {
    id: &'static str,
    label: &'static str,
    agent: &'static str,
    name: &'static str,
    model: &'static str,
    logo: Logo,
    tools: &'static [Tool],
    color: u32,
    rate: f32,
}
struct Tool {
    name: &'static str,
    logo: Logo,
}
struct Beat {
    step: usize,
    ms: f32,
    doing: &'static str,
    did: &'static str,
    back: Option<&'static str>,
}
struct LoopDef {
    from: usize,
    to: usize,
    label: &'static str,
    reasons: &'static [&'static str],
}
const STEPS: [Step; 5] = [
    Step {
        id: "plan",
        label: "Plan",
        agent: "planner",
        name: "Planner",
        model: "Opus 5.5",
        logo: Logo::Claude,
        tools: &[
            Tool {
                name: "Linear – the issue",
                logo: Logo::Linear,
            },
            Tool {
                name: "Notion – the spec",
                logo: Logo::Notion,
            },
        ],
        color: 0xa651f0ff,
        rate: 7000.0,
    },
    Step {
        id: "build",
        label: "Build",
        agent: "builder",
        name: "Builder",
        model: "GPT-5.1 Codex",
        logo: Logo::OpenAi,
        tools: &[
            Tool {
                name: "GitHub – the repo",
                logo: Logo::GitHub,
            },
            Tool {
                name: "Vercel – preview deploys",
                logo: Logo::Vercel,
            },
        ],
        color: 0x3fb873ff,
        rate: 16_000.0,
    },
    Step {
        id: "qa",
        label: "QA",
        agent: "qa-bot",
        name: "QA",
        model: "Gemini 3 Pro",
        logo: Logo::Gemini,
        tools: &[
            Tool {
                name: "Chrome – browser checks",
                logo: Logo::Chrome,
            },
            Tool {
                name: "Vercel – the preview",
                logo: Logo::Vercel,
            },
        ],
        color: 0xf28a2eff,
        rate: 9000.0,
    },
    Step {
        id: "review",
        label: "Review",
        agent: "reviewer",
        name: "Reviewer",
        model: "Sonnet 5.5",
        logo: Logo::Claude,
        tools: &[Tool {
            name: "GitHub – the pull request",
            logo: Logo::GitHub,
        }],
        color: 0x0190feff,
        rate: 6000.0,
    },
    Step {
        id: "security",
        label: "Security",
        agent: "sec",
        name: "Security",
        model: "Haiku 5.5",
        logo: Logo::Claude,
        tools: &[
            Tool {
                name: "Sentry – recent errors",
                logo: Logo::Sentry,
            },
            Tool {
                name: "GitHub – Dependabot",
                logo: Logo::GitHub,
            },
        ],
        color: 0xee3e9eff,
        rate: 5000.0,
    },
];
const BEATS: [Beat; 12] = [
    Beat {
        step: 0,
        ms: 2200.0,
        doing: "Reading the issue and the checkout code",
        did: "Split the coupon feature into 4 changes",
        back: None,
    },
    Beat {
        step: 1,
        ms: 2600.0,
        doing: "Writing the coupon field and its API route",
        did: "Changed 6 files, +214 −38",
        back: None,
    },
    Beat {
        step: 2,
        ms: 2200.0,
        doing: "Running 6 browser checks",
        did: "2 of 6 checks failed",
        back: Some("qa"),
    },
    Beat {
        step: 1,
        ms: 2000.0,
        doing: "Moving Pay out of the sticky footer",
        did: "Pay no longer overlaps on mobile",
        back: None,
    },
    Beat {
        step: 2,
        ms: 1900.0,
        doing: "Running 6 browser checks",
        did: "1 of 6 checks failed",
        back: Some("qa"),
    },
    Beat {
        step: 1,
        ms: 1800.0,
        doing: "Rounding the discount before tax",
        did: "Totals match to the cent",
        back: None,
    },
    Beat {
        step: 2,
        ms: 1800.0,
        doing: "Running 6 browser checks",
        did: "6 of 6 checks passed",
        back: None,
    },
    Beat {
        step: 3,
        ms: 2200.0,
        doing: "Reading the diff",
        did: "Asked for an error state",
        back: Some("review"),
    },
    Beat {
        step: 1,
        ms: 1700.0,
        doing: "Adding an error state for bad codes",
        did: "Added the error state and a test",
        back: None,
    },
    Beat {
        step: 2,
        ms: 1600.0,
        doing: "Running 6 browser checks",
        did: "6 of 6 checks passed",
        back: None,
    },
    Beat {
        step: 3,
        ms: 1800.0,
        doing: "Reading the diff",
        did: "Approved – 2 small nits",
        back: None,
    },
    Beat {
        step: 4,
        ms: 2200.0,
        doing: "Scanning the new route and the deps",
        did: "No issues found – PR #482 is ready",
        back: None,
    },
];
const LOOPS: [LoopDef; 3] = [
    LoopDef {
        from: 2,
        to: 1,
        label: "checks failed",
        reasons: &[
            "Pay button overlaps the sticky footer at 375px",
            "Coupon total is off by one cent",
        ],
    },
    LoopDef {
        from: 3,
        to: 1,
        label: "changes requested",
        reasons: &["No error state when the coupon code is invalid"],
    },
    LoopDef {
        from: 4,
        to: 1,
        label: "vulnerability",
        reasons: &[],
    },
];
const BUILD_LOG: [&str; 5] = [
    "$ npm run build",
    "vite v7.2 building for production…",
    "✓ 412 modules transformed",
    "dist/checkout.js  84.1 kB",
    "✓ built in 3.8s",
];
const SEC_LOG: [&str; 4] = [
    "$ npm audit --omit=dev",
    "found 0 vulnerabilities",
    "$ semgrep --config auto src/api",
    "✓ 0 findings in 18 files",
];
const HOLD: f32 = 4200.0;
const FADE_MS: f32 = 420.0;
const BEAT_MS: f32 = 24000.0;
const CYCLE: f32 = BEAT_MS + HOLD + FADE_MS;
const OUTER: f32 = 1040.0;
const PAD_X: f32 = 24.0;
const PAD_T: f32 = 22.0;
const INNER: f32 = OUTER - PAD_X * 2.0;
const CARD_H: f32 = 92.0;
const HEAD_H: f32 = 20.0;
const ROOT_GAP: f32 = 24.0;
const BOARD_H: f32 = CARD_H + 30.0 + 26.0 * 2.0 + 14.0;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Queued,
    Running,
    Done,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    Step(usize),
    Loop(usize),
    Art(usize),
}
#[derive(Clone, Copy)]
struct Now {
    status: Status,
    summary: Option<&'static str>,
    ms: Option<f32>,
    tokens: Option<u32>,
    progress: Option<f32>,
}
struct Snap {
    now: [Now; 5],
    counts: [u8; 3],
    qa: u8,
    build: bool,
    sec: bool,
}
#[derive(Clone, Copy)]
struct Focus {
    step: Option<usize>,
    loop_i: Option<usize>,
}

pub(super) struct AgentLoopState {
    pub(super) auto: bool,
    clock: f32,
    cycle: u32,
    intro: f32,
    open: Option<Open>,
    hover_step: Option<u8>,
    hover_loop: Option<u8>,
    hover_art: Option<u8>,
}
impl AgentLoopState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.0,
            cycle: 0,
            intro: 0.0,
            open: None,
            hover_step: None,
            hover_loop: None,
            hover_art: None,
        }
    }
    pub(super) fn tick(&mut self) {
        self.intro = (self.intro + 50.0).min(2000.0);
        if !self.auto {
            return;
        }
        self.clock += 50.0;
        if self.clock >= CYCLE {
            self.clock = 0.0;
            self.cycle = self.cycle.saturating_add(1);
            self.open = None;
        }
    }
}
fn snapshot(clock: f32) -> Snap {
    let mut rest = clock;
    let mut beat = BEATS.len();
    let mut progress = 1.0;
    for (i, step) in BEATS.iter().enumerate() {
        if rest < step.ms {
            beat = i;
            progress = rest / step.ms;
            break;
        }
        rest -= step.ms;
    }
    let finished = beat == BEATS.len();
    let done_n = if finished { BEATS.len() } else { beat };
    let restart = (0..done_n)
        .rev()
        .find(|&i| BEATS[i].back.is_some())
        .map(|i| i + 1)
        .unwrap_or(0);
    let restart_step = BEATS.get(restart).map(|step| step.step).unwrap_or(0);
    let empty = Now {
        status: Status::Queued,
        summary: None,
        ms: None,
        tokens: None,
        progress: None,
    };
    let mut now = [empty; 5];
    for step in 0..5 {
        let mut raw = 0.0;
        let mut did = None;
        let mut touched = false;
        let window = if step < restart_step { 0 } else { restart };
        for i in 0..done_n {
            if BEATS[i].step != step {
                continue;
            }
            raw += BEATS[i].ms;
            did = Some(BEATS[i].did);
            if i >= window {
                touched = true;
            }
        }
        let running = !finished && BEATS[beat].step == step;
        if running {
            raw += progress * BEATS[beat].ms;
        }
        let status = if finished || (!running && touched) {
            Status::Done
        } else if running {
            Status::Running
        } else {
            Status::Queued
        };
        now[step] = Now {
            status,
            summary: if running {
                Some(BEATS[beat].doing)
            } else {
                did
            },
            ms: (raw > 0.0).then_some(raw * 30.0),
            tokens: (raw > 0.0).then_some((raw / 1000.0 * STEPS[step].rate).round() as u32),
            progress: running.then_some(progress),
        };
    }
    let mut counts = [0u8; 3];
    let mut qa = 0u8;
    let mut build = false;
    let mut sec = false;
    for i in 0..done_n {
        match BEATS[i].back {
            Some("qa") => counts[0] += 1,
            Some("review") => counts[1] += 1,
            _ => {}
        }
        match BEATS[i].step {
            1 => build = true,
            2 => qa += 1,
            4 => sec = true,
            _ => {}
        }
    }
    Snap {
        now,
        counts,
        qa,
        build,
        sec,
    }
}
fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let mut u = t;
    for _ in 0..6 {
        let a = 1.0 - u;
        let x = 3.0 * a * a * u * x1 + 3.0 * a * u * u * x2 + u * u * u;
        let dx = 3.0 * a * a * x1 + 6.0 * a * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0.0, 1.0);
    }
    let a = 1.0 - u;
    3.0 * a * a * u * y1 + 3.0 * a * u * u * y2 + u * u * u
}
fn ease_clean(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.0)
}
fn ease_default(t: f32) -> f32 {
    bez(t, 0.22, 1.0, 0.36, 1.0)
}
fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.0)
}
fn grouped(n: u32) -> String {
    let raw = n.to_string();
    let mut out = String::new();
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
fn compact(n: u32) -> String {
    if n < 1000 {
        grouped(n)
    } else if n < 10_000 {
        let whole = n / 1000;
        let frac = ((n % 1000) as f32 / 100.0).round() as u32;
        if frac == 0 {
            format!("{whole}K")
        } else if frac >= 10 {
            format!("{}K", whole + 1)
        } else {
            format!("{whole}.{frac}K")
        }
    } else {
        format!("{}K", (n as f32 / 1000.0).round() as u32)
    }
}
fn fmt_time(ms: f32) -> String {
    let t = (ms / 1000.0).round().max(0.0) as u32;
    if t < 60 {
        format!("{t}s")
    } else if t < 3600 {
        format!("{}m {:02}s", t / 60, t % 60)
    } else {
        format!("{}h {:02}m", t / 3600, (t / 60) % 60)
    }
}
fn text_w(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|ch| {
            size * match ch {
                ' ' | '·' => 0.33,
                'i' | 'l' | 'j' | 'I' | '.' => 0.28,
                'm' | 'w' => 0.92,
                'M' | 'W' => 0.98,
                '×' | '–' | '-' => 0.55,
                ch if ch.is_ascii_uppercase() => 0.68,
                ch if ch.is_ascii_digit() => 0.58,
                _ => 0.56,
            }
        })
        .sum()
}
fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.0), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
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
    tag: Hsla,
    well: Hsla,
    run_fg: Hsla,
    run_bg: Hsla,
    ok_fg: Hsla,
    ok_bg: Hsla,
    bad_fg: Hsla,
    bad_bg: Hsla,
    edge: Hsla,
    never: Hsla,
    edge_strong: Hsla,
    spark: Hsla,
    radius: f32,
    step_radius: f32,
    thumb_radius: f32,
    art_radius: f32,
    tile_radius: f32,
    font: f32,
    weight: FontWeight,
    rest: Vec<BoxShadow>,
    on: Vec<BoxShadow>,
    running: Vec<BoxShadow>,
    queued: Vec<BoxShadow>,
    pop: Vec<BoxShadow>,
    tile: Vec<BoxShadow>,
}
fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let line = if clean { 0x0000000f } else { 0xecececff };
    let rest = if clean {
        vec![
            shade(0.0, 0.0, 0.5, line),
            shade(1.0, 1.0, -1.0, 0x0000001a),
            shade(1.0, 2.0, 0.0, 0x0000000d),
        ]
    } else {
        vec![shade(0.0, 0.0, 1.0, line), shade(1.0, 2.0, 0.0, 0x0000000a)]
    };
    let on = if clean {
        vec![
            shade(0.0, 0.0, 0.5, 0x00000024),
            shade(1.0, 1.0, -1.0, 0x0000001f),
            shade(2.0, 4.0, 0.0, 0x0000000f),
        ]
    } else {
        vec![
            shade(0.0, 0.0, 1.0, 0xd6d6d6ff),
            shade(2.0, 6.0, 0.0, 0x0000000f),
        ]
    };
    let mut running = on.clone();
    running.push(shade(4.0, 10.0, -4.0, 0x0000001a));
    Skin {
        clean,
        card: hue(0xffffffff),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        faint: hue(0x00000045),
        line: hue(line),
        tag: hue(if clean { 0x0000000a } else { 0xf3f3f3ff }),
        well: hue(0xf8f8f8ff),
        run_fg: hue(0x006dcbf2),
        run_bg: hue(0x0060e214),
        ok_fg: hue(0x007d2ee0),
        ok_bg: hue(0x00a43319),
        bad_fg: hue(0xd72400da),
        bad_bg: hue(0xf52b0018),
        edge: hue(if clean { 0xb2b2b2ff } else { 0xb9b9b9ff }),
        never: hue(if clean { 0xd6d6d6ff } else { 0xdadadaff }),
        edge_strong: hue(if clean { 0x808080ff } else { 0x8b8b8bff }),
        spark: hue(0x0090feff),
        radius: if clean { 14.0 } else { 16.0 },
        step_radius: if clean { 10.0 } else { 14.0 },
        thumb_radius: if clean { 8.0 } else { 9.0 },
        art_radius: if clean { 10.0 } else { 12.0 },
        tile_radius: if clean { 4.0 } else { 5.0 },
        font: if clean { 13.0 } else { 14.0 },
        weight: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        queued: vec![shade(0.0, 0.0, 0.5, line)],
        pop: if clean {
            vec![
                shade(0.0, 0.0, 0.5, 0x00000014),
                shade(12.0, 28.0, -10.0, 0x0000002e),
                shade(1.0, 2.0, 0.0, 0x0000000d),
            ]
        } else {
            vec![
                shade(0.0, 0.0, 1.0, line),
                shade(16.0, 32.0, -12.0, 0x00000033),
            ]
        },
        tile: vec![
            shade(0.0, 0.0, 0.5, 0x0000001a),
            shade(1.0, 2.0, 0.0, 0x00000014),
        ],
        rest,
        on,
        running,
    }
}
fn metrics() -> (f32, f32) {
    let gap = 18.0_f32.min(((INNER - 5.0 * 124.0) / 4.0).max(14.0));
    let card = 260.0_f32.min(((INNER - 4.0 * gap) / 5.0).max(124.0));
    (gap, card)
}
fn arc_xy(i: usize, card: f32, gap: f32) -> (f32, f32, f32) {
    let from = LOOPS[i].from as f32;
    let to = LOOPS[i].to as f32;
    let same_to = LOOPS
        .iter()
        .take(i)
        .filter(|item| item.to == LOOPS[i].to)
        .count() as f32;
    let x0 = from * (card + gap) + card / 2.0 + 14.0;
    let x1 = to * (card + gap) + card / 2.0 - 14.0 - same_to * 10.0;
    (x0, x1, 122.0 + i as f32 * 26.0)
}
fn draw_p(clock: f32, kind: &str, index: usize, ease: fn(f32) -> f32) -> f32 {
    let mut t = 0.0;
    for beat in &BEATS {
        t += beat.ms;
        if beat.back == Some(kind) {
            let delay = 160.0 + (4.0 + index as f32) * 50.0;
            return ease(((clock - t - delay) / 560.0).clamp(0.0, 1.0));
        }
    }
    0.0
}
fn head_alpha(intro: f32, index: f32) -> f32 {
    ease_css(((intro - (560.0 + index * 50.0)) / 240.0).clamp(0.0, 1.0))
}
fn sparks(clock: f32, counts: [u8; 3], lens: [f32; 3]) -> [Option<Spark>; 5] {
    let mut out = [None; 5];
    let mut ons = [0u8; 3];
    let mut n = 0usize;
    for i in 0..3 {
        if counts[i] > 0 {
            ons[n] = i as u8;
            n += 1;
        }
    }
    if n > 0 {
        for slot in 0..4 {
            let arc = ons[slot % n] as usize;
            let dur = (lens[arc] * 4.0).clamp(700.0, 1500.0);
            let start = 400.0 + slot as f32 * 380.0;
            if clock < start {
                continue;
            }
            let phase = (clock - start) % (dur + 500.0 + slot as f32 * 220.0);
            if phase >= dur {
                continue;
            }
            let d = phase / dur;
            out[slot] = Some(Spark {
                arc: arc as u8,
                d,
                op: (d / 0.08).min((1.0 - d) / 0.1).min(1.0),
            });
        }
    }
    let mut t = 0.0;
    for beat in &BEATS {
        t += beat.ms;
        let arc = match beat.back {
            Some("qa") => Some(0usize),
            Some("review") => Some(1),
            _ => None,
        };
        if let Some(arc) = arc {
            let dur = (lens[arc] * 4.0).clamp(700.0, 1500.0);
            if clock >= t && clock - t < dur {
                let d = (clock - t) / dur;
                out[4] = Some(Spark {
                    arc: arc as u8,
                    d,
                    op: (d / 0.08).min((1.0 - d) / 0.1).min(1.0),
                });
            }
        }
    }
    out
}
fn focus_of(state: &AgentLoopState) -> Focus {
    let step = match state.open {
        Some(Open::Step(i)) => Some(i),
        _ => state.hover_step.map(|i| i as usize),
    };
    let loop_i = match state.open {
        Some(Open::Loop(i)) => Some(i),
        _ => state.hover_loop.map(|i| i as usize),
    };
    Focus { step, loop_i }
}
fn arc_lit(i: usize, focus: Focus) -> bool {
    if let Some(step) = focus.step {
        LOOPS[i].from == step || LOOPS[i].to == step
    } else {
        focus.loop_i == Some(i)
    }
}
fn ran(step: usize, status: Status, counts: [u8; 3]) -> u32 {
    let mut n = 0u32;
    for (i, item) in LOOPS.iter().enumerate() {
        if item.to <= step && step <= item.from {
            n += counts[i] as u32;
        }
    }
    if status == Status::Queued {
        n
    } else {
        n + 1
    }
}
fn take(open: Option<Open>, next: Open) -> Option<Open> {
    if open == Some(next) {
        None
    } else {
        Some(next)
    }
}

pub(super) fn agent_loop_view(
    state: &AgentLoopState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let ease: fn(f32) -> f32 = if skin.clean { ease_clean } else { ease_default };
    let snap = snapshot(state.clock);
    let (gap, card) = metrics();
    let width = 5.0 * card + 4.0 * gap;
    let focus = focus_of(state);
    let focusing = focus.step.is_some() || focus.loop_i.is_some();
    let mut lens = [0.0; 3];
    let mut arcs = [ArcPaint {
        x0: 0.0,
        x1: 0.0,
        y: 0.0,
        on: false,
        reveal: 0.0,
        head: 0.0,
        focus: false,
        lit: false,
    }; 3];
    let kinds = ["qa", "review", "security"];
    for i in 0..3 {
        let (x0, x1, y) = arc_xy(i, card, gap);
        lens[i] = arc_length(x0, x1, y);
        arcs[i] = ArcPaint {
            x0,
            x1,
            y,
            on: snap.counts[i] > 0,
            reveal: draw_p(state.clock, kinds[i], i, ease),
            head: head_alpha(state.intro, 4.0 + i as f32),
            focus: focusing,
            lit: arc_lit(i, focus),
        };
    }
    let mut links = [LinkPaint {
        x: 0.0,
        hot: false,
        head: 0.0,
    }; 4];
    for i in 0..4 {
        links[i] = LinkPaint {
            x: i as f32 * (card + gap) + card + gap / 2.0,
            hot: snap.now[i + 1].status != Status::Queued,
            head: head_alpha(state.intro, i as f32),
        };
    }
    let scene = Scene {
        arcs,
        links,
        sparks: sparks(state.clock, snap.counts, lens),
        edge: skin.edge,
        never: skin.never,
        strong: skin.edge_strong,
        spark: skin.spark,
    };
    let fading_out = state.clock >= BEAT_MS + HOLD;
    let fading_in = state.cycle > 0 && state.clock < 400.0 && !fading_out;
    let root = div()
        .id("agent-loop")
        .relative()
        .w(px(OUTER))
        .pt(px(PAD_T))
        .px(px(PAD_X))
        .pb(px(24.0))
        .flex()
        .flex_col()
        .gap(px(ROOT_GAP))
        .bg(skin.card)
        .rounded(px(skin.radius))
        .shadow(skin.rest.clone())
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.0))
        .text_color(skin.text)
        .child(head(&snap, &skin))
        .child(board(
            state, &snap, &skin, ease, focus, scene, card, gap, width, cx,
        ))
        .child(arts(state, &snap, &skin, ease, focus, cx))
        .children(popover(state, &snap, &skin, ease, card, gap, cx));
    if fading_out {
        let cycle = state.cycle;
        root.with_animation(
            format!("alp-out-{cycle}"),
            Animation::new(Duration::from_millis(400)),
            |el, t| el.opacity(1.0 - ease_css(t)),
        )
        .into_any_element()
    } else if fading_in {
        let cycle = state.cycle;
        root.with_animation(
            format!("alp-in-{cycle}"),
            Animation::new(Duration::from_millis(400)),
            |el, t| el.opacity(ease_css(t)),
        )
        .into_any_element()
    } else {
        root.into_any_element()
    }
}
fn head(snap: &Snap, skin: &Skin) -> AnyElement {
    let iteration = 1 + snap.counts.iter().map(|n| *n as u32).sum::<u32>();
    let time: f32 = snap.now.iter().filter_map(|step| step.ms).sum();
    let tokens: u32 = snap.now.iter().filter_map(|step| step.tokens).sum();
    let running = snap
        .now
        .iter()
        .position(|step| step.status == Status::Running);
    let (bg, fg, live, text) = if let Some(i) = running {
        (
            skin.run_bg,
            skin.run_fg,
            true,
            format!("Running · {}", STEPS[i].label),
        )
    } else if snap.now.iter().all(|step| step.status == Status::Done) {
        (skin.ok_bg, skin.ok_fg, false, "Done".to_string())
    } else if snap.now.iter().any(|step| step.status == Status::Done) {
        (skin.tag, skin.text, false, "Paused".to_string())
    } else {
        (skin.tag, skin.text, false, "Not started".to_string())
    };
    let mut nums = div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(skin.muted)
        .child(format!("Iteration {iteration}"));
    if time > 0.0 {
        nums = nums.child(fmt_time(time));
    }
    if tokens > 0 {
        nums = nums.child(format!("{} tokens", compact(tokens)));
    }
    let mut badge = div()
        .h(px(20.0))
        .px(px(if skin.clean { 7.0 } else { 8.0 }))
        .rounded(px(if skin.clean { 5.0 } else { 999.0 }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.0))
        .line_height(px(20.0))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .gap(px(5.0))
        .flex_shrink_0();
    if live {
        badge = badge.child(pulse(fg));
    }
    div()
        .h(px(HEAD_H))
        .flex()
        .items_center()
        .gap(px(12.0))
        .min_w_0()
        .flex_shrink_0()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .font_weight(skin.weight)
                        .text_color(skin.strong)
                        .child("Dev loop"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(12.0))
                        .text_color(skin.muted)
                        .min_w_0()
                        .child(tile(Logo::GitHub, skin.muted, skin))
                        .child(
                            div()
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child("shop · feat/coupons"),
                        ),
                ),
        )
        .child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(nums)
                .child(badge.child(text)),
        )
        .into_any_element()
}
fn board(
    state: &AgentLoopState,
    snap: &Snap,
    skin: &Skin,
    ease: fn(f32) -> f32,
    focus: Focus,
    scene: Scene,
    card: f32,
    gap: f32,
    width: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut layer = div()
        .relative()
        .w(px(width))
        .h(px(BOARD_H))
        .flex_shrink_0()
        .child(board_lines(scene, width, BOARD_H));
    for i in 0..5 {
        layer = layer.child(step_card(i, card, gap, state, snap, skin, ease, focus, cx));
    }
    for i in 0..3 {
        layer = layer.child(count_chip(i, card, gap, state, snap, skin, ease, focus, cx));
    }
    layer.into_any_element()
}
fn step_card(
    i: usize,
    card: f32,
    gap: f32,
    state: &AgentLoopState,
    snap: &Snap,
    skin: &Skin,
    ease: fn(f32) -> f32,
    focus: Focus,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let step = &STEPS[i];
    let now = snap.now[i];
    let queued = now.status == Status::Queued;
    let running = now.status == Status::Running;
    let hot = state.hover_step == Some(i as u8) || state.open == Some(Open::Step(i));
    let dim = focus
        .loop_i
        .is_some_and(|l| i != LOOPS[l].from && i != LOOPS[l].to);
    let shadow = if queued {
        skin.queued.clone()
    } else if running {
        skin.running.clone()
    } else if hot {
        skin.on.clone()
    } else {
        skin.rest.clone()
    };
    let name = if queued { skin.muted } else { skin.strong };
    let x = i as f32 * (card + gap);
    let op = if dim { 0.45 } else { 1.0 };
    let mut top = div()
        .h(px(20.0))
        .flex()
        .items_center()
        .gap(px(7.0))
        .min_w_0()
        .child(div().opacity(if queued { 0.45 } else { 1.0 }).child(pixels(
            &format!("card-{}", step.id),
            step.agent,
            running,
            hue(step.color),
            14.0,
            1.0,
        )))
        .child(
            div()
                .flex_shrink_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(skin.weight)
                .text_color(name)
                .child(step.label),
        );
    let mut model = div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_size(px(11.0))
        .line_height(px(16.0))
        .text_color(skin.muted)
        .child(
            div()
                .opacity(if queued { 0.45 } else { 1.0 })
                .child(tile(step.logo, skin.muted, skin)),
        );
    if card > 168.0 {
        model = model.child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(step.model),
        );
    }
    top = top.child(model);
    if !running {
        let stamp = if now.status == Status::Done {
            Stamp::Done
        } else {
            Stamp::Queued
        };
        let color = if queued { skin.faint } else { skin.muted };
        top = top.child(
            div()
                .ml_auto()
                .pl(px(2.0))
                .flex_shrink_0()
                .child(icon_status(stamp, color, skin.card)),
        );
    }
    let summary = now.summary.unwrap_or(if queued {
        "Waiting for its turn"
    } else {
        "\u{00a0}"
    });
    let meta = now
        .tokens
        .map(|n| format!("{} tokens", compact(n)))
        .unwrap_or_else(|| "–".to_string());
    let mut tools = div()
        .ml_auto()
        .flex()
        .items_center()
        .flex_shrink_0()
        .opacity(if queued { 0.45 } else { 1.0 });
    for (n, tool) in step.tools.iter().enumerate() {
        let mut item = div();
        if n > 0 {
            item = item.ml(px(-4.0));
        }
        tools = tools.child(item.child(tile(tool.logo, skin.ink, skin)));
    }
    let mut body = div()
        .id(format!("alp-step-{}", step.id))
        .absolute()
        .left(px(x))
        .top(px(0.0))
        .w(px(card))
        .h(px(CARD_H))
        .pt(px(11.0))
        .px(px(12.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .overflow_hidden()
        .rounded(px(skin.step_radius))
        .bg(if queued {
            skin.well
        } else if running {
            hue(0xf4f8feff)
        } else {
            skin.card
        })
        .shadow(shadow)
        .opacity(op)
        .cursor_pointer()
        .on_hover(cx.listener(move |g, hovered: &bool, _, cx| {
            if *hovered {
                if g.agent_loop.hover_step != Some(i as u8) || g.agent_loop.hover_loop.is_some() {
                    g.agent_loop.hover_step = Some(i as u8);
                    g.agent_loop.hover_loop = None;
                    g.agent_loop.hover_art = None;
                    cx.notify();
                }
            } else if g.agent_loop.hover_step == Some(i as u8) {
                g.agent_loop.hover_step = None;
                cx.notify();
            }
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_loop.auto = false;
            g.agent_loop.open = take(g.agent_loop.open, Open::Step(i));
            cx.notify();
        }))
        .child(top)
        .child(
            div()
                .h(px(18.0))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.0))
                .line_height(px(18.0))
                .text_color(skin.muted)
                .child(summary),
        )
        .child(
            div()
                .h(px(18.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_w_0()
                .text_size(px(11.0))
                .line_height(px(18.0))
                .text_color(skin.muted)
                .child(div().flex_shrink_0().child(meta))
                .child(tools),
        );
    if let Some(progress) = now.progress {
        let track = (card - 22.0).max(8.0);
        let frac = progress.clamp(0.0, 1.0).max(0.04);
        let fill_w = track * frac;
        body = body.child(
            div()
                .absolute()
                .left(px(11.0))
                .right(px(11.0))
                .bottom(px(8.0))
                .h(px(4.0))
                .rounded(px(2.0))
                .overflow_hidden()
                .bg(hue(0x0060e214))
                .child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .w(px(fill_w))
                        .rounded(px(2.0))
                        .bg(hue(0x0060e295))
                        .overflow_hidden()
                        .child(bar_shine(format!("alp-shine-{}", step.id), fill_w)),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(fill_w - 2.0))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .w(px(3.0))
                        .rounded(px(2.0))
                        .bg(hue(0x0060e2c7)),
                ),
        );
    }
    if running {
        body = body.child(sheen(
            format!("alp-sheen-{}", step.id),
            card,
            hue(0x0060e216),
            1800,
        ));
    }
    let (delay, total) = (60.0 + i as f32 * 60.0, 60.0 + i as f32 * 60.0 + 360.0);
    body.with_animation(
        format!("alp-step-in-{}", step.id),
        Animation::new(Duration::from_millis(total.round() as u64)),
        move |el, t| {
            let p = ease(((t * total - delay) / 360.0).clamp(0.0, 1.0));
            let s = 0.96 + 0.04 * p;
            el.opacity(op * p)
                .left(px(x + card * (1.0 - s) * 0.5))
                .top(px(CARD_H * (1.0 - s) * 0.5))
                .w(px(card * s))
                .h(px(CARD_H * s))
        },
    )
    .into_any_element()
}
fn count_chip(
    i: usize,
    card: f32,
    gap: f32,
    state: &AgentLoopState,
    snap: &Snap,
    skin: &Skin,
    ease: fn(f32) -> f32,
    focus: Focus,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (x0, x1, y) = arc_xy(i, card, gap);
    let count = snap.counts[i];
    let show = (x0 - x1 - 16.0) > 70.0;
    let num = format!("{count}×");
    let width = 16.0
        + text_w(&num, 11.0)
        + if show {
            5.0 + text_w(LOOPS[i].label, 11.0)
        } else {
            0.0
        };
    let left = (x0 + x1) / 2.0 - width / 2.0;
    let top = y - 10.0;
    let never = count == 0;
    let hot = state.hover_loop == Some(i as u8) || state.open == Some(Open::Loop(i));
    let lit = arc_lit(i, focus);
    let dim = if focus.step.is_some() || focus.loop_i.is_some() {
        if lit {
            1.0
        } else {
            0.35
        }
    } else {
        1.0
    };
    let color = if never {
        skin.faint
    } else if hot {
        skin.ink
    } else {
        skin.text
    };
    let mut chip = div()
        .id(format!("alp-loop-{i}"))
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(20.0))
        .px(px(7.0))
        .rounded(px(10.0))
        .bg(skin.card)
        .shadow(if hot {
            skin.on.clone()
        } else {
            skin.rest.clone()
        })
        .text_color(color)
        .text_size(px(11.0))
        .line_height(px(20.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .opacity(dim)
        .cursor_pointer()
        .on_hover(cx.listener(move |g, hovered: &bool, _, cx| {
            if *hovered {
                if g.agent_loop.hover_loop != Some(i as u8) {
                    g.agent_loop.hover_loop = Some(i as u8);
                    g.agent_loop.hover_step = None;
                    g.agent_loop.hover_art = None;
                    cx.notify();
                }
            } else if g.agent_loop.hover_loop == Some(i as u8) {
                g.agent_loop.hover_loop = None;
                cx.notify();
            }
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_loop.auto = false;
            g.agent_loop.open = take(g.agent_loop.open, Open::Loop(i));
            cx.notify();
        }));
    if show {
        chip = chip.child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(LOOPS[i].label),
        );
    }
    let tick = div()
        .flex_shrink_0()
        .font_weight(FontWeight::MEDIUM)
        .text_color(if never { skin.faint } else { skin.ink })
        .child(num.clone())
        .with_animation(
            format!("alp-tick-{i}-{count}"),
            Animation::new(Duration::from_millis(420)),
            move |el, t| {
                let p = ease(t);
                el.opacity(p).mt(px(5.0 * (1.0 - p)))
            },
        );
    chip = chip.child(tick);
    chip.with_animation(
        format!("alp-chip-{i}"),
        Animation::new(Duration::from_millis(1060)),
        move |el, t| {
            let p = ease(((t * 1060.0 - 760.0) / 300.0).clamp(0.0, 1.0));
            let s = 0.85 + 0.15 * p;
            el.opacity(dim * p)
                .left(px(left + width * (1.0 - s) * 0.5))
                .top(px(top + 20.0 * (1.0 - s) * 0.5))
                .w(px(width * s))
                .h(px(20.0 * s))
        },
    )
    .into_any_element()
}
fn arts(
    state: &AgentLoopState,
    snap: &Snap,
    skin: &Skin,
    ease: fn(f32) -> f32,
    focus: Focus,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut row = div().flex().gap(px(10.0)).w_full();
    for i in 0..5 {
        row = row.child(art_tile(i, state, snap, skin, ease, focus, cx));
    }
    div()
        .pt(px(22.0))
        .border_t(px(0.5))
        .border_color(skin.line)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_size(px(12.0))
                .line_height(px(16.0))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child("Artifacts"),
                )
                .child(div().text_color(skin.muted).child("5")),
        )
        .child(row)
        .into_any_element()
}
fn art_kind(i: usize, snap: &Snap) -> (&'static str, bool, bool, bool) {
    match i {
        0 => (
            "phone",
            snap.qa == 0,
            snap.qa > 0 && snap.qa < 2,
            snap.qa < 2,
        ),
        1 => ("desk", snap.qa == 0, false, false),
        2 => (
            "coupon",
            snap.qa == 0,
            snap.qa > 0 && snap.qa < 3,
            snap.qa > 0 && snap.qa < 3,
        ),
        3 => ("build", !snap.build, false, false),
        _ => ("security", !snap.sec, false, false),
    }
}
fn art_tile(
    i: usize,
    state: &AgentLoopState,
    snap: &Snap,
    skin: &Skin,
    ease: fn(f32) -> f32,
    focus: Focus,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let specs: [(&str, &str, &str, usize, Logo, bool); 5] = [
        (
            "phone",
            "Checkout · 375px",
            "iPhone 15 viewport · Chrome",
            2,
            Logo::Chrome,
            true,
        ),
        (
            "desk",
            "Checkout · 1440px",
            "Desktop · Chrome",
            2,
            Logo::Chrome,
            true,
        ),
        (
            "coupon",
            "Coupon applied",
            "Desktop · Chrome",
            2,
            Logo::Chrome,
            true,
        ),
        (
            "build-log",
            "Build log",
            "Vercel · npm run build",
            1,
            Logo::Vercel,
            false,
        ),
        (
            "sec-log",
            "Security scan",
            "GitHub · npm audit, semgrep",
            4,
            Logo::GitHub,
            false,
        ),
    ];
    let spec = specs[i];
    let (_, pending, failed, broken) = art_kind(i, snap);
    let step = spec.3;
    let dim = if let Some(s) = focus.step {
        step != s
    } else if let Some(l) = focus.loop_i {
        step != LOOPS[l].from && step != LOOPS[l].to
    } else {
        false
    };
    let hot = state.hover_art == Some(i as u8) || state.open == Some(Open::Art(i));
    let foot = if pending {
        format!("Pending · {}", STEPS[step].label)
    } else {
        format!(
            "{} · {}",
            if spec.5 { "Screenshot" } else { "Log" },
            STEPS[step].label
        )
    };
    let mut thumb = div()
        .relative()
        .w_full()
        .h(px(114.0))
        .rounded(px(skin.thumb_radius))
        .overflow_hidden()
        .bg(skin.well)
        .shadow(vec![shade(
            0.0,
            0.0,
            0.5,
            if skin.clean { 0x0000000f } else { 0xecececff },
        )]);
    if pending {
        thumb = thumb.child(sheen(
            format!("alp-pend-{}", spec.0),
            182.4,
            hue(0x0000000d),
            1600,
        ));
    } else if spec.5 {
        thumb = thumb.child(shot(i == 0, broken));
    } else {
        let lines: &'static [&'static str] = if i == 3 { &BUILD_LOG } else { &SEC_LOG };
        thumb = thumb.child(log_view(
            lines,
            4,
            false,
            skin.text,
            skin.muted,
            skin.ok_fg,
            skin.bad_fg,
            skin.line,
        ));
    }
    if !pending {
        let (bg, fg, word) = if failed {
            (hue(0xfeebe7ff), skin.bad_fg, "Fail")
        } else {
            (hue(0xe6f6ebff), skin.ok_fg, "Pass")
        };
        thumb = thumb.child(
            div()
                .absolute()
                .top(px(6.0))
                .right(px(6.0))
                .child(pill(word, bg, fg, false, true, skin)),
        );
    }
    let button = div()
        .id(format!("alp-art-{}", spec.0))
        .w_full()
        .flex()
        .flex_col()
        .pt(px(4.0))
        .px(px(4.0))
        .pb(px(7.0))
        .gap(px(2.0))
        .rounded(px(skin.art_radius))
        .bg(if hot { skin.tag } else { hue(0x00000000) })
        .opacity(if dim { 0.4 } else { 1.0 })
        .cursor_pointer()
        .on_hover(cx.listener(move |g, hovered: &bool, _, cx| {
            if *hovered {
                if g.agent_loop.hover_art != Some(i as u8) {
                    g.agent_loop.hover_art = Some(i as u8);
                    g.agent_loop.hover_step = None;
                    g.agent_loop.hover_loop = None;
                    cx.notify();
                }
            } else if g.agent_loop.hover_art == Some(i as u8) {
                g.agent_loop.hover_art = None;
                cx.notify();
            }
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_loop.auto = false;
            g.agent_loop.open = take(g.agent_loop.open, Open::Art(i));
            cx.notify();
        }))
        .child(thumb)
        .child(
            div()
                .mt(px(8.0))
                .px(px(2.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_w_0()
                .child(tile(spec.4, skin.ink, skin))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(12.0))
                        .line_height(px(18.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child(spec.1),
                ),
        )
        .child(
            div()
                .px(px(2.0))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(11.0))
                .line_height(px(16.0))
                .text_color(skin.muted)
                .child(foot),
        );
    let delay = 300.0 + i as f32 * 50.0;
    let total = delay + 360.0;
    div()
        .flex_1()
        .min_w_0()
        .child(button)
        .with_animation(
            format!("alp-art-in-{}", spec.0),
            Animation::new(Duration::from_millis(total.round() as u64)),
            move |el, t| {
                let p = ease(((t * total - delay) / 360.0).clamp(0.0, 1.0));
                el.opacity(p).mt(px(6.0 * (1.0 - p)))
            },
        )
        .into_any_element()
}
fn popover(
    state: &AgentLoopState,
    snap: &Snap,
    skin: &Skin,
    ease: fn(f32) -> f32,
    card: f32,
    gap: f32,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let Some(open) = state.open else { return None };
    let (key, left, top, width, body) = match open {
        Open::Step(i) => {
            let pop_w = 264.0;
            let center = i as f32 * (card + gap) + card / 2.0;
            (
                format!("step-{i}"),
                PAD_X + (center - pop_w / 2.0).clamp(0.0, INNER - pop_w),
                PAD_T + HEAD_H + ROOT_GAP + CARD_H + 8.0,
                pop_w,
                step_pop(i, snap, skin, cx),
            )
        }
        Open::Loop(i) => {
            let pop_w = 264.0;
            let (x0, x1, y) = arc_xy(i, card, gap);
            let center = (x0 + x1) / 2.0;
            (
                format!("loop-{i}"),
                PAD_X + (center - pop_w / 2.0).clamp(0.0, INNER - pop_w),
                PAD_T + HEAD_H + ROOT_GAP + y + 18.0,
                pop_w,
                loop_pop(i, snap, skin, cx),
            )
        }
        Open::Art(i) => {
            let pop_w = 360.0;
            let col = (INNER - 40.0) / 5.0;
            let center = i as f32 * (col + 10.0) + col / 2.0;
            let content_top =
                HEAD_H + ROOT_GAP + BOARD_H + ROOT_GAP + 22.0 + 16.0 + 12.0 + 171.0 + 8.0;
            (
                format!("art-{i}"),
                PAD_X + (center - pop_w / 2.0).clamp(0.0, INNER - pop_w),
                PAD_T + content_top,
                pop_w,
                art_pop(i, snap, skin, cx),
            )
        }
    };
    Some(pop_shell(key, left, top, width, skin, ease, body))
}
fn pop_shell(
    key: String,
    left: f32,
    top: f32,
    width: f32,
    skin: &Skin,
    ease: fn(f32) -> f32,
    body: AnyElement,
) -> AnyElement {
    let pad = if skin.clean { 10.0 } else { 12.0 };
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .pt(px(pad))
        .px(px(pad))
        .pb(px(if skin.clean { 11.0 } else { 13.0 }))
        .rounded(px(if skin.clean { 8.0 } else { 14.0 }))
        .bg(skin.card)
        .shadow(skin.pop.clone())
        .flex()
        .flex_col()
        .gap(px(8.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(skin.text)
        .block_mouse_except_scroll()
        .child(body)
        .with_animation(
            format!("alp-pop-{key}"),
            Animation::new(Duration::from_millis(180)),
            move |el, t| {
                let p = ease(t);
                let s = 0.98 + 0.02 * p;
                el.opacity(p)
                    .mt(px(-3.0 * (1.0 - p)))
                    .left(px(left + width * (1.0 - s) * 0.5))
                    .w(px(width * s))
            },
        )
        .into_any_element()
}
fn step_pop(i: usize, snap: &Snap, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let step = &STEPS[i];
    let now = snap.now[i];
    let (bg, fg, queued) = match now.status {
        Status::Running => (skin.run_bg, skin.run_fg, false),
        Status::Done => (skin.ok_bg, skin.ok_fg, false),
        Status::Queued => (hue(0x00000000), skin.muted, true),
    };
    let word = match now.status {
        Status::Running => "Running",
        Status::Done => "Done",
        Status::Queued => "Queued",
    };
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_h(px(20.0))
                .child(pill(word, bg, fg, queued, false, skin))
                .child(
                    div()
                        .text_color(skin.muted)
                        .child(format!("Step {} of 5", i + 1)),
                )
                .child(close_btn(skin, cx)),
        )
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(skin.weight)
                .text_color(skin.strong)
                .child(step.label),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_w_0()
                .text_color(skin.ink)
                .child(pixels(
                    &format!("pop-{}", step.id),
                    step.agent,
                    now.status == Status::Running,
                    hue(step.color),
                    16.0,
                    1.5,
                ))
                .children(if step.name != step.label {
                    Some(div().child(step.name))
                } else {
                    None
                })
                .child(tile(step.logo, skin.ink, skin))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_color(skin.muted)
                        .child(step.model),
                ),
        );
    if let Some(summary) = now.summary {
        body = body.child(div().line_clamp(4).child(summary));
    }
    let mut tools = div().flex().flex_col().gap(px(4.0));
    for tool in step.tools {
        tools = tools.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_w_0()
                .text_color(skin.ink)
                .child(tile(tool.logo, skin.ink, skin))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(tool.name),
                ),
        );
    }
    let times = ran(i, now.status, snap.counts);
    body = body.child(tools).child(
        div()
            .pt(px(8.0))
            .border_t(px(0.5))
            .border_color(skin.line)
            .flex()
            .gap(px(6.0))
            .child(stat(
                "Time",
                now.ms.map(fmt_time).unwrap_or_else(|| "–".into()),
                skin,
            ))
            .child(stat(
                "Tokens",
                now.tokens.map(grouped).unwrap_or_else(|| "–".into()),
                skin,
            ))
            .child(stat(
                "Ran",
                if times == 0 {
                    "Not yet".into()
                } else {
                    format!("{times}×")
                },
                skin,
            )),
    );
    let mut loops = div()
        .pt(px(8.0))
        .border_t(px(0.5))
        .border_color(skin.line)
        .flex()
        .flex_col()
        .gap(px(4.0));
    let mut any = false;
    for (n, item) in LOOPS.iter().enumerate() {
        if item.from != i && item.to != i {
            continue;
        }
        any = true;
        loops = loops.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .min_w_0()
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child(STEPS[item.from].label),
                )
                .child(icon_arrow(skin.muted))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child(STEPS[item.to].label),
                )
                .child(
                    div()
                        .ml_auto()
                        .text_color(skin.muted)
                        .child(format!("{}×", snap.counts[n])),
                ),
        );
    }
    if any {
        body = body.child(loops);
    }
    body.into_any_element()
}
fn loop_pop(i: usize, snap: &Snap, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let item = &LOOPS[i];
    let count = snap.counts[i];
    let shown = item.reasons.iter().take(count as usize);
    let mut reasons = div()
        .pt(px(8.0))
        .border_t(px(0.5))
        .border_color(skin.line)
        .flex()
        .flex_col()
        .gap(px(4.0));
    for (n, reason) in shown.enumerate() {
        reasons = reasons.child(
            div()
                .flex()
                .gap(px(8.0))
                .text_color(skin.ink)
                .child(
                    div()
                        .text_color(skin.muted)
                        .flex_shrink_0()
                        .child(format!("#{}", n + 1)),
                )
                .child(*reason),
        );
    }
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_h(px(20.0))
                .child(pop_chip("Went back", skin))
                .child(div().text_color(skin.muted).child(if count == 0 {
                    "Never".to_string()
                } else {
                    format!("{count}×")
                }))
                .child(close_btn(skin, cx)),
        )
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(skin.weight)
                .text_color(skin.strong)
                .child(item.label),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child(STEPS[item.from].label),
                )
                .child(icon_arrow(skin.muted))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child(STEPS[item.to].label),
                ),
        );
    if count > 0 && !item.reasons.is_empty() {
        body = body.child(reasons);
    }
    body.into_any_element()
}
fn art_pop(i: usize, snap: &Snap, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let specs: [(&str, &str, &str, usize, bool); 5] = [
        (
            "Checkout · 375px",
            "iPhone 15 viewport · Chrome",
            "qa",
            2,
            true,
        ),
        ("Checkout · 1440px", "Desktop · Chrome", "qa", 2, true),
        ("Coupon applied", "Desktop · Chrome", "qa", 2, true),
        ("Build log", "Vercel · npm run build", "build", 1, false),
        (
            "Security scan",
            "GitHub · npm audit, semgrep",
            "security",
            4,
            false,
        ),
    ];
    let spec = specs[i];
    let (_, pending, failed, broken) = art_kind(i, snap);
    let kind = if spec.4 { "Screenshot" } else { "Log" };
    let mut top = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .min_h(px(20.0))
        .child(pop_chip(kind, skin));
    if !pending {
        let (bg, fg, word) = if failed {
            (skin.bad_bg, skin.bad_fg, "Fail")
        } else {
            (skin.ok_bg, skin.ok_fg, "Pass")
        };
        top = top.child(pill(word, bg, fg, false, false, skin));
    }
    top = top.child(close_btn(skin, cx));
    let pad_x = if skin.clean { 10.0 } else { 12.0 };
    let inner = 360.0 - pad_x * 2.0;
    let ratio_h = inner * 10.0 / 16.0;
    let mut stage = div()
        .relative()
        .mt(px(2.0))
        .w_full()
        .rounded(px(skin.thumb_radius))
        .overflow_hidden()
        .bg(skin.well)
        .shadow(vec![shade(
            0.0,
            0.0,
            0.5,
            if skin.clean { 0x0000000f } else { 0xecececff },
        )]);
    if pending {
        stage = stage.h(px(ratio_h)).child(sheen(
            format!("alp-pop-pend-{i}"),
            inner,
            hue(0x0000000d),
            1600,
        ));
    } else if spec.4 {
        stage = stage.h(px(ratio_h)).child(shot(i == 0, broken));
    } else {
        let lines: &'static [&'static str] = if i == 3 { &BUILD_LOG } else { &SEC_LOG };
        let n = lines.len().min(14) as f32;
        let log_h = (12.0 + 14.0 + n * 16.0 + (n - 1.0).max(0.0)).min(240.0);
        stage = stage.h(px(log_h)).child(log_view(
            lines,
            14,
            true,
            skin.text,
            skin.muted,
            skin.ok_fg,
            skin.bad_fg,
            skin.line,
        ));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(top)
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(skin.weight)
                .text_color(skin.strong)
                .child(spec.0),
        )
        .child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(skin.muted)
                .child(format!("{} · {}", STEPS[spec.3].label, spec.1)),
        )
        .child(stage)
        .into_any_element()
}
fn close_btn(skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let tag = skin.tag;
    div()
        .id("alp-close")
        .ml_auto()
        .mt(px(-2.0))
        .mr(px(-4.0))
        .mb(px(-2.0))
        .size(px(22.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .text_color(skin.muted)
        .cursor_pointer()
        .hover(move |el| el.bg(tag))
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_loop.auto = false;
            g.agent_loop.open = None;
            cx.notify();
        }))
        .child(icon_close(skin.muted))
        .into_any_element()
}
fn pill(text: &str, bg: Hsla, fg: Hsla, queued: bool, lift: bool, skin: &Skin) -> AnyElement {
    let mut el = div()
        .h(px(18.0))
        .px(px(if skin.clean { 6.0 } else { 8.0 }))
        .rounded(px(if skin.clean { 5.0 } else { 999.0 }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.0))
        .line_height(px(18.0))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .flex_shrink_0();
    if lift {
        el = el.shadow(vec![shade(1.0, 2.0, 0.0, 0x00000014)]);
    }
    if queued {
        el = el.shadow(vec![BoxShadow::new(px(0.0), px(0.0), skin.line)
            .spread_radius(px(0.5))
            .inset()]);
    }
    el.child(text.to_string()).into_any_element()
}
fn pop_chip(text: &str, skin: &Skin) -> AnyElement {
    div()
        .h(px(18.0))
        .px(px(if skin.clean { 6.0 } else { 8.0 }))
        .rounded(px(if skin.clean { 5.0 } else { 999.0 }))
        .bg(skin.tag)
        .text_color(skin.text)
        .text_size(px(11.0))
        .line_height(px(18.0))
        .flex()
        .items_center()
        .flex_shrink_0()
        .child(text.to_string())
        .into_any_element()
}
fn stat(label: &str, value: String, skin: &Skin) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(11.0))
                .line_height(px(14.0))
                .text_color(skin.muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.ink)
                .child(value),
        )
        .into_any_element()
}
fn tile(kind: Logo, ink: Hsla, skin: &Skin) -> AnyElement {
    div()
        .size(px(16.0))
        .rounded(px(skin.tile_radius))
        .bg(skin.card)
        .shadow(skin.tile.clone())
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(logo(kind, 10.0, ink))
        .into_any_element()
}
