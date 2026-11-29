package delivery

import (
	"errors"
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/runref"
)

func TestDeliveryTransitions(t *testing.T) {
	base := strings.Repeat("c", 40)
	analysis := runref.Ref{TaskID: "analysis", RunID: "original", Generation: 1}
	retry := runref.Ref{TaskID: "analysis", RunID: "retry", Generation: 2}
	implementation := runref.Ref{TaskID: "coding", RunID: "candidate", Generation: 1}
	verify := runref.Ref{TaskID: "verify", RunID: "report", Generation: 1}
	patch := Digest("patch")
	approved, rejected := true, false
	review := Review{BaseSHA: base, PatchSHA256: patch, Approved: &approved}
	verification := Verification{BaseSHA: base, PatchSHA256: patch, Passed: true, Checks: []string{"HTTP"}}
	for _, test := range []struct {
		name  string
		apply func(State) error
		want  error
	}{
		{"original succeeded analysis can publish", func(state State) error {
			_, err := state.Publish(Proposal, Output{Run: analysis, BaseSHA: base, SHA256: Digest("new plan")}, true, Verification{})
			return err
		}, nil},
		{"successful retry owns proposal when recovery is linked", func(state State) error {
			state.AnalysisRetry = &retry
			preview, err := state.Publish(Proposal, Output{Run: retry, BaseSHA: base, SHA256: Digest("new plan")}, true, Verification{})
			if err == nil && (preview.RunID != retry.RunID || state.Analysis.RunID != analysis.RunID) {
				t.Fatal("proposal or original recovery reference was replaced")
			}
			return err
		}, nil},
		{"unlinked retry cannot publish", func(state State) error {
			_, err := state.Publish(Proposal, Output{Run: retry, BaseSHA: base}, true, Verification{})
			return err
		}, ErrConflict},
		{"reconciled original cannot publish after retry", func(state State) error {
			state.AnalysisRetry = &retry
			_, err := state.Publish(Proposal, Output{Run: analysis, BaseSHA: base}, false, Verification{})
			return err
		}, ErrConflict},
		{"candidate needs a proposal", func(state State) error {
			_, err := state.Publish(Candidate, Output{Run: implementation, BaseSHA: base}, true, Verification{})
			return err
		}, ErrNotFound},
		{"review is bound to candidate digest", func(state State) error {
			state.Outputs[Candidate] = OutputRef{RunID: implementation.RunID, SHA256: Digest("other patch")}
			_, err := state.Decide(review, "reviewer")
			return err
		}, ErrConflict},
		{"recorded review cannot change", func(state State) error {
			state.Outputs[Candidate] = OutputRef{RunID: implementation.RunID, SHA256: patch}
			state.Decision = &Decision{Review: review, ReviewerID: "reviewer"}
			changed := review
			changed.Approved = &rejected
			_, err := state.Decide(changed, "reviewer")
			return err
		}, ErrConflict},
		{"verification cannot link before approval", func(state State) error {
			state.Outputs[Proposal] = OutputRef{RunID: analysis.RunID}
			next := state.Manifest
			next.Verification = &verify
			return state.Append(next)
		}, ErrConflict},
		{"verification can link after approval", func(state State) error {
			state.Outputs[Proposal] = OutputRef{RunID: analysis.RunID}
			state.Decision = &Decision{Review: review, ReviewerID: "reviewer"}
			next := state.Manifest
			next.Verification = &verify
			return state.Append(next)
		}, nil},
		{"rejected patch cannot publish a report", func(state State) error {
			state.Verification = &verify
			state.Decision = &Decision{Review: Review{BaseSHA: base, PatchSHA256: patch, Approved: &rejected}}
			_, err := state.Publish(Report, Output{Run: verify, BaseSHA: base}, true, verification)
			return err
		}, ErrConflict},
		{"passed check for the approved candidate can publish", func(state State) error {
			state.Verification = &verify
			state.Decision = &Decision{Review: review, ReviewerID: "reviewer"}
			_, err := state.Publish(Report, Output{Run: verify, BaseSHA: base}, true, verification)
			return err
		}, nil},
	} {
		t.Run(test.name, func(t *testing.T) {
			state := State{Manifest: Manifest{BaseSHA: base, Analysis: &analysis, Implementation: &implementation}, Outputs: make(map[Kind]OutputRef)}
			if err := test.apply(state); !errors.Is(err, test.want) {
				t.Fatalf("transition = %v, want %v", err, test.want)
			}
		})
	}
}
