//! Original HTML is a character window of the stored source, not a rendered page.
use super::model::{block_identity, is_identity};
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlEvidence {
    pub bundle_id: String,
    pub resource_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlOriginal {
    pub document_id: String,
    pub content: String,
    pub start: u32,
    pub end: u32,
    pub next: Option<u32>,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
}

pub(crate) fn parse_document_scopes(bytes: &[u8], document_id: &str) -> Vec<HtmlEvidence> {
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else { return Vec::new() };
    let Some(revision) = value.get("revisions").and_then(Value::as_array).and_then(|items| items.iter().find(|item| item.get("id").and_then(Value::as_str) == Some(document_id))) else {
        return Vec::new();
    };
    let mut scopes = Vec::new();
    if let Some(items) = revision.get("scopes").and_then(Value::as_array) {
        for item in items.iter().take(8) {
            push_scope(&mut scopes, item);
        }
    }
    if scopes.is_empty() {
        push_scope(&mut scopes, revision);
    }
    scopes
}

pub(crate) const OFFICIAL_PAGE_LIMIT: usize = 8 * 1024 * 1024;

/// Structured blocks remain for a recorded source, a failed page, or before that page starts loading.
pub(crate) fn structured_html_fallback(recorded: bool, failed: bool, ready: bool, loading: bool) -> bool {
    recorded || failed || !ready && !loading
}

/// The formatted reader accepts one UTF-8 HTML document within the page limit.
pub(crate) fn official_page(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > OFFICIAL_PAGE_LIMIT {
        return Err("Invalid document".to_string());
    }
    String::from_utf8(bytes.to_vec()).map_err(|_| "Invalid document".to_string())
}

pub(crate) fn html_source_request(document_id: &str, block_id: &str, start: Option<u32>, bundle_id: Option<&str>, resource_id: Option<&str>) -> Option<Vec<u8>> {
    if !is_identity(document_id) || !block_identity(block_id) {
        return None;
    }
    let scoped = match (bundle_id, resource_id) {
        (None, None) => None,
        (Some(bundle), Some(resource)) if is_identity(bundle) && is_identity(resource) => Some((bundle, resource)),
        _ => return None,
    };
    let mut body = json!({ "operation": "source", "documentId": document_id, "blockId": block_id });
    if let Some(start) = start {
        body["start"] = json!(start);
    }
    if let Some((bundle, resource)) = scoped {
        body["bundleId"] = json!(bundle);
        body["resourceId"] = json!(resource);
    }
    serde_json::to_vec(&body).ok()
}

pub(crate) fn parse_html_original(bytes: &[u8]) -> Result<HtmlOriginal, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid document".to_string())?;
    if value.get("textKind").and_then(Value::as_str) != Some("original-html") {
        return Err("Invalid document".to_string());
    }
    let document_id = value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid document".to_string())?;
    let content = value.get("content").and_then(Value::as_str).ok_or_else(|| "Invalid document".to_string())?;
    let start = value.get("start").and_then(Value::as_u64).and_then(|start| u32::try_from(start).ok()).ok_or_else(|| "Invalid document".to_string())?;
    let end = value.get("end").and_then(Value::as_u64).and_then(|end| u32::try_from(end).ok()).filter(|end| *end >= start).ok_or_else(|| "Invalid document".to_string())?;
    if end - start > 4800 || content.chars().count() > 4800 {
        return Err("Invalid document".to_string());
    }
    let next = value.get("nextStart").and_then(Value::as_u64).and_then(|next| u32::try_from(next).ok()).filter(|next| *next > start);
    let lines = value.get("blockLocator").and_then(|locator| {
        let start_line = locator.get("start_line").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok())?;
        let end_line = locator.get("end_line").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= start_line)?;
        Some((start_line, end_line))
    });
    Ok(HtmlOriginal {
        document_id: document_id.to_string(),
        content: content.chars().take(4800).collect(),
        start,
        end,
        next,
        start_line: lines.map(|lines| lines.0),
        end_line: lines.map(|lines| lines.1),
    })
}

fn push_scope(scopes: &mut Vec<HtmlEvidence>, item: &Value) {
    let Some(bundle_id) = item.get("bundleId").and_then(Value::as_str).filter(|id| is_identity(id)) else { return };
    let Some(resource_id) = item.get("resourceId").and_then(Value::as_str).filter(|id| is_identity(id)) else { return };
    if scopes.iter().any(|scope| scope.bundle_id == bundle_id && scope.resource_id == resource_id) || scopes.len() == 8 {
        return;
    }
    scopes.push(HtmlEvidence { bundle_id: bundle_id.to_string(), resource_id: resource_id.to_string() });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn html_source_keeps_one_character_window() {
        let document = "ab".repeat(32);
        let bundle = "cd".repeat(32);
        let resource = "ef".repeat(32);
        let other = "12".repeat(32);
        let overview = json!({
            "revisions": [{
                "id": document,
                "bundleId": bundle,
                "resourceId": resource,
                "scopes": [
                    {"bundleId": bundle, "resourceId": resource},
                    {"bundleId": bundle, "resourceId": resource},
                    {"bundleId": other, "resourceId": resource}
                ]
            }]
        });
        let scopes = parse_document_scopes(&overview.to_string().into_bytes(), &document);
        assert_eq!(scopes.len(), 2);
        assert_eq!(scopes[1].bundle_id, other);
        let body = html_source_request(&document, "b000001", Some(120), Some(&bundle), Some(&resource)).unwrap();
        let saved: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(saved["operation"], "source");
        assert_eq!(saved["blockId"], "b000001");
        assert_eq!(saved["start"], 120);
        assert_eq!(saved["bundleId"], bundle);
        assert!(html_source_request(&document, "b000001", None, Some(&bundle), None).is_none());
        assert!(html_source_request(&document, "has space", None, None, None).is_none());
        let window = parse_html_original(&json!({
            "documentId": document,
            "textKind": "original-html",
            "content": "<p>Exact</p>",
            "start": 40,
            "end": 52,
            "nextStart": 52,
            "blockLocator": {"start_line": 4, "end_line": 6}
        }).to_string().into_bytes()).unwrap();
        assert_eq!(window.content, "<p>Exact</p>");
        assert_eq!(window.next, Some(52));
        assert_eq!(window.start_line, Some(4));
        assert_eq!(window.end_line, Some(6));
        let unlocated = parse_html_original(&json!({"documentId": document, "textKind": "original-html", "content": "<p>x</p>", "start": 0, "end": 6, "blockLocator": {"start_line": 8, "end_line": 3}}).to_string().into_bytes()).unwrap();
        assert_eq!((unlocated.start, unlocated.end, unlocated.start_line, unlocated.end_line), (0, 6, None, None));
        assert!(parse_html_original(&json!({"documentId": document, "textKind": "decoded-html-text", "content": "x", "start": 0, "end": 1}).to_string().into_bytes()).is_err());
        assert!(!structured_html_fallback(false, false, false, true));
        assert!(structured_html_fallback(false, true, false, false));
        assert!(!structured_html_fallback(false, false, true, false));
        assert!(structured_html_fallback(false, false, false, false));
        assert!(structured_html_fallback(true, false, true, false));
        assert_eq!(official_page(b"<p>Hi</p>").unwrap(), "<p>Hi</p>");
        assert!(official_page(&[0xff]).is_err());
        assert!(official_page(&vec![b'a'; OFFICIAL_PAGE_LIMIT + 1]).is_err());
    }
}
