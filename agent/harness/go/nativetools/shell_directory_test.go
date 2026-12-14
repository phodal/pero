//go:build linux || darwin

package nativetools

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/phodal/pero/harness/go/harness"
	"github.com/phodal/pero/harness/go/shell"
)

func TestSessionWorkingDirectoryKeepsCheckAndInteractiveDirectoriesSeparate(t *testing.T) {
	f := newClaudeFixture(t, Options{EnableShell: true})
	for _, dir := range []string{"other", "third"} {
		if err := os.Mkdir(filepath.Join(f.root, dir), 0700); err != nil {
			t.Fatal(err)
		}
	}
	for name, script := range map[string]string{
		"test.sh":       "printf root-check; exit 1\n",
		"other/test.sh": "printf other-check; exit 0\n",
		"third/test.sh": "printf third-check; exit 0\n",
	} {
		if err := os.WriteFile(filepath.Join(f.root, name), []byte(script), 0600); err != nil {
			t.Fatal(err)
		}
	}
	for _, row := range []struct {
		command, output, workdir string
		anchored, failed         bool
	}{
		{"cd other", "", "", false, false},
		{"sh test.sh", "other-check", "", false, false},
		{"sh test.sh", "root-check", "", true, true},
		{"sh test.sh", "third-check", "third", false, false},
		{"sh test.sh", "third-check", "third", false, false},
		{"cd ../third; sh test.sh", "third-check", "other", false, false},
		{"sh test.sh", "third-check", filepath.Join(f.root, "third"), false, false},
		{"sh test.sh", "root-check", "other", true, true},
		{"cd third; printf anchored", "anchored", "", true, false},
		{"sh test.sh", "other-check", "", false, false},
		{"printf must-not-run", "workdir", "missing", false, true},
		{"printf must-not-run", "outside", filepath.Dir(f.root), false, true},
	} {
		ctx := t.Context()
		if row.anchored {
			ctx = WithSessionWorkingDirectory(ctx)
		}
		args, err := json.Marshal(struct {
			Command string `json:"command"`
			Workdir string `json:"workdir,omitempty"`
		}{row.command, row.workdir})
		if err != nil {
			t.Fatal(err)
		}
		outcome, err := f.harness.Tools().Execute(ctx, harness.ToolRequest{Agent: f.allowed, Name: "Bash", CallID: harness.ToolCallID(fmt.Sprintf("directory-call-%d", f.calls.Add(1))), Arguments: args})
		if err != nil {
			t.Fatal(err)
		}
		if outcome.Result.IsError != row.failed || len(outcome.Result.Content) != 1 || !strings.Contains(outcome.Result.Content[0].Text, row.output) {
			t.Fatalf("command=%q anchored=%t: %+v", row.command, row.anchored, outcome.Result)
		}
		if row.failed && strings.Contains(outcome.Result.Content[0].Text, "must-not-run") {
			t.Fatal("invalid workdir executed command")
		}
	}
}

func TestBackgroundShellDirectoryFollowsWorktreeSelection(t *testing.T) {
	for _, tt := range []struct {
		name            string
		startInWorktree bool
		transitions     []string
	}{
		{name: "same selection"},
		{name: "enter worktree", transitions: []string{"EnterWorktree"}},
		{name: "exit worktree", startInWorktree: true, transitions: []string{"ExitWorktree"}},
		{name: "return to original path", transitions: []string{"EnterWorktree", "ExitWorktree"}},
	} {
		t.Run(tt.name, func(t *testing.T) {
			f := newBackgroundFixture(t)
			initializeWorktreeRepository(t, f.root)
			root := f.app.files.Path()
			if tt.startInWorktree {
				if result := f.call(t, f.allowed, "EnterWorktree", struct{}{}); result.IsError {
					t.Fatal(result)
				}
			}
			start := f.allowed.Session().WorkingDirectory()
			child := filepath.Join(start, "child")
			if err := os.Mkdir(child, 0700); err != nil {
				t.Fatal(err)
			}
			// pwd -P returns a physical path. A macOS temp workspace may
			// be selected through /var while the shell reports /private/var.
			physicalChild, err := filepath.EvalSymlinks(child)
			if err != nil {
				t.Fatal(err)
			}
			ready, release := filepath.Join(root, "ready"), filepath.Join(root, "release")
			task := startShell(t, f, "cd child || exit; printf '%s' $$ > "+quoteShell(ready)+
				"; while [ ! -f "+quoteShell(release)+" ]; do sleep .01; done; pwd -P")
			waitShellPID(t, ready)

			for _, tool := range tt.transitions {
				if result := f.call(t, f.allowed, tool, struct{}{}); result.IsError {
					t.Fatal(result)
				}
			}
			want := physicalChild
			if len(tt.transitions) != 0 {
				want, err = filepath.EvalSymlinks(f.allowed.Session().WorkingDirectory())
				if err != nil {
					t.Fatal(err)
				}
			}
			if err := os.WriteFile(release, nil, 0600); err != nil {
				t.Fatal(err)
			}
			result := f.call(t, f.allowed, "TaskOutput", taskQuery(task.ID, true, 2000))
			receipt := shellReceipt(t, result)
			if result.IsError || receipt.Status != shellTaskCompleted || receipt.Result == nil ||
				strings.TrimSpace(receipt.Result.Stdout.Text) != physicalChild {
				t.Fatalf("background command did not finish in %q: %+v", physicalChild, result)
			}

			bash := f.call(t, f.allowed, "Bash", map[string]string{"command": "pwd -P"})
			var probe shell.RunResult
			if bash.IsError || json.Unmarshal([]byte(bash.Content[0].Text), &probe) != nil {
				t.Fatal(bash)
			}
			if got := strings.TrimSpace(probe.Stdout.Text); got != want {
				t.Fatalf("next Bash directory = %q, want %q", got, want)
			}
		})
	}
}
