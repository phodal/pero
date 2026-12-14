use super::*;

pub(crate) fn annotation_image_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/annotations/{id}/image"))
}

pub(crate) fn extraction_image_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/numeric/extractions/{id}/image"))
}

pub(crate) fn figure_download_name(page: u32) -> Option<String> {
    (page >= 1).then(|| format!("figure-{page}.png"))
}

pub(crate) fn parse_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < 8 || bytes.len() > 4 * 1024 * 1024 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("Invalid image".to_string());
    }
    Ok(bytes.to_vec())
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct QuoteFocus {
    pub page: u32,
    pub start: usize,
    pub end: usize,
    pub rects: Vec<PdfRegion>,
}

pub(crate) fn quote_focus(pages: &[PdfPageText], quote: &str) -> Option<QuoteFocus> {
    let quote = quote.trim();
    if quote.is_empty() {
        return None;
    }
    pages.iter().find_map(|page| {
        let start = page.text.find(quote)?;
        let start = page.text[..start].chars().count();
        Some(QuoteFocus { page: page.number, start, end: start + quote.chars().count(), rects: Vec::new() })
    })
}

pub(crate) fn pdf_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/pdf?paperId={id}"))
}

pub(crate) fn pdf_document_path(id: &str) -> Option<String> {
    is_research_id(id).then(|| format!("/api/pdf/{id}"))
}

pub(crate) fn pdf_file_path(document_id: &str) -> Option<String> {
    is_identity(document_id).then(|| format!("/api/pdf/{document_id}/file"))
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn tex_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/papers/{id}/tex"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PdfPageText {
    pub number: u32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PdfText {
    pub id: String,
    pub document_id: String,
    pub file_digest: String,
    pub source_url: String,
    pub original_url: String,
    pub pages: Vec<PdfPageText>,
    pub notes: Vec<PdfNote>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PdfRegion {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PdfNote {
    pub id: String,
    pub page: u32,
    pub kind: String,
    pub quote: String,
    pub note: String,
    pub created_at: String,
    pub rects: Vec<PdfRegion>,
}

pub(crate) fn parse_pdf(bytes: &[u8]) -> Result<Option<PdfText>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid PDF".to_string())?;
    let Some(document) = value.get("document").filter(|document| !document.is_null()) else {
        return Ok(None);
    };
    let id = document.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid PDF".to_string())?;
    let file_digest = document.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let pages = pages_of(document);
    let source_url = https_url(document.get("sourceUrl"));
    let original_url = https_url(value.get("originalUrl"));
    let mut notes: Vec<PdfNote> = value
        .get("annotations")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| pdf_note(item, id)).collect())
        .unwrap_or_default();
    notes.sort_by(|left, right| left.page.cmp(&right.page).then_with(|| left.id.cmp(&right.id)));
    Ok(Some(PdfText { id: id.to_string(), document_id: id.to_string(), file_digest, source_url, original_url, pages, notes }))
}

pub(crate) fn highlight_locate_request(document_id: &str, file_digest: &str, page: u32, start: usize, end: usize) -> Option<Vec<u8>> {
    if !is_identity(document_id) || !is_identity(file_digest) || page < 1 || end <= start || end - start > 4000 {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "documentId": document_id, "fileDigest": file_digest, "page": page, "start": start, "end": end })).ok()
}

pub(crate) fn parse_highlight_regions(bytes: &[u8]) -> Result<Vec<PdfRegion>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid highlight".to_string())?;
    let rects = value.get("rects").and_then(Value::as_array).ok_or_else(|| "Invalid highlight".to_string())?;
    let mut regions = Vec::new();
    for rect in rects.iter().take(100) {
        let region = pdf_region(rect).ok_or_else(|| "Invalid highlight".to_string())?;
        regions.push(region);
    }
    if regions.is_empty() { return Err("Invalid highlight".to_string()); }
    Ok(regions)
}

pub(crate) fn figure_request(document_id: &str, file_digest: &str, page: u32, region: &PdfRegion, note: &str) -> Option<Vec<u8>> {
    if !is_identity(document_id) || !is_identity(file_digest) || page < 1 || note.chars().count() > 4000 || pdf_region(&serde_json::json!({ "x": region.x, "y": region.y, "width": region.width, "height": region.height })).is_none() {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "documentId": document_id, "fileDigest": file_digest, "page": page, "kind": "figure", "quote": "", "note": note, "rects": [{ "x": region.x, "y": region.y, "width": region.width, "height": region.height }] })).ok()
}

pub(crate) fn highlight_request(document_id: &str, file_digest: &str, page: u32, quote: &str, regions: &[PdfRegion], note: &str) -> Option<Vec<u8>> {
    if !is_identity(document_id) || !is_identity(file_digest) || page < 1 || quote.is_empty() || quote.chars().count() > 4000 || note.chars().count() > 4000 || regions.is_empty() || regions.len() > 100 {
        return None;
    }
    let rects: Vec<Value> = regions.iter().map(|region| serde_json::json!({ "x": region.x, "y": region.y, "width": region.width, "height": region.height })).collect();
    serde_json::to_vec(&serde_json::json!({ "documentId": document_id, "fileDigest": file_digest, "page": page, "kind": "highlight", "quote": quote, "note": note, "rects": rects })).ok()
}

pub(crate) fn context_request(paper_id: &str, document_id: &str, file_digest: &str, page: u32, content: &str, regions: &[PdfRegion]) -> Option<Vec<u8>> {
    if !is_identity(paper_id) || !is_identity(document_id) || !is_identity(file_digest) || page < 1 || content.is_empty() || content.chars().count() > 4000 || regions.is_empty() || regions.len() > 100 {
        return None;
    }
    let rects: Vec<Value> = regions.iter().map(|region| serde_json::json!({ "x": region.x, "y": region.y, "width": region.width, "height": region.height })).collect();
    serde_json::to_vec(&serde_json::json!({ "content": content, "paperId": paper_id, "documentId": document_id, "fileDigest": file_digest, "page": page, "rects": rects })).ok()
}

pub(crate) fn page_context_request(paper_id: &str, document_id: &str, file_digest: &str, page: u32, content: &str, tex_preview_id: &str) -> Option<Vec<u8>> {
    if !is_identity(paper_id) || !is_identity(document_id) || !is_identity(file_digest) || page < 1 || content.trim().is_empty() || content.chars().count() > 1_000_000 || (!tex_preview_id.is_empty() && !is_identity(tex_preview_id)) {
        return None;
    }
    let mut body = serde_json::json!({ "content": content, "paperId": paper_id, "documentId": document_id, "fileDigest": file_digest, "page": page });
    if !tex_preview_id.is_empty() {
        body["texPreviewId"] = serde_json::Value::from(tex_preview_id);
    }
    serde_json::to_vec(&body).ok()
}

pub(crate) fn parse_context_id(bytes: &[u8]) -> Result<String, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid context".to_string())?;
    value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).map(str::to_string).ok_or_else(|| "Invalid context".to_string())
}

pub(crate) fn discuss_selection(paper_id: &str, context_id: &str) -> Option<Value> {
    (is_identity(paper_id) && is_identity(context_id)).then(|| serde_json::json!({ "paperIds": [paper_id], "fullText": true, "contextId": context_id }))
}

pub(crate) fn page_regions(value: Option<&Value>) -> Vec<PdfRegion> {
    value.and_then(Value::as_array).map(|items| items.iter().filter_map(pdf_region).take(100).collect()).unwrap_or_default()
}

pub(super) fn pdf_region(value: &Value) -> Option<PdfRegion> {
    let number = |key| value.get(key).and_then(Value::as_f64).filter(|number| number.is_finite());
    let x = number("x")?;
    let y = number("y")?;
    let width = number("width")?;
    let height = number("height")?;
    if x < 0.0 || y < 0.0 || width <= 0.0 || height <= 0.0 || x + width > 1.00001 || y + height > 1.00001 {
        return None;
    }
    Some(PdfRegion { x, y, width, height })
}

pub(super) fn pages_of(document: &Value) -> Vec<PdfPageText> {
    let mut pages: Vec<PdfPageText> = document
        .get("pages")
        .and_then(Value::as_array)
        .map(|pages| {
            pages
                .iter()
                .filter_map(|page| {
                    let number = page.get("number").and_then(Value::as_u64).and_then(|number| u32::try_from(number).ok()).filter(|number| *number >= 1)?;
                    let text = page.get("text").and_then(Value::as_str).unwrap_or("").to_string();
                    Some(PdfPageText { number, text })
                })
                .collect()
        })
        .unwrap_or_default();
    pages.sort_by_key(|page| page.number);
    pages.dedup_by_key(|page| page.number);
    pages
}

fn pdf_note(value: &Value, document_id: &str) -> Option<PdfNote> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let kind = value.get("kind").and_then(Value::as_str).filter(|kind| *kind == "highlight" || *kind == "figure")?;
    let bound = value.get("documentId").and_then(Value::as_str).unwrap_or("");
    if !bound.is_empty() && bound != document_id {
        return None;
    }
    let quote = value.get("quote").and_then(Value::as_str).unwrap_or("").trim().to_string();
    let note = value.get("note").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if quote.is_empty() && note.is_empty() && kind != "figure" {
        return None;
    }
    let created_at = value
        .get("createdAt")
        .and_then(Value::as_str)
        .filter(|text| text.len() <= 40 && !text.chars().any(|character| character.is_control() || character.is_whitespace()))
        .unwrap_or("")
        .to_string();
    let mut rects = Vec::new();
    if let Some(items) = value.get("rects").and_then(Value::as_array) {
        for rect in items.iter().take(100) {
            if let Some(region) = pdf_region(rect) {
                rects.push(region);
            }
        }
    }
    Some(PdfNote { id: id.to_string(), page, kind: kind.to_string(), quote, note, created_at, rects })
}

/// Rectangles of saved highlights and figures on one page. A rectangle outside the page is already dropped.
pub(crate) fn saved_page_marks(notes: &[PdfNote], page: u32) -> Vec<(bool, PdfRegion)> {
    notes.iter().filter(|note| note.page == page).flat_map(|note| note.rects.iter().map(|region| (note.kind == "figure", *region))).collect()
}

/// Rectangles of the annotation the reader just opened. Another page contributes none.
pub(crate) fn focused_note_rects(notes: &[PdfNote], page: u32, id: &str) -> Vec<PdfRegion> {
    notes.iter().find(|note| note.id == id && note.page == page).map(|note| note.rects.clone()).unwrap_or_default()
}
