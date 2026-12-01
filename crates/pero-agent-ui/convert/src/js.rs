//! Lift facts from compiled React modules using Oxc's traversal and scope model.

use std::collections::{BTreeMap, BTreeSet};

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;

use crate::clock_scan::is_clock_expression;
use crate::facts::{Binding, CopyItem, CssTemplate, FieldValue, FileStat, JsFile, NumberArray};

mod markup;
mod read;
mod values;
use read::*;
pub(crate) use values::Values;

pub fn parse_module(path: &str, look: &str, role: &str, source: &str) -> JsFile {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    let semantic = SemanticBuilder::new()
        .with_check_syntax_error(true)
        .build(&parsed.program);
    let errors: Vec<String> = parsed
        .errors
        .iter()
        .chain(&semantic.errors)
        .take(8)
        .map(|error| {
            error
                .to_string()
                .lines()
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    let mut walk = Walker::new(
        path,
        look,
        role,
        source,
        Values::new(semantic.semantic.scoping()),
        errors,
    );
    walk.statements = parsed.program.body.len();
    if walk.errors.is_empty() {
        for stmt in &parsed.program.body {
            if let Statement::ImportDeclaration(import) = stmt {
                walk.note_import(import);
            }
        }
        walk.script.default_export = parsed.program.body.iter().any(has_default_export);
        walk.visit_program(&parsed.program);
    }
    walk.finish()
}

fn has_default_export(stmt: &Statement<'_>) -> bool {
    match stmt {
        Statement::ExportDefaultDeclaration(_) => true,
        Statement::ExportNamedDeclaration(export) => export
            .specifiers
            .iter()
            .any(|specifier| specifier.exported.name() == "default"),
        _ => false,
    }
}

struct Walker<'s> {
    source: &'s str,
    values: Values<'s>,
    path: String,
    look: String,
    role: String,
    bytes: usize,
    errors: Vec<String>,
    statements: usize,
    imports: usize,
    bindings: Vec<Binding>,
    number_arrays: Vec<NumberArray>,
    record_lists: Vec<Vec<BTreeMap<String, FieldValue>>>,
    status_labels: BTreeMap<String, String>,
    param_strings: BTreeMap<String, String>,
    param_numbers: BTreeMap<String, f64>,
    gates: Vec<f64>,
    speed: Option<f64>,
    interval_ms: Option<f64>,
    offset_unit: Option<String>,
    saw_animation_frame: bool,
    jsx_calls: usize,
    sequence_jsx: usize,
    tags: BTreeMap<String, usize>,
    class_names: BTreeSet<String>,
    script: crate::program::Script,
    jsx_text: Vec<String>,
    layout_duration_ms: Option<f64>,
    layout_easing: Option<String>,
    css_templates: Vec<CssTemplate>,
    css_imports: Vec<String>,
    elements: Vec<crate::structure::Element>,
    jsx_templates: Vec<String>,
    visible_strings: Vec<CopyItem>,
}

impl<'s> Walker<'s> {
    fn new(
        path: &str,
        look: &str,
        role: &str,
        source: &'s str,
        values: Values<'s>,
        errors: Vec<String>,
    ) -> Self {
        Self {
            path: path.to_string(),
            look: look.to_string(),
            role: role.to_string(),
            bytes: source.len(),
            source,
            values,
            errors,
            statements: 0,
            imports: 0,
            bindings: Vec::new(),
            number_arrays: Vec::new(),
            record_lists: Vec::new(),
            status_labels: BTreeMap::new(),
            param_strings: BTreeMap::new(),
            param_numbers: BTreeMap::new(),
            gates: Vec::new(),
            speed: None,
            interval_ms: None,
            offset_unit: None,
            saw_animation_frame: false,
            jsx_calls: 0,
            sequence_jsx: 0,
            tags: BTreeMap::new(),
            class_names: BTreeSet::new(),
            script: crate::program::Script {
                path: path.to_owned(),
                look: look.to_owned(),
                role: role.to_owned(),
                source: source.to_owned(),
                imports: Vec::new(),
                default_export: false,
            },
            jsx_text: Vec::new(),
            layout_duration_ms: None,
            layout_easing: None,
            css_templates: Vec::new(),
            css_imports: Vec::new(),
            elements: Vec::new(),
            jsx_templates: Vec::new(),
            visible_strings: Vec::new(),
        }
    }

    fn finish(self) -> JsFile {
        let mut gates = self.gates;
        gates.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        gates.dedup_by(|a, b| (*a - *b).abs() < f64::EPSILON);
        JsFile {
            stat: FileStat {
                path: self.path.clone(),
                look: self.look,
                role: self.role,
                bytes: self.bytes,
                statements: self.statements,
                imports: self.imports,
                parse_errors: self.errors,
                jsx_calls: self.jsx_calls,
                sequence_jsx_calls: self.sequence_jsx,
                jsx_tags: self.tags,
            },
            bindings: self.bindings,
            number_arrays: self.number_arrays,
            record_lists: self.record_lists,
            status_labels: self.status_labels,
            param_strings: self.param_strings,
            param_numbers: self.param_numbers,
            gates,
            speed: self.speed,
            interval_ms: self.interval_ms,
            offset_unit: self.offset_unit,
            saw_animation_frame: self.saw_animation_frame,
            jsx_text: self.jsx_text,
            class_names: self.class_names.into_iter().collect(),
            script: self.script,
            layout_duration_ms: self.layout_duration_ms,
            layout_easing: self.layout_easing,
            css_templates: self.css_templates,
            css_imports: self.css_imports,
            elements: self.elements,
            jsx_templates: self.jsx_templates,
            visible_strings: self.visible_strings,
        }
    }

    fn note_import(&mut self, import: &ImportDeclaration<'_>) {
        self.imports += 1;
        let source = import.source.value.as_str();
        self.script
            .imports
            .push(crate::program::Import::read(import));
        if source.ends_with(".css") {
            self.css_imports.push(source.to_owned());
        }
        if source.contains("jsx-runtime") || source.contains("jsx-dev-runtime") {
            for specifier in import.specifiers.iter().flatten() {
                if let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier {
                    if matches!(
                        specifier.imported.name().as_str(),
                        "jsx" | "jsxs" | "jsxDEV"
                    ) {
                        self.values
                            .jsx_imports
                            .extend(specifier.local.symbol_id.get());
                    }
                }
            }
        }
    }

    fn note_defaults(&mut self, pattern: &BindingPattern<'_>, key: Option<&str>) {
        match &pattern.kind {
            BindingPatternKind::AssignmentPattern(assign) => {
                let name = key
                    .map(str::to_owned)
                    .or_else(|| binding_ident(&assign.left));
                if let Some(name) = name {
                    if let Some(text) = self.values.string(&assign.right) {
                        self.param_strings.entry(name.clone()).or_insert(text);
                    }
                    if let Some(value) = self.values.number(&assign.right) {
                        self.param_numbers.entry(name).or_insert(value);
                    }
                }
                self.note_defaults(&assign.left, key);
            }
            BindingPatternKind::ObjectPattern(object) => {
                for prop in &object.properties {
                    let key = prop_key(&prop.key);
                    self.note_defaults(&prop.value, key.as_deref());
                }
            }
            BindingPatternKind::ArrayPattern(array) => {
                for element in array.elements.iter().flatten() {
                    self.note_defaults(element, None);
                }
            }
            BindingPatternKind::BindingIdentifier(_) => {}
        }
    }

    fn note_element(&mut self, call: &CallExpression<'_>) {
        self.jsx_calls += 1;
        if is_sequence_callee(&call.callee) {
            self.sequence_jsx += 1;
        }
        let tag = call
            .arguments
            .first()
            .map(tag_of)
            .unwrap_or_else(|| "{missing}".to_owned());
        *self.tags.entry(tag.clone()).or_insert(0) += 1;
        if let Some(element) = markup::element(
            call,
            self.source,
            &self.values,
            &mut self.jsx_text,
            &mut self.jsx_templates,
        ) {
            self.class_names.extend(
                element
                    .classes
                    .iter()
                    .filter(|name| name.starts_with("ui-"))
                    .cloned(),
            );
            self.elements.push(element);
        }
    }

    fn note_layout(&mut self, call: &CallExpression<'_>) {
        if self.layout_duration_ms.is_some()
            || !call.callee.without_parentheses().is_member_expression()
        {
            return;
        }
        let Some(Expression::ArrayExpression(frames)) =
            call.arguments.first().and_then(Argument::as_expression)
        else {
            return;
        };
        let changes_geometry = frames.elements.iter().any(|frame| {
            let Some(Expression::ObjectExpression(frame)) = frame.as_expression() else {
                return false;
            };
            frame.properties.iter().any(|prop| {
                matches!(prop, ObjectPropertyKind::ObjectProperty(prop)
                    if matches!(prop_key(&prop.key).as_deref(), Some("height" | "width" | "left" | "top" | "right" | "bottom" | "transform")))
            })
        });
        if changes_geometry {
            if let Some(options) = call
                .arguments
                .get(1)
                .and_then(Argument::as_expression)
                .and_then(|expr| self.values.animation(expr))
            {
                self.layout_duration_ms = Some(options.duration_ms);
                self.layout_easing = options.easing;
            }
        }
    }

    fn note_literal(&mut self, key: &str, expr: &Expression<'_>) {
        if let Some(text) = plain_string(expr) {
            self.push_visible(key, text);
            return;
        }
        if !crate::facts::is_copy_key(key) {
            return;
        }
        let Expression::ArrayExpression(array) = expr else {
            return;
        };
        for element in &array.elements {
            if let Some(text) = element.as_expression().and_then(plain_string) {
                self.push_visible(key, text);
            }
        }
    }

    fn push_visible(&mut self, key: &str, text: String) {
        if !crate::facts::is_visible_literal(key, &text)
            || self.visible_strings.iter().any(|item| item.text == text)
        {
            return;
        }
        self.visible_strings.push(CopyItem {
            text,
            role: format!("literal.{key}"),
        });
    }
}

impl<'a> Visit<'a> for Walker<'_> {
    fn visit_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        if let (BindingPatternKind::BindingIdentifier(binding), Some(init)) =
            (&decl.id.kind, &decl.init)
        {
            if let Some(symbol) = binding.symbol_id.get() {
                let root =
                    self.values.scope.symbol_scope_id(symbol) == self.values.scope.root_scope_id();
                let name = binding.name.to_string();
                if !self.values.scope.symbol_is_mutated(symbol) {
                    if let Some(number) = self.values.number(init) {
                        self.values.numbers.insert(symbol, number);
                        if root {
                            self.bindings.push(Binding {
                                name: name.clone(),
                                value: number,
                                file: self.path.clone(),
                            });
                        }
                    }
                    if let Some(text) = self.values.string(init) {
                        self.values.strings.insert(symbol, text);
                    }
                    if let Some(options) = self.values.animation(init) {
                        self.values.animations.insert(symbol, options);
                    }
                    let children = markup::child_spans(init, &self.values);
                    if !children.is_empty() {
                        self.values.elements.insert(symbol, children);
                    }
                    if matches!(init.without_parentheses(), Expression::ArrowFunctionExpression(arrow)
                        if is_minute_offset_arrow(arrow, &self.values))
                    {
                        self.values.offsets.insert(symbol);
                        self.offset_unit = Some("minute".to_owned());
                    }
                }
                if root {
                    if let Some(values) = numeric_array(init, &self.values) {
                        self.number_arrays.push(NumberArray {
                            name,
                            values,
                            file: self.path.clone(),
                        });
                    }
                }
                if is_clock_expression(init, &self.values) {
                    self.values.clocks.insert(symbol);
                }
            }
        }
        walk::walk_variable_declarator(self, decl);
    }

    fn visit_formal_parameter(&mut self, param: &FormalParameter<'a>) {
        self.note_defaults(&param.pattern, None);
        walk::walk_formal_parameter(self, param);
    }

    fn visit_binary_expression(&mut self, binary: &BinaryExpression<'a>) {
        let left_clock = is_clock_expression(&binary.left, &self.values);
        let right_clock = is_clock_expression(&binary.right, &self.values);
        if left_clock != right_clock {
            let operand = if left_clock {
                &binary.right
            } else {
                &binary.left
            };
            if let Some(value) = self.values.number(operand) {
                match binary.operator {
                    BinaryOperator::Multiplication if self.speed.is_none() => {
                        self.speed = Some(value);
                    }
                    BinaryOperator::GreaterEqualThan
                    | BinaryOperator::LessEqualThan
                    | BinaryOperator::GreaterThan
                    | BinaryOperator::LessThan => self.gates.push(value),
                    _ => {}
                }
            }
        }
        walk::walk_binary_expression(self, binary);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        match callee_name(&call.callee).as_deref() {
            Some("requestAnimationFrame") => self.saw_animation_frame = true,
            Some("setInterval") if self.interval_ms.is_none() => {
                self.interval_ms = call
                    .arguments
                    .get(1)
                    .and_then(Argument::as_expression)
                    .and_then(|expr| self.values.number(expr));
            }
            Some("animate") => self.note_layout(call),
            _ => {}
        }
        if markup::runtime_call(call, &self.values) {
            self.note_element(call);
        }
        walk::walk_call_expression(self, call);
    }

    fn visit_array_expression(&mut self, array: &ArrayExpression<'a>) {
        if let Some(records) = record_list(array, &self.values) {
            self.record_lists.push(records);
        }
        walk::walk_array_expression(self, array);
    }

    fn visit_object_expression(&mut self, object: &ObjectExpression<'a>) {
        if self.status_labels.is_empty() {
            if let Some(labels) = status_map(object) {
                self.status_labels = labels;
            }
        }
        walk::walk_object_expression(self, object);
    }

    fn visit_object_property(&mut self, prop: &ObjectProperty<'a>) {
        if let Some(key) = prop_key(&prop.key) {
            self.note_literal(&key, &prop.value);
        }
        walk::walk_object_property(self, prop);
    }

    fn visit_template_literal(&mut self, template: &TemplateLiteral<'a>) {
        let pattern = template_pattern(template);
        if is_css_template(&pattern)
            && template
                .quasis
                .iter()
                .any(|quasi| quasi_text(quasi).contains('{'))
        {
            let (css, substitutions) = substitute_template(template, &self.values, self.source);
            self.css_templates.push(CssTemplate {
                start: template.span.start,
                css,
                substitutions,
            });
        }
        walk::walk_template_literal(self, template);
    }
}

#[cfg(test)]
mod tests {
    use super::parse_module;

    const SAMPLE: &str = r#"
        import {t as e} from "./react.js";
        var a = 6e4, o = 30, u = 48, d = 420;
        var c = [1, 5, 10, 15, 30, 60];
        var labels = {done: `Done`, running: `Running`, waiting: `Needs you`, failed: `Failed`};
        var agents = [{id: `research`, name: `Researcher`, model: `Opus 5.5`}];
        var tasks = e => {
            let t = t => e + t * a;
            return [{id: `r1`, agentId: `research`, title: `Competitor pricing`, status: `done`, start: t(-27), end: t(-16), summary: [`Checked 6 competitors`], ask: `Rotate the keys?`}];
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
        var h = `.ui-alc{--ui-alc-card:#fff;--ui-alc-row: ${u}px}@keyframes ui-alc-pulse{50%{opacity:.55}}`;
        var motion = {duration: d, easing: `cubic-bezier(0.32, 0.72, 0.24, 1)`};
        node.animate([{height: 10}, {height: 20}], motion);
    "#;

    #[test]
    fn walks_minified_preview_shape() {
        let file = parse_module("demo.js", "clean", "demo", SAMPLE);
        assert!(
            file.stat.parse_errors.is_empty(),
            "{:?}",
            file.stat.parse_errors
        );
        assert!(file.stat.jsx_calls >= 2);
        assert!(file.stat.sequence_jsx_calls >= 1);
        assert_eq!(
            file.bindings
                .iter()
                .find(|b| b.name == "a")
                .map(|b| b.value),
            Some(60_000.0)
        );
        assert_eq!(file.speed, Some(30.0));
        assert_eq!(file.offset_unit.as_deref(), Some("minute"));
        assert_eq!(file.gates, vec![4.0, 17.0]);
        assert_eq!(file.interval_ms, Some(250.0));
        assert_eq!(
            file.param_strings.get("title").map(String::as_str),
            Some("Agents")
        );
        assert_eq!(file.param_numbers.get("span").copied(), Some(1_800_000.0));
        assert_eq!(
            file.status_labels.get("waiting").map(String::as_str),
            Some("Needs you")
        );
        assert_eq!(file.layout_duration_ms, Some(420.0));
        let agents = file
            .record_lists
            .iter()
            .find(|list| list.iter().any(|row| row.contains_key("name")))
            .unwrap();
        match agents[0].get("name") {
            Some(crate::facts::FieldValue::Str(name)) => assert_eq!(name, "Researcher"),
            other => panic!("name: {other:?}"),
        }
        let tasks = file
            .record_lists
            .iter()
            .find(|list| list.iter().any(|row| row.contains_key("title")))
            .unwrap();
        match tasks[0].get("start") {
            Some(crate::facts::FieldValue::Num(start)) => assert_eq!(*start, -27.0),
            other => panic!("start: {other:?}"),
        }
        assert!(file.jsx_text.iter().any(|text| text == "Reject"));
        assert!(
            file.class_names
                .iter()
                .any(|class| class == "ui-alc__title")
        );
        let css = &file.css_templates[0];
        assert!(css.css.contains("--ui-alc-row: 48px"), "{}", css.css);
        assert_eq!(css.substitutions, vec!["u=48".to_string()]);
        assert!(
            file.number_arrays
                .iter()
                .any(|array| array.values == vec![1.0, 5.0, 10.0, 15.0, 30.0, 60.0])
        );
    }
}
