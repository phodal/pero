//! Plan vs Actual card. Clean and Default share this light layout.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::plan_vs_actual::{
    at, bar_end, ease_pvac, fade, fmt_ms, glow_pulse, money, on_white, popped, span_w, step_index,
    tag_left, tag_of, tag_width, text_px, verdict, verdict_state, PlanVsActualState, Present, Row,
    Scene, Status, Tag, ACCENT, ACTUAL_BG, ACTUAL_EDGE, ACTUAL_MARK, AXIS, BAR_H, BAR_Y, BODY,
    CARD, COL_GAP, EARLY_BG, EARLY_EDGE, EARLY_FILL, EARLY_INK, END_PAD, FAINT, FOOT_H, FORE_BG,
    FORE_EDGE, GAP_H, GAP_Y, GHOST_C, GRID, HOVER, INK, LATE_BG, LINE, LINE_H, LINK_C, MUTED, N,
    NAME_W, NOW_C, NOW_H, OVER, OVER_BG, OVER_EDGE, OVER_INK, PAD, ROW_H, STEPS, STRONG, SUBTLE,
    TEXT, TICK_H, TRACK, TRACK_X, WIDTH,
};

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}
fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
fn card_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x0000_000f)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000_001a)).blur_radius(px(1.)).spread_radius(px(-1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000_000d)).blur_radius(px(2.)),
    ]
}
fn inset_line(spread: f32, color: u32) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread)).inset()]
}
pub(crate) fn plan_vs_actual_view(
    state: &PlanVsActualState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let _ = look;
    let present = state.present();
    let mut rows = Vec::with_capacity(N);
    for i in 0..N {
        rows.push(row_el(state, &present, i, cx));
    }
    div()
        .id("plan-vs-actual")
        .w(px(WIDTH))
        .rounded(px(12.))
        .bg(hue(CARD))
        .shadow(card_shadow())
        .font_family("Inter")
        .text_size(px(13.))
        .text_color(hue(TEXT))
        .cursor_pointer()
        .on_click(cx.listener(|g, _, _, cx| {
            g.plan_vs_actual.pause();
            cx.notify();
        }))
        .child(head(&present.scene, state))
        .child(
            div()
                .relative()
                .h(px(BODY))
                .child(back_layer(state, &present))
                .child(axis_el())
                .children(rows)
                .child(link_layer(state, &present))
                .child(div().h(px(GAP_Y)))
                .child(foot()),
        )
        .into_any_element()
}

fn head(scene: &Scene, state: &PlanVsActualState) -> AnyElement {
    let time_color = state.time_ink();
    let cost_color = state.cost_ink();
    let live = fmt_ms(if scene.done { scene.eta } else { state.now() });
    div()
        .pt(px(12.))
        .pr(px(14.))
        .pb(px(12.))
        .pl(px(16.))
        .flex()
        .items_center()
        .gap(px(8.))
        .border_b(px(0.5))
        .border_color(hue(LINE))
        .child(mark(hue(ACCENT)))
        .child(
            div()
                .flex_initial()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(STRONG))
                .line_height(px(20.))
                .child("Plan vs actual"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(hue(MUTED))
                .line_height(px(20.))
                .child("Ship the pricing page"),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(14.))
                .mr(px(4.))
                .child(stat("Time", &live, &format!(" / {}", fmt_ms(scene.planned)), time_color))
                .child(stat("Cost", &money(scene.spent), &format!(" / {}", money(scene.budget)), cost_color)),
        )
        .child(verdict_el(scene))
        .into_any_element()
}

fn stat(label: &str, value: &str, rest: &str, color: u32) -> AnyElement {
    div()
        .flex()
        .items_baseline()
        .gap(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .font_features(nums())
        .whitespace_nowrap()
        .child(div().text_color(hue(MUTED)).line_height(px(16.)).child(label.to_string()))
        .child(
            div()
                .flex()
                .items_baseline()
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(color))
                .line_height(px(16.))
                .child(value.to_string())
                .child(
                    div()
                        .font_weight(FontWeight::NORMAL)
                        .text_color(hue(MUTED))
                        .line_height(px(16.))
                        .child(rest.to_string()),
                ),
        )
        .into_any_element()
}

fn verdict_el(scene: &Scene) -> AnyElement {
    let (bg, fg) = match verdict_state(scene) {
        "late" => (OVER_BG, OVER_INK),
        "early" => (EARLY_FILL, EARLY_INK),
        _ => (SUBTLE, TEXT),
    };
    div()
        .flex_none()
        .h(px(22.))
        .min_w(px(92.))
        .px(px(8.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(bg))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(22.))
        .text_color(hue(fg))
        .font_features(nums())
        .whitespace_nowrap()
        .child(verdict(scene))
        .into_any_element()
}

fn axis_el() -> AnyElement {
    div()
        .h(px(AXIS))
        .pl(px(PAD))
        .flex()
        .items_center()
        .border_b(px(0.5))
        .border_color(hue(LINE))
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(AXIS))
        .text_color(hue(MUTED))
        .child("STEP")
        .into_any_element()
}

fn row_el(state: &PlanVsActualState, present: &Present, i: usize, cx: &mut Context<Gallery>) -> AnyElement {
    let row = present.scene.rows[i];
    let hot = state.focus == Some(i);
    let opacity = state.shade(i);
    let mut el = div()
        .id(format!("pva-row-{i}"))
        .h(px(ROW_H))
        .pl(px(PAD))
        .pr(px(END_PAD))
        .flex()
        .items_center()
        .opacity(opacity)
        .cursor_pointer();
    if hot {
        el = el.bg(hue(HOVER));
    }
    el = el
        .child(name_el(state, i, row.status))
        .child(track_el(state, present, i, &row, hot))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.plan_vs_actual.point(i, *on);
            cx.notify();
        }))
        .on_click(cx.listener(|g, _, _, cx| {
            g.plan_vs_actual.pause();
            cx.notify();
        }));
    el.into_any_element()
}

fn name_el(state: &PlanVsActualState, i: usize, status: Status) -> AnyElement {
    let color = match status {
        Status::Waiting => FAINT,
        Status::Running => ACCENT,
        Status::Done => MUTED,
    };
    let label = if status == Status::Waiting { TEXT } else { INK };
    let pop = popped(state.motion - state.pop_at[i], 240.);
    div()
        .w(px(NAME_W))
        .h(px(ROW_H))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .w(px(16.))
                .h(px(ROW_H))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(state_icon(status, (state.motion / 900.).rem_euclid(1.) * TAU, pop, hue(color))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h(px(ROW_H))
                .flex()
                .items_center()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(13.))
                .line_height(px(ROW_H))
                .text_color(hue(label))
                .child(STEPS[i].title),
        )
        .into_any_element()
}

fn track_el(state: &PlanVsActualState, present: &Present, i: usize, row: &Row, hot: bool) -> AnyElement {
    let range = present.range;
    let now = state.now();
    let mut kids: Vec<AnyElement> = Vec::new();
    let end = bar_end(row, now);
    if row.status == Status::Waiting {
        let op = fade(state.motion - state.wait_at[i], 320.);
        kids.push(bar(at(range, row.as_), span_w(row.as_, row.ae, range), FORE_BG, FORE_EDGE, 0.5, false, None, op));
    } else {
        if row.status == Status::Running && !row.over {
            kids.push(bar(at(range, now), span_w(now, row.ae, range), FORE_BG, FORE_EDGE, 0.5, true, None, 1.));
        }
        let edge = if hot { (ACTUAL_MARK, 1.) } else { (ACTUAL_EDGE, 0.5) };
        let glow = (row.status == Status::Running && !row.over).then(|| glow_pulse(state.motion));
        kids.push(bar(at(range, row.as_), span_w(row.as_, end, range), ACTUAL_BG, edge.0, edge.1, false, glow, 1.));
        if row.over {
            let op = fade(state.motion - state.over_at[i], 200.);
            let glow = (row.status == Status::Running).then(|| glow_pulse(state.motion));
            kids.push(bar(
                at(range, row.as_ + STEPS[i].plan),
                span_w(row.as_ + STEPS[i].plan, end, range),
                on_white(OVER_BG),
                OVER_EDGE,
                0.5,
                true,
                glow,
                op,
            ));
        }
    }
    kids.push(ghost(at(range, row.ps), span_w(row.ps, row.pe, range)));
    let tag = tag_of(i, row, hot);
    let width = tag_width(&tag);
    let left = tag_left(row.as_.min(row.ps), row.ae.max(row.pe), width, range);
    let diff_pop = popped(state.motion - state.diff_at[i], 220.);
    let cost_pop = popped(state.motion - state.focus_at, 180.);
    kids.push(tag_el(&tag, left, width, hot, diff_pop, cost_pop));
    div().ml(px(COL_GAP)).flex_1().h(px(ROW_H)).relative().children(kids).into_any_element()
}

fn bar(x: f32, w: f32, fill: u32, edge: u32, spread: f32, square_left: bool, glow: Option<f32>, opacity: f32) -> AnyElement {
    let mut el = div()
        .absolute()
        .left(px(x))
        .top(px(BAR_Y))
        .w(px(w))
        .h(px(BAR_H))
        .rounded(px(4.))
        .overflow_hidden()
        .bg(hue(fill))
        .shadow(inset_line(spread, edge))
        .opacity(opacity.max(0.001));
    if square_left {
        el = el.rounded_tl(px(0.)).rounded_bl(px(0.));
    }
    if let Some(pulse) = glow {
        let color = hue(edge);
        let clear = Hsla { a: 0., ..color };
        el = el.child(
            div()
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .w(px(28_f32.min(w)))
                .bg(linear_gradient(
                    90.,
                    LinearColorStop { color: clear, percentage: 0. },
                    LinearColorStop { color, percentage: 1. },
                ))
                .opacity(pulse),
        );
    }
    el.into_any_element()
}

fn tag_el(tag: &Tag, left: f32, width: f32, hot: bool, diff_pop: f32, cost_pop: f32) -> AnyElement {
    let mut el = div()
        .absolute()
        .left(px(left))
        .top(px((ROW_H - 18.) / 2.))
        .h(px(18.))
        .w(px(width))
        .px(px(4.))
        .rounded(px(4.))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(12.))
        .line_height(px(18.))
        .font_features(nums())
        .whitespace_nowrap()
        .text_color(hue(if tag.waiting { FAINT } else { TEXT }));
    if !hot {
        el = el.bg(hue(CARD));
    }
    if tag.waiting {
        el = el.child(div().line_height(px(18.)).child(tag.time.clone()));
    } else {
        el = el.child(div().line_height(px(18.)).text_color(hue(INK)).child(tag.time.clone()));
        if let Some(diff) = &tag.diff {
            let h = 16. * (0.85 + 0.15 * diff_pop);
            let (bg, fg) = if tag.late { (OVER_BG, OVER_INK) } else { (EARLY_FILL, EARLY_INK) };
            el = el.child(
                div()
                    .h(px(h))
                    .px(px(4.))
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .bg(hue(bg))
                    .text_color(hue(fg))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px(h))
                    .opacity(diff_pop.max(0.001))
                    .child(diff.clone()),
            );
        }
        if let Some(cost) = &tag.cost {
            let size = 12. * (0.85 + 0.15 * cost_pop);
            el = el.child(
                div()
                    .flex()
                    .items_center()
                    .h(px(18.))
                    .text_size(px(size))
                    .line_height(px(18.))
                    .text_color(hue(TEXT))
                    .opacity(cost_pop.max(0.001))
                    .child(div().text_color(hue(FAINT)).mr(px(5.)).line_height(px(18.)).child("·"))
                    .child(div().line_height(px(18.)).child(cost.clone())),
            );
        }
    }
    el.into_any_element()
}

fn back_layer(state: &PlanVsActualState, present: &Present) -> AnyElement {
    let mut kids: Vec<AnyElement> = Vec::new();
    for i in 0..8 {
        let v = 30_000. * (i as f32 + 1.);
        if !state.tick_on[i] || v >= present.scene.range {
            continue;
        }
        let label = fmt_ms(v);
        let x = at(present.range, v);
        let flip = at(present.scene.range, v) + 6. + label.chars().count() as f32 * 7. > TRACK;
        let mut tick = div()
            .absolute()
            .left(px(x))
            .top_0()
            .w(px(0.5))
            .h(px(TICK_H))
            .bg(hue(GRID))
            .opacity(fade(state.motion - state.tick_at[i], 420.));
        let mut text = div()
            .absolute()
            .top(px(7.))
            .h(px(16.))
            .line_height(px(16.))
            .text_size(px(12.))
            .text_color(hue(MUTED))
            .font_features(nums())
            .whitespace_nowrap()
            .child(label);
        text = if flip { text.right(px(6.)) } else { text.left(px(6.)) };
        tick = tick.child(text);
        kids.push(tick.into_any_element());
    }
    if state.gap_on {
        let h = present.scene.eta - present.scene.planned;
        let (a, b) = if present.eta_line < present.scene.planned {
            (present.eta_line, present.scene.planned)
        } else {
            (present.scene.planned, present.eta_line)
        };
        kids.push(
            div()
                .absolute()
                .left(px(at(present.range, a)))
                .top(px(AXIS))
                .w(px((at(present.range, b) - at(present.range, a)).max(0.)))
                .h(px(GAP_H))
                .bg(hue(if h > 0. { LATE_BG } else { EARLY_BG }))
                .opacity(fade(state.motion - state.gap_at, 300.))
                .into_any_element(),
        );
    }
    let hidden = (present.scene.eta - present.scene.planned).abs() < OVER;
    let early = present.scene.eta < present.scene.planned;
    kids.push(finish_plan(present, hidden, early));
    if !hidden {
        kids.push(finish_eta(present, early));
    }
    if !present.scene.done {
        let x = at(present.range, state.now());
        kids.push(
            div()
                .absolute()
                .left(px(x))
                .top(px(AXIS))
                .w(px(1.))
                .h(px(NOW_H))
                .bg(hue(NOW_C))
                .into_any_element(),
        );
        kids.push(
            div()
                .absolute()
                .left(px(x - 2.))
                .top(px(AXIS - 2.5))
                .size(px(5.))
                .rounded(px(2.5))
                .bg(hue(ACCENT))
                .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(CARD)).spread_radius(px(3.))])
                .into_any_element(),
        );
    }
    div().absolute().left(px(TRACK_X)).top_0().w(px(TRACK)).h(px(BODY)).children(kids).into_any_element()
}

fn finish_plan(present: &Present, hidden: bool, early: bool) -> AnyElement {
    let x = at(present.range, present.scene.planned);
    let text = format!("Plan {}", fmt_ms(present.scene.planned));
    let width = text_px(&text) + 12.;
    let left = if hidden {
        (x - width / 2.).clamp(0., (TRACK - width).max(0.))
    } else if early {
        (x - 1.).clamp(0., (TRACK - width).max(0.))
    } else {
        (x - width + 1.).clamp(0., (TRACK - width).max(0.))
    };
    div()
        .absolute()
        .left(px(x))
        .top(px(AXIS))
        .w(px(1.))
        .h(px(LINE_H))
        .child(v_dash(LINE_H, hue(GHOST_C)))
        .child(finish_chip(&text, left - x, width, SUBTLE, TEXT, hidden, early, true))
        .into_any_element()
}

fn finish_eta(present: &Present, early: bool) -> AnyElement {
    let x = at(present.range, present.eta_line);
    let text = format!("{} {}", if present.scene.done { "Done" } else { "ETA" }, fmt_ms(present.scene.eta));
    let width = text_px(&text) + 12.;
    let left = if early {
        (x - width + 1.).clamp(0., (TRACK - width).max(0.))
    } else {
        (x - 1.).clamp(0., (TRACK - width).max(0.))
    };
    let line = if early { EARLY_EDGE } else { OVER_EDGE };
    let (bg, fg) = if early { (EARLY_FILL, EARLY_INK) } else { (OVER_BG, OVER_INK) };
    div()
        .absolute()
        .left(px(x))
        .top(px(AXIS))
        .w(px(1.))
        .h(px(LINE_H))
        .bg(hue(line))
        .child(finish_chip(&text, left - x, width, bg, fg, false, early, false))
        .into_any_element()
}

fn finish_chip(text: &str, left: f32, width: f32, bg: u32, fg: u32, centered: bool, early: bool, plan: bool) -> AnyElement {
    let mut chip = div()
        .absolute()
        .left(px(left))
        .top(px(LINE_H + 2.))
        .h(px(20.))
        .w(px(width))
        .px(px(6.))
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(bg))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(20.))
        .text_color(hue(fg))
        .font_features(nums())
        .whitespace_nowrap()
        .child(text.to_string());
    if !centered {
        if plan && !early {
            chip = chip.rounded_tr(px(0.));
        } else if plan && early {
            chip = chip.rounded_tl(px(0.));
        } else if !plan && early {
            chip = chip.rounded_tr(px(0.));
        } else {
            chip = chip.rounded_tl(px(0.));
        }
    }
    chip.into_any_element()
}

fn link_layer(state: &PlanVsActualState, present: &Present) -> AnyElement {
    let Some(focus) = state.focus else {
        return div().absolute().into_any_element();
    };
    let reveal = ease_pvac(((state.motion - state.focus_at) / 260.).clamp(0., 1.));
    let mut kids = Vec::new();
    let mut pairs = Vec::new();
    for dep in STEPS[focus].deps {
        pairs.push((step_index(dep), focus));
    }
    for (j, step) in STEPS.iter().enumerate() {
        if step.deps.contains(&STEPS[focus].id) {
            pairs.push((focus, j));
        }
    }
    for (from, to) in pairs {
        let pred = present.scene.rows[from];
        let succ = present.scene.rows[to];
        let a0 = at(present.range, pred.as_);
        let a1 = at(present.range, pred.ae);
        let b0 = at(present.range, pred.ae.max(succ.as_));
        let x0 = (a0 + 3.).max(a1.min(b0 - 12.));
        let full = b0 - x0 + 0.5;
        if full < 2. || to <= from {
            continue;
        }
        let top = AXIS + from as f32 * ROW_H + ROW_H / 2. + BAR_H / 2.;
        let height = (to - from) as f32 * ROW_H - BAR_H / 2.;
        kids.push(
            div()
                .absolute()
                .left(px(x0 - 0.5))
                .top(px(top))
                .w(px((full * reveal).max(0.001)))
                .h(px(height))
                .border_l(px(1.))
                .border_b(px(1.))
                .border_color(hue(LINK_C))
                .rounded_bl(px(5.))
                .opacity(reveal.max(0.001))
                .child(
                    div()
                        .absolute()
                        .left(px(-3.))
                        .top(px(-2.5))
                        .size(px(5.))
                        .rounded(px(1.))
                        .border_1()
                        .border_color(hue(LINK_C))
                        .bg(hue(CARD)),
                )
                .child(
                    div()
                        .absolute()
                        .right(px(-2.5))
                        .bottom(px(-3.))
                        .size(px(5.))
                        .rounded(px(1.))
                        .bg(hue(LINK_C)),
                )
                .into_any_element(),
        );
    }
    div().absolute().left(px(TRACK_X)).top_0().w(px(TRACK)).h(px(BODY)).children(kids).into_any_element()
}

fn foot() -> AnyElement {
    div()
        .h(px(FOOT_H))
        .pl(px(PAD))
        .flex()
        .items_center()
        .gap(px(14.))
        .border_t(px(0.5))
        .border_color(hue(LINE))
        .text_size(px(12.))
        .line_height(px(FOOT_H))
        .text_color(hue(MUTED))
        .child(key("Plan"))
        .child(key_fill(ACTUAL_BG, ACTUAL_EDGE, "Actual"))
        .child(key_fill(OVER_BG, OVER_EDGE, "Over plan"))
        .into_any_element()
}

fn key(label: &str) -> AnyElement {
    div()
        .h(px(FOOT_H))
        .flex()
        .items_center()
        .gap(px(6.))
        .line_height(px(FOOT_H))
        .child(dash_box(14., 8., 2.))
        .child(div().line_height(px(FOOT_H)).child(label.to_string()))
        .into_any_element()
}

fn key_fill(bg: u32, edge: u32, label: &str) -> AnyElement {
    div()
        .h(px(FOOT_H))
        .flex()
        .items_center()
        .gap(px(6.))
        .line_height(px(FOOT_H))
        .child(
            div()
                .w(px(14.))
                .h(px(8.))
                .rounded(px(2.5))
                .bg(hue(bg))
                .shadow(inset_line(0.5, edge)),
        )
        .child(div().line_height(px(FOOT_H)).child(label.to_string()))
        .into_any_element()
}

fn mark(color: Hsla) -> AnyElement {
    div()
        .relative()
        .flex_none()
        .w(px(16.))
        .h(px(16.))
        .child(div().absolute().left(px(1.5)).top(px(2.5)).w(px(7.)).h(px(3.)).rounded(px(1.5)).bg(color))
        .child(div().absolute().left(px(5.)).top(px(6.5)).w(px(8.)).h(px(3.)).rounded(px(1.5)).bg(color).opacity(0.6))
        .child(div().absolute().left(px(8.5)).top(px(10.5)).w(px(6.)).h(px(3.)).rounded(px(1.5)).bg(color).opacity(0.32))
        .into_any_element()
}

fn state_icon(status: Status, phase: f32, pop: f32, color: Hsla) -> AnyElement {
    let size = 14. * (0.85 + 0.15 * pop);
    canvas(move |_, _, _| {}, move |bounds, _, window, _| paint_icon(status, phase, bounds, color, window))
        .w(px(size))
        .h(px(size))
        .flex_none()
        .opacity(pop.max(0.001))
        .into_any_element()
}

fn ghost(x: f32, w: f32) -> AnyElement {
    div().absolute().left(px(x)).top(px(BAR_Y)).child(dash_box(w, BAR_H, 3.5)).into_any_element()
}

fn dash_box(w: f32, h: f32, radius: f32) -> AnyElement {
    let color = hue(GHOST_C);
    canvas(move |_, _, _| {}, move |bounds, _, window, _| {
        let x = bounds.origin.x.as_f32() + 0.5;
        let y = bounds.origin.y.as_f32() + 0.5;
        let w = (bounds.size.width.as_f32() - 1.).max(1.);
        let h = (bounds.size.height.as_f32() - 1.).max(1.);
        let mut path = PathBuilder::stroke(px(1.));
        if let PathStyle::Stroke(opt) = &mut path.style {
            opt.line_cap = LineCap::Butt;
            opt.line_join = LineJoin::Round;
        }
        let mut path = path.dash_array(&[px(3.), px(3.)]);
        round_rect(&mut path, x, y, w, h, radius);
        paint(path, color, window);
    })
    .w(px(w.max(2.)))
    .h(px(h))
    .into_any_element()
}

fn v_dash(h: f32, color: Hsla) -> AnyElement {
    let mut col = div().w(px(1.)).h(px(h)).overflow_hidden().flex().flex_col();
    let mut y = 0.;
    while y < h {
        col = col.child(div().w(px(1.)).h(px(3.)).bg(color));
        col = col.child(div().h(px(3.)));
        y += 6.;
    }
    col.into_any_element()
}

fn paint_icon(status: Status, phase: f32, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let s = bounds.size.width.as_f32() / 14.;
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    match status {
        Status::Done => {
            let mut path = stroke(1.5 * s, true);
            path.move_to(p(3., 7.4));
            path.line_to(p(5.7, 10.));
            path.line_to(p(11., 4.2));
            paint(path, color, window);
        }
        Status::Running => {
            let mut track = stroke(1.5 * s, true);
            circle(&mut track, ox + 7. * s, oy + 7. * s, 5. * s);
            paint(track, color.opacity(0.22), window);
            let mut arc = stroke(1.5 * s, true);
            quarter(&mut arc, ox + 7. * s, oy + 7. * s, 5. * s, -FRAC_PI_2 + phase);
            paint(arc, color, window);
        }
        Status::Waiting => {
            let mut path = stroke(1.2 * s, true).dash_array(&[px(2. * s), px(2. * s)]);
            circle(&mut path, ox + 7. * s, oy + 7. * s, 4.5 * s);
            paint(path, color, window);
        }
    }
}

fn stroke(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = if round { LineCap::Round } else { LineCap::Butt };
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(path: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
    let k = r * 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k), p(cx + k, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k, cy + r), p(cx - r, cy + k));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k), p(cx - k, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k, cy - r), p(cx + r, cy - k));
    path.close();
}

fn quarter(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, angle: f32) {
    let a1 = angle + FRAC_PI_2;
    let (x0, y0) = (cx + r * angle.cos(), cy + r * angle.sin());
    let (x1, y1) = (cx + r * a1.cos(), cy + r * a1.sin());
    let k = 0.55228475 * r;
    let c1 = (x0 - k * angle.sin(), y0 + k * angle.cos());
    let c2 = (x1 + k * a1.sin(), y1 - k * a1.cos());
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(x0, y0));
    path.cubic_bezier_to(p(x1, y1), p(c1.0, c1.1), p(c2.0, c2.1));
}

fn round_rect(path: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.55228475;
    let p = |a: f32, b: f32| point(px(a), px(b));
    path.move_to(p(x + r, y));
    path.line_to(p(x + w - r, y));
    path.cubic_bezier_to(p(x + w, y + r), p(x + w - r + k, y), p(x + w, y + r - k));
    path.line_to(p(x + w, y + h - r));
    path.cubic_bezier_to(p(x + w - r, y + h), p(x + w, y + h - r + k), p(x + w - r + k, y + h));
    path.line_to(p(x + r, y + h));
    path.cubic_bezier_to(p(x, y + h - r), p(x + r - k, y + h), p(x, y + h - r + k));
    path.line_to(p(x, y + r));
    path.cubic_bezier_to(p(x + r, y), p(x, y + r - k), p(x + r - k, y));
    path.close();
}
