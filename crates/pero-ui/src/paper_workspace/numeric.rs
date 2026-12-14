//! Enter one numeric candidate and send it for assessment.
use super::super::model::{numeric_path, parse_numeric_snapshot, NumericReference, NumericSnapshot};
use super::super::numeric_entry::{numeric_assess_request, numeric_review_request, AxisScale, NumericCandidate, NumericCorrection, NumericMethod, NumericSource};
use super::PaperWorkspace;
use gpui_kit::{
    component::{
        input::{Input, InputState, Textarea, TextareaState},
        *,
    },
    prelude::*,
    *,
};
use pero_theme::{ActionKind, Chrome, SPACE_8, TYPE_CAPTION, action_button, search_field, segmented_option, segmented_track};

const SOURCES: [(NumericSource, &str); 4] = [
    (NumericSource::Figure, "paper.numeric.figure"),
    (NumericSource::Caption, "paper.numeric.caption"),
    (NumericSource::Table, "paper.numeric.table"),
    (NumericSource::Text, "paper.numeric.text_source"),
];
const METHODS: [(NumericMethod, &str); 5] = [
    (NumericMethod::Manual, "paper.numeric.manual"),
    (NumericMethod::Visual, "paper.numeric.visual"),
    (NumericMethod::NativeText, "paper.numeric.native_text"),
    (NumericMethod::Ocr, "paper.numeric.ocr_method"),
    (NumericMethod::Pixel, "paper.numeric.pixel_method"),
];
const SCALES: [(AxisScale, &str); 3] = [
    (AxisScale::Auto, "paper.numeric.scale_auto"),
    (AxisScale::Linear, "paper.numeric.scale_linear"),
    (AxisScale::Log, "paper.numeric.scale_log"),
];

fn toggle_mark(marks: &mut Vec<u16>, index: u16) {
    if let Some(pos) = marks.iter().position(|item| *item == index) {
        marks.remove(pos);
    } else {
        marks.push(index);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LayoutWork {
    Status,
    Analyze,
    Reload,
}

pub(super) struct ValueDesk {
    pub(super) metric: Entity<InputState>,
    pub(super) condition: Entity<InputState>,
    pub(super) series: Entity<InputState>,
    pub(super) statistic: Entity<InputState>,
    pub(super) unit: Entity<InputState>,
    pub(super) raw: Entity<TextareaState>,
    pub(super) value: Entity<InputState>,
    pub(super) reviewer: Entity<InputState>,
    pub(super) reason: Entity<TextareaState>,
    pub(super) ticks: Entity<TextareaState>,
    pub(super) multiplier: Entity<InputState>,
    pub(super) pixel: Entity<InputState>,
    pub(super) comparison: Entity<InputState>,
    pub(super) comparison_text: Entity<TextareaState>,
    pub(super) source: NumericSource,
    pub(super) method: NumericMethod,
    pub(super) scale: AxisScale,
    pub(super) reviewed: bool,
    pub(super) trend: bool,
    pub(super) checked: bool,
    pub(super) review_axis: bool,
    pub(super) busy: bool,
    generation: u64,
    pub(super) layout_open: bool,
    pub(super) layout_annotation: String,
    layout_status: Option<super::super::numeric_layout::LayoutCheck>,
    layouts: Vec<super::super::numeric_layout::PageLayout>,
    layout_index: Option<usize>,
    layout_busy: bool,
    layout_work: Option<LayoutWork>,
    layout_error: Option<String>,
    layout_ticket: u64,
    pub(super) layout_mark: Option<super::super::numeric_layout::LayoutAnchor>,
    layout_texts_open: bool,
    layout_text_open: Vec<u16>,
    layout_original_open: Vec<u16>,
    pub(super) runtime: Option<super::super::docling_runtime::RuntimeStatus>,
    pub(super) runtime_error: Option<String>,
    pub(super) runtime_busy: bool,
    pub(super) runtime_action: bool,
    pub(super) runtime_cancelling: bool,
    pub(super) runtime_ticket: u64,
    pub(super) extraction_index: Option<usize>, pub(super) assessment_index: Option<usize>,
    pub(super) numeric_revision: u64,
    pub(super) numeric_prepared: bool,
    pub(super) crop: Option<(String, Vec<u8>)>, pub(super) crop_target: String,
    pub(super) crop_full: bool, pub(super) crop_ticket: u64, pub(super) correction: Option<NumericCorrection>,
}

impl ValueDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        Self {
            metric: cx.new(|cx| InputState::new(window, cx)),
            condition: cx.new(|cx| InputState::new(window, cx)),
            series: cx.new(|cx| InputState::new(window, cx)),
            statistic: cx.new(|cx| InputState::new(window, cx)),
            unit: cx.new(|cx| InputState::new(window, cx)),
            raw: cx.new(|cx| TextareaState::new(window, cx)),
            value: cx.new(|cx| InputState::new(window, cx)),
            reviewer: cx.new(|cx| InputState::new(window, cx)),
            reason: cx.new(|cx| TextareaState::new(window, cx)),
            ticks: cx.new(|cx| TextareaState::new(window, cx)),
            multiplier: cx.new(|cx| InputState::new(window, cx)),
            pixel: cx.new(|cx| InputState::new(window, cx)),
            comparison: cx.new(|cx| InputState::new(window, cx)),
            comparison_text: cx.new(|cx| TextareaState::new(window, cx)),
            source: NumericSource::Figure,
            method: NumericMethod::Manual,
            scale: AxisScale::Auto,
            reviewed: false,
            trend: false,
            checked: false,
            review_axis: false,
            busy: false,
            generation: 0,
            layout_open: false,
            layout_annotation: String::new(),
            layout_status: None,
            layouts: Vec::new(),
            layout_index: None,
            layout_busy: false,
            layout_work: None,
            layout_error: None,
            layout_ticket: 0,
            layout_mark: None,
            layout_texts_open: false,
            layout_text_open: Vec::new(),
            layout_original_open: Vec::new(),
            runtime: None,
            runtime_error: None,
            runtime_busy: false,
            runtime_action: false,
            runtime_cancelling: false,
            runtime_ticket: 0,
            extraction_index: None, assessment_index: None,
            numeric_revision: 1,
            numeric_prepared: false,
            crop: None, crop_target: String::new(),
            crop_full: false, crop_ticket: 0, correction: None,
        }
    }
}

impl PaperWorkspace {
    pub(super) fn place_values(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let metric = self.values.metric.clone();
        let condition = self.values.condition.clone();
        let series = self.values.series.clone();
        let statistic = self.values.statistic.clone();
        let unit = self.values.unit.clone();
        let raw = self.values.raw.clone();
        let value = self.values.value.clone();
        let reviewer = self.values.reviewer.clone();
        let reason = self.values.reason.clone();
        let ticks = self.values.ticks.clone();
        let multiplier = self.values.multiplier.clone();
        let pixel = self.values.pixel.clone();
        let comparison = self.values.comparison.clone();
        let comparison_text = self.values.comparison_text.clone();
        let metric_label = self.t("paper.numeric.metric");
        let condition_label = self.t("paper.numeric.condition");
        let series_label = self.t("paper.numeric.series");
        let statistic_label = self.t("paper.numeric.statistic");
        let unit_label = self.t("paper.numeric.unit");
        let raw_label = self.t("paper.numeric.raw");
        let value_label = self.t("paper.numeric.value");
        let reviewer_label = self.t("paper.numeric.reviewer");
        let reason_label = self.t("paper.numeric.reason");
        let ticks_label = self.t("paper.numeric.ticks");
        let multiplier_label = self.t("paper.numeric.multiplier");
        let pixel_label = self.t("paper.numeric.pixel");
        let comparison_label = self.t("paper.numeric.comparison");
        let comparison_text_label = self.t("paper.numeric.comparison_text");
        metric.update(cx, |state, cx| state.set_placeholder(metric_label, window, cx));
        condition.update(cx, |state, cx| state.set_placeholder(condition_label, window, cx));
        series.update(cx, |state, cx| state.set_placeholder(series_label, window, cx));
        statistic.update(cx, |state, cx| state.set_placeholder(statistic_label, window, cx));
        unit.update(cx, |state, cx| state.set_placeholder(unit_label, window, cx));
        raw.update(cx, |state, cx| state.set_placeholder(raw_label, window, cx));
        value.update(cx, |state, cx| state.set_placeholder(value_label, window, cx));
        reviewer.update(cx, |state, cx| state.set_placeholder(reviewer_label, window, cx));
        reason.update(cx, |state, cx| state.set_placeholder(reason_label, window, cx));
        ticks.update(cx, |state, cx| state.set_placeholder(ticks_label, window, cx));
        multiplier.update(cx, |state, cx| state.set_placeholder(multiplier_label, window, cx));
        pixel.update(cx, |state, cx| state.set_placeholder(pixel_label, window, cx));
        comparison.update(cx, |state, cx| state.set_placeholder(comparison_label, window, cx));
        comparison_text.update(cx, |state, cx| state.set_placeholder(comparison_text_label, window, cx));
    }

    pub(super) fn numeric_generation(&self) -> u64 { self.values.generation }

    pub(super) fn interrupt_values(&mut self) {
        self.values.generation = self.values.generation.wrapping_add(1);
        self.values.busy = false;
        self.values.extraction_index = None; self.values.assessment_index = None;
        self.values.numeric_prepared = false; self.values.checked = false; self.values.trend = false; self.values.review_axis = false;
        self.values.crop = None; self.values.crop_target.clear(); self.values.crop_full = false;
        self.values.crop_ticket = self.values.crop_ticket.wrapping_add(1); self.values.correction = None;
        self.touch_numeric();
    }

    pub(super) fn numeric_candidate(&self, annotation_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.values.busy || self.reading.as_ref().is_some_and(|reading| reading.numeric_busy);
        let axis = self.values.source == NumericSource::Figure || self.values.method == NumericMethod::Pixel;
        let sources = self.value_sources(busy, cx);
        let methods = self.value_methods(busy, cx);
        let axis_form = axis.then(|| self.value_axis(busy, cx));
        let index = self.values.assessment_index;
        let assessment_id = self.reading.as_ref().and_then(|reading| reading.numeric.as_ref()).and_then(|snapshot| super::numeric_prepare::assessment_at(&snapshot.assessments, index)).map(|item| item.id.clone()).filter(|id| !id.is_empty());
        let review = assessment_id.as_ref().map(|id| self.value_review(annotation_id, id, busy, cx));
        let correction = self.correction_note(busy, cx);
        let chrome = Chrome::from_app(cx);
        let annotation_id = annotation_id.to_string();
        let assessing = self.values.busy;
        div()
            .id("paper-numeric-entry")
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.numeric.entry")))
            .when_some(correction, |el, note| el.child(note))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.source")))
            .child(sources)
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.method")))
            .child(methods)
            .child(search_field(Input::new(&self.values.metric), chrome).w_full())
            .child(search_field(Input::new(&self.values.condition), chrome).w_full())
            .child(search_field(Input::new(&self.values.series), chrome).w_full())
            .child(search_field(Input::new(&self.values.statistic), chrome).w_full())
            .child(search_field(Input::new(&self.values.unit), chrome).w_full())
            .child(Textarea::new(&self.values.raw).h(px(64.)).w_full())
            .child(search_field(Input::new(&self.values.value), chrome).w_full())
            .when_some(axis_form, |el, form| el.child(form))
            .child(search_field(Input::new(&self.values.reviewer), chrome).w_full())
            .child(Textarea::new(&self.values.reason).h(px(64.)).w_full())
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.comparison")))
            .child(search_field(Input::new(&self.values.comparison), chrome).w_full())
            .child(Textarea::new(&self.values.comparison_text).h(px(64.)).w_full())
            .child(
                action_button("paper-numeric-assess", self.t(if assessing { "paper.numeric.assessing" } else { "paper.numeric.assess" }), ActionKind::Primary, chrome, cx)
                    .disabled(busy)
                    .self_start()
                    .on_click(cx.listener(move |this, _, _, cx| this.assess_numeric(annotation_id.clone(), cx))),
            )
            .when_some(review, |el, review| el.child(review))
            .into_any_element()
    }

    fn value_sources(&self, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let selected = self.values.source;
        segmented_track(chrome)
            .children(SOURCES.into_iter().enumerate().map(|(index, (source, key))| {
                segmented_option(("paper-numeric-source", index), self.t(key), selected == source, chrome, cx).disabled(busy).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.values.source = source;
                        cx.notify();
                    },
                ))
            }))
            .into_any_element()
    }

    fn value_methods(&self, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let selected = self.values.method;
        segmented_track(chrome)
            .children(METHODS.into_iter().enumerate().map(|(index, (method, key))| {
                segmented_option(("paper-numeric-method", index), self.t(key), selected == method, chrome, cx).disabled(busy).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.values.method = method;
                        cx.notify();
                    },
                ))
            }))
            .into_any_element()
    }

    fn value_axis(&self, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let scale = self.values.scale;
        let reviewed = self.values.reviewed;
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.numeric.axis")))
            .child(Textarea::new(&self.values.ticks).h(px(72.)).w_full())
            .child(segmented_track(chrome).children(SCALES.into_iter().enumerate().map(|(index, (choice, key))| {
                segmented_option(("paper-numeric-scale", index), self.t(key), scale == choice, chrome, cx).disabled(busy).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.values.scale = choice;
                        this.values.reviewed = false;
                        cx.notify();
                    },
                ))
            })))
            .child(search_field(Input::new(&self.values.multiplier), chrome).w_full())
            .child(search_field(Input::new(&self.values.pixel), chrome).w_full())
            .child(segmented_option("paper-numeric-reviewed", self.t("paper.numeric.reviewed"), reviewed, chrome, cx).disabled(busy).on_click(cx.listener(
                |this, _, _, cx| {
                    this.values.reviewed = !this.values.reviewed;
                    cx.notify();
                },
            )))
            .into_any_element()
    }

    fn value_review(&self, annotation_id: &str, assessment_id: &str, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let axes = self.review_axes(busy, cx);
        let chrome = Chrome::from_app(cx);
        let trend = self.values.trend;
        let checked = self.values.checked;
        let reviewer = self.values.reviewer.read(cx).value().trim().is_empty();
        let reason = self.values.reason.read(cx).value().trim().is_empty();
        let annotation_id = annotation_id.to_string();
        let assessment_id = assessment_id.to_string();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.numeric.confirm")))
            .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.review_note").to_string()))
            .child(segmented_option("paper-numeric-trend", self.t("paper.numeric.trend_review"), trend, chrome, cx).disabled(busy).on_click(cx.listener(
                |this, _, _, cx| {
                    this.values.trend = !this.values.trend;
                    cx.notify();
                },
            )))
            .child(segmented_option("paper-numeric-checked", self.t("paper.numeric.checked"), checked, chrome, cx).disabled(busy).on_click(cx.listener(
                |this, _, _, cx| {
                    this.values.checked = !this.values.checked;
                    cx.notify();
                },
            )))
            .when_some(axes, |el, axes| el.child(axes))
            .child(
                action_button("paper-numeric-confirm", self.t("paper.numeric.confirm"), ActionKind::Primary, chrome, cx)
                    .disabled(busy || !checked || reviewer || reason)
                    .self_start()
                    .on_click(cx.listener(move |this, _, _, cx| this.confirm_numeric(annotation_id.clone(), assessment_id.clone(), cx))),
            )
            .into_any_element()
    }

    fn assess_numeric(&mut self, annotation_id: String, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.numeric_busy || self.values.busy || reading.numeric_id.as_deref() != Some(annotation_id.as_str()) {
            return;
        }
        let Some(path) = numeric_path(&annotation_id) else {
            self.note_numeric("paper.numeric.invalid", cx);
            return;
        };
        let metric = self.values.metric.read(cx).value().to_string();
        let condition = self.values.condition.read(cx).value().to_string();
        let series = self.values.series.read(cx).value().to_string();
        let statistic = self.values.statistic.read(cx).value().to_string();
        let unit = self.values.unit.read(cx).value().to_string();
        let raw = self.values.raw.read(cx).value().to_string();
        let value = self.values.value.read(cx).value().to_string();
        let reviewer = self.values.reviewer.read(cx).value().to_string();
        let reason = self.values.reason.read(cx).value().to_string();
        let ticks = self.values.ticks.read(cx).value().to_string();
        let multiplier = self.values.multiplier.read(cx).value().to_string();
        let pixel = self.values.pixel.read(cx).value().to_string();
        let comparison = self.values.comparison.read(cx).value().to_string();
        let comparison_text = self.values.comparison_text.read(cx).value().to_string();
        let correction = self.values.correction.clone();
        let candidate = NumericCandidate {
            metric: &metric,
            condition: &condition,
            series: &series,
            statistic: &statistic,
            unit: &unit,
            raw: &raw,
            value: &value,
            source: self.values.source,
            method: self.values.method,
            reviewer: &reviewer,
            reason: &reason,
            ticks: &ticks,
            scale: self.values.scale,
            multiplier: &multiplier,
            pixel: &pixel,
            axis_reviewed: self.values.reviewed,
            comparison: &comparison,
            comparison_text: &comparison_text,
            previous_id: correction.as_ref().map(|item| item.evidence_id.as_str()).unwrap_or(""), previous_assessment: correction.as_ref().map(|item| item.assessment_id.as_str()).unwrap_or(""),
            extraction_id: correction.as_ref().map(|item| item.extraction_id.as_str()).unwrap_or(""),
        };
        let body = match numeric_assess_request(&annotation_id, &candidate) {
            Ok(body) => body,
            Err(key) => {
                self.note_numeric(key, cx);
                return;
            }
        };
        let Some(reading) = self.reading.as_mut() else { return };
        let paper_generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = false;
        reading.numeric_reporting = false;
        reading.numeric_report = None;
        self.values.generation = self.values.generation.wrapping_add(1);
        let request = self.values.generation;
        self.values.busy = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/numeric/assess", body).map_err(|error| error.to_string())?;
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| this.settle_numeric(request, paper_generation, paper_id, annotation_id, loaded, cx));
        }).detach();
    }

    fn confirm_numeric(&mut self, annotation_id: String, assessment_id: String, cx: &mut Context<Self>) {
        if !self.values.checked {
            return;
        }
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.numeric_busy || self.values.busy || reading.numeric_id.as_deref() != Some(annotation_id.as_str()) {
            return;
        }
        if reading.numeric.as_ref().is_none_or(|snapshot| !snapshot.assessments.iter().any(|item| item.id == assessment_id)) {
            return;
        }
        let Some(path) = numeric_path(&annotation_id) else {
            self.note_numeric("paper.numeric.invalid", cx);
            return;
        };
        let reviewer = self.values.reviewer.read(cx).value().to_string();
        let reason = self.values.reason.read(cx).value().to_string();
        let trend = self.values.trend;
        let axis_reviewed = self.values.review_axis;
        let Some(reading) = self.reading.as_mut() else { return };
        let paper_generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = false;
        reading.numeric_reporting = false;
        reading.numeric_report = None;
        self.values.generation = self.values.generation.wrapping_add(1);
        let request = self.values.generation;
        self.values.busy = true;
        let apps = crate::native::apps();
        let settle_id = annotation_id.clone();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let overview = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                let body = numeric_review_request(&overview, &annotation_id, &assessment_id, &reviewer, &reason, trend, axis_reviewed).map_err(str::to_string)?;
                apps.app_api("paper-agent", "POST", "/api/numeric/assess", body).map_err(|error| error.to_string())?;
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| this.settle_numeric(request, paper_generation, paper_id, settle_id, loaded, cx));
        }).detach();
    }

    fn settle_numeric(&mut self, request: u64, paper_generation: u64, paper_id: String, annotation_id: String, loaded: Result<NumericSnapshot, String>, cx: &mut Context<Self>) {
        if self.values.generation != request {
            return;
        }
        self.values.busy = false;
        let loaded = loaded.map_err(|error| self.numeric_failure(error));
        let Some(reading) = self.reading.as_mut() else {
            cx.notify();
            return;
        };
        if reading.generation != paper_generation || reading.id != paper_id || reading.numeric_id.as_deref() != Some(annotation_id.as_str()) {
            cx.notify();
            return;
        }
        reading.numeric_busy = false;
        reading.numeric_extracting = false;
        reading.numeric_freezing = false;
        reading.numeric_reporting = false;
        let saved = loaded.is_ok();
        match loaded {
            Ok(snapshot) => {
                reading.numeric = Some(snapshot);
                reading.numeric_note = None;
            }
            Err(error) => reading.numeric_note = Some(error),
        }
        if saved {
            self.values.checked = false;
            self.values.assessment_index = None;
        }
        cx.notify();
    }

    fn numeric_failure(&self, error: String) -> String {
        if error == "paper.numeric.invalid" || error == "paper.numeric.review_pair" { self.t(&error).to_string() } else { error }
    }

    fn note_numeric(&mut self, key: &str, cx: &mut Context<Self>) {
        let message = self.t(key).to_string();
        if let Some(reading) = self.reading.as_mut() {
            reading.numeric_note = Some(message);
        }
        cx.notify();
    }

    pub(super) fn layout_panel(&self, annotation_id: &str, cx: &mut Context<Self>) -> AnyElement {
        use pero_theme::{ActionKind, Chrome, SPACE_8, action_button};
        let current = self.values.layout_annotation == annotation_id;
        let status = current.then(|| self.values.layout_status.clone()).flatten();
        let pictures = current.then(|| self.layout_pictures(cx)).flatten();
        let saved = current.then(|| self.layout_saved_row(cx)).flatten();
        let failure = current.then(|| self.values.layout_error.clone()).flatten();
        let has_layout = current && self.values.layout_index.is_some();
        let runtime = (self.values.layout_open && current).then(|| self.layout_runtime(cx));
        let busy_key = match self.values.layout_work {
            Some(LayoutWork::Analyze) => "paper.numeric.layout.running",
            Some(LayoutWork::Reload) => "paper.numeric.layout.reading",
            _ => "paper.numeric.layout.checking",
        };
        let chrome = Chrome::from_app(cx);
        let id = annotation_id.to_string();
        let analyze = id.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(action_button("paper-numeric-layout", self.t("paper.numeric.layout"), ActionKind::Ghost, chrome, cx).disabled(self.values.layout_busy).on_click(cx.listener(move |this, _, _, cx| this.toggle_layout(id.clone(), cx))))
            .when(self.values.layout_open && current, |el| {
                el.child(div().whitespace_normal().child(self.t("paper.numeric.layout.warning").to_string()))
                    .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.layout.policy").to_string()))
                    .when(self.values.layout_busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t(busy_key))))
                    .when_some(status.clone(), |el, status| {
                        let name = [status.provider, status.version].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
                        let state = self.t(if status.available { "paper.numeric.layout.available" } else { "paper.numeric.layout.unavailable" });
                        let line = if name.is_empty() { state.to_string() } else { format!("{name}: {state}") };
                        el.child(div().child(line)).children(status.reasons.iter().map(|reason| div().text_color(chrome.palette.text_muted).child(reason.clone())))
                    })
                    .when_some(failure, |el, failure| el.child(div().text_color(chrome.palette.text_muted).child(failure)))
                    .child(action_button("paper-numeric-layout-recheck", self.t("paper.numeric.layout.retry"), ActionKind::Ghost, chrome, cx).disabled(self.values.layout_busy).on_click(cx.listener(|this, _, _, cx| this.recheck_layout(cx))))
                    .child(action_button("paper-numeric-layout-analyze", self.t("paper.numeric.layout.analyze"), ActionKind::Primary, chrome, cx).disabled(self.values.layout_busy || !status.as_ref().is_some_and(|status| status.available)).on_click(cx.listener(move |this, _, _, cx| this.analyze_layout(analyze.clone(), cx))))
                    .when(has_layout, |el| el.child(action_button("paper-numeric-layout-reload", self.t("paper.numeric.layout.reload"), ActionKind::Ghost, chrome, cx).disabled(self.values.layout_busy).on_click(cx.listener(|this, _, _, cx| this.reload_layout(cx)))))
                    .when(self.values.layouts.is_empty() && !self.values.layout_busy && self.values.layout_error.is_none(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.layout.empty"))))
                    .when_some(saved, |el, saved| el.child(saved))
                    .when_some(pictures, |el, pictures| el.child(pictures))
                    .when_some(runtime, |el, runtime| el.child(runtime))
            })
            .into_any_element()
    }

    fn layout_saved_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        use pero_theme::{list_row, Chrome};
        let layout = self.values.layout_index.and_then(|index| self.values.layouts.get(index))?;
        let chrome = Chrome::from_app(cx);
        let label = if layout.created_at.is_empty() { self.t("paper.numeric.layout.saved").to_string() } else { layout.created_at.clone() };
        let page = (layout.page >= 1).then(|| layout.page.to_string());
        Some(list_row("paper-numeric-layout-saved", label, page.map(gpui::SharedString::from), None, false, None, chrome).cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
            let len = this.values.layouts.len();
            if len > 1 {
                this.values.layout_index = Some(this.values.layout_index.map(|index| (index + 1) % len).unwrap_or(0));
                this.close_layout_text_items();
            }
            cx.notify();
        })).into_any_element())
    }

    fn layout_pictures(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        use super::super::numeric_layout::PageLayout;
        use pero_theme::{list_row, Chrome, SPACE_8};
        let layout: &PageLayout = self.values.layout_index.and_then(|index| self.values.layouts.get(index))?;
        let pictures = layout.pictures.clone();
        let ocr_empty = layout.ocr_empty;
        let ocr_partial = layout.ocr_partial;
        let mut cards = Vec::new();
        for (index, picture) in pictures.into_iter().enumerate() {
            let title = if picture.label.is_empty() { self.t("paper.numeric.layout.picture").to_string() } else { picture.label };
            let title = format!("{title} {}", index + 1);
            let missing_caption = !picture.links.iter().any(|link| link.role == "caption");
            let mut places = if picture.places.is_empty() { vec![self.layout_muted(self.t("paper.numeric.layout.no_anchor").to_string(), cx)] } else { self.layout_place_rows(&picture.places, index * 8, cx) };
            for (link_index, link) in picture.links.iter().enumerate() {
                if link.resolved {
                    places.push(div().whitespace_normal().child(format!("{}: {}", self.layout_role(&link.role), link.text)).into_any_element());
                    if link.places.is_empty() {
                        places.push(self.layout_muted(self.t("paper.numeric.layout.no_anchor").to_string(), cx));
                    } else {
                        places.extend(self.layout_place_rows(&link.places, index * 8 + 1 + link_index, cx));
                    }
                } else {
                    let note = self.t("paper.numeric.layout.link_unresolved");
                    let line = if link.target.is_empty() { note.to_string() } else { format!("{note} ({})", link.target) };
                    places.push(self.layout_muted(line, cx));
                }
            }
            let chrome = Chrome::from_app(cx);
            cards.push(div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(list_row(("paper-numeric-layout-picture", index), title, None, None, false, None, chrome))
                .when(!picture.anchored, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.layout.unresolved"))))
                .when(missing_caption, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.layout.no_caption"))))
                .children(places));
        }
        let texts = self.layout_text_block(cx);
        let chrome = Chrome::from_app(cx);
        Some(div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.layout.unverified")))
            .when(ocr_empty, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.layout.ocr_empty"))))
            .when(ocr_partial, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.layout.ocr_partial"))))
            .when(cards.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.numeric.layout.no_pictures"))))
            .children(cards)
            .child(texts)
            .into_any_element())
    }

    fn layout_text_block(&self, cx: &mut Context<Self>) -> AnyElement {
        use pero_theme::{action_button, ActionKind, Chrome, SPACE_8};
        let texts = self.values.layout_index.and_then(|index| self.values.layouts.get(index)).map(|layout| layout.texts.clone()).unwrap_or_default();
        let count = texts.len();
        let open = self.values.layout_texts_open;
        let shown = self.values.layout_text_open.clone();
        let originals = self.values.layout_original_open.clone();
        let mut rows = Vec::new();
        if open && texts.is_empty() {
            rows.push(self.layout_muted(self.t("paper.numeric.layout.no_text").to_string(), cx));
        }
        if open {
            for (index, text) in texts.into_iter().enumerate() {
                let Some(index) = u16::try_from(index).ok() else { break };
                let title = if text.label.is_empty() { format!("{}", index as usize + 1) } else { format!("{} {}", text.label, index as usize + 1) };
                let mut body = Vec::new();
                if shown.contains(&index) {
                    if !text.text.is_empty() {
                        body.push(div().whitespace_normal().child(text.text).into_any_element());
                    }
                    if text.places.is_empty() {
                        body.push(self.layout_muted(self.t("paper.numeric.layout.no_anchor").to_string(), cx));
                    } else {
                        body.extend(self.layout_place_rows(&text.places, 1_000 + index as usize * 8, cx));
                    }
                    if !text.original.is_empty() {
                        let original = text.original;
                        let chrome = Chrome::from_app(cx);
                        body.push(action_button(("paper-layout-original", index as usize), self.t("paper.numeric.layout.original"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.toggle_layout_original(index, cx))).into_any_element());
                        if originals.contains(&index) {
                            body.push(div().whitespace_normal().child(original).into_any_element());
                        }
                    }
                }
                let chrome = Chrome::from_app(cx);
                rows.push(div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(action_button(("paper-layout-text", index as usize), title, ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.toggle_layout_text(index, cx)))).children(body).into_any_element());
            }
        }
        let chrome = Chrome::from_app(cx);
        let label = format!("{} ({count})", self.t("paper.numeric.layout.text"));
        div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(action_button("paper-layout-texts", label, ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.toggle_layout_texts(cx)))).children(rows).into_any_element()
    }

    fn toggle_layout_texts(&mut self, cx: &mut Context<Self>) {
        self.values.layout_texts_open = !self.values.layout_texts_open;
        cx.notify();
    }

    fn toggle_layout_text(&mut self, index: u16, cx: &mut Context<Self>) {
        toggle_mark(&mut self.values.layout_text_open, index);
        cx.notify();
    }

    fn toggle_layout_original(&mut self, index: u16, cx: &mut Context<Self>) {
        toggle_mark(&mut self.values.layout_original_open, index);
        cx.notify();
    }

    fn close_layout_text_items(&mut self) {
        self.values.layout_text_open.clear();
        self.values.layout_original_open.clear();
    }

    fn layout_place_rows(&self, places: &[super::super::numeric_layout::LayoutPlace], index: usize, cx: &mut Context<Self>) -> Vec<AnyElement> {
        use pero_theme::{action_button, ActionKind, Chrome};
        let mut rows = Vec::new();
        for (place_index, place) in places.iter().enumerate() {
            let chrome = Chrome::from_app(cx);
            let page = self.t("paper.evidence.page").replace("{n}", &place.page.to_string());
            if let Some(anchor) = place.anchor.clone() {
                rows.push(div().text_color(chrome.palette.text_muted).child(page).into_any_element());
                rows.push(action_button(("paper-layout-source", index * 8 + place_index), self.t("paper.numeric.layout.source"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.show_layout_source(anchor.clone(), cx))).into_any_element());
            } else {
                let note = if place.unresolved.is_empty() { self.t("paper.numeric.layout.no_anchor").to_string() } else { place.unresolved.clone() };
                rows.push(div().text_color(chrome.palette.text_muted).child(format!("{page} {note}")).into_any_element());
            }
        }
        rows
    }

    fn layout_muted(&self, text: String, cx: &mut Context<Self>) -> AnyElement {
        use pero_theme::Chrome;
        let chrome = Chrome::from_app(cx);
        div().text_color(chrome.palette.text_muted).child(text).into_any_element()
    }

    fn layout_role(&self, role: &str) -> String {
        match role {
            "caption" => self.t("paper.numeric.layout.caption").to_string(),
            "child" => self.t("paper.numeric.layout.child").to_string(),
            _ => role.to_string(),
        }
    }

    pub(super) fn show_layout_source(&mut self, anchor: super::super::numeric_layout::LayoutAnchor, cx: &mut Context<Self>) {
        use super::super::model::ReadingView;
        let changed = self.reading.as_ref().and_then(|reading| {
            if reading.tex_preview { return None; }
            let pdf = reading.pdf.as_ref()?;
            (pdf.id == anchor.document_id && pdf.file_digest == anchor.file_digest && pdf.pages.iter().any(|page| page.number == anchor.page)).then_some(reading.pdf_page != anchor.page || reading.view != Some(ReadingView::Pdf))
        });
        let Some(changed) = changed else { return; };
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = anchor.page;
            reading.view = Some(ReadingView::Pdf);
            reading.focus_span = None;
            reading.focus_regions.clear();
        }
        self.values.layout_mark = Some(anchor);
        if changed { self.touch_object(); }
        self.focus_generation = self.focus_generation.wrapping_add(1);
        self.remember_place();
        cx.notify();
    }

    fn toggle_layout(&mut self, annotation_id: String, cx: &mut Context<Self>) {
        if self.values.layout_open && self.values.layout_annotation == annotation_id {
            self.values.layout_open = false;
            self.stop_runtime();
            cx.notify();
            return;
        }
        let changed = self.values.layout_annotation != annotation_id;
        self.values.layout_open = true;
        self.values.layout_annotation = annotation_id.clone();
        if changed {
            self.values.layout_status = None;
            self.values.layouts.clear();
            self.values.layout_index = None;
            self.values.layout_error = None;
            self.values.layout_texts_open = false;
            self.close_layout_text_items();
            self.values.runtime = None;
            self.values.runtime_error = None;
        }
        self.stop_runtime();
        self.load_runtime(cx);
        self.load_layout(annotation_id, cx);
    }

    fn load_layout(&mut self, annotation_id: String, cx: &mut Context<Self>) {
        use super::super::model::numeric_path;
        use super::super::numeric_layout::{layout_status_path, parse_layout_status, parse_saved_layouts};
        let Some(path) = numeric_path(&annotation_id) else { return };
        self.values.layout_busy = true;
        self.values.layout_work = Some(LayoutWork::Status);
        self.values.layout_error = None;
        self.values.layout_ticket = self.values.layout_ticket.wrapping_add(1);
        let ticket = self.values.layout_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let status_bytes = apps.app_api("paper-agent", "GET", layout_status_path(), Vec::new()).map_err(|error| error.to_string())?;
                let status = parse_layout_status(&status_bytes).map_err(|key| key.to_string())?;
                let overview = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                let layouts = parse_saved_layouts(&overview).map_err(|key| key.to_string())?;
                Ok::<_, String>((status, layouts))
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.values.layout_ticket != ticket || this.values.layout_annotation != annotation_id {
                    return;
                }
                this.values.layout_busy = false;
                this.values.layout_work = None;
                match loaded {
                    Ok((status, layouts)) => {
                        this.values.layout_status = Some(status);
                        this.values.layout_index = layouts.len().checked_sub(1);
                        this.values.layouts = layouts;
                        this.close_layout_text_items();
                    }
                    Err(error) => this.values.layout_error = Some(this.layout_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn analyze_layout(&mut self, annotation_id: String, cx: &mut Context<Self>) {
        use super::super::numeric_layout::{layout_request, parse_page_layout};
        let Some(body) = layout_request(&annotation_id) else { return };
        self.values.layout_busy = true;
        self.values.layout_work = Some(LayoutWork::Analyze);
        self.values.layout_error = None;
        self.values.layout_ticket = self.values.layout_ticket.wrapping_add(1);
        let ticket = self.values.layout_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/numeric/layout", body).map_err(|error| error.to_string())?;
                parse_page_layout(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.values.layout_ticket != ticket || this.values.layout_annotation != annotation_id {
                    return;
                }
                this.values.layout_busy = false;
                this.values.layout_work = None;
                match loaded {
                    Ok(layout) => {
                        this.values.layouts.retain(|saved| saved.id != layout.id);
                        this.values.layouts.push(layout);
                        if this.values.layouts.len() > 16 {
                            let skip = this.values.layouts.len() - 16;
                            this.values.layouts.drain(0..skip);
                        }
                        this.values.layout_index = Some(this.values.layouts.len() - 1);
                        this.close_layout_text_items();
                    }
                    Err(error) => this.values.layout_error = Some(this.layout_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn recheck_layout(&mut self, cx: &mut Context<Self>) {
        use super::super::numeric_layout::{layout_status_path, parse_layout_status};
        if self.values.layout_busy || self.values.layout_annotation.is_empty() {
            return;
        }
        let annotation_id = self.values.layout_annotation.clone();
        self.values.layout_busy = true;
        self.values.layout_work = Some(LayoutWork::Status);
        self.values.layout_error = None;
        self.values.layout_status = None;
        self.values.layout_ticket = self.values.layout_ticket.wrapping_add(1);
        let ticket = self.values.layout_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", layout_status_path(), Vec::new()).map_err(|error| error.to_string())?;
                parse_layout_status(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.values.layout_ticket != ticket || this.values.layout_annotation != annotation_id {
                    return;
                }
                this.values.layout_busy = false;
                this.values.layout_work = None;
                match loaded {
                    Ok(status) => this.values.layout_status = Some(status),
                    Err(error) => this.values.layout_error = Some(this.layout_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn reload_layout(&mut self, cx: &mut Context<Self>) {
        use super::super::numeric_layout::{layout_record_path, parse_page_layout};
        if self.values.layout_busy {
            return;
        }
        let annotation_id = self.values.layout_annotation.clone();
        let Some(id) = self.values.layout_index.and_then(|index| self.values.layouts.get(index)).map(|layout| layout.id.clone()) else { return };
        let Some(path) = layout_record_path(&id) else { return };
        self.values.layout_busy = true;
        self.values.layout_work = Some(LayoutWork::Reload);
        self.values.layout_error = None;
        self.values.layout_ticket = self.values.layout_ticket.wrapping_add(1);
        let ticket = self.values.layout_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_page_layout(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.values.layout_ticket != ticket || this.values.layout_annotation != annotation_id {
                    return;
                }
                this.values.layout_busy = false;
                this.values.layout_work = None;
                match loaded {
                    Ok(layout) => {
                        if let Some(index) = this.values.layouts.iter().position(|saved| saved.id == layout.id) {
                            this.values.layouts[index] = layout;
                            this.values.layout_index = Some(index);
                        }
                    }
                    Err(error) => this.values.layout_error = Some(this.layout_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn numeric_observation(&self, snapshot: &NumericSnapshot, cx: &mut Context<Self>) -> AnyElement {
        use pero_theme::{list_row, Chrome, SPACE_8};
        let items = &snapshot.extractions;
        let selected = self.values.extraction_index.filter(|index| *index < items.len()).unwrap_or(items.len().saturating_sub(1));
        let mut rows = Vec::new();
        if items.len() > 1 {
            rows.push(div().text_color(Chrome::from_app(cx).palette.text_muted).child(self.t("paper.numeric.inspect").to_string()).into_any_element());
            for (index, item) in items.iter().enumerate() {
                let title = if item.status.is_empty() { format!("{}", index + 1) } else { format!("{}: {}", index + 1, item.status) };
                let chrome = Chrome::from_app(cx);
                rows.push(list_row(("paper-numeric-extraction", index), title, None, None, index == selected, None, chrome).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                    if this.values.extraction_index == Some(index) { return; }
                    this.values.extraction_index = Some(index);
                    this.touch_numeric();
                    this.load_extraction_crop(cx);
                    cx.notify();
                })).into_any_element());
            }
        }
        if let Some(crop) = self.extraction_crop(cx) {
            rows.push(crop);
        }
        if let Some(item) = items.get(selected) {
            rows.extend(self.extraction_lines(item, cx));
        }
        let chrome = Chrome::from_app(cx);
        div().flex().flex_col().gap(chrome.geo(SPACE_8)).children(rows).into_any_element()
    }

    fn extraction_lines(&self, item: &super::super::model::NumericExtraction, cx: &mut Context<Self>) -> Vec<AnyElement> {
        use super::super::model::numeric_classification_key;
        let mut rows = Vec::new();
        let class = numeric_classification_key(&item.classification).map(|key| self.t(key).to_string());
        let line = match (class, item.status.is_empty()) {
            (Some(class), false) => format!("{class}: {}", item.status),
            (Some(class), true) => class,
            (None, false) => item.status.clone(),
            (None, true) => String::new(),
        };
        if !line.is_empty() {
            rows.push(self.runtime_muted(line, cx));
        }
        if item.classification == "image_based" || item.classification == "mixed" {
            rows.push(self.runtime_muted(self.t("paper.numeric.scanned").to_string(), cx));
        }
        if !item.region_text.is_empty() {
            rows.push(self.runtime_muted(self.t("paper.numeric.region").to_string(), cx));
            rows.push(div().whitespace_normal().child(item.region_text.clone()).into_any_element());
        }
        if !item.ocr_status.is_empty() {
            rows.push(self.runtime_muted(format!("{}: {}", self.t("paper.numeric.ocr_method"), item.ocr_status), cx));
        }
        if !item.ocr_text.is_empty() {
            rows.push(self.runtime_muted(self.t("paper.numeric.ocr").to_string(), cx));
            rows.push(div().whitespace_normal().child(item.ocr_text.clone()).into_any_element());
        }
        if !item.page_text.is_empty() {
            rows.push(self.runtime_muted(self.t("paper.numeric.page").to_string(), cx));
            rows.push(div().whitespace_normal().text_color(Chrome::from_app(cx).palette.text_muted).child(item.page_text.clone()).into_any_element());
        }
        rows
    }

    pub(super) fn numeric_reference_rows(&self, references: &[NumericReference], busy: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        references.iter().enumerate().map(|(index, item)| {
            let id = item.id.clone();
            let report = (!id.is_empty()).then(|| {
                let chrome = Chrome::from_app(cx);
                action_button(("paper-numeric-reference", index), self.t("paper.numeric.report"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.load_numeric_report(id.clone(), true, cx))).into_any_element()
            });
            let chrome = Chrome::from_app(cx);
            div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(self.numeric_row(&item.value, chrome)).when_some(report, |el, report| el.child(report)).into_any_element()
        }).collect()
    }

    fn layout_error(&self, error: String) -> String {
        let translated = self.t(&error);
        if translated == "[missing translation]" { error } else { translated.to_string() }
    }
}
