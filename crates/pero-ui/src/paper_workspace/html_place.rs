//! The last HTML revision and evidence bundle for one paper. It is not a document identity.
use serde_json::{json, Value};

use super::html_source::HtmlEvidence;
use super::model::{is_identity, HtmlRevision};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedHtml {
    pub document_id: String,
    pub bundle_id: String,
    pub resource_id: String,
    pub offset: i32,
    pub page_offset: i32,
}

/// A saved revision is used only when it is still in the list. Otherwise the first revision opens.
pub(crate) fn chosen_document(saved: Option<&str>, revisions: &[HtmlRevision]) -> Option<String> {
    saved.filter(|id| is_identity(id) && revisions.iter().any(|revision| revision.id == *id)).map(str::to_string).or_else(|| revisions.first().map(|revision| revision.id.clone()))
}

pub(crate) fn chosen_scope(bundle_id: &str, resource_id: &str, evidence: &[HtmlEvidence]) -> Option<usize> {
    if !is_identity(bundle_id) || !is_identity(resource_id) {
        return None;
    }
    evidence.iter().position(|item| item.bundle_id == bundle_id && item.resource_id == resource_id)
}

/// A GPUI reading offset is zero at the top and negative downward. The saved value is how far down, in pixels.
pub(crate) fn reading_offset(y: f32) -> Option<i32> {
    if !y.is_finite() || y > 0. {
        return None;
    }
    let down = (-y).round();
    (down >= 0. && down <= 1_000_000.).then_some(down as i32)
}

/// Keep the newest place for this paper and drop the oldest past 64.
/// `offset` of `None` keeps the previous distance when the same revision is saved again.
pub(crate) fn remember_html(bytes: &[u8], paper_id: &str, document_id: &str, bundle_id: &str, resource_id: &str, offset: Option<i32>, page_offset: Option<i32>) -> Option<Vec<u8>> {
    if !is_identity(paper_id) || !is_identity(document_id) || !scope_pair(bundle_id, resource_id) {
        return None;
    }
    let previous = recall_html(bytes, paper_id);
    let same = previous.as_ref().filter(|place| place.document_id == document_id);
    let offset = offset.filter(|offset| (0..=1_000_000).contains(offset)).unwrap_or_else(|| same.as_ref().map(|place| place.offset).unwrap_or(0));
    let page_offset = page_offset.filter(|offset| (0..=1_000_000).contains(offset)).unwrap_or_else(|| same.as_ref().map(|place| place.page_offset).unwrap_or(0));
    let mut places = decode_places(bytes);
    places.retain(|entry| entry.paper_id != paper_id);
    places.push(PlaceEntry {
        paper_id: paper_id.to_string(),
        saved: SavedHtml { document_id: document_id.to_string(), bundle_id: bundle_id.to_string(), resource_id: resource_id.to_string(), offset, page_offset },
    });
    let skip = places.len().saturating_sub(64);
    Some(encode_places(&places[skip..]))
}

pub(crate) fn recall_html(bytes: &[u8], paper_id: &str) -> Option<SavedHtml> {
    if !is_identity(paper_id) {
        return None;
    }
    decode_places(bytes).into_iter().rev().find(|entry| entry.paper_id == paper_id).map(|entry| entry.saved)
}

fn scope_pair(bundle_id: &str, resource_id: &str) -> bool {
    bundle_id.is_empty() && resource_id.is_empty() || is_identity(bundle_id) && is_identity(resource_id)
}

fn decode_places(bytes: &[u8]) -> Vec<PlaceEntry> {
    if bytes.is_empty() || bytes.len() > 65_536 {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
        return Vec::new();
    };
    if value.get("schema").and_then(Value::as_u64) != Some(1) {
        return Vec::new();
    }
    value.get("places").and_then(Value::as_array).map(|places| places.iter().filter_map(place_entry).take(64).collect()).unwrap_or_default()
}

fn encode_places(places: &[PlaceEntry]) -> Vec<u8> {
    let places = places.iter().map(|entry| json!({
        "paperId": entry.paper_id,
        "documentId": entry.saved.document_id,
        "bundleId": entry.saved.bundle_id,
        "resourceId": entry.saved.resource_id,
        "offset": entry.saved.offset,
        "pageOffset": entry.saved.page_offset,
    })).collect::<Vec<_>>();
    serde_json::to_vec(&json!({"schema": 1, "places": places})).unwrap_or_default()
}

struct PlaceEntry {
    paper_id: String,
    saved: SavedHtml,
}

fn place_entry(value: &Value) -> Option<PlaceEntry> {
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let document_id = value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let bundle_id = value.get("bundleId").and_then(Value::as_str).unwrap_or("");
    let resource_id = value.get("resourceId").and_then(Value::as_str).unwrap_or("");
    if !scope_pair(bundle_id, resource_id) {
        return None;
    }
    let offset = value.get("offset").and_then(Value::as_i64).and_then(|offset| i32::try_from(offset).ok()).filter(|offset| (0..=1_000_000).contains(offset)).unwrap_or(0);
    let page_offset = value.get("pageOffset").and_then(Value::as_i64).and_then(|offset| i32::try_from(offset).ok()).filter(|offset| (0..=1_000_000).contains(offset)).unwrap_or(0);
    Some(PlaceEntry {
        paper_id: paper_id.to_string(),
        saved: SavedHtml { document_id: document_id.to_string(), bundle_id: bundle_id.to_string(), resource_id: resource_id.to_string(), offset, page_offset },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn revision(id: &str) -> HtmlRevision {
        HtmlRevision { id: id.to_string(), url: String::new() }
    }

    fn evidence(bundle: &str, resource: &str) -> HtmlEvidence {
        HtmlEvidence { bundle_id: bundle.to_string(), resource_id: resource.to_string() }
    }

    #[test]
    fn html_place_reopens_the_saved_revision_and_bundle() {
        let paper = "ab".repeat(32);
        let first = "cd".repeat(32);
        let second = "ef".repeat(32);
        let bundle = "12".repeat(32);
        let resource = "34".repeat(32);
        let revisions = [revision(&first), revision(&second)];
        assert_eq!(chosen_document(Some(&second), &revisions).as_deref(), Some(second.as_str()));
        assert_eq!(chosen_document(Some("missing"), &revisions).as_deref(), Some(first.as_str()));
        assert_eq!(chosen_document(None, &[]), None);
        let scopes = [evidence(&bundle, &resource)];
        assert_eq!(chosen_scope(&bundle, &resource, &scopes), Some(0));
        assert_eq!(chosen_scope(&bundle, &first, &scopes), None);
        assert_eq!(chosen_scope("", "", &scopes), None);
        let saved = remember_html(b"", &paper, &second, &bundle, &resource, Some(240), None).unwrap();
        assert_eq!(recall_html(&saved, &paper).unwrap().offset, 240);
        assert_eq!(recall_html(&saved, &paper).unwrap().page_offset, 0);
        let kept = remember_html(&saved, &paper, &second, &bundle, &resource, None, Some(480)).unwrap();
        assert_eq!(recall_html(&kept, &paper).unwrap().offset, 240);
        assert_eq!(recall_html(&kept, &paper).unwrap().page_offset, 480);
        let legacy = format!(r#"{{"schema":1,"places":[{{"paperId":"{paper}","documentId":"{second}","bundleId":"","resourceId":"","offset":12}}]}}"#);
        assert_eq!(recall_html(legacy.as_bytes(), &paper).unwrap().page_offset, 0);
        let again = remember_html(&kept, &paper, &first, "", "", None, None).unwrap();
        assert_eq!(recall_html(&again, &paper).unwrap().document_id, first);
        assert_eq!(recall_html(&again, &paper).unwrap().offset, 0);
        assert_eq!(recall_html(&again, &paper).unwrap().page_offset, 0);
        assert!(recall_html(&again, &paper).unwrap().bundle_id.is_empty());
        assert_eq!(reading_offset(-240.4), Some(240));
        assert_eq!(reading_offset(0.), Some(0));
        assert!(reading_offset(12.).is_none());
        assert!(reading_offset(f32::NAN).is_none());
        assert!(remember_html(b"", "short", &second, "", "", None, None).is_none());
        assert!(remember_html(b"", &paper, &second, &bundle, "", None, None).is_none());
        assert!(recall_html(b"not json", &paper).is_none());
    }
}
