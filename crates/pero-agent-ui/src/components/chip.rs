use gpui_kit::prelude::*;
use gpui_kit::{div, px, App, FontWeight, Hsla, Pixels, SharedString, Window};

#[derive(gpui_kit::IntoElement)]
pub(crate) struct TextChip {
    label: SharedString,
    bg: Hsla,
    fg: Hsla,
    height: Pixels,
    radius: Pixels,
}

impl TextChip {
    pub(crate) fn new(
        label: impl Into<SharedString>,
        bg: Hsla,
        fg: Hsla,
        height: Pixels,
        radius: Pixels,
    ) -> Self {
        Self {
            label: label.into(),
            bg,
            fg,
            height,
            radius,
        }
    }
}

impl RenderOnce for TextChip {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .h(self.height)
            .px(px(6.))
            .rounded(self.radius)
            .flex()
            .items_center()
            .bg(self.bg)
            .text_size(px(11.))
            .line_height(self.height)
            .font_weight(FontWeight::MEDIUM)
            .text_color(self.fg)
            .child(self.label)
    }
}
