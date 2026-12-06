//! The Workbench shell around the ChatDock fold. It applies dock events, keeps
//! the saved open flag in step, and paints the trigger and the floating forms.
use crate::{
    app::Workbench,
    chat_dock::{ChatDock, ChatDockEvent, ChatDockView},
    workspace::{ConversationTab, WorkspaceItem},
};
use gpui_kit::{
    component::{
        button::*,
        menu::{DropdownMenu, PopupMenuItem},
        *,
    },
    prelude::*,
    *,
};
use pero_chat_ui::assets::UiIcon;
use pero_chat_ui::session_state::SessionState;

pub(crate) type ChatMenuEntry = (String, UiIcon, fn(&mut Workbench, &mut Window, &mut Context<Workbench>));

/// Height of the composer row in a floating form before draft growth.
const COMPOSER_ROW: f32 = 56.;
const DOCK_HEADER: f32 = 50.;
const POPUP_MAX_HEIGHT: f32 = 560.;
const FLOAT_MAX_WIDTH: f32 = 600.;
const FLOAT_INSET: f32 = 12.;

impl Workbench {
    pub(crate) fn initial_chat_dock(open: bool) -> ChatDock {
        // A workbench starts from the bottom button; the side panel is chosen from the popup.
        ChatDock::new(open)
    }

    pub(crate) fn chat_started(&self, cx: &App) -> bool {
        let panel = self.chat.read(cx);
        panel.active_chat.and_then(|index| panel.chats.get(index)).is_some_and(|chat| !chat.messages.is_empty())
    }

    /// Applies one dock event. Returns whether the dock changed.
    pub(crate) fn apply_chat_dock(&mut self, event: ChatDockEvent, cx: &mut Context<Self>) -> bool {
        let previous = self.chat_dock;
        let next = previous.apply(event);
        if next == previous {
            return false;
        }
        self.chat_dock = next;
        if next.view() == ChatDockView::Fullscreen && previous.view() != ChatDockView::Fullscreen {
            self.fullscreen_content = self.navigation.current().cloned();
        }
        let open = next.view().is_open();
        if open != self.preferences.layout.chat_open {
            self.preferences.layout.chat_open = open;
            self.save_preferences(self.preferences.clone(), cx);
        }
        // The close control belongs to the workbench, outside the App webview.
        #[cfg(not(target_family = "wasm"))]
        if !open {
            if let Some(WorkspaceItem::App { name, panel }) = self.navigation.current() {
                if let Some(page) = self.native_app_pages.get(&(name.clone(), panel.clone())) {
                    page.view.read(cx).send(serde_json::json!({"type":"pero:app:event","event":"chat:closed"}), cx);
                }
            }
        }
        self.sync_follow(cx);
        cx.notify();
        true
    }

    pub(crate) fn set_chat_dock(&mut self, open: bool, cx: &mut Context<Self>) {
        let event = if open {
            ChatDockEvent::Open { started: self.chat_started(cx) }
        } else {
            ChatDockEvent::Minimize
        };
        if !self.apply_chat_dock(event, cx) {
            self.sync_follow(cx);
        }
    }

    /// Saved settings restore the open flag without moving an open dock.
    pub(crate) fn restore_chat_dock(&mut self, cx: &App) {
        let open = self.preferences.layout.chat_open;
        if self.chat_dock.view().is_open() != open {
            self.chat_dock = self.chat_dock.apply(if open {
                ChatDockEvent::Open { started: self.chat_started(cx) }
            } else {
                ChatDockEvent::Minimize
            });
        }
    }

    /// Content opened while the conversation fills the window is shown, not left behind it.
    pub(crate) fn leave_fullscreen_for_content(&mut self, cx: &mut Context<Self>) {
        if self.chat_dock.view() == ChatDockView::Fullscreen
            && self.navigation.current() != self.fullscreen_content.as_ref()
        {
            self.apply_chat_dock(ChatDockEvent::Escape, cx);
        }
    }

    pub(crate) fn chat_dock_visible(&self) -> bool {
        self.layout.chat_docked()
    }

    pub(crate) fn chat_attention(&self, cx: &App) -> Option<&'static str> {
        let panel = self.chat.read(cx);
        let chat = panel.active_chat.and_then(|index| panel.chats.get(index))?;
        if chat.permission.is_some() {
            Some("chat.permission")
        } else if chat.error.is_some() {
            Some("chat.failed")
        } else if chat.state == SessionState::AuthRequired {
            Some("chat.signin")
        } else if chat.busy() {
            Some("chat.thinking")
        } else {
            None
        }
    }

    pub(crate) fn dock_button(
        &self,
        id: &'static str,
        icon: UiIcon,
        label: &'static str,
        event: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = self.t(label);
        pero_theme::ghost_icon_button(id, pero_theme::Chrome::from_app(cx), cx)
            .relative()
            .child(self.view_bounds.chat_dock.probe(id.into()))
            .when(id == "float-chat-close", |button| button.child(self.view_bounds.chat_close.probe(id.into())))
            .when(id == "titleband-chat-new", |button| button.child(self.view_bounds.chat_new.probe("dock".into())))
            .icon(Icon::default().path(icon.path()))
            .tooltip(label)
            .accessibility_label(label)
            .on_click(cx.listener(move |this, _, window, cx| event(this, window, cx)))
            .into_any_element()
    }

    /// Session actions behind one button; `None` draws a separator.
    pub(crate) fn chat_menu(&self, id: &'static str, entries: Vec<Option<ChatMenuEntry>>, cx: &mut Context<Self>) -> AnyElement {
        let workbench = cx.entity().downgrade();
        let label = self.t("chat.actions");
        pero_theme::ghost_icon_button(id, pero_theme::Chrome::from_app(cx), cx)
            .relative()
            .child(self.view_bounds.chat_dock.probe(id.into()))
            .icon(Icon::default().path(UiIcon::Dots.path()))
            .tooltip(label)
            .accessibility_label(label)
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                entries.iter().fold(menu.min_w(px(200.)), |menu, entry| match entry.clone() {
                    None => menu.separator(),
                    Some((label, icon, run)) => {
                        let workbench = workbench.clone();
                        menu.item(PopupMenuItem::new(label).icon(Icon::default().path(icon.path())).on_click(
                            move |_, window, cx| {
                                let _ = workbench.update(cx, |this, cx| run(this, window, cx));
                            },
                        ))
                    }
                })
            })
            .into_any_element()
    }

    pub(crate) fn full_page_entry(&self) -> ChatMenuEntry {
        (self.t("chat.open_full_page").into(), UiIcon::ExternalLink, |this, _, cx| {
            let index = this.chat.read(cx).active_chat;
            this.focus_chat(index, ConversationTab::Chat, cx);
        })
    }

    pub(crate) fn new_chat_entry(&self) -> ChatMenuEntry {
        (self.t("chat.new").into(), UiIcon::Plus, |this, window, cx| {
            let composer = this.chat.read(cx).composer.clone();
            this.chat.update(cx, |chat, cx| chat.new_chat(cx));
            composer.update(cx, |input, cx| input.focus(window, cx));
        })
    }

    /// New chat beside the session menu, grouped as one pill. Without menu
    /// entries only the new chat button shows.
    pub(crate) fn chat_actions(
        &self,
        new_id: &'static str,
        menu_id: &'static str,
        entries: Vec<Option<ChatMenuEntry>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (_, _, new_chat) = self.new_chat_entry();
        let new = self.dock_button(new_id, UiIcon::Plus, "chat.new", move |this, window, cx| new_chat(this, window, cx), cx);
        if entries.is_empty() {
            return new;
        }
        let ui = pero_theme::UiAppearance::global(cx);
        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(pero_theme::RADIUS_PANEL))
            .border_1()
            .border_color(ui.palette.border)
            .child(new)
            .child(self.chat_menu(menu_id, entries, cx))
            .into_any_element()
    }

    pub(crate) fn popup_button(&self, id: &'static str, cx: &mut Context<Self>) -> AnyElement {
        self.dock_button(id, UiIcon::PanelBottom, "chat.float", |this, _, cx| {
            this.apply_chat_dock(ChatDockEvent::ShowPopup, cx);
        }, cx)
    }

    /// Fade and slide a form in when it appears. Reduced motion shows it at once.
    pub(crate) fn entering(&self, key: &'static str, side: bool, reduce_motion: bool, element: impl IntoElement) -> AnyElement {
        let frame = div().flex().when(side, |el| el.h_full().flex_shrink_0()).when(!side, |el| el.flex_1().min_w_0().min_h_0().h_full()).relative().child(element);
        if reduce_motion {
            return frame.into_any_element();
        }
        frame
            .with_animation(
                key,
                Animation::new(pero_theme::surface_motion()).with_easing(pero_theme::spring),
                move |frame, delta| {
                    let frame = frame.opacity(delta.clamp(0., 1.));
                    if side { frame.left(px((1. - delta) * 24.)) } else { frame.top(px((1. - delta) * 12.)) }
                },
            )
            .into_any_element()
    }

    fn dock_controls(&self, dock: ChatDockView, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let started = self.chat_started(cx);
        let mut entries: Vec<Option<ChatMenuEntry>> = vec![];
        if self.chat.read(cx).active_chat.is_some() {
            entries.push(Some((self.t("artifacts.title").into(), UiIcon::Columns2, |this, _, cx| {
                this.chat.update(cx, |chat, cx| chat.open_resources(cx));
                this.apply_chat_dock(ChatDockEvent::ShowResources, cx);
            })));
        }
        entries.push(Some((self.t("chat.fullscreen").into(), UiIcon::Maximize, |this, _, cx| {
            this.apply_chat_dock(ChatDockEvent::ToggleFullscreen, cx);
        })));
        let shrink: ChatMenuEntry = if started {
            (self.t("chat.hide_messages").into(), UiIcon::ChevronDown, |this, _, cx| {
                this.apply_chat_dock(ChatDockEvent::Shrink { started: true }, cx);
            })
        } else {
            (self.t("chat.hide_messages").into(), UiIcon::ChevronDown, |this, _, cx| {
                this.apply_chat_dock(ChatDockEvent::Shrink { started: false }, cx);
            })
        };
        if dock == ChatDockView::Popup {
            entries.push(Some(shrink));
        }
        if started {
            entries.push(Some(self.full_page_entry()));
        }
        // One composer row has room for expand and the menu, which also holds new chat, the side panel and minimize.
        if dock == ChatDockView::SingleRow {
            let expand = self.dock_button("float-chat-expand", UiIcon::ChevronUp, "chat.show_messages", |this, _, cx| {
                this.apply_chat_dock(ChatDockEvent::Expand, cx);
            }, cx);
            entries.insert(0, Some(self.new_chat_entry()));
            if !self.layout.narrow {
                entries.push(Some((self.t("chat.dock").into(), UiIcon::SidebarRight, |this, _, cx| {
                    this.apply_chat_dock(ChatDockEvent::ShowSidePanel, cx);
                })));
            }
            entries.push(None);
            entries.push(Some((self.t("chat.close_panel").into(), UiIcon::Minus, |this, _, cx| {
                this.apply_chat_dock(ChatDockEvent::Minimize, cx);
            })));
            return vec![expand, self.chat_menu("chat-dock-menu", entries, cx)];
        }
        let (_, _, new_chat) = self.new_chat_entry();
        let new = self.dock_button("float-chat-new", UiIcon::Plus, "chat.new", move |this, window, cx| new_chat(this, window, cx), cx);
        let menu = self.chat_menu("chat-dock-menu", entries, cx);
        let mut controls = vec![self.floating_pill([new, menu], cx).into_any_element()];
        if dock == ChatDockView::TwoRow {
            let expand = self.dock_button("float-chat-expand", UiIcon::ChevronUp, "chat.show_messages", |this, _, cx| {
                this.apply_chat_dock(ChatDockEvent::Expand, cx);
            }, cx);
            controls.push(self.floating_pill([expand], cx).into_any_element());
        } else if !self.layout.narrow {
            let side_panel = self.dock_button("float-chat-dock", UiIcon::SidebarRight, "chat.dock", |this, _, cx| {
                this.apply_chat_dock(ChatDockEvent::ShowSidePanel, cx);
            }, cx);
            controls.push(self.floating_pill([side_panel], cx).into_any_element());
        }
        let minimize = self.dock_button("float-chat-close", UiIcon::Minus, "chat.close_panel", |this, _, cx| {
            this.apply_chat_dock(ChatDockEvent::Minimize, cx);
        }, cx);
        controls.push(self.floating_pill([minimize], cx).into_any_element());
        controls
    }

    /// A raised pill on the floating form; the popup has no header bar.
    fn floating_pill(&self, children: impl IntoIterator<Item = AnyElement>, cx: &App) -> Div {
        let ui = pero_theme::UiAppearance::global(cx);
        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .p(px(2.))
            .rounded(px(pero_theme::RADIUS_SELECTION))
            .bg(ui.palette.surface)
            .border_1()
            .border_color(ui.palette.border)
            .shadow(pero_theme::floating_shadow(ui.palette.focus, ui.dark))
            .children(children)
    }

    /// The title and the controls float as separate pills above the conversation.
    fn dock_header(&self, dock: ChatDockView, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = pero_theme::UiAppearance::global(cx);
        let (text, muted) = (ui.palette.text, ui.palette.text_muted);
        let (body, caption) = (ui.text(pero_theme::TextRole::Body), ui.text(pero_theme::TextRole::Caption));
        let control = pero_theme::Chrome::from_app(cx).control(pero_theme::GHOST_ICON_BUTTON);
        let panel = self.chat.read(cx);
        let title = panel
            .active_chat
            .and_then(|index| panel.chats.get(index))
            .map(|chat| chat.title.display().to_owned())
            .unwrap_or_else(|| self.t("chat.panel_title").to_owned());
        let attention = self.chat_attention(cx);
        let workbench = cx.entity().downgrade();
        let label = self.t("chat.switch");
        let title = pero_theme::ghost_icon_button("chat-dock-title", pero_theme::Chrome::from_app(cx), cx)
            .w_auto()
            .h(control)
            .px(px(pero_theme::SPACE_8))
            .min_w_0()
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(pero_theme::ICON_GAP))
                    .child(div().min_w_0().truncate().text_size(body).text_color(text).font_weight(FontWeight::SEMIBOLD).child(title))
                    .when_some(attention, |el, key| {
                        el.child(div().flex_shrink_0().text_size(caption).text_color(muted).child(self.t(key)))
                    })
                    .child(Icon::default().path(UiIcon::ChevronDown.path()).size(px(pero_theme::WorkbenchStyle::ICON)).text_color(muted)),
            )
            .tooltip(label)
            .accessibility_label(label)
            .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, cx| {
                let Some(this) = workbench.upgrade() else { return menu };
                let panel = this.read(cx).chat.read(cx);
                let chats: Vec<_> = panel.chats.iter().enumerate().rev()
                    .filter(|(_, chat)| !chat.title.display().is_empty())
                    .map(|(index, chat)| (index, chat.title.display().to_owned(), panel.active_chat == Some(index)))
                    .collect();
                chats.into_iter().fold(menu.min_w(px(240.)).max_w(px(320.)).max_h(px(360.)).scrollable(true), |menu, (index, title, active)| {
                    let workbench = workbench.clone();
                    menu.item(PopupMenuItem::new(title).checked(active).on_click(move |_, _, cx| {
                        let _ = workbench.update(cx, |this, cx| this.chat.update(cx, |chat, cx| chat.focus_chat(Some(index), cx)));
                    }))
                })
            })
            .into_any_element();
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(DOCK_HEADER))
            .flex()
            .items_center()
            .gap(px(pero_theme::SPACE_8))
            .px(px(pero_theme::SPACE_8))
            .child(self.floating_pill([title], cx).flex_shrink(1.).min_w_0())
            .child(div().flex_1())
            .children(self.dock_controls(dock, cx))
    }

    /// A native App or Web page is composited above the Workbench's base
    /// surface, so a floating form over one paints on the overlay surface,
    /// still below dialogs, menus and tooltips.
    pub(crate) fn above_embedded(layout: &crate::layout::WorkspaceLayout, element: impl IntoElement) -> AnyElement {
        if layout.embedded_surface_visible {
            deferred(element).into_any_element()
        } else {
            element.into_any_element()
        }
    }

    /// One row, two rows or the popup, centered above the bottom of the content.
    pub(crate) fn chat_overlay(&self, content_width: f32, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dock = self.layout.dock;
        let ui = pero_theme::UiAppearance::global(cx);
        let (surface, border, focus, dark) = (ui.palette.surface, ui.palette.border, ui.palette.focus, ui.dark);
        let width = (content_width - FLOAT_INSET * 2.).clamp(100., FLOAT_MAX_WIDTH);
        let panel = self.chat.read(cx);
        let rows = panel.composer.read(cx).value().lines().count().clamp(1, 3);
        let attachment_rows = panel.attachments.len().div_ceil(3).min(3);
        let composer = COMPOSER_ROW + (rows - 1) as f32 * 22. + attachment_rows as f32 * 32.;
        let height = match dock {
            ChatDockView::Popup => POPUP_MAX_HEIGHT,
            ChatDockView::TwoRow => composer + DOCK_HEADER,
            _ => composer,
        }
        .min(f32::from(window.viewport_size().height) - 100.)
        .max(composer.min(COMPOSER_ROW));
        let pill = dock == ChatDockView::SingleRow && height <= COMPOSER_ROW;
        let covered_note = cfg!(target_family = "wasm")
            && dock == ChatDockView::Popup
            && matches!(self.navigation.current(), Some(WorkspaceItem::App { .. }));
        let muted = ui.palette.text_muted;
        let caption = ui.text(pero_theme::TextRole::Caption);
        let window_box = div()
            .id("floating-app-chat")
            .w(px(width))
            .h(px(height))
            .on_prepaint(|bounds, _, _| Self::publish_app_chat_overlay(Some(bounds)))
            .flex()
            .bg(surface)
            .border_1()
            .border_color(border)
            .rounded(px(if pill { height / 2. } else { pero_theme::RADIUS_PANEL }))
            .shadow(pero_theme::floating_shadow(focus, dark))
            .overflow_hidden()
            .map(|el| {
                if dock == ChatDockView::SingleRow {
                    el.flex_row()
                        .child(div().flex_1().min_w_0().h_full().flex().flex_col().child(self.chat.clone()))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_shrink_0()
                                .gap(px(pero_theme::SPACE_4))
                                .pr(px(pero_theme::SPACE_8))
                                .children(self.dock_controls(dock, cx)),
                        )
                } else {
                    el.relative()
                        .flex_col()
                        .child(div().h(px(DOCK_HEADER)).flex_shrink_0())
                        .when(covered_note, |el| {
                            el.child(div().px(px(pero_theme::SPACE_12)).pt(px(pero_theme::SPACE_4)).text_size(caption).text_color(muted).child(self.t("chat.float_covered")))
                        })
                        .child(div().flex_1().min_h_0().flex().flex_col().child(self.chat.clone()))
                        .child(self.dock_header(dock, cx))
                }
            });
        let placed = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(FLOAT_INSET))
            .flex()
            .justify_center();
        if cx.reduce_motion() {
            return placed.child(window_box).into_any_element();
        }
        placed
            .child(window_box)
            .with_animation(
                SharedString::from(format!("chat-dock-{dock:?}")),
                Animation::new(pero_theme::surface_motion()).with_easing(pero_theme::spring),
                |placed, delta| placed.bottom(px(FLOAT_INSET - (1. - delta) * 16.)).opacity(delta.clamp(0., 1.)),
            )
            .into_any_element()
    }

    /// The minimized dock: one button centered above the bottom of the content.
    pub(crate) fn chat_trigger(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = pero_theme::UiAppearance::global(cx);
        let (surface, hover, border, focus, dark) =
            (ui.palette.surface, ui.palette.surface_muted, ui.palette.border, ui.palette.focus, ui.dark);
        let started = self.chat_started(cx);
        let label = self.t(if started { "chat.continue" } else { "chat.discuss" });
        let label = match self.chat_attention(cx) {
            Some(attention) => format!("{label} · {}", self.t(attention)),
            None => label.to_owned(),
        };
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(FLOAT_INSET + pero_theme::SPACE_4))
            .flex()
            .justify_center()
            .child(
                Button::new("chat-dock-trigger")
                    .relative()
                    .child(self.view_bounds.chat_dock.probe("chat-dock-trigger".into()))
                    .custom(ButtonCustomVariant::new(cx).color(surface).hover(hover).active(hover).foreground(ui.palette.text))
                    .size(px(40.))
                    .rounded_full()
                    .border_1()
                    .border_color(border)
                    .shadow(pero_theme::floating_shadow(focus, dark))
                    .icon(Icon::default().path(UiIcon::MessageCircle.path()))
                    .tooltip(label.clone())
                    .accessibility_label(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_chat_dock(ChatDockEvent::Open { started }, cx);
                    })),
            )
    }

    /// The conversation in place of the content. Its resources share the window.
    pub(crate) fn fullscreen_chat(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("workspace-chat-fullscreen")
            .key_context("ChatDockFullscreen")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .flex()
            .flex_col()
            .on_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, _, cx| {
                this.apply_chat_dock(ChatDockEvent::Escape, cx);
            }))
            .on_action(cx.listener(|this, _: &gpui_kit::base::actions::Cancel, _, cx| {
                this.apply_chat_dock(ChatDockEvent::Escape, cx);
            }))
            .child(self.chat.clone())
    }
}
