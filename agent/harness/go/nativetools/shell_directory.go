package nativetools

import (
	"context"
	"os"
	"path/filepath"
	"strings"

	"github.com/phodal/pero/harness/go/harness"
)

type sessionWorkingDirectoryKey struct{}

// WithSessionWorkingDirectory anchors a native Bash invocation to its agent's
// session workspace instead of the user's persistent shell directory. This is
// trusted host composition, never a model argument. The invocation cannot
// change the persistent directory used by subsequent ordinary Bash calls.
func WithSessionWorkingDirectory(ctx context.Context) context.Context {
	return context.WithValue(ctx, sessionWorkingDirectoryKey{}, true)
}

type rememberedShellDirectory struct {
	selection harness.WorkingDirectorySelection
	path      string
}

// Explicit invocation paths are session-relative and do not inherit or mutate
// the interactive directory. A nil selection means there is nothing to remember.
func (s *shellTasks) directoryForCommand(ctx context.Context, agent *harness.Agent, requested string) (string, *harness.WorkingDirectorySelection) {
	selection := agent.Session().WorkingDirectorySelection()
	if anchored, _ := ctx.Value(sessionWorkingDirectoryKey{}).(bool); anchored {
		return selection.Path, nil
	}
	if requested != "" {
		if !filepath.IsAbs(requested) {
			requested = filepath.Join(selection.Path, requested)
		}
		return requested, nil
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	if saved, ok := s.shellCWD[agent.ID()]; ok && saved.selection == selection {
		return saved.path, &selection
	}
	return selection.Path, &selection
}

func commandWithDirectoryMarker(shellPath, command, outputFile string) (string, string) {
	base := strings.ToLower(filepath.Base(shellPath))
	if outputFile == "" || command == "" || (base != "bash" && base != "sh") {
		return command, ""
	}
	marker := outputFile + ".pwd"
	// Open the sidecar before the command can rename/replace the workspace.
	// Directory observation is best effort and must never alter command output
	// or its status, including when the command closes our descriptor.
	return "{\n" + command + "\n__pero_status=$?\n{ pwd -P >&9; } 2>/dev/null\nexit $__pero_status\n} 9> " + quoteShell(marker), marker
}

func quoteShell(value string) string {
	return "'" + strings.ReplaceAll(value, "'", `'"'"'`) + "'"
}

func (s *shellTasks) observeShellDirectory(task *shellTask, old string, selection harness.WorkingDirectorySelection) {
	if s == nil || task == nil || task.pwdMarker == "" || task.parent == nil {
		return
	}
	// A replaced pathname no longer identifies the original sidecar or cwd.
	if err := task.executor.CheckCWD(selection.Path); err != nil {
		return
	}
	data, err := os.ReadFile(task.pwdMarker)
	_ = os.Remove(task.pwdMarker)
	if err != nil {
		return
	}
	next := strings.TrimSpace(string(data))
	oldResolved, err := filepath.EvalSymlinks(old)
	if err != nil || oldResolved == "" {
		oldResolved = old
	}
	nextResolved, err := filepath.EvalSymlinks(next)
	if err != nil || nextResolved == "" || nextResolved == oldResolved {
		return
	}
	workspace, err := filepath.EvalSymlinks(s.options.CWD)
	if err != nil || workspace == "" {
		workspace = s.options.CWD
	}
	rel, err := filepath.Rel(workspace, nextResolved)
	outside := err != nil || rel == ".." || strings.HasPrefix(rel, ".."+string(filepath.Separator))
	if outside && !isolatedWorkdir(nextResolved) && workspaceContaining(task.parent, nextResolved) == nil {
		return
	}
	s.mu.Lock()
	if task.parent.Session().WorkingDirectorySelection() != selection {
		s.mu.Unlock()
		return
	}
	s.shellCWD[task.parent.ID()] = rememberedShellDirectory{selection: selection, path: nextResolved}
	s.mu.Unlock()
	if s.onDirectory != nil {
		s.onDirectory(task.parent, oldResolved, nextResolved)
	}
}
