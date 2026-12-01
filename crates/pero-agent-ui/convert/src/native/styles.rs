//! Cascade authored declarations over the resolved element tree.

use std::collections::{BTreeMap, BTreeSet};

use lightningcss::properties::{Property, PropertyId};
use lightningcss::selector::{Combinator, Component, Selector};
use lightningcss::stylesheet::{ParserOptions, StyleSheet};
use lightningcss::traits::Parse;
use lightningcss::values::color::CssColor;
use lightningcss::values::ident::Ident;
use lightningcss::vendor_prefix::VendorPrefix;
use parcel_selectors::OpaqueElement;
use parcel_selectors::context::{MatchingContext, MatchingMode, QuirksMode};
use parcel_selectors::matching::matches_selector;
use static_self::IntoOwned;

use crate::facts::KeyframeFact;
use crate::session::{Node, Scalar};
use crate::structure::{Declaration, Stylesheet};

use super::dom::{Dom, Interaction};

pub(super) type Properties = BTreeMap<String, String>;

pub(super) struct Cascade {
    rules: Vec<Rule>,
    class_rules: BTreeMap<String, Vec<usize>>,
    other_rules: Vec<usize>,
    frames: Vec<Frame>,
    relational: Vec<RelativeMatch>,
}

struct Rule {
    selectors: Vec<Selector<'static>>,
    declarations: Vec<Declaration>,
    conditions: Vec<String>,
    layer: Option<usize>,
}

struct Frame {
    name: String,
    conditions: Vec<String>,
    stops: Vec<(f64, Vec<Declaration>)>,
}

#[derive(Clone, Copy)]
pub(super) struct Environment {
    pub width: f32,
    pub height: f32,
    pub dark: bool,
    pub reduced_motion: bool,
}

impl Cascade {
    pub fn new(sheets: &[Stylesheet], look: &str) -> Self {
        let mut rules = Vec::new();
        let mut frames = Vec::new();
        let mut relational = Vec::new();
        let mut layers = Vec::<String>::new();

        for sheet in sheets.iter().filter(|sheet| sheet.look == look) {
            for rule in &sheet.rules {
                let mut ancestry = String::new();
                let mut layer = None;
                let mut conditions = Vec::new();
                for ctx in &rule.context {
                    if let Some(name) = ctx.strip_prefix("@layer") {
                        let key = name.trim().to_owned();
                        layer = Some(
                            layers
                                .iter()
                                .position(|value| *value == key)
                                .unwrap_or_else(|| {
                                    layers.push(key);
                                    layers.len() - 1
                                }),
                        );
                    } else if ctx.starts_with('@') {
                        conditions.push(ctx.to_owned());
                    } else {
                        ancestry = nest(&ancestry, ctx);
                    }
                }
                let selector = nest(&ancestry, &rule.selector);
                let css = format!("{selector} {{}}");
                let Ok(parsed) = StyleSheet::parse(&css, ParserOptions::default()) else {
                    continue;
                };
                for item in parsed.rules.0 {
                    if let lightningcss::rules::CssRule::Style(parsed) = item {
                        rules.push(Rule {
                            selectors: parsed
                                .selectors
                                .0
                                .into_iter()
                                .map(IntoOwned::into_owned)
                                .filter_map(|mut selector| {
                                    lower_relational(&mut selector, &mut relational)
                                        .then_some(selector)
                                })
                                .collect(),
                            declarations: rule
                                .declarations
                                .iter()
                                .filter(|decl| !unresolved_interpolation(&decl.value))
                                .cloned()
                                .collect(),
                            conditions: conditions.clone(),
                            layer,
                        });
                    }
                }
            }
            frames.extend(sheet.keyframes.iter().map(Frame::from));
        }
        let mut class_rules = BTreeMap::<String, Vec<usize>>::new();
        let mut other_rules = Vec::new();
        for (order, rule) in rules.iter().enumerate() {
            // Only a class required by the selector's subject can prune a match.
            let classes: Option<Vec<_>> = rule
                .selectors
                .iter()
                .map(|selector| {
                    selector.iter().find_map(|component| match component {
                        Component::Class(class) => Some(class.0.as_ref()),
                        _ => None,
                    })
                })
                .collect();
            if let Some(classes) = classes {
                for class in classes {
                    class_rules.entry(class.to_owned()).or_default().push(order);
                }
            } else {
                other_rules.push(order);
            }
        }
        Self {
            rules,
            class_rules,
            other_rules,
            frames,
            relational,
        }
    }

    pub fn compute(
        &self,
        tree: &[Node],
        interaction: &Interaction,
        env: Environment,
    ) -> BTreeMap<String, Properties> {
        let mut dom = Dom::new(tree, interaction, env.dark);
        for relative in &self.relational {
            for anchor in 0..dom.nodes.len() {
                if relative.matches(&dom, anchor) {
                    dom.relational[anchor].insert(relative.attribute.clone());
                }
            }
        }
        let applicable: Vec<_> = self
            .rules
            .iter()
            .map(|rule| env.allows(&rule.conditions))
            .collect();
        let mut output = BTreeMap::new();
        let mut resolved = Vec::<Properties>::new();

        for (index, item) in dom.nodes.iter().enumerate() {
            let mut values = Properties::new();
            if let Some(parent) = item.parent {
                values.extend(
                    resolved[parent]
                        .iter()
                        .filter(|(key, _)| inherits(key))
                        .map(|(key, value)| (key.clone(), value.clone())),
                );
            }
            let mut winners = BTreeMap::new();
            let element = dom.element(index);
            let mut candidates = self.other_rules.clone();
            if let Some(Scalar::Text(classes)) =
                item.node.and_then(|node| node.attrs.get("className"))
            {
                candidates.extend(
                    classes
                        .split_ascii_whitespace()
                        .filter_map(|class| self.class_rules.get(class))
                        .flatten()
                        .copied(),
                );
                candidates.sort_unstable();
                candidates.dedup();
            }
            for order in candidates.into_iter().filter(|&order| applicable[order]) {
                let rule = &self.rules[order];
                let specificity = rule
                    .selectors
                    .iter()
                    .filter(|selector| {
                        let mut ctx = MatchingContext::new(
                            MatchingMode::Normal,
                            None,
                            None,
                            QuirksMode::NoQuirks,
                        );
                        matches_selector(selector, 0, None, &element, &mut ctx, &mut |_, _| {})
                    })
                    .map(Selector::specificity)
                    .max();
                let Some(specificity) = specificity else {
                    continue;
                };
                for decl in &rule.declarations {
                    let layer = match (rule.layer, decl.important) {
                        (Some(layer), false) => layer + 1,
                        (None, false) => usize::MAX,
                        (Some(layer), true) => usize::MAX - layer,
                        (None, true) => 0,
                    };
                    let priority = (decl.important, layer, false, specificity, order);
                    if winners
                        .get(decl.property.as_str())
                        .is_none_or(|(current, _)| priority >= *current)
                    {
                        winners.insert(decl.property.as_str(), (priority, decl.value.clone()));
                    }
                }
            }
            for (key, (_, value)) in &winners {
                values.insert((*key).to_owned(), value.clone());
            }
            if let Some(node) = item.node {
                for (name, value) in &node.style {
                    let name = css_name(name);
                    if !winners
                        .get(name.as_str())
                        .is_some_and(|(priority, _)| priority.0)
                    {
                        let has_units = name_has_units(&name);
                        values.insert(name, css_inline(value, has_units));
                    }
                }
            }
            let inherited = item.parent.map(|parent| &resolved[parent]);
            let raw = values.clone();
            values.retain(|name, value| {
                let next = match value.as_str() {
                    "inherit" => inherited.and_then(|p| p.get(name)).cloned(),
                    "initial" | "revert" | "revert-layer" => None,
                    "unset" if !inherits(name) => None,
                    "unset" => inherited.and_then(|p| p.get(name)).cloned(),
                    _ => resolve_vars(value, &raw, &mut BTreeSet::new()),
                };
                if let Some(next) = next {
                    *value = next;
                    true
                } else {
                    false
                }
            });
            if let Some(node) = item.node {
                output.insert(node.id.clone(), values.clone());
            }
            resolved.push(values);
        }
        output
    }

    pub fn sample(&self, style: &mut Properties, elapsed_ms: f64, env: Environment) {
        if env.reduced_motion {
            return;
        }
        let Some(text) = animation_text(style) else {
            return;
        };
        let animation_name = style.get("animation-name").cloned();
        let Ok(Property::Animation(mut animations, _)) = Property::parse_string(
            PropertyId::Animation(VendorPrefix::None),
            &text,
            ParserOptions::default(),
        ) else {
            return;
        };
        if let [animation] = animations.as_mut_slice() {
            if let Some(name) = animation_name.as_deref().and_then(|name| {
                lightningcss::properties::animation::AnimationName::parse_string(name).ok()
            }) {
                animation.name = name;
            }
        }
        for animation in animations {
            use lightningcss::properties::animation::{
                AnimationIterationCount, AnimationName, AnimationPlayState,
            };
            let name = match &animation.name {
                AnimationName::Ident(name) => name.0.as_ref(),
                AnimationName::String(name) => name.0.as_ref(),
                AnimationName::None => continue,
            };
            let Some(frame) = self
                .frames
                .iter()
                .rev()
                .find(|frame| frame.name == name && env.allows(&frame.conditions))
            else {
                continue;
            };
            let duration = f64::from(animation.duration.to_ms());
            if duration <= 0.0 {
                continue;
            }
            let count = match animation.iteration_count {
                AnimationIterationCount::Infinite => f64::INFINITY,
                AnimationIterationCount::Number(number) => f64::from(number),
            };
            let elapsed_ms = if matches!(animation.play_state, AnimationPlayState::Paused) {
                0.0
            } else {
                elapsed_ms
            };
            let elapsed = (elapsed_ms - f64::from(animation.delay.to_ms())) / duration;
            let Some(fraction) =
                animation_progress(elapsed, count, &animation.fill_mode, &animation.direction)
            else {
                continue;
            };
            frame.apply(style, fraction, &animation.timing_function);
        }
    }
}

pub(super) fn animation_text(style: &Properties) -> Option<String> {
    if let Some(text) = style.get("animation") {
        return Some(text.clone());
    }
    let name = style.get("animation-name")?;
    // A single longhand animation is the common shorthand-equivalent form.
    if name.contains(',') {
        return None;
    }
    let value = |name, default| style.get(name).map(String::as_str).unwrap_or(default);
    Some(format!(
        "{name} {} {} {} {} {} {} {}",
        value("animation-duration", "0s"),
        value("animation-timing-function", "ease"),
        value("animation-delay", "0s"),
        value("animation-iteration-count", "1"),
        value("animation-direction", "normal"),
        value("animation-fill-mode", "none"),
        value("animation-play-state", "running")
    ))
}

fn animation_progress(
    elapsed: f64,
    count: f64,
    fill: &lightningcss::properties::animation::AnimationFillMode,
    direction: &lightningcss::properties::animation::AnimationDirection,
) -> Option<f64> {
    use lightningcss::properties::animation::{AnimationDirection, AnimationFillMode};
    if count <= 0.0 || elapsed.is_nan() {
        return None;
    }
    if elapsed < 0.0 && !matches!(fill, AnimationFillMode::Backwards | AnimationFillMode::Both) {
        return None;
    }
    if elapsed >= count && !matches!(fill, AnimationFillMode::Forwards | AnimationFillMode::Both) {
        return None;
    }
    let progress = elapsed.clamp(0.0, count);
    let (cycle, fraction) = if progress == count && count.fract() == 0.0 {
        (count - 1.0, 1.0)
    } else {
        (progress.floor(), progress.fract())
    };
    let backwards = match direction {
        AnimationDirection::Normal => false,
        AnimationDirection::Reverse => true,
        AnimationDirection::Alternate => cycle % 2.0 == 1.0,
        AnimationDirection::AlternateReverse => cycle % 2.0 == 0.0,
    };
    Some(if backwards { 1.0 - fraction } else { fraction })
}

pub(super) fn sample_web(
    node: &Node,
    all: &mut BTreeMap<String, Properties>,
    now: f64,
    reduced: bool,
) {
    use lightningcss::properties::animation::{AnimationDirection, AnimationFillMode};
    use lightningcss::values::easing::EasingFunction;
    let Node::Element(node) = node else { return };
    if let Some(style) = all.get_mut(&node.id).filter(|_| !reduced) {
        for motion in &node.motion {
            let Some(duration) = motion.duration.filter(|duration| *duration > 0.0) else {
                continue;
            };
            let elapsed = (now - motion.started - motion.delay.unwrap_or(0.0)) / duration;
            let count = match motion.iterations {
                Scalar::Number(count) => count,
                Scalar::Text(ref value) if value == "infinite" => f64::INFINITY,
                _ => 1.0,
            };
            let fill = motion
                .fill
                .as_deref()
                .and_then(|value| AnimationFillMode::parse_string(value).ok())
                .unwrap_or(AnimationFillMode::None);
            let direction = motion
                .direction
                .as_deref()
                .and_then(|value| AnimationDirection::parse_string(value).ok())
                .unwrap_or(AnimationDirection::Normal);
            let Some(fraction) = animation_progress(elapsed, count, &fill, &direction) else {
                continue;
            };
            let easing = motion
                .easing
                .as_deref()
                .and_then(|value| EasingFunction::parse_string(value).ok())
                .unwrap_or(EasingFunction::Linear);
            let frame = Frame {
                name: String::new(),
                conditions: Vec::new(),
                stops: motion
                    .frames
                    .iter()
                    .map(|step| {
                        (
                            step.offset,
                            step.style
                                .iter()
                                .map(|(key, value)| {
                                    let property = css_name(key);
                                    let value = css_inline(value, name_has_units(&property));
                                    Declaration {
                                        property,
                                        value,
                                        important: false,
                                    }
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            };
            frame.apply(style, fraction, &easing);
        }
    }
    for child in &node.children {
        sample_web(child, all, now, reduced);
    }
}

struct RelativeMatch {
    attribute: String,
    selectors: Vec<Selector<'static>>,
}

impl RelativeMatch {
    fn matches(&self, dom: &Dom<'_>, anchor: usize) -> bool {
        self.selectors.iter().any(|selector| {
            let sibling = selector
                .iter_raw_match_order()
                .rev()
                .nth(1)
                .is_some_and(|part| {
                    matches!(
                        part,
                        Component::Combinator(Combinator::NextSibling | Combinator::LaterSibling)
                    )
                });
            let end = if sibling {
                dom.nodes.len()
            } else {
                dom.nodes[anchor].subtree_end
            };
            let scope = OpaqueElement::new(&dom.nodes[anchor]);
            (anchor + 1..end).any(|candidate| {
                let mut context =
                    MatchingContext::new(MatchingMode::Normal, None, None, QuirksMode::NoQuirks);
                context.scope_element = Some(scope);
                matches_selector(
                    selector,
                    0,
                    None,
                    &dom.element(candidate),
                    &mut context,
                    &mut |_, _| {},
                )
            })
        })
    }
}

/// Parcel's generic matcher does not evaluate relative selectors. Compute those
/// matches against the scene once per cascade and use them as attribute tests.
fn lower_relational(selector: &mut Selector<'static>, matches: &mut Vec<RelativeMatch>) -> bool {
    for component in selector.iter_mut_raw_match_order() {
        match component {
            Component::Has(relative) => {
                let mut selectors = Vec::new();
                for selector in relative.iter_mut() {
                    if lower_relational(selector, matches) {
                        selectors.push(selector.clone());
                    }
                }
                if selectors.is_empty() {
                    return false;
                }
                let attribute = format!("data-pero-relative-{}", matches.len());
                let ident = Ident(attribute.clone().into());
                matches.push(RelativeMatch {
                    attribute,
                    selectors,
                });
                *component = Component::AttributeInNoNamespaceExists {
                    local_name: ident.clone(),
                    local_name_lower: ident,
                };
            }
            Component::Is(list)
            | Component::Where(list)
            | Component::Negation(list)
            | Component::Any(_, list) => {
                if !list
                    .iter_mut()
                    .all(|selector| lower_relational(selector, matches))
                {
                    return false;
                }
            }
            Component::Nesting | Component::NthOf(_) => return false,
            _ => {}
        }
    }
    true
}

fn nest(parent: &str, selector: &str) -> String {
    if parent.is_empty() {
        return selector.to_owned();
    }
    if selector.contains('&') {
        selector.replace('&', &format!(":is({parent})"))
    } else {
        format!(":is({parent}) {selector}")
    }
}

impl Environment {
    fn allows(self, conditions: &[String]) -> bool {
        conditions.iter().all(|condition| {
            let Some(query) = condition.strip_prefix("@media ") else {
                return false;
            };
            query.split(',').any(|query| {
                let query = query.trim();
                query.split(" and ").all(|part| {
                    let part = part.trim();
                    if matches!(part, "screen" | "all" | "only screen") {
                        return true;
                    }
                    let part = part.trim_matches(['(', ')']);
                    let Some((feature, value)) = part.split_once(':') else {
                        return self.range(part);
                    };
                    let value = value.trim();
                    match feature.trim() {
                        "prefers-color-scheme" => (value == "dark") == self.dark,
                        "prefers-reduced-motion" => (value == "reduce") == self.reduced_motion,
                        "min-width" => px_value(value).is_some_and(|n| self.width >= n),
                        "max-width" => px_value(value).is_some_and(|n| self.width <= n),
                        "min-height" => px_value(value).is_some_and(|n| self.height >= n),
                        "max-height" => px_value(value).is_some_and(|n| self.height <= n),
                        _ => false,
                    }
                })
            })
        })
    }
}

impl Environment {
    fn range(self, part: &str) -> bool {
        let tokens: Vec<_> = part.split_whitespace().collect();
        let dimension = |name: &str| match name {
            "width" => Some(self.width),
            "height" => Some(self.height),
            _ => px_value(name),
        };
        let compare = |left: &str, op, right: &str| {
            let Some((left, right)) = dimension(left).zip(dimension(right)) else {
                return false;
            };
            match op {
                "<" => left < right,
                "<=" => left <= right,
                ">" => left > right,
                ">=" => left >= right,
                "=" => left == right,
                _ => false,
            }
        };
        match tokens.as_slice() {
            [a, op, b] => compare(a, *op, b),
            [a, op1, b, op2, c] => compare(a, *op1, b) && compare(b, *op2, c),
            _ => false,
        }
    }
}

impl From<&KeyframeFact> for Frame {
    fn from(frame: &KeyframeFact) -> Self {
        let mut stops: Vec<_> = frame
            .steps
            .iter()
            .flat_map(|step| {
                step.stops.iter().filter_map(|stop| {
                    let offset = match stop.as_str() {
                        "from" => 0.0,
                        "to" => 1.0,
                        value => value.strip_suffix('%')?.parse::<f64>().ok()? / 100.0,
                    };
                    Some((offset, step.declarations.clone()))
                })
            })
            .collect();
        stops.sort_by(|left, right| left.0.total_cmp(&right.0));
        Self {
            name: frame.name.clone(),
            conditions: frame.context.clone(),
            stops,
        }
    }
}

impl Frame {
    fn apply(
        &self,
        style: &mut Properties,
        fraction: f64,
        easing: &lightningcss::values::easing::EasingFunction,
    ) {
        let mut values = BTreeMap::<&str, Vec<(f64, &str)>>::new();
        for (offset, declarations) in &self.stops {
            for declaration in declarations {
                values
                    .entry(&declaration.property)
                    .or_default()
                    .push((*offset, &declaration.value));
            }
        }
        for (name, stops) in values {
            let base = style.get(name).map(String::as_str);
            let before = stops
                .iter()
                .rev()
                .find(|stop| stop.0 <= fraction)
                .copied()
                .or_else(|| base.map(|base| (0.0, base)));
            let after = stops
                .iter()
                .find(|stop| stop.0 >= fraction)
                .copied()
                .or_else(|| base.map(|base| (1.0, base)));
            if let (Some((a, left)), Some((b, right))) = (before, after) {
                let t = if a == b {
                    0.0
                } else {
                    ease(easing, (fraction - a) / (b - a))
                };
                let interpolated = interpolate(name, left, right, t);
                style.insert(name.to_owned(), interpolated);
            }
        }
    }
}

pub(super) fn interpolate(name: &str, left: &str, right: &str, t: f64) -> String {
    if let Some(value) = super::translation::interpolate(name, left, right, t) {
        return value;
    }
    for unit in ["px", "%", "deg", ""] {
        if let (Some(l), Some(r)) = (left.strip_suffix(unit), right.strip_suffix(unit)) {
            if let (Ok(l), Ok(r)) = (l.parse::<f64>(), r.parse::<f64>()) {
                return format!("{}{unit}", l + (r - l) * t);
            }
        }
    }
    if let (Some(left), Some(right)) = (color(left), color(right)) {
        let channel = |shift| {
            let l = f64::from((left >> shift) & 255u32);
            let r = f64::from((right >> shift) & 255u32);
            (l + (r - l) * t).round().clamp(0.0, 255.0) as u32
        };
        let color = (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0);
        return format!("#{color:08x}");
    }
    if t < 0.5 {
        left.to_owned()
    } else {
        right.to_owned()
    }
}

pub(super) fn ease(easing: &lightningcss::values::easing::EasingFunction, x: f64) -> f64 {
    use lightningcss::values::easing::EasingFunction::*;
    let (x1, y1, x2, y2) = match *easing {
        Ease => (0.25, 0.1, 0.25, 1.0),
        EaseIn => (0.42, 0.0, 1.0, 1.0),
        EaseOut => (0.0, 0.0, 0.58, 1.0),
        EaseInOut => (0.42, 0.0, 0.58, 1.0),
        CubicBezier { x1, y1, x2, y2 } => {
            (f64::from(x1), f64::from(y1), f64::from(x2), f64::from(y2))
        }
        _ => return x,
    };
    let cubic = |p, q, t: f64| {
        3.0 * (1.0 - t).powi(2) * t * p + 3.0 * (1.0 - t) * t.powi(2) * q + t.powi(3)
    };
    let mut range = (0.0, 1.0);
    for _ in 0..12 {
        let t = (range.0 + range.1) / 2.0;
        if cubic(x1, x2, t) < x {
            range.0 = t;
        } else {
            range.1 = t;
        }
    }
    cubic(y1, y2, (range.0 + range.1) / 2.0)
}

fn inherits(name: &str) -> bool {
    name.starts_with("--")
        || matches!(
            name,
            "color"
                | "font"
                | "font-size"
                | "font-weight"
                | "font-family"
                | "font-style"
                | "line-height"
                | "text-align"
                | "white-space"
                | "overflow-wrap"
                | "pointer-events"
                | "visibility"
                | "cursor"
                | "fill"
                | "stroke"
                | "stroke-width"
        )
}

fn resolve_vars(raw: &str, source: &Properties, active: &mut BTreeSet<String>) -> Option<String> {
    let Some(start) = raw.find("var(") else {
        return Some(raw.to_owned());
    };
    let tail = &raw[start + 4..];
    let mut depth = 0;
    let mut comma = None;
    let mut end = None;
    for (index, char) in tail.char_indices() {
        match char {
            '(' => depth += 1,
            ')' if depth == 0 => {
                end = Some(index);
                break;
            }
            ')' => depth -= 1,
            ',' if depth == 0 && comma.is_none() => comma = Some(index),
            _ => {}
        }
    }
    let end = end?;
    let key = tail[..comma.unwrap_or(end)].trim();
    let value = if active.insert(key.to_owned()) {
        let result = source
            .get(key)
            .and_then(|value| resolve_vars(value, source, active));
        active.remove(key);
        result
    } else {
        None
    };
    let value = value
        .or_else(|| comma.and_then(|at| resolve_vars(tail[at + 1..end].trim(), source, active)))?;
    Some(format!(
        "{}{}{}",
        &raw[..start],
        value,
        resolve_vars(&tail[end + 1..], source, active)?
    ))
}

fn css_name(name: &str) -> String {
    if name.starts_with("--") {
        return name.to_owned();
    }
    let mut value = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() {
            value.push('-');
            value.push(c.to_ascii_lowercase());
        } else {
            value.push(c);
        }
    }
    value
}

fn css_inline(value: &Scalar, has_units: bool) -> String {
    if let Scalar::Number(value) = value {
        if has_units && *value != 0.0 {
            return format!("{value}px");
        }
    }
    value.text()
}

fn name_has_units(name: &str) -> bool {
    !name.starts_with("--")
        && !matches!(
            name,
            "opacity"
                | "z-index"
                | "flex"
                | "flex-grow"
                | "flex-shrink"
                | "line-height"
                | "font-weight"
                | "order"
                | "stroke-opacity"
                | "fill-opacity"
                | "scale"
                | "aspect-ratio"
        )
}

fn unresolved_interpolation(value: &str) -> bool {
    let mut quote = None;
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                chars.next();
            }
            '\'' | '"' if quote == Some(ch) => quote = None,
            '\'' | '"' if quote.is_none() => quote = Some(ch),
            '$' if quote.is_none() => {
                while chars.peek().is_some_and(|ch| ch.is_whitespace()) {
                    chars.next();
                }
                if chars.peek() == Some(&'{') {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

pub(super) fn px_value(value: &str) -> Option<f32> {
    let value = value.trim();
    if let Some(rem) = value.strip_suffix("rem") {
        return rem.parse::<f32>().ok().map(|number| number * 16.0);
    }
    if let Ok(number) = value.parse::<f32>() {
        return number.is_finite().then_some(number);
    }
    let length = lightningcss::values::length::Length::parse_string(value).ok()?;
    length.to_px().filter(|value| value.is_finite())
}

pub(super) fn color(value: &str) -> Option<u32> {
    let CssColor::RGBA(c) = CssColor::parse_string(value).ok()?.to_rgb().ok()? else {
        return None;
    };
    Some(u32::from_be_bytes([c.red, c.green, c.blue, c.alpha]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_ancestry_and_resolves_cascade_and_animation() {
        let sheet = crate::css::parse_stylesheet(
            "clean",
            "fixture",
            "fixture.css",
            r#"
            @layer defaults { .item { color: red !important; } }
            .item { color: green !important; width: 10px; }
            :root { --space: 18px; --space: $ { lost } px; }
            .card > .item:hover, button[data-selected] { width: var(--space); }
            .card:has(> .item) { padding: 6px; }
            @media (min-width: 30px) { .item { animation: pulse 100ms linear both; } }
            @keyframes pulse { from { opacity: 0.2; } to { opacity: 0.8; } }
        "#,
        );
        let structure = crate::structure::Structure::assemble(&[], &[sheet]);
        let cascade = Cascade::new(&structure.stylesheets, "clean");
        let node = |id: &str, tag: &str, class: &str| crate::session::Element {
            id: id.to_owned(),
            tag: tag.to_owned(),
            attrs: [("className".to_owned(), Scalar::Text(class.to_owned()))].into(),
            style: BTreeMap::new(),
            events: Vec::new(),
            children: Vec::new(),
            motion: Vec::new(),
        };
        let mut item = node("root/child", "button", "item");
        item.style
            .insert("color".to_owned(), Scalar::Text("blue".to_owned()));
        let mut card = node("root", "div", "card");
        card.children.push(Node::Element(Box::new(item)));
        let tree = [Node::Element(Box::new(card))];
        let env = Environment {
            width: 300.,
            height: 200.,
            dark: false,
            reduced_motion: false,
        };
        let mut computed = cascade.compute(
            &tree,
            &Interaction {
                hovered: ["root/child".to_owned()].into(),
                ..Default::default()
            },
            env,
        );
        assert_eq!(computed["root"]["padding"], "6px");
        let style = computed.get_mut("root/child").unwrap();
        assert_eq!(color(&style["color"]), color("red"));
        assert_eq!(style["width"], "18px");
        assert_eq!(px_value("calc(4 * 48px)"), Some(192.));
        cascade.sample(style, 50., env);
        assert!((style["opacity"].parse::<f64>().unwrap() - 0.5).abs() < 1e-6);
    }
}
