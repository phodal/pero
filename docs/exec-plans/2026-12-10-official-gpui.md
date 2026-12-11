# Move the Workbench to official GPUI

This branch uses [Zed GPUI a55e0b3](https://github.com/zed-industries/gpui/commit/a55e0b3cd20187632ed5da6f0bcc558eb2245e45)
for the Native Workbench and the Workbench, Chat, and Reader Wasm entry points.
GPUI Kit 0.11.0 remains the component, editor, and WebView layer. Avoid replacing
component APIs and the rendering engine in the same change. The independent
Native Shell iPad/mobile target is not part of this migration.

## Source and compatibility

- The shared Cargo wrapper fetches the exact public engine commit and patches
  only generated copies. Browser and Native use the same core API. The committed
  lock preserves unrelated resolutions where possible.
- The existing Kit source-search, editor event, HTML flow, menu sizing, diff
  viewport, and WebView hide patches still apply. The browser IME/InputContext
  patch is carried to the identical relocated Web platform module. Keep the
  input bridge until real IME and editor acceptance replaces it.
- Official GPUI opens windows asynchronously. The temporary adapter exposes the
  existing synchronous implementation instead of polling the foreground
  executor; a later change should port callers to the official async API.
- Removing the Fast engine also removes Fast-specific native WebView
  composition. The current branch uses Wry's standard child-view path; retain
  the existing covered/inactive checks and validate actual clip/overlay order
  before merging. Official upstream `NativeView` composition is currently
  macOS-only. Do not infer Linux or Windows behavior from macOS.

## Verification gates

Run these from the repository root with the pinned GPUI Kit checkout configured:

- Dependency trees with `node scripts/cargo.mjs +nightly-2026-10-28 tree --locked -p pero-ui -e normal,build --features native`
  and the analogous Web tree with `--target wasm32-unknown-unknown` instead of
  `--features native`. The active renderer must be official `gpui`, not the
  registry `gpui-pre` or `gpui-fast` engine; some Kit utility crates still use
  the `gpui-pre` prefix.
- `npm run build:wasm && npm run build:web && npm run build:desktop`, then the
  Electron IME regression and source editor read/write/selection.
- `node scripts/cargo.mjs +nightly-2026-10-28 build --locked -p pero-ui --features native-probe --bin pero-native`,
  then `node tests/e2e/native-webview.mjs`. This opt-in probe covers actual
  WKWebView lifecycle/authority, not visual stacking.
- Before the default branch switches, validate visible native layering,
  keyboard focus and actual OS IME, and build/run on Windows and Linux.

### Mac Studio candidate result (Dec 10)

- Locked Native and Wasm dependency trees use the official engine. The Native
  probe built and passed using macOS WKWebView, including retention, focus on
  inactive/covered surfaces, and final teardown.
- All four Wasm artifacts built, were processed by wasm-bindgen, and the Web
  and Electron builds completed. The real Electron/Chromium IME regression
  passed, including boundary keys, successive Pinyin commits, editing,
  shortcuts, and composition confirmation/cancellation. This is not physical
  keyboard/OS IME acceptance.

### Follow-up: macOS WebView composition after #340

The macOS Kit adapter attaches the **same** Wry-owned WKWebView to official
GPUI NativeView after Wry configures its delegates, navigation and IPC. GPUI alone
owns the attached view's layout, ordering and focus. Hidden or parked panels
stop painting the view instead of resizing or destroying the page. This
changes the renderer edge for Native App surfaces, web documents and Run
Desktop; it does not change their origins, bridge authority or retention.

Build the opt-in binary using the command above, then run
`node tests/e2e/native-webview-composition.mjs` on an active macOS desktop.
This is a visible Wry/GPUI integration fixture with a loopback server, not a
screenshot-only assertion. On the Mac Studio, the AppKit child retained its
500-point frame and the WebKit viewport stayed 500 CSS pixels inside a
300-point clip. The live page received the control click, never saw the
out-of-bounds or menu click, and accepted another keystroke in the original
input after the menu closed. The hidden Workbench lifecycle probe remains
separate; the visible fixture does not connect to a remote Worker or exercise
a physical IME.

The official NativeView API is macOS-only at this pin. Linux X11/XWayland
still lacks the previous layered WebView composition and Windows behavior
is unchanged by this adapter; neither is considered GUI-verified here.
