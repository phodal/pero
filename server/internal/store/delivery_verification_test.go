package store

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"testing"
)

func TestDeliveryVerificationTargetWriteAndRecovery(t *testing.T) {
	s, _ := integrationStore(t)
	ctx := context.Background()
	owner, _, err := s.CreateClient(ctx, "owner", []string{"project"})
	if err != nil {
		t.Fatal(err)
	}
	reviewer, _, err := s.CreateClient(ctx, "reviewer", []string{"project"})
	if err != nil {
		t.Fatal(err)
	}
	coder, _, err := s.CreateWorker(ctx, "coder", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	foreign, _, err := s.CreateWorker(ctx, "foreign", []string{"other"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	finish := func(label string) RunRef {
		t.Helper()
		task, err := s.CreateTask(ctx, Spec{Title: label, Prompt: "evidence", Acceptance: "ok",
			ProjectID: "project", WorkspaceKey: "coding", AgentID: "fixture"}, "")
		if err != nil {
			t.Fatal(err)
		}
		run, err := s.Dispatch(ctx, task.ID, coder.ID, "")
		if err != nil {
			t.Fatal(err)
		}
		claimed, err := s.Claim(ctx, coder.ID, "coder", label)
		if err != nil || claimed == nil || claimed.Ref() != run.Ref() {
			t.Fatalf("claim %s: %+v %v", label, claimed, err)
		}
		if _, err := s.Complete(ctx, run.ID, coder.ID, "coder", run.Generation, Completion{Outcome: "succeeded"}); err != nil {
			t.Fatal(err)
		}
		return run.Ref()
	}
	analysis, implementation := finish("analysis"), finish("implementation")
	base := "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
	digest := func(content string) string {
		sum := sha256.Sum256([]byte(content))
		return hex.EncodeToString(sum[:])
	}
	patch := "candidate patch"
	manifest := func(target *DeliveryVerificationTarget) DeliveryManifest {
		return DeliveryManifest{Title: "Verification target", BaseSHA: base, Analysis: &analysis, Implementation: &implementation,
			VerificationTarget: target}
	}
	missing := DeliveryVerificationTarget{WorkerID: "worker_missing", WorkspaceKey: "verify", AgentID: "fixture"}
	if _, err := s.ClientWriteDelivery(ctx, &owner, "project", "", "missing-worker", manifest(&missing)); !errors.Is(err, ErrNotFound) {
		t.Fatalf("missing Worker create = %v, want ErrNotFound", err)
	}
	foreignTarget := DeliveryVerificationTarget{WorkerID: foreign.ID, WorkspaceKey: "verify", AgentID: "fixture"}
	if _, err := s.ClientWriteDelivery(ctx, &owner, "project", "", "foreign-worker", manifest(&foreignTarget)); !errors.Is(err, ErrForbidden) {
		t.Fatalf("foreign Worker create = %v, want ErrForbidden", err)
	}
	deviceOwner, _, err := s.CreateClient(ctx, "device owner", []string{"project"})
	if err != nil {
		t.Fatal(err)
	}
	enrollment := enrollmentRequest()
	enrollment.Projects = []string{"project"}
	enrollment.Capabilities = []WorkerCapability{{ProjectID: "project", WorkspaceKey: "verify", AgentID: "fixture"}}
	authorized, err := enrollment.Authorize(&deviceOwner)
	if err != nil {
		t.Fatal(err)
	}
	enrolled, _, err := s.EnrollWorker(ctx, authorized)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := s.pool.Exec(ctx, `UPDATE clients SET projects=ARRAY['other'] WHERE id=$1`, deviceOwner.ID); err != nil {
		t.Fatal(err)
	}
	revokedTarget := DeliveryVerificationTarget{WorkerID: enrolled.ID, WorkspaceKey: "verify", AgentID: "fixture"}
	if _, err := s.ClientWriteDelivery(ctx, &owner, "project", "", "revoked-worker", manifest(&revokedTarget)); !errors.Is(err, ErrForbidden) {
		t.Errorf("Worker with revoked owner grant create = %v, want ErrForbidden", err)
	}

	seed := func(name string) (DeliveryRecord, Worker) {
		t.Helper()
		verifier, _, err := s.CreateWorker(ctx, name, []string{"project"}, nil)
		if err != nil {
			t.Fatal(err)
		}
		target := DeliveryVerificationTarget{WorkerID: verifier.ID, WorkspaceKey: "verify", AgentID: "fixture"}
		created, err := s.ClientWriteDelivery(ctx, &owner, "project", "", name, manifest(&target))
		if err != nil {
			t.Fatal(err)
		}
		for _, entry := range []struct {
			kind    DeliveryOutputKind
			content string
			run     RunRef
		}{{DeliveryProposal, "plan", analysis}, {DeliveryCandidate, patch, implementation}} {
			if _, err := s.ClientPublishDeliveryOutput(ctx, &owner, "project", created.ID, entry.kind, DeliveryOutput{
				Run: entry.run, BaseSHA: base, SHA256: digest(entry.content), Content: entry.content,
			}); err != nil {
				t.Fatal(err)
			}
		}
		return created, verifier
	}
	approved := true
	review := DeliveryReview{BaseSHA: base, PatchSHA256: digest(patch), Approved: &approved}

	deletedDelivery, deletedWorker := seed("deleted-worker")
	if _, err := s.pool.Exec(ctx, `DELETE FROM workers WHERE id=$1`, deletedWorker.ID); err != nil {
		t.Fatal(err)
	}
	replay, err := s.ClientWriteDelivery(ctx, &owner, "project", "", "deleted-worker", deletedDelivery.DeliveryManifest)
	if err != nil || replay.ID != deletedDelivery.ID {
		t.Errorf("create receipt after Worker deletion did not recover %s: %s, %v", deletedDelivery.ID, replay.ID, err)
	}
	if _, err := s.ClientReviewDelivery(ctx, &reviewer, "project", deletedDelivery.ID, review); !errors.Is(err, ErrVerificationTarget) {
		t.Fatalf("deleted Worker approval = %v, want ErrVerificationTarget", err)
	}

	forbiddenDelivery, forbiddenWorker := seed("forbidden-worker")
	if _, err := s.pool.Exec(ctx, `UPDATE workers SET projects='{other}' WHERE id=$1`, forbiddenWorker.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := s.ClientReviewDelivery(ctx, &reviewer, "project", forbiddenDelivery.ID, review); !errors.Is(err, ErrVerificationTarget) {
		t.Fatalf("forbidden Worker approval = %v, want ErrVerificationTarget", err)
	}

	ineligibleDelivery, ineligibleWorker := seed("ineligible-worker")
	if _, err := s.pool.Exec(ctx, `UPDATE workers SET runtime_only=true WHERE id=$1`, ineligibleWorker.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := s.ClientReviewDelivery(ctx, &reviewer, "project", ineligibleDelivery.ID, review); !errors.Is(err, ErrWorkerIneligible) {
		t.Fatalf("ineligible Worker approval = %v, want ErrWorkerIneligible", err)
	}
	if _, err := s.pool.Exec(ctx, `UPDATE workers SET runtime_only=false WHERE id=$1`, ineligibleWorker.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := s.ClientReviewDelivery(ctx, &reviewer, "project", ineligibleDelivery.ID, review); err != nil {
		t.Fatal(err)
	}
	view, err := s.ClientDelivery(ctx, &owner, "project", ineligibleDelivery.ID)
	if err != nil || view.Verification == nil {
		t.Fatalf("retryable Worker did not dispatch: %+v %v", view, err)
	}

	recoverDelivery, badWorker := seed("recover-worker")
	if _, err := s.pool.Exec(ctx, `DELETE FROM workers WHERE id=$1`, badWorker.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := s.ClientReviewDelivery(ctx, &reviewer, "project", recoverDelivery.ID, review); !errors.Is(err, ErrVerificationTarget) {
		t.Fatalf("pre-recovery approval = %v, want ErrVerificationTarget", err)
	}
	replacement, _, err := s.CreateWorker(ctx, "replacement", []string{"project"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	recovered := manifest(&DeliveryVerificationTarget{WorkerID: replacement.ID, WorkspaceKey: "verify", AgentID: "fixture"})
	if _, err := s.ClientWriteDelivery(ctx, &owner, "project", recoverDelivery.ID, "", recovered); err != nil {
		t.Fatal(err)
	}
	if _, err := s.ClientReviewDelivery(ctx, &reviewer, "project", recoverDelivery.ID, review); err != nil {
		t.Fatal(err)
	}
	recoveredView, err := s.ClientDelivery(ctx, &owner, "project", recoverDelivery.ID)
	if err != nil || recoveredView.Verification == nil || recoveredView.VerificationRun == nil ||
		recoveredView.VerificationRun.WorkerID != replacement.ID {
		t.Fatalf("recovery did not dispatch exactly one replacement Run: %+v %v", recoveredView, err)
	}
	op, err := reviewer.TrialOperation("project", recoverDelivery.ID+"-verification")
	if err != nil {
		t.Fatal(err)
	}
	receipt, err := s.TrialReceipt(ctx, op)
	if err != nil || receipt.Run == nil || *receipt.Run != *recoveredView.Verification {
		t.Fatalf("expected one trial Run after recovery: %+v %v", receipt, err)
	}
	frozen := recovered
	frozen.VerificationTarget = &DeliveryVerificationTarget{WorkerID: coder.ID, WorkspaceKey: "verify", AgentID: "fixture"}
	if _, err := s.ClientWriteDelivery(ctx, &owner, "project", recoverDelivery.ID, "", frozen); !errors.Is(err, ErrConflict) {
		t.Fatalf("post-approval target change = %v, want ErrConflict", err)
	}
	frozen.VerificationTarget = &missing
	if _, err := s.ClientWriteDelivery(ctx, &owner, "project", recoverDelivery.ID, "", frozen); !errors.Is(err, ErrConflict) {
		t.Errorf("post-approval change to a missing target = %v, want ErrConflict", err)
	}
	cleared := recovered
	cleared.VerificationTarget = nil
	if _, err := s.ClientWriteDelivery(ctx, &owner, "project", recoverDelivery.ID, "", cleared); !errors.Is(err, ErrConflict) {
		t.Fatalf("post-approval target clear = %v, want ErrConflict", err)
	}
	var runCount int
	if err := s.pool.QueryRow(ctx, `SELECT COUNT(*) FROM runs
		WHERE EXISTS (SELECT 1 FROM jsonb_array_elements_text(spec->'tags') tag WHERE tag=$1)`,
		fmt.Sprintf("delivery:%s", recoverDelivery.ID)).Scan(&runCount); err != nil || runCount != 1 {
		t.Fatalf("recovery left %d verification Runs, want 1: %v", runCount, err)
	}
}
