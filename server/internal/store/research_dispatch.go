package store

import (
	"context"
	"encoding/json"
	"errors"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/phodal/pero/server/internal/researchdispatch"
	"github.com/phodal/pero/server/internal/runconversation"
)

// DispatchResearch creates one research task and dispatches it to an enrolled
// machine. The request id is the existing create receipt and the existing
// dispatch receipt. A repeat of that id returns the same Run. A different
// input with that id is a conflict. This method does not enroll a device.
func (s *Store) DispatchResearch(ctx context.Context, client *Client, spec Spec, workerID, requestID string, conversation bool) (*Task, *Run, error) {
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
			if run.TaskID != task.ID || run.Conversation != conversation {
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
	if conversation {
		var authorized bool
		if err = tx.QueryRow(ctx, `SELECT EXISTS(SELECT 1 FROM worker_devices WHERE worker_id=$1 AND owner_id=$2 AND enabled)`, workerID, client.ID).Scan(&authorized); err != nil {
			return nil, nil, err
		}
		if !authorized {
			return nil, nil, ErrForbidden
		}
	}
	if err = researchdispatch.Admit(machine); err != nil {
		return nil, nil, err
	}
	encoded, err := json.Marshal(draft.spec)
	if err != nil {
		return nil, nil, err
	}
	// The project, workspace, and Agent tuple belongs to the placement predicate
	// shared with ordinary dispatch and claim. Reject it before inserting a task.
	if err = checkWorkerPlacement(ctx, tx, workerID, encoded, ordinaryDispatch); err != nil {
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
	if conversation {
		if _, err = tx.Exec(ctx, `UPDATE runs SET conversation=$2 WHERE id=$1`, run.ID, runconversation.State{Owner: client.ID}); err != nil {
			return nil, nil, err
		}
		run.Conversation = true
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
	var lastSeen *time.Time
	err := tx.QueryRow(ctx, `SELECT w.id,COALESCE(d.enabled,false),d.worker_id IS NOT NULL,w.last_seen_at
		FROM workers w LEFT JOIN worker_devices d ON d.worker_id=w.id WHERE w.id=$1 FOR UPDATE OF w`, workerID).Scan(
		&machine.ID, &machine.Enabled, &machine.Enrolled, &lastSeen)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	// A new statement sees commits that landed while this transaction waited for the worker lock.
	if err = tx.QueryRow(ctx, `SELECT EXISTS(SELECT 1 FROM runs WHERE worker_id=$1 AND `+holdsWorkerSlot+`)`, workerID).Scan(&machine.Occupied); err != nil {
		return nil, err
	}
	machine.Online = ObserveWorkerPresence(lastSeen, time.Now().UTC()).State == WorkerOnline
	return &machine, nil
}
