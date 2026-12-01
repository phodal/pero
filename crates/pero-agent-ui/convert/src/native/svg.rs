use std::collections::BTreeMap;
use std::sync::Arc;

use gpui_kit::{Image, ImageFormat};

use crate::session::{Element, Node};

use super::styles::Properties;

pub(super) fn svg_image(root: &Element, styles: &BTreeMap<String, Properties>) -> Arc<Image> {
    let mut out = String::new();
    write_element(root, styles, &mut out);
    Arc::new(Image::from_bytes(ImageFormat::Svg, out.into_bytes()))
}

fn write_element(element: &Element, all: &BTreeMap<String, Properties>, out: &mut String) {
    let tag = element.tag.as_str();
    if !matches!(
        tag,
        "svg"
            | "g"
            | "defs"
            | "path"
            | "rect"
            | "circle"
            | "ellipse"
            | "line"
            | "polyline"
            | "polygon"
            | "text"
            | "tspan"
            | "clipPath"
            | "mask"
            | "pattern"
            | "linearGradient"
            | "radialGradient"
            | "stop"
            | "symbol"
            | "use"
            | "title"
            | "desc"
            | "marker"
    ) {
        return;
    }
    out.push('<');
    out.push_str(tag);
    if tag == "svg" {
        out.push_str(" xmlns=\"http://www.w3.org/2000/svg\"");
    }
    for (key, value) in &element.attrs {
        let key = match key.as_str() {
            "className" => "class",
            "fillRule" => "fill-rule",
            "clipRule" => "clip-rule",
            "clipPath" => "clip-path",
            "strokeWidth" => "stroke-width",
            "strokeLinecap" => "stroke-linecap",
            "strokeLinejoin" => "stroke-linejoin",
            "strokeDasharray" => "stroke-dasharray",
            "strokeDashoffset" => "stroke-dashoffset",
            "strokeOpacity" => "stroke-opacity",
            "fillOpacity" => "fill-opacity",
            "stopColor" => "stop-color",
            "stopOpacity" => "stop-opacity",
            "markerEnd" => "marker-end",
            "markerStart" => "marker-start",
            "textAnchor" => "text-anchor",
            "dominantBaseline" => "dominant-baseline",
            "fontSize" => "font-size",
            "xlinkHref" => "href",
            name => name,
        };
        let value = value.text();
        if !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || key.starts_with("on")
            || key == "xmlns"
            || (key == "href" && !value.starts_with('#'))
        {
            continue;
        }
        out.push(' ');
        out.push_str(key);
        out.push_str("=\"");
        escape(&value, out);
        out.push('"');
    }
    if let Some(styles) = all.get(&element.id) {
        out.push_str(" style=\"");
        for (key, value) in styles {
            if matches!(
                key.as_str(),
                "color"
                    | "display"
                    | "visibility"
                    | "opacity"
                    | "fill"
                    | "fill-rule"
                    | "fill-opacity"
                    | "stroke"
                    | "stroke-width"
                    | "stroke-opacity"
                    | "stroke-dasharray"
                    | "stroke-dashoffset"
                    | "stroke-linecap"
                    | "stroke-linejoin"
                    | "stop-color"
                    | "stop-opacity"
                    | "font-size"
                    | "font-family"
                    | "text-anchor"
                    | "transform"
            ) {
                out.push_str(key);
                out.push(':');
                escape(value, out);
                out.push(';');
            }
        }
        out.push('"');
    }
    out.push('>');
    for node in &element.children {
        match node {
            Node::Element(node) => write_element(node, all, out),
            Node::Text { text, .. } => escape(text, out),
        }
    }
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}
