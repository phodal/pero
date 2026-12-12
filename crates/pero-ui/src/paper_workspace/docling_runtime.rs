//! Optional Docling runtime status. The Host still confirms installation.
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RuntimeStatus {
    pub state: String,
    pub software: String,
    pub model: String,
    pub component: Option<String>,
    pub profile: Option<String>,
    pub message: String,
    pub installer_supported: bool,
    pub software_approved: bool,
    pub model_approved: bool,
}

pub(crate) fn runtime_request(operation: &str, component: Option<&str>) -> Option<Vec<u8>> {
    let value = match (operation, component) {
        ("status" | "cancel" | "revoke", None) => json!({ "operation": operation }),
        ("request", Some(component @ ("software" | "model"))) => json!({ "operation": "request", "component": component }),
        _ => return None,
    };
    serde_json::to_vec(&value).ok()
}

pub(crate) fn parse_runtime_status(bytes: &[u8]) -> Result<RuntimeStatus, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.numeric.runtime.invalid")?;
    let state = one_of(&value, "state", &["idle", "installing", "ready", "failed", "cancelled", "revoked", "interrupted"])?;
    let software = one_of(&value, "software", &["missing", "ready"])?;
    let model = one_of(&value, "model", &["missing", "ready"])?;
    let component = optional_one_of(&value, "component", &["software", "model"])?;
    let profile = optional_one_of(&value, "profile", &["linux-x86_64-cp312", "macos-arm64-cp312"])?;
    let message = value.get("message").and_then(Value::as_str).ok_or("paper.numeric.runtime.invalid")?;
    let message = message.trim().chars().take(500).collect();
    Ok(RuntimeStatus {
        state,
        software,
        model,
        component,
        profile,
        message,
        installer_supported: flag(&value, "installerSupported")?,
        software_approved: flag(&value, "softwareApproved")?,
        model_approved: flag(&value, "modelApproved")?,
    })
}

fn one_of(value: &Value, key: &str, allowed: &[&str]) -> Result<String, &'static str> {
    let text = value.get(key).and_then(Value::as_str).ok_or("paper.numeric.runtime.invalid")?;
    allowed.contains(&text).then(|| text.to_string()).ok_or("paper.numeric.runtime.invalid")
}

fn optional_one_of(value: &Value, key: &str, allowed: &[&str]) -> Result<Option<String>, &'static str> {
    match value.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if allowed.contains(&text.as_str()) => Ok(Some(text.clone())),
        _ => Err("paper.numeric.runtime.invalid"),
    }
}

fn flag(value: &Value, key: &str) -> Result<bool, &'static str> {
    value.get(key).and_then(Value::as_bool).ok_or("paper.numeric.runtime.invalid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_status_keeps_the_install_profile_and_rejects_a_foreign_operation() {
        let request = runtime_request("request", Some("model")).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&request).unwrap(), json!({"operation": "request", "component": "model"}));
        assert!(runtime_request("request", None).is_none());
        assert!(runtime_request("status", Some("software")).is_none());
        let status = parse_runtime_status(json!({
            "state": "installing",
            "software": "ready",
            "model": "missing",
            "component": "model",
            "profile": "macos-arm64-cp312",
            "message": "Downloading",
            "installerSupported": true,
            "softwareApproved": true,
            "modelApproved": false
        }).to_string().as_bytes()).unwrap();
        assert_eq!(status.state, "installing");
        assert_eq!(status.profile.as_deref(), Some("macos-arm64-cp312"));
        assert!(status.software_approved && !status.model_approved);
        assert!(parse_runtime_status(br#"{"state":"launch"}"#).is_err());
    }
}
