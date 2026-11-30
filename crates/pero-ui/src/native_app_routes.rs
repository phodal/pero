//! HTTP route serving for Native App frames.
use super::{Access, NativeApps};
use pero_contracts::HostEvent;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;
use wry::http::{Request, Response};

impl NativeApps {
    /// The catalog summary does not carry column-header actions. Copy them
    /// from the installed definition's SDK context onto the workbench copy.
    pub(super) fn attach_column_headers(&self, data: &mut Value) {
        let Some(apps) = data.as_array_mut() else { return };
        for app in apps {
            if app.get("enabled") != Some(&Value::Bool(true)) { continue; }
            let Some(name) = app.get("name").and_then(|name| name.as_str()).map(str::to_owned) else { continue };
            let Ok(info) = self.request::<Value>("sdkcontext", json!({"name": name})) else { continue };
            let Some(actions) = info.get("columnHeader").and_then(|header| header.get("actions")).and_then(|actions| actions.as_array()) else { continue };
            if !actions.is_empty() { app["columnHeader"] = info["columnHeader"].clone(); }
        }
    }
    // WKURLSchemeTask does not supply reliable frame provenance. macOS IPC does:
    // Wry derives request.uri from WKScriptMessage.frameInfo().request().URL.
    // Never use a page-supplied origin/name, or this fallback on Linux/Android,
    // where Wry documents that iframe IPC instead carries the main-frame URL.
    #[cfg(any(target_os = "macos", test))]
    pub(crate) fn docling_from_frame(&self, owner: &str, request: Request<String>, is_live: impl Fn() -> bool, cancel_queued: impl Fn()) -> Option<Value> {
        if request.body().len() > 16000 { return None; }
        let value: Value = serde_json::from_str(request.body()).ok()?;
        let id = value["id"].as_str().filter(|id| !id.is_empty() && id.len() <= 80 && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'))?.to_owned();
        let result = (|| -> anyhow::Result<Response<Vec<u8>>> {
            let uri = url::Url::parse(&request.uri().to_string())?;
            if owner != "paper-agent" || uri.scheme() != "pero-app" || uri.host_str() != Some("paper-agent")
                || !uri.username().is_empty() || uri.password().is_some() || uri.port().is_some() {
                return Ok(Response::builder().status(403).body(b"Paper frame required".to_vec())?);
            }
            #[derive(Deserialize)]
            #[serde(tag = "type", deny_unknown_fields)]
            enum Call {
                #[serde(rename = "pero:docling:request")]
                Request { #[serde(rename = "id")] _id: String, body: String },
            }
            let Ok(Call::Request { _id: _, body }) = serde_json::from_value::<Call>(value) else {
                return Ok(Response::builder().status(400).body(b"Invalid Docling request".to_vec())?);
            };
            self.docling_response("POST", body.as_bytes(), is_live, cancel_queued)
        })();
        let response = result.unwrap_or_else(|_| Response::builder().status(503).body(b"Optional OCR setup unavailable".to_vec()).unwrap());
        Some(json!({"type":"pero:docling:result","id":id,"status":response.status().as_u16(),"body":String::from_utf8_lossy(response.body())}))
    }
    #[cfg(feature = "native-probe")]
    pub(crate) fn docling_probe_origins(&self) -> Value {
        json!(self.docling_probe_origins.lock().unwrap().clone())
    }
    fn docling_response(&self, method: &str, body: &[u8], is_live: impl Fn() -> bool, cancel_queued: impl Fn()) -> anyhow::Result<Response<Vec<u8>>> {
        if method != "POST" { return Ok(Response::builder().status(405).body(b"Method refused".to_vec())?); }
        if body.len() > 4096 { return Ok(Response::builder().status(413).body(b"Request too large".to_vec())?); }
        let input = match serde_json::from_slice::<crate::native_docling::Input>(body) {
            Ok(input) => input,
            Err(_) => return Ok(Response::builder().status(400).body(b"Invalid Docling component request".to_vec())?),
        };
        if matches!(input, crate::native_docling::Input::Cancel {}) {
            cancel_queued();
        } else if !is_live() {
            return Ok(Response::builder().status(410).body(b"Paper document closed".to_vec())?);
        }
        let result = self.docling.apply(input,
            |operation| self.request::<Value>("doclingruntime", json!({"name":"paper-agent","request":operation})).map_err(|error| error.to_string()),
            |prompt| {
                if !is_live() { return Err("Paper document closed".into()); }
                let mut event = HostEvent::new("native_docling_confirmation", None, String::new());
                event.data = serde_json::to_value(prompt).expect("Native confirmation");
                self.events.send_blocking(event).map_err(|error| error.to_string())
            },
            |id| self.dismiss_docling(id),
        );
        return Ok(match result {
            Ok(value) => Response::builder().header("Content-Type", "application/json").header("Cache-Control", "no-store").body(serde_json::to_vec(&value)?)?,
            Err(_) => Response::builder().status(503).body(b"Optional OCR setup unavailable. Check status or continue manually.".to_vec())?,
        });
    }
    pub fn serve(&self, name: &str, request: Request<Vec<u8>>) -> Response<Vec<u8>> {
        self.serve_scoped(name, request, || true)
    }
    pub(crate) fn serve_scoped(&self, name: &str, request: Request<Vec<u8>>, is_live: impl Fn() -> bool) -> Response<Vec<u8>> {
        match self.respond(name, request, &is_live) {
            Ok(response) => response,
            Err(error) => Response::builder()
                .status(503)
                .header("Content-Type", "text/plain; charset=utf-8")
                .body(error.to_string().into_bytes())
                .unwrap(),
        }
    }
    fn respond(&self, name: &str, request: Request<Vec<u8>>, is_live: &dyn Fn() -> bool) -> anyhow::Result<Response<Vec<u8>>> {
        let uri = url::Url::parse(&request.uri().to_string())?;
        anyhow::ensure!(
            uri.scheme() == "pero-app" && uri.host_str() == Some(name),
            "App origin refused"
        );
        if let Some(origin) = request.headers().get("Origin") {
            anyhow::ensure!(
                origin == format!("pero-app://{name}").as_str() || origin == "null",
                "App origin refused"
            );
        }
        let path = uri.path();
        // The App webview is not an approved Agent session. Only Host write
        // dispatch may attach the frozen goal and call this private endpoint.
        if matches!(name, "control-lab" | "lab")
            && percent_encoding::percent_decode_str(path).decode_utf8()? == "/api/agent-step"
        {
            return Ok(Response::builder().status(403)
                .header("Cache-Control", "no-store")
                .body(b"Agent route is reserved for the Host".to_vec())?);
        }
        if path.starts_with("/api/") {self.request::<Value>("apiaccess",json!({"name":name,"path":path}))?;}
        let method = request.method();
        let body = request.body();
        if path.starts_with("/host/artifacts/") {
            return self.artifact_response(name, &request, &uri);
        }
        if path == "/host/docling-runtime" {
            #[cfg(feature = "native-probe")]
            {
                let origin = request.headers().get("Origin");
                let mut observations = self.docling_probe_origins.lock().unwrap();
                if observations.len() < 8 {
                    observations.push(json!({"present":origin.is_some(),"value":origin.and_then(|value| value.to_str().ok())}));
                }
            }
            if name != "paper-agent" || request.headers().get("Origin").is_none_or(|origin| origin != "pero-app://paper-agent") {
                return Ok(Response::builder().status(403).body(b"Paper origin required".to_vec())?);
            }
            return self.docling_response(method.as_str(), body, || true, || {});
        }
        if path == "/host/environment/profiles" {
            if method != "POST" { return Ok(Response::builder().status(405).body(b"Method refused".to_vec())?); }
            if body.len()>4096 { return Ok(Response::builder().status(413).body(b"Request too large".to_vec())?); }
            let input: Value=match serde_json::from_slice(body) {Ok(v)=>v,Err(_)=>return Ok(Response::builder().status(400).body(b"Invalid request".to_vec())?)};
            let value:Value=self.request("localenvironment",json!({"name":name,"request":input}))?;
            return Ok(Response::builder().header("Content-Type","application/json").header("Cache-Control","no-store").body(serde_json::to_vec(&value)?)?);
        }
        if path == "/host/environment" {
            if method != "POST" {
                return Ok(Response::builder().status(405).body(b"Method refused".to_vec())?);
            }
            if body.len() > 4096 {
                return Ok(Response::builder().status(413).body(b"Request too large".to_vec())?);
            }
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct EnvironmentInput { target: String }
            let input: EnvironmentInput = match serde_json::from_slice(body) {
                Ok(value) => value,
                Err(_) => return Ok(Response::builder().status(400).body(b"Expected only a scientific method".to_vec())?),
            };
            if input.target.len() > 128 {
                return Ok(Response::builder().status(400).body(b"Invalid scientific method".to_vec())?);
            }
            let value: Value = self.request("environment", json!({"name":name,"target":input.target}))?;
            return Ok(Response::builder().header("Content-Type", "application/json")
                .header("Cache-Control", "no-store").body(serde_json::to_vec(&value)?)?);
        }
        if path == "/host/notebook-projects" { return self.notebook_projects_response(name, method.as_str(), body, is_live); }
        if path == "/host/canvas" { return self.canvas_response(name, method.as_str(), body, is_live); }
        if path == "/host/sdk" {
            anyhow::ensure!(method == "GET", "Method refused");
            let mut info: Value = self.request("sdkcontext", json!({"name":name}))?;
            info["slots"] = json!([]);
            return Ok(Response::builder().header("Content-Type","application/json").header("Cache-Control","no-store").body(serde_json::to_vec(&info)?)?);
        }
        if path == "/host/capability/negotiate" {
            if method != "POST" {
                return Ok(Response::builder().status(405).body(b"Method refused".to_vec())?);
            }
            if body.len() > 256000 {
                return Ok(Response::builder().status(413).body(b"Host request too large".to_vec())?);
            }
            // Malformed JSON is an invalid negotiation, not a shell failure.
            let call: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
            return Ok(crate::capability_dispatch::negotiate_local(&call));
        }
        if path == "/host/capability" {
            anyhow::ensure!(method == "POST" && body.len() <= 256000, "Invalid Host request");
            let call: Value = serde_json::from_slice(body)?;
            let decision = match crate::capability_dispatch::dispatch_envelope(&call) { Ok(v) => v, Err(e) => return Ok(crate::capability_dispatch::rejection_response(&e)) };
            let forwarded = Request::builder().method("POST").uri(format!("pero-app://{name}{}", decision.route))
                .header("Content-Type","application/json").body(serde_json::to_vec(&decision.body)?)?;
            return self.respond(name,forwarded,is_live);
        }
        if path == "/host/skills" {
            anyhow::ensure!(method == "POST" && body.len() <= 4096, "Invalid Skills request");
            let operation: Value = serde_json::from_slice(body)?;
            if let Err(response) = crate::capability_dispatch::admit_route("/host/skills", &operation) { return Ok(response); }
            let value = self.request::<Value>("skillsmarket", json!({"name":name,"request":operation}))?;
            return Ok(Response::builder().header("Content-Type","application/json").header("Cache-Control","no-store")
                .body(serde_json::to_vec(&value)?)?);
        }
        if path == "/host/research-assets" {
            if method != "POST" {
                return Ok(Response::builder().status(405).body(b"Method refused".to_vec())?);
            }
            if body.len() > 64 * 1024 {
                return Ok(Response::builder().status(413).body(b"Request too large".to_vec())?);
            }
            let operation: Value = serde_json::from_slice(body)?;
            if let Err(response) = crate::capability_dispatch::admit_route("/host/research-assets", &operation) { return Ok(response); }
            let value = self.request::<Value>("research-assets", json!({"name":name,"request":operation}))?;
            return Ok(Response::builder().header("Content-Type", "application/json")
                .header("Cache-Control", "no-store").body(serde_json::to_vec(&value)?)?);
        }
        if path == "/host/automation" {
            anyhow::ensure!(method == "POST" && body.len() <= 256_000, "Invalid Automation request");
            let operation: Value = serde_json::from_slice(body)?;
            if let Err(response) = crate::capability_dispatch::admit_route("/host/automation", &operation) { return Ok(response); }
            let value=self.request::<Value>("automation", json!({"name":name,"request":operation}))?;
            return Ok(Response::builder().header("Content-Type","application/json").header("Cache-Control","no-store")
                .body(serde_json::to_vec(&value)?).unwrap());
        }
        if path == "/host/connectors" {
            let response = |status, value: Value| Response::builder().status(status)
                .header("Content-Type", "application/json").header("Cache-Control", "no-store")
                .body(serde_json::to_vec(&value).unwrap()).unwrap();
            if method != "POST" { return Ok(response(405, json!({"ok":false,"code":"MCP_HOST_METHOD"}))); }
            if body.len() > 131072 { return Ok(response(413, json!({"ok":false,"code":"MCP_ARGUMENT"}))); }
            if self.request::<Value>("connectors", json!({"name":name})).is_err() {
                return Ok(response(403, json!({"ok":false,"code":"MCP_HOST_FORBIDDEN"})));
            }
            let operation: Value = match serde_json::from_slice(body) {
                Ok(value) => value,
                Err(_) => return Ok(response(400, json!({"ok":false,"code":"MCP_ARGUMENT"}))),
            };
            if let Err(response) = crate::capability_dispatch::admit_route("/host/connectors", &operation) { return Ok(response); }
            return Ok(match self.connectors.as_ref().and_then(std::sync::Weak::upgrade).map(|owner| owner.request(operation)) {
                Some(Ok(value)) => response(200, value),
                _ => response(503, json!({"ok":false,"code":"MCP_HOST_UNAVAILABLE"})),
            });
        }
        let mut frame_sources = String::from("'self'");
        let (status, content_type, data) = if matches!(path, "/host/agent" | "/host/app-agent" | "/host/insights") {
            anyhow::ensure!(
                method == "POST" && body.len() <= 256_000,
                "Invalid App Host request"
            );
            let operation: Value = serde_json::from_slice(body)?;
            if let Err(response) = crate::capability_dispatch::admit_route(path, &operation) { return Ok(response); }
            let preparing = path == "/host/app-agent" && operation["operation"] == "prepare";
            let (action, fields) = if path == "/host/app-agent" {
                ("agentrun", json!({"name":name,"request":operation}))
            } else if path == "/host/agent" {
                ("agent", json!({"name":name,"request":operation}))
            } else {
                let mut fields = json!({"name":name});
                if let Some(thread) = operation.get("threadId") {
                    fields["threadId"] = thread.clone();
                }
                if let Some(project) = operation.get("projectId") {
                    fields["projectId"] = project.clone();
                }
                ("insights", fields)
            };
            let mut value: Value = self.request(action, fields)?;
            if preparing {value=value["context"].take();}
            (
                200,
                "application/json".to_string(),
                serde_json::to_vec(&value)?,
            )
        } else {
            let access: Access = self.request(if path.starts_with("/api/") {"resolve"} else {"resolve_static"}, json!({"name":name}))?;
            for origin in &access.frame_origins { frame_sources.push(' '); frame_sources.push_str(origin); }
            if matches!(path,"/api/workspaces"|"/api/harnesses") {
                anyhow::ensure!(method == "GET" && uri.query().is_none(),"Method refused");
                let value:Value=self.request("agentcatalog",json!({"name":name,"path":path}))?;
                return Ok(Response::builder().status(200).header("Content-Type","application/json").header("Cache-Control","no-store").body(serde_json::to_vec(&value)?)?);
            }
            if path.starts_with("/api/") {
                anyhow::ensure!(body.len() <= 16 * 1024 * 1024, "Request too large");
                let backend = access
                    .backend
                    .ok_or_else(|| anyhow::anyhow!("This App has no backend"))?;
                let target = format!(
                    "{}{}{}",
                    backend.url,
                    path,
                    uri.query()
                        .map(|query| format!("?{query}"))
                        .unwrap_or_default()
                );
                let mut backend_request = self
                    .client
                    .request(
                        reqwest::Method::from_bytes(method.as_str().as_bytes())?,
                        target,
                    )
                    .header("X-Pero-App-Token", backend.token)
                    .header(
                        "Content-Type",
                        request
                            .headers()
                            .get("Content-Type")
                            .and_then(|value| value.to_str().ok())
                            .unwrap_or("application/json"),
                    )
                    .body(body.clone());
                // The isolated page converter has a 180-second deadline. Keep
                // the transport alive until it can return its persisted result
                // or error, rather than reporting a 503 after only 30 seconds.
                if name == "paper-agent" && method == "POST" && path == "/api/numeric/layout" {
                    backend_request = backend_request.timeout(Duration::from_secs(210));
                }
                // Notebook's local parser is isolated with a 120-second deadline.
                if name == "notebook" && method == "POST" && path == "/api/source-extraction" {
                    backend_request = backend_request.timeout(Duration::from_secs(150));
                }
                let response = backend_request.send()?;
                let status = response.status().as_u16();
                let content_type = response
                    .headers()
                    .get("Content-Type")
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("application/json")
                    .to_string();
                (status, content_type, response.bytes()?.to_vec())
            } else {
                anyhow::ensure!(method == "GET", "Method refused");
                let asset_path=path.to_owned();
                let path = percent_encoding::percent_decode_str(&asset_path).decode_utf8()?;
                let assets = access
                    .root
                    .join(&access.entry)
                    .parent()
                    .unwrap()
                    .canonicalize()?;
                let file = access
                    .root
                    .join(path.trim_start_matches('/'))
                    .canonicalize()?;
                anyhow::ensure!(
                    file.starts_with(&assets) && file.is_file(),
                    "App asset unavailable"
                );
                (
                    200,
                    mime_guess::from_path(&file)
                        .first_or_octet_stream()
                        .to_string(),
                    std::fs::read(file)?,
                )
            }
        };
        Ok(Response::builder().status(status).header("Content-Type", content_type).header("Cache-Control", "no-store")
            .header("X-Content-Type-Options", "nosniff")
            .header("Content-Security-Policy", format!("default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; frame-src {frame_sources}; object-src 'none'; base-uri 'none'"))
            .body(data)?)
    }
}
