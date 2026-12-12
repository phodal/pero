//! A saved plan lists every execution allowance, and folds the search jobs recorded with it.
use gpui::{prelude::*, *};
use pero_theme::{action_button, empty_state, feedback, feedback_actions, ActionKind, Chrome, SPACE_8, TYPE_BODY, TYPE_HEADING};

use super::super::model::{agent_cancel_operation, agent_lookup_operation, agent_status_operation, parse_agent_lookup, parse_agent_run, parse_program, plan_allowance, plan_amount, program_read_request, program_watch_wait, recorded_execution, run_active, run_status_key, stopped_run_should_end, AgentRunView, PlanCount, ProgramDetail};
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

    pub(super) fn program_idle_status(&self, detail: &ProgramDetail) -> Option<String> {
        if self.programs.run_status.is_some() || !detail.stop_reason.is_empty() {
            return None;
        }
        if let Some(key) = detail.runtime_status.as_deref().and_then(run_status_key) {
            return Some(format!("{}{}", self.t("paper.program.last_run"), self.t(key)));
        }
        if self.programs.run_confirmed && self.programs.capability_error.is_none() && self.programs.capabilities_loaded && self.programs.agent_ready && self.programs.workspace.is_some() {
            return Some(self.t("paper.program.ready").to_string());
        }
        None
    }

    pub(super) fn program_jobs(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> Option<AnyElement> {
        if detail.jobs.is_empty() {
            return None;
        }
        let active = matches!(self.programs.run_status.as_deref(), Some("running" | "cancelling" | "needs_input"));
        let open = self.programs.jobs_open.unwrap_or(active);
        let chrome = Chrome::from_app(cx);
        let body = open.then(|| {
            detail.jobs.iter().enumerate().map(|(index, job)| {
                let title = if job.label.is_empty() { job.status.clone() } else { format!("{} · {}", job.label, job.status) };
                div()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .when(!title.is_empty(), |row| row.child(div().whitespace_normal().child(title)))
                    .when(!job.error.is_empty(), |row| row.child(feedback(("paper-program-job-error", index), job.error.clone(), "", pero_theme::FeedbackKind::Error, chrome)))
                    .children(job.notes.iter().enumerate().map(|(note, text)| feedback(("paper-program-job-note", index * 16 + note), text.clone(), "", pero_theme::FeedbackKind::Error, chrome)))
                    .children(job.warnings.iter().enumerate().map(|(note, text)| feedback(("paper-program-job-warning", index * 16 + note), text.clone(), "", pero_theme::FeedbackKind::Warning, chrome)))
                    .into_any_element()
            }).collect::<Vec<_>>()
        });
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
                .when_some(body, |el, body| el.children(body))
                .into_any_element(),
        )
    }

    pub(super) fn reload_programs(&mut self, cx: &mut Context<Self>) {
        self.programs.capabilities_loaded = false;
        self.programs.capabilities_loading = false;
        self.programs.capability_error = None;
        self.load_programs(cx);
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
            return self.program_watch_status(cx);
        }
        if !self.programs.capabilities_loaded {
            return Some(div().text_color(chrome.palette.text_muted).child(self.t("paper.program.checking").to_string()).into_any_element());
        }
        if !self.programs.agent_ready || self.programs.workspace.is_none() {
            return Some(
                feedback("paper-program-unavailable", self.t("paper.program.unavailable"), "", pero_theme::FeedbackKind::Info, chrome)
                    .child(feedback_actions(
                        [action_button("paper-program-unavailable-retry", self.t("paper.program.retry_read"), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.retry_execution(id.clone(), cx)))
                            .into_any_element()],
                        chrome,
                    ))
                    .into_any_element(),
            );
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

    fn program_watch_status(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let reading = self.programs.reading.then(|| self.t("paper.program.reading").to_string());
        let error = self.programs.read_error.clone();
        if reading.is_none() && error.is_none() {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .when_some(reading, |el, text| el.child(div().text_color(chrome.palette.text_muted).child(text)))
                .when_some(error, |el, error| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(error)))
                .into_any_element(),
        )
    }

    pub(super) fn accept_lookup(&mut self, run: Option<AgentRunView>, cx: &mut Context<Self>) {
        let recorded = self.programs.open.as_ref().is_some_and(recorded_execution);
        self.programs.run_confirmed = run.is_some() || !recorded;
        if self.finish_stopped_run(run.clone(), cx) {
            return;
        }
        self.store_run(run);
        self.programs.capability_error = None;
        self.programs.action_error = None;
        self.watch_program(0, cx);
    }

    fn finish_stopped_run(&mut self, run: Option<AgentRunView>, cx: &mut Context<Self>) -> bool {
        let Some(run) = run else {
            return false;
        };
        let stop = self.programs.open.as_ref().map(|open| open.stop_reason.clone()).unwrap_or_default();
        if !stopped_run_should_end(&stop, &run.status) {
            return false;
        }
        let Some(workspace) = self.programs.workspace.clone() else {
            return false;
        };
        self.programs.watch = self.programs.watch.wrapping_add(1);
        let ticket = self.programs.watch;
        let generation = self.programs.open_generation;
        let kept = run.clone();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let cancelled = cx
                .background_executor()
                .spawn(async move {
                    let value = apps.app_agent("paper-agent", agent_cancel_operation(&workspace, &run.id)).map_err(|error| error.to_string())?;
                    parse_agent_run(&value).ok_or_else(|| "Invalid research run".to_string())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.programs.watch != ticket || this.programs.open_generation != generation {
                    return;
                }
                match cancelled {
                    Ok(run) => {
                        this.store_run(Some(run));
                        this.programs.capability_error = None;
                        this.programs.action_error = None;
                        this.watch_program(0, cx);
                    }
                    Err(error) => {
                        this.store_run(Some(kept));
                        this.programs.capability_error = Some(error);
                        this.watch_program(1, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        true
    }

    pub(super) fn watch_program(&mut self, failures: u32, cx: &mut Context<Self>) {
        if self.programs.starting || self.programs.draft || !self.programs.run_status.as_deref().is_some_and(run_active) {
            return;
        }
        let Some(open) = self.programs.open.as_ref() else {
            return;
        };
        let id = open.id.clone();
        let round_offset = open.round_page.offset;
        let candidate_offset = open.candidate_page.offset;
        self.programs.watch = self.programs.watch.wrapping_add(1);
        let ticket = self.programs.watch;
        let generation = self.programs.open_generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(program_watch_wait(failures.saturating_sub(1))).await;
            let _ = this.update(cx, |this, cx| {
                if this.programs.watch != ticket || this.programs.open_generation != generation || this.programs.starting {
                    return;
                }
                if this.programs.open.as_ref().is_none_or(|open| open.id != id) || !this.programs.run_status.as_deref().is_some_and(run_active) {
                    return;
                }
                this.read_watched_program(id, round_offset, candidate_offset, generation, ticket, failures, cx);
            });
        })
        .detach();
    }

    fn read_watched_program(&mut self, id: String, round_offset: u32, candidate_offset: u32, generation: u64, ticket: u64, failures: u32, cx: &mut Context<Self>) {
        let Some(body) = program_read_request(&id, round_offset, candidate_offset) else {
            return;
        };
        let workspace = self.programs.workspace.clone().filter(|_| self.programs.agent_ready);
        self.programs.reading = true;
        self.programs.reading_ticket = ticket;
        cx.notify();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/programs", body).map_err(|error| error.to_string())?;
                    let detail = parse_program(&bytes)?;
                    let looked = match workspace {
                        Some(workspace) => Some(confirmed_run(&apps, &workspace, &id)),
                        None => None,
                    };
                    Ok::<_, String>((detail, looked))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.programs.reading_ticket == ticket {
                    this.programs.reading = false;
                }
                if this.programs.watch != ticket || this.programs.open_generation != generation {
                    cx.notify();
                    return;
                }
                let mut again = failures.saturating_add(1);
                let mut follow = true;
                match loaded {
                    Ok((detail, looked)) => {
                        if this.programs.open.as_ref().is_some_and(|open| open.id == detail.id) {
                            this.remember_program(detail);
                            this.programs.read_error = None;
                        }
                        match looked {
                            Some(Ok(run)) => {
                                this.accept_lookup(run, cx);
                                follow = false;
                            }
                            Some(Err(error)) => this.programs.capability_error = Some(error),
                            None => again = 0,
                        }
                    }
                    Err(error) => this.programs.read_error = Some(error),
                }
                if follow {
                    this.watch_program(again, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn remember_program(&mut self, detail: ProgramDetail) {
        if let Some(item) = self.programs.items.iter_mut().find(|item| item.id == detail.id) {
            item.question = detail.question.clone();
            item.rounds = detail.rounds;
            item.round_limit = detail.round_limit;
            item.stop_reason = detail.stop_reason.clone();
        }
        self.programs.open = Some(detail);
    }

    pub(super) fn program_candidate_section(&self, detail: &ProgramDetail, chrome: Chrome) -> AnyElement {
        if detail.candidates.is_empty() {
            return empty_state(self.t("paper.program.no_candidates"), Some(self.t("paper.program.no_candidates_hint").into()), chrome).into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.candidates").to_string()))
            .children(detail.candidates.iter().enumerate().map(|(index, candidate)| {
                let decision = self.t(match candidate.decision.as_str() {
                    "include" => "paper.program.decision.include",
                    "exclude" => "paper.program.decision.exclude",
                    _ => "paper.program.decision.pending",
                });
                let mut line = format!("{decision}");
                if !candidate.reason.is_empty() {
                    line.push(' ');
                    line.push_str(&candidate.reason);
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).child(candidate.title.clone()))
                    .child(div().text_color(chrome.palette.text_muted).whitespace_normal().child(line))
                    .when(!candidate.blocker.is_empty(), |row| row.child(feedback(("paper-program-blocker", index), candidate.blocker.clone(), "", pero_theme::FeedbackKind::Warning, chrome)))
                    .into_any_element()
            }))
            .into_any_element()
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

pub(super) fn confirmed_run(apps: &crate::native_apps::NativeApps, workspace: &str, program_id: &str) -> Result<Option<AgentRunView>, String> {
    let value = apps.app_agent("paper-agent", agent_lookup_operation(workspace, program_id)).map_err(|error| error.to_string())?;
    let Some(run) = parse_agent_lookup(&value)? else { return Ok(None) };
    let value = apps.app_agent("paper-agent", agent_status_operation(workspace, &run.id)).map_err(|error| error.to_string())?;
    parse_agent_run(&value).map(Some).ok_or_else(|| "Invalid research run".to_string())
}
