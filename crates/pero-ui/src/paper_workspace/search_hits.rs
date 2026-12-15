//! Saved-library search hits, including the snapshot behind each excerpt.
use super::super::model::{open_link, PaperLink, SavedSearch, WorkspaceTab};
use super::PaperWorkspace;
use gpui_kit::{component::Icon, prelude::*, *};
use pero_theme::{
    ActionKind, Chrome, SPACE_4, SPACE_8, SPACE_12, SPACE_16, TYPE_BODY, TYPE_CAPTION, TYPE_HEADING, action_button,
    empty_state_icon, feedback, list_row,
};

impl PaperWorkspace {
    pub(super) fn hit_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let hits = self.hits.clone().unwrap_or(SavedSearch { query: String::new(), items: Vec::new(), total_matches: 0, returned: 0, truncated: false, query_truncated: false, query_terms: Vec::new() });
        let find_more = action_button("paper-search-find", self.t("paper.library.find"), ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(|this, _, _, cx| this.select_tab(WorkspaceTab::Discover, cx)));
        div()
            .id("paper-hits")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_16))
            .gap(chrome.geo(SPACE_8))
            .when_some(super::super::model::library_search_notice(self.searching), |el, key| el.child(div().px(chrome.geo(SPACE_4)).text_color(chrome.palette.text_muted).child(self.t(key))))
            .when(!hits.items.is_empty(), |el| {
                let mut papers: Vec<&str> = hits.items.iter().map(|hit| hit.paper_id.as_str()).collect();
                papers.sort_unstable();
                papers.dedup();
                let paper_count = papers.len().to_string();
                let passage_count = hits.returned.to_string();
                el.child(
                    div()
                        .px(chrome.geo(SPACE_4))
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap(chrome.geo(SPACE_8))
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .flex_wrap()
                                .gap(chrome.geo(SPACE_4))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(chrome.palette.text)
                                        .child(paper_count),
                                )
                                .child(self.t("paper.search.papers"))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(chrome.palette.text)
                                        .child(passage_count),
                                )
                                .child(self.t("paper.search.passages")),
                        )
                        .child(self.t("paper.search.best")),
                )
            })
            .when(hits.query_truncated, |el| {
                el.child(feedback("paper-search-truncated", self.t("paper.search.terms"), self.t("paper.search.truncated"), pero_theme::FeedbackKind::Warning, chrome))
            })
            .when(hits.items.is_empty(), |el| {
                el.child(empty_state_icon("icons/search.svg", self.t("paper.search.empty"), None, chrome)).child(find_more)
            })
            .when(!hits.items.is_empty(), |el| {
                el.children(hits.items.iter().enumerate().map(|(index, hit)| {
                    let passage = hit.clone();
                    let trailing = self.hit_label(hit);
                    let detail_id = hit.id.clone();
                    let open = self.search_detail.as_deref() == Some(hit.id.as_str());
                    let selected = self.reading.as_ref().and_then(|reading| reading.passage.as_ref()).is_some_and(|passage| passage.id == hit.id);
                    let show_url = !hit.url.is_empty();
                    let show_digest = !hit.digest.is_empty();
                    let url = hit.url.clone();
                    let digest = hit.digest.clone();
                    let link = list_row(("paper-hit-url", index), self.t("paper.source.url"), Some(SharedString::from(url.clone())), None, false, None, chrome);
                    let opened = url.clone();
                    let link = if open_link(&url) {
                        link.cursor_pointer()
                            .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: opened.clone() })))
                            .into_any_element()
                    } else {
                        link.into_any_element()
                    };
                    div()
                        .id(("paper-hit", index))
                        .flex()
                        .flex_col()
                        .gap(chrome.geo(SPACE_8))
                        .px(chrome.geo(SPACE_12))
                        .py(chrome.geo(SPACE_12))
                        .border_b(px(0.5))
                        .border_color(chrome.palette.border)
                        .when(selected, |card| card.bg(chrome.palette.accent_soft))
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .gap(chrome.geo(SPACE_12))
                                .child(
                                    Icon::default()
                                        .path(pero_chat_ui::assets::UiIcon::File.path())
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
                                            action_button(("paper-hit-open", index), hit.title.clone(), ActionKind::Ghost, chrome, cx)
                                                .on_click(cx.listener(move |this, _, _, cx| this.open_passage(passage.clone(), cx))),
                                        )
                                        .when(!trailing.is_empty(), |col| {
                                            col.child(
                                                div()
                                                    .text_size(chrome.text(TYPE_CAPTION))
                                                    .text_color(chrome.palette.text_muted)
                                                    .child(trailing),
                                            )
                                        }),
                                ),
                        )
                        .when(!hit.content.is_empty(), |card| {
                            card.child(
                                div()
                                    .pl(px(40.))
                                    .text_size(chrome.text(TYPE_BODY))
                                    .line_height(relative(1.6))
                                    .text_color(chrome.palette.text_muted)
                                    .whitespace_normal()
                                    .flex()
                                    .flex_wrap()
                                    .children(self.marked_excerpt(&hit.content, &hits.query_terms, chrome)),
                            )
                        })
                        .child(
                            div().pl(px(40.)).child(
                                action_button(format!("paper-hit-details-{index}"), self.t("paper.search.details"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                                    let id = detail_id.clone();
                                    this.search_detail = if this.search_detail.as_deref() == Some(id.as_str()) { None } else { Some(id) };
                                    cx.notify();
                                })),
                            ),
                        )
                        .when(open, |card| {
                            card.child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.search.details")))
                                .child(
                                    div()
                                        .whitespace_normal()
                                        .flex()
                                        .flex_wrap()
                                        .children(self.marked_excerpt(&hit.content, &hits.query_terms, chrome)),
                                )
                                .when(show_url, |card| card.child(link))
                                .when(show_digest, |card| {
                                    card.child(list_row(("paper-hit-digest", index), self.t("paper.source.digest"), Some(SharedString::from(digest.clone())), None, false, None, chrome))
                                })
                        })
                }))
            })
            .child(
                div()
                    .px(chrome.geo(SPACE_4))
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .whitespace_normal()
                    .child(self.t("paper.search.scope")),
            )
            .into_any_element()
    }

    pub(super) fn reading_with_hits(&self, reading: &super::OpenPaper, beside: bool, search_beside: bool, cx: &mut Context<Self>) -> AnyElement {
        // `beside` is the ≥760 reading split (notes and records). `search_beside` is the ≥640
        // search-preview split. Notes and records stay with the reader until 760.
        let reader = self.reading_body(reading, beside, cx);
        let records = self.records_open.then(|| self.reading_records(reading.id.as_str(), beside, cx));
        let hits = (self.hit_preview && self.hits.is_some()).then(|| {
            div()
                .id("paper-search-preview")
                .flex()
                .flex_col()
                .min_h_0()
                .min_w_0()
                .overflow_hidden()
                .when(search_beside, |el| {
                    el.w(px(self.split.search_preview))
                        .min_w(px(super::layout_split::SEARCH_PREVIEW_MIN))
                        .flex_shrink_0()
                        .h_full()
                })
                .when(!search_beside, |el| el.flex_shrink_0().max_h(px(320.)))
                .child(self.search_bar(cx))
                .child(self.hit_list(cx))
        });
        if hits.is_none() && records.is_none() {
            return reader;
        }
        let Some(hits) = hits else {
            return div()
                .id("paper-hit-preview")
                .flex()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .when(beside, |el| el.flex_row())
                .when(!beside, |el| el.flex_col())
                .child(reader)
                .when(beside && records.is_some(), |el| el.child(self.split_handle(super::layout_split::PaperResizeSplit::ResearchRecords, cx)))
                .when_some(records, |el, records| el.child(records))
                .into_any_element();
        };
        // Search pairs with the reader group at ≥640. Records stay inside that group and
        // sit beside the reader only at ≥760, so the reader keeps the width left after the hit column.
        let read = match records {
            Some(records) => div()
                .flex()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .when(beside, |el| el.flex_row())
                .when(!beside, |el| el.flex_col())
                .child(reader)
                .when(beside, |el| el.child(self.split_handle(super::layout_split::PaperResizeSplit::ResearchRecords, cx)))
                .child(records)
                .into_any_element(),
            None => reader,
        };
        div()
            .id("paper-hit-preview")
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .when(search_beside, |el| el.flex_row())
            .when(!search_beside, |el| el.flex_col())
            .child(hits)
            .when(search_beside, |el| el.child(self.split_handle(super::layout_split::PaperResizeSplit::SearchPreview, cx)))
            .child(read)
            .into_any_element()
    }
}
