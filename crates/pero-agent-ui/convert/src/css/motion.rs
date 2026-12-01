use lightningcss::declaration::DeclarationBlock;
use lightningcss::properties::animation::AnimationIterationCount;
use lightningcss::properties::custom::{Token, TokenOrValue};
use lightningcss::properties::{Property, PropertyId};
use lightningcss::stylesheet::ParserOptions;
use lightningcss::vendor_prefix::VendorPrefix;

use crate::facts::MotionFact;

use super::{animation_name, css_of, iteration_name, push_token, time_ms};

pub(super) fn animations(block: &DeclarationBlock<'_>, selector: &str) -> Vec<MotionFact> {
    let mut motions = Vec::new();
    let prefix = VendorPrefix::None;
    let names = block.get(&PropertyId::AnimationName(prefix));
    let durations = block.get(&PropertyId::AnimationDuration(prefix));
    if let (Some((names, _)), Some((durations, _))) = (names, durations) {
        if let (Property::AnimationName(names, _), Property::AnimationDuration(durations, _)) =
            (names.as_ref(), durations.as_ref())
        {
            let easing = block.get(&PropertyId::AnimationTimingFunction(prefix));
            let iterations = block.get(&PropertyId::AnimationIterationCount(prefix));
            let delays = block.get(&PropertyId::AnimationDelay(prefix));
            for ((index, name), duration) in names.iter().enumerate().zip(durations.iter().cycle())
            {
                let Some(name) = animation_name(name) else {
                    continue;
                };
                let ease = match easing.as_ref().map(|(prop, _)| prop.as_ref()) {
                    Some(Property::AnimationTimingFunction(values, _)) => {
                        css_of(&values[index % values.len()])
                    }
                    _ => "ease".to_owned(),
                };
                let iteration = match iterations.as_ref().map(|(prop, _)| prop.as_ref()) {
                    Some(Property::AnimationIterationCount(values, _)) => {
                        iteration_name(&values[index % values.len()])
                    }
                    _ => iteration_name(&AnimationIterationCount::Number(1.0)),
                };
                let delay_ms = match delays.as_ref().map(|(prop, _)| prop.as_ref()) {
                    Some(Property::AnimationDelay(values, _)) => {
                        time_ms(&values[index % values.len()])
                    }
                    _ => 0.0,
                };
                motions.push(MotionFact {
                    name,
                    duration_ms: time_ms(duration),
                    delay_ms,
                    easing: ease,
                    iteration,
                    selector: selector.to_owned(),
                });
            }
        }
    }

    for (property, _) in block.iter() {
        let Property::Unparsed(property) = property else {
            continue;
        };
        if property.property_id.name() != "animation" {
            continue;
        }
        for item in property
            .value
            .0
            .split(|token| matches!(token, TokenOrValue::Token(Token::Comma)))
        {
            let mut fixed = String::new();
            let mut easing = None;
            for token in item {
                match token {
                    TokenOrValue::Var(var)
                        if easing.is_none() && var.name.ident.0.ends_with("-ease") =>
                    {
                        let mut original = String::new();
                        push_token(&mut original, token);
                        easing = Some(original);
                        // Ask lightningcss to parse the remaining shorthand with an easing placeholder.
                        fixed.push_str("cubic-bezier(.13,.27,.59,.91)");
                    }
                    _ => push_token(&mut fixed, token),
                }
            }
            let Some(easing) = easing else { continue };
            if let Ok(Property::Animation(values, _)) = Property::parse_string(
                PropertyId::Animation(prefix),
                &fixed,
                ParserOptions::default(),
            ) {
                for value in values {
                    if let Some(name) = animation_name(&value.name) {
                        motions.push(MotionFact {
                            name,
                            duration_ms: time_ms(&value.duration),
                            delay_ms: time_ms(&value.delay),
                            easing: easing.clone(),
                            iteration: iteration_name(&value.iteration_count),
                            selector: selector.to_owned(),
                        });
                    }
                }
            }
        }
    }
    motions
}
