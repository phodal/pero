package store

import (
	"context"
	"errors"
	"slices"
	"time"

	"github.com/jackc/pgx/v5"
)

type DatasetImpact struct {
	Dataset     string            `json:"dataset"`
	From        DatasetVersionPin `json:"from"`
	To          DatasetVersionPin `json:"to"`
	AffectedRun RunRef            `json:"affected_run"`
	RunStatus   string            `json:"run_status"`
	PublishedAt time.Time         `json:"published_at"`
}

type DatasetImpacts struct {
	ProjectID string          `json:"project_id"`
	Notices   []DatasetImpact `json:"notices"`
	Truncated bool            `json:"truncated"`
}

func checkDatasetPredecessor(ctx context.Context, tx pgx.Tx, project, dataset string, pin *DatasetVersionPin) error {
	if pin == nil {
		return nil
	}
	var digest string
	err := tx.QueryRow(ctx, `SELECT sha256 FROM dataset_version_arrivals
		WHERE project_id=$1 AND dataset_id=$2 AND version=$3`, project, dataset, pin.Version).Scan(&digest)
	if errors.Is(err, pgx.ErrNoRows) || (err == nil && digest != pin.SHA256) {
		return ErrConflict
	}
	return err
}

// The original edge is immutable. A legacy replay can omit it without erasing it.
func recordDatasetVersion(ctx context.Context, tx pgx.Tx, project, dataset string, arrival DatasetVersionArrival, run RunRef) (*DatasetVersionPin, error) {
	var previous *DatasetVersion
	if arrival.Supersedes != nil {
		previous = &arrival.Supersedes.Version
	}
	_, err := tx.Exec(ctx, `INSERT INTO dataset_version_arrivals (project_id,dataset_id,version,sha256,previous_version,run_id)
		VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT (project_id,dataset_id,version) DO NOTHING`,
		project, dataset, arrival.Version, arrival.SHA256, previous, run.RunID)
	if err != nil {
		return nil, err
	}
	var saved *string
	var digest, savedRun, previousDigest string
	err = tx.QueryRow(ctx, `SELECT a.sha256,a.run_id,a.previous_version,COALESCE(p.sha256,'')
		FROM dataset_version_arrivals a LEFT JOIN dataset_version_arrivals p
		ON (p.project_id,p.dataset_id,p.version)=(a.project_id,a.dataset_id,a.previous_version)
		WHERE a.project_id=$1 AND a.dataset_id=$2 AND a.version=$3`, project, dataset, arrival.Version).
		Scan(&digest, &savedRun, &saved, &previousDigest)
	if err != nil {
		return nil, err
	}
	var original *DatasetVersionPin
	if saved != nil {
		original = &DatasetVersionPin{Version: DatasetVersion(*saved), SHA256: previousDigest}
	}
	if digest != arrival.SHA256 || savedRun != run.RunID || (arrival.Supersedes != nil &&
		(original == nil || *original != *arrival.Supersedes)) {
		return nil, ErrConflict
	}
	return original, nil
}

// DatasetFindingSource is issued only for a successfully completed, registered analysis.
func (s *Store) DatasetFindingSource(ctx context.Context, client *Client, project, dataset string, version DatasetVersion, run RunRef) (DatasetVersionPin, error) {
	if !slices.Contains(client.Projects, project) {
		return DatasetVersionPin{}, ErrNotFound
	}
	var pin DatasetVersionPin
	err := s.pool.QueryRow(ctx, `SELECT a.version,a.sha256 FROM dataset_version_arrivals a JOIN runs r ON r.id=a.run_id
		WHERE a.project_id=$1 AND a.dataset_id=$2 AND a.version=$3 AND r.task_id=$4 AND r.id=$5
		AND r.generation=$6 AND r.status='succeeded' AND r.spec->>'project_id'=$1`,
		project, dataset, version, run.TaskID, run.RunID, run.Generation).Scan(&pin.Version, &pin.SHA256)
	if errors.Is(err, pgx.ErrNoRows) {
		return DatasetVersionPin{}, ErrNotFound
	}
	return pin, err
}

const selectDatasetImpact = `SELECT a.dataset_id,p.version,p.sha256,a.version,a.sha256,r.task_id,r.id,r.generation,r.status,a.published_at
	FROM dataset_version_arrivals a JOIN dataset_version_arrivals p
	ON (p.project_id,p.dataset_id,p.version)=(a.project_id,a.dataset_id,a.previous_version)
	JOIN runs r ON r.id=p.run_id
	WHERE a.project_id=$1`

func scanDatasetImpact(row pgx.Row) (DatasetImpact, error) {
	var notice DatasetImpact
	err := row.Scan(&notice.Dataset, &notice.From.Version, &notice.From.SHA256, &notice.To.Version, &notice.To.SHA256,
		&notice.AffectedRun.TaskID, &notice.AffectedRun.RunID, &notice.AffectedRun.Generation, &notice.RunStatus, &notice.PublishedAt)
	return notice, err
}

// DatasetImpact resolves one immutable notice even after it leaves the recent list.
func (s *Store) DatasetImpact(ctx context.Context, client *Client, project, dataset string, version DatasetVersion) (DatasetImpact, error) {
	if !slices.Contains(client.Projects, project) {
		return DatasetImpact{}, ErrNotFound
	}
	notice, err := scanDatasetImpact(s.pool.QueryRow(ctx, selectDatasetImpact+" AND a.dataset_id=$2 AND a.version=$3", project, dataset, version))
	if errors.Is(err, pgx.ErrNoRows) {
		return DatasetImpact{}, ErrNotFound
	}
	return notice, err
}

// DatasetImpacts lists evidence-backed direct dependencies only. It does not
// declare coverage of Notebook or external results, or mutate any Run verdict.
// Pausing analysis affects future dispatch, not historical reads by project members.
func (s *Store) DatasetImpacts(ctx context.Context, client *Client, project string) (DatasetImpacts, error) {
	if !slices.Contains(client.Projects, project) {
		return DatasetImpacts{}, ErrNotFound
	}
	view := DatasetImpacts{ProjectID: project, Notices: []DatasetImpact{}}
	const limit = 50
	rows, err := s.pool.Query(ctx, selectDatasetImpact+` ORDER BY a.published_at DESC,a.dataset_id,a.version LIMIT $2`, project, limit+1)
	if err != nil {
		return DatasetImpacts{}, err
	}
	defer rows.Close()
	for rows.Next() {
		if len(view.Notices) == limit {
			view.Truncated = true
			break
		}
		notice, err := scanDatasetImpact(rows)
		if err != nil {
			return DatasetImpacts{}, err
		}
		view.Notices = append(view.Notices, notice)
	}
	return view, rows.Err()
}
