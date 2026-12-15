//! Format an arXiv paper from its reviewed official HTML, with TeX when that version has an archive.
use std::time::Duration;

use gpui::{prelude::*, *};
use gpui_kit::component::Disableable;
use pero_theme::{action_button, feedback, feedback_actions, list_row, ActionKind, Chrome};

use super::super::html_reading::{parse_reading_choice, parse_reading_review, reading_confirm_body, reading_path, reading_review_body, ReadingOffer, ReadingProgress};
use super::super::library_files::{acquire_body, poll_limit};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn reading_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.html.document_id.is_empty() {
            return None;
        }
        let paper = self.reading.as_ref().and_then(|item| item.record.as_ref())?;
        if paper.source == "local-pdf" || (self.html.review_url.is_empty() && self.html.reading.is_none() && !self.html.reading_busy && self.html.reading_error.is_none()) {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let offer = self.html.reading.clone();
        let busy = self.html.reading_busy;
        let tex = self.html.reading_tex;
        let error = self.html.reading_error.clone();
        let failed = error.is_some();
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(pero_theme::SPACE_8))
                .when(offer.is_none() && !busy && !failed, |el| {
                    el.child(
                        action_button("paper-html-format", self.t("paper.html.format"), ActionKind::Ghost, chrome, cx)
                            .disabled(self.html.preparing || self.html.busy)
                            .on_click(cx.listener(|this, _, _, cx| this.start_reading_review(false, cx))),
                    )
                })
                .when(busy && offer.is_none(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.html.reading_checking"))))
                .when_some(offer, |el, offer| {
                    let url = offer.html_url.clone();
                    let tex_url = offer.tex_url.clone();
                    el.child(
                        list_row("paper-html-reading-version", format!("arXiv {}", offer.version), Some(url.clone().into()), None, false, None, chrome)
                            .cursor_pointer()
                            .on_click(cx.listener(move |_, _, _, cx| cx.emit(super::super::model::PaperLink { url: url.clone() }))),
                    )
                    .when(!tex_url.is_empty(), |row| {
                        let label = self.t(if tex { "paper.html.reading_on" } else { "paper.html.reading_off" });
                        row.child(
                            list_row("paper-html-reading-tex", self.t("paper.html.reading_tex"), Some(label.into()), None, tex, None, chrome)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.html.reading_tex = !this.html.reading_tex;
                                    cx.notify();
                                })),
                        )
                    })
                    .child(
                        action_button("paper-html-reading-download", self.t("paper.html.reading_download"), ActionKind::Primary, chrome, cx)
                            .disabled(busy || self.html.preparing)
                            .on_click(cx.listener(|this, _, _, cx| this.confirm_reading(cx))),
                    )
                })
                .when(busy || offer_present(&self.html.reading), |el| {
                    el.child(action_button("paper-html-reading-cancel", self.t("paper.html.reading_cancel"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.stop_reading_review(cx))))
                })
                .when_some(error, |el, error| {
                    let message = self.reading_message(&error);
                    el.child(feedback("paper-html-reading-error", self.t("paper.html.reading_failed"), message, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                        [action_button("paper-html-reading-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                            .disabled(busy || self.html.preparing)
                            .on_click(cx.listener(|this, _, _, cx| this.start_reading_review(true, cx)))
                            .into_any_element()],
                        chrome,
                    )))
                })
                .into_any_element(),
        )
    }

    fn reading_message(&self, error: &str) -> String {
        match error {
            "still" => self.t("paper.html.reading_waiting").to_string(),
            "failed" => self.t("paper.html.reading_failed").to_string(),
            other => other.to_string(),
        }
    }

    fn start_reading_review(&mut self, refresh: bool, cx: &mut Context<Self>) {
        if self.html.reading_busy || self.html.preparing || self.html.review_url.is_empty() || !self.html.document_id.is_empty() {
            return;
        }
        let paper_id = self.html.paper_id.clone();
        let Some(path) = reading_path(&paper_id) else { return };
        let generation = self.html.generation;
        self.html.reading_ticket = self.html.reading_ticket.wrapping_add(1);
        let ticket = self.html.reading_ticket;
        self.html.reading_busy = true;
        self.html.reading = None;
        self.html.reading_tex = false;
        self.html.reading_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let outcome = review_until_ready(apps, path, refresh, generation, ticket, &this, cx).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.reading_ticket != ticket {
                    return;
                }
                this.html.reading_busy = false;
                match outcome {
                    Ok(ReadingProgress::Ready(offer)) => this.html.reading = Some(offer),
                    Ok(ReadingProgress::Stopped(message)) => this.html.reading_error = Some(if message.is_empty() { "failed".to_string() } else { message }),
                    Ok(ReadingProgress::Wait { .. }) => this.html.reading_error = Some("still".to_string()),
                    Err(error) if error == "cancelled" => {}
                    Err(error) => this.html.reading_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn confirm_reading(&mut self, cx: &mut Context<Self>) {
        if self.html.reading_busy || self.html.preparing {
            return;
        }
        let Some(offer) = self.html.reading.clone() else { return };
        let tex = self.html.reading_tex && !offer.tex_url.is_empty();
        let Some(body) = reading_confirm_body(&offer.draft_id, &offer.review_id, tex) else { return };
        let paper_id = self.html.paper_id.clone();
        let Some(path) = reading_path(&paper_id) else { return };
        let generation = self.html.generation;
        self.html.reading_ticket = self.html.reading_ticket.wrapping_add(1);
        let ticket = self.html.reading_ticket;
        self.html.reading_busy = true;
        self.html.reading_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move { confirm_reading(apps, path, body).await }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.reading_ticket != ticket {
                    return;
                }
                this.html.reading_busy = false;
                match saved {
                    Ok(choice) => {
                        this.html.reading = None;
                        this.html.reading_tex = false;
                        this.prepare_html(choice.source_bundle, choice.source_resource, false, cx);
                    }
                    Err(error) => {
                        this.html.reading_error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn stop_reading_review(&mut self, cx: &mut Context<Self>) {
        self.html.reading_ticket = self.html.reading_ticket.wrapping_add(1);
        self.html.reading_busy = false;
        self.html.reading = None;
        self.html.reading_tex = false;
        self.html.reading_error = None;
        cx.notify();
    }
}

fn offer_present(offer: &Option<ReadingOffer>) -> bool {
    offer.is_some()
}

async fn review_until_ready(apps: crate::native_apps::NativeApps, path: String, refresh: bool, generation: u64, ticket: u64, this: &gpui::WeakEntity<PaperWorkspace>, cx: &mut gpui::AsyncApp) -> Result<ReadingProgress, String> {
    let mut body = reading_review_body(None, refresh).ok_or_else(|| "Invalid reading review".to_string())?;
    let mut polls = 0u32;
    loop {
        current(this, cx, generation, ticket).await?;
        let posted = {
            let apps = apps.clone();
            let path = path.clone();
            let body = body.clone();
            cx.background_executor().spawn(async move { apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string()) }).await?
        };
        match parse_reading_review(&posted)? {
            ReadingProgress::Wait { draft_id } => {
                if polls == poll_limit() {
                    return Ok(ReadingProgress::Wait { draft_id });
                }
                polls += 1;
                cx.background_executor().timer(Duration::from_millis(700)).await;
                body = reading_review_body(Some(&draft_id), false).ok_or_else(|| "Invalid reading review".to_string())?;
            }
            progress => return Ok(progress),
        }
    }
}

async fn confirm_reading(apps: crate::native_apps::NativeApps, path: String, body: Vec<u8>) -> Result<super::super::html_reading::ReadingChoice, String> {
    let bytes = apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string())?;
    let choice = parse_reading_choice(&bytes)?;
    for resource_id in &choice.source_ids {
        let Some(start) = acquire_body("start", &choice.bundle_id, resource_id) else { continue };
        apps.app_api("paper-agent", "POST", "/api/research/source", start).map_err(|error| error.to_string())?;
    }
    Ok(choice)
}

async fn current(this: &gpui::WeakEntity<PaperWorkspace>, cx: &mut gpui::AsyncApp, generation: u64, ticket: u64) -> Result<(), String> {
    this.update(cx, |this, _| this.html.generation == generation && this.html.reading_ticket == ticket).map_err(|_| "cancelled".to_string())?.then_some(()).ok_or_else(|| "cancelled".to_string())
}
