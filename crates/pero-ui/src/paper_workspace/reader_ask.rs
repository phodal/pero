//! Ask from the open paper. The chat receives that paper, and the visible page when one is showing.
use gpui::{prelude::*, *};
use serde_json::Value;

use super::super::model::{page_context_request, paper_api_path, parse_context_id, parse_paper, parse_pdf, pdf_path, shortcut_search, shown_reading, CompareDraft, ReadingView, SearchTarget, ShortcutSearch};
use super::super::paper_ask::{page_excerpt, reader_ask_selection, reader_full_text};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn search_key(&mut self, event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = &event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let local_find = key == "f" && self.is_library_home();
        if event.is_held || (key != "k" && !local_find) || modifiers.alt || modifiers.shift || !(modifiers.platform || modifiers.control) {
            return;
        }
        let Some(field) = self.visible_search() else { return };
        cx.stop_propagation();
        field.update(cx, |state, cx| state.focus(window, cx));
    }

    fn visible_search(&self) -> Option<Entity<gpui_kit::component::input::InputState>> {
        let target = shortcut_search(ShortcutSearch {
            reading: self.reading.is_some(),
            saved_record: self.record.is_some(),
            library_pending: self.loading && self.library.papers.is_empty() && self.error.is_none(),
            hit_search: self.hit_preview && self.hits.is_some(),
            import_open: self.import_open,
            comparing: self.comparing,
            source_browser: self.bundle.is_some(),
            tab: self.tab,
            program_draft: self.programs.draft,
            paper_count: self.library.papers.len(),
        })?;
        Some(match target {
            SearchTarget::Library => self.query.clone(),
            SearchTarget::Discover => self.found_query.clone(),
            SearchTarget::Results => self.results.query.clone(),
            SearchTarget::ProgramPapers => self.programs.paper_query.clone(),
        })
    }

    pub(super) fn reading_key(&mut self, event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = &event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let plain = !modifiers.platform && !modifiers.control && !modifiers.shift && !modifiers.alt;
        if key == "escape" && plain && self.fisher.review_open {
            self.close_fisher_review(window, cx);
            cx.stop_propagation();
        } else if key == "escape" && plain && self.records_open {
            self.close_records(cx);
            cx.stop_propagation();
        } else if key == "escape" && plain
            && self.reading.as_ref().and_then(|reading| reading.ontology_citation.as_ref()).is_some_and(|citation| citation.tray_open)
        {
            self.citation_toggle(cx);
            cx.stop_propagation();
        } else if key == "j" && !event.is_held && (modifiers.platform || modifiers.control) && !modifiers.alt && !modifiers.shift {
            cx.stop_propagation();
            self.ask_open_paper(cx);
        } else if key == "left" && !event.is_held && modifiers.alt && !modifiers.platform && !modifiers.control && !modifiers.shift {
            cx.stop_propagation();
            if self.reading.as_ref().is_some_and(|reading| reading.ontology_citation.is_some()) {
                cx.emit(super::ReturnToOntology);
            } else {
                self.close_focus(cx);
            }
        }
    }

    pub(super) fn ask_open_paper(&mut self, cx: &mut Context<Self>) {
        self.ask_reader(false, cx);
    }

    pub(super) fn ask_reader(&mut self, document_ready: bool, cx: &mut Context<Self>) {
        if self.highlight_busy {
            return;
        }
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.record.is_none() { return; }
        let paper_id = reading.id.clone();
        let generation = reading.generation;
        let Some(path) = paper_api_path(&paper_id) else { return };
        self.highlight_busy = true;
        self.clear_pdf_action();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_paper(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id);
                if !current {
                    cx.notify();
                    return;
                }
                match loaded {
                    Ok(paper) if paper.id == paper_id => {
                        if let Some(reading) = this.reading.as_mut() { reading.record = Some(paper); }
                        this.finish_reader_ask(document_ready, cx);
                    }
                    Ok(_) => {
                        this.show_pdf_action(this.t("paper.missing").to_string(), true);
                        cx.notify();
                    }
                    Err(error) => {
                        this.show_pdf_action(error, true);
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn finish_reader_ask(&mut self, document_ready: bool, cx: &mut Context<Self>) {
        if self.highlight_busy {
            return;
        }
        let gate = {
            let Some(reading) = self.reading.as_ref() else { return };
            let Some(paper) = reading.record.as_ref() else { return };
            (reader_full_text(&paper.source, paper.pdf_url.is_some()), reading.id.clone())
        };
        let (full_text, paper_id) = gate;
        if full_text && !document_ready {
            self.confirm_saved_pdf(paper_id, cx);
            return;
        }
        self.queued_ask = false;
        let Some(reading) = self.reading.as_ref() else { return };
        let Some(paper) = reading.record.as_ref() else { return };
        let paper_id = reading.id.clone();
        let full_text = reader_full_text(&paper.source, paper.pdf_url.is_some());
        let Some(selection) = reader_ask_selection(&paper_id, full_text, None) else { return };
        let pages = reading.pdf.as_ref().is_some_and(|pdf| !pdf.pages.is_empty());
        let locked = reading.passage.as_ref().is_some_and(|hit| hit.page.is_none()) || (reading.focus_quote.is_some() && reading.focus_span.is_none() && reading.passage.is_none());
        let view = shown_reading(reading.view, reading.tex_preview, pages, locked);
        let previewing = view == ReadingView::Tex;
        let pdf = match view {
            ReadingView::Pdf => reading.pdf.clone(),
            ReadingView::Tex => reading.tex.as_ref().and_then(|tex| tex.preview.clone()),
            ReadingView::Text | ReadingView::Source => None,
        };
        let page = reading.pdf_page;
        let generation = reading.generation;
        let excerpt = pdf.as_ref().and_then(|pdf| pdf.pages.iter().find(|item| item.number == page).map(|item| page_excerpt(&item.text))).filter(|text| !text.trim().is_empty());
        let Some(excerpt) = excerpt else {
            self.send_reader_ask(selection, cx);
            return;
        };
        let Some(pdf) = pdf else {
            self.send_reader_ask(selection, cx);
            return;
        };
        let document_id = if previewing { pdf.document_id.clone() } else { pdf.id.clone() };
        let tex_id = if previewing { pdf.id.clone() } else { String::new() };
        let Some(body) = page_context_request(&paper_id, &document_id, &pdf.file_digest, page, &excerpt, &tex_id) else {
            self.send_reader_ask(selection, cx);
            return;
        };
        self.highlight_busy = true;
        self.clear_pdf_action();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/contexts", body).map_err(|error| error.to_string())?;
                parse_context_id(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id);
                match saved {
                    Ok(context_id) if current => {
                        if let Some(selection) = reader_ask_selection(&paper_id, full_text, Some(&context_id)) {
                            this.send_reader_ask(selection, cx);
                        }
                    }
                    Ok(_) => cx.notify(),
                    Err(error) => {
                        this.show_pdf_action(error, true);
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn confirm_saved_pdf(&mut self, paper_id: String, cx: &mut Context<Self>) {
        let Some(path) = pdf_path(&paper_id) else { return };
        let Some(generation) = self.reading.as_ref().filter(|reading| reading.id == paper_id).map(|reading| reading.generation) else { return };
        self.highlight_busy = true;
        self.clear_pdf_action();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_pdf(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id);
                if !current {
                    cx.notify();
                    return;
                }
                match loaded {
                    Ok(Some(_)) => this.finish_reader_ask(true, cx),
                    Ok(None) => {
                        this.queued_ask = true;
                        let checked = this.reading.as_ref().is_some_and(|reading| reading.pdf_checked);
                        if checked && !this.files.busy {
                            this.start_files(paper_id, false, cx);
                        }
                        cx.notify();
                    }
                    Err(error) => {
                        this.show_pdf_action(error, true);
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn send_reader_ask(&mut self, selection: Value, cx: &mut Context<Self>) {
        self.close_records(cx);
        let revision = self.object_revision.max(1);
        cx.emit(CompareDraft::library(String::new(), revision, Some(selection)));
        cx.notify();
    }
}
