use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TexSourceEntry {
    pub id: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TexOverview {
    pub entries: Vec<TexSourceEntry>,
    pub available: bool,
    pub engine: bool,
    pub bundle_id: String,
    pub resource_id: String,
    pub entry_id: String,
    pub navigable: bool,
    pub navigation_ready: bool,
    pub source_map: bool,
    pub warnings: bool,
    pub preview: Option<PdfText>,
    pub preview_entry: String,
    pub preview_entry_id: String,
    pub preview_archive: String,
    pub preview_engine: String,
    pub preview_log: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TexJobStatus {
    Running,
    Complete,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TexFailure {
    Timeout,
    BiberMissing,
    BiberVersion,
    Compiler,
}

impl TexFailure {
    pub(crate) fn key(self) -> Option<&'static str> {
        match self {
            Self::Timeout => Some("paper.tex.timeout"),
            Self::BiberMissing => Some("paper.tex.biber"),
            Self::BiberVersion => Some("paper.tex.biber_version"),
            Self::Compiler => None,
        }
    }

    fn parse(code: &str) -> Self {
        match code {
            "timeout" => Self::Timeout,
            "biber_unavailable" => Self::BiberMissing,
            "biber_version" => Self::BiberVersion,
            _ => Self::Compiler,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TexJob {
    pub id: String,
    pub status: TexJobStatus,
    pub error: String,
    pub failure: TexFailure,
    pub diagnostics: String,
    pub preview: Option<PdfText>,
    pub preview_entry: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TexLocation {
    pub member_id: String,
    pub path: String,
    pub line: u32,
    pub page: u32,
    pub rects: Vec<PdfRegion>,
}

pub(crate) fn parse_tex(bytes: &[u8]) -> Result<TexOverview, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid TeX source".to_string())?;
    let mut entries = Vec::new();
    let mut available = false;
    let mut preview = None;
    let mut preview_entry = String::new();
    let mut preview_entry_id = String::new();
    let mut bundle_id = String::new();
    let mut resource_id = String::new();
    let mut entry_id = String::new();
    let mut mapped = false;
    let mut warnings = false;
    let mut preview_archive = String::new();
    let mut preview_engine = String::new();
    let mut preview_log = String::new();
    for source in value.get("sources").and_then(Value::as_array).into_iter().flatten() {
        let source_available = source.get("available").and_then(Value::as_bool).unwrap_or(false);
        available |= source_available;
        if source_available && bundle_id.is_empty() {
            if let (Some(bundle), Some(resource)) = (
                source.get("bundleId").and_then(Value::as_str).filter(|id| is_identity(id)),
                source.get("resourceId").and_then(Value::as_str).filter(|id| is_identity(id)),
            ) {
                bundle_id = bundle.to_string();
                resource_id = resource.to_string();
                entry_id = source
                    .get("entries")
                    .and_then(Value::as_array)
                    .and_then(|items| items.iter().find_map(|entry| entry.get("id").and_then(Value::as_str).filter(|id| is_identity(id))))
                    .unwrap_or("")
                    .to_string();
            }
        }
        if let Some(paths) = source.get("entries").and_then(Value::as_array) {
            for entry in paths {
                if entries.len() >= 12 { break; }
                let Some(path) = entry.get("path").and_then(Value::as_str).map(str::trim).filter(|path| !path.is_empty() && path.chars().count() <= 200) else { continue; };
                let id = entry.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                entries.push(TexSourceEntry { id, path: path.to_string() });
            }
        }
        if preview.is_none() {
            if let Some(item) = source.get("previews").and_then(Value::as_array).and_then(|items| items.first()) {
                if let Some(document) = item.get("document") {
                    let pages = pages_of(document);
                    if !pages.is_empty() {
                        preview_entry = item.get("entryPath").and_then(Value::as_str).unwrap_or("").to_string();
                        preview_entry_id = item.get("entryId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                        let id = item.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                        let document_id = document.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                        let file_digest = document.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                        mapped = item.get("sourceMapDigest").and_then(Value::as_str).is_some_and(|digest| !digest.is_empty()) && is_identity(&id);
                        let log = item.get("diagnostics").and_then(Value::as_str).unwrap_or("");
                        warnings = log.contains("warning:");
                        preview_log = tex_log_tail(log);
                        preview_archive = item.get("archiveDigest").and_then(Value::as_str).filter(|digest| is_identity(digest)).unwrap_or("").to_string();
                        preview_engine = item.get("engine").and_then(Value::as_str).map(str::trim).filter(|engine| !engine.is_empty() && engine.chars().count() <= 40 && !engine.chars().any(char::is_control)).unwrap_or("").to_string();
                        preview = Some(PdfText { id, document_id, file_digest, source_url: String::new(), original_url: String::new(), pages, notes: Vec::new() });
                    }
                }
            }
        }
    }
    let engine = value.get("engineAvailable").and_then(Value::as_bool).unwrap_or(false);
    let navigation_ready = value.get("sourceNavigationAvailable").and_then(Value::as_bool).unwrap_or(false);
    let navigable = mapped && navigation_ready;
    Ok(TexOverview { entries, available, engine, bundle_id, resource_id, entry_id, navigable, navigation_ready, source_map: mapped, warnings, preview, preview_entry, preview_entry_id, preview_archive, preview_engine, preview_log })
}

/// A saved preview can outlive the source archive. The archive can be fetched again.
pub(crate) fn tex_source_missing(tex: &TexOverview) -> bool {
    !tex.available && tex.preview.is_some()
}

/// A downloaded archive can be read from the open paper. The bundle screen is a different place.
pub(crate) fn tex_can_browse(tex: &TexOverview) -> bool {
    tex.available && is_identity(&tex.bundle_id) && is_identity(&tex.resource_id)
}

/// A navigable preview has no compile button of its own. A failed compile still retries that file.
pub(crate) fn tex_retry(tex: &TexOverview) -> Option<&str> {
    if !tex.engine || tex.preview.is_none() || !tex.source_map {
        return None;
    }
    let entry = if is_identity(&tex.preview_entry_id) { tex.preview_entry_id.as_str() } else { tex.entry_id.as_str() };
    is_identity(entry).then_some(entry)
}

pub(crate) fn tex_entry_path<'a>(entries: &'a [TexSourceEntry], entry_id: &str) -> Option<&'a str> {
    entries.iter().find(|entry| entry.id == entry_id).map(|entry| entry.path.as_str()).filter(|path| !path.is_empty())
}

/// One saved main file with a compiler and no preview is ready to compile.
pub(crate) fn tex_autostart(tex: &TexOverview) -> Option<&str> {
    if !tex.engine || !tex.available || tex.preview.is_some() || tex.entries.len() != 1 {
        return None;
    }
    let entry = &tex.entries[0];
    is_identity(&entry.id).then_some(entry.id.as_str())
}

fn tex_log_tail(log: &str) -> String {
    let count = log.chars().count();
    if count <= 4000 { log.to_string() } else { log.chars().skip(count - 4000).collect() }
}

/// A failed source jump can be dismissed. The located line stays.
pub(crate) fn dismisses_tex_navigation(failed: bool) -> bool {
    failed
}

pub(crate) fn tex_locate_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/tex-previews/{id}/locate"))
}

pub(crate) fn tex_point_request(page: u32, x: f64, y: f64) -> Option<Vec<u8>> {
    if page < 1 || !x.is_finite() || !y.is_finite() || !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "page": page, "x": x, "y": y })).ok()
}

pub(crate) fn tex_line_request(member_id: &str, line: u32) -> Option<Vec<u8>> {
    (is_identity(member_id) && line >= 1).then(|| serde_json::to_vec(&serde_json::json!({ "memberId": member_id, "line": line })).unwrap_or_default()).filter(|body| !body.is_empty())
}

pub(crate) fn parse_tex_location(bytes: &[u8]) -> Result<TexLocation, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid TeX location".to_string())?;
    let member_id = value.get("memberId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid TeX location".to_string())?;
    let line = value.get("line").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= 1).ok_or_else(|| "Invalid TeX location".to_string())?;
    let path = value.get("memberPath").and_then(Value::as_str).unwrap_or("").to_string();
    let anchor = value.get("anchor");
    let page = anchor.and_then(|anchor| anchor.get("page")).and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1).unwrap_or(0);
    let rects = page_regions(anchor.and_then(|anchor| anchor.get("rects")));
    Ok(TexLocation { member_id: member_id.to_string(), path, line, page, rects })
}

pub(crate) fn tex_compile_request(bundle_id: &str, resource_id: &str, entry_id: &str) -> Option<Vec<u8>> {
    if !is_identity(bundle_id) || !is_identity(resource_id) || !is_identity(entry_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "bundleId": bundle_id, "resourceId": resource_id, "entryId": entry_id })).ok()
}

pub(crate) fn tex_job_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/tex-compilations/{id}"))
}

pub(crate) fn parse_tex_job(bytes: &[u8]) -> Result<TexJob, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid TeX compilation".to_string())?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid TeX compilation".to_string())?;
    let status = match value.get("status").and_then(Value::as_str) {
        Some("running") => TexJobStatus::Running,
        Some("complete") => TexJobStatus::Complete,
        Some("failed") => TexJobStatus::Failed,
        _ => return Err("Invalid TeX compilation".to_string()),
    };
    let preview = value.get("preview").and_then(|preview| {
        let pages = pages_of(preview.get("document")?);
        if pages.is_empty() { return None; }
        Some(PdfText {
            id: preview.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
            document_id: preview.get("document").and_then(|document| document.get("id")).and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
            file_digest: preview.get("document").and_then(|document| document.get("fileDigest")).and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
            source_url: String::new(),
            original_url: String::new(),
            pages,
            notes: Vec::new(),
        })
    });
    let preview_entry = value.get("preview").and_then(|preview| preview.get("entryPath")).and_then(Value::as_str).unwrap_or("").to_string();
    let error = value.get("error").and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty()).map(|text| text.chars().take(500).collect()).unwrap_or_default();
    let failure = TexFailure::parse(value.get("errorCode").and_then(Value::as_str).unwrap_or(""));
    let diagnostics = tex_log_tail(value.get("diagnostics").and_then(Value::as_str).unwrap_or(""));
    Ok(TexJob { id: id.to_string(), status, error, failure, diagnostics, preview, preview_entry })
}
