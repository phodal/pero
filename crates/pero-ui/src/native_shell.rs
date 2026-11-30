use gpui_kit::{
    component::{Icon, WindowExt},
    prelude::*,
    *,
};
use nsh_platform_gpui::{App as ShellApp, AppOptions, AppView, Appearance, Bundle};

const SOURCE: &str = include_str!("../../../shell/.nsh/out/bundle.js");
const CAPABILITIES: &str = include_str!("../../../shell/.nsh/out/capabilities.json");
const APP_ID: &str = "dev.pero.research-workspace";

pub(crate) fn launcher(label: String, collapsed: bool, cx: &App) -> impl IntoElement {
    let chrome = pero_theme::Chrome::from_app(cx);
    let icon = Icon::default().path("icons/globe.svg");
    let button = if collapsed {
        pero_theme::ghost_icon_button("research-workspace", chrome, cx)
            .icon(icon)
            .tooltip(label.clone())
    } else {
        pero_theme::sidebar_menu_button(
            "research-workspace",
            label.clone(),
            None,
            icon,
            false,
            chrome,
            cx,
        )
        .dropdown_caret(false)
    };
    button.accessibility_label(label.clone()).on_click(move |_, window, cx| {
        let bundle = Bundle::source(SOURCE.to_owned())
            .with_app_id(Some(APP_ID))
            .with_capabilities_json(Some(CAPABILITIES));
        let view = bundle.map(|bundle| {
            let appearance = if pero_theme::UiAppearance::global(cx).dark {
                Appearance::Dark
            } else {
                Appearance::Light
            };
            cx.new(|cx| {
                let view = AppView::new(
                    AppOptions {
                        app_id: APP_ID.into(),
                        appearance,
                        inline_root: true,
                        ..AppOptions::default()
                    },
                    window,
                    cx,
                );
                view.on_error(|error| eprintln!("Research Workspace: {error}"));
                view.load(ShellApp::Js(bundle));
                view
            })
        });
        let title = label.clone();
        window.open_dialog(cx, move |dialog, window, _| {
            let dialog = dialog
                .title(title.clone())
                .w((window.viewport_size().width - px(72.)).min(px(1280.)))
                .overlay_closable(false);
            match &view {
                Ok(view) => {
                    let closing = view.clone();
                    dialog
                        .child(
                            div()
                                .w_full()
                                .h(window.viewport_size().height - px(160.))
                                .child(view.clone()),
                        )
                        .on_close(move |_, _, cx| closing.read(cx).stop())
                }
                Err(error) => dialog.child(error.clone()),
            }
        });
    })
}
