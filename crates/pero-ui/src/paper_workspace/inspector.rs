//! Library inspector abstract. The list row has no saved text, so the panel
//! loads the paper when a preview says text was saved.
use super::super::abstract_text::{abstract_preview, abstract_source};
use super::super::model::{
    content_kind_key, open_link, paper_api_path, parse_paper, parse_pdf, parse_png, pdf_path, PdfText, shown_authors, status_key, status_of, CompareDraft, PaperLink,
    PaperRecord, PdfNote, ShelfStatus,
};
use super::super::paper_ask::{ask_needs_source, ask_uses_pdf, paper_question, question_returns_focus};
use super::super::paper_notes::{note_line, recent_notes};
use super::super::related::{related_work, workspace_study_count, RelatedKind};
use super::super::related::{shown_inspector_pane, InspectorPane};
use super::PaperWorkspace;
use gpui::{prelude::*, *};
use gpui_kit::component::input::Input;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{Disableable, Icon};
use pero_chat_ui::assets::UiIcon;
use std::sync::Arc;
use pero_theme::{
    action_button, badge, empty_state, feedback, feedback_actions, list_row, list_surface, ActionKind, Chrome,
    SPACE_8, SPACE_12, TYPE_BODY, TYPE_HEADING,
};

pub(super) struct PaperNotes {
    id: String,
    generation: u64,
    notes: Option<Vec<PdfNote>>,
    pdf_preview: Option<PdfPreview>,
    page_count: Option<u32>,
    missing: bool,
    error: Option<String>,
    busy: bool,
}

struct PdfPreview {
    number: u32,
    image: Arc<Image>,
    aspect_ratio: f32,
}

pub(super) struct PaperAbstract {
    id: String,
    digest: String,
    generation: u64,
    text: Option<String>,
    error: Option<String>,
    busy: bool,
    expanded: bool,
    show_source: bool,
    show_text: bool,
}

impl PaperWorkspace {
    pub(super) fn inspector_header(&self, paper: &PaperRecord, status: ShelfStatus, cx: &mut Context<Self>) -> AnyElement {
        let authors = self.inspector_authors(&paper.id, &paper.authors, cx);
        let chrome = Chrome::from_app(cx);
        let (read_id, status_id, compare_id, pdf_id, tex_id) = (
            paper.id.clone(),
            paper.id.clone(),
            paper.id.clone(),
            paper.id.clone(),
            paper.id.clone(),
        );
        let compared = self.selected.iter().any(|id| id == &paper.id);
        let source = self.source_label(&paper.source);
        let page_count = self.notes.as_ref().filter(|notes| notes.id == paper.id).and_then(|notes| notes.page_count);
        let kind = self.t(content_kind_key(paper.resource_kind.as_deref(), &paper.content_kind)).to_string();
        let can_pdf = paper.pdf_url.is_some() || paper.has_cached_pdf;
        let can_tex = !paper.arxiv_url.is_empty();
        let busy = self.files.busy;
        let open_original = paper.source != "local-pdf" && open_link(&paper.url);
        let original_url = paper.url.clone();
        let workspace = cx.entity().downgrade();
        let original_label = self.t("paper.inspector.original").to_string();
        let pdf_label = self.t("paper.files.pdf").to_string();
        let tex_label = self.t("paper.files.tex").to_string();
        let cycle_label = self.t("paper.inspector.cycle").to_string();
        let compare_label = self.t(if compared { "paper.compare.remove" } else { "paper.compare.select" }).to_string();
        let description = page_count.map_or_else(|| {
            if paper.source == "local-pdf" { source.clone() } else { format!("{source} · {kind}") }
        }, |count| {
            let pages = self.t("paper.preview.page_count").replace("{n}", &count.to_string());
            format!("{source} · {pages}")
        });
        div()
            .flex().flex_col().min_w_0().gap(px(10.))
            .child(div().flex().items_center().justify_between().gap(px(8.))
                .child(div().flex().items_center().gap(px(6.)).min_w_0().text_size(px(13.))
                    .text_color(chrome.palette.text_muted)
                    .child(Icon::default().path(UiIcon::File.path()).size(px(16.)))
                    .child(div().whitespace_normal().child(description)))
                .child(div().flex().items_center().gap(px(4.)).flex_shrink_0()
                    .child(
                        action_button("paper-inspector-more", self.t("paper.inspector.more"), ActionKind::Ghost, chrome, cx).icon(Icon::default().path(UiIcon::Dots.path())).dropdown_menu(move |menu, _, _| {
                            let mut menu = menu;
                            if open_original {
                                let workspace = workspace.clone();
                                let url = original_url.clone();
                                let original_label = original_label.clone();
                                menu = menu.item(PopupMenuItem::new(original_label).on_click(move |_, _, cx| {
                                    let _ = workspace.update(cx, |_, cx| cx.emit(PaperLink { url: url.clone() }));
                                }));
                            }
                            if can_pdf {
                                let workspace = workspace.clone();
                                let pdf_id = pdf_id.clone();
                                let pdf_label = pdf_label.clone();
                                menu = menu.item(PopupMenuItem::new(pdf_label).disabled(busy).on_click(move |_, _, cx| {
                                    let _ = workspace.update(cx, |this, cx| this.start_files(pdf_id.clone(), false, cx));
                                }));
                            }
                            if can_tex {
                                let workspace = workspace.clone();
                                let tex_id = tex_id.clone();
                                let tex_label = tex_label.clone();
                                menu = menu.item(PopupMenuItem::new(tex_label).disabled(busy).on_click(move |_, _, cx| {
                                    let _ = workspace.update(cx, |this, cx| this.start_files(tex_id.clone(), true, cx));
                                }));
                            }
                            let workspace_status = workspace.clone();
                            let status_id = status_id.clone();
                            let cycle_label = cycle_label.clone();
                            let workspace_compare = workspace.clone();
                            let compare_id = compare_id.clone();
                            let compare_label = compare_label.clone();
                            menu.item(PopupMenuItem::new(cycle_label).on_click(move |_, _, cx| {
                                let _ = workspace_status.update(cx, |this, cx| this.cycle_preview(&status_id, cx));
                            }))
                            .item(PopupMenuItem::new(compare_label).on_click(move |_, _, cx| {
                                let _ = workspace_compare.update(cx, |this, cx| this.toggle_compare(compare_id.clone(), cx));
                            }))
                        }),
                    )
                    .child(action_button("paper-library-close-inspector", self.t("paper.home.close_preview"), ActionKind::Ghost, chrome, cx)
                        .icon(Icon::default().path(UiIcon::X.path()))
                        .on_click(cx.listener(|this, _, _, cx| { this.preview = None; cx.notify(); })))))
            .child(div().whitespace_normal().text_size(px(24.)).font_weight(FontWeight::SEMIBOLD).child(paper.title.clone()))
            .child(authors)
            .child(div().flex().flex_wrap().items_center().gap(px(12.)).mt(px(4.))
                .child(action_button(
                    "paper-read",
                    self.t(if status == ShelfStatus::ToRead { "paper.notes.open" } else { "paper.read.continue" }),
                    ActionKind::Primary, chrome, cx,
                ).h(px(36.))
                 .icon(Icon::default().path(UiIcon::BookOpenText.path()))
                 .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(read_id.clone(), cx))))
                .child(badge(self.t(status_key(status)), chrome)))
            .into_any_element()
    }

    pub(super) fn inspector_authors(&self, paper_id: &str, authors: &[String], cx: &mut Context<Self>) -> AnyElement {
        let expanded = self.author_paper.as_deref() == Some(paper_id);
        let line = shown_authors(authors, expanded);
        if line.is_empty() {
            return div().into_any_element();
        }
        let chrome = Chrome::from_app(cx);
        let id = paper_id.to_string();
        let toggle = (authors.len() > 2).then(|| {
            action_button("paper-inspector-authors", self.t(if expanded { "paper.authors.fewer" } else { "paper.authors.more" }), ActionKind::Ghost, chrome, cx)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.author_paper.as_deref() == Some(id.as_str()) {
                        this.author_paper = None;
                    } else {
                        this.author_paper = Some(id.clone());
                    }
                    cx.notify();
                }))
                .into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().text_size(px(13.)).text_color(chrome.palette.text_muted).child(line))
            .when_some(toggle, |row, button| row.child(button))
            .into_any_element()
    }

    pub(super) fn refresh_acquired_notes(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.notes.as_ref().is_some_and(|item| item.id == id && (item.missing || item.busy)) {
            self.notes = None;
            self.ensure_notes(cx);
        }
    }

    pub(super) fn ensure_notes(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.preview.clone() else {
            if self.notes.is_some() {
                self.notes = None;
                self.notes_generation += 1;
            }
            return;
        };
        if self.notes.as_ref().is_some_and(|item| item.id == id && (item.busy || item.notes.is_some() || item.error.is_some() || item.missing)) {
            return;
        }
        let Some(path) = pdf_path(&id) else {
            return;
        };
        self.notes_generation += 1;
        let generation = self.notes_generation;
        self.notes = Some(PaperNotes { id: id.clone(), generation, notes: None, pdf_preview: None, page_count: None, missing: false, error: None, busy: true });
        let apps = crate::native::apps();
        let preview_apps = apps.clone();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    parse_pdf(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let Some(item) = this.notes.as_mut() else {
                    return;
                };
                if item.generation != generation {
                    return;
                }
                match loaded {
                    Ok(None) => {
                        item.notes = Some(Vec::new());
                        item.missing = true;
                        item.error = None;
                        item.busy = false;
                    }
                    Ok(Some(ref pdf)) => {
                        item.page_count = u32::try_from(pdf.pages.len()).ok().filter(|&n| n > 0);
                        item.notes = Some(recent_notes(&pdf.notes));
                        item.missing = false;
                        item.error = None;
                        item.busy = false;
                    }
                    Err(ref error) => {
                        item.error = Some(error.clone());
                        item.busy = false;
                    }
                }
                cx.notify();
            });
            // A thumbnail may take longer than the annotation response. Publish notes
            // first, and only accept the image for the same selected record/generation.
            let Ok(Some(pdf)) = loaded else { return; };
            let places = super::reader_session::stored_places();
            let Some(number) = preview_page(&pdf, &places) else { return; };
            let Some(path) = super::super::pdf_page::pdf_page_image_path(&pdf.document_id, number) else { return; };
            let preview = cx.background_executor().spawn(async move {
                let bytes = preview_apps.app_api("paper-agent", "GET", &path, Vec::new()).ok()?;
                let (width, height) = super::super::pdf_page::png_size(&bytes)?;
                // Bounded PNG validation before GPUI decoding.
                if width.saturating_mul(height) > 8_000_000 { return None; }
                let image = Arc::new(Image::from_bytes(ImageFormat::Png, parse_png(&bytes).ok()?));
                Some(PdfPreview { number, image, aspect_ratio: width as f32 / height as f32 })
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.preview.as_deref() != Some(id.as_str()) { return; }
                if let Some(item) = this.notes.as_mut().filter(|item| item.generation == generation && item.id == id) {
                    item.pdf_preview = preview;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn ensure_abstract(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.preview.clone() else {
            if self.summary.is_some() {
                self.summary = None;
                self.summary_generation += 1;
            }
            return;
        };
        let Some(paper) = self.library.papers.iter().find(|paper| paper.id == id) else {
            return;
        };
        if self.summary.as_ref().is_some_and(|item| item.id == paper.id && item.digest == paper.content_digest && (item.busy || item.text.is_some() || item.error.is_some())) {
            return;
        }
        let digest = paper.content_digest.clone();
        let title = paper.title.clone();
        if let Some(content) = paper.content.as_deref() {
            let text = abstract_source(&title, content);
            if !text.is_empty() || !paper.has_saved_text {
                self.summary = Some(PaperAbstract { id, digest, generation: self.summary_generation, text: Some(text), error: None, busy: false, expanded: false, show_source: false, show_text: false });
                return;
            }
        } else if !paper.has_saved_text {
            self.summary = Some(PaperAbstract { id, digest, generation: self.summary_generation, text: Some(String::new()), error: None, busy: false, expanded: false, show_source: false, show_text: false });
            return;
        }
        let Some(path) = paper_api_path(&id) else {
            return;
        };
        self.summary_generation += 1;
        let generation = self.summary_generation;
        self.summary = Some(PaperAbstract { id: id.clone(), digest, generation, text: None, error: None, busy: true, expanded: false, show_source: false, show_text: false });
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    let paper = parse_paper(&bytes)?;
                    Ok::<_, String>(abstract_source(&title, paper.content.as_deref().unwrap_or("")))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let Some(item) = this.summary.as_mut() else {
                    return;
                };
                if item.generation != generation {
                    return;
                }
                match loaded {
                    Ok(text) => {
                        item.text = Some(text);
                        item.error = None;
                        item.busy = false;
                    }
                    Err(error) => {
                        item.error = Some(error);
                        item.busy = false;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn abstract_panel(&self, paper_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.summary.as_ref().filter(|item| item.id == paper_id) else {
            return div().into_any_element();
        };
        if item.busy || (item.text.is_none() && item.error.is_none()) {
            let chrome = Chrome::from_app(cx);
            return div().text_color(chrome.palette.text_muted).child(self.t("paper.loading")).into_any_element();
        }
        if let Some(error) = item.error.clone() {
            let chrome = Chrome::from_app(cx);
            return feedback("paper-abstract-error", self.t("paper.abstract.failed"), error, pero_theme::FeedbackKind::Error, chrome)
                .child(feedback_actions(
                    [action_button("paper-abstract-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.summary = None;
                            this.ensure_abstract(cx);
                        }))
                        .into_any_element()],
                    chrome,
                ))
                .into_any_element();
        }
        let text = item.text.as_deref().unwrap_or("").trim();
        if text.is_empty() {
            let id = paper_id.to_string();
            let chrome = Chrome::from_app(cx);
            return div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(empty_state(self.t("paper.abstract.empty"), None, chrome))
                .child(
                    action_button("paper-abstract-read", self.t("paper.notes.open"), ActionKind::Ghost, chrome, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx))),
                )
                .into_any_element();
        }
        let expanded = item.expanded;
        let (shown, long) = abstract_preview(text);
        let body = self.paper_markdown(SharedString::from(format!("paper-abstract-{paper_id}-{expanded}-{}", shown.len())), &shown, cx);
        let open_id = paper_id.to_string();
        let chrome = Chrome::from_app(cx);
        let folded = !expanded && long;
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().when(folded, |el| el.max_h(chrome.text(TYPE_BODY) * 1.6 * 14.).overflow_hidden()).child(body))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .when(long, |row| {
                        row.child(
                            action_button(
                                "paper-abstract-fold",
                                self.t(if expanded { "paper.abstract.collapse" } else { "paper.abstract.expand" }),
                                ActionKind::Ghost,
                                chrome,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(item) = this.summary.as_mut() {
                                    item.expanded = !item.expanded;
                                }
                                cx.notify();
                            })),
                        )
                    })
                    .child(
                        action_button("paper-abstract-open", self.t("paper.abstract.open"), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(open_id.clone(), cx))),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn related_panel(&self, paper_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let items = related_work(&self.library, paper_id);
        let paper_id = paper_id.to_string();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(items.is_empty(), |el| el.child(empty_state(self.t("paper.related.empty"), None, chrome)))
            .when(!items.is_empty(), |el| {
                el.child(list_surface(chrome).children(items.iter().enumerate().map(|(index, item)| {
                    let id = paper_id.clone();
                    let kind = item.kind;
                    let relation = item.detail.clone();
                    let trailing = if kind == RelatedKind::Discovery && !relation.is_empty() { self.relation_label(&relation) } else { self.t(kind.key()).to_string() };
                    list_row(("paper-related", index), item.title.clone(), Some(SharedString::from(trailing)), None, false, None, chrome)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if kind.opens_reader() {
                                this.open_saved_paper(id.clone(), cx);
                            } else {
                                let relation = if matches!(relation.as_str(), "related" | "references" | "citing") { relation.clone() } else { "related".to_string() };
                                this.start_discovery(id.clone(), relation, 1, None, cx);
                            }
                        }))
                })))
            })
            .child(
                action_button("paper-related-find", self.t("paper.discover.find"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.literature_busy)
                    .on_click(cx.listener(move |this, _, _, cx| this.start_discovery(paper_id.clone(), "related".to_string(), 1, None, cx))),
            )
            .into_any_element()
    }

    pub(super) fn workspace_panel(&self, paper_id: &str, status: ShelfStatus, cx: &mut Context<Self>) -> AnyElement {
        let count = workspace_study_count(&self.library, paper_id);
        let chrome = Chrome::from_app(cx);
        let status_id = paper_id.to_string();
        let workspace = cx.entity().downgrade();
        let choices = [
            (ShelfStatus::ToRead, "paper.status.to_read"),
            (ShelfStatus::Reading, "paper.status.reading"),
            (ShelfStatus::Reviewed, "paper.status.reviewed"),
        ];
        let status_label = self.t(status_key(status)).to_string();
        let choice_labels: Vec<(ShelfStatus, String)> = choices.into_iter().map(|(next, key)| (next, self.t(key).to_string())).collect();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.workspace.title")))
            .child(list_row("paper-brief", self.t("paper.brief.title"), Some(SharedString::from(self.t("paper.brief.unavailable"))), None, false, None, chrome))
            .child(empty_state(self.t("paper.brief.unavailable_copy"), None, chrome))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(chrome.geo(SPACE_8))
                    .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.workspace.status")))
                    .child(
                        action_button("paper-workspace-status", status_label, ActionKind::Ghost, chrome, cx).dropdown_menu(move |menu, _, _| {
                            choice_labels.iter().fold(menu, |menu, (next, label)| {
                                let workspace = workspace.clone();
                                let status_id = status_id.clone();
                                let next = *next;
                                menu.item(PopupMenuItem::new(label.clone()).checked(next == status).on_click(move |_, _, cx| {
                                    let _ = workspace.update(cx, |this, cx| this.set_preview_status(&status_id, next, cx));
                                }))
                            })
                        }),
                    ),
            )
            .child(list_row("paper-workspace-project", self.t("paper.workspace.project"), Some(SharedString::from(self.t("paper.workspace.unlinked"))), None, false, None, chrome))
            .when(count > 0, |el| el.child(list_row("paper-workspace-studies", self.t("paper.notes.record"), Some(SharedString::from(count.to_string())), None, false, None, chrome)))
            .into_any_element()
    }

    pub(super) fn notes_panel(&self, paper_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.notes.as_ref().filter(|item| item.id == paper_id) else {
            return div().into_any_element();
        };
        let busy = item.busy || (item.notes.is_none() && item.error.is_none());
        let error = item.error.clone();
        let missing = item.missing;
        let notes = item.notes.clone().unwrap_or_default();
        let paper_id = paper_id.to_string();
        let body = self.notes_body(&paper_id, busy, error, missing, notes, cx);
        let new_note = paper_id.clone();
        let chrome = Chrome::from_app(cx);
        div().flex().flex_col().gap(px(10.))
            .child(div().flex().items_center().justify_between().flex_wrap().gap(px(6.))
                .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).child(self.t("paper.preview.reading_notes")))
                .child(action_button("paper-notes-add", self.t("paper.notes.add"), ActionKind::Ghost, chrome, cx)
                    .text_color(chrome.palette.accent_text)
                    .icon(Icon::default().path(UiIcon::Plus.path()))
                    .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(new_note.clone(), cx)))))
            .child(body)
            .child(action_button("paper-notes-record", self.t("paper.notes.record"), ActionKind::Ghost, chrome, cx)
                .self_start().icon(Icon::default().path(UiIcon::Notebook.path()))
                .on_click(cx.listener(move |this, _, _, cx| { this.records_open = true; this.open_saved_paper(paper_id.clone(), cx); })))
            .into_any_element()
    }

    fn notes_body(&self, paper_id: &str, busy: bool, error: Option<String>, missing: bool, notes: Vec<PdfNote>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        if busy {
            return div().text_color(chrome.palette.text_muted).child(self.t("paper.loading")).into_any_element();
        }
        if let Some(error) = error {
            return feedback("paper-notes-error", self.t("paper.notes.failed"), error, pero_theme::FeedbackKind::Error, chrome)
                .child(feedback_actions(
                    [action_button("paper-notes-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.notes = None;
                            this.ensure_notes(cx);
                        }))
                        .into_any_element()],
                    chrome,
                ))
                .into_any_element();
        }
        if missing {
            let id = paper_id.to_string();
            return div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(empty_state(self.t("paper.notes.need_pdf"), None, chrome))
                .child(action_button("paper-notes-open", self.t("paper.notes.open"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx))))
                .into_any_element();
        }
        if notes.is_empty() {
            return empty_state(self.t("paper.notes.empty"), None, chrome).into_any_element();
        }
        let paper_id = paper_id.to_string();
        list_surface(chrome)
            .children(notes.iter().enumerate().map(|(index, note)| {
                let id = paper_id.clone();
                let line = note_line(note);
                let name = if line.is_empty() { self.t("paper.notes.untitled").to_string() } else { line };
                let mut trailing = self.t("paper.notes.page").replace("{n}", &note.page.to_string());
                let added = self.added_label(&note.created_at);
                if !added.is_empty() {
                    trailing = format!("{trailing} · {added}");
                }
                div().id(("paper-note", index)).flex().items_center().gap(px(10.)).min_h(px(66.))
                    .p(px(12.)).border_b_1().border_color(chrome.palette.border.opacity(0.6))
                    .cursor_pointer().hover(|el| el.bg(chrome.palette.surface_muted))
                    .child(div().flex().items_center().justify_center().size(px(29.)).rounded(px(5.))
                        .bg(chrome.palette.accent_soft)
                        .child(Icon::default().path(UiIcon::Notebook.path()).size(px(16.)).text_color(chrome.palette.accent_text)))
                    .child(div().flex().flex_1().min_w_0().flex_col().gap(px(4.))
                        .child(div().whitespace_normal().font_weight(FontWeight::MEDIUM).child(name))
                        .child(div().text_size(px(12.)).text_color(chrome.palette.text_muted).child(trailing)))
                    .child(Icon::default().path(UiIcon::ChevronRight.path()).size(px(15.)).text_color(chrome.palette.text_muted))
                    .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx)))
            }))
            .into_any_element()
    }

    pub(super) fn sync_ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let changed = self.ask_paper.as_deref() != self.preview.as_deref();
        if changed {
            self.ask_paper = self.preview.clone();
        }
        if changed || self.ask_clear {
            self.ask_clear = false;
            self.ask_input.update(cx, |state, cx| state.set_value("", window, cx));
        }
        if self.ask_focus && question_returns_focus(true) {
            self.ask_focus = false;
            let input = self.ask_input.clone();
            window.on_next_frame(move |window, cx| {
                input.update(cx, |state, cx| state.focus(window, cx));
            });
        }
    }

    pub(super) fn ask_paper(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.preview.clone() else {
            return;
        };
        let Some(paper) = self.library.papers.iter().find(|paper| paper.id == id) else {
            return;
        };
        let draft = self.ask_input.read(cx).value().to_string();
        let full_text = ask_uses_pdf(&paper.source, paper.pdf_url.is_some(), paper.has_cached_pdf, paper.has_searchable_pdf);
        let Some((message, selection)) = paper_question(&id, full_text, &draft) else {
            return;
        };
        self.ask_clear = true;
        self.ask_focus = question_returns_focus(true);
        cx.emit(CompareDraft::library(message, self.object_revision.max(1), Some(selection)));
        cx.notify();
    }

    pub(super) fn ask_panel(&self, paper_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let needs_source = self.library.papers.iter().find(|paper| paper.id == paper_id).is_some_and(|paper| ask_needs_source(paper.has_saved_text, paper.has_cached_pdf, paper.pdf_url.is_some()));
        let chrome = Chrome::from_app(cx);
        let ready = paper_question(paper_id, false, &self.ask_input.read(cx).value()).is_some();
        div().flex().flex_col().gap(chrome.geo(SPACE_8))
            .child(div().flex().items_center().gap(px(6.)).min_w_0()
                .child(div().flex_1().min_w_0().child(Input::new(&self.ask_input)
                    .prefix(Icon::default().path(UiIcon::MessageCircle.path()))))
                .child(action_button("paper-inspector-ask", self.t("paper.ask"), ActionKind::Ghost, chrome, cx)
                    .icon(Icon::default().path(UiIcon::ArrowUp.path()))
                    .disabled(!ready)
                    .on_click(cx.listener(|this, _, _, cx| this.ask_paper(cx)))))
            .when(needs_source, |row| row.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.ask.needs_source"))))
            .into_any_element()
    }

    pub(super) fn sync_inspector_pane(&mut self) {
        let next = self.preview.clone().unwrap_or_default();
        self.inspector_pane = shown_inspector_pane(&self.inspector_paper, &next, self.inspector_pane);
        self.inspector_paper = next;
    }

    pub(super) fn inspector_tabs(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div().flex().flex_wrap().items_center().gap(px(10.))
            .border_b_1().border_color(chrome.palette.border)
            .children(InspectorPane::ALL.into_iter().enumerate().map(|(index, pane)| {
                let selected = self.inspector_pane == pane;
                div().flex().items_center().h(px(40.)).border_b(px(2.))
                    .border_color(if selected { chrome.palette.accent_text } else { hsla(0., 0., 0., 0.) })
                    .child(action_button(("paper-inspector-tab", index), self.t(pane.key()), ActionKind::Ghost, chrome, cx)
                        .text_color(if selected { chrome.palette.accent_text } else { chrome.palette.text_muted })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.inspector_pane = pane;
                            cx.notify();
                        })))
            }))
            .into_any_element()
    }

    fn preview_overview(&self, paper: &PaperRecord, cx: &mut Context<Self>) -> AnyElement {
        let notes = self.notes.as_ref().filter(|notes| notes.id == paper.id);
        let preview = notes.and_then(|notes| notes.pdf_preview.as_ref());
        let show_snapshot = preview.is_none() && paper.source != "local-pdf" && paper.has_saved_text;
        let summary = self.summary.as_ref().filter(|summary| summary.id == paper.id);
        let show_source = summary.is_some_and(|item| item.show_source);
        let show_text = summary.is_some_and(|item| item.show_text);
        let facts = show_source.then(|| self.source_facts(paper, cx));
        let extracted = (show_text && !show_snapshot).then(|| self.abstract_panel(&paper.id, cx));
        let fallback = show_snapshot.then(|| self.abstract_panel(&paper.id, cx));
        let ask = self.ask_panel(&paper.id, cx);
        let chrome = Chrome::from_app(cx);
        let image = preview.map(|preview| {
            let page = self.t("paper.home.page").replace("{n}", &preview.number.to_string());
            let page_height = 230.;
            div().relative().h(px(256.)).min_w_0().overflow_hidden()
                .rounded(px(8.)).border_1().border_color(chrome.palette.border)
                .bg(chrome.palette.surface_muted).px(px(16.)).py(px(12.))
                .flex().items_center().justify_center()
                // GPUI needs both axes constrained for the image to paint inside the clipped pane.
                .child(div().w(px(page_height * preview.aspect_ratio)).max_w_full().h(px(page_height))
                    .rounded(px(4.)).overflow_hidden().border_1().border_color(chrome.palette.border)
                    .bg(chrome.palette.surface).flex().items_center().justify_center()
                    .child(img(preview.image.clone()).size_full().object_fit(ObjectFit::Contain)))
                .child(div().absolute().top(px(12.)).right(px(12.)).rounded(px(5.))
                    .bg(chrome.palette.surface).px(px(7.)).py(px(4.))
                    .text_size(px(12.)).text_color(chrome.palette.text_muted).child(page))
                .into_any_element()
        });
        let source_id = paper.id.clone();
        let text_id = paper.id.clone();
        let added = self.added_label(&paper.fetched_at);
        div().flex().flex_col().gap(px(10.)).min_w_0()
            .children(image)
            .children(fallback)
            .when_some(summary, |el, _| {
                el.child(div().flex().flex_wrap().items_center().gap(px(8.))
                    .child(action_button("paper-preview-source", self.t("paper.preview.source"), ActionKind::Ghost, chrome, cx)
                        .icon(Icon::default().path(if show_source { UiIcon::ChevronDown } else { UiIcon::ChevronRight }.path()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(item) = this.summary.as_mut().filter(|item| item.id == source_id) { item.show_source = !item.show_source; cx.notify(); }
                        })))
                    .when(!show_snapshot && paper.has_saved_text, |row| row.child(
                        action_button("paper-preview-text", self.t("paper.preview.extracted"), ActionKind::Ghost, chrome, cx)
                            .icon(Icon::default().path(if show_text { UiIcon::ChevronDown } else { UiIcon::ChevronRight }.path()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(item) = this.summary.as_mut().filter(|item| item.id == text_id) { item.show_text = !item.show_text; cx.notify(); }
                            }))
                    )))
            })
            .when_some(facts, |el, facts| el.child(list_surface(chrome).p(px(10.))
                .when(!added.is_empty(), |el| el.child(div().text_size(px(12.)).text_color(chrome.palette.text_muted).child(added)))
                .child(facts)))
            .children(extracted)
            .child(ask)
            .into_any_element()
    }

    pub(super) fn inspector_sections(&self, paper: &super::super::model::PaperRecord, cx: &mut Context<Self>) -> AnyElement {
        let id = paper.id.as_str();
        match self.inspector_pane {
            InspectorPane::Overview => self.preview_overview(paper, cx),
            InspectorPane::Notes => {
                let notes = self.notes_panel(id, cx);
                let files = self.file_panel(paper, cx);
                let chrome = Chrome::from_app(cx);
                div().flex().flex_col().gap(chrome.geo(SPACE_12)).child(notes).child(files).child(self.ask_panel(id, cx)).into_any_element()
            }
            InspectorPane::Related => self.related_panel(id, cx),
            InspectorPane::Workspace => self.workspace_panel(id, status_of(&self.shelf, id), cx),
        }
    }
}


// A remembered page is only valid for the same cached document and exact digest.
// Never fetch the remote paper, nor invent a page for an empty local document.
fn preview_page(pdf: &PdfText, places: &[u8]) -> Option<u32> {
    let count = u32::try_from(pdf.pages.len()).ok()?;
    let pin = super::super::reader_place::recall_place(places, &pdf.document_id, &pdf.file_digest, count);
    pin.map(|place| place.page)
        .filter(|number| pdf.pages.iter().any(|page| page.number == *number))
        .or_else(|| pdf.pages.first().map(|page| page.number))
}


#[cfg(test)]
mod preview_tests {
    use super::{preview_page, PdfText};
    use super::super::super::{model::PdfPageText, reader_place::remember_places};

    #[test]
    fn snapshot_uses_only_a_page_from_the_matching_document_version() {
        let mut document = PdfText {
            id: "a".repeat(64), document_id: "a".repeat(64), file_digest: "b".repeat(64),
            source_url: String::new(), original_url: String::new(),
            pages: (1..=3).map(|number| PdfPageText { number, text: String::new() }).collect(),
            notes: Vec::new(),
        };
        let places = remember_places(&[], &document.document_id, &document.file_digest, 2, 100, false, 3, None, 0, None, None, Some(&"c".repeat(64))).unwrap();
        assert_eq!(preview_page(&document, &[]), Some(1));
        assert_eq!(preview_page(&document, &places), Some(2));
        document.file_digest = "d".repeat(64);
        assert_eq!(preview_page(&document, &places), Some(1));
        document.pages.clear();
        assert_eq!(preview_page(&document, &places), None);
    }
}
