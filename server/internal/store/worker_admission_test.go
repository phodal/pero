package store

import (
	"errors"
	"testing"
)

func TestAcceleratorAndSharedAdmission(t *testing.T) {
	cuda := &AcceleratorNeed{Backend: "cuda", MemoryMiB: 16384}
	enough := uint32(23028)
	short := uint32(8192)
	quota := 1
	zero := 0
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
	location := &DataResidence{Project: "lab", Version: "v3", Location: "/labs/battery/v3"}
	for _, test := range []struct {
		name     string
		projects []string
		quota    *int
		active   int
		data     *DataResidence
		err      error
	}{
		{name: "other project", projects: []string{"other"}, quota: &quota, err: ErrForbidden},
		{name: "unknown quota", projects: []string{"lab"}, err: ErrQuotaUnknown},
		{name: "zero quota", projects: []string{"lab"}, quota: &zero, err: ErrQuotaUnknown},
		{name: "exhausted", projects: []string{"lab"}, quota: &quota, active: 1, err: ErrQuotaExceeded},
		{name: "foreign data", projects: []string{"lab"}, quota: &quota, data: &DataResidence{Project: "other", Version: "v3", Location: "/x"}, err: ErrDataLocality},
		{name: "empty location", projects: []string{"lab"}, quota: &quota, data: &DataResidence{Project: "lab", Version: "v3"}, err: ErrDataLocality},
		{name: "admitted", projects: []string{"lab"}, quota: &quota, data: location},
	} {
		t.Run(test.name, func(t *testing.T) {
			audit, err := AdmitSharedRun(test.projects, "lab", test.quota, test.active, test.data)
			if test.err != nil {
				if !errors.Is(err, test.err) {
					t.Fatalf("got %v", err)
				}
				return
			}
			if err != nil || audit.DataLocation != location.Location || audit.Quota != 1 {
				t.Fatalf("%+v %v", audit, err)
			}
		})
	}
	spec := testSpec("lab")
	spec.Accelerator = &AcceleratorNeed{Backend: "gpu", MemoryMiB: 1}
	if spec.Validate() == nil {
		t.Fatal("unknown backend was accepted")
	}
	spec.Accelerator = cuda
	spec.Sharing = &RunSharing{}
	if spec.Validate() == nil {
		t.Fatal("unknown quota was accepted")
	}
	spec.Sharing = &RunSharing{Quota: &quota, Data: location}
	if err := spec.Validate(); err != nil {
		t.Fatal(err)
	}
}
