package acp

import (
	"context"
	"encoding/json"
	"testing"

	"github.com/phodal/pero/harness/go/harness"
)

func TestPublishesContextUsageFromTheDeclaredWindow(t *testing.T) {
	h, err := harness.Boot(t.Context(), harness.Options{AdapterProviders: []string{"fixture"}, Adapter: harness.AdapterFunc(func(context.Context, harness.GenerateRequest, func(harness.StreamChunk) error) (harness.Completion, error) {
		return harness.Completion{Finish: harness.FinishStop}, nil
	})})
	if err != nil {
		t.Fatal(err)
	}
	defer func() { h.Dispose(context.Background()); h.Drain(context.Background()) }()
	disk, err := harness.NewJSONLSessionPersistence(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	server, err := NewServer(Options{Harness: h, Persistence: disk, Provider: "fixture", Model: "selected"})
	if err != nil {
		t.Fatal(err)
	}
	sink := make(updateSink, 4)
	server.writer = &wireWriter{encoder: json.NewEncoder(sink)}
	defer server.closeAll(context.Background())
	id, err := server.newSession(t.Context(), NewSessionParams{CWD: t.TempDir()})
	if err != nil {
		t.Fatal(err)
	}
	select {
	case raw := <-sink:
		t.Fatalf("new session published usage before a window was declared: %s", raw)
	default:
	}
	server.mu.Lock()
	record := server.sessions[id]
	server.mu.Unlock()
	if _, err := record.agent.Session().Append("user/message", harness.Message{Role: harness.RoleUser, Content: []harness.ContentBlock{{Type: harness.BlockText, Text: "hello context"}}}); err != nil {
		t.Fatal(err)
	}
	server.modelCapacity = 1_000
	server.publishContextUsage(record)
	select {
	case raw := <-sink:
		var wire struct {
			Method string
			Params struct {
				Update struct {
					Kind string `json:"sessionUpdate"`
					Used int    `json:"used"`
					Size int    `json:"size"`
				}
			}
		}
		if err := json.Unmarshal(raw, &wire); err != nil {
			t.Fatal(err)
		}
		if wire.Method != "session/update" || wire.Params.Update.Kind != "usage_update" || wire.Params.Update.Size != 1_000 || wire.Params.Update.Used <= 0 {
			t.Fatalf("usage update = %+v", wire)
		}
	default:
		t.Fatal("expected a context usage update")
	}
	server.modelCapacity = 0
	server.publishContextUsage(record)
	select {
	case raw := <-sink:
		t.Fatalf("published usage without a window: %s", raw)
	default:
	}
}
