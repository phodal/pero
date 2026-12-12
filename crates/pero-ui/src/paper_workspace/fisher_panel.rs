//! Select the pinned Fisher Table III cell and read its saved attempts.
use super::super::fisher::{fisher_pdf, fisher_select_request, fisher_source_note, fisher_status_request, parse_fisher_selection, parse_fisher_status, FisherStatus};
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, TYPE_CAPTION, action_button, empty_state, feedback, list_row, list_surface};

impl PaperWorkspace {
    pub(super) fn fisher_document(&self, digest: &str) -> bool {
        !self.reading.as_ref().is_some_and(|reading| reading.tex_preview) && fisher_pdf(digest)
    }

    pub(super) fn note_fisher(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.reading.as_ref().and_then(|reading| reading.pdf.as_ref()).and_then(|pdf| {
            fisher_pdf(&pdf.file_digest).then(|| pdf.notes.iter().find(|note| fisher_source_note(note)).map(|note| note.id.clone())).flatten()
        }) else {
            return;
        };
        if self.fisher_annotation.as_deref() == Some(id.as_str()) && (self.fisher_status.is_some() || self.fisher_busy) {
            return;
        }
        self.fisher_annotation = Some(id.clone());
        self.load_fisher_status(id, cx);
    }

    pub(super) fn fisher_select_button(&self, document_id: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        action_button("paper-fisher-select", self.t("paper.fisher.select"), ActionKind::Ghost, chrome, cx)
            .disabled(self.fisher_busy)
            .on_click(cx.listener(move |this, _, _, cx| this.select_fisher(document_id.clone(), cx)))
            .into_any_element()
    }

    pub(super) fn select_fisher(&mut self, document_id: String, cx: &mut Context<Self>) {
        if self.fisher_busy {
            return;
        }
        let Some(body) = fisher_select_request(&document_id) else { return };
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/fisher/step", body).map_err(|error| error.to_string())?;
                parse_fisher_selection(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.fisher_busy = false;
                match loaded {
                    Ok(selection) => {
                        this.fisher_annotation = None;
                        this.fisher_status = None;
                        this.fisher_error = None;
                        this.show_pdf_page(selection.page, cx);
                        if let Some(reading) = this.reading.as_ref() {
                            let (id, generation) = (reading.id.clone(), reading.generation);
                            this.load_pdf(id, generation, cx);
                        }
                    }
                    Err(error) => {
                        this.fisher_error = Some(error);
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn load_fisher_status(&mut self, annotation_id: String, cx: &mut Context<Self>) {
        let Some(body) = fisher_status_request(&annotation_id) else { return };
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/fisher/step", body).map_err(|error| error.to_string())?;
                parse_fisher_status(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.fisher_annotation.as_deref() != Some(annotation_id.as_str()) {
                    return;
                }
                this.fisher_busy = false;
                match loaded {
                    Ok(status) => {
                        this.fisher_status = Some(status);
                        this.fisher_error = None;
                    }
                    Err(error) => this.fisher_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    pub(super) fn fisher_status_panel(&self, digest: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.fisher_document(digest) || (self.fisher_annotation.is_none() && self.fisher_error.is_none()) {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let refresh = self.fisher_annotation.clone().map(|id| {
            action_button("paper-fisher-refresh", self.t("paper.refresh"), ActionKind::Ghost, chrome, cx)
                .disabled(self.fisher_busy)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let annotation = id.clone();
                    this.fisher_status = None;
                    this.load_fisher_status(annotation, cx);
                }))
                .into_any_element()
        });
        let status = self.fisher_status.clone();
        let scope = status.as_ref().map(|status| status.scope.clone()).filter(|scope| !scope.is_empty()).unwrap_or_else(|| self.t("paper.fisher.scope").to_string());
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(div().child(self.t("paper.fisher.title").to_string()))
                .child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(scope))
                .when_some(self.fisher_error.clone(), |row, error| row.child(feedback("paper-fisher-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)))
                .when_some(refresh, |row, button| row.child(button))
                .child(self.fisher_items(status.as_ref(), chrome))
                .into_any_element(),
        )
    }

    fn fisher_items(&self, status: Option<&FisherStatus>, chrome: Chrome) -> AnyElement {
        let Some(status) = status else {
            return div().into_any_element();
        };
        if status.items.is_empty() {
            return empty_state(self.t("paper.fisher.empty"), None, chrome).into_any_element();
        }
        list_surface(chrome)
            .children(status.items.iter().enumerate().flat_map(|(index, item)| {
                let mut rows = vec![list_row(("paper-fisher-item", index), item.comparison.clone(), None, None, false, None, chrome).into_any_element()];
                rows.extend(item.attempts.iter().enumerate().map(|(attempt_index, attempt)| {
                    let mut trailing = attempt.verdict.clone();
                    for (label, value) in [(self.t("paper.fisher.reported"), &attempt.reported), (self.t("paper.fisher.actual"), &attempt.actual), (self.t("paper.fisher.difference"), &attempt.difference)] {
                        if value.is_empty() {
                            continue;
                        }
                        if !trailing.is_empty() {
                            trailing.push_str(" · ");
                        }
                        trailing.push_str(label);
                        trailing.push(' ');
                        trailing.push_str(value);
                    }
                    list_row(("paper-fisher-attempt", index * 16 + attempt_index), attempt.status.clone(), (!trailing.is_empty()).then(|| SharedString::from(trailing)), None, false, None, chrome).into_any_element()
                }));
                rows
            }))
            .into_any_element()
    }
}
