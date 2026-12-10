package store

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"slices"
	"strings"

	"github.com/jackc/pgx/v5"
)

var (
	ErrDatasetAnalysisInput    = errors.New("invalid dataset analysis binding or immutable version")
	ErrDatasetAnalysisDisabled = errors.New("dataset analysis binding is disabled")
)

type DatasetAnalysisMethod string

const CSVRecordsV1 DatasetAnalysisMethod = "csv-records-v1"

const datasetCSVAgent = "pero-data-csv-records-v1"
const datasetCSVPrefix = "PERO_DATA_CSV_RECORDS_V1 "
const datasetCSVAcceptance = "Count records in the exact dataset version and retain the input digest."

type DatasetAnalysisBinding struct {
	Enabled      bool                  `json:"enabled"`
	Method       DatasetAnalysisMethod `json:"method"`
	WorkerID     string                `json:"worker_id"`
	WorkspaceKey string                `json:"workspace_key"`
}

type DatasetVersionPin struct {
	Version DatasetVersion `json:"version"`
	SHA256  string         `json:"sha256"`
}

type DatasetVersionArrival struct {
	Version    DatasetVersion     `json:"version"`
	SHA256     string             `json:"sha256"`
	Supersedes *DatasetVersionPin `json:"supersedes,omitempty"`
}

type DatasetAnalysisReceipt struct {
	Dataset string                `json:"dataset"`
	Method  DatasetAnalysisMethod `json:"method"`
	DatasetVersionArrival
	TrialReceipt
}

func (b DatasetAnalysisBinding) valid() bool {
	return b.Method == CSVRecordsV1 && validEnrollmentID(b.WorkerID) && validEnrollmentID(b.WorkspaceKey)
}

func (a DatasetVersionArrival) valid() bool {
	return a.Version.valid() && validDatasetSHA256(a.SHA256) && (a.Supersedes == nil ||
		(a.Supersedes.Version != a.Version && a.Supersedes.Version.valid() && validDatasetSHA256(a.Supersedes.SHA256)))
}

func (spec Spec) validDatasetAnalysisTask() bool {
	body, ok := strings.CutPrefix(spec.Prompt, datasetCSVPrefix)
	var arrival DatasetVersionArrival
	return ok && json.Unmarshal([]byte(body), &arrival) == nil &&
		spec.Acceptance == datasetCSVAcceptance && spec.Sharing != nil && spec.Sharing.Data != nil &&
		spec.Sharing.Data.SHA256 != "" && spec.Sharing.Data.SHA256 == arrival.SHA256 &&
		spec.Sharing.Data.Version == arrival.Version
}

func (b DatasetAnalysisBinding) trial(project, dataset string, arrival DatasetVersionArrival) TrialInput {
	// Supersession describes impact, not the inputs of this independently
	// authorized analysis. Keep the existing Worker payload stable.
	payload, _ := json.Marshal(DatasetVersionPin{Version: arrival.Version, SHA256: arrival.SHA256})
	return TrialInput{WorkerID: b.WorkerID, Task: Spec{
		Title:      "Inspect dataset " + dataset,
		Prompt:     datasetCSVPrefix + string(payload),
		Acceptance: datasetCSVAcceptance,
		ProjectID:  project, WorkspaceKey: b.WorkspaceKey, AgentID: datasetCSVAgent,
		Sharing: &RunSharing{Data: &DataResidence{Project: project, Version: arrival.Version, SHA256: arrival.SHA256}},
	}}
}

// ConfigureDatasetAnalysis fixes the publisher, method and data-resident Worker.
// The publisher can enable or disable the binding without changing its identity.
func (s *Store) ConfigureDatasetAnalysis(ctx context.Context, client *Client, project, dataset string, binding DatasetAnalysisBinding) error {
	if !validEnrollmentID(dataset) || !binding.valid() {
		return ErrDatasetAnalysisInput
	}
	if !slices.Contains(client.Projects, project) {
		return ErrNotFound
	}
	result, err := s.pool.Exec(ctx, `INSERT INTO dataset_analysis_bindings(project_id,dataset_id,publisher_id,method,worker_id,workspace_key,enabled)
		SELECT $1,$2,$3,$4,id,$6,$7 FROM workers WHERE id=$5 AND $1=ANY(projects)
		ON CONFLICT(project_id,dataset_id) DO UPDATE SET enabled=EXCLUDED.enabled
		WHERE dataset_analysis_bindings.publisher_id=EXCLUDED.publisher_id AND dataset_analysis_bindings.method=EXCLUDED.method
		AND dataset_analysis_bindings.worker_id=EXCLUDED.worker_id AND dataset_analysis_bindings.workspace_key=EXCLUDED.workspace_key`,
		project, dataset, client.ID, binding.Method, binding.WorkerID, binding.WorkspaceKey, binding.Enabled)
	if err == nil && result.RowsAffected() != 1 {
		return ErrConflict
	}
	return err
}

// DatasetArrived binds a published version to the existing trial operation.
// The same publication resolves the original Run and a changed digest conflicts.
func (s *Store) DatasetArrived(ctx context.Context, client *Client, project, dataset string, arrival DatasetVersionArrival) (DatasetAnalysisReceipt, error) {
	var receipt DatasetAnalysisReceipt
	if !validEnrollmentID(dataset) || !arrival.valid() {
		return receipt, ErrDatasetAnalysisInput
	}
	// JSON framing separates dataset/version values without restricting their punctuation.
	key, _ := json.Marshal([2]string{dataset, string(arrival.Version)})
	digest := sha256.Sum256(key)
	op, err := client.TrialOperation(project, "dataset-arrival-"+hex.EncodeToString(digest[:]))
	if err != nil {
		return receipt, err
	}
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return receipt, err
	}
	defer tx.Rollback(ctx)
	var binding DatasetAnalysisBinding
	err = tx.QueryRow(ctx, `SELECT enabled,method,worker_id,workspace_key FROM dataset_analysis_bindings
		WHERE project_id=$1 AND dataset_id=$2 AND publisher_id=$3 FOR SHARE`, project, dataset, client.ID).
		Scan(&binding.Enabled, &binding.Method, &binding.WorkerID, &binding.WorkspaceKey)
	if errors.Is(err, pgx.ErrNoRows) {
		return receipt, ErrNotFound
	}
	if err != nil {
		return receipt, err
	}
	if !binding.Enabled {
		return receipt, ErrDatasetAnalysisDisabled
	}
	if err := checkDatasetPredecessor(ctx, tx, project, dataset, arrival.Supersedes); err != nil {
		return receipt, err
	}
	trial, _, err := ensureTrialRunTx(ctx, tx, op, binding.trial(project, dataset, arrival))
	if err != nil {
		return receipt, err
	}
	if trial.Run == nil {
		// An already-cancelled trial still returns its original receipt, but
		// does not create a publication or evidence for an analysis that never ran.
		return DatasetAnalysisReceipt{Dataset: dataset, Method: binding.Method, DatasetVersionArrival: arrival, TrialReceipt: trial}, nil
	}
	original, err := recordDatasetVersion(ctx, tx, project, dataset, arrival, *trial.Run)
	if err != nil {
		return receipt, err
	}
	arrival.Supersedes = original
	if err := tx.Commit(ctx); err != nil {
		return receipt, err
	}
	return DatasetAnalysisReceipt{Dataset: dataset, Method: binding.Method, DatasetVersionArrival: arrival, TrialReceipt: trial}, nil
}
