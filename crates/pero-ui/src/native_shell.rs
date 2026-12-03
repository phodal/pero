use gpui_kit::{component::WindowExt, prelude::*, *};
use nsh_platform_gpui::{App as ShellApp, AppOptions, AppView, Appearance, Bundle};

const SOURCE: &str = include_str!("../../../clients/native-shell/.nsh/out/bundle.js");
const CAPABILITIES: &str = include_str!("../../../clients/native-shell/.nsh/out/capabilities.json");
const APP_ID: &str = "dev.pero.research-workspace";

pub(crate) fn open(title: String, window: &mut Window, cx: &mut App) {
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
}
