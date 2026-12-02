//! Code pane layout, highlighting, and controls.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::marks::{self as mark, Tone, card_shadow, code_shadow, copy_pages, copy_tick, hue};
use super::{ToolCall, ToolCallCard, ToolCallEvent, ToolCallPane, ToolCallSection, WIDTH};

const CODE_MS: f32 = 420.;
const CAP: f32 = 220.;
const CAP_SLACK: f32 = 24.;
const OPEN_MAX: f32 = 640.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok {
    Key,
    Str,
    Num,
    Lit,
    Mark,
}

fn code_cols(clean: bool) -> usize {
    let inner = if clean {
        WIDTH - 28. - 24.
    } else {
        WIDTH - 24. - 24.
    };
    (inner / 7.2).floor().max(8.) as usize
}

pub(super) fn wrapped_lines(text: &str, cols: usize) -> f32 {
    let mut lines = 0.;
    for line in text.split('\n') {
        let len = line.chars().count().max(1);
        lines += ((len + cols - 1) / cols).max(1) as f32;
    }
    lines
}

fn code_natural(text: &str, clean: bool) -> f32 {
    let line = if clean { 20. } else { 19.2 };
    wrapped_lines(text, code_cols(clean)) * line + 20.
}

struct CodeBox {
    height: f32,
    capped: bool,
    fade: f32,
    scroll: bool,
}

fn code_box(pane: &ToolCallSection, clean: bool) -> CodeBox {
    let natural = code_natural(&pane.text, clean);
    let capped = natural > CAP + CAP_SLACK;
    if !capped {
        return CodeBox {
            height: natural,
            capped: false,
            fade: 0.,
            scroll: false,
        };
    }
    let full = natural.min(OPEN_MAX);
    let t = mark::ease((pane.expansion_age_ms / CODE_MS).clamp(0., 1.));
    let height = if pane.expanded {
        CAP + (full - CAP) * t
    } else {
        full + (CAP - full) * t
    };
    let span = (full - CAP).max(1.);
    let opened = ((height - CAP) / span).clamp(0., 1.);
    CodeBox {
        height,
        capped: true,
        fade: 1. - opened,
        scroll: pane.expanded && t > 0.98 && natural > OPEN_MAX,
    }
}

pub(super) fn section_height(pane: &ToolCallSection, clean: bool) -> f32 {
    let head = if clean { 28. } else { 24. };
    let more = if clean { 20. } else { 21.5 };
    let box_h = code_box(pane, clean);
    let mut height = head + 6. + box_h.height;
    if box_h.capped {
        height += 6. + more;
    }
    height
}

fn tokens(text: &str) -> Vec<(Tok, String)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        if let Some(end) = take_string(bytes, i) {
            let kind = if colon_after(bytes, end) {
                Tok::Key
            } else {
                Tok::Str
            };
            out.push((kind, text[i..end].to_string()));
            i = end;
            continue;
        }
        if word_edge(bytes, i) {
            if let Some(end) = take_lit(bytes, i) {
                out.push((Tok::Lit, text[i..end].to_string()));
                i = end;
                continue;
            }
            if let Some(end) = take_num(bytes, i) {
                out.push((Tok::Num, text[i..end].to_string()));
                i = end;
                continue;
            }
        }
        let start = i;
        i += 1;
        while i < bytes.len() && take_string(bytes, i).is_none() && !token_here(bytes, i) {
            i += 1;
        }
        out.push((Tok::Mark, text[start..i].to_string()));
    }
    out
}

fn token_here(bytes: &[u8], i: usize) -> bool {
    word_edge(bytes, i) && (take_lit(bytes, i).is_some() || take_num(bytes, i).is_some())
}

fn word_edge(bytes: &[u8], i: usize) -> bool {
    i == 0 || !is_word(bytes[i - 1])
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn take_string(bytes: &[u8], i: usize) -> Option<usize> {
    if i >= bytes.len() || bytes[i] != b'"' {
        return None;
    }
    let mut j = i + 1;
    while j < bytes.len() {
        if bytes[j] == b'\\' {
            j = j.saturating_add(2);
            continue;
        }
        if bytes[j] == b'"' {
            return Some(j + 1);
        }
        j += 1;
    }
    None
}

fn colon_after(bytes: &[u8], mut i: usize) -> bool {
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    i < bytes.len() && bytes[i] == b':'
}

fn take_lit(bytes: &[u8], i: usize) -> Option<usize> {
    for word in [b"true".as_slice(), b"false".as_slice(), b"null".as_slice()] {
        if bytes[i..].starts_with(word) {
            let end = i + word.len();
            if end == bytes.len() || !is_word(bytes[end]) {
                return Some(end);
            }
        }
    }
    None
}

fn take_num(bytes: &[u8], i: usize) -> Option<usize> {
    let mut j = i;
    if bytes.get(j) == Some(&b'-') {
        j += 1;
    }
    let digits = j;
    while j < bytes.len() && bytes[j].is_ascii_digit() {
        j += 1;
    }
    if j == digits {
        return None;
    }
    if j < bytes.len() && bytes[j] == b'.' {
        j += 1;
        let frac = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == frac {
            return None;
        }
    }
    if j < bytes.len() && (bytes[j] == b'e' || bytes[j] == b'E') {
        let mark = j;
        j += 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == exp {
            j = mark;
        }
    }
    Some(j)
}

pub(super) fn section(
    card: &ToolCallCard,
    call: &ToolCall,
    pane: ToolCallPane,
    data: &ToolCallSection,
    title: &str,
    tone: &Tone,
) -> AnyElement {
    let head = if tone.clean { 28. } else { 24. };
    let shown = code_box(data, tone.clean);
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
                .child(copy_button(card, &call.id, pane, data, tone)),
        )
        .child(code_frame(&data.text, &call.id, pane, &shown, tone));
    if shown.capped {
        block = block.child(more_button(card, &call.id, pane, data.expanded, tone));
    }
    block.into_any_element()
}

pub(super) fn section_label(title: &str, tone: &Tone) -> AnyElement {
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
    card: &ToolCallCard,
    id: &SharedString,
    pane: ToolCallPane,
    data: &ToolCallSection,
    tone: &Tone,
) -> AnyElement {
    let copied = data.copied_age_ms.is_some();
    let age = data.copied_age_ms.unwrap_or(0.);
    let box_size = if tone.clean { 28. } else { 24. };
    let icon = if tone.clean { 16. } else { 14. };
    let which = if pane == ToolCallPane::Args {
        "args"
    } else {
        "result"
    };
    let hover = hue(if tone.clean { tone.wash } else { tone.hover });
    let mut button = div()
        .id(format!("tcl-copy-{which}-{id}"))
        .relative()
        .size(px(box_size))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |el| el.bg(hover))
        .on_click(card.click(ToolCallEvent::Copy {
            id: id.clone(),
            pane,
            text: data.text.clone(),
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
    id: &SharedString,
    pane: ToolCallPane,
    shown: &CodeBox,
    tone: &Tone,
) -> AnyElement {
    let which = if pane == ToolCallPane::Args {
        "args"
    } else {
        "result"
    };
    let mut scroller = div()
        .id(format!("tcl-code-{which}-{id}"))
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
    card: &ToolCallCard,
    id: &SharedString,
    pane: ToolCallPane,
    expanded: bool,
    tone: &Tone,
) -> AnyElement {
    let height = if tone.clean { 20. } else { 21.5 };
    let labels = &card.snapshot.labels;
    let label = if expanded {
        &labels.show_less
    } else {
        &labels.show_all
    };
    let which = if pane == ToolCallPane::Args {
        "args"
    } else {
        "result"
    };
    let ink = hue(tone.ink);
    div()
        .id(format!("tcl-more-{which}-{id}"))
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
        .on_click(card.click(ToolCallEvent::ToggleMore {
            id: id.clone(),
            pane,
        }))
        .child(label.clone())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{Tok, ToolCallSection, code_box, tokens};

    #[test]
    fn long_panes_are_capped_without_affecting_the_other_pane() {
        for clean in [false, true] {
            let long = (0..40)
                .map(|row| format!("  \"row_{row}\": {row}"))
                .collect::<Vec<_>>()
                .join("\n");
            let mut args = ToolCallSection {
                text: long.clone().into(),
                expanded: false,
                expansion_age_ms: 1_000.,
                copied_age_ms: None,
            };
            let result = ToolCallSection {
                text: long.into(),
                expanded: false,
                expansion_age_ms: 1_000.,
                copied_age_ms: None,
            };
            let collapsed = code_box(&args, clean);
            assert!(collapsed.capped && !collapsed.scroll);
            assert!((collapsed.height - 220.).abs() < 0.1);
            args.expanded = true;
            let expanded = code_box(&args, clean);
            assert!((expanded.height - 640.).abs() < 0.1);
            assert!(expanded.scroll);
            assert!((code_box(&result, clean).height - 220.).abs() < 0.1);
            args.text = "{}".into();
            assert!(!code_box(&args, clean).capped);
        }
    }

    #[test]
    fn highlights_keys_strings_numbers_and_literals() {
        let painted: Vec<_> = tokens("{\n  \"query\": \"CRM\",\n  \"n\": 5,\n  \"ok\": true\n}")
            .into_iter()
            .filter(|(kind, _)| *kind != Tok::Mark)
            .collect();
        assert_eq!(
            painted,
            [
                (Tok::Key, "\"query\"".into()),
                (Tok::Str, "\"CRM\"".into()),
                (Tok::Key, "\"n\"".into()),
                (Tok::Num, "5".into()),
                (Tok::Key, "\"ok\"".into()),
                (Tok::Lit, "true".into()),
            ]
        );
    }
}
