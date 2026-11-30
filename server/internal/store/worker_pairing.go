package store

import (
	"context"
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"errors"
	"slices"
	"time"

	"github.com/jackc/pgx/v5"
)

// PairingLifetime is the short authorization a browser can hand to a machine.
// The machine confirms enrollment before this deadline; the code is not a Worker credential.
const PairingLifetime = 10 * time.Minute

// WorkerPairing authorizes one existing Client to enroll a device through the
// Desktop enrollment path. It does not create a second device identity.
type WorkerPairing struct {
	ID          string
	OwnerID     string
	Projects    []string
	ExpiresAt   time.Time
	Confirmed   bool
	Fingerprint []byte
}

// PairingAdmission is the machine's confirmation of a browser-issued pairing.
// An operator token is never a substitute for that confirmation.
type PairingAdmission struct {
	Code          string
	Confirmed     bool
	Now           time.Time
	OperatorToken string
	Request       WorkerEnrollmentRequest
}

func NewWorkerPairing(client *Client, projects []string, now time.Time, operatorToken string) (WorkerPairing, error) {
	if operatorToken != "" || client == nil || client.Role == "operator" || client.ID == "" {
		return WorkerPairing{}, ErrForbidden
	}
	if len(projects) == 0 || len(projects) > 64 {
		return WorkerPairing{}, ErrEnrollmentInput
	}
	canonical := make([]string, 0, len(projects))
	for _, project := range projects {
		if !validEnrollmentID(project) {
			return WorkerPairing{}, ErrEnrollmentInput
		}
		if !slices.Contains(client.Projects, project) {
			return WorkerPairing{}, ErrForbidden
		}
		if !slices.Contains(canonical, project) {
			canonical = append(canonical, project)
		}
	}
	slices.Sort(canonical)
	return WorkerPairing{OwnerID: client.ID, Projects: canonical, ExpiresAt: now.Add(PairingLifetime)}, nil
}

// Admit turns a confirmed, unexpired pairing into the existing device enrollment.
// Unconfirmed, expired, cross-project, and operator-token requests are refused.
func (p WorkerPairing) Admit(owner *Client, admission PairingAdmission) (DeviceEnrollment, error) {
	if admission.OperatorToken != "" || owner == nil || owner.Role == "operator" || owner.ID == "" || owner.ID != p.OwnerID || p.ID == "" || !admission.Confirmed {
		return DeviceEnrollment{}, ErrForbidden
	}
	if p.ExpiresAt.IsZero() || !admission.Now.Before(p.ExpiresAt) {
		return DeviceEnrollment{}, ErrForbidden
	}
	for _, project := range admission.Request.Projects {
		if !slices.Contains(p.Projects, project) {
			return DeviceEnrollment{}, ErrForbidden
		}
	}
	granted := make([]string, 0, len(p.Projects))
	for _, project := range p.Projects {
		if slices.Contains(owner.Projects, project) {
			granted = append(granted, project)
		}
	}
	enrollment, err := admission.Request.Authorize(&Client{ID: owner.ID, Name: owner.Name, Role: "client", Projects: granted})
	if err != nil {
		return DeviceEnrollment{}, err
	}
	fingerprint := enrollment.fingerprint()
	if p.Confirmed && subtle.ConstantTimeCompare(p.Fingerprint, fingerprint[:]) != 1 {
		return DeviceEnrollment{}, ErrConflict
	}
	return enrollment, nil
}

func (s *Store) IssueWorkerPairing(ctx context.Context, client *Client, projects []string, now time.Time, operatorToken string) (WorkerPairing, string, error) {
	pairing, err := NewWorkerPairing(client, projects, now, operatorToken)
	if err != nil {
		return WorkerPairing{}, "", err
	}
	var secret [32]byte
	if _, err = rand.Read(secret[:]); err != nil {
		return WorkerPairing{}, "", err
	}
	code := hex.EncodeToString(secret[:])
	digest := sha256.Sum256([]byte(code))
	pairing.ID = newID("pair")
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return WorkerPairing{}, "", err
	}
	defer tx.Rollback(ctx)
	if _, err = tx.Exec(ctx, `DELETE FROM worker_pairings WHERE expires_at <= $1`, now); err != nil {
		return WorkerPairing{}, "", err
	}
	if _, err = tx.Exec(ctx, `INSERT INTO worker_pairings(id,digest,owner_id,projects,expires_at) VALUES($1,$2,$3,$4,$5)`, pairing.ID, digest[:], pairing.OwnerID, pairing.Projects, pairing.ExpiresAt); err != nil {
		return WorkerPairing{}, "", err
	}
	if err = tx.Commit(ctx); err != nil {
		return WorkerPairing{}, "", err
	}
	return pairing, code, nil
}

func (s *Store) ConfirmWorkerPairing(ctx context.Context, admission PairingAdmission) (Worker, string, error) {
	if admission.OperatorToken != "" || len(admission.Code) != 64 {
		return Worker{}, "", ErrForbidden
	}
	digest := sha256.Sum256([]byte(admission.Code))
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return Worker{}, "", err
	}
	defer tx.Rollback(ctx)
	if _, err = tx.Exec(ctx, `DELETE FROM worker_pairings WHERE expires_at <= $1`, admission.Now); err != nil {
		return Worker{}, "", err
	}
	var pairing WorkerPairing
	err = tx.QueryRow(ctx, `SELECT id,owner_id,projects,expires_at,confirmed,fingerprint FROM worker_pairings WHERE digest=$1 FOR UPDATE`, digest[:]).Scan(&pairing.ID, &pairing.OwnerID, &pairing.Projects, &pairing.ExpiresAt, &pairing.Confirmed, &pairing.Fingerprint)
	if errors.Is(err, pgx.ErrNoRows) {
		return Worker{}, "", ErrForbidden
	}
	if err != nil {
		return Worker{}, "", err
	}
	var owner Client
	err = tx.QueryRow(ctx, `SELECT id,name,projects FROM clients WHERE id=$1`, pairing.OwnerID).Scan(&owner.ID, &owner.Name, &owner.Projects)
	if errors.Is(err, pgx.ErrNoRows) {
		return Worker{}, "", ErrForbidden
	}
	if err != nil {
		return Worker{}, "", err
	}
	owner.Role = "client"
	enrollment, err := pairing.Admit(&owner, admission)
	if err != nil {
		return Worker{}, "", err
	}
	worker, token, err := enrollWorkerTx(ctx, tx, enrollment)
	if err != nil {
		return Worker{}, "", err
	}
	if !pairing.Confirmed {
		fingerprint := enrollment.fingerprint()
		if _, err = tx.Exec(ctx, `UPDATE worker_pairings SET confirmed=true, fingerprint=$2 WHERE id=$1`, pairing.ID, fingerprint[:]); err != nil {
			return Worker{}, "", err
		}
	}
	if err = tx.Commit(ctx); err != nil {
		return Worker{}, "", err
	}
	return worker, token, nil
}
