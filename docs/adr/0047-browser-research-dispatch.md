# 0047: Browser dispatch of a research Run

Date: 2026-11-29

Status: accepted for the dispatch gap in P0.7 of #256. Leave issues 256 and 223 open; reference them only with Refs. The Run lifecycle stays the control plane from #223. Browser pairing of a Worker is a separate issue and is not part of this decision.

## Decision

The browser client dispatches one research Run by calling `POST /api/client/v1/projects/{project}/runs/dispatch` on the persistent control plane. That route admits the named machine, then calls the existing task creation and dispatch receipts. It does not add a Task or Run state machine, and it does not enroll a device.

One browser request id becomes two existing receipt keys, because one stored key cannot name both create and dispatch. The same id and the same input return the same Run. A different prompt or a different machine with that id conflicts. Closing the browser is an observation with `consumerClosed`. It does not cancel the Run. Cancel stays the existing observation.

Admission requires an enrolled device, an enabled device, and a free execution slot. The project, workspace, and Agent tuple is the existing placement predicate shared with ordinary dispatch and claim. A recent contact is not an execution grant. No named enrolled machine, a disabled or incompatible machine, and a busy machine fail before a new Run is inserted. The in-memory protocol harness does not mount this route.

## Residual

Safari on a physical iPad and Android Chrome or WebView are not part of this decision. A Worker still has to be enrolled before this route can select it. Browser pairing is that enrollment's short-lived grant, confirmed on the machine through the same device identity ([ADR 0049](0049-browser-worker-pairing.md)).
