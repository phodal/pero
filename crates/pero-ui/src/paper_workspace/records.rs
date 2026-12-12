//! Saved research revisions on the results screen.
use gpui::{prelude::*, *};
use gpui_kit::component::{input::{Textarea, TextareaState}, Disableable};
use pero_theme::{empty_state, feedback, feedback_actions, list_row, list_surface, ActionKind, Chrome, SPACE_8, SPACE_12, action_button};

use super::super::model::report_path;
use super::super::research_record::{cited_report, parse_attempt_list, parse_dataset_catalog, parse_record_list, parse_saved_revision, parse_source_impact, record_attempts_request, record_create_request, record_datasets_request, record_impact_request, record_list_request, record_read_request, record_save_versions, record_select_request, revision_includes, AttemptRef, CitedReport, DataPin, DatasetChoice, EvidenceLink, EvidenceStance, LocalReview, Screening, ScreeningChoice, SourceImpact};
use super::PaperWorkspace;

struct PaperChoice {
    paper_id: String,
    decision: Screening,
    reason: Entity<TextareaState>,
}

struct DraftLink {
    paper_id: String,
    report_id: String,
    html: bool,
    stance: EvidenceStance,
    note: Entity<TextareaState>,
}

pub(super) struct RevisionDesk {
    pub(super) loaded: bool,
    pub(super) ticket: u64,
    pub(super) busy: bool,
    pub(super) error: Option<String>,
    pub(super) message: Option<String>,
    items: Vec<super::super::research_record::ResearchRevision>,
    opened: Option<super::super::research_record::ResearchRevision>,
    editing: bool,
    parent_id: String,
    question: Entity<TextareaState>,
    scope: Entity<TextareaState>,
    inclusion: Entity<TextareaState>,
    exclusion: Entity<TextareaState>,
    review: Option<LocalReview>,
    review_note: Entity<TextareaState>,
    choices: Vec<PaperChoice>,
    drafts: Vec<DraftLink>,
    citations: Vec<CitedReport>,
    citations_ready: bool,
    citations_busy: bool,
    citations_error: Option<String>,
    chosen: Vec<AttemptRef>,
    available: Option<Vec<AttemptRef>>,
    attempts_busy: bool,
    impact: Option<SourceImpact>,
    reread: Vec<String>,
    datasets: Option<Vec<DatasetChoice>>,
    pins: Vec<(String, String)>,
    datasets_busy: bool,
    pub(super) watch_open: bool,
    pub(super) watch: Option<super::super::research_record::ResearchWatch>,
    pub(super) watch_busy: bool,
    pub(super) watch_record: String,
    pub(super) watch_ticket: u64,
    pub(super) handoff_notes: bool,
}

impl RevisionDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        Self {
            loaded: false,
            ticket: 0,
            busy: false,
            error: None,
            message: None,
            items: Vec::new(),
            opened: None,
            editing: false,
            parent_id: String::new(),
            question: cx.new(|cx| TextareaState::new(window, cx)),
            scope: cx.new(|cx| TextareaState::new(window, cx)),
            inclusion: cx.new(|cx| TextareaState::new(window, cx)),
            exclusion: cx.new(|cx| TextareaState::new(window, cx)),
            review: None,
            review_note: cx.new(|cx| TextareaState::new(window, cx)),
            choices: Vec::new(),
            drafts: Vec::new(),
            citations: Vec::new(),
            citations_ready: false,
            citations_busy: false,
            citations_error: None,
            chosen: Vec::new(),
            available: None,
            attempts_busy: false,
            impact: None,
            reread: Vec::new(),
            datasets: None,
            pins: Vec::new(),
            datasets_busy: false,
            watch_open: false,
            watch: None,
            watch_busy: false,
            watch_record: String::new(),
            watch_ticket: 0,
            handoff_notes: false,
        }
    }
}

impl PaperWorkspace {
    pub(super) fn load_revisions(&mut self, cx: &mut Context<Self>) {
        self.load_query_links(cx);
        if self.revisions.busy {
            return;
        }
        self.revisions.busy = true;
        self.revisions.error = None;
        self.revisions.ticket = self.revisions.ticket.wrapping_add(1);
        let ticket = self.revisions.ticket;
        let body = record_list_request();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/record", body).map_err(|error| error.to_string())?;
                parse_record_list(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                this.revisions.busy = false;
                this.revisions.loaded = true;
                match loaded {
                    Ok(items) => this.revisions.items = items,
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn revision_panel(&self, paper_id: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        let opened = self.revisions.opened.clone().filter(|record| revision_includes(record, paper_id));
        let items = self.revisions.items.iter().filter(|record| revision_includes(record, paper_id)).cloned().collect::<Vec<_>>();
        let seed = paper_id.map(str::to_string);
        let form = self.revisions.editing.then(|| self.revision_form(cx));
        let listed = (!items.is_empty()).then(|| self.revision_list(&items, cx));
        let detail = opened.as_ref().map(|record| self.opened_revision(record, cx));
        let failure = self.revisions.error.clone().map(|error| self.revision_error(error, cx));
        let queries = self.query_panel(paper_id, cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .child(div().text_size(chrome.text(pero_theme::TYPE_HEADING)).child(self.t("paper.record.heading")))
            .child(queries)
            .when(self.revisions.busy && !self.revisions.loaded, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.loading"))))
            .when_some(failure, |el, failure| el.child(failure))
            .when_some(self.revisions.message.clone(), |el, message| el.child(div().text_color(chrome.palette.text_muted).child(message)))
            .when(!self.revisions.editing, |el| {
                el.child(action_button("paper-record-new", self.t("paper.record.new"), ActionKind::Primary, chrome, cx).disabled(self.revisions.busy || self.library.papers.is_empty()).on_click(cx.listener(move |this, _, window, cx| this.begin_revision(None, seed.clone(), window, cx))))
            })
            .when_some(form, |el, form| el.child(form))
            .when_some(listed, |el, listed| el.child(listed))
            .when(self.revisions.loaded && items.is_empty() && self.revisions.error.is_none(), |el| el.child(empty_state(self.t("paper.record.empty"), None, chrome)))
            .when_some(detail, |el, detail| el.child(detail))
            .into_any_element()
    }

    fn revision_error(&self, error: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        feedback("paper-record-error", self.t("paper.record.failed"), error, pero_theme::FeedbackKind::Error, chrome)
            .child(feedback_actions(
                [action_button("paper-record-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx).disabled(self.revisions.busy).on_click(cx.listener(|this, _, _, cx| this.load_revisions(cx))).into_any_element()],
                chrome,
            ))
            .into_any_element()
    }

    fn revision_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let papers = self.revision_papers();
        let rows = papers.iter().enumerate().map(|(index, id)| self.revision_paper(index, id, cx)).collect::<Vec<_>>();
        let citation_retry = self.revisions.citations_error.clone().map(|error| self.citation_retry(error, cx));
        let attempts = self.attempt_rows(cx);
        let datasets = self.dataset_rows(cx);
        let review_label = self.revisions.review.map(|decision| self.t(decision.key())).unwrap_or_else(|| self.t("paper.record.review.none"));
        let ready = self.revision_body(cx).is_ok();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().child(self.t(if self.revisions.parent_id.is_empty() { "paper.record.new" } else { "paper.record.revise" })))
            .child(self.revision_field("paper.record.question", &self.revisions.question, chrome))
            .child(self.revision_field("paper.record.scope", &self.revisions.scope, chrome))
            .child(self.revision_field("paper.record.include", &self.revisions.inclusion, chrome))
            .child(self.revision_field("paper.record.exclude", &self.revisions.exclusion, chrome))
            .when(self.revisions.citations_busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.evidence_loading"))))
            .when_some(citation_retry, |el, retry| el.child(retry))
            .child(div().child(self.t("paper.record.papers")))
            .children(rows)
            .child(div().child(self.t("paper.record.attempts")))
            .children(attempts)
            .child(div().child(self.t("paper.record.data")))
            .children(datasets)
            .child(div().child(self.t("paper.record.review")))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.review.local")))
            .child(action_button("paper-record-review", review_label, ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.cycle_review(cx))))
            .when(self.revisions.review.is_some(), |el| el.child(self.revision_field("paper.record.review.note", &self.revisions.review_note, chrome)))
            .child(
                div()
                    .flex()
                    .gap(chrome.geo(SPACE_8))
                    .child(action_button("paper-record-save", self.t(if self.revisions.busy { "paper.record.saving" } else { "paper.record.save" }), ActionKind::Primary, chrome, cx).disabled(!ready || self.revisions.busy).on_click(cx.listener(|this, _, _, cx| this.save_revision(cx))))
                    .child(action_button("paper-record-cancel", self.t("paper.record.cancel"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.busy).on_click(cx.listener(|this, _, _, cx| {
                        this.revisions.editing = false;
                        cx.notify();
                    }))),
            )
            .into_any_element()
    }

    fn revision_field(&self, key: &str, state: &Entity<TextareaState>, chrome: Chrome) -> AnyElement {
        div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(div().child(self.t(key))).child(Textarea::new(state).h(px(72.)).w_full()).into_any_element()
    }

    fn revision_papers(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.library.papers.iter().map(|paper| paper.id.clone()).collect();
        for choice in &self.revisions.choices {
            if !ids.iter().any(|id| id == &choice.paper_id) {
                ids.push(choice.paper_id.clone());
            }
        }
        ids
    }

    fn revision_paper(&self, index: usize, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let evidence = self.revisions.choices.iter().any(|choice| choice.paper_id == id).then(|| self.paper_evidence(index, id, cx)).unwrap_or_default();
        let chrome = Chrome::from_app(cx);
        let selected = self.revisions.choices.iter().find(|choice| choice.paper_id == id);
        let decision = selected.map(|choice| choice.decision);
        let reason = selected.map(|choice| choice.reason.clone());
        let paper_id = id.to_string();
        let title = self.paper_title(id);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                list_row(("paper-record-paper", index), title, None, None, decision.is_some(), None, chrome).when(self.revisions.choices.len() < 32 || decision.is_some(), |row| {
                    row.cursor_pointer().on_click(cx.listener(move |this, _, window, cx| this.toggle_revision_paper(paper_id.clone(), window, cx)))
                }),
            )
            .when_some(decision, |el, decision| {
                let paper_id = id.to_string();
                el.child(action_button(("paper-record-decision", index), self.t(decision.key()), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(choice) = this.revisions.choices.iter_mut().find(|choice| choice.paper_id == paper_id) {
                        choice.decision = choice.decision.next();
                    }
                    cx.notify();
                })))
            })
            .when_some(reason, |el, reason| el.child(self.revision_field("paper.record.reason", &reason, chrome)))
            .children(evidence)
            .into_any_element()
    }

    fn paper_evidence(&self, paper_index: usize, paper_id: &str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        for (index, draft) in self.revisions.drafts.iter().enumerate() {
            if draft.paper_id == paper_id {
                rows.push(self.draft_row(paper_index, index, draft, cx));
            }
        }
        if self.revisions.drafts.len() < 64 {
            rows.push(self.add_evidence_button(paper_index, paper_id, cx));
        }
        rows
    }

    fn draft_row(&self, paper_index: usize, index: usize, draft: &DraftLink, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let label = self.report_label(draft);
        let report_id = draft.report_id.clone();
        let html = draft.html;
        let stance = draft.stance;
        let note = draft.note.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(action_button(("paper-record-evidence-report", paper_index * 64 + index), label, ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.cycle_evidence_report(index, report_id.clone(), html, cx))))
            .when(!draft.report_id.is_empty(), |el| el.child(action_button(("paper-record-evidence-stance", paper_index * 64 + index), self.t(stance.key()), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.cycle_evidence_stance(index, cx)))))
            .child(self.revision_field("paper.record.conditions", &note, chrome))
            .child(action_button(("paper-record-evidence-remove", paper_index * 64 + index), self.t("paper.record.remove_evidence"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                if index < this.revisions.drafts.len() {
                    this.revisions.drafts.remove(index);
                }
                cx.notify();
            })))
            .into_any_element()
    }

    fn add_evidence_button(&self, paper_index: usize, paper_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let paper_id = paper_id.to_string();
        action_button(("paper-record-evidence-add", paper_index), self.t("paper.record.add_evidence"), ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(move |this, _, window, cx| this.add_evidence(paper_id.clone(), window, cx)))
            .into_any_element()
    }

    fn citation_retry(&self, error: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        feedback("paper-record-citations", self.t("paper.record.evidence_failed"), error, pero_theme::FeedbackKind::Error, chrome)
            .child(feedback_actions(
                [action_button("paper-record-citations-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx).disabled(self.revisions.citations_busy).on_click(cx.listener(|this, _, _, cx| {
                    this.revisions.citations_ready = false;
                    this.load_citations(cx);
                })).into_any_element()],
                chrome,
            ))
            .into_any_element()
    }

    fn revision_list(&self, items: &[super::super::research_record::ResearchRevision], cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        list_surface(chrome)
            .children(items.iter().enumerate().map(|(index, item)| {
                let id = item.id.clone();
                let trailing = if item.parent_id.is_empty() { item.created_at.clone() } else { format!("{} · {}", item.created_at, self.t("paper.record.revised")) };
                list_row(("paper-record", index), item.question.clone(), Some(SharedString::from(trailing)).filter(|value| !value.is_empty()), None, self.revisions.opened.as_ref().is_some_and(|opened| opened.id == item.id), None, chrome)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_revision(id.clone(), cx)))
            }))
            .into_any_element()
    }

    fn opened_revision(&self, record: &super::super::research_record::ResearchRevision, cx: &mut Context<Self>) -> AnyElement {
        let decisions = record.decisions.iter().enumerate().map(|(index, decision)| self.saved_decision(index, decision, cx)).collect::<Vec<_>>();
        let evidence = record.evidence.iter().enumerate().map(|(index, link)| self.revision_evidence(index, link, cx)).collect::<Vec<_>>();
        let attempts = record.attempts.iter().enumerate().map(|(index, attempt)| self.revision_attempt(record.id.as_str(), index, attempt, cx)).collect::<Vec<_>>();
        let handoff = record.attempts.iter().any(|attempt| attempt.handoff).then(|| self.handoff_confirm(cx));
        let selections = record.selections.iter().enumerate().map(|(index, selection)| self.revision_selection(index, selection, cx)).collect::<Vec<_>>();
        let versions = record.data_versions.iter().enumerate().map(|(index, pin)| self.saved_data_version(index, pin, cx)).collect::<Vec<_>>();
        let impact = self.revisions.impact.clone().filter(|impact| impact.record_id == record.id).map(|impact| self.impact_panel(&impact, cx));
        let saved_report = self.saved_source_report(cx);
        let watch = self.watch_panel(&record.id, cx);
        let chrome = Chrome::from_app(cx);
        let id = record.id.clone();
        let check_id = id.clone();
        let export_id = id.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(pero_theme::TYPE_HEADING)).child(record.question.clone()))
            .child(div().whitespace_normal().child(record.scope.clone()))
            .child(div().child(self.t("paper.record.inclusion")))
            .child(div().whitespace_normal().child(record.inclusion.clone()))
            .child(div().child(self.t("paper.record.exclusion")))
            .child(div().whitespace_normal().child(record.exclusion.clone()))
            .children(decisions)
            .when(!evidence.is_empty(), |el| el.child(div().child(self.t("paper.record.evidence"))).children(evidence))
            .when_some(saved_report, |el, saved_report| el.child(saved_report))
            .when_some(record.review.clone(), |el, (decision, note)| el.child(div().whitespace_normal().child(format!("{} — {note}", self.t(decision.key())))).child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.review.local"))))
            .when(!attempts.is_empty(), |el| el.child(div().child(self.t("paper.record.attempts"))).children(attempts))
            .when_some(handoff, |el, handoff| el.child(handoff))
            .when(!selections.is_empty(), |el| el.child(div().child(self.t("paper.record.selections"))).children(selections))
            .when(!versions.is_empty(), |el| el.child(div().child(self.t("paper.record.data"))).children(versions))
            .child(
                div()
                    .flex()
                    .gap(chrome.geo(SPACE_8))
                    .child(action_button("paper-record-revise", self.t("paper.record.revise"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.busy || self.revisions.editing).on_click(cx.listener(move |this, _, window, cx| this.begin_revision(Some(id.clone()), None, window, cx))))
                    .child(action_button("paper-record-impact", self.t("paper.record.impact.check"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.busy).on_click(cx.listener(move |this, _, _, cx| this.check_impact(check_id.clone(), cx))))
                    .child(action_button("paper-record-export", self.t("paper.record.export"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.busy).on_click(cx.listener(move |this, _, _, cx| this.export_references(export_id.clone(), cx)))),
            )
            .when_some(impact, |el, impact| el.child(impact))
            .child(watch)
            .into_any_element()
    }

    fn saved_decision(&self, index: usize, decision: &ScreeningChoice, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let title = self.paper_title(&decision.paper_id);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-record-decision-saved", index), title, Some(SharedString::from(self.t(decision.decision.key()))), None, false, None, chrome))
            .child(div().whitespace_normal().child(decision.reason.clone()))
            .into_any_element()
    }

    fn revision_attempt(&self, record_id: &str, index: usize, attempt: &AttemptRef, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let saved = record_id.to_string();
        let item_id = attempt.item_id.clone();
        let attempt_id = attempt.attempt_id.clone();
        let handoff = attempt.handoff;
        let open = attempt.clone();
        div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(list_row(("paper-record-attempt", index), attempt.label.clone(), None, None, false, None, chrome)).child(action_button(("paper-record-open-attempt", index), self.t("paper.record.open_attempt"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_attempt_result(open.clone(), cx)))).when(handoff, |el| el.child(action_button(("paper-record-handoff", index), self.t("paper.record.handoff"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.busy || !self.revisions.handoff_notes).on_click(cx.listener(move |this, _, _, cx| this.export_handoff(saved.clone(), item_id.clone(), attempt_id.clone(), cx))))).into_any_element()
    }

    fn handoff_confirm(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        list_row("paper-record-handoff-notes", self.t("paper.record.handoff.confirm"), None, None, self.revisions.handoff_notes, None, chrome)
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.revisions.handoff_notes = !this.revisions.handoff_notes;
                cx.notify();
            }))
            .into_any_element()
    }

    fn revision_evidence(&self, index: usize, link: &EvidenceLink, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let title = self.paper_title(&link.paper_id);
        let report_id = link.report_id.clone();
        let html_report = report_id.clone();
        let missing = report_id.is_empty();
        let html = link.html;
        let report_title = self.library.reports.iter().find(|report| report.id == link.report_id).map(|report| report.title.clone()).unwrap_or_else(|| self.t("paper.record.open_report").to_string());
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-record-evidence", index), title, Some(SharedString::from(self.t(link.stance.key()))), None, false, None, chrome))
            .child(div().whitespace_normal().child(link.note.clone()))
            .when(!missing && html, |el| el.child(action_button(("paper-record-html-report", index), self.t("paper.record.html_report"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.load_saved_source_report(html_report.clone(), cx)))))
            .when(!missing && !html, |el| el.child(action_button(("paper-record-report", index), report_title.clone(), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_report(report_id.clone(), report_title.clone(), cx)))))
            .when(missing, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.no_evidence"))))
            .into_any_element()
    }

    fn revision_selection(&self, index: usize, selection: &super::super::research_record::RereadSelection, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_color(chrome.palette.text_muted).child(selection.created_at.clone()))
            .children(selection.paper_ids.iter().enumerate().map(|(paper_index, id)| {
                let id = id.clone();
                let title = self.paper_title(&id);
                action_button(("paper-record-reread", index * 32 + paper_index), title, ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx)))
            }))
            .into_any_element()
    }

    fn paper_title(&self, id: &str) -> String {
        self.library.papers.iter().find(|paper| paper.id == id).map(|paper| paper.title.clone()).filter(|title| !title.is_empty()).unwrap_or_else(|| self.t("paper.record.missing").to_string())
    }

    fn begin_revision(&mut self, parent: Option<String>, seed: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let opened = parent.as_ref().and_then(|id| self.revisions.opened.clone().filter(|record| record.id == *id));
        self.revisions.editing = true;
        self.revisions.error = None;
        self.revisions.message = None;
        self.revisions.parent_id = opened.as_ref().map(|record| record.id.clone()).unwrap_or_default();
        let question = opened.as_ref().map(|record| record.question.clone()).unwrap_or_default();
        let scope = opened.as_ref().map(|record| record.scope.clone()).unwrap_or_default();
        let inclusion = opened.as_ref().map(|record| record.inclusion.clone()).unwrap_or_default();
        let exclusion = opened.as_ref().map(|record| record.exclusion.clone()).unwrap_or_default();
        self.revisions.question.update(cx, |state, cx| state.set_value(question, window, cx));
        self.revisions.scope.update(cx, |state, cx| state.set_value(scope, window, cx));
        self.revisions.inclusion.update(cx, |state, cx| state.set_value(inclusion, window, cx));
        self.revisions.exclusion.update(cx, |state, cx| state.set_value(exclusion, window, cx));
        self.revisions.review = None;
        self.revisions.review_note.update(cx, |state, cx| state.set_value(String::new(), window, cx));
        let drafts = opened.as_ref().map(|record| record.evidence.clone()).unwrap_or_default();
        self.revisions.chosen = opened.as_ref().map(|record| record.attempts.clone()).unwrap_or_default();
        self.revisions.available = None;
        self.revisions.datasets = None;
        self.revisions.datasets_busy = false;
        self.revisions.pins = opened.as_ref().map(|record| record.data_versions.iter().map(|pin| (pin.dataset_id.clone(), pin.version_id.clone())).collect()).unwrap_or_default();
        self.revisions.choices = opened
            .map(|record| record.decisions.into_iter().map(|decision| PaperChoice { paper_id: decision.paper_id, decision: decision.decision, reason: cx.new(|cx| TextareaState::new(window, cx).default_value(decision.reason)) }).collect())
            .unwrap_or_default();
        if parent.is_none() {
            if let Some(id) = seed.filter(|id| super::super::model::is_identity(id)) {
                if self.revisions.choices.len() < 32 && !self.revisions.choices.iter().any(|choice| choice.paper_id == id) {
                    self.revisions.choices.push(PaperChoice { paper_id: id, decision: Screening::Pending, reason: cx.new(|cx| TextareaState::new(window, cx)) });
                }
            }
        }
        self.revisions.drafts = drafts.into_iter().map(|link| DraftLink { paper_id: link.paper_id, report_id: link.report_id, html: link.html, stance: link.stance, note: cx.new(|cx| TextareaState::new(window, cx).default_value(link.note)) }).collect();
        self.load_citations(cx);
        cx.notify();
    }

    fn toggle_revision_paper(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.revisions.choices.iter().position(|choice| choice.paper_id == id) {
            self.revisions.choices.remove(index);
            self.revisions.drafts.retain(|draft| draft.paper_id != id);
            self.revisions.chosen.retain(|attempt| attempt.paper_id != id);
            self.revisions.available = None;
        } else if self.revisions.choices.len() < 32 {
            self.revisions.available = None;
            self.revisions.choices.push(PaperChoice { paper_id: id, decision: Screening::Pending, reason: cx.new(|cx| TextareaState::new(window, cx)) });
        }
        cx.notify();
    }

    fn cycle_review(&mut self, cx: &mut Context<Self>) {
        self.revisions.review = match self.revisions.review {
            None => Some(LocalReview::NeedsReview),
            Some(LocalReview::NeedsReview) => Some(LocalReview::Accepted),
            Some(LocalReview::Accepted) => Some(LocalReview::Rejected),
            Some(LocalReview::Rejected) => None,
        };
        cx.notify();
    }

    fn revision_body(&self, cx: &App) -> Result<Vec<u8>, &'static str> {
        let choices = self.revisions.choices.iter().map(|choice| ScreeningChoice { paper_id: choice.paper_id.clone(), decision: choice.decision, reason: choice.reason.read(cx).value().to_string() }).collect::<Vec<_>>();
        let evidence = self.revisions.drafts.iter().map(|draft| EvidenceLink {
            paper_id: draft.paper_id.clone(),
            report_id: draft.report_id.clone(),
            html: draft.html && !draft.report_id.is_empty(),
            stance: if draft.report_id.is_empty() { EvidenceStance::Gap } else { draft.stance },
            note: draft.note.read(cx).value().to_string(),
        }).collect::<Vec<_>>();
        let attempts = self.revisions.chosen.clone();
        let parent = (!self.revisions.parent_id.is_empty()).then_some(self.revisions.parent_id.as_str());
        let note = self.revisions.review_note.read(cx).value().to_string();
        let review = self.revisions.review.map(|decision| (decision, note.as_str()));
        record_create_request(parent, &self.revisions.question.read(cx).value(), &self.revisions.scope.read(cx).value(), &self.revisions.inclusion.read(cx).value(), &self.revisions.exclusion.read(cx).value(), &choices, &evidence, &attempts, review)
    }

    fn save_revision(&mut self, cx: &mut Context<Self>) {
        if self.revisions.busy {
            return;
        }
        let body = match self.revision_body(cx) {
            Ok(body) => body,
            Err(key) => {
                self.revisions.error = Some(self.t(key).to_string());
                cx.notify();
                return;
            }
        };
        let pinned = self.revisions.datasets.is_some();
        let body = if pinned {
            match record_save_versions(&body, &self.revisions.pins) {
                Ok(body) => body,
                Err(key) => {
                    self.revisions.error = Some(self.t(key).to_string());
                    cx.notify();
                    return;
                }
            }
        } else {
            body
        };
        self.revisions.busy = true;
        self.revisions.error = None;
        self.revisions.ticket = self.revisions.ticket.wrapping_add(1);
        let ticket = self.revisions.ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                let bytes = if pinned {
                    apps.research_assets("paper-agent", body).map_err(|error| error.to_string())?
                } else {
                    apps.app_api("paper-agent", "POST", "/api/research/record", body).map_err(|error| error.to_string())?
                };
                parse_saved_revision(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                this.revisions.busy = false;
                match saved {
                    Ok(record) => {
                        this.revisions.items.retain(|item| item.id != record.id);
                        this.revisions.items.insert(0, record.clone());
                        this.revisions.opened = Some(record);
                        this.revisions.impact = None;
                        this.revisions.reread.clear();
                        this.revisions.editing = false;
                        this.revisions.message = Some(this.t("paper.record.saved").to_string());
                    }
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn attempt_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chrome = Chrome::from_app(cx);
        let mut rows = vec![action_button("paper-record-find-attempts", self.t("paper.record.find_attempts"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.attempts_busy || self.revisions.busy || self.revisions.choices.is_empty()).on_click(cx.listener(|this, _, _, cx| this.find_attempts(cx))).into_any_element()];
        if self.revisions.available.as_ref().is_some_and(|attempts| attempts.is_empty()) {
            rows.push(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.no_attempts")).into_any_element());
        }
        let shown = self.revisions.available.clone().unwrap_or_else(|| self.revisions.chosen.clone());
        for (index, attempt) in shown.iter().enumerate() {
            let selected = self.revisions.chosen.iter().any(|item| item.item_id == attempt.item_id && item.attempt_id == attempt.attempt_id);
            let attempt = attempt.clone();
            let row = list_row(("paper-record-attempt-choice", index), attempt.label.clone(), None, None, selected, None, chrome);
            rows.push(if selected || self.revisions.chosen.len() < 32 {
                row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.toggle_attempt(attempt.clone(), cx))).into_any_element()
            } else {
                row.into_any_element()
            });
        }
        rows
    }

    fn find_attempts(&mut self, cx: &mut Context<Self>) {
        if self.revisions.attempts_busy || self.revisions.busy || self.revisions.choices.is_empty() {
            return;
        }
        let papers: Vec<String> = self.revisions.choices.iter().map(|choice| choice.paper_id.clone()).collect();
        let Ok(body) = record_attempts_request(&papers) else { return };
        self.revisions.attempts_busy = true;
        self.revisions.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/record", body).map_err(|error| error.to_string())?;
                parse_attempt_list(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.revisions.attempts_busy = false;
                match loaded {
                    Ok(attempts) => this.revisions.available = Some(attempts),
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn toggle_attempt(&mut self, attempt: AttemptRef, cx: &mut Context<Self>) {
        if let Some(index) = self.revisions.chosen.iter().position(|item| item.item_id == attempt.item_id && item.attempt_id == attempt.attempt_id) {
            self.revisions.chosen.remove(index);
        } else if self.revisions.chosen.len() < 32 {
            self.revisions.chosen.push(attempt);
        }
        cx.notify();
    }

    fn load_citations(&mut self, cx: &mut Context<Self>) {
        if self.revisions.citations_busy || self.revisions.citations_ready {
            return;
        }
        let paths: Vec<String> = self.library.reports.iter().filter_map(|report| report_path(&report.id)).collect();
        self.revisions.citations_busy = true;
        self.revisions.citations_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let mut reports = Vec::new();
                for path in paths {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    reports.push(cited_report(&bytes)?);
                }
                Ok::<Vec<CitedReport>, String>(reports)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.revisions.citations_busy = false;
                match loaded {
                    Ok(reports) => {
                        this.revisions.citations = reports;
                        this.revisions.citations_ready = true;
                    }
                    Err(error) => this.revisions.citations_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn report_label(&self, draft: &DraftLink) -> String {
        if draft.report_id.is_empty() {
            return self.t("paper.record.gap_option").to_string();
        }
        if let Some(report) = self.revisions.citations.iter().find(|report| report.id == draft.report_id) {
            return report.title.clone();
        }
        if draft.html {
            return self.t("paper.record.html_report").to_string();
        }
        self.library.reports.iter().find(|report| report.id == draft.report_id).map(|report| report.title.clone()).filter(|title| !title.is_empty()).unwrap_or_else(|| self.t("paper.record.unavailable_report").to_string())
    }

    fn report_options(&self, paper_id: &str, current: &str, html: bool) -> Vec<(String, bool)> {
        let mut options = vec![(String::new(), false)];
        if self.revisions.citations_ready {
            for report in &self.revisions.citations {
                if report.papers.iter().any(|id| id == paper_id) && !options.iter().any(|(id, _)| id == &report.id) {
                    options.push((report.id.clone(), false));
                }
            }
        }
        if !current.is_empty() && !options.iter().any(|(id, _)| id == current) {
            options.push((current.to_string(), html));
        }
        options
    }

    fn cycle_evidence_report(&mut self, index: usize, current: String, html: bool, cx: &mut Context<Self>) {
        let Some(paper_id) = self.revisions.drafts.get(index).map(|draft| draft.paper_id.clone()) else { return };
        let options = self.report_options(&paper_id, &current, html);
        let pos = options.iter().position(|(id, _)| id == &current).unwrap_or(0);
        let next = options[(pos + 1) % options.len()].clone();
        if let Some(draft) = self.revisions.drafts.get_mut(index) {
            draft.report_id = next.0;
            draft.html = next.1;
            if draft.report_id.is_empty() {
                draft.stance = EvidenceStance::Gap;
            }
        }
        cx.notify();
    }

    fn cycle_evidence_stance(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(draft) = self.revisions.drafts.get_mut(index) {
            if !draft.report_id.is_empty() {
                draft.stance = draft.stance.next();
            }
        }
        cx.notify();
    }

    fn add_evidence(&mut self, paper_id: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.revisions.drafts.len() >= 64 || !self.revisions.choices.iter().any(|choice| choice.paper_id == paper_id) {
            return;
        }
        self.revisions.drafts.push(DraftLink { paper_id, report_id: String::new(), html: false, stance: EvidenceStance::Gap, note: cx.new(|cx| TextareaState::new(window, cx)) });
        cx.notify();
    }

    fn open_revision(&mut self, id: String, cx: &mut Context<Self>) {
        if self.revisions.busy {
            return;
        }
        let Some(body) = record_read_request(&id) else { return };
        self.close_saved_source_report();
        self.revisions.busy = true;
        self.revisions.error = None;
        self.revisions.ticket = self.revisions.ticket.wrapping_add(1);
        let ticket = self.revisions.ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/record", body).map_err(|error| error.to_string())?;
                parse_saved_revision(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                this.revisions.busy = false;
                match loaded {
                    Ok(record) => {
                        let same = this.revisions.opened.as_ref().is_some_and(|opened| opened.id == record.id);
                        if !same {
                            this.revisions.impact = None;
                            this.revisions.reread.clear();
                            this.revisions.handoff_notes = false;
                            let id = record.id.clone();
                            this.revisions.watch = None;
                            this.revisions.watch_busy = false;
                            this.revisions.watch_ticket = this.revisions.watch_ticket.wrapping_add(1);
                            if this.revisions.watch_open {
                                this.refresh_watch(id, None, cx);
                            }
                        }
                        this.revisions.opened = Some(record);
                    },
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn impact_panel(&self, impact: &SourceImpact, cx: &mut Context<Self>) -> AnyElement {
        let rows = impact.items.iter().enumerate().map(|(index, item)| self.impact_row(index, item, cx)).collect::<Vec<_>>();
        let attempts = impact.attempts.iter().enumerate().map(|(index, attempt)| self.impact_attempt(index, attempt, cx)).collect::<Vec<_>>();
        let chrome = Chrome::from_app(cx);
        let record_id = impact.record_id.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.impact.saved")))
            .when(impact.method_changed, |el| el.child(div().child(self.t("paper.record.impact.method"))))
            .children(rows)
            .when(!attempts.is_empty(), |el| el.child(div().child(self.t("paper.record.impact.attempts"))).children(attempts))
            .when(!impact.reports.is_empty(), |el| el.child(div().child(self.t("paper.record.impact.reports"))).children(impact.reports.iter().enumerate().map(|(index, id)| {
                let title = self.library.reports.iter().find(|report| report.id == *id).map(|report| report.title.clone()).filter(|title| !title.is_empty()).unwrap_or_else(|| self.t("paper.record.open_report").to_string());
                list_row(("paper-record-impact-report", index), title, None, None, false, None, chrome)
            })))
            .child(action_button("paper-record-reread-save", self.t("paper.record.impact.save"), ActionKind::Primary, chrome, cx).disabled(self.revisions.busy || self.revisions.reread.is_empty()).on_click(cx.listener(move |this, _, _, cx| this.save_reread(record_id.clone(), cx))))
            .into_any_element()
    }

    fn impact_row(&self, index: usize, item: &super::super::research_record::ImpactItem, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let mut trailing = self.t(item.status.key()).to_string();
        if item.pdf_changed {
            trailing = format!("{trailing} · {}", self.t("paper.record.impact.pdf"));
        }
        if item.structured_changed {
            trailing = format!("{trailing} · {}", self.t("paper.record.impact.parsed"));
        }
        let paper_id = item.paper_id.clone();
        let selected = self.revisions.reread.iter().any(|id| id == &paper_id);
        let candidates = item.candidates.iter().enumerate().map(|(candidate_index, id)| {
            let id = id.clone();
            let title = self.paper_title(&id);
            action_button(("paper-record-impact-candidate", index * 32 + candidate_index), title, ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx))).into_any_element()
        }).collect::<Vec<_>>();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-record-impact-paper", index), self.paper_title(&paper_id), Some(SharedString::from(trailing)), None, selected, None, chrome).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.toggle_reread(paper_id.clone(), cx))))
            .children(candidates)
            .into_any_element()
    }

    pub(super) fn impact_attempt(&self, index: usize, attempt: &AttemptRef, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let open = attempt.clone();
        action_button(("paper-record-impact-attempt", index), attempt.label.clone(), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_attempt_result(open.clone(), cx))).into_any_element()
    }

    fn toggle_reread(&mut self, id: String, cx: &mut Context<Self>) {
        if let Some(index) = self.revisions.reread.iter().position(|paper| paper == &id) {
            self.revisions.reread.remove(index);
        } else if self.revisions.reread.len() < 32 {
            self.revisions.reread.push(id);
        }
        cx.notify();
    }

    fn check_impact(&mut self, id: String, cx: &mut Context<Self>) {
        if self.revisions.busy {
            return;
        }
        let Some(body) = record_impact_request(&id) else { return };
        self.revisions.busy = true;
        self.revisions.error = None;
        self.revisions.ticket = self.revisions.ticket.wrapping_add(1);
        let ticket = self.revisions.ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/record", body).map_err(|error| error.to_string())?;
                parse_source_impact(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                this.revisions.busy = false;
                match loaded {
                    Ok(impact) if this.revisions.opened.as_ref().is_some_and(|opened| opened.id == impact.record_id) => {
                        this.revisions.reread.clear();
                        this.revisions.impact = Some(impact);
                    }
                    Ok(_) => {}
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn save_reread(&mut self, id: String, cx: &mut Context<Self>) {
        if self.revisions.busy {
            return;
        }
        let papers = self.revisions.reread.clone();
        let open_id = (papers.len() == 1).then(|| papers[0].clone());
        let Ok(body) = record_select_request(&id, &papers) else { return };
        let Some(read) = record_read_request(&id) else { return };
        self.revisions.busy = true;
        self.revisions.error = None;
        self.revisions.ticket = self.revisions.ticket.wrapping_add(1);
        let ticket = self.revisions.ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/research/record", body).map_err(|error| error.to_string())?;
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/record", read).map_err(|error| error.to_string())?;
                parse_saved_revision(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.ticket != ticket {
                    return;
                }
                this.revisions.busy = false;
                match saved {
                    Ok(record) if record.id == id => {
                        this.revisions.opened = Some(record);
                        this.revisions.reread.clear();
                        this.revisions.message = Some(this.t("paper.record.impact.saved_selection").to_string());
                        if let Some(paper_id) = open_id {
                            this.open_saved_paper(paper_id, cx);
                        }
                    }
                    Ok(_) => {}
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn dataset_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chrome = Chrome::from_app(cx);
        let mut rows = vec![action_button("paper-record-datasets", self.t("paper.record.data.choose"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.datasets_busy || self.revisions.busy).on_click(cx.listener(|this, _, _, cx| this.load_datasets(cx))).into_any_element()];
        let Some(catalog) = self.revisions.datasets.clone() else { return rows };
        let shown: Vec<DatasetChoice> = catalog.into_iter().filter(|dataset| !dataset.archived || self.revisions.pins.iter().any(|(id, _)| id == &dataset.dataset_id)).collect();
        if shown.is_empty() {
            rows.push(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.data.empty")).into_any_element());
            return rows;
        }
        for (index, dataset) in shown.iter().enumerate() {
            let id = dataset.dataset_id.clone();
            let name = if dataset.name.is_empty() { id.chars().take(8).collect() } else { dataset.name.clone() };
            rows.push(list_row(("paper-record-dataset", index), name, Some(SharedString::from(self.dataset_pin_label(dataset))), None, false, None, chrome).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.cycle_dataset(id.clone(), cx))).into_any_element());
        }
        rows
    }

    fn dataset_pin_label(&self, dataset: &DatasetChoice) -> String {
        let Some((_, version)) = self.revisions.pins.iter().find(|(id, _)| id == &dataset.dataset_id) else {
            return self.t("paper.record.data.none").to_string();
        };
        let short: String = version.chars().take(8).collect();
        if dataset.versions.first().is_some_and(|item| item.version_id == *version) {
            format!("{short} ({})", self.t("paper.record.data.latest"))
        } else {
            short
        }
    }

    fn cycle_dataset(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(dataset) = self.revisions.datasets.as_ref().and_then(|items| items.iter().find(|dataset| dataset.dataset_id == id)).cloned() else { return };
        let choices: Vec<String> = if dataset.archived { Vec::new() } else { dataset.versions.iter().filter(|version| version.present).map(|version| version.version_id.clone()).collect() };
        let current = self.revisions.pins.iter().find(|(dataset_id, _)| dataset_id == &id).map(|(_, version)| version.clone());
        let next = current.as_ref().and_then(|current| choices.iter().position(|version| version == current)).and_then(|index| choices.get(index + 1).cloned()).or_else(|| current.is_none().then(|| choices.first().cloned()).flatten());
        self.revisions.pins.retain(|(dataset_id, _)| dataset_id != &id);
        if let Some(version) = next {
            if self.revisions.pins.len() < 32 {
                self.revisions.pins.push((id, version));
            }
        }
        cx.notify();
    }

    fn load_datasets(&mut self, cx: &mut Context<Self>) {
        if self.revisions.datasets_busy || self.revisions.busy {
            return;
        }
        self.revisions.datasets_busy = true;
        self.revisions.error = None;
        let apps = crate::native::apps();
        let body = record_datasets_request();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.research_assets("paper-agent", body).map_err(|error| error.to_string())?;
                parse_dataset_catalog(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.revisions.datasets_busy = false;
                match loaded {
                    Ok(datasets) => this.revisions.datasets = Some(datasets),
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn saved_data_version(&self, index: usize, pin: &DataPin, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let name = if pin.name.is_empty() { pin.dataset_id.chars().take(8).collect() } else { pin.name.clone() };
        let short: String = pin.version_id.chars().take(8).collect();
        list_row(("paper-record-data-version", index), name, Some(SharedString::from(short)), None, false, None, chrome).into_any_element()
    }
}
