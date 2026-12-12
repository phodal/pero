//! Saved-text reading: source, limitation, and the stored snapshot.
use super::super::model::{content_kind_key, needs_full_text, open_link, shown_authors, PaperLink};
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, TYPE_BODY, TYPE_CAPTION, TYPE_HEADING, action_button, list_row};

impl PaperWorkspace {
    pub(super) fn saved_text_facts(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(paper) = self.reading.as_ref().and_then(|reading| reading.record.clone()) else {
            return div().into_any_element();
        };
        let expanded = self.reading.as_ref().is_some_and(|reading| reading.authors_open);
        let chrome = Chrome::from_app(cx);
        let authors = shown_authors(&paper.authors, expanded);
        let author_toggle = if paper.authors.len() > 2 {
            Some(
                action_button("paper-authors", self.t(if expanded { "paper.authors.fewer" } else { "paper.authors.more" }), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(reading) = this.reading.as_mut() {
                            reading.authors_open = !reading.authors_open;
                        }
                        cx.notify();
                    }))
                    .into_any_element(),
            )
        } else {
            None
        };
        let source = paper.source.clone();
        let source_id = paper.source_id.clone();
        let fetch = if needs_full_text(&paper) {
            Some(
                action_button("paper-read-full", self.t(if self.fetching_full { "paper.fetching_full" } else { "paper.fetch_full" }), ActionKind::Ghost, chrome, cx)
                    .disabled(self.fetching_full)
                    .on_click(cx.listener(move |this, _, _, cx| this.fetch_full_text(source.clone(), source_id.clone(), cx)))
                    .into_any_element(),
            )
        } else {
            None
        };
        let url = paper.url.clone();
        let show_url = paper.source != "local-pdf" && open_link(&url);
        let link = list_row("paper-read-url", self.t("paper.source.url"), Some(SharedString::from(url.clone())), None, false, None, chrome);
        let opened = url.clone();
        let link = if show_url {
            link.cursor_pointer()
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaperLink { url: opened.clone() })))
                .into_any_element()
        } else {
            link.into_any_element()
        };
        let raw_button = paper.content.as_ref().filter(|content| !content.trim().is_empty()).map(|_| {
            action_button("paper-read-raw", self.t("paper.read.raw"), ActionKind::Ghost, chrome, cx)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(reading) = this.reading.as_mut() {
                        reading.raw_text = !reading.raw_text;
                    }
                    cx.notify();
                }))
                .into_any_element()
        });
        let added = self.added_label(&paper.fetched_at);
        let kind = self.t(content_kind_key(paper.resource_kind.as_deref(), &paper.content_kind)).to_string();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().whitespace_normal().text_size(chrome.text(TYPE_HEADING)).child(paper.title.clone()))
            .when(!authors.is_empty(), |row| row.child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).text_color(chrome.palette.text_muted).child(authors)))
            .when_some(author_toggle, |row, button| row.child(button))
            .when(!paper.limitation.is_empty(), |row| row.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(paper.limitation.clone())))
            .child(list_row("paper-read-source", self.source_label(&paper.source), Some(SharedString::from(kind)), None, false, None, chrome))
            .child(list_row("paper-read-version", self.t("paper.read.version"), Some(self.t("paper.read.saved").into()), None, false, None, chrome))
            .when(!added.is_empty(), |row| row.child(list_row("paper-read-added", added, None, None, false, None, chrome)))
            .when(!paper.fetched_at.is_empty(), |row| row.child(list_row("paper-read-frozen", self.t("paper.read.frozen"), Some(SharedString::from(paper.fetched_at.clone())), None, false, None, chrome)))
            .when(!paper.content_digest.is_empty(), |row| row.child(list_row("paper-read-digest", self.t("paper.source.digest"), Some(SharedString::from(paper.content_digest.clone())), None, false, None, chrome)))
            .when(show_url, |row| row.child(link))
            .when_some(fetch, |row, button| row.child(button))
            .when_some(raw_button, |row, button| row.child(button))
            .into_any_element()
    }

    pub(super) fn saved_body(&self, content: &str, cx: &mut Context<Self>) -> AnyElement {
        if self.reading.as_ref().and_then(|reading| reading.record.as_ref()).is_some_and(|paper| paper.resource_kind.is_some()) {
            let chrome = Chrome::from_app(cx);
            return super::prose(content, chrome).into_any_element();
        }
        let id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
        let section = self.reading.as_ref().and_then(|reading| reading.section).unwrap_or(usize::MAX);
        self.paper_markdown(SharedString::from(format!("paper-saved-{id}-{section}-{}", content.len())), content, cx)
    }

    pub(super) fn paper_markdown(&self, id: SharedString, content: &str, cx: &mut Context<Self>) -> AnyElement {
        let entity = cx.entity().downgrade();
        gpui_kit::component::text::TextView::markdown(id, content.to_string())
            .selectable(true)
            .plugin(pero_chat_ui::scientific_math::view::MathPlugin { block: false, actions: false })
            .plugin(pero_chat_ui::scientific_math::view::MathPlugin { block: true, actions: false })
            .on_link_click(move |url, _, _, cx| {
                let url = url.to_string();
                if open_link(&url) {
                    let _ = entity.update(cx, |_, cx| cx.emit(PaperLink { url }));
                }
            })
            .into_any_element()
    }

    pub(super) fn saved_raw_text(&self, content: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        if content.is_empty() || !self.reading.as_ref().is_some_and(|reading| reading.raw_text) {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .whitespace_normal()
                .text_size(chrome.text(TYPE_CAPTION))
                .text_color(chrome.palette.text_muted)
                .child(content.to_string())
                .into_any_element(),
        )
    }
}
