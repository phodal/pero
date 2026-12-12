//! Optional Docling runtime controls. Approval stays in the native confirmation dialog.
use super::super::docling_runtime::{parse_runtime_status, runtime_request, RuntimeStatus};
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{action_button, ActionKind, Chrome, SPACE_8};

impl PaperWorkspace {
    pub(super) fn layout_runtime(&self, cx: &mut Context<Self>) -> AnyElement {
        let status = self.values.runtime.clone();
        let error = self.values.runtime_error.clone();
        let busy = self.values.runtime_busy;
        let action = self.values.runtime_action;
        let cancelling = self.values.runtime_cancelling;
        let installing = status.as_ref().is_some_and(|status| status.state == "installing");
        let blocked = busy || installing || cancelling;
        let mut rows = Vec::new();
        if busy && !action {
            rows.push(self.runtime_muted(self.t("paper.numeric.runtime.checking").to_string(), cx));
        }
        if let Some(error) = error {
            rows.push(self.runtime_line(self.runtime_note(error), cx));
        }
        if let Some(status) = status {
            rows.extend(self.runtime_status(&status, busy, action, cancelling, installing, blocked, cx));
        }
        let chrome = Chrome::from_app(cx);
        let refresh = action_button("paper-runtime-refresh", self.t("paper.numeric.runtime.refresh"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.load_runtime(cx)));
        div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(div().child(self.t("paper.numeric.runtime"))).children(rows).child(refresh).into_any_element()
    }

    fn runtime_status(&self, status: &RuntimeStatus, busy: bool, action: bool, cancelling: bool, installing: bool, blocked: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        if !status.installer_supported {
            rows.push(self.runtime_line(self.t("paper.numeric.runtime.unsupported").to_string(), cx));
        }
        if !status.message.is_empty() {
            rows.push(self.runtime_line(status.message.clone(), cx));
        }
        if !status.installer_supported {
            return rows;
        }
        rows.push(self.runtime_muted(self.t("paper.numeric.runtime.profile").to_string(), cx));
        if let Some(profile) = status.profile.as_deref() {
            let key = if profile == "macos-arm64-cp312" { "paper.numeric.runtime.mac" } else { "paper.numeric.runtime.linux" };
            rows.push(self.runtime_muted(self.t(key).to_string(), cx));
        }
        rows.push(self.runtime_line(self.runtime_component("paper.numeric.runtime.software", &status.software, status.software_approved), cx));
        rows.push(self.runtime_line(self.runtime_component("paper.numeric.runtime.model", &status.model, status.model_approved), cx));
        let retained = (status.software == "ready" && !status.software_approved) || (status.model == "ready" && !status.model_approved);
        if retained {
            rows.push(self.runtime_muted(self.t("paper.numeric.runtime.retained").to_string(), cx));
        }
        let state = self.runtime_progress(status, busy, action, cancelling);
        rows.push(self.runtime_line(state, cx));
        let recoverable = status.state == "failed" || status.state == "interrupted";
        let software = self.runtime_setup("software", &status.software, status.software_approved, recoverable, blocked, cx);
        let model = self.runtime_setup("model", &status.model, status.model_approved, recoverable, blocked, cx);
        rows.push(software);
        rows.push(model);
        if (busy && action) || installing {
            let label = if cancelling { "paper.numeric.runtime.cancelling" } else { "paper.numeric.runtime.cancel" };
            let chrome = Chrome::from_app(cx);
            rows.push(action_button("paper-runtime-cancel", self.t(label), ActionKind::Ghost, chrome, cx).disabled(cancelling).on_click(cx.listener(|this, _, _, cx| this.spawn_runtime("cancel", None, true, true, cx))).into_any_element());
        }
        if status.software_approved || status.model_approved {
            rows.push(self.runtime_muted(self.t("paper.numeric.runtime.revoke_note").to_string(), cx));
            let chrome = Chrome::from_app(cx);
            rows.push(action_button("paper-runtime-revoke", self.t("paper.numeric.runtime.revoke"), ActionKind::Ghost, chrome, cx).disabled(blocked).on_click(cx.listener(|this, _, _, cx| this.spawn_runtime("revoke", None, true, false, cx))).into_any_element());
        }
        rows
    }

    fn runtime_setup(&self, kind: &'static str, presence: &str, approved: bool, recoverable: bool, blocked: bool, cx: &mut Context<Self>) -> AnyElement {
        let label = setup_label(kind, presence == "ready", approved, recoverable);
        let disabled = blocked || (presence == "ready" && approved && !recoverable);
        let chrome = Chrome::from_app(cx);
        let id = if kind == "model" { "paper-runtime-model" } else { "paper-runtime-software" };
        action_button(id, self.t(label), ActionKind::Ghost, chrome, cx).disabled(disabled).on_click(cx.listener(move |this, _, _, cx| this.spawn_runtime("request", Some(kind), true, false, cx))).into_any_element()
    }

    fn runtime_progress(&self, status: &RuntimeStatus, busy: bool, action: bool, cancelling: bool) -> String {
        if cancelling {
            return self.t("paper.numeric.runtime.cancelling").to_string();
        }
        if busy && action && status.state != "installing" {
            return self.t("paper.numeric.runtime.waiting").to_string();
        }
        let label = self.t(state_key(&status.state));
        match status.component.as_deref() {
            Some("software") => format!("{label} ({})", self.t("paper.numeric.runtime.software")),
            Some("model") => format!("{label} ({})", self.t("paper.numeric.runtime.model")),
            _ => label.to_string(),
        }
    }

    fn runtime_component(&self, label: &str, presence: &str, approved: bool) -> String {
        let presence = if presence == "ready" { "paper.numeric.runtime.ready" } else { "paper.numeric.runtime.missing" };
        let approval = if approved { "paper.numeric.runtime.approved" } else { "paper.numeric.runtime.approval" };
        format!("{}: {} / {}", self.t(label), self.t(presence), self.t(approval))
    }

    fn runtime_line(&self, text: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div().whitespace_normal().text_color(chrome.palette.text).child(text).into_any_element()
    }

    pub(super) fn runtime_muted(&self, text: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div().whitespace_normal().text_color(chrome.palette.text_muted).child(text).into_any_element()
    }

    fn runtime_note(&self, error: String) -> String {
        let translated = self.t(&error);
        if translated == "[missing translation]" { error } else { translated.to_string() }
    }

    pub(super) fn stop_runtime(&mut self) {
        self.values.runtime_ticket = self.values.runtime_ticket.wrapping_add(1);
        self.values.runtime_busy = false;
        self.values.runtime_action = false;
        self.values.runtime_cancelling = false;
    }

    pub(super) fn load_runtime(&mut self, cx: &mut Context<Self>) {
        self.spawn_runtime("status", None, false, false, cx);
    }

    fn spawn_runtime(&mut self, operation: &'static str, component: Option<&'static str>, action: bool, cancel: bool, cx: &mut Context<Self>) {
        if self.values.runtime_busy { return; }
        let Some(body) = runtime_request(operation, component) else { return };
        let annotation = self.values.layout_annotation.clone();
        self.values.runtime_busy = true;
        self.values.runtime_action = action;
        self.values.runtime_cancelling = cancel;
        self.values.runtime_error = None;
        self.values.runtime_ticket = self.values.runtime_ticket.wrapping_add(1);
        let ticket = self.values.runtime_ticket;
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = crate::native::apps().docling_runtime(&body).map_err(|error| error.to_string())?;
                parse_runtime_status(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.values.runtime_ticket != ticket || this.values.layout_annotation != annotation { return; }
                this.values.runtime_busy = false;
                this.values.runtime_action = false;
                this.values.runtime_cancelling = false;
                match loaded {
                    Ok(status) => {
                        let installing = status.state == "installing";
                        this.values.runtime = Some(status);
                        if installing { this.follow_runtime(ticket, annotation, cx); }
                    }
                    Err(error) => this.values.runtime_error = Some(this.runtime_note(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn follow_runtime(&mut self, ticket: u64, annotation: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
            let _ = this.update(cx, |this, cx| {
                if this.values.runtime_ticket != ticket || this.values.layout_annotation != annotation || this.values.runtime_busy || !this.values.layout_open { return; }
                this.load_runtime(cx);
            });
        }).detach();
    }
}

fn setup_label(kind: &str, ready: bool, approved: bool, recoverable: bool) -> &'static str {
    match (kind == "model", recoverable, ready && !approved) {
        (true, true, _) => "paper.numeric.runtime.repair_model",
        (true, false, true) => "paper.numeric.runtime.reapprove_model",
        (true, false, false) => "paper.numeric.runtime.install_model",
        (false, true, _) => "paper.numeric.runtime.repair_software",
        (false, false, true) => "paper.numeric.runtime.reapprove_software",
        (false, false, false) => "paper.numeric.runtime.install_software",
    }
}

fn state_key(state: &str) -> &'static str {
    match state {
        "installing" => "paper.numeric.runtime.installing",
        "ready" => "paper.numeric.runtime.ready",
        "failed" => "paper.numeric.runtime.failed",
        "cancelled" => "paper.numeric.runtime.cancelled",
        "revoked" => "paper.numeric.runtime.revoked",
        "interrupted" => "paper.numeric.runtime.interrupted",
        _ => "paper.numeric.runtime.idle",
    }
}
