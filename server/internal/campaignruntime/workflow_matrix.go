package campaignruntime

import (
	"time"

	"github.com/phodal/pero/server/internal/campaign"
	"go.temporal.io/sdk/temporal"
	"go.temporal.io/sdk/workflow"
)

const RetrySignal = "retry-campaign-trial"

// runMatrix drives one input matrix on the existing campaign workflow.
// Continue-as-New carries the matrix, including each original Run, so the next
// execution observes that attempt instead of ensuring it again.
func runMatrix(ctx workflow.Context, input WorkflowInput) (campaign.Progress, error) {
	matrix := *input.Matrix
	plan := input.State.Plan
	if err := workflow.SetQueryHandler(ctx, ProgressQuery, func() (campaign.Progress, error) {
		return matrixView(matrix, plan), nil
	}); err != nil {
		return matrixView(matrix, plan), err
	}
	cancel := workflow.GetSignalChannel(ctx, CancelSignal)
	retry := workflow.GetSignalChannel(ctx, RetrySignal)
	activities := workflow.WithActivityOptions(ctx, workflow.ActivityOptions{
		StartToCloseTimeout: 12 * time.Second, ScheduleToCloseTimeout: 30 * time.Second,
		RetryPolicy: &temporal.RetryPolicy{MaximumAttempts: 2},
	})
	pendingCancel := matrix.Cancelled
	for {
		if err := ctx.Err(); err != nil {
			return matrixView(matrix, plan), err
		}
		if workflow.GetInfo(ctx).GetContinueAsNewSuggested() {
			current := matrix
			input.Matrix = &current
			input.State.Plan = plan
			return matrixView(matrix, plan), workflow.NewContinueAsNewError(ctx, WorkflowName, input)
		}
		for cancel.ReceiveAsync(nil) {
			pendingCancel = true
		}
		var retries []int
		var index int
		for retry.ReceiveAsync(&index) {
			retries = append(retries, index)
		}
		var effects []campaign.MatrixEffect
		matrix, effects = matrix.Drive(pendingCancel, retries)
		if len(effects) == 0 {
			if matrix.Settled() {
				break
			}
			waitMatrix(ctx, input.PollInterval, cancel, &pendingCancel)
			continue
		}
		futures := make([]workflow.Future, len(effects))
		for i, effect := range effects {
			cmd := campaign.TrialCommand{
				CampaignID: matrix.ID, Index: effect.Index, Action: effect.Action, Operation: effect.OperationID,
			}
			futures[i] = workflow.ExecuteActivity(activities, trialActivity, cmd)
		}
		for i, effect := range effects {
			var observation campaign.Observation
			err := futures[i].Get(ctx, &observation)
			for cancel.ReceiveAsync(nil) {
				pendingCancel = true
			}
			if err != nil {
				break
			}
			if updated, recErr := matrix.Record(effect.OperationID, observation.Trial.Status, observation.Trial.Run); recErr == nil {
				matrix = updated
			}
		}
		if pendingCancel && !matrix.Cancelled {
			continue
		}
		if matrix.Settled() {
			continue
		}
		waitMatrix(ctx, input.PollInterval, cancel, &pendingCancel)
	}
	result := matrixView(matrix, plan)
	for {
		if err := workflow.ExecuteActivity(activities, finishActivity, result).Get(ctx, nil); err == nil {
			return result, nil
		}
		if workflow.GetInfo(ctx).GetContinueAsNewSuggested() {
			current := matrix
			input.Matrix = &current
			input.State.Plan = plan
			return result, workflow.NewContinueAsNewError(ctx, WorkflowName, input)
		}
		if err := workflow.Sleep(ctx, input.PollInterval); err != nil {
			return result, err
		}
	}
}

func matrixView(matrix campaign.Matrix, plan campaign.PlanRef) campaign.Progress {
	view := matrix.View()
	if plan.ID != "" {
		view.Plan.ID = plan.ID
	}
	if plan.Project != "" {
		view.Plan.Project = plan.Project
	}
	view.Plan.Digest = plan.Digest
	if plan.Mode != "" {
		view.Plan.Mode = plan.Mode
	}
	return view
}

func waitMatrix(ctx workflow.Context, delay time.Duration, cancel workflow.ReceiveChannel, pendingCancel *bool) {
	timerCtx, stop := workflow.WithCancel(ctx)
	defer stop()
	timer := workflow.NewTimer(timerCtx, delay)
	selector := workflow.NewSelector(ctx)
	selector.AddFuture(timer, func(workflow.Future) {})
	selector.AddReceive(cancel, func(ch workflow.ReceiveChannel, _ bool) {
		ch.Receive(ctx, nil)
		*pendingCancel = true
	})
	selector.Select(ctx)
}
