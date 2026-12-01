//! Map computed CSS to the primitives provided by GPUI.

use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use gpui_kit::prelude::*;
use gpui_kit::*;
use lightningcss::properties::{Property, PropertyId};
use lightningcss::stylesheet::ParserOptions;
use lightningcss::vendor_prefix::VendorPrefix;

use super::styles::{Properties, color, px_value};
use super::translation::Translation;
use crate::session::Bounds as NativeBounds;

pub(super) type Measurements = Rc<RefCell<BTreeMap<String, NativeBounds>>>;

pub(super) struct MeasuredElement {
    child: AnyElement,
    translation: Translation,
    id: String,
    measurements: Measurements,
    scroll: Option<ScrollHandle>,
}

impl MeasuredElement {
    pub fn new(
        child: AnyElement,
        style: &Properties,
        id: String,
        measurements: Measurements,
        scroll: Option<ScrollHandle>,
    ) -> Self {
        Self {
            child,
            translation: Translation::read(style),
            id,
            measurements,
            scroll,
        }
    }
}

impl Element for MeasuredElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let offset = self.translation.offset(bounds.size);
        let origin = bounds.origin + offset;
        window.with_element_offset(offset, |window| self.child.prepaint(window, cx));
        let (scroll, max) = self.scroll.as_ref().map_or_else(
            || (Point::default(), Point::default()),
            |scroll| (scroll.offset(), scroll.max_offset()),
        );
        self.measurements.borrow_mut().insert(
            self.id.clone(),
            NativeBounds {
                x: f32::from(origin.x),
                y: f32::from(origin.y),
                width: f32::from(bounds.size.width),
                height: f32::from(bounds.size.height),
                scroll_left: -f32::from(scroll.x),
                scroll_top: -f32::from(scroll.y),
                scroll_width: f32::from(bounds.size.width) + f32::from(max.x).abs(),
                scroll_height: f32::from(bounds.size.height) + f32::from(max.y).abs(),
            },
        );
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

pub(super) fn layout(
    mut el: Stateful<Div>,
    tag: &str,
    style: &Properties,
    custom_grid: bool,
) -> Stateful<Div> {
    let get = |key: &str| style.get(key).map(String::as_str);
    if get("display") == Some("none") {
        return el.hidden();
    }
    el = match get("display") {
        Some("flex" | "inline-flex") => match get("flex-direction") {
            Some("column") => el.flex().flex_col(),
            Some("column-reverse") => el.flex().flex_col_reverse(),
            Some("row-reverse") => el.flex().flex_row_reverse(),
            _ => el.flex().flex_row(),
        },
        Some("grid" | "inline-grid") if custom_grid => el.flex().flex_col(),
        Some("grid" | "inline-grid")
            if get("grid-template-columns").is_none() && get("width") == Some("max-content") =>
        {
            el.grid().grid_cols_max_content(1)
        }
        Some("grid" | "inline-grid")
            if get("grid-template-columns").is_none() && get("place-items") == Some("center") =>
        {
            el.flex().flex_col().items_center().justify_center()
        }
        Some("grid" | "inline-grid") => {
            let columns = get("grid-template-columns").map(track_count).unwrap_or(1);
            el.grid().grid_cols(columns)
        }
        _ if matches!(
            tag,
            "span" | "em" | "strong" | "code" | "a" | "button" | "small" | "label"
        ) =>
        {
            el.flex().flex_row()
        }
        _ => el.flex().flex_col(),
    };

    if get("flex-wrap").is_some_and(|v| v != "nowrap") {
        el = el.flex_wrap();
    }
    let placement = get("place-items").and_then(|value| value.split_whitespace().next());
    el = match get("align-items").or(placement) {
        Some("center") => el.items_center(),
        Some("end" | "flex-end") => el.items_end(),
        Some("start" | "flex-start") => el.items_start(),
        Some("baseline") => el.items_baseline(),
        _ => el,
    };
    if custom_grid && get("place-content").is_some_and(|value| value == "center") {
        el = el.items_center();
    }
    el = match get("justify-content") {
        Some("center") => el.justify_center(),
        Some("end" | "flex-end") => el.justify_end(),
        Some("space-between") => el.justify_between(),
        Some("space-around") => el.justify_around(),
        Some("space-evenly") => el.justify_evenly(),
        _ => el,
    };
    if let Some(flex) = get("flex") {
        if flex
            .split_whitespace()
            .next()
            .and_then(|part| part.parse::<f32>().ok())
            .is_some_and(|value| value > 0.0)
        {
            el = el.flex_1();
        }
    }
    if get("flex-shrink") == Some("0") {
        el = el.flex_shrink_0();
    }
    if let Some(value) = get("flex-grow")
        .and_then(px_value)
        .filter(|value| *value >= 0.0)
    {
        el = el.flex_grow(value);
    }
    if matches!(get("position"), Some("absolute" | "fixed")) {
        el = el.absolute();
    } else {
        el = el.relative();
    }
    if get("overflow-wrap") == Some("anywhere") && get("min-width").is_none() {
        el = el.min_w_0();
    }
    if let Some(inset) = get("inset").and_then(edges) {
        let [top, right, bottom, left] = inset;
        el = el.top(top).right(right).bottom(bottom).left(left);
    }
    for (key, value) in style {
        if let Some(len) = length(value) {
            el = match key.as_str() {
                "width" => el.w(len),
                "height" => el.h(len),
                "min-width" => el.min_w(len),
                "min-height" => el.min_h(len),
                "max-width" => el.max_w(len),
                "max-height" => el.max_h(len),
                "top" => el.top(len),
                "right" => el.right(len),
                "bottom" => el.bottom(len),
                "left" => el.left(len),
                _ => el,
            };
        }
    }
    if let Some([top, right, bottom, left]) = get("margin").and_then(edges) {
        el = el.mt(top).mr(right).mb(bottom).ml(left);
    }
    if let Some(
        [
            Length::Definite(top),
            Length::Definite(right),
            Length::Definite(bottom),
            Length::Definite(left),
        ],
    ) = get("padding").and_then(edges)
    {
        el = el.pt(top).pr(right).pb(bottom).pl(left);
    }
    for (key, value) in style {
        if let Some(len) = length(value) {
            el = match key.as_str() {
                "margin-top" => el.mt(len),
                "margin-right" => el.mr(len),
                "margin-bottom" => el.mb(len),
                "margin-left" => el.ml(len),
                "padding-top" => {
                    if let Length::Definite(value) = len {
                        el.pt(value)
                    } else {
                        el
                    }
                }
                "padding-right" => {
                    if let Length::Definite(value) = len {
                        el.pr(value)
                    } else {
                        el
                    }
                }
                "padding-bottom" => {
                    if let Length::Definite(value) = len {
                        el.pb(value)
                    } else {
                        el
                    }
                }
                "padding-left" => {
                    if let Length::Definite(value) = len {
                        el.pl(value)
                    } else {
                        el
                    }
                }
                _ => el,
            }
        }
    }
    if let Some(gap) = get("gap") {
        let mut v = gap.split_whitespace().filter_map(px_value);
        if let Some(row) = v.next() {
            el = el.gap_y(px(row)).gap_x(px(v.next().unwrap_or(row)));
        }
    }
    if let Some(row) = get("row-gap").and_then(px_value) {
        el = el.gap_y(px(row));
    }
    if let Some(column) = get("column-gap").and_then(px_value) {
        el = el.gap_x(px(column));
    }
    if let Some(value) = get("color").and_then(color) {
        el = el.text_color(rgba(value));
    }
    if let Some(value) = get("background-color")
        .or_else(|| get("background"))
        .and_then(color)
    {
        el = el.bg(rgba(value));
    }
    if let Some(value) = get("font-size").and_then(px_value) {
        el = el.text_size(px(value));
    }
    if let Some(value) = get("font-family").and_then(|s| s.split(',').next()) {
        el = el.font_family(value.trim().trim_matches(['"', '\'']).to_owned());
    }
    if let Some(value) = get("font-weight") {
        let weight = match value {
            "bold" => 700.0,
            "normal" => 400.0,
            value => value.parse::<f32>().unwrap_or(400.0),
        };
        el = el.font_weight(FontWeight(weight));
    }
    if get("font-style") == Some("italic") {
        el = el.italic();
    }
    if let Some(value) = get("line-height").and_then(px_value) {
        let unitless = get("line-height").is_some_and(|v| v.parse::<f32>().is_ok());
        let value = if unitless {
            value * get("font-size").and_then(px_value).unwrap_or(16.0)
        } else {
            value
        };
        el = el.line_height(px(value));
    }
    el = match get("text-align") {
        Some("center") => el.text_center(),
        Some("right" | "end") => el.text_right(),
        _ => el,
    };
    if matches!(get("white-space"), Some("nowrap" | "pre")) {
        el = el.whitespace_nowrap();
    }
    if get("text-overflow") == Some("ellipsis") {
        el = el.text_ellipsis();
    }
    if let Some(radius) = get("border-radius").and_then(|value| {
        px_value(value)
            .or_else(|| value.split_whitespace().next().and_then(px_value))
            .or_else(|| {
                value
                    .strip_suffix('%')
                    .and_then(|p| p.parse::<f32>().ok())
                    .map(|p| if p >= 50.0 { 999.0 } else { 0.0 })
            })
    }) {
        el = el.rounded(px(radius));
    }
    if let Some(shadow) = get("box-shadow") {
        if let Ok(Property::BoxShadow(shadows, _)) = Property::parse_string(
            PropertyId::BoxShadow(VendorPrefix::None),
            shadow,
            ParserOptions::default(),
        ) {
            let shadows = shadows
                .into_iter()
                .filter_map(|source| {
                    let lightningcss::values::color::CssColor::RGBA(color) =
                        source.color.to_rgb().ok()?
                    else {
                        return None;
                    };
                    Some(BoxShadow {
                        color: rgba(u32::from_be_bytes([
                            color.red,
                            color.green,
                            color.blue,
                            color.alpha,
                        ]))
                        .into(),
                        offset: point(px(source.x_offset.to_px()?), px(source.y_offset.to_px()?)),
                        blur_radius: px(source.blur.to_px()?),
                        spread_radius: px(source.spread.to_px()?),
                        inset: source.inset,
                    })
                })
                .collect();
            el = el.shadow(shadows);
        }
    }
    if let Some(border) = get("border") {
        let width = border.split_whitespace().next().and_then(px_value);
        if let Some(width) = width.filter(|_| !border.contains("none")) {
            el = el.border(px(width));
            if let Some(value) = border.splitn(3, ' ').nth(2).and_then(color) {
                el = el.border_color(rgba(value));
            }
        }
    }
    if let Some(width) = get("border-width").and_then(px_value) {
        el = el.border(px(width));
    }
    if let Some(value) = get("border-color").and_then(color) {
        el = el.border_color(rgba(value));
    }
    if let Some(value) = get("opacity").and_then(px_value) {
        el = el.opacity(value.clamp(0.0, 1.0));
    }
    if get("visibility") == Some("hidden") {
        el = el.invisible();
    }
    if get("cursor") == Some("pointer") || tag == "button" {
        el = el.cursor_pointer();
    }
    if matches!(get("overflow"), Some("hidden" | "clip")) {
        el = el.overflow_hidden();
    }
    if matches!(
        get("overflow-y").or_else(|| get("overflow")),
        Some("auto" | "scroll")
    ) {
        el = el.overflow_y_scroll();
    }
    if matches!(
        get("overflow-x").or_else(|| get("overflow")),
        Some("auto" | "scroll")
    ) {
        el = el.overflow_x_scroll();
    }
    el
}

pub(super) fn length(value: &str) -> Option<Length> {
    if value == "auto" {
        return Some(auto());
    }
    if let Some(pct) = value.strip_suffix('%') {
        return pct
            .parse::<f32>()
            .ok()
            .map(|value| relative(value / 100.0).into());
    }
    px_value(value).map(|value| px(value).into())
}

fn edges(value: &str) -> Option<[Length; 4]> {
    let edges: Vec<_> = value
        .split_whitespace()
        .map(length)
        .collect::<Option<_>>()?;
    Some(match edges.as_slice() {
        [a] => [*a; 4],
        [a, b] => [*a, *b, *a, *b],
        [a, b, c] => [*a, *b, *c, *b],
        [a, b, c, d] => [*a, *b, *c, *d],
        _ => return None,
    })
}

fn track_count(value: &str) -> u16 {
    let mut depth = 0;
    let mut total = 0u16;
    let mut start = 0;
    for (index, c) in value.char_indices().chain([(value.len(), ' ')]) {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ' ' if depth == 0 => {
                let track = value[start..index].trim();
                if !track.is_empty() {
                    let count = track
                        .strip_prefix("repeat(")
                        .and_then(|s| s.split_once(','))
                        .and_then(|(count, _)| count.trim().parse::<u16>().ok())
                        .unwrap_or(1);
                    total = total.saturating_add(count);
                }
                start = index + 1;
            }
            _ => {}
        }
    }
    total.clamp(1, 64)
}
