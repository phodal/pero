package httpapi

import (
	"context"
	"encoding/json"
	"errors"
	"net/http"
	"os"
	"time"

	"github.com/phodal/pero/server/internal/appowner"
	"github.com/phodal/pero/server/internal/paperdomain"
	"github.com/phodal/pero/server/internal/resourceref"
)

type SharedPaperOwners map[string]appowner.Owner

// LoadSharedPaperOwners binds explicitly shared projects to distinct Paper
// Agent backends. Each backend owns its project's persistent PERO_APP_DATA.
func LoadSharedPaperOwners(path string) (SharedPaperOwners, error) {
	raw, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	var config map[string]appowner.Binding
	if err = json.Unmarshal(raw, &config); err != nil {
		return nil, err
	}
	owners := SharedPaperOwners{}
	seen := map[string]bool{}
	for project, cfg := range config {
		owner, err := appowner.Open(cfg)
		if err != nil {
			return nil, err
		}
		if project == "" || seen[owner.Origin()] {
			return nil, errors.New("each shared Paper Agent must have a unique project binding")
		}
		owners[project] = owner
		seen[owner.Origin()] = true
	}
	return owners, nil
}

type highlightRequest struct {
	Project  string `json:"project,omitempty"`
	Action   string `json:"action"`
	Page     int    `json:"page"`
	Start    *int   `json:"start,omitempty"`
	End      *int   `json:"end,omitempty"`
	Note     string `json:"note,omitempty"`
	Revision string `json:"revision,omitempty"`
}

func (a *API) sharedHighlights(w http.ResponseWriter, r *http.Request) {
	project := r.PathValue("project")
	resource := resourceref.Qualified{OwnerHost: paperdomain.Host, LocalProject: project, SharedProject: project, App: paperdomain.App,
		AppInstance: paperdomain.App + "@" + paperdomain.Host, AppVersion: paperdomain.AppVersion, Kind: "paper", Class: resourceref.ClassImmutable,
		ID: r.PathValue("paper"), Revision: r.PathValue("revision")}
	evidence, err := a.authorizedPaper(r, project, resource)
	if err != nil {
		writeResourceError(w, err)
		return
	}
	paper, ok := a.paper.(*PersistedPaper)
	if !ok || paper.SharedOwners[project].Origin() == "" {
		writeResourceError(w, resourceref.ErrOwnerUnavailable)
		return
	}
	var input highlightRequest
	if !decode(w, r, &input) {
		return
	}
	if (input.Action != "read" && input.Action != "create") || input.Revision != "" || input.Project != "" {
		invalid(w)
		return
	}
	input.Revision = evidence.Revision
	input.Project = project
	payload, err := json.Marshal(input)
	if err != nil {
		failure(w, err)
		return
	}
	owner := paper.SharedOwners[project]
	ctx, cancel := context.WithTimeout(r.Context(), 12*time.Second)
	defer cancel()

	status, body, err := owner.Post(ctx, "/internal/research-shared-highlights", "application/json", payload)
	var missing struct {
		Code string `json:"code"`
	}
	if err == nil && status == http.StatusNotFound && json.Unmarshal(body, &missing) == nil && missing.Code == "shared_pdf_missing" {
		status, body, err = owner.Post(ctx, "/api/pdf/import?filename=shared-paper.pdf", "application/pdf", evidence.Body)
		if err == nil && status == http.StatusCreated {
			status, body, err = owner.Post(ctx, "/internal/research-shared-highlights", "application/json", payload)
		}
	}
	if err != nil || (status != 200 && status != 400 && status != 409 && status != 413 && status != 422) {
		writeResourceError(w, resourceref.ErrOwnerUnavailable)
		return
	}
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_, _ = w.Write(body)
}
