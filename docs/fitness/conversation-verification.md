---
kind: verification_report
date: 2026-10-28
---

# GPUI conversation verification

The current implementation supersedes the initial echo-only bootstrap acceptance.

- Development builds and `npm run check` passed.
- `npm test`: 22 native contracts, runtime lifecycle, streaming and presentation tests passed.
- `npm run test:e2e`: Chinese composition, multi-turn, cancel, permissions, 1000-chunk exact rendered text, reader scroll preservation, replay, locale, light/dark/narrow, native selected context files and nine-call tool matrix passed; zero console errors.
- Streaming sample: 1000 received chunks, 27 document updates. This is a development-window observation, not a production benchmark or parser invocation count.
- Tool details create no Markdown entities while collapsed. Expansion creates a body; collapse releases it; reopening recreates from retained raw data. Inactive conversations also release tool bodies. Full viewport virtualization is not implemented.
- `npm run test:e2e:real`: actual Codex keyboard model selection, ACP acknowledgement, exact PERO_DESKTOP_OK reply and selected model after renderer reload passed. Claude native reply passed separately. Grok requires xAI authentication; see acp-provider-verification.md.
- Syntax coloring uses GPUI Kit's syntect feature, preserving retained Markdown and cached code blocks. Rust string coloring and JetBrains Mono were inspected in the real Electron screenshot.

Artifacts: test-results/workbench, test-results/toolcalls, test-results/real-session.
Physical OS IME, signed packaging, a live terminal attachment, full transcript
virtualization, and an xAI-authenticated Grok reply are outside this record.

Zed references inspected locally: crates/acp_thread/src/acp_thread.rs
(StreamingTextBuffer, update_markdown_in_place), crates/markdown/src/markdown.rs
(append and queued parsing), and crates/agent_ui model selector/tool views.
Pero follows retained entities, incremental append, 16ms ticks and adaptive
200ms reveal, using Kit's Web-compatible document/parser rather than linking
Zed's distinct GPUI snapshot. Terminal completion immediately flushes all text.

## Paired Worker conversation, 2026-12-02

A 390 px Chromium client started an Agent conversation on its paired Worker. The
browser closed after the first response. A 1120 px Chromium client signed in as
the same owner, reopened the conversation from the project's Agent page, replied
and finished the Run. The Go HTTP control plane, PostgreSQL, Rust Worker and Go
ACP Harness were production executables running on loopback. The provider
returned fixed messages and recorded whether the second model request included
the original user message and first assistant response.

| Observation | Result |
| --- | --- |
| Same live ACP session | Run `run_90416a2923c2cc4f1a2fd21f9a050f8a` recorded one `session_ready` for `b8b826ea-cce1-4c94-9479-4abd7573a493` and two `turn_finished` events. The second provider request contained the conversation history. Finish produced `succeeded`. |
| Lost client receipt | The proxy dropped the successful response to Send message. One reply reached the control plane, and the original message ID returned a delivered receipt. |
| Lost Worker delivery | In Run `run_1d4e3acec60d54f6db135537620255b4`, the proxy dropped the response releasing a reply to the Worker. Three subsequent polls returned no action. The Harness received only the initial prompt. Explicit retry with the same ID returned `unknown`, which was still visible after the owner cancelled the Run. |
| Scope | A second client with the same display name and project grant could not read or submit to the owner's conversation. The server integration test also checks the paired-machine and project conversation lists. |

To verify the transport rules, run `go -C server test -race ./internal/runconversation`
and `go -C server test -race ./internal/httpapi -run TestPairedConversationReceipts`
with an isolated `PERO_TEST_DATABASE_URL`. To repeat the browser path, choose
**Agent**, select a paired machine, enter a message, then reopen the project
from another browser with the same client identity. Send a second message and
choose **Finish conversation**. Physical-device, remote deployment and real
model-provider acceptance remain open.
