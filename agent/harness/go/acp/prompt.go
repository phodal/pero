package acp

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"strings"

	"github.com/phodal/pero/harness/go/harness"
)

const turnReceiptCapability = "pero.turnReceipt"

func (s *Server) prompt(ctx context.Context, params PromptParams) (string, error) {
	if raw, present := params.Meta[turnReceiptCapability]; present {
		var receipt struct {
			ID string `json:"id"`
		}
		decoder := json.NewDecoder(bytes.NewReader(raw))
		decoder.DisallowUnknownFields()
		if err := decoder.Decode(&receipt); err != nil || !validTurnReceiptID(receipt.ID) {
			return "", invalidError("invalid Pero turn receipt ID")
		}
		ctx = harness.WithPromptReceiptID(ctx, receipt.ID)
	}
	record, err := s.currentRecord(harness.SessionID(params.SessionID))
	if err != nil {
		return "", err
	}
	record.mu.Lock()
	if record.closing {
		record.mu.Unlock()
		return "", invalidError("session is closing: " + params.SessionID)
	}
	if record.inflight || record.modelChanging {
		if record.goalBackground != nil && !record.cancelRequested && goalBackgroundRequested(ctx) {
			background := record.goalBackground
			record.mu.Unlock()
			followup, err := record.offerGoalHuman(ctx, background, params)
			if err != nil {
				return "", err
			}
			return followup.wait(ctx)
		}
		record.mu.Unlock()
		return "", invalidError("session already has an active prompt: " + params.SessionID)
	}
	// The prompt owns cancellation from admission through settlement, including
	// the interval before the Agent has installed its active-turn canceler.
	promptCtx, cancel := context.WithCancel(ctx)
	record.inflight = true
	record.promptCancel = cancel
	record.cancelRequested = false
	record.goalHumanCancelErr = nil
	record.mu.Unlock()
	defer cancel()
	var content []harness.ContentBlock
	var promptErr error
	var result harness.TurnResult
	var cleanup func()
	// New/load and setting acknowledgements already publish the durable state.
	// Publish its first transition before returning this turn to the client.
	awaitingTeamUse := s.teamBoard != nil && record.agent.Parent() == nil && !record.agent.Session().HasModelRequest()
	manualReview := false
	manualGoal := false
	var grant *goalDelegation
	if s.goal && len(params.Prompt) > 0 && params.Prompt[0].Type == "text" {
		if command, matched := harness.ParseCommand(params.Prompt[0].Text); matched && command.Name == "goal" {
			manualGoal = true
			if !params.singleGoalInput() {
				promptErr = invalidError("/goal expects one text block and no attachments")
			} else if action, instructions, _ := strings.Cut(strings.TrimSpace(command.RawInput), " "); action == "delegate" {
				instructions = strings.TrimSpace(instructions)
				if !s.goalAvailable(record.agent) || record.agent.Parent() != nil || instructions == "" || len(instructions) > 4096 {
					promptErr = invalidError("/goal delegate requires a durable native root and one instruction up to 4096 bytes")
				} else {
					grant = &goalDelegation{}
					content = []harness.ContentBlock{{Type: harness.BlockText, Text: instructions}}
					manualGoal = false
				}
			} else {
				result.Reason, promptErr = s.runGoalCommand(promptCtx, record, command.RawInput)
			}
		}
	}
	if s.scientificReviewer != nil && len(params.Prompt) > 0 && params.Prompt[0].Type == "text" {
		line := params.Prompt[0].Text
		if parsed, matched := harness.ParseCommand(line); matched && parsed.Name == "review" {
			manualReview = true
			// Host may append App Use workflow text after the user's command.
			// Review freezes retained session evidence; these extra text blocks
			// neither change the command nor become new evidence for this review.
			for _, block := range params.Prompt[1:] {
				if block.Type != "text" {
					promptErr = invalidError("/review reads retained conversation evidence. Remove attachments and run /review again; submit new evidence in a normal message first.")
					break
				}
			}
			if promptErr == nil {
				var text string
				text, promptErr = s.scientificReviewer.Command(promptCtx, record.agent, line)
				if promptErr == nil && text != "" {
					_, promptErr = record.agent.Session().Append("scientific-review/display", struct {
						Text string `json:"text"`
					}{Text: text})
				}
				if promptErr == nil {
					promptErr = record.agent.Session().Flush(promptCtx)
				}
				if promptErr == nil {
					var options []any
					options, promptErr = s.configOptions(record.agent)
					if promptErr == nil {
						promptErr = s.writer.write(map[string]any{"jsonrpc": "2.0", "method": "session/update", "params": map[string]any{
							"sessionId": record.agent.ID(), "update": map[string]any{"sessionUpdate": "config_option_update", "configOptions": options},
						}})
					}
				}
			}
		}
	}
	if promptErr == nil && !manualReview && !manualGoal && grant == nil {
		content, promptErr = promptBlocks(promptCtx, s.h.Attachments(), params.Prompt)
	}
	if promptErr == nil && !manualReview && !manualGoal {
		message := harness.Message{Role: harness.RoleUser, Content: content}
		// Only a new ordinary prompt wakes an unstarted Goal follow-up.
		// Status, configuration and session restore never do so.
		if s.goal && grant == nil && len(content) != 0 &&
			!strings.HasPrefix(strings.TrimSpace(content[0].Text), "/") {
			if pending := pendingGoalHuman(record.agent.Session()); pending.ID != "" {
				recovered := s.executeGoalHuman(promptCtx, record.agent, pending)
				promptErr = recovered.err
			}
		}
		if promptErr == nil && s.preparePrompt != nil {
			var id harness.SessionID
			id, promptErr = randomSessionID()
			if promptErr == nil {
				message.ID = string(id)
				cleanup, promptErr = s.preparePrompt(promptCtx, record.agent, &message)
			}
		}
		if promptErr == nil {
			if grant != nil {
				var id harness.SessionID
				id, promptErr = randomSessionID()
				grant.promptID, message.ID = string(id), string(id)
			}
			if promptErr == nil {
				if grant != nil {
					record.mu.Lock()
					record.goalDelegation = grant
					record.mu.Unlock()
				}
				result, promptErr = record.agent.Prompt(promptCtx, message)
				if grant != nil {
					record.mu.Lock()
					record.goalDelegation = nil
					record.mu.Unlock()
				}
			}
			delegatedTurn := result
			for attempt := 1; promptErr == nil && promptCtx.Err() == nil && result.Reason == harness.FinishMaxTokens && attempt <= s.outputLimitRecoveries; attempt++ {
				source, _ := json.Marshal(struct {
					Kind    string `json:"kind"`
					Attempt int    `json:"attempt"`
					Turn    int    `json:"previous_turn"`
				}{"acp/output-limit-recovery", attempt, result.Turn})
				if _, promptErr = record.agent.Session().Append("acp/output-limit-recovery", json.RawMessage(source)); promptErr != nil {
					break
				}
				result, promptErr = record.agent.PromptFollowup(promptCtx, harness.Message{Role: harness.RoleUser, Source: source, Content: []harness.ContentBlock{{Type: harness.BlockText, Text: "The previous turn reached its output token limit. Incomplete tool calls were discarded and did not write files. Inspect the current files before continuing the original task. Use smaller complete operations: write a minimal working skeleton, then fill it with focused incremental edits. Do not resend the same large file or replay incomplete arguments. Preserve the original requirements and verify the completed artifacts."}}})
			}
			if promptErr == nil && s.scientificReviewer != nil {
				promptErr = s.scientificReviewer.AfterTurn(promptCtx, record.agent, result)
			}
			if promptErr == nil && grant != nil && result.Turn == delegatedTurn.Turn {
				result, promptErr = s.settleDelegatedGoal(promptCtx, record, grant, result)
			}
			if promptErr == nil && s.waitForSubagentTree {
				result, promptErr = s.settleSubagentTree(promptCtx, record.agent, result)
			}
		}
		// Prompt can return as soon as its context is canceled. Retain the ACP
		// slot until the worker has stopped, so the next turn cannot overlap it.
		if promptCtx.Err() != nil {
			promptErr = errors.Join(promptErr, record.agent.WhenIdle(context.WithoutCancel(ctx)))
		}
	}
	// Finish native staging before reopening the ACP prompt slot. A subsequent
	// prompt must not race cleanup of an earlier rejected/cancelled candidate.
	if cleanup != nil {
		cleanup()
	}
	if awaitingTeamUse && record.agent.Session().HasModelRequest() {
		options, err := s.configOptions(record.agent)
		if err == nil {
			err = s.writer.write(map[string]any{"jsonrpc": "2.0", "method": "session/update", "params": map[string]any{
				"sessionId": record.agent.ID(), "update": map[string]any{"sessionUpdate": "config_option_update", "configOptions": options},
			}})
		}
		if err != nil {
			promptErr = errors.Join(promptErr, err)
		}
	}
	record.mu.Lock()
	cancelled := record.cancelRequested
	cancelErr := record.goalHumanCancelErr
	record.inflight = false
	record.promptCancel = nil
	record.mu.Unlock()
	if cancelled {
		return "cancelled", cancelErr
	}
	s.publishContextUsage(record)
	if promptErr != nil {
		// The native Session retains the budget failure. ACP represents this
		// expected execution limit as a stop reason, not a transport failure.
		if harness.ProviderFailureFromError(promptErr).Code == harness.RequestBudgetExhaustedCode {
			return "max_turn_requests", nil
		}
		return "", promptErr
	}
	if s.sessionTitles && !manualReview && !manualGoal {
		record.agent.StartSessionTitle(result.Turn)
	}
	return promptStopReason(result.Reason), nil
}

// The root can become idle before a child sends its completion notice.
// Session event projection writes client updates synchronously, so joining
// the root again after the children also joins their resulting wire output.
func (s *Server) settleSubagentTree(ctx context.Context, agent *harness.Agent, result harness.TurnResult) (harness.TurnResult, error) {
	registry := s.h.Subagents()
	if registry == nil {
		return result, nil
	}
	session := agent.Session()
	for {
		if err := ctx.Err(); err != nil {
			return result, err
		}
		if err := agent.WhenIdle(ctx); err != nil {
			return result, err
		}
		before := session.LastEventSeq()
		if _, err := registry.WaitForChildren(ctx, agent); err != nil {
			return result, err
		}
		if agent.Status() == harness.AgentIdle && before == session.LastEventSeq() {
			break
		}
	}
	if agent.CurrentTurn() != result.Turn {
		events := session.Events()
		for i := len(events) - 1; i >= 0; i-- {
			if events[i].Type != "turn/end" || events[i].IsOpaque() {
				continue
			}
			var end struct {
				Turn   int                `json:"turn"`
				Reason harness.FinishKind `json:"reason"`
				Error  string             `json:"error"`
			}
			if err := json.Unmarshal(events[i].Data, &end); err != nil {
				return result, err
			}
			if end.Turn > result.Turn {
				result.Turn, result.Reason = end.Turn, end.Reason
				if end.Error != "" {
					return result, errors.New(end.Error)
				}
			}
			break
		}
	}
	return result, s.writer.currentError()
}

func validTurnReceiptID(id string) bool {
	if len(id) == 0 || len(id) > 64 {
		return false
	}
	for _, c := range id {
		if !(c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' || c == '-' || c == '_') {
			return false
		}
	}
	return true
}

func promptStopReason(reason harness.FinishKind) string {
	switch reason {
	case harness.FinishMaxTokens:
		return "max_tokens"
	case harness.FinishRefusal:
		return "refusal"
	default:
		return "end_turn"
	}
}
