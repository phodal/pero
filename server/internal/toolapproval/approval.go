// Package toolapproval records an owner's decision about one live Worker request.
// Only the Worker holding its ACP responder can apply the decision.
package toolapproval

import (
	"errors"
	"io/fs"
	"strings"
	"unicode"
	"unicode/utf8"
)

var (
	ErrInvalid  = errors.New("invalid tool approval")
	ErrConflict = errors.New("a different decision has already been recorded")
)

type State string

const (
	Pending State = "pending"
	Allowed State = "allowed"
	Denied  State = "denied"
)

type Descriptor struct {
	SessionID   string `json:"session_id"`
	ToolCallID  string `json:"tool_call_id"`
	Operation   string `json:"operation"`
	Workspace   string `json:"workspace"`
	Workdir     string `json:"workdir"`
	Command     string `json:"command"`
	SandboxMode string `json:"sandbox_mode"`
	Enforcement string `json:"enforcement"`
	Network     string `json:"network"`
}

type Request struct {
	Descriptor
	RequestID  string `json:"request_id"`
	Generation int64  `json:"generation"`
	State      State  `json:"state"`
}

type PendingRun struct {
	RunID      string   `json:"run_id"`
	TaskID     string   `json:"task_id"`
	Title      string   `json:"title"`
	Generation int64    `json:"generation"`
	Requests   []string `json:"requests"`
}

func New(id string, generation int64, d Descriptor) (Request, error) {
	for _, value := range []string{id, d.SessionID, d.ToolCallID, d.Workspace} {
		if strings.TrimSpace(value) == "" || len(value) > 256 || strings.ContainsFunc(value, unicode.IsControl) {
			return Request{}, ErrInvalid
		}
	}
	if generation < 1 || len(id) > 128 || len(d.Workspace) > 128 || strings.ContainsAny(id, "/\\") || strings.ContainsAny(d.Workspace, "/\\") ||
		!fs.ValidPath(d.Workdir) || len(d.Workdir) > 1024 || strings.ContainsAny(d.Workdir, "\\:") || strings.ContainsFunc(d.Workdir, unicode.IsControl) ||
		d.Operation != "shell" || (d.SandboxMode != "workspace-write" && d.SandboxMode != "read-only") || d.Enforcement != "required" || d.Network != "deny" ||
		strings.TrimSpace(d.Command) == "" || len(d.Command) > 8192 || !utf8.ValidString(d.Command) || strings.ContainsRune(d.Command, 0) {
		return Request{}, ErrInvalid
	}
	return Request{Descriptor: d, RequestID: id, Generation: generation, State: Pending}, nil
}

// Decide returns the same receipt for a repeated response to the same request.
func (r Request) Decide(decision State) (Request, error) {
	if decision != Allowed && decision != Denied {
		return r, ErrInvalid
	}
	if r.State != Pending && r.State != decision {
		return r, ErrConflict
	}
	r.State = decision
	return r, nil
}
