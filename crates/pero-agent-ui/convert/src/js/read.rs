//! Read values out of an oxc expression.
//!
//! Records, numbers, JSX call shape, and CSS templates. The walker in the
//! parent module calls these; they do not walk the program themselves.

use std::collections::BTreeMap;

use super::values::Values;
use oxc_span::GetSpan;

use oxc_ast::ast::*;

use crate::facts::FieldValue;

pub(super) fn is_css_template(pattern: &str) -> bool {
    let start = pattern.trim_start();
    !start.starts_with(['\'', '"'])
        && (pattern.contains("--ui-") || pattern.contains("@keyframes") || pattern.contains(".ui-"))
        && pattern.contains('{')
}

pub(super) fn substitute_template(
    template: &TemplateLiteral<'_>,
    values: &Values<'_>,
    source: &str,
) -> (String, Vec<String>) {
    let mut css = String::new();
    let mut substitutions = Vec::new();
    for (index, quasi) in template.quasis.iter().enumerate() {
        if let Some(expr) = index
            .checked_sub(1)
            .and_then(|i| template.expressions.get(i))
        {
            let repr = expr.span().source_text(source);
            if let Some(value) = values
                .number(expr)
                .map(format_css_number)
                .or_else(|| values.string(expr))
            {
                substitutions.push(format!("{repr}={value}"));
                css.push_str(&value);
            } else {
                substitutions.push(format!("{repr}=unresolved"));
                css.push_str("${");
                css.push_str(repr);
                css.push('}');
            }
        }
        css.push_str(&quasi_text(quasi));
    }
    (css, substitutions)
}

fn format_css_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e12 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

pub(super) fn record_list(
    array: &ArrayExpression<'_>,
    values: &Values<'_>,
) -> Option<Vec<BTreeMap<String, FieldValue>>> {
    if array.elements.is_empty() {
        return None;
    }
    let mut records = Vec::new();
    for element in &array.elements {
        let expr = element.as_expression()?;
        let Expression::ObjectExpression(object) = expr else {
            return None;
        };
        records.push(read_record(object, values)?);
    }
    let interesting = records.iter().all(|record| {
        record.contains_key("id") && (record.contains_key("name") || record.contains_key("title"))
    });
    interesting.then_some(records)
}

fn read_record(
    object: &ObjectExpression<'_>,
    values: &Values<'_>,
) -> Option<BTreeMap<String, FieldValue>> {
    let mut fields = BTreeMap::new();
    for prop in &object.properties {
        let ObjectPropertyKind::ObjectProperty(prop) = prop else {
            return None;
        };
        let key = prop_key(&prop.key)?;
        if let Some(value) = field_value(&prop.value, values) {
            fields.insert(key, value);
        }
    }
    Some(fields)
}

fn field_value(expr: &Expression<'_>, values: &Values<'_>) -> Option<FieldValue> {
    if let Some(text) = values.string(expr) {
        return Some(FieldValue::Str(text));
    }
    if let Some(value) = values.number(expr) {
        return Some(FieldValue::Num(value));
    }
    match expr {
        Expression::ArrayExpression(array) => {
            let strings: Vec<String> = array
                .elements
                .iter()
                .filter_map(|el| el.as_expression().and_then(|expr| values.string(expr)))
                .collect();
            if !strings.is_empty() && strings.len() == array.elements.len() {
                return Some(FieldValue::Strs(strings));
            }
            let calls = array
                .elements
                .iter()
                .filter(|el| matches!(el.as_expression(), Some(Expression::CallExpression(_))))
                .count();
            if calls > 0 && calls == array.elements.len() {
                return Some(FieldValue::Count(calls));
            }
            None
        }
        Expression::CallExpression(call) => {
            if call.arguments.len() == 1
                && matches!(call.callee.without_parentheses(), Expression::Identifier(id) if values.symbol(id).is_some_and(|id| values.offsets.contains(&id)))
            {
                call.arguments[0]
                    .as_expression()
                    .and_then(|expr| values.number(expr))
                    .map(FieldValue::Num)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub(super) fn status_map(object: &ObjectExpression<'_>) -> Option<BTreeMap<String, String>> {
    if object.properties.len() < 3 {
        return None;
    }
    let mut labels = BTreeMap::new();
    for prop in &object.properties {
        let ObjectPropertyKind::ObjectProperty(prop) = prop else {
            return None;
        };
        let key = prop_key(&prop.key)?;
        let value = plain_string(&prop.value)?;
        labels.insert(key, value);
    }
    if labels.contains_key("done")
        && labels.contains_key("running")
        && labels.contains_key("waiting")
    {
        Some(labels)
    } else {
        None
    }
}

pub(super) fn is_minute_offset_arrow(
    arrow: &ArrowFunctionExpression<'_>,
    values: &Values<'_>,
) -> bool {
    if arrow.params.items.len() != 1 {
        return false;
    }
    let Some(param) = binding_ident(&arrow.params.items[0].pattern) else {
        return false;
    };
    let Some(expr) = sole_body_expr(&arrow.body) else {
        return false;
    };
    let Expression::BinaryExpression(add) = expr else {
        return false;
    };
    if add.operator != BinaryOperator::Addition {
        return false;
    }
    let Expression::BinaryExpression(mul) = &add.right else {
        return false;
    };
    if mul.operator != BinaryOperator::Multiplication {
        return false;
    }
    let Expression::Identifier(left) = &mul.left else {
        return false;
    };
    if left.name.as_str() != param {
        return false;
    }
    let Expression::Identifier(right) = &mul.right else {
        return false;
    };
    values
        .symbol(right)
        .and_then(|id| values.numbers.get(&id))
        .copied()
        == Some(60_000.0)
}

fn sole_body_expr<'a>(body: &'a FunctionBody<'a>) -> Option<&'a Expression<'a>> {
    if body.statements.len() != 1 {
        return None;
    }
    match &body.statements[0] {
        Statement::ExpressionStatement(stmt) => Some(&stmt.expression),
        Statement::ReturnStatement(stmt) => stmt.argument.as_ref(),
        _ => None,
    }
}

pub(super) fn numeric_array(expr: &Expression<'_>, values: &Values<'_>) -> Option<Vec<f64>> {
    let Expression::ArrayExpression(array) = expr.without_parentheses() else {
        return None;
    };
    if array.elements.is_empty() {
        return None;
    }
    array
        .elements
        .iter()
        .map(|item| values.number(item.as_expression()?))
        .collect()
}

pub(super) fn plain_string(expr: &Expression<'_>) -> Option<String> {
    match expr {
        Expression::StringLiteral(lit) => Some(lit.value.to_string()),
        Expression::TemplateLiteral(lit) if lit.expressions.is_empty() => Some(cooked(lit)),
        _ => None,
    }
}

pub(super) fn cooked(template: &TemplateLiteral<'_>) -> String {
    template.quasis.iter().map(quasi_text).collect()
}

pub(super) fn template_pattern(template: &TemplateLiteral<'_>) -> String {
    let mut pattern = String::new();
    for (index, quasi) in template.quasis.iter().enumerate() {
        if index > 0 {
            pattern.push_str("{}");
        }
        pattern.push_str(&quasi_text(quasi));
    }
    pattern
}

pub(super) fn quasi_text(quasi: &TemplateElement<'_>) -> String {
    quasi
        .value
        .cooked
        .as_deref()
        .unwrap_or(quasi.value.raw.as_str())
        .to_string()
}

pub(super) fn prop_key(key: &PropertyKey<'_>) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
        PropertyKey::StringLiteral(lit) => Some(lit.value.to_string()),
        PropertyKey::TemplateLiteral(lit) if lit.expressions.is_empty() => Some(cooked(lit)),
        _ => None,
    }
}

pub(super) fn binding_ident(pattern: &BindingPattern<'_>) -> Option<String> {
    match &pattern.kind {
        BindingPatternKind::BindingIdentifier(id) => Some(id.name.to_string()),
        BindingPatternKind::AssignmentPattern(assign) => binding_ident(&assign.left),
        _ => None,
    }
}

pub(super) fn is_sequence_callee(expr: &Expression<'_>) -> bool {
    match expr {
        Expression::SequenceExpression(_) => true,
        Expression::ParenthesizedExpression(paren) => is_sequence_callee(&paren.expression),
        _ => false,
    }
}

pub(super) fn callee_name(expr: &Expression<'_>) -> Option<String> {
    match expr.without_parentheses() {
        Expression::Identifier(id) => Some(id.name.to_string()),
        Expression::StaticMemberExpression(member) => Some(member.property.name.to_string()),
        Expression::ComputedMemberExpression(member) => plain_string(&member.expression),
        Expression::SequenceExpression(seq) => seq.expressions.last().and_then(callee_name),
        _ => None,
    }
}

pub(super) fn tag_of(arg: &Argument<'_>) -> String {
    match arg.as_expression() {
        Some(Expression::StringLiteral(lit)) => lit.value.to_string(),
        Some(Expression::TemplateLiteral(lit)) if lit.expressions.is_empty() => cooked(lit),
        Some(Expression::Identifier(id)) => format!("{{{}}}", id.name),
        Some(Expression::ArrowFunctionExpression(_)) | Some(Expression::FunctionExpression(_)) => {
            "{fn}".to_string()
        }
        _ => "{expr}".to_string(),
    }
}
