package toolapproval

import "testing"

func TestOwnerDecision(t *testing.T) {
	base := Descriptor{SessionID: "session", ToolCallID: "call", Workspace: "lab", Workdir: ".", Command: "python fit.py", Operation: "shell", SandboxMode: "workspace-write", Enforcement: "required", Network: "deny"}
	for _, tc := range []struct {
		name                  string
		state, decision, want State
		err                   error
	}{
		{"allow", Pending, Allowed, Allowed, nil},
		{"deny", Pending, Denied, Denied, nil},
		{"recover receipt", Allowed, Allowed, Allowed, nil},
		{"opposing response", Denied, Allowed, Denied, ErrConflict},
		{"invalid answer", Pending, "always", Pending, ErrInvalid},
	} {
		r, err := New("request", 1, base)
		if err != nil {
			t.Fatal(err)
		}
		r.State = tc.state
		got, err := r.Decide(tc.decision)
		if err != tc.err || got.State != tc.want {
			t.Errorf("%s: got %s, %v", tc.name, got.State, err)
		}
	}
	networked, outside, missing := base, base, base
	networked.Network = "allow"
	outside.Workdir = "../work"
	missing.Command = ""
	for _, invalid := range []Descriptor{networked, outside, missing} {
		if _, err := New("request", 1, invalid); err != ErrInvalid {
			t.Errorf("unexpected descriptor acceptance: %v", err)
		}
	}
}
