//! Source evidence reports. A report may only name observations the read tool already recorded.
use super::model::is_identity;
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObservationKind {
    Text,
    Image,
    Document,
    Comparison,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DocumentScope {
    pub unit: String,
    pub block_id: String,
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EvidenceMatch {
    pub path: String,
    pub member_id: String,
    pub start_line: u32,
    pub end_line: u32,
    pub page: u32,
    pub document_id: String,
    pub file_digest: String,
    pub start: usize,
    pub end: usize,
    pub source_start: u32,
    pub source_end: u32,
    pub archive_digest: String,
    pub member_digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceObservationView {
    pub id: String,
    pub kind: ObservationKind,
    pub resource_id: String,
    pub pdf_resource_id: String,
    pub member_id: String,
    pub archive_digest: String,
    pub member_digest: String,
    pub path: String,
    pub limitations: Vec<String>,
    pub start_line: u32,
    pub end_line: u32,
    pub start: u32,
    pub end: u32,
    pub scopes: Vec<DocumentScope>,
    pub matches: Vec<EvidenceMatch>,
    pub matched: bool,
    pub visual_unreviewed: bool,
    pub available: Option<bool>,
    pub legacy_scope: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceReportSummary {
    pub id: String,
    pub title: String,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OpenedSourceReport {
    pub id: String,
    pub title: String,
    pub observations: Vec<SourceObservationView>,
    pub interpretations: Vec<String>,
}

pub(crate) fn source_report_body(operation: &str, bundle_id: &str) -> Option<Vec<u8>> {
    if (operation != "observations" && operation != "list") || !is_identity(bundle_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "operation": operation, "bundleId": bundle_id })).ok()
}

pub(crate) fn source_report_read_body(bundle_id: &str, report_id: &str) -> Option<Vec<u8>> {
    (is_identity(bundle_id) && is_identity(report_id)).then(|| serde_json::to_vec(&json!({ "operation": "read", "bundleId": bundle_id, "reportId": report_id })).ok()).flatten()
}

pub(crate) fn source_report_saved_body(report_id: &str) -> Option<Vec<u8>> {
    is_identity(report_id).then(|| serde_json::to_vec(&json!({ "operation": "read", "reportId": report_id })).ok()).flatten()
}

pub(crate) fn source_report_saved_window_body(report_id: &str, observation_id: &str) -> Option<Vec<u8>> {
    (is_identity(report_id) && is_identity(observation_id))
        .then(|| serde_json::to_vec(&json!({ "operation": "read-observation", "reportId": report_id, "observationId": observation_id })).ok())
        .flatten()
}

pub(crate) fn source_report_window_body(bundle_id: &str, report_id: &str, observation_id: &str) -> Option<Vec<u8>> {
    (is_identity(bundle_id) && is_identity(report_id) && is_identity(observation_id))
        .then(|| serde_json::to_vec(&json!({ "operation": "read-observation", "bundleId": bundle_id, "reportId": report_id, "observationId": observation_id })).ok())
        .flatten()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecordedItem {
    pub text: String,
    pub row: Option<u32>,
    pub column: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecordedWindow {
    pub unit: String,
    pub start: u32,
    pub end: u32,
    pub content: String,
    pub context: String,
    pub items: Vec<RecordedItem>,
    pub limitations: Vec<String>,
}

pub(crate) fn parse_recorded_windows(bytes: &[u8]) -> Result<Vec<RecordedWindow>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid source report".to_string())?;
    let items = value.get("windows").and_then(Value::as_array).ok_or_else(|| "Invalid source report".to_string())?;
    Ok(items.iter().filter_map(recorded_window).take(8).collect())
}

fn recorded_window(value: &Value) -> Option<RecordedWindow> {
    let scope = value.get("scope")?;
    let unit = clip(scope.get("unit"), 40)?;
    Some(RecordedWindow {
        unit,
        start: number(scope.get("start")),
        end: number(scope.get("end")),
        content: readable(value.get("content"), 4800),
        context: readable(value.get("context"), 2000),
        items: recorded_items(value.get("items")),
        limitations: value.get("limitations").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| clip(Some(item), 500)).take(8).collect()).unwrap_or_default(),
    })
}

fn recorded_items(value: Option<&Value>) -> Vec<RecordedItem> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    items
        .iter()
        .filter_map(|item| {
            let text = ["latex", "text", "alt", "url"].into_iter().find_map(|key| clip(item.get(key), 2000)).unwrap_or_default();
            let row = item.get("row").and_then(Value::as_u64).and_then(|number| u32::try_from(number).ok());
            let column = item.get("column").and_then(Value::as_u64).and_then(|number| u32::try_from(number).ok());
            if text.is_empty() && row.is_none() && column.is_none() {
                return None;
            }
            Some(RecordedItem { text, row, column })
        })
        .take(64)
        .collect()
}

fn readable(value: Option<&Value>, limit: usize) -> String {
    value.and_then(Value::as_str).map(|text| text.chars().filter(|character| !character.is_control() || matches!(character, '\n' | '\r' | '\t')).take(limit).collect()).unwrap_or_default()
}

pub(crate) fn source_report_create_body(bundle_id: &str, title: &str, observation_ids: &[String], interpretation: &str) -> Option<Vec<u8>> {
    let title = title.trim();
    let note = interpretation.trim();
    if !is_identity(bundle_id) || title.is_empty() || title.chars().count() > 200 || title.chars().any(char::is_control) || note.chars().count() > 1000 || note.chars().any(char::is_control) {
        return None;
    }
    if observation_ids.is_empty() || observation_ids.len() > 64 || observation_ids.iter().any(|id| !is_identity(id)) {
        return None;
    }
    let mut unique = Vec::new();
    for id in observation_ids {
        if unique.iter().any(|saved: &String| saved == id) {
            return None;
        }
        unique.push(id.clone());
    }
    let interpretations = if note.is_empty() { Vec::new() } else { vec![note.to_string()] };
    serde_json::to_vec(&json!({ "operation": "create", "bundleId": bundle_id, "title": title, "observationIds": unique, "interpretations": interpretations })).ok()
}

pub(crate) fn parse_source_observations(bytes: &[u8]) -> Result<Vec<SourceObservationView>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid source report".to_string())?;
    let items = value.get("observations").and_then(Value::as_array).ok_or_else(|| "Invalid source report".to_string())?;
    Ok(items.iter().filter_map(|item| observation(item, None)).take(64).collect())
}

pub(crate) fn parse_source_report_list(bytes: &[u8]) -> Result<Vec<SourceReportSummary>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid source report".to_string())?;
    let items = value.get("reports").and_then(Value::as_array).ok_or_else(|| "Invalid source report".to_string())?;
    let mut reports = Vec::new();
    for item in items.iter().take(64) {
        let Some(id) = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
        let Some(title) = clip(item.get("title"), 200) else { continue };
        if reports.iter().any(|saved: &SourceReportSummary| saved.id == id) {
            continue;
        }
        let count = item.get("observationIds").and_then(Value::as_array).map(|ids| ids.len().min(64)).unwrap_or(0);
        reports.push(SourceReportSummary { id: id.to_string(), title, count });
    }
    Ok(reports)
}

pub(crate) fn parse_opened_source_report(bytes: &[u8]) -> Result<OpenedSourceReport, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid source report".to_string())?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid source report".to_string())?;
    let title = clip(value.get("title"), 200).ok_or_else(|| "Invalid source report".to_string())?;
    let availability = value.get("currentAvailability").and_then(Value::as_array);
    let observations = value
        .get("observations")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| observation(item, availability)).take(64).collect())
        .unwrap_or_default();
    let mut interpretations = Vec::new();
    for item in value.get("interpretations").and_then(Value::as_array).into_iter().flatten().take(16) {
        let Some(text) = clip(item.get("text"), 1000) else { continue };
        if item.get("status").and_then(Value::as_str) != Some("unresolved") {
            continue;
        }
        interpretations.push(text);
    }
    Ok(OpenedSourceReport { id: id.to_string(), title, observations, interpretations })
}

fn observation(value: &Value, availability: Option<&Vec<Value>>) -> Option<SourceObservationView> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let kind = match value.get("kind").and_then(Value::as_str) {
        Some("source_text") => ObservationKind::Text,
        Some("source_image") => ObservationKind::Image,
        Some("scientific_document") => ObservationKind::Document,
        Some("source_pdf_comparison") => ObservationKind::Comparison,
        _ => return None,
    };
    let anchor = value.get("anchor")?;
    let resource_id = value.get("resourceId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let pdf_resource_id = anchor.get("pdfResourceId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let member_id = anchor.get("memberId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let archive_digest = anchor.get("archiveDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let member_digest = anchor.get("memberDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let path = clip(anchor.get("memberPath"), 500).unwrap_or_default();
    let (available, legacy_scope) = availability_of(id, availability);
    Some(SourceObservationView {
        id: id.to_string(),
        kind,
        resource_id,
        pdf_resource_id,
        member_id,
        archive_digest,
        member_digest,
        path,
        limitations: value.get("limitations").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| clip(Some(item), 500)).take(8).collect()).unwrap_or_default(),
        start_line: number(anchor.get("startLine")),
        end_line: number(anchor.get("endLine")),
        start: number(anchor.get("start")),
        end: number(anchor.get("end")),
        scopes: scopes(anchor.get("documentScopes")),
        matches: matches(anchor.get("matches")),
        matched: anchor.get("status").and_then(Value::as_str) == Some("matched"),
        visual_unreviewed: anchor.get("visualReview").and_then(Value::as_str) == Some("not_reviewed"),
        available,
        legacy_scope,
    })
}

fn availability_of(id: &str, availability: Option<&Vec<Value>>) -> (Option<bool>, bool) {
    let Some(items) = availability else { return (None, false) };
    let Some(item) = items.iter().find(|item| item.get("observationId").and_then(Value::as_str) == Some(id)) else { return (None, false) };
    let available = item.get("available").and_then(Value::as_bool);
    let legacy = item.get("reason").and_then(Value::as_str) == Some("comparison_scope_unrecorded");
    (available, legacy)
}

fn scopes(value: Option<&Value>) -> Vec<DocumentScope> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    items
        .iter()
        .filter_map(|item| {
            let unit = clip(item.get("unit"), 40)?;
            let block_id = clip(item.get("blockId"), 80).unwrap_or_default();
            Some(DocumentScope { unit, block_id, start: number(item.get("start")), end: number(item.get("end")) })
        })
        .take(8)
        .collect()
}

fn matches(value: Option<&Value>) -> Vec<EvidenceMatch> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    items
        .iter()
        .filter_map(|item| {
            let source = item.get("source")?;
            let pdf = item.get("pdf")?;
            let path = clip(source.get("memberPath"), 500).unwrap_or_default();
            let member_id = source.get("memberId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            let page = number(pdf.get("page"));
            if page == 0 {
                return None;
            }
            let archive_digest = source.get("archiveDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            let member_digest = source.get("memberDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            let document_id = pdf.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            let file_digest = pdf.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            let start = pdf.get("start").and_then(Value::as_u64).and_then(|value| usize::try_from(value).ok()).unwrap_or(0);
            let end = pdf.get("end").and_then(Value::as_u64).and_then(|value| usize::try_from(value).ok()).unwrap_or(0);
            Some(EvidenceMatch { path, member_id, start_line: number(source.get("startLine")), end_line: number(source.get("endLine")), page, document_id, file_digest, start, end, source_start: number(source.get("start")), source_end: number(source.get("end")), archive_digest, member_digest })
        })
        .take(8)
        .collect()
}

fn clip(value: Option<&Value>, limit: usize) -> Option<String> {
    value.and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty() && text.chars().count() <= limit && !text.chars().any(char::is_control)).map(str::to_string)
}

pub(crate) fn recorded_source_ready(open_resource: &str, archive: &str, files: &[(String, String)], resource_id: &str, recorded_archive: &str, member_id: &str, member_digest: &str) -> bool {
    open_resource == resource_id && !recorded_archive.is_empty() && archive == recorded_archive && !member_id.is_empty() && !member_digest.is_empty() && files.iter().any(|(id, digest)| id == member_id && digest == member_digest)
}

pub(crate) fn recorded_version_ready(available: Option<bool>) -> bool {
    available == Some(true)
}

fn number(value: Option<&Value>) -> u32 {
    value.and_then(Value::as_u64).and_then(|number| u32::try_from(number).ok()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn source_report_keeps_recorded_evidence_and_one_interpretation() {
        let text_id = "ab".repeat(32);
        let image_id = "cd".repeat(32);
        let document_id = "ef".repeat(32);
        let comparison_id = "12".repeat(32);
        let resource = "34".repeat(32);
        let member = "56".repeat(32);
        let pdf = "9a".repeat(32);
        let digest = "bc".repeat(32);
        let report = "78".repeat(32);
        let observations = parse_source_observations(json!({"observations": [
            {"id": text_id, "kind": "source_text", "resourceId": resource, "limitations": ["Verification covers original hashes and tool-returned scopes, not scientific correctness.", " ", "bad\nline"], "anchor": {"memberId": member, "memberPath": "main.tex", "archiveDigest": digest, "memberDigest": member, "startLine": 1, "endLine": 3, "start": 0, "end": 12}},
            {"id": image_id, "kind": "source_image", "resourceId": resource, "anchor": {"memberId": member, "memberPath": "fig.png", "visualReview": "not_reviewed"}},
            {"id": "short", "kind": "source_text", "anchor": {}},
            {"id": document_id, "kind": "scientific_document", "anchor": {"documentScopes": [{"unit": "original-html", "blockId": "p1", "start": 0, "end": 20}, {"unit": "paragraph", "blockId": "p1", "start": 1, "end": 4}]}},
            {"id": comparison_id, "kind": "source_pdf_comparison", "resourceId": resource, "anchor": {"status": "matched", "pdfResourceId": pdf, "matches": [{"source": {"memberId": member, "memberPath": "main.tex", "archiveDigest": digest, "memberDigest": member, "startLine": 12, "endLine": 14, "start": 80, "end": 200}, "pdf": {"page": 3, "documentId": pdf, "fileDigest": digest, "start": 10, "end": 40}}]}}
        ]}).to_string().as_bytes()).unwrap();
        assert_eq!(observations.len(), 4);
        assert_eq!(observations[0].kind, ObservationKind::Text);
        assert_eq!((observations[0].start_line, observations[0].end_line, observations[0].member_id.as_str()), (1, 3, member.as_str()));
        assert_eq!((observations[0].start, observations[0].end), (0, 12));
        assert_eq!(observations[0].limitations, vec!["Verification covers original hashes and tool-returned scopes, not scientific correctness.".to_string()]);
        let listed_file = vec![(member.clone(), member.clone())];
        assert!(recorded_source_ready(&resource, &digest, &listed_file, &observations[0].resource_id, &observations[0].archive_digest, &observations[0].member_id, &observations[0].member_digest));
        assert!(recorded_version_ready(Some(true)));
        assert!(!recorded_version_ready(Some(false)));
        assert!(!recorded_version_ready(None));
        assert!(!recorded_source_ready(&resource, &pdf, &listed_file, &resource, &digest, &member, &member));
        assert!(!recorded_source_ready(&pdf, &digest, &listed_file, &resource, &digest, &member, &member));
        assert!(observations[1].visual_unreviewed);
        assert_eq!(observations[2].scopes.len(), 2);
        assert!(observations[3].matched);
        assert_eq!(observations[3].pdf_resource_id, pdf);
        assert_eq!(observations[3].matches[0].page, 3);
        assert_eq!(observations[3].matches[0].document_id, pdf);
        assert_eq!(observations[3].matches[0].file_digest, digest);
        assert_eq!((observations[3].matches[0].start, observations[3].matches[0].end), (10, 40));
        assert_eq!((observations[3].matches[0].source_start, observations[3].matches[0].source_end), (80, 200));
        assert!(recorded_source_ready(&resource, &digest, &listed_file, &resource, &observations[3].matches[0].archive_digest, &observations[3].matches[0].member_id, &observations[3].matches[0].member_digest));
        let listed = parse_source_report_list(json!({"reports": [{"id": report, "title": "Observed source", "observationIds": [text_id, image_id]}, {"id": "short", "title": "Dropped"}]}).to_string().as_bytes()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].count, 2);
        let opened = parse_opened_source_report(json!({
            "id": report, "title": "Observed source",
            "observations": [{"id": text_id, "kind": "source_text", "resourceId": resource, "anchor": {"memberPath": "main.tex", "startLine": 1, "endLine": 3}}],
            "interpretations": [{"text": "The visual meaning has not been checked.", "status": "unresolved"}, {"text": "Checked", "status": "verified"}],
            "currentAvailability": [{"observationId": text_id, "available": false, "reason": "comparison_scope_unrecorded"}]
        }).to_string().as_bytes()).unwrap();
        assert_eq!(opened.interpretations, vec!["The visual meaning has not been checked.".to_string()]);
        assert_eq!(opened.observations[0].available, Some(false));
        assert!(opened.observations[0].legacy_scope);
        let body = source_report_create_body(&resource, " Observed source ", &[text_id.clone(), image_id.clone()], " Not checked ").unwrap();
        let body: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["title"], "Observed source");
        assert_eq!(body["interpretations"][0], "Not checked");
        assert!(source_report_create_body(&resource, " ", &[text_id.clone()], "").is_none());
        assert!(source_report_create_body(&resource, "Notes", &[text_id.clone(), text_id], "").is_none());
        assert!(source_report_body("observations", &resource).is_some());
        assert!(source_report_body("create", &resource).is_none());
        assert!(source_report_read_body(&resource, &report).is_some());
        let saved = source_report_saved_body(&report).unwrap();
        let saved: Value = serde_json::from_slice(&saved).unwrap();
        assert_eq!(saved["operation"], "read");
        assert!(saved.get("bundleId").is_none());
        let window = source_report_saved_window_body(&report, &document_id).unwrap();
        let window: Value = serde_json::from_slice(&window).unwrap();
        assert_eq!(window["observationId"], document_id);
        assert!(window.get("bundleId").is_none());
        assert!(source_report_saved_body("short").is_none());
        let windows = parse_recorded_windows(json!({"windows": [
            {"scope": {"unit": "original-html", "start": 0, "end": 20}, "content": "<p>Attention</p>", "context": "Abstract", "limitations": ["Raw markup"]},
            {"scope": {"unit": "cells", "start": 1, "end": 2}, "items": [{"row": 1, "column": 2, "text": "10 mg"}, {"text": " "}]},
            {"scope": {"unit": " "}}
        ]}).to_string().as_bytes()).unwrap();
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].content, "<p>Attention</p>");
        assert_eq!(windows[0].limitations, vec!["Raw markup".to_string()]);
        assert_eq!(windows[1].items[0], RecordedItem { text: "10 mg".into(), row: Some(1), column: Some(2) });
        assert!(source_report_window_body(&resource, &report, &document_id).is_some());
        assert!(source_report_window_body(&resource, &report, "short").is_none());
    }
}
