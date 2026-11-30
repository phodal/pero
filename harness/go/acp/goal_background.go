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
	human     *goalHumanPrompt // guarded by the owning record.mu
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
// Goal. It is pending only in this live ACP request until Agent.Prompt admits
// it normally, and it has its own correlated response.
type goalHumanPrompt struct {
	ctx  context.Context
	text string
	done chan goalHumanResult
}

type goalHumanResult struct {
	stop string
	err  error
}

func (b *goalBackgroundReply) offer(ctx context.Context, params PromptParams) (*goalHumanPrompt, error) {
	if len(params.Prompt) != 1 || params.Prompt[0].Type != "text" {
		return nil, invalidError("a background Goal follow-up requires one ordinary text block")
	}
	text := strings.TrimSpace(params.Prompt[0].Text)
	if text == "" || strings.HasPrefix(text, "/") {
		return nil, invalidError("a background Goal follow-up requires nonempty text, not a command")
	}
	if b.human != nil {
		return nil, invalidError("the background Goal already has a human follow-up")
	}
	human := &goalHumanPrompt{ctx: ctx, text: params.Prompt[0].Text, done: make(chan goalHumanResult, 1)}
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
	record.mu.Lock()
	background := record.goalBackground
	if finish {
		record.goalBackground = nil
	}
	if background == nil || background.human == nil {
		record.mu.Unlock()
		return true
	}
	human := background.human
	record.mu.Unlock()

	humanCtx, cancel := context.WithCancel(human.ctx)
	unbind := context.AfterFunc(ctx, cancel)
	defer unbind()
	defer cancel()
	var result goalHumanResult
	if ctx.Err() != nil || humanCtx.Err() != nil {
		result.stop = "cancelled"
	} else {
		turn, err := record.agent.Prompt(humanCtx, harness.Message{Role: harness.RoleUser, Content: []harness.ContentBlock{
			{Type: harness.BlockText, Text: human.text},
		}})
		if err == nil && s.scientificReviewer != nil {
			err = s.scientificReviewer.AfterTurn(humanCtx, record.agent, turn)
		}
		if err == nil && s.waitForSubagentTree {
			turn, err = s.settleSubagentTree(humanCtx, record.agent, turn)
		}
		switch {
		case ctx.Err() != nil || humanCtx.Err() != nil:
			_ = record.agent.WhenIdle(context.WithoutCancel(ctx))
			result.stop = "cancelled"
		case harness.ProviderFailureFromError(err).Code == harness.RequestBudgetExhaustedCode:
			result.stop = "max_turn_requests"
		case err != nil:
			result.err = err
		default:
			result.stop = promptStopReason(turn.Reason)
		}
	}
	record.mu.Lock()
	background.human = nil
	record.mu.Unlock()
	human.done <- result
	return result.err == nil && result.stop == "end_turn"
}
