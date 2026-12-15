#[path = "app_location.rs"]
mod app_location;
#[path = "literature.rs"]
mod literature;
#[path = "literature_thumb.rs"]
mod literature_thumb;
#[path = "inspector.rs"]
mod inspector;
#[path = "research.rs"]
mod research;
#[path = "report_answers.rs"]
mod report_answers;
#[cfg(feature = "native-probe")] #[path = "native_probe.rs"] mod native_probe;
#[path = "pdf_text.rs"]
mod pdf_text;
#[path = "pdf_canvas.rs"]
mod pdf_canvas;
#[path = "pdf_notes.rs"]
mod pdf_notes;
#[path = "reader_ask.rs"]
mod reader_ask;
#[path = "compare.rs"]
mod compare;
#[path = "programs.rs"]
mod programs;
#[path = "tex.rs"]
mod tex;
#[path = "bundles.rs"]
mod bundles;
#[path = "resource_fact.rs"]
mod resource_fact;
#[path = "clone_request.rs"]
mod clone_request;
#[path = "source_report_view.rs"]
mod source_report_view;
#[path = "assets.rs"]
mod assets;
#[path = "html.rs"]
mod html;
#[path = "html_review.rs"]
mod html_review;
#[path = "import.rs"]
mod import;
#[path = "research_link.rs"]
mod research_link;
#[path = "numeric.rs"]
mod numeric;
#[path = "download.rs"]
mod download;
#[path = "library_list.rs"]
mod library_list;
#[path = "search_hits.rs"]
mod search_hits;
#[path = "saved_text.rs"]
mod saved_text;
#[path = "pdf_jump.rs"]
mod pdf_jump;
#[path = "fisher_panel.rs"]
mod fisher_panel;
#[path = "pcgym_panel.rs"]
mod pcgym_panel;
#[path = "pcgym_environment.rs"]
mod pcgym_environment;
#[path = "reader_session.rs"]
mod reader_session;
#[path = "results.rs"] mod results; #[path = "records.rs"] mod records; #[path = "watch.rs"] mod watch; #[path = "data_links.rs"] mod data_links; #[path = "figure_place.rs"] mod figure_place; #[path = "report_cite.rs"] mod report_cite; #[path = "program_budget.rs"] mod program_budget; #[path = "program_claim.rs"] mod program_claim; #[path = "program_usage.rs"] mod program_usage; #[path = "program_papers.rs"] mod program_papers; #[path = "original_page.rs"] mod original_page; #[path = "reading_view.rs"] mod reading_view; #[path = "library_object.rs"] mod library_object; #[path = "layout_runtime.rs"] mod layout_runtime; #[path = "numeric_prepare.rs"] mod numeric_prepare;
#[derive(Clone, Copy)]
enum RecordKind { Keep, Report, Study }
use super::model::{
    content_kind_key, cycle_status, library_refresh_notice, library_retained, open_paper, paper_api_path,
    fetched_year, open_link, paper_rows, parse_library, parse_paper, parse_search, program_seed, search_retained, shelf_count, shelf_counts, source_name, status_key, status_of, PaperLink,
    ContentKind, LibrarySnapshot, NamedRecord, PaperRecord, PaperSort, PassageHit,
    SavedSearch, Shelf, ShelfFilter, ShelfStatus, SourceName, WorkspaceTab,
};
use gpui_kit::{
    component::{
        input::{Input, InputEvent, InputState, TextareaState},
        *,
    },
    prelude::*,
    *,
};
use pero_theme::{
    ActionKind, Chrome, READER_MAX_WIDTH, SPACE_12, SPACE_16, SPACE_24, SPACE_8, TYPE_BODY,
    TYPE_HEADING, action_button, empty_state, feedback, feedback_actions, inspector_page,
    library_header, list_row, list_surface, search_field, segmented_option, segmented_track,
};
struct OpenPaper {
    id: String,
    generation: u64,
    record: Option<PaperRecord>,
    error: Option<String>,
    passage: Option<PassageHit>,
    pdf: Option<super::model::PdfText>, pin_document: Option<String>, pin_digest: Option<String>,
    pdf_page: u32,
    pdf_zoom: u16,
    pdf_checked: bool, pdf_error: Option<String>,
    tex: Option<super::model::TexOverview>,
    tex_preview: bool, view: Option<super::model::ReadingView>, section: Option<usize>, authors_open: bool, raw_text: bool, figures: Vec<(String, Vec<u8>)>, figure_generation: u64, focus_quote: Option<String>, focus_span: Option<(u32, usize, usize)>, focus_regions: Vec<super::model::PdfRegion>, numeric_id: Option<String>, numeric: Option<super::model::NumericSnapshot>, numeric_note: Option<String>, numeric_busy: bool, numeric_extracting: bool, numeric_freezing: bool, numeric_reporting: bool, numeric_report: Option<super::model::NumericReport>,
}

pub(crate) struct PaperWorkspace { #[cfg(feature = "native-probe")] probe_bounds: crate::view_bounds::ViewBounds,
    locale: String,
    loading: bool,
    error: Option<String>, pin_error: Option<String>, shelf_unsaved: bool,
    library_loaded: bool,
    library: LibrarySnapshot,
    shelf: Shelf,
    filter: ShelfFilter,
    sort: PaperSort,
    preview: Option<String>,
    author_paper: Option<String>,
    summary: Option<inspector::PaperAbstract>,
    summary_generation: u64,
    notes: Option<inspector::PaperNotes>,
    notes_generation: u64,
    ask_input: Entity<InputState>,
    ask_paper: Option<String>,
    ask_clear: bool, ask_focus: bool,
    tab: WorkspaceTab,
    reading: Option<OpenPaper>,
    records_open: bool,
    queued_ask: bool, return_results: bool, return_compare: bool, matrix_open: bool, favorites_open: bool, hit_preview: bool,
    matrix_focus: Option<String>,
    load_generation: u64,
    read_generation: u64, focus_generation: u64, pin_open: Option<(String, u32)>,
    query: Entity<InputState>,
    hits: Option<SavedSearch>,
    search_error: Option<String>,
    search_detail: Option<String>,
    searching: bool,
    search_generation: u64,
    import_open: bool, search_query_pending: bool, import_focus_pending: bool, discover_focus_pending: bool,
    importing: bool,
    fetching_full: bool,
    import_error: Option<String>,
    import_mode: import::ImportMode,
    import_kind: ContentKind,
    import_title: Entity<InputState>,
    import_url: Entity<InputState>,
    import_content: Entity<TextareaState>,
    link: research_link::LinkDesk,
    fields_locale: String,
    found_query: Entity<InputState>, discover_query: String, import_query: String,
    literature: Option<super::model::LiteratureSearch>, import_found: Option<super::model::LiteratureSearch>,
    discovery: Option<super::model::OpenDiscovery>,
    literature_error: Option<String>, import_search_error: Option<String>, discovery_notice: Option<&'static str>, add_error: Option<(String, String)>,
    literature_busy: bool, literature_importing: bool, literature_source: Option<&'static str>, import_source: Option<&'static str>, literature_order: super::model::LiteratureOrder, import_order: super::model::LiteratureOrder, literature_full_text: bool, literature_details: Option<String>,
    literature_generation: u64,
    literature_thumbs: std::collections::HashMap<String, Option<Vec<u8>>>,
    literature_thumb_busy: std::collections::HashSet<String>,
    adding: Option<String>,
    record: Option<research::OpenRecord>,
    record_generation: u64,
    selected: Vec<String>,
    comparing: bool, bundle: Option<bundles::OpenBundle>, bundle_generation: u64,
    programs: programs::ProgramDesk, html: html::HtmlDesk, object_revision: u64, matrix: research::MatrixDesk, tex_busy: bool, tex_note: Option<String>, tex_log: Option<String>, tex_failed: bool, tex_load_failed: bool, tex_main: String, tex_details: bool, tex_nav: Option<tex::TexNav>, highlight_busy: bool, fisher_busy: bool, fisher_annotation: Option<String>, fisher_status: Option<super::fisher::FisherStatus>, fisher_error: Option<String>, fisher: fisher_panel::FisherDesk, pcgym: pcgym_panel::PcgymDesk, highlight_note: Option<String>, highlight_input: Entity<InputState>, page_input: Entity<InputState>, copied_figure: Option<String>, saved_figure: Option<(String, String)>, matrix_reason: Entity<InputState>, matrix_value: Entity<InputState>, matrix_quote: Entity<InputState>, matrix_quote_next: Entity<InputState>, matrix_busy: bool, matrix_note: Option<String>, evidence_choices: Vec<super::model::QuoteFocus>, evidence_total: usize, evidence_note: Option<super::model::EvidenceContext>, values: numeric::ValueDesk, page_image: pdf_canvas::PageImage, files: download::FileDesk, results: results::ResultDesk, revisions: records::RevisionDesk, queries: data_links::QueryDesk, source_reports: source_report_view::SourceReportDesk, figure: figure_place::FigureDesk,
    #[allow(dead_code)]
    subscriptions: Vec<Subscription>,
}

impl PaperWorkspace {
    pub(crate) fn open(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx));
        let import_title = cx.new(|cx| InputState::new(window, cx));
        let import_url = cx.new(|cx| InputState::new(window, cx));
        let import_content = cx.new(|cx| TextareaState::new(window, cx));
        let found_query = cx.new(|cx| InputState::new(window, cx)); let highlight_input = cx.new(|cx| InputState::new(window, cx)); let page_input = cx.new(|cx| InputState::new(window, cx)); let ask_input = cx.new(|cx| InputState::new(window, cx)); let matrix_reason = cx.new(|cx| InputState::new(window, cx)); let matrix_value = cx.new(|cx| InputState::new(window, cx)); let matrix_quote = cx.new(|cx| InputState::new(window, cx)); let matrix_quote_next = cx.new(|cx| InputState::new(window, cx));
        let fisher = fisher_panel::FisherDesk::open(window, cx);
        let pcgym = pcgym_panel::PcgymDesk::open(window, cx);
        let results = results::ResultDesk::open(window, cx); let revisions = records::RevisionDesk::open(window, cx); let queries = data_links::QueryDesk::open(window, cx); let source_reports = source_report_view::SourceReportDesk::open(window, cx);
        let result_query = results.query.clone(); let programs = programs::ProgramDesk::open(window, cx); let paper_query = programs.paper_query.clone();
        let link = research_link::LinkDesk::open(window, cx);
        let link_url = link.url.clone();
        let mut subscriptions = vec![
            cx.subscribe(&query, |this, input, event, cx| {
                match event {
                    InputEvent::PressEnter { .. } => {
                        let text = input.read(cx).value().to_string();
                        this.search_saved(text, cx);
                    }
                    InputEvent::Change => {
                        let current = input.read(cx).value().trim().to_string();
                        if this.hits.as_ref().is_some_and(|hits| hits.query != current) {
                            this.hits = None; this.hit_preview = false;
                            this.search_error = None;
                            this.search_detail = None;
                        }
                        cx.notify();
                    }
                    _ => {}
                }
            }),
            cx.subscribe(&import_title, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&import_url, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&import_content, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&found_query, |this, input, event, cx| match event {
                InputEvent::PressEnter { .. } => {
                    let text = input.read(cx).value().to_string();
                    this.search_literature(text, cx);
                }
                InputEvent::Change => cx.notify(),
                _ => {}
            }),
        ];
        subscriptions.push(cx.subscribe(&link_url, |this, _, event, cx| match event {
            InputEvent::PressEnter { .. } => this.submit_link(cx),
            InputEvent::Change => this.edit_link_url(cx),
            _ => {}
        }));
        subscriptions.push(cx.subscribe(&result_query, |_, _, _: &InputEvent, cx| cx.notify())); subscriptions.push(cx.subscribe(&paper_query, |_, _, _: &InputEvent, cx| cx.notify()));
        subscriptions.push(cx.subscribe(&ask_input, |this, _, event, cx| match event {
            InputEvent::PressEnter { .. } => this.ask_paper(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        }));
        subscriptions.push(cx.subscribe(&page_input, |this, input, event, cx| match event {
            InputEvent::PressEnter { .. } => {
                let typed = input.read(cx).value().to_string();
                this.jump_typed_page(&typed, cx);
            }
            InputEvent::Change => cx.notify(),
            _ => {}
        }));
        for input in [fisher.tolerance.clone(), fisher.lower.clone(), fisher.upper.clone()] {
            subscriptions.push(cx.subscribe(&input, |this, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    this.fisher.confirmed = false;
                    cx.notify();
                }
            }));
        }
        let mut workspace = Self {
            locale: "en".into(),
            loading: false,
            error: None, pin_error: None, shelf_unsaved: false,
            library_loaded: false,
            library: LibrarySnapshot::default(),
            shelf: pdf_text::stored_shelf(),
            filter: ShelfFilter::All,
            sort: PaperSort::Recent,
            preview: None,
            author_paper: None,
            summary: None,
            summary_generation: 0,
            notes: None,
            notes_generation: 0,
            ask_input,
            ask_paper: None,
            ask_clear: false, ask_focus: false,
            tab: WorkspaceTab::Library,
            reading: None, records_open: false, queued_ask: false, return_results: false, return_compare: false, matrix_open: false, favorites_open: false, hit_preview: false, matrix_focus: None,
            load_generation: 0,
            read_generation: 0, focus_generation: 0, pin_open: None,
            query,
            hits: None,
            search_error: None,
            search_detail: None,
            searching: false,
            search_generation: 0,
            import_open: false, search_query_pending: false, import_focus_pending: false, discover_focus_pending: false,
            importing: false,
            fetching_full: false,
            import_error: None,
            import_mode: import::ImportMode::Find,
            import_kind: ContentKind::FullText,
            import_title,
            import_url,
            import_content,
            link,
            fields_locale: String::new(),
            found_query, discover_query: String::new(), import_query: String::new(),
            literature: None, import_found: None,
            discovery: None,
            literature_error: None, import_search_error: None, discovery_notice: None, add_error: None,
            literature_busy: false, literature_importing: false, literature_source: None, import_source: None, literature_order: super::model::LiteratureOrder::Relevance, import_order: super::model::IMPORT_LITERATURE_ORDER, literature_full_text: false, literature_details: None,
            literature_generation: 0,
            literature_thumbs: std::collections::HashMap::new(),
            literature_thumb_busy: std::collections::HashSet::new(),
            adding: None,
            record: None,
            record_generation: 0,
            selected: Vec::new(),
            comparing: false, bundle: None, bundle_generation: 0,
            #[cfg(feature = "native-probe")] probe_bounds: Default::default(),
            programs, html: html::HtmlDesk::empty(), object_revision: 1, matrix: research::MatrixDesk::open(window, cx), tex_busy: false, tex_note: None, tex_log: None, tex_failed: false, tex_load_failed: false, tex_main: String::new(), tex_details: false, tex_nav: None, highlight_busy: false, fisher_busy: false, fisher_annotation: None, fisher_status: None, fisher_error: None, fisher, pcgym, highlight_note: None, highlight_input, page_input, copied_figure: None, saved_figure: None, matrix_reason, matrix_value, matrix_quote, matrix_quote_next, matrix_busy: false, matrix_note: None, evidence_choices: Vec::new(), evidence_total: 0, evidence_note: None, values: numeric::ValueDesk::open(window, cx), page_image: pdf_canvas::PageImage::empty(cx), files: download::FileDesk::idle(), results, revisions, queries, source_reports, figure: figure_place::FigureDesk::open(),
            subscriptions,
        };
        workspace.refresh(cx);
        workspace
    }

    pub(crate) fn set_locale(&mut self, locale: &str, cx: &mut Context<Self>) {
        let locale = pero_contracts::i18n::normalize(locale).to_string();
        if self.locale != locale {
            self.locale = locale;
            cx.notify();
        }
    }

    fn t(&self, key: &str) -> &'static str {
        pero_contracts::i18n::text(&self.locale, key)
    }

    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.loading = true;
        self.error = None;
        self.load_generation += 1;
        let generation = self.load_generation;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps
                        .app_api("paper-agent", "GET", "/api/library", Vec::new())
                        .map_err(|error| error.to_string())?;
                    parse_library(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.load_generation != generation {
                    return;
                }
                this.loading = false;
                match loaded {
                    Ok(library) => {
                        this.library = library;
                        this.library_loaded = true;
                        this.object_revision = this.object_revision.saturating_add(1).max(1);
                        this.error = None;
                    }
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn search_saved(&mut self, query: String, cx: &mut Context<Self>) {
        let query = query.trim().to_string();
        if query.is_empty() || self.searching {
            return;
        }
        self.searching = true;
        self.search_error = None;
        self.search_generation += 1;
        let generation = self.search_generation;
        let body = serde_json::json!({"query": query}).to_string().into_bytes();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps
                        .app_api("paper-agent", "POST", "/api/library/search", body)
                        .map_err(|error| error.to_string())?;
                    parse_search(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.search_generation != generation {
                    return;
                }
                this.searching = false;
                match loaded {
                    Ok(hits) => {
                        let current = this.query.read(cx).value().trim().to_string();
                        if current == hits.query {
                            this.hits = Some(hits);
                            this.search_error = None;
                            this.search_detail = None;
                        }
                    }
                    Err(error) => this.search_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn open_passage(&mut self, hit: PassageHit, cx: &mut Context<Self>) {
        let id = hit.paper_id.clone();
        self.open_saved_paper(id.clone(), cx); self.hit_preview = self.reading.as_ref().is_some_and(|reading| reading.id == id);
        if let Some(reading) = self.reading.as_mut() { if let Some(page) = hit.page { reading.pdf_page = page; } if let (Some(page), Some(start), Some(end)) = (hit.page, hit.start, hit.end) { reading.focus_span = Some((page, start, end)); } reading.passage = Some(hit); }
        self.locate_open_passage(cx);
    }

    fn open_saved_paper(&mut self, id: String, cx: &mut Context<Self>) {
        let pin = self.pin_open.take();
        self.pin_error = None;
        let Some(path) = paper_api_path(&id) else {
            return;
        };
        self.set_shelf(open_paper(&self.shelf, &id)); self.highlight_note = None; self.fisher_busy = false; self.fisher_annotation = None; self.fisher_status = None; self.fisher_error = None; self.reset_fisher_form(); self.reset_pcgym(); self.tex_note = None; self.tex_log = None; self.tex_failed = false; self.tex_load_failed = false; self.tex_main.clear(); self.tex_details = false; self.tex_nav = None; self.copied_figure = None; self.saved_figure = None; self.evidence_choices.clear(); self.evidence_total = 0; self.evidence_note = None; self.figure.clear(); self.queued_ask = false; self.hit_preview = false;
        self.bundle = None; self.values.layout_mark = None;
        if self.reading.is_none() { self.return_compare = self.comparing; self.return_results = !self.comparing && self.tab == WorkspaceTab::Results; }
        if !self.return_results { self.tab = WorkspaceTab::Library; }
        self.comparing = false;
        self.preview = Some(id.clone());
        self.read_generation += 1; self.touch_object();
        let generation = self.read_generation;
        self.leave_import(cx);
        self.record = None;
        self.reading = Some(OpenPaper { id: id.clone(), generation, record: None, error: None, passage: None, pdf: None, pin_document: pin.as_ref().map(|(document, _)| document.clone()), pin_digest: None, pdf_page: pin.as_ref().map(|(_, page)| *page).unwrap_or(1), pdf_zoom: super::pdf_page::PAGE_FIT, pdf_checked: false, pdf_error: None, tex: None, tex_preview: false, view: pin.as_ref().map(|_| super::model::ReadingView::Pdf), section: None, authors_open: false, raw_text: false, figures: Vec::new(), figure_generation: 0, focus_quote: None, focus_span: None, focus_regions: Vec::new(), numeric_id: None, numeric: None, numeric_note: None, numeric_busy: false, numeric_extracting: false, numeric_freezing: false, numeric_reporting: false, numeric_report: None });
        self.load_pdf(id.clone(), generation, cx);
        self.load_html(id.clone(), generation, cx);
        self.load_tex(id.clone(), generation, true, cx); if !self.revisions.loaded { self.load_revisions(cx); }
        let apps = crate::native::apps(); let requested = id;
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    parse_paper(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation);
                if !current { return; }
                let arrived = match loaded {
                    Ok(paper) => { let same = paper.id == requested; let mismatch = this.t("paper.paper.mismatch").to_string(); if let Some(reading) = this.reading.as_mut() { if same { reading.record = Some(paper); reading.error = None; } else { reading.record = None; reading.error = Some(mismatch); } } same }
                    Err(error) => { if let Some(reading) = this.reading.as_mut() { reading.error = Some(error); } false }
                };
                if arrived { this.touch_object(); }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn research_from_reading(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.reading.as_ref().map(|reading| reading.id.clone()) else { return };
        self.programs.seeds = program_seed(&self.programs.seeds, &id);
        self.programs.draft = true;
        self.programs.open = None;
        self.programs.form_error = None;
        if self.programs.request_id.is_empty() {
            self.programs.request_id = uuid::Uuid::new_v4().to_string();
        }
        self.select_tab(WorkspaceTab::Programs, cx);
    }

    fn select_tab(&mut self, tab: WorkspaceTab, cx: &mut Context<Self>) {
        if tab == WorkspaceTab::Discover { self.note_discover_focus(); } self.tab = tab;
        self.reading = None; self.records_open = false; self.queued_ask = false; self.return_results = false; self.return_compare = false; self.hit_preview = false; self.touch_object();
        self.record = None;
        self.comparing = false;
        self.bundle = None; self.values.layout_mark = None;
        if tab != WorkspaceTab::Library {
            self.leave_import(cx);
            self.interrupt_link();
        }
        if tab == WorkspaceTab::Results && !self.matrix.loaded { self.load_matrix(cx); }
        if tab == WorkspaceTab::Results && !self.revisions.loaded { self.load_revisions(cx); }
        if tab == WorkspaceTab::Programs && !self.programs.loaded {
            self.load_programs(cx);
        }
        cx.notify();
    }

    fn cycle_preview(&mut self, id: &str, cx: &mut Context<Self>) {
        let next = cycle_status(status_of(&self.shelf, id));
        let mut shelf = self.shelf.clone();
        shelf.insert(id.to_string(), next);
        self.set_shelf(shelf);
        cx.notify();
    }

    fn set_shelf(&mut self, shelf: Shelf) {
        self.shelf_unsaved = !pdf_text::keep_shelf(&shelf);
        if !self.shelf_unsaved { self.shelf = shelf; }
    }

    fn source_label(&self, source: &str) -> String {
        match source_name(source) {
            SourceName::LocalPdf => self.t("paper.source.local_pdf").to_string(),
            SourceName::Imported => self.t("paper.source.imported").to_string(),
            SourceName::Known(name) => name.to_string(),
            SourceName::Raw(name) => name.to_string(),
        }
    }

    fn relation_label(&self, relation: &str) -> String {
        match relation {
            "related" => self.t("paper.relation.related").to_string(),
            "references" => self.t("paper.relation.references").to_string(),
            "citing" => self.t("paper.relation.citing").to_string(),
            other => other.to_string(),
        }
    }
}

impl Render for PaperWorkspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_placeholders(window, cx); self.sync_search_query(window, cx); self.sync_link_field(window, cx); self.sync_import_focus(window, cx); self.sync_discover_focus(window, cx);
        self.sync_ask(window, cx);
        self.hold_html_page(cx);
        self.restore_html_scroll(window);
        self.restore_pdf_scroll(window);
        self.ensure_html_page(window, cx);
        self.ensure_page_image(cx);
        self.ensure_abstract(cx);
        self.ensure_notes(cx);
        let wide = f32::from(window.viewport_size().width) >= 1100.;
        let reading = self.reading.is_some() || self.record.is_some();
        let library_error = (!reading).then(|| self.error.clone()).flatten();
        let (background, foreground) = {
            let chrome = Chrome::from_app(cx);
            (chrome.palette.bg, chrome.palette.text)
        };
        #[cfg(feature = "native-probe")] let bounds_probe = { self.probe_bounds.clear(); Some(self.probe_bounds.probe("workspace".into())) };
        #[cfg(not(feature = "native-probe"))] let bounds_probe = None::<gpui::AnyElement>;
        div().relative().children(bounds_probe).id("paper-workspace").capture_key_down(cx.listener(Self::search_key))
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .min_h_0()
            .min_w_0()
            .bg(background)
            .text_color(foreground)
            .child(self.header(cx))
            .on_drop(cx.listener(|this, paths: &gpui::ExternalPaths, _, cx| {
                let Some(path) = import::dropped_pdf(paths.paths()) else { return };
                this.start_pdf_import(path, cx);
            }))
            .when_some(self.import_status(cx), |el, status| el.child(status))
            .when(self.shelf_unsaved, |el| { let chrome = Chrome::from_app(cx); el.child(div().px(chrome.geo(SPACE_16)).text_color(chrome.palette.error).child(self.t("paper.shelf.unsaved"))) })
            .when(!reading, |el| el.child(self.tabs(window, cx)))
            .when_some(library_error, |el, error| el.child(self.load_error(error, cx))).when_some(self.pin_error.clone(), |el, error| { let chrome = Chrome::from_app(cx); el.child(div().px(chrome.geo(SPACE_16)).whitespace_normal().text_color(chrome.palette.error).child(error)) }).when_some(library_refresh_notice(self.loading, self.library_loaded), |el, key| { let chrome = Chrome::from_app(cx); el.child(div().px(chrome.geo(SPACE_16)).text_color(chrome.palette.text_muted).child(self.t(key))) })
            .child(self.body(wide, f32::from(window.viewport_size().width) >= 760., cx)).child(self.figure_panel(cx))
    }
}
impl PaperWorkspace {
    fn sync_placeholders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.fields_locale == self.locale {
            return;
        }
        let search = self.t("paper.search.placeholder");
        let title = self.t("paper.import.title");
        let url = self.t("paper.import.url_label");
        let content = self.t("paper.import.content");
        self.query.update(cx, |state, cx| state.set_placeholder(search, window, cx));
        self.import_title.update(cx, |state, cx| state.set_placeholder(title, window, cx));
        self.import_url.update(cx, |state, cx| state.set_placeholder(url, window, cx));
        self.import_content.update(cx, |state, cx| state.set_placeholder(content, window, cx));
        let found = self.t("paper.literature.placeholder");
        self.found_query.update(cx, |state, cx| state.set_placeholder(found, window, cx));
        let link_url = self.t("paper.import.link_placeholder");
        self.link.url.update(cx, |state, cx| state.set_placeholder(link_url, window, cx));
        self.ask_input.update(cx, |state, cx| state.set_placeholder(self.t("paper.ask.placeholder"), window, cx));
        let column_label = self.t("paper.matrix.column"); self.matrix.column.update(cx, |state, cx| { state.set_placeholder(column_label, window, cx); if state.value().trim().is_empty() { state.set_value(column_label, window, cx); } }); self.results.query.update(cx, |state, cx| state.set_placeholder(self.t("paper.results.search"), window, cx)); self.source_reports.title.update(cx, |state, cx| state.set_placeholder(self.t("paper.source_report.title_field"), window, cx)); self.source_reports.note.update(cx, |state, cx| state.set_placeholder(self.t("paper.source_report.interpretation"), window, cx)); self.highlight_input.update(cx, |state, cx| state.set_placeholder(self.t("paper.pdf.note"), window, cx)); self.page_input.update(cx, |state, cx| state.set_placeholder(self.t("paper.pdf.jump"), window, cx)); self.fisher.tolerance.update(cx, |state, cx| state.set_placeholder(self.t("paper.fisher.tolerance"), window, cx)); self.fisher.lower.update(cx, |state, cx| state.set_placeholder(self.t("paper.fisher.lower"), window, cx)); self.fisher.upper.update(cx, |state, cx| state.set_placeholder(self.t("paper.fisher.upper"), window, cx)); self.pcgym.seed.update(cx, |state, cx| state.set_placeholder(self.t("paper.pcgym.seed"), window, cx)); self.pcgym.tolerance.update(cx, |state, cx| state.set_placeholder(self.t("paper.pcgym.tolerance"), window, cx)); self.pcgym.lower.update(cx, |state, cx| state.set_placeholder(self.t("paper.pcgym.lower"), window, cx)); self.pcgym.upper.update(cx, |state, cx| state.set_placeholder(self.t("paper.pcgym.upper"), window, cx)); self.matrix_reason.update(cx, |state, cx| state.set_placeholder(self.t("paper.report.reason"), window, cx)); self.matrix_value.update(cx, |state, cx| state.set_placeholder(self.t("paper.report.value"), window, cx)); self.matrix_quote.update(cx, |state, cx| state.set_placeholder(self.t("paper.report.quote"), window, cx)); self.matrix_quote_next.update(cx, |state, cx| state.set_placeholder(self.t("paper.report.quote_next"), window, cx)); self.programs.paper_query.update(cx, |state, cx| state.set_placeholder(self.t("paper.program.find"), window, cx)); self.programs.question.update(cx, |state, cx| state.set_placeholder(self.t("paper.program.question_example"), window, cx)); self.programs.scope.update(cx, |state, cx| state.set_placeholder(self.t("paper.program.scope_example"), window, cx));
        self.place_values(window, cx);
        self.fields_locale = self.locale.clone();
    }

    fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let title = if self.comparing {
            self.t("paper.compare.title")
        } else if let Some(reading) = &self.reading {
            reading.record.as_ref().map(|paper| paper.title.as_str()).unwrap_or(self.t("paper.loading"))
        } else if let Some(detail) = self.bundle.as_ref().and_then(|open| open.detail.as_ref()) {
            detail.title.as_str()
        } else if self.bundle.is_some() {
            self.t("paper.bundle.title")
        } else if let Some(record) = &self.record {
            if let Some(report) = &record.report {
                report.title.as_str()
            } else if let Some(study) = &record.study {
                study.question.as_str()
            } else {
                record.title.as_str()
            }
        } else {
            match self.tab {
                WorkspaceTab::Library => match self.filter {
                    ShelfFilter::All => self.t("paper.library"),
                    ShelfFilter::Status(status) => self.t(status_key(status)),
                },
                WorkspaceTab::Discover => self.t("paper.discover"),
                WorkspaceTab::Results => self.t("paper.results"),
                WorkspaceTab::Programs => self.t("paper.programs"),
            }
        };
        let back_key = if self.return_compare { "paper.compare.title" } else if self.return_results { "paper.results" } else { "paper.back" };
        let focused = self.reading.is_some() || self.record.is_some() || self.comparing || self.bundle.is_some();
        let actions = div().flex().items_center().gap(chrome.geo(SPACE_8)).when(focused, |el| {
            el.child(
                action_button("paper-back", self.t(back_key), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.close_focus(cx))),
            )
            .when(self.reading.is_some(), |el| {
                let loading = self.reading.as_ref().is_some_and(|reading| reading.record.is_none() && reading.error.is_none());
                el.child(
                    action_button("paper-reader-research", self.t("paper.programs"), ActionKind::Ghost, chrome, cx)
                        .disabled(loading)
                        .on_click(cx.listener(|this, _, _, cx| this.research_from_reading(cx))),
                )
                .child(action_button("paper-reader-records", self.t("paper.notes.record"), if self.records_open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).disabled(loading).on_click(cx.listener(|this, _, _, cx| { this.records_open = !this.records_open; if this.records_open && !this.revisions.loaded { this.load_revisions(cx); } cx.notify(); })))
            })
        }).child(
            action_button(
                "paper-add",
                self.t(if self.import_open { "paper.import.cancel" } else { "paper.import.open" }),
                ActionKind::Ghost,
                chrome,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                if this.import_open { this.leave_import(cx); } else { this.enter_import(cx); }
                this.reading = None; this.records_open = false; this.queued_ask = false; this.return_results = false; this.return_compare = false; this.touch_object();
                this.import_error = None;
                if this.import_open {
                    this.import_mode = import::ImportMode::Find;
                    this.tab = WorkspaceTab::Library;
                    this.record = None;
                    this.comparing = false;
                    this.bundle = None;
                } else {
                    this.interrupt_link();
                }
                cx.notify();
            })),
        ).when(self.selected.len() >= 2 && !focused, |el| {
            el.child(
                action_button("paper-compare-open", self.t("paper.compare.title"), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.comparing = true;
                        this.reading = None; this.records_open = false; this.queued_ask = false; this.return_results = false; this.return_compare = false; this.touch_object();
                        this.record = None;
                        cx.notify();
                    })),
            )
        }).child(
            action_button("paper-refresh", self.t("paper.refresh"), ActionKind::Ghost, chrome, cx)
                .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::Refresh.path()))
                .disabled(self.loading)
                .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
        );
        library_header("paper-header", title, None, Some(actions.into_any_element()), chrome).into_any_element()
    }

    fn tabs(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let tabs = [
            (WorkspaceTab::Library, "paper.library"),
            (WorkspaceTab::Discover, "paper.discover"),
            (WorkspaceTab::Results, "paper.results"),
            (WorkspaceTab::Programs, "paper.programs"),
        ];
        div()
            .id("paper-tabs")
            .flex_shrink_0()
            .px(chrome.geo(SPACE_16))
            .pb(chrome.geo(SPACE_8))
            .flex()
            .gap(chrome.geo(SPACE_8))
            .children(tabs.into_iter().enumerate().map(|(index, (tab, key))| {
                let (button, _) = pero_theme::pane_view_tab(("paper-tab", index), self.t(key), self.tab == tab, chrome, window, cx);
                button.on_click(cx.listener(move |this, _, _, cx| this.select_tab(tab, cx)))
            }))
            .into_any_element()
    }

    fn load_error(&self, error: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div().px(chrome.geo(SPACE_16)).child(
            feedback("paper-load-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)
                .when_some(library_retained(self.library_loaded), |note, key| note.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t(key))))
                .child(feedback_actions(
                    [action_button("paper-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                        .disabled(self.loading)
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx)))
                        .into_any_element()],
                    chrome,
                )),
        )
        .into_any_element()
    }

    fn body(&self, wide: bool, beside: bool, cx: &mut Context<Self>) -> AnyElement {
        if let Some(reading) = &self.reading {
            return self.reading_with_hits(reading, beside, cx);
        }
        if self.record.is_some() {
            return self.record_body(cx);
        }
        if self.loading && self.library.papers.is_empty() && self.error.is_none() {
            let chrome = Chrome::from_app(cx);
            return div()
                .px(chrome.geo(SPACE_24))
                .py(chrome.geo(SPACE_16))
                .text_color(chrome.palette.text_muted)
                .child(self.t("paper.loading"))
                .into_any_element();
        }
        match self.tab {
            WorkspaceTab::Library => self.library_body(wide, cx),
            WorkspaceTab::Discover => self.discover_body(cx),
            WorkspaceTab::Results => self.results_body(cx),
            WorkspaceTab::Programs => self.programs_body(beside, cx),
        }
    }

    fn library_body(&self, wide: bool, cx: &mut Context<Self>) -> AnyElement {
        if let Some(screen) = self.library_screen(cx) { return screen; }
        if super::model::library_unavailable(self.library_loaded, self.error.is_some()) { return div().into_any_element(); }
        let rows = paper_rows(&self.library.papers, &self.shelf, self.filter, self.sort);
        let selected = rows.iter().find(|row| Some(&row.paper.id) == self.preview.as_ref()).or(rows.first());
        let show_hits = self.hits.is_some(); let hide_papers = super::model::library_search_hides_papers(self.searching, self.search_error.is_some(), show_hits);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(self.search_bar(cx))
            .when(!hide_papers && !show_hits, |el| el.child(self.filters(cx)))
            .child(if show_hits { self.hit_list(cx) } else if hide_papers { self.search_wait(cx) } else { self.saved_library(&rows, selected.map(|row| row.paper.id.as_str()), wide, cx) })
            .when(!hide_papers && !show_hits && !self.library.favorites.is_empty(), |el| el.child(self.library_favorites(cx)))
            .into_any_element()
    }

    fn search_wait(&self, cx: &mut Context<Self>) -> AnyElement { let chrome = Chrome::from_app(cx); let key = super::model::library_search_notice(self.searching); div().px(chrome.geo(SPACE_16)).text_color(chrome.palette.text_muted).when_some(key, |el, key| el.child(self.t(key))).into_any_element() }

    fn search_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let query = self.query.read(cx).value().to_string();
        let retained = search_retained(self.hits.is_some());
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_16))
            .pb(chrome.geo(SPACE_8))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        div().flex_1().min_w_0().child(
                            search_field(Input::new(&self.query).small().cleanable(true), chrome).w_full(),
                        ),
                    )
                    .child(
                        action_button("paper-search", self.t(if self.searching { "paper.search.loading" } else { "paper.search.action" }), ActionKind::Primary, chrome, cx)
                            .disabled(self.searching || query.trim().is_empty())
                            .on_click(cx.listener(|this, _, _, cx| {
                                let query = this.query.read(cx).value().to_string();
                                this.search_saved(query, cx);
                            })),
                    ),
            )
            .when_some(self.search_error.clone(), |el, error| {
                el.child(
                    feedback("paper-search-error", self.t("paper.search.failed"), error, pero_theme::FeedbackKind::Error, chrome)
                        .when_some(retained, |note, key| note.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t(key))))
                        .child(feedback_actions(
                            [action_button("paper-search-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                                .disabled(self.searching || query.trim().is_empty())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let query = this.query.read(cx).value().to_string();
                                    this.search_saved(query, cx);
                                }))
                                .into_any_element()],
                            chrome,
                        )),
                )
            })
            .into_any_element()
    }

    fn filters(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let counts = shelf_counts(&self.library.papers, &self.shelf);
        let filters = [
            (ShelfFilter::All, "paper.filter.all"),
            (ShelfFilter::Status(ShelfStatus::Reading), "paper.status.reading"),
            (ShelfFilter::Status(ShelfStatus::ToRead), "paper.status.to_read"),
            (ShelfFilter::Status(ShelfStatus::Reviewed), "paper.status.reviewed"),
        ];
        let sorts = [(PaperSort::Recent, "paper.sort.recent"), (PaperSort::Title, "paper.sort.title")];
        div()
            .flex_shrink_0()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_16))
            .pb(chrome.geo(SPACE_8))
            .child(segmented_track(chrome).children(filters.into_iter().enumerate().map(|(index, (filter, key))| {
                let label = match shelf_count(filter, counts) {
                    Some(count) => format!("{} ({count})", self.t(key)),
                    None => self.t(key).to_string(),
                };
                segmented_option(("paper-filter", index), label, self.filter == filter, chrome, cx).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.filter = filter;
                        cx.notify();
                    }),
                )
            })))
            .child(segmented_track(chrome).children(sorts.into_iter().enumerate().map(|(index, (sort, key))| {
                segmented_option(("paper-sort", index), self.t(key), self.sort == sort, chrome, cx).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.sort = sort;
                        cx.notify();
                    }),
                )
            })))
            .into_any_element()
    }

    fn inspector(&self, paper: &PaperRecord, status: ShelfStatus, wide: bool, cx: &mut Context<Self>) -> AnyElement {
        let facts = self.source_facts(paper, cx);
        let abstract_text = self.abstract_panel(&paper.id, cx);
        let ask = self.ask_panel(&paper.id, cx);
        let related = self.related_panel(&paper.id, cx);
        let workspace = self.workspace_panel(&paper.id, cx);
        let notes = self.notes_panel(&paper.id, cx);
        let files = self.file_panel(paper, cx);
        let authors = self.inspector_authors(&paper.id, &paper.authors, cx);
        let chrome = Chrome::from_app(cx);
        let (read_id, status_id, compare_id) = (paper.id.clone(), paper.id.clone(), paper.id.clone());
        let compared = self.selected.iter().any(|id| id == &paper.id);
        let added = self.added_label(&paper.fetched_at);
        let source = self.source_label(&paper.source);
        let source = match fetched_year(&paper.fetched_at) {
            Some(year) => format!("{source} · {year}"),
            None => source,
        };
        inspector_page("paper-inspector", chrome)
            .when(wide, |el| el.w(px(360.)).flex_shrink_0().border_l_1().border_color(chrome.palette.border))
            .child(div().whitespace_normal().text_size(chrome.text(TYPE_HEADING)).child(paper.title.clone()))
            .child(authors)
            .child(list_row(
                "paper-inspector-source",
                source,
                Some(self.t(content_kind_key(paper.resource_kind.as_deref(), &paper.content_kind)).into()),
                None,
                false,
                None,
                chrome,
            ))
            .when(!added.is_empty(), |el| el.child(list_row("paper-inspector-added", added, None, None, false, None, chrome)))
            .child(facts)
            .child(abstract_text)
            .child(ask)
            .child(related)
            .child(workspace)
            .child(notes)
            .child(files)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        action_button("paper-read", self.t(if status == ShelfStatus::ToRead { "paper.notes.open" } else { "paper.read.continue" }), ActionKind::Primary, chrome, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(read_id.clone(), cx))),
                    )
                    .when(paper.source != "local-pdf" && open_link(&paper.url), |row| {
                        let url = paper.url.clone();
                        row.child(
                            action_button("paper-inspector-original", self.t("paper.inspector.original"), ActionKind::Ghost, chrome, cx)
                                .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))),
                        )
                    })
                    .child(
                        action_button("paper-inspector-status", self.t(status_key(status)), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.cycle_preview(&status_id, cx))),
                    )
                    .child(
                        action_button(
                            "paper-inspector-compare",
                            self.t(if compared { "paper.compare.remove" } else { "paper.compare.select" }),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_compare(compare_id.clone(), cx))),
                    ),
            )
            .into_any_element()
    }

    fn named_body(&self, list_id: &'static str, records: &[NamedRecord], empty_key: &str, relation: bool, opens: RecordKind, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .id(list_id)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_16))
            .when(records.is_empty() && self.error.is_none(), |el| el.child(empty_state(self.t(empty_key), None, chrome)))
            .child(list_surface(chrome).children(records.iter().enumerate().map(|(index, record)| {
                let id = record.id.clone();
                let title = record.title.clone();
                let mut trailing = if relation { self.relation_label(&record.trailing) } else { record.trailing.clone() };
                if record.page > 0 {
                    if !trailing.is_empty() {
                        trailing.push_str(" · ");
                    }
                    trailing.push_str(&record.page.to_string());
                }
                list_row(
                    ("paper-named", index),
                    record.title.clone(),
                    Some(trailing).filter(|value| !value.is_empty()).map(SharedString::from),
                    None,
                    self.preview.as_deref() == Some(record.id.as_str()),
                    None,
                    chrome,
                )
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    match opens {
                        RecordKind::Report => this.open_report(id.clone(), title.clone(), cx),
                        RecordKind::Study => this.open_study(id.clone(), title.clone(), cx),
                        RecordKind::Keep => this.open_discovery(id.clone(), cx),
                    }
                }))
            })))
            .into_any_element()
    }

    fn reading_body(&self, reading: &OpenPaper, cx: &mut Context<Self>) -> AnyElement {
        let body = if let Some(error) = &reading.error {
            let chrome = Chrome::from_app(cx);
            feedback("paper-read-error", self.t("paper.load_failed"), error.clone(), pero_theme::FeedbackKind::Error, chrome)
                .child(feedback_actions(
                    [action_button("paper-read-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                        .on_click({
                            let id = reading.id.clone();
                            cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx))
                        })
                        .into_any_element()],
                    chrome,
                ))
                .into_any_element()
        } else if let Some(paper) = &reading.record {
            self.reading_surface(reading, paper, cx)
        } else {
            let chrome = Chrome::from_app(cx);
            div().text_color(chrome.palette.text_muted).child(self.t("paper.loading")).into_any_element()
        };
        let history = self.paper_history(reading.id.as_str(), cx); let records = self.revision_panel(Some(reading.id.as_str()), cx); let matrix = self.records_open.then(|| self.records_matrix(cx)).flatten(); let chrome = Chrome::from_app(cx);
        div()
            .id("paper-reading")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.html.scroll)
            .on_scroll(cx.listener(|this, _, _, _| this.note_html_scroll()))
            .on_key_down(cx.listener(Self::reading_key))
            .flex()
            .justify_center()
            .bg(chrome.palette.surface)
            .child(
                div()
                    .w_full()
                    .max_w(chrome.geo(READER_MAX_WIDTH))
                    .px(chrome.geo(SPACE_24))
                    .py(chrome.geo(SPACE_16))
                    .text_size(chrome.text(TYPE_BODY))
                    .child(body).when(self.records_open, |el| el.child(action_button("paper-records-close", self.t("paper.record.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| { this.records_open = false; cx.notify(); }))).child(records).child(history).when_some(matrix, |el, matrix| el.child(matrix))),
            )
            .into_any_element()
    }
}

pub(super) fn prose(content: &str, chrome: Chrome) -> Div {
    let blocks = content.replace("\r\n", "\n");
    div().flex().flex_col().gap(chrome.geo(SPACE_12)).children(blocks.split("\n\n").filter_map(|paragraph| {
        let paragraph = paragraph.trim();
        if paragraph.is_empty() {
            return None;
        }
        let heading = paragraph.lines().next().and_then(|line| line.trim().strip_prefix('#'));
        Some(if let Some(heading) = heading {
            div()
                .text_size(chrome.text(TYPE_HEADING))
                .child(heading.trim_start_matches('#').trim().to_string())
                .into_any_element()
        } else {
            div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).child(paragraph.to_string()).into_any_element()
        })
    }))
}
