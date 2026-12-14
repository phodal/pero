//! A report-cell correction chooses its status. Quote count does not decide it.
use super::model::{is_identity, matrix_missing_request, matrix_value_request, page_regions, PdfRegion, ReportCellStatus};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DiscussedContext {
    pub paper_id: String,
    pub page: u32,
    pub rects: Vec<PdfRegion>,
}

/// The saved discussion returns to its PDF page, and to the selected region when one was stored.
pub(crate) fn discussed_context(bytes: &[u8]) -> Option<DiscussedContext> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    let file = value.get("contextFile")?;
    let paper_id = file.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let anchor = file.get("anchor")?;
    let page = anchor.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| (1..=10_000).contains(page))?;
    if anchor.get("documentId").and_then(Value::as_str).is_none_or(|id| !is_identity(id)) || anchor.get("fileDigest").and_then(Value::as_str).is_none_or(|id| !is_identity(id)) {
        return None;
    }
    Some(DiscussedContext { paper_id, page, rects: page_regions(anchor.get("rects")) })
}
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ObservedPassage {
    pub id: String,
    pub paper_id: String,
    pub page: u32,
    pub preview: String,
}

pub(crate) fn intent_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/intents/{id}"))
}

/// Unresolved notes frozen with the research retrieval. At most eight, each at most 500 characters.
pub(crate) fn retrieval_gaps(bytes: &[u8]) -> Vec<String> {
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else { return Vec::new() };
    let Some(items) = value.get("retrieval").and_then(|retrieval| retrieval.get("gaps")).and_then(Value::as_array) else { return Vec::new() };
    let mut gaps = Vec::new();
    for item in items.iter().take(8) {
        let Some(text) = item.as_str().map(str::trim).filter(|text| !text.is_empty()) else { continue };
        let text: String = text.chars().take(500).collect();
        if gaps.iter().any(|saved| saved == &text) { continue; }
        gaps.push(text);
    }
    gaps
}

pub(crate) fn parse_observed_passages(bytes: &[u8]) -> Vec<ObservedPassage> {
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else { return Vec::new() };
    let mut passages = Vec::new();
    for item in value.get("passages").and_then(Value::as_array).into_iter().flatten().take(32) {
        let Some(id) = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
        let Some(paper_id) = item.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
        let Some(page) = item.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| (1..=10_000).contains(page)) else { continue };
        let preview = passage_preview(item.get("content").and_then(Value::as_str).unwrap_or(""));
        if preview.is_empty() || passages.iter().any(|saved: &ObservedPassage| saved.id == id) { continue; }
        passages.push(ObservedPassage { id: id.to_string(), paper_id: paper_id.to_string(), page, preview });
    }
    passages
}

fn passage_preview(content: &str) -> String {
    let mut preview = String::new();
    let mut spaced = false;
    for character in content.chars() {
        if character.is_whitespace() {
            spaced = !preview.is_empty();
            continue;
        }
        if spaced {
            preview.push(' ');
            spaced = false;
        }
        preview.push(character);
        if preview.chars().count() == 60 { break; }
    }
    preview
}

pub(crate) fn matrix_correction(paper_id: &str, column_id: &str, value: &str, quotes: &[String], passages: &[String], status: ReportCellStatus, reason: &str) -> Option<Vec<u8>> {
    match status {
        ReportCellStatus::Missing => matrix_missing_request(paper_id, column_id, reason),
        ReportCellStatus::Supported => matrix_value_request(paper_id, column_id, value, quotes, passages, false, reason),
        ReportCellStatus::Conflict => matrix_value_request(paper_id, column_id, value, quotes, passages, true, reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> String {
        "ab".repeat(32)
    }

    #[test]
    fn matrix_correction_keeps_status_apart_from_quote_count() {
        let paper = id();
        let passage = id();
        let supported = matrix_correction(&paper, "dose", "5 mg", &["Exact".into(), "Other".into()], &[passage.clone(), String::new()], ReportCellStatus::Supported, "").unwrap();
        let supported: serde_json::Value = serde_json::from_slice(&supported).unwrap();
        assert_eq!(supported["cell"]["status"], "supported");
        assert_eq!(supported["cell"]["evidence"].as_array().unwrap().len(), 2);
        assert_eq!(supported["cell"]["evidence"][0]["passageId"], passage);
        assert!(supported["cell"]["evidence"][1].get("passageId").is_none());
        assert!(matrix_correction(&paper, "dose", "5 mg", &["Exact".into()], &["short".into()], ReportCellStatus::Supported, "").is_none());

        let conflict = matrix_correction(&paper, "dose", "5 mg", &["Exact".into(), "Other".into()], &[], ReportCellStatus::Conflict, "Checked").unwrap();
        let conflict: serde_json::Value = serde_json::from_slice(&conflict).unwrap();
        assert_eq!(conflict["cell"]["status"], "conflict");
        assert_eq!(conflict["cell"]["evidence"][1]["quote"], "Other");
        assert!(matrix_correction(&paper, "dose", "5 mg", &["Exact".into()], &[], ReportCellStatus::Conflict, "").is_none());
        assert!(matrix_correction(&paper, "dose", "5 mg", &["Exact".into()], &[], ReportCellStatus::Supported, "").is_some());

        let observed = parse_observed_passages(&serde_json::json!({"passages": [
            {"id": passage, "paperId": paper, "page": 3, "content": "Exact\nsentence about the dose"},
            {"id": passage, "paperId": paper, "page": 3, "content": "again"},
            {"id": "short", "paperId": paper, "page": 1, "content": "Dropped"}
        ]}).to_string().into_bytes());
        assert_eq!(observed.len(), 1);
        assert_eq!(observed[0].page, 3);
        assert_eq!(observed[0].preview, "Exact sentence about the dose");
        let notes: Vec<String> = (0..9).map(|index| format!("gap {index}")).collect();
        let kept = retrieval_gaps(&serde_json::json!({"retrieval": {"gaps": notes}}).to_string().into_bytes());
        assert_eq!(kept.len(), 8);
        assert_eq!(kept[0], "gap 0");
        let repeated = retrieval_gaps(&serde_json::json!({"retrieval": {"gaps": ["  ", "scale", "scale"]}}).to_string().into_bytes());
        assert_eq!(repeated, vec!["scale".to_string()]);
        assert!(retrieval_gaps(br#"{"passages":[]}"#).is_empty());
        let region = PdfRegion { x: 0.25, y: 0.5, width: 0.25, height: 0.125 };
        let discussed = discussed_context(&serde_json::json!({"contextFile": {"paperId": paper, "anchor": {"documentId": paper, "fileDigest": paper, "page": 4, "rects": [{"x": 0.25, "y": 0.5, "width": 0.25, "height": 0.125}, {"x": 2.0, "y": 0.0, "width": 0.1, "height": 0.1}]}}}).to_string().into_bytes()).unwrap();
        assert_eq!(discussed.page, 4);
        assert_eq!(discussed.rects, vec![region]);
        let page_only = discussed_context(&serde_json::json!({"contextFile": {"paperId": paper, "anchor": {"documentId": paper, "fileDigest": paper, "page": 2}}}).to_string().into_bytes()).unwrap();
        assert!(page_only.rects.is_empty());
        assert!(discussed_context(&serde_json::json!({"contextFile": {"paperId": paper, "page": 2}}).to_string().into_bytes()).is_none());
        assert!(discussed_context(&serde_json::json!({"contextFile": {"paperId": paper, "anchor": {"documentId": paper, "fileDigest": paper, "page": 0}}}).to_string().into_bytes()).is_none());
        assert_eq!(intent_path(&paper).as_deref(), Some(format!("/api/intents/{paper}").as_str()));

        let missing = matrix_correction(&paper, "dose", "5 mg", &["Exact".into()], &[], ReportCellStatus::Missing, "No passage").unwrap();
        let missing: serde_json::Value = serde_json::from_slice(&missing).unwrap();
        assert_eq!(missing["cell"]["status"], "missing");
        assert_eq!(missing["cell"]["value"], "");
        assert!(missing["cell"]["evidence"].as_array().unwrap().is_empty());
    }
}
