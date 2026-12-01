package httpapi_test

import (
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/store"
	"github.com/phodal/pero/server/internal/toolapproval"
)

func TestWorkerAndItsOwnerShareOneLiveToolDecision(t *testing.T) {
	api := testAPI(t)
	owner := webSourceClient(t, api, "Researcher", "lab")
	peer := webSourceClient(t, api, "Researcher", "lab")
	outside := webSourceClient(t, api, "Visitor", "private")
	machine := parse[struct {
		Worker store.Worker
		Token  string
	}](t, request(t, api, "POST", "/api/client/v1/workers", owner, store.WorkerEnrollmentRequest{
		DeviceID: "desk", RequestID: "enroll", Name: "Workstation", Projects: []string{"lab"},
		EnrollmentSecret: strings.Repeat("ab", 32), Capabilities: []store.WorkerCapability{{ProjectID: "lab", WorkspaceKey: "lab", AgentID: "fixture"}},
	}, "", 200))
	run := parse[struct {
		RunID string `json:"runId"`
	}](t, request(t, api, "POST", "/api/client/v1/projects/lab/runs/dispatch", owner, map[string]any{
		"requestId": "submit", "workerId": machine.Worker.ID, "workspaceKey": "lab", "agentId": "fixture", "title": "Fit", "prompt": "Fit the curve", "acceptance": "Report the residuals",
	}, "", 200))
	lease := parse[struct{ Run store.Run }](t, request(t, api, "POST", "/api/worker/v1/claims", machine.Token, map[string]string{"instance_id": "instance", "request_id": "claim"}, "", 200)).Run
	if lease.ID == "" || lease.ID != run.RunID {
		t.Fatalf("unexpected lease %s for %s", lease.ID, run.RunID)
	}
	in := struct {
		Generation int64  `json:"generation"`
		InstanceID string `json:"instance_id"`
		toolapproval.Descriptor
	}{lease.Generation, "instance", toolapproval.Descriptor{
		SessionID: "session", ToolCallID: "tool", Operation: "shell", Workspace: "lab", Workdir: ".", Command: "python fit.py", SandboxMode: "workspace-write", Enforcement: "required", Network: "deny",
	}}
	workerRoute := "/api/worker/v1/runs/" + run.RunID + "/approvals/request"
	clientRoute := "/api/client/v1/runs/" + run.RunID + "/approvals"
	decision := clientRoute + "/request/decision"
	poll := func(want toolapproval.State) {
		t.Helper()
		got := parse[struct {
			RequestID string `json:"request_id"`
			State     toolapproval.State
		}](t, request(t, api, "POST", workerRoute, machine.Token, in, "", 200))
		if got.RequestID != "request" || got.State != want {
			t.Fatalf("Worker received %+v, want %s", got, want)
		}
	}
	list := func(token string) []toolapproval.Request {
		t.Helper()
		return parse[struct{ Approvals []toolapproval.Request }](t, request(t, api, "GET", clientRoute, token, nil, "", 200)).Approvals
	}
	allow := map[string]string{"decision": "allowed"}
	poll(toolapproval.Pending)
	feed := func(credential string) []toolapproval.PendingRun {
		t.Helper()
		return parse[struct{ Runs []toolapproval.PendingRun }](t, request(t, api, "GET", "/api/client/v1/projects/lab/approvals", credential, nil, "", 200)).Runs
	}
	if runs := feed(owner); len(runs) != 1 || runs[0].RunID != run.RunID || runs[0].TaskID != lease.TaskID || len(runs[0].Requests) != 1 || runs[0].Requests[0] != "request" {
		t.Fatalf("unexpected project activity: %+v", runs)
	}
	if len(feed(peer)) != 0 || len(feed(outside)) != 0 {
		t.Fatal("approval activity visible to another identity")
	}
	if pending := list(owner); len(pending) != 1 || pending[0].Descriptor != in.Descriptor {
		t.Fatalf("wrong pending request %+v", pending)
	}
	for _, token := range []string{peer, outside} {
		if len(list(token)) != 0 {
			t.Fatal("another identity received the command")
		}
		request(t, api, "POST", decision, token, allow, "", 404)
	}
	changed := in
	changed.Command = "python different.py"
	request(t, api, "POST", workerRoute, machine.Token, changed, "", 409)
	changed = in
	changed.Generation++
	request(t, api, "POST", workerRoute, machine.Token, changed, "", 409)
	for i := 0; i < 2; i++ {
		receipt := parse[toolapproval.Request](t, request(t, api, "POST", decision, owner, allow, "", 200))
		if receipt.State != toolapproval.Allowed || receipt.Descriptor != in.Descriptor {
			t.Fatalf("unexpected receipt %+v", receipt)
		}
	}
	request(t, api, "POST", decision, owner, map[string]string{"decision": "denied"}, "", 409)
	poll(toolapproval.Allowed)
	if len(feed(owner)) != 0 {
		t.Fatal("resolved decision remained in project activity")
	}
	request(t, api, "POST", "/api/worker/v1/runs/"+run.RunID+"/complete", machine.Token, map[string]any{
		"generation": lease.Generation, "instance_id": "instance", "outcome": "succeeded", "summary": "Finished",
	}, "", 200)
	if len(list(owner)) != 0 {
		t.Fatal("completed Run exposed a live request")
	}
	request(t, api, "POST", decision, owner, allow, "", 404)
	request(t, api, "POST", workerRoute, machine.Token, in, "", 409)
}
