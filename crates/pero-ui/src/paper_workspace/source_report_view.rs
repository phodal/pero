//! Recorded source evidence for the open research bundle.
use gpui::{prelude::*, *};
use gpui_kit::component::{input::{Input, InputEvent, InputState}, Disableable, Sizable};
use pero_theme::{action_button, empty_state, feedback, feedback_actions, list_row, list_surface, ActionKind, Chrome, SPACE_8, SPACE_12, TYPE_CAPTION};

use super::super::source_report::{parse_opened_source_report, parse_recorded_windows, parse_source_observations, parse_source_report_list, recorded_source_ready, recorded_version_ready, source_report_body, source_report_create_body, source_report_read_body, source_report_saved_body, source_report_saved_window_body, source_report_window_body, ObservationKind, OpenedSourceReport, RecordedWindow, SourceObservationView};
use super::PaperWorkspace;

pub(super) struct SourceReportDesk {
    pub(super) title: Entity<InputState>,
    pub(super) note: Entity<InputState>,
    #[allow(dead_code)]
    subscriptions: Vec<Subscription>,
    bundle_id: String,
    ticket: u64,
    busy: bool,
    loaded: bool,
    error: Option<String>,
    observations: Vec<SourceObservationView>,
    reports: Vec<super::super::source_report::SourceReportSummary>,
    selected: Vec<String>,
    opened: Option<OpenedSourceReport>,
    window_ticket: u64,
    reading: bool,
    windows: Option<(String, Vec<RecordedWindow>)>,
    saved_id: String,
    saved: Option<OpenedSourceReport>,
    saved_error: Option<String>,
    saved_busy: bool,
    saved_reading: bool,
    saved_ticket: u64,
    saved_windows: Option<(String, Vec<RecordedWindow>)>,
}

impl SourceReportDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        let title = cx.new(|cx| InputState::new(window, cx));
        let note = cx.new(|cx| InputState::new(window, cx));
        let subscriptions = vec![
            cx.subscribe(&title, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&note, |_, _, _: &InputEvent, cx| cx.notify()),
        ];
        Self { title, note, subscriptions, bundle_id: String::new(), ticket: 0, busy: false, loaded: false, error: None, observations: Vec::new(), reports: Vec::new(), selected: Vec::new(), opened: None, window_ticket: 0, reading: false, windows: None, saved_id: String::new(), saved: None, saved_error: None, saved_busy: false, saved_reading: false, saved_ticket: 0, saved_windows: None }
    }
}

impl PaperWorkspace {
    pub(super) fn load_source_reports(&mut self, cx: &mut Context<Self>) {
        self.fetch_source_reports(true, cx);
    }

    pub(super) fn fetch_source_reports(&mut self, reset: bool, cx: &mut Context<Self>) {
        let Some(bundle_id) = self.bundle.as_ref().and_then(|open| open.detail.as_ref().map(|detail| detail.id.clone())) else { return };
        let Some(observations) = source_report_body("observations", &bundle_id) else { return };
        let Some(list) = source_report_body("list", &bundle_id) else { return };
        self.source_reports.ticket += 1;
        let ticket = self.source_reports.ticket;
        self.source_reports.bundle_id = bundle_id.clone();
        self.source_reports.busy = true;
        self.source_reports.error = None;
        if reset {
            self.source_reports.loaded = false;
            self.source_reports.selected.clear();
            self.source_reports.opened = None;
            self.source_reports.windows = None;
            self.source_reports.reading = false;
            self.source_reports.window_ticket += 1;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let observations = apps.app_api("paper-agent", "POST", "/api/research/source-report", observations).map_err(|error| error.to_string())?;
                let reports = apps.app_api("paper-agent", "POST", "/api/research/source-report", list).map_err(|error| error.to_string())?;
                Ok::<_, String>((parse_source_observations(&observations)?, parse_source_report_list(&reports)?))
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.source_reports.ticket != ticket || this.source_reports.bundle_id != bundle_id { return; }
                this.source_reports.busy = false;
                this.source_reports.loaded = true;
                match loaded {
                    Ok((observations, reports)) => {
                        this.source_reports.selected.retain(|id| observations.iter().any(|item| item.id == *id));
                        this.source_reports.observations = observations;
                        this.source_reports.reports = reports;
                        this.source_reports.error = None;
                    }
                    Err(error) => this.source_reports.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn source_report_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let desk = &self.source_reports;
        let busy = desk.busy || self.bundle.as_ref().is_some_and(|open| open.files_busy);
        let parked = self.bundle.as_ref().filter(|open| open.open_files.is_none()).and_then(|open| open.files_error.clone());
        div()
            .id("paper-source-reports")
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .pt(chrome.geo(SPACE_12))
            .child(list_row("paper-source-report-title", self.t("paper.source_report.title"), None, None, false, None, chrome))
            .when_some(parked, |el, error| el.child(div().whitespace_normal().text_color(chrome.palette.warning).child(error)))
            .when(desk.busy && !desk.loaded, |el| el.child(self.t("paper.source_report.loading")))
            .when(desk.reading, |el| el.child(self.t("paper.source_report.reading")))
            .when_some(desk.error.clone(), |el, error| {
                el.child(feedback("paper-source-report-error", self.t("paper.source_report.failed"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                    [action_button("paper-source-report-retry", self.t("paper.source_report.retry"), ActionKind::Primary, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.load_source_reports(cx))).into_any_element()],
                    chrome,
                )))
            })
            .when(desk.loaded && desk.observations.is_empty() && desk.error.is_none(), |el| el.child(empty_state(self.t("paper.source_report.empty"), None, chrome)))
            .when(desk.loaded && !desk.observations.is_empty(), |el| el.child(self.source_report_form(busy, cx)))
            .when(!desk.reports.is_empty(), |el| el.child(self.source_report_list(busy, cx)))
            .when_some(desk.opened.clone(), |el, opened| el.child(self.opened_source_report(&opened, busy, cx)))
            .into_any_element()
    }

    fn source_report_form(&self, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let selected = self.source_reports.selected.len();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.source_report.include").replace("{count}", &selected.to_string())))
            .child(list_surface(chrome).children(self.source_reports.observations.iter().enumerate().map(|(index, item)| {
                let id = item.id.clone();
                let chosen = self.source_reports.selected.iter().any(|saved| saved == &item.id);
                let full = selected >= 64 && !chosen;
                list_row(("paper-source-observation", index), self.observation_label(item), None, None, chosen, None, chrome)
                    .when(!busy && !full, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(index) = this.source_reports.selected.iter().position(|saved| saved == &id) {
                            this.source_reports.selected.remove(index);
                        } else if this.source_reports.selected.len() < 64 {
                            this.source_reports.selected.push(id.clone());
                        }
                        cx.notify();
                    })))
            })))
            .child(Input::new(&self.source_reports.title).small())
            .child(Input::new(&self.source_reports.note).small())
            .child(action_button("paper-source-report-save", self.t("paper.source_report.save"), ActionKind::Primary, chrome, cx).disabled(busy || selected == 0).on_click(cx.listener(|this, _, _, cx| this.save_source_report(cx))))
            .into_any_element()
    }

    fn source_report_list(&self, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        list_surface(chrome).children(self.source_reports.reports.iter().enumerate().map(|(index, report)| {
            let id = report.id.clone();
            let open = self.source_reports.opened.as_ref().is_some_and(|opened| opened.id == report.id);
            list_row(("paper-source-report", index), report.title.clone(), Some(SharedString::from(self.t("paper.source_report.observations").replace("{count}", &report.count.to_string()))), None, open, None, chrome)
                .when(!busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_source_report(id.clone(), cx))))
        })).into_any_element()
    }

    fn opened_source_report(&self, opened: &OpenedSourceReport, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().child(opened.title.clone()))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.source_report.unresolved")))
            .children(opened.observations.iter().enumerate().map(|(index, item)| self.opened_observation(index, &opened.id, item, busy, cx)))
            .children(opened.interpretations.iter().enumerate().map(|(index, text)| div().id(("paper-source-note", index)).whitespace_normal().child(text.clone())))
            .into_any_element()
    }

    fn opened_observation(&self, index: usize, report_id: &str, item: &SourceObservationView, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let unavailable = item.available == Some(false);
        let ready = recorded_version_ready(item.available);
        let resource = item.resource_id.clone();
        let member = item.member_id.clone();
        let line = item.start_line;
        let span = (item.end > item.start).then_some((item.start, item.end));
        let image = item.kind == ObservationKind::Image;
        let listing = self.open_source_listing();
        let resource_id = resource.clone();
        let source_ready = move |archive: &str, member_id: &str, member_digest: &str| listing.as_ref().is_some_and(|(open_resource, archive_now, files)| recorded_source_ready(open_resource, archive_now, files, &resource_id, archive, member_id, member_digest));
        let can_open = source_ready(&item.archive_digest, &item.member_id, &item.member_digest) && (image || line >= 1);
        let report_id = report_id.to_string();
        let observation_id = item.id.clone();
        let recorded = item.kind == ObservationKind::Document && item.available == Some(true);
        let pdf_id = item.pdf_resource_id.clone();
        let can_pdf = self.bundle.as_ref().and_then(|open| open.detail.as_ref()).is_some_and(|detail| super::super::model::pdf_download_targets(detail).iter().any(|id| id == &pdf_id));
        let shown = self.source_reports.windows.as_ref().filter(|(id, _)| id == &item.id).map(|(_, windows)| windows.iter().enumerate().map(|(window_index, window)| self.recorded_window(index * 8 + window_index, window, cx)).collect::<Vec<_>>());
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().child(self.observation_label(item)))
            .when(!item.archive_digest.is_empty(), |el| el.child(list_row(("paper-source-archive", index), self.t("paper.texfile.archive"), Some(SharedString::from(item.archive_digest.clone())), None, false, None, chrome)))
            .when(!item.member_digest.is_empty(), |el| el.child(list_row(("paper-source-member", index), self.t("paper.texfile.member_sha"), Some(SharedString::from(item.member_digest.clone())), None, false, None, chrome)))
            .when(unavailable, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t(if item.legacy_scope { "paper.source_report.old" } else { "paper.source_report.unavailable" }))))
            .when(item.visual_unreviewed, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.source_report.visual"))))
            .when(recorded, |el| {
                el.child(action_button(("paper-source-window", index), self.t("paper.source_report.read"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| {
                    this.read_recorded_window(report_id.clone(), observation_id.clone(), cx);
                })))
            })
            .when_some(shown, |el, windows| el.children(windows))
            .when(can_open, |el| {
                el.child(action_button(("paper-source-open", index), self.t("paper.source_report.open"), ActionKind::Ghost, chrome, cx).disabled(busy || !ready).on_click(cx.listener(move |this, _, _, cx| {
                    this.open_recorded_member(resource.clone(), member.clone(), if image { None } else { Some(line) }, if image { None } else { span }, cx);
                })))
            })
            .children(item.matches.iter().enumerate().map(|(match_index, found)| {
                let label = self.t("paper.source_report.match").replace("{start}", &found.start_line.to_string()).replace("{end}", &found.end_line.to_string()).replace("{page}", &found.page.to_string());
                let path = if found.path.is_empty() { label.clone() } else { format!("{} · {label}", found.path) };
                let resource = item.resource_id.clone();
                let member = found.member_id.clone();
                let line = found.start_line;
                let span = (found.source_end > found.source_start).then_some((found.source_start, found.source_end));
                let document_id = found.document_id.clone();
                let file_digest = found.file_digest.clone();
                let page = found.page;
                let start = found.start;
                let end = found.end;
                let pdf_id = pdf_id.clone();
                div()
                    .whitespace_normal()
                    .child(path)
                    .when(!found.archive_digest.is_empty(), |row| row.child(list_row(("paper-source-match-archive", index * 8 + match_index), self.t("paper.texfile.archive"), Some(SharedString::from(found.archive_digest.clone())), None, false, None, chrome)))
                    .when(!found.member_digest.is_empty(), |row| row.child(list_row(("paper-source-match-member", index * 8 + match_index), self.t("paper.texfile.member_sha"), Some(SharedString::from(found.member_digest.clone())), None, false, None, chrome)))
                    .when(!found.document_id.is_empty(), |row| row.child(list_row(("paper-source-match-document", index * 8 + match_index), self.t("paper.texfile.pdf_document"), Some(SharedString::from(found.document_id.clone())), None, false, None, chrome)))
                    .when(!found.file_digest.is_empty(), |row| row.child(list_row(("paper-source-match-pdf", index * 8 + match_index), self.t("paper.texfile.pdf_sha"), Some(SharedString::from(found.file_digest.clone())), None, false, None, chrome)))
                    .when(source_ready(&found.archive_digest, &found.member_id, &found.member_digest) && line >= 1, |row| {
                        row.child(action_button(("paper-source-match", index * 8 + match_index), self.t("paper.source_report.source"), ActionKind::Ghost, chrome, cx).disabled(busy || !ready).on_click(cx.listener(move |this, _, _, cx| {
                            this.open_recorded_member(resource.clone(), member.clone(), Some(line), span, cx);
                        })))
                    })
                    .when(can_pdf, |row| {
                        row.child(action_button(("paper-source-pdf", index * 8 + match_index), self.t("paper.source_report.pdf").replace("{page}", &page.to_string()), ActionKind::Ghost, chrome, cx).disabled(busy || !ready).on_click(cx.listener(move |this, _, _, cx| {
                            this.open_compared_match(pdf_id.clone(), document_id.clone(), file_digest.clone(), page, start, end, cx);
                        })))
                    })
            }))
            .when(!item.limitations.is_empty(), |el| {
                el.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.source_report.identity").to_string()))
                    .children(item.limitations.iter().map(|limit| div().whitespace_normal().text_color(chrome.palette.text_muted).child(limit.clone())))
            })
            .into_any_element()
    }

    fn recorded_window(&self, index: usize, window: &RecordedWindow, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let heading = if window.unit == "original-html" {
            self.t("paper.source_report.html").replace("{start}", &window.start.to_string()).replace("{end}", &window.end.to_string())
        } else {
            self.t("paper.source_report.structured").replace("{unit}", &window.unit).replace("{block}", "").replace("{start}", &window.start.to_string()).replace("{end}", &window.end.to_string())
        };
        let cells = window.unit == "cells";
        let lines = if cells {
            window.items.iter().map(|item| format!("{} {} {}", item.row.unwrap_or(0), item.column.unwrap_or(0), item.text)).collect::<Vec<_>>().join("\n")
        } else {
            window.items.iter().map(|item| item.text.clone()).filter(|text| !text.is_empty()).collect::<Vec<_>>().join("\n")
        };
        div()
            .id(("paper-source-window-text", index))
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_color(chrome.palette.text_muted).child(heading))
            .when(!window.context.is_empty(), |el| el.child(div().whitespace_normal().child(window.context.clone())))
            .when(!window.content.is_empty(), |el| el.child(div().whitespace_normal().child(window.content.clone())))
            .when(!lines.is_empty(), |el| el.child(div().whitespace_normal().child(lines)))
            .when(window.unit == "images", |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.source_report.images"))))
            .children(window.limitations.iter().map(|limit| div().text_color(chrome.palette.text_muted).whitespace_normal().child(limit.clone())))
            .into_any_element()
    }

    fn read_recorded_window(&mut self, report_id: String, observation_id: String, cx: &mut Context<Self>) {
        if self.source_reports.busy { return; }
        let Some(bundle_id) = self.bundle.as_ref().and_then(|open| open.detail.as_ref().map(|detail| detail.id.clone())) else { return };
        let Some(body) = source_report_window_body(&bundle_id, &report_id, &observation_id) else { return };
        self.source_reports.window_ticket += 1;
        let ticket = self.source_reports.window_ticket;
        self.source_reports.busy = true;
        self.source_reports.reading = true;
        self.source_reports.windows = None;
        self.source_reports.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-report", body).map_err(|error| error.to_string())?;
                parse_recorded_windows(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.source_reports.window_ticket != ticket || this.source_reports.bundle_id != bundle_id { return; }
                this.source_reports.busy = false;
                this.source_reports.reading = false;
                match loaded {
                    Ok(windows) => this.source_reports.windows = Some((observation_id, windows)),
                    Err(error) => this.source_reports.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn observation_label(&self, item: &SourceObservationView) -> String {
        match item.kind {
            ObservationKind::Text => self.t("paper.source_report.text").replace("{path}", &item.path).replace("{start_line}", &item.start_line.to_string()).replace("{end_line}", &item.end_line.to_string()).replace("{start}", &item.start.to_string()).replace("{end}", &item.end.to_string()),
            ObservationKind::Image => self.t("paper.source_report.image").replace("{path}", &item.path),
            ObservationKind::Document => item.scopes.iter().map(|scope| {
                let key = if scope.unit == "original-html" { "paper.source_report.html" } else { "paper.source_report.structured" };
                self.t(key).replace("{unit}", &scope.unit).replace("{block}", &scope.block_id).replace("{start}", &scope.start.to_string()).replace("{end}", &scope.end.to_string())
            }).collect::<Vec<_>>().join("; "),
            ObservationKind::Comparison => self.t(if item.matched { "paper.source_report.matches" } else { "paper.source_report.no_match" }).replace("{count}", &item.matches.len().to_string()),
        }
    }

    fn save_source_report(&mut self, cx: &mut Context<Self>) {
        if self.source_reports.busy { return; }
        let Some(bundle_id) = self.bundle.as_ref().and_then(|open| open.detail.as_ref().map(|detail| detail.id.clone())) else { return };
        let typed = self.source_reports.title.read(cx).value().to_string();
        let title = if typed.trim().is_empty() { self.t("paper.source_report.default_title").to_string() } else { typed };
        let note = self.source_reports.note.read(cx).value().to_string();
        let Some(body) = source_report_create_body(&bundle_id, &title, &self.source_reports.selected, &note) else {
            self.source_reports.error = Some(self.t("paper.source_report.failed").to_string());
            cx.notify();
            return;
        };
        self.source_reports.ticket += 1;
        let ticket = self.source_reports.ticket;
        self.source_reports.busy = true;
        self.source_reports.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-report", body).map_err(|error| error.to_string())?;
                parse_opened_source_report(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.source_reports.ticket != ticket || this.source_reports.bundle_id != bundle_id { return; }
                this.source_reports.busy = false;
                match saved {
                    Ok(opened) => {
                        this.source_reports.opened = Some(opened);
                        this.source_reports.selected.clear();
                        this.fetch_source_reports(false, cx);
                    }
                    Err(error) => this.source_reports.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn open_source_report(&mut self, report_id: String, cx: &mut Context<Self>) {
        if self.source_reports.busy { return; }
        let Some(bundle_id) = self.bundle.as_ref().and_then(|open| open.detail.as_ref().map(|detail| detail.id.clone())) else { return };
        let Some(body) = source_report_read_body(&bundle_id, &report_id) else { return };
        self.source_reports.ticket += 1;
        let ticket = self.source_reports.ticket;
        self.source_reports.busy = true;
        self.source_reports.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let opened = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-report", body).map_err(|error| error.to_string())?;
                parse_opened_source_report(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.source_reports.ticket != ticket || this.source_reports.bundle_id != bundle_id { return; }
                this.source_reports.busy = false;
                match opened {
                    Ok(report) => this.source_reports.opened = Some(report),
                    Err(error) => this.source_reports.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn close_saved_source_report(&mut self) {
        let desk = &mut self.source_reports;
        desk.saved_id.clear();
        desk.saved = None;
        desk.saved_error = None;
        desk.saved_busy = false;
        desk.saved_reading = false;
        desk.saved_ticket = desk.saved_ticket.wrapping_add(1);
        desk.saved_windows = None;
    }

    pub(super) fn load_saved_source_report(&mut self, report_id: String, cx: &mut Context<Self>) {
        let Some(body) = source_report_saved_body(&report_id) else { return };
        self.source_reports.saved_id = report_id.clone();
        self.source_reports.saved = None;
        self.source_reports.saved_windows = None;
        self.source_reports.saved_error = None;
        self.source_reports.saved_busy = true;
        self.source_reports.saved_reading = false;
        self.source_reports.saved_ticket = self.source_reports.saved_ticket.wrapping_add(1);
        let ticket = self.source_reports.saved_ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let opened = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-report", body).map_err(|error| error.to_string())?;
                parse_opened_source_report(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.source_reports.saved_ticket != ticket || this.source_reports.saved_id != report_id { return; }
                this.source_reports.saved_busy = false;
                match opened {
                    Ok(report) => this.source_reports.saved = Some(report),
                    Err(error) => this.source_reports.saved_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    pub(super) fn saved_source_report(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.source_reports.saved_id.is_empty() { return None; }
        let desk = &self.source_reports;
        let busy = desk.saved_busy || desk.saved_reading;
        let retry = desk.saved_id.clone();
        let opened = desk.saved.clone();
        let body = opened.as_ref().map(|opened| self.saved_source_body(opened, busy, cx));
        let chrome = Chrome::from_app(cx);
        Some(div()
            .id("paper-saved-source-report")
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(action_button("paper-saved-source-close", self.t("paper.source_report.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| { this.close_saved_source_report(); cx.notify(); })))
            .when(desk.saved_busy && opened.is_none(), |el| el.child(self.t("paper.source_report.loading")))
            .when(desk.saved_reading, |el| el.child(self.t("paper.source_report.reading")))
            .when_some(desk.saved_error.clone(), |el, error| {
                el.child(feedback("paper-saved-source-error", self.t("paper.source_report.failed"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                    [action_button("paper-saved-source-retry", self.t("paper.source_report.retry"), ActionKind::Primary, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.load_saved_source_report(retry.clone(), cx))).into_any_element()],
                    chrome,
                )))
            })
            .when_some(body, |el, body| el.child(body))
            .into_any_element())
    }

    fn saved_source_body(&self, opened: &OpenedSourceReport, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let observations: Vec<_> = opened.observations.iter().enumerate().map(|(index, item)| self.saved_observation(index, &opened.id, item, busy, cx)).collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(pero_theme::TYPE_HEADING)).child(opened.title.clone()))
            .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.source_report.saved_note").to_string()))
            .children(opened.interpretations.iter().map(|text| div().whitespace_normal().child(text.clone())))
            .children(observations)
            .into_any_element()
    }

    fn saved_observation(&self, index: usize, report_id: &str, item: &SourceObservationView, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let available = item.available == Some(true);
        let report_id = report_id.to_string();
        let observation_id = item.id.clone();
        let document = item.kind == ObservationKind::Document;
        let shown = self.source_reports.saved_windows.as_ref().filter(|(id, _)| id == &item.id).map(|(_, windows)| windows.iter().enumerate().map(|(window_index, window)| self.recorded_window(index * 8 + window_index, window, cx)).collect::<Vec<_>>());
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().child(self.observation_label(item)))
            .when(!item.archive_digest.is_empty(), |el| el.child(list_row(("paper-saved-source-archive", index), self.t("paper.texfile.archive"), Some(SharedString::from(item.archive_digest.clone())), None, false, None, chrome)))
            .when(!item.member_digest.is_empty(), |el| el.child(list_row(("paper-saved-source-member", index), self.t("paper.texfile.member_sha"), Some(SharedString::from(item.member_digest.clone())), None, false, None, chrome)))
            .when(document, |el| {
                el.child(action_button(("paper-saved-source-window", index), self.t("paper.source_report.read"), ActionKind::Ghost, chrome, cx).disabled(busy || !available).on_click(cx.listener(move |this, _, _, cx| {
                    this.read_saved_window(report_id.clone(), observation_id.clone(), cx);
                })))
            })
            .when(!available, |el| el.child(div().whitespace_normal().text_color(chrome.palette.warning).child(self.t("paper.source_report.saved_unavailable").to_string())))
            .when(!document, |el| el.child(div().whitespace_normal().child(self.t("paper.source_report.bundle_only").to_string())))
            .when_some(shown, |el, windows| el.children(windows))
            .when(!item.limitations.is_empty(), |el| {
                el.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.source_report.identity").to_string()))
                    .children(item.limitations.iter().map(|limit| div().whitespace_normal().text_color(chrome.palette.text_muted).child(limit.clone())))
            })
            .into_any_element()
    }

    fn read_saved_window(&mut self, report_id: String, observation_id: String, cx: &mut Context<Self>) {
        if self.source_reports.saved_busy || self.source_reports.saved_reading { return; }
        let Some(body) = source_report_saved_window_body(&report_id, &observation_id) else { return };
        self.source_reports.saved_ticket = self.source_reports.saved_ticket.wrapping_add(1);
        let ticket = self.source_reports.saved_ticket;
        self.source_reports.saved_reading = true;
        self.source_reports.saved_windows = None;
        self.source_reports.saved_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-report", body).map_err(|error| error.to_string())?;
                parse_recorded_windows(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.source_reports.saved_ticket != ticket || this.source_reports.saved_id != report_id { return; }
                this.source_reports.saved_reading = false;
                match loaded {
                    Ok(windows) => this.source_reports.saved_windows = Some((observation_id, windows)),
                    Err(error) => this.source_reports.saved_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }
}
