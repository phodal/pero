//! The text of an answer option, shared by the Decision Card and question forms.

use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, Hsla, Pixels, SharedString, Window, div};

#[derive(Clone, Copy)]
pub enum DecisionOptionLayout {
    Compact,
    Wrapped,
}

#[derive(gpui_kit::IntoElement)]
pub struct DecisionOptionContent {
    pub title: SharedString,
    pub description: SharedString,
    pub title_size: Pixels,
    pub title_line_height: Pixels,
    pub title_color: Option<Hsla>,
    pub description_size: Pixels,
    pub description_line_height: Pixels,
    pub description_color: Hsla,
    pub layout: DecisionOptionLayout,
}

impl RenderOnce for DecisionOptionContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let compact = matches!(self.layout, DecisionOptionLayout::Compact);
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .text_left()
            .child(
                div()
                    .text_size(self.title_size)
                    .line_height(self.title_line_height)
                    .font_weight(FontWeight::MEDIUM)
                    .when_some(self.title_color, |el, color| el.text_color(color))
                    .whitespace_normal()
                    .overflow_hidden()
                    .when(compact, |el| el.line_clamp(2))
                    .child(self.title),
            )
            .when(!self.description.is_empty(), |el| {
                el.child(
                    div()
                        .text_size(self.description_size)
                        .line_height(self.description_line_height)
                        .text_color(self.description_color)
                        .whitespace_normal()
                        .overflow_hidden()
                        .when(compact, |el| el.whitespace_nowrap().text_ellipsis())
                        .child(self.description),
                )
            })
    }
}
