//! Project authored column tracks onto native rows when columns differ in size.

use std::collections::BTreeMap;

use gpui_kit::prelude::*;
use gpui_kit::*;
use lightningcss::properties::grid::{
    RepeatCount, TrackBreadth, TrackListItem, TrackSize, TrackSizing,
};
use lightningcss::properties::{Property, PropertyId};
use lightningcss::stylesheet::{ParserOptions, PrinterOptions};
use lightningcss::traits::ToCss;

use crate::session::Node;

use super::layout::length;
use super::styles::{Properties, px_value};

pub(super) struct GridColumns {
    tracks: Vec<Track>,
    column_gap: f32,
    centered: bool,
    row_height: Option<Length>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Track {
    Content,
    Fixed(Length),
    Bounded(Length),
    Fraction(f32),
}

impl GridColumns {
    pub fn read(style: &Properties) -> Option<Self> {
        if !matches!(
            style.get("display").map(String::as_str),
            Some("grid" | "inline-grid")
        ) {
            return None;
        }
        let row_height = style.get("grid-auto-rows").and_then(|value| length(value));
        let wraps_anywhere = style
            .get("overflow-wrap")
            .is_some_and(|value| value == "anywhere");
        let mut tracks = Vec::new();
        if let Some(value) = style.get("grid-template-columns") {
            let Property::GridTemplateColumns(TrackSizing::TrackList(list)) =
                Property::parse_string(
                    PropertyId::GridTemplateColumns,
                    value,
                    ParserOptions::default(),
                )
                .ok()?
            else {
                return None;
            };
            for item in list.items {
                match item {
                    TrackListItem::TrackSize(size) => tracks.push(Track::read(&size)),
                    TrackListItem::TrackRepeat(repeat) => {
                        let RepeatCount::Number(count) = repeat.count else {
                            return None;
                        };
                        for _ in 0..count.clamp(0, 64) {
                            tracks.extend(repeat.track_sizes.iter().map(Track::read));
                        }
                    }
                }
            }
        } else if row_height.is_some()
            || (wraps_anywhere
                && style
                    .get("width")
                    .is_none_or(|width| width != "max-content"))
        {
            tracks.push(Track::Fraction(1.0));
        }
        if tracks.is_empty()
            || (row_height.is_none()
                && !wraps_anywhere
                && tracks.len() > 1
                && tracks.iter().all(|track| *track == tracks[0])
                && matches!(tracks[0], Track::Fraction(_)))
        {
            return None;
        }
        let column_gap = style
            .get("column-gap")
            .and_then(|value| px_value(value))
            .or_else(|| {
                style
                    .get("gap")
                    .and_then(|value| value.split_whitespace().last().and_then(px_value))
            })
            .unwrap_or(0.);
        Some(Self {
            tracks,
            column_gap,
            row_height,
            centered: style
                .get("place-content")
                .or_else(|| style.get("justify-content"))
                .is_some_and(|value| value == "center"),
        })
    }

    pub fn rows(
        &self,
        children: &[&Node],
        mut render: impl FnMut(&Node) -> AnyElement,
    ) -> Vec<AnyElement> {
        children
            .chunks(self.tracks.len())
            .map(|row| {
                let mut layout = div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .items_start()
                    .gap(px(self.column_gap));
                if self.centered {
                    layout = layout.justify_center();
                }
                if let Some(height) = self.row_height {
                    layout = layout.h(height).flex_shrink_0().items_stretch();
                }
                layout
                    .children(row.iter().zip(&self.tracks).map(|(node, track)| {
                        let el = if self.row_height.is_some() {
                            div().grid().grid_cols(1).grid_rows(1)
                        } else {
                            div().flex().flex_col()
                        };
                        match track {
                            Track::Content => el.flex_shrink_0(),
                            Track::Fixed(size) => el.w(*size).flex_shrink_0(),
                            Track::Bounded(size) => el.w_full().max_w(*size),
                            Track::Fraction(weight) => {
                                el.flex_grow(*weight).flex_basis(px(0.)).min_w_0()
                            }
                        }
                        .child(render(node))
                    }))
                    .into_any_element()
            })
            .collect()
    }
}

impl Track {
    fn read(size: &TrackSize) -> Self {
        let bounded = |length_percent: &lightningcss::values::length::LengthPercentage| {
            length_percent
                .to_css_string(PrinterOptions::default())
                .ok()
                .as_deref()
                .and_then(length)
        };
        match size {
            TrackSize::TrackBreadth(TrackBreadth::Flex(weight))
            | TrackSize::MinMax {
                max: TrackBreadth::Flex(weight),
                ..
            } => Track::Fraction(*weight),
            TrackSize::TrackBreadth(TrackBreadth::Length(value)) => {
                bounded(value).map(Self::Fixed).unwrap_or(Self::Content)
            }
            TrackSize::MinMax {
                max: TrackBreadth::Length(value),
                ..
            }
            | TrackSize::FitContent(value) => {
                bounded(value).map(Self::Bounded).unwrap_or(Self::Content)
            }
            _ => Self::Content,
        }
    }
}

pub(super) fn rendered_children<'a>(
    children: &'a [Node],
    styles: &BTreeMap<String, Properties>,
) -> Vec<&'a Node> {
    let mut rendered = Vec::new();
    for child in children {
        if let Node::Element(element) = child {
            match styles[&element.id].get("display").map(String::as_str) {
                Some("none") => continue,
                Some("contents") if element.events.is_empty() => {
                    rendered.extend(rendered_children(&element.children, styles));
                    continue;
                }
                _ => {}
            }
        }
        rendered.push(child);
    }
    rendered
}

#[cfg(test)]
mod tests {
    use super::{GridColumns, Track};
    use gpui_kit::px;
    use std::collections::BTreeMap;

    #[test]
    fn mixed_columns_keep_content_and_fractional_widths() {
        let css = |tracks: &str| {
            BTreeMap::from([
                ("display".to_owned(), "grid".to_owned()),
                ("grid-template-columns".to_owned(), tracks.to_owned()),
            ])
        };
        let centered = GridColumns::read(&css("minmax(0, 420px)")).unwrap();
        assert_eq!(centered.tracks, vec![Track::Bounded(px(420.).into())]);
        let mixed = GridColumns::read(&css("auto minmax(0, 1fr) auto")).unwrap();
        assert_eq!(
            mixed.tracks,
            vec![Track::Content, Track::Fraction(1.), Track::Content]
        );
        assert!(GridColumns::read(&css("repeat(3, 1fr)")).is_none());
        let mut implicit = css("1fr");
        implicit.remove("grid-template-columns");
        implicit.insert("grid-auto-rows".to_owned(), "48px".to_owned());
        let rows = GridColumns::read(&implicit).unwrap();
        assert_eq!(rows.tracks, vec![Track::Fraction(1.)]);
        assert_eq!(rows.row_height, Some(px(48.).into()));
    }
}
