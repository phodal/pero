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
	// Lineage lists intermediate version IDs in ascending path order, excluding the endpoints.
	Lineage        []string `json:"lineage,omitempty"`
	LineageLimited bool     `json:"lineage_limited,omitempty"`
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

// The only graph edges here are publisher-attested supersessions within one
// dataset. This is not a claim about which Runs were inputs to other Runs.
const datasetImpactDepth = 8

const walkDatasetImpact = `WITH RECURSIVE changes AS (
	SELECT project_id,dataset_id,version,sha256,previous_version,published_at
	FROM dataset_version_arrivals
	WHERE project_id=$1 AND previous_version IS NOT NULL`

const expandDatasetImpact = `
), lineage AS (
	SELECT a.project_id,a.dataset_id,a.version AS changed,a.sha256 AS changed_sha,
		a.published_at,p.version AS source,p.sha256 AS source_sha,p.run_id,p.previous_version,
		ARRAY[p.version,a.version] AS path,1 AS depth
	FROM changes a JOIN dataset_version_arrivals p
	ON (p.project_id,p.dataset_id,p.version)=(a.project_id,a.dataset_id,a.previous_version)
	UNION ALL
	SELECT l.project_id,l.dataset_id,l.changed,l.changed_sha,l.published_at,p.version,p.sha256,p.run_id,
		p.previous_version,array_prepend(p.version,l.path),l.depth+1
	FROM lineage l JOIN dataset_version_arrivals p
	ON (p.project_id,p.dataset_id,p.version)=(l.project_id,l.dataset_id,l.previous_version)
	WHERE l.depth<$2 AND NOT p.version=ANY(l.path)
)
SELECT l.dataset_id,l.source,l.source_sha,l.changed,l.changed_sha,r.task_id,r.id,r.generation,r.status,l.published_at,
	l.path[2:cardinality(l.path)-1],
	COALESCE($2>1 AND (l.previous_version=ANY(l.path) OR (l.depth=$2 AND l.previous_version IS NOT NULL)),false)
	FROM lineage l JOIN runs r ON r.id=l.run_id AND r.spec->>'project_id'=l.project_id`

func scanDatasetImpact(row pgx.Row) (DatasetImpact, error) {
	var notice DatasetImpact
	err := row.Scan(&notice.Dataset, &notice.From.Version, &notice.From.SHA256, &notice.To.Version, &notice.To.SHA256,
		&notice.AffectedRun.TaskID, &notice.AffectedRun.RunID, &notice.AffectedRun.Generation, &notice.RunStatus, &notice.PublishedAt,
		&notice.Lineage, &notice.LineageLimited)
	return notice, err
}

// DatasetImpact resolves one immutable notice even after it leaves the recent list.
// An omitted source keeps the original direct-predecessor contract.
func (s *Store) DatasetImpact(ctx context.Context, client *Client, project, dataset string, version, source DatasetVersion) (DatasetImpact, error) {
	if !slices.Contains(client.Projects, project) {
		return DatasetImpact{}, ErrNotFound
	}
	query := walkDatasetImpact + " AND dataset_id=$3 AND version=$4" + expandDatasetImpact
	args := []any{project, 1, dataset, version}
	if source != "" {
		query += " WHERE l.source=$5"
		args[1] = datasetImpactDepth
		args = append(args, source)
	}
	notice, err := scanDatasetImpact(s.pool.QueryRow(ctx, query, args...))
	if errors.Is(err, pgx.ErrNoRows) {
		return DatasetImpact{}, ErrNotFound
	}
	return notice, err
}

// DatasetImpacts only follows explicit version edges. Pausing analysis affects
// future dispatch, not historical reads by project members.
func (s *Store) DatasetImpacts(ctx context.Context, client *Client, project string, includeLineage bool) (DatasetImpacts, error) {
	if !slices.Contains(client.Projects, project) {
		return DatasetImpacts{}, ErrNotFound
	}
	view := DatasetImpacts{ProjectID: project, Notices: []DatasetImpact{}}
	const limit = 50
	depth := 1
	if includeLineage {
		depth = datasetImpactDepth
	}
	rows, err := s.pool.Query(ctx, walkDatasetImpact+`
		ORDER BY published_at DESC,dataset_id,version LIMIT $3`+expandDatasetImpact+`
		ORDER BY l.published_at DESC,l.dataset_id,l.changed,l.depth`, project, depth, limit+1)
	if err != nil {
		return DatasetImpacts{}, err
	}
	defer rows.Close()
	// The 51 most recent publications each contribute at most eight rows.
	// Give ancestor rows their own budget without reordering retained notices.
	directCount, ancestorCount := 0, 0
	for rows.Next() {
		notice, err := scanDatasetImpact(rows)
		if err != nil {
			return DatasetImpacts{}, err
		}
		count := &directCount
		if len(notice.Lineage) != 0 {
			count = &ancestorCount
		}
		if *count == limit {
			view.Truncated = true
			continue
		}
		(*count)++
		view.Notices = append(view.Notices, notice)
	}
	return view, rows.Err()
}
