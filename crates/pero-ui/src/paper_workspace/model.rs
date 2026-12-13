//! Shelf and library projection for the Paper workspace.
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShelfStatus {
    ToRead,
    Reading,
    Reviewed,
}

pub(crate) type Shelf = BTreeMap<String, ShelfStatus>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShelfFilter {
    All,
    Status(ShelfStatus),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaperSort {
    Recent,
    Title,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) enum WorkspaceTab {
    Library,
    Discover,
    Results,
    Programs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PaperRecord {
    pub id: String,
    pub title: String,
    pub source: String,
    pub source_id: String,
    pub authors: Vec<String>,
    pub fetched_at: String,
    pub content_kind: String,
    pub resource_kind: Option<String>,
    pub content: Option<String>,
    pub url: String,
    pub arxiv_url: String,
    pub full_text_url: String,
    pub metadata_url: String,
    pub content_digest: String,
    pub limitation: String,
    pub has_saved_text: bool,
    pub has_cached_pdf: bool,
    pub has_searchable_pdf: bool,
    pub pdf_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NamedRecord {
    pub id: String,
    pub title: String,
    pub trailing: String,
    pub links: Vec<String>,
    pub page: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LibrarySnapshot {
    pub papers: Vec<PaperRecord>,
    pub reports: Vec<NamedRecord>,
    pub studies: Vec<NamedRecord>,
    pub discoveries: Vec<NamedRecord>,
    pub favorites: Vec<Favorite>,
    pub bundles: Vec<BundleSummary>,
    pub questions: Vec<ResearchQuestion>,
    pub results: Vec<super::result_index::ResultRow>,
    pub matrix_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResearchQuestion {
    pub id: String,
    pub question: String,
    pub paper_ids: Vec<String>,
    pub full_text: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Favorite {
    pub id: String,
    pub batch_id: String,
    pub seed_id: String,
    pub work_id: String,
    pub title: String,
    pub has_abstract: bool,
    pub url: String,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PaperRow<'a> {
    pub paper: &'a PaperRecord,
    pub status: ShelfStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PinnedPage {
    pub paper_id: String,
    pub document_id: String,
    pub digest: String,
    pub page: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AppPlace {
    Paper(String),
    Pinned(PinnedPage),
    Citation { report: String, index: u32 },
    Passage { report: String, passage: String },
    Fisher { item: String, attempt: String, receipt: String },
    Study(String),
    Figure { archive: String, member: String },
    Unrecognized,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AddedWhen {
    Today,
    Yesterday,
    Earlier { year: i32, month: u32, day: u32 },
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SourceName<'a> {
    LocalPdf,
    Imported,
    Known(&'static str),
    Raw(&'a str),
}

pub(crate) fn status_of(shelf: &Shelf, id: &str) -> ShelfStatus {
    shelf.get(id).copied().unwrap_or(ShelfStatus::ToRead)
}

/// to-read → reading → reviewed → to-read
pub(crate) fn cycle_status(status: ShelfStatus) -> ShelfStatus {
    match status {
        ShelfStatus::ToRead => ShelfStatus::Reading,
        ShelfStatus::Reading => ShelfStatus::Reviewed,
        ShelfStatus::Reviewed => ShelfStatus::ToRead,
    }
}

/// Opening promotes to-read to reading and leaves reading and reviewed unchanged.
pub(crate) fn promote_on_open(status: ShelfStatus) -> ShelfStatus {
    match status {
        ShelfStatus::ToRead => ShelfStatus::Reading,
        other => other,
    }
}

pub(crate) fn with_status(shelf: &Shelf, id: &str, status: ShelfStatus) -> Shelf {
    if shelf.get(id) == Some(&status) {
        return shelf.clone();
    }
    let mut next = shelf.clone();
    next.insert(id.to_string(), status);
    next
}

pub(crate) fn open_paper(shelf: &Shelf, id: &str) -> Shelf {
    with_status(shelf, id, promote_on_open(status_of(shelf, id)))
}

pub(crate) fn encode_shelf(shelf: &Shelf) -> Vec<u8> {
    let mut stored = serde_json::Map::new();
    for (id, status) in shelf {
        if is_identity(id) {
            stored.insert(id.clone(), Value::String(shelf_status_name(*status).to_string()));
        }
    }
    serde_json::to_vec(&Value::Object(stored)).unwrap_or_else(|_| b"{}".to_vec())
}

pub(crate) fn decode_shelf(bytes: &[u8]) -> Shelf {
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
        return Shelf::new();
    };
    let Some(entries) = value.as_object() else {
        return Shelf::new();
    };
    let mut shelf = Shelf::new();
    for (id, status) in entries {
        let Some(status) = status.as_str().and_then(shelf_status) else {
            continue;
        };
        if is_identity(id) {
            shelf.insert(id.clone(), status);
        }
    }
    shelf
}

fn shelf_status_name(status: ShelfStatus) -> &'static str {
    match status {
        ShelfStatus::ToRead => "to-read",
        ShelfStatus::Reading => "reading",
        ShelfStatus::Reviewed => "reviewed",
    }
}

fn shelf_status(name: &str) -> Option<ShelfStatus> {
    match name {
        "to-read" => Some(ShelfStatus::ToRead),
        "reading" => Some(ShelfStatus::Reading),
        "reviewed" => Some(ShelfStatus::Reviewed),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ShelfCounts {
    pub papers: usize,
    pub reading: usize,
    pub to_read: usize,
}

/// Library, reading, and to-read totals. A paper with no shelf entry is to-read.
/// Reviewed has no total, and a shelf entry that is not a library paper is ignored.
pub(crate) fn shelf_counts(papers: &[PaperRecord], shelf: &Shelf) -> ShelfCounts {
    let mut reading = 0;
    let mut to_read = 0;
    for paper in papers {
        match status_of(shelf, &paper.id) {
            ShelfStatus::Reading => reading += 1,
            ShelfStatus::ToRead => to_read += 1,
            ShelfStatus::Reviewed => {}
        }
    }
    ShelfCounts { papers: papers.len(), reading, to_read }
}

pub(crate) fn shelf_count(filter: ShelfFilter, counts: ShelfCounts) -> Option<usize> {
    match filter {
        ShelfFilter::All => Some(counts.papers),
        ShelfFilter::Status(ShelfStatus::Reading) => Some(counts.reading),
        ShelfFilter::Status(ShelfStatus::ToRead) => Some(counts.to_read),
        ShelfFilter::Status(ShelfStatus::Reviewed) => None,
    }
}

pub(crate) fn paper_rows<'a>(
    papers: &'a [PaperRecord],
    shelf: &Shelf,
    filter: ShelfFilter,
    sort: PaperSort,
) -> Vec<PaperRow<'a>> {
    let mut rows: Vec<PaperRow<'a>> = papers
        .iter()
        .map(|paper| PaperRow { status: status_of(shelf, &paper.id), paper })
        .filter(|row| match filter {
            ShelfFilter::All => true,
            ShelfFilter::Status(status) => row.status == status,
        })
        .collect();
    rows.sort_by(|left, right| match sort {
        PaperSort::Title => left
            .paper
            .title
            .to_lowercase()
            .cmp(&right.paper.title.to_lowercase())
            .then_with(|| left.paper.id.cmp(&right.paper.id)),
        PaperSort::Recent => right
            .paper
            .fetched_at
            .cmp(&left.paper.fetched_at)
            .then_with(|| right.paper.id.cmp(&left.paper.id)),
    });
    rows
}

/// The four-digit year from a fetched timestamp. The inspector byline shows it beside the source.
pub(crate) fn fetched_year(fetched_at: &str) -> Option<&str> {
    let year = fetched_at.get(..4)?;
    (year.len() == 4 && year.bytes().all(|byte| byte.is_ascii_digit())).then_some(year)
}

pub(crate) fn author_line(authors: &[String], more: &str) -> String {
    let mut line = authors.iter().take(4).cloned().collect::<Vec<_>>().join(", ");
    if authors.len() > 4 && !more.is_empty() {
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(more);
    }
    line
}

pub(crate) fn shown_authors(authors: &[String], expanded: bool) -> String {
    if expanded || authors.len() <= 2 {
        return authors.join(", ");
    }
    let mut line = authors.iter().take(2).cloned().collect::<Vec<_>>().join(", ");
    line.push_str(" et al.");
    line
}

pub(crate) fn source_name(source: &str) -> SourceName<'_> {
    match source {
        "local-pdf" => SourceName::LocalPdf,
        "import" | "research-import" => SourceName::Imported,
        "huggingface" => SourceName::Known("Hugging Face"),
        "alphaxiv" => SourceName::Known("alphaXiv"),
        "openalex" => SourceName::Known("OpenAlex"),
        "biorxiv" => SourceName::Known("bioRxiv"),
        "pubmed" => SourceName::Known("PubMed"),
        other => SourceName::Raw(other),
    }
}

pub(crate) fn content_kind_key(resource_kind: Option<&str>, content_kind: &str) -> &'static str {
    if resource_kind == Some("web_article") {
        return "paper.content.article";
    }
    match content_kind {
        "abstract" => "paper.content.abstract",
        "report" => "paper.content.report",
        _ => "paper.content.full_text",
    }
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn status_key(status: ShelfStatus) -> &'static str {
    match status {
        ShelfStatus::Reading => "paper.status.reading",
        ShelfStatus::ToRead => "paper.status.to_read",
        ShelfStatus::Reviewed => "paper.status.reviewed",
    }
}

pub(crate) fn added_when(fetched_at: &str, today: (i32, u32, u32)) -> AddedWhen {
    let Some(date) = calendar_date(fetched_at) else {
        return AddedWhen::Unknown;
    };
    let Some(then) = civil_days(date.0, date.1, date.2) else {
        return AddedWhen::Unknown;
    };
    let Some(now) = civil_days(today.0, today.1, today.2) else {
        return AddedWhen::Unknown;
    };
    match now - then {
        0 => AddedWhen::Today,
        1 => AddedWhen::Yesterday,
        _ => AddedWhen::Earlier { year: date.0, month: date.1, day: date.2 },
    }
}

pub(crate) fn parse_location(value: &str) -> AppPlace {
    let parts: Vec<&str> = value.split('/').collect();
    if let Some(pin) = pinned_page(parts.as_slice()) {
        return AppPlace::Pinned(pin);
    }
    match parts.as_slice() {
        ["paper", id, ..] if is_identity(id) => AppPlace::Paper(id.to_string()),
        ["report", report, "citation", index] if is_research_id(report) => match citation_index(index) {
            Some(index) => AppPlace::Citation { report: (*report).to_string(), index },
            None => AppPlace::Unrecognized,
        },
        ["report", report, "passage", passage] if is_research_id(report) && is_research_id(passage) => AppPlace::Passage { report: (*report).to_string(), passage: (*passage).to_string() },
        ["fisher", item, "attempt", attempt, "receipt", receipt] if is_research_id(item) && attempt_hex(attempt) && is_research_id(receipt) => {
            AppPlace::Fisher { item: (*item).to_string(), attempt: (*attempt).to_string(), receipt: (*receipt).to_string() }
        }
        ["study", id] if is_identity(id) => AppPlace::Study(id.to_string()),
        ["figure", archive, member] if is_research_id(archive) && is_research_id(member) => {
            AppPlace::Figure { archive: archive.to_string(), member: member.to_string() }
        }
        _ => AppPlace::Unrecognized,
    }
}

fn pinned_page(parts: &[&str]) -> Option<PinnedPage> {
    let ["paper", paper, "pdf", document, digest, "page", page] = parts else { return None };
    if !is_research_id(paper) || !is_research_id(document) || !is_research_id(digest) || page.len() > 9 || !page.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let page = page.parse::<u32>().ok().filter(|page| *page > 0)?;
    Some(PinnedPage { paper_id: (*paper).to_string(), document_id: (*document).to_string(), digest: (*digest).to_string(), page })
}

fn attempt_hex(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn citation_index(value: &str) -> Option<u32> {
    if value.is_empty() || value.len() > 9 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LocatedCitation {
    pub paper_id: String,
    pub quote: String,
    pub passage_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ReportLocate {
    Index(u32),
    Passage(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CitationLookup {
    Found(LocatedCitation),
    Ambiguous,
    Unavailable,
}

pub(crate) fn report_intent_id(bytes: &[u8]) -> Option<String> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    value.get("intentId").and_then(Value::as_str).filter(|id| is_identity(id)).map(str::to_string)
}

pub(crate) fn intent_identity(bytes: &[u8]) -> Option<String> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).map(str::to_string)
}

/// Saved citations are the report's section evidence, then each matrix cell's evidence.
pub(crate) fn lookup_report_citation(bytes: &[u8], locate: &ReportLocate) -> CitationLookup {
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else { return CitationLookup::Unavailable };
    let refs = saved_citations(&value);
    let chosen = match locate {
        ReportLocate::Index(index) => usize::try_from(*index).ok().and_then(|index| refs.get(index)),
        ReportLocate::Passage(passage) => {
            let quotes = refs.iter().filter(|item| item.passage_id == *passage).map(|item| item.quote.as_str()).collect::<std::collections::BTreeSet<_>>();
            if quotes.len() > 1 {
                return CitationLookup::Ambiguous;
            }
            refs.iter().find(|item| item.passage_id == *passage)
        }
    };
    let Some(chosen) = chosen else { return CitationLookup::Unavailable };
    if !is_identity(&chosen.paper_id) {
        return CitationLookup::Unavailable;
    }
    CitationLookup::Found(LocatedCitation { paper_id: chosen.paper_id.clone(), quote: chosen.quote.chars().take(4000).collect(), passage_id: chosen.passage_id.clone() })
}

struct SavedCitation {
    paper_id: String,
    quote: String,
    passage_id: String,
}

fn saved_citations(value: &Value) -> Vec<SavedCitation> {
    let mut refs = Vec::new();
    if let Some(sections) = value.get("sections").and_then(Value::as_array) {
        for section in sections {
            push_citations(&mut refs, section.get("evidence"));
        }
    }
    if let Some(cells) = value.get("matrix").and_then(|matrix| matrix.get("cells")).and_then(Value::as_array) {
        for cell in cells {
            push_citations(&mut refs, cell.get("evidence"));
        }
    }
    refs
}

fn push_citations(refs: &mut Vec<SavedCitation>, evidence: Option<&Value>) {
    let Some(items) = evidence.and_then(Value::as_array) else { return };
    for item in items {
        refs.push(SavedCitation {
            paper_id: item.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
            quote: item.get("quote").and_then(Value::as_str).unwrap_or("").to_string(),
            passage_id: item.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        });
    }
}

pub(crate) fn pinned_document_matches(bytes: &[u8], pin: &PinnedPage) -> bool {
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else { return false };
    let Some(document) = value.get("document") else { return false };
    document.get("id").and_then(Value::as_str) == Some(pin.document_id.as_str())
        && document.get("paperId").and_then(Value::as_str) == Some(pin.paper_id.as_str())
        && document.get("fileDigest").and_then(Value::as_str) == Some(pin.digest.as_str())
        && document.get("pages").and_then(Value::as_array).is_some_and(|pages| usize::try_from(pin.page).is_ok_and(|page| pages.len() >= page))
}

pub(crate) fn paper_api_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/papers/{id}"))
}

pub(crate) fn report_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/reports/{id}"))
}

pub(crate) fn report_export_path(id: &str, format: &str) -> Option<String> {
    if !is_identity(id) || !matches!(format, "markdown" | "json") {
        return None;
    }
    Some(format!("/api/reports/{id}/export?format={format}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportExport {
    pub filename: String,
    pub content: String,
    pub mime: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MatrixCell {
    pub id: String,
    pub column: String,
    pub paper_id: String,
    pub page: u32,
    pub kind: String,
    pub quote: String,
    pub note: String,
    pub annotation_id: String,
}

pub(crate) fn matrix_add_request(annotation_id: &str, column: &str) -> Option<Vec<u8>> {
    let column = column.trim();
    if !is_identity(annotation_id) || column.is_empty() || column.chars().count() > 80 || column.chars().any(char::is_control) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "annotationId": annotation_id, "column": column })).ok()
}

pub(crate) fn parse_matrix(bytes: &[u8]) -> Result<Vec<MatrixCell>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid matrix".to_string())?;
    Ok(value.get("cells").and_then(Value::as_array).map(|items| items.iter().filter_map(matrix_cell).take(80).collect()).unwrap_or_default())
}

fn matrix_cell(value: &Value) -> Option<MatrixCell> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let column = value.get("column").and_then(Value::as_str).map(str::trim).filter(|column| !column.is_empty() && column.chars().count() <= 80)?;
    let annotation = value.get("annotation")?;
    let paper_id = annotation.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let page = annotation.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let kind = annotation.get("kind").and_then(Value::as_str).filter(|kind| *kind == "highlight" || *kind == "figure")?;
    let clip = |key| annotation.get(key).and_then(Value::as_str).map(str::trim).unwrap_or("").chars().take(400).collect::<String>();
    let annotation_id = annotation.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    Some(MatrixCell { id: id.to_string(), column: column.to_string(), paper_id: paper_id.to_string(), page, kind: kind.to_string(), quote: clip("quote"), note: clip("note"), annotation_id })
}

pub(crate) fn numeric_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/numeric?annotationId={id}"))
}

pub(crate) fn numeric_extract_request(id: &str) -> Option<Vec<u8>> {
    if !is_identity(id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "annotationId": id })).ok()
}

pub(crate) fn numeric_report_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/numeric/assessments/{id}/report"))
}

pub(crate) fn numeric_reference_report_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/numeric/references/{id}/report"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericReport {
    pub title: String,
    pub sections: Vec<(String, String)>,
}

pub(crate) fn parse_numeric_report(bytes: &[u8]) -> Result<NumericReport, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid report".to_string())?;
    let title = value.get("title").and_then(Value::as_str).map(str::trim).filter(|title| !title.is_empty()).map(|title| title.chars().take(200).collect()).ok_or_else(|| "Invalid report".to_string())?;
    let sections = value.get("sections").and_then(Value::as_array).map(|items| {
        items.iter().filter_map(|item| {
            let heading = item.get("heading").and_then(Value::as_str).map(str::trim).filter(|heading| !heading.is_empty()).map(|heading| heading.chars().take(200).collect::<String>())?;
            let content = item.get("content").and_then(Value::as_str).unwrap_or("").trim().chars().take(4000).collect::<String>();
            Some((heading, content))
        }).take(8).collect()
    }).unwrap_or_default();
    Ok(NumericReport { title, sections })
}

pub(crate) fn numeric_freeze_request(id: &str) -> Option<Vec<u8>> {
    if !is_identity(id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "assessmentId": id })).ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericValue {
    pub id: String,
    pub metric: String,
    pub condition: String,
    pub series: String,
    pub statistic: String,
    pub detail: String,
    pub unit: String,
    pub raw_text: String,
    pub value: String,
    pub source: String,
    pub method: String,
    pub extraction_id: String,
    pub ticks: String,
    pub scale: String,
    pub multiplier: String,
    pub pixel: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericReference {
    pub id: String,
    pub value: NumericValue,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ExtractionAnchor {
    pub id: String,
    pub document_id: String,
    pub file_digest: String,
    pub page: u32,
    pub verification: String,
    pub rects: Vec<PdfRegion>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NumericExtraction {
    pub id: String,
    pub classification: String,
    pub status: String,
    pub region_text: String,
    pub page_text: String,
    pub ocr_status: String,
    pub ocr_text: String,
    pub source: Option<ExtractionAnchor>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericAssessment {
    pub id: String,
    pub status: String,
    pub issues: Vec<String>,
    pub candidates: Vec<NumericValue>,
    pub cross_check: String,
    pub caption_axis: String,
    pub grade: String,
    pub extraction_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NumericSnapshot {
    pub status: String,
    pub classification: String,
    pub region_text: String,
    pub page_text: String,
    pub ocr_text: String,
    pub issues: Vec<String>,
    pub assessment_id: String,
    pub candidates: Vec<NumericValue>,
    pub references: Vec<NumericReference>,
    pub extractions: Vec<NumericExtraction>,
    pub assessments: Vec<NumericAssessment>,
}

pub(crate) fn numeric_source_key(source: &str) -> Option<&'static str> {
    match source {
        "figure" => Some("paper.numeric.figure"),
        "caption" => Some("paper.numeric.caption"),
        "table" => Some("paper.numeric.table"),
        "text" => Some("paper.numeric.text_source"),
        _ => None,
    }
}

pub(crate) fn numeric_method_key(method: &str) -> Option<&'static str> {
    match method {
        "manual" => Some("paper.numeric.manual"),
        "native_text" => Some("paper.numeric.native_text"),
        "ocr" => Some("paper.numeric.ocr_method"),
        "visual" => Some("paper.numeric.visual"),
        "pixel_calibration" => Some("paper.numeric.pixel_method"),
        _ => None,
    }
}

pub(crate) fn numeric_status_key(status: &str) -> Option<&'static str> {
    match status {
        "numeric_ready" => Some("paper.numeric.ready"),
        "needs_review" => Some("paper.numeric.review"),
        "qualitative_only" => Some("paper.numeric.trend"),
        "unavailable" => Some("paper.numeric.unavailable"),
        "blocked" => Some("paper.numeric.blocked"),
        _ => None,
    }
}

pub(crate) fn numeric_check_key(status: &str) -> Option<&'static str> {
    match status {
        "not_checked" => Some("paper.numeric.check.none"),
        "no_conflict" => Some("paper.numeric.check.clear"),
        "conflict" => Some("paper.numeric.check.conflict"),
        _ => None,
    }
}

pub(crate) fn numeric_grade_key(level: &str) -> Option<&'static str> {
    match level {
        "low" => Some("paper.numeric.grade.low"),
        "medium" => Some("paper.numeric.grade.medium"),
        "unknown" => Some("paper.numeric.grade.unknown"),
        _ => None,
    }
}

pub(crate) fn numeric_classification_key(classification: &str) -> Option<&'static str> {
    match classification {
        "native" => Some("paper.numeric.native"),
        "mixed" => Some("paper.numeric.mixed"),
        "image_based" => Some("paper.numeric.image"),
        "uncertain" => Some("paper.numeric.uncertain"),
        _ => None,
    }
}

pub(crate) fn numeric_issue_key(issue: &str) -> Option<&'static str> {
    match issue {
        "semantic_identity_missing" => Some("paper.numeric.issue.identity_missing"),
        "semantic_identity_unconfirmed" => Some("paper.numeric.issue.identity_unconfirmed"),
        "unit_missing" => Some("paper.numeric.issue.unit_missing"),
        "unit_unconfirmed" => Some("paper.numeric.issue.unit_unconfirmed"),
        "transcription_unconfirmed" => Some("paper.numeric.issue.transcription"),
        "explicit_review_required" => Some("paper.numeric.issue.review"),
        "numeric_value_missing" => Some("paper.numeric.issue.value_missing"),
        "raw_value_mismatch" => Some("paper.numeric.issue.raw_mismatch"),
        "axis_calibration_missing" => Some("paper.numeric.issue.axis_missing"),
        "point_pixel_missing" => Some("paper.numeric.issue.pixel_missing"),
        "value_not_calibrated_point" => Some("paper.numeric.issue.not_calibrated"),
        "invalid_correction_target" => Some("paper.numeric.issue.correction"),
        "source_conflict" => Some("paper.numeric.issue.conflict"),
        "semantic_identity_mismatch" => Some("paper.numeric.issue.mismatch"),
        "insufficient_ticks" => Some("paper.numeric.issue.ticks"),
        "ambiguous_scale" => Some("paper.numeric.issue.scale"),
        "axis_unit_unconfirmed" => Some("paper.numeric.issue.axis_unit"),
        "axis_multiplier_unconfirmed" => Some("paper.numeric.issue.multiplier"),
        "axis_geometry_inconsistent" => Some("paper.numeric.issue.geometry"),
        "declared_scale_inconsistent" => Some("paper.numeric.issue.declared_scale"),
        "point_outside_axis" => Some("paper.numeric.issue.outside"),
        "tick_transcription_unconfirmed" => Some("paper.numeric.issue.tick_transcription"),
        "tick_transcription_mismatch" => Some("paper.numeric.issue.tick_mismatch"),
        "tick_geometry_degenerate" => Some("paper.numeric.issue.tick_geometry"),
        "tick_values_not_monotonic" => Some("paper.numeric.issue.monotonic"),
        "reproduction_output_not_reference" => Some("paper.numeric.issue.reproduction"),
        _ => None,
    }
}

pub(crate) fn parse_numeric_snapshot(bytes: &[u8]) -> Result<NumericSnapshot, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid values".to_string())?;
    let assessments = numeric_assessments(value.get("assessments"));
    let latest = assessments.last();
    let status = latest.and_then(|item| numeric_status_key(&item.status).map(|_| item.status.clone())).unwrap_or_default();
    let issues = latest.map(|item| item.issues.clone()).unwrap_or_default();
    let candidates = latest.map(|item| item.candidates.clone()).unwrap_or_default();
    let assessment_id = latest.map(|item| item.id.clone()).unwrap_or_default();
    let references = value
        .get("references")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(numeric_reference).take(16).collect())
        .unwrap_or_default();
    let extractions = numeric_extractions(value.get("extractions"));
    let extraction = extractions.last();
    let classification = extraction.map(|item| item.classification.clone()).unwrap_or_default();
    let region_text = extraction.map(|item| item.region_text.clone()).unwrap_or_default();
    let page_text = extraction.map(|item| item.page_text.clone()).unwrap_or_default();
    let ocr_text = extraction.map(|item| item.ocr_text.clone()).unwrap_or_default();
    Ok(NumericSnapshot { status, classification, region_text, page_text, ocr_text, issues, assessment_id, candidates, references, extractions, assessments })
}

fn numeric_assessments(value: Option<&Value>) -> Vec<NumericAssessment> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    items.iter().skip(items.len().saturating_sub(16)).map(|row| {
        let id = row.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
        let assessment = row.get("assessment");
        let status = assessment.and_then(|item| item.get("status")).and_then(Value::as_str).unwrap_or("").trim().chars().take(40).collect::<String>();
        let cross_check = check_status(assessment.and_then(|item| item.get("crossCheck")));
        let caption_axis = check_status(assessment.and_then(|item| item.get("captionAxisCrossCheck")));
        let grade = assessment.and_then(|item| item.get("confidence")).and_then(|item| item.get("level")).and_then(Value::as_str).unwrap_or("").trim().chars().take(16).collect::<String>();
        let extraction_id = row.get("extractionId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
        let superseded = assessment
            .and_then(|item| item.get("supersededIds"))
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect::<Vec<_>>())
            .unwrap_or_default();
        let candidates = row
            .get("evidence")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter(|item| item.get("id").and_then(Value::as_str).is_none_or(|id| !superseded.iter().any(|saved| saved == id))).filter_map(numeric_value).take(16).collect())
            .unwrap_or_default();
        let mut issues = Vec::new();
        if let Some(listed) = assessment.and_then(|item| item.get("issues")).and_then(Value::as_array) {
            for issue in listed.iter().filter_map(Value::as_str) {
                if numeric_issue_key(issue).is_some() && !issues.iter().any(|saved: &String| saved == issue) && issues.len() < 12 {
                    issues.push(issue.to_string());
                }
            }
        }
        NumericAssessment { id, status, issues, candidates, cross_check, caption_axis, grade, extraction_id }
    }).collect()
}

pub(crate) fn kept_record_index(found: Option<usize>, previous: Option<usize>, len: usize, known_id: bool) -> Option<usize> {
    if known_id { found.filter(|index| *index < len) } else { previous.filter(|index| *index < len) }
}

pub(crate) fn numeric_result_indexes(items: &[NumericAssessment]) -> Vec<usize> {
    let mut chosen = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let key = numeric_result_key(item, index);
        if let Some(slot) = chosen.iter_mut().find(|(saved, _)| saved == &key) {
            slot.1 = index;
        } else {
            chosen.push((key, index));
        }
    }
    chosen.into_iter().map(|(_, index)| index).collect()
}

fn numeric_result_key(item: &NumericAssessment, index: usize) -> String {
    let Some(value) = item.candidates.first() else { return numeric_result_fallback(item, index) };
    if value.metric.is_empty() || value.condition.is_empty() || value.series.is_empty() || value.statistic.is_empty() || value.unit.is_empty() {
        return numeric_result_fallback(item, index);
    }
    format!("{}|{}|{}|{}|{}", value.metric, value.condition, value.series, value.statistic, value.unit)
}

fn numeric_result_fallback(item: &NumericAssessment, index: usize) -> String {
    if item.id.is_empty() { format!("row:{index}") } else { format!("id:{}", item.id) }
}

fn check_status(value: Option<&Value>) -> String {
    let status = value.and_then(|item| item.get("status")).and_then(Value::as_str).unwrap_or("");
    numeric_check_key(status).map(|_| status.to_string()).unwrap_or_default()
}

fn numeric_extractions(value: Option<&Value>) -> Vec<NumericExtraction> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    items.iter().take(16).filter_map(|item| {
        let result = item.get("result")?;
        let clip = |key: &str, limit: usize| result.get(key).and_then(Value::as_str).unwrap_or("").trim().chars().take(limit).collect::<String>();
        let classification = result.get("classification").and_then(Value::as_str).unwrap_or("");
        let classification = numeric_classification_key(classification).map(|_| classification.to_string()).unwrap_or_default();
        let ocr = result.get("ocr");
        let ocr_text = |limit: usize| ocr.and_then(|ocr| ocr.get("text")).and_then(Value::as_str).unwrap_or("").trim().chars().take(limit).collect::<String>();
        let ocr_status = ocr.and_then(|ocr| ocr.get("status")).and_then(Value::as_str).unwrap_or("").trim().chars().take(40).collect::<String>();
        let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
        Some(NumericExtraction { id, classification, status: clip("status", 40), region_text: clip("nativeRegionText", 4000), page_text: clip("nativePageText", 2000), ocr_status, ocr_text: ocr_text(4000), source: result.get("anchor").and_then(extraction_anchor) })
    }).collect()
}

fn extraction_anchor(value: &Value) -> Option<ExtractionAnchor> {
    let document_id = value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let file_digest = value.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let verification = value.get("verification").and_then(Value::as_str).filter(|text| *text == "pdf-region" || *text == "page-only").unwrap_or("").to_string();
    Some(ExtractionAnchor { id, document_id, file_digest, page, verification, rects: page_regions(value.get("rects")) })
}

fn numeric_reference(item: &Value) -> Option<NumericReference> {
    let value = numeric_value(item.get("reference").unwrap_or(item))?;
    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    Some(NumericReference { id, value })
}

fn numeric_value(item: &Value) -> Option<NumericValue> {
    let identity = item.get("identity")?;
    let clip = |key: &str| identity.get(key).and_then(Value::as_str).unwrap_or("").trim().chars().take(200).collect::<String>();
    let metric = clip("metric");
    let condition = clip("condition");
    let series = clip("series");
    let statistic = clip("statistic");
    let detail = [condition.clone(), series.clone(), statistic.clone()].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ");
    let unit = clip("unit");
    let raw_text = item.get("rawText").and_then(Value::as_str).unwrap_or("").trim().chars().take(400).collect::<String>();
    let value = item.get("value").and_then(number_text).unwrap_or_default();
    if metric.is_empty() && value.is_empty() && raw_text.is_empty() {
        return None;
    }
    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let source = known_token(item.get("sourceKind"), &["figure", "caption", "table", "text"]);
    let method = known_token(item.get("method"), &["manual", "native_text", "ocr", "visual", "pixel_calibration"]);
    let extraction_id = item.get("extractionId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let (ticks, scale, multiplier, pixel) = axis_fields(item.get("axis"));
    Some(NumericValue { id, metric, condition, series, statistic, detail, unit, raw_text, value, source, method, extraction_id, ticks, scale, multiplier, pixel })
}

fn known_token(value: Option<&Value>, allowed: &[&str]) -> String {
    value.and_then(Value::as_str).filter(|token| allowed.contains(token)).unwrap_or("").to_string()
}

fn axis_fields(axis: Option<&Value>) -> (String, String, String, String) {
    let Some(axis) = axis else { return (String::new(), String::new(), String::new(), String::new()) };
    let scale = known_token(axis.get("scale"), &["auto", "linear", "log"]);
    let multiplier = axis.get("multiplier").and_then(number_text).unwrap_or_default();
    let pixel = axis.get("pixel").and_then(number_text).unwrap_or_default();
    let mut ticks = String::new();
    if let Some(items) = axis.get("ticks").and_then(Value::as_array) {
        for tick in items.iter().take(100) {
            let pixel = tick.get("pixel").and_then(number_text).unwrap_or_default();
            let raw = tick.get("rawText").and_then(Value::as_str).unwrap_or("").trim();
            if pixel.is_empty() || raw.is_empty() || raw.chars().count() > 100 {
                continue;
            }
            if !ticks.is_empty() {
                ticks.push('\n');
            }
            ticks.push_str(&pixel);
            ticks.push(',');
            ticks.push_str(raw);
            if ticks.chars().count() > 4000 {
                break;
            }
        }
    }
    (ticks, scale, multiplier, pixel)
}

fn number_text(value: &Value) -> Option<String> {
    let number = value.as_number()?;
    if let Some(integer) = number.as_i64() {
        return Some(integer.to_string());
    }
    let float = number.as_f64().filter(|number| number.is_finite())?;
    Some(format!("{float}"))
}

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

pub(crate) fn parse_report_export(bytes: &[u8]) -> Result<ReportExport, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid export".to_string())?;
    let filename = value.get("filename").and_then(Value::as_str).map(str::trim).filter(|name| !name.is_empty() && name.len() <= 80 && !name.chars().any(|character| character.is_control() || character == '/' || character == '\\')).ok_or_else(|| "Invalid export".to_string())?;
    let mime = value.get("mime").and_then(Value::as_str).filter(|mime| *mime == "text/markdown" || *mime == "application/json").ok_or_else(|| "Invalid export".to_string())?;
    let content = value.get("content").and_then(Value::as_str).unwrap_or("");
    Ok(ReportExport { filename: filename.to_string(), content: content.to_string(), mime: mime.to_string() })
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn study_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/studies/{id}"))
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

fn pdf_region(value: &Value) -> Option<PdfRegion> {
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

fn pages_of(document: &Value) -> Vec<PdfPageText> {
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportCitation {
    pub paper_id: String,
    pub passage_id: String,
    pub quote: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportSectionView {
    pub heading: String,
    pub content: String,
    pub quotes: Vec<ReportCitation>,
    pub paper_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReportCellStatus {
    Supported,
    Missing,
    Conflict,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportColumn {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportMatrixCell {
    pub paper_id: String,
    pub column_id: String,
    pub value: String,
    pub status: ReportCellStatus,
    pub quotes: Vec<String>,
    pub passage_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportMatrix {
    pub columns: Vec<ReportColumn>,
    pub cells: Vec<ReportMatrixCell>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportRevision {
    pub version: u32,
    pub reason: String,
    pub value: String,
    pub status: ReportCellStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportMatrixState {
    pub matrix: Option<ReportMatrix>,
    pub revisions: Vec<ReportRevision>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportView {
    pub id: String,
    pub title: String,
    pub limitations: String,
    pub sections: Vec<ReportSectionView>,
    pub matrix: Option<ReportMatrix>,
    pub experiments: Vec<ReportExperiment>,
    pub intent_id: String,
    pub pages: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExperimentStatus {
    Passed,
    Failed,
    Blocked,
    NotRun,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ExperimentFile {
    pub path: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportExperiment {
    pub title: String,
    pub status: ExperimentStatus,
    pub expected: String,
    pub observed: String,
    pub limitations: String,
    pub quotes: Vec<ReportCitation>,
    pub paper_ids: Vec<String>,
    pub commands: Vec<String>,
    pub files: Vec<ExperimentFile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StudyFinding {
    pub text: String,
    pub quotes: Vec<ReportCitation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StudyAction {
    Read,
    Search,
    Note,
    Finalize,
}

impl StudyAction {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Read => "paper.study.read",
            Self::Search => "paper.study.search",
            Self::Note => "paper.study.note",
            Self::Finalize => "paper.study.submit",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StudyStep {
    pub action: StudyAction,
    pub page: Option<u32>,
    pub query: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StudyBudget {
    pub used: u32,
    pub limit: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StudyView {
    pub id: String,
    pub question: String,
    pub gaps: Vec<String>,
    pub findings: Vec<StudyFinding>,
    pub report: Option<ReportView>,
    pub paper_ids: Vec<String>,
    pub intent_id: String,
    pub steps: Vec<StudyStep>,
    pub budget: StudyBudget,
}

/// One research step, in the order the study recorded it.
pub(crate) fn study_step_line(action: &str, page: Option<&str>, query: &str) -> String {
    let mut line = action.to_string();
    if let Some(page) = page {
        line.push_str(" — ");
        line.push_str(page);
    }
    if !query.is_empty() {
        line.push_str(": ");
        line.push_str(query);
    }
    line
}

pub(crate) fn matrix_missing_request(paper_id: &str, column_id: &str, reason: &str) -> Option<Vec<u8>> {
    let column_id = column_id.trim();
    if !is_identity(paper_id) || column_id.is_empty() || column_id.chars().count() > 40 || column_id.chars().any(char::is_control) || reason.chars().count() > 2000 {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({
        "cell": { "paperId": paper_id, "columnId": column_id, "value": "", "status": "missing", "evidence": [] },
        "reason": reason
    })).ok()
}

pub(crate) fn matrix_value_request(paper_id: &str, column_id: &str, value: &str, quotes: &[String], passages: &[String], conflict: bool, reason: &str) -> Option<Vec<u8>> {
    let column_id = column_id.trim();
    let value = value.trim();
    let mut evidence = Vec::new();
    let mut chosen = Vec::new();
    for (index, quote) in quotes.iter().enumerate() {
        let quote = quote.trim();
        if quote.is_empty() || evidence.iter().any(|saved: &String| saved == quote) { continue; }
        let passage = passages.get(index).map(String::as_str).unwrap_or("").trim();
        if !passage.is_empty() && !is_identity(passage) { return None; }
        evidence.push(quote.to_string());
        chosen.push(passage.to_string());
    }
    if !is_identity(paper_id) || column_id.is_empty() || column_id.chars().count() > 40 || column_id.chars().any(char::is_control) || value.is_empty() || value.chars().count() > 4000 || reason.chars().count() > 2000 || evidence.is_empty() || (conflict && evidence.len() < 2) {
        return None;
    }
    let evidence: Vec<Value> = evidence.iter().zip(chosen).map(|(quote, passage)| {
        let mut item = serde_json::json!({ "paperId": paper_id, "quote": quote });
        if !passage.is_empty() { item["passageId"] = Value::from(passage); }
        item
    }).collect();
    serde_json::to_vec(&serde_json::json!({
        "cell": { "paperId": paper_id, "columnId": column_id, "value": value, "status": if conflict { "conflict" } else { "supported" }, "evidence": evidence },
        "reason": reason
    })).ok()
}

pub(crate) fn matrix_quote_request(paper_id: &str, column_id: &str, value: &str, quotes: &[String], replacement: &str, conflict: bool, reason: &str) -> Option<Vec<u8>> {
    let replacement = replacement.trim();
    if replacement.is_empty() || replacement.chars().count() > 4000 {
        return None;
    }
    let mut next = vec![replacement.to_string()];
    for quote in quotes {
        let quote = quote.trim();
        if quote.is_empty() || next.iter().any(|saved| saved == quote) {
            continue;
        }
        next.push(quote.to_string());
    }
    matrix_value_request(paper_id, column_id, value, &next, &[], conflict, reason)
}

pub(crate) fn report_matrix_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/reports/{id}/matrix"))
}

pub(crate) fn parse_report_matrix_state(bytes: &[u8]) -> Result<ReportMatrixState, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid matrix".to_string())?;
    let mut revisions = value
        .get("revisions")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(report_revision).take(40).collect::<Vec<_>>())
        .unwrap_or_default();
    revisions.sort_by_key(|revision| revision.version);
    revisions.dedup_by_key(|revision| revision.version);
    Ok(ReportMatrixState { matrix: value.get("matrix").and_then(report_matrix), revisions })
}

fn report_revision(value: &Value) -> Option<ReportRevision> {
    let version = value.get("version").and_then(Value::as_u64).and_then(|version| u32::try_from(version).ok()).filter(|version| *version >= 1)?;
    let cell = value.get("cell")?;
    let status = match cell.get("status").and_then(Value::as_str) {
        Some("supported") => ReportCellStatus::Supported,
        Some("missing") => ReportCellStatus::Missing,
        Some("conflict") => ReportCellStatus::Conflict,
        _ => return None,
    };
    let value_text = cell.get("value").and_then(Value::as_str).unwrap_or("").trim().chars().take(4000).collect::<String>();
    let reason = value.get("reason").and_then(Value::as_str).unwrap_or("").trim().chars().take(2000).collect::<String>();
    Some(ReportRevision { version, reason, value: value_text, status })
}

pub(crate) fn parse_report(bytes: &[u8]) -> Result<ReportView, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid report".to_string())?;
    report_from_value(&value).ok_or_else(|| "Invalid report".to_string())
}

pub(crate) fn parse_study(bytes: &[u8]) -> Result<StudyView, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid study".to_string())?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid study".to_string())?;
    let question = value.get("question").and_then(Value::as_str).filter(|question| !question.is_empty()).ok_or_else(|| "Invalid study".to_string())?;
    Ok(StudyView {
        id: id.to_string(),
        question: question.to_string(),
        gaps: string_list(value.get("gaps")),
        findings: value
            .get("findings")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(study_finding).take(40).collect())
            .unwrap_or_default(),
        report: value.get("report").and_then(report_from_value),
        paper_ids: paper_id_list(value.get("paperIds")),
        intent_id: value.get("intentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        steps: value.get("steps").and_then(Value::as_array).map(|items| items.iter().filter_map(study_step).take(24).collect()).unwrap_or_default(),
        budget: study_budget(value.get("budget")),
    })
}

fn study_step(value: &Value) -> Option<StudyStep> {
    let action = match value.get("action").and_then(Value::as_str) {
        Some("read") => StudyAction::Read,
        Some("search") => StudyAction::Search,
        Some("note") => StudyAction::Note,
        Some("finalize") => StudyAction::Finalize,
        _ => return None,
    };
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| (1..=10_000).contains(page));
    let query = value.get("query").and_then(Value::as_str).unwrap_or("").trim().chars().take(500).collect();
    Some(StudyStep { action, page, query })
}

fn study_budget(value: Option<&Value>) -> StudyBudget {
    let number = |key: &str, max: u32| value.and_then(|budget| budget.get(key)).and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).filter(|count| *count <= max);
    StudyBudget { used: number("used", 24).unwrap_or(0), limit: number("limit", 24).filter(|limit| *limit >= 1).unwrap_or(24) }
}

fn study_finding(value: &Value) -> Option<StudyFinding> {
    let text = value.get("text").and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty())?;
    Some(StudyFinding { text: text.chars().take(4000).collect(), quotes: citation_list(value.get("evidence")) })
}

fn report_experiment(value: &Value) -> Option<ReportExperiment> {
    let title = value.get("title").and_then(Value::as_str).map(str::trim).filter(|title| !title.is_empty() && title.chars().count() <= 200)?;
    let status = match value.get("status").and_then(Value::as_str) {
        Some("passed") => ExperimentStatus::Passed,
        Some("failed") => ExperimentStatus::Failed,
        Some("blocked") => ExperimentStatus::Blocked,
        Some("not-run") => ExperimentStatus::NotRun,
        _ => return None,
    };
    let clip = |key: &str, limit: usize| value.get(key).and_then(Value::as_str).unwrap_or("").trim().chars().take(limit).collect::<String>();
    let commands = value.get("commands").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| item.as_str().map(str::trim).filter(|command| !command.is_empty()).map(|command| command.chars().take(2000).collect::<String>())).take(12).collect()).unwrap_or_default();
    let files = value.get("files").and_then(Value::as_array).map(|items| items.iter().filter_map(|item| {
        let path = item.get("path").and_then(Value::as_str).map(str::trim).filter(|path| !path.is_empty() && path.chars().count() <= 200 && !path.chars().any(char::is_control))?;
        let content = item.get("content").and_then(Value::as_str).unwrap_or("").chars().take(4000).collect::<String>();
        Some(ExperimentFile { path: path.to_string(), content })
    }).take(12).collect()).unwrap_or_default();
    Some(ReportExperiment { title: title.to_string(), status, expected: clip("expected", 4000), observed: clip("observed", 12000), limitations: clip("limitations", 4000), quotes: citation_list(value.get("evidence")), paper_ids: paper_id_list(value.get("paperIds")), commands, files })
}

fn citation_list(value: Option<&Value>) -> Vec<ReportCitation> {
    value.and_then(Value::as_array).map(|items| {
        items.iter().take(8).map(|item| {
            let quote = item.get("quote").and_then(Value::as_str).map(str::trim).unwrap_or("").chars().take(4000).collect();
            let paper_id = item.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            let passage_id = item.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
            ReportCitation { paper_id, passage_id, quote }
        }).collect()
    }).unwrap_or_default()
}

pub(crate) fn study_continuation(study: &StudyView) -> Value {
    serde_json::json!({ "paperIds": study.paper_ids, "fullText": true, "studyId": study.id })
}

fn report_from_value(value: &Value) -> Option<ReportView> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
    let sections = value
        .get("sections")
        .and_then(Value::as_array)
        .map(|sections| {
            sections
                .iter()
                .filter_map(|section| {
                    let heading = section.get("heading").and_then(Value::as_str).filter(|heading| !heading.is_empty())?;
                    let content = section.get("content").and_then(Value::as_str).unwrap_or("").to_string();
                    let quotes = citation_list(section.get("evidence"));
                    Some(ReportSectionView { heading: heading.to_string(), content, quotes, paper_ids: paper_id_list(section.get("paperIds")) })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(ReportView {
        id: id.to_string(),
        title: title.to_string(),
        limitations: value.get("limitations").and_then(Value::as_str).unwrap_or("").to_string(),
        sections,
        matrix: value.get("matrix").and_then(report_matrix),
        experiments: value.get("experiments").and_then(Value::as_array).map(|items| items.iter().filter_map(report_experiment).take(12).collect()).unwrap_or_default(),
        intent_id: value.get("intentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        pages: value.get("presentation").and_then(Value::as_str) == Some("pages"),
    })
}

pub(crate) fn evidence_request(intent_id: &str, paper_id: &str, quote: &str, passage_id: &str) -> Option<Vec<u8>> {
    let quote = quote.trim();
    if !is_identity(intent_id) || !is_identity(paper_id) || quote.is_empty() || quote.chars().count() > 4000 || (!passage_id.is_empty() && !is_identity(passage_id)) {
        return None;
    }
    let mut body = serde_json::json!({ "intentId": intent_id, "paperId": paper_id, "quote": quote });
    if !passage_id.is_empty() {
        body["passageId"] = serde_json::Value::from(passage_id);
    }
    serde_json::to_vec(&body).ok()
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EvidenceChoices {
    pub places: Vec<QuoteFocus>,
    pub total: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EvidenceContext {
    pub heading: String,
    pub before: String,
    pub quote: String,
    pub after: String,
    pub page_only: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EvidenceLocated {
    pub place: EvidencePlace,
    pub context: EvidenceContext,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EvidencePlace {
    One(QuoteFocus),
    Choices(EvidenceChoices),
}

pub(crate) fn parse_evidence_place(bytes: &[u8]) -> Option<EvidenceLocated> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    let clip = |key: &str, limit: usize| value.get(key).and_then(Value::as_str).unwrap_or("").chars().take(limit).collect::<String>();
    let context = EvidenceContext {
        heading: clip("heading", 200),
        before: clip("before", 500),
        quote: clip("quote", 4000),
        after: clip("after", 500),
        page_only: value.get("pdf").and_then(|pdf| pdf.get("verification")).and_then(Value::as_str) == Some("page-text-match"),
    };
    let pdf = value.get("pdf")?;
    if let Some(candidates) = pdf.get("candidates").and_then(Value::as_array).filter(|items| !items.is_empty()) {
        let choices = candidates.iter().filter_map(evidence_focus).take(64).collect::<Vec<_>>();
        if !choices.is_empty() {
            let counted = pdf.get("candidateCount").and_then(Value::as_u64).and_then(|total| usize::try_from(total).ok()).unwrap_or(choices.len());
            return Some(EvidenceLocated { place: EvidencePlace::Choices(EvidenceChoices { total: counted.max(choices.len()), places: choices }), context });
        }
    }
    let pages = pdf.get("pages").and_then(Value::as_array)?;
    let focuses = pages.iter().filter_map(|page| page.as_u64().and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1).map(|page| QuoteFocus { page, start: 0, end: 0, rects: Vec::new() })).take(64).collect::<Vec<_>>();
    if focuses.len() > 1 {
        let total = focuses.len();
        return Some(EvidenceLocated { place: EvidencePlace::Choices(EvidenceChoices { places: focuses, total }), context });
    }
    let mut focus = focuses.first()?.clone();
    if let Some(anchor) = pdf.get("anchor") {
        if let Some(located) = evidence_focus(anchor) {
            focus = located;
        }
    }
    if focus.rects.is_empty() {
        focus.rects = evidence_rects(pdf);
    }
    Some(EvidenceLocated { place: EvidencePlace::One(focus), context })
}

pub(crate) fn evidence_match(focus: &QuoteFocus) -> bool {
    focus.end > focus.start || !focus.rects.is_empty()
}

fn evidence_focus(value: &Value) -> Option<QuoteFocus> {
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let start = value.get("start").and_then(Value::as_u64).and_then(|start| usize::try_from(start).ok()).unwrap_or(0);
    let end = value.get("end").and_then(Value::as_u64).and_then(|end| usize::try_from(end).ok()).unwrap_or(0);
    Some(QuoteFocus { page, start, end: if end > start { end } else { 0 }, rects: evidence_rects(value) })
}

fn evidence_rects(value: &Value) -> Vec<PdfRegion> {
    value.get("rects").and_then(Value::as_array).map(|items| items.iter().filter_map(pdf_region).take(100).collect()).unwrap_or_default()
}

fn report_matrix(value: &Value) -> Option<ReportMatrix> {
    let mut columns = Vec::new();
    for item in value.get("columns").and_then(Value::as_array).into_iter().flatten().take(8) {
        let Some(id) = item.get("id").and_then(Value::as_str).map(str::trim).filter(|id| !id.is_empty() && id.chars().count() <= 40 && !id.chars().any(char::is_control)) else { continue };
        let Some(label) = item.get("label").and_then(Value::as_str).map(str::trim).filter(|label| !label.is_empty() && label.chars().count() <= 100 && !label.chars().any(char::is_control)) else { continue };
        if columns.iter().any(|column: &ReportColumn| column.id == id) {
            continue;
        }
        columns.push(ReportColumn { id: id.to_string(), label: label.to_string() });
    }
    if columns.is_empty() {
        return None;
    }
    let mut cells = Vec::new();
    for item in value.get("cells").and_then(Value::as_array).into_iter().flatten().take(40) {
        let Some(cell) = report_matrix_cell(item, &columns) else { continue };
        if cells.iter().any(|saved: &ReportMatrixCell| saved.paper_id == cell.paper_id && saved.column_id == cell.column_id) {
            continue;
        }
        cells.push(cell);
    }
    Some(ReportMatrix { columns, cells })
}

fn report_matrix_cell(value: &Value, columns: &[ReportColumn]) -> Option<ReportMatrixCell> {
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let column_id = value.get("columnId").and_then(Value::as_str).filter(|id| columns.iter().any(|column| column.id == *id))?;
    let status = match value.get("status").and_then(Value::as_str) {
        Some("supported") => ReportCellStatus::Supported,
        Some("missing") => ReportCellStatus::Missing,
        Some("conflict") => ReportCellStatus::Conflict,
        _ => return None,
    };
    let mut quotes = Vec::new();
    let mut passage_ids = Vec::new();
    for item in value.get("evidence").and_then(Value::as_array).into_iter().flatten().take(8) {
        let Some(quote) = item.get("quote").and_then(Value::as_str).map(str::trim).filter(|quote| !quote.is_empty()).map(|quote| quote.chars().take(4000).collect::<String>()) else { continue };
        passage_ids.push(item.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string());
        quotes.push(quote);
    }
    let value_text = value.get("value").and_then(Value::as_str).unwrap_or("").trim().chars().take(4000).collect::<String>();
    let (value_text, quotes, passage_ids) = if status == ReportCellStatus::Missing {
        (String::new(), Vec::new(), Vec::new())
    } else if value_text.is_empty() || quotes.is_empty() || (status == ReportCellStatus::Conflict && quotes.len() < 2) {
        return None;
    } else {
        (value_text, quotes, passage_ids)
    };
    Some(ReportMatrixCell { paper_id: paper_id.to_string(), column_id: column_id.to_string(), value: value_text, status, quotes, passage_ids })
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().filter(|text| !text.is_empty()).map(str::to_string)).collect())
        .unwrap_or_default()
}

pub(crate) fn parse_library(bytes: &[u8]) -> Result<LibrarySnapshot, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid library".to_string())?;
    let papers = value
        .get("papers")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(paper_from_value).collect::<Vec<_>>())
        .unwrap_or_default();
    let results = super::result_index::index_results(&papers, value.get("intents"), value.get("reports"), value.get("studies"));
    Ok(LibrarySnapshot {
        papers,
        reports: named_list(value.get("reports"), "title", |item| item.get("createdAt").and_then(Value::as_str).unwrap_or("").to_string(), |item| item.get("intentId").and_then(Value::as_str).filter(|id| is_identity(id)).map(|id| vec![id.to_string()]).unwrap_or_default()),
        studies: named_list(value.get("studies"), "question", |item| item.get("createdAt").and_then(Value::as_str).unwrap_or("").to_string(), |item| paper_id_list(item.get("paperIds"))),
        discoveries: discovery_summaries(value.get("discoveries")),
        favorites: favorite_list(value.get("favorites")),
        questions: value.get("intents").and_then(Value::as_array).map(|items| items.iter().filter_map(research_question).take(40).collect()).unwrap_or_default(),
        bundles: value.get("bundles").and_then(Value::as_array).map(|items| items.iter().filter_map(bundle_summary).collect()).unwrap_or_default(),
        results,
        matrix_count: value.get("matrixCount").and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).unwrap_or(0),
    })
}

pub(crate) fn bundle_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/research/bundles/{id}"))
}

pub(crate) fn parse_bundle(bytes: &[u8]) -> Result<BundleDetail, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid bundle".to_string())?;
    bundle_detail(&value).ok_or_else(|| "Invalid bundle".to_string())
}

fn bundle_summary(value: &Value) -> Option<BundleSummary> {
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

pub(crate) fn pdf_download_targets(detail: &BundleDetail) -> Vec<String> {
    detail
        .resources
        .iter()
        .filter(|resource| resource.kind_key == "paper.bundle.pdf" && detail.pdf_download_ids.iter().any(|id| id == &resource.id))
        .map(|resource| resource.id.clone())
        .collect()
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

fn receipt_text(value: Option<&Value>, limit: usize) -> String {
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
    parts.into_iter().take(80).enumerate().filter_map(|(index, line)| {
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
    let end_line = value.get("endLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= start_line).ok_or_else(|| "Invalid source".to_string())?;
    let total_lines = value.get("totalLines").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= end_line).ok_or_else(|| "Invalid source".to_string())?;
    let next_line = value.get("nextLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line > end_line);
    let start = value.get("start").and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok());
    let next_start = value.get("nextStart").and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok());
    let content = value.get("content").and_then(Value::as_str).unwrap_or("");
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

fn source_path(value: Option<&Value>) -> Option<String> {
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

fn identity_list(value: Option<&Value>) -> Vec<String> {
    let mut ids = Vec::new();
    let Some(items) = value.and_then(Value::as_array) else {
        return ids;
    };
    for item in items.iter().take(20) {
        let Some(id) = item.as_str().filter(|id| is_identity(id)) else {
            continue;
        };
        if !ids.iter().any(|saved| saved == id) {
            ids.push(id.to_string());
        }
    }
    ids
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

fn resource_fact(value: &Value) -> ResourceFact {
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

fn resource_kind_key(kind: &str) -> &'static str {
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

pub(crate) fn open_link(url: &str) -> bool {
    url.starts_with("https://") && url.len() <= 2000 && !url.chars().any(char::is_whitespace)
}

/// The official page shown by the web reader's Source control.
/// The first recorded address wins, in the same order as that control, and only an https URL is returned.
pub(crate) fn original_page(html: &str, arxiv: &str, full_text: &str, metadata: &str, local_pdf: bool, pdf_original: &str, pdf_source: &str, page_url: &str) -> String {
    let saved = if local_pdf { [pdf_original, pdf_source].into_iter().find(|url| !url.is_empty()).unwrap_or("") } else { page_url };
    [html, arxiv, full_text, metadata, saved].into_iter().find(|url| !url.is_empty()).filter(|url| open_link(url)).unwrap_or("").to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReadingView {
    Text,
    Pdf,
    Tex,
    Source,
}

impl ReadingView {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Text => "paper.read",
            Self::Pdf => "paper.pdf.title",
            Self::Tex => "paper.texfile.tex",
            Self::Source => "paper.source.url",
        }
    }
}

/// The reader shows saved text for a text citation. A chosen view stays.
/// Otherwise a compiled preview, then a saved PDF, then the saved text.
pub(crate) fn shown_reading(chosen: Option<ReadingView>, tex_preview: bool, pdf_pages: bool, text_citation: bool) -> ReadingView {
    if text_citation {
        return ReadingView::Text;
    }
    if let Some(view) = chosen {
        return view;
    }
    if tex_preview {
        return ReadingView::Tex;
    }
    if pdf_pages { ReadingView::Pdf } else { ReadingView::Text }
}

pub(crate) fn pdf_view_ready(pdf_url: bool, cached: bool, pages: bool) -> bool {
    pdf_url || cached || pages
}

pub(crate) fn pdf_jump_page(typed: &str, count: u32) -> Option<u32> {
    let typed = typed.trim();
    if typed.is_empty() || typed.len() > 6 || !typed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let page = typed.parse().ok()?;
    (count > 0 && page >= 1 && page <= count).then_some(page)
}

fn https_url(value: Option<&Value>) -> String {
    value
        .and_then(Value::as_str)
        .filter(|url| url.starts_with("https://") && url.len() <= 2000 && !url.chars().any(char::is_whitespace))
        .unwrap_or("")
        .to_string()
}

fn research_question(value: &Value) -> Option<ResearchQuestion> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let question = value.get("question").and_then(Value::as_str).map(str::trim).filter(|question| !question.is_empty() && question.chars().count() <= 1000)?;
    Some(ResearchQuestion {
        id: id.to_string(),
        question: question.to_string(),
        paper_ids: paper_id_list(value.get("paperIds")),
        full_text: value.get("fullText").and_then(Value::as_bool).unwrap_or(false),
    })
}

fn paper_id_list(value: Option<&Value>) -> Vec<String> {
    let mut paper_ids = Vec::new();
    if let Some(items) = value.and_then(Value::as_array) {
        for item in items.iter().take(8) {
            let Some(paper_id) = item.as_str().filter(|paper_id| is_identity(paper_id)) else { continue };
            if !paper_ids.iter().any(|saved| saved == paper_id) {
                paper_ids.push(paper_id.to_string());
            }
        }
    }
    paper_ids
}

pub(crate) fn follow_up_selection(question: &ResearchQuestion) -> Value {
    serde_json::json!({ "paperIds": question.paper_ids, "fullText": question.full_text, "parentIntentId": question.id })
}

fn favorite_list(value: Option<&Value>) -> Vec<Favorite> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let batch_id = item.get("batchId").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let paper = item.get("paper")?;
                    let work_id = paper.get("id").and_then(Value::as_str).filter(|id| work_identity(id))?;
                    let title = paper.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
                    let abstract_text = paper.get("abstract").and_then(Value::as_str).unwrap_or("");
                    Some(Favorite {
                        id: id.to_string(),
                        batch_id: batch_id.to_string(),
                        seed_id: item.get("seedId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
                        work_id: work_id.to_string(),
                        title: title.to_string(),
                        has_abstract: !abstract_text.trim().is_empty(),
                        url: https_url(paper.get("url")),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PassageHit {
    pub id: String,
    pub paper_id: String,
    pub title: String,
    pub content: String,
    pub heading: String,
    pub page: Option<u32>,
    pub content_kind: String,
    pub fetched_at: String,
    pub url: String,
    pub digest: String,
    pub document_id: String,
    pub start: Option<usize>,
    pub end: Option<usize>,
}

pub(crate) fn library_retained(loaded: bool) -> Option<&'static str> {
    loaded.then_some("paper.library.retained")
}

/// A library that has never loaded does not present an empty catalog. A failed refresh of a loaded library keeps the catalog.
pub(crate) fn library_unavailable(loaded: bool, failed: bool) -> bool {
    !loaded && failed
}

/// A refresh of a library that already loaded keeps that library and says it is updating.
pub(crate) fn library_refresh_notice(loading: bool, loaded: bool) -> Option<&'static str> {
    (loading && loaded).then_some("paper.library.updating")
}

pub(crate) fn search_retained(has_hits: bool) -> Option<&'static str> {
    has_hits.then_some("paper.search.retained")
}

/// A library search with no result yet replaces the paper list. A search that still has hits keeps them and only adds a status line.
pub(crate) fn library_search_hides_papers(busy: bool, failed: bool, kept: bool) -> bool {
    !kept && (busy || failed)
}

pub(crate) fn library_search_notice(busy: bool) -> Option<&'static str> {
    busy.then_some("paper.search.loading")
}

pub(crate) fn literature_warning_key(warnings: usize, items: usize) -> Option<&'static str> {
    if warnings == 0 || items == 0 {
        return None;
    }
    Some(if warnings == 1 { "paper.literature.warn_one" } else { "paper.literature.warn_many" })
}

/// A literature search with no result yet replaces the list under the search. A search that still has results, or an open exploration, keeps that list.
pub(crate) fn literature_first_search(busy: bool, kept: bool) -> Option<&'static str> {
    (busy && !kept).then_some("paper.search.loading")
}

/// An open exploration stays on screen. A failed library refresh says those results remain.
pub(crate) fn discovery_library_notice(visible: bool, failed: bool) -> Option<&'static str> {
    (visible && failed).then_some("paper.discover.library_failed")
}

/// An open exploration stays on screen while it loads again. A failed update says the previous results remain.
pub(crate) fn discovery_hold_notice(busy: bool, failed: bool, held: bool) -> Option<&'static str> {
    if !held {
        return None;
    }
    if busy {
        Some("paper.loading")
    } else if failed {
        Some("paper.discover.retained")
    } else {
        None
    }
}

pub(crate) fn literature_status(busy: bool, failed: bool, kept: bool) -> Option<&'static str> {
    if !kept {
        return None;
    }
    if failed {
        Some("paper.literature.retained")
    } else if busy {
        Some("paper.literature.refreshing")
    } else {
        None
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FocusedText {
    pub before: String,
    pub matched: String,
    pub after: String,
    pub line: u32,
}

pub(crate) fn focus_saved_text(content: &str, start: usize, end: usize) -> Option<FocusedText> {
    if end <= start {
        return None;
    }
    let count = content.chars().count();
    if start > count {
        return None;
    }
    let end = end.min(count);
    let before: String = content.chars().take(start).collect();
    let matched: String = content.chars().skip(start).take(end - start).collect();
    let after: String = content.chars().skip(end).collect();
    if matched.is_empty() {
        return None;
    }
    let line = u32::try_from(before.chars().filter(|character| *character == '\n').count()).unwrap_or(u32::MAX).saturating_add(1);
    Some(FocusedText { before, matched, after, line })
}

/// The text immediately before a saved-text search hit. A long document keeps the last 240 characters, starting at a line break when one falls in that tail, so the hit stays on screen.
pub(crate) fn focus_lead(before: &str) -> String {
    const LIMIT: usize = 240;
    let count = before.chars().count();
    if count <= LIMIT {
        return before.to_string();
    }
    let tail: String = before.chars().skip(count - LIMIT).collect();
    match tail.chars().position(|character| character == '\n') {
        Some(index) => tail.chars().skip(index + 1).collect(),
        None => tail,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedSearch {
    pub query: String,
    pub items: Vec<PassageHit>,
    pub total_matches: usize,
    pub returned: usize,
    pub truncated: bool,
    pub query_truncated: bool,
    pub query_terms: Vec<String>,
}

pub(crate) struct HitCaption {
    pub year: String,
    pub kind_key: Option<&'static str>,
    pub page: Option<u32>,
    pub heading: String,
}

pub(crate) fn hit_caption(hit: &PassageHit) -> HitCaption {
    let year = hit.fetched_at.get(..4).filter(|year| year.bytes().all(|byte| byte.is_ascii_digit())).unwrap_or("").to_string();
    let kind_key = if hit.page.is_some() {
        Some("paper.search.pdf")
    } else {
        match hit.content_kind.as_str() {
            "abstract" => Some("paper.content.abstract"),
            "report" => Some("paper.content.report"),
            "full-text" => Some("paper.content.full_text"),
            _ => None,
        }
    };
    HitCaption { year, kind_key, page: hit.page, heading: hit.heading.clone() }
}

pub(crate) fn passage_marks(text: &str, terms: &[String]) -> Vec<(String, bool)> {
    let mut useful: Vec<Vec<char>> = terms.iter().map(|term| term.to_lowercase().chars().collect::<Vec<_>>()).filter(|term| term.len() >= 2).collect();
    useful.sort_by_key(|term| std::cmp::Reverse(term.len()));
    useful.dedup();
    if useful.is_empty() || text.is_empty() {
        return vec![(text.to_string(), false)];
    }
    let lower: Vec<char> = text.to_lowercase().chars().collect();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut parts = Vec::new();
    let mut byte = 0;
    let mut index = 0;
    while index < lower.len() {
        let matched = useful.iter().find(|term| index + term.len() <= lower.len() && lower[index..index + term.len()] == term[..]);
        if let Some(term) = matched {
            let start = chars[index].0;
            let end = chars.get(index + term.len()).map(|item| item.0).unwrap_or(text.len());
            if byte < start {
                parts.push((text[byte..start].to_string(), false));
            }
            parts.push((text[start..end].to_string(), true));
            byte = end;
            index += term.len();
        } else {
            index += 1;
        }
    }
    if byte < text.len() {
        parts.push((text[byte..].to_string(), false));
    }
    if parts.is_empty() { vec![(text.to_string(), false)] } else { parts }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LiteratureOrder {
    Relevance,
    Newest,
    Cited,
    Title,
}

impl LiteratureOrder {
    pub(crate) fn priority(self) -> &'static str {
        match self {
            Self::Newest => "recency",
            Self::Cited => "popular",
            Self::Relevance | Self::Title => "default",
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Relevance => "paper.literature.relevance",
            Self::Newest => "paper.literature.newest",
            Self::Cited => "paper.literature.cited",
            Self::Title => "paper.literature.title",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HitLinkKind {
    Original,
    Pdf,
    FullText,
    Github,
    Project,
    Doi,
    Source,
    Image,
}

impl HitLinkKind {
    pub(crate) fn key(self) -> Option<&'static str> {
        Some(match self {
            Self::Source => return None,
            Self::Original => "paper.source.url",
            Self::Pdf => "paper.pdf.title",
            Self::FullText => "paper.content.full_text",
            Self::Github => "paper.literature.github",
            Self::Project => "paper.literature.project",
            Self::Doi => "paper.literature.doi",
            Self::Image => "paper.literature.image",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LiteratureAlt {
    pub source: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LiteratureHit {
    pub id: String,
    pub source: String,
    pub title: String,
    pub authors: Vec<String>,
    pub published: String,
    pub abstract_text: String,
    pub citations: Option<u64>,
    pub full_text: bool,
    pub url: String,
    pub pdf_url: String,
    pub full_text_url: String,
    pub paper_url: String,
    pub github_url: String,
    pub project_url: String,
    pub doi_url: String,
    pub alternatives: Vec<LiteratureAlt>,
    pub citation_source: String,
    pub votes: Option<u64>,
    pub stars: Option<u64>,
    pub thumbnail_id: String,
    pub thumbnail_url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LiteratureSearch {
    pub query: String,
    pub items: Vec<LiteratureHit>,
    pub warnings: Vec<String>,
    pub cited_scope: bool,
}

const LITERATURE_SOURCES: [&str; 5] = ["alphaxiv", "openalex", "biorxiv", "pubmed", "huggingface"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiscoveryWork {
    pub id: String,
    pub title: String,
    pub published: String,
    pub authors: Vec<String>,
    pub abstract_text: String,
    pub citations: Option<u64>,
    pub url: String,
    pub full_text_url: String,
}

impl DiscoveryWork {
    pub(crate) fn readable(&self) -> bool {
        !self.abstract_text.trim().is_empty()
    }

    pub(crate) fn year(&self) -> String {
        self.published.chars().take(4).collect()
    }

    pub(crate) fn original(&self) -> &str {
        if !self.full_text_url.is_empty() { &self.full_text_url } else { &self.url }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiscoveryBatchView {
    pub id: String,
    pub seed_id: String,
    pub seed_title: String,
    pub relation: String,
    pub page: u32,
    pub has_more: bool,
    pub work_id: String,
    pub work_title: String,
    pub fetched_at: String,
    pub works: Vec<DiscoveryWork>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) struct DiscoveryChoice {
    pub seed_id: String,
    pub relation: String,
    pub candidates: Vec<DiscoveryWork>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) enum OpenDiscovery {
    Batch(DiscoveryBatchView),
    Choose(DiscoveryChoice),
}

pub(crate) fn discovery_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/discoveries/{id}"))
}

pub(crate) fn parse_discovery(bytes: &[u8]) -> Result<DiscoveryBatchView, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid discovery".to_string())?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid discovery".to_string())?;
    let seed_title = value.get("seedTitle").and_then(Value::as_str).unwrap_or("").to_string();
    let seed_id = value.get("seedId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let relation = value.get("relation").and_then(Value::as_str).filter(|relation| matches!(*relation, "related" | "references" | "citing")).unwrap_or("").to_string();
    let work_id = value.get("work").and_then(|work| work.get("id")).and_then(Value::as_str).filter(|id| work_identity(id)).unwrap_or("").to_string();
    let work_title = bounded_text(value.get("work").and_then(|work| work.get("title")), 1000);
    let fetched_at = bounded_text(value.get("fetchedAt"), 40);
    let works = value
        .get("items")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(discovery_work).collect())
        .unwrap_or_default();
    Ok(DiscoveryBatchView {
        id: id.to_string(),
        seed_id,
        seed_title,
        relation,
        page: number(value.get("page")).max(1),
        has_more: value.get("hasMore").and_then(Value::as_bool).unwrap_or(false),
        work_id,
        work_title,
        fetched_at,
        works,
    })
}

fn bounded_text(value: Option<&Value>, limit: usize) -> String {
    value.and_then(Value::as_str).unwrap_or("").chars().take(limit).collect()
}

fn discovery_work(value: &Value) -> Option<DiscoveryWork> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| work_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
    let authors = value
        .get("authors")
        .and_then(Value::as_array)
        .map(|authors| {
            authors
                .iter()
                .filter_map(|author| {
                    let name = author.as_str()?.trim();
                    (!name.is_empty()).then(|| name.chars().take(300).collect::<String>())
                })
                .take(100)
                .collect()
        })
        .unwrap_or_default();
    let abstract_text = value.get("abstract").and_then(Value::as_str).unwrap_or("");
    let abstract_text = if abstract_text.chars().count() > 120_000 { String::new() } else { abstract_text.to_string() };
    Some(DiscoveryWork {
        id: id.to_string(),
        title: title.to_string(),
        published: bounded_text(value.get("publicationDate"), 10),
        authors,
        abstract_text,
        citations: value.get("citations").and_then(Value::as_u64),
        url: https_url(value.get("url")),
        full_text_url: https_url(value.get("fullTextUrl")),
    })
}

pub(crate) fn grouped_count(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped.chars().rev().collect()
}

fn work_identity(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next() == Some('W') && (1..=20).contains(&chars.clone().count()) && chars.all(|character| character.is_ascii_digit())
}

pub(crate) fn discover_request(seed_id: &str, relation: &str, page: u32, work_id: Option<&str>) -> Option<Vec<u8>> {
    if !is_identity(seed_id) || !matches!(relation, "related" | "references" | "citing") || !(1..=100).contains(&page) {
        return None;
    }
    if work_id.is_some_and(|id| !work_identity(id)) {
        return None;
    }
    let mut value = serde_json::json!({"seedId": seed_id, "relation": relation, "page": page});
    if let Some(work_id) = work_id {
        value["workId"] = serde_json::json!(work_id);
    }
    serde_json::to_vec(&value).ok()
}

pub(crate) enum DiscoverResult {
    Batch(DiscoveryBatchView),
    Choose(Vec<DiscoveryWork>),
}

pub(crate) fn parse_discover_result(bytes: &[u8]) -> Result<DiscoverResult, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid discovery".to_string())?;
    if value.get("status").and_then(Value::as_str) == Some("choose-seed") {
        let candidates = value.get("candidates").and_then(Value::as_array).map(|items| items.iter().filter_map(discovery_work).collect()).unwrap_or_default();
        return Ok(DiscoverResult::Choose(candidates));
    }
    parse_discovery(bytes).map(DiscoverResult::Batch)
}

pub(crate) fn discovery_read_request(batch_id: &str, work_id: &str) -> Option<Vec<u8>> {
    if !is_identity(batch_id) || !work_identity(work_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({"batchId": batch_id, "workId": work_id})).ok()
}

pub(crate) fn literature_sources() -> &'static [&'static str] {
    &LITERATURE_SOURCES
}

pub(crate) fn literature_request(query: &str, source: Option<&str>, order: LiteratureOrder) -> Result<Vec<u8>, &'static str> {
    let query = query.trim();
    if query.is_empty() || query.chars().count() > 500 || query.chars().any(char::is_control) {
        return Err("paper.literature.query");
    }
    let sources: Vec<&str> = match source {
        None => LITERATURE_SOURCES.to_vec(),
        Some(source) if LITERATURE_SOURCES.contains(&source) => vec![source],
        Some(_) => return Err("paper.literature.identity"),
    };
    serde_json::to_vec(&serde_json::json!({
        "query": query,
        "limit": 12,
        "priority": order.priority(),
        "sources": sources,
    }))
    .map_err(|_| "paper.literature.query")
}

pub(crate) fn needs_full_text(paper: &PaperRecord) -> bool {
    paper.source == "alphaxiv" && paper.content_kind != "full-text" && !paper.source_id.is_empty()
}

pub(crate) fn read_paper_request(query: &str, source: Option<&str>) -> Result<Vec<u8>, &'static str> {
    let id = query.trim();
    if id.is_empty() || id.chars().count() > 250 || id.chars().any(|character| character.is_control() || character.is_whitespace()) {
        return Err("paper.literature.read_invalid");
    }
    let mut body = serde_json::json!({"id": id, "full": true});
    if let Some(source) = source {
        if !LITERATURE_SOURCES.contains(&source) {
            return Err("paper.literature.read_invalid");
        }
        body["source"] = serde_json::Value::from(source);
    }
    serde_json::to_vec(&body).map_err(|_| "paper.literature.read_invalid")
}

pub(crate) fn save_found_request(source: &str, id: &str) -> Result<Vec<u8>, &'static str> {
    let id = id.trim();
    if !LITERATURE_SOURCES.contains(&source)
        || id.is_empty()
        || id.chars().count() > 250
        || id.chars().any(|char| char.is_control() || char.is_whitespace())
    {
        return Err("paper.literature.identity");
    }
    serde_json::to_vec(&serde_json::json!({"id": id, "source": source, "full": true})).map_err(|_| "paper.literature.identity")
}

pub(crate) fn parse_literature(bytes: &[u8]) -> Result<LiteratureSearch, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid literature search".to_string())?;
    let query = value
        .get("query")
        .and_then(|query| query.get("query"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if query.is_empty() {
        return Err("Invalid literature search".into());
    }
    let items = value
        .get("items")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(literature_hit).collect())
        .unwrap_or_default();
    let warnings = value
        .get("warnings")
        .and_then(Value::as_array)
        .map(|warnings| {
            warnings
                .iter()
                .filter_map(|warning| {
                    let source = warning.get("source").and_then(Value::as_str).unwrap_or("");
                    let message = warning.get("message").and_then(Value::as_str).unwrap_or("");
                    if message.is_empty() {
                        None
                    } else if source.is_empty() {
                        Some(message.to_string())
                    } else {
                        Some(format!("{source}: {message}"))
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let cited_scope = value.get("query").and_then(|query| query.get("priority")).and_then(Value::as_str) == Some("popular");
    Ok(LiteratureSearch { query, items, warnings, cited_scope })
}

pub(crate) fn publication_day(value: &str) -> String {
    let text = value.trim();
    if let Some(index) = text.find(|character: char| character.is_ascii_digit()) {
        let rest = &text[index..];
        if rest.len() >= 10 {
            let day = &rest[..10];
            let bytes = day.as_bytes();
            if bytes[4] == b'-' && bytes[7] == b'-' && bytes.iter().enumerate().all(|(slot, byte)| matches!(slot, 4 | 7) || byte.is_ascii_digit()) {
                return day.to_string();
            }
        }
    }
    if text.len() == 4 && text.bytes().all(|byte| byte.is_ascii_digit()) {
        return text.to_string();
    }
    text.chars().take(40).collect()
}

pub(crate) fn shown_hits(items: &[LiteratureHit], order: LiteratureOrder, full_text: bool) -> Vec<LiteratureHit> {
    let mut items: Vec<LiteratureHit> = items.iter().filter(|hit| !full_text || hit.full_text).cloned().collect();
    if order == LiteratureOrder::Title {
        items.sort_by(|left, right| left.title.to_lowercase().cmp(&right.title.to_lowercase()).then_with(|| left.source.cmp(&right.source)).then_with(|| left.id.cmp(&right.id)));
    }
    items
}

pub(crate) fn hit_links(hit: &LiteratureHit) -> Vec<(HitLinkKind, String)> {
    let mut links = Vec::new();
    if open_link(&hit.url) {
        links.push((HitLinkKind::Original, hit.url.clone()));
    }
    if open_link(&hit.pdf_url) {
        links.push((HitLinkKind::Pdf, hit.pdf_url.clone()));
    }
    if open_link(&hit.full_text_url) && hit.full_text_url != hit.url && hit.full_text_url != hit.pdf_url {
        links.push((HitLinkKind::FullText, hit.full_text_url.clone()));
    }
    if open_link(&hit.github_url) {
        links.push((HitLinkKind::Github, hit.github_url.clone()));
    }
    if open_link(&hit.project_url) && hit.project_url != hit.github_url {
        links.push((HitLinkKind::Project, hit.project_url.clone()));
    }
    if open_link(&hit.doi_url) {
        links.push((HitLinkKind::Doi, hit.doi_url.clone()));
    }
    if open_link(&hit.paper_url) && hit.paper_url != hit.url {
        links.push((HitLinkKind::Source, hit.paper_url.clone()));
    }
    if is_thumbnail_url(&hit.thumbnail_url) {
        links.push((HitLinkKind::Image, hit.thumbnail_url.clone()));
    }
    links
}

pub(crate) fn is_thumbnail_id(id: &str) -> bool {
    let Some((year, number)) = id.split_once('.') else {
        return false;
    };
    year.len() == 4 && (4..=5).contains(&number.len()) && year.bytes().chain(number.bytes()).all(|byte| byte.is_ascii_digit())
}

pub(crate) fn is_thumbnail_url(url: &str) -> bool {
    open_link(url) && url.starts_with("https://cdn-thumbnails.huggingface.co/")
}

pub(crate) fn thumbnail_path(id: &str) -> Option<String> {
    is_thumbnail_id(id).then(|| format!("/api/paper-thumbnails/{id}.png"))
}

pub(crate) fn accept_thumbnail(bytes: &[u8]) -> bool {
    (8..=1024 * 1024).contains(&bytes.len()) && bytes.starts_with(b"\x89PNG\r\n\x1a\n")
}

pub(crate) fn thumbnail_ids(items: &[LiteratureHit]) -> Vec<String> {
    let mut ids = Vec::new();
    for hit in items {
        if is_thumbnail_id(&hit.thumbnail_id) && !ids.iter().any(|id| id == &hit.thumbnail_id) {
            ids.push(hit.thumbnail_id.clone());
        }
        if ids.len() == 12 {
            break;
        }
    }
    ids
}

pub(crate) fn saved_hit(papers: &[PaperRecord], hit: &LiteratureHit) -> Option<String> {
    papers.iter().find(|paper| (paper.source == hit.source && !paper.source_id.is_empty() && paper.source_id == hit.id) || (!hit.url.is_empty() && paper.url == hit.url)).map(|paper| paper.id.clone())
}

/// An add failure belongs to that paper. It is not a failed search.
pub(crate) fn add_failure<'a>(error: Option<&'a (String, String)>, token: &str) -> Option<&'a str> {
    error.and_then(|(key, message)| (key == token).then_some(message.as_str()))
}

fn literature_hit(value: &Value) -> Option<LiteratureHit> {
    let source = value.get("source").and_then(Value::as_str).filter(|source| LITERATURE_SOURCES.contains(source))?;
    let id = value.get("id").and_then(Value::as_str).map(str::trim).filter(|id| !id.is_empty() && id.len() <= 250)?;
    let title = value.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
    let abstract_text = value.get("abstract").and_then(Value::as_str).unwrap_or("");
    let abstract_text = if abstract_text.chars().count() > 120_000 { String::new() } else { abstract_text.chars().take(8000).collect() };
    let pdf_present = value.get("pdfUrl").and_then(Value::as_str).is_some_and(|text| !text.trim().is_empty());
    let full_present = value.get("fullTextUrl").and_then(Value::as_str).is_some_and(|text| !text.trim().is_empty());
    Some(LiteratureHit {
        id: id.to_string(),
        source: source.to_string(),
        title: title.to_string(),
        authors: value.get("authors").and_then(Value::as_array).map(|authors| authors.iter().filter_map(|author| author.as_str().map(str::to_string)).take(8).collect()).unwrap_or_default(),
        published: value.get("publicationDate").and_then(Value::as_str).unwrap_or("").to_string(),
        abstract_text,
        citations: value.get("citations").and_then(Value::as_u64),
        full_text: pdf_present || full_present,
        url: https_url(value.get("url")),
        pdf_url: https_url(value.get("pdfUrl")),
        full_text_url: https_url(value.get("fullTextUrl")),
        paper_url: https_url(value.get("paperUrl")),
        github_url: https_url(value.get("githubUrl")),
        project_url: https_url(value.get("projectUrl")),
        doi_url: doi_url(value.get("doi")),
        alternatives: literature_alts(value.get("alternatives")),
        citation_source: citation_source(value.get("citationSource")),
        votes: value.get("hfVotes").and_then(Value::as_u64),
        stars: value.get("githubStars").and_then(Value::as_u64),
        thumbnail_id: value.get("thumbnailId").and_then(Value::as_str).map(str::trim).filter(|id| is_thumbnail_id(id)).unwrap_or("").to_string(),
        thumbnail_url: {
            let url = https_url(value.get("thumbnailUrl"));
            is_thumbnail_url(&url).then_some(url).unwrap_or_default()
        },
    })
}

fn citation_source(value: Option<&Value>) -> String {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|source| !source.is_empty() && source.len() <= 40 && !source.chars().any(|character| character.is_control() || character.is_whitespace()))
        .unwrap_or("")
        .to_string()
}

fn doi_url(value: Option<&Value>) -> String {
    let doi = value.and_then(Value::as_str).map(str::trim).unwrap_or("");
    if doi.is_empty() || doi.chars().count() > 200 || doi.chars().any(char::is_whitespace) {
        return String::new();
    }
    if doi.starts_with("https://") {
        return open_link(doi).then(|| doi.to_string()).unwrap_or_default();
    }
    if doi.to_ascii_lowercase().starts_with("http://") {
        return String::new();
    }
    let path = doi.trim_start_matches("doi:").trim_start_matches("DOI:");
    let url = format!("https://doi.org/{path}");
    open_link(&url).then_some(url).unwrap_or_default()
}

fn literature_alts(value: Option<&Value>) -> Vec<LiteratureAlt> {
    value.and_then(Value::as_array).map(|items| {
        items.iter().filter_map(|item| {
            let source = item.get("source").and_then(Value::as_str).map(str::trim).filter(|source| !source.is_empty() && source.len() <= 40)?;
            let url = https_url(item.get("url"));
            Some(LiteratureAlt { source: source.to_string(), url })
        }).take(8).collect()
    }).unwrap_or_default()
}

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

pub(crate) fn parse_search(bytes: &[u8]) -> Result<SavedSearch, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid search".to_string())?;
    let query = value.get("query").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if query.is_empty() {
        return Err("Invalid search".into());
    }
    let items: Vec<PassageHit> = value
        .get("items")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(passage_from_value).collect())
        .unwrap_or_default();
    let total_matches = value.get("totalMatches").and_then(Value::as_u64).unwrap_or(items.len() as u64) as usize;
    let returned = value.get("returned").and_then(Value::as_u64).and_then(|count| usize::try_from(count).ok()).unwrap_or(items.len());
    Ok(SavedSearch {
        query,
        items,
        total_matches,
        returned,
        truncated: value.get("truncated").and_then(Value::as_bool).unwrap_or(false),
        query_truncated: value.get("queryTruncated").and_then(Value::as_bool).unwrap_or(false),
        query_terms: value
            .get("queryTerms")
            .and_then(Value::as_array)
            .map(|terms| terms.iter().filter_map(|term| term.as_str().filter(|term| !term.is_empty()).map(str::to_string)).take(64).collect())
            .unwrap_or_default(),
    })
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

fn query_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => encoded.push(byte as char),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn passage_from_value(value: &Value) -> Option<PassageHit> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| !id.is_empty() && id.len() <= 80)?;
    let source = value.get("source")?;
    let paper_id = source.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let title = source.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
    let digest = source
        .get("fileDigest")
        .and_then(Value::as_str)
        .filter(|digest| is_identity(digest))
        .or_else(|| source.get("contentDigest").and_then(Value::as_str).filter(|digest| is_identity(digest)))
        .unwrap_or("");
    Some(PassageHit {
        id: id.to_string(),
        paper_id: paper_id.to_string(),
        title: title.to_string(),
        content: value.get("content").and_then(Value::as_str).unwrap_or("").to_string(),
        heading: value.get("heading").and_then(Value::as_str).unwrap_or("").to_string(),
        page: value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()),
        content_kind: source.get("contentKind").and_then(Value::as_str).unwrap_or("").to_string(),
        fetched_at: source.get("fetchedAt").and_then(Value::as_str).unwrap_or("").to_string(),
        url: https_url(source.get("url")),
        digest: digest.to_string(),
        document_id: source.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
        start: value.get("start").and_then(Value::as_u64).and_then(|start| usize::try_from(start).ok()),
        end: value.get("end").and_then(Value::as_u64).and_then(|end| usize::try_from(end).ok()),
    })
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn parse_paper(bytes: &[u8]) -> Result<PaperRecord, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid paper".to_string())?;
    paper_from_value(&value).ok_or_else(|| "Invalid paper".to_string())
}

fn discovery_summaries(value: Option<&Value>) -> Vec<NamedRecord> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let title = item.get("seedTitle").and_then(Value::as_str).filter(|title| !title.is_empty())?;
                    let relation = item.get("relation").and_then(Value::as_str).unwrap_or("");
                    let seed = item.get("seedId").and_then(Value::as_str).filter(|id| is_identity(id)).map(|id| vec![id.to_string()]).unwrap_or_default();
                    Some(NamedRecord {
                        id: id.to_string(),
                        title: title.to_string(),
                        trailing: relation.to_string(),
                        links: seed,
                        page: number(item.get("page")).clamp(0, 100),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn reports_for_intent(reports: &[NamedRecord], intent_id: &str, current: &str) -> Vec<NamedRecord> {
    if !is_identity(intent_id) {
        return Vec::new();
    }
    reports.iter().filter(|report| report.id != current && report.links.len() == 1 && report.links[0] == intent_id).take(12).cloned().collect()
}

fn named_list(value: Option<&Value>, title_key: &str, trailing: impl Fn(&Value) -> String, links: impl Fn(&Value) -> Vec<String>) -> Vec<NamedRecord> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let title = item.get(title_key).and_then(Value::as_str).filter(|title| !title.is_empty())?;
                    Some(NamedRecord { id: id.to_string(), title: title.to_string(), trailing: trailing(item), links: links(item), page: 0 })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn paper_from_value(value: &Value) -> Option<PaperRecord> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
    let source = value.get("source").and_then(Value::as_str).unwrap_or("");
    if source.is_empty() {
        return None;
    }
    Some(PaperRecord {
        id: id.to_string(),
        title: title.to_string(),
        source: source.to_string(),
        source_id: value
            .get("sourceId")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty() && id.chars().count() <= 250 && !id.chars().any(|character| character.is_control() || character.is_whitespace()))
            .unwrap_or("")
            .to_string(),
        authors: value
            .get("authors")
            .and_then(Value::as_array)
            .map(|authors| authors.iter().filter_map(|author| author.as_str().map(str::to_string)).collect())
            .unwrap_or_default(),
        fetched_at: value.get("fetchedAt").and_then(Value::as_str).unwrap_or("").to_string(),
        content_kind: value.get("contentKind").and_then(Value::as_str).unwrap_or("full-text").to_string(),
        resource_kind: value.get("resourceKind").and_then(Value::as_str).map(str::to_string),
        content: value.get("content").and_then(Value::as_str).map(str::to_string),
        url: value.get("url").and_then(Value::as_str).unwrap_or("").to_string(),
        arxiv_url: https_url(value.get("arxivUrl")),
        full_text_url: https_url(value.get("fullTextUrl")),
        metadata_url: https_url(value.get("metadataUrl")),
        content_digest: value.get("contentDigest").and_then(Value::as_str).filter(|digest| is_identity(digest)).unwrap_or("").to_string(),
        limitation: value.get("limitation").and_then(Value::as_str).unwrap_or("").trim().chars().take(2000).collect(),
        has_saved_text: value.get("hasSavedText").and_then(Value::as_bool).unwrap_or(false),
        has_cached_pdf: value.get("hasCachedPdf").and_then(Value::as_bool).unwrap_or(false),
        has_searchable_pdf: value.get("hasSearchablePdf").and_then(Value::as_bool).unwrap_or(false),
        pdf_url: value
            .get("pdfUrl")
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .or_else(|| value.get("pdfCandidateUrl").and_then(Value::as_str).filter(|url| !url.is_empty()))
            .map(str::to_string),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PdfState {
    Searchable,
    Scanned,
    Missing,
    Absent,
}

impl PdfState {
    #[cfg_attr(not(feature = "native"), allow(dead_code))]
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Searchable => "paper.compare.searchable",
            Self::Scanned => "paper.compare.scanned",
            Self::Missing => "paper.compare.missing",
            Self::Absent => "paper.compare.no_pdf",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ComparisonRow {
    pub id: String,
    pub title: String,
    pub text_key: &'static str,
    pub pdf: PdfState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Comparison {
    pub rows: Vec<ComparisonRow>,
    pub searchable: usize,
    pub text_ready: bool,
    pub pdf_ready: bool,
    pub limited_text: bool,
}

pub(crate) fn kept_selection(selected: &[String], papers: &[PaperRecord]) -> Vec<String> {
    selected.iter().filter(|id| papers.iter().any(|paper| paper.id == **id)).cloned().collect()
}

/// The new research plan keeps this paper unless five other papers are already chosen.
pub(crate) fn program_paper_matches(title: &str, query: &str) -> bool {
    query.is_empty() || title.to_lowercase().contains(&query.to_lowercase())
}

pub(crate) fn program_seed(seeds: &[String], id: &str) -> Vec<String> {
    if id.is_empty() || seeds.iter().any(|seed| seed == id) || seeds.len() >= 5 {
        return seeds.to_vec();
    }
    let mut next = seeds.to_vec();
    next.push(id.to_string());
    next
}

pub(crate) fn toggle_selection(selected: &[String], id: &str) -> Vec<String> {
    if selected.iter().any(|item| item == id) {
        return selected.iter().filter(|item| item.as_str() != id).cloned().collect();
    }
    if !can_select(selected, id) {
        return selected.to_vec();
    }
    let mut next = selected.to_vec();
    next.push(id.to_string());
    next
}

pub(crate) fn can_select(selected: &[String], id: &str) -> bool {
    selected.iter().any(|item| item == id) || selected.len() < 5
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PaperLink {
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) struct CompareDraft {
    pub message: String,
    pub revision: u64,
    pub selection: Option<Value>,
    pub object_id: String,
}

impl CompareDraft {
    pub(crate) fn library(message: String, revision: u64, selection: Option<Value>) -> Self {
        Self { message, revision, selection, object_id: "paper-agent".to_string() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramSummary {
    pub id: String,
    pub question: String,
    pub rounds: u32,
    pub round_limit: u32,
    pub stop_reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramClaim {
    pub text: String,
    pub stance: String,
    pub quote: String,
    pub paper_id: String,
    pub report_id: String,
    pub passage_id: String,
    pub source_url: String,
    pub source_kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramRound {
    pub number: u32,
    pub question: String,
    pub claims: Vec<ProgramClaim>,
    pub gaps: Vec<String>,
    pub next_action: String,
    pub new_evidence: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramCandidate {
    pub title: String,
    pub decision: String,
    pub reason: String,
    pub blocker: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramJob {
    pub label: String,
    pub status: String,
    pub error: String,
    pub notes: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramDetail {
    pub id: String,
    pub question: String,
    pub scope: String,
    pub inclusion: String,
    pub exclusion: String,
    pub acquisition: String,
    pub deadline: String,
    pub rounds: u32,
    pub round_limit: u32,
    pub searches: u32,
    pub search_limit: u32,
    pub reads: u32,
    pub read_limit: u32,
    pub candidate_count: u32,
    pub candidate_limit: u32,
    pub downloads: u32,
    pub download_limit: u32,
    pub download_bytes: u32,
    pub download_byte_limit: u32,
    pub model_requests_used: Option<u32>,
    pub runtime_status: Option<String>,
    pub model_request_limit: u32,
    pub app_calls_used: Option<u32>,
    pub app_call_limit: u32,
    pub idle_limit: u32,
    pub gaps: Vec<String>,
    pub stop_reason: String,
    pub committed: Vec<ProgramRound>,
    pub candidates: Vec<ProgramCandidate>,
    pub jobs: Vec<ProgramJob>,
    pub studies: Vec<ProgramStudy>,
    pub seeds: Vec<String>,
    pub round_page: ProgramPage,
    pub candidate_page: ProgramPage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramStudy {
    pub id: String,
    pub question: String,
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlanSource {
    SavedOnly,
    PublicPdf,
    PublicFulltext,
}

impl PlanSource {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::SavedOnly => "saved_only",
            Self::PublicPdf => "public_pdf",
            Self::PublicFulltext => "public_fulltext",
        }
    }

    #[cfg_attr(not(feature = "native"), allow(dead_code))]
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::SavedOnly => "paper.program.saved",
            Self::PublicPdf => "paper.program.public_pdf",
            Self::PublicFulltext => "paper.program.public_html",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PlanBudget {
    pub rounds: u32,
    pub searches: u32,
    pub reads: u32,
    pub model_requests: u32,
    pub idle: u32,
    pub minutes: u32,
}

impl PlanBudget {
    pub(crate) fn standard() -> Self {
        Self { rounds: 3, searches: 8, reads: 24, model_requests: 40, idle: 2, minutes: 30 }
    }

    fn supported(self) -> bool {
        (1..=32).contains(&self.rounds) && (1..=100).contains(&self.searches) && (1..=500).contains(&self.reads) && (1..=500).contains(&self.model_requests) && (1..=10).contains(&self.idle) && (1..=240).contains(&self.minutes)
    }
}

pub(crate) fn program_create_request(
    request_id: &str,
    question: &str,
    scope: &str,
    inclusion: &str,
    exclusion: &str,
    seeds: &[String],
    source: PlanSource,
    budget: PlanBudget,
) -> Result<Vec<u8>, &'static str> {
    let request_id = request_id.trim();
    let fields = [question.trim(), scope.trim(), inclusion.trim(), exclusion.trim()];
    if !budget.supported() || request_id.is_empty() || request_id.chars().count() > 200 || fields.iter().any(|field| field.is_empty() || field.chars().count() > 4000) {
        return Err("paper.program.required");
    }
    if seeds.is_empty() {
        return Err("paper.program.select_first");
    }
    if seeds.len() > 5 || seeds.iter().any(|id| !is_identity(id)) {
        return Err("paper.program.required");
    }
    let mut unique = seeds.to_vec();
    unique.sort();
    unique.dedup();
    if unique.len() != seeds.len() {
        return Err("paper.program.required");
    }
    serde_json::to_vec(&serde_json::json!({
        "operation": "create",
        "requestId": request_id,
        "question": fields[0],
        "scope": fields[1],
        "inclusion": fields[2],
        "exclusion": fields[3],
        "seedPaperIds": seeds,
        "acquisition": source.as_str(),
        "limits": {"rounds": budget.rounds, "searches": budget.searches, "reads": budget.reads, "modelRequests": budget.model_requests},
        "minutes": budget.minutes,
        "noProgressLimit": budget.idle
    }))
    .map_err(|_| "paper.program.required")
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn program_list_request(offset: u32) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({"operation": "list", "offset": offset, "limit": 20})).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramList {
    pub items: Vec<ProgramSummary>,
    pub next_offset: Option<u32>,
}

pub(crate) fn program_read_request(id: &str, round_offset: u32, candidate_offset: u32) -> Option<Vec<u8>> {
    is_identity(id).then(|| {
        serde_json::to_vec(&serde_json::json!({
            "operation": "read",
            "programId": id,
            "roundOffset": round_offset,
            "roundLimit": 1,
            "offset": candidate_offset,
            "limit": 10
        }))
        .unwrap_or_default()
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgramPage {
    pub offset: u32,
    pub total: u32,
    pub next_offset: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResearchLaunch {
    pub prompt: String,
    pub context: Value,
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn program_launch_request(id: &str) -> Option<Vec<u8>> {
    is_identity(id).then(|| serde_json::to_vec(&serde_json::json!({"operation": "launch", "programId": id})).unwrap_or_default())
}

pub(crate) fn parse_launch(bytes: &[u8]) -> Result<ResearchLaunch, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid research launch".to_string())?;
    let prompt = value.get("prompt").and_then(Value::as_str).filter(|text| !text.is_empty()).ok_or_else(|| "Invalid research launch".to_string())?;
    let context = value.get("context").cloned().filter(|item| item.is_object()).ok_or_else(|| "Invalid research launch".to_string())?;
    let program = context.get("programId").and_then(Value::as_str).unwrap_or("");
    let digest = context.get("protocolDigest").and_then(Value::as_str).unwrap_or("");
    if context.get("kind").and_then(Value::as_str) != Some("paper-autoresearch") || !is_identity(program) || !is_identity(digest) {
        return Err("Invalid research launch".to_string());
    }
    Ok(ResearchLaunch { prompt: prompt.to_string(), context })
}

pub(crate) fn parse_agent_scope(bytes: &[u8]) -> Option<String> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    value.get("items")?.as_array()?.iter().find_map(|item| {
        let id = item.get("workspaceId").and_then(Value::as_str)?;
        (id.len() == 35 && id.starts_with("ws_") && id[3..].bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| id.to_string())
    })
}

pub(crate) fn parse_pero_harness(bytes: &[u8]) -> bool {
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|value| value.get("items").cloned())
        .and_then(|items| items.as_array().cloned())
        .is_some_and(|items| items.iter().any(|item| item.get("id").and_then(Value::as_str) == Some("pero") && item.get("available").and_then(Value::as_bool) == Some(true)))
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_start_operation(workspace_id: &str, program_id: &str, prompt: &str, context: &Value) -> Value {
    serde_json::json!({
        "operation": "start",
        "scope": {"workspaceId": workspace_id},
        "requestId": program_id,
        "harnessId": "pero",
        "text": prompt,
        "context": context,
    })
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_open_operation(session_id: &str) -> Value {
    serde_json::json!({"operation": "open", "sessionId": session_id})
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AgentRunView {
    pub id: String,
    pub session_id: String,
    pub status: String,
    pub error: String,
}

pub(crate) fn run_status_key(status: &str) -> Option<&'static str> {
    match status {
        "running" => Some("paper.program.run.running"),
        "cancelling" => Some("paper.program.run.pausing"),
        "needs_input" => Some("paper.program.run.needs_input"),
        "completed" => Some("paper.program.run.completed"),
        "failed" => Some("paper.program.run.failed"),
        "cancelled" => Some("paper.program.run.paused"),
        "interrupted" => Some("paper.program.run.interrupted"),
        _ => None,
    }
}

pub(crate) fn run_active(status: &str) -> bool {
    matches!(status, "running" | "cancelling" | "needs_input")
}

pub(crate) fn stopped_run_should_end(stop_reason: &str, status: &str) -> bool {
    stop_reason == "user_stopped" && matches!(status, "running" | "needs_input")
}

pub(crate) fn program_watch_wait(failures: u32) -> std::time::Duration {
    let shift = u32::min(failures, 4);
    std::time::Duration::from_millis(2_000u64.saturating_mul(1u64 << shift).min(30_000))
}

pub(crate) fn parse_agent_run(value: &Value) -> Option<AgentRunView> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| !id.is_empty() && id.len() <= 200)?;
    let session_id = value.get("sessionId").and_then(Value::as_str).filter(|id| !id.is_empty()).unwrap_or(id);
    let status = value.get("status").and_then(Value::as_str).filter(|status| !status.is_empty()).unwrap_or("running");
    let error: String = value.get("error").and_then(Value::as_str).unwrap_or("").trim().chars().take(2000).collect();
    Some(AgentRunView { id: id.to_string(), session_id: session_id.to_string(), status: status.to_string(), error })
}

pub(crate) fn parse_agent_lookup(value: &Value) -> Result<Option<AgentRunView>, String> {
    match value.get("run") {
        None | Some(Value::Null) => Ok(None),
        Some(run) => parse_agent_run(run).map(Some).ok_or_else(|| "Invalid research run".to_string()),
    }
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_lookup_operation(workspace_id: &str, program_id: &str) -> Value {
    serde_json::json!({"operation": "lookup", "scope": {"workspaceId": workspace_id}, "requestId": program_id})
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_status_operation(workspace_id: &str, run_id: &str) -> Value {
    serde_json::json!({"operation": "status", "scope": {"workspaceId": workspace_id}, "runId": run_id})
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_cancel_operation(workspace_id: &str, run_id: &str) -> Value {
    serde_json::json!({"operation": "cancel", "scope": {"workspaceId": workspace_id}, "runId": run_id})
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn agent_retry_operation(workspace_id: &str, run_id: &str, request_id: &str) -> Value {
    serde_json::json!({"operation": "retry", "scope": {"workspaceId": workspace_id}, "runId": run_id, "requestId": request_id})
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn program_stop_request(id: &str, operation_id: &str) -> Option<Vec<u8>> {
    if !is_identity(id) || operation_id.is_empty() || operation_id.chars().count() > 200 {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({"operation": "stop", "programId": id, "operationId": operation_id})).ok()
}

pub(crate) fn parse_programs(bytes: &[u8]) -> Result<ProgramList, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid research plans".to_string())?;
    Ok(ProgramList {
        items: value.get("programs").and_then(Value::as_array).map(|items| items.iter().filter_map(program_summary).collect()).unwrap_or_default(),
        next_offset: value.get("page").and_then(|page| page.get("nextOffset")).and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok()),
    })
}

pub(crate) fn parse_program(bytes: &[u8]) -> Result<ProgramDetail, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid research plan".to_string())?;
    program_detail(&value).ok_or_else(|| "Invalid research plan".to_string())
}

fn program_summary(value: &Value) -> Option<ProgramSummary> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let protocol = value.get("protocol")?;
    let question = protocol.get("question").and_then(Value::as_str).filter(|question| !question.is_empty())?;
    Some(ProgramSummary {
        id: id.to_string(),
        question: question.to_string(),
        rounds: number(value.get("usage").and_then(|usage| usage.get("rounds"))),
        round_limit: number(protocol.get("limits").and_then(|limits| limits.get("rounds"))),
        stop_reason: value.get("stopReason").and_then(Value::as_str).unwrap_or("").to_string(),
    })
}

fn program_detail(value: &Value) -> Option<ProgramDetail> {
    let summary = program_summary(value)?;
    let protocol = value.get("protocol")?;
    Some(ProgramDetail {
        id: summary.id,
        question: summary.question,
        scope: protocol.get("scope").and_then(Value::as_str).unwrap_or("").to_string(),
        inclusion: protocol.get("inclusion").and_then(Value::as_str).unwrap_or("").to_string(),
        exclusion: protocol.get("exclusion").and_then(Value::as_str).unwrap_or("").to_string(),
        acquisition: protocol.get("acquisition").and_then(Value::as_str).filter(|mode| matches!(*mode, "saved_only" | "public_pdf" | "public_fulltext")).unwrap_or("").to_string(),
        deadline: protocol.get("deadline").and_then(Value::as_str).unwrap_or("").to_string(),
        rounds: summary.rounds,
        round_limit: summary.round_limit,
        searches: number(value.get("usage").and_then(|usage| usage.get("searches"))),
        search_limit: number(protocol.get("limits").and_then(|limits| limits.get("searches"))),
        reads: number(value.get("usage").and_then(|usage| usage.get("reads"))),
        read_limit: number(protocol.get("limits").and_then(|limits| limits.get("reads"))),
        candidate_count: number(value.get("usage").and_then(|usage| usage.get("candidates"))),
        candidate_limit: number(protocol.get("limits").and_then(|limits| limits.get("candidates"))),
        downloads: number(value.get("usage").and_then(|usage| usage.get("downloads"))),
        download_limit: number(protocol.get("limits").and_then(|limits| limits.get("downloads"))),
        download_bytes: number(value.get("usage").and_then(|usage| usage.get("downloadBytes"))),
        download_byte_limit: number(protocol.get("limits").and_then(|limits| limits.get("downloadBytes"))),
        model_requests_used: runtime_used(value, "modelRequestsUsed"),
        runtime_status: runtime_status(value),
        model_request_limit: number(protocol.get("limits").and_then(|limits| limits.get("modelRequests"))),
        app_calls_used: runtime_used(value, "appCallsUsed"),
        app_call_limit: number(protocol.get("limits").and_then(|limits| limits.get("appCalls"))),
        idle_limit: protocol.get("noProgressLimit").and_then(Value::as_u64).and_then(|value| u32::try_from(value).ok()).filter(|value| (1..=10).contains(value)).unwrap_or(2),
        gaps: value
            .get("gaps")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(|item| item.as_str().filter(|text| !text.is_empty()).map(str::to_string)).collect())
            .unwrap_or_default(),
        stop_reason: summary.stop_reason,
        committed: program_rounds(value.get("rounds")),
        candidates: program_candidates(value.get("candidates")),
        jobs: program_jobs(value.get("jobs")),
        studies: program_studies(value.get("studies")),
        seeds: program_seeds(protocol),
        round_page: program_page(value.get("roundPage")),
        candidate_page: program_page(value.get("candidatePage")),
    })
}

fn program_page(value: Option<&Value>) -> ProgramPage {
    let Some(value) = value else {
        return ProgramPage { offset: 0, total: 0, next_offset: None };
    };
    ProgramPage {
        offset: number(value.get("offset")),
        total: number(value.get("total")),
        next_offset: value.get("nextOffset").and_then(Value::as_u64).and_then(|offset| u32::try_from(offset).ok()),
    }
}

fn program_seeds(protocol: &Value) -> Vec<String> {
    let mut seen = Vec::new();
    protocol
        .get("seedPaperIds")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().filter(|id| is_identity(id)).map(str::to_string))
                .filter(|id| {
                    if seen.contains(id) {
                        false
                    } else {
                        seen.push(id.clone());
                        true
                    }
                })
                .take(5)
                .collect()
        })
        .unwrap_or_default()
}

fn program_studies(value: Option<&Value>) -> Vec<ProgramStudy> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let question = item.get("question").and_then(Value::as_str).filter(|question| !question.is_empty())?;
                    Some(ProgramStudy { id: id.to_string(), question: question.to_string() })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn stop_key(reason: &str) -> Option<&'static str> {
    match reason {
        "round_limit" => Some("paper.program.stop.round_limit"),
        "no_progress" => Some("paper.program.stop.no_progress"),
        "user_stopped" => Some("paper.program.stop.user_stopped"),
        "scope_exhausted" => Some("paper.program.stop.scope_exhausted"),
        "budget_exhausted" => Some("paper.program.stop.budget_exhausted"),
        "ready_for_review" => Some("paper.program.stop.ready_for_review"),
        "runtime_incomplete" => Some("paper.program.stop.runtime_incomplete"),
        "deadline_reached" => Some("paper.program.stop.deadline_reached"),
        "storage_capacity" => Some("paper.program.stop.storage_capacity"),
        _ => None,
    }
}

pub(crate) fn acquisition_key(mode: &str) -> Option<&'static str> {
    match mode {
        "saved_only" => Some("paper.program.saved"),
        "public_pdf" => Some("paper.program.public_pdf"),
        "public_fulltext" => Some("paper.program.public_html"),
        _ => None,
    }
}

pub(crate) fn plan_expired(deadline: &str, now: &str) -> bool {
    match (unix_seconds(deadline), unix_seconds(now)) {
        (Some(deadline), Some(now)) => now >= deadline,
        _ => false,
    }
}

fn unix_seconds(value: &str) -> Option<i64> {
    let (body, offset) = if let Some(body) = value.strip_suffix('Z') {
        (body, 0)
    } else if value.len() >= 6 {
        let (body, zone) = value.split_at(value.len() - 6);
        let sign = match zone.as_bytes().first()? {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        if zone.as_bytes().get(3) != Some(&b':') {
            return None;
        }
        let hours: i64 = zone[1..3].parse().ok()?;
        let minutes: i64 = zone[4..6].parse().ok()?;
        if hours > 23 || minutes > 59 {
            return None;
        }
        (body, sign * (hours * 3600 + minutes * 60))
    } else {
        return None;
    };
    if body.len() != 19 {
        return None;
    }
    let bytes = body.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' || bytes[13] != b':' || bytes[16] != b':' {
        return None;
    }
    let year: i32 = body[0..4].parse().ok()?;
    let month: u32 = body[5..7].parse().ok()?;
    let day: u32 = body[8..10].parse().ok()?;
    let hour: i64 = body[11..13].parse().ok()?;
    let minute: i64 = body[14..16].parse().ok()?;
    let second: i64 = body[17..19].parse().ok()?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some(i64::from(civil_days(year, month, day)?) * 86400 + hour * 3600 + minute * 60 + second - offset)
}

/// The same instant written in a fixed offset, as `YYYY-MM-DDTHH:MM:SS`. The offset is minutes east of UTC.
pub(crate) fn local_stamp(value: &str, offset_minutes: i32) -> Option<String> {
    if !(-14 * 60..=14 * 60).contains(&offset_minutes) {
        return None;
    }
    let seconds = unix_seconds(&strip_fraction(value))?;
    let shifted = seconds.checked_add(i64::from(offset_minutes).checked_mul(60)?)?;
    let (year, month, day) = civil_from_unix_days(shifted.div_euclid(86400))?;
    let time = u32::try_from(shifted.rem_euclid(86400)).ok()?;
    Some(format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}", time / 3600, (time % 3600) / 60, time % 60))
}

fn strip_fraction(value: &str) -> std::borrow::Cow<'_, str> {
    let Some(dot) = value.rfind('.') else {
        return std::borrow::Cow::Borrowed(value);
    };
    let Some(zone_at) = value[dot + 1..].find(['Z', '+', '-']) else {
        return std::borrow::Cow::Borrowed(value);
    };
    let fraction = &value[dot + 1..dot + 1 + zone_at];
    if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return std::borrow::Cow::Borrowed(value);
    }
    std::borrow::Cow::Owned(format!("{}{}", &value[..dot], &value[dot + 1 + zone_at..]))
}

fn job_notes(outcome: Option<&Value>) -> (Vec<String>, Vec<String>) {
    let Some(outcome) = outcome else { return (Vec::new(), Vec::new()) };
    (job_diagnostics(outcome.get("errors"), "error"), job_diagnostics(outcome.get("warnings"), "message"))
}

fn job_diagnostics(value: Option<&Value>, field: &str) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .take(16)
                .filter_map(|item| {
                    let detail: String = item.get(field).and_then(Value::as_str).unwrap_or("").chars().take(2000).collect();
                    if detail.is_empty() {
                        return None;
                    }
                    let source: String = item.get("source").and_then(Value::as_str).unwrap_or("").chars().take(80).collect();
                    let source = source.trim();
                    Some(if source.is_empty() { detail } else { format!("{source}: {detail}") })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn program_jobs(value: Option<&Value>) -> Vec<ProgramJob> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let input = item.get("input");
                    let label = input
                        .and_then(|input| input.get("query"))
                        .and_then(|query| query.get("query").or_else(|| query.get("relation")))
                        .and_then(Value::as_str)
                        .or_else(|| input.and_then(|input| input.get("operation")).and_then(Value::as_str))
                        .filter(|label| !label.is_empty())
                        .unwrap_or("")
                        .to_string();
                    let status = item
                        .get("outcome")
                        .and_then(|outcome| outcome.get("status"))
                        .and_then(Value::as_str)
                        .or_else(|| item.get("status").and_then(Value::as_str))
                        .unwrap_or("")
                        .to_string();
                    let error = item.get("error").and_then(Value::as_str).unwrap_or("").to_string();
                    let (notes, warnings) = job_notes(item.get("outcome"));
                    if label.is_empty() && status.is_empty() && error.is_empty() && notes.is_empty() && warnings.is_empty() {
                        return None;
                    }
                    Some(ProgramJob { label, status, error, notes, warnings })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn program_candidates(value: Option<&Value>) -> Vec<ProgramCandidate> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let title = item.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
                    let decision = item.get("decision").and_then(Value::as_str).unwrap_or("pending");
                    let decision = if matches!(decision, "include" | "exclude" | "pending") { decision } else { "pending" };
                    let reason = item.get("reason").and_then(Value::as_str).unwrap_or("").to_string();
                    let blocker = item.get("blocker").and_then(Value::as_str).unwrap_or("").to_string();
                    Some(ProgramCandidate { title: title.to_string(), decision: decision.to_string(), reason, blocker })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn program_rounds(value: Option<&Value>) -> Vec<ProgramRound> {
    let mut rounds: Vec<ProgramRound> = value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let number = item.get("number").and_then(Value::as_u64).and_then(|number| u32::try_from(number).ok())?;
                    let question = item.get("question").and_then(Value::as_str).unwrap_or("").to_string();
                    let claims: Vec<ProgramClaim> = item
                        .get("claims")
                        .and_then(Value::as_array)
                        .map(|claims| {
                            claims
                                .iter()
                                .filter_map(|claim| {
                                    let text = claim.get("text").and_then(Value::as_str).filter(|text| !text.is_empty())?;
                                    let stance = claim.get("stance").and_then(Value::as_str).unwrap_or("");
                                    let stance = if matches!(stance, "support" | "counterevidence" | "limitation") { stance } else { "" };
                                    let quote = claim.get("quote").and_then(Value::as_str).unwrap_or("").to_string();
                                    let paper_id = claim.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                                    let report_id = claim.get("reportId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                                    let passage_id = claim.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                                    let source_kind = claim.get("sourceKind").and_then(Value::as_str).filter(|kind| *kind == "html").unwrap_or("").to_string();
                                    let source_url = if source_kind == "html" { https_url(claim.get("sourceUrl")) } else { String::new() };
                                    Some(ProgramClaim { text: text.to_string(), stance: stance.to_string(), quote, paper_id, report_id, passage_id, source_url, source_kind })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let gaps: Vec<String> = item
                        .get("gaps")
                        .and_then(Value::as_array)
                        .map(|gaps| gaps.iter().filter_map(|gap| gap.as_str().filter(|text| !text.is_empty()).map(str::to_string)).collect())
                        .unwrap_or_default();
                    let next_action = item.get("nextAction").and_then(Value::as_str).unwrap_or("").to_string();
                    let new_evidence = item.get("newEvidence").and_then(Value::as_u64).and_then(|value| u32::try_from(value).ok()).unwrap_or(0);
                    if question.is_empty() && claims.is_empty() && gaps.is_empty() && next_action.is_empty() {
                        return None;
                    }
                    Some(ProgramRound { number, question, claims, gaps, next_action, new_evidence })
                })
                .collect()
        })
        .unwrap_or_default();
    rounds.sort_by_key(|round| round.number);
    rounds
}

fn number(value: Option<&Value>) -> u32 {
    value.and_then(Value::as_u64).and_then(|value| u32::try_from(value).ok()).unwrap_or(0)
}

pub(crate) fn recorded_execution(detail: &ProgramDetail) -> bool {
    detail.model_requests_used.is_some()
}

pub(crate) fn program_opens_on_report(detail: &ProgramDetail, run_open: bool) -> bool {
    run_open || detail.rounds > 0 || !detail.committed.is_empty() || !detail.studies.is_empty() || recorded_execution(detail)
}

fn runtime_status(value: &Value) -> Option<String> {
    let status = value.get("runtime").filter(|item| !item.is_null())?.get("status").and_then(Value::as_str)?;
    run_status_key(status).map(|_| status.to_string())
}

fn runtime_used(value: &Value, key: &str) -> Option<u32> {
    let runtime = value.get("runtime").filter(|item| !item.is_null())?;
    runtime.as_object()?;
    Some(number(runtime.get(key)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlanCount {
    Limit,
    Used(u32),
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PlanLine {
    pub label_key: &'static str,
    pub count: PlanCount,
    pub limit: u32,
    pub mebibytes: bool,
}

pub(crate) fn plan_amount(value: u32, mebibytes: bool) -> String {
    if !mebibytes {
        return value.to_string();
    }
    let whole = value / 1_048_576;
    let tenth = u64::from(value % 1_048_576) * 10 / 1_048_576;
    if tenth == 0 { format!("{whole} MiB") } else { format!("{whole}.{tenth} MiB") }
}

pub(crate) fn plan_allowance(detail: &ProgramDetail, started: bool) -> Vec<PlanLine> {
    let counted = |label_key, used: u32, limit, mebibytes| PlanLine {
        label_key,
        count: if started { PlanCount::Used(used) } else { PlanCount::Limit },
        limit,
        mebibytes,
    };
    let reported = |label_key, used: Option<u32>, limit| PlanLine {
        label_key,
        count: match (started, used) {
            (false, _) => PlanCount::Limit,
            (true, Some(used)) => PlanCount::Used(used),
            (true, None) => PlanCount::Unknown,
        },
        limit,
        mebibytes: false,
    };
    vec![
        counted("paper.program.usage.rounds", detail.rounds, detail.round_limit, false),
        counted("paper.program.usage.searches", detail.searches, detail.search_limit, false),
        counted("paper.program.candidates", detail.candidate_count, detail.candidate_limit, false),
        counted("paper.program.usage.reads", detail.reads, detail.read_limit, false),
        counted("paper.program.usage.downloads", detail.downloads, detail.download_limit, false),
        counted("paper.program.usage.bytes", detail.download_bytes, detail.download_byte_limit, true),
        reported("paper.program.budget.models", detail.model_requests_used, detail.model_request_limit),
        reported("paper.program.usage.calls", detail.app_calls_used, detail.app_call_limit),
        PlanLine { label_key: "paper.program.budget.idle", count: PlanCount::Limit, limit: detail.idle_limit, mebibytes: false },
    ]
}

pub(crate) fn compare_selection(ids: &[String], full_text: bool) -> Option<Value> {
    let mut paper_ids = Vec::new();
    for id in ids.iter().take(5) {
        if is_identity(id) && !paper_ids.iter().any(|saved| saved == id) {
            paper_ids.push(id.clone());
        }
    }
    (paper_ids.len() >= 2).then(|| serde_json::json!({ "paperIds": paper_ids, "fullText": full_text }))
}

pub(crate) fn compare_message(question: &str, titles: &[String], full_text: bool) -> String {
    let mut message = question.trim().to_string();
    if !message.is_empty() {
        message.push_str("\n\n");
    }
    message.push_str(if full_text { "PDF\n" } else { "Saved text\n" });
    for title in titles {
        let title = title.trim();
        if title.is_empty() {
            continue;
        }
        message.push_str("- ");
        message.push_str(title);
        message.push('\n');
    }
    message
}

pub(crate) fn follow_up_message(question: &str, titles: &[String]) -> String {
    let mut message = question.trim().to_string();
    let titles = titles.iter().map(|title| title.trim()).filter(|title| !title.is_empty()).collect::<Vec<_>>();
    if titles.is_empty() {
        return message;
    }
    if !message.is_empty() {
        message.push_str("\n\n");
    }
    for title in titles {
        message.push_str("- ");
        message.push_str(title);
        message.push('\n');
    }
    message
}

pub(crate) fn reading_question(prompt: &str, title: &str, excerpt: &str) -> String {
    let mut message = prompt.trim().to_string();
    let title = title.trim();
    if !title.is_empty() {
        if !message.is_empty() {
            message.push_str("\n\n");
        }
        message.push_str(title);
    }
    let excerpt = excerpt.trim();
    if !excerpt.is_empty() {
        message.push_str("\n\n");
        message.push_str(bounded_chars(excerpt, 2000));
    }
    message
}

fn bounded_chars(text: &str, limit: usize) -> &str {
    match text.char_indices().nth(limit) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

pub(crate) fn comparison(library: &[PaperRecord], ids: &[String]) -> Comparison {
    let rows = ids
        .iter()
        .filter_map(|id| library.iter().find(|paper| &paper.id == id))
        .take(5)
        .map(|paper| ComparisonRow {
            id: paper.id.clone(),
            title: paper.title.clone(),
            text_key: if !paper.has_saved_text {
                "paper.compare.no_text"
            } else {
                content_kind_key(paper.resource_kind.as_deref(), &paper.content_kind)
            },
            pdf: if paper.has_searchable_pdf {
                PdfState::Searchable
            } else if paper.has_cached_pdf {
                PdfState::Scanned
            } else if paper.pdf_url.is_some() {
                PdfState::Missing
            } else {
                PdfState::Absent
            },
        })
        .collect::<Vec<_>>();
    let searchable = rows.iter().filter(|row| row.pdf == PdfState::Searchable).count();
    let text_ready = rows.len() > 1 && rows.iter().all(|row| row.text_key != "paper.compare.no_text");
    let pdf_ready = rows.len() > 1 && searchable == rows.len();
    let limited_text = ids
        .iter()
        .filter_map(|id| library.iter().find(|paper| &paper.id == id))
        .take(5)
        .any(|paper| paper.content_kind != "full-text");
    Comparison { rows, searchable, text_ready, pdf_ready, limited_text }
}

pub(crate) fn comparison_pdf_note(ready: bool) -> &'static str {
    if ready { "paper.compare.draft" } else { "paper.compare.needs_pdf" }
}

pub(crate) fn is_identity(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Paper Agent record ids are lowercase hex. Uppercase hex is a different token.
pub(crate) fn is_research_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn calendar_date(value: &str) -> Option<(i32, u32, u32)> {
    let bytes = value.as_bytes();
    if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: i32 = value.get(0..4)?.parse().ok()?;
    let month: u32 = value.get(5..7)?.parse().ok()?;
    let day: u32 = value.get(8..10)?.parse().ok()?;
    let _ = civil_days(year, month, day)?;
    Some((year, month, day))
}

fn leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn civil_days(year: i32, month: u32, day: u32) -> Option<i32> {
    let length = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap(year) {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    if day < 1 || day > length {
        return None;
    }
    let year = i64::from(year);
    let month = i64::from(month);
    let day = i64::from(day);
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = (year - era * 400) as u64;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = yoe * 365 + yoe / 4 - yoe / 100 + day_of_year as u64;
    i32::try_from(era * 146097 + i64::try_from(day_of_era).ok()? - 719468).ok()
}

fn civil_from_unix_days(day: i64) -> Option<(i32, u32, u32)> {
    let z = day + 719468;
    let era = z.div_euclid(146097);
    let doe = u64::try_from(z - era * 146097).ok()?;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = i64::try_from(yoe).ok()? + era * 400;
    let day_of_year = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let date = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    Some((i32::try_from(year).ok()?, u32::try_from(month).ok()?, u32::try_from(date).ok()?))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TextHeading {
    pub title: String,
    pub level: u8,
    pub start: usize,
}

pub(crate) fn saved_text_outline(content: &str, title: &str) -> (String, Vec<TextHeading>) {
    let display = without_duplicate_title(content, title).to_string();
    let mut headings = Vec::new();
    let mut offset = 0;
    for line in display.split_inclusive('\n') {
        if let Some((level, heading)) = heading_line(line.trim_end_matches(['\r', '\n'])) {
            headings.push(TextHeading { title: heading.to_string(), level, start: offset });
        }
        offset += line.len();
    }
    if headings.len() <= 1 {
        headings.clear();
    }
    (display, headings)
}

pub(crate) fn outline_section(content: &str, headings: &[TextHeading], index: usize) -> Option<String> {
    let start = headings.get(index)?.start;
    let end = headings.get(index + 1).map(|heading| heading.start).unwrap_or(content.len());
    content.get(start..end).map(|section| section.trim().to_string())
}

fn without_duplicate_title<'a>(content: &'a str, title: &str) -> &'a str {
    let Some(line) = content.lines().next() else {
        return content;
    };
    let Some((1, heading)) = heading_line(line) else {
        return content;
    };
    if heading != title.trim() {
        return content;
    }
    let mut skip = line.len();
    if content.as_bytes().get(skip) == Some(&b'\r') {
        skip += 1;
    }
    if content.as_bytes().get(skip) == Some(&b'\n') {
        skip += 1;
    }
    content.get(skip..).unwrap_or(content)
}

fn heading_line(line: &str) -> Option<(u8, &str)> {
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    if !(1..=3).contains(&hashes) {
        return None;
    }
    let title = line[hashes..].strip_prefix(' ')?.trim();
    if title.is_empty() || title.chars().count() > 120 {
        return None;
    }
    Some((hashes as u8, title))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn numeric_candidate(metric: &str, condition: &str, series: &str, statistic: &str, unit: &str) -> NumericValue {
        NumericValue { id: String::new(), metric: metric.into(), condition: condition.into(), series: series.into(), statistic: statistic.into(), detail: String::new(), unit: unit.into(), raw_text: String::new(), value: "1".into(), source: String::new(), method: String::new(), extraction_id: String::new(), ticks: String::new(), scale: String::new(), multiplier: String::new(), pixel: String::new() }
    }

    fn numeric_check(id: &str, candidate: NumericValue) -> NumericAssessment {
        NumericAssessment { id: id.into(), status: "needs_review".into(), issues: Vec::new(), candidates: vec![candidate], cross_check: String::new(), caption_axis: String::new(), grade: String::new(), extraction_id: String::new() }
    }

    #[test]
    fn numeric_history_keeps_the_latest_assessment() {
        let assessments: Vec<_> = (1..=17)
            .map(|id| serde_json::json!({"id": format!("{id:064x}"), "assessment": {"status": "observed"}}))
            .collect();
        let snapshot = parse_numeric_snapshot(&serde_json::to_vec(&serde_json::json!({"assessments": assessments})).unwrap()).unwrap();
        assert_eq!(snapshot.assessments.len(), 16);
        assert_eq!(snapshot.assessments[0].id, format!("{:064x}", 2));
        assert_eq!(snapshot.assessment_id, format!("{:064x}", 17));
    }

    #[test]
    fn numeric_results_keep_the_latest_matching_identity() {
        let auc = numeric_candidate("AUC", "test", "A", "mean", "1");
        let later = numeric_candidate("AUC", "test", "A", "mean", "1");
        let other = numeric_candidate("F1", "test", "B", "mean", "1");
        let partial = numeric_candidate("AUC", "", "", "", "1");
        let checks = vec![numeric_check("one", auc), numeric_check("two", later), numeric_check("three", other), numeric_check("four", partial.clone()), numeric_check("five", partial)];
        assert_eq!(numeric_result_indexes(&checks), vec![1, 2, 3, 4]);
        assert_eq!(numeric_result_indexes(&[numeric_check("", numeric_candidate("AUC", "", "", "", ""))]), vec![0]);
        assert_eq!(kept_record_index(Some(2), Some(0), 4, true), Some(2));
        assert_eq!(kept_record_index(None, Some(0), 3, true), None);
        assert_eq!(kept_record_index(None, Some(1), 3, false), Some(1));
        assert_eq!(kept_record_index(None, Some(5), 3, false), None);
    }

    fn paper(id: char, title: &str, fetched_at: &str) -> PaperRecord {
        PaperRecord {
            id: id.to_string().repeat(64),
            title: title.into(),
            source: "openalex".into(),
            source_id: String::new(),
            authors: vec!["Ada Lovelace".into()],
            fetched_at: fetched_at.into(),
            content_kind: "abstract".into(),
            resource_kind: None,
            content: None,
            url: "https://example.invalid/paper".into(),
            arxiv_url: String::new(),
            full_text_url: String::new(),
            metadata_url: String::new(),
            content_digest: String::new(),
            limitation: String::new(),
            has_saved_text: false,
            has_cached_pdf: false,
            has_searchable_pdf: false,
            pdf_url: None,
        }
    }

    #[test]
    fn saved_text_outline_keeps_short_headings() {
        let (display, outline) = saved_text_outline("# Paper\n\n## Methods\n\nBody\n\n## Results\n\nMore\n\n#### Deep\n\nSkip\n", "Paper");
        assert!(!display.starts_with("# Paper"));
        assert_eq!(outline.iter().map(|heading| heading.title.as_str()).collect::<Vec<_>>(), vec!["Methods", "Results"]);
        assert!(outline_section(&display, &outline, 0).unwrap().contains("Body"));
        assert!(!outline_section(&display, &outline, 0).unwrap().contains("More"));
        let long = format!("## {}\n\n## Kept\n\n## Also\n", "x".repeat(121));
        let outline = saved_text_outline(&long, "Other").1;
        assert_eq!(outline.iter().map(|heading| heading.title.as_str()).collect::<Vec<_>>(), vec!["Kept", "Also"]);
        assert!(saved_text_outline("## Only\n\nText\n", "Other").1.is_empty());
    }

    #[test]
    fn shelf_promotes_only_unread_papers_on_open() {
        let cases = [
            (None, ShelfStatus::ToRead, ShelfStatus::Reading, ShelfStatus::Reading),
            (Some(ShelfStatus::Reading), ShelfStatus::Reading, ShelfStatus::Reviewed, ShelfStatus::Reading),
            (Some(ShelfStatus::Reviewed), ShelfStatus::Reviewed, ShelfStatus::ToRead, ShelfStatus::Reviewed),
        ];
        for (stored, current, cycled, opened) in cases {
            let id = "a".repeat(64);
            let mut shelf = Shelf::new();
            if let Some(status) = stored {
                shelf.insert(id.clone(), status);
            }
            assert_eq!(status_of(&shelf, &id), current);
            assert_eq!(cycle_status(current), cycled);
            assert_eq!(status_of(&open_paper(&shelf, &id), &id), opened);
            let saved = decode_shelf(&encode_shelf(&shelf));
            assert_eq!(status_of(&saved, &id), current);
            let written = with_status(&shelf, &id, current);
            assert_eq!(status_of(&written, &id), current);
            if stored == Some(current) {
                assert_eq!(written, shelf);
            }
        }
    }

    #[test]
    fn library_rows_filter_and_sort() {
        let papers = vec![
            paper('a', "Zebra", "2026-12-01T00:00:00Z"),
            paper('b', "alpha", "2026-12-11T00:00:00Z"),
            paper('c', "Alpha", "2026-12-10T00:00:00Z"),
        ];
        let mut shelf = Shelf::new();
        shelf.insert(papers[0].id.clone(), ShelfStatus::Reading);
        shelf.insert(papers[2].id.clone(), ShelfStatus::Reviewed);
        let reading = paper_rows(&papers, &shelf, ShelfFilter::Status(ShelfStatus::Reading), PaperSort::Recent);
        assert_eq!(reading.len(), 1);
        assert_eq!(reading[0].paper.title, "Zebra");
        let recent = paper_rows(&papers, &shelf, ShelfFilter::All, PaperSort::Recent);
        assert_eq!(recent.iter().map(|row| row.paper.title.as_str()).collect::<Vec<_>>(), ["alpha", "Alpha", "Zebra"]);
        let titles = paper_rows(&papers, &shelf, ShelfFilter::All, PaperSort::Title);
        assert_eq!(titles.iter().map(|row| row.paper.title.as_str()).collect::<Vec<_>>(), ["alpha", "Alpha", "Zebra"]);
        shelf.insert("stale-shelf-entry".to_string(), ShelfStatus::Reading);
        let counts = shelf_counts(&papers, &shelf);
        assert_eq!(counts, ShelfCounts { papers: 3, reading: 1, to_read: 1 });
        assert_eq!(shelf_count(ShelfFilter::All, counts), Some(3));
        assert_eq!(shelf_count(ShelfFilter::Status(ShelfStatus::Reading), counts), Some(1));
        assert_eq!(shelf_count(ShelfFilter::Status(ShelfStatus::ToRead), counts), Some(1));
        assert_eq!(shelf_count(ShelfFilter::Status(ShelfStatus::Reviewed), counts), None);
    }

    #[test]
    fn added_dates_use_the_supplied_calendar_day() {
        let today = (2026, 12, 12);
        assert_eq!(added_when("2026-12-12T23:00:00Z", today), AddedWhen::Today);
        assert_eq!(added_when("2026-12-11", today), AddedWhen::Yesterday);
        assert_eq!(added_when("2026-01-02T00:00:00Z", today), AddedWhen::Earlier { year: 2026, month: 1, day: 2 });
        assert_eq!(added_when("2026-02-31", today), AddedWhen::Unknown);
        assert_eq!(added_when("not-a-date", today), AddedWhen::Unknown);
        assert_eq!(local_stamp("2026-12-01T20:00:00Z", 8 * 60).as_deref(), Some("2026-12-02T04:00:00"));
        assert_eq!(local_stamp("2026-12-01T20:00:00.500Z", 8 * 60).as_deref(), Some("2026-12-02T04:00:00"));
        assert_eq!(local_stamp("2026-12-02T03:04:00+08:00", 8 * 60).as_deref(), Some("2026-12-02T03:04:00"));
        assert_eq!(local_stamp("2026-12-02T03:04:00Z", -5 * 60).as_deref(), Some("2026-12-01T22:04:00"));
        assert_eq!(local_stamp("2024-02-29T23:30:00Z", 60).as_deref(), Some("2024-03-01T00:30:00"));
        assert_eq!(local_stamp("1970-01-01T00:00:00Z", 0).as_deref(), Some("1970-01-01T00:00:00"));
        assert!(local_stamp("2026-02-31T00:00:00Z", 0).is_none());
        assert!(local_stamp("not-a-date", 0).is_none());
        assert!(local_stamp("2026-12-01T20:00:00Z", 15 * 60).is_none());
        assert_eq!(fetched_year("2026-12-12T23:00:00Z"), Some("2026"));
        assert_eq!(fetched_year("2026"), Some("2026"));
        assert_eq!(fetched_year("not-a-date"), None);
        assert_eq!(fetched_year("202"), None);
        assert_eq!(fetched_year(""), None);
    }

    #[test]
    fn library_payload_keeps_addressable_records() {
        let id = "ab".repeat(32);
        let source_id = "cd".repeat(32);
        let bare = "12".repeat(32);
        let payload = json!({
            "papers": [
                {"id": id, "title": "Attention", "source": "alphaxiv", "authors": ["A", "B", "C", "D", "E"], "fetchedAt": "2026-12-12T00:00:00Z", "contentKind": "full-text", "url": "https://example.invalid/a", "fullTextUrl": "https://publisher.example/full", "metadataUrl": "http://doi.org/10.1/x", "contentDigest": id},
                {"id": "short", "title": "Dropped", "source": "import"}
            ],
            "reports": [{"id": id, "title": "Notes", "intentId": id, "createdAt": "2026-12-01T00:00:00Z"}, {"id": source_id, "title": "Other", "intentId": id}, {"id": bare, "title": "Elsewhere", "intentId": source_id}],
            "studies": [{"id": id, "question": "What changed?", "createdAt": "2026-12-02T00:00:00Z"}],
            "discoveries": [{"id": id, "seedId": id, "seedTitle": "Seed", "relation": "citing", "page": 2}, {"id": source_id, "seedTitle": "Bare", "relation": "related", "page": 400}],
            "favorites": [{"id": id, "batchId": id, "seedId": id, "paper": {"id": "W12", "title": "Kept", "abstract": "A method", "url": "https://example.invalid/kept"}}, {"id": bare, "batchId": id, "paper": {"id": "W13", "title": "Bare", "abstract": " ", "url": "http://example.invalid/bare"}}, {"id": "short", "paper": {"id": "W1", "title": "Dropped"}}],
            "matrixCount": 4,
            "intents": [{"id": id, "question": "Which conditions matter?", "paperIds": [id, "short", id]}, {"id": "short", "question": "Dropped"}],
            "bundles": [{"id": id, "title": "Attention resources", "seedUrl": "http://example.invalid/drop", "resources": [
                {"id": id, "title": "Paper", "kind": "paper", "url": "https://arxiv.org/pdf/1", "paperId": id, "revision": "v1", "identity": "arxiv:1", "originalUrl": "https://arxiv.org/abs/1", "observedAt": "2026-12-12T00:00:00Z", "license": "MIT", "size": 1536, "relation": "cites", "confidence": "explicit", "authors": ["Ada"], "excerpt": "A method", "evidence": [{"url": "https://example.invalid/e", "label": "PDF", "position": 2, "href": "http://example.invalid/drop"}, {"url": "https://example.invalid/page", "label": "Code", "href": "https://github.com/example/repo"}], "unresolved": ["Check the version"]},
                {"id": "short", "title": "Dropped", "kind": "paper"},
                {"id": id, "title": "Notes", "kind": "other", "url": "not a url"},
                {"id": format!("{id}"), "title": "File", "kind": "pdf_candidate", "url": "https://arxiv.org/pdf/1.pdf"},
                {"id": source_id, "title": "Source", "kind": "source_archive", "url": "https://arxiv.org/src/1", "assets": [
                    {"id": source_id, "filename": "data.csv", "size": 12, "license": "MIT"},
                    {"id": "short", "filename": "skip.csv"},
                    {"id": source_id, "filename": "../secret", "size": 1}
                ]}
            ], "pdfDownloadIds": [id, "short", id], "sourceDownloadIds": [source_id, "short"], "downloadIds": [source_id, "short"]}, {"id": "short", "title": "Dropped"}]
        });
        let library = parse_library(payload.to_string().as_bytes()).unwrap();
        assert_eq!(library.matrix_count, 4);
        assert_eq!(parse_library(br#"{"matrixCount": -1}"#).unwrap().matrix_count, 0);
        assert_eq!(library.papers.len(), 1);
        assert_eq!(library.papers[0].url, "https://example.invalid/a");
        assert_eq!(library.papers[0].full_text_url, "https://publisher.example/full");
        assert!(library.papers[0].metadata_url.is_empty());
        assert!(open_link(&library.papers[0].url));
        assert!(!open_link("http://example.invalid/a"));
        assert_eq!(library.papers[0].content_digest, id);
        assert!(library.papers[0].limitation.is_empty());
        let limited = parse_paper(json!({"id": id, "title": "Attention", "source": "alphaxiv", "limitation": format!("  {}", "x".repeat(2001))}).to_string().as_bytes()).unwrap();
        assert_eq!(limited.limitation.chars().count(), 2000);
        assert!(limited.limitation.chars().all(|character| character == 'x'));
        let blank = parse_paper(json!({"id": id, "title": "Attention", "source": "alphaxiv", "limitation": "   "}).to_string().as_bytes()).unwrap();
        assert!(blank.limitation.is_empty());
        assert_eq!(shown_authors(&library.papers[0].authors, false), "A, B et al.");
        assert_eq!(shown_authors(&library.papers[0].authors, true), "A, B, C, D, E");
        assert_eq!(shown_authors(&["Ada".into(), "Lin".into()], false), "Ada, Lin");
        assert!(!needs_full_text(&library.papers[0]));
        let mut abstract_paper = paper('b', "Abs", "2026-01-01T00:00:00Z");
        abstract_paper.source = "alphaxiv".into();
        abstract_paper.source_id = "2401.00001".into();
        abstract_paper.content_kind = "abstract".into();
        assert!(needs_full_text(&abstract_paper));
        abstract_paper.content_kind = "full-text".into();
        assert!(!needs_full_text(&abstract_paper));
        assert_eq!(author_line(&library.papers[0].authors, "et al."), "A, B, C, D et al.");
        assert_eq!(author_line(&library.papers[0].authors, "等"), "A, B, C, D 等");
        assert_eq!(source_name(&library.papers[0].source), SourceName::Known("alphaXiv"));
        assert_eq!(content_kind_key(Some("web_article"), "full-text"), "paper.content.article");
        assert_eq!(library.reports[0].title, "Notes");
        assert_eq!(library.reports[0].links, vec![id.clone()]);
        assert_eq!(reports_for_intent(&library.reports, &id, &id).iter().map(|report| report.title.as_str()).collect::<Vec<_>>(), vec!["Other"]);
        assert!(reports_for_intent(&library.reports, "short", &id).is_empty());
        assert_eq!(library.studies[0].title, "What changed?");
        assert_eq!(library.discoveries[0].trailing, "citing");
        assert_eq!(library.discoveries[0].page, 2);
        assert_eq!(library.discoveries[0].links, vec![id.clone()]);
        assert_eq!(library.discoveries[1].page, 100);
        assert_eq!(library.favorites.len(), 2);
        assert_eq!(library.favorites[0].title, "Kept");
        assert_eq!(library.favorites[0].work_id, "W12");
        assert!(library.favorites[0].has_abstract);
        assert_eq!(library.favorites[0].url, "https://example.invalid/kept");
        assert_eq!(library.favorites[0].seed_id, id);
        assert!(!library.favorites[1].has_abstract);
        assert!(library.favorites[1].url.is_empty());
        assert_eq!(library.questions.len(), 1);
        assert_eq!(library.questions[0].question, "Which conditions matter?");
        assert_eq!(library.questions[0].paper_ids, vec![id.clone()]);
        assert_eq!(follow_up_message("Which conditions matter?", &["Attention".into(), "  ".into()]), "Which conditions matter?\n\n- Attention\n");
        assert_eq!(library.questions[0].full_text, false);
        assert_eq!(follow_up_selection(&library.questions[0])["parentIntentId"], id);
        assert_eq!(library.bundles.len(), 1);
        assert_eq!(library.bundles[0].resources, 4);
        let bundle = parse_bundle(payload.to_string().as_bytes()).unwrap_err();
        assert_eq!(bundle, "Invalid bundle");
        let opened = parse_bundle(payload["bundles"][0].to_string().as_bytes()).unwrap();
        assert_eq!(opened.seed_url, "");
        assert_eq!(opened.resources[0].kind_key, "paper.bundle.paper");
        assert_eq!(opened.resources[0].paper_id, id);
        assert_eq!(opened.resources[0].revision, "v1");
        assert_eq!(opened.resources[0].fact.identity, "arxiv:1");
        assert_eq!(opened.resources[0].fact.original_url, "https://arxiv.org/abs/1");
        assert_eq!(opened.resources[0].fact.observed_at, "2026-12-12T00:00:00Z");
        assert_eq!(opened.resources[0].fact.license, "MIT");
        assert_eq!(opened.resources[0].fact.size, Some(1536));
        assert_eq!(asset_size(1536), "1.5 KiB");
        assert_eq!(asset_size(12), "12 B");
        assert_eq!(asset_size(1024), "1 KiB");
        assert_eq!(opened.resources[0].fact.relation, "paper.resource.cites");
        assert_eq!(opened.resources[0].fact.confidence, "paper.resource.explicit");
        assert_eq!(opened.resources[0].fact.authors, vec!["Ada".to_string()]);
        assert_eq!(opened.resources[0].fact.excerpt, "A method");
        assert_eq!(opened.resources[0].fact.evidence[0].label, "PDF");
        assert_eq!(opened.resources[0].fact.evidence[0].position, Some(2));
        assert!(opened.resources[0].fact.evidence[0].href.is_empty());
        assert_eq!(opened.resources[0].fact.evidence[1].href, "https://github.com/example/repo");
        assert_eq!(opened.resources[0].fact.evidence[1].url, "https://example.invalid/page");
        assert!(opened.resources[1].fact.identity.is_empty());
        assert_eq!(opened.resources[1].kind_key, "");
        assert_eq!(opened.resources[1].url, "");
        assert_eq!(pdf_download_targets(&opened), vec![id.clone()]);
        assert_eq!(source_download_targets(&opened), vec![source_id.clone()]);
        let assets = asset_download_targets(&opened);
        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].filename, "data.csv");
        assert_eq!(assets[0].license, "MIT");
        let running = parse_asset_download(&source_id, json!({"download": {"status": "running", "received": 4, "total": 12, "error": null}, "asset": null, "receipt": {"retryable": false}}).to_string().as_bytes()).unwrap();
        assert_eq!(running.received, 4);
        assert!(running.job_id.is_empty() && running.catalog_id.is_empty() && !running.reused);
        let recorded_asset = parse_asset_download(&source_id, json!({"download": {"status": "completed", "received": 12, "total": 12}, "asset": {"localAvailable": true, "sha256": source_id}, "receipt": {"jobId": "catalog-0123abcd", "catalogAssetId": "0123abcd", "reused": true, "retryable": false}}).to_string().as_bytes()).unwrap();
        assert_eq!(recorded_asset.job_id, "catalog-0123abcd");
        assert_eq!(recorded_asset.catalog_id, "0123abcd");
        assert!(recorded_asset.reused && recorded_asset.digest == source_id);
        let hidden_job = parse_asset_download(&source_id, json!({"download": null, "asset": null, "receipt": {"jobId": "bad\nid", "catalogAssetId": null, "reused": false, "retryable": false}}).to_string().as_bytes()).unwrap();
        assert!(hidden_job.job_id.is_empty() && hidden_job.catalog_id.is_empty());
        assert_eq!(asset_status_key(&running), "paper.asset.running");
        assert_eq!(asset_action(&running), Some(PdfAction::Cancel));
        let missing = parse_asset_download(&source_id, json!({"download": {"status": "completed", "received": 12, "total": 12}, "asset": {"localAvailable": false, "sha256": source_id}, "receipt": {"retryable": true}}).to_string().as_bytes()).unwrap();
        assert_eq!(asset_status_key(&missing), "paper.asset.missing");
        assert_eq!(asset_action(&missing), Some(PdfAction::Retry));
        let fresh = parse_asset_download(&source_id, json!({"download": null, "asset": null, "receipt": {"retryable": false}}).to_string().as_bytes()).unwrap();
        assert_eq!(asset_action(&fresh), Some(PdfAction::Start));
        assert!(asset_download_request("browse", &id, &source_id).is_none());
        assert_eq!(bundle_path(&id).as_deref(), Some(format!("/api/research/bundles/{id}").as_str()));
        let saved = parse_pdf_download(json!({"resourceId": id, "status": "completed", "localAvailable": true, "readPages": [2, 0], "receipt": {"paperId": id, "fileDigest": id, "pageCount": 8, "textPages": 0, "extractionWarnings": ["No text", " ", "Table skipped"]}}).to_string().as_bytes()).unwrap();
        assert_eq!(saved.paper_id, id);
        assert_eq!(saved.page_count, 8);
        assert_eq!(saved.read_pages, vec![2]);
        assert_eq!(saved.warnings, vec!["No text".to_string(), "Table skipped".to_string()]);
        assert!(saved.size.is_none() && saved.source_page.is_empty() && saved.restored_at.is_empty());
        let recorded = parse_pdf_download(json!({"resourceId": id, "status": "completed", "localAvailable": true, "readPages": [3, 0, 1], "restoredAt": "2026-12-01T20:00:00Z", "restoreFinalUrl": "https://arxiv.org/pdf/1.pdf", "receipt": {"paperId": id, "fileDigest": id, "documentId": id, "pageCount": 8, "textPages": 6, "size": 1536, "sourcePageUrl": "https://arxiv.org/abs/1", "requestUrl": "http://arxiv.org/pdf/1", "finalUrl": "https://arxiv.org/pdf/1.pdf", "fetchedAt": "2026-12-01T20:00:00Z", "explicitVersion": "v1", "workIdentity": "arxiv:1706.03762"}}).to_string().as_bytes()).unwrap();
        assert_eq!(recorded.read_pages, vec![3, 1]);
        assert_eq!(recorded.size, Some(1536));
        assert_eq!(recorded.source_page, "https://arxiv.org/abs/1");
        assert_eq!(recorded.request_url, "http://arxiv.org/pdf/1");
        assert_eq!(recorded.final_url, "https://arxiv.org/pdf/1.pdf");
        assert_eq!(recorded.fetched_at, "2026-12-01T20:00:00Z");
        assert_eq!(recorded.document_id, id);
        assert_eq!(recorded.version, "v1");
        assert_eq!(recorded.work_identity, "arxiv:1706.03762");
        assert_eq!(recorded.restored_at, "2026-12-01T20:00:00Z");
        assert_eq!(recorded.restore_url, "https://arxiv.org/pdf/1.pdf");
        assert_eq!(recorded.text_pages, 6);
        assert_eq!(pdf_status_key(&saved), "paper.pdf.completed");
        assert_eq!(pdf_action(&saved), None);
        assert!(pdf_can_open(&saved));
        let missing = PdfDownload { local_available: Some(false), ..saved.clone() };
        assert_eq!(pdf_status_key(&missing), "paper.pdf.unavailable");
        assert_eq!(pdf_action(&missing), Some(PdfAction::Restore));
        assert!(!pdf_can_open(&missing));
        let fresh = PdfDownload { status: PdfJobStatus::NotStarted, has_receipt: false, paper_id: String::new(), local_available: None, ..saved.clone() };
        assert_eq!(pdf_action(&fresh), Some(PdfAction::Start));
        let kept = PdfDownload { status: PdfJobStatus::Failed, ..saved.clone() };
        assert_eq!(pdf_action(&kept), Some(PdfAction::RetryRestore));
        let dropped = PdfDownload { status: PdfJobStatus::Failed, has_receipt: false, ..saved };
        assert_eq!(pdf_action(&dropped), Some(PdfAction::Retry));
        assert!(parse_pdf_download(br#"{"resourceId":"ab","status":"done"}"#).is_err());
        assert!(pdf_download_request("status", &id, &id).is_some());
        assert!(pdf_download_request("delete", &id, &id).is_none());
        let source = parse_source_download(json!({"resourceId": source_id, "status": "source_available", "localAvailable": true, "stage": "available", "receipt": {"archiveDigest": source_id, "memberCount": 4, "texCount": 2, "revision": "v2"}}).to_string().as_bytes()).unwrap();
        assert_eq!(source.member_count, 4);
        assert_eq!(source.tex_count, 2);
        assert_eq!(source.digest, source_id);
        assert!(source.size.is_none() && source.source_page.is_empty() && source.byte_version.is_empty() && source.restored_at.is_empty());
        let recorded_source = parse_source_download(json!({"resourceId": source_id, "status": "source_available", "localAvailable": true, "restoredAt": "2026-12-01T20:00:00Z", "restoreFinalUrl": "https://arxiv.org/src/1", "previewRebuiltAt": "2026-12-02T20:00:00Z", "receipt": {"archiveDigest": source_id, "memberCount": 4, "texCount": 2, "revision": "v2", "size": 1536, "sourcePageUrl": "https://arxiv.org/abs/1", "requestUrl": "http://arxiv.org/src/1", "finalUrl": "https://arxiv.org/src/1.tar.gz", "fetchedAt": "2026-12-01T20:00:00Z", "format": "tar.gz", "mime": "application/gzip", "workIdentity": "arxiv:1706.03762", "explicitVersion": "b1"}}).to_string().as_bytes()).unwrap();
        assert_eq!(recorded_source.size, Some(1536));
        assert_eq!(recorded_source.source_page, "https://arxiv.org/abs/1");
        assert_eq!(recorded_source.request_url, "http://arxiv.org/src/1");
        assert_eq!(recorded_source.final_url, "https://arxiv.org/src/1.tar.gz");
        assert_eq!(recorded_source.fetched_at, "2026-12-01T20:00:00Z");
        assert_eq!(recorded_source.file_format, "tar.gz");
        assert_eq!(recorded_source.mime, "application/gzip");
        assert_eq!(recorded_source.work_identity, "arxiv:1706.03762");
        assert_eq!(recorded_source.byte_version, "b1");
        assert_eq!(recorded_source.rebuilt_at, "2026-12-02T20:00:00Z");
        assert_eq!(recorded_source.restored_at, "2026-12-01T20:00:00Z");
        assert_eq!(recorded_source.restore_url, "https://arxiv.org/src/1");
        assert_eq!(source_status_key(&source), "paper.texsource.available");
        assert_eq!(source_action(&source), None);
        let missing_source = SourceDownload { local_available: false, ..source.clone() };
        assert_eq!(source_status_key(&missing_source), "paper.texsource.unavailable");
        assert_eq!(source_action(&missing_source), Some(PdfAction::Restore));
        let kept_source = SourceDownload { status: SourceJobStatus::Failed, ..source.clone() };
        assert_eq!(source_action(&kept_source), Some(PdfAction::RetryRestore));
        let dropped_source = SourceDownload { status: SourceJobStatus::Failed, has_receipt: false, ..source.clone() };
        assert_eq!(source_action(&dropped_source), Some(PdfAction::Retry));
        let parsing = SourceDownload { status: SourceJobStatus::Running, parsing: true, has_receipt: false, ..source.clone() };
        assert_eq!(source_status_key(&parsing), "paper.texsource.parsing");
        assert_eq!(source_action(&parsing), Some(PdfAction::Cancel));
        assert!(source_can_browse(&source));
        assert!(!source_can_browse(&missing_source));
        let listing = parse_source_files(json!({"receipt": {"archiveDigest": source_id}, "limitations": ["Literal TeX structure only.", " ", "bad\nline", "x".repeat(401)], "members": [{"id": source_id, "path": "main.tex", "kind": "tex", "sha256": source_id, "lineCount": 40, "size": 1536}, {"id": "short", "path": "skip", "kind": "tex"}, {"id": source_id, "path": " fig.png ", "kind": "image", "warning": "Listed only; no conversion.", "previewSha256": source_id, "previewUrl": format!("/api/research/source-image/{source_id}/{source_id}"), "originalWidth": 800, "originalHeight": 600, "width": 400, "height": 300}]}).to_string().as_bytes()).unwrap();
        let files = listing.files;
        assert_eq!(files.len(), 2);
        assert_eq!(listing.archive, source_id);
        assert_eq!(listing.limitations, vec!["Literal TeX structure only.".to_string()]);
        assert_eq!(source_pixel_size(files[1].original_width, files[1].original_height).as_deref(), Some("800 × 600 px"));
        assert_eq!(source_pixel_size(files[1].preview_width, files[1].preview_height).as_deref(), Some("400 × 300 px"));
        assert_eq!(files[1].preview_digest, source_id);
        assert!(files[1].preview);
        assert!(source_file_blocked(&files[1]).is_none());
        let blocked = parse_source_files(json!({"members": [
            {"id": source_id, "path": "data.bin", "kind": "binary"},
            {"id": source_id, "path": "notes.tex", "kind": "unknown_encoding"},
            {"id": source_id, "path": "plot.png", "kind": "image", "previewUrl": "https://example.invalid/plot.png"}
        ]}).to_string().as_bytes()).unwrap();
        assert_eq!(source_file_blocked(&blocked.files[0]), Some("paper.texfile.no_preview"));
        assert_eq!(source_file_blocked(&blocked.files[1]), Some("paper.texfile.encoding"));
        assert!(!blocked.files[2].preview);
        assert_eq!(source_file_blocked(&blocked.files[2]), Some("paper.texfile.no_preview"));
        assert!(source_pixel_size(None, Some(4)).is_none());
        assert_eq!(files[0].size, Some(1536));
        assert!(files[0].warning.is_empty());
        assert_eq!(source_file_trailing("TeX", files[0].size, files[0].line_count, "{n} lines"), "TeX · 1.5 KiB · 40 lines");
        assert_eq!(files[1].warning, "Listed only; no conversion.");
        assert!(files[1].size.is_none());
        assert!(source_file_readable(&files[0]));
        assert!(files[0].structures.is_empty());
        assert!(!source_file_readable(&files[1]));
        let structured = parse_source_files(json!({"members": [{"id": source_id, "path": "main.tex", "kind": "tex", "structures": [
            {"kind": "section", "name": "Methods", "start": 80, "startLine": 12, "endLine": 40},
            {"kind": "caption", "name": "caption", "caption": "Figure 1", "startLine": 41, "endLine": 44},
            {"kind": "includegraphics", "reference": " figures/plot.png ", "startLine": 8, "endLine": 9},
            {"kind": "figure", "caption": "Plot", "context": "\\includegraphics{plot.png}", "startLine": 10, "endLine": 20},
            {"kind": "section", "startLine": 0, "endLine": 2},
            {"kind": "not a kind", "startLine": 1, "endLine": 2}
        ]}]}).to_string().as_bytes()).unwrap().files;
        assert_eq!(structured[0].structures.len(), 4);
        assert_eq!(structured[0].structures[0].name, "Methods");
        assert_eq!(structured[0].structures[0].start, Some(80));
        assert_eq!(structured[0].structures[1].start, None);
        let offset: serde_json::Value = serde_json::from_slice(&source_offset_request(&id, &source_id, &source_id, 80, Some(120)).unwrap()).unwrap();
        assert_eq!(offset["start"], 80);
        assert_eq!(offset["end"], 120);
        assert!(offset.get("startLine").is_none());
        let open_ended: serde_json::Value = serde_json::from_slice(&source_offset_request(&id, &source_id, &source_id, 80, Some(80)).unwrap()).unwrap();
        assert!(open_ended.get("end").is_none());
        assert_eq!(source_structure_notes(&structured[0].structures[0]), ("section: Methods".to_string(), Vec::<SourceStructureNote>::new()));
        assert_eq!(structured[0].structures[1].caption, "Figure 1");
        assert_eq!(source_structure_notes(&structured[0].structures[1]).0, "caption");
        assert_eq!(source_structure_notes(&structured[0].structures[1]).1, vec![SourceStructureNote::Caption("Figure 1".to_string())]);
        assert_eq!(source_structure_notes(&structured[0].structures[2]), ("includegraphics".to_string(), vec![SourceStructureNote::Reference("figures/plot.png".to_string())]));
        assert_eq!(source_structure_notes(&structured[0].structures[3]).1, vec![SourceStructureNote::Caption("Plot".to_string()), SourceStructureNote::Context("\\includegraphics{plot.png}".to_string())]);
        assert_eq!(files[1].path, "fig.png");
        let page = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 1, "endLine": 20, "totalLines": 40, "content": "\\section{A}", "start": 0, "nextLine": 21, "nextStart": 400}).to_string().as_bytes()).unwrap();
        assert_eq!(page.start, Some(0));
        assert_eq!(page.next_start, Some(400));
        assert_eq!(page.next_line, Some(21));
        let continued = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 12, "endLine": 20, "totalLines": 40, "content": "mid", "start": 80, "nextStart": 4880}).to_string().as_bytes()).unwrap();
        assert_eq!(continued.start, Some(80));
        assert_eq!(continued.next_start, Some(4880));
        assert_eq!(source_window_lines("a\nb\n", 12), vec![(12, "a".to_string()), (13, "b".to_string())]);
        assert!(source_window_lines("", 1).is_empty());
        assert!(source_window_lines("a", 0).is_empty());
        assert_eq!(source_mark(&source_id, 12).as_ref().map(|(id, line)| (id.as_str(), *line)), Some((source_id.as_str(), 12)));
        assert!(source_mark("short", 12).is_none());
        assert!(source_mark(&source_id, 0).is_none());
        assert!(source_line_marked(&source_id, 12, Some((&source_id, 12))));
        assert!(!source_line_marked(&source_id, 13, Some((&source_id, 12))));
        assert_eq!(page.content, "\\section{A}");
        assert!(page.notice.warning.is_empty());
        assert!(!page.notice.recorded);
        let empty = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 1, "endLine": 1, "totalLines": 1, "content": "", "observationWarning": " Empty source window contains no readable text; no reportable observation was recorded. ", "observationId": "ABCD".repeat(16)}).to_string().as_bytes()).unwrap();
        assert_eq!(empty.notice.warning, "Empty source window contains no readable text; no reportable observation was recorded.");
        assert!(!empty.notice.recorded);
        let kept = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 1, "endLine": 1, "totalLines": 1, "content": "A", "observationId": source_id}).to_string().as_bytes()).unwrap();
        assert!(kept.notice.recorded);
        assert!(source_list_request(&id, &source_id).is_some());
        assert!(source_read_request(&id, &source_id, &source_id, 0, None).is_none());
        let focused: serde_json::Value = serde_json::from_slice(&source_read_request(&id, &source_id, &source_id, 12, Some(31)).unwrap()).unwrap();
        assert_eq!(focused["startLine"], 12);
        assert_eq!(focused["endLine"], 31);
        let png = parse_source_image(json!({"type": "source_image", "mimeType": "image/png", "data": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "observationId": source_id}).to_string().as_bytes()).unwrap();
        assert!(png.bytes.starts_with(b"\x89PNG"));
        assert!(png.notice.recorded);
        assert!(source_image_request(&id, &source_id, &source_id).is_some());
        assert!(parse_source_image(br#"{"type":"source_image","mimeType":"image/jpeg","data":"aaaa"}"#).is_err());
        let compared = parse_source_comparison(json!({"status": "matched", "reason": "Literal caption matches only.", "matches": [
            {"source": {"memberPath": "main.tex", "archiveDigest": source_id, "memberDigest": source_id, "startLine": 12, "endLine": 14, "caption": "Figure 1"}, "pdf": {"paperId": id, "documentId": id, "fileDigest": source_id, "page": 3, "start": 4, "end": 12, "quote": "Figure 1"}},
            {"source": {"memberPath": " ", "startLine": 1, "endLine": 1}, "pdf": {"page": 1, "quote": "Dropped"}}
        ]}).to_string().as_bytes()).unwrap();
        assert!(compared.matched);
        assert_eq!(compared.matches.len(), 1);
        assert_eq!(compared.matches[0].paper_id, id);
        assert_eq!((compared.matches[0].document_id.as_str(), compared.matches[0].file_digest.as_str(), compared.matches[0].archive_digest.as_str(), compared.matches[0].member_digest.as_str(), compared.matches[0].start_line, compared.matches[0].end_line, compared.matches[0].page, compared.matches[0].start, compared.matches[0].end), (id.as_str(), source_id.as_str(), source_id.as_str(), source_id.as_str(), 12, 14, 3, 4, 12));
        let current = saved_pdf_version(json!({"localAvailable": true, "receipt": {"paperId": id, "documentId": id, "fileDigest": source_id}}).to_string().as_bytes()).unwrap().unwrap();
        assert_eq!(current.file_digest, source_id);
        assert!(saved_pdf_version(json!({"localAvailable": false, "receipt": {"paperId": id, "documentId": id, "fileDigest": source_id}}).to_string().as_bytes()).unwrap().is_none());
        assert!(!compared.notice.recorded);
        let unsaved = parse_source_comparison(json!({"status": "unresolved", "reason": "No literal caption matched.", "observationWarning": "Read delivered, but its observation could not be saved. This read cannot be added to a report; existing reports are unchanged."}).to_string().as_bytes()).unwrap();
        assert!(!unsaved.matched);
        assert!(unsaved.notice.warning.contains("could not be saved"));
        assert!(!unsaved.notice.recorded);
        assert!(source_compare_request(&id, &source_id, &id).is_some());
        assert!(parse_source_comparison(br#"{"status":"done"}"#).is_err());
        assert!(parse_source_page(br#"{"memberId":"short"}"#).is_err());
        assert!(parse_source_download(br#"{"resourceId":"cd","status":"done"}"#).is_err());
        assert!(source_download_request("start", &id, &source_id).is_some());
        assert!(matches!(parse_location(&format!("paper/{id}/pdf/{id}")), AppPlace::Paper(found) if found == id));
        assert!(matches!(parse_location(&format!("study/{id}")), AppPlace::Study(found) if found == id));
        assert!(matches!(parse_location(&format!("figure/{id}/{source_id}")), AppPlace::Figure { archive, member } if archive == id && member == source_id));
        assert!(matches!(parse_location(&format!("figure/{id}/{}", "A".repeat(64))), AppPlace::Unrecognized));
        assert!(matches!(parse_location(&format!("figure/{id}/{source_id}/extra")), AppPlace::Unrecognized));
        assert!(matches!(parse_location("paper/nope"), AppPlace::Unrecognized));
        let digest = "ef".repeat(32);
        assert!(matches!(parse_location(&format!("paper/{id}/pdf/{source_id}/{digest}/page/3")), AppPlace::Pinned(page) if page.paper_id == id && page.document_id == source_id && page.digest == digest && page.page == 3));
        assert!(matches!(parse_location(&format!("paper/{id}/pdf/{source_id}/{digest}/page/0")), AppPlace::Paper(_)));
        assert!(matches!(parse_location(&format!("paper/{id}/pdf/{source_id}/{digest}/page/3/extra")), AppPlace::Paper(_)));
        let pin = PinnedPage { paper_id: id.clone(), document_id: source_id.clone(), digest: digest.clone(), page: 3 };
        assert!(pinned_document_matches(json!({"document": {"id": source_id, "paperId": id, "fileDigest": digest, "pages": [{}, {}, {}]}}).to_string().as_bytes(), &pin));
        assert!(!pinned_document_matches(json!({"document": {"id": source_id, "paperId": id, "fileDigest": digest, "pages": [{}, {}]}}).to_string().as_bytes(), &pin));
        assert!(!pinned_document_matches(json!({"document": {"id": source_id, "paperId": id, "fileDigest": id, "pages": [{}, {}, {}]}}).to_string().as_bytes(), &pin));
        assert_eq!(pdf_document_path(&source_id).as_deref(), Some(format!("/api/pdf/{source_id}").as_str()));
        assert!(matches!(parse_location(&format!("report/{id}/citation/0")), AppPlace::Citation { report, index } if report == id && index == 0));
        assert!(matches!(parse_location(&format!("report/{id}/passage/{source_id}")), AppPlace::Passage { report, passage } if report == id && passage == source_id));
        assert!(matches!(parse_location(&format!("report/{id}/citation/0000000000")), AppPlace::Unrecognized));
        let attempt = "a".repeat(32);
        assert!(matches!(parse_location(&format!("fisher/{id}/attempt/{attempt}/receipt/{source_id}")), AppPlace::Fisher { item, attempt: found, receipt } if item == id && found == attempt && receipt == source_id));
        assert!(matches!(parse_location(&format!("fisher/{id}/attempt/{attempt}/receipt/{source_id}/extra")), AppPlace::Unrecognized));
        let report = json!({"intentId": id, "sections": [{"evidence": [{"paperId": id, "quote": "First", "passageId": source_id}, {"paperId": "short", "quote": "Dropped"}]}], "experiments": [{"evidence": [{"paperId": id, "quote": "Experiment"}]}], "matrix": {"cells": [{"evidence": [{"paperId": id, "quote": "Matrix", "passageId": digest}, {"paperId": id, "quote": "Matrix", "passageId": digest}]}]}});
        let bytes = report.to_string();
        assert!(matches!(lookup_report_citation(bytes.as_bytes(), &ReportLocate::Index(0)), CitationLookup::Found(found) if found.quote == "First" && found.paper_id == id && found.passage_id == source_id));
        assert!(matches!(lookup_report_citation(bytes.as_bytes(), &ReportLocate::Index(1)), CitationLookup::Unavailable));
        assert!(matches!(lookup_report_citation(bytes.as_bytes(), &ReportLocate::Index(2)), CitationLookup::Found(found) if found.quote == "Matrix"));
        assert!(matches!(lookup_report_citation(bytes.as_bytes(), &ReportLocate::Passage(digest.clone())), CitationLookup::Found(found) if found.quote == "Matrix"));
        let ambiguous = json!({"sections": [{"evidence": [{"paperId": id, "passageId": source_id, "quote": "One"}, {"paperId": id, "passageId": source_id, "quote": "Two"}]}]});
        assert!(matches!(lookup_report_citation(ambiguous.to_string().as_bytes(), &ReportLocate::Passage(source_id.clone())), CitationLookup::Ambiguous));
        assert_eq!(report_intent_id(bytes.as_bytes()).as_deref(), Some(id.as_str()));
        assert_eq!(intent_identity(json!({"id": id}).to_string().as_bytes()).as_deref(), Some(id.as_str()));
        assert_eq!(paper_api_path(&id).as_deref(), Some(format!("/api/papers/{id}").as_str()));
    }

    #[test]
    fn saved_html_outline_keeps_headings() {
        let id = "ab".repeat(32);
        let revisions = parse_html_revisions(json!({"revisions": [{"id": id, "source": {"url": "https://arxiv.org/html/1"}}, {"id": "short"}]}).to_string().as_bytes()).unwrap();
        assert_eq!(revisions.len(), 1);
        assert_eq!(revisions[0].url, "https://arxiv.org/html/1");
        let outline = parse_html_outline(json!({"items": [{"id": "h1", "title": "Methods", "level": 2}, {"id": " ", "title": "Dropped", "level": 1}], "nextStart": 64}).to_string().as_bytes()).unwrap();
        assert_eq!(outline.headings.len(), 1);
        assert_eq!(outline.headings[0].level, 2);
        assert_eq!(outline.next_start, Some(64));
        assert!(html_outline_request(&id, 64).is_some());
        let block = parse_html_block(json!({"blockId": "h1", "kind": "heading", "content": "Methods", "nextStart": 7}).to_string().as_bytes()).unwrap();
        assert_eq!(block.content, "Methods");
        assert_eq!(block.next_start, Some(7));
        let table = parse_html_block(json!({"blockId": "t1", "kind": "table"}).to_string().as_bytes()).unwrap();
        assert!(table.content.is_empty());
        assert!(html_list_request(&id).is_some());
        assert!(html_read_request(&id, "h1", 0).is_some());
        assert!(html_read_request(&id, "bad id", 0).is_none());
        assert_eq!(html_document_path(&id).as_deref(), Some(format!("/api/paper-documents/{id}").as_str()));
        let images = parse_html_images(json!({"status": "partial", "assets": [{"digest": id, "mime": "image/png", "bytes": 70, "url": "https://arxiv.org/html/1/fig.png"}, {"digest": "short", "mime": "image/png"}, {"digest": id, "mime": "image/svg+xml"}]}).to_string().as_bytes()).unwrap();
        assert!(images.partial);
        assert_eq!(images.assets.len(), 1);
        assert_eq!(images.assets[0].mime, HtmlImageMime::Png);
        assert_eq!(images.assets[0].url, "https://arxiv.org/html/1/fig.png");
        assert_eq!(html_images_path(&id).as_deref(), Some(format!("/api/paper-documents/{id}/images").as_str()));
        assert_eq!(html_image_path(&id, &id).as_deref(), Some(format!("/api/paper-documents/{id}/images/{id}").as_str()));
        let png = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==").unwrap();
        assert_eq!(parse_html_image(HtmlImageMime::Png, &png).unwrap(), png);
        assert!(parse_html_image(HtmlImageMime::Jpeg, &png).is_err());
        assert!(parse_html_block(br#"{"blockId":""}"#).is_err());
    }

    #[test]
    fn saved_search_keeps_addressable_passages() {
        let paper = "cd".repeat(32);
        let file = "ab".repeat(32);
        let payload = json!({
            "query": "attention",
            "totalMatches": 3,
            "returned": 2,
            "truncated": true,
            "queryTruncated": true,
            "items": [
                {"id": "hit-1", "content": "Attention is all you need", "heading": "Abstract", "page": null, "start": 0, "end": 9,
                 "source": {"paperId": paper, "title": "Attention", "contentKind": "abstract", "fetchedAt": "2026-03-01T00:00:00Z", "url": "https://example.invalid/a", "fileDigest": "not-a-digest", "contentDigest": paper}},
                {"id": "hit-2", "content": "page line", "heading": "", "page": 2, "start": 4, "end": 8,
                 "source": {"paperId": paper, "title": "Attention", "url": "http://example.invalid/pdf", "documentId": file, "fileDigest": file, "contentDigest": paper}},
                {"id": "", "content": "dropped", "source": {"paperId": paper, "title": "Attention"}}
            ]
        });
        let found = parse_search(payload.to_string().as_bytes()).unwrap();
        assert_eq!(found.items.len(), 2);
        assert_eq!(found.items[0].paper_id, paper);
        assert_eq!(found.items[1].page, Some(2));
        assert_eq!(found.items[1].document_id, file);
        assert_eq!((found.items[1].start, found.items[1].end), (Some(4), Some(8)));
        assert!(found.items[0].document_id.is_empty());
        let caption = hit_caption(&found.items[0]);
        assert_eq!(caption.year, "2026");
        assert_eq!(caption.kind_key, Some("paper.content.abstract"));
        assert_eq!(caption.heading, "Abstract");
        let page = hit_caption(&found.items[1]);
        assert_eq!(page.kind_key, Some("paper.search.pdf"));
        assert_eq!(page.page, Some(2));
        assert_eq!(found.items[0].url, "https://example.invalid/a");
        assert_eq!(found.items[0].digest, paper);
        assert!(found.items[1].url.is_empty());
        assert_eq!(found.items[1].digest, file);
        assert_eq!(library_retained(true), Some("paper.library.retained"));
        assert_eq!(library_retained(false), None);
        assert!(library_unavailable(false, true));
        assert!(!library_unavailable(true, true));
        assert!(!library_unavailable(false, false));
        assert_eq!(library_refresh_notice(true, true), Some("paper.library.updating"));
        assert_eq!(library_refresh_notice(true, false), None);
        assert_eq!(library_refresh_notice(false, true), None);
        assert_eq!(search_retained(true), Some("paper.search.retained"));
        assert_eq!(search_retained(false), None);
        assert!(library_search_hides_papers(true, false, false));
        assert!(library_search_hides_papers(false, true, false));
        assert!(!library_search_hides_papers(true, true, true));
        assert_eq!(library_search_notice(true), Some("paper.search.loading"));
        assert_eq!(library_search_notice(false), None);
        assert_eq!(found.items[0].start, Some(0));
        assert_eq!(found.items[0].end, Some(9));
        let focused = focus_saved_text("Attention is all you need", 0, 9).unwrap();
        assert_eq!(focused.matched, "Attention");
        assert_eq!(focused.after, " is all you need");
        assert_eq!(focused.line, 1);
        assert_eq!(focus_saved_text("one\ntwo", 4, 7).unwrap().line, 2);
        assert_eq!(focus_lead("short"), "short");
        assert_eq!(focus_lead(&format!("{}\nKeep", "a".repeat(300))), "Keep");
        assert_eq!(focus_lead(&"b".repeat(300)).chars().count(), 240);
        assert!(focus_saved_text("Attention", 3, 3).is_none());
        assert_eq!(found.total_matches, 3);
        assert_eq!(found.returned, 2);
        assert!(found.truncated && found.query_truncated);
        assert_eq!(passage_marks("Attention is all", &["all".into(), "attention".into(), "a".into()]), vec![("Attention".into(), true), (" is ".into(), false), ("all".into(), true)]);
        assert!(parse_search(br#"{"query":"  "}"#).is_err());
    }

    #[test]
    fn import_request_requires_https_snapshot() {
        let body = import_request("A paper", "https://example.invalid/a", "Exact text", ContentKind::FullText).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["contentKind"], "full-text");
        assert_eq!(value["authors"], serde_json::json!([]));
        assert_eq!(import_request("  ", "https://example.invalid/a", "text", ContentKind::Abstract), Err("paper.import.required"));
        assert_eq!(import_request("A paper", "http://example.invalid/a", "text", ContentKind::Report), Err("paper.import.url_https"));
        assert_eq!(import_request(&"t".repeat(1001), "https://example.invalid/a", "text", ContentKind::FullText), Err("paper.import.too_long"));
        assert_eq!(pdf_import_path("Paper 1.pdf").unwrap(), "/api/pdf/import?filename=Paper%201.pdf");
        assert_eq!(pdf_import_path("论文.pdf").unwrap(), "/api/pdf/import?filename=%E8%AE%BA%E6%96%87.pdf");
        assert_eq!(pdf_import_path("../secret.pdf"), Err("paper.import.pdf_name"));
        assert_eq!(pdf_import_path(" "), Err("paper.import.pdf_name"));
        assert!(accept_pdf(b"%PDF-1.7\n").is_ok());
        assert_eq!(accept_pdf(b"not a pdf"), Err("paper.import.pdf_file"));
        let mut oversized = vec![0_u8; PDF_IMPORT_LIMIT + 1];
        oversized[..5].copy_from_slice(b"%PDF-");
        assert_eq!(accept_pdf(&oversized), Err("paper.import.pdf_file"));
        let notes = snapshot_file("Notes.md", b"\xEF\xBB\xBFExact text").unwrap();
        assert_eq!(notes.title, "Notes");
        assert_eq!(notes.content, "Exact text");
        assert_eq!(snapshot_file("a.b.markdown", b"x").unwrap().title, "a.b");
        assert_eq!(snapshot_file("nope.pdf", b"x"), Err("paper.import.file_invalid"));
        assert_eq!(snapshot_file("bad.txt", b"\xff"), Err("paper.import.file_invalid"));
        assert_eq!(snapshot_file("big.txt", &vec![b'a'; 500_001]), Err("paper.import.file_invalid"));
        assert_eq!(snapshot_file("edge.txt", &vec![b'a'; 500_000]).unwrap().content.len(), 500_000);
    }

    #[test]
    fn research_link_keeps_ready_resources_and_reference_commit() {
        let paper = "a".repeat(64);
        let pdf = "b".repeat(64);
        let source = "d".repeat(64);
        let zip = "e".repeat(64);
        let asset = "f".repeat(64);
        let draft = parse_import_draft(json!({"id": paper, "seedUrl": "https://arxiv.org/abs/1706.03762", "status": "ready", "warnings": ["Version is explicit"], "resources": [
            {"id": paper, "kind": "paper", "title": "Attention", "url": "https://arxiv.org/abs/1706.03762v1", "revision": "v1", "workIdentity": "arxiv:1706.03762", "assets": [{"id": asset, "filename": "notes.txt", "size": 12, "license": "MIT"}, {"id": "9".repeat(64), "filename": "bare.txt", "license": "   "}]},
            {"id": pdf, "kind": "pdf_candidate", "title": "PDF", "url": "https://arxiv.org/pdf/1706.03762v1", "revision": "v1"},
            {"id": source, "kind": "source_archive", "title": "TeX", "url": "https://arxiv.org/src/1706.03762v1", "revision": "v1", "workIdentity": "arxiv:1706.03762"},
            {"id": zip, "kind": "source_archive", "title": "Zip", "url": "https://example.invalid/source.zip"},
            {"id": "1".repeat(64), "kind": "source_archive", "title": "Unversioned", "url": "https://arxiv.org/src/1", "workIdentity": "arxiv:1706.03762"},
            {"id": "c".repeat(64), "kind": "note", "title": "Dropped", "url": "https://example.invalid/x"}
        ]}).to_string().as_bytes()).unwrap();
        assert_eq!(draft.status, ImportStatus::Ready);
        assert_eq!(draft.resources.len(), 5);
        assert_eq!(draft.resources[1].kind, "pdf_candidate");
        assert!(draft.resources[0].html);
        assert!(draft.resources[2].source_download);
        assert!(!draft.resources[3].source_download);
        assert_eq!(draft.resources[0].assets[0].filename, "notes.txt");
        assert_eq!(draft.resources[0].assets[0].size, Some(12));
        assert_eq!(draft.resources[0].assets[0].license, "MIT");
        assert!(draft.resources[0].assets[1].size.is_none() && draft.resources[0].assets[1].license.is_empty());
        assert_eq!(selected_asset_bytes(&[Some(12), Some(4)]), Some(16));
        assert!(selected_asset_bytes(&[Some(12), None]).is_none());
        assert!(selected_asset_bytes(&[]).is_none());
        assert!(repeated_pdf_url(&draft.resources, &[pdf.clone()], &draft.resources[1]).is_none());
        let pair = parse_import_draft(json!({"id": paper, "seedUrl": "https://arxiv.org/abs/1", "status": "ready", "resources": [
            {"id": pdf, "kind": "pdf_candidate", "title": "A", "url": "https://arxiv.org/pdf/1", "originalUrl": "https://arxiv.org/pdf/1", "revision": "v1", "workIdentity": "arxiv:1"},
            {"id": "8".repeat(64), "kind": "pdf_candidate", "title": "B", "url": "https://arxiv.org/pdf/2", "originalUrl": "http://example.invalid/2", "revision": "v1", "workIdentity": "arxiv:1"}
        ]}).to_string().as_bytes()).unwrap();
        let members = vec![pdf.clone(), "8".repeat(64)];
        assert_eq!(repeated_pdf_url(&pair.resources, &members, &pair.resources[0]).as_deref(), Some("https://arxiv.org/pdf/1"));
        assert_eq!(repeated_pdf_url(&pair.resources, &members, &pair.resources[1]).as_deref(), Some("https://arxiv.org/pdf/2"));
        assert!(source_needs_version(&draft.resources[4]));
        assert!(!source_needs_version(&draft.resources[2]) && !source_needs_version(&draft.resources[3]));
        let none: &[String] = &[];
        let references = research_commit_request(&draft.id, &draft.resources, &[paper.clone()], none, none, none, none, false).unwrap();
        let references: serde_json::Value = serde_json::from_slice(&references).unwrap();
        assert!(references.get("confirmedDownloads").is_none());
        assert_eq!(references["pdfIds"], json!([]));
        assert_eq!(research_commit_request(&draft.id, &draft.resources, &[paper.clone(), pdf.clone()], &[pdf.clone()], none, none, none, false), Err("paper.import.link_confirm"));
        let saved = research_commit_request(&draft.id, &draft.resources, &[paper.clone(), pdf.clone(), source.clone()], &[pdf.clone()], &[source.clone()], &[paper.clone()], &[asset.clone()], true).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&saved).unwrap();
        assert_eq!(saved["confirmedDownloads"], true);
        assert_eq!(saved["sourceIds"][0], source);
        assert_eq!(saved["htmlIds"][0], paper);
        assert_eq!(saved["downloadIds"][0], asset);
        assert_eq!(research_commit_request(&draft.id, &draft.resources, &[zip.clone()], none, &[zip.clone()], none, none, true), Err("paper.import.link_source"));
        let refreshed = research_refresh_request("https://arxiv.org/abs/1706.03762").unwrap();
        let refreshed: serde_json::Value = serde_json::from_slice(&refreshed).unwrap();
        assert_eq!(refreshed["refresh"], true);
        let saved_rows = parse_saved_inspections(json!({"drafts": [{"id": paper, "seedUrl": "https://arxiv.org/abs/1706.03762", "status": "ready"}, {"id": pdf, "seedUrl": "https://arxiv.org/abs/1", "status": "later"}]}).to_string().as_bytes()).unwrap();
        assert_eq!(saved_rows.len(), 1);
        assert_eq!(saved_rows[0].status, ImportStatus::Ready);
        assert_eq!(research_inspect_request("http://arxiv.org/abs/1"), Err("paper.import.link_url"));
        assert_eq!(research_inspect_request("https://localhost/paper"), Err("paper.import.link_url"));
        assert_eq!(research_inspect_request("https://arxiv.org/abs/1?token=secret"), Err("paper.import.link_url"));
        assert!(research_draft_request(&paper, true).is_some());
        assert_eq!(committed_bundle_id(json!({"id": paper}).to_string().as_bytes()).unwrap(), paper);
    }

    #[test]
    fn literature_search_keeps_public_hits_and_source_warnings() {
        let payload = json!({
            "query": {"query": "attention", "sources": ["alphaxiv", "openalex"], "priority": "popular"},
            "items": [
                {"source": "alphaxiv", "id": "1706.03762", "title": "Attention", "authors": ["A"], "publicationDate": "2017-06-12T00:00:00Z", "abstract": "A method", "citations": 12, "citationSource": "openalex", "hfVotes": 8, "githubStars": 12, "url": "https://example.invalid/a", "pdfUrl": "http://example.invalid/a.pdf", "fullTextUrl": "https://example.invalid/full", "doi": "10.1/x", "githubUrl": "http://github.com/x", "projectUrl": "https://example.invalid/proj", "paperUrl": "https://example.invalid/paper", "thumbnailId": "1706.03762", "thumbnailUrl": "https://cdn-thumbnails.huggingface.co/social-thumbnails/papers/1706.03762.png", "alternatives": [{"source": "openalex", "id": "W1", "url": "https://example.invalid/alt"}]},
                {"source": "pubmed", "id": "9", "title": "beta", "publicationDate": "2016", "hfVotes": -1, "citationSource": "bad source", "thumbnailId": "1706.03762v1", "thumbnailUrl": "https://example.invalid/thumb.png"}
            ],
            "warnings": [{"source": "pubmed", "message": "unavailable"}]
        });
        let found = parse_literature(payload.to_string().as_bytes()).unwrap();
        assert_eq!(found.query, "attention");
        assert_eq!(found.items.len(), 2);
        assert_eq!(found.warnings, vec!["pubmed: unavailable".to_string()]);
        assert_eq!(publication_day(&found.items[0].published), "2017-06-12");
        assert_eq!(found.items[0].citations, Some(12));
        assert_eq!(found.items[0].citation_source, "openalex");
        assert_eq!(found.items[0].votes, Some(8));
        assert_eq!(found.items[0].stars, Some(12));
        assert!(found.cited_scope);
        assert!(found.items[1].votes.is_none());
        assert!(found.items[1].citation_source.is_empty());
        assert!(found.items[0].full_text);
        assert!(found.items[0].pdf_url.is_empty());
        assert_eq!(found.items[0].doi_url, "https://doi.org/10.1/x");
        assert!(found.items[0].github_url.is_empty());
        assert_eq!(found.items[0].thumbnail_id, "1706.03762");
        assert!(is_thumbnail_url(&found.items[0].thumbnail_url));
        assert!(found.items[1].thumbnail_id.is_empty() && found.items[1].thumbnail_url.is_empty());
        assert_eq!(thumbnail_path("1706.03762").as_deref(), Some("/api/paper-thumbnails/1706.03762.png"));
        assert!(thumbnail_path("1706.03762v1").is_none());
        assert!(accept_thumbnail(b"\x89PNG\r\n\x1a\n"));
        assert!(!accept_thumbnail(b"GIF89a"));
        assert_eq!(thumbnail_ids(&found.items), vec!["1706.03762".to_string()]);
        assert_eq!(hit_links(&found.items[0]).iter().map(|(kind, _)| *kind).collect::<Vec<_>>(), vec![HitLinkKind::Original, HitLinkKind::FullText, HitLinkKind::Project, HitLinkKind::Doi, HitLinkKind::Source, HitLinkKind::Image]);
        assert_eq!(hit_links(&found.items[0]).iter().find(|(kind, _)| *kind == HitLinkKind::Source).map(|(_, url)| url.as_str()), Some("https://example.invalid/paper"));
        assert_eq!(hit_links(&found.items[0]).last().map(|(_, url)| url.as_str()), Some("https://cdn-thumbnails.huggingface.co/social-thumbnails/papers/1706.03762.png"));
        assert_eq!(literature_warning_key(1, 2), Some("paper.literature.warn_one"));
        assert_eq!(literature_warning_key(2, 2), Some("paper.literature.warn_many"));
        assert!(literature_warning_key(1, 0).is_none());
        assert!(literature_warning_key(0, 2).is_none());
        assert_eq!(literature_status(true, false, true), Some("paper.literature.refreshing"));
        assert_eq!(literature_status(false, true, true), Some("paper.literature.retained"));
        assert_eq!(literature_status(true, true, true), Some("paper.literature.retained"));
        assert!(literature_status(true, false, false).is_none());
        assert_eq!(literature_first_search(true, false), Some("paper.search.loading"));
        assert_eq!(literature_first_search(true, true), None);
        assert_eq!(literature_first_search(false, false), None);
        assert_eq!(discovery_hold_notice(true, false, true), Some("paper.loading"));
        assert_eq!(discovery_hold_notice(false, true, true), Some("paper.discover.retained"));
        assert_eq!(discovery_hold_notice(false, true, false), None);
        assert_eq!(discovery_library_notice(true, true), Some("paper.discover.library_failed"));
        assert_eq!(discovery_library_notice(false, true), None);
        let missed = ("openalex:W1".to_string(), "missing".to_string());
        assert_eq!(add_failure(Some(&missed), "openalex:W1"), Some("missing"));
        assert_eq!(add_failure(Some(&missed), "read:W1"), None);
        assert_eq!(found.items[0].alternatives[0].url, "https://example.invalid/alt");
        assert!(!found.items[1].full_text);
        assert_eq!(shown_hits(&found.items, LiteratureOrder::Title, false).iter().map(|hit| hit.title.as_str()).collect::<Vec<_>>(), vec!["Attention", "beta"]);
        assert_eq!(shown_hits(&found.items, LiteratureOrder::Relevance, true).len(), 1);
        let mut saved = paper('a', "Attention", "");
        saved.source = "alphaxiv".into();
        saved.source_id = "1706.03762".into();
        assert_eq!(saved_hit(&[saved], &found.items[0]).is_some(), true);
        let body = literature_request("  attention  ", None, LiteratureOrder::Relevance).unwrap();
        let request: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(request["query"], "attention");
        assert_eq!(request["priority"], "default");
        assert_eq!(request["sources"].as_array().unwrap().len(), literature_sources().len());
        let newest = literature_request("attention", Some("pubmed"), LiteratureOrder::Newest).unwrap();
        let newest: serde_json::Value = serde_json::from_slice(&newest).unwrap();
        assert_eq!(newest["priority"], "recency");
        assert_eq!(literature_request("attention", None, LiteratureOrder::Cited).map(|body| serde_json::from_slice::<serde_json::Value>(&body).unwrap()["priority"].as_str().unwrap().to_string()).unwrap(), "popular");
        assert_eq!(LiteratureOrder::Title.priority(), "default");
        assert!(literature_request("", None, LiteratureOrder::Relevance).is_err());
        assert!(literature_request("attention", Some("local"), LiteratureOrder::Relevance).is_err());
        let read = read_paper_request("  https://arxiv.org/abs/1706.03762  ", None).unwrap();
        let read: serde_json::Value = serde_json::from_slice(&read).unwrap();
        assert_eq!(read["id"], "https://arxiv.org/abs/1706.03762");
        assert_eq!(read["full"], true);
        assert!(read.get("source").is_none());
        let sourced = read_paper_request("1706.03762", Some("alphaxiv")).unwrap();
        let sourced: serde_json::Value = serde_json::from_slice(&sourced).unwrap();
        assert_eq!(sourced["source"], "alphaxiv");
        assert_eq!(sourced["full"], true);
        assert!(read_paper_request("bad id", None).is_err());
        assert!(read_paper_request("1706.03762", Some("local")).is_err());
        assert!(read_paper_request("", None).is_err());
        assert!(read_paper_request(&"a".repeat(251), None).is_err());
        let batch = "cd".repeat(32);
        let huge = "a".repeat(120_001);
        let found = parse_discovery(json!({"id": batch, "seedId": batch, "seedTitle": "Seed", "work": {"id": "W1", "title": "Seed work"}, "fetchedAt": "2026-12-12T00:00:00Z", "items": [
            {"id": "W12", "title": "Related", "publicationDate": "2024-01-02", "authors": ["Ada"], "abstract": "A method", "citations": 1200, "url": "http://example.invalid/x", "fullTextUrl": "https://example.invalid/full"},
            {"id": "W13", "title": "Bare", "abstract": " ", "citations": -1, "url": "https://example.invalid/bare", "authors": ["", "Lin"]},
            {"id": "W14", "title": "Long", "abstract": huge},
            {"id": "nope", "title": "Dropped"}
        ]}).to_string().as_bytes()).unwrap();
        assert_eq!(found.work_id, "W1");
        assert_eq!(found.work_title, "Seed work");
        assert_eq!(found.fetched_at, "2026-12-12T00:00:00Z");
        assert_eq!(found.works.len(), 3);
        assert_eq!(found.works[0].published, "2024-01-02");
        assert_eq!(found.works[0].year(), "2024");
        assert_eq!(found.works[0].authors, vec!["Ada".to_string()]);
        assert!(found.works[0].readable());
        assert_eq!(found.works[0].citations, Some(1200));
        assert_eq!(grouped_count(1200), "1,200");
        assert_eq!(grouped_count(12), "12");
        assert!(found.works[0].url.is_empty());
        assert_eq!(found.works[0].original(), "https://example.invalid/full");
        assert!(!found.works[1].readable());
        assert!(found.works[1].year().is_empty());
        assert_eq!(found.works[1].authors, vec!["Lin".to_string()]);
        assert_eq!(found.works[1].citations, None);
        assert_eq!(found.works[1].original(), "https://example.invalid/bare");
        assert!(!found.works[2].readable());
        assert!(found.works[2].abstract_text.is_empty());
        let read = discovery_read_request(&batch, "W12").unwrap();
        let read: serde_json::Value = serde_json::from_slice(&read).unwrap();
        assert_eq!(read["workId"], "W12");
        assert!(discovery_read_request("short", "W12").is_none());
        let path = format!("/api/discoveries/{batch}");
        assert_eq!(discovery_path(&batch).as_deref(), Some(path.as_str()));
        let seed = "ab".repeat(32);
        let started = discover_request(&seed, "citing", 2, Some("W12")).unwrap();
        let started: serde_json::Value = serde_json::from_slice(&started).unwrap();
        assert_eq!(started["relation"], "citing");
        assert_eq!(started["workId"], "W12");
        assert!(discover_request(&seed, "nearby", 1, None).is_none());
        let choice = parse_discover_result(json!({"status": "choose-seed", "candidates": [{"id": "W99", "title": "Match"}]}).to_string().as_bytes()).unwrap();
        assert!(matches!(choice, DiscoverResult::Choose(items) if items.len() == 1));
        let save = save_found_request("alphaxiv", "1706.03762").unwrap();
        let save: serde_json::Value = serde_json::from_slice(&save).unwrap();
        assert_eq!(save["full"], true);
        assert!(save_found_request("local", "1706.03762").is_err());
    }

    #[test]
    fn saved_report_keeps_sections_and_exact_quotes() {
        let id = "ab".repeat(32);
        let payload = json!({
            "id": id,
            "intentId": id,
            "title": "Notes",
            "limitations": "Unverified",
            "acceptance": "unverified",
            "sections": [{
                "heading": "Method",
                "content": "The source says this.",
                "paperIds": [id, "short", id],
                "evidence": [{"paperId": id, "passageId": id, "quote": "Exact sentence"}]
            }, {
                "heading": "Indexed",
                "content": "See [cell](evidence:2).",
                "evidence": [{"quote": "  "}, {"paperId": id, "quote": "Second cell"}, {"paperId": id, "quote": "Ninth"}, {"paperId": id, "quote": "Tenth"}, {"paperId": id, "quote": "Eleventh"}, {"paperId": id, "quote": "Twelfth"}, {"paperId": id, "quote": "Thirteenth"}, {"paperId": id, "quote": "Fourteenth"}, {"paperId": id, "quote": "Dropped"}]
            }],
            "experiments": [
                {"title": "Rerun", "status": "passed", "expected": "Same table", "observed": "Same table", "limitations": "One seed", "paperIds": [id], "evidence": [{"paperId": id, "quote": "Exact sentence"}], "commands": ["python check.py"], "files": [{"path": "check.py", "content": "print(1)"}]},
                {"title": "Dropped", "status": "other"}
            ],
            "matrix": {
                "columns": [{"id": "dose", "label": "Dose"}, {"id": "dose", "label": "Duplicate"}, {"id": "", "label": "Dropped"}],
                "cells": [
                    {"paperId": id, "columnId": "dose", "value": "10 mg", "status": "supported", "evidence": [{"quote": "Exact sentence"}]},
                    {"paperId": id, "columnId": "dose", "value": "again", "status": "supported", "evidence": [{"quote": "Second"}]},
                    {"paperId": id, "columnId": "missing-column", "value": "no", "status": "supported", "evidence": [{"quote": "No"}]},
                    {"paperId": "short", "columnId": "dose", "value": "no", "status": "conflict", "evidence": [{"quote": "A"}, {"quote": "B"}]}
                ]
            }
        });
        let report = parse_report(payload.to_string().as_bytes()).unwrap();
        assert_eq!(report.sections[0].quotes[0].quote, "Exact sentence");
        assert!(report.sections[1].quotes[0].quote.is_empty());
        assert_eq!(report.sections[1].quotes[1].quote, "Second cell");
        assert_eq!(report.sections[1].quotes[1].paper_id, id);
        assert_eq!(report.sections[1].quotes.len(), 8);
        assert_eq!(report.sections[0].quotes[0].paper_id, id);
        assert_eq!(report.sections[0].quotes[0].passage_id, id);
        assert_eq!(report.sections[0].paper_ids, vec![id.clone()]);
        assert_eq!(report.experiments[0].paper_ids, vec![id.clone()]);
        assert!(!report.pages);
        let paged = parse_report(json!({"id": id, "title": "Notes", "presentation": "pages", "sections": [{"heading": "Method", "content": ""}]}).to_string().as_bytes()).unwrap();
        assert!(paged.pages);
        let plain = parse_report(json!({"id": id, "title": "Notes", "presentation": "html", "sections": [{"heading": "Method", "content": ""}]}).to_string().as_bytes()).unwrap();
        assert!(!plain.pages);
        assert_eq!(report.intent_id, id);
        assert_eq!(report.experiments.len(), 1);
        assert_eq!(report.experiments[0].title, "Rerun");
        assert_eq!(report.experiments[0].status, ExperimentStatus::Passed);
        assert_eq!(report.experiments[0].commands, vec!["python check.py".to_string()]);
        assert_eq!(report.experiments[0].quotes[0].quote, "Exact sentence");
        assert_eq!(report.experiments[0].files[0].path, "check.py");
        assert!(evidence_request(&id, &id, "Exact sentence", &id).is_some());
        assert!(evidence_request(&id, &id, "  ", "").is_none());
        let located = parse_evidence_place(json!({"quote": "Exact line", "heading": "Page 3", "before": "See ", "after": " here", "pdf": {"pages": [3], "rects": [{"x": 2.0, "y": 0.0, "width": 0.1, "height": 0.1}], "anchor": {"page": 3, "start": 4, "end": 14, "rects": [{"x": 0.25, "y": 0.5, "width": 0.25, "height": 0.125}]}}}).to_string().as_bytes()).unwrap();
        assert!(matches!(located.place, EvidencePlace::One(focus) if (focus.page, focus.start, focus.end) == (3, 4, 14) && focus.rects == vec![PdfRegion { x: 0.25, y: 0.5, width: 0.25, height: 0.125 }]));
        assert_eq!(located.context.quote, "Exact line");
        assert_eq!(located.context.heading, "Page 3");
        assert_eq!(located.context.before, "See ");
        assert!(!located.context.page_only);
        let pages_only = parse_evidence_place(json!({"pdf": {"pages": [2], "verification": "page-text-match"}}).to_string().as_bytes()).unwrap();
        assert!(matches!(pages_only.place, EvidencePlace::One(ref focus) if focus.end == 0 && focus.rects.is_empty() && !evidence_match(focus)));
        let marked = parse_evidence_place(json!({"pdf": {"pages": [4], "rects": [{"x": 0.5, "y": 0.25, "width": 0.25, "height": 0.25}]}}).to_string().as_bytes()).unwrap();
        assert!(matches!(marked.place, EvidencePlace::One(focus) if focus.page == 4 && focus.rects == vec![PdfRegion { x: 0.5, y: 0.25, width: 0.25, height: 0.25 }]));
        assert!(pages_only.context.page_only);
        let choices = parse_evidence_place(json!({"pdf": {"pages": [2], "candidateCount": 8, "candidates": [{"page": 2, "start": 1, "end": 4, "rects": [{"x": 0.25, "y": 0.25, "width": 0.25, "height": 0.25}]}, {"page": 5, "start": 8, "end": 11}]}}).to_string().as_bytes()).unwrap();
        assert!(matches!(choices.place, EvidencePlace::Choices(items) if items.places.len() == 2 && items.total == 8 && items.places[1].page == 5 && items.places[0].rects.len() == 1 && items.places[1].rects.is_empty() && items.places.iter().all(evidence_match)));
        let matrix = report.matrix.unwrap();
        assert_eq!(matrix.columns.len(), 1);
        assert_eq!(matrix.columns[0].label, "Dose");
        assert_eq!(matrix.cells.len(), 1);
        assert_eq!(matrix.cells[0].status, ReportCellStatus::Supported);
        assert_eq!(matrix.cells[0].value, "10 mg");
        assert_eq!(matrix.cells[0].quotes, vec!["Exact sentence".to_string()]);
        assert_eq!(matrix.cells[0].passage_ids, vec!["".to_string()]);
        let corrected = parse_report_matrix_state(json!({"matrix": payload["matrix"], "revisions": [{"version": 2, "reason": "Checked the table", "cell": {"value": "5 mg", "status": "supported"}}, {"version": 0, "cell": {"status": "supported"}}]}).to_string().as_bytes()).unwrap();
        assert_eq!(corrected.revisions.len(), 1);
        assert_eq!(corrected.revisions[0].value, "5 mg");
        assert_eq!(report_matrix_path(&id).as_deref(), Some(format!("/api/reports/{id}/matrix").as_str()));
        assert!(matrix_missing_request(&id, "dose", "Checked the table").is_some());
        assert!(matrix_missing_request(&id, "dose", &"n".repeat(2001)).is_none());
        assert!(matrix_missing_request("short", "dose", "").is_none());
        assert!(matrix_value_request(&id, "dose", "5 mg", &["Exact sentence".into()], &[], false, "Checked").is_some());
        assert!(matrix_value_request(&id, "dose", "5 mg", &["A".into(), "A".into()], &[], true, "").is_none());
        assert!(matrix_value_request(&id, "dose", "  ", &["Exact sentence".into()], &[], false, "").is_none());
        let replaced = matrix_quote_request(&id, "dose", "5 mg", &["Old".into(), "Other".into()], "New", true, "").unwrap();
        let replaced: serde_json::Value = serde_json::from_slice(&replaced).unwrap();
        assert_eq!(replaced["cell"]["evidence"][0]["quote"], "New");
        assert_eq!(replaced["cell"]["status"], "conflict");
        assert!(matrix_quote_request(&id, "dose", "5 mg", &["Old".into()], "  ", false, "").is_none());
        assert_eq!(report_path(&id).as_deref(), Some(format!("/api/reports/{id}").as_str()));
        let exported = parse_report_export(json!({"filename": "research-abc.md", "content": "# Notes", "mime": "text/markdown"}).to_string().as_bytes()).unwrap();
        assert_eq!(exported.content, "# Notes");
        assert_eq!(report_export_path(&id, "json").as_deref(), Some(format!("/api/reports/{id}/export?format=json").as_str()));
        assert!(report_export_path(&id, "pdf").is_none());
        assert!(parse_report_export(br#"{"filename":"../x.md","content":"","mime":"text/markdown"}"#).is_err());
        let figure = "12".repeat(32);
        let cells = parse_matrix(json!({"cells": [{"id": id, "column": "Evidence", "annotation": {"paperId": id, "page": 2, "kind": "highlight", "quote": "Exact", "note": ""}}, {"id": figure, "column": "Figure", "annotation": {"id": figure, "paperId": id, "page": 3, "kind": "figure", "quote": "", "note": "Plot"}}, {"id": "short", "column": "Evidence", "annotation": {"paperId": id, "page": 1, "kind": "highlight", "quote": "Dropped"}}]}).to_string().as_bytes()).unwrap();
        assert_eq!(cells.len(), 2);
        assert_eq!(cells[0].column, "Evidence");
        assert_eq!(cells[0].page, 2);
        assert_eq!(cells[0].quote, "Exact");
        assert_eq!(cells[1].kind, "figure");
        assert_eq!(cells[1].annotation_id, figure);
        assert_eq!(annotation_image_path(&figure).as_deref(), Some(format!("/api/annotations/{figure}/image").as_str()));
        let png = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==").unwrap();
        assert_eq!(parse_png(&png).unwrap(), png);
        assert!(parse_png(b"\x89PNG").is_err());
        assert_eq!(figure_download_name(3).as_deref(), Some("figure-3.png"));
        assert!(figure_download_name(0).is_none());
        assert!(matrix_add_request(&id, "Evidence").is_some());
        assert!(matrix_add_request(&id, "  ").is_none());
        let study = parse_study(json!({"id": id, "intentId": id, "question": "What changed?", "paperIds": [id, "short", id], "gaps": ["scale"], "budget": {"used": 2, "limit": 24, "remaining": 22}, "steps": [{"action": "read", "page": 3}, {"action": "search", "query": " dose "}, {"action": "recall"}, {"action": "note"}, {"action": "finalize", "page": 0}], "findings": [{"text": "A finding", "evidence": [{"paperId": id, "passageId": id, "quote": "Exact sentence"}]}, {"text": "  "}], "report": payload}).to_string().as_bytes()).unwrap();
        assert_eq!(study.findings.len(), 1);
        assert_eq!(study.findings[0].text, "A finding");
        assert_eq!(study.findings[0].quotes[0].quote, "Exact sentence");
        assert_eq!(study.intent_id, id);
        assert_eq!(study.paper_ids, vec![id.clone()]);
        assert_eq!(study.budget, StudyBudget { used: 2, limit: 24 });
        assert_eq!(study.steps.len(), 4);
        assert_eq!(study.steps[0].action, StudyAction::Read);
        assert_eq!(study.steps[0].page, Some(3));
        assert_eq!(study.steps[1].query, "dose");
        assert!(study.steps[3].page.is_none());
        assert_eq!(study_step_line("Read source", Some("Page 3"), ""), "Read source — Page 3");
        assert_eq!(study_step_line("Search source", None, "dose"), "Search source: dose");
        let open = parse_study(json!({"id": id, "question": "What changed?", "budget": {"used": 30, "limit": 0}}).to_string().as_bytes()).unwrap();
        assert_eq!(open.budget, StudyBudget { used: 0, limit: 24 });
        assert_eq!(study_continuation(&study)["studyId"], id);
        assert_eq!(study_continuation(&study)["fullText"], true);
        assert_eq!(study.report.unwrap().title, "Notes");
        assert!(parse_report(br#"{"title":"Missing id"}"#).is_err());
    }

    #[test]
    fn saved_pdf_keeps_page_text_in_order() {
        let id = "ef".repeat(32);
        let note = "ab".repeat(32);
        let payload = json!({
            "document": {
                "id": id,
                "fileDigest": id,
                "sourceUrl": "https://cdn.example/file.pdf",
                "pages": [
                    {"number": 2, "text": "Second"},
                    {"number": 2, "text": "Duplicate"},
                    {"number": 1, "text": "First"}
                ]
            },
            "annotations": [
                {"id": note, "documentId": id, "page": 2, "kind": "highlight", "quote": "Exact line", "note": "Check this", "rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.05}, {"x": 2.0, "y": 0.0, "width": 0.1, "height": 0.1}]},
                {"id": "12".repeat(32), "documentId": id, "page": 1, "kind": "highlight", "quote": "First line"},
                {"id": "34".repeat(32), "documentId": id, "page": 3, "kind": "figure", "quote": "", "note": "", "rects": [{"x": 0.4, "y": 0.5, "width": 0.2, "height": 0.2}]},
                {"id": note, "documentId": id, "page": 1, "kind": "other", "quote": "Dropped"},
                {"id": "cd".repeat(32), "documentId": "11".repeat(32), "page": 1, "kind": "highlight", "quote": "Other document"}
            ],
            "originalUrl": "https://publisher.example/original.pdf"
        });
        let pdf = parse_pdf(payload.to_string().as_bytes()).unwrap().unwrap();
        assert_eq!(pdf.source_url, "https://cdn.example/file.pdf");
        assert_eq!(pdf.original_url, "https://publisher.example/original.pdf");
        assert_eq!(original_page("https://arxiv.org/html/1", "https://arxiv.org/abs/1", "https://publisher.example/full", "https://doi.org/10.1/x", false, &pdf.original_url, &pdf.source_url, "https://example.invalid/p"), "https://arxiv.org/html/1");
        assert_eq!(original_page("", "", "https://publisher.example/full", "https://doi.org/10.1/x", false, "", "", "https://example.invalid/p"), "https://publisher.example/full");
        assert_eq!(original_page("", "", "", "", true, &pdf.original_url, &pdf.source_url, "urn:sha256:ab"), "https://publisher.example/original.pdf");
        assert_eq!(original_page("", "", "", "", true, "", &pdf.source_url, "urn:sha256:ab"), "https://cdn.example/file.pdf");
        assert_eq!(original_page("", "", "", "", false, "", "", "http://example.invalid/p"), "");
        assert_eq!(original_page("http://example.invalid/html", "https://arxiv.org/abs/1", "", "", false, "", "", "https://example.invalid/p"), "");
        assert_eq!(shown_reading(None, false, false, false), ReadingView::Text);
        assert_eq!(shown_reading(None, false, true, false), ReadingView::Pdf);
        assert_eq!(shown_reading(None, true, true, false), ReadingView::Tex);
        assert_eq!(shown_reading(Some(ReadingView::Text), true, true, false), ReadingView::Text);
        assert_eq!(shown_reading(Some(ReadingView::Pdf), true, true, true), ReadingView::Text);
        assert_eq!(shown_reading(Some(ReadingView::Source), false, true, false), ReadingView::Source);
        assert!(pdf_view_ready(true, false, false));
        assert!(pdf_view_ready(false, true, false));
        assert!(pdf_view_ready(false, false, true));
        assert!(!pdf_view_ready(false, false, false));
        assert_eq!([ReadingView::Text, ReadingView::Pdf, ReadingView::Tex, ReadingView::Source].map(ReadingView::key), ["paper.read", "paper.pdf.title", "paper.texfile.tex", "paper.source.url"]);
        assert_eq!(pdf_jump_page(" 12 ", 20), Some(12));
        assert_eq!(pdf_jump_page("03", 20), Some(3));
        assert_eq!(pdf_jump_page("0", 20), None);
        assert_eq!(pdf_jump_page("21", 20), None);
        assert_eq!(pdf_jump_page("", 20), None);
        assert_eq!(pdf_jump_page("1e2", 20), None);
        assert_eq!(pdf_jump_page("1", 0), None);
        assert_eq!(pdf_jump_page(&"9".repeat(7), 20), None);
        assert_eq!(pdf.pages.iter().map(|page| page.number).collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(pdf.file_digest, id);
        assert_eq!(pdf.pages[0].text, "First");
        assert_eq!(pdf.pages[1].text, "Second");
        let focus = quote_focus(&pdf.pages, "Second").unwrap();
        assert_eq!((focus.page, focus.start, focus.end), (2, 0, 6));
        assert!(quote_focus(&pdf.pages, "  ").is_none());
        let marked = quote_focus(&[PdfPageText { number: 3, text: "See Exact line here".into() }], "Exact line").unwrap();
        assert_eq!((marked.page, marked.start, marked.end), (3, 4, 14));
        assert_eq!(pdf.notes.iter().map(|item| item.page).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(pdf.notes[1].quote, "Exact line");
        assert_eq!(pdf.notes[1].rects, vec![PdfRegion { x: 0.1, y: 0.2, width: 0.3, height: 0.05 }]);
        assert_eq!(pdf.notes[2].kind, "figure");
        assert_eq!(saved_page_marks(&pdf.notes, 2), vec![(false, PdfRegion { x: 0.1, y: 0.2, width: 0.3, height: 0.05 })]);
        assert_eq!(saved_page_marks(&pdf.notes, 3), vec![(true, PdfRegion { x: 0.4, y: 0.5, width: 0.2, height: 0.2 })]);
        assert!(saved_page_marks(&pdf.notes, 1).is_empty());
        assert_eq!(focused_note_rects(&pdf.notes, 2, &pdf.notes[1].id), pdf.notes[1].rects);
        assert!(focused_note_rects(&pdf.notes, 1, &pdf.notes[1].id).is_empty());
        assert!(focused_note_rects(&pdf.notes, 2, "missing").is_empty());
        let figure = "34".repeat(32);
        assert_eq!(numeric_path(&figure).as_deref(), Some(format!("/api/numeric?annotationId={figure}").as_str()));
        assert_eq!(extraction_image_path(&figure).as_deref(), Some(format!("/api/numeric/extractions/{figure}/image").as_str()));
        assert!(extraction_image_path("short").is_none());
        let extract: serde_json::Value = serde_json::from_slice(&numeric_extract_request(&figure).unwrap()).unwrap();
        assert_eq!(extract["annotationId"], figure);
        assert!(numeric_extract_request("short").is_none());
        let frozen: serde_json::Value = serde_json::from_slice(&numeric_freeze_request(&figure).unwrap()).unwrap();
        assert_eq!(frozen["assessmentId"], figure);
        assert!(numeric_freeze_request("short").is_none());
        assert_eq!(numeric_report_path(&figure).as_deref(), Some(format!("/api/numeric/assessments/{figure}/report").as_str()));
        assert_eq!(numeric_reference_report_path(&figure).as_deref(), Some(format!("/api/numeric/references/{figure}/report").as_str()));
        assert!(numeric_reference_report_path("short").is_none());
        let report = parse_numeric_report(json!({"title": "Numeric reference: Attention", "sections": [{"heading": "Checks", "content": "No blockers."}, {"heading": "  "}]}).to_string().as_bytes()).unwrap();
        assert_eq!(report.title, "Numeric reference: Attention");
        assert_eq!(report.sections, vec![("Checks".to_string(), "No blockers.".to_string())]);
        assert!(parse_numeric_report(br#"{"sections":[]}"#).is_err());
        let values = parse_numeric_snapshot(json!({
            "assessments": [{"id": note, "evidence": [{"id": "early", "identity": {"metric": "F1", "unit": "1"}, "value": 0.5, "rawText": "0.50"}], "assessment": {"status": "numeric_ready", "issues": ["unit_missing"]}}, {"id": figure, "evidence": [
                {"id": "old", "identity": {"metric": "AUC", "condition": "test", "unit": "1"}, "value": 0.8, "rawText": "0.80"},
                {"id": id, "identity": {"metric": "AUC", "condition": "test", "series": "A", "statistic": "mean", "unit": "1"}, "value": 0.91, "rawText": "0.91", "sourceKind": "figure", "method": "visual", "extractionId": note, "axis": {"ticks": [{"pixel": 0, "rawText": "0"}, {"pixel": 100, "rawText": "10"}], "scale": "linear", "multiplier": 1, "pixel": 40}}
            ], "assessment": {"status": "needs_review", "supersededIds": ["old"], "issues": ["unit_missing", "not_a_code", "unit_missing"], "crossCheck": {"status": "no_conflict"}, "captionAxisCrossCheck": {"status": "conflict"}, "confidence": {"level": "low"}}, "extractionId": note}],
            "extractions": [
                {"result": {"classification": "native", "nativeRegionText": "old"}},
                {"id": note, "result": {"classification": "image_based", "status": "needs-review", "nativeRegionText": "12 N", "nativePageText": "See 12 N on the page.", "ocr": {"status": "observed", "text": "12 N"}, "anchor": {"id": id, "documentId": id, "fileDigest": id, "page": 4, "verification": "pdf-region", "rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.05}]}}}
            ],
            "references": [{"id": figure, "reference": {"identity": {"metric": "AUC", "unit": "1"}, "value": 1}}, {"id": "short", "reference": {"identity": {"metric": "F1", "unit": "1"}, "value": 2}}]
        }).to_string().as_bytes()).unwrap();
        assert_eq!(values.assessment_id, figure);
        assert_eq!(values.issues, vec!["unit_missing".to_string()]);
        assert_eq!(numeric_issue_key("unit_missing"), Some("paper.numeric.issue.unit_missing"));
        assert!(numeric_issue_key("not_a_code").is_none());
        assert_eq!(values.status, "needs_review");
        assert_eq!(numeric_status_key(&values.status), Some("paper.numeric.review"));
        assert_eq!(values.candidates.len(), 1);
        assert_eq!(values.candidates[0].metric, "AUC");
        assert_eq!(values.candidates[0].value, "0.91");
        assert_eq!(values.candidates[0].detail, "test · A · mean");
        assert_eq!(values.candidates[0].id, id);
        assert_eq!(values.candidates[0].condition, "test");
        assert_eq!(values.candidates[0].series, "A");
        assert_eq!(values.candidates[0].statistic, "mean");
        assert_eq!(values.candidates[0].source, "figure");
        assert_eq!(values.candidates[0].method, "visual");
        assert_eq!(numeric_source_key(&values.candidates[0].source), Some("paper.numeric.figure"));
        assert_eq!(numeric_method_key(&values.candidates[0].method), Some("paper.numeric.visual"));
        assert!(numeric_source_key("scan").is_none());
        assert!(numeric_method_key("guess").is_none());
        assert_eq!(values.candidates[0].extraction_id, note);
        assert_eq!(values.candidates[0].ticks, "0,0\n100,10");
        assert_eq!(values.candidates[0].scale, "linear");
        assert_eq!(values.candidates[0].multiplier, "1");
        assert_eq!(values.candidates[0].pixel, "40");
        assert_eq!(values.assessments[1].extraction_id, note);
        assert!(values.assessments[0].candidates[0].id.is_empty());
        assert_eq!(values.assessments.len(), 2);
        assert_eq!(values.assessments[0].id, note);
        assert_eq!(values.assessments[0].status, "numeric_ready");
        assert_eq!(values.assessments[0].candidates[0].metric, "F1");
        assert_eq!(values.assessments[1].id, figure);
        assert!(values.assessments[0].cross_check.is_empty());
        assert!(values.assessments[0].grade.is_empty());
        assert_eq!(values.assessments[1].cross_check, "no_conflict");
        assert_eq!(values.assessments[1].caption_axis, "conflict");
        assert_eq!(values.assessments[1].grade, "low");
        assert_eq!(numeric_check_key("no_conflict"), Some("paper.numeric.check.clear"));
        assert!(numeric_check_key("other").is_none());
        assert_eq!(numeric_grade_key("medium"), Some("paper.numeric.grade.medium"));
        assert_eq!(values.references[0].id, figure);
        assert_eq!(values.references[0].value.value, "1");
        assert!(values.references[1].id.is_empty());
        assert_eq!(values.references[1].value.value, "2");
        assert_eq!(values.classification, "image_based");
        assert_eq!(numeric_classification_key(&values.classification), Some("paper.numeric.image"));
        assert_eq!(values.region_text, "12 N");
        assert_eq!(values.page_text, "See 12 N on the page.");
        assert_eq!(values.ocr_text, "12 N");
        assert_eq!(values.extractions.len(), 2);
        assert_eq!(values.extractions[0].region_text, "old");
        assert_eq!(values.extractions[1].status, "needs-review");
        assert_eq!(values.extractions[1].ocr_status, "observed");
        assert!(values.extractions[0].id.is_empty());
        assert_eq!(values.extractions[1].id, note);
        assert_eq!(values.extractions[1].source.as_ref().map(|source| source.page), Some(4));
        assert_eq!(values.extractions[1].source.as_ref().map(|source| source.document_id.as_str()), Some(id.as_str()));
        assert_eq!(values.extractions[1].source.as_ref().map(|source| source.rects.len()), Some(1));
        assert!(parse_numeric_snapshot(br#"{"assessments":[]}"#).unwrap().candidates.is_empty());
        assert!(parse_pdf(br#"{"document":null}"#).unwrap().is_none());
        let regions = parse_highlight_regions(json!({"rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.05}]}).to_string().as_bytes()).unwrap();
        assert_eq!(regions[0].x, 0.1);
        assert!(parse_highlight_regions(json!({"rects": [{"x": 0.0, "y": 0.0, "width": 0.0, "height": 0.1}]}).to_string().as_bytes()).is_err());
        assert!(highlight_locate_request(&id, &id, 2, 0, 5).is_some());
        assert!(highlight_locate_request(&id, &id, 2, 0, 4001).is_none());
        assert!(highlight_request(&id, &id, 2, "Exact", &regions, "Check this").is_some());
        assert!(highlight_request(&id, &id, 2, "", &regions, "").is_none());
        assert!(highlight_request(&id, &id, 2, "Exact", &regions, &"n".repeat(4001)).is_none());
        assert!(context_request(&id, &id, &id, 2, "Exact", &regions).is_some());
        assert!(context_request(&id, &id, &id, 2, "", &regions).is_none());
        assert_eq!(parse_context_id(json!({"id": id}).to_string().as_bytes()).as_deref(), Ok(id.as_str()));
        assert_eq!(discuss_selection(&id, &id).unwrap()["contextId"], id);
        let page_context = page_context_request(&id, &id, &id, 2, &"P".repeat(4001), "").unwrap();
        let page_context: serde_json::Value = serde_json::from_slice(&page_context).unwrap();
        assert_eq!(page_context["page"], 2);
        assert!(page_context.get("rects").is_none());
        assert!(page_context.get("texPreviewId").is_none());
        let preview_context = page_context_request(&id, &id, &id, 2, "Typeset", &id).unwrap();
        let preview_context: serde_json::Value = serde_json::from_slice(&preview_context).unwrap();
        assert_eq!(preview_context["texPreviewId"], id);
        assert!(page_context_request(&id, &id, &id, 2, "  ", "").is_none());
        let tex = parse_tex(json!({"engineAvailable": true, "sourceNavigationAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}, {"id": "cd".repeat(32), "path": "appendix.tex"}, {"path": ""}], "previews": [{"id": id, "archiveDigest": id, "engine": "tectonic", "sourceMapDigest": "map", "entryPath": "main.tex", "diagnostics": "warning: overfull", "document": {"id": id, "fileDigest": id, "pages": [{"number": 1, "text": "Typeset"}]}}]}]}).to_string().as_bytes()).unwrap();
        assert_eq!(tex.entries.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(), vec!["main.tex", "appendix.tex"]);
        assert_eq!(tex.entries[1].id, "cd".repeat(32));
        assert_eq!(tex.preview.as_ref().unwrap().document_id, id);
        assert_eq!(tex.preview.as_ref().unwrap().file_digest, id);
        assert_eq!(tex.preview.as_ref().unwrap().pages[0].text, "Typeset");
        assert!(tex.available);
        assert!(tex.engine);
        assert!(tex.navigable && tex.navigation_ready);
        assert!(tex.source_map);
        assert!(tex.warnings);
        assert_eq!(tex.preview_archive, id);
        assert_eq!(tex.preview_engine, "tectonic");
        assert_eq!(tex.preview_log, "warning: overfull");
        assert_eq!(tex.entry_id, id);
        let unmapped = parse_tex(json!({"engineAvailable": true, "sourceNavigationAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}], "previews": [{"id": id, "entryId": id, "entryPath": "main.tex", "document": {"id": id, "fileDigest": id, "pages": [{"number": 1, "text": "Typeset"}]}}]}]}).to_string().as_bytes()).unwrap();
        assert!(unmapped.preview.is_some());
        assert!(!unmapped.source_map);
        assert!(!unmapped.navigable && unmapped.navigation_ready);
        let blocked = parse_tex(json!({"engineAvailable": true, "sourceNavigationAvailable": false, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}], "previews": [{"id": id, "sourceMapDigest": "map", "entryPath": "main.tex", "document": {"id": id, "fileDigest": id, "pages": [{"number": 1, "text": "Typeset"}]}}]}]}).to_string().as_bytes()).unwrap();
        assert!(blocked.source_map && !blocked.navigation_ready && !blocked.navigable);
        assert!(tex_autostart(&tex).is_none());
        assert!(!tex_source_missing(&tex));
        let kept = parse_tex(json!({"engineAvailable": true, "sources": [{"available": false, "bundleId": id, "resourceId": id, "previews": [{"id": id, "entryPath": "main.tex", "document": {"id": id, "fileDigest": id, "pages": [{"number": 1, "text": "Kept"}]}}]}]}).to_string().as_bytes()).unwrap();
        assert!(tex_source_missing(&kept));
        let ready = parse_tex(json!({"engineAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}]}]}).to_string().as_bytes()).unwrap();
        assert_eq!(tex_autostart(&ready), Some(id.as_str()));
        assert_eq!(tex_entry_path(&tex.entries, &id), Some("main.tex"));
        assert_eq!(tex_entry_path(&tex.entries, &"cd".repeat(32)), Some("appendix.tex"));
        assert!(tex_entry_path(&tex.entries, "missing").is_none());
        let several = parse_tex(json!({"engineAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}, {"id": "cd".repeat(32), "path": "appendix.tex"}]}]}).to_string().as_bytes()).unwrap();
        assert!(tex_autostart(&several).is_none());
        let unnamed = parse_tex(json!({"engineAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": "short", "path": "main.tex"}]}]}).to_string().as_bytes()).unwrap();
        assert!(tex_autostart(&unnamed).is_none());
        assert!(!unmapped.warnings);
        assert!(unmapped.preview_archive.is_empty() && unmapped.preview_engine.is_empty() && unmapped.preview_log.is_empty());
        assert_eq!(unmapped.preview_entry_id, id);
        assert_eq!(tex_retry(&tex), Some(id.as_str()));
        assert!(tex_retry(&unmapped).is_none());
        assert!(tex_retry(&ready).is_none());
        assert!(tex_can_browse(&tex));
        assert!(!tex_can_browse(&kept));
        let located = parse_tex_location(json!({"memberId": id, "memberPath": "main.tex", "line": 12}).to_string().as_bytes()).unwrap();
        assert_eq!(located.path, "main.tex");
        assert_eq!(located.line, 12);
        assert_eq!(located.page, 0);
        let opened = parse_tex_location(json!({"memberId": id, "line": 12, "anchor": {"page": 3, "rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.05}]}}).to_string().as_bytes()).unwrap();
        assert_eq!(opened.page, 3);
        assert_eq!(opened.rects.len(), 1);
        assert!(opened.rects[0].x > 0.09 && opened.rects[0].x < 0.11);
        let point: serde_json::Value = serde_json::from_slice(&tex_point_request(2, 0.2, 0.25).unwrap()).unwrap();
        assert_eq!(point["page"], 2);
        assert_eq!(point["x"], 0.2);
        assert_eq!(point["y"], 0.25);
        assert!(tex_point_request(2, 1.1, 0.25).is_none());
        assert!(tex_point_request(2, 0.5, 1.1).is_none());
        assert!(tex_point_request(0, 0.5, 0.5).is_none());
        assert!(tex_line_request(&id, 12).is_some());
        assert_eq!(tex_locate_path(&id).as_deref(), Some(format!("/api/tex-previews/{id}/locate").as_str()));
        assert!(tex_compile_request(&id, &id, &id).is_some());
        let job = parse_tex_job(json!({"id": id, "status": "failed", "error": "Missing class", "preview": null}).to_string().as_bytes()).unwrap();
        assert_eq!(job.status, TexJobStatus::Failed);
        assert_eq!(job.error, "Missing class");
        assert_eq!(job.failure, TexFailure::Compiler);
        assert!(job.failure.key().is_none());
        let timed = parse_tex_job(json!({"id": id, "status": "failed", "error": "slow", "errorCode": "timeout", "diagnostics": "a".repeat(4001)}).to_string().as_bytes()).unwrap();
        assert_eq!(timed.failure, TexFailure::Timeout);
        assert_eq!(timed.failure.key(), Some("paper.tex.timeout"));
        assert_eq!(timed.diagnostics.chars().count(), 4000);
        assert_eq!(parse_tex_job(json!({"id": id, "status": "failed", "errorCode": "biber_unavailable"}).to_string().as_bytes()).unwrap().failure, TexFailure::BiberMissing);
        assert_eq!(parse_tex_job(json!({"id": id, "status": "failed", "errorCode": "biber_version"}).to_string().as_bytes()).unwrap().failure.key(), Some("paper.tex.biber_version"));
        assert_eq!(tex_job_path(&id).as_deref(), Some(format!("/api/tex-compilations/{id}").as_str()));
        assert_eq!(pdf_path(&id).as_deref(), Some(format!("/api/pdf?paperId={id}").as_str()));
        assert_eq!(pdf_file_path(&id).as_deref(), Some(format!("/api/pdf/{id}/file").as_str()));
        assert!(pdf_file_path("short").is_none());
    }

    #[test]
    fn comparison_uses_saved_text_and_pdf_readiness() {
        let mut searchable = paper('a', "Searchable", "2026-12-01T00:00:00Z");
        searchable.has_saved_text = true;
        searchable.has_searchable_pdf = true;
        searchable.content_kind = "full-text".into();
        let mut scanned = paper('b', "Scanned", "2026-12-02T00:00:00Z");
        scanned.has_saved_text = false;
        scanned.has_cached_pdf = true;
        let mut linked = paper('c', "Linked", "2026-12-03T00:00:00Z");
        linked.pdf_url = Some("https://example.invalid/paper.pdf".into());
        let library = vec![searchable, scanned, linked];
        let ids = vec![library[2].id.clone(), library[0].id.clone()];
        let compared = comparison(&library, &ids);
        assert_eq!(compared.rows[0].title, "Linked");
        assert_eq!(compared.rows[0].pdf, PdfState::Missing);
        assert_eq!(compared.rows[1].pdf, PdfState::Searchable);
        assert!(!compared.pdf_ready);
        assert!(!compared.text_ready);
        assert_eq!(compared.rows[0].pdf, PdfState::Missing);
        assert!(compared.limited_text);
        assert_eq!(comparison_pdf_note(compared.pdf_ready), "paper.compare.needs_pdf");
        let both = comparison(&library, &[library[0].id.clone(), library[0].id.clone()]);
        assert!(both.pdf_ready && both.text_ready);
        assert!(!both.limited_text);
        assert_eq!(comparison_pdf_note(true), "paper.compare.draft");
        let mut selected = toggle_selection(&[], &library[0].id);
        selected = toggle_selection(&selected, &library[1].id);
        assert_eq!(selected.len(), 2);
        assert_eq!(toggle_selection(&selected, &library[0].id).len(), 1);
        let full = (0..5).map(|index| index.to_string()).collect::<Vec<_>>();
        assert_eq!(toggle_selection(&full, "extra").len(), 5);
        assert!(can_select(&full, "0"));
        assert!(!can_select(&full, "extra"));
        assert!(can_select(&selected, "new"));
        assert_eq!(kept_selection(&selected, &library), selected);
        assert_eq!(kept_selection(&[library[0].id.clone(), "missing".into()], &library), vec![library[0].id.clone()]);
        assert!(kept_selection(&["missing".into()], &library).is_empty());
        let selection = compare_selection(&[library[0].id.clone(), library[1].id.clone()], true).unwrap();
        assert_eq!(selection["fullText"], true);
        assert_eq!(selection["paperIds"], json!([library[0].id, library[1].id]));
        assert!(compare_selection(&[library[0].id.clone()], true).is_none());
        assert!(compare_selection(&["short".into(), library[0].id.clone()], false).is_none());
        let draft = compare_message("Compare methods.", &["Alpha".into(), " Beta ".into()], true);
        assert_eq!(draft, "Compare methods.\n\nPDF\n- Alpha\n- Beta\n");
        assert_eq!(reading_question("Ask.", "Attention", "The match"), "Ask.\n\nAttention\n\nThe match");
        assert_eq!(reading_question("Ask.", "Attention", &"字".repeat(2001)).chars().filter(|character| *character == '字').count(), 2000);
        assert_eq!(compare_message("Compare methods.", &["Alpha".into()], false), "Compare methods.\n\nSaved text\n- Alpha\n");
    }

    #[test]
    fn research_plan_list_keeps_question_and_round_budget() {
        let id = "ab".repeat(32);
        let plans = parse_programs(json!({"programs": [
            {"id": id, "protocol": {"question": "Which conditions matter?", "limits": {"rounds": 3}}, "usage": {"rounds": 1}, "stopReason": null},
            {"id": "short", "protocol": {"question": "Dropped"}}
        ], "page": {"offset": 0, "total": 21, "nextOffset": 20}}).to_string().as_bytes()).unwrap();
        assert_eq!(plans.items.len(), 1);
        assert_eq!(plans.items[0].rounds, 1);
        assert_eq!(plans.items[0].round_limit, 3);
        assert_eq!(plans.next_offset, Some(20));
        assert_eq!(program_seed(&[], &id), vec![id.clone()]);
        assert_eq!(program_seed(&[id.clone()], &id), vec![id.clone()]);
        assert_eq!(program_seed(&["a".into(), "b".into(), "c".into(), "d".into(), "e".into()], &id), vec!["a".to_string(), "b".into(), "c".into(), "d".into(), "e".into()]);
        assert_eq!(program_seed(&["a".into()], ""), vec!["a".to_string()]);
        assert!(program_paper_matches("Alpha Methods", ""));
        assert!(program_paper_matches("Alpha Methods", "alpha"));
        assert!(!program_paper_matches("Alpha Methods", "beta"));
        assert!(program_paper_matches("表格方法", "方法"));
        let listed = program_list_request(20);
        let listed: serde_json::Value = serde_json::from_slice(&listed).unwrap();
        assert_eq!(listed["offset"], 20);
        assert_eq!(listed["limit"], 20);
        let detail = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?", "scope": "Table 3", "inclusion": "Saved PDFs", "exclusion": "Preprints without text", "limits": {"rounds": 3}}, "usage": {"rounds": 1}, "gaps": ["sample size"], "stopReason": "user_stopped", "rounds": [{"number": 1, "question": "First pass", "claims": [{"text": "The table matches"}], "gaps": ["sample size"]}]}).to_string().as_bytes()).unwrap();
        assert_eq!(detail.scope, "Table 3");
        assert_eq!(detail.rounds, 1);
        assert_eq!(detail.round_limit, 3);
        assert!(!recorded_execution(&detail));
        assert!(program_opens_on_report(&detail, false));
        let fresh = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}}).to_string().as_bytes()).unwrap();
        assert!(!program_opens_on_report(&fresh, false));
        assert!(program_opens_on_report(&fresh, true));
        let studied = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "studies": [{"id": id, "question": "Batch"}]}).to_string().as_bytes()).unwrap();
        assert!(program_opens_on_report(&studied, false));
        let spent = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?", "limits": {"rounds": 3, "searches": 8, "candidates": 24, "reads": 24, "downloads": 6, "downloadBytes": 62914560, "modelRequests": 40, "appCalls": 80}, "noProgressLimit": 4}, "usage": {"rounds": 1, "searches": 2, "candidates": 5, "reads": 5, "downloads": 1, "downloadBytes": 1048576}, "runtime": {"modelRequestsUsed": 7, "appCallsUsed": 3}, "rounds": [{"number": 1, "question": "First pass", "newEvidence": 2}]}).to_string().as_bytes()).unwrap();
        assert!(recorded_execution(&spent));
        assert!(spent.runtime_status.is_none());
        let recorded = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "runtime": {"status": "completed", "modelRequestsUsed": 1}}).to_string().as_bytes()).unwrap();
        assert_eq!(recorded.runtime_status.as_deref(), Some("completed"));
        assert!(program_opens_on_report(&recorded, false));
        assert_eq!(run_status_key("completed"), Some("paper.program.run.completed"));
        assert!(parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "runtime": {"status": "other"}}).to_string().as_bytes()).unwrap().runtime_status.is_none());
        assert_eq!(spent.model_requests_used, Some(7));
        assert_eq!(spent.searches, 2);
        assert_eq!(spent.search_limit, 8);
        assert_eq!(spent.reads, 5);
        assert_eq!(spent.read_limit, 24);
        assert_eq!(spent.candidate_count, 5);
        assert_eq!(spent.candidate_limit, 24);
        assert_eq!(spent.downloads, 1);
        assert_eq!(spent.download_limit, 6);
        assert_eq!(spent.download_bytes, 1_048_576);
        assert_eq!(spent.download_byte_limit, 62_914_560);
        assert_eq!(spent.model_requests_used, Some(7));
        assert_eq!(spent.model_request_limit, 40);
        assert_eq!(spent.app_calls_used, Some(3));
        assert_eq!(spent.app_call_limit, 80);
        assert_eq!(spent.idle_limit, 4);
        assert_eq!(spent.committed[0].new_evidence, 2);
        assert_eq!(plan_amount(62_914_560, true), "60 MiB");
        assert_eq!(plan_amount(1_048_576, true), "1 MiB");
        let running = plan_allowance(&spent, true);
        assert_eq!(running[0].count, PlanCount::Used(1));
        assert_eq!(running[5].count, PlanCount::Used(1_048_576));
        assert_eq!(running[6].count, PlanCount::Used(7));
        assert_eq!(running[8].count, PlanCount::Limit);
        assert_eq!(running[8].limit, 4);
        let saved = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?", "limits": {"modelRequests": 40, "appCalls": 80}}, "usage": {"rounds": 1}}).to_string().as_bytes()).unwrap();
        assert_eq!(saved.idle_limit, 2);
        assert_eq!(saved.model_requests_used, None);
        let waiting = plan_allowance(&saved, true);
        assert_eq!(waiting[6].count, PlanCount::Unknown);
        assert_eq!(waiting[7].count, PlanCount::Unknown);
        let draft = plan_allowance(&saved, false);
        assert_eq!(draft[6].count, PlanCount::Limit);
        assert_eq!(detail.gaps, vec!["sample size".to_string()]);
        assert_eq!(detail.committed[0].claims[0].text, "The table matches");
        let cited = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "rounds": [{"number": 1, "claims": [{"text": "The table matches", "stance": "support", "quote": "Table 3"}, {"text": "", "stance": "support"}, {"text": "Unlabeled", "stance": "other"}]}]}).to_string().as_bytes()).unwrap();
        assert_eq!(cited.committed[0].claims[0].stance, "support");
        assert_eq!(cited.committed[0].claims[0].quote, "Table 3");
        assert_eq!(cited.committed[0].claims[1].stance, "");
        assert_eq!(cited.committed[0].claims[0].paper_id, "");
        let sourced = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "rounds": [{"number": 1, "claims": [{"text": "Cited", "paperId": id}, {"text": "Loose", "paperId": "short"}]}]}).to_string().as_bytes()).unwrap();
        assert_eq!(sourced.committed[0].claims[0].paper_id, id);
        assert_eq!(sourced.committed[0].claims[0].report_id, "");
        assert_eq!(sourced.committed[0].claims[1].paper_id, "");
        let located = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "rounds": [{"number": 1, "claims": [
            {"text": "Cited", "paperId": id, "reportId": id, "passageId": id, "quote": "Table 3"},
            {"text": "Page", "paperId": id, "reportId": id, "sourceKind": "html", "sourceUrl": "https://example.invalid/paper"},
            {"text": "Loose", "paperId": id, "sourceKind": "html", "sourceUrl": "http://example.invalid/paper"}
        ]}]}).to_string().as_bytes()).unwrap();
        assert_eq!(located.committed[0].claims[0].report_id, id);
        assert_eq!(located.committed[0].claims[0].passage_id, id);
        assert_eq!(located.committed[0].claims[1].source_kind, "html");
        assert_eq!(located.committed[0].claims[1].source_url, "https://example.invalid/paper");
        assert!(located.committed[0].claims[2].source_url.is_empty());
        assert_eq!(located.committed[0].claims[2].source_kind, "html");
        let screened = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "candidates": [{"title": "Observed paper", "decision": "include", "reason": "Matches Table 3", "blocker": ""}, {"title": "", "decision": "exclude"}, {"title": "Unscreened", "decision": "maybe"}]}).to_string().as_bytes()).unwrap();
        assert_eq!(screened.candidates.len(), 2);
        assert_eq!(screened.candidates[0].decision, "include");
        assert_eq!(screened.candidates[0].reason, "Matches Table 3");
        assert_eq!(screened.candidates[1].decision, "pending");
        assert!(program_read_request("nope", 0, 0).is_none());
        let page = program_read_request(&id, 2, 10).unwrap();
        let page: serde_json::Value = serde_json::from_slice(&page).unwrap();
        assert_eq!(page["roundOffset"], 2);
        assert_eq!(page["roundLimit"], 1);
        assert_eq!(page["offset"], 10);
        assert_eq!(page["limit"], 10);
        let paged = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "roundPage": {"offset": 1, "total": 3, "nextOffset": 2}}).to_string().as_bytes()).unwrap();
        assert_eq!(paged.round_page.offset, 1);
        assert_eq!(paged.round_page.total, 3);
        assert_eq!(paged.round_page.next_offset, Some(2));
        assert!(parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "roundPage": {"offset": 2, "total": 3, "nextOffset": null}}).to_string().as_bytes()).unwrap().round_page.next_offset.is_none());
        let candidates = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "candidatePage": {"offset": 10, "total": 24, "nextOffset": 20}}).to_string().as_bytes()).unwrap();
        assert_eq!(candidates.candidate_page.offset, 10);
        assert_eq!(candidates.candidate_page.next_offset, Some(20));
        let launch = parse_launch(json!({"prompt": "Use the plan.", "context": {"kind": "paper-autoresearch", "programId": id, "protocolDigest": id}}).to_string().as_bytes()).unwrap();
        assert_eq!(launch.prompt, "Use the plan.");
        let start = agent_start_operation("ws_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", &id, &launch.prompt, &launch.context);
        assert_eq!(start["operation"], "start");
        assert_eq!(start["requestId"], id);
        assert_eq!(start["context"]["kind"], "paper-autoresearch");
        assert!(parse_launch(br#"{"prompt":"","context":{}}"#).is_err());
        assert_eq!(parse_agent_scope(br#"{"items":[{"workspaceId":"ws_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]}"#).as_deref(), Some("ws_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
        assert!(parse_agent_scope(br#"{"items":[{"workspaceId":"workspace"}]}"#).is_none());
        assert!(parse_pero_harness(br#"{"items":[{"id":"pero","available":true}]}"#));
        assert!(!parse_pero_harness(br#"{"items":[{"id":"pero","available":false}]}"#));
        assert_eq!(agent_open_operation("app:paper-agent:abc")["operation"], "open");
        let running = parse_agent_run(&json!({"id": "app:paper:1", "sessionId": "app:paper:1", "status": "running"})).unwrap();
        assert!(run_active(&running.status));
        assert!(running.error.is_empty());
        let failed = parse_agent_run(&json!({"id": "app:paper:1", "sessionId": "app:paper:1", "status": "failed", "error": " The model stopped "})).unwrap();
        assert_eq!(failed.error, "The model stopped");
        assert_eq!(program_watch_wait(0).as_millis(), 2_000);
        assert_eq!(program_watch_wait(1).as_millis(), 4_000);
        assert_eq!(program_watch_wait(4).as_millis(), 30_000);
        assert_eq!(program_watch_wait(8).as_millis(), 30_000);
        assert!(stopped_run_should_end("user_stopped", "running"));
        assert!(stopped_run_should_end("user_stopped", "needs_input"));
        assert!(!stopped_run_should_end("user_stopped", "cancelling"));
        assert!(!stopped_run_should_end("budget_exhausted", "running"));
        assert!(parse_agent_lookup(&json!({"requestId": id, "run": null})).unwrap().is_none());
        let paused = parse_agent_lookup(&json!({"requestId": id, "run": {"id": "app:paper:1", "sessionId": "app:paper:1", "status": "cancelled"}})).unwrap().unwrap();
        assert!(!run_active(&paused.status));
        assert_eq!(agent_cancel_operation("ws_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "app:paper:1")["operation"], "cancel");
        assert_eq!(agent_lookup_operation("ws_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", &id)["requestId"], id);
        assert_eq!(agent_status_operation("ws_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "app:paper:1")["operation"], "status");
        assert_eq!(agent_status_operation("ws_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "app:paper:1")["runId"], "app:paper:1");
        assert_eq!(agent_retry_operation("ws_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "app:paper:1", "retry-1")["requestId"], "retry-1");
        let stop = program_stop_request(&id, "op-1").unwrap();
        let stop: serde_json::Value = serde_json::from_slice(&stop).unwrap();
        assert_eq!(stop["operation"], "stop");
        assert_eq!(stop["operationId"], "op-1");
        assert!(program_stop_request("nope", "op-1").is_none());
        assert!(!plan_expired("2026-12-12T12:00:00Z", "2026-12-12T11:00:00Z"));
        assert!(plan_expired("2026-12-12T12:00:00Z", "2026-12-12T12:00:00Z"));
        assert!(plan_expired("2026-12-12T12:00:00Z", "2026-12-12T12:00:00+00:00"));
        assert!(!plan_expired("2026-02-31T00:00:00Z", "2026-03-01T00:00:00Z"));
        assert!(!plan_expired("not-a-date", "2026-12-12T12:00:00Z"));
        let timed = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?", "deadline": "2026-12-12T12:00:00Z"}, "jobs": [{"status": "running", "error": "", "input": {"operation": "search", "query": {"query": "lithium"}}}, {"status": "", "input": {}}]}).to_string().as_bytes()).unwrap();
        assert_eq!(timed.deadline, "2026-12-12T12:00:00Z");
        assert_eq!(timed.jobs.len(), 1);
        assert_eq!(timed.jobs[0].label, "lithium");
        assert_eq!(timed.jobs[0].status, "running");
        assert!(timed.jobs[0].notes.is_empty());
        assert!(timed.jobs[0].warnings.is_empty());
        let long = "x".repeat(2001);
        let mut errors = vec![json!({"source": "pubmed", "error": "timed out"}), json!({"source": "openalex", "error": ""}), json!({"error": long})];
        errors.extend((0..14).map(|index| json!({"source": "extra", "error": index.to_string()})));
        errors.push(json!({"source": "later", "error": "dropped"}));
        let noted = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "jobs": [{"status": "completed", "error": "Stopped", "input": {"operation": "search", "query": {"query": "lithium"}}, "outcome": {"status": "partial", "errors": errors, "warnings": [{"source": " openalex ", "message": "partial index"}]}}]}).to_string().as_bytes()).unwrap();
        assert_eq!(noted.jobs[0].status, "partial");
        assert_eq!(noted.jobs[0].error, "Stopped");
        assert_eq!(noted.jobs[0].notes[0], "pubmed: timed out");
        assert_eq!(noted.jobs[0].notes[1].chars().count(), 2000);
        assert_eq!(noted.jobs[0].warnings, vec!["openalex: partial index".to_string()]);
        assert!(!noted.jobs[0].notes.iter().any(|note| note.contains("dropped")));
        assert_eq!(noted.jobs[0].notes.len(), 15);
        let linked = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?"}, "studies": [{"id": id, "question": "Saved reading"}, {"id": "short", "question": "Dropped"}, {"id": id, "question": ""}]}).to_string().as_bytes()).unwrap();
        assert_eq!(linked.studies.len(), 1);
        assert_eq!(linked.studies[0].question, "Saved reading");
        let seeded = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?", "seedPaperIds": [id, "short", id]}}).to_string().as_bytes()).unwrap();
        assert_eq!(seeded.seeds, vec![id.clone()]);
        let sourced_plan = parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?", "acquisition": "public_pdf"}}).to_string().as_bytes()).unwrap();
        assert_eq!(sourced_plan.acquisition, "public_pdf");
        assert_eq!(acquisition_key(&sourced_plan.acquisition), Some("paper.program.public_pdf"));
        assert!(parse_program(json!({"id": id, "protocol": {"question": "Which conditions matter?", "acquisition": "web"}}).to_string().as_bytes()).unwrap().acquisition.is_empty());
        assert_eq!(stop_key("user_stopped"), Some("paper.program.stop.user_stopped"));
        assert_eq!(stop_key("other"), None);
        assert!(parse_programs(br#"{"programs":[]}"#).unwrap().items.is_empty());
        assert!(parse_programs(br#"{"programs":[],"page":{"nextOffset":null}}"#).unwrap().next_offset.is_none());
        let seeds = vec![id.clone()];
        let body = program_create_request("request-1", "Which conditions matter?", "Table 3", "Saved PDFs", "No text", &seeds, PlanSource::SavedOnly, PlanBudget::standard()).unwrap();
        let request: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(request["operation"], "create");
        assert_eq!(request["acquisition"], "saved_only");
        assert_eq!(request["limits"]["rounds"], 3);
        assert_eq!(request["limits"]["searches"], 8);
        assert_eq!(request["limits"]["reads"], 24);
        assert_eq!(request["limits"]["modelRequests"], 40);
        assert_eq!(request["minutes"], 30);
        assert_eq!(request["noProgressLimit"], 2);
        assert_eq!(request["seedPaperIds"][0], id);
        let mut wide = PlanBudget::standard();
        wide.rounds = 33;
        assert!(program_create_request("request-1", "Which conditions matter?", "Table 3", "Saved PDFs", "No text", &seeds, PlanSource::SavedOnly, wide).is_err());
        assert!(program_create_request("request-1", " ", "Table 3", "Saved PDFs", "No text", &seeds, PlanSource::PublicPdf, PlanBudget::standard()).is_err());
        assert_eq!(program_create_request("request-1", "Question", "Scope", "Include", "Exclude", &[], PlanSource::PublicFulltext, PlanBudget::standard()).unwrap_err(), "paper.program.select_first");
    }
}
