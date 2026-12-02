package store

import "testing"

func TestAcceleratorAdmission(t *testing.T) {
	cuda := &AcceleratorNeed{Backend: "cuda", MemoryMiB: 16384}
	enough := uint32(23028)
	short := uint32(8192)
	for _, test := range []struct {
		name        string
		need        *AcceleratorNeed
		observation AcceleratorObservation
		admit       bool
	}{
		{name: "cpu unknown", observation: AcceleratorObservation{}},
		{name: "cpu absent", observation: AcceleratorObservation{Availability: "absent"}},
		{name: "gpu unknown", need: cuda, observation: AcceleratorObservation{Availability: "unknown"}},
		{name: "gpu absent", need: cuda, observation: AcceleratorObservation{Availability: "absent"}},
		{name: "wrong backend", need: cuda, observation: AcceleratorObservation{Availability: "present", Backend: "metal", MemoryMiB: &enough}},
		{name: "memory unknown", need: cuda, observation: AcceleratorObservation{Availability: "present", Backend: "cuda"}},
		{name: "memory short", need: cuda, observation: AcceleratorObservation{Availability: "present", Backend: "cuda", MemoryMiB: &short}},
		{name: "memory enough", need: cuda, observation: AcceleratorObservation{Availability: "present", Backend: "cuda", MemoryMiB: &enough}, admit: true},
	} {
		t.Run(test.name, func(t *testing.T) {
			got := acceleratorAdmits(test.need, test.observation)
			if test.need == nil {
				got = acceleratorAdmits(nil, test.observation)
			}
			if got != (test.need == nil || test.admit) {
				t.Fatalf("admitted %v", got)
			}
		})
	}
	spec := testSpec("lab")
	spec.Accelerator = &AcceleratorNeed{Backend: "gpu", MemoryMiB: 1}
	if spec.Validate() == nil {
		t.Fatal("unknown backend was accepted")
	}
	spec.Accelerator = cuda
	if err := spec.Validate(); err != nil {
		t.Fatal(err)
	}
}
