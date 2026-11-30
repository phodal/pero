package delivery

import (
	"errors"
	"strings"
	"testing"
	"time"

	"github.com/phodal/pero/server/internal/runref"
)

func TestDeliveryTransitions(t *testing.T) {
	base := strings.Repeat("c", 40)
	analysis := runref.Ref{TaskID: "analysis", RunID: "original", Generation: 1}
	retry := runref.Ref{TaskID: "analysis", RunID: "retry", Generation: 2}
	implementation := runref.Ref{TaskID: "coding", RunID: "candidate", Generation: 1}
	verify := runref.Ref{TaskID: "verify", RunID: "report", Generation: 1}
	patch := Digest("patch")
	decisionAt := time.Date(2026, 11, 29, 0, 0, 0, 0, time.UTC)
	completed := Run{Succeeded: true}
	bound := Run{CreatedAt: decisionAt.Add(time.Second), Tags: []string{"delivery:delivery-test", "candidate-sha256:" + patch}, Succeeded: true}
	approved, rejected := true, false
	review := Review{BaseSHA: base, PatchSHA256: patch, Approved: &approved}
	verification := Verification{BaseSHA: base, PatchSHA256: patch, Passed: true, Checks: []string{"HTTP"}}
	for _, test := range []struct {
		name  string
		apply func(State) error
		want  error
	}{
		{"original succeeded analysis can publish", func(state State) error {
			_, err := state.Publish(Proposal, Output{Run: analysis, BaseSHA: base, SHA256: Digest("new plan")}, completed, Verification{})
			return err
		}, nil},
		{"successful retry owns proposal when recovery is linked", func(state State) error {
			state.AnalysisRetry = &retry
			preview, err := state.Publish(Proposal, Output{Run: retry, BaseSHA: base, SHA256: Digest("new plan")}, completed, Verification{})
			if err == nil && (preview.RunID != retry.RunID || state.Analysis.RunID != analysis.RunID) {
				t.Fatal("proposal or original recovery reference was replaced")
			}
			return err
		}, nil},
		{"unlinked retry cannot publish", func(state State) error {
			_, err := state.Publish(Proposal, Output{Run: retry, BaseSHA: base}, completed, Verification{})
			return err
		}, ErrConflict},
		{"reconciled original cannot publish after retry", func(state State) error {
			state.AnalysisRetry = &retry
			_, err := state.Publish(Proposal, Output{Run: analysis, BaseSHA: base}, Run{}, Verification{})
			return err
		}, ErrConflict},
		{"candidate needs a proposal", func(state State) error {
			_, err := state.Publish(Candidate, Output{Run: implementation, BaseSHA: base}, completed, Verification{})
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
			return state.Append(next, bound)
		}, ErrConflict},
		{"verification can link after approval", func(state State) error {
			state.Outputs[Proposal] = OutputRef{RunID: analysis.RunID}
			state.Decision = &Decision{Review: review, ReviewerID: "reviewer"}
			next := state.Manifest
			next.Verification = &verify
			return state.Append(next, bound)
		}, nil},
		{"verification dispatched before approval cannot link", func(state State) error {
			state.Outputs[Proposal] = OutputRef{RunID: analysis.RunID}
			state.Decision = &Decision{Review: review, ReviewerID: "reviewer"}
			next := state.Manifest
			next.Verification = &verify
			before := bound
			before.CreatedAt = decisionAt.Add(-time.Second)
			return state.Append(next, before)
		}, ErrConflict},
		{"verification requires the approved patch binding in its dispatch", func(state State) error {
			state.Outputs[Proposal] = OutputRef{RunID: analysis.RunID}
			state.Decision = &Decision{Review: review, ReviewerID: "reviewer"}
			next := state.Manifest
			next.Verification = &verify
			wrong := bound
			wrong.Tags = []string{"delivery:delivery-test", "candidate-sha256:" + Digest("different patch")}
			return state.Append(next, wrong)
		}, ErrConflict},
		{"a published worker proposal forbids Sandbox evidence", func(state State) error {
			state.Outputs[Proposal] = OutputRef{RunID: analysis.RunID}
			next := state.Manifest
			next.Candidate = &Artifact{ExportID: "sandbox"}
			return state.Append(next, Run{})
		}, ErrConflict},
		{"rejected patch cannot publish a report", func(state State) error {
			state.Verification = &verify
			state.Decision = &Decision{Review: Review{BaseSHA: base, PatchSHA256: patch, Approved: &rejected}}
			_, err := state.Publish(Report, Output{Run: verify, BaseSHA: base}, bound, verification)
			return err
		}, ErrConflict},
		{"passed check for the approved candidate can publish", func(state State) error {
			state.Verification = &verify
			state.Decision = &Decision{Review: review, ReviewerID: "reviewer"}
			_, err := state.Publish(Report, Output{Run: verify, BaseSHA: base}, bound, verification)
			return err
		}, nil},
	} {
		t.Run(test.name, func(t *testing.T) {
			state := State{ID: "delivery-test", DecisionAt: decisionAt, Manifest: Manifest{BaseSHA: base, Analysis: &analysis, Implementation: &implementation}, Outputs: make(map[Kind]OutputRef)}
			if err := test.apply(state); !errors.Is(err, test.want) {
				t.Fatalf("transition = %v, want %v", err, test.want)
			}
		})
	}
}

func TestDeliveryAttention(t *testing.T) {
	approved, rejected := true, false
	approval := func(ok *bool) *Decision { return &Decision{Review: Review{Approved: ok}} }
	report := OutputRef{Path: Report.Filename(), RunID: "report"}
	artifact := &Artifact{ExportID: "export", FileID: "report"}
	approvalArtifact := &Artifact{ExportID: "export", FileID: "approval"}
	for _, test := range []struct {
		name      string
		succeeded bool
		decision  *Decision
		output    bool
		manifest  bool
		approval  bool
		want      Attention
	}{
		{"succeeded implementation without a decision needs you", true, nil, false, false, false, AttentionNeedsYou},
		{"rejected implementation without a report needs nothing", true, approval(&rejected), false, false, false, AttentionNone},
		{"approved implementation without a report needs nothing", true, approval(&approved), false, false, false, AttentionNone},
		{"manifest approval without a managed decision needs nothing", true, nil, false, false, true, AttentionNone},
		{"approved report output is delivered", true, approval(&approved), true, false, false, AttentionDelivered},
		{"approved manifest report is delivered", true, approval(&approved), false, true, false, AttentionDelivered},
		{"manifest approval with a report is delivered", true, nil, false, true, true, AttentionDelivered},
		{"unsuccessful implementation without a report needs nothing", false, nil, false, false, false, AttentionNone},
		{"report output is delivered when implementation did not succeed", false, nil, true, false, false, AttentionDelivered},
		{"manifest report is delivered when implementation did not succeed", false, nil, false, true, false, AttentionDelivered},
	} {
		t.Run(test.name, func(t *testing.T) {
			state := State{Decision: test.decision, Outputs: map[Kind]OutputRef{}}
			if test.output {
				state.Outputs[Report] = report
			}
			if test.manifest {
				state.Report = artifact
			}
			if test.approval {
				state.Approval = approvalArtifact
			}
			if got := state.Attention(test.succeeded); got != test.want {
				t.Fatalf("Attention(%v) = %q, want %q", test.succeeded, got, test.want)
			}
		})
	}
}
