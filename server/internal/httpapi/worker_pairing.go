package httpapi

import (
	"net/http"
	"time"

	"github.com/phodal/pero/server/internal/store"
)

func (a *API) issueWorkerPairing(w http.ResponseWriter, r *http.Request) {
	var input struct {
		Projects      []string `json:"projects"`
		OperatorToken string   `json:"operator_token"`
	}
	if !decode(w, r, &input) {
		return
	}
	pairing, code, err := a.db.IssueWorkerPairing(r.Context(), clientIdentity(r), input.Projects, time.Now().UTC(), input.OperatorToken)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, http.StatusOK, map[string]any{
		"pairing": map[string]any{
			"id":         pairing.ID,
			"projects":   pairing.Projects,
			"expires_at": pairing.ExpiresAt,
			"status":     "issued",
		},
		"code": code,
	})
}

func (a *API) confirmWorkerPairing(w http.ResponseWriter, r *http.Request) {
	if r.Header.Get("Authorization") != "" {
		failure(w, store.ErrForbidden)
		return
	}
	var input struct {
		Code          string `json:"code"`
		Confirmed     bool   `json:"confirmed"`
		OperatorToken string `json:"operator_token"`
		store.WorkerEnrollmentRequest
	}
	if !decode(w, r, &input) {
		return
	}
	worker, token, err := a.db.ConfirmWorkerPairing(r.Context(), store.PairingAdmission{
		Code: input.Code, Confirmed: input.Confirmed, Now: time.Now().UTC(), OperatorToken: input.OperatorToken, Request: input.WorkerEnrollmentRequest,
	})
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, http.StatusOK, map[string]any{"worker": workerIdentityOf(worker), "token": token})
}
