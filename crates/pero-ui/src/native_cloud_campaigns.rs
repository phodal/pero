use super::CloudSession;
use pero_contracts::{HostEvent, project_source::SharedWebSourceTarget};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    List {
        target: SharedWebSourceTarget,
    },
    Read {
        target: SharedWebSourceTarget,
        id: String,
    },
    Review {
        target: SharedWebSourceTarget,
        id: String,
        decision: Decision,
    },
    #[serde(rename = "notebook-preview")]
    NotebookPreview {
        target: SharedWebSourceTarget,
        id: String,
        index: u8,
    },
    #[serde(rename = "notebook-save")]
    NotebookSave {
        target: SharedWebSourceTarget,
        id: String,
        index: u8,
        finding: Finding,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Finding {
    expected_entry: String,
    base_revision: u32,
    request_id: String,
    claim: String,
    limitations: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Decision {
    gate_id: String,
    plan_digest: String,
    evidence_digest: String,
    choice: String,
}

impl Finding {
    fn check(&self) -> Result<(), String> {
        if self.base_revision < 1 || !lowercase_hex(&self.expected_entry, 32) || !request_id(&self.request_id)
            || !prose(&self.claim, true) || !prose(&self.limitations, false)
        {
            return Err("Invalid Notebook finding".into());
        }
        Ok(())
    }
}

fn lowercase_hex(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn request_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 36 && bytes.iter().enumerate().all(|(index, byte)| match index {
        8 | 13 | 18 | 23 => *byte == b'-',
        _ => byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase(),
    })
}

fn prose(value: &str, required: bool) -> bool {
    let count = value.chars().count();
    count <= 4000 && (!required || !value.trim().is_empty()) && value.chars().all(|c| c == '\n' || c == '\t' || (c >= ' ' && c != '\u{7f}'))
}

fn attempt(index: u8) -> Result<u8, String> {
    if index > 1 { return Err("Invalid Campaign attempt".into()); }
    Ok(index)
}

fn segment(text: &str) -> Result<&str, String> {
    if text.is_empty()
        || text.len() > 96
        || !text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err("Invalid Campaign identity".into());
    }
    Ok(text)
}

impl CloudSession {
    pub(crate) fn shared_campaigns(&self, command: &Value) -> HostEvent {
        let mut event = HostEvent::new(
            "project_campaigns_result",
            command["request_id"].as_str().map(str::to_owned),
            String::new(),
        );
        let result = serde_json::from_value(command["request"].clone())
            .map_err(|_| "Invalid Campaign request".to_owned())
            .and_then(|request| self.shared_campaign_request(request));
        event.data = match result {
            Ok(value) => json!({"ok":true,"value":value}),
            Err(error) => json!({"ok":false,"error":error}),
        };
        event
    }

    fn shared_campaign_request(&self, request: Request) -> Result<Value, String> {
        let target = match &request {
            Request::List { target }
            | Request::Read { target, .. }
            | Request::Review { target, .. }
            | Request::NotebookPreview { target, .. }
            | Request::NotebookSave { target, .. } => target,
        };
        let base = self.shared_project_route(target)?;
        match request {
            Request::List { .. } => self.get(&format!("{base}/campaigns")),
            Request::Read { id, .. } => self.get(&format!("{base}/campaigns/{}", segment(&id)?)),
            Request::NotebookPreview { id, index, .. } => {
                let index = attempt(index)?;
                self.get(&format!("{base}/campaigns/{}/evidence/{index}/notebook", segment(&id)?))
            }
            Request::NotebookSave { id, index, finding, .. } => {
                let index = attempt(index)?;
                finding.check()?;
                let url = format!("{}{base}/campaigns/{}/evidence/{index}/notebook", self.base, segment(&id)?);
                self.read(self.http.post(url).bearer_auth(&self.token).header("Idempotency-Key", &finding.request_id).json(&json!({
                    "expectedEntry": finding.expected_entry, "baseRevision": finding.base_revision,
                    "requestId": finding.request_id, "claim": finding.claim, "limitations": finding.limitations,
                })))
            }
            Request::Review { id, decision, .. } => {
                let gate = segment(&decision.gate_id)?;
                if !matches!(decision.choice.as_str(), "approve" | "reject")
                    || [&decision.plan_digest, &decision.evidence_digest]
                        .iter()
                        .any(|digest| {
                            digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit())
                        })
                {
                    return Err("Invalid Campaign decision".into());
                }
                let url = format!("{}{base}/campaigns/{}/review", self.base, segment(&id)?);
                self.read(
                    self.http
                        .post(url)
                        .bearer_auth(&self.token)
                        .header(
                            "Idempotency-Key",
                            format!("desktop-{gate}-{}", decision.choice),
                        )
                        .json(&decision),
                )
            }
        }
    }
}
