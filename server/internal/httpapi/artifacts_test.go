package httpapi_test

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/phodal/pero/server/internal/artifacts"
	"github.com/phodal/pero/server/internal/httpapi"
	"github.com/phodal/pero/server/internal/store"
)

type artifactObjects struct {
	mu      sync.Mutex
	data    map[string][]byte
	corrupt bool
}

func (o *artifactObjects) Put(_ context.Context, e artifacts.Entry, r io.Reader) error {
	b, err := io.ReadAll(io.LimitReader(r, e.Bytes+1))
	if err != nil {
		return err
	}
	sum := sha256.Sum256(b)
	if int64(len(b)) != e.Bytes || "sha256:"+hex.EncodeToString(sum[:]) != e.SHA256 {
		return artifacts.ErrConflict
	}
	o.mu.Lock()
	defer o.mu.Unlock()
	if old, ok := o.data[e.ObjectKey]; ok && !bytes.Equal(old, b) {
		return artifacts.ErrConflict
	}
	o.data[e.ObjectKey] = b
	return nil
}
func (o *artifactObjects) Read(_ context.Context, e artifacts.Entry) ([]byte, error) {
	o.mu.Lock()
	defer o.mu.Unlock()
	if o.corrupt {
		return []byte("corrupt"), nil
	}
	b, ok := o.data[e.ObjectKey]
	if !ok {
		return nil, store.ErrNotFound
	}
	return bytes.Clone(b), nil
}

func TestArtifactCollectorAndAuthorizedDownload(t *testing.T) {
	ctx := context.Background()
	objects := &artifactObjects{data: map[string][]byte{}}
	var e artifacts.Export
	var db *store.Store
	var member, foreign string
	server := testAPI(t, func(s *store.Store) http.Handler {
		db = s
		e = seedArtifactExport(t, s, time.Minute)
		var err error
		_, member, err = s.CreateClient(ctx, "member", []string{"project"})
		if err != nil {
			t.Fatal(err)
		}
		_, foreign, err = s.CreateClient(ctx, "foreign", []string{"other"})
		if err != nil {
			t.Fatal(err)
		}
		reads := httpapi.HandlerWithArtifacts(s, "test-operator", objects)
		upload := httpapi.ArtifactCollectorHandler(s, objects, func(_ context.Context, token, id string) error {
			if token != "synthetic-collector-token" || id != e.ID {
				return errors.New("online identity fixture rejected")
			}
			return nil
		})
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			if strings.HasPrefix(r.URL.Path, "/api/artifact-export/") {
				upload.ServeHTTP(w, r)
			} else {
				reads.ServeHTTP(w, r)
			}
		})
	})
	list := "/api/client/v1/runs/" + e.Source.RunID + "/artifacts"
	request(t, server, "GET", list, "", nil, "", 401)
	request(t, server, "GET", list, foreign, nil, "", 404)
	request(t, server, "GET", "/api/artifact-export/v1/"+e.ID, member, nil, "", 403)
	request(t, server, "GET", "/api/artifact-export/v1/other", "synthetic-collector-token", nil, "", 403)
	request(t, server, "GET", "/api/artifact-export/v1/"+e.ID, "synthetic-collector-token", nil, "", 200)
	data := []byte("result")
	sum := sha256.Sum256(data)
	file, err := e.FileEntry(artifacts.EntryID("result.txt"), int64(len(data)), "sha256:"+hex.EncodeToString(sum[:]))
	if err != nil {
		t.Fatal(err)
	}
	m, err := artifacts.NewManifest(e.Source, e.Policy, e.ID, []artifacts.Entry{file}, nil, e.Quiescence.ObservedAt)
	if err != nil {
		t.Fatal(err)
	}
	request(t, server, "POST", "/api/artifact-export/v1/"+e.ID+"/commit", "synthetic-collector-token", m, "", 409)
	put := func(id, digest string, body []byte, want int) {
		t.Helper()
		req, _ := http.NewRequest(http.MethodPut, server.URL+"/api/artifact-export/v1/"+e.ID+"/files/"+id, bytes.NewReader(body))
		req.Header.Set("Authorization", "Bearer synthetic-collector-token")
		req.Header.Set("X-Artifact-Sha256", digest)
		resp, err := server.Client().Do(req)
		if err != nil {
			t.Fatal(err)
		}
		defer resp.Body.Close()
		if resp.StatusCode != want {
			b, _ := io.ReadAll(resp.Body)
			t.Fatalf("PUT=%d want%d %s", resp.StatusCode, want, b)
		}
	}
	put(artifacts.EntryID("not-selected"), file.SHA256, data, 400)
	put(file.ID, file.SHA256, data, 200)
	put(file.ID, file.SHA256, data, 200)
	request(t, server, "POST", "/api/artifact-export/v1/"+e.ID+"/commit", "synthetic-collector-token", m, "", 200)
	request(t, server, "POST", "/api/artifact-export/v1/"+e.ID+"/commit", "synthetic-collector-token", m, "", 200)
	listing := request(t, server, "GET", list, member, nil, "", 200)
	if bytes.Contains(listing, []byte("object_key")) || bytes.Contains(listing, []byte("pvc")) || !bytes.Contains(listing, []byte(m.Digest)) {
		t.Fatalf("unsafe list projection: %s", listing)
	}
	download := list + "/" + e.ID + "/files/" + file.ID
	request(t, server, "GET", download, foreign, nil, "", 404)
	request(t, server, "GET", list+"/"+e.ID+"/files/unknown", member, nil, "", 404)
	req, _ := http.NewRequest(http.MethodGet, server.URL+download, nil)
	req.Header.Set("Authorization", "Bearer "+member)
	resp, err := server.Client().Do(req)
	if err != nil {
		t.Fatal(err)
	}
	got, _ := io.ReadAll(resp.Body)
	_ = resp.Body.Close()
	if resp.StatusCode != 200 || !bytes.Equal(got, data) || !strings.HasPrefix(resp.Header.Get("Content-Disposition"), "attachment;") || resp.Header.Get("Content-Type") != "application/octet-stream" {
		t.Fatalf("download not an isolated exact attachment: %d %q", resp.StatusCode, got)
	}
	deliveries := "/api/client/v1/projects/project/coding-deliveries"
	ref := store.RunRef{TaskID: e.Source.TaskID, RunID: e.Source.RunID, Generation: e.Source.Generation}
	available := parse[struct {
		Runs []store.DeliveryRunChoice `json:"runs"`
	}](t, request(t, server, "GET", deliveries, member, nil, "", 200))
	if len(available.Runs) != 1 || available.Runs[0].RunRef != ref || available.Runs[0].WorkerName != "worker" {
		t.Fatalf("picker did not return the queued exact Run and its assigned worker: %+v", available.Runs)
	}
	manifest := store.DeliveryManifest{
		Title: "Artifact handoff", BaseSHA: e.Source.WorkspaceRevision, Analysis: &ref,
		Proposal: &store.DeliveryEvidence{ExportID: e.ID, FileID: file.ID, SHA256: strings.TrimPrefix(file.SHA256, "sha256:")},
	}
	wrongRef := manifest
	wrongGeneration := ref
	wrongGeneration.Generation++
	wrongRef.Analysis = &wrongGeneration
	request(t, server, "POST", deliveries, member, wrongRef, "wrong-run", 404)
	wrongFile := manifest
	wrongEvidence := *manifest.Proposal
	wrongEvidence.SHA256 = strings.Repeat("0", 64)
	wrongFile.Proposal = &wrongEvidence
	request(t, server, "POST", deliveries, member, wrongFile, "wrong-digest", 404)

	first := parse[store.DeliveryRecord](t, request(t, server, "POST", deliveries, member, manifest, "publish-handoff", 200))
	replay := parse[store.DeliveryRecord](t, request(t, server, "POST", deliveries, member, manifest, "publish-handoff", 200))
	if first.ID == "" || first.ID != replay.ID || !first.CreatedAt.Equal(replay.CreatedAt) {
		t.Fatalf("lost delivery response did not resolve to the original record: %s, %s", first.ID, replay.ID)
	}
	delivery := deliveries + "/" + first.ID
	preview := delivery + "/evidence/proposal"
	for _, path := range []string{deliveries, delivery, preview} {
		request(t, server, "GET", path, foreign, nil, "", 404)
	}
	view := parse[store.DeliveryView](t, request(t, server, "GET", delivery, member, nil, "", 200))
	if view.AnalysisRun == nil || view.AnalysisRun.RunRef != ref || view.AnalysisRun.WorkerID == "" || view.Proposal == nil || *view.Proposal != *manifest.Proposal {
		t.Fatalf("reopened delivery lost exact provenance: %+v", view)
	}
	evidence := parse[map[string]string](t, request(t, server, "GET", preview, member, nil, "", 200))
	if evidence["content"] != string(data) || evidence["sha256"] != file.SHA256 {
		t.Fatalf("delivery preview changed the committed content: %v", evidence)
	}
	changed := manifest
	changed.BaseSHA = strings.Repeat("0", 40)
	request(t, server, "POST", deliveries, member, changed, "publish-handoff", 409)
	request(t, server, "PUT", delivery, member, changed, "replace-baseline", 409)
	worker, _, err := db.CreateWorker(ctx, "implementation", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	task, err := db.CreateTask(ctx, store.Spec{Title: "Implement", Prompt: "Refine change", Acceptance: "inspect", ProjectID: "project", WorkspaceKey: "repo", AgentID: "fixture"}, "")
	if err != nil {
		t.Fatal(err)
	}
	run, err := db.Dispatch(ctx, task.ID, worker.ID, "")
	if err != nil {
		t.Fatal(err)
	}
	implementation := run.Ref()
	manifest.Implementation = &implementation
	request(t, server, "PUT", delivery, member, manifest, "append-implementation", 200)
	view = parse[store.DeliveryView](t, request(t, server, "GET", delivery, member, nil, "", 200))
	if view.AnalysisRun == nil || view.AnalysisRun.RunRef != ref || view.ImplementationRun == nil || view.ImplementationRun.RunRef != implementation {
		t.Fatalf("appending a stage lost exact provenance: %+v", view)
	}
	for index := range 50 {
		next := manifest
		next.Title = fmt.Sprintf("Delivery %d", index)
		request(t, server, "POST", deliveries, member, next, next.Title, 200)
	}
	page := parse[store.DeliveryPage](t, request(t, server, "GET", deliveries, member, nil, "", 200))
	if len(page.Deliveries) != 50 || page.NextCursor != page.Deliveries[49].ID {
		t.Fatalf("delivery list did not return a full first page and a stable cursor")
	}
	older := parse[store.DeliveryPage](t, request(t, server, "GET", deliveries+"?before="+page.NextCursor, member, nil, "", 200))
	if len(older.Deliveries) != 1 || older.Deliveries[0].ID != first.ID || older.NextCursor != "" {
		t.Fatalf("oldest saved delivery cannot be reopened: %+v", older)
	}
	objects.mu.Lock()
	objects.corrupt = true
	objects.mu.Unlock()
	request(t, server, "GET", download, member, nil, "", 500)
	request(t, server, "GET", preview, member, nil, "", 502)
	// A bogus caller-supplied project cannot authorize a different Run's files.
	if _, err = db.ClientArtifactExports(ctx, &store.Client{Projects: []string{"other"}}, e.Source.RunID); !errors.Is(err, store.ErrNotFound) {
		t.Fatal("manifest project bypass", err)
	}
	var plan artifacts.Export
	json.Unmarshal(request(t, server, "GET", "/api/artifact-export/v1/"+e.ID, "synthetic-collector-token", nil, "", 200), &plan)
	if plan.Manifest == nil || plan.Manifest.Digest != m.Digest {
		t.Fatal("lost commit response not recoverable through original plan")
	}
}

func TestProjectDeliveryPublishesExactWorkerOutputs(t *testing.T) {
	ctx := context.Background()
	var owner, reviewer, foreign string
	var originalAnalysis store.RunRef
	var db *store.Store
	stages := map[string]store.RunRef{}
	server := testAPI(t, func(s *store.Store) http.Handler {
		db = s
		for _, actor := range []struct {
			name, project string
			token         *string
		}{{"owner", "project", &owner}, {"reviewer", "project", &reviewer}, {"foreign", "other", &foreign}} {
			_, token, err := db.CreateClient(ctx, actor.name, []string{actor.project})
			if err != nil {
				t.Fatal(err)
			}
			*actor.token = token
		}
		for _, stage := range []string{"proposal", "candidate", "report"} {
			worker, _, err := db.CreateWorker(ctx, stage, []string{"project"}, nil)
			if err != nil {
				t.Fatal(err)
			}
			task, err := db.CreateTask(ctx, store.Spec{Title: stage, Prompt: "Produce output", Acceptance: "Exact evidence",
				ProjectID: "project", WorkspaceKey: "repo", AgentID: "fixture"}, stage)
			if err != nil {
				t.Fatal(err)
			}
			run, err := db.Dispatch(ctx, task.ID, worker.ID, "dispatch-"+stage)
			if err != nil {
				t.Fatal(err)
			}
			claimed, err := db.Claim(ctx, worker.ID, "instance", stage)
			if err != nil || claimed == nil || run.Ref() != claimed.Ref() {
				t.Fatalf("claim %s: %+v %v", stage, claimed, err)
			}
			if stage == "proposal" {
				originalAnalysis = run.Ref()
				if _, err := db.Complete(ctx, run.ID, worker.ID, "instance", run.Generation, store.Completion{Outcome: "reconcile"}); err != nil {
					t.Fatal(err)
				}
				if _, err := db.ResolveRun(ctx, originalAnalysis, store.RunReconciliationDecision{
					Disposition: store.RunConfirmedStopped, Evidence: "original analysis process stopped",
				}); err != nil {
					t.Fatal(err)
				}
				run, err = db.Dispatch(ctx, task.ID, worker.ID, "dispatch-proposal-retry")
				if err != nil {
					t.Fatal(err)
				}
				claimed, err = db.Claim(ctx, worker.ID, "instance", "proposal-retry")
				if err != nil || claimed == nil || run.Ref() != claimed.Ref() {
					t.Fatalf("claim analysis retry: %+v %v", claimed, err)
				}
			}
			run, err = db.Complete(ctx, run.ID, worker.ID, "instance", run.Generation, store.Completion{Outcome: "succeeded"})
			if err != nil {
				t.Fatal(err)
			}
			stages[stage] = run.Ref()
		}
		return httpapi.Handler(db, "test-operator")
	})
	base := strings.Repeat("a", 40)
	digest := func(content string) string { return fmt.Sprintf("%x", sha256.Sum256([]byte(content))) }
	analysis, implementation, staleVerification := stages["proposal"], stages["candidate"], stages["report"]
	manifest := store.DeliveryManifest{Title: "Archive and restore", BaseSHA: base, Analysis: &originalAnalysis,
		AnalysisRetry: &analysis, Implementation: &implementation}
	collection := "/api/client/v1/projects/project/coding-deliveries"
	var created store.DeliveryRecord
	if err := json.Unmarshal(request(t, server, "POST", collection, owner, manifest, "delivery", 200), &created); err != nil {
		t.Fatal(err)
	}
	route := collection + "/" + created.ID
	publish := func(kind, text string, run store.RunRef, want int) {
		t.Helper()
		request(t, server, "PUT", route+"/evidence/"+kind, owner,
			store.DeliveryOutput{Run: run, BaseSHA: base, SHA256: digest(text), Content: text}, "", want)
	}
	publish("proposal", "plan", originalAnalysis, 409)
	publish("proposal", "plan", analysis, 200)
	publish("proposal", "plan", analysis, 200)
	publish("proposal", "different plan", analysis, 409)
	publish("candidate", "patch", implementation, 200)
	manifest.Verification = &staleVerification
	request(t, server, "PUT", route, owner, manifest, "", 409)
	approved := true
	review := store.DeliveryReview{BaseSHA: base, PatchSHA256: digest("patch"), Approved: &approved}
	for _, token := range []string{owner, foreign} {
		request(t, server, "POST", route+"/review", token, review, "", 404)
	}
	otherPatch := review
	otherPatch.PatchSHA256 = digest("other")
	request(t, server, "POST", route+"/review", reviewer, otherPatch, "", 409)
	first := request(t, server, "POST", route+"/review", reviewer, review, "", 200)
	replay := request(t, server, "POST", route+"/review", reviewer, review, "", 200)
	if !bytes.Equal(first, replay) {
		t.Fatal("repeated review produced different receipts")
	}
	request(t, server, "PUT", route, owner, manifest, "", 409)
	worker, _, err := db.CreateWorker(ctx, "approved verification", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	task, err := db.CreateTask(ctx, store.Spec{Title: "Approved verification", Prompt: "Verify the patch", Acceptance: "Exact evidence",
		ProjectID: "project", WorkspaceKey: "repo", AgentID: "fixture",
		Tags: []string{"delivery:" + created.ID, "candidate-sha256:" + digest("patch")}}, "approved-verification")
	if err != nil {
		t.Fatal(err)
	}
	run, err := db.Dispatch(ctx, task.ID, worker.ID, "dispatch-approved-verification")
	if err != nil {
		t.Fatal(err)
	}
	claim, err := db.Claim(ctx, worker.ID, "instance", "approved-verification")
	if err != nil || claim == nil || claim.Ref() != run.Ref() {
		t.Fatalf("claim verification: %+v %v", claim, err)
	}
	verification := run.Ref()
	manifest.Verification = &verification
	request(t, server, "PUT", route, owner, manifest, "", 200)
	if _, err := db.Complete(ctx, run.ID, worker.ID, "instance", run.Generation, store.Completion{Outcome: "succeeded"}); err != nil {
		t.Fatal(err)
	}
	report := fmt.Sprintf(`{"passed":true,"base_sha":%q,"patch_sha256":%q,"checks":["HTTP","SQLite"]}`, base, digest("patch"))
	publish("report", strings.Replace(report, digest("patch"), digest("other"), 1), verification, 409)
	publish("report", report, verification, 200)
	var view store.DeliveryView
	if err := json.Unmarshal(request(t, server, "GET", route, reviewer, nil, "", 200), &view); err != nil {
		t.Fatal(err)
	}
	if view.AnalysisRun == nil || view.AnalysisRun.Reconciliation == nil ||
		view.AnalysisRun.RunRef != originalAnalysis || view.AnalysisRetryRun == nil || view.AnalysisRetryRun.RunRef != analysis {
		t.Fatal("publishing from analysis retry changed the original Run or reconciliation receipt")
	}
	for kind, run := range map[store.DeliveryOutputKind]store.RunRef{
		store.DeliveryProposal: analysis, store.DeliveryCandidate: implementation,
		store.DeliveryApproval: implementation, store.DeliveryReport: verification,
	} {
		endpoint := route + "/evidence/" + string(kind)
		request(t, server, "GET", endpoint, foreign, nil, "", 404)
		var output store.DeliveryOutputPreview
		if err := json.Unmarshal(request(t, server, "GET", endpoint, reviewer, nil, "", 200), &output); err != nil {
			t.Fatal(err)
		}
		if output.RunID != run.RunID || output.SHA256 != digest(output.Content) || view.Outputs[kind] != output.OutputRef {
			t.Fatalf("incorrect %s output link: %+v", kind, output.OutputRef)
		}
	}
}

func TestProjectDeliveryVerificationSurvivesLostReply(t *testing.T) {
	ctx := context.Background()
	dsn := testAPIDatabase(t)
	open := func() *store.Store {
		db, err := store.Open(ctx, dsn, time.Minute)
		if err != nil {
			t.Fatal(err)
		}
		t.Cleanup(db.Close)
		return db
	}
	db := open()
	_, owner, err := db.CreateClient(ctx, "Delivery owner", []string{"project"})
	if err != nil {
		t.Fatal(err)
	}
	reviewer, reviewerToken, err := db.CreateClient(ctx, "Reviewer", []string{"project"})
	if err != nil {
		t.Fatal(err)
	}
	coder, _, err := db.CreateWorker(ctx, "Coding Worker", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	verifier, _, err := db.CreateWorker(ctx, "Verification Worker", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	finishRun := func(stage string) store.RunRef {
		t.Helper()
		task, err := db.CreateTask(ctx, store.Spec{Title: stage, Prompt: "Produce evidence", Acceptance: "Fixed output",
			ProjectID: "project", WorkspaceKey: "coding", AgentID: "fixture"}, "")
		if err != nil {
			t.Fatal(err)
		}
		run, err := db.Dispatch(ctx, task.ID, coder.ID, "")
		if err != nil {
			t.Fatal(err)
		}
		claimed, err := db.Claim(ctx, coder.ID, "coder", stage)
		if err != nil || claimed == nil || claimed.Ref() != run.Ref() {
			t.Fatalf("claim %s: %+v, %v", stage, claimed, err)
		}
		if _, err := db.Complete(ctx, run.ID, coder.ID, "coder", run.Generation, store.Completion{Outcome: "succeeded"}); err != nil {
			t.Fatal(err)
		}
		return run.Ref()
	}
	analysis, implementation := finishRun("analysis"), finishRun("implementation")
	handler := httpapi.Handler(db, "test-operator")
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("X-Test-Drop-Reply") == "" {
			handler.ServeHTTP(w, r)
			return
		}
		result := httptest.NewRecorder()
		handler.ServeHTTP(result, r)
		if result.Code != http.StatusOK {
			http.Error(w, result.Body.String(), result.Code)
			return
		}
		// The real handler has committed, but the client never receives the reply.
		conn, _, err := w.(http.Hijacker).Hijack()
		if err != nil {
			t.Error(err)
			return
		}
		_ = conn.Close()
	}))
	t.Cleanup(server.Close)
	digest := func(content string) string { return fmt.Sprintf("%x", sha256.Sum256([]byte(content))) }
	base, patch := strings.Repeat("a", 40), strings.Repeat("x", 64*1024-1)+"\n"
	manifest := store.DeliveryManifest{Title: "Durable verification", BaseSHA: base, Analysis: &analysis, Implementation: &implementation,
		VerificationTarget: &store.DeliveryVerificationTarget{WorkerID: coder.ID, WorkspaceKey: "verify", AgentID: "fixture"}}
	collection := "/api/client/v1/projects/project/coding-deliveries"
	missing := manifest
	missing.VerificationTarget = &store.DeliveryVerificationTarget{WorkerID: "worker_missing", WorkspaceKey: "verify", AgentID: "fixture"}
	request(t, server, "POST", collection, owner, missing, "missing-worker", 404)
	foreignWorker, _, err := db.CreateWorker(ctx, "Foreign Worker", []string{"other"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	foreign := manifest
	foreign.VerificationTarget = &store.DeliveryVerificationTarget{WorkerID: foreignWorker.ID, WorkspaceKey: "verify", AgentID: "fixture"}
	request(t, server, "POST", collection, owner, foreign, "foreign-worker", 403)
	created := parse[store.DeliveryRecord](t, request(t, server, "POST", collection, owner, manifest, "delivery", 200))
	route := collection + "/" + created.ID
	changedTarget := manifest
	changedTarget.VerificationTarget = &store.DeliveryVerificationTarget{WorkerID: verifier.ID, WorkspaceKey: "verification", AgentID: "fixture"}
	request(t, server, "PUT", route, owner, changedTarget, "", 200)
	for _, entry := range []struct {
		kind, content string
		run           store.RunRef
	}{{"proposal", "plan", analysis}, {"candidate", patch, implementation}} {
		request(t, server, "PUT", route+"/evidence/"+entry.kind, owner,
			store.DeliveryOutput{Run: entry.run, BaseSHA: base, SHA256: digest(entry.content), Content: entry.content}, "", 200)
	}
	approved := true
	review := store.DeliveryReview{BaseSHA: base, PatchSHA256: digest(patch), Approved: &approved}
	request(t, server, "POST", route+"/review", owner, review, "", 404)
	before := parse[store.DeliveryView](t, request(t, server, "GET", route, owner, nil, "", 200))
	if before.Verification != nil {
		t.Fatal("verification dispatched before approval")
	}
	payload, err := json.Marshal(review)
	if err != nil {
		t.Fatal(err)
	}
	approveWithoutReply := func() error {
		approve, err := http.NewRequest(http.MethodPost, server.URL+route+"/review", bytes.NewReader(payload))
		if err != nil {
			return err
		}
		approve.Header.Set("Authorization", "Bearer "+reviewerToken)
		approve.Header.Set("Content-Type", "application/json")
		approve.Header.Set("X-Test-Drop-Reply", "yes")
		reply, err := server.Client().Do(approve)
		if reply != nil {
			reply.Body.Close()
			return fmt.Errorf("unexpected approval response: HTTP %d", reply.StatusCode)
		}
		return err
	}
	start, replies := make(chan struct{}), make(chan error, 2)
	for range 2 {
		go func() {
			<-start
			replies <- approveWithoutReply()
		}()
	}
	close(start)
	for range 2 {
		if err := <-replies; !errors.Is(err, io.EOF) {
			t.Fatalf("expected lost response from concurrent approval, got %v", err)
		}
	}
	op, err := reviewer.TrialOperation("project", created.ID+"-verification")
	if err != nil {
		t.Fatal(err)
	}
	original, err := db.TrialReceipt(ctx, op)
	if err != nil || original.Run == nil {
		t.Fatalf("approval did not commit a Run receipt: %+v, %v", original, err)
	}
	server.Close()
	db.Close()

	restartedDB := open()
	restarted := httptest.NewServer(httpapi.Handler(restartedDB, "test-operator"))
	t.Cleanup(restarted.Close)
	view := parse[store.DeliveryView](t, request(t, restarted, "GET", route, owner, nil, "", 200))
	if view.Verification == nil || *view.Verification != *original.Run || view.VerificationRun == nil ||
		view.VerificationRun.WorkerID != verifier.ID || view.VerificationRun.Status != "queued" {
		t.Fatalf("restarted control plane lost the original verification: %+v", view)
	}
	approval := request(t, restarted, "POST", route+"/review", reviewerToken, review, "", 200)
	saved := parse[store.DeliveryOutputPreview](t, request(t, restarted, "GET", route+"/evidence/approval", owner, nil, "", 200))
	var compact bytes.Buffer
	if err := json.Compact(&compact, []byte(saved.Content)); err != nil {
		t.Fatal(err)
	}
	if parse[store.DeliveryDecision](t, approval).ReviewerID != reviewer.ID ||
		!bytes.Equal(bytes.TrimSpace(approval), compact.Bytes()) {
		t.Fatal("replayed approval differs from saved decision")
	}
	frozen := manifest
	frozen.Verification = view.Verification
	request(t, restarted, "PUT", route, owner, frozen, "", 409)
	claim, err := restartedDB.Claim(ctx, verifier.ID, "verifier", "first")
	if err != nil || claim == nil || claim.Ref() != *original.Run {
		t.Fatalf("worker claim did not use original Run: %+v, %v", claim, err)
	}
	if !strings.HasSuffix(claim.Spec.Prompt, patch) || !strings.Contains(claim.Spec.Prompt, review.PatchSHA256) {
		t.Fatal("the original claim did not supply the exact approved patch and digest")
	}
	request(t, restarted, "POST", route+"/review", reviewerToken, review, "", 200)
	if _, err := restartedDB.Complete(ctx, claim.ID, verifier.ID, "verifier", claim.Generation, store.Completion{Outcome: "succeeded"}); err != nil {
		t.Fatal(err)
	}
	if duplicate, err := restartedDB.Claim(ctx, verifier.ID, "verifier", "second"); err != nil || duplicate != nil {
		t.Fatalf("replayed approval left another verification to execute: %+v, %v", duplicate, err)
	}
	report := fmt.Sprintf(`{"passed":true,"base_sha":%q,"patch_sha256":%q,"checks":["HTTP"]}`, base, digest(patch))
	request(t, restarted, "PUT", route+"/evidence/report", owner,
		store.DeliveryOutput{Run: *original.Run, BaseSHA: base, SHA256: digest(report), Content: report}, "", 200)
}

func TestProjectDeliveryVerificationTargetFaultMapping(t *testing.T) {
	ctx := context.Background()
	dsn := testAPIDatabase(t)
	db, err := store.Open(ctx, dsn, time.Minute)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(db.Close)
	_, owner, err := db.CreateClient(ctx, "owner", []string{"project"})
	if err != nil {
		t.Fatal(err)
	}
	_, reviewer, err := db.CreateClient(ctx, "reviewer", []string{"project"})
	if err != nil {
		t.Fatal(err)
	}
	coder, _, err := db.CreateWorker(ctx, "coder", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	verifier, _, err := db.CreateWorker(ctx, "verifier", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	finish := func(label string) store.RunRef {
		t.Helper()
		task, err := db.CreateTask(ctx, store.Spec{Title: label, Prompt: "evidence", Acceptance: "ok",
			ProjectID: "project", WorkspaceKey: "coding", AgentID: "fixture"}, "")
		if err != nil {
			t.Fatal(err)
		}
		run, err := db.Dispatch(ctx, task.ID, coder.ID, "")
		if err != nil {
			t.Fatal(err)
		}
		claimed, err := db.Claim(ctx, coder.ID, "coder", label)
		if err != nil || claimed == nil {
			t.Fatalf("claim %s: %+v %v", label, claimed, err)
		}
		if _, err := db.Complete(ctx, run.ID, coder.ID, "coder", run.Generation, store.Completion{Outcome: "succeeded"}); err != nil {
			t.Fatal(err)
		}
		return run.Ref()
	}
	analysis, implementation := finish("analysis"), finish("implementation")
	server := httptest.NewServer(httpapi.Handler(db, "test-operator"))
	t.Cleanup(server.Close)
	base, patch := strings.Repeat("a", 40), "candidate"
	digest := func(content string) string { return fmt.Sprintf("%x", sha256.Sum256([]byte(content))) }
	manifest := store.DeliveryManifest{Title: "Target fault", BaseSHA: base, Analysis: &analysis, Implementation: &implementation,
		VerificationTarget: &store.DeliveryVerificationTarget{WorkerID: verifier.ID, WorkspaceKey: "verify", AgentID: "fixture"}}
	collection := "/api/client/v1/projects/project/coding-deliveries"
	created := parse[store.DeliveryRecord](t, request(t, server, "POST", collection, owner, manifest, "target-fault", 200))
	route := collection + "/" + created.ID
	for _, entry := range []struct {
		kind, content string
		run           store.RunRef
	}{{"proposal", "plan", analysis}, {"candidate", patch, implementation}} {
		request(t, server, "PUT", route+"/evidence/"+entry.kind, owner,
			store.DeliveryOutput{Run: entry.run, BaseSHA: base, SHA256: digest(entry.content), Content: entry.content}, "", 200)
	}
	admin, err := pgxpool.New(ctx, dsn)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(admin.Close)
	if _, err := admin.Exec(ctx, `DELETE FROM workers WHERE id=$1`, verifier.ID); err != nil {
		t.Fatal(err)
	}
	approved := true
	review := store.DeliveryReview{BaseSHA: base, PatchSHA256: digest(patch), Approved: &approved}
	body := parse[map[string]string](t, request(t, server, "POST", route+"/review", reviewer, review, "", 409))
	if body["error"] != store.ErrVerificationTarget.Error() {
		t.Fatalf("approval fault = %q, want verification target message", body["error"])
	}
	replacement, _, err := db.CreateWorker(ctx, "replacement", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	manifest.VerificationTarget = &store.DeliveryVerificationTarget{WorkerID: replacement.ID, WorkspaceKey: "verify", AgentID: "fixture"}
	request(t, server, "PUT", route, owner, manifest, "", 200)
	request(t, server, "POST", route+"/review", reviewer, review, "", 200)
	view := parse[store.DeliveryView](t, request(t, server, "GET", route, owner, nil, "", 200))
	if view.Verification == nil || view.VerificationRun == nil || view.VerificationRun.WorkerID != replacement.ID {
		t.Fatalf("HTTP recovery did not dispatch replacement Run: %+v", view)
	}
}

func seedArtifactExport(t *testing.T, s *store.Store, lifetime time.Duration) artifacts.Export {
	t.Helper()
	ctx := context.Background()
	w, _, err := s.CreateWorker(ctx, "worker", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	task, err := s.CreateTask(ctx, store.Spec{Title: "Artifact", Prompt: "Produce file", Acceptance: "inspect", ProjectID: "project", WorkspaceKey: "repo", AgentID: "fixture"}, "")
	if err != nil {
		t.Fatal(err)
	}
	run, err := s.Dispatch(ctx, task.ID, w.ID, "")
	if err != nil {
		t.Fatal(err)
	}
	source := artifacts.Source{ProjectID: "project", TaskID: task.ID, RunID: run.ID, Generation: run.Generation, ClusterID: "cluster", Namespace: "project", SandboxUID: "sandbox", PodUID: "pod", PVCName: "volume", PVCUID: "pvc", VolumeName: "pv", ImageDigest: "sha256:" + strings.Repeat("a", 64), TemplateDigest: "sha256:" + strings.Repeat("b", 64), WorkspaceRevision: strings.Repeat("c", 40)}
	e, err := s.ReserveArtifactExport(ctx, source, artifacts.Policy{Paths: []string{"result.txt"}, MaxFiles: 1, MaxFileBytes: 16, MaxTotalBytes: 16}, "export.v1")
	if err != nil {
		t.Fatal(err)
	}
	e, err = s.BeginArtifactExport(ctx, e.ID, e.Version, artifacts.Quiescence{PodUID: source.PodUID, PVCUID: source.PVCUID, VolumeName: source.VolumeName, ComputeReleaseDigest: source.ImageDigest, StorageFenceDigest: source.TemplateDigest, ObservedAt: e.CreatedAt})
	if err != nil {
		t.Fatal(err)
	}
	deadline := time.Now().Add(lifetime)
	j := artifacts.CollectorJob{ServiceAccount: "collector", ServiceAccountUID: "collector-sa", Name: "collector", Namespace: source.Namespace, ConfigDigest: source.ImageDigest, ExpiresAt: deadline}
	e, err = s.SaveArtifactCollectorJob(ctx, e.ID, e.Version, j)
	if err != nil {
		t.Fatal(err)
	}
	j.UID = "collector-job"
	e, err = s.SaveArtifactCollectorJob(ctx, e.ID, e.Version, j)
	if err != nil {
		t.Fatal(err)
	}
	e, err = s.BindArtifactCollector(ctx, e.ID, e.Version, artifacts.CollectorAuthority{PodName: "collector", JobUID: "collector-job", Namespace: source.Namespace, ServiceAccount: "collector", ServiceAccountUID: "collector-sa", PodUID: "collector-pod", Audience: artifacts.CollectorAudience, ExpiresAt: deadline})
	if err != nil {
		t.Fatal(err)
	}
	return e
}

func TestArtifactCollectorStalledBodyReleasesTransport(t *testing.T) {
	objects := &artifactObjects{data: map[string][]byte{}}
	var e artifacts.Export
	finished := make(chan struct{})
	server := testAPI(t, func(db *store.Store) http.Handler {
		e = seedArtifactExport(t, db, 500*time.Millisecond)
		handler := httpapi.ArtifactCollectorHandler(db, objects, func(context.Context, string, string) error { return nil })
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { defer close(finished); handler.ServeHTTP(w, r) })
	})
	conn, err := net.Dial("tcp", strings.TrimPrefix(server.URL, "http://"))
	if err != nil {
		t.Fatal(err)
	}
	defer conn.Close()
	sum := sha256.Sum256([]byte("result"))
	fmt.Fprintf(conn, "PUT /api/artifact-export/v1/%s/files/%s HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer synthetic\r\nContent-Length: 6\r\nX-Artifact-Sha256: sha256:%x\r\n\r\nr", e.ID, artifacts.EntryID("result.txt"), sum)
	select {
	case <-finished:
	case <-time.After(3 * time.Second):
		t.Fatal("stalled collector retained handler beyond authority deadline")
	}
	objects.mu.Lock()
	defer objects.mu.Unlock()
	if len(objects.data) != 0 {
		t.Fatal("partial body became a verified object")
	}
}

func TestRetainedMethodArtifactDownload(t *testing.T) {
	ctx := t.Context()
	var db *store.Store
	server := testAPI(t, func(s *store.Store) http.Handler {
		db = s
		return httpapi.HandlerWithArtifacts(s, "operator", nil)
	})
	_, member, err := db.CreateClient(ctx, "reader", []string{"battery"})
	if err != nil {
		t.Fatal(err)
	}
	_, foreign, err := db.CreateClient(ctx, "another project", []string{"other"})
	if err != nil {
		t.Fatal(err)
	}
	worker, _, err := db.CreateWorker(ctx, "method worker", []string{"battery"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	method := strings.Repeat("a", 64)
	task, err := db.CreateTask(ctx, store.Spec{ProjectID: "battery", Title: "Discharge", WorkspaceKey: "lab", AgentID: "pybamm-sweep-v1", Prompt: `PERO_PYBAMM_V1 {"experiment":"c20-t308","method_sha256":"` + method + `"}`, Acceptance: "Read result"}, "")
	if err != nil {
		t.Fatal(err)
	}
	run, err := db.Dispatch(ctx, task.ID, worker.ID, "")
	if err != nil {
		t.Fatal(err)
	}
	claim, err := db.Claim(ctx, worker.ID, "process", "claim")
	if err != nil || claim == nil || claim.ID != run.ID {
		t.Fatalf("claim: %v, %v", claim, err)
	}
	const session = "f2c5fb66-6b5a-4f0b-be5a-19372db95701"
	const path = "pybamm-results/" + session + "/result.jsonl"
	series := "[" + strings.Repeat("1,", 60) + "1]"
	content := `{"method_id":"pybamm-dfn-chen2020-v1","method_sha256":"` + method + `","experiment":{"id":"c20-t308"},"time_s":` + series + `,"voltage_v":` + series + `,"current_a":` + series + `,"discharge_capacity_ah":` + series + `}` + "\n"
	hash := fmt.Sprintf("%x", sha256.Sum256([]byte(content)))
	receipt, err := json.Marshal(map[string]string{"content": content, "sha256": hash, "session": session, "path": path})
	if err != nil {
		t.Fatal(err)
	}
	events := []store.Event{{Seq: 1, Kind: "session_ready", Data: json.RawMessage(`{"sessionId":"` + session + `"}`)}}
	for _, message := range []string{`PERO_PYBAMM_START {"session":"` + session + `","experiment":"c20-t308"}`, "PERO_PYBAMM_RESULT " + string(receipt)} {
		update, err := json.Marshal(map[string]any{"sessionUpdate": "agent_message_chunk", "content": map[string]string{"type": "text", "text": message}})
		if err != nil {
			t.Fatal(err)
		}
		events = append(events, store.Event{Seq: int64(len(events) + 1), Kind: "session_update", Data: update})
	}
	if _, err = db.AppendEvents(ctx, run.ID, worker.ID, "process", run.Generation, events); err != nil {
		t.Fatal(err)
	}
	list := "/api/client/v1/runs/" + run.ID + "/artifacts"
	file := list + "/pybamm-result/files/result.jsonl"
	request(t, server, "GET", file, member, nil, "", 404)
	if _, err = db.Complete(ctx, run.ID, worker.ID, "process", run.Generation, store.Completion{Outcome: "succeeded"}); err != nil {
		t.Fatal(err)
	}
	index := request(t, server, "GET", list, member, nil, "", 200)
	if !bytes.Contains(index, []byte(path)) || !bytes.Contains(index, []byte("sha256:"+hash)) {
		t.Fatalf("missing delivery: %s", index)
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, server.URL+file, nil)
	if err != nil {
		t.Fatal(err)
	}
	req.Header.Set("Authorization", "Bearer "+member)
	response, err := server.Client().Do(req)
	if err != nil {
		t.Fatal(err)
	}
	defer response.Body.Close()
	body, err := io.ReadAll(response.Body)
	if err != nil || response.StatusCode != http.StatusOK || string(body) != content || response.Header.Get("Cache-Control") != "private, no-store" {
		t.Fatalf("invalid method download: status %d, bytes %d, error %v", response.StatusCode, len(body), err)
	}
	request(t, server, "GET", list, foreign, nil, "", 404)
	request(t, server, "GET", file, foreign, nil, "", 404)
}
