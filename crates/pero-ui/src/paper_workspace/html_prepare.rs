//! Authorized official HTML that can be formatted for reading.
use super::model::{is_identity, parse_html_revisions, HtmlRevision};
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlSource {
    pub bundle_id: String,
    pub resource_id: String,
    pub revision: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlOverview {
    pub revisions: Vec<HtmlRevision>,
    pub sources: Vec<HtmlSource>,
    pub withheld: bool,
    pub review_url: String,
}

pub(crate) fn parse_html_overview(bytes: &[u8]) -> Result<HtmlOverview, String> {
    let revisions = parse_html_revisions(bytes)?;
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid document".to_string())?;
    let mut sources = Vec::new();
    let mut withheld = false;
    if let Some(items) = value.get("sources").and_then(Value::as_array) {
        for item in items.iter().take(32) {
            let Some(bundle_id) = item.get("bundleId").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
            let Some(resource_id) = item.get("resourceId").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
            let Some(authorized) = item.get("authorized").and_then(Value::as_bool) else { continue };
            if !authorized {
                withheld = true;
                continue;
            }
            if sources.iter().any(|saved: &HtmlSource| saved.bundle_id == bundle_id && saved.resource_id == resource_id) {
                continue;
            }
            if sources.len() == 16 {
                continue;
            }
            let revision = item.get("revision").and_then(Value::as_str).filter(|revision| revision_token(revision)).unwrap_or("").to_string();
            sources.push(HtmlSource { bundle_id: bundle_id.to_string(), resource_id: resource_id.to_string(), revision });
        }
    }
    let review_url = value.get("reviewUrl").and_then(Value::as_str).filter(|url| super::model::open_link(url)).unwrap_or("").to_string();
    Ok(HtmlOverview { revisions, sources, withheld, review_url })
}

/// The first prepare reads the authorized source. Retrying a failed prepare asks the server to refresh it.
pub(crate) fn html_prepare_request(paper_id: &str, bundle_id: &str, resource_id: &str, refresh: bool) -> Option<Vec<u8>> {
    if !is_identity(paper_id) || !is_identity(bundle_id) || !is_identity(resource_id) {
        return None;
    }
    let mut body = json!({ "operation": "prepare", "paperId": paper_id, "bundleId": bundle_id, "resourceId": resource_id });
    if refresh {
        body["refresh"] = json!(true);
    }
    serde_json::to_vec(&body).ok()
}

pub(crate) fn parse_prepared_document(bytes: &[u8]) -> Result<String, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid document".to_string())?;
    value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id)).map(str::to_string).ok_or_else(|| "Invalid document".to_string())
}

fn revision_token(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes.next() == Some(b'v') && matches!(bytes.next(), Some(b'1'..=b'9')) && bytes.all(|byte| byte.is_ascii_digit()) && value.len() <= 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_prepare_keeps_authorized_sources() {
        let paper = "ab".repeat(32);
        let bundle = "cd".repeat(32);
        let resource = "ef".repeat(32);
        let other = "12".repeat(32);
        let overview = parse_html_overview(&json!({
            "revisions": [],
            "sources": [
                {"bundleId": bundle, "resourceId": resource, "revision": "v2", "authorized": true},
                {"bundleId": bundle, "resourceId": resource, "revision": "v2", "authorized": true},
                {"bundleId": bundle, "resourceId": other, "revision": "latest", "authorized": false},
                {"bundleId": "short", "resourceId": resource, "authorized": true}
            ]
        }).to_string().into_bytes()).unwrap();
        assert!(overview.revisions.is_empty());
        assert_eq!(overview.sources.len(), 1);
        assert_eq!(overview.sources[0].revision, "v2");
        assert!(overview.withheld);
        assert!(overview.review_url.is_empty());
        let reviewed = parse_html_overview(&json!({"revisions": [], "sources": [], "reviewUrl": "https://arxiv.org/abs/1706.03762"}).to_string().into_bytes()).unwrap();
        assert_eq!(reviewed.review_url, "https://arxiv.org/abs/1706.03762");
        assert!(parse_html_overview(&json!({"revisions": [], "sources": [], "reviewUrl": "http://arxiv.org/abs/1"}).to_string().into_bytes()).unwrap().review_url.is_empty());
        let body = html_prepare_request(&paper, &bundle, &resource, false).unwrap();
        let saved: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(saved["operation"], "prepare");
        assert_eq!(saved["paperId"], paper);
        assert_eq!(saved["bundleId"], bundle);
        assert_eq!(saved["resourceId"], resource);
        assert!(saved.get("refresh").is_none());
        let again: Value = serde_json::from_slice(&html_prepare_request(&paper, &bundle, &resource, true).unwrap()).unwrap();
        assert_eq!(again["refresh"], true);
        assert_eq!(again["resourceId"], resource);
        assert!(html_prepare_request("short", &bundle, &resource, true).is_none());
        assert_eq!(parse_prepared_document(&json!({"documentId": paper}).to_string().into_bytes()).unwrap(), paper);
        assert!(parse_prepared_document(br#"{"documentId":"short"}"#).is_err());
    }
}
