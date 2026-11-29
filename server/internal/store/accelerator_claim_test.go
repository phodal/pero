package store

import (
	"context"
	"errors"
	"testing"
)

func TestClaimKeepsCPUWhenTheAcceleratorIsUnknown(t *testing.T) {
	s, _ := integrationStore(t)
	ctx := context.Background()
	worker, _ := mustWorker(t, s, "lab")
	gpuSpec := testSpec("lab")
	gpuSpec.Title = "GPU method"
	gpuSpec.Accelerator = &AcceleratorNeed{Backend: "cuda", MemoryMiB: 16384}
	gpuTask, err := s.CreateTask(ctx, gpuSpec, "gpu-task")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := s.Dispatch(ctx, gpuTask.ID, "", "gpu-run"); err != nil {
		t.Fatal(err)
	}
	cpuTask, err := s.CreateTask(ctx, testSpec("lab"), "cpu-task")
	if err != nil {
		t.Fatal(err)
	}
	cpuRun, err := s.Dispatch(ctx, cpuTask.ID, "", "cpu-run")
	if err != nil {
		t.Fatal(err)
	}
	claimed, err := s.ClaimObserved(ctx, worker.ID, "worker", "unknown-probe", "", AcceleratorObservation{Availability: "unknown"})
	if err != nil || claimed == nil || claimed.ID != cpuRun.ID {
		t.Fatalf("unknown probe claimed %v %v", claimed, err)
	}
	other, _ := mustWorker(t, s, "lab")
	short := uint32(1024)
	if missed, err := s.ClaimObserved(ctx, other.ID, "worker", "short-memory", "", AcceleratorObservation{Availability: "present", Backend: "cuda", MemoryMiB: &short}); err != nil || missed != nil {
		t.Fatalf("short memory claimed %v %v", missed, err)
	}
	if missed, err := s.ClaimObserved(ctx, other.ID, "worker", "wrong-backend", "", AcceleratorObservation{Availability: "present", Backend: "metal", MemoryMiB: uint32ptr(23028)}); err != nil || missed != nil {
		t.Fatalf("wrong backend claimed %v %v", missed, err)
	}
	matched, err := s.ClaimObserved(ctx, other.ID, "worker", "cuda-probe", "", AcceleratorObservation{Availability: "present", Backend: "cuda", MemoryMiB: uint32ptr(23028)})
	if err != nil || matched == nil || matched.Spec.Accelerator == nil || matched.Spec.Accelerator.Backend != "cuda" {
		t.Fatalf("matching probe missed the GPU run: %v %v", matched, err)
	}
	quota := 1
	sharedSpec := testSpec("lab")
	sharedSpec.Title = "Shared method"
	sharedSpec.Sharing = &RunSharing{Quota: &quota, Data: &DataResidence{Project: "lab", Version: "v3", Location: "/labs/battery/v3"}}
	sharedTask, err := s.CreateTask(ctx, sharedSpec, "shared-task")
	if err != nil {
		t.Fatal(err)
	}
	sharedRun, err := s.Dispatch(ctx, sharedTask.ID, "", "shared-run")
	if err != nil {
		t.Fatal(err)
	}
	third, _ := mustWorker(t, s, "lab")
	shared, err := s.Claim(ctx, third.ID, "worker", "shared-claim")
	if err != nil || shared == nil || shared.ID != sharedRun.ID {
		t.Fatalf("shared run was not claimed: %v %v", shared, err)
	}
	secondShared, err := s.CreateTask(ctx, sharedSpec, "shared-task-2")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := s.Dispatch(ctx, secondShared.ID, "", "shared-run-2"); err != nil {
		t.Fatal(err)
	}
	fourth, _ := mustWorker(t, s, "lab")
	if extra, err := s.Claim(ctx, fourth.ID, "worker", "over-quota"); err != nil || extra != nil {
		t.Fatalf("quota was treated as unlimited: %v %v", extra, err)
	}
	plain := testSpec("lab")
	plain.Title = "Unknown quota"
	unknownTask, err := s.CreateTask(ctx, plain, "unknown-quota-task")
	if err != nil {
		t.Fatal(err)
	}
	unknownRun, err := s.Dispatch(ctx, unknownTask.ID, "", "unknown-quota-run")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := s.pool.Exec(ctx, `UPDATE runs SET spec = spec || '{"sharing":{"quota":0}}'::jsonb WHERE id=$1`, unknownRun.ID); err != nil {
		t.Fatal(err)
	}
	fifth, _ := mustWorker(t, s, "lab")
	if claimed, err := s.Claim(ctx, fifth.ID, "worker", "unknown-quota"); err != nil || claimed != nil {
		t.Fatalf("unknown quota was claimed: %v %v", claimed, err)
	}
	outsider, _, err := s.CreateClient(ctx, "other lab", []string{"other"})
	if err != nil {
		t.Fatal(err)
	}
	if _, err := s.ClientProjectRun(ctx, &outsider, "lab", cpuRun.ID); !errors.Is(err, ErrNotFound) {
		t.Fatalf("another project read the run: %v", err)
	}
	if _, err := s.ClientRun(ctx, &outsider, cpuRun.Ref()); !errors.Is(err, ErrNotFound) {
		t.Fatalf("another project operated the run: %v", err)
	}
}

func uint32ptr(value uint32) *uint32 { return &value }
