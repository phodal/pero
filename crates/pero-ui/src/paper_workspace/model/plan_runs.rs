use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResearchLaunch {
    pub prompt: String,
    pub context: Value,
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn program_launch_request(id: &str) -> Option<Vec<u8>> {
    is_identity(id).then(|| serde_json::to_vec(&serde_json::json!({"operation": "launch", "programId": id})).unwrap_or_default())
}

pub(crate) fn parse_launch(bytes: &[u8]) -> Result<ResearchLaunch, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid research launch".to_string())?;
    let prompt = value.get("prompt").and_then(Value::as_str).filter(|text| !text.is_empty()).ok_or_else(|| "Invalid research launch".to_string())?;
    let context = value.get("context").cloned().filter(|item| item.is_object()).ok_or_else(|| "Invalid research launch".to_string())?;
    let program = context.get("programId").and_then(Value::as_str).unwrap_or("");
    let digest = context.get("protocolDigest").and_then(Value::as_str).unwrap_or("");
    if context.get("kind").and_then(Value::as_str) != Some("paper-autoresearch") || !is_identity(program) || !is_identity(digest) {
        return Err("Invalid research launch".to_string());
    }
    Ok(ResearchLaunch { prompt: prompt.to_string(), context })
}

pub(crate) fn parse_agent_scope(bytes: &[u8]) -> Option<String> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    value.get("items")?.as_array()?.iter().find_map(|item| {
        let id = item.get("workspaceId").and_then(Value::as_str)?;
        (id.len() == 35 && id.starts_with("ws_") && id[3..].bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| id.to_string())
    })
}

pub(crate) fn parse_pero_harness(bytes: &[u8]) -> bool {
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|value| value.get("items").cloned())
        .and_then(|items| items.as_array().cloned())
        .is_some_and(|items| items.iter().any(|item| item.get("id").and_then(Value::as_str) == Some("pero") && item.get("available").and_then(Value::as_bool) == Some(true)))
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_start_operation(workspace_id: &str, program_id: &str, prompt: &str, context: &Value) -> Value {
    serde_json::json!({
        "operation": "start",
        "scope": {"workspaceId": workspace_id},
        "requestId": program_id,
        "harnessId": "pero",
        "text": prompt,
        "context": context,
    })
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_open_operation(session_id: &str) -> Value {
    serde_json::json!({"operation": "open", "sessionId": session_id})
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AgentRunView {
    pub id: String,
    pub session_id: String,
    pub status: String,
    pub error: String,
}

pub(crate) fn run_status_key(status: &str) -> Option<&'static str> {
    match status {
        "running" => Some("paper.program.run.running"),
        "cancelling" => Some("paper.program.run.pausing"),
        "needs_input" => Some("paper.program.run.needs_input"),
        "completed" => Some("paper.program.run.completed"),
        "failed" => Some("paper.program.run.failed"),
        "cancelled" => Some("paper.program.run.paused"),
        "interrupted" => Some("paper.program.run.interrupted"),
        _ => None,
    }
}

pub(crate) fn run_active(status: &str) -> bool {
    matches!(status, "running" | "cancelling" | "needs_input")
}

pub(crate) fn stopped_run_should_end(stop_reason: &str, status: &str) -> bool {
    stop_reason == "user_stopped" && matches!(status, "running" | "needs_input")
}

pub(crate) fn program_watch_wait(failures: u32) -> std::time::Duration {
    let shift = u32::min(failures, 4);
    std::time::Duration::from_millis(2_000u64.saturating_mul(1u64 << shift).min(30_000))
}

pub(crate) fn parse_agent_run(value: &Value) -> Option<AgentRunView> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| !id.is_empty() && id.len() <= 200)?;
    let session_id = value.get("sessionId").and_then(Value::as_str).filter(|id| !id.is_empty()).unwrap_or(id);
    let status = value.get("status").and_then(Value::as_str).filter(|status| !status.is_empty()).unwrap_or("running");
    let error: String = value.get("error").and_then(Value::as_str).unwrap_or("").trim().chars().take(2000).collect();
    Some(AgentRunView { id: id.to_string(), session_id: session_id.to_string(), status: status.to_string(), error })
}

pub(crate) fn parse_agent_lookup(value: &Value) -> Result<Option<AgentRunView>, String> {
    match value.get("run") {
        None | Some(Value::Null) => Ok(None),
        Some(run) => parse_agent_run(run).map(Some).ok_or_else(|| "Invalid research run".to_string()),
    }
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_lookup_operation(workspace_id: &str, program_id: &str) -> Value {
    serde_json::json!({"operation": "lookup", "scope": {"workspaceId": workspace_id}, "requestId": program_id})
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_status_operation(workspace_id: &str, run_id: &str) -> Value {
    serde_json::json!({"operation": "status", "scope": {"workspaceId": workspace_id}, "runId": run_id})
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_cancel_operation(workspace_id: &str, run_id: &str) -> Value {
    serde_json::json!({"operation": "cancel", "scope": {"workspaceId": workspace_id}, "runId": run_id})
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_retry_operation(workspace_id: &str, run_id: &str, request_id: &str) -> Value {
    serde_json::json!({"operation": "retry", "scope": {"workspaceId": workspace_id}, "runId": run_id, "requestId": request_id})
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn program_stop_request(id: &str, operation_id: &str) -> Option<Vec<u8>> {
    if !is_identity(id) || operation_id.is_empty() || operation_id.chars().count() > 200 {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({"operation": "stop", "programId": id, "operationId": operation_id})).ok()
}
