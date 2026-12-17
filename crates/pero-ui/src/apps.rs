//! Installed App catalog and the Workbench's selected surface.
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct AppPanel {
    pub id: String,
    pub title: String,
    pub entry: String,
}

/// One `contributes.columnHeader` action, read from the installed definition.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct ColumnHeaderAction {
    pub id: String,
    pub label: String,
    #[serde(default, rename = "zh")]
    pub chinese_label: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct ColumnHeaderContribution {
    #[serde(default)]
    pub actions: Vec<ColumnHeaderAction>,
}

impl ColumnHeaderContribution {
    fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct InstalledApp {
    pub name: String,
    pub version: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(default)]
    pub description: String,
    pub enabled: bool,
    #[serde(default)]
    pub tenure: String,
    pub panels: Vec<AppPanel>,
    /// Not part of the host catalog summary. The shell copies it from the
    /// installed definition when that definition is available.
    #[serde(default, rename = "columnHeader", skip_serializing_if = "ColumnHeaderContribution::is_empty")]
    pub column_header: ColumnHeaderContribution,
}

/// Where the Workbench lets users open an installed App.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppPlacement { ProjectOverview, Research, Customize, Automation, Skills, Catalog }

impl AppPlacement {
    pub fn in_catalog(self) -> bool {
        matches!(self, Self::Catalog | Self::Skills)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum AppCategory { #[default] All, Research, Data, Tools }
impl AppCategory {
    pub const ALL: [Self; 4] = [Self::All, Self::Research, Self::Data, Self::Tools];
    pub fn label_key(self) -> &'static str {
        match self { Self::All => "apps.category_all", Self::Research => "apps.category_research", Self::Data => "apps.category_data", Self::Tools => "apps.category_tools" }
    }
}
impl InstalledApp {
    pub fn placement(&self) -> AppPlacement {
        match self.name.as_str() {
            "insights" => AppPlacement::ProjectOverview,
            "paper-agent" | "notebook" => AppPlacement::Research,
            "connectors" => AppPlacement::Customize,
            "automations" => AppPlacement::Automation,
            "skills" => AppPlacement::Skills,
            _ => AppPlacement::Catalog,
        }
    }
    /// Skills is a section of Customize once Connectors can open. It keeps its
    /// own shortcut only when that host is not enabled.
    pub fn listed_in_sidebar(&self, connectors_enabled: bool) -> bool {
        match self.placement() {
            AppPlacement::Catalog | AppPlacement::ProjectOverview => false,
            AppPlacement::Skills => self.enabled && !connectors_enabled,
            _ => true,
        }
    }
    /// The Customize shortcut stays selected while its Skills section is open.
    pub fn shortcut_selected(&self, current: Option<&str>, skills_folded_into_customize: bool) -> bool {
        current == Some(self.name.as_str())
            || (skills_folded_into_customize && self.name == "connectors" && current == Some("skills"))
    }
    pub fn category(&self) -> AppCategory {
        match self.name.as_str() { "virtual-cell" | "control-lab" | "scientific-viewer" | "hpc" | "compute" | "lcms2yield" | "notebook" | "research-ontology" => AppCategory::Research, "data" | "insights" => AppCategory::Data, _ => AppCategory::Tools }
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct AppSelection {
    pub name: String,
    pub panel: String,
}

/// Host-measured placement of the shared conversation in one managed App.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct AppChatSlot {
    pub scope: pero_contracts::AppChatScope,
    pub rect: AppChatSlotRect,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct AppChatSlotRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Deserialize)]
pub(crate) struct AppPreparationView {
    pub name: String,
    pub phase: String,
    pub message: String,
    #[serde(skip)]
    pub log: Vec<String>,
    #[serde(skip)]
    pub details_open: bool,
}

/// What the latest environment preparation asks the global status to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnvironmentActivity {
    /// Checking, creating, or installing. The phase is the status.
    Progress,
    /// Missing or failed. The status is the prepare or retry action.
    NeedsAction,
}

impl AppPreparationView {
    pub(crate) fn activity(&self) -> Option<EnvironmentActivity> {
        match self.phase.as_str() {
            "checking" | "creating" | "installing" => Some(EnvironmentActivity::Progress),
            "required" | "failed" => Some(EnvironmentActivity::NeedsAction),
            _ => None,
        }
    }

    /// Sidebar copy. An action phase names the button, not the failure.
    pub(crate) fn sidebar_label_key(&self) -> &'static str {
        match self.phase.as_str() {
            "creating" => "apps.env_creating",
            "installing" => "apps.env_installing",
            "required" => "apps.env_prepare",
            "failed" => "apps.env_retry",
            _ => "apps.env_checking",
        }
    }
}

/// The sidebar shows the current environment only when this surface does not
/// already render the preparation panel for it.
pub(crate) fn sidebar_environment<'a>(
    preparation: Option<&'a AppPreparationView>,
    surface_shows_preparation: bool,
) -> Option<&'a AppPreparationView> {
    preparation.filter(|value| value.activity().is_some() && !surface_shows_preparation)
}

/// App-owned ontology destinations mirrored into the single native sidebar.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum OntologyView {
    #[default]
    Graph,
    Object,
    Schema,
}

#[derive(Default)]
pub(crate) struct AppCatalog {
    pub entries: Vec<InstalledApp>,
    pub badges: std::collections::BTreeMap<String, u32>,
    pub category: AppCategory,
    pub loading: bool,
    pub error: Option<String>,
    pub open_errors: std::collections::BTreeMap<(String, String), String>,
    pub error_details_open: bool,
    pub removing: Option<String>,
    pub preparation: Option<AppPreparationView>,
    pub project_insights_requested: bool,
    pub paper_destinations_collapsed: bool,
    pub ontology_destinations_collapsed: bool,
    pub ontology_view: OntologyView,
    #[cfg(all(feature = "native", not(target_family = "wasm")))]
    pub pending_ontology_citation: Option<crate::paper_workspace::OntologyCitation>,
}

impl AppCatalog {
    pub fn record_failure(&mut self, selection: Option<AppSelection>, message: String) {
        if let Some(selection) = selection {
            self.open_errors.insert((selection.name, selection.panel), message);
        } else {
            self.loading = false;
            self.error = Some(message);
        }
    }

    /// Catalog requests cannot turn a retained panel into a failed open.
    pub fn panel_open_error(&self, name: &str, panel: &str, retained: bool) -> Option<&str> {
        if retained { return None; }
        self.open_errors.get(&(name.into(), panel.into())).map(String::as_str).or(self.error.as_deref())
    }

    pub fn replace_catalog(&mut self, entries: Vec<InstalledApp>) {
        self.entries = entries;
        self.loading = false;
        self.error = None;
        self.error_details_open = false;
        self.removing = None;
    }

    /// A failed observation cannot establish that a previously saved source was removed.
    pub fn retains_panel(&self, name: &str, panel: &str) -> bool {
        self.error.is_some() || self.contains_panel(name, panel)
    }

    pub fn contains_panel(&self, name: &str, panel: &str) -> bool {
        self.entries.iter().any(|app| {
            app.name == name && app.enabled && app.panels.iter().any(|entry| entry.id == panel)
        })
    }
}

#[cfg(any(target_family = "wasm", feature = "native"))]
mod surface {
    use super::*;
    use crate::{app::Workbench, workspace::WorkspaceItem};
    use gpui_kit::{
        component::{button::*, menu::{DropdownMenu, PopupMenuItem}, *},
        prelude::*,
        *,
    };
    use pero_contracts::HostEvent;
    use serde_json::json;

    #[cfg(target_family = "wasm")]
    #[wasm_bindgen::prelude::wasm_bindgen]
    extern "C" {
        #[wasm_bindgen::prelude::wasm_bindgen(js_namespace = window, js_name = peroAppSurface, catch)]
        fn app_surface(json: &str) -> Result<(), wasm_bindgen::JsValue>;
    }

    impl Workbench {
        #[cfg(not(target_family = "wasm"))]
        pub(crate) fn app_preparation_content(&self, in_panel: bool, cx: &mut Context<Self>) -> AnyElement {
            use pero_theme::{ActionKind, FeedbackKind, action_button, feedback, feedback_actions, feedback_details};
            let Some(value) = &self.apps.preparation else { return div().into_any_element(); };
            let chrome = pero_theme::Chrome::from_app(cx);
            let name = value.name.clone();
            let (title, description, kind) = match value.phase.as_str() {
                "checking" => ("apps.env_checking", "apps.env_preparing_hint", FeedbackKind::Progress),
                "creating" => ("apps.env_creating", "apps.env_preparing_hint", FeedbackKind::Progress),
                "installing" => ("apps.env_installing", "apps.env_preparing_hint", FeedbackKind::Progress),
                "ready" => ("apps.env_ready", "apps.env_ready_hint", FeedbackKind::Success),
                "required" => ("apps.env_required", "apps.env_notice", FeedbackKind::Info),
                _ => ("apps.env_failed", "apps.env_failed_hint", FeedbackKind::Error),
            };
            let mut actions = Vec::new();
            if value.phase == "failed" || value.phase == "required" {
                actions.push(action_button("app-env-retry", self.t(if value.phase == "required" {
                    "apps.env_prepare"
                } else { "apps.env_retry" }), ActionKind::Primary, chrome, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WorkspaceItem::App { name: active, panel }) = this.navigation.current() {
                            if active == &name { this.pending_app = Some((active.clone(), panel.clone())); }
                        }
                        this.command(json!({"action":"apps_prepare","name":name}), cx);
                    })).into_any_element());
            }
            if !value.log.is_empty() {
                actions.push(action_button("app-env-details", self.t(if value.details_open {
                    "apps.hide_diagnostics"
                } else { "apps.show_diagnostics" }), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(value) = this.apps.preparation.as_mut() {
                            value.details_open = !value.details_open;
                        }
                        cx.notify();
                    })).into_any_element());
            }
            let details = value.details_open.then(|| feedback_details(
                "app-env-diagnostics", value.log.join("\n"), chrome).into_any_element());
            let actions = (!actions.is_empty()).then(|| feedback_actions(actions, chrome).into_any_element());
            if in_panel {
                pero_theme::app_status_panel(
                    "app-env-feedback", self.t("apps.env_panel_kicker"), self.t(title),
                    self.t(description), kind, actions.into_iter().chain(details), chrome,
                ).into_any_element()
            } else {
                feedback("app-env-feedback", self.t(title), self.t(description), kind, chrome)
                    .children(actions).children(details).into_any_element()
            }
        }

        pub(crate) fn installed_app_title(&self, name: &str, display_name: &str) -> String {
            let key = match name {
                "automations" => "nav.automations",
                "paper-agent" => "nav.papers",
                "research-ontology" => "research.ontology",
                "environments" => "nav.environments",
                "connectors" => "nav.customize",
                "insights" => "nav.insights",
                "data" => "nav.data",
                "compute" => "nav.compute",
                "lab" => "nav.lab",
                "control-lab" => "nav.control_lab",
                "hpc" => "nav.hpc",
                "scientific-viewer" => "nav.viewer",
                "virtual-cell" => "nav.virtual_cell",
                "lcms2yield" => "nav.lcms",
                "skills" => "nav.skills",
                _ => "",
            };
            if key.is_empty() { display_name.to_string() } else { self.t(key).to_string() }
        }

        pub(crate) fn refresh_apps(&mut self, cx: &mut Context<Self>) {
            self.apps.error = None;
            self.apps.error_details_open = false;
            self.apps.loading = true;
            self.command(json!({"action":"apps_list"}), cx);
        }

        pub(crate) fn receive_apps(&mut self, event: &HostEvent, cx: &mut Context<Self>) -> bool {
            match event.kind.as_str() {
                "skill_chat_open" => {
                    if let Some(source) = event.data["source"].as_str() {
                        self.new_chat(cx);
                        self.chat.update(cx, |chat,cx| chat.add_market_skill(source, event.data["message"].as_str().unwrap_or_default(), cx));
                    }
                }
                "app_sdk_page" => {
                    if let Ok(page) = serde_json::from_value(event.data["page"].clone()) { self.navigate(page, cx); }
                }
                "project_source" => {
                    if let Some(address) = event.data["href"].as_str().and_then(pero_contracts::app_chat::AppLocation::project_source) {
                        self.open_app_location(address, cx);
                    }
                }
                "notebook_research_source" => {
                    if let Some(address) = event.data["href"].as_str().and_then(pero_contracts::app_chat::AppLocation::notebook_source) {
                        self.open_app_location(address, cx);
                    }
                }
                "app_sdk_badge" => {
                    if let (Some(name), Some(count)) = (event.data["name"].as_str(), event.data["count"].as_u64()) {
                        if self.apps.entries.iter().any(|app| app.name == name && app.enabled) {
                            if count == 0 { self.apps.badges.remove(name); } else { self.apps.badges.insert(name.into(), count as u32); }
                        }
                    }
                }
                "app_chat_slot" => {
                    let slot = serde_json::from_value::<Option<AppChatSlot>>(event.data.clone()).ok().flatten();
                    let slot = slot.filter(|slot| {
                        self.navigation.current() == Some(&WorkspaceItem::App { name: slot.scope.app.clone(), panel: slot.scope.panel.clone() })
                            && self.navigation.pane_layout().is_none_or(|layout| layout.leaves().len() <= 1)
                    });
                    if self.app_chat_slot != slot {
                        self.app_chat_slot = slot;
                        self.sync_follow(cx);
                    }
                }
                "app_examples" => {
                    if let Ok(scope)=serde_json::from_value::<pero_contracts::AppChatScope>(event.data["scope"].clone()){self.receive_app_examples(scope,event.data["state"].clone(),cx);}
                }
                "app_agent_session_open" => {
                    if let (Ok(scope),Some(id))=(serde_json::from_value::<pero_contracts::AppChatScope>(event.data["scope"].clone()),event.data["sessionId"].as_str()) {
                        if self.apps.contains_panel(&scope.app,&scope.panel) {
                            let index=self.chat.read(cx).chats.iter().position(|chat|chat.id==id && chat.scope.as_ref()==Some(&scope));
                            if let Some(index)=index {
                                self.navigation.open(WorkspaceItem::App{name:scope.app.clone(),panel:scope.panel.clone()});
                                self.set_chat_dock(true,cx);
                                self.chat.update(cx,|chat,cx|{chat.set_scope(Some(scope),cx);chat.focus_chat(Some(index),cx);});
                                self.sync_follow(cx);
                            }
                        }
                    }
                }
                "app_scope" => {
                    if let Ok(scope) =
                        serde_json::from_value::<pero_contracts::AppChatScope>(event.data.clone())
                    {
                        if self.apps.contains_panel(&scope.app, &scope.panel) {
                            if scope.app == "insights" && self.project_insights_id().is_some() {
                                self.open_project_insights_discussion(scope, cx);
                                return true;
                            }
                            self.navigation.open(WorkspaceItem::App {
                                name: scope.app.clone(),
                                panel: scope.panel.clone(),
                            });
                            if !self.active_app_chat_slot().is_some_and(|slot| slot.scope == scope) {
                                self.set_chat_dock(true, cx);
                            }
                            self.chat
                                .update(cx, |chat, cx| chat.open_app_draft(scope, cx));
                            self.sync_follow(cx);
                        }
                    }
                }
                "apps_catalog" => match serde_json::from_value(event.data.clone()) {
                    Ok(catalog) => {
                        self.apps.replace_catalog(catalog);
                        if !self.apps.contains_panel("insights", "main") {
                            self.apps.project_insights_requested = false;
                        }
                        self.ensure_project_insights(cx);
                        if let Some((name, panel)) = self.pending_app.clone() {
                            self.pending_app = None;
                            self.open_app(name, panel, cx);
                        }
                    }
                    Err(_) => {
                        self.apps.loading = false;
                        self.apps.error = Some(self.t("apps.invalid_catalog").into());
                    }
                },
                "apps_preparation" => {
                    if let Ok(mut value) = serde_json::from_value::<AppPreparationView>(event.data.clone()) {
                        if value.phase != "checking" {
                            if let Some(previous) = self.apps.preparation.take().filter(|p| p.name == value.name) {
                                value.log = previous.log;
                                value.details_open = previous.details_open;
                            }
                        }
                        value.log.push(value.message.clone());
                        if value.log.len() > 8 { value.log.remove(0); }
                        self.apps.preparation = Some(value);
                    }
                }
                "apps_error" => {
                    let selection = (event.data["action"] == "apps_open")
                        .then(|| serde_json::from_value::<AppSelection>(event.data.clone()).ok()).flatten();
                    self.apps.record_failure(selection, event.text.clone());
                }
                "apps_opened" => {
                    // Re-publish current ownership after a potentially slow open.
                    // A tab closed meanwhile must release the late iframe too.
                    self.app_surface.clear();
                    if let Ok(selection) =
                        serde_json::from_value::<AppSelection>(event.data.clone())
                    {
                        self.apps.open_errors.remove(&(selection.name, selection.panel));
                    }
                }
                "disconnected" => {
                    self.apps.project_insights_requested = false;
                    return false;
                }
                _ => return false,
            }
            cx.notify();
            true
        }

        /// The Web surface uses the content slot's actual GPUI layout bounds.
        #[cfg(target_family = "wasm")]
        pub(crate) fn publish_app_surfaces(&mut self, mut payload: serde_json::Value) {
            let mut open = self.navigation.items().iter().filter_map(|item|match item {WorkspaceItem::App{name,panel}=>Some(json!({"name":name,"panel":panel})),_=>None}).collect::<Vec<_>>();
            if self.apps.project_insights_requested {
                open.push(json!({"name":"insights","panel":"main"}));
            }
            payload["open"] = json!(open);
            let payload = payload.to_string();
            if self.app_surface != payload {
                self.app_surface = payload;
                let _ = app_surface(&self.app_surface);
            }
        }
        pub(crate) fn sync_app_surface(&mut self, bounds: Option<Bounds<Pixels>>, cx: &mut Context<Self>) {
            #[cfg(not(target_family="wasm"))]
            self.sync_native_apps(cx);
            if self.navigation.pane_layout_visible() {self.sync_pane_surfaces(cx);return;}
            #[cfg(target_family = "wasm")]
            {
                let bounds = bounds.filter(|_| self.layout.embedded_surface_visible);
                let payload = match (self.navigation.current(), bounds) {
                    (Some(WorkspaceItem::App { name, panel }), Some(bounds)) => {
                        json!({"visible":true,"name":name,"panel":panel,
                        "left":f32::from(bounds.origin.x),"top":f32::from(bounds.origin.y),
                        "width":f32::from(bounds.size.width),"height":f32::from(bounds.size.height),
                        "roundTopLeft":crate::view::at_content_corner(bounds.origin),
                        "dark":pero_theme::UiAppearance::global(cx).dark,"appearance":pero_theme::UiAppearance::global(cx),"locale":self.locale})
                    }
                    (Some(WorkspaceItem::Project(_)), Some(bounds)) if self.project_insights_id().is_some() => {
                        json!({"visible":true,"name":"insights","panel":"main","projectId":self.project_insights_id(),
                        "left":f32::from(bounds.origin.x),"top":f32::from(bounds.origin.y),
                        "width":f32::from(bounds.size.width),"height":f32::from(bounds.size.height),
                        "dark":pero_theme::UiAppearance::global(cx).dark,"appearance":pero_theme::UiAppearance::global(cx),"locale":self.locale})
                    }
                    _ => json!({"visible":false,"dark":pero_theme::UiAppearance::global(cx).dark,"appearance":pero_theme::UiAppearance::global(cx),"locale":self.locale}),
                };
                self.publish_app_surfaces(payload);
            }
            #[cfg(not(target_family = "wasm"))]
            let _ = (bounds, cx);
        }

        pub(crate) fn apps_view(&self, content_width: f32, cx: &mut Context<Self>) -> AnyElement {
            let p = &pero_theme::UiAppearance::global(cx).palette.clone();
            let busy = self.apps.loading;
            if let Some(WorkspaceItem::App { name, panel }) = self.navigation.current() {
                #[cfg(not(target_family="wasm"))]
                return self.native_app_content(name,panel,cx);
                #[cfg(target_family="wasm")]
                let _ = (name,panel);
                #[cfg(target_family="wasm")]
                {
                let owner = cx.entity().clone();
                let chrome = pero_theme::Chrome::from_app(cx);
                return div()
                    .on_prepaint(move |bounds, _, cx| {
                        owner.update(cx, |this, cx| this.sync_app_surface(Some(bounds), cx))
                    })
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(if !self.layout.embedded_surface_visible {
                        div().into_any_element()
                    } else {
                        pero_theme::opening_panel(
                            "wasm-app-loading-feedback",
                            self.t("apps.loading_panel_kicker"),
                            self.t("apps.loading_panel"),
                            self.t("apps.loading_panel_hint"),
                            chrome,
                        )
                        .into_any_element()
                    })
                    .into_any_element();
                }
            }
            #[cfg(not(target_family = "wasm"))]
            let preparation = self.apps.preparation.as_ref().filter(|value| value.phase != "ready").map(|_| self.app_preparation_content(false, cx));
            #[cfg(target_family = "wasm")]
            let preparation: Option<AnyElement> = None;
            let chrome = pero_theme::Chrome::from_app(cx);
            let grid_width = (content_width - 48.).max(160.);
            let columns = if grid_width >= 720. { 3. } else if grid_width >= 480. { 2. } else { 1. };
            let card_gap = 12.;
            let card_width = (grid_width - (columns - 1.) * card_gap) / columns;
            let card_hover = p.surface_hover;
            let card_edge = p.input_border;
            div().id("apps-library").flex_1().min_w_0().h_full().overflow_y_scroll().p(px(24.))
                .child(div().id("apps-library-header").flex().flex_shrink_0().items_center()
                    .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).text_size(px(22.)).child(self.t("apps.manage")))
                    .gap(px(pero_theme::ICON_GAP)).mb(px(12.))
                    .child(pero_theme::action_button("apps-refresh", self.t("apps.refresh"), pero_theme::ActionKind::Ghost, chrome, cx)
                        .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::Refresh.path()))
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_apps(cx))))
                    .child(pero_theme::action_button("apps-install", self.t("apps.install"), pero_theme::ActionKind::Primary, chrome, cx)
                        .icon(Icon::default().path(pero_chat_ui::assets::UiIcon::Folder.path()))
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.apps.error = None;
                            this.command(json!({"action":"apps_install"}), cx);
                        }))))
                .children(preparation)
                .when_some(self.apps.error.as_ref(), |el, error| el.child(
                    pero_theme::feedback("apps-catalog-feedback", self.t("apps.catalog_failed"), self.t("apps.catalog_failed_hint"),
                        pero_theme::FeedbackKind::Error, chrome)
                        .child(pero_theme::feedback_actions([
                            pero_theme::action_button("apps-error-retry", self.t("apps.refresh"), pero_theme::ActionKind::Primary, chrome, cx)
                                .disabled(busy).on_click(cx.listener(|this, _, _, cx| this.refresh_apps(cx))).into_any_element(),
                            pero_theme::action_button("apps-error-details", self.t(if self.apps.error_details_open {
                                "apps.hide_diagnostics"
                            } else { "apps.show_diagnostics" }), pero_theme::ActionKind::Ghost, chrome, cx)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.apps.error_details_open = !this.apps.error_details_open;
                                    cx.notify();
                                })).into_any_element(),
                        ], chrome))
                        .when(self.apps.error_details_open, |el| el.child(pero_theme::feedback_details(
                            "apps-catalog-diagnostics", error.clone(), chrome)))))
                .when(busy, |el| el.child(div().py(px(12.)).text_color(p.text_muted).child(self.t("apps.loading"))))
                .when(!busy && self.apps.error.is_none() && self.apps.entries.is_empty(), |el| el.child(
                    pero_theme::empty_state(self.t("apps.empty"), Some(self.t("apps.empty_hint").into()), chrome)))
                .when_some(self.apps.removing.as_ref(), |el, name| {
                    let name = name.clone();
                    el.child(div().mb(px(12.)).p(px(12.)).bg(p.warning_bg).flex().flex_col().gap(px(8.))
                        .child(format!("{}: {}", name, self.t("apps.remove_hint")))
                        .child(div().flex().gap(px(8.))
                            .child(Button::new("app-remove-cancel").small().label(self.t("apps.cancel"))
                                .on_click(cx.listener(|this, _, _, cx| { this.apps.removing = None; cx.notify(); })))
                            .child(Button::new("app-remove-confirm").danger().small().label(self.t("apps.confirm_remove"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.apps.loading = true;
                                    this.command(json!({"action":"apps_uninstall","name":name}), cx);
                                })))))
                })
                .child(div().id("apps-categories").w_full().mb(px(16.)).flex().flex_wrap().items_center().gap(px(8.))
                    .children(AppCategory::ALL.into_iter().enumerate().map(|(index, category)| {
                        let count = self.apps.entries.iter().filter(|app| app.placement().in_catalog() && (category == AppCategory::All || app.category() == category)).count();
                        let selected = self.apps.category == category;
                        let count_color = if selected { p.accent_text } else { p.text_muted };
                        Button::new(("app-category", index)).ghost().small().selected(selected)
                            .accessibility_label(format!("{} ({})", self.t(category.label_key()), count))
                            .child(div().flex().items_center().gap(px(6.))
                                .child(self.t(category.label_key()))
                                .child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(count_color).child(count.to_string())))
                            .on_click(cx.listener(move |this, _, _, cx| { this.apps.category = category; cx.notify(); }))
                    })))
                .child(div().id("apps-launchpad").w_full().flex().flex_wrap().items_start().gap(px(card_gap))
                    .when(!busy && self.apps.error.is_none() && !self.apps.entries.is_empty() && !self.apps.entries.iter().any(|app| app.placement().in_catalog() && (self.apps.category == AppCategory::All || app.category() == self.apps.category)), |el| el.child(div().p(px(12.)).text_color(p.text_muted).child(self.t("apps.category_empty"))))
                    .children(self.apps.entries.iter().enumerate().filter(|(_, app)| app.placement().in_catalog() && (self.apps.category == AppCategory::All || app.category() == self.apps.category)).map(|(index, app)| {
                        let title = self.installed_app_title(&app.name, &app.display_name);
                        let name = app.name.clone();
                        let required = app.tenure == "required";
                        let panel = app.panels.first().map(|panel| panel.id.clone()).unwrap_or_default();
                        let open_name = name.clone();
                        let icon = pero_chat_ui::icon_theme::app_icon(&name, pero_theme::UiAppearance::global(cx).dark);
                        let owner = cx.entity().downgrade();
                        let toggle_name = name.clone();
                        let remove_name = name.clone();
                        let enabled = app.enabled;
                        let open_label = self.t(if enabled { "apps.open" } else { "apps.enable" });
                        let toggle_label = self.t(if enabled { "apps.disable" } else { "apps.enable" });
                        let remove_label = self.t("apps.remove");
                        let menu_caption = format!("{}  {}", title, app.version);
                        let (tile, ink) = if enabled {
                            match app.category() {
                                AppCategory::Research => (p.tint_apricot_surface, p.tint_apricot_text),
                                AppCategory::Data => (p.tint_blue_surface, p.tint_blue_text),
                                AppCategory::Tools | AppCategory::All => (p.accent_soft, p.accent_text),
                            }
                        } else {
                            (p.surface_muted, p.text_muted)
                        };
                        div().w(px(card_width)).min_w_0().flex().items_center().gap(px(10.)).px(px(12.)).py(px(10.))
                            .rounded(px(pero_theme::RADIUS_PANEL)).border_1().border_color(p.border).bg(p.surface)
                            .hover(move |card| card.bg(card_hover).border_color(card_edge))
                            .child(div().size(px(36.)).flex_shrink_0().rounded(px(pero_theme::RADIUS_SELECTION)).bg(tile)
                                .flex().items_center().justify_center()
                                .child(svg().path(icon).size(px(20.)).text_color(ink)))
                            .child(div().flex_1().min_w_0().flex().flex_col().gap(px(2.))
                                .child(div().flex().items_center().gap(px(6.)).min_w_0()
                                    .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis()
                                        .font_weight(FontWeight::SEMIBOLD).text_size(chrome.text(pero_theme::TYPE_BODY)).child(title.clone()))
                                    .child(div().flex_shrink_0().flex().items_center().gap(px(2.))
                                        .child(Button::new(("app-open", index)).small()
                                            .label(open_label)
                                            .accessibility_label(format!("{}: {}", title, open_label))
                                            .disabled(busy)
                                            .relative().children((enabled && !busy).then(|| self.view_bounds.app_open.probe(name.clone())))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if enabled { this.open_app(open_name.clone(), panel.clone(), cx); }
                                                else { this.apps.loading = true; this.command(json!({"action":"apps_enable","name":open_name}), cx); }
                                                cx.notify();
                                            })))
                                        .when(!required, |el| el.child(pero_theme::ghost_icon_button(("app-menu", index), chrome, cx)
                                            .icon(Icon::default().path("icons/dots.svg")).accessibility_label(format!("{}: {}", title, self.t("apps.actions")))
                                            .tooltip(self.t("apps.actions")).disabled(busy).dropdown_caret(false)
                                            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                                                let toggle = owner.clone(); let remove = owner.clone();
                                                let toggle_name = toggle_name.clone(); let remove_name = remove_name.clone();
                                                menu.min_w(px(180.)).item(PopupMenuItem::label(menu_caption.clone())).separator()
                                                    .item(PopupMenuItem::new(toggle_label).on_click(move |_, _, cx| {
                                                        let _ = toggle.update(cx, |this, cx| {
                                                            this.apps.loading = true;
                                                            this.command(json!({"action":if enabled {"apps_disable"} else {"apps_enable"},"name":toggle_name}), cx);
                                                            cx.notify();
                                                        });
                                                    }))
                                                    .item(PopupMenuItem::new(remove_label).on_click(move |_, _, cx| {
                                                        let _ = remove.update(cx, |this, cx| { this.apps.removing = Some(remove_name.clone()); cx.notify(); });
                                                    }))
                                            })))))
                                .child(div().overflow_hidden().whitespace_nowrap().text_ellipsis()
                                    .text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(p.text_muted)
                                    .child(format!("{} · {}", self.t(app.category().label_key()), app.version)))
                                .when(!app.description.is_empty(), |el| el.child(div().overflow_hidden().whitespace_nowrap().text_ellipsis()
                                    .text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(p.text_muted).child(app.description.clone()))))
                    }))).into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn research_shortcuts_and_store_apps_remain_discoverable_before_activation() {
        for (name, enabled, shortcut, catalog) in [
            ("hpc", false, false, true),
            ("hpc", true, false, true),
            ("compute", false, false, true),
            ("compute", true, false, true),
            ("data", false, false, true),
            ("data", true, false, true),
            ("environments", false, false, true),
            ("environments", true, false, true),
            ("paper-agent", false, true, false),
            ("notebook", true, true, false),
            ("insights", true, false, false),
            ("virtual-cell", false, false, true),
            ("virtual-cell", true, false, true),
        ] {
            let app: InstalledApp = serde_json::from_value(serde_json::json!({
                "name": name, "version": "1", "displayName": name,
                "enabled": enabled, "panels": []
            })).unwrap();
            assert_eq!(app.listed_in_sidebar(false), shortcut, "{name}, enabled={enabled}");
            assert_eq!(app.placement().in_catalog(), catalog, "{name}");
        }
    }

    #[test]
    fn skills_fold_into_customize_when_connectors_are_enabled() {
        let app = |name: &str, enabled| InstalledApp {
            name: name.into(), version: "1".into(), display_name: name.into(),
            description: String::new(), tenure: String::new(), enabled,
            panels: vec![AppPanel { id: "main".into(), title: name.into(), entry: "dist/index.html".into() }],
            column_header: ColumnHeaderContribution::default(),
        };
        let skills = app("skills", true);
        let connectors = app("connectors", true);
        assert!(skills.listed_in_sidebar(false));
        assert!(!skills.listed_in_sidebar(true));
        assert!(connectors.listed_in_sidebar(true));
        assert!(connectors.shortcut_selected(Some("connectors"), true));
        assert!(connectors.shortcut_selected(Some("skills"), true));
        assert!(!connectors.shortcut_selected(Some("skills"), false));
        assert!(skills.shortcut_selected(Some("skills"), false));
        assert!(!app("skills", false).listed_in_sidebar(false));
    }

    #[test]
    fn installed_panel_availability_follows_catalog() {
        for (enabled, panel_exists, failed, expected, retained) in [
            (true, true, false, true, true),
            (false, true, false, false, false),
            (true, false, false, false, false),
            (true, false, true, false, true),
        ] {
            let app = |enabled, exists| InstalledApp {
                name: "cell".into(),
                version: "1".into(),
                display_name: "Cell".into(),
                description: String::new(),
                tenure: String::new(),
                enabled,
                panels: if exists {
                    vec![AppPanel {
                        id: "main".into(),
                        title: "Cell".into(),
                        entry: "dist/index.html".into(),
                    }]
                } else {
                    vec![]
                },
                column_header: ColumnHeaderContribution::default(),
            };
            let mut workspace = AppCatalog::default();
            workspace.replace_catalog(vec![app(true, true)]);
            assert!(workspace.contains_panel("cell", "main"));
            workspace.replace_catalog(vec![app(enabled, panel_exists)]);
            workspace.error = failed.then(|| "Catalog unavailable".into());
            assert_eq!(workspace.contains_panel("cell", "main"), expected);
            assert_eq!(workspace.retains_panel("cell", "main"), retained);
            workspace.replace_catalog(vec![]);
            assert!(!workspace.contains_panel("cell", "main"));
            assert!(!workspace.retains_panel("cell", "main"));
        }
    }

    #[test]
    fn retained_panels_survive_catalog_or_other_app_failures() {
        let mut catalog = AppCatalog::default();
        catalog.record_failure(None, "Catalog unavailable".into());
        assert_eq!(catalog.error.as_deref(), Some("Catalog unavailable"));
        assert_eq!(catalog.panel_open_error("notebook", "main", false), Some("Catalog unavailable"));
        assert_eq!(catalog.panel_open_error("notebook", "main", true), None);
        catalog.replace_catalog(vec![]);
        catalog.record_failure(Some(AppSelection { name: "paper-agent".into(), panel: "main".into() }), "Open failed".into());
        for (app, panel, retained, expected) in [
            ("paper-agent", "main", false, Some("Open failed")),
            ("paper-agent", "main", true, None),
            ("paper-agent", "reader", false, None),
            ("notebook", "main", false, None),
            ("notebook", "main", true, None),
        ] {
            assert_eq!(catalog.panel_open_error(app, panel, retained), expected);
        }
    }

    #[test]
    fn sidebar_environment_follows_the_phase_and_yields_when_the_surface_shows_it() {
        let preparation = |phase: &str| AppPreparationView {
            name: "paper-agent".into(),
            phase: phase.into(),
            message: String::new(),
            log: Vec::new(),
            details_open: false,
        };
        for (phase, activity, label) in [
            ("checking", Some(EnvironmentActivity::Progress), "apps.env_checking"),
            ("creating", Some(EnvironmentActivity::Progress), "apps.env_creating"),
            ("installing", Some(EnvironmentActivity::Progress), "apps.env_installing"),
            ("required", Some(EnvironmentActivity::NeedsAction), "apps.env_prepare"),
            ("failed", Some(EnvironmentActivity::NeedsAction), "apps.env_retry"),
            ("ready", None, "apps.env_checking"),
        ] {
            let value = preparation(phase);
            assert_eq!(value.activity(), activity, "{phase}");
            assert_eq!(value.sidebar_label_key(), label, "{phase}");
            assert_eq!(
                sidebar_environment(Some(&value), false).map(|item| item.phase.as_str()),
                activity.map(|_| phase),
            );
            assert!(sidebar_environment(Some(&value), true).is_none(), "{phase}");
        }
        assert!(sidebar_environment(None, false).is_none());
    }
}

#[cfg(any(target_family = "wasm", feature = "native"))]
impl crate::app::Workbench {
    pub(crate) fn open_app_location(&mut self, address:pero_contracts::app_chat::AppLocation, cx:&mut gpui_kit::Context<Self>) {
        #[cfg(all(feature = "native", not(target_family = "wasm")))]
        if address.scope.app == "paper-agent" { self.apps.pending_ontology_citation = None; }
        self.open_app_location_inner(address,cx);
    }

    #[cfg(all(feature = "native", not(target_family = "wasm")))]
    pub(crate) fn open_app_citation(&mut self, address: pero_contracts::app_chat::AppLocation,
        citation: crate::paper_workspace::OntologyCitation, cx: &mut gpui_kit::Context<Self>) {
        self.apps.pending_ontology_citation = Some(citation);
        self.open_app_location_inner(address, cx);
    }

    fn open_app_location_inner(&mut self, address:pero_contracts::app_chat::AppLocation, cx:&mut gpui_kit::Context<Self>) {
        let app=address.scope.app.as_str();let panel=address.scope.panel.as_str();
        if !self.apps.contains_panel(app,panel) {return;}
        self.open_app(app.into(),panel.into(),cx);
        #[cfg(not(target_family="wasm"))]
        if let Some(page)=self.native_app_pages.get(&(app.into(),panel.into())) {
            let citation = (app == "paper-agent").then(|| self.apps.pending_ontology_citation.take()).flatten();
            page.view.update(cx,|page,cx|page.navigate_with_citation(address.location.clone(), citation, cx));
        }
        else {self.pending_app_location=Some(address.clone());}
        #[cfg(target_family="wasm")]
        {
            #[wasm_bindgen::prelude::wasm_bindgen]
            extern "C" {#[wasm_bindgen::prelude::wasm_bindgen(js_namespace=window,js_name=peroOpenAppLocation)] fn deliver(value:&str);}
            deliver(&serde_json::json!({"app":app,"panel":panel,"location":address.location}).to_string());
        }
        cx.notify();
    }

    /// Composer chips jump to their source App, like a side-chat file reference.
    /// Frozen Paper selections reopen the selected paper inside that App.
    pub(crate) fn open_context_reference(
        &mut self,
        reference: &pero_contracts::context::ContextReference,
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        use pero_contracts::context::{ContextContent, ContextKind};
        let mut paper_location = None;
        let (app, panel) = match reference.kind {
            ContextKind::AppObject => match &reference.content {
                ContextContent::Text { text } => {
                    let value: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
                    let scope = &value["scope"];
                    paper_location = Self::frozen_paper_location(&value);
                    (
                        scope["app"].as_str().unwrap_or("").to_string(),
                        scope["panel"].as_str().unwrap_or("main").to_string(),
                    )
                }
                ContextContent::Image { .. } | ContextContent::Capability { .. } => (String::new(), String::new()),
            },
            _ => {
                if reference.source.starts_with("http://") || reference.source.starts_with("https://")
                {
                    self.open_workspace_link(&reference.source, window, cx);
                }
                return;
            }
        };
        let (app, panel) = if !app.is_empty() {
            (app, panel)
        } else if let Some(host) = reference
            .source
            .strip_prefix("pero-app://")
            .and_then(|rest| rest.split(['/', '#']).next())
            .filter(|host| !host.is_empty())
        {
            (host.to_string(), "main".into())
        } else {
            return;
        };
        if !self.apps.contains_panel(&app, &panel) {
            return;
        }
        // The opened App is shown, not left behind a conversation that fills the window.
        self.apply_chat_dock(crate::chat_dock::ChatDockEvent::Escape, cx);
        if let Some(location) = paper_location {
            self.open_workspace_link(
                &format!("pero-app-location://{app}/{panel}/{location}"),
                window,
                cx,
            );
        } else {
            self.open_app(app, panel, cx);
            cx.notify();
        }
    }

    fn frozen_paper_location(value: &serde_json::Value) -> Option<String> {
        let id = value["selection"]["paperIds"]
            .as_array()
            .and_then(|ids| ids.first())
            .and_then(|id| id.as_str())
            .or_else(|| value["state"]["readingId"].as_str())
            .filter(|id| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))?;
        Some(format!("paper/{id}"))
    }
}
