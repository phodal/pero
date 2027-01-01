//! Saved PDF page text for the reader.
#[path = "pdf_numeric_requests.rs"]
mod numeric_requests;
use super::super::model::{added_when, annotation_image_path, context_request, decode_shelf, discuss_selection, encode_shelf, evidence_match, figure_download_name, figure_request, focus_lead, focus_saved_text, highlight_locate_request, highlight_request, hit_caption, needs_full_text, open_link, outline_section, page_context_request, paper_api_path, parse_context_id, parse_highlight_regions, parse_paper, parse_pdf, parse_png, passage_marks, pdf_document_path, pdf_path, pinned_document_matches, quote_focus, reading_question, save_found_request, saved_text_outline, AddedWhen, CompareDraft, NumericReport, NumericSnapshot, PaperLink, PaperRecord, PassageHit, PdfRegion, PdfText, PinnedPage, Shelf};
use super::super::pdf_page::{page_zoom, PAGE_FIT};
use super::PaperWorkspace;
use chrono::Datelike;
use gpui_kit::{component::{menu::{DropdownMenu, PopupMenuItem}, Disableable, *}, prelude::*, *};
use pero_theme::{ActionKind, Chrome, FeedbackKind, SPACE_4, SPACE_8, SPACE_12, TYPE_BODY, TYPE_HEADING, action_button, empty_state, feedback, feedback_actions, list_row};

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub(super) fn stored_shelf() -> Shelf {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-shelf.json")) else {
        return Shelf::new();
    };
    std::fs::read(path).map(|bytes| decode_shelf(&bytes)).unwrap_or_else(|_| Shelf::new())
}

pub(super) fn keep_shelf(shelf: &Shelf) -> bool {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-shelf.json")) else {
        return false;
    };
    std::fs::write(path, encode_shelf(shelf)).is_ok()
}

fn today() -> (i32, u32, u32) {
    let date = chrono::Local::now().date_naive();
    (date.year(), date.month(), date.day())
}

pub(super) fn local_clock_stamp(value: &str) -> Option<String> {
    let parsed = chrono::DateTime::parse_from_rfc3339(value).ok()?;
    let offset_minutes = parsed.with_timezone(&chrono::Local).offset().local_minus_utc() / 60;
    super::super::model::local_stamp(value, offset_minutes)
}

pub(super) fn local_instant(value: &str, chinese: bool) -> String {
    let stamp = local_clock_stamp(value).unwrap_or_else(|| value.to_string());
    super::super::result_index::instant_label(&stamp, chinese)
}

impl EventEmitter<PaperLink> for PaperWorkspace {}

impl PaperWorkspace {
    pub(super) fn added_label(&self, fetched_at: &str) -> String {
        let today = today();
        let fetched_at = local_clock_stamp(fetched_at).unwrap_or_else(|| fetched_at.to_string());
        match added_when(&fetched_at, today) {
            AddedWhen::Today => self.t("paper.added.today").to_string(),
            AddedWhen::Yesterday => self.t("paper.added.yesterday").to_string(),
            AddedWhen::Unknown => String::new(),
            AddedWhen::Earlier { year, month, day } => {
                if year == today.0 && self.locale == "zh-CN" {
                    format!("{month}月{day}日")
                } else if year == today.0 {
                    format!("{} {day}", MONTHS[usize::try_from(month).unwrap_or(1).saturating_sub(1)])
                } else {
                    format!("{year}-{month:02}-{day:02}")
                }
            }
        }
    }

    pub(super) fn open_pinned_page(&mut self, pin: PinnedPage, resume: bool, cx: &mut Context<Self>) {
        self.open_pinned_reading(pin, resume, None, cx);
    }

    pub(super) fn open_pinned_citation(&mut self, pin: PinnedPage, citation: super::OntologyCitation, cx: &mut Context<Self>) {
        self.open_pinned_reading(pin, false, Some(citation), cx);
    }

    fn open_pinned_reading(&mut self, pin: PinnedPage, resume: bool, citation: Option<super::OntologyCitation>, cx: &mut Context<Self>) {
        self.focus_generation = self.focus_generation.wrapping_add(1);
        let focus = self.focus_generation;
        let read = self.read_generation;
        self.pin_error = None;
        self.failed_citation = None;
        let Some(paper_path) = paper_api_path(&pin.paper_id) else { return };
        let Some(document_path) = pdf_document_path(&pin.document_id) else { return };
        let missing = self.t("paper.missing").to_string();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let requested = pin.clone();
            let loaded = cx.background_executor().spawn(async move {
                let pin = requested;
                let paper = apps.app_api("paper-agent", "GET", &paper_path, Vec::new()).map_err(|error| error.to_string())?;
                let document = apps.app_api("paper-agent", "GET", &document_path, Vec::new()).map_err(|error| error.to_string())?;
                let paper = parse_paper(&paper)?;
                if paper.id != pin.paper_id || !pinned_document_matches(&document, &pin) { return Err(missing); }
                Ok(pin)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if !super::citation_reader::citation_response_is_current(read, focus, this.read_generation, this.focus_generation) { return; }
                match loaded {
                    Ok(pin) => {
                        let source = citation.map(|origin| super::citation_reader::CitationReading::new(pin.clone(), origin));
                        this.open_verified_pdf(pin, cx);
                        if let Some(reading) = this.reading.as_mut() { reading.ontology_citation = source; }
                        if resume {
                            if let Some(reading) = this.reading.as_mut() {
                                // The PDF loader restores the locally saved mode, zoom and scroll
                                // only after verifying the pinned file.
                                reading.view = None;
                            }
                        }
                    }
                    Err(error) => {
                        if let Some(origin) = citation {
                            this.reading = None;
                            this.record = None;
                            this.failed_citation = Some((pin, origin));
                            this.pin_error = Some(this.t("paper.missing").to_owned());
                        } else {
                            this.pin_error = Some(error);
                        }
                    }
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn load_pdf(&mut self, paper_id: String, generation: u64, cx: &mut Context<Self>) {
        let path = self.reading.as_ref().and_then(|reading| reading.pin_document.as_deref()).and_then(pdf_document_path).or_else(|| pdf_path(&paper_id));
        let Some(path) = path else { return };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    parse_pdf(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id);
                if !current {
                    return;
                }
                let loaded = loaded.and_then(|pdf| {
                    let reading = this.reading.as_ref().expect("current reading");
                    if let Some(id) = &reading.pin_document {
                        if !pdf.as_ref().is_some_and(|pdf| pdf.id == *id && reading.pin_digest.as_ref().is_none_or(|digest| pdf.file_digest == *digest)) {
                            return Err(this.t("paper.missing").to_string());
                        }
                    }
                    Ok(pdf)
                });
                let (pdf, figure_ids, failed) = match loaded {
                    Ok(pdf) => {
                        let figure_ids = pdf.as_ref().map(|pdf| pdf.notes.iter().filter(|note| note.kind == "figure").map(|note| note.id.clone()).filter(|id| annotation_image_path(id).is_some()).collect()).unwrap_or_default();
                        (pdf, figure_ids, None)
                    }
                    Err(error) => (None, Vec::new(), Some(error)),
                };
                let located = this.reading.as_ref().is_some_and(|reading| reading.focus_span.is_some());
                let quote = this.reading.as_ref().and_then(|reading| reading.focus_quote.clone()).unwrap_or_default();
                let citation = this.reading.as_ref().and_then(|reading| reading.ontology_citation.as_ref());
                let found = if located || citation.is_some() { None } else { pdf.as_ref().and_then(|pdf| quote_focus(&pdf.pages, &quote)) };
                let figure_generation = this.reading.as_mut().map(|reading| {
                    reading.pdf_checked = true; reading.pdf_error = failed;
                    reading.pdf = pdf;
                    if let Some(found) = found { reading.pdf_page = found.page; reading.focus_span = Some((found.page, found.start, found.end)); reading.focus_regions.clear(); }
                    reading.figures.clear();
                    reading.figure_generation = reading.figure_generation.wrapping_add(1);
                    reading.figure_generation
                });
                if let Some(figure_generation) = figure_generation {
                    for id in figure_ids {
                        this.load_note_figure(paper_id.clone(), generation, figure_generation, id, cx);
                    }
                }
                this.restore_place();
                this.locate_pinned_quote(cx);
                this.touch_object();
                this.note_fisher(cx);
                if this.queued_ask { this.ask_open_paper(cx); }
                cx.notify();
            });
        })
        .detach();
    }

    fn load_note_figure(&mut self, paper_id: String, generation: u64, figure_generation: u64, id: String, cx: &mut Context<Self>) {
        let Some(path) = annotation_image_path(&id) else { return; };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_png(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id || reading.figure_generation != figure_generation { return; }
                if let Ok(png) = loaded {
                    if !reading.figures.iter().any(|(saved, _)| saved == &id) { reading.figures.push((id, png)); }
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn discuss_page(&mut self, cx: &mut Context<Self>) {
        if self.highlight_busy { return; }
        let Some(reading) = self.reading.as_ref() else { return };
        let previewing = reading.tex_preview;
        let Some(pdf) = (if previewing { reading.tex.as_ref().and_then(|tex| tex.preview.clone()) } else { reading.pdf.clone() }) else { return };
        let page = reading.pdf_page;
        let Some(text) = pdf.pages.iter().find(|item| item.number == page).map(|item| item.text.clone()) else { return };
        let document_id = if previewing { pdf.document_id.clone() } else { pdf.id.clone() };
        let tex_id = if previewing { pdf.id.clone() } else { String::new() };
        let Some(body) = page_context_request(&reading.id, &document_id, &pdf.file_digest, page, &text, &tex_id) else { return };
        let title = reading.record.as_ref().map(|paper| paper.title.clone()).unwrap_or_default();
        let prompt = self.t("paper.pdf.discuss_page_question").to_string();
        let paper_id = reading.id.clone();
        let generation = reading.generation;
        let revision = self.object_revision.max(1);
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
                if !this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                    cx.notify();
                    return;
                }
                match saved {
                    Ok(context_id) => {
                        if this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                            if let Some(selection) = discuss_selection(&paper_id, &context_id) {
                                let message = reading_question(&prompt, &title, "");
                                let sent = this.t("paper.pdf.discussed").to_string();
                                this.show_pdf_action(sent, false);
                                cx.emit(CompareDraft::library(message, revision, Some(selection)));
                            }
                        }
                    }
                    Err(error) => this.show_pdf_action(error, true),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn locate_pinned_quote(&mut self, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_ref() else { return };
        let (Some(pdf), Some(citation)) = (&reading.pdf, &reading.ontology_citation) else { return };
        if !citation.regions.is_empty() { return; }
        let Some(range) = citation.focus(&pdf.pages) else { return };
        let (document, digest) = (pdf.id.clone(), pdf.file_digest.clone());
        self.locate_pdf_range(&document, &digest, range, true, cx);
    }

    pub(super) fn locate_open_passage(&mut self, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_ref() else { return };
        let Some(hit) = reading.passage.clone() else { return };
        let (Some(page), Some(start), Some(end)) = (hit.page, hit.start, hit.end) else { return };
        self.locate_pdf_range(&hit.document_id, &hit.digest, (page, start, end), false, cx);
    }

    fn locate_pdf_range(&mut self, document: &str, digest: &str, range: (u32, usize, usize), citation: bool, cx: &mut Context<Self>) {
        let (page, start, end) = range;
        let Some(reading) = self.reading.as_ref() else { return };
        let Some(body) = highlight_locate_request(document, digest, page, start, end) else { return };
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let located = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/pdf/locate", body).map_err(|error| error.to_string())?;
                parse_highlight_regions(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                if citation {
                    if let (Some(source), Ok(regions)) = (reading.ontology_citation.as_mut(), located) {
                        source.regions = regions;
                    }
                    cx.notify();
                    return;
                }
                if reading.focus_span != Some(range) { return; }
                match located {
                    Ok(regions) => reading.focus_regions = regions,
                    Err(error) => this.show_pdf_action(error, true),
                }
                cx.notify();
            });
        }).detach();
    }

    fn discuss_focus(&mut self, cx: &mut Context<Self>) {
        if self.highlight_busy { return; }
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview { return; }
        let Some(pdf) = reading.pdf.clone() else { return };
        let page = reading.pdf_page;
        let Some((start, end)) = Self::page_focus(reading, page) else { return };
        let Some(text) = pdf.pages.iter().find(|item| item.number == page).map(|item| item.text.clone()) else { return };
        let Some(focused) = focus_saved_text(&text, start, end) else { return };
        let Some(locate) = highlight_locate_request(&pdf.id, &pdf.file_digest, page, start, end) else { return };
        let quote = focused.matched;
        let title = reading.record.as_ref().map(|paper| paper.title.clone()).unwrap_or_default();
        let prompt = self.t("paper.pdf.discuss_question").to_string();
        let document_id = pdf.id;
        let digest = pdf.file_digest;
        let paper_id = reading.id.clone();
        let generation = reading.generation;
        let revision = self.object_revision.max(1);
        self.highlight_busy = true;
        self.clear_pdf_action();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let paper_for_selection = paper_id.clone();
            let quote_for_message = quote.clone();
            let saved = cx.background_executor().spawn(async move {
                let located = apps.app_api("paper-agent", "POST", "/api/pdf/locate", locate).map_err(|error| error.to_string())?;
                let regions = parse_highlight_regions(&located)?;
                let Some(body) = context_request(&paper_id, &document_id, &digest, page, &quote, &regions) else { return Err("Invalid context".to_string()); };
                let bytes = apps.app_api("paper-agent", "POST", "/api/contexts", body).map_err(|error| error.to_string())?;
                parse_context_id(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                if !this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_for_selection) {
                    cx.notify();
                    return;
                }
                match saved {
                    Ok(context_id) => {
                        if this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_for_selection) {
                            if let Some(selection) = discuss_selection(&paper_for_selection, &context_id) {
                                let message = reading_question(&prompt, &title, &quote_for_message);
                                let sent = this.t("paper.pdf.discussed").to_string();
                                this.show_pdf_action(sent, false);
                                cx.emit(CompareDraft::library(message, revision, Some(selection)));
                            }
                        }
                    }
                    Err(error) => this.show_pdf_action(error, true),
                }
                cx.notify();
            });
        }).detach();
    }

    fn save_highlight(&mut self, cx: &mut Context<Self>) {
        if self.highlight_busy { return; }
        let note = self.highlight_input.read(cx).value().to_string();
        if note.chars().count() > 4000 {
            self.show_pdf_action(self.t("paper.pdf.note_long").to_string(), true);
            cx.notify();
            return;
        }
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview { return; }
        let Some(pdf) = reading.pdf.clone() else { return };
        let page = reading.pdf_page;
        let Some((start, end)) = Self::page_focus(reading, page) else { return };
        let Some(text) = pdf.pages.iter().find(|item| item.number == page).map(|item| item.text.clone()) else { return };
        let Some(focused) = focus_saved_text(&text, start, end) else { return };
        let Some(locate) = highlight_locate_request(&pdf.id, &pdf.file_digest, page, start, end) else { return };
        let quote = focused.matched;
        let document_id = pdf.id;
        let digest = pdf.file_digest;
        let paper_id = reading.id.clone();
        let generation = reading.generation;
        self.highlight_busy = true;
        self.clear_pdf_action();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                let located = apps.app_api("paper-agent", "POST", "/api/pdf/locate", locate).map_err(|error| error.to_string())?;
                let regions = parse_highlight_regions(&located)?;
                let Some(body) = highlight_request(&document_id, &digest, page, &quote, &regions, &note) else { return Err("Invalid highlight".to_string()); };
                apps.app_api("paper-agent", "POST", "/api/annotations", body).map_err(|error| error.to_string())?;
                Ok(())
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                if !this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                    cx.notify();
                    return;
                }
                match saved {
                    Ok(()) => {
                        let saved = this.t("paper.pdf.highlight_saved").to_string();
                        this.show_pdf_action(saved, false);
                        this.page_image.notes_open = true;
                        this.notes = None;
                        if this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                            this.load_pdf(paper_id, generation, cx);
                        }
                    }
                    Err(error) => this.show_pdf_action(error, true),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn save_captured_figure(&mut self, page: u32, region: PdfRegion, cx: &mut Context<Self>) {
        if self.highlight_busy { return; }
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview { return; }
        let Some(pdf) = reading.pdf.clone() else { return };
        let Some(body) = figure_request(&pdf.id, &pdf.file_digest, page, &region, "") else { return };
        let paper_id = reading.id.clone();
        let generation = reading.generation;
        self.highlight_busy = true;
        self.clear_pdf_action();
        self.page_image.capture = false;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/annotations", body).map_err(|error| error.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                if !this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                    cx.notify();
                    return;
                }
                match saved {
                    Ok(_) => {
                        this.show_pdf_action(this.t("paper.pdf.figure_saved").to_string(), false);
                        this.notes = None;
                        if this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                            this.load_pdf(paper_id, generation, cx);
                        }
                    }
                    Err(error) => this.show_pdf_action(error, true),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn save_figure(&mut self, page: u32, id: String, bytes: Vec<u8>, cx: &mut Context<Self>) {
        if parse_png(&bytes).is_err() { return; }
        let Some(name) = figure_download_name(page) else { return; };
        let directory = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&directory, Some(&name));
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            let Ok(Ok(Some(path))) = selected else { return };
            let written = cx.background_executor().spawn(async move {
                std::fs::write(&path, bytes).map(|_| path.file_name().and_then(|name| name.to_str()).unwrap_or("figure.png").to_string()).map_err(|error| error.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                match written {
                    Ok(name) => {
                        let message = this.t("paper.pdf.downloaded").replace("{name}", &name);
                        this.saved_figure = Some((id, message));
                    }
                    Err(error) => this.saved_figure = Some((id, error)),
                }
                cx.notify();
            });
        }).detach();
    }

fn page_focus(reading: &super::OpenPaper, page: u32) -> Option<(usize, usize)> {
    reading.focus_span.filter(|span| span.0 == page && span.2 > span.1).map(|span| (span.1, span.2)).or(reading.passage.as_ref().filter(|hit| hit.paper_id == reading.id && hit.page == Some(page)).and_then(|hit| hit.start.zip(hit.end)))
}

    pub(super) fn numeric_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let id = self.reading.as_ref().and_then(|reading| reading.numeric_id.clone());
        let candidate = id.as_ref().map(|id| self.numeric_candidate(id, cx));
        let layout = id.as_ref().map(|id| self.layout_panel(id, cx));
        let reading = self.reading.as_ref();
        let assessing = self.values.busy;
        let busy = assessing || reading.is_some_and(|reading| reading.numeric_busy);
        let extracting = reading.is_some_and(|reading| reading.numeric_extracting);
        let freezing = reading.is_some_and(|reading| reading.numeric_freezing);
        let reporting = reading.is_some_and(|reading| reading.numeric_reporting);
        let note = reading.and_then(|reading| reading.numeric_note.clone());
        let snapshot = reading.and_then(|reading| reading.numeric.clone());
        let values = snapshot.as_ref().map(|snapshot| self.numeric_values(snapshot, busy, cx));
        let report = reading.and_then(|reading| reading.numeric_report.clone());
        let prepare = id.as_ref().map(|annotation_id| self.numeric_prepare_row(annotation_id, busy, cx));
        let chrome = Chrome::from_app(cx);
        let freeze_id = snapshot.as_ref().and_then(|item| self.chosen_assessment(item)).filter(|item| item.status == "numeric_ready" && !item.id.is_empty()).map(|item| item.id.clone());
        let report_id = snapshot.as_ref().and_then(|item| self.chosen_assessment(item)).filter(|item| !item.id.is_empty()).map(|item| item.id.clone());
        let progress = if assessing { "paper.numeric.assessing" } else if extracting { "paper.numeric.extracting" } else if freezing { "paper.numeric.freezing" } else if reporting { "paper.numeric.reporting" } else { "paper.numeric.loading" };
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t(progress))))
            .when_some(prepare, |el, prepare| el.child(prepare))
            .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.ocr_note").to_string()))
            .when_some(id, |el, id| {
                el.child(action_button(SharedString::from(format!("paper-numeric-extract-{id}")), self.t("paper.numeric.extract"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.extract_numeric(id.clone(), cx))))
            })
            .when_some(candidate, |el, candidate| el.child(candidate))
            .when(report_id.is_some(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.frozen_note").to_string())))
            .when_some(freeze_id, |el, assessment_id| {
                el.child(action_button(SharedString::from(format!("paper-numeric-freeze-{assessment_id}")), self.t("paper.numeric.freeze"), ActionKind::Primary, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.freeze_numeric(assessment_id.clone(), cx))))
            })
            .when_some(report_id, |el, assessment_id| {
                el.child(action_button(SharedString::from(format!("paper-numeric-report-{assessment_id}")), self.t("paper.numeric.report"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.load_numeric_report(assessment_id.clone(), false, cx))))
            })
            .when_some(note, |el, note| el.child(div().text_color(chrome.palette.text_muted).child(note)))
            .when_some(values, |el, values| el.child(values))
            .when_some(report, |el, report| el.child(self.numeric_report_view(&report, chrome)))
            .when_some(layout, |el, layout| el.child(layout))
            .into_any_element()
    }

    fn numeric_report_view(&self, report: &NumericReport, chrome: Chrome) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().child(report.title.clone()))
            .children(report.sections.iter().map(|(heading, content)| {
                div()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .child(div().child(heading.clone()))
                    .when(!content.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(content.clone())))
            }))
            .into_any_element()
    }

    fn numeric_values(&self, snapshot: &NumericSnapshot, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chosen = self.values.extraction_index.filter(|index| *index < snapshot.extractions.len()).unwrap_or(snapshot.extractions.len().saturating_sub(1));
        let observed = snapshot.extractions.get(chosen).is_some_and(|item| !item.region_text.is_empty() || !item.page_text.is_empty() || !item.ocr_text.is_empty());
        let candidates_empty = self.chosen_assessment(snapshot).is_none_or(|item| item.candidates.is_empty());
        let observation = self.numeric_observation(snapshot, cx);
        let assessment = self.assessment_rows(snapshot, cx);
        let references = self.numeric_reference_rows(&snapshot.references, busy, cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(observation)
            .child(assessment)
            .when(snapshot.assessments.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.prepare_empty").to_string())))
            .when(!snapshot.assessments.is_empty() && candidates_empty && snapshot.references.is_empty() && !observed, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.empty"))))
            .when(!references.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.reference"))).children(references))
            .into_any_element()
    }

    pub(super) fn numeric_row(&self, value: &super::super::model::NumericValue, chrome: Chrome) -> AnyElement {
        let title = if value.value.is_empty() { value.metric.clone() } else if value.unit.is_empty() { format!("{} {}", value.metric, value.value) } else { format!("{} {} {}", value.metric, value.value, value.unit) };
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().child(title))
            .when(!value.detail.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(value.detail.clone())))
            .when(!value.raw_text.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(value.raw_text.clone())))
            .when_some(self.candidate_origin(value), |el, origin| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(origin)))
            .into_any_element()
    }

    pub(super) fn step_pdf_zoom(&mut self, toward: i8, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_mut() else { return };
        reading.pdf_zoom = page_zoom(reading.pdf_zoom, toward);
        if let Some(citation) = reading.ontology_citation.as_mut() { citation.fit = false; }
        self.focus_generation = self.focus_generation.wrapping_add(1);
        self.remember_place();
        cx.notify();
    }

    pub(super) fn fit_pdf_zoom(&mut self, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_mut() else { return };
        reading.pdf_zoom = PAGE_FIT;
        if let Some(citation) = reading.ontology_citation.as_mut() { citation.fit = true; }
        self.focus_generation = self.focus_generation.wrapping_add(1);
        self.remember_place();
        cx.notify();
    }

    pub(super) fn visible_pdf_pages(&self) -> usize {
        let Some(reading) = self.reading.as_ref() else { return 0 };
        if reading.tex_preview {
            reading.tex.as_ref().and_then(|tex| tex.preview.as_ref()).map(|pdf| pdf.pages.len()).unwrap_or(0)
        } else {
            reading.pdf.as_ref().map(|pdf| pdf.pages.len()).unwrap_or(0)
        }
    }

    pub(super) fn show_pdf_page(&mut self, page: u32, cx: &mut Context<Self>) {
        let count = self.visible_pdf_pages();
        if page >= 1 && usize::try_from(page).unwrap_or(0) <= count {
            let changed = self.reading.as_ref().is_some_and(|reading| reading.pdf_page != page);
            if let Some(reading) = self.reading.as_mut() {
                reading.pdf_page = page;
                reading.focus_span = None;
            }
            self.remember_place();
            if changed { self.touch_object(); }
            self.focus_generation = self.focus_generation.wrapping_add(1);
            self.clear_pdf_action();
            self.clear_page_marks();
            self.copied_figure = None;
            self.saved_figure = None;
            self.interrupt_values();
            if let Some(reading) = self.reading.as_mut() { reading.focus_span = None; reading.focus_regions.clear(); reading.numeric_id = None; reading.numeric = None; reading.numeric_note = None; reading.numeric_busy = false; reading.numeric_extracting = false; reading.numeric_freezing = false; reading.numeric_reporting = false; reading.numeric_report = None; }
            cx.notify();
        }
    }

    pub(super) fn paper_text(&self, paper_id: &str, content: &str, passage: Option<(String, String)>, focus: Option<(usize, usize)>, pdf: Option<&PdfText>, page: u32, checked: bool, cx: &mut Context<Self>) -> AnyElement {
        let _ = checked;
        let tex = self.reading.as_ref().filter(|reading| reading.id == paper_id).and_then(|reading| reading.tex.clone());
        let previewing = self.reading.as_ref().is_some_and(|reading| reading.id == paper_id && reading.tex_preview);
        let bar = tex.as_ref().filter(|tex| tex.preview.is_some() || !tex.entries.is_empty()).map(|tex| self.tex_bar(tex, previewing, cx));
        let html = self.html_panel(cx);
        if let Some(pdf) = pdf.filter(|pdf| !pdf.pages.is_empty()) {
            let page = self.pdf_page(pdf, page, passage, focus, cx);
            let chrome = Chrome::from_app(cx);
            return div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_12))
                .when_some(bar, |el, bar| el.child(bar))
                .child(page)
                .when_some(html, |el, html| el.child(html))
                .into_any_element();
        }
        let title = self.reading.as_ref().filter(|reading| reading.id == paper_id).and_then(|reading| reading.record.as_ref()).map(|paper| paper.title.clone()).unwrap_or_default();
        let section = self.reading.as_ref().filter(|reading| reading.id == paper_id).and_then(|reading| reading.section);
        let (display, outline) = saved_text_outline(content, &title);
        let focused = focus.and_then(|(start, end)| focus_saved_text(content, start, end));
        let has_focus = focused.is_some();
        let outline_bar = (passage.is_none() && !has_focus && outline.len() > 1).then(|| self.outline_bar(&outline, cx));
        let shown = if has_focus || passage.is_some() {
            content.to_string()
        } else if let Some(index) = section {
            outline_section(&display, &outline, index).unwrap_or(display)
        } else {
            display
        };
        let facts = self.saved_text_facts(cx);
        let raw = self.saved_raw_text(content, cx);
        let markdown = (!shown.trim().is_empty()).then(|| self.saved_body(&shown, cx));
        let chrome = Chrome::from_app(cx);
        div()
            .when_some(bar, |el, bar| el.child(bar))
            .child(facts)
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .when_some(outline_bar, |el, outline| el.child(outline))
            .when_some(focused, |el, focused| {
                let lead = focus_lead(&focused.before);
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.source_line").replace("{n}", &focused.line.to_string())))
                    .when(!lead.is_empty(), |el| el.child(div().whitespace_normal().child(lead)))
                    .child(div().whitespace_normal().bg(chrome.palette.accent_soft).text_color(chrome.palette.accent_text).child(focused.matched))
                    .child(div().whitespace_normal().child(focused.after))
            })
            .when(!has_focus, |el| {
                el.when_some(passage, |el, (heading, excerpt)| el.child(div().whitespace_normal().child(if heading.is_empty() { excerpt } else { format!("{heading}\n\n{excerpt}") })))
                    .child(if let Some(body) = markdown { body } else { empty_state(self.t("paper.no_text"), None, chrome).into_any_element() })
            })
            .when_some(raw, |el, raw| el.child(raw))
            .when_some(html, |el, html| el.child(html))
            .into_any_element()
    }

    pub(super) fn source_facts(&self, paper: &PaperRecord, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let source = paper.source.clone();
        let source_id = paper.source_id.clone();
        div()
            .when(!paper.url.is_empty(), |el| {
                let url = paper.url.clone();
                el.child(list_row("paper-inspector-url", self.t("paper.source.url"), Some(url.clone().into()), None, false, None, chrome).when(open_link(&url), |row| {
                    row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() })))
                }))
            })
            .when(!paper.content_digest.is_empty(), |el| el.child(list_row("paper-inspector-digest", self.t("paper.source.digest"), Some(paper.content_digest.clone().into()), None, false, None, chrome)))
            .when(true, |el| {
                let seed = paper.id.clone();
                el.child(
                    action_button("paper-find-related", self.t("paper.discover.find"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.literature_busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.start_discovery(seed.clone(), "related".to_string(), 1, None, cx))),
                )
            })
            .when(needs_full_text(paper), |el| {
                el.child(
                    action_button("paper-fetch-full", self.t(if self.fetching_full { "paper.fetching_full" } else { "paper.fetch_full" }), ActionKind::Ghost, chrome, cx)
                        .disabled(self.fetching_full)
                        .on_click(cx.listener(move |this, _, _, cx| this.fetch_full_text(source.clone(), source_id.clone(), cx))),
                )
            })
            .into_any_element()
    }

    pub(super) fn fetch_full_text(&mut self, source: String, source_id: String, cx: &mut Context<Self>) {
        if self.fetching_full {
            return;
        }
        let body = match save_found_request(&source, &source_id) {
            Ok(body) => body,
            Err(key) => {
                self.error = Some(self.t(key).to_string());
                cx.notify();
                return;
            }
        };
        let Some(generation) = self.reading.as_ref().map(|reading| reading.generation) else { return; };
        self.fetching_full = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/papers", body).map_err(|error| error.to_string())?;
                    parse_paper(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.fetching_full = false;
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation);
                match loaded {
                    Ok(paper) => {
                        this.refresh(cx);
                        if current {
                            this.error = None;
                            this.open_saved_paper(paper.id, cx);
                        }
                    }
                    Err(error) if current => this.error = Some(error),
                    Err(_) => {}
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn hit_label(&self, hit: &PassageHit) -> String {
        let caption = hit_caption(hit);
        let mut parts = Vec::new();
        if !caption.year.is_empty() {
            parts.push(caption.year);
        }
        if let Some(key) = caption.kind_key {
            parts.push(self.t(key).to_string());
        }
        if let Some(page) = caption.page {
            parts.push(self.t("paper.search.page").replace("{n}", &page.to_string()));
        }
        if !caption.heading.is_empty() {
            parts.push(caption.heading);
        }
        parts.join(" · ")
    }

    pub(super) fn marked_excerpt(&self, excerpt: &str, terms: &[String], chrome: Chrome) -> Vec<AnyElement> {
        passage_marks(excerpt, terms)
            .into_iter()
            .map(|(part, marked)| {
                let text = div().child(part);
                if marked { text.bg(chrome.palette.accent_soft).text_color(chrome.palette.accent_text).into_any_element() } else { text.into_any_element() }
            })
            .collect()
    }

    pub(super) fn ask_control(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let button = action_button("paper-ask", self.t("paper.ask"), ActionKind::Ghost, chrome, cx)
            .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::AiSparkles.path()))
            .disabled(self.highlight_busy)
            .on_click(cx.listener(|this, _, _, cx| this.ask_open_paper(cx)))
            .into_any_element();
        #[cfg(feature = "native-probe")]
        return div().relative().flex().self_start().flex_none().child(button).child(self.probe_bounds.probe("ask".into())).into_any_element();
        #[cfg(not(feature = "native-probe"))]
        button
    }

    fn outline_bar(&self, outline: &[super::super::model::TextHeading], cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.contents").to_string()))
            .children(outline.iter().enumerate().map(|(index, heading)| {
                action_button(format!("paper-outline-{index}"), heading.title.clone(), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(reading) = this.reading.as_mut() {
                        reading.section = if reading.section == Some(index) { None } else { Some(index) };
                    }
                    cx.notify();
                }))
            }))
            .into_any_element()
    }

    pub(super) fn pinned_reader_tools(&self, reading: &super::OpenPaper, cx: &mut Context<Self>) -> Option<AnyElement> {
        let locked = reading.passage.as_ref().is_some_and(|hit| hit.page.is_none()) || (reading.focus_quote.is_some() && reading.focus_span.is_none() && reading.passage.is_none());
        let pdf_pages = reading.pdf.as_ref().is_some_and(|pdf| !pdf.pages.is_empty());
        let view = super::super::model::shown_reading(reading.view, reading.tex_preview, pdf_pages, locked);
        let pdf = match view {
            super::super::model::ReadingView::Pdf => reading.pdf.as_ref(),
            super::super::model::ReadingView::Tex => reading.tex.as_ref().and_then(|tex| tex.preview.as_ref()),
            super::super::model::ReadingView::Text | super::super::model::ReadingView::Source => None,
        }?;
        if !super::super::model::pins_reader_tools(view, pdf.pages.len()) {
            return None;
        }
        let count = pdf.pages.len() as u32;
        let current = reading.pdf_page.clamp(1, count.max(1));
        let previous = current.saturating_sub(1).max(1);
        let next = (current + 1).min(count.max(1));
        let previewing = reading.tex_preview;
        let zoom = reading.pdf_zoom;
        let text = pdf.pages.iter().find(|item| item.number == current).map(|item| item.text.clone()).unwrap_or_default();
        let document_id = if previewing { pdf.document_id.clone() } else { pdf.id.clone() };
        let tex_id = if previewing { pdf.id.as_str() } else { "" };
        let can_discuss_page = page_context_request(&reading.id, &document_id, &pdf.file_digest, current, &text, tex_id).is_some();
        let jump = self.pdf_jump(count, cx);
        let notes = pdf.notes.len();
        let capturing = self.page_image.capture;
        let menu = self.page_action_menu(previewing, can_discuss_page, !text.trim().is_empty(), capturing, cx);
        let fisher_button = self.fisher_document(&pdf.file_digest).then(|| self.fisher_select_button(pdf.id.clone(), cx));
        let chrome = Chrome::from_app(cx);
        let on_bar = super::super::model::reader_control_on_bar;
        let page = on_bar(super::super::model::ReaderControl::Page);
        let zoom_on_bar = on_bar(super::super::model::ReaderControl::Zoom);
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(chrome.geo(SPACE_8))
                .when(page, |el| {
                    el.child(action_button("paper-pdf-previous", self.t("paper.pdf.previous"), ActionKind::Ghost, chrome, cx).disabled(current <= 1).on_click(cx.listener(move |this, _, _, cx| this.show_pdf_page(previous, cx))))
                        .child(div().text_color(chrome.palette.text_muted).child(format!("{current} / {count}")))
                        .child(action_button("paper-pdf-next", self.t("paper.pdf.next"), ActionKind::Ghost, chrome, cx).disabled(current >= count).on_click(cx.listener(move |this, _, _, cx| this.show_pdf_page(next, cx))))
                        .child(jump)
                })
                .when(zoom_on_bar, |el| {
                    el.child(action_button("paper-pdf-zoom-out", self.t("paper.pdf.zoom_out"), ActionKind::Ghost, chrome, cx).disabled(page_zoom(zoom, -1) == zoom).on_click(cx.listener(|this, _, _, cx| this.step_pdf_zoom(-1, cx))))
                        .child(action_button("paper-pdf-zoom", self.t("paper.pdf.zoom_level").replace("{n}", &zoom.to_string()), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.fit_pdf_zoom(cx))))
                        .child(action_button("paper-pdf-zoom-in", self.t("paper.pdf.zoom_in"), ActionKind::Ghost, chrome, cx).disabled(page_zoom(zoom, 1) == zoom).on_click(cx.listener(|this, _, _, cx| this.step_pdf_zoom(1, cx))))
                })
                .when(!previewing && on_bar(super::super::model::ReaderControl::Notes), |el| {
                    el.child(
                        action_button(
                            "paper-pdf-notes",
                            format!("{} ({})", self.t("paper.pdf.notes"), notes),
                            if self.page_image.notes_open { ActionKind::Primary } else { ActionKind::Ghost },
                            chrome,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_notes(cx))),
                    )
                })
                .when(!on_bar(super::super::model::ReaderControl::PageAction), |el| el.when_some(menu, |el, menu| el.child(menu)))
                .when_some(fisher_button, |el, button| el.child(button))
                .into_any_element(),
        )
    }

    fn page_action_menu(&self, previewing: bool, can_discuss: bool, has_text: bool, capturing: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let page_text = !previewing && has_text;
        let saved = !previewing;
        if !can_discuss && !page_text && !saved {
            return None;
        }
        let workspace = cx.entity().downgrade();
        let discuss = self.t("paper.pdf.discuss_page").to_string();
        let page_text_label = self.t("paper.pdf.page_text").to_string();
        let capture = self.t(if capturing { "paper.pdf.capture_cancel" } else { "paper.pdf.capture" }).to_string();
        let file = self.t("paper.pdf.file").to_string();
        let chrome = Chrome::from_app(cx);
        Some(
            action_button("paper-pdf-actions", self.t("paper.pdf.actions"), ActionKind::Ghost, chrome, cx)
                .dropdown_menu(move |menu, _, _| {
                    let menu = if can_discuss {
                        let workspace = workspace.clone();
                        let discuss = discuss.clone();
                        menu.item(PopupMenuItem::new(discuss).on_click(move |_, _, cx| {
                            let _ = workspace.update(cx, |this, cx| this.discuss_page(cx));
                        }))
                    } else {
                        menu
                    };
                    let menu = if page_text {
                        let workspace = workspace.clone();
                        let page_text_label = page_text_label.clone();
                        menu.item(PopupMenuItem::new(page_text_label).on_click(move |_, _, cx| {
                            let _ = workspace.update(cx, |this, cx| this.toggle_page_text(cx));
                        }))
                    } else {
                        menu
                    };
                    let menu = if saved {
                        let workspace = workspace.clone();
                        let capture = capture.clone();
                        let file = file.clone();
                        let workspace_file = workspace.clone();
                        menu.item(PopupMenuItem::new(capture).on_click(move |_, _, cx| {
                            let _ = workspace.update(cx, |this, cx| this.toggle_figure_capture(cx));
                        }))
                        .item(PopupMenuItem::new(file).on_click(move |_, _, cx| {
                            let _ = workspace_file.update(cx, |this, cx| this.save_original_pdf(cx));
                        }))
                    } else {
                        menu
                    };
                    menu
                })
                .into_any_element(),
        )
    }

    pub(super) fn show_pdf_action(&mut self, note: String, failed: bool) {
        self.highlight_note = Some(note);
        self.highlight_failed = failed;
    }

    pub(super) fn clear_pdf_action(&mut self) {
        self.highlight_note = None;
        self.highlight_failed = false;
    }

    fn pdf_selection_toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .id("paper-pdf-selection")
            .role(Role::Toolbar)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(chrome.geo(SPACE_8))
            .min_h(px(36.))
            .w_full()
            .flex_shrink_0()
            .px(chrome.geo(SPACE_12))
            .py(chrome.geo(SPACE_4))
            .bg(chrome.palette.surface)
            .border_b_1()
            .border_color(chrome.palette.border)
            .child(
                gpui_kit::component::input::Input::new(&self.highlight_input)
                    .small()
                    .w(px(240.))
                    .min_w(px(128.))
                    .max_w(px(240.)),
            )
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(2.))
                    .child(
                        action_button(
                            "paper-pdf-highlight",
                            self.t("paper.pdf.save_highlight"),
                            ActionKind::Primary,
                            chrome,
                            cx,
                        )
                        .disabled(self.highlight_busy)
                        .on_click(cx.listener(|this, _, _, cx| this.save_highlight(cx))),
                    )
                    .child(
                        action_button(
                            "paper-pdf-discuss",
                            self.t("paper.pdf.discuss"),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .disabled(self.highlight_busy)
                        .on_click(cx.listener(|this, _, _, cx| this.discuss_focus(cx))),
                    )
                    .child(
                        action_button(
                            "paper-pdf-selection-close",
                            self.t("paper.evidence.close"),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.clear_pdf_selection(cx))),
                    ),
            )
            .into_any_element()
    }

    fn pdf_action_notice(&self, note: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        if !super::super::pdf_page::dismisses_pdf_action(self.highlight_failed) {
            return div().text_color(chrome.palette.text_muted).child(note).into_any_element();
        }
        feedback("paper-pdf-action-error", note, "", FeedbackKind::Error, chrome).child(feedback_actions(
            [action_button("paper-pdf-action-dismiss", self.t("error.dismiss"), ActionKind::Ghost, chrome, cx)
                .on_click(cx.listener(|this, _, _, cx| {
                    if super::super::pdf_page::dismisses_pdf_action(this.highlight_failed) {
                        this.clear_pdf_action();
                    }
                    cx.notify();
                }))
                .into_any_element()],
            chrome,
        )).into_any_element()
    }

    fn pdf_page(&self, pdf: &PdfText, page: u32, passage: Option<(String, String)>, focus: Option<(usize, usize)>, cx: &mut Context<Self>) -> AnyElement {
        let count = pdf.pages.len() as u32;
        let current = page.clamp(1, count.max(1));
        let previewing = self.reading.as_ref().is_some_and(|reading| reading.tex_preview);
        let navigable = previewing && self.reading.as_ref().and_then(|reading| reading.tex.as_ref()).is_some_and(|tex| tex.navigable);
        let zoom = self.reading.as_ref().map(|reading| reading.pdf_zoom).unwrap_or(PAGE_FIT);
        let page_image = self.page_canvas(previewing, navigable, pdf.id.clone(), current, zoom, cx);
        let text = pdf.pages.iter().find(|item| item.number == current).map(|item| item.text.clone()).unwrap_or_default();
        let paper_id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
        let document_id = if previewing { pdf.document_id.clone() } else { pdf.id.clone() };
        let tex_id = if previewing { pdf.id.as_str() } else { "" };
        let can_discuss_page = page_context_request(&paper_id, &document_id, &pdf.file_digest, current, &text, tex_id).is_some();
        let page_text = (self.page_image.text_open && !previewing && !text.trim().is_empty()).then(|| self.page_text_block(&text, can_discuss_page, cx));
        let paper = (!previewing).then(|| self.reading.as_ref().and_then(|reading| reading.record.clone())).flatten();
        let download = paper.as_ref().and_then(|paper| self.reader_download(paper, cx));
        let action_note = self.highlight_note.clone().map(|note| self.pdf_action_notice(note, cx));
        let excerpt = passage.as_ref().map(|(_, excerpt)| excerpt.clone());
        let focused = focus.and_then(|(start, end)| focus_saved_text(&text, start, end)).filter(|item| excerpt.as_ref().is_none_or(|excerpt| item.matched.trim() == excerpt.trim()));
        let has_focus = focused.is_some();
        let can_highlight = focused.is_some() && focus.is_some_and(|(start, end)| highlight_locate_request(&pdf.id, &pdf.file_digest, current, start, end).is_some());
        let canvas_ready = page_image.is_some();
        let selection_toolbar = canvas_ready && can_highlight;
        let canvas_toolbar = selection_toolbar.then(|| self.pdf_selection_toolbar(cx));
        let text_toolbar = (!canvas_ready && can_highlight).then(|| self.pdf_selection_toolbar(cx));
        let chrome = Chrome::from_app(cx);
        let choices = self.evidence_choices.clone();
        let choice_total = self.evidence_total;
        let evidence_note = self.evidence_note.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .when_some(evidence_note, |el, note| {
                let page_only = note.page_only;
                let heading = note.heading.clone();
                let before = note.before.clone();
                let quote = note.quote.clone();
                let after = note.after.clone();
                let show_quote = !before.is_empty() || !quote.is_empty() || !after.is_empty();
                el.when(!heading.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(heading)))
                    .when(show_quote, |el| {
                        el.child(div().whitespace_normal().when(!before.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(before.clone()))).when(!quote.is_empty(), |el| el.child(div().bg(chrome.palette.accent_soft).text_color(chrome.palette.accent_text).child(quote.clone()))).when(!after.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(after.clone()))))
                    })
                    .when(page_only, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.evidence.page_only"))))
                    .when(choices.is_empty(), |el| el.child(action_button("paper-evidence-note-close", self.t("paper.evidence.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| { this.evidence_note = None; cx.notify(); }))))
            })
            .when(!choices.is_empty(), |el| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.t(if choices.iter().any(evidence_match) { "paper.evidence.region" } else { "paper.evidence.choose" })))
                    .when(choice_total > choices.len(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.evidence.more").replace("{shown}", &choices.len().to_string()).replace("{total}", &choice_total.to_string()))))
                    .child(action_button("paper-evidence-close", self.t("paper.evidence.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| { this.evidence_choices.clear(); this.evidence_total = 0; this.evidence_note = None; cx.notify(); })))
                    .children(choices.iter().enumerate().map(|(index, focus)| {
                        let page = focus.page;
                        let start = focus.start;
                        let end = focus.end;
                        let rects = focus.rects.clone();
                        action_button(("paper-evidence-choice", index), self.t(if evidence_match(focus) { "paper.evidence.match" } else { "paper.evidence.page" }).replace("{n}", &page.to_string()).replace("{m}", &(index + 1).to_string()), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(reading) = this.reading.as_mut() {
                                reading.pdf_page = page;
                                reading.focus_span = Some((page, start, end));
                                reading.focus_regions = rects.clone();
                            }
                            this.evidence_choices.clear();
                            this.evidence_total = 0;
                            cx.notify();
                        }))
                    }))
            })
            .when(!has_focus, |el| {
                el.when_some(passage, |el, (heading, excerpt)| el.child(div().whitespace_normal().child(if heading.is_empty() { excerpt } else { format!("{heading}\n\n{excerpt}") })))
            })
            .when_some(download, |el, panel| el.child(panel))
            .when_some(canvas_toolbar, |el, toolbar| el.child(toolbar))
            .when_some(page_image, |el, canvas| el.child(canvas))
            .when_some(action_note, |el, note| el.child(note))
            .when_some(page_text, |el, page_text| el.child(page_text))
            .child(if let Some(focused) = focused {
                if canvas_ready {
                    div().into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap(chrome.geo(SPACE_8))
                        .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).child(focused.before))
                        .child(
                            div()
                                .whitespace_normal()
                                .text_size(chrome.text(TYPE_BODY))
                                .bg(chrome.palette.accent_soft)
                                .text_color(chrome.palette.accent_text)
                                .child(focused.matched),
                        )
                        .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).child(focused.after))
                        .when_some(text_toolbar, |el, toolbar| el.child(toolbar))
                        .into_any_element()
                }
            } else if text.trim().is_empty() {
                empty_state(self.t("paper.pdf.empty"), None, chrome).into_any_element()
            } else {
                div().into_any_element()
            })
            .into_any_element()
    }
}
