import { t } from 'nsh/i18n';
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
            .every(value => typeof value === 'string' && value.length > 0)) throw new Error(t('the_saved_conversation_request_could_not_be'));
        frozen.set(draft);
        message.set(draft.prompt);
        selected.set(JSON.stringify([draft.workerId, draft.workspaceKey, draft.agentId]));
      }
      const [workers, recent] = await Promise.all([props.host.workers(props.project, true), props.host.projectConversations(props.project)]);
      machines.set(workers);
      prior.set(recent);
      if (!saved && choices().length === 1) selected.set(choices()[0].key);
      error.set('');
    } catch (err) { error.set(err instanceof Error ? err.message : t('could_not_load_the_execution_machines')); }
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
    } catch (err) { error.set(err instanceof Error ? err.message : t('could_not_confirm_that_the_conversation_started')); }
    finally { busy.set(false); }
  }
  async function reopen(item: ConversationSummary) {
    try {
      const saved = await props.host.task(item.task_id);
      if (saved.run?.id !== item.run_id) throw new Error(t('a_later_run_is_now_selected_for'));
      props.open({ ...saved.task, run: saved.run });
    } catch (err) { error.set(err instanceof Error ? err.message : t('could_not_open_this_conversation')); }
  }
  async function clearSaved() {
    try { await Storage.removeItem(key); frozen.set(undefined); error.set(''); }
    catch { error.set(t('could_not_remove_the_saved_conversation_request')); }
  }

  return <Scroll style={{ flex: 1 }}><View style={{ padding: 20, gap: 14, maxWidth: 700 }}>
    <Label text={t('agent')} size={26} bold />
    <If when={prior().length > 0}><RowGroup plain>
      <Each of={prior()} key={item => item.run_id}>{item => <NameStatusRow name={item().title} plain onPress={() => reopen(item())} />}</Each>
    </RowGroup></If>
    <Label text={t('execution_machine')} bold />
    <If when={!busy() && !choices().length && !frozen()}><Label text={t('no_worker_has_a_registered_agent_for')} tone="muted" /></If>
    <Each of={choices()} key={choice => choice.key}>{choice =>
      <Action text={choice().machine.name + ' · ' + choice().cap.workspace_key + ' / ' + choice().cap.agent_id}
        selected={selected() === choice().key} disabled={busy() || !!frozen()} onPress={() => selected.set(choice().key)} />
    }</Each>
    <If when={frozen()} else={<Field name={t('first_message')} value={message()} set={message.set} multiline />}>
      <Label text={message()} />
    </If>
    <Action text={frozen() ? t('check_conversation_request') : t('start_conversation')} primary
      disabled={busy() || (!frozen() && (!selected() || !message().trim()))} onPress={start} />
    <If when={frozen()}><Action text={t('forget_local_request')} plain disabled={busy()} onPress={clearSaved} /></If>
    <If when={error()}><Label text={error()} tone="error" /><Action text={t('refresh_machines')} onPress={load} disabled={busy()} plain /></If>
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
    } catch (err) { if (!disposed) error.set(err instanceof Error ? err.message : t('could_not_refresh_the_conversation')); }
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
    } catch { stale.set(action); error.set(t('input_unconfirmed_check_its_receipt_before_sending')); }
    finally { await refresh(); busy.set(false); }
  }
  const active = () => ['queued', 'running'].includes(detail().run?.status ?? '');
  const answers = () => assistantTurns(detail().events);
  function answer(text: string) {
    return <View style={{ gap: 4, paddingLeft: 12, borderLeftWidth: 2, borderColor: colors()['info-bg'] }}>
      <Label text={t('agent')} bold size={13} tone="muted" />
      <Label text={text} size={16} />
    </View>;
  }
  const statuses = { accepted: t('accepted_by_the_project'), unknown: t('delivery_unconfirmed'), delivered: t('delivered') };
  return <View style={{ gap: 10 }}>
    <Label text={t('agent_conversation')} size={20} bold />
    <If when={props.detail.task.prompt !== props.detail.task.title}><Label text={props.detail.task.prompt} /></If>
    <If when={detail().events_truncated}><Label text={t('only_the_retained_part_of_this_conversation')} tone="muted" /></If>
    <Each of={answers().filter(answer => !answer.request)} key={turn => turn.seq}>{turn => answer(turn().text)}</Each>
    <Each of={state()?.messages ?? []} key={m => m.request_id}>{m => <View style={{ gap: 2 }}>
      <Label text={t('you')} bold size={13} tone="muted" />
      <Label text={m().kind === 'finish' ? t('finish_conversation') : m().text} />
      <Label text={statuses[m().delivery]} tone="muted" size={13} />
      <Each of={answers().filter(answer => answer.request === m().request_id)} key={turn => turn.seq}>{turn => answer(turn().text)}</Each>
    </View>}</Each>
    <If when={active() && state()?.can_reply} else={
      <If when={active() && state() && !state()?.messages.some(m => m.delivery === 'unknown')}>
        <Label text={t('waiting_for_the_agent')} tone="muted" />
      </If>
    }>
      <Field name={t('reply_to_agent')} value={input()} set={value => { if (!stale()) input.set(value); }} multiline />
      <View style={{ flexDirection: 'row', gap: 8, flexWrap: 'wrap' }}>
        <Action text={stale() ? t('retry_original_input') : t('send_message')} primary disabled={busy() || (!stale() && !input().trim())}
          onPress={() => send(stale()?.kind ?? 'reply')} />
        <Action text={t('finish_conversation')} disabled={busy() || !!stale()} onPress={() => send('finish')} />
      </View>
    </If>
    <If when={error()}><Label text={error()} tone="error" /><Action text={t('check_conversation_receipt')} plain disabled={busy()} onPress={refresh} /></If>
  </View>;
}
