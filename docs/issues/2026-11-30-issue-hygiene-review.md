---
kind: verification_report
status: completed
date: 2026-11-30
---

# Issue hygiene review — 2026-11-30

The user authorized this sweep. The previous sweep is `last_reviewed_at:
2026-11-19`. Reviewed the frontmatter of all 247 local Markdown records then
present, the recorded disposition of 45 nonterminal active-kind trackers
(title, status, acceptance checkboxes, and closing paragraph), and all 60
GitHub issues (nine open, 51 closed). Forty local records carry
`github_issue`, `github_state`, and `github_url`, covering 36 distinct issue
IDs. Compared those fields with `gh issue list --state all`. Close reason and
close time for #218 and #251–#254 come from `gh issue view`. No URL differed.
No GitHub issue was closed or reopened.

## Corrections

- #251, #252, #253, and #254 are closed completed on GitHub (2026-11-29).
  Each local tracker already had every acceptance item checked and a recorded
  verification section. Updated `github_state` to `closed` and `status` to
  `resolved`. Physical battery validity and hosted rollout stay outside #254.
  Review and the PyBaMM rounds stay recorded on #253 and #254 rather than
  being folded into #252.
- #218 is closed completed on GitHub (2026-11-24). Updated `github_state` to
  `closed`. Local `status` stays `open`: two acceptance items are still
  unchecked, the A–D table records Native GPUI as not run, and the 2026-11-28
  note already kept the record open. A later table also records the Notebook
  Inspector path as met. This sweep does not resolve that difference.

The other 35 linked records already matched GitHub state and URL, including
the lowercase `closed` values normalized on 2026-11-15.

## Remaining GitHub scope

| Issue | Disposition and reason |
| --- | --- |
| #60 | Keep open. The mirror still has five unchecked Slurm/OpenFOAM site checks. Local CPU references do not satisfy them. |
| #79 | Keep open. Local status is `active`; the recorded Desktop journey is still pending. |
| #138 | Keep open. No local frontmatter link, and this sweep found no completed acceptance for it. The issue body was not reread. |
| #143 | Keep open. Local `github_state` already matches. The tracker status remains `open`. |
| #219 | Keep open as architecture/reference material (`kind: analysis`), separate from the #223 execution tracker. |
| #223 | Keep open. Public release acceptance and old-client compatibility are still unchecked. |
| #249 | Keep open. The four closed Compute P1 trackers only name it with `related`. No local record uses it as `github_issue`, and this sweep did not read the epic body. |
| #255 | Keep open. No local tracker in `docs/issues/`. This sweep did not read the epic body. |
| #282 | Keep open. No local tracker. This sweep did not read the issue body. |

Shared GitHub links were reviewed rather than treated as automatic duplicates.
#50 still has three resolved incidents, #168 has one canonical incident plus a
supporting `verification_report`, and #195 has two supporting reports. No
second active tracker was opened or reclassified. Twenty-four GitHub issues
have no local frontmatter link; this sweep did not create trackers for them.

The other nonterminal local trackers still record pending runtime, CI,
release, or platform evidence. `implemented`, `verifying`, and `monitoring`
were left as recorded. A linked GitHub closure alone did not resolve #218 or
the existing Native proxy-timeout record for #124.

This is a metadata and evidence review. Historical Desktop, provider,
benchmark, and scientific acceptance were not rerun.
