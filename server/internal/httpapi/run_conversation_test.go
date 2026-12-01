package httpapi_test

import (
	"github.com/phodal/pero/server/internal/store"
	"strings"
	"testing"
)

func TestPairedConversationReceipts(t *testing.T) {
	api := testAPI(t)
	owner := webSourceClient(t, api, "Researcher", "lab")
	peer := webSourceClient(t, api, "Researcher", "lab")
	machine := parse[struct {
		Worker store.Worker
		Token  string
	}](t, request(t, api, "POST", "/api/client/v1/workers", owner, store.WorkerEnrollmentRequest{
		DeviceID: "desk", RequestID: "enroll", Name: "Lab", Projects: []string{"lab"}, EnrollmentSecret: strings.Repeat("ab", 32), Capabilities: []store.WorkerCapability{{ProjectID: "lab", WorkspaceKey: "lab", AgentID: "fixture"}},
	}, "", 200))
	catalog := "/api/client/v1/workers?view=observed&owned=true"
	available := parse[struct{ Workers []store.Worker }](t, request(t, api, "GET", catalog, owner, nil, "", 200))
	hidden := parse[struct{ Workers []store.Worker }](t, request(t, api, "GET", catalog, peer, nil, "", 200))
	if len(available.Workers) != 1 || available.Workers[0].ID != machine.Worker.ID || len(hidden.Workers) != 0 {
		t.Fatal(available, hidden)
	}
	start := "/api/client/v1/projects/lab/conversations"
	input := map[string]any{"requestId": "start", "workerId": machine.Worker.ID, "workspaceKey": "lab", "agentId": "fixture", "title": "Review observations", "prompt": "Inspect B", "acceptance": "Review the answer"}
	request(t, api, "POST", start, peer, input, "", 403)
	run := parse[struct {
		RunID string `json:"runId"`
	}](t, request(t, api, "POST", start, owner, input, "", 200))
	request(t, api, "POST", "/api/client/v1/projects/lab/runs/dispatch", owner, input, "", 409)
	lease := parse[struct{ Run store.Run }](t, request(t, api, "POST", "/api/worker/v1/claims", machine.Token, map[string]string{"instance_id": "instance", "request_id": "claim"}, "", 200))
	if !lease.Run.Conversation {
		t.Fatal("claim omitted conversation")
	}
	ownerList := parse[struct {
		Runs []struct {
			RunID string `json:"run_id"`
		}
	}](t, request(t, api, "GET", start, owner, nil, "", 200))
	peerList := parse[struct{ Runs []any }](t, request(t, api, "GET", start, peer, nil, "", 200))
	if len(ownerList.Runs) != 1 || ownerList.Runs[0].RunID != run.RunID || len(peerList.Runs) != 0 {
		t.Fatal(ownerList, peerList)
	}
	clientRoute := "/api/client/v1/runs/" + run.RunID + "/conversation"
	workerRoute := "/api/worker/v1/runs/" + run.RunID + "/conversation"
	review := map[string]any{"generation": lease.Run.Generation, "instance_id": "instance", "session_id": "acp-1", "turn": 1}
	request(t, api, "POST", workerRoute, machine.Token, review, "", 200)
	request(t, api, "GET", clientRoute, peer, nil, "", 404)
	msg := map[string]any{"session_id": "acp-1", "turn": 1, "request_id": "review-b", "kind": "reply", "text": "Check the residual"}
	request(t, api, "POST", clientRoute, peer, msg, "", 404)
	request(t, api, "POST", clientRoute, owner, msg, "", 200)
	first := parse[map[string]any](t, request(t, api, "POST", workerRoute, machine.Token, review, "", 200))
	retry := parse[map[string]any](t, request(t, api, "POST", workerRoute, machine.Token, review, "", 200))
	if first["action"] == nil || retry["action"] != nil {
		t.Fatal(first, retry)
	}
	review["turn"], review["previous_id"] = 2, "review-b"
	request(t, api, "POST", workerRoute, machine.Token, review, "", 200)
	have := parse[struct {
		CanReply bool `json:"can_reply"`
		Messages []struct{ Delivery string }
	}](t, request(t, api, "GET", clientRoute, owner, nil, "", 200))
	if !have.CanReply || len(have.Messages) != 1 || have.Messages[0].Delivery != "delivered" {
		t.Fatal(have)
	}
}
