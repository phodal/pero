use crate::{
    app::Workbench,
    components::{
        ActionHandler,
        sidebar::{self, DeleteAffordance, SidebarAction},
    },
    workspace::{ConversationTab, WorkbenchPage, WorkspaceItem},
};
use gpui_kit::{
    CursorStyle, KeyDownEvent, MouseButton, MouseDownEvent, Role, Window,
    component::Sizable, div, prelude::*, px,
};
use std::rc::Rc;
const INITIAL_VISIBLE_SESSIONS: usize = 5;
const SESSION_REVEAL_STEP: usize = 10;
impl Workbench {
    pub(crate) fn sessions_available(&self) -> bool {
        self.navigation.page() == WorkbenchPage::Conversation && self.tab == ConversationTab::Chat
    }

    pub(crate) fn toggle_sessions(&mut self, cx: &mut Context<Self>) {
        self.preferences.layout.sessions_open = !self.preferences.layout.sessions_open;
        self.save_preferences(self.preferences.clone(), cx);
        cx.notify();
    }

    pub(crate) fn receive_session_workspace(
        &mut self,
        event: &pero_contracts::HostEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.pending_session_workspace.receive(event) {
            return;
        }
        self.new_chat(cx);
        let composer = self.chat.read(cx).composer.clone();
        composer.update(cx, |input, cx| input.focus(window, cx));
    }

    pub(crate) fn navigation_actions(
        &self,
        cx: &mut Context<Self>,
    ) -> ActionHandler<SidebarAction> {
        Rc::new(
            cx.listener(|this: &mut Self, action: &SidebarAction, window, cx| {
                match action {
                    SidebarAction::RequestDelete(index) => {
                        this.chat.update(cx, |panel, _| {
                            panel.deleting_chat =
                                panel.chats.get(*index).map(|chat| chat.id.clone());
                        });
                    }
                    SidebarAction::ConfirmDelete(index) => {
                        this.chat.update(cx, |panel, cx| {
                            if panel.deleting_chat.as_deref()
                                == panel.chats.get(*index).map(|chat| chat.id.as_str())
                            {
                                panel.delete_chat(*index, cx);
                            }
                        });
                    }
                    SidebarAction::CancelDelete => {
                        this.chat.update(cx, |panel, _| panel.deleting_chat = None);
                    }
                    SidebarAction::SessionMenu(key) => this.session_menu_open = key.clone(),
                    SidebarAction::ToggleSessionSearch => {
                        let filtering = !this.session_search.read(cx).value().trim().is_empty();
                        this.session_search_open = filtering || !this.session_search_open;
                        if this.session_search_open {
                            this.session_search
                                .update(cx, |input, cx| input.focus(window, cx));
                        } else {
                            this.workspace_focus.focus(window, cx);
                        }
                    }
                    SidebarAction::NewProjectChat(workspace) => {
                        if pero_contracts::workspace_path::WorkspacePath(&this.workspace)
                            .matches(workspace)
                        {
                            this.pending_session_workspace.clear();
                            this.new_chat(cx);
                            let composer = this.chat.read(cx).composer.clone();
                            composer.update(cx, |input, cx| input.focus(window, cx));
                        } else {
                            this.pending_session_workspace.request(workspace.clone());
                            this.command(
                                serde_json::json!({"action":"workspace","path":workspace}),
                                cx,
                            );
                        }
                    }
                    SidebarAction::OpenEnvironment { name, panel } => {
                        if panel.is_empty() {
                            this.navigate(WorkbenchPage::Apps, cx);
                        } else {
                            this.open_app(name.clone(), panel.clone(), cx);
                        }
                    }
                    SidebarAction::PrepareEnvironment { name } => {
                        if let Some(WorkspaceItem::App { name: active, panel }) = this.navigation.current() {
                            if active == name {
                                this.pending_app = Some((active.clone(), panel.clone()));
                            }
                        }
                        this.command(serde_json::json!({"action":"apps_prepare","name":name}), cx);
                    }
                    SidebarAction::OpenApp { name, panel } => {
                        this.chat
                            .update(cx, |panel_state, _| panel_state.deleting_chat = None);
                        this.pending_app = Some((name.clone(), panel.clone()));
                        if this
                            .apps
                            .entries
                            .iter()
                            .any(|app| &app.name == name && !app.enabled)
                        {
                            this.apps.loading = true;
                            this.command(
                                serde_json::json!({"action":"apps_enable","name":name}),
                                cx,
                            );
                        } else {
                            this.refresh_apps(cx);
                            this.open_app(name.clone(), panel.clone(), cx);
                        }
                    }
                    SidebarAction::Navigate(index) => {
                        this.chat.update(cx, |panel, _| panel.deleting_chat = None);
                        if *index == WorkbenchPage::Conversation {
                            let active = this.chat.read(cx).active_chat;
                            this.focus_chat(active, ConversationTab::Chat, cx);
                        } else {
                            this.navigate(*index, cx);
                        }
                        this.sync_follow(cx);
                        if *index == WorkbenchPage::Apps {
                            this.refresh_apps(cx);
                        }
                    }
                    SidebarAction::OpenProject(key) => {
                        this.select_primary_project_agent(key);
                        this.open_project(key.clone(), window, cx);
                    }
                    SidebarAction::DeleteProject(key) => this.confirm_project_deletion(key, window, cx),
                    SidebarAction::OpenFolder => this.command(serde_json::json!({"action":"choose_workspace"}), cx),
                    SidebarAction::AllTasks => {
                        this.selected_project = None;
                        this.project_tab = crate::projects::ProjectTab::Tasks;
                        this.navigate(WorkbenchPage::Tasks, cx);
                        this.command(serde_json::json!({"action":"remote_select","task_id":null}), cx);
                    }
                    SidebarAction::ToggleProjects => this.projects_collapsed = !this.projects_collapsed,
                    SidebarAction::TogglePaperDestinations => {
                        this.apps.paper_destinations_collapsed = !this.apps.paper_destinations_collapsed;
                    }
                    SidebarAction::ToggleOntologyDestinations => {
                        this.apps.ontology_destinations_collapsed = !this.apps.ontology_destinations_collapsed;
                    }
                    SidebarAction::NewProject => {
                        this.projects_collapsed = false;
                        this.navigate(WorkbenchPage::Projects, cx);
                        this.edit_research_project(crate::research_projects::ProjectEdit::New, window, cx);
                    }
                    SidebarAction::ToggleProject(key) => {
                        this.chat.update(cx, |panel, _| panel.deleting_chat = None);
                        if !this.collapsed_projects.remove(key) {
                            this.collapsed_projects.insert(key.clone());
                        }
                    }
                    SidebarAction::ToggleUnassigned => {
                        this.unassigned_collapsed = !this.unassigned_collapsed;
                    }
                    SidebarAction::RevealSessions(key) => {
                        let shown = this
                            .revealed_sessions
                            .get(key)
                            .copied()
                            .unwrap_or(INITIAL_VISIBLE_SESSIONS);
                        this.revealed_sessions
                            .insert(key.clone(), shown.saturating_add(SESSION_REVEAL_STEP));
                    }
                    SidebarAction::SelectSession(index) => {
                        this.chat.update(cx, |panel, _| panel.deleting_chat = None);
                        let project_thread =
                            this.chat.read(cx).chats.get(*index).and_then(|chat| {
                                chat.project_agent.as_ref().map(|_| chat.id.clone())
                            });
                        if let Some(thread) = project_thread {
                            this.open_project_agent_session(&thread, cx);
                            this.focus_project_composer(window, cx);
                        } else {
                            this.focus_chat(Some(*index), ConversationTab::Chat, cx);
                        }
                    }
                }
                cx.notify();
            }),
        )
    }
    fn session_navigation_row(
        &self,
        i: usize,
        chat: &pero_chat_ui::conversation::Conversation,
        active_chat: Option<usize>,
    ) -> sidebar::RecentRow {
        let binding = chat.project_agent.as_ref().filter(|binding| {
            self.preferences.research_projects.iter().any(|project| project.id == binding.project_id)
        });
        let label = binding
            .filter(|binding| binding.parent_thread.is_some())
            .map(|binding| binding.label.clone())
            .unwrap_or_else(|| chat.title.display().to_owned());
        use pero_chat_ui::session_state::SessionListStatus as S;
        let mut status = chat.list_status();
        if status == S::Quiet {
            if let Some(observed) = binding
                .and_then(|binding| self.project_agents.snapshot_for(&binding.project_id))
                .and_then(|snapshot| {
                    snapshot
                        .sessions
                        .iter()
                        .find(|session| session.thread_id == chat.id)
                })
            {
                status = match observed.status.as_str() {
                    "completed" => S::Completed,
                    "cancelled" => S::Cancelled,
                    "interrupted" => S::Interrupted,
                    "failed" => S::Failed,
                    _ => status,
                };
            }
        }
        sidebar::RecentRow {
            key: chat.id.clone(),
            bounds: Some(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(self.view_bounds.sessions.probe(chat.id.clone()))
                    .when(binding.is_some(), |el| {
                        el.child(
                            self.view_bounds
                                .projects
                                .probe(format!("agent:open:{}", chat.id)),
                        )
                    })
                    .into_any_element(),
            ),
            label,
            active: active_chat == Some(i)
                && binding.map_or(
                    self.navigation.page() == WorkbenchPage::Conversation,
                    |binding| {
                        self.project_agent_active()
                            && self
                                .selected_project
                                .as_deref()
                                .and_then(|key| key.strip_prefix("research:"))
                                == Some(binding.project_id.as_str())
                    },
                ),
            status,
            unread: chat.notice.unread,
            menu_open: self.session_menu_open.as_deref() == Some(chat.id.as_str()),
            action: SidebarAction::SelectSession(i),
            delete: Some(DeleteAffordance {
                request: SidebarAction::RequestDelete(i),
                confirm: SidebarAction::ConfirmDelete(i),
                cancel: SidebarAction::CancelDelete,
            }),
        }
    }

    pub(crate) fn sessions_panel(
        &self,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let on_action = self.navigation_actions(cx);
        let panel = self.chat.read(cx);
        let query = self.session_search.read(cx).value().trim().to_lowercase();
        let session_row = |i: usize, chat: &pero_chat_ui::conversation::Conversation| {
            self.session_navigation_row(i, chat, panel.active_chat)
        };
        let projects = self.project_catalog(cx);
        // A shared checkout cannot assign an unbound conversation to a Project.
        let workspace_projects = panel.chats.iter().map(|chat| {
            let mut owners = projects.iter().enumerate()
                .filter(|(_, project)| project.contains_workspace(&chat.workspace));
            let (index, _) = owners.next()?;
            owners.next().is_none().then_some(index)
        }).collect::<Vec<_>>();
        let groups: Vec<sidebar::ProjectGroup> = projects
            .into_iter()
            .enumerate()
            .filter_map(|(project_index, project)| {
                let project_sessions = panel
                    .chats
                    .iter()
                    .enumerate()
                    .filter(|(_, chat)| {
                        chat.project_agent.as_ref().is_some_and(|binding| {
                            project.research_id() == Some(binding.project_id.as_str())
                                && binding.parent_thread.is_some()
                        })
                    })
                    .collect::<Vec<_>>();
                let mut rows = project_sessions
                    .into_iter()
                    .filter_map(|(index, chat)| {
                        let row = session_row(index, chat);
                        (query.is_empty()
                            || row.label.to_lowercase().contains(&query)
                            || chat.title.display().to_lowercase().contains(&query))
                        .then_some(row)
                    })
                    .collect::<Vec<_>>();
                rows.extend(
                    panel
                        .chats
                        .iter()
                        .enumerate()
                        .rev()
                        .filter(|(index, chat)| {
                            chat.project_agent.is_none()
                                && workspace_projects[*index] == Some(project_index)
                                && (query.is_empty()
                                    || chat.title.display().to_lowercase().contains(&query))
                        })
                        .map(|(index, chat)| session_row(index, chat)),
                );
                // Dedicated child checkouts belong under their saved Project, rather
                // than becoming extra empty workspace groups in the session navigator.
                let child_workspace = project.research_id().is_none()
                    && panel.chats.iter().any(|chat| {
                        chat.project_agent
                            .as_ref()
                            .is_some_and(|binding| binding.parent_thread.is_some())
                            && project.contains_workspace(&chat.workspace)
                    });
                if rows.is_empty()
                    && (!query.is_empty() || project.workspace.is_none() || child_workspace)
                {
                    return None;
                }
                Some(sidebar::ProjectGroup {
                    collapsed: query.is_empty() && self.collapsed_projects.contains(&project.key),
                    revealed: self
                        .revealed_sessions
                        .get(&project.key)
                        .copied()
                        .unwrap_or(INITIAL_VISIBLE_SESSIONS),
                    workspace: project.workspace,
                    key: project.key,
                    name: project.name,
                    rows,
                })
            })
            .collect();
        let ungrouped: Vec<sidebar::RecentRow> = panel
            .chats
            .iter()
            .enumerate()
            .rev()
            .filter(|(index, chat)| {
                chat.project_agent.as_ref().map_or_else(
                    || workspace_projects[*index].is_none(),
                    |binding| !self.preferences.research_projects.iter().any(|project| project.id == binding.project_id),
                )
                    && (query.is_empty() || chat.title.display().to_lowercase().contains(&query))
            })
            .map(|(index, chat)| session_row(index, chat))
            .collect();
        let search = pero_theme::search_field(
            gpui_kit::component::input::Input::new(&self.session_search)
                .small()
                .cleanable(true),
            self.ui(cx).chrome(),
        )
        .into_any_element();
        div().relative().h_full().flex_shrink_0().child(sidebar::sessions(
            self.ui(cx),
            width,
            sidebar::SessionsProps {
                searching: self.session_search_open || !query.is_empty(),
                search_button_probe: self.view_bounds.session_search.probe("search".into()).into_any_element(),
                empty_text: self.t(if query.is_empty() {
                    "sessions.empty"
                } else {
                    "sessions.no_matches"
                }),
                groups,
                ungrouped,
                unassigned_collapsed: query.is_empty() && self.unassigned_collapsed,
            },
            search,
            on_action,
            cx,
        )).child(
            div().id("sessions-resize")
                .absolute().right_0().top_0().w(px(4.)).h_full()
                .cursor(CursorStyle::ResizeLeftRight)
                .track_focus(&self.sessions_resize_focus)
                .role(Role::Splitter)
                .aria_label(self.t("workspace.resize_sessions"))
                .aria_numeric_value(width.into())
                .child(div().absolute().right_0().top_0().w(px(1.)).h_full()
                    .when(self.sessions_resize_focus.is_focused(window), |el| {
                        el.bg(pero_theme::UiAppearance::global(cx).palette.focus)
                    }))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.sessions_resize_focus.focus(window, cx);
                    if event.click_count == 2 {
                        this.preferences.layout.resize_sessions(
                            pero_contracts::workbench::LayoutPreferences::DEFAULT_SESSIONS_WIDTH.into());
                        this.save_preferences(this.preferences.clone(), cx);
                    } else {
                        this.resizing_sessions = true;
                    }
                    cx.stop_propagation();
                    cx.notify();
                }))
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    use pero_contracts::workbench::LayoutPreferences as L;
                    let available = f32::from(window.viewport_size().width) - this.layout.sidebar_width;
                    match event.keystroke.key.as_str() {
                        "left" => this.preferences.layout.resize_sessions_by(available, -20.),
                        "right" => this.preferences.layout.resize_sessions_by(available, 20.),
                        "home" => this.preferences.layout.resize_sessions(L::MIN_SESSIONS_WIDTH.into()),
                        "end" => this.preferences.layout.resize_sessions(L::MAX_SESSIONS_WIDTH.into()),
                        _ => return,
                    }
                    this.save_preferences(this.preferences.clone(), cx);
                    cx.stop_propagation();
                    cx.notify();
                }))
        )
    }
}
