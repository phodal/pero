package httpapi

import (
	"github.com/phodal/pero/server/internal/runconversation"
	"net/http"
)

func (a *API) clientRunConversation(w http.ResponseWriter, r *http.Request) {
	state, err := a.db.RunConversation(r.Context(), clientIdentity(r), r.PathValue("id"))
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, state)
}
func (a *API) submitRunConversation(w http.ResponseWriter, r *http.Request) {
	var in struct {
		SessionID string `json:"session_id"`
		Turn      int    `json:"turn"`
		runconversation.Action
	}
	if !decode(w, r, &in) {
		return
	}
	result, err := a.db.SubmitConversation(r.Context(), clientIdentity(r), r.PathValue("id"), in.SessionID, in.Turn, in.Action)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, result)
}
func (a *API) pollRunConversation(w http.ResponseWriter, r *http.Request) {
	var in struct {
		executionInput
		runconversation.Review
	}
	if !decode(w, r, &in) {
		return
	}
	if !validExecution(in.executionInput) {
		invalid(w)
		return
	}
	action, err := a.db.PollConversation(r.Context(), r.PathValue("id"), workerID(r), in.InstanceID, in.Generation, in.Review)
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, struct {
		runconversation.Review
		Action *runconversation.Action `json:"action"`
	}{in.Review, action})
}

func (a *API) projectConversations(w http.ResponseWriter, r *http.Request) {
	runs, err := a.db.ProjectConversations(r.Context(), clientIdentity(r), r.PathValue("project"))
	if err != nil {
		failure(w, err)
		return
	}
	respond(w, 200, struct {
		Runs []runconversation.Summary `json:"runs"`
	}{runs})
}
