//! Saved PDF page text for the reader.
use super::super::model::{added_when, annotation_image_path, context_request, decode_shelf, discuss_selection, encode_shelf, evidence_match, figure_download_name, figure_request, focus_saved_text, highlight_locate_request, highlight_request, hit_caption, needs_full_text, numeric_classification_key, numeric_extract_request, numeric_freeze_request, numeric_issue_key, numeric_path, numeric_reference_report_path, numeric_report_path, numeric_status_key, open_link, outline_section, page_context_request, parse_context_id, parse_highlight_regions, parse_numeric_report, parse_numeric_snapshot, parse_paper, parse_pdf, parse_png, passage_marks, pdf_path, quote_focus, reading_question, save_found_request, saved_text_outline, AddedWhen, CompareDraft, NumericReport, NumericSnapshot, PaperLink, PaperRecord, PassageHit, PdfRegion, PdfText, Shelf};
use super::super::pdf_page::{page_zoom, PAGE_FIT};
use super::PaperWorkspace;
use chrono::Datelike;
use gpui_kit::{component::*, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, TYPE_BODY, TYPE_HEADING, action_button, empty_state, list_row};

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub(super) fn stored_shelf() -> Shelf {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-shelf.json")) else {
        return Shelf::new();
    };
    std::fs::read(path).map(|bytes| decode_shelf(&bytes)).unwrap_or_else(|_| Shelf::new())
}

pub(super) fn keep_shelf(shelf: &Shelf) {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-shelf.json")) else {
        return;
    };
    let _ = std::fs::write(path, encode_shelf(shelf));
}

fn today() -> (i32, u32, u32) {
    let date = chrono::Local::now().date_naive();
    (date.year(), date.month(), date.day())
}

impl EventEmitter<PaperLink> for PaperWorkspace {}

impl PaperWorkspace {
    pub(super) fn added_label(&self, fetched_at: &str) -> String {
        let today = today();
        match added_when(fetched_at, today) {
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

    pub(super) fn load_pdf(&mut self, paper_id: String, generation: u64, cx: &mut Context<Self>) {
        let Some(path) = pdf_path(&paper_id) else {
            return;
        };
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
                let (pdf, figure_ids) = match loaded {
                    Ok(pdf) => {
                        let figure_ids = pdf.as_ref().map(|pdf| pdf.notes.iter().filter(|note| note.kind == "figure").map(|note| note.id.clone()).filter(|id| annotation_image_path(id).is_some()).collect()).unwrap_or_default();
                        (pdf, figure_ids)
                    }
                    Err(_) => (None, Vec::new()),
                };
                let located = this.reading.as_ref().is_some_and(|reading| reading.focus_span.is_some());
                let quote = this.reading.as_ref().and_then(|reading| reading.focus_quote.clone()).unwrap_or_default();
                let found = if located { None } else { pdf.as_ref().and_then(|pdf| quote_focus(&pdf.pages, &quote)) };
                let figure_generation = this.reading.as_mut().map(|reading| {
                    reading.pdf_checked = true;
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
                this.note_fisher(cx);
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
        self.highlight_note = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/contexts", body).map_err(|error| error.to_string())?;
                parse_context_id(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                match saved {
                    Ok(context_id) => {
                        if this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                            if let Some(selection) = discuss_selection(&paper_id, &context_id) {
                                let message = reading_question(&prompt, &title, "");
                                let sent = this.t("paper.pdf.discussed").to_string();
                                this.highlight_note = Some(sent);
                                cx.emit(CompareDraft { message, revision, selection: Some(selection) });
                            }
                        }
                    }
                    Err(error) => this.highlight_note = Some(error),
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
        self.highlight_note = None;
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
                match saved {
                    Ok(context_id) => {
                        if this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_for_selection) {
                            if let Some(selection) = discuss_selection(&paper_for_selection, &context_id) {
                                let message = reading_question(&prompt, &title, &quote_for_message);
                                let sent = this.t("paper.pdf.discussed").to_string();
                                this.highlight_note = Some(sent);
                                cx.emit(CompareDraft { message, revision, selection: Some(selection) });
                            }
                        }
                    }
                    Err(error) => this.highlight_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn save_highlight(&mut self, cx: &mut Context<Self>) {
        if self.highlight_busy { return; }
        let note = self.highlight_input.read(cx).value().to_string();
        if note.chars().count() > 4000 {
            self.highlight_note = Some(self.t("paper.pdf.note_long").to_string());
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
        self.highlight_note = None;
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
                match saved {
                    Ok(()) => {
                        let saved = this.t("paper.pdf.highlight_saved").to_string();
                        this.highlight_note = Some(saved);
                        this.page_image.notes_open = true;
                        this.notes = None;
                        if this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                            this.load_pdf(paper_id, generation, cx);
                        }
                    }
                    Err(error) => this.highlight_note = Some(error),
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
        self.highlight_note = None;
        self.page_image.capture = false;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/annotations", body).map_err(|error| error.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                match saved {
                    Ok(_) => {
                        this.highlight_note = Some(this.t("paper.pdf.figure_saved").to_string());
                        this.notes = None;
                        if this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id) {
                            this.load_pdf(paper_id, generation, cx);
                        }
                    }
                    Err(error) => this.highlight_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn save_figure(&mut self, page: u32, id: String, bytes: Vec<u8>, cx: &mut Context<Self>) {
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

    fn load_numeric(&mut self, id: String, cx: &mut Context<Self>) {
        self.interrupt_values();
        let Some(path) = numeric_path(&id) else { return };
        let Some(reading) = self.reading.as_mut() else { return };
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_id = Some(id);
        reading.numeric = None;
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = false;
        reading.numeric_reporting = false;
        reading.numeric_report = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                reading.numeric_busy = false;
                reading.numeric_extracting = false;
                reading.numeric_freezing = false;
                reading.numeric_reporting = false;
                match loaded {
                    Ok(snapshot) => { reading.numeric = Some(snapshot); reading.numeric_note = None; }
                    Err(error) => reading.numeric_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn extract_numeric(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(body) = numeric_extract_request(&id) else { return };
        let Some(path) = numeric_path(&id) else { return };
        let Some(reading) = self.reading.as_mut() else { return };
        if reading.numeric_busy { return; }
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_id = Some(id);
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = true;
        reading.numeric_freezing = false;
        reading.numeric_reporting = false;
        reading.numeric_report = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/numeric/extract", body).map_err(|error| error.to_string())?;
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                reading.numeric_busy = false;
                reading.numeric_extracting = false;
                reading.numeric_freezing = false;
                reading.numeric_reporting = false;
                match loaded {
                    Ok(snapshot) => { reading.numeric = Some(snapshot); reading.numeric_note = None; }
                    Err(error) => reading.numeric_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn freeze_numeric(&mut self, assessment_id: String, cx: &mut Context<Self>) {
        let Some(body) = numeric_freeze_request(&assessment_id) else { return };
        let Some(reading) = self.reading.as_mut() else { return };
        let Some(path) = reading.numeric_id.as_deref().and_then(numeric_path) else { return };
        if reading.numeric_busy { return; }
        let path = path.clone();
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = true;
        reading.numeric_reporting = false;
        reading.numeric_report = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/numeric/freeze", body).map_err(|error| error.to_string())?;
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                reading.numeric_busy = false;
                reading.numeric_freezing = false;
                reading.numeric_reporting = false;
                match loaded {
                    Ok(snapshot) => { reading.numeric = Some(snapshot); reading.numeric_note = None; }
                    Err(error) => reading.numeric_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn load_numeric_report(&mut self, id: String, frozen: bool, cx: &mut Context<Self>) {
        let Some(path) = (if frozen { numeric_reference_report_path(&id) } else { numeric_report_path(&id) }) else { return };
        let Some(reading) = self.reading.as_mut() else { return };
        if reading.numeric_busy { return; }
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = false;
        reading.numeric_reporting = true;
        reading.numeric_report = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_report(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                reading.numeric_busy = false;
                reading.numeric_reporting = false;
                match loaded {
                    Ok(report) => { reading.numeric_report = Some(report); reading.numeric_note = None; }
                    Err(error) => reading.numeric_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn numeric_panel(&self, cx: &mut Context<Self>) -> AnyElement {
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
        let chrome = Chrome::from_app(cx);
        let freeze_id = snapshot.as_ref().filter(|item| item.status == "numeric_ready" && !item.assessment_id.is_empty()).map(|item| item.assessment_id.clone());
        let report_id = snapshot.as_ref().filter(|item| !item.assessment_id.is_empty()).map(|item| item.assessment_id.clone());
        let progress = if assessing { "paper.numeric.assessing" } else if extracting { "paper.numeric.extracting" } else if freezing { "paper.numeric.freezing" } else if reporting { "paper.numeric.reporting" } else { "paper.numeric.loading" };
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t(progress))))
            .when_some(id, |el, id| {
                el.child(action_button(SharedString::from(format!("paper-numeric-extract-{id}")), self.t("paper.numeric.extract"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.extract_numeric(id.clone(), cx))))
            })
            .when_some(candidate, |el, candidate| el.child(candidate))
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
        let status = numeric_status_key(&snapshot.status).map(|key| self.t(key).to_string());
        let classification = numeric_classification_key(&snapshot.classification).map(|key| self.t(key).to_string());
        let observed = !snapshot.region_text.is_empty() || !snapshot.page_text.is_empty() || !snapshot.ocr_text.is_empty();
        let references = self.numeric_reference_rows(&snapshot.references, busy, cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when_some(status, |el, status| el.child(div().text_color(chrome.palette.text_muted).child(status)))
            .children(snapshot.issues.iter().filter_map(|issue| numeric_issue_key(issue).map(|key| div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t(key).to_string()))))
            .when_some(classification, |el, classification| el.child(div().text_color(chrome.palette.text_muted).child(classification)))
            .when(!snapshot.region_text.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.region"))).child(div().whitespace_normal().child(snapshot.region_text.clone())))
            .when(!snapshot.ocr_text.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.ocr"))).child(div().whitespace_normal().child(snapshot.ocr_text.clone())))
            .when(!snapshot.page_text.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.page"))).child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(snapshot.page_text.clone())))
            .when(snapshot.candidates.is_empty() && snapshot.references.is_empty() && !observed, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.empty"))))
            .children(snapshot.candidates.iter().map(|value| self.numeric_row(value, chrome)))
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
            .into_any_element()
    }

    fn step_pdf_zoom(&mut self, toward: i8, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_mut() else { return };
        reading.pdf_zoom = page_zoom(reading.pdf_zoom, toward);
        self.remember_place();
        cx.notify();
    }

    fn fit_pdf_zoom(&mut self, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_mut() else { return };
        reading.pdf_zoom = PAGE_FIT;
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
            if let Some(reading) = self.reading.as_mut() {
                reading.pdf_page = page;
                reading.focus_span = None;
            }
            self.remember_place();
            self.highlight_note = None;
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
            let ask = self.ask_control(cx);
            let chrome = Chrome::from_app(cx);
            return div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_12))
                .child(ask)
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
        let ask = self.ask_control(cx);
        let facts = self.saved_text_facts(cx);
        let raw = self.saved_raw_text(content, cx);
        let markdown = (!shown.trim().is_empty()).then(|| self.saved_body(&shown, cx));
        let chrome = Chrome::from_app(cx);
        div()
            .when_some(bar, |el, bar| el.child(bar))
            .child(ask)
            .child(facts)
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .when_some(outline_bar, |el, outline| el.child(outline))
            .when_some(focused, |el, focused| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.source_line").replace("{n}", &focused.line.to_string())))
                    .child(div().whitespace_normal().child(focused.before))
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
                match loaded {
                    Ok(paper) => {
                        let id = paper.id.clone();
                        this.error = None;
                        this.refresh(cx);
                        this.open_saved_paper(id, cx);
                    }
                    Err(error) => {
                        this.error = Some(error);
                        cx.notify();
                    }
                }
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

    fn ask_control(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        action_button("paper-ask", self.t("paper.ask"), ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(|this, _, _, cx| this.ask_reading(cx)))
            .into_any_element()
    }

    fn ask_reading(&mut self, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_ref() else {
            return;
        };
        let Some(paper) = reading.record.as_ref() else {
            return;
        };
        let excerpt = if let Some(hit) = reading.passage.as_ref().filter(|hit| hit.paper_id == reading.id) {
            hit.content.clone()
        } else if let Some(index) = reading.section {
            let content = paper.content.as_deref().unwrap_or("");
            let (display, outline) = saved_text_outline(content, &paper.title);
            outline_section(&display, &outline, index).unwrap_or_default()
        } else {
            String::new()
        };
        cx.emit(CompareDraft { message: reading_question(self.t("paper.ask.question"), &paper.title, &excerpt), revision: 0, selection: None });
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

    fn pdf_page(&self, pdf: &PdfText, page: u32, passage: Option<(String, String)>, focus: Option<(usize, usize)>, cx: &mut Context<Self>) -> AnyElement {
        let numeric_open = self.reading.as_ref().and_then(|reading| reading.numeric_id.clone());
        let mut numeric_panel = numeric_open.as_ref().map(|_| self.numeric_panel(cx));
        let count = pdf.pages.len() as u32;
        let current = page.clamp(1, count.max(1));
        let previewing = self.reading.as_ref().is_some_and(|reading| reading.tex_preview);
        let navigable = previewing && self.reading.as_ref().and_then(|reading| reading.tex.as_ref()).is_some_and(|tex| tex.navigable);
        let zoom = self.reading.as_ref().map(|reading| reading.pdf_zoom).unwrap_or(PAGE_FIT);
        let page_image = self.page_canvas(previewing, navigable, pdf.id.clone(), current, zoom, cx);
        let jump = self.pdf_jump(count, cx);
        let fisher_button = self.fisher_document(&pdf.file_digest).then(|| self.fisher_select_button(pdf.id.clone(), cx));
        let fisher_panel = self.fisher_status_panel(&pdf.file_digest, cx);
        let mut pcgym_panel = self.pcgym_panel(cx);
        let text = pdf.pages.iter().find(|item| item.number == current).map(|item| item.text.clone()).unwrap_or_default();
        let paper_id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
        let document_id = if previewing { pdf.document_id.clone() } else { pdf.id.clone() };
        let tex_id = if previewing { pdf.id.as_str() } else { "" };
        let can_discuss_page = page_context_request(&paper_id, &document_id, &pdf.file_digest, current, &text, tex_id).is_some();
        let page_text = (self.page_image.text_open && !previewing && !text.trim().is_empty()).then(|| self.page_text_block(&text, can_discuss_page, cx));
        let chrome = Chrome::from_app(cx);
        let previous = current.saturating_sub(1).max(1);
        let next = (current + 1).min(count.max(1));
        let excerpt = passage.as_ref().map(|(_, excerpt)| excerpt.clone());
        let focused = focus.and_then(|(start, end)| focus_saved_text(&text, start, end)).filter(|item| excerpt.as_ref().is_none_or(|excerpt| item.matched.trim() == excerpt.trim()));
        let has_focus = focused.is_some();
        let can_highlight = focused.is_some() && focus.is_some_and(|(start, end)| highlight_locate_request(&pdf.id, &pdf.file_digest, current, start, end).is_some());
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
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        action_button("paper-pdf-previous", self.t("paper.pdf.previous"), ActionKind::Ghost, chrome, cx)
                            .disabled(current <= 1)
                            .on_click(cx.listener(move |this, _, _, cx| this.show_pdf_page(previous, cx))),
                    )
                    .child(div().text_color(chrome.palette.text_muted).child(format!("{current} / {count}")))
                    .child(
                        action_button("paper-pdf-next", self.t("paper.pdf.next"), ActionKind::Ghost, chrome, cx)
                            .disabled(current >= count)
                            .on_click(cx.listener(move |this, _, _, cx| this.show_pdf_page(next, cx))),
                    )
                    .child(jump)
                    .child(
                        action_button("paper-pdf-zoom-out", self.t("paper.pdf.zoom_out"), ActionKind::Ghost, chrome, cx)
                            .disabled(page_zoom(zoom, -1) == zoom)
                            .on_click(cx.listener(|this, _, _, cx| this.step_pdf_zoom(-1, cx))),
                    )
                    .child(
                        action_button("paper-pdf-zoom", self.t("paper.pdf.zoom_level").replace("{n}", &zoom.to_string()), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(|this, _, _, cx| this.fit_pdf_zoom(cx))),
                    )
                    .child(
                        action_button("paper-pdf-zoom-in", self.t("paper.pdf.zoom_in"), ActionKind::Ghost, chrome, cx)
                            .disabled(page_zoom(zoom, 1) == zoom)
                            .on_click(cx.listener(|this, _, _, cx| this.step_pdf_zoom(1, cx))),
                    )
                    .when(can_discuss_page, |el| el.child(action_button("paper-pdf-discuss-page", self.t("paper.pdf.discuss_page"), ActionKind::Ghost, chrome, cx).disabled(self.highlight_busy).on_click(cx.listener(|this, _, _, cx| this.discuss_page(cx)))))
                    .when(!previewing && !text.trim().is_empty(), |el| el.child(action_button("paper-pdf-page-text", self.t("paper.pdf.page_text"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.toggle_page_text(cx)))))
                    .when(!previewing, |el| {
                        let capturing = self.page_image.capture;
                        el.child(action_button("paper-pdf-capture", self.t(if capturing { "paper.pdf.capture_cancel" } else { "paper.pdf.capture" }), ActionKind::Ghost, chrome, cx).disabled(self.highlight_busy).on_click(cx.listener(|this, _, _, cx| this.toggle_figure_capture(cx))))
                            .child(action_button("paper-pdf-file", self.t("paper.pdf.file"), ActionKind::Ghost, chrome, cx).disabled(self.highlight_busy).on_click(cx.listener(|this, _, _, cx| this.save_original_pdf(cx))))
                            .child(action_button("paper-pdf-notes", format!("{} ({})", self.t("paper.pdf.notes"), pdf.notes.len()), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.toggle_notes(cx))))
                    })
                    .when_some(fisher_button, |el, button| el.child(button)),
            )
            .when_some(fisher_panel, |el, panel| el.child(panel))
            .when_some(page_image, |el, canvas| el.child(canvas))
            .when_some(self.highlight_note.clone(), |el, note| el.child(div().text_color(chrome.palette.text_muted).child(note)))
            .when_some(page_text, |el, page_text| el.child(page_text))
            .child(if let Some(focused) = focused {
                div()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).child(focused.before))
                    .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).bg(chrome.palette.accent_soft).text_color(chrome.palette.accent_text).child(focused.matched))
                    .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).child(focused.after))
                    .when(can_highlight, |el| el.child(gpui_kit::component::input::Input::new(&self.highlight_input).small()).child(action_button("paper-pdf-highlight", self.t("paper.pdf.save_highlight"), ActionKind::Primary, chrome, cx).disabled(self.highlight_busy).on_click(cx.listener(|this, _, _, cx| this.save_highlight(cx)))).child(action_button("paper-pdf-discuss", self.t("paper.pdf.discuss"), ActionKind::Ghost, chrome, cx).disabled(self.highlight_busy).on_click(cx.listener(|this, _, _, cx| this.discuss_focus(cx)))).child(action_button("paper-pdf-selection-close", self.t("paper.evidence.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.clear_pdf_selection(cx)))))
                    .into_any_element()
            } else if text.trim().is_empty() {
                empty_state(self.t("paper.pdf.empty"), None, chrome).into_any_element()
            } else {
                div().into_any_element()
            })
            .when(self.page_image.notes_open && !previewing && pdf.notes.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.pdf.no_notes").to_string())))
            .when(self.page_image.notes_open && pdf.notes.iter().any(|item| item.page != current), |el| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.pdf.other_notes"))).children(pdf.notes.iter().filter(|item| item.page != current).map(|item| {
                    let page = item.page;
                    let source = if item.quote.is_empty() { item.note.as_str() } else { item.quote.as_str() };
                    let preview = source.chars().take(80).collect::<String>();
                    let preview = if preview.is_empty() { self.t(if item.kind == "figure" { "paper.pdf.figure" } else { "paper.pdf.highlight" }).to_string() } else { preview };
                    let row = list_row(SharedString::from(format!("paper-note-{}", item.id)), preview, Some(SharedString::from(self.t("paper.evidence.page").replace("{n}", &page.to_string()))), None, false, None, chrome);
                    let reachable = pdf.pages.iter().any(|saved| saved.number == page);
                    row.when(reachable, |el| el.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.show_pdf_page(page, cx))))
                }))
            })
            .when(self.page_image.notes_open && pdf.notes.iter().any(|item| item.page == current), |el| el.child(gpui_kit::component::input::Input::new(&self.matrix.column).small()))
            .children(pdf.notes.iter().filter(|item| self.page_image.notes_open && item.page == current).map(|item| {
                let label = if item.kind == "figure" { self.t("paper.pdf.figure") } else { self.t("paper.pdf.highlight") };
                div()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .pl(chrome.geo(SPACE_12))
                    .border_l_1()
                    .border_color(chrome.palette.border)
                    .child(div().text_color(chrome.palette.text_muted).child(label))
                    .when(item.kind == "figure", |el| {
                        let image = self.reading.as_ref().and_then(|reading| reading.figures.iter().find(|(id, _)| id == &item.id).map(|(_, bytes)| bytes.clone()));
                        let figure_id = item.id.clone();
                        let copied = self.copied_figure.as_deref() == Some(item.id.as_str());
                        let saved = self.saved_figure.as_ref().filter(|(id, _)| id == &item.id).map(|(_, name)| name.clone());
                        let page = item.page;
                        el.when_some(image, |el, bytes| {
                            let download_bytes = bytes.clone();
                            let download_id = figure_id.clone();
                            el.child(img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes.clone()))).max_w_full().max_h(px(220.)).object_fit(gpui_kit::ObjectFit::Contain))
                                .child(action_button(SharedString::from(format!("paper-figure-copy-{}", figure_id)), self.t("paper.pdf.copy_image"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                                    let image = gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes.clone());
                                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_image(&image));
                                    this.copied_figure = Some(figure_id.clone());
                                    cx.notify();
                                })))
                                .child(action_button(SharedString::from(format!("paper-figure-save-{}", download_id)), self.t("paper.pdf.download"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.save_figure(page, download_id.clone(), download_bytes.clone(), cx))))
                                .when(copied, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.pdf.copied"))))
                                .when_some(saved, |el, name| el.child(div().text_color(chrome.palette.text_muted).child(name)))
                        })
                        .child(action_button(SharedString::from(format!("paper-numeric-{}", item.id)), self.t("paper.numeric.values"), ActionKind::Ghost, chrome, cx).disabled(self.reading.as_ref().is_some_and(|reading| reading.numeric_busy)).on_click({
                            let annotation_id = item.id.clone();
                            cx.listener(move |this, _, _, cx| this.load_numeric(annotation_id.clone(), cx))
                        }))
                        .when(numeric_open.as_deref() == Some(item.id.as_str()), |el| el.child(numeric_panel.take().unwrap_or_else(|| div().into_any_element())))
                    })
                    .when(item.kind == "highlight" && super::super::pcgym::pcgym_policy(&item.quote).is_some(), |el| {
                        let annotation_id = item.id.clone();
                        let quote = item.quote.clone();
                        el.child(action_button(SharedString::from(format!("paper-pcgym-open-{}", item.id)), self.t("paper.pcgym.verify"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_pcgym(annotation_id.clone(), quote.clone(), cx))))
                            .when(self.pcgym.annotation.as_deref() == Some(item.id.as_str()), |el| el.child(pcgym_panel.take().unwrap_or_else(|| div().into_any_element())))
                    })
                    .when(!item.quote.is_empty(), |el| el.child(div().whitespace_normal().child(item.quote.clone())))
                    .when(!item.note.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(item.note.clone())))
                    .child({
                        let annotation_id = item.id.clone();
                        action_button(SharedString::from(format!("paper-matrix-add-{}", item.id)), self.t("paper.matrix.add"), pero_theme::ActionKind::Ghost, chrome, cx)
                            .disabled(self.matrix.adding)
                            .on_click(cx.listener(move |this, _, _, cx| this.add_to_matrix(annotation_id.clone(), cx)))
                    })
            }))
            .into_any_element()
    }
}
