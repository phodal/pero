use super::*;

pub(crate) fn report_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/reports/{id}"))
}

pub(crate) fn report_export_path(id: &str, format: &str) -> Option<String> {
    if !is_identity(id) || !matches!(format, "markdown" | "json") {
        return None;
    }
    Some(format!("/api/reports/{id}/export?format={format}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportExport {
    pub filename: String,
    pub content: String,
    pub mime: String,
}

pub(crate) fn parse_report_export(bytes: &[u8]) -> Result<ReportExport, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid export".to_string())?;
    let filename = value.get("filename").and_then(Value::as_str).map(str::trim).filter(|name| !name.is_empty() && name.len() <= 80 && !name.chars().any(|character| character.is_control() || character == '/' || character == '\\')).ok_or_else(|| "Invalid export".to_string())?;
    let mime = value.get("mime").and_then(Value::as_str).filter(|mime| *mime == "text/markdown" || *mime == "application/json").ok_or_else(|| "Invalid export".to_string())?;
    let content = value.get("content").and_then(Value::as_str).unwrap_or("");
    Ok(ReportExport { filename: filename.to_string(), content: content.to_string(), mime: mime.to_string() })
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn study_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/studies/{id}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportCitation {
    pub paper_id: String,
    pub passage_id: String,
    pub quote: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportSectionView {
    pub heading: String,
    pub content: String,
    pub quotes: Vec<ReportCitation>,
    pub paper_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportView {
    pub id: String,
    pub title: String,
    pub limitations: String,
    pub sections: Vec<ReportSectionView>,
    pub matrix: Option<ReportMatrix>,
    pub experiments: Vec<ReportExperiment>,
    pub intent_id: String,
    pub pages: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExperimentStatus {
    Passed,
    Failed,
    Blocked,
    NotRun,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ExperimentFile {
    pub path: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportExperiment {
    pub title: String,
    pub status: ExperimentStatus,
    pub expected: String,
    pub observed: String,
    pub limitations: String,
    pub quotes: Vec<ReportCitation>,
    pub paper_ids: Vec<String>,
    pub commands: Vec<String>,
    pub files: Vec<ExperimentFile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StudyFinding {
    pub text: String,
    pub quotes: Vec<ReportCitation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StudyAction {
    Read,
    Search,
    Note,
    Finalize,
}

impl StudyAction {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Read => "paper.study.read",
            Self::Search => "paper.study.search",
            Self::Note => "paper.study.note",
            Self::Finalize => "paper.study.submit",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StudyStep {
    pub action: StudyAction,
    pub page: Option<u32>,
    pub query: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StudyBudget {
    pub used: u32,
    pub limit: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StudyView {
    pub id: String,
    pub question: String,
    pub gaps: Vec<String>,
    pub findings: Vec<StudyFinding>,
    pub report: Option<ReportView>,
    pub paper_ids: Vec<String>,
    pub intent_id: String,
    pub steps: Vec<StudyStep>,
    pub budget: StudyBudget,
}

/// One research step, in the order the study recorded it.
pub(crate) fn study_step_line(action: &str, page: Option<&str>, query: &str) -> String {
    let mut line = action.to_string();
    if let Some(page) = page {
        line.push_str(" — ");
        line.push_str(page);
    }
    if !query.is_empty() {
        line.push_str(": ");
        line.push_str(query);
    }
    line
}

pub(crate) fn parse_report(bytes: &[u8]) -> Result<ReportView, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid report".to_string())?;
    report_from_value(&value).ok_or_else(|| "Invalid report".to_string())
}

pub(crate) fn parse_study(bytes: &[u8]) -> Result<StudyView, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid study".to_string())?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid study".to_string())?;
    let question = value.get("question").and_then(Value::as_str).filter(|question| !question.is_empty()).ok_or_else(|| "Invalid study".to_string())?;
    Ok(StudyView {
        id: id.to_string(),
        question: question.to_string(),
        gaps: string_list(value.get("gaps")),
        findings: value
            .get("findings")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(study_finding).take(40).collect())
            .unwrap_or_default(),
        report: value.get("report").and_then(report_from_value),
        paper_ids: paper_id_list(value.get("paperIds")),
        intent_id: value.get("intentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        steps: value.get("steps").and_then(Value::as_array).map(|items| items.iter().filter_map(study_step).take(24).collect()).unwrap_or_default(),
        budget: study_budget(value.get("budget")),
    })
}

fn study_step(value: &Value) -> Option<StudyStep> {
    let action = match value.get("action").and_then(Value::as_str) {
        Some("read") => StudyAction::Read,
        Some("search") => StudyAction::Search,
        Some("note") => StudyAction::Note,
        Some("finalize") => StudyAction::Finalize,
        _ => return None,
    };
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| (1..=10_000).contains(page));
    let query = value.get("query").and_then(Value::as_str).unwrap_or("").trim().chars().take(500).collect();
    Some(StudyStep { action, page, query })
}

fn study_budget(value: Option<&Value>) -> StudyBudget {
    let number = |key: &str, max: u32| value.and_then(|budget| budget.get(key)).and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).filter(|count| *count <= max);
    StudyBudget { used: number("used", 24).unwrap_or(0), limit: number("limit", 24).filter(|limit| *limit >= 1).unwrap_or(24) }
}

fn study_finding(value: &Value) -> Option<StudyFinding> {
    let text = value.get("text").and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty())?;
    Some(StudyFinding { text: text.chars().take(4000).collect(), quotes: citation_list(value.get("evidence")) })
}

fn report_experiment(value: &Value) -> Option<ReportExperiment> {
    let title = value.get("title").and_then(Value::as_str).map(str::trim).filter(|title| !title.is_empty() && title.chars().count() <= 200)?;
    let status = match value.get("status").and_then(Value::as_str) {
        Some("passed") => ExperimentStatus::Passed,
        Some("failed") => ExperimentStatus::Failed,
        Some("blocked") => ExperimentStatus::Blocked,
        Some("not-run") => ExperimentStatus::NotRun,
        _ => return None,
    };
    let clip = |key: &str, limit: usize| value.get(key).and_then(Value::as_str).unwrap_or("").trim().chars().take(limit).collect::<String>();
    let commands = value.get("commands").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| item.as_str().map(str::trim).filter(|command| !command.is_empty()).map(|command| command.chars().take(2000).collect::<String>())).take(12).collect()).unwrap_or_default();
    let files = value.get("files").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| {
        let path = item.get("path").and_then(Value::as_str).map(str::trim).filter(|path| !path.is_empty() && path.chars().count() <= 200 && !path.chars().any(char::is_control))?;
        let content = item.get("content").and_then(Value::as_str).unwrap_or("").chars().take(4000).collect::<String>();
        Some(ExperimentFile { path: path.to_string(), content })
    }).take(12).collect()).unwrap_or_default();
    Some(ReportExperiment { title: title.to_string(), status, expected: clip("expected", 4000), observed: clip("observed", 12000), limitations: clip("limitations", 4000), quotes: citation_list(value.get("evidence")), paper_ids: paper_id_list(value.get("paperIds")), commands, files })
}

fn citation_list(value: Option<&Value>) -> Vec<ReportCitation> {
    value.and_then(Value::as_array).map(|items| {
        items.iter().take(8).map(|item| {
            let quote = item.get("quote").and_then(Value::as_str).filter(|quote| !quote.trim().is_empty()).unwrap_or("").chars().take(4000).collect();
            let paper_id = item.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            let passage_id = item.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            ReportCitation { paper_id, passage_id, quote }
        }).collect()
    }).unwrap_or_default()
}

pub(crate) fn study_continuation(study: &StudyView) -> Value {
    serde_json::json!({ "paperIds": study.paper_ids, "fullText": true, "studyId": study.id })
}

fn report_from_value(value: &Value) -> Option<ReportView> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
    let sections = value
        .get("sections")
        .and_then(Value::as_array)
        .map(|sections| {
            sections
                .iter()
                .filter_map(|section| {
                    let heading = section.get("heading").and_then(Value::as_str).filter(|heading| !heading.is_empty())?;
                    let content = section.get("content").and_then(Value::as_str).unwrap_or("").to_string();
                    let quotes = citation_list(section.get("evidence"));
                    Some(ReportSectionView { heading: heading.to_string(), content, quotes, paper_ids: paper_id_list(section.get("paperIds")) })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(ReportView {
        id: id.to_string(),
        title: title.to_string(),
        limitations: value.get("limitations").and_then(Value::as_str).unwrap_or("").to_string(),
        sections,
        matrix: value.get("matrix").and_then(report_matrix),
        experiments: value.get("experiments").and_then(Value::as_array).map(|items| items.iter().filter_map(report_experiment).take(12).collect()).unwrap_or_default(),
        intent_id: value.get("intentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        pages: value.get("presentation").and_then(Value::as_str) == Some("pages"),
    })
}
