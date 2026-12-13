//! Saved report and study reading.
use super::super::matrix_correction::{discussed_context, intent_path, matrix_correction, parse_observed_passages, retrieval_gaps, DiscussedContext, ObservedPassage};
use super::super::matrix_grid::reading_matrix;
use super::super::model::{annotation_image_path, evidence_request, follow_up_message, follow_up_selection, matrix_add_request, parse_evidence_place, EvidencePlace, EvidenceContext, parse_matrix, parse_png, parse_report, parse_report_export, parse_report_matrix_state, parse_study, report_export_path, report_matrix_path, report_path, study_continuation, study_path, CompareDraft, ReportCellStatus, ReportMatrix, ReportMatrixState, ReportRevision, ReportView, ReportExperiment, ExperimentStatus, StudyFinding, StudyView};
use gpui_kit::component::{Disableable, Sizable};
use super::{PaperWorkspace, RecordKind};
use gpui_kit::{component::input::InputState, prelude::*, *};
use pero_theme::{ActionKind, Chrome, READER_MAX_WIDTH, SPACE_8, SPACE_12, SPACE_16, SPACE_24, TYPE_BODY, TYPE_CAPTION, TYPE_HEADING, action_button, empty_state, feedback, feedback_actions, list_row, list_surface, segmented_option, segmented_track};

pub(super) struct MatrixDesk {
    pub cells: Vec<super::super::model::MatrixCell>,
    pub error: Option<String>,
    pub loaded: bool,
    busy: bool,
    pub adding: bool,
    pub pending: Option<String>,
    pub column: Entity<InputState>,
    figures: Vec<(String, Vec<u8>)>,
    figure_generation: u64,
}

impl MatrixDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        Self { cells: Vec::new(), error: None, loaded: false, busy: false, adding: false, pending: None, column: cx.new(|cx| InputState::new(window, cx)), figures: Vec::new(), figure_generation: 0 }
    }
}

#[derive(Clone)]
pub(super) struct OpenRecord {
    pub title: String,
    pub generation: u64,
    pub error: Option<String>,
    pub report: Option<ReportView>,
    pub study: Option<StudyView>,
    pub question: Option<super::super::model::ResearchQuestion>,
    pub export_note: Option<String>,
    pub corrected: Option<ReportMatrix>,
    pub revisions: Vec<ReportRevision>,
    matrix_write_generation: u64,
    pub edit: Option<ReportCellEdit>,
    pub passages: Vec<ObservedPassage>,
    pub finding: Option<usize>,
    pub gaps: Vec<String>,
    pub discussed: Option<DiscussedContext>,
    pub open_details: Vec<String>,
    pub answers: Vec<SavedAnswer>,
    pub answers_pending: bool,
    pub answers_error: Option<String>,
    pub answer_findings: Vec<(String, usize)>,
    pub edit_report: Option<String>,
}

impl OpenRecord {
    fn primary_report(&self) -> Option<&ReportView> {
        main_or_study_report(self.report.as_ref(), self.study.as_ref())
    }

    fn apply_matrix_read(&mut self, id: &str, write_generation: u64, state: ReportMatrixState) {
        if self.matrix_write_generation == write_generation && self.primary_report().is_some_and(|report| report.id == id) {
            self.corrected = state.matrix;
            self.revisions = state.revisions;
        }
    }

    fn apply_matrix_write(&mut self, id: &str, state: ReportMatrixState) -> bool {
        if self.primary_report().is_some_and(|report| report.id == id) {
            self.matrix_write_generation += 1;
            self.corrected = state.matrix;
            self.revisions = state.revisions;
        } else if let Some(answer) = self.answers.iter_mut().find(|answer| answer.report.id == id) {
            answer.report.matrix = state.matrix;
            answer.revisions = state.revisions;
        } else {
            return false;
        }
        self.edit = None;
        self.edit_report = None;
        true
    }
}

fn main_or_study_report<'a>(report: Option<&'a ReportView>, study: Option<&'a StudyView>) -> Option<&'a ReportView> {
    report.or_else(|| study.and_then(|study| study.report.as_ref()))
}

#[derive(Clone)]
pub(super) struct SavedAnswer {
    pub report: ReportView,
    pub revisions: Vec<ReportRevision>,
}

#[derive(Clone)]
pub(super) struct ReportCellEdit {
    paper_id: String,
    column_id: String,
    status: ReportCellStatus,
    passages: [String; 2],
}

impl PaperWorkspace {
    pub(super) fn results_body(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("paper-results")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(self.matrix_body(cx))
            .child(self.result_browser(cx))
            .into_any_element()
    }

    pub(super) fn add_to_matrix(&mut self, annotation_id: String, cx: &mut Context<Self>) {
        if self.matrix.adding { return; }
        let column = self.matrix.column.read(cx).value().trim().to_string();
        if column.is_empty() { return; }
        let Some(body) = matrix_add_request(&annotation_id, &column) else {
            self.matrix.error = Some(self.t("paper.matrix.column_invalid").to_string());
            cx.notify();
            return;
        };
        self.matrix.adding = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move { apps.app_api("paper-agent", "POST", "/api/matrix", body).map_err(|error| error.to_string()) }).await;
            let _ = this.update(cx, |this, cx| {
                this.matrix.adding = false;
                match saved {
                    Ok(_) => { this.page_image.notes_open = false; this.records_open = true; this.matrix_open = true; this.matrix.pending = None; this.matrix.loaded = false; this.matrix.error = None; this.load_matrix(cx); }
                    Err(error) => this.matrix.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn load_matrix(&mut self, cx: &mut Context<Self>) {
        if self.matrix.busy { return; }
        self.matrix.busy = true;
        self.matrix.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", "/api/matrix", Vec::new()).map_err(|error| error.to_string())?;
                parse_matrix(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.matrix.busy = false;
                this.matrix.loaded = true;
                match loaded {
                    Ok(cells) => {
                        let figures: Vec<String> = cells.iter().filter(|cell| cell.kind == "figure").map(|cell| cell.annotation_id.clone()).filter(|id| annotation_image_path(id).is_some()).collect();
                        this.matrix.figures.retain(|(id, _)| figures.iter().any(|kept| kept == id));
                        let missing: Vec<String> = figures.iter().filter(|id| !this.matrix.figures.iter().any(|(saved, _)| saved == *id)).cloned().collect();
                        this.matrix.cells = cells;
                        this.matrix.error = None;
                        this.matrix.figure_generation += 1;
                        let generation = this.matrix.figure_generation;
                        for id in missing { this.load_figure(id, generation, cx); }
                    }
                    Err(error) => this.matrix.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_figure(&mut self, id: String, generation: u64, cx: &mut Context<Self>) {
        let Some(path) = annotation_image_path(&id) else { return; };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_png(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.matrix.figure_generation != generation { return; }
                if let Ok(png) = loaded {
                    if !this.matrix.figures.iter().any(|(saved, _)| saved == &id) { this.matrix.figures.push((id, png)); }
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn matrix_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let grid = reading_matrix(&self.matrix.cells);
        let table = (!grid.columns.is_empty()).then(|| self.matrix_table(&grid, cx));
        let chrome = Chrome::from_app(cx);
        div()
            .id("paper-matrix")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .max_h(px(360.))
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .child(list_row("paper-matrix-title", self.t("paper.matrix"), None, None, false, None, chrome))
            .when(self.matrix.busy && self.matrix.cells.is_empty(), |el| el.child(self.t("paper.loading")))
            .when_some(self.matrix.error.clone(), |el, error| el.child(feedback("paper-matrix-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)))
            .when(self.matrix.loaded && self.matrix.cells.is_empty() && self.matrix.error.is_none(), |el| el.child(empty_state(self.t("paper.matrix.empty"), None, chrome)))
            .when_some(table, |el, table| el.child(table))
            .into_any_element()
    }

    fn matrix_table(&self, grid: &super::super::matrix_grid::ReadingMatrix, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let heading = |label: String| {
            div()
                .w(px(220.))
                .flex_shrink_0()
                .px(chrome.geo(SPACE_8))
                .py(chrome.geo(SPACE_8))
                .text_size(chrome.text(TYPE_CAPTION))
                .text_color(chrome.palette.text_muted)
                .child(label)
        };
        div()
            .id("paper-matrix-table")
            .flex()
            .flex_col()
            .min_w_0()
            .overflow_x_scroll()
            .border(px(0.5))
            .border_color(chrome.palette.border)
            .rounded(chrome.geo(SPACE_8))
            .child(
                div()
                    .flex()
                    .border_b(px(0.5))
                    .border_color(chrome.palette.border)
                    .child(heading(self.t("paper.matrix.papers").to_string()))
                    .children(grid.columns.iter().cloned().map(heading)),
            )
            .children(grid.papers.iter().enumerate().map(|(row, paper_id)| {
                let title = self.library.papers.iter().find(|paper| paper.id == *paper_id).map(|paper| paper.title.clone()).filter(|title| !title.is_empty()).unwrap_or_else(|| paper_id.clone());
                div()
                    .flex()
                    .items_start()
                    .border_b(px(0.5))
                    .border_color(chrome.palette.border)
                    .child(
                        div()
                            .w(px(220.))
                            .flex_shrink_0()
                            .px(chrome.geo(SPACE_8))
                            .py(chrome.geo(SPACE_8))
                            .whitespace_normal()
                            .child(title),
                    )
                    .children(grid.slots[row].iter().map(|slot| {
                        div().w(px(220.)).flex_shrink_0().flex().flex_col().gap(chrome.geo(SPACE_8)).px(chrome.geo(SPACE_8)).py(chrome.geo(SPACE_8)).children(slot.iter().map(|index| {
                            let cell = &self.matrix.cells[*index];
                            let paper_id = cell.paper_id.clone();
                            let page = cell.page;
                            let annotation = cell.annotation_id.clone();
                            let image = self.matrix.figures.iter().find(|(id, _)| !id.is_empty() && id == &cell.annotation_id).map(|(_, bytes)| bytes.clone());
                            div()
                                .flex()
                                .flex_col()
                                .gap(chrome.geo(SPACE_8))
                                .when(!cell.quote.is_empty(), |el| el.child(div().whitespace_normal().child(cell.quote.clone())))
                                .when(!cell.note.is_empty(), |el| el.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(cell.note.clone())))
                                .when_some(image, |el, bytes| el.child(img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes))).max_w_full().max_h(px(160.)).object_fit(gpui_kit::ObjectFit::Contain)))
                                .child(
                                    action_button(
                                        SharedString::from(format!("paper-matrix-open-{index}")),
                                        self.t("paper.texfile.page").replace("{n}", &page.to_string()),
                                        ActionKind::Ghost,
                                        chrome,
                                        cx,
                                    )
                                    .self_start()
                                    .on_click(cx.listener(move |this, _, _, cx| this.open_matrix_cell(paper_id.clone(), page, annotation.clone(), cx))),
                                )
                        }))
                    }))
            }))
            .into_any_element()
    }

    pub(super) fn open_report(&mut self, id: String, title: String, cx: &mut Context<Self>) {
        self.open_record(RecordKind::Report, id, title, cx);
    }

    pub(super) fn open_study(&mut self, id: String, title: String, cx: &mut Context<Self>) {
        self.open_record(RecordKind::Study, id, title, cx);
    }

    fn open_record(&mut self, kind: RecordKind, id: String, title: String, cx: &mut Context<Self>) {
        let Some(path) = (match kind {
            RecordKind::Report => report_path(&id),
            RecordKind::Study => study_path(&id),
            RecordKind::Keep => None,
        }) else {
            return;
        };
        self.reading = None; self.touch_object();
        self.record_generation += 1;
        let generation = self.record_generation;
        self.matrix_busy = false;
        self.matrix_note = None;
        self.record = Some(OpenRecord { title, generation, error: None, report: None, study: None, question: None, export_note: None, corrected: None, revisions: Vec::new(), matrix_write_generation: 0, edit: None, passages: Vec::new(), finding: None, gaps: Vec::new(), discussed: None, open_details: Vec::new(), answers: Vec::new(), answers_pending: false, answers_error: None, answer_findings: Vec::new(), edit_report: None });
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    match kind {
                        RecordKind::Report => parse_report(&bytes).map(|report| (Some(report), None)),
                        RecordKind::Study => parse_study(&bytes).map(|study| (None, Some(study))),
                        RecordKind::Keep => Err("Invalid research record".into()),
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let mut matrix_id = None;
                let mut intent_id = None;
                let mut answer_ids = None;
                {
                    let Some(record) = this.record.as_mut() else { return };
                    if record.generation != generation { return; }
                    match loaded {
                        Ok((report, study)) => {
                            let primary = main_or_study_report(report.as_ref(), study.as_ref());
                            matrix_id = primary.filter(|report| report.matrix.is_some()).map(|report| report.id.clone());
                            intent_id = primary.map(|report| report.intent_id.clone()).filter(|id| intent_path(id).is_some());
                            answer_ids = report.as_ref().map(|report| (report.intent_id.clone(), report.id.clone()));
                            record.report = report;
                            record.study = study;
                            record.error = None;
                        }
                        Err(error) => record.error = Some(error),
                    }
                }
                if let Some(id) = matrix_id { this.load_report_matrix(id, generation, cx); }
                if let Some(id) = intent_id { this.load_report_passages(id, generation, cx); }
                if let Some((intent, id)) = answer_ids { this.load_answers(intent, id, generation, cx); }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn record_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some((error, study, report, question)) = self
            .record
            .as_ref()
            .map(|record| (record.error.clone(), record.study.clone(), record.report.clone(), record.question.clone()))
        else {
            return div().into_any_element();
        };
        let question_page = question.as_ref().map(|question| self.question_page(question, cx));
        let study_page = study.clone().map(|study| self.study_page(study, cx));
        let report_page = report.clone().map(|report| self.report_page(report, cx));
        let chrome = Chrome::from_app(cx);
        let body = if let Some(error) = error {
            feedback("paper-record-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)
                .child(feedback_actions(
                    [action_button("paper-record-back", self.t("paper.back"), ActionKind::Primary, chrome, cx)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.record = None;
                            cx.notify();
                        }))
                        .into_any_element()],
                    chrome,
                ))
                .into_any_element()
        } else if let Some(page) = study_page {
            page
        } else if let Some(page) = question_page {
            page
        } else if let Some(page) = report_page {
            page
        } else {
            div().text_color(chrome.palette.text_muted).child(self.t("paper.loading")).into_any_element()
        };
        div()
            .id("paper-record")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .justify_center()
            .bg(chrome.palette.surface)
            .child(
                div()
                    .w_full()
                    .max_w(chrome.geo(READER_MAX_WIDTH))
                    .px(chrome.geo(SPACE_24))
                    .py(chrome.geo(SPACE_16))
                    .text_size(chrome.text(TYPE_BODY))
                    .child(body),
            )
            .into_any_element()
    }

    pub(super) fn open_question(&mut self, question: super::super::model::ResearchQuestion, cx: &mut Context<Self>) {
        self.reading = None; self.touch_object();
        self.record_generation += 1;
        self.matrix_busy = false;
        self.matrix_note = None;
        let title = question.question.clone();
        let intent_id = question.id.clone();
        self.record = Some(OpenRecord { title, generation: self.record_generation, error: None, report: None, study: None, question: Some(question), export_note: None, corrected: None, revisions: Vec::new(), matrix_write_generation: 0, edit: None, passages: Vec::new(), finding: None, gaps: Vec::new(), discussed: None, open_details: Vec::new(), answers: Vec::new(), answers_pending: false, answers_error: None, answer_findings: Vec::new(), edit_report: None });
        self.load_report_passages(intent_id, self.record_generation, cx);
        cx.notify();
    }

    fn question_page(&self, question: &super::super::model::ResearchQuestion, cx: &mut Context<Self>) -> AnyElement {
        let papers: Vec<_> = question.paper_ids.iter().filter_map(|id| self.library.papers.iter().find(|paper| &paper.id == id).cloned()).collect();
        let rows: Vec<AnyElement> = papers.iter().enumerate().map(|(index, paper)| self.question_paper(index, &paper.id, &paper.title, cx)).collect();
        let discussed = self.discussed_button(cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_16))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(question.question.clone()))
            .child(action_button("paper-question-resume", self.t("paper.question.resume"), ActionKind::Primary, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.resume_question(cx))))
            .when_some(discussed, |el, discussed| el.child(discussed))
            .when(rows.is_empty(), |el| el.child(empty_state(self.t("paper.question.empty"), None, chrome)))
            .when(!rows.is_empty(), |el| el.child(list_surface(chrome).children(rows)))
            .into_any_element()
    }

    fn resume_question(&mut self, cx: &mut Context<Self>) {
        let Some(question) = self.record.as_ref().and_then(|record| record.question.clone()) else { return };
        let titles = question.paper_ids.iter().filter_map(|id| self.library.papers.iter().find(|paper| &paper.id == id).map(|paper| paper.title.clone())).collect::<Vec<_>>();
        cx.emit(CompareDraft::library(follow_up_message(&question.question, &titles), self.object_revision.max(1), Some(follow_up_selection(&question))));
    }

    fn question_paper(&self, index: usize, id: &str, title: &str, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let id = id.to_string();
        list_row(("paper-question-paper", index), title.to_string(), None, None, false, None, chrome)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                let kept = this.record.clone();
                this.open_saved_paper(id.clone(), cx);
                if let Some(record) = kept {
                    this.record = Some(record);
                }
            }))
            .into_any_element()
    }

    fn study_page(&self, study: StudyView, cx: &mut Context<Self>) -> AnyElement {
        let intent_id = study.intent_id.clone();
        let findings: Vec<AnyElement> = study.findings.iter().enumerate().map(|(index, finding)| self.finding_block(index, finding, &intent_id, cx)).collect();
        let nested = study.report.clone().map(|report| self.report_page(report, cx));
        let progress = format!("{} {} / {} {}", self.t("paper.notes.record"), study.budget.used, study.budget.limit, self.t("paper.study.steps"));
        let steps: Vec<String> = study.steps.iter().enumerate().map(|(index, step)| {
            let page = step.page.map(|page| self.t("paper.evidence.page").replace("{n}", &page.to_string()));
            format!("{}. {}", index + 1, super::super::model::study_step_line(self.t(step.action.key()), page.as_deref(), &step.query))
        }).collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_16))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(study.question.clone()))
            .child(action_button("paper-study-continue", self.t("paper.study.continue"), ActionKind::Primary, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.continue_study(cx))))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(progress))
            .when(!steps.is_empty(), |el| el.child(div().flex().flex_col().gap(chrome.geo(SPACE_8)).children(steps.into_iter().map(|line| div().whitespace_normal().child(line)))))
            .when(!findings.is_empty(), |el| el.child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.study.findings"))).children(findings))
            .when(!study.gaps.is_empty(), |el| el.child(self.text_block(self.t("paper.study.gaps"), &study.gaps.join("\n"), chrome)))
            .when_some(nested, |el, report| el.child(report))
            .into_any_element()
    }

    pub(super) fn experiment_block(&self, index: usize, experiment: &ReportExperiment, intent_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let cites = self.citation_bar(index, &experiment.paper_ids, &experiment.quotes, intent_id, cx);
        let commands = (!experiment.commands.is_empty()).then(|| self.experiment_detail(index * 16, format!("experiment-{index}-commands"), self.t("paper.report.commands").to_string(), experiment.commands.join("\n"), cx));
        let files: Vec<AnyElement> = experiment.files.iter().enumerate().map(|(file_index, file)| self.experiment_detail(index * 16 + 1 + file_index, format!("experiment-{index}-file-{file_index}"), file.path.clone(), file.content.clone(), cx)).collect();
        let chrome = Chrome::from_app(cx);
        let status = self.t(match experiment.status {
            ExperimentStatus::Passed => "paper.report.passed",
            ExperimentStatus::Failed => "paper.report.failed",
            ExperimentStatus::Blocked => "paper.report.blocked",
            ExperimentStatus::NotRun => "paper.report.not_run",
        });
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(SharedString::from(format!("paper-experiment-{index}")), experiment.title.clone(), Some(SharedString::from(status)), None, false, None, chrome))
            .when(!experiment.expected.is_empty(), |el| el.child(div().whitespace_normal().child(format!("{}: {}", self.t("paper.report.expected"), experiment.expected))))
            .when(!experiment.observed.is_empty(), |el| el.child(div().whitespace_normal().child(format!("{}: {}", self.t("paper.report.observed"), experiment.observed))))
            .when(!experiment.limitations.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(experiment.limitations.clone())))
            .when_some(cites, |el, cites| el.child(cites))
            .when_some(commands, |el, commands| el.child(commands))
            .children(files)
            .children(experiment.quotes.iter().filter(|citation| !citation.quote.is_empty()).enumerate().map(|(quote_index, citation)| {
                let cited = citation.paper_id.clone();
                let text = citation.quote.clone();
                let intent = intent_id.to_string();
                let passage = citation.passage_id.clone();
                div()
                    .id(SharedString::from(format!("paper-experiment-quote-{index}-{quote_index}")))
                    .pl(chrome.geo(SPACE_12))
                    .border_l_1()
                    .border_color(chrome.palette.border)
                    .text_color(chrome.palette.text_muted)
                    .whitespace_normal()
                    .child(citation.quote.clone())
                    .when(!cited.is_empty(), |el| el.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_cited_paper(cited.clone(), text.clone(), intent.clone(), passage.clone(), cx))))
            }))
            .into_any_element()
    }

    fn finding_block(&self, index: usize, finding: &StudyFinding, intent_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().child(finding.text.clone()))
            .children(finding.quotes.iter().filter(|citation| !citation.quote.is_empty()).enumerate().map(|(quote_index, citation)| {
                let cited = citation.paper_id.clone();
                let text = citation.quote.clone();
                let intent = intent_id.to_string();
                let passage = citation.passage_id.clone();
                div()
                    .id(SharedString::from(format!("paper-study-quote-{index}-{quote_index}")))
                    .pl(chrome.geo(SPACE_12))
                    .border_l_1()
                    .border_color(chrome.palette.border)
                    .text_color(chrome.palette.text_muted)
                    .whitespace_normal()
                    .child(citation.quote.clone())
                    .when(!cited.is_empty(), |el| el.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_cited_paper(cited.clone(), text.clone(), intent.clone(), passage.clone(), cx))))
            }))
            .into_any_element()
    }

    fn continue_question(&mut self, cx: &mut Context<Self>) {
        let intent_id = self.record.as_ref().and_then(|record| record.report.as_ref()).map(|report| report.intent_id.clone());
        let Some(question) = intent_id.and_then(|id| self.library.questions.iter().find(|question| question.id == id).cloned()) else { return };
        let titles = question.paper_ids.iter().filter_map(|id| self.library.papers.iter().find(|paper| &paper.id == id).map(|paper| paper.title.clone())).collect::<Vec<_>>();
        cx.emit(CompareDraft::library(follow_up_message(&question.question, &titles), self.object_revision.max(1), Some(follow_up_selection(&question))));
    }

    fn continue_study(&mut self, cx: &mut Context<Self>) {
        let Some(study) = self.record.as_ref().and_then(|record| record.study.clone()) else { return };
        let titles = study.paper_ids.iter().filter_map(|id| self.library.papers.iter().find(|paper| &paper.id == id).map(|paper| paper.title.clone())).collect::<Vec<_>>();
        cx.emit(CompareDraft::library(follow_up_message(&study.question, &titles), self.object_revision.max(1), Some(study_continuation(&study))));
    }

    fn report_page(&self, report: ReportView, cx: &mut Context<Self>) -> AnyElement {
        let markdown = report.id.clone();
        let json = report.id.clone();
        let note = self.record.as_ref().and_then(|record| record.export_note.clone());
        let revisions = self.record.as_ref().map(|record| record.revisions.clone()).unwrap_or_default();
        let report_id = report.id.clone();
        let intent_id = report.intent_id.clone();
        let matrix = self.record.as_ref().and_then(|record| record.corrected.clone()).or_else(|| report.matrix.clone()).map(|matrix| self.report_matrix(&report_id, &intent_id, &matrix, &revisions, 0, cx));
        let chosen = super::super::report_text::visible_section(report.pages, report.sections.len(), self.record.as_ref().and_then(|record| record.finding));
        let headings: Vec<String> = report.sections.iter().map(|section| section.heading.clone()).collect();
        let filter = (report.pages && report.sections.len() > 1).then(|| self.finding_filter(&headings, chosen, cx));
        let sections: Vec<AnyElement> = report.sections.iter().enumerate().filter(|(index, _)| chosen.is_none_or(|kept| kept == *index)).map(|(index, section)| self.section_block(index, section.heading.clone(), section.content.clone(), &section.quotes, &section.paper_ids, &intent_id, cx)).collect();
        let experiments: Vec<AnyElement> = report.experiments.iter().enumerate().map(|(index, experiment)| self.experiment_block(index, experiment, &intent_id, cx)).collect();
        let limitations = (!report.limitations.is_empty()).then(|| self.section_block(report.sections.len(), self.t("paper.report.limitations").to_string(), report.limitations.clone(), &[], &[], "", cx));
        let gaps = self.record.as_ref().filter(|record| record.study.is_none()).map(|record| record.gaps.clone()).unwrap_or_default();
        let discussed = self.record.as_ref().filter(|record| record.question.is_none()).and_then(|_| self.discussed_button(cx));
        let saved_question = self.record.as_ref().filter(|record| record.study.is_none()).and_then(|_| self.library.questions.iter().find(|question| question.id == report.intent_id).cloned());
        let answers = self.sibling_answers(cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_16))
            .when_some(saved_question, |el, question| el.child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(question.question)).child(action_button("paper-report-continue", self.t("paper.question.continue"), ActionKind::Primary, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.continue_question(cx)))))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(report.title.clone()))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.report.unverified")))
            .when_some(discussed, |el, discussed| el.child(discussed))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .child(action_button("paper-report-markdown", self.t("paper.report.markdown"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.export_report(markdown.clone(), "markdown", cx))))
                    .child(action_button("paper-report-json", self.t("paper.report.json"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.export_report(json.clone(), "json", cx)))),
            )
            .when_some(note, |el, note| el.child(div().text_color(chrome.palette.text_muted).child(note)))
            .when_some(self.matrix_note.clone(), |el, note| el.child(div().text_color(chrome.palette.text_muted).child(note)))
            .when_some(matrix, |el, matrix| el.child(matrix))
            .when_some(filter, |el, filter| el.child(filter))
            .children(sections)
            .when(!experiments.is_empty(), |el| el.child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.report.experiments"))).children(experiments))
            .when_some(limitations, |el, limitations| el.child(limitations))
            .when(!gaps.is_empty(), |el| el.child(self.text_block(self.t("paper.study.gaps"), &gaps.join("\n"), chrome)))
            .when(report.sections.is_empty() && report.matrix.is_none() && report.experiments.is_empty(), |el| el.child(empty_state(self.t("paper.report.empty"), None, chrome)))
            .children(answers)
            .into_any_element()
    }

    fn load_report_passages(&mut self, intent_id: String, generation: u64, cx: &mut Context<Self>) {
        let Some(path) = intent_path(&intent_id) else { return; };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                Ok::<_, String>((parse_observed_passages(&bytes), retrieval_gaps(&bytes), discussed_context(&bytes)))
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(record) = this.record.as_mut() else { return };
                if record.generation != generation { return; }
                if let Ok((passages, gaps, discussed)) = loaded {
                    record.passages = passages;
                    record.gaps = gaps;
                    record.discussed = discussed;
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_report_matrix(&mut self, id: String, generation: u64, cx: &mut Context<Self>) {
        let Some(path) = report_matrix_path(&id) else { return; };
        let Some(write_generation) = self.record.as_ref().map(|record| record.matrix_write_generation) else { return; };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_report_matrix_state(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(record) = this.record.as_mut() else { return };
                if record.generation != generation { return; }
                if let Ok(state) = loaded {
                    record.apply_matrix_read(&id, write_generation, state);
                }
                cx.notify();
            });
        }).detach();
    }

    fn edit_report_cell(&mut self, report_id: String, paper_id: String, column_id: String, value: String, quotes: Vec<String>, passages: Vec<String>, status: ReportCellStatus, window: &mut Window, cx: &mut Context<Self>) {
        let first = quotes.first().cloned().unwrap_or_default();
        let second = quotes.get(1).cloned().unwrap_or_default();
        self.matrix_value.update(cx, |state, cx| state.set_value(value, window, cx));
        self.matrix_quote.update(cx, |state, cx| state.set_value(first, window, cx));
        self.matrix_quote_next.update(cx, |state, cx| state.set_value(second, window, cx));
        self.matrix_reason.update(cx, |state, cx| state.set_value(String::new(), window, cx));
        let mut chosen = [String::new(), String::new()];
        for (index, id) in passages.into_iter().take(2).enumerate() { chosen[index] = id; }
        if let Some(record) = self.record.as_mut() {
            record.edit_report = Some(report_id);
            record.edit = Some(ReportCellEdit { paper_id, column_id, status, passages: chosen });
        }
        self.matrix_note = None;
        cx.notify();
    }

    fn set_report_status(&mut self, status: ReportCellStatus, cx: &mut Context<Self>) {
        if let Some(edit) = self.record.as_mut().and_then(|record| record.edit.as_mut()) {
            edit.status = status;
        }
        cx.notify();
    }

    fn save_report_cell(&mut self, report_id: String, kept: Vec<String>, kept_passages: Vec<String>, cx: &mut Context<Self>) {
        if self.matrix_busy { return; }
        let Some(edit) = self.record.as_ref().and_then(|record| record.edit.clone()) else { return; };
        let reason = self.matrix_reason.read(cx).value().to_string();
        let value = self.matrix_value.read(cx).value().to_string();
        let first = self.matrix_quote.read(cx).value().to_string();
        let second = self.matrix_quote_next.read(cx).value().to_string();
        if reason.chars().count() > 2000 {
            self.matrix_note = Some(self.t("paper.report.reason_long").to_string());
            cx.notify();
            return;
        }
        if first.chars().count() > 4000 || second.chars().count() > 4000 {
            self.matrix_note = Some(self.t("paper.report.quote_invalid").to_string());
            cx.notify();
            return;
        }
        let mut quotes = vec![first, second];
        let mut passages = edit.passages.to_vec();
        if kept.len() > 2 {
            quotes.extend(kept.into_iter().skip(2));
            passages.extend(kept_passages.into_iter().skip(2));
        }
        let Some(body) = matrix_correction(&edit.paper_id, &edit.column_id, &value, &quotes, &passages, edit.status, &reason) else {
            self.matrix_note = Some(self.t("paper.report.value_invalid").to_string());
            cx.notify();
            return;
        };
        self.submit_matrix_correction(report_id, body, cx);
    }

    pub(super) fn open_cited_paper(&mut self, id: String, quote: String, intent_id: String, passage_id: String, cx: &mut Context<Self>) {
        let record = self.record.clone();
        self.open_saved_paper(id.clone(), cx);
        self.record = record;
        if let Some(reading) = self.reading.as_mut() {
            reading.focus_quote = (!quote.trim().is_empty()).then_some(quote.clone());
        }
        let Some(body) = evidence_request(&intent_id, &id, &quote, &passage_id) else { return };
        let generation = self.reading.as_ref().map(|reading| reading.generation).unwrap_or(0);
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let located = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/evidence", body).map_err(|error| error.to_string())?;
                parse_evidence_place(&bytes).ok_or_else(|| "Invalid evidence".to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == id);
                if !current { return; }
                let located = located.ok();
                let note = located.as_ref().map(|located| located.context.clone());
                match located.map(|located| located.place) {
                    Some(EvidencePlace::One(focus)) => {
                        if let Some(reading) = this.reading.as_mut() {
                            reading.pdf_page = focus.page;
                            reading.focus_span = Some((focus.page, focus.start, focus.end));
                            reading.focus_regions = focus.rects;
                        }
                        this.evidence_choices.clear();
                        this.evidence_total = 0;
                        this.evidence_note = note.filter(|context: &EvidenceContext| context.page_only || !context.heading.is_empty() || !context.before.is_empty() || !context.quote.is_empty() || !context.after.is_empty());
                    }
                    Some(EvidencePlace::Choices(choices)) => {
                        if let Some(reading) = this.reading.as_mut() {
                            reading.focus_span = None;
                            reading.focus_quote = None;
                            reading.focus_regions.clear();
                        }
                        this.evidence_total = choices.total;
                        this.evidence_choices = choices.places;
                        this.evidence_note = note.filter(|context: &EvidenceContext| context.page_only || !context.heading.is_empty() || !context.before.is_empty() || !context.quote.is_empty() || !context.after.is_empty());
                    }
                    None => {}
                }
                cx.notify();
            });
        }).detach();
    }

    fn submit_matrix_correction(&mut self, report_id: String, body: Vec<u8>, cx: &mut Context<Self>) {
        let Some(path) = report_matrix_path(&report_id) else { return; };
        let Some(generation) = self.record.as_ref().map(|record| record.generation) else { return; };
        self.matrix_busy = true;
        self.matrix_note = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string())?;
                parse_report_matrix_state(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if !this.record.as_ref().is_some_and(|record| record.generation == generation) {
                    return;
                }
                this.matrix_busy = false;
                match saved {
                    Ok(state) => {
                        let saved = this.t("paper.report.corrected").to_string();
                        if this.record.as_mut().is_some_and(|record| record.apply_matrix_write(&report_id, state)) {
                            this.matrix_note = Some(saved);
                        }
                    }
                    Err(error) => this.matrix_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn report_matrix(&self, report_id: &str, intent_id: &str, matrix: &ReportMatrix, revisions: &[ReportRevision], stamp: usize, cx: &mut Context<Self>) -> AnyElement {
        let edit = self.record.as_ref().and_then(|record| record.edit.clone());
        let editing = self.record.as_ref().and_then(|record| record.edit_report.clone());
        let editor = edit.as_ref().filter(|_| editing.as_deref() == Some(report_id)).map(|edit| self.report_cell_editor(report_id, matrix, edit, stamp, cx));
        let chrome = Chrome::from_app(cx);
        let mut papers = Vec::new();
        for cell in &matrix.cells {
            if !papers.iter().any(|id: &String| id == &cell.paper_id) {
                papers.push(cell.paper_id.clone());
            }
        }
        let heading = |label: String| {
            div().w(px(220.)).flex_shrink_0().px(chrome.geo(SPACE_8)).py(chrome.geo(SPACE_8)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(label)
        };
        let intent = intent_id.to_string();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.report.matrix")))
            .child(
                div()
                    .id(SharedString::from(format!("paper-report-matrix-{stamp}")))
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .overflow_x_scroll()
                    .border(px(0.5))
                    .border_color(chrome.palette.border)
                    .rounded(chrome.geo(SPACE_8))
                    .child(
                        div()
                            .flex()
                            .border_b(px(0.5))
                            .border_color(chrome.palette.border)
                            .child(heading(self.t("paper.matrix.papers").to_string()))
                            .children(matrix.columns.iter().map(|column| heading(column.label.clone()))),
                    )
                    .children(papers.iter().map(|paper_id| {
                        let title = self.library.papers.iter().find(|paper| paper.id == *paper_id).map(|paper| paper.title.clone()).filter(|title| !title.is_empty()).unwrap_or_else(|| paper_id.clone());
                        let cited = paper_id.clone();
                        let open_intent = intent.clone();
                        div()
                            .flex()
                            .items_start()
                            .border_b(px(0.5))
                            .border_color(chrome.palette.border)
                            .child(
                                div()
                                    .id(SharedString::from(format!("paper-report-paper-{stamp}-{paper_id}")))
                                    .w(px(220.))
                                    .flex_shrink_0()
                                    .px(chrome.geo(SPACE_8))
                                    .py(chrome.geo(SPACE_8))
                                    .whitespace_normal()
                                    .cursor_pointer()
                                    .child(title)
                                    .on_click(cx.listener(move |this, _, _, cx| this.open_cited_paper(cited.clone(), String::new(), open_intent.clone(), String::new(), cx))),
                            )
                            .children(matrix.columns.iter().map(|column| {
                                let found = matrix.cells.iter().find(|cell| cell.paper_id == *paper_id && cell.column_id == column.id);
                                let status = found.map(|cell| cell.status).unwrap_or(ReportCellStatus::Missing);
                                let value = found.map(|cell| cell.value.clone()).unwrap_or_default();
                                let quotes = found.map(|cell| cell.quotes.clone()).unwrap_or_default();
                                let passage_ids = found.map(|cell| cell.passage_ids.clone()).unwrap_or_default();
                                let active = edit.as_ref().is_some_and(|edit| edit.paper_id == *paper_id && edit.column_id == column.id);
                                let cell_paper = paper_id.clone();
                                let cell_column = column.id.clone();
                                let report_for_edit = report_id.to_string();
                                let label = if value.is_empty() { self.t(report_status_key(status)).to_string() } else { value.clone() };
                                div().w(px(220.)).flex_shrink_0().flex().flex_col().gap(chrome.geo(SPACE_8)).px(chrome.geo(SPACE_8)).py(chrome.geo(SPACE_8)).child(
                                    action_button(SharedString::from(format!("paper-report-cell-{stamp}-{cell_column}-{cell_paper}")), label, if active { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                                        .self_start()
                                        .disabled(self.matrix_busy)
                                        .on_click({
                                            let quotes = quotes.clone();
                                            let passage_ids = passage_ids.clone();
                                            let value = value.clone();
                                            let paper_id = cell_paper.clone();
                                            let column_id = cell_column.clone();
                                            cx.listener(move |this, _, window, cx| this.edit_report_cell(report_for_edit.clone(), paper_id.clone(), column_id.clone(), value.clone(), quotes.clone(), passage_ids.clone(), status, window, cx))
                                        }),
                                ).children(quotes.iter().enumerate().map(|(index, quote)| {
                                    let cited = cell_paper.clone();
                                    let text = quote.clone();
                                    let quote_intent = intent.clone();
                                    let passage_id = passage_ids.get(index).cloned().unwrap_or_default();
                                    let column_id = cell_column.clone();
                                    div()
                                        .id(SharedString::from(format!("paper-report-quote-{stamp}-{column_id}-{cited}-{index}")))
                                        .whitespace_normal()
                                        .text_size(chrome.text(TYPE_CAPTION))
                                        .text_color(chrome.palette.text_muted)
                                        .cursor_pointer()
                                        .child(quote.clone())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.open_cited_paper(cited.clone(), text.clone(), quote_intent.clone(), passage_id.clone(), cx);
                                        }))
                                }))
                            }))
                    })),
            )
            .when_some(editor, |el, editor| el.child(editor))
            .when(!revisions.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.report.corrections"))))
            .children(revisions.iter().map(|revision| {
                let status = self.t(report_status_key(revision.status));
                let title = if revision.value.is_empty() { status.to_string() } else { revision.value.clone() };
                div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(list_row(SharedString::from(format!("paper-report-revision-{stamp}-{}", revision.version)), title, Some(SharedString::from(revision.version.to_string())), None, false, None, chrome)).when(!revision.reason.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(revision.reason.clone()))).into_any_element()
            }))
            .into_any_element()
    }

    fn report_cell_editor(&self, report_id: &str, matrix: &ReportMatrix, edit: &ReportCellEdit, stamp: usize, cx: &mut Context<Self>) -> AnyElement {
        let kept_cell = matrix.cells.iter().find(|cell| cell.paper_id == edit.paper_id && cell.column_id == edit.column_id);
        let kept = kept_cell.map(|cell| cell.quotes.clone()).unwrap_or_default();
        let kept_passages = kept_cell.map(|cell| cell.passage_ids.clone()).unwrap_or_default();
        let paper_passages: Vec<ObservedPassage> = self.record.as_ref().map(|record| record.passages.iter().filter(|passage| passage.paper_id == edit.paper_id).take(16).cloned().collect()).unwrap_or_default();
        let quoting = edit.status != ReportCellStatus::Missing;
        let first_choices = quoting.then(|| self.report_passage_choices(0, &paper_passages, edit, cx)).flatten();
        let second_choices = quoting.then(|| self.report_passage_choices(1, &paper_passages, edit, cx)).flatten();
        let chrome = Chrome::from_app(cx);
        let label = matrix.columns.iter().find(|column| column.id == edit.column_id).map(|column| column.label.clone()).unwrap_or_else(|| edit.column_id.clone());
        let report_id = report_id.to_string();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(label))
            .child(segmented_track(chrome).children(
                [ReportCellStatus::Supported, ReportCellStatus::Missing, ReportCellStatus::Conflict].into_iter().enumerate().map(|(index, status)| {
                    segmented_option(("paper-report-status", stamp * 8 + index), self.t(report_status_key(status)), edit.status == status, chrome, cx)
                        .disabled(self.matrix_busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.set_report_status(status, cx)))
                }),
            ))
            .when(quoting, |el| {
                el.child(gpui_kit::component::input::Input::new(&self.matrix_value).small())
                    .child(gpui_kit::component::input::Input::new(&self.matrix_quote).small())
                    .when_some(first_choices, |el, choices| el.child(choices))
                    .child(gpui_kit::component::input::Input::new(&self.matrix_quote_next).small())
                    .when_some(second_choices, |el, choices| el.child(choices))
            })
            .child(gpui_kit::component::input::Input::new(&self.matrix_reason).small())
            .child(
                action_button(("paper-report-save-cell", stamp), self.t("paper.report.save_correction"), ActionKind::Primary, chrome, cx)
                    .disabled(self.matrix_busy)
                    .self_start()
                    .on_click(cx.listener(move |this, _, _, cx| this.save_report_cell(report_id.clone(), kept.clone(), kept_passages.clone(), cx))),
            )
            .child(
                action_button(("paper-report-close-cell", stamp), self.t("paper.report.close"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.matrix_busy)
                    .self_start()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(record) = this.record.as_mut() {
                            record.edit = None;
                            record.edit_report = None;
                        }
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    pub(super) fn export_report(&mut self, id: String, format: &'static str, cx: &mut Context<Self>) {
        let Some(path) = report_export_path(&id, format) else { return };
        let generation = self.record.as_ref().map(|record| record.generation).unwrap_or(0);
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_report_export(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if !this.record.as_ref().is_some_and(|record| record.generation == generation) { return; }
                match loaded {
                    Ok(export) => {
                        let note = this.t("paper.report.copied").replace("{name}", &export.filename);
                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(export.content));
                        if let Some(record) = this.record.as_mut() { record.export_note = Some(note); }
                    }
                    Err(error) => { if let Some(record) = this.record.as_mut() { record.export_note = Some(error); } }
                }
                cx.notify();
            });
        }).detach();
    }

    fn text_block(&self, heading: &str, body: &str, chrome: Chrome) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(heading.to_string()))
            .when(!body.is_empty(), |el| el.child(div().whitespace_normal().child(body.to_string())))
            .into_any_element()
    }

    fn report_passage_choices(&self, slot: usize, passages: &[ObservedPassage], edit: &ReportCellEdit, cx: &mut Context<Self>) -> Option<AnyElement> {
        if passages.is_empty() { return None; }
        let chrome = Chrome::from_app(cx);
        let selected = edit.passages.get(slot).cloned().unwrap_or_default();
        let buttons: Vec<_> = passages.iter().enumerate().map(|(index, passage)| {
            let id = passage.id.clone();
            let label = format!("{} {}", self.t("paper.evidence.page").replace("{n}", &passage.page.to_string()), passage.preview);
            action_button(("paper-report-passage", slot * 16 + index), label, if selected == passage.id { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                .disabled(self.matrix_busy)
                .on_click(cx.listener(move |this, _, _, cx| this.choose_report_passage(slot, id.clone(), cx)))
        }).collect::<Vec<_>>();
        Some(div()
            .flex()
            .flex_col()
            .items_start()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.report.passage").replace("{n}", &(slot + 1).to_string())))
            .children(buttons)
            .into_any_element())
    }

    fn choose_report_passage(&mut self, slot: usize, id: String, cx: &mut Context<Self>) {
        if slot > 1 || self.matrix_busy { return; }
        let Some(edit) = self.record.as_mut().and_then(|record| record.edit.as_mut()) else { return };
        if edit.passages[slot] == id { edit.passages[slot].clear(); } else { edit.passages[slot] = id; }
        cx.notify();
    }
}

fn report_status_key(status: ReportCellStatus) -> &'static str {
    match status {
        ReportCellStatus::Supported => "paper.report.supported",
        ReportCellStatus::Missing => "paper.report.missing",
        ReportCellStatus::Conflict => "paper.report.conflict",
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn study_correction_restores_and_stale_matrix_read_cannot_revert_it() {
        let report = ReportView {
            id: "report".into(), title: "Answer".into(), limitations: String::new(), sections: Vec::new(),
            matrix: None, experiments: Vec::new(), intent_id: String::new(), pages: false,
        };
        let study = StudyView {
            id: "study".into(), question: String::new(), gaps: Vec::new(), findings: Vec::new(),
            report: Some(report), paper_ids: Vec::new(), intent_id: String::new(), steps: Vec::new(),
            budget: super::super::super::model::StudyBudget { used: 0, limit: 0 },
        };
        let mut record = OpenRecord {
            title: String::new(), generation: 1, error: None, report: None, study: Some(study), question: None,
            export_note: None, corrected: None, revisions: Vec::new(), matrix_write_generation: 0, edit: None,
            passages: Vec::new(), finding: None, gaps: Vec::new(), discussed: None, open_details: Vec::new(),
            answers: Vec::new(), answers_pending: false, answers_error: None, answer_findings: Vec::new(), edit_report: Some("report".into()),
        };
        let state = |version| ReportMatrixState {
            matrix: Some(ReportMatrix { columns: Vec::new(), cells: Vec::new() }),
            revisions: vec![ReportRevision { version, reason: String::new(), value: String::new(), status: ReportCellStatus::Missing }],
        };
        record.apply_matrix_read("report", 0, state(1));
        assert_eq!(record.revisions[0].version, 1);
        assert!(record.apply_matrix_write("report", state(2)));
        assert!(record.edit_report.is_none());
        record.apply_matrix_read("report", 0, state(1));
        assert_eq!(record.revisions[0].version, 2);
        record.apply_matrix_read("unrelated-report", 1, state(3));
        assert_eq!(record.revisions[0].version, 2);
    }
}
