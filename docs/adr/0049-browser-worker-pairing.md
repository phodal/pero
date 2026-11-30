# 0049: Browser pairing of a Worker

Date: 2026-11-30

Status: accepted for #282. Leave issues 219 and 223 open; reference them only with Refs. Task and Run lifecycle stay the control plane from #223. Persistent sessions, remote relay, and installer publication are not part of this decision.

## Decision

A signed-in browser client issues a short-lived pairing for projects it already has. The machine confirms that code by enrolling through the existing Desktop device enrollment. The pairing is not a Worker, not an operator credential, and not a second device identity.

`POST /api/client/v1/worker-pairings` stores only a hash of the code, the client, the selected projects, and an expiry ten minutes later. The browser receives the code once. `POST /api/pair/v1/workers` is the machine confirmation. It requires `confirmed: true` and the same enrollment fields Desktop sends: `device_id`, `request_id`, `name`, `projects`, `capabilities`, and `enrollment_secret`. The route rejects an `Authorization` header and an `operator_token`. Unconfirmed, expired, and cross-project requests are rejected before a Worker is written.

Confirmation calls the existing enrollment transition with the pairing's client as owner. The same owner and `device_id` remain one Worker, including a machine already enrolled by Desktop. The Worker then appears in the existing client machine list and can be selected by the existing dispatch receipt. A lost confirmation of the same request returns the same Worker and credential. A different request for a consumed code conflicts.

`pero-worker pair` is the machine-side confirmation. It keeps one local device file and does not read or send `PERO_OPERATOR_TOKEN`.

## Residual

The protocol harness issues the code and reads the existing machine list. It does not confirm a pairing in the browser. Safari on a physical iPad and a packaged installer are not part of this decision.
