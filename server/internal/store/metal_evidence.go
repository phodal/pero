package store

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"strings"

	"github.com/jackc/pgx/v5"
)

const MetalAgentID = "pero-metal-matmul-v1"
const MetalPrompt = "Run the fixed Pero Metal matrix reference."
const MetalAcceptance = "Publish the raw result for independent analytic verification."
const MetalResultPrefix = "PERO_METAL_MATMUL_V1 "

type metalResult struct {
	Backend string  `json:"backend"`
	Device  string  `json:"device"`
	MLX     string  `json:"mlx"`
	Size    int     `json:"size"`
	Sum     float64 `json:"sum"`
}

func validMetalResult(raw []byte) bool {
	if len(raw) == 0 || len(raw) > 1024 {
		return false
	}
	var result metalResult
	d := json.NewDecoder(bytes.NewReader(raw))
	d.DisallowUnknownFields()
	return d.Decode(&result) == nil && d.Decode(new(any)) == io.EOF &&
		result.Backend == "metal" && result.Device == "Device(gpu, 0)" &&
		result.MLX == "0.32.1" && result.Size == 1024 && result.Sum == 1024*1024*1024
}

func metalSHA(raw []byte) string { return fmt.Sprintf("sha256:%x", sha256.Sum256(raw)) }

// Called inside completion, with the original Run locked and its lease checked.
// The fixed method is separate from general ACP messages and guest artifacts.
func publishMetalEvidence(ctx context.Context, tx pgx.Tx, run *Run) (bool, error) {
	rows, err := tx.Query(ctx, `SELECT data->'content'->>'text' FROM run_events
 WHERE run_id=$1 AND generation=$2 AND kind='session_update'
 AND data->>'sessionUpdate'='agent_message_chunk' AND data->'content'->>'type'='text'
 AND starts_with(data->'content'->>'text',$3) LIMIT 2`, run.ID, run.Generation, MetalResultPrefix)
	if err != nil {
		return false, err
	}
	values, err := pgx.CollectRows(rows, pgx.RowTo[string])
	if err != nil {
		return false, err
	}
	if len(values) != 1 {
		return false, nil
	}
	raw := []byte(strings.TrimPrefix(values[0], MetalResultPrefix))
	if !validMetalResult(raw) {
		return false, nil
	}
	checker, err := json.Marshal(map[string]any{
		"checker": "pero-metal-matmul-analytic-v1", "status": "pass", "method": MetalAgentID,
		"taskId": run.TaskID, "runId": run.ID, "generation": run.Generation,
		"resultSha256": metalSHA(raw), "expectedSum": 1024 * 1024 * 1024,
		"scope": "numeric check only; device identity is reported by the execution",
	})
	if err != nil {
		return false, err
	}
	_, err = tx.Exec(ctx, `INSERT INTO run_metal_evidence(run_id,generation,result,result_sha256,checker,checker_sha256)
 VALUES($1,$2,$3,$4,$5,$6)`, run.ID, run.Generation, raw, metalSHA(raw), checker, metalSHA(checker))
	return err == nil, err
}

type MetalEvidence struct {
	Generation            int64
	Result, Checker       []byte
	ResultSHA, CheckerSHA string
}

func (s *Store) RunMetalEvidence(ctx context.Context, id string) (*MetalEvidence, error) {
	var e MetalEvidence
	err := s.pool.QueryRow(ctx, `SELECT e.generation,result,result_sha256,checker,checker_sha256
 FROM run_metal_evidence e JOIN runs r ON e.run_id=r.id AND e.generation=r.generation
 WHERE r.id=$1 AND r.status='succeeded'`, id).Scan(&e.Generation, &e.Result, &e.ResultSHA, &e.Checker, &e.CheckerSHA)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	if e.ResultSHA != metalSHA(e.Result) || e.CheckerSHA != metalSHA(e.Checker) {
		return nil, errors.New("stored Metal evidence integrity mismatch")
	}
	return &e, nil
}
