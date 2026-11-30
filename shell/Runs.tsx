import { Scroll, signal, View } from 'nsh';
import type { AppHost, Artifact, ArtifactFile, Run, RunDraft, Task, Worker } from './app-host';
import { Action, DetailsSheet, DetailValue, Field, ios, Label, MoreMenu } from './ui';

const fields = [
  ['title', 'Run title'],
  ['prompt', 'Research prompt'],
  ['acceptance', 'Acceptance criteria'],
  ['workspaceKey', 'Worker workspace'],
  ['agentId', 'Worker agent'],
] as const;
type Fields = Pick<RunDraft, typeof fields[number][0]>;
const empty: Fields = { title: '', prompt: '', acceptance: '', workspaceKey: '', agentId: '' };

export function Runs(props: {
  host: AppHost; project: string; visible: boolean;
  tasks?: readonly Task[]; listError: string; listLoading: boolean;
  task?: Task; selectTask: (task?: Task) => void; refreshTasks: () => Promise<void>;
  refreshTask: () => Promise<void>; taskLoading: boolean; taskError: string;
}) {
  const form = signal(false);
  const input = signal(empty);
  const workers = signal<Worker[]>();
  const worker = signal<Worker>();
  const submitting = signal(false);
  const error = signal('');
  let requestId: string | undefined;

  async function openForm() {
    form.set(true);
    error.set('');
    try {
      workers.set(await props.host.workers(props.project));
    } catch (err) {
      error.set(err instanceof Error ? err.message : 'Could not load workers.');
    }
  }

  function selectWorker(machine: Worker) {
    worker.set(machine);
    const placement = (machine.available_capabilities ?? machine.capabilities ?? [])
      .find(capability => capability.project_id === props.project);
    input.update(draft => ({ ...draft, workspaceKey: placement?.workspace_key ?? '', agentId: placement?.agent_id ?? '' }));
  }

  async function dispatch() {
    if (!worker() || submitting()) return;
    submitting.set(true);
    error.set('');
    requestId ??= crypto.randomUUID();
    try {
      const draft = input();
      const receipt = await props.host.dispatch(props.project, { ...draft, workerId: worker()!.id, requestId });
      props.selectTask({
        id: receipt.taskId, project_id: props.project, title: draft.title, state: receipt.status,
        run: { id: receipt.runId, generation: receipt.generation, status: receipt.status, summary: '' },
      });
      requestId = undefined;
      input.set(empty);
      worker.set(undefined);
      form.set(false);
      void props.refreshTasks();
    } catch (err) {
      error.set(err instanceof Error ? 'Could not confirm dispatch (' + err.message + ').' : 'Could not confirm dispatch.');
    } finally {
      submitting.set(false);
    }
  }

  const close = () => {
    if (form()) form.set(false);
    else props.selectTask(undefined);
  };

  return <If when={props.visible}>
    <Scroll keyboardDismissMode="interactive" style={{ flex: 1 }}>
      <View style={{ padding: 16, gap: 12 }}>
        <If when={!ios || form() || !props.task}>
          <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
            <Label text={form() ? 'Dispatch research run' : 'Research runs'} size={18} bold />
            <If when={form() || props.task} else={<Action text="New run" primary onPress={openForm} />}>
              <Action text="Back to runs" onPress={close} disabled={submitting()} />
            </If>
          </View>
        </If>
        <If when={form()} else={
          <If when={props.task} else={
            <>
              <Action text={props.listLoading ? 'Refreshing…' : 'Refresh runs'} disabled={props.listLoading}
                onPress={props.refreshTasks} />
              <If when={props.listError}><Label text={props.listError} tone="error" /></If>
              <If when={props.tasks && !props.tasks.some(item => item.current_run_id)}>
                <Label text="No runs in this project yet." tone="muted" />
              </If>
              <Each of={props.tasks?.filter(item => item.current_run_id)} key={(item) => item.id}>{(item) =>
                <Action text={item().title} onPress={() => props.selectTask(item())} />
              }</Each>
            </>
          }>{(selected) =>
            <>
              <If when={!ios || !selected().run}>
                <If when={ios}><Action text="‹ Runs" accessibilityLabel="Back to runs" plain onPress={close} /></If>
                <Label text={selected().title} bold />
              </If>
              <If when={selected().run}>{(run) =>
                <Each of={[run()]} key={(value) => value.id}>{(value) =>
                  <RunDetails run={value()} title={selected().title} back={close} host={props.host} refreshTask={props.refreshTask} />
                }</Each>
              }</If>
              <If when={props.taskError}>
                <Label text={props.taskError} tone="error" />
                <Action text="Retry run details" disabled={props.taskLoading} onPress={props.refreshTask} />
              </If>
              <If when={props.taskLoading}><Label text="Loading run…" tone="muted" /></If>
              <If when={!selected().run && !props.taskLoading && !props.taskError}>
                <Label text="This task has no run yet." tone="muted" />
              </If>
            </>
          }</If>
        }>
          <View style={{ gap: 12, maxWidth: 680 }}>
            <Label text="Execution machine" bold />
            <If when={!workers() && !error()}><Label text="Loading machines…" tone="muted" /></If>
            <If when={workers()?.length === 0}><Label text="No enabled machines are registered for this project." tone="muted" /></If>
            <Each of={workers()} key={(machine) => machine.id}>{(machine) =>
              <Action text={machine().name} selected={worker()?.id === machine().id} onPress={() => selectWorker(machine())}
                disabled={submitting()} />
            }</Each>
            <Action text="Refresh machines" onPress={openForm} disabled={submitting()} />
            <Each of={fields}>{(field) =>
              <Field name={field()[1]} value={input()[field()[0]]} multiline={field()[0] === 'prompt' || field()[0] === 'acceptance'}
                set={value => input.update(current => ({ ...current, [field()[0]]: value }))} />
            }</Each>
            <If when={error()}><Label text={error()} tone="error" /></If>
            <Action text={submitting() ? 'Dispatching…' : 'Dispatch run'} primary onPress={dispatch}
              disabled={submitting() || !worker() || fields.some(([key]) => !input()[key].trim())} />
          </View>
        </If>
      </View>
    </Scroll>
  </If>;
}

function RunDetails(props: { run: Run; title: string; back: () => void; host: AppHost; refreshTask: () => Promise<void> }) {
  const artifacts = signal<Artifact[]>();
  const details = signal(false);
  const loading = signal(false);
  const error = signal('');
  const preview = signal<{ path: string; body: string }>();
  const reading = signal(false);
  const previewError = signal('');

  async function refresh() {
    if (loading()) return;
    loading.set(true);
    error.set('');
    try {
      artifacts.set(await props.host.artifacts(props.run.id));
    } catch (err) {
      error.set(err instanceof Error ? err.message : 'Could not load artifacts.');
    } finally {
      loading.set(false);
    }
  }
  void refresh();

  function refreshRun() {
    void props.refreshTask();
    void refresh();
  }

  async function open(artifact: Artifact, file: ArtifactFile) {
    if (reading()) return;
    reading.set(true);
    previewError.set('');
    try {
      preview.set({ path: file.path, body: await props.host.readArtifact(props.run.id, artifact, file) });
    } catch (err) {
      previewError.set(err instanceof Error ? err.message : 'Could not open artifact.');
    } finally {
      reading.set(false);
    }
  }

  return <View style={{ gap: 12 }}>
    <If when={ios}>
      <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', marginHorizontal: -12 }}>
        <Action text="‹ Runs" accessibilityLabel="Back to runs" plain onPress={props.back} />
        <MoreMenu label="Run actions" items={[
          { id: 'details', label: 'Run details', icon: 'info.circle' },
          { id: 'refresh', label: 'Refresh run and artifacts', icon: 'arrow.clockwise', disabled: loading() },
        ]} select={id => { if (id === 'details') details.set(true); else refreshRun(); }} />
      </View>
      <Label text={props.title} size={22} bold />
      <DetailsSheet title="Run details" open={details()} close={() => details.set(false)}>
        <DetailValue label="Run ID" value={props.run.id} />
        <Each of={artifacts()} key={(artifact) => artifact.id}>{(artifact) =>
          <View style={{ gap: 16 }}>
            <Each of={artifact().files} key={(file) => file.id}>{(file) =>
              <DetailValue label={`${file().path} · SHA-256`} value={file().sha256.replace(/^sha256:/, '')} />
            }</Each>
          </View>
        }</Each>
      </DetailsSheet>
    </If>
    <Label text={props.run.status} bold />
    <If when={!ios}><Label text={props.run.id} tone="muted" size={12} /></If>
    <If when={props.run.summary}><Label text={props.run.summary} /></If>
    <If when={!ios || error()}>
      <Action text={loading() ? 'Refreshing…' : 'Refresh run and artifacts'} disabled={loading()} onPress={refreshRun} />
    </If>
    <Label text="Artifacts" size={18} bold />
    <If when={error()}><Label text={error()} tone="error" /></If>
    <If when={artifacts()?.length === 0}><Label text="No artifacts have been published for this run." tone="muted" /></If>
    <Each of={artifacts()} key={(value) => value.id}>{(artifact) =>
      <View style={{ gap: 8 }}>
        <Label text={[artifact().phase, artifact().outcome].filter(Boolean).join(' · ')} bold />
        <Each of={artifact().files} key={(file) => file.id}>{(file) =>
          <View style={{ gap: 4 }}>
            <If when={file().bytes <= 64 * 1024 && /\.(txt|md|json|csv|tsv|log)$/i.test(file().path)}
              else={<Label text={file().path} />}>
              <Action text={file().path} disabled={reading()} onPress={() => open(artifact(), file())} />
            </If>
            <If when={!ios}><Label text={file().sha256} tone="muted" size={12} /></If>
          </View>
        }</Each>
      </View>
    }</Each>
    <If when={previewError()}><Label text={previewError()} tone="error" /></If>
    <If when={preview()}>{(file) =>
      <View style={{ gap: 8 }}>
        <Label text={file().path} bold />
        <View selectable><Label text={file().body} /></View>
        <Action text="Close artifact" onPress={() => preview.set(undefined)} />
      </View>
    }</If>
  </View>;
}
