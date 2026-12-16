//! Opt-in acceptance against real App assets, stdio Host and Python backend.
use crate::{
    app::Workbench,
    workspace::{WorkbenchPage, WorkspaceItem},
};
use gpui_kit::*;
use serde_json::{Value, json};
#[cfg(target_os = "macos")]
#[path = "native_cloud_browser_probe.rs"]
mod cloud_browser;
#[path = "native_paper_probe.rs"]
mod paper;
use std::{path::PathBuf, time::Duration};

const START: &str = r#"(()=>{
 if(!document.querySelector('#app')?.innerText.trim())return false;
 window.nativeIdentity=crypto.randomUUID();
 const input=document.createElement('input');input.id='native-retained-draft';input.value='retained draft';document.body.append(input);
 window.nativeResult={pending:true};
 (async()=>{
  const get=async(path,body)=>{const response=await fetch(path,body===undefined?{}:{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});if(!response.ok)throw Error(await response.text());return response.json();};
  const sample=await get('/api/example');
  const imported=await get('/api/inputs',{documents:[sample.content]});
  const output=await get('/api/execute',{inputId:imported.id,operation:'evaluate'});
  const refused=await fetch('pero-app://insights/dist/index.html').then(response=>response.ok,()=>false);
  const denied=await fetch('/host/insights',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});
  window.nativeResult={passed:output.operation==='evaluate'&&!!output.result&&!refused&&!denied.ok,identity:window.nativeIdentity,bridge:typeof window.pero,text:document.querySelector('#app').innerText.slice(0,200),result:output.operation};
 })().catch(error=>window.nativeResult={error:String(error)});
 return true;
})()"#;
const READ: &str = "({result:window.nativeResult,identity:window.nativeIdentity,draft:document.querySelector('#native-retained-draft')?.value,dark:document.documentElement.style.colorScheme,locale:document.documentElement.lang,mediaDark:matchMedia('(prefers-color-scheme: dark)').matches})";
const TYPOGRAPHY: &str = r#"(()=>{
 const body=document.querySelector('.virtual-cell');if(!body)return null;
 const size=token=>{const sample=document.createElement('span');sample.style.fontSize=`var(${token})`;body.append(sample);const value=parseFloat(getComputedStyle(sample).fontSize);sample.remove();return value};
 return {body:parseFloat(getComputedStyle(body).fontSize),heading:size('--pero-font-heading'),title:size('--pero-font-title')};
})()"#;

pub(crate) fn attach(
    root: Entity<Workbench>,
    window: AnyWindowHandle,
    receipt: PathBuf,
    cx: &mut App,
) {
    cx.spawn(async move |cx| {
        let outcome = match std::env::args().nth(3).as_deref() {
            Some("startup") => verify_startup(&root, cx).await,
            #[cfg(target_os = "macos")]
            Some("browser") => crate::native_browser_probe::verify(&root, window, cx).await,
            #[cfg(target_os = "macos")]
            Some("cloud-browser") => cloud_browser::verify(&root, cx).await,
            #[cfg(target_os = "macos")]
            Some("computer") => crate::native_computer_probe::verify(&root, window, cx).await,
            #[cfg(target_os = "macos")]
            Some("shared-project-sources") => crate::research_projects::shared_probe::verify(&root, window, cx).await,
            Some("paper-chat") => paper::verify(&root, window, cx).await,
            Some("paper-navigation") => paper::verify_navigation(&root, window, cx).await,
            Some("docling-origin") => verify_docling_origin(&root,cx).await,
            _ => verify(&root, window, cx).await,
        };
        let value = match outcome {
            Ok(value) => value,
            Err(error) => json!({"passed":false,"error":error.to_string()}),
        };
        let _ = std::fs::write(receipt, serde_json::to_vec_pretty(&value).unwrap());
        cx.update(|cx| cx.quit());
    })
    .detach();
}

async fn verify_startup(root: &Entity<Workbench>, cx: &mut AsyncApp) -> anyhow::Result<Value> {
    let mut requested = None;
    let mut last = Value::Null;
    for _ in 0..150 {
        last = cx.update(|cx| root.read(cx).chat.read(cx).snapshot(cx));
        if last["connected"] == true && last["agents"][0]["id"] == "pero" && requested.is_none() {
            requested = Some(std::time::Instant::now());
            cx.update(|cx| root.update(cx, |root, cx| root.chat.update(cx, |chat, cx| {
                chat.set_visible(true, cx);
                chat.new_chat(cx);
            })));
        }
        if let Some(chat) = last["activeChat"].as_u64().and_then(|index| last["chats"].get(index as usize)) {
            if chat["state"] == "closed" { anyhow::bail!("Native Agent startup failed: {}", chat["error"]); }
            if chat["state"] == "idle" {
                anyhow::ensure!(chat["agent"] == "pero", "Native startup selected a different Agent");
                let servers = chat["mcp"]["servers"].as_array().ok_or_else(|| anyhow::anyhow!("Missing Native MCP observations"))?;
                for name in ["pero-connectors", "pero-app-use"] {
                    anyhow::ensure!(servers.iter().any(|server| server["server"] == name && server["status"] == "connected"), "Native MCP {name} is not connected: {}", chat["mcp"]);
                }
                anyhow::ensure!(chat["messages"].as_array().is_some_and(Vec::is_empty), "Startup must not send a prompt");
                return Ok(json!({"passed":true,"mcp":chat["mcp"],"noPrompt":true,"preparingMs":requested.unwrap().elapsed().as_millis()}));
            }
        }
        cx.background_executor().timer(Duration::from_millis(100)).await;
    }
    anyhow::bail!("Native Agent startup timed out: {last}")
}

/// Only the backend-free Docling transport probe uses the Paper bundle in WebKit.
#[cfg(target_os = "macos")]
pub(crate) fn uses_paper_webkit_fixture() -> bool {
    let mut args = std::env::args_os().skip(1);
    args.next().is_some_and(|flag| flag == "--verify-apps")
        && args.nth(1).is_some_and(|mode| mode == "docling-origin")
}

// Real WKWebView transport, deliberately without a backend or installation request.
async fn verify_docling_origin(root: &Entity<Workbench>, cx: &mut AsyncApp) -> anyhow::Result<Value> {
    let mut opened = false;
    let mut last = Value::Null;
    for _ in 0..300 {
        if !opened && cx.update(|cx| root.read(cx).apps.contains_panel("paper-agent", "main")) {
            cx.update(|cx| root.update(cx, |root, cx| root.open_app("paper-agent".into(), "main".into(), cx)));
            opened = true;
        }
        if opened {
            last = query(root, "paper-agent", r#"(()=>{
                if(!location.href.startsWith('pero-app://paper-agent/') || document.readyState==='loading' || !document.querySelector('#app'))return null;
                if(window.nativeDoclingProbe)return window.nativeDoclingProbe;
                window.nativeDoclingProbe={pending:true};
                (async()=>{
                    if(typeof window.__peroNativeDoclingRequest!=='function')throw Error('Native frame transport missing');
                    const protocolResponse=await fetch('/host/docling-runtime',{method:'POST',headers:{'Content-Type':'application/json'},body:'{"operation":"status"}'});
                    const protocol={status:protocolResponse.status,body:await protocolResponse.text()};
                    const post=async body=>{
                        const response=await window.__peroNativeDoclingRequest(JSON.stringify(body));
                        const text=await response.text();
                        let value;try{value=JSON.parse(text);}catch{value=text;}
                        return {status:response.status,value};
                    };
                    const before=await post({operation:'status'});
                    const forged=await post({operation:'request',component:'software',approved:true});
                    const after=await post({operation:'status'});
                    window.nativeDoclingProbe={origin:location.origin,url:location.href,transport:"webkit-frame-ipc",protocol,before,forged,after};
                })().catch(error=>window.nativeDoclingProbe={error:String(error),origin:location.origin,url:location.href});
                return window.nativeDoclingProbe;
            })()"#, cx).await.unwrap_or_else(|error| json!({"queryError":error.to_string()}));
            if last.get("before").is_some() {
                last["protocolOriginHeaders"] = crate::native::apps().docling_probe_origins();
                anyhow::ensure!(last["before"]["status"] == 200 && last["after"]["status"] == 200,
                    "Native Docling status was not admitted from the real WebView: {last}");
                anyhow::ensure!(last["forged"]["status"] == 400,
                    "Native Docling request did not reject forged approval: {last}");
                for observation in ["before", "after"] {
                    let status = &last[observation]["value"];
                    anyhow::ensure!(status["software"] == "missing" && status["model"] == "missing"
                        && status["softwareApproved"] == false && status["modelApproved"] == false,
                        "Read-only probe changed optional runtime authorization or installation: {last}");
                    anyhow::ensure!(status.get("ticket").is_none() && status.get("summary").is_none(),
                        "Native Docling response exposed private approval data");
                }
                return Ok(json!({"passed":true,"fixture":"backend-free Paper manifest with unmodified Paper dist assets", "checks":["real WKWebView frame IPC status admitted","forged approval rejected","software and model remain missing and unapproved"],"observation":last,"native_approval_exercised":false,"visual_acceptance":false}));
            }
            anyhow::ensure!(last.get("error").is_none(), "Native Docling WebView request failed: {last}");
        }
        cx.background_executor().timer(Duration::from_millis(100)).await;
    }
    anyhow::bail!("Native Docling origin probe timed out: {last}")
}
pub(crate) async fn query(root: &Entity<Workbench>, name: &str, script: &str, cx: &mut AsyncApp) -> anyhow::Result<Value> {
    let (sender, receiver) = async_channel::bounded(1);
    cx.update(|cx| {
        let view=root.read(cx).native_app_pages.get(&(name.into(),"main".into())).ok_or_else(||anyhow::anyhow!("App not mounted"))?;
        view.view.read(cx).inspect(&format!("(()=>{{try{{return JSON.stringify(({script}),(_,value)=>{{if(typeof value==='number'&&!Number.isFinite(value))throw Error('Non-finite observation');return value;}})??'null';}}catch(error){{return JSON.stringify({{scriptError:String(error)}});}}}})()"),cx,move|reply|{let _=sender.try_send(reply);})
    })?;
    let text = receiver.recv().await?;
    let value: Value = serde_json::from_str(&text)?;
    let value = if let Some(text) = value.as_str() {
        serde_json::from_str(text)?
    } else {
        value
    };
    anyhow::ensure!(
        value["scriptError"].is_null(),
        "Page script failed: {value}"
    );
    Ok(value)
}
async fn verify(
    root: &Entity<Workbench>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
) -> anyhow::Result<Value> {
    let key = ("virtual-cell".into(), "main".into());
    let mut stage = 0;
    let mut identity = Value::Null;
    let mut result = Value::Null;
    let restoring=std::env::args().nth(3).as_deref()==Some("restore");
    for _ in 0..300 {
        match stage {
            0 => {
                let ready =
                    cx.update(|cx| root.read(cx).apps.contains_panel("virtual-cell", "main"));
                if ready {
                    if !restoring {
                        cx.update(|cx|root.update(cx,|root,cx|root.open_app("virtual-cell".into(),"main".into(),cx)));
                    }
                    stage = 1;
                }
            }
            1 => {
                if cx.update(|cx| root.read(cx).native_app_pages.contains_key(&key)) {
                    match query(root, "virtual-cell", START, cx).await {
                        Ok(value) if value == true => stage = 2,
                        Ok(value) => result = value,
                        Err(error) => result = json!({"queryError":error.to_string()}),
                    }
                }
            }
            2 => {
                let value = query(root, "virtual-cell", READ, cx).await?;
                anyhow::ensure!(
                    value["result"]["error"].is_null(),
                    "App operation failed: {}",
                    value
                );
                if value["result"]["passed"] == true {
                    anyhow::ensure!(
                        value["result"]["bridge"] == "undefined",
                        "App received the Workbench bridge"
                    );
                    identity = value["identity"].clone();
                    result = value["result"].clone();
                    let normal = query(root, "virtual-cell", TYPOGRAPHY, cx).await?;
                    anyhow::ensure!(normal == json!({"body":14,"heading":18,"title":24}),
                        "Default Native App typography changed: {normal}");
                    cx.update(|cx| root.update(cx, |root, cx| {
                        root.preferences.typography.ui_size = pero_contracts::appearance::FontSize::try_from(24).unwrap();
                        root.install_appearance(cx);
                        root.sync_native_apps(cx);
                    }));
                    let mut large = Value::Null;
                    for _ in 0..30 {
                        large = query(root, "virtual-cell", TYPOGRAPHY, cx).await?;
                        if large["body"] == 24 { break; }
                        cx.background_executor().timer(Duration::from_millis(100)).await;
                    }
                    anyhow::ensure!(large == json!({"body":24,"heading":28,"title":34}),
                        "Native App headings scaled faster than the body: {large}");
                    result["typography"] = json!({"normal":normal,"large":large});
                    cx.update(|cx| {
                        root.update(cx, |root, cx| {
                            root.preferences.typography.ui_size = pero_contracts::appearance::FontSize::try_from(14).unwrap();
                            root.navigate(WorkbenchPage::Projects, cx);
                            root.sync_app_surface(None, cx);
                            root.preferences.appearance =
                                pero_contracts::workbench::Appearance::Dark;
                            root.install_appearance(cx);
                            root.open_app("virtual-cell".into(), "main".into(), cx);
                            root.sync_native_apps(cx);
                        })
                    });
                    stage = 3;
                }
            }
            3 => {
                let value = query(root, "virtual-cell", READ, cx).await?;
                if value["dark"] == "dark" && value["mediaDark"] == true {
                    anyhow::ensure!(
                        value["identity"] == identity && value["draft"] == "retained draft",
                        "App reloaded after navigation: {value}"
                    );
                    let checkpoint=cx.update(|cx|root.update(cx,|root,cx|root.workspace_checkpoint(false,true,cx))).ok_or_else(||anyhow::anyhow!("Workspace checkpoint unavailable"))?;
                    let released = window.update(cx, |_, window, cx| {
                        root.update(cx, |root, cx| {
                            root.close_content(
                                &WorkspaceItem::App {
                                    name: "virtual-cell".into(),
                                    panel: "main".into(),
                                },
                                window,
                                cx,
                            );
                            root.sync_native_apps(cx);
                            root.native_app_pages.is_empty()
                        })
                    })?;
                    anyhow::ensure!(released, "App WebView was retained after tab close");
                    return Ok(
                        json!({"passed":true,"checks":["real React App assets","authenticated Python GET and POST","real synthetic evaluation","cross-App resource refusal","Host grant refusal","no Workbench bridge","retained DOM and form","SDK dark appearance","24px WebView title and heading scale","WebView teardown"],"app":result,"restored":restoring,"checkpoint":checkpoint,"visual_acceptance":false}),
                    );
                }
            }
            _ => unreachable!(),
        }
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
    }
    anyhow::bail!("Native App acceptance timed out at stage {stage}: {result}")
}
