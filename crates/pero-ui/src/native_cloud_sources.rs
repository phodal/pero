use super::{CloudReadFailure, CloudReadKind, CloudSession};
use pero_contracts::{
    HostEvent,
    project_source::{SharedWebSourceRequest, SharedWebSourceTarget},
};
use serde_json::{Value, json};

impl CloudSession {
    pub(super) fn shared_project_route(&self, target: &SharedWebSourceTarget) -> Result<String, String> {
        if !self.configured() || !self.client_mode || self.identity["role"] != "client"
            || target.origin != self.base || self.identity["id"].as_str() != Some(target.account_id.as_str())
            || !self.identity["projects"].as_array().is_some_and(|items| {
                items.iter().any(|item| item.as_str() == Some(&target.project_id))
            })
        {
            return Err("The shared Project or Cloud account changed. Select the destination again.".into());
        }
        target.project_route().ok_or_else(|| "Invalid shared Project identity".into())
    }

    pub(crate) fn shared_web_sources(&self, command: &Value) -> HostEvent {
        let id = command["request_id"].as_str().map(str::to_owned);
        let mut event = HostEvent::new("project_sources_result", id, String::new());
        let response = serde_json::from_value(command["request"].clone())
            .map_err(|_| "Invalid shared Project source request".to_owned())
            .and_then(|request| self.shared_web_source_request(request));
        event.data = match response {
            Ok(value) => json!({"ok":true,"value":value}),
            Err(error) => json!({"ok":false,"error":error}),
        };
        event
    }

    pub(crate) fn shared_dataset_impacts(&self, command: &Value) -> HostEvent {
        let request_id = command["request_id"].as_str().map(str::to_owned);
        let mut event = HostEvent::new("project_dataset_impacts_result", request_id, String::new());
        let invalid = |message: String| CloudReadFailure::new(CloudReadKind::Invalid, message);
        let response = (|| {
            let target = serde_json::from_value::<SharedWebSourceTarget>(command["request"].clone())
                .map_err(|_| invalid("Invalid shared Project identity".to_owned()))?;
            let route = self.shared_project_route(&target).map_err(invalid)?;
            if let Some(notebook) = command.get("notebook") {
                let (path, write) = match notebook["op"].as_str() {
                    Some("entry") => ("/app-resources/notebook", false),
                    Some("save") => ("/app-resources/notebook/findings", true),
                    Some("list" | "review") => ("/dataset-finding-impact", true),
                    _ => return Err(invalid("Invalid Notebook impact operation".to_owned())),
                };
                let url = reqwest::Url::parse(&format!("{}{route}{path}", self.base))
                    .map_err(|_| invalid("Invalid API route".to_owned()))?;
                let request = if write { self.http.post(url).json(&notebook["payload"]) } else { self.http.get(url) };
                return self.read_classified(request.bearer_auth(&self.token));
            }
            let path = match command.get("run") {
                None => format!("{route}/dataset-impacts?lineage=1"),
                Some(pin) => serde_json::from_value::<crate::research_projects::DatasetRunRef>(pin.clone())
                    .ok()
                    .and_then(|pin| pin.path())
                    .ok_or_else(|| invalid("Invalid historical Run reference".to_owned()))?,
            };
            let url = reqwest::Url::parse(&format!("{}{path}", self.base))
                .map_err(|_| invalid("Invalid API route".to_owned()))?;
            self.read_classified(self.http.get(url).bearer_auth(&self.token))
        })();
        event.data = match response {
            Ok(value) => json!({"ok":true,"value":value}),
            Err(error) => json!({"ok":false,"failure":error.kind.tag()}),
        };
        event
    }

    fn shared_web_source_request(&self, request: SharedWebSourceRequest) -> Result<Value, String> {
        let account = self.identity["id"].as_str().filter(|id| !id.is_empty());
        let signed_in = self.configured()
            && self.client_mode
            && self.identity["role"] == "client"
            && account.is_some();
        let projects = self.identity["projects"].as_array();
        let route = |target: SharedWebSourceTarget| self.shared_project_route(&target).map(|path| format!("{path}/web-sources"));
        match request {
            SharedWebSourceRequest::Projects {} => {
                let mut choices = Vec::new();
                if let Some(account_id) = account.filter(|_| signed_in) {
                    for id in projects.into_iter().flatten().filter_map(Value::as_str) {
                        let target = SharedWebSourceTarget {
                            project_id: id.into(),
                            origin: self.base.clone(),
                            account_id: account_id.into(),
                        };
                        if target.route().is_some() {
                            choices.push(json!({"id":id,"title":id,"target":target}));
                        }
                    }
                }
                Ok(json!({"projects":choices}))
            }
            SharedWebSourceRequest::List { target } => self.get(&route(target)?),
            SharedWebSourceRequest::Read { target, id } => {
                self.get(&format!("{}/{}", route(target)?, id.as_str()))
            }
            SharedWebSourceRequest::Save { target, source } => {
                let body = serde_json::to_value(source)
                    .map_err(|_| "Invalid reviewed source".to_owned())?;
                self.post(&route(target)?, &body)
            }
        }
    }
}
