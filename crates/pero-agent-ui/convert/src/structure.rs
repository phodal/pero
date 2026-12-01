//! Source structure for porting a preview. IDs are local to their enclosing
//! module or stylesheet, and CSS links describe possible selector matches.

use parcel_selectors::attr::{AttrSelectorOperator, CaseSensitivity};
use serde::{Deserialize, Serialize};

use crate::facts::{CssSheet, JsFile, KeyframeFact};

#[derive(Debug, Clone, Default, Serialize)]
pub struct Structure {
    pub modules: Vec<Module>,
    pub stylesheets: Vec<Stylesheet>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Module {
    pub path: String,
    pub look: String,
    pub elements: Vec<Element>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Element {
    pub id: u32,
    pub end: u32,
    pub tag: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub dynamic_tag: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub props_expression: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Prop>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub style_candidates: Vec<StyleLink>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Prop {
    pub kind: PropKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expression: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<ExpressionPart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_value: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum ExpressionPart {
    Source(String),
    Element(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PropKind {
    Attribute,
    Computed,
    Spread,
    Children,
    Event,
}

#[derive(Debug, Clone, Serialize)]
pub struct StyleLink {
    pub sheet: usize,
    pub rule: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stylesheet {
    pub path: String,
    pub look: String,
    pub origin: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equivalent_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
    pub rules: Vec<StyleRule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keyframes: Vec<KeyframeFact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleRule {
    pub selector: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context: Vec<String>,
    pub declarations: Vec<Declaration>,
    #[serde(skip)]
    pub subjects: Vec<SelectorSubject>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declaration {
    pub property: String,
    pub value: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub important: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyframeStep {
    pub stops: Vec<String>,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectorSubject {
    pub tag: Option<String>,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attributes: Vec<AttributeSelector>,
    pub alternatives: Vec<Vec<SelectorSubject>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeSelector {
    pub name: String,
    pub value: Option<AttributeValue>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct AttributeValue {
    pub operator: AttrSelectorOperator,
    pub case: CaseSensitivity,
    pub expected: String,
}

impl std::fmt::Debug for AttributeValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttributeValue")
            .field("expected", &self.expected)
            .finish()
    }
}

impl SelectorSubject {
    fn has_anchor(&self) -> bool {
        self.tag.is_some()
            || self.id.is_some()
            || !self.classes.is_empty()
            || !self.attributes.is_empty()
            || self.alternatives.iter().flatten().any(Self::has_anchor)
    }

    fn matches(&self, element: &Element) -> bool {
        self.has_anchor() && self.satisfies(element)
    }

    fn satisfies(&self, element: &Element) -> bool {
        self.tag
            .as_ref()
            .is_none_or(|tag| !element.dynamic_tag && element.tag == *tag)
            && self.id.as_ref().is_none_or(|id| {
                element
                    .attribute("id")
                    .is_some_and(|value| value.is_some_and(|value| value == id))
            })
            && self
                .classes
                .iter()
                .all(|class| element.classes.contains(class))
            && self.attributes.iter().all(|attr| {
                element.attribute(&attr.name).is_some_and(|value| {
                    attr.value.as_ref().is_none_or(|attr| {
                        value.is_none_or(|value| {
                            attr.operator.eval_str(value, &attr.expected, attr.case)
                        })
                    })
                })
            })
            && self.alternatives.iter().all(|alternatives| {
                alternatives
                    .iter()
                    .any(|subject| subject.satisfies(element))
            })
    }
}

impl Element {
    /// An explicitly supplied attribute with an optional static value. A spread
    /// may supply it, but cannot anchor a selector to an otherwise unrelated node.
    fn attribute(&self, name: &str) -> Option<Option<&str>> {
        let react_name = match name {
            "class" => "className",
            "for" => "htmlFor",
            _ => name,
        };
        let mut later_spread = false;
        for prop in self.props.iter().rev() {
            if prop.kind == PropKind::Spread {
                later_spread = true;
            }
            if prop.kind == PropKind::Attribute && prop.name.as_deref() == Some(react_name) {
                return Some(if later_spread {
                    None
                } else {
                    prop.static_value.as_deref()
                });
            }
        }
        None
    }
}

impl Structure {
    pub fn assemble(files: &[JsFile], sheets: &[CssSheet]) -> Self {
        let modules = files
            .iter()
            .filter(|file| !file.elements.is_empty())
            .map(|file| {
                let mut elements = file.elements.clone();
                for element in &mut elements {
                    for (sheet, stylesheet) in sheets.iter().enumerate() {
                        if stylesheet.look != file.stat.look {
                            continue;
                        }
                        for (rule, style) in stylesheet.rules.iter().enumerate() {
                            if style
                                .subjects
                                .iter()
                                .any(|subject| subject.matches(element))
                            {
                                element.style_candidates.push(StyleLink { sheet, rule });
                            }
                        }
                    }
                }
                Module {
                    path: file.stat.path.clone(),
                    look: file.stat.look.clone(),
                    elements,
                }
            })
            .collect();
        let stylesheets = sheets
            .iter()
            .map(|sheet| Stylesheet {
                path: sheet.path.clone(),
                look: sheet.look.clone(),
                origin: sheet.origin.clone(),
                equivalent_paths: sheet.equivalent_paths.clone(),
                warnings: sheet.warnings.clone(),
                errors: sheet.errors.clone(),
                rules: sheet.rules.clone(),
                keyframes: sheet.keyframes.clone(),
            })
            .collect();
        Self {
            modules,
            stylesheets,
        }
    }
}
