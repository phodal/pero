//! Judge Bracket — eight checkout fixes, judged two at a time.
//!
//! The gallery calls `tick` every 50ms. The web demo steps every 900ms.
//! `M` is 30 and the interval does `e >= M ? 0 : e + 1`, so the counter is
//! shown for 0..=30 (27.9s): 2 quiet steps, 2 steps on each of the 7 matches,
//! then 15 steps on the winner. A match click pauses that clock. Use restarts
//! it, the way the web `onPick` resets the interval while the interval keeps running.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::judge_bracket_mark::{
    Elbow, Skin, bracket_mark, card_shadow, champ_shadow, check_badge, ease_css, ease_jb,
    hover_shadow, inset_line, lost_shadow, maker_tile, nums, palette, pop_badge, pop_cup, rails,
    score_chip, spinner, trace_rail,
};
use crate::look::Look;

const WIDTH: f32 = 680.;
const SLOT_H: f32 = 40.;
const ROUND_GAP: f32 = 28.;
const BRACKET_H: f32 = 384.;
const STEP: u32 = 900;
const LEAD: u32 = 2;
const PER: u32 = 2;
const MATCHES: usize = 7;
const SCRIPT_M: u32 = LEAD + (MATCHES as u32) * PER + 14;
const STEPS: u32 = SCRIPT_M + 1;
const CYCLE: u32 = STEPS * STEP;
const ROUND_NAME: [&str; 3] = ["Quarterfinal", "Semifinal", "Final"];
const ROUND_LABEL: [&str; 3] = ["QUARTERFINAL", "SEMIFINAL", "FINAL"];

struct Person {
    name: &'static str,
    maker: u8,
    meta: &'static str,
    output: &'static str,
}

struct Verdict {
    winner: u8,
    scores: [f32; 2],
    reason: &'static str,
}

const PEOPLE: [Person; 8] = [
    Person {
        name: "Idempotency key",
        maker: 0,
        meta: "Sonnet · +18 −4 · 3 files · 42/42 tests",
        output: "Sends one idempotency key per checkout, so Stripe returns the first charge on a retry instead of making a second.\nstripe.paymentIntents.create(params, { idempotencyKey: checkout.id })",
    },
    Person {
        name: "Retry guard",
        maker: 1,
        meta: "GPT-5 · +9 −1 · 1 file · 41/42 tests",
        output: "Skips the retry when the first request is still pending.\nif (pending.has(checkout.id)) return pending.get(checkout.id)\nFails: webhook arrives before the client retry",
    },
    Person {
        name: "Row lock",
        maker: 2,
        meta: "Gemini · +31 −6 · 4 files · 42/42 tests",
        output: "Takes a row lock on the order before charging, so two requests can't charge the same order.\nSELECT … FROM orders WHERE id = $1 FOR UPDATE",
    },
    Person {
        name: "No retries",
        maker: 3,
        meta: "Grok · +2 −14 · 2 files · 39/42 tests",
        output: "Turns off automatic retries for payment requests.\nmaxNetworkRetries: 0\nFails: 3 tests for flaky networks",
    },
    Person {
        name: "Webhook dedupe",
        maker: 0,
        meta: "Sonnet · +24 −3 · 2 files · 42/42 tests",
        output: "Stores every Stripe event id it has handled and ignores repeats, so a replayed webhook can't fulfil an order twice.\nif (await seen(event.id)) return 200",
    },
    Person {
        name: "State machine",
        maker: 1,
        meta: "GPT-5 · +112 −40 · 7 files · 42/42 tests",
        output: "Rewrites checkout as a state machine – pending, charged, fulfilled – and only charges from pending.\nThorough, but touches seven files and the order model.",
    },
    Person {
        name: "Button debounce",
        maker: 2,
        meta: "Gemini · +6 −0 · 1 file · 40/42 tests",
        output: "Disables the Pay button for 3 seconds after a click.\nFails: server-side retries still charge twice",
    },
    Person {
        name: "Refund later",
        maker: 3,
        meta: "Grok · +38 −0 · 2 files · 42/42 tests",
        output: "A nightly job finds double charges and refunds the second one.\nCustomers still see two charges until the next morning.",
    },
];

const VERDICTS: [Verdict; MATCHES] = [
    Verdict {
        winner: 0,
        scores: [9.1, 6.2],
        reason: "The idempotency key fixes the cause at the source; the retry guard misses the case where the webhook arrives before the client retries.",
    },
    Verdict {
        winner: 2,
        scores: [8.3, 4.1],
        reason: "The lock keeps retries working; turning them off breaks three tests for flaky networks.",
    },
    Verdict {
        winner: 4,
        scores: [8.7, 7.2],
        reason: "Same safety in 2 files instead of 7 – the state machine is the bigger change for the same result.",
    },
    Verdict {
        winner: 7,
        scores: [3.8, 5.1],
        reason: "Neither stops the double charge; refunding at least gets the money back, the debounce does nothing for server retries.",
    },
    Verdict {
        winner: 0,
        scores: [9.2, 8.0],
        reason: "Both stop the second charge – the key needs no lock and no extra query on every checkout.",
    },
    Verdict {
        winner: 4,
        scores: [8.8, 4.6],
        reason: "Deduping the webhook prevents the second fulfilment; refunds after the fact still show customers two charges.",
    },
    Verdict {
        winner: 0,
        scores: [9.4, 8.6],
        reason: "The idempotency key stops the double charge before it happens; webhook dedupe only stops the second fulfilment. Ship the key – and keep the dedupe as a follow-up.",
    },
];

#[derive(Clone, Copy)]
struct Seat {
    key: u8,
    round: u8,
    index: u8,
    a: Option<u8>,
    b: Option<u8>,
    scores: Option<[f32; 2]>,
    winner: Option<u8>,
    ya: f32,
    yb: f32,
}

pub(super) struct JudgeBracketState {
    pub(super) auto: bool,
    ms: u32,
    epoch: u32,
    pin: Option<u8>,
}

impl JudgeBracketState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            ms: 0,
            epoch: 0,
            pin: None,
        }
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.ms = self.ms.saturating_add(50);
        if self.ms >= CYCLE {
            self.ms = 0;
            self.epoch = self.epoch.wrapping_add(1);
        }
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn revealed(step: u32) -> usize {
    if step < LEAD {
        0
    } else {
        ((step - LEAD) / PER).min(MATCHES as u32) as usize
    }
}

fn judging_ix(step: u32) -> Option<usize> {
    if step < LEAD {
        return None;
    }
    let at = (step - LEAD) / PER;
    if at < MATCHES as u32 {
        Some(at as usize)
    } else {
        None
    }
}

fn column_w() -> f32 {
    ((WIDTH - ROUND_GAP * 2.) / 3.).floor()
}

fn round_x(round: u8) -> f32 {
    round as f32 * (column_w() + ROUND_GAP)
}

fn seed_y(index: usize) -> f32 {
    (index / 2) as f32 * 100. + (index % 2) as f32 * 44. + SLOT_H / 2.
}

fn board(shown: usize) -> (Vec<Seat>, Option<u8>) {
    let mut who: Vec<Option<u8>> = (0..8).map(Some).collect();
    let mut ys: Vec<f32> = (0..8).map(seed_y).collect();
    let mut seats = Vec::with_capacity(MATCHES);
    let mut key = 0u8;
    for round in 0..3u8 {
        let pairs = who.len() / 2;
        let mut next_who = Vec::with_capacity(pairs);
        let mut next_y = Vec::with_capacity(pairs);
        for index in 0..pairs {
            let a = who[index * 2];
            let b = who[index * 2 + 1];
            let ya = ys[index * 2];
            let yb = ys[index * 2 + 1];
            let verdict = if a.is_some() && b.is_some() && (key as usize) < shown {
                Some(&VERDICTS[key as usize])
            } else {
                None
            };
            let winner = verdict.and_then(|v| {
                if Some(v.winner) == a || Some(v.winner) == b {
                    Some(v.winner)
                } else {
                    None
                }
            });
            seats.push(Seat {
                key,
                round,
                index: index as u8,
                a,
                b,
                scores: verdict.map(|v| v.scores),
                winner,
                ya,
                yb,
            });
            next_who.push(winner);
            next_y.push((ya + yb) / 2.);
            key += 1;
        }
        who = next_who;
        ys = next_y;
    }
    let champ = seats.last().and_then(|seat| seat.winner);
    (seats, champ)
}

fn shown_seat(seats: &[Seat], pin: Option<u8>, judging: Option<usize>, champ: Option<u8>) -> u8 {
    if let Some(pin) = pin {
        return pin;
    }
    if let Some(ix) = judging {
        if seats
            .get(ix)
            .is_some_and(|seat| seat.a.is_some() && seat.b.is_some() && seat.winner.is_none())
        {
            return ix as u8;
        }
    }
    if champ.is_some() {
        return (MATCHES - 1) as u8;
    }
    seats
        .iter()
        .rev()
        .find(|seat| seat.winner.is_some())
        .map(|seat| seat.key)
        .unwrap_or(0)
}

fn active_round(seats: &[Seat]) -> Option<usize> {
    (0..3).find(|round| {
        seats
            .iter()
            .any(|seat| seat.round == *round as u8 && seat.winner.is_none())
    })
}

fn side_who(seat: &Seat, side: u8) -> Option<u8> {
    if side == 0 { seat.a } else { seat.b }
}

fn seat_title(seat: &Seat, seats: &[Seat]) -> String {
    let count = seats
        .iter()
        .filter(|other| other.round == seat.round)
        .count();
    if count > 1 {
        format!("{} {}", ROUND_NAME[seat.round as usize], seat.index + 1)
    } else {
        ROUND_NAME[seat.round as usize].to_string()
    }
}

fn status_line(champ: Option<u8>, active: Option<usize>, judged: usize) -> String {
    if let Some(id) = champ {
        format!("{} wins", PEOPLE[id as usize].name)
    } else if let Some(round) = active {
        format!("{} · {judged}/{MATCHES}", ROUND_NAME[round])
    } else {
        format!("{judged}/{MATCHES}")
    }
}

fn slot(seat: &Seat, side: u8, shown: u8, wide: bool, epoch: u32, skin: Skin) -> AnyElement {
    let who = side_who(seat, side);
    let won = who.is_some() && seat.winner == who;
    let lost = who.is_some() && seat.winner.is_some() && !won;
    let champ = won && seat.round == 2;
    let pressed = seat.key == shown;
    let empty = who.is_none();
    let mut el = div()
        .relative()
        .w_full()
        .h(px(SLOT_H))
        .rounded(px(10.))
        .flex()
        .items_center();
    if empty {
        el = el
            .border_1()
            .border_dashed()
            .border_color(skin.dash)
            .bg(skin.hint);
    } else {
        let shadow = if pressed {
            hover_shadow(skin.clean)
        } else if lost {
            lost_shadow(skin.clean)
        } else if champ {
            champ_shadow(skin.clean)
        } else {
            card_shadow(skin.clean)
        };
        let bg = if lost && !skin.clean {
            skin.tray
        } else if lost {
            hue(0x00000000)
        } else {
            skin.card
        };
        el = el.bg(bg);
        if !shadow.is_empty() {
            el = el.shadow(shadow);
        }
        if !pressed {
            let hover = hover_shadow(skin.clean);
            el = el.hover(move |style| style.shadow(hover));
        }
    }
    if let Some(id) = who {
        let person = &PEOPLE[id as usize];
        let mut row = div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w_full()
            .h(px(SLOT_H))
            .flex()
            .items_center()
            .gap(px(7.))
            .pl(px(10.))
            .pr(px(9.))
            .child(maker_tile(person.maker, lost, skin))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(SLOT_H))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(12.5))
                    .line_height(px(SLOT_H))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if lost { skin.muted } else { skin.ink })
                    .child(person.name),
            );
        if champ {
            row = row.child(pop_cup(epoch, skin));
        }
        if wide {
            if let Some(scores) = seat.scores {
                row = row.child(score_chip(scores[side as usize], won, SLOT_H, 11.5, skin));
            } else if won && !champ {
                row = row.child(check_badge(skin));
            }
        }
        let body = if seat.round > 0 {
            row.with_animation(
                format!("jb-in-{epoch}-{}-{side}", seat.key),
                Animation::new(Duration::from_millis(420)).with_easing(ease_jb),
                |el, t| el.opacity(t.max(0.001)).left(px(-28. * (1. - t))),
            )
            .into_any_element()
        } else {
            row.into_any_element()
        };
        el = el.child(body);
    } else if seat.round == 0 && seat.winner.is_some() {
        el = el.child(
            div()
                .h(px(SLOT_H))
                .pl(px(10.))
                .pr(px(10.))
                .text_size(px(11.5))
                .line_height(px(SLOT_H))
                .text_color(skin.faint)
                .child("No opponent"),
        );
    }
    el.into_any_element()
}

fn match_card(
    seat: &Seat,
    shown: u8,
    wide: bool,
    epoch: u32,
    pin: Option<u8>,
    skin: Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let enabled = seat.a.is_some() || seat.b.is_some();
    let dim = pin.is_some() && pin != Some(seat.key);
    let mut card = div()
        .id(format!("jb-m-{}", seat.key))
        .absolute()
        .left(px(round_x(seat.round)))
        .top(px(seat.ya - SLOT_H / 2.))
        .w(px(column_w()))
        .h(px(seat.yb - seat.ya + SLOT_H))
        .flex()
        .flex_col()
        .justify_between()
        .opacity(if dim { 0.45 } else { 1. });
    if enabled {
        let key = seat.key;
        card = card
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                g.judge_bracket.auto = false;
                g.judge_bracket.pin = if g.judge_bracket.pin == Some(key) {
                    None
                } else {
                    Some(key)
                };
                cx.notify();
            }));
    }
    card.child(slot(seat, 0, shown, wide, epoch, skin))
        .child(slot(seat, 1, shown, wide, epoch, skin))
        .into_any_element()
}

fn round_label(round: usize, on: bool, skin: Skin) -> AnyElement {
    div()
        .absolute()
        .left(px(round_x(round as u8)))
        .top(px(-22.))
        .w(px(column_w()))
        .h(px(14.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(10.))
        .line_height(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if on { skin.muted } else { skin.faint })
        .child(ROUND_LABEL[round])
        .into_any_element()
}

fn bracket(
    seats: &[Seat],
    champ: Option<u8>,
    active: Option<usize>,
    shown: u8,
    wide: bool,
    epoch: u32,
    pin: Option<u8>,
    skin: Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut elbows = Vec::new();
    for seat in seats.iter().filter(|seat| seat.round < 2) {
        let x0 = round_x(seat.round) + column_w();
        let x1 = round_x(seat.round + 1);
        let y1 = (seat.ya + seat.yb) / 2.;
        for (side, y0) in [(0u8, seat.ya), (1, seat.yb)] {
            let who = side_who(seat, side);
            let kind = match seat.winner {
                Some(win) if who == Some(win) => 1,
                Some(_) => 2,
                None => 0,
            };
            elbows.push(Elbow {
                x0,
                y0,
                x1,
                y1,
                kind,
            });
        }
    }
    let mut view = div().relative().mt(px(22.)).w(px(WIDTH)).h(px(BRACKET_H));
    for round in 0..3 {
        view = view.child(round_label(round, active == Some(round), skin));
    }
    view = view.child(rails(elbows, WIDTH, BRACKET_H));
    if let Some(id) = champ {
        for seat in seats
            .iter()
            .filter(|seat| seat.round < 2 && seat.winner == Some(id))
        {
            let y0 = if seat.a == Some(id) { seat.ya } else { seat.yb };
            view = view.child(trace_rail(
                format!("jb-path-{epoch}-{}", seat.key),
                round_x(seat.round) + column_w(),
                y0,
                round_x(seat.round + 1),
                (seat.ya + seat.yb) / 2.,
                seat.round as u64 * 320,
                WIDTH,
                BRACKET_H,
            ));
        }
    }
    for seat in seats {
        view = view.child(match_card(seat, shown, wide, epoch, pin, skin, cx));
    }
    view.into_any_element()
}

fn output_block(id: String, text: &str, color: Hsla) -> AnyElement {
    let mut block = div()
        .id(id)
        .w_full()
        .max_h(px(72.))
        .rounded(px(4.))
        .overflow_y_scroll();
    for line in text.split('\n') {
        block = block.child(
            div()
                .w_full()
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(color)
                .whitespace_normal()
                .child(line.to_string()),
        );
    }
    block.into_any_element()
}

fn answer(seat: &Seat, side: u8, epoch: u32, skin: Skin) -> AnyElement {
    let who = side_who(seat, side);
    let person = who.map(|id| &PEOPLE[id as usize]);
    let won = who.is_some() && seat.winner == who;
    let lost = who.is_some() && seat.winner.is_some() && !won;
    let (top, x, bot, radius) = if skin.clean {
        (9., 10., 10., 9.)
    } else {
        (10., 12., 12., 12.)
    };
    let mut card = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .pt(px(top))
        .px(px(x))
        .pb(px(bot))
        .rounded(px(radius))
        .opacity(if lost { 0.6 } else { 1. });
    if skin.clean {
        card = card.bg(skin.well).shadow(inset_line(skin.line));
    } else {
        card = card.bg(skin.card).shadow(card_shadow(false));
    }
    let mut head = div()
        .flex()
        .items_center()
        .gap(px(7.))
        .w_full()
        .min_w(px(0.));
    if let Some(person) = person {
        head = head.child(maker_tile(person.maker, false, skin));
    }
    head = head.child(
        div()
            .flex_1()
            .min_w(px(0.))
            .h(px(18.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_size(px(12.5))
            .line_height(px(18.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(skin.ink)
            .child(person.map(|person| person.name).unwrap_or("To be decided")),
    );
    if won {
        head = head.child(pop_badge(
            "Winner",
            format!("jb-badge-{epoch}-{}-{side}", seat.key),
            skin,
        ));
    }
    if let Some(scores) = seat.scores {
        head = head.child(score_chip(scores[side as usize], won, 16., 11.5, skin));
    }
    card = card.child(head);
    if let Some(person) = person {
        card = card
            .child(
                div()
                    .w_full()
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .text_color(skin.faint)
                    .font_features(nums())
                    .whitespace_normal()
                    .child(person.meta.to_string()),
            )
            .child(output_block(
                format!("jb-out-{}-{side}", seat.key),
                person.output,
                skin.text,
            ));
    } else {
        let copy = if PEOPLE.is_empty() {
            "No attempts yet."
        } else {
            "Waits for the round before."
        };
        card = card.child(output_block(
            format!("jb-out-{}-{side}", seat.key),
            copy,
            skin.text,
        ));
    }
    card.into_any_element()
}

fn use_button(name: &str, skin: Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id("jb-use")
        .h(px(24.))
        .px(px(9.))
        .rounded(px(6.))
        .bg(skin.solid)
        .flex()
        .flex_shrink_0()
        .items_center()
        .text_size(px(12.))
        .line_height(px(24.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.on_solid)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|style| style.opacity(0.88))
        .on_click(cx.listener(|g, _, _, cx| {
            cx.stop_propagation();
            g.judge_bracket.ms = 0;
            g.judge_bracket.pin = None;
            g.judge_bracket.auto = true;
            g.judge_bracket.epoch = g.judge_bracket.epoch.wrapping_add(1);
            cx.notify();
        }))
        .child(format!("Use {name}"))
        .into_any_element()
}

fn live_pill(on: bool, epoch: u32, skin: Skin) -> AnyElement {
    let brand = if skin.clean { 0x006dcbf2 } else { 0x2f6bffff };
    let body = div()
        .flex_shrink_0()
        .ml_auto()
        .h(px(18.))
        .pl(px(4.))
        .pr(px(6.))
        .gap(px(4.))
        .rounded(px(4.))
        .bg(skin.brand_bg)
        .flex()
        .items_center()
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(skin.brand_fg)
        .whitespace_nowrap()
        .child(spinner(brand))
        .child("Judging");
    if on {
        body.with_animation(
            format!("jb-live-{epoch}"),
            Animation::new(Duration::from_millis(200)).with_easing(ease_css),
            |el, t| el.opacity(t.max(0.001)),
        )
        .into_any_element()
    } else {
        body.opacity(0.).into_any_element()
    }
}

fn header(
    champ: Option<u8>,
    active: Option<usize>,
    judged: usize,
    judging: Option<usize>,
    epoch: u32,
    skin: Skin,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .w_full()
        .px(px(2.))
        .pb(px(12.))
        .child(bracket_mark(skin.muted))
        .child(
            div()
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_size(px(13.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.strong)
                .child("Judge"),
        )
        .child(
            div()
                .flex_shrink_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(skin.muted)
                .child("Fix: customers charged twice when a payment is retried"),
        )
        .child(live_pill(judging.is_some(), epoch, skin))
        .child(
            div()
                .flex_shrink_0()
                .min_w(px(120.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.muted)
                .text_right()
                .whitespace_nowrap()
                .font_features(nums())
                .child(status_line(champ, active, judged)),
        )
        .into_any_element()
}

fn panel(
    seats: &[Seat],
    shown: u8,
    champ: Option<u8>,
    judging: Option<usize>,
    epoch: u32,
    skin: Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let seat = seats[shown as usize];
    let live = judging == Some(shown as usize)
        && seat.a.is_some()
        && seat.b.is_some()
        && seat.winner.is_none();
    let meta = if live {
        "Claude Opus is comparing…"
    } else if seat.winner.is_some() {
        "Judged by Claude Opus"
    } else {
        "Not judged yet"
    };
    let (pad_t, pad_x, pad_b, gap, radius) = if skin.clean {
        (12., 14., 12., 10., 12.)
    } else {
        (10., 4., 4., 8., 16.)
    };
    let mut head = div().flex().items_center().gap(px(8.)).w_full();
    if !skin.clean {
        head = head.px(px(8.));
    }
    head = head
        .child(
            div()
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_size(px(13.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.strong)
                .child(seat_title(&seat, seats)),
        )
        .child(
            div()
                .ml_auto()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.muted)
                .child(meta),
        );
    let mut versus = div()
        .flex()
        .w_full()
        .gap(px(if skin.clean { 8. } else { 4. }));
    for side in 0..2 {
        versus = versus.child(answer(&seat, side, epoch, skin));
    }
    let mut inner = div()
        .flex()
        .flex_col()
        .gap(px(gap))
        .pt(px(pad_t))
        .px(px(pad_x))
        .pb(px(pad_b))
        .w_full()
        .child(head)
        .child(versus);
    if seat.scores.is_some() {
        let mut reason = div()
            .w_full()
            .text_size(px(12.5))
            .line_height(px(18.))
            .text_color(skin.text)
            .whitespace_normal()
            .child(VERDICTS[seat.key as usize].reason.to_string());
        if !skin.clean {
            reason = reason.px(px(8.)).pt(px(2.)).pb(px(2.));
        }
        inner = inner.child(reason);
    }
    if let Some(id) = champ {
        if shown == (MATCHES - 1) as u8 {
            let mut actions = div().flex().justify_end().w_full();
            if !skin.clean {
                actions = actions.px(px(2.)).pb(px(2.));
            }
            inner = inner.child(actions.child(use_button(PEOPLE[id as usize].name, skin, cx)));
        }
    }
    let faded = inner.with_animation(
        format!("jb-panel-{epoch}-{shown}"),
        Animation::new(Duration::from_millis(220)).with_easing(ease_css),
        |el, t| el.opacity(t.max(0.001)),
    );
    let mut shell = div()
        .mt(px(18.))
        .w_full()
        .rounded(px(radius))
        .overflow_hidden();
    if skin.clean {
        shell = shell.bg(skin.card).shadow(card_shadow(true));
    } else {
        shell = shell.bg(skin.tray);
    }
    shell.child(faded).into_any_element()
}

pub(super) fn judge_bracket_view(
    state: &JudgeBracketState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = palette(look == Look::Clean);
    let step = state.ms / STEP;
    let (seats, champ) = board(revealed(step));
    let judging = judging_ix(step);
    let active = active_round(&seats);
    let judged = seats.iter().filter(|seat| seat.winner.is_some()).count();
    let shown = shown_seat(&seats, state.pin, judging, champ);
    div()
        .w(px(WIDTH))
        .flex()
        .flex_col()
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(skin.text)
        .child(header(champ, active, judged, judging, state.epoch, skin))
        .child(bracket(
            &seats,
            champ,
            active,
            shown,
            column_w() >= 176.,
            state.epoch,
            state.pin,
            skin,
            cx,
        ))
        .child(panel(&seats, shown, champ, judging, state.epoch, skin, cx))
        .into_any_element()
}

#[cfg(test)]
mod clock {
    use super::{
        CYCLE, MATCHES, STEP, active_round, board, column_w, judging_ix, revealed, shown_seat,
    };

    #[test]
    fn script_matches_the_web_interval() {
        assert_eq!(STEP, 900);
        assert_eq!(CYCLE, 27_900);
        assert_eq!(STEP % 50, 0);
        assert_eq!(revealed(0), 0);
        assert_eq!(judging_ix(0), None);
        assert_eq!(judging_ix(1), None);
        assert_eq!(revealed(2), 0);
        assert_eq!(judging_ix(2), Some(0));
        assert_eq!(revealed(3), 0);
        assert_eq!(revealed(4), 1);
        assert_eq!(judging_ix(4), Some(1));
        assert_eq!(revealed(14), 6);
        assert_eq!(judging_ix(14), Some(6));
        assert_eq!(revealed(16), MATCHES);
        assert_eq!(judging_ix(16), None);
        assert_eq!(revealed(29), MATCHES);
        assert_eq!(revealed(30), MATCHES);
        assert_eq!(judging_ix(30), None);
    }

    #[test]
    fn wide_stage_and_champion() {
        assert_eq!(column_w(), 208.);
        let (quiet, champ) = board(0);
        assert!(champ.is_none());
        assert_eq!(quiet[0].a, Some(0));
        assert_eq!(quiet[0].b, Some(1));
        assert!((quiet[0].ya - 20.).abs() < 0.01);
        assert!((quiet[0].yb - 64.).abs() < 0.01);
        assert!(quiet[4].a.is_none());
        assert_eq!(shown_seat(&quiet, None, None, None), 0);
        assert_eq!(active_round(&quiet), Some(0));
        let (done, champ) = board(MATCHES);
        assert_eq!(champ, Some(0));
        assert_eq!(done[0].winner, Some(0));
        assert_eq!(done[3].winner, Some(7));
        assert_eq!(done[6].winner, Some(0));
        assert_eq!(format!("{:.1}", done[4].scores.unwrap()[1]), "8.0");
        assert_eq!(format!("{:.1}", done[6].scores.unwrap()[0]), "9.4");
        assert!((done[6].ya - 92.).abs() < 0.01);
        assert!((done[6].yb - 292.).abs() < 0.01);
        assert_eq!(shown_seat(&done, None, None, champ), 6);
        assert_eq!(active_round(&done), None);
        assert_eq!(shown_seat(&done, Some(2), None, champ), 2);
    }
}
