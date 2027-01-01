---
kind: incident
status: verifying
date: 2027-01-01
---

# Linux CI failed after the Python license gate and a dead Fisher PDF host

On `master@31431fe`, push [CI](https://github.com/phodal/pero/actions/runs/53122217316)
failed in the Linux core job. The same two steps had already failed on
[PR #385](https://github.com/phodal/pero/pull/385). The preceding docs-only
master CI skipped Fisher and did not include the new license step.

`scripts/ci/core-ci.test.mjs` reported `core_types hid undefined`. The license
step added by #385 ran a command and declared an `if`, but no `id`. The core
independence check treats every `run` step as a named check, so a missing id
made a peer result `undefined`. The step now has `id: python_packages`. The
same test also asserts that every core check has an id.

The Fisher step never reached its assertions. It downloads the pinned public
scan from `lgross.utk.edu` and checks SHA-256
`d3a49aaa4f2d283931544f58cb12b1174f537642b83def7ae9119a1d8717b740`.
The host currently completes TLS and then closes with an empty reply. Five
retries from December 23 do not help a host that returns no body. The user
asked to delete the Fisher tests. Linux core CI, the manual `paper-fisher`
acceptance suite, the Paper Fisher unit tests, the Fisher browser/desktop
runners, and the Fisher quality/model scripts are removed. The Paper Fisher
product path and Notebook receipt import fixtures remain.
