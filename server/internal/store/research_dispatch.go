package store

import (
	"context"
	"encoding/json"
	"errors"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/phodal/pero/server/internal/researchdispatch"
)

// DispatchResearch creates one research task and dispatches it to an enrolled
// machine. The request id is the existing create receipt and the existing
// dispatch receipt. A repeat of that id returns the same Run. A different
// input with that id is a conflict. This method does not enroll a device.
func (s *Store) DispatchResearch(ctx context.Context, client *Client, spec Spec, workerID, requestID string) (*Task, *Run, error) {
	draft, err := spec.ForClient(client)
	if err != nil {
		return nil, nil, err
	}
	createKey, dispatchKey, err := researchdispatch.ReceiptKeys(client.ID, requestID)
	if err != nil {
		return nil, nil, err
	}
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return nil, nil, err
	}
	defer tx.Rollback(ctx)
	if _, err = tx.Exec(ctx, `SELECT pg_advisory_xact_lock(hashtextextended($1,0))`, "pero:receipt:"+createKey); err != nil {
		return nil, nil, err
	}
	taskID, _, err := receipt(ctx, tx, createKey, "create-task", draft.spec)
	if err != nil {
		return nil, nil, err
	}
	if taskID != "" {
		if _, err = tx.Exec(ctx, `SELECT pg_advisory_xact_lock(hashtextextended($1,0))`, "pero:receipt:"+dispatchKey); err != nil {
			return nil, nil, err
		}
		runID, _, err := receipt(ctx, tx, dispatchKey, "dispatch:"+taskID, workerID)
		if err != nil {
			return nil, nil, err
		}
		if runID != "" {
			task, err := taskIn(ctx, tx, taskID)
			if err != nil {
				return nil, nil, err
			}
			run, err := readRun(tx.QueryRow(ctx, `SELECT `+runColumns+` FROM runs WHERE id=$1`, runID))
			if err != nil {
				return nil, nil, err
			}
			if run.TaskID != task.ID {
				return nil, nil, ErrConflict
			}
			if err = tx.Commit(ctx); err != nil {
				return nil, nil, err
			}
			return task, run, nil
		}
	}
	machine, err := loadResearchMachine(ctx, tx, workerID)
	if err != nil {
		return nil, nil, err
	}
	if err = researchdispatch.Admit(researchdispatch.Work{ProjectID: draft.spec.ProjectID, WorkspaceKey: draft.spec.WorkspaceKey, AgentID: draft.spec.AgentID}, machine); err != nil {
		return nil, nil, err
	}
	task, err := createTaskTx(ctx, tx, draft.spec, createKey, &draft.creator, true)
	if err != nil {
		return nil, nil, err
	}
	if task.ClaimedBy == nil || task.ClaimedBy.ID != client.ID {
		return nil, nil, ErrForbidden
	}
	run, err := dispatchTx(ctx, tx, task.ID, workerID, dispatchKey, ordinaryDispatch)
	if err != nil {
		return nil, nil, err
	}
	if err = tx.Commit(ctx); err != nil {
		return nil, nil, err
	}
	return task, run, nil
}

func loadResearchMachine(ctx context.Context, tx pgx.Tx, workerID string) (*researchdispatch.Machine, error) {
	if workerID == "" {
		return nil, nil
	}
	var machine researchdispatch.Machine
	var capabilities []byte
	var lastSeen *time.Time
	err := tx.QueryRow(ctx, `SELECT w.id,w.projects,COALESCE(d.enabled,false),d.worker_id IS NOT NULL,COALESCE(d.capabilities,'[]'::jsonb),
		EXISTS(SELECT 1 FROM runs WHERE worker_id=w.id AND `+holdsWorkerSlot+`),w.last_seen_at
		FROM workers w LEFT JOIN worker_devices d ON d.worker_id=w.id WHERE w.id=$1 FOR UPDATE OF w`, workerID).Scan(
		&machine.ID, &machine.Projects, &machine.Enabled, &machine.Enrolled, &capabilities, &machine.Occupied, &lastSeen)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	if len(capabilities) > 0 {
		if err = json.Unmarshal(capabilities, &machine.Capabilities); err != nil {
			return nil, err
		}
	}
	machine.Online = ObserveWorkerPresence(lastSeen, time.Now().UTC()).State == WorkerOnline
	return &machine, nil
}
