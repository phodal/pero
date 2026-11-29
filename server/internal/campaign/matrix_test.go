package campaign

import (
	"strings"
	"testing"

	"github.com/phodal/pero/server/internal/runref"
)

func TestInputMatrix(t *testing.T) {
	digest := strings.Repeat("ab", 32)
	other := strings.Repeat("cd", 32)
	ref := &runref.Ref{TaskID: "task", RunID: "run", Generation: 1}
	for _, test := range []struct {
		name    string
		inputs  int
		flight  int
		id      string
		bad     bool
		cancel  bool
		retry   int
		record  TrialStatus
		wantFly int
		wantDen int
	}{
		{name: "two of three", inputs: 3, flight: 2, id: "batch", wantFly: 2, wantDen: 3},
		{name: "full slot", inputs: 2, flight: 2, id: "batch", wantFly: 2, wantDen: 2},
		{name: "empty", inputs: 0, flight: 1, id: "batch", bad: true},
		{name: "too many", inputs: 33, flight: 1, id: "batch", bad: true},
		{name: "zero flight", inputs: 1, flight: 0, id: "batch", bad: true},
		{name: "five flight", inputs: 1, flight: 5, id: "batch", bad: true},
		{name: "missing id", inputs: 1, flight: 1, bad: true},
	} {
		t.Run(test.name, func(t *testing.T) {
			digests := make([]string, test.inputs)
			for i := range digests {
				digests[i] = digest
			}
			opened, err := OpenMatrix(test.id, "lab", digests, test.flight)
			if test.bad {
				if err == nil {
					t.Fatal("opened an invalid matrix")
				}
				return
			}
			if err != nil {
				t.Fatal(err)
			}
			stepped, effects := opened.Step()
			if len(effects) != test.wantFly || stepped.Denominator() != test.wantDen || opened.Slots[0].Attempts[0].Status != NotStarted {
				t.Fatalf("step %d effects, denominator %d, original %s", len(effects), stepped.Denominator(), opened.Slots[0].Attempts[0].Status)
			}
			if test.name != "two of three" {
				return
			}
			running, err := stepped.Record(effects[0].OperationID, Running, ref)
			if err != nil || running.Slots[0].Attempts[0].Run.RunID != "run" {
				t.Fatal(err)
			}
			failed, err := running.Record(effects[1].OperationID, Failed, ref)
			if err != nil {
				t.Fatal(err)
			}
			if _, err := failed.Record("missing", Failed, nil); err == nil {
				t.Fatal("unknown operation was recorded")
			}
			retried, err := failed.Retry(1)
			if err != nil || len(retried.Slots[1].Attempts) != 2 || retried.Slots[1].Attempts[0].Status != Failed || retried.Denominator() != 3 {
				t.Fatalf("retry %+v %v", retried.Slots[1], err)
			}
			if _, err := retried.Retry(0); err == nil {
				t.Fatal("a running trial was retried")
			}
			again, more := retried.Step()
			if len(more) != 1 || again.Slots[1].Attempts[1].Status != Queued || again.Slots[2].Attempts[0].Status != NotStarted {
				t.Fatalf("selective queue %+v", again.Slots)
			}
			reconcile, err := again.Record(again.Slots[2].Attempts[0].OperationID, Reconcile, nil)
			if err != nil {
				t.Fatal(err)
			}
			// The third input is still not started; force it into reconcile by recording after a direct status is not possible.
			// Queue it by finishing the occupied slots first.
			quiet, err := reconcile.Record(reconcile.Slots[0].Attempts[0].OperationID, Succeeded, ref)
			if err != nil {
				t.Fatal(err)
			}
			quiet, err = quiet.Record(quiet.Slots[1].Attempts[1].OperationID, Cancelled, nil)
			if err != nil {
				t.Fatal(err)
			}
			queued, _ := quiet.Step()
			missing, err := queued.Record(queued.Slots[2].Attempts[0].OperationID, Reconcile, nil)
			if err != nil || !occupies(Reconcile) || missing.Slots[2].Attempts[0].Status != Reconcile {
				t.Fatal(err)
			}
			cancelled, stops := missing.RequestCancel()
			if !cancelled.Cancelled || cancelled.Slots[2].Attempts[0].Status != Reconcile || len(stops) != 0 {
				t.Fatalf("reconcile must stay visible: %+v %d", cancelled.Slots[2], len(stops))
			}
			if _, err := cancelled.Retry(1); err == nil {
				t.Fatal("cancelled matrix retried")
			}
			fresh, _ := OpenMatrix("batch", "lab", []string{digest, other}, 1)
			one, _ := fresh.Step()
			stopped, stops := one.RequestCancel()
			if len(stops) != 1 || stops[0].Action != Cancel || stopped.Slots[0].Attempts[0].Status != Stopping || stopped.Slots[1].Attempts[0].Status != Cancelled {
				t.Fatalf("cancel %+v %+v", stopped.Slots, stops)
			}
			if fresh.Slots[0].Attempts[0].Status != NotStarted {
				t.Fatal("cancel mutated its input")
			}
		})
	}
	if _, err := OpenMatrix("batch", "lab", []string{"not-a-digest"}, 1); err == nil {
		t.Fatal("short digest opened")
	}
	opened, err := OpenMatrix("batch", "lab", []string{digest, other}, 1)
	if err != nil {
		t.Fatal(err)
	}
	queued, effects := opened.Drive(false, nil)
	if len(effects) != 1 || effects[0].Action != Ensure || opened.Slots[0].Attempts[0].Status != NotStarted {
		t.Fatalf("drive mutated the input or queued both: %+v", effects)
	}
	running, err := queued.Record(effects[0].OperationID, Running, ref)
	if err != nil {
		t.Fatal(err)
	}
	again, effects := running.Drive(false, nil)
	if len(effects) != 1 || effects[0].Action != Observe || effects[0].OperationID != running.Slots[0].Attempts[0].OperationID || again.Slots[1].Attempts[0].Status != NotStarted || again.Slots[0].Attempts[0].Run == nil {
		t.Fatalf("known run was ensured again: %+v", effects)
	}
	failed, err := running.Record(running.Slots[0].Attempts[0].OperationID, Failed, ref)
	if err != nil {
		t.Fatal(err)
	}
	retried, effects := failed.Drive(false, []int{0, 1})
	if len(retried.Slots[0].Attempts) != 2 || retried.Slots[0].Attempts[0].Status != Failed || len(effects) != 1 || effects[0].Action != Ensure || effects[0].Attempt != 2 {
		t.Fatalf("selective retry %+v %+v", retried.Slots[0], effects)
	}
	if retried.Denominator() != 2 || retried.Slots[1].Attempts[0].Status != NotStarted {
		t.Fatalf("retry changed the denominator: %+v", retried.Slots)
	}
	succeeded, err := retried.Record(effects[0].OperationID, Succeeded, ref)
	if err != nil {
		t.Fatal(err)
	}
	quiet, _ := succeeded.Drive(false, nil)
	held, err := quiet.Record(quiet.Slots[1].Attempts[0].OperationID, Reconcile, ref)
	if err != nil {
		t.Fatal(err)
	}
	visible, stops := held.Drive(true, []int{0})
	if visible.Slots[1].Attempts[0].Status != Reconcile || len(visible.Slots[0].Attempts) != 2 || visible.Slots[0].Attempts[0].Status != Failed {
		t.Fatalf("reconcile or the failed attempt disappeared: %+v", visible.Slots)
	}
	if len(stops) != 1 || stops[0].Action != Observe || visible.Settled() {
		t.Fatalf("reconcile was not kept in flight: %+v %v", stops, visible.View())
	}
}
