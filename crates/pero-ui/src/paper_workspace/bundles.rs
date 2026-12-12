//! Saved paper-resource bundles from the library.
use super::super::model::{bundle_path, parse_bundle, parse_pdf_download, parse_source_download, parse_source_comparison, parse_source_files, parse_source_image, parse_source_page, parse_tex_location, source_image_request, pdf_action, pdf_can_open, pdf_download_request, pdf_download_targets, pdf_status_key, source_action, source_can_browse, source_compare_request, source_download_request, source_download_targets, source_file_kind_key, source_file_readable, source_file_trailing, source_list_request, source_read_request, source_status_key, source_structure_notes, tex_line_request, tex_locate_path, BundleDetail, BundleResource, PaperRow, PdfAction, PdfDownload, PdfJobStatus, SourceComparison, SourceDownload, SourceFile, SourceFileKind, SourceJobStatus, SourcePage, SourceStructure};
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, action_button, empty_state, feedback, feedback_actions, list_row, list_surface};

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
    open_files: Option<String>,
    pub(super) details: Vec<String>,
    files: Vec<SourceFile>,
    limits: Vec<String>,
    archive: String,
    shown: Option<String>,
    file_page: Option<SourcePage>,
    preview: Option<Vec<u8>>,
    comparison: Option<SourceComparison>,
    pub(super) compared_pdf: Option<String>,
    pub(super) files_error: Option<String>,
    pub(super) files_busy: bool,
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
        if self.reading.is_some() && (self.bundle.is_some() || self.record.is_some()) {
            self.reading = None;
            cx.notify();
            return;
        }
        self.select_tab(self.tab, cx);
    }

    pub(super) fn saved_library(&self, rows: &[PaperRow], selected: Option<&str>, wide: bool, cx: &mut Context<Self>) -> AnyElement {
        let chosen = rows.iter().find(|row| Some(row.paper.id.as_str()) == selected);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .when(!self.library.bundles.is_empty(), |el| el.child(self.bundle_strip(cx)))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .when(!wide, |el| el.flex_col())
                    .child(self.paper_list(rows, selected, cx))
                    .children(chosen.filter(|_| wide || self.preview.is_some()).map(|row| self.inspector(row.paper, row.status, wide, cx))),
            )
            .into_any_element()
    }

    fn bundle_strip(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .id("paper-bundles")
            .flex_shrink_0()
            .max_h(px(180.0))
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .child(list_surface(chrome).children(self.library.bundles.iter().enumerate().map(|(index, bundle)| {
                let id = bundle.id.clone();
                let count = self.t("paper.bundle.count").replace("{n}", &bundle.resources.to_string());
                list_row(("paper-bundle", index), bundle.title.clone(), Some(SharedString::from(count)), None, false, None, chrome)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_bundle(id.clone(), cx)))
            })))
            .into_any_element()
    }

    pub(super) fn open_bundle(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(path) = bundle_path(&id) else {
            return;
        };
        self.bundle_generation += 1;
        let generation = self.bundle_generation;
        self.reading = None;
        self.record = None;
        self.comparing = false;
        self.import_open = false;
        self.bundle = Some(OpenBundle { id, generation, detail: None, error: None, downloads: Vec::new(), downloads_error: None, downloads_busy: false, sources: Vec::new(), sources_error: None, assets: Vec::new(), assets_error: None, assets_busy: false, open_files: None, details: Vec::new(), files: Vec::new(), limits: Vec::new(), archive: String::new(), shown: None, file_page: None, preview: None, comparison: None, compared_pdf: None, files_error: None, files_busy: false });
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
                let Some(open) = this.bundle.as_mut() else {
                    return;
                };
                if open.generation != generation {
                    return;
                }
                match loaded {
                    Ok(detail) => {
                        open.detail = Some(detail);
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
                        open.comparison = None; open.compared_pdf = None;
                        open.files_error = None;
                    }
                    Err(error) => open.error = Some(error),
                }
                let ready = this.bundle.as_ref().is_some_and(|open| open.generation == generation && open.detail.is_some());
                if ready {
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
        let resources = self.bundle.as_ref().and_then(|open| open.detail.clone()).map(|detail| self.bundle_resources(&detail, cx));
        let downloads = self.bundle.as_ref().filter(|open| open.detail.is_some()).map(|_| self.pdf_downloads(cx));
        let sources = self.bundle.as_ref().filter(|open| open.detail.is_some()).map(|_| self.source_downloads(cx));
        let files = self.bundle.as_ref().filter(|open| open.open_files.is_some()).map(|_| self.source_files(cx));
        let assets = self.bundle.as_ref().filter(|open| open.detail.is_some()).map(|_| self.asset_downloads(cx));
        let chrome = Chrome::from_app(cx);
        let open = self.bundle.as_ref();
        div()
            .id("paper-bundle")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_16))
            .py(chrome.geo(SPACE_12))
            .gap(chrome.geo(SPACE_8))
            .when_some(open.and_then(|open| open.error.clone()), |el, error| {
                el.child(
                    feedback("paper-bundle-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                        [action_button("paper-bundle-retry", self.t("paper.retry"), pero_theme::ActionKind::Primary, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                            let Some(id) = this.bundle.as_ref().map(|open| open.id.clone()) else {
                                return;
                            };
                            this.open_bundle(id, cx);
                        })).into_any_element()],
                        chrome,
                    )),
                )
            })
            .when(open.is_some_and(|open| open.detail.is_none() && open.error.is_none()), |el| el.child(self.t("paper.loading")))
            .when_some(resources, |el, resources| el.child(resources))
            .when_some(downloads, |el, downloads| el.child(downloads))
            .when_some(sources, |el, sources| el.child(sources))
            .when_some(files, |el, files| el.child(files))
            .when_some(assets, |el, assets| el.child(assets))
            .when(open.is_some_and(|open| open.detail.is_some()), |el| el.child(self.source_report_panel(cx)))
            .into_any_element()
    }

    fn bundle_resources(&self, detail: &BundleDetail, cx: &mut Context<Self>) -> AnyElement {
        let rows: Vec<AnyElement> = detail.resources.iter().enumerate().map(|(index, resource)| self.bundle_resource(index, resource, cx)).collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(!detail.seed_url.is_empty(), |el| {
                let url = detail.seed_url.clone();
                el.child(list_row("paper-bundle-seed", self.t("paper.source.url"), Some(SharedString::from(url.clone())), None, false, None, chrome).when(super::super::model::open_link(&url), |row| {
                    row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(super::super::model::PaperLink { url: url.clone() })))
                }))
            })
            .when(detail.resources.is_empty(), |el| el.child(empty_state(self.t("paper.bundle.empty"), None, chrome)))
            .when(!rows.is_empty(), |el| el.child(list_surface(chrome).children(rows)))
            .into_any_element()
    }

    fn bundle_resource(&self, index: usize, resource: &BundleResource, cx: &mut Context<Self>) -> AnyElement {
        let open = self.bundle.as_ref().is_some_and(|bundle| bundle.details.iter().any(|id| id == &resource.id));
        let details = open.then(|| self.resource_facts(index, &resource.fact, None, cx));
        let chrome = Chrome::from_app(cx);
        let paper_id = resource.paper_id.clone();
        let resource_id = resource.id.clone();
        let linked = !paper_id.is_empty();
        let url = resource.url.clone();
        div()
            .child(
                list_row(("paper-bundle-resource", index), resource.title.clone(), Some(SharedString::from(self.resource_trailing(resource))), None, false, None, chrome)
                    .when(linked, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_linked_paper(paper_id.clone(), cx))))
                    .when(!linked && super::super::model::open_link(&url), |row| {
                        row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(super::super::model::PaperLink { url: url.clone() })))
                    }),
            )
            .children(resource.unresolved.iter().enumerate().map(|(warning_index, warning)| {
                feedback(("paper-bundle-warning", index * 4 + warning_index), warning.clone(), "", pero_theme::FeedbackKind::Warning, chrome)
            }))
            .child(
                action_button(("paper-resource-details", index), self.t("paper.resource.details"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_resource_details(resource_id.clone(), true, cx);
                })),
            )
            .when_some(details, |row, details| row.child(details))
            .into_any_element()
    }

    fn resource_trailing(&self, resource: &BundleResource) -> String {
        let mut parts = Vec::new();
        if !resource.kind_key.is_empty() {
            parts.push(self.t(resource.kind_key).to_string());
        }
        parts.push(self.t(if resource.paper_id.is_empty() { "paper.bundle.link" } else { "paper.bundle.saved" }).to_string());
        if !resource.revision.is_empty() {
            parts.push(resource.revision.clone());
        }
        if !resource.url.is_empty() {
            parts.push(resource.url.clone());
        }
        parts.join(" · ")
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
        if open.downloads_busy {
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
                        for download in downloads {
                            if let Some(saved) = open.downloads.iter_mut().find(|item| item.resource_id == download.resource_id) {
                                *saved = download;
                            } else {
                                open.downloads.push(download);
                            }
                        }
                        open.downloads_error = None;
                    }
                    Ok(downloads) => {
                        open.downloads = downloads;
                        open.downloads_error = None;
                    }
                    Err(error) => open.downloads_error = Some(error),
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
        let rows: Vec<AnyElement> = targets
            .iter()
            .enumerate()
            .map(|(index, id)| {
                let resource = detail.resources.iter().find(|resource| &resource.id == id);
                let download = downloads.iter().find(|item| &item.resource_id == id).cloned();
                self.pdf_download_row(index, resource.map(|resource| resource.title.as_str()).unwrap_or("PDF"), download, busy, running, cx)
            })
            .collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row("paper-pdf-title", self.t("paper.pdf.title"), None, None, false, None, chrome))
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

    fn pdf_download_row(&self, index: usize, title: &str, download: Option<PdfDownload>, busy: bool, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let status = download.as_ref().map(pdf_status_key).unwrap_or("paper.pdf.checking");
        let mut trailing = self.t(status).to_string();
        if let Some(download) = download.as_ref().filter(|download| download.page_count > 0) {
            trailing.push_str(" · ");
            trailing.push_str(&self.t("paper.pdf.pages").replace("{n}", &download.page_count.to_string()));
        }
        let action = download.as_ref().and_then(pdf_action);
        let paper_id = download.as_ref().filter(|download| pdf_can_open(download)).map(|download| download.paper_id.clone());
        let resource_id = download.as_ref().map(|download| download.resource_id.clone());
        let warning = download.as_ref().and_then(|download| if download.has_receipt && download.text_pages == 0 { Some(self.t("paper.pdf.scanned").to_string()) } else if download.warning.is_empty() { None } else { Some(download.warning.clone()) });
        let error = download.as_ref().filter(|download| !download.error.is_empty()).map(|download| download.error.clone());
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-pdf", index), title.to_string(), Some(SharedString::from(trailing)), None, false, None, chrome))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .when_some(paper_id, |el, paper_id| {
                        el.child(action_button(("paper-pdf-open", index), self.t("paper.pdf.open"), pero_theme::ActionKind::Primary, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.open_linked_paper(paper_id.clone(), cx))))
                    })
                    .when_some(action.zip(resource_id), |el, (action, resource_id)| {
                        let operation = if action == PdfAction::Cancel { "cancel" } else { "start" };
                        el.child(
                            action_button(("paper-pdf-action", index), self.t(pdf_action_key(action)), pero_theme::ActionKind::Ghost, chrome, cx)
                                .disabled(busy || (operation == "start" && running))
                                .on_click(cx.listener(move |this, _, _, cx| this.operate_pdf(operation, resource_id.clone(), cx))),
                        )
                    }),
            )
            .when_some(error, |el, error| el.child(feedback(("paper-pdf-file-error", index), self.t("paper.pdf.failed"), error, pero_theme::FeedbackKind::Error, chrome)))
            .when_some(warning, |el, warning| el.child(feedback(("paper-pdf-warning", index), warning, "", pero_theme::FeedbackKind::Warning, chrome)))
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
        if open.downloads_busy {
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
                        for download in downloads {
                            if let Some(saved) = open.sources.iter_mut().find(|item| item.resource_id == download.resource_id) {
                                *saved = download;
                            } else {
                                open.sources.push(download);
                            }
                        }
                        open.sources_error = None;
                    }
                    Ok(downloads) => {
                        open.sources = downloads;
                        open.sources_error = None;
                    }
                    Err(error) => open.sources_error = Some(error),
                }
                let running = this.bundle.as_ref().is_some_and(|open| open.sources.iter().any(|item| item.status == SourceJobStatus::Running));
                cx.notify();
                if running {
                    this.watch_source_status(generation, cx);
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
        let rows: Vec<AnyElement> = targets
            .iter()
            .enumerate()
            .map(|(index, id)| {
                let title = detail.resources.iter().find(|resource| &resource.id == id).map(|resource| resource.title.as_str()).unwrap_or("TeX");
                let download = downloads.iter().find(|item| &item.resource_id == id).cloned();
                self.source_download_row(index, title, download, busy, running, cx)
            })
            .collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row("paper-texsource-title", self.t("paper.texsource.title"), None, None, false, None, chrome))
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

    fn source_download_row(&self, index: usize, title: &str, download: Option<SourceDownload>, busy: bool, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let status = download.as_ref().map(source_status_key).unwrap_or("paper.texsource.checking");
        let mut trailing = self.t(status).to_string();
        if let Some(download) = download.as_ref() {
            if !download.revision.is_empty() {
                trailing.push_str(" · ");
                trailing.push_str(&download.revision);
            }
            if download.member_count > 0 {
                trailing.push_str(" · ");
                trailing.push_str(&self.t("paper.texsource.files").replace("{n}", &download.member_count.to_string()));
            }
            if download.has_receipt {
                trailing.push_str(" · ");
                trailing.push_str(&self.t("paper.texsource.tex").replace("{n}", &download.tex_count.to_string()));
            }
        }
        let action = download.as_ref().and_then(source_action);
        let resource_id = download.as_ref().map(|download| download.resource_id.clone());
        let browsable = download.as_ref().is_some_and(source_can_browse).then(|| resource_id.clone()).flatten();
        let error = download.as_ref().filter(|download| !download.error.is_empty()).map(|download| download.error.clone());
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-texsource", index), title.to_string(), Some(SharedString::from(trailing)), None, false, None, chrome))
            .when_some(browsable, |el, resource_id| {
                el.child(
                    action_button(("paper-texsource-files", index), self.t("paper.texfile.browse"), pero_theme::ActionKind::Ghost, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.load_source_files(resource_id.clone(), cx))),
                )
            })
            .when_some(action.zip(resource_id), |el, (action, resource_id)| {
                let operation = if action == PdfAction::Cancel { "cancel" } else { "start" };
                el.child(
                    action_button(("paper-texsource-action", index), self.t(source_action_key(action)), pero_theme::ActionKind::Ghost, chrome, cx)
                        .disabled(busy || (operation == "start" && running))
                        .on_click(cx.listener(move |this, _, _, cx| this.operate_source(operation, resource_id.clone(), cx))),
                )
            })
            .when_some(error, |el, error| el.child(feedback(("paper-texsource-file-error", index), self.t("paper.texsource.failed"), error, pero_theme::FeedbackKind::Error, chrome)))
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
                    Ok(listing) => { open.files = listing.files; open.limits = listing.limitations; open.archive = listing.archive; open.files_error = None; }
                    Err(error) => open.files_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    pub(super) fn open_recorded_member(&mut self, resource_id: String, member_id: String, start_line: Option<u32>, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_mut() else { return };
        if open.open_files.as_deref() != Some(resource_id.as_str()) {
            open.open_files = Some(resource_id);
            open.files.clear();
            open.limits.clear(); open.archive.clear(); open.shown = None;
            open.file_page = None;
            open.preview = None;
            open.comparison = None; open.compared_pdf = None;
        }
        if let Some(line) = start_line {
            self.read_source_file(member_id, line, cx);
        } else {
            self.read_source_image(member_id, cx);
        }
    }

    pub(super) fn show_source_line(&mut self, member_id: String, line: u32, cx: &mut Context<Self>) {
        self.read_source_file(member_id, line, cx);
    }

    fn read_source_file(&mut self, member_id: String, start_line: u32, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if open.files_busy { return; }
        let Some(resource_id) = open.open_files.clone() else { return };
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else { return };
        let Some(body) = source_read_request(&bundle_id, &resource_id, &member_id, start_line) else { return };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() { open.files_busy = true; open.files_error = None; }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_page(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(open) = this.bundle.as_mut() else { return };
                if open.generation != generation || open.open_files.as_deref() != Some(resource_id.as_str()) { return; }
                open.files_busy = false;
                match loaded {
                    Ok(page) => { open.shown = Some(page.member_id.clone()); open.file_page = Some(page); open.preview = None; open.files_error = None; }
                    Err(error) => open.files_error = Some(error),
                }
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
        let failed = open.files_error.is_some();
        let error = open.files_error.clone();
        let busy = open.files_busy;
        let pdfs = open.detail.as_ref().map(|detail| pdf_download_targets(detail).into_iter().filter_map(|id| detail.resources.iter().find(|resource| resource.id == id).map(|resource| (id, resource.title.clone()))).collect::<Vec<_>>()).unwrap_or_default();
        let compare_buttons: Vec<AnyElement> = pdfs.iter().enumerate().map(|(index, (id, title))| self.compare_pdf_button(index, id, title, busy, cx)).collect();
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
                            open.limits.clear(); open.archive.clear(); open.shown = None;
                            open.file_page = None;
                            open.preview = None;
                            open.comparison = None; open.compared_pdf = None;
                            open.files_error = None;
                        }
                        cx.notify();
                    })),
            )
            .when(busy && files.is_empty(), |el| el.child(self.t("paper.texfile.loading")))
            .when_some(error, |el, error| el.child(feedback("paper-texfile-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)))
            .when(!busy && files.is_empty() && !failed, |el| el.child(empty_state(self.t("paper.texfile.empty"), None, chrome)))
            .when(!files.is_empty() && page.is_none() && preview.is_none(), |el| el.child(self.t("paper.texfile.choose")))
            .when_some(preview, |el, bytes| {
                el.child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texfile.preview")))
                    .child(img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes))).max_w_full().max_h(px(360.)).object_fit(gpui_kit::ObjectFit::Contain))
            })
            .children(rows)
            .children(warnings.into_iter().enumerate().map(|(index, (path, warning))| feedback(("paper-texfile-warning", index), path, warning, pero_theme::FeedbackKind::Warning, chrome)))
            .children(limits.iter().map(|limit| div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(limit.clone())))
            .children(identity)
            .when(!compare_buttons.is_empty(), |el| el.child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texfile.compare_note"))).children(compare_buttons))
            .when_some(comparison, |el, comparison| el.child(self.comparison_summary(&comparison, chrome)).children(comparison_rows))
            .when_some(page_view, |el, page| el.child(page))
            .into_any_element()
    }

    fn read_source_image(&mut self, member_id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if open.files_busy { return; }
        let Some(resource_id) = open.open_files.clone() else { return };
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else { return };
        let Some(body) = source_image_request(&bundle_id, &resource_id, &member_id) else { return };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() { open.files_busy = true; open.files_error = None; }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_image(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(open) = this.bundle.as_mut() else { return };
                if open.generation != generation || open.open_files.as_deref() != Some(resource_id.as_str()) { return; }
                open.files_busy = false;
                match loaded {
                    Ok(png) => { open.preview = Some(png); open.file_page = None; open.shown = Some(member_id.clone()); open.files_error = None; }
                    Err(error) => open.files_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn source_file_row(&self, index: usize, file: &SourceFile, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let member_id = file.id.clone();
        let readable = source_file_readable(file);
        let image = file.kind == SourceFileKind::Image;
        let image_id = member_id.clone();
        let trailing = source_file_trailing(self.t(source_file_kind_key(file.kind)), file.size, file.line_count, self.t("paper.texfile.line_count"));
        list_row(("paper-texfile", index), file.path.clone(), Some(SharedString::from(trailing)), None, false, None, chrome)
            .when(readable && !busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.read_source_file(member_id.clone(), 1, cx))))
            .when(image && !busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.read_source_image(image_id.clone(), cx))))
            .into_any_element()
    }

    fn source_page(&self, page: &SourcePage, structures: &[SourceStructure], busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let member_id = page.member_id.clone();
        let structure_rows: Vec<AnyElement> = structures.iter().enumerate().map(|(index, structure)| self.source_structure_row(index, &member_id, structure, busy, cx)).collect();
        let chrome = Chrome::from_app(cx);
        let next = page.next_line;
        let member_id = page.member_id.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(self.t("paper.texfile.lines").replace("{start}", &page.start_line.to_string()).replace("{end}", &page.end_line.to_string()).replace("{total}", &page.total_lines.to_string()))
            .child(div().whitespace_normal().child(page.content.clone()))
            .when_some(next, |el, next| {
                el.child(
                    action_button("paper-texfile-next", self.t("paper.texfile.next"), pero_theme::ActionKind::Ghost, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.read_source_file(member_id.clone(), next, cx))),
                )
            })
            .when(self.compiled_jump() && page.start_line >= 1, |el| {
                let member_id = page.member_id.clone();
                let line = page.start_line;
                el.child(action_button("paper-tex-open-compiled", self.t("paper.tex.open_compiled"), pero_theme::ActionKind::Ghost, chrome, cx).disabled(busy || self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.locate_compiled_line(member_id.clone(), line, cx))))
            })
            .when(!structure_rows.is_empty(), |el| {
                el.child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texfile.structure_note"))).children(structure_rows)
            })
            .into_any_element()
    }

    fn compare_pdf_button(&self, index: usize, pdf_id: &str, title: &str, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let pdf_id = pdf_id.to_string();
        action_button(("paper-texfile-compare", index), format!("{} · {title}", self.t("paper.texfile.compare")), pero_theme::ActionKind::Ghost, chrome, cx)
            .disabled(busy)
            .on_click(cx.listener(move |this, _, _, cx| this.compare_source(pdf_id.clone(), cx)))
            .into_any_element()
    }

    fn compare_source(&mut self, pdf_id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if open.files_busy { return; }
        let Some(resource_id) = open.open_files.clone() else { return };
        let Some(bundle_id) = open.detail.as_ref().map(|detail| detail.id.clone()) else { return };
        let Some(body) = source_compare_request(&bundle_id, &resource_id, &pdf_id) else { return };
        let generation = open.generation;
        if let Some(open) = self.bundle.as_mut() { open.files_busy = true; open.files_error = None; }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_comparison(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(open) = this.bundle.as_mut() else { return };
                if open.generation != generation || open.open_files.as_deref() != Some(resource_id.as_str()) { return; }
                open.files_busy = false;
                match loaded {
                    Ok(comparison) => { open.comparison = Some(comparison); open.compared_pdf = Some(pdf_id.clone()); open.files_error = None; }
                    Err(error) => open.files_error = Some(error),
                }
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

    fn compiled_jump(&self) -> bool {
        self.tex_nav.as_ref().is_some_and(|nav| self.bundle.as_ref().is_some_and(|bundle| bundle.id == nav.bundle_id) && tex_locate_path(&nav.preview_id).is_some())
    }

    fn locate_compiled_line(&mut self, member_id: String, line: u32, cx: &mut Context<Self>) {
        if self.tex_busy { return; }
        let Some(nav) = self.tex_nav.clone() else { return; };
        if self.bundle.as_ref().is_none_or(|bundle| bundle.id != nav.bundle_id) { return; }
        let Some(path) = tex_locate_path(&nav.preview_id) else { return; };
        let Some(body) = tex_line_request(&member_id, line) else { return; };
        self.tex_busy = true;
        self.tex_note = None;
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
                    Ok(location) if location.page >= 1 => this.open_compiled_page(paper_id, location.page, cx),
                    Ok(_) => { if let Some(open) = this.bundle.as_mut() { open.files_error = Some(unmapped); } cx.notify(); }
                    Err(error) => { if let Some(open) = this.bundle.as_mut() { open.files_error = Some(error); } cx.notify(); }
                }
            });
        }).detach();
    }

    pub(super) fn open_linked_page(&mut self, id: String, page: u32, cx: &mut Context<Self>) {
        let bundle = self.bundle.clone();
        self.open_saved_paper(id, cx);
        self.bundle = bundle;
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = page.max(1);
        }
    }

    fn source_structure_row(&self, index: usize, member_id: &str, structure: &SourceStructure, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let member_id = member_id.to_string();
        let start = structure.start_line;
        let (title, notes) = source_structure_notes(structure);
        let row = list_row(("paper-tex-structure", index), title, Some(SharedString::from(format!("{}–{}", structure.start_line, structure.end_line))), None, false, None, chrome)
            .when(!busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.read_source_file(member_id.clone(), start, cx))));
        div()
            .flex()
            .flex_col()
            .child(row)
            .children(notes.into_iter().map(|note| div().px(chrome.geo(SPACE_12)).text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).whitespace_normal().child(note)))
            .into_any_element()
    }
}

fn source_action_key(action: PdfAction) -> &'static str {
    match action {
        PdfAction::Start => "paper.texsource.start",
        PdfAction::Retry => "paper.texsource.retry",
        PdfAction::Restore => "paper.texsource.restore",
        PdfAction::Cancel => "paper.texsource.cancel",
    }
}

fn pdf_action_key(action: PdfAction) -> &'static str {
    match action {
        PdfAction::Start => "paper.pdf.start",
        PdfAction::Retry => "paper.pdf.retry",
        PdfAction::Restore => "paper.pdf.restore",
        PdfAction::Cancel => "paper.pdf.cancel",
    }
}
