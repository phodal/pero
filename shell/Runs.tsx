import { t } from 'nsh/i18n';
import { ResearchLinkShare } from './ResearchLinkShare';
import { Image, Scroll, signal, Storage, Text, View } from 'nsh';
import { Button } from 'nsh/base';
import fileText from './assets/icons.generated/file-text.svg';
import {
  retainedObserveCursor, taskFromDispatch, taskFromRun, type AppHost, type Artifact, type ArtifactFile,
  type Detail, type Run, type RunObservation, type Task, type ToolApproval, type Worker,
} from './app-host';
import { blankRunInput, restoreRunDraft, runDraftKey, submittedRun, type DeviceRunDraft, type RunDraftInput } from './run-draft';
import { RunApprovals } from './RunApprovals';
import { ConversationReview } from './AgentConversation';
import { PaperReader, type PaperSource } from './PaperReader';
import { paperDocument } from './reader/document';
import { pybammDocument } from './reader/curve-document';
import {
  Action, colors, DetailsSheet, DetailValue, Field, ios, Label, mobileResearchSurface, MoreMenu, NameStatusRow, RowGroup,
  runStatusPresentation, RunTimelineMarker, RunTimelineStatus, StatusChip,
} from './ui';
import { artifactFileName, viewerDesktopReason, viewerDocument, viewerKind, viewerOpensInShell } from './viewer';

const fields = [
  ['title', 'run_title'],
  ['prompt', 'research_prompt'],
  ['acceptance', 'acceptance_criteria'],
  ['workspaceKey', 'worker_workspace'],
  ['agentId', 'worker_agent'],
] as const;

const metalAgent = 'pero-metal-matmul-v1';
const metalDraft = {
  title: 'Metal matrix reference',
  prompt: 'Run the fixed Pero Metal matrix reference.',
  acceptance: 'Publish the raw result for independent analytic verification.',
  agentId: metalAgent,
};

const runSections = ['uncertain_outcome', 'in_progress', 'recent_results', 'tasks'] as const;
const runSection: Record<Task['state'], typeof runSections[number]> = {
  draft: 'tasks',
  queued: 'in_progress',
  running: 'in_progress',
  cancel_requested: 'in_progress',
  reconcile: 'uncertain_outcome',
  succeeded: 'recent_results',
  failed: 'recent_results',
  cancelled: 'recent_results',
};

function RunBack(props: { fromOverview?: boolean; compact: boolean; back: () => void }) {
  return <Action text={props.fromOverview ? t(mobileResearchSurface(props.compact) ? 'nav_back_overview' : 'back_to_overview') : t('nav_back_runs')}
    accessibilityLabel={t(props.fromOverview ? 'back_to_overview' : 'back_to_runs')} plain onPress={props.back} />;
}

export function Runs(props: {
  host: AppHost; project: string; visible: boolean;
  tasks?: readonly Task[]; listError: string; listLoading: boolean;
  detail?: Detail; selectTask: (task?: Task) => void; refreshTasks: () => Promise<void>;
  refreshTask: () => Promise<void>; taskLoading: boolean; taskError: string;
  wide: boolean; fromOverview?: boolean; viewer?: PaperSource; setViewer: (source: PaperSource | undefined) => void;
}) {
  const form = signal<'create' | 'existing' | ''>('');
  const key = runDraftKey(props.host.origin, props.host.clientId, props.project);
  const draft = signal<DeviceRunDraft>();
  const input = () => draft()?.input ?? blankRunInput;
  const restoring = signal(true);
  const readError = signal('');
  const damagedDraft = signal(false);
  const saveError = signal('');
  const saving = signal(false);
  const confirmForget = signal(false);
  const pending = () => !!draft()?.requestId;
  const workers = signal<Worker[]>();
  const worker = signal<Worker>();
  const submitting = signal(false);
  const acting = signal(false);
  const error = signal('');
  const actionError = signal('');
  let existingRequestId: string | undefined;
  let cancelRequestId: string | undefined;
  let releaseRequestId: string | undefined;

  async function restore() {
    restoring.set(true);
    readError.set('');
    damagedDraft.set(false);
    let read = false;
    try {
      const contents = await Storage.getItem(key);
      read = true;
      draft.set(restoreRunDraft(contents));
    } catch {
      damagedDraft.set(read);
      readError.set(read ? t('the_saved_draft_is_damaged') : t('the_saved_run_draft_could_not_be'));
    } finally {
      restoring.set(false);
    }
  }
  void restore();

  function editDraft(changes: Partial<RunDraftInput>) {
    if (pending() || submitting() || readError() || restoring()) return;
    const next: DeviceRunDraft = { input: { ...input(), ...changes }, requestId: null };
    draft.set(next);
    saving.set(true);
    // NSH storage applies writes in call order as the researcher edits.
    void Storage.setItem(key, JSON.stringify(next)).then(
      () => { if (draft() === next) saveError.set(''); },
      () => { if (draft() === next) saveError.set(t('could_not_save_the_draft_on_this')); },
    ).finally(() => { if (draft() === next) saving.set(false); });
  }

  async function discard() {
    if (submitting()) return;
    submitting.set(true);
    try {
      await Storage.removeItem(key);
      draft.set(undefined);
      readError.set('');
      damagedDraft.set(false);
      saving.set(false);
      saveError.set('');
      confirmForget.set(false);
      form.set('');
    } catch {
      saveError.set(t('could_not_remove_the_saved_draft'));
    } finally {
      submitting.set(false);
    }
  }

  async function openForm(mode: 'create' | 'existing') {
    if (form() !== mode) {
      existingRequestId = undefined;
      worker.set(undefined);
    }
    form.set(mode);
    error.set('');
    workers.set(undefined);
    if (mode === 'create' && pending()) return;
    try {
      const available = await props.host.workers(props.project);
      workers.set(available);
      if (mode === 'existing') worker.set(available.find(machine => machine.id === worker()?.id));
    } catch (err) {
      error.set(err instanceof Error ? err.message : t('could_not_load_workers'));
    }
  }

  function selectWorker(machine: Worker) {
    if (form() === 'existing') {
      worker.set(machine);
      return;
    }
    const placement = (machine.available_capabilities ?? machine.capabilities ?? [])
      .find(capability => capability.project_id === props.project);
    editDraft({ workerId: machine.id, workspaceKey: placement?.workspace_key ?? '', agentId: placement?.agent_id ?? '' });
  }

  const metalPlacement = () => {
    const machine = workers()?.find(candidate => candidate.id === input().workerId);
    return (machine?.available_capabilities ?? machine?.capabilities ?? [])
      .find(capability => capability.project_id === props.project && capability.agent_id === metalAgent);
  };

  async function dispatch() {
    if (submitting()) return;
    submitting.set(true);
    error.set('');
    try {
      if (form() === 'existing') {
        const task = props.detail?.task;
        const machine = worker();
        if (!task || !machine) return;
        existingRequestId ??= crypto.randomUUID();
        show(taskFromRun(task, await props.host.dispatchTask(task.id, machine.id, existingRequestId)));
        existingRequestId = undefined;
      } else {
        const current = draft();
        if (!current) return;
        const request = submittedRun(current, current.requestId ?? crypto.randomUUID());
        const submitted = { input: current.input, requestId: request.requestId };
        // Keep the exact request before the POST can reach the control plane.
        try {
          await Storage.setItem(key, JSON.stringify(submitted));
        } catch {
          saveError.set(t('could_not_save_the_request_on_this'));
          return;
        }
        draft.set(submitted);
        saving.set(false);
        saveError.set('');
        let receipt;
        try {
          receipt = await props.host.dispatch(props.project, request);
        } catch (err) {
          // These decisions precede a committed dispatch in the control plane.
          const code = err && typeof err === 'object' && 'code' in err ? err.code : undefined;
          if (code === 'invalid' || code === 'worker_busy' || code === 'worker_unavailable' || code === 'no_enrolled_machine') {
            const editable = { input: current.input, requestId: null };
            await Storage.setItem(key, JSON.stringify(editable));
            draft.set(editable);
            await openForm('create');
          }
          throw err;
        }
        show(taskFromDispatch(request, receipt));
        try {
          await Storage.removeItem(key);
          draft.set(undefined);
        } catch {
          actionError.set(t('run_confirmed_this_device_could_not_clear'));
        }
      }
      worker.set(undefined);
      form.set('');
      void props.refreshTasks();
    } catch (err) {
      error.set(err instanceof Error ? t('dispatch_error', { reason: err.message }) : t('could_not_confirm_dispatch'));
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
      actionError.set(err instanceof Error ? err.message : t('could_not_cancel_the_run'));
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
      actionError.set(err instanceof Error ? err.message : t('could_not_release_the_task'));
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
  const backLabel = () => t(props.fromOverview ? 'back_to_overview' : 'back_to_runs');
  const sections = () => runSections.map(title => ({
    title,
    tasks: (props.tasks ?? []).filter(task => (runSection[task.run?.status ?? task.state] ?? 'tasks') === title),
  })).filter(section => section.tasks.length > 0);

  return <If when={props.visible}>
    <If when={props.viewer && !props.wide}>
      <PaperReader source={props.viewer!} host={props.host} project={props.project} back={() => props.setViewer(undefined)}
        backLabel={t('nav_back_artifacts')} closeLabel={t('close_file')} />
    </If>
    <If when={!props.viewer || props.wide}>
    <View style={{ flex: 1, flexDirection: split() ? 'row' : 'column', minHeight: 0,
      backgroundColor: mobileResearchSurface(!props.wide) && !mobileRun() ? (ios ? colors().bg : colors().surface) : undefined }}>
    <Scroll keyboardDismissMode="interactive" style={{ flex: 1 }}>
      <View style={compactIOS() || mobileRun() ? { paddingHorizontal: 20, paddingTop: 8, paddingBottom: 32, gap: 20 }
        : { padding: 16, gap: 12 }}>
        <If when={(!ios && props.wide) || form() || !props.detail}>
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
            <Label text={form() === 'existing' ? t('dispatch_this_task') : form() ? t('dispatch_research_run') : compactIOS() ? t('runs') : t('research_runs')}
              size={compactIOS() && !form() ? 32 : 18} bold />
            <If when={form() || props.detail} else={
              <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                <If when={!props.wide}>
                  <Action text={props.listLoading ? (props.tasks ? t('refreshing_busy') : t('loading_busy')) : t('refresh')}
                    accessibilityLabel={props.listLoading ? undefined : t('refresh_runs')}
                    disabled={props.listLoading} plain onPress={props.refreshTasks} />
                </If>
                <Action text={pending() ? t('check_dispatch') : draft() ? t('resume_draft') : t('new_run')} primary
                  disabled={restoring()} onPress={() => openForm('create')} />
              </View>
            }>
              <Action text={form() === 'existing' ? t('back_to_task') : form() === 'create' ? t('back_to_runs') : backLabel()}
                onPress={close} disabled={submitting()} />
            </If>
          </View>
        </If>
        <If when={form()} else={
          <If when={props.detail} else={
            <>
              <If when={props.wide}>
                <Action text={props.listLoading ? t('refreshing_busy') : t('refresh_runs')} disabled={props.listLoading}
                  onPress={props.refreshTasks} />
              </If>
              <If when={props.listError}><Label text={props.listError} tone="error" /></If>
              <If when={!props.listLoading && !props.listError && props.tasks?.length === 0}>
                <Label text={t('no_tasks_in_this_project_yet')} tone="muted" />
              </If>
              <If when={!props.wide} else={
                <If when={props.tasks?.length}>
                  <RowGroup>
                    <Each of={props.tasks} key={(item) => item.id}>{(item) =>
                      <NameStatusRow name={item().title} status={runStatusPresentation(item().run?.status ?? item().state).label}
                        onPress={() => show(item())} />
                    }</Each>
                  </RowGroup>
                </If>
              }>
                <Each of={sections()} key={(section) => section.title}>{(section) =>
                  <View style={{ gap: compactIOS() ? 8 : 6 }}>
                    <View style={{ paddingHorizontal: compactIOS() ? 4 : 0 }}>
                      <Label text={t(section().title)} size={compactIOS() ? 17 : 14} bold />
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
                    <RunBack fromOverview={props.fromOverview} compact={!props.wide} back={close} />
                    <If when={!selected().run}>
                      <MoreMenu label={t('task_actions')} items={[
                        ...(props.wide ? [{ id: 'dispatch', label: t('dispatch_this_task'), icon: 'paperplane' }] : []),
                        { id: 'release', label: t('release_claim'), icon: 'person.crop.circle.badge.minus', disabled: acting() },
                      ]} select={id => { if (id === 'dispatch') openForm('existing'); else releaseTask(); }} />
                    </If>
                  </View>
                </If>
                <If when={!selected().run?.conversation}><Label text={selected().task.title} size={compactIOS() ? 32 : !props.wide ? 22 : undefined} bold /></If>
              </If>
              <If when={selected().run}>{(run) =>
                <Each of={[run()]} key={(value) => value.id}>{(value) =>
                  <RunDetails detail={selected()} run={value()} project={props.project} back={close} fromOverview={props.fromOverview}
                    compact={!props.wide}
                    host={props.host} refreshTask={props.refreshTask} taskLoading={props.taskLoading} dispatchTask={() => openForm('existing')}
                    cancelTask={cancelTask} releaseTask={releaseTask} acting={acting()} actionError={actionError()}
                    openViewer={props.setViewer} />
                }</Each>
              }</If>
              <If when={!selected().run}>
                <If when={!props.wide && !props.taskLoading && !props.taskError}>
                  <Label text={t('this_task_has_no_run_yet')} tone="muted" />
                  <Action text={t('dispatch_this_task')} primary onPress={() => openForm('existing')} />
                </If>
                <TaskSpec task={selected().task} />
              </If>
              <If when={actionError() && !selected().run}><Label text={actionError()} tone="error" /></If>
              <If when={props.taskError}>
                <Label text={props.taskError} tone="error" />
                <Action text={t('retry_run_details')} disabled={props.taskLoading} onPress={props.refreshTask} />
              </If>
              <If when={props.taskLoading}><Label text={selected().run ? t('refreshing_run_busy') : t('loading_task_busy')} tone="muted" /></If>
              <If when={props.wide && !selected().run && !props.taskLoading && !props.taskError}>
                <Label text={t('this_task_has_no_run_yet')} tone="muted" />
                <If when={!ios}>
                  <Action text={t('dispatch_this_task')} primary onPress={() => openForm('existing')} />
                  <Action text={t('release_claim')} onPress={releaseTask} disabled={acting()} />
                </If>
              </If>
            </>
          }</If>
        }>
          <View style={{ gap: 12, maxWidth: 680 }}>
            <If when={form() === 'existing'}>
              <If when={props.detail}>{(selected) => <Label text={selected().task.title} bold />}</If>
            </If>
            <If when={form() === 'create' && readError()} else={
              <If when={form() === 'create' && pending()} else={
                <>
                  <Label text={t('execution_machine')} bold />
                  <If when={!workers() && !error()}><Label text={t('loading_machines_busy')} tone="muted" /></If>
                  <If when={workers()?.length === 0}><Label text={t('no_enabled_machines_are_registered_for_this')} tone="muted" /></If>
                  <Each of={workers()} key={(machine) => machine.id}>{(machine) =>
                    <Action text={machine().name}
                      selected={machine().id === (form() === 'existing' ? worker()?.id : input().workerId)}
                      onPress={() => selectWorker(machine())} disabled={submitting()} />
                  }</Each>
                  <If when={form() !== 'existing' && workers() && input().workerId && !workers()?.some(w => w.id === input().workerId)}>
                    <Label text={t('the_saved_machine_is_no_longer_available')} tone="error" />
                  </If>
                  <Action text={t('refresh_machines')} onPress={() => openForm(form() === 'existing' ? 'existing' : 'create')}
                    disabled={submitting()} />
                  <If when={form() !== 'existing'}>
                    <If when={metalPlacement()}>{placement =>
                      <Action text={t('use_fixed_metal_benchmark')}
                        onPress={() => editDraft({ ...metalDraft, workspaceKey: placement().workspace_key })}
                        disabled={submitting()} />
                    }</If>
                    <Each of={fields}>{(field) =>
                      <Field name={t(field()[1])} value={input()[field()[0]]} multiline={field()[0] === 'prompt' || field()[0] === 'acceptance'}
                        set={value => editDraft({ [field()[0]]: value })} />
                    }</Each>
                  </If>
                  <Action text={submitting() ? t('dispatching_busy') : form() === 'existing' ? t('dispatch_this_task') : t('dispatch_run')} primary
                    onPress={dispatch} disabled={submitting() || (form() === 'existing' ? !worker() :
                      !workers()?.some(w => w.id === input().workerId) || fields.some(([key]) => !input()[key].trim()))} />
                  <If when={form() === 'create' && draft()}>
                    <If when={!saveError()}><Label text={saving() ? t('saving_draft_busy') : t('draft_saved_on_this_device')} tone="muted" /></If>
                    <Action text={t('discard_draft')} plain disabled={submitting()} onPress={discard} />
                  </If>
                </>
              }>
                <Label text={t('dispatch_receipt_pending')} bold />
                <Label text={t('retry_sends_the_saved_request_and_recovers')} tone="muted" />
                <DetailValue label={t('execution_machine')} value={input().workerId} />
                <Each of={fields}>{(field) => <DetailValue label={t(field()[1])} value={input()[field()[0]]} />}</Each>
                <Action text={submitting() ? t('checking_dispatch_busy') : t('retry_dispatch')} primary disabled={submitting()} onPress={dispatch} />
                <Action text={t('forget_local_request')} plain disabled={submitting()} onPress={() => confirmForget.set(true)} />
              </If>
            }>
              <Label text={readError()} tone="error" />
              <Action text={t('retry_reading_draft')} disabled={restoring()} onPress={restore} />
              <If when={damagedDraft()}><Action text={t('forget_damaged_draft')} plain onPress={() => confirmForget.set(true)} /></If>
            </If>
            <DetailsSheet title={t('forget_local_request')} open={confirmForget()} close={() => confirmForget.set(false)}>
              <Label text={t('a_worker_may_already_be_running_this')} />
              <Action text={t('forget_this_request')} disabled={submitting()} onPress={discard} />
            </DetailsSheet>
            <If when={error()}><Label text={error()} tone="error" /></If>
            <If when={form() === 'create' && saveError()}>
              <Label text={saveError()} tone="error" />
              <If when={!pending() && draft()}><Action text={t('retry_saving_draft')} plain onPress={() => editDraft({})} /></If>
            </If>
          </View>
        </If>
      </View>
    </Scroll>
    <If when={props.viewer && props.wide}>
      <View style={{ flex: 2, minWidth: 0 }}>
        <PaperReader source={props.viewer!} host={props.host} project={props.project} back={() => props.setViewer(undefined)}
          backLabel={t('nav_back_artifacts')} closeLabel={t('close_file')} />
      </View>
    </If>
    </View>
    </If>
  </If>;
}

function TaskSpec(props: { task: Task }) {
  return <>
    <DetailValue label={t('research_prompt')} value={props.task.prompt} />
    <DetailValue label={t('acceptance_criteria')} value={props.task.acceptance} />
    <DetailValue label={t('worker_workspace')} value={props.task.workspace_key} />
    <DetailValue label={t('worker_agent')} value={props.task.agent_id} />
  </>;
}

function RunEvents(props: { detail: Detail }) {
  return <If when={props.detail.events.length || props.detail.events_truncated}>
    <Label text={t('events')} size={18} bold />
    <Each of={props.detail.events} key={(event) => String(event.seq)}>{(event) =>
      <Label text={event().text || event().kind} />
    }</Each>
    <If when={props.detail.events_truncated}><Label text={t('earlier_events_are_not_in_this_page')} tone="muted" /></If>
  </If>;
}

function RunDetails(props: {
  detail: Detail; run: Run; project: string; back: () => void; fromOverview?: boolean; compact: boolean; host: AppHost;
  refreshTask: () => Promise<void>; taskLoading: boolean; dispatchTask: () => void;
  cancelTask: () => void; releaseTask: () => void; acting: boolean; actionError: string;
  openViewer: (source: PaperSource | undefined) => void;
}) {
  const approvals = signal<ToolApproval[]>([]);
  const approvalError = signal('');
  async function refreshApprovals() {
    approvalError.set('');
    if (props.run.status !== 'running') {
      approvals.set([]);
      return;
    }
    try {
      approvals.set(await props.host.toolApprovals(props.run));
    } catch (err) {
      approvalError.set(err instanceof Error ? err.message : t('could_not_load_approval_requests'));
    }
  }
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
  const active = () => runSection[props.run.status] === 'in_progress';
  const status = () => runStatusPresentation(props.run.status);
  const lastEvent = () => active() ? props.detail.events.at(-1) : undefined;
  const observationNotice = () => {
    const outcome = observation()?.outcome;
    if (outcome === 'gap') return t('some_run_events_are_missing');
    if (outcome && outcome !== 'observed' && outcome !== 'execution_failure') {
      return t('updates_unavailable', { reason: outcome.replaceAll('_', ' ') });
    }
    if (historyExpired()) return t('the_earlier_event_history_has_expired');
    if (props.detail.events_truncated) return t('earlier_run_events_are_outside_this_snapshot');
    return '';
  };

  async function refresh() {
    if (loading()) return;
    loading.set(true);
    error.set('');
    observeError.set('');
    const checkingApprovals = refreshApprovals();
    try {
      artifacts.set(await props.host.artifacts(props.run.id));
    } catch (err) {
      error.set(err instanceof Error ? err.message : t('could_not_load_artifacts'));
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
      observeError.set(err instanceof Error ? err.message : t('could_not_observe_the_run'));
    } finally {
      await checkingApprovals;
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
      previewError.set(blocked ?? t('this_format_has_no_scientific_viewer_preview'));
      return;
    }
    reading.set(true);
    previewError.set('');
    try {
      const { bytes, reference } = await props.host.readArtifact(props.project, props.run, artifact, file);
      props.openViewer({
        html: artifact.id === 'pybamm-result' && name === 'result.jsonl'
          ? pybammDocument(bytes)
          : viewerDocument({ name, bytes, digest: file.sha256.replace(/^sha256:/, '') }, ios, paperDocument),
        digest: file.sha256.replace(/^sha256:/, ''),
        title: name,
        app: t('scientific_viewer'),
        artifactReference: reference,
      });
    } catch (err) {
      previewError.set(err instanceof Error ? err.message : t('could_not_open_artifact'));
    } finally {
      reading.set(false);
    }
  }

  return <View style={{ gap: mobile() ? 20 : 12 }}>
    <If when={ios || props.compact || props.run.conversation}>
      <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between',
        marginLeft: -12, marginRight: mobile() ? 0 : -12, marginBottom: mobile() ? -6 : 0 }}>
        <If when={ios || props.compact} else={<RunTimelineStatus status={props.run.status} />}>
          <RunBack fromOverview={props.fromOverview} compact={props.compact} back={props.back} />
        </If>
        <MoreMenu label={t('run_actions')} items={[
          ...(mobile() ? [] : [{ id: 'details', label: t('run_details'), icon: 'info.circle' }]),
          { id: 'dispatch', label: t('dispatch_this_task'), icon: 'paperplane', disabled: (props.compact || !!props.run.conversation) && active() },
          { id: 'cancel', label: t('cancel_run'), icon: 'stop.circle', destructive: ios,
            disabled: props.acting || ((props.compact || !!props.run.conversation) && props.run.status !== 'queued' && props.run.status !== 'running') },
          { id: 'release', label: t('release_claim'), icon: 'person.crop.circle.badge.minus',
            disabled: props.acting || ((props.compact || !!props.run.conversation) && active()) },
          { id: 'refresh', label: t('refresh_run_and_artifacts'), icon: 'arrow.clockwise', disabled: loading() || props.taskLoading },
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
    <DetailsSheet title={t('run_details')} open={details()} close={() => details.set(false)}>
      <If when={mobile() && props.run.status === 'succeeded' ? props.run.summary : undefined}>{(summary) =>
        <DetailValue label={t('summary')} value={summary()} />
      }</If>
      <DetailValue label={t('task_id')} value={props.detail.task.id} />
      <DetailValue label={t('run_id')} value={props.run.id} />
      <DetailValue label={t('generation')} value={String(props.run.generation)} />
      <ResearchLinkShare link={{ kind: 'run', origin: props.host.origin, project: props.project,
        task: props.detail.task.id, id: props.run.id, generation: props.run.generation }} />
      <If when={props.run.worker_id}>{(id) => <DetailValue label={t('worker_id')} value={id()} />}</If>
      <Each of={artifacts()} key={(artifact) => artifact.id}>{(artifact) =>
        <View style={{ gap: 16 }}>
          <If when={artifact().id === 'pybamm-result'}><DetailValue label={t('source')} value={t('pybamm_worker_result')} /></If>
          <If when={artifact().manifest_digest}>
            {(digest) => <DetailValue label={t('manifest_sha_256')} value={digest().replace(/^sha256:/, '')} />}
          </If>
          <Each of={artifact().files ?? []} key={(file) => file.id}>{(file) =>
            <DetailValue label={`${file().path} · SHA-256`} value={file().sha256.replace(/^sha256:/, '')} />
          }</Each>
        </View>
      }</Each>
      <If when={props.compact || props.run.conversation}>
        <Label text={t('task_inputs')} size={18} bold />
        <TaskSpec task={props.detail.task} />
        <RunEvents detail={props.detail} />
      </If>
    </DetailsSheet>
    <If when={props.compact} else={
      <>
        <If when={!props.run.conversation}><Label text={status().label} bold /></If>
        <If when={props.run.conversation ? undefined : observation()}>{(seen) => <Label text={seen().outcome} tone="muted" />}</If>
      </>
    }>
      <If when={mobile()} else={
        <>
          <StatusChip text={status().label} tone={status().tone} />
          <If when={props.run.conversation ? undefined : lastEvent()}>{(event) =>
            <View style={{ gap: 4, padding: 12, borderRadius: 12, backgroundColor: colors()['surface-muted'] }}>
              <Label text={t('last_recorded_activity')} tone="muted" />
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
              <Text role="header" accessibilityLevel={1} style={{ fontSize: 26, fontWeight: '700', letterSpacing: -0.6,
                color: colors().text }}>{props.detail.task.title}</Text>
            </View>
          </View>
          <If when={props.run.status !== 'succeeded' ? props.run.summary : undefined}>{(summary) =>
            <Label text={summary()} tone="muted" size={16} />
          }</If>
          <If when={props.run.conversation ? undefined : lastEvent()}>{(event) =>
            <View style={{ gap: 4, marginTop: 5, paddingLeft: 12, borderLeftWidth: 2, borderColor: colors()['info-bg'] }}>
              <Label text={t('last_recorded_activity')} tone="muted" size={13} bold />
              <Label text={event().text?.trim() || event().kind.replaceAll('_', ' ')} size={16} lines={3} />
            </View>
          }</If>
        </View>
      </If>
      <If when={observationNotice()}><Label text={observationNotice()} tone="muted" /></If>
      <If when={loading() && !props.taskLoading}><Label text={t('checking_run_updates_and_artifacts_busy')} tone="muted" /></If>
    </If>
    <If when={props.run.conversation}><ConversationReview host={props.host} detail={props.detail} syncStatus={props.refreshTask} /></If>
    <If when={props.run.status === 'running'}>
      <RunApprovals host={props.host} run={props.run} items={approvals()} error={approvalError()} refresh={refreshApprovals} />
    </If>
    <If when={observeError()}><Label text={observeError()} tone="error" /></If>
    <If when={props.actionError}><Label text={props.actionError} tone="error" /></If>
    <If when={!mobile() ? props.run.summary : undefined}>{(summary) => <Label text={summary()} />}</If>
    <If when={!props.compact && !props.run.conversation}>
      <TaskSpec task={props.detail.task} />
      <RunEvents detail={props.detail} />
    </If>
    <If when={(!ios && !props.compact && !props.run.conversation) || error() || observeError()}>
      <Action text={loading() || props.taskLoading ? t('refreshing_busy') : t('refresh_run_and_artifacts')}
        disabled={loading() || props.taskLoading} onPress={refreshRun} />
    </If>
    <If when={!ios && !props.compact && !props.run.conversation}>
      <Action text={t('run_details')} onPress={() => details.set(true)} />
      <Action text={t('dispatch_this_task')} onPress={props.dispatchTask} />
      <Action text={t('cancel_run')} onPress={props.cancelTask} disabled={props.acting} />
      <Action text={t('release_claim')} onPress={props.releaseTask} disabled={props.acting} />
    </If>
    <View style={{ marginBottom: mobile() ? -12 : 0 }}>
      <If when={mobile()} else={<Label text={t('artifacts')} size={18} bold />}>
        <Text role="header" accessibilityLevel={2} style={{ fontSize: 22, fontWeight: '700', color: colors().text }}>{t('files')}</Text>
      </If>
    </View>
    <If when={error()}><Label text={error()} tone="error" /></If>
    <If when={!loading() && !error() && artifacts()?.length === 0}>
      <Label text={props.compact && active() ? t('no_artifacts_published_yet') : t('no_artifacts_have_been_published_for_this')} tone="muted" />
    </If>
    <Each of={artifacts()} key={(value) => value.id}>{(artifact) => {
      const missing = () => artifact().missing?.join(', ');
      const partial = () => artifact().outcome === 'partial' || !!missing();
      const publication = () => {
        const { phase, outcome, files, missing: missingPaths } = artifact();
        if (mobile() && phase === 'committed' && missingPaths?.length) {
          const counts = t('file_counts', { available: files.length, missing: missingPaths.length });
          return artifact().id === 'pybamm-result' ? `${t('pybamm_worker_result')} · ${counts}` : counts;
        }
        if (artifact().id === 'pybamm-result') return t('pybamm_worker_result');
        if (props.compact) {
          if (phase === 'reserved') return t('awaiting_publication');
          if (phase === 'collecting') return t('collecting_artifacts');
          if (phase === 'committed') {
            return (mobile() ? partial() : outcome === 'partial') ? t('partially_published') : t('published');
          }
        }
        return [phase, outcome].filter(Boolean).join(' · ');
      };
      return <If when={mobile()} else={
        <View style={{ gap: 8 }}>
          <Label text={publication()} bold />
          <If when={missing()}>{(names) => <Label text={t('missing_paths', { paths: names() })} tone="muted" />}</If>
          <If when={artifact().files.length}>
            <RowGroup>
              <Each of={artifact().files} key={file => file.id}>{(file) =>
                <NameStatusRow name={artifactFileName(file().path)}
                  status={viewerOpensInShell(viewerKind(artifactFileName(file().path))) ? undefined : t('desktop')}
                  disabled={reading()} onPress={() => open(artifact(), file())} />
              }</Each>
            </RowGroup>
          </If>
        </View>
      }>
        <View style={{ gap: 4 }}>
          <If when={artifact().id === 'pybamm-result' || artifact().phase !== 'committed' || partial()}>
            <Text style={{ fontSize: 14, fontWeight: '600', color: partial() ? colors().warning : colors()['text-muted'] }}>
              {publication()}
            </Text>
          </If>
          <RowGroup>
            <Each of={artifact().files} key={file => file.id}>{(file) => {
              const name = () => artifactFileName(file().path);
              const desktop = () => !viewerOpensInShell(viewerKind(name()));
              return <Button accessibilityLabel={desktop() ? `${name()}, ${t('desktop')}` : name()} disabled={reading()}
                onPress={() => open(artifact(), file())} style={{ flexDirection: 'row', alignItems: 'center', gap: 14,
                  minHeight: 52, paddingHorizontal: 14, paddingVertical: 9 }}
                activeStyle={{ backgroundColor: colors()['surface-pressed'] }}
                focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}>
                <Image accessibilityElementsHidden src={fileText} style={{ width: 24, height: 24, tintColor: colors().text }} />
                <Text style={{ flex: 1, minWidth: 0, fontSize: 18, fontWeight: '600',
                  color: reading() ? colors()['disabled-text'] : colors().text }}>{name()}</Text>
                <If when={desktop()}><Label text={t('desktop')} tone="muted" size={13} /></If>
                <Text accessibilityElementsHidden style={{ fontSize: 22, color: colors().link }}>›</Text>
              </Button>;
            }}</Each>
            <Each of={artifact().missing ?? []}>{(path) =>
              <View style={{ flexDirection: 'row', alignItems: 'center', gap: 14,
                minHeight: 52, paddingHorizontal: 14, paddingVertical: 9 }}>
                <Image accessibilityElementsHidden src={fileText} style={{ width: 24, height: 24, tintColor: colors()['text-muted'] }} />
                <Text style={{ flex: 1, minWidth: 0, fontSize: 17, color: colors()['text-muted'] }}>{path()}</Text>
                <Text style={{ fontSize: 14, color: colors().warning }}>{t('missing')}</Text>
              </View>
            }</Each>
          </RowGroup>
        </View>
      </If>;
    }}</Each>
    <If when={previewError()}><Label text={previewError()} tone="error" /></If>
    <If when={mobile()}>
      <View style={{ borderTopWidth: 0.5, borderColor: colors().border, paddingTop: 8 }}>
        <View style={{ alignSelf: 'flex-start', marginLeft: -12 }}>
          <Action text={t('run_details_link')} accessibilityLabel={t('run_details')} plain onPress={() => details.set(true)} />
        </View>
      </View>
    </If>
  </View>;
}
