//! arXiv reading review. One saved paper can confirm its official HTML, and TeX when that version has an archive.
use super::model::{is_identity, open_link};
use serde_json::{json, Value};

#[derive(Clone)]
pub(crate) struct ReadingOffer {
    pub draft_id: String,
    pub review_id: String,
    pub version: String,
    pub html_url: String,
    pub tex_url: String,
}

pub(crate) enum ReadingProgress {
    Wait { draft_id: String },
    Ready(ReadingOffer),
    Stopped(String),
}

pub(crate) struct ReadingChoice {
    pub bundle_id: String,
    pub source_bundle: String,
    pub source_resource: String,
    pub source_ids: Vec<String>,
}

pub(crate) fn reading_path(paper_id: &str) -> Option<String> {
    is_identity(paper_id).then(|| format!("/api/papers/{paper_id}/reading"))
}

pub(crate) fn reading_review_body(draft_id: Option<&str>, refresh: bool) -> Option<Vec<u8>> {
    let body = match draft_id {
        Some(id) if is_identity(id) => json!({ "operation": "review", "draftId": id }),
        Some(_) => return None,
        None if refresh => json!({ "operation": "review", "refresh": true }),
        None => json!({ "operation": "review" }),
    };
    serde_json::to_vec(&body).ok()
}

pub(crate) fn reading_confirm_body(draft_id: &str, review_id: &str, tex: bool) -> Option<Vec<u8>> {
    if !is_identity(draft_id) || !is_identity(review_id) {
        return None;
    }
    serde_json::to_vec(&json!({ "operation": "confirm", "draftId": draft_id, "reviewId": review_id, "tex": tex, "confirmedDownloads": true })).ok()
}

pub(crate) fn parse_reading_review(bytes: &[u8]) -> Result<ReadingProgress, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid reading review".to_string())?;
    let status = value.get("status").and_then(Value::as_str).unwrap_or("");
    let draft_id = value.get("draftId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    match status {
        "inspecting" if !draft_id.is_empty() => Ok(ReadingProgress::Wait { draft_id }),
        "ready" => {
            let review_id = value.get("reviewId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid reading review".to_string())?;
            let version = value.get("version").and_then(Value::as_str).filter(|version| version_token(version)).ok_or_else(|| "Invalid reading review".to_string())?;
            let html_url = value.get("htmlUrl").and_then(Value::as_str).filter(|url| open_link(url)).ok_or_else(|| "Invalid reading review".to_string())?;
            let tex_url = value.get("texUrl").and_then(Value::as_str).filter(|url| open_link(url)).unwrap_or("").to_string();
            if draft_id.is_empty() {
                return Err("Invalid reading review".to_string());
            }
            Ok(ReadingProgress::Ready(ReadingOffer { draft_id, review_id: review_id.to_string(), version: version.to_string(), html_url: html_url.to_string(), tex_url }))
        }
        "failed" | "cancelled" => Ok(ReadingProgress::Stopped(clip(value.get("error")))),
        _ => Err("Invalid reading review".to_string()),
    }
}

pub(crate) fn parse_reading_choice(bytes: &[u8]) -> Result<ReadingChoice, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid reading review".to_string())?;
    let bundle_id = value.get("bundle").and_then(|bundle| bundle.get("id")).and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid reading review".to_string())?;
    let source = value.get("source").ok_or_else(|| "Invalid reading review".to_string())?;
    if source.get("authorized").and_then(Value::as_bool) != Some(true) {
        return Err("Invalid reading review".to_string());
    }
    let source_bundle = source.get("bundleId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid reading review".to_string())?;
    let source_resource = source.get("resourceId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid reading review".to_string())?;
    let mut source_ids = Vec::new();
    if let Some(items) = value.get("sourceIds").and_then(Value::as_array) {
        for item in items.iter().take(8) {
            let Some(id) = item.as_str().filter(|id| is_identity(id)) else { continue };
            if !source_ids.iter().any(|saved: &String| saved == id) {
                source_ids.push(id.to_string());
            }
        }
    }
    Ok(ReadingChoice { bundle_id: bundle_id.to_string(), source_bundle: source_bundle.to_string(), source_resource: source_resource.to_string(), source_ids })
}

fn version_token(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes.next() == Some(b'v') && matches!(bytes.next(), Some(b'1'..=b'9')) && bytes.all(|byte| byte.is_ascii_digit()) && value.len() <= 8
}

fn clip(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty() && !text.chars().any(char::is_control)).map(|text| text.chars().take(500).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_review_keeps_one_html_version_and_optional_tex() {
        let paper = "ab".repeat(32);
        let draft = "cd".repeat(32);
        let review = "ef".repeat(32);
        let bundle = "12".repeat(32);
        let resource = "34".repeat(32);
        let archive = "56".repeat(32);
        assert_eq!(reading_path(&paper).as_deref(), Some(format!("/api/papers/{paper}/reading").as_str()));
        let first: Value = serde_json::from_slice(&reading_review_body(None, false).unwrap()).unwrap();
        assert_eq!(first["operation"], "review");
        assert!(first.get("draftId").is_none());
        assert!(first.get("refresh").is_none());
        let again: Value = serde_json::from_slice(&reading_review_body(None, true).unwrap()).unwrap();
        assert_eq!(again["refresh"], true);
        let polled: Value = serde_json::from_slice(&reading_review_body(Some(&draft), false).unwrap()).unwrap();
        assert_eq!(polled["draftId"], draft);
        assert!(reading_review_body(Some("short"), false).is_none());
        assert!(matches!(parse_reading_review(&json!({"status": "inspecting", "draftId": draft}).to_string().into_bytes()).unwrap(), ReadingProgress::Wait { draft_id } if draft_id == draft));
        let ReadingProgress::Ready(offer) = parse_reading_review(&json!({"status": "ready", "draftId": draft, "reviewId": review, "version": "v2", "htmlUrl": "https://arxiv.org/html/1706.03762v2", "texUrl": "https://arxiv.org/src/1706.03762"}).to_string().into_bytes()).unwrap() else { panic!("ready"); };
        assert_eq!(offer.version, "v2");
        assert_eq!(offer.tex_url, "https://arxiv.org/src/1706.03762");
        let ReadingProgress::Ready(plain) = parse_reading_review(&json!({"status": "ready", "draftId": draft, "reviewId": review, "version": "v2", "htmlUrl": "https://arxiv.org/html/1706.03762v2", "texUrl": "http://arxiv.org/src/1"}).to_string().into_bytes()).unwrap() else { panic!("plain"); };
        assert!(plain.tex_url.is_empty());
        let ReadingProgress::Stopped(message) = parse_reading_review(&json!({"status": "failed", "draftId": draft, "error": "arXiv unavailable"}).to_string().into_bytes()).unwrap() else { panic!("failed"); };
        assert_eq!(message, "arXiv unavailable");
        assert!(parse_reading_review(&json!({"status": "ready", "draftId": draft, "reviewId": review, "version": "latest", "htmlUrl": "https://arxiv.org/html/1"}).to_string().into_bytes()).is_err());
        let body: Value = serde_json::from_slice(&reading_confirm_body(&draft, &review, true).unwrap()).unwrap();
        assert_eq!(body["tex"], true);
        assert_eq!(body["confirmedDownloads"], true);
        assert!(reading_confirm_body("short", &review, false).is_none());
        let choice = parse_reading_choice(&json!({"bundle": {"id": bundle}, "source": {"bundleId": bundle, "resourceId": resource, "authorized": true}, "sourceIds": [archive, "nope", archive]}).to_string().into_bytes()).unwrap();
        assert_eq!(choice.source_ids, vec![archive]);
        assert_eq!(choice.source_resource, resource);
        assert!(parse_reading_choice(&json!({"bundle": {"id": bundle}, "source": {"bundleId": bundle, "resourceId": resource, "authorized": false}}).to_string().into_bytes()).is_err());
    }
}
