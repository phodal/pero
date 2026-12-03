import { t } from 'nsh/i18n';
import type { OpenResearchLink } from './research-link';
import { effect, horizontalSizeClass, Image, keyboardFrame, type JSX, Notifications, Picker, platform, Scroll, signal, Storage, Text, View, windowSize } from 'nsh';
import { Button, MenuButton, Tab, Tabs } from 'nsh/base';
import { TabBar } from 'nsh/mobile';
import {
  boundDeliveryKinds, detailFromTask, type AppHost, type CampaignSummary, type Contribution,
  type Delivery, type Detail, type GitHubStatus, type Task, type WebSourceSummary,
} from './app-host';
import { paperDocument } from './reader/document';
import { MAX_DEVICE_BYTES } from '../../packages/app-sdk/src/host-client/device-files.ts';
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
const pageLabel = (page: Page) => t(({ Overview: 'overview', Paper: 'paper', Runs: 'runs', Agent: 'agent' } as const)[page]);
const pages: Page[] = ['Overview', 'Paper', 'Runs', 'Agent'];
const pageIcons = { Overview: folderIcon, Paper: paperIcon, Runs: runsIcon, Agent: agentIcon };
const compactTaskPreviewLimit = 4;
const apps = () => researchWorkspaceApps().map(app => ({ ...app,
  title: t(({ 'paper-agent': 'paper_agent', 'scientific-viewer': 'scientific_viewer', notebook: 'notebook' } as const)[app.app]),
}));
const tabs = () => [
  { title: t('overview'), icon: 'square.grid.2x2' },
  { title: t('paper'), icon: 'doc.text' },
  { title: t('runs'), icon: 'list.bullet.rectangle' },
  { title: t('agent'), icon: 'bubble.left' },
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
  }).catch(() => alertError.set(t('could_not_read_the_notification_setting')))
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
          alertError.set(permission === 'denied' ? t('notifications_are_disabled_in_system_settings') : t('notifications_are_unavailable_here'));
          return;
        }
      }
      await Storage.setItem(alertKey, enabled ? 'on' : 'off');
      alerts.set(enabled);
    } catch {
      alertError.set(t('could_not_change_approval_notifications'));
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
      <MoreMenu label={t('workspace_actions')} items={[
        ...(menu.projectActions ? [{ id: 'project-apps', label: t('project_apps'), inline: ios,
          items: ios ? apps().map(app => ({ id: app.app, label: app.status === 'desktop' ? `${app.title} · ${t('desktop')}` : app.title,
            icon: app.app === 'paper-agent' ? 'doc.text' : app.app === 'scientific-viewer' ? 'chart.xyaxis.line' : 'book.closed' })) : undefined }] : []),
        ...(!ios && menu.projectActions ? [{ id: 'refresh', label: menu.projectActions.refreshing() ? t('refreshing_busy') : t('refresh'),
          disabled: menu.projectActions.refreshing() }] : []),
        { id: 'alerts', label: t('approval_notifications'), icon: 'bell' },
        { id: 'local', label: t('local_papers'), icon: 'doc.text' },
        { id: 'privacy', label: t('privacy_policy'), icon: 'hand.raised' },
        { id: 'disconnect', label: t('disconnect'), icon: 'rectangle.portrait.and.arrow.right' },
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
        <DetailsSheet title={t('project_apps')} open={appSheet()} close={() => appSheet.set(false)}>
          <RowGroup plain>
            <Each of={apps()} key={app => app.app}>{(app) =>
              <NameStatusRow name={app().title} plain status={app().status === 'desktop' ? t('desktop') : undefined}
                onPress={() => { appSheet.set(false); menu.projectActions?.openApp(app().app); }} />
            }</Each>
          </RowGroup>
        </DetailsSheet>
      </If>
    </>;
  }

  function CompactToolbar(toolbar: { projectActions?: ProjectMenuActions }) {
    const overview = () => mobileResearchSurface(compact()) && !!toolbar.projectActions && page() === 'Overview';
    const projectLabel = () => project() ? t('switch_current_project', { project: project() }) : t('switch_project');
    const projectItems = () => props.host.projects.map(id => ({ id, label: id, checked: id === project() }));
    return <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8,
      paddingHorizontal: overview() ? 24 : ios ? 20 : 16, paddingTop: overview() || ios ? 8 : 4, paddingBottom: overview() || ios ? 8 : 4,
      backgroundColor: overview() ? 'transparent' : ios ? colors().bg : colors().surface }}>
      <If when={ios} else={
        <MoreMenu label={projectLabel()} title={t('switch_project')} triggerText={project() || t('projects')}
          disabled={!project()} items={projectItems()} select={selectProject} />
      }>
        <MenuButton accessibilityLabel={projectLabel()} title={t('switch_project')}
          disabled={!project()} items={projectItems()} onSelect={({ id }) => selectProject(id)}
          style={{ minHeight: 44, flexShrink: 1, minWidth: 0, flexDirection: 'row', alignItems: 'center',
            gap: 8, paddingHorizontal: overview() ? 0 : 14, borderRadius: 22,
            backgroundColor: overview() ? 'transparent' : colors()['surface-muted'] }}>
          <Text style={{ color: colors().text, fontSize: overview() ? 19 : 15, fontWeight: '600',
            flexShrink: 1, numberOfLines: 1, textOverflow: 'ellipsis' }}>{project() || t('projects')}</Text>
          <If when={project()}><Text style={{ color: colors().link, fontSize: 15, fontWeight: '600' }}>⌄</Text></If>
        </MenuButton>
      </If>
      <WorkspaceMenu projectActions={overview() ? toolbar.projectActions : undefined} />
    </View>;
  }

  return <View style={{ flex: 1, flexDirection: compact() ? 'column' : 'row' }}>
    <DetailsSheet title={t('approval_notifications')} open={alertSheet()} close={() => alertSheet.set(false)}>
      <Label text={t('show_a_notification_when_a_worker_in')} />
      <Action text={alerts() ? t('turn_off_notifications') : t('enable_notifications')} primary disabled={changingAlerts() || restoringAlerts()} onPress={toggleAlerts} />
      <If when={alertError()}><Label text={alertError()} tone="error" /></If>
    </DetailsSheet>
    <If when={!compact()}>
      <View style={{ width: 224, gap: 12, padding: 16, backgroundColor: colors()['surface-muted'] }}>
        <If when={ios} else={
          <>
            <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
              <Label text="Pero" size={24} bold />
              <Action text={t('disconnect')} onPress={props.signOut} />
            </View>
            <Action text={t('local_papers')} onPress={() => props.openLocal(project())} />
            <Label text={t('projects')} size={18} bold />
          </>
        }>
          <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
            <Label text={t('projects')} size={18} bold />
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
                <Action text={pageLabel(item())} plain selected={page() === item()} onPress={() => page.set(item())} />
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
        <View style={{ padding: 24 }}><Label text={t('this_client_has_no_shared_projects')} /></View>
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
        load(() => props.host.tasks(props.id), tasks.set, error.set, t('could_not_load_tasks')),
        load(() => props.host.webSources(props.id), sources.set, sourceError.set, t('could_not_load_web_sources')),
        load(() => props.host.campaigns(props.id), campaigns.set, campaignError.set, t('could_not_load_campaigns')),
        load(() => props.host.deliveries(props.id), deliveries.set, deliveryError.set, t('could_not_load_deliveries')),
        load(() => props.host.contributions(props.id), contributions.set, contributionError.set, t('could_not_load_contributions')),
        load(() => props.host.githubStatus(), github.set, githubError.set, t('could_not_load_github_status')),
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
      sheet.set({ title, rows: [], error: fail(err, t('could_not_load_details')) });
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
      if (request === taskRequest) taskError.set(err instanceof Error ? err.message : t('could_not_load_the_run'));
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
          <Action text={pageLabel(item())} selected={props.page === item()} onPress={() => props.setPage(item())} />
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
                  <Label text={t('recent_tasks')} size={ios ? 21 : 18} bold />
                  <If when={!ios}>
                    <Action text={loading() ? t('refreshing_busy') : t('refresh')} plain disabled={loading()} onPress={refresh} />
                  </If>
                </View>
              </If>
              <If when={error()}>
                <View style={{ gap: 4, alignItems: 'flex-start' }}>
                  <Label text={error()} tone="error" />
                  <If when={ios || mobile()}><Action text={t('retry')} plain disabled={loading()} onPress={refresh} /></If>
                </View>
              </If>
              <If when={(ios || mobile()) && !tasks() && loading()}><Label text={t('loading_tasks_busy')} tone="muted" /></If>
              <If when={tasks()?.length === 0}><Label text={t('no_tasks_in_this_project_yet')} tone="muted" /></If>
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
                        style={{ flexDirection: 'row', alignItems: 'stretch', gap: 16, minHeight: featured() ? 90 : 74 }}
                        activeStyle={{ backgroundColor: colors()['surface-pressed'] }}
                        focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}>
                        <RunTimelineMarker status={state()} />
                        <View style={{ flex: 1, minWidth: 0, gap: 6, justifyContent: 'center', paddingVertical: 10 }}>
                          <RunTimelineStatus status={state()} />
                          <Text style={{ color: colors().text, fontSize: featured() ? 24 : 18,
                            fontWeight: featured() ? '600' : '500', letterSpacing: featured() ? -0.6 : -0.2 }}>{task().title}</Text>
                        </View>
                        <Text accessibilityElementsHidden style={{ alignSelf: 'center', color: colors()['text-muted'], fontSize: 21 }}>›</Text>
                      </Button>
                    </If>;
                  }}</Each>
                  <If when={props.compact && (tasks()?.length ?? 0) > compactTaskPreviewLimit}>
                    <NameStatusRow name={t('view_all_runs')} plain={mobile()} divider={ios} onPress={openRunList} />
                  </If>
                </RowGroup>
              </If>
            </View>
            <If when={!mobile()}>
              <View style={{ gap: 8 }}>
                <Label text={t('apps')} size={ios ? 15 : 18} tone={ios ? 'muted' : undefined} bold />
                <RowGroup>
                  <Each of={apps()} key={(item) => item.app}>{(item, index) =>
                    <NameStatusRow name={item().title} status={item().status === 'desktop' ? t('desktop') : undefined}
                      divider={ios && index() > 0} onPress={() => openApp(item().app)} />
                  }</Each>
                </RowGroup>
              </View>
            </If>
            <DetailsSheet title={t('notebook')} open={notebook()} close={() => notebook.set(false)}>
              <If when={notebook()}><SharedNotebook host={props.host} project={props.id} /></If>
            </DetailsSheet>
            <ProjectCatalog title={t('web_sources')} error={sourceError()} count={sources()?.length}
              emptyText={ios || props.compact ? undefined : t('no_web_sources_in_this_project_yet')}>
              <Each of={sources()} key={(item) => item.id}>{(item, index) =>
                <NameStatusRow name={item().title} status={item().truncated ? t('truncated') : undefined}
                  divider={ios && index() > 0} onPress={() =>
                  openSheet(item().title, async () => {
                    const detail = await props.host.webSource(props.id, item().id);
                    return rows([
                      ['URL', detail.source.url], [t('scope'), detail.source.scope],
                      ['SHA-256', detail.sha256], [t('capture_id'), detail.source.id],
                      [t('content'), detail.source.content], [t('why_collect_it'), detail.source.reason],
                      [t('question'), detail.source.question],
                    ]);
                  })} />
              }</Each>
            </ProjectCatalog>
            <ProjectCatalog title={t('campaigns')} error={campaignError()} count={campaigns()?.length}
              emptyText={ios || props.compact ? undefined : t('no_campaigns_in_this_project_yet')}>
              <Each of={campaigns()} key={(item) => item.id}>{(item, index) =>
                <NameStatusRow name={item().title} divider={ios && index() > 0} onPress={() =>
                  openSheet(item().title, async () => {
                    const detail = await props.host.campaign(props.id, item().id);
                    return rows([
                      [t('campaign_id'), detail.id], [t('phase'), detail.phase],
                      [t('plan_sha_256'), detail.plan_digest], [t('workflow'), detail.workflow_run_id],
                      [t('trials'), detail.trial_titles.join('\n') || undefined],
                      [t('reviewer'), detail.can_review ? t('this_client_may_review_on_desktop') : t('review_stays_on_desktop')],
                    ]);
                  })} />
              }</Each>
            </ProjectCatalog>
            <ProjectCatalog title={t('deliveries')} error={deliveryError()} count={deliveries()?.length}
              emptyText={ios || props.compact ? undefined : t('no_coding_deliveries_in_this_project_yet')}>
              <Each of={deliveries()} key={(item) => item.id}>{(item, index) =>
                <NameStatusRow name={item().title} divider={ios && index() > 0} onPress={() =>
                  openSheet(item().title, async () => {
                    const detail = await props.host.delivery(props.id, item().id);
                    const evidence = await Promise.all(boundDeliveryKinds(detail).map(async kind => {
                      try {
                        const preview = await props.host.deliveryEvidence(props.id, detail.id, kind);
                        return { kind, preview };
                      } catch (err) {
                        return { kind, error: fail(err, t('could_not_load_evidence')) };
                      }
                    }));
                    return [
                      ...rows([
                        [t('delivery_id'), detail.id], [t('base_sha'), detail.base_sha],
                        [t('campaign_id'), detail.campaign_id], [t('created'), detail.created_at],
                      ]),
                      ...evidence.flatMap(entry => rows([
                        [entry.kind, entry.preview?.path ?? entry.kind],
                        [`${entry.kind} SHA-256`, entry.preview?.sha256 ?? detail[entry.kind]?.sha256],
                        [entry.kind === 'proposal' ? t('proposal') : entry.kind === 'candidate' ? t('candidate')
                          : entry.kind === 'approval' ? t('approval') : t('report'),
                        entry.preview?.content ?? entry.error],
                      ])),
                    ];
                  })} />
              }</Each>
            </ProjectCatalog>
            <ProjectCatalog title={t('contributions')} error={contributionError()} count={contributions()?.length}
              emptyText={ios || props.compact ? undefined : t('no_contributions_in_this_project_yet')}>
              <Each of={contributions()} key={(item) => item.task_id}>{(item, index) =>
                <NameStatusRow name={item().title} status={item().state} divider={ios && index() > 0} onPress={() =>
                  openSheet(item().title, async () => {
                    const detail = await props.host.contribution(item().task_id);
                    return rows([
                      [t('task_id'), detail.task_id], [t('state'), detail.state], [t('repository'), detail.repository],
                      [t('source'), detail.source_url], [t('description'), detail.description],
                      [t('claimed_by'), detail.claimed_by?.name], [t('pull_request'), detail.pull_request?.url],
                    ]);
                  })} />
              }</Each>
            </ProjectCatalog>
            <ProjectCatalog title="GitHub" error={githubError()} count={githubRepos().length}>
              <Each of={githubRepos()} key={(item) => `${item.project_id}/${item.owner}/${item.repo}`}>{(item, index) =>
                <NameStatusRow name={`${item().owner}/${item().repo}`}
                  status={item().error ? t('error') : item().partial ? t('partial') : undefined}
                  tone={item().error ? 'error' : 'warning'} divider={ios && index() > 0}
                  onPress={() => void openSheet(`${item().owner}/${item().repo}`, async () => rows([
                    [t('project'), item().project_id], [t('owner'), item().owner], [t('repository'), item().repo],
                    [t('required_label'), item().required_label || undefined],
                    [t('last_synced'), item().last_synced_at], [t('roadmap'), item().roadmap_path],
                    [t('error'), item().error],
                  ]))} />
              }</Each>
            </ProjectCatalog>
            <DetailsSheet title={sheet()?.title ?? ''} open={!!sheet()} close={() => sheet.set(undefined)}>
              <If when={sheet()?.error}><Label text={sheet()?.error ?? ''} tone="error" /></If>
              <If when={sheet() && !sheet()?.error && sheet()?.rows.length === 0}><Label text={t('loading_busy')} tone="muted" /></If>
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
        fromOverview={returnToOverview()} />
    </View>
    <If when={props.compact && (!ios || keyboardFrame().height === 0) && !showingApp()}>
      <If when={ios} else={
        <If when={mobile()} else={
          <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-around', gap: 4,
            paddingHorizontal: 12, paddingVertical: 6, backgroundColor: colors().surface,
            borderTopWidth: 1, borderColor: colors().border }}>
            <Each of={pages}>{(item) =>
              <View style={{ flex: 1, alignItems: 'center' }}>
                <Action text={pageLabel(item())} plain selected={props.page === item()} onPress={() => props.setPage(item())} />
              </View>
            }</Each>
          </View>
        }>
          <View style={{ alignItems: 'center', paddingHorizontal: 16, paddingTop: 6, paddingBottom: 12 }}>
            <Tabs accessibilityLabel={t('workspace')} orientation="horizontal"
              style={{ flexDirection: 'row', width: '100%', maxWidth: 370, alignItems: 'stretch', padding: 3,
                borderRadius: 30, borderWidth: 1, borderColor: colors().border, backgroundColor: colors().surface }}>
              <Each of={pages}>{(item) =>
                <Tab accessibilityLabel={pageLabel(item())} selected={props.page === item()} onPress={() => props.setPage(item())}
                  style={{ flex: 1, alignItems: 'center', justifyContent: 'center', minHeight: 48, borderRadius: 24, gap: 2 }}
                  focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}
                  selectedStyle={{ backgroundColor: colors()['accent-soft'] }}>
                  <Image src={pageIcons[item()]} accessibilityElementsHidden style={{ width: 19, height: 19,
                    tintColor: props.page === item() ? colors()['accent-text'] : colors()['text-muted'] }} />
                  <Text style={{ fontSize: 12, fontWeight: props.page === item() ? '600' : '400',
                    color: props.page === item() ? colors()['accent-text'] : colors().text }}>{pageLabel(item())}</Text>
                </Tab>
              }</Each>
            </Tabs>
          </View>
        </If>
      }>
        <View style={{ backgroundColor: observatory() ? 'transparent' : colors().bg }}>
          <TabBar items={tabs()} selectedIndex={pages.indexOf(props.page)} onChange={({ index }) => props.setPage(pages[index])} />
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
  void loadDownloads().catch(() => error.set(t('could_not_load_saved_papers')));

  function show(paperId: string, sha: string, source: Awaited<ReturnType<AppHost['readPaper']>>, title?: string) {
    props.setSource({
      html: paperDocument(source.body, ios), id: paperId, digest: source.digest, title, app: t('paper_agent'),
      location: t('shared_project'), link: { kind: 'paper', origin: props.host.origin, project: props.project, id: paperId, revision: sha },
      highlights: input => props.host.highlights(props.project, paperId, sha, input),
      renderPage: (page, rects) => paperDocument(source.body, ios, { page, rects }),
      keepOnDevice: async () => {
        const grant = await props.host.checkPaperDownload(props.project, paperId, sha);
        if (grant !== 'available') throw new Error(t('connect_to_the_shared_project_to_save'));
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
        throw new Error(t('access_to_this_revision_ended_the_saved'));
      }
      const body = await library.read(paper);
      props.setSource({ html: paperDocument(body, ios), id: paper.id, digest: paper.digest,
        link: { kind: 'paper', origin: props.host.origin, project: props.project, id: paper.id, revision: paper.digest },
        title: paper.title, app: t('paper_agent'), location: available === 'offline' ? t('offline_saved_on_this_device') : t('saved_on_this_device') });
    } catch (err) {
      error.set(err instanceof Error ? err.message : t('could_not_open_the_saved_copy'));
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
      error.set(err instanceof Error ? t('open_revision_error', { reason: err.message }) : t('could_not_open_revision'));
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
      if (picked.status === 'tooLarge') throw new Error(t('choose_a_pdf_under_32_mb'));
      if (!picked.file) throw new Error(t('download_the_file_to_this_device_and'));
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
      const message = err instanceof Error ? err.message : t('the_server_could_not_be_reached');
      error.set(imported ? t('pdf_added_reopen', { reason: message }) : message === 'invalid_pdf' ? t('choose_a_pdf_file') : t('add_pdf_error', { reason: message }));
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
            <Label text={t('papers')} size={ios ? 30 : 24} bold />
            <Action text={busy() === 'import' ? t('adding_pdf_busy') : t('add_pdf_to_project')} primary
              accessibilityLabel={t('add_pdf_to_named_project', { project: props.project })} disabled={!!busy()} onPress={importPaper} />
            <Each of={[libraryVersion()]}>{() =>
              <ProjectPaperLibrary host={props.host} project={props.project} busy={!!busy()} open={async paper => {
                if (busy()) return;
                busy.set('open');
                error.set('');
                try {
                  await read(paper.id, paper.revision, paper.title);
                } catch (err) {
                  error.set(err instanceof Error ? err.message : t('could_not_open_this_revision'));
                } finally {
                  busy.set(undefined);
                }
              }} />
            }</Each>
            <Action text={byRevision() ? t('hide_revision_fields') : t('open_by_revision')} plain
              onPress={() => byRevision.set(!byRevision())} />
            <If when={byRevision()}>
              <Field name={t('paper_id')} value={id()} set={id.set} placeholder="rev_…" />
              <Field name={t('revision_sha_256')} value={revision()} set={revision.set} />
              <Action text={busy() === 'open' ? t('opening_busy') : t('open_pdf')} onPress={open}
                disabled={!!busy() || !id().trim() || !/^[a-f0-9]{64}$/i.test(revision().trim())} />
            </If>
            <If when={downloads().length}>
              <Label text={t('downloaded_on_this_device')} bold />
              <Each of={downloads()}>{paper => <View style={{ gap: 6, flexDirection: 'row', alignItems: 'center' }}>
                <View style={{ flex: 1, minWidth: 0 }}><Action text={paper().title} disabled={!!busy()} onPress={() => openDownload(paper())} /></View>
                <Action text={t('remove')} plain accessibilityLabel={t('remove_local_copy', { paper: paper().title })} disabled={!!busy()} onPress={async () => {
                  busy.set('open');
                  error.set('');
                  try {
                    await (await store).remove(paper());
                    await loadDownloads();
                  } catch {
                    error.set(t('could_not_remove_the_saved_copy'));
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
