package httpapi

import (
	"bytes"
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"

	"github.com/phodal/pero/server/internal/capabilitywire"
	"github.com/phodal/pero/server/internal/store"
)

func TestNegotiateCapabilityCorpusVersion(t *testing.T) {
	root := protocolRepoRoot(t)
	raw, err := os.ReadFile(filepath.Join(root, "protocol/fixtures/protocol-ready/corpus.json"))
	if err != nil {
		t.Fatal(err)
	}
	var corpus struct {
		Project     string   `json:"project"`
		RemoteAllow []string `json:"remoteAllow"`
		Version     []struct {
			ID              string `json:"id"`
			ProtocolVersion any    `json:"protocolVersion"`
			Capability      string `json:"capability"`
			Operation       string `json:"operation"`
			Outcome         string `json:"outcome"`
		} `json:"version"`
	}
	if err := json.Unmarshal(raw, &corpus); err != nil {
		t.Fatal(err)
	}
	known := capabilitywire.RemoteKnown(capabilitywire.DefaultRemoteAllow)
	if len(known) != len(corpus.RemoteAllow) {
		t.Fatalf("remote allow %d known %d", len(corpus.RemoteAllow), len(known))
	}
	for _, id := range corpus.RemoteAllow {
		capability, operation, ok := capabilitywire.RemoteAllowPair(id)
		if !ok || !known[[2]string{capability, operation}] {
			t.Fatalf("remote allow %s", id)
		}
		if !containsString(capabilitywire.DefaultRemoteAllow, id) {
			t.Fatalf("default remote allow missing %s", id)
		}
	}

	api := &API{}
	mux := http.NewServeMux()
	api.registerClients(mux)
	serve := func(body []byte) (int, map[string]any) {
		t.Helper()
		req := httptest.NewRequest(http.MethodPost, "/api/client/v1/capabilities/negotiate", bytes.NewReader(body))
		req.Header.Set("Content-Type", "application/json")
		req = req.WithContext(context.WithValue(req.Context(), clientContextKey{}, &store.Client{
			ID: "browser", Name: "Browser", Role: "client", Projects: []string{corpus.Project},
		}))
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)
		var payload map[string]any
		if err := json.Unmarshal(rec.Body.Bytes(), &payload); err != nil {
			t.Fatalf("decode: %v body %s", err, rec.Body.Bytes())
		}
		return rec.Code, payload
	}

	for _, item := range corpus.Version {
		body, _ := json.Marshal(map[string]any{
			"protocolVersion": item.ProtocolVersion,
			"capability":      item.Capability,
			"operation":       item.Operation,
			"declaredHost":    []string{item.Capability},
			"advertised":      true,
		})
		_, payload := serve(body)
		wire := "accepted"
		if payload["outcome"] != "accepted" {
			code, _ := payload["code"].(string)
			wire = code
		} else if payload["grant"] != false {
			t.Fatalf("%s grant", item.ID)
		}
		if got := mapWireOutcome(wire); got != item.Outcome {
			t.Fatalf("%s: wire %s → %s want %s", item.ID, wire, got, item.Outcome)
		}
	}

	missing, _ := json.Marshal(map[string]any{
		"capability": "paper", "operation": "read", "declaredHost": []string{"paper"}, "advertised": true,
	})
	_, payload := serve(missing)
	if payload["code"] != "missing_version" {
		t.Fatalf("missing version %v", payload)
	}

	localOnly, _ := json.Marshal(map[string]any{
		"protocolVersion": 1, "capability": "agent", "operation": "start",
		"declaredHost": []string{"agent"}, "advertised": true,
	})
	_, payload = serve(localOnly)
	if payload["code"] != "unknown_operation" {
		t.Fatalf("notRemote %v", payload)
	}
}

func mapWireOutcome(wire string) string {
	switch wire {
	case "accepted":
		return "ready"
	case "missing_version", "version_mismatch":
		return "incompatible"
	default:
		return "unsupported"
	}
}

func containsString(items []string, want string) bool {
	for _, item := range items {
		if item == want {
			return true
		}
	}
	return false
}
