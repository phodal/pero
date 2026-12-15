use super::*;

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

/// Add-papers search starts at newest and has no title sort. Discover starts at relevance and can sort by title.
pub(crate) const IMPORT_LITERATURE_ORDER: LiteratureOrder = LiteratureOrder::Newest;

pub(crate) fn literature_orders(importing: bool) -> &'static [LiteratureOrder] {
    if importing {
        &[LiteratureOrder::Relevance, LiteratureOrder::Newest, LiteratureOrder::Cited]
    } else {
        &[LiteratureOrder::Relevance, LiteratureOrder::Newest, LiteratureOrder::Cited, LiteratureOrder::Title]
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
    pub doi: String,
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
        if let Some(day) = rest.get(..10) {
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

/// Add-papers shows these addresses on the card. Discover keeps the wider set behind details.
pub(crate) fn import_card_links(hit: &LiteratureHit) -> Vec<(HitLinkKind, String)> {
    let mut links = Vec::new();
    if open_link(&hit.url) && hit.url != hit.paper_url {
        links.push((HitLinkKind::Original, hit.url.clone()));
    }
    if open_link(&hit.paper_url) {
        links.push((HitLinkKind::Source, hit.paper_url.clone()));
    }
    if open_link(&hit.pdf_url) {
        links.push((HitLinkKind::Pdf, hit.pdf_url.clone()));
    }
    if open_link(&hit.github_url) {
        links.push((HitLinkKind::Github, hit.github_url.clone()));
    }
    if open_link(&hit.project_url) && hit.project_url != hit.github_url {
        links.push((HitLinkKind::Project, hit.project_url.clone()));
    }
    if is_thumbnail_url(&hit.thumbnail_url) {
        links.push((HitLinkKind::Image, hit.thumbnail_url.clone()));
    }
    links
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
        doi: doi_text(value.get("doi")),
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

pub(super) fn citation_source(value: Option<&Value>) -> String {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|source| !source.is_empty() && source.len() <= 40 && !source.chars().any(|character| character.is_control() || character.is_whitespace()))
        .unwrap_or("")
        .to_string()
}

pub(super) fn doi_text(value: Option<&Value>) -> String {
    let doi = value.and_then(Value::as_str).map(str::trim).unwrap_or("");
    if doi.is_empty() || doi.chars().count() > 200 || doi.chars().any(|character| character.is_control() || character.is_whitespace()) {
        return String::new();
    }
    doi.to_string()
}

pub(super) fn doi_url(value: Option<&Value>) -> String {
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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_multibyte_publication_day_does_not_panic() {
        assert_eq!(publication_day("2026-01-€"), "2026-01-€");
        assert_eq!(publication_day("发布于 2026-01-09T00:00:00Z"), "2026-01-09");
    }

    #[test]
    fn import_search_orders_start_at_newest_without_title() {
        assert_eq!(IMPORT_LITERATURE_ORDER, LiteratureOrder::Newest);
        assert_eq!(literature_orders(true), &[LiteratureOrder::Relevance, LiteratureOrder::Newest, LiteratureOrder::Cited]);
        assert_eq!(literature_orders(false), &[LiteratureOrder::Relevance, LiteratureOrder::Newest, LiteratureOrder::Cited, LiteratureOrder::Title]);
    }
}
