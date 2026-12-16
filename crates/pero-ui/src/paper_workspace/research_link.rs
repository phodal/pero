//! Inspect one public research URL and save the references it names.
use super::super::import_groups::{group_import_resources, selected_group_count, ImportGroup};
use super::super::model::{
    asset_size, committed_bundle_id, link_error_action, parse_import_draft, parse_saved_inspections, repeated_pdf_url, research_commit_request, research_draft_request, research_inspect_request, research_refresh_request, research_url_locked, selected_asset_bytes, source_needs_version, ImportChoices, ImportDraftView, ImportResource, ImportStatus, LinkErrorAction, SavedInspection,
};
use super::PaperWorkspace;
use pero_chat_ui::assets::UiIcon;
use gpui_kit::{component::{input::{Input, InputState}, *}, prelude::*, SharedString, *};
use pero_theme::{
    ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, action_button, empty_state, feedback, feedback_actions, list_row, list_surface, search_field,
};

enum LinkChoice {
    Source,
    Html,
    File,
}

pub(super) struct LinkDesk {
    pub(super) url: Entity<InputState>,
    generation: u64,
    busy: bool,
    saving: bool,
    error: Option<String>,
    draft: Option<ImportDraftView>,
    replacement: Option<String>,
    choices: ImportChoices,
    saved: Vec<SavedInspection>,
    listing: bool,
    list_error: Option<String>,
    url_clear: bool,
    pub(super) details: Vec<String>,
}

impl LinkDesk {
    pub(super) fn open(window: &mut Window, cx: &mut Context<PaperWorkspace>) -> Self {
        Self {
            url: cx.new(|cx| InputState::new(window, cx)),
            generation: 0,
            busy: false,
            saving: false,
            error: None,
            draft: None,
            replacement: None,
            choices: ImportChoices::default(),
            saved: Vec::new(),
            listing: false,
            list_error: None,
            url_clear: false,
            details: Vec::new(),
        }
    }
}

impl PaperWorkspace {
    pub(super) fn sync_link_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.link.url_clear {
            return;
        }
        self.link.url_clear = false;
        self.link.url.update(cx, |state, cx| state.set_value("", window, cx));
    }

    pub(super) fn interrupt_link(&mut self) {
        self.link.generation += 1;
        self.link.busy = false;
        self.link.replacement = None;
    }

    pub(super) fn edit_link_url(&mut self, cx: &mut Context<Self>) {
        self.link.error = None;
        cx.notify();
    }

    pub(super) fn submit_link(&mut self, cx: &mut Context<Self>) {
        if self.link.draft.is_none() && !self.link.busy && !self.link.saving {
            self.inspect_link(cx);
        }
    }

    pub(super) fn link_import(&self, cx: &mut Context<Self>) -> AnyElement {
        let url = self.link.url.read(cx).value().to_string();
        let draft = self.link.draft.clone();
        let error = self.link.error.clone();
        let open = draft.is_some() || error.is_some();
        let bar = self.link_bar(&url, draft.is_some(), cx);
        let reset = open.then(|| self.link_reset(cx));
        let chrome = Chrome::from_app(cx);
        div()
            .id("paper-import-link")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll().p(px(24.)).gap(px(12.))
            .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(13.)).child(self.t("paper.import.url_label")))
            .child(div().flex().items_center().flex_wrap().gap(px(8.))
                .child(bar).children(reset))
            .when(draft.is_none(), |el| el.child(div().rounded(px(8.)).border_1().border_color(chrome.palette.border)
                .bg(chrome.palette.surface_muted).p(px(13.)).flex().items_center().gap(px(7.))
                .text_size(px(13.)).text_color(chrome.palette.text_muted)
                .child(Icon::default().path(UiIcon::Shield.path()).size(px(17.)))
                .child(div().whitespace_normal().child(self.t("paper.import.link_scope")))))
            .when_some(error, |el, error| el.child(self.link_error(error, cx)))
            .when_some(self.link.list_error.clone(), |el, error| el.child(self.link_list_error(error, cx)))
            .when_some(draft, |el, draft| el.child(self.link_draft(draft, cx)))
            .when(self.link.draft.is_none(), |el| el.child(self.saved_links(cx)))
            .into_any_element()
    }

    fn link_bar(&self, url: &str, drafted: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let busy = self.link.busy;
        let saving = self.link.saving;
        div()
            .flex()
            .items_center()
            .gap(px(8.)).flex_1().min_w(px(230.))
            .child(div().flex_1().min_w_0().child(search_field(Input::new(&self.link.url)
                .prefix(Icon::default().path(UiIcon::ExternalLink.path()))
                .readonly(research_url_locked(drafted, busy, saving)), chrome).w_full()))
            .when(!drafted, |el| el.child(
                action_button(
                    "paper-link-inspect",
                    self.t(if busy { "paper.import.link_inspecting" } else { "paper.import.link_inspect" }),
                    ActionKind::Primary,
                    chrome,
                    cx,
                )
                .disabled(busy || saving || url.trim().is_empty())
                .on_click(cx.listener(|this, _, window, cx| this.inspect_link_from(window, cx))),
            ))
            .into_any_element()
    }

    fn link_reset(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div().child(
            action_button("paper-link-new", self.t("paper.import.link_new"), ActionKind::Ghost, chrome, cx)
                .border_color(chrome.palette.border)
                .disabled(self.link.saving)
                .self_start()
                .on_click(cx.listener(|this, _, window, cx| this.reset_link(window, cx))),
        )
        .into_any_element()
    }

    fn link_list_error(&self, error: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div().px(chrome.geo(SPACE_16)).child(
            feedback("paper-link-reviews", error, "", pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                [action_button("paper-link-reviews-retry", self.t("paper.import.reviews_retry"), ActionKind::Primary, chrome, cx).disabled(self.link.listing).on_click(cx.listener(|this, _, _, cx| this.load_saved_links(cx))).into_any_element()],
                chrome,
            )),
        ).into_any_element()
    }

    fn link_error(&self, error: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let status = self.link.draft.as_ref().map(|draft| draft.status);
        let note = feedback("paper-link-error", self.t("paper.import.link_failed"), error, pero_theme::FeedbackKind::Error, chrome);
        let note = match link_error_action(status) {
            LinkErrorAction::Inspect => note.child(
                action_button("paper-link-error-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                    .disabled(self.link.busy || self.link.saving)
                    .on_click(cx.listener(|this, _, window, cx| this.inspect_link_from(window, cx))),
            ),
            LinkErrorAction::ResumeStatus => {
                let id = self.link.draft.as_ref().map(|draft| draft.id.clone()).unwrap_or_default();
                note.child(
                    action_button("paper-link-status-retry", self.t("paper.import.link_status_retry"), ActionKind::Primary, chrome, cx)
                        .disabled(self.link.busy || self.link.saving)
                        .on_click(cx.listener(move |this, _, _, cx| this.retry_link_status(id.clone(), cx))),
                )
            }
            LinkErrorAction::None => note,
        };
        div().px(chrome.geo(SPACE_16)).child(note).into_any_element()
    }

    fn link_draft(&self, draft: ImportDraftView, cx: &mut Context<Self>) -> AnyElement {
        if draft.status == ImportStatus::Ready {
            return self.link_ready(draft, cx);
        }
        let chrome = Chrome::from_app(cx);
        match draft.status {
            ImportStatus::Inspecting => div()
                .flex()
                .items_center()
                .gap(chrome.geo(SPACE_8))
                .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.import.link_progress").to_string()))
                .child(
                    action_button("paper-link-cancel", self.t("paper.import.link_cancel"), ActionKind::Ghost, chrome, cx)
                        .disabled(self.link.saving)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_link(cx))),
                )
                .into_any_element(),
            ImportStatus::Failed => feedback(
                "paper-link-failed",
                self.t("paper.import.link_failed"),
                if draft.error.is_empty() { self.t("paper.import.link_failed").to_string() } else { draft.error },
                pero_theme::FeedbackKind::Error,
                chrome,
            )
            .child(
                action_button("paper-link-retry", self.t("paper.import.link_retry"), ActionKind::Primary, chrome, cx)
                    .disabled(self.link.busy || self.link.saving)
                    .on_click(cx.listener(|this, _, window, cx| this.inspect_link_from(window, cx))),
            )
            .into_any_element(),
            ImportStatus::Cancelled => feedback("paper-link-cancelled", self.t("paper.import.link_cancelled"), "", pero_theme::FeedbackKind::Warning, chrome)
                .child(
                    action_button("paper-link-retry", self.t("paper.import.link_retry"), ActionKind::Primary, chrome, cx)
                        .disabled(self.link.busy || self.link.saving)
                        .on_click(cx.listener(|this, _, window, cx| this.inspect_link_from(window, cx))),
                )
                .into_any_element(),
            ImportStatus::Ready => div().into_any_element(),
        }
    }

    fn link_ready(&self, draft: ImportDraftView, cx: &mut Context<Self>) -> AnyElement {
        let saving = self.link.saving;
        let (chosen, total) = selected_group_count(&group_import_resources(&draft.resources), &self.link.choices.selected);
        let count = (total > 0).then(|| self.t("paper.import.link_count").replace("{n}", &chosen.to_string()).replace("{total}", &total.to_string()));
        let rows = (!draft.resources.is_empty()).then(|| self.link_rows(&draft, saving || self.link.busy, cx));
        let grant_count = self.link.choices.pdfs.len() + self.link.choices.sources.len() + self.link.choices.html.len() + self.link.choices.files.len();
        let sizes: Vec<Option<u64>> = draft.resources.iter().flat_map(|resource| resource.assets.iter()).filter(|asset| self.link.choices.files.iter().any(|id| id == &asset.id)).map(|asset| asset.size).collect();
        let execution = match selected_asset_bytes(&sizes) {
            Some(size) => format!("{}. {}", asset_size(size), self.t("paper.import.link_execution")),
            None => self.t("paper.import.link_execution").to_string(),
        };
        let confirm = format!("{} ({grant_count})", self.t("paper.import.link_confirm"));
        let chrome = Chrome::from_app(cx);
        let file_grants = !self.link.choices.pdfs.is_empty() || !self.link.choices.sources.is_empty() || !self.link.choices.files.is_empty();
        let grants = file_grants || !self.link.choices.html.is_empty();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().flex().items_center().justify_between().mt(px(8.)).min_h(px(30.)).gap(px(8.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t("paper.import.link_review")))
                .when_some(count, |el, count| el.child(div().text_size(px(12.))
                    .text_color(chrome.palette.text_muted).child(count))))
            .children(draft.warnings.iter().enumerate().map(|(index, warning)| {
                feedback(("paper-link-warning", index), warning.clone(), "", pero_theme::FeedbackKind::Warning, chrome)
            }))
            .when(draft.resources.is_empty(), |el| el.child(empty_state(self.t("paper.import.link_empty"), None, chrome)))
            .when_some(rows, |el, rows| el.child(list_surface(chrome).children(rows)))
            .child(
                div()
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(self.t(if grants { "paper.import.link_confirm" } else { "paper.import.link_scope" }).to_string()),
            )
            .when(grants, |el| el.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(execution.clone())))
            .when(grants, |el| {
                el.child(
                    action_button("paper-link-confirm", confirm.clone(), if self.link.choices.confirmed { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                        .disabled(saving || self.link.busy)
                        .self_start()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.link.choices.confirmed = !this.link.choices.confirmed;
                            cx.notify();
                        })),
                )
            })
            .child(div().flex().flex_wrap().justify_end().items_center().gap(px(8.)).mt(px(4.))
                .child(action_button("paper-link-again", self.t("paper.import.link_again"), ActionKind::Ghost, chrome, cx)
                    .icon(Icon::default().path(UiIcon::Refresh.path()))
                    .disabled(saving || self.link.busy)
                    .on_click(cx.listener(move |this, _, _, cx| this.refresh_link(cx))))
            .child(
                action_button(
                    "paper-link-save",
                    self.t(if saving {
                        "paper.import.link_saving"
                    } else if file_grants {
                        "paper.import.link_save_files"
                    } else if grants {
                        "paper.import.link_save_html"
                    } else {
                        "paper.import.link_save"
                    }),
                    ActionKind::Primary,
                    chrome,
                    cx,
                )
                .disabled(saving || self.link.busy || self.link.choices.selected.is_empty() || grants && !self.link.choices.confirmed)
                .h(px(36.)).icon(Icon::default().path(UiIcon::Check.path()))
                .on_click(cx.listener(|this, _, _, cx| this.save_link(cx))),
            )
            )
            .into_any_element()
    }

    fn inspect_link_from(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inspect_link(cx) {
            self.link.url.update(cx, |state, cx| state.focus(window, cx));
        }
    }

    fn inspect_link(&mut self, cx: &mut Context<Self>) -> bool {
        if self.link.busy || self.link.saving {
            return false;
        }
        let url = self.link.url.read(cx).value().to_string();
        let body = match research_inspect_request(&url) {
            Ok(body) => body,
            Err(key) => {
                self.link.error = Some(self.t(key).to_string());
                cx.notify();
                return true;
            }
        };
        self.start_inspection(body, cx);
        false
    }

    fn start_inspection(&mut self, body: Vec<u8>, cx: &mut Context<Self>) {
        self.link.generation += 1;
        let generation = self.link.generation;
        self.link.busy = true;
        self.link.error = None;
        if !self.link.draft.as_ref().is_some_and(|draft| draft.status == ImportStatus::Ready) {
            self.link.draft = None;
            self.clear_link_choices();
        }
        let apps = crate::native::apps();
        let cancel_apps = apps.clone();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/research/inspect", body).map_err(|error| error.to_string())?;
                    parse_import_draft(&bytes)
                })
                .await;
            let stale = loaded.as_ref().ok().filter(|draft| draft.status == ImportStatus::Inspecting).map(|draft| draft.id.clone());
            let kept = this.update(cx, |this, cx| {
                if this.link.generation != generation {
                    return false;
                }
                this.link.busy = false;
                match loaded {
                    Ok(draft) => this.apply_link(draft, cx),
                    Err(error) => {
                        this.link.error = Some(error);
                        cx.notify();
                    }
                }
                true
            }).unwrap_or(false);
            if kept { return; }
            let Some(id) = stale else { return };
            let Some(body) = research_draft_request(&id, true) else { return };
            let _ = cx.background_executor().spawn(async move { let _ = cancel_apps.app_api("paper-agent", "POST", "/api/research/inspect", body); }).await;
        })
        .detach();
        cx.notify();
    }

    fn cancel_link(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.link.draft.as_ref().map(|draft| draft.id.clone()) else {
            return;
        };
        let Some(body) = research_draft_request(&id, true) else {
            return;
        };
        self.link.generation += 1;
        let generation = self.link.generation;
        self.link.busy = true;
        self.link.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/research/inspect", body).map_err(|error| error.to_string())?;
                    parse_import_draft(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.link.generation != generation {
                    return;
                }
                this.link.busy = false;
                match loaded {
                    Ok(draft) => this.apply_link(draft, cx),
                    Err(error) => {
                        this.link.error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn reset_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let inspecting = self.link.replacement.take().or_else(|| {
            self.link.draft.as_ref().filter(|draft| draft.status == ImportStatus::Inspecting).map(|draft| draft.id.clone())
        });
        self.interrupt_link();
        self.link.draft = None;
        self.link.error = None;
        self.clear_link_choices();
        self.link.url.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.focus(window, cx);
        });
        if let Some(id) = inspecting {
            if let Some(body) = research_draft_request(&id, true) {
                let apps = crate::native::apps();
                cx.spawn(async move |this, cx| {
                    let failed = cx.background_executor().spawn(async move { apps.app_api("paper-agent", "POST", "/api/research/inspect", body).err().map(|error| error.to_string()) }).await;
                    let _ = this.update(cx, |this, cx| {
                        if let Some(error) = failed {
                            this.link.list_error = Some(this.t("paper.import.cancel_left").replace("{error}", &error));
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
        }
        self.link.listing = false;
        self.load_saved_links(cx);
        cx.notify();
    }

    fn apply_link(&mut self, draft: ImportDraftView, cx: &mut Context<Self>) {
        if self.link.draft.as_ref().is_some_and(|current| current.status == ImportStatus::Ready) {
            match draft.status {
                ImportStatus::Inspecting => {
                    let id = draft.id;
                    self.link.replacement = Some(id.clone());
                    self.link.busy = true;
                    self.watch_link(id, self.link.generation, cx);
                    cx.notify();
                    return;
                }
                ImportStatus::Failed | ImportStatus::Cancelled => {
                    self.link.replacement = None;
                    self.link.busy = false;
                    self.link.error = Some(if draft.error.is_empty() {
                        self.t(if draft.status == ImportStatus::Cancelled { "paper.import.link_cancelled" } else { "paper.import.link_failed" }).to_string()
                    } else {
                        draft.error
                    });
                    cx.notify();
                    return;
                }
                ImportStatus::Ready => {}
            }
        }
        self.link.replacement = None;
        let fresh = draft.status == ImportStatus::Ready
            && !self.link.draft.as_ref().is_some_and(|current| current.id == draft.id && current.status == ImportStatus::Ready);
        let follow = draft.status == ImportStatus::Inspecting;
        let id = draft.id.clone();
        let generation = self.link.generation;
        if fresh {
            self.clear_link_choices();
            self.link.choices.selected = draft.resources.iter().map(|resource| resource.id.clone()).collect();
            self.link.details.clear();
        } else if draft.status == ImportStatus::Ready {
            if let Some(current) = self.link.draft.as_ref() {
                self.link.choices.reconcile(&current.resources, &draft.resources);
                self.link.details.retain(|id| draft.resources.iter().any(|resource| &resource.id == id));
            }
        }
        self.link.draft = Some(draft);
        self.link.error = None;
        self.link.busy = follow;
        if follow {
            self.watch_link(id, generation, cx);
        }
        cx.notify();
    }

    fn retry_link_status(&mut self, id: String, cx: &mut Context<Self>) {
        if self.link.busy || self.link.saving || self.link.error.is_none() {
            return;
        }
        if !self.link.draft.as_ref().is_some_and(|draft| draft.id == id && draft.status == ImportStatus::Inspecting) {
            return;
        }
        self.link.error = None;
        self.watch_link(id, self.link.generation, cx);
        cx.notify();
    }

    fn watch_link(&mut self, id: String, generation: u64, cx: &mut Context<Self>) {
        let Some(body) = research_draft_request(&id, false) else {
            return;
        };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/research/inspect", body).map_err(|error| error.to_string())?;
                    parse_import_draft(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.link.generation != generation {
                    return;
                }
                match loaded {
                    Ok(draft) if draft.id == id => this.apply_link(draft, cx),
                    other => {
                        this.link.busy = false;
                        this.link.replacement = None;
                        this.link.error = Some(other.err().unwrap_or_else(|| this.t("paper.import.link_failed").to_string()));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn link_rows(&self, draft: &ImportDraftView, saving: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        group_import_resources(&draft.resources).into_iter().enumerate().map(|(index, group)| self.link_group(index, &draft.resources, &group, saving, cx)).collect()
    }

    fn link_group(&self, index: usize, resources: &[ImportResource], group: &ImportGroup, saving: bool, cx: &mut Context<Self>) -> AnyElement {
        let open = self.link.details.iter().any(|id| id == &group.primary_id);
        let members: Vec<_> = group.member_ids.iter().filter_map(|id| resources.iter().find(|resource| &resource.id == id)).collect();
        let details = open.then(|| {
            let several = members.len() > 1;
            members.iter().enumerate().map(|(slot, resource)| {
                let kind = if resource.kind_key.is_empty() { resource.kind.clone() } else { self.t(resource.kind_key).to_string() };
                let heading = several.then(|| (resource.title.clone(), kind));
                self.resource_facts(index * 16 + slot, &resource.fact, heading, cx)
            }).collect::<Vec<_>>()
        });
        let chrome = Chrome::from_app(cx);
        let detail_id = group.primary_id.clone();
        let Some(primary) = resources.iter().find(|resource| resource.id == group.primary_id) else {
            return div().into_any_element();
        };
        let chosen = |id: &str| self.link.choices.selected.iter().any(|saved| saved == id);
        let selected = group.member_ids.iter().all(|id| chosen(id));
        let ids = group.member_ids.clone();
        let mut caption = if primary.kind_key.is_empty() { primary.kind.clone() } else { self.t(primary.kind_key).to_string() };
        if !primary.revision.is_empty() {
            caption.push_str(" · ");
            caption.push_str(&primary.revision);
        }
        let html_id = group.html_id(resources).unwrap_or("").to_string();
        let html_on = self.link.choices.html.iter().any(|saved| saved == &html_id);
        div()
            .flex()
            .flex_col()
            .min_w_0().p(px(10.)).gap(px(6.)).border_b_1().border_color(chrome.palette.border)
            .child(list_row(("paper-link-resource", index), primary.title.clone(), Some(caption.into()), None, selected, None, chrome).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.toggle_link_group(ids.clone(), cx))))
            .children(group.member_ids.iter().filter(|id| *id != &group.primary_id).filter_map(|id| resources.iter().find(|resource| &resource.id == id)).map(|resource| {
                let mut label = if resource.kind_key.is_empty() { resource.kind.clone() } else { self.t(resource.kind_key).to_string() };
                if !resource.title.is_empty() {
                    label.push_str(" · ");
                    label.push_str(&resource.title);
                }
                div().text_size(px(12.)).text_color(chrome.palette.text_muted).whitespace_normal().child(label)
            }))
            .children(resources.iter().filter(|resource| group.member_ids.iter().any(|id| id == &resource.id) && resource.kind == "pdf_candidate").map(|resource| {
                let pdf_id = resource.id.clone();
                let on = self.link.choices.pdfs.iter().any(|saved| saved == &resource.id);
                let allowed = chosen(&resource.id);
                let label = match repeated_pdf_url(resources, &group.member_ids, resource) {
                    Some(url) => format!("{} · {url}", self.t("paper.import.link_pdf")),
                    None => self.t("paper.import.link_pdf").to_string(),
                };
                action_button(SharedString::from(format!("paper-link-pdf-{}", resource.id)), label, if on { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .disabled(saving || !allowed)
                    .self_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_link_pdf(pdf_id.clone(), cx);
                    }))
            }))
            .children(resources.iter().filter(|resource| group.member_ids.iter().any(|id| id == &resource.id) && source_needs_version(resource)).map(|resource| {
                action_button(SharedString::from(format!("paper-link-version-{}", resource.id)), self.t("paper.import.link_version"), ActionKind::Ghost, chrome, cx).disabled(true).self_start()
            }))
            .children(resources.iter().filter(|resource| group.member_ids.iter().any(|id| id == &resource.id) && resource.source_download).map(|resource| {
                let source_id = resource.id.clone();
                let on = self.link.choices.sources.iter().any(|saved| saved == &resource.id);
                let allowed = chosen(&resource.id);
                action_button(SharedString::from(format!("paper-link-source-{}", resource.id)), self.t("paper.import.link_source"), if on { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .disabled(saving || !allowed)
                    .self_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_link_source(source_id.clone(), cx);
                    }))
            }))
            .when(!html_id.is_empty(), |el| {
                let id = html_id.clone();
                el.child(
                    action_button(SharedString::from(format!("paper-link-html-{html_id}")), self.t("paper.import.link_html"), if html_on { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                        .disabled(saving || !chosen(&html_id))
                        .self_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_link_html(id.clone(), cx);
                        })),
                )
            })
            .children(resources.iter().filter(|resource| group.member_ids.iter().any(|id| id == &resource.id)).flat_map(|resource| resource.assets.iter().map(|asset| (resource.id.clone(), asset.clone()))).map(|(owner, asset)| {
                let file_id = asset.id.clone();
                let on = self.link.choices.files.iter().any(|saved| saved == &asset.id);
                let size = asset.size.map(asset_size).unwrap_or_else(|| self.t("paper.resource.size").to_string());
                let license = if asset.license.is_empty() { self.t("paper.resource.license").to_string() } else { asset.license.clone() };
                let label = format!("{} {} · {size} / {license}", self.t("paper.import.link_file"), asset.filename);
                action_button(SharedString::from(format!("paper-link-file-{}", asset.id)), label, if on { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .disabled(saving || !chosen(&owner))
                    .self_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_link_file(file_id.clone(), cx);
                    }))
            }))
            .child(
                action_button(("paper-link-details", index), self.t("paper.resource.details"), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .self_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_resource_details(detail_id.clone(), false, cx);
                    })),
            )
            .when_some(details, |row, details| row.children(details))
            .into_any_element()
    }

    fn toggle_link_group(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        if self.link.saving || ids.is_empty() {
            return;
        }
        let all = ids.iter().all(|id| self.link.choices.selected.iter().any(|saved| saved == id));
        if all {
            let owned = self.link.draft.as_ref().map(|draft| draft.resources.iter().filter(|resource| ids.iter().any(|id| id == &resource.id)).flat_map(|resource| resource.assets.iter().map(|asset| asset.id.clone())).collect::<Vec<_>>()).unwrap_or_default();
            self.link.choices.selected.retain(|saved| !ids.iter().any(|id| id == saved));
            self.link.choices.pdfs.retain(|saved| !ids.iter().any(|id| id == saved));
            self.link.choices.sources.retain(|saved| !ids.iter().any(|id| id == saved));
            self.link.choices.html.retain(|saved| !ids.iter().any(|id| id == saved));
            self.link.choices.files.retain(|saved| !owned.iter().any(|asset| asset == saved));
            self.link.choices.confirmed = false;
        } else {
            for id in ids {
                if self.link.choices.selected.iter().any(|saved| saved == &id) {
                    continue;
                }
                if self.link.choices.selected.len() >= 32 {
                    break;
                }
                self.link.choices.selected.push(id);
                self.link.choices.confirmed = false;
            }
        }
        cx.notify();
    }

    fn toggle_link_pdf(&mut self, id: String, cx: &mut Context<Self>) {
        if self.link.saving || !self.link.choices.selected.iter().any(|saved| saved == &id) {
            return;
        }
        if self.link.choices.pdfs.iter().any(|saved| saved == &id) {
            self.link.choices.pdfs.retain(|saved| saved != &id);
        } else if self.link.choices.pdfs.len() < 16 {
            self.link.choices.pdfs.push(id);
        }
        self.link.choices.confirmed = false;
        cx.notify();
    }

    fn save_link(&mut self, cx: &mut Context<Self>) {
        if self.link.saving {
            return;
        }
        let Some(draft) = self.link.draft.clone() else {
            return;
        };
        if draft.status != ImportStatus::Ready {
            return;
        }
        let body = match research_commit_request(&draft.id, &draft.resources, &self.link.choices.selected, &self.link.choices.pdfs, &self.link.choices.sources, &self.link.choices.html, &self.link.choices.files, self.link.choices.confirmed) {
            Ok(body) => body,
            Err(key) => {
                self.link.error = Some(self.t(key).to_string());
                cx.notify();
                return;
            }
        };
        self.link.saving = true;
        self.link.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/research/commit", body).map_err(|error| error.to_string())?;
                    committed_bundle_id(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.link.saving = false;
                match loaded {
                    Ok(id) => {
                        let sources = this.link.choices.sources.clone();
                        let pdfs = this.link.choices.pdfs.clone();
                        let assets = this.link.choices.files.clone();
                        this.clear_link_choices();
                        this.link.draft = None;
                        this.link.url_clear = true;
                        this.refresh(cx);
                        this.open_bundle_with(id, sources, pdfs, assets, cx);
                    }
                    Err(error) => {
                        this.link.error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn clear_link_choices(&mut self) {
        self.link.choices = ImportChoices::default();
    }

    fn toggle_link_source(&mut self, id: String, cx: &mut Context<Self>) {
        let allowed = self.link.draft.as_ref().is_some_and(|draft| draft.resources.iter().any(|resource| resource.id == id && resource.source_download));
        self.flip_link_choice(LinkChoice::Source, id, allowed, cx);
    }

    fn toggle_link_html(&mut self, id: String, cx: &mut Context<Self>) {
        let allowed = self.link.draft.as_ref().is_some_and(|draft| draft.resources.iter().any(|resource| resource.id == id && resource.html));
        self.flip_link_choice(LinkChoice::Html, id, allowed, cx);
    }

    fn toggle_link_file(&mut self, id: String, cx: &mut Context<Self>) {
        let allowed = self.link.draft.as_ref().is_some_and(|draft| {
            draft.resources.iter().any(|resource| self.link.choices.selected.iter().any(|saved| saved == &resource.id) && resource.assets.iter().any(|asset| asset.id == id))
        });
        self.flip_link_choice(LinkChoice::File, id, allowed, cx);
    }

    fn flip_link_choice(&mut self, choice: LinkChoice, id: String, allowed: bool, cx: &mut Context<Self>) {
        if self.link.saving || !allowed {
            return;
        }
        {
            let chosen = match choice {
                LinkChoice::Source => &mut self.link.choices.sources,
                LinkChoice::Html => &mut self.link.choices.html,
                LinkChoice::File => &mut self.link.choices.files,
            };
            if chosen.iter().any(|saved| saved == &id) {
                chosen.retain(|saved| saved != &id);
            } else if chosen.len() < 16 {
                chosen.push(id);
            }
        }
        self.link.choices.confirmed = false;
        cx.notify();
    }

    fn refresh_link(&mut self, cx: &mut Context<Self>) {
        if self.link.busy || self.link.saving {
            return;
        }
        let Some(url) = self.link.draft.as_ref().filter(|draft| draft.status == ImportStatus::Ready).map(|draft| draft.seed_url.clone()) else {
            return;
        };
        let body = match research_refresh_request(&url) {
            Ok(body) => body,
            Err(key) => {
                self.link.error = Some(self.t(key).to_string());
                cx.notify();
                return;
            }
        };
        self.start_inspection(body, cx);
    }

    fn resume_link(&mut self, id: String, cx: &mut Context<Self>) {
        if self.link.busy || self.link.saving {
            return;
        }
        let Some(body) = research_draft_request(&id, false) else {
            return;
        };
        self.start_inspection(body, cx);
    }

    pub(super) fn load_saved_links(&mut self, cx: &mut Context<Self>) {
        if self.link.listing {
            return;
        }
        self.link.listing = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", "/api/research/drafts", Vec::new()).map_err(|error| error.to_string())?;
                parse_saved_inspections(&bytes).map_err(|error| error)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.link.listing = false;
                match loaded {
                    Ok(saved) => {
                        this.link.saved = saved;
                        this.link.list_error = None;
                    }
                    Err(error) => this.link.list_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn saved_links(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.link.saved.is_empty() {
            return div().into_any_element();
        }
        let chrome = Chrome::from_app(cx);
        let saved = self.link.saved.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_16))
            .pb(chrome.geo(SPACE_12))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.import.link_resume")))
            .child(list_surface(chrome).children(saved.into_iter().enumerate().map(|(index, item)| {
                let id = item.id.clone();
                let status = self.t(match item.status {
                    ImportStatus::Inspecting => "paper.import.link_inspecting",
                    ImportStatus::Ready => "paper.import.link_review",
                    ImportStatus::Failed => "paper.import.link_failed",
                    ImportStatus::Cancelled => "paper.import.link_cancelled",
                });
                list_row(("paper-link-saved", index), item.seed_url, Some(status.into()), None, false, None, chrome)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.resume_link(id.clone(), cx)))
            })))
            .into_any_element()
    }
}
