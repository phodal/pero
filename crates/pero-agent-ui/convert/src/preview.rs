//! The persisted preview program, inspection facts, and authored styles.

use serde::Serialize;

use crate::facts::{ColorFact, CopyItem, CssSheet, FieldValue, JsFile, MotionFact, ParserNames};

const CUTOFF: &str = "Static inspection facts describe source constructs. The native preview evaluates the captured module program and maps supported browser semantics to GPUI.";

#[derive(Debug, Clone, Serialize)]
pub struct PreviewIr {
    pub slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub parser: ParserNames,
    pub modules: Vec<ModuleIr>,
    pub strings: Vec<CopyItem>,
    pub class_names: Vec<String>,
    pub colors: Vec<ColorIr>,
    pub keyframes: Vec<KeyframeIr>,
    pub clock: ClockIr,
    pub cutoff: String,
    pub structure: crate::structure::Structure,
    pub program: crate::program::Program,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModuleIr {
    pub path: String,
    pub look: String,
    pub role: String,
    pub bytes: usize,
    pub statements: usize,
    pub jsx_calls: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parse_errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ColorIr {
    pub look: String,
    pub variable: String,
    pub theme: String,
    /// Packed `0xRRGGBBAA` when a literal or a `var()` fallback resolved.
    pub rgba: Option<String>,
    pub via: String,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyframeIr {
    pub look: String,
    pub name: String,
    pub stops: Vec<String>,
    pub duration_ms: Option<f64>,
    pub delay_ms: Option<f64>,
    pub easing: Option<String>,
    pub iteration: Option<String>,
}

/// Numbers the walk could evaluate. Empty fields mean the pattern was absent,
/// not that a default was invented.
#[derive(Debug, Clone, Serialize, Default)]
pub struct ClockIr {
    pub minute_ms: Option<f64>,
    pub speed: Option<f64>,
    pub span_ms: Option<f64>,
    pub gates: Vec<f64>,
    pub interval_ms: Option<f64>,
    pub offset_unit: Option<String>,
    pub saw_animation_frame: bool,
    pub layout_duration_ms: Option<f64>,
    pub layout_easing: Option<String>,
    /// Top-level numeric bindings that are not already one of the fields above.
    pub other_constants: Vec<f64>,
    /// Top-level numeric arrays. Often minute ticks. Not coordinates.
    pub series: Vec<Vec<f64>>,
}

pub fn missing(slug: &str, error: &str) -> PreviewIr {
    PreviewIr {
        slug: slug.to_string(),
        error: Some(error.to_string()),
        parser: parsers(),
        modules: Vec::new(),
        strings: Vec::new(),
        class_names: Vec::new(),
        colors: Vec::new(),
        keyframes: Vec::new(),
        clock: ClockIr::default(),
        cutoff: String::new(),
        structure: Default::default(),
        program: Default::default(),
    }
}

pub fn miss_reason(files: &[JsFile], stubs: usize) -> Option<&'static str> {
    if files.iter().any(file_usable) {
        return None;
    }
    if !files.is_empty() {
        return Some("javascript parse failed");
    }
    if stubs > 0 {
        return Some("stub only");
    }
    Some("no demo or component module")
}

fn file_usable(file: &JsFile) -> bool {
    file.stat.parse_errors.is_empty()
}

pub fn assemble(slug: &str, files: &[JsFile], sheets: &[CssSheet]) -> PreviewIr {
    PreviewIr {
        slug: slug.to_string(),
        error: None,
        parser: parsers(),
        modules: modules(files),
        strings: strings_from(files),
        class_names: class_names(files, sheets),
        colors: colors(sheets),
        keyframes: keyframes(sheets),
        clock: clock_from(files),
        cutoff: CUTOFF.to_string(),
        structure: crate::structure::Structure::assemble(files, sheets),
        program: crate::program::Program::assemble(files),
    }
}

pub fn to_json(ir: &PreviewIr) -> String {
    let mut text = if let Some(error) = &ir.error {
        serde_json::to_string_pretty(&serde_json::json!({ "slug": ir.slug, "error": error }))
    } else {
        serde_json::to_string(ir)
    }
    .expect("serialize preview IR");
    text.push('\n');
    text
}

fn parsers() -> ParserNames {
    ParserNames {
        javascript: "oxc_parser 0.80".to_string(),
        css: "lightningcss 1.0.0-alpha".to_string(),
    }
}

fn modules(files: &[JsFile]) -> Vec<ModuleIr> {
    files
        .iter()
        .map(|file| ModuleIr {
            path: file.stat.path.clone(),
            look: file.stat.look.clone(),
            role: file.stat.role.clone(),
            bytes: file.stat.bytes,
            statements: file.stat.statements,
            jsx_calls: file.stat.jsx_calls,
            parse_errors: file.stat.parse_errors.clone(),
        })
        .collect()
}

fn strings_from(files: &[JsFile]) -> Vec<CopyItem> {
    let mut out = Vec::new();
    for file in files {
        for (status, label) in &file.status_labels {
            push_string(&mut out, label, &format!("status.{status}"));
        }
        for (key, text) in &file.param_strings {
            if crate::facts::is_visible_literal(key, text) {
                push_string(&mut out, text, &format!("param.{key}"));
            }
        }
    }
    if let Some(rows) = first_records(files, "name") {
        for row in rows {
            let name_role = if row.contains_key("model") {
                "agent.name"
            } else {
                "record.name"
            };
            push_field(&mut out, row, "name", name_role);
            if row.contains_key("model") {
                push_field(&mut out, row, "model", "agent.model");
            }
        }
    }
    if let Some(rows) = first_records(files, "title") {
        for task in rows {
            let title_role = if task.contains_key("status") || task.contains_key("agentId") {
                "task.title"
            } else {
                "record.title"
            };
            push_field(&mut out, task, "title", title_role);
            push_field(&mut out, task, "ask", "task.ask");
            if let Some(FieldValue::Strs(items)) = task.get("summary") {
                for item in items {
                    push_string(&mut out, item, "task.summary");
                }
            }
        }
    }
    for file in files {
        for text in &file.jsx_text {
            push_string(&mut out, text, "jsx");
        }
        for pattern in &file.jsx_templates {
            push_string(&mut out, pattern, "jsx.template");
        }
        for item in &file.visible_strings {
            push_string(&mut out, &item.text, &item.role);
        }
    }
    out
}

fn push_field(
    out: &mut Vec<CopyItem>,
    fields: &std::collections::BTreeMap<String, FieldValue>,
    key: &str,
    role: &str,
) {
    if let Some(FieldValue::Str(text)) = fields.get(key) {
        push_string(out, text, role);
    }
}

fn push_string(out: &mut Vec<CopyItem>, text: &str, role: &str) {
    if text.trim().is_empty() || out.iter().any(|item| item.text == text) {
        return;
    }
    out.push(CopyItem {
        text: text.to_string(),
        role: role.to_string(),
    });
}

fn first_records<'a>(
    files: &'a [JsFile],
    marker: &str,
) -> Option<&'a Vec<std::collections::BTreeMap<String, FieldValue>>> {
    files.iter().find_map(|file| {
        file.record_lists
            .iter()
            .find(|list| !list.is_empty() && list.iter().all(|row| row.contains_key(marker)))
    })
}

fn class_names(files: &[JsFile], sheets: &[CssSheet]) -> Vec<String> {
    let mut names = Vec::new();
    for file in files {
        for name in &file.class_names {
            push_unique(&mut names, name);
        }
    }
    for sheet in sheets {
        for name in &sheet.selector_classes {
            push_unique(&mut names, name);
        }
    }
    names.sort();
    names
}

fn push_unique(names: &mut Vec<String>, name: &str) {
    if !names.iter().any(|have| have == name) {
        names.push(name.to_string());
    }
}

fn colors(sheets: &[CssSheet]) -> Vec<ColorIr> {
    let mut out: Vec<ColorIr> = Vec::new();
    for sheet in sheets {
        for color in &sheet.colors {
            if !keep_color(color) {
                continue;
            }
            let next = ColorIr {
                look: sheet.look.clone(),
                variable: color.variable.clone(),
                theme: color.theme.clone(),
                rgba: color.rgba.map(hex_rgba),
                via: color.via.clone(),
                raw: color.raw.clone(),
            };
            if let Some(existing) = out.iter_mut().find(|item| {
                item.look == next.look && item.theme == next.theme && item.variable == next.variable
            }) {
                if existing.rgba.is_none() && next.rgba.is_some() {
                    *existing = next;
                }
            } else {
                out.push(next);
            }
        }
    }
    out.sort_by(|a, b| (&a.look, &a.theme, &a.variable).cmp(&(&b.look, &b.theme, &b.variable)));
    out
}

fn keep_color(color: &ColorFact) -> bool {
    !color.variable.ends_with("-shadow")
        && !color.variable.ends_with("-ease")
        && !color.variable.ends_with("-font")
        && !color.variable.ends_with("-radius")
}

fn hex_rgba(rgba: u32) -> String {
    format!("0x{rgba:08x}")
}

fn keyframes(sheets: &[CssSheet]) -> Vec<KeyframeIr> {
    let mut stops: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut motions: Vec<(String, MotionFact)> = Vec::new();
    for sheet in sheets {
        for frame in &sheet.keyframes {
            if stops
                .iter()
                .any(|(look, name, _)| look == &sheet.look && name == &frame.name)
            {
                continue;
            }
            stops.push((sheet.look.clone(), frame.name.clone(), frame.stops.clone()));
        }
        for motion in &sheet.motions {
            if motions.iter().any(|(look, have)| {
                look == &sheet.look
                    && have.name == motion.name
                    && same_number(have.duration_ms, motion.duration_ms)
                    && same_number(have.delay_ms, motion.delay_ms)
                    && have.easing == motion.easing
                    && have.iteration == motion.iteration
            }) {
                continue;
            }
            motions.push((sheet.look.clone(), motion.clone()));
        }
    }
    let mut out = Vec::new();
    for (look, motion) in &motions {
        let frame_stops = stops
            .iter()
            .find(|(frame_look, name, _)| frame_look == look && name == &motion.name)
            .map(|(_, _, found)| found.clone())
            .unwrap_or_default();
        out.push(KeyframeIr {
            look: look.clone(),
            name: motion.name.clone(),
            stops: frame_stops,
            duration_ms: Some(motion.duration_ms),
            delay_ms: Some(motion.delay_ms),
            easing: Some(motion.easing.clone()),
            iteration: Some(motion.iteration.clone()),
        });
    }
    for (look, name, frame_stops) in &stops {
        if out
            .iter()
            .any(|frame| frame.look == *look && frame.name == *name)
        {
            continue;
        }
        out.push(KeyframeIr {
            look: look.clone(),
            name: name.clone(),
            stops: frame_stops.clone(),
            duration_ms: None,
            delay_ms: None,
            easing: None,
            iteration: None,
        });
    }
    out.sort_by(|a, b| {
        a.look
            .cmp(&b.look)
            .then(a.name.cmp(&b.name))
            .then(cmp_duration(a.duration_ms, b.duration_ms))
    });
    out
}

fn clock_from(files: &[JsFile]) -> ClockIr {
    let mut clock = ClockIr::default();
    for file in files {
        if clock.minute_ms.is_none() && file.offset_unit.as_deref() == Some("minute") {
            clock.minute_ms = Some(60_000.0);
        }
        if clock.speed.is_none() {
            clock.speed = file.speed;
        }
        if clock.span_ms.is_none() {
            clock.span_ms = file.param_numbers.get("span").copied();
        }
        if clock.gates.is_empty() {
            clock.gates.clone_from(&file.gates);
        }
        if clock.interval_ms.is_none() {
            clock.interval_ms = file.interval_ms;
        }
        if clock.offset_unit.is_none() {
            clock.offset_unit.clone_from(&file.offset_unit);
        }
        clock.saw_animation_frame |= file.saw_animation_frame;
        if clock.layout_duration_ms.is_none() {
            clock.layout_duration_ms = file.layout_duration_ms;
            clock.layout_easing.clone_from(&file.layout_easing);
        }
        for binding in &file.bindings {
            push_number(&mut clock.other_constants, binding.value);
        }
        for array in &file.number_arrays {
            if !clock
                .series
                .iter()
                .any(|have| same_series(have, &array.values))
            {
                clock.series.push(array.values.clone());
            }
        }
    }
    let classified = [
        clock.minute_ms,
        clock.speed,
        clock.span_ms,
        clock.interval_ms,
        clock.layout_duration_ms,
    ];
    clock.other_constants.retain(|value| {
        !classified
            .iter()
            .flatten()
            .any(|known| same_number(*known, *value))
            && !clock.gates.iter().any(|gate| same_number(*gate, *value))
    });
    clock
        .other_constants
        .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    clock
}

fn push_number(values: &mut Vec<f64>, value: f64) {
    if value.is_finite() && !values.iter().any(|have| same_number(*have, value)) {
        values.push(value);
    }
}

fn same_number(left: f64, right: f64) -> bool {
    (left - right).abs() < f64::EPSILON
}

fn same_series(left: &[f64], right: &[f64]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(left, right)| same_number(*left, *right))
}

fn cmp_duration(left: Option<f64>, right: Option<f64>) -> std::cmp::Ordering {
    match (left, right) {
        (Some(left), Some(right)) => left
            .partial_cmp(&right)
            .unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::{assemble, miss_reason, missing, to_json};
    use crate::css::parse_stylesheet;
    use crate::js::parse_module;

    const FIXTURE: &str = r#"
        import {t as e} from "./react.js";
        var a = 6e4, o = 30, u = 48, d = 420;
        var c = [1, 5, 10];
        var labels = {done: `Done`, running: `Running`, waiting: `Needs you`, failed: `Failed`};
        var agents = [{id: `research`, name: `Researcher`, model: `Opus 5.5`}];
        var levels = [{id: `ask`, label: `Always ask`, hint: `Nothing happens without your OK`, d: `M20 12 L4 12`, strokeLinecap: `round`}];
        var tasks = e => {
            let t = t => e + t * a;
            return [{id: `r1`, agentId: `research`, title: `Competitor pricing`, status: `done`, start: t(-27), summary: [`Checked 6 competitors`]}];
        };
        function v() {
            let e = 0;
            let r = () => {
                let i = e + (Date.now() - 0) * o;
                let s = (i - e) / a;
                if (s >= 4 && s >= 17) {}
                requestAnimationFrame(r);
            };
            window.setInterval(() => {}, 250);
            r();
        }
        function View({title: b = `Agents`, span: m = 30 * a}) {
            return (0, i.jsxs)(`div`, {className: `ui-alc lanes-demo`, children: [
                (0, i.jsx)(`span`, {className: `ui-alc__title`, children: b}),
                (0, i.jsx)(`button`, {children: `Reject`})
            ]});
        }
        var motion = {duration: d, easing: `cubic-bezier(0.32, 0.72, 0.24, 1)`};
        node.animate([{height: 10}, {height: 20}], motion);
    "#;

    const CSS: &str = r#"
        .ui-alc {
            --ui-alc-ink: rgba(0, 0, 0, 0.88);
            --ui-alc-run-edge: color-mix(in srgb, var(--aui-blue, #0190fe) 55%, transparent);
            --ui-alc-shadow: 0 1px 2px rgba(0, 0, 0, 0.2);
        }
        .ui-alc__flag { animation: ui-alc-pulse 1600ms ease-in-out infinite; }
        @keyframes ui-alc-pulse { 50% { opacity: 0.55 } }
    "#;

    #[test]
    fn assembles_facts_without_a_layout() {
        let file = parse_module("demo.js", "clean", "demo", FIXTURE);
        assert!(
            file.stat.parse_errors.is_empty(),
            "{:?}",
            file.stat.parse_errors
        );
        let sheet = parse_stylesheet("clean", "styles.css", "styles.css", CSS);
        let ir = assemble("approval-card", &[file], &[sheet]);
        assert!(ir.error.is_none());
        assert_eq!(role(&ir, "Needs you"), Some("status.waiting"));
        assert_eq!(role(&ir, "Agents"), Some("param.title"));
        assert_eq!(role(&ir, "Researcher"), Some("agent.name"));
        assert_eq!(role(&ir, "Opus 5.5"), Some("agent.model"));
        assert_eq!(role(&ir, "Competitor pricing"), Some("task.title"));
        assert_eq!(role(&ir, "Checked 6 competitors"), Some("task.summary"));
        assert_eq!(role(&ir, "Reject"), Some("jsx"));
        assert_eq!(role(&ir, "Always ask"), Some("literal.label"));
        assert_eq!(
            role(&ir, "Nothing happens without your OK"),
            Some("literal.hint")
        );
        assert!(ir.strings.iter().all(|item| item.text != "round"));
        assert!(ir.strings.iter().all(|item| !item.text.contains("M20")));
        assert_eq!(
            ir.class_names,
            vec![
                "ui-alc".to_string(),
                "ui-alc__flag".to_string(),
                "ui-alc__title".to_string()
            ]
        );
        let ink = ir
            .colors
            .iter()
            .find(|color| color.variable == "--ui-alc-ink")
            .unwrap();
        assert_eq!(ink.rgba.as_deref(), Some("0x000000e0"));
        assert_eq!(ink.via, "literal");
        let edge = ir
            .colors
            .iter()
            .find(|color| color.variable == "--ui-alc-run-edge")
            .unwrap();
        assert!(edge.rgba.is_none());
        assert!(edge.raw.contains("color-mix"));
        assert!(
            ir.colors
                .iter()
                .all(|color| !color.variable.ends_with("-shadow"))
        );
        let pulse = ir
            .keyframes
            .iter()
            .find(|frame| frame.name == "ui-alc-pulse")
            .unwrap();
        assert_eq!(pulse.duration_ms, Some(1600.0));
        assert_eq!(pulse.iteration.as_deref(), Some("infinite"));
        assert!(pulse.stops.iter().any(|stop| stop.contains("50")));
        assert_eq!(ir.clock.minute_ms, Some(60_000.0));
        assert_eq!(ir.clock.speed, Some(30.0));
        assert_eq!(ir.clock.span_ms, Some(1_800_000.0));
        assert_eq!(ir.clock.gates, vec![4.0, 17.0]);
        assert_eq!(ir.clock.interval_ms, Some(250.0));
        assert_eq!(ir.clock.offset_unit.as_deref(), Some("minute"));
        assert!(ir.clock.saw_animation_frame);
        assert_eq!(ir.clock.layout_duration_ms, Some(420.0));
        assert_eq!(ir.clock.other_constants, vec![48.0]);
        assert_eq!(ir.clock.series, vec![vec![1.0, 5.0, 10.0]]);
        let json = to_json(&ir);
        assert!(!json.contains("IntoElement"));
        assert!(json.contains("0x000000e0"));
    }

    #[test]
    fn missing_module_is_only_an_error() {
        assert_eq!(miss_reason(&[], 2), Some("stub only"));
        assert_eq!(miss_reason(&[], 0), Some("no demo or component module"));
        let broken = parse_module("demo.js", "clean", "demo", "function (");
        assert!(!broken.stat.parse_errors.is_empty());
        assert_eq!(miss_reason(&[broken], 1), Some("javascript parse failed"));
        let json = to_json(&missing("gone", "stub only"));
        assert!(json.contains("\"error\": \"stub only\""));
        assert!(!json.contains("strings"));
        assert!(!json.contains("rgba"));
        assert!(!json.contains("cutoff"));
        assert!(!json.contains("IntoElement"));
    }

    #[test]
    fn static_css_template_is_a_stylesheet() {
        let file = parse_module(
            "component.js",
            "clean",
            "component",
            "var y = `.ui-tclc { --ui-tclc-card: #ffffff; }`;",
        );
        assert!(
            file.css_templates
                .iter()
                .any(|sheet| sheet.css.contains("--ui-tclc-card"))
        );
        assert!(file.jsx_text.is_empty());
    }

    fn role<'a>(ir: &'a super::PreviewIr, text: &str) -> Option<&'a str> {
        ir.strings
            .iter()
            .find(|item| item.text == text)
            .map(|item| item.role.as_str())
    }
}
