package store

import (
	"context"
	"errors"
	"github.com/jackc/pgx/v5"
	"github.com/phodal/pero/server/internal/runconversation"
)

// Ended Runs retain the owner's receipts. The Write and Worker paths additionally
// require a live lease and the existing owner/project grant.
const clientConversation = `SELECT r.conversation,r.status,EXISTS (` + liveApprovalOwner + ` AND r.id=$1 AND c.id=$2)
 FROM runs r JOIN clients c ON c.id=$2 JOIN worker_devices d ON d.worker_id=COALESCE(r.worker_id,r.target_worker_id)
 WHERE r.id=$1 AND d.owner_id=c.id AND d.enabled AND r.conversation->>'owner'=c.id AND r.spec->>'project_id'=ANY(c.projects)`

func (s *Store) RunConversation(ctx context.Context, client *Client, runID string) (runconversation.View, error) {
	var convo runconversation.State
	var status string
	var live bool
	err := s.pool.QueryRow(ctx, clientConversation, runID, client.ID).Scan(&convo, &status, &live)
	if errors.Is(err, pgx.ErrNoRows) {
		return runconversation.View{}, ErrNotFound
	}
	if err != nil {
		return runconversation.View{}, err
	}
	return convo.View(live, status == "succeeded"), nil
}
func (s *Store) SubmitConversation(ctx context.Context, client *Client, runID, session string, turn int, action runconversation.Action) (runconversation.Message, error) {
	var empty runconversation.Message
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return empty, err
	}
	defer tx.Rollback(ctx)
	var convo runconversation.State
	var status string
	var live bool
	err = tx.QueryRow(ctx, clientConversation+` FOR UPDATE OF r`, runID, client.ID).Scan(&convo, &status, &live)
	if errors.Is(err, pgx.ErrNoRows) {
		return empty, ErrNotFound
	}
	if err != nil {
		return empty, err
	}
	count := len(convo.Messages)
	message, err := convo.Submit(session, turn, action)
	if err != nil {
		return empty, err
	}
	if len(convo.Messages) != count {
		if !live {
			return empty, ErrConflict
		}
		if _, err = tx.Exec(ctx, `UPDATE runs SET conversation=$2 WHERE id=$1`, runID, convo); err != nil {
			return empty, err
		}
	}
	return message, tx.Commit(ctx)
}
func (s *Store) PollConversation(ctx context.Context, runID, worker, instance string, generation int64, review runconversation.Review) (*runconversation.Action, error) {
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return nil, err
	}
	defer tx.Rollback(ctx)
	if _, err = guard(ctx, tx, runID, worker, instance, generation); err != nil {
		return nil, err
	}
	var convo runconversation.State
	err = tx.QueryRow(ctx, `SELECT r.conversation FROM runs r JOIN (`+liveApprovalOwner+` AND r.id=$1) owner ON owner.id=r.id AND owner.owner_id=r.conversation->>'owner'`, runID).Scan(&convo)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, ErrForbidden
	}
	if err != nil {
		return nil, err
	}
	before := convo.Turn
	action, err := convo.Poll(review)
	if err != nil {
		return nil, err
	}
	if before != convo.Turn || action != nil {
		if _, err = tx.Exec(ctx, `UPDATE runs SET conversation=$2 WHERE id=$1`, runID, convo); err != nil {
			return nil, err
		}
	}
	return action, tx.Commit(ctx)
}

func (s *Store) ProjectConversations(ctx context.Context, client *Client, project string) ([]runconversation.Summary, error) {
	rows, err := s.pool.Query(ctx, `SELECT r.id,r.task_id,r.spec->>'title',r.status FROM runs r
 JOIN tasks t ON t.id=r.task_id AND t.current_run_id=r.id
 JOIN worker_devices d ON d.worker_id=COALESCE(r.worker_id,r.target_worker_id) AND d.enabled
 JOIN clients c ON d.owner_id=c.id AND c.id=$2
 WHERE r.conversation->>'owner'=c.id AND r.spec->>'project_id'=$1 AND $1=ANY(c.projects)
 ORDER BY (r.status IN ('queued','running','cancel_requested')) DESC, r.created_at DESC,r.id DESC LIMIT 50`, project, client.ID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	result := []runconversation.Summary{}
	for rows.Next() {
		var r runconversation.Summary
		if err = rows.Scan(&r.RunID, &r.TaskID, &r.Title, &r.Status); err != nil {
			return nil, err
		}
		result = append(result, r)
	}
	return result, rows.Err()
}
