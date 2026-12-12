//! macOS global Computer Use shortcuts. Registration needs no input-monitoring grant.
use std::{ffi::c_void, ptr, sync::Arc};

use async_channel::{Receiver, Sender};
use gpui_kit::component::{WindowExt, notification::Notification};
use gpui_kit::{AnyWindowHandle, App, Entity};
use objc2_app_kit::NSWorkspace;
use pero_chat_ui::{ChatPanel, Conversation, session_state::SessionState};
use pero_contracts::computer_runtime::{ComputerAppshotResponse, ComputerControl};

use crate::{app::Workbench, native_connectors::NativeConnectors, workspace::ConversationTab};

#[repr(C)]
struct EventType {
    class: u32,
    kind: u32,
}

#[repr(C)]
#[derive(PartialEq, Eq)]
struct HotKeyId {
    signature: u32,
    id: u32,
}

const STOP: HotKeyId = HotKeyId {
    signature: u32::from_be_bytes(*b"Pero"),
    id: 1,
};
const PICK: HotKeyId = HotKeyId {
    signature: STOP.signature,
    id: 3,
};
#[derive(PartialEq)]
pub(super) enum Gesture {
    Appshot(i32),
    Pick(i32),
    Frozen(i32),
    Setup,
    FrozenFromPero,
    Composer,
}
const APPSHOT: HotKeyId = HotKeyId {
    signature: STOP.signature,
    id: 2,
};
type EventRef = *mut c_void;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> EventRef;
    fn InstallEventHandler(
        target: EventRef,
        callback: extern "C" fn(EventRef, EventRef, EventRef) -> i32,
        count: u32,
        types: *const EventType,
        context: EventRef,
        handler: *mut EventRef,
    ) -> i32;
    fn RegisterEventHotKey(
        code: u32,
        modifiers: u32,
        id: HotKeyId,
        target: EventRef,
        options: u32,
        hotkey: *mut EventRef,
    ) -> i32;
    fn GetEventParameter(
        event: EventRef,
        name: u32,
        kind: u32,
        actual_type: *mut u32,
        size: usize,
        actual_size: *mut usize,
        data: EventRef,
    ) -> i32;
    fn UnregisterEventHotKey(hotkey: EventRef) -> i32;
    fn RemoveEventHandler(handler: EventRef) -> i32;
}

extern "C" fn handle(_: EventRef, event: EventRef, context: EventRef) -> i32 {
    let mut id = HotKeyId {
        signature: 0,
        id: 0,
    };
    let result = unsafe {
        GetEventParameter(
            event,
            u32::from_be_bytes(*b"----"),
            u32::from_be_bytes(*b"hkid"),
            ptr::null_mut(),
            std::mem::size_of::<HotKeyId>(),
            ptr::null_mut(),
            (&raw mut id).cast(),
        )
    };
    if result != 0 {
        return -9874; // eventNotHandledErr
    }
    if id == STOP {
        if let Err(error) = crate::native::computer_control(ComputerControl::Stop {}) {
            eprintln!("Computer Use emergency stop: {error}");
        }
    } else if id == APPSHOT || id == PICK {
        if let Some(app) = NSWorkspace::sharedWorkspace().frontmostApplication() {
            let pid = app.processIdentifier();
            if pid > 0 && pid != std::process::id() as i32 {
                // The handler is removed before the registration's sender is dropped.
                let sender = unsafe { &*context.cast::<Sender<Gesture>>() };
                let _ = sender.try_send(if id == PICK {
                    Gesture::Pick(pid)
                } else {
                    Gesture::Appshot(pid)
                });
            }
        }
    } else {
        return -9874;
    }
    0
}

unsafe extern "C" {
    fn pero_pick_tray(
        sender: EventRef,
        action: extern "C" fn(EventRef, i32),
        pick: *const std::ffi::c_char,
        freeze: *const std::ffi::c_char,
        setup: *const std::ffi::c_char,
    );
    fn pero_pick_tray_remove();
}
extern "C" fn tray_pick(context: EventRef, item: i32) {
    let sender = unsafe { &*context.cast::<Sender<Gesture>>() };
    if item == 2 {
        let _ = sender.try_send(Gesture::Setup);
        return;
    }
    let pid = NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .map(|a| a.processIdentifier());
    let gesture = match pid {
        Some(pid) if pid != std::process::id() as i32 => {
            if item == 1 {
                Gesture::Frozen(pid)
            } else {
                Gesture::Pick(pid)
            }
        }
        _ if item == 1 => Gesture::FrozenFromPero,
        _ => Gesture::Composer,
    };
    let _ = sender.try_send(gesture);
}
pub(super) struct ComputerHotKeys {
    handler: EventRef,
    stop: EventRef,
    appshot: EventRef,
    pick: EventRef,
    sender: Box<Sender<Gesture>>,
}

impl ComputerHotKeys {
    #[cfg(feature = "native-probe")]
    pub(super) fn appshot_registered(&self) -> bool {
        !self.appshot.is_null()
    }

    pub(super) fn register(sender: Sender<Gesture>, locale: &str) -> anyhow::Result<Self> {
        let mut registration = Self {
            handler: ptr::null_mut(),
            stop: ptr::null_mut(),
            appshot: ptr::null_mut(),
            pick: ptr::null_mut(),
            sender: Box::new(sender),
        };
        let event = EventType {
            class: u32::from_be_bytes(*b"keyb"),
            kind: 5,
        }; // kEventHotKeyPressed
        unsafe {
            let target = GetApplicationEventTarget();
            let result = InstallEventHandler(
                target,
                handle,
                1,
                &event,
                (&raw mut *registration.sender).cast(),
                &mut registration.handler,
            );
            anyhow::ensure!(
                result == 0,
                "Could not install emergency stop handler ({result})"
            );
            let result = RegisterEventHotKey(
                53,
                (1 << 8) | (1 << 9),
                STOP,
                target,
                0,
                &mut registration.stop,
            );
            if result != 0 {
                eprintln!("Could not register Command+Shift+Escape ({result})");
            }
            let result = RegisterEventHotKey(
                26, // kVK_ANSI_7
                (1 << 8) | (1 << 9) | (1 << 12),
                APPSHOT,
                target,
                0,
                &mut registration.appshot,
            );
            if result != 0 {
                eprintln!("Could not register Appshot Control+Shift+Command+7 ({result})");
            }
            let result = RegisterEventHotKey(
                28,
                (1 << 8) | (1 << 9) | (1 << 12),
                PICK,
                target,
                0,
                &mut registration.pick,
            );
            if result != 0 {
                eprintln!("Could not register Control+Shift+Command+8 ({result})");
            }
        }
        let label = |key| std::ffi::CString::new(pero_contracts::i18n::text(locale, key));
        let pick = label("composer.pick_screen")?;
        let frozen = label("computer.pick_frozen")?;
        let setup = label("computer.setup")?;
        unsafe {
            pero_pick_tray(
                (&raw mut *registration.sender).cast(),
                tray_pick,
                pick.as_ptr(),
                frozen.as_ptr(),
                setup.as_ptr(),
            );
        }
        Ok(registration)
    }
}

fn active_chat(panel: &ChatPanel) -> Option<&Conversation> {
    panel.active_chat.and_then(|index| panel.chats.get(index))
}

pub(super) fn attach(
    view: Entity<Workbench>,
    window: AnyWindowHandle,
    owner: Arc<NativeConnectors>,
    sender: Sender<Gesture>,
    captures: Receiver<Gesture>,
    cx: &mut App,
) {
    let chat = view.read(cx).chat.clone();
    chat.update(cx, |panel, _| panel.screen_pick_available = true);
    cx.subscribe(&chat, move |_, _: &pero_chat_ui::PickScreen, _| {
        let _ = sender.try_send(Gesture::Composer);
    })
    .detach();
    let view = view.downgrade();
    cx.spawn(async move |cx| {
        let mut queued = None;
        loop {
            let gesture = match queued.take() {
                Some(gesture) => gesture,
                None => match captures.recv().await {
                    Ok(gesture) => gesture,
                    Err(_) => break,
                },
            };
            let pick = !matches!(gesture, Gesture::Appshot(_));
            let Ok(Some((selected, target, workspace, locale))) = window.update(cx, |_, _, cx| {
                let view = view.upgrade()?;
                let panel = view.read(cx).chat.read(cx);
                let active = active_chat(panel);
                let selected = active.map(|chat| chat.id.clone());
                let target = active
                    .filter(|chat| {
                        chat.scope.is_none()
                            && chat.project_agent.is_none()
                            && chat.brief.is_none()
                            && chat.state != SessionState::Closed
                    })
                    .map(|chat| chat.id.clone());
                Some((
                    selected,
                    target,
                    panel.workspace.clone(),
                    view.read(cx).locale.clone(),
                ))
            }) else {
                break;
            };
            let pid = match gesture {
                Gesture::Setup => {
                    let _ = window.update(cx, |_, w, cx| {
                        view.update(cx, |root, cx| root.show_computer_permissions(w, cx))
                    });
                    continue;
                }
                Gesture::Pick(pid) | Gesture::Frozen(pid) | Gesture::Appshot(pid) => pid,
                Gesture::Composer | Gesture::FrozenFromPero => {
                    // Appshot checks the actual foreground window. Wait for macOS
                    // to hand focus back to the previous application.
                    cx.update(|cx| cx.hide());
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
                    loop {
                        if let Some(app) = NSWorkspace::sharedWorkspace().frontmostApplication() {
                            let pid = app.processIdentifier();
                            if pid > 0 && pid != std::process::id() as i32 {
                                break pid;
                            }
                        }
                        if std::time::Instant::now() >= deadline {
                            break 0;
                        }
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(20))
                            .await;
                    }
                }
            };
            #[cfg(feature = "native-probe")]
            if matches!(gesture, Gesture::Composer)
                && std::env::var("PERO_NATIVE_PICK_PROBE").as_deref() == Ok("composer")
            {
                let receipt = std::path::PathBuf::from(std::env::args().nth(2).unwrap());
                if std::fs::read_to_string(receipt.with_extension("capture"))
                    .ok()
                    .as_deref()
                    != Some(&pid.to_string())
                {
                    let _ =
                        std::fs::write(receipt.with_extension("miss"), "unexpected foreground app");
                    continue;
                }
            }
            let live = pick && !matches!(gesture, Gesture::Frozen(_) | Gesture::FrozenFromPero);
            #[cfg(feature = "native-probe")]
            let live = live
                && (std::env::args().nth(3).as_deref() != Some("appshot")
                    || matches!(
                        std::env::var("PERO_NATIVE_PICK_PROBE").as_deref(),
                        Ok("live" | "desktop")
                    ));
            let (selection, pinned) = if live {
                match crate::native_live_pick::choose(&owner, &locale, cx).await {
                    Ok(Some((s, pinned))) => (Some(s), pinned),
                    result => {
                        if matches!(gesture, Gesture::Composer) || result.is_err() {
                            let _ = window.update(cx, |_, w, cx| {
                                cx.activate(true);
                                w.activate_window();
                                if let Err(error) = result {
                                    #[cfg(feature = "native-probe")]
                                    eprintln!("Pick inspection: {error}");
                                    view.update(cx, |root, cx| root.pick_failed(error, w, cx))
                                        .ok();
                                }
                            });
                        }
                        continue;
                    }
                }
            } else {
                (None, vec![])
            };
            let pid = selection.map_or(pid, |s| s.hit.pid);
            let owner = owner.clone();
            let shot = cx
                .background_executor()
                .spawn(async move {
                    anyhow::ensure!(pid > 0, "No external application is active");
                    let reply = crate::native_live_pick::request(
                        &owner,
                        match selection {
                            Some(s) => serde_json::json!({"operation":"capture_pick","hit":s.hit}),
                            None => serde_json::json!({"operation":"appshot","foreground_pid":pid}),
                        },
                    )?;
                    Ok::<_, anyhow::Error>(serde_json::from_value::<ComputerAppshotResponse>(
                        reply,
                    )?)
                })
                .await;
            // Suppress only a repeat of the same global shortcut for this PID.
            queued = captures.try_recv().ok().filter(|next| {
                *next != gesture || !matches!(gesture, Gesture::Appshot(_) | Gesture::Pick(_))
            });
            let _ = window.update(cx, |_, window, cx| {
                view.update(cx, |root, cx| {
                    let current = active_chat(root.chat.read(cx)).map(|chat| chat.id.as_str());
                    let same_chat = current == selected.as_deref();
                    if !pick && !same_chat && shot.is_err() {
                        return;
                    }
                    if (!pick && same_chat)
                        || (pick && (shot.is_err() || !same_chat || root.chat.read(cx).workspace != workspace))
                    {
                        cx.activate(true);
                        window.activate_window();
                    }
                    let shot = match shot {
                        Ok(shot) => shot,
                        Err(error) => {
                            #[cfg(feature = "native-probe")]
                            eprintln!("Pick capture: {error}");
                            root.pick_failed(error, window, cx);
                            return;
                        }
                    };
                    if pick {
                        if !same_chat || root.chat.read(cx).workspace != workspace {
                            window.push_notification(
                                Notification::error(
                                    root.t("computer.appshot_conversation_changed"),
                                ),
                                cx,
                            );
                            return;
                        }
                        crate::native_screen_picker::open(
                            cx.entity().downgrade(),
                            root.chat.clone(),
                            root.locale.clone(),
                            pid,
                            shot,
                            selection,
                            pinned,
                            target,
                            window,
                            cx,
                        );
                        return;
                    }
                    let index = if let Some(target) = target {
                        root.chat
                            .read(cx)
                            .chats
                            .iter()
                            .position(|chat| chat.id == target)
                    } else if same_chat {
                        root.new_chat(cx);
                        root.chat.read(cx).active_chat
                    } else {
                        None
                    };
                    let Some(index) = index else {
                        window.push_notification(
                            Notification::error(root.t("computer.appshot_conversation_changed")),
                            cx,
                        );
                        return;
                    };
                    let chat = &root.chat.read(cx).chats[index];
                    let thread = chat.id.clone();
                    let images = chat.state == SessionState::Draft || chat.capabilities.images;
                    let contexts = shot.into_contexts(images, root.t("computer.appshot_text"));
                    if !images {
                        let key = if contexts.is_empty() {
                            "composer.image_unsupported"
                        } else {
                            "computer.appshot_text_only"
                        };
                        window.push_notification(Notification::warning(root.t(key)), cx);
                    }
                    if contexts.is_empty() {
                        return;
                    }
                    if same_chat {
                        root.focus_chat(Some(index), ConversationTab::Chat, cx);
                    }
                    root.chat.update(cx, |panel, cx| {
                        panel.compose_in_thread(thread, String::new(), contexts, cx)
                    });
                })
            });
        }
    })
    .detach();
}

#[cfg(feature = "native-probe")]
pub(super) fn probe(
    view: Entity<Workbench>,
    window: AnyWindowHandle,
    sender: Sender<Gesture>,
    receipt: std::path::PathBuf,
    physical: bool,
    cx: &mut App,
) {
    cx.spawn(async move |cx| {
        let result = async {
            use pero_contracts::context::ContextContent;
            use std::time::{Duration, Instant};
            const DRAFT: &str = "Original Appshot draft";
            let workspace = std::env::var("PERO_NATIVE_APPSHOT_WORKSPACE")?;
            let deadline = Instant::now() + Duration::from_secs(if physical { 300 } else { 30 });
            let mut thread = None;
            let mut started = false;
            let mut ready = false;
            let mut captured = false;
            let mut last = String::new();
            let mut menu = false;
            let mode = std::env::var("PERO_NATIVE_PICK_PROBE").ok();
            while Instant::now() < deadline {
                let state = window.update(cx, |_, window, cx| view.update(cx, |root, cx| {
                    if !started && root.chat.read(cx).connected
                        && root.chat.read(cx).agents.iter().any(|agent| agent.id == "appshot-fixture" && agent.available)
                    {
                        root.chat.update(cx, |chat, _| chat.workspace = workspace.clone());
                        root.new_chat(cx);
                        window.activate_window();
                        started = true;
                        cx.notify();
                    }
                    // Bind the test to the ready conversation, after session preparation.
                    if started && !ready && let Some(chat) = active_chat(root.chat.read(cx))
                        && chat.capabilities.images {
                        // Startup can restore navigation after the session becomes ready.
                        // Render the destination before seeding text or probing its + button.
                        if root.chat.read(cx).snapshot(cx)["composerBounds"]["context"].is_null() {
                            let index = root.chat.read(cx).active_chat;
                            root.focus_chat(index, ConversationTab::Chat, cx);
                            window.refresh();
                            return Ok(None);
                        }
                        thread = Some(chat.id.clone());
                        root.chat.update(cx, |panel, cx| {
                            panel.apply_composer_context(window, cx);
                            panel.composer.update(cx, |input, cx| input.set_value(DRAFT, window, cx));
                            if mode.as_deref() == Some("full") {
                                use pero_contracts::context::{ContextKind, ContextReference};
                                let refs = (0..16).map(|i| ContextReference {
                                    id: format!("ref-{i}"), source: format!("selection:{i}"),
                                    kind: ContextKind::Selection, label: format!("Selection {i}"),
                                    content: ContextContent::Text { text: format!("Text {i}") },
                                }).collect();
                                panel.try_compose_in_thread(thread.clone().unwrap(), String::new(), refs, window, cx).unwrap();
                            }
                        });
                        std::fs::write(receipt.with_extension("ready"), "")?;
                        ready = true;
                    }
                    let panel = root.chat.read(cx);
                    let Some(chat) = active_chat(panel) else { return Ok(None) };
                    if matches!(mode.as_deref(), Some("send" | "arrow" | "live")) {
                        if let Some(reply) = chat.messages.iter().find(|m| m.role=="assistant" && m.text.contains(if mode.as_deref()==Some("live") { "问" } else { "what" })) {
                            anyhow::ensure!(panel.composer.read(cx).value().contains(DRAFT), "Picker cleared the original draft");
                            return Ok(Some(serde_json::json!({"passed":true,"reply":reply.text})));
                        }
                        if let Some(error) = &chat.error { anyhow::bail!("{error}"); }
                        return Ok(None);
                    }
                    anyhow::ensure!(chat.messages.is_empty(), "Appshot submitted its draft");
                    last = format!("images: {}, attachments: {}, original draft: {}",
                        chat.capabilities.images, panel.attachments.len(), panel.composer.read(cx).value().contains(DRAFT));
                    if chat.capabilities.images && panel.composer.read(cx).value().contains(DRAFT) {
                        if mode.as_deref() == Some("full") {
                            if !receipt.with_extension("rejected").exists() {return Ok(None)}
                            return Ok(Some(serde_json::json!({"passed":true,"draft":DRAFT,"attachments":panel.attachments.len()})));
                        }
                        if mode.as_deref() == Some("cancel")
                            && receipt.with_extension("closed").exists() {
                            anyhow::ensure!(Some(&chat.id) == thread.as_ref(), "Cancel changed conversation");
                            return Ok(Some(serde_json::json!({"passed":true,"draft":panel.composer.read(cx).value().to_string(),"attachments":panel.attachments.len()})));
                        }
                        if panel.attachments.len() >= 2 {
                            anyhow::ensure!(Some(&chat.id) == thread.as_ref(), "Appshot changed the draft conversation");
                            let image = panel.attachments.iter().find_map(|reference| match &reference.content {
                                ContextContent::Image { data, mime_type } => Some(serde_json::json!({
                                    "label": reference.label, "mimeType":mime_type, "data":data,
                                })),
                                _ => None,
                            });
                            let text = panel.attachments.iter().find_map(|reference| match &reference.content {
                                ContextContent::Text {text} => Some(text),
                                _ => None,
                            });
                            return Ok(Some(serde_json::json!({"passed": true, "draft": DRAFT, "image": image, "text": text})));
                        }
                    }
                    Ok::<_, anyhow::Error>(None)
                }))??;
                if let Some(state) = state { return Ok(state); }
                if ready && !physical && !captured && let Ok(pid) = std::fs::read_to_string(receipt.with_extension("capture")) {
                    let pid = pid.trim().parse()?;
                    if mode.as_deref()==Some("composer") {
                        anyhow::ensure!(!receipt.with_extension("miss").exists(),"macOS did not restore the fixture");
                        if !menu {
                            use gpui_kit::{MouseButton,MouseDownEvent,MouseUpEvent,PlatformInput,px,point};
                            menu = window.update(cx,|_,w,cx|{
                                cx.activate(true);
                                w.activate_window();
                                let bounds=&view.read(cx).chat.read(cx).snapshot(cx)["composerBounds"]["context"];
                                let Some(x) = bounds["x"].as_f64() else { return false };
                                let position = point(px(x as f32 + 10.), px(bounds["y"].as_f64().unwrap() as f32 + 10.));
                                w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent{button:MouseButton::Left,position,click_count:1,..Default::default()}),cx);
                                w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent{button:MouseButton::Left,position,click_count:1,..Default::default()}),cx);
                                true
                            })?;
                        }else if NSWorkspace::sharedWorkspace().frontmostApplication().is_some_and(|a|a.processIdentifier()==std::process::id() as i32){
                            window.update(cx,|_,w,cx|{
                                let chat=view.read(cx).chat.clone();
                                let panel=chat.read(cx);
                                let index=panel.composer_picker_items().iter().position(|i|i.label==panel.t("composer.pick_screen")).ok_or_else(||anyhow::anyhow!("Pick from screen missing in Composer +"))?;
                                chat.update(cx,|panel,cx|panel.select_composer_candidate(index,w,cx));
                                Ok::<_,anyhow::Error>(())
                            })??;
                            captured=true;
                        }
                    }else{
                        sender.try_send(if mode.as_deref()==Some("setup") {
                            Gesture::Setup
                        } else if mode.is_some() {
                            Gesture::Pick(pid)
                        } else {
                            Gesture::Appshot(pid)
                        })?;
                        captured = true;
                    }
                }
                cx.background_executor().timer(Duration::from_millis(50)).await;
            }
            anyhow::bail!("Native Appshot timed out (draft ready: {ready}, capture requested: {captured}): {last}")
        }.await;
        let result = result.unwrap_or_else(|error| serde_json::json!({"passed":false,"error":error.to_string()}));
        let _ = std::fs::write(receipt, serde_json::to_vec(&result).unwrap());
        cx.update(|cx| cx.quit());
    }).detach();
}

impl Drop for ComputerHotKeys {
    fn drop(&mut self) {
        unsafe {
            pero_pick_tray_remove();
            for hotkey in [self.stop, self.appshot, self.pick] {
                if !hotkey.is_null() {
                    UnregisterEventHotKey(hotkey);
                }
            }
            if !self.handler.is_null() {
                RemoveEventHandler(self.handler);
            }
        }
    }
}
