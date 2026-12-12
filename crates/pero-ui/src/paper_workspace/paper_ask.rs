//! A question about one library paper. The chat attachment names that paper.
use super::model::is_identity;
use serde_json::{json, Value};

pub(crate) fn ask_uses_pdf(source: &str, pdf_url: bool, cached: bool, searchable: bool) -> bool {
    pdf_url || source == "local-pdf" || cached || searchable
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
        assert!(paper_question(&id, false, "").is_none());
        assert!(paper_question(&id, false, &"a".repeat(2001)).is_none());
        assert!(paper_question("short", true, "What changed?").is_none());
        assert!(ask_uses_pdf("local-pdf", false, false, false));
        assert!(ask_uses_pdf("openalex", true, false, false));
        assert!(!ask_uses_pdf("openalex", false, false, false));
    }
}
