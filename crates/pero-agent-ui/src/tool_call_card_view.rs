//! Layout for the Tool Call Card preview. Colors and type sizes come from the
//! affectUI stylesheets. Motion is sampled from the demo clock.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::gallery::Gallery;
use crate::look::Look;
use super::mark::{
    self, card_shadow, check_mark, chevron, code_shadow, copy_pages, copy_tick, error_mark, hue,
    mix, nums, retry_arrow, spinner, stack_shadow, tool_glyph, Tone, Tool,
};
use super::{
    args_of, body_height, busy, card_ms, chevron_amount, code_box, copied_pane, enter_amount,
    error_line, error_panel, fade_amount, failed_count, format_ms, group_ms, list_height,
    on_stage, open_amount, phase, pop_amount, result_of, step_of, summary_of, tokens, tool_name,
    used_label, CallId, Pane, Phase, Tok, ToolCallCardState, CALLS, ERROR_TEXT, USING, WAITING,
    WIDTH,
};

pub(crate) fn tool_call_card_view(
    state: &ToolCallCardState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let tone = mark::tone(look);
    let step = step_of(state.clock);
    let open = open_amount(&state.group, state.motion);
    let fade = fade_amount(&state.group, state.motion);
    let list = list_height(state, tone.clean) * open;
    div()
        .w(px(WIDTH))
        .flex()
        .flex_col()
        .items_start()
        .font_family("Inter")
        .text_size(px(tone.root))
        .line_height(px(tone.root_lh))
        .text_color(hue(if tone.clean { tone.ink } else { tone.text }))
        .child(group_head(state, step, &tone, cx))
        .child(group_clip(state, step, list, fade, &tone, cx))
        .into_any_element()
}

fn group_head(
    state: &ToolCallCardState,
    step: u8,
    tone: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = tone.clean;
    let hover = hue(tone.hover);
    let resting = hue(if clean { tone.ink } else { tone.text });
    let ink = hue(tone.ink);
    let angle = chevron_amount(&state.group, state.motion) * 180.;
    div()
        .id("tcl-group")
        .text_color(resting)
        .flex()
        .items_center()
        .gap(px(if clean { 8. } else { 9. }))
        .min_h(px(if clean { 32. } else { 36. }))
        .pl(px(if clean { 6. } else { 5. }))
        .pr(px(10.))
        .py(px(4.))
        .ml(px(if clean { -6. } else { 0. }))
        .rounded(px(if clean { 8. } else { 10. }))
        .cursor_pointer()
        .hover(move |el| {
            let el = el.bg(hover);
            if clean { el } else { el.text_color(ink) }
        })
        .on_click(cx.listener(|g, _, _, cx| {
            g.tool_call_card.toggle_group();
            cx.notify();
        }))
        .child(stack(state, step, tone))
        .child(title_block(state, step, tone))
        .child(chevron(
            angle,
            clean,
            hue(if clean { tone.icon } else { tone.muted }),
        ))
        .into_any_element()
}

fn stack(state: &ToolCallCardState, step: u8, tone: &Tone) -> AnyElement {
    let shown: Vec<CallId> = CALLS.into_iter().filter(|id| on_stage(*id, step)).collect();
    let mut row = div().flex().items_center().flex_shrink_0();
    if tone.clean {
        row = row.p(px(0.5));
    }
    for (place, id) in shown.into_iter().enumerate() {
        let index = slot(id);
        let pop = pop_amount(state.appear_at[index], state.motion);
        let full = if tone.clean { 22. } else { 24. };
        let side = full * (0.6 + 0.4 * pop);
        let radius = if tone.clean { 6. } else { 7. };
        let glyph = if tone.clean { 12. } else { 13. };
        let stroke = if tone.clean { 1.5 } else { 1.4 };
        let ink = hue(if tone.clean { tone.icon } else { tone.ink });
        let mut cell = div().size(px(full)).flex().items_center().justify_center();
        if place > 0 {
            cell = cell.ml(px(if tone.clean { -4. } else { -5. }));
        }
        let tile = div()
            .size(px(side))
            .rounded(px(radius * side / full))
            .opacity(pop.max(0.001))
            .bg(hue(if tone.clean { 0xffffffff } else { tone.tile }))
            .shadow(stack_shadow(tone.clean, tone.line))
            .flex()
            .items_center()
            .justify_center()
            .child(tool_glyph(glyph_of(id), glyph * side / full, stroke, ink));
        row = row.child(cell.child(tile));
    }
    row.into_any_element()
}

fn title_block(state: &ToolCallCardState, step: u8, tone: &Tone) -> AnyElement {
    let enter = enter_amount(state.title_at, state.motion);
    let size = tone.root;
    let lh = tone.root_lh;
    let mut row = div()
        .flex()
        .items_baseline()
        .gap(px(if tone.clean { 6. } else { 5. }))
        .min_w(px(0.))
        .whitespace_nowrap()
        .mt(px(3. * (1. - enter)))
        .opacity(enter.max(0.001));
    if busy(step) {
        let base = if tone.clean { tone.muted } else { tone.text };
        row = row.child(shine(USING, base, state.motion, size, lh));
    } else {
        row = row.child(weight_text(&used_label(step), size, lh));
        let failed = failed_count(step);
        if failed > 0 {
            row = row.child(plain(
                &format!("\u{00b7} {failed} failed"),
                size,
                lh,
                tone.red,
                false,
            ));
        }
    }
    let (ms, live) = group_ms(state.clock);
    let time = if tone.clean { tone.faint } else { tone.muted };
    row = row.child(plain(
        &format!("\u{00b7} {}", format_ms(ms, live)),
        size,
        lh,
        time,
        true,
    ));
    row.into_any_element()
}

fn shine(text: &str, base: u32, motion: f32, size: f32, lh: f32) -> AnyElement {
    let head = 1.25 - 1.7 * (motion.rem_euclid(1_800.) / 1_800.);
    let chars: Vec<char> = text.chars().collect();
    let count = chars.len().max(1) as f32;
    let mut row = div().flex().items_center().h(px(lh)).flex_shrink_0();
    for (index, ch) in chars.into_iter().enumerate() {
        let x = (index as f32 + 0.5) / count;
        let band = (1. - (x - head).abs() / 0.22).clamp(0., 1.);
        row = row.child(
            div()
                .h(px(lh))
                .text_size(px(size))
                .line_height(px(lh))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(mix(base, 0xffffffff, band * 0.85)))
                .child(ch.to_string()),
        );
    }
    row.into_any_element()
}

fn weight_text(text: &str, size: f32, lh: f32) -> AnyElement {
    div()
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(FontWeight::MEDIUM)
        .child(text.to_string())
        .into_any_element()
}

fn plain(text: &str, size: f32, lh: f32, color: u32, nums_on: bool) -> AnyElement {
    let mut el = div()
        .text_size(px(size))
        .line_height(px(lh))
        .text_color(hue(color));
    if nums_on {
        el = el.font_features(nums());
    }
    el.child(text.to_string()).into_any_element()
}

fn group_clip(
    state: &ToolCallCardState,
    step: u8,
    height: f32,
    fade: f32,
    tone: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut list = div()
        .w(px(WIDTH))
        .pt(px(if tone.clean { 6. } else { 8. }))
        .pb(px(if tone.clean { 2. } else { 0. }))
        .flex()
        .flex_col()
        .gap(px(8.));
    for id in CALLS {
        if on_stage(id, step) {
            list = list.child(card(state, id, step, tone, cx));
        }
    }
    div()
        .w(px(WIDTH))
        .h(px(height.max(0.)))
        .overflow_hidden()
        .opacity(fade.max(0.001))
        .child(list)
        .into_any_element()
}

fn card(
    state: &ToolCallCardState,
    id: CallId,
    step: u8,
    tone: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let index = slot(id);
    let open = open_amount(&state.cards[index], state.motion);
    let fade = fade_amount(&state.cards[index], state.motion);
    let full = body_height(
        id,
        step,
        state.show_all[index],
        state.show_at[index],
        state.motion,
        tone.clean,
    );
    let hover = hue(if tone.clean { tone.wash } else { tone.hover });
    let angle = chevron_amount(&state.cards[index], state.motion) * 180.;
    div()
        .w(px(WIDTH))
        .rounded(px(tone.radius))
        .overflow_hidden()
        .bg(hue(0xffffffff))
        .shadow(card_shadow(tone.clean, tone.line))
        .child(
            div()
                .id(format!("tcl-card-{index}"))
                .w_full()
                .min_h(px(44.))
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(if tone.clean { 14. } else { 9. }))
                .pr(px(if tone.clean { 14. } else { 10. }))
                .py(px(if tone.clean { 0. } else { 8. }))
                .cursor_pointer()
                .hover(move |el| el.bg(hover))
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.tool_call_card.toggle_card(index);
                    cx.notify();
                }))
                .child(card_icon(id, tone))
                .child(card_main(id, step, tone))
                .child(card_status(state, id, step, tone))
                .child(chevron(
                    angle,
                    tone.clean,
                    hue(if tone.clean { tone.icon } else { tone.muted }),
                )),
        )
        .child(
            div()
                .w_full()
                .h(px((full * open).max(0.)))
                .overflow_hidden()
                .opacity(fade.max(0.001))
                .child(card_body(state, id, step, tone, cx)),
        )
        .into_any_element()
}

fn card_icon(id: CallId, tone: &Tone) -> AnyElement {
    let mark = tool_glyph(
        glyph_of(id),
        if tone.clean { 16. } else { 14. },
        1.4,
        hue(if tone.clean { tone.icon } else { tone.ink }),
    );
    if tone.clean {
        return mark;
    }
    div()
        .size(px(26.))
        .rounded(px(7.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(tone.tile))
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(tone.line))
            .spread_radius(px(1.))
            .inset()])
        .child(mark)
        .into_any_element()
}

fn card_main(id: CallId, step: u8, tone: &Tone) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .items_baseline()
        .gap(px(8.))
        .child(
            div()
                .max_w(relative(0.55))
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family("Menlo")
                .text_size(px(tone.name))
                .line_height(px(if tone.clean { 20. } else { 17.5 }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(if tone.clean { tone.strong } else { tone.ink }))
                .child(tool_name(id).to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(tone.summary))
                .line_height(px(if tone.clean { 20. } else { 18.9 }))
                .text_color(hue(tone.text))
                .child(summary_of(id, step).to_string()),
        )
        .into_any_element()
}

fn card_status(state: &ToolCallCardState, id: CallId, step: u8, tone: &Tone) -> AnyElement {
    let index = slot(id);
    let now = phase(id, step);
    let enter = enter_amount(state.status_at[index], state.motion);
    let age = state.motion - state.status_at[index];
    let failed = now == Phase::Error;
    let color = if failed { tone.red } else { tone.muted };
    let (ms, live) = card_ms(id, state.clock);
    let time = if failed {
        "Failed".to_string()
    } else {
        format_ms(ms, live)
    };
    let mut row = div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(3. * (1. - enter)))
        .opacity(enter.max(0.001));
    if now == Phase::Running {
        let track = if tone.clean {
            hue(tone.line)
        } else {
            hue(tone.muted).opacity(0.22)
        };
        let head = if tone.clean {
            hue(tone.accent)
        } else {
            hue(tone.ink)
        };
        row = row.child(spinner(state.motion, tone.clean, track, head));
    } else if now == Phase::Success {
        row = row.child(check_mark(age, tone.clean, hue(tone.accent), hue(tone.ink)));
    } else {
        row = row.child(error_mark(14., tone.clean, hue(tone.red)));
    }
    let mut time_el = div()
        .text_size(px(tone.status))
        .line_height(px(if tone.clean { 16. } else { 17.5 }))
        .font_features(nums())
        .text_color(hue(color))
        .child(time);
    if failed && tone.clean {
        time_el = time_el.font_weight(FontWeight::MEDIUM);
    }
    row.child(time_el).into_any_element()
}

fn card_body(
    state: &ToolCallCardState,
    id: CallId,
    step: u8,
    tone: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let index = slot(id);
    let now = phase(id, step);
    let mut body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(if tone.clean { 14. } else { 12. }))
        .pt(px(12.))
        .pb(px(if tone.clean { 14. } else { 12. }))
        .px(px(if tone.clean { 14. } else { 12. }))
        .border_t(px(if tone.clean { 0.5 } else { 1. }))
        .border_color(hue(tone.line));
    if now == Phase::Error {
        body = body.child(error_block(tone, cx));
    }
    body = body.child(section(
        state,
        index,
        Pane::Args,
        "Arguments",
        args_of(id),
        false,
        tone,
        cx,
    ));
    if let Some(result) = result_of(id, step) {
        body = body.child(section(
            state,
            index,
            Pane::Result,
            "Result",
            result,
            true,
            tone,
            cx,
        ));
    } else if now == Phase::Running {
        body = body.child(waiting(tone));
    }
    body.into_any_element()
}

fn waiting(tone: &Tone) -> AnyElement {
    let head = if tone.clean { 28. } else { 24. };
    let pending = if tone.clean { 16. } else { 17.5 };
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .min_h(px(head))
                .flex()
                .items_center()
                .child(section_label("Result", tone)),
        )
        .child(
            div()
                .h(px(pending))
                .text_size(px(if tone.clean { 12. } else { 12.5 }))
                .line_height(px(pending))
                .text_color(hue(tone.muted))
                .child(WAITING),
        )
        .into_any_element()
}

fn error_block(tone: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = tone.clean;
    let mut row = div()
        .h(px(error_panel(clean)))
        .flex()
        .gap(px(8.))
        .px(px(if clean { 8. } else { 10. }))
        .pl(px(if clean { 12. } else { 11. }))
        .py(px(if clean { 8. } else { 9. }))
        .rounded(px(8.))
        .bg(hue(tone.red_bg))
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(tone.red_line))
            .spread_radius(px(if clean { 0.5 } else { 1. }))
            .inset()]);
    let mark = error_mark(if clean { 16. } else { 14. }, clean, hue(tone.red));
    if clean {
        row = row
            .items_center()
            .child(div().mt(px(6.)).self_start().child(mark));
    } else {
        row = row.items_start().child(div().mt(px(2.)).child(mark));
    }
    row.child(
        div()
            .flex_1()
            .min_w(px(0.))
            .text_size(px(13.))
            .line_height(px(error_line(clean)))
            .text_color(hue(tone.red))
            .child(ERROR_TEXT),
    )
    .child(retry_button(tone, cx))
    .into_any_element()
}

fn retry_button(tone: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let height = if tone.clean { 28. } else { 26. };
    let hover = hue(if tone.clean { tone.wash } else { tone.hover });
    let icon = hue(if tone.clean { tone.icon } else { tone.ink });
    let mut button = div()
        .id("tcl-retry")
        .h(px(height));
    if !tone.clean {
        button = button.mt(px(-3.)).mb(px(-3.));
    }
    button
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(if tone.clean { 6. } else { 5. }))
        .pl(px(if tone.clean { 6. } else { 8. }))
        .pr(px(10.))
        .rounded(px(if tone.clean { 6. } else { 7. }))
        .bg(hue(0xffffffff))
        .shadow(card_shadow(tone.clean, tone.line))
        .cursor_pointer()
        .hover(move |el| el.bg(hover))
        .on_click(cx.listener(|g, _, _, cx| {
            g.tool_call_card.retry();
            cx.notify();
        }))
        .child(retry_arrow(if tone.clean { 16. } else { 13. }, icon))
        .child(
            div()
                .h(px(height))
                .text_size(px(if tone.clean { 13. } else { 12.5 }))
                .line_height(px(height))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(if tone.clean { tone.strong } else { tone.ink }))
                .child("Retry"),
        )
        .into_any_element()
}

fn section(
    state: &ToolCallCardState,
    index: usize,
    pane: Pane,
    title: &str,
    text: &'static str,
    expandable: bool,
    tone: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let head = if tone.clean { 28. } else { 24. };
    let show = expandable && state.show_all[index];
    let at = if expandable {
        state.show_at[index]
    } else {
        -10_000.
    };
    let shown = code_box(text, tone.clean, show, at, state.motion);
    let mut block = div()
        .w_full()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .min_h(px(head))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(section_label(title, tone))
                .child(copy_button(state, index, pane, text, tone, cx)),
        )
        .child(code_frame(text, index, pane, &shown, tone));
    if shown.capped {
        block = block.child(more_button(state, index, tone, cx));
    }
    block.into_any_element()
}

fn section_label(title: &str, tone: &Tone) -> AnyElement {
    let text = if tone.clean {
        title.to_uppercase()
    } else {
        title.to_string()
    };
    let lh = if tone.clean { 16. } else { 16.8 };
    div()
        .h(px(lh))
        .text_size(px(if tone.clean { 10. } else { 12. }))
        .line_height(px(lh))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(tone.muted))
        .child(text)
        .into_any_element()
}

fn copy_button(
    state: &ToolCallCardState,
    index: usize,
    pane: Pane,
    text: &'static str,
    tone: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let copied = copied_pane(state, index) == Some(pane);
    let age = match state.copied[index] {
        Some((which, at)) if which == pane => state.motion - at,
        _ => 0.,
    };
    let box_size = if tone.clean { 28. } else { 24. };
    let icon = if tone.clean { 16. } else { 14. };
    let which = if pane == Pane::Args { "args" } else { "result" };
    let hover = hue(if tone.clean { tone.wash } else { tone.hover });
    let mut button = div()
        .id(format!("tcl-copy-{which}-{index}"))
        .relative()
        .size(px(box_size))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |el| el.bg(hover))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.tool_call_card.copy_pane(index, pane);
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            cx.notify();
        }));
    if tone.clean {
        button = button
            .bg(hue(0xffffffff))
            .shadow(card_shadow(true, tone.line));
    }
    let base = hue(if tone.clean { tone.icon } else { tone.muted });
    let done = hue(if tone.clean { tone.accent } else { tone.ink });
    if copied {
        let grow = mark::ease((age / 320.).clamp(0., 1.));
        let fade = (age / 200.).clamp(0., 1.);
        button = button
            .child(placed(
                copy_pages(icon * (1. - 0.4 * grow), 1.4, base, tone.clean),
                box_size,
                1. - 0.4 * grow,
                1. - fade,
            ))
            .child(placed(
                copy_tick(icon * (0.6 + 0.4 * grow), done),
                box_size,
                0.6 + 0.4 * grow,
                fade,
            ));
    } else {
        button = button.child(copy_pages(icon, 1.4, base, tone.clean));
    }
    button.into_any_element()
}

fn placed(mark: AnyElement, box_size: f32, scale: f32, opacity: f32) -> AnyElement {
    let side = box_size * scale;
    let off = (box_size - side) * 0.5;
    div()
        .absolute()
        .left(px(off))
        .top(px(off))
        .size(px(side))
        .flex()
        .items_center()
        .justify_center()
        .opacity(opacity.max(0.001))
        .child(mark)
        .into_any_element()
}

fn code_frame(
    text: &str,
    index: usize,
    pane: Pane,
    shown: &super::CodeBox,
    tone: &Tone,
) -> AnyElement {
    let which = if pane == Pane::Args { "args" } else { "result" };
    let mut scroller = div()
        .id(format!("tcl-code-{which}-{index}"))
        .w_full()
        .h(px(shown.height));
    scroller = if shown.scroll {
        scroller.overflow_y_scroll()
    } else {
        scroller.overflow_hidden()
    };
    scroller = scroller.child(div().py(px(10.)).px(px(12.)).child(code_lines(text, tone)));
    let mut frame = div()
        .relative()
        .w_full()
        .h(px(shown.height))
        .rounded(px(8.))
        .overflow_hidden()
        .bg(hue(tone.code))
        .shadow(code_shadow(tone.clean, tone.line))
        .child(scroller);
    if shown.fade > 0.02 {
        let fade = shown.fade;
        let code = tone.code;
        let inset = if tone.clean { 0.5 } else { 1. };
        let radius = if tone.clean { 7.5 } else { 7. };
        frame = frame.child(
            div()
                .absolute()
                .left(px(inset))
                .right(px(inset))
                .bottom(px(inset))
                .h(px(56.))
                .rounded_bl(px(radius))
                .rounded_br(px(radius))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(hue(code & 0xffff_ff00), 0.),
                    linear_color_stop(hue(code), 1.),
                ))
                .opacity(fade),
        );
    }
    frame.into_any_element()
}

fn code_lines(text: &str, tone: &Tone) -> AnyElement {
    let lh = if tone.clean { 20. } else { 19.2 };
    let mut column = div()
        .flex()
        .flex_col()
        .font_family("Menlo")
        .text_size(px(12.))
        .line_height(px(lh));
    for line in text.split('\n') {
        let mut row = div().flex().flex_wrap().min_h(px(lh)).w_full();
        if line.is_empty() {
            row = row.child(div().h(px(lh)));
        }
        for (kind, piece) in tokens(line) {
            let color = match kind {
                Tok::Key => tone.key,
                Tok::Str => tone.string,
                Tok::Num => tone.number,
                Tok::Lit => tone.literal,
                Tok::Mark => tone.muted,
            };
            for chunk in chunks(&piece, 18) {
                row = row.child(
                    div()
                        .font_family("Menlo")
                        .text_size(px(12.))
                        .line_height(px(lh))
                        .text_color(hue(color))
                        .child(chunk),
                );
            }
        }
        column = column.child(row);
    }
    column.into_any_element()
}

fn chunks(text: &str, size: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= size {
        return vec![text.to_string()];
    }
    chars
        .chunks(size)
        .map(|part| part.iter().collect())
        .collect()
}

fn more_button(
    state: &ToolCallCardState,
    index: usize,
    tone: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let height = if tone.clean { 20. } else { 21.5 };
    let label = if state.show_all[index] {
        "Show less"
    } else {
        "Show all"
    };
    let ink = hue(tone.ink);
    div()
        .id(format!("tcl-more-{index}"))
        .h(px(height))
        .ml(px(-4.))
        .px(px(4.))
        .rounded(px(if tone.clean { 6. } else { 5. }))
        .flex()
        .items_center()
        .text_size(px(if tone.clean { 12. } else { 12.5 }))
        .line_height(px(height))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(tone.text))
        .cursor_pointer()
        .hover(move |el| el.text_color(ink))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.tool_call_card.toggle_more(index);
            cx.notify();
        }))
        .child(label)
        .into_any_element()
}

fn slot(id: CallId) -> usize {
    match id {
        CallId::Search => 0,
        CallId::Fetch => 1,
        CallId::Deals => 2,
    }
}

fn glyph_of(id: CallId) -> Tool {
    match id {
        CallId::Search => Tool::Search,
        CallId::Fetch => Tool::Page,
        CallId::Deals => Tool::Deals,
    }
}
