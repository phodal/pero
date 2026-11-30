use crate::{
    app::{Workbench, request_locale},
    workspace::WorkbenchPage,
};
use gpui_kit::{
    component::{
        menu::{DropdownMenu, PopupMenuItem},
        *,
    },
    prelude::*,
    *,
};
use pero_contracts::workbench::{Appearance, WorkbenchPreferences};
use serde_json::json;

#[derive(Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PreferenceSaveState {
    #[default]
    Idle,
    Saving,
    Saved,
}

impl Workbench {
    pub(crate) fn save_preferences(
        &mut self,
        preferences: WorkbenchPreferences,
        cx: &mut Context<Self>,
    ) {
        self.error = None;
        self.preferences_status = PreferenceSaveState::Saving;
        self.command(
            json!({"method":"settings.workbench","preferences":preferences}),
            cx,
        );
        self.sync_settings_panel(cx);
    }

    pub(crate) fn settings_menu(&self, icon_only: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let workbench = cx.entity().downgrade();
        let menu_owner = workbench.clone();
        let locale = self.locale.clone();
        let preferences = self.preferences.clone();
        let t = |key| self.t(key).to_string();
        let identity = self.remote.data["identity"]["name"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let host = self.remote.data["connection"]["url"]
            .as_str()
            .unwrap_or("")
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_end_matches('/')
            .to_string();
        let account_label = if identity.is_empty() {
            t("nav.sign_in")
        } else {
            identity.clone()
        };
        let all = t("settings.all");
        let appearance = format!(
            "{} · {}",
            t("settings.appearance"),
            t(preferences.appearance.label_key())
        );
        let language = format!(
            "{} · {}",
            t("menu.language"),
            if locale == "en" {
                "English"
            } else {
                "简体中文"
            }
        );
        let appearance_choices = [Appearance::Light, Appearance::Dark, Appearance::System]
            .map(|mode| (mode, t(mode.label_key())));
        let label = t("settings.title");
        let accessible = format!("{label} · {account_label}");
        let chrome = pero_theme::Chrome::from_app(cx);
        let icon = || Icon::default().path("icons/settings.svg");
        let button = if icon_only {
            pero_theme::ghost_icon_button("sidebar-settings", chrome, cx)
                .tooltip(accessible.clone())
                .icon(icon())
                .cursor_pointer()
        } else {
            pero_theme::sidebar_menu_button(
                "sidebar-settings",
                label.clone(),
                Some(account_label.clone().into()),
                icon(),
                false,
                chrome,
                cx,
            )
        };
        let menu = button
            .accessibility_label(accessible)
            .dropdown_caret(false)
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, window, cx| {
                // Let Kit measure the labels, icons and submenu arrows. A fixed
                // account-menu minimum wastes space for these short preferences.
                // The account action stays above appearance so upward keyboard
                // navigation from the last item still reaches appearance in three steps.
                let mut menu = menu.check_side(Side::Right);
                let target = workbench.clone();
                let account_label = account_label.clone();
                let account_host = host.clone();
                let account = if account_host.is_empty() {
                    PopupMenuItem::new(account_label)
                } else {
                    let title = account_label.clone();
                    PopupMenuItem::element(move |_window, cx| {
                        let chrome = pero_theme::Chrome::from_app(cx);
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(div().whitespace_nowrap().child(title.clone()))
                            .child(div().flex_1())
                            .child(
                                div()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(chrome.text(pero_theme::TYPE_CAPTION))
                                    .text_color(chrome.palette.text_muted)
                                    .child(account_host.clone()),
                            )
                    })
                };
                menu = menu.item(
                    account
                        .icon(Icon::default().path("icons/brand-github.svg"))
                        .on_click(move |_, window, cx| {
                            let _ = target.update(cx, |this, cx| {
                                this.show_settings_page(WorkbenchPage::Connections, window, cx);
                            });
                        }),
                );
                menu = menu.separator();
                let target = workbench.clone();
                let saved = preferences.clone();
                let appearance_choices = appearance_choices.clone();
                menu = menu.submenu_with_icon(Some(Icon::default().path("icons/sun.svg")), appearance.clone(), window, cx, move |menu, _, _| {
                    appearance_choices.iter().fold(menu, |menu, (mode, label)| {
                        let target = target.clone();
                        let mut next = saved.clone();
                        next.appearance = *mode;
                        menu.item(
                            PopupMenuItem::new(label.clone())
                                .checked(saved.appearance == *mode)
                                .on_click(move |_, _, cx| {
                                    let _ = target.update(cx, |this, cx| {
                                        this.save_preferences(next.clone(), cx)
                                    });
                                }),
                        )
                    })
                });
                let target = workbench.clone();
                let selected_locale = locale.clone();
                menu = menu.submenu_with_icon(Some(Icon::default().path("icons/languages.svg")), language.clone(), window, cx, move |menu, _, _| {
                    [("zh-CN", "简体中文"), ("en", "English")].into_iter().fold(
                        menu,
                        |menu, (value, label)| {
                            let target = target.clone();
                            menu.item(
                                PopupMenuItem::new(label)
                                    .checked(selected_locale == value)
                                    .on_click(move |_, _, cx| {
                                        if request_locale(value).is_err() {
                                            let _ = target.update(cx, |this, cx| {
                                                this.error = Some("error.preferences".into());
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                        },
                    )
                });
                let target = workbench.clone();
                menu.separator().item(
                    PopupMenuItem::new(all.clone())
                        .icon(Icon::default().path("icons/settings.svg"))
                        .on_click(move |_, window, cx| {
                            let _ = target.update(cx, |this, cx| {
                                this.open_settings(window, cx);
                                cx.notify();
                            });
                        }),
                )
            })
            .on_open_change(move |open, _, cx| {
                let _ = menu_owner.update(cx, |this, cx| {
                    this.settings_menu_open = *open;
                    cx.notify();
                });
            });
        if icon_only {
            menu.into_any_element()
        } else {
            pero_theme::sidebar_hover_row("sidebar-settings-hover", chrome, menu).into_any_element()
        }
    }
}
