//! SDK presentation operations admitted by the visible native App panel.
use crate::{app::Workbench, native_app_surface::NativeAppPage, workspace::WorkspaceItem};
use gpui_kit::{
    Context, Entity, Window,
    component::{WindowExt, notification::Notification},
};
use pero_contracts::app_chat::AppChatScope;
use serde_json::{Value, json};

enum SdkReply {
    Immediate,
    Deferred,
}

impl Workbench {
    pub(crate) fn dispatch_native_app_sdk(
        &mut self,
        scope: &AppChatScope,
        view: &Entity<NativeAppPage>,
        message: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let item = WorkspaceItem::App {
            name: scope.app.clone(),
            panel: scope.panel.clone(),
        };
        let result = (|| -> anyhow::Result<SdkReply> {
            anyhow::ensure!(
                self.native_app_presented(&item, cx),
                "Open the App before using Host presentation"
            );
            let input = &message["input"];
            match message["operation"].as_str() {
                Some("mcp-settings") => {
                    anyhow::ensure!(
                        scope.app == "connectors",
                        "This App cannot edit Agent MCP connectors"
                    );
                    let reply_id = message["id"]
                        .as_str()
                        .filter(|id| !id.is_empty() && id.len() <= 128)
                        .ok_or_else(|| anyhow::anyhow!("invalid"))?;
                    self.begin_mcp_app(reply_id, &scope.app, &scope.panel, input, cx)
                        .map_err(|error| anyhow::anyhow!(error))?;
                    return Ok(SdkReply::Deferred);
                }
                Some("use-skill") => {
                    anyhow::ensure!(
                        scope.app == "connectors" || scope.app == "skills",
                        "Open installed skills from Customize"
                    );
                    let source = input["source"]
                        .as_str()
                        .filter(|source| {
                            source.starts_with("pero-market-skill:") && source.len() <= 4096
                        })
                        .ok_or_else(|| anyhow::anyhow!("Invalid installed skill source"))?;
                    let text = input["message"].as_str().unwrap_or_default();
                    anyhow::ensure!(
                        input
                            .get("message")
                            .is_none_or(serde_json::Value::is_string)
                            && text.len() <= 64000
                            && input.as_object().is_some_and(|value| value
                                .keys()
                                .all(|key| ["source", "message"].contains(&key.as_str()))),
                        "Invalid skill draft"
                    );
                    self.new_chat(cx);
                    self.chat
                        .update(cx, |chat, cx| chat.add_market_skill(source, text, cx));
                }
                Some("open-session") => {
                    anyhow::ensure!(
                        ["insights", "automations"].contains(&scope.app.as_str()),
                        "This App cannot open Host sessions"
                    );
                    let id = input["sessionId"]
                        .as_str()
                        .filter(|id| !id.trim().is_empty() && id.len() <= 128)
                        .ok_or_else(|| anyhow::anyhow!("Invalid session"))?;
                    anyhow::ensure!(
                        input.as_object().is_some_and(|value| value.len() == 1),
                        "Invalid session request"
                    );
                    anyhow::ensure!(
                        self.chat.read(cx).chats.iter().any(|chat| chat.id == id),
                        "Session is no longer available"
                    );
                    self.open_automation_session(id, cx);
                }
                Some("ontology-view-changed") => self.receive_ontology_view(scope, input)?,
                Some("open-research-source") => self.open_research_source(scope, input, cx)?,
                #[cfg(all(feature = "native-shell", target_os = "macos"))]
                Some("open-research-workspace") => {
                    anyhow::ensure!(
                        scope.app == "paper-agent" && scope.panel == "main",
                        "Open the research workspace from Papers"
                    );
                    crate::native_shell::open(
                        self.t("nav.research_workspace").to_owned(),
                        window,
                        cx,
                    );
                }
                Some("navigate") => {
                    let path = input["path"]
                        .as_str()
                        .ok_or_else(|| anyhow::anyhow!("Choose a Pero page"))?;
                    if let Some(target) = path.strip_prefix("/apps/") {
                        let mut parts = target.split('/');
                        let app = parts.next().unwrap_or_default();
                        let panel = parts.next().unwrap_or("main");
                        anyhow::ensure!(
                            parts.next().is_none() && self.apps.contains_panel(app, panel),
                            "App panel is unavailable"
                        );
                        self.open_app(app.into(), panel.into(), cx);
                    } else {
                        let page = if path == "/" {
                            "projects"
                        } else {
                            path.strip_prefix('/')
                                .ok_or_else(|| anyhow::anyhow!("Choose a local Pero page"))?
                        };
                        self.navigate(serde_json::from_value(json!(page))?, cx);
                    }
                }
                Some("notify") => {
                    let text = input["message"]
                        .as_str()
                        .filter(|text| !text.is_empty() && text.len() <= 4000)
                        .ok_or_else(|| anyhow::anyhow!("Invalid notification"))?
                        .to_owned();
                    let note = match input["type"].as_str().unwrap_or("info") {
                        "info" => Notification::info(text),
                        "success" => Notification::success(text),
                        "error" => Notification::error(text),
                        _ => anyhow::bail!("Invalid notification type"),
                    };
                    window.push_notification(note, cx);
                }
                Some("badge") => {
                    let count = input["count"]
                        .as_u64()
                        .filter(|count| *count <= 999999)
                        .ok_or_else(|| anyhow::anyhow!("Invalid App count"))?
                        as u32;
                    if count == 0 {
                        self.apps.badges.remove(&scope.app);
                    } else {
                        self.apps.badges.insert(scope.app.clone(), count);
                    }
                }
                _ => anyhow::bail!("Host presentation unavailable"),
            }
            Ok(SdkReply::Immediate)
        })();
        let reply = match result {
            Ok(SdkReply::Deferred) => None, // MCP settings replies when the Host finishes.
            Ok(SdkReply::Immediate) => {
                Some(json!({"type":"pero:app:sdk-result","id":message["id"],"ok":true}))
            }
            Err(error) => Some(
                json!({"type":"pero:app:sdk-result","id":message["id"],"ok":false,"error":error.to_string()}),
            ),
        };
        if let Some(reply) = reply {
            view.read(cx).send(reply, cx);
        }
        cx.notify();
    }
}
