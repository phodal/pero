use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SourceFileKind {
    Tex,
    Text,
    Image,
    Binary,
    UnknownEncoding,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceFile {
    pub id: String,
    pub path: String,
    pub kind: SourceFileKind,
    pub digest: String,
    pub preview_digest: String,
    pub size: Option<u64>,
    pub original_width: Option<u32>,
    pub original_height: Option<u32>,
    pub preview_width: Option<u32>,
    pub preview_height: Option<u32>,
    pub line_count: Option<u32>,
    pub preview: bool,
    pub warning: String,
    pub structures: Vec<SourceStructure>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceListing {
    pub files: Vec<SourceFile>,
    pub limitations: Vec<String>,
    pub archive: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceStructure {
    pub kind: String,
    pub name: String,
    pub caption: String,
    pub reference: String,
    pub context: String,
    pub start_line: u32,
    pub end_line: u32,
    pub start: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourcePage {
    pub member_id: String,
    pub path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub total_lines: u32,
    pub content: String,
    pub start: Option<u32>,
    pub next_line: Option<u32>,
    pub next_start: Option<u32>,
    pub notice: SourceNotice,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceMatch {
    pub path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub caption: String,
    pub paper_id: String,
    pub document_id: String,
    pub file_digest: String,
    pub archive_digest: String,
    pub member_digest: String,
    pub page: u32,
    pub start: usize,
    pub end: usize,
    pub quote: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceComparison {
    pub matched: bool,
    pub reason: String,
    pub matches: Vec<SourceMatch>,
    pub notice: SourceNotice,
}

pub(crate) fn source_list_request(bundle_id: &str, resource_id: &str) -> Option<Vec<u8>> {
    if !is_identity(bundle_id) || !is_identity(resource_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "operation": "list", "bundleId": bundle_id, "resourceId": resource_id })).ok()
}

pub(crate) fn source_image_request(bundle_id: &str, resource_id: &str, member_id: &str) -> Option<Vec<u8>> {
    if !is_identity(bundle_id) || !is_identity(resource_id) || !is_identity(member_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "operation": "image", "bundleId": bundle_id, "resourceId": resource_id, "memberId": member_id })).ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceNotice {
    pub warning: String,
    pub recorded: bool,
}

pub(crate) fn source_notice(value: &Value) -> SourceNotice {
    let warning = value.get("observationWarning").and_then(Value::as_str).map(|text| text.trim().chars().filter(|character| !character.is_control()).take(400).collect::<String>()).unwrap_or_default();
    SourceNotice { warning: warning.trim().to_string(), recorded: value.get("observationId").and_then(Value::as_str).is_some_and(is_research_id) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourcePreview {
    pub bytes: Vec<u8>,
    pub notice: SourceNotice,
}

pub(crate) fn parse_source_image(bytes: &[u8]) -> Result<SourcePreview, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid source".to_string())?;
    if value.get("type").and_then(Value::as_str) != Some("source_image") || value.get("mimeType").and_then(Value::as_str) != Some("image/png") {
        return Err("Invalid source".to_string());
    }
    let encoded = value.get("data").and_then(Value::as_str).ok_or_else(|| "Invalid source".to_string())?;
    let png = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded).map_err(|_| "Invalid source".to_string())?;
    if png.len() < 8 || png.len() > 4 * 1024 * 1024 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("Invalid source".to_string());
    }
    Ok(SourcePreview { bytes: png, notice: source_notice(&value) })
}

pub(crate) fn source_read_request(bundle_id: &str, resource_id: &str, member_id: &str, start_line: u32, end_line: Option<u32>) -> Option<Vec<u8>> {
    if !is_identity(bundle_id) || !is_identity(resource_id) || !is_identity(member_id) || start_line == 0 {
        return None;
    }
    let mut body = serde_json::json!({ "operation": "read", "bundleId": bundle_id, "resourceId": resource_id, "memberId": member_id, "startLine": start_line });
    if let Some(end) = end_line.filter(|end| *end >= start_line) {
        body["endLine"] = serde_json::json!(end);
    }
    serde_json::to_vec(&body).ok()
}

pub(crate) fn source_offset_request(bundle_id: &str, resource_id: &str, member_id: &str, start: u32, end: Option<u32>) -> Option<Vec<u8>> {
    if !is_identity(bundle_id) || !is_identity(resource_id) || !is_identity(member_id) {
        return None;
    }
    let mut body = serde_json::json!({ "operation": "read", "bundleId": bundle_id, "resourceId": resource_id, "memberId": member_id, "start": start });
    if let Some(end) = end.filter(|end| *end > start) {
        body["end"] = serde_json::json!(end);
    }
    serde_json::to_vec(&body).ok()
}

pub(crate) fn source_compare_request(bundle_id: &str, resource_id: &str, pdf_id: &str) -> Option<Vec<u8>> {
    if !is_identity(bundle_id) || !is_identity(resource_id) || !is_identity(pdf_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "operation": "compare", "bundleId": bundle_id, "resourceId": resource_id, "pdfResourceId": pdf_id })).ok()
}

pub(crate) fn parse_source_comparison(bytes: &[u8]) -> Result<SourceComparison, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid comparison".to_string())?;
    let matched = match value.get("status").and_then(Value::as_str) {
        Some("matched") => true,
        Some("unresolved") => false,
        _ => return Err("Invalid comparison".to_string()),
    };
    let reason = value.get("reason").and_then(Value::as_str).map(str::trim).unwrap_or("");
    let matches = value
        .get("matches")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(source_match).take(64).collect())
        .unwrap_or_default();
    Ok(SourceComparison { matched, reason: reason.chars().take(400).collect(), matches, notice: source_notice(&value) })
}

fn source_match(value: &Value) -> Option<SourceMatch> {
    let source = value.get("source")?;
    let pdf = value.get("pdf")?;
    let path = source_path(source.get("memberPath"))?;
    let start_line = source.get("startLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line > 0)?;
    let end_line = source.get("endLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= start_line)?;
    let page = pdf.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page > 0)?;
    let caption = source.get("caption").and_then(Value::as_str).map(str::trim).unwrap_or("");
    let quote = pdf.get("quote").and_then(Value::as_str).map(str::trim).unwrap_or("");
    let start = pdf.get("start").and_then(Value::as_u64).and_then(|start| usize::try_from(start).ok()).unwrap_or(0);
    let end = pdf.get("end").and_then(Value::as_u64).and_then(|end| usize::try_from(end).ok()).filter(|end| *end > start).unwrap_or(0);
    Some(SourceMatch {
        path,
        start_line,
        end_line,
        caption: caption.chars().take(200).collect(),
        paper_id: pdf.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        document_id: pdf.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        file_digest: pdf.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        archive_digest: source.get("archiveDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        member_digest: source.get("memberDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        page,
        start,
        end,
        quote: quote.chars().take(400).collect(),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedPdf {
    pub paper_id: String,
    pub document_id: String,
    pub file_digest: String,
}

/// The PDF that is still on disk. `None` means that exact file is not available.
pub(crate) fn saved_pdf_version(bytes: &[u8]) -> Result<Option<SavedPdf>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid download".to_string())?;
    if value.get("localAvailable").and_then(Value::as_bool) != Some(true) {
        return Ok(None);
    }
    let Some(receipt) = value.get("receipt") else { return Ok(None) };
    let paper_id = receipt.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("");
    let document_id = receipt.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("");
    let file_digest = receipt.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("");
    if paper_id.is_empty() || document_id.is_empty() || file_digest.is_empty() {
        return Ok(None);
    }
    Ok(Some(SavedPdf { paper_id: paper_id.to_string(), document_id: document_id.to_string(), file_digest: file_digest.to_string() }))
}

pub(crate) fn parse_source_files(bytes: &[u8]) -> Result<SourceListing, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid source".to_string())?;
    let files = value.get("members").and_then(Value::as_array).map(|items| items.iter().filter_map(source_file).collect()).unwrap_or_default();
    let limitations = value.get("limitations").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| source_sentence(item, 400)).take(8).collect()).unwrap_or_default();
    let archive = value.get("receipt").and_then(|receipt| receipt.get("archiveDigest")).and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    Ok(SourceListing { files, limitations, archive })
}

pub(crate) fn source_mark(member_id: &str, line: u32) -> Option<(String, u32)> {
    (is_identity(member_id) && line >= 1).then(|| (member_id.to_string(), line))
}

pub(crate) fn source_line_marked(member_id: &str, line: u32, mark: Option<(&str, u32)>) -> bool {
    mark.is_some_and(|(focus, focus_line)| focus == member_id && focus_line == line)
}

pub(crate) fn source_window_lines(content: &str, start: u32) -> Vec<(u32, String)> {
    if start == 0 || content.is_empty() {
        return Vec::new();
    }
    let mut parts: Vec<&str> = content.split('\n').map(|line| line.trim_end_matches('\r')).collect();
    if parts.last().is_some_and(|line| line.is_empty()) {
        parts.pop();
    }
    parts.into_iter().enumerate().filter_map(|(index, line)| {
        let number = start.checked_add(u32::try_from(index).ok()?)?;
        Some((number, line.to_string()))
    }).collect()
}

pub(crate) fn source_pixel_size(width: Option<u32>, height: Option<u32>) -> Option<String> {
    match (width, height) {
        (Some(width), Some(height)) if width > 0 && height > 0 => Some(format!("{width} × {height} px")),
        _ => None,
    }
}

pub(crate) fn source_file_trailing(kind: &str, size: Option<u64>, lines: Option<u32>, line_label: &str) -> String {
    let mut text = kind.to_string();
    if let Some(size) = size {
        text.push_str(" · ");
        text.push_str(&asset_size(size));
    }
    if let Some(count) = lines {
        text.push_str(" · ");
        text.push_str(&line_label.replacen("{n}", &count.to_string(), 1));
    }
    text
}

pub(crate) fn parse_source_page(bytes: &[u8]) -> Result<SourcePage, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid source".to_string())?;
    let member_id = value.get("memberId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid source".to_string())?;
    let path = source_path(value.get("memberPath")).ok_or_else(|| "Invalid source".to_string())?;
    let start_line = value.get("startLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line > 0).ok_or_else(|| "Invalid source".to_string())?;
    let mut end_line = value.get("endLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= start_line).ok_or_else(|| "Invalid source".to_string())?;
    let total_lines = value.get("totalLines").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= end_line).ok_or_else(|| "Invalid source".to_string())?;
    let mut next_line = value.get("nextLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line > end_line);
    let start = value.get("start").and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok());
    let mut next_start = value.get("nextStart").and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok()).filter(|next| start.is_some_and(|start| *next > start));
    let mut content = value.get("content").and_then(Value::as_str).unwrap_or("");
    // Offset windows may include more short lines than the native preview can
    // comfortably render. Continue from the first hidden scalar, not the
    // server's full-window cursor, so no original lines are skipped.
    const MAX_RENDERED_LINES: u32 = 80;
    if let Some((byte, next, last)) = start.and_then(|offset| {
        let (byte, _) = content.match_indices('\n').nth(MAX_RENDERED_LINES as usize - 1)?;
        let byte = byte + 1;
        if byte == content.len() { return None; }
        let last = start_line.checked_add(MAX_RENDERED_LINES - 1)?;
        let next = offset.checked_add(u32::try_from(content[..byte].chars().count()).ok()?)?;
        Some((byte, next, last))
    }) {
        content = &content[..byte];
        end_line = last;
        next_line = last.checked_add(1);
        next_start = Some(next);
    }
    Ok(SourcePage {
        member_id: member_id.to_string(),
        path,
        start_line,
        end_line,
        total_lines,
        content: content.chars().take(6000).collect(),
        start,
        next_line,
        next_start,
        notice: source_notice(&value),
    })
}

pub(crate) fn source_file_kind_key(kind: SourceFileKind) -> &'static str {
    match kind {
        SourceFileKind::Tex => "paper.texfile.tex",
        SourceFileKind::Text => "paper.texfile.text",
        SourceFileKind::Image => "paper.texfile.image",
        SourceFileKind::Binary => "paper.texfile.binary",
        SourceFileKind::UnknownEncoding => "paper.texfile.unknown",
    }
}

pub(crate) fn source_file_readable(file: &SourceFile) -> bool {
    matches!(file.kind, SourceFileKind::Tex | SourceFileKind::Text)
}

pub(crate) fn source_file_blocked(file: &SourceFile) -> Option<&'static str> {
    match file.kind {
        SourceFileKind::UnknownEncoding => Some("paper.texfile.encoding"),
        SourceFileKind::Binary => Some("paper.texfile.no_preview"),
        SourceFileKind::Image if !file.preview => Some("paper.texfile.no_preview"),
        SourceFileKind::Tex | SourceFileKind::Text | SourceFileKind::Image => None,
    }
}

fn source_preview(value: &Value) -> bool {
    let Some(url) = value.get("previewUrl").and_then(Value::as_str) else { return false };
    let mut parts = url.split('/');
    parts.next() == Some("")
        && parts.next() == Some("api")
        && parts.next() == Some("research")
        && parts.next() == Some("source-image")
        && parts.next().is_some_and(is_identity)
        && parts.next().is_some_and(is_identity)
        && parts.next().is_none()
}

fn source_file(value: &Value) -> Option<SourceFile> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let path = source_path(value.get("path"))?;
    let kind = match value.get("kind").and_then(Value::as_str)? {
        "tex" => SourceFileKind::Tex,
        "text" => SourceFileKind::Text,
        "image" => SourceFileKind::Image,
        "binary" => SourceFileKind::Binary,
        "unknown_encoding" => SourceFileKind::UnknownEncoding,
        _ => return None,
    };
    Some(SourceFile {
        id: id.to_string(),
        path,
        kind,
        digest: value.get("sha256").and_then(Value::as_str).filter(|digest| is_identity(digest)).unwrap_or("").to_string(),
        preview_digest: value.get("previewSha256").and_then(Value::as_str).filter(|digest| is_identity(digest)).unwrap_or("").to_string(),
        size: value.get("size").and_then(Value::as_u64),
        original_width: source_pixels(value, "originalWidth"),
        original_height: source_pixels(value, "originalHeight"),
        preview_width: source_pixels(value, "previewWidth").or_else(|| source_pixels(value, "width")),
        preview_height: source_pixels(value, "previewHeight").or_else(|| source_pixels(value, "height")),
        line_count: value.get("lineCount").and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).filter(|count| *count > 0),
        preview: source_preview(value),
        warning: value.get("warning").and_then(|item| source_sentence(item, 240)).unwrap_or_default(),
        structures: value.get("structures").and_then(Value::as_array).map(|items| items.iter().filter_map(source_structure).take(24).collect()).unwrap_or_default(),
    })
}

fn source_pixels(value: &Value, key: &str) -> Option<u32> {
    value.get(key).and_then(Value::as_u64).and_then(|pixels| u32::try_from(pixels).ok()).filter(|pixels| *pixels > 0)
}

fn source_sentence(value: &Value, limit: usize) -> Option<String> {
    let text = value.as_str().map(str::trim).filter(|text| !text.is_empty() && text.chars().count() <= limit && !text.chars().any(char::is_control))?;
    Some(text.to_string())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SourceStructureNote {
    Caption(String),
    Reference(String),
    Context(String),
}

pub(crate) fn source_structure_notes(structure: &SourceStructure) -> (String, Vec<SourceStructureNote>) {
    let named = structure.name.as_str();
    let name = if named.is_empty() || named == structure.kind || named.strip_suffix('*') == Some(structure.kind.as_str()) { "" } else { named };
    let title = if name.is_empty() { structure.kind.clone() } else { format!("{}: {name}", structure.kind) };
    let mut notes = Vec::new();
    if !structure.caption.is_empty() {
        notes.push(SourceStructureNote::Caption(structure.caption.clone()));
    }
    if !structure.reference.is_empty() {
        notes.push(SourceStructureNote::Reference(structure.reference.clone()));
    }
    if !structure.context.is_empty() {
        notes.push(SourceStructureNote::Context(structure.context.clone()));
    }
    (title, notes)
}

fn source_structure(value: &Value) -> Option<SourceStructure> {
    let kind = value.get("kind").and_then(Value::as_str).filter(|kind| !kind.is_empty() && kind.len() <= 32 && kind.chars().all(|character| character.is_ascii_alphanumeric() || character == '_'))?;
    let start_line = value.get("startLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line > 0)?;
    let end_line = value.get("endLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= start_line)?;
    let start = value.get("start").and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok());
    let clip = |key, limit| value.get(key).and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty()).map(|text| text.chars().take(limit).collect()).unwrap_or_default();
    Some(SourceStructure { kind: kind.to_string(), name: clip("name", 200), caption: clip("caption", 200), reference: clip("reference", 500), context: clip("context", 300), start_line, end_line, start })
}
