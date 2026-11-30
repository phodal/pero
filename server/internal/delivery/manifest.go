// Package delivery defines a shared Project's immutable evidence bindings.
package delivery

import (
	"errors"
	"regexp"
	"strings"
	"unicode/utf8"

	"github.com/phodal/pero/server/internal/runref"
)

// Manifest links a Coding Delivery to its execution, verification target, and evidence.
type Manifest struct {
	Title              string              `json:"title"`
	BaseSHA            string              `json:"base_sha"`
	CampaignID         string              `json:"campaign_id,omitempty"`
	Analysis           *runref.Ref         `json:"analysis,omitempty"`
	AnalysisRetry      *runref.Ref         `json:"analysis_retry,omitempty"`
	Implementation     *runref.Ref         `json:"implementation,omitempty"`
	Verification       *runref.Ref         `json:"verification,omitempty"`
	VerificationTarget *VerificationTarget `json:"verification_target,omitempty"`
	Proposal           *Artifact           `json:"proposal,omitempty"`
	Candidate          *Artifact           `json:"candidate,omitempty"`
	Approval           *Artifact           `json:"approval,omitempty"`
	Report             *Artifact           `json:"report,omitempty"`
}

// VerificationTarget identifies the verifier selected by the delivery owner.
type VerificationTarget struct {
	WorkerID     string `json:"worker_id"`
	WorkspaceKey string `json:"workspace_key"`
	AgentID      string `json:"agent_id"`
}

// Artifact identifies an entry in the committed manifest of its Run.
type Artifact struct {
	ExportID string `json:"export_id"`
	FileID   string `json:"file_id"`
	SHA256   string `json:"sha256"`
}

var ErrInput = errors.New("invalid delivery manifest or evidence binding")
var validKey = regexp.MustCompile("^[a-zA-Z0-9_-]{1,128}$")
var validBaseSHA = regexp.MustCompile("^([a-f0-9]{40}|[a-f0-9]{64})$")
var validDigest = regexp.MustCompile("^[a-f0-9]{64}$")

var ErrConflict = errors.New("delivery transition conflicts with recorded evidence")
var ErrNotFound = errors.New("delivery prerequisite is absent")

type ArtifactLink struct {
	Run      *runref.Ref
	Artifact *Artifact
}

func (m Manifest) Artifact(kind Kind) ArtifactLink {
	switch kind {
	case Proposal:
		return ArtifactLink{m.Analysis, m.Proposal}
	case Candidate:
		return ArtifactLink{m.Implementation, m.Candidate}
	case Approval:
		return ArtifactLink{m.Implementation, m.Approval}
	case Report:
		return ArtifactLink{m.Verification, m.Report}
	default:
		return ArtifactLink{}
	}
}

var Kinds = [...]Kind{Proposal, Candidate, Approval, Report}

func (m Manifest) hasArtifacts() bool {
	return m.Proposal != nil || m.Candidate != nil || m.Approval != nil || m.Report != nil
}

func (m Manifest) Validate(creating bool) error {
	if strings.TrimSpace(m.Title) == "" || utf8.RuneCountInString(m.Title) > 240 || strings.ContainsRune(m.Title, 0) ||
		!validBaseSHA.MatchString(m.BaseSHA) || (m.Analysis == nil && m.CampaignID == "") ||
		(m.CampaignID != "" && !validKey.MatchString(m.CampaignID)) {
		return ErrInput
	}
	if target := m.VerificationTarget; target != nil {
		if !validKey.MatchString(target.WorkerID) || m.hasArtifacts() || (creating && m.Verification != nil) {
			return ErrInput
		}
		for _, field := range []string{target.WorkspaceKey, target.AgentID} {
			if strings.TrimSpace(field) == "" || utf8.RuneCountInString(field) > 128 || strings.ContainsRune(field, 0) {
				return ErrInput
			}
		}
	}
	if m.AnalysisRetry != nil && (m.Analysis == nil || m.Analysis.TaskID != m.AnalysisRetry.TaskID || m.AnalysisRetry.Generation <= m.Analysis.Generation) {
		return ErrInput
	}
	seen := map[string]bool{}
	for _, run := range []*runref.Ref{m.Analysis, m.AnalysisRetry, m.Implementation, m.Verification} {
		if run == nil {
			continue
		}
		if run.Generation < 1 || !validKey.MatchString(run.TaskID) || !validKey.MatchString(run.RunID) || seen[run.RunID] {
			return ErrInput
		}
		seen[run.RunID] = true
	}
	for _, kind := range Kinds {
		link := m.Artifact(kind)
		e := link.Artifact
		if e != nil && (link.Run == nil || e.ExportID == "" || len(e.ExportID) > 128 ||
			!validKey.MatchString(e.FileID) || !validDigest.MatchString(e.SHA256)) {
			return ErrInput
		}
	}
	return nil
}

// preserve preserves the published baseline and evidence. The verification
// target may change or clear only while the Delivery is still pending a
// decision; after approval or rejection it stays frozen.
func (m Manifest) preserve(prior Manifest, decided bool) error {
	if m.Title != prior.Title || m.BaseSHA != prior.BaseSHA ||
		(prior.CampaignID != "" && prior.CampaignID != m.CampaignID) {
		return ErrConflict
	}
	if decided && ((m.VerificationTarget == nil) != (prior.VerificationTarget == nil) ||
		(m.VerificationTarget != nil && *m.VerificationTarget != *prior.VerificationTarget)) {
		return ErrConflict
	}
	for _, pair := range [][2]*runref.Ref{{prior.Analysis, m.Analysis}, {prior.AnalysisRetry, m.AnalysisRetry}, {prior.Implementation, m.Implementation}, {prior.Verification, m.Verification}} {
		if pair[0] != nil && (pair[1] == nil || *pair[0] != *pair[1]) {
			return ErrConflict
		}
	}
	for _, kind := range Kinds {
		old, next := prior.Artifact(kind).Artifact, m.Artifact(kind).Artifact
		if old != nil && (next == nil || *old != *next) {
			return ErrConflict
		}
	}
	return nil
}
