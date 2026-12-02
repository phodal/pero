import { t } from 'nsh/i18n';
import { cleanup, effect, lifecycle, Notifications, signal, View } from 'nsh';
import type { AppHost, PendingToolRun, Task } from './app-host';
import { Action, Label, NameStatusRow, RowGroup } from './ui';

export function ProjectApprovalActivity(props: {
  host: AppHost; project: string; visible: boolean; alerts: boolean; open: (task: Task) => void;
}) {
  const items = signal<PendingToolRun[]>([]);
  const error = signal('');
  const opening = signal(false);
  const shown = new Map<string, PendingToolRun>();
  let checking = false;
  let disposed = false;

  function clearAlerts() {
    for (const id of shown.keys()) void Notifications.close(id).catch(() => {});
    shown.clear();
  }

  async function refresh() {
    if (checking || disposed) return;
    checking = true;
    try {
      const pending = await props.host.pendingToolRuns(props.project);
      if (disposed) return;
      items.set(pending);
      error.set('');
      if (!props.alerts) return;
      const current = new Set<string>();
      for (const item of pending) {
        for (const request of item.requests) {
          const id = JSON.stringify([item.run_id, item.generation, request]);
          current.add(id);
          if (shown.has(id)) continue;
          const delivered = await Notifications.show({ id, title: t('worker_approval_requested'), body: t('open_pero_to_review_the_command') });
          if (disposed || !props.alerts) { if (delivered) await Notifications.close(id); return; }
          if (delivered) shown.set(id, item);
        }
      }
      for (const id of shown.keys()) {
        if (current.has(id)) continue;
        shown.delete(id);
        await Notifications.close(id);
      }
    } catch (err) {
      if (!disposed) error.set(err instanceof Error ? err.message : t('could_not_check_project_approvals'));
    } finally {
      checking = false;
    }
  }

  async function open(item: PendingToolRun) {
    if (opening() || disposed) return;
    opening.set(true);
    try {
      const detail = await props.host.task(item.task_id);
      if (disposed) return;
      if (detail.run?.id !== item.run_id || detail.run.generation !== item.generation || detail.run.status !== 'running') {
        await refresh();
        error.set(t('this_run_is_no_longer_waiting_for'));
        return;
      }
      props.open(detail.task);
    } catch (err) {
      if (!disposed) error.set(err instanceof Error ? err.message : t('could_not_open_this_run'));
    } finally {
      if (!disposed) opening.set(false);
    }
  }

  effect(() => {
    const alerts = props.alerts;
    if (!alerts) clearAlerts();
    if (lifecycle() !== 'active' || (!props.visible && !alerts)) return;
    void refresh();
    const timer = setInterval(refresh, 15_000);
    return () => clearInterval(timer);
  });
  effect(() => {
    if (!props.alerts) return;
    return Notifications.on('press', ({ id }) => {
      const item = shown.get(id);
      if (item) void open(item);
    });
  });
  cleanup(() => { disposed = true; clearAlerts(); });

  return <If when={props.visible && (items().length > 0 || error())}>
    <View style={{ gap: 4, paddingHorizontal: 20, paddingVertical: 8 }}>
      <Label text={t('needs_approval')} bold size={18} />
      <If when={error()}>
        <Label text={error()} tone="error" />
        <Action text={t('check_project_approvals')} onPress={refresh} />
      </If>
      <RowGroup plain>
        <Each of={items()} key={item => item.run_id}>{(item) =>
          <NameStatusRow name={item().title} status={String(item().requests.length)} disabled={opening() || !!error()}
            onPress={() => open(item())} />
        }</Each>
      </RowGroup>
    </View>
  </If>;
}
