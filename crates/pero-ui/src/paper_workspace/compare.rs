//! Selected-paper comparison of saved text and PDF readiness.
use super::super::model::{compare_message, compare_selection, comparison, comparison_pdf_note, toggle_selection, CompareDraft, PdfState};
use super::PaperWorkspace;
use gpui_kit::{component::*, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, TYPE_HEADING, action_button, list_surface};

impl EventEmitter<CompareDraft> for PaperWorkspace {}

impl PaperWorkspace {
    pub(super) fn toggle_compare(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected = toggle_selection(&self.selected, &id);
        if self.selected.len() < 2 {
            self.comparing = false;
        }
        cx.notify();
    }

    pub(super) fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selected.clear();
        self.comparing = false;
        cx.notify();
    }

    pub(super) fn compare_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let notice = self
            .discovery_notice
            .filter(|key| *key == "paper.discover.matrix_ready")
            .map(|key| self.t(key).to_string());
        let chrome = Chrome::from_app(cx);
        let compared = comparison(&self.library.papers, &self.selected);
        let busy = self.files.busy;
        let pdf_kind = if compared.pdf_ready { ActionKind::Primary } else { ActionKind::Ghost };
        let text_kind = if !compared.pdf_ready && compared.text_ready { ActionKind::Primary } else { ActionKind::Ghost };
        div()
            .id("paper-compare")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_16))
            .py(chrome.geo(SPACE_12))
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.compare.title")))
            .when_some(notice, |el, notice| {
                el.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(notice))
            })
            .child(
                div()
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(format!("{} {}/{}", self.t("paper.compare.ready"), compared.searchable, compared.rows.len())),
            )
            .child(
                list_surface(chrome)
                    .child(
                        div()
                            .id("paper-compare-head")
                            .flex()
                            .items_center()
                            .gap(chrome.geo(SPACE_8))
                            .px(chrome.geo(SPACE_12))
                            .py(chrome.geo(SPACE_8))
                            .text_size(chrome.text(TYPE_CAPTION))
                            .text_color(chrome.palette.text_muted)
                            .child(div().flex_1().min_w_0().child(self.t("paper.compare.paper")))
                            .child(div().w(px(148.)).child(self.t("paper.compare.saved_text")))
                            .child(div().w(px(168.)).child(self.t("paper.pdf.title"))),
                    )
                    .children(compared.rows.iter().enumerate().map(|(index, row)| {
                        let download = (row.pdf == PdfState::Missing).then(|| {
                            let id = row.id.clone();
                            action_button(("paper-compare-download", index), self.t("paper.files.pdf"), ActionKind::Ghost, chrome, cx)
                                .disabled(busy)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.start_files(id.clone(), false, cx);
                                }))
                                .into_any_element()
                        });
                        div()
                            .id(("paper-compare-row", index))
                            .flex()
                            .items_center()
                            .gap(chrome.geo(SPACE_8))
                            .px(chrome.geo(SPACE_12))
                            .py(chrome.geo(SPACE_8))
                            .child(div().flex_1().min_w_0().whitespace_normal().child(row.title.clone()))
                            .child(div().w(px(148.)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).whitespace_normal().child(self.t(row.text_key)))
                            .child(
                                div()
                                    .w(px(168.))
                                    .flex()
                                    .items_center()
                                    .gap(chrome.geo(SPACE_8))
                                    .child(div().flex_1().min_w_0().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).whitespace_normal().child(self.t(row.pdf.key())))
                                    .children(download),
                            )
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        action_button("paper-compare-pdf", self.t("paper.compare.use_pdf"), pdf_kind, chrome, cx)
                            .disabled(!compared.pdf_ready)
                            .on_click(cx.listener(|this, _, _, cx| this.ask_compare(true, cx))),
                    )
                    .child(
                        action_button("paper-compare-text", self.t("paper.compare.use_text"), text_kind, chrome, cx)
                            .disabled(!compared.text_ready)
                            .on_click(cx.listener(|this, _, _, cx| this.ask_compare(false, cx))),
                    ),
            )
            .child(
                div()
                    .whitespace_normal()
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(self.t(comparison_pdf_note(compared.pdf_ready)).to_string()),
            )
            .when(compared.limited_text, |el| {
                el.child(
                    div()
                        .whitespace_normal()
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .child(self.t("paper.compare.limited").to_string()),
                )
            })
            .into_any_element()
    }

    fn ask_compare(&mut self, full_text: bool, cx: &mut Context<Self>) {
        let compared = comparison(&self.library.papers, &self.selected);
        if (full_text && !compared.pdf_ready) || (!full_text && !compared.text_ready) {
            return;
        }
        let titles = compared.rows.iter().map(|row| row.title.clone()).collect::<Vec<_>>();
        let ids = compared.rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>();
        let Some(selection) = compare_selection(&ids, full_text) else { return; };
        let message = compare_message(self.t("paper.compare.question"), &titles, full_text);
        cx.emit(CompareDraft::library(message, self.object_revision.max(1), Some(selection)));
    }
}
