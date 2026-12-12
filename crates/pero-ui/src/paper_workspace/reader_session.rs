//! App-local reading position. It is not an annotation or a document identity.
use gpui_kit::Context;

use super::super::html_place::reading_offset;
use super::super::model::ReadingView;
use super::super::reader_place::{recall_place, remember_places};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn remember_place(&self) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview || matches!(reading.view, Some(ReadingView::Tex | ReadingView::Source)) {
            return;
        }
        let Some(pdf) = reading.pdf.as_ref() else { return };
        let text = matches!(reading.view, Some(ReadingView::Text));
        let page = reading.pdf_page;
        let selection = reading.focus_span.filter(|span| span.0 == page && span.2 > span.1).map(|span| (span.1, span.2));
        let page_text_len = pdf.pages.iter().find(|item| item.number == page).map(|item| item.text.chars().count()).unwrap_or(0);
        let Some(bytes) = remember_places(&stored_places(), &pdf.id, &pdf.file_digest, page, reading.pdf_zoom, text, u32::try_from(pdf.pages.len()).unwrap_or(0), selection, page_text_len, None) else { return };
        keep_places(&bytes);
    }

    pub(super) fn clear_pdf_selection(&mut self, cx: &mut Context<Self>) {
        if let Some(reading) = self.reading.as_mut() {
            reading.focus_span = None;
            reading.focus_regions.clear();
        }
        self.clear_page_marks();
        self.remember_place();
        cx.notify();
    }

    pub(super) fn restore_place(&mut self) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview || reading.view.is_some() || reading.passage.is_some() || reading.focus_span.is_some() || reading.focus_quote.as_ref().is_some_and(|quote| !quote.is_empty()) {
            return;
        }
        let Some(pdf) = reading.pdf.as_ref() else { return };
        let Some(place) = recall_place(&stored_places(), &pdf.id, &pdf.file_digest, u32::try_from(pdf.pages.len()).unwrap_or(0)) else { return };
        let page_text_len = pdf.pages.iter().find(|item| item.number == place.page).map(|item| item.text.chars().count()).unwrap_or(0);
        let selection = place.selection.and_then(|(start, end)| super::super::reader_place::kept_span(start, end, page_text_len));
        let Some(reading) = self.reading.as_mut() else { return };
        reading.pdf_page = place.page;
        reading.pdf_zoom = place.zoom;
        reading.view = Some(if place.text { ReadingView::Text } else { ReadingView::Pdf });
        if let Some((start, end)) = selection {
            reading.focus_span = Some((place.page, start, end));
        }
        if !place.text && place.x > 0 {
            self.page_image.restore_x = Some(place.x);
        }
    }

    pub(super) fn note_pdf_scroll(&self) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview || matches!(reading.view, Some(ReadingView::Text | ReadingView::Source)) || self.page_image.restore_x.is_some() {
            return;
        }
        let Some(pdf) = reading.pdf.as_ref() else { return };
        let Some(x) = reading_offset(f32::from(self.page_image.scroll.offset().x)) else { return };
        let text = false;
        let page = reading.pdf_page;
        let selection = reading.focus_span.filter(|span| span.0 == page && span.2 > span.1).map(|span| (span.1, span.2));
        let page_text_len = pdf.pages.iter().find(|item| item.number == page).map(|item| item.text.chars().count()).unwrap_or(0);
        let Some(bytes) = remember_places(&stored_places(), &pdf.id, &pdf.file_digest, page, reading.pdf_zoom, text, u32::try_from(pdf.pages.len()).unwrap_or(0), selection, page_text_len, Some(x)) else { return };
        keep_places(&bytes);
    }

    pub(super) fn restore_pdf_scroll(&mut self, window: &mut gpui_kit::Window) {
        let Some(x) = self.page_image.restore_x else { return };
        if !self.page_image.ready() {
            return;
        }
        self.page_image.restore_x = None;
        if x <= 0 {
            return;
        }
        let scroll = self.page_image.scroll.clone();
        window.on_next_frame(move |window, _| {
            window.on_next_frame(move |_, _| {
                let across = gpui_kit::px(x as f32);
                let max = scroll.max_offset().x;
                let next = if across > max { max } else { across };
                scroll.set_offset(gpui_kit::point(-next, gpui_kit::px(0.)));
            });
        });
    }
}

fn stored_places() -> Vec<u8> {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-reader.json")) else {
        return Vec::new();
    };
    std::fs::read(path).unwrap_or_default()
}

fn keep_places(bytes: &[u8]) {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-reader.json")) else {
        return;
    };
    let _ = std::fs::write(path, bytes);
}
