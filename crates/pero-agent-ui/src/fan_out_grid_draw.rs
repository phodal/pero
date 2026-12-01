//! Clean and Default chrome for the fan-out grid.
//!
//! The bar, legend, tooltip, and icons follow the two stylesheets.
//! Path paint adds `bounds.origin`. Curves go through `cubic_bezier_to`.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::fan_out_grid::{
    dollars, dur, grouped, FanOutGridState, Plan, Snap, CELL, DONE, FAILED, GAP, LEGEND, RETRYING,
    RUNNING, TASKS,
};
use super::gallery::Gallery;

const RESULTS: [&str; 6] = [
    "Series B · 214 people · CTO found",
    "Seed · 18 people · founder email found",
    "Public · 3,400 people · VP Eng found",
    "Series A · 62 people · Head of Data found",
    "Bootstrapped · 9 people · CEO found",
    "Series C · 540 people · CIO found",
];
const ERRORS: [&str; 4] = [
    "Rate limited by the enrichment API (429)",
    "The website blocked the crawler",
    "No company found for this domain",
    "Timed out after 30s",
];

#[derive(Clone, Copy)]
pub(super) struct Tone {
    pub(super) bg: u32,
    pub(super) edge: u32,
    pub(super) ink: u32,
}

pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) strong: u32,
    pub(super) ink: u32,
    pub(super) text: u32,
    pub(super) muted: u32,
    pub(super) fill: u32,
    pub(super) accent: u32,
    pub(super) pin: u32,
    pub(super) shine: u32,
    pub(super) tray: u32,
    pub(super) card: u32,
    pub(super) panel_r: f32,
    pub(super) tray_r: f32,
    pub(super) tray_pad: f32,
    pub(super) root: f32,
    pub(super) title: FontWeight,
    pub(super) sum_w: FontWeight,
    pub(super) job: f32,
    pub(super) sum_size: f32,
    pub(super) sum_lh: f32,
    pub(super) cell_r: f32,
    pub(super) edge: f32,
    pub(super) hot_edge: f32,
    pub(super) dim: f32,
    pub(super) shine_o: f32,
    pub(super) pad_x: f32,
    pub(super) pad_t: f32,
    pub(super) pad_b: f32,
    pub(super) ease: fn(f32) -> f32,
    pub(super) tones: [Tone; 5],
}

fn phase_name(phase: u8) -> &'static str {
    match phase {
        RUNNING => "Running",
        RETRYING => "Retrying",
        DONE => "Done",
        FAILED => "Failed",
        _ => "Queued",
    }
}

fn phase_word(phase: u8) -> &'static str {
    match phase {
        RUNNING => "running",
        RETRYING => "retrying",
        DONE => "done",
        FAILED => "failed",
        _ => "queued",
    }
}

pub(super) fn skin(clean: bool) -> Skin {
    if clean {
        Skin {
            clean: true,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            fill: 0x0000000f,
            accent: 0x0060e2c3,
            pin: 0x0060e259,
            shine: 0xffffffd9,
            tray: 0x00000000,
            card: 0xffffffff,
            panel_r: 10.,
            tray_r: 0.,
            tray_pad: 0.,
            root: 13.,
            title: FontWeight::MEDIUM,
            sum_w: FontWeight::MEDIUM,
            job: 13.,
            sum_size: 12.,
            sum_lh: 16.,
            cell_r: 3.,
            edge: 0.5,
            hot_edge: 1.,
            dim: 0.18,
            shine_o: 0.75,
            pad_x: 16.,
            pad_t: 16.,
            pad_b: 14.,
            ease: ease_clean,
            tones: [
                Tone {
                    bg: 0x00000009,
                    edge: 0x00000012,
                    ink: 0x00000073,
                },
                Tone {
                    bg: 0x0060e21f,
                    edge: 0x0060e25c,
                    ink: 0x0070d6ff,
                },
                Tone {
                    bg: 0xff9c0030,
                    edge: 0xf28a2e73,
                    ink: 0xb25e00ff,
                },
                Tone {
                    bg: 0x5fc88a33,
                    edge: 0x5fc88a61,
                    ink: 0x007d2ee0,
                },
                Tone {
                    bg: 0xf52b002e,
                    edge: 0xf044387a,
                    ink: 0xd72400da,
                },
            ],
        }
    } else {
        Skin {
            clean: false,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            fill: 0x0000000d,
            accent: 0x4fb0feff,
            pin: 0x17171738,
            shine: 0xffffffe6,
            tray: 0xf0f0f0ff,
            card: 0xffffffff,
            panel_r: 16.,
            tray_r: 20.,
            tray_pad: 4.,
            root: 14.,
            title: FontWeight::SEMIBOLD,
            sum_w: FontWeight::SEMIBOLD,
            job: 13.,
            sum_size: 13.,
            sum_lh: 18.,
            cell_r: 3.5,
            edge: 1.,
            hot_edge: 1.5,
            dim: 0.2,
            shine_o: 0.8,
            pad_x: 18.,
            pad_t: 18.,
            pad_b: 18.,
            ease: ease_soft,
            tones: [
                Tone {
                    bg: 0xf3f3f3ff,
                    edge: 0xe6e6e6ff,
                    ink: 0x8a8a8aff,
                },
                Tone {
                    bg: 0xe3f3ffff,
                    edge: 0xa9d9ffff,
                    ink: 0x0190feff,
                },
                Tone {
                    bg: 0xffecd6ff,
                    edge: 0xffb35cff,
                    ink: 0xb25e00ff,
                },
                Tone {
                    bg: 0xddf2e6ff,
                    edge: 0x9fd9b7ff,
                    ink: 0x1e8a4fff,
                },
                Tone {
                    bg: 0xfde3dfff,
                    edge: 0xff8a7aff,
                    ink: 0xc4320aff,
                },
            ],
        }
    }
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = t.clamp(0., 1.);
    let mut u = x;
    for _ in 0..6 {
        let v = 1. - u;
        let xt = 3. * v * v * u * x1 + 3. * v * u * u * x2 + u * u * u;
        let dx = 3. * v * v * x1 + 6. * v * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (xt - x) / dx).clamp(0., 1.);
    }
    let v = 1. - u;
    3. * v * v * u * y1 + 3. * v * u * u * y2 + u * u * u
}

fn ease_clean(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

fn ease_soft(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(super) fn ease_std(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

pub(super) fn ease_in_out(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32, inset: bool) -> BoxShadow {
    let mut shadow = BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread));
    if inset {
        shadow = shadow.inset();
    }
    shadow
}

pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000000f, false),
            shade(0., 1., 1., -1., 0x0000001a, false),
            shade(0., 1., 2., 0., 0x0000000d, false),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff, false),
            shade(0., 1., 2., 0., 0x0000000a, false),
        ]
    }
}

fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014, false),
            shade(0., 12., 28., -10., 0x0000002e, false),
            shade(0., 1., 2., 0., 0x0000000d, false),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff, false),
            shade(0., 16., 36., -12., 0x00000038, false),
        ]
    }
}

pub(super) fn bar(skin: &Skin, done: u32, cost: f32, time: &str, finished: bool) -> AnyElement {
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.))
        .gap_y(px(4.))
        .min_w_0();
    if skin.clean {
        row = row.mb(px(16.));
    } else {
        row = row.pt(px(8.)).px(px(12.)).pb(px(12.));
    }
    let mut clock = div()
        .text_size(px(skin.sum_size))
        .line_height(px(skin.sum_lh))
        .font_features(nums())
        .text_color(hue(if finished {
            skin.tones[DONE as usize].ink
        } else {
            skin.muted
        }));
    if !skin.clean && finished {
        clock = clock.font_weight(FontWeight::MEDIUM);
    }
    row.child(mark(hue(skin.accent)))
        .child(
            div()
                .flex_shrink_0()
                .font_weight(skin.title)
                .text_color(hue(skin.strong))
                .whitespace_nowrap()
                .child("Fan-out"),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(px(skin.job))
                .text_color(hue(skin.muted))
                .child("Enrich 240 leads"),
        )
        .child(
            div()
                .ml_auto()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap_x(px(14.))
                .gap_y(px(2.))
                .text_size(px(skin.sum_size))
                .line_height(px(skin.sum_lh))
                .text_color(hue(skin.muted))
                .font_features(nums())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .font_weight(skin.sum_w)
                                .text_color(hue(skin.ink))
                                .child(grouped(done)),
                        )
                        .child(format!(" / {}", grouped(TASKS as u32))),
                )
                .child(
                    div()
                        .font_weight(skin.sum_w)
                        .text_color(hue(skin.ink))
                        .child(dollars(cost)),
                )
                .child(clock.child(time.to_string())),
        )
        .into_any_element()
}

pub(super) fn foot(
    state: &FanOutGridState,
    skin: &Skin,
    counts: &[u32; 5],
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut keys = Vec::new();
    for phase in LEGEND {
        let count = counts[phase as usize];
        if count == 0 && phase != DONE {
            continue;
        }
        keys.push(key_el(state, skin, phase, count, cx));
    }
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .min_w_0();
    if skin.clean {
        row = row.child(
            div()
                .flex()
                .flex_wrap()
                .ml(px(-6.))
                .mr(px(-6.))
                .mt(px(-3.))
                .mb(px(-3.))
                .gap_x(px(2.))
                .children(keys),
        );
    } else {
        row = row
            .pt(px(8.))
            .pr(px(6.))
            .pb(px(4.))
            .pl(px(8.))
            .child(div().flex().flex_wrap().gap_x(px(2.)).children(keys));
    }
    if counts[FAILED as usize] > 0 {
        row = row.child(retry_el(state, skin, cx));
    }
    row.into_any_element()
}

fn key_el(
    state: &FanOutGridState,
    skin: &Skin,
    phase: u8,
    count: u32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let tone = skin.tones[phase as usize];
    let pressed = state.filter == Some(phase);
    let off = state.filter.is_some_and(|filter| filter != phase);
    let label_color = if pressed { skin.ink } else { skin.muted };
    let mut key = div()
        .id(format!("fog-key-{}", phase_word(phase)))
        .h(px(if skin.clean { 24. } else { 28. }))
        .px(px(if skin.clean { 6. } else { 9. }))
        .flex()
        .items_center()
        .gap(px(if skin.clean { 6. } else { 7. }))
        .rounded(px(if skin.clean { 6. } else { 999. }))
        .text_size(px(if skin.clean { 12. } else { 13. }))
        .line_height(px(if skin.clean { 16. } else { 18. }))
        .text_color(hue(label_color))
        .cursor_pointer()
        .opacity(if off {
            if skin.clean {
                0.45
            } else {
                0.5
            }
        } else {
            1.
        });
    if pressed {
        key = if skin.clean {
            key.bg(hue(skin.fill)).text_color(hue(skin.ink))
        } else {
            key.bg(hue(skin.card))
                .text_color(hue(skin.ink))
                .shadow(card_shadow(false))
        };
    } else {
        let fill = skin.fill;
        let ink = skin.ink;
        key = key.hover(move |style| style.bg(hue(fill)).text_color(hue(ink)));
    }
    key.on_click(cx.listener(move |g, _, _, cx| {
        g.fan_out_grid.pick_filter(phase);
        cx.notify();
    }))
    .child(swatch(skin, tone))
    .child(
        div()
            .font_features(nums())
            .font_weight(if skin.clean {
                FontWeight::NORMAL
            } else {
                FontWeight::SEMIBOLD
            })
            .text_color(hue(skin.ink))
            .child(grouped(count)),
    )
    .child(" ")
    .child(phase_word(phase))
    .into_any_element()
}

fn swatch(skin: &Skin, tone: Tone) -> AnyElement {
    let side = if skin.clean { 8. } else { 9. };
    div()
        .size(px(side))
        .flex_shrink_0()
        .rounded(px(if skin.clean { 2.5 } else { 3. }))
        .bg(hue(tone.bg))
        .shadow(vec![shade(
            0.,
            0.,
            0.,
            if skin.clean { 0.5 } else { 1. },
            tone.edge,
            true,
        )])
        .into_any_element()
}

fn retry_el(state: &FanOutGridState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let ink = skin.tones[FAILED as usize].ink;
    let failed_bg = skin.tones[FAILED as usize].bg;
    let wave = state.fail_wave;
    let ease = skin.ease;
    let rest = if skin.clean { -3. } else { 0. };
    let mut btn = div()
        .id("fog-retry")
        .ml_auto()
        .flex_shrink_0()
        .flex()
        .items_center()
        .cursor_pointer()
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(ink));
    btn = if skin.clean {
        btn.h(px(24.))
            .px(px(6.))
            .mr(px(-6.))
            .mb(px(-3.))
            .gap(px(5.))
            .rounded(px(6.))
            .text_size(px(12.))
            .hover(move |style| style.bg(hue(failed_bg)))
            .child(glyph(1, 13., hue(ink)))
    } else {
        btn.h(px(30.))
            .pl(px(10.))
            .pr(px(12.))
            .gap(px(6.))
            .rounded(px(999.))
            .text_size(px(13.))
            .bg(hue(skin.card))
            .shadow(card_shadow(false))
            .hover(|style| style.shadow(pop_shadow(false)))
            .child(glyph(1, 14., hue(ink)))
    };
    btn.child("Retry failed")
        .on_click(cx.listener(|g, _, _, cx| {
            g.fan_out_grid.retry_failed();
            cx.notify();
        }))
        .with_animation(
            format!("fog-retry-in-{wave}"),
            Animation::new(Duration::from_millis(260)),
            move |el, t| {
                let u = ease(t.min(1.));
                el.opacity(u.max(0.001)).mt(px(rest + 2. * (1. - u)))
            },
        )
        .into_any_element()
}

pub(super) fn tip_el(
    state: &FanOutGridState,
    skin: &Skin,
    plan: &Plan,
    snap: Snap,
    index: usize,
    cols: usize,
    col_gap: f32,
    panel_w: f32,
) -> AnyElement {
    let tone = skin.tones[snap.phase as usize];
    let meta = meta_line(plan, snap, state.clock);
    let body = if snap.error && (snap.phase == FAILED || snap.phase == RETRYING) {
        Some(ERRORS[plan.error as usize])
    } else if snap.result && snap.phase == DONE {
        Some(RESULTS[plan.result as usize])
    } else {
        None
    };
    let max_w: f32 = if skin.clean { 280. } else { 290. };
    let pad_x = if skin.clean { 12. } else { 14. };
    let pad_t = if skin.clean { 9. } else { 10. };
    let pad_b = if skin.clean { 10. } else { 11. };
    let char_w = if skin.clean { 6.4 } else { 6.7 };
    let inner = plan
        .label
        .chars()
        .count()
        .max(meta.chars().count())
        .max(body.map(|text| text.chars().count()).unwrap_or(0)) as f32
        * char_w
        + pad_x * 2.;
    let tip_w = inner.clamp(148., max_w.min(panel_w - 16.));
    let text_w = (tip_w - pad_x * 2.).max(40.);
    let meta_lh = if skin.clean { 16. } else { 18. };
    let body_lh = if skin.clean { 18. } else { 19. };
    let meta_lines = wraps(&meta, text_w, char_w * 0.95, 3);
    let body_lines = body.map(|text| wraps(text, text_w, char_w, 4)).unwrap_or(0);
    let mut tip_h = pad_t + pad_b + 20.;
    tip_h += 3. + meta_lines as f32 * meta_lh;
    if body_lines > 0 {
        tip_h += 3. + body_lines as f32 * body_lh;
    }
    let col = index % cols;
    let row = index / cols;
    let center = skin.pad_x + col as f32 * (CELL + col_gap) + CELL * 0.5;
    let top = skin.pad_t + row as f32 * (CELL + GAP);
    let bottom = top + CELL;
    let below = top - tip_h - 10. < 4.;
    let tip_top = if below {
        bottom + 10.
    } else {
        top - tip_h - 10.
    };
    let tip_left = (center - tip_w * 0.5).clamp(8., (panel_w - tip_w - 8.).max(8.));
    let origin = ((center - tip_left) / tip_w).clamp(0., 1.);
    let ease = skin.ease;
    let mut card = div()
        .absolute()
        .w(px(tip_w))
        .rounded(px(if skin.clean { 10. } else { 14. }))
        .bg(hue(skin.card))
        .shadow(pop_shadow(skin.clean))
        .pt(px(pad_t))
        .px(px(pad_x))
        .pb(px(pad_b))
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(tip_head(skin, plan, snap.phase, tone))
        .child(
            div()
                .text_size(px(if skin.clean { 12. } else { 12.5 }))
                .line_height(px(meta_lh))
                .text_color(hue(skin.muted))
                .font_features(nums())
                .whitespace_normal()
                .child(meta),
        );
    if let Some(text) = body {
        let color = if snap.phase == DONE {
            skin.text
        } else {
            tone.ink
        };
        card = card.child(
            div()
                .text_size(px(if skin.clean { 12.5 } else { 13. }))
                .line_height(px(body_lh))
                .text_color(hue(color))
                .whitespace_normal()
                .child(text.to_string()),
        );
    }
    card.with_animation(
        format!("fog-tip-{}-{}", state.loop_n, index),
        Animation::new(Duration::from_millis(160)),
        move |el, t| {
            let u = ease(t.min(1.));
            let w = tip_w * (0.97 + 0.03 * u);
            let left = tip_left + (tip_w - w) * origin;
            el.left(px(left))
                .top(px(tip_top + 3. * (1. - u)))
                .w(px(w))
                .opacity(u.max(0.001))
        },
    )
    .into_any_element()
}

fn wraps(text: &str, width: f32, char_w: f32, cap: usize) -> usize {
    let per = (width / char_w).floor().max(1.) as usize;
    text.chars().count().div_ceil(per).clamp(1, cap)
}

fn tip_head(skin: &Skin, plan: &Plan, phase: u8, tone: Tone) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap(px(8.))
        .min_w_0()
        .child(
            div()
                .min_w_0()
                .flex_1()
                .font_weight(if skin.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(hue(skin.ink))
                .whitespace_normal()
                .child(plan.label.clone()),
        )
        .child(
            div()
                .ml_auto()
                .flex_shrink_0()
                .mt(px(if skin.clean { 1. } else { 0. }))
                .h(px(if skin.clean { 18. } else { 20. }))
                .px(px(if skin.clean { 6. } else { 8. }))
                .rounded(px(if skin.clean { 4. } else { 999. }))
                .bg(hue(tone.bg))
                .text_size(px(if skin.clean { 11. } else { 12. }))
                .line_height(px(if skin.clean { 18. } else { 20. }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(tone.ink))
                .child(phase_name(phase)),
        )
        .into_any_element()
}

fn meta_line(_plan: &Plan, snap: Snap, now: f32) -> String {
    let mut parts = Vec::new();
    if let Some(worker) = snap.worker {
        parts.push(format!("Researcher {}", worker + 1));
    }
    if let Some(start) = snap.start {
        let end = snap.end.unwrap_or(now.max(start));
        parts.push(dur(end - start));
    }
    if snap.has_cost && snap.cost != 0. {
        parts.push(dollars(snap.cost));
    }
    if snap.attempts > 1 {
        parts.push(format!("{} attempts", grouped(u32::from(snap.attempts))));
    }
    if parts.is_empty() {
        "Waiting for a worker".into()
    } else {
        parts.join(" · ")
    }
}

fn mark(color: Hsla) -> AnyElement {
    glyph(0, 16., color)
}

fn glyph(kind: u8, size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            if kind == 0 {
                paint_mark(bounds, color, window);
            } else {
                paint_retry(bounds, color, window);
            }
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn paint_mark(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let map = mapper(bounds, 16.);
    let mut dot = PathBuilder::fill();
    circle(&mut dot, 3., 8., 1.9, &map);
    paint(dot, color, window);
    for (y, alpha) in [(1.6, 0.9), (6.2, 0.6), (10.8, 0.3)] {
        let mut block = PathBuilder::fill();
        round_rect(&mut block, 10.2, y, 3.6, 3.6, 1., &map);
        paint(block, color.opacity(alpha), window);
    }
    let mut wire = stroke(1.1 * map.s);
    wire.move_to(map.at(4.9, 8.));
    wire.line_to(map.at(7., 8.));
    wire.cubic_bezier_to(map.at(8., 7.1), map.at(7.6, 8.), map.at(7.9, 7.7));
    wire.line_to(map.at(8.4, 4.7));
    wire.cubic_bezier_to(map.at(9.4, 3.8), map.at(8.5, 4.1), map.at(8.8, 3.8));
    wire.line_to(map.at(10., 3.8));
    wire.move_to(map.at(4.9, 8.));
    wire.line_to(map.at(10., 8.));
    wire.move_to(map.at(4.9, 8.));
    wire.line_to(map.at(7., 8.));
    wire.cubic_bezier_to(map.at(8., 8.9), map.at(7.6, 8.), map.at(7.9, 8.3));
    wire.line_to(map.at(8.4, 11.3));
    wire.cubic_bezier_to(map.at(9.4, 12.2), map.at(8.5, 11.9), map.at(8.8, 12.2));
    wire.line_to(map.at(10., 12.2));
    paint(wire, color, window);
}

fn paint_retry(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let map = mapper(bounds, 24.);
    let mut path = stroke(1.8 * map.s);
    path.move_to(map.at(20.0092, 2.));
    path.line_to(map.at(20.0092, 5.13219));
    path.cubic_bezier_to(
        map.at(19.4537, 5.33333),
        map.at(20.0092, 5.42605),
        map.at(19.6418, 5.55908),
    );
    path.cubic_bezier_to(
        map.at(12., 2.),
        map.at(17.6226, 3.2875),
        map.at(14.9617, 2.),
    );
    path.cubic_bezier_to(map.at(2., 12.), map.at(6.47715, 2.), map.at(2., 6.47715));
    path.cubic_bezier_to(map.at(12., 22.), map.at(2., 17.5228), map.at(6.47715, 22.));
    path.cubic_bezier_to(map.at(22., 12.), map.at(17.5228, 22.), map.at(22., 17.5228));
    paint(path, color, window);
}

struct Map {
    ox: f32,
    oy: f32,
    s: f32,
}

impl Map {
    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        point(px(self.ox + x * self.s), px(self.oy + y * self.s))
    }
}

fn mapper(bounds: Bounds<Pixels>, view_box: f32) -> Map {
    Map {
        ox: bounds.origin.x.as_f32(),
        oy: bounds.origin.y.as_f32(),
        s: bounds.size.width.as_f32() / view_box,
    }
}

fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, map: &Map) {
    let k = r * 0.552_284_8;
    path.move_to(map.at(cx + r, cy));
    path.cubic_bezier_to(
        map.at(cx, cy + r),
        map.at(cx + r, cy + k),
        map.at(cx + k, cy + r),
    );
    path.cubic_bezier_to(
        map.at(cx - r, cy),
        map.at(cx - k, cy + r),
        map.at(cx - r, cy + k),
    );
    path.cubic_bezier_to(
        map.at(cx, cy - r),
        map.at(cx - r, cy - k),
        map.at(cx - k, cy - r),
    );
    path.cubic_bezier_to(
        map.at(cx + r, cy),
        map.at(cx + k, cy - r),
        map.at(cx + r, cy - k),
    );
    path.close();
}

fn round_rect(path: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32, map: &Map) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    path.move_to(map.at(x + r, y));
    path.line_to(map.at(x + w - r, y));
    path.cubic_bezier_to(
        map.at(x + w, y + r),
        map.at(x + w - r + k, y),
        map.at(x + w, y + r - k),
    );
    path.line_to(map.at(x + w, y + h - r));
    path.cubic_bezier_to(
        map.at(x + w - r, y + h),
        map.at(x + w, y + h - r + k),
        map.at(x + w - r + k, y + h),
    );
    path.line_to(map.at(x + r, y + h));
    path.cubic_bezier_to(
        map.at(x, y + h - r),
        map.at(x + r - k, y + h),
        map.at(x, y + h - r + k),
    );
    path.line_to(map.at(x, y + r));
    path.cubic_bezier_to(map.at(x + r, y), map.at(x, y + r - k), map.at(x + r - k, y));
    path.close();
}

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
