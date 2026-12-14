//! Library file download. Prepare a review, confirm the PDF and optional TeX,
//! then export the acquired copies.
use super::model::is_identity;
use serde_json::{json, Value};

const POLLS: u32 = 120;

pub(crate) fn files_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/papers/{id}/files"))
}

pub(crate) fn poll_limit() -> u32 {
    POLLS
}

pub(crate) fn files_prepare_body(draft_id: Option<&str>) -> Option<Vec<u8>> {
    let body = match draft_id {
        Some(id) if is_identity(id) => json!({ "operation": "prepare", "draftId": id }),
        Some(_) => return None,
        None => json!({ "operation": "prepare" }),
    };
    serde_json::to_vec(&body).ok()
}

pub(crate) fn files_confirm_body(draft_id: &str, review_id: &str, tex: bool) -> Option<Vec<u8>> {
    if !optional_identity(draft_id) || !is_identity(review_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "operation": "confirm", "draftId": nullable(draft_id), "reviewId": review_id, "pdf": true, "tex": tex, "confirmedDownloads": true })).ok()
}

pub(crate) fn files_export_body(document_id: &str, bundle_id: &str, pdf_resource: &str, source_resource: Option<&str>) -> Option<Vec<u8>> {
    if !optional_identity(document_id) || !optional_identity(bundle_id) || !optional_identity(pdf_resource) || source_resource.is_some_and(|id| !optional_identity(id)) {
        return None;
    }
    let mut body = json!({ "operation": "export", "documentId": nullable(document_id), "bundleId": nullable(bundle_id), "pdfResourceId": nullable(pdf_resource), "sourceResourceId": Value::Null });
    if let Some(source) = source_resource {
        body["sourceResourceId"] = nullable(source);
    }
    serde_json::to_vec(&body).ok()
}

pub(crate) fn acquire_body(operation: &str, bundle_id: &str, resource_id: &str) -> Option<Vec<u8>> {
    if !matches!(operation, "status" | "start" | "cancel") || !is_identity(bundle_id) || !is_identity(resource_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "operation": operation, "bundleId": bundle_id, "resourceId": resource_id })).ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileReview {
    pub status: String,
    pub draft_id: String,
    pub review_id: String,
    pub document_id: String,
    pub pdf_available: bool,
    pub pdf_resource: String,
    pub tex_available: bool,
    pub tex_resource: String,
    pub tex_reason: String,
    pub error: String,
}

pub(crate) fn parse_file_review(bytes: &[u8]) -> Result<FileReview, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid files".to_string())?;
    let status = token(value.get("status"))?;
    let pdf = value.get("pdf");
    let tex = value.get("tex");
    Ok(FileReview {
        status,
        draft_id: optional_id(value.get("draftId"))?,
        review_id: optional_id(value.get("reviewId"))?,
        document_id: optional_id(value.get("documentId"))?,
        pdf_available: pdf.and_then(|item| item.get("available")).and_then(Value::as_bool).unwrap_or(false),
        pdf_resource: optional_id(pdf.and_then(|item| item.get("resourceId")))?,
        tex_available: tex.and_then(|item| item.get("available")).and_then(Value::as_bool).unwrap_or(false),
        tex_resource: optional_id(tex.and_then(|item| item.get("resourceId")))?,
        tex_reason: clip(tex.and_then(|item| item.get("reason"))),
        error: clip(value.get("error")),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileChoice {
    pub document_id: String,
    pub bundle_id: String,
    pub pdf_resource: String,
    pub source_resource: String,
}

pub(crate) fn parse_file_choice(bytes: &[u8]) -> Result<FileChoice, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid files".to_string())?;
    Ok(FileChoice {
        document_id: optional_id(value.get("documentId"))?,
        bundle_id: optional_id(value.get("bundleId"))?,
        pdf_resource: optional_id(value.get("pdfResourceId"))?,
        source_resource: optional_id(value.get("sourceResourceId"))?,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AcquireJob {
    pub status: String,
    pub local: bool,
    pub error: String,
    pub warnings: Vec<String>,
}

pub(crate) fn parse_acquire_job(bytes: &[u8]) -> Result<AcquireJob, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid files".to_string())?;
    let warnings = value
        .get("receipt")
        .and_then(|receipt| receipt.get("extractionWarnings"))
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::trim)).filter(|text| !text.is_empty()).take(8).map(|text| text.chars().take(200).collect()).collect())
        .unwrap_or_default();
    Ok(AcquireJob { status: token(value.get("status"))?, local: value.get("localAvailable").and_then(Value::as_bool).unwrap_or(false), error: clip(value.get("error")), warnings })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedCopy {
    pub pdf: String,
    pub tex: String,
    pub tex_note: String,
}

pub(crate) fn parse_saved_copy(bytes: &[u8]) -> Result<SavedCopy, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid files".to_string())?;
    let pdf = path_text(value.get("pdf"))?;
    if pdf.is_empty() {
        return Err("Invalid files".to_string());
    }
    Ok(SavedCopy { pdf, tex: path_text(value.get("tex"))?, tex_note: clip(value.get("texNote")) })
}

fn nullable(id: &str) -> Value {
    if id.is_empty() {
        Value::Null
    } else {
        Value::String(id.to_string())
    }
}

fn optional_identity(id: &str) -> bool {
    id.is_empty() || is_identity(id)
}

fn optional_id(value: Option<&Value>) -> Result<String, String> {
    match value {
        None | Some(Value::Null) => Ok(String::new()),
        Some(value) => {
            let id = value.as_str().unwrap_or("");
            if is_identity(id) {
                Ok(id.to_string())
            } else {
                Err("Invalid files".to_string())
            }
        }
    }
}

fn token(value: Option<&Value>) -> Result<String, String> {
    let text = value.and_then(Value::as_str).unwrap_or("");
    if !text.is_empty() && text.len() <= 40 && text.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'_') {
        Ok(text.to_string())
    } else {
        Err("Invalid files".to_string())
    }
}

fn clip(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or("").trim().chars().take(500).collect()
}

fn path_text(value: Option<&Value>) -> Result<String, String> {
    match value {
        None | Some(Value::Null) => Ok(String::new()),
        Some(value) => {
            let text = value.as_str().unwrap_or("");
            if text.is_empty() {
                return Ok(String::new());
            }
            if text.len() <= 500 && !text.chars().any(char::is_control) && !text.split(['/', '\\']).any(|part| part == "..") {
                Ok(text.to_string())
            } else {
                Err("Invalid files".to_string())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paper_workspace::model::parse_paper;
    use serde_json::json;

    #[test]
    fn library_files_keep_a_confirmed_pdf_and_tex_copy() {
        let id = "ab".repeat(32);
        let paper = parse_paper(json!({"id": id, "title": "Attention", "source": "arxiv", "url": "https://arxiv.org/abs/1706.03762", "arxivUrl": "https://arxiv.org/abs/1706.03762", "pdfCandidateUrl": "https://arxiv.org/pdf/1706.03762"}).to_string().as_bytes()).unwrap();
        assert_eq!(paper.arxiv_url, "https://arxiv.org/abs/1706.03762");
        assert!(parse_paper(json!({"id": id, "title": "Attention", "source": "arxiv", "arxivUrl": "http://arxiv.org/abs/1"}).to_string().as_bytes()).unwrap().arxiv_url.is_empty());
        let review = parse_file_review(json!({"status": "ready", "draftId": id, "reviewId": id, "documentId": id, "pdf": {"available": true, "resourceId": id}, "tex": {"available": true, "resourceId": id, "reason": ""}}).to_string().as_bytes()).unwrap();
        assert!(review.pdf_available && review.tex_available);
        assert!(files_confirm_body(&review.draft_id, &review.review_id, true).is_some());
        assert!(files_confirm_body("", &review.review_id, false).is_some());
        assert!(files_confirm_body("not-an-id", &review.review_id, false).is_none());
        assert_eq!(files_path(&id).as_deref(), Some(format!("/api/papers/{id}/files").as_str()));
        assert_eq!(poll_limit(), 120);
        assert!(files_export_body(&id, "", &id, None).is_some());
        assert!(files_export_body("not-an-id", &id, &id, None).is_none());
        let inspecting = parse_file_review(json!({"status": "inspecting", "draftId": id}).to_string().as_bytes()).unwrap();
        assert_eq!(inspecting.status, "inspecting");
        assert!(files_prepare_body(Some(&inspecting.draft_id)).is_some());
        let choice = parse_file_choice(json!({"documentId": id, "bundleId": id, "pdfResourceId": id, "sourceResourceId": id}).to_string().as_bytes()).unwrap();
        assert_eq!(choice.pdf_resource, id);
        let running = parse_acquire_job(json!({"status": "running"}).to_string().as_bytes()).unwrap();
        assert_eq!(running.status, "running");
        let done = parse_acquire_job(json!({"status": "completed", "localAvailable": true, "receipt": {"extractionWarnings": ["Kept", "  "]}}).to_string().as_bytes()).unwrap();
        assert_eq!(done.warnings, vec!["Kept".to_string()]);
        let saved = parse_saved_copy(json!({"pdf": "/Users/pero/paper/1706.03762.pdf", "tex": "/Users/pero/paper/1706.03762-src.tar.gz"}).to_string().as_bytes()).unwrap();
        assert!(saved.pdf.ends_with(".pdf") && saved.tex.ends_with(".tar.gz"));
        assert!(parse_saved_copy(json!({"pdf": "/tmp/../secret.pdf"}).to_string().as_bytes()).is_err());
        assert!(acquire_body("start", &id, &id).is_some());
        assert!(acquire_body("drop", &id, &id).is_none());
    }
}
