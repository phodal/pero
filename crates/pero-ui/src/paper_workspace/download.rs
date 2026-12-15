//! Download a library paper's PDF, and its TeX when the review can pair one.
use super::super::library_files::{acquire_body, files_confirm_body, files_export_body, files_path, files_prepare_body, parse_acquire_job, parse_file_choice, parse_file_review, parse_saved_copy, poll_limit, AcquireJob, FileChoice, FileReview, SavedCopy};
use super::super::model::{accept_pdf, pdf_file_path, research_draft_request};
use super::super::paper_ask::{queued_download, QueuedDownload};
use super::PaperWorkspace;
use gpui::{prelude::*, *};
use gpui_kit::component::Disableable;
use pero_theme::{ActionKind, Chrome, FeedbackKind, SPACE_8, action_button, feedback, feedback_actions, list_row};
use std::time::Duration;

pub(super) struct FileDesk {
    paper_id: String,
    tex: bool,
    generation: u64,
    stage: &'static str,
    saved: String,
    tex_path: String,
    warnings: Vec<String>,
    error: Option<String>,
    pub(super) busy: bool,
    stopping: bool,
}

impl FileDesk {
    pub(super) fn idle() -> Self {
        Self { paper_id: String::new(), tex: false, generation: 0, stage: "", saved: String::new(), tex_path: String::new(), warnings: Vec::new(), error: None, busy: false, stopping: false }
    }
}

impl PaperWorkspace {
    pub(super) fn start_files(&mut self, id: String, tex: bool, cx: &mut Context<Self>) {
        if self.files.busy {
            return;
        }
        let Some(path) = files_path(&id) else {
            return;
        };
        self.files.generation += 1;
        let generation = self.files.generation;
        self.files.paper_id = id;
        self.files.tex = tex;
        self.files.stage = "paper.files.preparing";
        self.files.saved.clear();
        self.files.tex_path.clear();
        self.files.warnings.clear();
        self.files.error = None;
        self.files.busy = true;
        self.files.stopping = false;
        cx.spawn(async move |this, cx| {
            let outcome = save_files(path, tex, generation, &this, cx).await;
            let _ = this.update(cx, |this, cx| {
                if this.files.generation != generation {
                    return;
                }
                this.files.busy = false;
                this.files.stopping = false;
                let failed = outcome.is_err();
                let reading_id = this.reading.as_ref().map(|reading| reading.id.clone());
                let finished = this.files.paper_id.clone();
                match outcome {
                    Ok(saved) => {
                        this.files.saved = saved.pdf;
                        this.files.tex_path = saved.tex;
                        this.files.stage = "paper.files.done";
                        if !this.files.saved.is_empty() {
                            this.refresh_acquired_notes(&finished, cx);
                        }
                        this.refresh(cx);
                    }
                    Err(error) if error == "cancelled" => {
                        this.files.stage = "";
                        if !this.files.saved.is_empty() {
                            this.refresh_acquired_notes(&finished, cx);
                            this.refresh(cx);
                        }
                    }
                    Err(error) => {
                        this.files.error = Some(match error.as_str() {
                            "still" => this.t("paper.files.waiting").to_string(),
                            "pdf" => this.t("paper.files.unavailable").to_string(),
                            "tex" => this.t("paper.files.tex_unavailable").to_string(),
                            _ => error,
                        });
                        if !this.files.saved.is_empty() {
                            this.refresh_acquired_notes(&finished, cx);
                            this.refresh(cx);
                        }
                    }
                }
                match queued_download(this.queued_ask, reading_id.as_deref(), &finished, failed) {
                    QueuedDownload::Ask => this.ask_reader(true, cx),
                    QueuedDownload::Start(id) => this.start_files(id, false, cx),
                    QueuedDownload::Hold => {}
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn stop_files(&mut self, cx: &mut Context<Self>) {
        if !self.files.busy || self.files.stopping {
            return;
        }
        // The owner waits for the in-flight response and cancels its exact job;
        // keep Retry disabled until that owner has reconciled the Stop.
        self.files.stopping = true;
        self.files.stage = "paper.files.stopping";
        self.queued_ask = false;
        cx.notify();
    }

    pub(super) fn reader_download(&self, paper: &super::super::model::PaperRecord, cx: &mut Context<Self>) -> Option<AnyElement> {
        let active = self.files.paper_id == paper.id;
        let shown = paper.pdf_url.is_some() || paper.has_cached_pdf || !paper.arxiv_url.is_empty() || (active && (self.files.busy || self.files.error.is_some() || !self.files.saved.is_empty()));
        shown.then(|| self.file_panel(paper, cx))
    }

    pub(super) fn file_panel(&self, paper: &super::super::model::PaperRecord, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let can_pdf = paper.pdf_url.is_some() || paper.has_cached_pdf;
        let can_tex = !paper.arxiv_url.is_empty();
        let active = self.files.paper_id == paper.id;
        let busy = self.files.busy;
        if !can_pdf && !can_tex && !(active && (busy || self.files.error.is_some() || !self.files.saved.is_empty())) {
            return div().into_any_element();
        }
        let tex = self.files.tex;
        let pdf_id = paper.id.clone();
        let tex_id = pdf_id.clone();
        let retry_id = pdf_id.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(can_pdf, |el| {
                el.child(
                    action_button("paper-files-pdf", self.t("paper.files.pdf"), ActionKind::Ghost, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.start_files(pdf_id.clone(), false, cx))),
                )
            })
            .when(can_tex, |el| {
                el.child(
                    action_button("paper-files-tex", self.t("paper.files.tex"), ActionKind::Ghost, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.start_files(tex_id.clone(), true, cx))),
                )
            })
            .when(active && busy, |el| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.t(self.files.stage))).child(
                    action_button("paper-files-cancel", self.t("paper.files.cancel"), ActionKind::Ghost, chrome, cx).disabled(self.files.stopping).on_click(cx.listener(|this, _, _, cx| this.stop_files(cx))),
                )
            })
            .when(active && self.files.error.is_some(), |el| {
                let error = self.files.error.clone().unwrap_or_default();
                el.child(
                    feedback("paper-files-error", self.t("paper.files.failed"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                        [action_button("paper-files-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.start_files(retry_id.clone(), tex, cx)))
                            .into_any_element()],
                        chrome,
                    )),
                )
            })
            .when(active && !self.files.saved.is_empty(), |el| {
                let pdf = self.files.saved.clone();
                let tex_path = self.files.tex_path.clone();
                let id = paper.id.clone();
                el.child(list_row("paper-files-saved", self.t("paper.files.done"), Some(pdf.into()), None, false, None, chrome))
                    .when(!tex_path.is_empty(), |row| row.child(list_row("paper-files-tex-saved", self.t("paper.files.tex"), Some(tex_path.into()), None, false, None, chrome)))
                    .children(self.files.warnings.iter().enumerate().map(|(index, warning)| feedback(("paper-files-warning", index), warning.clone(), "", pero_theme::FeedbackKind::Warning, chrome)))
                    .child(action_button("paper-files-read", self.t("paper.read"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx))))
            })
            .into_any_element()
    }

    pub(super) fn save_original_pdf(&mut self, cx: &mut Context<Self>) {
        if self.highlight_busy { return; }
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview { return; }
        let read = reading.generation;
        let Some(document_id) = reading.pdf.as_ref().map(|pdf| pdf.id.clone()) else { return };
        let Some(path) = pdf_file_path(&document_id) else { return };
        self.highlight_busy = true;
        self.clear_pdf_action();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                accept_pdf(&bytes).map_err(|_| "paper.pdf.file_invalid".to_string())?;
                Ok::<Vec<u8>, String>(bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.highlight_busy = false;
                if !this.reading.as_ref().is_some_and(|reading| reading.generation == read) {
                    cx.notify();
                    return;
                }
                match loaded {
                    Ok(bytes) => this.write_original_pdf(bytes, read, cx),
                    Err(error) => {
                        let key = error == "paper.pdf.file_invalid";
                        this.show_pdf_action(if key { this.t("paper.pdf.file_invalid").to_string() } else { error }, true);
                        cx.notify();
                    }
                }
            });
        }).detach();
    }

    fn write_original_pdf(&mut self, bytes: Vec<u8>, read: u64, cx: &mut Context<Self>) {
        let directory = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&directory, Some("paper.pdf"));
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            let Ok(Ok(Some(path))) = selected else { return };
            let written = cx.background_executor().spawn(async move {
                std::fs::write(&path, bytes).map(|_| path.file_name().and_then(|name| name.to_str()).unwrap_or("paper.pdf").to_string()).map_err(|error| error.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if !this.reading.as_ref().is_some_and(|reading| reading.generation == read) { return; }
                let (note, failed) = match written {
                    Ok(name) => (this.t("paper.pdf.downloaded").replace("{name}", &name), false),
                    Err(error) => (error, true),
                };
                this.show_pdf_action(note, failed);
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn export_references(&mut self, id: String, cx: &mut Context<Self>) {
        if self.revisions.busy {
            return;
        }
        let Some(body) = super::super::research_record::record_export_request(&id) else { return };
        self.revisions.busy = true;
        self.revisions.error = None;
        self.revisions.message = None;
        self.revisions.ticket = self.revisions.ticket.wrapping_add(1);
        let ticket = self.revisions.ticket;
        let record_id = id.clone();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/record", body).map_err(|error| error.to_string())?;
                super::super::research_record::accept_record_index(&bytes, &id)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                this.revisions.busy = false;
                match loaded {
                    Ok(bytes) => this.write_record_index(record_id, bytes, ticket, cx),
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn export_handoff(&mut self, record_id: String, item_id: String, attempt_id: String, cx: &mut Context<Self>) {
        if self.revisions.busy || !self.revisions.handoff_notes {
            return;
        }
        let Some(body) = super::super::research_record::record_handoff_request(&record_id, &item_id, &attempt_id) else { return };
        self.revisions.busy = true;
        self.revisions.error = None;
        self.revisions.message = None;
        self.revisions.ticket = self.revisions.ticket.wrapping_add(1);
        let ticket = self.revisions.ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/record-handoff", body).map_err(|error| error.to_string())?;
                super::super::research_record::accept_handoff(&bytes).map_err(|key| key.to_string())?;
                Ok::<Vec<u8>, String>(bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                this.revisions.busy = false;
                match loaded {
                    Ok(bytes) => this.write_handoff(record_id, attempt_id, bytes, ticket, cx),
                    Err(error) => this.revisions.error = Some(if error == "paper.record.handoff.invalid" { this.t("paper.record.handoff.invalid").to_string() } else { error }),
                }
                cx.notify();
            });
        }).detach();
    }

    fn write_handoff(&mut self, record_id: String, attempt_id: String, bytes: Vec<u8>, ticket: u64, cx: &mut Context<Self>) {
        let name = format!("research-{}-{}.zip", record_id.chars().take(12).collect::<String>(), attempt_id.chars().take(12).collect::<String>());
        let directory = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&directory, Some(&name));
        let saved_name = name.clone();
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            let Ok(Ok(Some(path))) = selected else { return };
            let written = cx.background_executor().spawn(async move { std::fs::write(&path, bytes).map_err(|error| error.to_string()) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                match written {
                    Ok(()) => this.revisions.message = Some(this.t("paper.record.exported").replace("{name}", &saved_name)),
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn write_report(&mut self, filename: String, content: String, generation: u64, cx: &mut Context<Self>) {
        let bytes = content.into_bytes();
        let directory = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&directory, Some(&filename));
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            let Ok(Ok(Some(path))) = selected else { return };
            let written = cx.background_executor().spawn(async move {
                let name = path.file_name().and_then(|item| item.to_str()).map(str::to_string).unwrap_or(filename);
                std::fs::write(&path, bytes).map(|_| name).map_err(|error| error.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if !this.record.as_ref().is_some_and(|record| record.generation == generation) {
                    return;
                }
                let (note, failed) = match written {
                    Ok(name) => (this.t("paper.record.exported").replace("{name}", &name), false),
                    Err(error) => (error, true),
                };
                if let Some(record) = this.record.as_mut() {
                    record.export_note = Some(note);
                    record.export_failed = failed;
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn export_notice(&self, note: String, failed: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        if !super::super::report_text::dismisses_export_failure(failed) {
            return div().text_color(chrome.palette.text_muted).child(note).into_any_element();
        }
        feedback("paper-report-export-error", note, "", FeedbackKind::Error, chrome).child(feedback_actions(
            [action_button("paper-report-export-dismiss", self.t("error.dismiss"), ActionKind::Ghost, chrome, cx)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(record) = this.record.as_mut() {
                        if super::super::report_text::dismisses_export_failure(record.export_failed) {
                            record.export_note = None;
                            record.export_failed = false;
                        }
                    }
                    cx.notify();
                }))
                .into_any_element()],
            chrome,
        )).into_any_element()
    }

    fn write_record_index(&mut self, id: String, bytes: Vec<u8>, ticket: u64, cx: &mut Context<Self>) {
        let name = format!("research-record-{}.json", id.chars().take(12).collect::<String>());
        let directory = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&directory, Some(&name));
        let saved_name = name.clone();
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            let Ok(Ok(Some(path))) = selected else { return };
            let written = cx.background_executor().spawn(async move { std::fs::write(&path, bytes).map_err(|error| error.to_string()) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                match written {
                    Ok(()) => this.revisions.message = Some(this.t("paper.record.exported").replace("{name}", &saved_name)),
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }
}

async fn save_files(path: String, tex: bool, generation: u64, this: &WeakEntity<PaperWorkspace>, cx: &mut AsyncApp) -> Result<SavedCopy, String> {
    let mut review = post_review(cx, &path, files_prepare_body(None).ok_or_else(|| "Invalid files".to_string())?).await?;
    let mut polls = 0;
    loop {
        if let Err(stopped) = still(this, cx, generation) {
            if review.status == "inspecting" {
                if let Some(body) = research_draft_request(&review.draft_id, true) {
                    post(cx, "/api/research/inspect", body).await?;
                }
            }
            return Err(stopped);
        }
        if review.status != "inspecting" {
            break;
        }
        if review.draft_id.is_empty() || polls == poll_limit() {
            return Err(if review.error.is_empty() { "still".to_string() } else { review.error });
        }
        polls += 1;
        cx.background_executor().timer(Duration::from_millis(700)).await;
        // Keep the current draft available for cancellation after the wait.
        if still(this, cx, generation).is_ok() {
            let body = files_prepare_body(Some(&review.draft_id)).ok_or_else(|| "Invalid files".to_string())?;
            review = post_review(cx, &path, body).await?;
        }
    }
    if review.status != "ready" || !review.pdf_available {
        return Err(if review.error.is_empty() { "pdf".to_string() } else { review.error });
    }
    if tex && !review.tex_available {
        return Err(if review.tex_reason.is_empty() { "tex".to_string() } else { review.tex_reason });
    }
    let confirm = files_confirm_body(&review.draft_id, &review.review_id, tex).ok_or_else(|| "Invalid files".to_string())?;
    let choice = post_choice(cx, &path, confirm).await?;
    if !choice.pdf_resource.is_empty() && !choice.bundle_id.is_empty() {
        set_stage(this, cx, generation, "paper.files.pdf_stage").await?;
        let job = acquire(cx, this, generation, "/api/research/pdf", &choice.bundle_id, &choice.pdf_resource, "completed").await?;
        this.update(cx, |this, cx| {
            this.files.warnings = job.warnings;
            cx.notify();
        }).map_err(|_| "cancelled".to_string())?;
    }
    set_stage(this, cx, generation, "paper.files.saving").await?;
    let mut saved = post_copy(cx, &path, files_export_body(&choice.document_id, &choice.bundle_id, &choice.pdf_resource, None).ok_or_else(|| "Invalid files".to_string())?).await?;
    remember_copy(this, cx, generation, &saved).await?;
    if tex {
        still(this, cx, generation)?;
        if !choice.source_resource.is_empty() && !choice.bundle_id.is_empty() {
            set_stage(this, cx, generation, "paper.files.tex_stage").await?;
            let _ = acquire(cx, this, generation, "/api/research/source", &choice.bundle_id, &choice.source_resource, "source_available").await?;
            set_stage(this, cx, generation, "paper.files.saving").await?;
        }
        let source = (!choice.source_resource.is_empty()).then_some(choice.source_resource.as_str());
        let body = files_export_body(&choice.document_id, &choice.bundle_id, &choice.pdf_resource, source).ok_or_else(|| "Invalid files".to_string())?;
        saved = post_copy(cx, &path, body).await?;
        if saved.tex.is_empty() {
            return Err(if saved.tex_note.is_empty() { "tex".to_string() } else { saved.tex_note });
        }
    }
    Ok(saved)
}

async fn acquire(cx: &mut AsyncApp, this: &WeakEntity<PaperWorkspace>, generation: u64, path: &'static str, bundle: &str, resource: &str, success: &str) -> Result<AcquireJob, String> {
    if bundle.is_empty() || resource.is_empty() {
        return Err("Invalid files".to_string());
    }
    still(this, cx, generation)?;
    let job_request = |operation| acquire_body(operation, bundle, resource).ok_or_else(|| "Invalid files".to_string());
    let mut job = post_job(cx, path, job_request("status")?).await?;
    let mut may_start = true;
    let mut polls = 0;
    loop {
        if let Err(stopped) = still(this, cx, generation) {
            if job.status == "running" {
                post_job(cx, path, job_request("cancel")?).await?;
            }
            return Err(stopped);
        }
        if may_start && job.status != "running" && !(job.status == success && job.local) {
            may_start = false;
            job = post_job(cx, path, job_request("start")?).await?;
            continue;
        }
        may_start = false;
        if job.status != "running" {
            break;
        }
        if polls == poll_limit() {
            return Err(if job.error.is_empty() { "still".to_string() } else { job.error });
        }
        polls += 1;
        cx.background_executor().timer(Duration::from_millis(700)).await;
        if still(this, cx, generation).is_ok() {
            job = post_job(cx, path, job_request("status")?).await?;
        }
    }
    if job.status != success || !job.local {
        return Err(if job.error.is_empty() { if success == "source_available" { "tex" } else { "pdf" }.to_string() } else { job.error });
    }
    Ok(job)
}

async fn remember_copy(this: &WeakEntity<PaperWorkspace>, cx: &mut AsyncApp, generation: u64, saved: &SavedCopy) -> Result<(), String> {
    let pdf = saved.pdf.clone();
    this.update(cx, |this, _| {
        if this.files.generation == generation {
            this.files.saved = pdf;
        }
    })
    .map_err(|_| "cancelled".to_string())?;
    Ok(())
}

fn still(this: &WeakEntity<PaperWorkspace>, cx: &mut AsyncApp, generation: u64) -> Result<(), String> {
    let running = this.update(cx, |this, _| this.files.generation == generation && !this.files.stopping).map_err(|_| "cancelled".to_string())?;
    running.then_some(()).ok_or_else(|| "cancelled".to_string())
}

async fn set_stage(this: &WeakEntity<PaperWorkspace>, cx: &mut AsyncApp, generation: u64, stage: &'static str) -> Result<(), String> {
    still(this, cx, generation)?;
    this.update(cx, |this, cx| {
        if this.files.generation == generation {
            this.files.stage = stage;
            cx.notify();
        }
    })
    .map_err(|_| "cancelled".to_string())?;
    Ok(())
}

async fn post_review(cx: &mut AsyncApp, path: &str, body: Vec<u8>) -> Result<FileReview, String> {
    parse_file_review(&post(cx, path, body).await?)
}

async fn post_choice(cx: &mut AsyncApp, path: &str, body: Vec<u8>) -> Result<FileChoice, String> {
    parse_file_choice(&post(cx, path, body).await?)
}

async fn post_job(cx: &mut AsyncApp, path: &str, body: Vec<u8>) -> Result<AcquireJob, String> {
    parse_acquire_job(&post(cx, path, body).await?)
}

async fn post_copy(cx: &mut AsyncApp, path: &str, body: Vec<u8>) -> Result<SavedCopy, String> {
    parse_saved_copy(&post(cx, path, body).await?)
}

async fn post(cx: &mut AsyncApp, path: &str, body: Vec<u8>) -> Result<Vec<u8>, String> {
    let apps = crate::native::apps();
    let path = path.to_string();
    cx.background_executor().spawn(async move { apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string()) }).await
}
