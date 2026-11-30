import { Scroll, signal, View } from 'nsh';
import {
  retainedObserveCursor, taskFromDispatch, taskFromRun, type AppHost, type Artifact, type ArtifactFile,
  type Detail, type Run, type RunDraft, type RunObservation, type Task, type Worker,
} from './app-host';
import { PaperReader, type PaperSource } from './PaperReader';
import { paperDocument } from './reader/document';
import { Action, DetailsSheet, DetailValue, Field, ios, Label, MoreMenu, NameStatusRow } from './ui';
import { artifactFileName, viewerDesktopReason, viewerDocument, viewerKind, viewerOpensInShell } from './viewer';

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
  detail?: Detail; selectTask: (task?: Task) => void; refreshTasks: () => Promise<void>;
  refreshTask: () => Promise<void>; taskLoading: boolean; taskError: string;
  wide: boolean; viewer?: PaperSource; setViewer: (source: PaperSource | undefined) => void;
}) {
  const form = signal<'create' | 'existing' | ''>('');
  const input = signal(empty);
  const workers = signal<Worker[]>();
  const worker = signal<Worker>();
  const submitting = signal(false);
  const acting = signal(false);
  const error = signal('');
  const actionError = signal('');
  let requestId: string | undefined;
  let cancelRequestId: string | undefined;
  let releaseRequestId: string | undefined;

  async function openForm(mode: 'create' | 'existing') {
    if (form() !== mode) requestId = undefined;
    form.set(mode);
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
      if (form() === 'existing') {
        const task = props.detail?.task;
        if (!task) {
          error.set('Select a task to dispatch.');
          return;
        }
        show(taskFromRun(task, await props.host.dispatchTask(task.id, worker()!.id, requestId)));
      } else {
        const draft = input();
        show(taskFromDispatch(draft, await props.host.dispatch(props.project, {
          ...draft, workerId: worker()!.id, requestId,
        })));
        input.set(empty);
      }
      requestId = undefined;
      worker.set(undefined);
      form.set('');
      void props.refreshTasks();
    } catch (err) {
      error.set(err instanceof Error ? 'Could not confirm dispatch (' + err.message + ').' : 'Could not confirm dispatch.');
    } finally {
      submitting.set(false);
    }
  }

  async function cancelTask() {
    const task = props.detail?.task;
    if (!task || acting()) return;
    acting.set(true);
    actionError.set('');
    cancelRequestId ??= crypto.randomUUID();
    try {
      show(taskFromRun(task, await props.host.cancelTask(task.id, cancelRequestId)));
      cancelRequestId = undefined;
      void props.refreshTasks();
    } catch (err) {
      actionError.set(err instanceof Error ? err.message : 'Could not cancel the run.');
    } finally {
      acting.set(false);
    }
  }

  async function releaseTask() {
    const task = props.detail?.task;
    if (!task || acting()) return;
    acting.set(true);
    actionError.set('');
    releaseRequestId ??= crypto.randomUUID();
    try {
      show(await props.host.releaseTask(task.id, releaseRequestId));
      releaseRequestId = undefined;
      void props.refreshTasks();
    } catch (err) {
      actionError.set(err instanceof Error ? err.message : 'Could not release the task.');
    } finally {
      acting.set(false);
    }
  }

  function show(task?: Task) {
    props.setViewer(undefined);
    props.selectTask(task);
  }

  const close = () => {
    if (form()) form.set('');
    else {
      actionError.set('');
      show(undefined);
    }
  };

  const split = () => props.wide && props.viewer;

  return <If when={props.visible}>
    <If when={props.viewer && !props.wide}>
      <PaperReader source={props.viewer!} back={() => props.setViewer(undefined)}
        backLabel="‹ Artifacts" closeLabel="Close file" />
    </If>
    <If when={!props.viewer || props.wide}>
    <View style={{ flex: 1, flexDirection: split() ? 'row' : 'column', minHeight: 0 }}>
    <Scroll keyboardDismissMode="interactive" style={{ flex: 1 }}>
      <View style={{ padding: 16, gap: 12 }}>
        <If when={!ios || form() || !props.detail}>
          <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
            <Label text={form() === 'existing' ? 'Dispatch this task' : form() ? 'Dispatch research run' : 'Research runs'} size={18} bold />
            <If when={form() || props.detail} else={<Action text="New run" primary onPress={() => openForm('create')} />}>
              <Action text="Back to runs" onPress={close} disabled={submitting()} />
            </If>
          </View>
        </If>
        <If when={form()} else={
          <If when={props.detail} else={
            <>
              <Action text={props.listLoading ? 'Refreshing…' : 'Refresh runs'} disabled={props.listLoading}
                onPress={props.refreshTasks} />
              <If when={props.listError}><Label text={props.listError} tone="error" /></If>
              <If when={props.tasks?.length === 0}>
                <Label text="No tasks in this project yet." tone="muted" />
              </If>
              <Each of={props.tasks} key={(item) => item.id}>{(item) =>
                <NameStatusRow name={item().title} status={item().run?.status ?? item().state}
                  onPress={() => show(item())} />
              }</Each>
            </>
          }>{(selected) =>
            <>
              <If when={!ios || !selected().run}>
                <If when={ios}>
                  <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', marginHorizontal: -12 }}>
                    <Action text="‹ Runs" accessibilityLabel="Back to runs" plain onPress={close} />
                    <If when={!selected().run}>
                      <MoreMenu label="Task actions" items={[
                        { id: 'dispatch', label: 'Dispatch this task', icon: 'paperplane' },
                        { id: 'release', label: 'Release claim', icon: 'person.crop.circle.badge.minus', disabled: acting() },
                      ]} select={id => { if (id === 'dispatch') openForm('existing'); else releaseTask(); }} />
                    </If>
                  </View>
                </If>
                <Label text={selected().task.title} bold />
              </If>
              <If when={selected().run}>{(run) =>
                <Each of={[run()]} key={(value) => value.id}>{(value) =>
                  <RunDetails detail={selected()} run={value()} project={props.project} back={close}
                    host={props.host} refreshTask={props.refreshTask} dispatchTask={() => openForm('existing')}
                    cancelTask={cancelTask} releaseTask={releaseTask} acting={acting()} actionError={actionError()}
                    openViewer={props.setViewer} />
                }</Each>
              }</If>
              <If when={!selected().run}>
                <TaskSpec task={selected().task} />
              </If>
              <If when={actionError() && !selected().run}><Label text={actionError()} tone="error" /></If>
              <If when={props.taskError}>
                <Label text={props.taskError} tone="error" />
                <Action text="Retry run details" disabled={props.taskLoading} onPress={props.refreshTask} />
              </If>
              <If when={props.taskLoading}><Label text="Loading run…" tone="muted" /></If>
              <If when={!selected().run && !props.taskLoading && !props.taskError}>
                <Label text="This task has no run yet." tone="muted" />
                <If when={!ios}>
                  <Action text="Dispatch this task" primary onPress={() => openForm('existing')} />
                  <Action text="Release claim" onPress={releaseTask} disabled={acting()} />
                </If>
              </If>
            </>
          }</If>
        }>
          <View style={{ gap: 12, maxWidth: 680 }}>
            <If when={form() === 'existing'}>
              <If when={props.detail}>{(selected) => <Label text={selected().task.title} bold />}</If>
            </If>
            <Label text="Execution machine" bold />
            <If when={!workers() && !error()}><Label text="Loading machines…" tone="muted" /></If>
            <If when={workers()?.length === 0}><Label text="No enabled machines are registered for this project." tone="muted" /></If>
            <Each of={workers()} key={(machine) => machine.id}>{(machine) =>
              <Action text={machine().name} selected={worker()?.id === machine().id} onPress={() => selectWorker(machine())}
                disabled={submitting()} />
            }</Each>
            <Action text="Refresh machines" onPress={() => openForm(form() === 'existing' ? 'existing' : 'create')}
              disabled={submitting()} />
            <If when={form() !== 'existing'}>
              <Each of={fields}>{(field) =>
                <Field name={field()[1]} value={input()[field()[0]]} multiline={field()[0] === 'prompt' || field()[0] === 'acceptance'}
                  set={value => input.update(current => ({ ...current, [field()[0]]: value }))} />
              }</Each>
            </If>
            <If when={error()}><Label text={error()} tone="error" /></If>
            <Action text={submitting() ? 'Dispatching…' : form() === 'existing' ? 'Dispatch this task' : 'Dispatch run'} primary
              onPress={dispatch}
              disabled={submitting() || !worker() || (form() !== 'existing' && fields.some(([key]) => !input()[key].trim()))} />
          </View>
        </If>
      </View>
    </Scroll>
    <If when={props.viewer && props.wide}>
      <View style={{ flex: 2, minWidth: 0 }}>
        <PaperReader source={props.viewer!} back={() => props.setViewer(undefined)}
          backLabel="‹ Artifacts" closeLabel="Close file" />
      </View>
    </If>
    </View>
    </If>
  </If>;
}

function TaskSpec(props: { task: Task }) {
  return <>
    <DetailValue label="Research prompt" value={props.task.prompt} />
    <DetailValue label="Acceptance criteria" value={props.task.acceptance} />
    <DetailValue label="Worker workspace" value={props.task.workspace_key} />
    <DetailValue label="Worker agent" value={props.task.agent_id} />
  </>;
}

function RunDetails(props: {
  detail: Detail; run: Run; project: string; back: () => void; host: AppHost;
  refreshTask: () => Promise<void>; dispatchTask: () => void;
  cancelTask: () => void; releaseTask: () => void; acting: boolean; actionError: string;
  openViewer: (source: PaperSource | undefined) => void;
}) {
  const artifacts = signal<Artifact[]>();
  const observation = signal<RunObservation>();
  const details = signal(false);
  const loading = signal(false);
  const error = signal('');
  const observeError = signal('');
  const reading = signal(false);
  const previewError = signal('');

  async function refresh() {
    if (loading()) return;
    loading.set(true);
    error.set('');
    observeError.set('');
    try {
      artifacts.set(await props.host.artifacts(props.run.id));
    } catch (err) {
      error.set(err instanceof Error ? err.message : 'Could not load artifacts.');
    }
    try {
      const cursor = retainedObserveCursor(props.detail.events_first_seq, observation()?.cursor);
      const requestId = crypto.randomUUID();
      let seen = await props.host.observe(props.project, props.run, { requestId, operation: 'events', cursor });
      if (seen.outcome === 'expired_cursor') {
        seen = await props.host.observe(props.project, props.run, {
          requestId: `${requestId}:status`, operation: 'status',
        });
      }
      observation.set(seen);
    } catch (err) {
      observeError.set(err instanceof Error ? err.message : 'Could not observe the run.');
    } finally {
      loading.set(false);
    }
  }
  void refresh();

  function refreshRun() {
    void props.refreshTask().then(() => refresh());
  }

  async function open(artifact: Artifact, file: ArtifactFile) {
    if (reading()) return;
    const name = artifactFileName(file.path);
    const kind = viewerKind(name);
    const blocked = viewerDesktopReason(kind);
    if (blocked || !viewerOpensInShell(kind)) {
      previewError.set(blocked ?? 'This format has no Scientific Viewer preview.');
      return;
    }
    reading.set(true);
    previewError.set('');
    try {
      const bytes = await props.host.readArtifact(props.run.id, artifact, file);
      props.openViewer({
        html: viewerDocument({ name, bytes, digest: file.sha256.replace(/^sha256:/, '') }, ios, paperDocument),
        digest: file.sha256.replace(/^sha256:/, ''),
        title: name,
        app: 'Scientific Viewer',
      });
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
          { id: 'dispatch', label: 'Dispatch this task', icon: 'paperplane' },
          { id: 'cancel', label: 'Cancel run', icon: 'stop.circle', disabled: props.acting },
          { id: 'release', label: 'Release claim', icon: 'person.crop.circle.badge.minus', disabled: props.acting },
          { id: 'refresh', label: 'Refresh run and artifacts', icon: 'arrow.clockwise', disabled: loading() },
        ]} select={id => {
          if (id === 'details') details.set(true);
          else if (id === 'dispatch') props.dispatchTask();
          else if (id === 'cancel') props.cancelTask();
          else if (id === 'release') props.releaseTask();
          else refreshRun();
        }} />
      </View>
      <Label text={props.detail.task.title} size={22} bold />
    </If>
    <DetailsSheet title="Run details" open={details()} close={() => details.set(false)}>
      <DetailValue label="Task ID" value={props.detail.task.id} />
      <DetailValue label="Run ID" value={props.run.id} />
      <DetailValue label="Generation" value={String(props.run.generation)} />
      <If when={props.run.worker_id}>{(id) => <DetailValue label="Worker ID" value={id()} />}</If>
      <Each of={artifacts()} key={(artifact) => artifact.id}>{(artifact) =>
        <View style={{ gap: 16 }}>
          <If when={artifact().manifest_digest}>
            {(digest) => <DetailValue label="Manifest SHA-256" value={digest().replace(/^sha256:/, '')} />}
          </If>
          <Each of={artifact().files ?? []} key={(file) => file.id}>{(file) =>
            <DetailValue label={`${file().path} · SHA-256`} value={file().sha256.replace(/^sha256:/, '')} />
          }</Each>
        </View>
      }</Each>
    </DetailsSheet>
    <Label text={props.run.status} bold />
    <If when={observation()}>{(seen) => <Label text={seen().outcome} tone="muted" />}</If>
    <If when={observeError()}><Label text={observeError()} tone="error" /></If>
    <If when={props.actionError}><Label text={props.actionError} tone="error" /></If>
    <If when={props.run.summary}><Label text={props.run.summary} /></If>
    <TaskSpec task={props.detail.task} />
    <If when={props.detail.events.length}>
      <Label text="Events" size={18} bold />
      <Each of={props.detail.events} key={(event) => String(event.seq)}>{(event) =>
        <Label text={event().text || event().kind} />
      }</Each>
      <If when={props.detail.events_truncated}><Label text="Earlier events are not in this page." tone="muted" /></If>
    </If>
    <If when={!ios || error() || observeError()}>
      <Action text={loading() ? 'Refreshing…' : 'Refresh run and artifacts'} disabled={loading()} onPress={refreshRun} />
    </If>
    <If when={!ios}>
      <Action text="Run details" onPress={() => details.set(true)} />
      <Action text="Dispatch this task" onPress={props.dispatchTask} />
      <Action text="Cancel run" onPress={props.cancelTask} disabled={props.acting} />
      <Action text="Release claim" onPress={props.releaseTask} disabled={props.acting} />
    </If>
    <Label text="Artifacts" size={18} bold />
    <If when={error()}><Label text={error()} tone="error" /></If>
    <If when={artifacts()?.length === 0}><Label text="No artifacts have been published for this run." tone="muted" /></If>
    <Each of={artifacts()} key={(value) => value.id}>{(artifact) =>
      <View style={{ gap: 8 }}>
        <Label text={[artifact().phase, artifact().outcome].filter(Boolean).join(' · ')} bold />
        <If when={artifact().missing?.length}>
          <Label text={`Missing from manifest: ${artifact().missing?.join(', ')}`} tone="muted" />
        </If>
        <Each of={artifact().files ?? []} key={(file) => file.id}>{(file) =>
          <NameStatusRow name={artifactFileName(file().path)}
            status={viewerOpensInShell(viewerKind(artifactFileName(file().path))) ? undefined : 'Desktop'}
            disabled={reading()} onPress={() => open(artifact(), file())} />
        }</Each>
      </View>
    }</Each>
    <If when={previewError()}><Label text={previewError()} tone="error" /></If>
  </View>;
}
