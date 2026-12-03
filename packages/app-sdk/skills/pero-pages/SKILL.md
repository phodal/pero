---
name: pero-pages
description: Build and verify interactive reports, evidence reviews, comparisons, and workflow prototypes as .canvas.tsx pages using the Pero Pages SDK.
---

# Pero Pages

Use Pages when the reader needs to filter evidence, compare results, or try a
workflow in a standalone or App-hosted page. Follow the user's requested
delivery format. In Pero, the App or preview host mounts the page and supplies
any data and actions it can support.

## Author the page

1. Identify the reader's decision or next action. For a report, establish the
   metric, definition, source, revision, and date range. For a prototype, capture
   the actor, rules, branches, and expected feedback.
2. Write a descriptive `.canvas.tsx` file. Use named imports from
   `@pero/app-sdk/pages` and default-export the page component. Use the SDK's
   exported types to confirm props. In the Pero repository the public entry is
   `packages/app-sdk/src/pages/index.ts`.
3. Start with one `Page`, then group findings and interactions into `Section`
   elements. Use `width="wide"` for a wide comparison, and give charts and tables
   explicit units. Keep the main finding and any incomplete verification visible.
4. Use explicit sample data for prototypes and reviewed, versioned inputs for
   reports. Keep filters and form edits local to the page. Request persistent
   state, live data, media, and actions only through the target's existing host
   adapters.

Read the [component reference](references/components.md) to choose components,
[authoring and verification](references/authoring.md) for runnable examples,
and [host integration](references/host-integration.md) to build or mount the page.
Pero Chat supplies those references with the built-in skill when selected.

## Verify and deliver

- Type-check the page and open the built preview. Test meaningful branches and
  missing data, keyboard access, narrow layout, and the target themes.
- For report data, check the displayed revision, status, units, and original
  evidence links. Keep pending and failed verification visible and distinguish
  samples from source-backed results.
- Link the actual page source or working preview and report which fixtures,
  host snapshots, and integrated actions were exercised. Creating a source file
  alone leaves it ready for a consuming Web App or standalone preview to mount.
