//! Search and status for saved research results.
use gpui::{prelude::*, *};
use gpui_kit::component::{input::{Input, InputState}, Sizable};
use pero_theme::{action_button, empty_state, list_row, list_surface, search_field, segmented_option, segmented_track, ActionKind, Chrome, SPACE_12, SPACE_16, SPACE_8};

use super::super::result_index::{paper_results, result_caption, result_day_label, result_groups, result_time, visible_results, ResultKind, ResultRow};
use super::PaperWorkspace;

pub(super) struct ResultDesk {
    pub(super) query: Entity<InputState>,
    kind: Option<ResultKind>,
}

impl ResultDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        Self { query: cx.new(|cx| InputState::new(window, cx)), kind: None }
    }
}

impl PaperWorkspace {
    pub(super) fn result_browser(&self, cx: &mut Context<Self>) -> AnyElement {
        let query = self.results.query.read(cx).value().to_string();
        let records = (query.trim().is_empty() && self.results.kind.is_none()).then(|| self.revision_panel(None, cx));
        let rows = visible_results(&self.library.results, &query, self.results.kind);
        let listed = self.result_list(&rows, "paper-result", cx);
        let chrome = Chrome::from_app(cx);
        let filters = [
            (None, "paper.results.all"),
            (Some(ResultKind::Report), "paper.results.report"),
            (Some(ResultKind::Question), "paper.results.question"),
            (Some(ResultKind::Study), "paper.results.study"),
        ];
        div()
            .id("paper-result-browser")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_16))
            .gap(chrome.geo(SPACE_8))
            .child(search_field(Input::new(&self.results.query).small().cleanable(true), chrome).w_full())
            .child(segmented_track(chrome).children(filters.into_iter().enumerate().map(|(index, (kind, key))| {
                segmented_option(("paper-result-kind", index), self.t(key), self.results.kind == kind, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                    this.results.kind = kind;
                    cx.notify();
                }))
            })))
            .when(self.library.results.is_empty() && self.error.is_none(), |el| el.child(empty_state(self.t("paper.results.empty"), None, chrome)))
            .when(!self.library.results.is_empty() && rows.is_empty(), |el| el.child(empty_state(self.t("paper.results.none"), None, chrome)))
            .when_some(records, |el, panel| el.child(panel))
            .child(listed)
            .into_any_element()
    }

    pub(super) fn records_matrix(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let shown = self.library.matrix_count > 0 || !self.matrix.cells.is_empty() || self.matrix_open;
        if !shown {
            return None;
        }
        let table = self.matrix_open.then(|| self.matrix_body(cx));
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(
                    action_button("paper-reading-matrix", self.t("paper.matrix"), if self.matrix_open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.matrix_open = !this.matrix_open;
                            if this.matrix_open && !this.matrix.loaded { this.load_matrix(cx); }
                            cx.notify();
                        })),
                )
                .when_some(table, |el, table| el.child(table))
                .into_any_element(),
        )
    }

    pub(super) fn paper_history(&self, paper_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let rows = paper_results(&self.library.results, paper_id);
        let listed = (!rows.is_empty()).then(|| self.result_list(&rows, "paper-reading-result", cx));
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(pero_theme::TYPE_HEADING)).child(self.t("paper.results")))
            .when(rows.is_empty(), |el| el.child(empty_state(self.t("paper.related.empty"), None, chrome)))
            .when_some(listed, |el, listed| el.child(listed))
            .into_any_element()
    }

    fn result_list(&self, rows: &[ResultRow], prefix: &'static str, cx: &mut Context<Self>) -> AnyElement {
        let shown = rows.iter().cloned().map(|mut row| {
            if let Some(stamp) = super::pdf_text::local_clock_stamp(&row.created_at) {
                row.created_at = stamp;
            }
            row
        }).collect::<Vec<_>>();
        let chrome = Chrome::from_app(cx);
        let mut offset = 0;
        let mut groups = Vec::new();
        for (day, rows) in result_groups(&shown) {
            let start = offset;
            offset += rows.len();
            let heading = day.and_then(|value| result_day_label(value, self.locale == "zh-CN")).unwrap_or_else(|| self.t("paper.results.undated").to_string());
            let surface = list_surface(chrome).children(rows.iter().enumerate().map(|(index, row)| {
                let kind = row.kind;
                let open_id = row.open_id.clone();
                let title = row.title.clone();
                let caption = result_caption(&row.detail, &self.library.papers, &row.paper_ids);
                let time = result_time(&row.created_at).map(ToString::to_string);
                list_row((prefix, start + index), row.title.clone(), Some(caption).filter(|value| !value.is_empty()).map(SharedString::from), time.map(SharedString::from), false, None, chrome)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| match kind {
                        ResultKind::Report => this.open_report(open_id.clone(), title.clone(), cx),
                        ResultKind::Study => this.open_study(open_id.clone(), title.clone(), cx),
                        ResultKind::Question => {
                            if let Some(question) = this.library.questions.iter().find(|question| question.id == open_id).cloned() {
                                this.open_question(question, cx);
                            }
                        }
                    }))
            }));
            groups.push(div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(div().text_color(chrome.palette.text_muted).child(heading)).child(surface).into_any_element());
        }
        div().flex().flex_col().gap(chrome.geo(SPACE_12)).children(groups).into_any_element()
    }
}
