//! Citation evidence beside Results and Programs, matching the web EvidencePanel.
use super::super::model::{
    evidence_match, evidence_request, read_evidence, EvidenceContext, EvidencePlace, EvidenceRead, QuoteFocus, WorkspaceTab,
};
use super::PaperWorkspace;
use gpui::{prelude::*, *};
use pero_theme::{action_button, ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, TYPE_HEADING};

/// A full-height side rail, or a block capped so the content above it stays usable.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EvidenceFrame {
    Rail,
    Stacked,
}

#[derive(Clone, Default)]
pub(super) struct EvidenceDesk {
    generation: u64,
    paper_id: String,
    quote: String,
    intent_id: String,
    passage_id: String,
    busy: bool,
    loaded: bool,
    failed: bool,
    note: Option<EvidenceContext>,
    choices: Vec<QuoteFocus>,
    total: usize,
    focus: Option<QuoteFocus>,
}

impl EvidenceDesk {
    pub(super) fn open(&self) -> bool {
        !self.paper_id.is_empty()
    }

    pub(super) fn clear(&mut self) {
        self.paper_id.clear();
        self.quote.clear();
        self.intent_id.clear();
        self.passage_id.clear();
        self.busy = false;
        self.loaded = false;
        self.failed = false;
        self.note = None;
        self.choices.clear();
        self.total = 0;
        self.focus = None;
    }
}

impl PaperWorkspace {
    pub(super) fn cite_in_panel(&self) -> bool {
        self.results_keep_list() || self.tab == WorkspaceTab::Programs || self.records_open
    }

    pub(super) fn close_evidence(&mut self, cx: &mut Context<Self>) {
        self.evidence.generation = self.evidence.generation.wrapping_add(1);
        self.evidence.clear();
        cx.notify();
    }

    /// Closes the reading-records sidebar and drops its evidence desk.
    /// Evidence opened on Results or Programs stays when records were already closed.
    pub(super) fn close_records(&mut self, cx: &mut Context<Self>) {
        if !self.records_open {
            return;
        }
        self.records_open = false;
        self.close_evidence(cx);
    }

    pub(super) fn toggle_records(&mut self, cx: &mut Context<Self>) {
        if self.records_open {
            self.close_records(cx);
            return;
        }
        self.records_open = true;
        if !self.revisions.loaded {
            self.load_revisions(cx);
        }
        cx.notify();
    }

    pub(super) fn inspect_citation(&mut self, id: String, quote: String, intent_id: String, passage_id: String, cx: &mut Context<Self>) {
        self.evidence.generation = self.evidence.generation.wrapping_add(1);
        let generation = self.evidence.generation;
        self.evidence.paper_id = id.clone();
        self.evidence.quote = quote.clone();
        self.evidence.intent_id = intent_id.clone();
        self.evidence.passage_id = passage_id.clone();
        self.evidence.busy = !quote.trim().is_empty();
        self.evidence.loaded = quote.trim().is_empty();
        self.evidence.failed = false;
        self.evidence.note = None;
        self.evidence.choices.clear();
        self.evidence.total = 0;
        self.evidence.focus = None;
        if quote.trim().is_empty() {
            cx.notify();
            return;
        }
        let Some(body) = evidence_request(&intent_id, &id, &quote, &passage_id) else {
            self.evidence.busy = false;
            self.evidence.loaded = true;
            self.evidence.failed = true;
            cx.notify();
            return;
        };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let located = cx
                .background_executor()
                .spawn(async move { apps.app_api("paper-agent", "POST", "/api/evidence", body).map_err(|error| error.to_string()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.evidence.generation != generation || this.evidence.paper_id != id {
                    return;
                }
                this.evidence.busy = false;
                this.evidence.loaded = true;
                let read = match &located {
                    Ok(bytes) => read_evidence(Ok(bytes.as_slice())),
                    Err(error) => read_evidence(Err(error.as_str())),
                };
                let EvidenceRead::Located(located) = read else {
                    this.evidence.failed = matches!(read, EvidenceRead::Failed);
                    cx.notify();
                    return;
                };
                this.evidence.failed = false;
                let note = Some(located.context.clone()).filter(|context: &EvidenceContext| {
                    context.page_only || !context.heading.is_empty() || !context.before.is_empty() || !context.quote.is_empty() || !context.after.is_empty()
                });
                match located.place {
                    EvidencePlace::One(focus) => {
                        this.evidence.focus = Some(focus.clone());
                        this.evidence.choices.clear();
                        this.evidence.total = 0;
                        this.evidence.note = note;
                        if !passage_id.is_empty() {
                            this.open_evidence_focus(focus, cx);
                            return;
                        }
                    }
                    EvidencePlace::Choices(choices) => {
                        this.evidence.focus = None;
                        this.evidence.total = choices.total;
                        this.evidence.choices = choices.places;
                        this.evidence.note = note;
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn open_evidence_focus(&mut self, focus: QuoteFocus, cx: &mut Context<Self>) {
        let id = self.evidence.paper_id.clone();
        if id.is_empty() {
            return;
        }
        let quote = self.evidence.quote.clone();
        self.evidence.clear();
        let record = self.record.clone();
        self.open_saved_paper(id, cx);
        self.record = record;
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = focus.page;
            reading.focus_span = Some((focus.page, focus.start, focus.end));
            reading.focus_regions = focus.rects;
            reading.focus_quote = (!quote.trim().is_empty()).then_some(quote);
        }
        cx.notify();
    }

    pub(super) fn open_evidence_source(&mut self, cx: &mut Context<Self>) {
        if let Some(focus) = self.evidence.focus.clone() {
            self.open_evidence_focus(focus, cx);
            return;
        }
        let id = self.evidence.paper_id.clone();
        if id.is_empty() {
            return;
        }
        let quote = self.evidence.quote.clone();
        self.evidence.clear();
        let record = self.record.clone();
        self.open_saved_paper(id, cx);
        self.record = record;
        if let Some(reading) = self.reading.as_mut() {
            reading.focus_quote = (!quote.trim().is_empty()).then_some(quote);
        }
        cx.notify();
    }

    pub(super) fn evidence_panel(&self, frame: EvidenceFrame, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.evidence.open() {
            return None;
        }
        let paper = self.library.papers.iter().find(|paper| paper.id == self.evidence.paper_id);
        let title = paper.map(|paper| paper.title.as_str()).unwrap_or("");
        let source = paper.map(|paper| paper.source.as_str()).unwrap_or("");
        let note = self.evidence.note.clone();
        let choices = self.evidence.choices.clone();
        let choice_total = self.evidence.total;
        let busy = self.evidence.busy;
        let loaded = self.evidence.loaded;
        let failed = self.evidence.failed;
        let has_focus = self.evidence.focus.is_some();
        let stacked = frame == EvidenceFrame::Stacked;
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .id("paper-evidence-panel")
                .flex()
                .flex_col()
                .min_h_0()
                .overflow_y_scroll()
                .bg(chrome.palette.surface)
                .when(stacked, |el| el.w_full().max_h(relative(0.45)).flex_shrink(1.).border_t_1().border_color(chrome.palette.border))
                .when(!stacked, |el| el.w(px(320.)).h_full().flex_shrink_0().border_l_1().border_color(chrome.palette.border))
                .px(chrome.geo(SPACE_12))
                .py(chrome.geo(SPACE_16))
                .gap(chrome.geo(SPACE_8))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(chrome.geo(SPACE_8))
                        .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.evidence.title")))
                        .child(action_button("paper-evidence-panel-close", self.t("paper.evidence.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.close_evidence(cx)))),
                )
                .when(!title.is_empty(), |el| el.child(div().whitespace_normal().child(title.to_string())))
                .when(!source.is_empty(), |el| el.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(source.to_string())))
                .when(busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.loading"))))
                .when(!busy && failed, |el| el.child(div().text_color(chrome.palette.error).child(self.t("paper.evidence.failed"))))
                .when(!busy && loaded, |el| {
                    let missing = !failed && note.is_none() && choices.is_empty() && !has_focus;
                    el.when_some(note, |el, note| {
                        let page_only = note.page_only;
                        let heading = note.heading.clone();
                        let before = note.before.clone();
                        let quote = note.quote.clone();
                        let after = note.after.clone();
                        let show_quote = !before.is_empty() || !quote.is_empty() || !after.is_empty();
                        el.child(
                            div()
                                .text_size(chrome.text(TYPE_CAPTION))
                                .text_color(chrome.palette.text_muted)
                                .child(if heading.is_empty() {
                                    self.t("paper.evidence.exact").to_string()
                                } else {
                                    format!("{} / {}", self.t("paper.evidence.exact"), heading)
                                }),
                        )
                        .when(show_quote, |el| {
                            el.child(
                                div()
                                    .whitespace_normal()
                                    .when(!before.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(before.clone())))
                                    .when(!quote.is_empty(), |el| el.child(div().bg(chrome.palette.accent_soft).text_color(chrome.palette.accent_text).child(quote.clone())))
                                    .when(!after.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(after.clone()))),
                            )
                        })
                        .when(page_only, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.evidence.page_only"))))
                    })
                    .when(missing, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.evidence.missing"))))
                })
                .when(!choices.is_empty(), |el| {
                    let region = choices.iter().any(evidence_match);
                    el.child(div().text_color(chrome.palette.text_muted).child(self.t(if region { "paper.evidence.region" } else { "paper.evidence.choose" })))
                        .when(choice_total > choices.len(), |el| {
                            el.child(
                                div().text_color(chrome.palette.text_muted).child(
                                    self.t("paper.evidence.more")
                                        .replace("{shown}", &choices.len().to_string())
                                        .replace("{total}", &choice_total.to_string()),
                                ),
                            )
                        })
                        .children(choices.into_iter().enumerate().map(|(index, focus)| {
                            let page = focus.page;
                            let matched = evidence_match(&focus);
                            action_button(
                                ("paper-evidence-panel-choice", index),
                                self.t(if matched { "paper.evidence.match" } else { "paper.evidence.page" })
                                    .replace("{n}", &page.to_string())
                                    .replace("{m}", &(index + 1).to_string()),
                                ActionKind::Ghost,
                                chrome,
                                cx,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| this.open_evidence_focus(focus.clone(), cx)))
                        }))
                })
                .when(self.evidence.choices.is_empty() && !busy, |el| {
                    el.child(
                        action_button("paper-evidence-read", self.t("paper.evidence.read"), ActionKind::Primary, chrome, cx)
                            .on_click(cx.listener(|this, _, _, cx| this.open_evidence_source(cx))),
                    )
                })
                .into_any_element(),
        )
    }
}
