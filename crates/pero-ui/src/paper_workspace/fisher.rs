//! The pinned Fisher 1936 Table III case. The backend owns the protocol and the run.
use serde_json::{json, Value};

use super::model::{is_identity, PdfNote};

pub(crate) const FISHER_PDF: &str = "d3a49aaa4f2d283931544f58cb12b1174f537642b83def7ae9119a1d8717b740";

pub(crate) fn fisher_pdf(digest: &str) -> bool {
    digest == FISHER_PDF
}

pub(crate) fn fisher_source_note(note: &PdfNote) -> bool {
    note.kind == "figure" && note.page == 4 && note.note.starts_with("Fisher (1936), Table III:")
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FisherAttempt {
    pub status: String,
    pub verdict: String,
    pub reported: String,
    pub actual: String,
    pub difference: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FisherItem {
    pub id: String,
    pub comparison: String,
    pub attempts: Vec<FisherAttempt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FisherStatus {
    pub scope: String,
    pub items: Vec<FisherItem>,
}

pub(crate) fn parse_fisher_status(bytes: &[u8]) -> Result<FisherStatus, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid Fisher status".to_string())?;
    let scope = value.get("scope").and_then(Value::as_str).unwrap_or("").trim().chars().take(240).collect();
    let items = value
        .get("items")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(fisher_item).take(12).collect())
        .unwrap_or_default();
    Ok(FisherStatus { scope, items })
}

fn fisher_item(value: &Value) -> Option<FisherItem> {
    let id = value.get("itemId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let comparison = value.get("spec").and_then(|spec| spec.get("comparison")).map(comparison_label).unwrap_or_default();
    if comparison.is_empty() {
        return None;
    }
    let attempts = value
        .get("attempts")
        .and_then(Value::as_array)
        .map(|attempts| attempts.iter().filter_map(fisher_attempt).take(12).collect())
        .unwrap_or_default();
    Some(FisherItem { id: id.to_string(), comparison, attempts })
}

fn fisher_attempt(value: &Value) -> Option<FisherAttempt> {
    let status = value.get("execution").and_then(|execution| execution.get("status")).and_then(Value::as_str).map(str::trim).filter(|status| !status.is_empty() && status.len() <= 40)?;
    let report = value.get("report").filter(|report| !report.is_null());
    let verdict = report.and_then(|report| report.get("result_verdict")).and_then(Value::as_str).filter(|verdict| matches!(*verdict, "REPRODUCED" | "MISMATCH" | "INCONCLUSIVE")).unwrap_or("").to_string();
    Some(FisherAttempt {
        status: status.to_string(),
        verdict,
        reported: finite_text(report.and_then(|report| report.get("reported"))),
        actual: finite_text(report.and_then(|report| report.get("actual"))),
        difference: finite_text(report.and_then(|report| report.get("difference"))),
    })
}

fn comparison_label(value: &Value) -> String {
    match value.get("mode").and_then(Value::as_str) {
        Some("absolute" | "relative") => {
            let mode = value.get("mode").and_then(Value::as_str).unwrap_or("");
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
            "items": [{
                "itemId": digest,
                "spec": {"comparison": {"mode": "absolute", "tolerance": 0.00005}},
                "attempts": [{
                    "attemptId": "a".repeat(32),
                    "execution": {"status": "completed"},
                    "report": {"result_verdict": "REPRODUCED", "reported": 19.1434, "actual": 19.1434, "difference": 0.0}
                }, {
                    "execution": {"status": "environment_failed"},
                    "report": {"result_verdict": "MAYBE"}
                }]
            }, {
                "itemId": "short",
                "spec": {"comparison": {"mode": "bounds", "lower": 0.0, "upper": 1.0}}
            }]
        }).to_string().as_bytes()).unwrap();
        assert_eq!(status.items.len(), 1);
        assert_eq!(status.items[0].comparison, "absolute · 0.00005");
        assert_eq!(status.items[0].attempts[0].verdict, "REPRODUCED");
        assert_eq!(status.items[0].attempts[0].reported, "19.1434");
        assert_eq!(status.items[0].attempts[0].difference, "0");
        assert!(status.items[0].attempts[1].verdict.is_empty());
        let bounds = comparison_label(&json!({"mode": "bounds", "lower": 0.0, "upper": 1.0}));
        assert_eq!(bounds, "0…1");
        assert!(comparison_label(&json!({"mode": "absolute", "tolerance": "no"})).is_empty());
    }
}
