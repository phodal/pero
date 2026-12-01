//! Controlled cards for a group of tool calls.

mod code;
mod marks;

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

use self::code::{section, section_height, wrapped_lines};
use self::marks::{
    Tone, card_shadow, check_mark, chevron, error_mark, hue, mix, nums, retry_arrow, spinner,
    stack_shadow, tool_glyph,
};
pub(crate) use self::marks::{ease, ease_css};

const WIDTH: f32 = 420.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolCallIcon {
    Search,
    Page,
    Deals,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolCallStatus {
    Running,
    Success,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolCallPane {
    Args,
    Result,
}

pub(crate) struct ToolCallSection {
    pub text: SharedString,
    pub expanded: bool,
    pub expansion_age_ms: f32,
    pub copied_age_ms: Option<f32>,
}

pub(crate) struct ToolCallError {
    pub message: SharedString,
    pub can_retry: bool,
}

pub(crate) struct ToolCallMotion {
    pub open: f32,
    pub fade: f32,
    pub chevron: f32,
}

pub(crate) struct ToolCall {
    pub id: SharedString,
    pub icon: ToolCallIcon,
    pub name: SharedString,
    pub summary: SharedString,
    pub status: ToolCallStatus,
    pub elapsed_ms: Option<u32>,
    pub arguments: Option<ToolCallSection>,
    pub result: Option<ToolCallSection>,
    pub error: Option<ToolCallError>,
    pub motion: ToolCallMotion,
    pub appear: f32,
    pub status_enter: f32,
    pub status_age_ms: f32,
}

pub(crate) struct ToolCallLabels {
    pub using: SharedString,
    pub used: SharedString,
    pub failures: Option<SharedString>,
    pub failed: SharedString,
    pub arguments: SharedString,
    pub result: SharedString,
    pub waiting: SharedString,
    pub retry: SharedString,
    pub show_all: SharedString,
    pub show_less: SharedString,
}

pub(crate) struct ToolCallSnapshot {
    pub calls: Vec<ToolCall>,
    pub motion: ToolCallMotion,
    pub motion_ms: f32,
    pub title_enter: f32,
    pub elapsed_ms: Option<u32>,
    pub elapsed_live: bool,
    pub labels: ToolCallLabels,
}

pub(crate) enum ToolCallEvent {
    ToggleGroup,
    ToggleCall(SharedString),
    Retry(SharedString),
    Copy {
        id: SharedString,
        pane: ToolCallPane,
        text: SharedString,
    },
    ToggleMore {
        id: SharedString,
        pane: ToolCallPane,
    },
}

type ToolCallHandler = Rc<dyn Fn(&ToolCallEvent, &mut Window, &mut App)>;

#[derive(gpui_kit::IntoElement)]
pub(crate) struct ToolCallCard {
    snapshot: ToolCallSnapshot,
    look: Look,
    on_event: Option<ToolCallHandler>,
}

impl ToolCallCard {
    pub(crate) fn new(snapshot: ToolCallSnapshot, look: Look) -> Self {
        Self {
            snapshot,
            look,
            on_event: None,
        }
    }

    pub(crate) fn on_event(
        mut self,
        listener: impl Fn(&ToolCallEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_event = Some(Rc::new(listener));
        self
    }

    fn click(&self, event: ToolCallEvent) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let listener = self.on_event.clone();
        move |_, window, cx| {
            if let Some(listener) = &listener {
                listener(&event, window, cx);
            }
        }
    }
}

impl RenderOnce for ToolCallCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let tone = marks::tone(self.look);
        div()
            .w(px(WIDTH))
            .flex()
            .flex_col()
            .items_start()
            .font_family("Inter")
            .text_size(px(tone.root))
            .line_height(px(tone.root_lh))
            .text_color(hue(if tone.clean { tone.ink } else { tone.text }))
            .child(group_head(&self, &tone))
            .child(group_clip(&self, &tone))
    }
}

fn group_head(card: &ToolCallCard, tone: &Tone) -> AnyElement {
    let clean = tone.clean;
    let hover = hue(tone.hover);
    let resting = hue(if clean { tone.ink } else { tone.text });
    let ink = hue(tone.ink);
    let angle = card.snapshot.motion.chevron * 180.;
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
        .on_click(card.click(ToolCallEvent::ToggleGroup))
        .child(stack(&card.snapshot.calls, tone))
        .child(title_block(&card.snapshot, tone))
        .child(chevron(
            angle,
            clean,
            hue(if clean { tone.icon } else { tone.muted }),
        ))
        .into_any_element()
}

fn stack(calls: &[ToolCall], tone: &Tone) -> AnyElement {
    let mut row = div().flex().items_center().flex_shrink_0();
    if tone.clean {
        row = row.p(px(0.5));
    }
    for (place, call) in calls.iter().enumerate() {
        let pop = call.appear;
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
            .child(tool_glyph(call.icon, glyph * side / full, stroke, ink));
        row = row.child(cell.child(tile));
    }
    row.into_any_element()
}

fn title_block(state: &ToolCallSnapshot, tone: &Tone) -> AnyElement {
    let enter = state.title_enter;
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
    if state
        .calls
        .iter()
        .any(|call| call.status == ToolCallStatus::Running)
    {
        let base = if tone.clean { tone.muted } else { tone.text };
        row = row.child(shine(&state.labels.using, base, state.motion_ms, size, lh));
    } else {
        row = row.child(weight_text(&state.labels.used, size, lh));
        if let Some(label) = &state.labels.failures {
            row = row.child(plain(
                &format!("\u{00b7} {label}"),
                size,
                lh,
                tone.red,
                false,
            ));
        }
    }
    if let Some(ms) = state.elapsed_ms {
        let time = if tone.clean { tone.faint } else { tone.muted };
        row = row.child(plain(
            &format!("\u{00b7} {}", format_ms(ms, state.elapsed_live)),
            size,
            lh,
            time,
            true,
        ));
    }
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

fn group_clip(card: &ToolCallCard, tone: &Tone) -> AnyElement {
    let state = &card.snapshot;
    let mut list = div()
        .w(px(WIDTH))
        .pt(px(if tone.clean { 6. } else { 8. }))
        .pb(px(if tone.clean { 2. } else { 0. }))
        .flex()
        .flex_col()
        .gap(px(8.));
    let mut height = 8.;
    for (index, call) in state.calls.iter().enumerate() {
        if index > 0 {
            height += 8.;
        }
        let body = body_height(call, tone.clean);
        height += 44. + body * call.motion.open;
        list = list.child(call_view(card, call, body, tone));
    }
    div()
        .w(px(WIDTH))
        .h(px((height * state.motion.open).max(0.)))
        .overflow_hidden()
        .opacity(state.motion.fade.max(0.001))
        .child(list)
        .into_any_element()
}

fn call_view(card: &ToolCallCard, call: &ToolCall, full: f32, tone: &Tone) -> AnyElement {
    let open = call.motion.open;
    let fade = call.motion.fade;
    let hover = hue(if tone.clean { tone.wash } else { tone.hover });
    let angle = call.motion.chevron * 180.;
    div()
        .w(px(WIDTH))
        .rounded(px(tone.radius))
        .overflow_hidden()
        .bg(hue(0xffffffff))
        .shadow(card_shadow(tone.clean, tone.line))
        .child(
            div()
                .id(format!("tcl-card-{}", call.id))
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
                .on_click(card.click(ToolCallEvent::ToggleCall(call.id.clone())))
                .child(card_icon(call.icon, tone))
                .child(card_main(call, tone))
                .child(card_status(call, &card.snapshot, tone))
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
                .child(card_body(card, call, tone)),
        )
        .into_any_element()
}

fn card_icon(icon: ToolCallIcon, tone: &Tone) -> AnyElement {
    let mark = tool_glyph(
        icon,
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
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), hue(tone.line))
                .spread_radius(px(1.))
                .inset(),
        ])
        .child(mark)
        .into_any_element()
}

fn card_main(call: &ToolCall, tone: &Tone) -> AnyElement {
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
                .child(call.name.clone()),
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
                .child(call.summary.clone()),
        )
        .into_any_element()
}

fn card_status(call: &ToolCall, state: &ToolCallSnapshot, tone: &Tone) -> AnyElement {
    let status = call.status;
    let enter = call.status_enter;
    let age = call.status_age_ms;
    let failed = status == ToolCallStatus::Error;
    let color = if failed { tone.red } else { tone.muted };
    let time = if failed {
        Some(state.labels.failed.clone())
    } else {
        call.elapsed_ms
            .map(|ms| format_ms(ms, status == ToolCallStatus::Running).into())
    };
    let mut row = div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(3. * (1. - enter)))
        .opacity(enter.max(0.001));
    if status == ToolCallStatus::Running {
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
        row = row.child(spinner(state.motion_ms, tone.clean, track, head));
    } else if status == ToolCallStatus::Success {
        row = row.child(check_mark(age, tone.clean, hue(tone.accent), hue(tone.ink)));
    } else {
        row = row.child(error_mark(14., tone.clean, hue(tone.red)));
    }
    let Some(time) = time else {
        return row.into_any_element();
    };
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

fn card_body(card: &ToolCallCard, call: &ToolCall, tone: &Tone) -> AnyElement {
    let labels = &card.snapshot.labels;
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
    if let Some(error) = &call.error {
        body = body.child(error_block(card, call, error, tone));
    }
    if let Some(args) = &call.arguments {
        body = body.child(section(
            card,
            call,
            ToolCallPane::Args,
            args,
            &labels.arguments,
            tone,
        ));
    }
    if let Some(result) = &call.result {
        body = body.child(section(
            card,
            call,
            ToolCallPane::Result,
            result,
            &labels.result,
            tone,
        ));
    } else if call.status == ToolCallStatus::Running {
        body = body.child(waiting(labels, tone));
    }
    body.into_any_element()
}

fn waiting(labels: &ToolCallLabels, tone: &Tone) -> AnyElement {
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
                .child(code::section_label(&labels.result, tone)),
        )
        .child(
            div()
                .h(px(pending))
                .text_size(px(if tone.clean { 12. } else { 12.5 }))
                .line_height(px(pending))
                .text_color(hue(tone.muted))
                .child(labels.waiting.clone()),
        )
        .into_any_element()
}

fn error_block(
    card: &ToolCallCard,
    call: &ToolCall,
    error: &ToolCallError,
    tone: &Tone,
) -> AnyElement {
    let clean = tone.clean;
    let mut row = div()
        .h(px(error_panel(error, clean)))
        .flex()
        .gap(px(8.))
        .px(px(if clean { 8. } else { 10. }))
        .pl(px(if clean { 12. } else { 11. }))
        .py(px(if clean { 8. } else { 9. }))
        .rounded(px(8.))
        .bg(hue(tone.red_bg))
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), hue(tone.red_line))
                .spread_radius(px(if clean { 0.5 } else { 1. }))
                .inset(),
        ]);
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
            .child(error.message.clone()),
    )
    .when(error.can_retry, |el| {
        el.child(retry_button(card, call, tone))
    })
    .into_any_element()
}

fn retry_button(card: &ToolCallCard, call: &ToolCall, tone: &Tone) -> AnyElement {
    let height = if tone.clean { 28. } else { 26. };
    let hover = hue(if tone.clean { tone.wash } else { tone.hover });
    let icon = hue(if tone.clean { tone.icon } else { tone.ink });
    let mut button = div().id(format!("tcl-retry-{}", call.id)).h(px(height));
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
        .on_click(card.click(ToolCallEvent::Retry(call.id.clone())))
        .child(retry_arrow(if tone.clean { 16. } else { 13. }, icon))
        .child(
            div()
                .h(px(height))
                .text_size(px(if tone.clean { 13. } else { 12.5 }))
                .line_height(px(height))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(if tone.clean { tone.strong } else { tone.ink }))
                .child(card.snapshot.labels.retry.clone()),
        )
        .into_any_element()
}

fn error_line(clean: bool) -> f32 {
    if clean { 20. } else { 18.85 }
}

fn error_panel(error: &ToolCallError, clean: bool) -> f32 {
    let pad = if clean { 16. } else { 18. };
    let text_width = WIDTH
        - if clean {
            28. + 20. + 16. + 8.
        } else {
            24. + 21. + 14. + 8.
        }
        - if error.can_retry { 70. } else { 0. };
    pad + error_line(clean) * wrapped_lines(&error.message, (text_width / 6.5) as usize)
}

fn body_height(call: &ToolCall, clean: bool) -> f32 {
    let mut parts = Vec::new();
    if let Some(error) = &call.error {
        parts.push(error_panel(error, clean));
    }
    if let Some(args) = &call.arguments {
        parts.push(section_height(args, clean));
    }
    if let Some(result) = &call.result {
        parts.push(section_height(result, clean));
    } else if call.status == ToolCallStatus::Running {
        parts.push(if clean {
            28. + 6. + 16.
        } else {
            24. + 6. + 17.5
        });
    }
    let gap = if clean { 14. } else { 12. };
    12. + if clean { 14.5 } else { 13. }
        + parts.iter().sum::<f32>()
        + parts.len().saturating_sub(1) as f32 * gap
}

fn format_ms(ms: u32, live: bool) -> String {
    if !live && ms < 1_000 {
        return format!("{}ms", ms.max(1));
    }
    if ms < 60_000 {
        let tenths = ms / 100;
        return format!("{}.{}s", tenths / 10, tenths % 10);
    }
    let secs = ms / 1_000;
    if secs < 3_600 {
        return format!("{}m {:02}s", secs / 60, secs % 60);
    }
    let hours = secs / 3_600;
    if hours < 24 {
        return format!("{hours}h {:02}m", (secs / 60) % 60);
    }
    format!("{}d {}h", hours / 24, hours % 24)
}

#[cfg(test)]
mod tests {
    use super::format_ms;

    #[test]
    fn elapsed_format_preserves_running_and_final_precision() {
        for (milliseconds, live, expected) in [
            (0, true, "0.0s"),
            (1_490, true, "1.4s"),
            (1_500, false, "1.5s"),
            (380, false, "380ms"),
            (2_700, false, "2.7s"),
            (5_100, false, "5.1s"),
            (125_000, false, "2m 05s"),
        ] {
            assert_eq!(format_ms(milliseconds, live), expected);
        }
    }
}
