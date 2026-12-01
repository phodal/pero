use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, Hsla, SharedString, Window, div, px};

use crate::look::Look;

#[derive(gpui_kit::IntoElement)]
pub(crate) struct TextChip {
    label: SharedString,
    look: Look,
    bg: Hsla,
    fg: Hsla,
}

impl TextChip {
    pub(crate) fn new(label: impl Into<SharedString>, look: Look, bg: Hsla, fg: Hsla) -> Self {
        Self {
            label: label.into(),
            look,
            bg,
            fg,
        }
    }
}

impl RenderOnce for TextChip {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (height, font, radius) = match self.look {
            Look::Clean | Look::Default => (px(18.), px(11.), px(5.)),
        };
        div()
            .h(height)
            .px(px(6.))
            .rounded(radius)
            .flex()
            .items_center()
            .bg(self.bg)
            .text_size(font)
            .line_height(height)
            .font_weight(FontWeight::MEDIUM)
            .text_color(self.fg)
            .child(self.label)
    }
}
