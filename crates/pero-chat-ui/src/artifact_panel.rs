//! A compact conversation catalog around the shared embedded reader.
use crate::{
    assets::UiIcon,
    panel::{ChatAction, ChatPanel},
    resource_panel::ResourceColumn,
    session_artifacts::{ArtifactCollection, ArtifactPaneResize, ResourceView},
};
use gpui_kit::{
    base::Selectable,
    component::{Disableable, Icon, Sizable, button::*, input::Input},
    prelude::*,
    *,
};
use pero_contracts::{
    session_artifact::{ArtifactSource, SessionArtifact},
    workbench::{LayoutPreferences, ResourceTab},
};

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_namespace = window, js_name = peroLinuxDesktopSurface)]
    fn publish_desktop_surface(json: &str);
}

impl ChatPanel {
    /// Chat column keeps this much space before the artifact column replaces it.
    const CHAT_COLUMN_MIN: f32 = 320.;
    pub(crate) const RESOURCE_TOOLBAR_MIN: f32 = 456.;
    /// The resize handle stays reachable. This is not a content-width limit.
    const PANE_DIVIDER: f32 = 12.;
    const BOTTOM_PANE_MIN: f32 = 120.;
    const BOTTOM_PANE_DEFAULT: f32 = 320.;
    const BOTTOM_CHAT_RESERVE: f32 = 160.;

    fn artifact_probe(&self, thread: &str, action: &str) -> Option<AnyElement> {
        self.artifacts
            .bounds
            .get(&format!("{thread}/{action}"))
            .map(|bounds| bounds.probe().into_any_element())
    }

    fn artifact_button(&self, thread: &str, id: &'static str, key: &str, label: &str) -> Button {
        Button::new(id)
            .relative()
            .children(self.artifact_probe(thread, key))
            .ghost()
            .small()
            .h(px(24.))
            .label(label.to_owned())
    }

    fn note_resource_column(&mut self, next: Option<ResourceColumn>, cx: &mut Context<Self>) {
        let changed = match (self.resource_column, next) {
            (None, None) => false,
            (Some(current), Some(next)) => {
                current.primary != next.primary || (current.width - next.width).abs() >= 0.5
            }
            _ => true,
        };
        if changed {
            self.resource_column = next;
            cx.notify();
        }
    }

    /// Open resources for the selected conversation without changing selection.
    /// Shells call this for an explicit user action; per-conversation pane layout
    /// and reading state remain with the retained resources owner.
    pub fn open_resource_tab(&mut self, tab: ResourceTab, cx: &mut Context<Self>) {
        let Some(thread) = self
            .active_chat
            .and_then(|index| self.chats.get(index))
            .map(|chat| chat.id.clone())
        else {
            return;
        };
        self.choose_resource_tab(&thread, tab, cx);
        if tab == ResourceTab::Artifacts && !self.artifacts.conversations[&thread].requested {
            self.refresh_artifacts(&thread, cx);
        }
        if self.compact {
            cx.emit(ChatAction::CompactNeedsSpace);
        }
    }

    pub(crate) fn desktop_pane_available(&self) -> bool {
        (self.desktop_available || self.tabbed_resources()) && self.scope.is_none()
    }

    pub fn open_desktop_pane(&mut self, cx: &mut Context<Self>) {
        if !self.desktop_pane_available() {
            return;
        }
        let Some(chat) = self.active_chat.and_then(|index| self.chats.get(index)) else {
            return;
        };
        self.artifacts
            .conversations
            .entry(chat.id.clone())
            .or_default()
            .show_pane(ResourceView::Desktop);
        if self.compact {
            cx.emit(ChatAction::CompactNeedsSpace);
        }
        cx.notify();
    }

    #[cfg(all(feature = "native", target_os = "macos"))]
    pub fn desktop_pane_thread(&self) -> Option<&str> {
        let chat = self.chats.get(self.active_chat?)?;
        let state = self.artifacts.conversations.get(&chat.id)?;
        (state.open && state.resource_view == ResourceView::Desktop).then_some(chat.id.as_str())
    }

    #[cfg(target_family = "wasm")]
    pub fn clear_desktop_surface() {
        publish_desktop_surface("null");
    }

    fn desktop_pane(&self, thread: &str, inset: f32) -> AnyElement {
        let body = div().size_full();
        #[cfg(all(feature = "native", target_os = "macos"))]
        let body = body.children(self.native_desktop_pane.clone());
        #[cfg(target_family = "wasm")]
        let body = {
            let thread = thread.to_owned();
            let covered = self.artifact_surface_covered() || self.artifacts.resize.is_some();
            body.child(
                canvas(
                    move |bounds, _, _| {
                        let width = f32::from(bounds.size.width);
                        let height = f32::from(bounds.size.height);
                        let bounds = (!covered && width > 0. && height > 0.).then(|| {
                            serde_json::json!({
                                "x": f32::from(bounds.origin.x),
                                "y": f32::from(bounds.origin.y),
                                "width": width,
                                "height": height,
                            })
                        });
                        publish_desktop_surface(
                            &serde_json::json!({"thread": thread, "bounds": bounds}).to_string(),
                        );
                    },
                    |_, _, _, _| {},
                )
                .size_full(),
            )
        };
        #[cfg(not(target_family = "wasm"))]
        let _ = thread;
        div().size_full().pl(px(inset)).child(body).into_any_element()
    }

    fn resource_body(
        &self,
        thread: &str,
        state: &ArtifactCollection,
        inset: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match state.resource_view {
            ResourceView::Launcher => self.conversation_panel_launcher(thread, cx),
            ResourceView::Desktop => self.desktop_pane(thread, inset),
            ResourceView::Terminal => self.terminal_pane_body(),
            ResourceView::Changes => self.changes_panel(thread, state, cx),
            ResourceView::Contents if self.files.selection.tab == ResourceTab::Files => {
                self.file_panel(thread, cx)
            }
            ResourceView::Contents => self.artifact_panel(thread, state, cx),
        }
    }

    /// The host injects the whole terminal presentation, so the column only
    /// gives it the full body. Shells and PTYs stay in the dock that built it.
    fn terminal_pane_body(&self) -> AnyElement {
        div()
            .size_full()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .children(self.terminal_pane.clone())
            .into_any_element()
    }

    /// Close the selected conversation's resources while preserving its contents.
    pub fn resource_pane_open(&self) -> bool {
        self.active_chat.and_then(|index| self.chats.get(index))
            .and_then(|chat| self.artifacts.conversations.get(&chat.id))
            .is_some_and(|state| state.open)
    }

    pub fn close_resource_pane(&mut self, cx: &mut Context<Self>) {
        if let Some(thread) = self
            .active_chat
            .and_then(|index| self.chats.get(index))
            .map(|chat| chat.id.clone())
        {
            if let Some(state) = self.artifacts.conversations.get_mut(&thread) {
                state.return_to_chat(true);
            }
        }
        self.note_resource_column(None, cx);
        cx.notify();
    }

    pub fn titlebar_artifacts(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let thread = self.chats.get(self.active_chat?)?.id.clone();
        let active = self.resource_pane_open();
        let action = self.t(if active { "resources.close_panel" } else { "resources.open_panel" });
        Some(
            pero_theme::ghost_icon_button("titleband-artifacts", pero_theme::Chrome::from_app(cx), cx)
            .icon(Icon::default().path(if active { "icons/panel-right-close.svg" } else { "icons/panel-right-open.svg" }))
            .selected(active)
            .toggled(active)
            .tooltip(action)
            .accessibility_label(action)
            .relative()
            .children(self.artifact_probe(&thread, "toggle"))
            .on_click(cx.listener(move |this, _, _, cx| {
                if active {
                    this.close_resource_pane(cx);
                } else if this.tabbed_resources() {
                    this.open_panel_launcher(&thread, cx);
                } else {
                    this.open_resource_tab(ResourceTab::Artifacts, cx);
                }
            }))
            .into_any_element(),
        )
    }

    pub fn resource_column_toolbar(&self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let Some(thread) = self
            .active_chat
            .and_then(|index| self.chats.get(index))
            .map(|chat| chat.id.clone())
        else {
            return div().into_any_element();
        };
        let Some(state) = self.artifacts.conversations.get(&thread) else {
            return div().into_any_element();
        };
        if self.tabbed_resources() {
            self.conversation_panel_tabs(&thread, state, cx)
        } else {
            self.pane_toolbar(&thread, state, false, Some(width), false, cx)
        }
    }

    /// Files, artifacts, or changes for the workbench resources column.
    /// The column header is painted by the shell, so this is only the body.
    pub fn resource_column_body(&mut self, toolbar_width: f32, cx: &mut Context<Self>) -> AnyElement {
        let Some(thread) = self
            .active_chat
            .and_then(|index| self.chats.get(index))
            .map(|chat| chat.id.clone())
        else {
            return div().into_any_element();
        };
        let Some(state) = self.artifacts.conversations.get(&thread) else {
            return div().into_any_element();
        };
        let pane = self.resource_body(&thread, state, Self::PANE_DIVIDER, cx);
        let shown = self
            .resource_column
            .map(|column| column.width)
            .unwrap_or_else(|| self.artifact_pane_width());
        let limit = self.artifacts.side_limit.max(shown);
        let tabbed = self.tabbed_resources();
        let actions = (tabbed && matches!(state.resource_view, ResourceView::Contents | ResourceView::Changes))
            .then(|| self.pane_toolbar(&thread, state, false, Some(toolbar_width), true, cx));
        let identity = (toolbar_width < Self::RESOURCE_TOOLBAR_MIN)
            .then(|| self.pane_resource_identity(&thread, state, cx)).flatten();
        div()
            .size_full()
            .relative()
            .min_h_0()
            .min_w_0()
            .flex().flex_col()
            .child(self.artifact_resize_capture(cx))
            .children(actions.map(|actions| div().h(px(34.)).flex_shrink_0().border_b_1()
                .border_color(pero_theme::UiAppearance::global(cx).palette.border).child(actions)))
            .children(identity.map(|identity| div().h(px(32.)).flex_shrink_0().px(px(8.)).flex().items_center().child(identity)))
            .child(div().flex_1().min_h_0().min_w_0().flex().flex_col().child(pane))
            .child(
                div()
                    .id(SharedString::from(format!("artifact-column-resize-{thread}")))
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(px(12.))
                    .cursor(CursorStyle::ResizeLeftRight)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            if event.click_count == 2 {
                                this.artifacts.resize = None;
                                this.set_artifact_pane_width(
                                    f32::from(LayoutPreferences::DEFAULT_ARTIFACT_PANE_WIDTH),
                                    cx,
                                );
                                cx.emit(ChatAction::ArtifactPaneWidth {
                                    width: this.artifact_pane_width(),
                                });
                            } else {
                                this.artifacts.resize = Some(ArtifactPaneResize {
                                    origin_x: event.position.x.into(),
                                    origin_width: shown,
                                    max_width: limit,
                                    vertical: false,
                                });
                            }
                            cx.stop_propagation();
                        }),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn artifact_icon_button(
        &self,
        thread: &str,
        id: &'static str,
        key: &str,
        icon: &str,
        label: &str,
    ) -> Button {
        Button::new(id)
            .relative()
            .children(self.artifact_probe(thread, key))
            .ghost()
            .small()
            .w(px(24.))
            .h(px(24.))
            .p_0()
            .icon(Icon::default().path(UiIcon::named(icon).path()))
            .tooltip(label.to_owned())
            .accessibility_label(label.to_owned())
    }

    fn artifact_column_width(&self, available: f32) -> f32 {
        let available = available.max(0.);
        self.artifact_pane_width()
            .clamp(Self::PANE_DIVIDER.min(available), available)
    }

    /// Window-level drag so the pointer can leave the hairline without dropping the resize.
    fn artifact_resize_capture(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let owner = cx.entity().downgrade();
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let move_owner = owner.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
                    let _ = move_owner.update(cx, |this, cx| {
                        let Some(resize) = this.artifacts.resize else {
                            return;
                        };
                        let x: f32 = if resize.vertical { event.position.y.into() } else { event.position.x.into() };
                        let floor = if resize.vertical {
                            Self::BOTTOM_PANE_MIN.min(resize.max_width)
                        } else {
                            Self::PANE_DIVIDER.min(resize.max_width)
                        };
                        let width = (resize.origin_width - (x - resize.origin_x))
                            .clamp(floor, resize.max_width);
                        if resize.vertical {
                            let thread = this
                                .active_chat
                                .and_then(|index| this.chats.get(index).map(|chat| chat.id.clone()));
                            if let Some(thread) = thread {
                                if let Some(state) = this.artifacts.conversations.get_mut(&thread) {
                                    state.bottom_height = Some(width);
                                }
                            }
                            cx.notify();
                            cx.stop_propagation();
                        } else if (this.artifact_pane_width() - width).abs() >= 0.5 {
                            this.set_artifact_pane_width(width, cx);
                            cx.stop_propagation();
                        }
                    });
                });
                window.on_mouse_event(move |event: &MouseUpEvent, _, _, cx| {
                    if event.button != MouseButton::Left {
                        return;
                    }
                    let _ = owner.update(cx, |this, cx| {
                        if let Some(resize) = this.artifacts.resize.take() {
                            if !resize.vertical { cx.emit(ChatAction::ArtifactPaneWidth {
                                width: this.artifact_pane_width(),
                            }); }
                            cx.stop_propagation();
                        }
                    });
                });
            },
        )
        .absolute()
        .size_full()
    }

    pub(crate) fn artifact_chat_layout(
        &mut self,
        size: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let thread = self
            .active_chat
            .and_then(|index| self.chats.get(index))
            .map(|chat| chat.id.clone())
            .unwrap_or_default();
        if !thread.is_empty() {
            self.init_files(&thread, cx);
        }
        if self.files.selection.tab == pero_contracts::workbench::ResourceTab::Files
            && !thread.is_empty()
            && self
                .artifacts
                .conversations
                .get(&thread)
                .is_some_and(|state| state.open && state.resource_view == ResourceView::Contents)
        {
            self.prepare_file_reader(&thread, window, cx);
        }
        let reported = self.resource_column.map(|column| column.width).unwrap_or(0.);
        let available = f32::from(size.width) + if self.host_titleband { reported } else { 0. };
        self.artifacts.side_limit = available;
        self.artifacts.narrow = available
            < Self::CHAT_COLUMN_MIN + f32::from(LayoutPreferences::MIN_ARTIFACT_PANE_WIDTH);
        if let Some(view) = self.artifacts.conversations.get(&thread)
            .filter(|state| state.open).map(|state| state.resource_view)
        {
            let pane = self.resource_primary(view);
            if let Some(state) = self.artifacts.conversations.get_mut(&thread) {
                state.panel_tabs.opened(pane);
            }
        }
        let state = self.artifacts.conversations.get(&thread);
        let open = state.is_some_and(|state| state.open);
        let view = state.map_or(ResourceView::Contents, |state| state.resource_view);
        let desktop = view == ResourceView::Desktop;
        let terminal = view == ResourceView::Terminal;
        let tabbed = self.tabbed_resources();
        let show_actions = tabbed && matches!(view, ResourceView::Contents | ResourceView::Changes);
        // The terminal is a single full-height surface, never a bottom stack.
        let bottom = !(desktop || terminal) && state.is_some_and(|state| state.bottom);
        let maximized = view == ResourceView::Contents
            && self.files.selection.tab == ResourceTab::Artifacts
            && state.is_some_and(|state| state.maximized);
        let split = open && !self.artifacts.narrow && !maximized;
        let resource_primary = self.resource_primary(view);
        let mut side_width = None;
        let count = state.map_or(0, |state| state.items.len());
        let toggle_thread = thread.clone();
        let title = self.t(
            if self.files.selection.tab == pero_contracts::workbench::ResourceTab::Files {
                "files.title"
            } else {
                "artifacts.title"
            },
        );
        let label = if count == 0
            || self.files.selection.tab == pero_contracts::workbench::ResourceTab::Files
        {
            title.to_owned()
        } else {
            format!("{title} {count}")
        };
        let header_height = pero_theme::WorkbenchStyle::TAB
            .max(pero_theme::UiAppearance::global(cx).typography.row_height() + 4.)
            .max(36.);
        let header = (!split && (!thread.is_empty() || self.docked)
            && (!self.external_resource_navigation || open || self.docked)).then(|| {
            div()
                .h(px(header_height))
                .min_h(px(header_height))
                .flex()
                .items_center()
                .justify_end()
                .when(!thread.is_empty() && !open, |el| {
                    el.child(
                        self.artifact_button(&thread, "session-artifacts-toggle", "toggle", &label)
                            .icon(Icon::default().path(UiIcon::Columns2.path()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.tabbed_resources() {
                                    this.open_panel_launcher(&toggle_thread, cx);
                                } else {
                                    this.artifacts.conversations.entry(toggle_thread.clone()).or_default()
                                        .show_pane(ResourceView::Contents);
                                    if this.compact {
                                        cx.emit(ChatAction::CompactNeedsSpace);
                                    }
                                    cx.notify();
                                }
                            })),
                    )
                })
                .when(open, |el| {
                    let state = state.expect("open artifact catalog");
                    let toolbar = if tabbed {
                        self.conversation_panel_tabs(&thread, state, cx)
                    } else {
                        self.pane_toolbar(&thread, state, false, desktop.then_some(size.width.into()), false, cx)
                    };
                    el.child(div().min_w_0().flex_1().child(toolbar))
                })
                .when(self.docked, |el| {
                    el.child(
                        self.artifact_icon_button(
                            &thread,
                            "workspace-chat-close",
                            "close-chat",
                            "panel-right-close",
                            self.t("chat.close_panel"),
                        )
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(ChatAction::ClosePanel))),
                    )
                })
                .into_any_element()
        });
        let chat = div();
        #[cfg(all(feature = "native", target_os = "macos"))]
        let chat = chat.children(self.computer_preview.clone());
        let chat = chat.flex()
            .flex_col()
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .child(self.chat_view(window, cx))
            .into_any_element();
        let body = if open {
            let collection = state.expect("open artifact catalog");
            let inset = if desktop && split { Self::PANE_DIVIDER } else { 0. };
            let pane = self.resource_body(&thread, collection, inset, cx);
            if !split {
                pane
            } else if !bottom && self.host_titleband {
                // The workbench column owns this header and body. Leaving the pane here would sit under that header.
                side_width = Some(self.artifact_column_width(available));
                chat
            } else {
                let height = f32::from(size.height);
                let bottom_limit = (height - Self::BOTTOM_CHAT_RESERVE).max(Self::BOTTOM_PANE_MIN);
                let shown = if bottom {
                    collection
                        .bottom_height
                        .unwrap_or(Self::BOTTOM_PANE_DEFAULT)
                        .clamp(Self::BOTTOM_PANE_MIN, bottom_limit)
                } else {
                    side_width = Some(self.artifact_column_width(available));
                    side_width.expect("side column width")
                };
                let compact_toolbar = !tabbed && !desktop && !bottom && shown < Self::RESOURCE_TOOLBAR_MIN;
                let has_identity = view == ResourceView::Contents
                    && self.files.selection.tab == pero_contracts::workbench::ResourceTab::Artifacts
                    && collection.selected.is_some()
                    && (self.artifacts.view == pero_contracts::workbench::ArtifactView::Gallery
                        || collection.chart.is_some());
                let pane_header_height = if compact_toolbar {
                    header_height + if has_identity { 60. } else { 30. }
                } else {
                    header_height
                };
                let bottom_thread = thread.clone();
                let border = pero_theme::UiAppearance::global(cx).palette.border;
                div()
                    .relative()
                    .size_full()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .when(bottom, |el| el.flex_col())
                    .child(self.artifact_resize_capture(cx))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .when(!bottom, |el| el.h_full())
                            .min_h_0()
                            .min_w_0()
                            .child(chat)
                            .when(!bottom, |column| {
                                column.child(
                                    div()
                                        .absolute()
                                        .right_0()
                                        .top_0()
                                        .bottom_0()
                                        .w(px(1.))
                                        .bg(border),
                                )
                            }),
                    )
                    .child(
                        div()
                            .relative()
                            .when(!bottom, |el| el.h_full().w(px(shown)).border_l(px(1.)))
                            .when(bottom, |el| el.w_full().h(px(shown)).border_t(px(1.)))
                            .min_w_0()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .border_color(border)
                            // A bottom-stacked artifact pane is not a titleband column; this placement keeps its in-pane toolbar.
                            .when(bottom || !self.host_titleband, |column| {
                                column.child(
                                    div()
                                        .h(px(pane_header_height))
                                        .min_h(px(pane_header_height))
                                        .flex()
                                        .items_center()
                                        .min_w_0()
                                        .child(
                                            div().flex_1().min_w_0().child(if tabbed {
                                                self.conversation_panel_tabs(&thread, collection, cx)
                                            } else {
                                                self.pane_toolbar(&thread, collection, compact_toolbar, desktop.then_some(shown), false, cx)
                                            }),
                                        )
                                        .when(self.docked, |row| {
                                            row.child(
                                                self.artifact_icon_button(
                                                    &thread,
                                                    "workspace-chat-close",
                                                    "close-chat",
                                                    "panel-right-close",
                                                    self.t("chat.close_panel"),
                                                )
                                                .on_click(cx.listener(|_, _, _, cx| {
                                                    cx.emit(ChatAction::ClosePanel)
                                                })),
                                            )
                                        }),
                                )
                            })
                            .when(show_actions, |column| {
                                column.child(div().h(px(34.)).flex_shrink_0().child(
                                    self.pane_toolbar(&thread, collection, false, (!bottom).then_some(shown), true, cx),
                                ))
                            })
                            .child(div().flex_1().min_h_0().min_w_0().flex().flex_col().child(pane))
                            .child(
                                div()
                                    .id(SharedString::from(format!("artifact-pane-resize-{thread}")))
                                    .absolute()
                                    .left_0().top_0()
                                    .when(!bottom, |el| el.bottom_0().w(px(12.)).cursor(CursorStyle::ResizeLeftRight))
                                    .when(bottom, |el| el.right_0().h(px(8.)).cursor(CursorStyle::ResizeUpDown))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                            if event.click_count == 2 {
                                                this.artifacts.resize = None;
                                                if bottom {
                                                    if let Some(state) = this
                                                        .artifacts
                                                        .conversations
                                                        .get_mut(&bottom_thread)
                                                    {
                                                        state.bottom_height =
                                                            Some(Self::BOTTOM_PANE_DEFAULT);
                                                    }
                                                    cx.notify();
                                                } else {
                                                    this.set_artifact_pane_width(
                                                        f32::from(
                                                            LayoutPreferences::DEFAULT_ARTIFACT_PANE_WIDTH,
                                                        ),
                                                        cx,
                                                    );
                                                    cx.emit(ChatAction::ArtifactPaneWidth {
                                                        width: this.artifact_pane_width(),
                                                    });
                                                }
                                            } else {
                                                this.artifacts.resize = Some(ArtifactPaneResize {
                                                    origin_x: if bottom {
                                                        event.position.y.into()
                                                    } else {
                                                        event.position.x.into()
                                                    },
                                                    origin_width: shown,
                                                    max_width: if bottom {
                                                        bottom_limit
                                                    } else {
                                                        available.max(shown)
                                                    },
                                                    vertical: bottom,
                                                });
                                            }
                                            cx.stop_propagation();
                                        }),
                                    ),
                            ),
                    )
                    .into_any_element()
            }
        } else {
            chat
        };
        let inline_actions = state.filter(|_| !split && show_actions && open).map(|state| {
            div().h(px(34.)).flex_shrink_0().child(
                self.pane_toolbar(&thread, state, false, Some(size.width.into()), true, cx),
            )
        });
        self.note_resource_column(
            side_width.map(|width| ResourceColumn {
                width,
                primary: resource_primary,
            }),
            cx,
        );
        div()
            .w(size.width)
            .h(size.height)
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .children(header)
            .children(inline_actions)
            .child(div().flex_1().min_h_0().min_w_0().flex().child(body))
            .into_any_element()
    }

    fn artifact_panel(
        &self,
        thread: &str,
        state: &ArtifactCollection,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = pero_theme::UiAppearance::global(cx).palette.clone();
        let selected = state.selected.as_ref().and_then(|(id, version)| {
            state
                .items
                .iter()
                .find(|item| &item.id == id)
                .map(|item| (item, *version))
        });
        div()
            .id("session-artifact-pane")
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .bg(p.surface)
            .when(state.path_open, |el| {
                let thread = thread.to_owned();
                let dismiss_thread = thread.clone();
                el.child(
                    div()
                        .px(px(12.))
                        .py(px(6.))
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .children(
                            state
                                .path_input
                                .as_ref()
                                .map(|input| Input::new(input).small().flex_1()),
                        )
                        .child(
                            self.artifact_button(
                                &thread,
                                "artifact-save-path",
                                "path-add",
                                self.t("artifacts.add"),
                            )
                            .disabled(state.mutation.is_some())
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.register_artifact_path(&thread, cx),
                            )),
                        )
                        .child(
                            self.artifact_icon_button(
                                &dismiss_thread,
                                "artifact-dismiss-path",
                                "path-dismiss",
                                "x",
                                self.t("artifacts.cancel_path"),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let Some(state) =
                                        this.artifacts.conversations.get_mut(&dismiss_thread)
                                    {
                                        state.path_open = false;
                                    }
                                    cx.notify();
                                },
                            )),
                        ),
                )
            })
            .when_some(state.error.as_ref(), |el, error| {
                el.child(
                    div()
                        .px(px(12.))
                        .py(px(6.))
                        .text_sm()
                        .text_color(p.error)
                        .child(error.clone()),
                )
            })
            .when(state.loading || state.mutation.is_some(), |el| {
                el.child(
                    div()
                        .px(px(12.))
                        .py(px(4.))
                        .text_sm()
                        .text_color(p.text_muted)
                        .child(self.t(if state.loading {
                            "artifacts.loading"
                        } else {
                            "artifacts.saving"
                        })),
                )
            })
            .child(
                div()
                    .id("session-artifact-preview")
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .when(state.pending.is_some(), |el| {
                        el.child(
                            div()
                                .p(px(20.))
                                .text_sm()
                                .text_color(p.text_muted)
                                .child(self.t("artifacts.loading")),
                        )
                    })
                    .when(state.chart.is_some(), |el| {
                        let thread = thread.to_owned();
                        el.child(
                            div()
                                .h(px(24.))
                                .min_h(px(24.))
                                .px(px(8.))
                                .flex()
                                .items_center()
                                .child(
                                    self.artifact_button(
                                        &thread,
                                        "artifact-chart-source",
                                        "chart-source",
                                        self.t(if state.chart_source_open {
                                            "content.preview"
                                        } else {
                                            "content.source"
                                        }),
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            if let Some(state) =
                                                this.artifacts.conversations.get_mut(&thread)
                                            {
                                                state.chart_source_open = !state.chart_source_open;
                                            }
                                            cx.notify();
                                        },
                                    )),
                                ),
                        )
                    })
                    .children(
                        state
                            .chart
                            .as_ref()
                            .filter(|_| !state.chart_source_open)
                            .map(|chart| chart.artifact_preview(cx)),
                    )
                    .when(state.chart.is_none() || state.chart_source_open, |el| {
                        el.child(self.artifact_preview_surface(thread, state, cx))
                    }),
            )
            .when_some(selected, |el, (artifact, version)| {
                el.child(self.artifact_footer(thread, state, artifact, version, cx))
            })
            .into_any_element()
    }

    fn artifact_footer(
        &self,
        thread: &str,
        state: &ArtifactCollection,
        artifact: &SessionArtifact,
        version: u64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = pero_theme::UiAppearance::global(cx).palette.clone();
        let source = artifact
            .versions
            .iter()
            .find(|item| item.version == version)
            .unwrap_or_else(|| artifact.latest());
        let can_source = self
            .artifact_source_key(thread, &artifact.id, version)
            .is_some();
        let can_update = matches!(source.source, ArtifactSource::File { .. })
            || source.source_message_id.is_some()
            || source.source_tool_call_id.is_some();
        let source_thread = thread.to_owned();
        let source_id = artifact.id.clone();
        let update_thread = thread.to_owned();
        let update_id = artifact.id.clone();
        let compose_thread = thread.to_owned();
        div()
            .h(px(36.))
            .min_h(px(36.))
            .px(px(8.))
            .flex()
            .items_center()
            .gap(px(4.))
            .border_t(px(0.5))
            .border_color(p.border)
            .when(can_source, |el| {
                el.child(
                    self.artifact_button(
                        thread,
                        "artifact-return-source",
                        "source",
                        self.t("artifacts.return_source"),
                    )
                    .icon(Icon::default().path(UiIcon::ArrowLeft.path()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.reveal_artifact_source(&source_thread, &source_id, window, cx)
                    })),
                )
            })
            .when(can_update, |el| {
                el.child(
                    self.artifact_icon_button(
                        thread,
                        "artifact-update-version",
                        "update",
                        "refresh",
                        self.t("artifacts.update_version"),
                    )
                    .disabled(state.mutation.is_some())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update_artifact_version(&update_thread, &update_id, cx)
                    })),
                )
            })
            .child(div().flex_1())
            .child(
                Button::new("artifact-add-context")
                    .relative()
                    .children(self.artifact_probe(thread, "add-context"))
                    .primary()
                    .small()
                    .h(px(24.))
                    .label(self.t("artifacts.add_context"))
                    .disabled(state.pending.is_some() || state.context.is_some())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.compose_artifact(&compose_thread, cx)
                    })),
            )
            .into_any_element()
    }
}
