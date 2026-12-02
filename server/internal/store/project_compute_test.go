package store

import (
	"context"
	"testing"
)

func TestProjectComputeQuotaAcrossWorkers(t *testing.T) {
	s, _ := integrationStore(t)
	ctx := context.Background()
	first, _ := mustWorker(t, s, "lab")
	second, _ := mustWorker(t, s, "lab")
	quota := 1
	if err := s.ConfigureProjectCompute(ctx, "lab", ProjectComputePolicy{Quota: &quota}); err != nil {
		t.Fatal(err)
	}
	// Plain Tasks in an admitted project also spend the project's quota.
	_, firstRun := taskRun(t, s, "lab", first.ID)
	_, secondRun := taskRun(t, s, "lab", second.ID)
	type claim struct {
		run *Run
		err error
	}
	begin := make(chan struct{})
	results := make(chan claim, 2)
	for _, worker := range []Worker{first, second} {
		go func() {
			<-begin
			run, err := s.Claim(ctx, worker.ID, "worker", "concurrent")
			results <- claim{run, err}
		}()
	}
	close(begin)
	var admitted *Run
	for range 2 {
		result := <-results
		if result.err != nil {
			t.Fatal(result.err)
		}
		if result.run != nil {
			if admitted != nil {
				t.Fatal("two Workers spent the same project quota")
			}
			admitted = result.run
		}
	}
	if admitted == nil || admitted.ComputeAdmission == nil || admitted.ComputeAdmission.ActiveBefore != 0 {
		t.Fatalf("missing quota admission receipt: %+v", admitted)
	}
	waiting := secondRun
	if admitted.ID == secondRun.ID {
		waiting = firstRun
	}
	if _, err := s.Complete(ctx, admitted.ID, admitted.WorkerID, admitted.InstanceID, admitted.Generation, Completion{Outcome: "reconcile", Summary: "execution outcome unknown"}); err != nil {
		t.Fatal(err)
	}
	if run, err := s.Claim(ctx, waiting.targetWorkerID, "worker", "unknown-outcome"); err != nil || run != nil {
		t.Fatalf("uncertain execution released a quota slot: %v %v", run, err)
	}
	if _, err := s.ResolveRun(ctx, admitted.Ref(), RunReconciliationDecision{Disposition: RunConfirmedStopped, Evidence: "operator verified process exit"}); err != nil {
		t.Fatal(err)
	}
	if run, err := s.Claim(ctx, waiting.targetWorkerID, "worker", "confirmed-stop"); err != nil || run == nil || run.ID != waiting.ID {
		t.Fatalf("confirmed stop did not release the quota slot: %v %v", run, err)
	}
}
