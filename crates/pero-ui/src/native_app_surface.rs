//! Retained native App panels and their SDK context.
use crate::{
    app::Workbench,
    workspace::WorkspaceItem,
};
use gpui_kit::{base::ElementExt, component::{notification::Notification, WindowExt}, prelude::*, *};
use gpui_webview::WebView;
use pero_contracts::HostEvent;
use serde_json::{Value, json};
use std::time::Duration;

/// Cover stays up until the App posts `pero:app:ready`, then fades before the
/// native page is shown. The page paints above GPUI, so revealing it earlier
/// would hide the fade.
const OPENING_FADE: Duration = Duration::from_millis(320);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Opening {
    Cover,
    Dismissing,
    Open,
}

fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t < 0.5 {
        4. * t * t * t
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}

pub(crate) struct NativeAppPage {
    view: Option<Entity<WebView>>,
    paper: Option<Entity<crate::paper_workspace::PaperWorkspace>>,
    pub(crate) error: Option<String>,
    ready: bool,
    pub(crate) window_modal: bool,
    opening: Opening,
    shortcuts: pero_contracts::shortcuts::ShortcutMenu,
    location: Option<String>,
    context: Value,
    pending: std::collections::HashSet<String>,
    canvas_owner: bool,
    pub(crate) panel_size: Size<Pixels>,
    docling_live: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[allow(dead_code)]
    paper_chat: Option<Subscription>,
    _paper_link: Option<Subscription>,
    _paper_return: Option<Subscription>,
}
pub(crate) struct NativeAppMessage(pub Value);
impl EventEmitter<NativeAppMessage> for NativeAppPage {}
const BRIDGE: &str = r#"
addEventListener('message',event=>{
 if(event.source!==window)return;
 const message=event.data;
 if(!message||typeof message.type!=='string')return;
 if(message.type==='pero:app:panel-slot'||message.type==='pero:app:sdk'||message.type==='pero:app:examples'||message.type==='pero:app:ready'||message.type==='pero:app:window-modal'||message.type==='pero:app:chat'||message.type==='pero:artifact:compose'||message.type==='pero:artifact:select'||message.type==='pero:artifact:inline-action'||message.type==='pero:app-use:result'||message.type==='pero:app:open-session')window.ipc.postMessage(JSON.stringify(message));
 if(message.type==='pero:app:chat-slot')window.postMessage({type:'pero:app:chat-slot-result',id:message.id,active:false},'*');
});
addEventListener('pointerdown',()=>window.ipc.postMessage('{"type":"focus"}'),true);
"#;
impl NativeAppPage {
    pub(crate) fn sync_panel_bounds(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &App) {
        let size_changed = self.panel_size != bounds.size;
        self.panel_size = bounds.size;
        if size_changed {
            if let Some(paper) = self.paper.as_ref().map(Entity::downgrade) {
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                // Leave prepaint before changing the Paper entity and requesting layout.
                window.on_next_frame(move |_, cx| {
                    let _ = paper.update(cx, |paper, cx| paper.set_panel_size(width, height, cx));
                });
            }
        }
        if let Some(view) = &self.view {
            crate::native_web::clip_leading_corner(
                view.read(cx).raw(),
                crate::view::at_content_corner(bounds.origin),
            );
        }
    }
    pub(crate) fn set_shortcuts(&mut self, menu:pero_contracts::shortcuts::ShortcutMenu,cx:&App) {
        self.shortcuts=menu;
        self.publish_shortcuts(cx);
    }
    fn publish_shortcuts(&self,cx:&App) {
        if let Some(view)=&self.view {
            let menu=serde_json::to_string(&self.shortcuts).expect("shortcut menu");
            let _=view.read(cx).raw().evaluate_script(&format!("window.peroShortcutMenu={menu}"));
        }
    }

    pub(crate) fn new(
        name: String,
        entry: String,
        frame_origins: Vec<String>,
        paper_layout: Option<pero_contracts::workbench::PaperWorkspaceLayout>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let use_native_paper = name == "paper-agent";
        #[cfg(all(feature = "native-probe", target_os = "macos"))]
        let use_native_paper = use_native_paper && !crate::native_app_probe::uses_paper_webkit_fixture();
        if use_native_paper {
            return Self::paper_workspace(paper_layout.unwrap_or_default(), window, cx);
        }
        let (sender, receiver) = async_channel::unbounded();
        let loads = sender.clone();
        let links = sender.clone();
        let popups = sender.clone();
        let client = crate::native::apps();
        let owner = name.clone();
        let docling_live = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        #[cfg(target_os = "macos")]
        let (ipc_client, ipc_owner, ipc_live, ipc_replies) = (client.clone(), name.clone(), docling_live.clone(), sender.clone());
        #[cfg(target_os = "macos")]
        let ipc_generation = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let protocol_live = docling_live.clone();
        let allowed = format!("pero-app://{name}/");
        let ipc_origin = allowed.clone();
        let builder = wry::WebViewBuilder::new()
            .with_url(format!("pero-app://{name}/{entry}"))
            .with_initialization_script_for_main_only(BRIDGE, true)
            .with_initialization_script_for_main_only(include_str!("native_shortcuts.js"), true);
        #[cfg(target_os = "macos")]
        let builder = builder.with_initialization_script_for_main_only(include_str!("native_docling_bridge.js"), true);
        let builder = builder
            .with_asynchronous_custom_protocol("pero-app".into(), move |_, request, responder| {
                let client = client.clone();
                let name = owner.clone();
                let live = protocol_live.clone();
                std::thread::spawn(move || responder.respond(client.serve_scoped(&name, request,
                    || live.load(std::sync::atomic::Ordering::Acquire))));
            })
            .with_navigation_handler(move |uri| {
                if uri.starts_with(&allowed) || frame_origins.iter().any(|origin| uri == *origin || uri.strip_prefix(origin).is_some_and(|tail| tail.starts_with('/'))) {
                    return true;
                }
                let _ = links.try_send(json!({"type":"link","url":uri}));
                false
            })
            .with_new_window_req_handler(move |uri, _| {
                let _ = popups.try_send(json!({"type":"link","url":uri}));
                wry::NewWindowResponse::Deny
            })
            .with_on_page_load_handler(move |event, _| {
                if matches!(event, wry::PageLoadEvent::Finished) {
                    let _ = loads.try_send(json!({"type":"loaded"}));
                }
            })
            .with_ipc_handler(move |request| {
                if request.body().len() <= 256_000 {
                    if let Ok(message) = serde_json::from_str::<Value>(request.body()) {
                        #[cfg(target_os = "macos")]
                        if message["type"] == "pero:docling:request" {
                            let (client, owner, live, replies) = (ipc_client.clone(), ipc_owner.clone(), ipc_live.clone(), ipc_replies.clone());
                            let generation = ipc_generation.clone();
                            let received = generation.load(std::sync::atomic::Ordering::Acquire);
                            std::thread::spawn(move || {
                                if let Some(reply) = client.docling_from_frame(&owner, request,
                                    || live.load(std::sync::atomic::Ordering::Acquire) && generation.load(std::sync::atomic::Ordering::Acquire) == received,
                                    || { generation.fetch_add(1, std::sync::atomic::Ordering::AcqRel); }) {
                                    let _ = replies.try_send(reply);
                                }
                            });
                            return;
                        }
                        if !request.uri().to_string().starts_with(&ipc_origin) { return; }
                        let _ = sender.try_send(message);
                    }
                }
            });
        let (view, error) = match WebView::build(builder, window, cx) {
            Ok(mut view) => {
                #[cfg(target_os = "macos")]
                crate::native_accessibility::attach(window);
                view.hide();
                (Some(cx.new(|_| view)), None)
            }
            Err(error) => (None, Some(error.to_string())),
        };
        cx.spawn(async move |this, cx| {
            while let Ok(message) = receiver.recv().await {
                if this
                    .update(cx, |this, cx| {
                        match message["type"].as_str() {
                            Some("loaded" | "pero:app:ready") => {
                                this.publish_shortcuts(cx);
                                let became_ready = message["type"] == "pero:app:ready" && !this.ready;
                                this.ready |= message["type"] == "pero:app:ready";
                                if this.ready {
                                    if let Some(location)=this.location.take() {this.navigate(location,cx);}
                                }
                                if became_ready {
                                    this.dismiss_opening(cx);
                                }
                                this.send(
                                    json!({"type":"pero:app:context","context":this.context}),
                                    cx,
                                );
                            }
                            Some("pero:docling:result") => this.send(message, cx),
                            _ => cx.emit(NativeAppMessage(message)),
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(30))
                .await;
            let _ = this.update(cx, |this, cx| {
                if !this.ready && this.error.is_none() {
                    this.error = Some("The App did not finish loading. Retry opening it.".into());
                    if let Some(view) = &this.view {
                        view.update(cx, |view, cx| { if view.visible() { view.hide(); cx.notify(); } });
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        Self {
            shortcuts: pero_contracts::shortcuts::ShortcutMenu {entries:vec![]},
            view,
            paper: None,
            error,
            ready: false,
            window_modal: false,
            opening: Opening::Cover,
            location:None,
            context: Value::Null,
            pending: Default::default(),
            canvas_owner: name == "notebook",
            panel_size: Size::default(),
            docling_live,
            paper_chat: None,
            _paper_link: None,
            _paper_return: None,
        }
    }

    fn paper_workspace(
        layout: pero_contracts::workbench::PaperWorkspaceLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let paper = cx.new(|cx| crate::paper_workspace::PaperWorkspace::open(window, cx, &layout));
        let paper_chat = cx.subscribe(&paper, |_, _, event: &crate::paper_workspace::CompareDraft, cx| {
            let mut options = json!({"message": event.message, "mode": "replace"});
            if let Some(selection) = &event.selection {
                if event.revision >= 1 {
                    let object_id = if event.object_id.is_empty() { "paper-agent" } else { event.object_id.as_str() };
                    options["attachments"] = json!([{ "type": "app-object", "objectId": object_id, "revision": event.revision, "selection": selection }]);
                }
            }
            cx.emit(NativeAppMessage(json!({
                "type": "pero:app:chat",
                "id": "paper-compare",
                "options": options
            })));
        });
        Self {
            shortcuts: pero_contracts::shortcuts::ShortcutMenu { entries: vec![] },
            view: None,
            paper: Some(paper.clone()),
            error: None,
            ready: true,
            window_modal: false,
            opening: Opening::Open,
            location: None,
            context: Value::Null,
            pending: Default::default(),
            canvas_owner: false,
            panel_size: Size::default(),
            docling_live: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            paper_chat: Some(paper_chat),
            _paper_return: Some(cx.subscribe(&paper, |_, _, _: &crate::paper_workspace::ReturnToOntology, cx| {
                cx.emit(NativeAppMessage(json!({"type":"pero:app:return-to-ontology"})));
            })),
            _paper_link: Some(cx.subscribe(&paper, |_, _, event: &crate::paper_workspace::PaperLink, cx| {
                if crate::paper_workspace::open_link(&event.url) {
                    cx.emit(NativeAppMessage(json!({"type": "link", "url": event.url})));
                }
            })),
        }
    }

    /// `pero:app:ready` means the App SDK is mounted. The cover fades, then the
    /// native page is shown. Reduced motion skips the fade.
    fn dismiss_opening(&mut self, cx: &mut Context<Self>) {
        if self.opening != Opening::Cover {
            return;
        }
        if cx.reduce_motion() {
            self.opening = Opening::Open;
            return;
        }
        self.opening = Opening::Dismissing;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(OPENING_FADE).await;
            let _ = this.update(cx, |this, cx| {
                if this.opening == Opening::Dismissing {
                    this.opening = Opening::Open;
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn opening_cover(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let locale = self.context["locale"].as_str().unwrap_or("en");
        let chrome = pero_theme::Chrome::from_app(cx);
        pero_theme::opening_panel(
            "native-app-page-opening",
            pero_contracts::i18n::text(locale, "apps.loading_panel_kicker"),
            pero_contracts::i18n::text(locale, "apps.loading_panel"),
            pero_contracts::i18n::text(locale, "apps.loading_panel_hint"),
            chrome,
        )
        .absolute()
        .inset_0()
        .bg(chrome.palette.bg)
    }
    pub fn navigate(&mut self, location: String, cx: &mut Context<Self>) {
        self.navigate_with_citation(location, None, cx);
    }

    pub(crate) fn navigate_with_citation(&mut self, location: String, citation: Option<crate::paper_workspace::OntologyCitation>, cx: &mut Context<Self>) {
        if let Some(paper) = &self.paper {
            paper.update(cx, |paper, cx| paper.open_location_with_citation(&location, citation, cx));
            return;
        }
        if self.ready {self.send(json!({"type":"pero:app:location","location":location}),cx);}
        else {self.location=Some(location);}
    }
    pub(crate) fn focus(&self, window: &mut Window, cx: &mut App) {
        if let Some(view) = &self.view {
            view.update(cx, |view, cx| view.focus_page(window, cx));
        }
    }
    pub fn insert_text(&self, text: &str, cx: &App) -> bool {
        let Some(view) = &self.view else {
            return false;
        };
        let Ok(literal) = serde_json::to_string(text) else {
            return false;
        };
        let script = format!(
            "(function(){{const text={literal};const el=document.activeElement;if(!(el instanceof HTMLInputElement||el instanceof HTMLTextAreaElement))return;const proto=el instanceof HTMLTextAreaElement?HTMLTextAreaElement.prototype:HTMLInputElement.prototype;const set=Object.getOwnPropertyDescriptor(proto,'value').set;const start=el.selectionStart??el.value.length;const end=el.selectionEnd??start;set.call(el,el.value.slice(0,start)+text+el.value.slice(end));const caret=start+text.length;el.selectionStart=el.selectionEnd=caret;el.dispatchEvent(new InputEvent('input',{{bubbles:true,inputType:'insertFromPaste',data:text}}));}})()"
        );
        let _ = view.read(cx).raw().evaluate_script(&script);
        true
    }
    pub fn perform_edit(&self, command: &str, cx: &App) -> bool {
        #[cfg(target_os = "macos")]
        {
            let Some(view) = &self.view else {
                return false;
            };
            return crate::native_web::edit_macos(view.read(cx).raw(), command);
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (command, cx);
            false
        }
    }
    pub(crate) fn paper_entity(&self) -> Option<Entity<crate::paper_workspace::PaperWorkspace>> {
        self.paper.clone()
    }

    pub fn send(&self, message: Value, cx: &App) {
        if let Some(view) = &self.view {
            let _ = view
                .read(cx)
                .raw()
                .evaluate_script(&format!("window.postMessage({message},'*')"));
        }
    }
    pub(crate) fn sync(&mut self, mut context: Value, cx: &mut Context<Self>) {
        context["titlebar"]=json!(true);
        context["hostColumnHeader"]=json!(true);
        if !context["active"].as_bool().unwrap_or(false) || self.error.is_some() {
            if let Some(view) = &self.view {
                view.update(cx, |view, cx| { if view.visible() { view.hide(); cx.notify(); } });
            }
        }
        if self.context != context {
            if let Some(view) = &self.view {
                let theme = if context["dark"] == true {
                    wry::Theme::Dark
                } else {
                    wry::Theme::Light
                };
                view.update(cx, |view, _| {
                    let _ = view.set_theme(theme);
                });
            }
            self.context = context;
            if let Some(paper) = &self.paper {
                if let Some(locale) = self.context["locale"].as_str() {
                    let locale = locale.to_string();
                    paper.update(cx, |paper, cx| paper.set_locale(&locale, cx));
                }
            }
            self.send(
                json!({"type":"pero:app:context","context":self.context}),
                cx,
            );
        }
    }
    #[cfg(feature = "native-probe")]
    pub fn inspect(
        &self,
        script: &str,
        cx: &App,
        callback: impl Fn(String) + Send + 'static,
    ) -> anyhow::Result<()> {
        self.view
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("App WebView unavailable"))?
            .read(cx)
            .raw()
            .evaluate_script_with_callback(script, callback)?;
        Ok(())
    }
}
impl NativeAppPage {
    pub(crate) fn failure(&self) -> Option<&str> {
        self.error.as_deref()
    }
}

impl Drop for NativeAppPage {
    fn drop(&mut self) {
        // A request queued before tab close may not reach prepare until later.
        // Its native confirmation must still be refused after the owner is gone.
        self.docling_live.store(false, std::sync::atomic::Ordering::Release);
        if self.canvas_owner { crate::native::apps().cancel_canvas_confirmation(); }
    }
}
impl Render for NativeAppPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.error.is_none() && self.context["active"] != false;
        let reveal = active && self.opening == Opening::Open;
        if let Some(view) = &self.view {
            view.update(cx, |view, cx| {
                if view.visible() != reveal {
                    let _ = view.set_visible(reveal);
                    cx.notify();
                }
            });
        }
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .children(self.view.clone().filter(|_| reveal))
            .children(self.paper.clone().filter(|_| reveal))
            .when(active && self.opening == Opening::Cover, |el| {
                el.child(self.opening_cover(cx))
            })
            .when(active && self.opening == Opening::Dismissing, |el| {
                el.child(
                    self.opening_cover(cx).with_animation(
                        "native-app-opening-dismiss",
                        Animation::new(OPENING_FADE).with_easing(ease_in_out),
                        |cover, delta| cover.opacity(1. - delta),
                    ),
                )
            })
    }
}
pub(crate) struct RetainedApp {
    pub view: Entity<NativeAppPage>,
    _subscription: Subscription,
    _observation: Subscription,
    _paper_split: Option<Subscription>,
    _paper_sidebar: Option<Subscription>,
}
impl Workbench {
    pub(crate) fn set_native_ontology_view(&mut self, destination: crate::apps::OntologyView, cx: &mut Context<Self>) {
        let key = ("research-ontology".to_owned(), "main".to_owned());
        if let Some(page) = self.native_app_pages.get(&key) {
            page.view.read(cx).send(json!({"type":"pero:app:ontology-view","view":destination}), cx);
            self.apps.ontology_view = destination;
            cx.notify();
        }
    }

    pub(crate) fn active_native_paper(&self, cx: &App) -> Option<Entity<crate::paper_workspace::PaperWorkspace>> {
        let Some(WorkspaceItem::App { name, panel }) = self.navigation.current() else {
            return None;
        };
        if name != "paper-agent" {
            return None;
        }
        self.native_app_pages.get(&(name.clone(), panel.clone()))?.view.read(cx).paper_entity()
    }

    pub(crate) fn paste_app_text(&self, cx: &App) -> bool {
        #[cfg(not(target_family = "wasm"))]
        {
            if !self.layout.embedded_surface_visible {
                return false;
            }
            let Some(WorkspaceItem::App { name, panel }) = self.navigation.current() else {
                return false;
            };
            let Some(page) = self.native_app_pages.get(&(name.clone(), panel.clone())) else {
                return false;
            };
            let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
                return page.view.read(cx).perform_edit("paste", cx);
            };
            return page.view.read(cx).insert_text(&text, cx);
        }
        #[cfg(target_family = "wasm")]
        {
            let _ = cx;
            false
        }
    }
    pub(crate) fn native_app_rpc(&mut self,event:HostEvent,_window:&mut Window,cx:&mut Context<Self>) {
        #[cfg(target_os="macos")]
        if event.data["action"] == "browser" {
            self.native_browser_rpc(event, _window, cx);
            return;
        }
        #[cfg(target_os="macos")]
        if matches!(event.data["action"].as_str(), Some("chrome-site-approval" | "chrome-diagnostic-approval" | "chrome-site-tool-approval")) {
            self.native_chrome_approval(event, _window, cx);
            return;
        }
        let id=event.request_id.unwrap_or_default();
        let input=event.data;
        let apps=crate::native::apps();
        let result=(|| -> anyhow::Result<Option<Value>> {
            match input["action"].as_str() {
                #[cfg(target_os="macos")]
                Some("sidebar") => Ok(Some(self.native_sidebar(
                    input["thread"].as_str().ok_or_else(||anyhow::anyhow!("Missing conversation"))?,
                    serde_json::from_value(input["request"].clone())?, _window, cx
                )?)),
                Some("selected")=>{
                    let chat=self.chat.read(cx);
                    Ok(Some(chat.active_chat.and_then(|index|chat.chats.get(index)).map(|chat|json!(chat.id)).unwrap_or(Value::Null)))
                }
                Some("written")=>{
                    let app=input["event"]["data"]["app"].as_str().unwrap_or_default();
                    for ((name,_),view) in &self.native_app_pages { if name==app { view.view.read(cx).send(json!({"type":"pero:app:data-changed"}),cx); view.view.read(cx).send(json!({"type":"pero:app:event","event":"app:written","value":{"app":app}}),cx); if let Some(paper) = view.view.read(cx).paper_entity() { paper.update(cx, |paper, cx| paper.host_data_changed(cx)); } } }
                    Ok(Some(Value::Null))
                }
                Some("page")=>{
                    let app=input["scope"]["app"].as_str().ok_or_else(||anyhow::anyhow!("Choose an App"))?;
                    let panel=input["scope"]["panel"].as_str().ok_or_else(||anyhow::anyhow!("Choose a panel"))?;
                    let view=self.native_app_pages.get(&(app.into(),panel.into())).ok_or_else(||anyhow::anyhow!("App not mounted"))?;
                    match input["request"]["action"].as_str() {
                        Some("status")=>Ok(Some(json!({"app":app,"panel":panel,"instance":format!("{:?}",view.view.entity_id()),"visible":view.view.read(cx).context["active"],"active":view.view.read(cx).context["active"],"operable":false,"capturable":false,"rect":{"x":0,"y":0,"width":0,"height":0}}))),
                        Some("semantic")=>{
                            anyhow::ensure!(input["request"]["instance"]==format!("{:?}",view.view.entity_id()),"App instance changed");
                            let paper = view.view.read(cx).paper_entity();
                            if let Some(paper) = paper {
                                let listed = paper.read(cx).app_objects();
                                let target = input["request"]["target"].as_str().unwrap_or("paper-agent");
                                let objects: Vec<_> = listed.into_iter().filter(|object| object["id"].as_str() == Some(target)).collect();
                                return Ok(Some(json!({"objects": objects})));
                            }
                            view.view.update(cx,|view,cx|{view.pending.insert(id.clone());view.send(json!({"type":"pero:app-use:request","id":id,"request":input["request"]}),cx);});
                            Ok(None)
                        }
                        Some("observe" | "verify" | "invoke") if view.view.read(cx).paper_entity().is_some() => {
                            anyhow::ensure!(input["request"]["instance"]==format!("{:?}",view.view.entity_id()),"App instance changed");
                            let paper = view.view.read(cx).paper_entity().expect("paper");
                            let request = &input["request"];
                            match request["action"].as_str() {
                                Some("observe") => Ok(Some(paper.read(cx).app_observation())),
                                Some("verify") => {
                                    let target = request["target"].as_str().unwrap_or("");
                                    let key = request["key"].as_str().unwrap_or("");
                                    if target.is_empty() || key.is_empty() || key.len() > 128 {
                                        anyhow::bail!("Verification needs a target and state key");
                                    }
                                    paper.read(cx).app_verify(target, key, &request["equals"]).map_err(anyhow::Error::msg).map(Some)
                                }
                                Some("invoke") => {
                                    let target = request["target"].as_str().unwrap_or("");
                                    let name = request["name"].as_str().unwrap_or("");
                                    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
                                    let revision = request.get("revision").and_then(Value::as_u64).or_else(|| request["expectedRevisions"]["objects"].get(target).and_then(Value::as_u64));
                                    if target.is_empty() || name.is_empty() || !params.is_object() || revision.is_none() {
                                        anyhow::bail!("Invocation needs an object, action, parameters and observed revision");
                                    }
                                    paper.update(cx, |paper, cx| paper.app_invoke(target, name, &params, revision.unwrap_or(0), cx)).map_err(anyhow::Error::msg).map(Some)
                                }
                                _ => anyhow::bail!("Native App UI operation is unavailable"),
                            }
                        }
                        _=>anyhow::bail!("Native App UI operation is unavailable"),
                    }
                }
                _=>anyhow::bail!("Unknown native App request"),
            }
        })();
        match result { Ok(None)=>{}, Ok(Some(value))=>apps.shell_reply(&id,Ok(value)), Err(error)=>{eprintln!("Native App request failed: {error}");apps.shell_reply(&id,Err(error))} }
    }

    pub(crate) fn receive_native_app(
        &mut self,
        event: &HostEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.kind == "apps_error" { self.receive_native_panel_failure(event,cx); }
        if event.kind != "apps_opened" { return; }
        #[derive(serde::Deserialize)]
        struct Open {
            name: String,
            panel: String,
            entry: String,
            #[serde(default, rename = "frameOrigins")]
            frame_origins: Vec<String>,
        }
        let Ok(open) = serde_json::from_value::<Open>(event.data.clone()) else {
            return;
        };
        let item = WorkspaceItem::App {
            name: open.name.clone(),
            panel: open.panel.clone(),
        };
        let project_insights = open.name == "insights" && open.panel == "main" && self.apps.project_insights_requested;
        if (!project_insights && !self.navigation.items().contains(&item) && !self.native_panel_retained(&open.name, &open.panel))
            || !self.apps.contains_panel(&open.name, &open.panel)
        {
            return;
        }
        let paper_agent = open.name == "paper-agent";
        let key = (open.name, open.panel);
        if self.native_app_pages.contains_key(&key) {
            return;
        }
        let paper_layout = paper_agent.then(|| self.preferences.paper_workspace);
        let view = cx.new(|cx| {
            NativeAppPage::new(
                key.0.clone(),
                open.entry,
                open.frame_origins,
                paper_layout,
                window,
                cx,
            )
        });
        let menu=self.preferences.shortcuts.menu(crate::shortcuts::platform(cx));
        view.update(cx,|view,cx|view.set_shortcuts(menu,cx));
        // The parent owns the failure view, including a WebView's loading timeout.
        let observation = cx.observe(&view, |_, _, cx| cx.notify());
        let scope = pero_contracts::AppChatScope {
            app: key.0.clone(),
            panel: key.1.clone(),
        };
        if self.pending_app_location.as_ref().is_some_and(|address|address.scope==scope) {
            let address=self.pending_app_location.take().unwrap();
            let citation = (scope.app == "paper-agent").then(|| self.apps.pending_ontology_citation.take()).flatten();
            view.update(cx,|view,cx|view.navigate_with_citation(address.location, citation, cx));
        }
        let subscription = cx.subscribe_in(&view, window, move |this, view, event: &NativeAppMessage, window, cx| {
            let message = &event.0;
            let item = WorkspaceItem::App { name: scope.app.clone(), panel: scope.panel.clone() };
            if message["type"] == "pero:app:window-modal" {
                if let Some(open) = message["open"].as_bool() {
                    if !open || this.native_app_presented(&item, cx) {
                        view.update(cx, |page, cx| {
                            page.window_modal = open;
                            if open && window.is_window_active() {
                                page.focus(window, cx);
                            }
                        });
                        cx.notify();
                    }
                }
                return;
            }
            if message["type"] == "pero:shortcut" && this.native_app_presented(&item, cx) {
                if let Ok(command)=serde_json::from_value::<pero_contracts::shortcuts::CommandId>(message["command"].clone()) {
                    if command.application_entry() {this.execute_shortcut(command,window,cx);}
                }
                return;
            }
            if message["type"] == "pero:app:panel-slot" { this.receive_native_panel_slot(&scope,message,cx); return; }
            if message["type"] == "pero:app:sdk" {
                let mut deferred = false;
                let result = (|| -> anyhow::Result<()> {
                    anyhow::ensure!(this.native_app_presented(&item, cx), "Open the App before using Host presentation");
                    let input = &message["input"];
                    match message["operation"].as_str() {
                        Some("mcp-settings") => {
                            anyhow::ensure!(scope.app == "connectors", "This App cannot edit Agent MCP connectors");
                            let reply_id = message["id"].as_str().filter(|id| !id.is_empty() && id.len() <= 128).ok_or_else(|| anyhow::anyhow!("invalid"))?;
                            this.begin_mcp_app(reply_id, &scope.app, &scope.panel, input, cx).map_err(|error| anyhow::anyhow!(error))?;
                            deferred = true;
                        }
                        Some("use-skill") => {
                            anyhow::ensure!(scope.app == "connectors" || scope.app == "skills", "Open installed skills from Customize");
                            let source = input["source"].as_str().filter(|source|source.starts_with("pero-market-skill:") && source.len() <= 4096).ok_or_else(||anyhow::anyhow!("Invalid installed skill source"))?;
                            let text = input["message"].as_str().unwrap_or_default();
                            anyhow::ensure!(input.get("message").is_none_or(serde_json::Value::is_string) && text.len() <= 64000 && input.as_object().is_some_and(|value|value.keys().all(|key|["source","message"].contains(&key.as_str()))), "Invalid skill draft");
                            this.new_chat(cx);
                            this.chat.update(cx,|chat,cx|chat.add_market_skill(source,text,cx));
                        }
                        Some("open-session") => {
                            anyhow::ensure!(["insights", "automations"].contains(&scope.app.as_str()), "This App cannot open Host sessions");
                            let id = input["sessionId"].as_str().filter(|id| !id.trim().is_empty() && id.len() <= 128).ok_or_else(|| anyhow::anyhow!("Invalid session"))?;
                            anyhow::ensure!(input.as_object().is_some_and(|value| value.len() == 1), "Invalid session request");
                            anyhow::ensure!(this.chat.read(cx).chats.iter().any(|chat| chat.id == id), "Session is no longer available");
                            this.open_automation_session(id, cx);
                        }
                        Some("ontology-view-changed") => {
                            anyhow::ensure!(scope.app == "research-ontology" && scope.panel == "main", "Only Ontology owns its sidebar selection");
                            this.apps.ontology_view = serde_json::from_value(input["view"].clone())?;
                        }
                        Some("open-research-source") => {
                            anyhow::ensure!(scope.panel == "main", "This panel cannot open research evidence");
                            anyhow::ensure!(input.as_object().is_some_and(|value| value.keys().all(|key| matches!(key.as_str(), "href" | "citation"))), "Invalid research source request");
                            let href = input["href"].as_str().ok_or_else(|| anyhow::anyhow!("Research source location is required"))?;
                            let address = match scope.app.as_str() {
                                "notebook" => pero_contracts::app_chat::AppLocation::notebook_source(href),
                                "research-ontology" => pero_contracts::app_chat::AppLocation::project_source(href),
                                _ => None,
                            }.ok_or_else(|| anyhow::anyhow!("Invalid research source location"))?;
                            anyhow::ensure!(this.apps.contains_panel(&address.scope.app, &address.scope.panel), "Research source App is unavailable");
                            if let Some(context) = input.get("citation") {
                                anyhow::ensure!(scope.app == "research-ontology" && address.scope.app == "paper-agent", "Invalid citation owner");
                                let citation = crate::paper_workspace::OntologyCitation::from_input(context)
                                    .ok_or_else(|| anyhow::anyhow!("Invalid citation context"))?;
                                this.open_app_citation(address, citation, cx);
                            } else {
                                this.open_app_location(address, cx);
                            }
                        }
                        #[cfg(all(feature = "native-shell", target_os = "macos"))]
                        Some("open-research-workspace") => {
                            anyhow::ensure!(scope.app == "paper-agent" && scope.panel == "main", "Open the research workspace from Papers");
                            crate::native_shell::open(this.t("nav.research_workspace").to_owned(), window, cx);
                        }
                        Some("navigate") => {
                            let path=input["path"].as_str().ok_or_else(||anyhow::anyhow!("Choose a Pero page"))?;
                            if let Some(target)=path.strip_prefix("/apps/") {
                                let mut parts=target.split('/');let app=parts.next().unwrap_or_default();let panel=parts.next().unwrap_or("main");
                                anyhow::ensure!(parts.next().is_none() && this.apps.contains_panel(app,panel), "App panel is unavailable");
                                this.open_app(app.into(),panel.into(),cx);
                            } else {
                                let page=if path=="/" {"projects"} else {path.strip_prefix('/').ok_or_else(||anyhow::anyhow!("Choose a local Pero page"))?};
                                this.navigate(serde_json::from_value(json!(page))?,cx);
                            }
                        }
                        Some("notify") => {
                            let text=input["message"].as_str().filter(|text|!text.is_empty() && text.len()<=4000).ok_or_else(||anyhow::anyhow!("Invalid notification"))?.to_owned();
                            let note=match input["type"].as_str().unwrap_or("info") { "info"=>Notification::info(text),"success"=>Notification::success(text),"error"=>Notification::error(text),_=>anyhow::bail!("Invalid notification type") };
                            window.push_notification(note,cx);
                        }
                        Some("badge") => {
                            let count=input["count"].as_u64().filter(|count|*count<=999999).ok_or_else(||anyhow::anyhow!("Invalid App count"))? as u32;
                            if count==0 {this.apps.badges.remove(&scope.app);}else{this.apps.badges.insert(scope.app.clone(),count);}
                        }
                        _ => anyhow::bail!("Host presentation unavailable"),
                    }
                    Ok(())
                })();
                if !deferred {
                    let reply=match result {Ok(())=>json!({"type":"pero:app:sdk-result","id":message["id"],"ok":true}),Err(error)=>json!({"type":"pero:app:sdk-result","id":message["id"],"ok":false,"error":error.to_string()})};
                    view.read(cx).send(reply,cx);
                }
                cx.notify();
            }
            if message["type"] == "pero:app:examples" {this.receive_app_examples(scope.clone(),message["state"].clone(),cx);}
            if message["type"] == "focus" {
                let focused = this.native_panel_owner(&item).unwrap_or_else(|| item.clone());
                this.focus_surface_item(&focused, window, cx);
            }
            if message["type"] == "pero:app:return-to-ontology"
                && scope.app == "paper-agent" && scope.panel == "main"
                && this.native_app_presented(&item, cx)
            {
                // Re-select the retained WebView without sending a new location:
                // the selected edge, evidence and viewport are still there.
                this.open_app("research-ontology".into(), "main".into(), cx);
                cx.notify();
            }
            if message["type"] == "link" {this.web_command(json!({"action":"web_open","url":message["url"]}),window,cx);}
            if message["type"] == "pero:app-use:result" {
                if let Some(id) = message["id"].as_str() {
                    let expected = view.update(cx,|view,_|view.pending.remove(id));
                    if expected {
                        let result = if message["ok"] == true { Ok(message["value"].clone()) } else { Err(anyhow::anyhow!("{}", message["error"])) };
                        crate::native::apps().shell_reply(id,result);
                    }
                }
            }
            if message["type"] == "pero:app:open-session" && scope.app=="automations" && this.native_app_presented(&item, cx) {
                if let Some(id)=message["sessionId"].as_str() {this.open_automation_session(id,cx);}
            }
            if message["type"] == "pero:app:chat" {
                let project_insights = scope.app == "insights" && this.project_insights_id().is_some();
                let result = (|| -> anyhow::Result<String> {
                    anyhow::ensure!(this.native_app_presented(&item, cx), "Show the App before opening its conversation");
                    if project_insights {
                        this.open_project_insights_discussion(scope.clone(), cx);
                    } else {
                        this.chat.update(cx, |chat, cx| chat.open_app_draft(scope.clone(), cx));
                    }
                    let chat = this.chat.read(cx);
                    Ok(chat.active_chat.and_then(|index|chat.chats.get(index)).ok_or_else(||anyhow::anyhow!("Open Chat and retry"))?.id.clone())
                })();
                let id = message["id"].clone();
                let options = message["options"].clone();
                match result {
                    Err(error) => view.read(cx).send(json!({"type":"pero:app:chat-result","id":id,"ok":false,"error":error.to_string()}),cx),
                    Ok(thread) => {
                        let scope=scope.clone(); let page=view.clone(); let apps=crate::native::apps();
                        cx.spawn_in(window,async move |this,cx| {
                            let request=json!({"operation":"app-context","scope":scope,"thread":thread,"options":options.clone()});
                            let result=cx.background_executor().spawn(async move {apps.context(request)}).await;
                            let _=this.update_in(cx,|this,_,cx| {
                                let reply=match result {
                                    Ok(contexts)=>{
                                        if !project_insights { this.set_chat_dock(true,cx); }
                                        let mut insertion=HostEvent::new("compose_context",None,options["message"].as_str().unwrap_or_default().to_owned());
                                        insertion.data=json!({"thread_id":thread,"contexts":contexts,"replace":options["mode"]=="replace"});
                                        this.chat.update(cx,|chat,cx|chat.receive(&insertion,cx));
                                        json!({"type":"pero:app:chat-result","id":id,"ok":true,"value":{"threadId":thread}})
                                    }
                                    Err(error)=>json!({"type":"pero:app:chat-result","id":id,"ok":false,"error":error.to_string()}),
                                };
                                page.read(cx).send(reply,cx);
                                cx.notify();
                            });
                        }).detach();
                    }
                }
            }
        });
        let paper = view.read(cx).paper_entity();
        let paper_sidebar = paper.as_ref().map(|paper| {
            let mut rendered = (paper.read(cx).sidebar_items(), paper.read(cx).ontology_citation_tray_visible());
            cx.observe(paper, move |this, paper, cx| {
                let items = (paper.read(cx).sidebar_items(), paper.read(cx).ontology_citation_tray_visible());
                if items != rendered {
                    rendered = items;
                    if this.active_native_paper(cx).as_ref().is_some_and(|active| active == &paper) {
                        cx.notify();
                    }
                }
            })
        });
        let paper_split = paper.map(|paper| {
            cx.subscribe(&paper, |this, _, event: &crate::paper_workspace::PaperSplitPersist, cx| {
                let mut preferences = this.preferences.clone();
                preferences.paper_workspace = event.0;
                this.save_preferences(preferences, cx);
            })
        });
        self.native_app_pages.insert(
            key,
            RetainedApp {
                view,
                _subscription: subscription,
                _observation: observation,
                _paper_split: paper_split,
                _paper_sidebar: paper_sidebar,
            },
        );
        cx.notify();
    }
    pub(crate) fn sync_native_apps(&mut self, cx: &mut Context<Self>) {
        self.native_panel_slots.retain(|_, slot| self.navigation.items().contains(&WorkspaceItem::App { name: slot.owner.app.clone(), panel: slot.owner.panel.clone() }));
        let paper_pages = self.native_app_pages.keys().filter(|(name, _)| name == "paper-agent").count();
        let embedded = self.native_app_pages.keys().filter(|(name,panel)| self.native_panel_retained(name,panel)).cloned().collect::<std::collections::BTreeSet<_>>();
        self.native_app_pages.retain(|(name, panel), page| {
            let project_insights = name == "insights" && panel == "main" && self.apps.project_insights_requested;
            let keep = (project_insights || self.navigation.items().contains(&WorkspaceItem::App {
                name: name.clone(),
                panel: panel.clone(),
            }) || embedded.contains(&(name.clone(),panel.clone()))) && self.apps.retains_panel(name, panel);
            if !keep {
                page.view.read(cx).docling_live.store(false, std::sync::atomic::Ordering::Release);
                if name == "notebook" { crate::native::apps().cancel_canvas_confirmation(); }
            }
            keep
        });
        if self.native_app_pages.keys().filter(|(name, _)| name == "paper-agent").count() < paper_pages {
            crate::native::apps().cancel_docling_confirmation();
        }
        for ((name, panel), page) in &self.native_app_pages {
            let item = WorkspaceItem::App {
                name: name.clone(),
                panel: panel.clone(),
            };
            let active = self.native_app_presented(&item, cx);
            page.view.update(cx, |view,cx| {
                let mut context = json!({"active":active,"dark":pero_theme::UiAppearance::global(cx).dark,"appearance":pero_theme::UiAppearance::global(cx),"locale":self.locale});
                #[cfg(all(feature = "native-shell", target_os = "macos"))]
                if name == "paper-agent" && panel == "main" {
                    context["nativeResearchWorkspace"] = json!(true);
                }
                if name == "research-ontology" && panel == "main" {
                    context["ontologySidebar"] = json!(!self.sidebar_collapsed);
                    context["ontologyCitation"] = json!(true);
                }
                if name == "insights" {
                    context["projectId"] = if active { json!(self.project_insights_id()) } else { view.context["projectId"].clone() };
                }
                view.sync(context,cx);
            });
        }
    }
    pub(crate) fn native_app_content(
        &self,
        name: &str,
        panel: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.apps.preparation.as_ref().is_some_and(|value| value.name == name && value.phase != "ready") {
            return self.app_preparation_content(true, cx);
        }
        let page = self.native_app_pages.get(&(name.into(), panel.into()));
        let error = page
            .and_then(|page| page.view.read(cx).error.clone())
            .or_else(|| self.apps.panel_open_error(name, panel, page.is_some()).map(str::to_owned));
        let key = (name.to_owned(), panel.to_owned());
        let name = name.to_owned();
        let panel = panel.to_owned();
        let chrome = pero_theme::Chrome::from_app(cx);
        let embedded_panels = self.native_panel_elements(&key.0, &key.1, cx);
        let clip_key = key.clone();
        let clip = error.is_none();
        let owner = cx.entity().clone();
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .when_some(error.clone(), |el, error| {
                let diagnostics = format!("App: {name}\nPanel: {panel}\n{error}");
                let header_owns_retry = self.focused_app().is_some_and(|(active, active_panel)| active == name && active_panel == panel);
                el.child(
                    pero_theme::feedback("native-app-error-feedback", self.t("apps.open_failed"), self.t("apps.open_failed_hint"),
                        pero_theme::FeedbackKind::Error, chrome)
                        .child(pero_theme::feedback_actions([
                            (!header_owns_retry).then(|| pero_theme::action_button("native-app-retry", self.t("apps.retry_open"),
                                pero_theme::ActionKind::Primary, chrome, cx)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.native_app_pages.remove(&(name.clone(), panel.clone()));
                                    if name == "insights" && this.project_insights_id().is_some() {
                                        this.apps.project_insights_requested = false;
                                    } else {
                                        this.pending_app=Some((name.clone(),panel.clone()));
                                    }
                                    this.refresh_apps(cx);
                                })).into_any_element()),
                            Some(pero_theme::action_button("native-app-error-details", self.t(if self.apps.error_details_open {
                                    "apps.hide_diagnostics"
                                } else { "apps.show_diagnostics" }), pero_theme::ActionKind::Ghost, chrome, cx)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.apps.error_details_open = !this.apps.error_details_open;
                                    cx.notify();
                                })).into_any_element()),
                        ].into_iter().flatten(), chrome))
                        .when(self.apps.error_details_open, |el| el.child(
                            div().flex().flex_col().gap(px(8.)).min_w_0()
                                .child(pero_theme::feedback_details("native-app-diagnostics", error, chrome))
                                .child(div().flex().child(
                                    pero_theme::action_button("native-app-copy-diagnostics", self.t("apps.copy_diagnostics"),
                                        pero_theme::ActionKind::Ghost, chrome, cx)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(diagnostics.clone()));
                                            window.push_notification(Notification::success(this.t("content.copied")), cx);
                                        }))))))
                )
            })
            .when(
                error.is_none() && self.layout.embedded_surface_visible,
                |el| {
                    if let Some(page) = self.native_app_pages.get(&key) {
                        el.child(page.view.clone())
                    } else {
                        el.child(pero_theme::opening_panel(
                            "native-app-loading-feedback",
                            self.t("apps.loading_panel_kicker"),
                            self.t("apps.loading_panel"),
                            self.t("apps.loading_panel_hint"),
                            chrome,
                        ))
                    }
                },
            )
            .children(embedded_panels)
            .on_prepaint(move |bounds, window, cx| {
                if !clip {
                    return;
                }
                let _ = owner.update(cx, |this, cx| {
                    if let Some(page) = this.native_app_pages.get(&clip_key) {
                        page.view.update(cx, |view,cx| view.sync_panel_bounds(bounds,window,cx));
                    }
                });
            })
            .into_any_element()
    }
}
