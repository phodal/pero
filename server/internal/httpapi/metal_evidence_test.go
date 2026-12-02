package httpapi_test

import (
	"crypto/sha256"
	"fmt"
	"io"
	"net/http"
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/store"
)

func TestMetalProjectEvidence(t *testing.T) {
	api := testAPI(t)
	client := func(project string) string {
		return parse[struct{ Token string }](t, request(t, api, "POST", "/api/v1/clients", "test-operator", map[string]any{"name": project, "projects": []string{project}}, "", 201)).Token
	}
	owner, other := client("lab"), client("other")
	download := func(path string) []byte {
		t.Helper()
		req, err := http.NewRequest("GET", api.URL+path, nil)
		if err != nil {
			t.Fatal(err)
		}
		req.Header.Set("Authorization", "Bearer "+owner)
		res, err := api.Client().Do(req)
		if err != nil {
			t.Fatal(err)
		}
		defer res.Body.Close()
		if res.StatusCode != 200 || res.Header.Get("Cache-Control") != "private, no-store" ||
			res.Header.Get("X-Content-Type-Options") != "nosniff" {
			t.Fatalf("unsafe download: %s %+v", res.Status, res.Header)
		}
		body, err := io.ReadAll(res.Body)
		if err != nil {
			t.Fatal(err)
		}
		return body
	}
	type credential struct {
		Token  string
		Worker store.Worker
	}
	enroll := func(device, secret string) credential {
		return parse[credential](t, request(t, api, "POST", "/api/client/v1/workers", owner, store.WorkerEnrollmentRequest{
			Name: device, DeviceID: device, RequestID: "enroll-" + device, EnrollmentSecret: strings.Repeat(secret, 32), Projects: []string{"lab"},
			Capabilities: []store.WorkerCapability{{ProjectID: "lab", WorkspaceKey: "repo", AgentID: store.MetalAgentID}},
		}, "", 200))
	}
	air, spare := enroll("air", "12"), enroll("spare", "34")
	claim := func(w credential, key string, accelerator map[string]any) *store.Run {
		return parse[struct{ Run *store.Run }](t, request(t, api, "POST", "/api/worker/v1/claims", w.Token, map[string]any{
			"instance_id": "instance", "request_id": key, "accelerator": accelerator,
		}, "", 200)).Run
	}
	observation := map[string]any{"availability": "present", "backend": "metal", "memory_mib": 16384, "model": "Apple M3", "driver": nil}
	claim(air, "presence", observation)
	dispatch := func(key string) map[string]any {
		return parse[map[string]any](t, request(t, api, "POST", "/api/client/v1/projects/lab/runs/dispatch", owner, map[string]any{
			"requestId": key, "workerId": air.Worker.ID, "title": "Fixed Metal check", "prompt": store.MetalPrompt, "acceptance": store.MetalAcceptance,
			"workspaceKey": "repo", "agentId": store.MetalAgentID,
		}, "", 200))
	}
	good := `{"backend":"metal","device":"Device(gpu, 0)","mlx":"0.32.1","size":1024,"sum":1073741824.0}` + "\n"
	for _, tc := range []struct {
		mode   string
		result string
		status string
	}{{"valid", good, "succeeded"}, {"wrong", strings.Replace(good, "1073741824.0", "1073741825.0", 1), "failed"}, {"missing", "", "failed"}, {"ambiguous", good, "failed"}} {
		d := dispatch(tc.mode)
		if d["runId"] != dispatch(tc.mode)["runId"] {
			t.Fatal("repeated dispatch changed identity")
		}
		if claim(spare, tc.mode, observation) != nil {
			t.Fatal("spare claimed exact target")
		}
		if r := claim(air, tc.mode+"-unknown", nil); r != nil {
			t.Fatal("unknown GPU claimed")
		}
		run := claim(air, tc.mode+"-metal", observation)
		if run == nil || run.ID != d["runId"] || run.Spec.Accelerator == nil || run.Spec.Accelerator.MemoryMiB != 4096 {
			t.Fatalf("wrong binding: %+v", run)
		}
		workerPath := "/api/worker/v1/runs/" + run.ID
		artifactPath := "/api/client/v1/runs/" + run.ID + "/artifacts"
		var entries metalArtifactListing
		entries = parse[metalArtifactListing](t, request(t, api, "GET", artifactPath, owner, nil, "", 200))
		if len(entries.Artifacts) != 0 {
			t.Fatal("uncommitted result visible")
		}
		if tc.result != "" {
			event := map[string]any{"seq": 1, "kind": "session_update", "text": "", "data": map[string]any{
				"sessionUpdate": "agent_message_chunk", "content": map[string]string{"type": "text", "text": store.MetalResultPrefix + tc.result},
			}}
			second := map[string]any{"seq": 2, "kind": "session_update", "text": "", "data": event["data"]}
			events := []map[string]any{event}
			if tc.mode == "ambiguous" {
				events = append(events, second)
			}
			envelope := func(g int64) map[string]any {
				return map[string]any{"generation": g, "instance_id": "instance", "events": events}
			}
			request(t, api, "POST", workerPath+"/events", spare.Token, envelope(run.Generation), "", 403)
			request(t, api, "POST", workerPath+"/events", air.Token, envelope(run.Generation+1), "", 409)
			request(t, api, "POST", workerPath+"/events", air.Token, envelope(run.Generation), "", 200)
			request(t, api, "POST", workerPath+"/events", air.Token, envelope(run.Generation), "", 200)
		}
		done := map[string]any{"instance_id": "instance", "generation": run.Generation, "outcome": "succeeded", "summary": "method exited"}
		for i := 0; i < 2; i++ {
			receipt := parse[store.Run](t, request(t, api, "POST", workerPath+"/complete", air.Token, done, "", 200))
			if receipt.Status != tc.status {
				t.Fatalf("unexpected receipt %+v", receipt)
			}
		}
		entries = parse[metalArtifactListing](t, request(t, api, "GET", artifactPath, owner, nil, "", 200))
		if tc.status != "succeeded" {
			if len(entries.Artifacts) != 0 {
				t.Fatal("unverified artifact visible")
			}
			continue
		}
		if len(entries.Artifacts) != 1 || entries.Artifacts[0]["generation"] != float64(run.Generation) {
			t.Fatalf("incorrect manifest %+v", entries)
		}
		if got := download(artifactPath + "/metal-v1/files/result.json"); string(got) != good {
			t.Fatal("raw bytes changed")
		}
		check := parse[map[string]any](t, download(artifactPath+"/metal-v1/files/checker.json"))
		if check["runId"] != run.ID || check["taskId"] != run.TaskID || check["generation"] != float64(run.Generation) || check["resultSha256"] != fmt.Sprintf("sha256:%x", sha256.Sum256([]byte(good))) || check["status"] != "pass" {
			t.Fatalf("bad checker %+v", check)
		}
		request(t, api, "GET", artifactPath, other, nil, "", 404)
		request(t, api, "GET", artifactPath+"/metal-v1/files/result.json", other, nil, "", 404)
	}
}

type metalArtifactListing struct{ Artifacts []map[string]any }
