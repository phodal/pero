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

// DatasetImpacts lists evidence-backed direct dependencies only. It does not
// declare coverage of Notebook or external results, or mutate any Run verdict.
func (s *Store) DatasetImpacts(ctx context.Context, client *Client, project string) (DatasetImpacts, error) {
	if !slices.Contains(client.Projects, project) {
		return DatasetImpacts{}, ErrNotFound
	}
	view := DatasetImpacts{ProjectID: project, Notices: []DatasetImpact{}}
	const limit = 50
	rows, err := s.pool.Query(ctx, `SELECT a.dataset_id,p.version,p.sha256,a.version,a.sha256,r.task_id,r.id,r.generation,r.status,a.published_at
		FROM dataset_version_arrivals a JOIN dataset_version_arrivals p
		ON (p.project_id,p.dataset_id,p.version)=(a.project_id,a.dataset_id,a.previous_version)
		JOIN dataset_analysis_bindings b ON (b.project_id,b.dataset_id)=(a.project_id,a.dataset_id)
		JOIN runs r ON r.id=p.run_id
		WHERE a.project_id=$1 AND b.enabled
		ORDER BY a.published_at DESC,a.dataset_id,a.version LIMIT $2`, project, limit+1)
	if err != nil {
		return DatasetImpacts{}, err
	}
	defer rows.Close()
	for rows.Next() {
		if len(view.Notices) == limit {
			view.Truncated = true
			break
		}
		var notice DatasetImpact
		if err := rows.Scan(&notice.Dataset, &notice.From.Version, &notice.From.SHA256, &notice.To.Version, &notice.To.SHA256,
			&notice.AffectedRun.TaskID, &notice.AffectedRun.RunID, &notice.AffectedRun.Generation, &notice.RunStatus, &notice.PublishedAt); err != nil {
			return DatasetImpacts{}, err
		}
		view.Notices = append(view.Notices, notice)
	}
	return view, rows.Err()
}
