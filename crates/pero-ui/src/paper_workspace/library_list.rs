//! Saved library rows: authors, reading status, and comparison selection.
use super::super::model::{author_line, can_select, kept_selection, status_key, PaperRow, WorkspaceTab};
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, action_button, empty_state, list_row, list_surface};

impl PaperWorkspace {
    pub(super) fn paper_list(&self, rows: &[PaperRow<'_>], preview: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let chosen = kept_selection(&self.selected, &self.library.papers);
        let find_more = action_button("paper-find-more", self.t("paper.library.find"), ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(|this, _, _, cx| this.select_tab(WorkspaceTab::Discover, cx)));
        div()
            .id("paper-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_16))
            .gap(chrome.geo(SPACE_8))
            .when(self.library.papers.is_empty(), |el| el.child(empty_state(self.t("paper.empty"), None, chrome)))
            .when(!self.library.papers.is_empty() && rows.is_empty(), |el| el.child(empty_state(self.t("paper.empty_filter"), None, chrome)))
            .when(!rows.is_empty(), |el| {
                el.child(list_surface(chrome).children(rows.iter().enumerate().map(|(index, row)| {
                    let id = row.paper.id.clone();
                    let open_id = id.clone();
                    let status_id = id.clone();
                    let compare_id = id.clone();
                    let compared = self.selected.iter().any(|item| item == &row.paper.id);
                    let authors = author_line(&row.paper.authors, self.t("paper.authors.et_al"));
                    div()
                        .child(
                            list_row(
                                ("paper-row", index),
                                row.paper.title.clone(),
                                Some(self.source_label(&row.paper.source).into()),
                                None,
                                preview == Some(row.paper.id.as_str()),
                                Some(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(chrome.geo(SPACE_8))
                                        .child(
                                            action_button(
                                                ("paper-compare", index),
                                                self.t(if compared { "paper.compare.remove" } else { "paper.compare.select" }),
                                                ActionKind::Ghost,
                                                chrome,
                                                cx,
                                            )
                                            .disabled(!can_select(&self.selected, &row.paper.id))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.toggle_compare(compare_id.clone(), cx);
                                            })),
                                        )
                                        .child(
                                            action_button(("paper-status", index), self.t(status_key(row.status)), ActionKind::Ghost, chrome, cx)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.cycle_preview(&status_id, cx);
                                                })),
                                        )
                                        .into_any_element(),
                                ),
                                chrome,
                            )
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                this.preview = Some(id.clone());
                                if event.click_count() > 1 {
                                    this.open_saved_paper(open_id.clone(), cx);
                                } else {
                                    cx.notify();
                                }
                            })),
                        )
                        .when(!authors.is_empty(), |card| {
                            card.child(
                                div()
                                    .px(chrome.geo(SPACE_12))
                                    .pb(chrome.geo(SPACE_8))
                                    .text_size(chrome.text(TYPE_CAPTION))
                                    .text_color(chrome.palette.text_muted)
                                    .text_ellipsis()
                                    .child(authors),
                            )
                        })
                })))
            })
            .when(!chosen.is_empty(), |el| {
                let count = chosen.len().to_string();
                el.child(list_row(
                    "paper-selection",
                    self.t("paper.library.selected"),
                    Some(SharedString::from(count)),
                    None,
                    false,
                    Some(
                        action_button("paper-selection-clear", self.t("paper.library.clear"), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(|this, _, _, cx| this.clear_selection(cx)))
                            .into_any_element(),
                    ),
                    chrome,
                ))
            })
            .child(find_more)
            .into_any_element()
    }
}
