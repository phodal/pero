//! The reader chooses saved text, the PDF, a TeX preview, or the official page.
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{Chrome, SPACE_12, segmented_option, segmented_track};

use super::super::model::{pdf_view_ready, shown_reading, PaperRecord, ReadingView};
use super::PaperWorkspace;

fn locks_text(reading: &super::OpenPaper) -> bool {
    reading.passage.as_ref().is_some_and(|hit| hit.page.is_none()) || (reading.focus_quote.is_some() && reading.focus_span.is_none() && reading.passage.is_none())
}

impl PaperWorkspace {
    pub(super) fn reading_surface(&self, reading: &super::OpenPaper, paper: &PaperRecord, cx: &mut Context<Self>) -> AnyElement {
        let locked = locks_text(reading);
        let pages = reading.pdf.as_ref().is_some_and(|pdf| !pdf.pages.is_empty());
        let view = shown_reading(reading.view, reading.tex_preview, pages, locked);
        let modes = (!locked).then(|| self.reading_modes(cx));
        let hit = reading.passage.as_ref().filter(|hit| hit.paper_id == reading.id);
        let passage = hit.map(|hit| (hit.heading.clone(), hit.content.clone()));
        let pdf = match view {
            ReadingView::Pdf => reading.pdf.as_ref().filter(|pdf| !pdf.pages.is_empty()),
            ReadingView::Tex => reading.tex.as_ref().and_then(|tex| tex.preview.as_ref()).filter(|pdf| !pdf.pages.is_empty()),
            ReadingView::Text | ReadingView::Source => None,
        };
        let focus = if view == ReadingView::Pdf && pdf.is_some() {
            hit.filter(|hit| hit.page == Some(reading.pdf_page)).and_then(|hit| hit.start.zip(hit.end)).or(reading.focus_span.filter(|span| span.0 == reading.pdf_page && span.2 > span.1).map(|span| (span.1, span.2)))
        } else if view == ReadingView::Text {
            hit.filter(|hit| hit.page.is_none()).and_then(|hit| hit.start.zip(hit.end))
        } else {
            None
        };
        let body = if view == ReadingView::Source {
            self.original_page_button(cx)
        } else if view == ReadingView::Pdf && pdf.is_none() {
            Some(self.reading_status(if reading.pdf_checked { "paper.pdf.unavailable" } else { "paper.pdf.checking" }, cx))
        } else if view == ReadingView::Tex && pdf.is_none() {
            Some(self.tex_waiting(reading, cx))
        } else {
            Some(self.paper_text(&reading.id, paper.content.as_deref().unwrap_or(""), passage, focus, pdf, reading.pdf_page, reading.pdf_checked, cx))
        };
        let chrome = Chrome::from_app(cx);
        div().flex().flex_col().gap(chrome.geo(SPACE_12)).when_some(modes, |el, modes| el.child(modes)).when_some(body, |el, body| el.child(body)).into_any_element()
    }

    pub(super) fn choose_reading(&mut self, view: ReadingView, cx: &mut Context<Self>) {
        let source_ready = !self.official_url().is_empty();
        let Some(reading) = self.reading.as_ref() else { return };
        let locked = locks_text(reading);
        let pages = reading.pdf.as_ref().is_some_and(|pdf| !pdf.pages.is_empty());
        let url = reading.record.as_ref().is_some_and(|paper| paper.pdf_url.is_some());
        let cached = reading.record.as_ref().is_some_and(|paper| paper.has_cached_pdf);
        let checked = reading.pdf_checked;
        let paper_id = reading.id.clone();
        if locked && view != ReadingView::Text {
            return;
        }
        if view == ReadingView::Pdf && !pdf_view_ready(url, cached, pages) {
            return;
        }
        if view == ReadingView::Source && !source_ready {
            return;
        }
        let changed = self.reading.as_ref().is_some_and(|reading| reading.view != Some(view) || reading.tex_preview != (view == ReadingView::Tex));
        if let Some(reading) = self.reading.as_mut() {
            reading.view = Some(view);
            reading.tex_preview = view == ReadingView::Tex;
        }
        if changed { self.touch_object(); }
        self.focus_generation = self.focus_generation.wrapping_add(1);
        self.remember_place();
        if view == ReadingView::Pdf && checked && !pages && (url || cached) {
            self.start_files(paper_id, false, cx);
        }
        if view == ReadingView::Tex {
            self.maybe_compile_tex(cx);
        }
        cx.notify();
    }

    fn reading_modes(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(reading) = self.reading.as_ref() else {
            return div().into_any_element();
        };
        let pages = reading.pdf.as_ref().is_some_and(|pdf| !pdf.pages.is_empty());
        let selected = shown_reading(reading.view, reading.tex_preview, pages, false);
        let pdf_ready = pdf_view_ready(reading.record.as_ref().is_some_and(|paper| paper.pdf_url.is_some()), reading.record.as_ref().is_some_and(|paper| paper.has_cached_pdf), pages);
        let source_ready = !self.official_url().is_empty();
        let chrome = Chrome::from_app(cx);
        segmented_track(chrome)
            .children([ReadingView::Text, ReadingView::Pdf, ReadingView::Tex, ReadingView::Source].into_iter().enumerate().map(|(index, view)| {
                let disabled = match view {
                    ReadingView::Pdf => !pdf_ready,
                    ReadingView::Source => !source_ready,
                    ReadingView::Text | ReadingView::Tex => false,
                };
                segmented_option(("paper-reader-view", index), self.t(view.key()), selected == view, chrome, cx).disabled(disabled).on_click(cx.listener(move |this, _, _, cx| this.choose_reading(view, cx)))
            }))
            .into_any_element()
    }

    fn reading_status(&self, key: &str, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div().text_color(chrome.palette.text_muted).child(self.t(key)).into_any_element()
    }

    fn tex_waiting(&self, reading: &super::OpenPaper, cx: &mut Context<Self>) -> AnyElement {
        if let Some(tex) = reading.tex.as_ref() {
            return self.tex_bar(tex, false, cx);
        }
        if self.tex_load_failed {
            return self.tex_reload_row(cx);
        }
        self.reading_status("paper.tex.checking", cx)
    }
}
