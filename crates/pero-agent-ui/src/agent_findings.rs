//! Agent Findings — parallel verification rows and a sliding findings feed.
//!
//! Matches the affectUI Clean (`.ui-afc`) and Default (`.ui-af`) previews.
//! Gallery calls `tick` every 50ms. The script loops after 26s while `auto` is set.
//! A click clears `auto` and, on an agent, toggles that agent's filter.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_findings_mark::{close_x, logo, spark, squares, Logo};
use super::gallery::Gallery;
use super::lanes::Look;

const ROW: f32 = 40.;
const ROWS: u8 = 4;
const TRACK: f32 = 128.;
const LOOP_MS: u32 = 26_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Severity {
    Critical,
    Warning,
    Note,
}

struct Agent {
    id: &'static str,
    name: &'static str,
    logo: Logo,
    total: u32,
    finish: f32,
    steps: &'static [&'static str],
}

struct Finding {
    id: &'static str,
    agent: &'static str,
    at: f32,
    severity: Severity,
    title: &'static str,
    location: &'static str,
}

const AGENTS: [Agent; 4] = [
    Agent {
        id: "auditor",
        name: "Auditor",
        logo: Logo::Claude,
        total: 24,
        finish: 25.,
        steps: &[
            "Tracing calls in Vault.withdraw",
            "Checking access control on mint",
            "Reading upgrade paths",
            "Comparing roles with the spec",
        ],
    },
    Agent {
        id: "fuzzer",
        name: "Fuzzer",
        logo: Logo::OpenAi,
        total: 18,
        finish: 24.,
        steps: &[
            "Fuzzing transfer with 10k inputs",
            "Replaying failed sequences",
            "Shrinking a failing case",
            "Fuzzing the oracle feed",
        ],
    },
    Agent {
        id: "prover",
        name: "Prover",
        logo: Logo::Gemini,
        total: 12,
        finish: 26.,
        steps: &[
            "Proving totalSupply invariant",
            "Checking balance conservation",
            "Bounding loop iterations",
        ],
    },
    Agent {
        id: "gas",
        name: "Gas review",
        logo: Logo::Claude,
        total: 10,
        finish: 17.,
        steps: &[
            "Profiling storage reads",
            "Packing struct slots",
            "Checking loop costs",
        ],
    },
];

const FINDINGS: [Finding; 8] = [
    Finding {
        id: "f0",
        agent: "gas",
        at: -40.,
        severity: Severity::Note,
        title: "Constant could be immutable",
        location: "Pool.sol:12",
    },
    Finding {
        id: "f1",
        agent: "auditor",
        at: 2.,
        severity: Severity::Critical,
        title: "Reentrancy in withdraw()",
        location: "Vault.sol:142",
    },
    Finding {
        id: "f2",
        agent: "fuzzer",
        at: 4.5,
        severity: Severity::Warning,
        title: "Return value of transfer not checked",
        location: "Token.sol:88",
    },
    Finding {
        id: "f3",
        agent: "gas",
        at: 7.,
        severity: Severity::Note,
        title: "Loop reads storage on every pass",
        location: "Pool.sol:61",
    },
    Finding {
        id: "f4",
        agent: "auditor",
        at: 9.5,
        severity: Severity::Warning,
        title: "Owner can mint without a cap",
        location: "Token.sol:31",
    },
    Finding {
        id: "f5",
        agent: "prover",
        at: 12.,
        severity: Severity::Critical,
        title: "totalSupply can differ from the sum of balances",
        location: "Token.sol:204",
    },
    Finding {
        id: "f6",
        agent: "fuzzer",
        at: 15.,
        severity: Severity::Warning,
        title: "Price used without a staleness check",
        location: "Oracle.sol:57",
    },
    Finding {
        id: "f7",
        agent: "prover",
        at: 18.5,
        severity: Severity::Note,
        title: "Loop bound depends on user input",
        location: "Vault.sol:96",
    },
];

struct Slot {
    id: &'static str,
    index: u8,
    from: u8,
    slide: u32,
    enter: bool,
    stamp: u32,
    fade_out: bool,
    fade_in: bool,
    out: bool,
}

pub(super) struct AgentFindingsState {
    pub(super) clock: f32,
    pub(super) auto: bool,
    pub(super) filter: Option<&'static str>,
    ms: u32,
    loop_n: u32,
    birth: u32,
    slots: Vec<Slot>,
    rows_from: u8,
    rows_to: u8,
    rows_rev: u32,
    bar_from: [f32; 4],
    bar_to: [f32; 4],
    bar_rev: [u32; 4],
    step_key: [u8; 4],
    step_rev: [u32; 4],
    filter_rev: u32,
}

impl AgentFindingsState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            clock: 0.,
            auto: true,
            filter: None,
            ms: 0,
            loop_n: 0,
            birth: 0,
            slots: Vec::new(),
            rows_from: 1,
            rows_to: 1,
            rows_rev: 0,
            bar_from: [0.; 4],
            bar_to: [0.; 4],
            bar_rev: [0; 4],
            step_key: [255; 4],
            step_rev: [0; 4],
            filter_rev: 0,
        };
        state.sync();
        state
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.ms += 50;
        if self.ms > LOOP_MS {
            self.ms = 0;
            self.loop_n = self.loop_n.wrapping_add(1);
        }
        self.clock = self.elapsed();
        self.sync();
    }

    fn elapsed(&self) -> f32 {
        self.ms as f32 / 1000.
    }

    fn set_filter(&mut self, next: Option<&'static str>) {
        if self.filter != next {
            if self.filter.is_none() {
                self.filter_rev = self.filter_rev.wrapping_add(1);
            }
            self.filter = next;
        }
        self.sync();
    }

    fn sync(&mut self) {
        let elapsed = self.elapsed();
        for (i, agent) in AGENTS.iter().enumerate() {
            let (done, step, finished) = progress(agent, elapsed);
            let target = if agent.total == 0 {
                0.
            } else {
                done as f32 / agent.total as f32
            };
            if (target - self.bar_to[i]).abs() > 0.000_1 {
                self.bar_from[i] = self.bar_to[i];
                self.bar_to[i] = target;
                self.bar_rev[i] = self.bar_rev[i].wrapping_add(1);
            }
            let key = if finished { 200 } else { step as u8 };
            if key != self.step_key[i] {
                self.step_key[i] = key;
                self.step_rev[i] = self.step_rev[i].wrapping_add(1);
            }
        }
        self.sync_slots();
    }

    fn feed_ids(&self) -> Vec<&'static str> {
        let now = self.elapsed();
        let mut rows: Vec<&Finding> = FINDINGS
            .iter()
            .filter(|f| f.at <= now && self.filter.is_none_or(|id| id == f.agent))
            .collect();
        rows.sort_by(|a, b| b.at.partial_cmp(&a.at).unwrap_or(std::cmp::Ordering::Equal));
        rows.truncate(ROWS as usize + 1);
        rows.into_iter().map(|f| f.id).collect()
    }

    fn sync_slots(&mut self) {
        let ids = self.feed_ids();
        let mut next = Vec::with_capacity(ids.len());
        for (i, id) in ids.into_iter().enumerate() {
            let index = i as u8;
            let out = index >= ROWS;
            if let Some(prev) = self.slots.iter().find(|slot| slot.id == id) {
                if prev.index != index {
                    next.push(Slot {
                        id,
                        index,
                        from: prev.index,
                        slide: prev.slide.wrapping_add(1),
                        enter: prev.enter,
                        stamp: prev.stamp,
                        fade_out: out && !prev.out,
                        fade_in: !out && prev.out,
                        out,
                    });
                } else {
                    next.push(Slot {
                        id,
                        index,
                        from: prev.from,
                        slide: prev.slide,
                        enter: prev.enter,
                        stamp: prev.stamp,
                        fade_out: prev.fade_out,
                        fade_in: prev.fade_in,
                        out,
                    });
                }
            } else {
                self.birth = self.birth.wrapping_add(1);
                next.push(Slot {
                    id,
                    index,
                    from: index,
                    slide: 0,
                    enter: !out,
                    stamp: self.birth,
                    fade_out: false,
                    fade_in: false,
                    out,
                });
            }
        }
        let count = if next.is_empty() {
            1
        } else {
            next.len().min(ROWS as usize) as u8
        };
        if count != self.rows_to {
            self.rows_from = self.rows_to;
            self.rows_to = count;
            self.rows_rev = self.rows_rev.wrapping_add(1);
        }
        self.slots = next;
    }
}

fn progress(agent: &Agent, elapsed: f32) -> (u32, usize, bool) {
    let t = (elapsed / agent.finish).clamp(0., 1.);
    let done = ((t * agent.total as f32).floor() as u32).min(agent.total);
    let step = ((t * agent.steps.len() as f32).floor() as usize).min(agent.steps.len() - 1);
    (done, step, done >= agent.total)
}

fn tally(elapsed: f32, agent: Option<&str>, severity: Severity) -> u32 {
    FINDINGS
        .iter()
        .filter(|f| {
            f.at <= elapsed && f.severity == severity && agent.is_none_or(|id| id == f.agent)
        })
        .count() as u32
}

fn ago(at: f32, now: f32) -> String {
    let n = (now - at).max(0.).round() as u32;
    if n < 5 {
        "now".into()
    } else if n < 60 {
        format!("{n}s")
    } else if n < 3_600 {
        format!("{}m", n / 60)
    } else if n < 86_400 {
        format!("{}h", n / 3_600)
    } else {
        format!("{}d", n / 86_400)
    }
}

fn agent_name(id: &str) -> &'static str {
    AGENTS
        .iter()
        .find(|a| a.id == id)
        .map(|a| a.name)
        .unwrap_or("")
}

fn finding(id: &str) -> &'static Finding {
    FINDINGS.iter().find(|f| f.id == id).unwrap()
}

fn mark_alpha(severity: Severity) -> [f32; 4] {
    match severity {
        Severity::Critical => [1., 1., 1., 0.6],
        Severity::Warning => [1., 0.6, 0.6, 0.3],
        Severity::Note => [0.6, 0.3, 0.3, 0.3],
    }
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

fn ease(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

struct Skin {
    clean: bool,
    card: Hsla,
    tray: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    line: Hsla,
    hover: Hsla,
    select: Hsla,
    fill: Hsla,
    run_bg: Hsla,
    run_edge: Hsla,
    done_bg: Hsla,
    done_edge: Hsla,
    crit: Hsla,
    warn: Hsla,
    note: Hsla,
    spark: Hsla,
    shadow: Vec<BoxShadow>,
    card_r: f32,
    row_r: f32,
    avatar: f32,
    agent_h: f32,
    track_h: f32,
    track_r: f32,
    body: f32,
    name_lh: f32,
    step: f32,
    step_lh: f32,
    title_w: FontWeight,
    label: &'static str,
    label_px: f32,
    label_lh: f32,
    label_c: Hsla,
    chip_h: f32,
    chip_pl: f32,
    feed_extra: f32,
    bar_pt: f32,
    bar_pr: f32,
    bar_pb: f32,
    bar_pl: f32,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            card: hue(0xffffffff),
            tray: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            faint: hue(0x00000045),
            line: hue(0x0000000f),
            hover: hue(0x00000006),
            select: hue(0x0000000a),
            fill: hue(0x0000000f),
            run_bg: hue(0x0060e21a),
            run_edge: hue(0x0060e252),
            done_bg: hue(0x0000000d),
            done_edge: hue(0x0000001a),
            crit: hue(0xc4320aff),
            warn: hue(0xb25e00ff),
            note: hue(0x0060e2cc),
            spark: hue(0x0060e2c3),
            shadow: vec![
                shade(0., 0., 0., 0.5, 0x0000000f),
                shade(0., 1., 1., -1., 0x0000001a),
                shade(0., 1., 2., 0., 0x0000000d),
            ],
            card_r: 10.,
            row_r: 8.,
            avatar: 24.,
            agent_h: 48.,
            track_h: 6.,
            track_r: 3.,
            body: 13.,
            name_lh: 18.,
            step: 12.,
            step_lh: 16.,
            title_w: FontWeight::MEDIUM,
            label: "LATEST FINDINGS",
            label_px: 10.,
            label_lh: 16.,
            label_c: hue(0x00000073),
            chip_h: 20.,
            chip_pl: 8.,
            feed_extra: 8.,
            bar_pt: 14.,
            bar_pr: 16.,
            bar_pb: 14.,
            bar_pl: 16.,
        }
    } else {
        Skin {
            clean,
            card: hue(0xffffffff),
            tray: hue(0xf0f0f0ff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            faint: hue(0xb8b8b8ff),
            line: hue(0xecececff),
            hover: hue(0xf6f6f6ff),
            select: hue(0xf2f2f3ff),
            fill: hue(0xecececff),
            run_bg: hue(0x0190fe1f),
            run_edge: hue(0x0190fe8c),
            done_bg: hue(0xe4e4e6ff),
            done_edge: hue(0xd6d6d9ff),
            crit: hue(0xc4320aff),
            warn: hue(0xb25e00ff),
            note: hue(0x4fb0feff),
            spark: hue(0x0060e2c3),
            shadow: vec![
                shade(0., 0., 0., 1., 0xecececff),
                shade(0., 1., 2., 0., 0x0000000a),
            ],
            card_r: 16.,
            row_r: 12.,
            avatar: 26.,
            agent_h: 52.,
            track_h: 8.,
            track_r: 4.,
            body: 14.,
            name_lh: 19.,
            step: 12.5,
            step_lh: 17.,
            title_w: FontWeight::SEMIBOLD,
            label: "Latest findings",
            label_px: 13.,
            label_lh: 18.,
            label_c: hue(0x6b6b6bff),
            chip_h: 22.,
            chip_pl: 9.,
            feed_extra: 12.,
            bar_pt: 10.,
            bar_pr: 12.,
            bar_pb: 12.,
            bar_pl: 14.,
        }
    }
}

fn card(skin: &Skin) -> Div {
    div()
        .w_full()
        .rounded(px(skin.card_r))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .overflow_hidden()
}

pub(super) fn agent_findings_view(
    state: &AgentFindingsState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let elapsed = state.elapsed();
    let done: u32 = AGENTS.iter().map(|a| progress(a, elapsed).0).sum();
    let total: u32 = AGENTS.iter().map(|a| a.total).sum();
    let body = if skin.clean {
        card(&skin)
            .child(header(state, &skin, done, total, elapsed))
            .child(div().h(px(0.5)).w_full().bg(skin.line))
            .child(agent_list(state, &skin, elapsed, cx))
            .child(feed_head(state, &skin, cx))
            .child(feed(state, &skin, elapsed, cx))
            .into_any_element()
    } else {
        div()
            .w_full()
            .p(px(4.))
            .rounded(px(20.))
            .bg(skin.tray)
            .child(header(state, &skin, done, total, elapsed))
            .child(card(&skin).child(agent_list(state, &skin, elapsed, cx)))
            .child(feed_head(state, &skin, cx))
            .child(card(&skin).child(feed(state, &skin, elapsed, cx)))
            .into_any_element()
    };
    div()
        .id("agent-findings")
        .w_full()
        .max_w(px(640.))
        .font_family("Inter")
        .text_size(px(skin.body))
        .line_height(px(20.))
        .text_color(skin.text)
        .child(body)
        .into_any_element()
}

fn header(
    state: &AgentFindingsState,
    skin: &Skin,
    done: u32,
    total: u32,
    elapsed: f32,
) -> impl IntoElement {
    let crit = tally(elapsed, None, Severity::Critical);
    let warn = tally(elapsed, None, Severity::Warning);
    let checks = if total == 1 { "check" } else { "checks" };
    div()
        .w_full()
        .min_w(px(0.))
        .pt(px(skin.bar_pt))
        .pr(px(skin.bar_pr))
        .pb(px(skin.bar_pb))
        .pl(px(skin.bar_pl))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(16.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(spark(skin.spark)),
        )
        .child(
            div()
                .flex_grow_0()
                .flex_shrink_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(skin.title_w)
                .text_color(skin.strong)
                .child("Verification"),
        )
        .child(
            div()
                .flex_grow_1()
                .flex_shrink_0()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.muted)
                .font_features(nums())
                .child(format!("{done} of {total} {checks}")),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(12.))
                .text_size(px(12.))
                .line_height(px(16.))
                .child(total_pair(
                    "c",
                    crit,
                    "critical",
                    skin.crit,
                    skin.faint,
                    state.loop_n,
                ))
                .child(total_pair(
                    "w",
                    warn,
                    if warn == 1 { "warning" } else { "warnings" },
                    skin.warn,
                    skin.faint,
                    state.loop_n,
                )),
        )
}

fn total_pair(key: &str, n: u32, word: &str, on: Hsla, off: Hsla, loop_n: u32) -> impl IntoElement {
    let color = if n == 0 { off } else { on };
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_color(color)
        .whitespace_nowrap()
        .child(div().size(px(6.)).rounded_full().bg(color).flex_shrink_0())
        .child(roll(format!("af-roll-{key}-{loop_n}-{n}"), n, color))
        .child(format!(" {word}"))
}

fn roll(id: String, n: u32, color: Hsla) -> AnyElement {
    div()
        .relative()
        .font_weight(FontWeight::MEDIUM)
        .font_features(nums())
        .text_color(color)
        .child(n.to_string())
        .with_animation(
            id,
            Animation::new(Duration::from_millis(420)).with_easing(ease),
            |el, t| el.opacity(t.clamp(0., 1.)).top(px(-5. * (1. - t))),
        )
        .into_any_element()
}

fn agent_list(
    state: &AgentFindingsState,
    skin: &Skin,
    elapsed: f32,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let mut rows = Vec::with_capacity(AGENTS.len());
    for (i, agent) in AGENTS.iter().enumerate() {
        rows.push(agent_row(i, agent, state, skin, elapsed, cx));
    }
    let list = div().w_full().pt(px(6.)).px(px(6.));
    if skin.clean {
        list.pb(px(2.)).children(rows)
    } else {
        list.pb(px(6.)).children(rows)
    }
}

fn agent_row(
    index: usize,
    agent: &Agent,
    state: &AgentFindingsState,
    skin: &Skin,
    elapsed: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (done, step, finished) = progress(agent, elapsed);
    let text = if finished {
        "All checks done"
    } else {
        agent.steps[step]
    };
    let pressed = state.filter == Some(agent.id);
    let dim = state.filter.is_some() && !pressed;
    let crit = tally(elapsed, Some(agent.id), Severity::Critical);
    let warn = tally(elapsed, Some(agent.id), Severity::Warning);
    let id = agent.id;
    let mut row = div()
        .id(format!("af-agent-{id}"))
        .w_full()
        .h(px(skin.agent_h))
        .px(px(10.))
        .rounded(px(skin.row_r))
        .flex()
        .items_center()
        .gap(px(12.))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_findings.auto = false;
            let next = if g.agent_findings.filter == Some(id) {
                None
            } else {
                Some(id)
            };
            g.agent_findings.set_filter(next);
            cx.notify();
        }));
    row = if pressed {
        row.bg(skin.select)
    } else if dim {
        row.opacity(0.5).hover(|st| st.opacity(0.8).bg(skin.hover))
    } else {
        row.hover(|st| st.bg(skin.hover))
    };
    row.child(avatar(agent.logo, skin))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(px(skin.name_lh))
                        .text_color(skin.ink)
                        .child(agent.name),
                )
                .child(step_line(text, state.step_rev[index], agent.id, skin)),
        )
        .child(track(agent.id, index, state, skin, !finished))
        .child(
            div()
                .w(px(40.))
                .flex_shrink_0()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.muted)
                .font_features(nums())
                .text_align(gpui_kit::TextAlign::Right)
                .child(format!("{done}/{}", agent.total)),
        )
        .child(
            div()
                .w(px(60.))
                .flex_shrink_0()
                .flex()
                .justify_end()
                .items_center()
                .gap(px(10.))
                .text_size(px(12.))
                .line_height(px(16.))
                .child(found_pair(
                    "c",
                    agent.id,
                    crit,
                    Severity::Critical,
                    skin,
                    state.loop_n,
                ))
                .child(found_pair(
                    "w",
                    agent.id,
                    warn,
                    Severity::Warning,
                    skin,
                    state.loop_n,
                )),
        )
        .into_any_element()
}

fn avatar(kind: Logo, skin: &Skin) -> impl IntoElement {
    let mut clip = div()
        .size_full()
        .overflow_hidden()
        .bg(skin.card)
        .flex()
        .items_center()
        .justify_center()
        .child(logo(kind, skin.strong));
    let mut shell = div()
        .size(px(skin.avatar))
        .flex_shrink_0()
        .shadow(skin.shadow.clone());
    if skin.clean {
        clip = clip.rounded(px(6.));
        shell = shell.rounded(px(6.));
    } else {
        clip = clip.rounded_full();
        shell = shell.rounded_full();
    }
    shell.child(clip)
}

fn step_line(text: &str, rev: u32, id: &str, skin: &Skin) -> AnyElement {
    div()
        .relative()
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(skin.step))
        .line_height(px(skin.step_lh))
        .text_color(skin.muted)
        .child(text.to_string())
        .with_animation(
            format!("af-step-{id}-{rev}"),
            Animation::new(Duration::from_millis(360)).with_easing(ease),
            |el, t| el.opacity(t.clamp(0., 1.)).top(px(3. * (1. - t))),
        )
        .into_any_element()
}

fn track(
    id: &str,
    index: usize,
    state: &AgentFindingsState,
    skin: &Skin,
    running: bool,
) -> AnyElement {
    let w0 = state.bar_from[index] * TRACK;
    let w1 = state.bar_to[index] * TRACK;
    let rev = state.bar_rev[index];
    let mut fill = div()
        .absolute()
        .left_0()
        .top_0()
        .h(px(skin.track_h))
        .rounded(px(skin.track_r))
        .overflow_hidden()
        .bg(if running { skin.run_bg } else { skin.done_bg })
        .shadow(vec![BoxShadow::new(
            px(0.),
            px(0.),
            if running {
                skin.run_edge
            } else {
                skin.done_edge
            },
        )
        .spread_radius(px(0.5))
        .inset()]);
    if running {
        fill = fill
            .child(sheen(id, skin.card))
            .child(glow(id, skin.run_edge));
    }
    let fill = if rev > 0 && (w0 - w1).abs() > 0.05 {
        fill.with_animation(
            format!("af-bar-{id}-{rev}"),
            Animation::new(Duration::from_millis(700)).with_easing(ease),
            move |el, t| el.w(px(w0 + (w1 - w0) * t)),
        )
        .into_any_element()
    } else {
        fill.w(px(w1)).into_any_element()
    };
    div()
        .relative()
        .w(px(TRACK))
        .h(px(skin.track_h))
        .rounded(px(skin.track_r))
        .bg(skin.fill)
        .overflow_hidden()
        .flex_shrink_0()
        .child(fill)
        .into_any_element()
}

fn sheen(id: &str, card: Hsla) -> AnyElement {
    let clear = card.opacity(0.);
    div()
        .absolute()
        .top_0()
        .h_full()
        .w(px(40.))
        .opacity(0.7)
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .h_full()
                .w(px(20.))
                .bg(linear_gradient(
                    90.,
                    LinearColorStop {
                        color: clear,
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: card,
                        percentage: 1.,
                    },
                )),
        )
        .child(
            div()
                .absolute()
                .right_0()
                .top_0()
                .h_full()
                .w(px(20.))
                .bg(linear_gradient(
                    90.,
                    LinearColorStop {
                        color: card,
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: clear,
                        percentage: 1.,
                    },
                )),
        )
        .with_animation(
            format!("af-sheen-{id}"),
            Animation::new(Duration::from_millis(1500)).repeat(),
            |el, t| el.left(px(-40. + 200. * t)),
        )
        .into_any_element()
}

fn glow(id: &str, edge: Hsla) -> AnyElement {
    div()
        .absolute()
        .right_0()
        .top_0()
        .h_full()
        .w(px(18.))
        .bg(linear_gradient(
            90.,
            LinearColorStop {
                color: edge.opacity(0.),
                percentage: 0.,
            },
            LinearColorStop {
                color: edge,
                percentage: 1.,
            },
        ))
        .with_animation(
            format!("af-glow-{id}"),
            Animation::new(Duration::from_millis(2200)).repeat(),
            |el, t| {
                let u = if t < 0.5 { t * 2. } else { 2. - t * 2. };
                el.opacity(0.45 + 0.55 * ease_io(u))
            },
        )
        .into_any_element()
}

fn found_pair(
    key: &str,
    agent: &str,
    n: u32,
    severity: Severity,
    skin: &Skin,
    loop_n: u32,
) -> AnyElement {
    let zero = n == 0;
    let on = if severity == Severity::Critical {
        skin.crit
    } else {
        skin.warn
    };
    let mark = if zero { skin.faint } else { on };
    let num = if zero { skin.muted } else { on };
    let mut pair = div()
        .min_w(px(22.))
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .child(squares(mark, mark_alpha(severity)))
        .child(roll(format!("af-found-{key}-{agent}-{loop_n}-{n}"), n, num));
    if zero {
        pair = pair.opacity(0.28);
    }
    pair.into_any_element()
}

fn feed_head(
    state: &AgentFindingsState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let name = state.filter.map(agent_name);
    let mut head = div()
        .w_full()
        .h(px(40.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(skin.label_px))
                .line_height(px(skin.label_lh))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.label_c)
                .whitespace_nowrap()
                .child(skin.label),
        );
    if skin.clean {
        head = head
            .mt(px(4.))
            .px(px(16.))
            .shadow(vec![BoxShadow::new(px(0.), px(0.5), skin.line).inset()]);
    } else {
        head = head.pt(px(4.)).px(px(14.));
    }
    if let Some(name) = name {
        head = head.child(filter_chip(name, skin, state.filter_rev, cx));
    }
    head
}

fn filter_chip(name: &str, skin: &Skin, rev: u32, cx: &mut Context<Gallery>) -> AnyElement {
    let label = name.to_string();
    let mut chip = div()
        .id("af-filter-chip")
        .h(px(skin.chip_h))
        .max_w(relative(0.6))
        .pl(px(skin.chip_pl))
        .pr(px(6.))
        .flex()
        .items_center()
        .gap(px(4.))
        .cursor_pointer()
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_findings.auto = false;
            g.agent_findings.set_filter(None);
            cx.notify();
        }))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.ink)
                .child(label),
        )
        .child(close_x(skin.muted));
    chip = if skin.clean {
        chip.rounded(px(6.)).bg(skin.fill)
    } else {
        chip.rounded_full()
            .bg(skin.card)
            .shadow(skin.shadow.clone())
    };
    chip.relative()
        .with_animation(
            format!("af-chip-{rev}"),
            Animation::new(Duration::from_millis(260)).with_easing(ease),
            |el, t| el.opacity(t.clamp(0., 1.)).top(px(3. * (1. - t))),
        )
        .into_any_element()
}

fn feed(
    state: &AgentFindingsState,
    skin: &Skin,
    elapsed: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut slots = Vec::new();
    if state.slots.is_empty() {
        slots.push(
            div()
                .h(px(ROW))
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .text_color(skin.muted)
                .child("Nothing found yet")
                .into_any_element(),
        );
    } else {
        for slot in &state.slots {
            slots.push(feed_slot(slot, skin, elapsed, cx));
        }
    }
    let extra = skin.feed_extra;
    let h0 = state.rows_from as f32 * ROW + extra;
    let h1 = state.rows_to as f32 * ROW + extra;
    let mut box_el = div().id("af-feed").relative().overflow_hidden();
    box_el = if skin.clean {
        box_el.mx(px(6.))
    } else {
        box_el.m(px(6.))
    };
    box_el = box_el.children(slots);
    if state.rows_rev > 0 && (h0 - h1).abs() > 0.5 {
        let rev = state.rows_rev;
        box_el
            .with_animation(
                format!("af-feed-h-{rev}"),
                Animation::new(Duration::from_millis(520)).with_easing(ease),
                move |el, t| el.h(px(h0 + (h1 - h0) * t)),
            )
            .into_any_element()
    } else {
        box_el.h(px(h1)).into_any_element()
    }
}

fn feed_slot(slot: &Slot, skin: &Skin, elapsed: f32, cx: &mut Context<Gallery>) -> AnyElement {
    let item = finding(slot.id);
    let shell = div()
        .absolute()
        .left_0()
        .right_0()
        .h(px(ROW))
        .child(enter(finding_row(item, slot, skin, elapsed, cx), slot));
    let y0 = slot.from as f32 * ROW;
    let y1 = slot.index as f32 * ROW;
    if slot.slide > 0 && (y0 - y1).abs() > 0.5 {
        let fade_out = slot.fade_out;
        let fade_in = slot.fade_in;
        shell
            .with_animation(
                format!("af-slot-{}-{}", slot.id, slot.slide),
                Animation::new(Duration::from_millis(520)),
                move |el, t| {
                    let y = y0 + (y1 - y0) * ease(t);
                    let u = (t * 520. / 320.).min(1.);
                    let opacity = if fade_out {
                        1. - ease_css(u)
                    } else if fade_in {
                        ease_css(u)
                    } else {
                        1.
                    };
                    el.top(px(y)).opacity(opacity.clamp(0., 1.))
                },
            )
            .into_any_element()
    } else {
        shell
            .top(px(y1))
            .opacity(if slot.out { 0. } else { 1. })
            .into_any_element()
    }
}

fn enter(row: Stateful<Div>, slot: &Slot) -> AnyElement {
    if !slot.enter {
        return row.into_any_element();
    }
    let id = slot.id;
    let stamp = slot.stamp;
    row.relative()
        .with_animation(
            format!("af-in-{id}-{stamp}"),
            Animation::new(Duration::from_millis(560)).with_easing(ease),
            |el, t| el.opacity(t.clamp(0., 1.)).top(px(-10. * (1. - t))),
        )
        .into_any_element()
}

fn finding_row(
    item: &Finding,
    slot: &Slot,
    skin: &Skin,
    elapsed: f32,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let color = match item.severity {
        Severity::Critical => skin.crit,
        Severity::Warning => skin.warn,
        Severity::Note => skin.note,
    };
    let who = agent_name(item.agent);
    let live = !slot.out && !slot.fade_out;
    let mut row = div()
        .id(format!("af-find-{}", item.id))
        .w_full()
        .h(px(ROW))
        .px(px(10.))
        .rounded(px(skin.row_r))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(squares(color, mark_alpha(item.severity)))
        .child(
            div()
                .flex_initial()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(skin.ink)
                .child(item.title),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.muted)
                .whitespace_nowrap()
                .child(
                    div()
                        .flex_shrink_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(who),
                )
                .child(div().flex_shrink_0().text_color(skin.faint).child("·"))
                .child(
                    div()
                        .flex_shrink_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .font_family("Menlo")
                        .text_size(px(11.5))
                        .child(item.location),
                ),
        )
        .child(
            div()
                .min_w(px(28.))
                .flex_shrink_0()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.faint)
                .font_features(nums())
                .text_align(gpui_kit::TextAlign::Right)
                .child(ago(item.at, elapsed)),
        );
    if live {
        row = row
            .cursor_pointer()
            .hover(|st| st.bg(skin.hover))
            .on_click(cx.listener(|g, _, _, cx| {
                g.agent_findings.auto = false;
                cx.notify();
            }));
    }
    row
}
