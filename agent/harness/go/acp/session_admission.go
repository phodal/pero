package acp

import (
	"context"
	"encoding/json"
	"errors"
	"path/filepath"
	"sync"

	"github.com/phodal/pero/harness/go/harness"
)

func (s *Server) newSession(ctx context.Context, params NewSessionParams) (harness.SessionID, error) {
	done, err := s.beginSessionOperation(ctx)
	if err != nil {
		return "", err
	}
	defer done()
	// Persist the physical workspace for new sessions so a transient alias
	// does not become the session's durable identity. Validate the exact path
	// we will use for both the session and its MCP clients.
	if filepath.IsAbs(params.CWD) {
		if canonical, err := filepath.EvalSymlinks(params.CWD); err == nil {
			params.CWD = canonical
		}
	}
	if err := s.checkWorkingDirectory(params.CWD); err != nil {
		return "", err
	}
	if len(params.AdditionalDirectories) > 0 {
		return "", invalidError("additionalDirectories is not supported")
	}
	servers, err := s.decodeSessionMCPServers(params.MCPServers, params.CWD)
	if err != nil {
		return "", err
	}
	id, err := randomSessionID()
	if err != nil {
		return "", err
	}
	if err := s.observeMCPServers(servers, id, params.Meta); err != nil {
		return "", err
	}
	configure, err := s.configureSessionTools(servers, params.Meta.AppToolLoading)
	if err != nil {
		return "", err
	}
	agent, err := s.h.Agents().Create(ctx, harness.AgentOptions{
		ID: id, CWD: params.CWD, Provider: s.provider, Model: s.model, MaxSteps: s.maxSteps, Compaction: s.compaction,
		ToolResultPruner: s.toolResultPruner,
		Configure:        configure,
	})
	if err != nil {
		return "", err
	}
	if _, err := agent.Session().Append("session/acp-controller", map[string]any{"version": 1, "requiresClientMCP": len(servers) != 0}); err != nil {
		s.retireAgent(agent)
		return "", err
	}
	if err := ensureAutoReview(agent); err != nil {
		s.retireAgent(agent)
		return "", err
	}
	if err := s.activate(ctx, agent); err != nil {
		s.retireAgent(agent)
		return "", err
	}
	s.publishSessionUsage(id)
	return id, nil
}

func (s *Server) activate(ctx context.Context, agent *harness.Agent) error {
	return s.activateWithPolicy(ctx, agent, nil, true)
}

func (s *Server) activateWithPolicy(ctx context.Context, agent *harness.Agent, attached func() error, resumeInbox bool) (resultErr error) {
	done, err := s.beginSessionOperation(ctx)
	if err != nil {
		return err
	}
	defer done()
	record := newActiveSession(agent)
	s.mu.Lock()
	if s.closing || s.sessions[agent.ID()] != nil || s.retiring[agent] != nil {
		s.mu.Unlock()
		return invalidError("session admission unavailable: " + string(agent.ID()))
	}
	prepared, err := s.h.Agents().RegisterCleanup(agent, func(context.Context) error { return s.finishSession(record) })
	if err != nil {
		s.mu.Unlock()
		return err
	}
	s.retiring[agent] = record
	s.mu.Unlock()
	committed := false
	defer func() {
		prepared()
		if !committed {
			s.requestRecordClose(record)
		}
	}()
	record.detachStore = attached
	if attached == nil {
		detachStore, err := s.persistence.Attach(ctx, agent.Session())
		if err != nil && (!errors.Is(err, harness.ErrSessionDurabilityAttached) || !agent.Session().DurabilityAttached()) {
			return err
		}
		if err == nil {
			record.detachStore = detachStore
		}
	}
	if err := reconcileGoalHuman(agent, ctx); err != nil {
		return err
	}
	record.detachEvent = agent.Session().Subscribe(func(event harness.Event) { s.projectLive(record, event) })
	s.mu.Lock()
	current, live := s.h.Agents().Get(agent.ID())
	if s.closing || !live || current != agent || s.sessions[agent.ID()] != nil || ctx.Err() != nil {
		s.mu.Unlock()
		return invalidError("session retired before publication: " + string(agent.ID()))
	}
	s.sessions[agent.ID()] = record
	delete(s.closedSessions, agent.ID())
	delete(s.retiring, agent)
	s.mu.Unlock()
	if resumeInbox {
		if err := agent.ResumeDurableInbox(); err != nil {
			return err
		}
	}
	committed = true
	return s.advertiseSessionCommands(agent)
}

func (s *Server) closeSession(ctx context.Context, id harness.SessionID) error {
	s.mu.Lock()
	record := s.sessions[id]
	if record == nil {
		record = s.closedSessions[id]
	}
	s.mu.Unlock()
	if record == nil {
		return invalidError("unknown session: " + string(id))
	}
	s.requestRecordClose(record)
	return waitRecordClose(ctx, record)
}

func (s *Server) checkCommandAgent(agentID string) error {
	if agentID == "" {
		return invalidError("agentId must not be empty")
	}
	_, err := s.currentRecord(harness.SessionID(agentID))
	return err
}

func (s *Server) beginCommand(agentID string) (func(), error) {
	_, finish, err := s.beginCommandRecord(agentID)
	return finish, err
}

func (s *Server) beginCommandRecord(agentID string) (*activeSession, func(), error) {
	if agentID == "" {
		return nil, nil, invalidError("agentId must not be empty")
	}
	record, err := s.currentRecord(harness.SessionID(agentID))
	if err != nil {
		return nil, nil, err
	}
	record.mu.Lock()
	if record.closing {
		record.mu.Unlock()
		return nil, nil, invalidError("session is closing: " + agentID)
	}
	if record.modelChanging {
		record.mu.Unlock()
		return nil, nil, invalidError("session model is changing: " + agentID)
	}
	if record.commandActive == 0 {
		record.commandsIdle = make(chan struct{})
	}
	record.commandActive++
	record.mu.Unlock()
	var once sync.Once
	return record, func() {
		once.Do(func() {
			record.mu.Lock()
			record.commandActive--
			if record.commandActive == 0 {
				close(record.commandsIdle)
			}
			record.mu.Unlock()
		})
	}, nil
}

func waitForACPCommands(ctx context.Context, idle <-chan struct{}) error {
	select {
	case <-idle:
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

func (s *Server) resumeSession(ctx context.Context, params ResumeSessionParams) error {
	if params.Meta.QuietLoad != nil && *params.Meta.QuietLoad != 1 {
		return invalidError("unsupported quiet load revision")
	}
	done, err := s.beginSessionOperation(ctx)
	if err != nil {
		return err
	}
	defer done()
	if err := s.checkWorkingDirectory(params.CWD); err != nil {
		return err
	}
	id := harness.SessionID(params.SessionID)
	s.mu.Lock()
	_, active := s.sessions[id]
	_, activating := s.activating[id]
	if !active && !activating {
		s.activating[id] = struct{}{}
	}
	s.mu.Unlock()
	if active || activating {
		return invalidError("session is already active: " + params.SessionID)
	}
	if _, globallyActive := s.h.Agents().Get(id); globallyActive {
		s.mu.Lock()
		delete(s.activating, id)
		s.mu.Unlock()
		return invalidError("session is already active: " + params.SessionID)
	}
	defer func() {
		s.mu.Lock()
		delete(s.activating, id)
		s.mu.Unlock()
	}()
	session, err := s.persistence.Load(ctx, id)
	if err != nil {
		return invalidError("session is not resumable: " + params.SessionID)
	}
	if !sameDirectory(session.Header().CWD, params.CWD) {
		return invalidError("session cwd does not match: " + params.CWD)
	}
	if err := checkMCPResumeRequirements(session.Events(), len(params.MCPServers) > 0); err != nil {
		return err
	}
	if err := s.checkRestoredModel(ctx, session, params.Meta.QuietLoad != nil); err != nil {
		return err
	}
	servers, err := s.decodeSessionMCPServers(params.MCPServers, params.CWD)
	if err != nil {
		return err
	}
	if err := s.observeMCPServers(servers, id, params.Meta); err != nil {
		return err
	}
	configure, err := s.configureSessionTools(servers, params.Meta.AppToolLoading)
	if err != nil {
		return err
	}
	agent, err := s.h.Agents().Resume(ctx, session, harness.AgentOptions{
		Provider: s.provider, Model: s.model, MaxSteps: s.maxSteps, Compaction: s.compaction, ToolResultPruner: s.toolResultPruner,
		Configure: configure,
	})
	if err != nil {
		return err
	}
	if _, err := agent.Session().Append("session/acp-controller", map[string]any{"version": 1, "requiresClientMCP": len(servers) != 0}); err != nil {
		s.retireAgent(agent)
		return err
	}
	if err := ensureAutoReview(agent); err != nil {
		s.retireAgent(agent)
		return err
	}
	if err := s.activateWithPolicy(ctx, agent, nil, params.Meta.QuietLoad == nil); err != nil {
		s.retireAgent(agent)
		return err
	}
	s.publishSessionUsage(id)
	return nil
}

// checkMCPResumeRequirements interprets only the latest controller receipt.
// Presence is not configuration equivalence: current ACP callers still own the
// explicitly supplied server configuration. No endpoints or secrets are stored.
func checkMCPResumeRequirements(events []harness.Event, supplied bool) error {
	for index := len(events) - 1; index >= 0; index-- {
		if events[index].Type != "session/acp-controller" {
			continue
		}
		var receipt struct {
			Version           *int  `json:"version"`
			RequiresClientMCP *bool `json:"requiresClientMCP"`
		}
		if err := json.Unmarshal(events[index].Data, &receipt); err != nil || receipt.Version == nil || *receipt.Version != 1 || receipt.RequiresClientMCP == nil {
			return invalidError("session ACP controller requirements are unreadable or unsupported; resume refused")
		}
		if *receipt.RequiresClientMCP && !supplied {
			return invalidError("session requires client-provided MCP servers; resend mcpServers to resume")
		}
		return nil
	}
	return nil // Sessions predating controller receipts retain their existing contract.
}

func (s *Server) checkWorkingDirectory(cwd string) error {
	if err := validateCWD(cwd); err != nil {
		return err
	}
	// Native workspace roots are stored in physical form. Admit the same form so a
	// macOS /tmp or /var alias is not compared as a different directory.
	physical := cwd
	if canonical, err := filepath.EvalSymlinks(cwd); err == nil {
		physical = canonical
	}
	if s.validateWorkingDirectory != nil {
		if err := s.validateWorkingDirectory(physical); err != nil {
			return invalidError("session working directory is unavailable: " + err.Error())
		}
	}
	return nil
}

func validateCWD(cwd string) error {
	if cwd == "" || !filepath.IsAbs(cwd) {
		return invalidError("cwd must be an absolute path: " + cwd)
	}
	return nil
}

func sameDirectory(left, right string) bool {
	leftReal, leftErr := filepath.EvalSymlinks(left)
	rightReal, rightErr := filepath.EvalSymlinks(right)
	if leftErr == nil && rightErr == nil {
		return leftReal == rightReal
	}
	return filepath.Clean(left) == filepath.Clean(right)
}
