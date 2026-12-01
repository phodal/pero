//! Agent Recap – night chart and Needs / Failed / Done board (affectUI `agent-recap`).
//!
//! Gallery field: `Gallery::recap` (`RecapState`). Clicks and hover update:
//! - `recap.hover` – event id under the pointer on the chart or a card
//! - `recap.chart_x` – chart scrub position in 0..1 (nearest event when applicable)
//! - `recap.phases` – per-event card phase (`refund`, `merge`, `sync`, `tickets`, `stale`, `triage`)
//! - `recap.working` / `recap.working_ms` – in-flight primary action (Approve / Merge / Retry)

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;

const REPLAY_MS: f32 = 1800.0;
const CHART_H: f32 = 96.0;
/// Content width of the 720px frame. Clean pads 16; Default pads 4 then 16.
const CHART_CLEAN: f32 = 688.0;
const CHART_DEFAULT: f32 = 680.0;
const SIGMA: f32 = 0.022;
const CARD_LIMIT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Needs,
    Failed,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CardPhase {
    Open,
    Working,
    Resolved,
    Undone,
}

struct Event {
    id: &'static str,
    kind: Kind,
    t: f32,
    title: &'static str,
    detail: &'static str,
    time: &'static str,
    action: &'static str,
    done: &'static str,
    count: Option<u32>,
    mark: &'static str,
    mark_color: u32,
}

const EVENTS: [Event; 6] = [
    Event {
        id: "refund",
        kind: Kind::Needs,
        t: 0.5605,
        title: "Refund $240 to Acme Corp",
        detail: "Support agent · over the $200 auto-approve limit",
        time: "2:14 AM",
        action: "Approve",
        done: "Approved",
        count: None,
        mark: "S",
        mark_color: 0x36c5f0ff,
    },
    Event {
        id: "merge",
        kind: Kind::Needs,
        t: 0.7370,
        title: "Merge the checkout fix",
        detail: "All 212 tests green · needs a code owner",
        time: "4:37 AM",
        action: "Merge",
        done: "Merged",
        count: None,
        mark: "G",
        mark_color: 0x181717ff,
    },
    Event {
        id: "sync",
        kind: Kind::Failed,
        t: 0.6198,
        title: "Contact sync to the CRM",
        detail: "Token expired after 1,284 of 3,900 contacts",
        time: "3:02 AM",
        action: "Retry",
        done: "Fixed",
        count: None,
        mark: "E",
        mark_color: 0x1fa463ff,
    },
    Event {
        id: "tickets",
        kind: Kind::Done,
        t: 0.0309,
        title: "Answered support tickets",
        detail: "first reply in 2 min",
        time: "7:05 PM",
        action: "Undo",
        done: "Done",
        count: Some(38),
        mark: "S",
        mark_color: 0x36c5f0ff,
    },
    Event {
        id: "stale",
        kind: Kind::Done,
        t: 0.1111,
        title: "Closed stale pull requests",
        detail: "",
        time: "8:10 PM",
        action: "Undo",
        done: "Done",
        count: Some(6),
        mark: "G",
        mark_color: 0x181717ff,
    },
    Event {
        id: "triage",
        kind: Kind::Done,
        t: 0.2840,
        title: "Triaged new issues",
        detail: "4 marked urgent",
        time: "10:30 PM",
        action: "Undo",
        done: "Done",
        count: Some(17),
        mark: "L",
        mark_color: 0x5e6ad2ff,
    },
];

struct Chart {
    pts: Vec<(f32, f32)>,
}

fn weight(kind: Kind, count: Option<u32>) -> f32 {
    match kind {
        Kind::Done => 0.7 + (count.unwrap_or(1) as f32 + 1.).log10() * 0.45,
        Kind::Needs | Kind::Failed => 1.05,
    }
}

fn chart_curve() -> Chart {
    let bumps: Vec<(f32, f32)> = EVENTS
        .iter()
        .map(|e| (e.t, weight(e.kind, e.count)))
        .collect();
    let samples: Vec<f32> = (0..121)
        .map(|i| {
            let t = i as f32 / 120.;
            bumps
                .iter()
                .map(|(et, w)| w * (-((t - et).powi(2)) / (2. * SIGMA * SIGMA)).exp())
                .sum::<f32>()
                + 0.04
        })
        .collect();
    let peak = samples.iter().cloned().fold(0.2f32, f32::max);
    let pts = samples
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as f32 / 120., (98. - v / peak * 84.) / 100.))
        .collect();
    Chart { pts }
}

fn y_at(chart: &Chart, t: f32) -> f32 {
    let i = (t * 120.).round() as usize;
    chart.pts[i.min(chart.pts.len() - 1)].1
}

fn hue(c: u32) -> Hsla {
    rgba(c).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

/// `0 0 0 0.5px rgba(0,0,0,.06), 0 1px 1px -1px rgba(0,0,0,.1), 0 1px 2px rgba(0,0,0,.05)`.
fn clean_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
            .blur_radius(px(1.))
            .spread_radius(px(-1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
    ]
}

/// `0 0 0 1px #ececec, 0 1px 2px rgba(0,0,0,.04)`.
fn default_ring() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
    ]
}

fn replay_progress(ms: f32) -> f32 {
    let i = (ms / REPLAY_MS).min(1.);
    1. - (1. - i).powi(3)
}

fn seen(t: f32, progress: f32) -> bool {
    t <= progress + 0.0001
}

pub(super) struct RecapState {
    pub replay_ms: f32,
    pub hover: Option<&'static str>,
    pub chart_x: Option<f32>,
    pub phases: [CardPhase; 6],
    pub working: Option<usize>,
    pub working_ms: u32,
    chart: Chart,
}

impl RecapState {
    pub(super) fn new() -> Self {
        Self {
            replay_ms: 0.,
            hover: None,
            chart_x: None,
            phases: [CardPhase::Open; 6],
            working: None,
            working_ms: 0,
            chart: chart_curve(),
        }
    }

    pub(super) fn tick(&mut self) {
        if self.replay_ms >= REPLAY_MS + 150. {
            self.replay_ms = 0.;
        } else {
            self.replay_ms += 50.;
        }
        if let Some(index) = self.working {
            if self.working_ms > 50 {
                self.working_ms -= 50;
            } else {
                self.phases[index] = CardPhase::Resolved;
                self.working = None;
            }
        }
    }

    fn progress(&self) -> f32 {
        replay_progress(self.replay_ms.min(REPLAY_MS))
    }
}

struct Skin {
    default: bool,
    chart_w: f32,
    root_size: f32,
    card: Hsla,
    tray: Hsla,
    lane: Hsla,
    lane_gap: f32,
    card_h: f32,
    card_radius: f32,
    lane_radius: f32,
    lane_pad: f32,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    grid: Hsla,
    stroke: Hsla,
    area: Hsla,
    dot: Hsla,
    dot_needs: Hsla,
    dot_failed: Hsla,
    dot_px: f32,
    dot_ring: f32,
    hot_scale: f32,
    cursor: Hsla,
    tip_bg: Hsla,
    tip_text: Hsla,
    tip_px: f32,
    tip_h: f32,
    tip_radius: f32,
    tip_size: f32,
    ok: Hsla,
    ok_bg: Hsla,
    failed: Hsla,
    main_bg: Hsla,
    main_ink: Hsla,
    main_hover: Hsla,
    hover_card: Hsla,
    shadow: Vec<BoxShadow>,
    hot_shadow: Vec<BoxShadow>,
    main_shadow: Vec<BoxShadow>,
    main_hover_shadow: Vec<BoxShadow>,
    mark_shadow: Vec<BoxShadow>,
    btn_h: f32,
    since_size: f32,
    pill_px: f32,
    pill_h: f32,
    pill_size: f32,
    counts_x: f32,
    counts_pt: f32,
    counts_size: f32,
    counts_weight: FontWeight,
    kind: f32,
    lane_kind_w: f32,
    lane_kind_h: f32,
    ends_size: f32,
    board_mt: f32,
    head_h: f32,
    head_pl: f32,
    head_pr: f32,
    head_size: f32,
    head_color: Hsla,
    badge_min: f32,
    badge_h: f32,
    badge_px: f32,
    badge_radius: f32,
    badge_size: f32,
    card_pt: f32,
    card_pr: f32,
    card_pb: f32,
    card_pl: f32,
    top_h: f32,
    title_size: f32,
    mark: f32,
    mark_radius: f32,
    mark_font: f32,
    mark_weight: FontWeight,
    check: f32,
    meta_pl: f32,
    detail_size: f32,
    tag_px: f32,
    tag_h: f32,
    tag_size: f32,
    time_size: f32,
    btn_px: f32,
    btn_radius: f32,
    btn_size: f32,
    btn_gap: f32,
    main_px: f32,
    btn_color: Hsla,
    btn_hover: Hsla,
    disabled: f32,
    status_size: f32,
    state_px: f32,
    state_h: f32,
    state_size: f32,
    state_radius: f32,
    off_bg: Hsla,
    off_ink: Hsla,
}

fn skin(look: Look) -> Skin {
    let default = look == Look::Default;
    let text = hue(if default { 0x6b6b6bff } else { 0x0000009c });
    let muted = hue(if default { 0x8a8a8aff } else { 0x00000073 });
    let card = hue(0xffffffff);
    let shadow = if default {
        default_ring()
    } else {
        clean_shadow()
    };
    Skin {
        default,
        chart_w: if default { CHART_DEFAULT } else { CHART_CLEAN },
        root_size: if default { 14. } else { 13. },
        card,
        tray: hue(if default { 0xf0f0f0ff } else { 0xffffffff }),
        lane: hue(if default { 0x00000000 } else { 0xf4f4f5ff }),
        lane_gap: if default { 4. } else { 8. },
        card_h: if default { 96. } else { 90. },
        card_radius: if default { 14. } else { 10. },
        lane_radius: if default { 0. } else { 14. },
        lane_pad: if default { 0. } else { 4. },
        strong: hue(if default { 0x171717ff } else { 0x000000ff }),
        ink: hue(if default { 0x171717ff } else { 0x000000e0 }),
        text,
        muted,
        faint: hue(if default { 0xb5b5b5ff } else { 0x00000045 }),
        grid: hue(if default { 0xf0f0f0ff } else { 0x0000000b }),
        stroke: hue(if default { 0x8a8a8aff } else { 0x0000006b }),
        area: hue(if default { 0x1717170f } else { 0x00000012 }),
        dot: hue(if default { 0x525252ff } else { 0x0000008c }),
        dot_needs: hue(if default { 0xe6730eff } else { 0xf28a2eff }),
        dot_failed: hue(if default { 0xb25e00ff } else { 0xf04438ff }),
        dot_px: if default { 6. } else { 5. },
        dot_ring: if default { 2. } else { 1.5 },
        hot_scale: if default { 1.5 } else { 1.6 },
        cursor: hue(if default { 0xd4d4d4ff } else { 0x00000038 }),
        tip_bg: hue(if default { 0x171717ff } else { 0x18181bff }),
        tip_text: hue(0xfafafaff),
        tip_px: if default { 9. } else { 8. },
        // padding-block + line-height 16. The line box fills that control.
        tip_h: if default { 24. } else { 22. },
        tip_radius: if default { 8. } else { 6. },
        tip_size: if default { 12. } else { 11.5 },
        ok: hue(0x1e8a4fff),
        ok_bg: hue(if default { 0xe6f6edff } else { 0x5fc88a1a }),
        failed: hue(if default { 0xb25e00ff } else { 0xf04438ff }),
        main_bg: hue(if default { 0x171717ff } else { 0xffffffff }),
        main_ink: hue(if default { 0xffffffff } else { 0x000000e0 }),
        main_hover: hue(if default { 0x2e2e2eff } else { 0xffffffff }),
        hover_card: hue(if default { 0xffffffff } else { 0xfafafaff }),
        hot_shadow: if default {
            vec![
                BoxShadow::new(px(0.), px(0.), hue(0xdcdcdcff)).spread_radius(px(1.)),
                BoxShadow::new(px(0.), px(2.), hue(0x0000000d)).blur_radius(px(6.)),
            ]
        } else {
            vec![
                BoxShadow::new(px(0.), px(0.), hue(0x0000001a)).spread_radius(px(0.5)),
                BoxShadow::new(px(0.), px(1.), hue(0x0000000f)).blur_radius(px(3.)),
            ]
        },
        main_shadow: if default {
            vec![BoxShadow::new(px(0.), px(1.), hue(0x0000001f)).blur_radius(px(2.))]
        } else {
            clean_shadow()
        },
        main_hover_shadow: if default {
            vec![BoxShadow::new(px(0.), px(1.), hue(0x0000001f)).blur_radius(px(2.))]
        } else {
            vec![
                BoxShadow::new(px(0.), px(0.), hue(0x0000001f)).spread_radius(px(0.5)),
                BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(3.)),
            ]
        },
        mark_shadow: if default {
            vec![BoxShadow::new(px(0.), px(0.), hue(0xecececff))
                .spread_radius(px(1.))
                .inset()]
        } else {
            clean_shadow()
        },
        shadow,
        btn_h: if default { 28. } else { 24. },
        since_size: if default { 12.5 } else { 12. },
        pill_px: if default { 7. } else { 6. },
        pill_h: if default { 20. } else { 18. },
        pill_size: if default { 12. } else { 11.5 },
        counts_x: if default { 14. } else { 12. },
        counts_pt: if default { 3. } else { 4. },
        counts_size: if default { 12.5 } else { 12. },
        counts_weight: if default {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        },
        kind: if default { 15. } else { 14. },
        lane_kind_w: if default { 20. } else { 18. },
        lane_kind_h: if default { 15. } else { 14. },
        ends_size: if default { 11. } else { 10.5 },
        board_mt: if default { 4. } else { 14. },
        head_h: if default { 38. } else { 32. },
        head_pl: if default { 10. } else { 9. },
        head_pr: if default { 12. } else { 10. },
        head_size: if default { 13. } else { 11.5 },
        head_color: if default { text } else { muted },
        badge_min: if default { 22. } else { 20. },
        badge_h: if default { 20. } else { 18. },
        badge_px: if default { 6. } else { 5. },
        badge_radius: if default { 999. } else { 6. },
        badge_size: if default { 11.5 } else { 11. },
        card_pt: if default { 10. } else { 9. },
        card_pr: if default { 12. } else { 10. },
        card_pb: if default { 10. } else { 9. },
        card_pl: if default { 10. } else { 9. },
        top_h: if default { 22. } else { 20. },
        title_size: if default { 13.5 } else { 13. },
        mark: if default { 20. } else { 18. },
        mark_radius: if default { 6. } else { 5. },
        mark_font: if default { 10.5 } else { 10. },
        mark_weight: if default {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        },
        check: if default { 12. } else { 11. },
        meta_pl: if default { 28. } else { 26. },
        detail_size: if default { 12.5 } else { 12. },
        tag_px: if default { 6. } else { 5. },
        tag_h: if default { 18. } else { 16. },
        tag_size: if default { 11. } else { 10.5 },
        time_size: if default { 11.5 } else { 11. },
        btn_px: if default { 10. } else { 8. },
        btn_radius: if default { 8. } else { 6. },
        btn_size: if default { 12.5 } else { 12. },
        btn_gap: if default { 6. } else { 5. },
        main_px: if default { 10. } else { 9. },
        btn_color: if default { text } else { muted },
        btn_hover: hue(if default { 0xf4f4f4ff } else { 0x0000000a }),
        disabled: if default { 0.7 } else { 0.6 },
        status_size: if default { 12.5 } else { 12. },
        state_px: if default { 8. } else { 6. },
        state_h: if default { 22. } else { 20. },
        state_size: if default { 12. } else { 11.5 },
        state_radius: if default { 999. } else { 5. },
        off_bg: hue(if default { 0xf4f4f4ff } else { 0x0000000d }),
        off_ink: if default { text } else { muted },
    }
}

fn counts(state: &RecapState, progress: f32) -> (usize, usize, usize) {
    let mut done = 0;
    let mut needs = 0;
    let mut failed = 0;
    for (i, event) in EVENTS.iter().enumerate() {
        if !seen(event.t, progress) {
            continue;
        }
        match (event.kind, state.phases[i]) {
            (Kind::Done, CardPhase::Undone) => {}
            (Kind::Done, _) => done += 1,
            (Kind::Needs, CardPhase::Resolved) | (Kind::Failed, CardPhase::Resolved) => done += 1,
            (Kind::Needs, _) => needs += 1,
            (Kind::Failed, _) => failed += 1,
        }
    }
    (done, needs, failed)
}

pub(super) fn recap_view(state: &RecapState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let skin = skin(look);
    let progress = state.progress();
    let (done_n, needs_n, failed_n) = counts(state, progress);
    let body = div()
        .child(recap_header(&skin, done_n, needs_n, failed_n))
        .child(chart_block(state, progress, &skin, cx))
        .child(time_ends(&skin))
        .child(board(state, progress, &skin, cx));
    if skin.default {
        div()
            .w(px(720.))
            .font_family("Inter")
            .text_size(px(skin.root_size))
            .line_height(px(20.))
            .text_color(skin.text)
            .p(px(4.))
            .rounded(px(20.))
            .bg(skin.tray)
            .child(
                body.px(px(16.))
                    .pt(px(16.))
                    .pb(px(12.))
                    .rounded(px(16.))
                    .bg(skin.card)
                    .shadow(skin.shadow.clone()),
            )
            .into_any_element()
    } else {
        div()
            .id("agent-recap-root")
            .w(px(720.))
            .font_family("Inter")
            .text_size(px(skin.root_size))
            .line_height(px(20.))
            .text_color(skin.text)
            .p(px(16.))
            .pb(px(12.))
            .rounded(px(14.))
            .bg(skin.card)
            .shadow(skin.shadow.clone())
            .child(recap_header(&skin, done_n, needs_n, failed_n))
            .child(chart_block(state, progress, &skin, cx))
            .child(time_ends(&skin))
            .child(board(state, progress, &skin, cx))
            .into_any_element()
    }
}

fn recap_header(skin: &Skin, done: usize, needs: usize, failed: usize) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_start()
        .justify_between()
        .gap_x(px(16.))
        .gap_y(px(8.))
        .child(
            div()
                .child(
                    div()
                        .text_size(px(15.))
                        .line_height(px(if skin.default { 22. } else { 24. }))
                        .font_weight(if skin.default {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(skin.strong)
                        .child("While you were away"),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(skin.since_size))
                        .line_height(px(18.))
                        .text_color(skin.muted)
                        .font_features(nums())
                        .child("Since 6:40 PM")
                        .child(
                            div()
                                .h(px(skin.pill_h))
                                .px(px(skin.pill_px))
                                .line_height(px(skin.pill_h))
                                .flex()
                                .items_center()
                                .rounded(px(if skin.default { 6. } else { 5. }))
                                .bg(hue(if skin.default { 0xf4f4f4ff } else { 0x0000000d }))
                                .text_size(px(skin.pill_size))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(skin.text)
                                .font_features(nums())
                                .child("13h 30m"),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_x(px(skin.counts_x))
                .gap_y(px(4.))
                .pt(px(skin.counts_pt))
                .text_size(px(skin.counts_size))
                .line_height(px(16.))
                .text_color(skin.muted)
                .children(
                    ["done", "needs", "failed"]
                        .iter()
                        .zip([done, needs, failed])
                        .map(|(k, n)| {
                            let suffix = if *k == "needs" { "need you" } else { k };
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .child(kind_glyph(k, skin.muted, skin.kind, skin.kind))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .line_height(px(16.))
                                        .font_features(nums())
                                        .child(
                                            div()
                                                .font_weight(skin.counts_weight)
                                                .text_color(skin.ink)
                                                .line_height(px(16.))
                                                .child(n.to_string()),
                                        )
                                        .child(
                                            div()
                                                .line_height(px(16.))
                                                .text_color(skin.muted)
                                                .child(format!(" {suffix}")),
                                        ),
                                )
                        }),
                ),
        )
}

fn kind_glyph(kind: &str, color: Hsla, w: f32, h: f32) -> impl IntoElement {
    div()
        .w(px(w))
        .h(px(h))
        .flex_none()
        .text_size(px(h))
        .line_height(px(h))
        .text_color(color)
        .flex()
        .items_center()
        .justify_center()
        .child(match kind {
            "needs" => "◎",
            "failed" => "△",
            _ => "✓",
        })
}

fn time_ends(skin: &Skin) -> impl IntoElement {
    div()
        .mt(px(4.))
        .flex()
        .justify_between()
        .text_size(px(skin.ends_size))
        .line_height(px(14.))
        .text_color(skin.faint)
        .font_features(nums())
        .child("6:40 PM")
        .child("8:10 AM")
}

fn chart_block(
    state: &RecapState,
    progress: f32,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let chart = &state.chart;
    let chart_w = skin.chart_w;
    let clip_w = progress * chart_w;
    let pts = chart.pts.clone();
    let area = skin.area;
    let stroke = skin.stroke;
    let grid = skin.grid;
    let dot_base = skin.dot_px;
    let dot_ring = skin.dot_ring;
    let hot_scale = skin.hot_scale;
    let card_bg = skin.card;

    let mut dot_elems = Vec::new();
    for (i, event) in EVENTS.iter().enumerate() {
        let on = seen(event.t, progress);
        let phase = state.phases[i];
        let hot = state.hover == Some(event.id);
        let dot_kind = if phase == CardPhase::Resolved {
            Kind::Done
        } else {
            event.kind
        };
        let dot_color = match dot_kind {
            Kind::Needs => skin.dot_needs,
            Kind::Failed => skin.dot_failed,
            Kind::Done => skin.dot,
        };
        let x = event.t * chart_w;
        let y = y_at(chart, event.t) * CHART_H;
        let id = event.id;
        let t = event.t;
        dot_elems.push(
            div()
                .id(format!("recap-dot-{id}"))
                .absolute()
                .left(px(x - dot_base * 0.5))
                .top(px(y - dot_base * 0.5))
                .size(px(dot_base))
                .rounded_full()
                .bg(dot_color)
                .cursor_pointer()
                .on_hover(cx.listener(move |this, hovered, _, cx| {
                    if *hovered {
                        this.recap.hover = Some(id);
                        this.recap.chart_x = Some(t);
                    } else if this.recap.hover == Some(id) {
                        this.recap.hover = None;
                    }
                    cx.notify();
                }))
                .with_animation(
                    format!("recap-dot-{id}"),
                    Animation::new(Duration::from_millis(360)),
                    move |el, delta| {
                        let factor = if on {
                            delta * if hot { hot_scale } else { 1. }
                        } else {
                            0.
                        };
                        let size = dot_base * factor;
                        let el = el
                            .left(px(x - size * 0.5))
                            .top(px(y - size * 0.5))
                            .size(px(size));
                        if factor > 0.01 {
                            el.shadow(vec![
                                BoxShadow::new(px(0.), px(0.), card_bg).spread_radius(px(dot_ring))
                            ])
                        } else {
                            el
                        }
                    },
                )
                .into_any_element(),
        );
    }

    let tip = state
        .hover
        .and_then(|id| EVENTS.iter().find(|e| e.id == id))
        .map(|event| {
            div()
                .absolute()
                .left(px(event.t * chart_w))
                .top(px(y_at(chart, event.t) * CHART_H - 12. - skin.tip_h))
                .max_w(px(280.))
                .h(px(skin.tip_h))
                .px(px(skin.tip_px))
                .line_height(px(skin.tip_h))
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .rounded(px(skin.tip_radius))
                .bg(skin.tip_bg)
                .text_size(px(skin.tip_size))
                .text_color(skin.tip_text)
                .child(format!("{} · {}", event.time, event.title))
                .with_animation(
                    "recap-tip",
                    Animation::new(Duration::from_millis(140)),
                    |el, d| el.opacity(d),
                )
                .into_any_element()
        });

    let cursor = state.chart_x.map(|x| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(x * chart_w - 0.5))
            .w(px(1.))
            .bg(skin.cursor)
            .into_any_element()
    });

    div()
        .relative()
        .h(px(CHART_H))
        .mt(px(14.))
        .cursor(CursorStyle::Crosshair)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| paint_grid(bounds, grid, window),
            )
            .absolute()
            .top_0()
            .left_0()
            .w(px(chart_w))
            .h(px(CHART_H)),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .h(px(CHART_H))
                .w(px(clip_w.max(0.)))
                .overflow_hidden()
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_chart(bounds, &pts, clip_w, area, stroke, window)
                        },
                    )
                    .w(px(chart_w))
                    .h(px(CHART_H)),
                ),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .border_t_1()
                .border_b_1()
                .border_color(skin.grid),
        )
        .children(cursor.into_iter())
        .children(dot_elems)
        .children(tip.into_iter())
        .into_any_element()
}

fn paint_grid(bounds: Bounds<Pixels>, grid: Hsla, window: &mut Window) {
    let origin = bounds.origin;
    let w = bounds.size.width;
    let h = bounds.size.height;
    let mut hair = |x0, y0, x1, y1| {
        let mut path = PathBuilder::stroke(px(1.));
        path.move_to(point(x0, y0));
        path.line_to(point(x1, y1));
        if let Ok(path) = path.build() {
            window.paint_path(path, grid);
        }
    };
    for row in 1..=3 {
        let y = origin.y + h * (row as f32 / 4.);
        hair(origin.x, y, origin.x + w, y);
    }
    // Hour marks from 6:40 PM to 8:10 AM (810 minutes). First hour is 7:00 PM.
    let mut minute = 20.;
    while minute < 810. {
        let x = origin.x + w * (minute / 810.);
        hair(x, origin.y, x, origin.y + h);
        minute += 60.;
    }
}

fn paint_chart(
    bounds: Bounds<Pixels>,
    pts: &[(f32, f32)],
    clip_w: f32,
    area: Hsla,
    stroke: Hsla,
    window: &mut Window,
) {
    let origin = bounds.origin;
    let w = bounds.size.width.min(px(clip_w));
    let h = bounds.size.height;
    if pts.is_empty() {
        return;
    }
    // Stored y is the viewBox fraction from the top (0 at the top).
    let p = |t: f32, y: f32| point(origin.x + w * t, origin.y + h * y);
    let mut fill = PathBuilder::fill();
    fill.move_to(p(pts[0].0, pts[0].1));
    for pair in pts.windows(2) {
        let (t0, y0) = pair[0];
        let (t1, y1) = pair[1];
        let d = (t1 - t0) / 3.;
        fill.cubic_bezier_to(p(t1, y1), p(t0 + d, y0), p(t1 - d, y1));
    }
    fill.line_to(point(origin.x + w, origin.y + h));
    fill.line_to(point(origin.x, origin.y + h));
    if let Ok(path) = fill.build() {
        let fade = linear_gradient(
            180.,
            LinearColorStop {
                color: area,
                percentage: 0.,
            },
            LinearColorStop {
                color: area.opacity(0.),
                percentage: 1.,
            },
        );
        window.paint_path(path, fade);
    }
    let mut line = PathBuilder::stroke(px(1.5));
    if let PathStyle::Stroke(opt) = &mut line.style {
        opt.line_join = LineJoin::Round;
    }
    line.move_to(p(pts[0].0, pts[0].1));
    for pair in pts.windows(2) {
        let (t0, y0) = pair[0];
        let (t1, y1) = pair[1];
        let d = (t1 - t0) / 3.;
        line.cubic_bezier_to(p(t1, y1), p(t0 + d, y0), p(t1 - d, y1));
    }
    if let Ok(path) = line.build() {
        window.paint_path(path, stroke);
    }
}

fn board(state: &RecapState, progress: f32, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut lanes = Vec::new();
    for (kind, label) in [
        (Kind::Needs, "Needs you"),
        (Kind::Failed, "Failed"),
        (Kind::Done, "Done"),
    ] {
        lanes.push(lane_column(kind, label, state, progress, skin, cx));
    }
    let mut row = Vec::new();
    for lane in lanes {
        row.push(div().flex_1().min_w_0().child(lane).into_any_element());
    }
    div()
        .mt(px(skin.board_mt))
        .flex()
        .gap(px(skin.lane_gap))
        .children(row)
        .into_any_element()
}

fn lane_column(
    kind: Kind,
    label: &'static str,
    state: &RecapState,
    progress: f32,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut items: Vec<(usize, &Event)> = EVENTS
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == kind)
        .collect();
    items.sort_by(|a, b| {
        a.1.t
            .partial_cmp(&b.1.t)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let open_count = items
        .iter()
        .filter(|(i, _)| !matches!(state.phases[*i], CardPhase::Resolved | CardPhase::Undone))
        .count();

    let mut card_elems = Vec::new();
    if items.is_empty() {
        let empty = match kind {
            Kind::Needs => "Nothing needs you",
            Kind::Failed => "Nothing failed",
            Kind::Done => "Nothing done yet",
        };
        card_elems.push(
            div()
                .h(px(skin.card_h * CARD_LIMIT as f32 + 8.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(skin.faint)
                .child(empty)
                .into_any_element(),
        );
    } else {
        for (index, event) in items.iter().take(CARD_LIMIT) {
            card_elems.push(event_card(*index, event, kind, state, progress, skin, cx));
        }
        while card_elems.len() < CARD_LIMIT {
            card_elems.push(div().h(px(skin.card_h)).into_any_element());
        }
    }

    div()
        .min_w_0()
        .p(px(skin.lane_pad))
        .rounded(px(skin.lane_radius))
        .bg(skin.lane)
        .child(
            div()
                .h(px(skin.head_h))
                .pl(px(skin.head_pl))
                .pr(px(skin.head_pr))
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(skin.head_size))
                .line_height(px(skin.head_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.head_color)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .line_height(px(skin.head_h))
                        .text_color(skin.head_color)
                        .child(kind_glyph(
                            match kind {
                                Kind::Needs => "needs",
                                Kind::Failed => "failed",
                                Kind::Done => "done",
                            },
                            skin.muted,
                            skin.lane_kind_w,
                            skin.lane_kind_h,
                        ))
                        .child(label),
                )
                .child(
                    div()
                        .min_w(px(skin.badge_min))
                        .h(px(skin.badge_h))
                        .px(px(skin.badge_px))
                        .line_height(px(skin.badge_h))
                        .rounded(px(skin.badge_radius))
                        .bg(hue(if skin.default { 0x0000000f } else { 0xa651f00f }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(skin.badge_size))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.text)
                        .font_features(nums())
                        .child(open_count.to_string()),
                ),
        )
        .child(div().flex().flex_col().gap(px(4.)).children(card_elems))
        .into_any_element()
}

fn event_card(
    index: usize,
    event: &Event,
    lane: Kind,
    state: &RecapState,
    progress: f32,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let phase = state.phases[index];
    let hot = state.hover == Some(event.id);
    let visible = seen(event.t, progress);
    let resolved = phase == CardPhase::Resolved;
    let undone = phase == CardPhase::Undone;
    let working = phase == CardPhase::Working;
    let id = event.id;
    let t = event.t;

    let card_shadow = if hot {
        skin.hot_shadow.clone()
    } else {
        skin.shadow.clone()
    };
    let mut card = div()
        .id(format!("recap-card-{id}"))
        .h(px(skin.card_h))
        .pt(px(skin.card_pt))
        .pr(px(skin.card_pr))
        .pb(px(skin.card_pb))
        .pl(px(skin.card_pl))
        .rounded(px(skin.card_radius))
        .bg(if hot { skin.hover_card } else { skin.card })
        .shadow(card_shadow)
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.recap.hover = Some(id);
                this.recap.chart_x = Some(t);
            } else if this.recap.hover == Some(id) {
                this.recap.hover = None;
            }
            cx.notify();
        }))
        .with_animation(
            format!("recap-card-{id}"),
            Animation::new(Duration::from_millis(420)),
            move |el, delta| {
                let fade = if visible {
                    (delta * (420. / 320.)).min(1.)
                } else {
                    0.
                };
                el.opacity(fade)
                    .mt(px(if visible { (1. - delta) * 4. } else { 4. }))
            },
        );

    let mark_ink = if event.mark == "G" {
        skin.strong
    } else {
        hue(event.mark_color)
    };
    let mark = if resolved {
        div()
            .size(px(skin.mark))
            .rounded(px(skin.mark_radius))
            .bg(skin.ok_bg)
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(skin.check))
            .line_height(px(skin.mark))
            .text_color(skin.ok)
            .child("✓")
    } else {
        div()
            .size(px(skin.mark))
            .rounded(px(skin.mark_radius))
            .bg(skin.card)
            .shadow(skin.mark_shadow.clone())
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(skin.mark_font))
            .line_height(px(skin.mark))
            .font_weight(skin.mark_weight)
            .text_color(mark_ink)
            .child(event.mark)
    };

    let mut foot = Vec::new();
    match (lane, phase) {
        (Kind::Done, _) => {
            foot.push(status_pill(
                if undone { "Undone" } else { "Done" },
                undone,
                skin,
            ));
            foot.push(action_btn(
                if undone { "Redo" } else { "Undo" },
                index,
                if undone { Act::Redo } else { Act::Undo },
                false,
                skin,
                cx,
            ));
        }
        (_, CardPhase::Resolved) => {
            foot.push(status_pill(event.done, false, skin));
            foot.push(action_btn("Undo", index, Act::Undo, false, skin, cx));
        }
        _ => {
            if working {
                foot.push(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(skin.status_size))
                        .line_height(px(skin.btn_h))
                        .text_color(skin.muted)
                        .child(if lane == Kind::Failed {
                            "Retrying…"
                        } else {
                            "Working…"
                        })
                        .into_any_element(),
                );
            } else {
                foot.push(div().flex_1().into_any_element());
            }
            if lane == Kind::Needs {
                foot.push(action_btn("Review", index, Act::Review, working, skin, cx));
            }
            let label = if lane == Kind::Failed {
                "Retry"
            } else {
                event.action
            };
            foot.push(main_btn(label, index, working, skin, cx));
        }
    }

    card.child(
        div()
            .h(px(skin.top_h))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(mark)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(skin.title_size))
                    .line_height(px(skin.top_h))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if resolved || undone {
                        skin.muted
                    } else {
                        skin.ink
                    })
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(event.title),
            ),
    )
    .child(
        div()
            .mt(px(2.))
            .pl(px(skin.meta_pl))
            .h(px(18.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(skin.detail_size))
                    .line_height(px(18.))
                    .text_color(if lane == Kind::Failed && phase == CardPhase::Open {
                        skin.failed
                    } else {
                        skin.muted
                    })
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(event.detail),
            )
            .when(event.count.is_some(), |el| {
                el.child(
                    div()
                        .h(px(skin.tag_h))
                        .px(px(skin.tag_px))
                        .line_height(px(skin.tag_h))
                        .flex()
                        .items_center()
                        .rounded(px(if skin.default { 999. } else { 4. }))
                        .bg(hue(if skin.default { 0xf4f4f4ff } else { 0x0000000d }))
                        .text_size(px(skin.tag_size))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.text)
                        .font_features(nums())
                        .child(event.count.unwrap().to_string()),
                )
            })
            .child(
                div()
                    .text_size(px(skin.time_size))
                    .line_height(px(18.))
                    .text_color(skin.faint)
                    .font_features(nums())
                    .whitespace_nowrap()
                    .child(event.time),
            ),
    )
    .child(
        div()
            .mt(px(8.))
            .h(px(skin.btn_h))
            .flex()
            .items_center()
            .justify_end()
            .gap(px(4.))
            .children(foot),
    )
    .into_any_element()
}

fn status_pill(label: &'static str, off: bool, skin: &Skin) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .child(
            div()
                .h(px(skin.state_h))
                .px(px(skin.state_px))
                .line_height(px(skin.state_h))
                .flex()
                .items_center()
                .rounded(px(skin.state_radius))
                .bg(if off { skin.off_bg } else { skin.ok_bg })
                .text_size(px(skin.state_size))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if off { skin.off_ink } else { skin.ok })
                .whitespace_nowrap()
                .child(label),
        )
        .into_any_element()
}

#[derive(Clone, Copy)]
enum Act {
    Review,
    Primary,
    Undo,
    Redo,
}

fn action_btn(
    label: &'static str,
    index: usize,
    act: Act,
    disabled: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    div()
        .id(format!("recap-{label}-{index}"))
        .h(px(skin.btn_h))
        .px(px(skin.btn_px))
        .line_height(px(skin.btn_h))
        .rounded(px(skin.btn_radius))
        .flex()
        .flex_shrink_0()
        .items_center()
        .text_size(px(skin.btn_size))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.btn_color)
        .whitespace_nowrap()
        .when(!disabled, |el| {
            el.cursor_pointer()
                .hover(|s| s.bg(skin.btn_hover).text_color(skin.ink))
        })
        .when(disabled, |el| el.opacity(skin.disabled))
        .on_click(cx.listener(move |this, _, _, cx| {
            if !disabled {
                apply(&mut this.recap, index, act);
                cx.notify();
            }
        }))
        .child(label)
        .into_any_element()
}

fn main_btn(
    label: &'static str,
    index: usize,
    working: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    div()
        .id(format!("recap-main-{index}"))
        .h(px(skin.btn_h))
        .px(px(skin.main_px))
        .line_height(px(skin.btn_h))
        .rounded(px(skin.btn_radius))
        .flex()
        .flex_shrink_1()
        .min_w_0()
        .max_w(relative(0.7))
        .items_center()
        .gap(px(skin.btn_gap))
        .bg(skin.main_bg)
        .shadow(skin.main_shadow.clone())
        .text_size(px(skin.btn_size))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.main_ink)
        .when(!working, |el| {
            el.cursor_pointer().hover(|s| {
                if skin.default {
                    s.bg(skin.main_hover)
                } else {
                    s.bg(skin.main_bg).shadow(skin.main_hover_shadow.clone())
                }
            })
        })
        .when(working, |el| el.opacity(skin.disabled))
        .on_click(cx.listener(move |this, _, _, cx| {
            if !working {
                apply(&mut this.recap, index, Act::Primary);
                cx.notify();
            }
        }))
        .when(working, |el| {
            el.child(
                div()
                    .size(px(11.))
                    .rounded_full()
                    .border(px(1.5))
                    .border_color(skin.main_ink)
                    .with_animation(
                        format!("recap-spin-{index}"),
                        Animation::new(Duration::from_millis(700)).repeat(),
                        move |s, d| {
                            let spin = (d * std::f32::consts::TAU).sin().abs();
                            s.opacity(0.35 + 0.65 * spin)
                        },
                    ),
            )
        })
        .child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .line_height(px(skin.btn_h))
                .child(label),
        )
        .into_any_element()
}

fn apply(state: &mut RecapState, index: usize, act: Act) {
    let event = &EVENTS[index];
    match act {
        Act::Review => {}
        Act::Primary => {
            state.phases[index] = CardPhase::Working;
            state.working = Some(index);
            state.working_ms = if event.kind == Kind::Failed {
                1400
            } else {
                900
            };
        }
        Act::Undo => {
            state.phases[index] = if event.kind == Kind::Done {
                CardPhase::Undone
            } else {
                CardPhase::Open
            };
            if state.working == Some(index) {
                state.working = None;
            }
        }
        Act::Redo => state.phases[index] = CardPhase::Open,
    }
}
