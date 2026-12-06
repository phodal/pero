package httpapi

import (
	"context"
	"encoding/json"
	"io"
	"net/http"
	"strconv"
	"time"

	"github.com/phodal/pero/server/internal/campaign"
	"github.com/phodal/pero/server/internal/campaignruntime"
	"github.com/phodal/pero/server/internal/store"
)

type ResearchCampaigns struct {
	Temporal       campaignruntime.Temporal
	RunnerClientID string
	Verifier       *PyBaMMVerifier
}

type campaignView struct {
	store.CampaignRecord
	Phase       campaign.Phase     `json:"phase"`
	Progress    *campaign.Progress `json:"progress,omitempty"`
	TrialTitles []string           `json:"trial_titles,omitempty"`
	CanReview   bool               `json:"can_review"`
}

func (a *API) registerCampaigns(mux *http.ServeMux) {
	if a.campaigns == nil {
		return
	}
	const base = "/api/client/v1/projects/{project}/campaigns"
	mux.HandleFunc("GET "+base, a.listCampaigns)
	mux.HandleFunc("POST "+base, a.startCampaign)
	mux.HandleFunc("GET "+base+"/{campaign}", a.readCampaign)
	mux.HandleFunc("POST "+base+"/{campaign}/cancel", a.cancelCampaign)
	mux.HandleFunc("POST "+base+"/{campaign}/retry", a.retryCampaignTrial)
	mux.HandleFunc("POST "+base+"/{campaign}/review", a.reviewCampaign)
	mux.HandleFunc("GET "+base+"/{campaign}/evidence/{index}", a.readCampaignEvidence)
	mux.HandleFunc("GET "+base+"/{campaign}/evidence/{index}/notebook", a.readCampaignNotebook)
	mux.HandleFunc("POST "+base+"/{campaign}/evidence/{index}/notebook", a.saveCampaignNotebook)
	const runner = "/api/client/v1/campaign-runtime/{campaign}"
	mux.HandleFunc("POST "+runner+"/trials/{index}/{action}", a.campaignTrial)
	mux.HandleFunc("PUT "+runner+"/result", a.campaignResult)
	mux.HandleFunc("POST "+runner+"/verification/{index}", a.verifyCampaign)
	mux.HandleFunc("PUT "+runner+"/decision", a.recordCampaignDecision)
}

func (a *API) listCampaigns(w http.ResponseWriter, r *http.Request) {
	project := r.PathValue("project")
	if !bounded(project, 128) {
		invalid(w)
		return
	}
	items, err := a.db.ListReviewedCampaigns(r.Context(), clientIdentity(r), project)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, struct {
		Campaigns []store.CampaignSummary `json:"campaigns"`
	}{items})
}

func (a *API) startCampaign(w http.ResponseWriter, r *http.Request) {
	project := r.PathValue("project")
	request := r.Header.Get("Idempotency-Key")
	if !bounded(project, 128) || len(request) > 128 || !bounded(request, 128) {
		invalid(w)
		return
	}
	var input struct {
		Trials   []store.TrialInput `json:"trials"`
		Mode     string             `json:"mode,omitempty"`
		InFlight int                `json:"in_flight,omitempty"`
	}
	if !decode(w, r, &input) {
		return
	}
	ctx := r.Context()
	var checker string
	if verifier := a.campaigns.Verifier; verifier != nil {
		switch input.Mode {
		case campaign.ReviewedPyBaMM:
			checker = verifier.digest
		case campaign.AdaptivePyBaMM:
			checker = verifier.adaptiveDigest
		}
	}
	record, err := a.db.AdmitCampaign(ctx, clientIdentity(r), project, request, a.campaigns.RunnerClientID, input.Trials, input.Mode, checker, input.InFlight)
	if err != nil {
		failure(w, err)
		return
	}
	// Keep the committed intent readable even if the caller lost the reply or
	// Temporal could not acknowledge the start.
	if record.WorkflowRunID == "" && record.Result == nil {
		id, err := a.campaigns.Temporal.Start(ctx, record.Plan, record.MatrixInputs())
		if err != nil {
			respond(w, 202, campaignView{CampaignRecord: record, Phase: campaign.Starting})
			return
		}
		record, err = a.db.MarkCampaignStarted(ctx, record.Plan.ID, id)
		if err != nil {
			failure(w, err)
			return
		}
	}
	phase := campaign.Accepted
	if record.Result != nil {
		phase = campaign.Done
	}
	respond(w, 200, campaignView{CampaignRecord: record, Phase: phase})
}

func (a *API) readCampaign(w http.ResponseWriter, r *http.Request) {
	project, id := r.PathValue("project"), r.PathValue("campaign")
	if !bounded(project, 128) || !bounded(id, 128) {
		invalid(w)
		return
	}
	record, err := a.db.ClientCampaign(r.Context(), clientIdentity(r), project, id)
	if err != nil {
		failure(w, err)
		return
	}
	view := campaignView{CampaignRecord: record, CanReview: record.CanReview(clientIdentity(r))}
	var choice *campaign.AdaptiveChoice
	switch {
	case record.Result != nil:
		view.Phase = campaign.Done
		choice = record.Result.AdaptiveChoice
	case record.WorkflowRunID == "":
		view.Phase = campaign.Starting
	default:
		view.Phase = campaign.Unavailable
		state, err := a.campaigns.Temporal.Progress(r.Context(), record.Plan.ID)
		if err == nil {
			view.Phase, view.Progress = state.Phase, &state
			choice = state.AdaptiveChoice
		}
	}
	view.TrialTitles = record.TrialTitles(choice)
	respond(w, 200, view)
}

func (a *API) cancelCampaign(w http.ResponseWriter, r *http.Request) {
	project, id := r.PathValue("project"), r.PathValue("campaign")
	if !bounded(project, 128) || !bounded(id, 128) {
		invalid(w)
		return
	}
	if !decode(w, r, &struct{}{}) {
		return
	}
	record, err := a.db.RequestCampaignCancel(r.Context(), clientIdentity(r), project, id)
	if err != nil {
		failure(w, err)
		return
	}
	if record.Result != nil {
		respond(w, 200, campaignView{CampaignRecord: record, Phase: campaign.Done})
		return
	}
	if record.WorkflowRunID != "" {
		// Wake a parked Workflow. Its next Activity will also see the durable
		// cancellation if this signal could not be delivered.
		ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
		defer cancel()
		_ = a.campaigns.Temporal.Cancel(ctx, record.Plan.ID)
	}
	respond(w, 202, campaignView{CampaignRecord: record, Phase: campaign.Cancelling})
}

func (a *API) retryCampaignTrial(w http.ResponseWriter, r *http.Request) {
	project, id := r.PathValue("project"), r.PathValue("campaign")
	if !bounded(project, 128) || !bounded(id, 128) {
		invalid(w)
		return
	}
	var body struct {
		Index int `json:"index"`
	}
	if !decode(w, r, &body) {
		return
	}
	if body.Index < 0 || body.Index >= campaign.MaxMatrixInputs {
		invalid(w)
		return
	}
	record, err := a.db.ClientCampaign(r.Context(), clientIdentity(r), project, id)
	if err != nil {
		failure(w, err)
		return
	}
	if record.Plan.Mode != campaign.InputMatrix || record.WorkflowRunID == "" || record.Result != nil {
		failure(w, store.ErrConflict)
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	if err := a.campaigns.Temporal.Retry(ctx, record.Plan.ID, body.Index); err != nil {
		failure(w, err)
		return
	}
	respond(w, 202, campaignView{CampaignRecord: record, Phase: campaign.Waiting})
}

func (a *API) campaignTrial(w http.ResponseWriter, r *http.Request) {
	index, err := strconv.Atoi(r.PathValue("index"))
	if err != nil {
		invalid(w)
		return
	}
	cmd := campaign.TrialCommand{CampaignID: r.PathValue("campaign"), Index: index, Action: campaign.Action(r.PathValue("action"))}
	var extra struct {
		OperationID string `json:"operation_id"`
	}
	dec := json.NewDecoder(http.MaxBytesReader(w, r.Body, 4096))
	dec.DisallowUnknownFields()
	if err := dec.Decode(&extra); err != nil && err != io.EOF {
		invalid(w)
		return
	}
	var trailing any
	if err := dec.Decode(&trailing); err != io.EOF {
		invalid(w)
		return
	}
	cmd.Operation = extra.OperationID
	trial, err := a.db.CampaignTrial(r.Context(), clientIdentity(r), cmd)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, trial)
}

func (a *API) campaignResult(w http.ResponseWriter, r *http.Request) {
	var result campaign.Progress
	if !decode(w, r, &result) {
		return
	}
	if err := a.db.FinishCampaign(r.Context(), clientIdentity(r), r.PathValue("campaign"), result); err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, struct{}{})
}
