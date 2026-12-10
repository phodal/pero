package httpapi

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"os"
	"path"
	"regexp"
	"slices"
	"strings"
	"time"

	"github.com/phodal/pero/server/internal/appowner"
	"github.com/phodal/pero/server/internal/artifacts"
)

type sharedNotebookEntry struct {
	owner appowner.Owner
	id    string
}

// Each configured Project addresses one existing Notebook entry. The App owns its history.
type SharedNotebooks struct {
	entries      map[string]sharedNotebookEntry
	publicOrigin string
}

var notebookEntryID = regexp.MustCompile("^[a-f0-9]{32}$")

func LoadSharedNotebooks(file, publicOrigin string) (*SharedNotebooks, error) {
	raw, err := os.ReadFile(file)
	if err != nil {
		return nil, err
	}
	var config map[string]struct {
		appowner.Binding
		EntryID string `json:"entry_id"`
	}
	if err := json.Unmarshal(raw, &config); err != nil {
		return nil, err
	}
	books := &SharedNotebooks{entries: map[string]sharedNotebookEntry{}, publicOrigin: publicOrigin}
	seen := map[string]bool{}
	for project, entry := range config {
		if strings.TrimSpace(project) == "" || !notebookEntryID.MatchString(entry.EntryID) {
			return nil, errors.New("invalid shared Notebook entry binding")
		}
		owner, err := appowner.Open(entry.Binding)
		if err != nil {
			return nil, err
		}
		key := owner.Origin() + "/" + entry.EntryID
		if seen[key] {
			return nil, errors.New("shared Notebook entry belongs to more than one project")
		}
		seen[key] = true
		books.entries[project] = sharedNotebookEntry{owner, entry.EntryID}
	}
	return books, nil
}

type notebookFilePin struct {
	RunID      string `json:"runId"`
	Generation int64  `json:"generation"`
	ArtifactID string `json:"artifactId"`
	FileID     string `json:"fileId"`
	Bytes      int64  `json:"bytes"`
	SHA256     string `json:"sha256"`
	Manifest   string `json:"manifest"`
}

type notebookSource struct {
	App     string `json:"app"`
	Kind    string `json:"kind"`
	ID      string `json:"id"`
	Version string `json:"version"`
	Locator string `json:"locator"`
}

// Match the entire published file identity. The incoming client supplies no owner address or source URL.
func (p notebookFilePin) source(project, origin string, published []artifactView) (notebookSource, string, bool) {
	for _, export := range published {
		if export.ID != p.ArtifactID || export.RunID != p.RunID || export.Generation != p.Generation || export.Phase != artifacts.Committed || strings.TrimPrefix(export.ManifestDigest, "sha256:") != p.Manifest {
			continue
		}
		for _, file := range export.Files {
			if file.ID != p.FileID || file.Bytes != p.Bytes || strings.TrimPrefix(file.SHA256, "sha256:") != p.SHA256 {
				continue
			}
			// URLSearchParams uses form encoding and leaves only "*" unescaped among these two characters.
			projectFragment := strings.NewReplacer("~", "%7E", "%2A", "*").Replace(url.QueryEscape(project))
			locator := fmt.Sprintf("%s/api/client/v1/runs/%s/artifacts/%s/files/%s#project=%s&generation=%d&bytes=%d&sha256=%s",
				origin, url.PathEscape(p.RunID), url.PathEscape(p.ArtifactID), url.PathEscape(p.FileID), projectFragment, p.Generation, p.Bytes, p.SHA256)
			if p.Manifest != "" {
				locator += "&manifest=" + p.Manifest
			}
			label := []rune(path.Base(file.Path))
			if len(label) > 200 {
				label = label[:200]
			}
			return notebookSource{"control-plane", "run-artifact-file", p.RunID + "/" + p.ArtifactID + "/" + p.FileID, p.SHA256, locator}, string(label), true
		}
	}
	return notebookSource{}, "", false
}

func (a *API) sharedNotebook(w http.ResponseWriter, r *http.Request) {
	project := r.PathValue("project")
	client := clientIdentity(r)
	if !slices.Contains(client.Projects, project) {
		respond(w, 403, map[string]string{"error": "The current client cannot access this Project."})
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
	payload := map[string]any{"entryId": entry.id}
	if r.Method == http.MethodPost {
		var input struct {
			ExpectedEntry string              `json:"expectedEntry"`
			BaseRevision  int                 `json:"baseRevision"`
			RequestID     string              `json:"requestId"`
			Claim         string              `json:"claim"`
			Limitations   string              `json:"limitations"`
			File          *notebookFilePin    `json:"file,omitempty"`
			DatasetRun    *notebookDatasetRun `json:"datasetRun,omitempty"`
		}
		if !decode(w, r, &input) {
			return
		}
		if input.ExpectedEntry != entry.id {
			respond(w, 409, map[string]string{"code": "entry_changed", "error": "The bound Notebook entry changed. Review the destination again."})
			return
		}
		if (input.File == nil) == (input.DatasetRun == nil) {
			invalid(w)
			return
		}
		var ref notebookSource
		var label string
		if input.DatasetRun != nil {
			run := input.DatasetRun
			pin, err := a.db.DatasetFindingSource(r.Context(), client, project, run.Dataset, run.Version, run.Run)
			if err != nil {
				failure(w, err)
				return
			}
			ref = datasetNotebookSource(a.notebooks.publicOrigin, project, run.Dataset, pin, run.Run)
			label = "Dataset analysis"
		} else {
			if _, err := a.db.ClientProjectRun(r.Context(), client, project, input.File.RunID); err != nil {
				failure(w, err)
				return
			}
			views, err := a.publishedArtifacts(r, true, input.File.RunID)
			if err != nil {
				failure(w, err)
				return
			}
			var ok bool
			ref, label, ok = input.File.source(project, a.notebooks.publicOrigin, views)
			if !ok {
				respond(w, 409, map[string]string{"code": "artifact_changed", "error": "The published artifact no longer matches this reference."})
				return
			}
		}
		payload = map[string]any{"entryId": entry.id, "baseRevision": input.BaseRevision, "requestId": input.RequestID, "actor": client.ID, "claim": input.Claim, "limitations": input.Limitations, "label": label, "source": ref}
	}
	ctx, cancel := context.WithTimeout(r.Context(), 10*time.Second)
	defer cancel()
	status, body, err := entry.call(ctx, payload)
	writeNotebook(w, status, body, err)
}

func (entry sharedNotebookEntry) call(ctx context.Context, payload any) (int, []byte, error) {
	data, err := json.Marshal(payload)
	if err != nil {
		return 0, nil, err
	}
	return entry.owner.Post(ctx, "/internal/research-notebook-finding", "application/json", data)
}

func writeNotebook(w http.ResponseWriter, status int, body []byte, err error) {
	if err != nil || (status != 200 && status != 400 && status != 404 && status != 409 && status != 422) {
		respond(w, 503, map[string]string{"error": "The configured Notebook owner is unavailable."})
		return
	}
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_, _ = w.Write(body)
}
