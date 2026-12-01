package scienceenv

import (
	"errors"
	"strings"
	"time"
)

// KernelStatus distinguishes interpreter availability from the outcome of a cell.
type KernelStatus string

const (
	KernelClosed      KernelStatus = "closed"
	KernelIdle        KernelStatus = "idle"
	KernelRunning     KernelStatus = "running"
	KernelUnavailable KernelStatus = "unavailable"
)

const idleExpired = "Kernel idle time expired. Saved cells remain; start the kernel again before running another cell."
const cellLimitReached = "Cell execution limit reached. Saved code remains; variables were discarded. Start the kernel again before running another cell."

type CellStatus string

const (
	CellRunning     CellStatus = "running"
	CellCompleted   CellStatus = "completed"
	CellFailed      CellStatus = "failed"
	CellInterrupted CellStatus = "interrupted"
	CellLimited     CellStatus = "limited"
	CellUnknown     CellStatus = "unknown"
)

// CellOrigin records who submitted code to the one session-owned interpreter.
type CellOrigin string

const (
	AgentCell CellOrigin = "agent"
	UserCell  CellOrigin = "user"
)

// NotebookOutput is the nbformat stream/error projection of a kernel result.
type NotebookOutput struct {
	Type      string   `json:"output_type"`
	Name      string   `json:"name,omitempty"`
	Text      string   `json:"text,omitempty"`
	Traceback []string `json:"traceback,omitempty"`
	EName     string   `json:"ename,omitempty"`
	EValue    string   `json:"evalue,omitempty"`
}

// Cell is a retained execution receipt. Restarting discards variables, not receipts.
type Cell struct {
	ID             int              `json:"id"`
	Origin         CellOrigin       `json:"origin"`
	Code           string           `json:"code"`
	Status         CellStatus       `json:"status"`
	Generation     int              `json:"generation"`
	Outputs        []NotebookOutput `json:"outputs"`
	ExecutionCount int              `json:"execution_count"`
	Error          string           `json:"error"`
}

// CellReceipt is stored in the existing Agent log before and after execution.
type CellReceipt struct {
	Language Language `json:"language"`
	Cell     Cell     `json:"cell"`
}

// Journal owns the observable computation transition. It performs no I/O.
// EnvironmentIdentity is the interpreter bound to the session. It is not the live kernel status.
type EnvironmentIdentity struct {
	Language    Language `json:"language"`
	Interpreter string   `json:"interpreter"`
	LockDigest  string   `json:"lock_digest,omitempty"`
}

// ArtifactNote is a replayable file receipt. The live path is not part of the note.
type ArtifactNote struct {
	Name   string `json:"name"`
	Digest string `json:"digest"`
}

// Limits are the reproducibility bounds of one session. They are not live kernel state.
type Limits struct {
	Idle time.Duration `json:"idle"`
	Cell time.Duration `json:"cell"`
}

// Replay is code, environment, artifact notes, and the session bounds. It has no kernel status.
type Replay struct {
	Environment EnvironmentIdentity
	Cells       []Cell
	Artifacts   []ArtifactNote
	Limits      Limits
}

type Journal struct {
	Status      KernelStatus
	Generation  int
	History     []Cell
	Error       string
	Environment EnvironmentIdentity
	Artifacts   []ArtifactNote
	Limits      Limits
}

// restore folds saved receipts without restoring an interpreter or replaying
// code. A missing final receipt is an unknown outcome, never a claimed failure.
func (j Journal) restore(cell Cell) Journal {
	if cell.Status == CellRunning {
		cell.Status = CellUnknown
		cell.Error = "Session stopped before a completion receipt. Variables were not restored; review file effects before rerunning."
	}
	j.History = append([]Cell(nil), j.History...)
	index := cell.ID - 1
	if index >= 0 && index < len(j.History) {
		j.History[index] = cell
	} else {
		j.History = append(j.History, cell)
	}
	j.Generation = cell.Generation
	return j
}

// expire closes an idle kernel after the caller-supplied idle duration. It
// does not read a clock and does not drop retained cells.
func (j Journal) expire(idle, limit time.Duration) Journal {
	if j.Status != KernelIdle || limit <= 0 || idle < limit {
		return j
	}
	j.Status = KernelClosed
	j.Error = idleExpired
	return j
}

// limitCell closes a running kernel once the caller-supplied elapsed time
// reaches the bound cell limit. It does not read a clock, does not drop the
// cell, and does not apply to any other journal.
func (j Journal) limitCell(elapsed time.Duration, out Output) (Journal, error) {
	if j.Status != KernelRunning || len(j.History) == 0 || j.History[len(j.History)-1].Status != CellRunning {
		return j, errors.New("no running cell has reached the execution limit")
	}
	if j.Limits.Cell <= 0 || elapsed < j.Limits.Cell {
		return j, errors.New("cell execution limit was not reached")
	}
	j.History = append([]Cell(nil), j.History...)
	cell := &j.History[len(j.History)-1]
	cell.Outputs = append([]NotebookOutput(nil), cell.Outputs...)
	if out.Stdout != "" {
		cell.Outputs = append(cell.Outputs, NotebookOutput{Type: "stream", Name: "stdout", Text: out.Stdout})
	}
	if out.Stderr != "" {
		cell.Outputs = append(cell.Outputs, NotebookOutput{Type: "stream", Name: "stderr", Text: out.Stderr})
	}
	cell.Status = CellLimited
	cell.Error = cellLimitReached
	cell.Outputs = append(cell.Outputs, NotebookOutput{Type: "error", EName: "CellLimit", EValue: cell.Error, Traceback: []string{cell.Error}})
	j.Status = KernelClosed
	j.Error = cell.Error
	j.Artifacts = append([]ArtifactNote(nil), j.Artifacts...)
	return j, nil
}

func (j Journal) begin(code string, origin CellOrigin) (Journal, error) {
	if j.Status == "running" {
		return j, errors.New("Kernel is busy; wait or interrupt the running cell")
	}
	if j.Status != "idle" {
		return j, errors.New("Start or restart the kernel before running a cell")
	}
	if j.Environment.Interpreter == "" {
		return j, errors.New("Bind the environment before running a cell")
	}
	j.History = append(append([]Cell(nil), j.History...), Cell{
		ID: len(j.History) + 1, Origin: origin, Code: code, Status: "running",
		Generation: j.Generation, ExecutionCount: len(j.History) + 1, Outputs: []NotebookOutput{},
	})
	j.Status, j.Error = "running", ""
	return j, nil
}

func (j Journal) finish(out Output, executionError error, interrupted bool) Journal {
	j.History = append([]Cell(nil), j.History...)
	cell := &j.History[len(j.History)-1]
	cell.Status = "completed"
	cell.Error = out.Error
	if out.Stdout != "" {
		cell.Outputs = append(cell.Outputs, NotebookOutput{Type: "stream", Name: "stdout", Text: out.Stdout})
	}
	if out.Stderr != "" {
		cell.Outputs = append(cell.Outputs, NotebookOutput{Type: "stream", Name: "stderr", Text: out.Stderr})
	}
	if executionError != nil {
		cell.Error = executionError.Error()
	}
	j.Status = "idle"
	if cell.Error != "" {
		cell.Status = "failed"
		cell.Outputs = append(cell.Outputs, NotebookOutput{Type: "error", EName: "ExecutionError", EValue: cell.Error, Traceback: []string{cell.Error}})
	}
	if executionError != nil {
		// The existing Kernel cancellation contract kills the process. Never
		// silently start a fresh process under a presentation of retained state.
		j.Status = "closed"
	}
	if interrupted {
		cell.Status = "interrupted"
	}
	j.Error = cell.Error
	return j
}

func (j Journal) bindEnvironment(id EnvironmentIdentity) (Journal, error) {
	if id.Language != Python && id.Language != R && id.Language != Repl {
		return j, errors.New("environment language is required")
	}
	if id.Interpreter == "" || strings.ContainsRune(id.Interpreter, 0) || len(id.Interpreter) > 4096 {
		return j, errors.New("environment interpreter is required")
	}
	if id.LockDigest != "" && !hex64(id.LockDigest) {
		return j, errors.New("environment lock digest is not sha256")
	}
	if j.Environment.Interpreter != "" && j.Environment != id {
		return j, errors.New("environment identity does not match the bound session")
	}
	j.Environment = id
	j.Artifacts = append([]ArtifactNote(nil), j.Artifacts...)
	return j, nil
}

func (j Journal) noteArtifact(note ArtifactNote) (Journal, error) {
	if note.Name == "" || len(note.Name) > 255 || strings.ContainsAny(note.Name, `/\`) || strings.ContainsRune(note.Name, 0) || !hex64(note.Digest) {
		return j, errors.New("artifact note needs a file name and sha256 digest")
	}
	for _, existing := range j.Artifacts {
		if existing == note {
			return j, nil
		}
	}
	j.Artifacts = append(append([]ArtifactNote(nil), j.Artifacts...), note)
	return j, nil
}

func (j Journal) Replay() Replay {
	return Replay{
		Environment: j.Environment,
		Cells:       append([]Cell(nil), j.History...),
		Artifacts:   append([]ArtifactNote(nil), j.Artifacts...),
		Limits:      j.Limits,
	}
}

func hex64(value string) bool {
	if len(value) != 64 {
		return false
	}
	for _, c := range value {
		if c < '0' || (c > '9' && c < 'a') || c > 'f' {
			return false
		}
	}
	return true
}
