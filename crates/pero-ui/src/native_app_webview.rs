//! The Wry connection for a retained App panel. Surface owns its lifetime and
//! presentation; this module binds the App origin, resource protocol and IPC.
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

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

pub(super) fn builder(
    name: &str,
    entry: &str,
    frame_origins: Vec<String>,
    live: Arc<AtomicBool>,
    sender: async_channel::Sender<Value>,
) -> wry::WebViewBuilder<'static> {
    let loads = sender.clone();
    let links = sender.clone();
    let popups = sender.clone();
    let client = crate::native::apps();
    let owner = name.to_owned();
    #[cfg(target_os = "macos")]
    let (ipc_client, ipc_owner, ipc_live, ipc_replies) = (
        client.clone(),
        name.to_owned(),
        live.clone(),
        sender.clone(),
    );
    #[cfg(target_os = "macos")]
    let ipc_generation = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let protocol_live = live;
    let allowed = format!("pero-app://{name}/");
    let ipc_origin = allowed.clone();
    let builder = wry::WebViewBuilder::new()
        .with_url(format!("pero-app://{name}/{entry}"))
        .with_initialization_script_for_main_only(BRIDGE, true)
        .with_initialization_script_for_main_only(include_str!("native_shortcuts.js"), true);
    #[cfg(target_os = "macos")]
    let builder = builder
        .with_initialization_script_for_main_only(include_str!("native_docling_bridge.js"), true);
    builder
        .with_asynchronous_custom_protocol("pero-app".into(), move |_, request, responder| {
            let client = client.clone();
            let name = owner.clone();
            let live = protocol_live.clone();
            std::thread::spawn(move || {
                responder
                    .respond(client.serve_scoped(&name, request, || live.load(Ordering::Acquire)))
            });
        })
        .with_navigation_handler(move |uri| {
            if uri.starts_with(&allowed)
                || frame_origins.iter().any(|origin| {
                    uri == *origin
                        || uri
                            .strip_prefix(origin)
                            .is_some_and(|tail| tail.starts_with('/'))
                })
            {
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
                        let (client, owner, live, replies) = (
                            ipc_client.clone(),
                            ipc_owner.clone(),
                            ipc_live.clone(),
                            ipc_replies.clone(),
                        );
                        let generation = ipc_generation.clone();
                        let received = generation.load(Ordering::Acquire);
                        std::thread::spawn(move || {
                            if let Some(reply) = client.docling_from_frame(
                                &owner,
                                request,
                                || {
                                    live.load(Ordering::Acquire)
                                        && generation.load(Ordering::Acquire) == received
                                },
                                || {
                                    generation.fetch_add(1, Ordering::AcqRel);
                                },
                            ) {
                                let _ = replies.try_send(reply);
                            }
                        });
                        return;
                    }
                    if !request.uri().to_string().starts_with(&ipc_origin) {
                        return;
                    }
                    let _ = sender.try_send(message);
                }
            }
        })
}
