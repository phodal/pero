//! The reader chooses saved text, the PDF, a TeX preview, or the official page.
use gpui_kit::{component::{Disableable, *}, prelude::*, *};
use pero_theme::{action_button, feedback, feedback_actions, ActionKind, Chrome, FeedbackKind, SPACE_8, SPACE_12, TYPE_BODY, segmented_option, segmented_track};

use super::super::model::{notes_beside_page, open_link, pdf_view_ready, shown_reading, PaperLink, PaperRecord, ReadingView};
use super::PaperWorkspace;

fn locks_text(reading: &super::OpenPaper) -> bool {
    reading.passage.as_ref().is_some_and(|hit| hit.page.is_none()) || (reading.focus_quote.is_some() && reading.focus_span.is_none() && reading.passage.is_none())
}

impl PaperWorkspace {
    pub(super) fn reading_surface(&self, reading: &super::OpenPaper, paper: &PaperRecord, cx: &mut Context<Self>) -> AnyElement {
        let locked = locks_text(reading);
        let pages = reading.pdf.as_ref().is_some_and(|pdf| !pdf.pages.is_empty());
        let view = shown_reading(reading.view, reading.tex_preview, pages, locked);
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
        let lookup = reading.pdf_error.clone().map(|error| (error, reading.id.clone(), reading.generation, paper.pdf_url.clone()));
        let body = if view == ReadingView::Source {
            self.original_page_button(cx)
        } else if view == ReadingView::Pdf && self.citation_page_failed(reading) {
            let chrome = Chrome::from_app(cx);
            Some(feedback("paper-citation-render-unavailable", self.t("paper.pdf.unavailable"), "", FeedbackKind::Error, chrome)
                .child(feedback_actions([
                    action_button("paper-citation-render-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.retry_citation_page(cx))).into_any_element(),
                ], chrome)).into_any_element())
        } else if view == ReadingView::Pdf && pdf.is_none() && reading.pdf_error.is_some() {
            None
        } else if view == ReadingView::Pdf && pdf.is_none() {
            Some(self.reading_status(if reading.pdf_checked { "paper.pdf.unavailable" } else { "paper.pdf.checking" }, cx))
        } else if view == ReadingView::Tex && pdf.is_none() {
            Some(self.tex_waiting(reading, cx))
        } else {
            Some(self.paper_text(&reading.id, paper.content.as_deref().unwrap_or(""), passage, focus, pdf, reading.pdf_page, reading.pdf_checked, cx))
        };
        let lookup_row = lookup.map(|(error, id, generation, url)| self.pdf_lookup_error(id, generation, error, url, cx));
        let chrome = Chrome::from_app(cx);
        div().flex().flex_col().gap(chrome.geo(SPACE_12)).when_some(lookup_row, |el, row| el.child(row)).when_some(body, |el, body| el.child(body)).into_any_element()
    }

    pub(super) fn reading_header(&self, reading: &super::OpenPaper, cx: &mut Context<Self>) -> AnyElement {
        if let Some(citation) = reading.ontology_citation.as_ref() {
            return self.ontology_citation_header(reading, citation, cx);
        }
        let modes = (!locks_text(reading)).then(|| self.reading_modes(cx));
        let pager = self.pinned_reader_tools(reading, cx);
        let ask = self.ask_control(cx);
        let chrome = Chrome::from_app(cx);
        let title = reading.record.as_ref().map(|paper| paper.title.clone()).unwrap_or_else(|| self.t("paper.loading").to_string());
        let back_key = if self.return_compare { "paper.compare.title" } else if self.return_results { "paper.results" } else { "paper.back" };
        div()
            .id("paper-header")
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_12))
            .py(chrome.geo(SPACE_8))
            .bg(chrome.palette.bg)
            .border_b_1()
            .border_color(chrome.palette.border)
            .child(
                action_button("paper-back", self.t(back_key), ActionKind::Ghost, chrome, cx)
                    .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::ArrowLeft.path()))
                    .on_click(cx.listener(|this, _, _, cx| this.close_focus(cx))),
            )
            .child(
                div()
                    .id("paper-reader-title")
                    .min_w(px(96.))
                    .max_w(px(360.))
                    .flex_shrink_1()
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_size(chrome.text(TYPE_BODY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .when_some(modes, |el, modes| el.child(modes))
            .child(div().flex_1().min_w(px(8.)))
            .when_some(pager, |el, pager| el.child(pager))
            .child(
                action_button("paper-reader-research", self.t("paper.programs"), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.research_from_reading(cx))),
            )
            .child(
                action_button("paper-reader-records", self.t("paper.notes.record"), if self.records_open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::Clock.path()))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_records(cx))),
            )
            .child(ask)
            .into_any_element()
    }

    pub(super) fn reading_note_column(&self, reading: &super::OpenPaper, beside: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.page_image.notes_open {
            return None;
        }
        let pages = reading.pdf.as_ref().is_some_and(|pdf| !pdf.pages.is_empty());
        let view = shown_reading(reading.view, reading.tex_preview, pages, locks_text(reading));
        if !notes_beside_page(true, view) {
            return None;
        }
        let pdf = reading.pdf.as_ref()?;
        let notes = self.pdf_annotations(pdf, reading.pdf_page, cx);
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .id("paper-pdf-notes")
                .flex_shrink_0()
                .min_h_0()
                .overflow_y_scroll()
                .bg(chrome.palette.surface)
                .p(chrome.geo(SPACE_12))
                .when(beside, |el| el.w(px(320.)).h_full().border_l_1().border_color(chrome.palette.border))
                .when(!beside, |el| el.max_h(px(360.)).border_t_1().border_color(chrome.palette.border))
                .child(notes)
                .into_any_element(),
        )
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

    fn pdf_lookup_error(&self, id: String, generation: u64, error: String, url: Option<String>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let opened = url.filter(|url| open_link(url));
        feedback("paper-pdf-lookup", error, "", FeedbackKind::Error, chrome).child(feedback_actions(
            [
                action_button("paper-pdf-lookup-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let Some(reading) = this.reading.as_mut() else { return };
                        if reading.id != id || reading.generation != generation { return; }
                        reading.pdf_error = None;
                        reading.pdf_checked = false;
                        let paper_id = reading.id.clone();
                        let current = reading.generation;
                        this.load_pdf(paper_id, current, cx);
                    }))
                    .into_any_element(),
            ]
            .into_iter()
            .chain(opened.map(|url| {
                action_button("paper-pdf-lookup-original", self.t("paper.source.url"), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() })))
                    .into_any_element()
            })),
            chrome,
        )).into_any_element()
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
