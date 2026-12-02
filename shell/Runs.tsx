import { Image, Scroll, signal, Text, View } from 'nsh';
import { Button } from 'nsh/base';
import fileText from './assets/icons.generated/file-text.svg';
import {
  retainedObserveCursor, taskFromDispatch, taskFromRun, type AppHost, type Artifact, type ArtifactFile,
  type Detail, type Run, type RunDraft, type RunObservation, type Task, type Worker,
} from './app-host';
import { PaperReader, type PaperSource } from './PaperReader';
import { paperDocument } from './reader/document';
import {
  Action, colors, DetailsSheet, DetailValue, Field, ios, Label, mobileResearchSurface, MoreMenu, NameStatusRow, RowGroup,
  runStatusPresentation, RunTimelineMarker, RunTimelineStatus, StatusChip,
} from './ui';
import { artifactFileName, viewerDesktopReason, viewerDocument, viewerKind, viewerOpensInShell } from './viewer';

const fields = [
  ['title', 'Run title'],
  ['prompt', 'Research prompt'],
  ['acceptance', 'Acceptance criteria'],
  ['workspaceKey', 'Worker workspace'],
  ['agentId', 'Worker agent'],
] as const;
const metalAgent = 'pero-metal-matmul-v1';
const metalDraft = {
  title: 'Metal matrix reference',
  prompt: 'Run the fixed Pero Metal matrix reference.',
  acceptance: 'Publish the raw result for independent analytic verification.',
  agentId: metalAgent,
};
type Fields = Pick<RunDraft, typeof fields[number][0]>;
const empty: Fields = { title: '', prompt: '', acceptance: '', workspaceKey: '', agentId: '' };

const runSections = ['Uncertain outcome', 'In progress', 'Recent results', 'Tasks'] as const;
const runSection: Record<Task['state'], typeof runSections[number]> = {
  draft: 'Tasks',
  queued: 'In progress',
  running: 'In progress',
  cancel_requested: 'In progress',
  reconcile: 'Uncertain outcome',
  succeeded: 'Recent results',
  failed: 'Recent results',
  cancelled: 'Recent results',
};

function RunBack(props: { label?: string; compact: boolean; back: () => void }) {
  return <Action text={mobileResearchSurface(props.compact) && props.label === 'Back to overview' ? '‹ Overview' : props.label ?? '‹ Runs'}
    accessibilityLabel={props.label ?? 'Back to runs'} plain onPress={props.back} />;
}

export function Runs(props: {
  host: AppHost; project: string; visible: boolean;
  tasks?: readonly Task[]; listError: string; listLoading: boolean;
  detail?: Detail; selectTask: (task?: Task) => void; refreshTasks: () => Promise<void>;
  refreshTask: () => Promise<void>; taskLoading: boolean; taskError: string;
  wide: boolean; backLabel?: string; viewer?: PaperSource; setViewer: (source: PaperSource | undefined) => void;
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

  function selectMetal() {
    const machine = worker();
    if (!machine) return;
    const placement = (machine.available_capabilities ?? machine.capabilities ?? [])
      .find(capability => capability.project_id === props.project && capability.agent_id === metalAgent);
    if (placement) input.set({ ...metalDraft, workspaceKey: placement.workspace_key });
  }

  async function dispatch() {
    const machine = worker();
    if (!machine || submitting()) return;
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
        show(taskFromRun(task, await props.host.dispatchTask(task.id, machine.id, requestId)));
      } else {
        const draft = { ...input(), workerId: machine.id, requestId };
        show(taskFromDispatch(draft, await props.host.dispatch(props.project, draft)));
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
  const compactIOS = () => ios && !props.wide;
  const mobileRun = () => mobileResearchSurface(!props.wide) && !!props.detail?.run && !form();
  const backLabel = () => props.backLabel ?? 'Back to runs';
  const sections = () => runSections.map(title => ({
    title,
    tasks: (props.tasks ?? []).filter(task => (runSection[task.run?.status ?? task.state] ?? 'Tasks') === title),
  })).filter(section => section.tasks.length > 0);

  return <If when={props.visible}>
    <If when={props.viewer && !props.wide}>
      <PaperReader source={props.viewer!} back={() => props.setViewer(undefined)}
        backLabel="‹ Artifacts" closeLabel="Close file" />
    </If>
    <If when={!props.viewer || props.wide}>
    <View style={{ flex: 1, flexDirection: split() ? 'row' : 'column', minHeight: 0,
      backgroundColor: mobileResearchSurface(!props.wide) && !mobileRun() ? (ios ? colors().bg : colors().surface) : undefined }}>
    <Scroll keyboardDismissMode="interactive" style={{ flex: 1 }}>
      <View style={compactIOS() || mobileRun() ? { paddingHorizontal: 20, paddingTop: 8, paddingBottom: 32, gap: 20 }
        : { padding: 16, gap: 12 }}>
        <If when={(!ios && props.wide) || form() || !props.detail}>
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
            <Label text={form() === 'existing' ? 'Dispatch this task' : form() ? 'Dispatch research run' : compactIOS() ? 'Runs' : 'Research runs'}
              size={compactIOS() && !form() ? 32 : 18} bold />
            <If when={form() || props.detail} else={
              <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                <If when={!props.wide}>
                  <Action text={props.listLoading ? (props.tasks ? 'Refreshing…' : 'Loading…') : 'Refresh'}
                    accessibilityLabel={props.listLoading ? undefined : 'Refresh runs'}
                    disabled={props.listLoading} plain onPress={props.refreshTasks} />
                </If>
                <Action text="New run" primary onPress={() => openForm('create')} />
              </View>
            }>
              <Action text={form() === 'existing' ? 'Back to task' : form() === 'create' ? 'Back to runs' : backLabel()}
                onPress={close} disabled={submitting()} />
            </If>
          </View>
        </If>
        <If when={form()} else={
          <If when={props.detail} else={
            <>
              <If when={props.wide}>
                <Action text={props.listLoading ? 'Refreshing…' : 'Refresh runs'} disabled={props.listLoading}
                  onPress={props.refreshTasks} />
              </If>
              <If when={props.listError}><Label text={props.listError} tone="error" /></If>
              <If when={!props.listLoading && !props.listError && props.tasks?.length === 0}>
                <Label text="No tasks in this project yet." tone="muted" />
              </If>
              <If when={!props.wide} else={
                <If when={props.tasks?.length}>
                  <RowGroup>
                    <Each of={props.tasks} key={(item) => item.id}>{(item) =>
                      <NameStatusRow name={item().title} status={item().run?.status ?? item().state}
                        onPress={() => show(item())} />
                    }</Each>
                  </RowGroup>
                </If>
              }>
                <Each of={sections()} key={(section) => section.title}>{(section) =>
                  <View style={{ gap: compactIOS() ? 8 : 6 }}>
                    <View style={{ paddingHorizontal: compactIOS() ? 4 : 0 }}>
                      <Label text={section().title} size={compactIOS() ? 17 : 14} bold />
                    </View>
                    <RowGroup>
                      <Each of={section().tasks} key={(item) => item.id}>{(item, index) => {
                        const status = () => runStatusPresentation(item().run?.status ?? item().state);
                        return <NameStatusRow name={item().title} status={status().label} tone={status().tone}
                          divider={compactIOS() && index() > 0} onPress={() => show(item())} />;
                      }}</Each>
                    </RowGroup>
                  </View>
                }</Each>
              </If>
            </>
          }>{(selected) =>
            <>
              <If when={(!ios && props.wide) || !selected().run}>
                <If when={ios || !props.wide}>
                  <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between',
                    marginLeft: -12, marginRight: compactIOS() ? 0 : -12 }}>
                    <RunBack label={props.backLabel} compact={!props.wide} back={close} />
                    <If when={!selected().run}>
                      <MoreMenu label="Task actions" items={[
                        ...(props.wide ? [{ id: 'dispatch', label: 'Dispatch this task', icon: 'paperplane' }] : []),
                        { id: 'release', label: 'Release claim', icon: 'person.crop.circle.badge.minus', disabled: acting() },
                      ]} select={id => { if (id === 'dispatch') openForm('existing'); else releaseTask(); }} />
                    </If>
                  </View>
                </If>
                <Label text={selected().task.title} size={compactIOS() ? 32 : !props.wide ? 22 : undefined} bold />
              </If>
              <If when={selected().run}>{(run) =>
                <Each of={[run()]} key={(value) => value.id}>{(value) =>
                  <RunDetails detail={selected()} run={value()} project={props.project} back={close} backLabel={props.backLabel}
                    compact={!props.wide}
                    host={props.host} refreshTask={props.refreshTask} taskLoading={props.taskLoading} dispatchTask={() => openForm('existing')}
                    cancelTask={cancelTask} releaseTask={releaseTask} acting={acting()} actionError={actionError()}
                    openViewer={props.setViewer} />
                }</Each>
              }</If>
              <If when={!selected().run}>
                <If when={!props.wide && !props.taskLoading && !props.taskError}>
                  <Label text="This task has no run yet." tone="muted" />
                  <Action text="Dispatch this task" primary onPress={() => openForm('existing')} />
                </If>
                <TaskSpec task={selected().task} />
              </If>
              <If when={actionError() && !selected().run}><Label text={actionError()} tone="error" /></If>
              <If when={props.taskError}>
                <Label text={props.taskError} tone="error" />
                <Action text="Retry run details" disabled={props.taskLoading} onPress={props.refreshTask} />
              </If>
              <If when={props.taskLoading}><Label text={selected().run ? 'Refreshing run…' : 'Loading task…'} tone="muted" /></If>
              <If when={props.wide && !selected().run && !props.taskLoading && !props.taskError}>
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
              <If when={(worker()?.available_capabilities ?? worker()?.capabilities ?? []).some(
                capability => capability.project_id === props.project && capability.agent_id === metalAgent)}>
                <Action text="Use fixed Metal benchmark" onPress={selectMetal} disabled={submitting()} />
              </If>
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

function RunEvents(props: { detail: Detail }) {
  return <If when={props.detail.events.length || props.detail.events_truncated}>
    <Label text="Events" size={18} bold />
    <Each of={props.detail.events} key={(event) => String(event.seq)}>{(event) =>
      <Label text={event().text || event().kind} />
    }</Each>
    <If when={props.detail.events_truncated}><Label text="Earlier events are not in this page." tone="muted" /></If>
  </If>;
}

function RunDetails(props: {
  detail: Detail; run: Run; project: string; back: () => void; backLabel?: string; compact: boolean; host: AppHost;
  refreshTask: () => Promise<void>; taskLoading: boolean; dispatchTask: () => void;
  cancelTask: () => void; releaseTask: () => void; acting: boolean; actionError: string;
  openViewer: (source: PaperSource | undefined) => void;
}) {
  const artifacts = signal<Artifact[]>();
  const observation = signal<RunObservation>();
  const historyExpired = signal(false);
  const details = signal(false);
  const loading = signal(false);
  const error = signal('');
  const observeError = signal('');
  const reading = signal(false);
  const previewError = signal('');
  const mobile = () => mobileResearchSurface(props.compact);
  const active = () => runSection[props.run.status] === 'In progress';
  const status = () => runStatusPresentation(props.run.status);
  const lastEvent = () => active() ? props.detail.events.at(-1) : undefined;
  const observationNotice = () => {
    const outcome = observation()?.outcome;
    if (outcome === 'gap') return 'Some run events are missing.';
    if (outcome && outcome !== 'observed' && outcome !== 'execution_failure') {
      return `Run updates are unavailable (${outcome.replaceAll('_', ' ')}).`;
    }
    if (historyExpired()) return 'The earlier event history has expired.';
    if (props.detail.events_truncated) return 'Earlier run events are outside this snapshot.';
    return '';
  };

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
        historyExpired.set(true);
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
    if (loading() || props.taskLoading) return;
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

  return <View style={{ gap: mobile() ? 20 : 12 }}>
    <If when={ios || props.compact}>
      <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between',
        marginLeft: -12, marginRight: mobile() ? 0 : -12, marginBottom: mobile() ? -6 : 0 }}>
        <RunBack label={props.backLabel} compact={props.compact} back={props.back} />
        <MoreMenu label="Run actions" items={[
          ...(mobile() ? [] : [{ id: 'details', label: 'Run details', icon: 'info.circle' }]),
          { id: 'dispatch', label: 'Dispatch this task', icon: 'paperplane', disabled: props.compact && active() },
          { id: 'cancel', label: 'Cancel run', icon: 'stop.circle', destructive: ios,
            disabled: props.acting || (props.compact && props.run.status !== 'queued' && props.run.status !== 'running') },
          { id: 'release', label: 'Release claim', icon: 'person.crop.circle.badge.minus',
            disabled: props.acting || (props.compact && active()) },
          { id: 'refresh', label: 'Refresh run and artifacts', icon: 'arrow.clockwise', disabled: loading() || props.taskLoading },
        ]} select={id => {
          if (id === 'details') details.set(true);
          else if (id === 'dispatch') props.dispatchTask();
          else if (id === 'cancel') props.cancelTask();
          else if (id === 'release') props.releaseTask();
          else refreshRun();
        }} />
      </View>
      <If when={!mobile()}><Label text={props.detail.task.title} size={22} bold /></If>
    </If>
    <DetailsSheet title="Run details" open={details()} close={() => details.set(false)}>
      <If when={mobile() && props.run.status === 'succeeded' ? props.run.summary : undefined}>{(summary) =>
        <DetailValue label="Summary" value={summary()} />
      }</If>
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
      <If when={props.compact}>
        <Label text="Task inputs" size={18} bold />
        <TaskSpec task={props.detail.task} />
        <RunEvents detail={props.detail} />
      </If>
    </DetailsSheet>
    <If when={props.compact} else={
      <>
        <Label text={props.run.status} bold />
        <If when={observation()}>{(seen) => <Label text={seen().outcome} tone="muted" />}</If>
      </>
    }>
      <If when={mobile()} else={
        <>
          <StatusChip text={status().label} tone={status().tone} />
          <If when={lastEvent()}>{(event) =>
            <View style={{ gap: 4, padding: 12, borderRadius: 12, backgroundColor: colors()['surface-muted'] }}>
              <Label text="Last recorded activity" tone="muted" />
              <Label text={event().text?.trim() || event().kind.replaceAll('_', ' ')} lines={3} />
            </View>
          }</If>
        </>
      }>
        <View style={{ gap: 12 }}>
          <View style={{ flexDirection: 'row', gap: 12, marginTop: 4 }}>
            <RunTimelineMarker status={props.run.status} />
            <View style={{ flex: 1, minWidth: 0, gap: 6, paddingVertical: 4 }}>
              <RunTimelineStatus status={props.run.status} />
              <Text role="header" accessibilityLevel={1} style={{ fontSize: 29, fontWeight: '700', letterSpacing: -0.6,
                color: colors().text }}>{props.detail.task.title}</Text>
            </View>
          </View>
          <If when={props.run.status !== 'succeeded' ? props.run.summary : undefined}>{(summary) =>
            <Label text={summary()} tone="muted" size={16} />
          }</If>
          <If when={lastEvent()}>{(event) =>
            <View style={{ gap: 4, marginTop: 5, paddingLeft: 12, borderLeftWidth: 2, borderColor: colors()['info-bg'] }}>
              <Label text="Last recorded activity" tone="muted" size={13} bold />
              <Label text={event().text?.trim() || event().kind.replaceAll('_', ' ')} size={16} lines={3} />
            </View>
          }</If>
        </View>
      </If>
      <If when={observationNotice()}><Label text={observationNotice()} tone="muted" /></If>
      <If when={loading() && !props.taskLoading}><Label text="Checking run updates and artifacts…" tone="muted" /></If>
    </If>
    <If when={observeError()}><Label text={observeError()} tone="error" /></If>
    <If when={props.actionError}><Label text={props.actionError} tone="error" /></If>
    <If when={!mobile() ? props.run.summary : undefined}>{(summary) => <Label text={summary()} />}</If>
    <If when={!props.compact}>
      <TaskSpec task={props.detail.task} />
      <RunEvents detail={props.detail} />
    </If>
    <If when={(!ios && !props.compact) || error() || observeError()}>
      <Action text={loading() || props.taskLoading ? 'Refreshing…' : 'Refresh run and artifacts'}
        disabled={loading() || props.taskLoading} onPress={refreshRun} />
    </If>
    <If when={!ios && !props.compact}>
      <Action text="Run details" onPress={() => details.set(true)} />
      <Action text="Dispatch this task" onPress={props.dispatchTask} />
      <Action text="Cancel run" onPress={props.cancelTask} disabled={props.acting} />
      <Action text="Release claim" onPress={props.releaseTask} disabled={props.acting} />
    </If>
    <View style={{ marginBottom: mobile() ? -12 : 0 }}>
      <If when={mobile()} else={<Label text="Artifacts" size={18} bold />}>
        <Text role="header" accessibilityLevel={2} style={{ fontSize: 22, fontWeight: '700', color: colors().text }}>Artifacts</Text>
      </If>
    </View>
    <If when={error()}><Label text={error()} tone="error" /></If>
    <If when={!loading() && !error() && artifacts()?.length === 0}>
      <Label text={props.compact && active() ? 'No artifacts published yet.' : 'No artifacts have been published for this run.'} tone="muted" />
    </If>
    <Each of={artifacts()} key={(value) => value.id}>{(artifact) => {
      const missing = () => artifact().missing?.join(', ');
      const partial = () => artifact().outcome === 'partial' || !!missing();
      const publication = () => {
        const { phase, outcome } = artifact();
        if (props.compact) {
          if (phase === 'reserved') return 'Awaiting publication';
          if (phase === 'collecting') return 'Collecting artifacts';
          if (phase === 'committed') {
            return (mobile() ? partial() : outcome === 'partial') ? 'Partially published' : 'Published';
          }
        }
        return [phase, outcome].filter(Boolean).join(' · ');
      };
      return <If when={mobile()} else={
        <View style={{ gap: 8 }}>
          <Label text={publication()} bold />
          <If when={missing()}>{(names) => <Label text={`Missing from manifest: ${names()}`} tone="muted" />}</If>
          <If when={artifact().files.length}>
            <RowGroup>
              <Each of={artifact().files} key={file => file.id}>{(file) =>
                <NameStatusRow name={artifactFileName(file().path)}
                  status={viewerOpensInShell(viewerKind(artifactFileName(file().path))) ? undefined : 'Desktop'}
                  disabled={reading()} onPress={() => open(artifact(), file())} />
              }</Each>
            </RowGroup>
          </If>
        </View>
      }>
        <View style={{ gap: 4 }}>
          <If when={publication() !== 'Published' || partial()}>
            <Text style={{ fontSize: 14, fontWeight: '600', color: partial() ? colors().warning : colors()['text-muted'] }}>
              {publication()}
            </Text>
          </If>
          <Each of={artifact().files} key={file => file.id}>{(file) => {
            const name = () => artifactFileName(file().path);
            const desktop = () => !viewerOpensInShell(viewerKind(name()));
            return <Button accessibilityLabel={desktop() ? `${name()}, Desktop` : name()} disabled={reading()}
              onPress={() => open(artifact(), file())} style={{ flexDirection: 'row', alignItems: 'center', gap: 14,
                minHeight: 48, paddingHorizontal: 4, paddingVertical: 8 }}
              activeStyle={{ backgroundColor: colors()['surface-pressed'] }}
              focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}>
              <Image accessibilityElementsHidden src={fileText} style={{ width: 24, height: 24, tintColor: colors().text }} />
              <Text style={{ flex: 1, minWidth: 0, fontSize: 18, fontWeight: '600',
                color: reading() ? colors()['disabled-text'] : colors().text }}>{name()}</Text>
              <If when={desktop()}><Label text="Desktop" tone="muted" size={13} /></If>
              <Text accessibilityElementsHidden style={{ fontSize: 22, color: colors().link }}>›</Text>
            </Button>;
          }}</Each>
          <Each of={artifact().missing ?? []}>{(path) =>
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: 14,
              minHeight: 48, paddingHorizontal: 4, paddingVertical: 5 }}>
              <Image accessibilityElementsHidden src={fileText} style={{ width: 24, height: 24, tintColor: colors()['text-muted'] }} />
              <View style={{ flex: 1, minWidth: 0, gap: 2 }}>
                <Label text={path()} size={18} />
                <Text style={{ fontSize: 14, color: colors().warning }}>Missing from manifest</Text>
              </View>
            </View>
          }</Each>
        </View>
      </If>;
    }}</Each>
    <If when={previewError()}><Label text={previewError()} tone="error" /></If>
    <If when={mobile()}>
      <View style={{ borderTopWidth: 0.5, borderColor: colors().border, paddingTop: 8 }}>
        <View style={{ alignSelf: 'flex-start', marginLeft: -12 }}>
          <Action text="Run details ›" accessibilityLabel="Run details" plain onPress={() => details.set(true)} />
        </View>
      </View>
    </If>
  </View>;
}
