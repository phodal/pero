package httpapi_test

import (
	"encoding/json"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/store"
)

func TestBrowserDispatchesRemoteResearch(t *testing.T) {
	api := testAPI(t)
	type clientCredential struct {
		Client store.Client `json:"client"`
		Token  string       `json:"token"`
	}
	type workerCredential struct {
		Worker store.Worker `json:"worker"`
		Token  string       `json:"token"`
	}
	alice := parse[clientCredential](t, request(t, api, "POST", "/api/v1/clients", "test-operator", map[string]any{"name": "Alice", "projects": []string{"lab"}}, "", 201))
	bob := parse[clientCredential](t, request(t, api, "POST", "/api/v1/clients", "test-operator", map[string]any{"name": "Bob", "projects": []string{"other"}}, "", 201))
	enroll := func(device, secret, agent string) workerCredential {
		t.Helper()
		return parse[workerCredential](t, request(t, api, "POST", "/api/client/v1/workers", alice.Token, store.WorkerEnrollmentRequest{
			DeviceID: device, RequestID: "enroll-" + device, Name: device, Projects: []string{"lab"},
			EnrollmentSecret: secret, Capabilities: []store.WorkerCapability{{ProjectID: "lab", WorkspaceKey: "repo", AgentID: agent}},
		}, "", 200))
	}
	primary := enroll("desk", strings.Repeat("ab", 32), "fixture")
	alternate := enroll("spare", strings.Repeat("cd", 32), "fixture")
	browser := enroll("browser", strings.Repeat("90", 32), "fixture")
	incompatible := enroll("other-agent", strings.Repeat("ef", 32), "other")
	disabled := enroll("paused", strings.Repeat("12", 32), "fixture")
	request(t, api, "POST", "/api/client/v1/workers/"+disabled.Worker.ID+"/disable", alice.Token, map[string]any{}, "", 200)
	presence := parse[workerCredential](t, request(t, api, "POST", "/api/v1/workers", "test-operator", map[string]any{"name": "Online only", "projects": []string{"lab"}}, "", 201))
	request(t, api, "POST", "/api/worker/v1/claims", presence.Token, map[string]any{"request_id": "seen", "instance_id": "presence"}, "", 200)
	listed := parse[struct {
		Workers []store.Worker `json:"workers"`
	}](t, request(t, api, "GET", "/api/client/v1/workers?view=observed", alice.Token, nil, "", 200))
	var online bool
	for _, worker := range listed.Workers {
		if worker.ID == presence.Worker.ID && worker.Presence != nil && worker.Presence.State == store.WorkerOnline && len(worker.Capabilities) == 0 {
			online = true
		}
	}
	if !online {
		t.Fatal("presence contact did not become online")
	}

	covered := map[string]bool{}
	body := func(worker, requestID, prompt string) map[string]any {
		return map[string]any{
			"requestId": requestID, "workerId": worker, "title": "Read the notes", "prompt": prompt,
			"acceptance": "Return the cited evidence", "workspaceKey": "repo", "agentId": "fixture",
		}
	}
	post := func(token string, payload map[string]any, status int) map[string]any {
		t.Helper()
		return parse[map[string]any](t, request(t, api, "POST", "/api/client/v1/projects/lab/runs/dispatch", token, payload, "", status))
	}
	tasks := func(token string) []store.Task {
		t.Helper()
		return parse[store.TaskPage](t, request(t, api, "GET", "/api/client/v1/tasks", token, nil, "", 200)).Tasks
	}
	runStatus := func(taskID string) string {
		t.Helper()
		detail := parse[struct {
			Run store.Run `json:"run"`
		}](t, request(t, api, "GET", "/api/client/v1/tasks/"+taskID, alice.Token, nil, "", 200))
		return detail.Run.Status
	}

	first := post(alice.Token, body(primary.Worker.ID, "research-1", "Summarize the granted notes"), 200)
	if first["outcome"] != "dispatched" || first["status"] != "queued" || first["project"] != "lab" || first["generation"] != float64(1) {
		t.Fatalf("dispatch %#v", first)
	}
	covered["dispatch-run"] = true
	retried := post(alice.Token, body(primary.Worker.ID, "research-1", "Summarize the granted notes"), 200)
	if retried["runId"] != first["runId"] || retried["taskId"] != first["taskId"] || len(tasks(alice.Token)) != 1 {
		t.Fatalf("retry %#v tasks %d", retried, len(tasks(alice.Token)))
	}
	covered["dispatch-retry"] = true
	conflict := post(alice.Token, body(primary.Worker.ID, "research-1", "A different prompt"), 409)
	if !strings.Contains(conflict["error"].(string), "conflict") || len(tasks(alice.Token)) != 1 {
		t.Fatalf("changed input %#v", conflict)
	}
	covered["dispatch-changed-input"] = true
	changedWorker := post(alice.Token, body(alternate.Worker.ID, "research-1", "Summarize the granted notes"), 409)
	if !strings.Contains(changedWorker["error"].(string), "conflict") || len(tasks(alice.Token)) != 1 {
		t.Fatalf("changed worker %#v", changedWorker)
	}
	covered["dispatch-changed-worker"] = true

	observe := func(operation, requestID string, closed bool, status int) map[string]any {
		t.Helper()
		return parse[map[string]any](t, request(t, api, "POST", "/api/client/v1/projects/lab/runs/observe", alice.Token, map[string]any{
			"binding": map[string]any{"kind": "control_plane_run", "ownerHost": "control-plane", "project": "lab", "id": first["runId"], "generation": 1, "scope": "lab"},
			"request": map[string]any{"operation": operation, "requestId": requestID, "inputHash": "same", "generation": 1, "consumerClosed": closed},
		}, "", status))
	}
	seen := observe("status", "see-1", false, 200)
	if seen["outcome"] != "observed" || seen["status"] != "queued" || seen["effect"] != "none" {
		t.Fatalf("observe %#v", seen)
	}
	closed := observe("status", "close-1", true, 200)
	if closed["outcome"] != "transport_abort" || closed["effect"] != "none" || closed["status"] != "queued" || runStatus(first["taskId"].(string)) != "queued" {
		t.Fatalf("disconnect %#v status %s", closed, runStatus(first["taskId"].(string)))
	}
	covered["dispatch-disconnect"] = true
	claimed := parse[struct {
		Run store.Run `json:"run"`
	}](t, request(t, api, "POST", "/api/worker/v1/claims", primary.Token, map[string]any{"request_id": "execute", "instance_id": "one"}, "", 200))
	if claimed.Run.ID != first["runId"] || claimed.Run.Status != "running" {
		t.Fatalf("claim %+v", claimed.Run)
	}
	held := post(alice.Token, body(primary.Worker.ID, "research-1", "Summarize the granted notes"), 200)
	if held["runId"] != first["runId"] || held["taskId"] != first["taskId"] {
		t.Fatalf("retry while the machine is busy %#v", held)
	}
	cancelled := observe("cancel", "cancel-1", false, 200)
	if cancelled["outcome"] != "execution_cancel" || cancelled["effect"] != "cancel_owner" || runStatus(first["taskId"].(string)) != "cancel_requested" {
		t.Fatalf("cancel %#v status %s", cancelled, runStatus(first["taskId"].(string)))
	}
	covered["dispatch-cancel"] = true

	beforeBusy := len(tasks(alice.Token))
	busyRun := post(alice.Token, body(alternate.Worker.ID, "research-busy", "Summarize the granted notes"), 200)
	request(t, api, "POST", "/api/worker/v1/claims", alternate.Token, map[string]any{"request_id": "occupy", "instance_id": "two"}, "", 200)
	busy := post(alice.Token, body(alternate.Worker.ID, "research-busy-2", "Summarize the granted notes"), 409)
	if busy["error"] != "worker busy" || len(tasks(alice.Token)) != beforeBusy+1 || busyRun["runId"] == first["runId"] {
		t.Fatalf("busy %#v", busy)
	}
	covered["dispatch-busy"] = true

	before := len(tasks(alice.Token))
	if missing := post(alice.Token, body("", "research-none", "Summarize the granted notes"), 409); missing["error"] != "no enrolled machine" || len(tasks(alice.Token)) != before {
		t.Fatalf("empty machine %#v", missing)
	}
	if unknown := post(alice.Token, body("worker_missing", "research-unknown", "Summarize the granted notes"), 409); unknown["error"] != "no enrolled machine" || len(tasks(alice.Token)) != before {
		t.Fatalf("unknown machine %#v", unknown)
	}
	covered["dispatch-no-machine"] = true
	if present := post(alice.Token, body(presence.Worker.ID, "research-online", "Summarize the granted notes"), 409); present["error"] != "no enrolled machine" || len(tasks(alice.Token)) != before {
		t.Fatalf("presence %#v", present)
	}
	covered["dispatch-presence"] = true
	if unavailable := post(alice.Token, body(incompatible.Worker.ID, "research-wrong-agent", "Summarize the granted notes"), 409); unavailable["error"] != "worker unavailable" || len(tasks(alice.Token)) != before {
		t.Fatalf("capability %#v", unavailable)
	}
	if paused := post(alice.Token, body(disabled.Worker.ID, "research-disabled", "Summarize the granted notes"), 409); paused["error"] != "worker unavailable" || len(tasks(alice.Token)) != before {
		t.Fatalf("disabled %#v", paused)
	}
	covered["dispatch-unavailable"] = true
	if wrong := post(bob.Token, body(primary.Worker.ID, "research-foreign", "Summarize the granted notes"), 403); wrong["error"] != "wrong project" {
		t.Fatalf("project %#v", wrong)
	}
	covered["dispatch-wrong-project"] = true
	if denied := parse[map[string]any](t, request(t, api, "POST", "/api/client/v1/projects/lab/runs/dispatch", "", body(primary.Worker.ID, "research-anon", "Summarize the granted notes"), "", 401)); denied["error"] != "authentication required" {
		t.Fatalf("anonymous %#v", denied)
	}
	if forged := parse[map[string]any](t, request(t, api, "POST", "/api/client/v1/projects/lab/runs/dispatch", "not-a-client", body(primary.Worker.ID, "research-forged", "Summarize the granted notes"), "", 401)); forged["error"] != "invalid client credentials" {
		t.Fatalf("forged %#v", forged)
	}
	covered["dispatch-unauthorized"] = true

	root := researchRepoRoot(t)
	command := exec.Command("node", "--test", filepath.Join(root, "clients/web/protocol-harness/dispatch.test.mjs"))
	command.Env = append(os.Environ(),
		"PROTOCOL_DISPATCH_ORIGIN="+api.URL,
		"PROTOCOL_DISPATCH_TOKEN="+alice.Token,
		"PROTOCOL_DISPATCH_WORKER="+browser.Worker.ID,
		"PROTOCOL_DISPATCH_PROJECT=lab",
	)
	output, err := command.CombinedOutput()
	t.Log(string(output))
	if err != nil {
		t.Fatalf("browser client: %v", err)
	}

	corpus := readResearchCorpus(t, root)
	for _, item := range corpus {
		if !covered[item] {
			t.Fatalf("corpus case %s was not executed", item)
		}
	}
}

func researchRepoRoot(t *testing.T) string {
	t.Helper()
	var starts []string
	if wd, err := os.Getwd(); err == nil {
		starts = append(starts, wd)
	}
	if src := os.Getenv("TEST_SRCDIR"); src != "" {
		starts = append(starts, filepath.Join(src, "pero"), src)
	}
	for _, start := range starts {
		dir := start
		for range 8 {
			if _, err := os.Stat(filepath.Join(dir, "clients/web/protocol-harness/dispatch.test.mjs")); err == nil {
				return dir
			}
			parent := filepath.Dir(dir)
			if parent == dir {
				break
			}
			dir = parent
		}
	}
	t.Fatal("dispatch browser test not found")
	return ""
}

func readResearchCorpus(t *testing.T, root string) []string {
	t.Helper()
	body, err := os.ReadFile(filepath.Join(root, "protocol/fixtures/protocol-ready/corpus.json"))
	if err != nil {
		t.Fatal(err)
	}
	var corpus struct {
		ResearchDispatch []struct {
			ID string `json:"id"`
		} `json:"researchDispatch"`
	}
	if json.Unmarshal(body, &corpus) != nil || len(corpus.ResearchDispatch) == 0 {
		t.Fatal("research dispatch corpus")
	}
	ids := make([]string, 0, len(corpus.ResearchDispatch))
	for _, item := range corpus.ResearchDispatch {
		ids = append(ids, item.ID)
	}
	return ids
}
