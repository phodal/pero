//! Keep the actual helper bundle within reach while System Settings is active.
use crate::{app::Workbench, native};
use gpui_kit::{
    component::{Icon, WindowExt, button::*, notification::Notification},
    prelude::*,
    *,
};
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
use pero_contracts::{computer_runtime::ComputerControl, i18n::text};
use pero_theme::{ActionKind, Chrome, action_button};
use std::{path::PathBuf, sync::Arc};

struct PermissionWindow(AnyWindowHandle);
impl Global for PermissionWindow {}

struct ComputerPermissions {
    owner: WeakEntity<Workbench>,
    bundle: PathBuf,
    icon: Option<Arc<Image>>,
    locale: String,
    error: Option<String>,
}

pub(super) fn draggable(element: Stateful<Div>, path: PathBuf) -> Stateful<Div> {
    element
        .cursor_grab()
        .on_drag(path, |_, _, _, cx| cx.new(|_| Empty))
        .external_drag_payload(|path: &PathBuf, _, _| {
            Some(ExternalDragPayload::Files(FileDragPaths::new([(
                path.clone(),
                true,
            )])))
        })
}

fn refresh() -> Option<String> {
    native::computer_control(ComputerControl::Get {}).err()
}

impl Workbench {
    pub(super) fn pick_failed(
        &self,
        error: anyhow::Error,
        win: &mut Window,
        cx: &mut Context<Self>,
    ) {
        win.push_notification(Notification::error(error.to_string()), cx);
        if error.is::<crate::native_live_pick::SetupRequired>() {
            self.show_computer_permissions(win, cx);
        }
    }

    pub(super) fn show_computer_permissions(&self, win: &mut Window, cx: &mut Context<Self>) {
        let Some(bundle) =
            native::computer_app().filter(|p| p.join("Contents/MacOS/pero-computer").is_file())
        else {
            win.push_notification(Notification::error(self.t("computer.helper_missing")), cx);
            return;
        };
        let owner = cx.entity().downgrade();
        let locale = self.locale.clone();
        let display = win.display(cx);
        let area = display
            .as_ref()
            .map_or(win.bounds(), |d| d.visible_bounds());
        cx.defer(move |cx| {
            cx.activate(true);
            if let Some(window) = cx.try_global::<PermissionWindow>().map(|p| p.0)
                && window.update(cx, |_, w, _| w.activate_window()).is_ok()
            {
                let _ = refresh();
                return;
            }
            let width = px(404.);
            let origin = point(
                (area.right() - width - px(22.)).max(area.left()),
                area.top() + px(48.),
            );
            let options = WindowOptions {
                titlebar: None,
                kind: WindowKind::Floating,
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    origin,
                    size(width, px(252.)),
                ))),
                display_id: display.map(|d| d.id()),
                is_resizable: false,
                is_minimizable: false,
                ..Default::default()
            };
            let result = gpui_kit::open_window(options, cx, |w, cx| {
                w.set_window_title(text(&locale, "computer.setup"));
                crate::native_computer_preview::configure_floating_window(w);
                if let Some(panel) = crate::native_computer_preview::appkit_window(w) {
                    use objc2_app_kit::NSWindowCollectionBehavior as Behavior;
                    // Keep the drag source in the active Stage Manager set.
                    let behavior =
                        panel.collectionBehavior() - Behavior::Primary - Behavior::Auxiliary;
                    panel.setCollectionBehavior(behavior | Behavior::CanJoinAllApplications);
                }
                let image = NSWorkspace::sharedWorkspace().iconForFile(
                    &objc2_foundation::NSString::from_str(&bundle.to_string_lossy()),
                );
                let icon = image.TIFFRepresentation().and_then(|data| {
                    let rep = NSBitmapImageRep::imageRepWithData(&data)?;
                    let png = unsafe {
                        rep.representationUsingType_properties(
                            NSBitmapImageFileType::PNG,
                            &objc2_foundation::NSDictionary::new(),
                        )
                    }?;
                    Some(Arc::new(Image::from_bytes(ImageFormat::Png, png.to_vec())))
                });
                cx.new(|cx: &mut Context<ComputerPermissions>| {
                    if let Some(owner) = owner.upgrade() {
                        cx.observe(&owner, |_, _, cx| cx.notify()).detach();
                    }
                    ComputerPermissions {
                        owner,
                        bundle,
                        icon,
                        locale,
                        error: refresh(),
                    }
                })
            });
            match result {
                Ok((window, _)) => cx.set_global(PermissionWindow(window)),
                Err(e) => eprintln!("Could not show Computer Use permissions: {e}"),
            }
        });
    }
}

impl Render for ComputerPermissions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chrome = Chrome::from_app(cx);
        let p = chrome.palette;
        let t = |key| text(&self.locale, key);
        let owner = self.owner.upgrade();
        let state = owner.as_ref().and_then(|o| o.read(cx).computer.as_ref());
        let path = self.bundle.clone();
        let source = draggable(
            div()
                .id("permission-source")
                .mx_4()
                .px_3()
                .h(px(74.))
                .flex()
                .items_center()
                .gap_3()
                .bg(p.surface_muted)
                .rounded_lg()
                .border_1()
                .border_color(p.border)
                .hover(|el| el.bg(p.surface_pressed))
                .when_some(self.icon.clone(), |el, icon| {
                    el.child(img(icon).size(px(50.)))
                })
                .child(
                    div()
                        .flex_1()
                        .font_weight(FontWeight::MEDIUM)
                        .child("Pero Computer Use.app"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_muted)
                        .child(t("computer.drag_prompt")),
                ),
            self.bundle.clone(),
        );
        let mut body = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .bg(p.surface)
            .text_color(p.text)
            .text_sm()
            .child(
                div()
                    .h(px(42.))
                    .px_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .on_mouse_down(MouseButton::Left, |_, win, _| win.start_window_move())
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t("computer.setup")),
                    )
                    .child(
                        Button::new("close")
                            .ghost()
                            .size(px(22.))
                            .p_0()
                            .icon(Icon::default().path("icons/x.svg").size(px(15.)))
                            .accessibility_label(t("computer.pick_close"))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(|_, win, _| win.remove_window()),
                    ),
            )
            .child(source);
        for pane in crate::settings_computer::PrivacyPane::for_computer(state) {
            body = body.child(pero_theme::settings_row(
                t(pane.name),
                None,
                Some(pero_theme::badge(t(pane.status), chrome).into_any_element()),
                action_button(
                    pane.open,
                    t("settings.open_system_settings"),
                    ActionKind::Ghost,
                    chrome,
                    cx,
                )
                .accessibility_label(t(pane.open))
                .on_click(move |_, _, cx| cx.open_url(pane.url))
                .into_any_element(),
                chrome,
            ));
        }
        body.when_some(self.error.clone(), |el, e| {
            el.child(
                div()
                    .px_4()
                    .truncate()
                    .text_xs()
                    .text_color(p.error)
                    .child(e),
            )
        })
        .child(
            div()
                .px_4()
                .mt_auto()
                .pb_3()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    action_button(
                        "finder",
                        t("computer.reveal_helper"),
                        ActionKind::Ghost,
                        chrome,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.error = std::process::Command::new("/usr/bin/open")
                            .arg("-R")
                            .arg(&path)
                            .spawn()
                            .err()
                            .map(|e| e.to_string());
                        cx.notify();
                    })),
                )
                .child(
                    action_button(
                        "refresh",
                        t("computer.refresh"),
                        ActionKind::Ghost,
                        chrome,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.error = refresh();
                        cx.notify()
                    })),
                ),
        )
    }
}
