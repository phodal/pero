//! Library inspector abstract. The list row has no saved text, so the panel
//! loads the paper when a preview says text was saved.
use super::super::abstract_text::{abstract_preview, abstract_source};
use super::super::model::{
    content_kind_key, fetched_year, open_link, paper_api_path, parse_paper, parse_pdf, pdf_path, shown_authors, status_key, status_of, CompareDraft, PaperLink,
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
use gpui_kit::component::Disableable;
use pero_theme::{
    action_button, badge, empty_state, feedback, feedback_actions, list_row, list_surface, outline_badge, segmented_option, segmented_track, ActionKind, Chrome,
    SPACE_8, SPACE_12, TYPE_BODY, TYPE_CAPTION, TYPE_HEADING,
};

pub(super) struct PaperNotes {
    id: String,
    generation: u64,
    notes: Option<Vec<PdfNote>>,
    missing: bool,
    error: Option<String>,
    busy: bool,
}

pub(super) struct PaperAbstract {
    id: String,
    digest: String,
    generation: u64,
    text: Option<String>,
    error: Option<String>,
    busy: bool,
    expanded: bool,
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
        let added = self.added_label(&paper.fetched_at);
        let mut source = self.source_label(&paper.source);
        if let Some(year) = fetched_year(&paper.fetched_at) {
            source = format!("{source} · {year}");
        }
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
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().text_size(chrome.text(TYPE_HEADING)).child(paper.title.clone()))
            .child(authors)
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(source))
            .when(!added.is_empty(), |el| {
                el.child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(added))
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .child(badge(self.t(status_key(status)), chrome))
                    .child(outline_badge(kind, chrome)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        action_button(
                            "paper-read",
                            self.t(if status == ShelfStatus::ToRead { "paper.notes.open" } else { "paper.read.continue" }),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(read_id.clone(), cx))),
                    )
                    .child(
                        action_button("paper-inspector-more", self.t("paper.inspector.more"), ActionKind::Ghost, chrome, cx).dropdown_menu(move |menu, _, _| {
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
                    ),
            )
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
            .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).text_color(chrome.palette.text_muted).child(line))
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
        self.notes = Some(PaperNotes { id: id.clone(), generation, notes: None, missing: false, error: None, busy: true });
        let apps = crate::native::apps();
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
                    Ok(Some(pdf)) => {
                        item.notes = Some(recent_notes(&pdf.notes));
                        item.missing = false;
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
                self.summary = Some(PaperAbstract { id, digest, generation: self.summary_generation, text: Some(text), error: None, busy: false, expanded: false });
                return;
            }
        } else if !paper.has_saved_text {
            self.summary = Some(PaperAbstract { id, digest, generation: self.summary_generation, text: Some(String::new()), error: None, busy: false, expanded: false });
            return;
        }
        let Some(path) = paper_api_path(&id) else {
            return;
        };
        self.summary_generation += 1;
        let generation = self.summary_generation;
        self.summary = Some(PaperAbstract { id: id.clone(), digest, generation, text: None, error: None, busy: true, expanded: false });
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
        let actions = self.note_actions(paper_id, cx);
        let chrome = Chrome::from_app(cx);
        div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(body).child(actions).into_any_element()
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
                list_row(("paper-note", index), name, Some(SharedString::from(trailing)), None, false, None, chrome)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(id.clone(), cx)))
            }))
            .into_any_element()
    }

    fn note_actions(&self, paper_id: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let record_id = paper_id.clone();
        div()
            .flex()
            .flex_wrap()
            .gap(chrome.geo(SPACE_8))
            .child(action_button("paper-notes-record", self.t("paper.notes.record"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| { this.records_open = true; this.open_saved_paper(record_id.clone(), cx); })))
            .child(action_button("paper-notes-add", self.t("paper.notes.add"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(paper_id.clone(), cx))))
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
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(Input::new(&self.ask_input))
            .child(
                action_button("paper-inspector-ask", self.t("paper.ask"), ActionKind::Primary, chrome, cx)
                    .disabled(!ready)
                    .on_click(cx.listener(|this, _, _, cx| this.ask_paper(cx))),
            )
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
        segmented_track(chrome)
            .children(InspectorPane::ALL.into_iter().enumerate().map(|(index, pane)| {
                segmented_option(("paper-inspector-tab", index), self.t(pane.key()), self.inspector_pane == pane, chrome, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.inspector_pane = pane;
                        cx.notify();
                    }))
            }))
            .into_any_element()
    }

    pub(super) fn inspector_sections(&self, paper: &super::super::model::PaperRecord, cx: &mut Context<Self>) -> AnyElement {
        let id = paper.id.as_str();
        match self.inspector_pane {
            InspectorPane::Overview => {
                let facts = self.source_facts(paper, cx);
                let abstract_text = self.abstract_panel(id, cx);
                let ask = self.ask_panel(id, cx);
                let chrome = Chrome::from_app(cx);
                div().flex().flex_col().gap(chrome.geo(SPACE_12)).child(facts).child(abstract_text).child(ask).into_any_element()
            }
            InspectorPane::Notes => {
                let notes = self.notes_panel(id, cx);
                let files = self.file_panel(paper, cx);
                let chrome = Chrome::from_app(cx);
                div().flex().flex_col().gap(chrome.geo(SPACE_12)).child(notes).child(files).into_any_element()
            }
            InspectorPane::Related => self.related_panel(id, cx),
            InspectorPane::Workspace => self.workspace_panel(id, status_of(&self.shelf, id), cx),
        }
    }
}
