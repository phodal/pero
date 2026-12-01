use std::collections::{BTreeMap, BTreeSet};

use oxc_ast::ast::*;
use oxc_semantic::{Scoping, SymbolId};
use oxc_span::Span;

#[derive(Clone)]
pub(super) struct AnimationOptions {
    pub duration_ms: f64,
    pub easing: Option<String>,
}

/// Constants and clock origins keyed by lexical binding, in source order.
pub(crate) struct Values<'s> {
    pub scope: &'s Scoping,
    pub numbers: BTreeMap<SymbolId, f64>,
    pub strings: BTreeMap<SymbolId, String>,
    pub offsets: BTreeSet<SymbolId>,
    pub clocks: BTreeSet<SymbolId>,
    pub(super) animations: BTreeMap<SymbolId, AnimationOptions>,
    pub jsx_imports: BTreeSet<SymbolId>,
    pub elements: BTreeMap<SymbolId, Vec<Span>>,
}

impl<'s> Values<'s> {
    pub fn new(scope: &'s Scoping) -> Self {
        Self {
            scope,
            numbers: BTreeMap::new(),
            strings: BTreeMap::new(),
            offsets: BTreeSet::new(),
            clocks: BTreeSet::new(),
            animations: BTreeMap::new(),
            jsx_imports: BTreeSet::new(),
            elements: BTreeMap::new(),
        }
    }

    pub fn symbol(&self, id: &IdentifierReference<'_>) -> Option<SymbolId> {
        self.scope.get_reference(id.reference_id.get()?).symbol_id()
    }

    pub fn number(&self, expr: &Expression<'_>) -> Option<f64> {
        let number = match expr.without_parentheses() {
            Expression::NumericLiteral(lit) => lit.value,
            Expression::UnaryExpression(unary) => match unary.operator {
                UnaryOperator::UnaryNegation => -self.number(&unary.argument)?,
                UnaryOperator::UnaryPlus => self.number(&unary.argument)?,
                _ => return None,
            },
            Expression::BinaryExpression(binary) => {
                let left = self.number(&binary.left)?;
                let right = self.number(&binary.right)?;
                match binary.operator {
                    BinaryOperator::Addition => left + right,
                    BinaryOperator::Subtraction => left - right,
                    BinaryOperator::Multiplication => left * right,
                    BinaryOperator::Division => left / right,
                    BinaryOperator::Remainder => left % right,
                    BinaryOperator::Exponential => left.powf(right),
                    _ => return None,
                }
            }
            Expression::Identifier(id) => *self.numbers.get(&self.symbol(id)?)?,
            _ => return None,
        };
        number.is_finite().then_some(number)
    }

    pub fn static_attribute(&self, expr: &Expression<'_>) -> Option<String> {
        match expr.without_parentheses() {
            Expression::BooleanLiteral(lit) => Some(lit.value.to_string()),
            _ => self
                .string(expr)
                .or_else(|| self.number(expr).map(|value| value.to_string())),
        }
    }

    pub fn string(&self, expr: &Expression<'_>) -> Option<String> {
        match expr.without_parentheses() {
            Expression::Identifier(id) => self.strings.get(&self.symbol(id)?).cloned(),
            value => super::read::plain_string(value),
        }
    }

    pub(super) fn animation(&self, expr: &Expression<'_>) -> Option<AnimationOptions> {
        match expr.without_parentheses() {
            Expression::Identifier(id) => self.animations.get(&self.symbol(id)?).cloned(),
            Expression::ObjectExpression(object) => {
                let mut duration = None;
                let mut easing = None;
                for prop in &object.properties {
                    let ObjectPropertyKind::ObjectProperty(prop) = prop else {
                        // A spread can override a prior option.
                        duration = None;
                        easing = None;
                        continue;
                    };
                    match super::read::prop_key(&prop.key).as_deref() {
                        Some("duration") => duration = self.number(&prop.value),
                        Some("easing") => easing = self.string(&prop.value),
                        _ => {}
                    }
                }
                Some(AnimationOptions {
                    duration_ms: duration?,
                    easing,
                })
            }
            expr => Some(AnimationOptions {
                duration_ms: self.number(expr)?,
                easing: None,
            }),
        }
    }
}
