//! Approved research-asset downloads handled by the Data app.
use super::super::model::{asset_action, asset_download_request, asset_download_targets, asset_size, asset_status_key, parse_asset_download, AssetDownload, AssetJobStatus, PdfAction};
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{Chrome, SPACE_8, action_button, feedback, feedback_actions, list_row};

impl PaperWorkspace {
    pub(super) fn load_asset_status(&mut self, cx: &mut Context<Self>) {
        self.finish_assets(Vec::new(), false, cx);
    }

    pub(super) fn operate_asset(&mut self, operation: &'static str, asset_id: String, cx: &mut Context<Self>) {
        if operation == "start" && self.bundle.as_ref().is_some_and(|open| open.assets_error.is_some()) {
            return;
        }
        self.note_asset_queue(operation, &asset_id);
        self.finish_assets(vec![(operation, asset_id)], true, cx);
    }

    fn finish_assets(&mut self, operations: Vec<(&'static str, String)>, replace_one: bool, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_ref() else { return };
        if open.assets_busy { return; }
        let Some(detail) = open.detail.as_ref() else { return };
        let generation = open.generation;
        let requests: Vec<_> = if operations.is_empty() {
            asset_download_targets(detail).iter().filter_map(|asset| asset_download_request("status", &detail.id, &asset.id).map(|body| (asset.id.clone(), body))).collect()
        } else {
            operations.iter().filter_map(|(operation, id)| asset_download_request(operation, &detail.id, id).map(|body| (id.clone(), body))).collect()
        };
        if requests.is_empty() { return; }
        if let Some(open) = self.bundle.as_mut() {
            open.assets_busy = true;
            open.assets_error = None;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let mut downloads = Vec::new();
                for (id, body) in requests {
                    let bytes = apps.research_assets("paper-agent", body).map_err(|error| error.to_string())?;
                    downloads.push(parse_asset_download(&id, &bytes)?);
                }
                Ok(downloads)
            }).await;
            let _ = this.update(cx, |this, cx| {
                let mut drop_queue = false;
                let running = {
                    let Some(open) = this.bundle.as_mut() else { return };
                    if open.generation != generation { return; }
                    open.assets_busy = false;
                    match loaded {
                        Ok(downloads) if replace_one => {
                            drop_queue = downloads.iter().any(|item| matches!(item.status, AssetJobStatus::Failed | AssetJobStatus::Cancelled | AssetJobStatus::Interrupted));
                            for download in downloads {
                                if let Some(saved) = open.assets.iter_mut().find(|item| item.asset_id == download.asset_id) {
                                    *saved = download;
                                } else {
                                    open.assets.push(download);
                                }
                            }
                            open.assets_error = None;
                        }
                        Ok(downloads) => {
                            open.assets = downloads;
                            open.assets_error = None;
                        }
                        Err(error) => { open.assets_error = Some(error); drop_queue = true; }
                    }
                    open.assets.iter().any(|item| item.status == AssetJobStatus::Running)
                };
                if drop_queue { this.note_asset_queue("cancel", ""); }
                cx.notify();
                if running { this.watch_assets(generation, cx); } else { this.pump_saved_downloads(cx); }
            });
        }).detach();
        cx.notify();
    }

    fn watch_assets(&mut self, generation: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
            let _ = this.update(cx, |this, cx| {
                if this.bundle.as_ref().is_some_and(|open| open.generation == generation && !open.assets_busy && open.assets.iter().any(|item| item.status == AssetJobStatus::Running)) {
                    this.load_asset_status(cx);
                }
            });
        }).detach();
    }

    pub(super) fn asset_downloads(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = self.bundle.as_ref() else { return div().into_any_element(); };
        let Some(detail) = open.detail.as_ref() else { return div().into_any_element(); };
        let targets = asset_download_targets(detail);
        if targets.is_empty() { return div().into_any_element(); }
        let busy = open.assets_busy;
        let running = open.assets.iter().any(|item| item.status == AssetJobStatus::Running);
        let downloads = open.assets.clone();
        let error = open.assets_error.clone();
        let rows: Vec<AnyElement> = targets.iter().enumerate().map(|(index, asset)| {
            let download = downloads.iter().find(|item| item.asset_id == asset.id).cloned();
            self.asset_row(index, &asset.id, asset.filename.as_str(), asset.license.as_str(), asset.size, download, busy, running, cx)
        }).collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row("paper-asset-title", self.t("paper.asset.title"), None, None, false, None, chrome))
            .child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.asset.note")))
            .when(busy && downloads.is_empty(), |el| el.child(self.t("paper.asset.checking")))
            .when_some(error, |el, error| {
                el.child(feedback("paper-asset-error", self.t("paper.asset.failed_status"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                    [action_button("paper-asset-refresh", self.t("paper.retry"), pero_theme::ActionKind::Primary, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.load_asset_status(cx)))
                        .into_any_element()],
                    chrome,
                )))
            })
            .children(rows)
            .into_any_element()
    }

    fn asset_row(&self, index: usize, asset_id: &str, filename: &str, license: &str, size: u64, download: Option<AssetDownload>, busy: bool, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let facts = download.as_ref().filter(|item| !item.job_id.is_empty()).map(|item| self.asset_receipt(index, item, cx));
        let chrome = Chrome::from_app(cx);
        let unknown = self.bundle.as_ref().is_some_and(|open| open.assets_error.is_some());
        let status = download.as_ref().map(asset_status_key).unwrap_or("paper.asset.checking");
        let mut trailing = if let Some(item) = download.as_ref().filter(|item| item.status == AssetJobStatus::Running) {
            let total = item.total.map(asset_size).unwrap_or_else(|| self.t("paper.asset.size_unknown").to_string());
            self.t("paper.asset.progress").replace("{received}", &asset_size(item.received)).replace("{total}", &total)
        } else {
            self.t(status).to_string()
        };
        if size > 0 {
            trailing.push_str(" · ");
            trailing.push_str(&asset_size(size));
        }
        if !license.is_empty() {
            trailing.push_str(" · ");
            trailing.push_str(license);
        }
        let action = download.as_ref().and_then(asset_action);
        let asset_id = action.as_ref().map(|_| asset_id.to_string());
        let error = download.as_ref().filter(|download| !download.error.is_empty()).map(|download| download.error.clone());
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row(("paper-asset", index), filename.to_string(), Some(SharedString::from(trailing)), None, false, None, chrome))
            .when_some(action.zip(asset_id.clone()), |el, (action, id)| {
                let operation = if action == PdfAction::Cancel { "cancel" } else { "start" };
                el.child(
                    action_button(("paper-asset-action", index), self.t(asset_action_key(action)), pero_theme::ActionKind::Ghost, chrome, cx)
                        .disabled(busy || id.is_empty() || (operation == "start" && (running || unknown)))
                        .on_click(cx.listener(move |this, _, _, cx| this.operate_asset(operation, id.clone(), cx))),
                )
            })
            .when_some(error, |el, error| el.child(feedback(("paper-asset-file-error", index), self.t("paper.asset.failed"), error, pero_theme::FeedbackKind::Error, chrome)))
            .when_some(facts, |el, facts| el.child(facts))
            .into_any_element()
    }

    fn asset_receipt(&self, index: usize, download: &AssetDownload, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let open = self.bundle.as_ref().and_then(|bundle| bundle.asset_facts.as_deref()) == Some(download.asset_id.as_str());
        let id = download.asset_id.clone();
        let mut rows = Vec::new();
        if open {
            rows.push(list_row(("paper-asset-job", index), self.t("paper.asset.job"), Some(SharedString::from(download.job_id.clone())), None, false, None, chrome).into_any_element());
            let catalog = if download.catalog_id.is_empty() { self.t("paper.asset.unpublished").to_string() } else { download.catalog_id.clone() };
            rows.push(list_row(("paper-asset-catalog", index), self.t("paper.asset.catalog"), Some(SharedString::from(catalog)), None, false, None, chrome).into_any_element());
            let reused = if download.reused { self.t("paper.asset.yes") } else { self.t("paper.asset.no") };
            rows.push(list_row(("paper-asset-reused", index), self.t("paper.asset.reused"), Some(SharedString::from(reused)), None, false, None, chrome).into_any_element());
            if !download.digest.is_empty() {
                rows.push(list_row(("paper-asset-digest", index), self.t("paper.source.digest"), Some(SharedString::from(download.digest.clone())), None, false, None, chrome).into_any_element());
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button(("paper-asset-receipt", index), self.t("paper.asset.receipt"), if open { pero_theme::ActionKind::Primary } else { pero_theme::ActionKind::Ghost }, chrome, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_asset_facts(id.clone(), cx))),
            )
            .children(rows)
            .into_any_element()
    }

    fn toggle_asset_facts(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(open) = self.bundle.as_mut() else { return };
        open.asset_facts = if open.asset_facts.as_deref() == Some(id.as_str()) { None } else { Some(id) };
        cx.notify();
    }
}

fn asset_action_key(action: PdfAction) -> &'static str {
    match action {
        PdfAction::Start => "paper.asset.start",
        PdfAction::Retry => "paper.asset.retry",
        PdfAction::RetryRestore => "paper.asset.retry",
        PdfAction::Cancel => "paper.asset.cancel",
        PdfAction::Restore => "paper.asset.retry",
    }
}
