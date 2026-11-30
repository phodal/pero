package store

import (
	"context"
	"encoding/json"
	"errors"
	"slices"

	"github.com/jackc/pgx/v5"
	"github.com/phodal/pero/server/internal/delivery"
)

type DeliveryOutputKind = delivery.Kind

const (
	DeliveryProposal  = delivery.Proposal
	DeliveryCandidate = delivery.Candidate
	DeliveryApproval  = delivery.Approval
	DeliveryReport    = delivery.Report
)

type DeliveryOutput = delivery.Output
type DeliveryOutputRef = delivery.OutputRef
type DeliveryOutputPreview = delivery.Preview
type DeliveryReview = delivery.Review
type DeliveryDecision = delivery.Decision

func (run *Run) deliveryEvidence(project string) delivery.Run {
	return delivery.Run{CreatedAt: run.createdAt, Tags: run.Spec.Tags, Succeeded: run.Spec.ProjectID == project && run.Status == "succeeded"}
}

func deliveryError(err error) error {
	switch err {
	case delivery.ErrConflict:
		return ErrConflict
	case delivery.ErrNotFound:
		return ErrNotFound
	default:
		return err
	}
}

func loadDeliveryState(ctx context.Context, q deliveryOutputQuery, record DeliveryRecord) (delivery.State, error) {
	outputs, err := deliveryOutputRefs(ctx, q, record.ID)
	if err != nil {
		return delivery.State{}, err
	}
	state := delivery.State{ID: record.ID, Manifest: record.DeliveryManifest, Outputs: outputs}
	if _, ok := outputs[delivery.Approval]; ok {
		var content string
		if err := q.QueryRow(ctx, `SELECT content,created_at FROM delivery_outputs WHERE delivery_id=$1 AND kind=$2`,
			record.ID, delivery.Approval).Scan(&content, &state.DecisionAt); err != nil {
			return delivery.State{}, err
		}
		var decision delivery.Decision
		if err := json.Unmarshal([]byte(content), &decision); err != nil {
			return delivery.State{}, err
		}
		state.Decision = &decision
	}
	return state, nil
}

func (s *Store) ClientPublishDeliveryOutput(ctx context.Context, client *Client, project, id string, kind DeliveryOutputKind, input DeliveryOutput) (DeliveryOutputRef, error) {
	if err := input.Validate(kind); err != nil {
		return DeliveryOutputRef{}, err
	}
	var verification delivery.Verification
	if kind == delivery.Report && json.Unmarshal([]byte(input.Content), &verification) != nil {
		return DeliveryOutputRef{}, ErrConflict
	}
	if !slices.Contains(client.Projects, project) {
		return DeliveryOutputRef{}, ErrNotFound
	}
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return DeliveryOutputRef{}, err
	}
	defer tx.Rollback(ctx)
	record, err := readDelivery(tx.QueryRow(ctx, "SELECT "+deliveryColumns+
		" FROM project_deliveries WHERE project_id=$1 AND id=$2 AND owner_id=$3 FOR UPDATE", project, id, client.ID))
	if err != nil {
		return DeliveryOutputRef{}, err
	}
	run, err := readRun(tx.QueryRow(ctx, exactClientRun, input.Run.RunID, input.Run.TaskID, input.Run.Generation, client.Projects))
	if err != nil {
		return DeliveryOutputRef{}, err
	}
	state, err := loadDeliveryState(ctx, tx, record)
	if err != nil {
		return DeliveryOutputRef{}, err
	}
	output, err := state.Publish(kind, input, run.deliveryEvidence(record.ProjectID), verification)
	if err != nil {
		return DeliveryOutputRef{}, deliveryError(err)
	}
	if err := saveDeliveryOutput(ctx, tx, id, kind, output); err != nil {
		return DeliveryOutputRef{}, err
	}
	return output.OutputRef, tx.Commit(ctx)
}

func saveDeliveryOutput(ctx context.Context, tx pgx.Tx, id string, kind DeliveryOutputKind, output DeliveryOutputPreview) error {
	_, err := tx.Exec(ctx, `INSERT INTO delivery_outputs(delivery_id,kind,run_id,sha256,content)
		VALUES($1,$2,$3,$4,$5) ON CONFLICT DO NOTHING`, id, kind, output.RunID, output.SHA256, output.Content)
	return err
}

func (s *Store) ClientReviewDelivery(ctx context.Context, client *Client, project, id string, review DeliveryReview) (DeliveryDecision, error) {
	if err := review.Validate(); err != nil {
		return DeliveryDecision{}, err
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
	state, err := loadDeliveryState(ctx, tx, record)
	if err != nil {
		return DeliveryDecision{}, err
	}
	decision, err := state.Decide(review, client.ID)
	if err != nil {
		return DeliveryDecision{}, deliveryError(err)
	}
	body, err := json.MarshalIndent(decision, "", "  ")
	if err != nil {
		return DeliveryDecision{}, err
	}
	output := DeliveryOutputPreview{OutputRef: DeliveryOutputRef{Path: delivery.Approval.Filename(), RunID: state.Outputs[delivery.Candidate].RunID,
		SHA256: delivery.Digest(string(body))}, Content: string(body)}
	if err := saveDeliveryOutput(ctx, tx, id, delivery.Approval, output); err != nil {
		return DeliveryDecision{}, err
	}
	return decision, tx.Commit(ctx)
}

func (s *Store) ClientDeliveryOutput(ctx context.Context, client *Client, project, id string, kind DeliveryOutputKind) (DeliveryOutputPreview, error) {
	output := DeliveryOutputPreview{OutputRef: DeliveryOutputRef{Path: kind.Filename()}}
	if output.Path == "" || !slices.Contains(client.Projects, project) {
		return DeliveryOutputPreview{}, ErrNotFound
	}
	err := s.pool.QueryRow(ctx, `SELECT o.run_id,o.sha256,o.content
		FROM delivery_outputs o JOIN project_deliveries d ON d.id=o.delivery_id
		WHERE d.project_id=$1 AND d.id=$2 AND o.kind=$3`, project, id, kind).Scan(&output.RunID, &output.SHA256, &output.Content)
	if errors.Is(err, pgx.ErrNoRows) {
		err = ErrNotFound
	}
	if err != nil {
		return DeliveryOutputPreview{}, err
	}
	if output.SHA256 != delivery.Digest(output.Content) {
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
		ref.Path = kind.Filename()
		refs[kind] = ref
	}
	return refs, rows.Err()
}

type deliveryOutputQuery interface {
	Query(context.Context, string, ...any) (pgx.Rows, error)
	QueryRow(context.Context, string, ...any) pgx.Row
}
