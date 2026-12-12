package httpapi

import (
	"net/http"

	"github.com/phodal/pero/server/internal/store"
)

func (a *API) configureDatasetAnalysis(w http.ResponseWriter, r *http.Request) {
	var binding store.DatasetAnalysisBinding
	if !decode(w, r, &binding) {
		return
	}
	if err := a.db.ConfigureDatasetAnalysis(r.Context(), clientIdentity(r), r.PathValue("project"), r.PathValue("dataset"), binding); err != nil {
		failure(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (a *API) datasetArrived(w http.ResponseWriter, r *http.Request) {
	var version store.DatasetVersionArrival
	if !decode(w, r, &version) {
		return
	}
	receipt, err := a.db.DatasetArrived(r.Context(), clientIdentity(r), r.PathValue("project"), r.PathValue("dataset"), version)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, http.StatusOK, receipt)
}

func (a *API) datasetImpacts(w http.ResponseWriter, r *http.Request) {
	view, err := a.db.DatasetImpacts(r.Context(), clientIdentity(r), r.PathValue("project"), r.URL.Query().Get("lineage") == "1")
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, http.StatusOK, view)
}
