//! Drawing for the Cost Waterfall preview. Motion follows the local demo:
//! rows grow in, bars reveal, the axis eases, and a mode change slides the bars.

use std::f64::consts::TAU;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::cost_waterfall::{
    busy, child_indexes, curve, dearest, descendants, duration_of, ease_io, ease_std,
    has_cost, layout, money, rolled_cost, rolled_tokens, run_phase, tick_values,
    time_text, token_text, totals, track_width, Bar, CostWaterfallState, Kind, Mark, Phase, Step,
    COL_GAP, COST_W, END_X, HEAD, IN_W, NAME, OUT_W, PAD_X, ROW, STEPS, TIME_W, WIDTH,
};
use super::gallery::Gallery;
use crate::look::Look;

const TASK: &str = "Report on LLM API prices in 2026";

pub(super) fn cost_waterfall_view(state: &CostWaterfallState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let t = state.picture_ms();
    let (research_h, _) = shut(state, true, sk.clean);
    let (review_h, _) = shut(state, false, sk.clean);
    let thumb = thumb_pos(state, sk.clean);
    state.remember(research_h, review_h, thumb);
    let (bars, _) = layout(t, state.tokens());
    let phase = run_phase(state.clock_ms(), t);
    let head = head_el(state, phase, thumb, &sk, cx);
    let stats = stats_el(t, &sk, cx);
    let body = body_el(state, t, &bars, &sk, cx);
    if sk.clean {
        div().w(px(WIDTH)).font_family("Inter").rounded(px(12.)).bg(sk.card).shadow(card_shadow(true)).overflow_hidden()
            .child(head).child(stats).child(body).into_any_element()
    } else {
        div().w(px(WIDTH)).font_family("Inter").p(px(4.)).rounded(px(20.)).bg(sk.tray).child(head).child(
            div().rounded(px(16.)).bg(sk.card).shadow(card_shadow(false)).overflow_hidden().child(stats).child(body),
        ).into_any_element()
    }
}

struct Skin {
    clean: bool, tray: Hsla, card: Hsla, strong: Hsla, ink: Hsla, text: Hsla, muted: Hsla,
    line: Hsla, grid: Hsla, zero: Hsla, guide: Hsla, hover: Hsla, selected: Hsla, fill: Hsla,
    track_bg: Hsla, accent: Hsla, brand_bg: Hsla, brand_fg: Hsla, ok_bg: Hsla, ok_fg: Hsla,
    err_bg: Hsla, err_ink: Hsla, top_bg: Hsla, top_fg: Hsla,
}

fn skin(clean: bool) -> Skin {
    let c = |light: u32, solid: u32| hue(if clean { light } else { solid });
    Skin {
        clean, tray: c(0xffff_ffff, 0xf0f0_f0ff), card: hue(0xffff_ffff), strong: c(0x0000_00ff, 0x1717_17ff),
        ink: c(0x0000_00e0, 0x1717_17ff), text: c(0x0000_009c, 0x6b6b_6bff), muted: c(0x0000_0073, 0x8a8a_8aff),
        line: c(0x0000_000f, 0xecec_ecff), grid: c(0x0000_000b, 0xf1f1_f1ff), zero: c(0x0000_001a, 0xecec_ecff),
        guide: c(0x0000_0014, 0xe6e6_e6ff), hover: c(0x0000_0005, 0x0000_0006), selected: c(0x0000_0008, 0xf8f8_f8ff),
        fill: c(0x0000_000f, 0xf5f5_f5ff), track_bg: c(0x0000_000a, 0xe4e4_e4ff), accent: c(0x0060_e2c3, 0x4fb0_feff),
        brand_bg: c(0x008f_f519, 0xeaf1_ffff), brand_fg: c(0x006d_cbf2, 0x2456_d6ff), ok_bg: c(0x00a4_3319, 0xe6f6_edff),
        ok_fg: c(0x007d_2ee0, 0x1e8a_4fff), err_bg: c(0xf52b_0018, 0xfde8_e5ff), err_ink: c(0xd724_00da, 0xc432_0aff),
        top_bg: c(0xff9c_0029, 0xfff1_e0ff), top_fg: hue(0xb25e_00ff),
    }
}

struct Paint { bg: u32, edge: u32, out: u32, mark: u32 }

fn kind_paint(kind: Kind, failed: bool, clean: bool) -> Paint {
    if failed {
        return if clean {
            Paint { bg: 0xf52b_0018, edge: 0xf044_3857, out: 0xf044_3829, mark: 0xf044_389e }
        } else {
            Paint { bg: 0xfde8_e5ff, edge: 0xff8a_7aff, out: 0xfacf_c9ff, mark: 0xf044_38ff }
        };
    }
    match (clean, kind) {
        (true, Kind::Agent) => Paint { bg: 0x0000_000b, edge: 0x0000_001a, out: 0x0000_000f, mark: 0x0000_004d },
        (true, Kind::Llm) => Paint { bg: 0xa651_f01a, edge: 0xa651_f04d, out: 0xa651_f033, mark: 0xa651_f0b8 },
        (true, Kind::Tool) => Paint { bg: 0x14b3_f016, edge: 0x14b3_f047, out: 0x14b3_f02b, mark: 0x14b3_f09e },
        (false, Kind::Agent) => Paint { bg: 0xeef0_f3ff, edge: 0xd3d8_e0ff, out: 0xe1e5_ebff, mark: 0x9aa3_b2ff },
        (false, Kind::Llm) => Paint { bg: 0xf5ee_fdff, edge: 0xddc5_f8ff, out: 0xe9da_faff, mark: 0xb98a_f0ff },
        (false, Kind::Tool) => Paint { bg: 0xe4f5_f3ff, edge: 0xa9dd_d6ff, out: 0xc9eb_e7ff, mark: 0x4fc3_b4ff },
    }
}

fn shown_paint(state: &CostWaterfallState, i: usize, t: u32, clean: bool) -> Paint {
    let step = &STEPS[i];
    let now = kind_paint(step.kind, t >= step.end && step.fails, clean);
    let Some(at) = state.phase_at(i) else { return now; };
    if state.phase_prev(i) == 0 { return now; }
    let u = ease_std((at.elapsed().as_secs_f32() / 0.24).min(1.));
    if u >= 1. { return now; }
    let old = kind_paint(step.kind, state.phase_prev(i) == 3, clean);
    Paint { bg: mix_u(old.bg, now.bg, u), edge: mix_u(old.edge, now.edge, u), out: mix_u(old.out, now.out, u), mark: mix_u(old.mark, now.mark, u) }
}

fn mix_u(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let av = ((a >> shift) & 0xff) as f32;
        let bv = ((b >> shift) & 0xff) as f32;
        (av + (bv - av) * t).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn hue(color: u32) -> Hsla { rgba(color).into() }
fn credit_hatch(color: u32) -> Background {
    // pattern_slash spaces bands by sin(45°). Scale so 3px stripes repeat every 6px on screen.
    let s = std::f32::consts::SQRT_2;
    pattern_slash(hue(color), 3. * s, 3. * s)
}
fn nums() -> FontFeatures { FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}
fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x0000_000f), shade(0., 1., 1., -1., 0x0000_001a), shade(0., 1., 2., 0., 0x0000_000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecec_ecff), shade(0., 1., 2., 0., 0x0000_000a)]
    }
}
fn icon_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean { card_shadow(true) } else { vec![shade(0., 0., 0., 1., 0xecec_ecff), shade(0., 1., 2., 0., 0x0000_000f)] }
}
fn wave(period: f64) -> f32 {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.);
    (secs.rem_euclid(period) / period) as f32
}
fn pulse() -> f32 {
    let p = wave(1.4);
    let (u, a, b) = if p < 0.5 { (p / 0.5, 1., 0.35) } else { ((p - 0.5) / 0.5, 0.35, 1.) };
    a + (b - a) * ease_io(u)
}
fn glow_op() -> f32 {
    let p = wave(2.2);
    let u = if p <= 0.5 { p / 0.5 } else { (1. - p) / 0.5 };
    0.45 + 0.55 * ease_io(u)
}
fn live_op(on: bool) -> f32 {
    if !on { return 1.; }
    let p = wave(1.1);
    1. - 0.22 * (1. - (p * 2. - 1.).abs())
}
fn appear(state: &CostWaterfallState, i: usize, clean: bool) -> f32 {
    let Some(born) = state.born(i) else { return 0. };
    let age = born.elapsed().as_secs_f32() - state.delay_of(i) as f32 / 1000.;
    if age <= 0. { return 0.; }
    curve((age / 0.42).min(1.), clean)
}
fn grow(state: &CostWaterfallState, i: usize, clean: bool) -> f32 {
    let Some(born) = state.born(i) else { return 0. };
    let age = born.elapsed().as_secs_f32() - state.delay_of(i) as f32 / 1000. - 0.06;
    if age <= 0. { return 0.; }
    curve((age / 0.56).min(1.), clean)
}
fn shut(state: &CostWaterfallState, research: bool, clean: bool) -> (f32, f32) {
    let (from, to, at) = state.fold_ends(research);
    let Some(at) = at else { return (to, to); };
    let age = at.elapsed().as_secs_f32();
    (from + (to - from) * curve((age / 0.36).min(1.), clean), from + (to - from) * ease_std((age / 0.26).min(1.)))
}
fn conceal(state: &CostWaterfallState, step: &Step, clean: bool) -> (f32, f32) {
    match step.parent {
        Some("research") => shut(state, true, clean),
        Some("review") => shut(state, false, clean),
        _ => (0., 0.),
    }
}
fn thumb_pos(state: &CostWaterfallState, clean: bool) -> f32 {
    let (from, to, at) = state.thumb_ends();
    let Some(at) = at else { return to; };
    from + (to - from) * curve((at.elapsed().as_secs_f32() / 0.32).min(1.), clean)
}
fn switch_u(state: &CostWaterfallState, clean: bool) -> Option<f32> {
    let at = state.switch_at()?;
    let u = (at.elapsed().as_secs_f32() / 0.56).min(1.);
    if u >= 1. { None } else { Some(curve(u, clean)) }
}
fn pop(at: std::time::Instant, dur: f32, clean: bool) -> (f32, f32) {
    let eased = curve((at.elapsed().as_secs_f32() / dur).min(1.), clean);
    (0.9 + 0.1 * eased, eased.max(0.001))
}
fn detail_k(state: &CostWaterfallState, id: &str, clean: bool) -> f32 {
    if state.open_id() == Some(id) {
        let Some(at) = state.open_at() else { return 1. };
        return curve((at.elapsed().as_secs_f32() / 0.30).min(1.), clean);
    }
    if state.closing_id() == Some(id) {
        let Some(at) = state.close_at() else { return 0. };
        return 1. - curve((at.elapsed().as_secs_f32() / 0.22).min(1.), clean);
    }
    0.
}
fn placed(state: &CostWaterfallState, bar: &Bar, track: f32, range: f64, clean: bool) -> (f32, f32, f32) {
    let live = |start: f64, size: f64, split: f64, range: f64| {
        let r = range.max(1e-9);
        ((start / r) as f32 * track, ((size / r) as f32 * track).max(2.), split as f32)
    };
    let (left, width, split) = live(bar.start, bar.size, bar.split, range);
    if let Some(u) = switch_u(state, clean) {
        if let Some(snap) = state.snaps().iter().find(|snap| snap.index == bar.index) {
            let (l0, w0, s0) = live(snap.start, snap.size, snap.split, snap.range);
            return (l0 + (left - l0) * u, w0 + (width - w0) * u, s0 + (split - s0) * u);
        }
    }
    (left, width * grow(state, bar.index, clean), split)
}

fn icon(data: &str, size: f32, color: Hsla) -> AnyElement {
    svg().data(data.as_bytes()).size(px(size)).flex_shrink_0().text_color(color).into_any_element()
}
fn mark_icon(mark: Mark, sk: &Skin) -> AnyElement {
    match mark {
        Mark::Claude => icon(CLAUDE, 12., sk.ink),
        Mark::Gemini => icon(GEMINI, 12., sk.ink),
        Mark::Search => icon(SEARCH, 12., hue(0x13b3_a0ff)),
        Mark::Globe => icon(GLOBE, 12., hue(0x4fb0_feff)),
        Mark::Notion => icon(NOTION, 12., sk.strong),
    }
}
fn spin_icon(color: Hsla) -> AnyElement {
    let a = f64::from(wave(0.9)) * TAU;
    let rot = |x: f32, y: f32| {
        let (dx, dy) = (f64::from(x) - 12., f64::from(y) - 12.);
        (12. + dx * a.cos() - dy * a.sin(), 12. + dx * a.sin() + dy * a.cos())
    };
    let (x0, y0) = rot(12., 3.5);
    let (x1, y1) = rot(20.5, 12.);
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="8.5" stroke="currentColor" stroke-opacity="0.25" stroke-width="2.5"/><path d="M{x0:.2} {y0:.2} A 8.5 8.5 0 0 1 {x1:.2} {y1:.2}" stroke="currentColor" stroke-linecap="round" stroke-width="2.5"/></svg>"#
    );
    svg().data(data.as_bytes()).size(px(12.)).flex_shrink_0().text_color(color).into_any_element()
}

fn head_el(state: &CostWaterfallState, phase: Phase, thumb: f32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut head = div().flex().items_center().gap(px(8.)).min_w(px(0.));
    if sk.clean {
        head = head.pl(px(16.)).pr(px(12.)).py(px(10.)).border_b(px(0.5)).border_color(sk.line);
    } else {
        head = head.pl(px(12.)).pr(px(6.)).pt(px(6.)).pb(px(10.));
    }
    head.child(div().w(px(16.)).flex_shrink_0().flex().items_center().justify_center().child(icon(SPARK, 14., sk.accent)))
        .child(div().flex_shrink_0().whitespace_nowrap().text_size(px(if sk.clean { 13. } else { 14. })).line_height(px(20.))
            .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }).text_color(sk.strong).child("Run cost"))
        .child(div().flex_1().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(13.)).line_height(px(20.)).text_color(sk.muted).child(TASK))
        .child(switch_el(state.tokens(), thumb, sk, cx))
        .child(pill_el(phase, sk))
        .into_any_element()
}

fn switch_el(tokens: bool, thumb_t: f32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let wide = if sk.clean { 125.59 } else { 133.59 };
    let thumb = (wide - 4.) / 2.;
    div().relative().flex_shrink_0().w(px(wide)).h(px(28.)).rounded(px(if sk.clean { 7. } else { 999. })).bg(sk.track_bg)
        .child(div().absolute().left(px(2. + thumb * thumb_t)).top(px(2.)).w(px(thumb)).h(px(24.))
            .rounded(px(if sk.clean { 5. } else { 999. })).bg(sk.card).shadow(card_shadow(sk.clean)))
        .child(div().absolute().left(px(2.)).top(px(2.)).w(px(wide - 4.)).h(px(24.)).flex()
            .child(mode_btn("cwf-cost", "Cost", !tokens, false, sk, cx))
            .child(mode_btn("cwf-tokens", "Tokens", tokens, true, sk, cx)))
        .into_any_element()
}

fn mode_btn(id: &'static str, label: &'static str, on: bool, tokens: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div().id(id).flex_1().h(px(24.)).flex().items_center().justify_center().cursor_pointer()
        .text_size(px(12.)).line_height(px(24.)).font_weight(FontWeight::MEDIUM).text_color(if on { sk.ink } else { sk.text })
        .on_click(cx.listener(move |g, _, _, cx| { g.cost_waterfall.pick_mode(tokens); cx.notify(); }))
        .child(label.to_string()).into_any_element()
}

fn pill_el(phase: Phase, sk: &Skin) -> AnyElement {
    let (label, fg, bg) = match phase {
        Phase::Running => ("Live", sk.brand_fg, if sk.clean { sk.brand_bg } else { sk.card }),
        Phase::Done => ("Done", sk.ok_fg, if sk.clean { sk.ok_bg } else { sk.card }),
        Phase::Failed => ("Failed", sk.err_ink, if sk.clean { sk.err_bg } else { sk.card }),
    };
    let h = if sk.clean { 20. } else { 28. };
    let mut pill = div().h(px(h)).px(px(if sk.clean { 7. } else { 11. })).flex_shrink_0().flex().items_center()
        .gap(px(if sk.clean { 5. } else { 6. })).rounded(px(if sk.clean { 5. } else { 999. })).bg(bg)
        .text_size(px(12.)).line_height(px(h)).font_weight(FontWeight::MEDIUM).text_color(fg).whitespace_nowrap();
    if !sk.clean { pill = pill.shadow(card_shadow(false)); }
    if phase == Phase::Running { pill = pill.child(div().w(px(6.)).h(px(6.)).flex_shrink_0().rounded(px(3.)).bg(fg).opacity(pulse())); }
    pill.child(label.to_string()).into_any_element()
}

fn stats_el(t: u32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let (cost, inn, out) = totals(t);
    let live = STEPS.iter().enumerate().any(|(i, _)| busy(i, t));
    let cost_l = if sk.clean { "TOTAL COST" } else { "Total cost" };
    let token_l = if sk.clean { "TOTAL TOKENS" } else { "Total tokens" };
    div().flex().py(px(if sk.clean { 12. } else { 14. })).border_b(px(if sk.clean { 0.5 } else { 1. })).border_color(sk.line)
        .child(stat_el(cost_l, money(cost), None, true, live, sk))
        .child(stat_el(token_l, token_text(inn + out), Some(format!("{} in · {} out", token_text(inn), token_text(out))), false, live, sk))
        .child(dear_stat(t, sk, cx))
        .into_any_element()
}

fn stat_label(label: &str, sk: &Skin) -> AnyElement {
    div().text_size(px(if sk.clean { 10. } else { 12. })).line_height(px(16.)).font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::NORMAL })
        .text_color(sk.muted).whitespace_nowrap().text_ellipsis().child(label.to_string()).into_any_element()
}

fn stat_el(label: &str, value: String, sub: Option<String>, first: bool, live: bool, sk: &Skin) -> AnyElement {
    let mut col = div().flex_grow(1.).flex_basis(px(0.)).min_w(px(0.)).flex().flex_col().gap(px(2.)).pr(px(16.)).pl(px(if first { 22. } else { 16. }));
    if !first { col = col.border_l(px(if sk.clean { 0.5 } else { 1. })).border_color(sk.line); }
    let mut row = div().flex().items_baseline().gap(px(8.)).min_w(px(0.)).overflow_hidden().child(
        div().text_size(px(if sk.clean { 15. } else { 16. })).line_height(px(24.)).font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
            .text_color(sk.ink).font_features(nums()).whitespace_nowrap().opacity(live_op(live)).child(value),
    );
    if let Some(sub) = sub {
        row = row.child(div().flex_shrink_0().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).font_features(nums()).whitespace_nowrap().child(sub));
    }
    col.child(stat_label(label, sk)).child(row).into_any_element()
}

fn dear_stat(t: u32, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let label = if sk.clean { "MOST EXPENSIVE" } else { "Most expensive" };
    let col = div().flex_grow(1.4).flex_basis(px(0.)).min_w(px(0.)).flex().flex_col().gap(px(2.)).pl(px(16.)).pr(px(16.))
        .border_l(px(if sk.clean { 0.5 } else { 1. })).border_color(sk.line).child(stat_label(label, sk));
    let value = if let Some(dear) = dearest(t) {
        let id = STEPS[dear.index].id;
        let name = STEPS[dear.index].name;
        let cost = money(dear.cost);
        let hover = sk.fill;
        div().id("cwf-top").min_w(px(0.)).ml(px(-6.)).mr(px(-6.)).flex().items_baseline().gap(px(8.)).px(px(6.)).rounded(px(if sk.clean { 6. } else { 8. }))
            .cursor_pointer().hover(move |el| el.bg(hover))
            .on_click(cx.listener(move |g, _, _, cx| { g.cost_waterfall.reveal(id); cx.notify(); }))
            .child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(if sk.clean { 15. } else { 16. })).line_height(px(24.))
                .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }).text_color(sk.ink).child(name))
            .child(div().flex_shrink_0().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).font_features(nums()).child(cost))
            .into_any_element()
    } else {
        div().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child("–").into_any_element()
    };
    col.child(value).into_any_element()
}

fn body_el(state: &CostWaterfallState, t: u32, bars: &[Bar], sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut body = div().relative().w_full().child(axis_el(state, bars.is_empty(), sk)).child(columns_el(sk));
    if bars.is_empty() {
        let live = run_phase(state.clock_ms(), t) == Phase::Running;
        body = body.child(div().pt(px(22.)).px(px(16.)).pb(px(24.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).text_center()
            .child(if live { "Waiting for the first step…" } else { "No steps in this run" }));
    } else {
        let mut rows = div().flex().flex_col();
        for bar in bars { rows = rows.child(row_el(state, t, bar, sk, cx)); }
        body = body.child(rows);
    }
    body.into_any_element()
}

fn axis_el(state: &CostWaterfallState, empty: bool, sk: &Skin) -> AnyElement {
    let track = track_width(sk.clean);
    let range = state.range_now().max(1e-9);
    let fade = ease_std((state.tick_at().elapsed().as_secs_f32() / 0.42).min(1.));
    let mut layer = div().absolute().left(px(PAD_X + NAME + COL_GAP)).top(px(0.)).w(px(track)).overflow_hidden().opacity(fade.max(0.001));
    if empty { layer = layer.h(px(HEAD)); } else { layer = layer.bottom(px(0.)); }
    for value in tick_values(state.range_to(), track) {
        let x = (value / range) as f32 * track;
        let label = if state.tokens() { token_text(value) } else { money(value) };
        layer = layer.child(div().absolute().left(px(x)).top(px(0.)).bottom(px(0.)).w(px(if sk.clean { 0.5 } else { 1. }))
            .bg(if value == 0. { sk.zero } else { sk.grid }).child(
                div().absolute().top(px(7.)).left(px(6.)).text_size(px(if sk.clean { 12. } else { 11.5 })).line_height(px(16.))
                    .text_color(sk.muted).font_features(nums()).whitespace_nowrap().child(label),
            ));
    }
    layer.into_any_element()
}

fn columns_el(sk: &Skin) -> AnyElement {
    let (step, inn, out, cost, time) = if sk.clean { ("STEP", "IN", "OUT", "COST", "TIME") } else { ("Step", "In", "Out", "Cost", "Time") };
    div().h(px(HEAD)).pl(px(PAD_X)).pr(px(END_X)).flex().items_center().gap(px(COL_GAP))
        .border_b(px(if sk.clean { 0.5 } else { 1. })).border_color(sk.line)
        .child(col_head(step, NAME, false, sk)).child(div().flex_1().min_w(px(0.)).h(px(HEAD)))
        .child(col_head(inn, IN_W, true, sk)).child(col_head(out, OUT_W, true, sk))
        .child(col_head(cost, COST_W, true, sk)).child(col_head(time, TIME_W, true, sk))
        .into_any_element()
}

fn col_head(label: &str, width: f32, right: bool, sk: &Skin) -> AnyElement {
    let mut cell = div().w(px(width)).h(px(HEAD)).flex_shrink_0().flex().items_center()
        .text_size(px(if sk.clean { 10. } else { 12. })).line_height(px(HEAD))
        .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::NORMAL }).text_color(sk.muted).font_features(nums());
    cell = if right { cell.justify_end() } else { cell.pl(px(6.)) };
    cell.child(label.to_string()).into_any_element()
}

fn row_el(state: &CostWaterfallState, t: u32, bar: &Bar, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let step = &STEPS[bar.index];
    let enter = appear(state, bar.index, sk.clean);
    let (ch, co) = conceal(state, step, sk.clean);
    let away = match step.parent {
        Some("research") => state.research_folded(),
        Some("review") => state.review_folded(),
        _ => false,
    };
    let k = if away { 0. } else { detail_k(state, step.id, sk.clean) };
    let full = if k > 0. { detail_h(step, t, sk.clean) } else { 0. };
    let open_k = if state.open_id() == Some(step.id) { k } else { 0. };
    let outer = (ROW + full * open_k.max(if state.closing_id() == Some(step.id) { k } else { 0. })) * enter * (1. - ch);
    let fade = (enter * (1. - co)).clamp(0.001, 1.);
    let mut item = div().w_full().h(px(outer.max(0.))).overflow_hidden().opacity(fade).flex().flex_col()
        .child(row_line(state, t, bar, state.open_id() == Some(step.id), sk, cx));
    if k > 0.001 { item = item.child(detail_el(bar, t, k, full, sk)); }
    item.into_any_element()
}

fn row_line(state: &CostWaterfallState, t: u32, bar: &Bar, open: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let step = &STEPS[bar.index];
    let id = step.id;
    let hover = sk.hover;
    let (inn, out) = rolled_tokens(bar.index, t);
    let running = busy(bar.index, t);
    let failed = t >= step.end && step.fails;
    let mut line = div().id(format!("cwf-row-{id}")).h(px(ROW)).pl(px(PAD_X)).pr(px(END_X)).flex().items_center().gap(px(COL_GAP)).cursor_pointer()
        .bg(if open { sk.selected } else { hue(0x0000_0000) });
    if !open { line = line.hover(move |el| el.bg(hover)); }
    line = line.on_hover(cx.listener(move |g, on: &bool, _, cx| { g.cost_waterfall.hover(id, *on); cx.notify(); }))
        .on_click(cx.listener(move |g, _, _, cx| { g.cost_waterfall.toggle_open(id); cx.notify(); }));
    line.child(name_el(state, t, bar, sk, cx)).child(track_el(state, t, bar, open, sk))
        .child(num_el(token_or_dash(inn), IN_W, sk.text, FontWeight::NORMAL, live_op(running && inn > 0.)))
        .child(num_el(token_or_dash(out), OUT_W, sk.text, FontWeight::NORMAL, live_op(running && out > 0.)))
        .child(num_el(
            if has_cost(bar.index, t) { money(rolled_cost(bar.index, t)) } else { "–".into() },
            COST_W, sk.ink, if child_indexes(id).is_empty() { FontWeight::NORMAL } else { FontWeight::MEDIUM },
            live_op(running && has_cost(bar.index, t)),
        ))
        .child(num_el(time_text(duration_of(step, t)), TIME_W, if failed { sk.err_ink } else { sk.text }, FontWeight::NORMAL, live_op(running)))
        .into_any_element()
}

fn token_or_dash(value: f64) -> String { if value > 0. { token_text(value) } else { "–".into() } }

fn num_el(text: String, width: f32, color: Hsla, weight: FontWeight, fade: f32) -> AnyElement {
    div().w(px(width)).h(px(ROW)).flex_shrink_0().flex().items_center().justify_end().text_size(px(12.)).line_height(px(ROW))
        .font_weight(weight).text_color(color).text_right().font_features(nums()).whitespace_nowrap().opacity(fade).child(text).into_any_element()
}

fn name_el(state: &CostWaterfallState, t: u32, bar: &Bar, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let step = &STEPS[bar.index];
    let parent = !child_indexes(step.id).is_empty();
    let folded = (step.id == "research" && state.research_folded()) || (step.id == "review" && state.review_folded());
    let mut name = div().w(px(NAME)).h(px(ROW)).flex_shrink_0().flex().items_center().overflow_hidden()
        .child(guides(bar.depth, ROW, sk)).child(chevron_el(step.id, parent, folded, sk, cx))
        .child(badge_el(step.mark, sk)).child(label_el(step, parent, sk));
    if folded {
        let count = descendants(step.id, t);
        if count > 0 {
            let at = state.fold_ends(step.id == "research").2.unwrap_or_else(std::time::Instant::now);
            let (scale, fade) = pop(at, 0.22, sk.clean);
            let (pad, radius) = if sk.clean { (5., 4.) } else { (6., 999.) };
            name = name.child(chip(format!("+{count}"), 18. * scale, pad * scale, radius, 11. * scale, sk.fill, sk.text, fade));
        }
    }
    if dearest(t).is_some_and(|dear| dear.flag && dear.index == bar.index) {
        let (scale, fade) = pop(state.flag_at(), 0.26, sk.clean);
        name = name.child(chip(if sk.clean { "TOP" } else { "Top" }.into(), 16. * scale, 5. * scale, 4., (if sk.clean { 10. } else { 10.5 }) * scale, sk.top_bg, sk.top_fg, fade));
    }
    if let Some(mark) = state_mark(bar.index, parent, t, sk) { name = name.child(mark); }
    name.into_any_element()
}

fn guides(depth: u8, h: f32, sk: &Skin) -> AnyElement {
    let (x, w) = if sk.clean { (7.75, 0.5) } else { (7.5, 1.) };
    let mut row = div().flex().flex_shrink_0().h(px(h));
    for _ in 0..depth {
        row = row.child(div().w(px(14.)).h(px(h)).relative().child(div().absolute().left(px(x)).top(px(0.)).bottom(px(0.)).w(px(w)).bg(sk.guide)));
    }
    row.into_any_element()
}

fn chevron_el(id: &'static str, parent: bool, folded: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    if !parent { return div().w(px(16.)).h(px(20.)).mr(px(4.)).flex_shrink_0().into_any_element(); }
    let fill = sk.fill;
    let ink = sk.ink;
    let glyph = if folded { CHEV_RIGHT } else { CHEV_DOWN };
    div().id(format!("cwf-chev-{id}")).w(px(16.)).h(px(20.)).mr(px(4.)).flex_shrink_0().flex().items_center().justify_center()
        .rounded(px(if sk.clean { 4. } else { 5. })).cursor_pointer().text_color(sk.muted)
        .hover(move |el| el.bg(fill).text_color(ink))
        .on_click(cx.listener(move |g, _, _, cx| { cx.stop_propagation(); g.cost_waterfall.toggle_fold(id); cx.notify(); }))
        .child(svg().data(glyph.as_bytes()).size(px(12.)).flex_shrink_0()).into_any_element()
}

fn badge_el(mark: Mark, sk: &Skin) -> AnyElement {
    div().w(px(20.)).h(px(20.)).mr(px(8.)).flex_shrink_0().flex().items_center().justify_center()
        .rounded(px(if sk.clean { 5. } else { 6. })).bg(sk.card).shadow(icon_shadow(sk.clean)).child(mark_icon(mark, sk)).into_any_element()
}

fn label_el(step: &Step, parent: bool, sk: &Skin) -> AnyElement {
    let sub = if !step.model.is_empty() { step.model } else { step.detail };
    let mut row = div().min_w(px(0.)).flex_1().flex().items_baseline().gap(px(6.)).overflow_hidden().child(
        div().flex_shrink_0().max_w_full().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(13.)).line_height(px(20.))
            .font_weight(if parent { FontWeight::MEDIUM } else { FontWeight::NORMAL })
            .text_color(if parent && sk.clean { sk.strong } else { sk.ink }).child(step.name),
    );
    if !sub.is_empty() {
        row = row.child(div().min_w(px(0.)).overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(20.)).text_color(sk.muted).child(sub));
    }
    row.into_any_element()
}

fn chip(label: String, h: f32, pad: f32, radius: f32, font: f32, bg: Hsla, fg: Hsla, fade: f32) -> AnyElement {
    div().h(px(h.max(1.))).px(px(pad)).ml(px(6.)).flex_shrink_0().flex().items_center().justify_center().rounded(px(radius)).bg(bg)
        .text_size(px(font.max(1.))).line_height(px(h.max(1.))).font_weight(FontWeight::MEDIUM).text_color(fg).opacity(fade).font_features(nums()).child(label)
        .into_any_element()
}

fn state_mark(i: usize, parent: bool, t: u32, sk: &Skin) -> Option<AnyElement> {
    if t >= STEPS[i].end && STEPS[i].fails {
        return Some(div().ml(px(4.)).w(px(16.)).flex_shrink_0().flex().items_center().justify_center().child(icon(WARN, 12., sk.err_ink)).into_any_element());
    }
    if !parent && t < STEPS[i].end && t >= STEPS[i].at {
        return Some(div().ml(px(4.)).w(px(16.)).flex_shrink_0().flex().items_center().justify_center().child(spin_icon(sk.brand_fg)).into_any_element());
    }
    None
}

fn track_el(state: &CostWaterfallState, t: u32, bar: &Bar, open: bool, sk: &Skin) -> AnyElement {
    let step = &STEPS[bar.index];
    let paint = shown_paint(state, bar.index, t, sk.clean);
    let (left, width, split) = placed(state, bar, track_width(sk.clean), state.range_now(), sk.clean);
    let marked = open || state.hot_id() == Some(step.id);
    let edge = if marked { paint.mark } else { paint.edge };
    let spread = if marked || !sk.clean { 1. } else { 0.5 };
    let h = if sk.clean { 14. } else { 16. };
    let parent = !child_indexes(step.id).is_empty();
    let radius = if parent { if sk.clean { 3. } else { 4. } } else if sk.clean { 4. } else { 5. };
    let mut track = div().relative().flex_1().min_w(px(0.)).h(px(ROW)).overflow_hidden();
    if width >= 0.4 {
        let mut shape = div().absolute().left(px(left)).top(px((ROW - h) / 2.)).w(px(width)).h(px(h)).rounded(px(radius)).overflow_hidden()
            .shadow(vec![shade(0., 0., 0., spread, edge).inset()]);
        shape = if bar.credit { shape.bg(credit_hatch(paint.bg)) } else { shape.bg(hue(paint.bg)) };
        if busy(bar.index, t) && width > 2. {
            let x = -60. + (width + 60.) * wave(1.5);
            let card = sk.card;
            shape = shape.child(div().absolute().left(px(x)).top(px(0.)).w(px(60.)).h(px(h)).flex().opacity(0.7)
                .child(div().w(px(30.)).h(px(h)).bg(linear_gradient(90., linear_color_stop(card.opacity(0.), 0.), linear_color_stop(card, 1.))))
                .child(div().w(px(30.)).h(px(h)).bg(linear_gradient(90., linear_color_stop(card, 0.), linear_color_stop(card.opacity(0.), 1.)))));
        }
        if split > 0.001 {
            shape = shape.child(div().absolute().right(px(0.)).top(px(0.)).h(px(h)).w(px(width * split)).bg(hue(paint.out)));
        }
        if busy(bar.index, t) && width > 2. {
            let edge_c = hue(paint.edge);
            shape = shape.child(div().absolute().right(px(0.)).top(px(0.)).w(px(width.min(28.))).h(px(h)).opacity(glow_op())
                .bg(linear_gradient(90., linear_color_stop(edge_c.opacity(0.), 0.), linear_color_stop(edge_c, 1.))));
        }
        track = track.child(shape);
    }
    track.into_any_element()
}

fn detail_h(step: &Step, t: u32, clean: bool) -> f32 {
    let inn = wrapped(step.input, 54);
    let body = output_text(step, t);
    let lines = inn.max(wrapped(body, 54)) as f32;
    let text = (lines * 18.).min(108.);
    let card = (if clean { 16. } else { 20. }) + 20. + text;
    let err = if t >= step.end && !step.error.is_empty() { 40. } else { 0. };
    14. + card + err
}

fn wrapped(text: &str, chars: usize) -> usize {
    text.split('\n').map(|line| {
        let n = line.chars().count();
        if n == 0 { 1 } else { n.div_ceil(chars) }
    }).sum()
}

fn output_text(step: &Step, t: u32) -> &str {
    if t >= step.end && !step.output.is_empty() { step.output }
    else if t < step.end {
        match step.kind { Kind::Agent => "Still working…", Kind::Llm => "Waiting for the response…", Kind::Tool => "Running…" }
    } else { "–" }
}

fn detail_el(bar: &Bar, t: u32, k: f32, full: f32, sk: &Skin) -> AnyElement {
    let step = &STEPS[bar.index];
    let (left, right) = match (sk.clean, step.kind) {
        (true, Kind::Agent) => ("TASK", "RESULT"),
        (false, Kind::Agent) => ("Task", "Result"),
        (true, Kind::Llm) => ("PROMPT", "RESPONSE"),
        (false, Kind::Llm) => ("Prompt", "Response"),
        (true, Kind::Tool) => ("INPUT", "OUTPUT"),
        (false, Kind::Tool) => ("Input", "Output"),
    };
    let done = t >= step.end;
    let live = !done;
    let mut stack = div().relative().w_full().h(px(full)).overflow_hidden().flex().flex_col().gap(px(8.)).pt(px(4.)).pr(px(END_X)).pb(px(10.))
        .pl(px(PAD_X + bar.depth as f32 * 14. + 48.)).bg(sk.selected);
    if bar.depth > 0 {
        stack = stack.child(div().absolute().left(px(PAD_X)).top(px(0.)).bottom(px(0.)).child(guides(bar.depth, full, sk)));
    }
    if done && !step.error.is_empty() { stack = stack.child(error_el(step.error, sk)); }
    stack = stack.child(div().flex().gap(px(8.))
        .child(io_card(left, step.input, step.kind == Kind::Tool, false, sk))
        .child(io_card(right, output_text(step, t), step.kind == Kind::Tool, live, sk)));
    div().h(px((full * k).max(0.))).overflow_hidden().opacity(k.clamp(0., 1.)).child(stack).into_any_element()
}

fn io_card(label: &str, body: &str, mono: bool, live: bool, sk: &Skin) -> AnyElement {
    div().flex_1().min_w(px(0.)).flex().flex_col().gap(px(4.)).py(px(if sk.clean { 8. } else { 10. })).px(px(if sk.clean { 10. } else { 12. }))
        .rounded(px(if sk.clean { 8. } else { 12. })).bg(sk.card).shadow(card_shadow(sk.clean))
        .child(div().text_size(px(if sk.clean { 10. } else { 11.5 })).line_height(px(16.)).font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::NORMAL }).text_color(sk.muted).child(label.to_string()))
        .child(prose(body, mono, if live { sk.muted } else { sk.ink })).into_any_element()
}

fn prose(body: &str, mono: bool, color: Hsla) -> AnyElement {
    let mut block = div().max_h(px(108.)).overflow_hidden().text_size(px(if mono { 11.5 } else { 12. })).line_height(px(18.)).text_color(color);
    if mono { block = block.font_family("Menlo"); }
    for line in body.split('\n') {
        block = block.child(div().line_height(px(18.)).child(line.to_string()));
    }
    block.into_any_element()
}

fn error_el(text: &str, sk: &Skin) -> AnyElement {
    div().flex().items_start().gap(px(8.)).px(px(10.)).py(px(8.)).rounded(px(if sk.clean { 8. } else { 10. })).bg(sk.err_bg)
        .child(div().mt(px(2.)).child(icon(WARN, 12., sk.err_ink)))
        .child(div().flex_1().min_w(px(0.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.err_ink).child(text.to_string()))
        .into_any_element()
}

const SPARK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path d="M7 1.2c.4 2.9 1.9 4.4 4.8 4.8-2.9.4-4.4 1.9-4.8 4.8C6.6 7.9 5.1 6.4 2.2 6 5.1 5.6 6.6 4.1 7 1.2Z" fill="currentColor"/><circle cx="11.6" cy="11.4" r="1.1" fill="currentColor" opacity="0.55"/></svg>"#;
const CHEV_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M18 9.00005C18 9.00005 13.5811 15 12 15C10.4188 15 6 9 6 9"/></svg>"#;
const CHEV_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6C9 6 15 10.42 15 12C15 13.58 9 18 9 18"/></svg>"#;
const GEMINI: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><defs><linearGradient id="cwfgm" x1="0" y1="24" x2="24" y2="0" gradientUnits="userSpaceOnUse"><stop stop-color="#1C7DFF"/><stop offset="0.52" stop-color="#1C69FF"/><stop offset="1" stop-color="#B04DFF"/></linearGradient></defs><path fill="url(#cwfgm)" d="M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81"/></svg>"##;
const SEARCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="11" cy="11" r="6.5" stroke="currentColor" stroke-width="2.2"/><path d="M16 16L20 20" stroke="currentColor" stroke-linecap="round" stroke-width="2.2"/></svg>"#;
const GLOBE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="8.5" stroke="currentColor" stroke-width="2"/><path d="M3.5 12H20.5M12 3.5C14.2 6 15.3 8.9 15.3 12C15.3 15.1 14.2 18 12 20.5C9.8 18 8.7 15.1 8.7 12C8.7 8.9 9.8 6 12 3.5Z" stroke="currentColor" stroke-linejoin="round" stroke-width="2"/></svg>"#;
const WARN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M13.9248 21H10.0752C5.44476 21 3.12955 21 2.27636 19.4939C1.42317 17.9879 2.60736 15.9914 4.97574 11.9985L6.90057 8.75333C9.17559 4.91778 10.3131 3 12 3C13.6869 3 14.8244 4.91777 17.0994 8.75332L19.0243 11.9985C21.3926 15.9914 22.5768 17.9879 21.7236 19.4939C20.8704 21 18.5552 21 13.9248 21Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2"/><path d="M12 9V13" stroke="currentColor" stroke-linecap="round" stroke-width="2.2"/><path d="M12 16.8V17" stroke="currentColor" stroke-linecap="round" stroke-width="2.6"/></svg>"#;
const CLAUDE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 1200"><path fill="#D97757" d="M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z"/></svg>"##;
const NOTION: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path d="M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z"/></svg>"#;
