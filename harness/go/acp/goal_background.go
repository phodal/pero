package acp

import (
	"context"
	"encoding/json"
)

const goalBackgroundCapability = "pero.goalBackground"

type goalBackgroundKey struct{}

// One Serve request owns this reply. A durable delegated Goal can acknowledge
// early while the existing request goroutine retains admission and cancellation.
type goalBackgroundReply struct {
	id        json.RawMessage
	sessionID string
	sent      bool
}

func (s *Server) acknowledgeGoalBackground(ctx context.Context) error {
	reply, _ := ctx.Value(goalBackgroundKey{}).(*goalBackgroundReply)
	if reply == nil || reply.sessionID == "" {
		return nil
	}
	if err := ctx.Err(); err != nil {
		return err
	}
	err := s.writer.write(response{JSONRPC: "2.0", ID: reply.id, Result: map[string]any{
		"stopReason": "end_turn",
		"_meta":      map[string]bool{goalBackgroundCapability: true},
	}})
	reply.sent = err == nil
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
