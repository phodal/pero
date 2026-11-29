//! Cloud-owned tasks. The main-process adapter owns HTTP and credentials.
use crate::app::Workbench;
use crate::workspace::WorkbenchPage;
use gpui_kit::{
    component::input::{EditorState, InputEvent, InputState},
    *,
};
use pero_contracts::HostEvent;
use serde_json::{Value, json};

pub(crate) struct RemoteState {
    pub data: Value,
    #[cfg(all(feature = "native", target_os = "macos"))]
    pub(crate) browser_share: crate::native_chrome_relay::CloudBrowserView,
    #[cfg(all(feature = "native", target_os = "macos"))]
    pub(crate) run_desktop: crate::native_run_desktop::RunDesktopPanel,
    pub connection: crate::remote_connection::ConnectionForm,
    seen_connection: bool,
    pub creating: bool,
    pub(crate) creation_request_id: String,
    pub(crate) target_worker: Option<String>,
    pub(crate) inspected_worker: Option<String>,
    pub(crate) expanded_worker_server: Option<[String; 4]>,
    pub(crate) submitting: bool,
    pub search: Entity<InputState>,
    pub title: Entity<InputState>,
    pub prompt: Entity<EditorState>,
    pub acceptance: Entity<EditorState>,
    pub project: Entity<InputState>,
    pub workspace: Entity<InputState>,
    pub(crate) agent: Option<String>,
    pub(crate) confirm_cancel: Option<String>,
    pub(crate) form_error: Option<&'static str>,
    pub(crate) filter: usize,
    pub(crate) technical: bool,
    pub(crate) public_contributions: bool,
    _subscriptions: Vec<Subscription>,
}

impl RemoteState {
    pub fn new(window: &mut Window, cx: &mut Context<Workbench>) -> Self {
        let search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(pero_contracts::i18n::text("en", "project.search_tasks"))
        });
        let title = cx.new(|cx| InputState::new(window, cx));
        let prompt = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .soft_wrap(true)
        });
        let acceptance = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .soft_wrap(true)
        });
        let project = cx.new(|cx| InputState::new(window, cx).default_value("default"));
        let workspace = cx.new(|cx| InputState::new(window, cx).default_value("default"));
        let mut subscriptions = vec![];
        for input in [&search, &title, &workspace] {
            subscriptions.push(cx.subscribe(input, |_, _, _: &InputEvent, cx| cx.notify()));
        }
        subscriptions.push(cx.subscribe(&project, |_, _, _: &InputEvent, cx| cx.notify()));
        for input in [&prompt, &acceptance] {
            subscriptions.push(cx.subscribe(input, |_, _, _: &InputEvent, cx| cx.notify()));
        }
        Self {
            connection: crate::remote_connection::ConnectionForm::new(window, cx),
            seen_connection: false,
            data: json!({"configured":false,"loading":false,"tasks":[],"workers":[],"detail":null}),
            #[cfg(all(feature = "native", target_os = "macos"))]
            browser_share: Default::default(),
            #[cfg(all(feature = "native", target_os = "macos"))]
            run_desktop: Default::default(),
            creating: false,
            creation_request_id: String::new(),
            target_worker: None,
            inspected_worker: None,
            expanded_worker_server: None,
            submitting: false,
            search,
            title,
            prompt,
            acceptance,
            project,
            workspace,
            agent: None,
            confirm_cancel: None,
            form_error: None,
            filter: 2,
            technical: false,
            public_contributions: false,
            _subscriptions: subscriptions,
        }
    }
    pub(crate) fn loading(&self) -> bool {
        self.data["loading"].as_bool().unwrap_or(false)
    }
    pub(crate) fn configured(&self) -> bool {
        self.data["configured"].as_bool().unwrap_or(false)
    }
    pub(crate) fn tasks(&self) -> &[Value] {
        self.data["tasks"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    pub(crate) fn workers(&self) -> &[Value] {
        self.data["workers"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    pub(crate) fn operator(&self) -> bool {
        string(&self.data["identity"], "role") == "operator"
    }
    pub(crate) fn client(&self) -> bool {
        string(&self.data["identity"], "role") == "client"
    }
    pub(crate) fn mine(&self, task: &Value) -> bool {
        let principal = string(&self.data["identity"], "id");
        !principal.is_empty() && string(&task["claimed_by"], "id") == principal
    }
    pub(crate) fn repositories(&self) -> &[Value] {
        self.data["github"]["repositories"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    pub(crate) fn task_visible(&self, task: &Value) -> bool {
        if !self.client() {
            return true;
        }
        match self.filter {
            0 => {
                string(&task["claimed_by"], "id").is_empty()
                    && dispatchable(task)
                    && !source_closed(task)
            }
            1 => self.mine(task),
            _ => true,
        }
    }
    #[cfg(target_family = "wasm")]
    pub fn snapshot(&self, cx: &App) -> Value {
        json!({"state":self.data,"creating":self.creating,"confirm_cancel":self.confirm_cancel,
            "connection_editing":self.connection.editing,"connection_url":self.connection.url.read(cx).value().as_ref(),
            "connection_mode":self.connection.mode,
            "title":self.title.read(cx).value().as_ref(),"prompt":self.prompt.read(cx).value().as_ref(),
            "acceptance":self.acceptance.read(cx).value().as_ref(),
            "project":self.project.read(cx).value().as_ref(),"workspace":self.workspace.read(cx).value().as_ref(),
            "agent":self.agent,"target_worker":self.target_worker,"form_error":self.form_error,"filter":self.filter,"search":self.search.read(cx).value().as_ref()})
    }
}

pub(crate) fn string<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("")
}

pub(crate) fn observed_source(task: &Value) -> &Value {
    if task["latest_source"].is_object() {
        &task["latest_source"]
    } else {
        &task["source"]
    }
}
pub(crate) fn source_closed(task: &Value) -> bool {
    matches!(string(observed_source(task), "state"), "closed" | "missing")
}
pub(crate) fn source_changed(task: &Value) -> bool {
    let frozen = string(&task["source"], "revision");
    let latest = string(observed_source(task), "revision");
    !frozen.is_empty() && !latest.is_empty() && frozen != latest
}
pub(crate) fn source_label(task: &Value) -> String {
    let source = observed_source(task);
    match string(source, "kind") {
        "github" => format!(
            "{} #{}",
            string(source, "repository"),
            source["issue_number"].as_u64().unwrap_or(0)
        ),
        "roadmap" => format!("ROADMAP · L{}", source["line"].as_u64().unwrap_or(0)),
        _ => String::new(),
    }
}
pub(crate) fn source_context(task: &Value) -> String {
    observed_source(task)["headings"]
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" / ")
        })
        .unwrap_or_default()
}
pub(crate) fn task_tags(task: &Value) -> &[Value] {
    observed_source(task)["tags"]
        .as_array()
        .or_else(|| task["tags"].as_array())
        .map(Vec::as_slice)
        .unwrap_or(&[])
}
pub(crate) fn dispatchable(task: &Value) -> bool {
    matches!(
        string(task, "state"),
        "draft" | "succeeded" | "failed" | "cancelled"
    )
}

/// Display the observed event content without promoting Agent output to acceptance.
pub(crate) fn remote_event_summary(event: &Value) -> String {
    let data = &event["data"];
    for text in [
        string(event, "text"),
        string(data, "text"),
        string(&data["content"], "text"),
        string(data, "summary"),
    ] {
        if !text.is_empty() {
            return text.to_string();
        }
    }
    match (string(data, "title"), string(data, "status")) {
        ("", status) => status.to_string(),
        (title, "") => title.to_string(),
        (title, status) => format!("{title} · {status}"),
    }
}

impl Workbench {
    pub fn receive_remote(&mut self, event: &HostEvent, cx: &mut Context<Self>) -> bool {
        if event.kind == "remote_open" {
            self.navigate(WorkbenchPage::Tasks, cx);
            self.selected_project = None;
            self.project_tab = crate::projects::ProjectTab::Tasks;
            self.remote.connection.editing = false;
            self.remote.public_contributions = false;
            self.sync_follow(cx);
            if event.text != "desktop_login" {
                self.command(json!({"action":"remote_refresh"}), cx);
            }
            cx.notify();
            return true;
        }
        if event.kind != "remote_state" {
            return false;
        }
        let was_authenticating = self.remote.data["connection"]["authenticating"]
            .as_bool()
            .unwrap_or(false);
        if self.remote.data["selected_task_id"] != event.data["selected_task_id"]
            && !self.remote.submitting
        {
            self.remote.target_worker = None;
        }
        let account_changed = self.remote.data["connection"]["url"] != event.data["connection"]["url"]
            || self.remote.data["identity"] != event.data["identity"]
            || self.remote.data["configured"] != event.data["configured"];
        if account_changed {
            self.reset_project_deliveries();
        }
        self.remote.data = event.data.clone();
        self.reconcile_project_selection(cx);
        if account_changed && self.project_tab == crate::projects::ProjectTab::Deliveries {
            self.load_project_deliveries(cx);
        }
        if !self.remote.loading() {
            self.task_more_pending = false;
        }
        if !self.remote.configured() {
            self.contribution.requested = false;
            self.contribution.data = Default::default();
        } else if self.remote.client() && !self.contribution.requested {
            self.contribution.requested = true;
            self.remote.public_contributions = false;
            self.command(json!({"action":"remote_contribution_refresh"}), cx);
        }
        if was_authenticating
            && !self.remote.data["connection"]["authenticating"]
                .as_bool()
                .unwrap_or(false)
            && self.remote.configured()
            && self.remote.data["error"].is_null()
            && self.remote.data["identity"].is_object()
        {
            self.remote.connection.editing = false;
        }
        if !self.remote.seen_connection && self.remote.configured() {
            self.remote.seen_connection = true;
            self.sync_follow(cx);
        }
        if !self.remote.loading() && self.remote.connection.submitting {
            self.remote.connection.submitting = false;
            if self.remote.data["error"].is_null()
                && self.remote.configured()
                && self.remote.data["identity"].is_object()
            {
                self.remote.connection.editing = false;
            }
        }
        if !self.remote.loading() && self.remote.submitting {
            self.remote.submitting = false;
            if self.remote.data["error"].is_null() {
                if self.remote.creating && self.navigation.page() == WorkbenchPage::Tasks {
                    let id = self.remote.data["selected_task_id"]
                        .as_str()
                        .map(str::to_owned);
                    self.record_task_selection(id);
                }
                self.remote.creating = false;
            }
        }
        let selected = self.remote.data["selected_task_id"].as_str();
        if self
            .remote
            .confirm_cancel
            .as_deref()
            .is_some_and(|id| Some(id) != selected)
        {
            self.remote.confirm_cancel = None;
        }
        cx.notify();
        true
    }
    pub(crate) fn remote_agent(&self, cx: &App) -> String {
        self.remote
            .agent
            .clone()
            .or_else(|| {
                let chat = self.chat.read(cx);
                chat.agents.get(chat.agent_index).map(|a| a.id.clone())
            })
            .unwrap_or_else(|| "codex".into())
    }
    pub(crate) fn create_remote(&mut self, cx: &mut Context<Self>) {
        if !self.remote.configured()
            || !(self.remote.operator() || self.remote.client())
            || self.remote.loading()
            || self.remote.submitting
        {
            return;
        }
        let title = self.remote.title.read(cx).value().trim().to_string();
        let prompt = self.remote.prompt.read(cx).value().trim().to_string();
        let acceptance = self.remote.acceptance.read(cx).value().trim().to_string();
        let project = self.remote.project.read(cx).value().trim().to_string();
        let workspace = self.remote.workspace.read(cx).value().trim().to_string();
        if title.is_empty()
            || prompt.is_empty()
            || acceptance.is_empty()
            || project.is_empty()
            || workspace.is_empty()
        {
            self.remote.form_error = Some("remote.required");
            cx.notify();
            return;
        }
        if title.chars().count() > 200
            || prompt.chars().count() > 64000
            || acceptance.chars().count() > 16000
            || project.len() > 128
            || workspace.len() > 128
        {
            self.remote.form_error = Some("remote.too_long");
            cx.notify();
            return;
        }
        self.remote.form_error = None;
        self.remote.submitting = true;
        self.command(
            json!({"action":"remote_create","title":title,"prompt":prompt,"acceptance":acceptance,
            "project_id":project,"workspace_key":workspace,"agent_id":self.remote_agent(cx),"request_id":self.remote.creation_request_id}),
            cx,
        );
    }
    pub(crate) fn composer_remote_project(&self, cx: &App) -> Option<String> {
        if self.remote.creating || self.remote.submitting || self.remote.loading() || !self.remote.configured() { return None; }
        let chat = self.chat.read(cx);
        let conversation = chat.active_chat.and_then(|i| chat.chats.get(i));
        let project = if self.project_agent_active() {
            self.current_project(cx)?
        } else {
            let conversation = conversation?;
            if conversation.scope.is_some() {return None;}
            let mut candidates = self.project_catalog(cx).into_iter().filter(|p| {
                if let Some(binding) = &conversation.project_agent { p.research_id() == Some(binding.project_id.as_str()) }
                else { p.contains_workspace(&conversation.workspace) && p.shared_id.is_some() }
            });
            let first = candidates.next()?;
            if candidates.any(|p| p.shared_id != first.shared_id) { return None; }
            first
        };
        let id = project.shared_id?;
        (self.remote.operator() || self.remote.client() && self.remote.data["identity"]["projects"]
            .as_array().is_some_and(|projects| projects.iter().any(|p| p.as_str() == Some(&id)))).then_some(id)
    }

    pub(crate) fn prepare_composer_task(&mut self, project: &str, prompt: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.composer_remote_project(cx).as_deref() != Some(project) {
            self.error = Some(self.t("composer.target_changed").into());
            return;
        }
        self.local_roadmap.show_cloud = true;
        self.remote.connection.editing = false;
        self.remote.public_contributions = false;
        self.navigate(WorkbenchPage::Tasks, cx);
        self.start_remote_form(window, cx);
        self.remote.project.update(cx, |input, cx| input.set_value(project.to_string(), window, cx));
        self.remote.prompt.update(cx, |input, cx| input.set_value(prompt.to_string(), window, cx));
    }

    pub(crate) fn start_remote_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remote
            .title
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.remote
            .prompt
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.remote
            .acceptance
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.remote.creation_request_id = uuid::Uuid::new_v4().to_string();
        self.remote.target_worker = None;
        self.remote.creating = true;
        if self.remote.client() {
            if let Some(project) = self.remote.data["identity"]["projects"]
                .as_array()
                .and_then(|v| v.first())
                .and_then(Value::as_str)
                .map(str::to_owned)
            {
                self.remote
                    .project
                    .update(cx, |input, cx| input.set_value(project, window, cx));
            }
        }
        self.remote.submitting = false;
        self.remote.form_error = None;
        self.remote.confirm_cancel = None;
        let focus = self.remote.title.focus_handle(cx);
        window.focus(&focus, cx);
        cx.notify();
    }
}
