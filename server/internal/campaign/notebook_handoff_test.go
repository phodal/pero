package campaign

import (
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/artifacts"
	"github.com/phodal/pero/server/internal/runref"
)

func TestCiteAttemptKeepsCheckArtifactAndDecisionIndependent(t *testing.T) {
	const digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
	const result = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"
	run := runref.Ref{TaskID: "task-1", RunID: "run-1", Generation: 2}
	evidence := Evidence{Verification: Verification{
		Status: "consistent", Experiment: "c20-t308", MethodDigest: digest, CheckerDigest: digest,
		ResultDigest: result, Reason: "within tolerance",
	}, Run: run, Digest: digest}
	file := PublishedFile{
		ArtifactID: artifacts.PyBaMMResultID, RunID: run.RunID, Generation: run.Generation, Phase: artifacts.Committed,
		FileID: "result.jsonl", Path: "pybamm-results/session/result.jsonl", Bytes: 12, SHA256: "sha256:" + result,
	}
	current := file
	current.RunID = "run-current"
	current.Generation = 9
	older := file
	older.Generation = 1
	cases := []struct {
		name      string
		evidence  Evidence
		decision  *Decision
		files     []PublishedFile
		integrity string
		check     string
		human     string
		cited     bool
		err       bool
	}{
		{name: "matching file is not acceptance", evidence: evidence, files: []PublishedFile{current, file}, integrity: ArtifactIntact, check: "consistent", cited: true},
		{name: "approval does not change the check or the file", evidence: evidence, decision: decision("approve", digest), files: []PublishedFile{file}, integrity: ArtifactIntact, check: "consistent", human: "approve", cited: true},
		{name: "rejection stays separate from a failed check", evidence: failed(evidence), decision: decision("reject", digest), integrity: ArtifactMissing, check: "failed", human: "reject"},
		{name: "a follow-up for another evidence is not this attempt", evidence: evidence, decision: decision("approve", result), files: []PublishedFile{file}, integrity: ArtifactIntact, check: "consistent", cited: true},
		{name: "different bytes are not cited", evidence: evidence, files: []PublishedFile{func() PublishedFile { next := file; next.SHA256 = digest; return next }()}, integrity: ArtifactMismatch, check: "consistent"},
		{name: "another generation is not this attempt", evidence: evidence, files: []PublishedFile{older}, integrity: ArtifactMissing, check: "consistent"},
		{name: "unchecked bytes are not cited as the result", evidence: func() Evidence { next := evidence; next.ResultDigest = ""; return next }(), files: []PublishedFile{file}, integrity: ArtifactMissing, check: "consistent"},
		{name: "uncommitted bytes are not the published result", evidence: evidence, files: []PublishedFile{func() PublishedFile { next := file; next.Phase = "collecting"; return next }()}, integrity: ArtifactMissing, check: "consistent"},
		{name: "missing run identity cannot be cited", evidence: func() Evidence { next := evidence; next.Run.RunID = ""; return next }(), err: true},
		{name: "a decision word other than approve or reject is not a decision", evidence: evidence, decision: decision("consistent", digest), files: []PublishedFile{file}, integrity: ArtifactIntact, check: "consistent", cited: true},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got, err := CiteAttempt(tc.evidence, tc.decision, tc.files)
			if tc.err {
				if err != ErrUncitable {
					t.Fatalf("err = %v", err)
				}
				return
			}
			if err != nil {
				t.Fatal(err)
			}
			if got.ArtifactIntegrity != tc.integrity || got.NumericalCheck != tc.check || got.HumanDecision != tc.human {
				t.Fatalf("states = %s / %s / %q", got.ArtifactIntegrity, got.NumericalCheck, got.HumanDecision)
			}
			if tc.cited != (got.File != nil) {
				t.Fatalf("cited = %v", got.File != nil)
			}
			if got.File != nil && (got.File.SHA256 != result || got.File.Generation != run.Generation || got.File.FileID != "result.jsonl") {
				t.Fatalf("file = %+v", got.File)
			}
			if got.NumericalCheck == "accepted" || got.HumanDecision == got.NumericalCheck && got.HumanDecision != "" {
				t.Fatalf("check was treated as the decision: %+v", got)
			}
			if strings.Contains(got.Experiment, "\n") {
				t.Fatal(got.Experiment)
			}
		})
	}
}

func decision(choice, evidenceDigest string) *Decision {
	return &Decision{DecisionInput: DecisionInput{Choice: choice, EvidenceDigest: evidenceDigest}}
}

func failed(evidence Evidence) Evidence {
	evidence.Status = "failed"
	evidence.ResultDigest = ""
	evidence.Reason = "diverged"
	return evidence
}
