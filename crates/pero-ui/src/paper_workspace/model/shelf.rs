use super::*;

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
    pub results: Vec<super::super::result_index::ResultRow>,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PaperRow<'a> {
    pub paper: &'a PaperRecord,
    pub status: ShelfStatus,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorkspacePlace {
    Library,
    Discover,
    Results,
    Programs,
    Reading,
    ToRead,
}

/// The left-hand paper navigation. Reading and To read are shelves of the library.
pub(crate) fn shown_workspace_place(tab: WorkspaceTab, filter: ShelfFilter) -> Option<WorkspacePlace> {
    Some(match tab {
        WorkspaceTab::Discover => WorkspacePlace::Discover,
        WorkspaceTab::Results => WorkspacePlace::Results,
        WorkspaceTab::Programs => WorkspacePlace::Programs,
        WorkspaceTab::Library => match filter {
            ShelfFilter::All => WorkspacePlace::Library,
            ShelfFilter::Status(ShelfStatus::Reading) => WorkspacePlace::Reading,
            ShelfFilter::Status(ShelfStatus::ToRead) => WorkspacePlace::ToRead,
            ShelfFilter::Status(ShelfStatus::Reviewed) => return None,
        },
    })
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
