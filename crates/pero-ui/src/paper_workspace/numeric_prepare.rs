//! Ask the host chat to prepare numeric candidates for the open figure.
use super::super::app_object::{figure_region_object, numeric_prepare_message, numeric_prepare_selection};
use super::super::model::CompareDraft;
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{action_button, ActionKind, Chrome, SPACE_8};

impl PaperWorkspace {
    pub(super) fn touch_numeric(&mut self) {
        self.values.numeric_revision = self.values.numeric_revision.saturating_add(1).max(1);
    }

    pub(super) fn numeric_region_object(&self) -> Option<serde_json::Value> {
        let extraction_id = selected_extraction(self).and_then(|item| (!item.id.is_empty()).then(|| item.id.clone()));
        let source = selected_extraction(self).and_then(|item| item.source.clone());
        let reading = self.reading.as_ref()?;
        let annotation_id = reading.numeric_id.as_deref()?;
        let pdf = reading.pdf.as_ref()?;
        let note = pdf.notes.iter().find(|note| note.id == annotation_id && note.kind == "figure")?;
        Some(figure_region_object(annotation_id, &pdf.id, &reading.id, note.page, &note.quote, &note.note, &note.created_at, &note.rects, extraction_id.as_deref(), source.as_ref(), self.values.numeric_revision))
    }

    pub(super) fn numeric_prepare_row(&self, annotation_id: &str, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(action_button(SharedString::from(format!("paper-numeric-prepare-{annotation_id}")), self.t("paper.numeric.prepare"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.prepare_numeric(cx))))
            .when(self.values.numeric_prepared, |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.prepared").to_string())))
            .into_any_element()
    }

    fn prepare_numeric(&mut self, cx: &mut Context<Self>) {
        if self.values.busy || self.reading.as_ref().is_some_and(|reading| reading.numeric_busy) {
            return;
        }
        let Some(region) = self.numeric_region_object() else { return };
        let object_id = region.get("id").and_then(|id| id.as_str()).unwrap_or("").to_string();
        if object_id.is_empty() {
            return;
        }
        let (paper_id, annotation_id) = {
            let Some(reading) = self.reading.as_ref() else { return };
            (reading.id.clone(), reading.numeric_id.clone().unwrap_or_default())
        };
        let extraction_id = selected_extraction(self).and_then(|item| (!item.id.is_empty()).then(|| item.id.clone()));
        let Some(selection) = numeric_prepare_selection(&annotation_id, &paper_id, extraction_id.as_deref()) else { return };
        let revision = self.values.numeric_revision.max(1);
        self.values.numeric_prepared = true;
        cx.emit(CompareDraft { message: numeric_prepare_message().to_string(), revision, selection: Some(selection), object_id });
        cx.notify();
    }
}

fn selected_extraction(workspace: &PaperWorkspace) -> Option<&super::super::model::NumericExtraction> {
    let snapshot = workspace.reading.as_ref().and_then(|reading| reading.numeric.as_ref())?;
    if snapshot.extractions.is_empty() {
        return None;
    }
    let index = workspace.values.extraction_index.filter(|index| *index < snapshot.extractions.len()).unwrap_or(snapshot.extractions.len() - 1);
    snapshot.extractions.get(index)
}
