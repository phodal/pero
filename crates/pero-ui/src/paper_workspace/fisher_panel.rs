//! Select the pinned Fisher Table III cell, freeze a comparison, and run that protocol.
use super::super::fisher::{fisher_comparison, fisher_freeze_request, fisher_pdf, fisher_run_request, fisher_select_request, fisher_source_note, fisher_status_request, parse_fisher_freeze, parse_fisher_selection, parse_fisher_status, FisherMode, FisherStatus};
use super::PaperWorkspace;
use gpui_kit::{component::{input::InputState, *}, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, TYPE_CAPTION, action_button, empty_state, feedback, list_row, list_surface, segmented_option, segmented_track};

pub(super) struct FisherDesk {
    pub mode: FisherMode,
    pub confirmed: bool,
    pub editing: bool,
    pub seen: bool,
    pub observations: bool,
    pub item: Option<String>,
    pub pending: Option<PendingRun>,
    pub tolerance: Entity<InputState>,
    pub lower: Entity<InputState>,
    pub upper: Entity<InputState>,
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
        Self { mode: FisherMode::Absolute, confirmed: false, editing: true, seen: false, observations: false, item: None, pending: None, tolerance, lower, upper }
    }
}

impl PaperWorkspace {
    pub(super) fn fisher_document(&self, digest: &str) -> bool {
        !self.reading.as_ref().is_some_and(|reading| reading.tex_preview) && fisher_pdf(digest)
    }

    pub(super) fn note_fisher(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.reading.as_ref().and_then(|reading| reading.pdf.as_ref()).and_then(|pdf| {
            fisher_pdf(&pdf.file_digest).then(|| pdf.notes.iter().find(|note| fisher_source_note(note)).map(|note| note.id.clone())).flatten()
        }) else {
            return;
        };
        if self.fisher_annotation.as_deref() == Some(id.as_str()) && (self.fisher_status.is_some() || self.fisher_busy) {
            return;
        }
        if self.fisher_annotation.as_deref() != Some(id.as_str()) {
            self.reset_fisher_form();
        }
        self.fisher_annotation = Some(id.clone());
        self.load_fisher_status(id, cx);
    }

    pub(super) fn reset_fisher_form(&mut self) {
        self.fisher.mode = FisherMode::Absolute;
        self.fisher.confirmed = false;
        self.fisher.editing = true;
        self.fisher.seen = false;
        self.fisher.observations = false;
        self.fisher.item = None;
        self.fisher.pending = None;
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
        self.fisher_busy = true;
        self.fisher_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/fisher/step", body).map_err(|error| error.to_string())?;
                parse_fisher_selection(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.fisher_busy = false;
                match loaded {
                    Ok(selection) => {
                        this.fisher_annotation = None;
                        this.fisher_status = None;
                        this.fisher_error = None;
                        this.show_pdf_page(selection.page, cx);
                        if let Some(reading) = this.reading.as_ref() {
                            let (id, generation) = (reading.id.clone(), reading.generation);
                            this.load_pdf(id, generation, cx);
                        }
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

    pub(super) fn fisher_status_panel(&self, digest: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.fisher_document(digest) || (self.fisher_annotation.is_none() && self.fisher_error.is_none()) {
            return None;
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
                .when_some(self.fisher_error.clone(), |row, error| row.child(feedback("paper-fisher-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)))
                .when_some(refresh, |row, button| row.child(button))
                .child(form)
                .child(items)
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
            let short = item.id.chars().take(12).collect::<String>();
            rows.push(
                list_row(("paper-fisher-item", index), item.comparison.clone(), Some(SharedString::from(short)), None, self.fisher.item.as_deref() == Some(item.id.as_str()), None, chrome)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.fisher.item = Some(id.clone());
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
                rows.push(list_row(("paper-fisher-attempt", index * 16 + attempt_index), attempt.status.clone(), (!trailing.is_empty()).then(|| SharedString::from(trailing)), None, false, None, chrome).into_any_element());
            }
        }
        list_surface(chrome).children(rows).into_any_element()
    }

    fn fisher_note(&self, text: impl Into<SharedString>, chrome: Chrome) -> AnyElement {
        div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(text.into()).into_any_element()
    }
}
