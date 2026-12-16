//! The collection page surface: pinned references first, operational details on demand.
use super::OpenBundle;
use super::super::{PaperWorkspace, import::ImportMode};
use super::super::super::model::{open_link, BundleDetail, BundleResource, PaperLink};
use gpui_kit::{component::{Disableable, Icon}, prelude::*, *};
use pero_chat_ui::assets::UiIcon;
use pero_theme::{ActionKind, Chrome, SPACE_4, SPACE_8, SPACE_12, TYPE_CAPTION, action_button, empty_state, feedback, feedback_actions, list_row};

impl PaperWorkspace {
    pub(super) fn bundle_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = self.bundle.as_ref() else { return div().into_any_element(); };
        let resources = open.detail.as_ref().map(|detail| self.bundle_resources(detail, cx));
        let disclosures = open.detail.as_ref().map(|detail| self.bundle_disclosures(open, detail, cx));
        let chrome = Chrome::from_app(cx);
        let import = action_button("paper-collection-import", self.t("paper.home.import"), ActionKind::Ghost, chrome, cx)
            .h(px(35.)).border_color(chrome.palette.border)
            .icon(Icon::default().path(UiIcon::Plus.path()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.bundle = None;
                this.enter_import(cx);
                this.import_mode = ImportMode::Find;
                this.import_error = None;
                cx.notify();
            })).into_any_element();
        let title = open.detail.as_ref().map(|detail| detail.title.clone())
            .or_else(|| self.library.bundles.iter().find(|bundle| bundle.id == open.id).map(|bundle| bundle.title.clone()));
        div().id("paper-bundle").flex().flex_col().flex_1().min_h_0().min_w_0()
            .child(super::super::paper_chrome::paper_page_header("paper-bundle-heading", self.t("paper.nav.collections"), [import], chrome))
            .child(div().id("paper-bundle-scroll").flex_1().flex().flex_col().min_h_0().min_w_0().overflow_y_scroll()
                .child(div().flex().flex_col().min_w_0().flex_shrink_0().rounded(px(12.)).border_1()
                    .border_color(chrome.palette.border).bg(chrome.palette.surface).p(px(24.)).gap(px(13.))
                    .child(div().flex().items_center().gap(px(7.)).text_color(chrome.palette.text_muted).text_size(px(13.))
                        .child(Icon::default().path(UiIcon::Folder.path()).size(px(16.)))
                        .child(self.t("paper.bundle.title")))
                    .when_some(title, |el, title| el.child(div().text_size(px(22.)).whitespace_normal()
                        .font_weight(FontWeight::SEMIBOLD).child(title)))
                    .when_some(open.error.clone(), |el, error| el.child(
                        feedback("paper-bundle-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                            [action_button("paper-bundle-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                                let Some(id) = this.bundle.as_ref().map(|open| open.id.clone()) else { return; };
                                this.open_bundle(id, cx);
                            })).into_any_element()],
                            chrome,
                        ))
                    ))
                    .when(open.detail.is_none() && open.error.is_none(), |el| el.child(self.t("paper.loading")))
                    .children(resources)
                    .children(disclosures)))
            .into_any_element()
    }

    fn bundle_disclosures(&self, open: &OpenBundle, detail: &BundleDetail, cx: &mut Context<Self>) -> AnyElement {
        let file_jobs = !detail.pdf_download_ids.is_empty() || !detail.source_download_ids.is_empty() || !detail.download_ids.is_empty();
        let forced_open = open.open_files.is_some() || open.downloads_error.is_some() || open.sources_error.is_some() || open.assets_error.is_some();
        let files_open = forced_open || open.files_expanded.unwrap_or(file_jobs);
        let evidence_open = open.evidence_expanded;
        let downloads = files_open.then(|| [
            Some(self.pdf_downloads(cx)), Some(self.source_downloads(cx)),
            open.open_files.as_ref().map(|_| self.source_files(cx)), Some(self.asset_downloads(cx)),
        ]);
        let evidence = evidence_open.then(|| self.source_report_panel(cx));
        let chrome = Chrome::from_app(cx);
        let files_label = if file_jobs { self.t("paper.bundle.files") } else { self.t("paper.bundle.files_unrequested") };
        div().flex().flex_col().min_w_0()
            .child(action_button("paper-bundle-files-disclosure", files_label, ActionKind::Ghost, chrome, cx)
                .self_start().disabled(forced_open).icon(Icon::default().path(if files_open { UiIcon::ChevronDown } else { UiIcon::ChevronRight }.path()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(open) = this.bundle.as_mut() {
                        open.files_expanded = Some(!files_open);
                        cx.notify();
                    }
                })))
            .children(downloads.into_iter().flatten().flatten())
            .child(action_button("paper-bundle-evidence-disclosure", self.t("paper.source_report.title"), ActionKind::Ghost, chrome, cx)
                .self_start().icon(Icon::default().path(if evidence_open { UiIcon::ChevronDown } else { UiIcon::ChevronRight }.path()))
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(open) = this.bundle.as_mut() { open.evidence_expanded = !open.evidence_expanded; cx.notify(); }
                })))
            .children(evidence)
            .into_any_element()
    }

    fn bundle_resources(&self, detail: &BundleDetail, cx: &mut Context<Self>) -> AnyElement {
        let bundle_title = detail.title.clone();
        let rows: Vec<AnyElement> = detail
            .resources
            .iter()
            .enumerate()
            .map(|(index, resource)| self.bundle_resource(index, resource, &bundle_title, cx))
            .collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(!detail.seed_url.is_empty(), |el| {
                let url = detail.seed_url.clone();
                el.child(div().rounded(px(8.)).border_1().border_color(chrome.palette.border)
                    .bg(chrome.palette.surface_muted).child(list_row("paper-bundle-seed", self.t("paper.source.url"),
                        Some(SharedString::from(url.clone())), None, false, Some(Icon::default().path(UiIcon::ExternalLink.path()).size(px(15.)).into_any_element()), chrome)
                        .when(open_link(&url), |row| row.cursor_pointer()
                            .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))))))
            })
            .when(detail.resources.is_empty(), |el| el.child(empty_state(self.t("paper.bundle.empty"), None, chrome)))
            .when(!rows.is_empty(), |el| {
                let count = self.t("paper.bundle.count").replace("{n}", &rows.len().to_string());
                el.child(div().flex().justify_between().items_center().min_h(px(24.)).mt(px(8.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t("paper.bundle.references")))
                        .child(div().text_size(px(12.)).text_color(chrome.palette.text_muted).child(count)))
                    .child(pero_theme::list_surface(chrome).children(rows))
            })
            .into_any_element()
    }

    fn bundle_resource(&self, index: usize, resource: &BundleResource, bundle_title: &str, cx: &mut Context<Self>) -> AnyElement {
        let open = self.bundle.as_ref().is_some_and(|bundle| bundle.details.iter().any(|id| id == &resource.id));
        let details = open.then(|| self.resource_facts(index, &resource.fact, None, cx));
        let offer = self.clone_offer(index, resource, cx);
        let chrome = Chrome::from_app(cx);
        let paper_id = resource.paper_id.clone();
        let resource_id = resource.id.clone();
        let linked = !paper_id.is_empty();
        let url = resource.url.clone();
        let display_title = if !resource.kind_key.is_empty() && (resource.title.is_empty() || resource.title == bundle_title) {
            self.t(resource.kind_key).to_string()
        } else {
            resource.title.clone()
        };
        let show_kind = !resource.title.is_empty() && resource.title != bundle_title && !resource.kind_key.is_empty();
        let status = self.t(if resource.paper_id.is_empty() { "paper.bundle.link" } else { "paper.bundle.saved" });
        let host = link_host(&url);
        let icon = bundle_resource_icon(resource.kind_key);
        let title_row = list_row(("paper-bundle-resource", index), display_title, None, None, false, None, chrome)
            .when(linked, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_linked_paper(paper_id.clone(), cx))))
            .when(!linked && open_link(&url), |row| {
                let opened = url.clone();
                row.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: opened.clone() })))
            });
        div()
            .px(px(12.)).py(chrome.geo(SPACE_12))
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
                            .path(icon.path())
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
                            .child(title_row)
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x(chrome.geo(SPACE_12))
                                    .gap_y(chrome.geo(SPACE_4))
                                    .text_size(chrome.text(TYPE_CAPTION))
                                    .text_color(chrome.palette.text_muted)
                                    .when(show_kind, |meta| meta.child(self.t(resource.kind_key)))
                                    .when(!resource.revision.is_empty(), |meta| meta.child(resource.revision.clone()))
                                    .when_some(host, |meta, host| meta.child(host)),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(chrome.text(TYPE_CAPTION))
                            .text_color(chrome.palette.text_muted)
                            .child(status),
                    ),
            )
            .child(
                div()
                    .pl(px(30.))
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .children(resource.unresolved.iter().enumerate().map(|(warning_index, warning)| {
                        feedback(("paper-bundle-warning", index * 4 + warning_index), warning.clone(), "", pero_theme::FeedbackKind::Warning, chrome)
                    }))
                    .child(
                        action_button(("paper-resource-details", index), self.t("paper.resource.details"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_resource_details(resource_id.clone(), true, cx);
                        })),
                    )
                    .when_some(offer, |row, offer| row.child(offer))
                    .when_some(details, |row, details| row.child(details)),
            )
            .into_any_element()
    }
}

fn bundle_resource_icon(kind_key: &'static str) -> pero_chat_ui::assets::UiIcon {
    use pero_chat_ui::assets::UiIcon;
    match kind_key {
        "paper.bundle.tex" => UiIcon::FileCode,
        "paper.bundle.code" => UiIcon::Code,
        _ => UiIcon::File,
    }
}

fn link_host(url: &str) -> Option<String> {
    url::Url::parse(url).ok().and_then(|parsed| parsed.host_str().map(str::to_string))
}
