# DSH Goal control over ACP

The Goal feature is opt-in and limited to eligible durable native sessions.
`/goal pause` pauses an idle active Goal without inference. It does not
overwrite a stored pause, blocker, or completion. Use `session/cancel` to
pause during an admitted round. Either operator pause advances the Goal
reference by one, retaining its ID and all consumed rounds; old pause events
still replay with their original revision. Reopening never starts new work.
`/goal resume` is explicit and skips rounds already consumed. If a round
runs out of model output tokens or receives a terminal provider HTTP error,
the Goal remains active but disarmed, as in DSH alpha.2. Pero retains the
diagnostic reason without treating it as an operator pause. The local
request-budget gate and non-provider execution failures are unchanged.

## Optional background reply

A client that sees `agentCapabilities._meta["pero.goalBackground"] == 1`
can set `session/prompt.params._meta["pero.goalBackground"] = true` on a
`/goal delegate` request. If the accepted mutation arms a continuation, ACP
returns `end_turn` with `_meta["pero.goalBackground"] == true` before the
first automatic round. The same request owner retains the session's one
prompt slot through settlement. Session updates continue normally, and
`session/cancel` still targets the original session. At settlement the
`_pero/goal/background_finished` notification contains `sessionId`,
`requestId`, and either `result.stopReason` or a JSON-RPC `errorCode`.
An ordinary prompt, non-arming mutation, or any prompt without the opt-in
retains its original response behavior.

The split reply matches the order observed in DSH alpha.2 ACP for a
model-created Goal. This does not change Pero's explicit mutation grants,
allow overlapping prompts, or introduce slash command dispatch in stock
DSH ACP. A client must opt in to the revised reply so existing Pero clients
do not lose the Stop affordance when the first response arrives.

## Repeat the comparison

Run the existing published-DSH comparator, or just its Goal lane:

```sh
PERO_ACP_GOAL=1 node scripts/harness/compare-acp-alpha2.mjs \
  /path/to/@deepseek-ai/dsh/package.json /path/to/pero-agent-acp
```

The fixture launches both real executables with disposable journals and local
scripted Messages responses. It checks cancellation during round 2 and both
an output-token limit and an HTTP 400 rejection during round 1, including the
saved phase and the absence of automatic inference after reconnect. No provider credential is required.
