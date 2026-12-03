# Pero

## Architecture rules

Keep the implementation simple and the scope explicit:

- Before adding complexity for a speculative, highly unlikely concurrency or
  security edge case, explain to the user exactly what could go wrong, how
  likely it is, and how much additional code it would require. Add it only
  after the user agrees. Do not silently expand the scope to make things
  "theoretically more robust".
- Validate external data once at the entry point, then pass typed values
  inward. Do not repeat the same validation at every layer.
- Keep one-off logic inline at its call site. Extract a function only when
  the logic will be reused or encapsulates substantial complexity.
- Avoid try/catch when it is unnecessary. If one function can handle the
  logic, keep it in one function instead of splitting it up.

Name the concept before you write the code. Each domain rule lives in exactly
one place, and that place is a domain type and its functions, not a handler,
an adapter or a test helper.

- **Model first.** Give each domain concept a named type that carries its
  invariants: a Go struct with methods, or a frozen Python dataclass in the
  domain package that owns the concept. Inside a domain package, do not pass
  `map[string]any`, raw JSON or loose strings between functions. The same
  check in two callers means a type is missing.
- **Functional core, imperative shell.** Domain logic is a function of values:
  `(state, input) -> (next state, effects) | error`. It reads no clock,
  environment, file, network or process; the caller passes time and IDs in.
  The shell (the Go control plane in `server`, the Rust host and worker,
  `agent/harness/go`, and providers) does I/O, calls the core, and carries out the
  effects the core returned. One fold owns the transition.
- **One owner per transition.** A state machine has one definition, and
  everything else calls it. A handler does not repeat a core check "for
  safety". It maps the core's error to a status code.
- **Dependencies point inward.** The shell imports the core; the core never
  imports the shell, a transport or generated types. This repository has no
  import-boundary table. Do not add a source walker to create one. Put a new
  boundary in the domain package that owns the concept.
- **Seams, not layers.** Add an interface only where a second implementation
  is real (provider, harness, store, sandbox runner). The consumer declares it,
  and it holds only the methods the consumer calls. Do not add a single-use
  interface, a wrapper that only renames or forwards, a
  `manager`/`service`/`helper`/`util` package that owns no concept, or an
  in-process DTO copy of a domain type. Convert at a boundary once, in one
  place.
- **Replaceable means deletable.** If you delete an implementation, only its
  composition root (`server/cmd`, `agent/harness/go/cmd`, or the Rust host and worker
  binaries) should break. If a domain package breaks, the seam is in the wrong
  place.
- **A code file stays within 1000 lines, tests included.** A longer file holds a
  concept that has not been named yet. Split it by concept, not at a line
  number.

## Tests

Test the concept, not the call graph. A test must change only when behavior changes.

- Most tests drive the functional core with values: from a state and an input,
  assert the next state, the effects or the error. They need no mocks, clock
  or sockets. Keep one table per concept, in that concept's `_test.go`. A bug
  fix adds a row to that table, not a new `TestIssueNNN`.
- Shell tests are few. Each one proves wiring end to end over loopback or a
  temp data home. They do not re-prove core rules.
- This repository has no import-boundary table. Do not write a source walker
  to invent one.
- Fake only at a seam. Share one fake per seam; do not write one per test file.
- Do not test getters, constructors, field copying, generated code, or the
  order of calls to a mock. Do not add a case another layer already pins. A
  test that breaks under a refactor that keeps behavior is testing the
  implementation. Rewrite it or delete it.

Wait on a signal or a condition you can observe: a bounded poll of an external
process's readiness line or file effect is a wait; a timed pause hoping your
own goroutines have arrived is a race. Do not sleep to make two timestamps
differ; set them. One
clock, injected or frozen at the module's own binding. Do not assert an order
you did not define. No literal port for a real listener (bind `0`). No network
beyond loopback unless the test is an explicit opt-in, such as
`DEEPSEEK_REAL_API=1`.

- Go control plane: `go -C server test -race ./...`. PostgreSQL cases need
  `PERO_TEST_DATABASE_URL`.
- Go agent harness: `go -C agent/harness/go test -race ./...`.
  There is no `go.work`. Test these modules separately. Root Bazel reads
  `server/go.mod` and ignores `agent/harness/go`; from `agent/harness/go`, run
  `bazel test //...`.

## UI

Read [DESIGN.md](DESIGN.md) for product principles and design sources, then use
the [component library](packages/pero-design/README.md) for component contracts.
Aim for a professional, light and welcoming interface with a clear tonal
hierarchy. Use color to identify content, guide attention and express character.

- Reuse public components: `@pero/app-sdk/ui` for Web Apps and `pero_theme` for
  GPUI. Extend the existing library before adding page-local control styles.
  Choose visibility and disclosure from the current task stage; keep primary
  work and decision-critical information directly accessible.
  Reuse the shared icon families and content registry. Follow DESIGN's icon
  rules before adding artwork; regenerate shared assets instead of editing outputs.
- When editing Settings or Projects UI, a settings row, project section title,
  or list row shows only its name. A value, status, or action may sit at the
  end of that row. Do not add a caption, comment, hint, description, or
  explanatory paragraph under the title. Put operating conditions in an
  existing About or confirmation dialog, or in the control value. An empty
  state is its own block. A path, URL, or binding id that must stay visible is
  a trailing value. [DESIGN.md](DESIGN.md) states the rule; components consume it.
- Edit token sources and run their generators; do not hand-edit generated files.
  Map colors by purpose, not by matching hex values across unrelated contexts.
  Follow DESIGN's tonal roles for surfaces, selection, emphasis and foregrounds;
  resolve their contrast and interaction states in both themes.
- Keep domain states, permissions, navigation and execution in their existing
  owners. Components consume those states. Desktop preferences persist through
  Host runtime settings; Web App internal splits may use App-local storage.
  Derive status presentation from domain values, not display text or missing data alone.
  Keep data availability, request progress and domain outcomes distinct. Follow
  DESIGN's state rules for retained content, local failures and recovery actions.
- For migrations, record the old/new component or token, affected consumers and
  behavior to preserve in the existing task record. Update real consumers and
  examples, then remove obsolete styles after checking remaining references.
- Inspect affected running surfaces using [DESIGN-REVIEW.md](DESIGN-REVIEW.md).
  Report observed results and unverified scope. A prototype, component catalog
  or passing build alone does not establish product or Native acceptance.

## Git Discipline

### Baby-Step Commits (Enforced)

- One commit = one concern (feature, fix, or refactor) with Conventional Commits format.
- No kitchen-sink commits; split mixed concerns.
- Target budget: under 10 files and under 1000 changed lines per commit.
- Include related GitHub issue ID when applicable.
- Before commit binary file / big size file, should ask User.

### Co-Author Format

- If closing an issue in commit text, verify against `main` first: `gh issue view <issue-id>`.
- Always add co-author information.
- Only ONE co-author line is allowed. If multiple agents contributed, aggregate into ONE entry

Format example: Co-authored-by: <AgentName> (<You-Model>) <Email>

## Pull Request

- For UI-affecting changes, include browser screenshots or recordings in PR body (prefer `agent-browser` captures).
- Attach e2e screenshots/recordings when available.

## Issue Feedback Loop

- Before creating a new issue, search `docs/issues/` for existing incident context.
- For non-trivial failures, create/update `docs/issues/YYYY-MM-DD-short-description.md` first (focus on WHAT/WHY), then escalate to GitHub.
- Use one canonical active local tracker per problem. If you need supporting material, record it as a non-issue note via `kind: analysis`, `kind: progress_note`, or `kind: verification_report` instead of opening another active tracker for the same problem.
- Use `kind: github_mirror` only for GitHub-synced mirror files. Those mirrors are reference material, not canonical active local trackers.
- If a local record tracks a GitHub issue, populate `github_issue`, `github_state`, and `github_url` so issue review can detect status drift automatically.
- When resolved, update the local issue record and close the GitHub issue.
- Run issue hygiene/garbage collection at least once every 7 days. Track the last sweep time in `docs/issues/issue-gc-state.yaml` (`last_reviewed_at`).
- If `last_reviewed_at` is 7+ days old when an agent reads this contract, the agent should invoke `AskUserQuestion` first: whether to run issue sync/cleanup now.
- After finishing an issue GC pass, update `docs/issues/issue-gc-state.yaml` with the new `last_reviewed_at`.

## Reading Order

When starting work on this repository, read in this order:

1. `docs/ARCHITECTURE.md` — runtime topology and boundaries.
2. `docs/adr/README.md` — decision index, then relevant ADRs.
3. `docs/fitness/README.md` — quality gates and verification flow.
4. Task-specific files in `docs/design-docs/` or `docs/exec-plans/`.

