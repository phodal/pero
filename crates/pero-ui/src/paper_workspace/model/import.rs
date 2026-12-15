use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ContentKind {
    Abstract,
    Report,
    FullText,
}

impl ContentKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Abstract => "abstract",
            Self::Report => "report",
            Self::FullText => "full-text",
        }
    }

    #[cfg_attr(not(feature = "native"), allow(dead_code))]
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Abstract => "paper.content.abstract",
            Self::Report => "paper.content.report",
            Self::FullText => "paper.content.full_text",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SnapshotFile {
    pub title: String,
    pub content: String,
}

/// A chosen text or Markdown file fills the snapshot. The name supplies a title only when the field is still empty.
pub(crate) fn snapshot_file(name: &str, bytes: &[u8]) -> Result<SnapshotFile, &'static str> {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name).trim();
    let lower = name.to_ascii_lowercase();
    let allowed = lower.ends_with(".txt") || lower.ends_with(".md") || lower.ends_with(".markdown");
    if name.is_empty() || !allowed || bytes.len() > 500_000 {
        return Err("paper.import.file_invalid");
    }
    let content = std::str::from_utf8(bytes).map_err(|_| "paper.import.file_invalid")?;
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let title = name.rfind('.').map(|index| name[..index].to_string()).unwrap_or_else(|| name.to_string());
    Ok(SnapshotFile { title, content: content.to_string() })
}

pub(crate) fn import_request(title: &str, url: &str, content: &str, kind: ContentKind) -> Result<Vec<u8>, &'static str> {
    let title = title.trim();
    let url = url.trim();
    let content = content.trim();
    if title.is_empty() || url.is_empty() || content.is_empty() {
        return Err("paper.import.required");
    }
    if title.chars().count() > 1000 || url.chars().count() > 2000 || content.chars().count() > 65536 {
        return Err("paper.import.too_long");
    }
    if !url.starts_with("https://") || url.chars().any(char::is_whitespace) {
        return Err("paper.import.url_https");
    }
    serde_json::to_vec(&serde_json::json!({
        "title": title,
        "url": url,
        "content": content,
        "contentKind": kind.as_str(),
        "authors": []
    }))
    .map_err(|_| "paper.import.required")
}

pub(crate) const PDF_IMPORT_LIMIT: usize = 16 * 1024 * 1024;

pub(crate) fn pdf_import_path(filename: &str) -> Result<String, &'static str> {
    let name = filename.trim();
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.chars().count() > 1000
        || name.chars().any(|character| character.is_control() || character == '/' || character == '\\')
    {
        return Err("paper.import.pdf_name");
    }
    Ok(format!("/api/pdf/import?filename={}", query_component(name)))
}

pub(crate) fn accept_pdf(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.is_empty() || bytes.len() > PDF_IMPORT_LIMIT || !bytes.starts_with(b"%PDF-") {
        return Err("paper.import.pdf_file");
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ImportStatus {
    Inspecting,
    Ready,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LinkErrorAction {
    Inspect,
    ResumeStatus,
    None,
}

/// A failed status poll resumes the same inspection. No draft starts one. A finished draft keeps its own action.
pub(crate) fn link_error_action(status: Option<ImportStatus>) -> LinkErrorAction {
    match status {
        None => LinkErrorAction::Inspect,
        Some(ImportStatus::Inspecting) => LinkErrorAction::ResumeStatus,
        Some(ImportStatus::Ready | ImportStatus::Failed | ImportStatus::Cancelled) => LinkErrorAction::None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImportAsset {
    pub id: String,
    pub filename: String,
    pub size: Option<u64>,
    pub license: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImportResource {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub kind_key: &'static str,
    pub url: String,
    pub revision: String,
    pub work: String,
    pub html: bool,
    pub source_download: bool,
    pub assets: Vec<ImportAsset>,
    pub fact: ResourceFact,
}

#[derive(Default)]
pub(crate) struct ImportChoices {
    pub selected: Vec<String>,
    pub pdfs: Vec<String>,
    pub sources: Vec<String>,
    pub html: Vec<String>,
    pub files: Vec<String>,
    pub confirmed: bool,
}

impl ImportChoices {
    pub(crate) fn reconcile(&mut self, previous: &[ImportResource], resources: &[ImportResource]) {
        if previous == resources {
            return;
        }

        self.selected.retain(|id| resources.iter().any(|resource| &resource.id == id));
        let selected = &self.selected;
        let allowed = |resource: &ImportResource| selected.contains(&resource.id);
        self.pdfs.retain(|id| resources.iter().any(|resource| &resource.id == id && allowed(resource) && resource.kind == "pdf_candidate"));
        self.sources.retain(|id| resources.iter().any(|resource| &resource.id == id && allowed(resource) && resource.source_download));
        self.html.retain(|id| resources.iter().any(|resource| &resource.id == id && allowed(resource) && resource.html));
        self.files.retain(|id| resources.iter().any(|resource| allowed(resource) && resource.assets.iter().any(|asset| &asset.id == id)));
        self.confirmed = false;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedInspection {
    pub id: String,
    pub seed_url: String,
    pub status: ImportStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImportDraftView {
    pub id: String,
    pub seed_url: String,
    pub status: ImportStatus,
    pub error: String,
    pub warnings: Vec<String>,
    pub resources: Vec<ImportResource>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AddPapersForm {
    Find,
    Pdf,
    Snapshot,
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AddPapersField {
    Search,
    Title,
    Link,
}

/// Opening Add papers focuses the first text field on the visible form. A PDF file picker has none.
pub(crate) fn opened_add_papers_field(form: AddPapersForm) -> Option<AddPapersField> {
    match form {
        AddPapersForm::Find => Some(AddPapersField::Search),
        AddPapersForm::Snapshot => Some(AddPapersField::Title),
        AddPapersForm::Link => Some(AddPapersField::Link),
        AddPapersForm::Pdf => None,
    }
}

/// The research URL stays readable while a draft is open, an inspection is running, or a save is in progress.
pub(crate) fn research_url_locked(draft: bool, busy: bool, saving: bool) -> bool {
    draft || busy || saving
}

pub(crate) fn research_inspect_request(url: &str) -> Result<Vec<u8>, &'static str> {
    let url = url.trim();
    if !public_research_url(url) {
        return Err("paper.import.link_url");
    }
    serde_json::to_vec(&serde_json::json!({ "url": url })).map_err(|_| "paper.import.link_url")
}

pub(crate) fn research_refresh_request(url: &str) -> Result<Vec<u8>, &'static str> {
    let url = url.trim();
    if !public_research_url(url) {
        return Err("paper.import.link_url");
    }
    serde_json::to_vec(&serde_json::json!({ "url": url, "refresh": true })).map_err(|_| "paper.import.link_url")
}

pub(crate) fn parse_saved_inspections(bytes: &[u8]) -> Result<Vec<SavedInspection>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid research link".to_string())?;
    let items = value.get("drafts").and_then(Value::as_array).ok_or_else(|| "Invalid research link".to_string())?;
    Ok(items
        .iter()
        .filter_map(|item| {
            let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
            let seed_url = item.get("seedUrl").and_then(Value::as_str).filter(|url| public_research_url(url))?;
            let status = match item.get("status").and_then(Value::as_str) {
                Some("inspecting") => ImportStatus::Inspecting,
                Some("ready") => ImportStatus::Ready,
                Some("failed") => ImportStatus::Failed,
                Some("cancelled") => ImportStatus::Cancelled,
                _ => return None,
            };
            Some(SavedInspection { id: id.to_string(), seed_url: seed_url.to_string(), status })
        })
        .take(32)
        .collect())
}

pub(crate) fn research_draft_request(id: &str, cancel: bool) -> Option<Vec<u8>> {
    if !is_identity(id) {
        return None;
    }
    let body = if cancel {
        serde_json::json!({ "draftId": id, "cancel": true })
    } else {
        serde_json::json!({ "draftId": id })
    };
    serde_json::to_vec(&body).ok()
}

pub(crate) fn parse_import_draft(bytes: &[u8]) -> Result<ImportDraftView, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid research link".to_string())?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid research link".to_string())?;
    let seed_url = value.get("seedUrl").and_then(Value::as_str).filter(|url| public_research_url(url)).ok_or_else(|| "Invalid research link".to_string())?;
    let status = match value.get("status").and_then(Value::as_str) {
        Some("inspecting") => ImportStatus::Inspecting,
        Some("ready") => ImportStatus::Ready,
        Some("failed") => ImportStatus::Failed,
        Some("cancelled") => ImportStatus::Cancelled,
        _ => return Err("Invalid research link".into()),
    };
    let resources = value
        .get("resources")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(import_resource).take(32).collect())
        .unwrap_or_default();
    let warnings = value
        .get("warnings")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::trim).filter(|text| !text.is_empty())).take(8).map(|text| text.chars().take(400).collect()).collect())
        .unwrap_or_default();
    let error = value.get("error").and_then(Value::as_str).map(str::trim).unwrap_or("");
    Ok(ImportDraftView {
        id: id.to_string(),
        seed_url: seed_url.to_string(),
        status,
        error: error.chars().take(500).collect(),
        warnings,
        resources,
    })
}

pub(crate) fn research_commit_request(draft_id: &str, resources: &[ImportResource], selected: &[String], pdfs: &[String], sources: &[String], html: &[String], downloads: &[String], confirmed: bool) -> Result<Vec<u8>, &'static str> {
    if !is_identity(draft_id) || selected.is_empty() || selected.len() > 32 {
        return Err("paper.import.link_select");
    }
    let mut seen = Vec::new();
    for id in selected {
        if !is_identity(id) || seen.iter().any(|saved| saved == id) || !resources.iter().any(|resource| &resource.id == id) {
            return Err("paper.import.link_select");
        }
        seen.push(id.as_str());
    }
    unique_grant(pdfs, "paper.import.link_pdf", |id| {
        selected.iter().any(|saved| saved == id) && resources.iter().any(|resource| resource.id == id && resource.kind == "pdf_candidate")
    })?;
    unique_grant(sources, "paper.import.link_source", |id| {
        selected.iter().any(|saved| saved == id) && resources.iter().any(|resource| resource.id == id && resource.source_download)
    })?;
    unique_grant(html, "paper.import.link_html", |id| selected.iter().any(|saved| saved == id) && resources.iter().any(|resource| resource.id == id && resource.html))?;
    unique_grant(downloads, "paper.import.link_file", |id| {
        resources.iter().any(|resource| selected.iter().any(|saved| saved == &resource.id) && resource.assets.iter().any(|asset| asset.id == id))
    })?;
    let grants = !pdfs.is_empty() || !sources.is_empty() || !html.is_empty() || !downloads.is_empty();
    if grants && !confirmed {
        return Err("paper.import.link_confirm");
    }
    let mut body = serde_json::json!({
        "draftId": draft_id,
        "resourceIds": selected,
        "downloadIds": downloads,
        "pdfIds": pdfs,
        "sourceIds": sources,
        "htmlIds": html
    });
    if grants {
        body["confirmedDownloads"] = serde_json::json!(true);
    }
    serde_json::to_vec(&body).map_err(|_| "paper.import.link_select")
}

pub(crate) fn committed_bundle_id(bytes: &[u8]) -> Result<String, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid bundle".to_string())?;
    value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).map(str::to_string).ok_or_else(|| "Invalid bundle".to_string())
}

fn import_resource(value: &Value) -> Option<ImportResource> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let kind = value.get("kind").and_then(Value::as_str).filter(|kind| {
        matches!(*kind, "web_article" | "paper" | "pdf_candidate" | "source_archive" | "code" | "model" | "dataset" | "benchmark" | "service")
    })?;
    let url = value.get("url").and_then(Value::as_str).filter(|url| public_research_url(url))?;
    let title = value.get("title").and_then(Value::as_str).map(str::trim).filter(|title| !title.is_empty()).unwrap_or(url);
    let revision = value.get("revision").and_then(Value::as_str).map(str::trim).filter(|revision| !revision.is_empty() && revision.len() <= 80 && !revision.chars().any(char::is_whitespace)).unwrap_or("");
    let work = value.get("workIdentity").and_then(Value::as_str).map(str::trim).filter(|work| !work.is_empty() && work.len() <= 200 && !work.chars().any(char::is_control)).unwrap_or("");
    Some(ImportResource {
        id: id.to_string(),
        title: title.chars().take(1000).collect(),
        kind: kind.to_string(),
        kind_key: resource_kind_key(kind),
        url: url.to_string(),
        revision: revision.to_string(),
        work: work.to_string(),
        html: html_offer(kind, work, revision),
        source_download: kind == "source_archive" && !url_path_zip(url) && (work.is_empty() || !revision.is_empty()),
        assets: import_assets(value),
        fact: resource_fact(value),
    })
}

fn unique_grant(ids: &[String], error: &'static str, accept: impl Fn(&str) -> bool) -> Result<(), &'static str> {
    if ids.len() > 16 {
        return Err(error);
    }
    let mut seen = Vec::new();
    for id in ids {
        if seen.iter().any(|saved: &&str| *saved == id.as_str()) || !accept(id) {
            return Err(error);
        }
        seen.push(id.as_str());
    }
    Ok(())
}

fn import_assets(value: &Value) -> Vec<ImportAsset> {
    value
        .get("assets")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let filename = item.get("filename").and_then(Value::as_str).map(str::trim).filter(|name| !name.is_empty())?;
                    let license = item.get("license").and_then(Value::as_str).map(str::trim).filter(|license| !license.is_empty() && license.chars().count() <= 80 && !license.chars().any(char::is_control)).unwrap_or("");
                    Some(ImportAsset { id: id.to_string(), filename: filename.chars().take(200).collect(), size: item.get("size").and_then(Value::as_u64), license: license.to_string() })
                })
                .take(16)
                .collect()
        })
        .unwrap_or_default()
}

fn html_offer(kind: &str, work: &str, revision: &str) -> bool {
    if kind != "paper" && kind != "pdf_candidate" {
        return false;
    }
    let Some(work) = work.strip_prefix("arxiv:") else {
        return false;
    };
    arxiv_work(work) && !work.to_ascii_lowercase().ends_with_version() && revision_token(revision)
}

fn revision_token(revision: &str) -> bool {
    let mut chars = revision.chars();
    matches!(chars.next(), Some('v')) && matches!(chars.next(), Some('1'..='9')) && chars.all(|character| character.is_ascii_digit())
}

trait EndsWithVersion {
    fn ends_with_version(&self) -> bool;
}

impl EndsWithVersion for str {
    fn ends_with_version(&self) -> bool {
        let bytes = self.as_bytes();
        let Some(index) = bytes.iter().rposition(|byte| *byte == b'v') else {
            return false;
        };
        index + 1 < bytes.len() && bytes[index + 1..].iter().all(|byte| byte.is_ascii_digit())
    }
}

fn arxiv_work(work: &str) -> bool {
    let work = work.to_ascii_lowercase();
    if let Some((year, rest)) = work.split_once('.') {
        return year.len() == 4 && year.bytes().all(|byte| byte.is_ascii_digit()) && matches!(rest.len(), 4 | 5) && rest.bytes().all(|byte| byte.is_ascii_digit());
    }
    let Some((prefix, number)) = work.split_once('/') else {
        return false;
    };
    let prefix = prefix.as_bytes();
    !prefix.is_empty()
        && prefix[0].is_ascii_lowercase()
        && prefix.iter().all(|byte| byte.is_ascii_lowercase() || *byte == b'.' || *byte == b'-')
        && number.len() == 7
        && number.bytes().all(|byte| byte.is_ascii_digit())
}

pub(crate) fn repeated_pdf_url(resources: &[ImportResource], members: &[String], resource: &ImportResource) -> Option<String> {
    if resource.kind != "pdf_candidate" {
        return None;
    }
    let count = members.iter().filter(|id| resources.iter().any(|item| item.id == **id && item.kind == "pdf_candidate")).count();
    if count < 2 {
        return None;
    }
    let url = if open_link(&resource.fact.original_url) { &resource.fact.original_url } else { &resource.url };
    open_link(url).then(|| url.to_string())
}

pub(crate) fn selected_asset_bytes(sizes: &[Option<u64>]) -> Option<u64> {
    if sizes.is_empty() || sizes.iter().any(Option::is_none) {
        return None;
    }
    Some(sizes.iter().fold(0, |total, size| total.saturating_add(size.unwrap_or(0))))
}

pub(crate) fn source_needs_version(resource: &ImportResource) -> bool {
    resource.kind == "source_archive" && !url_path_zip(&resource.url) && !resource.work.is_empty() && resource.revision.is_empty()
}

fn url_path_zip(url: &str) -> bool {
    url.split(['?', '#']).next().unwrap_or(url).to_ascii_lowercase().ends_with(".zip")
}

fn public_research_url(url: &str) -> bool {
    if url.len() > 4096 || !url.starts_with("https://") || url.chars().any(|character| character.is_control() || character.is_whitespace() || character == '\\') {
        return false;
    }
    let rest = url.trim_start_matches("https://");
    let hostport = rest.split(['/', '?', '#']).next().unwrap_or("");
    if hostport.is_empty() || hostport.contains('@') {
        return false;
    }
    let host = if let Some(host) = hostport.strip_prefix('[') {
        let host = host.split(']').next().unwrap_or("");
        let port = hostport.split_once(']').and_then(|(_, rest)| rest.strip_prefix(':').filter(|port| !port.is_empty()));
        if port.is_some_and(|port| port != "443") {
            return false;
        }
        host
    } else if let Some((host, port)) = hostport.split_once(':') {
        if port.is_empty() || port != "443" || host.contains(':') {
            return false;
        }
        host
    } else {
        hostport
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host == "localhost" || host == "localhost.localdomain" || host.ends_with(".localhost") || host.ends_with(".local") || host.ends_with(".internal") {
        return false;
    }
    let lower = url.to_ascii_lowercase();
    !["token=", "access_token=", "api_key=", "apikey=", "authorization=", "signature=", "oauth_token=", "id_token=", "client_secret=", "x-amz-", "x-goog-"]
        .iter()
        .any(|marker| lower.contains(marker))
}


#[cfg(test)]
mod choices_tests {
    use super::*;

    #[test]
    fn same_seed_refresh_prunes_missing_choices_without_granting_new_resources() {
        let pdf = "aa".repeat(32);
        let archive = "bb".repeat(32);
        let dataset = "cc".repeat(32);
        let new_pdf = "dd".repeat(32);
        let asset = "ee".repeat(32);
        let item = |id: &str, kind: &str, url: &str| {
            import_resource(&serde_json::json!({ "id": id, "kind": kind, "url": url })).unwrap()
        };
        let mut previous = vec![
            item(&pdf, "pdf_candidate", "https://example.org/paper.pdf"),
            item(&archive, "source_archive", "https://example.org/source.tar.gz"),
            item(&dataset, "dataset", "https://example.org/data"),
        ];
        previous[2].assets.push(ImportAsset { id: asset.clone(), filename: "table.csv".into(), size: Some(3), license: String::new() });
        let mut refreshed = vec![previous[0].clone(), previous[2].clone(), item(&new_pdf, "pdf_candidate", "https://example.org/new.pdf")];
        refreshed[1].assets.clear();
        let mut choices = ImportChoices {
            selected: vec![pdf.clone(), archive.clone(), dataset.clone()],
            pdfs: vec![pdf.clone()], sources: vec![archive],
            files: vec![asset], confirmed: true, ..Default::default()
        };
        choices.reconcile(&previous, &previous);
        assert!(choices.confirmed);
        choices.reconcile(&previous, &refreshed);
        assert_eq!(choices.selected, vec![pdf.clone(), dataset]);
        assert_eq!(choices.pdfs, vec![pdf]);
        assert!(choices.sources.is_empty());
        assert!(choices.files.is_empty());
        assert!(!choices.confirmed);
    }

    #[test]
    fn status_poll_failure_resumes_the_same_inspection() {
        assert_eq!(link_error_action(None), LinkErrorAction::Inspect);
        assert_eq!(link_error_action(Some(ImportStatus::Inspecting)), LinkErrorAction::ResumeStatus);
        assert_eq!(link_error_action(Some(ImportStatus::Ready)), LinkErrorAction::None);
        assert_eq!(link_error_action(Some(ImportStatus::Failed)), LinkErrorAction::None);
        assert_eq!(link_error_action(Some(ImportStatus::Cancelled)), LinkErrorAction::None);
    }
}
