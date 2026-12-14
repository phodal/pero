use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BundleSummary {
    pub id: String,
    pub title: String,
    pub resources: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BundleResource {
    pub id: String,
    pub title: String,
    pub kind_key: &'static str,
    pub url: String,
    pub paper_id: String,
    pub revision: String,
    pub unresolved: Vec<String>,
    pub assets: Vec<BundleAsset>,
    pub fact: ResourceFact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResourceEvidence {
    pub url: String,
    pub label: String,
    pub href: String,
    pub position: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResourceFact {
    pub identity: String,
    pub revision: String,
    pub original_url: String,
    pub observed_at: String,
    pub license: String,
    pub size: Option<u64>,
    pub relation: &'static str,
    pub confidence: &'static str,
    pub authors: Vec<String>,
    pub evidence: Vec<ResourceEvidence>,
    pub excerpt: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BundleAsset {
    pub id: String,
    pub filename: String,
    pub license: String,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AssetJobStatus {
    NotStarted,
    Running,
    Completed,
    Cancelled,
    Failed,
    Interrupted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AssetDownload {
    pub asset_id: String,
    pub status: AssetJobStatus,
    pub received: u64,
    pub total: Option<u64>,
    pub error: String,
    pub local_available: bool,
    pub digest: String,
    pub retryable: bool,
    pub job_id: String,
    pub catalog_id: String,
    pub reused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BundleDetail {
    pub id: String,
    pub title: String,
    pub seed_url: String,
    pub resources: Vec<BundleResource>,
    pub pdf_download_ids: Vec<String>,
    pub source_download_ids: Vec<String>,
    pub download_ids: Vec<String>,
}

pub(crate) fn bundle_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/research/bundles/{id}"))
}

pub(crate) fn parse_bundle(bytes: &[u8]) -> Result<BundleDetail, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid bundle".to_string())?;
    bundle_detail(&value).ok_or_else(|| "Invalid bundle".to_string())
}

pub(super) fn bundle_summary(value: &Value) -> Option<BundleSummary> {
    let detail = bundle_detail(value)?;
    Some(BundleSummary { id: detail.id, title: detail.title, resources: detail.resources.len() })
}

fn bundle_detail(value: &Value) -> Option<BundleDetail> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).map(str::trim).filter(|title| !title.is_empty() && title.chars().count() <= 1000)?;
    Some(BundleDetail {
        id: id.to_string(),
        title: title.to_string(),
        seed_url: https_url(value.get("seedUrl")),
        resources: value.get("resources").and_then(Value::as_array).map(|items| items.iter().filter_map(bundle_resource).collect()).unwrap_or_default(),
        pdf_download_ids: identity_list(value.get("pdfDownloadIds")),
        source_download_ids: identity_list(value.get("sourceDownloadIds")),
        download_ids: identity_list(value.get("downloadIds")),
    })
}

pub(crate) fn asset_download_targets(detail: &BundleDetail) -> Vec<BundleAsset> {
    let mut assets = Vec::new();
    for resource in &detail.resources {
        for asset in &resource.assets {
            if detail.download_ids.iter().any(|id| id == &asset.id) && !assets.iter().any(|saved: &BundleAsset| saved.id == asset.id) {
                assets.push(asset.clone());
            }
        }
    }
    assets
}

pub(crate) fn asset_download_request(operation: &str, bundle_id: &str, asset_id: &str) -> Option<Vec<u8>> {
    if !matches!(operation, "start" | "status" | "cancel") || !is_identity(bundle_id) || !is_identity(asset_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "operation": operation, "bundleId": bundle_id, "assetId": asset_id })).ok()
}

pub(crate) fn parse_asset_download(asset_id: &str, bytes: &[u8]) -> Result<AssetDownload, String> {
    if !is_identity(asset_id) {
        return Err("Invalid download".to_string());
    }
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid download".to_string())?;
    let receipt = value.get("receipt").filter(|receipt| receipt.is_object()).ok_or_else(|| "Invalid download".to_string())?;
    let download = value.get("download").filter(|download| !download.is_null());
    let status = match download {
        None => AssetJobStatus::NotStarted,
        Some(download) => asset_job_status(download.get("status").and_then(Value::as_str).unwrap_or("")).ok_or_else(|| "Invalid download".to_string())?,
    };
    let asset = value.get("asset").filter(|asset| asset.is_object());
    Ok(AssetDownload {
        asset_id: asset_id.to_string(),
        status,
        received: download.and_then(|download| download.get("received")).and_then(Value::as_u64).unwrap_or(0),
        total: download.and_then(|download| download.get("total")).and_then(Value::as_u64),
        error: download.and_then(|download| download.get("error")).and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty()).map(|text| text.chars().take(400).collect()).unwrap_or_default(),
        local_available: asset.and_then(|asset| asset.get("localAvailable")).and_then(Value::as_bool).unwrap_or(false),
        digest: asset.and_then(|asset| asset.get("sha256")).and_then(Value::as_str).filter(|digest| is_identity(digest)).unwrap_or("").to_string(),
        retryable: receipt.get("retryable").and_then(Value::as_bool).unwrap_or(false),
        job_id: receipt_text(receipt.get("jobId"), 80),
        catalog_id: receipt_text(receipt.get("catalogAssetId"), 80),
        reused: receipt.get("reused").and_then(Value::as_bool).unwrap_or(false),
    })
}

pub(crate) fn asset_status_key(download: &AssetDownload) -> &'static str {
    match download.status {
        AssetJobStatus::NotStarted => "paper.asset.not_started",
        AssetJobStatus::Running => "paper.asset.running",
        AssetJobStatus::Completed if download.local_available => "paper.asset.available",
        AssetJobStatus::Completed => "paper.asset.missing",
        AssetJobStatus::Cancelled => "paper.asset.cancelled",
        AssetJobStatus::Failed => "paper.asset.failed",
        AssetJobStatus::Interrupted => "paper.asset.interrupted",
    }
}

pub(crate) fn asset_action(download: &AssetDownload) -> Option<PdfAction> {
    match download.status {
        AssetJobStatus::Running => Some(PdfAction::Cancel),
        AssetJobStatus::NotStarted => Some(PdfAction::Start),
        AssetJobStatus::Completed if download.local_available => None,
        _ if download.retryable => Some(PdfAction::Retry),
        _ => None,
    }
}

fn asset_job_status(status: &str) -> Option<AssetJobStatus> {
    match status {
        "running" => Some(AssetJobStatus::Running),
        "completed" => Some(AssetJobStatus::Completed),
        "cancelled" => Some(AssetJobStatus::Cancelled),
        "failed" => Some(AssetJobStatus::Failed),
        "interrupted" => Some(AssetJobStatus::Interrupted),
        _ => None,
    }
}

fn bundle_resource(value: &Value) -> Option<BundleResource> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).map(str::trim).filter(|title| !title.is_empty() && title.chars().count() <= 1000)?;
    let revision = value.get("revision").and_then(Value::as_str).map(str::trim).filter(|revision| !revision.is_empty() && revision.len() <= 80 && !revision.chars().any(char::is_whitespace)).unwrap_or("");
    let unresolved = value
        .get("unresolved")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::trim).filter(|text| !text.is_empty())).take(4).map(|text| text.chars().take(240).collect()).collect())
        .unwrap_or_default();
    Some(BundleResource {
        id: id.to_string(),
        title: title.to_string(),
        kind_key: resource_kind_key(value.get("kind").and_then(Value::as_str).unwrap_or("")),
        url: https_url(value.get("url")),
        paper_id: value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        revision: revision.to_string(),
        unresolved,
        assets: value.get("assets").and_then(Value::as_array).map(|items| items.iter().filter_map(bundle_asset).take(20).collect()).unwrap_or_default(),
        fact: resource_fact(value),
    })
}

pub(super) fn resource_fact(value: &Value) -> ResourceFact {
    let text = |key: &str, limit: usize| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty() && text.chars().count() <= limit && !text.chars().any(char::is_control))
            .unwrap_or("")
            .to_string()
    };
    let authors = value
        .get("authors")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::trim).filter(|name| !name.is_empty() && name.chars().count() <= 200)).take(8).map(str::to_string).collect())
        .unwrap_or_default();
    let evidence = value
        .get("evidence")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(resource_evidence).take(8).collect())
        .unwrap_or_default();
    let excerpt = text("excerpt", 2000);
    let revision = value.get("revision").and_then(Value::as_str).map(str::trim).filter(|revision| !revision.is_empty() && revision.len() <= 80 && !revision.chars().any(char::is_whitespace)).unwrap_or("");
    ResourceFact {
        identity: text("identity", 200),
        revision: revision.to_string(),
        original_url: https_url(value.get("originalUrl")),
        observed_at: text("observedAt", 40),
        license: text("license", 80),
        size: value.get("size").and_then(Value::as_u64),
        relation: resource_relation(value.get("relation").and_then(Value::as_str).unwrap_or("")),
        confidence: resource_confidence(value.get("confidence").and_then(Value::as_str).unwrap_or("")),
        authors,
        evidence,
        excerpt,
    }
}

fn resource_evidence(value: &Value) -> Option<ResourceEvidence> {
    let url = https_url(value.get("url"));
    let href = https_url(value.get("href"));
    let label = value.get("label").and_then(Value::as_str).map(str::trim).filter(|label| !label.is_empty() && label.chars().count() <= 120).unwrap_or("").to_string();
    if url.is_empty() && href.is_empty() && label.is_empty() {
        return None;
    }
    let position = value.get("position").and_then(Value::as_u64).and_then(|position| u32::try_from(position).ok());
    Some(ResourceEvidence { url, label, href, position })
}

fn resource_relation(value: &str) -> &'static str {
    match value {
        "links_to" => "paper.resource.links_to",
        "implements" => "paper.resource.implements",
        "cites" => "paper.resource.cites",
        "releases" => "paper.resource.releases",
        "evaluated_on" => "paper.resource.evaluated",
        _ => "",
    }
}

fn resource_confidence(value: &str) -> &'static str {
    match value {
        "explicit" => "paper.resource.explicit",
        "metadata" => "paper.resource.metadata",
        "unresolved" => "paper.resource.unconfirmed",
        _ => "",
    }
}

pub(crate) fn asset_size(size: u64) -> String {
    if size < 1024 {
        return format!("{size} B");
    }
    let (unit, label) = if size >= 1024 * 1024 * 1024 {
        (1024 * 1024 * 1024, "GiB")
    } else if size >= 1024 * 1024 {
        (1024 * 1024, "MiB")
    } else {
        (1024, "KiB")
    };
    let whole = size / unit;
    let tenth = (size % unit) * 10 / unit;
    if tenth == 0 { format!("{whole} {label}") } else { format!("{whole}.{tenth} {label}") }
}

fn bundle_asset(value: &Value) -> Option<BundleAsset> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let filename = value.get("filename").and_then(Value::as_str).map(str::trim).filter(|name| !name.is_empty() && name.chars().count() <= 200 && !name.chars().any(|character| character.is_control() || character == '/' || character == '\\'))?;
    let license = value.get("license").and_then(Value::as_str).map(str::trim).filter(|license| license.chars().count() <= 80).unwrap_or("");
    let size = value.get("size").and_then(Value::as_u64).unwrap_or(0);
    Some(BundleAsset { id: id.to_string(), filename: filename.to_string(), license: license.to_string(), size })
}

pub(super) fn resource_kind_key(kind: &str) -> &'static str {
    match kind {
        "paper" => "paper.bundle.paper",
        "web_article" => "paper.bundle.article",
        "pdf_candidate" => "paper.bundle.pdf",
        "source_archive" => "paper.bundle.tex",
        "code" => "paper.bundle.code",
        "model" => "paper.bundle.model",
        "dataset" => "paper.bundle.dataset",
        "benchmark" => "paper.bundle.benchmark",
        "service" => "paper.bundle.service",
        _ => "",
    }
}
