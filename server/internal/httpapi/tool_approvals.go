package httpapi

import (
	"net/http"

	"github.com/phodal/pero/server/internal/toolapproval"
)

func (a *API) pollToolApproval(w http.ResponseWriter, r *http.Request) {
	var in struct {
		executionInput
		toolapproval.Descriptor
	}
	if !decode(w, r, &in) {
		return
	}
	if !validExecution(in.executionInput) {
		invalid(w)
		return
	}
	request, err := toolapproval.New(r.PathValue("request"), in.Generation, in.Descriptor)
	if err != nil {
		failure(w, err)
		return
	}
	state, err := a.db.PollToolApproval(r.Context(), r.PathValue("id"), workerID(r), in.InstanceID, request)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, http.StatusOK, struct {
		RequestID string             `json:"request_id"`
		State     toolapproval.State `json:"state"`
	}{request.RequestID, state})
}

func (a *API) clientToolApprovals(w http.ResponseWriter, r *http.Request) {
	requests, err := a.db.ClientToolApprovals(r.Context(), clientIdentity(r), r.PathValue("id"))
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, http.StatusOK, struct {
		Approvals []toolapproval.Request `json:"approvals"`
	}{requests})
}

func (a *API) decideToolApproval(w http.ResponseWriter, r *http.Request) {
	var in struct {
		Decision toolapproval.State `json:"decision"`
	}
	if !decode(w, r, &in) {
		return
	}
	request, err := a.db.DecideToolApproval(r.Context(), clientIdentity(r), r.PathValue("id"), r.PathValue("request"), in.Decision)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, http.StatusOK, request)
}

func (a *API) pendingToolRuns(w http.ResponseWriter, r *http.Request) {
	runs, err := a.db.PendingToolRuns(r.Context(), clientIdentity(r), r.PathValue("project"))
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, http.StatusOK, struct {
		Runs []toolapproval.PendingRun `json:"runs"`
	}{runs})
}
