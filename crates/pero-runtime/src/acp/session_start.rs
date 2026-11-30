//! Session handle and Host-facing start constructors.
use super::app_use::AppToolLoading;
use super::configuration::SupervisedPermission;
use super::AgentConfig;
use pero_contracts::context::ContextReference;
use pero_contracts::project_agent::prompt::ProjectAgentPrompt;
use pero_contracts::session_settings::SettingSelection;
use pero_contracts::HostEvent;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{mpsc::Sender, Arc, Mutex},
};
use tokio::sync::{mpsc, oneshot};

/// An authoritative rejection before this prompt crossed the ACP submission boundary.
/// This is not inferred from error text or from the absence of a turn-start event.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptRejection {
    WorkspaceLease,
}

pub enum SessionCommand {
    Science(super::science::ScienceRequest),
    TeamBoard(super::TeamBoardRead),
    McpSession { request: pero_contracts::mcp_session::McpSessionRequest, reply: Sender<HostEvent> },
    Prompt(String),
    PromptWithContext {
        text: String,
        context: Vec<ContextReference>,
    },
    Cancel,
    Model(String),
    Configure {
        id: String,
        value: String,
    },
    Authenticate(String),
    Close,
}
pub(super) type Permissions = Arc<Mutex<HashMap<String, oneshot::Sender<Option<String>>>>>;

#[derive(Default)]
pub struct SessionStartOptions {
    pub quiet_reconnect: bool,
    pub initial_settings: Vec<SettingSelection>,
    pub project_prompt: Option<ProjectAgentPrompt>,
    pub app_tool_loading: Option<AppToolLoading>,
    pub supervised_permission: Option<SupervisedPermission>,
}

pub struct SessionHandle {
    app_approvals: Arc<Mutex<super::mcp_session::AppApprovals>>,
    pub user_questions: Arc<super::QuestionInbox>,
    pub mcp_runtime: Arc<Mutex<pero_contracts::mcp_runtime::McpRuntimeSession>>,
    pub tx: mpsc::UnboundedSender<SessionCommand>,
    pub permissions: Permissions,
}

impl SessionHandle {
    pub(super) fn new(
        app_approvals: Arc<Mutex<super::mcp_session::AppApprovals>>,
        user_questions: Arc<super::QuestionInbox>,
        mcp_runtime: Arc<Mutex<pero_contracts::mcp_runtime::McpRuntimeSession>>,
        tx: mpsc::UnboundedSender<SessionCommand>,
        permissions: Permissions,
    ) -> Self {
        Self {
            app_approvals,
            user_questions,
            mcp_runtime,
            tx,
            permissions,
        }
    }

    pub fn revoke_mcp_binding(&self, binding: &str) {
        self.app_approvals.lock().unwrap().revoke(binding, &self.permissions);
    }
}

pub fn start(
    config: AgentConfig,
    cwd: PathBuf,
    thread: String,
    tx: Sender<HostEvent>,
) -> SessionHandle {
    super::session::start_with_workspace_access(config, cwd, thread, tx, true, None, None, false, SessionStartOptions::default())
}

/// A scoped Desktop conversation may use the Host-selected App Use endpoint.
pub fn start_app(
    config: AgentConfig,
    cwd: PathBuf,
    thread: String,
    tx: Sender<HostEvent>,
    endpoint: super::AppUseEndpoint,
) -> SessionHandle {
    super::session::start_with_workspace_access(config, cwd, thread, tx, true, Some(endpoint), None, false, SessionStartOptions::default())
}

/// The independent Worker supervisor already owns this checkout's write lease.
pub fn start_supervised(
    config: AgentConfig,
    cwd: PathBuf,
    thread: String,
    tx: Sender<HostEvent>,
    permission: SupervisedPermission,
) -> SessionHandle {
    let options = SessionStartOptions { supervised_permission: Some(permission), ..Default::default() };
    super::session::start_with_workspace_access(config, cwd, thread, tx, false, None, None, false, options)
}

/// Explicitly resume an existing ACP Session; never fall back to session/new.
pub fn resume_app(config:AgentConfig,cwd:PathBuf,thread:String,tx:Sender<HostEvent>,app_use:Option<super::AppUseEndpoint>,session_id:String)->SessionHandle {
    super::session::start_with_workspace_access(config,cwd,thread,tx,true,app_use,Some(session_id),false,SessionStartOptions::default())
}

/// Only an interactive Host with a mounted question UI opts into human input.
pub fn start_interactive(config:AgentConfig,cwd:PathBuf,thread:String,tx:Sender<HostEvent>,app_use:Option<super::AppUseEndpoint>,resume_id:Option<String>)->SessionHandle {
    start_interactive_configured(config,cwd,thread,tx,app_use,resume_id,SessionStartOptions::default())
}

/// Apply trusted inherited settings through the Agent's existing configuration
/// acknowledgement before exposing readiness or admitting a queued prompt.
pub fn start_interactive_configured(config:AgentConfig,cwd:PathBuf,thread:String,tx:Sender<HostEvent>,app_use:Option<super::AppUseEndpoint>,resume_id:Option<String>,options:SessionStartOptions)->SessionHandle {
    super::session::start_with_workspace_access(config,cwd,thread,tx,true,app_use,resume_id,true,options)
}

