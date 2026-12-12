package httpapi_test

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"

	"github.com/phodal/pero/server/internal/httpapi"
	"github.com/phodal/pero/server/internal/store"
)

func TestDatasetArrivalStartsSharedAnalysis(t *testing.T) {
	const operator = "test-operator"
	dsn := testAPIDatabase(t)
	var refreshFault string
	if os.Getenv("PERO_TEST_DATASET_IMPACT_DESKTOP") == "1" {
		refreshFault = filepath.Join(t.TempDir(), "impact-refresh-status")
	}
	var notebook *notebookFixture
	if os.Getenv("PERO_TEST_DATASET_NOTEBOOK") == "1" {
		if os.Getenv("PERO_TEST_DATASET_WORKER") == "" {
			t.Fatal("Notebook Finding acceptance requires PERO_TEST_DATASET_WORKER")
		}
		notebook = startNotebookFixture(t)
	}
	startAPI := func() (*httptest.Server, *store.Store) {
		db, err := store.Open(context.Background(), dsn, time.Minute)
		if err != nil {
			t.Fatal(err)
		}
		api := httpapi.Handler(db, operator)
		if notebook != nil {
			api = httpapi.ServerHandler(db, operator, httpapi.ServerOptions{Notebooks: notebook.bindings})
		}
		server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			if refreshFault != "" && r.Method == http.MethodGet && r.URL.Path == "/api/client/v1/projects/lab/dataset-impacts" {
				status, _ := os.ReadFile(refreshFault)
				switch string(status) {
				case "503":
					http.Error(w, "test refresh outage", http.StatusServiceUnavailable)
					return
				case "403":
					http.Error(w, "test access loss", http.StatusForbidden)
					return
				}
			}
			if refreshFault != "" && r.Method == http.MethodPost && r.URL.Path == "/api/client/v1/projects/lab/dataset-finding-impact" {
				status, _ := os.ReadFile(refreshFault)
				if string(status) == "notebook-404" {
					http.Error(w, "test Notebook binding removal", http.StatusNotFound)
					return
				}
			}
			if refreshFault != "" && r.Method == http.MethodPost && r.URL.Path == "/api/client/v1/projects/lab/app-resources/notebook/findings" {
				status, _ := os.ReadFile(refreshFault)
				if string(status) == "notebook-write-503" {
					http.Error(w, "test Notebook write outage", http.StatusServiceUnavailable)
					return
				}
			}
			api.ServeHTTP(w, r)
		}))
		t.Cleanup(func() { server.Close(); db.Close() })
		return server, db
	}
	server, db := startAPI()
	credential := func(project string) string {
		return parse[struct {
			Token string `json:"token"`
		}](t, request(t, server, "POST", "/api/v1/clients", operator,
			map[string]any{"name": "dataset publisher", "projects": []string{project}}, "", 201)).Token
	}
	publisher, reader, outsider := credential("lab"), credential("lab"), credential("other")

	type workerCredential struct {
		Worker store.Worker `json:"worker"`
		Token  string       `json:"token"`
	}
	provision := func() workerCredential {
		return parse[workerCredential](t, request(t, server, "POST", "/api/v1/workers", operator,
			map[string]any{"name": "dataset Worker", "projects": []string{"lab"}}, "", 201))
	}
	resident, remote := provision(), provision()
	const base = "/api/client/v1/projects/lab/datasets/"
	configure := func(owner, dataset string, binding store.DatasetAnalysisBinding, status int) {
		request(t, server, "PUT", base+dataset+"/analysis", owner, binding, "", status)
	}
	publish := func(owner, dataset string, arrival store.DatasetVersionArrival, status int) []byte {
		return request(t, server, "POST", base+dataset+"/version-arrivals", owner, arrival, "", status)
	}
	binding := store.DatasetAnalysisBinding{Method: store.CSVRecordsV1, WorkerID: resident.Worker.ID, WorkspaceKey: "samples"}
	configure(publisher, "public", binding, 204)

	workspace := t.TempDir()
	versions := filepath.Join(workspace, "dataset-versions")
	if err := os.Mkdir(versions, 0700); err != nil {
		t.Fatal(err)
	}
	version := func(id, expected, actual string) store.DatasetVersionArrival {
		hash := sha256.Sum256([]byte(expected))
		sum := hex.EncodeToString(hash[:])
		if err := os.WriteFile(filepath.Join(versions, sum+".csv"), []byte(actual), 0600); err != nil {
			t.Fatal(err)
		}
		return store.DatasetVersionArrival{Version: store.DatasetVersion(id), SHA256: sum}
	}
	first := version("v1", "name,score\nA,2\nB,3\n", "name,score\nA,2\nB,3\n")
	second := version("v2", "name,score\nC,5\n", "name,score\nC,5\n")
	corrupt := version("v3", "name,score\nD,8\n", "name,score\nD,9\n")
	next := version("v4", "name,score\nE,1\n", "name,score\nE,1\n")
	quota := 1
	placements := make([]store.DatasetPlacement, 0, 4)
	for _, arrival := range []store.DatasetVersionArrival{first, second, corrupt, next} {
		placements = append(placements, store.DatasetPlacement{
			Version: arrival.Version, SHA256: arrival.SHA256, WorkerID: resident.Worker.ID, WorkspaceKey: binding.WorkspaceKey,
		})
	}
	request(t, server, "PUT", "/api/v1/projects/lab/compute-policy", operator,
		store.ProjectComputePolicy{Quota: &quota, Datasets: placements}, "", 204)
	publish(publisher, "public", first, 409)
	binding.Enabled = true
	configure(publisher, "public", binding, 204)
	configure(reader, "public", binding, 409)
	publish(outsider, "public", first, 404)
	publish(reader, "public", first, 404)
	publish(publisher, "missing", first, 404)
	publish(publisher, "public", store.DatasetVersionArrival{Version: "unknown", SHA256: first.SHA256}, 409)
	publish(publisher, "public", store.DatasetVersionArrival{Version: first.Version, SHA256: second.SHA256}, 409)
	misplaced := binding
	misplaced.WorkerID = remote.Worker.ID
	configure(publisher, "misplaced", misplaced, 204)
	publish(publisher, "misplaced", first, 409)
	edge := second
	edge.Supersedes = &store.DatasetVersionPin{Version: first.Version, SHA256: first.SHA256}
	publish(publisher, "public", edge, 409) // predecessor is not recorded yet

	firstReceipt := parse[store.DatasetAnalysisReceipt](t, publish(publisher, "public", first, 200))
	if firstReceipt.Run == nil || firstReceipt.DatasetVersionArrival != first ||
		firstReceipt.Dataset != "public" || firstReceipt.Method != store.CSVRecordsV1 {
		t.Fatalf("unexpected publication receipt: %+v", firstReceipt)
	}
	server.Close()
	db.Close()
	server, db = startAPI()
	recovered := parse[store.DatasetAnalysisReceipt](t, publish(publisher, "public", first, 200))
	if recovered.Run == nil || *recovered.Run != *firstReceipt.Run {
		t.Fatalf("version delivery changed the original Run: %+v", recovered)
	}
	publish(publisher, "public", store.DatasetVersionArrival{Version: first.Version, SHA256: second.SHA256}, 409)
	configure(publisher, "same-version-label", binding, 204)
	publish(publisher, "same-version-label", edge, 409) // same project, different dataset
	configure(publisher, "cancelled-version", binding, 204)
	key, _ := json.Marshal([2]string{"cancelled-version", string(first.Version)})
	cancelledOp := fmt.Sprintf("dataset-arrival-%x", sha256.Sum256(key))
	request(t, server, "POST", "/api/client/v1/projects/lab/trial-submissions/"+cancelledOp+"/cancel", publisher, struct{}{}, "", 200)
	cancelled := parse[store.DatasetAnalysisReceipt](t, publish(publisher, "cancelled-version", first, 200))
	if cancelled.Status != store.TrialCancelledBeforeDispatch || cancelled.Run != nil {
		t.Fatalf("publish replaced cancelled receipt: %+v", cancelled)
	}
	publish(publisher, "cancelled-version", edge, 409) // no prior evidence was recorded

	impacts := func() store.DatasetImpacts {
		t.Helper()
		return parse[store.DatasetImpacts](t, request(t, server, "GET", "/api/client/v1/projects/lab/dataset-impacts", reader, nil, "", 200))
	}
	if got := impacts(); len(got.Notices) != 0 || got.ProjectID != "lab" {
		t.Fatalf("root publication invented an impact: %+v", got)
	}
	wrong := edge
	wrong.Supersedes = &store.DatasetVersionPin{Version: first.Version, SHA256: second.SHA256}
	publish(publisher, "public", wrong, 409)
	var verifyDesktop func(any)
	if os.Getenv("PERO_TEST_DATASET_IMPACT_DESKTOP") == "1" {
		if os.Getenv("PERO_TEST_DATASET_WORKER") == "" {
			t.Fatal("Desktop historical Run acceptance requires PERO_TEST_DATASET_WORKER")
		}
		verifyDesktop = openDatasetImpactDesktop(t, server.URL, reader, refreshFault, 0)
	}
	secondReceipt := parse[store.DatasetAnalysisReceipt](t, publish(publisher, "public", edge, 200))
	if secondReceipt.Run == nil || *secondReceipt.Run == *firstReceipt.Run {
		t.Fatalf("new version did not receive its own Run: %+v", secondReceipt)
	}
	view := impacts()
	if len(view.Notices) != 1 || view.Notices[0].Dataset != "public" ||
		view.Notices[0].From != *edge.Supersedes || view.Notices[0].To.Version != second.Version ||
		view.Notices[0].To.SHA256 != second.SHA256 || view.Notices[0].AffectedRun != *firstReceipt.Run {
		t.Fatalf("publication did not retain its exact old Run: %+v", view)
	}
	request(t, server, "GET", "/api/client/v1/projects/lab/dataset-impacts", outsider, nil, "", 404)
	unrelated := parse[store.DatasetImpacts](t, request(t, server, "GET", "/api/client/v1/projects/other/dataset-impacts", outsider, nil, "", 200))
	if len(unrelated.Notices) != 0 {
		t.Fatalf("unrelated project saw an impact: %+v", unrelated)
	}
	failedReceipt := parse[store.DatasetAnalysisReceipt](t, publish(publisher, "public", corrupt, 200))
	request(t, server, "GET", "/api/client/v1/tasks/"+firstReceipt.Run.TaskID, outsider, nil, "", 404)
	exact := fmt.Sprintf("/api/client/v1/tasks/%s/runs/%s?generation=", firstReceipt.Run.TaskID, firstReceipt.Run.RunID)
	request(t, server, "GET", exact+fmt.Sprint(firstReceipt.Run.Generation+1), reader, nil, "", 404)
	request(t, server, "GET", exact+fmt.Sprint(firstReceipt.Run.Generation), outsider, nil, "", 404)
	if binary := os.Getenv("PERO_TEST_DATASET_WORKER"); binary != "" {
		startDatasetWorker(t, binary, server.URL, resident.Token, workspace)
		for _, expected := range []struct {
			ref     *store.RunRef
			arrival store.DatasetVersionArrival
			count   int
			status  string
		}{
			{firstReceipt.Run, first, 2, "succeeded"},
			{secondReceipt.Run, second, 1, "succeeded"},
			{failedReceipt.Run, corrupt, 0, "failed"},
		} {
			run := waitDatasetRun(t, server, reader, *expected.ref, expected.status)
			if run.WorkerID != resident.Worker.ID || run.ComputeAdmission == nil ||
				run.ComputeAdmission.DatasetVersion != expected.arrival.Version {
				t.Fatalf("Run did not retain its authorized placement: %+v", run)
			}
			if expected.status == "failed" {
				continue
			}
			detail := parse[store.EventTail](t, request(t, server, "GET", "/api/client/v1/tasks/"+run.TaskID, reader, nil, "", 200))
			var found int
			for _, event := range detail.Events {
				var update struct {
					Content struct {
						Text string `json:"text"`
					} `json:"content"`
				}
				if event.Kind != "session_update" || json.Unmarshal(event.Data, &update) != nil {
					continue
				}
				result, ok := strings.CutPrefix(update.Content.Text, "PERO_DATA_VERSION_RESULT ")
				if !ok {
					continue
				}
				found++
				report := parse[struct {
					store.DatasetVersionArrival
					Count int `json:"record_count"`
				}](t, []byte(result))
				if report.DatasetVersionArrival != expected.arrival || report.Count != expected.count {
					t.Fatalf("result differs from independently known CSV: %+v", report)
				}
			}
			if found != 1 {
				t.Fatalf("expected one method result for %s, got %d", expected.arrival.Version, found)
			}
		}
		repeated := parse[store.DatasetAnalysisReceipt](t, publish(publisher, "public", corrupt, 200))
		if repeated.Run == nil || *repeated.Run != *failedReceipt.Run {
			t.Fatalf("failed Run was retried on duplicate event: %+v", repeated)
		}
	}
	var finding *notebookImpactFixture
	if notebook != nil {
		pin := exerciseDatasetFinding(t, notebook, server, publisher, reader, outsider, *firstReceipt.Run, *secondReceipt.Run, second.Version)
		finding = &pin
	}
	if verifyDesktop != nil {
		// A legitimate retried generation must already exist before the Desktop
		// opens the notice. Reused Task IDs must never select Task-current.
		retry, err := db.Dispatch(context.Background(), firstReceipt.Run.TaskID, resident.Worker.ID, "dataset-impact-retry")
		if err != nil || retry.ID == firstReceipt.Run.RunID || retry.Generation != firstReceipt.Run.Generation+1 {
			t.Fatalf("did not dispatch a new generation of the same Task: %+v %v", retry, err)
		}
		verifyDesktop(struct {
			store.DatasetImpact
			Finding *notebookImpactFixture
		}{store.DatasetImpact{
			Dataset: "public", From: *edge.Supersedes,
			To:          store.DatasetVersionPin{Version: second.Version, SHA256: second.SHA256},
			AffectedRun: *firstReceipt.Run,
			RunStatus:   "succeeded",
		}, finding})
	}
	// Replay from a legacy publisher omitting supersedes cannot lose or duplicate the edge.
	server.Close()
	if notebook != nil {
		notebook.rebind(t, "https://new.example.test")
	}
	replayServer, _ := startAPI()
	server = replayServer
	duplicate := parse[store.DatasetAnalysisReceipt](t, publish(publisher, "public", second, 200))
	if duplicate.Run == nil || *duplicate.Run != *secondReceipt.Run || duplicate.Supersedes == nil || *duplicate.Supersedes != *edge.Supersedes {
		t.Fatalf("replay did not preserve the original Run and edge: %+v", duplicate)
	}
	binding.Enabled = false
	configure(publisher, "public", binding, 204)
	publish(publisher, "public", next, 409)
	if got := impacts(); len(got.Notices) != 1 || got.Notices[0].AffectedRun != view.Notices[0].AffectedRun || got.Notices[0].PublishedAt != view.Notices[0].PublishedAt {
		t.Fatalf("pausing dispatch hid or rewrote history: %+v", got)
	}
	request(t, server, "GET", "/api/client/v1/projects/lab/dataset-impacts", outsider, nil, "", 404)
	binding.Enabled = true
	configure(publisher, "public", binding, 204)
	if got := impacts(); len(got.Notices) != 1 || got.Notices[0].AffectedRun != view.Notices[0].AffectedRun || got.Notices[0].PublishedAt != view.Notices[0].PublishedAt {
		t.Fatalf("re-enabled binding lost or rewrote history: %+v", got)
	}
	next.Supersedes = &store.DatasetVersionPin{Version: second.Version, SHA256: second.SHA256}
	publish(publisher, "public", next, 200)
	publish(publisher, "public", next, 200)
	cycle := first
	cycle.Supersedes = &store.DatasetVersionPin{Version: next.Version, SHA256: next.SHA256}
	publish(publisher, "public", cycle, 409) // The oldest publication cannot be rewritten.
	const lineageRoute = "/api/client/v1/projects/lab/dataset-impacts?lineage=1"
	request(t, server, "GET", lineageRoute, outsider, nil, "", 404)
	paths := parse[store.DatasetImpacts](t, request(t, server, "GET", lineageRoute, reader, nil, "", 200)).Notices
	if len(paths) != 3 || len(impacts().Notices) != 2 {
		t.Fatalf("Expected two direct edges and exactly one extra ancestor edge: %+v", paths)
	}
	var ancestor store.DatasetImpact
	for _, path := range paths {
		if path.To.Version == next.Version && path.From.Version == first.Version {
			ancestor = path
		}
	}
	if ancestor.From != *edge.Supersedes || ancestor.To.SHA256 != next.SHA256 ||
		ancestor.AffectedRun != *firstReceipt.Run || !slices.Equal(ancestor.Lineage, []string{string(second.Version)}) ||
		ancestor.LineageLimited {
		t.Fatalf("Transitive notice did not preserve the original Run or its exact version path: %+v", ancestor)
	}
	const findingRoute = "/api/client/v1/projects/lab/dataset-finding-impact"
	// v3 has similar data, but is not a member of the v1 → v2 → v4 lineage.
	request(t, server, "POST", findingRoute, reader,
		map[string]any{"dataset": "public", "version": next.Version, "sourceVersion": corrupt.Version}, "", 404)
	if finding != nil {
		scope := func(version, source store.DatasetVersion) map[string]any {
			result := map[string]any{"dataset": "public", "version": version}
			if source != "" {
				result["sourceVersion"] = source
			}
			return result
		}
		read := func(input map[string]any) string {
			return string(request(t, server, "POST", findingRoute, reader, input, "", 200))
		}
		if old := read(scope(second.Version, "")); !strings.Contains(old, "Checked the original version and exact digest.") {
			t.Fatalf("lost historical decision after changing public origin: %s", old)
		}
		if direct := read(scope(next.Version, "")); strings.Contains(direct, finding.Finding) {
			t.Fatalf("direct version inherited an unrelated source: %s", direct)
		}
		if latest := read(scope(next.Version, first.Version)); !strings.Contains(latest, finding.Finding) ||
			!strings.Contains(latest, `"reviews":[]`) {
			t.Fatalf("ancestor Finding was lost or inherited a previous decision: %s", latest)
		}
		if verifyDesktop != nil {
			openDatasetImpactDesktop(t, server.URL, reader, refreshFault, len(paths))(struct {
				store.DatasetImpact
				Finding *notebookImpactFixture
			}{ancestor, finding})
		}
	}
	// A long path is explicitly incomplete, not a guessed match to an older
	// result. Repeat the same bytes to prove the traversal uses version IDs.
	var extension []store.DatasetVersionArrival
	last := next
	for i := 5; i <= 19; i++ {
		arrival := store.DatasetVersionArrival{
			Version: store.DatasetVersion(fmt.Sprintf("v%d", i)), SHA256: next.SHA256,
			Supersedes: &store.DatasetVersionPin{Version: last.Version, SHA256: last.SHA256},
		}
		placements = append(placements, store.DatasetPlacement{
			Version: arrival.Version, SHA256: arrival.SHA256, WorkerID: resident.Worker.ID, WorkspaceKey: binding.WorkspaceKey,
		})
		extension = append(extension, arrival)
		last = arrival
	}
	request(t, server, "PUT", "/api/v1/projects/lab/compute-policy", operator,
		store.ProjectComputePolicy{Quota: &quota, Datasets: placements}, "", 204)
	for _, arrival := range extension {
		publish(publisher, "public", arrival, 200)
	}
	direct := impacts().Notices
	combined := parse[store.DatasetImpacts](t, request(t, server, "GET", lineageRoute, reader, nil, "", 200))
	var directWithLineage []store.DatasetVersion
	for _, notice := range combined.Notices {
		if len(notice.Lineage) == 0 {
			directWithLineage = append(directWithLineage, notice.To.Version)
		}
	}
	if len(direct) != 17 || !slices.EqualFunc(directWithLineage, direct,
		func(version store.DatasetVersion, notice store.DatasetImpact) bool {
			return version == notice.To.Version
		}) ||
		len(combined.Notices)-len(direct) != 50 || !combined.Truncated {
		t.Fatalf("Ancestor expansion crowded direct notices or exceeded its budget: direct=%v combined=%d truncated=%v",
			directWithLineage, len(combined.Notices), combined.Truncated)
	}
	forLatest := slices.DeleteFunc(combined.Notices, func(path store.DatasetImpact) bool { return path.To.Version != last.Version })
	if len(forLatest) != 8 || forLatest[7].From.Version != "v11" || !forLatest[7].LineageLimited {
		t.Fatalf("bounded history should stop and report the limit: %+v", forLatest)
	}
	request(t, server, "POST", findingRoute, reader,
		map[string]any{"dataset": "public", "version": last.Version, "sourceVersion": first.Version}, "", 404)
}

// Open Electron against the same running API before publishing the successor.
func openDatasetImpactDesktop(t *testing.T, origin, reader, refreshFault string, initialNotices int) func(any) {
	t.Helper()
	ready := filepath.Join(t.TempDir(), "overview-ready")
	ctx, cancel := context.WithTimeout(context.Background(), 3*time.Minute)
	t.Cleanup(cancel)
	cmd := exec.CommandContext(ctx, "node", "../../../tests/e2e/dataset-impacts.mjs")
	cmd.Env = append(os.Environ(), "PERO_DATASET_IMPACT_TEST_ORIGIN="+origin,
		"PERO_DATASET_IMPACT_TEST_READER="+reader, "PERO_DATASET_IMPACT_TEST_READY="+ready,
		"PERO_DATASET_IMPACT_TEST_REFRESH_FAULT="+refreshFault,
		fmt.Sprintf("PERO_DATASET_IMPACT_TEST_INITIAL_NOTICES=%d", initialNotices))
	var log bytes.Buffer
	cmd.Stdout, cmd.Stderr = &log, &log
	input, err := cmd.StdinPipe()
	if err != nil {
		t.Fatal(err)
	}
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	done := make(chan struct{})
	var waitErr error
	go func() {
		waitErr = cmd.Wait()
		close(done)
	}()
	t.Cleanup(func() { cancel(); <-done })
	tick := time.NewTicker(100 * time.Millisecond)
	defer tick.Stop()
	for {
		if _, err := os.Stat(ready); err == nil {
			break
		} else if !os.IsNotExist(err) {
			t.Fatal(err)
		}
		select {
		case <-tick.C:
		case <-done:
			t.Fatalf("Electron exited before opening Overview: %v\n%s", waitErr, &log)
		case <-ctx.Done():
			<-done
			t.Fatalf("Electron did not open Overview: %v\n%s", ctx.Err(), &log)
		}
	}
	return func(expected any) {
		t.Helper()
		if err := json.NewEncoder(input).Encode(expected); err != nil {
			t.Fatal(err)
		}
		input.Close()
		<-done
		if waitErr != nil {
			t.Fatalf("Electron impact acceptance: %v\n%s", waitErr, &log)
		}
	}
}

func startDatasetWorker(t *testing.T, binary, origin, token, workspace string) {
	t.Helper()
	python, err := exec.LookPath("python3.12")
	if err != nil {
		t.Fatal(err)
	}
	method, err := filepath.Abs("../../../apps/data/worker/csv_records.py")
	if err != nil {
		t.Fatal(err)
	}
	write := func(filename string, value any) string {
		t.Helper()
		path := filepath.Join(workspace, filename)
		data, err := json.Marshal(value)
		if err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, data, 0600); err != nil {
			t.Fatal(err)
		}
		return path
	}
	agents := write("agents.json", []map[string]any{{
		"id": "pero-data-csv-records-v1", "name": "CSV records v1", "command": python,
		"supervision": "gate", "args": []string{method, "--workspace", workspace},
	}})
	config := write("worker.json", map[string]any{"workspaces": map[string]string{"samples": workspace}, "agents_file": agents})
	log, err := os.Create(filepath.Join(workspace, "worker.log"))
	if err != nil {
		t.Fatal(err)
	}
	ctx, stop := context.WithCancel(context.Background())
	cmd := exec.CommandContext(ctx, binary)
	cmd.Env = append(os.Environ(), "PERO_CLOUD_URL="+origin, "PERO_WORKER_TOKEN="+token,
		"PERO_WORKER_CONFIG="+config, "PERO_WORKER_STATE="+filepath.Join(workspace, "worker-state.json"))
	cmd.Stdout, cmd.Stderr = log, log
	t.Cleanup(func() {
		stop()
		if cmd.Process != nil {
			_ = cmd.Wait()
		}
		_ = log.Close()
		if t.Failed() {
			data, _ := os.ReadFile(log.Name())
			t.Logf("dataset Worker log:\n%s", data)
		}
	})
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
}

func waitDatasetRun(t *testing.T, server *httptest.Server, token string, ref store.RunRef, want string) store.Run {
	t.Helper()
	ctx, stop := context.WithTimeout(context.Background(), 45*time.Second)
	defer stop()
	poll := time.NewTicker(150 * time.Millisecond)
	defer poll.Stop()
	path := fmt.Sprintf("/api/client/v1/tasks/%s/runs/%s?generation=%d", ref.TaskID, ref.RunID, ref.Generation)
	for {
		run := parse[store.Run](t, request(t, server, "GET", path, token, nil, "", 200))
		if run.Status == want {
			return run
		}
		if run.Status == "failed" || run.Status == "succeeded" || run.Status == "cancelled" {
			t.Fatalf("version Run reached %s, wanted %s: %s", run.Status, want, run.Summary)
		}
		select {
		case <-ctx.Done():
			t.Fatalf("version Run did not reach %s: %v", want, ctx.Err())
		case <-poll.C:
		}
	}
}
