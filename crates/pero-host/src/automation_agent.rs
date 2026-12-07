//! Automation admission into the existing ACP owner; no replay or execution loop.
use super::Manager;
use pero_contracts::{HostCommand, HostEvent};
use pero_runtime::acp::{self, AgentConfig, SessionCommand};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{path::{Path, PathBuf}, sync::mpsc};

/// Safe to persist. Credentials and executable arguments stay in process memory.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationSnapshot {
    pub agent_id: String,
    pub workspace: PathBuf,
    pub configuration_digest: String,
    pub model: Option<String>,
    pub permission_policy: &'static str,
    pub app_use: bool,
}

pub struct AutomationAdmission {
    pub snapshot: AutomationSnapshot,
    config: AgentConfig,
}

#[derive(Debug)]
pub enum AutomationStartError {
    /// No ACP process/session was created by this invocation.
    NotStarted(String),
    /// Process creation has crossed the boundary; never resubmit automatically.
    Unknown(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AutomationReceiptKind {
    Ready { session_id: Option<String> },
    TurnStarted,
    NotStarted { reason: acp::PromptRejection },
    TurnFinished { stop_reason: Option<String> },
    PermissionDenied,
    AuthenticationRequired,
    SessionError,
    SessionClosed,
}

#[derive(Clone, Debug)]
pub struct AutomationReceipt {
    pub execution_id: String,
    pub kind: AutomationReceiptKind,
    pub material_analysis: Option<String>,
}

fn receipt(event: &HostEvent) -> Option<AutomationReceipt> {
    let kind = match event.kind.as_str() {
        "session_ready" => AutomationReceiptKind::Ready {
            session_id: event.data.get("sessionId").and_then(|v| v.as_str()).map(str::to_owned),
        },
        "turn_started" => AutomationReceiptKind::TurnStarted,
        "turn_finished" => AutomationReceiptKind::TurnFinished {
            stop_reason: event.data.get("stopReason").and_then(|v| v.as_str()).map(str::to_owned),
        },
        "permission" => AutomationReceiptKind::PermissionDenied,
        "session_auth_required" | "session_auth_error" => AutomationReceiptKind::AuthenticationRequired,
        "session_error" => match event.data.get("promptRejection")
            .and_then(|value| serde_json::from_value::<acp::PromptRejection>(value.clone()).ok()) {
                Some(reason) => AutomationReceiptKind::NotStarted { reason },
                None => AutomationReceiptKind::SessionError,
            },
        "session_closed" => AutomationReceiptKind::SessionClosed,
        _ => return None,
    };
    Some(AutomationReceipt { execution_id: event.thread_id.clone()?, kind, material_analysis: None })
}

impl Manager {
    /// UI defaults only; execution still admits an explicit, frozen workspace.
    pub fn automation_context(&self) -> serde_json::Value {
        serde_json::json!({
            "workspace": self.workspace,
            "agents": self.agents.iter().map(|agent| serde_json::json!({
                "id": agent.id, "name": agent.name, "available": agent.available()
            })).collect::<Vec<_>>()
        })
    }

    pub fn automation_admit(&self, agent_id: &str, workspace: &Path) -> Result<AutomationAdmission, String> {
        if !workspace.is_absolute() { return Err("Automation workspace must be absolute".into()); }
        let workspace = workspace.canonicalize().map_err(|_| "Automation workspace is unavailable")?;
        if !workspace.is_dir() { return Err("Automation workspace must be a directory".into()); }
        let agent = self.agents.iter().find(|agent| agent.id == agent_id && agent.available())
            .ok_or("Automation Agent is not installed")?;
        let configuration = self.load_mcp_configuration(agent)
            .and_then(|configuration| { configuration.validate(&agent.mcp_server_names())?; Ok(configuration) })
            .map_err(|_| "Automation MCP settings are unavailable or invalid")?;
        let mut config = agent.with_managed_mcp(&configuration);
        // Freeze PATH resolution as part of admission, not at later process start.
        let executable = Path::new(&config.command);
        let executable = if executable.is_absolute() { executable.to_path_buf() } else {
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .map(|directory| directory.join(executable)).find(|path| path.is_file())
                .ok_or("Automation Agent executable is unavailable")?
        };
        config.command = executable.canonicalize().map_err(|_| "Automation Agent executable is unavailable")?
            .to_string_lossy().into_owned();
        let bytes = serde_json::to_vec(&config).map_err(|_| "Automation configuration cannot be frozen")?;
        let snapshot = AutomationSnapshot {
            agent_id: config.id.clone(), workspace,
            configuration_digest: format!("{:x}", Sha256::digest(bytes)),
            model: config.model.clone(), permission_policy: "deny", app_use: false,
        };
        Ok(AutomationAdmission { snapshot, config })
    }

    /// Caller must durably reserve execution_id and snapshot before invoking this.
    pub fn automation_start(&mut self, execution_id: String, mut admission: AutomationAdmission, prompt: String, material_analysis: bool)
        -> Result<(), AutomationStartError>
    {
        use AutomationStartError::{NotStarted, Unknown};
        if execution_id.is_empty() || execution_id.len() > 128 || prompt.is_empty() || prompt.len() > 1_000_000 {
            return Err(NotStarted("Invalid frozen Automation execution".into()));
        }
        self.sessions.retain(|_, session| !session.tx.is_closed());
        if self.automation_threads.contains(&execution_id) {
            return Err(Unknown("Automation identity was already reserved; reconcile it without replay".into()));
        }
        if self.sessions.len() >= 16 || self.sessions.contains_key(&execution_id) {
            return Err(NotStarted("Automation execution already exists or capacity is full".into()));
        }
        let current = self.automation_admit(&admission.snapshot.agent_id, &admission.snapshot.workspace).map_err(NotStarted)?;
        if current.snapshot.configuration_digest != admission.snapshot.configuration_digest {
            return Err(NotStarted("Automation configuration changed after admission".into()));
        }
        if material_analysis {
            // Source analysis takes a frozen prompt and returns proposals through
            // Host validation. It needs no configured MCP server.
            admission.config.mcp_servers.clear();
            admission.config.managed_mcp = None;
        }
        let (events_tx, events_rx) = mpsc::channel();
        let handle = acp::start(admission.config, admission.snapshot.workspace.clone(), execution_id.clone(), events_tx);
        let commands = handle.tx.clone();
        let permissions = handle.permissions.clone();
        self.sessions.insert(execution_id.clone(), handle);
        self.automation_threads.insert(execution_id.clone());
        let observations = self.automation_tx.clone();
        let journal = self.tx.clone();
        std::thread::spawn(move || {
            let mut analysis = String::new();
            for event in events_rx {
                if material_analysis && event.kind == "session_update"
                    && event.data["sessionUpdate"] == "agent_message_chunk"
                    && let Some(text) = event.data["content"]["text"].as_str()
                    && analysis.len() <= 32_768
                {
                    if analysis.len().saturating_add(text.len()) <= 32_768 {
                        analysis.push_str(text);
                    } else {
                        // Mark an oversized output as invalid without retaining the rest.
                        analysis = "!".repeat(32_769);
                    }
                }
                if event.kind == "permission" {
                    // Same response owner as interactive Host permissions; None denies.
                    for (_, answer) in permissions.lock().unwrap().drain() { let _ = answer.send(None); }
                }
                if let Some(mut observation) = receipt(&event) {
                    if material_analysis && event.kind == "turn_finished" && analysis.len() <= 32_768 {
                        observation.material_analysis = Some(std::mem::take(&mut analysis));
                    }
                    if observations.send(observation).is_err() {
                        let _ = commands.send(SessionCommand::Cancel);
                        let _ = commands.send(SessionCommand::Close);
                    }
                }
                if matches!(event.kind.as_str(), "turn_finished" | "session_error" | "session_auth_required" | "session_auth_error") {
                    let _ = commands.send(SessionCommand::Close);
                }
                let closed = event.kind == "session_closed";
                let _ = journal.send(event);
                if closed { break; }
            }
        });
        let mut created = HostEvent::new("session_created", None, String::new());
        created.thread_id = Some(execution_id.clone());
        created.data = serde_json::json!({"agent":admission.snapshot.agent_id,"workspace":admission.snapshot.workspace,"automation":true});
        let _ = self.tx.send(created);
        self.sessions[&execution_id].tx.send(SessionCommand::Prompt(prompt))
            .map_err(|_| Unknown("Automation session closed during prompt submission".into()))
    }

    /// Cancellation is a request, not a stopped-process or rollback receipt.
    pub fn automation_cancel(&self, execution_id: &str) -> Result<(), String> {
        if !self.automation_threads.contains(execution_id) { return Err("Unknown Automation execution".into()); }
        let session = self.sessions.get(execution_id).ok_or("Automation session unavailable; reconciliation required")?;
        session.permissions.lock().unwrap().clear();
        session.tx.send(SessionCommand::Cancel).map_err(|_| "Automation cancellation outcome unknown".into())
    }

    /// Owner-side gate only. Absence after restart is not proof about external effects;
    /// the operator must separately attest to stopped execution and checked effects.
    pub fn automation_reconciliation_admit(&self, execution_id: &str) -> Result<(), String> {
        if !self.automation_threads.contains(execution_id) {
            return Err("Unknown Automation execution".into());
        }
        if self.sessions.get(execution_id).is_some_and(|session| !session.tx.is_closed()) {
            return Err("Original Automation session is still live; request cancellation and wait for closure".into());
        }
        Ok(())
    }

    /// Restore reservations from the transactional store, never from chat replay.
    /// This protects frozen threads from interactive mutation; it starts no work.
    pub fn automation_restore_execution(&mut self, execution_id: String) {
        self.automation_threads.insert(execution_id);
    }

    pub fn take_automation_events(&mut self) -> Option<mpsc::Receiver<AutomationReceipt>> {
        self.automation_rx.take()
    }

    pub(super) fn automation_owns_command(&self, command: &HostCommand) -> bool {
        let thread = match command {
            HostCommand::NewSession { thread_id, .. } | HostCommand::Prompt { thread_id, .. }
            | HostCommand::Cancel { thread_id } | HostCommand::Close { thread_id }
            | HostCommand::ReconnectSession { thread_id }
            | HostCommand::Delete { thread_id } | HostCommand::Permission { thread_id, .. }
            | HostCommand::Model { thread_id, .. } | HostCommand::Configure { thread_id, .. }
            | HostCommand::Authenticate { thread_id, .. } => thread_id,
            _ => return false,
        };
        self.automation_threads.contains(thread)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipts_use_protocol_fields_not_agent_text() {
        let mut event = HostEvent::new("turn_finished", None, "cancelled PASS verified".into());
        event.thread_id = Some("reserved".into());
        assert_eq!(receipt(&event).unwrap().kind, AutomationReceiptKind::TurnFinished { stop_reason: None });
        event.data = serde_json::json!({"stopReason":"end_turn"});
        assert_eq!(receipt(&event).unwrap().kind, AutomationReceiptKind::TurnFinished { stop_reason: Some("end_turn".into()) });
        event.kind = "session_error".into();
        event.text = "Workspace is busy; prompt not started".into();
        event.data = serde_json::Value::Null;
        assert_eq!(receipt(&event).unwrap().kind, AutomationReceiptKind::SessionError);
        event.data = serde_json::json!({"promptRejection":"unknown_reason"});
        assert_eq!(receipt(&event).unwrap().kind, AutomationReceiptKind::SessionError);
        event.data = serde_json::json!({"promptRejection":acp::PromptRejection::WorkspaceLease});
        assert_eq!(receipt(&event).unwrap().kind, AutomationReceiptKind::NotStarted { reason: acp::PromptRejection::WorkspaceLease });
        event.kind = "session_update".into();
        assert!(receipt(&event).is_none());
        event.kind = "permission".into();
        assert_eq!(receipt(&event).unwrap().kind, AutomationReceiptKind::PermissionDenied);
    }
    fn fixture_manager() -> Manager {
        let (tx, _) = mpsc::channel();
        let (automation_tx, automation_rx) = mpsc::sync_channel(64);
        Manager {
            workspace: PathBuf::from("/not-the-automation-workspace"),
            agents: vec![AgentConfig {
                session_instructions: String::new(),
            memory_instructions: String::new(),
            required_mcp_servers: Default::default(),
                id: "fixture".into(), name: "Fixture".into(),
                command: std::env::current_exe().unwrap().to_string_lossy().into_owned(),
                args: vec![], env: [("SECRET".into(), "private-test-key".into())].into(),
                model: Some("frozen-model".into()), supervision: None,
            mcp_servers: vec![], managed_mcp: None,
            }],
            sessions: Default::default(), tx, history: Default::default(),
            app_bindings: Default::default(), run_journal: Default::default(), app_use: None, apps: None, app_plugins: Default::default(), settings_path: None,
            paper_worker: Default::default(),
            connectors: None,
            history_path: PathBuf::new(), automation_threads: Default::default(),
            history_status: Default::default(),
            project_tools: None,
            automation_tx, automation_rx: Some(automation_rx),
        }
    }

    #[test]
    fn admission_freezes_explicit_workspace_and_rejects_changed_configuration_without_starting() {
        let mut manager = fixture_manager();
        let workspace = std::env::temp_dir().canonicalize().unwrap();
        let admission = manager.automation_admit("fixture", &workspace).unwrap();
        assert_eq!(admission.snapshot.workspace, workspace);
        assert_ne!(admission.snapshot.workspace, manager.workspace);
        let snapshot = serde_json::to_string(&admission.snapshot).unwrap();
        assert!(!snapshot.contains("private-test-key"));
        assert!(!snapshot.contains("SECRET"));
        manager.agents[0].model = Some("changed-model".into());
        assert!(matches!(manager.automation_start("reserved".into(), admission, "frozen input".into(), false), Err(AutomationStartError::NotStarted(_))));
        assert!(manager.sessions.is_empty());
    }

    #[test]
    fn restored_execution_never_replays_or_accepts_interactive_commands() {
        let mut manager = fixture_manager();
        assert!(manager.automation_reconciliation_admit("unknown").is_err());
        manager.automation_restore_execution("reserved".into());
        assert!(manager.automation_reconciliation_admit("reserved").is_ok());
        let admission = manager.automation_admit("fixture", &std::env::temp_dir()).unwrap();
        assert!(matches!(manager.automation_start("reserved".into(), admission, "frozen input".into(), false), Err(AutomationStartError::Unknown(_))));
        assert!(manager.automation_owns_command(&HostCommand::Permission {
            thread_id: "reserved".into(), request_id: "permission".into(), option_id: Some("allow".into()),
        }));
        assert!(!manager.command(HostCommand::Prompt {thread_id:"reserved".into(),text:"View message".into(),contexts:vec![]}));
        assert!(manager.sessions.is_empty());
    }

    #[test]
    fn unattended_acp_reuses_permission_and_cancellation_owner() {
        use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
        for (prompt, expected_stop) in [("permission", Some("end_turn")), ("wait", Some("cancelled")), ("blocked", None)] {
        let mut manager = fixture_manager();
        let (journal_tx, journal_rx) = mpsc::channel();
        manager.tx = journal_tx;
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        // Admission freezes an exact executable, not a shell/PATHEXT lookup.
        // setup-node installs node.exe on Windows; keep the real ACP fixture on every OS.
        manager.agents[0].command = format!("node{}", std::env::consts::EXE_SUFFIX);
        manager.agents[0].args = vec![root.join("tests/runtime/lifecycle-agent.mjs").to_string_lossy().into_owned()];
        manager.agents[0].model = None;
        let workspace = std::env::temp_dir().join(format!("pero-automation-adapter-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&workspace).unwrap();
        let busy_lease = (prompt == "blocked").then(|| pero_runtime::workspace_lease::WorkspaceLease::acquire(&workspace).unwrap());
        let admission = manager.automation_admit("fixture", &workspace).unwrap();
        let observations = manager.take_automation_events().unwrap();
        manager.automation_start("reserved-fixture".into(), admission, prompt.into(), false).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut denied = false;
        let mut finished = false;
        let mut rejected = false;
        let mut started = false;
        loop {
            let observation = observations.recv_timeout(deadline.saturating_duration_since(Instant::now())).unwrap();
            match observation.kind {
                AutomationReceiptKind::TurnStarted => {
                    started = true;
                    if prompt == "wait" {
                        assert!(manager.automation_reconciliation_admit("reserved-fixture").is_err());
                        manager.automation_cancel("reserved-fixture").unwrap();
                        // A cancel request never overrides the actual owner's live handle.
                        if !manager.sessions["reserved-fixture"].tx.is_closed() {
                            assert!(manager.automation_reconciliation_admit("reserved-fixture").is_err());
                        }
                    }
                },
                AutomationReceiptKind::NotStarted { reason } => {
                    assert_eq!(reason, acp::PromptRejection::WorkspaceLease);
                    rejected = true;
                },
                AutomationReceiptKind::PermissionDenied => denied = true,
                AutomationReceiptKind::TurnFinished { stop_reason } => { assert_eq!(stop_reason.as_deref(), expected_stop); finished = true; },
                AutomationReceiptKind::SessionError => panic!("fixture ACP failed"),
                AutomationReceiptKind::SessionClosed => break,
                _ => {},
            }
        }
        assert!(manager.automation_reconciliation_admit("reserved-fixture").is_ok());
        assert_eq!(denied, prompt == "permission");
        assert_eq!(finished, expected_stop.is_some());
        assert_eq!(started, expected_stop.is_some());
        assert_eq!(rejected, prompt == "blocked");
        // Wait for the forwarded close signal, not arbitrary elapsed time.
        let mut outcome = false;
        loop {
            let event = journal_rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).unwrap();
            if event.kind == "session_update" && event.data["content"]["text"] == "permission:cancelled" { outcome = true; }
            if event.kind == "session_closed" { break; }
        }
        assert_eq!(outcome, prompt == "permission", "fixture permission outcome must be cancelled");
        drop(manager);
        drop(busy_lease);
        std::fs::remove_dir_all(workspace).unwrap();
        }
    }

}
