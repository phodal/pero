//! Add a paper: public search, a local PDF, or a saved text snapshot.
use super::super::model::{accept_pdf, focus_discover_search, import_request, literature_first_search, literature_request, opened_add_papers_field, parse_literature, parse_paper, pdf_import_path, thumbnail_ids, AddPapersField, AddPapersForm, PDF_IMPORT_LIMIT, WorkspaceTab};
use super::PaperWorkspace;
use pero_chat_ui::assets::UiIcon;
use gpui_kit::{component::{input::{Input, Textarea}, *}, prelude::*, PathPromptOptions, *};
use pero_theme::{
    ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, action_button, feedback, search_field, segmented_option,
    segmented_track,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ImportMode {
    Find,
    Pdf,
    Snapshot,
    Link,
}

impl PaperWorkspace {
    pub(super) fn import_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let modes = [
            (ImportMode::Find, "paper.import.find", UiIcon::Search),
            (ImportMode::Pdf, "paper.import.pdf", UiIcon::File),
            (ImportMode::Snapshot, "paper.import.snapshot", UiIcon::LayoutList),
            (ImportMode::Link, "paper.import.link", UiIcon::ExternalLink),
        ];
        let switch = div().flex_shrink_0().p(px(10.)).bg(chrome.palette.surface_muted)
            .border_b_1().border_color(chrome.palette.border)
            .child(segmented_track(chrome).flex_wrap().children(
                modes.into_iter().enumerate().map(|(index, (mode, key, icon))| {
                    segmented_option(("paper-import-mode", index), self.t(key), self.import_mode == mode, chrome, cx)
                        .icon(Icon::default().path(icon.path()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.import_mode = mode;
                            this.import_error = None;
                            this.import_focus_pending = true;
                            if mode == ImportMode::Link { this.load_saved_links(cx); }
                            cx.notify();
                        }))
                }),
            ));
        let close = action_button("paper-import-back", self.t("paper.library"), ActionKind::Ghost, chrome, cx)
            .h(px(35.)).border_color(chrome.palette.border).icon(Icon::default().path(UiIcon::ArrowLeft.path()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.leave_import(cx);
                this.interrupt_link();
                this.close_focus(cx);
            })).into_any_element();
        div().id("paper-import").flex().flex_col().flex_1().min_h_0().min_w_0()
            .child(super::paper_chrome::paper_page_header("paper-import-heading", self.t("paper.home.import"), [close], chrome))
            .child(div().min_h_0().min_w_0().flex_1().flex().flex_col().overflow_hidden()
                .rounded(px(12.)).border_1().border_color(chrome.palette.border).bg(chrome.palette.surface)
                .child(switch)
                .child(match self.import_mode {
                    ImportMode::Find => self.find_import(cx),
                    ImportMode::Pdf => self.pdf_import(cx),
                    ImportMode::Snapshot => self.snapshot_import(cx),
                    ImportMode::Link => self.link_import(cx),
                }))
            .into_any_element()
    }

    fn find_import(&self, cx: &mut Context<Self>) -> AnyElement {
        let error = self.import_search_error.clone();
        let found = self.import_found.clone();
        let first = literature_first_search(self.literature_busy && self.literature_importing, found.is_some());
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(self.literature_bar(cx))
            .when_some(error, |el, error| el.child(self.literature_failure(error, cx)))
            .when(first.is_some(), |el| el.child(self.literature_skeleton(cx)))
            .when_some(found, |el, found| el.child(self.literature_hits(found, true, cx)))
            .into_any_element()
    }

    pub(super) fn enter_import(&mut self, cx: &mut Context<Self>) {
        if self.import_open {
            return;
        }
        self.discover_query = self.found_query.read(cx).value().to_string();
        self.import_open = true;
        self.search_query_pending = true;
        self.import_focus_pending = true;
    }

    pub(super) fn enter_link_import(&mut self, cx: &mut Context<Self>) {
        self.import_mode = ImportMode::Link;
        if self.import_open {
            self.import_focus_pending = true;
            self.load_saved_links(cx);
            cx.notify();
            return;
        }
        self.enter_import(cx);
        self.load_saved_links(cx);
    }

    pub(super) fn leave_import(&mut self, cx: &mut Context<Self>) {
        if !self.import_open {
            return;
        }
        self.import_query = self.found_query.read(cx).value().to_string();
        self.import_open = false;
        self.search_query_pending = true;
    }

    pub(super) fn sync_library_focus(&mut self, window: &mut Window, _cx: &mut Context<Self>) {
        if !self.search_focus_pending { return; }
        self.search_focus_pending = false;
        let input = self.query.clone();
        window.on_next_frame(move |window, cx| {
            input.update(cx, |state, cx| state.focus(window, cx));
        });
    }

    pub(super) fn sync_search_query(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.search_query_pending {
            return;
        }
        self.search_query_pending = false;
        let next = if self.import_open { self.import_query.clone() } else { self.discover_query.clone() };
        self.found_query.update(cx, |state, cx| state.set_value(next, window, cx));
    }

    pub(super) fn sync_import_focus(&mut self, window: &mut Window, _cx: &mut Context<Self>) {
        if !self.import_focus_pending {
            return;
        }
        self.import_focus_pending = false;
        let form = match self.import_mode {
            ImportMode::Find => AddPapersForm::Find,
            ImportMode::Pdf => AddPapersForm::Pdf,
            ImportMode::Snapshot => AddPapersForm::Snapshot,
            ImportMode::Link => AddPapersForm::Link,
        };
        let Some(field) = opened_add_papers_field(form) else { return };
        let input = match field {
            AddPapersField::Search => self.found_query.clone(),
            AddPapersField::Title => self.import_title.clone(),
            AddPapersField::Link => self.link.url.clone(),
        };
        window.on_next_frame(move |window, cx| {
            input.update(cx, |state, cx| state.focus(window, cx));
        });
    }

    pub(super) fn note_discover_focus(&mut self) {
        if focus_discover_search(self.tab, WorkspaceTab::Discover) {
            self.discover_focus_pending = true;
        }
    }

    pub(super) fn sync_discover_focus(&mut self, window: &mut Window, _cx: &mut Context<Self>) {
        if !self.discover_focus_pending {
            return;
        }
        self.discover_focus_pending = false;
        if self.tab != WorkspaceTab::Discover || self.import_open || self.reading.is_some() || self.record.is_some() {
            return;
        }
        let input = self.found_query.clone();
        window.on_next_frame(move |window, cx| {
            input.update(cx, |state, cx| state.focus(window, cx));
        });
    }

    pub(super) fn search_literature(&mut self, query: String, cx: &mut Context<Self>) {
        let importing = self.import_open;
        let source = if importing { self.import_source } else { self.literature_source };
        let order = if importing { self.import_order } else { self.literature_order };
        let body = match literature_request(&query, source, order) {
            Ok(body) => body,
            Err(key) => {
                let message = self.t(key).to_string();
                if importing {
                    self.import_search_error = Some(message);
                    self.import_found = None;
                } else {
                    self.literature_error = Some(message);
                }
                cx.notify();
                return;
            }
        };
        if self.literature_busy {
            return;
        }
        self.literature_busy = true;
        self.literature_importing = importing;
        self.add_error = None;
        self.literature_generation += 1;
        let generation = self.literature_generation;
        if importing {
            self.import_found = None;
            self.import_search_error = None;
        } else {
            self.literature_error = None;
            self.discovery_notice = None;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/search", body).map_err(|error| error.to_string())?;
                    parse_literature(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.literature_generation != generation {
                    return;
                }
                this.literature_busy = false;
                this.literature_importing = false;
                match loaded {
                    Ok(found) => {
                        let ids = thumbnail_ids(&found.items);
                        if importing {
                            this.import_found = Some(found);
                            this.import_search_error = None;
                        } else {
                            this.literature = Some(found);
                            this.literature_error = None;
                        }
                        this.keep_search_thumbs(&ids);
                        for id in ids {
                            this.load_thumbnail(id, cx);
                        }
                    }
                    Err(error) => {
                        if importing {
                            this.import_search_error = Some(error);
                        } else {
                            this.literature_error = Some(error);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn keep_search_thumbs(&mut self, ids: &[String]) {
        let mut keep = ids.to_vec();
        if let Some(found) = &self.literature {
            keep.extend(thumbnail_ids(&found.items));
        }
        if let Some(found) = &self.import_found {
            keep.extend(thumbnail_ids(&found.items));
        }
        self.literature_thumbs.retain(|id, _| keep.iter().any(|kept| kept == id));
    }

    fn pdf_import(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(chrome.geo(SPACE_12))
            .px(chrome.geo(SPACE_16))
            .py(chrome.geo(SPACE_12))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.import.pdf_file")))
            .child(
                action_button(
                    "paper-import-pdf",
                    self.t(if self.importing { "paper.import.pdf_busy" } else { "paper.import.pdf_choose" }),
                    ActionKind::Primary,
                    chrome,
                    cx,
                )
                .disabled(self.importing)
                .on_click(cx.listener(|this, _, _, cx| this.choose_pdf(cx))),
            )
            .when_some(self.import_error.clone(), |el, error| {
                el.child(feedback("paper-import-pdf-error", self.t("paper.import.pdf_failed"), error, pero_theme::FeedbackKind::Error, chrome))
            })
            .into_any_element()
    }

    fn snapshot_import(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let kinds = [super::super::model::ContentKind::FullText, super::super::model::ContentKind::Abstract, super::super::model::ContentKind::Report];
        div()
            .id("paper-import-snapshot")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_16))
            .py(chrome.geo(SPACE_12))
            .gap(chrome.geo(SPACE_12))
            .child(segmented_track(chrome).children(kinds.into_iter().enumerate().map(|(index, kind)| {
                segmented_option(("paper-import-kind", index), self.t(kind.key()), self.import_kind == kind, chrome, cx).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.import_kind = kind;
                        cx.notify();
                    },
                ))
            })))
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.import.title")))
            .child(search_field(Input::new(&self.import_title), chrome).w_full())
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.import.url_label")))
            .child(search_field(Input::new(&self.import_url), chrome).w_full())
            .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.import.content")))
            .child(Textarea::new(&self.import_content).h(px(180.)).w_full())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        action_button("paper-import-file", self.t("paper.import.file"), ActionKind::Ghost, chrome, cx)
                            .disabled(self.importing)
                            .on_click(cx.listener(|this, _, window, cx| this.choose_text(window, cx))),
                    )
                    .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.import.file_hint"))),
            )
            .when_some(self.import_error.clone(), |el, error| {
                el.child(feedback("paper-import-error", self.t("paper.import.failed"), error, pero_theme::FeedbackKind::Error, chrome))
            })
            .child(
                action_button(
                    "paper-import-save",
                    self.t(if self.importing { "paper.search.loading" } else { "paper.import.save" }),
                    ActionKind::Primary,
                    chrome,
                    cx,
                )
                .disabled(self.importing)
                .self_start()
                .on_click(cx.listener(|this, _, _, cx| this.save_import(cx))),
            )
            .into_any_element()
    }

    fn save_import(&mut self, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        let title = self.import_title.read(cx).value().to_string();
        let url = self.import_url.read(cx).value().to_string();
        let content = self.import_content.read(cx).value().to_string();
        let body = match import_request(&title, &url, &content, self.import_kind) {
            Ok(body) => body,
            Err(key) => {
                self.import_error = Some(self.t(key).to_string());
                cx.notify();
                return;
            }
        };
        self.importing = true;
        self.import_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/papers/import", body).map_err(|error| error.to_string())?;
                    parse_paper(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.importing = false;
                match loaded {
                    Ok(paper) => {
                        let id = paper.id;
                        this.import_open = false;
                        this.import_error = None;
                        this.refresh(cx);
                        this.open_saved_paper(id, cx);
                    }
                    Err(error) => {
                        this.import_error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn choose_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(self.t("paper.import.file").into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let picked = match picker.await {
                Ok(Ok(paths)) => paths.and_then(|mut paths| paths.pop()),
                _ => None,
            };
            let Some(path) = picked else { return };
            let prepared = cx.background_executor().spawn(async move { read_snapshot(path) }).await;
            let _ = this.update_in(cx, |this, window, cx| {
                match prepared {
                    Ok(file) => {
                        let title_empty = this.import_title.read(cx).value().trim().is_empty();
                        if title_empty {
                            let title = file.title.clone();
                            this.import_title.update(cx, |state, cx| state.set_value(title, window, cx));
                        }
                        let content = file.content;
                        this.import_content.update(cx, |state, cx| state.set_value(content, window, cx));
                        this.import_error = None;
                    }
                    Err(key) => this.import_error = Some(this.t(key).to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn choose_pdf(&mut self, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(self.t("paper.import.pdf_choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let picked = match picker.await {
                Ok(Ok(paths)) => paths.and_then(|mut paths| paths.pop()),
                _ => None,
            };
            let Some(path) = picked else {
                return;
            };
            let _ = this.update(cx, |this, cx| this.start_pdf_import(path, cx));
        })
        .detach();
    }

    pub(super) fn start_pdf_import(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        cx.spawn(async move |this, cx| {
            let prepared = cx.background_executor().spawn(async move { read_pdf(path) }).await;
            let (api_path, bytes) = match prepared {
                Ok(ready) => ready,
                Err(key) => {
                    let _ = this.update(cx, |this, cx| {
                        this.import_error = Some(this.t(key).to_string());
                        cx.notify();
                    });
                    return;
                }
            };
            let _ = this.update(cx, |this, cx| {
                this.importing = true;
                this.import_error = None;
                cx.notify();
            });
            let apps = crate::native::apps();
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_pdf_import("paper-agent", &api_path, bytes).map_err(|error| error.to_string())?;
                    parse_paper(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.importing = false;
                match loaded {
                    Ok(paper) => {
                        let id = paper.id;
                        this.import_open = false;
                        this.import_error = None;
                        this.refresh(cx);
                        this.open_saved_paper(id, cx);
                    }
                    Err(error) => {
                        this.import_error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(super) fn import_status(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.reading.is_none() && self.record.is_none() && self.tab == super::super::model::WorkspaceTab::Library && self.import_open && self.import_mode == ImportMode::Pdf {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        if self.importing {
            return Some(div().px(chrome.geo(SPACE_16)).pb(chrome.geo(SPACE_8)).text_color(chrome.palette.text_muted).child(self.t("paper.import.pdf_busy")).into_any_element());
        }
        self.import_error.clone().map(|error| feedback("paper-drop-error", self.t("paper.import.pdf_failed"), error, pero_theme::FeedbackKind::Error, chrome).into_any_element())
    }
}

/// The workbench imports the first dropped file, the same file the web import uses.
pub(crate) fn dropped_pdf(paths: &[std::path::PathBuf]) -> Option<std::path::PathBuf> {
    paths.first().cloned()
}

#[cfg(test)]
mod tests {
    use super::dropped_pdf;

    #[test]
    fn drop_imports_the_first_file() {
        let first = std::path::PathBuf::from("paper.pdf");
        let second = std::path::PathBuf::from("other.pdf");
        assert_eq!(dropped_pdf(&[first.clone(), second]), Some(first));
        assert!(dropped_pdf(&[]).is_none());
    }
}

fn read_snapshot(path: std::path::PathBuf) -> Result<super::super::model::SnapshotFile, &'static str> {
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
    let len = std::fs::metadata(&path).map_err(|_| "paper.import.file_invalid")?.len();
    if len > 500_000 {
        return Err("paper.import.file_invalid");
    }
    let bytes = std::fs::read(&path).map_err(|_| "paper.import.file_invalid")?;
    super::super::model::snapshot_file(name, &bytes)
}

fn read_pdf(path: std::path::PathBuf) -> Result<(String, Vec<u8>), &'static str> {
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
    let api_path = pdf_import_path(name)?;
    let len = std::fs::metadata(&path).map_err(|_| "paper.import.pdf_file")?.len();
    if len == 0 || len > u64::try_from(PDF_IMPORT_LIMIT).unwrap_or(0) {
        return Err("paper.import.pdf_file");
    }
    let bytes = std::fs::read(&path).map_err(|_| "paper.import.pdf_file")?;
    accept_pdf(&bytes)?;
    Ok((api_path, bytes))
}
