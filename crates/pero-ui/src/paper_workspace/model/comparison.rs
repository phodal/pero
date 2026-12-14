use super::*;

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
