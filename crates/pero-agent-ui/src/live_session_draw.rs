macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
// Files, the composer, the team plan, shared context, and the pixel marks.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::live_session::{ALL, ATTS, BEAT_MS, DELAYS, LIMIT, MARKS, MARK_COLOR, NOTES, PARTS, STEPS, card_shadow, cursor, fmt_clock, fmt_step, fmt_tok, hue, live_dot, phase_of, pop_shadow, shell, who, LiveSessionState, Note, Skin};

pub(crate) fn to_line(note: &Note, sk: &Skin) -> AnyElement {
    let label = if note.to == ALL { "everyone" } else { who(note.to) };
    let mut name = div()
        .flex().items_center().gap(px(6.))
        .text_size(px(11.5)).line_height(px(16.))
        .child(div().mr(px(-1.)).text_color(hue(sk.muted)).child("to"));
    if note.to == ALL {
        name = name.child(div().font_weight(FontWeight::MEDIUM).text_color(hue(sk.text)).child(label));
    } else {
        name = name.child(
            div().ml(px(8.)).flex().items_center().gap(px(6.))
                .child(mark(&format!("to-{}", note.to), note.to, false, 0.8, sk.ink))
                .child(div().font_weight(FontWeight::MEDIUM).text_color(hue(sk.text)).child(label)),
        );
    }
    div()
        .pt(px(4.)).pr(px(10.)).pb(px(4.)).pl(px(8.))
        .rounded(px(8.)).bg(hue(sk.well))
        .child(name)
        .into_any_element()
}

pub(crate) fn chips(index: usize, note: &Note, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().flex().flex_wrap().gap(px(6.)).pt(px(1.));
    for att in note.atts {
        let att = *att;
        let item = &ATTS[att as usize];
        let mut chip = div()
            .id(format!("ls-file-{index}-{att}"))
            .h(px(24.))
            .pl(px(7.))
            .pr(px(8.))
            .rounded(px(7.))
            .flex()
            .items_center()
            .gap(px(5.))
            .text_size(px(12.))
            .line_height(px(24.))
            .text_color(hue(sk.text))
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.live_session.auto = false;
                g.live_session.preview = Some(att);
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                div().size(px(12.)).rounded(px(2.)).border_1().border_color(hue(sk.muted)),
            )
            .child(item.label);
        chip = if sk.clean {
            chip.bg(hue(sk.well))
        } else {
            chip.bg(hue(sk.card)).shadow(card_shadow(false))
        };
        row = row.child(chip);
    }
    row.into_any_element()
}

pub(crate) fn details(note: &Note, sk: &Skin) -> AnyElement {
    let mut card = div()
        .max_w(px(560.))
        .pt(px(10.))
        .px(px(12.))
        .pb(px(12.))
        .rounded(px(12.))
        .bg(hue(sk.card))
        .shadow(pop_shadow(sk.clean))
        .flex()
        .flex_col()
        .gap(px(10.));
    if !note.facts.is_empty() {
        let mut facts = div().flex().flex_wrap().gap_x(px(20.)).gap_y(px(6.));
        for (label, value) in note.facts {
            facts = facts.child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(10.))
                            .line_height(px(16.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(hue(sk.muted))
                            .child(label.to_uppercase()),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .line_height(px(18.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(hue(sk.ink))
                            .child(*value),
                    ),
            );
        }
        card = card.child(facts);
    }
    if !note.items.is_empty() {
        let mut list = div().flex().flex_col().gap(px(2.));
        if !note.facts.is_empty() {
            list = list.pt(px(8.)).shadow(vec![BoxShadow::new(px(0.), px(0.5), hue(0x0000000f)).inset()]);
        }
        for (label, detail) in note.items {
            list = list.child(
                div()
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .size(px(20.))
                            .rounded(px(5.))
                            .bg(hue(sk.card))
                            .shadow(card_shadow(sk.clean))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .size(px(6.))
                                    .rounded(px(2.))
                                    .bg(hue(sk.faint)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .line_height(px(26.))
                            .text_color(hue(sk.ink))
                            .child(*label),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(12.))
                            .line_height(px(26.))
                            .text_color(hue(sk.muted))
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(*detail),
                    ),
            );
        }
        card = card.child(list);
    }
    card.into_any_element()
}

pub(crate) fn composer(state: &LiveSessionState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut write = div()
        .id("ls-compose")
        .mt(px(if sk.clean { 6. } else { 4. }))
        .p(px(10.))
        .pt(px(12.))
        .rounded(px(16.))
        .bg(hue(sk.card))
        .shadow(card_shadow(sk.clean))
        .flex()
        .flex_col()
        .gap(px(8.))
        .cursor_pointer()
        .on_click(cx.listener(|g, _, _, cx| {
            g.live_session.auto = false;
            cx.notify();
        }));
    if let Some(reply) = state.reply {
        let note = &NOTES[reply as usize];
        write = write.child(
            div()
                .pt(px(5.)).pr(px(10.)).pb(px(6.)).pl(px(8.))
                .rounded(px(8.)).bg(hue(sk.well))
                .flex().flex_col().gap(px(1.))
                .child(
                    div()
                        .flex().items_center().gap(px(6.))
                        .text_size(px(11.5)).line_height(px(16.))
                        .font_weight(FontWeight::MEDIUM).text_color(hue(sk.text))
                        .child(div().mr(px(-1.)).font_weight(FontWeight::NORMAL).text_color(hue(sk.muted)).child("to"))
                        .child(mark(&format!("draft-{reply}"), note.from, false, 0.8, sk.ink))
                        .child(who(note.from))
                        .child(
                            div()
                                .id("ls-unreply").ml_auto().size(px(18.))
                                .flex().items_center().justify_center()
                                .rounded(px(5.)).text_size(px(14.)).line_height(px(18.))
                                .text_color(hue(sk.muted)).cursor_pointer()
                                .on_click(cx.listener(|g, _, _, cx| {
                                    g.live_session.auto = false;
                                    g.live_session.reply = None;
                                    cx.stop_propagation();
                                    cx.notify();
                                }))
                                .child("×"),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.)).line_height(px(17.)).text_color(hue(sk.muted))
                        .overflow_hidden().text_ellipsis().whitespace_nowrap()
                        .child(note.text),
                ),
        );
    }
    let addressed = state
        .reply
        .map(|i| who(NOTES[i as usize].from))
        .unwrap_or("everyone");
    write.child(
        div()
            .min_h(px(40.))
            .px(px(4.))
            .text_size(px(sk.font))
            .line_height(px(20.))
            .text_color(hue(sk.faint))
            .child("Message the agents – @ to name one"),
    )
    .child(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .id("ls-at")
                    .size(px(28.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(14.))
                    .line_height(px(28.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(hue(sk.muted))
                    .cursor_pointer()
                    .on_click(cx.listener(|g, _, _, cx| {
                        g.live_session.auto = false;
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .child("@"),
            )
            .child(if let Some(reply) = state.reply {
                let from = NOTES[reply as usize].from;
                div().flex_1().flex().items_center().gap(px(8.)).text_size(px(12.)).line_height(px(16.))
                    .child(div().text_color(hue(sk.muted)).child("to"))
                    .child(
                        div().flex().items_center().gap(px(5.))
                            .child(mark(&format!("for-{from}"), from, false, 0.8, sk.ink))
                            .child(div().text_color(hue(sk.text)).child(addressed)),
                    )
                    .into_any_element()
            } else {
                div().flex_1().text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.muted)).child("to everyone").into_any_element()
            })
            .child(
                div()
                    .size(px(28.))
                    .rounded_full()
                    .bg(hue(sk.fill))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(14.))
                    .line_height(px(28.))
                    .text_color(hue(sk.faint))
                    .child("↑"),
            ),
    )
    .into_any_element()
}

pub(crate) fn preview(state: &LiveSessionState, sk: &Skin, cx: &mut Context<Gallery>) -> Option<AnyElement> {
    let att = state.preview?;
    let item = &ATTS[att as usize];
    let body = if item.kind == 2 {
        sheet(item.preview, sk)
    } else {
        div()
            .text_size(px(if item.kind == 3 || item.kind == 1 { 12. } else { sk.font }))
            .line_height(px(if item.kind == 3 { 19. } else { 20. }))
            .text_color(hue(sk.text))
            .whitespace_normal()
            .font_family(if item.kind == 3 { "Menlo" } else { "Inter" })
            .child(item.preview)
            .into_any_element()
    };
    Some(
        div()
            .id("ls-scrim")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .rounded(px(if sk.clean { 0. } else { 20. }))
            .bg(hue(sk.scrim))
            .flex()
            .items_center()
            .justify_center()
            .py(px(24.))
            .px(px(16.))
            .cursor_pointer()
            .on_click(cx.listener(|g, _, _, cx| {
                g.live_session.auto = false;
                g.live_session.preview = None;
                cx.notify();
            }))
            .child(
                div()
                    .id("ls-window")
                    .w_full()
                    .max_w(px(560.))
                    .max_h(px(440.))
                    .rounded(px(14.))
                    .bg(hue(sk.card))
                    .shadow(pop_shadow(sk.clean))
                    .overflow_hidden()
                    .cursor_default()
                    .on_click(cx.listener(|_, _, _, cx| {
                        cx.stop_propagation();
                    }))
                    .child(
                        div()
                            .py(px(12.))
                            .pr(px(12.))
                            .pl(px(14.))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .shadow(vec![BoxShadow::new(px(0.), px(0.5), hue(sk.line))])
                            .child(
                                div()
                                    .size(px(28.))
                                    .rounded(px(8.))
                                    .bg(hue(sk.well))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div().size(px(14.)).rounded(px(2.)).border_1().border_color(hue(sk.muted)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(hue(sk.ink))
                                            .child(item.label),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .line_height(px(16.))
                                            .text_color(hue(sk.muted))
                                            .child(item.meta),
                                    ),
                            )
                            .child(
                                div()
                                    .id("ls-prev-x")
                                    .size(px(28.))
                                    .rounded(px(8.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(16.))
                                    .line_height(px(28.))
                                    .text_color(hue(sk.muted))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|g, _, _, cx| {
                                        g.live_session.auto = false;
                                        g.live_session.preview = None;
                                        cx.stop_propagation();
                                        cx.notify();
                                    }))
                                    .child("×"),
                            ),
                    )
                    .child(
                        div()
                            .id("ls-prev-body")
                            .max_h(px(380.))
                            .overflow_y_scroll()
                            .pt(px(12.))
                            .px(px(14.))
                            .pb(px(14.))
                            .child(body),
                    ),
            )
            .into_any_element(),
    )
}

fn sheet(text: &str, sk: &Skin) -> AnyElement {
    let mut col = div().flex().flex_col();
    for (row, line) in text.lines().enumerate() {
        let mut cells = div().flex().gap(px(10.));
        for (col_i, cell) in line.split(',').enumerate() {
            let mut item = div().w(px(78.)).text_size(px(12.5)).child(cell.to_string());
            if row == 0 {
                item = item.text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(hue(sk.muted)).pb(px(6.));
            } else {
                item = item.py(px(7.)).shadow(vec![BoxShadow::new(px(0.), px(0.5), hue(sk.line)).inset()]);
                item = if col_i == 0 {
                    item.font_weight(FontWeight::MEDIUM).text_color(hue(sk.ink))
                } else {
                    item.text_color(hue(sk.text))
                };
            }
            cells = cells.child(item);
        }
        col = col.child(cells);
    }
    col.into_any_element()
}

pub(crate) fn plan(state: &LiveSessionState, sk: &Skin) -> AnyElement {
    let j = cursor(state.clock);
    let done = STEPS.iter().filter(|step| phase_of(step, j) == 2).count();
    let step_n = (done + 1).min(STEPS.len());
    let body = div()
        .font_family("Inter")
        .text_size(px(if sk.clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(hue(sk.plan_text))
        .child(plan_head(state, sk, step_n))
        .child(plan_list(state, sk, j));
    shell(sk, body.into_any_element())
}

fn plan_head(state: &LiveSessionState, sk: &Skin, step_n: usize) -> AnyElement {
    let label = format!("Running · {}", fmt_clock(state.age));
    let mut state_pill = div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(7.))
        .text_size(px(if sk.clean { 12. } else { 12.5 }))
        .line_height(px(if sk.clean { 16. } else { 26. }))
        .text_color(hue(sk.plan_text))
        .child(live_dot("ls-plan", sk.accent, 1600))
        .child(label);
    if !sk.clean {
        state_pill = state_pill
            .h(px(26.))
            .px(px(10.))
            .rounded_full()
            .bg(hue(sk.chip))
            .font_weight(FontWeight::MEDIUM);
    }
    div()
        .pt(px(if sk.clean { 12. } else { 14. }))
        .pr(px(if sk.clean { 12. } else { 14. }))
        .pb(px(12.))
        .pl(px(if sk.clean { 14. } else { 16. }))
        .flex()
        .items_center()
        .gap(px(if sk.clean { 10. } else { 12. }))
        .child(
            div()
                .w(px(16.))
                .text_size(px(14.))
                .line_height(px(16.))
                .text_color(hue(sk.accent))
                .child("✦"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(hue(if sk.clean { sk.strong } else { sk.ink }))
                        .child("Team plan"),
                )
                .child(
                    div()
                        .text_size(px(if sk.clean { 12. } else { 12.5 }))
                        .line_height(px(if sk.clean { 16. } else { 18. }))
                        .text_color(hue(sk.plan_muted))
                        .child(format!("4 agents · Step {step_n} of 5")),
                ),
        )
        .child(state_pill)
        .into_any_element()
}

fn plan_list(state: &LiveSessionState, sk: &Skin, j: usize) -> AnyElement {
    let mut rows = Vec::new();
    for (index, step) in STEPS.iter().enumerate() {
        let phase = phase_of(step, j);
        let faded = state.filter.is_some_and(|agent| agent != step.agent);
        let time = if phase == 2 {
            fmt_step((step.to - step.from) as f32 * BEAT_MS)
        } else if phase == 1 {
            fmt_step(state.age - step.from as f32 * BEAT_MS)
        } else {
            String::new()
        };
        let title_color = match phase {
            2 => sk.plan_text,
            1 => sk.ink,
            _ => sk.plan_muted,
        };
        let icon = if phase == 2 {
            check(if sk.clean { sk.accent } else { sk.ink }, index, state.loop_n)
        } else if phase == 1 {
            spinner((state.spin / 900.).rem_euclid(1.), sk.accent)
        } else {
            pending(sk.faint)
        };
        let title = div()
            .flex_1()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_color(hue(title_color))
            .child(step.title);
        let title = if phase == 1 {
            title.font_weight(FontWeight::MEDIUM).with_animation(
                format!("ls-shimmer-{index}"),
                Animation::new(Duration::from_millis(2200)).repeat(),
                |el, t| el.opacity(0.72 + 0.28 * (((t * TAU).sin() + 1.) * 0.5)),
            ).into_any_element()
        } else {
            title.into_any_element()
        };
        let mut row = div()
            .relative()
            .py(px(if sk.clean { 5. } else { 6. }))
            .flex()
            .items_center()
            .gap(px(if sk.clean { 10. } else { 12. }))
            .opacity(if faded { 0.4 } else { 1. })
            .child(icon)
            .child(title)
            .child(
                div()
                    .text_size(px(if sk.clean { 12. } else { 12.5 }))
                    .line_height(px(16.))
                    .text_color(hue(sk.faint))
                    .child(time),
            );
        if index + 1 != STEPS.len() {
            row = row.child(
                div()
                    .absolute()
                    .left(px(7.5))
                    .top(px(if sk.clean { 25. } else { 27. }))
                    .bottom(px(-3.))
                    .w(px(if sk.clean { 0.5 } else { 1. }))
                    .bg(hue(sk.rail)),
            );
        }
        rows.push(row.into_any_element());
    }
    let mut list = div()
        .pt(px(10.))
        .pr(px(if sk.clean { 14. } else { 16. }))
        .pb(px(if sk.clean { 12. } else { 14. }))
        .pl(px(if sk.clean { 14. } else { 16. }))
        .flex()
        .flex_col();
    list = if sk.clean {
        list.shadow(vec![BoxShadow::new(px(0.), px(0.5), hue(0x0000000f)).inset()])
    } else {
        list.border_t_1().border_color(hue(sk.line))
    };
    list.children(rows).into_any_element()
}

pub(crate) fn context(state: &LiveSessionState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let used: f32 = state.shown.iter().sum();
    let pct = (used / LIMIT * 100.).round() as u32;
    let (big, of) = if let Some(part) = state.hover {
        (state.shown[part as usize], PARTS[part as usize].to_string())
    } else {
        (used, format!("of {} tokens", fmt_tok(LIMIT)))
    };
    let caption = if let Some(part) = state.hover {
        let share = if LIMIT > 0. {
            (state.shown[part as usize] / LIMIT * 100.).round() as u32
        } else {
            0
        };
        format!("{} · {share}%", PARTS[part as usize])
    } else {
        format!("{} free", fmt_tok((LIMIT - used).max(0.)))
    };
    let row_h = if sk.clean { 32. } else { 30. };
    let mut parts = div().mt(px(if sk.clean { 10. } else { 8. })).flex().flex_col();
    for index in 0..5 {
        let hot = state.hover == Some(index as u8);
        let dim = state.hover.is_some_and(|part| part != index as u8);
        parts = parts.child(
            div()
                .id(format!("ls-part-{index}"))
                .h(px(row_h))
                .px(px(8.))
                .mx(px(-8.))
                .rounded(px(if sk.clean { 6. } else { 10. }))
                .flex()
                .items_center()
                .gap(px(if sk.clean { 10. } else { 9. }))
                .bg(hue(if hot { sk.hot } else { 0x00000000 }))
                .opacity(if dim { if sk.clean { 0.5 } else { 0.55 } } else { 1. })
                .cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.live_session.auto = false;
                    g.live_session.hover = if g.live_session.hover == Some(index as u8) {
                        None
                    } else {
                        Some(index as u8)
                    };
                    cx.notify();
                }))
                .child(
                    div()
                        .size(px(if sk.clean { 8. } else { 7. }))
                        .rounded(px(if sk.clean { 2. } else { 1.82 }))
                        .bg(hue(sk.parts[index])),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(13.))
                        .line_height(px(row_h))
                        .text_color(hue(if sk.clean { sk.cw_ink } else { sk.cw_text }))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(PARTS[index]),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(row_h))
                        .text_color(hue(if !sk.clean || hot { sk.cw_ink } else { sk.cw_text }))
                        .child(fmt_tok(state.shown[index])),
                ),
        );
    }
    let body = div()
        .font_family("Inter")
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(hue(sk.cw_ink))
        .pt(px(if sk.clean { 14. } else { 12. }))
        .px(px(if sk.clean { 16. } else { 14. }))
        .pb(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(hue(if sk.clean { sk.strong } else { sk.cw_text }))
                        .child("Shared context"),
                )
                .child(if sk.clean {
                    div().h(px(20.)).px(px(6.)).rounded(px(5.)).bg(hue(0x0000000f))
                        .flex().items_center().gap(px(5.))
                        .text_size(px(11.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM)
                        .text_color(hue(sk.cw_text))
                        .child(div().size(px(12.)).rounded(px(3.)).bg(hue(0xd97757ff)))
                        .child("Opus 5.5").into_any_element()
                } else {
                    div().h(px(20.)).pl(px(6.)).pr(px(7.)).rounded(px(5.)).bg(hue(sk.hot))
                        .flex().items_center().gap(px(5.))
                        .text_size(px(11.)).line_height(px(20.)).font_family("Menlo")
                        .text_color(hue(sk.cw_muted))
                        .child(div().size(px(12.)).rounded(px(3.)).bg(hue(0xd97757ff)))
                        .child("Opus 5.5").into_any_element()
                }),
        )
        .child(
            div()
                .mt(px(if sk.clean { 10. } else { 8. }))
                .flex()
                .items_center()
                .gap(px(if sk.clean { 8. } else { 7. }))
                .child(
                    div()
                        .text_size(px(24.))
                        .line_height(px(if sk.clean { 32. } else { 30. }))
                        .font_weight(if sk.clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(hue(if sk.clean { sk.strong } else { sk.cw_ink }))
                        .child(fmt_tok(big)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .pt(px(if sk.clean { 4. } else { 0. }))
                        .text_size(px(if sk.clean { 12. } else { 12.5 }))
                        .line_height(px(if sk.clean { 16. } else { 20. }))
                        .text_color(hue(sk.cw_muted))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(of),
                )
                .child(if sk.clean {
                    div().h(px(20.)).px(px(6.)).rounded(px(5.)).bg(hue(0x0000000f))
                        .flex().items_center()
                        .text_size(px(12.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM)
                        .text_color(hue(sk.cw_text))
                        .child(format!("{pct}%")).into_any_element()
                } else {
                    div().text_size(px(12.5)).line_height(px(20.)).text_color(hue(sk.cw_muted))
                        .child(format!("{pct}%")).into_any_element()
                }),
        )
        .child(cells(&state.shown, state.hover, sk))
        .child(parts)
        .child(if sk.clean {
            div().h(px(44.)).pl(px(16.)).pr(px(8.)).flex().items_center()
                .text_size(px(12.)).line_height(px(44.)).text_color(hue(sk.cw_muted))
                .shadow(vec![BoxShadow::new(px(0.), px(0.5), hue(0x0000000f)).inset()])
                .child(caption).into_any_element()
        } else {
            div().min_h(px(38.)).pt(px(4.)).pl(px(10.)).pr(px(4.)).flex().items_center()
                .text_size(px(12.5)).line_height(px(20.)).text_color(hue(sk.cw_muted))
                .child(caption).into_any_element()
        });
    shell(sk, body.into_any_element())
}

fn cells(shown: &[f32; 5], hover: Option<u8>, sk: &Skin) -> AnyElement {
    let slots = assign(shown);
    let cell = if sk.clean { 9. } else { 266. / 30. };
    let radius = if sk.clean { 2. } else { cell * 0.26 };
    let mut grid = div().mt(px(10.)).flex().flex_col().gap(px(2.));
    for row in 0..4 {
        let mut line = div().flex().gap(px(2.));
        for col in 0..30 {
            let slot = slots[row * 30 + col];
            let (color, opacity) = match slot {
                Some(part) => {
                    let dim = hover.is_some_and(|hot| hot != part);
                    (
                        sk.parts[part as usize],
                        if dim {
                            if sk.clean { 0.25 } else { 0.22 }
                        } else {
                            1.
                        },
                    )
                }
                None => (sk.free, 1.),
            };
            line = line.child(
                div()
                    .size(px(cell))
                    .rounded(px(radius))
                    .bg(hue(color))
                    .opacity(opacity),
            );
        }
        grid = grid.child(line);
    }
    grid.into_any_element()
}

fn assign(shown: &[f32; 5]) -> [Option<u8>; 120] {
    let mut out = [None; 120];
    let per = LIMIT / 120.;
    let mut cursor = 0usize;
    let mut cumulative = 0.;
    for (index, tokens) in shown.iter().enumerate() {
        if *tokens <= 0. {
            continue;
        }
        cumulative += *tokens;
        let end = ((cumulative / per).round() as usize)
            .max(cursor + 1)
            .min(120);
        for slot in cursor..end {
            out[slot] = Some(index as u8);
        }
        cursor = end;
    }
    out
}

pub(crate) fn mark(key: &str, who: i8, busy: bool, scale: f32, ink: u32) -> AnyElement {
    let cells = if who < 0 {
        [1u8; 9]
    } else {
        MARKS
            .get(who as usize)
            .copied()
            .unwrap_or([1, 0, 1, 0, 1, 0, 1, 0, 1])
    };
    let color = if who < 0 {
        ink
    } else {
        MARK_COLOR.get(who as usize).copied().unwrap_or(0x00000052)
    };
    let box_px = 16. * scale;
    let cell = 3. * scale;
    let gap = 1.5 * scale;
    let origin = (box_px - (cell * 3. + gap * 2.)) * 0.5;
    let mut grid = div().relative().flex_shrink_0().size(px(box_px));
    for i in 0..9 {
        let on = cells[i] == 1;
        if !on && !busy {
            continue;
        }
        let x = origin + (i % 3) as f32 * (cell + gap);
        let y = origin + (i / 3) as f32 * (cell + gap);
        let dot = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(cell))
            .rounded(px(0.75 * scale))
            .bg(hue(color));
        let drawn = if busy && on {
            let delay = DELAYS[i] / 1200.;
            dot.with_animation(
                format!("ls-px-{key}-{i}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| {
                    let u = (t + delay).rem_euclid(1.);
                    let o = if u < 0.5 {
                        1. - 0.8 * (u / 0.5)
                    } else {
                        0.2 + 0.8 * ((u - 0.5) / 0.5)
                    };
                    el.opacity(o)
                },
            )
            .into_any_element()
        } else if busy {
            dot.opacity(0.16).into_any_element()
        } else {
            dot.into_any_element()
        };
        grid = grid.child(drawn);
    }
    grid.into_any_element()
}

pub(crate) fn writing(key: &str, color: u32, size: f32) -> AnyElement {
    let word = ['W', 'r', 'i', 't', 'i', 'n', 'g', '\u{2026}'];
    let mut row = div()
        .flex()
        .items_center()
        .text_size(px(size))
        .text_color(hue(color));
    for (i, ch) in word.iter().enumerate() {
        let shift = i as f32 / word.len() as f32;
        row = row.child(
            div()
                .with_animation(
                    format!("ls-w-{key}-{i}"),
                    Animation::new(Duration::from_millis(1600)).repeat(),
                    move |el, t| {
                        let d = ((t - shift * 0.55).rem_euclid(1.) - 0.18).abs();
                        el.opacity(0.38 + 0.62 * (1. - d * 3.2).clamp(0., 1.))
                    },
                )
                .child(ch.to_string()),
        );
    }
    row.into_any_element()
}

fn pending(color: u32) -> AnyElement {
    let color = hue(color);
    canvas(move |_, _, _| {}, move |bounds, _, window, _| {
        let ox = bounds.origin.x.as_f32();
        let oy = bounds.origin.y.as_f32();
        let s = bounds.size.width.as_f32() / 16.;
        let mut ring = pen(1.2 * s).dash_array(&[px(2. * s), px(2.2 * s)]);
        if let PathStyle::Stroke(ref mut opt) = ring.style { opt.line_cap = LineCap::Butt; }
        circle(&mut ring, ox, oy, 8. * s, 8. * s, 5.8 * s);
        paint(ring, color, window);
    }).size(px(16.)).flex_shrink_0().into_any_element()
}

fn check(color: u32, index: usize, loop_n: u32) -> AnyElement {
    let color = hue(color);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 16.;
            let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut disc = PathBuilder::fill();
            circle(&mut disc, ox, oy, 8. * s, 8. * s, 6.5 * s);
            paint(disc, color, window);
            let mut path = pen(1.5 * s);
            path.move_to(p(5.4, 8.2));
            path.line_to(p(7.2, 10.));
            path.line_to(p(10.6, 6.3));
            paint(path, hue(0xffffffff), window);
        },
    )
    .size(px(16.))
    .flex_shrink_0()
    .opacity(0.)
    .with_animation(
        format!("ls-check-{index}-{loop_n}"),
        Animation::new(Duration::from_millis(360)),
        |el, t| el.opacity(t),
    )
    .into_any_element()
}

fn spinner(phase: f32, color: u32) -> AnyElement {
    let color = hue(color);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 16.;
            let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut ring = pen(1.6 * s);
            circle(&mut ring, ox, oy, 8. * s, 8. * s, 5.8 * s);
            paint(ring, color.opacity(0.2), window);
            let a0 = -PI / 2. + phase * TAU;
            let a1 = a0 + PI / 2.;
            let mut arc = pen(1.6 * s);
            arc.move_to(p(8. + 5.8 * a0.cos(), 8. + 5.8 * a0.sin()));
            arc.arc_to(point(px(5.8 * s), px(5.8 * s)), px(0.), false, true, p(8. + 5.8 * a1.cos(), 8. + 5.8 * a1.sin()));
            paint(arc, color, window);
        },
    )
    .size(px(16.))
    .flex_shrink_0()
    .into_any_element()
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: impl Into<Hsla>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color.into());
    }
}

fn circle(path: &mut PathBuilder, ox: f32, oy: f32, x: f32, y: f32, r: f32) {
    let k = r * 0.552_284_8;
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    path.move_to(p(x + r, y));
    path.cubic_bezier_to(p(x, y + r), p(x + r, y + k), p(x + k, y + r));
    path.cubic_bezier_to(p(x - r, y), p(x - k, y + r), p(x - r, y + k));
    path.cubic_bezier_to(p(x, y - r), p(x - r, y - k), p(x - k, y - r));
    path.cubic_bezier_to(p(x + r, y), p(x + k, y - r), p(x + r, y - k));
    path.close();
}

}
