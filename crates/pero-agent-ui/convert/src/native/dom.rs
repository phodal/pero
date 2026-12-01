//! Adapt the resolved preview tree to Lightning CSS's selector matcher.

use std::{collections::BTreeSet, fmt, marker::PhantomData};

use lightningcss::selector::{PseudoClass, PseudoElement};
use lightningcss::values::{
    ident::Ident,
    string::{CSSString, CowArcStr},
};
use parcel_selectors::attr::{AttrSelectorOperation, CaseSensitivity, NamespaceConstraint};
use parcel_selectors::context::MatchingContext;
use parcel_selectors::matching::ElementSelectorFlags;
use parcel_selectors::parser::SelectorImpl;
use parcel_selectors::{Element as SelectorElement, OpaqueElement};

use crate::session::{Element, Node, Scalar};

#[derive(Default)]
pub(super) struct Interaction {
    pub hovered: BTreeSet<String>,
    pub focused: Option<String>,
    pub pressed: Option<String>,
}

pub(super) struct Dom<'a> {
    pub nodes: Vec<DomNode<'a>>,
    pub relational: Vec<BTreeSet<String>>,
    interaction: &'a Interaction,
    dark: bool,
}

pub(super) struct DomNode<'a> {
    pub node: Option<&'a Element>,
    pub parent: Option<usize>,
    pub subtree_end: usize,
    previous: Option<usize>,
    next: Option<usize>,
    svg: bool,
    tag: &'a str,
}

impl<'a> Dom<'a> {
    pub fn new(nodes: &'a [Node], interaction: &'a Interaction, dark: bool) -> Self {
        let mut dom = Self {
            nodes: Vec::new(),
            relational: Vec::new(),
            interaction,
            dark,
        };
        dom.nodes.push(DomNode {
            node: None,
            parent: None,
            subtree_end: 0,
            previous: None,
            next: None,
            svg: false,
            tag: "html",
        });
        dom.nodes.push(DomNode {
            node: None,
            parent: Some(0),
            subtree_end: 0,
            previous: None,
            next: None,
            svg: false,
            tag: "body",
        });
        dom.append(1, nodes);
        dom.nodes[0].subtree_end = dom.nodes.len();
        dom.relational.resize_with(dom.nodes.len(), BTreeSet::new);
        dom
    }

    fn append(&mut self, parent: usize, children: &'a [Node]) {
        let mut previous: Option<usize> = None;
        for child in children {
            let Node::Element(child) = child else {
                continue;
            };
            let index = self.nodes.len();
            self.nodes.push(DomNode {
                node: Some(child),
                parent: Some(parent),
                subtree_end: 0,
                previous,
                next: None,
                svg: child.tag == "svg" || self.nodes[parent].svg,
                tag: &child.tag,
            });
            if let Some(previous) = previous {
                self.nodes[previous].next = Some(index);
            }
            previous = Some(index);
            self.append(index, &child.children);
        }
        self.nodes[parent].subtree_end = self.nodes.len();
    }

    pub fn element<T>(&self, index: usize) -> DomElement<'_, T> {
        DomElement {
            dom: self,
            index,
            selector: PhantomData,
        }
    }
}

pub(super) struct DomElement<'a, T> {
    dom: &'a Dom<'a>,
    index: usize,
    selector: PhantomData<T>,
}

impl<T> Clone for DomElement<'_, T> {
    fn clone(&self) -> Self {
        Self {
            dom: self.dom,
            index: self.index,
            selector: PhantomData,
        }
    }
}

impl<T> fmt::Debug for DomElement<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("DomElement").field(&self.index).finish()
    }
}

impl<T> DomElement<'_, T> {
    fn raw(&self) -> &DomNode<'_> {
        &self.dom.nodes[self.index]
    }

    fn attr(&self, name: &str) -> Option<String> {
        if self.dom.relational[self.index].contains(name) {
            return Some(String::new());
        }
        if self.index == 0 {
            return match name {
                "class" if self.dom.dark => Some("dark".to_owned()),
                "data-theme" => Some(if self.dom.dark { "dark" } else { "light" }.to_owned()),
                _ => None,
            };
        }
        let node = self.raw().node?;
        let attr = match name {
            "class" => "className",
            "for" => "htmlFor",
            _ => name,
        };
        match node.attrs.get(attr)? {
            Scalar::Bool(false) if !name.starts_with("aria-") && !name.starts_with("data-") => None,
            Scalar::Bool(true) if !name.starts_with("aria-") && !name.starts_with("data-") => {
                Some(String::new())
            }
            value => Some(value.text()),
        }
    }

    fn contains(&self, id: Option<&str>) -> bool {
        let Some(id) = id else { return false };
        self.raw().node.is_some_and(|node| {
            id == node.id
                || id
                    .strip_prefix(&node.id)
                    .is_some_and(|suffix| suffix.starts_with('/'))
        })
    }

    fn at(&self, index: Option<usize>) -> Option<Self> {
        index.map(|index| self.dom.element(index))
    }
}

impl<'i, T> SelectorElement<'i> for DomElement<'_, T>
where
    T: SelectorImpl<
            'i,
            Identifier = Ident<'i>,
            BorrowedLocalName = Ident<'i>,
            LocalName = Ident<'i>,
            NamespaceUrl = CowArcStr<'i>,
            BorrowedNamespaceUrl = CowArcStr<'i>,
            AttrValue = CSSString<'i>,
            NonTSPseudoClass = PseudoClass<'i>,
            PseudoElement = PseudoElement<'i>,
        >,
{
    type Impl = T;

    fn opaque(&self) -> OpaqueElement {
        OpaqueElement::new(self.raw())
    }
    fn parent_element(&self) -> Option<Self> {
        self.at(self.raw().parent)
    }
    fn parent_node_is_shadow_root(&self) -> bool {
        false
    }
    fn containing_shadow_host(&self) -> Option<Self> {
        None
    }
    fn is_pseudo_element(&self) -> bool {
        false
    }
    fn prev_sibling_element(&self) -> Option<Self> {
        self.at(self.raw().previous)
    }
    fn next_sibling_element(&self) -> Option<Self> {
        self.at(self.raw().next)
    }
    fn is_html_element_in_html_document(&self) -> bool {
        !self.raw().svg
    }
    fn has_local_name(&self, name: &Ident<'i>) -> bool {
        self.raw().tag == name.0.as_ref()
    }
    fn has_namespace(&self, ns: &CowArcStr<'i>) -> bool {
        ns.as_ref()
            == if self.raw().svg {
                "http://www.w3.org/2000/svg"
            } else {
                "http://www.w3.org/1999/xhtml"
            }
    }
    fn is_same_type(&self, other: &Self) -> bool {
        self.raw().tag == other.raw().tag && self.raw().svg == other.raw().svg
    }
    fn attr_matches(
        &self,
        ns: &NamespaceConstraint<&CowArcStr<'i>>,
        name: &Ident<'i>,
        value: &AttrSelectorOperation<&CSSString<'i>>,
    ) -> bool {
        if matches!(ns, NamespaceConstraint::Specific(namespace) if !namespace.as_ref().is_empty())
        {
            return false;
        }
        self.attr(name.0.as_ref())
            .is_some_and(|attr| value.eval_str(&attr))
    }

    fn match_non_ts_pseudo_class<F>(
        &self,
        class: &PseudoClass<'i>,
        _: &mut MatchingContext<'_, 'i, T>,
        _: &mut F,
    ) -> bool
    where
        F: FnMut(&Self, ElementSelectorFlags),
    {
        let own = self.raw().node.map(|node| node.id.as_str());
        let state = self.dom.interaction;
        match class {
            PseudoClass::Hover => state.hovered.iter().any(|id| self.contains(Some(id))),
            PseudoClass::Active => self.contains(state.pressed.as_deref()),
            PseudoClass::Focus | PseudoClass::FocusVisible => {
                own.is_some() && own == state.focused.as_deref()
            }
            PseudoClass::FocusWithin => self.contains(state.focused.as_deref()),
            PseudoClass::Disabled => self.attr("disabled").is_some(),
            PseudoClass::Enabled => {
                self.attr("disabled").is_none()
                    && matches!(self.raw().tag, "button" | "input" | "select" | "textarea")
            }
            PseudoClass::Checked => {
                self.attr("checked").is_some() || self.attr("selected").is_some()
            }
            PseudoClass::Link | PseudoClass::AnyLink(_) => self.is_link(),
            PseudoClass::Defined => true,
            _ => false,
        }
    }

    fn match_pseudo_element(
        &self,
        _: &PseudoElement<'i>,
        _: &mut MatchingContext<'_, 'i, T>,
    ) -> bool {
        false
    }
    fn is_link(&self) -> bool {
        self.raw().tag == "a" && self.attr("href").is_some()
    }
    fn is_html_slot_element(&self) -> bool {
        false
    }
    fn has_id(&self, id: &Ident<'i>, case: CaseSensitivity) -> bool {
        self.attr("id")
            .is_some_and(|value| case.eq(value.as_bytes(), id.0.as_bytes()))
    }
    fn has_class(&self, name: &Ident<'i>, case: CaseSensitivity) -> bool {
        self.attr("class").is_some_and(|value| {
            value
                .split_ascii_whitespace()
                .any(|class| case.eq(class.as_bytes(), name.0.as_bytes()))
        })
    }
    fn imported_part(&self, _: &Ident<'i>) -> Option<Ident<'i>> {
        None
    }
    fn is_part(&self, _: &Ident<'i>) -> bool {
        false
    }
    fn is_empty(&self) -> bool {
        self.raw().node.is_some_and(|node| node.children.is_empty())
    }
    fn is_root(&self) -> bool {
        self.index == 0
    }
}
