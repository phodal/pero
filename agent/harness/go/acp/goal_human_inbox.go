package acp

import (
	"context"
	"encoding/json"

	"github.com/phodal/pero/harness/go/harness"
)

const goalHumanQueued = "pero/goal/human-queued"
const goalHumanWithdrawn = "pero/goal/human-withdrawn"

type goalHumanEntry struct {
	Owner harness.SessionID `json:"owner"`
	ID    string            `json:"id"`
	Text  string            `json:"text,omitempty"`
}

func (e goalHumanEntry) message() harness.Message {
	source, _ := json.Marshal(struct {
		Kind  string            `json:"kind"`
		Owner harness.SessionID `json:"deferredUserOwner"`
	}{"user", e.Owner})
	return harness.Message{ID: e.ID, Role: harness.RoleUser, Source: source,
		Content: []harness.ContentBlock{{Type: harness.BlockText, Text: e.Text}}}
}

// Only this session's own queued input is executable. A fork may inherit
// the log for inspection, never the parent's unstarted request.
func pendingGoalHuman(session *harness.Session) goalHumanEntry {
	var pending goalHumanEntry
	owner := session.Header().ID
	for _, event := range session.Events() {
		switch event.Type {
		case goalHumanQueued, goalHumanWithdrawn:
			var entry goalHumanEntry
			if json.Unmarshal(event.Data, &entry) != nil || entry.Owner != owner || entry.ID == "" {
				continue
			}
			if event.Type == goalHumanQueued {
				pending = entry
			} else if entry.ID == pending.ID {
				pending = goalHumanEntry{}
			}
		case "step/start", "agent/deferred-user-discarded":
			var step struct {
				DeferredUser string `json:"deferredUser"`
			}
			if pending.ID != "" && json.Unmarshal(event.Data, &step) == nil && step.DeferredUser == pending.ID {
				pending = goalHumanEntry{}
			}
		}
	}
	return pending
}

func recordGoalHuman(ctx context.Context, session *harness.Session, kind string, entry goalHumanEntry) error {
	if _, err := session.Append(kind, entry); err != nil {
		return err
	}
	return session.Flush(ctx)
}

// A crash between ordinary queue insertion and claim can leave a second
// durable representation. The staged entry owns replay, so remove the
// transient admission copy before any automatic inbox wake (also on forks).
func reconcileGoalHuman(agent *harness.Agent, ctx context.Context) error {
	for _, message := range agent.PendingDurableInbox(harness.InboxNextTurn) {
		if message.DeferredUserOwner() != "" {
			if err := agent.EditUserInbox(ctx, message.ID, nil, true); err != nil {
				return err
			}
		}
	}
	return nil
}

// Only an operator's session/cancel withdraws pending input. Transport
// shutdown/agent retirement leaves it parked for an explicit prompt.
func (r *activeSession) requestPromptCancellation() context.CancelFunc {
	r.goalHumanMu.Lock()
	defer r.goalHumanMu.Unlock()
	r.mu.Lock()
	r.cancelRequested = true
	cancel := r.promptCancel
	r.mu.Unlock()
	if pending := pendingGoalHuman(r.agent.Session()); pending.ID != "" {
		pending.Text = ""
		err := recordGoalHuman(context.Background(), r.agent.Session(), goalHumanWithdrawn, pending)
		r.mu.Lock()
		r.goalHumanCancelErr = err
		r.mu.Unlock()
	}
	return cancel
}
