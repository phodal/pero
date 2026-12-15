//! Literature search hit cards on Discover and Add papers Find.
use super::super::model::{
    add_failure, author_line, grouped_count, hit_links, import_card_links, open_link, publication_day, saved_hit, source_name,
    HitLinkKind, LiteratureHit, PaperLink, SourceName,
};
use super::PaperWorkspace;
use gpui_kit::{component::{Disableable, Icon}, prelude::*, *};
use pero_theme::{
    ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_BODY, TYPE_CAPTION, action_button, feedback, list_row,
};

impl PaperWorkspace {
    pub(super) fn literature_hit(&self, index: usize, hit: &LiteratureHit, card: bool, cx: &mut Context<Self>) -> AnyElement {
        if card {
            return self.import_literature_hit(index, hit, cx);
        }
        self.discover_literature_hit(index, hit, cx)
    }

    fn discover_literature_hit(&self, index: usize, hit: &LiteratureHit, cx: &mut Context<Self>) -> AnyElement {
        let key = format!("{}:{}", hit.source, hit.id);
        let source = hit.source.clone();
        let id = hit.id.clone();
        let saved = saved_hit(&self.library.papers, hit);
        let open = self.literature_details.as_deref() == Some(key.as_str());
        let source_label = match source_name(&hit.source) {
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
        let content = self.t(if hit.full_text { "paper.content.full_text" } else { "paper.content.abstract" });
        let authors = author_line(&hit.authors, self.t("paper.authors.et_al"));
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
        let links = hit_links(hit);
        let detail_key = key.clone();
        let title_key = key.clone();
        let show_more = !links.is_empty() || !hit.alternatives.is_empty() || !hit.abstract_text.is_empty();
        let details = open.then(|| self.literature_details_body(index, hit, false, cx));
        let add_icon = if saved.is_some() {
            pero_chat_ui::assets::UiIcon::Check
        } else {
            pero_chat_ui::assets::UiIcon::Plus
        };
        let chrome = Chrome::from_app(cx);
        let clamp = chrome.text(TYPE_BODY) * 1.5 * 3.;
        div()
            .id(("paper-found", index))
            .flex()
            .items_start()
            .gap(chrome.geo(SPACE_16))
            .px(chrome.geo(SPACE_12))
            .py(chrome.geo(SPACE_16))
            .border_b(px(0.5))
            .border_color(chrome.palette.border)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(chrome.geo(SPACE_8))
                            .text_size(chrome.text(TYPE_CAPTION))
                            .text_color(chrome.palette.text_muted)
                            .child(
                                div()
                                    .text_color(chrome.palette.accent_text)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(source_label),
                            )
                            .when(!day.is_empty(), |row| row.child(div().child(day)))
                            .child(div().child(content)),
                    )
                    .child(if show_more {
                        action_button(
                            ("paper-found-title", index),
                            hit.title.clone(),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.literature_details =
                                (this.literature_details.as_deref() != Some(title_key.as_str())).then(|| title_key.clone());
                            cx.notify();
                        }))
                        .into_any_element()
                    } else {
                        div()
                            .whitespace_normal()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(chrome.text(TYPE_BODY))
                            .child(hit.title.clone())
                            .into_any_element()
                    })
                    .when(!authors.is_empty(), |row| {
                        row.child(
                            div()
                                .text_size(chrome.text(TYPE_CAPTION))
                                .text_color(chrome.palette.text_muted)
                                .whitespace_normal()
                                .child(authors),
                        )
                    })
                    .when(!hit.abstract_text.is_empty() && !open, |row| {
                        row.child(
                            div()
                                .max_h(clamp)
                                .overflow_hidden()
                                .whitespace_normal()
                                .text_size(chrome.text(TYPE_BODY))
                                .text_color(chrome.palette.text_muted)
                                .child(hit.abstract_text.clone()),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .gap(chrome.geo(SPACE_8))
                            .when_some(citations, |row, citations| {
                                row.child(
                                    div()
                                        .text_size(chrome.text(TYPE_CAPTION))
                                        .text_color(chrome.palette.text_muted)
                                        .child(citations),
                                )
                            })
                            .when_some(votes, |row, votes| {
                                row.child(
                                    div()
                                        .text_size(chrome.text(TYPE_CAPTION))
                                        .text_color(chrome.palette.text_muted)
                                        .child(votes),
                                )
                            })
                            .when_some(stars, |row, stars| {
                                row.child(
                                    div()
                                        .text_size(chrome.text(TYPE_CAPTION))
                                        .text_color(chrome.palette.text_muted)
                                        .child(stars),
                                )
                            })
                            .when(show_more, |row| {
                                row.child(
                                    action_button(
                                        ("paper-found-details", index),
                                        self.t("paper.literature.details"),
                                        if open { ActionKind::Primary } else { ActionKind::Ghost },
                                        chrome,
                                        cx,
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.literature_details = (this.literature_details.as_deref() != Some(detail_key.as_str()))
                                            .then(|| detail_key.clone());
                                        cx.notify();
                                    })),
                                )
                            }),
                    )
                    .when_some(details, |row, details| row.child(details))
                    .when_some(self.literature_thumbs.get(&hit.thumbnail_id).and_then(|bytes| bytes.clone()), |row, bytes| {
                        row.child(
                            img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes)))
                                .id(("paper-found-thumb", index))
                                .max_w(px(240.))
                                .max_h(px(135.))
                                .object_fit(gpui_kit::ObjectFit::Contain),
                        )
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .min_w(px(104.))
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        action_button(
                            ("paper-found-add", index),
                            label,
                            if saved.is_some() { ActionKind::Ghost } else { ActionKind::Primary },
                            chrome,
                            cx,
                        )
                        .icon(Icon::default().path(add_icon.path()))
                        .disabled(saved.is_none() && self.adding.is_some())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            if let Some(paper_id) = saved.clone() {
                                this.open_saved_paper(paper_id, cx);
                            } else {
                                this.add_found(source.clone(), id.clone(), cx);
                            }
                        })),
                    )
                    .when_some(failed, |row, message| {
                        row.child(feedback(("paper-found-add-error", index), message, "", pero_theme::FeedbackKind::Error, chrome))
                    }),
            )
            .into_any_element()
    }

    fn import_literature_hit(&self, index: usize, hit: &LiteratureHit, cx: &mut Context<Self>) -> AnyElement {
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
            if !meta.is_empty() {
                meta.push_str(" · ");
            }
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
        let preview = hit.abstract_text.clone();
        let card_links = import_card_links(hit);
        let detail_key = key.clone();
        let show_more = !hit.alternatives.is_empty();
        let more = format!("{} ({})", self.t("paper.literature.other_sources"), hit.alternatives.len());
        let details = open.then(|| self.literature_details_body(index, hit, true, cx));
        let card_buttons = if card_links.is_empty() {
            Vec::new()
        } else {
            self.found_link_buttons(index, hit, card_links, true, cx)
        };
        let chrome = Chrome::from_app(cx);
        div()
            .child(list_row(
                ("paper-found", index),
                hit.title.clone(),
                Some(SharedString::from(trailing)),
                None,
                false,
                Some(
                    action_button(
                        ("paper-found-add", index),
                        label,
                        if saved.is_some() { ActionKind::Ghost } else { ActionKind::Primary },
                        chrome,
                        cx,
                    )
                    .disabled(saved.is_none() && self.adding.is_some())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if let Some(paper_id) = saved.clone() {
                            this.open_saved_paper(paper_id, cx);
                        } else {
                            this.add_found(source.clone(), id.clone(), cx);
                        }
                    }))
                    .into_any_element(),
                ),
                chrome,
            ))
            .child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(meta))
            .when_some(citations, |row, citations| {
                row.child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(citations))
            })
            .when_some(votes, |row, votes| {
                row.child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(votes))
            })
            .when_some(stars, |row, stars| {
                row.child(div().px(chrome.geo(SPACE_12)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(stars))
            })
            .when(!preview.is_empty(), |row| {
                row.child(div().px(chrome.geo(SPACE_12)).pb(chrome.geo(SPACE_8)).whitespace_normal().text_color(chrome.palette.text_muted).child(preview))
            })
            .when_some(failed, |row, message| {
                row.child(feedback(("paper-found-add-error", index), message, "", pero_theme::FeedbackKind::Error, chrome))
            })
            .when(!hit.doi.is_empty(), |row| {
                row.child(
                    div()
                        .px(chrome.geo(SPACE_12))
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .child(format!("{}: {}", self.t("paper.literature.doi"), hit.doi)),
                )
            })
            .when(!card_buttons.is_empty(), |row| {
                row.child(div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).px(chrome.geo(SPACE_12)).children(card_buttons))
            })
            .when(show_more, |row| {
                row.child(
                    action_button(("paper-found-details", index), more, if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.literature_details = (this.literature_details.as_deref() != Some(detail_key.as_str())).then(|| detail_key.clone());
                            cx.notify();
                        }),
                    ),
                )
            })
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

    fn found_link_buttons(&self, index: usize, hit: &LiteratureHit, links: Vec<(HitLinkKind, String)>, paper_page: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chrome = Chrome::from_app(cx);
        links
            .into_iter()
            .enumerate()
            .map(|(slot, (kind, url))| {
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
                action_button(("paper-found-link", index * 16 + slot), label, ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() })))
                    .into_any_element()
            })
            .collect()
    }

    fn literature_details_body(&self, index: usize, hit: &LiteratureHit, card: bool, cx: &mut Context<Self>) -> AnyElement {
        let link_buttons = if card {
            Vec::new()
        } else {
            self.found_link_buttons(index, hit, hit_links(hit), false, cx)
        };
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
                action_button(("paper-found-alt", index * 16 + slot), label, ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: url.clone() })))
                    .into_any_element()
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
            .when(!card && !hit.abstract_text.is_empty(), |el| {
                el.child(
                    div()
                        .whitespace_normal()
                        .text_size(chrome.text(TYPE_BODY))
                        .child(hit.abstract_text.clone()),
                )
            })
            .when(!link_buttons.is_empty(), |el| el.child(div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).children(link_buttons)))
            .when(!alt_rows.is_empty(), |el| el.child(div().flex().flex_col().gap(chrome.geo(SPACE_8)).children(alt_rows)))
            .into_any_element()
    }
}
