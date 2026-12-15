use super::*;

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

/// The search field Command-K can focus. A paper hides every field except the library search that stays beside an open hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SearchTarget {
    Library,
    Discover,
    Results,
    ProgramPapers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ShortcutSearch {
    pub reading: bool,
    pub saved_record: bool,
    pub library_pending: bool,
    pub hit_search: bool,
    pub import_open: bool,
    pub comparing: bool,
    pub source_browser: bool,
    pub tab: WorkspaceTab,
    pub program_draft: bool,
    pub paper_count: usize,
}

/// Clearing the library search returns the cursor to that field.
pub(crate) fn cleared_library_search(query: &str) -> bool {
    query.trim().is_empty()
}

/// Opening Discover puts the cursor in its search field. Staying there does not steal focus again.
pub(crate) fn focus_discover_search(previous: WorkspaceTab, next: WorkspaceTab) -> bool {
    next == WorkspaceTab::Discover && previous != next
}

pub(crate) fn shortcut_search(desk: ShortcutSearch) -> Option<SearchTarget> {
    if desk.saved_record {
        return None;
    }
    if desk.reading {
        return (desk.hit_search && !desk.import_open && !desk.comparing && !desk.source_browser).then_some(SearchTarget::Library);
    }
    if desk.library_pending {
        return None;
    }
    match desk.tab {
        WorkspaceTab::Library => (!desk.import_open && !desk.comparing && !desk.source_browser).then_some(SearchTarget::Library),
        WorkspaceTab::Discover => Some(SearchTarget::Discover),
        WorkspaceTab::Results => Some(SearchTarget::Results),
        WorkspaceTab::Programs => (desk.program_draft && desk.paper_count > 5).then_some(SearchTarget::ProgramPapers),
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
    // Unicode lowercase can expand one original scalar (e.g. İ → i + dot).
    // Map each lowered scalar back to the whole original scalar byte range.
    let ranges: Vec<_> = text.char_indices().flat_map(|(start, ch)| {
        let range = (start, start + ch.len_utf8());
        ch.to_lowercase().map(move |_| range)
    }).collect();
    let mut parts = Vec::new();
    let mut byte = 0;
    let mut index = 0;
    while index < lower.len() {
        let matched = useful.iter().find(|term| index + term.len() <= lower.len() && lower[index..index + term.len()] == term[..]);
        if let Some(term) = matched {
            let start = ranges[index].0;
            let end = ranges[index + term.len() - 1].1;
            if byte < start {
                parts.push((text[byte..start].to_string(), false));
            }
            parts.push((text[start..end].to_string(), true));
            byte = end;
            index += term.len();
            while ranges.get(index).is_some_and(|(start, _)| *start < end) {
                index += 1;
            }
        } else {
            index += 1;
        }
    }
    if byte < text.len() {
        parts.push((text[byte..].to_string(), false));
    }
    if parts.is_empty() { vec![(text.to_string(), false)] } else { parts }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn desk() -> ShortcutSearch {
        ShortcutSearch {
            reading: false,
            saved_record: false,
            library_pending: false,
            hit_search: false,
            import_open: false,
            comparing: false,
            source_browser: false,
            tab: WorkspaceTab::Library,
            program_draft: false,
            paper_count: 0,
        }
    }

    #[test]
    fn clearing_the_library_search_returns_focus_to_that_field() {
        assert!(cleared_library_search(""));
        assert!(cleared_library_search("  "));
        assert!(!cleared_library_search("attention"));
    }

    #[test]
    fn discover_search_takes_focus_when_that_screen_opens() {
        assert!(focus_discover_search(WorkspaceTab::Library, WorkspaceTab::Discover));
        assert!(focus_discover_search(WorkspaceTab::Results, WorkspaceTab::Discover));
        assert!(!focus_discover_search(WorkspaceTab::Discover, WorkspaceTab::Discover));
        assert!(!focus_discover_search(WorkspaceTab::Library, WorkspaceTab::Results));
    }

    #[test]
    fn shortcut_search_follows_the_visible_field() {
        let library = desk();
        let mut reading = library;
        reading.reading = true;
        let mut hit = reading;
        hit.hit_search = true;
        let mut pending_hit = hit;
        pending_hit.library_pending = true;
        let mut covered = hit;
        covered.import_open = true;
        let mut discover = library;
        discover.tab = WorkspaceTab::Discover;
        let mut results = library;
        results.tab = WorkspaceTab::Results;
        let mut record = results;
        record.saved_record = true;
        let mut draft = library;
        draft.tab = WorkspaceTab::Programs;
        draft.program_draft = true;
        draft.paper_count = 6;
        let mut short_draft = draft;
        short_draft.paper_count = 5;
        let mut saved_plan = draft;
        saved_plan.program_draft = false;
        let mut pending = library;
        pending.library_pending = true;
        let mut compare = library;
        compare.comparing = true;
        let mut browser = library;
        browser.source_browser = true;
        let cases = [
            (library, Some(SearchTarget::Library)),
            (reading, None),
            (hit, Some(SearchTarget::Library)),
            (pending_hit, Some(SearchTarget::Library)),
            (covered, None),
            (discover, Some(SearchTarget::Discover)),
            (results, Some(SearchTarget::Results)),
            (record, None),
            (draft, Some(SearchTarget::ProgramPapers)),
            (short_draft, None),
            (saved_plan, None),
            (pending, None),
            (compare, None),
            (browser, None),
        ];
        for (input, expected) in cases {
            assert_eq!(shortcut_search(input), expected);
        }
    }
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
