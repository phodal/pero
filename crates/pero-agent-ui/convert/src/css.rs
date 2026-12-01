//! Walk a lightningcss stylesheet. Custom properties stay token lists until a
//! single color (or a var() fallback that is a single color) falls out.

use std::sync::{Arc, RwLock};

use lightningcss::declaration::DeclarationBlock;
use lightningcss::error::Error;
use lightningcss::printer::PrinterOptions;
use lightningcss::properties::Property;
use lightningcss::properties::animation::{AnimationIterationCount, AnimationName};
use lightningcss::properties::custom::{Token, TokenList, TokenOrValue};
use lightningcss::rules::CssRule;
use lightningcss::rules::keyframes::KeyframesName;
use lightningcss::rules::style::StyleRule as ParsedStyleRule;
use lightningcss::selector::{Combinator, Component, Selector, SelectorList};
use lightningcss::stylesheet::{ParserOptions, StyleSheet};
use lightningcss::targets::Targets;
use lightningcss::traits::{Parse, ToCss};
use lightningcss::values::color::{CssColor, RGBA};
use lightningcss::values::time::Time;
use parcel_selectors::attr::{
    AttrSelectorOperator, ParsedAttrSelectorOperation, ParsedCaseSensitivity,
};

use crate::facts::{
    ColorFact, CssSheet, KeyframeFact, LayoutFact, RuleColor, TokenFact, TransitionFact,
};
use crate::structure::{
    AttributeSelector, AttributeValue, Declaration, KeyframeStep, SelectorSubject, StyleRule,
};

mod motion;

pub fn parse_stylesheet(look: &str, origin: &str, path: &str, css: &str) -> CssSheet {
    let warnings = Arc::new(RwLock::new(Vec::<Error<_>>::new()));
    let options = ParserOptions {
        filename: path.to_string(),
        error_recovery: true,
        warnings: Some(Arc::clone(&warnings)),
        ..ParserOptions::default()
    };
    let mut sheet = CssSheet {
        look: look.to_string(),
        origin: origin.to_string(),
        path: path.to_string(),
        equivalent_paths: Vec::new(),
        bytes: css.len(),
        errors: Vec::new(),
        warning_count: 0,
        warnings: Vec::new(),
        top_level_rules: 0,
        style_rules: 0,
        colors: Vec::new(),
        rule_colors: Vec::new(),
        tokens: Vec::new(),
        layout: Vec::new(),
        motions: Vec::new(),
        transitions: Vec::new(),
        keyframes: Vec::new(),
        substitutions: Vec::new(),
        selector_classes: Vec::new(),
        rules: Vec::new(),
    };
    match StyleSheet::parse(css, options) {
        Ok(parsed) => {
            sheet.top_level_rules = parsed.rules.0.len();
            walk_rules(&parsed.rules.0, "light", &mut Vec::new(), None, &mut sheet);
        }
        Err(error) => sheet.errors.push(trim_msg(&error.to_string())),
    }
    if let Ok(list) = warnings.read() {
        sheet.warning_count = list.len();
        for warning in list.iter().take(6) {
            sheet.warnings.push(trim_msg(&warning.to_string()));
        }
    }
    sheet
}

fn walk_rules(
    rules: &[CssRule<'_>],
    theme: &str,
    context: &mut Vec<String>,
    parent: Option<&SelectorList<'_>>,
    sheet: &mut CssSheet,
) {
    for rule in rules {
        let (group, nested, theme) = match rule {
            CssRule::Style(rule) => {
                walk_style(rule, theme, context, parent, sheet);
                continue;
            }
            CssRule::Nesting(rule) => {
                walk_style(&rule.style, theme, context, parent, sheet);
                continue;
            }
            CssRule::NestedDeclarations(rule) => {
                if let Some(selectors) = parent {
                    for selector in &selectors.0 {
                        push_rule(selector, &rule.declarations, theme, context, None, sheet);
                    }
                }
                continue;
            }
            CssRule::Keyframes(rule) => {
                let name = match &rule.name {
                    KeyframesName::Ident(id) => id.0.to_string(),
                    KeyframesName::Custom(text) => text.to_string(),
                };
                let steps: Vec<KeyframeStep> = rule
                    .keyframes
                    .iter()
                    .map(|frame| KeyframeStep {
                        stops: frame.selectors.iter().map(css_of).collect(),
                        declarations: declarations(&frame.declarations),
                    })
                    .collect();
                let stops = steps
                    .iter()
                    .flat_map(|step| step.stops.iter().cloned())
                    .collect();
                sheet.keyframes.push(KeyframeFact {
                    name,
                    stops,
                    steps,
                    context: context.clone(),
                });
                continue;
            }
            CssRule::Media(rule) => {
                let query = css_of(&rule.query);
                let theme = if query.contains("prefers-color-scheme: dark") {
                    "dark"
                } else {
                    theme
                };
                (format!("@media {query}"), &rule.rules.0, theme)
            }
            CssRule::Container(rule) => {
                let name = rule
                    .name
                    .as_ref()
                    .map(|name| css_of(&name.0))
                    .unwrap_or_default();
                let condition = rule.condition.as_ref().map(css_of).unwrap_or_default();
                (
                    format!("@container {name} {condition}")
                        .trim_end()
                        .to_owned(),
                    &rule.rules.0,
                    theme,
                )
            }
            CssRule::Supports(rule) => (
                format!("@supports {}", css_of(&rule.condition)),
                &rule.rules.0,
                theme,
            ),
            CssRule::LayerBlock(rule) => {
                let name = rule.name.as_ref().map(css_of).unwrap_or_default();
                (
                    format!("@layer {name}").trim_end().to_owned(),
                    &rule.rules.0,
                    theme,
                )
            }
            CssRule::Scope(rule) => {
                let start = rule
                    .scope_start
                    .as_ref()
                    .map(|list| format!(" ({})", css_of(list)))
                    .unwrap_or_default();
                let end = rule
                    .scope_end
                    .as_ref()
                    .map(|list| format!(" to ({})", css_of(list)))
                    .unwrap_or_default();
                (format!("@scope{start}{end}"), &rule.rules.0, theme)
            }
            CssRule::StartingStyle(rule) => ("@starting-style".to_owned(), &rule.rules.0, theme),
            _ => continue,
        };
        context.push(group);
        walk_rules(nested, theme, context, parent, sheet);
        context.pop();
    }
}

fn walk_style(
    rule: &ParsedStyleRule<'_>,
    theme: &str,
    context: &mut Vec<String>,
    parent: Option<&SelectorList<'_>>,
    sheet: &mut CssSheet,
) {
    sheet.style_rules += 1;
    for selector in &rule.selectors.0 {
        push_rule(selector, &rule.declarations, theme, context, parent, sheet);
    }
    if !rule.rules.0.is_empty() {
        context.push(css_of(&rule.selectors));
        let theme = if rule.selectors.0.iter().all(selector_is_dark) {
            "dark"
        } else {
            theme
        };
        walk_rules(&rule.rules.0, theme, context, Some(&rule.selectors), sheet);
        context.pop();
    }
}

fn push_rule(
    selector: &Selector<'_>,
    block: &DeclarationBlock<'_>,
    theme: &str,
    context: &[String],
    parent: Option<&SelectorList<'_>>,
    sheet: &mut CssSheet,
) {
    let text = css_of(selector);
    collect_ui_classes(selector, &mut sheet.selector_classes);
    if block.is_empty() {
        return;
    }
    let theme = if selector_is_dark(selector) {
        "dark"
    } else {
        theme
    };
    for (prop, _) in block.iter() {
        walk_decl(prop, &text, theme, sheet);
    }
    sheet.motions.extend(motion::animations(block, &text));
    sheet.rules.push(StyleRule {
        selector: text,
        context: context.to_vec(),
        declarations: declarations(block),
        subjects: selector_subjects(selector, parent),
    });
}

fn declarations(block: &DeclarationBlock<'_>) -> Vec<Declaration> {
    block
        .iter()
        .map(|(prop, important)| {
            let id = prop.property_id();
            Declaration {
                property: format!("{}{}", css_of(&id.prefix()), id.name()),
                value: prop
                    .value_to_css_string(printer_options())
                    .unwrap_or_default(),
                important,
            }
        })
        .collect()
}

fn selector_is_dark(selector: &Selector<'_>) -> bool {
    selector.iter_raw_match_order().any(|part| match part {
        Component::Class(id) => id.0.as_ref() == "dark",
        Component::AttributeInNoNamespace {
            local_name,
            value,
            operator,
            ..
        } => {
            local_name.0.as_ref() == "data-theme"
                && value.0.as_ref() == "dark"
                && *operator == AttrSelectorOperator::Equal
        }
        Component::Is(variants) | Component::Where(variants) => {
            variants.iter().all(selector_is_dark)
        }
        _ => false,
    })
}

fn selector_subjects(
    selector: &Selector<'_>,
    parent: Option<&SelectorList<'_>>,
) -> Vec<SelectorSubject> {
    let mut subject = SelectorSubject::default();
    for part in selector.iter_raw_match_order() {
        match part {
            Component::Class(id) => subject.classes.push(id.0.to_string()),
            Component::ID(id) => subject.id = Some(id.0.to_string()),
            Component::LocalName(name) => subject.tag = Some(name.name.0.to_string()),
            Component::AttributeInNoNamespaceExists { local_name, .. } => {
                subject.attributes.push(AttributeSelector {
                    name: local_name.0.to_string(),
                    value: None,
                });
            }
            Component::AttributeInNoNamespace {
                local_name,
                operator,
                value,
                case_sensitivity,
                never_matches,
            } => {
                if *never_matches {
                    return Vec::new();
                }
                subject.attributes.push(attribute(
                    local_name.0.as_ref(),
                    Some((*operator, value.0.as_ref(), *case_sensitivity)),
                ));
            }
            Component::AttributeOther(attr) if attr.namespace.is_none() => {
                if attr.never_matches {
                    return Vec::new();
                }
                let value = match &attr.operation {
                    ParsedAttrSelectorOperation::Exists => None,
                    ParsedAttrSelectorOperation::WithValue {
                        operator,
                        case_sensitivity,
                        expected_value,
                    } => Some((*operator, expected_value.0.as_ref(), *case_sensitivity)),
                };
                subject
                    .attributes
                    .push(attribute(attr.local_name.0.as_ref(), value));
            }
            Component::Is(variants) | Component::Where(variants) => {
                subject.alternatives.push(
                    variants
                        .iter()
                        .flat_map(|variant| selector_subjects(variant, parent))
                        .collect(),
                );
            }
            Component::Nesting => {
                if let Some(parent) = parent {
                    subject.alternatives.push(
                        parent
                            .0
                            .iter()
                            .flat_map(|parent| selector_subjects(parent, None))
                            .collect(),
                    );
                }
            }
            Component::Combinator(op) if *op != Combinator::PseudoElement => break,
            _ => {}
        }
    }
    vec![subject]
}

fn attribute(
    name: &str,
    value: Option<(AttrSelectorOperator, &str, ParsedCaseSensitivity)>,
) -> AttributeSelector {
    AttributeSelector {
        name: name.to_owned(),
        value: value.map(|(operator, expected, case)| AttributeValue {
            operator,
            case: case.to_unconditional(true),
            expected: expected.to_owned(),
        }),
    }
}

fn walk_decl(prop: &Property<'_>, selector: &str, theme: &str, sheet: &mut CssSheet) {
    let name = prop.property_id().name().to_string();
    match prop {
        Property::Custom(custom) => {
            let variable = custom.name.as_ref().to_string();
            let raw = tokens_to_string(&custom.value);
            let resolved = resolve_color(&custom.value.0);
            if let Some((rgba, via)) = resolved {
                push_color(sheet, &variable, theme, Some(rgba), via, &raw);
            } else if looks_like_color(&raw) || looks_like_color(&variable) {
                push_color(sheet, &variable, theme, None, "unresolved", &raw);
            } else if variable.starts_with("--ui-") {
                sheet.tokens.push(TokenFact {
                    variable,
                    theme: theme.to_string(),
                    raw,
                });
            }
        }
        Property::Color(color) => {
            if let Some(rgba) = pack_css(color) {
                sheet.rule_colors.push(RuleColor {
                    selector: selector.to_string(),
                    property: "color".to_string(),
                    theme: theme.to_string(),
                    rgba,
                });
            }
        }
        Property::BackgroundColor(color) => {
            if let Some(rgba) = pack_css(color) {
                sheet.rule_colors.push(RuleColor {
                    selector: selector.to_string(),
                    property: "background-color".to_string(),
                    theme: theme.to_string(),
                    rgba,
                });
            }
        }
        Property::Transition(list, _) => {
            for transition in list.iter() {
                sheet.transitions.push(TransitionFact {
                    property: transition.property.name().to_string(),
                    duration_ms: time_ms(&transition.duration),
                    delay_ms: time_ms(&transition.delay),
                    easing: css_of(&transition.timing_function),
                    selector: selector.to_string(),
                });
            }
        }
        other => {
            if sheet.layout.len() < 24
                && matches!(
                    name.as_str(),
                    "grid-template-columns" | "font-size" | "max-width"
                )
            {
                sheet.layout.push(LayoutFact {
                    selector: selector.to_string(),
                    property: name,
                    value: decl_text(other),
                });
            }
        }
    }
}

fn push_color(
    sheet: &mut CssSheet,
    variable: &str,
    theme: &str,
    rgba: Option<u32>,
    via: &str,
    raw: &str,
) {
    if sheet
        .colors
        .iter()
        .any(|color| color.variable == variable && color.theme == theme)
    {
        return;
    }
    sheet.colors.push(ColorFact {
        variable: variable.to_string(),
        suffix: color_suffix(variable),
        theme: theme.to_string(),
        rgba,
        via: via.to_string(),
        raw: raw.to_string(),
    });
}

fn color_suffix(variable: &str) -> String {
    for prefix in ["--ui-alc-", "--ui-al-", "--"] {
        if let Some(rest) = variable.strip_prefix(prefix) {
            return rest.to_string();
        }
    }
    variable.to_string()
}

fn looks_like_color(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains('#')
        || lower.contains("rgb")
        || lower.contains("hsl")
        || lower.contains("color-mix")
        || lower.ends_with("-bg")
        || lower.ends_with("-fg")
        || lower.ends_with("-ink")
        || lower.ends_with("-card")
        || lower.ends_with("-text")
        || lower.ends_with("-line")
        || lower.ends_with("-solid")
}

fn resolve_color(tokens: &[TokenOrValue<'_>]) -> Option<(u32, &'static str)> {
    let meaningful: Vec<&TokenOrValue<'_>> = tokens
        .iter()
        .filter(|token| !token.is_whitespace())
        .collect();
    if meaningful.len() != 1 {
        return None;
    }
    match meaningful[0] {
        TokenOrValue::Color(color) => pack_css(color).map(|rgba| (rgba, "literal")),
        TokenOrValue::Var(var) => var
            .fallback
            .as_ref()
            .and_then(|fallback| resolve_color(&fallback.0))
            .map(|(rgba, _)| (rgba, "var-fallback")),
        TokenOrValue::Token(Token::Ident(name)) => CssColor::parse_string(name)
            .ok()
            .and_then(|color| pack_css(&color))
            .map(|rgba| (rgba, "literal")),
        TokenOrValue::Token(Token::Hash(hex) | Token::IDHash(hex)) => {
            parse_hex(hex).map(|rgba| (rgba, "literal"))
        }
        _ => None,
    }
}

fn pack_css(color: &CssColor) -> Option<u32> {
    match color {
        CssColor::RGBA(rgba) => Some(pack_rgba(rgba)),
        _ => None,
    }
}

fn pack_rgba(rgba: &RGBA) -> u32 {
    (u32::from(rgba.red) << 24)
        | (u32::from(rgba.green) << 16)
        | (u32::from(rgba.blue) << 8)
        | u32::from(rgba.alpha)
}

fn parse_hex(hex: &str) -> Option<u32> {
    let hex = hex.trim_start_matches('#');
    let digits: Vec<u32> = hex
        .chars()
        .map(|ch| ch.to_digit(16))
        .collect::<Option<_>>()?;
    match digits.len() {
        3 | 4 => {
            let expand = |n: u32| (n << 4) | n;
            let red = expand(digits[0]);
            let green = expand(digits[1]);
            let blue = expand(digits[2]);
            let alpha = if digits.len() == 4 {
                expand(digits[3])
            } else {
                255
            };
            Some((red << 24) | (green << 16) | (blue << 8) | alpha)
        }
        6 | 8 => {
            let packed = u32::from_str_radix(hex, 16).ok()?;
            Some(if digits.len() == 6 {
                (packed << 8) | 0xff
            } else {
                packed
            })
        }
        _ => None,
    }
}

fn animation_name(name: &AnimationName<'_>) -> Option<String> {
    match name {
        AnimationName::None => None,
        AnimationName::Ident(id) => Some(id.0.to_string()),
        AnimationName::String(text) => Some(text.0.to_string()),
    }
}

fn iteration_name(count: &AnimationIterationCount) -> String {
    match count {
        AnimationIterationCount::Infinite => "infinite".to_string(),
        AnimationIterationCount::Number(value) => format_css_number(f64::from(*value)),
    }
}

fn time_ms(time: &Time) -> f64 {
    f64::from(time.to_ms())
}

fn format_css_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

fn tokens_to_string(list: &TokenList<'_>) -> String {
    let mut out = String::new();
    for token in &list.0 {
        push_token(&mut out, token);
    }
    out.trim().to_string()
}

fn push_token(out: &mut String, token: &TokenOrValue<'_>) {
    match token {
        TokenOrValue::Token(token) => push_raw_token(out, token),
        TokenOrValue::Color(color) => out.push_str(&css_of(color)),
        TokenOrValue::UnresolvedColor(_) => out.push_str("/* unresolved-color */"),
        TokenOrValue::Url(url) => out.push_str(&css_of(url)),
        TokenOrValue::Var(var) => {
            out.push_str("var(");
            out.push_str(&var.name.ident.0);
            if let Some(fallback) = &var.fallback {
                out.push(',');
                out.push_str(&tokens_to_string(fallback));
            }
            out.push(')');
        }
        TokenOrValue::Env(env) => out.push_str(&format!("{env:?}")),
        TokenOrValue::Function(function) => {
            out.push_str(&function.name.0);
            out.push('(');
            out.push_str(&tokens_to_string(&function.arguments));
            out.push(')');
        }
        TokenOrValue::Length(length) => out.push_str(&css_of(length)),
        TokenOrValue::Angle(angle) => out.push_str(&css_of(angle)),
        TokenOrValue::Time(time) => out.push_str(&css_of(time)),
        TokenOrValue::Resolution(resolution) => out.push_str(&css_of(resolution)),
        TokenOrValue::DashedIdent(id) => out.push_str(&id.0),
        TokenOrValue::AnimationName(name) => {
            if let Some(text) = animation_name(name) {
                out.push_str(&text);
            }
        }
    }
}

fn push_raw_token(out: &mut String, token: &Token<'_>) {
    match token {
        Token::Ident(text) | Token::AtKeyword(text) | Token::Function(text) => {
            if matches!(token, Token::AtKeyword(_)) {
                out.push('@');
            }
            out.push_str(text);
            if matches!(token, Token::Function(_)) {
                out.push('(');
            }
        }
        Token::Hash(text) | Token::IDHash(text) => {
            out.push('#');
            out.push_str(text);
        }
        Token::String(text) => {
            out.push('"');
            out.push_str(text);
            out.push('"');
        }
        Token::UnquotedUrl(text) | Token::BadUrl(text) | Token::BadString(text) => {
            out.push_str(text)
        }
        Token::Delim(ch) => out.push(*ch),
        Token::Number {
            value, int_value, ..
        } => {
            if let Some(int) = int_value {
                out.push_str(&int.to_string());
            } else {
                out.push_str(&format_css_number(f64::from(*value)));
            }
        }
        Token::Percentage {
            unit_value,
            int_value,
            ..
        } => {
            if let Some(int) = int_value {
                out.push_str(&int.to_string());
            } else {
                out.push_str(&format_css_number(f64::from(*unit_value) * 100.0));
            }
            out.push('%');
        }
        Token::Dimension {
            value,
            int_value,
            unit,
            ..
        } => {
            if let Some(int) = int_value {
                out.push_str(&int.to_string());
            } else {
                out.push_str(&format_css_number(f64::from(*value)));
            }
            out.push_str(unit);
        }
        Token::WhiteSpace(text) => out.push_str(text),
        Token::Comment(text) => {
            out.push_str("/*");
            out.push_str(text);
            out.push_str("*/");
        }
        Token::Colon => out.push(':'),
        Token::Semicolon => out.push(';'),
        Token::Comma => out.push(','),
        Token::IncludeMatch => out.push_str("~="),
        Token::DashMatch => out.push_str("|="),
        Token::PrefixMatch => out.push_str("^="),
        Token::SuffixMatch => out.push_str("$="),
        Token::SubstringMatch => out.push_str("*="),
        Token::CDO => out.push_str("<!--"),
        Token::CDC => out.push_str("-->"),
        Token::ParenthesisBlock => out.push('('),
        Token::SquareBracketBlock => out.push('['),
        Token::CurlyBracketBlock => out.push('{'),
        Token::CloseParenthesis => out.push(')'),
        Token::CloseSquareBracket => out.push(']'),
        Token::CloseCurlyBracket => out.push('}'),
    }
}

fn decl_text(prop: &Property<'_>) -> String {
    let mut text = String::new();
    let mut printer = lightningcss::printer::Printer::new(&mut text, printer_options());
    let _ = prop.to_css(&mut printer, false);
    text
}

fn css_of<T: ToCss>(value: &T) -> String {
    value.to_css_string(printer_options()).unwrap_or_default()
}

fn printer_options() -> PrinterOptions<'static> {
    PrinterOptions {
        minify: false,
        project_root: None,
        targets: Targets::default(),
        analyze_dependencies: None,
        pseudo_classes: None,
    }
}

fn collect_ui_classes(selector: &Selector<'_>, classes: &mut Vec<String>) {
    for part in selector.iter_raw_match_order() {
        match part {
            Component::Class(class) => {
                let name = class.0.as_ref();
                if name.starts_with("ui-") && !classes.iter().any(|have| have == name) {
                    classes.push(name.to_owned());
                }
            }
            Component::Is(selectors)
            | Component::Where(selectors)
            | Component::Negation(selectors)
            | Component::Has(selectors) => {
                for selector in selectors {
                    collect_ui_classes(selector, classes);
                }
            }
            _ => {}
        }
    }
}

fn trim_msg(text: &str) -> String {
    let flat = text.replace('\n', " ");
    if flat.len() > 280 {
        format!("{}…", &flat[..flat.floor_char_boundary(280)])
    } else {
        flat
    }
}

#[cfg(test)]
mod tests {
    use super::parse_stylesheet;

    #[test]
    fn reads_colors_motion_and_keyframes() {
        let css = r#"
            .ui-alc {
                --ui-alc-card: #ffffff;
                --ui-alc-ink: rgba(0, 0, 0, 0.88);
                --ui-alc-run-bg: #008ff519;
                --ui-alc-strong: var(--aui-ink, #000000);
                --ui-alc-run-edge: color-mix(in srgb, var(--aui-blue, #0190fe) 55%, transparent);
                --ui-alc-row: 48px;
                color: rgba(0, 96, 226, 0.765);
                font-size: 13px;
            }
            .ui-alc__flag { animation: ui-alc-pulse 1600ms ease-in-out infinite; }
            @keyframes ui-alc-pulse { 50% { opacity: 0.55 } }
        "#;
        let sheet = parse_stylesheet("clean", "fixture", "fixture.css", css);
        assert!(sheet.errors.is_empty(), "{:?}", sheet.errors);
        let card = sheet.colors.iter().find(|c| c.suffix == "card").unwrap();
        assert_eq!(card.rgba, Some(0xffff_ffff));
        let ink = sheet.colors.iter().find(|c| c.suffix == "ink").unwrap();
        assert_eq!(ink.rgba, Some(0x0000_00e0));
        assert_eq!(ink.via, "literal");
        let run = sheet.colors.iter().find(|c| c.suffix == "run-bg").unwrap();
        assert_eq!(run.rgba, Some(0x008f_f519));
        let strong = sheet.colors.iter().find(|c| c.suffix == "strong").unwrap();
        assert_eq!(strong.rgba, Some(0x0000_00ff));
        assert_eq!(strong.via, "var-fallback");
        let edge = sheet
            .colors
            .iter()
            .find(|c| c.suffix == "run-edge")
            .unwrap();
        assert!(edge.rgba.is_none());
        assert!(edge.raw.contains("color-mix"));
        assert!(
            sheet
                .tokens
                .iter()
                .any(|token| token.variable == "--ui-alc-row" && token.raw.contains("48"))
        );
        assert_eq!(sheet.motions[0].name, "ui-alc-pulse");
        assert_eq!(sheet.motions[0].duration_ms, 1600.0);
        assert_eq!(sheet.motions[0].iteration, "infinite");
        assert_eq!(sheet.keyframes[0].name, "ui-alc-pulse");
        assert!(
            sheet.keyframes[0]
                .stops
                .iter()
                .any(|stop| stop.contains("50"))
        );
        assert!(
            sheet
                .rule_colors
                .iter()
                .any(|color| color.property == "color")
        );
        assert!(sheet.layout.iter().any(|fact| fact.property == "font-size"));
        assert!(sheet.selector_classes.iter().any(|class| class == "ui-alc"));
        assert!(
            sheet
                .selector_classes
                .iter()
                .any(|class| class == "ui-alc__flag")
        );
    }
}
