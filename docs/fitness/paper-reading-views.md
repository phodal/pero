---
kind: verification_report
date: 2026-11-03
---

# Paper reading views and real TeX preview

Scope: local macOS arm64 development build, changes based on `2ffd9e78`.
The user's choice is a typeset TeX preview with source inspection as a secondary
entry. The reading header now has one row with Read/PDF/TeX/Original toggles.

## Actual paper and compilation

The already approved arXiv `2610.27435v1` source archive was compiled using
Tectonic 0.17.0, including `rsi_harness.tex`, `ailab.cls`, bibliography, logo and
seven figure PDFs. No original PDF was substituted for compilation output.

- Source archive SHA-256:
  `d685f8dca43eab3c91e88a8558ede027c566e9f2ca617384b54984004f61218b`.
- Preview ID:
  `b106006c76a6000183b47f6cff8c527e9612fe1d08e163969f953b49c4f6b223`.
- Result: 38 pages, 7,999,263 bytes. Text inspection found zero unresolved `??`
  references and zero raw `\contribution` macros.
- Visual inspection covered pages 1, 3, 4, 6, 10 and 38: title, authors,
  affiliations, contribution notes, algorithm, formulas, tables and figures.
- Tectonic reports an invalid-UTF-8 warning in its bundled `algorithm.sty`.
  The warning is retained in the preview and source details; the inspected
  algorithm page rendered normally. Compilation is not a byte-identity claim
  against arXiv's published PDF.

The first cold package download attempt timed out. A retry using the retained
package cache completed. The App exposes the running state and diagnostics,
then explicit retry; the normal runner bounds an attempt to 180 seconds.

## UI verification

Native Preview was updated from the current local build and opened the user's
actual paper data. It shows the compiled 38-page preview, one-row header and a
separate source dialog. The main TeX file opens automatically. Escape closes the
dialog, restores focus and leaves the header and preview in place. The existing
Data/Paper workspace tabs and sidebar width were retained.

An isolated loopback browser profile uses a copy of the actual approved source
data and the real Python backend. It verified:

- Read/PDF/TeX/Original switching; Original names the fixed official HTML URL
  associated with the selected Read source.
- Separate PDF/TeX page and zoom state: TeX page 10 and original PDF page 4
  retain their respective state while switching.
- Light desktop and dark 490×840 layouts. At 490px the document width is 490px,
  the toolbar scroll width equals its 360px available width, and all four
  toggles remain visible. Header height is 36px with top offset zero.
- Narrow zoom menu, Fit Page, source dialog stacking and keyboard dismissal.
  The stacked source dialog stays within the viewport with no horizontal
  overflow (456px outer width).

Local screenshots and rendered pages are in the ignored
`test-results/paper-reading-views/` directory, including
`native-tex-final.png`, `native-source-final.png`,
`tex-dark-narrow-final.png` and `source-dark-narrow-final.png`.

## Embedded original

The Original toggle embeds the fixed official source URL in a sandboxed iframe,
with an external-open link above it. Native initially displayed a blank frame:
the App response's default same-origin CSP and native navigation handler both
refused external frames. `permissions.frameOrigins` now declares exact HTTPS
origins at the existing manifest boundary. Paper declares only `https://arxiv.org`.
Both shells derive their frame policy from the private Host descriptor; Native
also accepts SDK IPC only from its own App origin.

After rebuilding/restarting the actual Native shell and Host, the embedded
`https://arxiv.org/html/2610.27435v1` displayed arXiv's header, authors, abstract
and document scroll area. The existing workspace tabs and 242px sidebar were
retained. Screenshot: `native-original-final.png`. The original site's visible
contribution-macro conversion errors are retained; iframe embedding does not
repair the publisher's HTML. Other sites need their own explicit frame origin
declaration and may also refuse embedding; the external-open link stays available.

## Checks and limits

- Pinned Python environment: 251 tests, 250 pass with one existing skip. Use
  `TMPDIR=/private/tmp` on macOS; the PC-Gym tests reject a symlinked temp root.
- Paper TypeScript typecheck, UI bundle, three App-builder tests and changed
  E2E script syntax checks pass.
- TeX main-file selection and compilation outcome tables cover ambiguous
  entries, comment-only declarations and failed/completed jobs.
- App runtime tests: 27 pass, including exact frame-origin declarations. Three
  Desktop transport tests pass under Node 24 with `--experimental-transform-types`,
  including declared/default frame CSP. Root TypeScript and generated contracts
  check pass. Native and Host builds pass and the original iframe was inspected
  in the actual macOS Native app.
- Full Electron E2E, signed release packages and non-macOS compilation were
  not verified in this change. The runner currently requires macOS/Tectonic.

Read remains the existing official-HTML parser. Upstream conversion errors and
partial-parse limitations remain explicit; this change does not establish
HTML↔PDF paragraph alignment or repair arXiv's own HTML conversion. The locally
compiled preview never becomes original-PDF annotation or research evidence.

## Library and saved text layout, 2026-11-04

The macOS development build based on `837a812c` was inspected in a loopback
browser against a copy of the Native library. Six saved library entries show
authors below titles and providers in a separate column. The reading preview
uses actual saved text, with 18px titles and 14px paragraphs. Saved text without
usable headings has no outline. Light, dark, Chinese, English, and 480px layouts
were inspected. Returning from a real text hit retained all 12 results.
Screenshots are under `test-results/paper-library-ui/`.

TypeScript, bundle build, root checks and the three library availability tests
passed. The initial Electron fixture run opened the first PDF result correctly
but showed page 1 instead of page 2 on reopening with the locate response held.
The mounted reader was treating the hidden viewport's old layout as ready.

After the reader began waiting for usable viewport geometry, the full Electron
fixture suite (`npm run test:paper`) passed. A repeated search click jumps to
the target page before the precise anchor arrives. A delayed anchor does not
override a subsequent page change or switch to text, and another explicit
click still reveals the citation. The suite also covered saved research records,
PDF selection and citations across restart. Result and screenshots are under
`test-results/paper-search-reopen-full/`. The run used a fixture PDF and agent.

## Biber recovery and TeX failure panel, 2026-11-22

Verified in the macOS arm64 Native Preview from `9040d9d04` with the local
Paper Agent changes. The selected paper was *Language Models Need Sleep*
(arXiv `2606.03979v2`), with approved source archive
`572c194bed52592cc62eaf3e126f926b050dcd9f98ece5b9ee238127042d779d`.

- Without Biber, the real attempt failed at the bibliography pass. Native
  showed the localized cause, `main.tex`, and source and retry actions in
  the reader. The log expanded into a scrollable region while the header
  stayed visible. The source dialog opened `main.tex` and Escape returned to
  the same failure and expanded log.
- Tectonic 0.17.0 ran the compatible Biber 2.17 in the existing compiler
  sandbox. The Native reader rendered page 1 of the resulting 26-page PDF.
  Text extraction confirmed the References section, and the stored preview
  has a SyncTeX digest. Font glyph and typesetting warnings remain in the
  compiler output.
- The Python suite reported 369 passes and 18 skips. All 34 Paper Agent JS
  tests, TypeScript typechecking, and the App bundle build passed.
  This pass inspected the Native light layout. Dark and narrow windows,
  Electron, and signed release packaging were outside the verification.

## Keep a question open when resizing

Resizing the paper window is layout input, not a signal that Host Chat
closed. A wider window keeps the current unsent question and the reader's
question mode. The Host's close event restores the reading actions. Escape
inside the reader remains available to leave question mode.

The production App browser regression expands from 390px to 1000px while
asking about the open paper. The Electron PDF journey checks the real Host
draft and pixel-hit close control while resizing the window from 1000px to
1440px, then separately verifies that opening and closing Ask preserves the
PDF and selected text. These checks use fixtures, not a live research model.

## Return from a PDF citation

An evidence jump within the currently open PDF keeps one return point for
the current reading visit. A single action goes back to the previous page and
position, hands focus back to the reader, and consumes the return point. It
keeps the current Fit page or fixed zoom choice; the return point is not a
bookmark or restart setting. Cross-document opens do not offer this action.

The Electron matrix flow exercises page 1 → evidence on another page →
resize → return, both fitted and at a fixed zoom with page 1 already scrolled.
It verifies the page, the exact vertical offset in the fixed-zoom case, and
reader focus after return. The PDF and Agent are fixture inputs.
