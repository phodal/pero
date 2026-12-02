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
            .child(kind_icon(item.kind, 12., sk.muted))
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
                            .child(tile_mark(label, sk)),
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
                    .child(mark_svg(SEND_SVG, 16., sk.faint)),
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
                                    .child(kind_icon(item.kind, 14., sk.muted)),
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
                                    .child(mark_svg(CLOSE_SVG, 16., sk.muted)),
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
                .flex()
                .items_center()
                .justify_center()
                .child(mark_svg(SPARK_SVG, 14., sk.accent)),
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
                        .child(mark_svg(CLAUDE_SVG, 12., 0xd97757ff))
                        .child("Opus 5.5").into_any_element()
                } else {
                    div().h(px(20.)).pl(px(6.)).pr(px(7.)).rounded(px(5.)).bg(hue(sk.hot))
                        .flex().items_center().gap(px(5.))
                        .text_size(px(11.)).line_height(px(20.)).font_family("Menlo")
                        .text_color(hue(sk.cw_muted))
                        .child(mark_svg(CLAUDE_SVG, 12., 0xd97757ff))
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


fn mark_svg(data: &'static str, size: f32, color: u32) -> AnyElement {
    svg().data(data.as_bytes()).size(px(size)).flex_shrink_0().text_color(hue(color)).into_any_element()
}

fn kind_icon(kind: u8, size: f32, color: u32) -> AnyElement {
    let data = match kind {
        1 => FOLDER_SVG,
        2 => TABLE_SVG,
        3 => TOOL_SVG,
        4 => LINK_SVG,
        _ => FILE_SVG,
    };
    mark_svg(data, size, color)
}

fn tile_mark(label: &str, sk: &Skin) -> AnyElement {
    let picked = match label {
        "web_search" => Some((SEARCH_SVG, 0x13b3_a0ff)),
        "notion.com/pricing" | "plans-copy.md" => Some((NOTION_SVG, sk.ink)),
        "figma.com/pricing" | "Pricing / Desktop" => Some((FIGMA_SVG, sk.ink)),
        "linear.app/pricing" => Some((GLOBE_SVG, 0x4fb0_feff)),
        "feat/pricing-page" => Some((GITHUB_SVG, sk.ink)),
        "price_team_12" | "price_team_15" => Some((STRIPE_SVG, sk.ink)),
        _ => None,
    };
    if let Some((data, color)) = picked {
        mark_svg(data, 12., color)
    } else {
        div().size(px(6.)).rounded(px(2.)).bg(hue(sk.faint)).into_any_element()
    }
}

const FOLDER_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none"><path d="M1.4 3.1c0-.72.58-1.3 1.3-1.3h1.72c.38 0 .73.19.94.5l.6.9h3.34c.72 0 1.3.58 1.3 1.3V6H1.4Z" fill="currentColor"/><path d="M1 6.95C.86 6.3 1.36 5.7 2.02 5.7h7.96c.66 0 1.16.6 1.02 1.25l-.5 2.4a1.3 1.3 0 0 1-1.27 1.05H2.77A1.3 1.3 0 0 1 1.5 9.35Z" fill="currentColor" opacity="0.45"/></svg>"#;
const FILE_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none"><path d="M3.3 1h3.9L10 3.8v6.4c0 .72-.58 1.3-1.3 1.3H3.3c-.72 0-1.3-.58-1.3-1.3V2.3C2 1.58 2.58 1 3.3 1Z" fill="currentColor" opacity="0.45"/><path d="M7.2 1v1.8c0 .55.45 1 1 1H10Z" fill="currentColor"/><path d="M4 6.6h4M4 8.6h2.6" stroke="currentColor" stroke-width="1.1" stroke-linecap="round"/></svg>"#;
const TABLE_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none"><path d="M3.3 1h3.9L10 3.8v6.4c0 .72-.58 1.3-1.3 1.3H3.3c-.72 0-1.3-.58-1.3-1.3V2.3C2 1.58 2.58 1 3.3 1Z" fill="currentColor" opacity="0.45"/><path d="M7.2 1v1.8c0 .55.45 1 1 1H10Z" fill="currentColor"/><rect x="3.4" y="5.6" width="2.3" height="1.6" rx="0.4" fill="currentColor"/><rect x="6.3" y="5.6" width="2.3" height="1.6" rx="0.4" fill="currentColor"/><rect x="3.4" y="7.8" width="2.3" height="1.6" rx="0.4" fill="currentColor"/><rect x="6.3" y="7.8" width="2.3" height="1.6" rx="0.4" fill="currentColor"/></svg>"#;
const LINK_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none"><path d="M5.2 7.6 4.4 8.4a1.9 1.9 0 0 1-2.7-2.7l1.6-1.6a1.9 1.9 0 0 1 2.7 0" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" opacity="0.5"/><path d="M6.8 4.4l.8-.8a1.9 1.9 0 0 1 2.7 2.7L8.7 7.9a1.9 1.9 0 0 1-2.7 0" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/></svg>"#;
const TOOL_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none"><path d="M3.8 3.6 1.6 6l2.2 2.4M8.2 3.6 10.4 6 8.2 8.4" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/><path d="M6.9 2.8 5.1 9.2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" opacity="0.5"/></svg>"#;
const SEND_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M12 5.5V19" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M18 11C18 11 13.5811 5.00001 12 5C10.4188 4.99999 6 11 6 11" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
const CLOSE_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M18 6L6 18M6 6L18 18" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>"#;
const SPARK_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path d="M7 1.2c.4 2.9 1.9 4.4 4.8 4.8-2.9.4-4.4 1.9-4.8 4.8C6.6 7.9 5.1 6.4 2.2 6 5.1 5.6 6.6 4.1 7 1.2Z" fill="currentColor"/><circle cx="11.6" cy="11.4" r="1.1" fill="currentColor" opacity="0.55"/></svg>"#;
const SEARCH_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="11" cy="11" r="6.5" stroke="currentColor" stroke-width="2.2"/><path d="M16 16L20 20" stroke="currentColor" stroke-linecap="round" stroke-width="2.2"/></svg>"#;
const GLOBE_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="8.5" stroke="currentColor" stroke-width="2"/><path d="M3.5 12H20.5M12 3.5C14.2 6 15.3 8.9 15.3 12C15.3 15.1 14.2 18 12 20.5C9.8 18 8.7 15.1 8.7 12C8.7 8.9 9.8 6 12 3.5Z" stroke="currentColor" stroke-linejoin="round" stroke-width="2"/></svg>"#;
const FIGMA_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 38 57" fill="none"><path d="M19 28.5a9.5 9.5 0 1 1 19 0 9.5 9.5 0 0 1-19 0Z" fill="#1ABCFE"/><path d="M0 47.5A9.5 9.5 0 0 1 9.5 38H19v9.5a9.5 9.5 0 1 1-19 0Z" fill="#0ACF83"/><path d="M19 0v19h9.5a9.5 9.5 0 1 0 0-19H19Z" fill="#FF7262"/><path d="M0 9.5A9.5 9.5 0 0 0 9.5 19H19V0H9.5A9.5 9.5 0 0 0 0 9.5Z" fill="#F24E1E"/><path d="M0 28.5A9.5 9.5 0 0 0 9.5 38H19V19H9.5A9.5 9.5 0 0 0 0 28.5Z" fill="#A259FF"/></svg>"##;
const STRIPE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="6" fill="#635BFF"/><path fill="#fff" transform="translate(5 5) scale(0.5833)" d="M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z"/></svg>"##;
const CLAUDE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 1200"><path fill="#D97757" d="M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z"/></svg>"##;
const NOTION_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path d="M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z"/></svg>"#;
const GITHUB_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"/></svg>"##;

}
