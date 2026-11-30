package acp

import (
	"context"
	"encoding/json"
	"errors"

	"github.com/phodal/pero/harness/go/harness"
	"github.com/phodal/pero/harness/go/team"
)

const teamBoardCapability = "pero.teamBoard"
const teamBoardMethod = "_pero/team/board"
const teamTaskDetailCapability = "pero.teamTaskDetail"
const teamBoardChanged = "_pero/team/board_changed"

func (s *Server) projectTeamChange(root harness.SessionID, event harness.Event) {
	revision, ok := team.ChangeRevision(root, event)
	if !ok || revision > maxJSONSafeInteger {
		return
	}
	s.mu.Lock()
	negotiated, writer := s.teamBoardLive, s.writer
	s.mu.Unlock()
	if negotiated && writer != nil {
		_ = writer.write(map[string]any{
			"jsonrpc": "2.0", "method": teamBoardChanged,
			"params": map[string]any{"sessionId": root, "revision": revision},
		})
	}
}

func (s *Server) teamBoardRequest(raw json.RawMessage) (any, *rpcError) {
	if s.teamBoard == nil {
		return nil, invalid("Agent Teams are not available")
	}
	var params struct {
		SessionParams
		Task *struct {
			ID       team.TaskID `json:"id"`
			Revision uint64      `json:"revision"`
		} `json:"task,omitempty"`
	}
	if err := decodeParams(raw, &params); err != nil {
		return nil, invalid(err.Error())
	}
	record, finish, err := s.beginCommandRecord(params.SessionID)
	if err != nil {
		return nil, classify(err)
	}
	defer finish()
	var projection any
	if params.Task == nil {
		projection, err = s.teamBoard.Snapshot(record.agent)
	} else {
		projection, err = s.teamBoard.Detail(record.agent, team.TaskRef{ID: params.Task.ID, Revision: params.Task.Revision})
	}
	if errors.Is(err, team.ErrDisabled) || errors.Is(err, team.ErrForbidden) {
		return nil, invalid("Agent Teams are only available on an eligible root session")
	}
	if err != nil {
		return nil, classify(err)
	}
	return projection, nil
}

func (s *Server) teamConfig(agent *harness.Agent) (map[string]any, error) {
	if s.teamBoard == nil {
		return nil, nil
	}
	enabled, err := s.teamBoard.Mode(agent)
	if errors.Is(err, team.ErrDisabled) || errors.Is(err, team.ErrForbidden) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	current := "off"
	if enabled {
		current = "on"
	}
	return map[string]any{
		"id": "team", "name": "Agent Teams", "category": "team", "type": "select",
		"currentValue": current,
		"_meta":        map[string]bool{"pero.confirmTeamDisable": agent.Session().HasModelRequest()},
		"options": []any{
			map[string]any{"value": "off", "name": "Off", "description": "Hide shared task tools and retain the board."},
			map[string]any{"value": "on", "name": "On", "description": "Share the root session's task board with its agents."},
		},
	}, nil
}

func (s *Server) setTeamOption(ctx context.Context, record *activeSession, value string) (any, *rpcError) {
	if s.teamBoard == nil || (value != "off" && value != "on") {
		return nil, invalid("Agent Teams setting is not advertised")
	}
	finish, denied := s.beginIdleConfig(record, "Agent Teams may only change while the session is idle")
	if denied != nil {
		return nil, denied
	}
	defer finish()
	if err := s.teamBoard.SetEnabled(ctx, record.agent, value == "on"); err != nil {
		if errors.Is(err, team.ErrForbidden) || errors.Is(err, team.ErrDisabled) {
			return nil, invalid("Agent Teams is only available on an eligible root session")
		}
		return nil, classify(err)
	}
	options, err := s.configOptions(record.agent)
	if err != nil {
		return nil, classify(err)
	}
	return map[string]any{"configOptions": options}, nil
}
