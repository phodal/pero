package store

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"slices"
	"strings"
	"unicode/utf8"

	"github.com/jackc/pgx/v5"
)

type DeliveryOutputKind string

const (
	DeliveryProposal  DeliveryOutputKind = "proposal"
	DeliveryCandidate DeliveryOutputKind = "candidate"
	DeliveryApproval  DeliveryOutputKind = "approval"
	DeliveryReport    DeliveryOutputKind = "report"
)

const maxDeliveryOutput = 64 * 1024

func (kind DeliveryOutputKind) filename() string {
	switch kind {
	case DeliveryProposal:
		return "proposal.md"
	case DeliveryCandidate:
		return "candidate.patch"
	case DeliveryApproval:
		return "approval.json"
	case DeliveryReport:
		return "verified.json"
	default:
		return ""
	}
}

type DeliveryOutput struct {
	Run     RunRef `json:"run"`
	BaseSHA string `json:"base_sha"`
	SHA256  string `json:"sha256"`
	Content string `json:"content"`
}

type DeliveryOutputRef struct {
	Path   string `json:"path"`
	RunID  string `json:"run_id"`
	SHA256 string `json:"sha256"`
}

type DeliveryOutputPreview struct {
	DeliveryOutputRef
	Content string `json:"content"`
}

// DeliveryReview is the exact baseline and candidate that a reviewer saw.
type DeliveryReview struct {
	BaseSHA     string `json:"base_sha"`
	PatchSHA256 string `json:"patch_sha256"`
	Approved    *bool  `json:"approved"`
}

type DeliveryDecision struct {
	DeliveryReview
	ReviewerID string `json:"reviewer_id"`
}

type deliveryVerification struct {
	BaseSHA     string   `json:"base_sha"`
	PatchSHA256 string   `json:"patch_sha256"`
	Passed      bool     `json:"passed"`
	Checks      []string `json:"checks"`
}

func deliverySHA(content string) string {
	digest := sha256.Sum256([]byte(content))
	return hex.EncodeToString(digest[:])
}

func (kind DeliveryOutputKind) bind(record DeliveryRecord, input DeliveryOutput, run *Run) error {
	link := record.evidence(string(kind))
	if link.ref == nil || link.evidence != nil || *link.ref != input.Run || record.BaseSHA != input.BaseSHA ||
		run.Ref() != input.Run || run.Spec.ProjectID != record.ProjectID || run.Status != "succeeded" {
		return ErrConflict
	}
	return nil
}

func deliveryOutput(ctx context.Context, q pgx.Tx, id string, kind DeliveryOutputKind) (DeliveryOutputPreview, error) {
	output := DeliveryOutputPreview{DeliveryOutputRef: DeliveryOutputRef{Path: kind.filename()}}
	err := q.QueryRow(ctx, `SELECT run_id,sha256,content FROM delivery_outputs WHERE delivery_id=$1 AND kind=$2`,
		id, kind).Scan(&output.RunID, &output.SHA256, &output.Content)
	if errors.Is(err, pgx.ErrNoRows) {
		err = ErrNotFound
	}
	return output, err
}

func (s *Store) ClientPublishDeliveryOutput(ctx context.Context, client *Client, project, id string, kind DeliveryOutputKind, input DeliveryOutput) (DeliveryOutputRef, error) {
	if (kind != DeliveryProposal && kind != DeliveryCandidate && kind != DeliveryReport) || len(input.Content) == 0 ||
		len(input.Content) > maxDeliveryOutput || !utf8.ValidString(input.Content) ||
		strings.ContainsRune(input.Content, 0) || deliverySHA(input.Content) != input.SHA256 {
		return DeliveryOutputRef{}, ErrDeliveryInput
	}
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return DeliveryOutputRef{}, err
	}
	defer tx.Rollback(ctx)
	if !slices.Contains(client.Projects, project) {
		return DeliveryOutputRef{}, ErrNotFound
	}
	record, err := readDelivery(tx.QueryRow(ctx, "SELECT "+deliveryColumns+
		" FROM project_deliveries WHERE project_id=$1 AND id=$2 AND owner_id=$3 FOR UPDATE", project, id, client.ID))
	if err != nil {
		return DeliveryOutputRef{}, err
	}
	run, err := readRun(tx.QueryRow(ctx, exactClientRun, input.Run.RunID, input.Run.TaskID, input.Run.Generation, client.Projects))
	if err != nil {
		return DeliveryOutputRef{}, err
	}
	if err := kind.bind(record, input, run); err != nil {
		return DeliveryOutputRef{}, err
	}
	switch kind {
	case DeliveryProposal:
		if record.Verification != nil {
			if _, err := deliveryOutput(ctx, tx, id, DeliveryProposal); err != nil {
				if errors.Is(err, ErrNotFound) {
					return DeliveryOutputRef{}, ErrConflict
				}
				return DeliveryOutputRef{}, err
			}
		}
	case DeliveryCandidate:
		if _, err := deliveryOutput(ctx, tx, id, DeliveryProposal); err != nil {
			return DeliveryOutputRef{}, err
		}
	case DeliveryReport:
		decision, err := recordedDeliveryDecision(ctx, tx, id)
		if err != nil {
			return DeliveryOutputRef{}, err
		}
		var verification deliveryVerification
		if json.Unmarshal([]byte(input.Content), &verification) != nil ||
			!verification.Passed || len(verification.Checks) == 0 || verification.BaseSHA != decision.BaseSHA ||
			verification.PatchSHA256 != decision.PatchSHA256 {
			return DeliveryOutputRef{}, ErrConflict
		}
	}

	output := DeliveryOutputPreview{DeliveryOutputRef: DeliveryOutputRef{Path: kind.filename(), RunID: input.Run.RunID, SHA256: input.SHA256}, Content: input.Content}
	if err := saveDeliveryOutput(ctx, tx, id, kind, output); err != nil {
		return DeliveryOutputRef{}, err
	}
	return output.DeliveryOutputRef, tx.Commit(ctx)
}

func recordedDeliveryDecision(ctx context.Context, tx pgx.Tx, id string) (DeliveryDecision, error) {
	output, err := deliveryOutput(ctx, tx, id, DeliveryApproval)
	if errors.Is(err, ErrNotFound) {
		return DeliveryDecision{}, ErrConflict
	}
	if err != nil {
		return DeliveryDecision{}, err
	}
	var decision DeliveryDecision
	if err := json.Unmarshal([]byte(output.Content), &decision); err != nil {
		return DeliveryDecision{}, err
	}
	if decision.Approved == nil || !*decision.Approved {
		return DeliveryDecision{}, ErrConflict
	}
	return decision, nil
}

func saveDeliveryOutput(ctx context.Context, tx pgx.Tx, id string, kind DeliveryOutputKind, output DeliveryOutputPreview) error {
	tag, err := tx.Exec(ctx, `INSERT INTO delivery_outputs(delivery_id,kind,run_id,sha256,content)
		VALUES($1,$2,$3,$4,$5) ON CONFLICT DO NOTHING`, id, kind, output.RunID, output.SHA256, output.Content)
	if err != nil || tag.RowsAffected() == 1 {
		return err
	}
	prior, err := deliveryOutput(ctx, tx, id, kind)
	if err != nil {
		return err
	}
	if prior != output {
		return ErrConflict
	}
	return nil
}

func (s *Store) ClientReviewDelivery(ctx context.Context, client *Client, project, id string, review DeliveryReview) (DeliveryDecision, error) {
	if review.Approved == nil || !deliveryBaseSHA.MatchString(review.BaseSHA) || !deliveryDigest.MatchString(review.PatchSHA256) {
		return DeliveryDecision{}, ErrDeliveryInput
	}
	if !slices.Contains(client.Projects, project) {
		return DeliveryDecision{}, ErrNotFound
	}
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return DeliveryDecision{}, err
	}
	defer tx.Rollback(ctx)
	record, err := readDelivery(tx.QueryRow(ctx, "SELECT "+deliveryColumns+
		" FROM project_deliveries WHERE project_id=$1 AND id=$2 AND owner_id<>$3 FOR UPDATE", project, id, client.ID))
	if err != nil {
		return DeliveryDecision{}, err
	}
	candidate, err := deliveryOutput(ctx, tx, id, DeliveryCandidate)
	if err != nil {
		return DeliveryDecision{}, err
	}
	if review.BaseSHA != record.BaseSHA || review.PatchSHA256 != candidate.SHA256 || record.Approval != nil {
		return DeliveryDecision{}, ErrConflict
	}
	decision := DeliveryDecision{DeliveryReview: review, ReviewerID: client.ID}
	body, err := json.MarshalIndent(decision, "", "  ")
	if err != nil {
		return DeliveryDecision{}, err
	}
	output := DeliveryOutputPreview{DeliveryOutputRef: DeliveryOutputRef{Path: DeliveryApproval.filename(), RunID: candidate.RunID,
		SHA256: deliverySHA(string(body))}, Content: string(body)}
	if err := saveDeliveryOutput(ctx, tx, id, DeliveryApproval, output); err != nil {
		return DeliveryDecision{}, err
	}
	return decision, tx.Commit(ctx)
}

func (s *Store) ClientDeliveryOutput(ctx context.Context, client *Client, project, id string, kind DeliveryOutputKind) (DeliveryOutputPreview, error) {
	output := DeliveryOutputPreview{DeliveryOutputRef: DeliveryOutputRef{Path: kind.filename()}}
	if output.Path == "" || !slices.Contains(client.Projects, project) {
		return DeliveryOutputPreview{}, ErrNotFound
	}
	err := s.pool.QueryRow(ctx, `SELECT o.run_id,o.sha256,o.content
		FROM delivery_outputs o JOIN project_deliveries d ON d.id=o.delivery_id
		WHERE d.project_id=$1 AND d.id=$2 AND o.kind=$3`, project, id, kind).Scan(&output.RunID, &output.SHA256, &output.Content)
	if errors.Is(err, pgx.ErrNoRows) {
		return DeliveryOutputPreview{}, ErrNotFound
	}
	if err != nil {
		return DeliveryOutputPreview{}, err
	}
	if output.SHA256 != deliverySHA(output.Content) {
		return DeliveryOutputPreview{}, errors.New("stored delivery output digest mismatch")
	}
	return output, nil
}

func deliveryOutputRefs(ctx context.Context, q deliveryOutputQuery, id string) (map[DeliveryOutputKind]DeliveryOutputRef, error) {
	rows, err := q.Query(ctx, `SELECT kind,run_id,sha256 FROM delivery_outputs WHERE delivery_id=$1`, id)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	refs := map[DeliveryOutputKind]DeliveryOutputRef{}
	for rows.Next() {
		var kind DeliveryOutputKind
		var ref DeliveryOutputRef
		if err := rows.Scan(&kind, &ref.RunID, &ref.SHA256); err != nil {
			return nil, err
		}
		ref.Path = kind.filename()
		refs[kind] = ref
	}
	return refs, rows.Err()
}

type deliveryOutputQuery interface {
	Query(context.Context, string, ...any) (pgx.Rows, error)
}
