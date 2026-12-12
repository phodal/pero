//! Pick against the exact pixels admitted by Appshot. No live input anchor.
mod dictation;
mod pick;
use crate::{app::Workbench, workspace::ConversationTab};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use gpui_kit::component::WindowExt;
use gpui_kit::{
    component::{
        Icon,
        button::*,
        input::{Input, InputEvent, InputState},
        notification::Notification,
    },
    prelude::*,
    *,
};
use pero_chat_ui::ChatPanel;
use pero_contracts::{
    computer_runtime::{ComputerAppshotResponse, PickSurface},
    context::{ContextContent, ContextKind, ContextReference},
    i18n::text,
};
use pero_theme::{ActionKind, Chrome, action_button};
use pick::FrozenWindow;
pub(super) use pick::ScreenPick;
use std::{io::Cursor, sync::Arc};

#[derive(Clone, Copy, PartialEq, Debug)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}
impl Rect {
    fn from([x, y, w, h]: [f64; 4]) -> Self {
        Self { x, y, w, h }
    }
    fn contains(self, r: Self) -> bool {
        r.x >= self.x
            && r.y >= self.y
            && r.x + r.w <= self.x + self.w
            && r.y + r.h <= self.y + self.h
    }
    fn pixels(self, bounds: Self, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let sx = width as f64 / bounds.w;
        let sy = height as f64 / bounds.h;
        let x = (self.x * sx).floor() as u32;
        let y = (self.y * sy).floor() as u32;
        let right = (((self.x + self.w) * sx).ceil() as u32).min(width);
        let bottom = (((self.y + self.h) * sy).ceil() as u32).min(height);
        (x, y, right - x, bottom - y)
    }
}
struct ScreenSelection {
    bounds: Rect,
    regions: Vec<(Rect, String)>,
    luma: image::GrayImage,
    selected: Vec<Rect>,
    start: Option<(f64, f64)>,
    hover: Option<Rect>,
}
impl ScreenSelection {
    fn candidate(&self, x: f64, y: f64) -> Option<Rect> {
        if let Some((a, b)) = self.start {
            let x = x.clamp(0., self.bounds.w);
            let y = y.clamp(0., self.bounds.h);
            let w = (a - x).abs();
            let h = (b - y).abs();
            if w.max(h) > 4. {
                return (w >= 4. && h >= 4.).then_some(Rect {
                    x: x.min(a),
                    y: y.min(b),
                    w,
                    h,
                });
            }
        }
        // A calendar event can expose its title again as a smaller child.
        // Prefer the enclosing, equally named control to include its time.
        let hit = self
            .regions
            .iter()
            .filter(|(r, _)| r.contains(Rect { x, y, w: 0., h: 0. }))
            .min_by(|(a, _), (b, _)| (a.w * a.h).total_cmp(&(b.w * b.h)))
            .map(|(inner, label)| {
                self.regions
                    .iter()
                    .filter(|(outer, name)| {
                        name == label
                            && outer != inner
                            && outer.contains(*inner)
                            && outer.w * outer.h <= 5. * inner.w * inner.h
                    })
                    .map(|(r, _)| *r)
                    .min_by(|a, b| (a.w * a.h).total_cmp(&(b.w * b.h)))
                    .unwrap_or(*inner)
            });
        if hit.is_some_and(|r| r.w * r.h < self.bounds.w * self.bounds.h * 0.12) {
            return hit;
        }
        self.ruled_cell(x, y)
            .filter(|r| hit.is_none_or(|outer| outer.contains(*r)))
            .or(hit)
    }

    // Look for four continuous rules around the pointer. Sparse glyph edges
    // must not shrink a free-form selection to a single letter.
    fn ruled_cell(&self, x: f64, y: f64) -> Option<Rect> {
        let (width, height) = self.luma.dimensions();
        let sx = width as f64 / self.bounds.w;
        let sy = height as f64 / self.bounds.h;
        let (cx, cy) = ((x * sx) as i32, (y * sy) as i32);
        let edge = |vertical: bool, at: i32, pos: i32| {
            let sample = |i| {
                let (u, v) = if vertical { (i, pos) } else { (pos, i) };
                self.luma.get_pixel(u as u32, v as u32)[0]
            };
            sample(at - 1).abs_diff(sample(at)) >= 14
        };
        let search = |vertical: bool, dir: i32| {
            let (start, pos, limit, cross) = if vertical {
                (cx, cy, width, height)
            } else {
                (cy, cx, height, width)
            };
            if pos < 6 || pos + 6 >= cross as i32 {
                return None;
            }
            (1..=512)
                .map(|i| start + i * dir)
                .take_while(|&at| at > 0 && at < limit as i32)
                .find(|&at| {
                    edge(vertical, at, pos)
                        && (pos - 6..=pos + 6)
                            .filter(|&p| edge(vertical, at, p))
                            .count()
                            >= 11
                })
        };
        let (l, r, t, b) = (
            search(true, -1)?,
            search(true, 1)?,
            search(false, -1)?,
            search(false, 1)?,
        );
        if r - l < 24 || b - t < 14 {
            return None;
        }
        for (vertical, at, start, end) in [
            (true, l, t, b),
            (true, r, t, b),
            (false, t, l, r),
            (false, b, l, r),
        ] {
            if (start..end).filter(|&p| edge(vertical, at, p)).count() * 5
                < 4 * (end - start) as usize
            {
                return None;
            }
        }
        Some(Rect {
            x: l as f64 / sx,
            y: t as f64 / sy,
            w: (r - l) as f64 / sx,
            h: (b - t) as f64 / sy,
        })
    }
    fn select(&mut self, r: Rect, add: bool) {
        if !add {
            self.selected.clear();
        }
        if let Some(i) = self.selected.iter().position(|v| *v == r) {
            self.selected.remove(i);
        } else {
            self.selected.push(r);
        }
        self.hover = None;
    }
    fn content(&self, r: Rect) -> String {
        let mut labels = vec![];
        for (bounds, label) in &self.regions {
            if r.contains(*bounds) && !labels.contains(&label.as_str()) {
                labels.push(label.as_str());
            }
        }
        labels.join("\n").chars().take(6000).collect()
    }
}
struct ScreenPicker {
    owner: WeakEntity<Workbench>,
    main: AnyWindowHandle,
    chat: Entity<ChatPanel>,
    locale: String,
    workspace: String,
    original: Option<String>,
    target: Option<String>,
    app_name: String,
    app_icon: Option<Arc<Image>>,
    title: String,
    pinned: Vec<ScreenPick>,
    selection: ScreenSelection,
    pixels: image::DynamicImage,
    frame: Arc<RenderImage>,
    focus: FocusHandle,
    input: Entity<InputState>,
    listening: Option<dictation::Dictation>,
    error: Option<String>,
    sent: Option<usize>,
}
pub(super) fn open(
    owner: WeakEntity<Workbench>,
    chat: Entity<ChatPanel>,
    locale: String,
    pid: i32,
    shot: ComputerAppshotResponse,
    live: Option<crate::native_live_pick::Selection>,
    pinned: Vec<ScreenPick>,
    target: Option<String>,
    window: &mut Window,
    cx: &mut App,
) {
    let failure = text(&locale, "computer.pick_failed");
    let Some(FrozenWindow {
        x,
        y,
        title,
        selection,
        pixels,
    }) = FrozenWindow::decode(shot, live)
    else {
        cx.activate(true);
        window.activate_window();
        window.push_notification(Notification::error(failure), cx);
        return;
    };
    let Rect { w, h, .. } = selection.bounds;
    let mut rgba = pixels.to_rgba8();
    for c in rgba.chunks_exact_mut(4) {
        c.swap(0, 2);
    }
    let frame = Arc::new(RenderImage::new([image::Frame::new(rgba)]));
    let app = objc2_app_kit::NSRunningApplication::runningApplicationWithProcessIdentifier(pid);
    let app_name = app
        .as_ref()
        .and_then(|a| a.localizedName())
        .map(|s| s.to_string())
        .unwrap_or_else(|| title.clone());
    let app_icon = app.and_then(|a| {
        use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep};
        let tiff = a.icon()?.TIFFRepresentation()?;
        let rep = NSBitmapImageRep::imageRepWithData(&tiff)?;
        // PNG accepts an empty properties dictionary (default encoding).
        let data = unsafe {
            rep.representationUsingType_properties(
                NSBitmapImageFileType::PNG,
                &objc2_foundation::NSDictionary::new(),
            )
        }?;
        Some(Arc::new(Image::from_bytes(ImageFormat::Png, data.to_vec())))
    });
    let panel = chat.read(cx);
    let workspace = panel.workspace.clone();
    let original = panel.active_chat.map(|i| panel.chats[i].id.clone());
    let main = window.window_handle();
    let options = WindowOptions {
        titlebar: None,
        // A regular key window lets the input receive macOS text composition.
        kind: WindowKind::Normal,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(px(x as f32), px(y as f32)),
            size(px(w as f32), px(h as f32)),
        ))),
        is_resizable: false,
        focus: true,
        ..Default::default()
    };
    cx.defer(move |cx| {
        cx.activate(true);
        let result = gpui_kit::open_window(options, cx, |win, cx| {
            win.set_window_title("Pero");
            cx.new(|cx: &mut Context<ScreenPicker>| {
                let focus = cx.focus_handle();
                focus.focus(win, cx);
                let input = cx.new(|cx| {
                    InputState::new(win, cx).placeholder(text(&locale, "computer.pick_placeholder"))
                });
                if !selection.selected.is_empty() {
                    let editor = input.clone();
                    win.on_next_frame(move |win, cx| {
                        win.activate_window();
                        editor.update(cx, |input, cx| input.focus(win, cx));
                        #[cfg(feature = "native-probe")]
                        if std::env::args().nth(3).as_deref() == Some("appshot")
                            && std::env::var("PERO_NATIVE_PICK_PROBE").as_deref() == Ok("live")
                        {
                            win.on_next_frame(|_, _| {
                                unsafe extern "C" {
                                    fn pero_probe_composition();
                                }
                                unsafe { pero_probe_composition() };
                            });
                        }
                    });
                }
                cx.subscribe_in(&input, win, |this, _, e: &InputEvent, win, cx| {
                    if matches!(e, InputEvent::PressEnter { .. }) {
                        this.commit(true, win, cx);
                    }
                })
                .detach();
                cx.observe(&chat, |_, _, cx| cx.notify()).detach();
                ScreenPicker {
                    owner,
                    main,
                    chat,
                    locale,
                    workspace,
                    original,
                    target,
                    title,
                    pinned,
                    app_name,
                    app_icon,
                    selection,
                    pixels,
                    frame,
                    focus,
                    input,
                    listening: None,
                    error: None,
                    sent: None,
                }
            })
        });
        if let Err(e) = &result {
            eprintln!("Screen picker: {e}");
            let _ = main.update(cx, |_, window, cx| {
                window.activate_window();
                window.push_notification(Notification::error(failure), cx);
            });
        }
        #[cfg(feature = "native-probe")]
        if let Ok((handle, view)) = result
            && std::env::args().nth(3).as_deref() == Some("appshot")
            && matches!(
                std::env::var("PERO_NATIVE_PICK_PROBE").as_deref(),
                Ok("send" | "arrow" | "full" | "attach" | "composer" | "cancel")
            )
        {
            let _ = handle.update(cx, move |_, win, _| {
                win.on_next_frame(move |win, cx| {
                    let click = |position, win: &mut Window, cx: &mut App| {
                        win.dispatch_event(
                            PlatformInput::MouseDown(MouseDownEvent {
                                button: MouseButton::Left,
                                position,
                                click_count: 1,
                                ..Default::default()
                            }),
                            cx,
                        );
                        win.dispatch_event(
                            PlatformInput::MouseUp(MouseUpEvent {
                                button: MouseButton::Left,
                                position,
                                click_count: 1,
                                ..Default::default()
                            }),
                            cx,
                        );
                    };
                    click(point(px(76.), px(85.)), win, cx);
                    win.on_next_frame(move |win, cx| {
                        let mode = std::env::var("PERO_NATIVE_PICK_PROBE").unwrap();
                        if mode == "cancel" {
                            let picker = win.window_handle().window_id();
                            cx.on_window_closed(move |_, id| {
                                if picker == id {
                                    let path =
                                        std::path::PathBuf::from(std::env::args().nth(2).unwrap());
                                    std::fs::write(path.with_extension("closed"), "").unwrap();
                                }
                            })
                            .detach();
                            assert!(!view.read(cx).selection.selected.is_empty());
                            win.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
                        } else if mode == "send" || mode == "arrow" {
                            for key in ["w", "h", "a", "t"] {
                                win.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                            }
                            if mode == "arrow" {
                                click(point(px(345.), px(135.)), win, cx);
                            } else {
                                win.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx);
                            }
                        } else {
                            // Exercise the visible + control, including its hit area.
                            click(point(px(310.), px(135.)), win, cx);
                            if mode == "full" {
                                win.on_next_frame(move |_, cx| {
                                    let picker = view.read(cx);
                                    assert!(picker.error.is_some() && !picker.selection.selected.is_empty());
                                    let receipt = std::path::PathBuf::from(std::env::args().nth(2).unwrap());
                                    std::fs::write(receipt.with_extension("rejected"), "").unwrap();
                                });
                            }
                        }
                    });
                });
            });
        }
    });
}
impl ScreenPicker {
    fn position(&self, p: Point<Pixels>, win: &Window) -> (f64, f64) {
        let s = win.viewport_size();
        let b = self.selection.bounds;
        (
            f32::from(p.x) as f64 * b.w / f32::from(s.width) as f64,
            f32::from(p.y) as f64 * b.h / f32::from(s.height) as f64,
        )
    }
    fn reveal(&self, win: &mut Window, cx: &mut Context<Self>) {
        let Some(owner) = self.owner.upgrade() else {
            return;
        };
        let target = self.target.clone();
        let main = self.main;
        win.remove_window();
        cx.defer(move |cx| {
            let _ = main.update(cx, |_, window, cx| {
                owner.update(cx, |root, cx| {
                    let i = root
                        .chat
                        .read(cx)
                        .chats
                        .iter()
                        .position(|c| Some(&c.id) == target.as_ref());
                    if i.is_some() {
                        root.focus_chat(i, ConversationTab::Chat, cx);
                    }
                });
                window.activate_window();
            });
        })
    }
    fn commit(&mut self, send: bool, win: &mut Window, cx: &mut Context<Self>) {
        if self.sent.is_some() || self.selection.selected.is_empty() {
            return;
        }
        if self
            .input
            .update(cx, |input, cx| input.marked_text_range(win, cx).is_some())
        {
            return;
        }
        self.stop_dictation(win, cx);
        let question = self.input.read(cx).value().to_string();
        if send && question.trim().is_empty() {
            return;
        }
        let panel = self.chat.read(cx);
        let active = panel.active_chat.map(|i| &panel.chats[i]);
        if panel.workspace != self.workspace || active.map(|c| &c.id) != self.original.as_ref() {
            self.error = Some(text(&self.locale, "computer.appshot_conversation_changed").into());
            cx.notify();
            return;
        }
        let images = self.target.is_none()
            || active.is_some_and(|c| c.session_id.is_empty() || c.capabilities.images);
        let mut refs = vec![];
        let picks = self
            .selection
            .selected
            .iter()
            .map(|r| ScreenPick::crop(&self.title, &self.selection, &self.pixels, *r));
        for item in self.pinned.iter().cloned().map(Some).chain(picks) {
            let Some(item) = item else {
                self.error = Some(text(&self.locale, "computer.pick_failed").into());
                cx.notify();
                return;
            };
            if !item.append(images, &mut refs) {
                self.error = Some(text(&self.locale, "composer.image_unsupported").into());
                cx.notify();
                return;
            }
        }
        if ContextReference::validate_all(&refs).is_err() {
            self.error = Some(text(&self.locale, "computer.pick_limit").into());
            cx.notify();
            return;
        }
        if self.target.is_none() {
            let Some(owner) = self.owner.upgrade() else {
                return;
            };
            owner.update(cx, |root, cx| root.new_chat(cx));
            let p = self.chat.read(cx);
            self.target = p.active_chat.map(|i| p.chats[i].id.clone());
            self.original = self.target.clone();
        }
        let Some(id) = self.target.clone() else {
            return;
        };
        if !send {
            let result = self.main.update(cx, |_, window, cx| {
                self.chat.update(cx, |panel, cx| {
                    panel.try_compose_in_thread(id, question, refs, window, cx)
                })
            });
            match result {
                Ok(Ok(())) => self.reveal(win, cx),
                Ok(Err(message)) => self.error = Some(message),
                Err(_) => self.error = Some(text(&self.locale, "computer.pick_failed").into()),
            }
            cx.notify();
            return;
        }
        let p = self.chat.read(cx);
        let Some(c) = p.active_chat.map(|i| &p.chats[i]).filter(|c| c.id == id) else {
            return;
        };
        let start = c.messages.len();
        if self
            .chat
            .update(cx, |p, cx| p.submit_prompt(question, refs, cx))
        {
            self.sent = Some(start);
            self.error = None;
        } else {
            self.error = Some(text(&self.locale, "computer.pick_failed").into());
        }
        cx.notify();
    }
}
impl Render for ScreenPicker {
    fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chrome = Chrome::from_app(cx);
        let p = chrome.palette;
        let frame = self.frame.clone();
        let size = win.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let sx = width / self.selection.bounds.w as f32;
        let sy = height / self.selection.bounds.h as f32;
        let t = |key| text(&self.locale, key);
        let mut scene = div()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .capture_action(
                cx.listener(|_, _: &gpui_kit::component::input::Escape, w, cx| {
                    cx.stop_propagation();
                    w.remove_window();
                }),
            )
            .on_key_down(cx.listener(|_, e: &KeyDownEvent, w, _| {
                if e.keystroke.key == "escape" {
                    w.remove_window()
                }
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        let _ = w.paint_image(b, b, Corners::default(), frame, 0, false);
                    },
                )
                .size_full(),
            );
        for r in self
            .selection
            .selected
            .iter()
            .chain(self.selection.hover.iter())
        {
            scene = scene.child(
                div()
                    .absolute()
                    .left(px(r.x as f32 * sx))
                    .top(px(r.y as f32 * sy))
                    .w(px(r.w as f32 * sx))
                    .h(px(r.h as f32 * sy))
                    .border_1()
                    .rounded_sm()
                    .border_color(p.tint_blue_strong)
                    .bg(p.tint_blue_strong.opacity(0.18)),
            );
        }
        if self.sent.is_none() {
            scene = scene.child(
                div()
                    .absolute()
                    .inset_0()
                    .cursor(CursorStyle::Crosshair)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, e: &MouseDownEvent, w, _| {
                            this.selection.start = Some(this.position(e.position, w));
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, w, cx| {
                        let (x, y) = this.position(e.position, w);
                        let next = this.selection.candidate(x, y);
                        if next != this.selection.hover {
                            this.selection.hover = next;
                            cx.notify();
                        }
                    }))
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.selection.start = None;
                            this.selection.hover = None;
                            cx.notify();
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, e: &MouseUpEvent, w, cx| {
                            if this.selection.start.is_none() {
                                return;
                            }
                            let (x, y) = this.position(e.position, w);
                            let r = this.selection.candidate(x, y);
                            this.selection.start = None;
                            if let Some(r) = r {
                                use objc2_app_kit::{
                                    NSHapticFeedbackManager, NSHapticFeedbackPattern,
                                    NSHapticFeedbackPerformanceTime, NSHapticFeedbackPerformer,
                                };
                                this.selection.select(r, e.modifiers.shift);
                                NSHapticFeedbackManager::defaultPerformer()
                                    .performFeedbackPattern_performanceTime(
                                        NSHapticFeedbackPattern::Alignment,
                                        NSHapticFeedbackPerformanceTime::Now,
                                    );
                                this.error = None;
                                w.activate_window();
                                this.input.update(cx, |input, cx| input.focus(w, cx));
                            }
                            cx.notify();
                        }),
                    ),
            );
        }
        let mut card = div()
            .occlude()
            .absolute()
            .rounded_xl()
            .shadow_lg()
            .bg(p.surface)
            .text_color(p.text)
            .text_sm()
            .border_1()
            .border_color(p.border)
            .p_2()
            .flex()
            .flex_col()
            .gap_1();
        let close = Button::new("dismiss")
            .ghost()
            .rounded_full()
            .size(px(22.))
            .p_0()
            .icon(Icon::default().path("icons/x.svg").size(px(14.)))
            .tooltip(t("computer.pick_close"))
            .accessibility_label(t("computer.pick_close"))
            .on_click(cx.listener(|_, _, w, _| w.remove_window()));
        let panel = self.chat.read(cx);
        let chat = panel
            .chats
            .iter()
            .find(|c| Some(&c.id) == self.target.as_ref());
        let dest = chat
            .map(|c| c.title.display())
            .unwrap_or(t("computer.pick_new"));
        let mut row = div().flex().items_center().gap_1();
        if let Some(r) = self.selection.selected.last() {
            let cw = width.min(344.);
            let top = r.y as f32 * sy;
            let bottom = (r.y + r.h) as f32 * sy + 9.;
            // Keep the selection visible even when the reply has to scroll.
            let ch = if self.sent.is_some() {
                (height - bottom).max(top - 10.).clamp(94., 230.)
            } else if self.error.is_some() {
                92.
            } else {
                52.
            };
            let left = (r.x as f32 * sx).clamp(0., width - cw);
            let above = bottom + ch > height && top >= ch + 9.;
            let y = if above {
                top - ch - 9.
            } else {
                bottom.min((height - ch).max(0.))
            };
            let label = self.selection.content(*r);
            let name = label.lines().next().unwrap_or(&self.title);
            let badge_y = if self.sent.is_some() && y < bottom && y + ch > top {
                (y - 38.).max(0.)
            } else if above {
                bottom.min(height - 34.)
            } else if top >= 42. {
                top - 41.
            } else {
                (y + ch + 5.).min(height - 34.)
            };
            let badge = div()
                .occlude()
                .absolute()
                .left(px(left))
                .top(px(badge_y.max(0.)))
                .flex()
                .items_center()
                .gap_1p5()
                .h(px(32.))
                .max_w(px(cw))
                .px_2()
                .rounded_lg()
                .bg(p.surface_muted)
                .border_1()
                .border_color(p.border)
                .shadow_md()
                .text_sm()
                .text_color(p.text)
                .when_some(self.app_icon.clone(), |el, icon| {
                    el.child(img(icon).size(px(21.)).flex_none())
                })
                .child(
                    div()
                        .max_w(px(118.))
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(self.app_name.clone()),
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(p.text_muted)
                        .child(name.to_owned()),
                )
                .when(self.selection.selected.len() > 1, |el| {
                    el.child(format!("×{}", self.selection.selected.len()))
                })
                .child(close);
            scene = scene.child(badge);
            card = card.left(px(left)).top(px(y)).w(px(cw)).bg(p.surface_muted);
            row = row.child(div().flex_1().min_w_0().truncate().child(dest.to_owned()));
            if let Some(start) = self.sent {
                let reply = chat.map_or(t("computer.appshot_conversation_changed"), |c| {
                    let messages = c.messages.get(start..).unwrap_or_default();
                    // A subsequent prompt belongs to another turn, including its error.
                    let end = messages.iter().enumerate().skip(1)
                        .find(|(_, m)| m.role == "user").map(|(i, _)| i);
                    let turn = &messages[..end.unwrap_or(messages.len())];
                    let pending = end.is_none() && (c.busy() || c.queued.is_some());
                    if end.is_none() && let Some(error) = c.error.as_deref() {
                        return error;
                    }
                    turn.iter().rev().find(|m| m.role == "assistant" && !m.text.is_empty())
                        .map(|m| m.text.as_str())
                        .unwrap_or(t(if pending { "computer.pick_waiting" } else { "computer.pick_no_reply" }))
                });
                row = row.child(
                    action_button(
                        "open-chat",
                        t("computer.pick_open"),
                        ActionKind::Ghost,
                        chrome,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, w, cx| this.reveal(w, cx))),
                );
                card = card.child(row).child(
                    div()
                        .id("reply")
                        .max_h(px(ch - 70.))
                        .overflow_y_scroll()
                        .child(reply.to_owned()),
                );
            } else {
                let attach = format!("{} · {}", t("computer.pick_attach"), dest);
                let ask = format!("{} · {}", t("computer.pick_ask"), dest);
                // Keep the source label separate so the selected content stays visible.
                let listening = self.listening.is_some();
                let microphone = t(if listening {
                    "computer.stop_dictation"
                } else {
                    "computer.dictate"
                });
                let controls = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(32.))
                    .child(
                        div()
                            .flex_none()
                            .size(px(23.))
                            .rounded_full()
                            .bg(p.tint_blue_strong)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(p.surface)
                            .child(Icon::default().path("icons/ai-sparkles.svg").size(px(15.))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_base()
                            .child(Input::new(&self.input).appearance(false).bordered(false)),
                    )
                    .child(
                        Button::new("dictate")
                            .ghost()
                            .rounded_full()
                            .p_0()
                            .size(px(30.))
                            .bg(if listening {
                                p.error
                            } else {
                                p.surface_pressed
                            })
                            .text_color(if listening { p.surface } else { p.text_muted })
                            .icon(
                                Icon::default()
                                    .path(if listening {
                                        "icons/square.svg"
                                    } else {
                                        "icons/mic.svg"
                                    })
                                    .size(px(16.)),
                            )
                            .tooltip(microphone)
                            .accessibility_label(microphone)
                            .on_click(cx.listener(|this, _, w, cx| this.toggle_dictation(w, cx))),
                    )
                    .child(
                        Button::new("attach")
                            .ghost()
                            .rounded_full()
                            .p_0()
                            .size(px(30.))
                            .bg(p.surface_pressed)
                            .icon(Icon::default().path("icons/plus.svg").size(px(17.)))
                            .tooltip(attach.clone())
                            .accessibility_label(attach)
                            .on_click(cx.listener(|this, _, w, cx| this.commit(false, w, cx))),
                    )
                    .child(
                        Button::new("ask")
                            .ghost()
                            .rounded_full()
                            .p_0()
                            .size(px(30.))
                            .bg(p.tint_blue_strong)
                            .text_color(p.surface)
                            .icon(Icon::default().path("icons/arrow-up.svg").size(px(18.)))
                            .tooltip(ask.clone())
                            .accessibility_label(ask)
                            .on_click(cx.listener(|this, _, w, cx| this.commit(true, w, cx))),
                    );
                card = card.rounded(px(25.)).child(controls);
                if let Some(err) = self.error.as_ref() {
                    card = card.child(div().text_color(p.error).child(err.clone()));
                }
            }
        } else {
            card = card
                .left(px(10.))
                .top(px(10.))
                .max_w(px((width - 20.).max(0.)))
                .child(
                    row.child(div().flex_1().min_w_0().child(t("computer.pick_help")))
                        .child(close),
                );
        }
        if !self.pinned.is_empty() {
            let mut list = div()
                .id("also-picked")
                .absolute()
                .occlude()
                .right(px(6.))
                .top(px(if width >= 550. {
                    6.
                } else {
                    (height - 88.).max(0.)
                }))
                .max_h(px(if width >= 550. { height * 0.5 } else { 80. }))
                .overflow_y_scroll()
                .bg(p.surface)
                .rounded_lg()
                .shadow_md()
                .p_1()
                .w(px(172.));
            for (i, pick) in self.pinned.iter().enumerate() {
                list = list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .text_color(p.text)
                        .child(
                            img(pick.preview.clone())
                                .size(px(28.))
                                .object_fit(ObjectFit::Contain),
                        )
                        .child(div().flex_1().truncate().child(pick.label.clone()))
                        .when(self.sent.is_none(), |el| {
                            el.child(
                                Button::new(("unpin", i))
                                    .ghost()
                                    .p_0()
                                    .size(px(22.))
                                    .icon(Icon::default().path("icons/x.svg").size(px(14.)))
                                    .accessibility_label(t("computer.pick_remove"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.pinned.remove(i);
                                        this.error = None;
                                        cx.notify();
                                    })),
                            )
                        }),
                );
            }
            scene = scene.child(list);
        }
        scene.child(card)
    }
}

#[cfg(test)]
mod tests {
    use super::{Rect, ScreenSelection};
    #[test]
    fn selection_geometry() {
        let bounds = Rect::from([0., 0., 1000., 700.]);
        let a = Rect::from([100., 80., 240., 80.]);
        let b = Rect::from([340., 80., 240., 80.]);
        let mut state = ScreenSelection {
            bounds,
            luma: image::GrayImage::new(1000, 700),
            regions: vec![(bounds, "all".into()), (a, "a".into()), (b, "b".into())],
            selected: vec![],
            start: None,
            hover: None,
        };
        assert_eq!(state.candidate(101., 81.), Some(a));
        assert_eq!(a.pixels(bounds, 1500, 1050), (150, 120, 360, 120));
        assert_eq!(state.content(a), "a");
        state.select(a, false);
        state.select(b, true);
        state.select(a, true);
        assert_eq!(state.selected, [b]);
        state
            .regions
            .push((Rect::from([100., 80., 225., 22.]), "a".into()));
        assert_eq!(state.candidate(101., 81.), Some(a));
        state.regions.clear();
        assert_eq!(state.candidate(200., 120.), None);
        for x in 100..340 {
            for y in 80..160 {
                state.luma.put_pixel(x, y, image::Luma([240]));
            }
        }
        assert_eq!(state.candidate(200., 120.), Some(a));
        state.start = Some((340., 160.));
        assert_eq!(state.candidate(100., 80.), Some(a));
    }
}
