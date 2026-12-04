package store

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"strings"

	"github.com/jackc/pgx/v5"
)

var (
	ErrComputePolicy = errors.New("invalid project compute policy")
	ErrQuotaUnknown  = errors.New("shared compute quota is unavailable for this project")
	ErrDataLocality  = errors.New("dataset version has no authorized placement on the requested Worker")
)

type DatasetVersion string

func (version DatasetVersion) valid() bool {
	return validEnrollmentID(string(version)) && !strings.ContainsAny(string(version), "/\\:")
}

func validDatasetSHA256(value string) bool {
	digest, err := hex.DecodeString(value)
	return err == nil && len(digest) == sha256.Size && strings.ToLower(value) == value
}

// DataResidence identifies a version at its project owner. Its physical
// location is supplied by the operator's policy.
type DataResidence struct {
	Project string         `json:"project"`
	Version DatasetVersion `json:"version"`
	SHA256  string         `json:"sha256,omitempty"`
}

func (d DataResidence) belongsTo(project string) bool {
	return d.Project == project && d.Version.valid() && (d.SHA256 == "" || validDatasetSHA256(d.SHA256))
}

type RunSharing struct {
	Data *DataResidence `json:"data,omitempty"`
}

type DatasetPlacement struct {
	Version      DatasetVersion `json:"version"`
	WorkerID     string         `json:"worker_id"`
	WorkspaceKey string         `json:"workspace_key"`
	SHA256       string         `json:"sha256,omitempty"`
}

type ProjectComputePolicy struct {
	Quota    *int               `json:"quota"`
	Datasets []DatasetPlacement `json:"datasets,omitempty"`
}

// ComputeAdmission records the policy decision with the claimed Run.
type ComputeAdmission struct {
	Project        string         `json:"project_id"`
	Quota          int            `json:"quota"`
	ActiveBefore   int            `json:"active_before"`
	WorkerID       string         `json:"worker_id"`
	DatasetVersion DatasetVersion `json:"dataset_version,omitempty"`
}

func (s *Store) ConfigureProjectCompute(ctx context.Context, project string, policy ProjectComputePolicy) error {
	if !validEnrollmentID(project) || policy.Quota == nil || *policy.Quota < 0 || *policy.Quota > 2147483647 || len(policy.Datasets) > 256 {
		return ErrComputePolicy
	}
	seen := make(map[DatasetVersion]bool, len(policy.Datasets))
	for _, placement := range policy.Datasets {
		if !placement.Version.valid() || !validEnrollmentID(placement.WorkerID) || !validEnrollmentID(placement.WorkspaceKey) ||
			(placement.SHA256 != "" && !validDatasetSHA256(placement.SHA256)) || seen[placement.Version] {
			return ErrComputePolicy
		}
		seen[placement.Version] = true
	}
	if policy.Datasets == nil {
		policy.Datasets = []DatasetPlacement{}
	}
	_, err := s.pool.Exec(ctx, `INSERT INTO project_compute_policies(project_id,quota,datasets) VALUES($1,$2,$3::jsonb)
		ON CONFLICT(project_id) DO UPDATE SET quota=EXCLUDED.quota,datasets=EXCLUDED.datasets`, project, *policy.Quota, policy.Datasets)
	return err
}

// Dataset placement uses the same rule for both dispatch and claim. Dispatch
// may omit a target, in which case the registered Worker can claim the Run.
func datasetPlacementMatches(workerParameter string) string {
	return `(NULLIF(spec->'sharing'->'data','null'::jsonb) IS NULL OR (
		COALESCE(spec->'sharing'->'data'->>'project','')=policy.project_id AND
		EXISTS (SELECT 1 FROM jsonb_array_elements(policy.datasets) binding
			WHERE binding->>'version'=spec->'sharing'->'data'->>'version'
			AND binding->>'workspace_key'=spec->>'workspace_key'
			AND (COALESCE(spec->'sharing'->'data'->>'sha256','')='' OR binding->>'sha256'=spec->'sharing'->'data'->>'sha256')
			AND (` + workerParameter + `='' OR binding->>'worker_id'=` + workerParameter + `))))`
}

func checkSharedDispatch(ctx context.Context, tx pgx.Tx, spec []byte, worker string) error {
	var quota int
	var local bool
	err := tx.QueryRow(ctx, `SELECT policy.quota,`+datasetPlacementMatches("$2")+`
		FROM (SELECT $1::jsonb AS spec) task
		JOIN project_compute_policies policy ON policy.project_id=spec->>'project_id'`, spec, worker).Scan(&quota, &local)
	if errors.Is(err, pgx.ErrNoRows) || err == nil && quota == 0 {
		return ErrQuotaUnknown
	}
	if err != nil {
		return err
	}
	if !local {
		return ErrDataLocality
	}
	return nil
}
