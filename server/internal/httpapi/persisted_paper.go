package httpapi

import (
	"context"
	"errors"
	"log"
	"net/http"
	"strings"

	"github.com/phodal/pero/server/internal/paperdomain"
	"github.com/phodal/pero/server/internal/resourceref"
	"github.com/phodal/pero/server/internal/store"
)

// PersistedPaper is the production Paper owner. A nil database fails closed.
type PersistedPaper struct {
	DB           *store.Store
	SharedOwners SharedPaperOwners
}

func (p *PersistedPaper) Paper(ctx context.Context, owner, project, id string) (PaperRecord, bool) {
	if p == nil || p.DB == nil {
		return PaperRecord{}, false
	}
	record, err := p.DB.PaperIdentity(ctx, owner, project, id)
	if err != nil {
		if !errors.Is(err, store.ErrNotFound) {
			log.Printf("paper read: %v", err)
		}
		return PaperRecord{}, false
	}
	return PaperRecord{
		Resource: resourceref.Qualified{
			OwnerHost: record.OwnerHost, SharedProject: record.Project, LocalProject: record.LocalProject,
			App: paperdomain.App, AppInstance: record.AppInstance, AppVersion: record.AppVersion,
			Kind: "paper", ID: record.ID, Revision: record.Revision, Class: resourceref.ClassImmutable,
		},
		MediaType: record.MediaType, Body: record.Body, Enabled: true, Granted: true, Available: true,
	}, true
}

func (p *PersistedPaper) ImportPDF(ctx context.Context, project, name string, body []byte, digest string) (string, string, bool) {
	if p == nil || p.DB == nil {
		return "", "", false
	}
	existing, err := p.DB.PaperByDigest(ctx, project, digest)
	var prior *paperdomain.Record
	if err == nil {
		prior = &existing
	} else if !errors.Is(err, store.ErrNotFound) {
		log.Printf("paper import lookup: %v", err)
		return "", "", false
	}
	minted, err := paperdomain.MintID()
	if err != nil {
		return "", "", false
	}
	record, _, err := paperdomain.Place(project, body, digest, prior, minted)
	if err != nil {
		return "", "", false
	}
	if prior != nil && prior.ID == record.ID && prior.Title != "" {
		return record.ID, record.Revision, true
	}
	record.Title = name
	if err = p.DB.SavePaper(ctx, record); err != nil {
		if !errors.Is(err, store.ErrConflict) {
			log.Printf("paper import: %v", err)
			return "", "", false
		}
		again, readErr := p.DB.PaperByDigest(ctx, project, digest)
		if readErr != nil {
			log.Printf("paper import reread: %v", readErr)
			return "", "", false
		}
		return again.ID, again.Revision, true
	}
	return record.ID, record.Revision, true
}

func (a *API) listProjectPapers(w http.ResponseWriter, r *http.Request) {
	project := r.PathValue("project")
	if !deviceMember(r, project) {
		writeResourceError(w, resourceref.ErrRevoked)
		return
	}
	paper, ok := a.paper.(*PersistedPaper)
	if !ok || paper.DB == nil {
		writeResourceError(w, resourceref.ErrOwnerUnavailable)
		return
	}
	const pageSize = 30
	query := r.URL.Query()
	entries, err := paper.DB.ProjectPapers(r.Context(), project, strings.TrimSpace(query.Get("q")), query.Get("after"), pageSize+1)
	if err != nil {
		respond(w, 500, map[string]string{"error": "could not load project papers"})
		return
	}
	next := ""
	if len(entries) > pageSize {
		next = entries[pageSize-1].ID
		entries = entries[:pageSize]
	}
	respond(w, 200, map[string]any{"papers": entries, "next": next})
}
