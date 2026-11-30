package store

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"
)

func pairingClient() *Client {
	return &Client{ID: "client", Name: "Ada", Role: "client", Projects: []string{"team", "other"}}
}

func pairingAdmission(now time.Time) PairingAdmission {
	return PairingAdmission{Confirmed: true, Now: now, Request: enrollmentRequest()}
}

func TestWorkerPairingAdmission(t *testing.T) {
	now := time.Date(2026, 11, 30, 12, 0, 0, 0, time.UTC)
	client := pairingClient()
	issued, err := NewWorkerPairing(client, []string{"team"}, now, "")
	if err != nil || issued.OwnerID != client.ID || len(issued.Projects) != 1 {
		t.Fatal("issued pairing", err)
	}
	issued.ID = "pair_1"
	issued.Projects = []string{"team"}
	request := enrollmentRequest()
	request.Projects = []string{"team"}
	request.Capabilities[0].ProjectID = "team"
	base := PairingAdmission{Confirmed: true, Now: now, Request: request}
	enrolled, err := issued.Admit(client, base)
	if err != nil || enrolled.ownerID != client.ID {
		t.Fatalf("confirmed pairing did not use the client enrollment: %v", err)
	}
	issued.Confirmed = true
	fingerprint := enrolled.fingerprint()
	issued.Fingerprint = fingerprint[:]
	if _, err = issued.Admit(client, base); err != nil {
		t.Fatal("same confirmation was not replayable", err)
	}
	changed := base
	changed.Request.RequestID = "other-request"
	if _, err = issued.Admit(client, changed); !errors.Is(err, ErrConflict) {
		t.Fatal("changed confirmation replaced the device", err)
	}
	for _, test := range []struct {
		name string
		edit func(*WorkerPairing, *PairingAdmission, *Client)
	}{
		{"unconfirmed", func(_ *WorkerPairing, admission *PairingAdmission, _ *Client) { admission.Confirmed = false }},
		{"missing pairing", func(pairing *WorkerPairing, _ *PairingAdmission, _ *Client) { pairing.ID = "" }},
		{"expired", func(pairing *WorkerPairing, admission *PairingAdmission, _ *Client) {
			admission.Now = pairing.ExpiresAt
		}},
		{"cross project", func(_ *WorkerPairing, admission *PairingAdmission, _ *Client) {
			admission.Request.Projects = []string{"other"}
			admission.Request.Capabilities = []WorkerCapability{{ProjectID: "other", WorkspaceKey: "repo", AgentID: "fixture"}}
		}},
		{"operator token", func(_ *WorkerPairing, admission *PairingAdmission, _ *Client) {
			admission.OperatorToken = "operator-secret"
		}},
		{"operator identity", func(_ *WorkerPairing, _ *PairingAdmission, owner *Client) { owner.Role = "operator" }},
	} {
		t.Run(test.name, func(t *testing.T) {
			pairing, admission, owner := issued, base, *client
			pairing.Confirmed = false
			test.edit(&pairing, &admission, &owner)
			if _, err := pairing.Admit(&owner, admission); !errors.Is(err, ErrForbidden) {
				t.Fatalf("got %v", err)
			}
		})
	}
	if _, err = NewWorkerPairing(client, []string{"private"}, now, ""); !errors.Is(err, ErrForbidden) {
		t.Fatal("pairing granted a project the client does not have", err)
	}
	if _, err = NewWorkerPairing(client, []string{"team"}, now, "operator-secret"); !errors.Is(err, ErrForbidden) {
		t.Fatal("operator token issued a pairing", err)
	}
	if _, err = NewWorkerPairing(&Client{ID: "operator", Role: "operator"}, []string{"team"}, now, ""); !errors.Is(err, ErrForbidden) {
		t.Fatal("operator role issued a pairing", err)
	}
}

func TestExpiredWorkerPairingDoesNotEnroll(t *testing.T) {
	s, _ := integrationStore(t)
	ctx := context.Background()
	client, _, err := s.CreateClient(ctx, "Ada", []string{"team"})
	if err != nil {
		t.Fatal(err)
	}
	issuedAt := time.Now().UTC().Add(-PairingLifetime - time.Second)
	_, code, err := s.IssueWorkerPairing(ctx, &client, []string{"team"}, issuedAt, "")
	if err != nil {
		t.Fatal(err)
	}
	admission := pairingAdmission(time.Now().UTC())
	admission.Code = code
	admission.Request.Projects = []string{"team"}
	admission.Request.Capabilities[0].ProjectID = "team"
	if _, _, err = s.ConfirmWorkerPairing(ctx, admission); !errors.Is(err, ErrForbidden) {
		t.Fatalf("expired pairing enrolled a device: %v", err)
	}
	workers, err := s.ClientWorkers(ctx, &client)
	if err != nil || len(workers) != 0 {
		t.Fatalf("expired pairing wrote a worker: %+v %v", workers, err)
	}
	admission.Code = strings.Repeat("ab", 32)
	admission.Now = issuedAt
	if _, _, err = s.ConfirmWorkerPairing(ctx, admission); !errors.Is(err, ErrForbidden) {
		t.Fatal("unknown pairing enrolled a device", err)
	}
}
