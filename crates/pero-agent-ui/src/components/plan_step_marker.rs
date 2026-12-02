//! Plan step markers shared by the Agent Plan and Markdown execution plans.

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, BoxShadow, FontFeatures, FontWeight, Hsla, Pixels, Window, div, px,
};
use std::sync::Arc;

pub enum PlanStepMark {
    Number(usize),
    Glyph(AnyElement),
}

#[derive(gpui_kit::IntoElement)]
pub struct PlanStepMarker {
    pub mark: PlanStepMark,
    pub background: Hsla,
    pub foreground: Hsla,
    pub margin: Pixels,
    pub shadows: Vec<BoxShadow>,
    pub dashed_border: Option<Hsla>,
}

impl RenderOnce for PlanStepMarker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let marker = div()
            .size(px(20.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .mx(self.margin)
            .bg(self.background)
            .text_color(self.foreground)
            .text_size(px(11.))
            .line_height(px(11.))
            .font_weight(FontWeight::MEDIUM)
            .when(!self.shadows.is_empty(), |el| el.shadow(self.shadows))
            .when_some(self.dashed_border, |el, color| {
                el.border_1().border_dashed().border_color(color)
            });
        match self.mark {
            PlanStepMark::Number(number) => marker
                .font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)])))
                .child(div().line_height(px(11.)).child(number.to_string())),
            PlanStepMark::Glyph(glyph) => marker.child(glyph),
        }
    }
}
