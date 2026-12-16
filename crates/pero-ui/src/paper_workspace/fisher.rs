//! The pinned Fisher 1936 Table III case. The backend owns the protocol and the run.
use serde_json::{json, Value};

use super::model::{is_identity, is_research_id, page_regions, parse_paper, PdfNote, PdfRegion};

pub(crate) const FISHER_PDF: &str = "d3a49aaa4f2d283931544f58cb12b1174f537642b83def7ae9119a1d8717b740";

pub(crate) fn fisher_pdf(digest: &str) -> bool {
    digest == FISHER_PDF
}

pub(crate) fn fisher_source_note(note: &PdfNote) -> bool {
    note.kind == "figure" && note.page == 4 && note.note.starts_with("Fisher (1936), Table III:")
}

const FISHER_NOTE: &str = "Fisher (1936), Table III: sepal-length within-species sum of squares, 19.1434 cm². Source value visually reviewed; PDF text-layer extraction misses this cell.";

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedFisher {
    pub id: String,
    pub paper_id: String,
    pub document_id: String,
    pub annotation_id: String,
    pub page: u32,
    pub rects: Vec<PdfRegion>,
    pub numerator: String,
    pub denominator: String,
    pub result: String,
    pub numeric: String,
    pub paper: String,
}

pub(crate) fn fisher_receipt_request(item_id: &str, attempt_id: &str, receipt_id: &str) -> Option<Vec<u8>> {
    if !is_research_id(item_id) || !is_attempt_id(attempt_id) || !is_research_id(receipt_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "itemId": item_id, "attemptId": attempt_id, "receiptId": receipt_id })).ok()
}

/// A notebook link must name this receipt before the original PDF cell is checked.
pub(crate) fn parse_fisher_link(bytes: &[u8], item_id: &str, attempt_id: &str, receipt_id: &str) -> Result<Option<CheckedFisher>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid Fisher evidence".to_string())?;
    let snapshot = value.get("snapshot");
    let linked = value.get("schema").and_then(Value::as_str) == Some("pero.fisher-notebook-evidence.v1")
        && value.get("id").and_then(Value::as_str) == Some(receipt_id)
        && snapshot.and_then(|item| item.get("itemId")).and_then(Value::as_str) == Some(item_id)
        && snapshot.and_then(|item| item.get("attemptId")).and_then(Value::as_str) == Some(attempt_id)
        && snapshot.and_then(|item| item.get("paperId")).and_then(Value::as_str).is_some_and(is_research_id)
        && snapshot.and_then(|item| item.get("documentId")).and_then(Value::as_str).is_some_and(is_research_id);
    if !linked {
        return Ok(None);
    }
    let snapshot = snapshot.ok_or_else(|| "Invalid Fisher evidence".to_string())?;
    Ok(Some(CheckedFisher {
        id: receipt_id.to_string(),
        paper_id: snapshot.get("paperId").and_then(Value::as_str).unwrap_or("").to_string(),
        document_id: snapshot.get("documentId").and_then(Value::as_str).unwrap_or("").to_string(),
        annotation_id: snapshot.get("annotationId").and_then(Value::as_str).unwrap_or("").to_string(),
        page: snapshot.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).unwrap_or(0),
        rects: Vec::new(),
        numerator: snapshot.get("exactNumerator").and_then(Value::as_number).map(|number| number.to_string()).unwrap_or_default(),
        denominator: snapshot.get("exactDenominator").and_then(Value::as_number).map(|number| number.to_string()).unwrap_or_default(),
        result: bounded_text(snapshot.get("resultVerdict").and_then(Value::as_str), 40),
        numeric: bounded_text(snapshot.get("numericRecomputation").and_then(Value::as_str), 40),
        paper: bounded_text(snapshot.get("paperVerdict").and_then(Value::as_str), 40),
    }))
}

/// The opened paper and PDF must still be the reviewed Table III cell.
pub(crate) fn fisher_receipt_ready(paper: &[u8], pdf: &[u8], link: &CheckedFisher) -> Option<CheckedFisher> {
    let paper = parse_paper(paper).ok()?;
    if paper.id != link.paper_id {
        return None;
    }
    let pdf: Value = serde_json::from_slice(pdf).ok()?;
    let document = pdf.get("document")?;
    let document_id = document.get("id").and_then(Value::as_str)?;
    let owner = document.get("paperId").and_then(Value::as_str)?;
    let digest = document.get("fileDigest").and_then(Value::as_str)?;
    if document_id != link.document_id || owner != paper.id {
        return None;
    }
    let note = pdf.get("annotations").and_then(Value::as_array)?.iter().find(|note| note.get("id").and_then(Value::as_str) == Some(link.annotation_id.as_str()))?;
    if note.get("paperId").and_then(Value::as_str) != Some(paper.id.as_str()) || note.get("documentId").and_then(Value::as_str) != Some(document_id) {
        return None;
    }
    let page = note.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok())?;
    if page != link.page || !fisher_cell(note, digest) {
        return None;
    }
    let rects = page_regions(note.get("rects"));
    if rects.len() != 1 {
        return None;
    }
    Some(CheckedFisher { rects, ..link.clone() })
}

fn fisher_cell(annotation: &Value, digest: &str) -> bool {
    digest == FISHER_PDF
        && annotation.get("kind").and_then(Value::as_str) == Some("figure")
        && annotation.get("page").and_then(Value::as_u64) == Some(4)
        && annotation.get("note").and_then(Value::as_str) == Some(FISHER_NOTE)
        && exact_cell(annotation.get("rects"))
}

fn exact_cell(rects: Option<&Value>) -> bool {
    let Some(rects) = rects.and_then(Value::as_array) else { return false };
    if rects.len() != 1 {
        return false;
    }
    let rect = &rects[0];
    eq(rect, "x", 0.34) && eq(rect, "y", 0.339) && eq(rect, "width", 0.065) && eq(rect, "height", 0.012)
}

fn eq(rect: &Value, key: &str, expected: f64) -> bool {
    rect.get(key).and_then(Value::as_f64).is_some_and(|number| number == expected)
}

pub(crate) fn fisher_select_request(document_id: &str) -> Option<Vec<u8>> {
    if !is_identity(document_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "action": "select", "documentId": document_id })).ok()
}

pub(crate) fn fisher_status_request(annotation_id: &str) -> Option<Vec<u8>> {
    if !is_identity(annotation_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "action": "status", "annotationId": annotation_id })).ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FisherSelection {
    pub annotation_id: String,
    pub page: u32,
}

pub(crate) fn parse_fisher_selection(bytes: &[u8]) -> Result<FisherSelection, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid Fisher selection".to_string())?;
    let annotation = value.get("annotation").ok_or_else(|| "Invalid Fisher selection".to_string())?;
    let annotation_id = annotation.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid Fisher selection".to_string())?;
    let page = annotation.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1).ok_or_else(|| "Invalid Fisher selection".to_string())?;
    Ok(FisherSelection { annotation_id: annotation_id.to_string(), page })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FisherMode {
    Absolute,
    Relative,
    Bounds,
}

impl FisherMode {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Absolute => "paper.fisher.absolute",
            Self::Relative => "paper.fisher.relative",
            Self::Bounds => "paper.fisher.bounds",
        }
    }

    fn wire(self) -> &'static str {
        match self {
            Self::Absolute => "absolute",
            Self::Relative => "relative",
            Self::Bounds => "bounds",
        }
    }
}

/// A typed comparison. Empty, non-finite, negative tolerance, and reversed bounds stay out of the request.
pub(crate) fn fisher_comparison(mode: FisherMode, tolerance: &str, lower: &str, upper: &str) -> Result<Value, &'static str> {
    match mode {
        FisherMode::Absolute | FisherMode::Relative => {
            let tolerance = finite_entry(tolerance)?;
            if tolerance < 0.0 {
                return Err("paper.fisher.invalid");
            }
            Ok(json!({ "mode": mode.wire(), "tolerance": tolerance }))
        }
        FisherMode::Bounds => {
            let lower = finite_entry(lower)?;
            let upper = finite_entry(upper)?;
            if lower > upper {
                return Err("paper.fisher.invalid");
            }
            Ok(json!({ "mode": "bounds", "lower": lower, "upper": upper }))
        }
    }
}

pub(crate) fn fisher_freeze_request(annotation_id: &str, comparison: &Value) -> Option<Vec<u8>> {
    if !is_research_id(annotation_id) || !comparison.is_object() {
        return None;
    }
    serde_json::to_vec(&json!({ "action": "freeze", "annotationId": annotation_id, "comparison": comparison, "confirmed": true })).ok()
}

pub(crate) fn fisher_run_request(item_id: &str, spec_id: &str, request_id: &str) -> Option<Vec<u8>> {
    let request_id = request_id.trim();
    if !is_research_id(item_id) || !is_research_id(spec_id) || request_id.is_empty() || request_id.len() > 128 || request_id.chars().any(|character| character.is_control() || character.is_whitespace()) {
        return None;
    }
    serde_json::to_vec(&json!({ "action": "run", "itemId": item_id, "specId": spec_id, "requestId": request_id, "confirmed": true })).ok()
}

pub(crate) fn parse_fisher_freeze(bytes: &[u8]) -> Result<String, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid Fisher protocol".to_string())?;
    value.get("itemId").and_then(Value::as_str).filter(|id| is_research_id(id)).map(str::to_string).ok_or_else(|| "Invalid Fisher protocol".to_string())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FisherObservation {
    pub species: String,
    pub row: u32,
    pub length: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FisherAttempt {
    pub id: String,
    pub status: String,
    pub verdict: String,
    pub reported: String,
    pub actual: String,
    pub difference: String,
    pub request_id: String,
    pub error: String,
    pub independent: String,
    pub open: bool,
    pub has_report: bool,
    pub annotation_gap: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum FisherComparison {
    Within,
    Outside,
    Unknown,
}

impl FisherAttempt {
    pub(crate) fn review_comparison(&self) -> FisherComparison {
        match (self.status.as_str(), self.verdict.as_str()) {
            ("completed", "REPRODUCED") => FisherComparison::Within,
            ("completed", "MISMATCH") => FisherComparison::Outside,
            _ => FisherComparison::Unknown,
        }
    }
}

/// Comparison mode and numeric parameters frozen with a protocol.
/// The list label is presentation only; the review tray formats from these fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FrozenCriterion {
    Absolute { tolerance: String },
    Relative { tolerance: String },
    Bounds { lower: String, upper: String },
}

impl FrozenCriterion {
    fn parse(value: &Value) -> Option<Self> {
        match value.get("mode").and_then(Value::as_str) {
            Some("absolute") => {
                let tolerance = finite_text(value.get("tolerance"));
                (!tolerance.is_empty()).then_some(Self::Absolute { tolerance })
            }
            Some("relative") => {
                let tolerance = finite_text(value.get("tolerance"));
                (!tolerance.is_empty()).then_some(Self::Relative { tolerance })
            }
            Some("bounds") => {
                let lower = finite_text(value.get("lower"));
                let upper = finite_text(value.get("upper"));
                (!lower.is_empty() && !upper.is_empty()).then_some(Self::Bounds { lower, upper })
            }
            _ => None,
        }
    }

    /// Existing list-row text. Callers that need the mode use the enum, not this string.
    pub(crate) fn label(&self) -> String {
        match self {
            Self::Absolute { tolerance } => format!("absolute · {tolerance}"),
            Self::Relative { tolerance } => format!("relative · {tolerance}"),
            Self::Bounds { lower, upper } => format!("{lower}…{upper}"),
        }
    }

    pub(crate) fn review_text(&self, absolute: &str, relative: &str, bounds: &str) -> String {
        match self {
            Self::Absolute { tolerance } => format!("{absolute} ≤ {tolerance} cm²"),
            Self::Relative { tolerance } => format!("{relative} ≤ {tolerance}"),
            Self::Bounds { lower, upper } => format!("{bounds} {lower}…{upper}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FisherItem {
    pub id: String,
    pub spec_id: String,
    pub comparison: FrozenCriterion,
    pub attempts: Vec<FisherAttempt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FisherStatus {
    pub scope: String,
    pub items: Vec<FisherItem>,
    pub observations: Vec<FisherObservation>,
}

impl FisherStatus {
    pub(crate) fn running(&self) -> bool {
        self.items.iter().any(|item| item.attempts.iter().any(|attempt| attempt.open))
    }
}

pub(crate) fn parse_fisher_status(bytes: &[u8]) -> Result<FisherStatus, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid Fisher status".to_string())?;
    let scope = value.get("scope").and_then(Value::as_str).unwrap_or("").trim().chars().take(240).collect();
    let items = value
        .get("items")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(fisher_item).take(12).collect())
        .unwrap_or_default();
    let observations = value
        .get("data")
        .and_then(|data| data.get("rows"))
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(fisher_observation).take(100).collect())
        .unwrap_or_default();
    Ok(FisherStatus { scope, items, observations })
}

fn fisher_observation(value: &Value) -> Option<FisherObservation> {
    let species = value.get("species").and_then(Value::as_str).filter(|species| *species == "setosa" || *species == "versicolor")?;
    let row = value.get("row").and_then(Value::as_u64).and_then(|row| u32::try_from(row).ok()).filter(|row| (1..=50).contains(row))?;
    let length = finite_text(value.get("length_cm"));
    if length.is_empty() {
        return None;
    }
    Some(FisherObservation { species: species.to_string(), row, length })
}

fn fisher_item(value: &Value) -> Option<FisherItem> {
    let id = value.get("itemId").and_then(Value::as_str).filter(|id| is_research_id(id))?;
    let spec_id = match value.get("spec").and_then(|spec| spec.get("id")).and_then(Value::as_str) {
        Some(spec_id) if is_research_id(spec_id) => spec_id.to_string(),
        Some(_) => return None,
        None => id.to_string(),
    };
    let comparison = value.get("spec").and_then(|spec| spec.get("comparison")).and_then(FrozenCriterion::parse)?;
    let attempts = value
        .get("attempts")
        .and_then(Value::as_array)
        .map(|attempts| attempts.iter().filter_map(fisher_attempt).take(12).collect())
        .unwrap_or_default();
    Some(FisherItem { id: id.to_string(), spec_id, comparison, attempts })
}

fn fisher_attempt(value: &Value) -> Option<FisherAttempt> {
    let status = value.get("execution").and_then(|execution| execution.get("status")).and_then(Value::as_str).map(str::trim).filter(|status| !status.is_empty() && status.len() <= 40)?;
    let report = value.get("report").filter(|report| !report.is_null());
    let verdict = report.and_then(|report| report.get("result_verdict")).and_then(Value::as_str).filter(|verdict| matches!(*verdict, "REPRODUCED" | "MISMATCH" | "INCONCLUSIVE")).unwrap_or("").to_string();
    let request_id = request_token(value.get("execution").and_then(|execution| execution.get("request_id")));
    let annotation = value.get("annotation");
    let annotation_missing = annotation.is_none_or(|annotation| annotation.is_null());
    let annotation_gap = report.is_some()
        && status == "completed"
        && (annotation_missing
            || report.and_then(|report| report.get("annotation_status")).and_then(Value::as_str) == Some("failed")
            || report.and_then(|report| report.get("workflow_status")).and_then(Value::as_str) == Some("incomplete"));
    Some(FisherAttempt {
        id: attempt_identity(value.get("attemptId")),
        status: status.to_string(),
        verdict,
        reported: finite_text(report.and_then(|report| report.get("reported"))),
        actual: finite_text(report.and_then(|report| report.get("actual"))),
        difference: finite_text(report.and_then(|report| report.get("difference"))),
        request_id,
        error: bounded_text(value.get("execution").and_then(|execution| execution.get("error")).and_then(Value::as_str), 500),
        independent: bounded_text(value.get("independent").and_then(|independent| independent.get("numeric_recomputation")).and_then(Value::as_str), 80),
        open: attempt_open(status, report.is_some()),
        has_report: report.is_some(),
        annotation_gap,
    })
}

fn attempt_identity(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).filter(|id| is_attempt_id(id)).unwrap_or("").to_string()
}

pub(crate) fn is_attempt_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(crate) fn fisher_logs_request(item_id: &str, attempt_id: &str) -> Option<Vec<u8>> {
    if !is_research_id(item_id) || !is_attempt_id(attempt_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "action": "logs", "itemId": item_id, "attemptId": attempt_id })).ok()
}

pub(crate) fn parse_fisher_logs(bytes: &[u8]) -> Result<(String, bool), String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid Fisher log".to_string())?;
    let text = value.get("text").and_then(Value::as_str).unwrap_or("");
    let truncated = text.chars().count() > 48_000;
    let text = text.chars().take(48_000).collect();
    Ok((text, truncated))
}

pub(crate) fn fisher_archive_request(item_id: &str, attempt_id: &str) -> Option<Vec<u8>> {
    if !is_research_id(item_id) || !is_attempt_id(attempt_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "itemId": item_id, "attemptId": attempt_id })).ok()
}

pub(crate) fn fisher_archive_name(attempt_id: &str) -> Option<String> {
    is_attempt_id(attempt_id).then(|| format!("fisher-{}.zip", &attempt_id[..12]))
}

pub(crate) fn accept_fisher_archive(bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
    if !(4..=16 * 1024 * 1024).contains(&bytes.len()) || !bytes.starts_with(b"PK") {
        return Err("paper.fisher.archive_invalid");
    }
    Ok(bytes.to_vec())
}

pub(crate) fn fisher_notebook_name(attempt_id: &str) -> Option<String> {
    is_attempt_id(attempt_id).then(|| format!("fisher-evidence-{}.json", &attempt_id[..12]))
}

pub(crate) fn parse_fisher_notebook(bytes: &[u8], attempt_id: &str) -> Result<Vec<u8>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid Fisher evidence".to_string())?;
    let schema = value.get("schema").and_then(Value::as_str);
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_research_id(id));
    let snapshot_attempt = value.get("snapshot").and_then(|snapshot| snapshot.get("attemptId")).and_then(Value::as_str);
    if schema != Some("pero.fisher-notebook-evidence.v1") || id.is_none() || snapshot_attempt != Some(attempt_id) {
        return Err("Invalid Fisher evidence".to_string());
    }
    let mut text = serde_json::to_string_pretty(&value).map_err(|_| "Invalid Fisher evidence".to_string())?;
    text.push('\n');
    Ok(text.into_bytes())
}

fn bounded_text(value: Option<&str>, limit: usize) -> String {
    value.unwrap_or("").trim().chars().take(limit).collect()
}

fn attempt_open(status: &str, report: bool) -> bool {
    !matches!(status, "failed" | "input_mismatch" | "environment_failed" | "blocked" | "cancelled" | "denied") && !(status == "completed" && report)
}

fn request_token(value: Option<&Value>) -> String {
    let Some(text) = value.and_then(Value::as_str).map(str::trim) else {
        return String::new();
    };
    if text.is_empty() || text.len() > 128 || text.chars().any(|character| character.is_control() || character.is_whitespace()) {
        String::new()
    } else {
        text.to_string()
    }
}

fn finite_entry(value: &str) -> Result<f64, &'static str> {
    let value = value.trim();
    if value.is_empty() || value.len() > 32 || value.chars().any(|character| character.is_whitespace()) {
        return Err("paper.fisher.invalid");
    }
    let number = value.parse::<f64>().map_err(|_| "paper.fisher.invalid")?;
    if !number.is_finite() || number.abs() > 1_000_000_000.0 {
        Err("paper.fisher.invalid")
    } else {
        Ok(number)
    }
}

fn comparison_label(value: &Value) -> String {
    FrozenCriterion::parse(value).map(|criterion| criterion.label()).unwrap_or_default()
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
    use serde_json::json;

    #[test]
    fn review_uses_the_frozen_verdict_not_equality_or_machine_review() {
        for (status, verdict, expected) in [
            ("completed", "REPRODUCED", FisherComparison::Within),
            ("completed", "MISMATCH", FisherComparison::Outside),
            ("completed", "INCONCLUSIVE", FisherComparison::Unknown),
            ("environment_failed", "REPRODUCED", FisherComparison::Unknown),
        ] {
            let attempt = fisher_attempt(&json!({
                "execution": {"status": status},
                "report": {"result_verdict": verdict, "reported": 19.1434, "actual": 19.1434, "difference": 0},
                "independent": {"numeric_recomputation": "PASS"},
            })).unwrap();
            assert_eq!(attempt.review_comparison(), expected);
        }
    }

    #[test]
    fn fisher_status_keeps_a_frozen_attempt() {
        let digest = "ab".repeat(32);
        let document = "cd".repeat(32);
        assert!(fisher_pdf(FISHER_PDF));
        assert!(!fisher_pdf(&digest));
        assert!(fisher_select_request(&document).is_some());
        assert!(fisher_select_request("short").is_none());
        let selected = parse_fisher_selection(json!({"annotation": {"id": digest, "page": 4}}).to_string().as_bytes()).unwrap();
        assert_eq!(selected.page, 4);
        assert!(parse_fisher_selection(json!({"annotation": {"id": "short", "page": 4}}).to_string().as_bytes()).is_err());
        let note = PdfNote { id: digest.clone(), page: 4, kind: "figure".into(), quote: String::new(), note: "Fisher (1936), Table III: 19.1434".into(), created_at: String::new(), rects: Vec::new() };
        assert!(fisher_source_note(&note));
        let status = parse_fisher_status(json!({
            "scope": "Numerical reanalysis of one published statistic",
            "data": {"rows": [{"species": "setosa", "row": 32, "length_cm": 5.4}, {"species": "other", "row": 1, "length_cm": 1.0}]},
            "items": [{
                "itemId": digest,
                "spec": {"id": digest, "comparison": {"mode": "absolute", "tolerance": 0.00005}},
                "attempts": [{
                    "attemptId": "a".repeat(32),
                    "execution": {"status": "completed", "request_id": "req-done"},
                    "report": {"result_verdict": "REPRODUCED", "reported": 19.1434, "actual": 19.1434, "difference": 0.0}
                }, {
                    "execution": {"status": "environment_failed"},
                    "report": {"result_verdict": "MAYBE"}
                }, {
                    "execution": {"status": "running", "request_id": "req-open"},
                    "report": null
                }]
            }, {
                "itemId": "short",
                "spec": {"comparison": {"mode": "bounds", "lower": 0.0, "upper": 1.0}}
            }]
        }).to_string().as_bytes()).unwrap();
        assert_eq!(status.items.len(), 1);
        assert_eq!(status.items[0].spec_id, digest);
        assert_eq!(status.items[0].comparison, FrozenCriterion::Absolute { tolerance: "0.00005".into() });
        assert_eq!(status.items[0].comparison.label(), "absolute · 0.00005");
        assert!(!status.items[0].attempts[0].open);
        assert_eq!(status.items[0].attempts[0].request_id, "req-done");
        assert_eq!(status.items[0].attempts[0].verdict, "REPRODUCED");
        assert_eq!(status.items[0].attempts[0].reported, "19.1434");
        assert_eq!(status.items[0].attempts[0].difference, "0");
        assert!(!status.items[0].attempts[1].open);
        assert!(status.items[0].attempts[1].verdict.is_empty());
        assert!(status.items[0].attempts[2].open);
        assert!(status.running());
        assert_eq!(status.observations.len(), 1);
        assert_eq!(status.observations[0].length, "5.4");
        let comparison = fisher_comparison(FisherMode::Absolute, " 0.00005 ", "", "").unwrap();
        assert_eq!(comparison.get("mode").and_then(Value::as_str), Some("absolute"));
        assert!((comparison.get("tolerance").and_then(Value::as_f64).unwrap() - 0.00005).abs() < 1e-12);
        assert!(fisher_comparison(FisherMode::Absolute, "-0.1", "", "").is_err());
        assert!(fisher_comparison(FisherMode::Absolute, "inf", "", "").is_err());
        assert!(fisher_comparison(FisherMode::Bounds, "", "1", "0").is_err());
        assert!(fisher_comparison(FisherMode::Bounds, "", "0", "1").is_ok());
        let frozen = fisher_freeze_request(&digest, &comparison).unwrap();
        let frozen: Value = serde_json::from_slice(&frozen).unwrap();
        assert_eq!(frozen.get("confirmed").and_then(Value::as_bool), Some(true));
        assert_eq!(parse_fisher_freeze(json!({"itemId": digest}).to_string().as_bytes()).unwrap(), digest);
        assert!(fisher_run_request(&digest, &digest, "11111111-1111-4111-8111-111111111111").is_some());
        assert!(fisher_run_request(&digest, &digest, "").is_none());
        assert!(fisher_run_request(&digest, &digest, &"r".repeat(129)).is_none());
        let attempt = "a".repeat(32);
        assert_eq!(status.items[0].attempts[0].id, attempt);
        assert!(status.items[0].attempts[0].has_report);
        assert!(status.items[0].attempts[0].annotation_gap);
        assert!(status.items[0].attempts[1].id.is_empty());
        assert!(fisher_logs_request(&digest, &attempt).is_some());
        assert!(fisher_logs_request(&digest, "short").is_none());
        let (text, truncated) = parse_fisher_logs(json!({"text": "checker"}).to_string().as_bytes()).unwrap();
        assert_eq!(text, "checker");
        assert!(!truncated);
        let (text, truncated) = parse_fisher_logs(json!({"text": "y".repeat(48_001)}).to_string().as_bytes()).unwrap();
        assert_eq!(text.chars().count(), 48_000);
        assert!(truncated);
        assert!(accept_fisher_archive(b"not-a-zip").is_err());
        assert_eq!(accept_fisher_archive(b"PK\x03\x04ok").unwrap(), b"PK\x03\x04ok");
        assert_eq!(fisher_archive_name(&attempt).as_deref(), Some("fisher-aaaaaaaaaaaa.zip"));
        let receipt = parse_fisher_notebook(json!({"schema": "pero.fisher-notebook-evidence.v1", "id": digest, "snapshot": {"attemptId": attempt}}).to_string().as_bytes(), &attempt).unwrap();
        assert!(receipt.starts_with(b"{"));
        assert!(parse_fisher_notebook(json!({"schema": "pero.fisher-notebook-evidence.v1", "id": digest, "snapshot": {"attemptId": "b".repeat(32)}}).to_string().as_bytes(), &attempt).is_err());
        let bounds = comparison_label(&json!({"mode": "bounds", "lower": 0.0, "upper": 1.0}));
        assert_eq!(bounds, "0…1");
        assert!(comparison_label(&json!({"mode": "absolute", "tolerance": "no"})).is_empty());
    }

    #[test]
    fn frozen_criterion_keeps_mode_and_parameters() {
        let id = "ab".repeat(32);
        let absolute = "Absolute error";
        let relative = "Relative error";
        let bounds = "Actual-value bounds";
        let cases = [
            (
                json!({"mode": "absolute", "tolerance": 0.00005}),
                FrozenCriterion::Absolute { tolerance: "0.00005".into() },
                "Absolute error ≤ 0.00005 cm²",
            ),
            (
                json!({"mode": "relative", "tolerance": 0.05}),
                FrozenCriterion::Relative { tolerance: "0.05".into() },
                "Relative error ≤ 0.05",
            ),
            (
                json!({"mode": "bounds", "lower": 0.0, "upper": 1.0}),
                FrozenCriterion::Bounds { lower: "0".into(), upper: "1".into() },
                "Actual-value bounds 0…1",
            ),
        ];
        for (comparison, expected, review) in cases {
            assert_eq!(expected.label(), comparison_label(&comparison));
            let status = parse_fisher_status(json!({
                "items": [{ "itemId": &id, "spec": { "comparison": &comparison } }]
            }).to_string().as_bytes()).unwrap();
            assert_eq!(status.items.len(), 1);
            assert_eq!(status.items[0].comparison, expected);
            assert_eq!(status.items[0].comparison.review_text(absolute, relative, bounds), review);
            assert_eq!(review.contains("cm²"), matches!(status.items[0].comparison, FrozenCriterion::Absolute { .. }));
        }
        assert!(parse_fisher_status(json!({
            "items": [{ "itemId": &id, "spec": { "comparison": { "mode": "bounds", "lower": 0.0 } } }]
        }).to_string().as_bytes()).unwrap().items.is_empty());
    }

    #[test]
    fn fisher_receipt_link_keeps_the_reviewed_cell() {
        let paper = "ab".repeat(32);
        let document = "cd".repeat(32);
        let note = "ef".repeat(32);
        let item = "12".repeat(32);
        let attempt = "a".repeat(32);
        let receipt = "34".repeat(32);
        let cell = json!({"x": 0.34, "y": 0.339, "width": 0.065, "height": 0.012});
        let snapshot = json!({"itemId": item, "attemptId": attempt, "paperId": paper, "documentId": document, "annotationId": note, "page": 4, "exactNumerator": 95717, "exactDenominator": 5000, "resultVerdict": "REPRODUCED", "numericRecomputation": "PASS", "paperVerdict": "NOT_ASSESSED"});
        let body = json!({"schema": "pero.fisher-notebook-evidence.v1", "id": receipt, "snapshot": snapshot}).to_string();
        let linked = parse_fisher_link(body.as_bytes(), &item, &attempt, &receipt).unwrap().unwrap();
        assert_eq!(linked.numerator, "95717");
        assert_eq!(linked.denominator, "5000");
        assert!(parse_fisher_link(body.as_bytes(), &item, &attempt, &paper).unwrap().is_none());
        let annotation = json!({"id": note, "paperId": paper, "documentId": document, "page": 4, "kind": "figure", "note": FISHER_NOTE, "rects": [cell]});
        let pdf = json!({"document": {"id": document, "paperId": paper, "fileDigest": FISHER_PDF}, "annotations": [annotation]}).to_string();
        let record = json!({"id": paper, "title": "Fisher", "source": "local-pdf"}).to_string();
        let ready = fisher_receipt_ready(record.as_bytes(), pdf.as_bytes(), &linked).unwrap();
        assert_eq!(ready.rects.len(), 1);
        assert_eq!(ready.result, "REPRODUCED");
        let moved = json!({"document": {"id": document, "paperId": paper, "fileDigest": FISHER_PDF}, "annotations": [{"id": note, "paperId": paper, "documentId": document, "page": 4, "kind": "figure", "note": FISHER_NOTE, "rects": [{"x": 0.1, "y": 0.1, "width": 0.1, "height": 0.1}]}]});
        assert!(fisher_receipt_ready(record.as_bytes(), moved.to_string().as_bytes(), &linked).is_none());
        assert!(fisher_receipt_request(&item, &attempt, &receipt).is_some());
        assert!(fisher_receipt_request(&item, "short", &receipt).is_none());
    }
}
