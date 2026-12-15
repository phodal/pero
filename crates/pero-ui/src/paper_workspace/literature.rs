//! Public literature search on the Discover tab.
use super::super::model::{add_failure, author_line, discover_request, discovery_path, discovery_read_request, grouped_count, hit_links, import_card_links, is_identity, discovery_hold_notice, discovery_library_notice, literature_first_search, literature_orders, literature_sources, literature_status, literature_warning_key, open_link, parse_discover_result, parse_discovery, parse_paper, publication_day, read_paper_request, save_found_request, saved_hit, shown_hits, source_name, DiscoverResult, DiscoveryBatchView, DiscoveryChoice, DiscoveryWork, HitLinkKind, LiteratureOrder, LiteratureSearch, OpenDiscovery, PaperLink, SourceName, WorkspaceTab};
use super::PaperWorkspace;
use gpui_kit::{component::{input::Input, *}, prelude::*, *};
use pero_theme::{
    ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, TYPE_HEADING, action_button, empty_state, feedback,
    list_row, list_surface, search_field, segmented_option, segmented_track,
};

impl PaperWorkspace {
    pub(super) fn discover_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let found = self.literature.clone();
        let error = self.literature_error.clone();
        let held = self.discovery.is_some() && self.literature.is_none();
        let searching = self.literature_busy && !self.literature_importing;
        let first = literature_first_search(searching, self.literature.is_some() || held);
        let pane = held && first.is_none();
        let hold = discovery_hold_notice(searching, self.literature_error.is_some(), held);
        let library_note = discovery_library_notice(pane, self.error.is_some());
        let saved = self.discovery_notice.filter(|_| pane);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(self.literature_bar(cx))
            .when_some(error, |el, error| el.child(self.literature_failure(error, cx)))
            .when_some(hold, |el, key| el.child(self.literature_wait(key, cx))).when_some(library_note, |el, key| el.child(self.literature_wait(key, cx))).when_some(saved, |el, key| el.child(self.literature_wait(key, cx)))
            .child(if let Some(key) = first { self.literature_wait(key, cx) } else { match found {
                Some(found) => self.literature_hits(found, false, cx),
                None => match self.discovery.clone() {
                    Some(OpenDiscovery::Batch(batch)) => self.discovery_works(batch, cx),
                    Some(OpenDiscovery::Choose(choice)) => self.discovery_choices(choice, cx),
                    None if self.library.discoveries.is_empty() && self.library.favorites.is_empty() => {
                        let chrome = Chrome::from_app(cx);
                        empty_state(self.t("paper.literature.idle"), None, chrome).into_any_element()
                    }
                    None => self.saved_discoveries(cx),
                },
            } })
            .into_any_element()
    }

    pub(super) fn literature_wait(&self, key: &'static str, cx: &mut Context<Self>) -> AnyElement { let chrome = Chrome::from_app(cx); div().px(chrome.geo(SPACE_16)).text_color(chrome.palette.text_muted).child(self.t(key)).into_any_element() }

    pub(super) fn literature_failure(&self, error: String, cx: &mut Context<Self>) -> AnyElement {
        let kept = if self.import_open { self.import_found.is_some() } else { self.literature.is_some() };
        let retained = literature_status(false, true, kept);
        let chrome = Chrome::from_app(cx);
        div()
            .px(chrome.geo(SPACE_16))
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(feedback("paper-literature-error", self.t("paper.literature.failed"), error, pero_theme::FeedbackKind::Error, chrome))
            .when_some(retained, |el, key| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t(key))))
            .child(action_button("paper-literature-retry", self.t("paper.retry"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.retry_literature(cx))))
            .into_any_element()
    }

    fn retry_literature(&mut self, cx: &mut Context<Self>) {
        let query = if self.import_open {
            self.found_query.read(cx).value().to_string()
        } else {
            self.literature.as_ref().map(|found| found.query.clone()).filter(|query| !query.is_empty()).unwrap_or_else(|| self.found_query.read(cx).value().to_string())
        };
        self.search_literature(query, cx);
    }

    pub(super) fn literature_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let query = self.found_query.read(cx).value().to_string();
        let read_key = format!("read:{}", query.trim());
        let read_error = add_failure(self.add_error.as_ref(), &read_key).map(str::to_string);
        let reading = self.adding.as_deref() == Some(read_key.as_str());
        let mut choices = vec![None];
        choices.extend(literature_sources().iter().copied().map(Some));
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_16))
            .pb(chrome.geo(SPACE_8))
            .when(!self.import_open, |el| {
                el.child(
                    div()
                        .pt(chrome.geo(SPACE_8))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(chrome.geo(SPACE_8))
                        .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.discover")))
                        .child(
                            action_button("paper-literature-add-link", self.t("paper.literature.add_by_link"), ActionKind::Ghost, chrome, cx)
                                .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::ExternalLink.path()))
                                .on_click(cx.listener(|this, _, _, cx| this.enter_link_import(cx))),
                        ),
                )
                .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.literature.subtitle")))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(chrome.geo(SPACE_8))
                    .child(div().flex_1().min_w_0().child(search_field(Input::new(&self.found_query).small().cleanable(true), chrome).w_full()))
                    .child(
                        action_button(
                            "paper-literature-search",
                            self.t(if self.literature_busy { "paper.search.loading" } else { "paper.literature.action" }),
                            ActionKind::Primary,
                            chrome,
                            cx,
                        )
                        .disabled(self.literature_busy || query.trim().is_empty())
                        .on_click(cx.listener(|this, _, _, cx| {
                            let query = this.found_query.read(cx).value().to_string();
                            this.search_literature(query, cx);
                        })),
                    )
                    .when(self.import_open, |row| {
                        row.child(
                            action_button(
                                "paper-literature-read",
                                self.t(if reading { "paper.literature.adding" } else { "paper.literature.read" }),
                                ActionKind::Ghost,
                                chrome,
                                cx,
                            )
                            .disabled(self.adding.is_some() || query.trim().is_empty())
                            .on_click(cx.listener(|this, _, _, cx| this.read_found(cx))),
                        )
                    }),
            )
            .child(segmented_track(chrome).children(choices.into_iter().enumerate().map(|(index, source)| {
                let label = source.map(|source| self.source_label(source)).unwrap_or_else(|| self.t("paper.literature.all").to_string());
                segmented_option(("paper-literature-source", index), label, self.active_source() == source, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.choose_literature_source(source, cx)))
            })))
            .child(segmented_track(chrome).children(literature_orders(self.import_open).iter().copied().enumerate().map(|(index, order)| {
                segmented_option(("paper-literature-order", index), self.t(order.key()), self.active_order() == order, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.choose_literature_order(order, cx)))
            })))
            .when(!self.import_open, |row| row.child(action_button("paper-literature-full", self.t("paper.literature.full"), if self.literature_full_text { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                this.literature_full_text = !this.literature_full_text;
                cx.notify();
            }))))
            .child(
                div()
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .whitespace_normal()
                    .child(self.t("paper.literature.public")),
            )
            .when_some(read_error, |row, message| row.child(feedback("paper-literature-read-error", message, "", pero_theme::FeedbackKind::Error, chrome)))
            .into_any_element()
    }

    fn active_source(&self) -> Option<&'static str> {
        if self.import_open { self.import_source } else { self.literature_source }
    }

    fn active_order(&self) -> LiteratureOrder {
        if self.import_open { self.import_order } else { self.literature_order }
    }

    fn choose_literature_source(&mut self, source: Option<&'static str>, cx: &mut Context<Self>) {
        if self.import_open { self.import_source = source; cx.notify(); } else { self.literature_source = source; self.research_again(cx); }
    }

    fn choose_literature_order(&mut self, order: LiteratureOrder, cx: &mut Context<Self>) {
        if self.import_open { self.import_order = order; cx.notify(); } else { self.literature_order = order; self.research_again(cx); }
    }

    fn research_again(&mut self, cx: &mut Context<Self>) {
        if let Some(query) = self.literature.as_ref().map(|found| found.query.clone()) {
            self.search_literature(query, cx);
        } else {
            cx.notify();
        }
    }

    fn clear_literature_filters(&mut self, cx: &mut Context<Self>) {
        let refetch = self.literature.is_some() && (self.literature_source.is_some() || self.literature_order != LiteratureOrder::Relevance);
        self.literature_full_text = false;
        self.literature_source = None;
        self.literature_order = LiteratureOrder::Relevance;
        if refetch {
            self.research_again(cx);
        } else {
            cx.notify();
        }
    }

    pub(super) fn literature_hits(&self, found: LiteratureSearch, card: bool, cx: &mut Context<Self>) -> AnyElement {
        let refreshing = literature_status(self.literature_busy && !self.literature_importing, false, true);
        let shown = shown_hits(&found.items, if self.import_open { LiteratureOrder::Relevance } else { self.literature_order }, self.literature_full_text && !self.import_open);
        let can_clear = !self.import_open && shown.is_empty() && (self.literature_source.is_some() || (self.literature_full_text && !found.items.is_empty()));
        let mut hits = Vec::new();
        for (index, hit) in shown.iter().enumerate() {
            hits.push(self.literature_hit(index, hit, card, cx));
        }
        let chrome = Chrome::from_app(cx);
        div()
            .id("paper-literature-hits")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_16))
            .gap(chrome.geo(SPACE_8))
            .child(
                div()
                    .px(chrome.geo(SPACE_8))
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(self.t("paper.literature.notice")),
            )
            .when_some(refreshing, |el, key| el.child(div().px(chrome.geo(SPACE_8)).whitespace_normal().text_color(chrome.palette.text_muted).child(self.t(key))))
            .when_some(literature_warning_key(found.warnings.len(), found.items.len()), |el, key| el.child(div().px(chrome.geo(SPACE_8)).whitespace_normal().text_color(chrome.palette.text_muted).child(self.t(key))))
            .children(found.warnings.iter().enumerate().map(|(index, warning)| {
                feedback(("paper-literature-warning", index), warning.clone(), "", pero_theme::FeedbackKind::Warning, chrome)
            }))
            .when(!self.import_open && !found.warnings.is_empty() && self.literature_error.is_none(), |el| el.child(action_button("paper-literature-warn-retry", self.t("paper.retry"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.retry_literature(cx)))))
            .when(found.items.is_empty() && !can_clear, |el| el.child(empty_state(self.t("paper.literature.empty"), None, chrome)))
            .when(can_clear, |el| el.child(empty_state(self.t("paper.literature.filtered"), None, chrome)).child(action_button("paper-literature-clear", self.t("paper.literature.clear"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.clear_literature_filters(cx)))))
            .when(found.cited_scope && !found.items.is_empty(), |el| el.child(div().px(chrome.geo(SPACE_8)).whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.literature.cited_scope"))))
            .when(!shown.is_empty(), |el| {
                let count = self.t("paper.literature.count").replace("{n}", &shown.len().to_string()).replace("{query}", &found.query);
                el.child(div().px(chrome.geo(SPACE_8)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(count))
                    .child(list_surface(chrome).children(hits))
            })
            .into_any_element()
    }

    fn literature_hit(&self, index: usize, hit: &super::super::model::LiteratureHit, card: bool, cx: &mut Context<Self>) -> AnyElement {
        let key = format!("{}:{}", hit.source, hit.id);
        let source = hit.source.clone();
        let id = hit.id.clone();
        let saved = saved_hit(&self.library.papers, hit);
        let open = self.literature_details.as_deref() == Some(key.as_str());
        let trailing = match source_name(&hit.source) {
            SourceName::Known(name) => name.to_string(),
            SourceName::Raw(name) => name.to_string(),
            SourceName::LocalPdf => self.t("paper.source.local_pdf").to_string(),
            SourceName::Imported => self.t("paper.source.imported").to_string(),
        };
        let failed = add_failure(self.add_error.as_ref(), &key).map(str::to_string);
        let label = if saved.is_some() {
            self.t("paper.literature.saved")
        } else if self.adding.as_deref() == Some(key.as_str()) {
            self.t("paper.literature.adding")
        } else if failed.is_some() {
            self.t("paper.retry")
        } else {
            self.t("paper.literature.add")
        };
        let day = publication_day(&hit.published);
        let mut meta = author_line(&hit.authors, self.t("paper.authors.et_al"));
        if !day.is_empty() {
            if !meta.is_empty() { meta.push_str(" · "); }
            meta.push_str(&day);
        }
        meta.push_str(" · ");
        meta.push_str(self.t(if hit.full_text { "paper.content.full_text" } else { "paper.content.abstract" }));
        let citations = hit.citations.map(|count| {
            let mut line = self.t("paper.literature.citations").replace("{n}", &grouped_count(count));
            if !hit.citation_source.is_empty() {
                line.push_str(" (");
                line.push_str(&self.source_label(&hit.citation_source));
                line.push(')');
            }
            line
        });
        let votes = hit.votes.map(|count| self.t("paper.literature.votes").replace("{n}", &grouped_count(count)));
        let stars = hit.stars.map(|count| self.t("paper.literature.stars").replace("{n}", &grouped_count(count)));
        let preview: String = if card { hit.abstract_text.clone() } else { hit.abstract_text.chars().take(500).collect() };
        let links = hit_links(hit);
        let card_links = card.then(|| import_card_links(hit)).unwrap_or_default();
        let detail_key = key.clone();
        let show_more = if card { !hit.alternatives.is_empty() } else { !links.is_empty() || !hit.alternatives.is_empty() || hit.abstract_text.chars().count() > 500 };
        let more = if card { format!("{} ({})", self.t("paper.literature.other_sources"), hit.alternatives.len()) } else { self.t("paper.literature.details").to_string() };
        let details = open.then(|| self.literature_details_body(index, hit, card, cx));
        let card_buttons = if card && !card_links.is_empty() { self.found_link_buttons(index, hit, card_links, true, cx) } else { Vec::new() };
        let chrome = Chrome::from_app(cx);
        div()
            .child(list_row(("paper-found", index), hit.title.clone(), Some(SharedString::from(trailing)), None, false, Some(action_button(("paper-found-add", index), label, if saved.is_some() { ActionKind::Ghost } else { ActionKind::Primary }, chrome, cx).disabled(saved.is_none() && self.adding.is_some()).on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                if let Some(paper_id) = saved.clone() { this.open_saved_paper(paper_id, cx); } else { this.add_found(source.clone(), id.clone(), cx); }
            })).into_any_element()), chrome))
            .child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(meta))
            .when_some(citations, |row, citations| row.child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(citations)))
            .when_some(votes, |row, votes| row.child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(votes)))
            .when_some(stars, |row, stars| row.child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(stars)))
            .when(!preview.is_empty(), |row| row.child(div().px(chrome.geo(SPACE_12)).pb(chrome.geo(SPACE_8)).whitespace_normal().text_color(chrome.palette.text_muted).child(preview))).when_some(failed, |row, message| row.child(feedback(("paper-found-add-error", index), message, "", pero_theme::FeedbackKind::Error, chrome)))
            .when(card && !hit.doi.is_empty(), |row| row.child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(format!("{}: {}", self.t("paper.literature.doi"), hit.doi))))
            .when(!card_buttons.is_empty(), |row| row.child(div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).px(chrome.geo(SPACE_12)).children(card_buttons)))
            .when(show_more, |row| row.child(action_button(("paper-found-details", index), more, if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.literature_details = (this.literature_details.as_deref() != Some(detail_key.as_str())).then(|| detail_key.clone());
                cx.notify();
            }))))
            .when_some(details, |row, details| row.child(details))
            .when_some(self.literature_thumbs.get(&hit.thumbnail_id).and_then(|bytes| bytes.clone()), |row, bytes| {
                row.child(
                    img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes)))
                        .id(("paper-found-thumb", index))
                        .max_w(px(240.))
                        .max_h(px(135.))
                        .object_fit(gpui_kit::ObjectFit::Contain),
                )
            })
            .into_any_element()
    }

    fn found_link_buttons(&self, index: usize, hit: &super::super::model::LiteratureHit, links: Vec<(HitLinkKind, String)>, paper_page: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chrome = Chrome::from_app(cx);
        links.into_iter().enumerate().map(|(slot, (kind, url))| {
            let label = if paper_page && kind == HitLinkKind::Source {
                match source_name("huggingface") {
                    SourceName::Known(name) => name.to_string(),
                    SourceName::Raw(name) => name.to_string(),
                    SourceName::LocalPdf => self.t("paper.source.local_pdf").to_string(),
                    SourceName::Imported => self.t("paper.source.imported").to_string(),
                }
            } else {
                match kind {
                    HitLinkKind::Source => self.source_label(&hit.source),
                    other => self.t(other.key().unwrap_or("paper.source.url")).to_string(),
                }
            };
            action_button(("paper-found-link", index * 16 + slot), label, ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))).into_any_element()
        }).collect()
    }

    fn literature_details_body(&self, index: usize, hit: &super::super::model::LiteratureHit, card: bool, cx: &mut Context<Self>) -> AnyElement {
        let link_buttons = if card { Vec::new() } else { self.found_link_buttons(index, hit, hit_links(hit), false, cx) };
        let chrome = Chrome::from_app(cx);
        let mut alt_rows = Vec::new();
        for (slot, alt) in hit.alternatives.iter().enumerate() {
            let label = match source_name(&alt.source) {
                SourceName::Known(name) => name.to_string(),
                SourceName::Raw(name) => name.to_string(),
                SourceName::LocalPdf => self.t("paper.source.local_pdf").to_string(),
                SourceName::Imported => self.t("paper.source.imported").to_string(),
            };
            let url = alt.url.clone();
            alt_rows.push(if open_link(&url) {
                action_button(("paper-found-alt", index * 16 + slot), label, ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() }))).into_any_element()
            } else {
                div().text_color(chrome.palette.text_muted).child(label).into_any_element()
            });
        }
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_8))
            .when(!card && hit.abstract_text.chars().count() > 500, |el| el.child(div().whitespace_normal().child(hit.abstract_text.clone())))
            .when(!link_buttons.is_empty(), |el| el.child(div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).children(link_buttons)))
            .when(!alt_rows.is_empty(), |el| el.child(div().flex().flex_col().gap(chrome.geo(SPACE_8)).children(alt_rows)))
            .into_any_element()
    }

    pub(super) fn library_favorites(&self, cx: &mut Context<Self>) -> AnyElement {
        let open = self.favorites_open;
        let count = self.library.favorites.len();
        let rows = open.then(|| self.library.favorites.iter().enumerate().map(|(index, favorite)| self.favorite_row(index, favorite, cx)).collect::<Vec<_>>());
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .px(chrome.geo(SPACE_12))
            .pt(chrome.geo(SPACE_8))
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button("paper-library-favorites", format!("{} {count}", self.t("paper.favorite.title")), if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| { this.favorites_open = !this.favorites_open; cx.notify(); })),
            )
            .when_some(rows, |el, rows| el.child(list_surface(chrome).children(rows)))
            .into_any_element()
    }

    fn saved_discoveries(&self, cx: &mut Context<Self>) -> AnyElement {
        let favorites: Vec<AnyElement> = self
            .library
            .favorites
            .iter()
            .enumerate()
            .map(|(index, favorite)| self.favorite_row(index, favorite, cx))
            .collect();
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .when(!favorites.is_empty(), |el| {
                el.child(
                    div()
                        .px(chrome.geo(SPACE_12))
                        .pt(chrome.geo(SPACE_8))
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .child(self.t("paper.favorite.title").to_string()),
                )
                .child(list_surface(chrome).children(favorites))
            })
            .child(self.named_body("paper-discoveries", &self.library.discoveries, "paper.discover.empty", true, super::RecordKind::Keep, cx))
            .into_any_element()
    }

    fn save_favorite(&mut self, batch_id: String, work_id: String, cx: &mut Context<Self>) {
        if self.literature_busy {
            return;
        }
        let Some(body) = discovery_read_request(&batch_id, &work_id) else {
            return;
        };
        self.literature_busy = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let saved = cx.background_executor().spawn(async move { apps.app_api("paper-agent", "POST", "/api/favorites", body).map_err(|error| error.to_string()) }).await;
            let _ = this.update(cx, |this, cx| {
                this.literature_busy = false;
                match saved {
                    Ok(_) => { this.literature_error = None; this.discovery_notice = Some("paper.favorite.saved"); this.refresh(cx); }
                    Err(error) => { this.literature_error = Some(error); this.discovery_notice = None; cx.notify(); }
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn open_discovery(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(path) = discovery_path(&id) else {
            return;
        };
        if self.literature_busy {
            return;
        }
        self.literature_busy = true;
        self.literature_error = None;
        self.discovery_notice = None;
        self.add_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    parse_discovery(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.literature_busy = false;
                match loaded {
                    Ok(batch) => {
                        this.discovery = Some(OpenDiscovery::Batch(batch));
                        this.literature_error = None;
                    }
                    Err(error) => this.literature_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn favorite_row(&self, index: usize, favorite: &super::super::model::Favorite, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let batch = favorite.batch_id.clone();
        let work = favorite.work_id.clone();
        let seed = favorite.seed_id.clone();
        let readable = favorite.has_abstract;
        let comparable = readable && !seed.is_empty();
        let url = favorite.url.clone();
        let linked = open_link(&url);
        let busy = self.literature_busy;
        let row = if readable {
            let read_batch = batch.clone();
            let read_work = work.clone();
            list_row(("paper-favorite", index), favorite.title.clone(), None, None, false, None, chrome)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.read_discovery(read_batch.clone(), read_work.clone(), cx)))
                .into_any_element()
        } else {
            list_row(("paper-favorite", index), favorite.title.clone(), None, None, false, None, chrome).into_any_element()
        };
        let mut actions = Vec::new();
        if comparable {
            let compare_batch = batch.clone();
            let compare_work = work.clone();
            let compare_seed = seed.clone();
            actions.push(
                action_button(format!("paper-favorite-compare-{index}"), self.t("paper.compare.title"), ActionKind::Ghost, chrome, cx)
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.compare_favorite(compare_batch.clone(), compare_work.clone(), compare_seed.clone(), cx);
                    }))
                    .into_any_element(),
            );
        }
        actions.push(
            action_button(format!("paper-favorite-source-{index}"), self.t("paper.favorite.source"), ActionKind::Ghost, chrome, cx)
                .disabled(busy)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.open_discovery(batch.clone(), cx);
                }))
                .into_any_element(),
        );
        if linked {
            actions.push(
                action_button(format!("paper-favorite-original-{index}"), self.t("paper.source.url"), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        cx.emit(PaperLink { url: url.clone() });
                    }))
                    .into_any_element(),
            );
        }
        div()
            .flex()
            .flex_col()
            .child(row)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(SPACE_8))
                    .px(chrome.geo(SPACE_12))
                    .pb(chrome.geo(SPACE_8))
                    .children(actions),
            )
            .into_any_element()
    }

    fn read_discovery(&mut self, batch_id: String, work_id: String, cx: &mut Context<Self>) {
        self.open_found(batch_id, work_id, None, cx);
    }

    fn compare_favorite(&mut self, batch_id: String, work_id: String, seed_id: String, cx: &mut Context<Self>) {
        if seed_id.is_empty() {
            return;
        }
        self.open_found(batch_id, work_id, Some(seed_id), cx);
    }

    fn open_found(&mut self, batch_id: String, work_id: String, compare_seed: Option<String>, cx: &mut Context<Self>) {
        if self.literature_busy {
            return;
        }
        let Some(body) = discovery_read_request(&batch_id, &work_id) else {
            return;
        };
        self.literature_busy = true;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/discoveries/read", body).map_err(|error| error.to_string())?;
                    parse_paper(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.literature_busy = false;
                match loaded {
                    Ok(paper) => {
                        let id = paper.id.clone();
                        this.literature_error = None;
                        this.discovery = None;
                        this.refresh(cx);
                        if let Some(seed) = compare_seed.filter(|seed| seed != &id) {
                            this.selected = vec![seed, id];
                            this.comparing = true;
                            this.reading = None; this.touch_object();
                            this.record = None;
                            this.bundle = None;
                            this.tab = WorkspaceTab::Library;
                            cx.notify();
                        } else {
                            this.open_saved_paper(id, cx);
                        }
                    }
                    Err(error) => {
                        this.literature_error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn start_discovery(&mut self, seed_id: String, relation: String, page: u32, work_id: Option<String>, cx: &mut Context<Self>) {
        let Some(body) = discover_request(&seed_id, &relation, page, work_id.as_deref()) else {
            return;
        };
        if self.literature_busy {
            return;
        }
        self.literature_busy = true;
        self.literature_error = None;
        self.discovery_notice = None;
        self.add_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/discover", body).map_err(|error| error.to_string())?;
                    parse_discover_result(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.literature_busy = false;
                match loaded {
                    Ok(DiscoverResult::Batch(batch)) => {
                        this.discovery = Some(OpenDiscovery::Batch(batch));
                        this.literature = None;
                        this.note_discover_focus(); this.tab = WorkspaceTab::Discover;
                        this.literature_error = None;
                        this.refresh(cx);
                    }
                    Ok(DiscoverResult::Choose(candidates)) => {
                        this.discovery = Some(OpenDiscovery::Choose(DiscoveryChoice { seed_id, relation, candidates }));
                        this.literature = None;
                        this.note_discover_focus(); this.tab = WorkspaceTab::Discover;
                        this.literature_error = None;
                    }
                    Err(error) => this.literature_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn exploration_history(&self, current: Option<&str>, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.library.discoveries.is_empty() {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let busy = self.literature_busy;
        let rows = self.library.discoveries.iter().enumerate().map(|(index, record)| {
            let id = record.id.clone();
            let mut label = record.title.clone();
            let relation = self.relation_label(&record.trailing);
            if !relation.is_empty() {
                label.push_str(" / ");
                label.push_str(&relation);
            }
            if record.page > 0 {
                label.push_str(" / ");
                label.push_str(&record.page.to_string());
            }
            let row = list_row(("paper-exploration", index), label, None, None, current == Some(record.id.as_str()), None, chrome);
            if busy {
                row.into_any_element()
            } else {
                row.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_discovery(id.clone(), cx)))
                    .into_any_element()
            }
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(
                    div()
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .child(self.t("paper.discover.history").to_string()),
                )
                .child(list_surface(chrome).children(rows))
                .into_any_element(),
        )
    }

    fn discovery_choices(&self, choice: DiscoveryChoice, cx: &mut Context<Self>) -> AnyElement {
        let history = self.exploration_history(None, cx);
        let chrome = Chrome::from_app(cx);
        let seed_id = choice.seed_id.clone();
        let relation = choice.relation.clone();
        div()
            .id("paper-discovery-choices")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .gap(chrome.geo(SPACE_8))
            .when_some(history, |el, history| el.child(history))
            .child(div().child(self.t("paper.discover.confirm").to_string()))
            .child(if choice.candidates.is_empty() {
                empty_state(self.t("paper.discover.no_match"), None, chrome).into_any_element()
            } else {
                list_surface(chrome)
                    .children(choice.candidates.iter().enumerate().map(|(index, work)| {
                        let work_id = work.id.clone();
                        let seed = seed_id.clone();
                        let relation = relation.clone();
                        let url = work.original().to_string();
                        let original = if url.is_empty() {
                            None
                        } else {
                            Some(
                                action_button(format!("paper-discovery-choice-original-{index}"), self.t("paper.source.url"), ActionKind::Ghost, chrome, cx)
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        cx.stop_propagation();
                                        cx.emit(PaperLink { url: url.clone() });
                                    }))
                                    .into_any_element(),
                            )
                        };
                        let year = work.year();
                        let authors = author_line(&work.authors, self.t("paper.authors.et_al"));
                        div()
                            .child(
                                list_row(("paper-discovery-choice", index), work.title.clone(), None, None, false, original, chrome)
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| this.start_discovery(seed.clone(), relation.clone(), 1, Some(work_id.clone()), cx))),
                            )
                            .when(!authors.is_empty() || !year.is_empty(), |row| {
                                let meta = if authors.is_empty() { year.clone() } else if year.is_empty() { authors.clone() } else { format!("{authors} · {year}") };
                                row.child(
                                    div()
                                        .px(chrome.geo(SPACE_12))
                                        .pb(chrome.geo(SPACE_8))
                                        .text_size(chrome.text(TYPE_CAPTION))
                                        .text_color(chrome.palette.text_muted)
                                        .child(meta),
                                )
                            })
                    }))
                    .into_any_element()
            })
            .into_any_element()
    }

    fn discovery_works(&self, batch: DiscoveryBatchView, cx: &mut Context<Self>) -> AnyElement {
        let cards: Vec<AnyElement> = batch.works.iter().enumerate().map(|(index, work)| self.discovery_card(index, &batch, work, cx)).collect();
        let relations = self.discovery_relations(&batch.seed_id, batch.work_id.clone(), cx);
        let pages = self.discovery_pages(&batch, cx);
        let history = self.exploration_history(Some(&batch.id), cx);
        let chrome = Chrome::from_app(cx);
        let mut actions = vec![action_button("paper-discovery-back", self.t("paper.discover.back"), ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(|this, _, _, cx| {
                this.discovery = None;
                cx.notify();
            }))
            .into_any_element()];
        if is_identity(&batch.seed_id) {
            let seed = batch.seed_id.clone();
            actions.push(
                action_button("paper-discovery-seed", self.t("paper.discover.seed"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.literature_busy)
                    .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(seed.clone(), cx)))
                    .into_any_element(),
            );
        }
        let mut detail = self.relation_label(&batch.relation);
        detail.push_str(" · ");
        detail.push_str(&batch.page.to_string());
        if !batch.fetched_at.is_empty() {
            detail.push_str(" · ");
            detail.push_str(&batch.fetched_at);
        }
        div()
            .id("paper-discovery-works")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_16))
            .gap(chrome.geo(SPACE_8))
            .child(div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).children(actions))
            .when(!batch.seed_title.is_empty(), |el| el.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).child(batch.seed_title.clone())))
            .when(!batch.work_title.is_empty(), |el| el.child(div().whitespace_normal().child(batch.work_title.clone())))
            .child(div().text_color(chrome.palette.text_muted).child(detail))
            .when_some(history, |el, history| el.child(history))
            .child(relations)
            .child(if cards.is_empty() {
                empty_state(self.t("paper.discover.empty_works"), None, chrome).into_any_element()
            } else {
                list_surface(chrome).children(cards).into_any_element()
            })
            .child(pages)
            .into_any_element()
    }

    fn discovery_card(&self, index: usize, batch: &DiscoveryBatchView, work: &DiscoveryWork, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let saved = self.library.favorites.iter().any(|favorite| favorite.work_id == work.id);
        let readable = work.readable();
        let busy = self.literature_busy;
        let year = work.year();
        let year_label = if year.is_empty() { self.t("paper.discover.date_unavailable").to_string() } else { year };
        let citations = match work.citations {
            Some(count) => self.t("paper.discover.citations").replace("{count}", &grouped_count(count)),
            None => self.t("paper.discover.citations_unavailable").to_string(),
        };
        let authors = work.authors.join(", ");
        let read_batch = batch.id.clone();
        let read_work = work.id.clone();
        let title = if readable {
            list_row(("paper-discovery-work", index), work.title.clone(), None, None, false, None, chrome)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.read_discovery(read_batch.clone(), read_work.clone(), cx)))
                .into_any_element()
        } else {
            list_row(("paper-discovery-work", index), work.title.clone(), None, None, false, None, chrome).into_any_element()
        };
        let mut actions = Vec::new();
        let save_batch = batch.id.clone();
        let save_work = work.id.clone();
        let save_label = if saved { self.t("paper.favorite.saved") } else { self.t("paper.favorite.save") };
        actions.push(
            action_button(format!("paper-favorite-save-{index}"), save_label, ActionKind::Ghost, chrome, cx)
                .disabled(busy || saved)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.save_favorite(save_batch.clone(), save_work.clone(), cx);
                }))
                .into_any_element(),
        );
        if readable && is_identity(&batch.seed_id) {
            let compare_batch = batch.id.clone();
            let compare_work = work.id.clone();
            let compare_seed = batch.seed_id.clone();
            actions.push(
                action_button(format!("paper-discovery-compare-{index}"), self.t("paper.compare.title"), ActionKind::Ghost, chrome, cx)
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.compare_favorite(compare_batch.clone(), compare_work.clone(), compare_seed.clone(), cx);
                    }))
                    .into_any_element(),
            );
        }
        let url = work.original().to_string();
        if !url.is_empty() {
            actions.push(
                action_button(format!("paper-discovery-original-{index}"), self.t("paper.source.url"), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        cx.emit(PaperLink { url: url.clone() });
                    }))
                    .into_any_element(),
            );
        }
        let abstract_text = if readable { work.abstract_text.clone() } else { self.t("paper.discover.no_abstract").to_string() };
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .pb(chrome.geo(SPACE_8))
            .child(title)
            .child(
                div()
                    .px(chrome.geo(SPACE_12))
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(format!("{year_label} · {citations}")),
            )
            .when(!authors.is_empty(), |card| {
                card.child(
                    div()
                        .px(chrome.geo(SPACE_12))
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .whitespace_normal()
                        .child(authors),
                )
            })
            .child(
                div()
                    .px(chrome.geo(SPACE_12))
                    .whitespace_normal()
                    .when(!readable, |text| text.text_color(chrome.palette.text_muted))
                    .child(abstract_text),
            )
            .child(div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).px(chrome.geo(SPACE_12)).children(actions))
            .into_any_element()
    }

    fn discovery_relations(&self, seed_id: &str, work_id: String, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let seed_id = seed_id.to_string();
        let work = (!work_id.is_empty()).then_some(work_id);
        segmented_track(chrome).children(["related", "references", "citing"].into_iter().enumerate().map(|(index, relation)| {
            let seed = seed_id.clone();
            let matched = work.clone();
            segmented_option(("paper-discovery-relation", index), self.relation_label(relation), false, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.start_discovery(seed.clone(), relation.to_string(), 1, matched.clone(), cx);
            }))
        })).into_any_element()
    }

    fn discovery_pages(&self, batch: &DiscoveryBatchView, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let previous_seed = batch.seed_id.clone();
        let next_seed = batch.seed_id.clone();
        let previous_relation = batch.relation.clone();
        let next_relation = batch.relation.clone();
        let previous_work = (!batch.work_id.is_empty()).then(|| batch.work_id.clone());
        let next_work = previous_work.clone();
        let previous = batch.page.saturating_sub(1).max(1);
        let next = batch.page.saturating_add(1);
        let missing_seed = batch.seed_id.is_empty();
        div()
            .flex()
            .flex_row()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button("paper-discovery-previous", self.t("paper.program.previous"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.literature_busy || batch.page <= 1 || missing_seed)
                    .on_click(cx.listener(move |this, _, _, cx| this.start_discovery(previous_seed.clone(), previous_relation.clone(), previous, previous_work.clone(), cx))),
            )
            .child(
                action_button("paper-discovery-next", self.t("paper.program.later"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.literature_busy || !batch.has_more || missing_seed)
                    .on_click(cx.listener(move |this, _, _, cx| this.start_discovery(next_seed.clone(), next_relation.clone(), next, next_work.clone(), cx))),
            )
            .into_any_element()
    }

    fn add_found(&mut self, source: String, id: String, cx: &mut Context<Self>) {
        if self.adding.is_some() {
            return;
        }
        let body = match save_found_request(&source, &id) {
            Ok(body) => body,
            Err(key) => { self.add_error = Some((format!("{source}:{id}"), self.t(key).to_string())); cx.notify(); return; }
        };
        self.save_literature_paper(body, format!("{source}:{id}"), cx);
    }

    fn read_found(&mut self, cx: &mut Context<Self>) {
        if self.adding.is_some() {
            return;
        }
        let query = self.found_query.read(cx).value().to_string();
        let body = match read_paper_request(&query, self.import_source) {
            Ok(body) => body,
            Err(key) => { self.add_error = Some((format!("read:{}", query.trim()), self.t(key).to_string())); cx.notify(); return; }
        };
        self.save_literature_paper(body, format!("read:{}", query.trim()), cx);
    }

    fn save_literature_paper(&mut self, body: Vec<u8>, token: String, cx: &mut Context<Self>) {
        self.adding = Some(token.clone());
        self.add_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/papers", body).map_err(|error| error.to_string())?;
                    parse_paper(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.adding = None;
                match loaded {
                    Ok(paper) => {
                        let id = paper.id.clone();
                        this.literature_error = None;
                        this.refresh(cx);
                        this.open_saved_paper(id, cx);
                    }
                    Err(error) => { this.add_error = Some((token, error)); cx.notify(); }
                }
            });
        })
        .detach();
        cx.notify();
    }
}
