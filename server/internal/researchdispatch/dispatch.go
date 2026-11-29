// Package researchdispatch admits one browser request to an enrolled machine.
// It does not create a Task, a Run, or a device. The control-plane store applies
// the existing create and dispatch receipts after Admit returns nil.
package researchdispatch

import (
	"errors"
	"strings"
	"unicode/utf8"
)

const (
	// OutcomeDispatched is the first successful create and dispatch.
	OutcomeDispatched = "dispatched"
)

var (
	// ErrRequest is a malformed browser request.
	ErrRequest = errors.New("invalid research dispatch")
	// ErrNoMachine means the caller did not name an enrolled execution machine.
	ErrNoMachine = errors.New("no enrolled machine")
	// ErrUnavailable means the named machine cannot execute this workspace and Agent.
	ErrUnavailable = errors.New("worker unavailable")
	// ErrBusy means the named machine already holds an execution slot.
	ErrBusy = errors.New("worker busy")
)

// Work is the research tuple the existing task spec already carries.
type Work struct {
	ProjectID    string
	WorkspaceKey string
	AgentID      string
}

// Capability is one enrolled execution tuple. Project membership is not enough.
type Capability struct {
	ProjectID    string `json:"project_id"`
	WorkspaceKey string `json:"workspace_key"`
	AgentID      string `json:"agent_id"`
}

// Machine is the enrollment and slot fact the store loads for one Worker.
// Online is contact only. Admit does not read it.
type Machine struct {
	ID           string
	Enrolled     bool
	Enabled      bool
	Occupied     bool
	Online       bool
	Projects     []string
	Capabilities []Capability
}

// ReceiptKeys splits one browser request id into the two existing receipt keys.
// One stored key cannot name both create and dispatch.
func ReceiptKeys(clientID, requestID string) (string, string, error) {
	if !token(clientID) || !token(requestID) {
		return "", "", ErrRequest
	}
	prefix := "client:" + clientID + ":"
	return prefix + "research-create:" + requestID, prefix + "research-dispatch:" + requestID, nil
}

func token(value string) bool {
	return value != "" && strings.TrimSpace(value) == value && utf8.RuneCountInString(value) <= 64 && !strings.ContainsRune(value, 0)
}

// Admit allows a dispatch only when the named machine is enrolled, enabled,
// compatible, and idle. A recent contact does not admit a machine.
func Admit(work Work, machine *Machine) error {
	if machine == nil || !machine.Enrolled {
		return ErrNoMachine
	}
	if !machine.Enabled || !compatible(work, machine) {
		return ErrUnavailable
	}
	if machine.Occupied {
		return ErrBusy
	}
	return nil
}

func compatible(work Work, machine *Machine) bool {
	if work.ProjectID == "" || work.WorkspaceKey == "" || work.AgentID == "" || !contains(machine.Projects, work.ProjectID) {
		return false
	}
	for _, capability := range machine.Capabilities {
		if capability.ProjectID == work.ProjectID && capability.WorkspaceKey == work.WorkspaceKey && capability.AgentID == work.AgentID {
			return true
		}
	}
	return false
}

func contains(values []string, want string) bool {
	for _, value := range values {
		if value == want {
			return true
		}
	}
	return false
}
