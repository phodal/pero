//! Context occupancy for the composer, opened from the usage control.
//!
//! The popover is the affectUI context meter: one bar for the measured window,
//! the percent, and how much remains before the 80% compact line. Input, output
//! and cost stay separate rows — they are not slices of that window.
use crate::theme::Palette;
use gpui_kit::{
    component::{Sizable, button::*, popover::Popover},
    prelude::*,
    *,
};
use pero_contracts::{i18n::text, usage::SessionUsage};

const COMPACT_AT: f64 = 0.8;

pub fn render_usage(usage: &SessionUsage, locale: &str, palette: &Palette, cx: &App) -> impl IntoElement {
    let context_label = text(locale, "chat.usage_context");
    let summary = usage
        .context_ratio()
        .map(|ratio| format!("{context_label} {:.0}%", ratio * 100.0))
        .unwrap_or_else(|| text(locale, "chat.usage").into());
    let appearance = pero_theme::UiAppearance::global(cx);
    div()
        .id("chat-usage-row")
        .flex_shrink_0()
        .text_size(appearance.text(pero_theme::TextRole::Caption))
        .text_color(palette.text_muted)
        .child(
            Popover::new("chat-usage")
                .anchor(Anchor::BottomRight)
                .offset(px(8.))
                .trigger(
                    Button::new("chat-usage-trigger")
                        .ghost()
                        .small()
                        .h(px(appearance.typography.control_height()))
                        .label(summary)
                        .accessibility_label(text(locale, "chat.usage")),
                )
                .w(px(300.))
                .p(px(12.))
                .text_size(px(13.))
                .text_color(palette.text)
                .child(usage_card(usage, locale, palette)),
        )
}

fn usage_card(usage: &SessionUsage, locale: &str, palette: &Palette) -> impl IntoElement {
    let label = text(locale, "chat.usage_context");
    let ratio = usage.context_ratio();
    let over = ratio.is_some_and(|ratio| ratio >= COMPACT_AT);
    let mut card = div().w_full().flex().flex_col();
    card = card.child(head(label, ratio, over, palette));
    if let Some(ratio) = ratio {
        card = card.child(meter(ratio, over, palette)).child(meta(usage, locale, palette));
    } else if let Some(used) = usage.context_used {
        card = card.child(
            div()
                .mt(px(8.))
                .text_size(px(12.))
                .text_color(palette.text_muted)
                .child(fmt_tokens(used)),
        );
    }
    let details = detail_rows(usage, locale, palette);
    if !details.is_empty() {
        let mut list = div()
            .mt(px(8.))
            .pt(px(8.))
            .border_t(px(0.5))
            .border_color(palette.border)
            .flex()
            .flex_col()
            .gap(px(4.));
        for (name, value) in details {
            list = list.child(detail_line(name, value, palette));
        }
        card = card.child(list);
    }
    card
}

fn head(label: &str, ratio: Option<f64>, over: bool, palette: &Palette) -> impl IntoElement {
    div()
        .w_full()
        .h(px(20.))
        .flex()
        .items_center()
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.text)
                .child(label.to_string()),
        )
        .when_some(ratio, |row, ratio| {
            let pct = (ratio * 100.0).round().clamp(0.0, 999.0) as u32;
            row.child(
                div()
                    .min_w(px(34.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if over { palette.warning } else { palette.text })
                    .text_right()
                    .child(format!("{pct}%")),
            )
        })
}

fn meter(ratio: f64, over: bool, palette: &Palette) -> impl IntoElement {
    let fill = (ratio as f32).clamp(0., 1.);
    div()
        .relative()
        .w_full()
        .mt(px(10.))
        .h(px(16.))
        .child(
            div()
                .absolute()
                .top(px(4.))
                .left_0()
                .right_0()
                .h(px(8.))
                .rounded(px(3.))
                .bg(palette.surface_muted)
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(fill))
                        .bg(if over { palette.warning } else { palette.info }),
                ),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(COMPACT_AT as f32))
                .ml(px(-0.5))
                .w(px(0.))
                .border_l(px(1.))
                .border_dashed()
                .border_color(palette.warning)
                .opacity(0.8),
        )
}

fn meta(usage: &SessionUsage, locale: &str, palette: &Palette) -> impl IntoElement {
    let used = usage.context_used.unwrap_or(0);
    let capacity = usage.context_capacity.unwrap_or(0);
    let amount = text(locale, "chat.usage_amount")
        .replace("{used}", &fmt_tokens(used))
        .replace("{capacity}", &fmt_tokens(capacity));
    let end = if used >= capacity {
        text(locale, "chat.usage_full").to_string()
    } else {
        let left = capacity.saturating_sub(used);
        let mark = ((capacity as f64) * COMPACT_AT).round() as u64;
        text(locale, "chat.usage_remain")
            .replace("{left}", &fmt_tokens(left))
            .replace("{mark}", &fmt_tokens(mark))
    };
    div()
        .mt(px(4.))
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(palette.text_muted)
        .child(div().flex_shrink_0().text_color(palette.text).child(amount))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(end),
        )
}

fn detail_rows(usage: &SessionUsage, locale: &str, _palette: &Palette) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    if let Some(tokens) = usage.input_tokens {
        rows.push((text(locale, "chat.usage_input").into(), fmt_tokens(tokens)));
    }
    if let Some(tokens) = usage.output_tokens {
        rows.push((text(locale, "chat.usage_output").into(), fmt_tokens(tokens)));
    }
    if let Some(cost) = &usage.cost {
        rows.push((
            text(locale, "chat.usage_cost").into(),
            format!("{:.4} {}", cost.amount, cost.currency),
        ));
    }
    rows
}

fn detail_line(name: String, value: String, palette: &Palette) -> impl IntoElement {
    div()
        .h(px(22.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .text_size(px(12.))
        .line_height(px(16.))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(palette.text)
                .child(name),
        )
        .child(div().flex_shrink_0().text_color(palette.text_muted).child(value))
}

fn fmt_tokens(tokens: u64) -> String {
    if tokens < 1_000 {
        return tokens.to_string();
    }
    if tokens < 100_000 {
        let tenths = (tokens as f64 / 100.0).round() as u64;
        let whole = tenths / 10;
        let frac = tenths % 10;
        return if frac == 0 { format!("{whole}K") } else { format!("{whole}.{frac}K") };
    }
    if tokens < 1_000_000 {
        return format!("{}K", (tokens as f64 / 1_000.0).round() as u64);
    }
    let tenths = (tokens as f64 / 100_000.0).round() as u64;
    let whole = tenths / 10;
    let frac = tenths % 10;
    if frac == 0 { format!("{whole}M") } else { format!("{whole}.{frac}M") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_labels_match_the_compaction_meter() {
        assert_eq!(fmt_tokens(400), "400");
        assert_eq!(fmt_tokens(3_200), "3.2K");
        assert_eq!(fmt_tokens(102_183), "102K");
        assert_eq!(fmt_tokens(258_400), "258K");
        assert_eq!(fmt_tokens(1_250_000), "1.3M");
    }
}
