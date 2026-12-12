//! Source details kept with a research resource.
use super::super::model::{asset_size, open_link, BundleResource, PaperLink, ResourceFact};
use super::PaperWorkspace;
use gpui_kit::{prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, action_button, list_row};

impl PaperWorkspace {
    pub(super) fn toggle_resource_details(&mut self, id: String, bundle: bool, cx: &mut Context<Self>) {
        let details = if bundle { self.bundle.as_mut().map(|open| &mut open.details) } else { Some(&mut self.link.details) };
        let Some(details) = details else {
            return;
        };
        if let Some(index) = details.iter().position(|saved| saved == &id) {
            details.remove(index);
        } else if details.len() < 32 {
            details.push(id);
        }
        cx.notify();
    }

    pub(super) fn resource_facts(&self, slot: usize, fact: &ResourceFact, heading: Option<(String, String)>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let license = if fact.license.is_empty() { self.t("paper.resource.license").to_string() } else { fact.license.clone() };
        let size = fact.size.map(asset_size).unwrap_or_else(|| self.t("paper.resource.size").to_string());
        let revision = if fact.revision.is_empty() { self.t("paper.resource.missing").to_string() } else { fact.revision.clone() };
        let authors = fact.authors.join(", ");
        let mut evidence = Vec::new();
        for (index, item) in fact.evidence.iter().enumerate() {
            let mut label = if item.label.is_empty() { item.url.clone() } else { item.label.clone() };
            if let Some(position) = item.position {
                label.push(' ');
                label.push_str(&self.t("paper.resource.position").replace("{n}", &position.to_string()));
            }
            let url = if open_link(&item.url) { item.url.clone() } else { item.href.clone() };
            evidence.push(if open_link(&url) {
                action_button(("paper-resource-evidence", slot * 16 + index), label, ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() })))
                    .into_any_element()
            } else {
                div().text_color(chrome.palette.text_muted).child(label).into_any_element()
            });
            if !item.href.is_empty() && item.href != item.url {
                let href = item.href.clone();
                evidence.push(
                    list_row(("paper-resource-href", slot * 16 + index), self.t("paper.resource.url"), Some(href.clone().into()), None, false, None, chrome)
                        .when(open_link(&href), |row| row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: href.clone() }))))
                        .into_any_element(),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_8))
            .when_some(heading, |el, (title, kind)| el.child(list_row(("paper-resource-member", slot), title, Some(kind.into()), None, false, None, chrome)))
            .when(!fact.identity.is_empty(), |el| el.child(list_row(("paper-resource-identity", slot), self.t("paper.resource.identity"), Some(fact.identity.clone().into()), None, false, None, chrome)))
            .when(!fact.original_url.is_empty(), |el| {
                let url = fact.original_url.clone();
                el.child(list_row(("paper-resource-url", slot), self.t("paper.resource.url"), Some(url.clone().into()), None, false, None, chrome).when(open_link(&url), |row| {
                    row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() })))
                }))
            })
            .child(list_row(("paper-resource-revision", slot), self.t("paper.resource.revision"), Some(revision.into()), None, false, None, chrome))
            .when(!fact.observed_at.is_empty(), |el| el.child(list_row(("paper-resource-inspected", slot), self.t("paper.resource.inspected"), Some(fact.observed_at.clone().into()), None, false, None, chrome)))
            .child(list_row(("paper-resource-license", slot), self.t("paper.resource.license_size"), Some(format!("{license} / {size}").into()), None, false, None, chrome))
            .when(!fact.relation.is_empty(), |el| el.child(list_row(("paper-resource-relation", slot), self.t(fact.relation), (!fact.confidence.is_empty()).then(|| self.t(fact.confidence).into()), None, false, None, chrome)))
            .when(!authors.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).whitespace_normal().child(authors)))
            .when(!evidence.is_empty(), |el| el.child(div().flex().flex_col().gap(chrome.geo(SPACE_8)).children(evidence)))
            .when(!fact.excerpt.is_empty(), |el| el.child(div().whitespace_normal().child(fact.excerpt.clone())))
            .into_any_element()
    }

    pub(super) fn resource_trailing(&self, resource: &BundleResource) -> String {
        let mut parts = Vec::new();
        if !resource.kind_key.is_empty() {
            parts.push(self.t(resource.kind_key).to_string());
        }
        parts.push(self.t(if resource.paper_id.is_empty() { "paper.bundle.link" } else { "paper.bundle.saved" }).to_string());
        if !resource.revision.is_empty() {
            parts.push(resource.revision.clone());
        }
        if !resource.url.is_empty() {
            parts.push(resource.url.clone());
        }
        parts.join(" · ")
    }
}
