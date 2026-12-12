//! Computer Use controls project Desktop state; the Host persists the switch.
use crate::{
    app::Workbench,
    settings_view::{SettingsAction, SettingsPanel},
};
use gpui_kit::{
    component::{checkbox::Checkbox, *},
    prelude::*,
    *,
};
use pero_contracts::{
    HostEvent,
    computer_runtime::{ComputerControl, ComputerPermissionState, ComputerUseState},
};
use pero_theme::SettingMessage;

pub(super) struct PrivacyPane {
    pub name: &'static str,
    pub open: &'static str,
    pub url: &'static str,
    pub status: &'static str,
    pub granted: bool,
}

impl PrivacyPane {
    pub fn for_computer(state: Option<&ComputerUseState>) -> [Self; 2] {
        let available = state.filter(|s| s.status.available).map(|s| &s.status);
        [
            (
                "computer.accessibility",
                "computer.open_accessibility",
                "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
                available.map(|s| s.accessibility),
            ),
            (
                "computer.screen_recording",
                "computer.open_screen_recording",
                "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture",
                available.map(|s| s.screen_recording),
            ),
        ]
        .map(|(name, open, url, value)| Self {
            name,
            open,
            url,
            status: match value {
                Some(ComputerPermissionState::Granted) => "computer.granted",
                Some(ComputerPermissionState::NotDetected) => "computer.not_detected",
                Some(ComputerPermissionState::Unsupported) => "computer.unsupported",
                None if state.is_none() => "computer.checking",
                None => "computer.status_unavailable",
            },
            granted: value == Some(ComputerPermissionState::Granted),
        })
    }
}

impl Workbench {
    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn computer_failed(&mut self, error: String, cx: &mut Context<Self>) {
        use pero_contracts::computer_runtime::ComputerDriverStatus;
        self.computer = Some(ComputerUseState {
            enabled: false,
            running: false,
            status: ComputerDriverStatus {
                environment: None,
                available: false,
                accessibility: ComputerPermissionState::NotDetected,
                screen_recording: ComputerPermissionState::NotDetected,
                message: String::new(),
            },
            applications: None,
            error: Some(error),
        });
        self.sync_settings_panel(cx);
        cx.notify();
    }

    pub(crate) fn receive_computer(&mut self, event: &HostEvent, cx: &mut Context<Self>) -> bool {
        if event.kind != "computer_state" {
            return false;
        }
        if let Ok(state) = serde_json::from_value::<ComputerUseState>(event.data.clone()) {
            self.computer = Some(state);
            self.sync_settings_panel(cx);
            cx.notify();
        }
        true
    }
}

impl SettingsPanel {
    pub(crate) fn computer_control(&mut self, control: ComputerControl, cx: &mut Context<Self>) {
        self.computer_pending = true;
        cx.emit(SettingsAction::Computer(control));
        cx.notify();
    }
    pub(crate) fn computer_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = self.computer.as_ref();
        let unavailable = state.is_none_or(|state| !state.status.available);
        let enabled = state.is_some_and(|state| state.enabled);
        let running = state.is_some_and(|state| state.running);
        let toggle = Checkbox::new("computer-enable")
            .accessibility_label(self.t("computer.enable"))
            .checked(enabled)
            .disabled((unavailable && !enabled) || self.computer_pending)
            .on_click(cx.listener(|this, enabled: &bool, _, cx| {
                this.computer_control(ComputerControl::Set { enabled: *enabled }, cx)
            }));
        #[cfg(target_family = "wasm")]
        let toggle = div()
            .on_prepaint(cx.processor(|this, bounds, _, _| this.computer_toggle_bounds = bounds))
            .child(toggle);
        let mut body =
            div()
                .id("computer-settings")
                .flex()
                .flex_col()
                .child(pero_theme::settings_row(
                    self.t("computer.enable"),
                    None,
                    None,
                    toggle.into_any_element(),
                    pero_theme::Chrome::from_app(cx),
                ));
        if let Some(state) = state {
            let chrome = pero_theme::Chrome::from_app(cx);
            for pane in PrivacyPane::for_computer(Some(state)) {
                body = body.child(pero_theme::settings_row(
                    self.t(pane.name),
                    None,
                    Some(pero_theme::badge(self.t(pane.status), chrome).into_any_element()),
                    div()
                        .when(cfg!(target_os = "macos") && !pane.granted, |row| {
                            row.child(
                                pero_theme::action_button(
                                    pane.open,
                                    self.t("settings.open_system_settings"),
                                    pero_theme::ActionKind::Ghost,
                                    chrome,
                                    cx,
                                )
                                .accessibility_label(self.t(pane.open))
                                .on_click(move |_, _, cx| cx.open_url(pane.url)),
                            )
                        })
                        .into_any_element(),
                    chrome,
                ));
            }
            if unavailable && !state.status.message.is_empty() {
                body = body.child(pero_theme::settings_message(
                    state.status.message.clone(),
                    SettingMessage::Error,
                    pero_theme::Chrome::from_app(cx),
                ));
            }
            if let Some(error) = &state.error {
                body = body.child(
                    pero_theme::settings_message(
                        error.clone(),
                        SettingMessage::Error,
                        pero_theme::Chrome::from_app(cx),
                    )
                    .id("computer-error")
                    .role(Role::Alert),
                );
            }
        } else {
            body = body.child(pero_theme::settings_message(
                self.t("computer.loading"),
                SettingMessage::Status,
                pero_theme::Chrome::from_app(cx),
            ));
        }
        let mut actions = Vec::new();
        #[cfg(target_os = "macos")]
        if let Some(path) = crate::native::computer_app().filter(|path| path.is_dir()) {
            let drag_source = pero_theme::settings_status(
                "Pero Computer Use.app",
                self.t("computer.drag_badge"),
                pero_theme::Chrome::from_app(cx),
            )
            .id("computer-drag-helper");
            body = body.child(crate::native_computer_permissions::draggable(
                drag_source,
                path.clone(),
            ));
            actions.push(
                pero_theme::action_button(
                    "computer-setup",
                    self.t("computer.setup"),
                    pero_theme::ActionKind::Ghost,
                    pero_theme::Chrome::from_app(cx),
                    cx,
                )
                .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsAction::ComputerSetup)))
                .into_any_element(),
            );
            actions.push(
                pero_theme::action_button(
                    "computer-reveal-helper",
                    self.t("computer.reveal_helper"),
                    pero_theme::ActionKind::Ghost,
                    pero_theme::Chrome::from_app(cx),
                    cx,
                )
                .on_click(move |_, _, _| {
                    if let Err(error) = std::process::Command::new("/usr/bin/open")
                        .arg("-R")
                        .arg(&path)
                        .spawn()
                    {
                        eprintln!("Could not reveal Pero Computer Use: {error}");
                    }
                })
                .into_any_element(),
            );
        }
        #[cfg(target_family = "wasm")]
        actions.push(
            pero_theme::action_button(
                "computer-permissions",
                self.t("computer.permissions"),
                pero_theme::ActionKind::Ghost,
                pero_theme::Chrome::from_app(cx),
                cx,
            )
            .disabled(
                unavailable
                    || self.computer_pending
                    || state.is_some_and(|s| {
                        s.status.accessibility == ComputerPermissionState::Unsupported
                            && s.status.screen_recording == ComputerPermissionState::Unsupported
                    }),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.computer_control(ComputerControl::Permissions {}, cx)
            }))
            .into_any_element(),
        );
        actions.extend([pero_theme::action_button(
            "computer-refresh",
            self.t("computer.refresh"),
            pero_theme::ActionKind::Ghost,
            pero_theme::Chrome::from_app(cx),
            cx,
        )
        .disabled(self.computer_pending)
        .on_click(cx.listener(|this, _, _, cx| this.computer_control(ComputerControl::Get {}, cx)))
        .into_any_element()]);
        if enabled || running {
            actions.push(
                pero_theme::action_button(
                    "computer-stop",
                    self.t("computer.stop"),
                    pero_theme::ActionKind::Ghost,
                    pero_theme::Chrome::from_app(cx),
                    cx,
                )
                .on_click(
                    cx.listener(|this, _, _, cx| {
                        this.computer_control(ComputerControl::Stop {}, cx)
                    }),
                )
                .into_any_element(),
            );
        }
        let mut help: Vec<SharedString> = vec![
            self.t("computer.hint").into(),
            self.t("computer.application_hint").into(),
        ];
        if let Some(state) =
            state.filter(|state| state.status.available && !state.status.message.is_empty())
        {
            help.push(state.status.message.clone().into());
        }
        #[cfg(any(target_family = "wasm", target_os = "macos"))]
        help.push(self.t("computer.stop_hint").into());
        #[cfg(target_os = "macos")]
        {
            if crate::native::computer_app().is_some_and(|path| path.is_dir()) {
                help.push(self.t("computer.drag_help").into());
            }
            help.push(self.t("computer.appshot_hint").into());
        }
        actions.push(
            crate::settings_controls::settings_help(
                "computer-setup-help",
                self.t("settings.setup_help"),
                help,
                self.t("settings.dismiss"),
                cx,
            )
            .into_any_element(),
        );
        let chrome = pero_theme::Chrome::from_app(cx);
        let controls = pero_theme::settings_panel(
            body.child(pero_theme::settings_actions(actions, chrome))
                .into_any_element(),
            chrome,
        );
        let mut body = div().flex().flex_col().gap(px(12.)).child(controls);
        if let Some(applications) = state.and_then(|state| state.applications.as_ref()) {
            let mut rows = Vec::new();
            if applications.is_empty() {
                rows.push(
                    pero_theme::settings_status(
                        self.t("computer.application_access"),
                        self.t("computer.application_empty"),
                        pero_theme::Chrome::from_app(cx),
                    )
                    .into_any_element(),
                );
            }
            for application in applications {
                let application_id = application.application_id.clone();
                rows.push(
                    pero_theme::settings_check(
                        application.name.clone(),
                        Some(application_id.as_str().to_owned().into()),
                        Checkbox::new(SharedString::from(format!(
                            "computer-app-{}",
                            application_id.as_str()
                        )))
                        .label(application.name.clone())
                        .checked(application.allowed)
                        .disabled(self.computer_pending)
                        .on_click(cx.listener(move |this, allowed: &bool, _, cx| {
                            this.computer_control(
                                ComputerControl::SetApplication {
                                    application_id: application_id.clone(),
                                    allowed: *allowed,
                                },
                                cx,
                            );
                        }))
                        .into_any_element(),
                        pero_theme::Chrome::from_app(cx),
                    )
                    .into_any_element(),
                );
            }
            body = body.child(pero_theme::settings_panel(
                pero_theme::settings_group(
                    (!applications.is_empty())
                        .then(|| self.t("computer.application_access").into()),
                    rows,
                    chrome,
                )
                .into_any_element(),
                chrome,
            ));
        }
        body.into_any_element()
    }
}
