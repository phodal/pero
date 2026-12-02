package httpapi

import (
	"errors"
	"net/http"
	"strings"

	"github.com/phodal/pero/server/internal/researchdispatch"
	"github.com/phodal/pero/server/internal/store"
)

func (a *API) dispatchResearch(w http.ResponseWriter, r *http.Request) {
	for _, header := range []string{"X-Pero-Owner", "X-Pero-Prompt", "X-Worker-Token", "X-Operator-Token"} {
		if r.Header.Get(header) != "" {
			respond(w, 400, map[string]string{"error": researchdispatch.ErrRequest.Error()})
			return
		}
	}
	project := r.PathValue("project")
	if project == "" || strings.Contains(project, "..") || strings.ContainsAny(project, "/\\") {
		respond(w, 400, map[string]string{"error": researchdispatch.ErrRequest.Error()})
		return
	}
	var in struct {
		RequestID    string `json:"requestId"`
		WorkerID     string `json:"workerId"`
		Title        string `json:"title"`
		Prompt       string `json:"prompt"`
		Acceptance   string `json:"acceptance"`
		WorkspaceKey string `json:"workspaceKey"`
		AgentID      string `json:"agentId"`
	}
	if !decode(w, r, &in) {
		return
	}
	if a.db == nil {
		respond(w, 409, map[string]string{"error": researchdispatch.ErrNoMachine.Error()})
		return
	}
	spec := store.Spec{
		Title: in.Title, Prompt: in.Prompt, Acceptance: in.Acceptance,
		ProjectID: project, WorkspaceKey: in.WorkspaceKey, AgentID: in.AgentID,
	}
	if spec.AgentID == store.MetalAgentID {
		spec.Accelerator = &store.AcceleratorNeed{Backend: "metal", MemoryMiB: 4096}
	}
	task, run, err := a.db.DispatchResearch(r.Context(), clientIdentity(r), spec, in.WorkerID, in.RequestID, r.Pattern == "POST /api/client/v1/projects/{project}/conversations")
	if err != nil {
		researchFailure(w, err)
		return
	}
	respond(w, 200, map[string]any{
		"outcome": researchdispatch.OutcomeDispatched, "taskId": task.ID, "runId": run.ID,
		"generation": run.Generation, "status": run.Status, "workerId": in.WorkerID, "project": project,
	})
}

func researchFailure(w http.ResponseWriter, err error) {
	switch {
	case errors.Is(err, researchdispatch.ErrRequest), errors.Is(err, store.ErrTaskInput):
		respond(w, 400, map[string]string{"error": researchdispatch.ErrRequest.Error()})
	case errors.Is(err, store.ErrForbidden):
		respond(w, 403, map[string]string{"error": "wrong project"})
	case errors.Is(err, researchdispatch.ErrNoMachine):
		respond(w, 409, map[string]string{"error": researchdispatch.ErrNoMachine.Error()})
	case errors.Is(err, researchdispatch.ErrUnavailable), errors.Is(err, store.ErrWorkerIneligible):
		respond(w, 409, map[string]string{"error": researchdispatch.ErrUnavailable.Error()})
	case errors.Is(err, researchdispatch.ErrBusy):
		respond(w, 409, map[string]string{"error": researchdispatch.ErrBusy.Error()})
	default:
		failure(w, err)
	}
}
