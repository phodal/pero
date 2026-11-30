import { horizontalSizeClass, keyboardFrame, type JSX, platform, Scroll, signal, Text, View, WebView, windowSize } from 'nsh';
import { MenuButton } from 'nsh/base';
import { TabBar } from 'nsh/mobile';
import type { AppHost, Task } from './app-host';
import { paperDocument } from './reader/document';
import { Runs } from './Runs';
import { Action, colors, DetailsSheet, DetailValue, Field, ios, Label, MoreMenu } from './ui';

type Page = 'Overview' | 'Paper' | 'Runs';
const pages: Page[] = ['Overview', 'Paper', 'Runs'];
const tabs = [
  { title: 'Overview', icon: 'square.grid.2x2' },
  { title: 'Paper', icon: 'doc.text' },
  { title: 'Runs', icon: 'list.bullet.rectangle' },
];
type PaperSource = { html: string; id: string; digest: string };

export function Workspace(props: { host: AppHost; signOut: () => void; showPrivacy: () => void }) {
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
      { id: 'privacy', label: 'Privacy policy', icon: 'hand.raised' },
      { id: 'disconnect', label: 'Disconnect', icon: 'rectangle.portrait.and.arrow.right' },
    ]} select={id => { if (id === 'privacy') props.showPrivacy(); else props.signOut(); }} />;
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
        compactIos={compactIos()} compactToolbar={<CompactToolbar />} />
    }</Each>
  </View>;
}

function Project(props: {
  host: AppHost; id: string; page: Page; setPage: (page: Page) => void;
  compactIos: boolean; compactToolbar: JSX.Element;
}) {
  const paper = signal<PaperSource>();
  const tasks = signal<Task[]>();
  const error = signal('');
  const loading = signal(false);
  const selectedTask = signal<Task>();
  const taskLoading = signal(false);
  const taskError = signal('');
  let taskRequest = 0;

  async function refresh() {
    if (loading()) return;
    loading.set(true);
    error.set('');
    try {
      tasks.set(await props.host.tasks(props.id));
    } catch (err) {
      error.set(err instanceof Error ? err.message : 'Could not load tasks.');
    } finally {
      loading.set(false);
    }
  }
  void refresh();

  async function refreshTask() {
    const current = selectedTask();
    if (!current) return;
    const request = ++taskRequest;
    taskLoading.set(true);
    taskError.set('');
    try {
      const task = await props.host.task(current.id);
      if (request === taskRequest) selectedTask.set(task);
    } catch (err) {
      if (request === taskRequest) taskError.set(err instanceof Error ? err.message : 'Could not load the run.');
    } finally {
      if (request === taskRequest) taskLoading.set(false);
    }
  }

  function selectTask(task?: Task) {
    ++taskRequest;
    selectedTask.set(task);
    taskError.set('');
    taskLoading.set(false);
    if (task && !task.run) void refreshTask();
  }

  function openRuns(task: Task) {
    selectTask(task);
    props.setPage('Runs');
  }

  const showingDetail = () => (props.page === 'Paper' && paper()) || (props.page === 'Runs' && selectedTask());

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
            <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
              <Label text="Recent tasks" size={18} bold />
              <Action text={loading() ? 'Refreshing…' : 'Refresh'} disabled={loading()} onPress={refresh} />
            </View>
            <If when={error()}><Label text={error()} tone="error" /></If>
            <If when={tasks()?.length === 0}><Label text="No tasks in this project yet." tone="muted" /></If>
            <Each of={tasks()} key={(task) => task.id}>{(task) =>
              <View style={{ flexDirection: 'row', alignItems: 'center', gap: 12, justifyContent: 'space-between' }}>
                <View style={{ flex: 1 }}>
                  <Action text={task().title} onPress={() => openRuns(task())} />
                </View>
                <Label text={task().run?.status ?? task().state} tone="muted" />
              </View>
            }</Each>
          </View>
        </Scroll>
      </If>
      <Paper host={props.host} project={props.id} visible={props.page === 'Paper'} source={paper()} setSource={paper.set} />
      <Runs host={props.host} project={props.id} visible={props.page === 'Runs'}
        tasks={tasks()} listError={error()} listLoading={loading()} task={selectedTask()}
        selectTask={selectTask} refreshTasks={refresh} refreshTask={refreshTask} taskError={taskError()} taskLoading={taskLoading()} />
    </View>
    <If when={props.compactIos && keyboardFrame().height === 0 && !(props.page === 'Paper' && paper())}>
      <View style={{ paddingHorizontal: 16, paddingBottom: 8 }}>
        <TabBar items={tabs} selectedIndex={pages.indexOf(props.page)} onChange={({ index }) => props.setPage(pages[index])} />
      </View>
    </If>
  </View>;
}

function Paper(props: {
  host: AppHost; project: string; visible: boolean; source?: PaperSource;
  setSource: (source: PaperSource | undefined) => void;
}) {
  const id = signal('');
  const revision = signal('');
  const details = signal(false);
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
      props.setSource({ html: paperDocument(source.body, ios), id: paperId, digest: source.digest });
    } catch (err) {
      error.set(err instanceof Error ? 'Could not open revision (' + err.message + ').' : 'Could not open revision.');
    } finally {
      busy.set(false);
    }
  }

  return <If when={props.visible}>
    <View style={{ flex: 1, gap: 8 }}>
      <If when={props.source} else={
        <Scroll keyboardDismissMode="interactive" style={{ flex: 1 }}>
          <View style={{ gap: 12, padding: 16, width: '100%', maxWidth: 640 }}>
            <Label text="Open Paper revision" size={18} bold />
            <Field name="Paper ID" value={id()} set={id.set} placeholder="rev_…" />
            <Field name="Revision SHA-256" value={revision()} set={revision.set} />
            <If when={error()}><Label text={error()} tone="error" /></If>
            <Action text={busy() ? 'Opening…' : 'Open PDF'} primary onPress={open}
              disabled={busy() || !id().trim() || !/^[a-f0-9]{64}$/i.test(revision().trim())} />
          </View>
        </Scroll>
      }>{(source) =>
        <View style={{ flex: 1, minHeight: 0 }}>
          <If when={ios} else={
            <View style={{ gap: 8, padding: 12 }}>
              <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
                <View style={{ flex: 1, minWidth: 0 }}><Label text={source().id} bold /></View>
                <Action text="Close PDF" onPress={() => props.setSource(undefined)} />
              </View>
              <View selectable><Label text={source().digest} tone="muted" size={12} /></View>
            </View>
          }>
            <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', paddingHorizontal: 4 }}>
              <Action text="‹ Paper" accessibilityLabel="Back to Paper" plain onPress={() => props.setSource(undefined)} />
              <MoreMenu label="Paper actions" items={[{ id: 'source', label: 'Source details', icon: 'info.circle' }]}
                select={() => details.set(true)} />
            </View>
            <DetailsSheet title="Source details" open={details()} close={() => details.set(false)}>
              <DetailValue label="Paper ID" value={source().id} />
              <DetailValue label="Revision SHA-256" value={source().digest} />
            </DetailsSheet>
          </If>
          <If when={error()}><View style={{ paddingHorizontal: 16 }}><Label text={error()} tone="error" /></View></If>
          <WebView html={source().html} style={{ flex: 1, minHeight: 0 }}
            onError={() => error.set('The PDF viewer could not load. Close it and reopen the revision.')} />
        </View>
      }</If>
    </View>
  </If>;
}
