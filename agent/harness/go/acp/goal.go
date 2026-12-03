package acp

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"strconv"
	"strings"

	"github.com/phodal/pero/harness/go/harness"
	harnesssession "github.com/phodal/pero/harness/go/session"
)

const (
	goalDefined       = "pero/goal/defined"
	goalEdited        = "pero/goal/edited"
	goalAdmitted      = "pero/goal/admitted"
	goalStopped       = "pero/goal/stopped"
	goalCleared       = "pero/goal/cleared"
	goalMaxRounds     = 10
	goalRoundLimit    = "round-limit"
	goalMaxTokens     = "max-tokens"
	goalProviderError = "provider-error"
)

type goalDefinition struct {
	ID        string `json:"id"`
	Revision  int    `json:"revision,omitempty"`
	Objective string `json:"objective"`
	Limit     int    `json:"limit"`
}

type goalRef struct {
	GoalID   string `json:"goalId"`
	Revision int    `json:"revision,omitempty"`
}

func (r goalRef) normalized() goalRef {
	if r.Revision == 0 {
		r.Revision = 1 // journals written before revisions
	}
	return r
}

func (r goalRef) String() string { return fmt.Sprintf("%s@%d", r.GoalID, r.Revision) }

func (g goalDefinition) ref() goalRef {
	return (goalRef{g.ID, g.Revision}).normalized()
}

func (g goalDefinition) valid() bool {
	return g.ID != "" && g.Limit > 0 && g.Limit <= goalMaxRounds && g.Objective != "" && len(g.Objective) <= 4096
}

type goalRound struct {
	goalRef
	Number    int    `json:"number"`
	MessageID string `json:"messageId"`
}

type goalStop struct {
	goalRef
	Reason       string         `json:"reason"`
	By           goalStopSource `json:"by,omitempty"`
	Detail       string         `json:"detail,omitempty"`
	NextRevision int            `json:"nextRevision,omitempty"`
}

type goalStopSource string

const (
	goalStopDriver   goalStopSource = "driver"
	goalStopOperator goalStopSource = "operator"
	goalStopModel    goalStopSource = "model"
)

type goalState struct {
	goalDefinition
	Rounds     int
	Stop       string
	StopBy     goalStopSource
	StopDetail string
}

// edit changes the definition in place without refunding rounds, reopening a
// completed goal or activating the driver. Raising a cap preserves any stop
// until the next explicit operator resume actually admits a round.
func (g *goalState) edit(next goalDefinition) bool {
	if g.ID == "" || next.ID != g.ID || next.Revision != g.ref().Revision+1 || !next.valid() ||
		next.Limit < g.Rounds || (next.Limit == g.Limit && next.Objective == g.Objective) {
		return false
	}
	g.goalDefinition = next
	return true
}

// clearRef advances the current revision without changing the Goal identity.
func (g goalState) clearRef() goalRef {
	ref := g.ref()
	ref.Revision++
	return ref
}

// A provider interruption removes automatic authority, not the active Goal.
func (g goalState) interruptedByProvider() bool {
	return g.Stop == goalMaxTokens || g.Stop == goalProviderError
}

// An operator pause advances the Goal reference without changing its
// definition or consuming a round. Older stop events retain their revision.
func (g *goalState) applyStop(stop goalStop) bool {
	if g.ID == "" || stop.goalRef.normalized() != g.ref() {
		return false
	}
	if stop.NextRevision != 0 {
		if stop.NextRevision != g.ref().Revision+1 || stop.Reason != string(goalPaused) ||
			stop.By != goalStopOperator || (g.Stop != "" && !g.interruptedByProvider()) {
			return false
		}
		g.Revision = stop.NextRevision
	}
	g.Stop, g.StopBy, g.StopDetail = stop.Reason, stop.By, stop.Detail
	return true
}

// foldGoal is session intent and consumed rounds only. There is no persisted
// permission to start work; only the current explicit command owns that.
func foldGoal(events []harness.Event) goalState {
	var state goalState
	for i, event := range events {
		switch event.Type {
		case goalDefined:
			var goal goalDefinition
			if json.Unmarshal(event.Data, &goal) == nil && goal.valid() && goal.ref().Revision == 1 {
				state = goalState{goalDefinition: goal}
			}
		case goalEdited:
			var next goalDefinition
			if json.Unmarshal(event.Data, &next) == nil {
				state.edit(next)
			}
		case goalAdmitted:
			var round goalRound
			if state.ID == "" || json.Unmarshal(event.Data, &round) != nil || round.goalRef.normalized() != state.ref() ||
				round.Number != state.Rounds+1 || round.Number > state.Limit || round.MessageID == "" {
				continue
			}
			// An anchored fork can cut between the admission fact and its
			// matching message. A fact without that message is not a round.
			for _, next := range events[i+1:] {
				if next.Type != "user/message" {
					break
				}
				var message harness.Message
				if json.Unmarshal(next.Data, &message) == nil && message.ID == round.MessageID {
					state.Rounds++
					state.Stop, state.StopBy, state.StopDetail = "", "", ""
					break
				}
			}
		case goalCleared:
			var ref goalRef
			if state.ID != "" && json.Unmarshal(event.Data, &ref) == nil && ref == state.clearRef() {
				state = goalState{}
			}
		case goalStopped:
			var stop goalStop
			if json.Unmarshal(event.Data, &stop) == nil {
				state.applyStop(stop)
			}
		}
	}
	return state
}

// A stopped or exhausted Goal remains current until explicitly completed.
func (g goalState) canCreate() bool {
	return g.ID == "" || g.Stop == string(goalCompleted)
}

func (g goalState) canRun() bool {
	return g.ID != "" && g.Rounds < g.Limit && g.Stop != string(goalCompleted)
}

// The optional ACP metadata marks the length of the user-supplied prefix,
// including explicit context selections. It does not grant Goal authority.
const hostPromptContextCapability = "pero.hostPromptContext"

func (p PromptParams) singleGoalInput() bool {
	raw, hasHostContext := p.Meta[hostPromptContextCapability]
	if !hasHostContext {
		return len(p.Prompt) == 1
	}
	var userBlocks int
	if json.Unmarshal(raw, &userBlocks) != nil || userBlocks != 1 {
		return false
	}
	// All automatically assembled layers are text, never an attachment.
	for _, block := range p.Prompt[1:] {
		if block.Type != "text" {
			return false
		}
	}
	return true
}

func (s *Server) goalAvailable(agent *harness.Agent) bool {
	return s.goal && !agent.IsExternal() && s.preparePrompt == nil && agent.Session().DurabilityAttached()
}

func (s *Server) runGoalCommand(ctx context.Context, record *activeSession, input string) (harness.FinishKind, error) {
	agent := record.agent
	session := agent.Session()
	if !s.goalAvailable(agent) {
		return "", invalidError("/goal requires a durable native ACP session without specialized prompt preparation")
	}
	input = strings.TrimSpace(input)
	action, args, _ := strings.Cut(input, " ")
	state := foldGoal(session.Events())
	switch action {
	case "start":
		limitText, objective, _ := strings.Cut(strings.TrimSpace(args), " ")
		limit, err := strconv.Atoi(limitText)
		objective = strings.TrimSpace(objective)
		if err != nil || limit < 1 || limit > goalMaxRounds || objective == "" || len(objective) > 4096 {
			return "", invalidError("usage: /goal start <1-10 rounds> <objective up to 4096 bytes>")
		}
		if !state.canCreate() {
			return "", invalidError("complete the existing Goal before creating another")
		}
		id, err := randomSessionID()
		if err != nil {
			return "", err
		}
		state = goalState{goalDefinition: goalDefinition{ID: string(id), Revision: 1, Objective: objective, Limit: limit}}
		if _, err := session.Append(goalDefined, state.goalDefinition); err != nil {
			return "", err
		}
		if err := session.Flush(ctx); err != nil {
			return "", err
		}
	case "edit":
		ref, replacement, _ := strings.Cut(strings.TrimSpace(args), " ")
		limitText, objective, _ := strings.Cut(strings.TrimSpace(replacement), " ")
		if state.ID == "" || ref != state.ref().String() {
			return "", invalidError("stale or missing Goal reference; use /goal status for the current reference")
		}
		next := state.goalDefinition
		next.Revision = state.ref().Revision + 1
		if limitText != "-" {
			limit, err := strconv.Atoi(limitText)
			if err != nil {
				return "", invalidError("usage: /goal edit <id@revision> <1-10 rounds or -> [objective]")
			}
			next.Limit = limit
		}
		if objective = strings.TrimSpace(objective); objective != "" {
			next.Objective = objective
		}
		if !state.edit(next) {
			return "", invalidError("Goal edit must change the objective or cap; cap must be 1-10 and not below consumed rounds, and the objective must fit in 4096 bytes")
		}
		if _, err := session.Append(goalEdited, next); err != nil {
			return "", err
		}
		if err := session.Flush(ctx); err != nil {
			return "", err
		}
		return harness.FinishStop, s.showGoalStatus(record, state)
	case "clear":
		if args != "" {
			return "", invalidError("/goal clear does not take arguments")
		}
		if state.ID == "" {
			return harness.FinishStop, s.showGoalMessage(record, "No goal to clear.")
		}
		if _, err := session.Append(goalCleared, state.clearRef()); err != nil {
			return "", err
		}
		if err := session.Flush(ctx); err != nil {
			return "", err
		}
		return harness.FinishStop, s.showGoalMessage(record, "Goal cleared.")
	case "resume", "status", "complete", "pause":
		if args != "" {
			return "", invalidError("/goal " + action + " does not take arguments")
		}
		if state.ID == "" {
			return "", invalidError("no goal in this session")
		}
		if action == "status" || action == "resume" && !state.canRun() {
			return harness.FinishStop, s.showGoalStatus(record, state)
		}
		if action == "pause" {
			return harness.FinishStop, s.stopGoal(ctx, record, state.ref(), goalStop{
				Reason: string(goalPaused), By: goalStopOperator, NextRevision: state.ref().Revision + 1,
			})
		}
		if action == "complete" {
			return harness.FinishStop, s.stopGoal(ctx, record, state.ref(), goalStop{Reason: string(goalCompleted), By: goalStopOperator})
		}
	default:
		return "", invalidError("usage: /goal start <rounds> <objective> | /goal edit <id@revision> <rounds or -> [objective] | /goal pause | /goal resume | /goal status | /goal complete | /goal clear | /goal delegate <instruction>")
	}
	return s.runGoalRounds(ctx, record, state)
}

func (s *Server) runGoalRounds(ctx context.Context, record *activeSession, state goalState) (_ harness.FinishKind, resultErr error) {
	agent := record.agent
	session := agent.Session()
	owner := harness.NewOwnedFollowupOwner("pero-goal")
	control := &goalRoundControl{owner: owner, ref: state.ref()}
	record.mu.Lock()
	record.goalRound = control
	record.mu.Unlock()
	defer func() {
		record.mu.Lock()
		record.goalRound = nil
		record.mu.Unlock()
	}()
	settleDecision := func(ctx context.Context, decision goalDecisionArgs) error {
		return s.stopGoal(ctx, record, state.ref(), goalStop{Reason: string(decision.Outcome), By: goalStopModel, Detail: decision.BlockedReason})
	}
	showWrapup := func(ctx context.Context, decision goalDecisionArgs) error {
		saved, err := control.checkpointWrapup(ctx, session, decision)
		if err != nil {
			return err
		}
		return s.showGoalStatus(record, saved)
	}
	var cancelledRound int
	defer func() {
		settleCtx := context.WithoutCancel(ctx)
		_ = owner.BeginRetire(ctx).Drain(settleCtx)
		if cancelledRound == 0 {
			return
		}
		// A queued-but-not-admitted attempt consumes no round and cannot
		// change the Goal. Inspect receipts only after the owned turn retires.
		events := session.Events()
		current := foldGoal(events)
		if current.ref() != state.ref() || current.Rounds != cancelledRound || current.Stop != "" {
			return
		}
		// Stop can interrupt the closing explanation, not an accepted
		// terminal decision with an exact successful tool receipt.
		if decision := control.settledDecision(events); decision.Wrapup {
			resultErr = errors.Join(resultErr, showWrapup(settleCtx, decision))
			return
		}
		record.mu.Lock()
		operatorStop := record.cancelRequested && !record.closing
		record.mu.Unlock()
		if operatorStop {
			resultErr = errors.Join(resultErr, s.stopGoal(settleCtx, record, state.ref(),
				goalStop{Reason: string(goalPaused), By: goalStopOperator, NextRevision: state.ref().Revision + 1}))
		}
	}()
	source, _ := json.Marshal(struct {
		Kind string `json:"kind"`
		goalRef
	}{"pero-goal", state.ref()})
	for expected := state.Rounds; expected < state.Limit; expected++ {
		if !s.runGoalHuman(ctx, record, false) {
			return harness.FinishStop, ctx.Err()
		}
		if err := agent.WhenIdle(ctx); err != nil {
			return harness.FinishAborted, err
		}
		// Join only this Agent's progressing delegation tree before reserving
		// another round. Owned admission below still checks root idleness and
		// the exact Goal revision and round; cancellation disarms this driver.
		if descendants := s.h.Subagents(); descendants != nil {
			if _, err := descendants.WaitForChildren(ctx, agent); err != nil {
				return harness.FinishAborted, err
			}
		}
		if err := ctx.Err(); err != nil {
			return harness.FinishAborted, err
		}
		matches := func(current goalState) bool {
			return current.ref() == state.ref() && current.Rounds == expected && current.canRun()
		}
		control.reset(expected + 1)
		message := harness.Message{
			Role: harness.RoleUser, Source: source,
			Content: []harness.ContentBlock{{Type: harness.BlockText, Text: fmt.Sprintf(
				"Goal round %d/%d. The operator's objective is %q. Continue from the retained conversation and current workspace; verify actual progress. Report the evidence or blocker. Use pero_goal_stop to end automatic rounds when the objective is complete, operator input is needed, or the same blocker persists and the Goal has reached round %d. Include blocked_reason when reporting a blocker.",
				expected+1, state.Limit, state.Objective, s.goalBlockAfterRounds)}},
		}
		receipt, queued, err := agent.TryFollowupOwnedContext(ctx, message, harness.FollowupAdmission{
			Producer: "pero-goal", Lifetime: ctx,
			Check: func(_ context.Context, _ harness.Message) (bool, error) {
				return matches(foldGoal(session.Events())), nil
			},
			Commit: func(commitCtx context.Context, admitted harness.Message, commit func(uint64, []harnesssession.AdmissionFact) error) (bool, error) {
				events := session.Events()
				if !matches(foldGoal(events)) {
					return false, nil
				}
				fact := harnesssession.AdmissionFact{Type: goalAdmitted, Value: goalRound{state.ref(), expected + 1, admitted.ID}}
				if err := commit(uint64(len(events)), []harnesssession.AdmissionFact{fact}); err != nil {
					return false, err
				}
				return true, session.Flush(commitCtx)
			},
		}, owner)
		if err != nil {
			return "", err
		}
		if !queued {
			return harness.FinishStop, s.stopGoal(ctx, record, state.ref(), goalStop{Reason: "busy", By: goalStopDriver})
		}
		outcome, err := receipt.Wait(ctx)
		if ctx.Err() != nil && (err != nil || outcome.Err != nil) {
			cancelledRound = expected + 1
			return harness.FinishAborted, ctx.Err()
		}
		if err != nil {
			return harness.FinishAborted, err
		}
		// An accepted terminal update remains terminal even if its one
		// closing reply is truncated or the provider fails after the receipt.
		if decision := control.settledDecision(session.Events()); decision.Wrapup {
			stopErr := showWrapup(context.WithoutCancel(ctx), decision)
			return outcome.Turn.Reason, errors.Join(outcome.Err, stopErr)
		}
		if outcome.Err != nil {
			stop := "error"
			failure := harness.ProviderFailureFromError(outcome.Err)
			switch {
			case failure.Code == harness.RequestBudgetExhaustedCode:
				stop = "request-budget"
			case failure.Status >= 400:
				stop = goalProviderError
			}
			return outcome.Turn.Reason, errors.Join(outcome.Err, s.stopGoal(ctx, record, state.ref(), goalStop{Reason: stop, By: goalStopDriver}))
		}
		if s.scientificReviewer != nil {
			if err := s.scientificReviewer.AfterTurn(ctx, agent, outcome.Turn); err != nil {
				return outcome.Turn.Reason, errors.Join(err, s.stopGoal(ctx, record, state.ref(), goalStop{Reason: "error", By: goalStopDriver}))
			}
		}
		switch outcome.Turn.Reason {
		case harness.FinishStop:
			// Only a normally settled round can stop by model decision or
			// lead to another automatic round.
			if decision := control.settledDecision(session.Events()); decision.Outcome != "" {
				return harness.FinishStop, settleDecision(ctx, decision)
			}
		case harness.FinishRefusal:
			return harness.FinishRefusal, s.stopGoal(ctx, record, state.ref(), goalStop{Reason: "refusal", By: goalStopDriver})
		case harness.FinishMaxTokens:
			return harness.FinishMaxTokens, s.stopGoal(ctx, record, state.ref(), goalStop{Reason: goalMaxTokens, By: goalStopDriver})
		default:
			return outcome.Turn.Reason, s.stopGoal(ctx, record, state.ref(), goalStop{Reason: "interrupted", By: goalStopDriver})
		}
	}
	return harness.FinishStop, s.stopGoal(ctx, record, state.ref(), goalStop{Reason: goalRoundLimit, By: goalStopDriver})
}

func (s *Server) stopGoal(ctx context.Context, record *activeSession, ref goalRef, stop goalStop) error {
	state, err := recordGoalStop(ctx, record.agent.Session(), ref, stop)
	if err != nil {
		return err
	}
	return s.showGoalStatus(record, state)
}

func recordGoalStop(ctx context.Context, session *harness.Session, ref goalRef, stop goalStop) (goalState, error) {
	state := foldGoal(session.Events())
	if state.ref() != ref {
		return state, invalidError("Goal revision changed before settlement")
	}
	stop.goalRef = ref
	next := state
	if !next.applyStop(stop) {
		return state, invalidError("cannot pause a Goal that is not active")
	}
	if _, err := session.Append(goalStopped, stop); err != nil {
		return state, err
	}
	if err := session.Flush(ctx); err != nil {
		return state, err
	}
	return next, nil
}

func (s *Server) showGoalStatus(record *activeSession, state goalState) error {
	reason := state.Stop
	if reason == "" {
		reason = "awaiting explicit resume"
		if state.Rounds == state.Limit {
			reason = goalRoundLimit
		}
	}
	if state.StopBy == goalStopModel {
		reason += " by model"
	} else if state.StopBy == goalStopOperator && state.Stop == string(goalPaused) {
		reason += " by operator"
	}
	text := fmt.Sprintf("Goal: %s\nRounds: %d/%d (%s)", state.Objective, state.Rounds, state.Limit, reason)
	text += "\nRef: " + state.ref().String()
	if state.StopDetail != "" {
		text += "\nBlocker: " + state.StopDetail
	}
	return s.showGoalMessage(record, text)
}

func (s *Server) showGoalMessage(record *activeSession, text string) error {
	return s.writer.write(map[string]any{"jsonrpc": "2.0", "method": "session/update", "params": map[string]any{
		"sessionId": record.agent.ID(), "update": map[string]any{"sessionUpdate": "agent_message_chunk", "content": map[string]any{"type": "text", "text": text}},
	}})
}
