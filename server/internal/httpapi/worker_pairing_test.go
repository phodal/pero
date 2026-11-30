package httpapi_test

import (
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/store"
)

func TestBrowserPairingConfirmsTheExistingDevice(t *testing.T) {
	api := testAPI(t)
	type clientCredential struct {
		Client store.Client `json:"client"`
		Token  string       `json:"token"`
	}
	alice := parse[clientCredential](t, request(t, api, "POST", "/api/v1/clients", "test-operator", map[string]any{"name": "Alice", "projects": []string{"lab"}}, "", 201))
	type issued struct {
		Pairing struct {
			ID       string   `json:"id"`
			Projects []string `json:"projects"`
			Status   string   `json:"status"`
		} `json:"pairing"`
		Code string `json:"code"`
	}
	pairing := parse[issued](t, request(t, api, "POST", "/api/client/v1/worker-pairings", alice.Token, map[string]any{"projects": []string{"lab"}}, "", 200))
	if pairing.Pairing.Status != "issued" || pairing.Pairing.ID == "" || len(pairing.Code) != 64 || len(pairing.Pairing.Projects) != 1 {
		t.Fatalf("pairing was not issued: %+v", pairing)
	}
	request(t, api, "POST", "/api/client/v1/worker-pairings", "test-operator", map[string]any{"projects": []string{"lab"}}, "", 401)
	request(t, api, "POST", "/api/client/v1/worker-pairings", alice.Token, map[string]any{"projects": []string{"lab"}, "operator_token": "test-operator"}, "", 403)
	request(t, api, "POST", "/api/client/v1/worker-pairings", alice.Token, map[string]any{"projects": []string{"private"}}, "", 403)
	secret := strings.Repeat("ab", 32)
	body := map[string]any{
		"code": pairing.Code, "confirmed": true, "device_id": "lab-machine", "request_id": "browser-enroll", "name": "Lab machine",
		"projects": []string{"lab"}, "enrollment_secret": secret,
		"capabilities": []store.WorkerCapability{{ProjectID: "lab", WorkspaceKey: "repo", AgentID: "fixture"}},
	}
	unconfirmed := map[string]any{}
	for key, value := range body {
		unconfirmed[key] = value
	}
	unconfirmed["confirmed"] = false
	request(t, api, "POST", "/api/pair/v1/workers", "", unconfirmed, "", 403)
	request(t, api, "POST", "/api/pair/v1/workers", "test-operator", body, "", 403)
	withOperator := map[string]any{}
	for key, value := range body {
		withOperator[key] = value
	}
	withOperator["operator_token"] = "test-operator"
	request(t, api, "POST", "/api/pair/v1/workers", "", withOperator, "", 403)
	foreign := map[string]any{}
	for key, value := range body {
		foreign[key] = value
	}
	foreign["projects"] = []string{"private"}
	foreign["capabilities"] = []store.WorkerCapability{{ProjectID: "private", WorkspaceKey: "repo", AgentID: "fixture"}}
	request(t, api, "POST", "/api/pair/v1/workers", "", foreign, "", 403)
	listed := func() []store.Worker {
		t.Helper()
		return parse[struct {
			Workers []store.Worker `json:"workers"`
		}](t, request(t, api, "GET", "/api/client/v1/workers?view=observed", alice.Token, nil, "", 200)).Workers
	}
	if len(listed()) != 0 {
		t.Fatal("rejected pairing wrote a machine")
	}
	desktop := parse[struct {
		Worker store.Worker `json:"worker"`
		Token  string       `json:"token"`
	}](t, request(t, api, "POST", "/api/client/v1/workers", alice.Token, store.WorkerEnrollmentRequest{
		DeviceID: "lab-machine", RequestID: "desktop-enroll", Name: "Lab machine", Projects: []string{"lab"}, EnrollmentSecret: strings.Repeat("cd", 32),
		Capabilities: []store.WorkerCapability{{ProjectID: "lab", WorkspaceKey: "repo", AgentID: "fixture"}},
	}, "", 200))
	confirmed := parse[struct {
		Worker store.Worker `json:"worker"`
		Token  string       `json:"token"`
	}](t, request(t, api, "POST", "/api/pair/v1/workers", "", body, "", 200))
	if confirmed.Worker.ID != desktop.Worker.ID || confirmed.Token == "" {
		t.Fatalf("browser confirmation created another device: desktop %s browser %+v", desktop.Worker.ID, confirmed.Worker)
	}
	replay := parse[struct {
		Worker store.Worker `json:"worker"`
		Token  string       `json:"token"`
	}](t, request(t, api, "POST", "/api/pair/v1/workers", "", body, "", 200))
	if replay.Worker.ID != desktop.Worker.ID || replay.Token != confirmed.Token {
		t.Fatal("lost confirmation reply was not recovered")
	}
	workers := listed()
	if len(workers) != 1 || workers[0].ID != desktop.Worker.ID {
		t.Fatalf("machine list: %+v", workers)
	}
	dispatched := parse[map[string]any](t, request(t, api, "POST", "/api/client/v1/projects/lab/runs/dispatch", alice.Token, map[string]any{
		"requestId": "pair-run", "workerId": desktop.Worker.ID, "title": "Read the notes", "prompt": "Summarize the granted notes",
		"acceptance": "Return the cited evidence", "workspaceKey": "repo", "agentId": "fixture",
	}, "", 200))
	if dispatched["outcome"] != "dispatched" || dispatched["workerId"] != desktop.Worker.ID {
		t.Fatalf("existing dispatch did not select the paired machine: %#v", dispatched)
	}
	if missing := parse[map[string]any](t, request(t, api, "POST", "/api/client/v1/projects/lab/runs/dispatch", alice.Token, map[string]any{
		"requestId": "pair-missing", "workerId": pairing.Pairing.ID, "title": "Read the notes", "prompt": "Summarize the granted notes",
		"acceptance": "Return the cited evidence", "workspaceKey": "repo", "agentId": "fixture",
	}, "", 409)); missing["error"] != "no enrolled machine" {
		t.Fatalf("unconfirmed pairing id was selectable: %#v", missing)
	}
}
