# Headless Go agent harness

Independent Go module `github.com/phodal/pero/harness/go` (Go 1.25+).
The native DSH-derived agent loop, durable sessions, provider routing and ACP
stdio server are reused; this is not the Point application with its UI disabled.

## Build and run

```sh
cd agent/harness/go
go test -count=1 ./...
go test -race -count=1 ./...
go vet ./...
go build -o pero-agent-acp ./cmd/pero-agent-acp
```

Live provider use requires separate configuration and authorization. No endpoint,
model or credential is discovered from Point settings or accounts. Provider
endpoints must be HTTPS (loopback HTTP is permitted for local protocol tests).
In the default agent mode stdout is ACP NDJSON only; diagnostics use stderr.
The separate `plugins inspect` / `plugins validate` commands emit a JSON
configuration report without provider credentials. See
[plugin configuration and execution](plugins/README.md). Repeated `--plugin-dir`
flags enable the explicit Claude plugin profile in ACP sessions, including
qualified skills, package resources, hooks, MCP, agents and task tools.
Do not publish raw sessions.

The opt-in native [engineering profile](engineeringprofile/README.md) adds short
root guidance, explicit host-bound verification contracts, settled check
evidence and bounded stop feedback. Enable it with `--engineering-profile
observe` or `feedback`; it keeps tool execution and approvals separate.

An [isolated Bazel build](BAZEL.md) is available from `agent/harness/go`. Its build
graph is separate from the root server pilot; the server Go version and
dependencies are unchanged. Native Go commands above remain supported.


## Explicit session tail recovery

By default an unterminated JSONL record fails closed without changing the file.
`--recover-complete-session-tail` opts into recovering only a fully valid final
record missing its newline. Read-only load validates but never repairs. Writer
attachment revalidates identity, sequence and stale state under its existing
lease, preserves the exact original bytes in an exclusive private
`SESSION.jsonl.tail-backup`, then appends and syncs the delimiter. An existing
backup or failed backup prevents repair; backups are never overwritten or cleaned
up automatically. Preserve/review them as session-sensitive data.

Incomplete JSON, interior corruption and invalid session state still fail closed.
No records are dropped, and this is not the official complete torn-fragment
recovery policy or an exactly-once crash transaction. Directory syncing uses the
existing platform helper; Windows does not claim POSIX directory-entry power-loss
durability. This option is disabled unless the operator explicitly selects it.

## Explicit budgets and compatible-provider options

Provider calls are unbounded by default. For a small authorized smoke test, use
`--max-requests 4 --max-tokens 512 --max-retries 0`: the request cap spans the
Agent process lifetime and includes failed attempts; the output cap applies to
each request. SDK retries are disabled independently. Omitted retry configuration
retains the Harness policy, so set zero explicitly when paid retries are unwanted.

`--http-attempt-audit <audit-file>` durably records each HTTP
attempt before dispatch, including failed attempts. It also works with the default
`--max-requests 0`: auditing does not require adding a request cap. A missing or
unwritable audit file stops dispatch. Zero `--max-tokens` omits a local output cap;
the provider's supported default and ceiling still apply.

For compatible DeepSeek Chat Completions, `--disable-thinking` explicitly sends
`thinking: {"type":"disabled"}`; it is omitted by default. Do not rely on
`--reasoning-effort none` as a substitute for this Chat Completions toggle.
Other providers receive no host-inferred extensions.

Connections are direct by default. `--use-env-proxy` explicitly uses the existing
HTTP_PROXY/HTTPS_PROXY/NO_PROXY settings. TLS verification remains enabled using
system trust and any existing standard SSL_CERT_FILE/SSL_CERT_DIR configuration.
Do not add proxy credentials to Agent JSON, disable TLS validation, or create
new trust roots just to make a test pass. Keep localhost/127.0.0.1/::1 excluded
when using local Cloud/provider fixtures.

## ACP and authority boundary

The executable supports ACP v1 initialize, new/load/resume/list/close sessions,
prompt and cancel. Resume does not replay history; load does. Model selection is
fixed by default (`configOptions` is empty). Explicit `--selectable-model` IDs
opt into an idle-only, durable ACP model selector; see [model selection](acp/README.md).
All selected models share operator-declared context/output/reasoning settings.
The provider defaults to text-only. `--image-input` explicitly declares image
capability for the configured model and enables bounded in-memory PNG/JPEG user
or MCP images as typed data-URI content, without file/network access. See
[provider limits](providers/openai/README.md). Audio, file uploads, embedded
contexts and other unsupported inputs fail closed rather than becoming text.

This is an **operator opt-in**, not automatic vision for every Pero Agent. The
default built-in registry does not pass `--image-input`. Add this flag only to
an explicitly configured image-capable custom Agent; it does not upgrade a
text-only provider. Without it, images fail before HTTP with an explicit
unsupported-input error rather than being flattened into text. This feature
adds no native file/shell tools or permission to publish source images.

Without `--workspace`, no native tools are registered. An explicit workspace
enables bounded read/write/edit/list/search; `--enable-shell` separately enables
foreground Bash. Writes, edits and shell calls enter the existing approval policy;
approval does not necessarily mean a human prompt (see session modes below).
Optional `--sandbox strict-workspace-write` or `strict-read-only`, with explicit
`--sandbox-runtime` paths, requires the strict backend and denies network access.

Windows file tools support bounded reads/list/search and approved atomic
create-new-only writes with `--workspace`; existing-file replacement/edit remain
unavailable. Windows shell instead requires explicit `--sandbox windows-acl-workspace-write` (or
`windows-acl-read-only`), `--approval ask`, `--enable-shell`, `--workspace`, and
an absolute `--shell` path to `pwsh.exe`. These presets are **partial write
isolation only: outside reads and network remain unrestricted**; they reject
`--sandbox-runtime` and never satisfy strict mode. The shell is additional to
the handle-rooted file tools; read-only mode omits file creation.
See [native tool composition](nativetools/README.md) and the
[Windows sandbox contract](sandbox/README.md) before enabling it.

Unsupported backends fail closed. See `sandbox/README.md` and
`nativetools/README.md` for workspace trust assumptions and limits. Skills are
default-off; explicit `--skills-root` enables the [read-only catalog](skills/README.md).
Web tools remain absent. Optional in-process delegation is described below.
An ACP client can explicitly supply MCP stdio/HTTP servers in `session/new`.
That client is trusted: MCP stdio starts the supplied executable, inherits the
process environment with configured additions, and HTTP reaches the supplied
URL. `cwd` is a working directory, **not a sandbox**. Do not accept MCP server
configuration from an untrusted caller or expose this stdio process as a public
service. Deploy process/container and network isolation separately.

`--approval ask` is the default. `--approval never` rejects tools marked
`RequiresApproval`. The existing unattended Rust Worker still rejects permission
requests; changing this CLI default does not grant unattended execution.
`--approval ask` consults the session mode and configured answerers, including
the ACP client when a prompt is required. The `auto-review` mode permits ordinary
gated operations without a prompt; it is not an independent model review.
In auto-review, explicit mandatory asks still reach an answerer; `--approval never` rejects
gated operations even in auto-review mode. Modes do not install an OS sandbox.
A Worker that selects `full-access` for a pinned native approval still runs the
command in this process: confinement is only an explicit `--sandbox` preset.
The Worker matches the resulting descriptor and does not add its own sandbox.

This policy is **not a universal tool sandbox**. Without an operator tool policy,
MCP tools with explicit mutating annotations enter approval; read-only hints and
legacy tools without annotations add no approval gate. Those hints are not proof
that a server has no side effects. Negotiated `pero.mcpToolPolicy` can instead
freeze per-tool allow/ask/deny rules: deny cannot be bypassed by server hints,
ask remains mandatory in auto-review, and allow retains existing approval gates.
An explicit MCP server grant is trusted configuration; the CLI does not install
servers on its own. Host/App route, scope and business checks remain independent.
Permission refusal is tested against the actual file/shell tools in temporary
workspaces, as well as the earlier isolated protocol fixture.

## Preserved execution and deliberate exclusions

The actual loop retains tool continuation, schema validation, tool result
projection, cancellation, retry, lifecycle/generation safety, persistence,
compaction primitives, and durable inbox processing. ACP streams provisional assistant text/thought chunks and suppresses duplicate
committed output. Durable load replays only committed messages; ACP cannot retract
a failed provisional prefix.

Absent: Point Projects/Hub/Pages, web/desktop UI, accountsync, product prompts,
telemetry, workflows/jobs/schedules, external subagent providers, default
product coding assembly, implicit/product skill discovery, automatic file upload, and Point memory/context policies.
The explicit native file/shell composition is independent of those product profiles.
Generic generation-owner and compaction seams remain because the reused tool
and cancellation lifecycle depends on them; no Point product is mounted.

The module is split into `model`, `llm`, `runtime`, `session`, `harness`, `acp`,
`providers/openai` and supporting packages. `SOURCE.json` records core extraction
provenance and changes; foundation/provider packages have their own manifests.
Source reuse was authorized by the repository owner. Applicable third-party
notices are retained with their packages. This extraction does **not** assign an
MIT (or other blanket) license to the entire module; remaining source licensing
must be decided by its owner.


## Long-session configuration

Use `--context-window` only with a capacity supported by the configured model.
It enables the existing compaction engine for pressure, overflow and resume;
see [compaction options](cmd/pero-agent-acp/COMPACTION.md). No capacity is guessed.

## Optional coding helpers

`--enable-agent-instructions --workspace /absolute/root` loads only that root's
`AGENTS.md` as untrusted user-role context. No home, ancestor, nested or alternate
instruction discovery is enabled; instructions do not expand file/shell authority.
`--enable-todos` mounts session-backed `todo_write` (whole-list replacement,
reset at the next turn). The CLI explicitly selects the existing DSH Unicode
normalization and argument contract; the reusable library retains its Legacy
default. Both are disabled by default. Plan-mode authorization
and the excluded user-question service are not included. See
[agent instructions](agentinstructions/README.md) and [todos](todos/README.md).

## Optional in-process delegation

`--enable-subagents` enables one-level `spawn_agent` and `fork_agent` tools.
They wait for a child result; canceling the parent call stops the child through
the native lifecycle. `--max-active-subagents` sets a finite per-root limit
(default 4). Children retain parent scope, CWD and model route, cannot widen
effective step/output limits, and share the configured provider request cap.
Operations that require approval are rejected in children. This is not a
read-only guarantee: explicitly granted parent-scoped MCP tools may be inherited
and may have side effects. No external provider, continuation or model-facing
async wait/cancel interface is exposed. Clean restart/no automatic replay was
tested; crash-exactly-once recovery is not claimed. See [delegation](subagents/README.md).

## Conversation charts

The ACP executable mounts `charts.Mount`, advertising `chart_render` to the
model. Python 3.9+ runs the embedded data core; `--chart-python` selects a trusted
interpreter. This needs no App server or shell-tool grant. The plugin accepts
`{document: ...}` for the version 1 chart JSON, or
`{dataset:{name,content,format},chartDocument:{title,chart},view?,aggregation?}`
for exact source-backed projections. `format` is `json` or `json_lines`;
aggregation uses `x:label`, `y:value` and sum/count.

Successful receipts contain a digest-bound canonical document and, for a
dataset projection, the original source text, query/view identity, exact
aggregate values and record pointers. The ordinary session journal retains the
receipt. Pero's shared GPUI ChatPanel renders it outside the collapsed tool
body and offers data/source readers. Replay reads the receipt without rerunning
Python or contacting the model. Labels and supplied data are declarations;
a digest binds bytes and does not establish their correctness.

`go test -race ./charts` exercises the actual Python core. The Desktop test
`node tests/e2e/harness-chart.mjs` uses a loopback model fixture and the real Go
harness, ACP, persistence and GPUI surface, without opening Data Agent.

## Behavioral comparison with official DSH

The [pinned capability matrix](../../../docs/fitness/harness-behavior-parity.md)
distinguishes tested subsets, deliberate restrictions and unverified runtime
parity. Durable Skill catalog publication/recovery is covered by a shared fixture
and the actual pinned official hook. The seven-item audit acceptance record does
not claim complete behavior equivalence; source/AST extraction alone cannot do so.

Compatible providers can opt into `--disable-streaming` to request complete
JSON Chat completions. SSE remains the default. JSON responses use the same
argument, finish-reason, truncation and usage validation, shared attempt budget,
cancellation and response bounds. There is no automatic transport fallback.

`--api-format responses --disable-streaming` selects stateless Responses JSON
function calling. The default is `chat-completions`. Responses preserves call
and item IDs, assistant phase and encrypted reasoning in native Session block
extensions, and pairs tool outputs by call ID after cold restoration. It sets
`store: false` and requests encrypted reasoning. This subset excludes hosted
tools, Responses streaming, Chat stop sequences and the Chat thinking extension;
unsupported selections or returned item kinds fail explicitly. Tool schemas
retain existing optional-field semantics with `strict: false`.
