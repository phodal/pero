package httpapi

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"regexp"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"

	"github.com/phodal/pero/server/internal/campaign"
	"github.com/phodal/pero/server/internal/runref"
	"github.com/phodal/pero/server/internal/store"
)

const (
	notebookShared      = "project-shared-notebook"
	notebookUnbound     = "unbound"
	notebookUnavailable = "notebook-unavailable"
)

var notebookRequestID = regexp.MustCompile(`^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$`)

type campaignNotebookFile struct {
	FileID string `json:"file_id"`
	SHA256 string `json:"sha256"`
	Bytes  int64  `json:"bytes"`
}

type campaignNotebookHead struct {
	ID       string `json:"id"`
	Title    string `json:"title"`
	Revision int    `json:"revision"`
}

type campaignNotebookPreview struct {
	ArtifactIntegrity string                `json:"artifact_integrity"`
	NumericalCheck    string                `json:"numerical_check"`
	HumanDecision     string                `json:"human_decision"`
	Experiment        string                `json:"experiment"`
	MethodDigest      string                `json:"method_digest,omitempty"`
	CheckerDigest     string                `json:"checker_digest,omitempty"`
	EvidenceDigest    string                `json:"evidence_digest"`
	ResultDigest      string                `json:"result_digest,omitempty"`
	Reason            string                `json:"reason,omitempty"`
	TerminalVoltage   *float64              `json:"terminal_voltage_v,omitempty"`
	Run               runref.Ref            `json:"run"`
	File              *campaignNotebookFile `json:"file,omitempty"`
	Notebook          *campaignNotebookHead `json:"notebook"`
	Sharing           string                `json:"sharing"`
}

func campaignAttempt(w http.ResponseWriter, r *http.Request) (string, string, int, bool) {
	project, id := r.PathValue("project"), r.PathValue("campaign")
	index, err := strconv.Atoi(r.PathValue("index"))
	if !bounded(project, 128) || !bounded(id, 128) || err != nil || index < 0 || index > 1 {
		invalid(w)
		return "", "", 0, false
	}
	return project, id, index, true
}

func (a *API) campaignCitation(r *http.Request, project, id string, index int) (campaign.AttemptCitation, []artifactView, error) {
	ctx, caller := r.Context(), clientIdentity(r)
	receipt, err := a.db.ClientCampaignEvidence(ctx, caller, project, id, index)
	if err != nil {
		return campaign.AttemptCitation{}, nil, err
	}
	record, err := a.db.ClientCampaign(ctx, caller, project, id)
	if err != nil {
		return campaign.AttemptCitation{}, nil, err
	}
	evidence := receipt.Evidence
	var views []artifactView
	run, err := a.db.ClientProjectRun(ctx, caller, project, evidence.Run.RunID)
	if err == nil {
		if run.TaskID != evidence.Run.TaskID || run.Generation != evidence.Run.Generation {
			return campaign.AttemptCitation{}, nil, campaign.ErrUncitable
		}
		views, err = a.publishedArtifacts(r, true, evidence.Run.RunID)
		if err != nil {
			return campaign.AttemptCitation{}, nil, err
		}
	} else if !errors.Is(err, store.ErrNotFound) {
		return campaign.AttemptCitation{}, nil, err
	}
	citation, err := campaign.CiteAttempt(evidence, record.Decision, publishedAttemptFiles(views))
	return citation, views, err
}

func publishedAttemptFiles(views []artifactView) []campaign.PublishedFile {
	files := []campaign.PublishedFile{}
	for _, view := range views {
		for _, file := range view.Files {
			files = append(files, campaign.PublishedFile{
				ArtifactID: view.ID, RunID: view.RunID, Generation: view.Generation, Phase: view.Phase,
				Manifest: view.ManifestDigest, FileID: file.ID, Path: file.Path, Bytes: file.Bytes, SHA256: file.SHA256,
			})
		}
	}
	return files
}

func (a *API) readCampaignNotebook(w http.ResponseWriter, r *http.Request) {
	project, id, index, ok := campaignAttempt(w, r)
	if !ok {
		return
	}
	citation, _, err := a.campaignCitation(r, project, id, index)
	if err != nil {
		citeFailure(w, err)
		return
	}
	head, sharing := a.notebookHead(r, project)
	respond(w, 200, previewCitation(citation, head, sharing))
}

func (a *API) saveCampaignNotebook(w http.ResponseWriter, r *http.Request) {
	project, id, index, ok := campaignAttempt(w, r)
	if !ok {
		return
	}
	var input struct {
		ExpectedEntry string `json:"expectedEntry"`
		BaseRevision  int    `json:"baseRevision"`
		RequestID     string `json:"requestId"`
		Claim         string `json:"claim"`
		Limitations   string `json:"limitations"`
	}
	if !decode(w, r, &input) {
		return
	}
	claim, limitations := strings.TrimSpace(input.Claim), strings.TrimSpace(input.Limitations)
	if input.BaseRevision < 1 || !notebookEntryID.MatchString(input.ExpectedEntry) || !notebookRequestID.MatchString(input.RequestID) ||
		!notebookProse(claim, true) || !notebookProse(limitations, false) {
		invalid(w)
		return
	}
	entry, bound := a.boundNotebook(project)
	if !bound {
		respond(w, 404, map[string]string{"error": "No shared Notebook entry is configured for this Project."})
		return
	}
	if input.ExpectedEntry != entry.id {
		respond(w, 409, map[string]string{"code": "entry_changed", "error": "The bound Notebook entry changed. Review the destination again."})
		return
	}
	citation, views, err := a.campaignCitation(r, project, id, index)
	if err != nil {
		citeFailure(w, err)
		return
	}
	payload, ok := a.notebookFinding(project, id, index, entry.id, input.BaseRevision, input.RequestID, clientIdentity(r).ID, claim, limitations, citation, views)
	if !ok {
		respond(w, 409, map[string]string{"code": "artifact_changed", "error": "The published artifact no longer matches this reference."})
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 10*time.Second)
	defer cancel()
	status, body, err := entry.call(ctx, payload)
	writeNotebook(w, status, body, err)
}

func (a *API) notebookFinding(project, campaignID string, index int, entryID string, revision int, requestID, actor, claim, limitations string, citation campaign.AttemptCitation, views []artifactView) (map[string]any, bool) {
	origin := ""
	if a.notebooks != nil {
		origin = strings.TrimRight(a.notebooks.publicOrigin, "/")
	}
	locator := evidenceLocator(origin, project, campaignID, index, citation.EvidenceDigest)
	attemptID := fmt.Sprintf("%s/%d", campaignID, index)
	var evidence notebookSource
	var label string
	if citation.File != nil {
		pin := notebookFilePin{
			RunID: citation.Run.RunID, Generation: citation.File.Generation, ArtifactID: citation.File.ArtifactID,
			FileID: citation.File.FileID, Bytes: citation.File.Bytes, SHA256: citation.File.SHA256, Manifest: citation.File.Manifest,
		}
		var matched bool
		evidence, label, matched = pin.source(project, origin, views)
		if !matched {
			return nil, false
		}
	} else {
		evidence = notebookSource{App: "control-plane", Kind: "campaign-evidence", ID: attemptID, Version: citation.EvidenceDigest, Locator: locator}
		label = "check:" + citation.NumericalCheck
	}
	experimentLabel := citation.Experiment
	if experimentLabel == "" {
		experimentLabel = fmt.Sprintf("Round %d", index+1)
	}
	if utf8.RuneCountInString(experimentLabel) > 200 {
		experimentLabel = string([]rune(experimentLabel)[:200])
	}
	return map[string]any{
		"entryId": entryID, "baseRevision": revision, "requestId": requestID, "actor": actor,
		"claim": claim, "limitations": limitations, "label": label, "source": evidence,
		"experiment": map[string]any{"label": experimentLabel, "source": notebookSource{
			App: "control-plane", Kind: "campaign-attempt", ID: attemptID, Version: citation.ExperimentVersion, Locator: locator,
		}},
	}, true
}

func (a *API) notebookHead(r *http.Request, project string) (*campaignNotebookHead, string) {
	entry, ok := a.boundNotebook(project)
	if !ok {
		return nil, notebookUnbound
	}
	ctx, cancel := context.WithTimeout(r.Context(), 10*time.Second)
	defer cancel()
	status, body, err := entry.call(ctx, map[string]any{"entryId": entry.id})
	if err != nil || status != 200 {
		return nil, notebookUnavailable
	}
	var head campaignNotebookHead
	if json.Unmarshal(body, &head) != nil || head.ID != entry.id || head.Revision < 1 || strings.TrimSpace(head.Title) == "" {
		return nil, notebookUnavailable
	}
	return &head, notebookShared
}

func (a *API) boundNotebook(project string) (sharedNotebookEntry, bool) {
	if a.notebooks == nil {
		return sharedNotebookEntry{}, false
	}
	entry, ok := a.notebooks.entries[project]
	return entry, ok
}

func previewCitation(citation campaign.AttemptCitation, head *campaignNotebookHead, sharing string) campaignNotebookPreview {
	preview := campaignNotebookPreview{
		ArtifactIntegrity: citation.ArtifactIntegrity, NumericalCheck: citation.NumericalCheck, HumanDecision: citation.HumanDecision,
		Experiment: citation.Experiment, MethodDigest: citation.MethodDigest, CheckerDigest: citation.CheckerDigest,
		EvidenceDigest: citation.EvidenceDigest, ResultDigest: citation.ResultDigest, Reason: citation.Reason,
		TerminalVoltage: citation.TerminalVoltage, Run: citation.Run, Notebook: head, Sharing: sharing,
	}
	if citation.File != nil {
		preview.File = &campaignNotebookFile{FileID: citation.File.FileID, SHA256: citation.File.SHA256, Bytes: citation.File.Bytes}
	}
	return preview
}

func evidenceLocator(origin, project, campaignID string, index int, digest string) string {
	return fmt.Sprintf("%s/api/client/v1/projects/%s/campaigns/%s/evidence/%d#sha256=%s",
		origin, url.PathEscape(project), url.PathEscape(campaignID), index, digest)
}

func citeFailure(w http.ResponseWriter, err error) {
	if errors.Is(err, campaign.ErrUncitable) {
		respond(w, 409, map[string]string{"error": err.Error()})
		return
	}
	failure(w, err)
}

func notebookProse(value string, required bool) bool {
	if utf8.RuneCountInString(value) > 4000 || (required && value == "") {
		return false
	}
	for _, r := range value {
		if r < 0x20 && r != '\n' && r != '\t' || r == 0x7f {
			return false
		}
	}
	return true
}
