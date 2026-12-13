//! Saved autonomous research plans. Start uses the Host Agent run for this plan.
use super::super::model::{
    agent_cancel_operation, agent_open_operation, agent_retry_operation, agent_start_operation, parse_agent_run, parse_agent_scope, parse_launch, parse_pero_harness, acquisition_key, parse_program, parse_programs, plan_expired, program_create_request, program_opens_on_report, stop_key, program_launch_request, program_list_request, program_read_request, program_stop_request, run_active, run_status_key, AgentRunView, PlanBudget, PlanSource, ProgramDetail, ProgramSummary,
};
use super::PaperWorkspace;
use gpui_kit::{component::{input::{InputState, Textarea, TextareaState}, *}, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_BODY, TYPE_HEADING, action_button, empty_state, feedback, feedback_actions, list_row, list_surface, segmented_option, segmented_track};

pub(super) struct ProgramDesk {
    pub items: Vec<ProgramSummary>,
    pub error: Option<String>,
    pub loading: bool, pub(super) reading: bool,
    pub loaded: bool,
    pub generation: u64,
    pub open: Option<ProgramDetail>,
    pub open_error: Option<String>,
    pub failed_open: Option<(String, String, u32, u32, bool)>,
    pub open_generation: u64, pub(super) watch: u64, pub(super) reading_ticket: u64,
    pub draft: bool,
    pub saving: bool,
    pub form_error: Option<String>,
    pub request_id: String,
    pub seeds: Vec<String>,
    pub paper_query: Entity<InputState>,
    pub source: PlanSource,
    pub budget: PlanBudget,
    pub budget_open: bool,
    pub jobs_open: Option<bool>,
    pub workspace: Option<String>,
    pub agent_ready: bool,
    pub capabilities_loaded: bool,
    pub capability_error: Option<String>,
    pub run_confirmed: bool,
    pub(super) capabilities_loading: bool,
    pub starting: bool,
    pub action_error: Option<String>, pub(super) read_error: Option<String>,
    pub run_id: Option<String>,
    pub session_id: Option<String>,
    pub run_status: Option<String>, pub run_error: Option<String>,
    pub list_next: Option<u32>,
    pub confirming_stop: bool,
    pub opening_claim: bool,
    pub claim_ticket: u64,
    pub scroll: ScrollHandle, pub(super) question: Entity<TextareaState>,
    pub(super) scope: Entity<TextareaState>,
    inclusion: Entity<TextareaState>,
    exclusion: Entity<TextareaState>,
}

impl ProgramDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        Self {
            items: Vec::new(),
            error: None,
            loading: false, reading: false,
            loaded: false,
            generation: 0,
            open: None,
            open_error: None,
            failed_open: None,
            open_generation: 0, watch: 0, reading_ticket: 0,
            draft: false,
            saving: false,
            form_error: None,
            request_id: String::new(),
            seeds: Vec::new(),
            paper_query: cx.new(|cx| InputState::new(window, cx)),
            source: PlanSource::SavedOnly,
            budget: PlanBudget::standard(),
            budget_open: false,
            jobs_open: None,
            workspace: None,
            agent_ready: false,
            capabilities_loaded: false,
            capability_error: None,
            run_confirmed: false,
            capabilities_loading: false,
            starting: false,
            action_error: None, read_error: None,
            run_id: None,
            session_id: None,
            run_status: None, run_error: None,
            list_next: None,
            confirming_stop: false,
            opening_claim: false,
            claim_ticket: 0, scroll: ScrollHandle::new(),
            question: cx.new(|cx| TextareaState::new(window, cx)),
            scope: cx.new(|cx| TextareaState::new(window, cx)),
            inclusion: cx.new(|cx| TextareaState::new(window, cx)),
            exclusion: cx.new(|cx| TextareaState::new(window, cx)),
        }
    }
}

impl PaperWorkspace {
    pub(super) fn load_programs(&mut self, cx: &mut Context<Self>) {
        if self.programs.loading {
            return;
        }
        self.programs.loading = true;
        self.programs.error = None;
        self.programs.generation += 1;
        let generation = self.programs.generation;
        let body = program_list_request(0);
        let apps = crate::native::apps();
        self.load_agent(cx);
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/programs", body).map_err(|error| error.to_string())?;
                    parse_programs(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.programs.generation != generation {
                    return;
                }
                this.programs.loading = false;
                this.programs.loaded = true;
                match loaded {
                    Ok(list) => {
                        this.programs.items = list.items;
                        this.programs.list_next = list.next_offset;
                        this.programs.error = None;
                    }
                    Err(error) => this.programs.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn more_programs(&mut self, cx: &mut Context<Self>) {
        if self.programs.loading {
            return;
        }
        let Some(offset) = self.programs.list_next else {
            return;
        };
        self.programs.loading = true;
        self.programs.generation += 1;
        let generation = self.programs.generation;
        let body = program_list_request(offset);
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/programs", body).map_err(|error| error.to_string())?;
                    parse_programs(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.programs.generation != generation {
                    return;
                }
                this.programs.loading = false;
                match loaded {
                    Ok(list) => {
                        for item in list.items {
                            if this.programs.items.iter().all(|have| have.id != item.id) {
                                this.programs.items.push(item);
                            }
                        }
                        this.programs.list_next = list.next_offset;
                        this.programs.error = None;
                    }
                    Err(error) => this.programs.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn load_agent(&mut self, cx: &mut Context<Self>) {
        if self.programs.capabilities_loaded || self.programs.capabilities_loading {
            return;
        }
        self.programs.capabilities_loading = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let workspaces = apps.app_api("paper-agent", "GET", "/api/workspaces", Vec::new()).map_err(|error| error.to_string())?;
                    let harnesses = apps.app_api("paper-agent", "GET", "/api/harnesses", Vec::new()).map_err(|error| error.to_string())?;
                    Ok::<_, String>((parse_agent_scope(&workspaces), parse_pero_harness(&harnesses)))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.programs.capabilities_loading = false;
                match loaded {
                    Ok((workspace, ready)) => {
                        this.programs.workspace = workspace;
                        this.programs.agent_ready = ready;
                        this.programs.capabilities_loaded = true;
                        this.programs.capability_error = None;
                        if let Some(open) = this.programs.open.clone() {
                            this.refresh_run(open.id, cx);
                        }
                    }
                    Err(error) => this.programs.capability_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn start_program(&mut self, id: String, cx: &mut Context<Self>) {
        if self.programs.starting {
            return;
        }
        let Some(workspace) = self.programs.workspace.clone() else {
            return;
        };
        if !self.programs.agent_ready {
            return;
        }
        let Some(body) = program_launch_request(&id) else {
            return;
        };
        self.programs.starting = true; self.programs.watch = self.programs.watch.wrapping_add(1);
        self.programs.action_error = None;
        let apps = crate::native::apps();
        let plan_id = id.clone();
        cx.spawn(async move |this, cx| {
            let started = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/programs", body).map_err(|error| error.to_string())?;
                    let launch = parse_launch(&bytes)?;
                    let operation = agent_start_operation(&workspace, &id, &launch.prompt, &launch.context);
                    let run = apps.app_agent("paper-agent", operation).map_err(|error| error.to_string())?;
                    let view = parse_agent_run(&run).ok_or_else(|| "Invalid research run".to_string())?;
                    let chat_error = if view.session_id.is_empty() {
                        None
                    } else {
                        apps.app_agent("paper-agent", agent_open_operation(&view.session_id))
                            .err()
                            .map(|error| error.to_string())
                    };
                    Ok::<_, String>((view, chat_error))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.programs.starting = false;
                if this.programs.open.as_ref().is_none_or(|open| open.id != plan_id) { cx.notify(); return; }
                match started {
                    Ok((run, chat_error)) => {
                        this.store_run(Some(run));
                        this.programs.action_error = chat_error;
                        this.watch_program(0, cx);
                    }
                    Err(error) => { this.programs.action_error = Some(error); this.watch_program(0, cx); }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn store_run(&mut self, run: Option<AgentRunView>) {
        self.programs.run_id = run.as_ref().map(|run| run.id.clone());
        self.programs.session_id = run.as_ref().map(|run| run.session_id.clone());
        self.programs.run_error = run.as_ref().and_then(|run| (!run.error.is_empty()).then(|| run.error.clone()));
        self.programs.run_status = run.map(|run| run.status);
    }

    pub(super) fn refresh_run(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(workspace) = self.programs.workspace.clone() else {
            return;
        };
        if !self.programs.agent_ready {
            return;
        }
        self.programs.watch = self.programs.watch.wrapping_add(1);
        let apps = crate::native::apps();
        let program_id = id.clone();
        cx.spawn(async move |this, cx| {
            let looked = cx.background_executor().spawn(async move { super::program_usage::confirmed_run(&apps, &workspace, &program_id) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.programs.open.as_ref().is_none_or(|open| open.id != id) {
                    return;
                }
                match looked {
                    Ok(run) => this.accept_lookup(run, cx),
                    Err(error) => { this.programs.capability_error = Some(error); this.watch_program(0, cx); }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn pause_program(&mut self, cx: &mut Context<Self>) {
        self.control_run(false, cx);
    }

    fn resume_program(&mut self, cx: &mut Context<Self>) {
        self.control_run(true, cx);
    }

    fn control_run(&mut self, resume: bool, cx: &mut Context<Self>) {
        if self.programs.starting {
            return;
        }
        let Some(workspace) = self.programs.workspace.clone() else {
            return;
        };
        let Some(run_id) = self.programs.run_id.clone() else {
            return;
        };
        let operation = if resume {
            agent_retry_operation(&workspace, &run_id, &uuid::Uuid::new_v4().to_string())
        } else {
            agent_cancel_operation(&workspace, &run_id)
        };
        let plan_id = self.programs.open.as_ref().map(|open| open.id.clone()).unwrap_or_default();
        self.programs.starting = true; self.programs.watch = self.programs.watch.wrapping_add(1);
        self.programs.action_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let changed = cx
                .background_executor()
                .spawn(async move {
                    let value = apps.app_agent("paper-agent", operation).map_err(|error| error.to_string())?;
                    parse_agent_run(&value).ok_or_else(|| "Invalid research run".to_string())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.programs.starting = false;
                if this.programs.open.as_ref().is_none_or(|open| open.id != plan_id) { cx.notify(); return; }
                match changed {
                    Ok(run) => {
                        this.store_run(Some(run));
                        this.programs.action_error = None; this.watch_program(0, cx);
                    }
                    Err(error) => { this.programs.action_error = Some(error); this.watch_program(0, cx); }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn stop_program(&mut self, id: String, cx: &mut Context<Self>) {
        if self.programs.starting {
            return;
        }
        let Some(body) = program_stop_request(&id, &uuid::Uuid::new_v4().to_string()) else {
            return;
        };
        let workspace = self.programs.workspace.clone();
        let run_id = self.programs.run_id.clone();
        self.programs.starting = true; self.programs.watch = self.programs.watch.wrapping_add(1);
        self.programs.action_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let stopped = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/programs", body).map_err(|error| error.to_string())?;
                    let detail = parse_program(&bytes)?;
                    let cancel = if let (Some(workspace), Some(run_id)) = (workspace, run_id) {
                        apps.app_agent("paper-agent", agent_cancel_operation(&workspace, &run_id)).map_err(|error| error.to_string()).and_then(|value| parse_agent_run(&value).ok_or_else(|| "Invalid research run".to_string()).map(|_| ()))
                    } else {
                        Ok(())
                    };
                    Ok::<(ProgramDetail, Result<(), String>), String>((detail, cancel))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.programs.starting = false;
                this.programs.confirming_stop = false;
                if this.programs.open.as_ref().is_none_or(|open| open.id != id) { cx.notify(); return; }
                match stopped {
                    Ok((detail, cancel)) => {
                        this.programs.open = Some(detail);
                        this.store_run(None);
                        this.programs.action_error = cancel.err();
                    }
                    Err(error) => { this.programs.action_error = Some(error); this.watch_program(0, cx); }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn open_run(&mut self, cx: &mut Context<Self>) {
        let Some(session) = self.programs.session_id.clone() else {
            return;
        };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let opened = cx
                .background_executor()
                .spawn(async move { apps.app_agent("paper-agent", agent_open_operation(&session)).map_err(|error| error.to_string()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Err(error) = opened {
                    this.programs.action_error = Some(error);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn open_program(&mut self, id: String, cx: &mut Context<Self>) {
        self.open_program_page(id, 0, 0, true, cx);
    }

    pub(super) fn open_program_page(&mut self, id: String, round_offset: u32, candidate_offset: u32, reset_run: bool, cx: &mut Context<Self>) {
        let Some(body) = program_read_request(&id, round_offset, candidate_offset) else {
            return;
        };
        self.programs.claim_ticket = self.programs.claim_ticket.wrapping_add(1);
        self.programs.opening_claim = false;
        self.programs.open_generation += 1;
        self.programs.reading_ticket = self.programs.reading_ticket.wrapping_add(1);
        self.programs.reading = true;
        let generation = self.programs.open_generation;
        let reading_ticket = self.programs.reading_ticket;
        self.programs.open_error = None;
        self.programs.failed_open = None;
        let failed_id = id.clone();
        let failed_question = self.programs.items.iter().find(|item| item.id == id).map(|item| item.question.clone()).unwrap_or_default();
        if reset_run {
            self.reset_program_run();
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/programs", body).map_err(|error| error.to_string())?;
                    parse_program(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.programs.reading_ticket == reading_ticket {
                    this.programs.reading = false;
                }
                if this.programs.open_generation != generation {
                    cx.notify();
                    return;
                }
                match loaded {
                    Ok(detail) => {
                        let id = detail.id.clone();
                        this.keep_program(detail);
                        this.programs.open_error = None;
                        this.programs.failed_open = None;
                        if reset_run { this.refresh_run(id, cx); } else { this.watch_program(0, cx); }
                    }
                    Err(error) => { this.programs.open_error = Some(error); this.programs.failed_open = Some((failed_id, failed_question, round_offset, candidate_offset, reset_run)); }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn reset_program_run(&mut self) {
        self.programs.watch = self.programs.watch.wrapping_add(1);
        self.programs.confirming_stop = false;
        self.programs.jobs_open = None;
        self.programs.run_confirmed = false;
        self.programs.capability_error = None;
        self.programs.read_error = None;
        self.programs.action_error = None;
        self.store_run(None);
    }

    pub(super) fn keep_program(&mut self, detail: ProgramDetail) {
        if self.programs.open.as_ref().is_none_or(|open| open.id != detail.id) {
            self.programs.scroll.set_offset(point(px(0.), px(0.)));
        }
        self.programs.open = Some(detail);
    }

    pub(super) fn programs_body(&self, beside: bool, cx: &mut Context<Self>) -> AnyElement {
        let open = self.programs.open.clone();
        let reading = self.program_reading_line(cx);
        let failed = self.program_open_error(cx);
        let detail = div().id("paper-program-detail").flex().flex_col().flex_1().min_h_0().min_w_0().overflow_y_scroll().track_scroll(&self.programs.scroll).when_some(reading, |el, reading| el.child(reading)).when_some(failed, |el, failed| el.child(failed)).when(self.programs.draft, |el| el.child(self.program_form(cx))).when(!self.programs.draft, |el| el.when_some(open, |el, detail| el.child(self.program_detail(detail, cx))));
        let list = div().id("paper-program-list").overflow_y_scroll().when(beside && !self.programs.items.is_empty(), |el| el.w(px(220.)).flex_shrink_0().h_full()).when(!beside || self.programs.items.is_empty(), |el| el.flex_shrink_0().max_h(px(280.))).child(self.program_list(cx));
        div().id("paper-programs").flex().flex_1().min_h_0().when(beside && !self.programs.items.is_empty(), |el| el.flex_row()).when(!beside || self.programs.items.is_empty(), |el| el.flex_col()).child(list).child(detail).into_any_element()
    }

    fn program_reading_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.programs.reading { return None; }
        let chrome = Chrome::from_app(cx);
        Some(div().px(chrome.geo(SPACE_16)).pt(chrome.geo(SPACE_12)).text_color(chrome.palette.text_muted).child(self.t("paper.program.reading").to_string()).into_any_element())
    }

    fn program_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .px(chrome.geo(SPACE_12))
            .pt(chrome.geo(SPACE_12))
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button("paper-program-new", self.t(if self.programs.draft { "paper.import.cancel" } else { "paper.program.new" }), ActionKind::Ghost, chrome, cx)
                    .self_start()
                    .disabled(self.programs.starting || self.programs.saving)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.programs.draft = !this.programs.draft;
                        if !this.programs.draft { this.programs.budget_open = false; }
                        if this.programs.draft && this.programs.request_id.is_empty() {
                            this.programs.request_id = uuid::Uuid::new_v4().to_string();
                        }
                        this.programs.form_error = None;
                        cx.notify();
                    })),
            )
            .child(
                action_button("paper-program-refresh", self.t("paper.program.refresh"), ActionKind::Ghost, chrome, cx)
                    .self_start()
                    .disabled(self.programs.loading || self.programs.starting || self.programs.saving)
                    .on_click(cx.listener(|this, _, _, cx| this.reload_programs(cx))),
            )
            .when(self.programs.loading && self.programs.items.is_empty(), |el| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.program.loading")))
            })
            .when(self.programs.loading && !self.programs.items.is_empty(), |el| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.program.refreshing")))
            })
            .when_some(self.programs.error.clone(), |el, error| {
                let retained = (!self.programs.items.is_empty()).then(|| self.t("paper.program.retained").to_string());
                el.child(
                    feedback("paper-program-error", self.t("paper.program.failed"), error, pero_theme::FeedbackKind::Error, chrome)
                        .when_some(retained, |note, text| note.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(text)))
                        .child(
                        feedback_actions(
                            [action_button("paper-program-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                                .disabled(self.programs.loading)
                                .on_click(cx.listener(|this, _, _, cx| this.load_programs(cx)))
                                .into_any_element()],
                            chrome,
                        ),
                    ),
                )
            })
            .when(self.programs.loaded && self.programs.items.is_empty() && self.programs.error.is_none(), |el| {
                el.child(empty_state(self.t("paper.program.empty"), None, chrome))
            })
            .when(!self.programs.items.is_empty(), |el| {
                el.child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.history").to_string())).child(list_surface(chrome).children(self.programs.items.iter().enumerate().map(|(index, plan)| {
                    let id = plan.id.clone();
                    let trailing = format!("{}/{} {}", plan.rounds, plan.round_limit, self.t("paper.program.usage.rounds"));
                    list_row(("paper-program", index), plan.question.clone(), Some(SharedString::from(trailing)), None, self.programs.open.as_ref().is_some_and(|open| open.id == plan.id), None, chrome)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| { if this.programs.starting || this.programs.saving { return; } this.open_program(id.clone(), cx); }))
                })))
            })
            .when(self.programs.list_next.is_some(), |el| {
                el.child(
                    action_button("paper-program-more", self.t("paper.program.more"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.programs.loading || self.programs.starting || self.programs.saving)
                        .on_click(cx.listener(|this, _, _, cx| this.more_programs(cx))),
                )
            })
            .into_any_element()
    }

    fn program_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let budget = self.program_budget(cx);
        let papers = self.program_paper_picker(cx);
        let chrome = Chrome::from_app(cx);
        let sources = [PlanSource::SavedOnly, PlanSource::PublicPdf, PlanSource::PublicFulltext];
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .px(chrome.geo(SPACE_16))
            .py(chrome.geo(SPACE_12))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.draft").to_string()))
            .child(self.plan_field(self.t("paper.program.question"), &self.programs.question, chrome))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.criteria").to_string()))
            .child(self.plan_field(self.t("paper.program.scope"), &self.programs.scope, chrome))
            .child(self.plan_field(self.t("paper.program.include"), &self.programs.inclusion, chrome))
            .child(self.plan_field(self.t("paper.program.exclude"), &self.programs.exclusion, chrome))
            .child(div().child(self.t("paper.program.acquisition").to_string()))
            .child(segmented_track(chrome).children(sources.into_iter().enumerate().map(|(index, source)| {
                segmented_option(("paper-program-source", index), self.t(source.key()), self.programs.source == source, chrome, cx).disabled(self.programs.saving).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if this.programs.saving { return; }
                        this.programs.source = source;
                        cx.notify();
                    }),
                )
            })))
            .child(div().text_size(chrome.text(TYPE_BODY)).child(format!("{} {}/5", self.t("paper.program.seeds"), self.programs.seeds.len())))
            .child(papers)
            .child(budget)
            .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.program.save_note").to_string()))
            .when(self.programs.seeds.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.program.select_first").to_string())))
            .when_some(self.programs.form_error.clone(), |el, error| {
                el.child(feedback("paper-program-form-error", self.t("paper.program.failed"), error, pero_theme::FeedbackKind::Error, chrome))
            })
            .child(
                action_button("paper-program-save", self.t(if self.programs.saving { "paper.program.saving" } else { "paper.program.save" }), ActionKind::Primary, chrome, cx)
                    .disabled(self.programs.saving || self.programs.seeds.is_empty())
                    .on_click(cx.listener(|this, _, _, cx| this.save_program(cx))),
            )
            .into_any_element()
    }

    fn plan_field(&self, label: &str, state: &Entity<TextareaState>, chrome: Chrome) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().child(label.to_string()))
            .child(Textarea::new(state).h(px(96.)).w_full().disabled(self.programs.saving))
            .into_any_element()
    }

    fn save_program(&mut self, cx: &mut Context<Self>) {
        if self.programs.saving {
            return;
        }
        if self.programs.request_id.is_empty() {
            self.programs.request_id = uuid::Uuid::new_v4().to_string();
        }
        let question = self.programs.question.read(cx).value().to_string();
        let scope = self.programs.scope.read(cx).value().to_string();
        let inclusion = self.programs.inclusion.read(cx).value().to_string();
        let exclusion = self.programs.exclusion.read(cx).value().to_string();
        let body = match program_create_request(&self.programs.request_id, &question, &scope, &inclusion, &exclusion, &self.programs.seeds, self.programs.source, self.programs.budget) {
            Ok(body) => body,
            Err(key) => {
                let message = self.t(key).to_string();
                self.programs.form_error = Some(message);
                cx.notify();
                return;
            }
        };
        self.programs.saving = true;
        self.programs.form_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/programs", body).map_err(|error| error.to_string())?;
                    parse_program(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.programs.saving = false;
                match loaded {
                    Ok(detail) => {
                        this.programs.open_generation = this.programs.open_generation.wrapping_add(1);
                        this.programs.reading_ticket = this.programs.reading_ticket.wrapping_add(1);
                        this.programs.claim_ticket = this.programs.claim_ticket.wrapping_add(1);
                        this.programs.reading = false;
                        this.programs.opening_claim = false;
                        this.programs.open_error = None;
                        this.programs.failed_open = None;
                        this.reset_program_run();
                        let id = detail.id.clone();
                        this.keep_program(detail);
                        this.refresh_run(id, cx);
                        this.programs.draft = false; this.programs.budget_open = false;
                        this.programs.request_id.clear();
                        this.programs.seeds.clear();
                        this.programs.form_error = None;
                        this.programs.loaded = false;
                        this.load_programs(cx);
                    }
                    Err(error) => {
                        this.programs.form_error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn program_start(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> AnyElement {
        let expired = plan_expired(&detail.deadline, &chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
        let controls = self.programs.run_status.is_some().then(|| self.program_controls(detail, expired, cx));
        let notice = self.program_execution_notice(detail, cx);
        let idle = self.program_idle_status(detail);
        let chrome = Chrome::from_app(cx);
        let status = self.programs.run_status.as_deref().map(|status| run_status_key(status).map(|key| self.t(key).to_string()).unwrap_or_else(|| status.to_string()));
        let id = detail.id.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when_some(status, |el, status| el.child(div().child(status)))
            .when_some(self.programs.run_error.clone(), |el, error| el.child(feedback("paper-program-run-error", error, "", pero_theme::FeedbackKind::Error, chrome)))
            .when_some(idle, |el, idle| el.child(div().whitespace_normal().child(idle)))
            .when_some(notice, |el, notice| el.child(notice))
            .when(self.programs.run_confirmed && self.programs.run_status.is_none() && !expired && detail.stop_reason.is_empty() && self.programs.agent_ready && self.programs.workspace.is_some(), |el| {
                el.child(
                    action_button("paper-program-start", self.t(if self.programs.starting { "paper.program.starting" } else { "paper.program.start" }), ActionKind::Primary, chrome, cx)
                        .disabled(self.programs.starting)
                        .on_click(cx.listener(move |this, _, _, cx| this.start_program(id.clone(), cx))),
                )
            })
            .when_some(controls, |el, controls| el.child(controls))
            .into_any_element()
    }

    fn program_controls(&self, detail: &ProgramDetail, expired: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let active = self.programs.run_status.as_deref().is_some_and(run_active);
        let resumable = !expired && !active && (detail.stop_reason.is_empty() || matches!(detail.stop_reason.as_str(), "needs_input" | "runtime_incomplete"));
        let id = detail.id.clone();
        let busy = self.programs.starting;
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(chrome.geo(SPACE_8))
            .when(self.programs.session_id.is_some(), |row| {
                row.child(action_button("paper-program-chat", self.t("paper.program.chat"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.open_run(cx))))
            })
            .when(active, |row| {
                row.child(
                    action_button("paper-program-pause", self.t("paper.program.pause"), ActionKind::Primary, chrome, cx)
                        .disabled(busy || self.programs.run_status.as_deref() == Some("cancelling"))
                        .on_click(cx.listener(|this, _, _, cx| this.pause_program(cx))),
                )
            })
            .when(resumable, |row| {
                row.child(action_button("paper-program-resume", self.t("paper.program.resume"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.resume_program(cx))))
            })
            .when(detail.stop_reason.is_empty() && !self.programs.confirming_stop, |row| {
                row.child(action_button("paper-program-stop", self.t("paper.program.stop"), ActionKind::Danger, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| {
                    this.programs.confirming_stop = true;
                    cx.notify();
                })))
            })
            .when(detail.stop_reason.is_empty() && self.programs.confirming_stop, |row| {
                row.child(div().whitespace_normal().child(self.t("paper.program.stop_note").to_string()))
                    .child(action_button("paper-program-stop-confirm", self.t("paper.program.stop_title"), ActionKind::Danger, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.stop_program(id.clone(), cx))))
                    .child(action_button("paper-program-stop-back", self.t("paper.program.stop_back"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| {
                        this.programs.confirming_stop = false;
                        cx.notify();
                    })))
            })
            .into_any_element()
    }

    fn program_detail(&self, detail: ProgramDetail, cx: &mut Context<Self>) -> AnyElement {
        let show_controls = detail.stop_reason.is_empty() || matches!(detail.stop_reason.as_str(), "needs_input" | "runtime_incomplete");
        let error = self.programs.action_error.clone();
        let start = show_controls.then(|| self.program_start(&detail, cx));
        let studies = self.program_studies(&detail, cx);
        let seeds = self.program_seed_rows(&detail, cx);
        let pages = self.program_pages(&detail, cx);
        let rounds = self.program_rounds(&detail, cx);
        let candidate_pages = self.candidate_pages(&detail, cx);
        let jobs = self.program_jobs(&detail, cx);
        let report_first = program_opens_on_report(&detail, self.programs.run_id.is_some());
        let gaps = (!detail.gaps.is_empty()).then(|| detail.gaps.join("\n"));
        let stop = (!detail.stop_reason.is_empty()).then(|| self.stop_label(&detail.stop_reason));
        let acquisition = (!detail.acquisition.is_empty()).then(|| acquisition_key(&detail.acquisition).map(|key| self.t(key).to_string()).unwrap_or_else(|| detail.acquisition.clone()));
        let scope = (!detail.scope.is_empty()).then(|| detail.scope.clone());
        let inclusion = (!detail.inclusion.is_empty()).then(|| detail.inclusion.clone());
        let exclusion = (!detail.exclusion.is_empty()).then(|| detail.exclusion.clone());
        let limits_key = if detail.rounds > 0 || !detail.stop_reason.is_empty() { "paper.program.progress" } else { "paper.program.limits" };
        let allowance = self.allowance_text(&detail);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .px(chrome.geo(SPACE_16))
            .py(chrome.geo(SPACE_12))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(detail.question.clone()))
            .when(!detail.deadline.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(format!("{} {}", self.t("paper.program.deadline"), deadline_label(&detail.deadline, self.locale == "zh-CN")))))
            .when(plan_expired(&detail.deadline, &chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)), |el| el.child(div().whitespace_normal().child(self.t("paper.program.expired").to_string())))
            .when_some(error, |el, error| el.child(div().whitespace_normal().child(error)))
            .when_some(start, |el, start| el.child(start))
            .when(detail.rounds > 0 || !detail.committed.is_empty(), |el| el.child(div().whitespace_normal().child(format!("{} {}", self.t("paper.program.review"), self.t("paper.program.review_note")))))
            .children({
                let report = div().flex().flex_col().gap(chrome.geo(SPACE_12)).child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.reports").to_string())).child(rounds).when_some(pages, |el, pages| el.child(pages)).when_some(gaps, |el, gaps| el.child(self.program_block(self.t("paper.program.gaps"), gaps, chrome))).when_some(studies, |el, studies| el.child(studies)).when_some(jobs, |el, jobs| el.child(jobs)).into_any_element();
                let candidates = div().flex().flex_col().gap(chrome.geo(SPACE_12)).child(self.program_candidate_section(&detail, chrome)).when_some(candidate_pages, |el, pages| el.child(pages)).into_any_element();
                let plan = div().flex().flex_col().gap(chrome.geo(SPACE_12)).child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.plan").to_string())).child(self.program_block(self.t(limits_key), allowance, chrome)).when_some(stop, |el, stop| el.child(div().text_size(chrome.text(TYPE_BODY)).child(stop))).when_some(acquisition, |el, acquisition| el.child(self.program_block(self.t("paper.program.acquisition"), acquisition, chrome))).when_some(seeds, |el, seeds| el.child(seeds)).when_some(scope, |el, scope| el.child(self.program_block(self.t("paper.program.scope"), scope, chrome))).when_some(inclusion, |el, inclusion| el.child(self.program_block(self.t("paper.program.include"), inclusion, chrome))).when_some(exclusion, |el, exclusion| el.child(self.program_block(self.t("paper.program.exclude"), exclusion, chrome))).into_any_element();
                if report_first { vec![report, candidates, plan] } else { vec![plan, candidates, report] }
            })
            .into_any_element()
    }

    fn candidate_pages(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> Option<AnyElement> {
        if detail.candidate_page.total <= 10 {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let previous_id = detail.id.clone();
        let next_id = detail.id.clone();
        let round = detail.round_page.offset;
        let previous = detail.candidate_page.offset.saturating_sub(10);
        let next = detail.candidate_page.next_offset;
        let end = detail.candidate_page.offset + detail.candidates.len() as u32;
        let label = if detail.candidates.is_empty() {
            format!("{} / {}", detail.candidate_page.offset, detail.candidate_page.total)
        } else {
            format!("{}–{end} / {}", detail.candidate_page.offset + 1, detail.candidate_page.total)
        };
        Some(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(chrome.geo(SPACE_8))
                .child(
                    action_button("paper-program-candidate-previous", self.t("paper.program.previous"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.programs.reading || detail.candidate_page.offset == 0)
                        .on_click(cx.listener(move |this, _, _, cx| this.open_program_page(previous_id.clone(), round, previous, false, cx))),
                )
                .child(div().child(label))
                .child(
                    action_button("paper-program-candidate-next", self.t("paper.program.later"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.programs.reading || next.is_none())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(next) = next {
                                this.open_program_page(next_id.clone(), round, next, false, cx);
                            }
                        })),
                )
                .into_any_element(),
        )
    }

    fn program_pages(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> Option<AnyElement> {
        if detail.round_page.total <= 1 {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let previous_id = detail.id.clone();
        let next_id = detail.id.clone();
        let candidates = detail.candidate_page.offset;
        let previous = detail.round_page.offset.saturating_sub(1);
        let next = detail.round_page.next_offset;
        let label = format!("{} / {}", detail.round_page.offset + 1, detail.round_page.total);
        Some(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(chrome.geo(SPACE_8))
                .child(
                    action_button("paper-program-round-previous", self.t("paper.program.previous"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.programs.reading || detail.round_page.offset == 0)
                        .on_click(cx.listener(move |this, _, _, cx| this.open_program_page(previous_id.clone(), previous, candidates, false, cx))),
                )
                .child(div().child(label))
                .child(
                    action_button("paper-program-round-next", self.t("paper.program.later"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.programs.reading || next.is_none())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(next) = next {
                                this.open_program_page(next_id.clone(), next, candidates, false, cx);
                            }
                        })),
                )
                .into_any_element(),
        )
    }

    fn program_rounds(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> AnyElement {
        if detail.committed.is_empty() {
            let chrome = Chrome::from_app(cx);
            return empty_state(self.t("paper.program.no_rounds"), Some(self.t("paper.program.no_rounds_hint").into()), chrome).into_any_element();
        }
        let rounds = detail.committed.iter().enumerate().map(|(index, round)| {
            let sources = round.claims.iter().enumerate().filter_map(|(claim_index, claim)| self.program_claim_button(index, claim_index, claim, cx)).collect::<Vec<_>>();
            (round.number, round.new_evidence, self.program_round_text(round), sources)
        }).collect::<Vec<_>>();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .children(rounds.into_iter().map(|(number, evidence, body, sources)| {
                let heading = format!("{} {number} · {} {evidence}", self.t("paper.program.round"), self.t("paper.program.round.evidence"));
                div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(self.program_block(&heading, body, chrome)).children(sources).into_any_element()
            }))
            .into_any_element()
    }

    fn program_round_text(&self, round: &super::super::model::ProgramRound) -> String {
        let mut body = round.question.clone();
        for claim in &round.claims {
            if !body.is_empty() {
                body.push_str("\n\n");
            }
            if !claim.stance.is_empty() {
                let stance = self.t(match claim.stance.as_str() {
                    "support" => "paper.program.stance.support",
                    "counterevidence" => "paper.program.stance.counterevidence",
                    _ => "paper.program.stance.limitation",
                });
                body.push_str(stance);
                body.push('\n');
            }
            body.push_str(&claim.text);
            if !claim.quote.is_empty() {
                body.push_str("\n");
                body.push_str(&claim.quote);
            }
        }
        if !round.gaps.is_empty() {
            if !body.is_empty() {
                body.push_str("\n\n");
            }
            body.push_str(&format!("{}\n{}", self.t("paper.program.gaps"), round.gaps.join("\n")));
        }
        if !round.next_action.is_empty() {
            if !body.is_empty() {
                body.push_str("\n\n");
            }
            body.push_str(&format!("{}: {}", self.t("paper.program.next"), round.next_action));
        }
        body
    }

    fn program_seed_rows(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> Option<AnyElement> {
        if detail.seeds.is_empty() {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let rows = detail.seeds.iter().enumerate().map(|(index, seed)| {
            let id = seed.clone();
            let title = self.library.papers.iter().find(|paper| paper.id == *seed).map(|paper| paper.title.clone()).unwrap_or_else(|| seed.clone());
            list_row(("paper-program-seed", index), title, None, None, false, None, chrome).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx)))
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.seeds").to_string()))
                .child(list_surface(chrome).children(rows))
                .into_any_element(),
        )
    }

    fn program_studies(&self, detail: &ProgramDetail, cx: &mut Context<Self>) -> Option<AnyElement> {
        if detail.studies.is_empty() {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let rows = detail.studies.iter().enumerate().map(|(index, study)| {
            let id = study.id.clone();
            let question = study.question.clone();
            list_row(("paper-program-study", index), question.clone(), None, None, false, None, chrome)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.open_study(id.clone(), question.clone(), cx)))
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.studies").to_string()))
                .child(list_surface(chrome).children(rows))
                .into_any_element(),
        )
    }
}

fn deadline_label(deadline: &str, chinese: bool) -> String {
    super::pdf_text::local_instant(deadline, chinese)
}

impl PaperWorkspace {
    fn stop_label(&self, reason: &str) -> String {
        stop_key(reason).map(|key| self.t(key).to_string()).unwrap_or_else(|| reason.to_string())
    }

    fn program_block(&self, heading: &str, body: String, chrome: Chrome) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(heading.to_string()))
            .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).child(body))
            .into_any_element()
    }
}
