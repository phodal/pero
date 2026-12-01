//! Facts lifted out of one preview. The converter owns these types.
//! They are the intermediate form between the syntax trees and the GPUI skeleton.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
pub struct ParserNames {
    pub javascript: String,
    pub css: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileStat {
    pub path: String,
    pub look: String,
    pub role: String,
    pub bytes: usize,
    pub statements: usize,
    pub imports: usize,
    pub parse_errors: Vec<String>,
    pub jsx_calls: usize,
    pub sequence_jsx_calls: usize,
    pub jsx_tags: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", content = "value")]
pub enum FieldValue {
    Str(String),
    Strs(Vec<String>),
    Num(f64),
    Count(usize),
}

#[derive(Debug, Clone, Serialize)]
pub struct Binding {
    pub name: String,
    pub value: f64,
    pub file: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NumberArray {
    pub name: String,
    pub values: Vec<f64>,
    pub file: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CopyItem {
    pub text: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CssSheet {
    pub look: String,
    pub origin: String,
    pub path: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub equivalent_paths: Vec<String>,
    pub bytes: usize,
    pub errors: Vec<String>,
    pub warning_count: usize,
    pub warnings: Vec<String>,
    pub top_level_rules: usize,
    pub style_rules: usize,
    pub colors: Vec<ColorFact>,
    pub rule_colors: Vec<RuleColor>,
    pub tokens: Vec<TokenFact>,
    pub layout: Vec<LayoutFact>,
    pub motions: Vec<MotionFact>,
    pub transitions: Vec<TransitionFact>,
    pub keyframes: Vec<KeyframeFact>,
    pub substitutions: Vec<String>,
    #[serde(skip)]
    pub rules: Vec<crate::structure::StyleRule>,
    /// `ui-*` classes read off selectors for the static summary.
    #[serde(skip)]
    pub selector_classes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ColorFact {
    pub variable: String,
    pub suffix: String,
    pub theme: String,
    pub rgba: Option<u32>,
    pub via: String,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RuleColor {
    pub selector: String,
    pub property: String,
    pub theme: String,
    pub rgba: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct TokenFact {
    pub variable: String,
    pub theme: String,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LayoutFact {
    pub selector: String,
    pub property: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MotionFact {
    pub name: String,
    pub duration_ms: f64,
    pub delay_ms: f64,
    pub easing: String,
    pub iteration: String,
    pub selector: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TransitionFact {
    pub property: String,
    pub duration_ms: f64,
    pub delay_ms: f64,
    pub easing: String,
    pub selector: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyframeFact {
    pub name: String,
    pub stops: Vec<String>,
    pub steps: Vec<crate::structure::KeyframeStep>,
    pub context: Vec<String>,
}

#[derive(Debug)]
pub struct JsFile {
    pub stat: FileStat,
    pub bindings: Vec<Binding>,
    pub number_arrays: Vec<NumberArray>,
    pub record_lists: Vec<Vec<BTreeMap<String, FieldValue>>>,
    pub status_labels: BTreeMap<String, String>,
    pub param_strings: BTreeMap<String, String>,
    pub param_numbers: BTreeMap<String, f64>,
    pub gates: Vec<f64>,
    pub speed: Option<f64>,
    pub interval_ms: Option<f64>,
    pub offset_unit: Option<String>,
    pub saw_animation_frame: bool,
    pub jsx_text: Vec<String>,
    pub class_names: Vec<String>,
    pub script: crate::program::Script,
    pub layout_duration_ms: Option<f64>,
    pub layout_easing: Option<String>,
    pub css_templates: Vec<CssTemplate>,
    pub css_imports: Vec<String>,
    pub elements: Vec<crate::structure::Element>,
    pub jsx_templates: Vec<String>,
    /// Object-literal copy the JSX-child walk does not already record.
    pub visible_strings: Vec<CopyItem>,
}

/// Human-readable copy. Class names, SVG paths, and code tokens are not copy.
pub(crate) fn keep_copy(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > 160 {
        return false;
    }
    if !trimmed.chars().any(|ch| ch.is_alphabetic()) {
        return false;
    }
    if trimmed.starts_with("ui-") || trimmed.contains("__") || trimmed.starts_with('#') {
        return false;
    }
    if trimmed.starts_with('M') && text.len() > 40 {
        return false;
    }
    if trimmed.len() > 48 && trimmed.chars().filter(|ch| ch.is_ascii_digit()).count() > 8 {
        return false;
    }
    !matches!(
        trimmed,
        "true" | "false" | "button" | "auto" | "currentColor" | "none" | "inherit" | "default"
    )
}

/// A string property that can be shown as copy. This does not place the string.
pub(crate) fn is_visible_literal(key: &str, text: &str) -> bool {
    if !keep_copy(text) || is_technical_key(key) {
        return false;
    }
    let trimmed = text.trim();
    if trimmed.contains(['{', '}', ';', '('])
        || trimmed.contains("=>")
        || trimmed.contains("&&")
        || trimmed.contains("||")
    {
        return false;
    }
    if trimmed.starts_with("--")
        || trimmed.contains("http://")
        || trimmed.contains("https://")
        || looks_like_svg_path(trimmed)
    {
        return false;
    }
    trimmed.contains(' ')
        || trimmed.chars().next().is_some_and(|ch| ch.is_uppercase())
        || is_copy_key(key)
}

pub(crate) fn is_copy_key(key: &str) -> bool {
    matches!(
        key,
        "label"
            | "hint"
            | "title"
            | "name"
            | "text"
            | "description"
            | "summary"
            | "ask"
            | "model"
            | "message"
            | "caption"
            | "heading"
            | "subtitle"
            | "placeholder"
            | "empty"
            | "idle"
            | "status"
            | "detail"
            | "reason"
            | "note"
            | "body"
            | "content"
            | "prompt"
            | "badge"
            | "tooltip"
    )
}

fn is_technical_key(key: &str) -> bool {
    matches!(
        key,
        "className"
            | "id"
            | "key"
            | "htmlFor"
            | "href"
            | "src"
            | "d"
            | "fill"
            | "stroke"
            | "viewBox"
            | "xmlns"
            | "type"
            | "role"
            | "target"
            | "rel"
            | "as"
            | "easing"
            | "cursor"
            | "display"
            | "position"
            | "overflow"
            | "transform"
            | "filter"
            | "points"
            | "cx"
            | "cy"
            | "r"
            | "rx"
            | "ry"
            | "x"
            | "y"
            | "x1"
            | "y1"
            | "x2"
            | "y2"
            | "offset"
            | "stopColor"
            | "strokeLinecap"
            | "strokeLinejoin"
            | "strokeWidth"
            | "fillRule"
            | "clipRule"
            | "width"
            | "height"
            | "alt"
            | "preserveAspectRatio"
            | "aria-hidden"
            | "tabIndex"
            | "dangerouslySetInnerHTML"
    ) || (key.starts_with("aria-") && key != "aria-label")
        || (key.starts_with("on")
            && key.len() > 2
            && key
                .as_bytes()
                .get(2)
                .is_some_and(|byte| byte.is_ascii_uppercase()))
}

fn looks_like_svg_path(text: &str) -> bool {
    let trimmed = text.trim();
    if !(trimmed.starts_with('M') || trimmed.starts_with('m')) {
        return false;
    }
    trimmed.chars().any(|ch| ch.is_ascii_digit())
        && trimmed.chars().all(|ch| {
            ch.is_ascii_whitespace()
                || ch.is_ascii_digit()
                || matches!(
                    ch,
                    'M' | 'm'
                        | 'L'
                        | 'l'
                        | 'C'
                        | 'c'
                        | 'H'
                        | 'h'
                        | 'V'
                        | 'v'
                        | 'Z'
                        | 'z'
                        | 'A'
                        | 'a'
                        | 'Q'
                        | 'q'
                        | 'S'
                        | 's'
                        | 'T'
                        | 't'
                        | '.'
                        | ','
                        | '-'
                )
        })
}

#[derive(Debug)]
pub struct CssTemplate {
    pub start: u32,
    pub css: String,
    pub substitutions: Vec<String>,
}
