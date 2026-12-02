//! A right-aligned bubble for a human prompt with caller-provided content.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, BoxShadow, DefiniteLength, Hsla, Pixels, Window, div};

pub struct PromptBubbleStyle {
    pub max_width: DefiniteLength,
    pub padding_x: Pixels,
    pub padding_y: Pixels,
    pub radius: Pixels,
    pub lower_right_radius: Pixels,
    pub background: Hsla,
    pub shadow: Vec<BoxShadow>,
}

#[derive(gpui_kit::IntoElement)]
pub struct PromptBubble {
    content: AnyElement,
    style: PromptBubbleStyle,
}

impl PromptBubble {
    pub fn new(content: impl IntoElement, style: PromptBubbleStyle) -> Self {
        Self {
            content: content.into_any_element(),
            style,
        }
    }
}

impl RenderOnce for PromptBubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .self_end()
            .max_w(self.style.max_width)
            .min_w_0()
            .px(self.style.padding_x)
            .py(self.style.padding_y)
            .rounded(self.style.radius)
            .rounded_br(self.style.lower_right_radius)
            .bg(self.style.background)
            .shadow(self.style.shadow)
            .child(self.content)
    }
}
