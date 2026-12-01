//! Recognize clock reads and arithmetic derived from them.

use oxc_ast::ast::*;

use crate::js::Values;

pub(crate) fn is_clock_expression(expr: &Expression<'_>, values: &Values<'_>) -> bool {
    match expr.without_parentheses() {
        Expression::Identifier(id) => values
            .symbol(id)
            .is_some_and(|id| values.clocks.contains(&id)),
        Expression::CallExpression(call) => {
            let Expression::StaticMemberExpression(member) = call.callee.without_parentheses()
            else {
                return false;
            };
            member.property.name == "now"
                && matches!(member.object.without_parentheses(), Expression::Identifier(id)
                    if matches!(id.name.as_str(), "Date" | "performance") && values.symbol(id).is_none())
        }
        Expression::BinaryExpression(binary) => {
            is_clock_expression(&binary.left, values) || is_clock_expression(&binary.right, values)
        }
        Expression::UnaryExpression(unary) => is_clock_expression(&unary.argument, values),
        _ => false,
    }
}
