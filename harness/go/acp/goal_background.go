package acp

import (
	"context"
	"encoding/json"
	"strings"

	"github.com/phodal/pero/harness/go/harness"
)

const goalBackgroundCapability = "pero.goalBackground"

type goalBackgroundKey struct{}

// One Serve request owns this reply. A durable delegated Goal can acknowledge
// early while the existing request goroutine retains admission and cancellation.
type goalBackgroundReply struct {
	id        json.RawMessage
	sessionID string
	sent      bool
	human     *goalHumanPrompt // guarded by the owning record.goalHumanMu
}

func goalBackgroundRequested(ctx context.Context) bool {
	reply, _ := ctx.Value(goalBackgroundKey{}).(*goalBackgroundReply)
	return reply != nil && reply.sessionID != ""
}

func (s *Server) acknowledgeGoalBackground(ctx context.Context, record *activeSession) error {
	reply, _ := ctx.Value(goalBackgroundKey{}).(*goalBackgroundReply)
	if reply == nil || reply.sessionID == "" {
		return nil
	}
	if err := ctx.Err(); err != nil {
		return err
	}
	record.mu.Lock()
	if record.cancelRequested || record.closing {
		record.mu.Unlock()
		return context.Canceled
	}
	err := s.writer.write(response{JSONRPC: "2.0", ID: reply.id, Result: map[string]any{
		"stopReason": "end_turn",
		"_meta":      map[string]bool{goalBackgroundCapability: true},
	}})
	reply.sent = err == nil
	if err == nil {
		// The driver does not enter a round until this pointer is installed.
		record.goalBackground = reply
	}
	record.mu.Unlock()
	return err
}

func (s *Server) finishGoalBackground(reply *goalBackgroundReply, result any, failure *rpcError) {
	params := map[string]any{"sessionId": reply.sessionID, "requestId": reply.id}
	if failure != nil {
		params["errorCode"] = failure.Code
	} else {
		params["result"] = result
	}
	_ = s.writer.write(map[string]any{
		"jsonrpc": "2.0", "method": "_pero/goal/background_finished", "params": params,
	})
}

// A human follow-up is an ordinary text turn, not permission to alter the
// Goal. Its journal entry survives the live ACP reply and is only replayed
// by a later explicit prompt.
type goalHumanPrompt struct {
	ctx   context.Context
	entry goalHumanEntry
	done  chan goalHumanResult
}

type goalHumanResult struct {
	stop string
	err  error
}

func (record *activeSession) offerGoalHuman(ctx context.Context, b *goalBackgroundReply, params PromptParams) (*goalHumanPrompt, error) {
	record.goalHumanMu.Lock()
	defer record.goalHumanMu.Unlock()
	record.mu.Lock()
	open := record.goalBackground == b && !record.cancelRequested && !record.closing
	record.mu.Unlock()
	if !open {
		return nil, invalidError("the background Goal no longer accepts a human follow-up")
	}
	session := record.agent.Session()

	if len(params.Prompt) != 1 || params.Prompt[0].Type != "text" {
		return nil, invalidError("a background Goal follow-up requires one ordinary text block")
	}
	text := strings.TrimSpace(params.Prompt[0].Text)
	if text == "" || strings.HasPrefix(text, "/") {
		return nil, invalidError("a background Goal follow-up requires nonempty text, not a command")
	}
	if b.human != nil || pendingGoalHuman(session).ID != "" {
		return nil, invalidError("the background Goal already has a human follow-up")
	}
	id, err := randomSessionID()
	if err != nil {
		return nil, err
	}
	entry := goalHumanEntry{Owner: session.Header().ID, ID: string(id), Text: params.Prompt[0].Text}
	if err := recordGoalHuman(ctx, session, goalHumanQueued, entry); err != nil {
		return nil, err
	}
	human := &goalHumanPrompt{ctx: ctx, entry: entry, done: make(chan goalHumanResult, 1)}
	b.human = human
	return human, nil
}

func (p *goalHumanPrompt) wait(ctx context.Context) (string, error) {
	select {
	case result := <-p.done:
		return result.stop, result.err
	case <-ctx.Done():
		return "cancelled", nil
	}
}

// Only the original driver admits a pending human turn, at a round boundary.
// Therefore the human request and the next automatic round cannot compete
// for the Agent's queue, and the Goal's existing slot still owns cancellation.
func (s *Server) runGoalHuman(ctx context.Context, record *activeSession, finish bool) bool {
	record.goalHumanMu.Lock()
	record.mu.Lock()
	background := record.goalBackground
	if finish {
		record.goalBackground = nil
	}
	if background == nil || background.human == nil {
		record.mu.Unlock()
		record.goalHumanMu.Unlock()
		return true
	}
	human := background.human
	record.mu.Unlock()
	record.goalHumanMu.Unlock()

	humanCtx, cancel := context.WithCancel(human.ctx)
	unbind := context.AfterFunc(ctx, cancel)
	defer unbind()
	defer cancel()
	if ctx.Err() != nil {
		cancel()
	}
	result := s.executeGoalHuman(humanCtx, record.agent, human.entry)
	record.goalHumanMu.Lock()
	background.human = nil
	record.goalHumanMu.Unlock()
	human.done <- result
	return result.err == nil && result.stop == "end_turn"
}

// Use the normal Agent turn, retaining the stable staged message ID and the
// original no-Goal-authority semantics. The live and recovered paths share it.
func (s *Server) executeGoalHuman(ctx context.Context, agent *harness.Agent, entry goalHumanEntry) goalHumanResult {
	if ctx.Err() != nil {
		return goalHumanResult{stop: "cancelled"}
	}
	turn, err := agent.Prompt(ctx, entry.message())
	if err == nil && s.scientificReviewer != nil {
		err = s.scientificReviewer.AfterTurn(ctx, agent, turn)
	}
	if err == nil && s.waitForSubagentTree {
		turn, err = s.settleSubagentTree(ctx, agent, turn)
	}
	switch {
	case ctx.Err() != nil:
		_ = agent.WhenIdle(context.WithoutCancel(ctx))
		return goalHumanResult{stop: "cancelled"}
	case harness.ProviderFailureFromError(err).Code == harness.RequestBudgetExhaustedCode:
		return goalHumanResult{stop: "max_turn_requests"}
	case err != nil:
		return goalHumanResult{err: err}
	default:
		return goalHumanResult{stop: promptStopReason(turn.Reason)}
	}
}
