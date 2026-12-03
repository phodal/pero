# Harness tool contract implementation

Source analysis: `docs/design-docs/harness-tool-prompt-adaptation.md`.

- [x] Caller-visible MCP guidance (7d6b700a).
- [x] Bash directory observation preserves output and workspace identity.
- [x] Bazel subagents direct shell dependency.
- [x] Normalize image Read and keep provider history recoverable.
- [x] One per-step tool selection for prompts and schemas.
- [x] Generic regex/glob tools using the existing search implementation.
- [x] Multi-file patch preflight, approval and accurate partial receipts.
- [x] Root plan transitions with actual restrictions and recovery.
- [x] Hierarchical workspace instructions with explicit scopes.
- [x] Caller-filtered discovery and opt-in durable deferred tool declarations.
- [x] Skill disallowed-tools enforced until the next direct user turn.
- [x] Notebook read preserving source and output provenance.
- [x] Shell-owned PTY stdin/EOF/resize/stop with durable native startup.
- [x] Root worktree transitions retain files, original return point and resume leases.
- [x] Probed PDF pages and saved notebook raster output with provenance.
- [x] Shared catalog budget, paginated recovery and retained session spill quota.
- [x] Bounded same-model native guidance A/B with recorded samples.

Monitor/cron/team remain demand-driven product work, as described in the source
analysis. Do not expose placeholder tools. Update each item only after its
behavioral verification, and record remaining limitations explicitly.

## Earlier baseline verification, 2026-11-03

Go `go test -race ./...`, `go vet ./...` and all 34 Harness Bazel tests
passed. The real CLI/ACP MessageDisplay regression is included in both full
suites. The Bash disk-recovery regression passed ten consecutive race runs after
its shutdown assertion accepted the existing pending receipt and awaited Drain.
At that baseline, no paid provider requests were made; HTTP fixtures use
loopback and real local file/process effects. Reference code, full third-party prompts and tests were not
imported.

Hierarchical loading is opt-in with `--enable-hierarchical-instructions`; the
existing explicit root-only mode remains available. File mutation guards and
instruction lookup follow a typed native root-worktree lease. NotebookRead keeps
saved cell JSON with pagination; NotebookImage separately reads saved raster
pixels and PDFRead requires a successfully probed Poppler renderer.

## Five-track implementation, 2026-11-03

| Track | Implemented contract | Verification / remaining boundary |
| --- | --- | --- |
| Deferred tools | `--defer-tool-loading` starts with ToolSearch; complete results durably activate exact schemas for subsequent requests. Authorization, current registration and request declarations still gate dispatch. | Real HTTP wire, same-batch rejection, unload/reload, failed checkpoint, compaction, disk resume and child isolation. Another authoritative/PTC presenter or tool-history protocol is explicitly incompatible. |
| Interactive terminal | Real Open/Read/Write/Resize/Stop on the existing shell owner. Approved startup intent is flushed before launch; live-only exact-agent handles, bounded output/lifetime, observed cancellation and exit. | macOS real process/race tests, including interruption then reopening. Linux runtime now passes in PR #116 Harness CI (2026-11-05); Windows cross-compiled only. No Windows or configured-sandbox PTY tools. |
| Root worktree | Approved root-only retained detached checkout, durable cwd/return point, file/shell/instruction rebinding. Exit/shutdown never delete files or Git registration. | Real Git, dirty-file preservation, JSONL restore, instruction refresh and checkout-filter cancellation. Starts at committed state; existing dirty edits are not copied. No automatic merge or cleanup. |
| Document images | Probed pdftoppm/pdfinfo, descriptor-backed source via stdin, page numbers/SHA-256; saved notebook raster outputs/attachments include cell provenance. | Real Poppler two-page rendering and notebook fixtures; next provider request tested in image/text routes. PDF: 32 MiB source, 30 seconds, up to three pages/call. No OCR or notebook execution; renderer must be installed. |
| Shared budgets | 64 KiB across Skill/Agent catalog descriptions and MCP initialization guidance; owner-backed paginated metadata recovery. Retained text/process spill defaults to 256 MiB/session. | Large catalogs/UTF-8/full-text recovery; concurrent store writers, abort and restart accounting. Quota synchronization is within one runtime process; simultaneous runtimes writing the same directory are not coordinated. |

Final integration passed Go `go test -race ./...`, `go vet ./...` and all 34
Harness Bazel test targets. After the final deferred native-output change,
`harness`/`nativetools` race, vet and both Bazel targets passed again. The ordinary
model-evaluation test is opt-in and skipped during these local suites. Changed
Go files stay within 1000 lines; diff whitespace, source metadata hashes and
removed business/author identifiers were checked.

Complete catalog rows remain with the existing owners. Skill/skill `summary`
reads metadata without invoking a workflow or a fork; AgentList and
read_mcp_instructions recover their respective full descriptions. Recovery
prompts name only tools present in the admitted request. Local spill quota errors
preserve previously retained artifacts and do not rerun a process.

## Prompt outcome evaluation

The explicit opt-in TestNativeGuidanceModelEvaluationOptIn uses the same
`deepseek-flash` model and tools on fresh synthetic workspaces, with only the
native guidance section varied. Three independent runs of two tasks and two
variants produced 12 samples; raw metrics are in
[harness-guidance-evaluation.json](../../design-docs/harness-guidance-evaluation.json).
No shell, real business data or downloaded implementation was sent to the model.

| Variant | Completed | Requests | Tool calls / errors | Input / output tokens | Total elapsed |
| --- | --- | --- | --- | --- | --- |
| Without native guidance | 6/6 | 26 | 26 / 0 | 8,067 / 2,479 | 33.26 s |
| With native guidance | 6/6 | 28 | 29 / 0 | 8,380 / 3,027 | 32.51 s |

This small fixed-order sample establishes successful behavior on those fixtures;
it shows no reliable efficiency improvement. It does not establish the best
prompt, evaluate deferred mode with a real model, or validate all plugins.
Broader model/task evaluation and unsupported platform/sandbox capabilities remain
product work. Native Linux PTY now passes the Harness Linux CI contracts. Monitor/cron/team
remain demand-driven; no placeholder tools are added.


## Follow-up verification, 2026-11-05

Integrated compatibility fixes pass full Go race/vet and 36/36 standalone Bazel
contracts. coder/new_code opt-in actual CLI regressions also pass. New bounded
real-model trials cover new_code two-repository development/local publication
and SAD standards/validator/reviewer execution; scopes and remaining boundaries
are in [the compatibility follow-up](claude-compatibility-gaps.md).

## Responses provider evaluation, 2026-11-06

This follow-up starts from the freshly fetched `origin/master` commit
`185673fc` in a separate `codex/claude-openapi-master` worktree. The original
checkout's uncommitted changes are preserved. The selected provider is
`http://187.124.157.143:8989/v1`, model `gpt-6.1-sol`. Its credential is stored
only in the ignored local `.env`, with mode 0600.

The model-list request succeeded. A Chat Completions streaming probe returned
HTTP 503 with `NO_AVAILABLE_CHANNEL`; an explicit nonstreaming Responses probe
returned HTTP 200, status `completed`, and the requested `OK` text. These are
separate probes, not an automatic replay of a tool-bearing request.

The existing opt-in guidance experiment now accepts `PERO_EVAL_API_FORMAT`,
`PERO_EVAL_ALLOW_HTTP=1` and `PERO_EVAL_DISABLE_STREAMING=1`. Responses keeps
provider reasoning defaults instead of sending the Chat Completions thinking
extension. `PERO_EVAL_DEFER_TOOL_LOADING=1` selects the existing deferred tool
profile; its ceiling is 12 steps per sample and 48 requests per four-sample run,
versus six steps and 24 requests for eager tools. Both retain zero retries,
1024 output tokens per request, and independent file/content validation.

The original coder review verifier exposes the same explicit transport options:
`--api-format responses --disable-streaming --allow-http`. It retains the
original workflow, selector, report parsers and source-preservation checks.
Only the existing hash-checked quoted-output hook migration is applied to a
private plugin copy; the original external package is unchanged.

Raw sample metrics, the coder review receipt, source hashes and private-log
hashes are retained in
[the provider evaluation report](../../design-docs/harness-guidance-openapi-evaluation.json).

| Tool profile / guidance | Passed | Requests | Tool calls / errors | Input / output tokens |
| --- | --- | --- | --- | --- |
| Eager / without | 6/6 | 18 | 12 / 0 | 109,868 / 968 |
| Eager / with | 6/6 | 30 | 24 / 0 | 193,870 / 1,200 |
| Deferred / without | 6/6 | 24 | 18 / 0 | 132,254 / 1,034 |
| Deferred / with | 5/6 | 31 | 26 / 0 | 174,017 / 1,163 |

All 24 planned samples ran. The failed deferred sample received provider HTTP
429 before any tool call and wrote no report; it is retained as a failure and
was not retried. The other 23 samples passed independent report and input-file
preservation checks. The deferred test command therefore exits nonzero. The
profiles overlapped with the coder review, and guidance variants used fixed
order; elapsed time is not a controlled performance comparison. These small
fixtures establish successful tool use but no prompt efficiency improvement.

The original coder review passed with 44 actual Responses HTTP attempts and
44 reported completions, one Workflow call and four workflow-member agents.
The unchanged selector chose spec, D9, D8 and D4; original report parsers all
returned pass. The six Python fixture tests passed, tracked source and commit
were unchanged, the selected plugin digest was unchanged during execution, and
the session ended normally with exit 0 and no cleanup failures. This verifies
the original review subflow, not another full development/merge workflow.
Both opus and sonnet aliases explicitly route to `gpt-6.1-sol`.

Verification on macOS arm64: baseline full Go race and vet passed; the affected
native guidance/deferred race tests and vet passed; all 21 Trial tests passed.
The credential remains excluded from Git. No new image/PDF/PTY, desktop,
cross-platform or other-plugin model acceptance is claimed. Earlier Claude
references remain the documented historical extraction, and Workflow helpers
retain their DSH-derived contract; this run does not establish full parity with
the latest Claude Code implementation.

To rerun the opt-in experiment after exporting the local `.env` values:

```sh
PERO_GUIDANCE_EVAL=1 \
PERO_EVAL_ENDPOINT="$OPENAI_BASE_URL" \
PERO_EVAL_MODEL="$OPENAI_MODEL" \
PERO_EVAL_API_KEY="$OPENAI_API_KEY" \
PERO_EVAL_API_FORMAT=responses \
PERO_EVAL_ALLOW_HTTP=1 \
PERO_EVAL_DISABLE_STREAMING=1 \
go -C agent/harness/go test -race ./nativetools \
  -run '^TestNativeGuidanceModelEvaluationOptIn$' -count=3 -v -timeout=15m
```

Add `PERO_EVAL_DEFER_TOOL_LOADING=1` to select the deferred profile. The Go test
does not load `.env` automatically. Run profiles serially when measuring
latency or investigating provider limits; no automatic retry is added.

## Combined evaluation follow-up, 2026-11-06

The earlier results answer different questions and must retain their boundaries:

| Evidence | Observed result | Decision |
| --- | --- | --- |
| DeepSeek guidance A/B | Both variants pass 6/6; 26 versus 28 requests. | No demonstrated guidance efficiency gain. |
| Sol eager guidance A/B | Both variants pass 6/6; 18 versus 30 requests. | Inspect actual operations before changing guidance. |
| Sol deferred guidance A/B | 11/12 pass; one provider 429 before tool execution. | Preserve the failure; run follow-ups serially. |
| Original coder review | DeepSeek uses 56 requests, sol uses 44; the three workflow scripts match their prior hashes. | Both prove the selected review subflow; different models and single samples do not establish savings. |
| Earlier native HumanEval+ | The first sample passes 5/5; two later samples pass 4/5. | Correctness remains decisive: fewer tokens did not resolve the source/specification mistake in task 116. |
| New-code / SAD | Earlier DeepSeek trials cover local two-repository publication and a standards/validator/reviewer subflow. | Retain those scopes; this follow-up does not repeat their whole business workflows. |

The opt-in guidance experiment now records each sample's actual tool sequence.
`PERO_EVAL_OUTPUT_DIR` also preserves Harness request snapshots and Session
events in private trace files. Each repetition gets its own directory, so
`-count` does not overwrite earlier evidence. `PERO_EVAL_GUIDANCE_FIRST=1`
reverses variant order without changing the tasks, tools or validation rules.

A first serial diagnostic pair passes 4/4. Without guidance, both tasks read
their input with Grep/NotebookRead and write the report. With guidance, each
also searches for AGENTS.md and reads the saved report. These additional calls
have instruction-discovery and verification purposes. This is insufficient
evidence to remove the guidance or weaken those checks. These minimal native
fixtures do not mount the CLI's workspace-instruction loader and do not measure
all of its instruction handling.

The next coding control reuses the same five public HumanEval+ prompts and
unchanged official evaluator from the prior run. Fresh reference controls pass
5/5 and empty controls fail 5/5. Each isolated workspace contains only the
public solution skeleton; judge inputs and references stay outside it. The
run selects current master runtime, gpt-6.1-sol Responses and a 64-request
ceiling per task, versus the earlier unlimited DeepSeek configuration. It has
one submission per task, zero retries and no hidden-test feedback. Runtime,
provider/model and the ceiling differ, so this is a fresh acceptance sample,
not a single-factor benchmark comparison.

That fresh sample passes **5/5 base and plus**, using 37 requests, 27 tools and
276,011 provider-reported total tokens; all prompts and cleanup complete
normally. The four nonzero process exits are three empty file searches and one
missing `python`, recovered with `python3`. No zero-exit validation candidates
are detected. The complete classification, independent judge/control results
and provenance are in [the native verification](../../fitness/evalplus-native.md#sol-responses-follow-up-2026-11-06)
and [machine-readable report](../../design-docs/harness-evaluation-followup.json).

The follow-up guidance set also finishes 12/12: forward eager, reversed eager
and reversed deferred runs execute serially and preserve their traces. The
eager call pattern is the same in both variant orders. No prompt/runtime
behavior is changed on the basis of those extra verification calls. The older
429 sample, old 4/5 coding result and all prior partial plugin acceptances stay
unchanged. Remaining compatibility features require their own source and
workflow evidence, as recorded in the compatibility plan.

## Complex task follow-up, 2026-11-06

At frozen master snapshot `fbc8c668`, five selected Terminal-Bench tasks run with native
deferred tools and `gpt-6.1-sol` nonstreaming Responses. Fresh original-solution
controls pass 5/5; empty submissions fail 5/5. One submission per task, zero
retries and original independent verifiers produce **4/5 task acceptances**:
cancellation 6/6 tests, WAL recovery 7/7, gRPC 7/7 and compression 3/3.
The polyglot submission fails its file-set check because local compilation
leaves `cmain` beside the requested source. No hidden-feedback repair is scored.

The five submissions use 41 requests, 39 tools and 326,617 reported tokens.
All end normally and their agent processes stop. The gRPC environment service
survives agent exit and passes independent RPC verification. The three failed
shell calls remain recorded; they do not become successful tool calls merely
because four tasks pass. Both input/runner audits pass, with no credential hits.

This profile leaves optional engineering feedback/contracts off; older
contract-enabled DeepSeek reruns are not matched controls. Native task success
does not establish full original-plugin Workflow compatibility. The
[verification](../../fitness/terminal-bench-sol-complex.md),
[machine report](../../design-docs/harness-complex-sol-evaluation.json) and
[open delivery record](../../issues/2026-11-06-coding-delivery-residue.md)
retain the failure and exact execution boundaries. OCaml GC repair, a MIPS
interpreter and Cython/NumPy migration are researched next candidates.

## Repository feature sample, 2026-11-06

The requested Agentic Coding Durability sources are cloned under
`/Users/phodal/benchmarks/ai4se`. Three isolated projects run serially from
master `5e87d45a`, using the native deferred tools, existing feedback profile
and `gpt-6.1-sol` Responses. Gin receives two sequential prompts in one Session;
FastAPI and OpenManus each receive one. No independent judge feedback or manual
feature repairs are supplied to the model.

Gin's JWT plus SQLite CRUD and FastAPI's blog feature pass independent HTTP,
schema and persistence checks. OpenManus passes four search-module cases and
ten scoped tests, while ordinary pytest collection fails on the unprovisioned
browser dependency; full application startup remains unverified. FastAPI's
17 tests pass, but inherited repository lint/type debt remains. All prompts
and native cleanup end normally. The total is 99 requests, 152 tool calls,
eight retained failed calls and 2,166,073 reported tokens.

This locally adapted sample is not an official Qoder score or a matched
comparison to the feedback-off Terminal-Bench run. It adds repository feature
and regression evidence; the earlier delivery issue stays open and full
plugin development/review/merge parity remains unproven. The
[verification](../../fitness/agentic-coding-durability.md) and
[machine report](../../design-docs/harness-durability-sol-evaluation.json)
retain the preparation, failures, source hashes and acceptance scope.
