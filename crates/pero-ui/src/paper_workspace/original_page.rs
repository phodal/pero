//! The reader opens the official https page for this paper.
use gpui_kit::{prelude::*, *};
use pero_theme::{Chrome, list_row};

use super::super::model::{original_page, PaperLink};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn official_url(&self) -> String {
        let Some(reading) = self.reading.as_ref() else { return String::new() };
        let Some(paper) = reading.record.as_ref() else { return String::new() };
        let pdf = reading.pdf.as_ref();
        original_page(&self.html.source_url, &paper.arxiv_url, &paper.full_text_url, &paper.metadata_url, paper.source == "local-pdf", pdf.map(|item| item.original_url.as_str()).unwrap_or(""), pdf.map(|item| item.source_url.as_str()).unwrap_or(""), &paper.url)
    }

    pub(super) fn original_page_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let url = self.official_url();
        if url.is_empty() {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let opened = url.clone();
        Some(
            list_row("paper-reader-original", self.t("paper.source.url"), Some(SharedString::from(url)), None, false, None, chrome)
                .cursor_pointer()
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: opened.clone() })))
                .into_any_element(),
        )
    }
}
