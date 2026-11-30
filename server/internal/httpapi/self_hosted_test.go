package httpapi_test

import (
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/store"
)

func TestScopedTaskCreationAndWorkerObservation(t *testing.T) {
	api := testAPI(t)
	type clientCredential struct {
		Client store.Client `json:"client"`
		Token  string       `json:"token"`
	}
	alice := parse[clientCredential](t, request(t, api, "POST", "/api/v1/clients", "test-operator", map[string]any{"name": "Alice", "projects": []string{"team", "private"}}, "", 201))
	bob := parse[clientCredential](t, request(t, api, "POST", "/api/v1/clients", "test-operator", map[string]any{"name": "Bob", "projects": []string{"team"}}, "", 201))
	type workerCredential struct {
		Worker store.Worker `json:"worker"`
		Token  string       `json:"token"`
	}
	device := store.WorkerEnrollmentRequest{DeviceID: "device", RequestID: "enroll", Name: "Research machine", Projects: []string{"team", "private"}, EnrollmentSecret: strings.Repeat("ab", 32), Capabilities: []store.WorkerCapability{
		{ProjectID: "team", WorkspaceKey: "repo", AgentID: "fixture"},
		{ProjectID: "team", WorkspaceKey: "repo", AgentID: "second"},
		{ProjectID: "private", WorkspaceKey: "secret", AgentID: "fixture"},
	}}
	worker := parse[workerCredential](t, request(t, api, "POST", "/api/client/v1/workers", alice.Token, device, "", 200))
	type workerList struct {
		Workers []store.Worker `json:"workers"`
	}
	listed := parse[workerList](t, request(t, api, "GET", "/api/client/v1/workers?view=observed", bob.Token, nil, "", 200)).Workers[0]
	if listed.Presence.State != store.WorkerUnknown || len(listed.Capabilities) != 2 || listed.AvailableCapabilities != nil || listed.Capabilities[0].ProjectID != "team" || len(listed.Projects) != 1 {
		t.Fatalf("uncontacted/scoped machine: %+v", listed)
	}
	claim := map[string]any{"request_id": "idle", "instance_id": "one"}
	request(t, api, "POST", "/api/worker/v1/claims", worker.Token, claim, "", 200)
	listed = parse[workerList](t, request(t, api, "GET", "/api/client/v1/workers?view=observed", alice.Token, nil, "", 200)).Workers[0]
	if listed.Presence.State != store.WorkerOnline || listed.Occupied {
		t.Fatalf("idle contact: %+v", listed)
	}
	spec := store.Spec{Title: "Inspect data", Prompt: "Read the granted workspace", Acceptance: "Return evidence", ProjectID: "team", WorkspaceKey: "repo", AgentID: "fixture"}
	for _, tc := range []struct {
		name   string
		change func(*store.Spec)
		status int
	}{
		{"outside grants", func(s *store.Spec) { s.ProjectID = "foreign" }, 403},
		{"forged source", func(s *store.Spec) { s.Source = &store.Source{Kind: "github"} }, 400},
		{"forged hierarchy", func(s *store.Spec) { s.ParentTaskID = "foreign-task" }, 400},
		{"invalid input", func(s *store.Spec) { s.Prompt = "" }, 400},
	} {
		t.Run(tc.name, func(t *testing.T) {
			bad := spec
			tc.change(&bad)
			request(t, api, "POST", "/api/client/v1/tasks", alice.Token, bad, "", tc.status)
		})
	}
	task := parse[store.Task](t, request(t, api, "POST", "/api/client/v1/tasks", alice.Token, spec, "create", 201))
	repeated := parse[store.Task](t, request(t, api, "POST", "/api/client/v1/tasks", alice.Token, spec, "create", 201))
	if task.ID != repeated.ID || task.ClaimedBy == nil || task.ClaimedBy.ID != alice.Client.ID {
		t.Fatal("creation must atomically claim once for creator")
	}
	other := parse[store.Task](t, request(t, api, "POST", "/api/client/v1/tasks", bob.Token, spec, "create", 201))
	if other.ID == task.ID {
		t.Fatal("creation receipt leaked across principals")
	}
	report := func(agents []store.WorkerAgent) {
		request(t, api, "PUT", "/api/worker/v1/agent-availability", worker.Token, map[string]any{"agents": agents}, "", 200)
	}
	agents := []store.WorkerAgent{
		{WorkspaceKey: "repo", AgentID: "fixture", MCPServers: &[]store.WorkerMCPServer{
			{Name: "docs", Tools: &[]string{"lookup"}},
			{Name: "empty", Tools: &[]string{}},
			{Name: "unreachable"},
		}},
		{WorkspaceKey: "repo", AgentID: "unauthorized", MCPServers: &[]store.WorkerMCPServer{{Name: "unenrolled", Tools: &[]string{"ignored"}}}},
		{WorkspaceKey: "secret", AgentID: "fixture", MCPServers: &[]store.WorkerMCPServer{{Name: "private", Tools: &[]string{"private_search"}}}},
	}
	// A standalone catalogue can contain more pairs than the enrolled device.
	for i := 0; i < 256; i++ {
		agents = append(agents, store.WorkerAgent{WorkspaceKey: "other-" + strconv.Itoa(i), AgentID: "fixture"})
	}
	report(agents)
	listed = parse[workerList](t, request(t, api, "GET", "/api/client/v1/workers?view=observed", bob.Token, nil, "", 200)).Workers[0]
	if listed.AvailableCapabilities == nil || len(*listed.AvailableCapabilities) != 1 ||
		(*listed.AvailableCapabilities)[0] != (store.WorkerCapability{ProjectID: "team", WorkspaceKey: "repo", AgentID: "fixture"}) {
		t.Fatalf("availability must intersect enrollment and caller grants: %+v", listed)
	}
	if listed.MCPInventory != nil {
		t.Fatalf("legacy observed view included the new catalog: %+v", listed.MCPInventory)
	}
	const inventoryView = "/api/client/v1/workers?view=observed&include=mcp_tools"
	bobInventory := parse[workerList](t, request(t, api, "GET", inventoryView, bob.Token, nil, "", 200)).Workers[0].MCPInventory
	if len(bobInventory) != 1 || bobInventory[0].WorkerCapability != (*listed.AvailableCapabilities)[0] {
		t.Fatalf("catalog must follow caller grants and enrolled bindings: %+v", bobInventory)
	}
	servers := bobInventory[0].MCPServers
	if len(servers) != 3 || servers[0].Name != "docs" || servers[0].Tools == nil ||
		!slices.Equal(*servers[0].Tools, []string{"lookup"}) ||
		servers[1].Tools == nil || len(*servers[1].Tools) != 0 || servers[2].Tools != nil {
		t.Fatalf("catalog lost found, empty, or unavailable state: %+v", servers)
	}
	aliceInventory := parse[workerList](t, request(t, api, "GET", inventoryView, alice.Token, nil, "", 200)).Workers[0].MCPInventory
	if len(aliceInventory) != 2 {
		t.Fatalf("owner should see both enrolled catalogs: %+v", aliceInventory)
	}

	for _, agent := range []string{"second", "unauthorized"} {
		candidate := spec
		candidate.AgentID = agent
		unavailable := parse[store.Task](t, request(t, api, "POST", "/api/client/v1/tasks", alice.Token, candidate, "create-"+agent, 201))
		request(t, api, "POST", "/api/client/v1/tasks/"+unavailable.ID+"/dispatch", alice.Token, map[string]any{"worker_id": worker.Worker.ID}, "reject-"+agent, 409)
		request(t, api, "POST", "/api/client/v1/tasks/"+unavailable.ID+"/dispatch", alice.Token, map[string]any{}, "queue-"+agent, 200)
	}
	claim["request_id"] = "unavailable-agents"
	noRun := parse[struct {
		Run *store.Run `json:"run"`
	}](t, request(t, api, "POST", "/api/worker/v1/claims", worker.Token, claim, "", 200))
	if noRun.Run != nil {
		t.Fatalf("claim took a Run for an unavailable or unauthorized Agent: %+v", noRun.Run)
	}
	run := parse[store.Run](t, request(t, api, "POST", "/api/client/v1/tasks/"+task.ID+"/dispatch", alice.Token, map[string]any{"worker_id": worker.Worker.ID}, "dispatch", 200))
	claim["request_id"] = "execute"
	claimed := parse[struct {
		Run store.Run `json:"run"`
	}](t, request(t, api, "POST", "/api/worker/v1/claims", worker.Token, claim, "", 200)).Run
	if claimed.ID != run.ID {
		t.Fatal("chosen compatible Worker did not claim original Run")
	}
	listed = parse[workerList](t, request(t, api, "GET", "/api/client/v1/workers?view=observed", bob.Token, nil, "", 200)).Workers[0]
	if !listed.Occupied || listed.CurrentRunID != run.ID || listed.CurrentTaskID != task.ID {
		t.Fatalf("active Run observation: %+v", listed)
	}
	request(t, api, "POST", "/api/client/v1/tasks/"+task.ID+"/cancel", alice.Token, map[string]any{}, "", 200)
	request(t, api, "POST", "/api/worker/v1/runs/"+run.ID+"/complete", worker.Token, map[string]any{"instance_id": "one", "generation": run.Generation, "outcome": "cancelled", "summary": "Stopped"}, "", 200)
	privateSpec := spec
	privateSpec.ProjectID = "private"
	privateSpec.WorkspaceKey = "secret"
	privateTask := parse[store.Task](t, request(t, api, "POST", "/api/client/v1/tasks", alice.Token, privateSpec, "private", 201))
	privateRun := parse[store.Run](t, request(t, api, "POST", "/api/client/v1/tasks/"+privateTask.ID+"/dispatch", alice.Token, map[string]any{"worker_id": worker.Worker.ID}, "private-run", 200))
	claim["request_id"] = "private"
	request(t, api, "POST", "/api/worker/v1/claims", worker.Token, claim, "", 200)
	listed = parse[workerList](t, request(t, api, "GET", "/api/client/v1/workers?view=observed", bob.Token, nil, "", 200)).Workers[0]
	if !listed.Occupied || listed.CurrentRunID != "" || listed.CurrentTaskID != "" || listed.CurrentRunStatus != "" {
		t.Fatalf("private Run should expose only machine occupancy: %+v", listed)
	}
	request(t, api, "POST", "/api/client/v1/tasks/"+privateTask.ID+"/cancel", alice.Token, map[string]any{}, "", 200)
	request(t, api, "POST", "/api/worker/v1/runs/"+privateRun.ID+"/complete", worker.Token, map[string]any{"instance_id": "one", "generation": privateRun.Generation, "outcome": "cancelled", "summary": "Stopped"}, "", 200)
	request(t, api, "POST", "/api/client/v1/workers/"+worker.Worker.ID+"/disable", alice.Token, map[string]any{}, "", 200)
	listed = parse[workerList](t, request(t, api, "GET", "/api/client/v1/workers?view=observed", alice.Token, nil, "", 200)).Workers[0]
	if listed.Enabled == nil || *listed.Enabled || listed.Occupied {
		t.Fatalf("disabled device: %+v", listed)
	}
}
