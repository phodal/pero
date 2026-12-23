package pluginruntime

import (
	"context"
	"errors"
	"strings"
	"time"

	"github.com/phodal/pero/harness/go/claudehooks"
	"github.com/phodal/pero/harness/go/harness"
)

// asyncHookFlight tracks one detached hook from process start through note ingest.
// A later turn waits only for hooks whose process has already exited.
type asyncHookFlight struct {
	agent  *harness.Agent
	exited chan struct{}
	done   chan struct{}
}

func (app *HookApp) startAsyncHook(agent *harness.Agent, selected runnableHook, hook claudehooks.Hook, input claudehooks.Input, environment []string) error {
	parent := app.owner
	if parent == nil {
		parent = context.Background()
	}
	base, cancelBase := context.WithCancel(parent)
	ctx, cancel := base, cancelBase
	if hook.AsyncRewake {
		timeout := hook.Timeout
		if timeout <= 0 {
			timeout = 600 * time.Second
		}
		var cancelTimeout context.CancelFunc
		ctx, cancelTimeout = context.WithTimeout(base, timeout)
		cancel = func() {
			cancelTimeout()
			cancelBase()
		}
	}
	started, err := (claudehooks.Runner{Shell: app.options.Shell, Environment: environment}).StartDetached(ctx, hook, input)
	if err != nil {
		cancel()
		return err
	}
	flight := &asyncHookFlight{agent: agent, exited: make(chan struct{}), done: make(chan struct{})}
	app.mu.Lock()
	if app.closed {
		app.mu.Unlock()
		cancel()
		_ = started.Wait()
		return errors.New("plugin-runtime: async hook started after shutdown")
	}
	app.asyncCancels = append(app.asyncCancels, cancel)
	app.asyncFlights = append(app.asyncFlights, flight)
	app.calls.Add(1)
	app.mu.Unlock()
	go func() {
		defer app.forgetAsyncFlight(flight)
		defer app.calls.Done()
		defer cancel()
		finished := false
		finish := func() {
			if finished {
				return
			}
			finished = true
			close(flight.done)
		}
		defer finish()
		err := started.Wait()
		close(flight.exited)
		if app.closing() {
			return
		}
		if hook.AsyncRewake {
			if started.ExitCode(err) == 2 {
				text := strings.TrimSpace(string(started.Stderr.Bytes()))
				if text == "" {
					text = strings.TrimSpace(string(started.Stdout.Bytes()))
				}
				if text == "" {
					text = "asyncRewake hook exited 2."
				}
				_ = agent.Deliver(hookMessage("asyncRewake", text), true)
			}
			if !hook.Async {
				return
			}
		}
		decision, parseErr := claudehooks.ParseDecision(hook.Event, started.Stdout.Bytes(), started.Stderr.Bytes(), started.ExitCode(err))
		if parseErr == nil && (decision.AdditionalContext != "" || decision.SystemMessage != "") {
			text := strings.TrimSpace(decision.SystemMessage + "\n" + decision.AdditionalContext)
			app.mu.Lock()
			if app.asyncNotes == nil {
				app.asyncNotes = map[*harness.Agent][]string{}
			}
			app.asyncNotes[agent] = append(app.asyncNotes[agent], text)
			if selected.onceID != "" && hook.Once && err == nil {
				app.retireSkillHookLocked(agent, selected.onceID)
			}
			app.mu.Unlock()
		}
		// Join waits for note ingestion, not terminal output. A stalled /dev/tty
		// write must not hold the next PreStep after the hook has already exited.
		finish()
		if parseErr == nil {
			app.writeTerminal(decision.TerminalSequence)
		}
	}()
	return nil
}

func (app *HookApp) forgetAsyncFlight(flight *asyncHookFlight) {
	app.mu.Lock()
	defer app.mu.Unlock()
	for i, current := range app.asyncFlights {
		if current == flight {
			app.asyncFlights = append(app.asyncFlights[:i], app.asyncFlights[i+1:]...)
			return
		}
	}
}

func (app *HookApp) joinExitedAsyncHooks(ctx context.Context, agent *harness.Agent) error {
	if agent == nil {
		return nil
	}
	app.mu.Lock()
	flights := append([]*asyncHookFlight(nil), app.asyncFlights...)
	app.mu.Unlock()
	for _, flight := range flights {
		if flight.agent != agent {
			continue
		}
		select {
		case <-flight.exited:
			select {
			case <-flight.done:
			case <-ctx.Done():
				return ctx.Err()
			}
		default:
		}
	}
	return nil
}

func (app *HookApp) deliverAsyncNotes(input *harness.StepInput) {
	if input.Agent == nil {
		return
	}
	app.mu.Lock()
	notes := app.asyncNotes[input.Agent]
	delete(app.asyncNotes, input.Agent)
	app.mu.Unlock()
	for _, text := range notes {
		input.Messages = append(input.Messages, hookMessage("async-hook", text))
	}
}
