package httpapi_test

import (
	"bufio"
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"testing"
	"time"

	"github.com/phodal/pero/server/internal/httpapi"
	"github.com/phodal/pero/server/internal/store"
)

type notebookFixture struct {
	configPath string
	origin     string
	id         string
	bindings   *httpapi.SharedNotebooks
	client     *http.Client
}

func startNotebookFixture(t *testing.T) *notebookFixture {
	t.Helper()
	root, err := filepath.Abs("../../..")
	if err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 4*time.Minute)
	t.Cleanup(cancel)
	home := t.TempDir()
	const secret = "notebook-fixture-token"
	cmd := exec.CommandContext(ctx, "python3.12", filepath.Join(root, "apps/notebook/backend/server.py"))
	cmd.Env = append(os.Environ(), "PERO_APP_DATA="+home, "PERO_APP_TOKEN="+secret,
		"PYTHONPATH="+filepath.Join(root, "packages/source-extraction/python"))
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		t.Fatal(err)
	}
	var stderr bytes.Buffer
	cmd.Stderr = &stderr
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { cancel(); _ = cmd.Wait() })
	var startup struct{ Port int }
	scanner := bufio.NewScanner(stdout)
	if !scanner.Scan() || json.Unmarshal(scanner.Bytes(), &startup) != nil || startup.Port < 1 {
		cancel()
		t.Fatalf("Notebook owner did not start (stdout: %q)", scanner.Text())
	}
	fixture := &notebookFixture{origin: fmt.Sprintf("http://127.0.0.1:%d", startup.Port),
		client: &http.Client{Timeout: 5 * time.Second}}
	entry := fixture.post(t, "/api/entries", map[string]any{"document": notebookDocument("Original notebook")}, 201)
	fixture.id = entry["id"].(string)
	tokenPath, configPath := filepath.Join(home, "owner.token"), filepath.Join(home, "bindings.json")
	if err := os.WriteFile(tokenPath, []byte(secret), 0600); err != nil {
		t.Fatal(err)
	}
	config, _ := json.Marshal(map[string]any{"lab": map[string]string{
		"entry_id": fixture.id, "origin": fixture.origin, "token_file": tokenPath,
	}})
	if err := os.WriteFile(configPath, config, 0600); err != nil {
		t.Fatal(err)
	}
	fixture.configPath = configPath
	fixture.rebind(t, "https://example.test")
	return fixture
}

func (f *notebookFixture) rebind(t *testing.T, origin string) {
	t.Helper()
	bindings, err := httpapi.LoadSharedNotebooks(f.configPath, origin)
	if err != nil {
		t.Fatal(err)
	}
	f.bindings = bindings
}

func notebookDocument(title string) map[string]any {
	return map[string]any{"schemaVersion": 1, "title": title, "content": map[string]any{
		"type": "doc", "content": []any{map[string]any{
			"type": "paragraph", "attrs": map[string]any{"blockId": "note"},
		}},
	}}
}

func (f *notebookFixture) post(t *testing.T, path string, body any, want int) map[string]any {
	t.Helper()
	data, err := json.Marshal(body)
	if err != nil {
		t.Fatal(err)
	}
	req, err := http.NewRequest("POST", f.origin+path, bytes.NewReader(data))
	if err != nil {
		t.Fatal(err)
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("X-Pero-App-Token", "notebook-fixture-token")
	resp, err := f.client.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	defer resp.Body.Close()
	var out map[string]any
	if err := json.NewDecoder(resp.Body).Decode(&out); err != nil {
		t.Fatal(err)
	}
	if resp.StatusCode != want {
		t.Fatalf("Notebook %s: status %d want %d: %v", path, resp.StatusCode, want, out)
	}
	return out
}

type notebookImpactFixture struct {
	Entry    string `json:"entryId"`
	Finding  string `json:"findingId"`
	Revision int    `json:"revision"`
	Claim    string `json:"claim"`
}

func exerciseDatasetFinding(t *testing.T, notebook *notebookFixture, server *httptest.Server,
	publisher, reader, outsider string, first, wrong store.RunRef, next store.DatasetVersion) notebookImpactFixture {
	t.Helper()
	type page struct {
		Entry    string `json:"entryId"`
		Findings []struct {
			ID       string
			Revision int
			Claim    string
			Title    string
			Reviews  []map[string]any
		}
	}
	const update = "/api/client/v1/projects/lab/dataset-finding-impact"
	const save = "/api/client/v1/projects/lab/app-resources/notebook/findings"
	scope := map[string]any{"dataset": "public", "version": next}
	input := map[string]any{"expectedEntry": notebook.id, "baseRevision": 1,
		"requestId": "4eb8429a-a800-4c20-b15c-2e9892247bf6", "claim": "The pinned CSV has two rows.", "limitations": "Counts are not scientific validation.",
		"datasetRun": map[string]any{"dataset": "public", "version": "v1", "run": wrong}}
	request(t, server, "POST", save, publisher, input, "", 404)
	input["datasetRun"] = map[string]any{"dataset": "public", "version": "v1", "run": first}
	pinned := parse[notebookImpactFixture](t, request(t, server, "POST", save, publisher, input, "", 200))
	if pinned.Revision != 2 || pinned.Finding == "" {
		t.Fatalf("Unexpected Notebook receipt: %+v", pinned)
	}
	pinned.Entry = notebook.id
	pinned.Claim = input["claim"].(string)
	notebook.post(t, "/api/entries/"+notebook.id, map[string]any{
		"baseRevision": 2, "document": notebookDocument("Current notebook (not the historical revision)"),
	}, 200)
	if replay := parse[notebookImpactFixture](t, request(t, server, "POST", save, publisher, input, "", 200)); replay.Finding != pinned.Finding || replay.Revision != pinned.Revision {
		t.Fatalf("Replay changed historical Finding: %+v", replay)
	}
	request(t, server, "POST", update, outsider, scope, "", 404)
	request(t, server, "POST", update, reader, map[string]any{"dataset": "another-dataset", "version": next}, "", 404)
	read := func() page { return parse[page](t, request(t, server, "POST", update, reader, scope, "", 200)) }
	got := read()
	if got.Entry != notebook.id || len(got.Findings) != 1 || got.Findings[0].Revision != 2 ||
		got.Findings[0].ID != pinned.Finding || got.Findings[0].Title != "Original notebook" || got.Findings[0].Claim != pinned.Claim {
		t.Fatalf("Wrong Finding revision after editing current Notebook: %+v", got)
	}
	review := map[string]any{"id": pinned.Finding, "revision": 3, "expectedEntry": notebook.id,
		"requestId": "2a1ec033-cb0c-49e6-a00c-90cb0901691c", "decision": "reviewed", "reason": "Checked the original version and exact digest."}
	decision := map[string]any{"dataset": "public", "version": next, "review": review}
	request(t, server, "POST", update, reader, decision, "", 400)
	review["revision"] = 2
	review["expectedEntry"] = "ffffffffffffffffffffffffffffffff"
	request(t, server, "POST", update, reader, decision, "", 409)
	review["expectedEntry"] = notebook.id
	firstReceipt := request(t, server, "POST", update, reader, decision, "", 200)
	if replay := request(t, server, "POST", update, reader, decision, "", 200); !bytes.Equal(firstReceipt, replay) {
		t.Fatalf("Review replay changed receipt: %s / %s", firstReceipt, replay)
	}
	review["reason"] = "A different outcome under the same request ID"
	request(t, server, "POST", update, reader, decision, "", 400)
	if saved := read(); len(saved.Findings) != 1 || len(saved.Findings[0].Reviews) != 1 ||
		saved.Findings[0].Reviews[0]["reason"] != "Checked the original version and exact digest." {
		t.Fatalf("Review did not preserve one decision on the historical revision: %+v", saved)
	}
	return pinned
}
