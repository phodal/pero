//! Saved TeX source files and an already compiled preview.
use super::super::model::{highlight_locate_request, is_identity, parse_highlight_regions, parse_source_files, parse_source_image, parse_source_page, parse_tex, parse_tex_job, parse_tex_location, pdf_download_request, PdfCompareChoice, saved_pdf_version, source_file_blocked, source_file_kind_key, source_file_readable, source_file_trailing, source_image_request, source_line_marked, source_list_request, source_offset_request, source_pixel_size, source_read_request, source_structure_notes, source_window_lines, SourceStructureNote, tex_autostart, tex_can_browse, tex_compile_request, tex_entry_path, tex_job_path, tex_locate_path, tex_path, tex_point_request, tex_retry, tex_source_missing, PdfRegion, ReadingView, SourceFile, SourceFileKind, SourcePage, SourceStructure, TexJobStatus, TexOverview};

#[derive(Clone)]
pub(super) struct TexNav {
    pub(super) paper_id: String,
    pub(super) bundle_id: String,
    pub(super) resource_id: String,
    pub(super) preview_id: String,
    pub(super) source: Option<SourcePage>,
    pub(super) line: u32,
    pub(super) anchor_page: u32,
    pub(super) anchor: Vec<PdfRegion>,
    pub(super) files_open: bool,
    pub(super) files_busy: bool,
    pub(super) files: Vec<SourceFile>,
    pub(super) files_error: Option<String>,
    pub(super) archive: String,
    pub(super) shown: Option<String>,
    pub(super) image: Option<Vec<u8>>,
    pub(super) retry: Option<TexFileRetry>,
}

#[derive(Clone)]
pub(super) enum TexFileRetry {
    List,
    File(String, u32),
    Offset(String, u32),
    Image(String),
}

#[derive(Clone, Copy)]
enum PreviewWindow {
    Lines(u32),
    Offset(u32),
}
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{ActionKind, Chrome, FeedbackKind, SPACE_8, SPACE_12, TYPE_CAPTION, action_button, feedback, feedback_actions, list_row};
use super::super::model::SourceMatch;

impl PaperWorkspace {
    pub(super) fn load_tex(&mut self, paper_id: String, generation: u64, compile: bool, cx: &mut Context<Self>) {
        let Some(path) = tex_path(&paper_id) else {
            return;
        };
        self.tex_load_failed = false;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    parse_tex(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id);
                if !current {
                    return;
                }
                if let Ok(tex) = loaded {
                    this.tex_load_failed = false;
                    let preview_id = tex.preview.as_ref().map(|preview| preview.id.clone()).unwrap_or_default();
                    if tex_can_browse(&tex) || (tex.navigable && tex_locate_path(&preview_id).is_some()) {
                        let kept = this.tex_nav.clone().filter(|nav| nav.paper_id == paper_id && nav.bundle_id == tex.bundle_id);
                        this.tex_nav = Some(TexNav {
                            paper_id: paper_id.clone(),
                            bundle_id: tex.bundle_id.clone(),
                            resource_id: tex.resource_id.clone(),
                            preview_id,
                            source: kept.as_ref().and_then(|nav| nav.source.clone()),
                            line: kept.as_ref().map(|nav| nav.line).unwrap_or(0),
                            anchor_page: kept.as_ref().map(|nav| nav.anchor_page).unwrap_or(0),
                            anchor: kept.as_ref().map(|nav| nav.anchor.clone()).unwrap_or_default(),
                            files_open: kept.as_ref().is_some_and(|nav| nav.files_open),
                            files_busy: false,
                            files: kept.as_ref().map(|nav| nav.files.clone()).unwrap_or_default(),
                            files_error: kept.as_ref().and_then(|nav| nav.files_error.clone()),
                            archive: kept.as_ref().map(|nav| nav.archive.clone()).unwrap_or_default(),
                            shown: kept.as_ref().and_then(|nav| nav.shown.clone()),
                            image: kept.as_ref().and_then(|nav| nav.image.clone()),
                            retry: kept.as_ref().and_then(|nav| nav.retry.clone()),
                        });
                    } else if this.tex_nav.as_ref().is_some_and(|nav| nav.paper_id == paper_id) {
                        this.tex_nav = None;
                    }
                    if tex.available || tex.preview.is_some() || !tex.entries.is_empty() {
                        if let Some(reading) = this.reading.as_mut() {
                            reading.tex = Some(tex);
                        }
                        this.touch_object();
                    }
                    if compile { this.maybe_compile_tex(cx); }
                } else {
                    this.tex_load_failed = true;
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn tex_navigation_notice(&self, note: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        if !super::super::model::dismisses_tex_navigation(self.tex_nav_failed) {
            return div().text_color(chrome.palette.text_muted).child(note).into_any_element();
        }
        feedback("paper-tex-navigation-error", note, "", FeedbackKind::Error, chrome).child(feedback_actions(
            [action_button("paper-tex-navigation-dismiss", self.t("error.dismiss"), ActionKind::Ghost, chrome, cx)
                .on_click(cx.listener(|this, _, _, cx| {
                    if super::super::model::dismisses_tex_navigation(this.tex_nav_failed) {
                        this.tex_note = None;
                        this.tex_nav_failed = false;
                    }
                    cx.notify();
                }))
                .into_any_element()],
            chrome,
        )).into_any_element()
    }

    pub(super) fn tex_bar(&self, tex: &TexOverview, previewing: bool, cx: &mut Context<Self>) -> AnyElement {
        let located = self.tex_nav.as_ref().and_then(|nav| nav.source.clone()).map(|page| self.preview_source(&page, cx));
        let reload = self.tex_load_failed.then(|| self.tex_reload_row(cx));
        let files_open = self.tex_nav.as_ref().is_some_and(|nav| nav.files_open);
        let file_list = files_open.then(|| self.tex_file_list(cx));
        let navigation = self.tex_note.clone().filter(|note| !(self.tex_failed && note == self.t("paper.tex.failed"))).map(|note| self.tex_navigation_notice(note, cx));
        let chrome = Chrome::from_app(cx);
        let files = tex.entries.iter().map(|entry| entry.path.as_str()).filter(|path| !path.is_empty()).collect::<Vec<_>>().join(", ");
        let choices: Vec<(String, String)> = tex.entries.iter().filter(|entry| !entry.id.is_empty()).map(|entry| (entry.id.clone(), entry.path.clone())).collect();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(chrome.geo(SPACE_8))
            .when(!files.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(files)))
            .when(tex.engine && tex.preview.is_none() && !choices.is_empty(), |el| {
                let bundle = tex.bundle_id.clone();
                let resource = tex.resource_id.clone();
                let named = choices.len() > 1;
                el.children(choices.iter().enumerate().map(|(index, (entry, path))| {
                    let (bundle, resource, entry) = (bundle.clone(), resource.clone(), entry.clone());
                    let label = if named && !path.is_empty() { format!("{} {}", self.t("paper.tex.compile"), path) } else { self.t(if self.tex_busy { "paper.tex.compiling" } else { "paper.tex.compile" }).to_string() };
                    action_button(SharedString::from(format!("paper-tex-compile-{index}")), label, ActionKind::Primary, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.compile_tex(bundle.clone(), resource.clone(), entry.clone(), cx)))
                }))
            })
            .when(tex.engine && tex.preview.is_some() && !tex.source_map, |el| {
                let entry = if is_identity(&tex.preview_entry_id) { tex.preview_entry_id.clone() } else { tex.entry_id.clone() };
                let bundle = tex.bundle_id.clone();
                let resource = tex.resource_id.clone();
                el.when(is_identity(&entry), |el| {
                    el.child(action_button("paper-tex-rebuild", self.t(if self.tex_busy { "paper.tex.compiling" } else { "paper.tex.rebuild" }), ActionKind::Primary, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.compile_tex(bundle.clone(), resource.clone(), entry.clone(), cx))))
                })
            })
            .when(self.tex_busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.packages"))))
            .when(!tex.engine && tex.available && tex.preview.is_none(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.engine"))).child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.install"))))
            .when(tex.engine && tex.available && tex.preview.is_none() && tex.entries.is_empty() && !self.tex_busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.no_main"))))
            .when_some(reload, |el, row| el.child(row))
            .when(!tex.navigation_ready && (tex.preview.is_some() || !tex.entries.is_empty()), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.sync"))))
            .when(tex.navigable, |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.tex.navigation"))))
            .when(tex_can_browse(tex), |el| {
                let open = self.tex_nav.as_ref().is_some_and(|nav| nav.files_open);
                let busy = self.tex_nav.as_ref().is_some_and(|nav| nav.files_busy);
                el.child(
                    action_button("paper-tex-files", self.t(if open { "paper.texfile.close" } else { "paper.texfile.browse" }), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_tex_files(cx))),
                )
            })
            .when_some(file_list, |el, list| el.child(list))
            .when(tex_source_missing(tex), |el| {
                let id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.empty"))).child(
                    action_button("paper-tex-fetch-again", self.t("paper.texsource.start"), ActionKind::Primary, chrome, cx)
                        .disabled(self.tex_busy || self.files.busy || id.is_empty())
                        .on_click(cx.listener(move |this, _, _, cx| this.start_files(id.clone(), true, cx))),
                )
            })
            .when(!tex.available && tex.preview.is_none() && tex.entries.is_empty(), |el| {
                let id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.empty"))).child(
                    action_button("paper-tex-fetch", self.t("paper.texsource.start"), ActionKind::Primary, chrome, cx)
                        .disabled(self.tex_busy || self.files.busy || id.is_empty())
                        .on_click(cx.listener(move |this, _, _, cx| this.start_files(id.clone(), true, cx))),
                )
            })
            .when(tex.preview.is_some() && !tex.preview_entry.is_empty(), |el| {
                let mut line = self.t("paper.tex.derived").replace("{file}", &tex.preview_entry);
                if !tex.preview_engine.is_empty() {
                    line = format!("{line} · {}", tex.preview_engine);
                }
                if tex.warnings {
                    line = format!("{line} / {}", self.t("paper.tex.warnings"));
                }
                el.child(div().text_color(chrome.palette.text_muted).child(line))
            })
            .when(tex.preview.is_some() && (!tex.preview_archive.is_empty() || !tex.preview_log.is_empty()), |el| {
                let open = self.tex_details;
                let archive = tex.preview_archive.clone();
                let log = tex.preview_log.clone();
                el.child(
                    action_button("paper-tex-details", self.t("paper.tex.diagnostics"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.tex_details = !this.tex_details;
                            cx.notify();
                        })),
                )
                .when(open && !archive.is_empty(), |el| el.child(list_row("paper-tex-preview-archive", self.t("paper.source.digest"), Some(SharedString::from(archive)), None, false, None, chrome)))
                .when(open && !log.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(log)))
            })
            .when(self.tex_failed, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.failed"))))
            .when_some(navigation, |el, note| el.child(note))
            .when(!self.tex_busy && !self.tex_main.is_empty() && (self.tex_failed || self.tex_note.is_some()), |el| el.child(div().text_color(chrome.palette.text_muted).child(format!("{} {}", self.t("paper.tex.main"), self.tex_main))))
            .when(self.tex_failed && tex.preview.is_some(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.retained"))))
            .when(self.tex_failed, |el| {
                let entry = tex_retry(tex).unwrap_or("").to_string();
                let bundle = tex.bundle_id.clone();
                let resource = tex.resource_id.clone();
                el.when(is_identity(&entry), |el| {
                    el.child(action_button("paper-tex-retry", self.t(if self.tex_busy { "paper.tex.compiling" } else { "paper.tex.retry" }), ActionKind::Primary, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.compile_tex(bundle.clone(), resource.clone(), entry.clone(), cx))))
                })
            })
            .when_some(self.tex_log.clone(), |el, log| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(log)))
            .when_some(located, |el, source| el.child(source))
            .when(previewing && tex.navigable, |el| {
                let preview_id = tex.preview.as_ref().map(|preview| preview.id.clone()).unwrap_or_default();
                let page = self.reading.as_ref().map(|reading| reading.pdf_page).unwrap_or(1);
                el.child(action_button("paper-tex-top", self.t("paper.tex.top"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy).on_click({
                    let preview_id = preview_id.clone();
                    cx.listener(move |this, _, _, cx| this.locate_tex_point(preview_id.clone(), page, 0.5, 0.15, cx))
                })).child(action_button("paper-tex-source", self.t("paper.tex.source"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy).on_click({
                    let preview_id = preview_id.clone();
                    cx.listener(move |this, _, _, cx| this.locate_tex_point(preview_id.clone(), page, 0.5, 0.5, cx))
                })).child(action_button("paper-tex-bottom", self.t("paper.tex.bottom"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.locate_tex_point(preview_id.clone(), page, 0.5, 0.85, cx))))
            })
            .when(tex.preview.is_some(), |el| {
                el.child(
                    action_button("paper-tex-preview", self.t(if previewing { "paper.tex.pdf" } else { "paper.tex.preview" }), ActionKind::Ghost, chrome, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.choose_reading(if previewing { ReadingView::Pdf } else { ReadingView::Tex }, cx))),
                )
            })
            .into_any_element()
    }

    pub(super) fn maybe_compile_tex(&mut self, cx: &mut Context<Self>) {
        if self.tex_busy { return; }
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.view != Some(ReadingView::Tex) { return; }
        let Some(tex) = reading.tex.clone() else { return };
        let Some(entry) = tex_autostart(&tex) else { return };
        self.compile_tex(tex.bundle_id.clone(), tex.resource_id.clone(), entry.to_string(), cx);
    }

    pub(super) fn tex_reload_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let paper_id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
        let generation = self.reading.as_ref().map(|reading| reading.generation).unwrap_or(0);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.load_failed").to_string()))
            .child(action_button("paper-tex-reload", self.t("paper.tex.reload"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.load_tex(paper_id.clone(), generation, true, cx))))
            .into_any_element()
    }

    fn compile_tex(&mut self, bundle_id: String, resource_id: String, entry_id: String, cx: &mut Context<Self>) {
        if self.tex_busy { return; }
        let Some(path) = self.reading.as_ref().and_then(|reading| tex_path(&reading.id)) else { return; };
        let Some(body) = tex_compile_request(&bundle_id, &resource_id, &entry_id) else { return; };
        let paper_id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
        let generation = self.reading.as_ref().map(|reading| reading.generation).unwrap_or(0);
        self.tex_main = self.reading.as_ref().and_then(|reading| reading.tex.as_ref()).and_then(|tex| tex_entry_path(&tex.entries, &entry_id)).unwrap_or("").to_string();
        self.tex_busy = true;
        self.tex_note = None;
        self.tex_log = None;
        self.tex_failed = false;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let started = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string())?;
                parse_tex_job(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                match started {
                    Ok(job) => this.watch_tex(paper_id, generation, job, cx),
                    Err(error) => { this.tex_busy = false; this.tex_failed = true; this.tex_nav_failed = false; this.tex_note = Some(error); cx.notify(); }
                }
            });
        }).detach();
    }

    fn watch_tex(&mut self, paper_id: String, generation: u64, job: super::super::model::TexJob, cx: &mut Context<Self>) {
        if job.status != TexJobStatus::Running {
            self.finish_tex(paper_id, generation, job, cx);
            return;
        }
        let Some(path) = tex_job_path(&job.id) else { self.tex_busy = false; return; };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_tex_job(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                match loaded {
                    Ok(job) => this.watch_tex(paper_id, generation, job, cx),
                    Err(error) => { this.tex_busy = false; this.tex_failed = true; this.tex_nav_failed = false; this.tex_note = Some(error); cx.notify(); }
                }
            });
        }).detach();
    }

    fn finish_tex(&mut self, paper_id: String, generation: u64, job: super::super::model::TexJob, cx: &mut Context<Self>) {
        self.tex_busy = false;
        if job.status == TexJobStatus::Failed {
            self.tex_failed = true;
            self.tex_log = (!job.diagnostics.is_empty()).then_some(job.diagnostics);
            self.tex_nav_failed = false; self.tex_note = Some(job.failure.key().map(|key| self.t(key).to_string()).unwrap_or_else(|| if job.error.is_empty() { self.t("paper.tex.failed").to_string() } else { job.error }));
        } else if let Some(reading) = self.reading.as_mut().filter(|reading| reading.generation == generation && reading.id == paper_id) {
            if let Some(preview) = job.preview {
                if let Some(tex) = reading.tex.as_mut() {
                    tex.preview_entry = job.preview_entry;
                    tex.preview = Some(preview);
                    reading.tex_preview = true;
                    reading.view = Some(ReadingView::Tex);
                }
            }
            self.tex_note = None;
            self.tex_log = None;
            self.tex_failed = false;
            self.tex_main.clear();
            self.load_tex(paper_id, generation, false, cx);
        }
        cx.notify();
    }

    pub(super) fn locate_tex_point(&mut self, preview_id: String, page: u32, x: f64, y: f64, cx: &mut Context<Self>) {
        if self.tex_busy { return; }
        let Some(path) = tex_locate_path(&preview_id) else { return; };
        let Some(body) = tex_point_request(page, x, y) else { return; };
        self.tex_busy = true;
        self.tex_note = None;
        self.tex_nav_failed = false;
        self.tex_log = None;
        self.tex_failed = false;
        self.tex_main.clear();
        if let Some(nav) = self.tex_nav.as_mut() {
            nav.source = None;
            nav.line = 0;
            nav.anchor_page = 0;
            nav.anchor.clear();
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let located = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string())?;
                parse_tex_location(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.tex_busy = false;
                match located {
                    Ok(location) => {
                        this.tex_note = Some(if location.path.is_empty() { location.line.to_string() } else { format!("{}:{}", location.path, location.line) });
                        let same_bundle = this.tex_nav.as_ref().is_some_and(|nav| this.bundle.as_ref().is_some_and(|bundle| bundle.id == nav.bundle_id));
                        if same_bundle { this.show_source_line(location.member_id.clone(), location.line, cx); }
                        this.load_preview_source(location.member_id, location.line, cx);
                    }
                    Err(error) => { this.tex_note = Some(error); this.tex_nav_failed = true; }
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_preview_source(&mut self, member_id: String, line: u32, cx: &mut Context<Self>) {
        self.load_preview_read(member_id, PreviewWindow::Lines(line), cx);
    }

    fn load_preview_read(&mut self, member_id: String, window: PreviewWindow, cx: &mut Context<Self>) {
        let Some(preview_id) = self.tex_nav.as_ref().map(|nav| nav.preview_id.clone()) else { return };
        let Some(tex) = self.reading.as_ref().and_then(|reading| reading.tex.clone()) else { return };
        let failed_id = member_id.clone();
        let retry = match window {
            PreviewWindow::Lines(line) => TexFileRetry::File(failed_id, line),
            PreviewWindow::Offset(start) => TexFileRetry::Offset(failed_id, start),
        };
        let Some(body) = (match window {
            PreviewWindow::Lines(line) => source_read_request(&tex.bundle_id, &tex.resource_id, &member_id, line, Some(line.saturating_add(19))),
            PreviewWindow::Offset(start) => source_offset_request(&tex.bundle_id, &tex.resource_id, &member_id, start, None),
        }) else { return };
        if self.tex_nav.as_ref().is_some_and(|nav| nav.files_busy) { return; }
        if let Some(nav) = self.tex_nav.as_mut() { nav.files_busy = true; }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_page(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if let Some(nav) = this.tex_nav.as_mut() { nav.files_busy = false; }
                if this.tex_nav.as_ref().is_none_or(|nav| nav.preview_id != preview_id) {
                    cx.notify();
                    return;
                }
                match loaded {
                    Ok(page) => {
                        if let Some(nav) = this.tex_nav.as_mut() {
                            nav.line = page.start_line;
                            nav.shown = Some(page.member_id.clone());
                            nav.source = Some(page);
                            nav.image = None;
                            nav.files_error = None;
                            nav.retry = None;
                        }
                    }
                    Err(error) => {
                        if this.tex_nav.as_ref().is_some_and(|nav| nav.files_open) {
                            if let Some(nav) = this.tex_nav.as_mut() {
                                nav.files_error = Some(error);
                                nav.retry = Some(retry);
                            }
                        } else {
                            this.tex_nav_failed = false; this.tex_note = Some(error);
                        }
                    }
                }
                cx.notify();
            });
        }).detach();
    }

    fn toggle_tex_files(&mut self, cx: &mut Context<Self>) {
        let Some(tex) = self.reading.as_ref().and_then(|reading| reading.tex.clone()) else { return };
        if !tex_can_browse(&tex) { return; }
        let paper_id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
        let open = self.tex_nav.as_ref().is_some_and(|nav| nav.paper_id == paper_id && nav.files_open);
        if self.tex_nav.as_ref().is_none_or(|nav| nav.paper_id != paper_id || nav.bundle_id != tex.bundle_id) {
            let preview_id = tex.preview.as_ref().map(|preview| preview.id.clone()).unwrap_or_default();
            self.tex_nav = Some(TexNav {
                paper_id,
                bundle_id: tex.bundle_id.clone(),
                resource_id: tex.resource_id.clone(),
                preview_id,
                source: None,
                line: 0,
                anchor_page: 0,
                anchor: Vec::new(),
                files_open: false,
                files_busy: false,
                files: Vec::new(),
                files_error: None,
                archive: String::new(),
                shown: None,
                image: None,
                retry: None,
            });
        }
        let Some(nav) = self.tex_nav.as_mut() else { return };
        nav.files_open = !open;
        if nav.files_open {
            nav.files_error = None;
        }
        let fetch = nav.files_open && nav.files.is_empty();
        if fetch { self.load_tex_file_list(cx); }
        cx.notify();
    }

    fn load_tex_file_list(&mut self, cx: &mut Context<Self>) {
        let Some(nav) = self.tex_nav.as_ref() else { return };
        if nav.files_busy { return; }
        let Some(body) = source_list_request(&nav.bundle_id, &nav.resource_id) else { return };
        let paper_id = nav.paper_id.clone();
        let bundle_id = nav.bundle_id.clone();
        if let Some(nav) = self.tex_nav.as_mut() {
            nav.files_busy = true;
            nav.files_error = None;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_files(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(nav) = this.tex_nav.as_mut() else { return };
                if nav.paper_id != paper_id || nav.bundle_id != bundle_id { return; }
                nav.files_busy = false;
                match loaded {
                    Ok(listing) => { nav.archive = listing.archive; nav.files = listing.files; nav.files_error = None; nav.retry = None; }
                    Err(error) => { nav.files_error = Some(error); nav.retry = Some(TexFileRetry::List); }
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_tex_image(&mut self, member_id: String, cx: &mut Context<Self>) {
        let Some(nav) = self.tex_nav.as_ref() else { return };
        if nav.files_busy { return; }
        let shown_id = member_id.clone();
        let Some(body) = source_image_request(&nav.bundle_id, &nav.resource_id, &member_id) else { return };
        let paper_id = nav.paper_id.clone();
        let bundle_id = nav.bundle_id.clone();
        if let Some(nav) = self.tex_nav.as_mut() {
            nav.files_busy = true;
            nav.files_error = None;
            nav.source = None;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                parse_source_image(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(nav) = this.tex_nav.as_mut() else { return };
                if nav.paper_id != paper_id || nav.bundle_id != bundle_id { return; }
                nav.files_busy = false;
                match loaded {
                    Ok(image) => { nav.shown = Some(shown_id); nav.image = Some(image.bytes); nav.files_error = None; nav.retry = None; if !image.notice.warning.is_empty() { this.tex_nav_failed = false; this.tex_note = Some(image.notice.warning); } }
                    Err(error) => { nav.files_error = Some(error); nav.retry = Some(TexFileRetry::Image(shown_id)); }
                }
                cx.notify();
            });
        }).detach();
    }

    fn tex_file_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let nav = self.tex_nav.as_ref();
        let busy = nav.is_some_and(|nav| nav.files_busy);
        let files = nav.map(|nav| nav.files.clone()).unwrap_or_default();
        let error = nav.and_then(|nav| nav.files_error.clone());
        let image = nav.and_then(|nav| nav.image.clone());
        let shown = nav.and_then(|nav| nav.shown.clone());
        let archive = nav.map(|nav| nav.archive.clone()).unwrap_or_default();
        let failed = error.is_some();
        let selected = shown.as_ref().and_then(|id| files.iter().find(|file| &file.id == id)).cloned();
        let warning = selected.as_ref().filter(|file| !file.warning.is_empty()).map(|file| file.warning.clone());
        let identity = selected.as_ref().map(|file| self.source_file_identity(file, &archive, cx)).unwrap_or_default();
        let structures = selected.as_ref().map(|file| self.reader_structures(file, busy, cx)).unwrap_or_default();
        let chrome = Chrome::from_app(cx);
        let mut rows = Vec::new();
        for (index, file) in files.iter().enumerate() {
            let read_id = file.id.clone();
            let image_id = file.id.clone();
            let readable = source_file_readable(file);
            let pictured = file.kind == SourceFileKind::Image && file.preview;
            let blocked = source_file_blocked(file).map(|key| self.t(key).to_string());
            let trailing = source_file_trailing(self.t(source_file_kind_key(file.kind)), file.size, file.line_count, self.t("paper.texfile.line_count"));
            rows.push(
                list_row(("paper-tex-reader-file", index), file.path.clone(), Some(SharedString::from(trailing)), None, shown.as_deref() == Some(file.id.as_str()), None, chrome)
                    .when(readable && !busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.load_preview_read(read_id.clone(), PreviewWindow::Offset(0), cx))))
                    .when(pictured && !busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.load_tex_image(image_id.clone(), cx))))
                    .when(blocked.is_some() && !busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                        this.tex_nav_failed = false; this.tex_note = blocked.clone();
                        cx.notify();
                    })))
                    .into_any_element(),
            );
        }
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(busy && files.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.texfile.loading"))))
            .when_some(error, |el, error| {
                el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(error)).child(
                    action_button("paper-tex-read-retry", self.t("paper.texfile.retry"), ActionKind::Ghost, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.retry_tex_file(cx))),
                )
            })
            .when(!busy && files.is_empty() && !failed, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.texfile.empty"))))
            .when(!files.is_empty() && self.tex_nav.as_ref().is_some_and(|nav| nav.source.is_none() && nav.image.is_none()), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.texfile.choose"))))
            .children(rows)
            .when_some(warning, |el, warning| el.child(div().whitespace_normal().text_color(chrome.palette.warning).child(warning)))
            .children(identity)
            .when(!structures.is_empty(), |el| el.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texfile.structure_note"))).children(structures))
            .when_some(image, |el, bytes| {
                el.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texfile.preview"))).child(
                    img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes))).max_w_full().max_h(px(360.)).object_fit(gpui_kit::ObjectFit::Contain),
                )
            })
            .into_any_element()
    }

    fn reader_structures(&self, file: &SourceFile, busy: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chrome = Chrome::from_app(cx);
        file.structures.iter().enumerate().map(|(index, structure)| {
            let member_id = file.id.clone();
            let start = structure.start_line;
            let offset = structure.start;
            let (title, notes) = source_structure_notes(structure);
            let row = list_row(("paper-tex-reader-structure", index), title, Some(SharedString::from(format!("{}–{}", structure.start_line, structure.end_line))), None, false, None, chrome)
                .when(!busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(start) = offset { this.load_preview_read(member_id.clone(), PreviewWindow::Offset(start), cx); } else { this.load_preview_source(member_id.clone(), start, cx); }
                })));
            div()
                .flex()
                .flex_col()
                .child(row)
                .children(notes.iter().map(|note| div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).whitespace_normal().child(self.structure_line(note))))
                .into_any_element()
        }).collect()
    }

    fn structure_line(&self, note: &SourceStructureNote) -> String {
        match note {
            SourceStructureNote::Caption(text) => text.clone(),
            SourceStructureNote::Reference(text) => format!("{}: {text}", self.t("paper.texfile.reference")),
            SourceStructureNote::Context(text) => format!("{}: {text}", self.t("paper.texfile.context")),
        }
    }

    fn retry_tex_file(&mut self, cx: &mut Context<Self>) {
        let Some(retry) = self.tex_nav.as_ref().and_then(|nav| nav.retry.clone()) else { return };
        if let Some(nav) = self.tex_nav.as_mut() {
            nav.files_error = None;
            nav.retry = None;
        }
        match retry {
            TexFileRetry::List => self.load_tex_file_list(cx),
            TexFileRetry::File(id, line) => self.load_preview_source(id, line, cx),
            TexFileRetry::Offset(id, start) => self.load_preview_read(id, PreviewWindow::Offset(start), cx),
            TexFileRetry::Image(id) => self.load_tex_image(id, cx),
        }
    }

    fn preview_source(&self, page: &SourcePage, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let mark = self.tex_nav.as_ref().filter(|nav| nav.line >= 1).map(|nav| (page.member_id.as_str(), nav.line));
        let mut rows = Vec::new();
        for (number, text) in source_window_lines(&page.content, page.start_line) {
            let member_id = page.member_id.clone();
            let marked = source_line_marked(&page.member_id, number, mark);
            let label = self.t("paper.texfile.preview_line").replace("{line}", &number.to_string());
            let jump = self.tex_nav.as_ref().is_some_and(|nav| !nav.files_busy && tex_locate_path(&nav.preview_id).is_some());
            rows.push(div().flex().gap(chrome.geo(SPACE_8)).child(action_button(("paper-tex-preview-line", number as usize), number.to_string(), ActionKind::Ghost, chrome, cx).tooltip(label).disabled(self.tex_busy || !jump).on_click(cx.listener(move |this, _, _, cx| this.locate_compiled_line(member_id.clone(), number, cx)))).child(div().whitespace_normal().when(marked, |line| line.bg(chrome.palette.accent_soft).px(chrome.geo(SPACE_8))).child(text)).into_any_element());
        }
        let member_id = page.member_id.clone();
        let origin = page.start;
        let lines = self.t("paper.texfile.lines").replace("{start}", &page.start_line.to_string()).replace("{end}", &page.end_line.to_string()).replace("{total}", &page.total_lines.to_string());
        let mut window = div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(div().child(page.path.clone())).child(div().text_color(chrome.palette.text_muted).child(lines)).when(!page.notice.warning.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.warning).child(page.notice.warning.clone()))).children(rows).child(action_button("paper-tex-preview-start", self.t("paper.texfile.start"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy || origin == Some(0) || (origin.is_none() && page.start_line <= 1)).on_click(cx.listener(move |this, _, _, cx| {
            if origin.is_some() { this.load_preview_read(member_id.clone(), PreviewWindow::Offset(0), cx); } else { this.load_preview_source(member_id.clone(), 1, cx); }
        })));
        let member_id = page.member_id.clone();
        if let Some(next) = page.next_start {
            window = window.child(action_button("paper-tex-preview-next", self.t("paper.texfile.next"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.load_preview_read(member_id.clone(), PreviewWindow::Offset(next), cx))));
        } else if page.start.is_none() {
            if let Some(next) = page.next_line {
                window = window.child(action_button("paper-tex-preview-next", self.t("paper.texfile.next"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.load_preview_source(member_id.clone(), next, cx))));
            }
        }
        window.into_any_element()
    }

    pub(super) fn open_compiled_page(&mut self, paper_id: String, page: u32, rects: Vec<PdfRegion>, cx: &mut Context<Self>) {
        let page = page.max(1);
        if let Some(nav) = self.tex_nav.as_mut() {
            nav.anchor_page = page;
            nav.anchor = rects;
        }
        if self.reading.as_ref().is_some_and(|reading| reading.id == paper_id && reading.record.is_some()) {
            if let Some(reading) = self.reading.as_mut() {
                reading.pdf_page = page;
                reading.tex_preview = true;
                reading.view = Some(ReadingView::Tex);
            }
            cx.notify();
            return;
        }
        let bundle = self.bundle.clone();
        self.open_saved_paper(paper_id, cx);
        self.bundle = bundle;
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = page;
            reading.tex_preview = true;
            reading.view = Some(ReadingView::Tex);
        }
        cx.notify();
    }

    pub(super) fn open_compared_match(&mut self, pdf_id: String, document_id: String, file_digest: String, page: u32, start: usize, end: usize, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if open.files_busy { return; }
        let bundle_id = open.id.clone();
        let generation = open.generation;
        let Some(body) = pdf_download_request("status", &bundle_id, &pdf_id) else { return };
        if let Some(open) = self.bundle.as_mut() { open.files_busy = true; open.files_error = None; }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let checked = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/pdf", body).map_err(|error| error.to_string())?;
                let Some(saved) = saved_pdf_version(&bytes)? else { return Ok(None) };
                if saved.document_id != document_id || saved.file_digest != file_digest {
                    return Ok(None);
                }
                let regions = if let Some(locate) = highlight_locate_request(&document_id, &file_digest, page, start, end) {
                    let located = apps.app_api("paper-agent", "POST", "/api/pdf/locate", locate).map_err(|error| error.to_string())?;
                    parse_highlight_regions(&located)?
                } else {
                    Vec::new()
                };
                Ok(Some((saved.paper_id, regions)))
            }).await;
            let _ = this.update(cx, |this, cx| {
                let current = this.bundle.as_ref().is_some_and(|open| open.generation == generation && open.id == bundle_id);
                if let Some(open) = this.bundle.as_mut() {
                    if open.generation == generation { open.files_busy = false; }
                }
                if !current { cx.notify(); return; }
                match checked {
                    Ok(Some((paper_id, regions))) => {
                        let bundle = this.bundle.clone();
                        this.open_saved_paper(paper_id, cx);
                        this.bundle = bundle;
                        if let Some(reading) = this.reading.as_mut() {
                            reading.pdf_page = page.max(1);
                            if end > start {
                                reading.focus_span = Some((page, start, end));
                                reading.focus_regions = regions;
                            }
                        }
                    }
                    Ok(None) => {
                        let message = this.t("paper.texfile.version").to_string();
                        if let Some(open) = this.bundle.as_mut() { open.files_error = Some(message); }
                    }
                    Err(error) => {
                        if let Some(open) = this.bundle.as_mut() { open.files_error = Some(error); }
                    }
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn source_window(&self, page: &SourcePage, busy: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chrome = Chrome::from_app(cx);
        let mark = self.bundle.as_ref().and_then(|open| open.source_mark.clone());
        let mut rows = Vec::new();
        if self.compiled_jump() {
            for (number, text) in source_window_lines(&page.content, page.start_line) {
                let member_id = page.member_id.clone();
                let marked = source_line_marked(&page.member_id, number, mark.as_ref().map(|(id, line)| (id.as_str(), *line)));
                let label = self.t("paper.texfile.preview_line").replace("{line}", &number.to_string());
                rows.push(
                    div()
                        .flex()
                        .gap(chrome.geo(SPACE_8))
                        .child(
                            action_button(("paper-tex-line", number as usize), number.to_string(), ActionKind::Ghost, chrome, cx)
                                .tooltip(label)
                                .disabled(busy || self.tex_busy)
                                .on_click(cx.listener(move |this, _, _, cx| this.locate_compiled_line(member_id.clone(), number, cx))),
                        )
                        .child(div().whitespace_normal().when(marked, |line| line.bg(chrome.palette.accent_soft).px(chrome.geo(SPACE_8))).child(text))
                        .into_any_element(),
                );
            }
        } else {
            rows.push(div().whitespace_normal().child(page.content.clone()).into_any_element());
        }
        let member_id = page.member_id.clone();
        let origin = page.start;
        rows.push(
            action_button("paper-texfile-start", self.t("paper.texfile.start"), ActionKind::Ghost, chrome, cx)
                .disabled(busy || origin == Some(0) || (origin.is_none() && page.start_line <= 1))
                .on_click(cx.listener(move |this, _, _, cx| this.read_source_file(member_id.clone(), 1, origin.map(|_| 0), None, cx)))
                .into_any_element(),
        );
        let member_id = page.member_id.clone();
        if let Some(next) = page.next_start {
            rows.push(
                action_button("paper-texfile-next", self.t("paper.texfile.next"), ActionKind::Ghost, chrome, cx)
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| this.read_source_file(member_id.clone(), 1, Some(next), None, cx)))
                    .into_any_element(),
            );
        } else if page.start.is_none() {
            if let Some(next) = page.next_line {
                rows.push(
                    action_button("paper-texfile-next", self.t("paper.texfile.next"), ActionKind::Ghost, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.read_source_file(member_id.clone(), next, None, None, cx)))
                        .into_any_element(),
                );
            }
        }
        rows
    }

    pub(super) fn source_file_identity(&self, file: &SourceFile, archive: &str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chrome = Chrome::from_app(cx);
        let mut rows = Vec::new();
        if !archive.is_empty() {
            rows.push(list_row("paper-tex-archive", self.t("paper.texfile.archive"), Some(SharedString::from(archive.to_string())), None, false, None, chrome).into_any_element());
        }
        if !file.digest.is_empty() {
            rows.push(list_row("paper-tex-member", self.t("paper.texfile.member_sha"), Some(SharedString::from(file.digest.clone())), None, false, None, chrome).into_any_element());
        }
        rows.push(list_row("paper-tex-member-id", self.t("paper.texfile.member_id"), Some(SharedString::from(file.id.clone())), None, false, None, chrome).into_any_element());
        if !file.preview_digest.is_empty() {
            rows.push(list_row("paper-tex-preview-sha", self.t("paper.texfile.preview_sha"), Some(SharedString::from(file.preview_digest.clone())), None, false, None, chrome).into_any_element());
        }
        if file.kind == SourceFileKind::Image {
            let original = source_pixel_size(file.original_width, file.original_height).unwrap_or_else(|| self.t("paper.texfile.not_recorded").to_string());
            let preview = source_pixel_size(file.preview_width, file.preview_height).unwrap_or_else(|| self.t("paper.texfile.not_recorded").to_string());
            rows.push(list_row("paper-tex-original", self.t("paper.texfile.original_image"), Some(SharedString::from(original)), None, false, None, chrome).into_any_element());
            rows.push(list_row("paper-tex-preview-px", self.t("paper.texfile.preview_image"), Some(SharedString::from(preview)), None, false, None, chrome).into_any_element());
        }
        rows
    }

    pub(super) fn comparison_rows(&self, comparison: &super::super::model::SourceComparison, busy: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        comparison.matches.iter().enumerate().map(|(index, item)| self.comparison_row(index, item, busy, cx)).collect()
    }

    fn comparison_row(&self, index: usize, item: &SourceMatch, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let paper_id = item.paper_id.clone();
        let page = item.page;
        let document_id = item.document_id.clone();
        let file_digest = item.file_digest.clone();
        let start = item.start;
        let end = item.end;
        let pdf_id = self.bundle.as_ref().and_then(|open| open.compared_pdf.clone());
        let title = if item.caption.is_empty() { item.path.clone() } else { item.caption.clone() };
        let lines = self.t("paper.source_report.match").replace("{start}", &item.start_line.to_string()).replace("{end}", &item.end_line.to_string()).replace("{page}", &page.to_string());
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-tex-match", index), title, Some(SharedString::from(format!("{} · {}", item.path, lines))), None, false, None, chrome))
            .when(!item.quote.is_empty(), |el| el.child(div().whitespace_normal().child(item.quote.clone())))
            .when(!item.archive_digest.is_empty(), |el| el.child(list_row(("paper-tex-match-archive", index), self.t("paper.texfile.archive"), Some(SharedString::from(item.archive_digest.clone())), None, false, None, chrome)))
            .when(!item.member_digest.is_empty(), |el| el.child(list_row(("paper-tex-match-member", index), self.t("paper.texfile.member_sha"), Some(SharedString::from(item.member_digest.clone())), None, false, None, chrome)))
            .when(!item.file_digest.is_empty(), |el| el.child(list_row(("paper-tex-match-pdf", index), self.t("paper.texfile.pdf_sha"), Some(SharedString::from(item.file_digest.clone())), None, false, None, chrome)))
            .when(!item.document_id.is_empty(), |el| el.child(list_row(("paper-tex-match-document", index), self.t("paper.texfile.pdf_document"), Some(SharedString::from(item.document_id.clone())), None, false, None, chrome)))
            .when(!paper_id.is_empty() || pdf_id.is_some(), |el| {
                el.child(
                    action_button(("paper-tex-match-open", index), self.t("paper.texfile.open_page").replace("{n}", &page.to_string()), ActionKind::Primary, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(pdf_id) = pdf_id.clone() {
                                if !document_id.is_empty() && !file_digest.is_empty() {
                                    this.open_compared_match(pdf_id, document_id.clone(), file_digest.clone(), page, start, end, cx);
                                    return;
                                }
                            }
                            if !paper_id.is_empty() {
                                this.open_linked_page(paper_id.clone(), page, cx);
                            }
                        })),
                )
            })
            .into_any_element()
    }

    pub(super) fn source_file_row(&self, index: usize, file: &SourceFile, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let member_id = file.id.clone();
        let readable = source_file_readable(file);
        let image = file.kind == SourceFileKind::Image && file.preview;
        let blocked = source_file_blocked(file).is_some();
        let image_id = member_id.clone();
        let blocked_id = member_id.clone();
        let trailing = source_file_trailing(self.t(source_file_kind_key(file.kind)), file.size, file.line_count, self.t("paper.texfile.line_count"));
        let selected = self.bundle.as_ref().and_then(|open| open.shown.as_deref()).is_some_and(|id| id == file.id);
        list_row(("paper-texfile", index), file.path.clone(), Some(SharedString::from(trailing)), None, selected, None, chrome)
            .when(readable && !busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.read_source_file(member_id.clone(), 1, Some(0), None, cx))))
            .when(image && !busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.read_source_image(image_id.clone(), cx))))
            .when(blocked && !busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.show_unreadable_file(blocked_id.clone(), cx))))
            .into_any_element()
    }

    pub(super) fn source_page(&self, page: &SourcePage, structures: &[SourceStructure], busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let member_id = page.member_id.clone();
        let structure_rows: Vec<AnyElement> = structures.iter().enumerate().map(|(index, structure)| self.source_structure_row(index, &member_id, structure, busy, cx)).collect();
        let window = self.source_window(page, busy, cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(self.t("paper.texfile.lines").replace("{start}", &page.start_line.to_string()).replace("{end}", &page.end_line.to_string()).replace("{total}", &page.total_lines.to_string()))
            .children(window)
            .when(!structure_rows.is_empty(), |el| {
                el.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.texfile.structure_note"))).children(structure_rows)
            })
            .into_any_element()
    }

    pub(super) fn compare_pdf_button(&self, index: usize, choice: &PdfCompareChoice, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let pdf_id = choice.id.clone();
        let address = (!choice.original_url.is_empty()).then(|| SharedString::from(choice.original_url.clone()));
        list_row(
            ("paper-texfile-pdf", index),
            choice.title.clone(),
            address,
            None,
            false,
            Some(
                action_button(("paper-texfile-compare", index), self.t("paper.texfile.compare"), ActionKind::Ghost, chrome, cx)
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| this.compare_source(pdf_id.clone(), cx)))
                    .into_any_element(),
            ),
            chrome,
        )
        .into_any_element()
    }

    fn source_structure_row(&self, index: usize, member_id: &str, structure: &SourceStructure, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let member_id = member_id.to_string();
        let start = structure.start_line;
        let offset = structure.start;
        let (title, notes) = source_structure_notes(structure);
        let row = list_row(("paper-tex-structure", index), title, Some(SharedString::from(format!("{}–{}", structure.start_line, structure.end_line))), None, false, None, chrome)
            .when(!busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.read_source_file(member_id.clone(), start, offset, None, cx))));
        div()
            .flex()
            .flex_col()
            .child(row)
            .children(notes.iter().map(|note| div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).whitespace_normal().child(self.structure_line(note))))
            .into_any_element()
    }
}
