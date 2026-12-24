use crate::automation;
use pero_contracts::{
    EchoRequest, SetRemoteSettingsRequest,
    computer_runtime::ComputerSettingsRequest,
    engram::EngramSettingsRequest,
    harness_settings::HarnessSettings,
    workbench::WorkbenchSettingsRequest,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HarnessSettingsRequest {
    #[allow(dead_code)]
    pub(crate) method: String,
    #[allow(dead_code)]
    pub(crate) id: String,
    pub(crate) settings: HarnessSettings,
    pub(crate) api_key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppAutomationRequest {
    #[allow(dead_code)]
    pub(crate) method: String,
    #[allow(dead_code)]
    pub(crate) action: String,
    #[allow(dead_code)]
    pub(crate) id: String,
    pub(crate) name: pero_runtime::apps::AppName,
    pub(crate) request: automation::AppRequest,
}

pub(crate) enum HostRoute {
    ProjectAgent(Value),
    PullRequests(Value),
    WorkspaceFiles(Value),
    WorkspaceChanges(Value),
    Artifacts(Value),
    Automation {
        request_id: Option<String>,
        value: Value,
    },
    Terminal(Value),
    SettingsMcp(Value),
    McpSession(Value),
    Icons(Value),
    Mcp(Value),
    SettingsHarness {
        request_id: Option<String>,
        request: Option<HarnessSettingsRequest>,
    },
    SettingsComputer {
        request_id: Option<String>,
        request: Option<ComputerSettingsRequest>,
    },
    SettingsEngram {
        request_id: Option<String>,
        request: Option<EngramSettingsRequest>,
    },
    SettingsWorkbench(Option<WorkbenchSettingsRequest>),
    Workspace(Value),
    ProjectSources(Value),
    Contribution(Value),
    Documents(Value),
    AppAutomation {
        request_id: Option<String>,
        request: Result<AppAutomationRequest, String>,
    },
    Apps(Value),
    LocalWorker(Value),
    AgentAction(Value),
    SettingsRemote {
        request_id: Option<String>,
        request: Option<SetRemoteSettingsRequest>,
    },
    SettingsLocale(Option<String>),
    Echo(EchoRequest),
    Invalid,
}

fn string_field(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

pub(crate) fn parse_frame(line: &str) -> HostRoute {
    let value: Value = serde_json::from_str(line).unwrap_or_default();
    let method = value.get("method").and_then(Value::as_str);

    match method {
        Some("project_agent") => return HostRoute::ProjectAgent(value),
        Some("pull_requests") => return HostRoute::PullRequests(value),
        Some("workspace_files") => return HostRoute::WorkspaceFiles(value),
        Some("workspace_changes") => return HostRoute::WorkspaceChanges(value),
        Some("artifacts") => return HostRoute::Artifacts(value),
        Some("automation") => {
            let request_id = string_field(&value, "id");
            return HostRoute::Automation { request_id, value };
        }
        Some("terminal") => return HostRoute::Terminal(value),
        Some(m) if m.starts_with("settings.mcp") => return HostRoute::SettingsMcp(value),
        Some("mcp.session" | "mcp.message") => return HostRoute::McpSession(value),
        Some("icons") => return HostRoute::Icons(value),
        Some("mcp") => return HostRoute::Mcp(value),
        Some("settings.harness") => {
            let request_id = string_field(&value, "id");
            let request = serde_json::from_value::<HarnessSettingsRequest>(value).ok();
            return HostRoute::SettingsHarness {
                request_id,
                request,
            };
        }
        Some(m) if m.starts_with("settings.computer") => {
            let request_id = string_field(&value, "id");
            let request = serde_json::from_value::<ComputerSettingsRequest>(value).ok();
            return HostRoute::SettingsComputer {
                request_id,
                request,
            };
        }
        Some(m) if m.starts_with("settings.engram") => {
            let request_id = string_field(&value, "id");
            let request = serde_json::from_value::<EngramSettingsRequest>(value).ok();
            return HostRoute::SettingsEngram {
                request_id,
                request,
            };
        }
        Some(m) if m.starts_with("settings.workbench") => {
            let request = serde_json::from_value::<WorkbenchSettingsRequest>(value).ok();
            return HostRoute::SettingsWorkbench(request);
        }
        Some("workspace") => return HostRoute::Workspace(value),
        Some("project_sources") => return HostRoute::ProjectSources(value),
        Some("contribution") => return HostRoute::Contribution(value),
        Some("documents") => return HostRoute::Documents(value),
        Some("apps") if value.get("action").and_then(Value::as_str) == Some("automation") => {
            let request_id = string_field(&value, "id");
            let request =
                serde_json::from_value::<AppAutomationRequest>(value).map_err(|e| e.to_string());
            return HostRoute::AppAutomation {
                request_id,
                request,
            };
        }
        Some("apps") => return HostRoute::Apps(value),
        _ => {}
    }

    if value
        .get("action")
        .and_then(Value::as_str)
        .is_some_and(|action| action.starts_with("local_worker_"))
    {
        return HostRoute::LocalWorker(value);
    }
    if value.get("action").is_some() {
        return HostRoute::AgentAction(value);
    }

    match method {
        Some("settings.remote") => {
            let request_id = value
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty() && id.len() <= 128)
                .map(str::to_owned);
            let request = serde_json::from_value::<SetRemoteSettingsRequest>(value)
                .ok()
                .filter(|req| !req.id.is_empty() && req.id.len() <= 128);
            return HostRoute::SettingsRemote {
                request_id,
                request,
            };
        }
        Some("settings.locale") => {
            let locale = value
                .get("locale")
                .and_then(Value::as_str)
                .filter(|v| matches!(*v, "en" | "zh-CN"))
                .filter(|_| value.as_object().is_some_and(|obj| obj.len() == 2))
                .map(str::to_owned);
            return HostRoute::SettingsLocale(locale);
        }
        _ => {}
    }

    match serde_json::from_str::<EchoRequest>(line) {
        Ok(request) => HostRoute::Echo(request),
        Err(_) => HostRoute::Invalid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route_tag(route: &HostRoute) -> &'static str {
        match route {
            HostRoute::ProjectAgent(_) => "project_agent",
            HostRoute::PullRequests(_) => "pull_requests",
            HostRoute::WorkspaceFiles(_) => "workspace_files",
            HostRoute::WorkspaceChanges(_) => "workspace_changes",
            HostRoute::Artifacts(_) => "artifacts",
            HostRoute::Automation { .. } => "automation",
            HostRoute::Terminal(_) => "terminal",
            HostRoute::SettingsMcp(_) => "settings.mcp",
            HostRoute::McpSession(_) => "mcp.session",
            HostRoute::Icons(_) => "icons",
            HostRoute::Mcp(_) => "mcp",
            HostRoute::SettingsHarness {
                request: Some(_), ..
            } => "settings.harness:ok",
            HostRoute::SettingsHarness { request: None, .. } => "settings.harness:err",
            HostRoute::SettingsComputer {
                request: Some(_), ..
            } => "settings.computer:ok",
            HostRoute::SettingsComputer { request: None, .. } => "settings.computer:err",
            HostRoute::SettingsEngram {
                request: Some(_), ..
            } => "settings.engram:ok",
            HostRoute::SettingsEngram { request: None, .. } => "settings.engram:err",
            HostRoute::SettingsWorkbench(Some(_)) => "settings.workbench:ok",
            HostRoute::SettingsWorkbench(None) => "settings.workbench:err",
            HostRoute::Workspace(_) => "workspace",
            HostRoute::ProjectSources(_) => "project_sources",
            HostRoute::Contribution(_) => "contribution",
            HostRoute::Documents(_) => "documents",
            HostRoute::AppAutomation { request: Ok(_), .. } => "apps.automation:ok",
            HostRoute::AppAutomation {
                request: Err(_), ..
            } => "apps.automation:err",
            HostRoute::Apps(_) => "apps",
            HostRoute::LocalWorker(_) => "local_worker",
            HostRoute::AgentAction(_) => "agent_action",
            HostRoute::SettingsRemote {
                request: Some(_), ..
            } => "settings.remote:ok",
            HostRoute::SettingsRemote { request: None, .. } => "settings.remote:err",
            HostRoute::SettingsLocale(Some(_)) => "settings.locale:ok",
            HostRoute::SettingsLocale(None) => "settings.locale:err",
            HostRoute::Echo(_) => "echo",
            HostRoute::Invalid => "invalid",
        }
    }

    #[test]
    fn frame_routing_table() {
        let cases: &[(&str, &str)] = &[
            (r#"{"method":"project_agent"}"#, "project_agent"),
            (r#"{"method":"pull_requests"}"#, "pull_requests"),
            (r#"{"method":"workspace_files"}"#, "workspace_files"),
            (r#"{"method":"workspace_changes"}"#, "workspace_changes"),
            (r#"{"method":"artifacts"}"#, "artifacts"),
            (r#"{"method":"automation","id":"a1"}"#, "automation"),
            (r#"{"method":"terminal"}"#, "terminal"),
            (r#"{"method":"settings.mcp.get"}"#, "settings.mcp"),
            (r#"{"method":"mcp.session"}"#, "mcp.session"),
            (r#"{"method":"mcp.message"}"#, "mcp.session"),
            (r#"{"method":"icons"}"#, "icons"),
            (r#"{"method":"mcp"}"#, "mcp"),
            (
                r#"{"method":"settings.harness","id":"h1","settings":{"endpoint":"https://api.example.com","model":"m","encrypted_api_key":null},"api_key":""}"#,
                "settings.harness:ok",
            ),
            (r#"{"method":"settings.harness","id":"h1"}"#, "settings.harness:err"),
            (
                r#"{"method":"settings.computer.get"}"#,
                "settings.computer:ok",
            ),
            (
                r#"{"method":"settings.computer.get","id":"c1"}"#,
                "settings.computer:err",
            ),
            (
                r#"{"method":"settings.engram.get","id":"e1"}"#,
                "settings.engram:ok",
            ),
            (r#"{"method":"settings.workbench.get"}"#, "settings.workbench:ok"),
            (r#"{"method":"workspace"}"#, "workspace"),
            (r#"{"method":"project_sources"}"#, "project_sources"),
            (r#"{"method":"contribution"}"#, "contribution"),
            (r#"{"method":"documents"}"#, "documents"),
            (
                r#"{"method":"apps","action":"automation","id":"a1","name":"paper-agent","request":{"method":"GET","path":"/api/research-watch"}}"#,
                "apps.automation:ok",
            ),
            (
                r#"{"method":"apps","action":"automation","id":"x"}"#,
                "apps.automation:err",
            ),
            (r#"{"method":"apps","action":"list"}"#, "apps"),
            (r#"{"action":"local_worker_status"}"#, "local_worker"),
            (r#"{"action":"session_prompt"}"#, "agent_action"),
            (
                r#"{"method":"settings.remote","action":"session_prompt"}"#,
                "agent_action",
            ),
            (
                r#"{"method":"settings.locale","action":"local_worker_status","locale":"en"}"#,
                "local_worker",
            ),
            (
                r#"{"method":"settings.remote","id":"r1","connection":null}"#,
                "settings.remote:ok",
            ),
            (
                r#"{"method":"settings.remote","id":""}"#,
                "settings.remote:err",
            ),
            (
                r#"{"method":"settings.locale","locale":"zh-CN"}"#,
                "settings.locale:ok",
            ),
            (
                r#"{"method":"settings.locale","locale":"fr"}"#,
                "settings.locale:err",
            ),
            (
                r#"{"method":"settings.locale","locale":"en","extra":1}"#,
                "settings.locale:err",
            ),
            (r#"{"id":"1","text":"hi"}"#, "echo"),
            (r#"not json"#, "invalid"),
        ];

        for (input, expected) in cases {
            assert_eq!(route_tag(&parse_frame(input)), *expected, "input: {input}");
        }
    }
}
