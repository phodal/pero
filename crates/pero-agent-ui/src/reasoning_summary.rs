//! Reasoning Summary — the affectUI preview, Clean and Default.
//!
//! The demo opens on two search steps, the second still running, then walks
//! the remaining steps. Gallery ticks are 50ms. A click freezes that clock.
//! Hovering the card at the hold point delays the fade and the restart.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::reasoning_summary_mark as mark;
use mark::*;

const TICK: f32 = 50.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    Step(usize),
    Kind(Kind),
    Model(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Steps,
    Sources,
}

pub(super) struct ReasoningSummaryState {
    pub(super) auto: bool,
    clock: f32,
    motion: f32,
    hot: bool,
    focus: Option<Hit>,
    open_model: Option<usize>,
    panel: Option<Panel>,
    steps_from: f32,
    steps_to: f32,
    steps_at: f32,
    sources_from: f32,
    sources_to: f32,
    sources_at: f32,
    model_from: [f32; 3],
    model_to: [f32; 3],
    model_at: [f32; 3],
    toggle_hot: bool,
}

impl ReasoningSummaryState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            motion: 0.,
            hot: false,
            focus: None,
            open_model: None,
            panel: None,
            steps_from: 0.,
            steps_to: 0.,
            steps_at: 0.,
            sources_from: 0.,
            sources_to: 0.,
            sources_at: 0.,
            model_from: [0.; 3],
            model_to: [0.; 3],
            model_at: [0.; 3],
            toggle_hot: false,
        }
    }

    pub(super) fn tick(&mut self) {
        self.motion += TICK;
        if !self.auto {
            return;
        }
        if self.clock == RUN_END + HOLD && self.hot {
            return;
        }
        self.clock += TICK;
        if self.clock >= CYCLE {
            self.clock = 0.;
        }
    }

    fn toggle_model(&mut self, index: usize, clean: bool) {
        self.auto = false;
        let live = frame(self.clock);
        let next = if self.open_model == Some(index) {
            None
        } else {
            Some(index)
        };
        for model in 0..MODELS.len() {
            let target = if next == Some(model) {
                detail_h(model_steps(model, &live))
            } else {
                0.
            };
            aim(
                &mut self.model_from[model],
                &mut self.model_to[model],
                &mut self.model_at[model],
                target,
                self.motion,
                clean,
            );
        }
        self.open_model = next;
    }

    fn toggle_panel(&mut self, which: Panel, clean: bool) {
        self.auto = false;
        let live = frame(self.clock);
        let border = if clean { 0.5 } else { 1. };
        let next = if self.panel == Some(which) {
            None
        } else {
            Some(which)
        };
        let steps = if next == Some(Panel::Steps) {
            list_h(live.count, border)
        } else {
            0.
        };
        let sources = if next == Some(Panel::Sources) {
            list_h(SOURCES.len() + 1, border)
        } else {
            0.
        };
        aim(
            &mut self.steps_from,
            &mut self.steps_to,
            &mut self.steps_at,
            steps,
            self.motion,
            clean,
        );
        aim(
            &mut self.sources_from,
            &mut self.sources_to,
            &mut self.sources_at,
            sources,
            self.motion,
            clean,
        );
        self.panel = next;
    }
}

fn aim(from: &mut f32, to: &mut f32, at: &mut f32, target: f32, motion: f32, clean: bool) {
    *from = tween(*from, *to, *at, motion, clean);
    *to = target;
    *at = motion;
}

fn tween(from: f32, to: f32, at: f32, motion: f32, clean: bool) -> f32 {
    let t = ((motion - at) / 320.).clamp(0., 1.);
    from + (to - from) * ease(t, clean)
}

fn focus_of(focus: Option<Hit>, open: Option<usize>) -> Option<Hit> {
    focus.or_else(|| open.map(Hit::Model))
}

fn step_matches(index: usize, hit: Hit) -> bool {
    match hit {
        Hit::Step(step) => step == index,
        Hit::Kind(kind) => STEPS[index].kind == kind,
        Hit::Model(model) => STEPS[index].model == model,
    }
}

fn kind_dim(kind: Kind, live: &Frame, hit: Option<Hit>) -> bool {
    let Some(hit) = hit else { return false };
    !(0..live.count).any(|index| STEPS[index].kind == kind && step_matches(index, hit))
}

fn model_dim(model: usize, live: &Frame, focus: Option<Hit>, open: Option<usize>) -> bool {
    if open == Some(model) {
        return false;
    }
    let Some(hit) = focus_of(focus, open) else {
        return false;
    };
    !(0..live.count).any(|index| STEPS[index].model == model && step_matches(index, hit))
}

pub(super) fn reasoning_summary_view(
    state: &ReasoningSummaryState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let live = frame(state.clock);
    let steps_h = tween(
        state.steps_from,
        state.steps_to,
        state.steps_at,
        state.motion,
        skin.clean,
    );
    let sources_h = tween(
        state.sources_from,
        state.sources_to,
        state.sources_at,
        state.motion,
        skin.clean,
    );
    let mut card = div()
        .id("reasoning-summary")
        .w(px(420.))
        .rounded(px(skin.radius))
        .bg(hue(0xffffffff))
        .shadow(mark::card_shadow(skin.clean, skin.line))
        .font_family("Inter")
        .font_features(nums())
        .text_size(px(skin.body))
        .line_height(px(20.))
        .text_color(hue(skin.text))
        .opacity(live.opacity)
        .cursor_default()
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.reasoning_summary.hot = *on;
            cx.notify();
        }))
        .on_click(cx.listener(|g, _, _, cx| {
            g.reasoning_summary.auto = false;
            cx.notify();
        }))
        .child(head_block(state, &live, &skin, cx))
        .child(models_block(state, &live, &skin, cx))
        .child(foot_block(state, &skin, cx));
    if steps_h > 0.5 {
        card = card.child(steps_panel(&live, steps_h, state.clock, &skin));
    }
    if sources_h > 0.5 {
        card = card.child(sources_panel(sources_h, &skin));
    }
    card.into_any_element()
}

fn head_block(
    state: &ReasoningSummaryState,
    live: &Frame,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let running = live.running.is_some();
    let title = if running { "Reasoning" } else { "Reasoned for" };
    let title_color = if running {
        live_mix(skin.text, skin.strong, state.clock)
    } else {
        skin.text
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .px(px(skin.pad_x))
        .py(px(skin.pad_y))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .min_w(px(0.))
                        .child(pixels(running, state.clock, skin.mark))
                        .child(clip(
                            title,
                            skin.label,
                            20.,
                            FontWeight::NORMAL,
                            title_color,
                            true,
                        )),
                )
                .child(num(
                    &fmt_ms(total_ms(live)),
                    skin.body,
                    20.,
                    skin.emph,
                    skin.strong,
                )),
        )
        .child(bar(state, live, skin, cx))
        .child(kinds(state, live, skin, cx))
        .into_any_element()
}

fn bar(
    state: &ReasoningSummaryState,
    live: &Frame,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let total = total_ms(live);
    let rest = horizon(total, live.running.is_some()) - total;
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(skin.bar_gap))
        .h(px(skin.bar))
        .w_full();
    for index in 0..live.count {
        row = row.child(segment(state, live, index, skin, cx));
    }
    if rest > 1. {
        row = row.child(
            div()
                .h(px(skin.bar))
                .min_w(px(0.))
                .flex_grow(rest.max(1.))
                .flex_shrink(1.)
                .flex_basis(px(0.))
                .rounded(px(skin.seg_r))
                .bg(hue(skin.track)),
        );
    }
    row.into_any_element()
}

fn segment(
    state: &ReasoningSummaryState,
    live: &Frame,
    index: usize,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let step = &STEPS[index];
    let ms = step_ms(index, live);
    let shown = reveal(index, state.clock, skin.clean);
    let dim = focus_of(state.focus, state.open_model).is_some_and(|hit| !step_matches(index, hit));
    let running = live.running == Some(index);
    let mut fill = div()
        .relative()
        .h(px(skin.bar))
        .w(relative(shown))
        .overflow_hidden()
        .bg(hue(step.kind.color()));
    if running {
        fill = fill.child(sweep(state.clock)).child(glow(state.clock));
    }
    div()
        .id(format!("rs-seg-{index}"))
        .relative()
        .h(px(skin.bar))
        .min_w(px(4.))
        .flex_grow(ms)
        .flex_shrink(1.)
        .flex_basis(px(0.))
        .rounded(px(skin.seg_r))
        .opacity(if dim { 0.25 } else { 1. })
        .overflow_hidden()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.reasoning_summary.focus = Some(Hit::Step(index));
            } else if g.reasoning_summary.focus == Some(Hit::Step(index)) {
                g.reasoning_summary.focus = None;
            }
            cx.notify();
        }))
        .child(fill)
        .into_any_element()
}

fn kinds(
    state: &ReasoningSummaryState,
    live: &Frame,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let found = visible_kinds(live);
    let width = 420. - skin.pad_x * 2. + 16.;
    let mut rows = Vec::new();
    for pair in found.chunks(2) {
        let mut row = div().flex().w_full().h(px(28.));
        for kind in pair {
            row = row.child(
                div()
                    .w(relative(0.5))
                    .h(px(28.))
                    .child(kind_button(state, live, *kind, skin, cx)),
            );
        }
        if pair.len() == 1 {
            row = row.child(div().w(relative(0.5)).h(px(28.)));
        }
        rows.push(row.into_any_element());
    }
    div()
        .w(px(width))
        .ml(px(-8.))
        .mt(px(-12.))
        .h(px(kinds_h(state.clock, skin.clean)))
        .overflow_hidden()
        .child(div().pt(px(12.)).w_full().children(rows))
        .into_any_element()
}

fn kind_button(
    state: &ReasoningSummaryState,
    live: &Frame,
    kind: Kind,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let age =
        state.clock - phase_start(STEPS.iter().position(|step| step.kind == kind).unwrap_or(0));
    let (fade_in, shift) = intro(age, skin.clean);
    let dim = kind_dim(kind, live, focus_of(state.focus, state.open_model));
    let hot = state.focus == Some(Hit::Kind(kind));
    let mut button = div()
        .id(format!("rs-kind-{}", kind.name()))
        .w_full()
        .h(px(28.))
        .px(px(8.))
        .rounded(px(skin.row_r))
        .flex()
        .items_center()
        .gap(px(8.))
        .relative()
        .top(px(shift))
        .opacity(fade_in * if dim { 0.45 } else { 1. })
        .cursor_default();
    if hot {
        button = button.bg(hue(skin.tag));
    }
    button
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.reasoning_summary.focus = Some(Hit::Kind(kind));
            } else if g.reasoning_summary.focus == Some(Hit::Kind(kind)) {
                g.reasoning_summary.focus = None;
            }
            cx.notify();
        }))
        .child(icon_tile(kind, skin))
        .child(clip(
            kind.name(),
            skin.body,
            20.,
            FontWeight::NORMAL,
            skin.text,
            true,
        ))
        .child(num(
            &fmt_ms(kind_ms(kind, live)),
            skin.body,
            20.,
            FontWeight::NORMAL,
            skin.ink,
        ))
        .into_any_element()
}

fn models_block(
    state: &ReasoningSummaryState,
    live: &Frame,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut block = div()
        .flex()
        .flex_col()
        .w_full()
        .px(px(skin.pad_x))
        .py(px(skin.models_y))
        .border_t(px(skin.border))
        .border_color(hue(skin.line));
    for index in 0..MODELS.len() {
        block = block.child(model_row(state, live, index, skin, cx));
    }
    block.into_any_element()
}

fn model_row(
    state: &ReasoningSummaryState,
    live: &Frame,
    index: usize,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let model = &MODELS[index];
    let clean = skin.clean;
    let height = tween(
        state.model_from[index],
        state.model_to[index],
        state.model_at[index],
        state.motion,
        clean,
    );
    let dim = model_dim(index, live, state.focus, state.open_model);
    let running = live.running.is_some_and(|step| STEPS[step].model == index);
    let role_color = if running {
        live_mix(skin.text, skin.strong, state.clock)
    } else {
        skin.text
    };
    let effort_color = dominant(index, live).map(Kind::color).unwrap_or(skin.blue);
    let width = 420. - skin.pad_x * 2. + 16.;
    let mut row = div().w_full().opacity(if dim { 0.4 } else { 1. }).child(
        div()
            .id(format!("rs-model-{index}"))
            .w(px(width))
            .ml(px(-8.))
            .px(px(8.))
            .py(px(5.))
            .rounded(px(skin.row_r))
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                if *on {
                    g.reasoning_summary.focus = Some(Hit::Model(index));
                } else if g.reasoning_summary.focus == Some(Hit::Model(index)) {
                    g.reasoning_summary.focus = None;
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                g.reasoning_summary.toggle_model(index, clean);
                cx.notify();
            }))
            .child(tile(
                logo(model.logo, 13., skin.strong),
                22.,
                skin.logo_r,
                skin.clean,
                skin.line,
                false,
            ))
            .child(
                clip(model.name, skin.body, 20., skin.emph, skin.strong, false)
                    .max_w(relative(0.62))
                    .flex_shrink(1.)
                    .min_w(px(0.)),
            )
            .child(effort_bars(
                model.effort,
                effort_color,
                tint(skin.strong, 0x24),
            ))
            .child(
                clip(
                    model.role,
                    skin.body,
                    20.,
                    FontWeight::NORMAL,
                    role_color,
                    false,
                )
                .ml_auto()
                .min_w(px(0.))
                .flex_grow(0.)
                .flex_shrink(3.)
                .flex_basis(auto()),
            )
            .child(
                num(
                    &fmt_ms(model_ms(index, live)),
                    skin.body,
                    20.,
                    skin.emph,
                    skin.strong,
                )
                .ml(px(-2.)),
            ),
    );
    if height > 0.5 {
        row = row.child(detail(index, live, height, skin));
    }
    row.into_any_element()
}

fn detail(model: usize, live: &Frame, height: f32, skin: &Skin) -> AnyElement {
    let parts = (0..live.count)
        .filter(|index| STEPS[*index].model == model)
        .map(|index| (STEPS[index].kind, step_ms(index, live)))
        .collect::<Vec<_>>();
    let mut body = div()
        .pt(px(2.))
        .pb(px(8.))
        .pl(px(30.))
        .flex()
        .flex_col()
        .gap(px(6.));
    if !parts.is_empty() {
        let mut mini = div().flex().gap(px(2.)).h(px(4.)).w_full();
        for (kind, ms) in &parts {
            mini = mini.child(
                div()
                    .h(px(4.))
                    .min_w(px(3.))
                    .flex_grow(ms.max(1.))
                    .flex_shrink(1.)
                    .flex_basis(px(0.))
                    .rounded(px(skin.seg_r))
                    .bg(hue(kind.color())),
            );
        }
        body = body.child(mini);
    }
    body = body.child(facts(model, parts.len(), skin)).child(
        div()
            .text_size(px(skin.meta))
            .line_height(px(17.))
            .text_color(hue(skin.muted))
            .child(MODELS[model].note.to_string()),
    );
    div()
        .h(px(height))
        .overflow_hidden()
        .w_full()
        .child(body)
        .into_any_element()
}

fn facts(model: usize, steps: usize, skin: &Skin) -> AnyElement {
    let spec = &MODELS[model];
    let tokens = spec.input + spec.output;
    let mut parts = vec![spec.provider.to_string(), steps_word(steps)];
    if tokens > 0. {
        let noun = if tokens == 1. { "token" } else { "tokens" };
        parts.push(format!("{} {noun}", token_label(tokens)));
    }
    if spec.cost.is_finite() {
        parts.push(money(spec.cost));
    }
    let mut row = div()
        .flex()
        .items_center()
        .flex_wrap()
        .text_size(px(skin.meta))
        .line_height(px(18.))
        .text_color(hue(skin.text));
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            row = row.child(
                div()
                    .ml(px(6.))
                    .mr(px(6.))
                    .text_color(hue(skin.muted))
                    .child("·"),
            );
        }
        row = row.child(part.clone());
    }
    row.into_any_element()
}

fn foot_block(state: &ReasoningSummaryState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = skin.clean;
    let open = state.panel == Some(Panel::Sources);
    let ink = if open { skin.ink } else { skin.text };
    let icon = if state.toggle_hot || state.panel == Some(Panel::Steps) {
        skin.ink
    } else {
        skin.text
    };
    let mut toggle = div()
        .id("rs-steps")
        .size(px(28.))
        .mr(px(-6.))
        .rounded(px(skin.ctrl_r))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer();
    if state.toggle_hot {
        toggle = toggle.bg(hue(skin.tag));
    }
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .w_full()
        .px(px(skin.pad_x))
        .py(px(skin.foot_y))
        .border_t(px(skin.border))
        .border_color(hue(skin.line))
        .child(
            div()
                .id("rs-sources")
                .h(px(30.))
                .ml(px(-6.))
                .pl(px(6.))
                .pr(px(8.))
                .rounded(px(skin.ctrl_r))
                .flex()
                .items_center()
                .gap(px(8.))
                .min_w(px(0.))
                .whitespace_nowrap()
                .text_size(px(skin.body))
                .line_height(px(30.))
                .text_color(hue(ink))
                .cursor_pointer()
                .hover(|style| style.text_color(hue(skin.ink)))
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    g.reasoning_summary.toggle_panel(Panel::Sources, clean);
                    cx.notify();
                }))
                .child(source_stack(skin))
                .child("Searched 24 sources"),
        )
        .child(
            toggle
                .on_hover(cx.listener(|g, on: &bool, _, cx| {
                    g.reasoning_summary.toggle_hot = *on;
                    cx.notify();
                }))
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    g.reasoning_summary.toggle_panel(Panel::Steps, clean);
                    cx.notify();
                }))
                .child(glyph(Glyph::List, 16., icon)),
        )
        .into_any_element()
}

fn source_stack(skin: &Skin) -> AnyElement {
    let mut row = div().flex().flex_shrink_0();
    for (index, source) in SOURCES.iter().enumerate() {
        let mut cell = div().child(tile(
            logo(source.logo, 12., skin.strong),
            22.,
            skin.logo_r,
            skin.clean,
            skin.line,
            true,
        ));
        if index > 0 {
            cell = cell.ml(px(-4.));
        }
        row = row.child(cell);
    }
    row.into_any_element()
}

fn steps_panel(live: &Frame, height: f32, clock: f32, skin: &Skin) -> AnyElement {
    let mut list = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .pt(px(4.))
        .pb(px(12.))
        .px(px(12.))
        .border_t(px(skin.border))
        .border_color(hue(skin.line));
    for index in 0..live.count {
        list = list.child(step_row(live, index, clock, skin));
    }
    div()
        .h(px(height))
        .overflow_hidden()
        .w_full()
        .child(list)
        .into_any_element()
}

fn step_row(live: &Frame, index: usize, clock: f32, skin: &Skin) -> AnyElement {
    let step = &STEPS[index];
    let running = live.running == Some(index);
    let label = if running {
        live_mix(skin.text, skin.strong, clock)
    } else {
        skin.ink
    };
    let time = if running { skin.ink } else { skin.muted };
    div()
        .h(px(30.))
        .px(px(4.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(icon_tile(step.kind, skin))
        .child(clip(
            step.label,
            skin.step,
            20.,
            FontWeight::NORMAL,
            label,
            true,
        ))
        .child(
            div()
                .size(px(14.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .opacity(0.8)
                .child(logo(MODELS[step.model].logo, 12., skin.strong)),
        )
        .child(
            num(
                &fmt_ms(step_ms(index, live)),
                skin.step,
                20.,
                FontWeight::NORMAL,
                time,
            )
            .min_w(px(36.))
            .text_right(),
        )
        .into_any_element()
}

fn sources_panel(height: f32, skin: &Skin) -> AnyElement {
    let mut list = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .pt(px(4.))
        .pb(px(12.))
        .px(px(12.))
        .border_t(px(skin.border))
        .border_color(hue(skin.line));
    for source in &SOURCES {
        list = list.child(
            div()
                .h(px(30.))
                .px(px(4.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(tile(
                    logo(source.logo, 12., skin.strong),
                    22.,
                    skin.logo_r,
                    skin.clean,
                    skin.line,
                    true,
                ))
                .child(clip(
                    source.name,
                    skin.step,
                    20.,
                    FontWeight::NORMAL,
                    skin.ink,
                    true,
                ))
                .child(
                    clip(
                        source.detail,
                        skin.step,
                        20.,
                        FontWeight::NORMAL,
                        skin.muted,
                        false,
                    )
                    .max_w(relative(0.45)),
                ),
        );
    }
    list = list.child(
        div()
            .h(px(30.))
            .pl(px(34.))
            .pr(px(4.))
            .flex()
            .items_center()
            .text_size(px(skin.step))
            .line_height(px(30.))
            .text_color(hue(skin.muted))
            .child(format!("+{} more", SOURCE_COUNT - SOURCES.len())),
    );
    div()
        .h(px(height))
        .overflow_hidden()
        .w_full()
        .child(list)
        .into_any_element()
}

#[cfg(test)]
mod checks {
    use super::{CYCLE, HOLD, RUN_END, ReasoningSummaryState, mark};

    #[test]
    fn tick_holds_while_hot_and_motion_keeps_moving() {
        let mut state = ReasoningSummaryState::new();
        for _ in 0..180 {
            state.tick();
        }
        assert_eq!(state.clock, RUN_END);
        state.hot = true;
        for _ in 0..90 {
            state.tick();
        }
        assert_eq!(state.clock, RUN_END + HOLD);
        state.tick();
        assert_eq!(state.clock, RUN_END + HOLD);
        state.hot = false;
        state.tick();
        assert_eq!(state.clock, RUN_END + HOLD + 50.);
        let frozen = state.clock;
        let motion = state.motion;
        state.auto = false;
        state.tick();
        assert_eq!(state.clock, frozen);
        assert_eq!(state.motion, motion + 50.);
        assert_eq!(CYCLE, 13_900.);
        assert_eq!(
            mark::pixel_bits("agent"),
            [true, false, true, true, true, true, false, true, false]
        );
    }
}
