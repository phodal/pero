package httpapi

import (
	"context"
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"time"

	"github.com/phodal/pero/server/internal/store"
)

// notebookDatasetRun is a request to cite a completed analysis, not a client-authored source.
type notebookDatasetRun struct {
	Dataset string               `json:"dataset"`
	Version store.DatasetVersion `json:"version"`
	Run     store.RunRef         `json:"run"`
}

func datasetNotebookSource(origin, project, dataset string, pin store.DatasetVersionPin, run store.RunRef) notebookSource {
	query := url.Values{
		"project": {project}, "dataset": {dataset}, "version": {string(pin.Version)}, "sha256": {pin.SHA256},
	}
	location := fmt.Sprintf("%s/api/client/v1/tasks/%s/runs/%s?generation=%d#%s",
		origin, url.PathEscape(run.TaskID), url.PathEscape(run.RunID), run.Generation, query.Encode())
	return notebookSource{"control-plane", "dataset-analysis-run",
		run.RunID + "/" + strconv.FormatInt(run.Generation, 10), pin.SHA256, location}
}

type datasetFindingReview struct {
	ExpectedEntry string `json:"expectedEntry"`
	ID            string `json:"id"`
	Revision      uint64 `json:"revision"`
	RequestID     string `json:"requestId"`
	Decision      string `json:"decision"`
	Reason        string `json:"reason"`
}

type datasetFindingImpactRequest struct {
	Dataset       string                `json:"dataset"`
	Version       store.DatasetVersion  `json:"version"`
	SourceVersion store.DatasetVersion  `json:"sourceVersion,omitempty"`
	Review        *datasetFindingReview `json:"review,omitempty"`
}

func (a *API) datasetFindingImpact(w http.ResponseWriter, r *http.Request) {
	project := r.PathValue("project")
	client := clientIdentity(r)
	if !slices.Contains(client.Projects, project) {
		failure(w, store.ErrNotFound)
		return
	}
	var input datasetFindingImpactRequest
	if !decode(w, r, &input) {
		return
	}
	if !bounded(input.Dataset, 128) || !bounded(string(input.Version), 128) ||
		(input.SourceVersion != "" && !bounded(string(input.SourceVersion), 128)) {
		invalid(w)
		return
	}
	impact, err := a.db.DatasetImpact(r.Context(), client, project, input.Dataset, input.Version, input.SourceVersion)
	if err != nil {
		failure(w, err)
		return
	}
	if a.notebooks == nil {
		respond(w, 404, map[string]string{"error": "No shared Notebook entry is configured for this Project."})
		return
	}
	entry, ok := a.notebooks.entries[project]
	if !ok {
		respond(w, 404, map[string]string{"error": "No shared Notebook entry is configured for this Project."})
		return
	}
	source := datasetNotebookSource(a.notebooks.publicOrigin, project, impact.Dataset, impact.From, impact.AffectedRun)
	pin, _ := json.Marshal(impact.To)
	payload := map[string]any{
		"entryId": entry.id, "source": source, "change": fmt.Sprintf("%x", sha256.Sum256(pin)),
	}
	if input.Review != nil {
		review := input.Review
		if review.ExpectedEntry != entry.id {
			respond(w, 409, map[string]string{"code": "entry_changed", "error": "The bound Notebook entry changed. Review the destination again."})
			return
		}
		payload["review"] = map[string]any{
			"id": review.ID, "revision": review.Revision, "requestId": review.RequestID,
			"decision": review.Decision, "reason": review.Reason, "actor": client.ID,
		}
	}
	data, err := json.Marshal(payload)
	if err != nil {
		failure(w, err)
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 10*time.Second)
	defer cancel()
	status, body, err := entry.owner.Post(ctx, "/internal/research-dataset-impact-findings", "application/json", data)
	writeNotebook(w, status, body, err)
}
