//! Selected-paper comparison of saved text and PDF readiness.
use super::super::model::{compare_message, compare_selection, comparison, toggle_selection, CompareDraft};
use super::PaperWorkspace;
use gpui_kit::{component::*, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, action_button, list_row, list_surface};

impl EventEmitter<CompareDraft> for PaperWorkspace {}

impl PaperWorkspace {
    pub(super) fn toggle_compare(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected = toggle_selection(&self.selected, &id);
        if self.selected.len() < 2 {
            self.comparing = false;
        }
        cx.notify();
    }

    pub(super) fn compare_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let compared = comparison(&self.library.papers, &self.selected);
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
            .child(
                div()
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(format!("{} / {}", compared.searchable, compared.rows.len())),
            )
            .child(list_surface(chrome).children(compared.rows.iter().enumerate().map(|(index, row)| {
                let trailing = format!("{} · {}", self.t(row.text_key), self.t(row.pdf.key()));
                list_row(("paper-compare-row", index), row.title.clone(), Some(SharedString::from(trailing)), None, false, None, chrome)
            })))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        action_button("paper-compare-pdf", self.t("paper.compare.use_pdf"), ActionKind::Primary, chrome, cx)
                            .disabled(!compared.pdf_ready)
                            .on_click(cx.listener(|this, _, _, cx| this.ask_compare(true, cx))),
                    )
                    .child(
                        action_button("paper-compare-text", self.t("paper.compare.use_text"), ActionKind::Ghost, chrome, cx)
                            .disabled(!compared.text_ready)
                            .on_click(cx.listener(|this, _, _, cx| this.ask_compare(false, cx))),
                    ),
            )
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
        cx.emit(CompareDraft { message, revision: self.object_revision.max(1), selection: Some(selection) });
    }
}
