//! A saved PDF names the pages a study opened and the download that produced the file.
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{action_button, feedback, list_row, ActionKind, Chrome, SPACE_8};

use super::super::super::model::{asset_size, open_link, pdf_action, pdf_can_open, pdf_status_key, PaperLink, PdfAction, PdfDownload};
use super::super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn pdf_download_row(&self, index: usize, title: &str, download: Option<PdfDownload>, busy: bool, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let facts = download.as_ref().filter(|item| item.has_receipt).map(|item| self.pdf_facts(index, item, cx));
        let chrome = Chrome::from_app(cx);
        let unknown = self.bundle.as_ref().is_some_and(|open| open.downloads_error.is_some());
        let status = if unknown { "paper.download.unknown" } else { download.as_ref().map(pdf_status_key).unwrap_or("paper.pdf.checking") };
        let mut trailing = self.t(status).to_string();
        if let Some(item) = download.as_ref().filter(|item| item.page_count > 0) {
            trailing.push_str(" · ");
            trailing.push_str(&self.t("paper.pdf.pages").replace("{n}", &item.page_count.to_string()));
        }
        if let Some(item) = download.as_ref().filter(|item| item.has_receipt) {
            trailing.push_str(" · ");
            trailing.push_str(&self.t("paper.pdf.text_pages").replace("{n}", &item.text_pages.to_string()));
            if let Some(size) = item.size {
                trailing.push_str(" · ");
                trailing.push_str(&asset_size(size));
            }
        }
        let action = download.as_ref().and_then(pdf_action);
        let paper_id = download.as_ref().filter(|item| pdf_can_open(item)).map(|item| item.paper_id.clone());
        let resource_id = download.as_ref().map(|item| item.resource_id.clone());
        let scanned = download.as_ref().is_some_and(|item| item.has_receipt && item.text_pages == 0);
        let warnings = download.as_ref().map(|item| item.warnings.clone()).unwrap_or_default();
        let error = download.as_ref().filter(|item| !item.error.is_empty()).map(|item| item.error.clone());
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-pdf", index), title.to_string(), Some(SharedString::from(trailing)), None, false, None, chrome))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .when_some(paper_id, |el, paper_id| {
                        el.child(action_button(("paper-pdf-open", index), self.t("paper.pdf.open"), ActionKind::Primary, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.open_linked_paper(paper_id.clone(), cx))))
                    })
                    .when_some(action.zip(resource_id), |el, (action, resource_id)| {
                        let operation = if action == PdfAction::Cancel { "cancel" } else { "start" };
                        el.child(
                            action_button(("paper-pdf-action", index), self.t(super::pdf_action_key(action)), ActionKind::Ghost, chrome, cx)
                                .disabled(busy || (operation == "start" && (running || unknown)))
                                .on_click(cx.listener(move |this, _, _, cx| this.operate_pdf(operation, resource_id.clone(), cx))),
                        )
                    }),
            )
            .when_some(error, |el, error| el.child(feedback(("paper-pdf-file-error", index), self.t("paper.pdf.failed"), error, pero_theme::FeedbackKind::Error, chrome)))
            .when(scanned, |el| el.child(feedback(("paper-pdf-scanned", index), self.t("paper.pdf.scanned"), "", pero_theme::FeedbackKind::Warning, chrome)))
            .children(warnings.into_iter().enumerate().map(|(offset, warning)| feedback(("paper-pdf-warning", index * 8 + offset), warning, "", pero_theme::FeedbackKind::Warning, chrome)))
            .when_some(facts, |el, facts| el.child(facts))
            .into_any_element()
    }

    fn pdf_facts(&self, index: usize, download: &PdfDownload, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let open = self.bundle.as_ref().and_then(|bundle| bundle.pdf_facts.as_deref()) == Some(download.resource_id.as_str());
        let id = download.resource_id.clone();
        let mut rows = Vec::new();
        if open {
            let consulted = if download.read_pages.is_empty() {
                self.t("paper.pdf.unread").to_string()
            } else {
                let pages = download.read_pages.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
                self.t("paper.pdf.consulted").replace("{pages}", &pages)
            };
            let retrieved = super::super::pdf_text::local_instant(&download.fetched_at, self.locale == "zh-CN");
            let restored = super::super::pdf_text::local_instant(&download.restored_at, self.locale == "zh-CN");
            rows.push(div().whitespace_normal().text_color(chrome.palette.text_muted).child(consulted).into_any_element());
            if !download.digest.is_empty() {
                rows.push(list_row(("paper-pdf-digest", index), self.t("paper.source.digest"), Some(SharedString::from(download.digest.clone())), None, false, None, chrome).into_any_element());
            }
            for (id, label, url) in [(("paper-pdf-source", index), self.t("paper.pdf.source_page"), download.source_page.as_str()), (("paper-pdf-request", index), self.t("paper.pdf.request"), download.request_url.as_str()), (("paper-pdf-final", index), self.t("paper.pdf.final"), download.final_url.as_str())] {
                let url = url.to_string();
                if url.is_empty() {
                    continue;
                }
                rows.push(
                    list_row(id, label, Some(SharedString::from(url.clone())), None, false, None, chrome)
                        .when(open_link(&url), |row| row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))))
                        .into_any_element(),
                );
            }
            if !retrieved.is_empty() {
                rows.push(list_row(("paper-pdf-retrieved", index), self.t("paper.pdf.retrieved"), Some(SharedString::from(retrieved)), None, false, None, chrome).into_any_element());
            }
            if !restored.is_empty() {
                rows.push(list_row(("paper-pdf-restored", index), self.t("paper.pdf.restored"), Some(SharedString::from(restored)), None, false, None, chrome).into_any_element());
            }
            if !download.restore_url.is_empty() {
                let url = download.restore_url.clone();
                rows.push(
                    list_row(("paper-pdf-restore-url", index), self.t("paper.pdf.restore_url"), Some(SharedString::from(url.clone())), None, false, None, chrome)
                        .when(open_link(&url), |row| row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))))
                        .into_any_element(),
                );
            }
            if !download.version.is_empty() {
                rows.push(list_row(("paper-pdf-version", index), self.t("paper.pdf.version"), Some(SharedString::from(download.version.clone())), None, false, None, chrome).into_any_element());
            }
            if !download.document_id.is_empty() {
                rows.push(list_row(("paper-pdf-document", index), self.t("paper.texfile.pdf_document"), Some(SharedString::from(download.document_id.clone())), None, false, None, chrome).into_any_element());
            }
            let identity = if download.work_identity.is_empty() { self.t("paper.pdf.unresolved").to_string() } else { download.work_identity.clone() };
            rows.push(list_row(("paper-pdf-identity", index), self.t("paper.pdf.identity"), Some(SharedString::from(identity)), None, false, None, chrome).into_any_element());
            rows.push(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.pdf.limits").to_string()).into_any_element());
        }
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button(("paper-pdf-details", index), self.t("paper.pdf.details"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_pdf_facts(id.clone(), cx))),
            )
            .children(rows)
            .into_any_element()
    }

    fn toggle_pdf_facts(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_mut() else { return };
        open.pdf_facts = if open.pdf_facts.as_deref() == Some(id.as_str()) { None } else { Some(id) };
        cx.notify();
    }
}
