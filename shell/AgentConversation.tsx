import { cleanup, effect, lifecycle, Scroll, signal, Storage, View } from 'nsh';
import type { AppHost, Detail, RunDraft, Task, Worker } from './app-host';
import { assistantTurns, type ConversationInput, type ConversationSummary, type RunConversation } from './conversation';
import { Action, colors, Field, Label, NameStatusRow, RowGroup } from './ui';

export function AgentStart(props: { host: AppHost; project: string; open: (task: Task) => void }) {
  const machines = signal<Worker[]>([]);
  const selected = signal('');
  const message = signal('');
  const frozen = signal<RunDraft>();
  const busy = signal(true);
  const error = signal('');
  const key = 'agent-start.v1:' + JSON.stringify([props.host.origin, props.host.clientId, props.project]);
  const choices = () => machines().flatMap(machine => (machine.available_capabilities ?? machine.capabilities ?? [])
    .filter(cap => cap.project_id === props.project)
    .map(cap => ({ key: JSON.stringify([machine.id, cap.workspace_key, cap.agent_id]), machine, cap })));
  const prior = signal<ConversationSummary[]>([]);

  async function load() {
    busy.set(true);
    try {
      const saved = await Storage.getItem(key);
      if (saved) {
        const draft = JSON.parse(saved) as RunDraft;
        if (![draft.requestId, draft.workerId, draft.prompt, draft.workspaceKey, draft.agentId, draft.title, draft.acceptance]
            .every(value => typeof value === 'string' && value.length > 0)) throw new Error('The saved conversation request could not be read.');
        frozen.set(draft);
        message.set(draft.prompt);
        selected.set(JSON.stringify([draft.workerId, draft.workspaceKey, draft.agentId]));
      }
      const [workers, recent] = await Promise.all([props.host.workers(props.project, true), props.host.projectConversations(props.project)]);
      machines.set(workers);
      prior.set(recent);
      if (!saved && choices().length === 1) selected.set(choices()[0].key);
      error.set('');
    } catch (err) { error.set(err instanceof Error ? err.message : 'Could not load the execution machines.'); }
    finally { busy.set(false); }
  }
  void load();

  async function start() {
    if (busy()) return;
    const target = choices().find(choice => choice.key === selected());
    const initial = message().trim();
    let draft = frozen();
    if (!draft && (!target || !initial)) return;
    busy.set(true);
    try {
      if (!draft && target) {
        draft = { requestId: crypto.randomUUID(), title: initial.split('\n')[0].slice(0, 100), prompt: initial,
          acceptance: 'Review the Agent response.', workspaceKey: target.cap.workspace_key, agentId: target.cap.agent_id, workerId: target.machine.id };
        await Storage.setItem(key, JSON.stringify(draft));
        frozen.set(draft);
      }
      if (!draft) return;
      const task = await props.host.startConversation(props.project, draft);
      try { await Storage.removeItem(key); frozen.set(undefined); }
      finally { props.open(task); }
    } catch (err) { error.set(err instanceof Error ? err.message : 'Could not confirm that the conversation started.'); }
    finally { busy.set(false); }
  }
  async function reopen(item: ConversationSummary) {
    try {
      const saved = await props.host.task(item.task_id);
      if (saved.run?.id !== item.run_id) throw new Error('A later Run is now selected for this task.');
      props.open({ ...saved.task, run: saved.run });
    } catch (err) { error.set(err instanceof Error ? err.message : 'Could not open this conversation.'); }
  }
  async function clearSaved() {
    try { await Storage.removeItem(key); frozen.set(undefined); error.set(''); }
    catch { error.set('Could not remove the saved conversation request.'); }
  }

  return <Scroll style={{ flex: 1 }}><View style={{ padding: 20, gap: 14, maxWidth: 700 }}>
    <Label text="Agent" size={26} bold />
    <If when={prior().length > 0}><RowGroup plain>
      <Each of={prior()} key={item => item.run_id}>{item => <NameStatusRow name={item().title} plain onPress={() => reopen(item())} />}</Each>
    </RowGroup></If>
    <Label text="Execution machine" bold />
    <If when={!busy() && !choices().length && !frozen()}><Label text="No Worker has a registered Agent for this project." tone="muted" /></If>
    <Each of={choices()} key={choice => choice.key}>{choice =>
      <Action text={choice().machine.name + ' · ' + choice().cap.workspace_key + ' / ' + choice().cap.agent_id}
        selected={selected() === choice().key} disabled={busy() || !!frozen()} onPress={() => selected.set(choice().key)} />
    }</Each>
    <If when={frozen()} else={<Field name="First message" value={message()} set={message.set} multiline />}>
      <Label text={message()} />
    </If>
    <Action text={frozen() ? 'Check conversation request' : 'Start conversation'} primary
      disabled={busy() || (!frozen() && (!selected() || !message().trim()))} onPress={start} />
    <If when={frozen()}><Action text="Forget local request" plain disabled={busy()} onPress={clearSaved} /></If>
    <If when={error()}><Label text={error()} tone="error" /><Action text="Refresh machines" onPress={load} disabled={busy()} plain /></If>
  </View></Scroll>;
}

export function ConversationReview(props: { host: AppHost; detail: Detail; syncStatus: () => Promise<void> }) {
  const state = signal<RunConversation>();
  const detail = signal<Detail>(props.detail);
  const input = signal('');
  const busy = signal(false);
  const error = signal('');
  const stale = signal<ConversationInput>();
  let refreshing = false;
  let disposed = false;
  async function refresh() {
    const run = props.detail.run;
    if (!run || refreshing || disposed) return;
    refreshing = true;
    try {
      const [next, snapshot] = await Promise.all([props.host.conversation(run), props.host.task(props.detail.task.id)]);
      if (disposed) return;
      state.set(next); detail.set(snapshot);
      if (snapshot.run?.status !== props.detail.run?.status) await props.syncStatus();
      if (disposed) return;
      const uncertain = stale();
      if (uncertain && next?.messages.some(m => m.request_id === uncertain.request_id)) {
        stale.set(undefined); input.set(''); error.set('');
      } else if (!uncertain) error.set('');
    } catch (err) { if (!disposed) error.set(err instanceof Error ? err.message : 'Could not refresh the conversation.'); }
    finally { refreshing = false; }
  }
  effect(() => {
    if (lifecycle() !== 'active') return;
    void refresh();
    const timer = setInterval(() => { if (!['succeeded','failed','cancelled','reconcile'].includes(detail().run?.status ?? '')) void refresh(); }, 1500);
    return () => clearInterval(timer);
  });
  cleanup(() => { disposed = true; });

  async function send(kind: 'reply' | 'finish') {
    const point = state(), run = props.detail.run;
    if (!run || !point || busy() || !point.can_reply || (kind === 'reply' && !input().trim())) return;
    const action: ConversationInput = stale() ?? { session_id: point.session_id, turn: point.turn,
      request_id: crypto.randomUUID(), kind, text: kind === 'finish' ? '' : input().trim() };
    busy.set(true);
    try {
      await props.host.sendConversation(run, action);
      stale.set(undefined); input.set(''); error.set('');
    } catch { stale.set(action); error.set('Input unconfirmed. Check its receipt before sending another message.'); }
    finally { await refresh(); busy.set(false); }
  }
  const active = () => ['queued', 'running'].includes(detail().run?.status ?? '');
  const answers = () => assistantTurns(detail().events);
  function answer(text: string) {
    return <View style={{ gap: 4, paddingLeft: 12, borderLeftWidth: 2, borderColor: colors()['info-bg'] }}>
      <Label text="Agent" bold size={13} tone="muted" />
      <Label text={text} size={16} />
    </View>;
  }
  const statuses = { accepted: 'Accepted by the project', unknown: 'Delivery unconfirmed', delivered: 'Delivered' };
  return <View style={{ gap: 10 }}>
    <Label text="Agent conversation" size={20} bold />
    <If when={props.detail.task.prompt !== props.detail.task.title}><Label text={props.detail.task.prompt} /></If>
    <If when={detail().events_truncated}><Label text="Only the retained part of this conversation is available." tone="muted" /></If>
    <Each of={answers().filter(answer => !answer.request)} key={turn => turn.seq}>{turn => answer(turn().text)}</Each>
    <Each of={state()?.messages ?? []} key={m => m.request_id}>{m => <View style={{ gap: 2 }}>
      <Label text="You" bold size={13} tone="muted" />
      <Label text={m().kind === 'finish' ? 'Finish conversation' : m().text} />
      <Label text={statuses[m().delivery]} tone="muted" size={13} />
      <Each of={answers().filter(answer => answer.request === m().request_id)} key={turn => turn.seq}>{turn => answer(turn().text)}</Each>
    </View>}</Each>
    <If when={active() && state()?.can_reply} else={
      <If when={active() && state() && !state()?.messages.some(m => m.delivery === 'unknown')}>
        <Label text="Waiting for the Agent" tone="muted" />
      </If>
    }>
      <Field name="Reply to Agent" value={input()} set={value => { if (!stale()) input.set(value); }} multiline />
      <View style={{ flexDirection: 'row', gap: 8, flexWrap: 'wrap' }}>
        <Action text={stale() ? 'Retry original input' : 'Send message'} primary disabled={busy() || (!stale() && !input().trim())}
          onPress={() => send(stale()?.kind ?? 'reply')} />
        <Action text="Finish conversation" disabled={busy() || !!stale()} onPress={() => send('finish')} />
      </View>
    </If>
    <If when={error()}><Label text={error()} tone="error" /><Action text="Check conversation receipt" plain disabled={busy()} onPress={refresh} /></If>
  </View>;
}
