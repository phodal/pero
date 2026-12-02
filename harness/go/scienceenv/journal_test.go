package scienceenv

import (
	"errors"
	"strings"
	"testing"
	"time"
)

func TestComputationJournal(t *testing.T) {
	for _, test := range []struct {
		name, before, after, cell string
		out                       Output
		err                       error
		interrupted, reject       bool
	}{
		{name: "complete", before: "idle", after: "idle", cell: "completed", out: Output{Stdout: "42\n"}},
		{name: "exception retains process", before: "idle", after: "idle", cell: "failed", out: Output{Error: "ValueError: sample"}},
		{name: "cancel discards state", before: "idle", after: "closed", cell: "interrupted", err: contextCanceled, interrupted: true},
		{name: "process failure", before: "idle", after: "closed", cell: "failed", err: errors.New("process exited")},
		{name: "busy", before: "running", reject: true},
		{name: "closed", before: "closed", reject: true},
	} {
		t.Run(test.name, func(t *testing.T) {
			before := Journal{Status: KernelStatus(test.before), Generation: 3}
			if test.before == "idle" {
				var bindErr error
				before, bindErr = before.bindEnvironment(EnvironmentIdentity{Language: Python, Interpreter: "python3"})
				if bindErr != nil {
					t.Fatal(bindErr)
				}
			}
			started, err := before.begin("result = 42", UserCell)
			if (err != nil) != test.reject {
				t.Fatalf("begin: %v", err)
			}
			if test.reject {
				return
			}
			after := started.finish(test.out, test.err, test.interrupted)
			if after.Status != KernelStatus(test.after) || len(after.History) != 1 || after.History[0].Status != CellStatus(test.cell) {
				t.Fatalf("receipt: %+v", after)
			}
			if before.Status != KernelStatus(test.before) || len(before.History) != 0 || started.History[0].Status != "running" {
				t.Fatal("transition mutated its input")
			}
			if after.History[0].Origin != UserCell || after.History[0].Generation != 3 || after.Environment.Interpreter != "python3" {
				t.Fatal("execution identity lost")
			}
		})
	}
	if _, err := (Journal{Status: KernelIdle}).begin("x = 1", UserCell); err == nil {
		t.Fatal("unbound environment ran a cell")
	}
}

func TestJournalIdleExpiry(t *testing.T) {
	cell := Cell{ID: 1, Code: "x = 1", Status: CellCompleted, Generation: 2}
	journal := Journal{Status: KernelIdle, Generation: 2, History: []Cell{cell}}
	for _, test := range []struct {
		name   string
		idle   time.Duration
		status KernelStatus
	}{
		{"inside the limit", time.Minute, KernelIdle},
		{"at the limit", 30 * time.Minute, KernelClosed},
		{"past the limit", time.Hour, KernelClosed},
	} {
		t.Run(test.name, func(t *testing.T) {
			after := journal.expire(test.idle, 30*time.Minute)
			if after.Status != test.status || len(after.History) != 1 || after.History[0].Code != "x = 1" {
				t.Fatalf("%+v", after)
			}
			if test.status == KernelClosed && after.Error != idleExpired {
				t.Fatal(after.Error)
			}
			if journal.Status != KernelIdle || journal.History[0].Code != cell.Code {
				t.Fatal("expiry mutated its input")
			}
			if test.status == KernelClosed {
				if _, err := after.begin("x = 2", UserCell); err == nil {
					t.Fatal("expired kernel accepted a cell")
				}
			}
		})
	}
	if busy := (Journal{Status: KernelRunning}).expire(time.Hour, time.Minute); busy.Status != KernelRunning {
		t.Fatal("a running cell expired")
	}
}

func TestJournalCellLimit(t *testing.T) {
	limits := Limits{Idle: 30 * time.Minute, Cell: 10 * time.Minute}
	cell := Cell{ID: 1, Code: "while True: pass", Status: CellRunning, Generation: 4, Outputs: []NotebookOutput{}}
	running := Journal{Status: KernelRunning, Generation: 4, History: []Cell{cell}, Limits: limits, Artifacts: []ArtifactNote{{Name: "plot.png", Digest: strings.Repeat("ab", 32)}}}
	for _, test := range []struct {
		name    string
		journal Journal
		elapsed time.Duration
		out     Output
		status  CellStatus
		wantErr bool
	}{
		{name: "at the limit", journal: running, elapsed: limits.Cell, out: Output{Stdout: "partial\n"}, status: CellLimited},
		{name: "past the limit", journal: running, elapsed: time.Hour, status: CellLimited},
		{name: "inside the limit", journal: running, elapsed: time.Minute, wantErr: true},
		{name: "idle kernel", journal: Journal{Status: KernelIdle, Limits: limits, History: []Cell{cell}}, elapsed: time.Hour, wantErr: true},
		{name: "unbound", journal: Journal{Status: KernelRunning, History: []Cell{cell}}, elapsed: time.Hour, wantErr: true},
	} {
		t.Run(test.name, func(t *testing.T) {
			other := running
			after, err := test.journal.limitCell(test.elapsed, test.out)
			if (err != nil) != test.wantErr {
				t.Fatal(err)
			}
			if test.wantErr {
				if after.Status != test.journal.Status || len(after.History) == 0 || after.History[0].Status != test.journal.History[0].Status {
					t.Fatalf("%+v", after)
				}
				return
			}
			if after.Status != KernelClosed || after.Error != cellLimitReached || after.History[0].Status != test.status || after.History[0].Code != cell.Code {
				t.Fatalf("%+v", after)
			}
			if test.out.Stdout != "" && (len(after.History[0].Outputs) < 2 || after.History[0].Outputs[0].Text != "partial\n") {
				t.Fatalf("partial output lost: %+v", after.History[0].Outputs)
			}
			replay := after.Replay()
			if replay.Limits != limits || len(replay.Cells) != 1 || replay.Cells[0].Status != CellLimited || len(replay.Artifacts) != 1 {
				t.Fatalf("%+v", replay)
			}
			if _, err := after.begin("print(1)", UserCell); err == nil {
				t.Fatal("limited kernel accepted a cell")
			}
			if other.Status != KernelRunning || other.History[0].Status != CellRunning || test.journal.History[0].Status != CellRunning {
				t.Fatal("limit applied to another journal or mutated its input")
			}
		})
	}
}

func TestReplaySeparatesCodeFromKernel(t *testing.T) {
	digest := strings.Repeat("ab", 32)
	identity := EnvironmentIdentity{Language: Python, Interpreter: "/usr/bin/python3", LockDigest: digest}
	for _, test := range []struct {
		name    string
		note    ArtifactNote
		expire  bool
		rebind  string
		wantErr bool
	}{
		{name: "retained after close", note: ArtifactNote{Name: "plot.png", Digest: digest}, expire: true},
		{name: "same environment", note: ArtifactNote{Name: "plot.png", Digest: digest}, rebind: "/usr/bin/python3"},
		{name: "different environment", note: ArtifactNote{Name: "plot.png", Digest: digest}, rebind: "/other/python3", wantErr: true},
		{name: "unnamed artifact", note: ArtifactNote{Digest: digest}, wantErr: true},
	} {
		t.Run(test.name, func(t *testing.T) {
			bound, err := (Journal{Status: KernelIdle, Generation: 1}).bindEnvironment(identity)
			if err != nil {
				t.Fatal(err)
			}
			started, err := bound.begin("print(1)", UserCell)
			if err != nil {
				t.Fatal(err)
			}
			finished := started.finish(Output{Stdout: "1\n"}, nil, false)
			noted, err := finished.noteArtifact(test.note)
			if (err != nil) != test.wantErr && test.rebind == "" {
				t.Fatal(err)
			}
			if test.wantErr && test.rebind == "" {
				return
			}
			live := noted
			if test.expire {
				live = noted.expire(time.Hour, 30*time.Minute)
			}
			replay := live.Replay()
			if replay.Environment != identity || len(replay.Cells) != 1 || replay.Cells[0].Code != "print(1)" || len(replay.Artifacts) != 1 || replay.Artifacts[0] != test.note {
				t.Fatalf("%+v", replay)
			}
			if live.Status == KernelRunning {
				t.Fatal("replay included a live running kernel")
			}
			if test.rebind == "" {
				return
			}
			_, err = bound.bindEnvironment(EnvironmentIdentity{Language: Python, Interpreter: test.rebind, LockDigest: digest})
			if (err != nil) != test.wantErr {
				t.Fatal(err)
			}
		})
	}
}

var contextCanceled = errors.New("context canceled; its state was discarded")

func TestJournalReceiptRecovery(t *testing.T) {
	for _, test := range []struct {
		name     string
		receipts []Cell
		status   CellStatus
	}{
		{"unfinished", []Cell{{ID: 1, Status: CellRunning, Generation: 1}}, CellUnknown},
		{"completed replaces input", []Cell{{ID: 1, Status: CellRunning, Generation: 1}, {ID: 1, Status: CellCompleted, Generation: 1}}, CellCompleted},
		{"failure replaces input", []Cell{{ID: 1, Status: CellRunning, Generation: 1}, {ID: 1, Status: CellFailed, Generation: 1}}, CellFailed},
	} {
		t.Run(test.name, func(t *testing.T) {
			journal := Journal{Status: KernelClosed}
			for _, receipt := range test.receipts {
				journal = journal.restore(receipt)
			}
			if journal.Status != KernelClosed || len(journal.History) != 1 || journal.History[0].Status != test.status {
				t.Fatalf("restored outcome: %+v", journal)
			}
			if test.receipts[0].Status != CellRunning {
				t.Fatal("restoring a receipt mutated it")
			}
		})
	}
}
