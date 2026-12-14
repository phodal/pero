//! A saved GitHub reference asks the host to prepare a clone. Nothing is cloned here.
use super::super::app_object::{clone_message, clone_request_object, clone_selection, github_code};
use super::super::model::{BundleResource, CompareDraft};
use super::PaperWorkspace;
use gpui_kit::{prelude::*, *};
use pero_theme::{action_button, ActionKind, Chrome, SPACE_8};

impl PaperWorkspace {
    pub(super) fn clone_objects(&self) -> Vec<serde_json::Value> {
        let Some(open) = &self.bundle else { return Vec::new() };
        let Some(detail) = open.detail.as_ref() else { return Vec::new() };
        let revision = open.clone_revision.max(1);
        detail.resources.iter().filter_map(|resource| clone_request_object(&detail.id, &detail.seed_url, resource, revision)).collect()
    }

    pub(super) fn clone_offer(&self, index: usize, resource: &BundleResource, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !github_code(resource.kind_key, &resource.fact.identity) {
            return None;
        }
        let Some(open) = self.bundle.as_ref() else { return None };
        let Some(detail) = open.detail.as_ref() else { return None };
        let revision = open.clone_revision.max(1);
        let ready = open.clone_ready.iter().any(|id| id == &resource.id);
        let bundle_id = detail.id.clone();
        let resource_id = resource.id.clone();
        let unconfirmed = resource.revision.is_empty();
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(action_button(("paper-clone", index), self.t("paper.clone.action"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                    this.prepare_clone(bundle_id.clone(), resource_id.clone(), revision, cx);
                })))
                .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.clone.note").to_string()))
                .when(unconfirmed, |row| row.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.clone.unconfirmed").to_string())))
                .when(ready, |row| row.child(div().whitespace_normal().child(self.t("paper.clone.prepared").to_string())))
                .into_any_element(),
        )
    }

    fn prepare_clone(&mut self, bundle_id: String, resource_id: String, revision: u64, cx: &mut Context<Self>) {
        let Some(selection) = clone_selection(&bundle_id, &resource_id) else { return };
        let current = self.bundle.as_ref().is_some_and(|open| open.clone_revision.max(1) == revision && open.detail.as_ref().is_some_and(|detail| detail.id == bundle_id && detail.resources.iter().any(|resource| resource.id == resource_id && github_code(resource.kind_key, &resource.fact.identity))));
        if !current { return; }
        if let Some(open) = self.bundle.as_mut() {
            if !open.clone_ready.iter().any(|id| id == &resource_id) {
                open.clone_ready.push(resource_id.clone());
            }
        }
        cx.emit(CompareDraft { message: clone_message().to_string(), revision, selection: Some(selection), object_id: format!("research-code-{resource_id}") });
        cx.notify();
    }
}
