package acp

import (
	"context"

	"github.com/phodal/pero/harness/go/harness"
)

// publishContextUsage tells the client how full the model window is.
// Codex already sends this. The native agent has the same measurement, but
// nothing forwarded it, so the composer hid the context control.
func (s *Server) publishContextUsage(record *activeSession) {
	if s == nil || s.writer == nil || s.writer.encoder == nil || record == nil || record.agent == nil {
		return
	}
	size := s.contextWindow(record.agent)
	if size <= 0 {
		return
	}
	measured, err := (harness.TokenMeter{}).Measure(record.agent.Session())
	if err != nil {
		return
	}
	used := measured.TotalTokens
	if used < 0 {
		used = 0
	}
	_ = s.writer.write(map[string]any{"jsonrpc": "2.0", "method": "session/update", "params": map[string]any{
		"sessionId": record.agent.ID(),
		"update": map[string]any{
			"sessionUpdate": "usage_update",
			"used":          used,
			"size":          size,
		},
	}})
}

func (s *Server) publishSessionUsage(id harness.SessionID) {
	s.mu.Lock()
	record := s.sessions[id]
	s.mu.Unlock()
	s.publishContextUsage(record)
}

func (s *Server) contextWindow(agent *harness.Agent) int {
	if recorded, ok, err := agent.Session().RequestContext(); err == nil && ok && recorded.ContextWindow > 0 {
		return recorded.ContextWindow
	}
	if s.modelCapacity > 0 {
		return s.modelCapacity
	}
	selection := agent.ModelSelection()
	provider, model := selection.Provider, selection.Model
	if provider == "" {
		provider = s.provider
	}
	if model == "" {
		model = s.model
	}
	if s.h == nil || provider == "" || model == "" {
		return 0
	}
	info, err := s.h.Providers().ResolveModelInfo(context.Background(), provider, model)
	if err != nil || info.ContextWindow <= 0 {
		return 0
	}
	return info.ContextWindow
}
