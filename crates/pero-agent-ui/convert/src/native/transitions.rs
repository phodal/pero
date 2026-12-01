use std::collections::BTreeMap;

use lightningcss::{
    properties::{Property, PropertyId},
    stylesheet::ParserOptions,
    values::easing::EasingFunction,
    vendor_prefix::VendorPrefix,
};

use super::styles::{Properties, ease, interpolate};

pub(super) struct Transitions {
    previous: Properties,
    active: BTreeMap<String, Transition>,
}

struct Transition {
    from: String,
    to: String,
    start: f64,
    duration: f64,
    easing: EasingFunction,
}

impl Transition {
    fn value(&self, name: &str, time: f64) -> String {
        let progress = ((time - self.start) / self.duration).clamp(0.0, 1.0);
        interpolate(name, &self.from, &self.to, ease(&self.easing, progress))
    }
}

impl Transitions {
    pub fn new(previous: Properties) -> Self {
        Self {
            previous,
            active: BTreeMap::new(),
        }
    }

    pub fn sample(&mut self, target: &mut Properties, time: f64, reduced: bool) {
        if reduced {
            self.active.clear();
            self.previous.clone_from(target);
            return;
        }
        if self.previous != *target {
            let specs = target
                .get("transition")
                .and_then(|value| {
                    let Property::Transition(specs, _) = Property::parse_string(
                        PropertyId::Transition(VendorPrefix::None),
                        value,
                        ParserOptions::default(),
                    )
                    .ok()?
                    else {
                        return None;
                    };
                    Some(specs)
                })
                .unwrap_or_default();
            let spec_for = |name: &str| {
                specs.iter().rfind(|spec| {
                    matches!(spec.property.name().as_ref(), "all") || spec.property.name() == name
                })
            };
            self.active.retain(|name, _| spec_for(name).is_some());
            let changed = target
                .iter()
                .filter(|(name, value)| self.previous.get(*name) != Some(*value))
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .chain(
                    self.previous
                        .keys()
                        .filter(|name| !target.contains_key(*name))
                        .filter_map(|name| default_value(name).map(|value| (name.as_str(), value))),
                );
            for (name, to) in changed {
                let Some(spec) = spec_for(name).filter(|spec| spec.duration.to_ms() > 0.0) else {
                    self.active.remove(name);
                    continue;
                };
                let from = self
                    .active
                    .get(name)
                    .map(|running| running.value(name, time))
                    .or_else(|| self.previous.get(name).cloned())
                    .or_else(|| default_value(name).map(str::to_owned));
                if let Some(from) = from {
                    self.active.insert(
                        name.to_owned(),
                        Transition {
                            from,
                            to: to.to_owned(),
                            start: time + f64::from(spec.delay.to_ms()),
                            duration: f64::from(spec.duration.to_ms()),
                            easing: spec.timing_function.clone(),
                        },
                    );
                }
            }
            self.previous.clone_from(target);
        }
        self.active.retain(|name, running| {
            let active = time < running.start + running.duration;
            if active {
                target.insert(name.clone(), running.value(name, time));
            }
            active
        });
    }
}

fn default_value(name: &str) -> Option<&'static str> {
    match name {
        "opacity" => Some("1"),
        "transform" | "translate" => Some("none"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transition_finishes_while_other_properties_change_each_frame() {
        let style = |left: &str, opacity: Option<&str>| {
            let mut values = BTreeMap::from([
                ("left".to_owned(), left.to_owned()),
                ("transition".to_owned(), "opacity 180ms linear".to_owned()),
            ]);
            if let Some(opacity) = opacity {
                values.insert("opacity".to_owned(), opacity.to_owned());
            }
            values
        };
        let mut transitions = Transitions::new(style("0px", None));
        for (time, left, target, expected) in [
            (0., "1px", Some("0"), Some("1")),
            (90., "30px", Some("0"), Some("0.5")),
            (180., "60px", Some("0"), Some("0")),
            (190., "61px", None, Some("0")),
            (280., "90px", None, Some("0.5")),
            (370., "120px", None, None),
        ] {
            let mut values = style(left, target);
            transitions.sample(&mut values, time, false);
            assert_eq!(values.get("opacity").map(String::as_str), expected);
            assert_eq!(values["left"], left);
        }
    }
}
