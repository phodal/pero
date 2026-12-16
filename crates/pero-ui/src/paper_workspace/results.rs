//! Search and status for saved research results.
use gpui::{prelude::*, *};
use gpui_kit::component::{input::{Input, InputState}, menu::{DropdownMenu, PopupMenuItem}, Sizable, Icon};
use pero_theme::{action_button, empty_state, list_surface, search_field, ActionKind, Chrome, SPACE_4, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, TYPE_HEADING};

use super::super::model::WorkspaceTab;
use super::super::result_index::{paper_results, result_caption, result_day_label, result_filter_key, result_groups, result_question, result_status_key, result_time, shown_result, visible_results, ResultKind, ResultRow};
use super::PaperWorkspace;

pub(super) struct ResultDesk {
    pub(super) query: Entity<InputState>,
    kind: Option<ResultKind>,
    open_kind: Option<ResultKind>,
    open_id: String,
    with_paper: bool,
    scope_open: bool,
}

impl ResultDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        Self { query: cx.new(|cx| InputState::new(window, cx)), kind: None, open_kind: None, open_id: String::new(), with_paper: false, scope_open: false }
    }
}

impl PaperWorkspace {
    pub(super) fn results_body(&self, wide: bool, cx: &mut Context<Self>) -> AnyElement {
        let matrix = self.records_matrix(cx);
        let evidence = self.evidence_panel(super::evidence_panel::EvidenceFrame::Rail, cx);
        let mut actions = Vec::new();
        let can_open_scope = self.results.query.read(cx).value().trim().is_empty() && self.results.kind.is_none();
        let show_scope = can_open_scope && (self.results.scope_open || self.library.results.is_empty());
        let scope = show_scope.then(|| self.revision_panel(None, cx));
        let chrome = Chrome::from_app(cx);
        if can_open_scope && !self.library.results.is_empty() {
            actions.push(action_button("paper-result-scope", self.t("paper.record.heading"), ActionKind::Ghost, chrome, cx)
                .icon(Icon::default().path(if show_scope { pero_chat_ui::assets::UiIcon::ChevronUp } else { pero_chat_ui::assets::UiIcon::ChevronDown }.path()))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.results.scope_open = !this.results.scope_open;
                    cx.notify();
                })).into_any_element());
        }
        actions.push(self.result_filter(cx));
        let beside = wide && evidence.is_none();
        div()
            .id("paper-results")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(super::paper_chrome::paper_page_header("paper-results-heading", self.t("paper.results"), actions, chrome))
            .when_some(matrix, |el, matrix| el.child(div().pb(chrome.geo(SPACE_8)).child(matrix)))
            .when_some(scope, |el, panel| {
                el.child(div().id("paper-results-scope-panel").overflow_y_scroll().max_h(relative(0.42))
                    .pb(chrome.geo(SPACE_12)).child(panel))
            })
            .child(
                div().flex().flex_1().min_h_0().min_w_0()
                    .child(self.result_browser(beside, cx))
                    .when_some(evidence, |el, evidence| el.child(evidence)),
            )
            .into_any_element()
    }

    pub(super) fn results_keep_list(&self) -> bool {
        self.tab == WorkspaceTab::Results && !self.return_results && self.reading.is_none()
    }

    pub(super) fn sync_result_choice(&mut self, cx: &mut Context<Self>) {
        if !self.results_keep_list() { return; }
        let query = self.results.query.read(cx).value().to_string();
        let rows = visible_results(&self.library.results, &query, self.results.kind);
        let Some(row) = shown_result(&rows, self.results.open_kind, &self.results.open_id).cloned() else {
            let dirty = self.results.open_kind.is_some() || !self.results.open_id.is_empty() || self.record.is_some();
            self.results.open_kind = None;
            self.results.open_id.clear();
            self.record = None;
            if dirty { cx.notify(); }
            return;
        };
        self.choose_result(row.kind, row.open_id, row.title, cx);
    }

    pub(super) fn choose_result(&mut self, kind: ResultKind, id: String, title: String, cx: &mut Context<Self>) {
        if self.results.open_kind == Some(kind) && self.results.open_id == id && self.record.is_some() { return; }
        self.results.open_kind = Some(kind);
        self.results.open_id = id.clone();
        match kind {
            ResultKind::Report => self.open_report(id, title, cx),
            ResultKind::Study => self.open_study(id, title, cx),
            ResultKind::Question => {
                if let Some(question) = self.library.questions.iter().find(|question| question.id == id).cloned() {
                    self.open_question(question, false, cx);
                }
            }
        }
    }

    pub(super) fn retry_result(&mut self, cx: &mut Context<Self>) {
        let Some(kind) = self.results.open_kind else { return; };
        let id = self.results.open_id.clone();
        let title = self.record.as_ref().map(|record| record.title.clone()).unwrap_or_default();
        let keep = self.results.with_paper;
        self.results.open_kind = None;
        self.record = None;
        if keep { self.open_history(kind, id, title, cx); } else { self.choose_result(kind, id, title, cx); }
    }

    pub(super) fn record_with_paper(&self) -> bool {
        self.results.with_paper
    }

    pub(super) fn note_record_with_paper(&mut self, keep: bool) {
        self.results.with_paper = keep;
    }

    pub(super) fn open_history(&mut self, kind: ResultKind, id: String, title: String, cx: &mut Context<Self>) {
        if self.results.with_paper && self.results.open_kind == Some(kind) && self.results.open_id == id && self.record.is_some() { return; }
        self.results.open_kind = Some(kind);
        self.results.open_id = id.clone();
        self.records_open = true;
        match kind {
            ResultKind::Report => self.open_report_here(id, title, cx),
            ResultKind::Study => self.open_study_here(id, title, cx),
            ResultKind::Question => {
                if let Some(question) = self.library.questions.iter().find(|question| question.id == id).cloned() {
                    self.open_question(question, true, cx);
                }
            }
        }
    }

    fn result_filter(&self, cx: &Context<Self>) -> AnyElement {
        let choices = [
            (None, self.t("paper.results.all").to_string()),
            (Some(ResultKind::Report), self.t("paper.results.report").to_string()),
            (Some(ResultKind::Question), self.t("paper.results.question").to_string()),
            (Some(ResultKind::Study), self.t("paper.results.study").to_string()),
        ];
        let current_kind = self.results.kind;
        let kind_label = self.t(result_filter_key(current_kind)).to_string();
        let workspace = cx.entity().downgrade();
        let chrome = Chrome::from_app(cx);
        action_button("paper-result-kind", kind_label, ActionKind::Ghost, chrome, cx)
            .border_color(chrome.palette.border)
            .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::ChevronDown.path()))
            .dropdown_menu(move |menu, _, _| {
                choices.clone().into_iter().fold(menu, |menu, (kind, label)| {
                    let workspace = workspace.clone();
                    menu.item(PopupMenuItem::new(label).checked(kind == current_kind).on_click(move |_, _, cx| {
                        let _ = workspace.update(cx, |this, cx| {
                            this.results.kind = kind;
                            cx.notify();
                        });
                    }))
                })
            })
            .into_any_element()
    }

    pub(super) fn result_browser(&self, wide: bool, cx: &mut Context<Self>) -> AnyElement {
        let query = self.results.query.read(cx).value().to_string();
        let rows = visible_results(&self.library.results, &query, self.results.kind);
        let listed = self.result_list(&rows, "paper-result", cx);
        let detail = (self.record.is_some() && self.results_keep_list()).then(|| self.record_body(cx));
        let beside = wide && detail.is_some();
        let chrome = Chrome::from_app(cx);
        list_surface(chrome)
            .id("paper-result-browser")
            .flex_1()
            .min_h_0()
            .when(beside, |el| el.flex_row())
            .child(
                div().flex().flex_col().min_h_0().min_w_0()
                    .when(beside, |el| el.w(px(330.)).flex_shrink_0().border_r_1().border_color(chrome.palette.border).bg(chrome.palette.surface_muted))
                    .when(!beside, |el| el.flex_1())
                    .p(chrome.geo(SPACE_12))
                    .gap(chrome.geo(SPACE_12))
                    .child(search_field(Input::new(&self.results.query).small().cleanable(true), chrome).w_full())
                    .child(
                        div().id("paper-result-list").flex_1().min_h_0().overflow_y_scroll()
                            .when(self.library.results.is_empty() && self.error.is_none(), |el| el.child(empty_state(self.t("paper.results.empty"), None, chrome)))
                            .when(!self.library.results.is_empty() && rows.is_empty(), |el| el.child(empty_state(self.t("paper.results.none"), None, chrome)))
                            .child(listed),
                    ),
            )
            .when_some(detail, |el, detail| el.child(div().flex().flex_col().flex_1().min_w_0().min_h_0().child(detail)))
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

    pub(super) fn reading_records(&self, paper_id: &str, wide: bool, cx: &mut Context<Self>) -> AnyElement {
        let records = self.revision_panel(Some(paper_id), cx);
        let rows = paper_results(&self.library.results, paper_id);
        let listed = (!rows.is_empty()).then(|| self.result_list(&rows, "paper-reading-result", cx));
        let detail = (self.results.with_paper && self.record.is_some()).then(|| self.record_body(cx));
        let beside = wide && detail.is_some() && listed.is_some();
        let matrix = self.records_matrix(cx);
        let evidence = self.evidence_panel(super::evidence_panel::EvidenceFrame::Stacked, cx);
        let chrome = Chrome::from_app(cx);
        div()
            .id("paper-research-records")
            .flex()
            .flex_col()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .bg(chrome.palette.surface)
            .when(wide, |el| {
                el.w(px(self.split.research_records))
                    .min_w(px(super::layout_split::RESEARCH_RECORDS_MIN))
                    .flex_shrink_0()
                    .h_full()
            })
            .when(!wide, |el| el.max_h(px(360.)).flex_shrink_0().border_t_1().border_color(chrome.palette.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_shrink_0()
                    .px(chrome.geo(SPACE_12))
                    .py(chrome.geo(SPACE_8))
                    .border_b_1()
                    .border_color(chrome.palette.border)
                    .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.notes.record").to_string()))
                    .child(action_button("paper-records-close", self.t("paper.record.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.close_records(cx)))),
            )
            .child(
                div()
                    .id("paper-research-records-body")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(chrome.geo(SPACE_12))
                    .py(chrome.geo(SPACE_16))
                    .gap(chrome.geo(SPACE_8))
                    .child(records)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(chrome.geo(SPACE_8))
                            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.results")))
                            .when(rows.is_empty(), |el| el.child(empty_state(self.t("paper.related.empty"), None, chrome)))
                            .child(
                                div()
                                    .flex()
                                    .min_h_0()
                                    .min_w_0()
                                    .when(!beside, |el| el.flex_col())
                                    .when_some(listed, |el, listed| {
                                        el.child(
                                            div()
                                                .id("paper-reading-result-list")
                                                .min_w_0()
                                                .min_h_0()
                                                .overflow_y_scroll()
                                                .when(beside, |pane| pane.w(px(168.)).flex_shrink_0())
                                                .when(!beside, |pane| pane.w_full())
                                                .child(listed),
                                        )
                                    })
                                    .when_some(detail, |el, detail| {
                                        el.child(
                                            div()
                                                .id("paper-reading-result-detail")
                                                .flex_1()
                                                .min_w_0()
                                                .min_h_0()
                                                .overflow_y_scroll()
                                                .child(detail),
                                        )
                                    }),
                            ),
                    )
                    .when_some(matrix, |el, matrix| el.child(matrix)),
            )
            .when_some(evidence, |el, evidence| el.child(evidence))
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
            let browsing = prefix == "paper-result";
            let surface = if browsing { div().flex().flex_col().gap(px(3.)) } else { list_surface(chrome) };
            let surface = surface.children(rows.iter().enumerate().map(|(index, row)| {
                let kind = row.kind;
                let open_id = row.open_id.clone();
                let title = row.title.clone();
                let question = result_question(row).to_string();
                let papers = if prefix == "paper-reading-result" {
                    String::new()
                } else {
                    result_caption("", &self.library.papers, &row.paper_ids)
                };
                let status = self.t(result_status_key(kind)).to_string();
                let time = result_time(&row.created_at).map(ToString::to_string);
                let browse = prefix == "paper-result";
                let on_paper = prefix == "paper-reading-result" && self.results.with_paper;
                let selected = (browse || on_paper) && self.results.open_kind == Some(kind) && self.results.open_id == open_id;
                let kind_icon = if kind == ResultKind::Report {
                    pero_chat_ui::assets::UiIcon::File
                } else {
                    pero_chat_ui::assets::UiIcon::Clock
                };
                div()
                    .id((prefix, start + index))
                    .w_full()
                    .px(chrome.geo(SPACE_12))
                    .py(chrome.geo(SPACE_8))
                    .flex()
                    .items_center()
                    .gap(chrome.geo(SPACE_8))
                    .when(browse, |card| card.py(chrome.geo(SPACE_12)).rounded(px(8.)))
                    .when(!selected, |card| card.hover(move |card| card.bg(chrome.palette.surface_hover)))
                    .when(selected, |card| card.bg(chrome.palette.accent_soft).text_color(chrome.palette.accent_text))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if browse { this.choose_result(kind, open_id.clone(), title.clone(), cx); } else { this.open_history(kind, open_id.clone(), title.clone(), cx); }
                    }))
                    .child(Icon::default().path(kind_icon.path()).text_color(chrome.palette.text_muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(chrome.geo(SPACE_4))
                            .child(div().whitespace_normal().child(question))
                            .when(!papers.is_empty(), |card| card.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).whitespace_normal().child(papers)))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(chrome.geo(SPACE_8))
                                    .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(status))
                                    .when_some(time, |row, time| row.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(time))),
                            ),
                    )
                    .when(!browse, |card| card.child(Icon::default().path(pero_chat_ui::assets::UiIcon::ChevronRight.path()).text_color(chrome.palette.text_muted)))
            }));
            groups.push(div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(div().text_color(chrome.palette.text_muted).child(heading)).child(surface).into_any_element());
        }
        div().flex().flex_col().gap(chrome.geo(SPACE_12)).children(groups).into_any_element()
    }
}
