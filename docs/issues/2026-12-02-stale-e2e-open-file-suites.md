---
kind: issue
status: open
date: 2026-12-02
---

# Desktop e2e suites still open documents with the removed Cmd+O shortcut

## What happens

Ten Playwright suites in `tests/e2e/` open a document by clicking the workbench
and pressing `Meta+o`/`Control+o`, with the Electron dialog stubbed:

- `reader-navigation.mjs`, `file-documents.mjs`,
  `save-as.mjs`, `recent-content.mjs`, `legacy-file-draft.mjs`,
  `workspace-close.mjs`, `workspace-window-close.mjs`,
  `workspace-recovery.mjs`, `workspace-file-references.mjs`,
  `zed-content-parity.mjs`.

`wide-content.mjs` opens its content through the ACP fixture and the tool-result
view. Its entry point is outside this incident.

That key binding no longer exists. `4455054d6 refactor(workspace): remove
general file editing entry points` (2026-10-30) deleted
`KeyBinding::new("cmd-o", OpenDocument, None)` and `cmd-shift-s`; `CommandId`
has no `OpenDocument` and nothing sends the `document_choose` event. The click
is accepted, no dialog opens, `documents` stays empty, and each suite fails at
its first reader assertion.

Reproduced on `ffd17cbe7`:

```
node tests/e2e/reader-navigation.mjs
# Expected: true / Received: undefined  (reader().markdown)
```

The [content reader verification record](../fitness/content-reader.md#actual-markdownsearch-navigation)
keeps the earlier passing receipt and points here for the current failure.

## Why it went unnoticed

No `.github/workflows/*` job runs these files, and the suites whose receipts are
linked from `docs/fitness/` are driven manually. The `plan-step-marker.mjs`
suite met the same breakage and now opens plans through the Host command that
citations issue:

```js
window.pero.sessionCommand({ method: 'documents', action: 'open', request_id: 'plan-fixture', path })
```

## What to fix

1. Replace the picker + `Meta+o` step in the ten suites with that Host command
   (or with `sessionCommand({ action: 'choose_document' })` where the test is
   specifically about the menu picker).
2. Re-run each suite and update the receipts and the `docs/fitness/` claims
   that reference them.
3. Decide whether these suites enter a workflow so the next removal of an entry
   point fails CI instead of silently invalidating a dozen receipts.

## Recheck on 2027-01-01

The ten suites still stub the picker and press `Meta+o`/`Control+o`.
`crates/pero-ui` still has no `cmd-o` file-open binding. This tracker stays
open. The suites were not rerun in this review.
