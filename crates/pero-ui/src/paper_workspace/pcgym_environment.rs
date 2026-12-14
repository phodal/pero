//! The PC-Gym panel can inspect the configured interpreter. Nothing is installed or started.
use super::super::pcgym_env::{environment_current, parse_pcgym_environment, PcgymEnvironment, PcgymSoftware};
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{action_button, feedback, list_row, ActionKind, Chrome, SPACE_8};

impl PaperWorkspace {
    pub(super) fn clear_pcgym_environment(&mut self) {
        self.pcgym.env_open = false;
        self.pcgym.env_busy = false;
        self.pcgym.env_error = None;
        self.pcgym.env_report = None;
        self.pcgym.env_json = None;
        self.pcgym.env_retained = false;
        self.pcgym.env_ticket = self.pcgym.env_ticket.wrapping_add(1);
    }

    pub(super) fn pcgym_environment(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let open = self.pcgym.env_open;
        let busy = self.pcgym.env_busy;
        let report = self.pcgym.env_report.clone();
        let retained = self.pcgym.env_retained && report.is_some();
        let error = self.pcgym.env_error.clone();
        let exportable = self.pcgym.env_json.is_some();
        let current = report.as_ref().is_some_and(|item| environment_current(item.observed_at_ms, now_ms()));
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button("paper-pcgym-environment", self.t("paper.pcgym.env"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_pcgym_environment(cx))),
            )
            .when(open, |row| {
                row.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.pcgym.env.no_change").to_string()))
                    .when(busy, |row| row.child(div().text_color(chrome.palette.text_muted).child(self.t(if report.is_some() { "paper.pcgym.env.refreshing" } else { "paper.pcgym.env.checking" }).to_string())))
                    .when(retained, |row| row.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.pcgym.env.retained").to_string())))
                    .when_some(error, |row, error| row.child(feedback("paper-pcgym-environment-error", self.t("paper.pcgym.env"), error, pero_theme::FeedbackKind::Error, chrome)))
                    .when_some(report, |row, report| row.child(self.environment_report(&report, current, chrome)))
                    .child(
                        div()
                            .flex()
                            .gap(chrome.geo(SPACE_8))
                            .child(action_button("paper-pcgym-environment-check", self.t("paper.pcgym.env.check"), ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.inspect_pcgym_environment(cx))))
                            .child(action_button("paper-pcgym-environment-export", self.t("paper.pcgym.env.export"), ActionKind::Ghost, chrome, cx).disabled(!exportable).on_click(cx.listener(|this, _, _, cx| this.export_pcgym_environment(cx))))
                            .child(action_button("paper-pcgym-environment-close", self.t("paper.evidence.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                                this.pcgym.env_open = false;
                                this.pcgym.env_ticket = this.pcgym.env_ticket.wrapping_add(1);
                                this.pcgym.env_busy = false;
                                cx.notify();
                            }))),
                    )
            })
            .into_any_element()
    }

    fn environment_report(&self, report: &PcgymEnvironment, current: bool, chrome: Chrome) -> AnyElement {
        let observed = super::pdf_text::local_instant(&observed_stamp(report.observed_at_ms), self.locale == "zh-CN");
        let mut software = Vec::new();
        for (index, item) in report.software.iter().enumerate() {
            software.push(list_row(("paper-pcgym-software", index), item.name.clone(), Some(SharedString::from(self.software_version(item))), None, false, None, chrome).into_any_element());
        }
        let mut required = Vec::new();
        for (index, line) in report.required.iter().enumerate() {
            required.push(list_row(("paper-pcgym-required", index), line.clone(), None, None, false, None, chrome).into_any_element());
        }
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().child(self.t(if report.matched { "paper.pcgym.env.matched" } else { "paper.pcgym.env.blocked" }).to_string()))
            .child(list_row("paper-pcgym-python", self.t("paper.pcgym.env.python"), Some(SharedString::from(report.python.clone())), None, false, None, chrome))
            .child(list_row("paper-pcgym-platform", self.t("paper.pcgym.env.platform"), Some(SharedString::from(report.platform.clone())), None, false, None, chrome))
            .when(!observed.is_empty(), |row| row.child(list_row("paper-pcgym-observed", self.t("paper.pcgym.env.observed"), Some(SharedString::from(observed)), None, false, None, chrome)))
            .when(!current, |row| row.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.pcgym.env.stale").to_string())))
            .when(!report.missing.is_empty(), |row| {
                row.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.pcgym.env.missing_note").to_string()))
                    .children(report.missing.iter().enumerate().map(|(index, line)| list_row(("paper-pcgym-missing", index), line.clone(), Some(SharedString::from(self.t("paper.pcgym.env.missing"))), None, false, None, chrome)))
            })
            .when(!software.is_empty(), |row| row.child(div().child(self.t("paper.pcgym.env.software").to_string())).children(software))
            .child(div().child(self.t("paper.pcgym.env.requirements").to_string()))
            .children(required)
            .child(list_row("paper-pcgym-profile", self.t("paper.pcgym.env.identity"), Some(SharedString::from(report.profile_id.clone())), None, false, None, chrome))
            .child(list_row("paper-pcgym-evidence", self.t("paper.pcgym.env.evidence"), Some(SharedString::from(self.t("paper.pcgym.env.metadata"))), None, false, None, chrome))
            .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.pcgym.env.scope").to_string()))
            .into_any_element()
    }

    fn software_version(&self, item: &PcgymSoftware) -> String {
        let missing = self.t("paper.pcgym.env.missing").to_string();
        match item.status {
            Some("probe_failed") => self.t("paper.pcgym.env.probe_failed").to_string(),
            Some("unsupported") => self.t("paper.pcgym.env.unsupported").to_string(),
            Some("missing") => missing,
            _ => item.version.clone().filter(|version| !version.is_empty()).unwrap_or(missing),
        }
    }

    fn toggle_pcgym_environment(&mut self, cx: &mut Context<Self>) {
        if self.pcgym.env_open {
            self.pcgym.env_open = false;
            self.pcgym.env_ticket = self.pcgym.env_ticket.wrapping_add(1);
            self.pcgym.env_busy = false;
            cx.notify();
            return;
        }
        self.pcgym.env_open = true;
        self.inspect_pcgym_environment(cx);
    }

    fn inspect_pcgym_environment(&mut self, cx: &mut Context<Self>) {
        if self.pcgym.env_busy {
            return;
        }
        self.pcgym.env_ticket = self.pcgym.env_ticket.wrapping_add(1);
        let ticket = self.pcgym.env_ticket;
        self.pcgym.env_busy = true;
        self.pcgym.env_error = None;
        self.pcgym.env_retained = false;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move { apps.inspect_pcgym().map_err(|error| error.to_string()) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.pcgym.env_ticket != ticket {
                    cx.notify();
                    return;
                }
                this.pcgym.env_busy = false;
                match loaded {
                    Ok(bytes) => match parse_pcgym_environment(&bytes) {
                        Ok(report) => {
                            this.pcgym.env_json = Some(String::from_utf8_lossy(&bytes).into_owned());
                            this.pcgym.env_report = Some(report);
                            this.pcgym.env_error = None;
                            this.pcgym.env_retained = false;
                        }
                        Err(key) => {
                            this.pcgym.env_retained = this.pcgym.env_report.is_some();
                            this.pcgym.env_error = Some(this.t(key).to_string());
                        }
                    },
                    Err(error) => {
                        let (drop, unavailable) = inspection_status(&error);
                        if drop {
                            this.pcgym.env_report = None;
                            this.pcgym.env_json = None;
                        }
                        this.pcgym.env_retained = !drop && this.pcgym.env_report.is_some();
                        this.pcgym.env_error = Some(if unavailable { this.t("paper.pcgym.env.unavailable").to_string() } else { error });
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn export_pcgym_environment(&mut self, cx: &mut Context<Self>) {
        let Some(json) = self.pcgym.env_json.clone() else { return };
        let Some(report) = self.pcgym.env_report.clone() else { return };
        let name = format!("environment-paper-agent.pcgym-{}.json", report.observed_at_ms);
        let directory = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&directory, Some(&name));
        let bytes = json.into_bytes();
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            let Ok(Ok(Some(path))) = selected else { return };
            let saved = path.file_name().and_then(|file| file.to_str()).unwrap_or(name.as_str()).to_string();
            let written = cx.background_executor().spawn(async move { std::fs::write(&path, bytes).map_err(|error| error.to_string()) }).await;
            let _ = this.update(cx, |this, cx| {
                match written {
                    Ok(()) => {
                        this.pcgym.saved = Some(this.t("paper.pdf.downloaded").replace("{name}", &saved));
                        this.pcgym.env_error = None;
                    }
                    Err(error) => this.pcgym.env_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn inspection_status(error: &str) -> (bool, bool) {
    let status = error.split_once(' ').map(|(code, _)| code).unwrap_or("");
    (matches!(status, "401" | "403" | "404" | "410"), matches!(status, "404" | "405"))
}

fn now_ms() -> u64 {
    u64::try_from(chrono::Utc::now().timestamp_millis()).unwrap_or(0)
}

fn observed_stamp(ms: u64) -> String {
    let Ok(seconds) = i64::try_from(ms / 1000) else { return String::new() };
    let nanos = u32::try_from((ms % 1000) * 1_000_000).unwrap_or(0);
    chrono::DateTime::from_timestamp(seconds, nanos).map(|time| time.to_rfc3339()).unwrap_or_default()
}
