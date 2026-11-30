//! Native App transport. The stdio Host remains the catalog/backend authority.
#[path = "native_notebook_projects.rs"]
mod native_notebook_projects;
#[path = "native_app_canvas.rs"]
mod canvas;
#[path = "native_app_project_sources.rs"]
mod project_sources;
#[path = "native_app_routes.rs"]
mod routes;
use pero_contracts::HostEvent;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
pub(super) use wry::http::{Request, Response};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::Duration,
};

#[derive(Deserialize)]
pub(super) struct Access {
    pub(super) root: PathBuf,
    pub(super) entry: String,
    #[serde(default, rename = "frameOrigins")]
    pub(super) frame_origins: Vec<String>,
    pub(super) backend: Option<Backend>,
}
#[derive(Deserialize)]
pub(super) struct Backend {
    pub(super) url: String,
    pub(super) token: String,
}
#[derive(Deserialize)]
pub(super) struct Reply {
    ok: bool,
    value: Option<Value>,
    error: Option<String>,
}

#[derive(Clone)]
pub(crate) struct NativeApps {
    pub(super) docling: Arc<crate::native_docling::NativeDocling>,
    pub(super) connectors: Option<std::sync::Weak<crate::native_connectors::NativeConnectors>>,
    host: mpsc::Sender<String>,
    cloud: Option<mpsc::Sender<String>>,
    pending: Arc<Mutex<BTreeMap<String, mpsc::Sender<Reply>>>>,
    disconnected: Arc<AtomicBool>,
    next: Arc<AtomicU64>,
    pub(super) events: async_channel::Sender<HostEvent>,
    pub(super) client: reqwest::blocking::Client,
    #[cfg(feature = "native-probe")]
    pub(super) docling_probe_origins: Arc<Mutex<Vec<Value>>>,
}
impl NativeApps {
    pub fn new(host: mpsc::Sender<String>, events: async_channel::Sender<HostEvent>, connectors: Option<std::sync::Weak<crate::native_connectors::NativeConnectors>>) -> Self {
        Self {
            docling: Default::default(),
            #[cfg(feature = "native-probe")]
            docling_probe_origins: Default::default(),
            connectors,
            host,
            cloud: None,
            events,
            pending: Default::default(),
            disconnected: Default::default(),
            next: Default::default(),
            client: reqwest::blocking::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .no_proxy()
                .timeout(Duration::from_secs(30))
                .build()
                .expect("App HTTP client"),
        }
    }
    pub fn require_connectors(&self) -> anyhow::Result<()> {
        self.request::<Value>("connectors", json!({"name":"connectors"}))?;
        Ok(())
    }
    pub(super) fn dismiss_docling(&self, id: u64) {
        let mut event = HostEvent::new("native_docling_dismiss", None, String::new());
        event.data = json!({"id":id});
        let _ = self.events.send_blocking(event);
    }
    pub(super) fn cancel_docling_confirmation(&self) {
        if let Some(id) = self.docling.cancel() {
            self.dismiss_docling(id);
        }
    }
    pub(super) fn cancel_canvas_confirmation(&self) {
        if let Some(id) = self.docling.cancel_canvases() { self.dismiss_docling(id); }
    }
    pub(super) fn disconnect(&self) {
        self.disconnected.store(true, Ordering::Release);
        self.pending.lock().unwrap().clear();
        self.cancel_docling_confirmation();
    }
    pub fn accept(&self, event: &HostEvent) -> bool {
        if matches!(event.kind.as_str(), "computer_settings" | "computer_settings_error") {
            if let Some(sender) = self.pending.lock().unwrap().remove(event.request_id.as_deref().unwrap_or("")) {
                let _ = sender.send(Reply { ok: event.kind == "computer_settings", value: Some(event.data.clone()), error: None });
            }
            return true;
        }
        if event.kind == "artifact_snapshot_result" {
            if let Some(sender)=self.pending.lock().unwrap().remove(event.request_id.as_deref().unwrap_or("")) {
                let reply=serde_json::from_value(event.data.clone()).unwrap_or(Reply {ok:false,value:None,error:Some("Invalid artifact snapshot reply".into())});
                let _=sender.send(reply);
            }
            return true; // Snapshot filesystem paths are private to the shell.
        }
        if matches!(event.kind.as_str(), "artifact_registered" | "artifact_presented" | "artifact_error")
            && event.request_id.as_deref().is_some_and(|id| id.starts_with("native-artifact-")) {
            if let Some(sender) = self.pending.lock().unwrap().remove(event.request_id.as_deref().unwrap_or("")) {
                let _ = sender.send(Reply { ok: event.kind != "artifact_error", value: Some(event.data.clone()), error: Some(event.text.clone()) });
            }
            return false; // The same receipt also updates the conversation's artifact list.
        }
        if event.kind != "apps_result" && !(event.kind == "project_sources_result"
            && event.request_id.as_deref().is_some_and(|id| id.starts_with("native-collector-"))) {
            return false;
        }
        if let Some(sender) = self
            .pending
            .lock()
            .unwrap()
            .remove(event.request_id.as_deref().unwrap_or(""))
        {
            let reply = serde_json::from_value(event.data.clone()).unwrap_or(Reply {
                ok: false,
                value: None,
                error: Some("Invalid App reply".into()),
            });
            let _ = sender.send(reply);
        }
        true // Private paths and backend credentials never become Workbench events.
    }
    pub(super) fn deliver_artifact(&self, command: Value) -> anyhow::Result<Value> {
        let action = if command["action"] == "present" { "present" } else { "register_file" };
        self.artifact_request(action, command)
    }
    pub(super) fn artifact_request(&self, action: &str, mut command: Value) -> anyhow::Result<Value> {
        let id = format!("native-artifact-{}", self.next.fetch_add(1, Ordering::Relaxed));
        command["method"] = json!("artifacts");
        command["action"] = json!(action);
        command["request_id"] = json!(id);
        let reply = self.host_reply(id, command, Duration::from_secs(30))?;
        anyhow::ensure!(reply.ok, "{}", reply.error.unwrap_or_else(|| "Artifact delivery failed".into()));
        Ok(reply.value.unwrap_or(Value::Null))
    }
    pub(super) fn request<T: DeserializeOwned>(&self, action: &str, fields: Value) -> anyhow::Result<T> {
        let id = format!("native-app-{}", self.next.fetch_add(1, Ordering::Relaxed));
        let mut command = fields;
        command["method"] = json!("apps");
        command["action"] = json!(action);
        command["id"] = json!(id);
        let reply = self.host_reply(id, command, Duration::from_secs(660))?;
        if !reply.ok {
            anyhow::bail!(
                "{}",
                reply.error.unwrap_or_else(|| "App request failed".into())
            );
        }
        Ok(serde_json::from_value(reply.value.unwrap_or(Value::Null))?)
    }
    pub(super) fn save_computer(&self, mut command: Value) -> anyhow::Result<Value> {
        let id = format!("native-computer-{}", self.next.fetch_add(1, Ordering::Relaxed));
        command["id"] = json!(id);
        let result = self.host_reply(id, command, Duration::from_secs(5))?;
        anyhow::ensure!(result.ok, "Could not save Computer Use settings");
        result.value.ok_or_else(|| anyhow::anyhow!("Computer Use settings were not returned"))
    }
    fn host_reply(&self, id: String, command: Value, timeout: Duration) -> anyhow::Result<Reply> {
        let transport = if command["method"] == "shared_project_sources" {
            self.cloud.as_ref().ok_or_else(|| anyhow::anyhow!("Cloud connection is unavailable"))?
        } else { &self.host };
        let (sender, receiver) = mpsc::channel();
        {
            let mut pending = self.pending.lock().unwrap();
            anyhow::ensure!(!self.disconnected.load(Ordering::Acquire), "Native Host is unavailable");
            pending.insert(id.clone(), sender);
        }
        let result = transport.send(command.to_string()).map_err(anyhow::Error::from)
            .and_then(|_| Ok(receiver.recv_timeout(timeout)?));
        self.pending.lock().unwrap().remove(&id);
        result
    }
    pub(super) fn publish_computer(&self, state: pero_contracts::computer_runtime::ComputerUseState) {
        let mut event = HostEvent::new("computer_state", None, String::new());
        event.data = serde_json::to_value(state).expect("Computer Use state");
        self.publish(event);
    }
    pub(super) fn publish(&self, event: HostEvent) {
        let _ = self.events.send_blocking(event);
    }
    pub(super) fn shell_request(&self, data: Value) -> anyhow::Result<Value> {
        let id = format!("native-surface-{}", self.next.fetch_add(1, Ordering::Relaxed));
        let (sender, receiver) = mpsc::channel();
        {
            let mut pending = self.pending.lock().unwrap();
            anyhow::ensure!(!self.disconnected.load(Ordering::Acquire), "Native Host is unavailable");
            pending.insert(id.clone(), sender);
        }
        let mut event = HostEvent::new("native_app_rpc", Some(id.clone()), String::new());
        event.data = data;
        let result = self.events.send_blocking(event).map_err(anyhow::Error::from)
            .and_then(|_| Ok(receiver.recv_timeout(Duration::from_secs(65))?));
        self.pending.lock().unwrap().remove(&id);
        let reply = result?;
        anyhow::ensure!(reply.ok, "{}", reply.error.unwrap_or_default());
        Ok(reply.value.unwrap_or(Value::Null))
    }
    pub(super) fn shell_reply(&self, id: &str, result: anyhow::Result<Value>) {
        if let Some(sender) = self.pending.lock().unwrap().remove(id) {
            let reply = match result {
                Ok(value) => Reply { ok: true, value: Some(value), error: None },
                Err(error) => Reply { ok: false, value: None, error: Some(error.to_string()) },
            };
            let _ = sender.send(reply);
        }
    }
    pub(super) fn context(&self, request: Value) -> anyhow::Result<Value> {
        let value = self.connectors.as_ref().and_then(std::sync::Weak::upgrade)
            .ok_or_else(||anyhow::anyhow!("Native App tools are unavailable"))?.request(request)?;
        anyhow::ensure!(value.is_array(), "{}", value["message"].as_str().unwrap_or("Native App context is unavailable"));
        Ok(value)
    }
    pub fn command(&self, value: Value) {
        let this = self.clone();
        std::thread::spawn(move || {
            if value["action"] == "apps_project_resources" {
                let app = value["name"].as_str().unwrap_or("").to_string();
                let result = this.request::<pero_contracts::project_resources::ProjectResourceCatalog>("projectresources", json!({"name":app}));
                let catalog = result.unwrap_or_else(|error| pero_contracts::project_resources::ProjectResourceCatalog { app, resources: Vec::new(), error: Some(error.to_string()) });
                let mut event = HostEvent::new("project_resources", value["request_id"].as_str().map(str::to_string), String::new());
                event.data = serde_json::to_value(catalog).expect("Public resource catalog");
                let _ = this.events.send_blocking(event);
                return;
            }
            let result = (|| -> anyhow::Result<HostEvent> {
                let action = value["action"]
                    .as_str()
                    .unwrap_or("")
                    .trim_start_matches("apps_");
                let mut event = HostEvent::new(
                    if action == "open" {
                        "apps_opened"
                    } else {
                        "apps_catalog"
                    },
                    value["request_id"].as_str().map(str::to_owned),
                    String::new(),
                );
                if action == "open" {
                    let access: Access = this.request("resolve", json!({"name":value["name"]}))?;
                    let catalog: Vec<Value> = this.request("list", json!({}))?;
                    let panel = catalog.iter().find(|app| app["name"] == value["name"] && app["enabled"] == true)
                        .and_then(|app| app["panels"].as_array()).and_then(|panels| panels.iter().find(|panel| panel["id"] == value["panel"]));
                    let entry = panel.and_then(|panel| panel["entry"].as_str()).ok_or_else(|| anyhow::anyhow!("Unknown App panel"))?;
                    event.data = json!({"name":value["name"],"panel":value["panel"],"entry":entry,"frameOrigins":access.frame_origins});
                } else {
                    let fields = match action {
                        "list" => json!({}),
                        "install" => json!({"path":value["path"]}),
                        "prepare" | "enable" | "disable" | "uninstall" => json!({"name":value["name"]}),
                        _ => anyhow::bail!("Unsupported App action"),
                    };
                    event.data = this.request(action, fields)?;
                    this.attach_column_headers(&mut event.data);
                }
                Ok(event)
            })();
            let event = result.unwrap_or_else(|error| {
                let mut event = HostEvent::new("apps_error", value["request_id"].as_str().map(str::to_owned), error.to_string());
                event.data = value;
                event
            });
            let _ = this.events.send_blocking(event);
        });
    }

}

#[cfg(test)]
#[path = "native_apps_tests.rs"]
mod native_apps_tests;
