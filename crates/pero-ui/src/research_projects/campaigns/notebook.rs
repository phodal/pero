use super::Request;
use crate::app::Workbench;
use gpui_kit::{
    component::{button::*, input::{Input, InputState}, *},
    prelude::*,
    *,
};
use pero_theme::{Chrome, settings_field, settings_input};
use serde::Deserialize;

pub(super) struct Draft {
    pub(super) index: usize,
    claim: Entity<InputState>,
    limitations: Entity<InputState>,
    pub(super) request_id: Option<String>,
    pub(super) submitted_claim: String,
    pub(super) submitted_limitations: String,
    pub(super) preview: Option<Preview>,
    pub(super) receipt: Option<Receipt>,
    pub(super) editing: bool,
}

#[derive(Clone, Deserialize)]
pub(super) struct Preview {
    artifact_integrity: String,
    numerical_check: String,
    human_decision: String,
    experiment: String,
    #[serde(default)]
    method_digest: String,
    #[serde(default)]
    checker_digest: String,
    evidence_digest: String,
    #[serde(default)]
    result_digest: String,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    terminal_voltage_v: Option<f64>,
    run: super::Run,
    #[serde(default)]
    file: Option<PinnedFile>,
    pub(super) notebook: Option<NotebookHead>,
    sharing: String,
}

#[derive(Clone, Deserialize)]
struct PinnedFile {
    file_id: String,
    sha256: String,
    bytes: i64,
}

#[derive(Clone, Deserialize)]
pub(super) struct NotebookHead {
    pub(super) id: String,
    title: String,
    pub(super) revision: i64,
}

#[derive(Deserialize)]
pub(super) struct Receipt {
    id: String,
    revision: i64,
    #[serde(rename = "findingId")]
    finding_id: String,
}

pub(super) fn open(workbench: &mut Workbench, index: usize, window: &mut Window, cx: &mut Context<Workbench>) {
    workbench.research.campaigns.notebook = Some(Draft {
        index,
        claim: cx.new(|cx| InputState::new(window, cx)),
        limitations: cx.new(|cx| InputState::new(window, cx)),
        request_id: None,
        submitted_claim: String::new(),
        submitted_limitations: String::new(),
        preview: None,
        receipt: None,
        editing: false,
    });
    workbench.research.campaigns.error = None;
    workbench.request_campaigns(Request::NotebookPreview(index), cx);
}

pub(super) fn retryable(message: &str) -> bool {
    let lost = message.contains("503") || message.contains("504")
        || message.to_ascii_lowercase().contains("network")
        || message.contains("unavailable")
        || message.contains("connection");
    lost && !message.contains("409") && !message.contains("400") && !message.contains("404") && !message.contains("422")
}

impl Workbench {
    pub(super) fn notebook_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(draft) = self.research.campaigns.notebook.as_ref() else {
            return div().into_any_element();
        };
        let chrome = Chrome::from_app(cx);
        let p = chrome.palette;
        let pending = self.research.campaigns.request.is_some();
        let index = draft.index;
        let execution = self.research.campaigns.detail.as_ref()
            .and_then(|detail| detail.progress())
            .and_then(|progress| progress.trials.get(index))
            .map(|trial| trial.status.as_str())
            .unwrap_or(if self.research.campaigns.detail.as_ref().and_then(|detail| detail.progress()).is_some() {
                "not_started"
            } else {
                "unknown"
            });
        let mut panel = div().id(("campaign-notebook-draft", index)).min_w_0().flex().flex_col().gap(px(8.))
            .p(px(8.)).bg(p.surface_muted).rounded_md()
            .child(self.status_line(cx, "campaign.execution", self.campaign_status(execution)))
            .child(div().text_color(p.text_muted).whitespace_normal().child(self.t("campaign.check_not_acceptance")));
        let Some(preview) = draft.preview.clone() else {
            let waiting: AnyElement = if pending {
                div().text_color(p.text_muted).child(self.t("campaign.notebook_loading")).into_any_element()
            } else {
                Button::new(("campaign-notebook-retry", index)).small().ghost().label(self.t("remote.refresh"))
                    .on_click(cx.listener(move |this, _, _, cx| this.request_campaigns(Request::NotebookPreview(index), cx)))
                    .into_any_element()
            };
            return panel.child(waiting).into_any_element();
        };
        panel = panel
            .child(self.status_line(cx, "campaign.artifact", self.artifact_label(&preview.artifact_integrity)))
            .child(self.status_line(cx, "campaign.check", self.campaign_status(&preview.numerical_check)))
            .child(self.status_line(cx, "campaign.human_decision", self.human_label(&preview.human_decision)))
            .child(self.status_line(cx, "campaign.comparison", self.t("campaign.comparison_none")))
            .child(self.status_line(cx, "campaign.experiment", &if preview.experiment.is_empty() { self.t("campaign.unknown").to_string() } else { preview.experiment.clone() }));
        if preview.artifact_integrity == "intact" {
            panel = panel.child(self.status_line(cx, "campaign.units", self.t("campaign.units_value")));
        }
        if let Some(file) = &preview.file {
            panel = panel.child(self.status_line(cx, "campaign.result_file", &format!("{} · {} B · {}", file.file_id, file.bytes, file.sha256)));
        }
        if let Some(voltage) = preview.terminal_voltage_v.filter(|value| value.is_finite()) {
            panel = panel.child(self.status_line(cx, "campaign.terminal_voltage", &format!("{voltage} V")));
        }
        if !preview.reason.is_empty() {
            panel = panel.child(self.status_line(cx, "campaign.checker_reason", &preview.reason));
        }
        for (label, value) in [
            ("campaign.method", preview.method_digest.as_str()),
            ("campaign.checker", preview.checker_digest.as_str()),
            ("campaign.result_digest", preview.result_digest.as_str()),
            ("campaign.evidence_digest", preview.evidence_digest.as_str()),
        ] {
            if !value.is_empty() {
                panel = panel.child(self.status_line(cx, label, value));
            }
        }
        panel = panel.child(self.status_line(cx, "campaign.task_id", &format!("{} · {} {}", preview.run.run_id, self.t("campaign.generation"), preview.run.generation)));
        panel = panel.child(div().text_color(p.text_muted).whitespace_normal().child(self.t(match preview.sharing.as_str() {
            "project-shared-notebook" => "campaign.sharing",
            "notebook-unavailable" => "campaign.notebook_unavailable",
            _ => "campaign.notebook_unbound",
        })));
        if let Some(book) = &preview.notebook {
            panel = panel.child(self.status_line(cx, "campaign.shared_notebook", &format!("{} · {}", book.title, book.revision)));
        }
        if let Some(receipt) = &draft.receipt {
            let location = format!("pero-app-location://notebook/main/entry/{}/revision/{}", receipt.id, receipt.revision);
            let saved = receipt.finding_id.clone();
            return panel
                .child(self.status_line(cx, "campaign.finding_saved", &format!("{} · {saved}", receipt.revision)))
                .child(Button::new(("campaign-open-finding", index)).small().label(self.t("campaign.open_finding"))
                    .disabled(receipt.revision < 1 || receipt.id.len() != 32)
                    .on_click(cx.listener(move |this, _, window, cx| this.open_workspace_link(&location, window, cx))))
                .into_any_element();
        }
        if preview.sharing != "project-shared-notebook" {
            return panel.into_any_element();
        }
        if !draft.editing {
            let seed = self.limitation_seed(&preview);
            return panel.child(Button::new(("campaign-write-finding", index)).small().label(self.t("campaign.write_finding"))
                .disabled(pending)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let Some(draft) = this.research.campaigns.notebook.as_mut() else { return };
                    draft.editing = true;
                    let seed = seed.clone();
                    draft.limitations.update(cx, |state, cx| {
                        if state.value().trim().is_empty() { state.set_value(seed, window, cx); }
                    });
                }))).into_any_element();
        }
        let claim = draft.claim.read(cx).value();
        let limitations = draft.limitations.read(cx).value();
        let claim_text = claim.trim();
        let ready = !claim_text.is_empty() && claim_text.chars().count() <= 4000 && limitations.trim().chars().count() <= 4000;
        let retry = draft.request_id.is_some() && self.research.campaigns.error.is_some();
        panel.child(settings_field(self.t("campaign.finding"), None,
            settings_input(Input::new(&draft.claim), chrome, cx).aria_label(self.t("campaign.finding")).disabled(pending).into_any_element(), chrome))
            .child(settings_field(self.t("campaign.limitations"), None,
                settings_input(Input::new(&draft.limitations), chrome, cx).aria_label(self.t("campaign.limitations")).disabled(pending).into_any_element(), chrome))
            .child(Button::new(("campaign-confirm-finding", index)).small().primary()
                .label(self.t(if pending { "campaign.saving_finding" } else if retry { "campaign.retry_finding" } else { "campaign.confirm_finding" }))
                .disabled(pending || !ready)
                .on_click(cx.listener(move |this, _, _, cx| this.submit_notebook_finding(index, cx))))
            .into_any_element()
    }

    fn submit_notebook_finding(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(draft) = self.research.campaigns.notebook.as_ref().filter(|item| item.index == index) else { return };
        let claim = draft.claim.read(cx).value().trim().to_string();
        let limitations = draft.limitations.read(cx).value().trim().to_string();
        if claim.is_empty() || claim.chars().count() > 4000 || limitations.chars().count() > 4000 { return; }
        let Some(draft) = self.research.campaigns.notebook.as_mut() else { return };
        draft.submitted_claim = claim;
        draft.submitted_limitations = limitations;
        if draft.request_id.is_none() {
            draft.request_id = Some(uuid::Uuid::new_v4().to_string());
        }
        self.request_campaigns(Request::NotebookSave(index), cx);
    }

    fn limitation_seed(&self, preview: &Preview) -> String {
        let mut text = format!(
            "{check}: {status}. {artifact}: {integrity}. {human}: {decision}. {comparison}: {none} {note}",
            check = self.t("campaign.check"),
            status = self.campaign_status(&preview.numerical_check),
            artifact = self.t("campaign.artifact"),
            integrity = self.artifact_label(&preview.artifact_integrity),
            human = self.t("campaign.human_decision"),
            decision = self.human_label(&preview.human_decision),
            comparison = self.t("campaign.comparison"),
            none = self.t("campaign.comparison_none"),
            note = self.t("campaign.check_not_acceptance"),
        );
        if !preview.reason.is_empty() {
            text.push(' ');
            text.push_str(&preview.reason);
        }
        if text.chars().count() > 4000 {
            text = text.chars().take(4000).collect();
        }
        text
    }

    fn status_line(&self, cx: &App, label: &str, value: &str) -> AnyElement {
        let p = pero_theme::UiAppearance::global(cx).palette.clone();
        div().min_w_0().flex().flex_col().gap(px(3.))
            .child(div().text_color(p.text_muted).child(self.t(label)))
            .child(div().min_w_0().whitespace_normal().child(value.to_owned()))
            .into_any_element()
    }

    fn artifact_label(&self, value: &str) -> &'static str {
        self.t(match value {
            "intact" => "campaign.artifact_intact",
            "mismatch" => "campaign.artifact_mismatch",
            _ => "campaign.artifact_missing",
        })
    }

    fn human_label(&self, value: &str) -> &'static str {
        self.t(match value {
            "approve" => "campaign.approved",
            "reject" => "campaign.rejected",
            _ => "campaign.human_none",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::retryable;

    #[test]
    fn lost_receipt_keeps_the_request_and_a_conflict_does_not() {
        let cases = [
            ("Remote 503: The configured Notebook owner is unavailable.", true),
            ("Remote 504: gateway", true),
            ("Cloud connection failed", true),
            ("Remote 409: The published artifact no longer matches this reference.", false),
            ("Remote 400: Invalid Notebook finding", false),
            ("Remote 404: No shared Notebook entry is configured for this Project.", false),
            ("Remote 422: The entry changed. Load its current revision before saving.", false),
            ("Remote 409: unavailable entry", false),
        ];
        for (message, keep) in cases {
            assert_eq!(retryable(message), keep, "{message}");
        }
    }
}
