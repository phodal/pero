//! Inspect one public research URL and save the references it names.
use super::super::model::{
    committed_bundle_id, parse_import_draft, research_commit_request, research_draft_request, research_inspect_request, ImportDraftView, ImportStatus,
};
use super::PaperWorkspace;
use gpui_kit::{component::{input::{Input, InputState}, *}, prelude::*, *};
use pero_theme::{
    ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, action_button, empty_state, feedback, list_row, list_surface, search_field,
};

pub(super) struct LinkDesk {
    pub(super) url: Entity<InputState>,
    generation: u64,
    busy: bool,
    saving: bool,
    error: Option<String>,
    draft: Option<ImportDraftView>,
    selected: Vec<String>,
    pdfs: Vec<String>,
    confirmed: bool,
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
            selected: Vec::new(),
            pdfs: Vec::new(),
            confirmed: false,
        }
    }
}

impl PaperWorkspace {
    pub(super) fn interrupt_link(&mut self) {
        self.link.generation += 1;
        self.link.busy = false;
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
        div()
            .id("paper-import-link")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(self.link_bar(&url, draft.is_some(), cx))
            .when(open, |el| el.child(self.link_reset(cx)))
            .when_some(error, |el, error| el.child(self.link_error(error, cx)))
            .when_some(draft, |el, draft| el.child(self.link_draft(draft, cx)))
            .into_any_element()
    }

    fn link_bar(&self, url: &str, drafted: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let busy = self.link.busy;
        let saving = self.link.saving;
        div()
            .flex()
            .items_center()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_16))
            .pt(chrome.geo(SPACE_12))
            .child(div().flex_1().min_w_0().child(search_field(Input::new(&self.link.url), chrome).w_full()))
            .child(
                action_button(
                    "paper-link-inspect",
                    self.t(if busy { "paper.import.link_inspecting" } else { "paper.import.link_inspect" }),
                    ActionKind::Primary,
                    chrome,
                    cx,
                )
                .disabled(busy || saving || url.trim().is_empty() || drafted)
                .on_click(cx.listener(|this, _, _, cx| this.inspect_link(cx))),
            )
            .into_any_element()
    }

    fn link_reset(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div().px(chrome.geo(SPACE_16)).child(
            action_button("paper-link-new", self.t("paper.import.link_new"), ActionKind::Ghost, chrome, cx)
                .disabled(self.link.saving)
                .self_start()
                .on_click(cx.listener(|this, _, _, cx| this.reset_link(cx))),
        )
        .into_any_element()
    }

    fn link_error(&self, error: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .px(chrome.geo(SPACE_16))
            .child(
                feedback("paper-link-error", self.t("paper.import.link_failed"), error, pero_theme::FeedbackKind::Error, chrome).child(
                    action_button("paper-link-error-retry", self.t("paper.import.link_retry"), ActionKind::Primary, chrome, cx)
                        .disabled(self.link.busy || self.link.saving || self.link.draft.is_some())
                        .on_click(cx.listener(|this, _, _, cx| this.inspect_link(cx))),
                ),
            )
            .into_any_element()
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
                    .on_click(cx.listener(|this, _, _, cx| this.inspect_link(cx))),
            )
            .into_any_element(),
            ImportStatus::Cancelled => feedback("paper-link-cancelled", self.t("paper.import.link_cancelled"), "", pero_theme::FeedbackKind::Warning, chrome)
                .child(
                    action_button("paper-link-retry", self.t("paper.import.link_retry"), ActionKind::Primary, chrome, cx)
                        .disabled(self.link.busy || self.link.saving)
                        .on_click(cx.listener(|this, _, _, cx| this.inspect_link(cx))),
                )
                .into_any_element(),
            ImportStatus::Ready => div().into_any_element(),
        }
    }

    fn link_ready(&self, draft: ImportDraftView, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let saving = self.link.saving;
        let downloads = !self.link.pdfs.is_empty();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.import.link_review").to_string()))
            .children(draft.warnings.iter().enumerate().map(|(index, warning)| {
                feedback(("paper-link-warning", index), warning.clone(), "", pero_theme::FeedbackKind::Warning, chrome)
            }))
            .when(draft.resources.is_empty(), |el| el.child(empty_state(self.t("paper.import.link_empty"), None, chrome)))
            .when(!draft.resources.is_empty(), |el| {
                el.child(list_surface(chrome).children(draft.resources.iter().enumerate().map(|(index, resource)| {
                    let id = resource.id.clone();
                    let pdf_id = resource.id.clone();
                    let selected = self.link.selected.iter().any(|saved| saved == &resource.id);
                    let pdf = resource.kind == "pdf_candidate";
                    let pdf_on = self.link.pdfs.iter().any(|saved| saved == &resource.id);
                    let mut caption = if resource.kind_key.is_empty() { resource.kind.clone() } else { self.t(resource.kind_key).to_string() };
                    if !resource.revision.is_empty() {
                        caption.push_str(" · ");
                        caption.push_str(&resource.revision);
                    }
                    div().child(
                        list_row(
                            ("paper-link-resource", index),
                            resource.title.clone(),
                            Some(caption.into()),
                            None,
                            selected,
                            pdf.then(|| {
                                action_button(
                                    ("paper-link-pdf", index),
                                    self.t("paper.import.link_pdf"),
                                    if pdf_on { ActionKind::Primary } else { ActionKind::Ghost },
                                    chrome,
                                    cx,
                                )
                                .disabled(saving || !selected)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.toggle_link_pdf(pdf_id.clone(), cx);
                                }))
                                .into_any_element()
                            }),
                            chrome,
                        )
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_link_resource(id.clone(), cx))),
                    )
                })))
            })
            .child(
                div()
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(self.t(if downloads { "paper.import.link_confirm" } else { "paper.import.link_scope" }).to_string()),
            )
            .when(downloads, |el| {
                el.child(
                    action_button("paper-link-confirm", self.t("paper.import.link_confirm"), if self.link.confirmed { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                        .disabled(saving)
                        .self_start()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.link.confirmed = !this.link.confirmed;
                            cx.notify();
                        })),
                )
            })
            .child(
                action_button(
                    "paper-link-save",
                    self.t(if saving {
                        "paper.import.link_saving"
                    } else if downloads {
                        "paper.import.link_save_files"
                    } else {
                        "paper.import.link_save"
                    }),
                    ActionKind::Primary,
                    chrome,
                    cx,
                )
                .disabled(saving || self.link.selected.is_empty() || downloads && !self.link.confirmed)
                .self_start()
                .on_click(cx.listener(|this, _, _, cx| this.save_link(cx))),
            )
            .into_any_element()
    }

    fn inspect_link(&mut self, cx: &mut Context<Self>) {
        if self.link.busy || self.link.saving {
            return;
        }
        let url = self.link.url.read(cx).value().to_string();
        let body = match research_inspect_request(&url) {
            Ok(body) => body,
            Err(key) => {
                self.link.error = Some(self.t(key).to_string());
                cx.notify();
                return;
            }
        };
        self.link.generation += 1;
        let generation = self.link.generation;
        self.link.busy = true;
        self.link.error = None;
        self.link.draft = None;
        self.link.selected.clear();
        self.link.pdfs.clear();
        self.link.confirmed = false;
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

    fn reset_link(&mut self, cx: &mut Context<Self>) {
        let inspecting = self.link.draft.as_ref().filter(|draft| draft.status == ImportStatus::Inspecting).map(|draft| draft.id.clone());
        self.interrupt_link();
        self.link.draft = None;
        self.link.error = None;
        self.link.selected.clear();
        self.link.pdfs.clear();
        self.link.confirmed = false;
        if let Some(id) = inspecting {
            if let Some(body) = research_draft_request(&id, true) {
                let apps = crate::native::apps();
                cx.spawn(async move |_, cx| {
                    cx.background_executor()
                        .spawn(async move {
                            let _ = apps.app_api("paper-agent", "POST", "/api/research/inspect", body);
                        })
                        .await;
                })
                .detach();
            }
        }
        cx.notify();
    }

    fn apply_link(&mut self, draft: ImportDraftView, cx: &mut Context<Self>) {
        let fresh = draft.status == ImportStatus::Ready
            && !self.link.draft.as_ref().is_some_and(|current| current.id == draft.id && current.status == ImportStatus::Ready);
        let follow = draft.status == ImportStatus::Inspecting;
        let id = draft.id.clone();
        let generation = self.link.generation;
        if fresh {
            self.link.selected = draft.resources.iter().map(|resource| resource.id.clone()).collect();
            self.link.pdfs.clear();
            self.link.confirmed = false;
        }
        self.link.draft = Some(draft);
        self.link.error = None;
        self.link.busy = follow;
        if follow {
            self.watch_link(id, generation, cx);
        }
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
                    Ok(_) => {}
                    Err(error) => {
                        this.link.busy = false;
                        this.link.error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn toggle_link_resource(&mut self, id: String, cx: &mut Context<Self>) {
        if self.link.saving {
            return;
        }
        if self.link.selected.iter().any(|saved| saved == &id) {
            self.link.selected.retain(|saved| saved != &id);
            self.link.pdfs.retain(|saved| saved != &id);
            self.link.confirmed = false;
        } else if self.link.selected.len() < 32 {
            self.link.selected.push(id);
        }
        cx.notify();
    }

    fn toggle_link_pdf(&mut self, id: String, cx: &mut Context<Self>) {
        if self.link.saving || !self.link.selected.iter().any(|saved| saved == &id) {
            return;
        }
        if self.link.pdfs.iter().any(|saved| saved == &id) {
            self.link.pdfs.retain(|saved| saved != &id);
        } else if self.link.pdfs.len() < 16 {
            self.link.pdfs.push(id);
        }
        self.link.confirmed = false;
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
        let body = match research_commit_request(&draft.id, &draft.resources, &self.link.selected, &self.link.pdfs, self.link.confirmed) {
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
                        this.link.draft = None;
                        this.link.selected.clear();
                        this.link.pdfs.clear();
                        this.link.confirmed = false;
                        this.refresh(cx);
                        this.open_bundle(id, cx);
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
}
