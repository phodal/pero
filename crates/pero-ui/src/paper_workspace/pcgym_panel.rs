//! Inspect, freeze, and approve one PC-Gym Table 6 run. The host keeps the ticket.
use super::super::fisher::accept_fisher_archive;
use super::super::pcgym::{parse_pcgym_evidence, parse_pcgym_logs, parse_pcgym_result, pcgym_archive_name, pcgym_archive_request, pcgym_compare_request, pcgym_evidence_request, pcgym_logs_request, pcgym_policy, pcgym_prepare_request, pcgym_seed, pcgym_uncertain, PcgymEvidence, PcgymPolicy, PcgymProfile, PcgymRange, PcgymResult};
use super::PaperWorkspace;
use gpui_kit::{component::{input::InputState, *}, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, TYPE_CAPTION, action_button, feedback, list_row, list_surface, segmented_option, segmented_track};

pub(super) struct PcgymDesk {
    pub annotation: Option<String>,
    pub policy: Option<PcgymPolicy>,
    pub busy: bool,
    pub error: Option<String>,
    pub evidence: Option<PcgymEvidence>,
    pub item: Option<String>,
    pub attempt: Option<String>,
    pub result: Option<PcgymResult>,
    pub log_attempt: Option<String>,
    pub log: Option<String>,
    pub log_truncated: bool,
    pub saved: Option<String>,
    pub launch_item: Option<String>,
    pub launch_spec: Option<String>,
    pub launch_request: Option<String>,
    pub launch_status: String,
    pub launch_state: String,
    pub uncertain: bool,
    pub profile: PcgymProfile,
    pub range: PcgymRange,
    pub seed: Entity<InputState>,
    pub tolerance: Entity<InputState>,
    pub lower: Entity<InputState>,
    pub upper: Entity<InputState>,
    pub env_open: bool,
    pub env_busy: bool,
    pub env_error: Option<String>,
    pub env_report: Option<super::super::pcgym_env::PcgymEnvironment>,
    pub env_json: Option<String>,
    pub env_retained: bool,
    pub env_ticket: u64,
}

impl PcgymDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        let seed = cx.new(|cx| InputState::new(window, cx));
        let tolerance = cx.new(|cx| InputState::new(window, cx));
        let lower = cx.new(|cx| InputState::new(window, cx));
        let upper = cx.new(|cx| InputState::new(window, cx));
        seed.update(cx, |state, cx| state.set_value("0", window, cx));
        Self {
            annotation: None,
            policy: None,
            busy: false,
            error: None,
            evidence: None,
            item: None,
            attempt: None,
            result: None,
            log_attempt: None,
            log: None,
            log_truncated: false,
            saved: None,
            launch_item: None,
            launch_spec: None,
            launch_request: None,
            launch_status: String::new(),
            launch_state: String::new(),
            uncertain: false,
            profile: PcgymProfile::Smoke,
            range: PcgymRange::Absolute,
            seed,
            tolerance,
            lower,
            upper,
            env_open: false,
            env_busy: false,
            env_error: None,
            env_report: None,
            env_json: None,
            env_retained: false,
            env_ticket: 0,
        }
    }
}

impl PaperWorkspace {
    pub(super) fn reset_pcgym(&mut self) {
        self.pcgym.annotation = None;
        self.pcgym.policy = None;
        self.pcgym.busy = false;
        self.pcgym.error = None;
        self.pcgym.evidence = None;
        self.pcgym.item = None;
        self.pcgym.attempt = None;
        self.pcgym.result = None;
        self.pcgym.log_attempt = None;
        self.pcgym.log = None;
        self.pcgym.log_truncated = false;
        self.pcgym.saved = None;
        self.clear_pcgym_launch();
        self.pcgym.profile = PcgymProfile::Smoke;
        self.pcgym.range = PcgymRange::Absolute;
        self.clear_pcgym_environment();
    }

    pub(super) fn open_saved_pcgym(&mut self, annotation_id: String, item_id: String, attempt_id: String, cx: &mut Context<Self>) {
        self.clear_pcgym_launch();
        self.pcgym.annotation = Some(annotation_id.clone());
        self.pcgym.policy = None;
        self.pcgym.item = Some(item_id);
        self.pcgym.attempt = Some(attempt_id);
        self.pcgym.evidence = None;
        self.pcgym.result = None;
        self.pcgym.log = None;
        self.pcgym.log_attempt = None;
        self.load_pcgym(annotation_id, cx);
    }

    pub(super) fn open_pcgym(&mut self, annotation_id: String, quote: String, cx: &mut Context<Self>) {
        if self.pcgym.annotation.as_deref() == Some(annotation_id.as_str()) {
            self.reset_pcgym();
            cx.notify();
            return;
        }
        let Some(policy) = pcgym_policy(&quote) else { return };
        self.clear_pcgym_environment();
        self.clear_pcgym_launch();
        self.pcgym.annotation = Some(annotation_id.clone());
        self.pcgym.policy = Some(policy);
        self.pcgym.evidence = None;
        self.pcgym.item = None;
        self.pcgym.attempt = None;
        self.pcgym.result = None;
        self.pcgym.log = None;
        self.pcgym.log_attempt = None;
        self.load_pcgym(annotation_id, cx);
    }

    fn load_pcgym(&mut self, annotation_id: String, cx: &mut Context<Self>) {
        let Some(body) = pcgym_evidence_request(&annotation_id) else { return };
        self.pcgym.busy = true;
        self.pcgym.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/reproduction/step", body).map_err(|error| error.to_string())?;
                parse_pcgym_evidence(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.pcgym.annotation.as_deref() != Some(annotation_id.as_str()) {
                    return;
                }
                this.pcgym.busy = false;
                match loaded {
                    Ok(evidence) => {
                        if this.pcgym.item.as_ref().is_none_or(|id| !evidence.items.iter().any(|item| &item.id == id)) {
                            this.pcgym.item = evidence.items.iter().find(|item| item.unresolved).or(evidence.items.first()).map(|item| item.id.clone());
                        }
                        let belongs = this.pcgym.item.as_ref().and_then(|id| evidence.items.iter().find(|item| &item.id == id)).is_some_and(|item| item.attempts.iter().any(|attempt| this.pcgym.attempt.as_deref() == Some(attempt.id.as_str())));
                        if !belongs {
                            this.pcgym.attempt = None;
                            this.pcgym.result = None;
                            this.pcgym.log = None;
                        }
                        this.pcgym.evidence = Some(evidence);
                        this.pcgym.error = None;
                        this.load_pcgym_result(cx);
                    }
                    Err(error) => this.pcgym.error = Some(pcgym_failure(error)),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn load_pcgym_result(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.chosen_pcgym_item() else { return };
        let Some(attempt) = item.attempts.iter().find(|attempt| self.pcgym.attempt.as_deref() == Some(attempt.id.as_str()) && attempt.terminal()) else { return };
        let Some(body) = pcgym_compare_request(&item.id, &attempt.id) else { return };
        let attempt_id = attempt.id.clone();
        let item_id = item.id.clone();
        self.pcgym.busy = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/reproduction/step", body).map_err(|error| error.to_string())?;
                parse_pcgym_result(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.pcgym.busy = false;
                if this.pcgym.item.as_deref() != Some(item_id.as_str()) || this.pcgym.attempt.as_deref() != Some(attempt_id.as_str()) {
                    cx.notify();
                    return;
                }
                match loaded {
                    Ok(result) => {
                        this.pcgym.result = Some(result);
                        this.pcgym.error = None;
                    }
                    Err(error) => this.pcgym.error = Some(pcgym_failure(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn chosen_pcgym_item(&self) -> Option<super::super::pcgym::PcgymItem> {
        self.pcgym.evidence.as_ref().and_then(|evidence| evidence.items.iter().find(|item| self.pcgym.item.as_deref() == Some(item.id.as_str())).cloned())
    }

    fn freeze_pcgym(&mut self, cx: &mut Context<Self>) {
        if self.pcgym.busy || self.pcgym.evidence.as_ref().is_none_or(|evidence| !evidence.execution_available) {
            return;
        }
        if self.pcgym.evidence.as_ref().is_some_and(|evidence| evidence.items.iter().any(|item| item.unresolved)) {
            return;
        }
        let (Some(annotation), Some(policy)) = (self.pcgym.annotation.clone(), self.pcgym.policy) else { return };
        let Some(seed) = pcgym_seed(&self.pcgym.seed.read(cx).value()) else {
            self.pcgym.error = Some(self.t("paper.pcgym.invalid").to_string());
            cx.notify();
            return;
        };
        let tolerance = self.pcgym.tolerance.read(cx).value().to_string();
        let lower = self.pcgym.lower.read(cx).value().to_string();
        let upper = self.pcgym.upper.read(cx).value().to_string();
        let body = match pcgym_prepare_request(&annotation, policy, self.pcgym.profile, seed, &tolerance, &lower, &upper, self.pcgym.range) {
            Ok(body) => body,
            Err(key) => {
                self.pcgym.error = Some(self.t(key).to_string());
                cx.notify();
                return;
            }
        };
        self.pcgym.busy = true;
        self.pcgym.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/reproduction/step", body).map_err(|error| error.to_string())?;
                Ok::<(), String>(())
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.pcgym.busy = false;
                match loaded {
                    Ok(()) => this.load_pcgym(annotation, cx),
                    Err(error) => {
                        this.pcgym.error = Some(pcgym_failure(error));
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn clear_pcgym_launch(&mut self) {
        self.pcgym.launch_item = None;
        self.pcgym.launch_spec = None;
        self.pcgym.launch_request = None;
        self.pcgym.launch_status.clear();
        self.pcgym.launch_state.clear();
        self.pcgym.uncertain = false;
    }

    fn run_pcgym(&mut self, item_id: String, spec_id: String, cx: &mut Context<Self>) {
        if self.pcgym.busy || self.pcgym.uncertain || self.pcgym.evidence.as_ref().is_none_or(|evidence| !evidence.execution_available || evidence.items.iter().any(|item| item.unresolved)) {
            return;
        }
        let request_id = uuid::Uuid::new_v4().to_string();
        self.pcgym.launch_item = Some(item_id.clone());
        self.pcgym.launch_spec = Some(spec_id.clone());
        self.pcgym.launch_request = Some(request_id.clone());
        self.pcgym.launch_status.clear();
        self.pcgym.launch_state.clear();
        self.pcgym.uncertain = true;
        self.pcgym.attempt = None;
        self.pcgym.result = None;
        self.pcgym.log = None;
        self.pcgym.log_attempt = None;
        self.pcgym.error = None;
        self.pcgym.busy = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let host = apps.clone();
                let prompt = apps.clone();
                super::super::pcgym_run::shared().approve(&item_id, &spec_id, &request_id, move |body| host.request("reproduction", serde_json::json!({"name": "paper-agent", "request": body})).map_err(|error| error.to_string()), move |confirmation| {
                    let mut event = pero_contracts::HostEvent::new("native_reproduction_confirmation", None, String::new());
                    event.data = serde_json::to_value(confirmation).map_err(|error| error.to_string())?;
                    prompt.publish_result(event)
                })
            }).await;
            let _ = this.update(cx, |this, cx| this.finish_pcgym_launch(loaded, cx));
        }).detach();
        cx.notify();
    }

    fn cancel_pcgym(&mut self, item_id: String, spec_id: String, request_id: String, cx: &mut Context<Self>) {
        if request_id.is_empty() {
            return;
        }
        self.pcgym.busy = true;
        self.pcgym.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                super::super::pcgym_run::shared().cancel(&item_id, &spec_id, &request_id, move |body| apps.request("reproduction", serde_json::json!({"name": "paper-agent", "request": body})).map_err(|error| error.to_string()))
            }).await;
            let _ = this.update(cx, |this, cx| {
                if loaded.as_ref().ok().and_then(|value| value.get("state")).and_then(|state| state.as_str()) == Some("cancelling") {
                    cx.notify();
                    return;
                }
                this.finish_pcgym_launch(loaded, cx);
            });
        }).detach();
        cx.notify();
    }

    fn finish_pcgym_launch(&mut self, loaded: Result<serde_json::Value, String>, cx: &mut Context<Self>) {
        self.pcgym.busy = false;
        match loaded {
            Ok(value) => {
                let status = value.get("status").and_then(|status| status.as_str()).unwrap_or("");
                let state = value.get("state").and_then(|state| state.as_str()).unwrap_or("");
                self.pcgym.launch_status = status.to_string();
                self.pcgym.launch_state = state.to_string();
                self.pcgym.uncertain = pcgym_uncertain(status, state);
                if let Some(attempt) = value.get("attemptId").and_then(|attempt| attempt.as_str()).filter(|attempt| !attempt.is_empty()) {
                    self.pcgym.attempt = Some(attempt.to_string());
                    self.pcgym.result = None;
                    self.pcgym.log = None;
                }
                self.pcgym.error = None;
                if let Some(annotation) = self.pcgym.annotation.clone() {
                    self.load_pcgym(annotation, cx);
                } else {
                    cx.notify();
                }
            }
            Err(error) => {
                self.pcgym.uncertain = true;
                self.pcgym.error = Some(pcgym_failure(error));
                cx.notify();
            }
        }
    }

    pub(super) fn pcgym_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.pcgym.annotation.is_none() {
            return None;
        }
        let environment = self.pcgym_environment(cx);
        let form = self.pcgym_form(cx);
        let items = self.pcgym_items(cx);
        let detail = self.pcgym_detail(cx);
        let chrome = Chrome::from_app(cx);
        let unavailable = self.pcgym.evidence.as_ref().is_some_and(|evidence| !evidence.execution_available);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(div().child(self.t("paper.pcgym.title").to_string()))
                .child(environment)
                .child(self.pcgym_note(self.t("paper.pcgym.caveat"), chrome))
                .when(unavailable, |row| row.child(self.pcgym_note(self.t("paper.pcgym.configure"), chrome)))
                .when_some(self.pcgym.saved.clone(), |row, saved| row.child(feedback("paper-pcgym-saved", saved, "", pero_theme::FeedbackKind::Success, chrome)))
                .when_some(self.pcgym.error.clone(), |row, error| row.child(feedback("paper-pcgym-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)))
                .when(self.pcgym.busy && self.pcgym.evidence.is_none(), |row| row.child(self.pcgym_note(self.t("paper.loading"), chrome)))
                .child(
                    action_button("paper-pcgym-refresh", self.t("paper.pcgym.refresh"), ActionKind::Ghost, chrome, cx).disabled(self.pcgym.busy).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(annotation) = this.pcgym.annotation.clone() {
                            this.load_pcgym(annotation, cx);
                        }
                    })),
                )
                .child(form)
                .child(items)
                .child(detail)
                .into_any_element(),
        )
    }

    fn pcgym_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let seed_ok = pcgym_seed(&self.pcgym.seed.read(cx).value()).is_some();
        let blocked = self.pcgym.busy || !seed_ok || self.pcgym.evidence.as_ref().is_none_or(|evidence| !evidence.execution_available || evidence.items.iter().any(|item| item.unresolved));
        let bounds = self.pcgym.range == PcgymRange::Bounds;
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(segmented_track(chrome).children([PcgymProfile::Smoke, PcgymProfile::Table6].into_iter().enumerate().map(|(index, profile)| {
                segmented_option(("paper-pcgym-profile", index), self.t(profile.key()), self.pcgym.profile == profile, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                    this.pcgym.profile = profile;
                    cx.notify();
                }))
            })))
            .child(self.pcgym_note(self.t(self.pcgym.profile.budget_key()), chrome))
            .child(div().w(px(120.)).child(gpui_kit::component::input::Input::new(&self.pcgym.seed).small()))
            .child(self.pcgym_note(self.t("paper.pcgym.diagnostic"), chrome))
            .child(self.pcgym_note(format!("{}: {}", self.t("paper.pcgym.policy"), self.pcgym.policy.map(|policy| policy.wire()).unwrap_or("—")), chrome))
            .child(segmented_track(chrome).children([PcgymRange::Absolute, PcgymRange::Relative, PcgymRange::Bounds].into_iter().enumerate().map(|(index, range)| {
                segmented_option(("paper-pcgym-range", index), self.t(range.key()), self.pcgym.range == range, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                    this.pcgym.range = range;
                    cx.notify();
                }))
            })))
            .child(if bounds {
                div().flex().gap(chrome.geo(SPACE_8)).child(div().w(px(120.)).child(gpui_kit::component::input::Input::new(&self.pcgym.lower).small())).child(div().w(px(120.)).child(gpui_kit::component::input::Input::new(&self.pcgym.upper).small())).into_any_element()
            } else {
                div().w(px(120.)).child(gpui_kit::component::input::Input::new(&self.pcgym.tolerance).small()).into_any_element()
            })
            .child(action_button("paper-pcgym-freeze", self.t("paper.pcgym.freeze"), ActionKind::Primary, chrome, cx).disabled(blocked).on_click(cx.listener(|this, _, _, cx| this.freeze_pcgym(cx))))
            .into_any_element()
    }

    fn pcgym_items(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let Some(evidence) = self.pcgym.evidence.clone() else {
            return div().into_any_element();
        };
        if evidence.items.is_empty() {
            return div().into_any_element();
        }
        let mut rows = Vec::new();
        for (index, item) in evidence.items.iter().enumerate() {
            let id = item.id.clone();
            let label = format!("{} · {} · {}", item.policy.wire(), item.mode, item.id.chars().take(10).collect::<String>());
            rows.push(
                list_row(("paper-pcgym-item", index), label, Some(SharedString::from(item.id.chars().take(12).collect::<String>())), None, self.pcgym.item.as_deref() == Some(item.id.as_str()), None, chrome)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pcgym.item = Some(id.clone());
                        this.pcgym.attempt = None;
                        this.pcgym.result = None;
                        this.pcgym.log = None;
                        this.clear_pcgym_launch();
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        let spec = self.chosen_pcgym_item().map(|item| format!("{} · {} steps · {} × {} · {}s · seed {}", item.profile, item.steps, item.episodes, item.samples, item.timeout, item.seed));
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_surface(chrome).children(rows))
            .when_some(spec, |row, spec| row.child(self.pcgym_note(spec, chrome)))
            .into_any_element()
    }

    fn pcgym_detail(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.chosen_pcgym_item() else {
            return div().into_any_element();
        };
        let chrome = Chrome::from_app(cx);
        let mut rows = Vec::new();
        for (index, attempt) in item.attempts.iter().enumerate() {
            let id = attempt.id.clone();
            let item_id = item.id.clone();
            let title = if attempt.status == "failed" && attempt.phase == "preflight" {
                self.t("paper.pcgym.environment").to_string()
            } else if attempt.phase.is_empty() {
                attempt.status.clone()
            } else {
                format!("{} · {}", attempt.status, attempt.phase)
            };
            rows.push(
                list_row(("paper-pcgym-attempt", index), title, Some(SharedString::from(attempt.id.chars().take(12).collect::<String>())), None, self.pcgym.attempt.as_deref() == Some(attempt.id.as_str()), None, chrome)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pcgym.attempt = Some(id.clone());
                        this.pcgym.result = None;
                        this.pcgym.log = None;
                        this.pcgym.item = Some(item_id.clone());
                        this.load_pcgym_result(cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        let chosen = item.attempts.iter().find(|attempt| self.pcgym.attempt.as_deref() == Some(attempt.id.as_str())).cloned();
        let result = self.pcgym.result.clone();
        let log = (self.pcgym.log_attempt.as_deref() == self.pcgym.attempt.as_deref()).then(|| self.pcgym.log.clone()).flatten();
        let truncated = self.pcgym.log_truncated;
        let spec_id = item.spec_id.clone();
        let item_id = item.id.clone();
        let run_item = item.id.clone();
        let run_spec = item.spec_id.clone();
        let cancel_item = item.id.clone();
        let cancel_spec = item.spec_id.clone();
        let launched = self.pcgym.launch_item.as_deref() == Some(item.id.as_str());
        let cancel_request = if launched { self.pcgym.launch_request.clone().unwrap_or_default() } else { item.request_id.clone() };
        let execution = if item.unresolved && !item.request_status.is_empty() {
            item.request_status.clone()
        } else if launched && !self.pcgym.launch_status.is_empty() {
            self.pcgym.launch_status.clone()
        } else if launched && !self.pcgym.launch_state.is_empty() {
            self.pcgym.launch_state.clone()
        } else {
            self.t("paper.pcgym.awaiting").to_string()
        };
        let watching = launched || item.unresolved;
        let run_blocked = self.pcgym.busy || self.pcgym.uncertain || item.unresolved || self.pcgym.evidence.as_ref().is_none_or(|evidence| !evidence.execution_available);
        let cancel_disabled = !self.pcgym.busy && !self.pcgym.uncertain && !item.unresolved;
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(watching, |row| row.child(self.pcgym_note(format!("{}: {execution}", self.t("paper.pcgym.execution")), chrome)))
            .when(self.pcgym.uncertain && launched, |row| row.child(self.pcgym_note(self.t("paper.pcgym.unknown"), chrome)))
            .child(action_button("paper-pcgym-run", self.t("paper.pcgym.run"), ActionKind::Primary, chrome, cx).disabled(run_blocked).on_click(cx.listener(move |this, _, _, cx| this.run_pcgym(run_item.clone(), run_spec.clone(), cx))))
            .child(action_button("paper-pcgym-cancel", self.t("paper.pcgym.cancel"), ActionKind::Ghost, chrome, cx).disabled(cancel_disabled || cancel_request.is_empty()).on_click(cx.listener(move |this, _, _, cx| this.cancel_pcgym(cancel_item.clone(), cancel_spec.clone(), cancel_request.clone(), cx))))
            .when(!rows.is_empty(), |row| row.child(list_surface(chrome).children(rows)))
            .when_some(chosen, |row, attempt| {
                let logs_attempt = attempt.id.clone();
                let archive_attempt = attempt.id.clone();
                let completed = attempt.status == "completed";
                row.when(attempt.fixture, |row| row.child(self.pcgym_note(self.t("paper.pcgym.fixture"), chrome)))
                    .when(!attempt.error.is_empty(), |row| row.child(feedback("paper-pcgym-attempt-error", self.t("paper.load_failed"), attempt.error.clone(), pero_theme::FeedbackKind::Error, chrome)))
                    .child(action_button("paper-pcgym-logs", self.t("paper.pcgym.logs"), ActionKind::Ghost, chrome, cx).disabled(self.pcgym.busy).on_click(cx.listener(move |this, _, _, cx| this.read_pcgym_logs(spec_id.clone(), logs_attempt.clone(), cx))))
                    .when(completed, |row| {
                        row.child(action_button("paper-pcgym-export", self.t("paper.pcgym.export"), ActionKind::Ghost, chrome, cx).disabled(self.pcgym.busy).on_click(cx.listener(move |this, _, _, cx| this.export_pcgym(item_id.clone(), archive_attempt.clone(), cx))))
                    })
            })
            .when_some(log, |row, text| row.child(self.pcgym_note(text, chrome)).when(truncated, |row| row.child(self.pcgym_note(self.t("paper.pcgym.log_truncated"), chrome))))
            .when_some(result, |row, result| row.child(self.pcgym_result(result, chrome)))
            .into_any_element()
    }

    fn pcgym_result(&self, result: PcgymResult, chrome: Chrome) -> AnyElement {
        let mut lines = vec![format!("{}: {}", self.t("paper.pcgym.verdict"), result.verdict)];
        if !result.reported.is_empty() {
            lines.push(format!("{}: {}", self.t("paper.pcgym.reported"), result.reported));
        }
        lines.push(format!("{}: {}", self.t("paper.pcgym.actual"), if result.actual.is_empty() { "—".to_string() } else { result.actual }));
        lines.push(format!("{}: {}", self.t("paper.pcgym.difference"), if result.difference.is_empty() { "—".to_string() } else { result.difference }));
        let diagnostic = match result.diagnostic.as_str() {
            "outside_tolerance" => Some(self.t("paper.pcgym.outside")),
            "within_tolerance" => Some(self.t("paper.pcgym.within")),
            _ => None,
        };
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .children(lines.into_iter().map(|line| self.pcgym_note(line, chrome)))
            .when_some(diagnostic, |row, text| row.child(self.pcgym_note(text, chrome)))
            .when(!result.reason.is_empty(), |row| row.child(self.pcgym_note(result.reason.clone(), chrome)))
            .children(result.reasons.into_iter().map(|reason| {
                let text = if reason == "pcgym_metric_and_original_experiment_unresolved" { self.t("paper.pcgym.unresolved").to_string() } else { reason };
                self.pcgym_note(text, chrome)
            }))
            .children(result.metrics.into_iter().map(|metric| self.pcgym_note(format!("{} · {} {} · {} {}", metric.policy, self.t("paper.pcgym.episodes"), metric.episodes, self.t("paper.pcgym.samples"), metric.samples), chrome)))
            .into_any_element()
    }

    fn read_pcgym_logs(&mut self, spec_id: String, attempt_id: String, cx: &mut Context<Self>) {
        if self.pcgym.busy {
            return;
        }
        let Some(body) = pcgym_logs_request(&spec_id, &attempt_id) else { return };
        self.pcgym.busy = true;
        self.pcgym.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/reproduction/step", body).map_err(|error| error.to_string())?;
                parse_pcgym_logs(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.pcgym.busy = false;
                if this.pcgym.attempt.as_deref() != Some(attempt_id.as_str()) {
                    cx.notify();
                    return;
                }
                match loaded {
                    Ok((text, truncated)) => {
                        this.pcgym.log_attempt = Some(attempt_id);
                        this.pcgym.log = Some(text);
                        this.pcgym.log_truncated = truncated;
                        this.pcgym.error = None;
                    }
                    Err(error) => this.pcgym.error = Some(pcgym_failure(error)),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn export_pcgym(&mut self, item_id: String, attempt_id: String, cx: &mut Context<Self>) {
        if self.pcgym.busy {
            return;
        }
        let Some(body) = pcgym_archive_request(&item_id, &attempt_id) else { return };
        let Some(name) = pcgym_archive_name(&attempt_id) else { return };
        self.pcgym.busy = true;
        self.pcgym.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/reproduction/evidence-archive", body).map_err(|error| error.to_string())?;
                accept_fisher_archive(&bytes).map_err(|_| "paper.pcgym.archive_invalid".to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.pcgym.busy = false;
                match loaded {
                    Ok(bytes) => this.save_pcgym_archive(bytes, name, cx),
                    Err(error) => {
                        let key = error == "paper.pcgym.archive_invalid";
                        this.pcgym.error = Some(if key { this.t("paper.pcgym.archive_invalid").to_string() } else { pcgym_failure(error) });
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn save_pcgym_archive(&mut self, bytes: Vec<u8>, name: String, cx: &mut Context<Self>) {
        let directory = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&directory, Some(&name));
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            let Ok(Ok(Some(path))) = selected else { return };
            let fallback = name;
            let written = cx.background_executor().spawn(async move {
                std::fs::write(&path, bytes).map(|_| path.file_name().and_then(|file| file.to_str()).unwrap_or(fallback.as_str()).to_string()).map_err(|error| error.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                match written {
                    Ok(saved) => {
                        this.pcgym.saved = Some(this.t("paper.pdf.downloaded").replace("{name}", &saved));
                        this.pcgym.error = None;
                    }
                    Err(error) => this.pcgym.error = Some(pcgym_failure(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn pcgym_note(&self, text: impl Into<SharedString>, chrome: Chrome) -> AnyElement {
        div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(text.into()).into_any_element()
    }
}

fn pcgym_failure(message: String) -> String {
    super::super::figure_source::figure_failure(&message)
}
