package scienceenv

import (
	"errors"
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
			if after.History[0].Origin != UserCell || after.History[0].Generation != 3 {
				t.Fatal("execution identity lost")
			}
		})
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
