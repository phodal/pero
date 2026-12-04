package campaign

import (
	"fmt"
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/runref"
)

func TestAdaptiveInputs(t *testing.T) {
	hash := strings.Repeat("a", 64)
	prompt := func(experiment, method string) string {
		return fmt.Sprintf(`PERO_PYBAMM_V1 {"experiment":%q,"method_sha256":%q}`, experiment, method)
	}
	seed := prompt("c05-t298", hash)
	lower := prompt(lowerRateExperiment, hash)
	higher := prompt(higherRateExperiment, hash)
	for _, tc := range []struct {
		name    string
		prompts []string
		want    bool
	}{
		{"approved alternatives", []string{seed, lower, higher}, true},
		{"missing alternative", []string{seed, lower}, false},
		{"unapproved seed", []string{higher, lower, higher}, false},
		{"swapped alternatives", []string{seed, higher, lower}, false},
		{"different method", []string{seed, lower, prompt(higherRateExperiment, strings.Repeat("b", 64))}, false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			if got := AdaptiveInputsValid(tc.prompts); got != tc.want {
				t.Fatalf("adaptive inputs admitted = %v, want %v", got, tc.want)
			}
		})
	}
}

func TestAdaptiveSelection(t *testing.T) {
	run := runref.Ref{TaskID: "seed", RunID: "original", Generation: 1}
	below, at := 3.82, 3.9
	for _, tc := range []struct {
		name, status string
		voltage      *float64
		experiment   string
		index        int
	}{
		{"select lower rate below threshold", "consistent", &below, lowerRateExperiment, 1},
		{"select higher rate at threshold", "consistent", &at, higherRateExperiment, 2},
		{"missing measurement", "consistent", nil, "", 0},
		{"failed independent check", "needs_review", &at, "", 0},
	} {
		t.Run(tc.name, func(t *testing.T) {
			evidence := Evidence{Run: run, Digest: "evidence", Verification: Verification{
				Status: tc.status, TerminalVoltage: tc.voltage,
			}}
			choice := evidence.ChooseAdaptiveTrial()
			if tc.index == 0 {
				if choice != nil {
					t.Fatalf("unusable result selected a follow-up: %+v", choice)
				}
				progress := Start(PlanRef{Mode: AdaptivePyBaMM, TrialCount: AdaptiveTrialCount})
				progress.Record(Trial{Status: Succeeded, Run: &run})
				progress.RecordVerification(ReviewedEvidence{Evidence: evidence})
				if progress.Outcome != VerificationFailed || progress.Trials[1].Status != Skipped {
					t.Fatalf("unusable result advanced the campaign: %+v", progress)
				}
				return
			}
			if choice == nil || choice.Experiment != tc.experiment || choice.InputIndex != tc.index ||
				choice.Run != run || choice.EvidenceDigest != evidence.Digest || choice.TerminalVoltage != *tc.voltage {
				t.Fatalf("unexpected choice: %+v", choice)
			}
		})
	}
}
