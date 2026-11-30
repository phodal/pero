//! Pane tab presentation. Ordering, preview and pin transitions belong to PaneTabSet.
use crate::{
    app::Workbench,
    workspace::{WorkspaceItem, WorkspaceRoute},
};
use gpui_kit::{
    component::{
        button::*,
        menu::{ContextMenuExt, DropdownMenu, PopupMenuItem},
        tooltip::Tooltip,
        *,
    },
    prelude::*,
    *,
};
use pero_contracts::{
    pane_tabs::{PaneItem, PaneItemKind, ViewId},
    workspace_panes::{PaneId, PaneLeaf},
};
#[cfg(target_family = "wasm")]
use pero_contracts::workspace_panes::PaneLayout;
use std::{cell::RefCell, collections::HashMap};

/// Window chrome owns the outer height and separator; split panes own theirs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TabBarPlacement {
    WindowChrome,
    Pane,
}

gpui_kit::actions!(
    pane_tabs,
    [
        NextPaneTabMru,
        PreviousPaneTabMru,
        ConfirmPaneTabSwitch,
        CancelPaneTabSwitch
    ]
);

#[derive(Default)]
pub(crate) struct PaneTabsUiState {
    strips: RefCell<HashMap<PaneId, PaneStrip>>,
    switcher: RefCell<Option<TabSwitcher>>,
}
impl PaneTabsUiState {
    pub(crate) fn switching(&self) -> bool {
        self.switcher.borrow().is_some()
    }
    /// Read-only geometry from the same scroll handles used by the visible strips.
    #[cfg(target_family = "wasm")]
    pub(crate) fn snapshot(&self, layout: &PaneLayout) -> serde_json::Value {
        let strips = self.strips.borrow();
        serde_json::json!(layout.leaves().iter().filter_map(|leaf| {
            let strip = strips.get(&leaf.id)?;
            let tabs = leaf.tabs.items().iter().enumerate().filter_map(|(index, item)| {
                let pinned = index < leaf.tabs.pinned_count();
                let scroll = if pinned { &strip.pinned } else { &strip.ordinary };
                let local = if pinned { index } else { index - leaf.tabs.pinned_count() };
                let bounds = scroll.bounds_for_item(local)?;
                let viewport = scroll.bounds();
                let left = f32::from(bounds.left() + scroll.offset().x);
                let right = f32::from(bounds.right() + scroll.offset().x);
                Some(serde_json::json!({"view":item.id,"index":index,"pinned":pinned,
                    "active":leaf.tabs.active_id()==Some(item.id),"preview":leaf.tabs.preview_id()==Some(item.id),
                    "left":left,"right":right,"top":f32::from(bounds.top()),"bottom":f32::from(bounds.bottom()),
                    "stripLeft":f32::from(viewport.left()),"stripRight":f32::from(viewport.right()),
                    "visible":right>f32::from(viewport.left())&&left<f32::from(viewport.right())}))
            }).collect::<Vec<_>>();
            Some(serde_json::json!({"pane":leaf.id,"active":leaf.tabs.active_id(),
                "preview":leaf.tabs.preview_id(),"pinned_count":leaf.tabs.pinned_count(),"tabs":tabs}))
        }).collect::<Vec<_>>())
    }
}
#[derive(Default)]
struct PaneStrip {
    pinned: ScrollHandle,
    ordinary: ScrollHandle,
    revealed: Option<(ViewId, usize, usize, u32)>,
}
struct TabSwitcher {
    pane: PaneId,
    order: Vec<ViewId>,
    selected: usize,
    scroll: ScrollHandle,
}
#[derive(Clone)]
struct PaneTabDrag {
    pane: PaneId,
    view: ViewId,
    title: String,
}
impl Render for PaneTabDrag {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = &pero_theme::UiAppearance::global(cx).palette;
        div()
            .px_3()
            .py_1()
            .max_w(px(260.))
            .bg(p.surface)
            .text_color(p.text)
            .border_1()
            .border_color(p.border)
            .child(self.title.clone())
    }
}

impl Workbench {
    #[cfg(target_family = "wasm")]
    pub(crate) fn pane_tabs_snapshot(&self, layout: &PaneLayout, cx: &App) -> serde_json::Value {
        let mut value = self.pane_tabs.snapshot(layout);
        for strip in value.as_array_mut().into_iter().flatten() {
            let Some(leaf) = strip["pane"]
                .as_u64()
                .and_then(|id| layout.leaf(PaneId(id)))
            else {
                continue;
            };
            for tab in strip["tabs"].as_array_mut().into_iter().flatten() {
                let Some(item) = tab["view"]
                    .as_u64()
                    .and_then(|id| leaf.tabs.item(ViewId(id)))
                else {
                    continue;
                };
                if let WorkspaceRoute::Content(source) = &item.route {
                    tab["icon"] = serde_json::json!(self.content_label(source, cx).1);
                }
            }
        }
        value
    }
    fn pane_tab_title(&self, item: &PaneItem, source_title: String) -> String {
        if item.kind == PaneItemKind::RenderedPreview {
            format!("{}: {source_title}", self.t("content.preview"))
        } else {
            source_title
        }
    }
    /// Capture the MRU order once, then move the highlight until Control is released.
    /// Activating only on commit keeps embedded surfaces from taking keyboard focus.
    pub(crate) fn cycle_pane_tab_mru(
        &mut self,
        reverse: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pane = self
            .navigation
            .pane_layout()
            .and_then(|layout| layout.focused);
        let Some(pane) = pane else {
            return;
        };
        let Some(leaf) = self
            .navigation
            .pane_layout()
            .and_then(|layout| layout.leaf(pane))
        else {
            return;
        };
        let mut state = self.pane_tabs.switcher.borrow_mut();
        if state.as_ref().is_none_or(|state| state.pane != pane) {
            let order = leaf.tabs.mru_items();
            if order.len() < 2 {
                drop(state);
                if let Some(route) = self.navigation.cycle_conversation(reverse) {
                    self.activate_route(route, window, cx);
                }
                return;
            }
            *state = Some(TabSwitcher {
                pane,
                order,
                selected: 0,
                scroll: ScrollHandle::new(),
            });
        }
        let switcher = state.as_mut().unwrap();
        let length = switcher.order.len();
        switcher.selected = (switcher.selected + if reverse { length - 1 } else { 1 }) % length;
        switcher.scroll.scroll_to_item(switcher.selected);
        drop(state);
        self.workspace_focus.focus(window, cx);
        cx.notify();
    }
    pub(crate) fn confirm_pane_tab_switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.pane_tabs.switcher.borrow_mut().take();
        if let Some(state) = state {
            if let Some(view) = state.order.get(state.selected) {
                self.activate_pane_tab(state.pane, *view, window, cx);
            }
            cx.notify();
        }
    }
    pub(crate) fn cancel_pane_tab_switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.pane_tabs.switcher.borrow_mut().take();
        if let Some(state) = state {
            if let Some(view) = state.order.first() {
                self.activate_pane_tab(state.pane, *view, window, cx);
            }
            cx.notify();
        }
    }
    pub(crate) fn pane_tab_modifiers(
        &mut self,
        event: &ModifiersChangedEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !event.modifiers.control {
            self.confirm_pane_tab_switch(window, cx);
        }
    }
    pub(crate) fn pane_tab_bar(&self, leaf: &PaneLeaf, placement: TabBarPlacement, cx: &mut Context<Self>) -> AnyElement {
        let appearance = pero_theme::UiAppearance::global(cx);
        let p = appearance.palette.clone();
        let height = f32::from(pero_theme::Chrome::from_app(cx).control(pero_theme::CONTENT_TAB)) + pero_theme::SPACE_8;
        let pane = leaf.id;
        let connector = matches!(leaf.route(), Some(WorkspaceRoute::Content(
            WorkspaceItem::App { name, .. }
        )) if name == "connectors");
        let count = leaf.tabs.pinned_count();
        let focused = self
            .navigation
            .pane_layout()
            .is_some_and(|layout| layout.focused == Some(pane));
        let (pinned_scroll, ordinary_scroll) = {
            let mut strips = self.pane_tabs.strips.borrow_mut();
            strips.retain(|id, _| {
                self.navigation
                    .pane_layout()
                    .is_some_and(|layout| layout.leaf(*id).is_some())
            });
            let strip = strips.entry(pane).or_default();
            if let Some((index, active)) = leaf
                .tabs
                .items()
                .iter()
                .enumerate()
                .find(|(_, item)| Some(item.id) == leaf.tabs.active_id())
            {
                let scroll = if index < count {
                    &strip.pinned
                } else {
                    &strip.ordinary
                };
                let local_index = if index < count { index } else { index - count };
                let revealed = (
                    active.id,
                    index,
                    count,
                    f32::from(scroll.bounds().size.width).to_bits(),
                );
                if strip.revealed != Some(revealed) {
                    scroll.scroll_to_item(local_index);
                    strip.revealed = Some(revealed);
                }
            }
            (strip.pinned.clone(), strip.ordinary.clone())
        };
        let tab = |(index, item): (usize, &PaneItem)| self.pane_tab(leaf, item, index, focused, cx);
        let pinned = leaf
            .tabs
            .items()
            .iter()
            .enumerate()
            .take(count)
            .map(tab)
            .collect::<Vec<_>>();
        let ordinary = leaf
            .tabs
            .items()
            .iter()
            .enumerate()
            .skip(count)
            .map(|(index, item)| self.pane_tab(leaf, item, index, focused, cx))
            .collect::<Vec<_>>();
        let mru = leaf
            .tabs
            .mru_items()
            .into_iter()
            .filter_map(|id| {
                let item = leaf.tabs.item(id)?;
                let WorkspaceRoute::Content(source) = &item.route else {
                    return None;
                };
                Some((
                    id,
                    self.pane_tab_title(item, self.content_label(source, cx).0),
                ))
            })
            .collect::<Vec<_>>();
        let target = cx.entity().downgrade();
        let end = leaf.tabs.items().len();
        div()
            .id(("pane-tab-bar", pane.0 as usize))
            .relative()
            .flex_shrink_0()
            .when(placement == TabBarPlacement::WindowChrome, |bar| bar.h(pero_theme::Chrome::from_app(cx).control(crate::components::sidebar::WINDOW_CHROME)))
            .when(placement == TabBarPlacement::Pane, |bar| {
                bar.h(px(height)).border_b(px(0.5)).border_color(p.border).bg(p.surface_muted)
            })
            .flex()
            .items_center()
            .when(count > 0, |bar| {
                bar.child(
                    div()
                        .id(("pane-pinned-tabs", pane.0 as usize))
                        .flex()
                        .h_full()
                        .min_w_0()
                        .max_w(relative(0.45))
                        .overflow_x_scroll()
                        .items_center().track_scroll(&pinned_scroll)
                        .gap(px(pero_theme::SPACE_4)).px(px(pero_theme::SPACE_4))
                        .children(pinned)
                        .border_r(px(0.5))
                        .border_color(p.border),
                )
            })
            .child(
                div()
                    .id(("pane-tab-scroll", pane.0 as usize))
                    .flex()
                    .gap(px(pero_theme::SPACE_4)).px(px(pero_theme::SPACE_4))
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .overflow_x_scroll()
                    .items_center().track_scroll(&ordinary_scroll)
                    .children(ordinary)
                    .child(
                        div()
                            .id(("pane-tab-end", pane.0 as usize))
                            .min_w(px(24.))
                            .flex_1()
                            .h_full()
                            .drag_over::<PaneTabDrag>(|el, _, _, cx| {
                                el.border_l_2().border_color(
                                    pero_theme::UiAppearance::global(cx).palette.action,
                                )
                            })
                            .on_drop(cx.listener(move |this, drag: &PaneTabDrag, window, cx| {
                                if drag.pane == pane {
                                    this.reorder_pane_tab(drag.view, end, cx);
                                } else {
                                    this.move_pane_tab(drag.view, pane, end, window, cx);
                                }
                            })),
                    ),
            )
            .children(self.app_examples_button(leaf,cx))
            .children((!connector).then(||
                pero_theme::ghost_icon_button(("pane-tab-list", pane.0 as usize), pero_theme::Chrome::from_app(cx), cx)
                    .icon(IconName::ChevronDown)
                    .tooltip(self.t("workspace.switch_tabs"))
                    .accessibility_label(self.t("workspace.switch_tabs"))
                    .dropdown_caret(false)
                    .dropdown_menu(move |mut menu, _, _| {
                        for (view, title) in &mru {
                            let view = *view;
                            let owner = target.clone();
                            menu = menu.item(PopupMenuItem::new(title.clone()).on_click(
                                move |_, window, cx| {
                                    let _ = owner.update(cx, |this, cx| {
                                        this.activate_pane_tab(pane, view, window, cx)
                                    });
                                },
                            ));
                        }
                        menu
                    }),
            ))
            .when(placement == TabBarPlacement::Pane && !connector, |bar| bar.child(self.pane_actions(pane, cx)))
            .when(
                placement == TabBarPlacement::Pane
                    && self.navigation.pane_layout()
                        .is_some_and(|layout| layout.conversation().is_none())
                    && matches!(leaf.route(), Some(WorkspaceRoute::Content(
                        WorkspaceItem::App { .. } | WorkspaceItem::Web(_)
                            | WorkspaceItem::Document { .. } | WorkspaceItem::Task(_)
                            | WorkspaceItem::PullRequest(_)
                    )))
                    && if matches!(leaf.route(), Some(WorkspaceRoute::Content(WorkspaceItem::PullRequest(_)))) {
                        !self.layout.narrow && !self.chat_dock_visible()
                    } else {
                        !self.preferences.layout.chat_open
                    },
                |bar| {
                    let review = matches!(leaf.route(), Some(WorkspaceRoute::Content(WorkspaceItem::PullRequest(_))));
                    bar.child(
                        pero_theme::ghost_icon_button(("pane-chat-open", pane.0 as usize), pero_theme::Chrome::from_app(cx), cx)
                            .icon(Icon::default().path("icons/panel-right-open.svg"))
                            .tooltip(self.t("chat.open_panel"))
                            .accessibility_label(self.t("chat.open_panel"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if review {
                                    this.open_companion_chat(cx);
                                } else {
                                    this.set_chat_dock(true, cx);
                                }
                            })),
                    )
                },
            )
            .when(
                placement == TabBarPlacement::Pane
                    && self.chat_dock_visible()
                    && matches!(leaf.route(), Some(WorkspaceRoute::Content(WorkspaceItem::PullRequest(_)))),
                |bar| {
                    bar.child(
                        pero_theme::ghost_icon_button(("pane-chat-close", pane.0 as usize), pero_theme::Chrome::from_app(cx), cx)
                            .icon(Icon::default().path("icons/panel-right-close.svg"))
                            .tooltip(self.t("chat.close_panel"))
                            .accessibility_label(self.t("chat.close_panel"))
                            .on_click(cx.listener(|this, _, _, cx| this.set_chat_dock(false, cx))),
                    )
                },
            )
            .when_some(self.pane_tab_switcher(leaf, height, cx), |bar, switcher| {
                bar.child(switcher)
            })
            .into_any_element()
    }

    fn pane_tab(
        &self,
        leaf: &PaneLeaf,
        item: &PaneItem,
        index: usize,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = pero_theme::UiAppearance::global(cx).palette.clone();
        let WorkspaceRoute::Content(source) = &item.route else {
            return div().into_any_element();
        };
        let (title, icon) = self.content_label(source, cx);
        let title = self.pane_tab_title(item, title);
        let pane = leaf.id;
        let view = item.id;
        let active = leaf.tabs.active_id() == Some(view);
        let pinned = leaf.tabs.is_pinned(view);
        let tab_icon_size = pero_theme::Chrome::from_app(cx).text(pero_theme::CONTENT_TAB_ICON);
        let preview = leaf.tabs.preview_id() == Some(view);
        let dirty = self
            .documents
            .iter()
            .any(|open| &open.item == source && open.view.read(cx).dirty());
        let owner = cx.entity().downgrade();
        let pin_label = self.t(if pinned {
            "workspace.unpin_tab"
        } else {
            "workspace.pin_tab"
        });
        let keep_label = self.t("workspace.keep_tab");
        let close_label = self.t("workspace.close_tab");
        let close_others_label = self.t("workspace.close_other_tabs");
        let close_all_label = self.t("workspace.close_all_tabs");
        let close_others = leaf.tabs.bulk_close_ids(Some(view));
        let close_all = leaf.tabs.bulk_close_ids(None);
        let drag = PaneTabDrag {
            pane,
            view,
            title: title.clone(),
        };
        pero_theme::content_tab(
            ("pane-tab", view.0 as usize),
            pero_theme::ContentTabState { active, focused, pinned },
            pero_theme::Chrome::from_app(cx),
        )
            .tooltip({
                let title = title.clone();
                move |window, cx| Tooltip::new(title.clone()).build(window, cx)
            })
            .child(Icon::default().size(tab_icon_size)
                .path(pero_chat_ui::icon_theme::asset_path(&icon)))
            .child(pero_theme::content_tab_label(title.clone().into(), preview, pero_theme::Chrome::from_app(cx)))
            .when(dirty, |tab| {
                tab.child(div().size(px(6.)).rounded_full().bg(p.text))
            })
            .when(pinned, |tab| {
                tab.child(Icon::default().size(tab_icon_size).path("icons/pin.svg"))
            })
            .child(
                pero_theme::content_tab_close_button(("pane-tab-close", view.0 as usize), pero_theme::Chrome::from_app(cx), cx)
                    .child(Icon::default().size(tab_icon_size).path("icons/x.svg"))
                    .tooltip(close_label)
                    .accessibility_label(format!("{close_label}: {title}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.close_pane_tab(view, window, cx);
                    })),
            )
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.close_pane_tab(view, window, cx);
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.activate_pane_tab(pane, view, window, cx);
                if event.click_count() > 1 {
                    this.promote_pane_tab(view, cx);
                }
            }))
            .on_drag(drag, {
                let owner = owner.clone();
                move |drag, _, _, cx| {
                    let _ = owner.update(cx, |this, cx| this.promote_pane_tab(drag.view, cx));
                    cx.new(|_| drag.clone())
                }
            })
            .drag_over::<PaneTabDrag>(|el, _, _, cx| {
                el.border_l_2()
                    .border_color(pero_theme::UiAppearance::global(cx).palette.action)
            })
            .on_drop(cx.listener(move |this, drag: &PaneTabDrag, window, cx| {
                if drag.pane == pane {
                    this.reorder_pane_tab(drag.view, index, cx);
                } else {
                    this.move_pane_tab(drag.view, pane, index, window, cx);
                }
            }))
            .context_menu(move |mut menu, _, _| {
                if preview {
                    let owner = owner.clone();
                    menu = menu.item(PopupMenuItem::new(keep_label).on_click(
                        move |_, _, cx| {
                            let _ = owner.update(cx, |this, cx| this.promote_pane_tab(view, cx));
                        },
                    ));
                }
                let pin_owner = owner.clone();
                menu.item(
                    PopupMenuItem::new(pin_label).on_click(move |_, _, cx| {
                        let _ =
                            pin_owner.update(cx, |this, cx| this.pin_pane_tab(view, !pinned, cx));
                    }),
                )
                .separator()
                .item(PopupMenuItem::new(close_label).on_click({
                    let owner = owner.clone();
                    move |_, window, cx| {
                        let _ = owner.update(cx, |this, cx| this.close_pane_tab(view, window, cx));
                    }
                }))
                .item({
                    let targets = close_others.clone();
                    PopupMenuItem::new(close_others_label)
                        .disabled(targets.is_empty())
                        .on_click({
                            let owner = owner.clone();
                            move |_, window, cx| {
                                let _ = owner.update(cx, |this, cx| {
                                    this.close_pane_tabs(targets.clone(), window, cx)
                                });
                            }
                        })
                })
                .item({
                    let targets = close_all.clone();
                    PopupMenuItem::new(close_all_label)
                        .disabled(targets.is_empty())
                        .on_click({
                            let owner = owner.clone();
                            move |_, window, cx| {
                                let _ = owner.update(cx, |this, cx| {
                                    this.close_pane_tabs(targets.clone(), window, cx)
                                });
                            }
                        })
                })
            })
            .into_any_element()
    }

    fn pane_tab_switcher(
        &self,
        leaf: &PaneLeaf,
        height: f32,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let state = self.pane_tabs.switcher.borrow();
        let switcher = state.as_ref().filter(|state| state.pane == leaf.id)?;
        let p = pero_theme::UiAppearance::global(cx).palette.clone();
        let pane = leaf.id;
        let rows = switcher
            .order
            .iter()
            .enumerate()
            .filter_map(|(index, id)| {
                let item = leaf.tabs.item(*id)?;
                let WorkspaceRoute::Content(source) = &item.route else {
                    return None;
                };
                let (title, icon) = self.content_label(source, cx);
                let title = self.pane_tab_title(item, title);
                let view = *id;
                Some(
                    Button::new(("pane-tab-mru", view.0 as usize))
                        .ghost()
                        .small()
                        .w_full()
                        .justify_start()
                        .icon(Icon::default().path(pero_chat_ui::icon_theme::asset_path(&icon)))
                        .label(title)
                        .toggled(index == switcher.selected)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.pane_tabs.switcher.borrow_mut().take();
                            this.activate_pane_tab(pane, view, window, cx);
                        })),
                )
            })
            .collect::<Vec<_>>();
        Some(
            deferred(
                div()
                    .id(("pane-tab-switcher", pane.0 as usize))
                    .absolute()
                    .top(px(height))
                    .left(px(12.))
                    .w(px(320.))
                    .max_w_full()
                    .max_h(px(320.))
                    .bg(p.surface)
                    .text_color(p.text)
                    .border_1()
                    .border_color(p.border)
                    .occlude()
                    .overflow_y_scroll()
                    .track_scroll(&switcher.scroll)
                    .children(rows),
            )
            .with_priority(gpui_kit::base::POPUP_PRIORITY)
            .into_any_element(),
        )
    }
}
