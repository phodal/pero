//! Research watch for one opened revision. The host automation owns the schedule.
use std::time::Duration;

use gpui::{prelude::*, *};
use gpui_kit::component::Disableable;
use pero_theme::{feedback, feedback_actions, list_row, ActionKind, Chrome, SPACE_8, action_button};

use super::super::research_record::{arxiv_abs, parse_research_watch, record_watch_request, ResearchWatch, WatchCheck, WatchVersion};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn watch_panel(&self, record_id: &str, cx: &mut Context<Self>) -> AnyElement {
        if !self.revisions.watch_open {
            let chrome = Chrome::from_app(cx);
            let id = record_id.to_string();
            return action_button("paper-record-watch", self.t("paper.record.watch"), ActionKind::Ghost, chrome, cx)
                .disabled(self.revisions.watch_busy)
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_watch(id.clone(), cx)))
                .into_any_element();
        }
        let current = self.revisions.watch_record == record_id;
        let watch = current.then(|| self.revisions.watch.clone()).flatten();
        let detail = watch.as_ref().and_then(|watch| watch.check.clone()).map(|check| self.watch_check(&check, cx));
        let chrome = Chrome::from_app(cx);
        let id = record_id.to_string();
        let toggle = action_button("paper-record-watch", self.t("paper.record.watch"), ActionKind::Ghost, chrome, cx)
            .disabled(self.revisions.watch_busy)
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_watch(id.clone(), cx)));
        let reload_id = record_id.to_string();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(toggle)
            .child(div().text_size(chrome.text(pero_theme::TYPE_HEADING)).child(self.t("paper.record.watch.title")))
            .when_some(watch.as_ref().filter(|watch| !watch.error.is_empty()), |el, watch| {
                el.child(feedback("paper-record-watch-error", self.t("paper.record.watch.title"), watch.error.clone(), pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                    [action_button("paper-record-watch-reload", self.t("paper.record.watch.reload"), ActionKind::Primary, chrome, cx).disabled(self.revisions.watch_busy).on_click(cx.listener(move |this, _, _, cx| this.refresh_watch(reload_id.clone(), None, cx))).into_any_element()],
                    chrome,
                )))
            })
            .when(self.revisions.watch_busy && watch.is_none(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.watch.loading"))))
            .when(watch.as_ref().is_some_and(|watch| watch.running), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.record.watch.running"))))
            .when(watch.as_ref().is_some_and(|watch| watch.loaded && watch.check.is_none() && !watch.running && watch.error.is_empty()), |el| el.child(div().child(self.t("paper.record.watch.empty"))))
            .when(watch.as_ref().is_some_and(|watch| watch.scheduled), |el| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.schedule_line(watch.as_ref().unwrap())))
            })
            .child(
                div()
                    .flex()
                    .gap(chrome.geo(SPACE_8))
                    .child(action_button("paper-record-watch-check", self.t("paper.record.watch.check"), ActionKind::Ghost, chrome, cx).disabled(self.revisions.watch_busy || watch.as_ref().is_some_and(|watch| watch.running)).on_click({
                        let id = record_id.to_string();
                        cx.listener(move |this, _, _, cx| this.refresh_watch(id.clone(), Some("check"), cx))
                    }))
                    .child(action_button("paper-record-watch-schedule", self.t(if watch.as_ref().is_some_and(|watch| watch.scheduled) { "paper.record.watch.pause" } else { "paper.record.watch.daily" }), ActionKind::Ghost, chrome, cx).disabled(self.revisions.watch_busy).on_click({
                        let id = record_id.to_string();
                        let operation = if watch.as_ref().is_some_and(|watch| watch.scheduled) { "pause" } else { "schedule" };
                        cx.listener(move |this, _, _, cx| this.refresh_watch(id.clone(), Some(operation), cx))
                    })),
            )
            .when_some(detail, |el, detail| el.child(detail))
            .into_any_element()
    }

    fn schedule_line(&self, watch: &ResearchWatch) -> String {
        if watch.next.is_empty() {
            self.t("paper.record.watch.schedule").to_string()
        } else {
            format!("{} {}: {}", self.t("paper.record.watch.schedule"), self.t("paper.record.watch.next"), super::pdf_text::local_instant(&watch.next, self.locale == "zh-CN"))
        }
    }

    fn watch_check(&self, check: &WatchCheck, cx: &mut Context<Self>) -> AnyElement {
        let rows = check.rows.iter().enumerate().map(|(index, row)| self.watch_row(index, row, cx)).collect::<Vec<_>>();
        let attempts = check.attempts.iter().enumerate().map(|(index, attempt)| self.impact_attempt(index, attempt, cx)).collect::<Vec<_>>();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(!check.checked_at.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(format!("{}: {}", self.t("paper.record.watch.checked"), super::pdf_text::local_instant(&check.checked_at, self.locale == "zh-CN")))))
            .children(rows)
            .when(!check.reports.is_empty(), |el| el.child(div().child(self.t("paper.record.watch.reports"))).children(check.reports.iter().enumerate().map(|(index, id)| {
                let title = self.library.reports.iter().find(|report| report.id == *id).map(|report| report.title.clone()).filter(|title| !title.is_empty()).unwrap_or_else(|| self.t("paper.record.watch.unavailable").to_string());
                list_row(("paper-record-watch-report", index), title, None, None, false, None, chrome)
            })))
            .when(!attempts.is_empty(), |el| el.child(div().child(self.t("paper.record.watch.attempts"))).children(attempts))
            .into_any_element()
    }

    fn watch_row(&self, index: usize, row: &WatchVersion, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let name = if row.name.is_empty() { self.t("paper.record.watch.unavailable").to_string() } else { row.name.clone() };
        let mut trailing = self.t(row.status.key()).to_string();
        let link = (row.status == super::super::research_record::WatchStatus::Changed).then(|| arxiv_abs(&row.latest)).flatten();
        if row.status == super::super::research_record::WatchStatus::Changed && !row.latest.is_empty() {
            let shown: String = if link.is_some() { row.latest.clone() } else { row.latest.chars().take(8).collect() };
            trailing = format!("{trailing} · {shown}");
        }
        let listed = list_row(("paper-record-watch-version", index), name, Some(SharedString::from(trailing)), None, false, None, chrome);
        match link {
            Some(url) => listed.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(super::super::model::PaperLink { url: url.clone() }))).into_any_element(),
            None => listed.into_any_element(),
        }
    }

    fn toggle_watch(&mut self, id: String, cx: &mut Context<Self>) {
        self.revisions.watch_open = !self.revisions.watch_open;
        if self.revisions.watch_open {
            self.revisions.watch = None;
            self.refresh_watch(id, None, cx);
        } else {
            self.revisions.watch_ticket = self.revisions.watch_ticket.wrapping_add(1);
            self.revisions.watch_busy = false;
            cx.notify();
        }
    }

    pub(super) fn refresh_watch(&mut self, id: String, operation: Option<&'static str>, cx: &mut Context<Self>) {
        if self.revisions.watch_busy {
            return;
        }
        let Some(body) = record_watch_request(&id, operation) else { return };
        self.revisions.watch_busy = true;
        self.revisions.watch_record = id.clone();
        self.revisions.watch_ticket = self.revisions.watch_ticket.wrapping_add(1);
        let ticket = self.revisions.watch_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let record_id = id.clone();
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.automation("paper-agent", body).map_err(|error| error.to_string())?;
                parse_research_watch(&bytes, &id)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.watch_ticket != ticket {
                    return;
                }
                this.revisions.watch_busy = false;
                let running = match loaded {
                    Ok(watch) => {
                        let running = watch.running;
                        this.revisions.watch = Some(watch);
                        running
                    }
                    Err(error) => {
                        if let Some(watch) = this.revisions.watch.as_mut() {
                            watch.error = error;
                            watch.running
                        } else {
                            this.revisions.watch = Some(ResearchWatch { scheduled: false, running: false, next: String::new(), check: None, error, loaded: false });
                            false
                        }
                    }
                };
                if running && this.revisions.watch_open && this.revisions.watch_record == record_id {
                    this.poll_watch(cx);
                }
                cx.notify();
            });
        }).detach();
    }

    fn poll_watch(&mut self, cx: &mut Context<Self>) {
        let id = self.revisions.watch_record.clone();
        let ticket = self.revisions.watch_ticket;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(800)).await;
            let _ = this.update(cx, |this, cx| {
                if this.revisions.watch_ticket != ticket || this.revisions.watch_busy || !this.revisions.watch_open {
                    return;
                }
                if this.revisions.watch.as_ref().is_some_and(|watch| watch.running) && this.revisions.watch_record == id {
                    this.refresh_watch(id, None, cx);
                }
            });
        }).detach();
    }
}
