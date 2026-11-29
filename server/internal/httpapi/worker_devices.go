package httpapi

import (
	"net/http"

	"github.com/phodal/pero/server/internal/store"
)

// Released Electron clients validate Worker objects against a closed v1 schema.
type workerIdentity struct {
	ID       string   `json:"id"`
	Name     string   `json:"name"`
	Projects []string `json:"projects"`
	Labels   []string `json:"labels"`
}

func workerIdentityOf(worker store.Worker) workerIdentity {
	return workerIdentity{ID: worker.ID, Name: worker.Name, Projects: worker.Projects, Labels: worker.Labels}
}

func respondWorkers(w http.ResponseWriter, r *http.Request, workers []store.Worker) {
	query := r.URL.Query()
	if query.Get("view") == "observed" {
		// The previous observed response is also consumed by closed-schema clients.
		if query.Get("include") != "mcp_tools" {
			for i := range workers {
				workers[i].MCPInventory = nil
			}
		}
		respond(w, http.StatusOK, map[string][]store.Worker{"workers": workers})
		return
	}
	identities := make([]workerIdentity, 0, len(workers))
	for _, worker := range workers {
		identities = append(identities, workerIdentityOf(worker))
	}
	respond(w, http.StatusOK, map[string][]workerIdentity{"workers": identities})
}

func (a *API) enrollWorker(w http.ResponseWriter, r *http.Request) {
	var request store.WorkerEnrollmentRequest
	if !decode(w, r, &request) {
		return
	}
	client := &store.Client{ID: "operator", Role: "operator"}
	if r.URL.Path == "/api/client/v1/workers" {
		client = clientIdentity(r)
	}
	enrollment, err := request.Authorize(client)
	if err != nil {
		failure(w, err)
		return
	}
	worker, token, err := a.db.EnrollWorker(r.Context(), enrollment)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, map[string]any{"worker": workerIdentityOf(worker), "token": token})
}

func (a *API) disableOwnedWorker(w http.ResponseWriter, r *http.Request) {
	var input struct{}
	if !decode(w, r, &input) {
		return
	}
	owner := "operator"
	if client, ok := r.Context().Value(clientContextKey{}).(*store.Client); ok {
		owner = client.ID
	}
	if err := a.db.DisableOwnedWorker(r.Context(), owner, r.PathValue("id")); err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, map[string]bool{"disabled": true})
}
