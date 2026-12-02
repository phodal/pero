//! Stop glyph shared by the Gallery and the chat composer.

use gpui_kit::prelude::*;
use gpui_kit::{App, Hsla, Window, div, px};

#[derive(gpui_kit::IntoElement)]
pub struct StopGlyph {
    pub color: Hsla,
}

impl RenderOnce for StopGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .size(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .child(div().size(px(8.)).rounded(px(2.)).bg(self.color))
    }
}
