//! Opt-in Paper acceptance through native GPUI input and the real Host API.
//! The default ACP fixture is deterministic; it does not validate a model or a finding.
use crate::{app::Workbench, workspace::WorkspaceItem};
use gpui_kit::*;
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

fn observation(root: &Entity<Workbench>, cx: &mut AsyncApp) -> Value {
    cx.update(|cx| {
        root.read(cx)
            .native_app_pages
            .get(&("paper-agent".into(), "main".into()))
            .and_then(|page| page.view.read(cx).paper_entity())
            .map(|paper| paper.read(cx).paper_probe_observation())
            .unwrap_or(Value::Null)
    })
}

fn center(bounds: &Value) -> Option<Point<Pixels>> {
    let axis = |origin: &str, extent: &str| {
        let extent = bounds[extent].as_f64()?;
        (extent > 0.).then_some(px((bounds[origin].as_f64()? + extent / 2.) as f32))
    };
    Some(point(axis("x", "width")?, axis("y", "height")?))
}

fn click(position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    window.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
    window.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
}

/// Use the existing workbench controls and paint bounds instead of calling
/// Paper navigation methods. This mode never invokes a model or provider.
pub(super) async fn verify_navigation(
    root: &Entity<Workbench>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
) -> anyhow::Result<Value> {
    use crate::paper_workspace::PaperDestination as Place;
    let route = [
        ("paper-sidebar-discover", Place::Discover),
        ("paper-sidebar-results", Place::Results),
        ("paper-sidebar-programs", Place::Programs),
        ("paper-sidebar-library", Place::Library),
    ];
    let mut opened = false;
    let mut clicked = false;
    let mut stage = 0;
    let mut fold_stage = 0;
    let mut observed = Vec::new();
    for _ in 0..400 {
        if !opened {
            if cx.update(|cx| root.read(cx).apps.contains_panel("paper-agent", "main")) {
                cx.update(|cx| {
                    root.update(cx, |root, cx| root.open_app("paper-agent".into(), "main".into(), cx))
                });
                opened = true;
            }
        } else {
            let (bounds, width, selection) = cx.update(|cx| {
                let this = root.read(cx);
                let selection = this.active_native_paper(cx).and_then(|paper| {
                    paper.read(cx).sidebar_items().into_iter().find(|item| item.selected)
                        .map(|item| item.destination)
                });
                (this.view_bounds.sidebar.snapshot(), this.layout.sidebar_width, selection)
            });
            if let Some((key, expected)) = route.get(stage) {
                if clicked && selection.as_ref() == Some(expected) {
                    observed.push(*key);
                    stage += 1;
                    clicked = false;
                } else if !clicked {
                    if let Some(pos) = center(&bounds[*key]) {
                        anyhow::ensure!(f32::from(pos.x) < width, "{key} is not inside Workbench sidebar");
                        window.update(cx, |_, window, cx| click(pos, window, cx))?;
                        clicked = true;
                    }
                }
            } else {
                match fold_stage {
                    0 => if let Some(pos) = center(&bounds["paper-sidebar-toggle"]) {
                        window.update(cx, |_, window, cx| click(pos, window, cx))?;
                        fold_stage = 1;
                    },
                    1 if selection.as_ref() == Some(&Place::Library) && bounds["paper-sidebar-library"].is_null() => {
                        if let Some(pos) = center(&bounds["paper-sidebar-toggle"]) {
                            window.update(cx, |_, window, cx| click(pos, window, cx))?;
                            fold_stage = 2;
                        }
                    },
                    2 if selection.as_ref() == Some(&Place::Library) && center(&bounds["paper-sidebar-library"]).is_some() => {
                        if let Some(pos) = center(&bounds["sessions"]) {
                            window.update(cx, |_, window, cx| click(pos, window, cx))?;
                            fold_stage = 3;
                        }
                    },
                    3 if selection.is_none() && bounds["paper-sidebar-library"].is_null()
                        && bounds["paper-sidebar-toggle"].is_null() => {
                        return Ok(json!({"passed": true, "visited": observed, "collapseKeepsPage": true,
                            "expandRestoresDestinations": true, "removedOnExit": true}));
                    },
                    _ => {}
                }
            }
        }
        cx.background_executor().timer(Duration::from_millis(100)).await;
    }
    anyhow::bail!("Paper sidebar navigation timed out after routes {observed:?}; click dispatched: {clicked}; disclosure stage: {fold_stage}")
}

pub(super) async fn verify(
    root: &Entity<Workbench>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
) -> anyhow::Result<Value> {
    let mut stage = 0;
    let mut logged = usize::MAX;
    let mut last = Value::Null;
    let mut library = Value::Null;
    let mut resize = Value::Null;
    let mut dock_requested = false;
    let mut paper_id = String::new();
    let real_model = std::env::var("PERO_NATIVE_PAPER_AGENT").ok().as_deref() == Some("pero");
    let question = if real_model {
        "这篇论文的核心方法与评估局限是什么？请阅读原文，保存带精确引用的研究报告。"
    } else {
        "What does this synthetic source establish?"
    };
    let pdf = PathBuf::from(
        std::env::var_os("PERO_NATIVE_PAPER_PDF")
            .ok_or_else(|| anyhow::anyhow!("PERO_NATIVE_PAPER_PDF is required"))?,
    );
    anyhow::ensure!(
        pdf.is_file(),
        "Paper fixture PDF does not exist: {}",
        pdf.display()
    );

    for _ in 0..(if real_model { 1800 } else { 400 }) {
        if logged != stage {
            eprintln!("Native Paper acceptance stage {stage}");
            logged = stage;
        }
        match stage {
            0 => {
                if cx.update(|cx| root.read(cx).apps.contains_panel("paper-agent", "main")) {
                    cx.update(|cx| {
                        root.update(cx, |root, cx| {
                            root.open_app("paper-agent".into(), "main".into(), cx)
                        })
                    });
                    stage = 1;
                }
            }
            1 => {
                let paper = observation(root, cx);
                anyhow::ensure!(
                    paper["libraryError"].is_null(),
                    "Native Paper library failed: {paper}"
                );
                if let Some(position) =
                    center(&paper["bounds"]["workspace"]).filter(|_| paper["libraryLoaded"] == true)
                {
                    let dropped = window.update(cx, |_, window, cx| {
                        if !window.is_window_active() {
                            window.activate_window();
                            cx.activate(true);
                            return false;
                        }
                        window.dispatch_event(
                            PlatformInput::FileDrop(gpui::FileDropEvent::Entered {
                                position,
                                paths: gpui::ExternalPaths([pdf.clone()].into_iter().collect()),
                            }),
                            cx,
                        );
                        window.dispatch_event(
                            PlatformInput::FileDrop(gpui::FileDropEvent::Submit { position }),
                            cx,
                        );
                        window.dispatch_event(
                            PlatformInput::FileDrop(gpui::FileDropEvent::Ended),
                            cx,
                        );
                        true
                    })?;
                    if dropped {
                        stage = 2;
                    }
                }
            }
            2 => {
                let paper = observation(root, cx);
                anyhow::ensure!(
                    paper["importError"].is_null(),
                    "Native PDF import failed: {paper}"
                );
                if let Some(id) = paper["paper"].as_str() {
                    if let Some(position) = center(&paper["bounds"]["ask"]) {
                        paper_id = id.to_owned();
                        window.update(cx, |_, window, cx| click(position, window, cx))?;
                        stage = 3;
                    }
                }
            }
            3 => {
                last = cx.update(|cx| root.read(cx).chat.read(cx).snapshot(cx));
                anyhow::ensure!(last["error"].is_null(), "Native Chat failed: {last}");
                if last["attachments"]
                    .as_array()
                    .is_some_and(|a| !a.is_empty())
                {
                    anyhow::ensure!(
                        last["scope"]["app"] == "paper-agent",
                        "Wrong Chat scope: {last}"
                    );
                    anyhow::ensure!(
                        last["chats"][0]["messages"]
                            .as_array()
                            .is_some_and(Vec::is_empty),
                        "Paper must not send a question implicitly"
                    );
                    if crate::layout::SurfaceStacking::CURRENT
                        == crate::layout::SurfaceStacking::Composited
                    {
                        let (dock, width, sidebar) = cx.update(|cx| {
                            let layout = root.read(cx).layout;
                            (layout.chat, layout.chat_width, layout.sidebar_width)
                        });
                        anyhow::ensure!(
                            f32::from(window.update(cx, |_, window, _| window.viewport_size().width)?) >= 1050.,
                            "Native Paper resize probe requires a wide window"
                        );
                        if dock != crate::layout::ChatPlacement::Dock && !dock_requested {
                            cx.update(|cx| root.update(cx, |root, cx| {
                                root.apply_chat_dock(crate::chat_dock::ChatDockEvent::ShowSidePanel, cx);
                            }));
                            eprintln!("Paper Ask opened as {dock:?}; testing resize in side-by-side mode");
                            dock_requested = true;
                        }
                        let paper = observation(root, cx);
                        let viewport = f32::from(window.update(cx, |_, window, _| window.viewport_size().width)?);
                        let drawn = paper["bounds"]["workspace"]["width"].as_f64()
                            .is_some_and(|drawn| (drawn - f64::from(viewport - sidebar - width)).abs() < 1.);
                        if dock != crate::layout::ChatPlacement::Dock || width <= 0. || !drawn || paper["pageReady"] != true {
                            cx.background_executor()
                                .timer(Duration::from_millis(150))
                                .await;
                            continue;
                        }
                        resize = verify_resize(root, window, cx).await?;
                    }
                    window.update(cx, |_, _, cx| {
                        root.update(cx, |root, cx| {
                            root.chat.update(cx, |chat, cx| {
                                chat.compose(question.into(), cx);
                            })
                        })
                    })?;
                    stage = 4;
                }
            }
            4 => {
                let ready = cx.update(|cx| {
                    root.read(cx).chat.read(cx).snapshot(cx)["composer"]
                        .as_str()
                        .is_some_and(|value| value.contains(question))
                });
                if ready {
                    window.update(cx, |_, window, cx| {
                        root.update(cx, |root, cx| {
                            root.chat.update(cx, |chat, cx| chat.send_chat(window, cx))
                        })
                    })?;
                    stage = 5;
                }
            }
            5 => {
                last = cx.update(|cx| root.read(cx).chat.read(cx).snapshot(cx));
                let active = last["activeChat"].as_u64().unwrap_or(0) as usize;
                if last["chats"][active]["state"] == "idle" {
                    let apps = crate::native::apps();
                    library = cx
                        .background_executor()
                        .spawn(async move {
                            let bytes = apps.app_api(
                                "paper-agent",
                                "GET",
                                "/api/library",
                                Vec::new(),
                            )?;
                            Ok::<Value, anyhow::Error>(serde_json::from_slice(&bytes)?)
                        })
                        .await?;
                    if library["reports"].as_array().is_some_and(|r| !r.is_empty()) {
                        window.update(cx, |_, window, cx| {
                            root.update(cx, |root, cx| {
                                root.close_content(
                                    &WorkspaceItem::App {
                                        name: "paper-agent".into(),
                                        panel: "main".into(),
                                    },
                                    window,
                                    cx,
                                );
                                root.sync_native_apps(cx);
                                root.focus_chat(Some(active), crate::workspace::ConversationTab::Chat, cx);
                            })
                        })?;
                        anyhow::ensure!(
                            observation(root, cx).is_null(),
                            "Paper remained mounted after closing its tab"
                        );
                        stage = 6;
                    }
                }
            }
            6 => {
                last = cx.update(|cx| root.read(cx).chat.read(cx).snapshot(cx));
                let active = last["activeChat"].as_u64().unwrap_or(0) as usize;
                let id = &last["chats"][active]["id"];
                if let Some(position) = last["appLinkBounds"].as_array().into_iter().flatten()
                    .find(|link| link["chat"] == *id).and_then(|link| center(&link["bounds"])) {
                    let viewport = cx.update(|cx| root.read(cx).chat.read(cx).chat_scroll.bounds());
                    if position.y < viewport.top() + px(4.)
                        || position.y > viewport.bottom() - px(4.)
                    {
                        cx.update(|cx| {
                            root.update(cx, |root, cx| {
                                root.chat.update(cx, |chat, cx| {
                                    let offset = chat.chat_scroll.offset();
                                    let delta = if position.y < viewport.top() {
                                        px(200.)
                                    } else {
                                        px(-200.)
                                    };
                                    chat.chat_scroll.set_offset(point(
                                        offset.x,
                                        (offset.y + delta)
                                            .clamp(-chat.chat_scroll.max_offset().y, px(0.)),
                                    ));
                                    cx.notify();
                                })
                            })
                        });
                    } else {
                        window.update(cx, |_, window, cx| click(position, window, cx))?;
                        stage = 7;
                    }
                }
            }
            7 => {
                let paper = observation(root, cx);
                anyhow::ensure!(
                    paper["citationError"].is_null(),
                    "Paper source link failed: {paper}"
                );
                if paper["paper"] == paper_id.as_str()
                    && paper["citationRegions"]
                        .as_u64()
                        .is_some_and(|regions| regions > 0)
                {
                    return Ok(json!({
                        "passed":true, "realModel":real_model,
                        "checks":["GPUI file-drop input imports the PDF","rendered Paper Ask control freezes App context without auto-send","shared Host saves an exact PDF evidence report","Chat source pointer input reopens the native Paper reader with highlight regions on the cited page"],
                        "resize":resize, "library":library, "chat":last,
                    }));
                }
            }
            _ => unreachable!(),
        }
        cx.background_executor()
            .timer(Duration::from_millis(150))
            .await;
    }
    anyhow::bail!(
        "Native Paper Chat timed out at stage {stage}: paper={}, chat={last}",
        observation(root, cx)
    )
}

async fn verify_resize(
    root: &Entity<Workbench>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
) -> anyhow::Result<Value> {
    let before = observation(root, cx);
    let width = before["bounds"]["workspace"]["width"]
        .as_f64()
        .ok_or_else(|| anyhow::anyhow!("No rendered Paper viewport before resize"))?;
    let page = before["page"].clone();
    let chat_width = cx.update(|cx| root.read(cx).layout.chat_width);
    let mut bounds = Value::Null;
    let mut grab = None;
    for _ in 0..40 {
        let rendered = cx.update(|cx| root.read(cx).view_bounds.chat_dock.snapshot()["chat-resize"].clone());
        if rendered == bounds {
            if let Some(position) = center(&rendered) {
                grab = Some(position);
                break;
            }
        }
        bounds = rendered;
        cx.background_executor().timer(Duration::from_millis(100)).await;
    }
    let grab = grab.ok_or_else(|| anyhow::anyhow!("No stable rendered Chat splitter: {bounds}"))?;
    window.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position: grab,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
    })?;
    anyhow::ensure!(
        cx.update(|cx| matches!(root.read(cx).chat_dock_drag, Some(crate::workspace_view::ChatDockDrag::Guide(_)))),
        "Rendered Chat splitter did not start its preview drag: {bounds}"
    );

    for distance in [24., 48., 72.] {
        let (drawn, frame) = async_channel::bounded(1);
        window.update(cx, |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    pressed_button: Some(MouseButton::Left),
                    position: point(grab.x - px(distance), grab.y),
                    modifiers: Modifiers::default(),
                }),
                cx,
            );
            window.on_next_frame(move |_, _| {
                let _ = drawn.try_send(());
            });
        })?;
        let mut settled = false;
        for _ in 0..30 {
            if frame.try_recv().is_ok() {
                settled = true;
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
        }
        anyhow::ensure!(
            settled,
            "Native Paper did not draw after resizing by {distance}px"
        );
        let during = observation(root, cx);
        anyhow::ensure!(
            during["bounds"]["workspace"]["width"] == before["bounds"]["workspace"]["width"]
                && during["page"] == page
                && during["pageReady"] == true,
            "Paper viewport or current PDF page changed before the divider was released: {before} → {during}",
        );
        anyhow::ensure!(
            cx.update(|cx| root.read(cx).layout.chat_width) == chat_width,
            "Chat changed size before the divider was released"
        );
    }

    // Release beyond the final move so the check covers the exact release coordinate.
    window.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: point(grab.x - px(84.), grab.y),
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
    })?;
    let mut after = Value::Null;
    for _ in 0..50 {
        after = observation(root, cx);
        let saved = cx.update(|cx| {
            let root = root.read(cx);
            root.layout.chat_width == chat_width + 84.
                && root.preferences_status == crate::settings_menu::PreferenceSaveState::Saved
        });
        let after_width = after["bounds"]["workspace"]["width"].as_f64();
        if saved
            && after_width.is_some_and(|actual| (actual - (width - 84.)).abs() < 1.)
            && after["page"] == page
            && after["pageReady"] == true
        {
            return Ok(
                json!({"before":before,"after":after,"dragSamples":3,"chatWidth":chat_width+84.}),
            );
        }
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
    }
    anyhow::bail!(
        "PDF viewport or saved Chat width did not settle after release: {before} → {after}"
    )
}
