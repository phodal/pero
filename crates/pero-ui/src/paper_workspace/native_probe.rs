//! Read-only observations made by the opt-in native Paper acceptance probe.
use super::PaperWorkspace;
use serde_json::{Value, json};

impl PaperWorkspace {
    pub(crate) fn paper_probe_observation(&self) -> Value {
        let reading = self.reading.as_ref();
        json!({
            "bounds": self.probe_bounds.snapshot(),
            "libraryLoaded": self.library_loaded && !self.loading,
            "libraryError": self.error,
            "importError": self.import_error,
            "askFeedback": self.highlight_note,
            "citationError": self.pin_error,
            "pageReady": self.page_image.ready(),
            "paper": reading.filter(|reading| reading.record.is_some()).map(|reading| reading.id.as_str()),
            "page": reading.map(|reading| reading.pdf_page),
            "citationRegions": reading.filter(|reading| {
                reading.focus_span.is_some_and(|(page, _, _)| page == reading.pdf_page)
            }).map_or(0, |reading| reading.focus_regions.len()),
        })
    }
}
