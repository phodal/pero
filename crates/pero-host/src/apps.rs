//! Stdio adapter. App rules, installed state and backend lifetime belong to the runtime.
/// The App store lock is busy. This is transient contention, not proof that a
/// Python environment is installing. Shells treat it as waiting. The visible
/// environment phase is the `apps_preparation` event.
pub(crate) const APP_PREPARING: &str = "An App environment is being prepared; retry when installation finishes";
use pero_contracts::HostEvent;
use pero_runtime::apps::agent::AgentRequest;
use pero_runtime::apps::{AppName, AppStore};
use std::path::{Path, PathBuf};
#[path = "skill_market.rs"]
mod skill_market;

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Method {
    Apps,
}

#[derive(serde::Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
enum Request {
    Skillsmarket {method:Method,id:String,name:AppName,request:pero_runtime::skill_market::Request},
    List {
        method: Method,
        id: String,
    },
    Localenvironment { method: Method, id: String, name: AppName, request: pero_runtime::apps::local_environment::Request },
    Environment {
        method: Method,
        id: String,
        name: AppName,
        target: pero_runtime::apps::ScientificMethod,
    },
    Install {
        method: Method,
        id: String,
        path: PathBuf,
    },
    Pluginlist { method: Method, id: String },
    Plugininstall { method: Method, id: String, path: PathBuf },
    Pluginenable { method: Method, id: String, name: AppName, enabled: bool },
    Agentrun { method: Method, id: String, name: AppName, request: pero_runtime::apps::agent_run::Request },
    #[serde(rename = "research-program")]
    ResearchProgram {
        #[serde(rename = "method")]
        _method: Method,
        #[serde(rename = "id")]
        _id: String,
        name: AppName,
        #[serde(rename = "threadId")]
        thread_id: String,
        tool: String,
        request: serde_json::Value,
        #[serde(rename = "operationId")]
        operation_id: String,
    },
    Apiaccess { method: Method, id: String, name: AppName, path: String },
    Sdkcontext { method: Method, id: String, name: AppName },
    #[serde(rename = "notebook-projects")]
    NotebookProjects { method: Method, id: String, name: AppName, request: crate::notebook_projects::Request },
    #[serde(rename = "project-ontology")]
    ProjectOntology { method: Method, id: String, name: AppName, request: pero_contracts::project_ontology::BrowseRequest },
    Canvas { method: Method, id: String, name: AppName, request: crate::app_canvas::Request },
    Agentcatalog { method: Method, id: String, name: AppName, path: String },
    Prepare { method: Method, id: String, name: AppName },
    Doclingruntime { method: Method, id: String, name: AppName, request: pero_runtime::apps::docling_runtime::Request },
    Enable {
        method: Method,
        id: String,
        name: AppName,
    },
    Disable {
        method: Method,
        id: String,
        name: AppName,
    },
    Uninstall {
        method: Method,
        id: String,
        name: AppName,
    },
    Resolve {
        method: Method,
        id: String,
        name: AppName,
    },
    #[serde(rename = "resolve_static")]
    ResolveStatic {
        method: Method,
        id: String,
        name: AppName,
    },
    Projectresources {
        method: Method,
        id: String,
        name: AppName,
    },
    Agent {
        method: Method,
        id: String,
        name: AppName,
        request: AgentRequest,
    },
    Insights {
        method: Method,
        id: String,
        name: AppName,
        #[serde(default, rename = "threadId")]
        thread_id: Option<String>,
        #[serde(default, rename = "projectId")]
        project_id: Option<String>,
    },
    Connectors {
        method: Method,
        id: String,
        name: AppName,
    },
    Reproduction {
        method: Method,
        id: String,
        name: AppName,
        request: crate::paper_reproduction::ReproductionRequest,
    },
    #[serde(rename = "research-assets")]
    ResearchAssets {
        method: Method,
        id: String,
        name: AppName,
        request: crate::research_assets::ResearchAssetsRequest,
    },
}

#[derive(Clone)]
pub struct Apps {
    settings: Option<PathBuf>,
    ontology_store: std::sync::Arc<std::sync::Mutex<()>>,
    canvas: std::sync::Arc<std::sync::Mutex<pero_runtime::apps::canvas::CanvasInstances>>,
    market: skill_market::Market,
    store: std::sync::Arc<std::sync::Mutex<Result<AppStore, String>>>,
    builtins: Option<PathBuf>,
    names: Option<Vec<String>>,
    shutting_down: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
pub struct AppsShutdown(Apps);
impl Drop for AppsShutdown { fn drop(&mut self) { self.0.shutdown(); } }
impl Apps {
    pub(crate) fn ontology_context(&self) -> Result<(&Path, &std::sync::Mutex<()>), String> {
        let settings = self.settings.as_deref().ok_or("Research Projects require a persistent profile")?;
        Ok((settings, &self.ontology_store))
    }

    pub(crate) fn data_research_versions(
        &self,
    ) -> Result<Vec<crate::project_resources::DataDataset>, String> {
        let resources = {
            let mut guard = self.store.try_lock().map_err(|_| APP_PREPARING)?;
            let store = guard.as_mut().map_err(|e| e.clone())?;
            let name = AppName::try_from("data".to_owned())?;
            crate::project_resources::ProjectResources::resolve(store, &name, &mut |_| {})?
        };
        resources.read_data()
    }

    pub(crate) fn paper_research_access(&self) -> Result<(pero_runtime::apps::BackendAccess, pero_runtime::apps::AppSummary), String> {
        let mut guard = self.store.try_lock().map_err(|_| APP_PREPARING)?;
        let store = guard.as_mut().map_err(|e| e.clone())?;
        let name = AppName::try_from("paper-agent".to_owned())?;
        store.require_grant(&name, "agent")?;
        let record = store.list().into_iter().find(|app| app.name == name && app.enabled).ok_or("Paper is unavailable")?;
        let backend = store.resolve_with_progress(&name, &mut |_| {})?.backend.ok_or("Paper backend is unavailable")?;
        Ok((backend, record))
    }

    pub(crate) fn notebook_project_access(&self) -> Result<pero_runtime::apps::BackendAccess, String> {
        let mut guard = self.store.try_lock().map_err(|_| APP_PREPARING)?;
        let store = guard.as_mut().map_err(|error| error.clone())?;
        let name = AppName::try_from("notebook".to_owned())?;
        store.require_grant(&name, "agent")?;
        store.resolve_with_progress(&name, &mut |_| {})?.backend.ok_or("Notebook backend is unavailable".into())
    }
    pub(crate) fn check_research(&self, record_id: &str) -> Result<serde_json::Value, String> {
        let (paper, data) = {
            let mut guard = self.store.lock().map_err(|error| error.to_string())?;
            let store = guard.as_mut().map_err(|error| error.clone())?;
            let name = AppName::try_from("paper-agent".to_owned())?;
            store.require_grant(&name, "research-assets")?;
            let paper = store.resolve_with_progress(&name, &mut |_| {})?.backend.ok_or("Paper has no backend")?;
            let data = store.resolve_with_progress(&AppName::try_from("data".to_owned())?, &mut |_| {}).ok().and_then(|value| value.backend);
            (paper, data)
        };
        crate::research_assets::watch(&paper, data.as_ref(), record_id)
    }
    pub fn shutdown_guard(&self) -> AppsShutdown { AppsShutdown(self.clone()) }
    fn shutdown(&self) {
        self.market.shutdown();
        self.shutting_down.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(guard) = self.store.lock() { if let Ok(store) = guard.as_ref() { store.shutdown_docling_runtime(); } }
    }
    pub(crate) fn agent_panel(&self, name: &AppName) -> Result<String, String> {
        let guard = self.store.try_lock().map_err(|_| APP_PREPARING)?;
        guard.as_ref().map_err(Clone::clone)?.agent_panel(name)
    }
    pub(crate) fn session_plugins(&self, name: &AppName, panel: &str) -> Result<Option<pero_runtime::apps::AppSessionPlugins>, String> {
        let guard = self.store.try_lock().map_err(|_| APP_PREPARING)?;
        guard.as_ref().map_err(Clone::clone)?.session_plugins(name, panel)
    }
    pub fn new(settings: Option<&Path>) -> Self {
        let root = std::env::var_os("PERO_APPS_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                settings
                    .and_then(Path::parent)
                    .unwrap_or(Path::new(".pero"))
                    .join("apps")
            });
        let builtins = std::env::var_os("PERO_BUILTIN_APPS_ROOT")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from);
        // Optional comma-separated allow-list; unset seeds every catalog entry.
        let names: Option<Vec<String>> = std::env::var("PERO_BUILTIN_APPS").ok().map(|names| {
            names
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect()
        });
        let store = (|| {
            let python = settings
                .map(pero_runtime::settings::load_app_python)
                .transpose()?
                .unwrap_or_default()
                .with_bundled_python(std::env::var_os("PERO_BUNDLED_APP_PYTHON").map(PathBuf::from))?;
            let required = std::env::var("PERO_REQUIRED_APPS").unwrap_or_default();
            let mut required_names = std::collections::BTreeSet::new();
            for name in required.split(',').map(str::trim).filter(|name| !name.is_empty()) {
                required_names.insert(pero_runtime::apps::AppName::try_from(name.to_owned())?);
            }
            let mut store = AppStore::open_required(root, python, required_names)?;
            if let Some(path) = settings {
                store.remember_settings(path);
            }
            if let Some(catalog) = &builtins {
                store.seed_builtins_only(catalog, names.as_deref())?;
            }
            Ok(store)
        })();
        Self {
            settings: settings.map(Path::to_path_buf),
            ontology_store: Default::default(),
            canvas: Default::default(),
            market: skill_market::open(settings),
            store: std::sync::Arc::new(std::sync::Mutex::new(store)),
            builtins,
            names,
            shutting_down: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    pub(crate) fn require_grant(&self, name: &AppName, grant: &str) -> Result<(), String> {
        let guard=self.store.try_lock().map_err(|_|APP_PREPARING.to_string())?;
        guard.as_ref().map_err(Clone::clone)?.require_grant(name,grant)
    }

    /// Installers run outside the stdio input loop so Agent traffic and
    /// cancellation remain responsive while pip downloads packages.
    pub fn dispatch_async(&self, value: serde_json::Value, agents: &mut crate::agents::Manager) {
        let action = value["action"].as_str().unwrap_or("");
        if action == "research-program" {
            let id = value["id"].as_str().filter(|id| !id.is_empty() && id.len() <= 128).map(str::to_owned);
            let result = (|| {
                let Request::ResearchProgram { name, thread_id, tool, request, operation_id, .. } = serde_json::from_value(value.clone()).map_err(|e|e.to_string())? else { return Err("Invalid research request".to_owned()); };
                if name.as_str() != "paper-agent" { return Err("Research caller must be Paper".into()); }
                self.require_grant(&name, "agent")?;
                agents.paper_research_request(id.clone().ok_or("App request needs an id of 1–128 bytes")?, &thread_id, &tool, request, &operation_id)
            })();
            if let Err(error) = result {
                let mut event = HostEvent::new("apps_result", id, error.clone()); event.data=serde_json::json!({"ok":false,"error":error}); let _=crate::emit(event);
            }
            return;
        }
        if action == "agent" && value["request"]["operation"] == "science" {
            let id = value["id"].as_str().filter(|id| !id.is_empty() && id.len() <= 128).map(str::to_owned);
            let result = (|| {
                let Request::Agent { name, request, .. } = serde_json::from_value(value).map_err(|error|error.to_string())? else { return Err("Invalid science request".to_owned()); };
                self.require_grant(&name, "agent")?;
                agents.app_science_request(name, id.clone().ok_or("App request needs an id of 1–128 bytes")?, request)
            })();
            if let Err(error) = result {
                let mut event = HostEvent::new("apps_result", id, String::new());
                event.data=serde_json::json!({"ok":false,"error":error}); let _=crate::emit(event);
            }
            return;
        }
        if matches!(action, "agentrun" | "agentcatalog" | "agent" | "insights" | "connectors" | "disable" | "uninstall" | "pluginenable") {
            let mut this = self.clone();
            let event = this.dispatch(value, Some(agents));
            let _ = crate::emit(event);
        } else {
            let mut this = self.clone();
            std::thread::spawn(move || { let event = this.dispatch(value, None); let _ = crate::emit(event); });
        }
    }

    pub fn dispatch(
        &mut self,
        value: serde_json::Value,
        mut agents: Option<&mut crate::agents::Manager>,
    ) -> HostEvent {
        let id = value
            .get("id")
            .and_then(|id| id.as_str())
            .filter(|id| !id.is_empty() && id.len() <= 128)
            .map(str::to_owned);
        let mut event = HostEvent::new("apps_result", id.clone(), String::new());
        let result = (|| {
            if id.is_none() {
                return Err("App request needs an id of 1–128 bytes".to_string());
            }
            let request: Request =
                serde_json::from_value(value).map_err(|error| error.to_string())?;
            if let Request::Localenvironment { ref name, request: pero_runtime::apps::local_environment::Request::Propose {ref source}, .. } = request {
                {let guard=self.store.lock().map_err(|e|e.to_string())?;guard.as_ref().map_err(Clone::clone)?.require_grant(name,"environments")?;}
                return pero_runtime::apps::project_proposal::inspect(source);
            }
            if let Request::Localenvironment { ref name, request: pero_runtime::apps::local_environment::Request::Prepare {ref id}, .. } = request {
                let job={let guard=self.store.lock().map_err(|e|e.to_string())?;guard.as_ref().map_err(Clone::clone)?.environment_preparation(name,id)?};
                let compute = job.run(&mut |_| {})?;
                let guard=self.store.lock().map_err(|e|e.to_string())?;
                return serde_json::to_value(guard.as_ref().map_err(Clone::clone)?.local_environments(name,pero_runtime::apps::local_environment::Request::List { compute })?).map_err(|e|e.to_string());
            }
            if let Request::ProjectOntology { method, id, name, request } = request {
                let _ = (method, id);
                if name.as_str() != "research-ontology" { return Err("Research Ontology App origin required".into()); }
                {
                    let guard = self.store.lock().map_err(|error| error.to_string())?;
                    guard.as_ref().map_err(Clone::clone)?.sdk_context(&name)?;
                }
                return crate::project_ontology::browse(self, request);
            }
            if let Request::Canvas { name, request, .. } = &request {
                return crate::app_canvas::execute(self.store.clone(), self.canvas.clone(), name, request.clone());
            }
            let mut guard = if agents.is_some() {
                self.store.try_lock().map_err(|_| APP_PREPARING.to_string())?
            } else { self.store.lock().map_err(|error| error.to_string())? };
            if self.shutting_down.load(std::sync::atomic::Ordering::SeqCst) { return Err("Host is shutting down".into()); }
            let store = guard.as_mut().map_err(|error| error.clone())?;
            let mut progress = |value: pero_runtime::apps::AppPreparation| {
                let mut event = HostEvent::new("apps_preparation", id.clone(), value.message.clone());
                event.data = serde_json::to_value(value).expect("App preparation event");
                let _ = crate::emit(event);
            };
            match request {
                Request::Canvas { .. } | Request::ProjectOntology { .. } => unreachable!(),
                Request::NotebookProjects { method, id, name, request } => {
                    let _ = (method, id);
                    return crate::notebook_projects::execute(store, self.settings.as_deref(), &name, request);
                },
                Request::Skillsmarket {method,id,name,request} => {
                    let _=(method,id);store.require_grant(&name,"skills")?;
                    drop(guard);
                    return self.skill_market(request);
                }
                Request::Pluginlist { method, id } => {
                    let _ = (method, id);
                    serde_json::to_value(store.agent_plugins()?.list())
                }
                Request::Plugininstall { method, id, path } => {
                    let _ = (method, id);
                    serde_json::to_value(store.agent_plugins()?.install(&path)?)
                }
                Request::Pluginenable { method, id, name, enabled } => {
                    let _ = (method, id);
                    let mut plugins = store.agent_plugins()?;
                    plugins.set_enabled(&name, enabled)?;
                    if !enabled { agents.as_deref_mut().expect("Host manager").stop_plugin_sessions(&name); }
                    serde_json::to_value(plugins.list())
                }
                Request::Apiaccess {method,id,name,path} => {
                    let _=(method,id);store.require_api(&name,&path)?;Ok(serde_json::json!({"permitted":true}))
                }
                Request::Sdkcontext { method, id, name } => {
                    let _ = (method, id); serde_json::to_value(store.sdk_context(&name)?)
                }
                Request::Localenvironment { method, id, name, request } => {
                    let _=(method,id);
                    let values=match request {
                        pero_runtime::apps::local_environment::Request::Bind{id} => store.bind_local_environment(&name,id)?,
                        other => store.local_environments(&name,other)?,
                    };
                    serde_json::to_value(values)
                }
                Request::Environment { method, id, name, target } => {
                    let _ = (method, id);
                    serde_json::to_value(store.inspect_environment_for(&name, target)?)
                }
                Request::List { method, id } => {
                    let _ = (method, id);
                    if let Some(catalog) = &self.builtins {
                        store.seed_builtins_only(catalog, self.names.as_deref())?;
                    }
                    serde_json::to_value(store.list())
                }
                Request::Install { method, id, path } => {
                    let _ = (method, id);
                    serde_json::to_value(store.install(&path)?)
                }
                Request::Agentrun { method,id,name,request } => {
                    let _=(method,id);
                    if let pero_runtime::apps::agent_run::Request::Prepare {scope,input} = request {
                        agents.as_deref_mut().expect("Host manager").run_scope(&scope)?;
                        return Ok(serde_json::json!({"context":store.prepare_agent_context(&name,input)?}));
                    }
                    let panel=store.agent_panel(&name)?;
                    let revision=store.agent_declaration_revision(&name)?;
                    if let pero_runtime::apps::agent_run::Request::Start {ref context,..} = request {store.validate_agent_context(&name,context.as_ref())?;}
                    drop(guard);
                    return agents.as_deref_mut().expect("Host manager").agent_run_request(name,panel,revision,request);
                }
                Request::ResearchProgram { .. } => return Err("Research requests require the Host worker".into()),
                Request::Agentcatalog { method,id,name,path } => {
                    let _=(method,id);store.agent_catalog_permission(&name,&path)?;
                    return agents.as_deref_mut().expect("Host manager").agent_catalog(&path);
                }
                Request::Prepare { method, id, name } => {
                    let _ = (method, id);
                    store.prepare(&name, &mut progress)?;
                    serde_json::to_value(store.list())
                }
                Request::Enable { method, id, name } => {
                    let _ = (method, id);
                    serde_json::to_value(store.set_enabled(&name, true).map_err(|error| error.to_string())?)
                }
                Request::Disable { method, id, name } => {
                    let _ = (method, id);
                    let catalog = store.set_enabled(&name, false).map_err(|error| error.to_string())?;
                    agents.as_deref_mut().expect("Host manager").stop_app_sessions(&name);
                    serde_json::to_value(catalog)
                }
                Request::Uninstall { method, id, name } => {
                    let _ = (method, id);
                    let catalog = store.uninstall(&name).map_err(|error| error.to_string())?;
                    agents.as_deref_mut().expect("Host manager").stop_app_sessions(&name);
                    serde_json::to_value(catalog)
                }
                Request::Insights { method, id, name, thread_id, project_id } => {
                    let _ = (method, id);
                    store.require_grant(&name, "insights")?;
                    let agents = agents.as_deref().expect("Host manager");
                    if let Some(project_id) = project_id {
                        return agents.project_insights(&project_id);
                    }
                    let sessions = match thread_id {
                        Some(thread) => vec![agents.insights_value(&thread)?],
                        None => agents.insights_catalog(),
                    };
                    let (repositories, conflicts) = agents.repository_snapshot();
                    serde_json::to_value(serde_json::json!({
                        "sessions": sessions,
                        "repositories": repositories,
                        "conflicts": conflicts,
                    }))
                }
                Request::Connectors { method, id, name } => {
                    let _ = (method, id);
                    store.require_grant(&name, "connectors")?;
                    Ok(serde_json::json!({"permitted":true}))
                }
                Request::Doclingruntime { method, id, name, request } => {
                    let _ = (method, id);
                    let runtime = store.docling_runtime(&name)?;
                    drop(guard);
                    return runtime.execute(request);
                }
                Request::Reproduction { method, id, name, request } => {
                    let _ = (method, id);
                    let handoff = crate::paper_reproduction::PaperReproduction::resolve(store, &name)?;
                    drop(guard);
                    return handoff.execute(request);
                }
                Request::ResearchAssets { method, id, name, request } => {
                    let _ = (method, id);
                    let handoff = crate::research_assets::ResearchAssetHandoff::resolve(store, &name, &mut progress)?;
                    // Backend authority is frozen above; do not hold the catalog lock during I/O.
                    drop(guard);
                    return handoff.execute(request);
                }
                Request::Resolve { method, id, name } => {
                    let _ = method;
                    let started = std::time::Instant::now();
                    let access = store.resolve_backend(&name, &mut progress).map_err(|failure| {
                        crate::app_startup::record(self.settings.as_deref(), &name, &id, started.elapsed(), &failure);
                        failure.to_string()
                    })?;
                    serde_json::to_value(access)
                }
                Request::ResolveStatic { method, id, name } => {
                    let _ = (method, id);
                    serde_json::to_value(store.resolve_static(&name)?)
                }
                Request::Projectresources { method, id, name } => {
                    let _ = (method, id);
                    let catalog = crate::project_resources::ProjectResources::resolve(store, &name, &mut progress)?;
                    drop(guard);
                    return serde_json::to_value(catalog.read()?).map_err(|error| error.to_string());
                }
                Request::Agent {
                    method,
                    id,
                    name,
                    request,
                } => {
                    let _ = (method, id);
                    store.require_agent(&name)?;
                    drop(guard);
                    return agents.as_deref_mut().expect("Host manager").app_request(name, request);
                }
            }
            .map_err(|error| error.to_string())
        })();
        event.data = match result {
            Ok(value) => serde_json::json!({"ok":true,"value":value}),
            Err(error) => serde_json::json!({"ok":false,"error":error}),
        };
        event
    }
}

#[cfg(test)]
mod tests {
    use super::Request;

    #[test]
    fn renderer_mixed_method_action_cannot_select_private_reproduction() {
        for request in [
            serde_json::json!({"method":"apps","id":"forged","action":"list_agents"}),
            serde_json::json!({"method":"settings.workbench","id":"forged","action":"reproduction",
                "name":"paper-agent","request":{"operation":"prepare","itemId":"a".repeat(64),
                "specId":"b".repeat(64),"requestId":"forged"}}),
        ] {
            assert!(serde_json::from_value::<Request>(request).is_err());
        }
    }

    #[test]
    fn optional_runtime_requires_private_apps_method_and_fixed_request() {
        let valid = serde_json::json!({"method":"apps","id":"setup","action":"doclingruntime","name":"paper-agent","request":{"operation":"prepare","component":"model"}});
        assert!(matches!(serde_json::from_value::<Request>(valid.clone()), Ok(Request::Doclingruntime { .. })));
        let mut mixed = valid.clone(); mixed["method"] = serde_json::json!("settings.workbench");
        assert!(serde_json::from_value::<Request>(mixed).is_err());
        let mut arbitrary = valid; arbitrary["request"]["url"] = serde_json::json!("https://example.org/package");
        assert!(serde_json::from_value::<Request>(arbitrary).is_err());
    }

    #[test]
    fn app_request_surface_accepts_pero_install_and_rejects_removed_adapters() {
        let install = serde_json::json!({"method":"apps","id":"install","action":"install","path":"local-app"});
        assert!(matches!(serde_json::from_value::<Request>(install), Ok(Request::Install { .. })));
        let research = serde_json::json!({"method":"apps","id":"assets","action":"research-assets","name":"paper-agent",
            "request":{"operation":"status","bundleId":"a".repeat(64)}});
        assert!(matches!(serde_json::from_value::<Request>(research), Ok(Request::ResearchAssets { .. })));
        for action in ["pointconfig", "pointprojects"] {
            let request = serde_json::json!({"method":"apps","id":"removed","action":action,"name":"sample"});
            assert!(serde_json::from_value::<Request>(request).is_err());
        }
    }
}
