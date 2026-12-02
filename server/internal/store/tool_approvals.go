package store

import (
	"context"
	"errors"

	"github.com/jackc/pgx/v5"
	"github.com/phodal/pero/server/internal/toolapproval"
)

// A decision belongs to this paired Worker owner while the Run and project grant are live.
const liveApprovalOwner = `SELECT r.id, r.task_id, r.generation, r.spec->>'title' AS title, c.id AS owner_id
	FROM runs r JOIN workers w ON w.id=r.worker_id
	JOIN worker_devices d ON d.worker_id=w.id JOIN clients c ON c.id=d.owner_id
	WHERE r.status='running' AND r.lease_expires_at>clock_timestamp()
	AND d.enabled AND NOT w.runtime_only AND r.spec->>'project_id'=ANY(w.projects)
	AND r.spec->>'project_id'=ANY(c.projects)`

func (s *Store) PollToolApproval(ctx context.Context, runID, worker, instance string, request toolapproval.Request) (toolapproval.State, error) {
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return "", err
	}
	defer tx.Rollback(ctx)
	run, err := guard(ctx, tx, runID, worker, instance, request.Generation)
	if err != nil {
		return "", err
	}
	if run.Spec.WorkspaceKey != request.Workspace {
		return "", ErrForbidden
	}
	var eligible bool
	if err = tx.QueryRow(ctx, `SELECT EXISTS (`+liveApprovalOwner+` AND r.id=$1)`, runID).Scan(&eligible); err != nil {
		return "", err
	}
	if !eligible {
		return "", ErrForbidden
	}
	_, err = tx.Exec(ctx, `INSERT INTO run_tool_approvals(run_id,generation,request_id,descriptor)
		VALUES($1,$2,$3,$4) ON CONFLICT DO NOTHING`, runID, request.Generation, request.RequestID, request.Descriptor)
	if err != nil {
		return "", err
	}
	var saved toolapproval.Descriptor
	var state toolapproval.State
	err = tx.QueryRow(ctx, `SELECT descriptor,state FROM run_tool_approvals WHERE run_id=$1 AND generation=$2 AND request_id=$3`, runID, request.Generation, request.RequestID).Scan(&saved, &state)
	if err != nil {
		return "", err
	}
	if saved != request.Descriptor {
		return "", ErrConflict
	}
	return state, tx.Commit(ctx)
}

func (s *Store) ClientToolApprovals(ctx context.Context, client *Client, runID string) ([]toolapproval.Request, error) {
	rows, err := s.pool.Query(ctx, `WITH live AS (`+liveApprovalOwner+` AND r.id=$1)
		SELECT a.request_id,a.generation,a.descriptor,a.state FROM live
		JOIN run_tool_approvals a ON a.run_id=live.id AND a.generation=live.generation
		WHERE live.owner_id=$2 ORDER BY a.request_id`, runID, client.ID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	result := []toolapproval.Request{}
	for rows.Next() {
		var request toolapproval.Request
		if err := rows.Scan(&request.RequestID, &request.Generation, &request.Descriptor, &request.State); err != nil {
			return nil, err
		}
		result = append(result, request)
	}
	return result, rows.Err()
}

func (s *Store) DecideToolApproval(ctx context.Context, client *Client, runID, id string, decision toolapproval.State) (toolapproval.Request, error) {
	var request toolapproval.Request
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return request, err
	}
	defer tx.Rollback(ctx)
	// Lock the live Run before reading its request, the same order used by its Worker.
	var generation int64
	err = tx.QueryRow(ctx, `SELECT live.generation FROM (`+liveApprovalOwner+` AND r.id=$1 AND c.id=$2 FOR UPDATE OF r) live`, runID, client.ID).Scan(&generation)
	if errors.Is(err, pgx.ErrNoRows) {
		return request, ErrNotFound
	}
	if err != nil {
		return request, err
	}
	err = tx.QueryRow(ctx, `SELECT request_id,generation,descriptor,state FROM run_tool_approvals
		WHERE run_id=$1 AND generation=$2 AND request_id=$3`, runID, generation, id).Scan(&request.RequestID, &request.Generation, &request.Descriptor, &request.State)
	if errors.Is(err, pgx.ErrNoRows) {
		return request, ErrNotFound
	}
	if err != nil {
		return request, err
	}
	next, err := request.Decide(decision)
	if err != nil {
		return request, err
	}
	if request.State != next.State {
		_, err = tx.Exec(ctx, `UPDATE run_tool_approvals SET state=$4 WHERE run_id=$1 AND generation=$2 AND request_id=$3`, runID, generation, id, next.State)
		if err != nil {
			return request, err
		}
	}
	return next, tx.Commit(ctx)
}

// PendingToolRuns names live Runs waiting for this owner within the selected project.
func (s *Store) PendingToolRuns(ctx context.Context, client *Client, project string) ([]toolapproval.PendingRun, error) {
	rows, err := s.pool.Query(ctx, `WITH live AS (`+liveApprovalOwner+` AND r.spec->>'project_id'=$1 AND c.id=$2)
		SELECT l.id,l.task_id,l.title,l.generation,array_agg(a.request_id ORDER BY a.request_id)
		FROM live l JOIN run_tool_approvals a ON a.run_id=l.id AND a.generation=l.generation
		WHERE a.state='pending' GROUP BY l.id,l.task_id,l.title,l.generation ORDER BY l.title,l.id`, project, client.ID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	runs := []toolapproval.PendingRun{}
	for rows.Next() {
		var run toolapproval.PendingRun
		if err = rows.Scan(&run.RunID, &run.TaskID, &run.Title, &run.Generation, &run.Requests); err != nil {
			return nil, err
		}
		runs = append(runs, run)
	}
	return runs, rows.Err()
}
