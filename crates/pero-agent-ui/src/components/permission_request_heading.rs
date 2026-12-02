//! Stacked permission request label and operation details.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, Window, div};

#[derive(gpui_kit::IntoElement)]
pub struct PermissionRequestHeading {
    pub label: AnyElement,
    pub detail: Option<AnyElement>,
    pub gap: Pixels,
}

impl RenderOnce for PermissionRequestHeading {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(self.gap)
            .child(self.label)
            .children(self.detail)
    }
}
