//! Search and status for saved research results.
use gpui::{prelude::*, *};
use gpui_kit::component::{input::{Input, InputState}, Sizable};
use pero_theme::{empty_state, list_row, list_surface, search_field, segmented_option, segmented_track, Chrome, SPACE_12, SPACE_16, SPACE_8};

use super::super::result_index::{visible_results, ResultKind};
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
        let chrome = Chrome::from_app(cx);
        let rows = visible_results(&self.library.results, &query, self.results.kind);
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
            .child(list_surface(chrome).children(rows.iter().enumerate().map(|(index, row)| {
                let kind = row.kind;
                let open_id = row.open_id.clone();
                let title = row.title.clone();
                let trailing = if row.created_at.is_empty() { row.detail.clone() } else { row.created_at.clone() };
                list_row(("paper-result", index), row.title.clone(), Some(trailing).filter(|value| !value.is_empty()).map(SharedString::from), None, false, None, chrome)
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
            })))
            .into_any_element()
    }
}
