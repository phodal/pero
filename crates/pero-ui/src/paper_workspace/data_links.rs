//! Link a saved Data query to an observed report quotation.
use gpui::{prelude::*, *};
use gpui_kit::component::{input::{Textarea, TextareaState}, Disableable};
use pero_theme::{feedback, feedback_actions, list_row, ActionKind, Chrome, SPACE_8, action_button};

use super::super::data_query::{data_links_request, link_query_request, parse_data_links, parse_query_choices, parse_query_result, parse_saved_link, report_quotes, saved_queries_request, saved_query_request, DataLink, QueryChoice, QueryRelation, QueryResult, QuoteChoice};
use super::super::model::{parse_report, report_path};
use super::PaperWorkspace;

pub(super) struct QueryDesk {
    links: Option<Vec<DataLink>>,
    choices: Option<Vec<QueryChoice>>,
    quotes: Vec<QuoteChoice>,
    report_id: String,
    paper_id: String,
    query_index: Option<usize>,
    quote_index: Option<usize>,
    stance: QueryRelation,
    claim: Entity<TextareaState>,
    result: Option<(String, QueryResult)>,
    editing: bool,
    list_busy: bool,
    busy: bool,
    error: Option<String>,
    list_ticket: u64,
    choice_ticket: u64,
    quote_ticket: u64,
    result_ticket: u64,
    save_ticket: u64,
}

impl QueryDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        Self {
            links: None,
            choices: None,
            quotes: Vec::new(),
            report_id: String::new(),
            paper_id: String::new(),
            query_index: None,
            quote_index: None,
            stance: QueryRelation::Limitation,
            claim: cx.new(|cx| TextareaState::new(window, cx)),
            result: None,
            editing: false,
            list_busy: false,
            busy: false,
            error: None,
            list_ticket: 0,
            choice_ticket: 0,
            quote_ticket: 0,
            result_ticket: 0,
            save_ticket: 0,
        }
    }
}

impl PaperWorkspace {
    pub(super) fn load_query_links(&mut self, cx: &mut Context<Self>) {
        if self.queries.list_busy {
            return;
        }
        self.queries.list_busy = true;
        self.queries.error = None;
        self.queries.list_ticket = self.queries.list_ticket.wrapping_add(1);
        let ticket = self.queries.list_ticket;
        let body = data_links_request();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/data-evidence", body).map_err(|error| error.to_string())?;
                parse_data_links(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.queries.list_ticket != ticket {
                    return;
                }
                this.queries.list_busy = false;
                match loaded {
                    Ok(links) => this.queries.links = Some(links),
                    Err(error) => this.queries.error = Some(this.note_query_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn query_panel(&self, paper_id: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        let paper = paper_id.map(str::to_string);
        let editor = self.queries.editing.then(|| self.query_editor(cx));
        let links = self.query_link_rows(paper_id, cx);
        let failure = self.queries.error.clone().filter(|_| self.queries.links.is_none()).map(|error| self.query_error(error, cx));
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(pero_theme::TYPE_HEADING)).child(self.t("paper.record.query")))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.query.copy")))
            .when_some(failure, |el, failure| el.child(failure))
            .when(self.queries.links.is_none() && self.queries.error.is_none(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.query.loading"))))
            .when(self.library.reports.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.query.report_first"))))
            .when(!self.queries.editing, |el| {
                el.child(action_button("paper-record-query-link", self.t("paper.record.query.link"), ActionKind::Ghost, chrome, cx).disabled(self.queries.busy || self.queries.list_busy || self.library.reports.is_empty()).on_click(cx.listener(move |this, _, window, cx| this.begin_query_link(paper.clone(), window, cx))))
            })
            .when_some(self.queries.error.clone().filter(|_| self.queries.links.is_some()), |el, error| el.child(div().text_color(chrome.palette.text_muted).child(error)))
            .when_some(editor, |el, editor| el.child(editor))
            .children(links)
            .into_any_element()
    }

    fn query_error(&self, error: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        feedback("paper-record-query-error", self.t("paper.record.query.failed"), error, pero_theme::FeedbackKind::Error, chrome)
            .child(feedback_actions(
                [action_button("paper-record-query-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx).disabled(self.queries.list_busy).on_click(cx.listener(|this, _, _, cx| this.load_query_links(cx))).into_any_element()],
                chrome,
            ))
            .into_any_element()
    }

    fn begin_query_link(&mut self, paper_id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.queries.editing = true;
        self.queries.paper_id = paper_id.unwrap_or_default();
        self.queries.query_index = None;
        self.queries.quote_index = None;
        self.queries.report_id.clear();
        self.queries.quotes.clear();
        self.queries.stance = QueryRelation::Limitation;
        self.queries.error = None;
        self.queries.claim.update(cx, |state, cx| state.set_value(String::new(), window, cx));
        self.load_query_choices(cx);
    }

    fn load_query_choices(&mut self, cx: &mut Context<Self>) {
        self.queries.busy = true;
        self.queries.choice_ticket = self.queries.choice_ticket.wrapping_add(1);
        let ticket = self.queries.choice_ticket;
        let body = saved_queries_request();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.research_assets("paper-agent", body).map_err(|error| error.to_string())?;
                parse_query_choices(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.queries.choice_ticket != ticket {
                    return;
                }
                this.queries.busy = false;
                match loaded {
                    Ok(choices) => this.queries.choices = Some(choices),
                    Err(error) => this.queries.error = Some(this.note_query_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn query_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let claim = self.queries.claim.read(cx).value().to_string();
        let quote = self.selected_quote();
        let ready = self.queries.query_index.is_some() && !self.queries.report_id.is_empty() && quote.is_some() && !claim.trim().is_empty();
        let query_row = self.query_choice_row(cx);
        let report_row = self.query_report_row(cx);
        let quote_row = self.query_quote_row(cx);
        let stance = self.queries.stance;
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(query_row)
            .child(report_row)
            .child(quote_row)
            .when_some(quote, |el, quote| el.child(div().whitespace_normal().child(quote.quote)))
            .child(div().child(self.t("paper.record.query.claim")))
            .child(Textarea::new(&self.queries.claim).h(px(72.)).w_full())
            .child(action_button("paper-record-query-stance", self.t(stance.key()), ActionKind::Ghost, chrome, cx).disabled(self.queries.busy).on_click(cx.listener(|this, _, _, cx| {
                this.queries.stance = this.queries.stance.next();
                cx.notify();
            })))
            .child(action_button("paper-record-query-save", self.t("paper.record.query.save"), ActionKind::Primary, chrome, cx).disabled(self.queries.busy || !ready).on_click(cx.listener(|this, _, _, cx| this.save_query_link(cx))))
            .into_any_element()
    }

    fn query_choice_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let label = if self.queries.choices.as_ref().is_some_and(|choices| choices.is_empty()) {
            self.t("paper.record.query.empty").to_string()
        } else {
            self.queries.query_index.and_then(|index| self.queries.choices.as_ref().and_then(|choices| choices.get(index))).map(|choice| {
                if choice.started_at.is_empty() { choice.question.clone() } else { format!("{} · {}", choice.question, choice.started_at) }
            }).filter(|label| !label.trim().is_empty()).unwrap_or_else(|| self.t("paper.record.query.choose").to_string())
        };
        let empty = self.queries.choices.as_ref().is_some_and(|choices| choices.is_empty());
        let row = list_row("paper-record-query-choice", label, None, None, false, None, chrome);
        if empty || self.queries.choices.is_none() || self.queries.busy {
            return row.into_any_element();
        }
        row.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.cycle_query(cx))).into_any_element()
    }

    fn cycle_query(&mut self, cx: &mut Context<Self>) {
        let Some(len) = self.queries.choices.as_ref().map(|choices| choices.len()).filter(|len| *len > 0) else { return };
        self.queries.query_index = Some(self.queries.query_index.map(|index| (index + 1) % len).unwrap_or(0));
        cx.notify();
    }

    fn query_report_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let title = self.library.reports.iter().find(|report| report.id == self.queries.report_id).map(|report| report.title.clone()).filter(|title| !title.is_empty()).unwrap_or_else(|| self.t("paper.record.query.report").to_string());
        let row = list_row("paper-record-query-report", title, None, None, false, None, chrome);
        if self.queries.busy { return row.into_any_element(); }
        row.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.cycle_query_report(cx))).into_any_element()
    }

    fn cycle_query_report(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.library.reports.iter().map(|report| report.id.clone()).filter(|id| super::super::model::is_identity(id)).take(64).collect();
        let next = self.queries.report_id.is_empty().then(|| ids.first().cloned()).flatten().or_else(|| {
            ids.iter().position(|id| id == &self.queries.report_id).and_then(|index| ids.get(index + 1).cloned())
        });
        self.queries.report_id = next.unwrap_or_default();
        self.queries.quote_index = None;
        self.queries.quotes.clear();
        if !self.queries.report_id.is_empty() {
            self.load_query_quotes(cx);
        } else {
            cx.notify();
        }
    }

    fn load_query_quotes(&mut self, cx: &mut Context<Self>) {
        let Some(path) = report_path(&self.queries.report_id) else { return };
        self.queries.busy = true;
        self.queries.quote_ticket = self.queries.quote_ticket.wrapping_add(1);
        let ticket = self.queries.quote_ticket;
        let report_id = self.queries.report_id.clone();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                report_quotes(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.queries.quote_ticket != ticket || this.queries.report_id != report_id {
                    return;
                }
                this.queries.busy = false;
                match loaded {
                    Ok(quotes) => this.queries.quotes = quotes,
                    Err(error) => this.queries.error = Some(this.note_query_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn query_quote_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let label = self.selected_quote().map(|quote| quote.quote).unwrap_or_else(|| self.t("paper.record.query.quote").to_string());
        let choices = self.visible_quotes();
        let row = list_row("paper-record-query-quote", label, None, None, false, None, chrome);
        if choices.is_empty() || self.queries.busy {
            return row.into_any_element();
        }
        row.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.cycle_query_quote(cx))).into_any_element()
    }

    fn cycle_query_quote(&mut self, cx: &mut Context<Self>) {
        let choices = self.visible_quotes();
        if choices.is_empty() {
            self.queries.quote_index = None;
        } else {
            self.queries.quote_index = self.queries.quote_index.and_then(|current| choices.iter().position(|quote| quote.index == current)).map(|pos| choices[(pos + 1) % choices.len()].index).or(Some(choices[0].index));
        }
        cx.notify();
    }

    fn selected_quote(&self) -> Option<QuoteChoice> {
        let index = self.queries.quote_index?;
        self.visible_quotes().into_iter().find(|quote| quote.index == index)
    }

    fn note_query_error(&self, error: String) -> String {
        let translated = self.t(&error);
        if translated == "[missing translation]" { error } else { translated.to_string() }
    }

    fn visible_quotes(&self) -> Vec<QuoteChoice> {
        self.queries.quotes.iter().filter(|quote| self.queries.paper_id.is_empty() || quote.paper_id == self.queries.paper_id).cloned().collect()
    }

    fn save_query_link(&mut self, cx: &mut Context<Self>) {
        let Some(query) = self.queries.query_index.and_then(|index| self.queries.choices.as_ref().and_then(|choices| choices.get(index))).cloned() else { return };
        let Some(quote) = self.selected_quote() else { return };
        let claim = self.queries.claim.read(cx).value().to_string();
        let Some(body) = link_query_request(&query.id, &self.queries.report_id, &quote.paper_id, &quote.passage_id, quote.index, self.queries.stance, &claim) else {
            self.queries.error = Some(self.t("paper.record.query.invalid").to_string());
            cx.notify();
            return;
        };
        self.queries.busy = true;
        self.queries.error = None;
        self.queries.save_ticket = self.queries.save_ticket.wrapping_add(1);
        let ticket = self.queries.save_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                let bytes = apps.research_assets("paper-agent", body).map_err(|error| error.to_string())?;
                parse_saved_link(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.queries.save_ticket != ticket {
                    return;
                }
                this.queries.busy = false;
                match saved {
                    Ok(link) => {
                        let mut links = this.queries.links.take().unwrap_or_default();
                        links.retain(|saved| saved.id != link.id);
                        links.insert(0, link);
                        this.queries.links = Some(links);
                        this.queries.editing = false;
                    }
                    Err(error) => this.queries.error = Some(this.note_query_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn query_link_rows(&self, paper_id: Option<&str>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(links) = self.queries.links.as_ref() else { return Vec::new() };
        links.iter().enumerate().filter(|(_, link)| paper_id.is_none_or(|id| link.paper_id == id)).map(|(index, link)| self.query_link(index, link, cx)).collect()
    }

    fn query_link(&self, index: usize, link: &DataLink, cx: &mut Context<Self>) -> AnyElement {
        let result = self.queries.result.as_ref().filter(|(id, _)| id == &link.id).map(|(_, result)| self.query_result(result, cx));
        let chrome = Chrome::from_app(cx);
        let report_id = link.report_id.clone();
        let paper_id = link.paper_id.clone();
        let passage_id = link.passage_id.clone();
        let quote = link.quote.clone();
        let query_id = link.query_id.clone();
        let link_id = link.id.clone();
        let stance = match link.stance.as_str() {
            "support" => self.t(QueryRelation::Support.key()),
            "counterevidence" => self.t(QueryRelation::Counterevidence.key()),
            _ => self.t(QueryRelation::Limitation.key()),
        };
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().child(link.text.clone()))
            .child(div().whitespace_normal().child(link.quote.clone()))
            .child(div().text_color(chrome.palette.text_muted).child(format!("{stance} · {}", self.t("paper.record.query.review"))))
            .child(action_button(("paper-record-query-read", index), self.t("paper.record.query.read"), ActionKind::Ghost, chrome, cx).disabled(self.queries.busy).on_click(cx.listener(move |this, _, _, cx| this.open_query_source(report_id.clone(), paper_id.clone(), passage_id.clone(), quote.clone(), cx))))
            .child(action_button(("paper-record-query-result", index), self.t("paper.record.query.result"), ActionKind::Ghost, chrome, cx).disabled(self.queries.busy).on_click(cx.listener(move |this, _, _, cx| this.open_query_result(link_id.clone(), query_id.clone(), cx))))
            .child(list_row(("paper-record-query-digest", index), self.t("paper.record.query.digest"), Some(SharedString::from(link.file_digest.clone())), None, false, None, chrome))
            .child(list_row(("paper-record-query-id", index), self.t("paper.record.query.query"), Some(SharedString::from(link.query_id.clone())), None, false, None, chrome))
            .child(list_row(("paper-record-query-snapshot", index), self.t("paper.record.query.snapshot"), Some(SharedString::from(link.snapshot_id.clone())), None, false, None, chrome))
            .child(list_row(("paper-record-query-definition", index), self.t("paper.record.query.definition"), Some(SharedString::from(link.definition_id.clone())), None, false, None, chrome))
            .when_some(result, |el, result| el.child(result))
            .into_any_element()
    }

    fn query_result(&self, result: &QueryResult, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let count = result.row_count.map(|count| self.t("paper.record.query.rows").replace("{count}", &count.to_string()));
        let summary = [Some(result.status.clone()), count, (!result.unit.is_empty()).then(|| self.t("paper.record.query.unit").replace("{unit}", &result.unit))].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().child(summary))
            .when(!result.denominator.is_empty(), |el| el.child(div().child(self.t("paper.record.query.denominator").replace("{name}", &result.denominator))))
            .when(!result.sql.is_empty(), |el| el.child(div().whitespace_normal().child(result.sql.clone())))
            .children(result.rows.iter().enumerate().map(|(index, row)| {
                let line = result.columns.iter().zip(row).map(|(column, value)| format!("{column}: {value}")).collect::<Vec<_>>().join(" · ");
                list_row(("paper-record-query-row", index), line, None, None, false, None, chrome)
            }))
            .when(result.truncated, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.query.truncated"))))
            .into_any_element()
    }

    fn open_query_source(&mut self, report_id: String, paper_id: String, passage_id: String, quote: String, cx: &mut Context<Self>) {
        let Some(path) = report_path(&report_id) else { return };
        self.queries.busy = true;
        self.queries.error = None;
        self.queries.result_ticket = self.queries.result_ticket.wrapping_add(1);
        let ticket = self.queries.result_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_report(&bytes).map(|report| report.intent_id)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.queries.result_ticket != ticket {
                    return;
                }
                this.queries.busy = false;
                match loaded {
                    Ok(intent_id) => this.open_cited_paper(paper_id, quote, intent_id, passage_id, cx),
                    Err(error) => this.queries.error = Some(this.note_query_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn open_query_result(&mut self, link_id: String, query_id: String, cx: &mut Context<Self>) {
        let Some(body) = saved_query_request(&query_id) else {
            self.queries.error = Some(self.t("paper.record.query.invalid").to_string());
            cx.notify();
            return;
        };
        self.queries.busy = true;
        self.queries.error = None;
        self.queries.result_ticket = self.queries.result_ticket.wrapping_add(1);
        let ticket = self.queries.result_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.research_assets("paper-agent", body).map_err(|error| error.to_string())?;
                parse_query_result(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.queries.result_ticket != ticket {
                    return;
                }
                this.queries.busy = false;
                match loaded {
                    Ok(result) => this.queries.result = Some((link_id, result)),
                    Err(error) => this.queries.error = Some(this.note_query_error(error)),
                }
                cx.notify();
            });
        }).detach();
    }
}
