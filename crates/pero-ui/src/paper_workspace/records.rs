//! Saved research revisions on the results screen.
use gpui::{prelude::*, *};
use gpui_kit::component::{input::{Textarea, TextareaState}, Disableable};
use pero_theme::{empty_state, feedback, feedback_actions, list_row, list_surface, ActionKind, Chrome, SPACE_8, SPACE_12, action_button};

use super::super::research_record::{parse_record_list, parse_saved_revision, record_create_request, record_list_request, record_read_request, EvidenceLink, AttemptRef, Screening, ScreeningChoice};
use super::PaperWorkspace;

struct PaperChoice {
    paper_id: String,
    decision: Screening,
    reason: Entity<TextareaState>,
}

pub(super) struct RevisionDesk {
    pub(super) loaded: bool,
    ticket: u64,
    busy: bool,
    error: Option<String>,
    message: Option<String>,
    items: Vec<super::super::research_record::ResearchRevision>,
    opened: Option<super::super::research_record::ResearchRevision>,
    editing: bool,
    parent_id: String,
    question: Entity<TextareaState>,
    scope: Entity<TextareaState>,
    inclusion: Entity<TextareaState>,
    exclusion: Entity<TextareaState>,
    choices: Vec<PaperChoice>,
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
            choices: Vec::new(),
        }
    }
}

impl PaperWorkspace {
    pub(super) fn load_revisions(&mut self, cx: &mut Context<Self>) {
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

    pub(super) fn revision_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let opened = self.revisions.opened.clone();
        let items = self.revisions.items.clone();
        let form = self.revisions.editing.then(|| self.revision_form(cx));
        let listed = (!items.is_empty()).then(|| self.revision_list(&items, cx));
        let detail = opened.as_ref().map(|record| self.opened_revision(record, cx));
        let failure = self.revisions.error.clone().map(|error| self.revision_error(error, cx));
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .child(div().text_size(chrome.text(pero_theme::TYPE_HEADING)).child(self.t("paper.record.heading")))
            .when(self.revisions.busy && !self.revisions.loaded, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.loading"))))
            .when_some(failure, |el, failure| el.child(failure))
            .when_some(self.revisions.message.clone(), |el, message| el.child(div().text_color(chrome.palette.text_muted).child(message)))
            .when(!self.revisions.editing, |el| {
                el.child(action_button("paper-record-new", self.t("paper.record.new"), ActionKind::Primary, chrome, cx).disabled(self.revisions.busy || self.library.papers.is_empty()).on_click(cx.listener(|this, _, window, cx| this.begin_revision(None, window, cx))))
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
            .child(div().child(self.t("paper.record.papers")))
            .children(rows)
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
        let attempts = record.attempts.iter().enumerate().map(|(index, attempt)| self.revision_attempt(index, attempt, cx)).collect::<Vec<_>>();
        let selections = record.selections.iter().enumerate().map(|(index, selection)| self.revision_selection(index, selection, cx)).collect::<Vec<_>>();
        let chrome = Chrome::from_app(cx);
        let id = record.id.clone();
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
            .when_some(record.review.clone(), |el, (decision, note)| el.child(div().whitespace_normal().child(format!("{} — {note}", self.t(decision.key())))))
            .when(!attempts.is_empty(), |el| el.child(div().child(self.t("paper.record.attempts"))).children(attempts))
            .when(!selections.is_empty(), |el| el.child(div().child(self.t("paper.record.selections"))).children(selections))
            .child(action_button("paper-record-revise", self.t("paper.record.revise"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.busy || self.revisions.editing).on_click(cx.listener(move |this, _, window, cx| this.begin_revision(Some(id.clone()), window, cx))))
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

    fn revision_attempt(&self, index: usize, attempt: &AttemptRef, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        list_row(("paper-record-attempt", index), attempt.label.clone(), None, None, false, None, chrome).into_any_element()
    }

    fn revision_evidence(&self, index: usize, link: &EvidenceLink, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let title = self.paper_title(&link.paper_id);
        let report_id = link.report_id.clone();
        let missing = report_id.is_empty();
        let report_title = self.library.reports.iter().find(|report| report.id == link.report_id).map(|report| report.title.clone()).unwrap_or_else(|| self.t("paper.record.open_report").to_string());
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-record-evidence", index), title, Some(SharedString::from(self.t(link.stance.key()))), None, false, None, chrome))
            .child(div().whitespace_normal().child(link.note.clone()))
            .when(!missing, |el| el.child(action_button(("paper-record-report", index), report_title.clone(), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_report(report_id.clone(), report_title.clone(), cx)))))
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

    fn begin_revision(&mut self, parent: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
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
        self.revisions.choices = opened
            .map(|record| record.decisions.into_iter().map(|decision| PaperChoice { paper_id: decision.paper_id, decision: decision.decision, reason: cx.new(|cx| TextareaState::new(window, cx).default_value(decision.reason)) }).collect())
            .unwrap_or_default();
        cx.notify();
    }

    fn toggle_revision_paper(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.revisions.choices.iter().position(|choice| choice.paper_id == id) {
            self.revisions.choices.remove(index);
        } else if self.revisions.choices.len() < 32 {
            self.revisions.choices.push(PaperChoice { paper_id: id, decision: Screening::Pending, reason: cx.new(|cx| TextareaState::new(window, cx)) });
        }
        cx.notify();
    }

    fn revision_body(&self, cx: &App) -> Result<Vec<u8>, &'static str> {
        let choices = self.revisions.choices.iter().map(|choice| ScreeningChoice { paper_id: choice.paper_id.clone(), decision: choice.decision, reason: choice.reason.read(cx).value().to_string() }).collect::<Vec<_>>();
        let kept = self.revisions.opened.as_ref().filter(|record| record.id == self.revisions.parent_id);
        let evidence: &[EvidenceLink] = kept.map(|record| record.evidence.as_slice()).unwrap_or(&[]);
        let attempts: &[AttemptRef] = kept.map(|record| record.attempts.as_slice()).unwrap_or(&[]);
        let parent = (!self.revisions.parent_id.is_empty()).then_some(self.revisions.parent_id.as_str());
        record_create_request(parent, &self.revisions.question.read(cx).value(), &self.revisions.scope.read(cx).value(), &self.revisions.inclusion.read(cx).value(), &self.revisions.exclusion.read(cx).value(), &choices, evidence, attempts)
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
        self.revisions.busy = true;
        self.revisions.error = None;
        self.revisions.ticket = self.revisions.ticket.wrapping_add(1);
        let ticket = self.revisions.ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/record", body).map_err(|error| error.to_string())?;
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
                        this.revisions.editing = false;
                        this.revisions.message = Some(this.t("paper.record.saved").to_string());
                    }
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn open_revision(&mut self, id: String, cx: &mut Context<Self>) {
        if self.revisions.busy {
            return;
        }
        let Some(body) = record_read_request(&id) else { return };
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
                    Ok(record) => this.revisions.opened = Some(record),
                    Err(error) => this.revisions.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }
}
