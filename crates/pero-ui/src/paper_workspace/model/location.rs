use super::*;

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
    InvalidPinnedPage,
    Unrecognized,
}

pub(crate) fn parse_location(value: &str) -> AppPlace {
    let parts: Vec<&str> = value.split('/').collect();
    if let Some(pin) = pinned_page(parts.as_slice()) {
        return AppPlace::Pinned(pin);
    }
    match parts.as_slice() {
        ["paper", _, "pdf", ..] => AppPlace::InvalidPinnedPage,
        ["paper", id] if is_identity(id) => AppPlace::Paper(id.to_string()),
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
            let targets = refs.iter().filter(|item| item.passage_id == *passage).map(|item| (item.paper_id.as_str(), item.quote.as_str())).collect::<std::collections::BTreeSet<_>>();
            if targets.len() > 1 {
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
        && document.get("pages").and_then(Value::as_array).is_some_and(|pages| pages.iter().any(|page| page.get("number").and_then(Value::as_u64) == Some(u64::from(pin.page))))
}
