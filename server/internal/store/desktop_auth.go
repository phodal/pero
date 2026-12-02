package store

import (
	"context"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/base64"
	"errors"
	"regexp"
	"strings"
	"time"

	"github.com/jackc/pgx/v5"
)

// DesktopGrant binds a short-lived code to the Desktop that initiated sign-in.
// Browser URLs carry the code, never the resulting bearer credential.
type DesktopGrant struct {
	UserID    int64
	Challenge string
	ExpiresAt time.Time
}

var desktopProof = regexp.MustCompile(`^[A-Za-z0-9_-]{43}$`)

func ValidDesktopProof(value string) bool { return desktopProof.MatchString(value) }
func (g DesktopGrant) Redeem(verifier string, now time.Time) error {
	if !now.Before(g.ExpiresAt) || !ValidDesktopProof(verifier) {
		return ErrForbidden
	}
	digest := sha256.Sum256([]byte(verifier))
	actual := base64.RawURLEncoding.EncodeToString(digest[:])
	if subtle.ConstantTimeCompare([]byte(g.Challenge), []byte(actual)) != 1 {
		return ErrForbidden
	}
	return nil
}
func (s *Store) CreateDesktopGrant(ctx context.Context, code string, grant DesktopGrant) error {
	hash := sha256.Sum256([]byte(code))
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	if _, err = tx.Exec(ctx, `DELETE FROM desktop_grants WHERE expires_at < now()`); err != nil {
		return err
	}
	if _, err = tx.Exec(ctx, `INSERT INTO desktop_grants(digest,user_id,challenge,expires_at) VALUES($1,$2,$3,$4)`, hash[:], grant.UserID, grant.Challenge, grant.ExpiresAt); err != nil {
		return err
	}
	return tx.Commit(ctx)
}

// ExchangeDeviceGrant consumes once and issues a per-device credential for the
// existing GitHub client. Its project scope remains owned by the operator.
func (s *Store) ExchangeDeviceGrant(ctx context.Context, code, verifier string, now time.Time, class DeviceClass) (string, error) {
	hash := sha256.Sum256([]byte(code))
	tx, err := s.pool.Begin(ctx)
	if err != nil {
		return "", err
	}
	defer tx.Rollback(ctx)
	var grant DesktopGrant
	err = tx.QueryRow(ctx, `SELECT user_id,challenge,expires_at FROM desktop_grants WHERE digest=$1 FOR UPDATE`, hash[:]).Scan(&grant.UserID, &grant.Challenge, &grant.ExpiresAt)
	if errors.Is(err, pgx.ErrNoRows) {
		return "", ErrForbidden
	}
	if err != nil {
		return "", err
	}
	if err = grant.Redeem(verifier, now); err != nil {
		return "", err
	}
	id := newID(string(class))
	token := id + "." + newID("secret")
	digest := sha256.Sum256([]byte(token))
	if _, err = tx.Exec(ctx, `INSERT INTO desktop_credentials(id,client_id,token_hash) SELECT $1,client_id,$2 FROM community_users WHERE id=$3`, id, digest[:], grant.UserID); err != nil {
		return "", err
	}
	if _, err = tx.Exec(ctx, `DELETE FROM desktop_grants WHERE digest=$1`, hash[:]); err != nil {
		return "", err
	}
	if err = tx.Commit(ctx); err != nil {
		return "", err
	}
	return token, nil
}

// DeviceCredential identifies an issued device without revealing its bearer secret.
type DeviceCredential struct {
	ID        string
	CreatedAt time.Time
}

type DeviceClass string

const (
	DesktopDevice DeviceClass = "desktop"
	MobileDevice  DeviceClass = "desktop_mobile"
)

func (d DeviceCredential) Mobile() bool {
	return strings.HasPrefix(d.ID, string(MobileDevice)+"_")
}

func (s *Store) DeviceCredentials(ctx context.Context, user int64) ([]DeviceCredential, error) {
	rows, err := s.pool.Query(ctx, `SELECT d.id,d.created_at FROM desktop_credentials d
		JOIN community_users u ON u.client_id=d.client_id WHERE u.id=$1 ORDER BY d.created_at DESC,d.id`, user)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	return pgx.CollectRows(rows, pgx.RowToStructByPos[DeviceCredential])
}

func (s *Store) RevokeDeviceCredential(ctx context.Context, user int64, id string) error {
	result, err := s.pool.Exec(ctx, `DELETE FROM desktop_credentials d USING community_users u
		WHERE u.id=$1 AND u.client_id=d.client_id AND d.id=$2`, user, id)
	if err != nil {
		return err
	}
	if result.RowsAffected() == 0 {
		return ErrNotFound
	}
	return nil
}
