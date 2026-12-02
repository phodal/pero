//! Compact count with a status marker and a localized label.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, BoxShadow, Hsla, Pixels, SharedString, Window, div, px};

pub enum ActivityMarker {
    Halo(Hsla),
    Dot(Hsla),
}

#[derive(gpui_kit::IntoElement)]
pub struct ActivityCount {
    pub marker: ActivityMarker,
    pub counter: Option<AnyElement>,
    pub label: SharedString,
    pub color: Hsla,
    pub size: Pixels,
    pub line_height: Pixels,
}

impl RenderOnce for ActivityCount {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let circle = div().flex_shrink_0().rounded_full();
        let marker = match self.marker {
            ActivityMarker::Halo(color) => circle.size(px(8.)).mr(px(2.)).shadow(vec![
                BoxShadow::new(px(0.), px(0.), color)
                    .spread_radius(px(1.5))
                    .inset(),
            ]),
            ActivityMarker::Dot(color) => circle.size(px(6.)).ml(px(1.)).mr(px(3.)).bg(color),
        };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(4.))
            .child(marker)
            .children(self.counter)
            .child(
                div()
                    .flex_shrink_0()
                    .h(self.line_height)
                    .text_size(self.size)
                    .line_height(self.line_height)
                    .text_color(self.color)
                    .whitespace_nowrap()
                    .child(self.label),
            )
    }
}
