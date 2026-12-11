//! Opt-in, visible AppKit/GPUI composition acceptance. Only opens a loopback fixture.
use gpui_kit::{prelude::*, *};
use objc2::{
    class, msg_send,
    runtime::{AnyObject, Bool},
};
use objc2_foundation::{NSPoint, NSString};
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};
use wry::WebViewExtMacOS as _;

struct Probe {
    web: Entity<gpui_webview::WebView>,
    overlay: bool,
    clip: bool,
    menu_clicks: u8,
    menu_focus: FocusHandle,
    loaded: Rc<Cell<bool>>,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0xf4f4f4))
            .child(
                div()
                    .relative()
                    .w(px(if self.clip { 300. } else { 500. }))
                    .h(px(220.))
                    .overflow_hidden()
                    .child(
                        div()
                            .w(px(500.))
                            .h_full()
                            .flex_none()
                            .child(self.web.clone()),
                    ),
            )
            .when(self.overlay, |el| {
                el.child(
                    div()
                        .id("composition-probe-menu")
                        .absolute()
                        .top(px(75.))
                        .left(px(100.))
                        .w(px(160.))
                        .h(px(54.))
                        .bg(rgb(0x163083))
                        .text_color(rgb(0xffffff))
                        .track_focus(&self.menu_focus)
                        .occlude()
                        .child("GPUI menu")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.menu_clicks += 1;
                            this.overlay = false;
                            this.web.update(cx, |view, cx| view.focus_page(window, cx));
                            cx.notify();
                        })),
                )
            })
    }
}

// Queue an app-local NSEvent for this test window. Delivering it after the current
// frame avoids a nested borrow of the GPUI window and exercises native routing.
fn click(webview: &wry::WebView, x: f64, top: f64) {
    let view = webview.webview();
    let window = view.window().expect("probe WKWebView has a window");
    let point = NSPoint::new(x, window.contentView().unwrap().frame().size.height - top);
    unsafe {
        let window_number: isize = msg_send![&*window, windowNumber];
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        for event_type in [1usize, 2] {
            // NSEventTypeLeftMouseDown, LeftMouseUp
            let event: *mut AnyObject = msg_send![class!(NSEvent),
                mouseEventWithType: event_type,
                location: point,
                modifierFlags: 0usize,
                timestamp: 0.0f64,
                windowNumber: window_number,
                context: std::ptr::null::<AnyObject>(),
                eventNumber: 0isize,
                clickCount: 1isize,
                pressure: 1.0f32
            ];
            let _: () = msg_send![app, postEvent: event, atStart: Bool::NO];
        }
    }
}

fn type_x(webview: &wry::WebView) {
    let native = webview.webview().window().expect("probe window");
    let characters = NSString::from_str("x");
    unsafe {
        let window_number: isize = msg_send![&*native, windowNumber];
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        for event_type in [10usize, 11] {
            // NSEventTypeKeyDown, KeyUp
            let event: *mut AnyObject = msg_send![class!(NSEvent),
                keyEventWithType: event_type,
                location: NSPoint::new(0., 0.),
                modifierFlags: 0usize,
                timestamp: 0.0f64,
                windowNumber: window_number,
                context: std::ptr::null::<AnyObject>(),
                characters: &*characters,
                charactersIgnoringModifiers: &*characters,
                isARepeat: Bool::NO,
                keyCode: 7u16
            ];
            let _: () = msg_send![app, postEvent: event, atStart: Bool::NO];
        }
    }
}

fn page_focus(web: &wry::WebView) -> bool {
    use objc2_app_kit::NSView;
    let view = web.webview();
    view.window()
        .and_then(|window| window.firstResponder())
        .and_then(|responder| responder.downcast::<NSView>().ok())
        .is_some_and(|responder| responder.isDescendantOf(&view))
}

async fn observe<T>(
    cx: &mut AsyncWindowContext,
    root: &WeakEntity<Probe>,
    mut read: impl FnMut(&mut Probe, &mut Window, &mut Context<Probe>) -> Option<T>,
) -> anyhow::Result<T> {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(value) = root.update_in(cx, &mut read)? {
            return Ok(value);
        }
        anyhow::ensure!(
            std::time::Instant::now() < deadline,
            "Timed out waiting for composition observation"
        );
        cx.background_executor()
            .timer(Duration::from_millis(25))
            .await;
    }
}

async fn exercise(
    cx: &mut AsyncWindowContext,
    root: &WeakEntity<Probe>,
) -> anyhow::Result<serde_json::Value> {
    let geometry = |probe: &mut Probe, _: &mut Window, cx: &mut Context<Probe>| {
        let view = probe.web.read(cx).raw().webview();
        let child = view.frame().size.width;
        // The live WKWebView is retained while reading its GPUI-owned parent.
        let container = unsafe { view.superview() }?.frame().size.width;
        (!view.isHiddenOrHasHiddenAncestor() && (child - 500.).abs() < 1.0)
            .then_some((child, container))
    };
    let (full_width, _) = observe(cx, root, geometry).await?;
    root.update_in(cx, |probe, _, cx| {
        probe.clip = true;
        cx.notify();
    })?;
    let (child, clip) = observe(cx, root, |probe, window, cx| {
        geometry(probe, window, cx).filter(|(_, clip)| (*clip - 300.).abs() < 1.0)
    })
    .await?;
    anyhow::ensure!(
        (child - full_width).abs() < 1.0,
        "Clipping resized the document"
    );
    root.update_in(cx, |probe, window, cx| {
        probe.web.update(cx, |web, cx| web.focus_page(window, cx));
    })?;
    observe(cx, root, |probe, window, cx| {
        (window.is_window_active() && page_focus(probe.web.read(cx).raw())).then_some(())
    })
    .await?;
    observe(cx, root, |probe, _, _| probe.loaded.get().then_some(())).await?;
    // The page itself is a positive mouse control. Points in the menu and
    // beyond the content mask must not increment this same counter.
    async fn page_state(
        cx: &mut AsyncWindowContext,
        root: &WeakEntity<Probe>,
    ) -> anyhow::Result<serde_json::Value> {
        let (tx, rx) = async_channel::bounded(1);
        root.update_in(cx, |probe, _, cx| probe.web.read(cx).raw().evaluate_script_with_callback(
            "({clicks:window.clicks, width:innerWidth, text:document.querySelector('input')?.value})",
            move |value| { let _ = tx.try_send(value); },
        ))??;
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        loop {
            if let Ok(value) = rx.try_recv() {
                return Ok(serde_json::from_str(&value)?);
            }
            anyhow::ensure!(
                std::time::Instant::now() < deadline,
                "No WebKit DOM receipt"
            );
            cx.background_executor()
                .timer(Duration::from_millis(25))
                .await;
        }
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        if page_state(cx, root).await?["clicks"] == 0 {
            break;
        }
        anyhow::ensure!(std::time::Instant::now() < deadline, "Fixture did not load");
        cx.background_executor()
            .timer(Duration::from_millis(25))
            .await;
    }
    root.update_in(cx, |probe, _, cx| click(probe.web.read(cx).raw(), 48., 20.))?;
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        if page_state(cx, root).await?["clicks"] == 1 {
            break;
        }
        anyhow::ensure!(
            std::time::Instant::now() < deadline,
            "Visible page did not get the control click"
        );
        cx.background_executor()
            .timer(Duration::from_millis(25))
            .await;
    }
    async fn expect_text(
        cx: &mut AsyncWindowContext,
        root: &WeakEntity<Probe>,
        expected: &str,
    ) -> anyhow::Result<serde_json::Value> {
        root.update_in(cx, |probe, _, cx| type_x(probe.web.read(cx).raw()))?;
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            let page = page_state(cx, root).await?;
            if page["text"] == expected {
                return Ok(page);
            }
            anyhow::ensure!(
                std::time::Instant::now() < deadline,
                "Keystroke missed the original WebKit input: {page}"
            );
            cx.background_executor()
                .timer(Duration::from_millis(25))
                .await;
        }
    }
    expect_text(cx, root, "x").await?;
    root.update_in(cx, |probe, window, cx| {
        click(probe.web.read(cx).raw(), 360., 95.);
        probe.overlay = true;
        probe.menu_focus.focus(window, cx);
        cx.notify();
    })?;
    observe(cx, root, |probe, window, cx| {
        (probe.menu_focus.is_focused(window)
            && !page_focus(probe.web.read(cx).raw())
            && geometry(probe, window, cx).is_some())
        .then_some(())
    })
    .await?;
    root.update_in(cx, |probe, _, cx| {
        click(probe.web.read(cx).raw(), 120., 95.)
    })?;
    observe(cx, root, |probe, _, cx| {
        (probe.menu_clicks == 1 && page_focus(probe.web.read(cx).raw())).then_some(())
    })
    .await?;
    let page = expect_text(cx, root, "xx").await?;
    anyhow::ensure!(
        page["clicks"] == 1,
        "Clipped or covered page saw an extra click: {page}"
    );
    anyhow::ensure!(
        page["width"] == 500,
        "WebKit viewport or text changed: {page}"
    );
    Ok(
        serde_json::json!({"passed":true,"child_width":child,"clip_width":clip,"page":page,"menu_clicks":1,"focus_returned":true}),
    )
}

pub(crate) fn run() -> anyhow::Result<()> {
    let url = std::env::args()
        .nth(2)
        .ok_or_else(|| anyhow::anyhow!("Missing fixture URL"))?;
    let uri = reqwest::Url::parse(&url)?;
    anyhow::ensure!(
        uri.scheme() == "http" && uri.host_str() == Some("127.0.0.1"),
        "Expected a loopback fixture"
    );
    let receipt = PathBuf::from(
        std::env::args()
            .nth(3)
            .ok_or_else(|| anyhow::anyhow!("Missing receipt path"))?,
    );
    let passed = Rc::new(Cell::new(false));
    let outcome = passed.clone();
    crate::native::native_application().run(move |cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(600.), px(300.)),
                cx,
            ))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx: &mut Context<Probe>| {
                let loaded = Rc::new(Cell::new(false));
                let loaded_handler = loaded.clone();
                let web = gpui_webview::WebView::build(
                    wry::WebViewBuilder::new()
                        .with_url(&url)
                        .with_on_page_load_handler(move |event, _| {
                            if matches!(event, wry::PageLoadEvent::Finished) {
                                loaded_handler.set(true);
                            }
                        }),
                    window,
                    cx,
                )
                .expect("probe Wry view");
                let web = cx.new(|_| web);
                cx.spawn_in(window, async move |root, cx| {
                    let result = exercise(cx, &root).await;
                    outcome.set(result.is_ok());
                    let value = result.unwrap_or_else(
                        |error| serde_json::json!({"passed":false,"error":format!("{error:#}")}),
                    );
                    std::fs::write(receipt, serde_json::to_vec_pretty(&value).unwrap())
                        .expect("write receipt");
                    let _ = cx.update(|_, cx| cx.quit());
                })
                .detach();
                Probe {
                    web,
                    overlay: false,
                    clip: false,
                    menu_clicks: 0,
                    menu_focus: cx.focus_handle(),
                    loaded,
                }
            })
        })
        .expect("open composition probe window");
        cx.activate(true);
    });
    anyhow::ensure!(passed.get(), "Native WebView composition acceptance failed");
    Ok(())
}
