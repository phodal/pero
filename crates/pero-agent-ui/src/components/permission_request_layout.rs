//! Pending permission card layout shared by Gallery and ChatPanel.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, Pixels, Window, div};

#[derive(gpui_kit::IntoElement)]
pub struct PermissionRequestLayout {
    pub content: AnyElement,
    pub actions: AnyElement,
    pub divider: Option<(Pixels, Hsla)>,
}

impl RenderOnce for PermissionRequestLayout {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().flex().flex_col().min_w_0().child(self.content).child(
            div()
                .min_w_0()
                .when_some(self.divider, |el, (width, color)| {
                    el.border_t(width).border_color(color)
                })
                .child(self.actions),
        )
    }
}
