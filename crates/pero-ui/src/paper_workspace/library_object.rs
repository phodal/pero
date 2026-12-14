//! Publish the open paper on the host's research-library object.
use gpui_kit::Context;

use super::super::app_object::{library_invocation, library_observation, library_verification, research_library_object, LibraryCommand, OpenLibrary};
use super::super::model::{shown_reading, ReadingView};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn touch_object(&mut self) {
        self.object_revision = self.object_revision.saturating_add(1).max(1);
    }

    pub(crate) fn app_object(&self) -> serde_json::Value {
        let revision = self.object_revision;
        let paper_count = self.library.papers.len();
        let report_count = self.library.reports.len();
        let loading = self.loading || self.reading.as_ref().is_some_and(|reading| reading.record.is_none() && reading.error.is_none());
        let figure = self.figure.object_mark();
        let snapshot = self.reading.as_ref().map(|reading| {
            let pages = reading.pdf.as_ref().is_some_and(|pdf| !pdf.pages.is_empty());
            let locked = reading.passage.as_ref().is_some_and(|hit| hit.page.is_none()) || (reading.focus_quote.is_some() && reading.focus_span.is_none() && reading.passage.is_none());
            let view = shown_reading(reading.view, reading.tex_preview, pages, locked);
            let pdf = match view {
                ReadingView::Pdf => reading.pdf.as_ref(),
                ReadingView::Tex => reading.tex.as_ref().and_then(|tex| tex.preview.as_ref()),
                ReadingView::Text | ReadingView::Source => None,
            };
            let page_text = pdf.and_then(|pdf| pdf.pages.iter().find(|item| item.number == reading.pdf_page)).map(|item| item.text.clone()).unwrap_or_default();
            let (document_id, file_digest, preview_id) = match (view, pdf) {
                (ReadingView::Pdf, Some(pdf)) => (pdf.id.clone(), pdf.file_digest.clone(), String::new()),
                (ReadingView::Tex, Some(pdf)) => (pdf.document_id.clone(), pdf.file_digest.clone(), pdf.id.clone()),
                _ => (String::new(), String::new(), String::new()),
            };
            (reading.id.clone(), reading.record.clone(), view, reading.pdf_page, document_id, file_digest, preview_id, page_text)
        });
        let paper = snapshot.as_ref().and_then(|(id, record, _, _, _, _, _, _)| record.clone().or_else(|| self.library.papers.iter().find(|paper| &paper.id == id).cloned()));
        let open = snapshot.as_ref().map(|(id, _, view, page, document_id, file_digest, preview_id, page_text)| OpenLibrary {
            id,
            paper: paper.as_ref(),
            view: *view,
            page: *page,
            document_id,
            file_digest,
            preview_id,
            page_text,
            figure: figure.as_ref(),
        });
        research_library_object(paper_count, report_count, revision, loading, open)
    }

    pub(crate) fn app_objects(&self) -> Vec<serde_json::Value> {
        let mut objects = vec![self.app_object()];
        if let Some(region) = self.numeric_region_object() {
            objects.push(region);
        }
        objects.extend(self.clone_objects());
        objects
    }

    pub(crate) fn app_observation(&self) -> serde_json::Value {
        library_observation(&self.app_objects())
    }

    pub(crate) fn app_verify(&self, target: &str, key: &str, equals: &serde_json::Value) -> Result<serde_json::Value, String> {
        library_verification(&self.app_objects(), target, key, equals)
    }

    pub(crate) fn app_invoke(&mut self, target: &str, name: &str, params: &serde_json::Value, revision: u64, cx: &mut Context<Self>) -> Result<serde_json::Value, String> {
        if target != "paper-agent" {
            return Err(format!("Unknown App object {target}"));
        }
        match library_invocation(name, params, revision, self.object_revision)? {
            LibraryCommand::Refresh => self.refresh(cx),
            LibraryCommand::Open(id) => {
                if !self.library.papers.iter().any(|paper| paper.id == id) {
                    return Err("The paper is not in this library".into());
                }
                self.open_saved_paper(id, cx);
            }
        }
        Ok(serde_json::json!({"verdict": "not-run", "result": serde_json::Value::Null}))
    }
}
