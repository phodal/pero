package delivery

import (
	"crypto/sha256"
	"encoding/hex"
	"strings"
	"unicode/utf8"

	"github.com/phodal/pero/server/internal/runref"
)

type Kind string

const (
	Proposal  Kind = "proposal"
	Candidate Kind = "candidate"
	Approval  Kind = "approval"
	Report    Kind = "report"
)

func (kind Kind) Filename() string {
	switch kind {
	case Proposal:
		return "proposal.md"
	case Candidate:
		return "candidate.patch"
	case Approval:
		return "approval.json"
	case Report:
		return "verified.json"
	default:
		return ""
	}
}

type Output struct {
	Run     runref.Ref `json:"run"`
	BaseSHA string     `json:"base_sha"`
	SHA256  string     `json:"sha256"`
	Content string     `json:"content"`
}

func (output Output) Validate(kind Kind) error {
	const maxOutput = 64 * 1024
	if (kind != Proposal && kind != Candidate && kind != Report) || len(output.Content) == 0 ||
		len(output.Content) > maxOutput || !utf8.ValidString(output.Content) ||
		strings.ContainsRune(output.Content, 0) || Digest(output.Content) != output.SHA256 {
		return ErrInput
	}
	return nil
}

type OutputRef struct {
	Path   string `json:"path"`
	RunID  string `json:"run_id"`
	SHA256 string `json:"sha256"`
}

type Preview struct {
	OutputRef
	Content string `json:"content"`
}

// Review names the exact baseline and candidate that the reviewer saw.
type Review struct {
	BaseSHA     string `json:"base_sha"`
	PatchSHA256 string `json:"patch_sha256"`
	Approved    *bool  `json:"approved"`
}

func (review Review) Validate() error {
	if review.Approved == nil || !validBaseSHA.MatchString(review.BaseSHA) || !validDigest.MatchString(review.PatchSHA256) {
		return ErrInput
	}
	return nil
}

type Decision struct {
	Review
	ReviewerID string `json:"reviewer_id"`
}

type Verification struct {
	BaseSHA     string   `json:"base_sha"`
	PatchSHA256 string   `json:"patch_sha256"`
	Passed      bool     `json:"passed"`
	Checks      []string `json:"checks"`
}

func Digest(content string) string {
	digest := sha256.Sum256([]byte(content))
	return hex.EncodeToString(digest[:])
}

type State struct {
	Manifest
	Outputs  map[Kind]OutputRef
	Decision *Decision
}

func (state State) Append(next Manifest) error {
	if err := next.preserve(state.Manifest); err != nil {
		return err
	}
	for kind := range state.Outputs {
		if next.Artifact(kind).Artifact != nil {
			return ErrConflict
		}
	}
	if _, managed := state.Outputs[Proposal]; managed && state.Verification == nil && next.Verification != nil && !state.approved() {
		return ErrConflict
	}
	return nil
}

func (state State) Publish(kind Kind, input Output, succeeded bool, verification Verification) (Preview, error) {
	link := state.Artifact(kind)
	source := link.Run
	if kind == Proposal && state.AnalysisRetry != nil {
		source = state.AnalysisRetry
	}
	if source == nil || link.Artifact != nil || *source != input.Run || !succeeded || state.BaseSHA != input.BaseSHA {
		return Preview{}, ErrConflict
	}
	prior, exists := state.Outputs[kind]
	result := Preview{OutputRef: OutputRef{Path: kind.Filename(), RunID: input.Run.RunID, SHA256: input.SHA256}, Content: input.Content}
	if exists && prior != result.OutputRef {
		return Preview{}, ErrConflict
	}
	switch kind {
	case Proposal:
		if state.Verification != nil && !exists {
			return Preview{}, ErrConflict
		}
	case Candidate:
		if _, ok := state.Outputs[Proposal]; !ok {
			return Preview{}, ErrNotFound
		}
	case Report:
		if !state.approved() || !verification.Passed || len(verification.Checks) == 0 ||
			verification.BaseSHA != state.Decision.BaseSHA || verification.PatchSHA256 != state.Decision.PatchSHA256 {
			return Preview{}, ErrConflict
		}
	}
	return result, nil
}

func (state State) Decide(review Review, reviewer string) (Decision, error) {
	candidate, exists := state.Outputs[Candidate]
	if !exists {
		return Decision{}, ErrNotFound
	}
	if review.BaseSHA != state.BaseSHA || review.PatchSHA256 != candidate.SHA256 || state.Manifest.Approval != nil {
		return Decision{}, ErrConflict
	}
	if prior := state.Decision; prior != nil &&
		(prior.ReviewerID != reviewer || prior.Approved == nil || *prior.Approved != *review.Approved) {
		return Decision{}, ErrConflict
	}
	return Decision{Review: review, ReviewerID: reviewer}, nil
}

func (state State) approved() bool {
	return state.Decision != nil && state.Decision.Approved != nil && *state.Decision.Approved
}
