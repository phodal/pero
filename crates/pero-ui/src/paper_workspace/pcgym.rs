//! PC-Gym Table 6 is one fixed case. The Host still owns approval and execution.
use serde_json::{json, Value};

use super::fisher::fisher_comparison;
use super::model::is_research_id;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PcgymPolicy {
    Base,
    Shaped,
    Oracle,
}

impl PcgymPolicy {
    pub(crate) fn wire(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Shaped => "shaped",
            Self::Oracle => "oracle",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "base" => Some(Self::Base),
            "shaped" => Some(Self::Shaped),
            "oracle" => Some(Self::Oracle),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PcgymProfile {
    Smoke,
    Table6,
}

impl PcgymProfile {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Smoke => "paper.pcgym.smoke",
            Self::Table6 => "paper.pcgym.table6",
        }
    }

    pub(crate) fn budget_key(self) -> &'static str {
        match self {
            Self::Smoke => "paper.pcgym.budget_smoke",
            Self::Table6 => "paper.pcgym.budget_table6",
        }
    }

    fn wire(self) -> &'static str {
        match self {
            Self::Smoke => "smoke",
            Self::Table6 => "table6",
        }
    }

    fn seconds(self) -> u32 {
        match self {
            Self::Smoke => 600,
            Self::Table6 => 3600,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PcgymRange {
    Absolute,
    Relative,
    Bounds,
}

impl PcgymRange {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Absolute => "paper.pcgym.absolute",
            Self::Relative => "paper.pcgym.relative",
            Self::Bounds => "paper.pcgym.bounds",
        }
    }

    fn as_fisher(self) -> super::fisher::FisherMode {
        match self {
            Self::Absolute => super::fisher::FisherMode::Absolute,
            Self::Relative => super::fisher::FisherMode::Relative,
            Self::Bounds => super::fisher::FisherMode::Bounds,
        }
    }
}

/// Exactly one published Table 6 rate in the quote. Two rates, or none, is not this case.
pub(crate) fn pcgym_policy(quote: &str) -> Option<PcgymPolicy> {
    let mut found = Vec::new();
    for token in decimal_tokens(quote) {
        let policy = match token {
            "0.0727" => PcgymPolicy::Base,
            "0.0003" => PcgymPolicy::Shaped,
            "0.0000" => PcgymPolicy::Oracle,
            _ => continue,
        };
        if !found.contains(&policy) {
            found.push(policy);
        }
    }
    (found.len() == 1).then(|| found[0])
}

pub(crate) fn pcgym_seed(value: &str) -> Option<u32> {
    let value = value.trim();
    if value.is_empty() || value.len() > 10 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let number = value.parse::<u64>().ok()?;
    u32::try_from(number).ok().filter(|number| *number <= 2_147_483_647)
}

pub(crate) fn pcgym_prepare_request(annotation_id: &str, policy: PcgymPolicy, profile: PcgymProfile, seed: u32, tolerance: &str, lower: &str, upper: &str, range: PcgymRange) -> Result<Vec<u8>, &'static str> {
    if !is_research_id(annotation_id) || seed > 2_147_483_647 {
        return Err("paper.pcgym.invalid");
    }
    let comparison = fisher_comparison(range.as_fisher(), tolerance, lower, upper).map_err(|_| "paper.pcgym.invalid")?;
    serde_json::to_vec(&json!({
        "action": "prepare-item",
        "annotationId": annotation_id,
        "policy": policy.wire(),
        "comparison": comparison,
        "profile": profile.wire(),
        "seed": seed,
        "includeOracle": true,
        "maxSeconds": profile.seconds(),
    })).map_err(|_| "paper.pcgym.invalid")
}

pub(crate) fn pcgym_evidence_request(annotation_id: &str) -> Option<Vec<u8>> {
    is_research_id(annotation_id).then(|| serde_json::to_vec(&json!({ "action": "annotation-evidence", "annotationId": annotation_id })).unwrap_or_default()).filter(|body| !body.is_empty())
}

pub(crate) fn pcgym_compare_request(item_id: &str, attempt_id: &str) -> Option<Vec<u8>> {
    (is_research_id(item_id) && is_attempt(attempt_id)).then(|| serde_json::to_vec(&json!({ "action": "compare-item", "itemId": item_id, "attemptId": attempt_id })).unwrap_or_default()).filter(|body| !body.is_empty())
}

pub(crate) fn pcgym_logs_request(spec_id: &str, attempt_id: &str) -> Option<Vec<u8>> {
    (is_research_id(spec_id) && is_attempt(attempt_id)).then(|| serde_json::to_vec(&json!({ "action": "logs", "specId": spec_id, "attemptId": attempt_id })).unwrap_or_default()).filter(|body| !body.is_empty())
}

pub(crate) fn pcgym_archive_request(item_id: &str, attempt_id: &str) -> Option<Vec<u8>> {
    (is_research_id(item_id) && is_attempt(attempt_id)).then(|| serde_json::to_vec(&json!({ "itemId": item_id, "attemptId": attempt_id })).unwrap_or_default()).filter(|body| !body.is_empty())
}

pub(crate) fn pcgym_archive_name(attempt_id: &str) -> Option<String> {
    is_attempt(attempt_id).then(|| format!("pc-gym-{}.zip", &attempt_id[..attempt_id.len().min(12)]))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PcgymAttempt {
    pub id: String,
    pub status: String,
    pub phase: String,
    pub error: String,
    pub fixture: bool,
}

impl PcgymAttempt {
    pub(crate) fn terminal(&self) -> bool {
        matches!(self.status.as_str(), "completed" | "failed" | "cancelled" | "denied" | "blocked" | "not_started")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PcgymItem {
    pub id: String,
    pub spec_id: String,
    pub policy: PcgymPolicy,
    pub mode: String,
    pub comparison: String,
    pub profile: String,
    pub steps: u32,
    pub episodes: u32,
    pub samples: u32,
    pub timeout: u32,
    pub seed: u32,
    pub attempts: Vec<PcgymAttempt>,
    pub request_id: String,
    pub request_status: String,
    pub unresolved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PcgymEvidence {
    pub execution_available: bool,
    pub items: Vec<PcgymItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PcgymMetric {
    pub policy: String,
    pub episodes: String,
    pub samples: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PcgymResult {
    pub verdict: String,
    pub reported: String,
    pub actual: String,
    pub difference: String,
    pub diagnostic: String,
    pub reason: String,
    pub reasons: Vec<String>,
    pub metrics: Vec<PcgymMetric>,
}

pub(crate) fn parse_pcgym_evidence(bytes: &[u8]) -> Result<PcgymEvidence, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid PC-Gym evidence".to_string())?;
    let items = value.get("items").and_then(Value::as_array).map(|items| items.iter().filter_map(pcgym_item).take(12).collect()).unwrap_or_default();
    Ok(PcgymEvidence { execution_available: value.get("executionAvailable").and_then(Value::as_bool).unwrap_or(false), items })
}

pub(crate) fn parse_pcgym_result(bytes: &[u8]) -> Result<PcgymResult, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid PC-Gym comparison".to_string())?;
    let diagnostic = value.get("diagnostic").filter(|diagnostic| !diagnostic.is_null());
    let reasons = value
        .get("reasons")
        .and_then(Value::as_array)
        .map(|reasons| reasons.iter().filter_map(|reason| reason.as_str()).map(|reason| reason.trim().chars().take(160).collect::<String>()).filter(|reason| !reason.is_empty()).take(8).collect())
        .unwrap_or_default();
    let metrics = value
        .get("metrics")
        .and_then(Value::as_array)
        .map(|metrics| metrics.iter().filter_map(pcgym_metric).take(4).collect())
        .unwrap_or_default();
    Ok(PcgymResult {
        verdict: bounded(value.get("paper_verdict").and_then(Value::as_str), 40),
        reported: finite_text(value.get("reported")),
        actual: finite_text(value.get("actual")),
        difference: finite_text(diagnostic.and_then(|diagnostic| diagnostic.get("difference"))),
        diagnostic: diagnostic.and_then(|diagnostic| diagnostic.get("status")).and_then(Value::as_str).filter(|status| matches!(*status, "within_tolerance" | "outside_tolerance" | "undefined")).unwrap_or("").to_string(),
        reason: bounded(diagnostic.and_then(|diagnostic| diagnostic.get("reason")).and_then(Value::as_str), 400),
        reasons,
        metrics,
    })
}

pub(crate) fn parse_pcgym_logs(bytes: &[u8]) -> Result<(String, bool), String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid PC-Gym log".to_string())?;
    let text = value.get("text").and_then(Value::as_str).unwrap_or("");
    let truncated = value.get("truncated").and_then(Value::as_bool).unwrap_or(false) || text.chars().count() > 48_000;
    Ok((text.chars().take(48_000).collect(), truncated))
}

fn pcgym_item(value: &Value) -> Option<PcgymItem> {
    let item = value.get("item")?;
    let id = item.get("id").and_then(Value::as_str).filter(|id| is_research_id(id))?;
    let spec_id = item.get("spec_id").and_then(Value::as_str).filter(|id| is_research_id(id))?;
    let policy = item.get("policy").and_then(Value::as_str).and_then(PcgymPolicy::parse)?;
    let comparison_value = item.get("comparison");
    let mode = comparison_value.and_then(|value| value.get("mode")).and_then(Value::as_str).filter(|mode| matches!(*mode, "absolute" | "relative" | "bounds"))?;
    let comparison = comparison_value.map(comparison_label).unwrap_or_default();
    let spec = value.get("spec");
    let attempts = value.get("attempts").and_then(Value::as_array).map(|attempts| attempts.iter().filter_map(pcgym_attempt).take(12).collect()).unwrap_or_default();
    let (request_id, request_status, unresolved) = open_request(value);
    Some(PcgymItem {
        id: id.to_string(),
        spec_id: spec_id.to_string(),
        policy,
        mode: mode.to_string(),
        comparison,
        profile: bounded(spec.and_then(|spec| spec.get("profile")).and_then(Value::as_str), 20),
        steps: number(spec.and_then(|spec| spec.get("steps"))),
        episodes: number(spec.and_then(|spec| spec.get("episodes"))),
        samples: number(spec.and_then(|spec| spec.get("samples"))),
        timeout: number(spec.and_then(|spec| spec.get("timeout_seconds"))),
        seed: number(spec.and_then(|spec| spec.get("seed"))),
        attempts,
        request_id,
        request_status,
        unresolved,
    })
}

pub(crate) fn pcgym_request_id(value: &str) -> bool {
    (1..=128).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

pub(crate) fn pcgym_terminal(status: &str) -> bool {
    matches!(status, "completed" | "failed" | "cancelled" | "denied" | "blocked" | "not_started")
}

pub(crate) fn pcgym_active(status: &str) -> bool {
    matches!(status, "starting" | "running")
}

/// A missing or unrecognized status stays uncertain. An active or terminal status does not.
pub(crate) fn pcgym_uncertain(status: &str, state: &str) -> bool {
    let token = if status.is_empty() { state } else { status };
    !pcgym_terminal(token) && !pcgym_active(status)
}

/// The approval ticket never enters the value returned to the panel.
pub(crate) fn pcgym_public(value: &Value) -> Value {
    let mut public = serde_json::Map::new();
    for key in ["state", "status", "itemId", "specId", "requestId", "attemptId", "paperVerdict", "reason"] {
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            public.insert(key.to_string(), Value::String(text.chars().take(500).collect()));
        }
    }
    Value::Object(public)
}

pub(crate) struct PcgymConfirm {
    pub ticket: String,
    pub binding: String,
    pub summary: String,
}

pub(crate) fn pcgym_confirm(value: &Value) -> Result<Option<PcgymConfirm>, &'static str> {
    if value.get("state").and_then(Value::as_str) != Some("requires-approval") {
        return Ok(None);
    }
    let ticket = value.get("ticket").and_then(Value::as_str).filter(|ticket| is_research_id(ticket)).ok_or("Invalid Host reproduction approval")?;
    let binding = value.get("bindingDigest").and_then(Value::as_str).filter(|digest| is_research_id(digest)).ok_or("Invalid Host reproduction approval")?;
    let summary = value.get("summary").and_then(Value::as_str).filter(|summary| !summary.is_empty() && summary.chars().count() <= 12_000).ok_or("Invalid Host reproduction approval")?;
    Ok(Some(PcgymConfirm { ticket: ticket.to_string(), binding: binding.to_string(), summary: summary.to_string() }))
}

fn open_request(value: &Value) -> (String, String, bool) {
    let Some(requests) = value.get("requests").and_then(Value::as_array) else {
        return (String::new(), String::new(), false);
    };
    let mut request_id = String::new();
    let mut request_status = String::new();
    let mut unresolved = false;
    for request in requests {
        let status = request.get("status").and_then(Value::as_str).unwrap_or("");
        if pcgym_terminal(status) {
            continue;
        }
        unresolved = true;
        if request_status.is_empty() {
            request_status = status.chars().take(40).collect();
            if let Some(id) = request.get("request_id").and_then(Value::as_str).filter(|id| pcgym_request_id(id)) {
                request_id = id.to_string();
            }
        }
    }
    (request_id, request_status, unresolved)
}

fn pcgym_attempt(value: &Value) -> Option<PcgymAttempt> {
    let id = value.get("attempt_id").and_then(Value::as_str).filter(|id| is_attempt(id))?;
    let status = value.get("status").and_then(Value::as_str).map(str::trim).filter(|status| !status.is_empty() && status.len() <= 40)?;
    let origin = value.get("origin").and_then(Value::as_str).unwrap_or("");
    Some(PcgymAttempt {
        id: id.to_string(),
        status: status.to_string(),
        phase: bounded(value.get("phase").and_then(Value::as_str), 40),
        error: bounded(value.get("error").and_then(Value::as_str), 500),
        fixture: origin.contains("fixture"),
    })
}

fn pcgym_metric(value: &Value) -> Option<PcgymMetric> {
    let policy = value.get("policy").and_then(Value::as_str).and_then(PcgymPolicy::parse)?;
    let episodes = format!("{}/{}", number(value.get("violated_episodes")), number(value.get("total_episodes")));
    let samples = format!("{}/{}", number(value.get("violated_samples")), number(value.get("total_samples")));
    Some(PcgymMetric { policy: policy.wire().to_string(), episodes, samples })
}

fn comparison_label(value: &Value) -> String {
    match value.get("mode").and_then(Value::as_str) {
        Some(mode @ ("absolute" | "relative")) => {
            let tolerance = finite_text(value.get("tolerance"));
            if tolerance.is_empty() { String::new() } else { format!("{mode} · {tolerance}") }
        }
        Some("bounds") => {
            let lower = finite_text(value.get("lower"));
            let upper = finite_text(value.get("upper"));
            if lower.is_empty() || upper.is_empty() { String::new() } else { format!("{lower}…{upper}") }
        }
        _ => String::new(),
    }
}

fn decimal_tokens(quote: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = quote.char_indices().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if !chars[index].1.is_ascii_digit() {
            index += 1;
            continue;
        }
        let start = chars[index].0;
        while index < chars.len() && chars[index].1.is_ascii_digit() {
            index += 1;
        }
        if index >= chars.len() || chars[index].1 != '.' {
            continue;
        }
        index += 1;
        if index >= chars.len() || !chars[index].1.is_ascii_digit() {
            continue;
        }
        while index < chars.len() && chars[index].1.is_ascii_digit() {
            index += 1;
        }
        let end = chars.get(index).map(|(offset, _)| *offset).unwrap_or(quote.len());
        let prev = quote[..start].chars().next_back();
        let next = quote[end..].chars().next();
        let before = |mark: char| mark.is_ascii_alphanumeric() || matches!(mark, '_' | '.' | '+' | '-');
        let after = |mark: char| mark.is_ascii_alphanumeric() || matches!(mark, '_' | '.');
        if prev.is_none_or(|mark| !before(mark)) && next.is_none_or(|mark| !after(mark)) {
            tokens.push(&quote[start..end]);
        }
    }
    tokens
}

fn is_attempt(id: &str) -> bool {
    (8..=64).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn number(value: Option<&Value>) -> u32 {
    value.and_then(Value::as_u64).and_then(|number| u32::try_from(number).ok()).unwrap_or(0)
}

fn bounded(value: Option<&str>, limit: usize) -> String {
    value.unwrap_or("").trim().chars().take(limit).collect()
}

fn finite_text(value: Option<&Value>) -> String {
    let Some(number) = value.and_then(Value::as_f64).filter(|number| number.is_finite() && number.abs() <= 1_000_000_000.0) else {
        return String::new();
    };
    let text = format!("{number}");
    if text.len() > 32 { String::new() } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcgym_quote_selects_one_published_rate() {
        let digest = "ab".repeat(32);
        let attempt = "cd".repeat(16);
        assert_eq!(pcgym_policy("Table 6 base 0.0727"), Some(PcgymPolicy::Base));
        assert!(pcgym_policy("Table 6 base 0.0727.").is_none());
        assert!(pcgym_policy("0.07270").is_none());
        assert_eq!(pcgym_policy("0.0727 and again 0.0727"), Some(PcgymPolicy::Base));
        assert_eq!(pcgym_policy("shaped 0.0003"), Some(PcgymPolicy::Shaped));
        assert_eq!(pcgym_policy("oracle 0.0000"), Some(PcgymPolicy::Oracle));
        assert!(pcgym_policy("0.0727 versus 0.0003").is_none());
        assert!(pcgym_policy("x0.0727").is_none());
        assert!(pcgym_policy("10.0727").is_none());
        assert_eq!(pcgym_seed(" 0 "), Some(0));
        assert_eq!(pcgym_seed("2147483647"), Some(2_147_483_647));
        assert!(pcgym_seed("2147483648").is_none());
        assert!(pcgym_seed("-1").is_none());
        let body = pcgym_prepare_request(&digest, PcgymPolicy::Base, PcgymProfile::Smoke, 0, "0.00005", "", "", PcgymRange::Absolute).unwrap();
        let body: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["policy"], "base");
        assert_eq!(body["maxSeconds"], 600);
        assert_eq!(body["includeOracle"], true);
        assert!(pcgym_prepare_request(&digest, PcgymPolicy::Base, PcgymProfile::Smoke, 0, "-1", "", "", PcgymRange::Absolute).is_err());
        let evidence = parse_pcgym_evidence(json!({
            "executionAvailable": false,
            "items": [{
                "item": {"id": digest, "spec_id": digest, "policy": "base", "comparison": {"mode": "absolute", "tolerance": 0.00005}},
                "spec": {"profile": "smoke", "steps": 128, "episodes": 2, "samples": 60, "timeout_seconds": 600, "seed": 0},
                "attempts": [{"attempt_id": attempt, "status": "completed", "origin": "synthetic-fixture"}],
                "requests": [{"request_id": "fixture-request", "status": "running"}]
            }]
        }).to_string().as_bytes()).unwrap();
        assert!(!evidence.execution_available);
        assert!(evidence.items[0].unresolved);
        assert_eq!(evidence.items[0].request_id, "fixture-request");
        assert_eq!(evidence.items[0].request_status, "running");
        let ticket = "a".repeat(64);
        let binding = "b".repeat(64);
        let confirm = pcgym_confirm(&json!({"state":"requires-approval","ticket":ticket,"bindingDigest":binding,"summary":"fixed fixture","secret":"hidden"})).unwrap().unwrap();
        assert_eq!(confirm.summary, "fixed fixture");
        assert_eq!(confirm.ticket, ticket);
        let public = pcgym_public(&json!({"state":"allowed","status":"starting","ticket":ticket,"attemptId":attempt,"paperVerdict":"INCONCLUSIVE"}));
        assert_eq!(public["status"], "starting");
        assert!(!public.to_string().contains(&ticket));
        assert!(pcgym_confirm(&json!({"state":"requires-approval","ticket":"short","bindingDigest":binding,"summary":"fixed fixture"})).is_err());
        assert!(pcgym_confirm(&json!({"state":"allowed","status":"starting"})).unwrap().is_none());
        assert!(!pcgym_uncertain("starting", "allowed"));
        assert!(pcgym_uncertain("", "allowed"));
        assert!(!pcgym_uncertain("denied", "allowed"));
        assert!(evidence.items[0].attempts[0].fixture);
        assert!(evidence.items[0].attempts[0].terminal());
        let result = parse_pcgym_result(json!({
            "paper_verdict": "INCONCLUSIVE",
            "reported": 0.0727,
            "actual": null,
            "diagnostic": null,
            "reasons": ["pcgym_metric_and_original_experiment_unresolved"],
            "metrics": [{"policy": "base", "violated_episodes": 1, "total_episodes": 2, "violated_samples": 3, "total_samples": 120}]
        }).to_string().as_bytes()).unwrap();
        assert_eq!(result.verdict, "INCONCLUSIVE");
        assert_eq!(result.reported, "0.0727");
        assert_eq!(result.metrics[0].episodes, "1/2");
        let (text, truncated) = parse_pcgym_logs(json!({"text": "run", "truncated": true}).to_string().as_bytes()).unwrap();
        assert_eq!(text, "run");
        assert!(truncated);
        assert_eq!(pcgym_archive_name(&attempt).as_deref(), Some("pc-gym-cdcdcdcdcdcd.zip"));
    }
}
