---
kind: verification_report
status: completed
date: 2026-12-04
---

# Issue hygiene review — 2026-12-04

Reviewed 251 existing issue records, including 43 nonterminal local trackers,
and reconciled 50 GitHub-linked records across `docs/issues/` and
`docs/fitness/`. The [GitHub inventory](https://github.com/phodal/pero/issues?q=is%3Aissue)
contained 61 issues. Seven were open and 54 were closed.

## Changes

- Synced GitHub closure on six records linked to #58, #77, #161, #180 and #219.
  Added the missing open state to three #143 verification records. The records
  keep their original observations and acceptance scope.
- Resolved the [Wasm paste build incident](2026-11-02-wasm-native-app-clipboard.md)
  after confirming that GitHub Pages built and deployed the release workbench.
- Updated [#223](https://github.com/phodal/pero/issues/223) with the successful
  public v0.1.0 run against its matching control plane and the outstanding
  installed-client upgrade behavior.
- Reconciled the [Desktop E2E tracker](2026-12-02-stale-e2e-open-file-suites.md)
  with the current scripts. `zed-content-parity.mjs` still sends the removed
  shortcut. `wide-content.mjs` opens through an ACP fixture. The reader fitness
  record now identifies its passing result as historical.
- Recorded the passing post-merge Linux push run, scheduled failures and
  outstanding v0.1.3 publication on the
  [Linux CI and release tracker](2026-12-03-linux-and-release-ci-regressions.md).

## Open GitHub issues

| Issue | Remaining scope |
| --- | --- |
| [#60](https://github.com/phodal/pero/issues/60) | Lab-operated Slurm/OpenFOAM and multi-node acceptance. The VM run used four MPI ranks on one host. |
| [#79](https://github.com/phodal/pero/issues/79) | Complete the Paper research lifecycle, including the Desktop evidence, review and handoff journey. |
| [#138](https://github.com/phodal/pero/issues/138) | Deliver Skill/App self-evaluation and controlled evolution. |
| [#143](https://github.com/phodal/pero/issues/143) | Run the real-source, real-provider AutoResearch cases and complete independent human review. |
| [#223](https://github.com/phodal/pero/issues/223) | Verify control-plane upgrade compatibility for installed v0.1.0 clients, including Worker presence and registered workspace and Agent defaults. |
| [#249](https://github.com/phodal/pero/issues/249) | Complete remaining Compute roadmap work, including external HPC, CUDA hardware, adaptive workflows and cross-lab deployment. |
| [#306](https://github.com/phodal/pero/issues/306) | Fix the stale Bash working directory after a worktree transition. The contributor has an invitation to submit a PR. |

The 42 remaining local trackers include the [Native MCP Apps acceptance gap](2026-11-13-mcp-apps-conversation-results.md)
and the [Native slow-conversion incident](2026-11-04-paper-layout-proxy-timeout.md).
GitHub already closed #218 and #124, respectively. The cleanup used existing
test receipts, hosted workflow results and source inspection. Product acceptance
suites were not rerun.
