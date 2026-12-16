//! Select the pinned Fisher Table III cell, freeze a comparison, and run that protocol.
use super::super::fisher::{accept_fisher_archive, fisher_archive_name, fisher_archive_request, fisher_comparison, fisher_freeze_request, fisher_logs_request, fisher_notebook_name, fisher_pdf, fisher_receipt_ready, fisher_receipt_request, fisher_run_request, fisher_select_request, fisher_source_note, fisher_status_request, parse_fisher_freeze, parse_fisher_link, parse_fisher_logs, parse_fisher_notebook, parse_fisher_selection, parse_fisher_status, CheckedFisher, FisherAttempt, FisherMode, FisherStatus};
use super::super::model::{paper_api_path, pdf_document_path, ReadingView};
use super::super::research_record::AttemptRef;
use super::PaperWorkspace;
use gpui_kit::{component::{input::InputState, *}, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, TYPE_CAPTION, action_button, empty_state, feedback, list_row, list_surface, segmented_option, segmented_track};

pub(super) struct FisherDesk {
    pub review_open: bool,
    review_details: bool,
    review_marker: FocusHandle,
    pub mode: FisherMode,
    pub confirmed: bool,
    pub editing: bool,
    pub seen: bool,
    pub observations: bool,
    pub item: Option<String>,
    pub attempt: Option<String>,
    pub log: Option<FisherLog>,
    pub saved: Option<String>,
    pub pending: Option<PendingRun>,
    pub receipt: Option<CheckedFisher>,
    pub focus_attempt: bool,
    pub tolerance: Entity<InputState>,
    pub lower: Entity<InputState>,
    pub upper: Entity<InputState>,
}

pub(super) struct FisherLog {
    pub attempt_id: String,
    pub text: String,
    pub truncated: bool,
}

#[derive(Clone)]
pub(super) struct PendingRun {
    pub request_id: String,
    pub item_id: String,
    pub spec_id: String,
}

impl FisherDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        let tolerance = cx.new(|cx| InputState::new(window, cx));
        let lower = cx.new(|cx| InputState::new(window, cx));
        let upper = cx.new(|cx| InputState::new(window, cx));
        tolerance.update(cx, |state, cx| state.set_value("0.00005", window, cx));
        Self { review_open: false, review_details: false, review_marker: cx.focus_handle(), mode: FisherMode::Absolute, confirmed: false, editing: true, seen: false, observations: false, item: None, attempt: None, log: None, saved: None, pending: None, receipt: None, focus_attempt: false, tolerance, lower, upper }
    }
}

impl PaperWorkspace {
    pub(super) fn fisher_document(&self, digest: &str) -> bool {
        !self.reading.as_ref().is_some_and(|reading| reading.tex_preview) && fisher_pdf(digest)
    }

    pub(super) fn open_fisher_receipt(&mut self, item: String, attempt: String, receipt: String, cx: &mut Context<Self>) {
        self.focus_generation = self.focus_generation.wrapping_add(1);
        let focus = self.focus_generation;
        let read = self.read_generation;
        self.pin_error = None;
        let Some(body) = fisher_receipt_request(&item, &attempt, &receipt) else { return };
        let mismatch = self.t("paper.fisher.receipt_mismatch").to_string();
        let missing = self.t("paper.fisher.receipt_missing").to_string();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let receipt_bytes = apps.app_api("paper-agent", "POST", "/api/fisher/notebook-evidence", body).map_err(|error| error.to_string())?;
                let Some(link) = parse_fisher_link(&receipt_bytes, &item, &attempt, &receipt)? else { return Err(mismatch); };
                let Some(paper_path) = paper_api_path(&link.paper_id) else { return Err(missing.clone()); };
                let Some(document_path) = pdf_document_path(&link.document_id) else { return Err(missing.clone()); };
                let paper = apps.app_api("paper-agent", "GET", &paper_path, Vec::new()).map_err(|error| error.to_string())?;
                let document = apps.app_api("paper-agent", "GET", &document_path, Vec::new()).map_err(|error| error.to_string())?;
                fisher_receipt_ready(&paper, &document, &link).ok_or(missing)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.read_generation != read || this.focus_generation != focus { return; }
                match loaded {
                    Ok(ready) => {
                        this.pin_open = Some((ready.document_id.clone(), ready.page));
                        this.open_saved_paper(ready.paper_id.clone(), cx);
                        if let Some(reading) = this.reading.as_mut() {
                            reading.focus_regions = ready.rects.clone();
                            reading.view = Some(ReadingView::Pdf);
                        }
                        this.fisher.review_open = true;
                        this.fisher_annotation = Some(ready.annotation_id.clone());
                        this.fisher_status = None;
                        this.fisher_error = None;
                        this.fisher.receipt = Some(ready);
                    }
                    Err(error) => this.pin_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn fisher_receipt_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(receipt) = self.fisher.receipt.clone() else { return div().into_any_element(); };
        let page = receipt.page;
        let rects = receipt.rects.clone();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().child(self.t("paper.fisher.receipt").to_string()))
            .child(action_button("paper-fisher-receipt-source", self.t("paper.fisher.receipt_source"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(reading) = this.reading.as_mut() {
                    reading.pdf_page = page;
                    reading.view = Some(ReadingView::Pdf);
                    reading.focus_span = None;
                    reading.focus_regions = rects.clone();
                }
                cx.notify();
            })))
            .child(self.fisher_note(format!("{}: {}", self.t("paper.fisher.receipt_result"), receipt.result), chrome))
            .child(self.fisher_note(format!("{}: {}/{}", self.t("paper.fisher.receipt_exact"), receipt.numerator, receipt.denominator), chrome))
            .child(self.fisher_note(format!("{}: {}", self.t("paper.fisher.independent"), receipt.numeric), chrome))
            .child(self.fisher_note(format!("{}: {}", self.t("paper.fisher.receipt_paper"), receipt.paper), chrome))
            .child(self.fisher_note(format!("{}: {}", self.t("paper.fisher.receipt_id"), receipt.id), chrome))
            .into_any_element()
    }

    pub(super) fn open_attempt_result(&mut self, attempt: AttemptRef, cx: &mut Context<Self>) {
        if !self.library.papers.iter().any(|paper| paper.id == attempt.paper_id) {
            self.pin_error = Some(self.t("paper.record.attempt_unavailable").to_string());
            cx.notify();
            return;
        }
        self.pin_error = None;
        if super::super::model::is_identity(&attempt.document_id) && attempt.page >= 1 {
            self.pin_open = Some((attempt.document_id.clone(), attempt.page));
        }
        self.open_saved_paper(attempt.paper_id.clone(), cx);
        self.page_image.notes_open = !attempt.fisher;
        self.fisher.review_open = attempt.fisher;
        self.fisher.focus_attempt = !attempt.annotation_id.is_empty();
        if let Some(reading) = self.reading.as_mut() {
            if attempt.page >= 1 {
                reading.pdf_page = attempt.page;
                reading.view = Some(ReadingView::Pdf);
            }
        }
        if attempt.fisher && super::super::model::is_identity(&attempt.annotation_id) {
            self.fisher.item = Some(attempt.item_id);
            self.fisher.attempt = Some(attempt.attempt_id);
            self.fisher_annotation = Some(attempt.annotation_id.clone());
            self.fisher_status = None;
            self.load_fisher_status(attempt.annotation_id, cx);
        } else if super::super::model::is_identity(&attempt.annotation_id) {
            self.open_saved_pcgym(attempt.annotation_id, attempt.item_id, attempt.attempt_id, cx);
        }
        cx.notify();
    }

    fn focus_saved_attempt(&mut self) {
        if !self.fisher.focus_attempt {
            return;
        }
        let Some(id) = self.fisher_annotation.clone().or_else(|| self.pcgym.annotation.clone()) else {
            self.fisher.focus_attempt = false;
            return;
        };
        let found = self.reading.as_ref().and_then(|reading| reading.pdf.as_ref()).and_then(|pdf| pdf.notes.iter().find(|note| note.id == id).map(|note| (note.page, note.rects.clone())));
        let Some((page, rects)) = found else {
            if self.reading.as_ref().is_some_and(|reading| reading.pdf_checked) {
                self.fisher.focus_attempt = false;
            }
            return;
        };
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = page;
            reading.focus_regions = rects;
            reading.view = Some(ReadingView::Pdf);
        }
        self.page_image.notes_open = self.fisher_annotation.is_none();
        self.fisher.focus_attempt = false;
    }

    pub(super) fn note_fisher(&mut self, cx: &mut Context<Self>) {
        self.focus_saved_attempt();
        if self.fisher.receipt.is_some() {
            return;
        }
        let Some(id) = self.reading.as_ref().and_then(|reading| reading.pdf.as_ref()).and_then(|pdf| {
            fisher_pdf(&pdf.file_digest).then(|| pdf.notes.iter().find(|note| fisher_source_note(note)).map(|note| note.id.clone())).flatten()
        }) else {
            return;
        };
        if self.fisher_annotation.as_deref() == Some(id.as_str()) && (self.fisher_status.is_some() || self.fisher_busy) {
            return;
        }
        if self.fisher_annotation.as_deref() != Some(id.as_str()) {
            let review_open = self.fisher.review_open;
            self.reset_fisher_form();
            self.fisher.review_open = review_open;
        }
        self.fisher_annotation = Some(id.clone());
        self.load_fisher_status(id, cx);
    }

    pub(super) fn reset_fisher_form(&mut self) {
        self.fisher.review_open = false;
        self.fisher.review_details = false;
        self.fisher.mode = FisherMode::Absolute;
        self.fisher.confirmed = false;
        self.fisher.editing = true;
        self.fisher.seen = false;
        self.fisher.observations = false;
        self.fisher.item = None;
        self.fisher.attempt = None;
        self.fisher.log = None;
        self.fisher.saved = None;
        self.fisher.pending = None;
        self.fisher.receipt = None;
        self.fisher.focus_attempt = false;
    }

    pub(super) fn fisher_select_button(&self, document_id: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        action_button("paper-fisher-select", self.t("paper.fisher.select"), ActionKind::Ghost, chrome, cx)
            .disabled(self.fisher_busy)
            .on_click(cx.listener(move |this, _, _, cx| this.select_fisher(document_id.clone(), cx)))
            .into_any_element()
    }

    pub(super) fn select_fisher(&mut self, document_id: String, cx: &mut Context<Self>) {
        if self.fisher_busy {
            return;
        }
        let Some(body) = fisher_select_request(&document_id) else { return };
        let generation = self.read_generation;
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/fisher/step", body).map_err(|error| error.to_string())?;
                parse_fisher_selection(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.read_generation != generation || !this.reading.as_ref().is_some_and(|reading| reading.pdf.as_ref().is_some_and(|pdf| pdf.id == document_id)) {
                    return;
                }
                this.fisher_busy = false;
                match loaded {
                    Ok(selection) => {
                        this.fisher_annotation = None;
                        this.fisher_status = None;
                        this.fisher_error = None;
                        this.fisher.review_open = true;
                        if let Some(reading) = this.reading.as_mut() {
                            reading.view = Some(ReadingView::Pdf);
                        }
                        this.show_pdf_page(selection.page, cx);
                        if let Some(reading) = this.reading.as_ref() {
                            let (id, generation) = (reading.id.clone(), reading.generation);
                            this.load_pdf(id, generation, cx);
                        }
                    }
                    Err(error) => {
                        this.fisher_error = Some(error.clone());
                        this.show_pdf_action(error, true);
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn load_fisher_status(&mut self, annotation_id: String, cx: &mut Context<Self>) {
        let Some(body) = fisher_status_request(&annotation_id) else { return };
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/fisher/step", body).map_err(|error| error.to_string())?;
                parse_fisher_status(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.fisher_annotation.as_deref() != Some(annotation_id.as_str()) {
                    return;
                }
                this.fisher_busy = false;
                match loaded {
                    Ok(status) => {
                        if !this.fisher.seen {
                            this.fisher.seen = true;
                            this.fisher.editing = status.items.is_empty();
                        }
                        if this.fisher.item.as_ref().is_none_or(|id| !status.items.iter().any(|item| &item.id == id)) {
                            this.fisher.item = status.items.last().map(|item| item.id.clone());
                        }
                        if let Some(pending) = this.fisher.pending.clone() {
                            let settled = status.items.iter().flat_map(|item| item.attempts.iter()).any(|attempt| attempt.request_id == pending.request_id && !attempt.open);
                            if settled {
                                this.fisher.item = Some(pending.item_id);
                                this.fisher.pending = None;
                            }
                        }
                        this.keep_fisher_attempt(&status);
                        this.fisher_status = Some(status);
                        this.fisher_error = None;
                    }
                    Err(error) => this.fisher_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn fisher_blocked(&self) -> bool {
        self.fisher_busy || self.fisher.pending.is_some() || self.fisher_status.as_ref().is_some_and(|status| status.running())
    }

    fn freeze_fisher(&mut self, cx: &mut Context<Self>) {
        if self.fisher_blocked() || !self.fisher.confirmed || !self.fisher.editing {
            return;
        }
        let Some(annotation) = self.fisher_annotation.clone() else { return };
        let tolerance = self.fisher.tolerance.read(cx).value().to_string();
        let lower = self.fisher.lower.read(cx).value().to_string();
        let upper = self.fisher.upper.read(cx).value().to_string();
        let comparison = match fisher_comparison(self.fisher.mode, &tolerance, &lower, &upper) {
            Ok(comparison) => comparison,
            Err(key) => {
                self.fisher_error = Some(self.t(key).to_string());
                cx.notify();
                return;
            }
        };
        let Some(body) = fisher_freeze_request(&annotation, &comparison) else { return };
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/fisher/step", body).map_err(|error| error.to_string())?;
                parse_fisher_freeze(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.fisher_busy = false;
                match loaded {
                    Ok(item) => {
                        this.fisher.item = Some(item);
                        this.fisher.editing = false;
                        this.fisher.confirmed = false;
                        this.fisher.seen = true;
                        this.load_fisher_status(annotation, cx);
                    }
                    Err(error) => {
                        this.fisher_error = Some(error);
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn run_fisher(&mut self, cx: &mut Context<Self>) {
        if self.fisher.editing || self.fisher_blocked() {
            return;
        }
        let Some(item) = self.fisher_status.as_ref().and_then(|status| status.items.iter().find(|item| self.fisher.item.as_deref() == Some(item.id.as_str()))) else { return };
        let (item_id, spec_id) = (item.id.clone(), item.spec_id.clone());
        let request_id = uuid::Uuid::new_v4().to_string();
        self.submit_fisher_run(item_id, spec_id, request_id, cx);
    }

    fn recover_fisher(&mut self, cx: &mut Context<Self>) {
        if self.fisher_busy || self.fisher_status.as_ref().is_some_and(|status| status.running()) {
            return;
        }
        let Some(pending) = self.fisher.pending.clone() else { return };
        let absent = self.fisher_status.as_ref().is_some_and(|status| !status.items.iter().flat_map(|item| item.attempts.iter()).any(|attempt| attempt.request_id == pending.request_id));
        if !absent {
            return;
        }
        self.submit_fisher_run(pending.item_id, pending.spec_id, pending.request_id, cx);
    }

    fn submit_fisher_run(&mut self, item_id: String, spec_id: String, request_id: String, cx: &mut Context<Self>) {
        let Some(annotation) = self.fisher_annotation.clone() else { return };
        let Some(body) = fisher_run_request(&item_id, &spec_id, &request_id) else { return };
        self.fisher.pending = Some(PendingRun { request_id, item_id, spec_id });
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/fisher/step", body).map_err(|error| error.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.fisher_busy = false;
                match loaded {
                    Ok(_) => this.load_fisher_status(annotation, cx),
                    Err(error) => {
                        this.fisher_error = Some(error);
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    pub(super) fn close_fisher_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.fisher.review_open = false;
        self.fisher.review_details = false;
        self.fisher.review_marker.focus(window, cx);
        cx.notify();
    }

    pub(super) fn fisher_page_marker(&self, document: &str, page: u32, width: f32, height: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pdf = self.reading.as_ref()?.pdf.as_ref()?;
        if pdf.id != document || page != 4 || !self.fisher_document(&pdf.file_digest) {
            return None;
        }
        let rect = pdf.notes.iter().find(|note| fisher_source_note(note)).and_then(|note| note.rects.first())
            .or_else(|| self.fisher.receipt.as_ref()?.rects.first())?;
        let chrome = Chrome::from_app(cx);
        Some(div().absolute()
            .left(px((0.89 * width).min(width - 86.).max(0.)))
            .top(px(((rect.y + rect.height * 0.5) as f32 * height - 17.).max(0.)))
            .child(action_button("paper-fisher-review-marker", self.t("paper.fisher.review_marker"), ActionKind::Ghost, chrome, cx)
                .bg(chrome.palette.warning_bg)
                .border_1().border_color(chrome.palette.warning)
                .track_focus(&self.fisher.review_marker)
                .on_click(cx.listener(|this, _, window, cx| {
                    if this.fisher.review_open { this.close_fisher_review(window, cx); }
                    else {
                        this.fisher.review_open = true;
                        this.fisher.review_marker.focus(window, cx);
                        cx.notify();
                    }
                })))
            .into_any_element())
    }

    pub(crate) fn fisher_review_visible(&self) -> bool {
        self.fisher.review_open && self.reading.as_ref().is_some_and(|reading| {
            reading.pdf_page == 4
                && (reading.view.is_none() || reading.view == Some(ReadingView::Pdf))
                && reading.pdf.as_ref().is_some_and(|pdf| self.fisher_document(&pdf.file_digest))
        })
    }

    pub(super) fn fisher_review_tray(&self, reading: &super::OpenPaper, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pdf = reading.pdf.as_ref()?;
        if !self.fisher_review_visible() {
            return None;
        }
        let summary = self.chosen_fisher().and_then(|(id, attempt)| {
            let item = self.fisher_status.as_ref()?.items.iter().find(|item| item.id == id)?;
            attempt.has_report.then(|| (attempt, item.comparison.clone()))
        });
        let detail = (self.fisher.review_details || summary.is_none()).then(|| self.fisher_status_panel(&pdf.file_digest, cx)).flatten();
        let details_open = self.fisher.review_details;
        let chrome = Chrome::from_app(cx);
        let metric = |label: &'static str, value: String| div().flex().flex_col().gap(px(3.))
            .child(self.fisher_note(label, chrome)).child(div().text_color(chrome.palette.text).child(value));
        Some(div().id("paper-fisher-review-tray")
            .flex().justify_center().flex_shrink_0().border_t_1().border_color(chrome.palette.border)
            .bg(chrome.palette.surface)
            .child(div().w_full().max_w(px(760.)).px(px(18.)).py(px(10.)).flex().flex_col().gap(px(8.))
                .child(div().flex().items_center().justify_between().gap(px(8.))
                    .child(div().child(self.t("paper.fisher.review_title")))
                    .child(action_button("paper-fisher-review-close", self.t("paper.fisher.review_close"), ActionKind::Ghost, chrome, cx)
                        .on_click(cx.listener(|this, _, window, cx| this.close_fisher_review(window, cx)))))
                .when_some(summary, |tray, (attempt, criterion)| {
                    let (key, tone) = match attempt.review_comparison() {
                        super::super::fisher::FisherComparison::Within => ("paper.fisher.review_match", chrome.palette.success),
                        super::super::fisher::FisherComparison::Outside => ("paper.fisher.review_mismatch", chrome.palette.warning),
                        super::super::fisher::FisherComparison::Unknown => ("paper.fisher.not_checked", chrome.palette.text_muted),
                    };
                    let criterion = if let Some(tolerance) = criterion.strip_prefix("absolute · ") {
                        format!("{} ≤ {tolerance} cm²", self.t("paper.fisher.absolute"))
                    } else if let Some(tolerance) = criterion.strip_prefix("relative · ") {
                        format!("{} ≤ {tolerance}", self.t("paper.fisher.relative"))
                    } else {
                        format!("{criterion} cm²")
                    };
                    tray.child(div().flex().flex_wrap().items_center().gap(px(18.))
                        .child(metric(self.t("paper.fisher.reported"), format!("{} cm²", attempt.reported)))
                        .child(metric(self.t("paper.fisher.actual"), format!("{} cm²", attempt.actual)))
                        .child(metric(self.t("paper.fisher.review_criterion"), criterion))
                        .child(div().text_color(tone).child(self.t(key))))
                        .child(div().flex().flex_wrap().items_center().justify_between().gap(px(8.))
                            .child(self.fisher_note(self.t("paper.fisher.review_human"), chrome))
                            .child(action_button("paper-fisher-review-details", self.t(if details_open { "paper.fisher.review_less" } else { "paper.fisher.review_details" }), ActionKind::Primary, chrome, cx)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.fisher.review_details = !this.fisher.review_details;
                                    cx.notify();
                                }))))
                })
                .when_some(detail, |tray, detail| tray.child(div().id("paper-fisher-review-detail-scroll").max_h(px(180.)).overflow_y_scroll().child(detail))))
            .into_any_element())
    }

    fn fisher_status_panel(&self, digest: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.fisher_document(digest) || (self.fisher_annotation.is_none() && self.fisher_error.is_none() && self.fisher.receipt.is_none()) {
            return None;
        }
        if self.fisher.receipt.is_some() {
            return Some(self.fisher_receipt_panel(cx));
        }
        let status = self.fisher_status.clone();
        let scope = status.as_ref().map(|status| status.scope.clone()).filter(|scope| !scope.is_empty()).unwrap_or_else(|| self.t("paper.fisher.scope").to_string());
        let refresh = self.fisher_annotation.clone().map(|id| {
            let chrome = Chrome::from_app(cx);
            action_button("paper-fisher-refresh", self.t("paper.refresh"), ActionKind::Ghost, chrome, cx)
                .disabled(self.fisher_busy)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let annotation = id.clone();
                    this.fisher_status = None;
                    this.load_fisher_status(annotation, cx);
                }))
                .into_any_element()
        });
        let form = self.fisher_form(cx);
        let items = self.fisher_items(status.as_ref(), cx);
        let run = self.fisher_run_button(cx);
        let evidence = self.fisher_evidence(cx);
        let pending_hint = self.fisher.pending.as_ref().and_then(|pending| {
            let absent = self.fisher_status.as_ref().is_some_and(|status| !status.running() && !status.items.iter().flat_map(|item| item.attempts.iter()).any(|attempt| attempt.request_id == pending.request_id));
            absent.then(|| self.t("paper.fisher.recover_hint").to_string())
        });
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(div().child(self.t("paper.fisher.title").to_string()))
                .child(self.fisher_note(scope, chrome))
                .when_some(self.fisher.pending.as_ref().map(|_| ()), |row, _| row.child(feedback("paper-fisher-pending", self.t("paper.fisher.uncertain"), pending_hint.unwrap_or_default(), pero_theme::FeedbackKind::Warning, chrome)))
                .when_some(self.fisher.saved.clone(), |row, saved| row.child(feedback("paper-fisher-saved", saved, "", pero_theme::FeedbackKind::Success, chrome)))
                .when_some(self.fisher_error.clone(), |row, error| row.child(feedback("paper-fisher-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)))
                .when_some(refresh, |row, button| row.child(button))
                .child(form)
                .child(items)
                .child(evidence)
                .child(self.fisher_note(self.t("paper.fisher.budget"), chrome))
                .when_some(run, |row, button| row.child(button))
                .into_any_element(),
        )
    }

    fn fisher_form(&self, cx: &mut Context<Self>) -> AnyElement {
        if !self.fisher.editing {
            let chrome = Chrome::from_app(cx);
            return action_button("paper-fisher-new", self.t("paper.fisher.new"), ActionKind::Ghost, chrome, cx)
                .disabled(self.fisher_blocked())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.fisher.editing = true;
                    this.fisher.confirmed = false;
                    cx.notify();
                }))
                .into_any_element();
        }
        let observations = self.fisher_observations(cx);
        let modes = self.fisher_modes(cx);
        let bounds = self.fisher_bounds(cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(self.fisher_note(self.t("paper.fisher.data"), chrome))
            .child(self.fisher_note(self.t("paper.fisher.method"), chrome))
            .child(observations)
            .child(modes)
            .child(bounds)
            .child(self.fisher_note(self.t("paper.fisher.rounding"), chrome))
            .child(
                segmented_option("paper-fisher-confirm", self.t("paper.fisher.confirm"), self.fisher.confirmed, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                    this.fisher.confirmed = !this.fisher.confirmed;
                    cx.notify();
                })),
            )
            .child(
                action_button("paper-fisher-freeze", self.t("paper.fisher.freeze"), ActionKind::Primary, chrome, cx)
                    .disabled(self.fisher_blocked() || !self.fisher.confirmed || self.fisher_annotation.is_none())
                    .on_click(cx.listener(|this, _, _, cx| this.freeze_fisher(cx))),
            )
            .into_any_element()
    }

    fn fisher_modes(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        segmented_track(chrome)
            .children([FisherMode::Absolute, FisherMode::Relative, FisherMode::Bounds].into_iter().enumerate().map(|(index, mode)| {
                segmented_option(("paper-fisher-mode", index), self.t(mode.key()), self.fisher.mode == mode, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                    this.fisher.mode = mode;
                    this.fisher.confirmed = false;
                    cx.notify();
                }))
            }))
            .into_any_element()
    }

    fn fisher_bounds(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let field = |input| div().w(px(120.)).child(gpui_kit::component::input::Input::new(input).small());
        if self.fisher.mode == FisherMode::Bounds {
            div().flex().items_center().gap(chrome.geo(SPACE_8)).child(field(&self.fisher.lower)).child(field(&self.fisher.upper)).into_any_element()
        } else {
            field(&self.fisher.tolerance).into_any_element()
        }
    }

    fn fisher_observations(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let rows = self.fisher.observations.then(|| {
            let status = self.fisher_status.clone();
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(self.fisher_note(self.t("paper.fisher.correction"), chrome))
                .child(
                    list_surface(chrome).children(status.iter().flat_map(|status| status.observations.iter().enumerate()).map(|(index, row)| {
                        list_row(("paper-fisher-row", index), format!("{} {}", row.species, row.row), Some(SharedString::from(row.length.clone())), None, false, None, chrome)
                    })),
                )
                .into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button("paper-fisher-observations", self.t("paper.fisher.observations"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                    this.fisher.observations = !this.fisher.observations;
                    cx.notify();
                })),
            )
            .when_some(rows, |row, rows| row.child(rows))
            .into_any_element()
    }

    fn fisher_run_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.fisher.editing {
            return self.fisher_recover_button(cx);
        }
        let recover = self.fisher_recover_button(cx);
        let rerun = self.fisher_status.as_ref().and_then(|status| status.items.iter().find(|item| self.fisher.item.as_deref() == Some(item.id.as_str()))).is_some_and(|item| !item.attempts.is_empty());
        let chrome = Chrome::from_app(cx);
        let mut row = div().flex().gap(chrome.geo(SPACE_8)).child(
            action_button("paper-fisher-run", self.t(if rerun { "paper.fisher.rerun" } else { "paper.fisher.run" }), ActionKind::Primary, chrome, cx)
                .disabled(self.fisher_blocked() || self.fisher.item.is_none())
                .on_click(cx.listener(|this, _, _, cx| this.run_fisher(cx))),
        );
        if let Some(recover) = recover {
            row = row.child(recover);
        }
        Some(row.into_any_element())
    }

    fn fisher_recover_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pending = self.fisher.pending.as_ref()?;
        let absent = self.fisher_status.as_ref().is_some_and(|status| !status.items.iter().flat_map(|item| item.attempts.iter()).any(|attempt| attempt.request_id == pending.request_id));
        if !absent || self.fisher_status.as_ref().is_some_and(|status| status.running()) {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        Some(
            action_button("paper-fisher-recover", self.t("paper.fisher.recover"), ActionKind::Ghost, chrome, cx)
                .disabled(self.fisher_busy)
                .on_click(cx.listener(|this, _, _, cx| this.recover_fisher(cx)))
                .into_any_element(),
        )
    }

    fn fisher_items(&self, status: Option<&FisherStatus>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let Some(status) = status else {
            return div().into_any_element();
        };
        if status.items.is_empty() {
            return empty_state(self.t("paper.fisher.empty"), None, chrome).into_any_element();
        }
        let mut rows = Vec::new();
        for (index, item) in status.items.iter().enumerate() {
            let id = item.id.clone();
            let latest = item.attempts.iter().rev().find(|attempt| !attempt.id.is_empty()).map(|attempt| attempt.id.clone());
            let short = item.id.chars().take(12).collect::<String>();
            rows.push(
                list_row(("paper-fisher-item", index), item.comparison.clone(), Some(SharedString::from(short)), None, self.fisher.item.as_deref() == Some(item.id.as_str()), None, chrome)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.fisher.item = Some(id.clone());
                        this.fisher.attempt = latest.clone();
                        this.fisher.log = None;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
            for (attempt_index, attempt) in item.attempts.iter().enumerate() {
                let mut trailing = attempt.verdict.clone();
                for (label, value) in [(self.t("paper.fisher.reported"), &attempt.reported), (self.t("paper.fisher.actual"), &attempt.actual), (self.t("paper.fisher.difference"), &attempt.difference)] {
                    if value.is_empty() {
                        continue;
                    }
                    if !trailing.is_empty() {
                        trailing.push_str(" · ");
                    }
                    trailing.push_str(label);
                    trailing.push(' ');
                    trailing.push_str(value);
                }
                let attempt_id = attempt.id.clone();
                let selected = !attempt_id.is_empty() && self.fisher.attempt.as_deref() == Some(attempt_id.as_str());
                let row = list_row(("paper-fisher-attempt", index * 16 + attempt_index), attempt.status.clone(), (!trailing.is_empty()).then(|| SharedString::from(trailing)), None, selected, None, chrome);
                if attempt_id.is_empty() {
                    rows.push(row.into_any_element());
                } else {
                    rows.push(row.on_click(cx.listener(move |this, _, _, cx| {
                        let next = attempt_id.clone();
                        if this.fisher.log.as_ref().is_some_and(|log| log.attempt_id != next) {
                            this.fisher.log = None;
                        }
                        this.fisher.attempt = Some(next);
                        cx.notify();
                    })).into_any_element());
                }
            }
        }
        list_surface(chrome).children(rows).into_any_element()
    }

    fn keep_fisher_attempt(&mut self, status: &FisherStatus) {
        let item = status.items.iter().find(|item| self.fisher.item.as_deref() == Some(item.id.as_str()));
        let belongs = item.is_some_and(|item| item.attempts.iter().any(|attempt| !attempt.id.is_empty() && self.fisher.attempt.as_deref() == Some(attempt.id.as_str())));
        if !belongs {
            self.fisher.attempt = item.and_then(|item| item.attempts.iter().rev().find(|attempt| !attempt.id.is_empty()).map(|attempt| attempt.id.clone()));
        }
        if self.fisher.log.as_ref().is_some_and(|log| self.fisher.attempt.as_deref() != Some(log.attempt_id.as_str())) {
            self.fisher.log = None;
        }
    }

    fn chosen_fisher(&self) -> Option<(String, FisherAttempt)> {
        let status = self.fisher_status.as_ref()?;
        let item = status.items.iter().find(|item| self.fisher.item.as_deref() == Some(item.id.as_str()))?;
        let attempt = item.attempts.iter().find(|attempt| !attempt.id.is_empty() && self.fisher.attempt.as_deref() == Some(attempt.id.as_str()))?;
        Some((item.id.clone(), attempt.clone()))
    }

    fn fisher_evidence(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some((item_id, attempt)) = self.chosen_fisher() else {
            return div().into_any_element();
        };
        let chrome = Chrome::from_app(cx);
        let exportable = attempt.status == "completed" && attempt.has_report;
        let log = self.fisher.log.as_ref().filter(|log| log.attempt_id == attempt.id).map(|log| (log.text.clone(), log.truncated));
        let independent = if attempt.independent.is_empty() { self.t("paper.fisher.not_checked").to_string() } else { attempt.independent.clone() };
        let logs_item = item_id.clone();
        let logs_attempt = attempt.id.clone();
        let archive_item = item_id.clone();
        let archive_attempt = attempt.id.clone();
        let notebook_item = item_id;
        let notebook_attempt = attempt.id.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(attempt.status == "environment_failed", |row| row.child(feedback("paper-fisher-environment", self.t("paper.fisher.environment"), "", pero_theme::FeedbackKind::Warning, chrome)))
            .when(attempt.verdict == "MISMATCH", |row| row.child(feedback("paper-fisher-mismatch", self.t("paper.fisher.mismatch"), "", pero_theme::FeedbackKind::Warning, chrome)))
            .when(!attempt.error.is_empty(), |row| row.child(feedback("paper-fisher-attempt-error", self.t("paper.load_failed"), attempt.error.clone(), pero_theme::FeedbackKind::Error, chrome)))
            .when(attempt.annotation_gap, |row| row.child(feedback("paper-fisher-annotation", self.t("paper.fisher.annotation"), "", pero_theme::FeedbackKind::Warning, chrome)))
            .child(self.fisher_note(format!("{}: {independent}", self.t("paper.fisher.independent")), chrome))
            .child(
                action_button("paper-fisher-logs", self.t("paper.fisher.logs"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.fisher_busy)
                    .on_click(cx.listener(move |this, _, _, cx| this.read_fisher_logs(logs_item.clone(), logs_attempt.clone(), cx))),
            )
            .when_some(log, |row, (text, truncated)| {
                row.child(self.fisher_note(text, chrome)).when(truncated, |row| row.child(self.fisher_note(self.t("paper.fisher.log_truncated"), chrome)))
            })
            .when(exportable, |row| {
                row.child(
                    action_button("paper-fisher-archive", self.t("paper.fisher.export"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.fisher_busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.export_fisher_file(archive_item.clone(), archive_attempt.clone(), true, cx))),
                )
                .child(self.fisher_note(self.t("paper.fisher.archive"), chrome))
                .child(
                    action_button("paper-fisher-notebook", self.t("paper.fisher.notebook"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.fisher_busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.export_fisher_file(notebook_item.clone(), notebook_attempt.clone(), false, cx))),
                )
                .child(self.fisher_note(self.t("paper.fisher.notebook_scope"), chrome))
            })
            .into_any_element()
    }

    fn read_fisher_logs(&mut self, item_id: String, attempt_id: String, cx: &mut Context<Self>) {
        if self.fisher_busy {
            return;
        }
        let Some(body) = fisher_logs_request(&item_id, &attempt_id) else { return };
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/fisher/step", body).map_err(|error| error.to_string())?;
                parse_fisher_logs(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.fisher_busy = false;
                if this.fisher.attempt.as_deref() != Some(attempt_id.as_str()) {
                    cx.notify();
                    return;
                }
                match loaded {
                    Ok((text, truncated)) => {
                        this.fisher.log = Some(FisherLog { attempt_id, text, truncated });
                        this.fisher_error = None;
                    }
                    Err(error) => this.fisher_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn export_fisher_file(&mut self, item_id: String, attempt_id: String, archive: bool, cx: &mut Context<Self>) {
        if self.fisher_busy {
            return;
        }
        let Some(body) = fisher_archive_request(&item_id, &attempt_id) else { return };
        let Some(name) = (if archive { fisher_archive_name(&attempt_id) } else { fisher_notebook_name(&attempt_id) }) else { return };
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        let path = if archive { "/api/fisher/evidence-archive" } else { "/api/fisher/notebook-evidence" };
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", path, body).map_err(|error| error.to_string())?;
                if archive { accept_fisher_archive(&bytes).map_err(|key| key.to_string()) } else { parse_fisher_notebook(&bytes, &attempt_id) }
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.fisher_busy = false;
                match loaded {
                    Ok(bytes) => this.save_fisher_download(bytes, name, cx),
                    Err(error) => {
                        let key = error == "paper.fisher.archive_invalid";
                        this.fisher_error = Some(if key { this.t("paper.fisher.archive_invalid").to_string() } else { error });
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn save_fisher_download(&mut self, bytes: Vec<u8>, name: String, cx: &mut Context<Self>) {
        let directory = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&directory, Some(&name));
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            let Ok(Ok(Some(path))) = selected else { return };
            let fallback = name.clone();
            let written = cx.background_executor().spawn(async move {
                std::fs::write(&path, bytes).map(|_| path.file_name().and_then(|file| file.to_str()).unwrap_or(fallback.as_str()).to_string()).map_err(|error| error.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                match written {
                    Ok(saved) => {
                        this.fisher.saved = Some(this.t("paper.pdf.downloaded").replace("{name}", &saved));
                        this.fisher_error = None;
                    }
                    Err(error) => this.fisher_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn fisher_note(&self, text: impl Into<SharedString>, chrome: Chrome) -> AnyElement {
        div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(text.into()).into_any_element()
    }
}
