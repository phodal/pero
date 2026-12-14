//! A saved research revision: the question, the screening, and the evidence it kept.
use serde_json::{json, Value};

use super::model::is_identity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Screening {
    Include,
    Exclude,
    Pending,
}

impl Screening {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Include => "paper.record.decision.include",
            Self::Exclude => "paper.record.decision.exclude",
            Self::Pending => "paper.record.decision.pending",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Include => "include",
            Self::Exclude => "exclude",
            Self::Pending => "pending",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "include" => Some(Self::Include),
            "exclude" => Some(Self::Exclude),
            "pending" => Some(Self::Pending),
            _ => None,
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Pending => Self::Include,
            Self::Include => Self::Exclude,
            Self::Exclude => Self::Pending,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EvidenceStance {
    Support,
    Counter,
    Gap,
}

impl EvidenceStance {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Support => "paper.record.stance.support",
            Self::Counter => "paper.record.stance.counter",
            Self::Gap => "paper.record.stance.gap",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Support => "support",
            Self::Counter => "counterevidence",
            Self::Gap => "gap",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "support" => Some(Self::Support),
            "counterevidence" => Some(Self::Counter),
            "gap" => Some(Self::Gap),
            _ => None,
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Support => Self::Counter,
            Self::Counter => Self::Gap,
            Self::Gap => Self::Support,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LocalReview {
    NeedsReview,
    Accepted,
    Rejected,
}

impl LocalReview {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::NeedsReview => "paper.record.review.needs",
            Self::Accepted => "paper.record.review.accepted",
            Self::Rejected => "paper.record.review.rejected",
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::NeedsReview => "needs_review",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "needs_review" => Some(Self::NeedsReview),
            "accepted" => Some(Self::Accepted),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScreeningChoice {
    pub paper_id: String,
    pub decision: Screening,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EvidenceLink {
    pub paper_id: String,
    pub report_id: String,
    pub html: bool,
    pub stance: EvidenceStance,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AttemptRef {
    pub paper_id: String,
    pub document_id: String,
    pub annotation_id: String,
    pub item_id: String,
    pub attempt_id: String,
    pub page: u32,
    pub label: String,
    pub fisher: bool,
    pub handoff: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RereadSelection {
    pub id: String,
    pub created_at: String,
    pub paper_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResearchRevision {
    pub id: String,
    pub question: String,
    pub scope: String,
    pub inclusion: String,
    pub exclusion: String,
    pub created_at: String,
    pub parent_id: String,
    pub decisions: Vec<ScreeningChoice>,
    pub evidence: Vec<EvidenceLink>,
    pub attempts: Vec<AttemptRef>,
    pub review: Option<(LocalReview, String)>,
    pub selections: Vec<RereadSelection>,
    pub data_versions: Vec<DataPin>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DataPin {
    pub dataset_id: String,
    pub version_id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DatasetVersion {
    pub version_id: String,
    pub present: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DatasetChoice {
    pub dataset_id: String,
    pub name: String,
    pub archived: bool,
    pub versions: Vec<DatasetVersion>,
}

pub(crate) fn record_list_request() -> Vec<u8> {
    serde_json::to_vec(&json!({ "operation": "list" })).unwrap_or_default()
}

pub(crate) fn record_read_request(id: &str) -> Option<Vec<u8>> {
    is_identity(id).then(|| serde_json::to_vec(&json!({ "operation": "read", "recordId": id })).unwrap_or_default())
}

pub(crate) fn record_attempts_request(paper_ids: &[String]) -> Result<Vec<u8>, &'static str> {
    if paper_ids.is_empty() || paper_ids.len() > 32 || paper_ids.iter().any(|id| !is_identity(id)) {
        return Err("paper.record.required");
    }
    let mut seen = Vec::new();
    for id in paper_ids {
        if seen.contains(&id.as_str()) {
            return Err("paper.record.required");
        }
        seen.push(id.as_str());
    }
    serde_json::to_vec(&json!({ "operation": "attempts", "paperIds": paper_ids })).map_err(|_| "paper.record.required")
}

pub(crate) fn parse_attempt_list(bytes: &[u8]) -> Result<Vec<AttemptRef>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid record".to_string())?;
    let attempts = value.get("attempts").and_then(Value::as_array).ok_or_else(|| "Invalid record".to_string())?;
    Ok(attempts.iter().filter_map(attempt).take(64).collect())
}

pub(crate) fn record_create_request(parent_id: Option<&str>, question: &str, scope: &str, inclusion: &str, exclusion: &str, choices: &[ScreeningChoice], evidence: &[EvidenceLink], attempts: &[AttemptRef], review: Option<(LocalReview, &str)>) -> Result<Vec<u8>, &'static str> {
    let question = required(question, 2000).ok_or("paper.record.required")?;
    let scope = required(scope, 4000).ok_or("paper.record.required")?;
    let inclusion = required(inclusion, 2000).ok_or("paper.record.required")?;
    let exclusion = required(exclusion, 2000).ok_or("paper.record.required")?;
    if parent_id.is_some_and(|id| !is_identity(id)) || !(1..=32).contains(&choices.len()) {
        return Err("paper.record.required");
    }
    let mut seen = Vec::new();
    let mut decisions = Vec::new();
    for choice in choices {
        if !is_identity(&choice.paper_id) || seen.contains(&choice.paper_id.as_str()) {
            return Err("paper.record.required");
        }
        let reason = required(&choice.reason, 2000).ok_or("paper.record.required")?;
        seen.push(choice.paper_id.as_str());
        decisions.push(json!({ "paperId": choice.paper_id, "decision": choice.decision.as_str(), "reason": reason }));
    }
    let papers: Vec<&str> = choices.iter().map(|choice| choice.paper_id.as_str()).collect();
    if evidence.len() > 64 {
        return Err("paper.record.required");
    }
    let mut evidence_body = Vec::new();
    for link in evidence.iter().filter(|link| papers.contains(&link.paper_id.as_str())) {
        if !is_identity(&link.paper_id) || (!link.report_id.is_empty() && !is_identity(&link.report_id)) {
            return Err("paper.record.required");
        }
        if link.report_id.is_empty() && link.stance != EvidenceStance::Gap {
            return Err("paper.record.required");
        }
        let note = required(&link.note, 2000).ok_or("paper.record.required")?;
        let mut value = json!({ "paperId": link.paper_id, "reportId": if link.report_id.is_empty() { Value::Null } else { Value::String(link.report_id.clone()) }, "stance": link.stance.as_str(), "note": note });
        if link.html {
            value["sourceKind"] = json!("html");
        }
        evidence_body.push(value);
    }
    let evidence = evidence_body;
    let attempts = attempts
        .iter()
        .filter(|attempt| papers.contains(&attempt.paper_id.as_str()) && is_identity(&attempt.item_id) && is_identity(&attempt.attempt_id))
        .map(|attempt| json!({ "itemId": attempt.item_id, "attemptId": attempt.attempt_id }))
        .collect::<Vec<_>>();
    let mut body = json!({ "operation": "create", "question": question, "scope": scope, "inclusion": inclusion, "exclusion": exclusion, "paperIds": choices.iter().map(|choice| &choice.paper_id).collect::<Vec<_>>(), "decisions": decisions });
    if let Some(parent_id) = parent_id {
        body["parentId"] = json!(parent_id);
    }
    if !evidence.is_empty() {
        body["evidence"] = Value::Array(evidence);
    }
    if !attempts.is_empty() {
        body["attempts"] = Value::Array(attempts);
    }
    if let Some((decision, note)) = review {
        let note = required(note, 2000).ok_or("paper.record.required")?;
        body["review"] = json!({ "decision": decision.as_str(), "note": note });
    }
    serde_json::to_vec(&body).map_err(|_| "paper.record.required")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CitedReport {
    pub id: String,
    pub title: String,
    pub papers: Vec<String>,
}

/// Papers named by saved evidence, not by the report's membership or labels.
pub(crate) fn cited_report(bytes: &[u8]) -> Result<CitedReport, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid report".to_string())?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid report".to_string())?;
    let title = required(value.get("title").and_then(Value::as_str).unwrap_or(""), 200).ok_or_else(|| "Invalid report".to_string())?;
    let mut papers = Vec::new();
    collect_cited(value.get("sections"), &mut papers);
    collect_cited(value.get("experiments"), &mut papers);
    collect_cited(value.get("matrix").and_then(|matrix| matrix.get("cells")), &mut papers);
    Ok(CitedReport { id: id.to_string(), title, papers })
}

fn collect_cited(groups: Option<&Value>, papers: &mut Vec<String>) {
    let Some(groups) = groups.and_then(Value::as_array) else { return };
    for group in groups {
        let Some(evidence) = group.get("evidence").and_then(Value::as_array) else { continue };
        for item in evidence {
            let Some(id) = item.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
            if papers.iter().any(|saved| saved == id) || papers.len() == 64 {
                continue;
            }
            papers.push(id.to_string());
        }
    }
}

pub(crate) fn revision_includes(record: &ResearchRevision, paper_id: Option<&str>) -> bool {
    paper_id.is_none_or(|id| record.decisions.iter().any(|choice| choice.paper_id == id))
}

pub(crate) fn parse_record_list(bytes: &[u8]) -> Result<Vec<ResearchRevision>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid record".to_string())?;
    let records = value.get("records").and_then(Value::as_array).ok_or_else(|| "Invalid record".to_string())?;
    Ok(records.iter().filter_map(revision).take(200).collect())
}

pub(crate) fn parse_saved_revision(bytes: &[u8]) -> Result<ResearchRevision, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid record".to_string())?;
    revision(&value).ok_or_else(|| "Invalid record".to_string())
}

fn revision(value: &Value) -> Option<ResearchRevision> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let question = required(value.get("question").and_then(Value::as_str).unwrap_or(""), 2000)?;
    Some(ResearchRevision {
        id: id.to_string(),
        question,
        scope: clip(value.get("scope"), 4000),
        inclusion: clip(value.get("inclusion"), 2000),
        exclusion: clip(value.get("exclusion"), 2000),
        created_at: clip(value.get("createdAt"), 40),
        parent_id: value.get("parentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        decisions: value.get("decisions").and_then(Value::as_array).map(|items| items.iter().filter_map(choice).take(32).collect()).unwrap_or_default(),
        evidence: value.get("evidence").and_then(Value::as_array).map(|items| items.iter().filter_map(evidence).take(64).collect()).unwrap_or_default(),
        attempts: value.get("attempts").and_then(Value::as_array).map(|items| items.iter().filter_map(attempt).take(32).collect()).unwrap_or_default(),
        review: value.get("review").and_then(review),
        selections: value.get("selections").and_then(Value::as_array).map(|items| items.iter().filter_map(selection).take(32).collect()).unwrap_or_default(),
        data_versions: value.get("dataVersions").and_then(Value::as_array).map(|items| items.iter().filter_map(data_pin).take(32).collect()).unwrap_or_default(),
    })
}

pub(crate) fn record_datasets_request() -> Vec<u8> {
    serde_json::to_vec(&json!({ "operation": "datasets" })).unwrap_or_default()
}

pub(crate) fn parse_dataset_catalog(bytes: &[u8]) -> Result<Vec<DatasetChoice>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid record".to_string())?;
    let items = value.as_array().ok_or_else(|| "Invalid record".to_string())?;
    Ok(items.iter().filter_map(dataset_choice).take(64).collect())
}

pub(crate) fn record_save_versions(record: &[u8], pins: &[(String, String)]) -> Result<Vec<u8>, &'static str> {
    if pins.len() > 32 {
        return Err("paper.record.required");
    }
    let record: Value = serde_json::from_slice(record).map_err(|_| "paper.record.required")?;
    if record.get("operation").and_then(Value::as_str) != Some("create") {
        return Err("paper.record.required");
    }
    let mut seen = Vec::new();
    let mut datasets = Vec::new();
    for (dataset_id, version_id) in pins {
        if !is_identity(dataset_id) || !is_identity(version_id) || seen.contains(&dataset_id.as_str()) {
            return Err("paper.record.required");
        }
        seen.push(dataset_id.as_str());
        datasets.push(json!({ "datasetId": dataset_id, "versionId": version_id }));
    }
    serde_json::to_vec(&json!({ "operation": "saverecord", "record": record, "datasets": datasets })).map_err(|_| "paper.record.required")
}

fn data_pin(value: &Value) -> Option<DataPin> {
    let dataset_id = value.get("datasetId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let version_id = value.get("versionId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    Some(DataPin { dataset_id: dataset_id.to_string(), version_id: version_id.to_string(), name: clip(value.get("name"), 200) })
}

fn dataset_choice(value: &Value) -> Option<DatasetChoice> {
    let dataset_id = value.get("datasetId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let versions = value.get("versions").and_then(Value::as_array).map(|items| {
        items.iter().rev().filter_map(|item| {
            let version_id = item.get("versionId").and_then(Value::as_str).filter(|id| is_identity(id))?;
            Some(DatasetVersion { version_id: version_id.to_string(), present: item.get("availability").and_then(Value::as_str) == Some("present") })
        }).take(32).collect()
    }).unwrap_or_default();
    Some(DatasetChoice { dataset_id: dataset_id.to_string(), name: clip(value.get("name"), 200), archived: value.get("archived").and_then(Value::as_bool).unwrap_or(false), versions })
}

fn choice(value: &Value) -> Option<ScreeningChoice> {
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let decision = Screening::parse(value.get("decision").and_then(Value::as_str)?)?;
    let reason = required(value.get("reason").and_then(Value::as_str).unwrap_or(""), 2000)?;
    Some(ScreeningChoice { paper_id: paper_id.to_string(), decision, reason })
}

fn evidence(value: &Value) -> Option<EvidenceLink> {
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let stance = EvidenceStance::parse(value.get("stance").and_then(Value::as_str)?)?;
    let report_id = value.get("reportId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("");
    if report_id.is_empty() && stance != EvidenceStance::Gap {
        return None;
    }
    let source = value.get("sourceKind").and_then(Value::as_str).unwrap_or("pdf");
    if source != "pdf" && source != "html" {
        return None;
    }
    let note = required(value.get("note").and_then(Value::as_str).unwrap_or(""), 2000)?;
    Some(EvidenceLink { paper_id: paper_id.to_string(), report_id: report_id.to_string(), html: source == "html", stance, note })
}

fn attempt(value: &Value) -> Option<AttemptRef> {
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let item_id = value.get("itemId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let attempt_id = value.get("attemptId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let status = clip(value.get("status"), 40);
    let started = clip(value.get("startedAt"), 40);
    let fisher = value.get("recipe").and_then(Value::as_str).is_some();
    let document_id = value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let annotation_id = value.get("annotationId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let label = if fisher {
        format!("Fisher Table III / {status} / {started}")
    } else {
        let profile = clip(value.get("profile"), 80);
        let policy = clip(value.get("policy"), 80);
        let seed = value.get("seed").and_then(Value::as_i64).unwrap_or(0);
        format!("{profile} / {policy}, seed {seed} / {status} / {started}")
    };
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1).unwrap_or(0);
    Some(AttemptRef { paper_id: paper_id.to_string(), document_id, annotation_id, item_id: item_id.to_string(), attempt_id: attempt_id.to_string(), page, label, fisher, handoff: !fisher && status == "completed" })
}

pub(crate) fn record_handoff_request(record_id: &str, item_id: &str, attempt_id: &str) -> Option<Vec<u8>> {
    if !is_identity(record_id) || !is_identity(item_id) || !is_identity(attempt_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "recordId": record_id, "itemId": item_id, "attemptId": attempt_id, "includeNotes": true })).ok()
}

pub(crate) fn accept_handoff(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.len() < 4 || bytes.len() > 32 * 1024 * 1024 || &bytes[..4] != b"PK\x03\x04" {
        return Err("paper.record.handoff.invalid");
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SourceStatus {
    Unchanged,
    Changed,
    Unknown,
}

impl SourceStatus {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Unchanged => "paper.record.impact.unchanged",
            Self::Changed => "paper.record.impact.changed",
            Self::Unknown => "paper.record.impact.unknown",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "unchanged" => Some(Self::Unchanged),
            "changed" => Some(Self::Changed),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImpactItem {
    pub paper_id: String,
    pub status: SourceStatus,
    pub pdf_changed: bool,
    pub structured_changed: bool,
    pub candidates: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceImpact {
    pub record_id: String,
    pub method_changed: bool,
    pub items: Vec<ImpactItem>,
    pub attempts: Vec<AttemptRef>,
    pub reports: Vec<String>,
}

pub(crate) fn record_export_request(id: &str) -> Option<Vec<u8>> {
    is_identity(id).then(|| serde_json::to_vec(&json!({ "operation": "export", "recordId": id })).unwrap_or_default())
}

pub(crate) fn accept_record_index(bytes: &[u8], record_id: &str) -> Result<Vec<u8>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid record".to_string())?;
    if value.get("schema").and_then(Value::as_str) != Some("pero.research-record-index.v1") || value.get("recordId").and_then(Value::as_str) != Some(record_id) {
        return Err("Invalid record".to_string());
    }
    serde_json::to_vec_pretty(&value).map_err(|_| "Invalid record".to_string())
}

pub(crate) fn record_impact_request(id: &str) -> Option<Vec<u8>> {
    is_identity(id).then(|| serde_json::to_vec(&json!({ "operation": "impact", "recordId": id })).unwrap_or_default())
}

pub(crate) fn record_select_request(id: &str, paper_ids: &[String]) -> Result<Vec<u8>, &'static str> {
    if !is_identity(id) || paper_ids.is_empty() || paper_ids.len() > 32 || paper_ids.iter().any(|paper| !is_identity(paper)) {
        return Err("paper.record.required");
    }
    let mut seen = Vec::new();
    for paper in paper_ids {
        if seen.contains(&paper.as_str()) {
            return Err("paper.record.required");
        }
        seen.push(paper.as_str());
    }
    serde_json::to_vec(&json!({ "operation": "select", "recordId": id, "paperIds": paper_ids })).map_err(|_| "paper.record.required")
}

pub(crate) fn parse_source_impact(bytes: &[u8]) -> Result<SourceImpact, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid record".to_string())?;
    let record_id = value.get("recordId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid record".to_string())?;
    let items = value.get("items").and_then(Value::as_array).ok_or_else(|| "Invalid record".to_string())?;
    Ok(SourceImpact {
        record_id: record_id.to_string(),
        method_changed: value.get("methodStatus").and_then(Value::as_str) == Some("changed"),
        items: items.iter().filter_map(impact_item).take(32).collect(),
        attempts: value.get("affectedAttempts").and_then(Value::as_array).map(|items| items.iter().filter_map(attempt).take(32).collect()).unwrap_or_default(),
        reports: value.get("affectedReportIds").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| item.as_str().filter(|id| is_identity(id)).map(str::to_string)).take(64).collect()).unwrap_or_default(),
    })
}

fn impact_item(value: &Value) -> Option<ImpactItem> {
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let status = SourceStatus::parse(value.get("status").and_then(Value::as_str)?)?;
    let candidates = value
        .get("candidatePaperIds")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().filter(|id| is_identity(id)).map(str::to_string)).take(32).collect())
        .unwrap_or_default();
    Some(ImpactItem { paper_id: paper_id.to_string(), status, pdf_changed: value.get("pdfChanged").and_then(Value::as_bool).unwrap_or(false), structured_changed: value.get("structuredChanged").and_then(Value::as_bool).unwrap_or(false), candidates })
}

fn review(value: &Value) -> Option<(LocalReview, String)> {
    let decision = LocalReview::parse(value.get("decision").and_then(Value::as_str)?)?;
    Some((decision, clip(value.get("note"), 2000)))
}

fn selection(value: &Value) -> Option<RereadSelection> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let paper_ids: Vec<String> = value
        .get("paperIds")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().filter(|id| is_identity(id)).map(str::to_string)).take(32).collect())
        .unwrap_or_default();
    (!paper_ids.is_empty()).then(|| RereadSelection { id: id.to_string(), created_at: clip(value.get("createdAt"), 40), paper_ids })
}

fn required(value: &str, limit: usize) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || value.chars().count() > limit {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn clip(value: Option<&Value>, limit: usize) -> String {
    value.and_then(Value::as_str).map(str::trim).unwrap_or("").chars().take(limit).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WatchStatus {
    Changed,
    Unchanged,
    Unknown,
    Unsupported,
}

impl WatchStatus {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Changed => "paper.record.watch.changed",
            Self::Unchanged => "paper.record.watch.unchanged",
            Self::Unknown => "paper.record.watch.unknown",
            Self::Unsupported => "paper.record.watch.unsupported",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "changed" => Some(Self::Changed),
            "unchanged" => Some(Self::Unchanged),
            "unknown" => Some(Self::Unknown),
            "unsupported" => Some(Self::Unsupported),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WatchVersion {
    pub name: String,
    pub latest: String,
    pub status: WatchStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WatchCheck {
    pub checked_at: String,
    pub rows: Vec<WatchVersion>,
    pub reports: Vec<String>,
    pub attempts: Vec<AttemptRef>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResearchWatch {
    pub scheduled: bool,
    pub running: bool,
    pub next: String,
    pub check: Option<WatchCheck>,
    pub error: String,
    pub loaded: bool,
}

pub(crate) fn record_watch_request(id: &str, operation: Option<&str>) -> Option<Vec<u8>> {
    if !is_identity(id) {
        return None;
    }
    let value = match operation {
        None => json!({ "method": "GET", "path": "/api/research-watch", "body": Value::Null }),
        Some(operation) if matches!(operation, "check" | "schedule" | "pause") => json!({ "method": "POST", "path": "/api/research-watch", "body": { "recordId": id, "operation": operation } }),
        Some(_) => return None,
    };
    serde_json::to_vec(&value).ok()
}

pub(crate) fn arxiv_abs(latest: &str) -> Option<String> {
    let body = match latest.rsplit_once('/') {
        Some((prefix, body)) if !prefix.is_empty() && prefix.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'.' || byte == b'-') => body,
        Some(_) => return None,
        None => latest,
    };
    let (digits, revision) = body.split_once('v')?;
    let (whole, fraction) = match digits.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (digits, None),
    };
    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) || revision.is_empty() || !revision.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if fraction.is_some_and(|fraction| fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit())) {
        return None;
    }
    let url = format!("https://arxiv.org/abs/{latest}");
    super::model::open_link(&url).then_some(url)
}

pub(crate) fn parse_research_watch(bytes: &[u8], record_id: &str) -> Result<ResearchWatch, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Research check unavailable".to_string())?;
    let status = value.get("status").and_then(Value::as_u64).ok_or_else(|| "Research check unavailable".to_string())?;
    if status != 200 {
        let message = value.get("body").and_then(|body| body.get("error")).and_then(Value::as_str).filter(|message| !message.is_empty()).unwrap_or("Research check unavailable");
        return Err(message.chars().take(500).collect());
    }
    let body = value.get("body").ok_or_else(|| "Research check unavailable".to_string())?;
    let watch = body.get("watches").and_then(Value::as_array).and_then(|items| items.iter().find(|item| item.get("recordId").and_then(Value::as_str) == Some(record_id)));
    let update = body.get("updates").and_then(Value::as_array).and_then(|items| items.iter().find(|item| item.get("researchRecordId").and_then(Value::as_str) == Some(record_id)));
    let fault = body.get("fault").and_then(Value::as_str).unwrap_or("");
    let update_error = update.and_then(|item| item.get("error")).and_then(Value::as_str).unwrap_or("");
    let error = if !fault.is_empty() { fault } else { update_error };
    Ok(ResearchWatch {
        scheduled: watch.and_then(|item| item.get("scheduled")).and_then(Value::as_bool).unwrap_or(false),
        running: watch.and_then(|item| item.get("running")).and_then(Value::as_bool).unwrap_or(false),
        next: watch.and_then(|item| item.get("next")).and_then(Value::as_str).unwrap_or("").chars().take(40).collect(),
        check: update.and_then(|item| item.get("result")).filter(|result| !result.is_null()).and_then(watch_check),
        error: error.chars().take(500).collect(),
        loaded: true,
    })
}

fn watch_check(value: &Value) -> Option<WatchCheck> {
    let mut rows = Vec::new();
    for key in ["papers", "datasets"] {
        if let Some(items) = value.get(key).and_then(Value::as_array) {
            rows.extend(items.iter().filter_map(watch_version));
        }
    }
    rows.truncate(64);
    Some(WatchCheck {
        checked_at: clip(value.get("checkedAt"), 40),
        rows,
        reports: value.get("affectedReportIds").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| item.as_str().filter(|id| is_identity(id)).map(str::to_string)).take(64).collect()).unwrap_or_default(),
        attempts: value.get("affectedAttempts").and_then(Value::as_array).map(|items| items.iter().filter_map(attempt).take(32).collect()).unwrap_or_default(),
    })
}

fn watch_version(value: &Value) -> Option<WatchVersion> {
    let status = WatchStatus::parse(value.get("status").and_then(Value::as_str)?)?;
    let latest = value.get("latest").and_then(Value::as_str).unwrap_or("");
    Some(WatchVersion { name: clip(value.get("name"), 200), latest: latest.chars().take(80).collect(), status })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn research_revision_keeps_screening_evidence_and_a_reread() {
        let id = "ab".repeat(32);
        let paper = "cd".repeat(32);
        let report = "ef".repeat(32);
        let item = "11".repeat(32);
        let attempt_id = "22".repeat(32);
        let selection = "33".repeat(32);
        let listed = parse_record_list(json!({"records": [
            {"id": id, "question": " Which conditions? ", "scope": "Table III", "inclusion": "Measured", "exclusion": "Unlabeled", "createdAt": "2026-12-02T00:00:00Z", "decisions": [{"paperId": paper, "decision": "include", "reason": "Reported the table"}], "evidence": [{"paperId": paper, "reportId": report, "stance": "support", "note": "Same table"}], "attempts": [{"paperId": paper, "itemId": item, "attemptId": attempt_id, "recipe": "fisher-1936-table3-sepal-length-v1", "status": "completed", "startedAt": "2026-12-01T00:00:00Z"}]},
            {"id": "short", "question": "Dropped"}
        ]}).to_string().as_bytes()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].question, "Which conditions?");
        assert_eq!(listed[0].decisions[0].decision, Screening::Include);
        assert!(listed[0].attempts[0].label.starts_with("Fisher Table III"));
        assert!(listed[0].attempts[0].fisher);
        assert!(listed[0].attempts[0].document_id.is_empty());
        let opened = parse_saved_revision(json!({"id": id, "question": "Which conditions?", "scope": "Table III", "inclusion": "Measured", "exclusion": "Unlabeled", "parentId": id, "review": {"decision": "accepted", "note": "Checked by me"}, "selections": [{"id": selection, "createdAt": "2026-12-03T00:00:00Z", "paperIds": [paper]}], "decisions": [{"paperId": paper, "decision": "pending", "reason": "Need the units"}], "evidence": [{"paperId": paper, "stance": "gap", "note": "No report yet"}]}).to_string().as_bytes()).unwrap();
        assert_eq!(opened.parent_id, id);
        assert!(revision_includes(&opened, None));
        assert!(revision_includes(&opened, Some(&paper)));
        assert!(!revision_includes(&opened, Some(&id)));
        assert_eq!(opened.review, Some((LocalReview::Accepted, "Checked by me".to_string())));
        assert_eq!(opened.evidence[0].stance, EvidenceStance::Gap);
        assert_eq!(opened.selections[0].paper_ids, vec![paper.clone()]);
        let choice = ScreeningChoice { paper_id: paper.clone(), decision: Screening::Pending, reason: "Need the units".into() };
        let body = record_create_request(Some(&id), "Which conditions?", "Table III", "Measured", "Unlabeled", &[choice.clone()], &opened.evidence, &listed[0].attempts, None).unwrap();
        let value: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["parentId"], id);
        assert_eq!(value["evidence"][0]["reportId"], Value::Null);
        assert!(value.get("sourceKind").is_none());
        assert_eq!(value["attempts"][0]["attemptId"], attempt_id);
        let blank = EvidenceLink { paper_id: paper.clone(), report_id: String::new(), html: false, stance: EvidenceStance::Gap, note: " ".into() };
        assert!(record_create_request(None, "Which conditions?", "Table III", "Measured", "Unlabeled", &[choice.clone()], &[blank], &[], None).is_err());
        assert!(record_create_request(None, " ", "Table III", "Measured", "Unlabeled", &[], &[], &[], None).is_err());
        let reviewed = record_create_request(None, "Which conditions?", "Table III", "Measured", "Unlabeled", &[choice.clone()], &[], &[], Some((LocalReview::Accepted, "Checked by me"))).unwrap();
        let reviewed: Value = serde_json::from_slice(&reviewed).unwrap();
        assert_eq!(reviewed["review"]["decision"], "accepted");
        assert_eq!(reviewed["review"]["note"], "Checked by me");
        assert!(reviewed["review"].get("identityScope").is_none());
        assert!(record_create_request(None, "Which conditions?", "Table III", "Measured", "Unlabeled", &[choice.clone()], &[], &[], Some((LocalReview::Accepted, " "))).is_err());
        let cited = cited_report(json!({"id": report, "title": "Table III", "sections": [{"heading": "Results", "evidence": [{"paperId": paper, "quote": ""}]}], "matrix": {"cells": [{"paperId": id, "evidence": [{"paperId": paper}]}]}}).to_string().as_bytes()).unwrap();
        assert_eq!(cited.papers, vec![paper.clone()]);
        assert!(cited_report(json!({"id": report, "title": "No evidence", "paperIds": [paper]}).to_string().as_bytes()).unwrap().papers.is_empty());
        let found = parse_attempt_list(json!({"attempts": [{"paperId": paper, "documentId": paper, "annotationId": report, "itemId": item, "attemptId": attempt_id, "profile": "plant", "policy": "hold", "seed": 1, "status": "completed", "startedAt": "2026-12-01T00:00:00Z"}, {"paperId": "short", "itemId": item, "attemptId": attempt_id}]}).to_string().as_bytes()).unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].label.contains("plant / hold, seed 1"));
        assert!(found[0].handoff);
        assert!(!found[0].fisher);
        assert_eq!(found[0].document_id, paper);
        assert_eq!(found[0].annotation_id, report);
        assert!(!listed[0].attempts[0].handoff);
        assert!(record_attempts_request(&[paper.clone()]).is_ok());
        assert!(record_attempts_request(&[]).is_err());
        let impact = parse_source_impact(json!({"recordId": id, "methodStatus": "changed", "items": [{"paperId": paper, "status": "changed", "pdfChanged": true, "structuredChanged": false, "candidatePaperIds": [id]}, {"paperId": "short", "status": "changed"}], "affectedAttempts": [{"paperId": paper, "itemId": item, "attemptId": attempt_id, "page": 3, "status": "completed", "startedAt": "2026-12-01T00:00:00Z", "recipe": "fisher"}], "affectedReportIds": [report, "short"]}).to_string().as_bytes()).unwrap();
        assert!(impact.method_changed);
        assert_eq!(impact.items[0].status, SourceStatus::Changed);
        assert!(impact.items[0].pdf_changed);
        assert_eq!(impact.items[0].candidates, vec![id.clone()]);
        assert_eq!(impact.attempts[0].page, 3);
        assert_eq!(impact.reports, vec![report.clone()]);
        assert!(record_select_request(&id, &[paper.clone()]).is_ok());
        assert!(record_select_request(&id, &[]).is_err());
        let older = "44".repeat(32);
        let newer = "55".repeat(32);
        let catalog = parse_dataset_catalog(json!([
            {"datasetId": report, "name": "Iris", "archived": false, "versions": [{"versionId": older, "availability": "present"}, {"versionId": newer, "availability": "missing"}]},
            {"datasetId": "short", "name": "Dropped", "archived": false, "versions": []}
        ]).to_string().as_bytes()).unwrap();
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog[0].versions[0].version_id, newer);
        assert!(!catalog[0].versions[0].present);
        assert!(catalog[0].versions[1].present);
        let pinned = parse_saved_revision(json!({"id": id, "question": "Which conditions?", "scope": "Table III", "inclusion": "Measured", "exclusion": "Unlabeled", "dataVersions": [{"datasetId": report, "versionId": older, "name": "Iris", "sha256": newer}]}).to_string().as_bytes()).unwrap();
        assert_eq!(pinned.data_versions[0].name, "Iris");
        let saved = record_save_versions(&body, &[(report.clone(), older.clone())]).unwrap();
        let saved: Value = serde_json::from_slice(&saved).unwrap();
        assert_eq!(saved["operation"], "saverecord");
        assert_eq!(saved["datasets"][0]["versionId"], older);
        assert_eq!(saved["record"]["operation"], "create");
        assert!(record_save_versions(&body, &[(report.clone(), older.clone()), (report.clone(), newer)]).is_err());
        assert!(record_save_versions(&body, &[]).is_ok());
        let request = record_watch_request(&id, Some("check")).unwrap();
        let request: Value = serde_json::from_slice(&request).unwrap();
        assert_eq!(request["method"], "POST");
        assert_eq!(request["body"]["operation"], "check");
        assert!(record_watch_request(&id, Some("export")).is_none());
        assert_eq!(arxiv_abs("1706.03762v2").as_deref(), Some("https://arxiv.org/abs/1706.03762v2"));
        assert_eq!(arxiv_abs("cs.lg/9901.2v3").as_deref(), Some("https://arxiv.org/abs/cs.lg/9901.2v3"));
        assert!(arxiv_abs("not-a-version").is_none());
        let overview = parse_research_watch(json!({"status": 200, "body": {"watches": [{"recordId": id, "scheduled": true, "running": false, "next": "2026-12-13T09:00:00Z"}, {"recordId": paper, "scheduled": false, "running": true}], "updates": [{"researchRecordId": paper, "result": null, "error": "other"}, {"researchRecordId": id, "result": {"checkedAt": "2026-12-12T00:00:00Z", "papers": [{"name": "Table III", "latest": "1706.03762v2", "status": "changed"}], "datasets": [{"name": "Iris", "latest": older, "status": "unchanged"}], "affectedReportIds": [report, "short"], "affectedAttempts": [{"paperId": paper, "itemId": item, "attemptId": attempt_id, "page": 3, "status": "completed", "startedAt": "2026-12-01T00:00:00Z"}]}, "error": null}], "fault": null}}).to_string().as_bytes(), &id).unwrap();
        assert!(overview.scheduled);
        assert!(!overview.running);
        assert_eq!(overview.check.as_ref().unwrap().rows[0].status, WatchStatus::Changed);
        assert_eq!(overview.check.as_ref().unwrap().rows[1].name, "Iris");
        assert_eq!(overview.check.as_ref().unwrap().reports, vec![report.clone()]);
        assert_eq!(overview.check.as_ref().unwrap().attempts[0].page, 3);
        assert!(parse_research_watch(br#"{"status":400,"body":{"error":"Choose Check now, Schedule or Pause"}}"#, &id).is_err());
        let index = accept_record_index(json!({"schema":"pero.research-record-index.v1","recordId":id,"omitted":["Question and scope","Notes and screening reasons"]}).to_string().as_bytes(), &id).unwrap();
        let index = String::from_utf8(index).unwrap();
        assert!(index.contains("\n  \"schema\""));
        assert!(index.contains("Question and scope"));
        assert!(accept_record_index(json!({"schema":"pero.research-record-index.v1","recordId":paper}).to_string().as_bytes(), &id).is_err());
        assert!(record_export_request(&id).is_some());
        assert!(record_export_request("short").is_none());
        let handoff = record_handoff_request(&id, &item, &attempt_id).unwrap();
        let handoff: Value = serde_json::from_slice(&handoff).unwrap();
        assert_eq!(handoff["includeNotes"], true);
        assert!(record_handoff_request("short", &item, &attempt_id).is_none());
        assert!(accept_handoff(b"PK\x03\x04rest").is_ok());
        assert!(accept_handoff(b"not-a-zip").is_err());
        assert!(parse_saved_revision(br#"{"id":"short"}"#).is_err());
    }
}
