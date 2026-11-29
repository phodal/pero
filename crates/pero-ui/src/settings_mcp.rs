//! Settings edits only the Host-owned, secret-free MCP configuration projection.
use crate::{
    app::Workbench,
    settings_view::{SettingsAction, SettingsPanel},
};
use gpui_kit::{
    component::{
        button::*,
        input::{Input, InputState, Textarea, TextareaState},
        menu::{DropdownMenu, PopupMenuItem},
        *,
    },
    prelude::*,
    *,
};
use pero_chat_ui::conversation::AgentChoice;
use pero_contracts::{
    HostEvent,
    mcp::{
        McpConfiguration, McpServerConfig, McpSettingsProjection, McpToolDecision,
        McpToolPolicy, McpTransport,
    },
    mcp_runtime::{McpRuntimeSession, McpRuntimeStatus, McpSessionPresentation},
};
use pero_theme::SettingMessage;
use serde_json::json;

pub(crate) struct McpEditor {
    pub agents: Vec<AgentChoice>,
    agent: Option<String>,
    config: Option<McpConfiguration>,
    sessions: Vec<McpRuntimeSession>,
    live_during_request: std::collections::HashSet<String>,
    request: Option<String>,
    serial: u64,
    saving: bool,
    needs_reload: bool,
    error: Option<String>,
    saved: bool,
    editing: bool,
    selected: Option<usize>,
    http: bool,
    inputs: [Entity<InputState>; 3],
    import: Entity<TextareaState>,
    importing: bool,
    policy_default: Option<McpToolDecision>,
    policy_tools: Entity<TextareaState>,
    controls: std::rc::Rc<std::cell::RefCell<std::collections::BTreeMap<String, Bounds<Pixels>>>>,
    confirm: Option<(usize, bool)>, // true: enable with saved permissions; false: remove
}
impl McpEditor {
    pub fn new(window: &mut Window, cx: &mut Context<SettingsPanel>) -> Self {
        Self {
            agents: vec![],
            agent: None,
            config: None,
            sessions: vec![],
            live_during_request: Default::default(),
            request: None,
            serial: 0,
            saving: false,
            needs_reload: false,
            error: None,
            saved: false,
            editing: false,
            selected: None,
            http: false,
            import: cx.new(|cx| TextareaState::new(window, cx)),
            importing: false,
            policy_default: None,
            policy_tools: cx.new(|cx| TextareaState::new(window, cx)),
            controls: Default::default(),
            inputs: std::array::from_fn(|_| cx.new(|cx| InputState::new(window, cx))),
            confirm: None,
        }
    }
    fn measured(&self, key: String, button: impl IntoElement) -> Div {
        let controls = self.controls.clone();
        // Observe the button-sized wrapper, not a percentage-sized canvas inside
        // Button's label container. Diagnostics must not enter intrinsic sizing.
        div()
            .flex()
            .flex_none()
            .self_start()
            .on_prepaint(move |bounds, _, _| {
                controls.borrow_mut().insert(key.clone(), bounds);
            })
            .child(button)
    }
    #[cfg(target_family = "wasm")]
    pub fn snapshot(&self, cx: &App) -> serde_json::Value {
        json!({"controls":self.controls.borrow().iter().map(|(key,b)| (key.clone(),json!({"x":f32::from(b.origin.x),"y":f32::from(b.origin.y),"width":f32::from(b.size.width),"height":f32::from(b.size.height)}))).collect::<std::collections::BTreeMap<_,_>>(),"agent":self.agent,"config":self.config,"sessions":self.sessions,"pending":self.request.is_some(),"request_id":self.request,"saving":self.saving,"needs_reload":self.needs_reload,
            "error":self.error,"saved":self.saved,"editing":self.editing,"selected":self.selected,"http":self.http,"confirm":self.confirm,
            "policy_default":self.policy_default,"importing":self.importing,"inputs":self.inputs.iter().map(|input| {let input=input.read(cx);let b=input.input_bounds();json!({"value":input.value().as_ref(),"x":f32::from(b.origin.x),"y":f32::from(b.origin.y),"width":f32::from(b.size.width),"height":f32::from(b.size.height)})}).chain(std::iter::once({let input=self.import.read(cx);let b=input.input_bounds();json!({"value":input.value().as_ref(),"x":f32::from(b.origin.x),"y":f32::from(b.origin.y),"width":f32::from(b.size.width),"height":f32::from(b.size.height)})})).chain(std::iter::once({let input=self.policy_tools.read(cx);let b=input.input_bounds();json!({"value":input.value().as_ref(),"x":f32::from(b.origin.x),"y":f32::from(b.origin.y),"width":f32::from(b.size.width),"height":f32::from(b.size.height)})})).collect::<Vec<_>>()})
    }
}
impl Workbench {
    pub(crate) fn receive_mcp(&mut self, event: &HostEvent, cx: &mut Context<Self>) -> bool {
        #[cfg(all(feature = "native", not(target_family = "wasm")))]
        self.observe_mcp_app(event, cx);
        if event.kind == "agents" {
            if let (Some(panel), Ok(agents)) = (
                &self.settings_panel,
                serde_json::from_value::<Vec<AgentChoice>>(event.data.clone()),
            ) {
                panel.update(cx, |panel, cx| {
                    panel.mcp.agents = agents;
                    panel.mcp_select_first(cx);
                    cx.notify();
                });
            }
        }
        if event.kind == "mcp_runtime" {
            if let (Some(panel), Ok(session)) = (&self.settings_panel,
                serde_json::from_value::<McpRuntimeSession>(event.data.clone())) {
                panel.update(cx, |panel, cx| {
                    if panel.mcp.agent.as_deref() != Some(session.agent_id.as_str()) { return; }
                    if panel.mcp.request.is_some() {
                        panel.mcp.live_during_request.insert(session.thread_id.clone());
                    }
                    if let Some(current) = panel.mcp.sessions.iter_mut().find(|s| s.thread_id == session.thread_id) {
                        if !session.can_replace(current) { return; }
                        *current = session;
                    } else {
                        panel.mcp.sessions.push(session);
                    }
                    cx.notify();
                });
            }
            // The shared Chat also presents live tool failures and recovery.
            return false;
        }
        if matches!(event.kind.as_str(), "error" | "disconnected") {
            if let Some(panel) = &self.settings_panel {
                panel.update(cx, |panel, cx| {
                    let state = &mut panel.mcp;
                    if event.kind == "disconnected" { state.sessions.clear(); }
                    let interrupted = if event.kind == "disconnected" {
                        state.agent.is_some()
                    } else {
                        state.request.is_some() && state.request == event.request_id
                    };
                    if interrupted {
                        // A transport error does not establish whether a write committed.
                        // Keep the draft, but require an explicit reload before another write.
                        state.error = Some(if state.saving
                            || state.error.as_deref() == Some("mcp.error.interrupted_save")
                        {
                            "mcp.error.interrupted_save"
                        } else {
                            "mcp.error.interrupted"
                        }.into());
                        state.request = None;
                        state.saving = false;
                        state.saved = false;
                        state.needs_reload = true;
                        cx.notify();
                    }
                });
            }
        }
        if !matches!(event.kind.as_str(), "mcp_settings" | "mcp_settings_error") {
            return false;
        }
        if let Some(panel) = &self.settings_panel {
            panel.update(cx, |panel, cx| {
                let state = &mut panel.mcp;
                if state.request.is_none()
                    || state.agent.as_deref() != event.data["agent_id"].as_str()
                    || state.request.as_deref() != event.request_id.as_deref()
                {
                    return;
                }
                state.request = None;
                if event.kind == "mcp_settings_error" {
                    state.error = Some(format!(
                        "mcp.error.{}",
                        event.data["reason"].as_str().unwrap_or("unavailable")
                    ));
                } else {
                    match serde_json::from_value::<McpSettingsProjection>(event.data.clone()) {
                        Ok(config) => {
                            // A settings reply may have been captured before an already
                            // delivered live observation. Retain only those newer views.
                            let mut sessions = config.sessions;
                            for session in state.sessions.drain(..).filter(|s| state.live_during_request.contains(&s.thread_id)) {
                                if sessions.iter().any(|current| current.thread_id == session.thread_id && !session.can_replace(current)) { continue; }
                                sessions.retain(|s| s.thread_id != session.thread_id);
                                sessions.push(session);
                            }
                            sessions.sort_by(|a, b| a.thread_id.cmp(&b.thread_id));
                            state.sessions = sessions;
                            state.live_during_request.clear();
                            state.config = Some(McpConfiguration {
                                revision: config.revision,
                                servers: config.servers,
                            });
                            state.error = None;
                            state.needs_reload = false;
                            state.saved = state.saving;
                            if state.saving {
                                state.editing = false;
                                state.importing = false;
                                state.confirm = None;
                            }
                        }
                        Err(_) => state.error = Some("mcp.error.unavailable".into()),
                    }
                }
                state.saving = false;
                cx.notify();
            });
        }
        true
    }
}
impl SettingsPanel {
    pub(crate) fn mcp_select_first(&mut self, cx: &mut Context<Self>) {
        if self.mcp.agent.is_none() {
            self.mcp.agent = self.mcp.agents.first().map(|a| a.id.clone());
            if self.mcp.agent.is_some() {
                self.mcp_load(cx);
            }
        }
    }
    fn mcp_load(&mut self, cx: &mut Context<Self>) {
        self.mcp.confirm = None;
        self.mcp.selected = None;
        self.mcp.editing = false;
        self.mcp.importing = false;
        self.mcp.serial += 1;
        let id = format!("mcp-settings-{}", self.mcp.serial);
        self.mcp.request = Some(id.clone());
        self.mcp.live_during_request.clear();
        self.mcp.error = None;
        self.mcp.saved = false;
        cx.emit(SettingsAction::Mcp(
            json!({"method":"settings.mcp.get","request_id":id,"agent_id":self.mcp.agent}),
        ));
        cx.notify();
    }
    fn mcp_save(&mut self, servers: Vec<McpServerConfig>, cx: &mut Context<Self>) {
        if self.mcp.needs_reload {
            return;
        }
        let Some(config) = &self.mcp.config else {
            return;
        };
        self.mcp.serial += 1;
        let id = format!("mcp-settings-{}", self.mcp.serial);
        self.mcp.request = Some(id.clone());
        self.mcp.live_during_request.clear();
        self.mcp.saving = true;
        self.mcp.error = None;
        self.mcp.saved = false;
        cx.emit(SettingsAction::Mcp(json!({"method":"settings.mcp.set","request_id":id,"agent_id":self.mcp.agent,"revision":config.revision,"servers":servers})));
        cx.notify();
    }
    fn mcp_edit(&mut self, selected: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let server = selected.and_then(|i| self.mcp.config.as_ref()?.servers.get(i));
        let (name, endpoint, args, http) = match server {
            Some(server) => match &server.transport {
                McpTransport::Stdio { command, args } => (
                    server.name.clone(),
                    command.clone(),
                    serde_json::to_string(args).unwrap(),
                    false,
                ),
                McpTransport::Http { url } => (server.name.clone(), url.clone(), "[]".into(), true),
            },
            None => (String::new(), String::new(), "[]".into(), false),
        };
        self.mcp.policy_default = server.and_then(|s| s.tool_policy.as_ref().map(|p| p.default));
        let tools = server
            .and_then(|s| s.tool_policy.as_ref())
            .map(|p| serde_json::to_string_pretty(&p.tools).unwrap())
            .unwrap_or_else(|| "{}".into());
        self.mcp.policy_tools.update(cx, |input, cx| input.set_value(tools, window, cx));
        self.mcp.selected = selected;
        self.mcp.http = http;
        self.mcp.editing = true;
        self.mcp.confirm = None;
        self.mcp.saved = false;
        for (input, value) in self.mcp.inputs.iter().zip([name, endpoint, args]) {
            input.update(cx, |input, cx| input.set_value(value, window, cx));
        }
        self.mcp.inputs[0].update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }
    fn mcp_submit(&mut self, cx: &mut Context<Self>) {
        let value = |i: usize| self.mcp.inputs[i].read(cx).value().to_string();
        let transport = if self.mcp.http {
            McpTransport::Http { url: value(1) }
        } else {
            let Ok(args) = serde_json::from_str::<Vec<String>>(&value(2)) else {
                self.mcp.error = Some("mcp.error.args".into());
                cx.notify();
                return;
            };
            McpTransport::Stdio {
                command: value(1),
                args,
            }
        };
        let tool_policy = if let Some(default) = self.mcp.policy_default {
            let Ok(tools) = serde_json::from_str(&self.mcp.policy_tools.read(cx).value()) else {
                self.mcp.error = Some("mcp.error.policy".into());
                cx.notify();
                return;
            };
            Some(McpToolPolicy { default, tools })
        } else {
            None
        };
        let mut servers = self.mcp.config.as_ref().unwrap().servers.clone();
        // Edits are disabled again: changed endpoints must receive a fresh explicit grant.
        let server = McpServerConfig {
            name: value(0),
            enabled: false,
            transport,
            tool_policy,
        };
        if let Some(i) = self.mcp.selected {
            servers[i] = server;
        } else {
            servers.push(server);
        }
        self.mcp_save(servers, cx);
    }
    // Render each form independently: one monolithic builder reserved 767,856 bytes
    // of debug-Wasm stack even for the empty state and trapped on first render.
    pub(crate) fn mcp_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        self.mcp.controls.borrow_mut().clear();
        let busy = self.mcp.request.is_some();
        let mut body = div()
            .id("mcp-settings")
            .flex()
            .flex_col()
            .min_w_0()
            .child(pero_theme::settings_row(
                self.t("mcp.agent"),
                None,
                None,
                div().flex().items_center().gap(px(4.))
                    .child(self.mcp_agent_controls(cx))
                    .child(crate::settings_controls::settings_help(
                        "mcp-settings-help",
                        self.t("settings.about"),
                        [self.t("mcp.new_sessions").into(), self.t("mcp.internal").into()],
                        self.t("settings.dismiss"),
                        cx,
                    ))
                    .into_any_element(),
                pero_theme::Chrome::from_app(cx),
            ));
        if let Some(error) = &self.mcp.error {
            body = body.child(
                pero_theme::settings_message(self.t(error), SettingMessage::Error, pero_theme::Chrome::from_app(cx))
                    .id("mcp-error")
                    .role(Role::Alert),
            );
        }
        if busy {
            body = body.child(pero_theme::settings_message(
                self.t(if self.mcp.saving {
                    "settings.saving"
                } else {
                    "mcp.loading"
                }),
                SettingMessage::Status,
                pero_theme::Chrome::from_app(cx),
            ));
        }
        if self.mcp.saved {
            body = body.child(pero_theme::settings_message(
                self.t("mcp.saved"),
                SettingMessage::Success,
                pero_theme::Chrome::from_app(cx),
            ));
        }
        if let Some(config) = &self.mcp.config {
            if config.servers.is_empty() {
                body = body.child(pero_theme::settings_message(
                    self.t("mcp.empty"),
                    SettingMessage::Help,
                    pero_theme::Chrome::from_app(cx),
                ));
            }
            for (index, server) in config.servers.iter().enumerate() {
                body = body.child(self.mcp_server_row(index, server, cx));
            }
            if self.mcp.importing {
                body = body.child(self.mcp_import_form(cx));
            } else if !self.mcp.editing {
                body = body.child(pero_theme::settings_actions(
                    [
                        self.mcp.measured(
                            "mcp-add".into(),
                            Button::new("mcp-add")
                                .small()
                                .outline()
                                .label(self.t("mcp.add"))
                                .disabled(busy || self.mcp.needs_reload)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.mcp_edit(None, window, cx)
                                })),
                        )
                        .into_any_element(),
                        self.mcp.measured(
                            "mcp-import".into(),
                            Button::new("mcp-import")
                                .small()
                                .ghost()
                                .label(self.t("mcp.import"))
                                .disabled(busy || self.mcp.needs_reload)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.mcp.importing = true;
                                    this.mcp.confirm = None;
                                    this.mcp
                                        .import
                                        .update(cx, |input, cx| input.focus(window, cx));
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                    ],
                    pero_theme::Chrome::from_app(cx),
                ));
            } else {
                body = body.child(self.mcp_editor(cx));
            }
        }
        let sessions = self.mcp_runtime_sessions(cx);
        let chrome = pero_theme::Chrome::from_app(cx);
        div().flex().flex_col().gap(px(12.))
            .child(pero_theme::settings_panel(body.into_any_element(), chrome))
            .child(pero_theme::settings_panel(sessions, chrome))
            .into_any_element()
    }
    fn mcp_runtime_sessions(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = pero_theme::Chrome::from_app(cx);
        if self.mcp.sessions.is_empty() {
            return pero_theme::settings_status(self.t("mcp.runtime.title"), self.t("mcp.runtime.empty"), chrome)
                .id("mcp-runtime-sessions").into_any_element();
        }
        let mut section = div().id("mcp-runtime-sessions").flex().flex_col().min_w_0()
            .child(pero_theme::settings_row(self.t("mcp.runtime.title"), None, None, div().into_any_element(), chrome));
        for (index, session) in self.mcp.sessions.iter().enumerate() {
            let revision = format!("{} {} — {} {}", self.t("mcp.runtime.session"), session.thread_id,
                self.t("mcp.runtime.revision"), session.revision);
            section = section.child(pero_theme::settings_message(revision, SettingMessage::Status, chrome)
                .id(("mcp-runtime-session", index)));
            if self.mcp.config.as_ref().is_some_and(|c| c.revision != session.revision) {
                section = section.child(pero_theme::settings_message(
                    self.t("mcp.runtime.previous_config"), SettingMessage::Help, chrome));
            }
            let presentation = session.presentation();
            match presentation {
                McpSessionPresentation::Closed | McpSessionPresentation::Unobservable => {
                    let key = if presentation == McpSessionPresentation::Closed { "mcp.runtime.closed" } else { "mcp.runtime.unobservable" };
                    section = section.child(pero_theme::settings_message(self.t(key), SettingMessage::Help, chrome));
                    continue;
                }
                McpSessionPresentation::Starting => {
                    section = section.child(pero_theme::settings_message(
                        self.t("mcp.runtime.connecting"), SettingMessage::Status, chrome));
                }
                McpSessionPresentation::Ready if session.servers.is_empty() => {
                    section = section.child(pero_theme::settings_message(
                        self.t("mcp.runtime.no_servers"), SettingMessage::Help, chrome));
                }
                McpSessionPresentation::Ready => {}
            }
            for server in &session.servers {
                let key = match server.status {
                    McpRuntimeStatus::Connecting => "mcp.runtime.connecting",
                    McpRuntimeStatus::Connected => "mcp.runtime.connected",
                    McpRuntimeStatus::Disconnected => "mcp.runtime.disconnected",
                    McpRuntimeStatus::Error => "mcp.runtime.error",
                    McpRuntimeStatus::Closed => "mcp.runtime.closed",
                };
                section = section.child(pero_theme::settings_message(
                    format!("{} — {}", server.server, self.t(key)), SettingMessage::Status, chrome));
                if server.status == McpRuntimeStatus::Connected {
                    let tools = if server.tools.is_empty() { self.t("mcp.runtime.no_tools").to_string() }
                        else { format!("{}: {}", self.t("mcp.runtime.tools"), server.tools.join(", ")) };
                    section = section.child(pero_theme::settings_message(tools, SettingMessage::Help, chrome));
                }
            }
        }
        section.into_any_element()
    }
    fn mcp_agent_controls(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.mcp.request.is_some();
        let target = cx.entity().downgrade();
        let agents = self.mcp.agents.clone();
        let selected = self.mcp.agent.clone();
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .items_center()
            .child(
                self.mcp.measured(
                    "mcp-agent".into(),
                    Button::new("mcp-agent")
                        .small()
                        .outline()
                        .label(
                            self.mcp
                                .agents
                                .iter()
                                .find(|a| Some(&a.id) == self.mcp.agent.as_ref())
                                .map(|a| a.name.clone())
                                .unwrap_or_else(|| self.t("mcp.no_agents").into()),
                        )
                        .disabled(busy || self.mcp.editing || self.mcp.importing)
                        .dropdown_caret(false)
                        .dropdown_menu(move |menu, _, _| {
                            agents.iter().fold(menu, |menu, agent| {
                                let target = target.clone();
                                let id = agent.id.clone();
                                menu.item(
                                    PopupMenuItem::new(agent.name.clone())
                                        .checked(selected.as_ref() == Some(&agent.id))
                                        .on_click(move |_, _, cx| {
                                            let _ = target.update(cx, |this, cx| {
                                                this.mcp.agent = Some(id.clone());
                                                this.mcp.config = None;
                                                this.mcp.sessions.clear();
                                                this.mcp.confirm = None;
                                                this.mcp_load(cx);
                                            });
                                        }),
                                )
                            })
                        }),
                ),
            )
            .child(
                self.mcp.measured(
                    "mcp-refresh".into(),
                    Button::new("mcp-refresh")
                        .small()
                        .ghost()
                        .label(self.t("mcp.refresh"))
                        .disabled(
                            busy || self.mcp.agent.is_none()
                                || self.mcp.editing
                                || self.mcp.importing,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.mcp_load(cx))),
                ),
            )
            .into_any_element()
    }
    fn mcp_server_row(
        &self,
        index: usize,
        server: &McpServerConfig,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let busy = self.mcp.request.is_some();
        let label = format!(
            "{} — {}",
            server.name,
            self.t(if server.enabled {
                "mcp.enabled"
            } else {
                "mcp.disabled"
            })
        );
        pero_theme::settings_row(
            label,
            None,
            None,
            div().flex().flex_wrap().gap(px(8.)).child(
                self.mcp.measured(
                    format!("mcp-edit-{index}"),
                    Button::new(("mcp-edit", index))
                        .small()
                        .ghost()
                        .label(self.t("mcp.edit"))
                        .disabled(busy || self.mcp.needs_reload || self.mcp.editing || self.mcp.importing)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.mcp_edit(Some(index), window, cx)
                        })),
                ),
            )
            .child(
                self.mcp.measured(
                    format!("mcp-toggle-{index}"),
                    Button::new(("mcp-toggle", index))
                        .small()
                        .outline()
                        .label(self.t(if server.enabled {
                            "mcp.disable"
                        } else {
                            "mcp.enable"
                        }))
                        .disabled(busy || self.mcp.needs_reload || self.mcp.editing || self.mcp.importing)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let mut servers = this.mcp.config.as_ref().unwrap().servers.clone();
                            if servers[index].enabled {
                                servers[index].enabled = false;
                                this.mcp_save(servers, cx);
                            } else {
                                this.open_mcp_confirmation(index, true, window, cx);
                            }
                        })),
                ),
            )
            .child(
                self.mcp.measured(
                    format!("mcp-remove-{index}"),
                    Button::new(("mcp-remove", index))
                        .small()
                        .ghost()
                        .label(self.t("mcp.remove"))
                        .disabled(busy || self.mcp.needs_reload || self.mcp.editing || self.mcp.importing)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_mcp_confirmation(index, false, window, cx);
                        })),
                ),
            )
            .into_any_element(),
            pero_theme::Chrome::from_app(cx),
        )
        .id(("mcp-server", index))
        .into_any_element()
    }
    fn open_mcp_confirmation(&mut self, index: usize, enable: bool, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::WindowExt;
        let Some(server) = self.mcp.config.as_ref().and_then(|c| c.servers.get(index)) else { return };
        let title = server.name.clone();
        self.mcp.confirm = Some((index, enable));
        let panel = cx.entity().downgrade();
        window.open_dialog(cx, move |dialog, _, cx| {
            let content = panel.update(cx, |this, cx| {
                (this.mcp.confirm == Some((index, enable))).then(|| this.mcp_confirmation(index, enable, cx))
            }).ok().flatten();
            let panel = panel.clone();
            pero_theme::settings_dialog_frame(dialog, pero_theme::Chrome::from_app(cx))
                .w(px(440.)).title(title.clone())
                .when_some(content, |dialog, (message, actions)| dialog.child(message).footer(actions))
                .on_cancel(move |_, _, cx| {
                    let _ = panel.update(cx, |this, cx| { this.mcp.confirm = None; cx.notify(); });
                    true
                })
        });
    }
    fn mcp_confirmation(&self, index: usize, enable: bool, cx: &mut Context<Self>) -> (Div, Div) {
        let busy = self.mcp.request.is_some();
        let policy = self.mcp.config.as_ref().is_some_and(|c| c.servers.get(index).is_some_and(|server| server.tool_policy.is_some()));
        let chrome = pero_theme::Chrome::from_app(cx);
        let message = div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t(if enable {
            if policy { "mcp.policy.grant" } else { "mcp.grant" }
        } else {
            "mcp.remove_confirm"
        }));
        let actions = pero_theme::settings_dialog_actions([
            self.mcp.measured(
                "mcp-cancel-confirm".into(),
                Button::new("mcp-cancel-confirm").small().ghost().label(self.t("mcp.cancel"))
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.mcp.confirm = None;
                        window.close_dialog(cx);
                        cx.notify();
                    })),
            ).into_any_element(),
            self.mcp.measured(
                "mcp-confirm".into(),
                pero_theme::action_button(
                    "mcp-confirm",
                    self.t(if enable {
                        if policy { "mcp.policy.enable" } else { "mcp.grant_enable" }
                    } else { "mcp.remove" }),
                    if enable { pero_theme::ActionKind::Primary } else { pero_theme::ActionKind::Danger },
                    chrome, cx,
                )
                .disabled(busy || self.mcp.needs_reload)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let Some(mut servers) = this.mcp.config.as_ref().map(|config| config.servers.clone()) else { return };
                    if index >= servers.len() { return; }
                    if enable {
                        servers[index].enabled = true;
                    } else {
                        servers.remove(index);
                    }
                    this.mcp.confirm = None;
                    this.mcp_save(servers, cx);
                    window.close_dialog(cx);
                })),
            ).into_any_element(),
        ], chrome);
        (message, actions)
    }
    fn mcp_import_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.mcp.request.is_some();
        div()
            .flex()
            .flex_col()
            .child(pero_theme::settings_field(
                self.t("mcp.import"),
                Some(self.t("mcp.import_hint").into()),
                Textarea::new(&self.mcp.import)
                    .aria_label(self.t("mcp.import"))
                    .h(px(96.))
                    .disabled(busy)
                    .into_any_element(),
                pero_theme::Chrome::from_app(cx),
            ))
            .child(pero_theme::settings_actions(
                [
                    self.mcp
                        .measured(
                            "mcp-import-save".into(),
                            Button::new("mcp-import-save")
                                .small()
                                .primary()
                                .label(self.t("mcp.import_save"))
                                .disabled(busy || self.mcp.needs_reload)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    match serde_json::from_str::<Vec<McpServerConfig>>(
                                        this.mcp.import.read(cx).value().as_ref(),
                                    ) {
                                        Ok(mut added) => {
                                            for server in &mut added {
                                                server.enabled = false;
                                            }
                                            let mut servers =
                                                this.mcp.config.as_ref().unwrap().servers.clone();
                                            servers.extend(added);
                                            this.mcp_save(servers, cx);
                                        }
                                        Err(_) => {
                                            this.mcp.error = Some("mcp.error.import".into());
                                            cx.notify();
                                        }
                                    }
                                })),
                        )
                        .into_any_element(),
                    self.mcp
                        .measured(
                            "mcp-import-cancel".into(),
                            Button::new("mcp-import-cancel")
                                .small()
                                .ghost()
                                .label(self.t("mcp.cancel"))
                                .disabled(busy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.mcp.importing = false;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                ],
                pero_theme::Chrome::from_app(cx),
            ))
            .into_any_element()
    }
    fn mcp_policy_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.mcp.request.is_some();
        let chrome = pero_theme::Chrome::from_app(cx);
        let choices = [
            ("legacy", None, "mcp.policy.legacy"),
            ("allow", Some(McpToolDecision::Allow), "mcp.policy.allow"),
            ("ask", Some(McpToolDecision::Ask), "mcp.policy.ask"),
            ("deny", Some(McpToolDecision::Deny), "mcp.policy.deny"),
        ];
        let mut section = div().flex().flex_col().min_w_0()
            .child(pero_theme::settings_message(self.t("mcp.policy.default"), SettingMessage::Status, chrome))
            .child(pero_theme::settings_message(self.t("mcp.policy.help"), SettingMessage::Help, chrome))
            .child(pero_theme::settings_actions(choices.into_iter().map(|(id, decision, label)| {
                let id = format!("mcp-policy-{id}");
                self.mcp.measured(id.clone(), Button::new(SharedString::from(id))
                    .small().outline().label(self.t(label))
                    .selected(self.mcp.policy_default == decision).disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.mcp.policy_default = decision;
                        cx.notify();
                    }))).into_any_element()
            }), chrome));
        if self.mcp.policy_default.is_some() {
            section = section.child(pero_theme::settings_field(
                self.t("mcp.policy.tools"), Some(self.t("mcp.policy.tools_hint").into()),
                Textarea::new(&self.mcp.policy_tools).aria_label(self.t("mcp.policy.tools"))
                    .h(px(96.)).disabled(busy).into_any_element(), chrome));
        }
        section.into_any_element()
    }
    fn mcp_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.mcp.request.is_some();
        let mut editor = div()
            .id("mcp-editor")
            .flex()
            .flex_col()
            .min_w_0()
            .child(pero_theme::settings_actions(
                [
                    self.mcp
                        .measured(
                            "mcp-stdio".into(),
                            Button::new("mcp-stdio")
                                .small()
                                .outline()
                                .label("stdio")
                                .selected(!self.mcp.http)
                                .disabled(busy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.mcp.http = false;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                    self.mcp
                        .measured(
                            "mcp-http".into(),
                            Button::new("mcp-http")
                                .small()
                                .outline()
                                .label("HTTP")
                                .selected(self.mcp.http)
                                .disabled(busy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.mcp.http = true;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                ],
                pero_theme::Chrome::from_app(cx),
            ));
        for (index, key) in [
            (0, "mcp.name"),
            (
                1,
                if self.mcp.http {
                    "mcp.url"
                } else {
                    "mcp.command"
                },
            ),
            (2, "mcp.args"),
        ] {
            if index == 2 && self.mcp.http {
                continue;
            }
            editor = editor.child(pero_theme::settings_field(
                self.t(key),
                None,
                pero_theme::settings_input(Input::new(&self.mcp.inputs[index]), pero_theme::Chrome::from_app(cx), cx)
                    .aria_label(self.t(key))
                    .small()
                    .disabled(busy)
                    .w_full()
                    .into_any_element(),
                pero_theme::Chrome::from_app(cx),
            ));
        }
        editor
            .child(self.mcp_policy_editor(cx))
            .child(pero_theme::settings_message(
                self.t("mcp.no_secrets"),
                SettingMessage::Help,
                pero_theme::Chrome::from_app(cx),
            ))
            .child(pero_theme::settings_actions(
                [
                    self.mcp
                        .measured(
                            "mcp-save".into(),
                            Button::new("mcp-save")
                                .small()
                                .primary()
                                .label(self.t("mcp.save_disabled"))
                                .disabled(busy || self.mcp.needs_reload)
                                .on_click(cx.listener(|this, _, _, cx| this.mcp_submit(cx))),
                        )
                        .into_any_element(),
                    self.mcp
                        .measured(
                            "mcp-cancel-edit".into(),
                            Button::new("mcp-cancel-edit")
                                .small()
                                .ghost()
                                .label(self.t("mcp.cancel"))
                                .disabled(busy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.mcp.editing = false;
                                    if !this.mcp.needs_reload {
                                        this.mcp.error = None;
                                    }
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                ],
                pero_theme::Chrome::from_app(cx),
            ))
            .into_any_element()
    }
}
