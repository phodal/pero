//! Saved library rows: title and authors, source, and reading status.
use super::super::model::{
    PaperRow, PaperSort, ShelfFilter, ShelfStatus, WorkspacePlace, WorkspaceTab, author_line,
    can_select, content_kind_key, kept_selection, shelf_count, shelf_counts, shown_workspace_place,
    status_key,
};
use super::PaperWorkspace;
use gpui_kit::{
    component::{
        menu::{DropdownMenu, PopupMenuItem},
        *,
    },
    prelude::*,
    *,
};
use pero_chat_ui::assets::UiIcon;
use pero_theme::{
    ActionKind, Chrome, SPACE_4, SPACE_8, SPACE_12, TYPE_CAPTION, action_button, empty_state_icon,
    ghost_icon_button, list_row, list_surface,
};

impl PaperWorkspace {
    pub(super) fn choose_place(&mut self, place: WorkspacePlace, cx: &mut Context<Self>) {
        match place {
            WorkspacePlace::Library => {
                self.filter = ShelfFilter::All;
                self.select_tab(WorkspaceTab::Library, cx);
            }
            WorkspacePlace::Reading => {
                self.filter = ShelfFilter::Status(ShelfStatus::Reading);
                self.select_tab(WorkspaceTab::Library, cx);
            }
            WorkspacePlace::ToRead => {
                self.filter = ShelfFilter::Status(ShelfStatus::ToRead);
                self.select_tab(WorkspaceTab::Library, cx);
            }
            WorkspacePlace::Discover => self.select_tab(WorkspaceTab::Discover, cx),
            WorkspacePlace::Results => self.select_tab(WorkspaceTab::Results, cx),
            WorkspacePlace::Programs => self.select_tab(WorkspaceTab::Programs, cx),
        }
    }

    pub(super) fn workspace_nav(&self, beside: bool, cx: &mut Context<Self>) -> AnyElement {
        let counts = shelf_counts(&self.library.papers, &self.shelf);
        let current = shown_workspace_place(self.tab, self.filter);
        let chrome = Chrome::from_app(cx);
        let destinations = [
            (
                WorkspacePlace::Library,
                "paper.library",
                shelf_count(ShelfFilter::All, counts),
            ),
            (WorkspacePlace::Discover, "paper.discover", None),
            (WorkspacePlace::Results, "paper.results", None),
            (WorkspacePlace::Programs, "paper.programs", None),
        ];
        let shelves = [
            (
                WorkspacePlace::Reading,
                "paper.status.reading",
                shelf_count(ShelfFilter::Status(ShelfStatus::Reading), counts),
            ),
            (
                WorkspacePlace::ToRead,
                "paper.status.to_read",
                shelf_count(ShelfFilter::Status(ShelfStatus::ToRead), counts),
            ),
        ];
        let destination_count = destinations.len();
        let open_bundle = self.bundle.as_ref().map(|open| open.id.clone());
        let bundles: Vec<(String, String)> = self
            .library
            .bundles
            .iter()
            .map(|bundle| (bundle.id.clone(), bundle.title.clone()))
            .collect();
        div()
            .id("paper-workspace-nav")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(chrome.geo(SPACE_4))
            .p(chrome.geo(SPACE_8))
            .when(beside, |el| {
                el.w(px(220.))
                    .h_full()
                    .border_r_1()
                    .border_color(chrome.palette.border)
            })
            .when(!beside, |el| {
                el.border_b_1().border_color(chrome.palette.border)
            })
            .children(
                destinations
                    .into_iter()
                    .enumerate()
                    .map(|(index, (place, key, count))| {
                        list_row(
                            ("paper-nav", index),
                            self.t(key),
                            None,
                            count.map(|count| count.to_string().into()),
                            current == Some(place) && open_bundle.is_none(),
                            None,
                            chrome,
                        )
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.choose_place(place, cx)))
                    }),
            )
            .child(
                div()
                    .mt(chrome.geo(SPACE_8))
                    .px(chrome.geo(SPACE_12))
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(self.t("paper.nav.papers")),
            )
            .children(
                shelves
                    .into_iter()
                    .enumerate()
                    .map(|(index, (place, key, count))| {
                        list_row(
                            ("paper-nav", destination_count + index),
                            self.t(key),
                            None,
                            count.map(|count| count.to_string().into()),
                            current == Some(place) && open_bundle.is_none(),
                            None,
                            chrome,
                        )
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.choose_place(place, cx)))
                    }),
            )
            .when(!bundles.is_empty(), |el| {
                el.child(
                    div()
                        .mt(chrome.geo(SPACE_8))
                        .px(chrome.geo(SPACE_12))
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .child(self.t("paper.nav.collections")),
                )
                .children(bundles.into_iter().enumerate().map(|(index, (id, title))| {
                    let selected = open_bundle.as_deref() == Some(id.as_str());
                    list_row(
                        ("paper-nav-bundle", index),
                        title,
                        None,
                        None,
                        selected,
                        None,
                        chrome,
                    )
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_bundle(id.clone(), cx)))
                }))
            })
            .into_any_element()
    }

    pub(super) fn paper_list(
        &self,
        rows: &[PaperRow<'_>],
        preview: Option<&str>,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rendered_rows = rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                self.library_row(
                    i,
                    row,
                    preview == Some(row.paper.id.as_str()),
                    compact,
                    i + 1 < rows.len(),
                    cx,
                )
            })
            .collect::<Vec<_>>();
        let search = self.library_search_control(cx);
        let chrome = Chrome::from_app(cx);
        let workspace = cx.entity().downgrade();
        let chosen = kept_selection(&self.selected, &self.library.papers);
        let counts = shelf_counts(&self.library.papers, &self.shelf);
        let shelf = [
            (ShelfFilter::All, "paper.filter.all"),
            (
                ShelfFilter::Status(ShelfStatus::Reading),
                "paper.status.reading",
            ),
            (
                ShelfFilter::Status(ShelfStatus::ToRead),
                "paper.status.to_read",
            ),
            (
                ShelfFilter::Status(ShelfStatus::Reviewed),
                "paper.status.reviewed",
            ),
        ]
        .map(|(filter, key)| {
            let label = self.t(key);
            (
                filter,
                shelf_count(filter, counts)
                    .map_or_else(|| label.to_string(), |n| format!("{label} ({n})")),
            )
        });
        let orders = [
            (PaperSort::Recent, self.t("paper.sort.recent").to_string()),
            (PaperSort::Title, self.t("paper.sort.title").to_string()),
        ];
        let order_label = orders
            .iter()
            .find(|(sort, _)| *sort == self.sort)
            .map(|(_, label)| label.clone())
            .unwrap_or_default();
        let current_filter = self.filter;
        let current_sort = self.sort;
        let sort_workspace = workspace.clone();
        let displayed_count = self
            .t("paper.home.count")
            .replace("{n}", &rows.len().to_string());
        let toolbar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .min_h(px(38.))
            .gap(px(10.))
            .mb(px(13.))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.t("paper.home.all")),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(chrome.palette.text_muted)
                    .child(displayed_count),
            )
            .child(div().flex_1())
            .child(search)
            .child(
                action_button("paper-order", order_label, ActionKind::Ghost, chrome, cx)
                    .h(px(35.))
                    .border_color(chrome.palette.border.opacity(0.75))
                    .icon(Icon::default().path(UiIcon::SortDescending.path()))
                    .dropdown_menu(move |menu, _, _| {
                        orders
                            .clone()
                            .into_iter()
                            .fold(menu, |menu, (sort, label)| {
                                let workspace = sort_workspace.clone();
                                menu.item(
                                    PopupMenuItem::new(label)
                                        .checked(sort == current_sort)
                                        .on_click(move |_, _, cx| {
                                            let _ = workspace.update(cx, |this, cx| {
                                                this.sort = sort;
                                                cx.notify();
                                            });
                                        }),
                                )
                            })
                    }),
            );
        let head = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(15.))
            .h(px(34.))
            .bg(chrome.palette.surface_muted.opacity(0.65))
            .border_b_1()
            .border_color(chrome.palette.border.opacity(0.52))
            .text_size(px(12.))
            .text_color(chrome.palette.text_muted)
            .child(div().flex_1().child(self.t("paper.home.title")))
            .when(!compact, |el| {
                el.child(div().w(px(82.)).child(self.t("paper.home.type")))
            })
            .child(
                div().w(px(112.)).flex_shrink_0().child(
                    action_button(
                        "paper-shelf",
                        self.t("paper.home.reading_status"),
                        ActionKind::Ghost,
                        chrome,
                        cx,
                    )
                    .h(px(30.))
                    .px_0()
                    .icon(Icon::default().path(UiIcon::ChevronDown.path()))
                    .dropdown_menu(move |menu, _, _| {
                        shelf
                            .clone()
                            .into_iter()
                            .fold(menu, |menu, (filter, label)| {
                                let workspace = workspace.clone();
                                menu.item(
                                    PopupMenuItem::new(label)
                                        .checked(filter == current_filter)
                                        .on_click(move |_, _, cx| {
                                            let _ = workspace.update(cx, |this, cx| {
                                                this.filter = filter;
                                                cx.notify();
                                            });
                                        }),
                                )
                            })
                    }),
                ),
            )
            .child(div().w(px(32.)).flex_shrink_0());
        div()
            .id("paper-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .pb(px(16.))
            .child(toolbar)
            .when(!chosen.is_empty(), |el| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .pb(px(8.))
                        .child(format!(
                            "{} {}",
                            self.t("paper.library.selected"),
                            chosen.len()
                        ))
                        .child(
                            action_button(
                                "paper-selection-clear",
                                self.t("paper.library.clear"),
                                ActionKind::Ghost,
                                chrome,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.clear_selection(cx))),
                        )
                        .when(chosen.len() >= 2, |el| {
                            el.child(
                                action_button(
                                    "paper-compare-open",
                                    self.t("paper.compare.title"),
                                    ActionKind::Ghost,
                                    chrome,
                                    cx,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.comparing = true;
                                        cx.notify();
                                    },
                                )),
                            )
                        }),
                )
            })
            .child(
                list_surface(chrome)
                    .child(head)
                    .when(rows.is_empty(), |el| {
                        el.child(empty_state_icon(
                            "icons/search.svg",
                            self.t("paper.empty_filter"),
                            None,
                            chrome,
                        ))
                    })
                    .children(rendered_rows),
            )
            .into_any_element()
    }

    fn library_row(
        &self,
        index: usize,
        row: &PaperRow<'_>,
        current: bool,
        compact: bool,
        divider: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let id = row.paper.id.clone();
        let click_id = id.clone();
        let open_id = id.clone();
        let status_id = id.clone();
        let compare_id = id.clone();
        let compared = self.selected.iter().any(|item| item == &id);
        let compare_available = can_select(&self.selected, &id);
        let workspace = cx.entity().downgrade();
        let authors = author_line(&row.paper.authors, self.t("paper.authors.et_al"));
        let is_pdf = row.paper.has_cached_pdf
            || row.paper.source == "local-pdf"
            || row.paper.pdf_url.is_some();
        let kind = if is_pdf {
            "PDF"
        } else if row.paper.url.starts_with("https://") {
            self.t("paper.home.link")
        } else {
            self.t(content_kind_key(
                row.paper.resource_kind.as_deref(),
                &row.paper.content_kind,
            ))
        };
        let compare = self.t("paper.compare.select");
        let open = self.t("paper.home.open");
        div()
            .id(("paper-row", index))
            .flex()
            .items_center()
            .gap(px(12.))
            .min_h(px(62.))
            .px(px(15.))
            .py(px(6.))
            .when(divider, |el| {
                el.border_b_1()
                    .border_color(chrome.palette.border.opacity(0.48))
            })
            .when(current, |el| el.bg(chrome.navigation_selected()))
            .when(!current, |el| {
                let wash = chrome.palette.surface_hover;
                el.hover(move |el| el.bg(wash))
            })
            .cursor_pointer()
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if event.click_count() > 1 {
                    this.open_saved_paper(click_id.clone(), cx);
                } else {
                    this.preview = Some(click_id.clone());
                    cx.notify();
                }
            }))
            .child(
                div()
                    .w(px(31.))
                    .h(px(35.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .bg(if is_pdf {
                        chrome.palette.accent_soft
                    } else {
                        chrome.palette.surface_muted
                    })
                    .child(
                        Icon::default()
                            .path(if is_pdf {
                                UiIcon::File.path()
                            } else {
                                UiIcon::ExternalLink.path()
                            })
                            .size(px(17.))
                            .text_color(chrome.palette.accent_text),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_ellipsis()
                            .child(row.paper.title.clone()),
                    )
                    .when(!authors.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(12.))
                                .text_color(chrome.palette.text_muted)
                                .text_ellipsis()
                                .child(authors),
                        )
                    }),
            )
            .when(!compact, |el| {
                el.child(
                    div()
                        .w(px(82.))
                        .flex_shrink_0()
                        .text_size(px(13.))
                        .text_color(chrome.palette.text_muted)
                        .child(kind),
                )
            })
            .child(
                div().w(px(112.)).flex_shrink_0().child(
                    action_button(
                        ("paper-status", index),
                        self.t(status_key(row.status)),
                        ActionKind::Ghost,
                        chrome,
                        cx,
                    )
                    .px_0()
                    .text_size(px(13.))
                    .icon(
                        Icon::default()
                            .path(if row.status == ShelfStatus::Reading {
                                UiIcon::CircleFilled.path()
                            } else {
                                UiIcon::Clock.path()
                            })
                            .size(px(10.)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.cycle_preview(&status_id, cx);
                    })),
                ),
            )
            .child(
                div().w(px(32.)).flex_shrink_0().child(
                    ghost_icon_button(("paper-row-more", index), chrome, cx)
                        .icon(Icon::default().path(UiIcon::Dots.path()).size(px(17.)))
                        .accessibility_label(self.t("settings.more_actions"))
                        .dropdown_menu(move |menu, _, _| {
                            let workspace_compare = workspace.clone();
                            let workspace_open = workspace.clone();
                            let open_id = open_id.clone();
                            let compare_id = compare_id.clone();
                            menu.item(PopupMenuItem::new(open).on_click(move |_, _, cx| {
                                let _ = workspace_open.update(cx, |this, cx| {
                                    this.open_saved_paper(open_id.clone(), cx)
                                });
                            }))
                            .item(
                                PopupMenuItem::new(compare)
                                    .checked(compared)
                                    .disabled(!compare_available && !compared)
                                    .on_click(move |_, _, cx| {
                                        let _ = workspace_compare.update(cx, |this, cx| {
                                            this.toggle_compare(compare_id.clone(), cx)
                                        });
                                    }),
                            )
                        }),
                ),
            )
            .into_any_element()
    }
}
