//! Optional Docling layout for one selected figure page. A saved layout is not a measurement.
use serde_json::{json, Value};

use super::model::{is_identity, page_regions, PdfRegion};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LayoutCheck {
    pub available: bool,
    pub provider: String,
    pub version: String,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LayoutAnchor {
    pub document_id: String,
    pub file_digest: String,
    pub page: u32,
    pub rects: Vec<PdfRegion>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LayoutPlace {
    pub page: u32,
    pub unresolved: String,
    pub anchor: Option<LayoutAnchor>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LayoutLink {
    pub role: String,
    pub target: String,
    pub text: String,
    pub resolved: bool,
    pub places: Vec<LayoutPlace>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LayoutPicture {
    pub label: String,
    pub anchored: bool,
    pub links: Vec<LayoutLink>,
    pub places: Vec<LayoutPlace>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LayoutText {
    pub label: String,
    pub text: String,
    pub original: String,
    pub places: Vec<LayoutPlace>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PageLayout {
    pub id: String,
    pub created_at: String,
    pub page: u32,
    pub ocr_empty: bool,
    pub ocr_partial: bool,
    pub pictures: Vec<LayoutPicture>,
    pub texts: Vec<LayoutText>,
}

pub(crate) fn layout_status_path() -> &'static str {
    "/api/numeric/layout/status"
}

pub(crate) fn layout_request(annotation_id: &str) -> Option<Vec<u8>> {
    is_identity(annotation_id).then(|| serde_json::to_vec(&json!({ "annotationId": annotation_id })).ok())?
}

pub(crate) fn layout_record_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/numeric/layouts/{id}"))
}

pub(crate) fn parse_layout_status(bytes: &[u8]) -> Result<LayoutCheck, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.numeric.layout.invalid")?;
    let available = value.get("available").and_then(Value::as_bool).ok_or("paper.numeric.layout.invalid")?;
    let reasons = value.get("reasons").and_then(Value::as_array).map(|items| {
        items.iter().filter_map(|item| item.as_str()).map(|item| clip(item, 200)).filter(|item| !item.is_empty()).take(8).collect()
    }).unwrap_or_default();
    Ok(LayoutCheck {
        available,
        provider: clip(value.get("provider").and_then(Value::as_str).unwrap_or(""), 40),
        version: clip(value.get("version").and_then(Value::as_str).unwrap_or(""), 40),
        reasons,
    })
}

pub(crate) fn parse_saved_layouts(bytes: &[u8]) -> Result<Vec<PageLayout>, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.numeric.layout.invalid")?;
    let items = value.get("layouts").and_then(Value::as_array).ok_or("paper.numeric.layout.invalid")?;
    Ok(collect_layouts(items))
}

pub(crate) fn parse_page_layout(bytes: &[u8]) -> Result<PageLayout, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.numeric.layout.invalid")?;
    page_layout(&value).ok_or("paper.numeric.layout.invalid")
}

fn collect_layouts(items: &[Value]) -> Vec<PageLayout> {
    let mut layouts = Vec::new();
    for item in items {
        let Some(layout) = page_layout(item) else { continue };
        if layouts.iter().any(|saved: &PageLayout| saved.id == layout.id) || layouts.len() == 16 {
            continue;
        }
        layouts.push(layout);
    }
    layouts
}

fn page_layout(item: &Value) -> Option<PageLayout> {
    let result = item.get("result")?;
    let layout = result.get("layout")?;
    let texts = text_index(layout.get("texts"));
    let shown = layout_texts(layout.get("texts"));
    let pictures = layout.get("pictures").and_then(Value::as_array).map(|items| {
        items.iter().take(32).map(|picture| layout_picture(picture, &texts)).collect()
    }).unwrap_or_default();
    let ocr = result.get("ocr");
    Some(PageLayout {
        id: item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string(),
        created_at: clip(item.get("createdAt").and_then(Value::as_str).unwrap_or(""), 40),
        page: result.get("pageRange").and_then(Value::as_array).and_then(|pages| pages.first()).and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1).unwrap_or(0),
        ocr_empty: ocr.and_then(|ocr| ocr.get("resultStatus")).and_then(Value::as_str) == Some("no_text_observed"),
        ocr_partial: ocr.and_then(|ocr| ocr.get("completeRecognitionVerified")).and_then(Value::as_bool) == Some(false),
        pictures,
        texts: shown,
    })
}

fn layout_picture(picture: &Value, texts: &[IndexedText]) -> LayoutPicture {
    let links = picture.get("relationships").and_then(Value::as_array).map(|items| {
        items.iter().take(8).filter_map(|item| layout_link(item, texts)).collect()
    }).unwrap_or_default();
    LayoutPicture {
        label: clip(picture.get("label").and_then(Value::as_str).unwrap_or(""), 80),
        anchored: picture.get("layoutStatus").and_then(Value::as_str) == Some("anchored"),
        links,
        places: layout_places(picture.get("provenance")),
    }
}

fn layout_link(item: &Value, texts: &[IndexedText]) -> Option<LayoutLink> {
    let role = clip(item.get("role").and_then(Value::as_str).unwrap_or(""), 40);
    if role.is_empty() {
        return None;
    }
    let resolved = item.get("status").and_then(Value::as_str) == Some("resolved-text");
    let target = clip(item.get("targetRef").and_then(Value::as_str).unwrap_or(""), 80);
    let found = resolved.then(|| texts.iter().find(|text| text.reference == target)).flatten();
    let text = found.map(|text| text.text.clone()).unwrap_or_default();
    let places = found.map(|text| text.places.clone()).unwrap_or_default();
    let resolved = resolved && !text.is_empty();
    Some(LayoutLink { role, target, text, resolved, places })
}

struct IndexedText {
    reference: String,
    text: String,
    places: Vec<LayoutPlace>,
}

fn text_index(value: Option<&Value>) -> Vec<IndexedText> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    items.iter().take(200).filter_map(|item| {
        let reference = item.get("ref").and_then(Value::as_str)?.to_string();
        let text = clip(item.get("text").and_then(Value::as_str).unwrap_or(""), 400);
        (!reference.is_empty() && !text.is_empty()).then(|| IndexedText { reference, text, places: layout_places(item.get("provenance")) })
    }).collect()
}

fn layout_texts(value: Option<&Value>) -> Vec<LayoutText> {
    value.and_then(Value::as_array).map(|items| items.iter().take(200).filter_map(layout_text).collect()).unwrap_or_default()
}

fn layout_text(item: &Value) -> Option<LayoutText> {
    if !item.is_object() { return None; }
    let text = clip(item.get("text").and_then(Value::as_str).unwrap_or(""), 4_000);
    let original = clip(item.get("originalText").and_then(Value::as_str).unwrap_or(""), 4_000);
    let original = (original != text).then_some(original).unwrap_or_default();
    Some(LayoutText { label: clip(item.get("label").and_then(Value::as_str).unwrap_or(""), 80), text, original, places: layout_places(item.get("provenance")) })
}

fn layout_places(value: Option<&Value>) -> Vec<LayoutPlace> {
    value.and_then(Value::as_array).map(|items| items.iter().take(4).filter_map(layout_place).collect()).unwrap_or_default()
}

fn layout_place(value: &Value) -> Option<LayoutPlace> {
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let unresolved = clip(value.get("unresolvedReason").and_then(Value::as_str).unwrap_or(""), 200);
    Some(LayoutPlace { page, unresolved, anchor: value.get("anchor").and_then(layout_anchor) })
}

fn layout_anchor(value: &Value) -> Option<LayoutAnchor> {
    let document_id = value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let file_digest = value.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let rects = page_regions(value.get("rects"));
    (!rects.is_empty()).then(|| LayoutAnchor { document_id, file_digest, page, rects })
}

fn clip(value: &str, limit: usize) -> String {
    value.trim().chars().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> String {
        "ab".repeat(32)
    }

    #[test]
    fn page_layout_keeps_picture_captions_and_stays_unverified() {
        let annotation = id();
        assert_eq!(layout_status_path(), "/api/numeric/layout/status");
        assert!(layout_request("short").is_none());
        assert!(layout_record_path("short").is_none());
        assert_eq!(layout_record_path(&annotation).unwrap(), format!("/api/numeric/layouts/{annotation}"));
        assert_eq!(serde_json::from_slice::<Value>(&layout_request(&annotation).unwrap()).unwrap()["annotationId"], annotation);
        let status = parse_layout_status(json!({"available": false, "provider": "docling", "version": "2.146.0", "reasons": ["Missing model"]}).to_string().as_bytes()).unwrap();
        assert!(!status.available);
        assert_eq!(status.reasons, vec!["Missing model".to_string()]);
        let record = json!({
            "id": annotation,
            "createdAt": "2026-12-12T00:00:00Z",
            "result": {
                "scientificAcceptance": "unverified",
                "pageRange": [28, 28],
                "ocr": {"resultStatus": "no_text_observed", "completeRecognitionVerified": false},
                "layout": {
                    "texts": [
                        {"ref": "#/texts/0", "text": " Figure 1. ", "provenance": [{"page": 28, "unresolvedReason": "moved", "anchor": null}]},
                        {"ref": "#/texts/1", "label": "Section", "text": "Kept", "originalText": "Kept raw"},
                        {"ref": "#/texts/2", "label": "Same", "text": "Same words", "originalText": "Same words"}
                    ],
                    "pictures": [{
                        "label": "Figure",
                        "layoutStatus": "anchored",
                        "provenance": [{"page": 28, "anchor": {"documentId": annotation, "fileDigest": annotation, "page": 28, "rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.4}, {"x": 2, "y": 0, "width": 0.1, "height": 0.1}]}}],
                        "relationships": [
                            {"role": "caption", "targetRef": "#/texts/0", "status": "resolved-text"},
                            {"role": "child", "targetRef": "#/texts/9", "status": "unresolved-text-reference"}
                        ]
                    }, {"label": "", "layoutStatus": "unresolved", "relationships": []}]
                },
                "rawExport": {"pictures": ["drop this bulk"]}
            }
        });
        let layout = parse_page_layout(&serde_json::to_vec(&record).unwrap()).unwrap();
        assert_eq!(layout.page, 28);
        assert!(layout.ocr_empty && layout.ocr_partial);
        assert_eq!(layout.texts.len(), 3);
        assert_eq!(layout.texts[0].text, "Figure 1.");
        assert!(layout.texts[0].original.is_empty());
        assert_eq!(layout.texts[1].original, "Kept raw");
        assert!(layout.texts[2].original.is_empty());
        assert_eq!(layout.pictures[0].links[0].text, "Figure 1.");
        assert_eq!(layout.pictures[0].links[0].places[0].unresolved, "moved");
        assert!(layout.pictures[0].links[0].places[0].anchor.is_none());
        assert_eq!(layout.pictures[0].places[0].anchor.as_ref().unwrap().rects.len(), 1);
        assert!(!layout.pictures[0].links[1].resolved);
        assert_eq!(layout.pictures[0].links[1].target, "#/texts/9");
        assert!(layout.pictures[1].places.is_empty());
        assert!(!layout.pictures[1].anchored);
        let listed = parse_saved_layouts(json!({"layouts": [record, {"id": "short"}]}).to_string().as_bytes()).unwrap();
        assert_eq!(listed.len(), 1);
        assert!(parse_layout_status(br#"{"provider":"docling"}"#).is_err());
    }
}
