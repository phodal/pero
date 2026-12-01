//! Autonomy Dial, matching the affectUI Clean and Default previews.
//!
//! The preview opens on "If risky" with Spend locked. The first step holds
//! for 2s, then each script step holds for 2.4s. A click or a key stops it.
//! Rows glide between the two groups, the card height eases, and the counts roll.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::autonomy_dial_look::{
    card_shadow, ease_clean, ease_css, ease_glide, ease_soft, empty, header, hue, icon, lift, mask,
    mix, name, nums, outer_h, pill_shadow, place, skin, tally, Place, Skin, ACTIONS,
};
use super::autonomy_dial_mark::{glyph, Glyph};
use super::gallery::Gallery;
use super::lanes::Look;

const LEVELS: [&str; 3] = ["Always ask", "If risky", "Full auto"];

const SCRIPT: [(usize, [bool; 6]); 5] = [
    (1, [false, false, false, false, false, true]),
    (2, [false, false, false, false, false, true]),
    (2, [false, false, false, false, true, true]),
    (0, [false, false, false, false, true, true]),
    (1, [false, false, false, false, false, true]),
];

pub(super) struct AutonomyDialState {
    pub(super) auto: bool,
    clock: f32,
    step: usize,
    looped: bool,
    level: usize,
    locked: [bool; 6],
    flip_level: usize,
    flip_locked: [bool; 6],
    pin_from: [bool; 6],
    pin_held: [bool; 6],
    level_from: usize,
    level_epoch: u32,
    layout_epoch: u32,
    pin_epoch: u32,
    own_epoch: u32,
    ask_epoch: u32,
    own_dir: i8,
    ask_dir: i8,
    hover_row: Option<usize>,
    hover_pin: Option<usize>,
    hover_level: Option<usize>,
    hot_wave: [u32; 6],
}

impl AutonomyDialState {
    pub(super) fn new() -> Self {
        let (level, locked) = SCRIPT[0];
        Self {
            auto: true,
            clock: 0.,
            step: 0,
            looped: false,
            level,
            locked,
            flip_level: level,
            flip_locked: locked,
            pin_from: locked,
            pin_held: [false; 6],
            level_from: level,
            level_epoch: 0,
            layout_epoch: 0,
            pin_epoch: 0,
            own_epoch: 0,
            ask_epoch: 0,
            own_dir: 0,
            ask_dir: 0,
            hover_row: None,
            hover_pin: None,
            hover_level: None,
            hot_wave: [0; 6],
        }
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.clock += 50.;
        let wait = if self.step == 0 && !self.looped {
            2000.
        } else {
            2400.
        };
        if self.clock < wait {
            return;
        }
        self.clock -= wait;
        let next = (self.step + 1) % SCRIPT.len();
        if next == 0 {
            self.looped = true;
        }
        self.step = next;
        let (level, locked) = SCRIPT[next];
        self.commit(level, locked);
    }

    fn pick(&mut self, level: usize) {
        self.auto = false;
        self.commit(level.min(2), self.locked);
    }

    fn toggle(&mut self, index: usize) {
        if index >= 6 {
            return;
        }
        self.auto = false;
        let mut locked = self.locked;
        locked[index] = !locked[index];
        self.commit(self.level, locked);
    }

    fn commit(&mut self, level: usize, locked: [bool; 6]) {
        if self.level == level && self.locked == locked {
            return;
        }
        let (own0, ask0) = tally(self.level, &self.locked);
        let (own1, ask1) = tally(level, &locked);
        if own1 != own0 {
            self.own_dir = if own1 > own0 { 1 } else { -1 };
            self.own_epoch += 1;
        }
        if ask1 != ask0 {
            self.ask_dir = if ask1 > ask0 { 1 } else { -1 };
            self.ask_epoch += 1;
        }
        if mask(self.level, &self.locked) != mask(level, &locked) {
            self.flip_level = self.level;
            self.flip_locked = self.locked;
            self.layout_epoch += 1;
        }
        if self.level != level {
            self.level_from = self.level;
            self.level_epoch += 1;
        }
        if self.locked != locked {
            for i in 0..6 {
                self.pin_held[i] = self.locked[i] || self.hot(i);
            }
            self.pin_from = self.locked;
            self.pin_epoch += 1;
        }
        self.level = level;
        self.locked = locked;
    }

    fn hot(&self, index: usize) -> bool {
        self.hover_row == Some(index) || self.hover_pin == Some(index)
    }

    fn set_row_hot(&mut self, index: usize, on: bool) {
        let was = self.hot(index);
        if on {
            self.hover_row = Some(index);
        } else if self.hover_row == Some(index) && self.hover_pin != Some(index) {
            self.hover_row = None;
        }
        if self.hot(index) != was {
            self.hot_wave[index] += 1;
        }
    }

    fn set_pin_hot(&mut self, index: usize, on: bool) {
        let was = self.hot(index);
        if on {
            self.hover_pin = Some(index);
            self.hover_row = Some(index);
        } else if self.hover_pin == Some(index) {
            self.hover_pin = None;
        }
        if self.hot(index) != was {
            self.hot_wave[index] += 1;
        }
    }
}

pub(super) fn autonomy_dial_view(
    state: &AutonomyDialState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let now = place(state.level, &state.locked, &sk);
    let then = place(state.flip_level, &state.flip_locked, &sk);
    let h1 = outer_h(now.groups, &sk);
    let h0 = outer_h(then.groups, &sk);
    let mut column = div()
        .w(px(sk.card_w))
        .flex()
        .flex_col()
        .flex_shrink_0()
        .child(header(&sk))
        .child(levels(state, &sk, cx));
    if sk.rule > 0. {
        column = column.child(
            div()
                .w_full()
                .h(px(sk.rule))
                .flex_shrink_0()
                .bg(hue(sk.line)),
        );
    }
    column = column.child(groups(state, &now, &then, &sk, cx));
    let mut shell = div()
        .id("autonomy-dial")
        .w(px(sk.width))
        .flex()
        .flex_col()
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(hue(sk.text))
        .focusable()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, _: &MouseDownEvent, _, cx| {
                g.autonomy_dial.auto = false;
                cx.notify();
            }),
        )
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            g.autonomy_dial.auto = false;
            let dir = match ev.keystroke.key.as_str() {
                "left" | "up" => -1,
                "right" | "down" => 1,
                _ => 0,
            };
            if dir != 0 {
                let next = (g.autonomy_dial.level as i32 + dir).clamp(0, 2) as usize;
                g.autonomy_dial.pick(next);
                cx.stop_propagation();
            }
            cx.notify();
        }));
    shell = if sk.clean {
        shell
            .rounded(px(sk.card_r))
            .bg(hue(sk.card))
            .shadow(lift(1.))
            .overflow_hidden()
            .child(column)
    } else {
        shell
            .rounded(px(sk.tray_r))
            .bg(hue(sk.tray))
            .p(px(sk.pad))
            .overflow_hidden()
            .child(
                div()
                    .w(px(sk.card_w))
                    .flex_shrink_0()
                    .rounded(px(sk.card_r))
                    .bg(hue(sk.card))
                    .shadow(card_shadow(sk.line))
                    .child(column),
            )
    };
    sized(shell, h0, h1, state.layout_epoch)
}

fn sized(el: Stateful<Div>, h0: f32, h1: f32, epoch: u32) -> AnyElement {
    if epoch > 0 && (h0 - h1).abs() >= 1. {
        el.with_animation(
            format!("adl-h-{epoch}"),
            Animation::new(Duration::from_millis(420)).with_easing(ease_glide),
            move |el, t| el.h(px(h0 + (h1 - h0) * t)),
        )
        .into_any_element()
    } else {
        el.h(px(h1)).into_any_element()
    }
}

fn levels(state: &AutonomyDialState, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let mut buttons = Vec::new();
    for i in 0..3 {
        buttons.push(level_btn(i, state, sk, cx));
    }
    let segment = if sk.clean {
        div()
            .w_full()
            .flex()
            .gap(px(sk.level_gap))
            .children(buttons)
            .into_any_element()
    } else {
        div()
            .relative()
            .w_full()
            .h(px(36.))
            .p(px(3.))
            .rounded(px(sk.track_r))
            .bg(hue(sk.track))
            .flex()
            .child(pill(state, sk))
            .children(buttons)
            .into_any_element()
    };
    div()
        .w(px(sk.card_w))
        .h(px(sk.levels))
        .pt(px(if sk.clean { 16. } else { 14. }))
        .px(px(16.))
        .flex_shrink_0()
        .child(segment)
}

fn level_btn(
    i: usize,
    state: &AutonomyDialState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let on = state.level == i;
    let hot = state.hover_level == Some(i) && !on;
    let btn = div()
        .id(format!("adl-level-{i}"))
        .flex_1()
        .h(px(sk.level_h))
        .px(px(sk.level_px))
        .rounded(px(sk.level_r))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(sk.level_font))
        .line_height(px(if sk.clean { 18. } else { 20. }))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            let next = if *on {
                Some(i)
            } else if g.autonomy_dial.hover_level == Some(i) {
                None
            } else {
                g.autonomy_dial.hover_level
            };
            g.autonomy_dial.hover_level = next;
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.autonomy_dial.pick(i);
            cx.notify();
        }))
        .child(LEVELS[i]);
    if sk.clean {
        clean_level(btn, i, on, hot, state, sk)
    } else {
        default_level(btn, i, on, hot, state, sk)
    }
}

fn clean_level(
    btn: Stateful<Div>,
    i: usize,
    on: bool,
    hot: bool,
    state: &AutonomyDialState,
    sk: &Skin,
) -> AnyElement {
    let end_bg = if on {
        sk.card
    } else if hot {
        sk.hover
    } else {
        sk.fill
    };
    let end_fg = if on {
        sk.strong
    } else if hot {
        sk.ink
    } else {
        sk.text
    };
    let end_sh = if on { 1. } else { 0. };
    let from = state.level_from;
    let live = state.level_epoch > 0 && (on || i == from);
    if live {
        let start_bg = if i == from { sk.card } else { sk.fill };
        let start_fg = if i == from { sk.strong } else { sk.text };
        let start_sh = if i == from { 1. } else { 0. };
        btn.with_animation(
            format!("adl-level-{i}-{}", state.level_epoch),
            Animation::new(Duration::from_millis(180)).with_easing(ease_css),
            move |el, t| {
                el.bg(mix(start_bg, end_bg, t))
                    .text_color(mix(start_fg, end_fg, t))
                    .shadow(lift(start_sh + (end_sh - start_sh) * t))
            },
        )
        .into_any_element()
    } else {
        btn.bg(hue(end_bg))
            .text_color(hue(end_fg))
            .shadow(lift(end_sh))
            .into_any_element()
    }
}

fn default_level(
    btn: Stateful<Div>,
    i: usize,
    on: bool,
    hot: bool,
    state: &AutonomyDialState,
    sk: &Skin,
) -> AnyElement {
    let end = if on || hot { sk.ink } else { sk.muted };
    let from = state.level_from;
    let live = state.level_epoch > 0 && (on || i == from);
    if live {
        let start = if i == from { sk.ink } else { sk.muted };
        btn.with_animation(
            format!("adl-level-{i}-{}", state.level_epoch),
            Animation::new(Duration::from_millis(200)).with_easing(ease_css),
            move |el, t| el.text_color(mix(start, end, t)),
        )
        .into_any_element()
    } else {
        btn.text_color(hue(end)).into_any_element()
    }
}

fn pill(state: &AutonomyDialState, sk: &Skin) -> AnyElement {
    let knob = (sk.card_w - 32. - 6.) / 3.;
    let x_of = |i: usize| 3. + knob * i as f32;
    let pill = div()
        .absolute()
        .top(px(3.))
        .h(px(30.))
        .w(px(knob))
        .rounded(px(sk.level_r))
        .bg(hue(sk.card))
        .shadow(pill_shadow());
    if state.level_epoch == 0 {
        pill.left(px(x_of(state.level))).into_any_element()
    } else {
        let x0 = x_of(state.level_from);
        let x1 = x_of(state.level);
        pill.with_animation(
            format!("adl-pill-{}", state.level_epoch),
            Animation::new(Duration::from_millis(320)).with_easing(ease_soft),
            move |el, t| el.left(px(x0 + (x1 - x0) * t)),
        )
        .into_any_element()
    }
}

fn groups(
    state: &AutonomyDialState,
    now: &Place,
    then: &Place,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let delay = glide_delay(now, then, state.layout_epoch);
    let mut kids = Vec::new();
    kids.push(head(
        "Runs on its own",
        now.own_n,
        now.own_head,
        true,
        state,
        sk,
    ));
    kids.push(head(
        "Asks you first",
        now.ask_n,
        now.ask_head,
        false,
        state,
        sk,
    ));
    if now.own_n == 0 {
        kids.push(empty("Every action waits for you", now.own_list, sk));
    }
    if now.ask_n == 0 {
        kids.push(empty("The agent runs everything itself", now.ask_list, sk));
    }
    let mut still = Vec::new();
    let mut movers = Vec::new();
    for slot in 0..now.own_n {
        push_row(
            now.own[slot],
            now,
            then,
            delay,
            state,
            sk,
            cx,
            &mut still,
            &mut movers,
        );
    }
    for slot in 0..now.ask_n {
        push_row(
            now.ask[slot],
            now,
            then,
            delay,
            state,
            sk,
            cx,
            &mut still,
            &mut movers,
        );
    }
    kids.extend(still);
    kids.extend(movers);
    div()
        .relative()
        .w(px(sk.card_w))
        .h(px(now.groups))
        .flex_shrink_0()
        .children(kids)
}

fn push_row(
    id: usize,
    now: &Place,
    then: &Place,
    delay: [Option<u64>; 6],
    state: &AutonomyDialState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
    still: &mut Vec<AnyElement>,
    movers: &mut Vec<AnyElement>,
) {
    let el = row(id, now.y[id], then.y[id], delay[id], state, sk, cx);
    if delay[id].is_some() {
        movers.push(el);
    } else {
        still.push(el);
    }
}

fn glide_delay(now: &Place, then: &Place, epoch: u32) -> [Option<u64>; 6] {
    let mut out = [None; 6];
    if epoch == 0 {
        return out;
    }
    let mut n = 0u64;
    for slot in 0..now.own_n {
        let id = now.own[slot];
        if (now.y[id] - then.y[id]).abs() >= 1. {
            out[id] = Some(n * 20);
            n += 1;
        }
    }
    for slot in 0..now.ask_n {
        let id = now.ask[slot];
        if (now.y[id] - then.y[id]).abs() >= 1. {
            out[id] = Some(n * 20);
            n += 1;
        }
    }
    out
}

fn head(
    title: &'static str,
    n: usize,
    top: f32,
    own: bool,
    state: &AutonomyDialState,
    sk: &Skin,
) -> AnyElement {
    let mut label = div()
        .text_size(px(sk.head_font))
        .line_height(px(sk.head_line))
        .text_color(hue(sk.muted))
        .whitespace_nowrap()
        .child(title);
    if !sk.clean {
        label = label.font_weight(FontWeight::MEDIUM);
    }
    div()
        .absolute()
        .left(px(sk.groups_x + sk.head_inset))
        .top(px(top))
        .h(px(sk.head_line))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(label)
        .child(count(n, own, state, sk))
        .into_any_element()
}

fn count(n: usize, own: bool, state: &AutonomyDialState, sk: &Skin) -> impl IntoElement {
    let (epoch, dir) = if own {
        (state.own_epoch, state.own_dir)
    } else {
        (state.ask_epoch, state.ask_dir)
    };
    let num = div()
        .text_size(px(sk.count_font))
        .line_height(px(sk.count_h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.text))
        .font_features(nums())
        .child(n.to_string());
    let ease = if sk.clean { ease_clean } else { ease_soft };
    let side = if own { "own" } else { "ask" };
    let rolled = if epoch == 0 {
        num.top(px(0.)).opacity(1.).into_any_element()
    } else {
        let from = if dir > 0 {
            sk.count_h * 0.7
        } else {
            -sk.count_h * 0.7
        };
        num.with_animation(
            format!("adl-roll-{side}-{epoch}"),
            Animation::new(Duration::from_millis(360)).with_easing(ease),
            move |el, t| el.top(px(from * (1. - t))).opacity(t),
        )
        .into_any_element()
    };
    let shadow = if sk.clean {
        lift(1.)
    } else {
        card_shadow(sk.line)
    };
    div()
        .h(px(sk.count_h))
        .min_w(px(sk.count_h))
        .px(px(sk.count_px))
        .rounded(px(sk.count_r))
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(sk.card))
        .shadow(shadow)
        .child(rolled)
}

fn row(
    id: usize,
    y1: f32,
    y0: f32,
    wait: Option<u64>,
    state: &AutonomyDialState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let width = sk.card_w - sk.groups_x * 2.;
    let face = face(id, width, state, sk, cx);
    let shell = div()
        .id(format!("adl-row-{}", ACTIONS[id].id))
        .absolute()
        .left(px(sk.groups_x))
        .w(px(width))
        .h(px(sk.row))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.autonomy_dial.set_row_hot(id, *on);
            cx.notify();
        }))
        .child(face);
    slide(shell, ACTIONS[id].id, state.layout_epoch, y0, y1, wait)
}

fn slide(
    el: Stateful<Div>,
    id: &str,
    epoch: u32,
    y0: f32,
    y1: f32,
    wait: Option<u64>,
) -> AnyElement {
    let Some(wait) = wait else {
        return el.top(px(y1)).into_any_element();
    };
    let key = format!("adl-glide-{id}-{epoch}");
    if wait == 0 {
        el.with_animation(
            key,
            Animation::new(Duration::from_millis(420)).with_easing(ease_glide),
            move |el, t| el.top(px(y1 + (y0 - y1) * (1. - t))),
        )
        .into_any_element()
    } else {
        el.with_animations(
            key,
            vec![
                Animation::new(Duration::from_millis(wait)),
                Animation::new(Duration::from_millis(420)).with_easing(ease_glide),
            ],
            move |el, ix, t| {
                let u = if ix == 0 { 0. } else { t };
                el.top(px(y1 + (y0 - y1) * (1. - u)))
            },
        )
        .into_any_element()
    }
}

fn face(
    id: usize,
    width: f32,
    state: &AutonomyDialState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let hot = state.hot(id);
    let body = div()
        .w(px(width))
        .h(px(sk.row))
        .rounded(px(sk.row_r))
        .flex()
        .items_center()
        .gap(px(12.))
        .pl(px(sk.row_pl))
        .pr(px(sk.row_pr))
        .child(icon(id, sk))
        .child(name(id, sk))
        .child(pin(id, state, sk, cx));
    if !sk.clean {
        return body
            .bg(hue(sk.card))
            .shadow(card_shadow(sk.line))
            .into_any_element();
    }
    let end = if hot { sk.wash } else { sk.card };
    if state.hot_wave[id] == 0 {
        return body.bg(hue(end)).into_any_element();
    }
    let start = if hot { sk.card } else { sk.wash };
    body.with_animation(
        format!("adl-wash-{}-{}", ACTIONS[id].id, state.hot_wave[id]),
        Animation::new(Duration::from_millis(160)).with_easing(ease_css),
        move |el, t| el.bg(mix(start, end, t)),
    )
    .into_any_element()
}

fn pin(id: usize, state: &AutonomyDialState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let locked = state.locked[id];
    let hot = state.hover_pin == Some(id);
    let color = if locked {
        sk.pin_on
    } else if hot {
        sk.ink
    } else {
        sk.faint
    };
    let mut btn = div()
        .id(format!("adl-pin-{}", ACTIONS[id].id))
        .size(px(sk.pin))
        .flex_shrink_0()
        .rounded(px(sk.pin_r))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.autonomy_dial.set_pin_hot(id, *on);
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.autonomy_dial.toggle(id);
            cx.notify();
        }))
        .child(glyph(
            if locked {
                Glyph::Locked
            } else {
                Glyph::Unlocked
            },
            color,
            16.,
        ));
    if hot {
        btn = btn.bg(hue(if sk.clean { sk.fill } else { sk.chip }));
    }
    pin_fade(btn, id, state)
}

fn pin_fade(el: Stateful<Div>, id: usize, state: &AutonomyDialState) -> AnyElement {
    let locked = state.locked[id];
    let hot = state.hot(id);
    let just_locked = state.pin_epoch > 0 && locked && !state.pin_from[id];
    let just_open = state.pin_epoch > 0 && !locked && state.pin_from[id];
    let wave = state.hot_wave[id];
    let name = ACTIONS[id].id;
    if state.pin_epoch == 0 && wave == 0 {
        return el.opacity(if locked { 1. } else { 0. }).into_any_element();
    }
    if locked {
        if just_locked && !state.pin_held[id] {
            return fade(el, format!("adl-pin-in-{name}-{}", state.pin_epoch), 0., 1.);
        }
        return el.opacity(1.).into_any_element();
    }
    if just_open {
        if hot {
            return el.opacity(1.).into_any_element();
        }
        return fade(
            el,
            format!("adl-pin-out-{name}-{}", state.pin_epoch),
            1.,
            0.,
        );
    }
    if hot && wave > 0 {
        return fade(el, format!("adl-pin-hot-{name}-{wave}"), 0., 1.);
    }
    if !hot && wave > 0 {
        return fade(el, format!("adl-pin-cold-{name}-{wave}"), 1., 0.);
    }
    el.opacity(if hot { 1. } else { 0. }).into_any_element()
}

fn fade(el: Stateful<Div>, key: String, from: f32, to: f32) -> AnyElement {
    el.with_animation(
        key,
        Animation::new(Duration::from_millis(160)).with_easing(ease_css),
        move |el, t| el.opacity(from + (to - from) * t),
    )
    .into_any_element()
}
