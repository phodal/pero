//! A question about one library paper. The chat attachment names that paper.
use super::model::is_identity;
use serde_json::{json, Value};

pub(crate) fn ask_uses_pdf(source: &str, pdf_url: bool, cached: bool, searchable: bool) -> bool {
    pdf_url || source == "local-pdf" || cached || searchable
}

pub(crate) const PAGE_EXCERPT: usize = 4800;

/// The reader Ask button treats a remote PDF address or a local PDF as full text.
pub(crate) fn reader_full_text(source: &str, pdf_url: bool) -> bool {
    pdf_url || source == "local-pdf"
}

pub(crate) fn page_excerpt(text: &str) -> String {
    text.chars().take(PAGE_EXCERPT).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum QueuedDownload {
    Ask,
    Start(String),
    Hold,
}

/// A question asked while another paper is still downloading waits, then starts this paper.
pub(crate) fn queued_download(queued: bool, reading_id: Option<&str>, finished_id: &str, failed: bool) -> QueuedDownload {
    if !queued {
        return QueuedDownload::Hold;
    }
    let Some(reading_id) = reading_id.filter(|id| is_identity(id)) else {
        return QueuedDownload::Hold;
    };
    if reading_id == finished_id {
        if failed { QueuedDownload::Hold } else { QueuedDownload::Ask }
    } else {
        QueuedDownload::Start(reading_id.to_string())
    }
}

pub(crate) fn reader_ask_selection(paper_id: &str, full_text: bool, context_id: Option<&str>) -> Option<Value> {
    if !is_identity(paper_id) {
        return None;
    }
    let mut selection = json!({ "paperIds": [paper_id], "fullText": full_text });
    if let Some(context_id) = context_id {
        if !is_identity(context_id) {
            return None;
        }
        selection["contextId"] = Value::from(context_id);
    }
    Some(selection)
}

/// Ask stays available. The inspector says a source may be needed when the paper has no saved text and no PDF.
pub(crate) fn ask_needs_source(saved_text: bool, cached_pdf: bool, pdf_url: bool) -> bool {
    !saved_text && !cached_pdf && !pdf_url
}

/// A sent question clears the draft and leaves the cursor in that field.
pub(crate) fn question_returns_focus(accepted: bool) -> bool {
    accepted
}

pub(crate) fn paper_question(paper_id: &str, full_text: bool, message: &str) -> Option<(String, Value)> {
    let message = message.trim();
    let count = message.chars().count();
    if !is_identity(paper_id) || count == 0 || count > 2000 || message.chars().any(char::is_control) {
        return None;
    }
    Some((message.to_string(), json!({ "paperIds": [paper_id], "fullText": full_text })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paper_question_keeps_one_paper_and_the_typed_words() {
        let id = "ab".repeat(32);
        let (message, selection) = paper_question(&id, true, "  What changed?  ").unwrap();
        assert_eq!(message, "What changed?");
        assert_eq!(selection["paperIds"], serde_json::json!([id]));
        assert_eq!(selection["fullText"], true);
        assert!(question_returns_focus(paper_question(&id, true, "What changed?").is_some()));
        assert!(!question_returns_focus(paper_question(&id, false, "").is_some()));
        assert!(paper_question(&id, false, "").is_none());
        assert!(paper_question(&id, false, &"a".repeat(2001)).is_none());
        assert!(paper_question("short", true, "What changed?").is_none());
        let excerpt = page_excerpt(&format!("{}extra", "a".repeat(PAGE_EXCERPT)));
        assert_eq!(excerpt.chars().count(), PAGE_EXCERPT);
        assert_eq!(page_excerpt("page"), "page");
        let attached = reader_ask_selection(&id, true, None).unwrap();
        assert_eq!(attached["paperIds"], serde_json::json!([id]));
        assert_eq!(attached["fullText"], true);
        assert!(attached.get("contextId").is_none());
        let placed = reader_ask_selection(&id, false, Some(&id)).unwrap();
        assert_eq!(placed["contextId"], id);
        assert_eq!(placed["fullText"], false);
        assert!(reader_ask_selection("short", true, None).is_none());
        assert!(reader_ask_selection(&id, true, Some("short")).is_none());
        assert!(reader_full_text("local-pdf", false));
        assert!(reader_full_text("openalex", true));
        assert!(!reader_full_text("openalex", false));
        let other = "cd".repeat(32);
        assert_eq!(queued_download(true, Some(&id), &id, false), QueuedDownload::Ask);
        assert_eq!(queued_download(true, Some(&id), &id, true), QueuedDownload::Hold);
        assert_eq!(queued_download(true, Some(&id), &other, true), QueuedDownload::Start(id.clone()));
        assert_eq!(queued_download(false, Some(&id), &other, false), QueuedDownload::Hold);
        assert_eq!(queued_download(true, Some("short"), &other, false), QueuedDownload::Hold);
        assert!(ask_uses_pdf("local-pdf", false, false, false));
        assert!(ask_uses_pdf("openalex", true, false, false));
        assert!(!ask_uses_pdf("openalex", false, false, false));
        assert!(ask_needs_source(false, false, false));
        assert!(!ask_needs_source(true, false, false));
        assert!(!ask_needs_source(false, true, false));
        assert!(!ask_needs_source(false, false, true));
    }
}
