use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PdfJobStatus {
    NotStarted,
    Running,
    Completed,
    Failed,
    Cancelled,
    Interrupted,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PdfAction {
    Start,
    Retry,
    RetryRestore,
    Restore,
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PdfDownload {
    pub resource_id: String,
    pub status: PdfJobStatus,
    pub parsing: bool,
    pub has_receipt: bool,
    pub error: String,
    pub local_available: Option<bool>,
    pub paper_id: String,
    pub page_count: u32,
    pub text_pages: u32,
    pub digest: String,
    pub read_pages: Vec<u32>,
    pub warnings: Vec<String>,
    pub size: Option<u64>,
    pub source_page: String,
    pub request_url: String,
    pub final_url: String,
    pub fetched_at: String,
    pub document_id: String,
    pub version: String,
    pub work_identity: String,
    pub restored_at: String,
    pub restore_url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SourceJobStatus {
    NotStarted,
    Running,
    Available,
    PdfOnly,
    NoTex,
    Unavailable,
    Denied,
    Failed,
    Cancelled,
    Interrupted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceDownload {
    pub resource_id: String,
    pub status: SourceJobStatus,
    pub parsing: bool,
    pub has_receipt: bool,
    pub local_available: bool,
    pub error: String,
    pub member_count: u32,
    pub tex_count: u32,
    pub revision: String,
    pub digest: String,
    pub size: Option<u64>,
    pub source_page: String,
    pub request_url: String,
    pub final_url: String,
    pub fetched_at: String,
    pub file_format: String,
    pub mime: String,
    pub work_identity: String,
    pub byte_version: String,
    pub rebuilt_at: String,
    pub restored_at: String,
    pub restore_url: String,
}

pub(crate) fn pdf_download_targets(detail: &BundleDetail) -> Vec<String> {
    detail
        .resources
        .iter()
        .filter(|resource| resource.kind_key == "paper.bundle.pdf" && detail.pdf_download_ids.iter().any(|id| id == &resource.id))
        .map(|resource| resource.id.clone())
        .collect()
}

/// A saved PDF the source browser can compare, with the original address that distinguishes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PdfCompareChoice {
    pub id: String,
    pub title: String,
    pub original_url: String,
}

pub(crate) fn pdf_compare_choices(detail: &BundleDetail) -> Vec<PdfCompareChoice> {
    detail
        .resources
        .iter()
        .filter(|resource| resource.kind_key == "paper.bundle.pdf" && detail.pdf_download_ids.iter().any(|id| id == &resource.id))
        .map(|resource| PdfCompareChoice { id: resource.id.clone(), title: resource.title.clone(), original_url: resource.fact.original_url.clone() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_compare_choice_keeps_the_saved_original_address() {
        let paper = "ab".repeat(32);
        let pdf = "cd".repeat(32);
        let opened = parse_bundle(
            serde_json::json!({
                "id": paper,
                "title": "Attention resources",
                "resources": [
                    {"id": paper, "title": "Paper", "kind": "paper", "originalUrl": "https://arxiv.org/abs/1"},
                    {"id": pdf, "title": "File", "kind": "pdf_candidate", "url": "https://arxiv.org/pdf/1.pdf", "originalUrl": "https://arxiv.org/abs/1"},
                    {"id": paper, "title": "Other file", "kind": "pdf_candidate", "originalUrl": "http://example.invalid/drop"}
                ],
                "pdfDownloadIds": [pdf, paper]
            })
            .to_string()
            .as_bytes(),
        )
        .unwrap();
        let choices = pdf_compare_choices(&opened);
        assert_eq!(
            choices,
            vec![
                PdfCompareChoice { id: pdf, title: "File".into(), original_url: "https://arxiv.org/abs/1".into() },
                PdfCompareChoice { id: paper, title: "Other file".into(), original_url: String::new() },
            ]
        );
    }
}

pub(crate) fn pdf_download_request(operation: &str, bundle_id: &str, resource_id: &str) -> Option<Vec<u8>> {
    if !matches!(operation, "start" | "status" | "cancel") || !is_identity(bundle_id) || !is_identity(resource_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "operation": operation, "bundleId": bundle_id, "resourceId": resource_id })).ok()
}

pub(crate) fn parse_pdf_download(bytes: &[u8]) -> Result<PdfDownload, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid download".to_string())?;
    let resource_id = value.get("resourceId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid download".to_string())?;
    let status = pdf_job_status(value.get("status").and_then(Value::as_str).unwrap_or("")).ok_or_else(|| "Invalid download".to_string())?;
    let receipt = value.get("receipt").filter(|receipt| receipt.is_object());
    let paper_id = receipt.and_then(|receipt| receipt.get("paperId")).and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("");
    let digest = receipt.and_then(|receipt| receipt.get("fileDigest")).and_then(Value::as_str).filter(|digest| is_identity(digest)).unwrap_or("");
    let text_pages = receipt.and_then(|receipt| receipt.get("textPages")).and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).unwrap_or(0);
    let warnings = receipt
        .and_then(|receipt| receipt.get("extractionWarnings"))
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::trim).filter(|text| !text.is_empty()).map(|text| text.chars().take(240).collect())).take(8).collect())
        .unwrap_or_default();
    Ok(PdfDownload {
        resource_id: resource_id.to_string(),
        status,
        parsing: value.get("stage").and_then(Value::as_str) == Some("parsing"),
        has_receipt: receipt.is_some(),
        error: value.get("error").and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty()).map(|text| text.chars().take(500).collect()).unwrap_or_default(),
        local_available: value.get("localAvailable").and_then(Value::as_bool),
        paper_id: paper_id.to_string(),
        page_count: receipt.and_then(|receipt| receipt.get("pageCount")).and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).unwrap_or(0),
        text_pages,
        digest: digest.to_string(),
        read_pages: value
            .get("readPages")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(|item| item.as_u64().and_then(|page| u32::try_from(page).ok()).filter(|page| *page > 0)).take(20).collect())
            .unwrap_or_default(),
        warnings,
        size: receipt.and_then(|receipt| receipt.get("size")).and_then(Value::as_u64),
        source_page: receipt_text(receipt.and_then(|receipt| receipt.get("sourcePageUrl")), 2000),
        request_url: receipt_text(receipt.and_then(|receipt| receipt.get("requestUrl")), 2000),
        final_url: receipt_text(receipt.and_then(|receipt| receipt.get("finalUrl")), 2000),
        fetched_at: receipt_text(receipt.and_then(|receipt| receipt.get("fetchedAt")), 40),
        document_id: {
            let id = receipt_text(receipt.and_then(|receipt| receipt.get("documentId")), 64);
            if is_identity(&id) { id } else { String::new() }
        },
        version: receipt_text(receipt.and_then(|receipt| receipt.get("explicitVersion")), 80),
        work_identity: receipt_text(receipt.and_then(|receipt| receipt.get("workIdentity")), 128),
        restored_at: receipt_text(value.get("restoredAt"), 40),
        restore_url: receipt_text(value.get("restoreFinalUrl"), 2000),
    })
}

pub(super) fn receipt_text(value: Option<&Value>, limit: usize) -> String {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty() && text.chars().count() <= limit && !text.chars().any(char::is_control))
        .unwrap_or("")
        .to_string()
}

pub(crate) fn pdf_status_key(download: &PdfDownload) -> &'static str {
    let missing = download.local_available == Some(false);
    if missing && download.status != PdfJobStatus::Running {
        return "paper.pdf.unavailable";
    }
    match download.status {
        PdfJobStatus::Running if download.has_receipt => "paper.pdf.restoring",
        PdfJobStatus::Running if download.parsing => "paper.pdf.parsing",
        PdfJobStatus::Running => "paper.pdf.running",
        PdfJobStatus::NotStarted => "paper.pdf.not_started",
        PdfJobStatus::Completed => "paper.pdf.completed",
        PdfJobStatus::Failed => "paper.pdf.failed",
        PdfJobStatus::Cancelled => "paper.pdf.cancelled",
        PdfJobStatus::Interrupted => "paper.pdf.interrupted",
        PdfJobStatus::Unavailable => "paper.pdf.unavailable",
    }
}

pub(crate) fn pdf_action(download: &PdfDownload) -> Option<PdfAction> {
    let missing = download.local_available == Some(false);
    if download.status == PdfJobStatus::Running {
        return Some(PdfAction::Cancel);
    }
    if download.status != PdfJobStatus::Completed || missing {
        return Some(if download.status == PdfJobStatus::Unavailable || missing {
            PdfAction::Restore
        } else if download.has_receipt {
            PdfAction::RetryRestore
        } else if download.status != PdfJobStatus::NotStarted {
            PdfAction::Retry
        } else {
            PdfAction::Start
        });
    }
    None
}

pub(crate) fn pdf_can_open(download: &PdfDownload) -> bool {
    !download.paper_id.is_empty() && download.local_available != Some(false)
}

pub(crate) fn source_download_targets(detail: &BundleDetail) -> Vec<String> {
    detail
        .resources
        .iter()
        .filter(|resource| resource.kind_key == "paper.bundle.tex" && detail.source_download_ids.iter().any(|id| id == &resource.id))
        .map(|resource| resource.id.clone())
        .collect()
}

pub(crate) fn source_download_request(operation: &str, bundle_id: &str, resource_id: &str) -> Option<Vec<u8>> {
    pdf_download_request(operation, bundle_id, resource_id)
}

pub(crate) fn parse_source_download(bytes: &[u8]) -> Result<SourceDownload, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid download".to_string())?;
    let resource_id = value.get("resourceId").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid download".to_string())?;
    let status = source_job_status(value.get("status").and_then(Value::as_str).unwrap_or("")).ok_or_else(|| "Invalid download".to_string())?;
    let receipt = value.get("receipt").filter(|receipt| receipt.is_object());
    let revision = receipt.and_then(|receipt| receipt.get("revision")).and_then(Value::as_str).map(str::trim).filter(|revision| !revision.is_empty() && revision.len() <= 80 && !revision.chars().any(char::is_whitespace)).unwrap_or("");
    Ok(SourceDownload {
        resource_id: resource_id.to_string(),
        status,
        parsing: value.get("stage").and_then(Value::as_str) == Some("parsing"),
        has_receipt: receipt.is_some(),
        local_available: value.get("localAvailable").and_then(Value::as_bool).unwrap_or(false),
        error: value.get("error").and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty()).map(|text| text.chars().take(500).collect()).unwrap_or_default(),
        member_count: receipt.and_then(|receipt| receipt.get("memberCount")).and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).unwrap_or(0),
        tex_count: receipt.and_then(|receipt| receipt.get("texCount")).and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).unwrap_or(0),
        revision: revision.to_string(),
        digest: receipt.and_then(|receipt| receipt.get("archiveDigest")).and_then(Value::as_str).filter(|digest| is_identity(digest)).unwrap_or("").to_string(),
        size: receipt.and_then(|receipt| receipt.get("size")).and_then(Value::as_u64),
        source_page: receipt_text(receipt.and_then(|receipt| receipt.get("sourcePageUrl")), 2000),
        request_url: receipt_text(receipt.and_then(|receipt| receipt.get("requestUrl")), 2000),
        final_url: receipt_text(receipt.and_then(|receipt| receipt.get("finalUrl")), 2000),
        fetched_at: receipt_text(receipt.and_then(|receipt| receipt.get("fetchedAt")), 40),
        file_format: receipt_text(receipt.and_then(|receipt| receipt.get("format")), 40),
        mime: receipt_text(receipt.and_then(|receipt| receipt.get("mime")), 80),
        work_identity: receipt_text(receipt.and_then(|receipt| receipt.get("workIdentity")), 128),
        byte_version: receipt_text(receipt.and_then(|receipt| receipt.get("explicitVersion")), 80),
        rebuilt_at: receipt_text(value.get("previewRebuiltAt"), 40),
        restored_at: receipt_text(value.get("restoredAt"), 40),
        restore_url: receipt_text(value.get("restoreFinalUrl"), 2000),
    })
}

pub(crate) fn source_status_key(download: &SourceDownload) -> &'static str {
    if download.has_receipt && !download.local_available && source_terminal(download.status) {
        return "paper.texsource.unavailable";
    }
    if download.status == SourceJobStatus::Running && download.parsing {
        return "paper.texsource.parsing";
    }
    match download.status {
        SourceJobStatus::NotStarted => "paper.texsource.not_started",
        SourceJobStatus::Running => "paper.texsource.running",
        SourceJobStatus::Available => "paper.texsource.available",
        SourceJobStatus::PdfOnly => "paper.texsource.pdf_only",
        SourceJobStatus::NoTex => "paper.texsource.no_tex",
        SourceJobStatus::Unavailable => "paper.texsource.unavailable",
        SourceJobStatus::Denied => "paper.texsource.denied",
        SourceJobStatus::Failed => "paper.texsource.failed",
        SourceJobStatus::Cancelled => "paper.texsource.cancelled",
        SourceJobStatus::Interrupted => "paper.texsource.interrupted",
    }
}

pub(crate) fn source_action(download: &SourceDownload) -> Option<PdfAction> {
    if download.status == SourceJobStatus::Running {
        return Some(PdfAction::Cancel);
    }
    let terminal = source_terminal(download.status);
    if !terminal || !download.local_available {
        return Some(if download.status == SourceJobStatus::Unavailable || (terminal && !download.local_available) {
            PdfAction::Restore
        } else if download.has_receipt {
            PdfAction::RetryRestore
        } else if download.status == SourceJobStatus::NotStarted {
            PdfAction::Start
        } else {
            PdfAction::Retry
        });
    }
    None
}

pub(crate) fn source_can_browse(download: &SourceDownload) -> bool {
    download.local_available && source_terminal(download.status)
}

pub(super) fn source_path(value: Option<&Value>) -> Option<String> {
    let path = value.and_then(Value::as_str).map(str::trim).filter(|path| !path.is_empty() && path.chars().count() <= 500 && !path.chars().any(|character| character.is_control()))?;
    Some(path.to_string())
}

fn source_terminal(status: SourceJobStatus) -> bool {
    matches!(status, SourceJobStatus::Available | SourceJobStatus::PdfOnly | SourceJobStatus::NoTex)
}

fn source_job_status(status: &str) -> Option<SourceJobStatus> {
    match status {
        "not_started" => Some(SourceJobStatus::NotStarted),
        "running" => Some(SourceJobStatus::Running),
        "source_available" => Some(SourceJobStatus::Available),
        "pdf_only" => Some(SourceJobStatus::PdfOnly),
        "no_tex" => Some(SourceJobStatus::NoTex),
        "unavailable" => Some(SourceJobStatus::Unavailable),
        "denied" => Some(SourceJobStatus::Denied),
        "failed" => Some(SourceJobStatus::Failed),
        "cancelled" => Some(SourceJobStatus::Cancelled),
        "interrupted" => Some(SourceJobStatus::Interrupted),
        _ => None,
    }
}

fn pdf_job_status(status: &str) -> Option<PdfJobStatus> {
    match status {
        "not_started" => Some(PdfJobStatus::NotStarted),
        "running" => Some(PdfJobStatus::Running),
        "completed" => Some(PdfJobStatus::Completed),
        "failed" => Some(PdfJobStatus::Failed),
        "cancelled" => Some(PdfJobStatus::Cancelled),
        "interrupted" => Some(PdfJobStatus::Interrupted),
        "unavailable" => Some(PdfJobStatus::Unavailable),
        _ => None,
    }
}
