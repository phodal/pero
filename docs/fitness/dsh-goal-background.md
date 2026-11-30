# DSH Goal control over ACP

The Goal feature is opt-in and limited to eligible durable native sessions.
`/goal pause` pauses an idle active Goal without inference. It does not
overwrite a stored pause, blocker, or completion. Use `session/cancel` to
pause during an admitted round. Either operator pause advances the Goal
reference by one, retaining its ID and all consumed rounds; old pause events
still replay with their original revision. Reopening never starts new work.
`/goal resume` is explicit and skips rounds already consumed.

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
