package campaign

import (
	"errors"
	"strings"
	"unicode/utf8"

	"github.com/phodal/pero/server/internal/artifacts"
	"github.com/phodal/pero/server/internal/runref"
)

// ErrUncitable means the stored attempt has no run identity or evidence digest to pin.
var ErrUncitable = errors.New("this attempt cannot be cited")

const (
	ArtifactIntact   = "intact"
	ArtifactMissing  = "missing"
	ArtifactMismatch = "mismatch"
	resultFileID     = "result.jsonl"
)

// PublishedFile is one file the control plane already published for a run.
// Digests may use a sha256: prefix; CiteAttempt normalizes them.
type PublishedFile struct {
	ArtifactID string
	RunID      string
	Generation int64
	Phase      string
	Manifest   string
	FileID     string
	Path       string
	Bytes      int64
	SHA256     string
}

// CitedFile is the one published result.jsonl whose digest is the checker's result digest.
type CitedFile struct {
	ArtifactID string
	FileID     string
	Path       string
	SHA256     string
	Manifest   string
	Bytes      int64
	Generation int64
}

// AttemptCitation is the checked attempt a Notebook may pin.
// NumericalCheck, ArtifactIntegrity and HumanDecision stay independent:
// a consistent check is not a scientific decision, and a decision does not invent a curve.
type AttemptCitation struct {
	ArtifactIntegrity string
	NumericalCheck    string
	HumanDecision     string
	Experiment        string
	MethodDigest      string
	CheckerDigest     string
	EvidenceDigest    string
	ResultDigest      string
	Reason            string
	TerminalVoltage   *float64
	Run               runref.Ref
	File              *CitedFile
	ExperimentVersion string
}

// CiteAttempt describes one stored attempt. Files from another run or generation are ignored.
// A follow-up decision counts only when it names this evidence digest.
func CiteAttempt(evidence Evidence, decision *Decision, files []PublishedFile) (AttemptCitation, error) {
	digest := digestHex(evidence.Digest)
	if evidence.Run.RunID == "" || evidence.Run.TaskID == "" || evidence.Run.Generation < 1 || digest == "" {
		return AttemptCitation{}, ErrUncitable
	}
	result := digestHex(evidence.ResultDigest)
	integrity, file := citeResult(evidence.Run, result, files)
	method := digestHex(evidence.MethodDigest)
	version := method
	if version == "" {
		version = digest
	}
	citation := AttemptCitation{
		ArtifactIntegrity: integrity,
		NumericalCheck:    plainToken(evidence.Status, "unknown"),
		HumanDecision:     humanDecision(digest, decision),
		Experiment:        plainText(evidence.Experiment, 300),
		MethodDigest:      method,
		CheckerDigest:     digestHex(evidence.CheckerDigest),
		EvidenceDigest:    digest,
		ResultDigest:      result,
		Reason:            plainText(evidence.Reason, 500),
		TerminalVoltage:   evidence.TerminalVoltage,
		Run:               evidence.Run,
		File:              file,
		ExperimentVersion: version,
	}
	return citation, nil
}

func humanDecision(evidenceDigest string, decision *Decision) string {
	if decision == nil || digestHex(decision.EvidenceDigest) != evidenceDigest {
		return ""
	}
	switch decision.Choice {
	case "approve", "reject":
		return decision.Choice
	default:
		return ""
	}
}

func citeResult(run runref.Ref, result string, files []PublishedFile) (string, *CitedFile) {
	if result == "" {
		return ArtifactMissing, nil
	}
	var matched *CitedFile
	other := false
	for _, file := range files {
		if file.RunID != run.RunID || file.Generation != run.Generation || file.Phase != artifacts.Committed ||
			file.ArtifactID != artifacts.PyBaMMResultID || file.FileID != resultFileID || file.Bytes < 0 {
			continue
		}
		hash := digestHex(file.SHA256)
		if hash == "" {
			continue
		}
		if hash == result {
			if matched != nil {
				return ArtifactMismatch, nil
			}
			matched = &CitedFile{
				ArtifactID: file.ArtifactID, FileID: file.FileID, Path: file.Path, SHA256: hash,
				Manifest: digestHex(file.Manifest), Bytes: file.Bytes, Generation: file.Generation,
			}
			continue
		}
		other = true
	}
	if matched != nil && !other {
		return ArtifactIntact, matched
	}
	if other || matched != nil {
		return ArtifactMismatch, nil
	}
	return ArtifactMissing, nil
}

func digestHex(value string) string {
	value = strings.TrimPrefix(strings.ToLower(strings.TrimSpace(value)), "sha256:")
	if len(value) != 64 {
		return ""
	}
	for _, c := range value {
		if c < '0' || (c > '9' && c < 'a') || c > 'f' {
			return ""
		}
	}
	return value
}

func plainToken(value, fallback string) string {
	if value == "" || strings.ContainsFunc(value, func(r rune) bool { return r < 0x20 || r == 0x7f }) || utf8.RuneCountInString(value) > 64 {
		return fallback
	}
	return value
}

func plainText(value string, max int) string {
	if strings.TrimSpace(value) == "" || strings.ContainsFunc(value, func(r rune) bool { return r < 0x20 || r == 0x7f }) || utf8.RuneCountInString(value) > max {
		return ""
	}
	return value
}
