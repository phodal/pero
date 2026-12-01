use std::collections::BTreeSet;

use oxc_ast::ast::*;
use oxc_ast_visit::{Visit, walk};
use oxc_span::{GetSpan, Span};

use crate::structure::{Element, ExpressionPart, Prop, PropKind};

use super::read::{callee_name, prop_key, quasi_text, template_pattern};
use super::values::Values;

pub(super) fn runtime_call(call: &CallExpression<'_>, values: &Values<'_>) -> bool {
    let mut callee = call.callee.without_parentheses();
    while let Expression::SequenceExpression(seq) = callee {
        let Some(last) = seq.expressions.last() else {
            return false;
        };
        callee = last.without_parentheses();
    }
    match callee {
        Expression::Identifier(id) => values
            .symbol(id)
            .is_some_and(|id| values.jsx_imports.contains(&id)),
        _ => matches!(
            callee_name(callee).as_deref(),
            Some("jsx" | "jsxs" | "jsxDEV")
        ),
    }
}

pub(super) fn element(
    call: &CallExpression<'_>,
    source: &str,
    values: &Values<'_>,
    copy: &mut Vec<String>,
    patterns: &mut Vec<String>,
) -> Option<Element> {
    let tag = call.arguments.first()?.as_expression()?;
    let static_tag = values.string(tag);
    let mut found = Element {
        id: call.span.start,
        end: call.span.end,
        dynamic_tag: static_tag.is_none(),
        tag: static_tag.unwrap_or_else(|| tag.span().source_text(source).to_owned()),
        props_expression: None,
        props: Vec::new(),
        children: Vec::new(),
        classes: Vec::new(),
        style_candidates: Vec::new(),
    };
    let mut classes = BTreeSet::new();
    if let Some(arg) = call.arguments.get(1) {
        if let Some(Expression::ObjectExpression(object)) =
            arg.as_expression().map(Expression::without_parentheses)
        {
            for prop in &object.properties {
                match prop {
                    ObjectPropertyKind::ObjectProperty(prop) => {
                        let name = prop_key(&prop.key);
                        let kind = match name.as_deref() {
                            Some("children") => PropKind::Children,
                            Some(name) if is_event(name) => PropKind::Event,
                            Some(_) => PropKind::Attribute,
                            None => PropKind::Computed,
                        };
                        if name.as_deref() == Some("className") {
                            classes.clear();
                            collect_classes(&prop.value, values, &mut classes);
                        }
                        let span = prop.value.span();
                        let mut parts = Vec::new();
                        if kind == PropKind::Children {
                            let mut nested = Vec::new();
                            Children {
                                values,
                                children: &mut nested,
                                copy,
                                patterns,
                            }
                            .expression(&prop.value);
                            found.children = nested.iter().map(|span| span.start).collect();
                            let mut start = span.start;
                            for child in nested {
                                // An aliased child may be defined outside this expression.
                                if child.start < start || child.end > span.end {
                                    continue;
                                }
                                if start < child.start {
                                    parts.push(ExpressionPart::Source(
                                        Span::new(start, child.start)
                                            .source_text(source)
                                            .to_owned(),
                                    ));
                                }
                                parts.push(ExpressionPart::Element(child.start));
                                start = child.end;
                            }
                            if !parts.is_empty() && start < span.end {
                                parts.push(ExpressionPart::Source(
                                    Span::new(start, span.end).source_text(source).to_owned(),
                                ));
                            }
                        }
                        found.props.push(Prop {
                            kind,
                            name: name
                                .or_else(|| Some(prop.key.span().source_text(source).to_owned())),
                            expression: parts
                                .is_empty()
                                .then(|| span.source_text(source).to_owned()),
                            parts,
                            static_value: (kind != PropKind::Children)
                                .then(|| values.static_attribute(&prop.value))
                                .flatten(),
                        });
                    }
                    ObjectPropertyKind::SpreadProperty(prop) => {
                        found.props.push(Prop {
                            kind: PropKind::Spread,
                            name: None,
                            expression: Some(prop.argument.span().source_text(source).to_owned()),
                            parts: Vec::new(),
                            static_value: None,
                        });
                    }
                }
            }
        } else {
            found.props_expression = Some(arg.span().source_text(source).to_owned());
        }
    }
    if let Some(key) = call.arguments.get(2).and_then(Argument::as_expression) {
        found.props.push(Prop {
            kind: PropKind::Attribute,
            name: Some("key".to_owned()),
            expression: Some(key.span().source_text(source).to_owned()),
            parts: Vec::new(),
            static_value: values.static_attribute(key),
        });
    }
    found.classes = classes.into_iter().collect();
    Some(found)
}

pub(super) fn child_spans(expr: &Expression<'_>, values: &Values<'_>) -> Vec<Span> {
    let mut children = Vec::new();
    Children {
        values,
        children: &mut children,
        copy: &mut Vec::new(),
        patterns: &mut Vec::new(),
    }
    .expression(expr);
    children
}

fn is_event(name: &str) -> bool {
    name.strip_prefix("on")
        .is_some_and(|rest| rest.starts_with(|ch: char| ch.is_ascii_uppercase()))
}

fn collect_classes(expr: &Expression<'_>, values: &Values<'_>, out: &mut BTreeSet<String>) {
    if let Some(text) = values.string(expr) {
        out.extend(text.split_whitespace().map(str::to_owned));
        return;
    }
    match expr.without_parentheses() {
        Expression::TemplateLiteral(lit) => {
            // Adjacent interpolation can change a class token. Keep complete tokens.
            for (index, quasi) in lit.quasis.iter().enumerate() {
                let text = quasi_text(quasi);
                let mut words = text.split_whitespace();
                if index > 0 && !text.starts_with(char::is_whitespace) {
                    words.next();
                }
                if index < lit.expressions.len() && !text.ends_with(char::is_whitespace) {
                    words.next_back();
                }
                out.extend(words.map(str::to_owned));
            }
        }
        Expression::ConditionalExpression(expr) => {
            collect_classes(&expr.consequent, values, out);
            collect_classes(&expr.alternate, values, out);
        }
        Expression::LogicalExpression(expr) => {
            if expr.operator != LogicalOperator::And {
                collect_classes(&expr.left, values, out);
            }
            collect_classes(&expr.right, values, out);
        }
        Expression::ArrayExpression(array) => {
            for item in &array.elements {
                if let Some(item) = item.as_expression() {
                    collect_classes(item, values, out);
                }
            }
        }
        Expression::CallExpression(call)
            if callee_name(&call.callee).as_deref() == Some("join") =>
        {
            if let Some(object) = call
                .callee
                .as_member_expression()
                .map(MemberExpression::object)
            {
                collect_classes(object, values, out);
            }
        }
        _ => {}
    }
}

struct Children<'a, 's> {
    values: &'a Values<'s>,
    children: &'a mut Vec<Span>,
    copy: &'a mut Vec<String>,
    patterns: &'a mut Vec<String>,
}

impl Children<'_, '_> {
    fn expression(&mut self, expr: &Expression<'_>) {
        if let Some(text) = self.values.string(expr) {
            if !text.trim().is_empty() && !self.copy.contains(&text) {
                self.copy.push(text);
            }
            return;
        }
        match expr.without_parentheses() {
            Expression::CallExpression(call) if runtime_call(call, self.values) => {
                self.children.push(call.span);
            }
            Expression::CallExpression(call)
                if matches!(
                    callee_name(&call.callee).as_deref(),
                    Some("map" | "flatMap")
                ) =>
            {
                match call.arguments.first().and_then(Argument::as_expression) {
                    Some(Expression::ArrowFunctionExpression(arrow)) => {
                        if let Some(expr) = arrow.get_expression() {
                            self.expression(expr);
                        } else {
                            self.visit_function_body(&arrow.body);
                        }
                    }
                    Some(Expression::FunctionExpression(function)) => {
                        if let Some(body) = &function.body {
                            self.visit_function_body(body);
                        }
                    }
                    _ => {}
                }
            }
            Expression::TemplateLiteral(lit) => {
                let pattern = template_pattern(lit);
                if !self.patterns.contains(&pattern) {
                    self.patterns.push(pattern);
                }
            }
            Expression::Identifier(id) => {
                if let Some(children) = self
                    .values
                    .symbol(id)
                    .and_then(|id| self.values.elements.get(&id))
                {
                    self.children.extend(children);
                }
            }
            Expression::NumericLiteral(number) => {
                let text = number.value.to_string();
                if !self.copy.contains(&text) {
                    self.copy.push(text);
                }
            }
            Expression::ArrayExpression(array) => {
                for item in &array.elements {
                    if let Some(item) = item.as_expression() {
                        self.expression(item);
                    } else if let ArrayExpressionElement::SpreadElement(item) = item {
                        self.expression(&item.argument);
                    }
                }
            }
            Expression::ConditionalExpression(expr) => {
                self.expression(&expr.consequent);
                self.expression(&expr.alternate);
            }
            Expression::LogicalExpression(expr) => {
                if expr.operator != LogicalOperator::And {
                    self.expression(&expr.left);
                }
                self.expression(&expr.right);
            }
            Expression::SequenceExpression(expr) => {
                if let Some(last) = expr.expressions.last() {
                    self.expression(last);
                }
            }
            _ => {}
        }
    }
}

impl<'a> Visit<'a> for Children<'_, '_> {
    fn visit_return_statement(&mut self, stmt: &ReturnStatement<'a>) {
        if let Some(expr) = &stmt.argument {
            self.expression(expr);
        }
    }

    fn visit_expression(&mut self, _: &Expression<'a>) {}
    fn visit_function(&mut self, _: &Function<'a>, _: oxc_semantic::ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}

    fn visit_function_body(&mut self, body: &FunctionBody<'a>) {
        walk::walk_function_body(self, body);
    }
}
