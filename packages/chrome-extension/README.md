# Pero Browser Use for Chrome

In Native, use **Settings → Browser Use → Prepare extension folder**. From a source checkout, you can also run `node scripts/build/chrome-extension.mjs "$HOME/.pero/chrome-extension"`. In
Chrome, open `chrome://extensions`, enable **Developer mode**, select **Load
unpacked**, and choose `~/.pero/chrome-extension`. Pin **Pero Browser Use** so
you can open it from the toolbar. Upgrade the Workbench and extension together
for Relay protocol 3.

1. Select an ordinary conversation in Pero. In Native, choose **Settings →
   Browser Use → Pair in Chrome**. Chrome closes the temporary pairing tab
   after the connection succeeds.
2. To pair in the sidebar, copy a code from **Settings → Browser Use → More
   actions → Copy Chrome pairing code** in Native or **Workbench → Copy Chrome
   pairing code** in Electron. In Chrome, choose **Pero → Open chat**. Open
   **More → Browser connection** if the connection controls are collapsed,
   paste the code, and select **Pair with Pero**. Codes expire after two
   minutes and can be used once.
3. The paired conversation can list regular HTTP(S) tabs with `browser_use`.
   Select or activate a tab and approve the site in Pero before a conversation
   reads or acts on the page. Chrome attaches its debugger on the first
   approved operation that needs it.
4. Select **Disconnect Chrome** in the sidebar connection section or in Pero
   Settings to end access. Chrome’s debugger Cancel control also ends the
   connection. The webpage tabs stay open.

The site prompt offers one-turn approval, persistent approval, decline for
the current turn, and persistent block. Saved decisions apply to the exact
origin in the current Workbench profile. Open **Chrome site permissions** in
the Workbench menu or Native Browser Use settings to see or clear saved
decisions. To release one tab, use `handoff` with its `chrome:` ID.

With extension 0.3.7 or newer, enable **Browser Developer Mode** in the
Workbench or Native Chrome menu to use `diagnose` on the active paired tab.
Approve each capture in Pero to share console output, runtime errors,
network timing, computed styles and performance metrics with the conversation.
Extension 0.3.8 also exposes `getAXState` under the usual tab and site
permissions. Pass the previous `snapshotId` as `since` to receive AX changes.
Pass `background: true` with an explicit `chrome:` tab ID to read or act on
an inactive tab without selecting it.
Extension 0.3.9 runs requests to different tabs concurrently. Await each
operation before using the same tab again.

With extension 0.3.10 or newer, **Browser Site Tools** in the Electron
Workbench menu or Native Chrome menu enables `listSiteTools` and
`callSiteTool` on an approved Chrome site.
Use its explicit `chrome:` tab ID. Chrome must expose WebMCP on the page.
Pero asks before discovering tools from partner origins and before each
invocation. Reloading the page requires listing its tools again.

Extension 0.3.11 adds `cdpSend` for layout, performance and shallow DOM
queries, and `cdpReadEvents` for top-document console and runtime errors.
Both require Browser Developer Mode and approval in Pero. Reuse the returned
cursor to read newer events within the same document.

Extension 0.3.12 adds `Page.getFrameTree` and `Page.getResourceTree` to
`cdpSend`. Trees include the approved document's same-origin frames and
resources.

Extension 0.3.13 supports `Network.enable`, `Network.disable`, and
`Network.getResponseBody`. Capture live console, exception and same-origin
network events for up to one minute. Read events with `cdpReadEvents` and
the capture cursor, then use the request ID to read a completed text or
JSON response from the same document.

Extension 0.3.14 adds `cdpListTargets` for direct out-of-process iframes.
List exact cross-origin hosts in `fromOrigins` for user review. Pass the
returned `id` and `origin` as `target` to a read-only `cdpSend` command.
Discover the target again after the iframe navigates or reloads.

Extension 0.3.15 adds nested iframe discovery with `depth` up to 4, and
`cdpReadEvents` with a `target` for console and exception replay in that
iframe. Keep its cursor with the same target.

Extension 0.3.16 lets `Network.enable`, `Network.disable`,
`Network.getResponseBody`, and live event reads take an iframe `target`.

Extension 0.3.17 lets `cdpReadEvents` page a detached iframe's buffered events
with its original target and cursor until the capture's original deadline.
Replies include `detached: true`. Collection and response-body access end on
detachment.

Extension 0.3.18 supports `cdpReadEvents` with `Target.attachedToTarget`,
`Target.targetInfoChanged` and `Target.detachedFromTarget`. Take a checkpoint
without `after`, then pass the cursor and the same `fromOrigins` to page
events from approved direct out-of-process iframes.

Extension 0.3.19 lets `cdpSend` and `cdpReadEvents` use a live iframe's event
`targetId` and `origin` as `target: { id: targetId, origin }`. The handle
expires when the document changes, the iframe detaches, or the watch ends.
Keep the capture cursor and request IDs with that target context.

The side panel shares its paired Native conversation’s draft, model selection,
`@` context suggestions and `/` commands. Use the arrow keys to navigate
suggestions and Tab to choose one. Model choices and commands come from the
active agent. **Tab screenshot** attaches a PNG of the active tab to the draft.

Chrome Relay supports observation, locators, waits, same-origin frames,
forms, keyboard, mouse and scroll. Use `tabs`, `open`, `activate` and
`closeTab` to work with multiple tabs. A new web tab is available to the same
paired conversation. Use `click` with `expectPopup: true` to get the ID of a
new web tab opened by the selected page, including tabs opened on another site.
The receipt reports `notObserved` when Chrome reports no new web tab within
five seconds. `navigate`, `back`, `forward` and `reload` stay within
the current page's origin.

`screenshot` returns a viewport PNG, pixel crop or an entire document, and
requires all frames to have the page's origin. `files` and `upload` send frozen conversation
attachments to an observed input. `download` saves an observed same-origin
HTTP(S) or Blob link to conversation Artifacts. Download links are limited
to 10 MiB and must serve the file directly. In a Native Python REPL, use
`cua.emit_image(await cua.browser({"action": "screenshot", "tabId": tab_id}))`
to return the image to the Agent.

The original Relay lifecycle was adapted from Point
`2449d4b98b38a8839ce741fd1039af201e63d6a7`. The Pero extension connects to the
local Workbench over loopback. Pero owns the selected conversation and
the Browser Use receipts.

## Native chat and Collector

Click the pinned **Pero** icon to set a default Project or save the current page.
The only local Project is used automatically until you choose a default.
Shared Projects become the default when you select them. Use **Open chat**
in the same popup to open the paired conversation in the Chrome side panel.

On an HTTP(S) page, link, or text selection, right-click and choose
**收藏到 Pero**. Chrome saves the page or link URL, or the selected text and its
source URL, to the default Project. The toolbar icon shows a checkmark after
Pero confirms the save. An exclamation mark directs you back to the icon if
a default or connection is needed. The last right-click item from that tab
stays in the Chrome session so you can save it after pairing.

Saved items appear under **Materials → Web sources**. Use **Open chat** to
reach Collector when you want to review and edit page text before saving.
The message history, attachments, stop action and approvals use the paired
Native chat. **New chat** and **History** switch the paired conversation
within the sidebar. The old conversation’s temporary browser access ends
with the switch. Open **More → Open in Pero** to review an Agent approval.

You can also use **More → Collector** on an active Chrome web page. Choose page
text or selected text, read and edit the preview, and optionally add a reason and a
question. Choose the conversation to save the reviewed Markdown to Artifacts,
or choose a local or shared Project to make it available in Materials.
If a Project save loses its confirmation, pair the original conversation.
Use **Recover save** from the Pero icon or Collector. It resends the reviewed
source under the same capture ID and Project. **Discard pending save** clears
the draft from the Chrome session while preserving any saved source. Pending
drafts live in Chrome's extension session storage until its browser session
ends. The chat and Collector surfaces
adapt Point’s extension at revision `16e092464404c7a1e6d78a6a9bbed6920c785976`.
In a Native chat, select the `pero-browser-use` skill for the external Chrome
workflow and Python REPL examples.
