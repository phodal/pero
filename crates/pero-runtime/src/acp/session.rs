use super::app_use::APP_TOOL_LOADING_CAPABILITY;
use super::configuration::{Configuration, SupervisedPermission};
use super::prompt::{
    project_prompt_blocks, prompt_blocks, PromptLayers, ReceiptMode, APP_USE_CONTEXT_CAPABILITY,
    HOST_PROMPT_CONTEXT_CAPABILITY, TURN_RECEIPT_CAPABILITY,
};
use super::{AgentConfig, AppToolLoading};
use agent_client_protocol::schema::{v1::*, ProtocolVersion};
use agent_client_protocol::{
    AcpAgent, AcpAgentConfig, Agent, Client, ConnectionTo, UntypedMessage,
};
use pero_contracts::context::ContextReference;
use pero_contracts::{
    composer_capabilities::AgentCapabilities,
    project_agent::prompt::ProjectAgentPrompt,
    session_settings::SettingSelection,
    usage::{SessionUsage, UsageCost},
    HostEvent,
};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    future::Future,
    path::PathBuf,
    sync::{mpsc::Sender, Arc, Mutex},
    time::Duration,
};
use tokio::sync::{mpsc, oneshot};

pub(super) const SETUP_TIMEOUT: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 45 });
const CANCEL_TIMEOUT: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 5 });
const MAX_DEFERRED_COMMANDS: usize = 16;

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
    pub fn revoke_mcp_binding(&self, binding: &str) {
        self.app_approvals.lock().unwrap().revoke(binding, &self.permissions);
    }
}

fn event(tx: &Sender<HostEvent>, thread: &str, kind: &str, text: impl Into<String>, data: Value) {
    let mut e = HostEvent::new(kind, None, text.into());
    e.thread_id = Some(thread.into());
    e.data = data;
    let _ = tx.send(e);
}

fn failure(message: &str) -> agent_client_protocol::Error {
    agent_client_protocol::Error::new(-32603, message)
}

pub fn start(
    config: AgentConfig,
    cwd: PathBuf,
    thread: String,
    tx: Sender<HostEvent>,
) -> SessionHandle {
    start_with_workspace_access(config, cwd, thread, tx, true, None, None, false, SessionStartOptions::default())
}

/// A scoped Desktop conversation may use the Host-selected App Use endpoint.
pub fn start_app(
    config: AgentConfig,
    cwd: PathBuf,
    thread: String,
    tx: Sender<HostEvent>,
    endpoint: super::AppUseEndpoint,
) -> SessionHandle {
    start_with_workspace_access(config, cwd, thread, tx, true, Some(endpoint), None, false, SessionStartOptions::default())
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
    start_with_workspace_access(config, cwd, thread, tx, false, None, None, false, options)
}

/// Explicitly resume an existing ACP Session; never fall back to session/new.
pub fn resume_app(config:AgentConfig,cwd:PathBuf,thread:String,tx:Sender<HostEvent>,app_use:Option<super::AppUseEndpoint>,session_id:String)->SessionHandle {
    start_with_workspace_access(config,cwd,thread,tx,true,app_use,Some(session_id),false,SessionStartOptions::default())
}

/// Only an interactive Host with a mounted question UI opts into human input.
pub fn start_interactive(config:AgentConfig,cwd:PathBuf,thread:String,tx:Sender<HostEvent>,app_use:Option<super::AppUseEndpoint>,resume_id:Option<String>)->SessionHandle {
    start_interactive_configured(config,cwd,thread,tx,app_use,resume_id,SessionStartOptions::default())
}

/// Apply trusted inherited settings through the Agent's existing configuration
/// acknowledgement before exposing readiness or admitting a queued prompt.
pub fn start_interactive_configured(config:AgentConfig,cwd:PathBuf,thread:String,tx:Sender<HostEvent>,app_use:Option<super::AppUseEndpoint>,resume_id:Option<String>,options:SessionStartOptions)->SessionHandle {
    start_with_workspace_access(config,cwd,thread,tx,true,app_use,resume_id,true,options)
}

fn start_with_workspace_access(
    config: AgentConfig,
    cwd: PathBuf,
    thread: String,
    tx: Sender<HostEvent>,
    acquire_workspace: bool,
    app_use: Option<super::AppUseEndpoint>,
    resume_id: Option<String>,
    interactive: bool,
    options: SessionStartOptions,
) -> SessionHandle {
    let (commands, rx) = mpsc::unbounded_channel();
    static NEXT_MCP_INCARNATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let incarnation = NEXT_MCP_INCARNATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let managed = config.managed_mcp.clone().unwrap_or_default();
    let mcp_runtime = Arc::new(Mutex::new(pero_contracts::mcp_runtime::McpRuntimeSession::new(
        config.id.clone(), thread.clone(), incarnation, managed.revision,
        config.mcp_server_names(),
    )));
    let runtime_snapshot = mcp_runtime.clone();
    let app_approvals = Arc::new(Mutex::new(super::mcp_session::AppApprovals::default()));
    let runtime_approvals = app_approvals.clone();
    let permissions: Permissions = Arc::default();
    let pending = permissions.clone();
    let user_questions = Arc::new(super::QuestionInbox::new(tx.clone(), thread.clone()));
    let questions = user_questions.clone();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("session runtime");
        let result = rt.block_on(run(
            config,
            cwd,
            thread.clone(),
            tx.clone(),
            rx,
            pending.clone(),
            runtime_approvals.clone(),
            acquire_workspace,
            app_use,
            resume_id,
            runtime_snapshot.clone(),
            questions.clone(),
            interactive,
            options,
        ));
        questions.clear();
        pending.lock().unwrap().clear();
        {
            let mut snapshot = runtime_snapshot.lock().unwrap();
            snapshot.close();
        }
        if let Err(error) = result {
            if error.contains("explicit credential, provider and model catalog required") {
                let mut notice =
                    HostEvent::message("session_error", None, super::registry::CREDENTIAL_REQUIRED);
                notice.thread_id = Some(thread.clone());
                let _ = tx.send(notice);
            } else {
                event(&tx, &thread, "session_error", error, Value::Null);
            }
        }
        event(&tx, &thread, "session_closed", "会话已关闭", Value::Null);
        // Pending snapshots may already be visible through settings. Publish their
        // terminal state too, after preserving the established error/closed ordering.
        super::mcp_runtime::publish(&runtime_snapshot.lock().unwrap(), &tx);
    });
    SessionHandle {
        app_approvals,
        user_questions,
        mcp_runtime,
        tx: commands,
        permissions,
    }
}

/// Queue commands rather than silently losing a follow-up or model change during a turn.
fn defer(
    command: SessionCommand,
    deferred: &mut VecDeque<SessionCommand>,
    tx: &Sender<HostEvent>,
    thread: &str,
) {
    if deferred.len() >= MAX_DEFERRED_COMMANDS {
        if let SessionCommand::TeamBoard(request) = command {
            request.finish(Err("unavailable"));
            return;
        }
        if let SessionCommand::Science(request) = command {
            request.reply(Err("Session command queue is full".into()));
            return;
        }
        if let SessionCommand::McpSession { request, reply } = &command {
            super::mcp_session::reply(reply, request, Err(pero_contracts::mcp_session::McpSessionError::Unavailable));
            return;
        }
        event(
            tx,
            thread,
            "command_rejected",
            "Session command queue is full",
            Value::Null,
        );
        return;
    }
    if matches!(
        command,
        SessionCommand::Prompt(_) | SessionCommand::PromptWithContext { .. }
    ) {
        event(
            tx,
            thread,
            "prompt_queued",
            "Message queued",
            json!({ "position": deferred.len() + 1 }),
        );
    }
    deferred.push_back(command);
}

/// Setup operations are bounded and remain interruptible even before a session exists.
async fn setup_request<T>(
    future: impl Future<Output = agent_client_protocol::Result<T>>,
    commands: &mut mpsc::UnboundedReceiver<SessionCommand>,
    deferred: &mut VecDeque<SessionCommand>,
    tx: &Sender<HostEvent>,
    thread: &str,
    label: &str,
) -> agent_client_protocol::Result<Option<T>> {
    let request = tokio::time::timeout(SETUP_TIMEOUT, future);
    tokio::pin!(request);
    loop {
        tokio::select! {
            result = &mut request => return result.map_err(|_| failure(&format!("{label} timed out")))?.map(Some),
            command = commands.recv() => match command {
                Some(SessionCommand::Close) | None => return Ok(None),
                Some(SessionCommand::Cancel) => return Err(agent_client_protocol::Error::request_cancelled()),
                Some(command) => defer(command, deferred, tx, thread),
            }
        }
    }
}

async fn run(
    config: AgentConfig,
    cwd: PathBuf,
    thread: String,
    tx: Sender<HostEvent>,
    mut commands: mpsc::UnboundedReceiver<SessionCommand>,
    permissions: Permissions,
    app_approvals: Arc<Mutex<super::mcp_session::AppApprovals>>,
    acquire_workspace: bool,
    app_use: Option<super::AppUseEndpoint>,
    resume_id: Option<String>,
    mcp_runtime: Arc<Mutex<pero_contracts::mcp_runtime::McpRuntimeSession>>,
    user_questions: Arc<super::QuestionInbox>,
    interactive: bool,
    options: SessionStartOptions,
) -> Result<(), String> {
    config.validate_mcp()?;
    let SessionStartOptions { mut initial_settings, project_prompt, app_tool_loading, quiet_reconnect, supervised_permission } = options;
    let project_prompt = project_prompt.as_ref().map(project_prompt_blocks).transpose()
        .map_err(|error| error.to_string())?;
    event(
        &tx,
        &thread,
        "session_connecting",
        format!("正在连接 {}", config.name),
        Value::Null,
    );
    // Resolve the explicit workspace argument after the user chooses a checkout.
    let args: Vec<_> = config
        .args
        .iter()
        .map(|arg| {
            if arg == "{workspace}" {
                cwd.to_string_lossy().into_owned()
            } else {
                arg.clone()
            }
        })
        .collect();
    let agent = AcpAgent::new(
        AcpAgentConfig::new(&config.command)
            .args(&args)
            .envs(config.env.clone())
            // The SDK inherits Host environment. Only the per-thread MCP header
            // belongs in the Agent; never inherit the token derivation key.
            .env("PERO_CONNECTORS_TOKEN", ""),
    );
    let observations = Arc::new(Mutex::new(super::mcp_runtime::Observations::new(mcp_runtime.clone())));
    let notification_observations = observations.clone();
    let model_api = Arc::new(Mutex::new(ModelApi::default()));
    let notification_models = model_api.clone();
    let configuration = Arc::new(Mutex::new(Configuration::default()));
    let notification_configuration = configuration.clone();
    let loading_history = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let notification_loading = loading_history.clone();
    let team_live = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let notify_team_live = team_live.clone();
    let notify_team_session = mcp_runtime.clone();
    let notify_tx = tx.clone();
    let notify_thread = thread.clone();
    let perm_tx = tx.clone();
    let perm_thread = thread.clone();
    let permission_requests = permissions.clone();
    let permission_scopes = app_approvals.clone();
    let permission_session = mcp_runtime.clone();
    let question_requests = user_questions.clone();
    let question_notifications = user_questions.clone();
    Client.builder()
        .on_receive_notification(
            async move |notification: UntypedMessage, _cx| {
                if notification.method == super::user_questions::CANCEL {
                    question_notifications.cancel(notification.params);
                    return Ok(());
                }
                if notification.method == "_pero/mcp/runtime" {
                    notification_observations.lock().unwrap().receive(notification.params, &notify_tx);
                    return Ok(());
                }
                if notification.method == super::team_board::CHANGE_METHOD {
                    if notify_team_live.load(std::sync::atomic::Ordering::Acquire) {
                        let state = notify_team_session.lock().unwrap();
                        if let Some(data) = super::team_board::invalidation(notification.params, &state) {
                            event(&notify_tx, &notify_thread, "team_board_changed", "", data);
                        }
                    }
                    return Ok(());
                }
                if notification.method != "session/update" { return Ok(()); }
                // The current typed schema removed legacy current_model_update. Preserve only
                // that known compatibility variant; modern notifications still use SDK validation.
                let update = if notification.params["update"]["sessionUpdate"] == "current_model_update" {
                    if !notification.params["sessionId"].is_string() || !notification.params["update"]["currentModelId"].is_string() {
                        return Err(agent_client_protocol::Error::invalid_params());
                    }
                    notification.params["update"].clone()
                } else {
                    let parsed: SessionNotification = serde_json::from_value(notification.params).map_err(agent_client_protocol::Error::into_internal_error)?;
                    if let SessionUpdate::UsageUpdate(usage) = &parsed.update {
                        let cost = usage.cost.as_ref().and_then(|cost| UsageCost::reported(cost.amount, cost.currency.clone()));
                        let usage = SessionUsage::reported_context(usage.used, usage.size, cost);
                        event(&notify_tx, &notify_thread, "session_usage", "", serde_json::to_value(usage).unwrap_or_default());
                    }
                    serde_json::to_value(parsed.update).unwrap_or_default()
                };
                // Host already restored the original conversation journal.
                // ACP load replay is historical content, not another live turn.
                if notification_loading.load(std::sync::atomic::Ordering::Acquire)
                    && matches!(update["sessionUpdate"].as_str(), Some("user_message_chunk" | "agent_message_chunk" | "agent_thought_chunk" | "tool_call" | "tool_call_update" | "plan")) {
                    return Ok(());
                }
                if update["sessionUpdate"] == "config_option_update" {
                    let advertised = ModelApi::from_session(&update);
                    *notification_models.lock().unwrap() = advertised;
                    let mut configuration = notification_configuration.lock().unwrap();
                    configuration.refresh(&update)?;
                    event(&notify_tx, &notify_thread, "configuration_changed", "", serde_json::to_value(&configuration.settings).unwrap_or_default());
                }
                if update["sessionUpdate"] == "current_mode_update" {
                    let mut configuration = notification_configuration.lock().unwrap();
                    configuration.mode_changed(update["currentModeId"].as_str().unwrap_or_default())?;
                    event(&notify_tx,&notify_thread,"configuration_changed","",serde_json::to_value(&configuration.settings).unwrap_or_default());
                }
                event(&notify_tx, &notify_thread, "session_update", "", update);
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |request: RequestPermissionRequest, responder, _connection| {
                let id = next_permission_id();
                let (answer, reply) = oneshot::channel();
                let mut data = serde_json::to_value(&request).unwrap_or_default();
                let binding = data["_meta"]["pero.mcpBinding"].as_str().map(str::to_owned);
                if binding.is_some() && permission_session.lock().unwrap().session_id.as_deref() != Some(request.session_id.to_string().as_str()) {
                    return responder.respond(RequestPermissionResponse::new(RequestPermissionOutcome::Cancelled));
                }
                permission_scopes.lock().unwrap().register(binding.as_deref(), &id, answer, &permission_requests);
                data["permission_id"] = json!(id);
                event(&perm_tx, &perm_thread, "permission", "需要授权", data);
                let selected = reply.await.ok().flatten();
                let pending = {
                    let mut requests = permission_requests.lock().unwrap();
                    requests.remove(&id);
                    requests.len()
                };
                permission_scopes.lock().unwrap().complete(binding.as_deref(), &id);
                let outcome = selected
                    .filter(|id| request.options.iter().any(|o| o.option_id.to_string() == *id))
                    .map(|id| RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(id)))
                    .unwrap_or(RequestPermissionOutcome::Cancelled);
                let result = responder.respond(RequestPermissionResponse::new(outcome));
                event(&perm_tx, &perm_thread, "permission_resolved", "", json!({"permission_id":id,"pending":pending}));
                result
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: super::user_questions::AskQuestions, responder, _connection| {
                super::user_questions::receive(question_requests.clone(), request, responder)
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_with(agent, move |connection: ConnectionTo<Agent>| async move {
            let mut deferred = VecDeque::new();
            let mut capabilities = json!({"_meta": {"pero.mcpRuntime": 1, "pero.mcpToolPolicy": 1, "pero.mcpSession": 1, "pero.scienceSession": 1}});
            if interactive {
                capabilities["_meta"][super::user_questions::CAPABILITY] = json!(1);
                capabilities["_meta"][super::team_board::LIVE_CAPABILITY] = json!(1);
            }
            if app_tool_loading.is_some() { capabilities["_meta"][APP_TOOL_LOADING_CAPABILITY] = json!(1); }
            let Some(initialized) = setup_request(
                connection.send_request(UntypedMessage::new("initialize", json!({
                    "protocolVersion": 1, "clientCapabilities": capabilities
                }))?).block_task(),
                &mut commands, &mut deferred, &tx, &thread, "Agent initialization",
            ).await? else { return Ok(()); };
            let negotiated = initialized["agentCapabilities"]["_meta"][super::mcp_runtime::CAPABILITY] == json!(1);
            user_questions.negotiate(interactive && initialized["agentCapabilities"]["_meta"][super::user_questions::CAPABILITY] == json!(1));
            mcp_runtime.lock().unwrap().observable = negotiated;
            config.validate_mcp_tool_policy_capability(
                initialized["agentCapabilities"]["_meta"][super::mcp::TOOL_POLICY_CAPABILITY] == json!(1),
            ).map_err(|message| failure(&message))?;
            const QUIET_LOAD: &str = "pero.quietLoad";
            let quiet_load_capable = initialized["agentCapabilities"]["_meta"][QUIET_LOAD] == json!(1);
            if quiet_reconnect && (resume_id.is_none() || !quiet_load_capable) {
                return Err(failure("This Harness cannot reconnect without resuming queued work; no session was opened"));
            }
            let team_task_details = initialized["agentCapabilities"]["_meta"][super::team_board::DETAIL_CAPABILITY] == json!(1);
            let team_board_negotiated = initialized["agentCapabilities"]["_meta"][super::team_board::CAPABILITY] == json!(1);
            let science_negotiated = initialized["agentCapabilities"]["_meta"][super::science::CAPABILITY] == json!(1);
            let mcp_session_negotiated = initialized["agentCapabilities"]["_meta"][super::mcp_session::CAPABILITY] == json!(1);
            let app_use_context_negotiated = initialized["agentCapabilities"]["_meta"][APP_USE_CONTEXT_CAPABILITY] == json!(1);
            let separate_host_context = initialized["agentCapabilities"]["_meta"][HOST_PROMPT_CONTEXT_CAPABILITY] == json!(1);
            let app_tool_loading = app_tool_loading.filter(|_| initialized["agentCapabilities"]["_meta"][APP_TOOL_LOADING_CAPABILITY] == json!(1));
            let receipt_mode = match (acquire_workspace, initialized["agentCapabilities"]["_meta"][TURN_RECEIPT_CAPABILITY] == json!(1)) {
                (false, _) => ReceiptMode::Disabled,
                (true, true) => ReceiptMode::Correlate,
                (true, false) => ReceiptMode::Record,
            };
            let initialized: InitializeResponse = serde_json::from_value(initialized).map_err(agent_client_protocol::Error::into_internal_error)?;
            if let Some(permission) = supervised_permission
                && let Some(mode) = permission.admit(initialized.agent_info.as_ref().map(|info| info.name.as_str()), config.gate_only()).map_err(|message| failure(message))? {
                initial_settings.push(SettingSelection { id: "permission".into(), value: mode.into() });
            }
            // Never start a session under a protocol version this client does not implement.
            if initialized.protocol_version != ProtocolVersion::V1 {
                return Err(failure("Agent negotiated an unsupported ACP protocol version"));
            }
            config.validate_mcp_capabilities(&initialized.agent_capabilities.mcp_capabilities)
                .map_err(|message| failure(&message))?;
            if app_use.as_ref().is_some_and(|endpoint| endpoint.required)
                && !initialized.agent_capabilities.mcp_capabilities.http {
                return Err(failure("This Agent cannot mount the App Agent Plugin: MCP HTTP support is required"));
            }
            if resume_id.is_some() && !initialized.agent_capabilities.load_session { return Err(failure("This Harness cannot resume existing ACP Sessions; no new Session was started")); }
            let auth_methods = initialized.auth_methods.clone();
            event(&tx, &thread, "agent_info", "", serde_json::to_value(&initialized).unwrap_or_default());
            let mut session_data = loop {
                let mut mcp_servers = config.mcp_servers.clone();
                if initialized.agent_capabilities.mcp_capabilities.http {
                    if let Some(endpoint) = &app_use {
                        mcp_servers.push(endpoint.server(&thread));
                        let mut snapshot = mcp_runtime.lock().unwrap();
                        if !snapshot.servers.iter().any(|server| server.server == "pero-app-use") {
                            snapshot.servers.push(pero_contracts::mcp_runtime::McpRuntimeServer {
                                server: "pero-app-use".into(), generation: 0,
                                status: pero_contracts::mcp_runtime::McpRuntimeStatus::Connecting, tools: vec![],
                            });
                        }
                    }
                }
                let (method, mut request) = if let Some(id) = &resume_id {
                    ("session/load",json!({"sessionId":id,"cwd":cwd,"mcpServers":mcp_servers}))
                } else { ("session/new",serde_json::to_value(NewSessionRequest::new(cwd.clone()).mcp_servers(mcp_servers)).map_err(agent_client_protocol::Error::into_internal_error)?) };
                if negotiated {
                    request["_meta"] = json!({"pero.mcpRuntime": {"revision": mcp_runtime.lock().unwrap().revision}});
                }
                if quiet_reconnect { request["_meta"][QUIET_LOAD] = json!(1); }
                if let Some(app_tool_loading) = &app_tool_loading {
                    request["_meta"][APP_TOOL_LOADING_CAPABILITY] = json!(app_tool_loading);
                }
                loading_history.store(resume_id.is_some(), std::sync::atomic::Ordering::Release);
                let result = setup_request(
                    connection.send_request(UntypedMessage::new(method, request)?).block_task(),
                    &mut commands, &mut deferred, &tx, &thread, "Session creation",
                ).await;
                loading_history.store(false, std::sync::atomic::Ordering::Release);
                match result {
                    Ok(Some(session)) => break session,
                    Ok(None) => return Ok(()),
                    Err(error) if error.code == ErrorCode::AuthRequired => {
                        event(&tx, &thread, "session_auth_required", error.to_string(), json!({ "authMethods": auth_methods }));
                        loop {
                            match commands.recv().await {
                                Some(SessionCommand::Authenticate(method_id)) => {
                                    match auth_methods.iter().find(|method| method.id().to_string() == method_id) {
                                        Some(AuthMethod::Agent(_)) => {},
                                        Some(AuthMethod::Terminal(_)) => {
                                            event(&tx, &thread, "session_auth_error", "This login method requires an interactive terminal", json!({ "methodId": method_id }));
                                            continue;
                                        },
                                        _ => {
                                            event(&tx, &thread, "session_auth_error", "Unknown authentication method", Value::Null);
                                            continue;
                                        },
                                    }
                                    let response = setup_request(
                                        connection.send_request(AuthenticateRequest::new(method_id)).block_task(),
                                        &mut commands, &mut deferred, &tx, &thread, "Agent authentication",
                                    ).await;
                                    match response {
                                        Ok(Some(_)) => break,
                                        Ok(None) => return Ok(()),
                                        Err(error) => event(&tx, &thread, "session_auth_error", error.to_string(), Value::Null),
                                    }
                                },
                                Some(SessionCommand::Close) | None => return Ok(()),
                                Some(SessionCommand::Cancel) => return Err(agent_client_protocol::Error::request_cancelled()),
                                Some(command) => defer(command, &mut deferred, &tx, &thread),
                            }
                        }
                    },
                    Err(error) => return Err(error),
                }
            };
            if let Some(id) = &resume_id {
                if session_data.get("sessionId").is_some_and(|value| value.as_str() != Some(id.as_str())) {
                    return Err(failure("Harness returned a different ACP session identity; no prompt was sent"));
                }
                session_data["sessionId"] = json!(id);
            }
            // Validate the standard fields without dropping legacy `models` from the raw response.
            let session: NewSessionResponse = serde_json::from_value(session_data.clone()).map_err(agent_client_protocol::Error::into_internal_error)?;
            let session_id = session.session_id.clone();
            user_questions.bind(session_id.to_string());
            observations.lock().unwrap().bind(session_id.to_string(), &tx);
            let snapshot = mcp_runtime.lock().unwrap().clone();
            let unavailable = snapshot.required_unavailable(&config.required_mcp_servers);
            if !unavailable.is_empty() {
                return Err(failure(&format!("Required MCP dependencies unavailable: {}. Check MCP settings and retry the conversation.", unavailable.join(", "))));
            }
            session_data["peroQuietLoad"] = json!(quiet_load_capable && initialized.agent_capabilities.load_session);
            session_data["peroMcp"] = serde_json::to_value(&snapshot).unwrap_or_default();
            // Session-ready is journaled and replayed on renderer reconnect;
            // initialization is transient, so carry its composer capabilities
            // in the retained session snapshot as well.
            session_data["peroCapabilities"] = serde_json::to_value(AgentCapabilities {
                science_session: science_negotiated,
                images: initialized.agent_capabilities.prompt_capabilities.image,
                embedded_context: initialized.agent_capabilities.prompt_capabilities.embedded_context,
            }).map_err(agent_client_protocol::Error::into_internal_error)?;
            configuration.lock().unwrap().refresh(&session_data)?;
            for inherited in initial_settings {
                let selector = configuration.lock().unwrap().clone();
                let (selection, request) = selector.request(&session_id, &inherited.id, &inherited.value)?;
                let Some(response) = setup_request(connection.send_request(request).block_task(),
                    &mut commands, &mut deferred, &tx, &thread, "Inherited session permission",
                ).await? else {return Ok(());};
                configuration.lock().unwrap().acknowledged(&mut session_data, response, &selection)?;
                configuration.lock().unwrap().retain(&inherited.id, &inherited.value).map_err(|message| failure(message))?;
            }
            session_data["peroSettings"] = serde_json::to_value(&configuration.lock().unwrap().settings).unwrap_or_default();
            *model_api.lock().unwrap() = ModelApi::from_session(&session_data);
            // The registry model seeds new sessions; load restores the Agent's saved choice.
            if resume_id.is_none() && let Some(model) = config.model.clone() {
                let selector = model_api.lock().unwrap().clone();
                let request = selector.request(&session_id, &model)?;
                let Some(response) = setup_request(
                    connection.send_request(request).block_task(),
                    &mut commands, &mut deferred, &tx, &thread, "Model selection",
                ).await? else { return Ok(()); };
                selector.apply_response(&mut session_data, response, &model)?;
                *model_api.lock().unwrap() = ModelApi::from_session(&session_data);
                configuration.lock().unwrap().refresh(&session_data)?;
                session_data["peroSettings"] = serde_json::to_value(&configuration.lock().unwrap().settings).unwrap_or_default();
            }
            configuration.lock().unwrap().retained().map_err(|message| failure(message))?;
            let team_board_available = interactive && team_board_negotiated &&
                configuration.lock().unwrap().settings.options.iter().any(|option| option.id == "team" && option.category == "team");
            if team_board_available {
                team_live.store(true, std::sync::atomic::Ordering::Release);
                session_data["peroTeamBoard"] = json!({"incarnation":mcp_runtime.lock().unwrap().incarnation,"details":team_task_details});
            } else if let Some(data) = session_data.as_object_mut() {
                data.remove("peroTeamBoard");
            }
            event(&tx, &thread, "session_ready", "会话已就绪", session_data.clone());
            let mut needs_authentication = false;
            loop {
                let command = if let Some(command) = deferred.pop_front() { Some(command) } else { commands.recv().await };
                match command {
                    Some(command @ (SessionCommand::Prompt(_) | SessionCommand::PromptWithContext { .. })) => {
                        let (text, context) = match command {
                            SessionCommand::Prompt(text) => (text, Vec::new()),
                            SessionCommand::PromptWithContext { text, context } => (text, context),
                            _ => unreachable!("matched prompt command"),
                        };
                        if let Err(message) = configuration.lock().unwrap().retained() { event(&tx, &thread, "session_error", message, Value::Null); continue; }
                        if needs_authentication {
                            event(&tx, &thread, "session_auth_required", "Provider authentication required", json!({ "authMethods": auth_methods }));
                            continue;
                        }
                        let _workspace_lease = if acquire_workspace {
                            match crate::workspace_lease::WorkspaceLease::acquire(&cwd) {
                                Ok(lease) => Some(lease),
                                Err(error) => {
                                    event(&tx, &thread, "session_error", error,
                                        json!({ "promptRejection": PromptRejection::WorkspaceLease }));
                                    continue;
                                },
                            }
                        } else { None };
                        // App Use syntax belongs only to the explicit Host-selected path.
                        // Ordinary and supervised Workers must receive the literal prompt.
                        let text = if app_use.is_some() {
                            text.strip_prefix("/app-use")
                                .filter(|_| text.len() == 8 || text.as_bytes().get(8).is_some_and(|c| c.is_ascii_whitespace()))
                                .map(|s| s.trim_start().to_string()).unwrap_or(text)
                        } else { text };
                        let layers = PromptLayers {
                            app_use: app_use.is_some() && initialized.agent_capabilities.mcp_capabilities.http,
                            tag_app_use: app_use_context_negotiated,
                            separate_host_context,
                            app_plugin: &config.session_instructions,
                            project: project_prompt.as_ref(),
                            memory: &config.memory_instructions,
                        };
                        let (request, receipt) = match prompt_blocks(text, context, &initialized.agent_capabilities.prompt_capabilities, layers)
                            .and_then(|assembly| assembly.into_request(session_id.clone(), receipt_mode)) {
                            Ok(prepared) => prepared,
                            Err(error) => { event(&tx, &thread, "session_error", error.to_string(), Value::Null); continue; },
                        };
                        event(&tx, &thread, "turn_started", "正在思考", Value::Null);
                        let changes = if acquire_workspace {
                            let workspace = cwd.clone(); let capture_thread = thread.clone();
                            let settings = std::env::var_os("PERO_SETTINGS_PATH").map(PathBuf::from);
                            if let Some(settings) = settings {
                                match tokio::task::spawn_blocking(move || crate::workspace_changes::ChangesStore::new(&settings).begin(&capture_thread,&workspace)).await {
                                    Ok(Ok(capture)) => capture,
                                    Ok(Err(error)) => {event(&tx,&thread,"workspace_changes_error",error,Value::Null);None},
                                    Err(error) => {event(&tx,&thread,"workspace_changes_error",error.to_string(),Value::Null);None},
                                }
                            } else {None}
                        } else {None};
                        if let Some(receipt) = receipt {
                            event(&tx, &thread, "acp_prompt_receipt", "", receipt);
                        }
                        let prompt = connection.send_request(request).block_task();
                        tokio::pin!(prompt);
                        let mut cancelled_at = None;
                        let result = loop {
                            tokio::select! {
                                result = &mut prompt => break result,
                                _ = tokio::time::sleep_until(cancelled_at.unwrap_or_else(tokio::time::Instant::now)), if cancelled_at.is_some() => {
                                    return Err(failure("Agent did not acknowledge cancellation; session closed"));
                                },
                                command = commands.recv() => match command {
                                    Some(SessionCommand::Science(request)) => super::science::dispatch(&connection, &session_id, science_negotiated, request),
                                    Some(SessionCommand::TeamBoard(request)) => super::team_board::dispatch(&connection, &session_id, team_board_available, team_task_details, mcp_runtime.clone(), request),
                                    Some(SessionCommand::Cancel) => {
                                        user_questions.clear();
                                        permissions.lock().unwrap().clear();
                                        deferred.retain(|command| !matches!(command, SessionCommand::Prompt(_) | SessionCommand::PromptWithContext { .. }));
                                        connection.send_notification(CancelNotification::new(session_id.clone()))?;
                                        cancelled_at.get_or_insert(tokio::time::Instant::now() + CANCEL_TIMEOUT);
                                    },
                                    Some(SessionCommand::Close) | None => {
                                        user_questions.clear();
                                        permissions.lock().unwrap().clear();
                                        connection.send_notification(CancelNotification::new(session_id.clone()))?;
                                        return Ok(());
                                    },
                                    Some(command) => defer(command, &mut deferred, &tx, &thread),
                                }
                            }
                        };
                        permissions.lock().unwrap().clear();
                        user_questions.clear();
                        if let Some(capture) = changes {
                            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|time|time.as_millis() as u64).unwrap_or(0);
                            match tokio::task::spawn_blocking(move || capture.finish(pero_contracts::workspace_changes::ChangeScope::Turn,now)).await {
                                Ok(Ok(summary)) => event(&tx,&thread,"workspace_changes","",json!({"changes":summary})),
                                outcome => event(&tx,&thread,"workspace_changes_error",format!("Workspace change tracking failed: {outcome:?}"),Value::Null),
                            }
                        }
                        // Completion is observable only after this turn releases write ownership.
                        drop(_workspace_lease);
                        match result {
                            Ok(response) => event(&tx, &thread, "turn_finished", format!("{:?}", response.stop_reason), serde_json::to_value(response).unwrap_or_default()),
                            Err(error) if error.code == ErrorCode::AuthRequired => {
                                needs_authentication = true;
                                let before = deferred.len();
                                deferred.retain(|command| !matches!(command, SessionCommand::Prompt(_) | SessionCommand::PromptWithContext { .. }));
                                if deferred.len() != before {
                                    event(&tx, &thread, "command_rejected", "Queued messages were not sent because provider authentication is required", json!({ "count": before - deferred.len() }));
                                }
                                event(&tx, &thread, "session_auth_required", error.to_string(), json!({ "authMethods": auth_methods }));
                            },
                            Err(error) => event(&tx, &thread, "session_error", error.to_string(), Value::Null),
                        }
                    },
                    Some(SessionCommand::Science(request)) => super::science::dispatch(&connection, &session_id, science_negotiated, request),
                    Some(SessionCommand::TeamBoard(request)) => super::team_board::dispatch(&connection, &session_id, team_board_available, team_task_details, mcp_runtime.clone(), request),
                    Some(SessionCommand::McpSession { request, reply }) => {
                        use pero_contracts::mcp_session::McpSessionError;
                        let target = request.target();
                        // The session's own App Use connection is not a user-managed
                        // settings entry, but its tool results still open in the row.
                        let own_app_use = request.server.as_deref() == Some("pero-app-use") && app_use.is_some();
                        let admitted = if request.server.as_ref().is_some_and(|name| !own_app_use && !super::mcp_session::managed(&config, name)) {
                            Err(McpSessionError::Denied)
                        } else { target.admit(&mcp_runtime.lock().unwrap(), mcp_session_negotiated).map(str::to_owned) };
                        let result = match admitted {
                            Err(error) => Err(error),
                            Ok(id) => {
                                let request_task = connection.send_request(UntypedMessage::new(super::mcp_session::METHOD, request.acp_params(&id))?).block_task();
                                let operation = async {
                                    // Interactive calls wait for the user's decision, just like a prompt.
                                    // The Agent owns the configured tool execution timeout after approval.
                                    if matches!(request.action, pero_contracts::mcp_session::McpSessionAction::Prepare | pero_contracts::mcp_session::McpSessionAction::Tool) {
                                        request_task.await
                                    } else {
                                        tokio::time::timeout(SETUP_TIMEOUT, request_task).await
                                            .map_err(|_| failure("MCP session operation timed out")).and_then(|result| result)
                                    }
                                };
                                tokio::pin!(operation);
                                let mut binding_closed = false;
                                // Revocation must not wait behind the operation it revokes,
                                // particularly while that operation is awaiting user approval.
                                let response = loop {
                                    tokio::select! {
                                        biased;
                                        command = commands.recv() => match command {
                                            Some(SessionCommand::McpSession { request: close, reply: close_reply })
                                                if matches!(close.action, pero_contracts::mcp_session::McpSessionAction::Close) => {
                                                let admitted = close.target().admit(&mcp_runtime.lock().unwrap(), mcp_session_negotiated).map(str::to_owned);
                                                let close_result = match admitted {
                                                    Err(error) => Err(error),
                                                    Ok(close_session) => {
                                                        if let Some(binding) = &close.binding {
                                                            app_approvals.lock().unwrap().revoke(binding, &permissions);
                                                        }
                                                        let close_result = setup_request(
                                                            connection.send_request(UntypedMessage::new(super::mcp_session::METHOD, close.acp_params(&close_session))?).block_task(),
                                                            &mut commands, &mut deferred, &tx, &thread, "MCP App close",
                                                        ).await;
                                                        match close_result {
                                                            Ok(Some(value)) => Ok(value),
                                                            _ => Err(McpSessionError::Unavailable),
                                                        }
                                                    }
                                                };
                                                let failed = close_result.is_err();
                                                if !failed && close.binding == request.binding { binding_closed = true; }
                                                super::mcp_session::reply(&close_reply, &close, close_result);
                                                if failed { break Err(failure("MCP App close failed")); }
                                            },
                                            Some(SessionCommand::Close) | None => break Ok(None),
                                            Some(SessionCommand::Cancel) => {
                                                permissions.lock().unwrap().clear();
                                                break Err(agent_client_protocol::Error::request_cancelled());
                                            },
                                            Some(command) => defer(command, &mut deferred, &tx, &thread),
                                        },
                                        result = &mut operation => break result.map(Some),
                                    }
                                };
                                match response {
                                    Ok(Some(value)) => target.admit(&mcp_runtime.lock().unwrap(), mcp_session_negotiated)
                                        .and_then(|_| super::mcp_session::project(&config, &request, value)),
                                    Ok(None) => {
                                        connection.send_notification(CancelNotification::new(session_id.clone()))?;
                                        super::mcp_session::reply(&reply, &request, Err(McpSessionError::Unavailable));
                                        return Ok(());
                                    },
                                    Err(_) => {
                                        // A successful binding close already cancelled precisely its own
                                        // operation. Do not cancel other bindings or their queued work.
                                        if !binding_closed {
                                            connection.send_notification(CancelNotification::new(session_id.clone()))?;
                                            deferred.retain(|command| {
                                                if let SessionCommand::McpSession { request, reply } = command {
                                                    super::mcp_session::reply(reply, request, Err(McpSessionError::Unavailable));
                                                    false
                                                } else { true }
                                            });
                                        }
                                        Err(McpSessionError::Unavailable)
                                    },
                                }
                            }
                        };
                        super::mcp_session::reply(&reply, &request, result);
                    },
                    Some(SessionCommand::Model(model)) => {
                        let selector = model_api.lock().unwrap().clone();
                        let request = match selector.request(&session_id, &model) {
                            Ok(request) => request,
                            Err(error) => { event(&tx, &thread, "session_error", error.to_string(), Value::Null); continue; },
                        };
                        let response = setup_request(
                            connection.send_request(request).block_task(),
                            &mut commands, &mut deferred, &tx, &thread, "Model selection",
                        ).await;
                        match response {
                            Ok(Some(response)) => match selector.apply_response(&mut session_data, response, &model) {
                                Ok(()) => {
                                    *model_api.lock().unwrap() = ModelApi::from_session(&session_data);
                                    configuration.lock().unwrap().refresh(&session_data)?;
                                    session_data["peroSettings"] = serde_json::to_value(&configuration.lock().unwrap().settings).unwrap_or_default();
                                    event(&tx, &thread, "model_changed", "模型已切换", session_data.clone());
                                },
                                Err(error) => event(&tx, &thread, "session_error", error.to_string(), Value::Null),
                            },
                            Ok(None) => return Ok(()),
                            Err(error) => event(&tx, &thread, "session_error", error.to_string(), Value::Null),
                        }
                    },
                    Some(SessionCommand::Configure { id, value }) => {
                        let selector = configuration.lock().unwrap().clone();
                        let (selection, request) = match selector.request(&session_id, &id, &value) {
                            Ok(request) => request,
                            Err(error) => { event(&tx,&thread,"session_error",error.to_string(),Value::Null); continue; },
                        };
                        match setup_request(connection.send_request(request).block_task(),
                            &mut commands,&mut deferred,&tx,&thread,"Session setting").await {
                            Ok(Some(response)) => {
                                let result = configuration.lock().unwrap().acknowledged(&mut session_data,response,&selection);
                                match result {
                                    Ok(()) => {
                                        *model_api.lock().unwrap() = ModelApi::from_session(&session_data);
                                        event(&tx,&thread,"configuration_changed","",serde_json::to_value(&configuration.lock().unwrap().settings).unwrap_or_default());
                                    },
                                    Err(error) => event(&tx,&thread,"session_error",error.to_string(),Value::Null),
                                }
                            },
                            Ok(None) => return Ok(()),
                            Err(error) => event(&tx,&thread,"session_error",error.to_string(),Value::Null),
                        }
                    },
                    Some(SessionCommand::Authenticate(method_id)) => {
                        if !needs_authentication {
                            event(&tx, &thread, "session_auth_error", "The session is already authenticated", Value::Null);
                            continue;
                        }
                        match auth_methods.iter().find(|method| method.id().to_string() == method_id) {
                            Some(AuthMethod::Agent(_)) => {},
                            Some(AuthMethod::Terminal(_)) => {
                                event(&tx, &thread, "session_auth_error", "This login method requires an interactive terminal", json!({ "methodId": method_id }));
                                continue;
                            },
                            _ => {
                                event(&tx, &thread, "session_auth_error", "Unknown authentication method", Value::Null);
                                continue;
                            },
                        }
                        let response = setup_request(
                            connection.send_request(AuthenticateRequest::new(method_id)).block_task(),
                            &mut commands, &mut deferred, &tx, &thread, "Agent authentication",
                        ).await;
                        match response {
                            Ok(Some(_)) => {
                                needs_authentication = false;
                                event(&tx, &thread, "session_authenticated", "Authentication complete; send a message to continue", json!({ "sessionId": session_id }));
                            },
                            Ok(None) => return Ok(()),
                            Err(error) => event(&tx, &thread, "session_auth_error", error.to_string(), Value::Null),
                        }
                    },
                    Some(SessionCommand::Cancel) => { permissions.lock().unwrap().clear(); user_questions.clear(); },
                    Some(SessionCommand::Close) | None => break,
                }
            }
            Ok(())
        })
        .await
        .map_err(|error| error.to_string())
}

#[derive(Clone, Default)]
enum ModelApi {
    Config {
        id: String,
        available: HashSet<String>,
    },
    Legacy {
        available: HashSet<String>,
    },
    #[default]
    Unavailable,
}

impl ModelApi {
    fn from_session(session: &Value) -> Self {
        if let Some(config) = session["configOptions"].as_array().and_then(|options| {
            options
                .iter()
                .find(|option| option["category"] == "model" || option["id"] == "model")
        }) {
            if let Some(id) = config["id"].as_str() {
                let mut available = HashSet::new();
                collect_model_options(&config["options"], &mut available);
                return Self::Config {
                    id: id.into(),
                    available,
                };
            }
        }
        if let Some(models) = session["models"]["availableModels"].as_array() {
            let available: HashSet<_> = models
                .iter()
                .filter_map(|model| model["modelId"].as_str().map(str::to_owned))
                .collect();
            if !available.is_empty() {
                return Self::Legacy { available };
            }
        }
        Self::Unavailable
    }

    fn request(
        &self,
        session_id: &SessionId,
        model: &str,
    ) -> agent_client_protocol::Result<UntypedMessage> {
        let advertised = match self {
            Self::Config { available, .. } | Self::Legacy { available } => {
                available.contains(model)
            }
            Self::Unavailable => false,
        };
        if !advertised {
            return Err(agent_client_protocol::Error::new(
                -32602,
                "Model is not advertised by this Agent",
            ));
        }
        match self {
            Self::Config { id, .. } => UntypedMessage::new(
                "session/set_config_option",
                SetSessionConfigOptionRequest::new(
                    session_id.clone(),
                    SessionConfigId::new(id.clone()),
                    SessionConfigValueId::new(model.to_owned()),
                ),
            ),
            Self::Legacy { .. } => UntypedMessage::new(
                "session/set_model",
                json!({ "sessionId": session_id, "modelId": model }),
            ),
            Self::Unavailable => unreachable!(),
        }
    }

    fn apply_response(
        &self,
        session: &mut Value,
        response: Value,
        model: &str,
    ) -> agent_client_protocol::Result<()> {
        match self {
            Self::Config { .. } => {
                let parsed: SetSessionConfigOptionResponse = serde_json::from_value(response)
                    .map_err(agent_client_protocol::Error::into_internal_error)?;
                session["configOptions"] = serde_json::to_value(parsed.config_options)
                    .map_err(agent_client_protocol::Error::into_internal_error)?;
            }
            Self::Legacy { .. } => {
                if !response.is_object() {
                    return Err(agent_client_protocol::Error::invalid_params());
                }
                session["models"]["currentModelId"] = json!(model);
            }
            Self::Unavailable => return Err(agent_client_protocol::Error::invalid_params()),
        }
        Ok(())
    }
}

fn collect_model_options(options: &Value, available: &mut HashSet<String>) {
    if let Some(options) = options.as_array() {
        for option in options {
            if let Some(value) = option["value"].as_str() {
                available.insert(value.to_owned());
            }
            collect_model_options(&option["options"], available);
        }
    }
}

fn next_permission_id() -> String {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    format!(
        "permission-{}",
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )
}

#[cfg(test)]
#[path = "../../../../tests/runtime/acp_lifecycle.rs"]
mod lifecycle_tests;
