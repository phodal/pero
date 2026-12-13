//! Saved HTML article outline and bounded block text.
use super::super::html_article::{block_text, parse_html_layout, resolve_anchor, selection_block, AnchorMatch, HtmlCell, HtmlLayoutBlock, HtmlRun};
use super::super::html_prepare::{html_prepare_request, parse_html_overview, parse_prepared_document, HtmlSource};
use super::super::html_page::{html_original_path, page_navigation, page_outline, page_reveal_script, page_scroll_report, page_startup_script, page_theme_script, read_page_selection, sanitized_page, PageHeading, PageImage, PageNavigation, PageSelection, PageSelectionUpdate};
use super::super::html_place::{chosen_document, chosen_scope, reading_offset, recall_html, remember_html};
use super::super::html_source::{html_source_request, parse_document_scopes, parse_html_original, HtmlEvidence, HtmlOriginal};
use super::super::model::{html_document_path, html_image_path, html_images_path, html_list_request, html_outline_request, html_read_request, parse_html_block, parse_html_image, parse_html_images, parse_html_outline, reading_question, CompareDraft, HtmlBlock, HtmlHeading, HtmlImage, HtmlImageMime, PaperLink};
use super::PaperWorkspace;
use gpui_kit::{base::ElementExt, component::Disableable, prelude::*, *};
use pero_theme::{Chrome, SPACE_8, TYPE_BODY, TYPE_CAPTION, TYPE_HEADING, TYPE_TITLE, action_button, feedback, list_row};
use std::collections::HashMap;

pub(super) struct HtmlDesk {
    pub(super) paper_id: String,
    pub(super) generation: u64,
    pub(super) document_id: String,
    headings: Vec<HtmlHeading>,
    next_start: Option<u32>,
    block: Option<HtmlBlock>,
    error: Option<String>,
    pub(super) busy: bool,
    images: Vec<(String, String, Vec<u8>, HtmlImageMime)>,
    image_generation: u64,
    image_busy: bool,
    image_partial: bool,
    article: Vec<HtmlLayoutBlock>,
    article_truncated: bool,
    article_busy: bool,
    article_error: Option<(usize, String)>,
    pub(super) source_url: String,
    partial: bool,
    sources: Vec<HtmlSource>,
    withheld: bool,
    pub(super) review_url: String,
    pub(super) reading: Option<super::super::html_reading::ReadingOffer>,
    pub(super) reading_tex: bool,
    pub(super) reading_busy: bool,
    pub(super) reading_ticket: u64,
    pub(super)     reading_error: Option<String>,
    pub(super) preparing: bool,
    focus: Option<String>,
    candidates: Vec<String>,
    unresolved: Option<String>,
    original: Option<HtmlOriginal>,
    original_block: String,
    original_busy: bool,
    original_ticket: u64,
    evidence: Vec<HtmlEvidence>,
    scope: Option<usize>,
    pending_original: Option<(String, Option<u32>)>,
    page_raw: Option<String>,
    page_html: Option<String>,
    page_generation: u64,
    page_built: u64,
    compose_ticket: u64,
    page_view: Option<Entity<gpui_webview::WebView>>,
    page_selection: Option<PageSelection>,
    page_outline: Vec<PageHeading>,
    page_scroll: Option<i32>,
    pub(super) scroll: ScrollHandle,
    pub(super) restore_scroll: Option<i32>,
    anchors: HashMap<String, ScrollAnchor>,
}

impl HtmlDesk {
    pub(super) fn empty() -> Self {
        Self { paper_id: String::new(), generation: 0, document_id: String::new(), headings: Vec::new(), next_start: None, block: None, error: None, busy: false, images: Vec::new(), image_generation: 0, image_busy: false, image_partial: false, article: Vec::new(), article_truncated: false, article_busy: false, article_error: None, source_url: String::new(), partial: false, sources: Vec::new(), withheld: false, review_url: String::new(), reading: None, reading_tex: false, reading_busy: false, reading_ticket: 0, reading_error: None, preparing: false, focus: None, candidates: Vec::new(), unresolved: None, original: None, original_block: String::new(), original_busy: false, original_ticket: 0, evidence: Vec::new(), scope: None, pending_original: None, page_raw: None, page_html: None, page_generation: 0, page_built: 0, compose_ticket: 0, page_view: None, page_selection: None, page_outline: Vec::new(), page_scroll: None, scroll: ScrollHandle::new(), restore_scroll: None, anchors: HashMap::new() }
    }
}

impl PaperWorkspace {
    pub(super) fn load_html(&mut self, paper_id: String, generation: u64, cx: &mut Context<Self>) {
        self.html = HtmlDesk { paper_id: paper_id.clone(), generation, document_id: String::new(), headings: Vec::new(), next_start: None, block: None, error: None, busy: true, images: Vec::new(), image_generation: 0, image_busy: false, image_partial: false, article: Vec::new(), article_truncated: false, article_busy: false, article_error: None, source_url: String::new(), partial: false, sources: Vec::new(), withheld: false, review_url: String::new(), reading: None, reading_tex: false, reading_busy: false, reading_ticket: 0, reading_error: None, preparing: false, focus: None, candidates: Vec::new(), unresolved: None, original: None, original_block: String::new(), original_busy: false, original_ticket: 0, evidence: Vec::new(), scope: None, pending_original: None, page_raw: None, page_html: None, page_generation: 0, page_built: 0, compose_ticket: 0, page_view: None, page_selection: None, page_outline: Vec::new(), page_scroll: None, scroll: ScrollHandle::new(), restore_scroll: None, anchors: HashMap::new() };
        let Some(body) = html_list_request(&paper_id) else {
            self.html.busy = false;
            return;
        };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/paper-document", body).map_err(|error| error.to_string())?;
                let overview = parse_html_overview(&bytes)?;
                Ok((overview, bytes))
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id { return; }
                match loaded {
                    Ok((overview, bytes)) => {
                        this.html.busy = false;
                        this.html.error = None;
                        let saved = recall_html(&stored_html_places(), &paper_id);
                        let document_id = chosen_document(saved.as_ref().map(|place| place.document_id.as_str()), &overview.revisions);
                        let evidence = document_id.as_deref().map(|id| parse_document_scopes(&bytes, id)).unwrap_or_default();
                        this.html.scope = saved.as_ref().and_then(|place| chosen_scope(&place.bundle_id, &place.resource_id, &evidence));
                        this.html.restore_scroll = saved.as_ref().filter(|place| document_id.as_ref().is_some_and(|id| id == &place.document_id) && place.offset > 0).map(|place| place.offset);
                        this.html.page_scroll = saved.as_ref().filter(|place| document_id.as_ref().is_some_and(|id| id == &place.document_id) && place.page_offset > 0).map(|place| place.page_offset);
                        this.html.evidence = evidence;
                        if let Some(document_id) = document_id {
                            this.load_html_outline(document_id, 0, cx);
                        } else {
                            this.html.sources = overview.sources;
                            this.html.withheld = overview.withheld;
                            this.html.review_url = overview.review_url;
                        }
                    }
                    Err(error) => {
                        this.html.busy = false;
                        this.html.error = Some(error);
                    }
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_html_outline(&mut self, document_id: String, start: u32, cx: &mut Context<Self>) {
        if self.html.busy { return; }
        let Some(body) = html_outline_request(&document_id, start) else { return; };
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        self.html.busy = true;
        if self.html.document_id != document_id {
            self.html.article_busy = false;
            self.html.article_error = None;
        }
        self.html.document_id = document_id.clone();
        if start == 0 {
            self.keep_html_place();
            self.load_html_images(document_id.clone(), cx);
            self.load_html_article(document_id.clone(), 0, cx);
            self.load_html_page(document_id.clone(), cx);
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/paper-document", body).map_err(|error| error.to_string())?;
                parse_html_outline(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id || this.html.document_id != document_id { return; }
                this.html.busy = false;
                match loaded {
                    Ok(outline) => {
                        if start == 0 { this.html.headings.clear(); }
                        for heading in outline.headings {
                            if !this.html.headings.iter().any(|item| item.id == heading.id) { this.html.headings.push(heading); }
                        }
                        this.html.next_start = outline.next_start;
                        this.html.error = None;
                    }
                    Err(error) => this.html.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn read_html_block(&mut self, block_id: String, start: u32, cx: &mut Context<Self>) {
        if self.html.busy { return; }
        let document_id = self.html.document_id.clone();
        let Some(body) = html_read_request(&document_id, &block_id, start) else { return; };
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        self.html.busy = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/paper-document", body).map_err(|error| error.to_string())?;
                parse_html_block(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id { return; }
                this.html.busy = false;
                match loaded {
                    Ok(block) => { this.html.block = Some(block); this.html.error = None; }
                    Err(error) => this.html.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_html_article(&mut self, document_id: String, skip: usize, cx: &mut Context<Self>) {
        if self.html.article_busy { return; }
        let Some(path) = html_document_path(&document_id) else { return };
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        self.html.article_busy = true;
        self.html.article_error = None;
        if skip == 0 {
            self.html.article.clear();
            self.html.article_truncated = false;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_html_layout(&bytes, skip)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id || this.html.document_id != document_id { return; }
                this.html.article_busy = false;
                match loaded {
                    Ok(article) => {
                        if skip == 0 {
                            this.html.article = article.blocks;
                        } else if this.html.article.len() == skip {
                            this.html.article.extend(article.blocks);
                        }
                        this.html.article_truncated = article.truncated;
                        this.html.source_url = article.source_url;
                        this.html.partial = article.partial;
                        this.remember_anchors();
                        this.compose_html_page(cx);
                    }
                    Err(error) => this.html.article_error = Some((skip, error)),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn load_html_images(&mut self, document_id: String, cx: &mut Context<Self>) {
        let Some(path) = html_images_path(&document_id) else { return; };
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        self.html.image_generation = self.html.image_generation.wrapping_add(1);
        let image_generation = self.html.image_generation;
        self.html.image_busy = true;
        self.html.image_partial = false;
        self.html.images.clear();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_html_images(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id || this.html.document_id != document_id || this.html.image_generation != image_generation { return; }
                this.html.image_busy = false;
                match loaded {
                    Ok(set) => {
                        this.html.image_partial = set.partial;
                        for image in set.assets { this.load_html_image(document_id.clone(), image, generation, image_generation, cx); }
                    }
                    Err(_) => this.html.image_partial = false,
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_html_image(&mut self, document_id: String, image: HtmlImage, generation: u64, image_generation: u64, cx: &mut Context<Self>) {
        let Some(path) = html_image_path(&document_id, &image.id) else { return; };
        let paper_id = self.html.paper_id.clone();
        let mime = image.mime;
        let id = image.id;
        let url = image.url;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_html_image(mime, &bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id || this.html.image_generation != image_generation { return; }
                if let Ok(bytes) = loaded {
                    if !this.html.images.iter().any(|(saved, _, _, _)| saved == &id) { this.html.images.push((id, url, bytes, mime)); }
                    this.compose_html_page(cx);
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_html_page(&mut self, document_id: String, cx: &mut Context<Self>) {
        let Some(path) = html_original_path(&document_id) else { return };
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                if bytes.len() > 8 * 1024 * 1024 { return Err("Invalid document".to_string()); }
                String::from_utf8(bytes).map_err(|_| "Invalid document".to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id || this.html.document_id != document_id { return; }
                if let Ok(raw) = loaded {
                    this.html.page_raw = Some(raw);
                    this.compose_html_page(cx);
                }
                cx.notify();
            });
        }).detach();
    }

    fn compose_html_page(&mut self, cx: &mut Context<Self>) {
        let Some(raw) = self.html.page_raw.clone() else { return };
        let source = self.html.source_url.clone();
        let images: Vec<(String, &'static str, Vec<u8>)> = self.html.images.iter().map(|(_, url, bytes, mime)| (url.clone(), image_mime_name(*mime), bytes.clone())).collect();
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        let document_id = self.html.document_id.clone();
        self.html.compose_ticket = self.html.compose_ticket.wrapping_add(1);
        let ticket = self.html.compose_ticket;
        cx.spawn(async move |this, cx| {
            let composed = cx.background_executor().spawn(async move {
                let refs: Vec<PageImage<'_>> = images.iter().map(|(url, mime, bytes)| PageImage { url, mime, bytes }).collect();
                sanitized_page(&raw, &source, &refs)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id || this.html.document_id != document_id || this.html.compose_ticket != ticket { return; }
                match composed {
                    Ok(page) if this.html.page_html.as_deref() != Some(page.as_str()) => {
                        this.html.page_outline = page_outline(&page);
                        this.html.page_html = Some(page);
                        this.html.page_generation = this.html.page_generation.wrapping_add(1);
                        this.html.page_view = None;
                        this.html.page_selection = None;
                    }
                    Ok(_) => {}
                    Err(_) => {
                        this.html.page_html = None;
                        this.html.page_view = None;
                        this.html.page_outline.clear();
                    }
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn hold_html_page(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = &self.html.page_view {
            view.update(cx, |view, _| view.hide());
        }
    }

    pub(super) fn ensure_html_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.html.page_html.is_none() {
            self.html.page_view = None;
            return;
        }
        if self.html.page_view.is_some() && self.html.page_built == self.html.page_generation {
            return;
        }
        let Some(html) = self.html.page_html.clone() else { return };
        let (sender, receiver) = async_channel::bounded(16);
        let links = sender.clone();
        let source = self.html.source_url.clone();
        let startup = page_startup_script(self.html.page_scroll.unwrap_or(0));
        let builder = wry::WebViewBuilder::new()
            .with_html(&html)
            .with_initialization_script_for_main_only(&startup, true)
            .with_navigation_handler(move |uri| match page_navigation(&uri, &source) {
                PageNavigation::Allow => true,
                PageNavigation::Reveal(id) => { let _ = links.try_send(PageEvent::Reveal(id)); false }
                PageNavigation::Open(url) => { let _ = links.try_send(PageEvent::Link(url)); false }
                PageNavigation::Ignore => false,
            })
            .with_ipc_handler(move |request| {
                if request.body().len() <= 16_384 {
                    let _ = sender.try_send(PageEvent::Selection(request.body().to_string()));
                }
            });
        let built = match gpui_webview::WebView::build(builder, window, cx) {
            Ok(mut view) => {
                view.hide();
                let view = cx.new(|_| view);
                cx.spawn(async move |this, cx| {
                    while let Ok(event) = receiver.recv().await {
                        let _ = this.update(cx, |this, cx| match event {
                            PageEvent::Link(url) => cx.emit(PaperLink { url }),
                            PageEvent::Reveal(id) => this.reveal_page_heading(&id, cx),
                            PageEvent::Selection(body) => match read_page_selection(&body) {
                                PageSelectionUpdate::Keep(selection) => { this.html.page_selection = Some(selection); cx.notify(); }
                                PageSelectionUpdate::Clear => { this.html.page_selection = None; cx.notify(); }
                                PageSelectionUpdate::Ignore => { if let Some(offset) = page_scroll_report(&body) { this.note_page_scroll(offset); } }
                            },
                        });
                    }
                }).detach();
                Some(view)
            }
            Err(_) => None,
        };
        self.html.page_built = self.html.page_generation;
        self.html.page_view = built;
    }

    pub(super) fn html_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.html.document_id.is_empty() && self.html.headings.is_empty() && self.html.error.is_none() && !self.html.busy && self.html.sources.is_empty() && !self.html.withheld && !self.html.preparing && self.html.review_url.is_empty() && self.html.reading.is_none() && !self.html.reading_busy && self.html.reading_error.is_none() {
            return None;
        }
        let headings = self.html.headings.clone();
        let block = self.html.block.clone();
        let error = self.html.error.clone();
        let busy = self.html.busy;
        let next_start = self.html.next_start;
        let document_id = self.html.document_id.clone();
        let rows: Vec<AnyElement> = headings.iter().enumerate().map(|(index, heading)| self.html_heading(index, heading, busy, cx)).collect();
        let block_view = block.as_ref().map(|block| self.html_block(block, busy, cx));
        let prepares: Vec<AnyElement> = document_id.is_empty().then(|| self.html.sources.clone()).into_iter().flatten().enumerate().map(|(index, source)| self.html_prepare_button(index, &source, busy, cx)).collect();
        let reading = self.reading_panel(cx);
        let article: Vec<AnyElement> = self.html.article.iter().enumerate().map(|(index, block)| self.html_layout_block(index, block, cx)).collect();
        let scopes = self.html_scope_rows(cx);
        let candidates: Vec<AnyElement> = self.html.candidates.clone().into_iter().enumerate().map(|(index, id)| self.html_candidate(index, &id, cx)).collect();
        let original = self.html.original.clone().map(|window| self.html_original(&window, cx));
        let partial = self.html_partial_row(cx);
        let page = self.html.page_view.clone();
        let contents = self.page_contents(cx);
        let selection = self.page_selection_bar(cx);
        let chrome = Chrome::from_app(cx);
        Some(div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .children(selection)
            .when_some(contents, |el, contents| el.child(contents))
            .when_some(page, |el, page| {
                let shown = page.clone();
                el.child(
                    div()
                        .id("paper-html-page")
                        .w_full()
                        .h(px(840.))
                        .on_prepaint(move |_, _, cx| {
                            let dark = pero_theme::UiAppearance::global(cx).dark;
                            shown.update(cx, |view, _| {
                                view.show();
                                let _ = view.raw().evaluate_script(page_theme_script(dark));
                            });
                        })
                        .child(page),
                )
            })
            .child(list_row("paper-html-title", self.t("paper.html.title"), None, None, false, None, chrome))
            .children(scopes)
            .when_some(self.html.unresolved.clone(), |el, anchor| el.child(div().text_color(chrome.palette.text_muted).child(format!("{}: {anchor}", self.t("paper.html.unresolved")))))
            .when(!self.html.candidates.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.html.ambiguous"))))
            .children(candidates)
            .children(original)
            .children(partial)
            .when(self.html.image_busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.html.images"))))
            .when(self.html.image_partial, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.html.images_partial"))))
            .children(self.html.images.iter().enumerate().filter(|(_, (_, url, _, _))| url.is_empty() || !self.html.article.iter().any(|block| block.images.iter().any(|saved| saved.url == *url))).map(|(index, (_, _, bytes, mime))| {
                img(std::sync::Arc::new(gpui_kit::Image::from_bytes(image_format(*mime), bytes.clone()))).id(("paper-html-image", index)).max_w_full().max_h(px(220.)).object_fit(gpui_kit::ObjectFit::Contain)
            }))
            .when(self.html.withheld && document_id.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.html.unauthorized"))))
            .children(reading)
            .children(prepares)
            .when(self.html.preparing, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.html.preparing"))))
            .when(busy && headings.is_empty() && self.html.sources.is_empty(), |el| el.child(self.t("paper.html.loading")))
            .when_some(error, |el, error| el.child(feedback("paper-html-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome)))
            .when_some(self.html.article_error.clone(), |el, (skip, error)| {
                let document_id = document_id.clone();
                el.child(feedback("paper-html-article-error", self.t("paper.load_failed"), error, pero_theme::FeedbackKind::Error, chrome))
                    .child(action_button("paper-html-article-retry", self.t("paper.retry"), pero_theme::ActionKind::Ghost, chrome, cx)
                        .disabled(self.html.article_busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.load_html_article(document_id.clone(), skip, cx))))
            })
            .when(self.html.article_truncated && self.html.article_error.is_none(), |el| {
                let skip = self.html.article.len();
                let document_id = document_id.clone();
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.html.opening"))).child(action_button("paper-html-continue", self.t("paper.html.continue"), pero_theme::ActionKind::Ghost, chrome, cx).disabled(self.html.article_busy).on_click(cx.listener(move |this, _, _, cx| this.load_html_article(document_id.clone(), skip, cx))))
            })
            .children(article)
            .children(rows)
            .when_some(next_start, |el, start| {
                el.child(action_button("paper-html-more", self.t("paper.html.more"), pero_theme::ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(move |this, _, _, cx| this.load_html_outline(document_id.clone(), start, cx))))
            })
            .when_some(block_view, |el, block| el.child(block))
            .into_any_element())
    }

    fn page_contents(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.html.page_outline.is_empty() { return None; }
        let chrome = Chrome::from_app(cx);
        let rows: Vec<AnyElement> = self.html.page_outline.iter().enumerate().map(|(index, heading)| {
            let id = heading.id.clone();
            div().pl(px((heading.level.saturating_sub(1) as f32) * 12.)).child(action_button(format!("paper-html-contents-{index}"), heading.title.clone(), pero_theme::ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.reveal_page_heading(&id, cx)))).into_any_element()
        }).collect();
        Some(div().flex().flex_col().gap(chrome.geo(SPACE_8)).child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.contents").to_string())).children(rows).into_any_element())
    }

    fn reveal_page_heading(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(script) = page_reveal_script(id) else { return };
        let Some(view) = self.html.page_view.clone() else { return };
        view.update(cx, |view, _| { let _ = view.raw().evaluate_script(&script); });
    }

    fn page_selection_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let selection = self.html.page_selection.as_ref()?;
        let chrome = Chrome::from_app(cx);
        let text = selection.text.clone();
        let block_id = selection_block(&self.html.article, &selection.anchors);
        Some(
            div()
                .flex()
                .flex_wrap()
                .gap(chrome.geo(SPACE_8))
                .child(
                    action_button("paper-html-selection-ask", self.t("paper.ask"), pero_theme::ActionKind::Ghost, chrome, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.ask_html_text(text.clone(), cx))),
                )
                .when_some(block_id, |el, block_id| {
                    el.child(
                        action_button("paper-html-selection-reveal", self.t("paper.html.reveal"), pero_theme::ActionKind::Ghost, chrome, cx)
                            .disabled(self.html.original_busy || self.html_scope_required())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.html.focus = Some(block_id.clone());
                                this.reveal_original(block_id.clone(), None, cx);
                            })),
                    )
                })
                .into_any_element(),
        )
    }

    fn html_layout_block(&self, index: usize, block: &HtmlLayoutBlock, cx: &mut Context<Self>) -> AnyElement {
        let figures: Vec<_> = self.html.images.iter().filter(|(_, url, _, _)| !url.is_empty() && block.images.iter().any(|saved| saved.url == *url)).map(|(_, _, bytes, mime)| (bytes.clone(), *mime)).collect();
        let figure_notes: Vec<String> = if block.kind == "figure" {
            block.images.iter().enumerate().map(|(index, image)| {
                let name = if image.alt.is_empty() { self.t("paper.html.figure_image").replace("{n}", &(index + 1).to_string()) } else { image.alt.clone() };
                self.t("paper.html.figure_meta").replace("{name}", &name)
            }).collect()
        } else {
            Vec::new()
        };
        let size = match block.kind.as_str() {
            "title" => TYPE_TITLE,
            "heading" => TYPE_HEADING,
            "footnote" | "reference" => TYPE_CAPTION,
            _ => TYPE_BODY,
        };
        let mono = block.kind == "equation" || block.kind == "code";
        let runs = (!block.runs.is_empty()).then(|| self.html_runs(index, &block.runs, size, mono, cx));
        let focused = !block.id.is_empty() && self.html.focus.as_deref() == Some(block.id.as_str());
        let excerpt = block_text(block);
        let chrome = Chrome::from_app(cx);
        let ask = (focused && !excerpt.trim().is_empty()).then(|| {
            let excerpt = excerpt.clone();
            action_button(("paper-html-block-ask", index), self.t("paper.ask"), pero_theme::ActionKind::Ghost, chrome, cx)
                .on_click(cx.listener(move |this, _, _, cx| this.ask_html_text(excerpt.clone(), cx)))
                .into_any_element()
        });
        let reveal = (!block.id.is_empty()).then(|| {
            let block_id = block.id.clone();
            action_button(("paper-html-reveal", index), self.t("paper.html.reveal"), pero_theme::ActionKind::Ghost, chrome, cx)
                .disabled(self.html.original_busy || self.html_scope_required())
                .on_click(cx.listener(move |this, _, _, cx| this.reveal_original(block_id.clone(), None, cx)))
                .into_any_element()
        });
        div()
            .id(("paper-html-block", index))
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .anchor_scroll(self.html.anchors.get(&block.id).cloned())
            .when(focused, |el| el.bg(chrome.palette.accent_soft).px(chrome.geo(SPACE_8)).py(chrome.geo(SPACE_8)))
            .when(block.kind == "list-item", |el| el.pl(px(16.)))
            .children(runs)
            .when(!block.limitations.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).text_size(chrome.text(TYPE_CAPTION)).child(block.limitations.join("; "))))
            .when(!block.cells.is_empty(), |el| el.child(self.html_table(index, &block.cells, chrome)))
            .when(block.kind == "figure", |el| el.child(div().text_color(chrome.palette.text_muted).text_size(chrome.text(TYPE_CAPTION)).whitespace_normal().child(self.t("paper.html.figure_unseen"))))
            .children(figure_notes.into_iter().map(|note| div().text_color(chrome.palette.text_muted).text_size(chrome.text(TYPE_CAPTION)).whitespace_normal().child(note)))
            .children(figures.into_iter().enumerate().map(|(figure, (bytes, mime))| img(std::sync::Arc::new(gpui_kit::Image::from_bytes(image_format(mime), bytes))).id(("paper-html-figure", index * 4 + figure)).max_w_full().max_h(px(220.)).object_fit(gpui_kit::ObjectFit::Contain)))
            .children(ask)
            .children(reveal)
            .into_any_element()
    }

    fn html_partial_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.html.partial || self.html.source_url.is_empty() {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let url = self.html.source_url.clone();
        Some(
            list_row("paper-html-partial", self.t("paper.html.partial"), Some(SharedString::from(url.clone())), None, false, None, chrome)
                .cursor_pointer()
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() })))
                .into_any_element(),
        )
    }

    fn html_table(&self, index: usize, cells: &[HtmlCell], chrome: Chrome) -> AnyElement {
        let columns = cells.iter().map(|cell| cell.column.saturating_add(cell.column_span)).max().unwrap_or(1);
        let rows = cells.iter().map(|cell| cell.row.saturating_add(cell.row_span)).max().unwrap_or(1);
        div()
            .w_full()
            .grid()
            .grid_cols(columns)
            .grid_rows(rows)
            .gap(chrome.geo(SPACE_8))
            .children(cells.iter().enumerate().map(|(cell_index, cell)| {
                div()
                    .id(("paper-html-cell", index * 80 + cell_index))
                    .col_start(cell.column as i16 + 1)
                    .col_end(cell.column as i16 + cell.column_span as i16 + 1)
                    .row_start(cell.row as i16 + 1)
                    .row_end(cell.row as i16 + cell.row_span as i16 + 1)
                    .whitespace_normal()
                    .text_size(chrome.text(if cell.header { TYPE_CAPTION } else { TYPE_BODY }))
                    .when(cell.header, |el| el.bg(chrome.palette.accent_soft))
                    .child(cell.text.clone())
                    .into_any_element()
            }))
            .into_any_element()
    }

    fn html_runs(&self, index: usize, runs: &[HtmlRun], size: f32, mono: bool, cx: &mut Context<Self>) -> AnyElement {
        let children: Vec<AnyElement> = runs.iter().enumerate().map(|(run_index, run)| self.html_run(index, run_index, run, cx)).collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .whitespace_normal()
            .text_size(chrome.text(size))
            .when(mono, |el| el.font_family("JetBrains Mono"))
            .children(children)
            .into_any_element()
    }

    fn html_run(&self, index: usize, run_index: usize, run: &HtmlRun, cx: &mut Context<Self>) -> AnyElement {
        let url = run.url.clone();
        let target = run.target.clone();
        let cited = !target.is_empty();
        let linked = !cited && !url.is_empty();
        let math = run.math;
        let text = if run.source_formula {
            let body = if run.text.is_empty() { self.t("paper.html.formula_missing").to_string() } else { run.text.clone() };
            format!("{body} ({})", self.t("paper.html.formula_source"))
        } else {
            run.text.clone()
        };
        let link_color = Chrome::from_app(cx).palette.accent_text;
        div()
            .id(("paper-html-run", index * 40 + run_index))
            .whitespace_normal()
            .when(math, |el| el.font_family("JetBrains Mono"))
            .when(cited, |el| {
                el.text_color(link_color).cursor_pointer().on_click(cx.listener(move |this, _, window, cx| this.follow_anchor(target.clone(), window, cx)))
            })
            .when(linked, |el| {
                el.text_color(link_color).cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() })))
            })
            .child(text)
            .into_any_element()
    }

    fn html_prepare_button(&self, index: usize, source: &HtmlSource, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let bundle_id = source.bundle_id.clone();
        let resource_id = source.resource_id.clone();
        let label = if source.revision.is_empty() { self.t("paper.html.prepare").to_string() } else { format!("{} · {}", self.t("paper.html.prepare"), source.revision) };
        action_button(("paper-html-prepare", index), label, pero_theme::ActionKind::Ghost, chrome, cx)
            .disabled(busy || self.html.preparing)
            .on_click(cx.listener(move |this, _, _, cx| this.prepare_html(bundle_id.clone(), resource_id.clone(), cx)))
            .into_any_element()
    }

    pub(super) fn prepare_html(&mut self, bundle_id: String, resource_id: String, cx: &mut Context<Self>) {
        if self.html.preparing || self.html.busy {
            return;
        }
        let paper_id = self.html.paper_id.clone();
        let Some(body) = html_prepare_request(&paper_id, &bundle_id, &resource_id) else { return };
        let generation = self.html.generation;
        self.html.preparing = true;
        self.html.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/paper-document", body).map_err(|error| error.to_string())?;
                parse_prepared_document(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id { return; }
                this.html.preparing = false;
                match loaded {
                    Ok(document_id) => {
                        this.html.sources.clear();
                        this.html.withheld = false;
                        this.note_prepared_scope(bundle_id.clone(), resource_id.clone());
                        this.load_html_outline(document_id, 0, cx);
                    }
                    Err(error) => {
                        this.html.error = Some(error);
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn html_heading(&self, index: usize, heading: &HtmlHeading, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let block_id = heading.id.clone();
        list_row(("paper-html-heading", index), heading.title.clone(), Some(SharedString::from(heading.level.to_string())), None, self.html.focus.as_deref() == Some(heading.id.as_str()), None, chrome)
            .when(!busy, |row| row.cursor_pointer().on_click(cx.listener(move |this, _, window, cx| this.focus_heading(block_id.clone(), window, cx))))
            .into_any_element()
    }

    fn html_block(&self, block: &HtmlBlock, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let next = block.next_start;
        let block_id = block.id.clone();
        let source_id = block_id.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(if block.content.is_empty() { self.t("paper.html.structured").to_string() } else { block.content.clone() })
            .when(!block.content.is_empty(), |el| {
                el.child(action_button("paper-html-ask", self.t("paper.ask"), pero_theme::ActionKind::Ghost, chrome, cx).disabled(busy).on_click(cx.listener(|this, _, _, cx| this.ask_html(cx))))
            })
            .child(
                action_button("paper-html-block-source", self.t("paper.html.reveal"), pero_theme::ActionKind::Ghost, chrome, cx)
                    .disabled(busy || self.html.original_busy || self.html_scope_required())
                    .on_click(cx.listener(move |this, _, _, cx| this.reveal_original(source_id.clone(), None, cx))),
            )
            .when_some(next, |el, next| {
                el.child(
                    action_button("paper-html-next", self.t("paper.html.next"), pero_theme::ActionKind::Ghost, chrome, cx)
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.read_html_block(block_id.clone(), next, cx))),
                )
            })
            .into_any_element()
    }

    fn remember_anchors(&mut self) {
        let handle = self.html.scroll.clone();
        let ids: Vec<String> = self.html.article.iter().filter(|block| !block.id.is_empty()).map(|block| block.id.clone()).collect();
        self.html.anchors.retain(|id, _| ids.iter().any(|saved| saved == id));
        for id in ids {
            self.html.anchors.entry(id).or_insert_with(|| ScrollAnchor::for_handle(handle.clone()));
        }
    }

    fn focus_heading(&mut self, block_id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.html.candidates.clear();
        self.html.unresolved = None;
        self.html.focus = Some(block_id.clone());
        if self.html.article.iter().any(|block| block.id == block_id) {
            self.html.block = None;
            if let Some(anchor) = self.html.anchors.get(&block_id).cloned() {
                anchor.scroll_to(window, cx);
            }
            cx.notify();
            return;
        }
        self.read_html_block(block_id, 0, cx);
    }

    fn follow_anchor(&mut self, target: String, window: &mut Window, cx: &mut Context<Self>) {
        match resolve_anchor(&self.html.article, &target) {
            AnchorMatch::One(id) => self.focus_heading(id, window, cx),
            AnchorMatch::Many(ids) => {
                self.html.candidates = ids;
                self.html.unresolved = None;
                cx.notify();
            }
            AnchorMatch::None => {
                self.html.candidates.clear();
                self.html.unresolved = Some(target);
                cx.notify();
            }
        }
    }

    fn html_scope_required(&self) -> bool {
        self.html.evidence.len() > 1 && self.html.scope.is_none()
    }

    fn html_scope_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.html.evidence.len() < 2 {
            return Vec::new();
        }
        let mut rows = vec![list_row("paper-html-evidence", self.t("paper.html.evidence"), None, None, false, None, Chrome::from_app(cx)).into_any_element()];
        rows.extend(self.html.evidence.iter().enumerate().map(|(index, scope)| {
            let chrome = Chrome::from_app(cx);
            let name = scope.bundle_id.chars().take(12).collect::<String>();
            let trailing = scope.resource_id.chars().take(8).collect::<String>();
            list_row(("paper-html-scope", index), name, Some(SharedString::from(trailing)), None, self.html.scope == Some(index), None, chrome)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.choose_scope(index, cx)))
                .into_any_element()
        }));
        rows
    }

    fn html_candidate(&self, index: usize, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let block_id = id.to_string();
        list_row(("paper-html-candidate", index), id.to_string(), None, None, false, None, chrome)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| this.focus_heading(block_id.clone(), window, cx)))
            .into_any_element()
    }

    fn html_original(&self, window: &HtmlOriginal, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let chars = self.t("paper.html.original_chars").replace("{start}", &window.start.to_string()).replace("{end}", &window.end.to_string());
        let block = match (window.start_line, window.end_line) {
            (Some(start), Some(end)) => self.t("paper.html.original_block").replace("{start}", &start.to_string()).replace("{end}", &end.to_string()),
            _ => self.t("paper.html.original_missing").to_string(),
        };
        let next = window.next;
        let block_id = self.html.original_block.clone();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list_row("paper-html-original", self.t("paper.html.original"), Some(SharedString::from(chars)), None, false, None, chrome))
            .child(div().text_color(chrome.palette.text_muted).whitespace_normal().child(block))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.html.original_raw")))
            .child(div().font_family("JetBrains Mono").whitespace_normal().child(window.content.clone()))
            .child(
                action_button("paper-html-original-close", self.t("paper.html.original_close"), pero_theme::ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.html.original = None;
                        this.html.original_block.clear();
                        this.html.original_busy = false;
                        this.html.original_ticket = this.html.original_ticket.wrapping_add(1);
                        cx.notify();
                    })),
            )
            .when_some(next, |el, start| {
                el.child(
                    action_button("paper-html-original-next", self.t("paper.html.original_next"), pero_theme::ActionKind::Ghost, chrome, cx)
                        .disabled(self.html.original_busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.reveal_original(block_id.clone(), Some(start), cx))),
                )
            })
            .into_any_element()
    }

    fn note_prepared_scope(&mut self, bundle_id: String, resource_id: String) {
        if let Some(index) = chosen_scope(&bundle_id, &resource_id, &self.html.evidence) {
            self.html.scope = Some(index);
            return;
        }
        if self.html.evidence.len() >= 8 {
            return;
        }
        self.html.evidence.push(HtmlEvidence { bundle_id, resource_id });
        self.html.scope = Some(self.html.evidence.len() - 1);
    }

    fn keep_html_place(&self) {
        self.write_html_place(None, None);
    }

    pub(super) fn note_html_scroll(&mut self) {
        if self.html.restore_scroll.is_some() || self.page_image.restore_y.is_some() {
            return;
        }
        if self.html.document_id.is_empty() {
            self.note_pdf_column();
            return;
        }
        let Some(offset) = reading_offset(f32::from(self.html.scroll.offset().y)) else { return };
        self.write_html_place(Some(offset), None);
    }

    pub(super) fn restore_html_scroll(&mut self, window: &mut Window) {
        let Some(offset) = self.html.restore_scroll else { return };
        if offset <= 0 {
            self.html.restore_scroll = None;
            return;
        }
        if self.html.article.is_empty() && self.html.headings.is_empty() && (self.html.busy || self.html.article_busy) {
            return;
        }
        self.html.restore_scroll = None;
        let scroll = self.html.scroll.clone();
        window.on_next_frame(move |window, _| {
            window.on_next_frame(move |_, _| {
                let down = px(offset as f32);
                let max = scroll.max_offset().y;
                let y = if down > max { max } else { down };
                scroll.set_offset(point(px(0.), -y));
            });
        });
    }

    fn note_page_scroll(&mut self, offset: i32) {
        if !(0..=1_000_000).contains(&offset) || self.html.page_scroll == Some(offset) { return; }
        self.html.page_scroll = Some(offset);
        self.write_html_place(None, Some(offset));
    }

    fn write_html_place(&self, offset: Option<i32>, page_offset: Option<i32>) {
        let (bundle_id, resource_id) = self.html.scope.and_then(|index| self.html.evidence.get(index)).map(|scope| (scope.bundle_id.as_str(), scope.resource_id.as_str())).unwrap_or(("", ""));
        let Some(bytes) = remember_html(&stored_html_places(), &self.html.paper_id, &self.html.document_id, bundle_id, resource_id, offset, page_offset) else { return };
        write_html_places(&bytes);
    }

    fn choose_scope(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.html.evidence.len() {
            return;
        }
        self.html.scope = Some(index);
        self.keep_html_place();
        let Some((block_id, start)) = self.html.pending_original.clone() else {
            self.html.original = None;
            self.html.original_block.clear();
            cx.notify();
            return;
        };
        self.reveal_original(block_id, start, cx);
    }

    fn reveal_original(&mut self, block_id: String, start: Option<u32>, cx: &mut Context<Self>) {
        if self.html.original_busy || block_id.is_empty() {
            return;
        }
        let scope = if self.html.evidence.len() == 1 {
            Some(0)
        } else {
            self.html.scope.filter(|index| *index < self.html.evidence.len())
        };
        if self.html.evidence.len() > 1 && scope.is_none() {
            self.html.pending_original = Some((block_id, start));
            self.html.original = None;
            cx.notify();
            return;
        }
        let chosen = scope.and_then(|index| self.html.evidence.get(index));
        let bundle = chosen.map(|scope| scope.bundle_id.clone());
        let resource = chosen.map(|scope| scope.resource_id.clone());
        let document_id = self.html.document_id.clone();
        let Some(body) = html_source_request(&document_id, &block_id, start, bundle.as_deref(), resource.as_deref()) else { return };
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        self.html.original_busy = true;
        self.html.original_ticket = self.html.original_ticket.wrapping_add(1);
        let ticket = self.html.original_ticket;
        self.html.pending_original = None;
        self.html.error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/paper-document", body).map_err(|error| error.to_string())?;
                parse_html_original(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.original_ticket != ticket || this.html.paper_id != paper_id || this.html.document_id != document_id { return; }
                this.html.original_busy = false;
                match loaded {
                    Ok(window) if window.document_id == document_id => {
                        this.html.original = Some(window);
                        this.html.original_block = block_id;
                        this.html.error = None;
                    }
                    Ok(_) => this.html.error = Some("Invalid document".to_string()),
                    Err(error) => this.html.error = Some(error),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn ask_html_text(&mut self, excerpt: String, cx: &mut Context<Self>) {
        if excerpt.trim().is_empty() { return; }
        let title = self.reading.as_ref().and_then(|reading| reading.record.as_ref()).map(|paper| paper.title.clone()).unwrap_or_default();
        cx.emit(CompareDraft::library(reading_question(self.t("paper.ask.question"), &title, &excerpt), 0, None));
    }

    fn ask_html(&mut self, cx: &mut Context<Self>) {
        let Some(block) = self.html.block.clone() else { return };
        if block.content.is_empty() { return; }
        let title = self.reading.as_ref().and_then(|reading| reading.record.as_ref()).map(|paper| paper.title.clone()).unwrap_or_default();
        cx.emit(CompareDraft::library(reading_question(self.t("paper.ask.question"), &title, &block.content), 0, None));
    }
}

enum PageEvent {
    Link(String),
    Reveal(String),
    Selection(String),
}

fn image_mime_name(mime: HtmlImageMime) -> &'static str {
    match mime {
        HtmlImageMime::Png => "image/png",
        HtmlImageMime::Jpeg => "image/jpeg",
        HtmlImageMime::Webp => "image/webp",
        HtmlImageMime::Gif => "image/gif",
    }
}

fn image_format(mime: HtmlImageMime) -> gpui_kit::ImageFormat {
    match mime {
        HtmlImageMime::Png => gpui_kit::ImageFormat::Png,
        HtmlImageMime::Jpeg => gpui_kit::ImageFormat::Jpeg,
        HtmlImageMime::Webp => gpui_kit::ImageFormat::Webp,
        HtmlImageMime::Gif => gpui_kit::ImageFormat::Gif,
    }
}

fn stored_html_places() -> Vec<u8> {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-html.json")) else {
        return Vec::new();
    };
    std::fs::read(path).unwrap_or_default()
}

fn write_html_places(bytes: &[u8]) {
    let Some(path) = crate::native::native_data_dir().map(|dir| dir.join("paper-agent-html.json")) else {
        return;
    };
    let _ = std::fs::write(path, bytes);
}
