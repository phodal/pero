---
kind: issue
status: closed
date: 2026-12-04
github_issue: 311
github_state: closed
github_url: https://github.com/phodal/pero/issues/311
related: https://github.com/phodal/pero/issues/249
---

# Compute P2 — validate authorized execution across two labs

## Disposition on 2026-12-04

Closed as not planned because two independently operated and authorized lab Workers are unavailable for live acceptance. The existing local PostgreSQL admission, quota and data-locality evidence remains in the [first-delivery verification](https://github.com/phodal/pero/blob/master/docs/fitness/compute-249.md).

## Goal

Validate a shared Project across two independently operated lab sites using the existing control plane and enrolled Workers. The first Compute delivery exercised project-scoped admission, quotas and locality with local PostgreSQL and multiple Workers.

## Acceptance

- [ ] Enroll a Worker at each authorized site. Submit a fixed public method from a shared Project and demonstrate that each site can execute an allowed Run under its own resource policy.
- [ ] Route a site-bound dataset version to its authorized Worker and workspace. Verify that the other site and a separate Project cannot obtain its content or Run evidence. Transfer only the permitted artifacts.
- [ ] Exercise a Project quota under concurrent demand and retain the admission or refusal receipts. Confirm that an unreconciled Run still occupies its quota slot.
- [ ] Record the site and Worker identities, policy, exact Run, audit receipts, data location and independently checked result for both sites. Capture one interruption and reconcile the original execution.

[Compute first delivery #249](https://github.com/phodal/pero/issues/249) · [Integrated Compute verification](https://github.com/phodal/pero/blob/master/docs/fitness/compute-249.md)
