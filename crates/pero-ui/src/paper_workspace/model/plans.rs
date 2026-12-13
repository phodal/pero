use super::*;

/// The new research plan keeps this paper unless five other papers are already chosen.
pub(crate) fn program_paper_matches(title: &str, query: &str) -> bool {
    query.is_empty() || title.to_lowercase().contains(&query.to_lowercase())
}

pub(crate) fn program_seed(seeds: &[String], id: &str) -> Vec<String> {
    if id.is_empty() || seeds.iter().any(|seed| seed == id) || seeds.len() >= 5 {
        return seeds.to_vec();
    }
    let mut next = seeds.to_vec();
    next.push(id.to_string());
    next
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramSummary {
    pub id: String,
    pub question: String,
    pub rounds: u32,
    pub round_limit: u32,
    pub stop_reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramClaim {
    pub text: String,
    pub stance: String,
    pub quote: String,
    pub paper_id: String,
    pub report_id: String,
    pub passage_id: String,
    pub source_url: String,
    pub source_kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramRound {
    pub number: u32,
    pub question: String,
    pub claims: Vec<ProgramClaim>,
    pub gaps: Vec<String>,
    pub next_action: String,
    pub new_evidence: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramCandidate {
    pub title: String,
    pub decision: String,
    pub reason: String,
    pub blocker: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramJob {
    pub label: String,
    pub status: String,
    pub error: String,
    pub notes: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramDetail {
    pub id: String,
    pub question: String,
    pub scope: String,
    pub inclusion: String,
    pub exclusion: String,
    pub acquisition: String,
    pub deadline: String,
    pub rounds: u32,
    pub round_limit: u32,
    pub searches: u32,
    pub search_limit: u32,
    pub reads: u32,
    pub read_limit: u32,
    pub candidate_count: u32,
    pub candidate_limit: u32,
    pub downloads: u32,
    pub download_limit: u32,
    pub download_bytes: u32,
    pub download_byte_limit: u32,
    pub model_requests_used: Option<u32>,
    pub runtime_status: Option<String>,
    pub model_request_limit: u32,
    pub app_calls_used: Option<u32>,
    pub app_call_limit: u32,
    pub idle_limit: u32,
    pub gaps: Vec<String>,
    pub stop_reason: String,
    pub committed: Vec<ProgramRound>,
    pub candidates: Vec<ProgramCandidate>,
    pub jobs: Vec<ProgramJob>,
    pub studies: Vec<ProgramStudy>,
    pub seeds: Vec<String>,
    pub round_page: ProgramPage,
    pub candidate_page: ProgramPage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramStudy {
    pub id: String,
    pub question: String,
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlanSource {
    SavedOnly,
    PublicPdf,
    PublicFulltext,
}

impl PlanSource {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::SavedOnly => "saved_only",
            Self::PublicPdf => "public_pdf",
            Self::PublicFulltext => "public_fulltext",
        }
    }

    #[cfg_attr(not(feature = "native"), allow(dead_code))]
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::SavedOnly => "paper.program.saved",
            Self::PublicPdf => "paper.program.public_pdf",
            Self::PublicFulltext => "paper.program.public_html",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PlanBudget {
    pub rounds: u32,
    pub searches: u32,
    pub reads: u32,
    pub model_requests: u32,
    pub idle: u32,
    pub minutes: u32,
}

impl PlanBudget {
    pub(crate) fn standard() -> Self {
        Self { rounds: 3, searches: 8, reads: 24, model_requests: 40, idle: 2, minutes: 30 }
    }

    fn supported(self) -> bool {
        (1..=32).contains(&self.rounds) && (1..=100).contains(&self.searches) && (1..=500).contains(&self.reads) && (1..=500).contains(&self.model_requests) && (1..=10).contains(&self.idle) && (1..=240).contains(&self.minutes)
    }
}

pub(crate) fn program_create_request(
    request_id: &str,
    question: &str,
    scope: &str,
    inclusion: &str,
    exclusion: &str,
    seeds: &[String],
    source: PlanSource,
    budget: PlanBudget,
) -> Result<Vec<u8>, &'static str> {
    let request_id = request_id.trim();
    let fields = [question.trim(), scope.trim(), inclusion.trim(), exclusion.trim()];
    if !budget.supported() || request_id.is_empty() || request_id.chars().count() > 200 || fields.iter().any(|field| field.is_empty() || field.chars().count() > 4000) {
        return Err("paper.program.required");
    }
    if seeds.is_empty() {
        return Err("paper.program.select_first");
    }
    if seeds.len() > 5 || seeds.iter().any(|id| !is_identity(id)) {
        return Err("paper.program.required");
    }
    let mut unique = seeds.to_vec();
    unique.sort();
    unique.dedup();
    if unique.len() != seeds.len() {
        return Err("paper.program.required");
    }
    serde_json::to_vec(&serde_json::json!({
        "operation": "create",
        "requestId": request_id,
        "question": fields[0],
        "scope": fields[1],
        "inclusion": fields[2],
        "exclusion": fields[3],
        "seedPaperIds": seeds,
        "acquisition": source.as_str(),
        "limits": {"rounds": budget.rounds, "searches": budget.searches, "reads": budget.reads, "modelRequests": budget.model_requests},
        "minutes": budget.minutes,
        "noProgressLimit": budget.idle
    }))
    .map_err(|_| "paper.program.required")
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn program_list_request(offset: u32) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({"operation": "list", "offset": offset, "limit": 20})).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramList {
    pub items: Vec<ProgramSummary>,
    pub next_offset: Option<u32>,
}

pub(crate) fn program_read_request(id: &str, round_offset: u32, candidate_offset: u32) -> Option<Vec<u8>> {
    is_identity(id).then(|| {
        serde_json::to_vec(&serde_json::json!({
            "operation": "read",
            "programId": id,
            "roundOffset": round_offset,
            "roundLimit": 1,
            "offset": candidate_offset,
            "limit": 10
        }))
        .unwrap_or_default()
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramPage {
    pub offset: u32,
    pub total: u32,
    pub next_offset: Option<u32>,
}

pub(crate) fn parse_programs(bytes: &[u8]) -> Result<ProgramList, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid research plans".to_string())?;
    Ok(ProgramList {
        items: value.get("programs").and_then(Value::as_array).map(|items| items.iter().filter_map(program_summary).collect()).unwrap_or_default(),
        next_offset: value.get("page").and_then(|page| page.get("nextOffset")).and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok()),
    })
}

pub(crate) fn parse_program(bytes: &[u8]) -> Result<ProgramDetail, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid research plan".to_string())?;
    program_detail(&value).ok_or_else(|| "Invalid research plan".to_string())
}

fn program_summary(value: &Value) -> Option<ProgramSummary> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let protocol = value.get("protocol")?;
    let question = protocol.get("question").and_then(Value::as_str).filter(|question| !question.is_empty())?;
    Some(ProgramSummary {
        id: id.to_string(),
        question: question.to_string(),
        rounds: number(value.get("usage").and_then(|usage| usage.get("rounds"))),
        round_limit: number(protocol.get("limits").and_then(|limits| limits.get("rounds"))),
        stop_reason: value.get("stopReason").and_then(Value::as_str).unwrap_or("").to_string(),
    })
}

fn program_detail(value: &Value) -> Option<ProgramDetail> {
    let summary = program_summary(value)?;
    let protocol = value.get("protocol")?;
    Some(ProgramDetail {
        id: summary.id,
        question: summary.question,
        scope: protocol.get("scope").and_then(Value::as_str).unwrap_or("").to_string(),
        inclusion: protocol.get("inclusion").and_then(Value::as_str).unwrap_or("").to_string(),
        exclusion: protocol.get("exclusion").and_then(Value::as_str).unwrap_or("").to_string(),
        acquisition: protocol.get("acquisition").and_then(Value::as_str).filter(|mode| matches!(*mode, "saved_only" | "public_pdf" | "public_fulltext")).unwrap_or("").to_string(),
        deadline: protocol.get("deadline").and_then(Value::as_str).unwrap_or("").to_string(),
        rounds: summary.rounds,
        round_limit: summary.round_limit,
        searches: number(value.get("usage").and_then(|usage| usage.get("searches"))),
        search_limit: number(protocol.get("limits").and_then(|limits| limits.get("searches"))),
        reads: number(value.get("usage").and_then(|usage| usage.get("reads"))),
        read_limit: number(protocol.get("limits").and_then(|limits| limits.get("reads"))),
        candidate_count: number(value.get("usage").and_then(|usage| usage.get("candidates"))),
        candidate_limit: number(protocol.get("limits").and_then(|limits| limits.get("candidates"))),
        downloads: number(value.get("usage").and_then(|usage| usage.get("downloads"))),
        download_limit: number(protocol.get("limits").and_then(|limits| limits.get("downloads"))),
        download_bytes: number(value.get("usage").and_then(|usage| usage.get("downloadBytes"))),
        download_byte_limit: number(protocol.get("limits").and_then(|limits| limits.get("downloadBytes"))),
        model_requests_used: runtime_used(value, "modelRequestsUsed"),
        runtime_status: runtime_status(value),
        model_request_limit: number(protocol.get("limits").and_then(|limits| limits.get("modelRequests"))),
        app_calls_used: runtime_used(value, "appCallsUsed"),
        app_call_limit: number(protocol.get("limits").and_then(|limits| limits.get("appCalls"))),
        idle_limit: protocol.get("noProgressLimit").and_then(Value::as_u64).and_then(|value| u32::try_from(value).ok()).filter(|value| (1..=10).contains(value)).unwrap_or(2),
        gaps: value
            .get("gaps")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(|item| item.as_str().filter(|text| !text.is_empty()).map(str::to_string)).collect())
            .unwrap_or_default(),
        stop_reason: summary.stop_reason,
        committed: program_rounds(value.get("rounds")),
        candidates: program_candidates(value.get("candidates")),
        jobs: program_jobs(value.get("jobs")),
        studies: program_studies(value.get("studies")),
        seeds: program_seeds(protocol),
        round_page: program_page(value.get("roundPage")),
        candidate_page: program_page(value.get("candidatePage")),
    })
}

fn program_page(value: Option<&Value>) -> ProgramPage {
    let Some(value) = value else {
        return ProgramPage { offset: 0, total: 0, next_offset: None };
    };
    ProgramPage {
        offset: number(value.get("offset")),
        total: number(value.get("total")),
        next_offset: value.get("nextOffset").and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok()),
    }
}

fn program_seeds(protocol: &Value) -> Vec<String> {
    let mut seen = Vec::new();
    protocol
        .get("seedPaperIds")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().filter(|id| is_identity(id)).map(str::to_string))
                .filter(|id| {
                    if seen.contains(id) {
                        false
                    } else {
                        seen.push(id.clone());
                        true
                    }
                })
                .take(5)
                .collect()
        })
        .unwrap_or_default()
}

fn program_studies(value: Option<&Value>) -> Vec<ProgramStudy> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let question = item.get("question").and_then(Value::as_str).filter(|question| !question.is_empty())?;
                    Some(ProgramStudy { id: id.to_string(), question: question.to_string() })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn stop_key(reason: &str) -> Option<&'static str> {
    match reason {
        "round_limit" => Some("paper.program.stop.round_limit"),
        "no_progress" => Some("paper.program.stop.no_progress"),
        "user_stopped" => Some("paper.program.stop.user_stopped"),
        "scope_exhausted" => Some("paper.program.stop.scope_exhausted"),
        "budget_exhausted" => Some("paper.program.stop.budget_exhausted"),
        "ready_for_review" => Some("paper.program.stop.ready_for_review"),
        "runtime_incomplete" => Some("paper.program.stop.runtime_incomplete"),
        "deadline_reached" => Some("paper.program.stop.deadline_reached"),
        "storage_capacity" => Some("paper.program.stop.storage_capacity"),
        _ => None,
    }
}

pub(crate) fn acquisition_key(mode: &str) -> Option<&'static str> {
    match mode {
        "saved_only" => Some("paper.program.saved"),
        "public_pdf" => Some("paper.program.public_pdf"),
        "public_fulltext" => Some("paper.program.public_html"),
        _ => None,
    }
}

pub(crate) fn recorded_execution(detail: &ProgramDetail) -> bool {
    detail.model_requests_used.is_some()
}

pub(crate) fn program_opens_on_report(detail: &ProgramDetail, run_open: bool) -> bool {
    run_open || detail.rounds > 0 || !detail.committed.is_empty() || !detail.studies.is_empty() || recorded_execution(detail)
}

pub(super) fn runtime_status(value: &Value) -> Option<String> {
    let status = value.get("runtime").filter(|item| !item.is_null())?.get("status").and_then(Value::as_str)?;
    run_status_key(status).map(|_| status.to_string())
}

fn runtime_used(value: &Value, key: &str) -> Option<u32> {
    let runtime = value.get("runtime").filter(|item| !item.is_null())?;
    runtime.as_object()?;
    Some(number(runtime.get(key)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlanCount {
    Limit,
    Used(u32),
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PlanLine {
    pub label_key: &'static str,
    pub count: PlanCount,
    pub limit: u32,
    pub mebibytes: bool,
}

pub(crate) fn plan_amount(value: u32, mebibytes: bool) -> String {
    if !mebibytes {
        return value.to_string();
    }
    let whole = value / 1_048_576;
    let tenth = u64::from(value % 1_048_576) * 10 / 1_048_576;
    if tenth == 0 { format!("{whole} MiB") } else { format!("{whole}.{tenth} MiB") }
}

pub(crate) fn plan_allowance(detail: &ProgramDetail, started: bool) -> Vec<PlanLine> {
    let counted = |label_key, used: u32, limit, mebibytes| PlanLine {
        label_key,
        count: if started { PlanCount::Used(used) } else { PlanCount::Limit },
        limit,
        mebibytes,
    };
    let reported = |label_key, used: Option<u32>, limit| PlanLine {
        label_key,
        count: match (started, used) {
            (false, _) => PlanCount::Limit,
            (true, Some(used)) => PlanCount::Used(used),
            (true, None) => PlanCount::Unknown,
        },
        limit,
        mebibytes: false,
    };
    vec![
        counted("paper.program.usage.rounds", detail.rounds, detail.round_limit, false),
        counted("paper.program.usage.searches", detail.searches, detail.search_limit, false),
        counted("paper.program.candidates", detail.candidate_count, detail.candidate_limit, false),
        counted("paper.program.usage.reads", detail.reads, detail.read_limit, false),
        counted("paper.program.usage.downloads", detail.downloads, detail.download_limit, false),
        counted("paper.program.usage.bytes", detail.download_bytes, detail.download_byte_limit, true),
        reported("paper.program.budget.models", detail.model_requests_used, detail.model_request_limit),
        reported("paper.program.usage.calls", detail.app_calls_used, detail.app_call_limit),
        PlanLine { label_key: "paper.program.budget.idle", count: PlanCount::Limit, limit: detail.idle_limit, mebibytes: false },
    ]
}
