//! Model rows and the detail card for Fallback Chain.
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::fallback_chain::*;
use super::fallback_chain_draw::*;
use super::gallery::Gallery;

pub(super) fn models(
    now: &Frame,
    skin: &Skin,
    epoch: u32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut col = div()
        .flex_shrink_0()
        .w(px(MODEL_W))
        .h(px(COL_H))
        .flex()
        .flex_col()
        .gap(px(10.));
    for i in 0..4 {
        col = col.child(model_card(i, now, skin, epoch, cx));
    }
    col.into_any_element()
}

fn model_card(
    i: usize,
    now: &Frame,
    skin: &Skin,
    epoch: u32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let spec = &SPECS[i];
    let row = now.rows[i];
    let clean = skin.clean;
    let name = if clean { 12.5 } else { 13. };
    let name_lh = if clean { 17. } else { 18. };
    let provider = if clean { 11. } else { 12. };
    let status_size = if clean { 11.5 } else { 12. };
    let meta = if clean { 11.5 } else { 12. };
    let meta_lh = if clean { 17. } else { 18. };
    let meta_w = if clean {
        FontWeight::NORMAL
    } else {
        FontWeight::MEDIUM
    };
    let trying = row.status == Status::Trying;
    let waiting = row.status == Status::Waiting;
    let (time_text, time_ink) = if going(row.status) {
        (fmt_time(row.ms), skin.ink)
    } else {
        ("–".into(), skin.faint)
    };
    let cost_text = if going(row.status) {
        fmt_cost(row.cost)
    } else {
        " ".into()
    };
    let mut face = div()
        .flex()
        .flex_1()
        .min_w_0()
        .h(px(60.))
        .items_center()
        .gap(px(10.))
        .child(logo_badge(i, spec.logo, row.status, skin))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(7.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .min_w_0()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .flex()
                                        .items_baseline()
                                        .gap(px(6.))
                                        .min_w_0()
                                        .child(
                                            div()
                                                .opacity(if waiting { 0.6 } else { 1. })
                                                .min_w_0()
                                                .child(clip(
                                                    spec.model,
                                                    name,
                                                    name_lh,
                                                    weight(clean),
                                                    skin.ink,
                                                )),
                                        )
                                        .child(div().flex_1().min_w_0().child(clip(
                                            spec.provider,
                                            provider,
                                            16.,
                                            FontWeight::NORMAL,
                                            skin.faint,
                                        ))),
                                )
                                .child(swap(
                                    format!("fbk-st-{epoch}-{i}-{}", status_key(row.status)),
                                    clip(
                                        status_line(spec, &row, i, now.started, now.phase),
                                        status_size,
                                        16.,
                                        FontWeight::NORMAL,
                                        status_ink(row.status, skin),
                                    ),
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_end()
                                .flex_shrink_0()
                                .child(shine(
                                    format!("fbk-mt-{epoch}-{i}"),
                                    trying,
                                    time_text,
                                    meta,
                                    meta_lh,
                                    meta_w,
                                    time_ink,
                                ))
                                .child(shine(
                                    format!("fbk-mc-{epoch}-{i}"),
                                    trying,
                                    cost_text,
                                    meta,
                                    16.,
                                    FontWeight::NORMAL,
                                    skin.muted,
                                )),
                        ),
                )
                .child(blocks(i, &row, skin, epoch)),
        );
    if row.status == Status::Skipped {
        face = face.opacity(0.5);
    }
    let shadow = match row.status {
        Status::Trying => halo(clean, skin.accent_soft, skin.accent_bg, clean),
        Status::Answered => halo(clean, skin.ok_soft, skin.ok_bg, clean),
        _ => card_shadow(clean),
    };
    hit(
        div()
            .relative()
            .h(px(60.))
            .pl(px(10.))
            .pr(px(12.))
            .flex()
            .items_center()
            .rounded(px(if clean { 10. } else { 12. }))
            .bg(hue(skin.card))
            .shadow(shadow),
        format!("fbk-m-{i}"),
        Tip::Model(i),
        cx,
    )
    .child(face)
    .into_any_element()
}

fn logo_badge(i: usize, logo: Glyph, status: Status, skin: &Skin) -> AnyElement {
    let (bg, fg, ring) = match status {
        Status::Trying => (skin.accent, skin.card, false),
        Status::Failed => (skin.fail, skin.card, false),
        Status::Answered => (skin.ok, skin.card, false),
        _ => (skin.card, skin.muted, true),
    };
    let mut badge = div()
        .absolute()
        .right(px(-5.))
        .bottom(px(-4.))
        .min_w(px(13.))
        .h(px(13.))
        .px(px(3.))
        .rounded(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(bg))
        .text_size(px(8.5))
        .line_height(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .font_features(nums())
        .text_color(hue(fg))
        .child(format!("{}", i + 1));
    if ring {
        badge = badge.shadow(badge_shadow(skin.clean));
    }
    div()
        .relative()
        .size(px(26.))
        .flex_shrink_0()
        .opacity(if status == Status::Waiting { 0.6 } else { 1. })
        .child(
            div()
                .size(px(26.))
                .rounded(px(7.))
                .bg(hue(skin.card))
                .shadow(card_shadow(skin.clean))
                .flex()
                .items_center()
                .justify_center()
                .child(glyph(logo, 14., skin.strong, skin.card)),
        )
        .child(badge)
        .into_any_element()
}

fn blocks(i: usize, row: &Live, skin: &Skin, epoch: u32) -> AnyElement {
    let ratio = (row.ms / LIMIT).clamp(0., 1.);
    let filled = (ratio * BLOCKS as f64).round() as usize;
    let quiet = matches!(row.status, Status::Waiting | Status::Skipped);
    let mut line = div()
        .w_full()
        .flex()
        .justify_between()
        .items_center()
        .gap(px(2.))
        .overflow_hidden();
    for n in 0..BLOCKS {
        let on = !quiet && n < filled;
        let head = row.status == Status::Trying && filled > 0 && n + 1 == filled;
        let (color, opacity) = if quiet {
            (skin.fill, 0.55)
        } else if !on {
            (skin.fill, 1.)
        } else {
            match row.status {
                Status::Trying => (skin.accent, 0.7),
                Status::Failed => (skin.fail_soft, 1.),
                Status::Answered => (skin.ok_soft, 1.),
                _ => (skin.fill, 1.),
            }
        };
        let bit = div()
            .w(px(5.))
            .h(px(5.))
            .flex_shrink_0()
            .rounded(px(1.25))
            .bg(hue(color))
            .opacity(opacity);
        line = line.child(if head {
            breathe(
                bit.bg(hue(skin.accent)),
                format!("fbk-head-{epoch}-{i}-{n}"),
                1400,
            )
        } else {
            bit.into_any_element()
        });
    }
    line.into_any_element()
}

pub(super) fn popover(
    tip: Tip,
    now: &Frame,
    skin: &Skin,
    epoch: u32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (x, top, bottom, above, key) = match tip {
        Tip::Request => (ROW_X, Some(191.), None, false, "req".to_string()),
        Tip::Response => (444., Some(191.), None, false, "res".to_string()),
        Tip::Model(i) => {
            let y = ROW_Y + i as f32 * 70.;
            if i < 2 {
                (230., Some(y + 68.), None, false, format!("m{i}"))
            } else {
                (230., None, Some(FLOW_H - y + 8.), true, format!("m{i}"))
            }
        }
    };
    let card = pop_card(tip, now, skin, cx);
    place_pop(
        x,
        top,
        bottom,
        above,
        format!("fbk-pop-{epoch}-{key}"),
        card,
    )
}

fn place_pop(
    x: f32,
    top: Option<f32>,
    bottom: Option<f32>,
    above: bool,
    id: String,
    card: AnyElement,
) -> AnyElement {
    let mut shell = div()
        .absolute()
        .left(px(x))
        .w(px(POP_W))
        .opacity(0.001)
        .child(card);
    if let Some(v) = top {
        shell = shell.top(px(v - 4.));
    }
    if let Some(v) = bottom {
        shell = shell.bottom(px(v - 4.));
    }
    shell
        .with_animations(
            id,
            vec![
                Animation::new(Duration::from_millis(140)),
                Animation::new(Duration::from_millis(220)).with_easing(ease_soft),
            ],
            move |el, ix, t| {
                let p = if ix == 0 { 0. } else { t };
                let shift = 4. * (1. - p);
                let o = if ix == 0 { 0.001 } else { t.max(0.001) };
                if above {
                    el.opacity(o).bottom(px(bottom.unwrap_or(0.) - shift))
                } else {
                    el.opacity(o).top(px(top.unwrap_or(0.) - shift))
                }
            },
        )
        .into_any_element()
}

fn pop_card(tip: Tip, now: &Frame, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let (logo, title, sub, badge, quote, rows, key) = match tip {
        Tip::Request => (
            Glyph::Hubspot,
            "HubSpot · Ticket #4821",
            "openrouter/auto".into(),
            None,
            Some(REQ_QUOTE),
            vec![
                fact("Input", "1,284 tokens", false),
                fact("Order", "Cheapest first, 5s each", false),
                fact("Tried so far", format!("{} of 4", now.started), false),
            ],
            "req",
        ),
        Tip::Response => {
            let (sub, badge, quote) = match now.phase {
                Phase::Answered => (
                    format!("from {}", SPECS[now.answered.unwrap_or(0)].model),
                    Some(("Delivered", Status::Answered)),
                    Some(RES_QUOTE),
                ),
                Phase::Failed => (
                    "No model answered".into(),
                    Some(("Failed", Status::Failed)),
                    None,
                ),
                _ => (
                    "Waiting for an answer".into(),
                    Some(("Pending", Status::Waiting)),
                    None,
                ),
            };
            let mut rows = vec![
                fact("Total time", fmt_time(now.time), false),
                fact("Total cost", fmt_cost(now.cost), false),
                fact("Attempts", format!("{} of 4", now.started), false),
            ];
            if now.phase == Phase::Answered {
                rows.push(fact("Output", "412 tokens", false));
            }
            (
                Glyph::Slack,
                "Slack · #support-escalations",
                sub,
                badge,
                quote,
                rows,
                "res",
            )
        }
        Tip::Model(i) => {
            let spec = &SPECS[i];
            let row = now.rows[i];
            let mut rows = vec![
                fact("Model", spec.model, false),
                fact(
                    "Time",
                    if going(row.status) {
                        format!("{} of 5.0s", fmt_time(row.ms))
                    } else {
                        "up to 5.0s".into()
                    },
                    false,
                ),
            ];
            if going(row.status) {
                rows.push(fact("Cost", fmt_cost(row.cost), false));
            }
            if row.done && !spec.after.is_empty() {
                rows.push(fact(spec.after, spec.after_v, false));
            }
            rows.push(fact("Price", spec.price, false));
            if row.status == Status::Failed {
                let why = if spec.reason.is_empty() {
                    "Failed"
                } else {
                    spec.reason
                };
                rows.push(fact("Why", why, true));
            }
            (
                spec.brand,
                spec.provider,
                spec.region.into(),
                Some((badge_word(row.status), row.status)),
                None,
                rows,
                "model",
            )
        }
    };
    let key = match tip {
        Tip::Model(i) => format!("m{i}"),
        _ => key.into(),
    };
    let clean = skin.clean;
    let quote_size = if clean { 12. } else { 13. };
    let quote_lh = if clean { 17. } else { 19. };
    let quote_pad = if clean { (8., 10.) } else { (9., 11.) };
    let row_size = if clean { 12. } else { 13. };
    let row_lh = if clean { 16. } else { 18. };
    let rule = if clean { 0.5 } else { 1. };
    let mut body = div()
        .w(px(POP_W))
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(if clean { 12. } else { 16. }))
        .bg(hue(skin.card))
        .shadow(pop_shadow(clean))
        .child(pop_head(logo, title, &sub, badge, skin));
    if let Some(quote) = quote {
        body = body.child(
            div()
                .px(px(quote_pad.1))
                .py(px(quote_pad.0))
                .rounded(px(if clean { 8. } else { 10. }))
                .bg(hue(skin.idle))
                .child(
                    div()
                        .overflow_hidden()
                        .max_h(px(quote_lh * 3.))
                        .text_size(px(quote_size))
                        .line_height(px(quote_lh))
                        .text_color(hue(skin.text))
                        .child(quote),
                ),
        );
    }
    let mut facts = div().flex().flex_col().gap(px(5.)).pt(px(10.));
    for (n, row) in rows.iter().enumerate() {
        facts = facts.child(pop_row(row, n, row_size, row_lh, skin));
    }
    body = body.child(
        div()
            .flex()
            .flex_col()
            .child(div().h(px(rule)).bg(hue(skin.line)))
            .child(facts),
    );
    body.id(format!("fbk-pop-hit-{key}"))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.fallback_chain.auto = false;
            g.fallback_chain.pin = Some(tip);
            cx.notify();
        }))
        .into_any_element()
}

fn fact(label: &'static str, value: impl Into<String>, bad: bool) -> Row {
    Row {
        label,
        value: value.into(),
        bad,
    }
}

fn pop_head(
    logo: Glyph,
    title: &str,
    sub: &str,
    badge: Option<(&str, Status)>,
    skin: &Skin,
) -> AnyElement {
    let clean = skin.clean;
    let title_size = if clean { 12.5 } else { 13. };
    let title_lh = if clean { 17. } else { 18. };
    let mut head = div()
        .flex()
        .items_center()
        .gap(px(9.))
        .min_w_0()
        .child(
            div()
                .size(px(28.))
                .flex_shrink_0()
                .rounded(px(8.))
                .bg(hue(skin.card))
                .shadow(card_shadow(clean))
                .flex()
                .items_center()
                .justify_center()
                .child(glyph(logo, 16., skin.strong, skin.card)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(clip(
                    title,
                    title_size,
                    title_lh,
                    weight(clean),
                    skin.strong,
                ))
                .child(clip(sub, 11.5, 16., FontWeight::NORMAL, skin.muted)),
        );
    if let Some((text, tone)) = badge {
        let (bg, fg) = tone_ink(tone, skin);
        let h = if clean { 20. } else { 22. };
        let pad = if clean { 7. } else { 8. };
        head = head.child(
            div()
                .h(px(h))
                .px(px(pad))
                .flex_shrink_0()
                .rounded(px(if clean { 6. } else { 7. }))
                .bg(hue(bg))
                .flex()
                .items_center()
                .text_size(px(if clean { 11. } else { 12. }))
                .line_height(px(h))
                .font_weight(weight(clean))
                .text_color(hue(fg))
                .whitespace_nowrap()
                .child(text.to_string()),
        );
    }
    head.into_any_element()
}

fn pop_row(row: &Row, index: usize, size: f32, lh: f32, skin: &Skin) -> AnyElement {
    div()
        .id(format!("fbk-row-{index}-{}", row.label.len()))
        .flex()
        .items_baseline()
        .gap(px(12.))
        .min_w_0()
        .text_size(px(size))
        .line_height(px(lh))
        .child(
            div()
                .flex_shrink_0()
                .text_color(hue(skin.muted))
                .child(row.label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .max_h(px(lh * 3.))
                .text_right()
                .font_features(nums())
                .text_color(hue(if row.bad { skin.fail } else { skin.ink }))
                .child(row.value.clone()),
        )
        .into_any_element()
}
