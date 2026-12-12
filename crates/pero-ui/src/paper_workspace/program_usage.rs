//! A saved plan lists every execution allowance, and folds the search jobs recorded with it.
use gpui::{prelude::*, *};
use pero_theme::{action_button, feedback, feedback_actions, ActionKind, Chrome, SPACE_8};

use super::super::model::{plan_allowance, plan_amount, recorded_execution, PlanCount, ProgramDetail};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn allowance_text(&self, detail: &ProgramDetail) -> String {
        let started = self.programs.run_status.is_some() || detail.rounds > 0 || !detail.stop_reason.is_empty();
        plan_allowance(detail, started)
            .into_iter()
            .map(|line| {
                let label = self.t(line.label_key);
                let limit = plan_amount(line.limit, line.mebibytes);
                match line.count {
                    PlanCount::Limit => format!("{label} {limit}"),
                    PlanCount::Used(used) => format!("{label} {} / {limit}", plan_amount(used, line.mebibytes)),
                    PlanCount::Unknown => format!("{label} {} / {limit}", self.t("paper.program.usage.unknown")),
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(super) fn program_jobs(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> Option<AnyElement> {
        if detail.jobs.is_empty() {
            return None;
        }
        let active = matches!(self.programs.run_status.as_deref(), Some("running" | "cancelling" | "needs_input"));
        let open = self.programs.jobs_open.unwrap_or(active);
        let body = open.then(|| {
            detail.jobs.iter().map(|job| {
                let mut line = if job.label.is_empty() { job.status.clone() } else { format!("{} · {}", job.label, job.status) };
                if !job.error.is_empty() {
                    line.push('\n');
                    line.push_str(&job.error);
                }
                for note in &job.notes {
                    line.push('\n');
                    line.push_str(note);
                }
                line
            }).collect::<Vec<_>>().join("\n")
        });
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(
                    action_button("paper-program-jobs", self.t("paper.program.jobs"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let active = matches!(this.programs.run_status.as_deref(), Some("running" | "cancelling" | "needs_input"));
                            let open = this.programs.jobs_open.unwrap_or(active);
                            this.programs.jobs_open = Some(!open);
                            cx.notify();
                        })),
                )
                .when_some(body, |el, body| el.child(div().whitespace_normal().child(body)))
                .into_any_element(),
        )
    }

    pub(super) fn retry_execution(&mut self, id: String, cx: &mut Context<Self>) {
        self.programs.capability_error = None;
        if self.programs.capabilities_loaded && self.programs.workspace.is_some() && self.programs.agent_ready {
            self.refresh_run(id, cx);
            return;
        }
        self.programs.capabilities_loaded = false;
        self.programs.capabilities_loading = false;
        self.load_agent(cx);
    }

    pub(super) fn program_execution_notice(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> Option<AnyElement> {
        let id = detail.id.clone();
        let chrome = Chrome::from_app(cx);
        if let Some(error) = self.programs.capability_error.clone() {
            return Some(
                feedback("paper-program-stale", self.t("paper.program.stale"), error, pero_theme::FeedbackKind::Warning, chrome)
                    .child(feedback_actions(
                        [action_button("paper-program-execution-retry", self.t("paper.program.retry_read"), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.retry_execution(id.clone(), cx)))
                            .into_any_element()],
                        chrome,
                    ))
                    .into_any_element(),
            );
        }
        if self.programs.run_status.is_some() {
            return None;
        }
        if !self.programs.capabilities_loaded {
            return Some(div().text_color(chrome.palette.text_muted).child(self.t("paper.program.checking").to_string()).into_any_element());
        }
        if !self.programs.agent_ready || self.programs.workspace.is_none() {
            return Some(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.program.unavailable").to_string()).into_any_element());
        }
        if !self.programs.run_confirmed && recorded_execution(detail) {
            return Some(
                feedback("paper-program-unconfirmed", self.t("paper.program.unconfirmed"), "", pero_theme::FeedbackKind::Warning, chrome)
                    .child(feedback_actions(
                        [action_button("paper-program-confirm-retry", self.t("paper.program.retry_read"), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.retry_execution(id.clone(), cx)))
                            .into_any_element()],
                        chrome,
                    ))
                    .into_any_element(),
            );
        }
        None
    }

    pub(super) fn program_open_error(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, question, round_offset, candidate_offset, reset_run) = self.programs.failed_open.clone()?;
        let error = self.programs.open_error.clone().unwrap_or_default();
        let title = if question.is_empty() {
            self.t("paper.program.open_failed").trim_end_matches([' ', ':', '：']).to_string()
        } else {
            format!("{}{question}", self.t("paper.program.open_failed"))
        };
        let chrome = Chrome::from_app(cx);
        Some(
            feedback("paper-program-open-error", title, error, pero_theme::FeedbackKind::Error, chrome)
                .child(feedback_actions(
                    [action_button("paper-program-open-retry", self.t("paper.program.retry_read"), ActionKind::Ghost, chrome, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.open_program_page(id.clone(), round_offset, candidate_offset, reset_run, cx)))
                        .into_any_element()],
                    chrome,
                ))
                .into_any_element(),
        )
    }
}
