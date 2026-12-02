package campaignruntime

import (
	"errors"
	"strings"
	"testing"
	"time"

	"github.com/phodal/pero/server/internal/campaign"
	"github.com/phodal/pero/server/internal/runref"
	"go.temporal.io/sdk/activity"
	"go.temporal.io/sdk/converter"
	"go.temporal.io/sdk/testsuite"
	"go.temporal.io/sdk/workflow"
)

func TestContinueAsNewKeepsOriginalRun(t *testing.T) {
	ref := runref.Ref{TaskID: "task", RunID: "original", Generation: 3}
	state := campaign.Start(campaign.PlanRef{ID: "campaign", TrialCount: 1})
	operation := state.Command().OperationID()
	state.Record(campaign.Trial{OperationID: operation, Run: &ref, Status: campaign.Running})

	var suite testsuite.WorkflowTestSuite
	before := suite.NewTestWorkflowEnvironment()
	before.RegisterWorkflowWithOptions(Workflow, workflow.RegisterOptions{Name: WorkflowName})
	before.SetContinueAsNewSuggested(true)
	before.ExecuteWorkflow(WorkflowName, WorkflowInput{State: state, PollInterval: time.Second})
	var next *workflow.ContinueAsNewError
	if err := before.GetWorkflowError(); !errors.As(err, &next) {
		t.Fatalf("expected Continue-as-New: %v", err)
	}
	var input WorkflowInput
	if err := converter.GetDefaultDataConverter().FromPayloads(next.Input, &input); err != nil {
		t.Fatal(err)
	}
	if trial := input.State.Trials[0]; trial.Run == nil || *trial.Run != ref || trial.OperationID != operation || input.State.Phase != campaign.Waiting {
		t.Fatalf("original execution lost across rollover: %+v", input.State)
	}

	after := suite.NewTestWorkflowEnvironment()
	after.RegisterActivityWithOptions(func(cmd campaign.TrialCommand) (campaign.Observation, error) {
		if cmd.Action != campaign.Observe || cmd.OperationID() != operation {
			return campaign.Observation{}, errors.New("rollover must observe the original execution")
		}
		return campaign.Observation{Trial: campaign.Trial{OperationID: operation, Run: &ref, Status: campaign.Succeeded}}, nil
	}, activity.RegisterOptions{Name: trialActivity})
	after.RegisterActivityWithOptions(func(campaign.Progress) error { return nil }, activity.RegisterOptions{Name: finishActivity})
	after.SetTestTimeout(5 * time.Second)
	after.ExecuteWorkflow(Workflow, input)
	var result campaign.Progress
	if err := after.GetWorkflowResult(&result); err != nil {
		t.Fatal(err)
	}
	if result.Outcome != campaign.ExecutionCompleted || result.Trials[0].Run == nil || *result.Trials[0].Run != ref {
		t.Fatalf("rollover did not finish the original execution: %+v", result)
	}
}

func TestCancelDuringFinalVerification(t *testing.T) {
	state := campaign.Start(campaign.PlanRef{ID: "campaign", TrialCount: 2, Mode: campaign.ReviewedPyBaMM})
	state.Current = 1
	state.Record(campaign.Trial{OperationID: state.Command().OperationID(), Status: campaign.Succeeded})
	evidence := campaign.ReviewedEvidence{Evidence: campaign.Evidence{Verification: campaign.Verification{Status: "consistent"}}}

	var suite testsuite.WorkflowTestSuite
	env := suite.NewTestWorkflowEnvironment()
	env.RegisterActivityWithOptions(func(campaign.TrialCommand) (campaign.ReviewedEvidence, error) {
		return evidence, nil
	}, activity.RegisterOptions{Name: verifyActivity})
	env.RegisterActivityWithOptions(func(campaign.Progress) error { return nil }, activity.RegisterOptions{Name: finishActivity})
	env.OnActivity(verifyActivity, state.Command()).After(2*time.Second).Return(evidence, nil)
	env.RegisterDelayedCallback(func() { env.SignalWorkflow(CancelSignal, nil) }, time.Second)
	env.ExecuteWorkflow(Workflow, WorkflowInput{State: state, PollInterval: time.Second})

	var result campaign.Progress
	if err := env.GetWorkflowResult(&result); err != nil {
		t.Fatal(err)
	}
	if result.Outcome != campaign.CampaignCancelled || len(result.Evidence) != 1 || result.Trials[1].Status != campaign.Succeeded {
		t.Fatalf("cancel did not preserve final execution and evidence: %+v", result)
	}
}

func TestMatrixRestartObservesTheOriginalAttempt(t *testing.T) {
	digest := strings.Repeat("ab", 32)
	matrix, err := campaign.OpenMatrix("campaign", "lab", []string{digest}, 1)
	if err != nil {
		t.Fatal(err)
	}
	queued, effects := matrix.Drive(false, nil)
	ref := runref.Ref{TaskID: "task", RunID: "original", Generation: 3}
	matrix, err = queued.Record(effects[0].OperationID, campaign.Running, &ref)
	if err != nil {
		t.Fatal(err)
	}
	operation := matrix.Slots[0].Attempts[0].OperationID
	input := WorkflowInput{State: campaign.Progress{Plan: campaign.PlanRef{ID: "campaign", Project: "lab", Digest: "plan", Mode: campaign.InputMatrix}}, Matrix: &matrix, PollInterval: time.Second}

	var suite testsuite.WorkflowTestSuite
	before := suite.NewTestWorkflowEnvironment()
	before.RegisterWorkflowWithOptions(Workflow, workflow.RegisterOptions{Name: WorkflowName})
	before.SetContinueAsNewSuggested(true)
	before.ExecuteWorkflow(WorkflowName, input)
	var next *workflow.ContinueAsNewError
	if err := before.GetWorkflowError(); !errors.As(err, &next) {
		t.Fatalf("expected Continue-as-New: %v", err)
	}
	var continued WorkflowInput
	if err := converter.GetDefaultDataConverter().FromPayloads(next.Input, &continued); err != nil {
		t.Fatal(err)
	}
	if continued.Matrix == nil || continued.Matrix.Slots[0].Attempts[0].Run == nil || *continued.Matrix.Slots[0].Attempts[0].Run != ref || continued.Matrix.Slots[0].Attempts[0].OperationID != operation {
		t.Fatalf("original matrix attempt lost across rollover: %+v", continued.Matrix)
	}

	after := suite.NewTestWorkflowEnvironment()
	after.RegisterActivityWithOptions(func(cmd campaign.TrialCommand) (campaign.Observation, error) {
		if cmd.Action != campaign.Observe || cmd.OperationID() != operation {
			return campaign.Observation{}, errors.New("restart dispatched a second computation")
		}
		return campaign.Observation{Trial: campaign.Trial{OperationID: operation, Run: &ref, Status: campaign.Succeeded}}, nil
	}, activity.RegisterOptions{Name: trialActivity})
	after.RegisterActivityWithOptions(func(campaign.Progress) error { return nil }, activity.RegisterOptions{Name: finishActivity})
	after.SetTestTimeout(5 * time.Second)
	after.ExecuteWorkflow(Workflow, continued)
	var result campaign.Progress
	if err := after.GetWorkflowResult(&result); err != nil {
		t.Fatal(err)
	}
	if result.Outcome != campaign.ExecutionCompleted || result.Trials[0].Run == nil || *result.Trials[0].Run != ref || result.Matrix == nil || result.Matrix.Slots[0].Attempts[0].Status != campaign.Succeeded {
		t.Fatalf("rollover did not finish the original matrix attempt: %+v", result)
	}
}

func TestMatrixRetryKeepsTheFailedAttempt(t *testing.T) {
	digest := strings.Repeat("ab", 32)
	other := strings.Repeat("cd", 32)
	matrix, err := campaign.OpenMatrix("campaign", "lab", []string{digest, other}, 2)
	if err != nil {
		t.Fatal(err)
	}
	first := matrix.Slots[0].Attempts[0].OperationID
	second := matrix.Slots[1].Attempts[0].OperationID
	retryID := matrix.ID + "-input-1-attempt-2"
	ref := runref.Ref{TaskID: "task", RunID: "first", Generation: 1}
	otherRef := runref.Ref{TaskID: "task", RunID: "second", Generation: 1}
	retryRef := runref.Ref{TaskID: "task", RunID: "retry", Generation: 1}
	var suite testsuite.WorkflowTestSuite
	env := suite.NewTestWorkflowEnvironment()
	env.RegisterActivityWithOptions(func(cmd campaign.TrialCommand) (campaign.Observation, error) {
		switch cmd.OperationID() {
		case first:
			env.SignalWorkflow(RetrySignal, 0)
			return campaign.Observation{Trial: campaign.Trial{OperationID: first, Run: &ref, Status: campaign.Failed}}, nil
		case second:
			if cmd.Action != campaign.Ensure {
				return campaign.Observation{}, errors.New("completed trial was dispatched again")
			}
			return campaign.Observation{Trial: campaign.Trial{OperationID: second, Run: &otherRef, Status: campaign.Succeeded}}, nil
		case retryID:
			if cmd.Action != campaign.Ensure {
				return campaign.Observation{}, errors.New("retry did not use a new attempt")
			}
			return campaign.Observation{Trial: campaign.Trial{OperationID: retryID, Run: &retryRef, Status: campaign.Succeeded}}, nil
		default:
			return campaign.Observation{}, errors.New("unexpected computation " + cmd.OperationID())
		}
	}, activity.RegisterOptions{Name: trialActivity})
	env.RegisterActivityWithOptions(func(campaign.Progress) error { return nil }, activity.RegisterOptions{Name: finishActivity})
	env.SetTestTimeout(5 * time.Second)
	env.ExecuteWorkflow(Workflow, WorkflowInput{Matrix: &matrix, PollInterval: time.Second, State: campaign.Progress{Plan: campaign.PlanRef{ID: "campaign", Mode: campaign.InputMatrix}}})
	var result campaign.Progress
	if err := env.GetWorkflowResult(&result); err != nil {
		t.Fatal(err)
	}
	slot := result.Matrix.Slots[0]
	if result.Outcome != campaign.ExecutionCompleted || result.Plan.TrialCount != 2 || len(slot.Attempts) != 2 || slot.Attempts[0].Status != campaign.Failed || slot.Attempts[1].Status != campaign.Succeeded || result.Matrix.Slots[1].Attempts[0].Status != campaign.Succeeded {
		t.Fatalf("failed attempt was not kept beside its retry: %+v", result.Matrix)
	}
}
