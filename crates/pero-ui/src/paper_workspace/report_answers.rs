//! Every saved report for one question, under the report that was opened.
use gpui_kit::{prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_16, TYPE_HEADING, action_button, empty_state, feedback};

use super::super::model::{parse_report, parse_report_matrix_state, report_matrix_path, report_path, reports_for_intent};
use super::super::report_text::visible_section;
use super::research::SavedAnswer;
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn load_answers(&mut self, intent_id: String, current: String, generation: u64, cx: &mut Context<Self>) {
        let ids: Vec<String> = reports_for_intent(&self.library.reports, &intent_id, &current).into_iter().map(|item| item.id).collect();
        if let Some(record) = self.record.as_mut() {
            record.answers.clear();
            record.answers_error = None;
            record.answer_findings.clear();
            record.answers_pending = !ids.is_empty();
        }
        if ids.is_empty() {
            return;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let mut answers = Vec::new();
                let mut failed = None;
                for id in ids {
                    let Some(path) = report_path(&id) else { continue };
                    match apps.app_api("paper-agent", "GET", &path, Vec::new()) {
                        Ok(bytes) => match parse_report(&bytes) {
                            Ok(mut report) => {
                                let mut revisions = Vec::new();
                                if let Some(path) = report_matrix_path(&report.id) {
                                    if let Ok(bytes) = apps.app_api("paper-agent", "GET", &path, Vec::new()) {
                                        if let Ok(state) = parse_report_matrix_state(&bytes) {
                                            if state.matrix.is_some() {
                                                report.matrix = state.matrix;
                                            }
                                            revisions = state.revisions;
                                        }
                                    }
                                }
                                answers.push(SavedAnswer { report, revisions });
                            }
                            Err(message) => failed = failed.or(Some(message)),
                        },
                        Err(error) => failed = failed.or(Some(error.to_string())),
                    }
                }
                (answers, failed)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(record) = this.record.as_mut() else { return };
                if record.generation != generation {
                    return;
                }
                record.answers = loaded.0;
                record.answers_error = loaded.1;
                record.answers_pending = false;
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn sibling_answers(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(record) = self.record.as_ref() else { return Vec::new() };
        if record.study.is_some() {
            return Vec::new();
        }
        let pending = record.answers_pending;
        let error = record.answers_error.clone();
        let answers = record.answers.clone();
        let mut views = Vec::new();
        if pending {
            let chrome = Chrome::from_app(cx);
            views.push(div().text_color(chrome.palette.text_muted).child(self.t("paper.loading")).into_any_element());
        }
        if let Some(error) = error {
            let chrome = Chrome::from_app(cx);
            views.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .child(feedback("paper-report-answers-error", self.t("paper.source_report.failed"), error, pero_theme::FeedbackKind::Error, chrome))
                    .child(action_button("paper-report-answers-retry", self.t("paper.retry"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.retry_answers(cx))))
                    .into_any_element(),
            );
        }
        for (slot, answer) in answers.into_iter().enumerate() {
            views.push(self.sibling_answer(slot + 1, answer, cx));
        }
        views
    }

    fn sibling_answer(&self, slot: usize, answer: SavedAnswer, cx: &mut Context<Self>) -> AnyElement {
        let report = answer.report;
        let base = slot * 1000;
        let chosen = self.answer_chosen(&report.id);
        let shown = visible_section(report.pages, report.sections.len(), chosen);
        let headings: Vec<String> = report.sections.iter().map(|section| section.heading.clone()).collect();
        let filter = (report.pages && report.sections.len() > 1).then(|| self.answer_filter(slot, report.id.clone(), &headings, chosen, cx));
        let intent_id = report.intent_id.clone();
        let sections: Vec<AnyElement> = report.sections.iter().enumerate().filter(|(index, _)| shown.is_none_or(|kept| kept == *index)).map(|(index, section)| self.section_block(base + index, section.heading.clone(), section.content.clone(), &section.quotes, &section.paper_ids, &intent_id, cx)).collect();
        let experiments: Vec<AnyElement> = report.experiments.iter().enumerate().map(|(index, experiment)| self.experiment_block(base + 500 + index, experiment, &intent_id, cx)).collect();
        let limitations = (!report.limitations.is_empty()).then(|| self.section_block(base + report.sections.len(), self.t("paper.report.limitations").to_string(), report.limitations.clone(), &[], &[], "", cx));
        let report_id = report.id.clone();
        let matrix = report.matrix.clone().map(|matrix| self.report_matrix(&report_id, &intent_id, &matrix, &answer.revisions, slot, cx));
        let markdown = report.id.clone();
        let json = report.id.clone();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_16))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(report.title.clone()))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.report.unverified")))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .child(action_button(("paper-report-answer-markdown", slot), self.t("paper.report.markdown"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.export_report(markdown.clone(), "markdown", cx))))
                    .child(action_button(("paper-report-answer-json", slot), self.t("paper.report.json"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.export_report(json.clone(), "json", cx)))),
            )
            .when_some(matrix, |el, matrix| el.child(matrix))
            .when_some(filter, |el, filter| el.child(filter))
            .children(sections)
            .when(!experiments.is_empty(), |el| el.child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.report.experiments"))).children(experiments))
            .when_some(limitations, |el, limitations| el.child(limitations))
            .when(report.sections.is_empty() && report.matrix.is_none() && report.experiments.is_empty(), |el| el.child(empty_state(self.t("paper.report.empty"), None, chrome)))
            .into_any_element()
    }

    fn answer_filter(&self, slot: usize, report_id: String, headings: &[String], chosen: Option<usize>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let clear_id = report_id.clone();
        let mut buttons = vec![action_button(("paper-report-answer-all", slot), self.t("paper.report.all"), if chosen.is_none() { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.choose_answer_finding(clear_id.clone(), None, cx))).into_any_element()];
        for (index, heading) in headings.iter().enumerate() {
            let id = report_id.clone();
            let kind = if chosen == Some(index) { ActionKind::Primary } else { ActionKind::Ghost };
            buttons.push(action_button(("paper-report-answer-finding", slot * 64 + index), heading.clone(), kind, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.choose_answer_finding(id.clone(), Some(index), cx))).into_any_element());
        }
        div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).children(buttons).into_any_element()
    }

    fn answer_chosen(&self, id: &str) -> Option<usize> {
        self.record.as_ref().and_then(|record| record.answer_findings.iter().find(|(saved, _)| saved == id).map(|(_, index)| *index))
    }

    fn choose_answer_finding(&mut self, id: String, index: Option<usize>, cx: &mut Context<Self>) {
        if let Some(record) = self.record.as_mut() {
            record.answer_findings.retain(|(saved, _)| saved != &id);
            if let Some(index) = index {
                record.answer_findings.push((id, index));
            }
        }
        cx.notify();
    }

    fn retry_answers(&mut self, cx: &mut Context<Self>) {
        let Some(report) = self.record.as_ref().and_then(|record| record.report.clone()) else { return };
        let generation = self.record.as_ref().map(|record| record.generation).unwrap_or(0);
        self.load_answers(report.intent_id, report.id, generation, cx);
    }
}
