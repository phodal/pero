package httpapi

import (
	"bytes"
	"encoding/json"
	"io"
	"net/http"
	"sync"
	"unicode/utf8"

	"github.com/phodal/pero/server/internal/capabilitywire"
)

var (
	remoteKnownOnce sync.Once
	remoteKnown     map[[2]string]bool
)

func remoteNegotiationKnown() map[[2]string]bool {
	remoteKnownOnce.Do(func() {
		remoteKnown = capabilitywire.RemoteKnown(capabilitywire.DefaultRemoteAllow)
	})
	return remoteKnown
}

// negotiateCapability answers a CapabilityNegotiation for a project client.
// Accepted still has grant:false. Local-only operations are unknown_operation.
func (a *API) negotiateCapability(w http.ResponseWriter, r *http.Request) {
	for _, header := range []string{"X-Pero-Owner", "X-Worker-Token", "X-Operator-Token"} {
		if r.Header.Get(header) != "" {
			respond(w, 400, capabilityError("invalid_input", "", ""))
			return
		}
	}
	r.Body = http.MaxBytesReader(w, r.Body, 64*1024)
	body, err := io.ReadAll(r.Body)
	if err != nil || len(bytes.TrimSpace(body)) == 0 || bytes.TrimSpace(body)[0] != '{' {
		respond(w, 400, capabilityError("invalid_input", "", ""))
		return
	}
	result := capabilitywire.Admit(body, remoteNegotiationKnown())
	var peek struct {
		Capability string `json:"capability"`
		Operation  string `json:"operation"`
	}
	_ = json.Unmarshal(body, &peek)
	if result == capabilitywire.Accepted {
		if err := capabilitywire.Parse("CapabilityAdmission", []byte(`{"outcome":"accepted","grant":false}`)); err != nil {
			respond(w, 500, capabilityError("failed", peek.Capability, peek.Operation))
			return
		}
		respond(w, 200, map[string]any{"outcome": "accepted", "grant": false})
		return
	}
	respond(w, 403, capabilityError(string(result), peek.Capability, peek.Operation))
}

func capabilityError(code, capability, operation string) map[string]any {
	body := map[string]any{"code": code, "message": "capability negotiation refused"}
	// CapabilityError limits both fields to 64 runes; omit oversize diagnostics.
	if capability != "" && utf8.RuneCountInString(capability) <= 64 {
		body["capability"] = capability
	}
	if operation != "" && utf8.RuneCountInString(operation) <= 64 {
		body["operation"] = operation
	}
	return body
}
