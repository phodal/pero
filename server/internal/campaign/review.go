package campaign

import (
	"errors"
	"time"

	"github.com/phodal/pero/server/internal/runref"
)

const ReviewedPyBaMM = "pybamm_reviewed_v1"
const ReviewWindow = 24 * time.Hour
const (
	Verifying          Phase   = "verifying"
	AwaitingReview     Phase   = "awaiting_review"
	VerificationFailed Outcome = "verification_failed"
	ReviewRejected     Outcome = "review_rejected"
	ReviewExpired      Outcome = "review_expired"
)

type Verification struct {
	Status            string   `json:"status"`
	Experiment        string   `json:"experiment"`
	MethodDigest      string   `json:"method_digest"`
	EnvironmentDigest string   `json:"environment_digest,omitempty"`
	ResultDigest      string   `json:"result_digest,omitempty"`
	CheckerDigest     string   `json:"checker_digest"`
	Reason            string   `json:"reason,omitempty"`
	TerminalVoltage   *float64 `json:"terminal_voltage_v,omitempty"`
}

type Evidence struct {
	Verification
	Run      runref.Ref `json:"run"`
	WorkerID string     `json:"worker_id"`
	Digest   string     `json:"digest"`
}

type ReviewGate struct {
	ID             string    `json:"id"`
	PlanDigest     string    `json:"plan_digest"`
	EvidenceDigest string    `json:"evidence_digest"`
	ExpiresAt      time.Time `json:"expires_at"`
}

type DecisionInput struct {
	GateID         string `json:"gate_id"`
	PlanDigest     string `json:"plan_digest"`
	EvidenceDigest string `json:"evidence_digest"`
	Choice         string `json:"choice"`
}

type Decision struct {
	DecisionInput
	RequestID  string    `json:"request_id"`
	ReviewerID string    `json:"reviewer_id"`
	DecidedAt  time.Time `json:"decided_at"`
}

type ReviewedEvidence struct {
	Evidence       Evidence        `json:"evidence"`
	Gate           *ReviewGate     `json:"review_gate,omitempty"`
	AdaptiveChoice *AdaptiveChoice `json:"adaptive_choice,omitempty"`
}

// VerifiedPredecessor identifies the exact result that released a follow-up.
type VerifiedPredecessor struct {
	Run               runref.Ref `json:"run"`
	ResultDigest      string     `json:"result_digest"`
	EvidenceDigest    string     `json:"evidence_digest"`
	PlanDigest        string     `json:"plan_digest"`
	DecisionRequestID string     `json:"decision_request_id"`
}

func (r *ReviewedEvidence) ApprovedPredecessor(plan PlanRef, decision *Decision) (VerifiedPredecessor, bool) {
	if r == nil || r.Gate == nil || decision == nil || decision.Choice != "approve" || decision.RequestID == "" ||
		r.Gate.PlanDigest != plan.Digest || !r.Gate.matches(decision.DecisionInput) {
		return VerifiedPredecessor{}, false
	}
	e := r.Evidence
	if e.Status != "consistent" || e.ResultDigest == "" || e.Digest == "" || e.Digest != r.Gate.EvidenceDigest ||
		e.Run.TaskID == "" || e.Run.RunID == "" || e.Run.Generation < 1 {
		return VerifiedPredecessor{}, false
	}
	return VerifiedPredecessor{Run: e.Run, ResultDigest: e.ResultDigest, EvidenceDigest: e.Digest,
		PlanDigest: plan.Digest, DecisionRequestID: decision.RequestID}, true
}

func (g ReviewGate) matches(d DecisionInput) bool {
	return d.GateID == g.ID && d.PlanDigest == g.PlanDigest && d.EvidenceDigest == g.EvidenceDigest
}

func (p *Progress) RecordVerification(observed ReviewedEvidence) {
	p.Evidence = append(p.Evidence, observed.Evidence)
	p.Current++
	switch {
	case p.CancelRequested:
		p.finish(CampaignCancelled)
	case observed.Evidence.Status != "consistent" ||
		(p.Plan.Mode == AdaptivePyBaMM && p.Current == 1 && observed.AdaptiveChoice == nil):
		p.finish(VerificationFailed)
	case p.Current == len(p.Trials):
		p.finish(ExecutionCompleted)
	default:
		p.Gate = observed.Gate
		p.AdaptiveChoice = observed.AdaptiveChoice
		p.Phase = AwaitingReview
	}
}

func (p *Progress) CancelVerification() {
	p.Current++
	p.finish(CampaignCancelled)
}

func (p Progress) CheckDecision(d DecisionInput, now time.Time) error {
	switch {
	case p.Phase != AwaitingReview || p.CancelRequested || p.Gate == nil || p.Decision != nil:
		return errors.New("review gate is no longer active")
	case !p.Gate.matches(d):
		return errors.New("review gate, plan or evidence has changed")
	case !now.Before(p.Gate.ExpiresAt):
		return errors.New("review gate has expired")
	case d.Choice != "approve" && d.Choice != "reject":
		return errors.New("review choice must be approve or reject")
	}
	return nil
}

func (p *Progress) CloseReview(now time.Time) {
	switch {
	case p.CancelRequested:
		p.finish(CampaignCancelled)
	case p.Decision != nil && p.Decision.Choice == "approve":
		p.Phase = Dispatching
	case p.Decision != nil:
		p.finish(ReviewRejected)
	case !now.Before(p.Gate.ExpiresAt):
		p.finish(ReviewExpired)
	}
}
