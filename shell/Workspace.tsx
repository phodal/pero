import { horizontalSizeClass, keyboardFrame, platform, Scroll, signal, View, WebView, windowSize } from 'nsh';
import { Dialog } from 'nsh/base';
import { SegmentedControl, TabBar } from 'nsh/mobile';
import type { AppHost, Task } from './app-host';
import { paperDocument } from './reader/document';
import { Runs } from './Runs';
import { Action, colors, Field, ios, Label } from './ui';

export function Workspace(props: { host: AppHost; signOut: () => void; showPrivacy: () => void }) {
  const project = signal(props.host.projects[0]);
  const projectPicker = signal(false);
  const compactIos = () => ios && (platform.idiom === 'phone' || horizontalSizeClass() === 'compact');
  const wide = () => !compactIos() && windowSize().width >= 760;
  return <View style={{ flex: 1, flexDirection: wide() ? 'row' : 'column' }}>
    <If when={compactIos()} else={
      <View style={{
        width: wide() ? 224 : '100%', gap: 12, padding: 16, backgroundColor: colors()['surface-muted'],
      }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
          <Label text="Pero" size={24} bold />
          <Action text="Disconnect" onPress={props.signOut} />
        </View>
        <If when={wide()}><Label text="Projects" size={18} bold /></If>
        <Scroll horizontal={!wide()} style={{ flex: wide() ? 1 : undefined, minHeight: wide() ? undefined : ios ? 48 : 42 }}>
          <View style={{ gap: 8, flexDirection: wide() ? 'column' : 'row' }}>
            <Each of={props.host.projects}>{(id) =>
              <Action text={id()} selected={project() === id()} onPress={() => project.set(id())} />
            }</Each>
          </View>
        </Scroll>
        <If when={wide()}><Label text={props.host.name} tone="muted" /></If>
        <If when={ios}><Action text="Privacy policy" onPress={props.showPrivacy} /></If>
      </View>
    }>
      <View style={{
        padding: 12, flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap',
        backgroundColor: colors()['surface-muted'],
      }}>
        <Action text="Projects" onPress={() => projectPicker.set(true)} />
        <Label text="Pero" bold size={18} />
        <Action text="Disconnect" onPress={props.signOut} />
      </View>
      <Dialog open={projectPicker()} accessibilityLabel="Projects" presentation="pageSheet" onOpenChange={({ open }) => projectPicker.set(open)}
        style={{ gap: 12, padding: 20, backgroundColor: colors().surface }}>
        <Label text="Projects" size={22} bold />
        <Scroll style={{ maxHeight: 300 }}>
          <View style={{ gap: 8 }}>
            <Each of={props.host.projects}>{(id) =>
              <Action text={id()} selected={project() === id()} onPress={() => {
                project.set(id());
                projectPicker.set(false);
              }} />
            }</Each>
          </View>
        </Scroll>
        <Action text="Privacy policy" onPress={() => { projectPicker.set(false); props.showPrivacy(); }} />
        <Action text="Done" onPress={() => projectPicker.set(false)} />
      </Dialog>
    </If>
    <If when={!project()}>
      <View style={{ padding: 24 }}><Label text="This client has no shared projects." /></View>
    </If>
    <Each of={project() ? [project()] : []}>{(id) => <Project host={props.host} id={id()} compactIos={compactIos()} />}</Each>
  </View>;
}

type Page = 'Overview' | 'Paper' | 'Runs';
const pages: Page[] = ['Overview', 'Paper', 'Runs'];
const tabs = [
  { title: 'Overview', icon: 'square.grid.2x2' },
  { title: 'Paper', icon: 'doc.text' },
  { title: 'Runs', icon: 'list.bullet.rectangle' },
];

function Project(props: { host: AppHost; id: string; compactIos: boolean }) {
  const page = signal<Page>('Overview');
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
    page.set('Runs');
  }

  return <View style={{ flex: 1, minWidth: 0, gap: 12, padding: 16 }}>
    <Label text={props.id} size={24} bold />
    <If when={!props.compactIos}>
      <If when={ios} else={
        <View style={{ flexDirection: 'row', gap: 8 }}>
          <Each of={pages}>{(item) =>
            <Action text={item()} selected={page() === item()} onPress={() => page.set(item())} />
          }</Each>
        </View>
      }>
        <SegmentedControl items={pages.map(title => ({ title }))} selectedIndex={pages.indexOf(page())}
          style={{ minHeight: 44 }} onChange={({ index }) => page.set(pages[index])} />
      </If>
    </If>
    <View style={{ flex: 1, minHeight: 0, backgroundColor: colors().surface, borderRadius: 12, overflow: 'hidden' }}>
      <If when={page() === 'Overview'}>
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
      <Paper host={props.host} project={props.id} visible={page() === 'Paper'} />
      <Runs host={props.host} project={props.id} visible={page() === 'Runs'}
        tasks={tasks()} listError={error()} listLoading={loading()} task={selectedTask()}
        selectTask={selectTask} refreshTasks={refresh} refreshTask={refreshTask} taskError={taskError()} taskLoading={taskLoading()} />
    </View>
    <If when={props.compactIos && keyboardFrame().height === 0}>
      <TabBar items={tabs} selectedIndex={pages.indexOf(page())} onChange={({ index }) => page.set(pages[index])} />
    </If>
  </View>;
}

function Paper(props: { host: AppHost; project: string; visible: boolean }) {
  const id = signal('');
  const revision = signal('');
  const document = signal<{ html: string; id: string; digest: string }>();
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
      document.set({ html: paperDocument(source.body), id: paperId, digest: source.digest });
    } catch (err) {
      error.set(err instanceof Error ? 'Could not open revision (' + err.message + ').' : 'Could not open revision.');
    } finally {
      busy.set(false);
    }
  }

  return <If when={props.visible}>
    <View style={{ flex: 1, gap: 8 }}>
      <If when={document()} else={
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
          <View style={{ gap: 8, padding: 12 }}>
            <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
              <View style={{ flex: 1, minWidth: 0 }}><Label text={source().id} bold /></View>
              <Action text="Close PDF" onPress={() => document.set(undefined)} />
            </View>
            <View selectable><Label text={source().digest} tone="muted" size={12} /></View>
            <If when={error()}><Label text={error()} tone="error" /></If>
          </View>
          <WebView html={source().html} style={{ flex: 1, minHeight: 0 }}
            onError={() => error.set('The PDF viewer could not load. Close it and reopen the revision.')} />
        </View>
      }</If>
    </View>
  </If>;
}
