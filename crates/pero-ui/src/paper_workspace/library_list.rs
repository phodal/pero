//! Saved library rows: title and authors, source, and reading status.
use super::super::model::{author_line, can_select, kept_selection, shelf_count, shelf_counts, shown_workspace_place, status_key, PaperRow, PaperSort, ShelfFilter, ShelfStatus, WorkspacePlace, WorkspaceTab};
use super::PaperWorkspace;
use gpui_kit::{component::{checkbox::Checkbox, menu::{DropdownMenu, PopupMenuItem}, Disableable, *}, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_4, SPACE_8, SPACE_12, SPACE_16, TYPE_BODY, TYPE_CAPTION, action_button, empty_state_icon, list_row};

/// Status label plus its icon. 88px clips "Reviewed" / "To read" once the icon is included.
const STATUS_COLUMN: f32 = 144.;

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
            (WorkspacePlace::Library, "paper.library", shelf_count(ShelfFilter::All, counts)),
            (WorkspacePlace::Discover, "paper.discover", None),
            (WorkspacePlace::Results, "paper.results", None),
            (WorkspacePlace::Programs, "paper.programs", None),
        ];
        let shelves = [
            (WorkspacePlace::Reading, "paper.status.reading", shelf_count(ShelfFilter::Status(ShelfStatus::Reading), counts)),
            (WorkspacePlace::ToRead, "paper.status.to_read", shelf_count(ShelfFilter::Status(ShelfStatus::ToRead), counts)),
        ];
        let destination_count = destinations.len();
        let open_bundle = self.bundle.as_ref().map(|open| open.id.clone());
        let bundles: Vec<(String, String)> = self.library.bundles.iter().map(|bundle| (bundle.id.clone(), bundle.title.clone())).collect();
        div()
            .id("paper-workspace-nav")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(chrome.geo(SPACE_4))
            .p(chrome.geo(SPACE_8))
            .when(beside, |el| el.w(px(220.)).h_full().border_r_1().border_color(chrome.palette.border))
            .when(!beside, |el| el.border_b_1().border_color(chrome.palette.border))
            .children(destinations.into_iter().enumerate().map(|(index, (place, key, count))| {
                list_row(("paper-nav", index), self.t(key), None, count.map(|count| count.to_string().into()), current == Some(place) && open_bundle.is_none(), None, chrome)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_place(place, cx)))
            }))
            .child(
                div()
                    .mt(chrome.geo(SPACE_8))
                    .px(chrome.geo(SPACE_12))
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(self.t("paper.nav.papers")),
            )
            .children(shelves.into_iter().enumerate().map(|(index, (place, key, count))| {
                list_row(("paper-nav", destination_count + index), self.t(key), None, count.map(|count| count.to_string().into()), current == Some(place) && open_bundle.is_none(), None, chrome)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_place(place, cx)))
            }))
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
                    list_row(("paper-nav-bundle", index), title, None, None, selected, None, chrome)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.open_bundle(id.clone(), cx)))
                }))
            })
            .into_any_element()
    }

    pub(super) fn paper_list(&self, rows: &[PaperRow<'_>], preview: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        let chosen = kept_selection(&self.selected, &self.library.papers);
        let workspace = cx.entity().downgrade();
        let counts = shelf_counts(&self.library.papers, &self.shelf);
        let shelf = [
            (ShelfFilter::All, "paper.filter.all"),
            (ShelfFilter::Status(ShelfStatus::Reading), "paper.status.reading"),
            (ShelfFilter::Status(ShelfStatus::ToRead), "paper.status.to_read"),
            (ShelfFilter::Status(ShelfStatus::Reviewed), "paper.status.reviewed"),
        ].map(|(filter, key)| {
            let label = self.t(key);
            let label = match shelf_count(filter, counts) {
                Some(count) => format!("{label} ({count})"),
                None => label.to_string(),
            };
            (filter, label)
        });
        let orders = [
            (PaperSort::Recent, self.t("paper.sort.recent").to_string()),
            (PaperSort::Title, self.t("paper.sort.title").to_string()),
        ];
        let shelf_label = shelf.iter().find(|(filter, _)| *filter == self.filter).map(|(_, label)| label.clone()).unwrap_or_default();
        let order_label = orders.iter().find(|(sort, _)| *sort == self.sort).map(|(_, label)| label.clone()).unwrap_or_default();
        let current_filter = self.filter;
        let current_sort = self.sort;
        let shelf_workspace = workspace.clone();
        let shelf_choices = shelf.clone();
        let order_choices = orders.clone();
        let listed: Vec<_> = rows.iter().enumerate().map(|(index, row)| self.library_row(index, row, preview, cx)).collect();
        let empty_library = self.t("paper.empty").to_string();
        let empty_copy = self.t("paper.empty_copy").to_string();
        let empty_filter = self.t("paper.empty_filter").to_string();
        let selected_label = self.t("paper.library.selected").to_string();
        let clear_label = self.t("paper.library.clear").to_string();
        let has_papers = !self.library.papers.is_empty();
        let chrome = Chrome::from_app(cx);
        let find_more = action_button("paper-find-more", self.t("paper.library.find"), ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(|this, _, _, cx| this.select_tab(WorkspaceTab::Discover, cx)));
        let empty_add = action_button("paper-empty-add", self.t("paper.import.heading"), ActionKind::Primary, chrome, cx)
            .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::Plus.path()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.enter_import(cx);
                this.import_mode = super::import::ImportMode::Find;
                this.tab = WorkspaceTab::Library;
                this.import_error = None;
                cx.notify();
            }));
        let toolbar = div()
            .flex()
            .items_center()
            .gap(chrome.geo(SPACE_12))
            .child(action_button("paper-shelf", shelf_label, ActionKind::Ghost, chrome, cx).dropdown_menu(move |menu, _, _| {
                shelf_choices.clone().into_iter().fold(menu, |menu, (filter, label)| {
                    let workspace = shelf_workspace.clone();
                    menu.item(PopupMenuItem::new(label).checked(filter == current_filter).on_click(move |_, _, cx| {
                        let _ = workspace.update(cx, |this, cx| { this.filter = filter; cx.notify(); });
                    }))
                })
            }))
            .child(div().flex_1())
            .child(action_button("paper-order", order_label, ActionKind::Ghost, chrome, cx).dropdown_menu(move |menu, _, _| {
                order_choices.clone().into_iter().fold(menu, |menu, (sort, label)| {
                    let workspace = workspace.clone();
                    menu.item(PopupMenuItem::new(label).checked(sort == current_sort).on_click(move |_, _, cx| {
                        let _ = workspace.update(cx, |this, cx| { this.sort = sort; cx.notify(); });
                    }))
                })
            }));
        let head = self.library_head(chrome);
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
            .when(!has_papers, |el| {
                el.child(empty_state_icon(
                    "icons/file.svg",
                    empty_library,
                    Some(SharedString::from(empty_copy)),
                    chrome,
                ))
                .child(empty_add)
            })
            .when(has_papers, |el| {
                el.child(toolbar)
                    .child(head)
                    .when(listed.is_empty(), |table| {
                        table.child(empty_state_icon("icons/search.svg", empty_filter, None, chrome))
                    })
                    .children(listed)
            })
            .when(!chosen.is_empty(), |el| {
                let count = chosen.len().to_string();
                el.child(list_row(
                    "paper-selection",
                    selected_label,
                    Some(SharedString::from(count)),
                    None,
                    false,
                    Some(
                        action_button("paper-selection-clear", clear_label, ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(|this, _, _, cx| this.clear_selection(cx)))
                            .into_any_element(),
                    ),
                    chrome,
                ))
            })
            .when(has_papers, |el| el.child(find_more))
            .into_any_element()
    }

    fn library_head(&self, chrome: Chrome) -> AnyElement {
        let muted = chrome.palette.text_muted;
        div()
            .flex()
            .items_center()
            .gap(chrome.geo(SPACE_12))
            .px(chrome.geo(SPACE_8))
            .text_size(chrome.text(TYPE_CAPTION))
            .text_color(muted)
            .child(div().w(px(28.)))
            .child(div().flex_1().child(self.t("paper.library.column")))
            .child(div().w(px(120.)).child(self.t("paper.library.source")))
            .child(div().w(px(STATUS_COLUMN)).flex_shrink_0().child(self.t("paper.library.status")))
            .into_any_element()
    }

    fn library_row(&self, index: usize, row: &PaperRow<'_>, preview: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let id = row.paper.id.clone();
        let open_id = id.clone();
        let status_id = id.clone();
        let compare_id = id.clone();
        let current = preview == Some(row.paper.id.as_str());
        let compared = self.selected.iter().any(|item| item == &row.paper.id);
        let authors = author_line(&row.paper.authors, self.t("paper.authors.et_al"));
        let source = self.source_label(&row.paper.source);
        div()
            .id(("paper-row", index))
            .flex()
            .items_center()
            .gap(chrome.geo(SPACE_12))
            .min_h(px(60.))
            .px(chrome.geo(SPACE_8))
            .border_b_1()
            .border_color(chrome.palette.border)
            .rounded(px(5.))
            .when(current, |row| row.bg(chrome.navigation_selected()))
            .when(!current, |row| {
                let hover_fill = chrome.palette.surface_hover;
                row.hover(move |row| row.bg(hover_fill))
            })
            .cursor_pointer()
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.preview = Some(id.clone());
                if event.click_count() > 1 { this.open_saved_paper(open_id.clone(), cx); } else { cx.notify(); }
            }))
            .child(
                div().on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation())).child(
                    Checkbox::new(("paper-compare", index))
                        .checked(compared)
                        .disabled(!can_select(&self.selected, &row.paper.id))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_compare(compare_id.clone(), cx);
                        })),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).font_weight(FontWeight::MEDIUM).child(row.paper.title.clone()))
                    .when(!authors.is_empty(), |cell| cell.child(div().mt(px(4.)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).whitespace_normal().child(authors))),
            )
            .child(div().w(px(120.)).text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).whitespace_normal().child(source))
            .child(
                div().w(px(STATUS_COLUMN)).flex_shrink_0().child({
                    let icon = match row.status {
                        ShelfStatus::ToRead => pero_chat_ui::assets::UiIcon::Clock,
                        ShelfStatus::Reading => pero_chat_ui::assets::UiIcon::BookOpenText,
                        ShelfStatus::Reviewed => pero_chat_ui::assets::UiIcon::Check,
                    };
                    action_button(("paper-status", index), self.t(status_key(row.status)), ActionKind::Ghost, chrome, cx)
                        .icon(Icon::default().path(icon.path()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.cycle_preview(&status_id, cx);
                        }))
                }),
            )
            .into_any_element()
    }
}
