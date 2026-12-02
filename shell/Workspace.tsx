import type { OpenResearchLink } from './research-link';
import { effect, horizontalSizeClass, Image, keyboardFrame, type JSX, Notifications, Picker, platform, Scroll, signal, Storage, Text, View, windowSize } from 'nsh';
import { Button, MenuButton, Tab, Tabs } from 'nsh/base';
import { TabBar } from 'nsh/mobile';
import {
  boundDeliveryKinds, detailFromTask, type AppHost, type CampaignSummary, type Contribution,
  type Delivery, type Detail, type GitHubStatus, type Task, type WebSourceSummary,
} from './app-host';
import { paperDocument } from './reader/document';
import { MAX_DEVICE_BYTES } from '../packages/app-sdk/src/device-files.mjs';
import { sharedPaperDownloads, type DownloadedPaper } from './shared-paper-downloads';
import { PaperReader, type PaperSource } from './PaperReader';
import { Runs } from './Runs';
import { ProjectPaperLibrary } from './ProjectPaperLibrary';
import { AgentStart } from './AgentConversation';
import { ProjectApprovalActivity } from './ProjectApprovalActivity';
import {
  Action, colors, DetailsSheet, DetailValue, Field, ios, Label, mobileResearchSurface, MoreMenu, NameStatusRow,
  ObservatoryBackdrop, RowGroup, RunTimelineMarker, RunTimelineStatus, runStatusPresentation,
} from './ui';
import { SharedNotebook } from './SharedNotebook';
import { researchWorkspaceApps } from './viewer';
import folderIcon from './assets/icons.generated/folder.svg';
import paperIcon from './assets/icons.generated/file-text.svg';
import runsIcon from './assets/icons.generated/layout-list.svg';
import agentIcon from './assets/icons.generated/message-circle.svg';

type Page = 'Overview' | 'Paper' | 'Runs' | 'Agent';
type ProjectMenuActions = { openApp: (id: string) => void; refresh: () => void; refreshing: () => boolean };
const pages: Page[] = ['Overview', 'Paper', 'Runs', 'Agent'];
const pageIcons = { Overview: folderIcon, Paper: paperIcon, Runs: runsIcon, Agent: agentIcon };
const compactTaskPreviewLimit = 4;
const apps = researchWorkspaceApps();
const tabs = [
  { title: 'Overview', icon: 'square.grid.2x2' },
  { title: 'Paper', icon: 'doc.text' },
  { title: 'Runs', icon: 'list.bullet.rectangle' },
  { title: 'Agent', icon: 'bubble.left' },
];

export function Workspace(props: { host: AppHost; opened?: OpenResearchLink; consumeLink: () => void; signOut: () => void; showPrivacy: () => void; initialProject?: string; openLocal: (project: string | undefined) => void }) {
  const project = signal(props.initialProject ?? props.host.projects[0]);
  const page = signal<Page>('Overview');
  effect(() => {
    const link = props.opened;
    if (link) {
      project.set(link.project);
      page.set(link.kind === 'paper' ? 'Paper' : 'Runs');
    }
  });
  const compact = () => windowSize().width < 760 || (ios && (platform.idiom === 'phone' || horizontalSizeClass() === 'compact'));

  const alertSheet = signal(false);
  const alerts = signal(false);
  const alertError = signal('');
  const changingAlerts = signal(false);
  const alertKey = 'approval-alerts.v1:' + JSON.stringify([props.host.origin, props.host.clientId]);
  const restoringAlerts = signal(true);
  void Storage.getItem(alertKey).then(async value => {
    if (value === 'on') alerts.set(await Notifications.permission() === 'granted');
  }).catch(() => alertError.set('Could not read the notification setting.'))
    .finally(() => restoringAlerts.set(false));

  async function toggleAlerts() {
    if (changingAlerts() || restoringAlerts()) return;
    changingAlerts.set(true);
    alertError.set('');
    try {
      const enabled = !alerts();
      if (enabled) {
        const permission = await Notifications.requestPermission();
        if (permission !== 'granted') {
          alertError.set(permission === 'denied' ? 'Notifications are disabled in system settings.' : 'Notifications are unavailable here.');
          return;
        }
      }
      await Storage.setItem(alertKey, enabled ? 'on' : 'off');
      alerts.set(enabled);
    } catch {
      alertError.set('Could not change approval notifications.');
    } finally {
      changingAlerts.set(false);
    }
  }

  function selectProject(id: string) {
    if (project() === id) return;
    page.set('Overview');
    project.set(id);
  }

  function WorkspaceMenu(menu: { projectActions?: ProjectMenuActions }) {
    const appSheet = signal(false);
    return <>
      <MoreMenu label="Workspace actions" items={[
        ...(menu.projectActions ? [{ id: 'project-apps', label: 'Project apps', inline: ios,
          items: ios ? apps.map(app => ({ id: app.app, label: app.status === 'desktop' ? `${app.title} · Desktop` : app.title,
            icon: app.app === 'paper-agent' ? 'doc.text' : app.app === 'scientific-viewer' ? 'chart.xyaxis.line' : 'book.closed' })) : undefined }] : []),
        ...(!ios && menu.projectActions ? [{ id: 'refresh', label: menu.projectActions.refreshing() ? 'Refreshing…' : 'Refresh',
          disabled: menu.projectActions.refreshing() }] : []),
        { id: 'alerts', label: 'Approval notifications', icon: 'bell' },
        { id: 'local', label: 'Local papers', icon: 'doc.text' },
        { id: 'privacy', label: 'Privacy policy', icon: 'hand.raised' },
        { id: 'disconnect', label: 'Disconnect', icon: 'rectangle.portrait.and.arrow.right' },
      ]} select={id => {
        if (id === 'alerts') alertSheet.set(true);
        else if (id === 'local') props.openLocal(project());
        else if (id === 'privacy') props.showPrivacy();
        else if (id === 'disconnect') props.signOut();
        else if (id === 'project-apps') appSheet.set(true);
        else if (id === 'refresh') menu.projectActions?.refresh();
        else menu.projectActions?.openApp(id);
      }} />
      <If when={!ios && menu.projectActions}>
        <DetailsSheet title="Project apps" open={appSheet()} close={() => appSheet.set(false)}>
          <RowGroup plain>
            <Each of={apps} key={app => app.app}>{(app) =>
              <NameStatusRow name={app().title} plain status={app().status === 'desktop' ? 'Desktop' : undefined}
                onPress={() => { appSheet.set(false); menu.projectActions?.openApp(app().app); }} />
            }</Each>
          </RowGroup>
        </DetailsSheet>
      </If>
    </>;
  }

  function CompactToolbar(toolbar: { projectActions?: ProjectMenuActions }) {
    const overview = () => mobileResearchSurface(compact()) && !!toolbar.projectActions && page() === 'Overview';
    const projectLabel = () => project() ? `Switch project, current project ${project()}` : 'Switch project';
    const projectItems = () => props.host.projects.map(id => ({ id, label: id, checked: id === project() }));
    return <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8,
      paddingHorizontal: overview() ? 24 : ios ? 20 : 16, paddingTop: overview() || ios ? 8 : 4, paddingBottom: overview() || ios ? 8 : 4,
      backgroundColor: overview() ? 'transparent' : ios ? colors().bg : colors().surface }}>
      <If when={ios} else={
        <MoreMenu label={projectLabel()} title="Switch project" triggerText={project() || 'Projects'}
          disabled={!project()} items={projectItems()} select={selectProject} />
      }>
        <MenuButton accessibilityLabel={projectLabel()} title="Switch project"
          disabled={!project()} items={projectItems()} onSelect={({ id }) => selectProject(id)}
          style={{ minHeight: 44, flexShrink: 1, minWidth: 0, flexDirection: 'row', alignItems: 'center',
            gap: 8, paddingHorizontal: overview() ? 0 : 14, borderRadius: 22,
            backgroundColor: overview() ? 'transparent' : colors()['surface-muted'] }}>
          <Text style={{ color: colors().text, fontSize: overview() ? 19 : 15, fontWeight: '600',
            flexShrink: 1, numberOfLines: 1, textOverflow: 'ellipsis' }}>{project() || 'Projects'}</Text>
          <If when={project()}><Text style={{ color: colors().link, fontSize: 15, fontWeight: '600' }}>⌄</Text></If>
        </MenuButton>
      </If>
      <WorkspaceMenu projectActions={overview() ? toolbar.projectActions : undefined} />
    </View>;
  }

  return <View style={{ flex: 1, flexDirection: compact() ? 'column' : 'row' }}>
    <DetailsSheet title="Approval notifications" open={alertSheet()} close={() => alertSheet.set(false)}>
      <Label text="Show a notification when a Worker in the current project needs approval while this workspace is in the foreground." />
      <Action text={alerts() ? 'Turn off notifications' : 'Enable notifications'} primary disabled={changingAlerts() || restoringAlerts()} onPress={toggleAlerts} />
      <If when={alertError()}><Label text={alertError()} tone="error" /></If>
    </DetailsSheet>
    <If when={!compact()}>
      <View style={{ width: 224, gap: 12, padding: 16, backgroundColor: colors()['surface-muted'] }}>
        <If when={ios} else={
          <>
            <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
              <Label text="Pero" size={24} bold />
              <Action text="Disconnect" onPress={props.signOut} />
            </View>
            <Action text="Local papers" onPress={() => props.openLocal(project())} />
            <Label text="Projects" size={18} bold />
          </>
        }>
          <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
            <Label text="Projects" size={18} bold />
            <WorkspaceMenu />
          </View>
        </If>
        <Scroll style={{ flex: 1 }}>
          <View style={{ gap: 8 }}>
            <Each of={props.host.projects}>{(id) =>
              <Action text={id()} plain={ios} selected={project() === id()} onPress={() => selectProject(id())} />
            }</Each>
            <If when={ios && project()}>
              <View style={{ marginVertical: 4, height: 1, backgroundColor: colors().border }} />
              <Each of={pages}>{(item) =>
                <Action text={item()} plain selected={page() === item()} onPress={() => page.set(item())} />
              }</Each>
            </If>
          </View>
        </Scroll>
        <If when={!ios}><Label text={props.host.name} tone="muted" /></If>
      </View>
    </If>
    <If when={!project()}>
      <View style={{ flex: 1 }}>
        <If when={compact()}><CompactToolbar /></If>
        <View style={{ padding: 24 }}><Label text="This client has no shared projects." /></View>
      </View>
    </If>
    <Each of={project() ? [project()] : []}>{(id) =>
      <Project host={props.host} id={id()} opened={props.opened} consumeLink={props.consumeLink} page={page()} alerts={alerts()} setPage={page.set}
        compact={compact()} compactToolbar={actions => <CompactToolbar projectActions={actions} />} />
    }</Each>
  </View>;
}

function Project(props: {
  host: AppHost; id: string; opened?: OpenResearchLink; consumeLink: () => void; page: Page; alerts: boolean; setPage: (page: Page) => void;
  compact: boolean; compactToolbar: (actions: ProjectMenuActions) => JSX.Element;
}) {
  const paper = signal<PaperSource>();
  const viewer = signal<PaperSource>();
  const notebook = signal(false);
  const tasks = signal<Task[]>();
  const error = signal('');
  const loading = signal(false);
  const selected = signal<Detail>();
  const returnToOverview = signal(false);
  const taskLoading = signal(false);
  const taskError = signal('');
  const sources = signal<WebSourceSummary[]>();
  const sourceError = signal('');
  const campaigns = signal<CampaignSummary[]>();
  const campaignError = signal('');
  const deliveries = signal<Delivery[]>();
  const deliveryError = signal('');
  const contributions = signal<Contribution[]>();
  const contributionError = signal('');
  const github = signal<GitHubStatus>();
  const githubError = signal('');
  const sheet = signal<{ title: string; rows: { label: string; value: string }[]; error?: string }>();
  let taskRequest = 0;
  effect(() => {
    const link = props.opened;
    if (link?.kind !== 'run' || link.project !== props.id) return;
    ++taskRequest;
    taskLoading.set(false);
    taskError.set('');
    viewer.set(undefined);
    selected.set(link.detail);
    returnToOverview.set(false);
    props.consumeLink();
  });

  function fail(err: unknown, fallback: string) {
    return err instanceof Error ? err.message : fallback;
  }

  async function load<T>(work: () => Promise<T>, set: (value: T) => void, setError: (message: string) => void, fallback: string) {
    try {
      set(await work());
      setError('');
    } catch (err) {
      setError(fail(err, fallback));
    }
  }

  async function refresh() {
    if (loading()) return;
    loading.set(true);
    error.set('');
    try {
      await Promise.all([
        load(() => props.host.tasks(props.id), tasks.set, error.set, 'Could not load tasks.'),
        load(() => props.host.webSources(props.id), sources.set, sourceError.set, 'Could not load web sources.'),
        load(() => props.host.campaigns(props.id), campaigns.set, campaignError.set, 'Could not load campaigns.'),
        load(() => props.host.deliveries(props.id), deliveries.set, deliveryError.set, 'Could not load deliveries.'),
        load(() => props.host.contributions(props.id), contributions.set, contributionError.set, 'Could not load contributions.'),
        load(() => props.host.githubStatus(), github.set, githubError.set, 'Could not load GitHub status.'),
      ]);
    } finally {
      loading.set(false);
    }
  }
  void refresh();

  async function openSheet(title: string, rows: () => Promise<{ label: string; value: string }[]>) {
    sheet.set({ title, rows: [] });
    try {
      sheet.set({ title, rows: await rows() });
    } catch (err) {
      sheet.set({ title, rows: [], error: fail(err, 'Could not load details.') });
    }
  }

  function rows(entries: [string, string | undefined][]) {
    return entries.filter((entry): entry is [string, string] => !!entry[1]).map(([label, value]) => ({ label, value }));
  }

  const githubRepos = () => github()?.repositories.filter(repo => repo.project_id === props.id) ?? [];
  async function refreshTask() {
    const current = selected();
    if (!current) return;
    const request = ++taskRequest;
    taskLoading.set(true);
    taskError.set('');
    try {
      const detail = await props.host.task(current.task.id);
      if (request === taskRequest) selected.set(detail);
    } catch (err) {
      if (request === taskRequest) taskError.set(err instanceof Error ? err.message : 'Could not load the run.');
    } finally {
      if (request === taskRequest) taskLoading.set(false);
    }
  }

  function selectTask(task?: Task) {
    ++taskRequest;
    selected.set(task ? detailFromTask(task) : undefined);
    taskError.set('');
    taskLoading.set(false);
    if (task) void refreshTask();
    else if (returnToOverview()) {
      returnToOverview.set(false);
      props.setPage('Overview');
    }
  }

  function openRuns(task: Task) {
    returnToOverview.set(true);
    selectTask(task);
    props.setPage('Runs');
  }

  function openRunList() {
    returnToOverview.set(false);
    selectTask();
    props.setPage('Runs');
  }

  function openApp(app: string) {
    if (app === 'paper-agent') props.setPage('Paper');
    else if (app === 'scientific-viewer') props.setPage('Runs');
    else if (app === 'notebook') notebook.set(true);
  }

  const mobile = () => mobileResearchSurface(props.compact);
  const activeTask = () => {
    if (!mobile()) return undefined;
    const current = tasks() ?? [];
    return current.find(task => task.run?.status === 'running') ??
      current.find(task => task.run?.status === 'queued' || task.run?.status === 'cancel_requested');
  };
  const recentTasks = () => {
    const current = tasks() ?? [];
    if (!props.compact) return current;
    const active = activeTask();
    return active
      ? [active, ...current.filter(task => task.id !== active.id).slice(0, compactTaskPreviewLimit - 1)]
      : current.slice(0, compactTaskPreviewLimit);
  };
  const showingApp = () => (props.page === 'Paper' && paper()) || (props.page === 'Runs' && viewer());
  const showingDetail = () => showingApp() || (props.page === 'Runs' && selected());
  const observatory = () => mobile() && (props.page === 'Overview' || (props.page === 'Runs' && !!selected() && !viewer()));

  return <View style={{ flex: 1, minWidth: 0, gap: ios || props.compact ? 0 : 12,
    padding: ios || props.compact ? 0 : 16, backgroundColor: colors().bg }}>
    <If when={observatory()}><ObservatoryBackdrop subdued={props.page === 'Runs'} /></If>
    <If when={props.compact && !showingDetail()}>{props.compactToolbar({ openApp, refresh, refreshing: loading })}</If>
    <ProjectApprovalActivity host={props.host} project={props.id} visible={props.page === 'Overview'} alerts={props.alerts} open={openRuns} />
    <If when={!ios && !props.compact}>
      <Label text={props.id} size={24} bold />
      <View style={{ flexDirection: 'row', gap: 8 }}>
        <Each of={pages}>{(item) =>
          <Action text={item()} selected={props.page === item()} onPress={() => props.setPage(item())} />
        }</Each>
      </View>
    </If>
    <View style={{ flex: 1, minHeight: 0, backgroundColor: observatory() ? 'transparent' : colors().surface,
      borderRadius: ios || props.compact ? 0 : 12, overflow: 'hidden' }}>
      <If when={props.page === 'Overview'}>
        <Scroll style={{ flex: 1, backgroundColor: mobile() ? 'transparent' : colors().bg }}
          refreshing={ios && loading()} onRefresh={ios ? refresh : undefined}>
          <View style={{ paddingHorizontal: mobile() ? 24 : ios ? 20 : 16, paddingTop: mobile() ? 32 : ios ? 12 : 16,
            paddingBottom: ios ? 24 : 16, gap: mobile() ? 20 : ios ? 28 : 24 }}>
            <View style={{ gap: mobile() ? 0 : 8 }}>
              <If when={!mobile()}>
                <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: 4 }}>
                  <Label text="Recent tasks" size={ios ? 21 : 18} bold />
                  <If when={!ios}>
                    <Action text={loading() ? 'Refreshing…' : 'Refresh'} plain disabled={loading()} onPress={refresh} />
                  </If>
                </View>
              </If>
              <If when={error()}>
                <View style={{ gap: 4, alignItems: 'flex-start' }}>
                  <Label text={error()} tone="error" />
                  <If when={ios || mobile()}><Action text="Retry" plain disabled={loading()} onPress={refresh} /></If>
                </View>
              </If>
              <If when={(ios || mobile()) && !tasks() && loading()}><Label text="Loading tasks…" tone="muted" /></If>
              <If when={tasks()?.length === 0}><Label text="No tasks in this project yet." tone="muted" /></If>
              <If when={!!recentTasks().length}>
                <RowGroup plain={mobile()}>
                  <Each of={recentTasks()} key={(task) => task.id}>{(task, index) => {
                    const state = () => task().run?.status ?? task().state;
                    const status = () => runStatusPresentation(state());
                    const featured = () => activeTask()?.id === task().id;
                    return <If when={mobile()} else={
                      <NameStatusRow name={task().title} status={status().label} tone={status().tone}
                        divider={ios && index() > 0} onPress={() => openRuns(task())} />
                    }>
                      <Button accessibilityLabel={`${task().title}, ${status().label}`} onPress={() => openRuns(task())}
                        style={{ flexDirection: 'row', alignItems: 'stretch', gap: 16, minHeight: featured() ? 110 : 80 }}
                        activeStyle={{ backgroundColor: colors()['surface-pressed'] }}
                        focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}>
                        <RunTimelineMarker status={state()} />
                        <View style={{ flex: 1, minWidth: 0, gap: 6, justifyContent: 'center', paddingVertical: 10 }}>
                          <RunTimelineStatus status={state()} />
                          <Text style={{ color: colors().text, fontSize: featured() ? 27 : 20,
                            fontWeight: featured() ? '600' : '400', letterSpacing: featured() ? -0.6 : -0.2 }}>{task().title}</Text>
                          <If when={featured()}>
                            <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
                              <Text style={{ fontSize: 16, fontWeight: '600', color: colors().link }}>View run</Text>
                              <Text style={{ fontSize: 18, color: colors().link }}>→</Text>
                            </View>
                          </If>
                        </View>
                      </Button>
                    </If>;
                  }}</Each>
                  <If when={props.compact && (tasks()?.length ?? 0) > compactTaskPreviewLimit}>
                    <NameStatusRow name="View all runs" plain={mobile()} divider={ios} onPress={openRunList} />
                  </If>
                </RowGroup>
              </If>
            </View>
            <If when={!mobile()}>
              <View style={{ gap: 8 }}>
                <Label text="Apps" size={ios ? 15 : 18} tone={ios ? 'muted' : undefined} bold />
                <RowGroup>
                  <Each of={apps} key={(item) => item.app}>{(item, index) =>
                    <NameStatusRow name={item().title} status={item().status === 'desktop' ? 'Desktop' : undefined}
                      divider={ios && index() > 0} onPress={() => openApp(item().app)} />
                  }</Each>
                </RowGroup>
              </View>
            </If>
            <DetailsSheet title="Notebook" open={notebook()} close={() => notebook.set(false)}>
              <If when={notebook()}><SharedNotebook host={props.host} project={props.id} /></If>
            </DetailsSheet>
            <ProjectCatalog title="Web sources" error={sourceError()} count={sources()?.length}
              emptyText={props.compact ? undefined : 'No web sources in this project yet.'}>
              <Each of={sources()} key={(item) => item.id}>{(item, index) =>
                <NameStatusRow name={item().title} status={item().truncated ? 'Truncated' : undefined}
                  divider={ios && index() > 0} onPress={() =>
                  openSheet(item().title, async () => {
                    const detail = await props.host.webSource(props.id, item().id);
                    return rows([
                      ['URL', detail.source.url], ['Scope', detail.source.scope],
                      ['SHA-256', detail.sha256], ['Capture ID', detail.source.id],
                      ['Content', detail.source.content], ['Why collect it?', detail.source.reason],
                      ['Question', detail.source.question],
                    ]);
                  })} />
              }</Each>
            </ProjectCatalog>
            <ProjectCatalog title="Campaigns" error={campaignError()} count={campaigns()?.length}
              emptyText={props.compact ? undefined : 'No campaigns in this project yet.'}>
              <Each of={campaigns()} key={(item) => item.id}>{(item, index) =>
                <NameStatusRow name={item().title} divider={ios && index() > 0} onPress={() =>
                  openSheet(item().title, async () => {
                    const detail = await props.host.campaign(props.id, item().id);
                    return rows([
                      ['Campaign ID', detail.id], ['Phase', detail.phase],
                      ['Plan SHA-256', detail.plan_digest], ['Workflow', detail.workflow_run_id],
                      ['Trials', detail.trial_titles.join('\n') || undefined],
                      ['Reviewer', detail.can_review ? 'This client may review on Desktop' : 'Review stays on Desktop'],
                    ]);
                  })} />
              }</Each>
            </ProjectCatalog>
            <ProjectCatalog title="Deliveries" error={deliveryError()} count={deliveries()?.length}
              emptyText={props.compact ? undefined : 'No coding deliveries in this project yet.'}>
              <Each of={deliveries()} key={(item) => item.id}>{(item, index) =>
                <NameStatusRow name={item().title} divider={ios && index() > 0} onPress={() =>
                  openSheet(item().title, async () => {
                    const detail = await props.host.delivery(props.id, item().id);
                    const evidence = await Promise.all(boundDeliveryKinds(detail).map(async kind => {
                      try {
                        const preview = await props.host.deliveryEvidence(props.id, detail.id, kind);
                        return { kind, preview };
                      } catch (err) {
                        return { kind, error: fail(err, 'Could not load evidence.') };
                      }
                    }));
                    return [
                      ...rows([
                        ['Delivery ID', detail.id], ['Base SHA', detail.base_sha],
                        ['Campaign ID', detail.campaign_id], ['Created', detail.created_at],
                      ]),
                      ...evidence.flatMap(entry => rows([
                        [entry.kind, entry.preview?.path ?? entry.kind],
                        [`${entry.kind} SHA-256`, entry.preview?.sha256 ?? detail[entry.kind]?.sha256],
                        [entry.kind === 'proposal' ? 'Proposal' : entry.kind === 'candidate' ? 'Candidate'
                          : entry.kind === 'approval' ? 'Approval' : 'Report',
                        entry.preview?.content ?? entry.error],
                      ])),
                    ];
                  })} />
              }</Each>
            </ProjectCatalog>
            <ProjectCatalog title="Contributions" error={contributionError()} count={contributions()?.length}
              emptyText={props.compact ? undefined : 'No contributions in this project yet.'}>
              <Each of={contributions()} key={(item) => item.task_id}>{(item, index) =>
                <NameStatusRow name={item().title} status={item().state} divider={ios && index() > 0} onPress={() =>
                  openSheet(item().title, async () => {
                    const detail = await props.host.contribution(item().task_id);
                    return rows([
                      ['Task ID', detail.task_id], ['State', detail.state], ['Repository', detail.repository],
                      ['Source', detail.source_url], ['Description', detail.description],
                      ['Claimed by', detail.claimed_by?.name], ['Pull request', detail.pull_request?.url],
                    ]);
                  })} />
              }</Each>
            </ProjectCatalog>
            <ProjectCatalog title="GitHub" error={githubError()} count={githubRepos().length}>
              <Each of={githubRepos()} key={(item) => `${item.project_id}/${item.owner}/${item.repo}`}>{(item, index) =>
                <NameStatusRow name={`${item().owner}/${item().repo}`}
                  status={item().error ? 'Error' : item().partial ? 'Partial' : undefined}
                  tone={item().error ? 'error' : 'warning'} divider={ios && index() > 0}
                  onPress={() => void openSheet(`${item().owner}/${item().repo}`, async () => rows([
                    ['Project', item().project_id], ['Owner', item().owner], ['Repository', item().repo],
                    ['Required label', item().required_label || undefined],
                    ['Last synced', item().last_synced_at], ['Roadmap', item().roadmap_path],
                    ['Error', item().error],
                  ]))} />
              }</Each>
            </ProjectCatalog>
            <DetailsSheet title={sheet()?.title ?? ''} open={!!sheet()} close={() => sheet.set(undefined)}>
              <If when={sheet()?.error}><Label text={sheet()?.error ?? ''} tone="error" /></If>
              <If when={sheet() && !sheet()?.error && sheet()?.rows.length === 0}><Label text="Loading…" tone="muted" /></If>
              <Each of={sheet()?.rows}>{(row) =>
                <DetailValue label={row().label} value={row().value} />
              }</Each>
            </DetailsSheet>
          </View>
        </Scroll>
      </If>
      <If when={props.page === 'Agent'}><AgentStart host={props.host} project={props.id} open={task => { returnToOverview.set(false); props.setPage('Runs'); selectTask(task); void refresh(); }} /></If>
      <Paper host={props.host} project={props.id} visible={props.page === 'Paper'} opened={props.opened} consumeLink={props.consumeLink} source={paper()} setSource={paper.set} wide={!props.compact} />
      <Runs host={props.host} project={props.id} visible={props.page === 'Runs'}
        tasks={tasks()} listError={error()} listLoading={loading()} detail={selected()}
        selectTask={selectTask} refreshTasks={refresh} refreshTask={refreshTask} taskError={taskError()} taskLoading={taskLoading()}
        wide={!props.compact} viewer={viewer()} setViewer={viewer.set}
        backLabel={returnToOverview() ? 'Back to overview' : undefined} />
    </View>
    <If when={props.compact && (!ios || keyboardFrame().height === 0) && !showingApp()}>
      <If when={ios} else={
        <If when={mobile()} else={
          <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-around', gap: 4,
            paddingHorizontal: 12, paddingVertical: 6, backgroundColor: colors().surface,
            borderTopWidth: 1, borderColor: colors().border }}>
            <Each of={pages}>{(item) =>
              <View style={{ flex: 1, alignItems: 'center' }}>
                <Action text={item()} plain selected={props.page === item()} onPress={() => props.setPage(item())} />
              </View>
            }</Each>
          </View>
        }>
          <View style={{ alignItems: 'center', paddingHorizontal: 16, paddingTop: 6, paddingBottom: 12 }}>
            <Tabs accessibilityLabel="Workspace" orientation="horizontal"
              style={{ flexDirection: 'row', width: '100%', maxWidth: 370, alignItems: 'stretch', padding: 3,
                borderRadius: 30, borderWidth: 1, borderColor: colors().border, backgroundColor: colors().surface }}>
              <Each of={pages}>{(item) =>
                <Tab accessibilityLabel={item()} selected={props.page === item()} onPress={() => props.setPage(item())}
                  style={{ flex: 1, alignItems: 'center', justifyContent: 'center', minHeight: 48, borderRadius: 24, gap: 2 }}
                  focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}
                  selectedStyle={{ backgroundColor: colors()['accent-soft'] }}>
                  <Image src={pageIcons[item()]} accessibilityElementsHidden style={{ width: 19, height: 19,
                    tintColor: props.page === item() ? colors()['accent-text'] : colors()['text-muted'] }} />
                  <Text style={{ fontSize: 12, fontWeight: props.page === item() ? '600' : '400',
                    color: props.page === item() ? colors()['accent-text'] : colors().text }}>{item()}</Text>
                </Tab>
              }</Each>
            </Tabs>
          </View>
        </If>
      }>
        <View style={{ backgroundColor: observatory() ? 'transparent' : colors().bg }}>
          <TabBar items={tabs} selectedIndex={pages.indexOf(props.page)} onChange={({ index }) => props.setPage(pages[index])} />
        </View>
      </If>
    </If>
  </View>;
}

function ProjectCatalog(props: { title: string; error: string; count?: number; emptyText?: string; children: JSX.Element }) {
  return <If when={!!props.count || !!props.error || !!props.emptyText}>
    <View style={{ gap: 8 }}>
      <Label text={props.title} size={ios ? 15 : 18} tone={ios ? 'muted' : undefined} bold />
      <If when={props.error}><Label text={props.error} tone="error" /></If>
      <If when={!props.error && props.count === 0 && !!props.emptyText}>
        <Label text={props.emptyText ?? ''} tone="muted" />
      </If>
      <If when={!!props.count}><RowGroup>{props.children}</RowGroup></If>
    </View>
  </If>;
}

function Paper(props: {
  host: AppHost; project: string; visible: boolean; opened?: OpenResearchLink; consumeLink: () => void; source?: PaperSource; wide: boolean;
  setSource: (source: PaperSource | undefined) => void;
}) {
  const id = signal('');
  const revision = signal('');
  const error = signal('');
  const busy = signal<'import' | 'open'>();
  const byRevision = signal(false);
  const libraryVersion = signal(0);

  const store = sharedPaperDownloads(props.host.origin, props.host.clientId, props.project);
  const downloads = signal<DownloadedPaper[]>([]);

  async function loadDownloads() {
    downloads.set(await (await store).list());
  }
  void loadDownloads().catch(() => error.set('Could not load saved papers.'));

  function show(paperId: string, sha: string, source: Awaited<ReturnType<AppHost['readPaper']>>, title?: string) {
    props.setSource({
      html: paperDocument(source.body, ios), id: paperId, digest: source.digest, title, app: 'Paper Agent',
      location: 'Shared project', link: { kind: 'paper', origin: props.host.origin, project: props.project, id: paperId, revision: sha },
      highlights: input => props.host.highlights(props.project, paperId, sha, input),
      renderPage: (page, rects) => paperDocument(source.body, ios, { page, rects }),
      keepOnDevice: async () => {
        const grant = await props.host.checkPaperDownload(props.project, paperId, sha);
        if (grant !== 'available') throw new Error('Connect to the shared project to save this revision.');
        await (await store).save({ id: paperId, digest: sha, title: title ?? paperId, size: source.body.length }, source.body);
        await loadDownloads();
      },
    });
  }

  async function read(paperId: string, sha: string, title?: string) {
    show(paperId, sha, await props.host.readPaper(props.project, paperId, sha), title);
  }

  effect(() => {
    const link = props.opened;
    if (link?.kind !== 'paper' || link.project !== props.project) return;
    show(link.id, link.revision, link.source);
    props.consumeLink();
  });

  async function openDownload(paper: DownloadedPaper) {
    if (busy()) return;
    busy.set('open');
    error.set('');
    try {
      const available = await props.host.checkPaperDownload(props.project, paper.id, paper.digest);
      const library = await store;
      if (available === 'denied' || available === 'project_denied') {
        const removed = available === 'project_denied' ? await library.list() : [paper];
        for (const entry of removed) await library.remove(entry);
        await loadDownloads();
        throw new Error('Access to this revision ended. The saved copy was removed.');
      }
      const body = await library.read(paper);
      props.setSource({ html: paperDocument(body, ios), id: paper.id, digest: paper.digest,
        link: { kind: 'paper', origin: props.host.origin, project: props.project, id: paper.id, revision: paper.digest },
        title: paper.title, app: 'Paper Agent', location: available === 'offline' ? 'Offline · Saved on this device' : 'Saved on this device' });
    } catch (err) {
      error.set(err instanceof Error ? err.message : 'Could not open the saved copy.');
    } finally {
      busy.set(undefined);
    }
  }

  async function open() {
    if (busy()) return;
    busy.set('open');
    error.set('');
    try {
      await read(id().trim(), revision().trim().toLowerCase());
    } catch (err) {
      error.set(err instanceof Error ? 'Could not open revision (' + err.message + ').' : 'Could not open revision.');
    } finally {
      busy.set(undefined);
    }
  }

  async function importPaper() {
    if (busy()) return;
    busy.set('import');
    error.set('');
    let imported = false;
    try {
      const [picked] = await Picker.pickFiles({ filters: [{ name: 'PDF', extensions: ['pdf'] }], maxSize: MAX_DEVICE_BYTES });
      if (!picked) return;
      if (picked.status === 'tooLarge') throw new Error('Choose a PDF under 32 MB.');
      if (!picked.file) throw new Error('Download the file to this device and choose it again.');
      const bytes = new Uint8Array(await picked.file.arrayBuffer());
      const provider = platform.os === 'web' ? 'browser' : platform.os === 'ios' || platform.os === 'android' ? 'native' : 'desktop';
      const receipt = await props.host.importPaper(props.project, provider, picked.name, bytes);
      id.set(receipt.paperId);
      revision.set(receipt.revision);
      imported = true;
      libraryVersion.update(version => version + 1);
      await read(receipt.paperId, receipt.revision, picked.name);
    } catch (err) {
      if (imported) byRevision.set(true);
      const message = err instanceof Error ? err.message : 'The server could not be reached.';
      error.set(imported ? 'PDF added. Open the saved revision again. ' + message : message === 'invalid_pdf' ? 'Choose a PDF file.' : 'Could not add PDF. ' + message);
    } finally {
      busy.set(undefined);
    }
  }

  const split = () => props.wide && props.source;
  return <If when={props.visible}>
    <View style={{ flex: 1, gap: 8, flexDirection: split() ? 'row' : 'column', minHeight: 0 }}>
      <If when={!props.source || props.wide}>
        <Scroll keyboardDismissMode="interactive" style={{ flex: 1, maxWidth: split() ? 360 : undefined }}>
          <View style={{ gap: ios ? 16 : 12, padding: ios ? 20 : 16, width: '100%', maxWidth: 640 }}>
            <Label text="Papers" size={ios ? 30 : 24} bold />
            <Action text={busy() === 'import' ? 'Adding PDF…' : 'Add PDF to project'} primary
              accessibilityLabel={`Add PDF to project ${props.project}`} disabled={!!busy()} onPress={importPaper} />
            <Each of={[libraryVersion()]}>{() =>
              <ProjectPaperLibrary host={props.host} project={props.project} busy={!!busy()} open={async paper => {
                if (busy()) return;
                busy.set('open');
                error.set('');
                try {
                  await read(paper.id, paper.revision, paper.title);
                } catch (err) {
                  error.set(err instanceof Error ? err.message : 'Could not open this revision.');
                } finally {
                  busy.set(undefined);
                }
              }} />
            }</Each>
            <Action text={byRevision() ? 'Hide revision fields' : 'Open by revision'} plain
              onPress={() => byRevision.set(!byRevision())} />
            <If when={byRevision()}>
              <Field name="Paper ID" value={id()} set={id.set} placeholder="rev_…" />
              <Field name="Revision SHA-256" value={revision()} set={revision.set} />
              <Action text={busy() === 'open' ? 'Opening…' : 'Open PDF'} onPress={open}
                disabled={!!busy() || !id().trim() || !/^[a-f0-9]{64}$/i.test(revision().trim())} />
            </If>
            <If when={downloads().length}>
              <Label text="Downloaded on this device" bold />
              <Each of={downloads()}>{paper => <View style={{ gap: 6, flexDirection: 'row', alignItems: 'center' }}>
                <View style={{ flex: 1, minWidth: 0 }}><Action text={paper().title} disabled={!!busy()} onPress={() => openDownload(paper())} /></View>
                <Action text="Remove" plain accessibilityLabel={`Remove ${paper().title} from this device`} disabled={!!busy()} onPress={async () => {
                  busy.set('open');
                  error.set('');
                  try {
                    await (await store).remove(paper());
                    await loadDownloads();
                  } catch {
                    error.set('Could not remove the saved copy.');
                  } finally {
                    busy.set(undefined);
                  }
                }} />
              </View>}</Each>
            </If>
            <If when={error()}><Label text={error()} tone="error" /></If>
          </View>
        </Scroll>
      </If>
      <If when={props.source}>{(source) =>
        <View style={{ flex: split() ? 2 : 1, minWidth: 0 }}>
          <PaperReader source={source()} back={() => props.setSource(undefined)} />
        </View>
      }</If>
    </View>
  </If>;
}
