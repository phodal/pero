//! Responsive heading for a tool call disclosure.

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, FontWeight, Hsla, Pixels, SharedString, Window, div, px, relative,
};

pub struct ToolCallText {
    pub text: SharedString,
    pub size: Pixels,
    pub line_height: Pixels,
    pub color: Hsla,
    pub font_family: Option<SharedString>,
    pub weight: FontWeight,
}

impl ToolCallText {
    fn label(self) -> impl Styled + IntoElement {
        div()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_size(self.size)
            .line_height(self.line_height)
            .text_color(self.color)
            .font_weight(self.weight)
            .when_some(self.font_family, |el, family| el.font_family(family))
            .child(self.text)
    }
}

#[derive(gpui_kit::IntoElement)]
pub struct ToolCallHeading {
    pub icon: Option<AnyElement>,
    pub primary: ToolCallText,
    pub detail: Option<ToolCallText>,
    pub status: Option<AnyElement>,
    pub disclosure: AnyElement,
    pub gap: Pixels,
}

impl RenderOnce for ToolCallHeading {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let primary = self.primary.label();
        let labels = div().flex().flex_1().min_w_0().items_baseline().gap(px(8.));
        let labels = match self.detail {
            Some(detail) => labels
                .child(primary.max_w(relative(0.55)))
                .child(detail.label().flex_1()),
            None => labels.child(primary.flex_1()),
        };
        div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap(self.gap)
            .children(self.icon.map(|icon| div().flex_none().child(icon)))
            .child(labels)
            .children(self.status.map(|status| div().flex_none().child(status)))
            .child(div().flex_none().child(self.disclosure))
    }
}
