//! Guardrail Funnel — six stages, the share that got through, and what each check caught.
//!
//! The gallery calls `tick` every 50ms. While `auto` is set, counts climb every 1.4s
//! the way the web demo does. A click on a range, a stage, or Allow once / Override
//! takes the script over. Grow, sheen, pixel, card, and fill motion are CSS clocks.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::guardrail_funnel_draw::{
    alpha, bar, card_shadow, check_icon, ease_counts, ease_gdf, ease_io, ease_out, examples, flows, geom_of, glyph,
    grouped, hue, inset_line, logo, meta_line, mix, part_pct, part_ratio, part_value, pct, pixel_op, sheen,
    split_hit, tapers, BarSpec, Counts, Ex, Flow, Geom, TaperSpan, BAR, BASE, HINT, LABEL, MARK, OUT_PARTS,
    PIXEL_DELAY, RANGES, REQ_PARTS, ROW, TONE,
};
use crate::look::Look;

const STEP: f32 = 0.05;
const LIVE_EVERY: f32 = 1.4;
const NUM_MS: f32 = 0.5;
const BAR_MS: f32 = 0.6;
const CARD_W: f32 = 520.;
const TRACK: f32 = 464.;
const WHITE: u32 = 0xffffffff;
const INK: u32 = 0x000000e0;
const TEXT: u32 = 0x0000009c;
const MUTED: u32 = 0x00000073;
const FAINT: u32 = 0x00000045;
const LINE: u32 = 0x0000000f;
const HOVER: u32 = 0x00000008;
const PICKED: u32 = 0x0000000b;
const SEG: u32 = 0x0000000f;
const TRAY: u32 = 0xf0f0f2ff;
const LIVE: u32 = 0x2fae64ff;

pub(super) struct GuardrailFunnelState {
    pub(super) auto: bool,
    clock: f32,
    live: f32,
    range: u8,
    stage: u8,
    panel: u32,
    resolved: u8,
    rng: u32,
    target: Counts,
    num_from: Counts,
    num_to: Counts,
    num_at: f32,
    bar_from: Counts,
    bar_to: Counts,
    bar_at: f32,
    allow_from: f32,
    allow_to: f32,
    allow_at: f32,
}

impl GuardrailFunnelState {
    pub(super) fn new() -> Self {
        let base = BASE[1];
        Self {
            auto: true,
            clock: 0.,
            live: 0.,
            range: 1,
            stage: 3,
            panel: 0,
            resolved: 0,
            rng: 0x6d2b_79f5,
            target: base,
            num_from: base,
            num_to: base,
            num_at: 0.,
            bar_from: base,
            bar_to: base,
            bar_at: 0.,
            allow_from: 14.,
            allow_to: 14.,
            allow_at: 0.,
        }
    }

    pub(super) fn tick(&mut self) {
        self.clock += STEP;
        if !self.auto {
            return;
        }
        self.live += STEP;
        if self.live >= LIVE_EVERY {
            self.live -= LIVE_EVERY;
            self.bump();
        }
    }

    fn bump(&mut self) {
        let n = 1 + (self.rand() * 4.).floor() as i32;
        let cur = self.target;
        let req = cur.requests.max(1.);
        let next = Counts {
            requests: cur.requests + n as f32,
            input: cur.input + self.hits(n, cur.input / req),
            pii: cur.pii + self.hits(n, cur.pii / req),
            tool: cur.tool + self.hits(n, cur.tool / req),
            output: cur.output + self.hits(n, cur.output / req),
        };
        self.retarget(next);
    }

    fn retarget(&mut self, next: Counts) {
        self.num_from = self.shown_num();
        self.bar_from = self.shown_bar();
        self.num_to = next;
        self.bar_to = next;
        self.num_at = self.clock;
        self.bar_at = self.clock;
        self.target = next;
    }

    fn pick_range(&mut self, index: u8) {
        self.auto = false;
        if self.range == index {
            return;
        }
        self.range = index;
        self.retarget(BASE[index as usize]);
    }

    fn pick_stage(&mut self, index: u8) {
        self.auto = false;
        if self.stage != index {
            self.stage = index;
            self.panel = self.panel.wrapping_add(1);
        }
    }

    fn resolve(&mut self, bit: u8) {
        self.auto = false;
        if bit == 0 || self.resolved & bit != 0 {
            return;
        }
        self.allow_from = self.allow_eased(NUM_MS, ease_out);
        self.resolved |= bit;
        self.allow_to = 14. + self.resolved.count_ones() as f32;
        self.allow_at = self.clock;
    }

    fn shown_num(&self) -> Counts {
        ease_counts(self.num_from, self.num_to, self.num_at, self.clock, NUM_MS, ease_out)
    }

    fn shown_bar(&self) -> Counts {
        ease_counts(self.bar_from, self.bar_to, self.bar_at, self.clock, BAR_MS, ease_gdf)
    }

    fn allow_eased(&self, dur: f32, ease: fn(f32) -> f32) -> f32 {
        let t = ((self.clock - self.allow_at) / dur).clamp(0., 1.);
        self.allow_from + (self.allow_to - self.allow_from) * ease(t)
    }

    fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        ((self.rng >> 8) & 0x00ff_ffff) as f32 / 16_777_216.
    }

    fn hits(&mut self, n: i32, p: f32) -> f32 {
        let mut count = 0.;
        for _ in 0..n {
            if self.rand() < p {
                count += 1.;
            }
        }
        count
    }
}

pub(super) fn guardrail_funnel_view(state: &GuardrailFunnelState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = look == Look::Clean;
    let mut root = div()
        .id("guardrail-funnel")
        .w(px(CARD_W))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.));
    if clean {
        root = root.pt(px(14.)).px(px(16.)).pb(px(16.)).rounded(px(10.)).bg(hue(WHITE)).shadow(card_shadow());
    } else {
        root = root.p(px(4.)).rounded(px(20.)).bg(hue(TRAY));
    }
    root.child(header(state, clean, cx)).child(body(state, clean, cx)).into_any_element()
}

fn header(state: &GuardrailFunnelState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut bar = div().flex().items_center().gap(px(8.)).min_h(px(24.)).w_full();
    if clean {
        bar = bar.mb(px(10.));
    } else {
        bar = bar.pt(px(7.)).pr(px(8.)).pb(px(9.)).pl(px(12.));
    }
    let title = div()
        .flex_shrink_1()
        .min_w_0()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
        .text_color(hue(0x000000ff))
        .child("Guardrails");
    bar.child(title).child(agent_chip(clean)).child(state_cluster(state, clean, cx)).into_any_element()
}

fn agent_chip(clean: bool) -> AnyElement {
    let mut chip = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_1()
        .max_w(relative(0.46))
        .h(px(if clean { 20. } else { 22. }))
        .line_height(px(if clean { 20. } else { 22. }))
        .text_size(px(11.))
        .font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
        .text_color(hue(TEXT))
        .child(pixels())
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child("Support agent"),
        );
    if clean {
        chip = chip.pl(px(3.)).pr(px(7.)).rounded(px(6.)).bg(hue(0x0000000a));
    } else {
        chip = chip.pl(px(4.)).pr(px(9.)).rounded_full().bg(hue(WHITE)).shadow(card_shadow());
    }
    chip.into_any_element()
}

fn pixels() -> AnyElement {
    let mut mark = div().relative().size(px(16.)).flex_shrink_0();
    for i in 0..9 {
        if !MARK[i] {
            continue;
        }
        let x = 2. + (i % 3) as f32 * 4.5;
        let y = 2. + (i / 3) as f32 * 4.5;
        let delay = PIXEL_DELAY[i];
        let dot = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(3.))
            .rounded(px(0.75))
            .bg(hue(0x0060e2c7))
            .with_animations(
                format!("gdf-px-{i}"),
                vec![Animation::new(Duration::from_millis(delay)), Animation::new(Duration::from_millis(1200)).repeat()],
                move |el, ix, t| el.opacity(if ix == 0 { 1. } else { pixel_op(t) }),
            );
        mark = mark.child(dot);
    }
    mark.into_any_element()
}

fn state_cluster(state: &GuardrailFunnelState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .ml_auto()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .child(live_mark(clean))
        .child(ranges(state, clean, cx))
        .into_any_element()
}

fn live_mark(clean: bool) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(11.))
        .line_height(px(16.))
        .font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
        .text_color(hue(TEXT))
        .child(div().size(px(6.)).rounded_full().bg(hue(LIVE)))
        .child("Live")
        .into_any_element()
}

fn ranges(state: &GuardrailFunnelState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().flex().items_center().gap(px(2.));
    if !clean {
        row = row.p(px(2.)).rounded_full().bg(hue(0x0000000d));
    }
    for i in 0..3 {
        row = row.child(range_btn(i, state.range == i as u8, clean, cx));
    }
    row.into_any_element()
}

fn range_btn(index: usize, on: bool, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut btn = div()
        .id(format!("gdf-range-{index}"))
        .h(px(22.))
        .line_height(px(22.))
        .px(px(if clean { 7. } else { 9. }))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(px(11.))
        .font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
        .on_click(cx.listener(move |g, _, _, cx| {
            g.guardrail_funnel.pick_range(index as u8);
            cx.notify();
        }));
    if clean {
        btn = btn.rounded(px(6.));
    } else {
        btn = btn.rounded_full();
    }
    if on {
        btn = btn.text_color(hue(INK));
        if clean {
            btn = btn.bg(hue(SEG));
        } else {
            btn = btn.bg(hue(WHITE)).shadow(card_shadow());
        }
    } else {
        btn = btn.text_color(hue(TEXT)).hover(|el| el.text_color(hue(INK)));
    }
    btn.child(RANGES[index]).into_any_element()
}

fn body(state: &GuardrailFunnelState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let grid = if clean { 504. } else { 496. };
    let stages = stage_block(state, clean, grid, cx);
    let detail = panel(state, clean, cx);
    if clean {
        div().child(div().ml(px(-8.)).w(px(grid)).child(stages)).child(detail).into_any_element()
    } else {
        div()
            .rounded(px(16.))
            .bg(hue(WHITE))
            .overflow_hidden()
            .child(div().pt(px(8.)).px(px(8.)).child(stages))
            .child(detail)
            .into_any_element()
    }
}

fn stage_block(state: &GuardrailFunnelState, clean: bool, grid: f32, cx: &mut Context<Gallery>) -> AnyElement {
    let (c1, c2, c3) = columns(grid);
    let shown = flows(state.shown_num());
    let target = flows(state.target);
    let mut rows = Vec::with_capacity(6);
    for i in 0..6 {
        rows.push(stage_row(i, c1, c2, c3, shown[i], target[i], state.target.requests, state.stage as usize == i, clean, cx));
    }
    div()
        .relative()
        .w(px(grid))
        .h(px(ROW * 6.))
        .children(rows)
        .child(funnel(state, c1 + 8., c2, clean))
        .into_any_element()
}

fn columns(grid: f32) -> (f32, f32, f32) {
    let rest = grid - 16. - 76.;
    let c1 = rest / 2.15;
    (c1, rest - c1, 76.)
}

fn stage_row(
    i: usize,
    c1: f32,
    c2: f32,
    c3: f32,
    shown: Flow,
    target: Flow,
    requests: f32,
    on: bool,
    clean: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let share = if requests <= 0. { pct(0.) } else { pct(target.passed / requests) };
    let mut row = div()
        .id(format!("gdf-row-{i}"))
        .h(px(ROW))
        .w_full()
        .flex()
        .items_center()
        .px(px(8.))
        .rounded(px(if clean { 8. } else { 10. }))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.guardrail_funnel.pick_stage(i as u8);
            cx.notify();
        }));
    if on {
        row = row.bg(hue(PICKED));
    } else {
        row = row.hover(|el| el.bg(hue(HOVER)));
    }
    row.child(name_cell(i, c1, shown, target, clean))
        .child(div().w(px(c2)).h_full().flex_shrink_0())
        .child(num_cell(c3, grouped(shown.passed), share, clean))
        .into_any_element()
}

fn name_cell(i: usize, width: f32, shown: Flow, target: Flow, clean: bool) -> AnyElement {
    let label_size = if clean { 12. } else { 12.5 };
    let meta_size = if clean { 11. } else { 11.5 };
    div()
        .w(px(width))
        .h_full()
        .pr(px(12.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .justify_center()
        .min_w_0()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w_0()
                .child(div().w(px(14.)).h(px(16.)).flex_shrink_0().flex().items_center().justify_center().child(glyph(i as u8, hue(TONE[i]))))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(label_size))
                        .line_height(px(16.))
                        .font_weight(if clean { FontWeight::NORMAL } else { FontWeight::MEDIUM })
                        .text_color(hue(INK))
                        .child(LABEL[i]),
                ),
        )
        .child(
            div()
                .pl(px(20.))
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(meta_size))
                .line_height(px(15.))
                .text_color(hue(MUTED))
                .font_features(nums())
                .child(meta_line(i, shown, target)),
        )
        .into_any_element()
}

fn num_cell(width: f32, count: String, share: String, clean: bool) -> AnyElement {
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_end()
        .justify_center()
        .child(
            div()
                .text_size(px(if clean { 12. } else { 12.5 }))
                .line_height(px(16.))
                .font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
                .text_color(hue(INK))
                .font_features(nums())
                .child(count),
        )
        .child(
            div()
                .text_size(px(if clean { 11. } else { 11.5 }))
                .line_height(px(15.))
                .text_color(hue(MUTED))
                .font_features(nums())
                .child(share),
        )
        .into_any_element()
}

fn funnel(state: &GuardrailFunnelState, left: f32, width: f32, clean: bool) -> AnyElement {
    let geoms = shown_geom(state, width);
    let mut spans = [TaperSpan { from_h: 0., to_h: 0. }; 5];
    for i in 0..5 {
        spans[i] = TaperSpan { from_h: geoms[i].pass_h, to_h: geoms[i + 1].into_h };
    }
    let mut bars = Vec::with_capacity(6);
    for i in 0..6 {
        bars.push(stage_bar(i, geoms[i], width * 0.5, clean));
    }
    div()
        .absolute()
        .left(px(left))
        .top(px(0.))
        .w(px(width))
        .h(px(ROW * 6.))
        .child(div().relative().size_full().child(tapers(spans)).children(bars))
        .into_any_element()
}

fn stage_bar(i: usize, geom: Geom, cx: f32, clean: bool) -> AnyElement {
    let into_w = (geom.into_h * 2.).max(1.);
    let spec = BarSpec {
        pass: if geom.into_h > 0. { (geom.pass_h / geom.into_h).clamp(0., 1.) } else { 0. },
        band: if geom.into_h > 0. { (geom.band_h / geom.into_h).clamp(0., 1.) } else { 0. },
        last: i == 5,
        tone: TONE[i],
        rx: if clean { 5. } else { 9. },
        end_mix: if clean { 0.16 } else { 0.30 },
        core_top: if clean { 0.17 } else { 0.26 },
        core_bot: if clean { 0.08 } else { 0.14 },
    };
    let top = i as f32 * ROW + (ROW - BAR) * 0.5;
    let band = (geom.into_h * 0.7).max(24.);
    div()
        .absolute()
        .top(px(top))
        .h(px(BAR))
        .with_animations(
            format!("gdf-grow-{i}"),
            vec![
                Animation::new(Duration::from_millis(i as u64 * 70)),
                Animation::new(Duration::from_millis(800)).with_easing(ease_gdf),
            ],
            move |el, ix, t| {
                let p = if ix == 0 { 0. } else { t.clamp(0., 1.) };
                let vis = into_w * p;
                let w = vis.max(0.5);
                el.left(px(cx - vis * 0.5)).w(px(w)).opacity(if p <= 0. { 0. } else { p }).child(bar_body(i, spec, band, w))
            },
        )
        .into_any_element()
}

fn bar_body(i: usize, spec: BarSpec, band: f32, width: f32) -> AnyElement {
    div()
        .relative()
        .size_full()
        .child(bar(spec))
        .child(sheen_clip(i, band, width, spec.rx))
        .into_any_element()
}

fn sheen_clip(i: usize, band: f32, width: f32, rx: f32) -> AnyElement {
    div()
        .id(format!("gdf-clip-{i}"))
        .absolute()
        .inset_0()
        .rounded(px(rx.min(8.)))
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top_0()
                .h(px(BAR))
                .w(px(band))
                .child(sheen())
                .with_animations(
                    format!("gdf-sheen-{i}"),
                    vec![
                        Animation::new(Duration::from_millis(800 + i as u64 * 180)),
                        Animation::new(Duration::from_millis(5400)).repeat(),
                    ],
                    move |el, ix, t| {
                        let u = if ix == 0 {
                            0.
                        } else if t < 0.4 {
                            ease_io((t / 0.4).clamp(0., 1.))
                        } else {
                            1.
                        };
                        el.left(px(-band + u * (width + band)))
                    },
                ),
        )
        .into_any_element()
}

fn panel(state: &GuardrailFunnelState, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let stage = state.stage as usize;
    let tone = TONE[stage];
    let head = div()
        .h(px(20.))
        .flex()
        .items_baseline()
        .gap(px(8.))
        .min_w_0()
        .child(
            div()
                .flex_shrink_0()
                .max_w(px(244.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
                .text_color(hue(INK))
                .child(LABEL[stage]),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(hue(MUTED))
                .child(HINT[stage]),
        );
    let cards = panel_cards(state, stage, tone, clean, cx);
    let mut shell = div().flex().flex_col().gap(px(10.)).w_full().child(head).child(cards);
    if clean {
        shell = shell.mt(px(10.)).pt(px(12.)).border_t(px(0.5)).border_color(hue(LINE));
    } else {
        shell = shell.px(px(12.)).pt(px(14.)).pb(px(12.)).border_t(px(1.)).border_color(hue(LINE));
    }
    shell.into_any_element()
}

fn panel_cards(state: &GuardrailFunnelState, stage: usize, tone: u32, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    if !examples(stage).is_empty() {
        return example_list(state, stage, tone, clean, cx);
    }
    let active = state.target.requests > 0.;
    if (stage == 0 || stage == 5) && active {
        return part_list(state, stage, tone, clean);
    }
    let flow = flows(state.target)[stage];
    let message = if stage == 0 || stage == 5 {
        "Pick a check to see what it caught"
    } else if flow.blocked > 0. || flow.changed > 0. {
        "No examples kept for this range"
    } else {
        "Nothing caught in this range"
    };
    empty_card(message, clean)
}

fn example_list(state: &GuardrailFunnelState, stage: usize, tone: u32, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    let mut col = div().h(px(156.)).mx(px(-2.)).px(px(2.)).flex().flex_col().gap(px(6.));
    for (j, ex) in examples(stage).iter().enumerate() {
        let card = example_card(ex, tone, state.resolved, clean, cx);
        col = col.child(rise(format!("gdf-in-{}-{stage}-{j}", state.panel), card));
    }
    col.into_any_element()
}

fn example_card(ex: &Ex, tone: u32, resolved: u8, clean: bool, cx: &mut Context<Gallery>) -> Div {
    let mut card = div()
        .h(px(48.))
        .px(px(12.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(if clean { 9. } else { 12. }));
    if clean {
        card = card.bg(hue(WHITE)).shadow(card_shadow());
    } else {
        card = card.bg(hue(TRAY));
    }
    if ex.logo > 0 {
        card = card.child(logo_tile(ex.logo, clean));
    }
    card.child(example_body(ex, tone, clean)).child(example_end(ex, resolved, clean, cx))
}

fn example_body(ex: &Ex, tone: u32, clean: bool) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .justify_center()
        .child(example_text(ex, tone, clean))
        .child(
            div()
                .h(px(15.))
                .flex()
                .items_center()
                .gap(px(8.))
                .min_w_0()
                .text_size(px(11.))
                .line_height(px(15.))
                .text_color(hue(MUTED))
                .child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(ex.rule))
                .child(div().flex_shrink_0().text_color(hue(FAINT)).font_features(nums()).child(ex.at)),
        )
        .into_any_element()
}

fn example_text(ex: &Ex, tone: u32, clean: bool) -> AnyElement {
    let (prefix, _, suffix) = split_hit(ex.text, ex.hit);
    let shown = ex.mask.unwrap_or(ex.hit);
    let mut row = div().flex().items_center().min_w_0().overflow_hidden().text_color(hue(INK));
    if ex.code {
        row = row.font_family("Menlo").text_size(px(11.)).line_height(px(18.));
    } else {
        row = row.text_size(px(12.)).line_height(px(18.));
    }
    if !prefix.is_empty() {
        row = row.child(div().flex_shrink_0().whitespace_nowrap().child(prefix));
    }
    if !shown.is_empty() {
        let mut mark = div()
            .flex_shrink_0()
            .px(px(3.))
            .py(px(1.))
            .rounded(px(4.))
            .text_size(px(if ex.mask.is_some() { 11.04 } else if ex.code { 11. } else { 12. }))
            .bg(hue(alpha(tone, 0.14)))
            .text_color(hue(mix(0x000000ff, tone, 0.55)))
            .whitespace_nowrap()
            .child(shown.to_string());
        if ex.mask.is_some() {
            mark = mark.font_family("Menlo");
        }
        if !clean {
            mark = mark.font_weight(FontWeight::MEDIUM);
        }
        row = row.child(mark);
    }
    if !suffix.is_empty() {
        row = row.child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(suffix));
    }
    row.into_any_element()
}

fn example_end(ex: &Ex, resolved: u8, clean: bool, cx: &mut Context<Gallery>) -> AnyElement {
    if ex.bit != 0 && resolved & ex.bit != 0 {
        done_badge(if ex.sent { "Sent by you" } else { "Allowed by you" })
    } else if !ex.action.is_empty() {
        action_btn(clean, ex.action, ex.bit, cx)
    } else {
        div().into_any_element()
    }
}

fn logo_tile(kind: u8, clean: bool) -> AnyElement {
    let mut tile = div()
        .size(px(22.))
        .flex_shrink_0()
        .bg(hue(WHITE))
        .shadow(inset_line(0x0000001a))
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .child(logo(kind));
    if clean {
        tile = tile.rounded(px(6.));
    } else {
        tile = tile.rounded_full();
    }
    tile.into_any_element()
}

fn action_btn(clean: bool, label: &str, bit: u8, cx: &mut Context<Gallery>) -> AnyElement {
    let mut btn = div()
        .id(format!("gdf-act-{bit}"))
        .h(px(if clean { 24. } else { 26. }))
        .line_height(px(if clean { 24. } else { 26. }))
        .px(px(if clean { 9. } else { 11. }))
        .flex()
        .items_center()
        .flex_shrink_0()
        .cursor_pointer()
        .whitespace_nowrap()
        .text_size(px(12.))
        .font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
        .on_click(cx.listener(move |g, _, _, cx| {
            g.guardrail_funnel.resolve(bit);
            cx.notify();
        }));
    if clean {
        btn = btn.rounded(px(6.)).bg(hue(WHITE)).text_color(hue(0x000000ff)).shadow(card_shadow()).hover(|el| el.bg(hue(0xfafafaff)));
    } else {
        btn = btn.rounded_full().bg(hue(0x000000ff)).text_color(hue(WHITE)).hover(|el| el.bg(hue(INK)));
    }
    btn.child(label.to_string()).into_any_element()
}

fn done_badge(text: &str) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(MUTED))
        .child(check_icon())
        .child(text.to_string())
        .into_any_element()
}

fn part_list(state: &GuardrailFunnelState, stage: usize, tone: u32, clean: bool) -> AnyElement {
    let specs: &[(u8, &str, &str)] = if stage == 0 { &REQ_PARTS } else { &OUT_PARTS };
    let num = state.shown_num();
    let allow_n = state.allow_eased(NUM_MS, ease_out);
    let bar_c = state.shown_bar();
    let allow_b = state.allow_eased(BAR_MS, ease_gdf);
    let mut col = div().h(px(156.)).flex().flex_col().gap(px(6.));
    for (j, (kind, label, note)) in specs.iter().enumerate() {
        let shown = part_value(*kind, num, allow_n);
        let ratio = part_ratio(*kind, bar_c, allow_b, stage);
        let pct_text = part_pct(*kind, state.target, state.allow_to, stage);
        let card = part_card(label, note, grouped(shown), pct_text, ratio, tone, state.panel, stage, j, clean);
        col = col.child(rise(format!("gdf-part-{}-{stage}-{j}", state.panel), card));
    }
    col.into_any_element()
}

fn part_card(
    label: &str,
    note: &str,
    value: String,
    pct_text: String,
    ratio: f32,
    tone: u32,
    epoch: u32,
    stage: usize,
    index: usize,
    clean: bool,
) -> Div {
    let mut card = div()
        .h(px(48.))
        .px(px(12.))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(7.))
        .rounded(px(if clean { 9. } else { 12. }));
    if clean {
        card = card.bg(hue(WHITE)).shadow(card_shadow());
    } else {
        card = card.bg(hue(TRAY));
    }
    card.child(part_line(label, note, value, pct_text, clean)).child(part_track(ratio, tone, epoch, stage, index, clean))
}

fn part_line(label: &str, note: &str, value: String, pct_text: String, clean: bool) -> AnyElement {
    let mut line = div().flex().items_baseline().gap(px(6.)).min_w_0().text_size(px(12.)).line_height(px(16.)).child(
        div().flex_shrink_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(hue(INK)).child(label.to_string()),
    );
    if !note.is_empty() {
        line = line.child(
            div()
                .flex_shrink_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(11.))
                .text_color(hue(MUTED))
                .child(note.to_string()),
        );
    }
    line.child(
        div()
            .ml_auto()
            .flex_shrink_0()
            .font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
            .text_color(hue(INK))
            .font_features(nums())
            .child(value),
    )
    .child(
        div()
            .w(px(38.))
            .flex_shrink_0()
            .flex()
            .justify_end()
            .text_size(px(11.))
            .text_color(hue(MUTED))
            .font_features(nums())
            .child(pct_text),
    )
    .into_any_element()
}

fn part_track(ratio: f32, tone: u32, epoch: u32, stage: usize, index: usize, clean: bool) -> AnyElement {
    let mut track = div().w_full().overflow_hidden().h(px(if clean { 4. } else { 6. }));
    if clean {
        track = track.rounded(px(2.)).bg(hue(0x00000006)).shadow(inset_line(LINE));
    } else {
        track = track.rounded_full().bg(hue(WHITE));
    }
    let mut fill = div().h_full();
    if clean {
        fill = fill.rounded(px(2.)).bg(hue(mix(WHITE, tone, 0.45))).shadow(inset_line(alpha(tone, 0.6)));
    } else {
        fill = fill.rounded_full().bg(hue(tone));
    }
    track
        .child(fill.with_animation(
            format!("gdf-fill-{epoch}-{stage}-{index}"),
            Animation::new(Duration::from_millis(700)).with_easing(ease_gdf),
            move |el, t| {
                let w = TRACK * ratio * t;
                el.w(px(if w < 0.4 { 0. } else { w }))
            },
        ))
        .into_any_element()
}

fn empty_card(message: &'static str, clean: bool) -> AnyElement {
    let mut card = div()
        .h(px(156.))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .text_color(hue(MUTED))
        .child(message);
    if clean {
        card = card.rounded(px(9.)).bg(hue(0x00000006)).shadow(inset_line(LINE));
    } else {
        card = card.rounded(px(12.)).bg(hue(TRAY));
    }
    card.into_any_element()
}

fn rise(id: String, card: Div) -> AnyElement {
    div()
        .relative()
        .h(px(48.))
        .child(
            card.absolute().left_0().right_0().with_animation(
                id,
                Animation::new(Duration::from_millis(240)).with_easing(ease_gdf),
                |el, t| el.top(px(3. * (1. - t))).opacity(t.max(0.001)),
            ),
        )
        .into_any_element()
}

fn shown_geom(state: &GuardrailFunnelState, col: f32) -> [Geom; 6] {
    let t = ((state.clock - state.bar_at) / BAR_MS).clamp(0., 1.);
    let e = ease_gdf(t);
    let a = geom_of(state.bar_from, col);
    let b = geom_of(state.bar_to, col);
    std::array::from_fn(|i| Geom {
        into_h: a[i].into_h + (b[i].into_h - a[i].into_h) * e,
        pass_h: a[i].pass_h + (b[i].pass_h - a[i].pass_h) * e,
        band_h: a[i].band_h + (b[i].band_h - a[i].band_h) * e,
    })
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
