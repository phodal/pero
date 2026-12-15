//! A saved TeX archive names the download that produced it and the record found before that download.
use gpui_kit::{component::{Disableable, Icon}, prelude::*, *};
use pero_theme::{action_button, feedback, list_row, ActionKind, Chrome, FeedbackKind, SPACE_4, SPACE_8, SPACE_12, TYPE_BODY, TYPE_CAPTION};

use super::super::super::model::{asset_size, open_link, source_action, source_can_browse, source_status_key, BundleResource, PaperLink, PdfAction, SourceDownload};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn source_download_row(
        &self,
        index: usize,
        resource_id: &str,
        resource: Option<&BundleResource>,
        single: bool,
        download: Option<SourceDownload>,
        busy: bool,
        running: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let facts = self.tex_source_facts(index, resource_id, resource, download.as_ref(), cx);
        let chrome = Chrome::from_app(cx);
        let unknown = self.bundle.as_ref().is_some_and(|open| open.sources_error.is_some());
        let status_key = if unknown {
            "paper.download.unknown"
        } else {
            download.as_ref().map(source_status_key).unwrap_or("paper.texsource.checking")
        };
        let status = self.t(status_key);
        let display_title = if single {
            self.t("paper.texsource.title").to_string()
        } else if let Some(resource) = resource {
            if !resource.fact.identity.is_empty() {
                resource.fact.identity.clone()
            } else if !resource.title.is_empty() {
                resource.title.clone()
            } else {
                self.t("paper.texsource.title").to_string()
            }
        } else {
            self.t("paper.texsource.title").to_string()
        };
        let revision_label = download
            .as_ref()
            .map(|item| item.revision.clone())
            .filter(|revision| !revision.is_empty())
            .or_else(|| resource.map(|item| item.revision.clone()).filter(|revision| !revision.is_empty()))
            .unwrap_or_else(|| self.t("paper.texsource.version_missing").to_string());
        let action = download.as_ref().and_then(source_action);
        let saved_id = download.as_ref().map(|item| item.resource_id.clone());
        let browsable = download.as_ref().is_some_and(source_can_browse).then(|| saved_id.clone()).flatten();
        let error = download.as_ref().filter(|item| !item.error.is_empty()).map(|item| item.error.clone());
        let receipt = download.as_ref().filter(|item| item.has_receipt);
        div()
            .py(chrome.geo(SPACE_12))
            .border_b(px(0.5))
            .border_color(chrome.palette.border)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(chrome.geo(SPACE_12))
                    .min_w_0()
                    .child(
                        Icon::default()
                            .path(pero_chat_ui::assets::UiIcon::FileCode.path())
                            .flex_shrink_0()
                            .text_color(chrome.palette.text_muted),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(chrome.geo(SPACE_4))
                            .child(
                                div()
                                    .text_size(chrome.text(TYPE_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(display_title),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x(chrome.geo(SPACE_12))
                                    .gap_y(chrome.geo(SPACE_4))
                                    .text_size(chrome.text(TYPE_CAPTION))
                                    .text_color(chrome.palette.text_muted)
                                    .child(revision_label)
                                    .when_some(receipt.and_then(|item| item.size), |meta, size| meta.child(asset_size(size)))
                                    .when_some(receipt, |meta, item| {
                                        meta.child(self.t("paper.texsource.files").replace("{n}", &item.member_count.to_string()))
                                    })
                                    .when_some(receipt, |meta, item| {
                                        meta.child(self.t("paper.texsource.tex").replace("{n}", &item.tex_count.to_string()))
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(chrome.text(TYPE_CAPTION))
                            .text_color(chrome.palette.text_muted)
                            .child(status),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(chrome.geo(SPACE_8))
                            .when_some(browsable, |actions, resource_id| {
                                actions.child(
                                    action_button(("paper-texsource-files", index), self.t("paper.texfile.browse"), ActionKind::Ghost, chrome, cx)
                                        .disabled(busy)
                                        .on_click(cx.listener(move |this, _, _, cx| this.load_source_files(resource_id.clone(), cx))),
                                )
                            })
                            .when_some(action.zip(saved_id.clone()), |actions, (action, resource_id)| {
                                let operation = if action == PdfAction::Cancel { "cancel" } else { "start" };
                                actions.child(
                                    action_button(("paper-texsource-action", index), self.t(super::source_action_key(action)), ActionKind::Ghost, chrome, cx)
                                        .disabled(busy || (operation == "start" && (running || unknown)))
                                        .on_click(cx.listener(move |this, _, _, cx| this.operate_source(operation, resource_id.clone(), cx))),
                                )
                            })
                            .when(!unknown, |actions| {
                                actions.child(
                                    action_button(("paper-texsource-refresh", index), self.t("paper.texsource.refresh"), ActionKind::Ghost, chrome, cx)
                                        .disabled(busy)
                                        .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::Refresh.path()))
                                        .on_click(cx.listener(|this, _, _, cx| this.load_source_status(cx))),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .pl(px(30.))
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .when_some(error, |el, error| {
                        el.child(feedback(("paper-texsource-file-error", index), self.t("paper.texsource.failed"), error, FeedbackKind::Error, chrome))
                    })
                    .child(facts),
            )
            .into_any_element()
    }

    fn tex_source_facts(&self, index: usize, resource_id: &str, resource: Option<&BundleResource>, download: Option<&SourceDownload>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let open = self.bundle.as_ref().and_then(|bundle| bundle.source_facts.as_deref()) == Some(resource_id);
        let id = resource_id.to_string();
        let mut rows = Vec::new();
        if open {
            if let Some(download) = download.filter(|item| item.has_receipt) {
                let retrieved = super::super::pdf_text::local_instant(&download.fetched_at, self.locale == "zh-CN");
                let rebuilt = super::super::pdf_text::local_instant(&download.rebuilt_at, self.locale == "zh-CN");
                let restored = super::super::pdf_text::local_instant(&download.restored_at, self.locale == "zh-CN");
                for (link_id, label, url) in [(("paper-tex-source", index), self.t("paper.pdf.source_page"), download.source_page.as_str()), (("paper-tex-request", index), self.t("paper.pdf.request"), download.request_url.as_str()), (("paper-tex-final", index), self.t("paper.pdf.final"), download.final_url.as_str())] {
                    if url.is_empty() {
                        continue;
                    }
                    let url = url.to_string();
                    rows.push(
                        list_row(link_id, label, Some(SharedString::from(url.clone())), None, false, None, chrome)
                            .when(open_link(&url), |row| row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))))
                            .into_any_element(),
                    );
                }
                if !retrieved.is_empty() {
                    rows.push(list_row(("paper-tex-retrieved", index), self.t("paper.pdf.retrieved"), Some(SharedString::from(retrieved)), None, false, None, chrome).into_any_element());
                }
                let format = source_format(download);
                if !format.is_empty() {
                    rows.push(list_row(("paper-tex-format", index), self.t("paper.texsource.format"), Some(SharedString::from(format)), None, false, None, chrome).into_any_element());
                }
                if !download.digest.is_empty() {
                    rows.push(list_row(("paper-tex-digest", index), self.t("paper.source.digest"), Some(SharedString::from(download.digest.clone())), None, false, None, chrome).into_any_element());
                }
                let work = if download.work_identity.is_empty() { self.t("paper.texsource.unresolved").to_string() } else { download.work_identity.clone() };
                let revision = if download.revision.is_empty() { self.t("paper.texsource.version_missing").to_string() } else { download.revision.clone() };
                rows.push(list_row(("paper-tex-work", index), self.t("paper.texsource.work"), Some(SharedString::from(format!("{work} / {revision}"))), None, false, None, chrome).into_any_element());
                if !download.byte_version.is_empty() {
                    rows.push(list_row(("paper-tex-bytes", index), self.t("paper.texsource.bytes"), Some(SharedString::from(download.byte_version.clone())), None, false, None, chrome).into_any_element());
                }
                if !rebuilt.is_empty() {
                    rows.push(list_row(("paper-tex-rebuilt", index), self.t("paper.texsource.rebuilt"), Some(SharedString::from(rebuilt)), None, false, None, chrome).into_any_element());
                }
                if !restored.is_empty() {
                    rows.push(list_row(("paper-tex-restored", index), self.t("paper.pdf.restored"), Some(SharedString::from(restored)), None, false, None, chrome).into_any_element());
                }
                if !download.restore_url.is_empty() {
                    let url = download.restore_url.clone();
                    rows.push(
                        list_row(("paper-tex-restore-url", index), self.t("paper.pdf.restore_url"), Some(SharedString::from(url.clone())), None, false, None, chrome)
                            .when(open_link(&url), |row| row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))))
                            .into_any_element(),
                    );
                }
            }
            rows.push(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.texsource.discovery").to_string()).into_any_element());
            if let Some(resource) = resource {
                if !resource.title.is_empty() {
                    rows.push(div().whitespace_normal().child(resource.title.clone()).into_any_element());
                }
                if !resource.url.is_empty() {
                    let url = resource.url.clone();
                    rows.push(
                        list_row(("paper-tex-found", index), self.t("paper.source.url"), Some(SharedString::from(url.clone())), None, false, None, chrome)
                            .when(open_link(&url), |row| row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))))
                            .into_any_element(),
                    );
                }
                for (warning_index, warning) in resource.unresolved.iter().enumerate().take(8) {
                    rows.push(feedback(("paper-tex-unresolved", index * 8 + warning_index), warning.clone(), "", FeedbackKind::Warning, chrome).into_any_element());
                }
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button(("paper-tex-details", index), self.t("paper.texsource.details"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_source_facts(id.clone(), cx))),
            )
            .children(rows)
            .into_any_element()
    }

    fn toggle_source_facts(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_mut() else { return };
        open.source_facts = if open.source_facts.as_deref() == Some(id.as_str()) { None } else { Some(id) };
        cx.notify();
    }
}

#[derive(Clone)]
pub(super) enum SourceBrowseRetry {
    List(String),
    File(String, u32),
    Offset(String, u32, Option<u32>),
    Image(String),
    Compare(String),
}

impl PaperWorkspace {
    pub(super) fn retry_source_browse(&mut self, cx: &mut Context<Self>) {
        let Some(retry) = self.bundle.as_ref().and_then(|open| open.file_retry.clone()) else { return };
        match retry {
            SourceBrowseRetry::List(id) => self.load_source_files(id, cx),
            SourceBrowseRetry::File(id, line) => self.read_source_file(id, line, None, None, cx),
            SourceBrowseRetry::Offset(id, start, end) => self.read_source_file(id, 1, Some(start), end, cx),
            SourceBrowseRetry::Image(id) => self.read_source_image(id, cx),
            SourceBrowseRetry::Compare(id) => self.compare_source(id, cx),
        }
    }
}

fn source_format(download: &SourceDownload) -> String {
    match (download.file_format.is_empty(), download.mime.is_empty()) {
        (true, true) => String::new(),
        (false, true) => download.file_format.clone(),
        (true, false) => download.mime.clone(),
        (false, false) => format!("{} / {}", download.file_format, download.mime),
    }
}