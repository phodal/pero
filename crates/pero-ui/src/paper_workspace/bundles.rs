//! Saved paper-resource bundles from the library.
use super::super::model::{asset_download_targets, bundle_path, open_link, parse_bundle, parse_pdf_download, parse_source_download, parse_source_comparison, parse_source_files, parse_source_image, parse_source_page, parse_tex_location, source_can_browse, source_file_blocked, source_image_request, source_mark, pdf_compare_choices, pdf_download_request, pdf_download_targets, source_compare_request, source_download_request, source_download_targets, source_list_request, source_offset_request, source_read_request, tex_line_request, tex_locate_path, BundleDetail, BundleResource, PaperLink, PaperRow, PdfAction, PdfDownload, PdfJobStatus, SourceComparison, SourceDownload, SourceFile, SourceJobStatus, SourcePage};
#[path = "pdf_receipt.rs"]
mod pdf_receipt;
#[path = "source_receipt.rs"]
mod source_receipt;
use super::{PaperWorkspace, import::ImportMode};
use pero_chat_ui::assets::UiIcon;
use gpui_kit::{component::{Disableable, Icon}, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_4, SPACE_8, SPACE_12, TYPE_CAPTION, action_button, empty_state, feedback, feedback_actions, list_row};

#[derive(Clone)]
pub(super) struct OpenBundle {
    pub(super) id: String,
    pub(super) generation: u64,
    pub(super) detail: Option<BundleDetail>,
    error: Option<String>,
    downloads: Vec<PdfDownload>,
    downloads_error: Option<String>,
    downloads_busy: bool,
    sources: Vec<SourceDownload>,
    sources_error: Option<String>,
    pub(super) assets: Vec<super::super::model::AssetDownload>,
    pub(super) assets_error: Option<String>,
    pub(super) assets_busy: bool,
    pub(super) open_files: Option<String>,
    pub(super) details: Vec<String>,
    files: Vec<SourceFile>,
    limits: Vec<String>,
    archive: String,
    pub(super) shown: Option<String>,
    notice: String,
    pub(super) source_mark: Option<(String, u32)>,
    file_page: Option<SourcePage>,
    preview: Option<Vec<u8>>,
    comparison: Option<SourceComparison>,
    pub(super) compared_pdf: Option<String>,
    pub(super) files_error: Option<String>,
    file_retry: Option<source_receipt::SourceBrowseRetry>,
    pub(super) files_busy: bool,
    source_batch: Vec<String>,
    source_queue: Vec<String>,
    pdf_queue: Vec<String>,
    asset_queue: Vec<String>,
    pub(super) clone_revision: u64,
    pub(super) clone_ready: Vec<String>,
    pdf_facts: Option<String>,
    source_facts: Option<String>,
    pub(super) asset_facts: Option<String>,
    files_expanded: Option<bool>,
    evidence_expanded: bool,
}

impl PaperWorkspace {
    pub(super) fn library_screen(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.import_open {
            return Some(self.import_form(cx));
        }
        if self.comparing {
            return Some(self.compare_body(cx));
        }
        self.bundle.as_ref().map(|_| self.bundle_body(cx))
    }

    pub(super) fn close_focus(&mut self, cx: &mut Context<Self>) {
        if self.reading.is_some() && (self.bundle.is_some() || self.record.is_some()) && !self.record_with_paper() {
            self.reading = None; self.touch_object();
            cx.notify();
            return;
        }
        let tab = if self.return_results { super::super::model::WorkspaceTab::Results } else { super::super::model::WorkspaceTab::Library };
        let restore_compare = self.return_compare;
        self.select_tab(tab, cx);
        if restore_compare { self.comparing = true; cx.notify(); }
    }

    pub(super) fn saved_library(&self, rows: &[PaperRow], selected: Option<&str>, library_split: bool, cx: &mut Context<Self>) -> AnyElement {
        let chosen = self.preview.as_deref().and_then(|id| rows.iter().find(|row| row.paper.id == id));
        let inspector = chosen.map(|row| self.inspector(row.paper, row.status, library_split, cx));
        if !library_split {
            // A stacked split leaves both scrolling panes unreadable on a small window.
            // The existing Close preview action returns to the catalog.
            return inspector.unwrap_or_else(|| self.paper_list(rows, selected, false, cx));
        }
        div()
            .flex().flex_1().min_h_0().min_w_0().items_stretch()
            .child(div().flex_1().min_w_0().min_h_0()
                .when(inspector.is_some(), |el| el.min_w(px(super::layout_split::LIBRARY_LIST_MIN)))
                .child(self.paper_list(rows, selected, inspector.is_some(), cx)))
            .when(inspector.is_some(), |el| el.child(div().mx(px(12.)).flex_shrink_0()
                .child(self.split_handle(super::layout_split::PaperResizeSplit::LibraryInspector, cx))))
            .children(inspector)
            .into_any_element()
    }

    pub(super) fn open_bundle(&mut self, id: String, cx: &mut Context<Self>) {
        self.open_bundle_with(id, Vec::new(), Vec::new(), Vec::new(), cx);
    }

    pub(super) fn open_bundle_with(&mut self, id: String, sources: Vec<String>, pdfs: Vec<String>, assets: Vec<String>, cx: &mut Context<Self>) {
        let Some(path) = bundle_path(&id) else {
            return;
        };
        self.bundle_generation += 1;
        let generation = self.bundle_generation;
        self.tab = super::super::model::WorkspaceTab::Library;
        self.filter = super::super::model::ShelfFilter::All;
        self.close_records(cx);
        self.reading = None; self.queued_ask = false; self.return_results = false; self.return_compare = false; self.hit_preview = false; self.touch_object();
        self.record = None;
        self.comparing = false;
        self.leave_import(cx);
        self.interrupt_link();
        self.bundle = Some(OpenBundle { id, generation, detail: None, error: None, downloads: Vec::new(), downloads_error: None, downloads_busy: false, sources: Vec::new(), sources_error: None, assets: Vec::new(), assets_error: None, assets_busy: false, open_files: None, details: Vec::new(), files: Vec::new(), limits: Vec::new(), archive: String::new(), shown: None, notice: String::new(), source_mark: None, file_page: None, preview: None, comparison: None, compared_pdf: None, files_error: None, file_retry: None, files_busy: false, source_batch: sources.clone(), source_queue: sources, pdf_queue: pdfs, asset_queue: assets, clone_revision: 1, clone_ready: Vec::new(), pdf_facts: None, source_facts: None, asset_facts: None, files_expanded: None, evidence_expanded: false });
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    parse_bundle(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let floor = this.object_revision.saturating_add(1);
                let Some(open) = this.bundle.as_mut() else {
                    return;
                };
                if open.generation != generation {
                    return;
                }
                match loaded {
                    Ok(detail) => {
                        open.detail = Some(detail);
                        open.clone_revision = floor.max(open.clone_revision.saturating_add(1));
                        open.clone_ready.clear();
                        open.error = None;
                        open.downloads.clear();
                        open.downloads_error = None;
                        open.sources.clear();
                        open.sources_error = None;
                        open.assets.clear();
                        open.assets_error = None;
                        open.open_files = None;
                        open.files.clear();
                        open.limits.clear(); open.archive.clear(); open.shown = None;
                        open.file_page = None;
                        open.preview = None;
                        open.notice.clear();
                        open.comparison = None; open.compared_pdf = None;
                        open.files_error = None; open.file_retry = None;
                    }
                    Err(error) => open.error = Some(error),
                }
                let ready = this.bundle.as_ref().is_some_and(|open| open.generation == generation && open.detail.is_some());
                if ready {
                    this.keep_download_queues();
                    this.load_pdf_status(cx);
                    this.load_asset_status(cx);
                    this.load_source_reports(cx);
                } else {
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn open_linked_paper(&mut self, id: String, cx: &mut Context<Self>) {
        let bundle = self.bundle.clone();
        self.open_saved_paper(id, cx);
        self.bundle = bundle;
    }

    fn bundle_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = self.bundle.as_ref() else { return div().into_any_element(); };
        let resources = open.detail.as_ref().map(|detail| self.bundle_resources(detail, cx));
        let disclosures = open.detail.as_ref().map(|detail| self.bundle_disclosures(open, detail, cx));
        let chrome = Chrome::from_app(cx);
        let import = action_button("paper-collection-import", self.t("paper.home.import"), ActionKind::Ghost, chrome, cx)
            .h(px(35.)).border_color(chrome.palette.border)
            .icon(Icon::default().path(UiIcon::Plus.path()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.bundle = None;
                this.enter_import(cx);
                this.import_mode = ImportMode::Find;
                this.import_error = None;
                cx.notify();
            })).into_any_element();
        let title = open.detail.as_ref().map(|detail| detail.title.clone())
            .or_else(|| self.library.bundles.iter().find(|bundle| bundle.id == open.id).map(|bundle| bundle.title.clone()));
        div().id("paper-bundle").flex().flex_col().flex_1().min_h_0().min_w_0()
            .child(super::paper_chrome::paper_page_header("paper-bundle-heading", self.t("paper.nav.collections"), [import], chrome))
            .child(div().id("paper-bundle-scroll").flex_1().flex().flex_col().min_h_0().min_w_0().overflow_y_scroll()
                .child(div().flex().flex_col().min_w_0().flex_shrink_0().rounded(px(12.)).border_1()
                    .border_color(chrome.palette.border).bg(chrome.palette.surface).p(px(24.)).gap(px(13.))
                    .child(div().flex().items_center().gap(px(7.)).text_color(chrome.palette.text_muted).text_size(px(13.))
                        .child(Icon::default().path(UiIcon::Folder.path()).size(px(16.)))
                        .child(self.t("paper.bundle.title")))
                    .when_some(title, |el, title| el.child(div().text_size(px(22.)).whitespace_normal()
                        .font_weight(FontWeight::SEMIBOLD).child(title)))
                    .when_some(open.error.clone(), |el, error| el.child(
                        feedback("paper-bundle-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                            [action_button("paper-bundle-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                                let Some(id) = this.bundle.as_ref().map(|open| open.id.clone()) else { return; };
                                this.open_bundle(id, cx);
                            })).into_any_element()],
                            chrome,
                        ))
                    ))
                    .when(open.detail.is_none() && open.error.is_none(), |el| el.child(self.t("paper.loading")))
                    .children(resources)
                    .children(disclosures)))
            .into_any_element()
    }

    fn bundle_disclosures(&self, open: &OpenBundle, detail: &BundleDetail, cx: &mut Context<Self>) -> AnyElement {
        let file_jobs = !detail.pdf_download_ids.is_empty() || !detail.source_download_ids.is_empty() || !detail.download_ids.is_empty();
        let forced_open = open.open_files.is_some() || open.downloads_error.is_some() || open.sources_error.is_some() || open.assets_error.is_some();
        let files_open = forced_open || open.files_expanded.unwrap_or(file_jobs);
        let evidence_open = open.evidence_expanded;
        let downloads = files_open.then(|| [
            Some(self.pdf_downloads(cx)), Some(self.source_downloads(cx)),
            open.open_files.as_ref().map(|_| self.source_files(cx)), Some(self.asset_downloads(cx)),
        ]);
        let evidence = evidence_open.then(|| self.source_report_panel(cx));
        let chrome = Chrome::from_app(cx);
        let files_label = if file_jobs { self.t("paper.bundle.files") } else { self.t("paper.bundle.files_unrequested") };
        div().flex().flex_col().min_w_0()
            .child(action_button("paper-bundle-files-disclosure", files_label, ActionKind::Ghost, chrome, cx)
                .self_start().disabled(forced_open).icon(Icon::default().path(if files_open { UiIcon::ChevronDown } else { UiIcon::ChevronRight }.path()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(open) = this.bundle.as_mut() {
                        open.files_expanded = Some(!files_open);
                        cx.notify();
                    }
                })))
            .children(downloads.into_iter().flatten().flatten())
            .child(action_button("paper-bundle-evidence-disclosure", self.t("paper.source_report.title"), ActionKind::Ghost, chrome, cx)
                .self_start().icon(Icon::default().path(if evidence_open { UiIcon::ChevronDown } else { UiIcon::ChevronRight }.path()))
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(open) = this.bundle.as_mut() { open.evidence_expanded = !open.evidence_expanded; cx.notify(); }
                })))
            .children(evidence)
            .into_any_element()
    }

    fn bundle_resources(&self, detail: &BundleDetail, cx: &mut Context<Self>) -> AnyElement {
        let bundle_title = detail.title.clone();
        let rows: Vec<AnyElement> = detail
            .resources
            .iter()
            .enumerate()
            .map(|(index, resource)| self.bundle_resource(index, resource, &bundle_title, cx))
            .collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(!detail.seed_url.is_empty(), |el| {
                let url = detail.seed_url.clone();
                el.child(div().rounded(px(8.)).border_1().border_color(chrome.palette.border)
                    .bg(chrome.palette.surface_muted).child(list_row("paper-bundle-seed", self.t("paper.source.url"),
                        Some(SharedString::from(url.clone())), None, false, Some(Icon::default().path(UiIcon::ExternalLink.path()).size(px(15.)).into_any_element()), chrome)
                        .when(open_link(&url), |row| row.cursor_pointer()
                            .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))))))
            })
            .when(detail.resources.is_empty(), |el| el.child(empty_state(self.t("paper.bundle.empty"), None, chrome)))
            .when(!rows.is_empty(), |el| {
                let count = self.t("paper.bundle.count").replace("{n}", &rows.len().to_string());
                el.child(div().flex().justify_between().items_center().min_h(px(24.)).mt(px(8.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t("paper.bundle.references")))
                        .child(div().text_size(px(12.)).text_color(chrome.palette.text_muted).child(count)))
                    .child(pero_theme::list_surface(chrome).children(rows))
            })
            .into_any_element()
    }

    fn bundle_resource(&self, index: usize, resource: &BundleResource, bundle_title: &str, cx: &mut Context<Self>) -> AnyElement {
        let open = self.bundle.as_ref().is_some_and(|bundle| bundle.details.iter().any(|id| id == &resource.id));
        let details = open.then(|| self.resource_facts(index, &resource.fact, None, cx));
        let offer = self.clone_offer(index, resource, cx);
        let chrome = Chrome::from_app(cx);
        let paper_id = resource.paper_id.clone();
        let resource_id = resource.id.clone();
        let linked = !paper_id.is_empty();
        let url = resource.url.clone();
        let display_title = if !resource.kind_key.is_empty() && (resource.title.is_empty() || resource.title == bundle_title) {
            self.t(resource.kind_key).to_string()
        } else {
            resource.title.clone()
        };
        let show_kind = !resource.title.is_empty() && resource.title != bundle_title && !resource.kind_key.is_empty();
        let status = self.t(if resource.paper_id.is_empty() { "paper.bundle.link" } else { "paper.bundle.saved" });
        let host = link_host(&url);
        let icon = bundle_resource_icon(resource.kind_key);
        let title_row = list_row(("paper-bundle-resource", index), display_title, None, None, false, None, chrome)
            .when(linked, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_linked_paper(paper_id.clone(), cx))))
            .when(!linked && open_link(&url), |row| {
                let opened = url.clone();
                row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: opened.clone() })))
            });
        div()
            .px(px(12.)).py(chrome.geo(SPACE_12))
            .border_b(px(0.5))
            .border_color(chrome.palette.border)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(chrome.geo(SPACE_12))
                    .min_w_0()
                    .child(
                        Icon::default()
                            .path(icon.path())
                            .flex_shrink_0()
                            .text_color(chrome.palette.text_muted),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(chrome.geo(SPACE_4))
                            .child(title_row)
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x(chrome.geo(SPACE_12))
                                    .gap_y(chrome.geo(SPACE_4))
                                    .text_size(chrome.text(TYPE_CAPTION))
                                    .text_color(chrome.palette.text_muted)
                                    .when(show_kind, |meta| meta.child(self.t(resource.kind_key)))
                                    .when(!resource.revision.is_empty(), |meta| meta.child(resource.revision.clone()))
                                    .when_some(host, |meta, host| meta.child(host)),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(chrome.text(TYPE_CAPTION))
                            .text_color(chrome.palette.text_muted)
                            .child(status),
                    ),
            )
            .child(
                div()
                    .pl(px(30.))
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .children(resource.unresolved.iter().enumerate().map(|(warning_index, warning)| {
                        feedback(("paper-bundle-warning", index * 4 + warning_index), warning.clone(), "", pero_theme::FeedbackKind::Warning, chrome)
                    }))
                    .child(
                        action_button(("paper-resource-details", index), self.t("paper.resource.details"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_resource_details(resource_id.clone(), true, cx);
                        })),
                    )
                    .when_some(offer, |row, offer| row.child(offer))
                    .when_some(details, |row, details| row.child(details)),
            )
            .into_any_element()
    }

    fn load_pdf_status(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else {
            return;
        };
        if open.downloads_busy {
            return;
        }
        let Some(detail) = open.detail.as_ref() else {
            return;
        };
        let generation = open.generation;
        let requests: Vec<_> = pdf_download_targets(detail).iter().filter_map(|id| pdf_download_request("status", &detail.id, id).map(|body| (id.clone(), body))).collect();
        if requests.is_empty() {
            self.load_source_status(cx);
            return;
        }
        if let Some(open) = self.bundle.as_mut() {
            open.downloads_busy = true;
            open.downloads_error = None;
        }
        self.finish_pdf_requests(generation, requests, false, cx);
    }

    fn operate_pdf(&mut self, operation: &'static str, resource_id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else {
            return;
        };
        if open.downloads_busy || (operation == "start" && open.downloads_error.is_some()) {
            return;
        }
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else {
            return;
        };
        let Some(body) = pdf_download_request(operation, &bundle_id, &resource_id) else {
            return;
        };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() {
            if operation == "cancel" { open.pdf_queue.clear(); }
            if operation == "start" { open.pdf_queue.retain(|saved| saved != &resource_id); }
            open.downloads_busy = true;
            open.downloads_error = None;
        }
        self.finish_pdf_requests(generation, vec![(resource_id, body)], true, cx);
    }

    fn finish_pdf_requests(&mut self, generation: u64, requests: Vec<(String, Vec<u8>)>, replace_one: bool, cx: &mut Context<Self>) {
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let mut downloads = Vec::new();
                    for (id, body) in requests {
                        let bytes = apps.app_api("paper-agent", "POST", "/api/research/pdf", body).map_err(|error| error.to_string())?;
                        let download = parse_pdf_download(&bytes)?;
                        if download.resource_id != id {
                            return Err("Invalid download".to_string());
                        }
                        downloads.push(download);
                    }
                    Ok(downloads)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let Some(open) = this.bundle.as_mut() else {
                    return;
                };
                if open.generation != generation {
                    return;
                }
                open.downloads_busy = false;
                match loaded {
                    Ok(downloads) if replace_one => {
                        let stopped = downloads.iter().any(|item| matches!(item.status, PdfJobStatus::Failed | PdfJobStatus::Cancelled | PdfJobStatus::Interrupted | PdfJobStatus::Unavailable));
                        for download in downloads {
                            if let Some(saved) = open.downloads.iter_mut().find(|item| item.resource_id == download.resource_id) {
                                *saved = download;
                            } else {
                                open.downloads.push(download);
                            }
                        }
                        open.downloads_error = None;
                        if stopped { open.pdf_queue.clear(); }
                    }
                    Ok(downloads) => {
                        open.downloads = downloads;
                        open.downloads_error = None;
                    }
                    Err(error) => { open.downloads_error = Some(error); open.pdf_queue.clear(); }
                }
                let running = this.bundle.as_ref().is_some_and(|open| open.downloads.iter().any(|item| item.status == PdfJobStatus::Running));
                cx.notify();
                if running {
                    this.watch_pdf_status(generation, cx);
                } else {
                    this.load_source_status(cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn watch_pdf_status(&mut self, generation: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
            let _ = this.update(cx, |this, cx| {
                if this.bundle.as_ref().is_some_and(|open| open.generation == generation && !open.downloads_busy && open.downloads.iter().any(|item| item.status == PdfJobStatus::Running)) {
                    this.load_pdf_status(cx);
                }
            });
        })
        .detach();
    }

    fn pdf_downloads(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = self.bundle.as_ref() else {
            return div().into_any_element();
        };
        let Some(detail) = open.detail.as_ref() else {
            return div().into_any_element();
        };
        let targets = pdf_download_targets(detail);
        if targets.is_empty() {
            return div().into_any_element();
        }
        let busy = open.downloads_busy;
        let running = open.downloads.iter().any(|item| item.status == PdfJobStatus::Running);
        let downloads = open.downloads.clone();
        let error = open.downloads_error.clone();
        let settled = error.is_none();
        let single = targets.len() == 1;
        let rows: Vec<AnyElement> = targets
            .iter()
            .enumerate()
            .map(|(index, id)| {
                let resource = detail.resources.iter().find(|resource| &resource.id == id);
                let download = downloads.iter().find(|item| &item.resource_id == id).cloned();
                self.pdf_download_row(index, resource, single, download, busy, running, cx)
            })
            .collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row("paper-pdf-title", self.t("paper.pdf.title"), None, None, false, None, chrome))
            .when(!open.pdf_queue.is_empty() && !sources_saved(open), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.pdf.wait"))))
            .when(settled, |el| el.child(action_button("paper-pdf-status", self.t("paper.pdf.refresh"), pero_theme::ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.load_pdf_status(cx)))))
            .when(busy && downloads.is_empty(), |el| el.child(self.t("paper.pdf.checking")))
            .when_some(error, |el, error| {
                el.child(feedback("paper-pdf-error", self.t("paper.pdf.failed_status"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                    [action_button("paper-pdf-refresh", self.t("paper.retry"), pero_theme::ActionKind::Primary, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.load_pdf_status(cx)))
                        .into_any_element()],
                    chrome,
                )))
            })
            .children(rows)
            .into_any_element()
    }

    fn load_source_status(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else {
            return;
        };
        if open.downloads_busy {
            return;
        }
        let Some(detail) = open.detail.as_ref() else {
            return;
        };
        let generation = open.generation;
        let requests: Vec<_> = source_download_targets(detail).iter().filter_map(|id| source_download_request("status", &detail.id, id).map(|body| (id.clone(), body))).collect();
        if requests.is_empty() {
            self.pump_saved_downloads(cx);
            return;
        }
        if let Some(open) = self.bundle.as_mut() {
            open.downloads_busy = true;
            open.sources_error = None;
        }
        self.finish_source_requests(generation, requests, false, cx);
    }

    fn operate_source(&mut self, operation: &'static str, resource_id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else {
            return;
        };
        if open.downloads_busy || (operation == "start" && open.sources_error.is_some()) {
            return;
        }
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else {
            return;
        };
        let Some(body) = source_download_request(operation, &bundle_id, &resource_id) else {
            return;
        };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() {
            if operation == "cancel" { open.source_queue.clear(); }
            if operation == "start" { open.source_queue.retain(|saved| saved != &resource_id); }
            open.downloads_busy = true;
            open.sources_error = None;
        }
        self.finish_source_requests(generation, vec![(resource_id, body)], true, cx);
    }

    fn finish_source_requests(&mut self, generation: u64, requests: Vec<(String, Vec<u8>)>, replace_one: bool, cx: &mut Context<Self>) {
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let mut downloads = Vec::new();
                    for (id, body) in requests {
                        let bytes = apps.app_api("paper-agent", "POST", "/api/research/source", body).map_err(|error| error.to_string())?;
                        let download = parse_source_download(&bytes)?;
                        if download.resource_id != id {
                            return Err("Invalid download".to_string());
                        }
                        downloads.push(download);
                    }
                    Ok(downloads)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let Some(open) = this.bundle.as_mut() else {
                    return;
                };
                if open.generation != generation {
                    return;
                }
                open.downloads_busy = false;
                match loaded {
                    Ok(downloads) if replace_one => {
                        let stopped = downloads.iter().any(|item| matches!(item.status, SourceJobStatus::Unavailable | SourceJobStatus::Denied | SourceJobStatus::Failed | SourceJobStatus::Cancelled | SourceJobStatus::Interrupted));
                        for download in downloads {
                            if let Some(saved) = open.sources.iter_mut().find(|item| item.resource_id == download.resource_id) {
                                *saved = download;
                            } else {
                                open.sources.push(download);
                            }
                        }
                        open.sources_error = None;
                        if stopped { open.source_queue.clear(); }
                    }
                    Ok(downloads) => {
                        open.sources = downloads;
                        open.sources_error = None;
                    }
                    Err(error) => { open.sources_error = Some(error); open.source_queue.clear(); }
                }
                let running = this.bundle.as_ref().is_some_and(|open| open.sources.iter().any(|item| item.status == SourceJobStatus::Running));
                cx.notify();
                if running {
                    this.watch_source_status(generation, cx);
                } else {
                    this.pump_saved_downloads(cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn watch_source_status(&mut self, generation: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
            let _ = this.update(cx, |this, cx| {
                if this.bundle.as_ref().is_some_and(|open| open.generation == generation && !open.downloads_busy && open.sources.iter().any(|item| item.status == SourceJobStatus::Running)) {
                    this.load_source_status(cx);
                }
            });
        })
        .detach();
    }

    fn source_downloads(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = self.bundle.as_ref() else {
            return div().into_any_element();
        };
        let Some(detail) = open.detail.as_ref() else {
            return div().into_any_element();
        };
        let targets = source_download_targets(detail);
        if targets.is_empty() {
            return div().into_any_element();
        }
        let busy = open.downloads_busy;
        let running = open.downloads.iter().any(|item| item.status == PdfJobStatus::Running) || open.sources.iter().any(|item| item.status == SourceJobStatus::Running);
        let downloads = open.sources.clone();
        let error = open.sources_error.clone();
        let settled = error.is_none();
        let single = targets.len() == 1;
        let rows: Vec<AnyElement> = targets
            .iter()
            .enumerate()
            .map(|(index, id)| {
                let resource = detail.resources.iter().find(|resource| &resource.id == id);
                let download = downloads.iter().find(|item| &item.resource_id == id).cloned();
                self.source_download_row(index, id, resource, single, download, busy, running, cx)
            })
            .collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row("paper-texsource-title", self.t("paper.texsource.title"), None, None, false, None, chrome))
            .when(settled, |el| el.child(action_button("paper-texsource-status", self.t("paper.texsource.refresh"), pero_theme::ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.load_source_status(cx)))))
            .when(busy && downloads.is_empty(), |el| el.child(self.t("paper.texsource.checking")))
            .when_some(error, |el, error| {
                el.child(feedback("paper-texsource-error", self.t("paper.texsource.failed_status"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                    [action_button("paper-texsource-refresh", self.t("paper.retry"), pero_theme::ActionKind::Primary, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.load_source_status(cx)))
                        .into_any_element()],
                    chrome,
                )))
            })
            .children(rows)
            .child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texsource.scope")))
            .into_any_element()
    }

    fn load_source_files(&mut self, resource_id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else {
            return;
        };
        if open.files_busy {
            return;
        }
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else {
            return;
        };
        let Some(body) = source_list_request(&bundle_id, &resource_id) else {
            return;
        };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() {
            open.files_busy = true;
            open.files_error = None;
            open.open_files = Some(resource_id.clone());
            open.file_page = None;
            open.preview = None;
            open.notice.clear();
            open.comparison = None; open.compared_pdf = None;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_files(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(open) = this.bundle.as_mut() else { return };
                if open.generation != generation || open.open_files.as_deref() != Some(resource_id.as_str()) { return; }
                open.files_busy = false;
                match loaded {
                    Ok(listing) => { open.files = listing.files; open.limits = listing.limitations; open.archive = listing.archive; open.files_error = None; open.file_retry = None; }
                    Err(error) => { open.files_error = Some(error); open.file_retry = Some(source_receipt::SourceBrowseRetry::List(resource_id.clone())); }
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    pub(super) fn open_source_listing(&self) -> Option<(String, String, Vec<(String, String)>)> {
        let open = self.bundle.as_ref()?;
        let resource = open.open_files.clone()?;
        let files = open.files.iter().map(|file| (file.id.clone(), file.digest.clone())).collect();
        Some((resource, open.archive.clone(), files))
    }

    pub(super) fn open_recorded_member(&mut self, resource_id: String, member_id: String, start_line: Option<u32>, span: Option<(u32, u32)>, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_mut() else { return };
        if open.open_files.as_deref() != Some(resource_id.as_str()) {
            open.open_files = Some(resource_id);
            open.files.clear();
            open.limits.clear(); open.archive.clear(); open.shown = None;
            open.file_page = None;
            open.preview = None;
            open.notice.clear();
            open.comparison = None; open.compared_pdf = None;
        }
        if let Some((start, end)) = span.filter(|(start, end)| end > start) {
            self.read_source_file(member_id, start_line.unwrap_or(1), Some(start), Some(end), cx);
        } else if let Some(line) = start_line {
            self.read_source_file(member_id, line, None, None, cx);
        } else {
            self.read_source_image(member_id, cx);
        }
    }

    pub(super) fn show_source_line(&mut self, member_id: String, line: u32, cx: &mut Context<Self>) {
        if let Some(open) = self.bundle.as_mut() {
            open.source_mark = source_mark(&member_id, line);
        }
        self.read_source_file(member_id, line, None, None, cx);
    }

    pub(super) fn read_source_file(&mut self, member_id: String, start_line: u32, start: Option<u32>, end: Option<u32>, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if open.files_busy { return; }
        let Some(resource_id) = open.open_files.clone() else { return };
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else { return };
        let Some(body) = (match start {
            Some(start) => source_offset_request(&bundle_id, &resource_id, &member_id, start, end),
            None => source_read_request(&bundle_id, &resource_id, &member_id, start_line, None),
        }) else { return };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() { open.files_busy = true; open.files_error = None; open.notice.clear(); }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_page(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let recorded = {
                    let Some(open) = this.bundle.as_mut() else { return };
                    if open.generation != generation || open.open_files.as_deref() != Some(resource_id.as_str()) { return; }
                    open.files_busy = false;
                    match loaded {
                        Ok(page) => {
                            let recorded = page.notice.recorded;
                            open.notice = page.notice.warning.clone();
                            open.shown = Some(page.member_id.clone());
                            open.file_page = Some(page);
                            open.preview = None;
                            open.files_error = None;
                            open.file_retry = None;
                            recorded
                        }
                        Err(error) => { open.files_error = Some(error); open.file_retry = Some(match start { Some(start) => source_receipt::SourceBrowseRetry::Offset(member_id.clone(), start, end), None => source_receipt::SourceBrowseRetry::File(member_id.clone(), start_line) }); false }
                    }
                };
                if recorded { this.fetch_source_reports(false, cx); }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn source_files(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = self.bundle.as_ref() else { return div().into_any_element(); };
        let files = open.files.clone();
        let limits = open.limits.clone();
        let archive = open.archive.clone();
        let shown = open.shown.clone();
        let warnings: Vec<(String, String)> = files.iter().filter(|file| !file.warning.is_empty()).map(|file| (file.path.clone(), file.warning.clone())).collect();
        let page = open.file_page.clone();
        let preview = open.preview.clone();
        let notice = open.notice.clone();
        let failed = open.files_error.is_some();
        let error = open.files_error.clone();
        let busy = open.files_busy;
        let pdfs = open.detail.as_ref().map(pdf_compare_choices).unwrap_or_default();
        let compare_buttons: Vec<AnyElement> = pdfs.iter().enumerate().map(|(index, choice)| self.compare_pdf_button(index, choice, busy, cx)).collect();
        let comparison = open.comparison.clone();
        let comparison_rows = comparison.as_ref().map(|comparison| self.comparison_rows(comparison, busy, cx)).unwrap_or_default();
        let rows: Vec<AnyElement> = files.iter().enumerate().map(|(index, file)| self.source_file_row(index, file, busy, cx)).collect();
        let structures = page.as_ref().and_then(|page| files.iter().find(|file| file.id == page.member_id).map(|file| file.structures.clone())).unwrap_or_default();
        let page_view = page.as_ref().map(|page| self.source_page(page, &structures, busy, cx));
        let identity = shown.as_ref().and_then(|id| files.iter().find(|file| &file.id == id)).map(|file| self.source_file_identity(file, &archive, cx)).unwrap_or_default();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button("paper-texfile-close", self.t("paper.texfile.close"), pero_theme::ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(open) = this.bundle.as_mut() {
                            open.open_files = None;
                            open.files.clear();
                            open.limits.clear(); open.archive.clear(); open.shown = None; open.file_retry = None;
                            open.file_page = None;
                            open.preview = None;
                            open.notice.clear();
                            open.comparison = None; open.compared_pdf = None;
                            open.files_error = None;
                        }
                        cx.notify();
                    })),
            )
            .when(busy && files.is_empty(), |el| el.child(self.t("paper.texfile.loading")))
            .when_some(error, |el, error| {
                let retry = self.bundle.as_ref().is_some_and(|open| open.file_retry.is_some());
                el.child(feedback("paper-texfile-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome).when(retry, |row| {
                    row.child(feedback_actions(
                        [action_button("paper-texfile-retry", self.t("paper.retry"), pero_theme::ActionKind::Primary, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.retry_source_browse(cx))).into_any_element()],
                        chrome,
                    ))
                }))
            })
            .when(!notice.is_empty(), |el| el.child(div().id("paper-texfile-notice").whitespace_normal().text_color(chrome.palette.warning).child(notice)))
            .when(!busy && files.is_empty() && !failed, |el| el.child(empty_state(self.t("paper.texfile.empty"), None, chrome)))
            .when(!files.is_empty() && page.is_none() && preview.is_none() && shown.is_none(), |el| el.child(self.t("paper.texfile.choose")))
            .when_some(preview, |el, bytes| {
                el.child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texfile.preview")))
                    .child(img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes))).max_w_full().max_h(px(360.)).object_fit(gpui_kit::ObjectFit::Contain))
            })
            .children(rows)
            .children(warnings.into_iter().enumerate().map(|(index, (path, warning))| feedback(("paper-texfile-warning", index), path, warning, pero_theme::FeedbackKind::Warning, chrome)))
            .children(limits.iter().map(|limit| div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(limit.clone())))
            .children(identity)
            .when(pdfs.is_empty() && (!busy || !files.is_empty()), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.texfile.no_pdf").to_string())))
            .when(!compare_buttons.is_empty(), |el| el.child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texfile.compare_note"))).children(compare_buttons))
            .when_some(comparison, |el, comparison| el.child(self.comparison_summary(&comparison, chrome)).children(comparison_rows))
            .when_some(page_view, |el, page| el.child(page))
            .into_any_element()
    }

    pub(super) fn show_unreadable_file(&mut self, member_id: String, cx: &mut Context<Self>) {
        let key = self.bundle.as_ref().filter(|open| !open.files_busy).and_then(|open| open.files.iter().find(|file| file.id == member_id).and_then(source_file_blocked));
        let Some(key) = key else { return };
        let notice = self.t(key).to_string();
        let Some(open) = self.bundle.as_mut() else { return };
        open.shown = Some(member_id);
        open.file_page = None;
        open.preview = None;
        open.files_error = None;
        open.notice = notice;
        cx.notify();
    }

    pub(super) fn read_source_image(&mut self, member_id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if open.files_busy { return; }
        let Some(resource_id) = open.open_files.clone() else { return };
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else { return };
        let Some(body) = source_image_request(&bundle_id, &resource_id, &member_id) else { return };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() { open.files_busy = true; open.files_error = None; open.notice.clear(); }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_image(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let recorded = {
                    let Some(open) = this.bundle.as_mut() else { return };
                    if open.generation != generation || open.open_files.as_deref() != Some(resource_id.as_str()) { return; }
                    open.files_busy = false;
                    match loaded {
                        Ok(image) => {
                            let recorded = image.notice.recorded;
                            open.notice = image.notice.warning;
                            open.preview = Some(image.bytes);
                            open.file_page = None;
                            open.shown = Some(member_id.clone());
                            open.files_error = None;
                            open.file_retry = None;
                            recorded
                        }
                        Err(error) => { open.files_error = Some(error); open.file_retry = Some(source_receipt::SourceBrowseRetry::Image(member_id.clone())); false }
                    }
                };
                if recorded { this.fetch_source_reports(false, cx); }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    pub(super) fn compare_source(&mut self, pdf_id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if open.files_busy { return; }
        let Some(resource_id) = open.open_files.clone() else { return };
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else { return };
        let Some(body) = source_compare_request(&bundle_id, &resource_id, &pdf_id) else { return };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() { open.files_busy = true; open.files_error = None; open.notice.clear(); }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_comparison(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let recorded = {
                    let Some(open) = this.bundle.as_mut() else { return };
                    if open.generation != generation || open.open_files.as_deref() != Some(resource_id.as_str()) { return; }
                    open.files_busy = false;
                    match loaded {
                        Ok(comparison) => {
                            let recorded = comparison.notice.recorded;
                            open.notice = comparison.notice.warning.clone();
                            open.comparison = Some(comparison);
                            open.compared_pdf = Some(pdf_id.clone());
                            open.files_error = None;
                            open.file_retry = None;
                            recorded
                        }
                        Err(error) => { open.files_error = Some(error); open.file_retry = Some(source_receipt::SourceBrowseRetry::Compare(pdf_id.clone())); false }
                    }
                };
                if recorded { this.fetch_source_reports(false, cx); }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn comparison_summary(&self, comparison: &SourceComparison, chrome: Chrome) -> AnyElement {
        div()
            .text_color(chrome.palette.text_muted)
            .child(format!("{} · {}", self.t(if comparison.matched { "paper.texfile.matched" } else { "paper.texfile.unresolved" }), comparison.reason))
            .into_any_element()
    }

    pub(super) fn compiled_jump(&self) -> bool {
        self.tex_nav.as_ref().is_some_and(|nav| self.bundle.as_ref().is_some_and(|bundle| bundle.id == nav.bundle_id) && tex_locate_path(&nav.preview_id).is_some())
    }

    pub(super) fn locate_compiled_line(&mut self, member_id: String, line: u32, cx: &mut Context<Self>) {
        if self.tex_busy { return; }
        let Some(nav) = self.tex_nav.clone() else { return; };
        if self.bundle.as_ref().is_some_and(|bundle| bundle.id != nav.bundle_id) { return; }
        let Some(path) = tex_locate_path(&nav.preview_id) else { return; };
        let Some(body) = tex_line_request(&member_id, line) else { return; };
        self.tex_busy = true;
        self.tex_note = None; self.tex_nav_failed = false;
        let paper_id = nav.paper_id;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let located = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string())?;
                parse_tex_location(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.tex_busy = false;
                let unmapped = this.t("paper.tex.unmapped").to_string();
                match located {
                    Ok(location) if location.page >= 1 => this.open_compiled_page(paper_id, location.page, location.rects, cx),
                    Ok(_) => { if let Some(open) = this.bundle.as_mut() { open.files_error = Some(unmapped.clone()); open.file_retry = None; } this.tex_nav_failed = false; this.tex_note = Some(unmapped); cx.notify(); }
                    Err(error) => { if let Some(open) = this.bundle.as_mut() { open.files_error = Some(error.clone()); open.file_retry = None; } this.tex_nav_failed = false; this.tex_note = Some(error); cx.notify(); }
                }
            });
        }).detach();
    }

    fn keep_download_queues(&mut self) {
        let Some(detail) = self.bundle.as_ref().and_then(|open| open.detail.clone()) else { return };
        let sources = source_download_targets(&detail);
        let pdfs = pdf_download_targets(&detail);
        let assets: Vec<String> = asset_download_targets(&detail).into_iter().map(|asset| asset.id).collect();
        let Some(open) = self.bundle.as_mut() else { return };
        open.source_batch.retain(|id| sources.iter().any(|saved| saved == id));
        open.source_queue.retain(|id| sources.iter().any(|saved| saved == id));
        open.pdf_queue.retain(|id| pdfs.iter().any(|saved| saved == id));
        open.asset_queue.retain(|id| assets.iter().any(|saved| saved == id));
    }

    pub(super) fn note_asset_queue(&mut self, operation: &str, asset_id: &str) {
        let Some(open) = self.bundle.as_mut() else { return };
        if operation == "cancel" { open.asset_queue.clear(); }
        if operation == "start" { open.asset_queue.retain(|saved| saved != asset_id); }
    }

    pub(super) fn pump_saved_downloads(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if !open.downloads_busy && open.sources_error.is_none() && !open.sources.iter().any(|item| item.status == SourceJobStatus::Running) {
            let next = open.source_queue.iter().find(|id| open.sources.iter().find(|item| &item.resource_id == *id).is_none_or(|item| !matches!(item.status, SourceJobStatus::Available | SourceJobStatus::PdfOnly | SourceJobStatus::NoTex | SourceJobStatus::Unavailable) && !item.has_receipt)).cloned();
            if let Some(id) = next { self.operate_source("start", id, cx); }
            else if let Some(open) = self.bundle.as_mut() { open.source_queue.clear(); }
        }
        let Some(open) = self.bundle.as_ref() else { return };
        if !open.downloads_busy && open.downloads_error.is_none() && sources_saved(open) && !open.downloads.iter().any(|item| item.status == PdfJobStatus::Running) {
            let next = open.pdf_queue.iter().find(|id| open.downloads.iter().find(|item| &item.resource_id == *id).is_none_or(|item| item.status != PdfJobStatus::Completed && item.status != PdfJobStatus::Unavailable && !(item.has_receipt && item.local_available == Some(false)))).cloned();
            if let Some(id) = next { self.operate_pdf("start", id, cx); }
            else if let Some(open) = self.bundle.as_mut() { open.pdf_queue.clear(); }
        }
        let Some(open) = self.bundle.as_ref() else { return };
        if open.assets_busy || open.assets_error.is_some() || open.assets.iter().any(|item| item.status == super::super::model::AssetJobStatus::Running) { return; }
        let next = open.asset_queue.iter().find(|id| open.assets.iter().find(|item| &item.asset_id == *id).is_none_or(|item| item.status != super::super::model::AssetJobStatus::Completed)).cloned();
        if let Some(id) = next { self.operate_asset("start", id, cx); }
        else if let Some(open) = self.bundle.as_mut() { open.asset_queue.clear(); }
    }

    pub(super) fn open_linked_page(&mut self, id: String, page: u32, cx: &mut Context<Self>) {
        let bundle = self.bundle.clone();
        self.open_saved_paper(id, cx);
        self.bundle = bundle;
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = page.max(1);
        }
    }

}

fn sources_saved(open: &OpenBundle) -> bool {
    open.source_batch.is_empty() || open.source_batch.iter().all(|id| open.sources.iter().any(|item| &item.resource_id == id && source_can_browse(item)))
}

fn source_action_key(action: PdfAction) -> &'static str {
    match action {
        PdfAction::Start => "paper.texsource.start",
        PdfAction::Retry => "paper.texsource.retry",
        PdfAction::RetryRestore => "paper.texsource.retry_restore",
        PdfAction::Restore => "paper.texsource.restore",
        PdfAction::Cancel => "paper.texsource.cancel",
    }
}

fn pdf_action_key(action: PdfAction) -> &'static str {
    match action {
        PdfAction::Start => "paper.pdf.start",
        PdfAction::Retry => "paper.pdf.retry",
        PdfAction::RetryRestore => "paper.pdf.retry_restore",
        PdfAction::Restore => "paper.pdf.restore",
        PdfAction::Cancel => "paper.pdf.cancel",
    }
}

fn bundle_resource_icon(kind_key: &'static str) -> pero_chat_ui::assets::UiIcon {
    use pero_chat_ui::assets::UiIcon;
    match kind_key {
        "paper.bundle.tex" => UiIcon::FileCode,
        "paper.bundle.code" => UiIcon::Code,
        _ => UiIcon::File,
    }
}

fn link_host(url: &str) -> Option<String> {
    url::Url::parse(url).ok().and_then(|parsed| parsed.host_str().map(str::to_string))
}
