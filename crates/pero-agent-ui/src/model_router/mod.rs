//! Model Router — Cost, Balanced, and Quality change each model's share.
//!
//! The gallery calls `tick` every 50ms. That clock drives the light streaks
//! (3.6 × share spawns per second, travel `(length + 36) × (7…9)` ms), the
//! 700ms share morph, the 460ms number roll, the 220ms switch, the 160ms
//! menu, the 800ms spinner, and the 900ms deploy. A click clears `auto`.
//! There is no strategy script to stop; a deploy already in flight still finishes.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;

mod draw;

use draw::{
    card_shadow, content_w, ease_clean, ease_default, fallback_bar, footer, geom, lens_for, logo, morph, nums,
    paint_flow, shade, skin, Mark, Skin,
};

const ROW: f32 = 30.;
const TOP: f32 = 26.;
const STRATEGIES: [&str; 3] = ["Cost", "Balanced", "Quality"];
const PARTS: [[f64; 4]; 3] = [
    [6., 21., 49., 24.],
    [17., 42., 27., 14.],
    [58., 30., 8., 4.],
];


struct Model {
    name: &'static str,
    mark: Mark,
    p95: f64,
    cost: f64,
    color: u32,
}

const MODELS: [Model; 4] = [
    Model { name: "Claude Opus 5.5", mark: Mark::Claude, p95: 2.16, cost: 0.0126, color: 0xf04438ff },
    Model { name: "GPT-5.5", mark: Mark::OpenAi, p95: 1.34, cost: 0.0048, color: 0xe8b000ff },
    Model { name: "Gemini 3 Flash", mark: Mark::Gemini, p95: 0.64, cost: 0.0007, color: 0x5fc88aff },
    Model { name: "Grok 5 Fast", mark: Mark::Grok, p95: 1.09, cost: 0.0019, color: 0x0190feff },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    From,
    To,
}


struct Reel {
    text: String,
    prev: String,
    at: f32,
}

#[derive(Clone, Copy)]
struct Streak {
    model: u8,
    t0: f32,
    factor: f32,
}

struct Draft {
    strategy: usize,
    fallback: bool,
    from: usize,
    to: usize,
}


pub(super) struct ModelRouterState {
    pub(super) auto: bool,
    clock: f32,
    strategy: usize,
    live_strategy: usize,
    version: u32,
    fallback: bool,
    from: usize,
    to: usize,
    live_fallback: bool,
    live_from: usize,
    live_to: usize,
    hover: Option<usize>,
    menu: Option<Pick>,
    menu_at: f32,
    deploying: bool,
    deploy_until: f32,
    deployed: bool,
    pending: Option<Draft>,
    morph_from: [f32; 4],
    morph_to: [f32; 4],
    morph_at: f32,
    price: Reel,
    share: [Reel; 4],
    delta: Reel,
    switch_from: f32,
    switch_to: f32,
    switch_at: f32,
    phase: [f32; 4],
    streaks: Vec<Streak>,
    lens: [f32; 4],
    rng: u32,
}

impl ModelRouterState {
    pub(super) fn new() -> Self {
        let start = fraction_f(1);
        Self {
            auto: true,
            clock: 0.,
            strategy: 1,
            live_strategy: 1,
            version: 14,
            fallback: true,
            from: 0,
            to: 1,
            live_fallback: true,
            live_from: 0,
            live_to: 1,
            hover: None,
            menu: None,
            menu_at: 0.,
            deploying: false,
            deploy_until: 0.,
            deployed: false,
            pending: None,
            morph_from: start,
            morph_to: start,
            morph_at: -1.0e6,
            price: reel_of(money(blended(1))),
            share: std::array::from_fn(|i| reel_of(pct_text(1, i))),
            delta: reel_of(String::new()),
            switch_from: 1.,
            switch_to: 1.,
            switch_at: 0.,
            phase: [0.2, 0.71, 0.44, 0.88],
            streaks: Vec::new(),
            lens: lens_for(444.),
            rng: 0x00c0_ffee,
        }
    }

    pub(super) fn tick(&mut self) {
        // Streaks and an in-flight deploy are the component clock, not a
        // strategy script, so they keep moving after `auto` is cleared.
        self.clock += 50.;
        if self.deploying && self.clock >= self.deploy_until {
            self.finish_deploy();
        }
        self.spawn(0.05);
    }

    fn pick_strategy(&mut self, index: usize) {
        self.auto = false;
        self.deployed = false;
        self.menu = None;
        if self.strategy == index {
            return;
        }
        self.morph_from = self.shown_shares();
        self.morph_to = fraction_f(index);
        self.morph_at = self.clock;
        self.strategy = index;
        self.sync_reels();
    }

    fn toggle_fallback(&mut self, clean: bool) {
        self.auto = false;
        self.deployed = false;
        self.menu = None;
        self.switch_from = self.knob(clean);
        self.fallback = !self.fallback;
        self.switch_to = if self.fallback { 1. } else { 0. };
        self.switch_at = self.clock;
    }

    fn open_pick(&mut self, which: Pick) {
        self.auto = false;
        if !self.fallback {
            return;
        }
        if self.menu == Some(which) {
            self.menu = None;
        } else {
            self.menu = Some(which);
            self.menu_at = self.clock;
        }
    }

    fn pick_model(&mut self, which: Pick, index: usize) {
        self.auto = false;
        self.deployed = false;
        self.menu = None;
        match which {
            Pick::From => {
                if index == self.to {
                    self.to = self.from;
                }
                self.from = index;
            }
            Pick::To => {
                if index == self.from {
                    self.from = self.to;
                }
                self.to = index;
            }
        }
    }

    fn revert(&mut self, clean: bool) {
        self.auto = false;
        self.menu = None;
        self.deployed = false;
        if self.fallback != self.live_fallback {
            self.switch_from = self.knob(clean);
            self.switch_to = if self.live_fallback { 1. } else { 0. };
            self.switch_at = self.clock;
        }
        self.fallback = self.live_fallback;
        self.from = self.live_from;
        self.to = self.live_to;
        if self.strategy != self.live_strategy {
            self.morph_from = self.shown_shares();
            self.morph_to = fraction_f(self.live_strategy);
            self.morph_at = self.clock;
            self.strategy = self.live_strategy;
        }
        self.sync_reels();
    }

    fn deploy(&mut self) {
        self.auto = false;
        self.menu = None;
        if !self.dirty() || self.deploying {
            return;
        }
        self.pending = Some(Draft {
            strategy: self.strategy,
            fallback: self.fallback,
            from: self.from,
            to: self.to,
        });
        self.deploying = true;
        self.deploy_until = self.clock + 900.;
    }

    fn finish_deploy(&mut self) {
        let Some(draft) = self.pending.take() else {
            self.deploying = false;
            return;
        };
        self.live_strategy = draft.strategy;
        self.live_fallback = draft.fallback;
        self.live_from = draft.from;
        self.live_to = draft.to;
        self.version = self.version.saturating_add(1);
        self.deploying = false;
        self.deployed = true;
    }

    fn hover_row(&mut self, index: usize, over: bool) {
        if over {
            self.hover = Some(index);
        } else if self.hover == Some(index) {
            self.hover = None;
        }
    }

    fn shown_shares(&self) -> [f32; 4] {
        let t = ((self.clock - self.morph_at) / 700.).clamp(0., 1.);
        let eased = morph(t);
        std::array::from_fn(|i| self.morph_from[i] + (self.morph_to[i] - self.morph_from[i]) * eased)
    }

    fn knob(&self, clean: bool) -> f32 {
        let t = ((self.clock - self.switch_at) / 220.).clamp(0., 1.);
        let eased = if clean { ease_clean(t) } else { ease_default(t) };
        self.switch_from + (self.switch_to - self.switch_from) * eased
    }

    fn dirty(&self) -> bool {
        self.strategy != self.live_strategy
            || self.fallback != self.live_fallback
            || self.from != self.live_from
            || self.to != self.live_to
    }

    fn delta_pct(&self) -> i32 {
        let live = blended(self.live_strategy);
        if live == 0. {
            return 0;
        }
        ((blended(self.strategy) - live) / live * 100.).round() as i32
    }

    fn show_delta(&self) -> bool {
        self.dirty() && self.delta_pct() != 0
    }

    fn delta_text(&self) -> String {
        let pct = self.delta_pct();
        if pct > 0 {
            format!("+{pct}%")
        } else {
            format!("−{}%", pct.abs())
        }
    }

    fn status_line(&self) -> String {
        let tail = if self.deploying {
            " · Deploying…"
        } else if self.dirty() {
            " · Unsaved changes"
        } else if self.deployed {
            " · Deployed to chat-prod"
        } else {
            " · Live on chat-prod"
        };
        format!("Policy v{}{tail}", self.version)
    }

    fn deploy_label(&self) -> &'static str {
        if self.deploying {
            "Deploying"
        } else if self.deployed && !self.dirty() {
            "Deployed"
        } else {
            "Deploy policy"
        }
    }

    fn sync_reels(&mut self) {
        let price = money(blended(self.strategy));
        let pcts: [String; 4] = std::array::from_fn(|i| pct_text(self.strategy, i));
        let delta = if self.show_delta() { Some(self.delta_text()) } else { None };
        let clock = self.clock;
        write_reel(&mut self.price, price, clock);
        for i in 0..4 {
            write_reel(&mut self.share[i], pcts[i].clone(), clock);
        }
        if let Some(text) = delta {
            write_reel(&mut self.delta, text, clock);
        } else {
            self.delta = reel_of(String::new());
        }
    }

    fn spawn(&mut self, dt: f32) {
        let share = fraction_f(self.strategy);
        for i in 0..4 {
            self.phase[i] += dt * 3.6 * share[i];
            while self.phase[i] >= 1. {
                self.phase[i] -= 1.;
                if self.streaks.len() >= 18 {
                    continue;
                }
                let delay = self.rand() * 160.;
                let factor = 7. + self.rand() * 2.;
                self.streaks.push(Streak { model: i as u8, t0: self.clock + delay, factor });
            }
        }
        let lens = self.lens;
        let clock = self.clock;
        self.streaks.retain(|streak| {
            let dur = (lens[streak.model as usize] + 36.) * streak.factor;
            clock - streak.t0 <= dur
        });
    }

    fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.rng >> 8) & 0x00ff_ffff) as f32 / 16_777_216.
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn model_router_view(state: &ModelRouterState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let skin = skin(look == Look::Clean);
    let (pad_x, pad_t, pad_b) = if skin.clean { (18., 16., 14.) } else { (20., 18., 16.) };
    div()
        .id("model-router")
        .w(px(480.))
        .flex()
        .flex_col()
        .pt(px(pad_t))
        .px(px(pad_x))
        .pb(px(pad_b))
        .rounded(px(if skin.clean { 14. } else { 16. }))
        .bg(skin.card)
        .shadow(card_shadow(&skin))
        .font_family("Inter")
        .text_size(px(skin.base))
        .line_height(px(20.))
        .font_features(nums())
        .text_color(skin.text)
        .on_click(cx.listener(|g, _, _, cx| {
            g.model_router.auto = false;
            g.model_router.menu = None;
            cx.notify();
        }))
        .child(head(&skin))
        .child(summary(state, &skin, cx))
        .child(flow_board(state, &skin, cx))
        .child(route_table(state, &skin, cx))
        .child(fallback_bar(state, &skin, cx))
        .child(footer(state, &skin, cx))
        .into_any_element()
}

fn head(skin: &Skin) -> AnyElement {
    div()
        .w_full()
        .mb(px(14.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(skin.base))
                .line_height(px(20.))
                .font_weight(skin.weight)
                .text_color(skin.strong)
                .child("Model router"),
        )
        .child(
            div()
                .h(px(24.))
                .px(px(if skin.clean { 8. } else { 9. }))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(if skin.clean { 6. } else { 999. }))
                .bg(skin.fill)
                .shadow(vec![shade(0., 0., 0., 0.5, skin.line, true)])
                .child(live_dot(skin.live))
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(24.))
                        .text_color(skin.ink)
                        .child("chat-prod"),
                ),
        )
        .into_any_element()
}

fn summary(state: &ModelRouterState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let up = state.delta_pct() > 0;
    let fg = if up { skin.bad } else { skin.good };
    let quiet = if state.dirty() { "Same as live" } else { "Live policy" };
    let badge = if state.show_delta() {
        div()
            .h(px(20.))
            .px(px(if skin.clean { 6. } else { 9. }))
            .flex()
            .items_center()
            .rounded(px(if skin.clean { 5. } else { 999. }))
            .bg(if up { skin.bad_bg } else { skin.good_bg })
            .child(reel_el(&state.delta, state.clock, 20., skin.base, FontWeight::MEDIUM, fg, 0., false))
            .child(
                div()
                    .text_size(px(skin.base))
                    .line_height(px(20.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(fg)
                    .child(" vs live"),
            )
            .into_any_element()
    } else {
        div()
            .h(px(20.))
            .flex()
            .items_center()
            .text_size(px(12.))
            .line_height(px(20.))
            .text_color(skin.muted)
            .child(div().mr(px(8.)).line_height(px(20.)).child("·"))
            .child(quiet)
            .into_any_element()
    };
    div()
        .w_full()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(20.))
                                .text_color(skin.muted)
                                .child("Blended cost"),
                        )
                        .child(badge),
                )
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(6.))
                        .child(reel_el(&state.price, state.clock, 30., 22., skin.weight, skin.strong, 0., false))
                        .child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(20.))
                                .text_color(skin.muted)
                                .child("/ 1K tokens"),
                        ),
                ),
        )
        .child(strategy_tabs(state, skin, cx))
        .into_any_element()
}

fn strategy_tabs(state: &ModelRouterState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut tabs = Vec::new();
    for i in 0..3 {
        let on = i == state.strategy;
        let mut tab = div()
            .id(format!("mr-tab-{i}"))
            .h(px(26.))
            .px(px(10.))
            .max_w(px(150.))
            .flex()
            .items_center()
            .rounded(px(if skin.clean { 6. } else { 999. }))
            .text_size(px(skin.base))
            .line_height(px(26.))
            .font_weight(if skin.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM })
            .whitespace_nowrap()
            .cursor_pointer();
        if on {
            tab = tab.bg(skin.sel).text_color(skin.strong);
        } else {
            let ink = skin.ink;
            tab = tab.text_color(skin.text).hover(move |el| el.text_color(ink));
        }
        tabs.push(
            tab.on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                g.model_router.pick_strategy(i);
                cx.notify();
            }))
            .child(STRATEGIES[i])
            .into_any_element(),
        );
    }
    div().flex().flex_wrap().justify_end().gap(px(2.)).flex_shrink_0().children(tabs).into_any_element()
}

fn flow_board(state: &ModelRouterState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let g = geom(content_w(skin.clean));
    let shown = state.shown_shares();
    let streaks = state.streaks.clone();
    let lens = state.lens;
    let hover = state.hover;
    let clock = state.clock;
    let card = skin.card;
    let muted = skin.muted;
    let mut ends = Vec::new();
    for i in 0..4 {
        let dim = state.hover.is_some_and(|h| h != i);
        let y = TOP + i as f32 * ROW;
        ends.push(
            div()
                .id(format!("mr-end-{i}"))
                .absolute()
                .left(px(g.end + 10.))
                .right(px(0.))
                .top(px(y - 11.))
                .h(px(22.))
                .flex()
                .items_center()
                .gap(px(8.))
                .opacity(if dim { 0.3 } else { 1. })
                .on_hover(cx.listener(move |g, over: &bool, _, cx| {
                    g.model_router.hover_row(i, *over);
                    cx.notify();
                }))
                .child(logo(MODELS[i].mark, skin.strong))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .line_height(px(22.))
                        .text_color(skin.ink)
                        .child(MODELS[i].name),
                )
                .into_any_element(),
        );
    }
    let g_paint = g;
    div()
        .relative()
        .w_full()
        .h(px(g.h))
        .mt(px(14.))
        .mb(px(6.))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    paint_flow(bounds.origin, g_paint, &streaks, lens, shown, hover, clock, card, muted, window);
                },
            )
            .w(px(g.w))
            .h(px(g.h)),
        )
        .children(ends)
        .into_any_element()
}

fn route_table(state: &ModelRouterState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let shown = state.shown_shares();
    let mut rows = Vec::new();
    for i in 0..4 {
        let dim = state.hover.is_some_and(|h| h != i);
        let width = (shown[i] * 28.).clamp(0., 28.);
        let color = hue(MODELS[i].color);
        rows.push(
            div()
                .id(format!("mr-row-{i}"))
                .w_full()
                .h(px(32.))
                .flex()
                .items_center()
                .opacity(if dim { 0.35 } else { 1. })
                .on_hover(cx.listener(move |g, over: &bool, _, cx| {
                    g.model_router.hover_row(i, *over);
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(logo(MODELS[i].mark, skin.strong))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .text_size(px(13.))
                                .line_height(px(32.))
                                .text_color(skin.ink)
                                .child(MODELS[i].name),
                        ),
                )
                .child(
                    div()
                        .w(px(108.))
                        .h(px(32.))
                        .pl(px(12.))
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(8.))
                        .child(
                            div()
                                .w(px(28.))
                                .h(px(4.))
                                .flex_shrink_0()
                                .rounded(px(2.))
                                .bg(skin.track)
                                .overflow_hidden()
                                .child(div().h(px(4.)).w(px(width)).rounded(px(2.)).bg(color)),
                        )
                        .child(reel_el(&state.share[i], state.clock, 32., 12., FontWeight::NORMAL, skin.ink, 30., true)),
                )
                .child(num_cell(format!("{:.2} s", MODELS[i].p95), 72., 32., 12., skin.ink))
                .child(num_cell(money(MODELS[i].cost), 78., 32., 12., skin.ink))
                .into_any_element(),
        );
    }
    div()
        .w_full()
        .mt(px(8.))
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .h(px(28.))
                .flex()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .text_size(px(13.))
                        .line_height(px(28.))
                        .font_weight(skin.weight)
                        .text_color(skin.strong)
                        .child("Routes"),
                )
                .child(num_cell("Share".to_string(), 108., 28., 11., skin.muted))
                .child(num_cell("p95".to_string(), 72., 28., 11., skin.muted))
                .child(num_cell("$ / 1K".to_string(), 78., 28., 11., skin.muted)),
        )
        .children(rows)
        .into_any_element()
}


fn num_cell(text: String, width: f32, height: f32, size: f32, color: Hsla) -> AnyElement {
    div()
        .w(px(width))
        .h(px(height))
        .pl(px(12.))
        .flex()
        .items_center()
        .justify_end()
        .text_size(px(size))
        .line_height(px(height))
        .text_color(color)
        .font_features(nums())
        .child(text)
        .into_any_element()
}

fn reel_el(reel: &Reel, clock: f32, height: f32, size: f32, weight: FontWeight, color: Hsla, min_w: f32, end: bool) -> AnyElement {
    let t = ((clock - reel.at) / 460.).clamp(0., 1.);
    let eased = morph(t);
    let mut resting = div()
        .min_w(px(min_w))
        .h(px(height))
        .text_size(px(size))
        .line_height(px(height))
        .font_weight(weight)
        .text_color(color)
        .font_features(nums());
    if end {
        resting = resting.text_right();
    }
    if reel.prev.is_empty() || t >= 1. {
        return resting.child(reel.text.clone()).into_any_element();
    }
    let wide = if reel.prev.len() >= reel.text.len() { reel.prev.clone() } else { reel.text.clone() };
    let mut sizer = div()
        .opacity(0.)
        .h(px(height))
        .text_size(px(size))
        .line_height(px(height))
        .font_weight(weight)
        .child(wide);
    if end {
        sizer = sizer.text_right();
    }
    let slide = |text: &str, top: f32, opacity: f32| {
        let mut line = div()
            .absolute()
            .left(px(0.))
            .right(px(0.))
            .top(px(top))
            .h(px(height))
            .text_size(px(size))
            .line_height(px(height))
            .font_weight(weight)
            .text_color(color)
            .font_features(nums())
            .opacity(opacity.max(0.001));
        if end {
            line = line.text_right();
        }
        line.child(text.to_string())
    };
    div()
        .relative()
        .overflow_hidden()
        .min_w(px(min_w))
        .h(px(height))
        .child(sizer)
        .child(slide(&reel.prev, -0.7 * height * eased, 1. - eased))
        .child(slide(&reel.text, 0.7 * height * (1. - eased), eased))
        .into_any_element()
}

fn live_dot(color: Hsla) -> AnyElement {
    div()
        .relative()
        .size(px(12.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(div().absolute().size(px(12.)).rounded_full().bg(color.opacity(0.18)))
        .child(div().size(px(6.)).rounded_full().bg(color))
        .into_any_element()
}


fn fraction(strategy: usize) -> [f64; 4] {
    let p = PARTS[strategy];
    let sum = p[0] + p[1] + p[2] + p[3];
    [p[0] / sum, p[1] / sum, p[2] / sum, p[3] / sum]
}

fn fraction_f(strategy: usize) -> [f32; 4] {
    let p = fraction(strategy);
    [p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32]
}

fn blended(strategy: usize) -> f64 {
    let p = fraction(strategy);
    MODELS.iter().enumerate().map(|(i, model)| p[i] * model.cost).sum()
}

fn pct_text(strategy: usize, index: usize) -> String {
    format!("{}%", (fraction(strategy)[index] * 100.).round() as i32)
}

fn money(value: f64) -> String {
    if value >= 1. {
        format!("${value:.2}")
    } else if value >= 0.1 {
        format!("${value:.3}")
    } else {
        format!("${value:.4}")
    }
}

fn reel_of(text: String) -> Reel {
    Reel { text, prev: String::new(), at: -1.0e6 }
}

fn write_reel(reel: &mut Reel, next: String, clock: f32) {
    if reel.text == next {
        return;
    }
    if !reel.text.is_empty() {
        reel.prev = std::mem::take(&mut reel.text);
        reel.at = clock;
    }
    reel.text = next;
}
