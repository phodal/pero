//! Destinations shared by the right resource column and its launcher.
use crate::assets::UiIcon;
use pero_contracts::{pane_tabs::ViewId, resource_tabs::{ResourceSubject, ResourceTabSet}};
use gpui_kit::{
    component::{
        Icon, Sizable,
        button::*,
        menu::{DropdownMenu, PopupMenuItem},
    },
    prelude::*,
    *,
};

/// Side resources column measured for the workbench titleband.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResourceColumn {
    pub width: f32,
    pub primary: ResourcePrimary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourcePrimary {
    Launcher,
    Files,
    Artifacts,
    Changes,
    Terminal,
    Desktop,
}

impl ResourcePrimary {
    pub(crate) fn of(subject: &ResourceSubject) -> Self {
        match subject {
            ResourceSubject::Files | ResourceSubject::File(_) => Self::Files,
            ResourceSubject::Artifacts | ResourceSubject::Artifact { .. } => Self::Artifacts,
            ResourceSubject::Changes => Self::Changes,
            ResourceSubject::Terminal => Self::Terminal,
            ResourceSubject::Desktop => Self::Desktop,
        }
    }

    pub(crate) fn has_toolbar(self) -> bool {
        matches!(self, Self::Files | Self::Artifacts | Self::Changes)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Launcher => "resources.new_tab",
            Self::Files => "files.title",
            Self::Artifacts => "artifacts.title",
            Self::Changes => "changes.title",
            Self::Terminal => "terminal.title",
            Self::Desktop => "linux_desktop.tab",
        }
    }

    const fn icon(self) -> &'static str {
        match self {
            Self::Launcher => "plus",
            Self::Files => "folder",
            Self::Artifacts => "box",
            Self::Changes => "git-branch",
            Self::Terminal => "terminal",
            Self::Desktop => "devices",
        }
    }
}

#[derive(Default)]
pub struct PanelTabs(Vec<ResourcePrimary>);

impl PanelTabs {
    pub fn opened(&mut self, pane: ResourcePrimary) {
        if pane != ResourcePrimary::Launcher && !self.0.contains(&pane) {
            self.0.push(pane);
        }
    }

    pub fn closed(&mut self, pane: ResourcePrimary, active: ResourcePrimary) -> ResourcePrimary {
        let index = self.0.iter().position(|entry| *entry == pane);
        if let Some(index) = index {
            self.0.remove(index);
        }
        if active == pane {
            index
                .and_then(|index| self.0.get(index))
                .or_else(|| self.0.last())
                .copied()
                .unwrap_or(ResourcePrimary::Launcher)
        } else {
            active
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Clone, Copy)]
pub enum PanelTabAction {
    Select(ResourcePrimary),
    Close(ResourcePrimary),
}

pub fn panel_tab_strip(
    tabs: &PanelTabs,
    active: ResourcePrimary,
    locale: &str,
    change: impl Fn(PanelTabAction, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let palette = &pero_theme::UiAppearance::global(cx).palette;
    let chrome = pero_theme::Chrome::from_app(cx);
    // Shorter than the content-tab control so the chip can sit in the middle
    // of the band, clear of the rule under it.
    let tab_height = chrome.control(pero_theme::CONTENT_TAB_CLOSE);
    let change = std::rc::Rc::new(change);
    let text = |key| pero_contracts::i18n::text(locale, key);
    let add = change.clone();
    div()
        .id("panel-tab-strip")
        .size_full()
        .min_w_0()
        .flex()
        .items_center()
        .py(px(pero_theme::SPACE_4))
        .gap(px(pero_theme::SPACE_4))
        .px(px(pero_theme::SPACE_8))
        .border_b_1()
        .border_color(palette.border)
        .child(
            div()
                .id("right-panel-tabs")
                .role(Role::TabList)
                .aria_label(text("resources.open_panel"))
                .h(tab_height)
                .flex_shrink_0()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(pero_theme::SPACE_4))
                .overflow_x_scroll()
                .children(
                    tabs.0
                        .iter()
                        .copied()
                        .chain(
                            (active == ResourcePrimary::Launcher)
                                .then_some(ResourcePrimary::Launcher),
                        )
                        .map(|pane| {
                            let id = pane.label();
                            let selected = active == pane;
                            let select = change.clone();
                            let close = change.clone();
                            let close_label =
                                format!("{} {}", text("resources.close_tab"), text(id));
                            div()
                                .flex()
                                .h(tab_height)
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .gap(px(pero_theme::SPACE_4))
                                .pr(px(pero_theme::SPACE_4))
                                .rounded(px(pero_theme::RADIUS_SELECTION))
                                // The chip paints the one fill. The label and the close
                                // target stay transparent on top of it.
                                .when(selected, |el| el.bg(palette.surface_muted))
                                .when(!selected, |el| {
                                    el.hover(|el| el.bg(palette.surface_hover))
                                })
                                .child(
                                    Button::new(SharedString::from(format!("right-tab-{id}")))
                                        .role(Role::Tab)
                                        .custom(
                                            ButtonCustomVariant::new(cx)
                                                .foreground(palette.text),
                                        )
                                        .toggled(selected)
                                        .small()
                                        .h(tab_height)
                                        .px(px(pero_theme::SPACE_8))
                                        .rounded(px(pero_theme::RADIUS_SELECTION))
                                        .icon(
                                            Icon::default().path(UiIcon::named(pane.icon()).path()),
                                        )
                                        .label(text(id))
                                        .accessibility_label(text(id))
                                        .on_click(move |_, _, cx| {
                                            select(PanelTabAction::Select(pane), cx)
                                        }),
                                )
                                .child(
                                    pero_theme::content_tab_close_button(
                                        SharedString::from(format!("close-right-tab-{id}")),
                                        chrome,
                                        cx,
                                    )
                                    .h(tab_height)
                                    .max_h(tab_height)
                                    .icon(Icon::default().path(UiIcon::named("x").path()))
                                    .tooltip(close_label.clone())
                                    .accessibility_label(close_label)
                                    .on_click(
                                        move |_, _, cx| close(PanelTabAction::Close(pane), cx),
                                    ),
                                )
                        }),
                ),
        )
        .when(active != ResourcePrimary::Launcher, |el| {
            el.child(
                Button::new("right-panel-new-tab")
                    .ghost()
                    .small()
                    .icon(Icon::default().path(UiIcon::named("plus").path()))
                    .tooltip(text("resources.new_tab"))
                    .accessibility_label(text("resources.new_tab"))
                    .on_click(move |_, _, cx| {
                        add(PanelTabAction::Select(ResourcePrimary::Launcher), cx)
                    }),
            )
        })
        .into_any_element()
}

pub fn panel_launcher(
    available: &[ResourcePrimary],
    locale: &str,
    choose: impl Fn(ResourcePrimary, &mut App) + 'static,
    probe: impl Fn(ResourcePrimary) -> Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let appearance = pero_theme::UiAppearance::global(cx);
    let palette = &appearance.palette;
    let choose = std::rc::Rc::new(choose);
    let menu_choice = choose.clone();
    let text = |key| pero_contracts::i18n::text(locale, key);
    div()
        .id("right-panel-launcher")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .px(px(pero_theme::SPACE_24))
        .py(px(pero_theme::SPACE_16))
        .child(
            div()
                .w_full()
                .max_w(px(432.))
                .flex()
                .flex_col()
                .gap(px(pero_theme::SPACE_12))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_muted)
                                .child(text("resources.open_views")),
                        )
                        .child(resource_menu(
                            available.iter().copied(),
                            ResourcePrimary::Launcher,
                            locale,
                            false,
                            move |pane, cx| menu_choice(pane, cx),
                        )),
                )
                .children(available.chunks(2).map(|row| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(pero_theme::SPACE_8))
                        .children(row.iter().copied().map(|pane| {
                            let choose = choose.clone();
                            let id = pane.label();
                            div().flex_1().min_w_0().child(
                                Button::new(SharedString::from(format!("launch-right-pane-{id}")))
                                    .relative()
                                    .children(probe(pane))
                                    .ghost()
                                    .w_full()
                                    .h(px(70.))
                                    .px(px(pero_theme::SPACE_12))
                                    .rounded(px(pero_theme::RADIUS_PANEL))
                                    .bg(palette.surface_muted)
                                    .accessibility_label(text(id))
                                    .child(
                                        div()
                                            .w_full()
                                            .flex()
                                            .flex_col()
                                            .items_start()
                                            .gap(px(pero_theme::SPACE_8))
                                            .child(
                                                svg()
                                                    .path(UiIcon::named(pane.icon()).path())
                                                    .size(px(18.))
                                                    .text_color(palette.text),
                                            )
                                            .child(
                                                div()
                                                    .max_w_full()
                                                    .truncate()
                                                    .text_sm()
                                                    .child(text(id)),
                                            ),
                                    )
                                    .on_click(move |_, _, cx| choose(pane, cx)),
                            )
                        }))
                        .when(row.len() == 1, |el| el.child(div().flex_1()))
                })),
        )
        .into_any_element()
}

pub fn resource_menu(
    available: impl IntoIterator<Item = ResourcePrimary>,
    selected: ResourcePrimary,
    locale: &str,
    show_current: bool,
    choose: impl Fn(ResourcePrimary, &mut App) + 'static,
) -> AnyElement {
    let text = |key| pero_contracts::i18n::text(locale, key);
    let entries = available
        .into_iter()
        .map(|view| (view, text(view.label())))
        .collect::<Vec<_>>();
    let choose = std::rc::Rc::new(choose);
    let button = Button::new("resource-panel-menu").ghost().small();
    let button = if show_current {
        button.label(text(selected.label())).dropdown_caret(true)
    } else {
        let label = text("resources.choose_panel");
        button
            .icon(Icon::default().path(UiIcon::Dots.path()))
            .tooltip(label)
            .accessibility_label(label)
            .dropdown_caret(false)
    };
    button
        .dropdown_menu_with_anchor(Anchor::BottomRight, move |mut menu, _, _| {
            for (view, label) in entries.iter().copied() {
                let choose = choose.clone();
                menu = menu.item(
                    PopupMenuItem::new(label)
                        .icon(Icon::default().path(UiIcon::named(view.icon()).path()))
                        .checked(selected == view)
                        .on_click(move |_, _, cx| choose(view, cx)),
                );
            }
            menu
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{PanelTabs, ResourcePrimary};

    fn strip() -> PanelTabs {
        let mut tabs = PanelTabs::default();
        for pane in [
            ResourcePrimary::Files,
            ResourcePrimary::Artifacts,
            ResourcePrimary::Changes,
            ResourcePrimary::Terminal,
        ] {
            tabs.opened(pane);
        }
        tabs
    }

    #[test]
    fn terminal_follows_changes_and_never_repeats() {
        let tabs = strip();
        assert_eq!(tabs.0.last(), Some(&ResourcePrimary::Terminal));
        let changes = tabs.0.iter().position(|pane| *pane == ResourcePrimary::Changes);
        let terminal = tabs.0.iter().position(|pane| *pane == ResourcePrimary::Terminal);
        assert!(changes < terminal);
        let mut tabs = tabs;
        tabs.opened(ResourcePrimary::Terminal);
        assert_eq!(tabs.0.iter().filter(|pane| **pane == ResourcePrimary::Terminal).count(), 1);
    }

    #[test]
    fn closing_the_terminal_tab_selects_the_previous_resource() {
        let mut tabs = strip();
        assert_eq!(
            tabs.closed(ResourcePrimary::Terminal, ResourcePrimary::Terminal),
            ResourcePrimary::Changes
        );
        assert!(!tabs.0.contains(&ResourcePrimary::Terminal));
    }

    #[test]
    fn closing_a_background_tab_keeps_the_active_resource() {
        let mut tabs = strip();
        assert_eq!(
            tabs.closed(ResourcePrimary::Terminal, ResourcePrimary::Files),
            ResourcePrimary::Files
        );
        assert_eq!(
            tabs.closed(ResourcePrimary::Launcher, ResourcePrimary::Files),
            ResourcePrimary::Files
        );
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ResourceTabAction {
    Select(ViewId),
    Close(ViewId),
    Pin(ViewId, bool),
    Keep(ViewId),
    Reopen,
    Launcher,
}

pub(crate) fn resource_tab_strip(
    tabs: &ResourceTabSet,
    launcher: bool,
    display: impl Fn(&ResourceSubject) -> Option<String>,
    locale: &str,
    action: impl Fn(ResourceTabAction, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let palette = &pero_theme::UiAppearance::global(cx).palette;
    let chrome = pero_theme::Chrome::from_app(cx);
    let height = chrome.control(pero_theme::CONTENT_TAB_CLOSE);
    let text = |key| pero_contracts::i18n::text(locale, key);
    let action = std::rc::Rc::new(action);
    let add = action.clone();
    let reopen = action.clone();
    div().id("resource-tab-strip").size_full().min_w_0().flex().items_center()
        .px(px(pero_theme::SPACE_8)).gap(px(pero_theme::SPACE_4))
        .border_b_1().border_color(palette.border)
        .child(div().id("resource-tabs").role(Role::TabList)
            .aria_label(text("resources.open_panel")).min_w_0().h(height)
            .flex().items_center().gap(px(pero_theme::SPACE_4)).overflow_x_scroll()
            .children(tabs.items().iter().map(|item| {
                let id = item.id;
                let primary = ResourcePrimary::of(&item.subject);
                let label = display(&item.subject).unwrap_or_else(|| match &item.subject {
                    ResourceSubject::File(path) => path.rsplit('/').next().unwrap_or(path).to_owned(),
                    ResourceSubject::Artifact { id, generation } => format!("{id} · v{generation}"),
                    _ => text(primary.label()).to_owned(),
                });
                let active = !launcher && tabs.active().is_some_and(|item| item.id == id);
                let pinned = tabs.is_pinned(id);
                let preview = tabs.preview() == Some(id);
                let select = action.clone();
                let close = action.clone();
                let menu = action.clone();
                let menu_label = text("resources.choose_panel");
                let pin_label = text(if pinned { "workspace.unpin_tab" } else { "workspace.pin_tab" });
                let keep_label = text("workspace.keep_tab");
                div().flex().flex_shrink_0().h(height).items_center()
                    .rounded(px(pero_theme::RADIUS_SELECTION))
                    .when(active, |el| el.bg(palette.surface_muted))
                    .child(Button::new(SharedString::from(format!("resource-view-{}", id.0)))
                        .role(Role::Tab).ghost().toggled(active).small().h(height)
                        .icon(Icon::default().path(UiIcon::named(if pinned { "pin" } else { primary.icon() }).path()))
                        .tooltip(label.clone()).label(label)
                        .on_click(move |_, _, cx| select(ResourceTabAction::Select(id), cx)))
                    .child(Button::new(SharedString::from(format!("resource-menu-{}", id.0)))
                        .ghost().small().h(height)
                        .icon(Icon::default().path(UiIcon::Dots.path()))
                        .accessibility_label(menu_label)
                        .dropdown_menu_with_anchor(Anchor::BottomRight, move |mut popup, _, _| {
                            let toggle = menu.clone();
                            popup = popup.item(PopupMenuItem::new(pin_label)
                                .on_click(move |_, _, cx| toggle(ResourceTabAction::Pin(id, !pinned), cx)));
                            if preview {
                                let keep = menu.clone();
                                popup = popup.item(PopupMenuItem::new(keep_label)
                                    .on_click(move |_, _, cx| keep(ResourceTabAction::Keep(id), cx)));
                            }
                            popup
                        }))
                    .when(!pinned, |el| el.child(pero_theme::content_tab_close_button(
                        SharedString::from(format!("close-resource-view-{}", id.0)), chrome, cx)
                        .h(height).max_h(height)
                        .icon(Icon::default().path(UiIcon::named("x").path()))
                        .accessibility_label(text("resources.close_tab"))
                        .on_click(move |_, _, cx| close(ResourceTabAction::Close(id), cx))))
            })))
        .child(Button::new("new-resource-view").ghost().small()
            .icon(Icon::default().path(UiIcon::named("plus").path()))
            .accessibility_label(text("resources.new_tab"))
            .on_click(move |_, _, cx| add(ResourceTabAction::Launcher, cx)))
        .when(!tabs.closed().is_empty(), |el|
            el.child(Button::new("reopen-resource-view").ghost().small()
                .icon(Icon::default().path(UiIcon::named("history").path()))
                .accessibility_label(text("shortcuts.reopen_tab"))
                .on_click(move |_, _, cx| reopen(ResourceTabAction::Reopen, cx))))
        .into_any_element()
}
