use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlRevision {
    pub id: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlHeading {
    pub id: String,
    pub title: String,
    pub level: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlBlock {
    pub id: String,
    pub kind: String,
    pub content: String,
    pub next_start: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlOutline {
    pub headings: Vec<HtmlHeading>,
    pub next_start: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HtmlImageMime {
    Png,
    Jpeg,
    Webp,
    Gif,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlImage {
    pub id: String,
    pub url: String,
    pub mime: HtmlImageMime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlImageSet {
    pub partial: bool,
    pub assets: Vec<HtmlImage>,
}

pub(crate) fn html_document_path(document_id: &str) -> Option<String> {
    is_identity(document_id).then(|| format!("/api/paper-documents/{document_id}"))
}

pub(crate) fn html_images_path(document_id: &str) -> Option<String> {
    is_identity(document_id).then(|| format!("/api/paper-documents/{document_id}/images"))
}

pub(crate) fn html_image_path(document_id: &str, image_id: &str) -> Option<String> {
    (is_identity(document_id) && is_identity(image_id)).then(|| format!("/api/paper-documents/{document_id}/images/{image_id}"))
}

pub(crate) fn parse_html_images(bytes: &[u8]) -> Result<HtmlImageSet, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid document".to_string())?;
    let status = value.get("status").and_then(Value::as_str).unwrap_or("");
    let mut assets = Vec::new();
    if let Some(items) = value.get("assets").and_then(Value::as_array) {
        for item in items.iter().take(32) {
            let Some(id) = item.get("digest").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
            let Some(mime) = html_image_mime(item.get("mime").and_then(Value::as_str).unwrap_or("")) else { continue };
            let too_large = item.get("bytes").and_then(Value::as_u64).is_some_and(|size| size > 2 * 1024 * 1024);
            if too_large || assets.iter().any(|saved: &HtmlImage| saved.id == id) { continue; }
            assets.push(HtmlImage { id: id.to_string(), url: https_url(item.get("url")), mime });
        }
    }
    Ok(HtmlImageSet { partial: status == "partial", assets })
}

pub(crate) fn parse_html_image(mime: HtmlImageMime, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let fits = (8..=2 * 1024 * 1024).contains(&bytes.len());
    let matched = match mime {
        HtmlImageMime::Png => bytes.len() >= 8 && &bytes[..8] == b"\x89PNG\r\n\x1a\n",
        HtmlImageMime::Jpeg => bytes.len() >= 3 && &bytes[..3] == b"\xff\xd8\xff",
        HtmlImageMime::Gif => bytes.len() >= 6 && (&bytes[..6] == b"GIF87a" || &bytes[..6] == b"GIF89a"),
        HtmlImageMime::Webp => bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
    };
    if fits && matched { Ok(bytes.to_vec()) } else { Err("Invalid image".to_string()) }
}

fn html_image_mime(value: &str) -> Option<HtmlImageMime> {
    match value {
        "image/png" => Some(HtmlImageMime::Png),
        "image/jpeg" => Some(HtmlImageMime::Jpeg),
        "image/webp" => Some(HtmlImageMime::Webp),
        "image/gif" => Some(HtmlImageMime::Gif),
        _ => None,
    }
}

pub(crate) fn html_list_request(paper_id: &str) -> Option<Vec<u8>> {
    is_identity(paper_id).then(|| serde_json::to_vec(&serde_json::json!({ "operation": "list", "paperId": paper_id })).unwrap_or_default())
}

pub(crate) fn html_outline_request(document_id: &str, start: u32) -> Option<Vec<u8>> {
    is_identity(document_id).then(|| serde_json::to_vec(&serde_json::json!({ "operation": "outline", "documentId": document_id, "start": start })).unwrap_or_default()).filter(|body| !body.is_empty())
}

pub(crate) fn html_read_request(document_id: &str, block_id: &str, start: u32) -> Option<Vec<u8>> {
    if !is_identity(document_id) || !block_identity(block_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "operation": "read", "documentId": document_id, "blockId": block_id, "start": start })).ok()
}

pub(crate) fn parse_html_revisions(bytes: &[u8]) -> Result<Vec<HtmlRevision>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid document".to_string())?;
    Ok(value
        .get("revisions")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(html_revision).take(5).collect())
        .unwrap_or_default())
}

pub(crate) fn parse_html_outline(bytes: &[u8]) -> Result<HtmlOutline, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid document".to_string())?;
    let headings = value.get("items").and_then(Value::as_array).map(|items| items.iter().filter_map(html_heading).take(64).collect()).unwrap_or_default();
    Ok(HtmlOutline { headings, next_start: value.get("nextStart").and_then(Value::as_u64).and_then(|start| u32::try_from(start).ok()).filter(|start| *start > 0) })
}

pub(crate) fn parse_html_block(bytes: &[u8]) -> Result<HtmlBlock, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid document".to_string())?;
    let id = value.get("blockId").and_then(Value::as_str).filter(|id| block_identity(id)).ok_or_else(|| "Invalid document".to_string())?;
    let kind = value.get("kind").and_then(Value::as_str).filter(|kind| !kind.is_empty() && kind.len() <= 32 && kind.chars().all(|character| character.is_ascii_alphanumeric() || character == '_')).unwrap_or("");
    let content = value.get("content").and_then(Value::as_str).unwrap_or("");
    Ok(HtmlBlock {
        id: id.to_string(),
        kind: kind.to_string(),
        content: content.chars().take(4800).collect(),
        next_start: value.get("nextStart").and_then(Value::as_u64).and_then(|start| u32::try_from(start).ok()),
    })
}

fn html_revision(value: &Value) -> Option<HtmlRevision> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    Some(HtmlRevision { id: id.to_string(), url: https_url(value.get("source").and_then(|source| source.get("url"))) })
}

fn html_heading(value: &Value) -> Option<HtmlHeading> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| block_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).map(str::trim).filter(|title| !title.is_empty())?;
    let level = value.get("level").and_then(Value::as_u64).and_then(|level| u8::try_from(level).ok()).filter(|level| (1..=6).contains(level)).unwrap_or(1);
    Some(HtmlHeading { id: id.to_string(), title: title.chars().take(400).collect(), level })
}

pub(crate) fn block_identity(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && !id.chars().any(|character| character.is_whitespace() || character.is_control())
}
