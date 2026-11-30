package delivery

import (
	"crypto/sha256"
	"encoding/hex"
	"slices"
	"strings"
	"time"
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

type Run struct {
	CreatedAt time.Time
	Tags      []string
	Succeeded bool
}

func Digest(content string) string {
	digest := sha256.Sum256([]byte(content))
	return hex.EncodeToString(digest[:])
}

type Attention string

const (
	AttentionNone      Attention = ""
	AttentionNeedsYou  Attention = "needs_you"
	AttentionDelivered Attention = "delivered"
)

type State struct {
	Manifest
	ID         string
	Outputs    map[Kind]OutputRef
	Decision   *Decision
	DecisionAt time.Time
}

func (state State) Attention(implementationSucceeded bool) Attention {
	if _, ok := state.Outputs[Report]; ok || state.Report != nil {
		return AttentionDelivered
	}
	if implementationSucceeded && state.Decision == nil && state.Approval == nil {
		return AttentionNeedsYou
	}
	return AttentionNone
}

func (state State) Append(next Manifest, run Run) error {
	if err := next.preserve(state.Manifest, state.Decision != nil); err != nil {
		return err
	}
	if len(state.Outputs) != 0 && next.hasArtifacts() {
		return ErrConflict
	}
	// Only approval can establish a verification Run for a configured target.
	if next.Verification != nil && (state.VerificationTarget != nil || next.VerificationTarget != nil) &&
		(state.Verification == nil || state.VerificationTarget == nil) {
		return ErrConflict
	}
	if _, managed := state.Outputs[Proposal]; managed && state.Verification == nil && next.Verification != nil && !state.permitsVerification(run) {
		return ErrConflict
	}
	return nil
}

func (state State) Publish(kind Kind, input Output, run Run, verification Verification) (Preview, error) {
	link := state.Artifact(kind)
	source := link.Run
	if kind == Proposal && state.AnalysisRetry != nil {
		source = state.AnalysisRetry
	}
	if source == nil || state.hasArtifacts() || *source != input.Run || !run.Succeeded || state.BaseSHA != input.BaseSHA {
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
		if !state.permitsVerification(run) || !verification.Passed || len(verification.Checks) == 0 ||
			verification.BaseSHA != state.Decision.BaseSHA || verification.PatchSHA256 != state.Decision.PatchSHA256 {
			return Preview{}, ErrConflict
		}
	}
	return result, nil
}

type ReviewOutcome struct {
	Decision Decision
	Dispatch *VerificationDispatch
}

func (state State) Decide(review Review, reviewer string) (ReviewOutcome, error) {
	candidate, exists := state.Outputs[Candidate]
	if !exists {
		return ReviewOutcome{}, ErrNotFound
	}
	if review.BaseSHA != state.BaseSHA || review.PatchSHA256 != candidate.SHA256 || state.Manifest.Approval != nil {
		return ReviewOutcome{}, ErrConflict
	}
	if prior := state.Decision; prior != nil {
		if prior.ReviewerID != reviewer || prior.Approved == nil || *prior.Approved != *review.Approved {
			return ReviewOutcome{}, ErrConflict
		}
		return ReviewOutcome{Decision: *prior}, nil
	}
	outcome := ReviewOutcome{Decision: Decision{Review: review, ReviewerID: reviewer}}
	if state.VerificationTarget != nil && *review.Approved {
		outcome.Dispatch = &VerificationDispatch{
			VerificationTarget: *state.VerificationTarget, DeliveryID: state.ID,
			BaseSHA: review.BaseSHA, PatchSHA256: review.PatchSHA256,
		}
	}
	return outcome, nil
}

// VerificationDispatch binds the selected verifier to the approved candidate.
type VerificationDispatch struct {
	VerificationTarget
	DeliveryID  string
	BaseSHA     string
	PatchSHA256 string
}

// OperationID is scoped to the Delivery. The trial receipt is recorded under
// the approving client's identity, not the owner's; a prior independent trial
// with this same operation id would conflict forever, so the id stays Delivery-
// unique and is not reused for manual trials.
func (dispatch VerificationDispatch) OperationID() string {
	return dispatch.DeliveryID + "-verification"
}

func (dispatch VerificationDispatch) Tags() []string {
	deliveryTag, patchTag := verificationTags(dispatch.DeliveryID, dispatch.PatchSHA256)
	return []string{deliveryTag, patchTag}
}

func verificationTags(deliveryID, patchSHA256 string) (string, string) {
	return "delivery:" + deliveryID, "candidate-sha256:" + patchSHA256
}

func (state State) permitsVerification(run Run) bool {
	if state.Decision == nil || state.Decision.Approved == nil || !*state.Decision.Approved {
		return false
	}
	deliveryTag, patchTag := verificationTags(state.ID, state.Decision.PatchSHA256)
	// With verification_target, Append rejects any manually supplied Verification
	// Run, so the tag check alone identifies the approval-transaction dispatch.
	// Without a target, CreatedAt must still fall after the decision.
	return (state.VerificationTarget != nil || run.CreatedAt.After(state.DecisionAt)) &&
		slices.Contains(run.Tags, deliveryTag) && slices.Contains(run.Tags, patchTag)
}
