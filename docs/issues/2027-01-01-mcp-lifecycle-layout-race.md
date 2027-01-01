---
kind: incident
status: verifying
date: 2027-01-01
---

# MCP lifecycle acceptance failed on a zero-width Tool rules field

On `master@a7705a4`, scheduled [CI full](https://github.com/phodal/pero/actions/runs/53066154802)
failed only in [Desktop acceptance (mcp-lifecycle)](https://github.com/phodal/pero/actions/runs/53066154802/job/164327744350).
Linux, Windows and macOS Desktop builds succeeded. The same suite passed on the
previous day's scheduled run.

The lifecycle script clicked **Ask each time**, then filled Tool rules. `reveal`
read the field bounds once and threw `MCP control is not laid out` because the
textarea width was still 0. The failure screenshot already shows the Tool rules
box. Button clicks in the same script wait until the control has a width; field
fills did not.

The script now waits until the field reports a width before scrolling or
clicking it. A local headed lifecycle run on this branch reached **fill field
4**, saved the policy draft, and finished the remaining lifecycle captures. The
same local run later failed `fixture.requests() === 0` after a `HEAD /` hit the
loopback fixture; that request is outside the MCP `/mcp` path and did not appear
in the hosted failure. Hosted CI full remains the gate for this suite.
