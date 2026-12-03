# Host integration

## Mount and build

A Web App or standalone preview mounts the page's default export under
`CanvasHost`. Resolve the SDK through the existing App build or the local Pero
checkout. The host and SDK share one React instance. Load the stylesheet once.

For a standalone preview, place the following `preview.tsx` alongside the
`shipping.canvas.tsx` from [authoring](authoring.md), in a directory whose
dependency resolution reaches the Pero checkout.

```tsx
import { createRoot } from "react-dom/client";
import { CanvasHost, createCanvasTheme } from "@pero/app-sdk/pages";
import "@pero/app-sdk/tokens.css";
import "@pero/app-sdk/pages.css";
import Prototype from "./shipping.canvas";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <CanvasHost canvasId="shipping-preview" theme={createCanvasTheme({ kind: "light" })}>
      <Prototype />
    </CanvasHost>,
  );
}
```

From the checkout, use the installed esbuild to run
`node_modules/.bin/esbuild path/to/preview.tsx --bundle --jsx=automatic --outfile=path/to/preview.js`.
Load the emitted `preview.js` and `preview.css` in an HTML page with
`<div id="root"></div>`. For a managed Pero App compile the component into its
existing Web panel. Use the App appearance when constructing the canvas theme.
The public entry above exports the host types as well as the page components.

## Host capabilities

| Needed for the page | Existing host port |
| --- | --- |
| State across reloads | Pass `storage` and choose a stable `canvasId` for the page instance and revision. `useCanvasState` uses that storage when configured. |
| Media | Resolve `asset:` references through `pageAssets`. URL records can include dimensions and a preview to reserve space before loading. |
| Live data | Supply snapshots through `pageSources`. The page reads them with `useSource`, shows timing through `SourceStamp`, and makes user-initiated requests with `refreshSources`. Retain the previous value during refresh and show failure locally. |
| Navigation and draft replies | Wire `onAction` or `onReplyDraft` only where the host supports the corresponding operation. In a managed App, draft replies can call the existing `useAppChat().compose()` interface. The host owns permission and execution. |
| Position in an isolated iframe | Provide `externalViewport` when the host owns the scroll surface. Pass the visible rectangle in iframe coordinates and scope scrolling to that surface. |

Keep saved report versions tied to their existing record or artifact IDs.
State whether verification used a fixture, a frozen snapshot, or the real App.
The Pages SDK supplies rendering and host ports. A `.canvas.tsx` source file
requires an App build or a preview bundle to open.
