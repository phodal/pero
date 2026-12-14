//! Inspector notes. A saved PDF annotation prefers its note, then its quote.
use super::model::PdfNote;

pub(crate) fn note_line(note: &PdfNote) -> String {
    let source = if note.note.is_empty() { note.quote.as_str() } else { note.note.as_str() };
    source.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(240).collect()
}

pub(crate) fn recent_notes(notes: &[PdfNote]) -> Vec<PdfNote> {
    let mut items = notes.to_vec();
    items.sort_by(|left, right| right.created_at.cmp(&left.created_at).then_with(|| left.id.cmp(&right.id)));
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: &str, quote: &str, text: &str, created_at: &str) -> PdfNote {
        PdfNote { id: id.to_string(), page: 2, kind: "highlight".into(), quote: quote.into(), note: text.into(), created_at: created_at.into(), rects: Vec::new() }
    }

    #[test]
    fn recent_notes_prefer_the_note_and_the_newest() {
        let older = note("b", "Exact line", "Check\nthis", "2026-01-01T00:00:00Z");
        let newer = note("a", "Later quote", "", "2026-02-01T00:00:00Z");
        let undated = note("c", "Loose", "", "");
        assert_eq!(note_line(&older), "Check this");
        assert_eq!(note_line(&newer), "Later quote");
        let listed = recent_notes(&[older, undated, newer]);
        assert_eq!(listed.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), vec!["a", "b", "c"]);
    }
}
