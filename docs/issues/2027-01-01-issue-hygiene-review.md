---
kind: verification_report
status: completed
date: 2027-01-01
---

# Issue hygiene review — 2027-01-01

The user authorized this sweep. The previous sweep is `last_reviewed_at:
2026-12-04`. Reviewed the frontmatter of all 260 local Markdown records then
present, the recorded disposition of 45 nonterminal local trackers, and all 75
GitHub issues (nine open, 66 closed). Fifty-eight local records carry
`github_issue`, covering 44 distinct issue IDs across `docs/issues/`,
`docs/fitness/`, `docs/design-docs/` and `docs/exec-plans/`. Compared those
fields with `gh issue list --state all`. No GitHub issue was closed or
reopened.

## Corrections

- [#328](https://github.com/phodal/pero/issues/328) is closed completed on
  GitHub (2026-12-12). The [resource-column tracker](2026-12-06-resource-column-tab-set.md)
  already recorded the tab-set implementation and the remaining remote Worker
  limit. Updated `github_state` to `closed` and `status` to `resolved`.
- [Scientific method package](../fitness/scientific-method-package.md) still
  said #316 was open. GitHub closed #316 completed on 2026-12-09. The original
  Desktop, Windows and Linux gaps stay recorded.
- Added the missing `github_state` on the [#143 design note](../design-docs/paper-autonomous-research.md)
  and the [#156 execution plan](../exec-plans/2026-11-07-skills-marketplace.md).
- Rechecked the [Desktop E2E tracker](2026-12-02-stale-e2e-open-file-suites.md).
  The ten suites still press the removed Cmd+O shortcut. The tracker stays
  open.
- Recorded the 2027-01-01 scheduled CI full failure and the later passing
  master CI on the [Linux CI tracker](2026-12-03-linux-and-release-ci-regressions.md).
  CI full has not rerun after #383.

The other linked records already matched GitHub state and URL.

## Open GitHub issues

| Issue | Remaining scope |
| --- | --- |
| [#79](https://github.com/phodal/pero/issues/79) | Complete the Paper research lifecycle. The local sandbox-save record is already resolved and is not the umbrella. |
| [#138](https://github.com/phodal/pero/issues/138) | Deliver Skill/App self-evaluation and controlled evolution. No local frontmatter link. |
| [#143](https://github.com/phodal/pero/issues/143) | Run the real-source, real-provider AutoResearch cases and complete independent human review. |
| [#318](https://github.com/phodal/pero/issues/318) | Incremental research-memory extraction, review and recall. No local tracker. |
| [#319](https://github.com/phodal/pero/issues/319) | Bounded adaptive Campaigns with comparable recommendation policies. No local tracker. |
| [#320](https://github.com/phodal/pero/issues/320) | Real single-cell perturbation baseline and independently checkable comparison. No local tracker. |
| [#322](https://github.com/phodal/pero/issues/322) | Ontology object page landed in stage 1. ChangeNotice, saved views and Desktop DESIGN-REVIEW remain. No local tracker. |
| [#380](https://github.com/phodal/pero/issues/380) | MyST unstyled bibliography DOI links missing or doubled. No local tracker. |
| [#381](https://github.com/phodal/pero/issues/381) | Cross-source literature search can merge distinct same-title papers and inherit the other DOI. No local tracker. |

GitHub closed [#315](https://github.com/phodal/pero/issues/315),
[#316](https://github.com/phodal/pero/issues/316) and
[#317](https://github.com/phodal/pero/issues/317) after the previous sweep.
None of those three has a local `github_issue` link. #317's 2026-12-06 comment
still listed ChangeNotice as unfinished; this sweep did not reopen it.

Thirty-one GitHub issues have no local frontmatter link. This sweep did not
create trackers for them.

The remaining nonterminal local trackers still record pending runtime, CI,
release, Native or platform evidence. A linked GitHub closure alone did not
resolve the [Native MCP Apps acceptance gap](2026-11-13-mcp-apps-conversation-results.md)
or the [Native slow-conversion incident](2026-11-04-paper-layout-proxy-timeout.md).
The new [MCP lifecycle layout incident](2027-01-01-mcp-lifecycle-layout-race.md)
stays `verifying` until hosted CI full reruns.

This is a metadata and evidence review. Historical Desktop, provider,
benchmark and scientific acceptance were not rerun.
