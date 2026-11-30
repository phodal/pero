import { horizontalSizeClass, keyboardFrame, type JSX, platform, Scroll, signal, Text, View, windowSize } from 'nsh';
import { MenuButton } from 'nsh/base';
import { TabBar } from 'nsh/mobile';
import {
  boundDeliveryKinds, detailFromTask, type AppHost, type CampaignSummary, type Contribution,
  type Delivery, type Detail, type GitHubStatus, type Task, type WebSourceSummary,
} from './app-host';
import { paperDocument } from './reader/document';
import { PaperReader, type PaperSource } from './PaperReader';
import { Runs } from './Runs';
import { Action, colors, DetailsSheet, DetailValue, Field, ios, Label, MoreMenu, NameStatusRow } from './ui';
import { researchWorkspaceApps, workspaceAppReason } from './viewer';

type Page = 'Overview' | 'Paper' | 'Runs';
const pages: Page[] = ['Overview', 'Paper', 'Runs'];
const apps = researchWorkspaceApps();
const tabs = [
  { title: 'Overview', icon: 'square.grid.2x2' },
  { title: 'Paper', icon: 'doc.text' },
  { title: 'Runs', icon: 'list.bullet.rectangle' },
];

export function Workspace(props: { host: AppHost; signOut: () => void; showPrivacy: () => void; openLocal: () => void }) {
  const project = signal(props.host.projects[0]);
  const page = signal<Page>('Overview');
  const compactIos = () => ios && (platform.idiom === 'phone' || horizontalSizeClass() === 'compact' || windowSize().width < 760);
  const wide = () => !compactIos() && windowSize().width >= 760;

  function selectProject(id: string) {
    if (project() === id) return;
    page.set('Overview');
    project.set(id);
  }

  function WorkspaceMenu() {
    return <MoreMenu label="Workspace actions" items={[
      { id: 'local', label: 'Local papers', icon: 'doc.text' },
      { id: 'privacy', label: 'Privacy policy', icon: 'hand.raised' },
      { id: 'disconnect', label: 'Disconnect', icon: 'rectangle.portrait.and.arrow.right' },
    ]} select={id => {
      if (id === 'local') props.openLocal();
      else if (id === 'privacy') props.showPrivacy();
      else props.signOut();
    }} />;
  }

  function CompactToolbar() {
    return <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8, paddingHorizontal: 16 }}>
      <MenuButton accessibilityLabel={project() ? `Switch project, current project ${project()}` : 'Switch project'}
        disabled={!project()} items={props.host.projects.map(id => ({ id, label: id, checked: id === project() }))}
        onSelect={({ id }) => selectProject(id)}
        style={{ minHeight: 44, minWidth: 0, flexShrink: 1, flexDirection: 'row', alignItems: 'center', gap: 8 }}>
        <Text style={{ color: colors().text, fontSize: 18, fontWeight: '600', flexShrink: 1, numberOfLines: 1, textOverflow: 'ellipsis' }}>
          {project() || 'Projects'}
        </Text>
        <Text style={{ color: colors().link, fontSize: 18 }}>⌄</Text>
      </MenuButton>
      <WorkspaceMenu />
    </View>;
  }

  return <View style={{ flex: 1, flexDirection: wide() ? 'row' : 'column' }}>
    <If when={!compactIos()}>
      <View style={{
        width: wide() ? 224 : '100%', gap: 12, padding: 16, backgroundColor: colors()['surface-muted'],
      }}>
        <If when={ios} else={
          <>
            <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
              <Label text="Pero" size={24} bold />
              <Action text="Disconnect" onPress={props.signOut} />
            </View>
            <Action text="Local papers" onPress={props.openLocal} />
            <If when={wide()}><Label text="Projects" size={18} bold /></If>
          </>
        }>
          <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
            <Label text="Projects" size={18} bold />
            <WorkspaceMenu />
          </View>
        </If>
        <Scroll horizontal={!wide()} style={{ flex: wide() ? 1 : undefined, minHeight: wide() ? undefined : 42 }}>
          <View style={{ gap: 8, flexDirection: wide() ? 'column' : 'row' }}>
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
        <If when={!ios && wide()}><Label text={props.host.name} tone="muted" /></If>
      </View>
    </If>
    <If when={!project()}>
      <View style={{ flex: 1 }}>
        <If when={compactIos()}><CompactToolbar /></If>
        <View style={{ padding: 24 }}><Label text="This client has no shared projects." /></View>
      </View>
    </If>
    <Each of={project() ? [project()] : []}>{(id) =>
      <Project host={props.host} id={id()} page={page()} setPage={page.set}
        compactIos={compactIos()} wide={wide()} compactToolbar={<CompactToolbar />} />
    }</Each>
  </View>;
}

function Project(props: {
  host: AppHost; id: string; page: Page; setPage: (page: Page) => void;
  compactIos: boolean; wide: boolean; compactToolbar: JSX.Element;
}) {
  const paper = signal<PaperSource>();
  const viewer = signal<PaperSource>();
  const notebook = signal(false);
  const tasks = signal<Task[]>();
  const error = signal('');
  const loading = signal(false);
  const selected = signal<Detail>();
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
  const showGitHub = () => !!githubError() || githubRepos().length > 0;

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
  }

  function openRuns(task: Task) {
    selectTask(task);
    props.setPage('Runs');
  }

  const showingApp = () => (props.page === 'Paper' && paper()) || (props.page === 'Runs' && viewer());
  const showingDetail = () => showingApp() || (props.page === 'Runs' && selected());

  return <View style={{ flex: 1, minWidth: 0, gap: ios ? 0 : 12, padding: ios ? 0 : 16, backgroundColor: ios ? colors().surface : undefined }}>
    <If when={props.compactIos && !showingDetail()}>{props.compactToolbar}</If>
    <If when={!ios}>
      <Label text={props.id} size={24} bold />
      <View style={{ flexDirection: 'row', gap: 8 }}>
        <Each of={pages}>{(item) =>
          <Action text={item()} selected={props.page === item()} onPress={() => props.setPage(item())} />
        }</Each>
      </View>
    </If>
    <View style={{ flex: 1, minHeight: 0, backgroundColor: colors().surface, borderRadius: ios ? 0 : 12, overflow: 'hidden' }}>
      <If when={props.page === 'Overview'}>
        <Scroll style={{ flex: 1 }}>
          <View style={{ padding: 16, gap: 12 }}>
            <Label text="Apps" size={18} bold />
            <Each of={apps} key={(item) => item.app}>{(item) =>
              <NameStatusRow name={item().title} status={item().status === 'desktop' ? 'Desktop' : undefined}
                onPress={() => {
                  if (item().app === 'paper-agent') props.setPage('Paper');
                  else if (item().app === 'scientific-viewer') props.setPage('Runs');
                  else notebook.set(true);
                }} />
            }</Each>
            <DetailsSheet title="Notebook" open={notebook()} close={() => notebook.set(false)}>
              <Label text={workspaceAppReason('notebook') ?? ''} />
            </DetailsSheet>
            <Label text="Web sources" size={18} bold />
            <If when={sourceError()}><Label text={sourceError()} tone="error" /></If>
            <If when={sources()?.length === 0}><Label text="No web sources in this project yet." tone="muted" /></If>
            <Each of={sources()} key={(item) => item.id}>{(item) =>
              <NameStatusRow name={item().title} status={item().truncated ? 'truncated' : undefined} onPress={() =>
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
            <Label text="Campaigns" size={18} bold />
            <If when={campaignError()}><Label text={campaignError()} tone="error" /></If>
            <If when={campaigns()?.length === 0}><Label text="No campaigns in this project yet." tone="muted" /></If>
            <Each of={campaigns()} key={(item) => item.id}>{(item) =>
              <NameStatusRow name={item().title} onPress={() =>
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
            <Label text="Deliveries" size={18} bold />
            <If when={deliveryError()}><Label text={deliveryError()} tone="error" /></If>
            <If when={deliveries()?.length === 0}><Label text="No coding deliveries in this project yet." tone="muted" /></If>
            <Each of={deliveries()} key={(item) => item.id}>{(item) =>
              <NameStatusRow name={item().title} onPress={() =>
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
            <Label text="Contributions" size={18} bold />
            <If when={contributionError()}><Label text={contributionError()} tone="error" /></If>
            <If when={contributions()?.length === 0}><Label text="No contributions in this project yet." tone="muted" /></If>
            <Each of={contributions()} key={(item) => item.task_id}>{(item) =>
              <NameStatusRow name={item().title} status={item().state} onPress={() =>
                openSheet(item().title, async () => {
                  const detail = await props.host.contribution(item().task_id);
                  return rows([
                    ['Task ID', detail.task_id], ['State', detail.state], ['Repository', detail.repository],
                    ['Source', detail.source_url], ['Description', detail.description],
                    ['Claimed by', detail.claimed_by?.name], ['Pull request', detail.pull_request?.url],
                  ]);
                })} />
            }</Each>
            <If when={showGitHub()}>
              <Label text="GitHub" size={18} bold />
              <If when={githubError()}><Label text={githubError()} tone="error" /></If>
              <Each of={githubRepos()} key={(item) => `${item.project_id}/${item.owner}/${item.repo}`}>{(item) =>
                <NameStatusRow name={`${item().owner}/${item().repo}`}
                  status={item().error ? 'error' : item().partial ? 'partial' : undefined}
                  onPress={() => void openSheet(`${item().owner}/${item().repo}`, async () => rows([
                    ['Project', item().project_id], ['Owner', item().owner], ['Repository', item().repo],
                    ['Required label', item().required_label || undefined],
                    ['Last synced', item().last_synced_at], ['Roadmap', item().roadmap_path],
                    ['Error', item().error],
                  ]))} />
              }</Each>
            </If>
            <DetailsSheet title={sheet()?.title ?? ''} open={!!sheet()} close={() => sheet.set(undefined)}>
              <If when={sheet()?.error}><Label text={sheet()?.error ?? ''} tone="error" /></If>
              <If when={sheet() && !sheet()?.error && sheet()?.rows.length === 0}><Label text="Loading…" tone="muted" /></If>
              <Each of={sheet()?.rows}>{(row) =>
                <DetailValue label={row().label} value={row().value} />
              }</Each>
            </DetailsSheet>
            <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
              <Label text="Recent tasks" size={18} bold />
              <Action text={loading() ? 'Refreshing…' : 'Refresh'} disabled={loading()} onPress={refresh} />
            </View>
            <If when={error()}><Label text={error()} tone="error" /></If>
            <If when={tasks()?.length === 0}><Label text="No tasks in this project yet." tone="muted" /></If>
            <Each of={tasks()} key={(task) => task.id}>{(task) =>
              <NameStatusRow name={task().title} status={task().run?.status ?? task().state}
                onPress={() => openRuns(task())} />
            }</Each>
          </View>
        </Scroll>
      </If>
      <Paper host={props.host} project={props.id} visible={props.page === 'Paper'} source={paper()} setSource={paper.set} wide={props.wide} />
      <Runs host={props.host} project={props.id} visible={props.page === 'Runs'}
        tasks={tasks()} listError={error()} listLoading={loading()} detail={selected()}
        selectTask={selectTask} refreshTasks={refresh} refreshTask={refreshTask} taskError={taskError()} taskLoading={taskLoading()}
        wide={props.wide} viewer={viewer()} setViewer={viewer.set} />
    </View>
    <If when={props.compactIos && keyboardFrame().height === 0 && !showingApp()}>
      <View style={{ paddingHorizontal: 16, paddingBottom: 8 }}>
        <TabBar items={tabs} selectedIndex={pages.indexOf(props.page)} onChange={({ index }) => props.setPage(pages[index])} />
      </View>
    </If>
  </View>;
}

function Paper(props: {
  host: AppHost; project: string; visible: boolean; source?: PaperSource; wide: boolean;
  setSource: (source: PaperSource | undefined) => void;
}) {
  const id = signal('');
  const revision = signal('');
  const error = signal('');
  const busy = signal(false);

  async function open() {
    if (busy()) return;
    const paperId = id().trim();
    busy.set(true);
    error.set('');
    try {
      const source = await props.host.readPaper(props.project, paperId, revision().trim().toLowerCase());
      if (source.mediaType !== 'application/pdf') throw new Error('This revision is not a PDF.');
      props.setSource({ html: paperDocument(source.body, ios), id: paperId, digest: source.digest, app: 'Paper Agent' });
    } catch (err) {
      error.set(err instanceof Error ? 'Could not open revision (' + err.message + ').' : 'Could not open revision.');
    } finally {
      busy.set(false);
    }
  }

  const split = () => props.wide && props.source;
  return <If when={props.visible}>
    <View style={{ flex: 1, gap: 8, flexDirection: split() ? 'row' : 'column', minHeight: 0 }}>
      <If when={!props.source || props.wide}>
        <Scroll keyboardDismissMode="interactive" style={{ flex: 1, maxWidth: split() ? 360 : undefined }}>
          <View style={{ gap: 12, padding: 16, width: '100%', maxWidth: 640 }}>
            <Label text="Open Paper revision" size={18} bold />
            <Field name="Paper ID" value={id()} set={id.set} placeholder="rev_…" />
            <Field name="Revision SHA-256" value={revision()} set={revision.set} />
            <If when={error()}><Label text={error()} tone="error" /></If>
            <Action text={busy() ? 'Opening…' : 'Open PDF'} primary onPress={open}
              disabled={busy() || !id().trim() || !/^[a-f0-9]{64}$/i.test(revision().trim())} />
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
