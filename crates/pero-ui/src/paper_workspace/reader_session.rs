//! App-local reading position. It is not an annotation or a document identity.
use gpui_kit::Context;

use super::super::html_place::reading_offset;
use super::super::model::ReadingView;
use super::super::reader_place::{recall_place, remember_places};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn remember_place(&mut self) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview || matches!(reading.view, Some(ReadingView::Tex | ReadingView::Source)) {
            return;
        }
        let Some(pdf) = reading.pdf.as_ref() else { return };
        let text = matches!(reading.view, Some(ReadingView::Text));
        let page = reading.pdf_page;
        let selection = reading.focus_span.filter(|span| span.0 == page && span.2 > span.1).map(|span| (span.1, span.2));
        let page_text_len = pdf.pages.iter().find(|item| item.number == page).map(|item| item.text.chars().count()).unwrap_or(0);
        let Some(bytes) = remember_places(&stored_places(), &pdf.id, &pdf.file_digest, page, reading.pdf_zoom, text, u32::try_from(pdf.pages.len()).unwrap_or(0), selection, page_text_len, None, None, Some(&reading.id)) else { return };
        self.note_place_saved(keep_places(&bytes));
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
        let saved_selection = place.selection;
        let selection = saved_selection.and_then(|(start, end)| super::super::reader_place::kept_span(start, end, page_text_len));
        let unrestored = saved_selection.is_some() && selection.is_none();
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
        if !place.text && place.y > 0 {
            self.page_image.restore_y = Some(place.y);
        }
        if unrestored {
            self.show_pdf_action(self.t("paper.pdf.selection_unrestored").to_string(), true);
        }
    }

    pub(super) fn note_pdf_scroll(&mut self) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview || matches!(reading.view, Some(ReadingView::Text | ReadingView::Source)) || self.page_image.restore_x.is_some() || self.page_image.restore_y.is_some() {
            return;
        }
        let Some(pdf) = reading.pdf.as_ref() else { return };
        let Some(x) = reading_offset(f32::from(self.page_image.scroll.offset().x)) else { return };
        let text = false;
        let page = reading.pdf_page;
        let selection = reading.focus_span.filter(|span| span.0 == page && span.2 > span.1).map(|span| (span.1, span.2));
        let page_text_len = pdf.pages.iter().find(|item| item.number == page).map(|item| item.text.chars().count()).unwrap_or(0);
        let Some(bytes) = remember_places(&stored_places(), &pdf.id, &pdf.file_digest, page, reading.pdf_zoom, text, u32::try_from(pdf.pages.len()).unwrap_or(0), selection, page_text_len, Some(x), None, Some(&reading.id)) else { return };
        self.note_place_saved(keep_places(&bytes));
    }

    pub(super) fn note_pdf_column(&mut self) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview || !matches!(reading.view, Some(ReadingView::Pdf)) || self.page_image.restore_y.is_some() || !self.html.document_id.is_empty() {
            return;
        }
        let Some(pdf) = reading.pdf.as_ref() else { return };
        let Some(y) = reading_offset(f32::from(self.html.scroll.offset().y)) else { return };
        let page = reading.pdf_page;
        let selection = reading.focus_span.filter(|span| span.0 == page && span.2 > span.1).map(|span| (span.1, span.2));
        let page_text_len = pdf.pages.iter().find(|item| item.number == page).map(|item| item.text.chars().count()).unwrap_or(0);
        let Some(bytes) = remember_places(&stored_places(), &pdf.id, &pdf.file_digest, page, reading.pdf_zoom, false, u32::try_from(pdf.pages.len()).unwrap_or(0), selection, page_text_len, None, Some(y), Some(&reading.id)) else { return };
        self.note_place_saved(keep_places(&bytes));
    }

    fn note_place_saved(&mut self, saved: bool) {
        let message = self.t("paper.pdf.place_unsaved");
        if saved {
            if self.highlight_note.as_deref() == Some(message) {
                self.clear_pdf_action();
            }
        } else {
            self.show_pdf_action(message.to_string(), true);
        }
    }

    pub(super) fn restore_pdf_scroll(&mut self, window: &mut gpui_kit::Window) {
        let x = self.page_image.restore_x;
        let y = if self.html.document_id.is_empty() && self.html.restore_scroll.is_none() {
            self.page_image.restore_y
        } else {
            self.page_image.restore_y = None;
            None
        };
        if x.is_none() && y.is_none() {
            return;
        }
        if !self.page_image.ready() {
            return;
        }
        self.page_image.restore_x = None;
        self.page_image.restore_y = None;
        if let Some(x) = x.filter(|offset| *offset > 0) {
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
        if let Some(y) = y.filter(|offset| *offset > 0) {
            let scroll = self.html.scroll.clone();
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |_, _| {
                    let down = gpui_kit::px(y as f32);
                    let max = scroll.max_offset().y;
                    let next = if down > max { max } else { down };
                    let across = scroll.offset().x;
                    scroll.set_offset(gpui_kit::point(across, -next));
                });
            });
        }
    }
}

pub(super) fn stored_places() -> Vec<u8> {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-reader.json")) else {
        return Vec::new();
    };
    std::fs::read(path).unwrap_or_default()
}

fn keep_places(bytes: &[u8]) -> bool {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-reader.json")) else {
        return false;
    };
    std::fs::write(path, bytes).is_ok()
}
