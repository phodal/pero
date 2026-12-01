package store

import (
	"context"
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
}

func uint32ptr(value uint32) *uint32 { return &value }
