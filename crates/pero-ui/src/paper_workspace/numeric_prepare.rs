//! Ask the host chat to prepare numeric candidates for the open figure.
use super::super::app_object::{figure_region_object, numeric_prepare_message, numeric_prepare_selection};
use super::super::model::{extraction_image_path, is_identity, kept_record_index, numeric_check_key, numeric_grade_key, numeric_issue_key, numeric_method_key, numeric_path, numeric_result_indexes, numeric_source_key, numeric_status_key, parse_numeric_snapshot, parse_png, CompareDraft, NumericAssessment, NumericSnapshot, NumericValue};
use super::super::numeric_entry::{AxisScale, NumericCorrection, NumericMethod, NumericSource};
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{action_button, list_row, segmented_option, ActionKind, Chrome, SPACE_8};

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
            .child(action_button(SharedString::from(format!("paper-numeric-source-{annotation_id}")), self.t("paper.numeric.back"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.show_figure_source(cx))))
            .child(action_button(SharedString::from(format!("paper-numeric-prepare-{annotation_id}")), self.t("paper.numeric.prepare"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.prepare_numeric(cx))))
            .child(action_button(SharedString::from(format!("paper-numeric-reload-{annotation_id}")), self.t("paper.numeric.reload"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.reload_numeric(cx))))
            .when(self.values.numeric_prepared, |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.prepared").to_string())))
            .into_any_element()
    }

    pub(super) fn reload_numeric(&mut self, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.numeric_busy || self.values.busy { return; }
        let Some(annotation_id) = reading.numeric_id.clone() else { return };
        let Some(path) = numeric_path(&annotation_id) else { return };
        let assessment_id = reading.numeric.as_ref().and_then(|snapshot| self.chosen_assessment(snapshot)).map(|item| item.id.clone()).unwrap_or_default();
        let extraction_id = selected_extraction(self).map(|item| item.id.clone()).unwrap_or_default();
        let previous_assessment = self.values.assessment_index;
        let previous_extraction = self.values.extraction_index;
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        let Some(reading) = self.reading.as_mut() else { return };
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = false;
        reading.numeric_reporting = false;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let applied = {
                    let Some(reading) = this.reading.as_mut() else { return };
                    if reading.generation != generation || reading.id != paper_id || reading.numeric_id.as_deref() != Some(annotation_id.as_str()) { return; }
                    reading.numeric_busy = false;
                    reading.numeric_extracting = false;
                    reading.numeric_freezing = false;
                    reading.numeric_reporting = false;
                    match loaded {
                        Ok(snapshot) => {
                            let assessment_index = kept_record_index(snapshot.assessments.iter().position(|item| !assessment_id.is_empty() && item.id == assessment_id), previous_assessment, snapshot.assessments.len(), !assessment_id.is_empty());
                            let extraction_index = kept_record_index(snapshot.extractions.iter().position(|item| !extraction_id.is_empty() && item.id == extraction_id), previous_extraction, snapshot.extractions.len(), !extraction_id.is_empty());
                            reading.numeric = Some(snapshot);
                            reading.numeric_note = None;
                            Some((assessment_index, extraction_index))
                        }
                        Err(error) => { reading.numeric_note = Some(error); None }
                    }
                };
                if let Some((assessment_index, extraction_index)) = applied {
                    this.values.assessment_index = assessment_index;
                    this.values.extraction_index = extraction_index;
                    this.touch_numeric();
                    this.load_extraction_crop(cx);
                }
                cx.notify();
            });
        }).detach();
    }

    fn show_figure_source(&mut self, cx: &mut Context<Self>) {
        let Some((annotation_id, page)) = self.reading.as_ref().and_then(|reading| {
            let annotation_id = reading.numeric_id.clone()?;
            let page = reading.pdf.as_ref()?.notes.iter().find(|note| note.id == annotation_id).map(|note| note.page)?;
            Some((annotation_id, page))
        }) else { return };
        let count = self.visible_pdf_pages();
        if page < 1 || usize::try_from(page).unwrap_or(0) > count {
            return;
        }
        let changed = self.reading.as_ref().is_some_and(|reading| reading.pdf_page != page);
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = page;
            if changed {
                reading.focus_span = None;
                reading.focus_regions.clear();
            }
        }
        self.page_image.note_focus = Some(annotation_id);
        self.values.layout_mark = None;
        if changed {
            self.remember_place();
            self.touch_object();
        }
        self.focus_generation = self.focus_generation.wrapping_add(1);
        cx.notify();
    }

    pub(super) fn load_extraction_crop(&mut self, cx: &mut Context<Self>) {
        let Some(id) = selected_extraction(self).map(|item| item.id.clone()).filter(|id| extraction_image_path(id).is_some()) else {
            self.values.crop = None;
            self.values.crop_target.clear();
            self.values.crop_full = false;
            return;
        };
        if self.values.crop_target == id {
            return;
        }
        let Some(path) = extraction_image_path(&id) else { return };
        self.values.crop = None;
        self.values.crop_full = false;
        self.values.crop_target = id.clone();
        self.values.crop_ticket = self.values.crop_ticket.wrapping_add(1);
        let ticket = self.values.crop_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_png(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.values.crop_ticket != ticket || this.values.crop_target != id {
                    return;
                }
                if let Ok(png) = loaded {
                    this.values.crop = Some((id, png));
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn extraction_crop(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (key, bytes) = shown_crop(self)?;
        let height = if self.values.crop_full { px(1600.) } else { px(480.) };
        let chrome = Chrome::from_app(cx);
        Some(div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes))).id(SharedString::from(format!("paper-numeric-crop-image-{key}"))).max_w_full().max_h(height).object_fit(gpui_kit::ObjectFit::Contain))
            .child(action_button(SharedString::from(format!("paper-numeric-crop-{key}")), self.t("paper.numeric.crop"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                this.values.crop_full = true;
                cx.notify();
            })))
            .into_any_element())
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

pub(super) fn assessment_at(items: &[NumericAssessment], index: Option<usize>) -> Option<&NumericAssessment> {
    if items.is_empty() {
        return None;
    }
    let chosen = index.filter(|index| *index < items.len()).unwrap_or(items.len() - 1);
    items.get(chosen)
}

impl PaperWorkspace {
    pub(super) fn open_saved_assessment(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.values.assessment_index == Some(index) {
            return;
        }
        self.values.assessment_index = Some(index);
        self.values.checked = false;
        self.values.trend = false;
        self.values.review_axis = false;
        if let Some(reading) = self.reading.as_mut() {
            reading.numeric_report = None;
        }
        cx.notify();
    }

    pub(super) fn candidate_origin(&self, value: &NumericValue) -> Option<String> {
        let source = numeric_source_key(&value.source).map(|key| self.t(key));
        let method = numeric_method_key(&value.method).map(|key| self.t(key));
        match (source, method) {
            (Some(source), Some(method)) => Some(format!("{source} / {method}")),
            (Some(source), None) => Some(source.to_string()),
            (None, Some(method)) => Some(method.to_string()),
            (None, None) => None,
        }
    }

    pub(super) fn chosen_assessment<'a>(&self, snapshot: &'a NumericSnapshot) -> Option<&'a NumericAssessment> {
        assessment_at(&snapshot.assessments, self.values.assessment_index)
    }

    pub(super) fn assessment_rows(&self, snapshot: &NumericSnapshot, cx: &mut Context<Self>) -> AnyElement {
        let items = &snapshot.assessments;
        let selected = self.values.assessment_index.filter(|index| *index < items.len()).unwrap_or(items.len().saturating_sub(1));
        let mut rows = Vec::new();
        let results = numeric_result_indexes(items);
        if results.len() > 1 {
            rows.push(div().text_color(Chrome::from_app(cx).palette.text_muted).child(self.t("paper.numeric.saved").to_string()).into_any_element());
            for (slot, index) in results.into_iter().enumerate() {
                let title = saved_result_title(self, &items[index]);
                let chrome = Chrome::from_app(cx);
                rows.push(list_row(("paper-numeric-result", slot), title, None, None, index == selected, None, chrome).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_saved_assessment(index, cx))).into_any_element());
            }
        }
        if items.len() > 1 {
            rows.push(div().text_color(Chrome::from_app(cx).palette.text_muted).child(self.t("paper.numeric.history").to_string()).into_any_element());
            for (index, item) in items.iter().enumerate() {
                let status = numeric_status_key(&item.status).map(|key| self.t(key).to_string()).filter(|label| !label.is_empty()).unwrap_or_else(|| item.status.clone());
                let title = if status.is_empty() { format!("{}", index + 1) } else { format!("{}: {status}", index + 1) };
                let chrome = Chrome::from_app(cx);
                rows.push(list_row(("paper-numeric-assessment", index), title, None, None, index == selected, None, chrome).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_saved_assessment(index, cx))).into_any_element());
            }
        }
        if let Some(item) = items.get(selected) {
            if let Some(key) = numeric_status_key(&item.status) {
                rows.push(self.runtime_muted(self.t(key).to_string(), cx));
            } else if !item.status.is_empty() {
                rows.push(self.runtime_muted(item.status.clone(), cx));
            }
            for issue in &item.issues {
                if let Some(key) = numeric_issue_key(issue) {
                    rows.push(div().whitespace_normal().text_color(Chrome::from_app(cx).palette.text_muted).child(self.t(key).to_string()).into_any_element());
                }
            }
            let cross = self.t(numeric_check_key(&item.cross_check).unwrap_or("paper.numeric.check.none"));
            let caption = self.t(numeric_check_key(&item.caption_axis).unwrap_or("paper.numeric.check.none"));
            rows.push(list_row(("paper-numeric-cross", selected), self.t("paper.numeric.comparison"), Some(cross.into()), None, false, None, Chrome::from_app(cx)).into_any_element());
            rows.push(list_row(("paper-numeric-caption-axis", selected), self.t("paper.numeric.caption_axis"), Some(caption.into()), None, false, None, Chrome::from_app(cx)).into_any_element());
            let grade = numeric_grade_key(&item.grade).map(|key| self.t(key).to_string()).unwrap_or_else(|| item.grade.clone());
            if !grade.is_empty() {
                rows.push(list_row(("paper-numeric-grade", selected), self.t("paper.numeric.grade"), Some(grade.into()), None, false, None, Chrome::from_app(cx)).into_any_element());
            }
            let chrome = Chrome::from_app(cx);
            let busy = self.values.busy || self.reading.as_ref().is_some_and(|reading| reading.numeric_busy);
            for (index, value) in item.candidates.iter().enumerate() {
                rows.push(self.numeric_row(value, chrome));
                rows.push(action_button(SharedString::from(format!("paper-numeric-correct-{selected}-{index}")), self.t("paper.numeric.correct"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, window, cx| this.fill_saved_candidate(selected, index, window, cx))).into_any_element());
            }
        }
        let chrome = Chrome::from_app(cx);
        div().flex().flex_col().gap(chrome.geo(SPACE_8)).children(rows).into_any_element()
    }

    pub(super) fn review_axes(&self, busy: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let index = self.values.assessment_index;
        let axes = self.reading.as_ref().and_then(|reading| reading.numeric.as_ref()).map(|snapshot| {
            assessment_at(&snapshot.assessments, index).map(|item| item.candidates.iter().filter(|value| saved_axis(value)).cloned().collect::<Vec<_>>()).unwrap_or_default()
        }).unwrap_or_default();
        if axes.is_empty() {
            return None;
        }
        let mut rows = Vec::new();
        rows.push(div().text_color(Chrome::from_app(cx).palette.text_muted).child(self.t("paper.numeric.axis").to_string()).into_any_element());
        for (index, value) in axes.iter().enumerate() {
            let unknown = self.t("paper.numeric.unknown").to_string();
            let scale = match value.scale.as_str() {
                "linear" => self.t("paper.numeric.scale_linear").to_string(),
                "log" => self.t("paper.numeric.scale_log").to_string(),
                "auto" => self.t("paper.numeric.scale_auto").to_string(),
                _ => unknown.clone(),
            };
            let unit = if value.unit.is_empty() { unknown.clone() } else { value.unit.clone() };
            let multiplier = if value.multiplier.is_empty() { unknown.clone() } else { value.multiplier.clone() };
            let ticks = value.ticks.replace('\n', " / ");
            let ticks = if ticks.is_empty() { unknown.clone() } else { ticks };
            let pixel = if value.pixel.is_empty() { unknown } else { value.pixel.clone() };
            let chrome = Chrome::from_app(cx);
            if !value.metric.is_empty() {
                rows.push(div().text_color(chrome.palette.text_muted).child(value.metric.clone()).into_any_element());
            }
            rows.push(list_row(("paper-numeric-review-scale", index), self.t("paper.numeric.scale"), Some(scale.into()), None, false, None, chrome).into_any_element());
            rows.push(list_row(("paper-numeric-review-unit", index), self.t("paper.numeric.unit"), Some(unit.into()), None, false, None, chrome).into_any_element());
            rows.push(list_row(("paper-numeric-review-multiplier", index), self.t("paper.numeric.multiplier"), Some(multiplier.into()), None, false, None, chrome).into_any_element());
            rows.push(list_row(("paper-numeric-review-ticks", index), self.t("paper.numeric.ticks"), Some(ticks.into()), None, false, None, chrome).into_any_element());
            rows.push(list_row(("paper-numeric-review-pixel", index), self.t("paper.numeric.pixel"), Some(pixel.into()), None, false, None, chrome).into_any_element());
        }
        let checked = self.values.review_axis;
        let chrome = Chrome::from_app(cx);
        rows.push(segmented_option("paper-numeric-review-axis", self.t("paper.numeric.reviewed"), checked, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| {
            this.values.review_axis = !this.values.review_axis;
            cx.notify();
        })).into_any_element());
        Some(div().flex().flex_col().gap(chrome.geo(SPACE_8)).children(rows).into_any_element())
    }

    pub(super) fn correction_note(&self, busy: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.values.correction.is_none() {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.correct_hint").to_string()))
                .child(action_button("paper-numeric-fresh", self.t("paper.numeric.fresh"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, window, cx| this.clear_saved_candidate(window, cx))))
                .into_any_element(),
        )
    }

    pub(super) fn fill_saved_candidate(&mut self, assessment_index: usize, candidate_index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let saved = self.reading.as_ref().and_then(|reading| reading.numeric.as_ref()).and_then(|snapshot| {
            let assessment = snapshot.assessments.get(assessment_index)?;
            let value = assessment.candidates.get(candidate_index)?.clone();
            Some((value, assessment.extraction_id.clone(), assessment.id.clone()))
        });
        let Some((value, assessment_extraction, assessment_id)) = saved else { return };
        self.write_candidate(&value, window, cx);
        let extraction_id = if !value.extraction_id.is_empty() { value.extraction_id.clone() } else { assessment_extraction };
        self.values.correction = is_identity(&value.id).then(|| NumericCorrection {
            evidence_id: value.id,
            assessment_id: is_identity(&assessment_id).then(|| assessment_id).unwrap_or_default(),
            extraction_id,
        });
        cx.notify();
    }

    pub(super) fn clear_saved_candidate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = NumericValue {
            id: String::new(), metric: String::new(), condition: String::new(), series: String::new(), statistic: String::new(), detail: String::new(), unit: String::new(), raw_text: String::new(), value: String::new(), source: "figure".to_string(), method: "visual".to_string(), extraction_id: String::new(), ticks: String::new(), scale: "auto".to_string(), multiplier: "1".to_string(), pixel: String::new(),
        };
        self.write_candidate(&value, window, cx);
        self.values.correction = None;
        cx.notify();
    }

    fn write_candidate(&mut self, value: &NumericValue, window: &mut Window, cx: &mut Context<Self>) {
        let metric = value.metric.clone();
        let condition = value.condition.clone();
        let series = value.series.clone();
        let statistic = value.statistic.clone();
        let unit = value.unit.clone();
        let raw = value.raw_text.clone();
        let amount = value.value.clone();
        let ticks = value.ticks.clone();
        let multiplier = if value.multiplier.is_empty() { "1".to_string() } else { value.multiplier.clone() };
        let pixel = value.pixel.clone();
        self.values.metric.update(cx, |state, cx| state.set_value(metric, window, cx));
        self.values.condition.update(cx, |state, cx| state.set_value(condition, window, cx));
        self.values.series.update(cx, |state, cx| state.set_value(series, window, cx));
        self.values.statistic.update(cx, |state, cx| state.set_value(statistic, window, cx));
        self.values.unit.update(cx, |state, cx| state.set_value(unit, window, cx));
        self.values.raw.update(cx, |state, cx| state.set_value(raw, window, cx));
        self.values.value.update(cx, |state, cx| state.set_value(amount, window, cx));
        self.values.ticks.update(cx, |state, cx| state.set_value(ticks, window, cx));
        self.values.multiplier.update(cx, |state, cx| state.set_value(multiplier, window, cx));
        self.values.pixel.update(cx, |state, cx| state.set_value(pixel, window, cx));
        self.values.reviewer.update(cx, |state, cx| state.set_value(String::new(), window, cx));
        self.values.reason.update(cx, |state, cx| state.set_value(String::new(), window, cx));
        self.values.comparison.update(cx, |state, cx| state.set_value(String::new(), window, cx));
        self.values.comparison_text.update(cx, |state, cx| state.set_value(String::new(), window, cx));
        self.values.source = saved_source(&value.source);
        self.values.method = saved_method(&value.method);
        self.values.scale = saved_scale(&value.scale);
        self.values.reviewed = false;
        self.values.trend = false;
        self.values.checked = false;
    }

    pub(crate) fn host_data_changed(&mut self, cx: &mut Context<Self>) {
        self.refresh(cx);
        self.values.checked = false;
        self.values.trend = false;
        self.values.review_axis = false;
        let Some(id) = self.reading.as_ref().and_then(|reading| reading.numeric_id.clone()) else { return };
        self.load_numeric(id, cx);
    }
}

fn saved_result_title(workspace: &PaperWorkspace, item: &NumericAssessment) -> String {
    let unknown = workspace.t("paper.numeric.unknown");
    let status = numeric_status_key(&item.status).map(|key| workspace.t(key)).filter(|label| !label.is_empty()).unwrap_or(item.status.as_str());
    let Some(value) = item.candidates.first() else {
        return format!("{unknown}: — {unknown} / {unknown} / {unknown} ({status})");
    };
    let part = |text: &str| if text.is_empty() { unknown.to_string() } else { text.to_string() };
    let amount = if value.value.is_empty() { "—".to_string() } else { value.value.clone() };
    format!("{}: {amount} {} / {} / {} ({status})", part(&value.metric), part(&value.unit), part(&value.series), part(&value.condition))
}

fn saved_axis(value: &NumericValue) -> bool {
    !value.scale.is_empty() || !value.ticks.is_empty() || !value.multiplier.is_empty() || !value.pixel.is_empty()
}

fn saved_source(value: &str) -> NumericSource {
    match value {
        "caption" => NumericSource::Caption,
        "table" => NumericSource::Table,
        "text" => NumericSource::Text,
        _ => NumericSource::Figure,
    }
}

fn saved_method(value: &str) -> NumericMethod {
    match value {
        "manual" => NumericMethod::Manual,
        "native_text" => NumericMethod::NativeText,
        "ocr" => NumericMethod::Ocr,
        "pixel_calibration" => NumericMethod::Pixel,
        _ => NumericMethod::Visual,
    }
}

fn saved_scale(value: &str) -> AxisScale {
    match value {
        "linear" => AxisScale::Linear,
        "log" => AxisScale::Log,
        _ => AxisScale::Auto,
    }
}

fn shown_crop(workspace: &PaperWorkspace) -> Option<(String, Vec<u8>)> {
    let extraction_id = selected_extraction(workspace).map(|item| item.id.clone()).filter(|id| !id.is_empty());
    if let Some(id) = extraction_id.as_ref() {
        if let Some((saved, bytes)) = workspace.values.crop.as_ref() {
            if saved == id {
                return Some((saved.clone(), bytes.clone()));
            }
        }
    }
    let annotation_id = workspace.reading.as_ref().and_then(|reading| reading.numeric_id.clone())?;
    let bytes = workspace.reading.as_ref()?.figures.iter().find(|(id, _)| id == &annotation_id).map(|(_, bytes)| bytes.clone())?;
    Some((annotation_id, bytes))
}

fn selected_extraction(workspace: &PaperWorkspace) -> Option<&super::super::model::NumericExtraction> {
    let snapshot = workspace.reading.as_ref().and_then(|reading| reading.numeric.as_ref())?;
    if snapshot.extractions.is_empty() {
        return None;
    }
    let index = workspace.values.extraction_index.filter(|index| *index < snapshot.extractions.len()).unwrap_or(snapshot.extractions.len() - 1);
    snapshot.extractions.get(index)
}
