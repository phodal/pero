//! Surfaces and action faces for the permission card.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, BoxShadow, FontWeight, Hsla, Pixels, div, px};

pub const PERMISSION_CARD_WIDTH: f32 = 400.;
pub const PERMISSION_CARD_RADIUS: f32 = 10.;
pub const PERMISSION_ACTION_RADIUS: f32 = 6.;
pub const PERMISSION_ACTION_HEIGHT: f32 = 28.;

#[derive(Clone, Copy)]
pub struct PermissionSurface {
    pub background: Hsla,
    pub outline: Hsla,
    pub shadow: Hsla,
}

impl PermissionSurface {
    pub fn shadows(self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(0.), self.outline).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), self.shadow)
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), self.shadow.opacity(0.5)).blur_radius(px(2.)),
        ]
    }

    pub fn paint<E: Styled>(self, el: E, radius: Pixels) -> E {
        el.rounded(radius)
            .bg(self.background)
            .shadow(self.shadows())
    }

    pub fn mark(self, content: AnyElement) -> AnyElement {
        self.paint(
            div()
                .size(px(28.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .child(content),
            px(7.),
        )
        .into_any_element()
    }
}

pub fn permission_action_face<E: Styled>(
    action: E,
    background: Hsla,
    foreground: Hsla,
    radius: Pixels,
) -> E {
    action
        .rounded(radius)
        .bg(background)
        .text_color(foreground)
        .font_weight(FontWeight::MEDIUM)
}
