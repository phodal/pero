package acp

import (
	"context"
	"encoding/json"
	"errors"
	"reflect"
	"testing"

	"github.com/phodal/pero/harness/go/harness"
	point "github.com/phodal/pero/harness/go/runtime"
)

func TestGoalHumanInboxPreStep(t *testing.T) {
	for _, reject := range []bool{false, true} {
		name := "error keeps original pending"
		if reject {
			name = "policy rejection withdraws"
		}
		t.Run(name, func(t *testing.T) {
			var requests []string
			adapter := harness.AdapterFunc(func(_ context.Context, request harness.GenerateRequest, _ func(harness.StreamChunk) error) (harness.Completion, error) {
				requests = append(requests, request.Messages[len(request.Messages)-1].Content[0].Text)
				return harness.Completion{Finish: harness.FinishStop, Message: harness.Message{
					Role: harness.RoleAssistant, Content: []harness.ContentBlock{{Type: harness.BlockText, Text: "received"}},
				}}, nil
			})
			ctx := t.Context()
			s := newGoalTestServer(t, ctx, t.TempDir(), adapter, false, 0)
			id, err := s.newSession(ctx, NewSessionParams{CWD: t.TempDir()})
			if err != nil {
				t.Fatal(err)
			}
			r, err := s.currentRecord(id)
			if err != nil {
				t.Fatal(err)
			}
			if _, err := r.agent.Session().Append(goalDefined, goalDefinition{ID: "goal-fixture", Objective: "Hold a Goal", Limit: 2}); err != nil {
				t.Fatal(err)
			}
			// A live transport has already accepted this precise queued message.
			entry := goalHumanEntry{Owner: id, ID: "queued-operator-message", Text: "first"}
			if err := recordGoalHuman(ctx, r.agent.Session(), goalHumanQueued, entry); err != nil {
				t.Fatal(err)
			}
			before := errors.New("pre-step fixture failure")
			rejected := "pre-step policy rejected"
			attempts := 0
			definition := point.Define(point.Descriptor{ID: "fixture/goal-human-inbox"}, point.DecodeJSON[struct{}],
				func(run *point.Run, _ struct{}) (point.Dispose, error) {
					_, err := s.h.Hooks().PreStep.Use(run, func(_ context.Context, in harness.StepInput, next point.Next[harness.StepInput]) (harness.StepInput, error) {
						if len(in.Messages) == 0 || in.Messages[0].ID != entry.ID {
							return next(in)
						}
						attempts++
						if attempts == 1 {
							if reject {
								in.Reject, in.RejectReason = true, rejected
								return in, nil
							}
							return in, before
						}
						return next(in)
					})
					return nil, err
				})
			instance, err := s.h.Runtime().Mount(nil, "fixture/goal-human-inbox", definition, nil)
			if err != nil {
				t.Fatal(err)
			}
			if err := instance.WaitStable(ctx); err != nil || instance.Snapshot().State != point.Active {
				t.Fatalf("fixture failed to activate: %v", err)
			}
			result := s.executeGoalHuman(ctx, r.agent, entry)
			if result.err == nil || (!reject && !errors.Is(result.err, before)) || (reject && result.err.Error() != rejected) {
				t.Fatalf("first settlement = %+v", result)
			}
			if len(requests) != 0 || r.agent.Session().HasModelRequest() {
				t.Fatal("pre-step failure reached provider")
			}
			pending := pendingGoalHuman(r.agent.Session()).ID
			if (!reject && pending != entry.ID) || (reject && pending != "") {
				t.Fatalf("unexpected pending identity: %q", pending)
			}
			send := func(text string) {
				t.Helper()
				stop, err := s.prompt(ctx, PromptParams{SessionID: string(id), Prompt: []PromptContent{{Type: "text", Text: text}}})
				if stop != "end_turn" || err != nil {
					t.Fatalf("%q: %q %v", text, stop, err)
				}
			}
			send("/goal status")
			if len(requests) != 0 {
				t.Fatal("status woke the pending input")
			}
			send("second")
			want := []string{"first", "second"}
			if reject {
				want = []string{"second"}
			}
			if !reflect.DeepEqual(requests, want) {
				t.Fatalf("provider requests: %v, want %v", requests, want)
			}
			if pendingGoalHuman(r.agent.Session()).ID != "" {
				t.Fatal("settled ID is still pending")
			}
			n := 0
			for _, event := range r.agent.Session().Events() {
				var message harness.Message
				if event.Type == "user/message" && json.Unmarshal(event.Data, &message) == nil && message.ID == entry.ID {
					n++
				}
			}
			if (reject && n != 0) || (!reject && n != 1) {
				t.Fatalf("canonical admissions for %q: %d", entry.ID, n)
			}
		})
	}
}

func TestGoalHumanInboxRestoredTransferAndFork(t *testing.T) {
	ctx := t.Context()
	var requests []string
	adapter := harness.AdapterFunc(func(_ context.Context, request harness.GenerateRequest, _ func(harness.StreamChunk) error) (harness.Completion, error) {
		requests = append(requests, request.Messages[len(request.Messages)-1].Content[0].Text)
		return harness.Completion{Finish: harness.FinishStop, Message: harness.Message{
			Role: harness.RoleAssistant, Content: []harness.ContentBlock{{Type: harness.BlockText, Text: "received"}},
		}}, nil
	})
	s := newGoalTestServer(t, ctx, t.TempDir(), adapter, false, 0)
	cwd := t.TempDir()
	parent := harness.NewSession("goal-parent", cwd)
	entry := goalHumanEntry{Owner: parent.Header().ID, ID: "known-id", Text: "staged before claim"}
	if err := recordGoalHuman(ctx, parent, goalHumanQueued, entry); err != nil {
		t.Fatal(err)
	}
	inbox, err := harness.NewDurableInbox(parent)
	if err != nil {
		t.Fatal(err)
	}
	if inserted, err := inbox.Append(harness.InboxNextTurn, entry.message()); !inserted || err != nil {
		t.Fatalf("record ordinary admission copy: %v, %v", inserted, err)
	}
	anchor := parent.LastEventSeq()
	fork, err := parent.ForkPublic("goal-child", &anchor)
	if err != nil {
		t.Fatal(err)
	}
	for _, session := range []*harness.Session{parent, fork} {
		detach, err := s.persistence.Attach(ctx, session)
		if err != nil {
			t.Fatal(err)
		}
		if err := detach(); err != nil {
			t.Fatal(err)
		}
	}
	for _, id := range []harness.SessionID{fork.Header().ID, parent.Header().ID} {
		if err := s.resumeSession(ctx, ResumeSessionParams{SessionID: string(id), CWD: cwd}); err != nil {
			t.Fatal(err)
		}
		record, err := s.currentRecord(id)
		if err != nil {
			t.Fatal(err)
		}
		if pending := record.agent.PendingDurableInbox(harness.InboxNextTurn); len(pending) != 0 {
			t.Fatalf("transient copy leaked into live inbox %q: %v", id, pending)
		}
		if record.agent.Session().HasModelRequest() {
			t.Fatalf("resume woke a queued message in %q", id)
		}
		stop, err := s.prompt(ctx, PromptParams{SessionID: string(id), Prompt: []PromptContent{{Type: "text", Text: string(id)}}})
		if stop != "end_turn" || err != nil {
			t.Fatalf("%q: %q %v", id, stop, err)
		}
	}
	if !reflect.DeepEqual(requests, []string{"goal-child", "staged before claim", "goal-parent"}) {
		t.Fatalf("unexpected request ordering: %v", requests)
	}
}
