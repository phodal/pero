package store

import (
	"context"
	"encoding/json"
	"errors"
	"slices"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/phodal/pero/server/internal/artifacts"
	"github.com/phodal/pero/server/internal/delivery"
)

type DeliveryManifest = delivery.Manifest
type DeliveryEvidence = delivery.Artifact
type DeliveryVerificationTarget = delivery.VerificationTarget

var ErrDeliveryInput = delivery.ErrInput

type DeliveryRecord struct {
	ID        string `json:"id"`
	ProjectID string `json:"project_id"`
	DeliveryManifest
	CreatedAt time.Time `json:"created_at"`
}

type DeliveryView struct {
	DeliveryRecord
	AnalysisRun       *DeliveryRunView                         `json:"analysis_run,omitempty"`
	AnalysisRetryRun  *DeliveryRunView                         `json:"analysis_retry_run,omitempty"`
	ImplementationRun *DeliveryRunView                         `json:"implementation_run,omitempty"`
	VerificationRun   *DeliveryRunView                         `json:"verification_run,omitempty"`
	Campaign          *CampaignRecord                          `json:"campaign,omitempty"`
	Outputs           map[DeliveryOutputKind]DeliveryOutputRef `json:"outputs,omitempty"`
}

type DeliveryRunView struct {
	RunRef
	AgentID        string             `json:"agent_id"`
	WorkspaceKey   string             `json:"workspace_key"`
	WorkerID       string             `json:"worker_id,omitempty"`
	Status         string             `json:"status"`
	Reconciliation *RunReconciliation `json:"reconciliation,omitempty"`
	evidence       delivery.Run
}

type DeliveryRunChoice struct {
	RunRef
	Title      string `json:"title"`
	WorkerName string `json:"worker_name,omitempty"`
}

type deliveryRunLink struct {
	ref  *RunRef
	view **DeliveryRunView
}

const deliveryColumns = "id,project_id,manifest,created_at"

func readDelivery(row pgx.Row) (DeliveryRecord, error) {
	var result DeliveryRecord
	var raw []byte
	if err := row.Scan(&result.ID, &result.ProjectID, &raw, &result.CreatedAt); err != nil {
		if errors.Is(err, pgx.ErrNoRows) {
			return DeliveryRecord{}, ErrNotFound
		}
		return DeliveryRecord{}, err
	}
	return result, json.Unmarshal(raw, &result.DeliveryManifest)
}

type DeliveryPage struct {
	Deliveries []DeliveryRecord `json:"deliveries"`
	NextCursor string           `json:"next_cursor,omitempty"`
}

func (s *Store) ClientDeliveries(ctx context.Context, client *Client, project, before string) (DeliveryPage, error) {
	if !slices.Contains(client.Projects, project) {
		return DeliveryPage{}, ErrNotFound
	}
	const pageSize = 50
	rows, err := s.pool.Query(ctx, "SELECT "+deliveryColumns+` FROM project_deliveries
		WHERE project_id=$1 AND ($2='' OR (created_at,id)<(
			SELECT created_at,id FROM project_deliveries WHERE project_id=$1 AND id=$2))
		ORDER BY created_at DESC,id DESC LIMIT $3`, project, before, pageSize+1)
	if err != nil {
		return DeliveryPage{}, err
	}
	defer rows.Close()
	page := DeliveryPage{Deliveries: []DeliveryRecord{}}
	for rows.Next() {
		if len(page.Deliveries) == pageSize {
			page.NextCursor = page.Deliveries[pageSize-1].ID
			break
		}
		entry, err := readDelivery(rows)
		if err != nil {
			return DeliveryPage{}, err
		}
		page.Deliveries = append(page.Deliveries, entry)
	}
	return page, rows.Err()
}

// ClientDeliveryRunChoices lists bounded recent exact Runs. Earlier generations
// remain available here even when the Task list points at a newer Run.
func (s *Store) ClientDeliveryRunChoices(ctx context.Context, client *Client, project string) ([]DeliveryRunChoice, error) {
	if !slices.Contains(client.Projects, project) {
		return nil, ErrNotFound
	}
	rows, err := s.pool.Query(ctx, `SELECT r.task_id,r.id,r.generation,r.spec->>'title',COALESCE(w.name,'')
		FROM runs r JOIN tasks t ON t.id=r.task_id
		LEFT JOIN workers w ON w.id=COALESCE(r.worker_id,r.target_worker_id)
		WHERE t.spec->>'project_id'=$1 AND r.spec->>'project_id'=$1
		ORDER BY r.created_at DESC,r.id DESC LIMIT 50`, project)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	choices := []DeliveryRunChoice{}
	for rows.Next() {
		var choice DeliveryRunChoice
		if err := rows.Scan(&choice.TaskID, &choice.RunID, &choice.Generation, &choice.Title, &choice.WorkerName); err != nil {
			return nil, err
		}
		choices = append(choices, choice)
	}
	return choices, rows.Err()
}

func (s *Store) clientDelivery(ctx context.Context, client *Client, project, id string) (DeliveryRecord, error) {
	if !slices.Contains(client.Projects, project) {
		return DeliveryRecord{}, ErrNotFound
	}
	return readDelivery(s.pool.QueryRow(ctx, "SELECT "+deliveryColumns+" FROM project_deliveries WHERE project_id=$1 AND id=$2", project, id))
}

func (s *Store) ClientDelivery(ctx context.Context, client *Client, project, id string) (DeliveryView, error) {
	record, err := s.clientDelivery(ctx, client, project, id)
	if err != nil {
		return DeliveryView{}, err
	}
	view, err := s.projectDelivery(ctx, client, record)
	if err != nil {
		return DeliveryView{}, err
	}
	view.Outputs, err = deliveryOutputRefs(ctx, s.pool, id)
	return view, err
}

func (s *Store) projectDelivery(ctx context.Context, client *Client, record DeliveryRecord) (DeliveryView, error) {
	view := DeliveryView{DeliveryRecord: record}
	if record.CampaignID != "" {
		campaign, err := s.ClientCampaign(ctx, client, record.ProjectID, record.CampaignID)
		if err != nil {
			return DeliveryView{}, err
		}
		view.Campaign = &campaign
	}
	for _, link := range []deliveryRunLink{
		{record.Analysis, &view.AnalysisRun}, {record.AnalysisRetry, &view.AnalysisRetryRun}, {record.Implementation, &view.ImplementationRun}, {record.Verification, &view.VerificationRun},
	} {
		if link.ref == nil {
			continue
		}
		run, err := s.ClientProjectRun(ctx, client, record.ProjectID, link.ref.RunID)
		if err != nil {
			return DeliveryView{}, err
		}
		if run.Ref() != *link.ref {
			return DeliveryView{}, ErrNotFound
		}
		worker := run.WorkerID
		if worker == "" {
			worker = run.targetWorkerID
		}
		*link.view = &DeliveryRunView{RunRef: run.Ref(), AgentID: run.Spec.AgentID,
			WorkspaceKey: run.Spec.WorkspaceKey, WorkerID: worker, Status: run.Status, Reconciliation: run.Reconciliation(),
			evidence: run.deliveryEvidence(record.ProjectID)}
	}
	if view.AnalysisRetryRun != nil && view.AnalysisRun.Reconciliation == nil {
		return DeliveryView{}, ErrConflict
	}
	return view, nil
}

func (s *Store) ClientWriteDelivery(ctx context.Context, client *Client, project, id, request string, manifest DeliveryManifest) (DeliveryRecord, error) {
	if !slices.Contains(client.Projects, project) {
		return DeliveryRecord{}, ErrNotFound
	}
	if err := manifest.Validate(id == ""); err != nil {
		return DeliveryRecord{}, err
	}
	entry := DeliveryRecord{ID: id, ProjectID: project, DeliveryManifest: manifest}
	view, err := s.projectDelivery(ctx, client, entry)
	if err != nil {
		return DeliveryRecord{}, err
	}
	for _, kind := range delivery.Kinds {
		if link := manifest.Artifact(kind); link.Artifact != nil {
			if _, err := s.resolveDeliveryEvidence(ctx, project, link); err != nil {
				return DeliveryRecord{}, err
			}
		}
	}
	raw, err := json.Marshal(manifest)
	if err != nil {
		return DeliveryRecord{}, err
	}
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return DeliveryRecord{}, err
	}
	defer tx.Rollback(ctx)

	if id != "" {
		prior, err := readDelivery(tx.QueryRow(ctx, "SELECT "+deliveryColumns+
			" FROM project_deliveries WHERE project_id=$1 AND id=$2 AND owner_id=$3 FOR UPDATE", project, id, client.ID))
		if err != nil {
			return DeliveryRecord{}, err
		}
		if err := requireChangedVerificationTarget(ctx, tx, project, prior.VerificationTarget, manifest.VerificationTarget); err != nil {
			return DeliveryRecord{}, err
		}
		state, err := loadDeliveryState(ctx, tx, prior)
		if err != nil {
			return DeliveryRecord{}, err
		}
		var verification delivery.Run
		if view.VerificationRun != nil {
			verification = view.VerificationRun.evidence
		}
		if err := state.Append(manifest, verification); err != nil {
			return DeliveryRecord{}, deliveryError(err)
		}
		entry, err = readDelivery(tx.QueryRow(ctx, "UPDATE project_deliveries SET manifest=$2 WHERE id=$1 RETURNING "+deliveryColumns, id, raw))
		if err != nil {
			return DeliveryRecord{}, err
		}
		return entry, tx.Commit(ctx)
	}

	if err := requireProjectWorker(ctx, tx, project, manifest.VerificationTarget); err != nil {
		return DeliveryRecord{}, err
	}
	if request == "" || len(request) > 128 {
		return DeliveryRecord{}, ErrDeliveryInput
	}
	key := "client:" + client.ID + ":delivery:" + request
	operation := "delivery:" + project
	prior, digest, err := receipt(ctx, tx, key, operation, manifest)
	if err != nil {
		return DeliveryRecord{}, err
	}
	if prior != "" {
		return readDelivery(tx.QueryRow(ctx, "SELECT "+deliveryColumns+" FROM project_deliveries WHERE project_id=$1 AND id=$2", project, prior))
	}
	id = newID("delivery")
	entry, err = readDelivery(tx.QueryRow(ctx, "INSERT INTO project_deliveries(id,project_id,owner_id,manifest) VALUES($1,$2,$3,$4) RETURNING "+deliveryColumns,
		id, project, client.ID, raw))
	if err != nil {
		return DeliveryRecord{}, err
	}
	if err = saveReceipt(ctx, tx, key, operation, digest, id); err != nil {
		return DeliveryRecord{}, err
	}
	return entry, tx.Commit(ctx)
}

// requireProjectWorker accepts a nil target. A non-nil target must name a Worker
// that exists and lists this Project; temporary ineligibility is checked later
// at approval dispatch so a briefly unavailable Worker can be retried.
func requireProjectWorker(ctx context.Context, tx pgx.Tx, project string, target *DeliveryVerificationTarget) error {
	if target == nil {
		return nil
	}
	var projects []string
	err := tx.QueryRow(ctx, `SELECT projects FROM workers WHERE id=$1`, target.WorkerID).Scan(&projects)
	if errors.Is(err, pgx.ErrNoRows) {
		return ErrNotFound
	}
	if err != nil {
		return err
	}
	if !slices.Contains(projects, project) {
		return ErrForbidden
	}
	return nil
}

func requireChangedVerificationTarget(ctx context.Context, tx pgx.Tx, project string, prior, next *DeliveryVerificationTarget) error {
	if next == nil {
		return nil
	}
	if prior != nil && *prior == *next {
		return nil
	}
	return requireProjectWorker(ctx, tx, project, next)
}

func (s *Store) ClientDeliveryEvidence(ctx context.Context, client *Client, project, id, kind string) (artifacts.Entry, error) {
	record, err := s.clientDelivery(ctx, client, project, id)
	if err != nil {
		return artifacts.Entry{}, err
	}
	return s.resolveDeliveryEvidence(ctx, project, record.Artifact(delivery.Kind(kind)))
}

func (s *Store) resolveDeliveryEvidence(ctx context.Context, project string, link delivery.ArtifactLink) (artifacts.Entry, error) {
	if link.Run == nil || link.Artifact == nil {
		return artifacts.Entry{}, ErrNotFound
	}
	file := link.Artifact
	export, err := s.ArtifactExport(ctx, file.ExportID)
	if err != nil {
		return artifacts.Entry{}, err
	}
	source := export.Source
	if export.Phase != artifacts.Committed || export.Manifest == nil || source.ProjectID != project ||
		source.TaskID != link.Run.TaskID || source.RunID != link.Run.RunID || source.Generation != link.Run.Generation {
		return artifacts.Entry{}, ErrNotFound
	}
	for _, entry := range export.Manifest.Entries {
		if entry.ID == file.FileID && entry.SHA256 == "sha256:"+file.SHA256 {
			return entry, nil
		}
	}
	return artifacts.Entry{}, ErrNotFound
}
