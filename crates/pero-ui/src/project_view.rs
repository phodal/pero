use crate::{
    app::Workbench,
    projects::{Project, ProjectTab},
    remote::string,
    workspace::{WorkbenchPage, WorkspaceItem},
};
use gpui_kit::{
    component::{
        input::Input,
        *,
    },
    prelude::*,
    *,
};
use pero_theme::{
    ActionKind, Chrome, SettingMessage, action_button, empty_state, empty_state_icon, inspector_page, section_header,
    section_message, settings_actions, settings_field, settings_input, settings_message,
    settings_panel, settings_row, settings_rows, settings_status,
};
use serde_json::{Value, json};

impl Workbench {
    pub(crate) fn project_catalog(&self, cx: &App) -> Vec<Project> {
        let chats = &self.chat.read(cx).chats;
        let delegated = chats.iter().filter(|chat| chat.project_agent.as_ref().is_some_and(|binding| binding.parent_thread.is_some()))
            .map(|chat| chat.workspace.as_str()).collect::<Vec<_>>();
        // Child worktrees are execution locations under their saved Project,
        // not implicit projects. Explicit persisted project bindings remain below.
        let mut workspaces = std::iter::once(self.workspace.as_str()).chain(chats.iter()
            .filter(|chat| !chat.scope.as_ref().is_some_and(|scope| scope.app == "insights"))
            .map(|chat| chat.workspace.as_str()))
            .filter(|path| !delegated.iter().any(|child| pero_contracts::workspace_path::WorkspacePath(child).matches(path)))
            .map(str::to_owned).collect::<Vec<_>>();
        workspaces.extend(
            self.preferences
                .projects
                .iter()
                .map(|binding| binding.workspace.clone()),
        );
        workspaces.extend(self.preferences.research_projects.iter().filter_map(|project| project.workspace.clone()));
        let mut shared = self.remote.data["identity"]["projects"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_str().map(str::to_string))
            .collect::<Vec<_>>();
        shared.extend(
            self.remote
                .repositories()
                .iter()
                .map(|repo| string(repo, "project_id").to_string()),
        );
        shared.extend(
            self.remote
                .tasks()
                .iter()
                .map(|task| string(task, "project_id").to_string()),
        );
        let repositories = self
            .remote
            .repositories()
            .iter()
            .filter_map(|repo| {
                let owner = string(repo, "owner");
                let name = string(repo, "repo");
                let project_id = string(repo, "project_id");
                if owner.is_empty() || name.is_empty() || project_id.is_empty() {
                    return None;
                }
                Some(crate::projects::ProjectRepository {
                    project_id: project_id.into(),
                    repository: pero_contracts::workbench::RepositoryIdentity::from_git_remote(
                        &format!("https://github.com/{owner}/{name}"),
                    )?,
                })
            })
            .collect::<Vec<_>>();
        Project::with_research(Project::catalog(
            &workspaces,
            &shared,
            &self.preferences.projects,
            &self.workspace_repositories,
            &repositories,
        ), &self.preferences)
    }

    pub(crate) fn reconcile_project_selection(&mut self, cx: &App) {
        if let Some(project) = self.current_project(cx) {
            self.selected_project = Some(project.key);
        }
    }

    pub(crate) fn current_project(&self, cx: &App) -> Option<Project> {
        let key = self.selected_project.as_deref()?;
        self.project_catalog(cx)
            .into_iter()
            .find(|project| project.matches_key(key))
    }

    pub(crate) fn task_in_project(&self, task: &Value, cx: &App) -> bool {
        self.selected_project.is_none()
            || self
                .current_project(cx)
                .is_some_and(|project| project.contains_task(string(task, "project_id")))
    }

    pub(crate) fn open_project(
        &mut self,
        key: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(project) = self
            .project_catalog(cx)
            .into_iter()
            .find(|project| project.matches_key(&key))
        else {
            return;
        };
        let canonical = WorkspaceItem::Project(project.key.clone());
        self.navigation
            .replace_identity(&WorkspaceItem::Project(key), canonical.clone());
        self.navigation.open(canonical);
        self.selected_project = Some(project.key.clone());
        if project.research_id().is_none() {
            self.register_catalog_project(project, cx);
            self.queue_workspace_checkpoint(cx);
            return;
        }
        self.project_tab = project.research_id().map(|id| self.project_agents.right_tab(id)).unwrap_or_default();
        self.clear_transient_research_editor();
        self.ensure_project_insights(cx);
        self.research.choosing = false;
        self.refresh_project_resources(cx);
        self.refresh_project_agents(cx);
        self.local_roadmap.show_cloud = project.workspace.is_none() && self.remote.configured();
        self.local_roadmap.selected_line = None;
        self.task_status = Default::default();
        self.remote.creating = false;
        self.remote.connection.editing = false;
        self.remote.public_contributions = false;
        if let Some(id) = &project.shared_id {
            self.remote
                .project
                .update(cx, |input, cx| input.set_value(id.clone(), window, cx));
        } else {
            self.remote
                .project
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        let binding = project.shared_id.clone().unwrap_or_default();
        self.project_binding
            .update(cx, |input, cx| input.set_value(binding, window, cx));
        if let Some(workspace) = &project.workspace {
            self.command(json!({"action":"workspace","path":workspace,"project_id":project.research_id()}), cx);
        }
        self.command(json!({"action":"remote_select","task_id":null}), cx);
        if self.project_agent_active() { self.select_project_conversation(cx); }
        self.sync_follow(cx);
        if self.project_agent_active() {
            self.focus_project_composer(window, cx);
        }
        // Leaving the Project lets the one-shot poll expire. Reopening restores
        // this tab without a click, so start the read again.
        match self.project_tab {
            ProjectTab::Overview => self.refresh_dataset_impacts(cx),
            ProjectTab::Campaigns => self.refresh_campaigns(cx),
            ProjectTab::Deliveries => self.load_project_deliveries(cx),
            _ => {}
        }
        cx.notify();
    }

    pub(crate) fn open_task(&mut self, id: String, cx: &mut Context<Self>) {
        self.recent_tasks.retain(|task| task != &id);
        self.recent_tasks.insert(0, id.clone());
        self.recent_tasks.truncate(8);
        if let Some(task) = self
            .remote
            .tasks()
            .iter()
            .find(|task| string(task, "id") == id)
        {
            if !self.task_in_project(task, cx) {
                self.selected_project = self
                    .project_catalog(cx)
                    .into_iter()
                    .find(|project| project.contains_task(string(task, "project_id")))
                    .map(|project| project.key);
            }
        }
        self.project_tab = ProjectTab::Tasks;
        self.local_roadmap.show_cloud = true;
        self.remote.creating = false;
        self.remote.connection.editing = false;
        self.remote.public_contributions = false;
        self.remote.confirm_cancel = None;
        // Show the detail immediately. The host selection replaces this value.
        self.remote.data["selected_task_id"] = Value::String(id.clone());
        self.command(json!({"action":"remote_select","task_id":id}), cx);
        self.sync_follow(cx);
    }

    pub(crate) fn clear_task_selection(&mut self, cx: &mut Context<Self>) {
        self.remote.creating = false;
        self.remote.data["selected_task_id"] = Value::Null;
        self.command(json!({"action":"remote_select","task_id":null}), cx);
    }

    pub(crate) fn projects_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div().id("project-start").size_full().overflow_y_scroll()
            .bg(pero_theme::UiAppearance::global(cx).palette.surface)
            .when(self.active_research_editor().is_some(), |el| {
                el.child(div().p(px(16.)).child(self.research_editor(cx)))
            })
    }

    pub(crate) fn select_project_view(&mut self, tab: ProjectTab, cx: &mut Context<Self>) {
        if self.project_agent_active() {
            if let Some(id) = self.saved_research_project().map(|project| project.id.clone()) {
                self.project_agents.right_tabs.insert(id, tab);
            }
        }
        self.project_tab = tab;
        self.ensure_project_insights(cx);
        if tab == ProjectTab::Overview {
            self.refresh_dataset_impacts(cx);
        }
        if tab == ProjectTab::ResearchResources {
            self.refresh_project_web_sources(cx);
        }
        if tab == ProjectTab::Deliveries {
            self.load_project_deliveries(cx);
        }
        if matches!(tab, ProjectTab::Campaigns | ProjectTab::Execution) {
            self.refresh_campaigns(cx);
        }
        if tab == ProjectTab::Sources {
            if let Some(repository) = self.listed_repositories(cx).into_iter().next() {
                self.request_pull_request_list(&repository, self.pull_request_index.state, cx);
            }
        }
        cx.notify();
    }

    fn project_view_tabs(&self, research: bool, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .id("project-view-tabs")
            .role(Role::TabList)
            .aria_label(self.t("project.actions"))
            .flex()
            .items_center()
            .gap_x(px(pero_theme::SPACE_4))
            .flex_shrink_0().flex_wrap()
            .children(ProjectTab::ALL.into_iter().chain(
                    self.shared_web_source_target(cx).map(|_| ProjectTab::Campaigns)).enumerate()
                .filter(|(_, tab)| *tab != ProjectTab::ResearchResources || research)
                .filter(|(_, tab)| *tab != ProjectTab::Deliveries || self.current_project(cx).is_some_and(|project| project.shared_id.is_some()))
                .map(|(i, tab)| {
                    let label = self.t(tab.label_key());
                    let selected = self.project_tab == tab;
                    let (button, _) = pero_theme::pane_view_tab(
                        ("project-tab", i), self.t(tab.compact_label_key()), selected, chrome, window, cx,
                    );
                    button.flex_shrink_0().accessibility_label(label).tooltip(label)
                        .relative().child(self.view_bounds.projects.probe(format!("tab:{}", tab.label_key())))
                        .on_click(cx.listener(move |this, _, _, cx| this.select_project_view(tab, cx)))
                }))
            .into_any_element()
    }

    pub(crate) fn project_tab_content(&self, narrow: bool, cx: &mut Context<Self>) -> AnyElement {
        match self.project_tab {
            ProjectTab::Overview => self.project_overview(self.current_project(cx).as_ref(), cx),
            ProjectTab::ResearchResources => self.research_resources(cx),
            ProjectTab::Tasks => self.project_tasks(narrow, cx).into_any_element(),
            ProjectTab::Deliveries => self.coding_delivery_panel(cx).into_any_element(),
            ProjectTab::Campaigns => self.campaign_view(narrow, cx),
            ProjectTab::Sources => self.project_sources(cx).into_any_element(),
            ProjectTab::Execution => self.project_execution(cx).into_any_element(),
            ProjectTab::Settings => self.project_settings(cx).into_any_element(),
        }
    }

    pub(crate) fn project_workspace(
        &self,
        narrow: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.project_agent_active() {
            return self.project_agent_view(window, cx);
        }
        let project = self.current_project(cx);
        let is_research = project.as_ref().is_some_and(|project| project.research_id().is_some())
            || self.shared_web_source_target(cx).is_some();
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(pero_theme::WorkbenchStyle::PAGE))
                    .pt(px(pero_theme::WorkbenchStyle::PAGE))
                    .pb(px(10.))
                    .flex_shrink_0()
                    .child(div().flex().items_center().min_w_0().child(
                        if let Some(project) = &project {
                            div().child(project.name.clone()).into_any_element()
                        } else {
                            div()
                            .text_size(
                                pero_theme::UiAppearance::global(cx)
                                    .text(pero_theme::TextRole::Heading),
                            )
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.t("project.all_tasks"))
                            .into_any_element()
                        },
                    ))
                    .child(
                        div()
                            .mt(px(8.)).child(self.project_view_tabs(is_research, window, cx)),
                    ),
            )
            .child(self.project_tab_content(narrow, cx))
            .into_any_element()
    }

    fn project_sources(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let chrome = Chrome::from_app(cx);
        let repositories = self.listed_repositories(cx);
        let remote = self.remote.repositories();
        let connections = action_button("project-source-connection", self.t("settings.connections"),
            ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(|this, _, window, cx| {
                this.show_settings_page(WorkbenchPage::Connections, window, cx);
            }));
        let sync = self.remote.operator().then(|| {
            action_button("project-sync", self.t("remote.sync_issues"), ActionKind::Ghost, chrome, cx)
                .disabled(self.remote.loading() || self.remote.data["github"]["running"] == true)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.command(json!({"action":"remote_sync_issues"}), cx)
                }))
                .into_any_element()
        });
        let header = section_header("project-repositories-heading", self.t("project.repositories"),
            sync.into_iter().chain([connections.into_any_element()]), chrome);
        let repositories = if repositories.is_empty() {
            let loading = self.remote.configured() && self.remote.loading();
            if loading {
                section_message(self.t("remote.loading"), SettingMessage::Status, chrome).into_any_element()
            } else {
                empty_state_icon("icons/git-branch.svg", self.t("project.no_sources"), None, chrome).into_any_element()
            }
        } else {
            settings_rows(repositories.iter().enumerate().map(|(index, slug)| {
                let roadmap = remote.iter().find_map(|repo| {
                    (format!("{}/{}", string(repo, "owner"), string(repo, "repo")) == *slug)
                        .then(|| string(repo, "roadmap_path"))
                        .filter(|path| !path.is_empty())
                });
                settings_row(slug.clone(), roadmap.map(SharedString::from),
                    None, div().into_any_element(), chrome)
                    .id(("project-repository", index)).into_any_element()
            }), chrome).into_any_element()
        };
        inspector_page("project-sources", chrome)
            .child(div().flex().flex_col().gap(chrome.geo(pero_theme::SPACE_8))
                .child(header).child(repositories))
            .child(self.pull_request_index(cx))
    }

    fn project_execution(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let chrome = Chrome::from_app(cx);
        let project = self.current_project(cx);
        let project_id = project.as_ref().and_then(|project| project.shared_id.as_deref()).unwrap_or_default();
        let snapshot = self.campaign_snapshot(cx);
        let detail = &snapshot["detail"];
        let evidence = detail["result"]["evidence"].as_array()
            .or_else(|| detail["progress"]["evidence"].as_array());
        let compute = crate::project_compute::project_compute(
            project_id, self.remote.workers(), self.remote.tasks(), &self.remote.data["detail"],
            evidence.map(Vec::as_slice).unwrap_or_default(),
        );
        let workspace = project.and_then(|project| project.workspace);
        let manage = action_button("project-resource-settings", self.t("project.manage_workers"),
            ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(|this, _, window, cx| {
                this.show_settings_page(WorkbenchPage::Workers, window, cx);
            }));
        let directory = match workspace {
            Some(path) => settings_panel(
                settings_status(self.t("project.workspace"), path, chrome).into_any_element(),
                chrome,
            ).into_any_element(),
            None => empty_state_icon(
                "icons/folder.svg",
                self.t("project.workspace"),
                Some(self.t("project.no_workspace").into()),
                chrome,
            ).into_any_element(),
        };
        let worker_rows = if compute.workers.is_empty() {
            match (self.remote.configured(), self.remote.loading()) {
                (true, false) => empty_state_icon("icons/server.svg", self.t("project.no_workers"), None, chrome).into_any_element(),
                (false, _) => {
                    let authenticating = self.remote.data["connection"]["authenticating"].as_bool().unwrap_or(false);
                    let connect = action_button(
                        "project-worker-connect",
                        self.t("worker.local.connect"),
                        ActionKind::Primary,
                        chrome,
                        cx,
                    )
                    .disabled(authenticating)
                    .on_click(cx.listener(|this, _, _, cx| this.connect_local_execution_account(cx)));
                    div()
                        .flex()
                        .flex_col()
                        .child(empty_state(self.t("project.workers_sign_in"), None, chrome))
                        .child(settings_actions([connect.into_any_element()], chrome))
                        .into_any_element()
                }
                (true, true) => empty_state(self.t("remote.loading"), None, chrome).into_any_element(),
            }
        } else {
            settings_rows(compute.workers.iter().map(|worker| {
                settings_status(worker.name.clone(), self.t(worker.status_key), chrome).into_any_element()
            }), chrome).into_any_element()
        };
        let runs = compute.runs.iter().enumerate().map(|(index, run)| {
            let task = run.task_id.clone();
            let open = action_button(("project-run", index), self.t("project.open"), ActionKind::Ghost, chrome, cx)
                .on_click(cx.listener(move |this, _, _, cx| this.open_task(task.clone(), cx)));
            let task_status = self.t(run.queue_key);
            let run_status = self.t(run.actual_key);
            div().flex().flex_col().gap(chrome.geo(pero_theme::SPACE_8))
                .child(section_header(("project-run-heading", index), run.title.clone(), [open.into_any_element()], chrome))
                .child(settings_panel(
                    div().flex().flex_col()
                        .when(task_status != run_status, |el|
                            el.child(settings_status(self.t("cloud.col.status"), task_status, chrome)))
                        .child(settings_status(self.t("remote.run"), run_status, chrome))
                        .child(settings_status(
                            self.t("artifacts.title"),
                            run.artifact_digest.clone().unwrap_or_else(|| self.t(run.artifact_key).to_owned()),
                            chrome,
                        ))
                        .child(settings_status(self.t("campaign.check"), self.t(run.validation_key), chrome))
                        .when(!run.logs.is_empty(), |el| {
                            el.child(div().px(chrome.geo(pero_theme::SPACE_16)).pb(chrome.geo(pero_theme::SPACE_8))
                                .text_color(chrome.palette.text_muted)
                                .child(self.t("remote.events"))
                                .children(run.logs.iter().cloned().map(|line| div().whitespace_normal().child(line))))
                        }).into_any_element(),
                    chrome,
                ))

        }).collect::<Vec<_>>();
        inspector_page("project-execution-scroll", chrome)
            .child(directory)
            .child(div().flex().flex_col().gap(chrome.geo(pero_theme::SPACE_8))
                .child(section_header("project-workers-heading", self.t("nav.workers"),
                    [manage.into_any_element()], chrome))
                .child(worker_rows))
            .when(!runs.is_empty(), |el| el.child(div().flex().flex_col().gap(chrome.geo(pero_theme::SPACE_8))
                .child(section_header("project-runs-heading", self.t("cloud.col.task"), [], chrome))
                .children(runs)))
    }

    fn project_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::settings_menu::PreferenceSaveState;
        let chrome = Chrome::from_app(cx);
        let project = self.current_project(cx);
        let saving = self.preferences_status == PreferenceSaveState::Saving;
        let page = inspector_page("project-settings", chrome);
        let Some(project) = project else {
            return page.child(empty_state_icon("icons/folder.svg", self.t("project.choose_first"), None, chrome));
        };
        let details = self.saved_research_project().map(|_| {
            let edit = action_button("edit-project-details", self.t("research.edit_details"),
                ActionKind::Ghost, chrome, cx)
                .relative().child(self.view_bounds.projects.probe("edit-details".into()))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.select_project_view(ProjectTab::Overview, cx);
                    this.edit_research_project(crate::research_projects::ProjectEdit::Details, window, cx);
                }));
            settings_panel(settings_row(project.name.clone(), None, None, edit.into_any_element(),
                chrome).into_any_element(), chrome)
        });
        let mut binding = div().flex().flex_col();
        if project.workspace.is_some() {
            let input = settings_input(Input::new(&self.project_binding), chrome, cx)
                .aria_label(self.t("project.binding"))
                .accessibility_id("project.binding")
                .w_full();
            let save = action_button("save-project-binding", self.t(if saving {
                "project.saving"
            } else {
                "project.save"
            }), ActionKind::Primary, chrome, cx)
                .disabled(saving)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(workspace) = this.current_project(cx).and_then(|project| project.workspace) {
                        let id = this.project_binding.read(cx).value().trim().to_string();
                        let mut preferences = this.preferences.clone();
                        preferences.bind(workspace, id);
                        this.save_preferences(preferences, cx);
                    }
                }));
            binding = binding
                .child(settings_field(self.t("project.binding"), None,
                    input.into_any_element(), chrome))
                .child(settings_actions([save.into_any_element()], chrome));
            if self.preferences_status == PreferenceSaveState::Saved {
                binding = binding.child(settings_message(self.t("project.saved"), SettingMessage::Success, chrome)
                    .id("project-binding-saved").role(Role::Status));
            }
        } else {
            let folder = action_button("bind-project-folder", self.t("project.open_folder"),
                ActionKind::Ghost, chrome, cx)
                .on_click(cx.listener(|this, _, window, cx| {
                    if this.saved_research_project().is_some() {
                        this.select_project_view(ProjectTab::Overview, cx);
                        this.edit_research_project(crate::research_projects::ProjectEdit::Details, window, cx);
                    } else {
                        this.pending_project_workspace = true;
                        this.command(json!({"action":"choose_workspace"}), cx);
                    }
                }));
            binding = binding
                .child(empty_state_icon(
                    "icons/folder.svg",
                    self.t("project.binding"),
                    Some(self.t("project.no_workspace").into()),
                    chrome,
                ))
                .child(settings_actions([folder.into_any_element()], chrome));
        }
        page.children(details).child(settings_panel(binding.into_any_element(), chrome))
    }
}
