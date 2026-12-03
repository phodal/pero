import { t } from 'nsh/i18n';
import { signal, View } from 'nsh';
import type { AppHost, Run, ToolApproval, ToolApprovalDecision } from './app-host';
import { Action, DetailsSheet, DetailValue, Label } from './ui';

export function RunApprovals(props: {
  host: AppHost; run: Run; items: ToolApproval[]; error: string; refresh: () => Promise<void>;
}) {
  const selection = signal<ToolApproval>();
  const sending = signal(false);
  const uncertain = signal(false);
  const result = signal('');
  const error = signal('');
  const pending = () => props.items.filter(item => item.state === 'pending');
  const current = () => props.items.find(item => item.request_id === selection()?.request_id);
  const disabled = () => sending() || uncertain() || !!props.error || current()?.state !== 'pending';

  function review(item: ToolApproval) {
    selection.set(item);
    uncertain.set(false);
    error.set('');
    result.set('');
  }

  async function decide(decision: ToolApprovalDecision['decision']) {
    const item = current();
    if (!item || disabled()) return;
    sending.set(true);
    error.set('');
    try {
      const receipt = await props.host.decideToolApproval(props.run, item, decision);
      result.set(receipt.state === 'allowed' ? t('allowed_once') : t('command_denied'));
      selection.set(undefined);
    } catch {
      uncertain.set(true);
      error.set(t('decision_unconfirmed_check_the_request_before_trying'));
    } finally {
      await props.refresh();
      sending.set(false);
    }
  }

  async function recheck() {
    await props.refresh();
    if (!props.error) {
      uncertain.set(false);
      error.set('');
    }
  }

  return <>
    <If when={pending().length > 0}>
      <View style={{ gap: 8 }}>
        <Label text={t('approval_requested')} size={18} bold />
        <Each of={pending()} key={item => item.request_id}>{(item) =>
          <Action text={t('review_command')} accessibilityLabel={t('review_command_named', { command: item().command })} onPress={() => review(item())} />
        }</Each>
      </View>
    </If>
    <If when={result()}><Label text={result()} tone="muted" /></If>
    <If when={props.error}>
      <Label text={t('approvals_unavailable', { error: props.error })} tone="error" />
      <Action text={t('check_approvals')} onPress={props.refresh} />
    </If>
    <DetailsSheet title={t('review_command')} open={!!selection()} close={() => selection.set(undefined)}>
      <If when={selection()}>{(item) => <>
        <DetailValue label={t('command')} value={item().command} />
        <DetailValue label={t('working_directory')} value={`${item().workspace} / ${item().workdir}`} />
        <DetailValue label={t('sandbox')} value={item().sandbox_mode === 'read-only' ? t('read_only_network_denied') : t('workspace_write_network_denied')} />
        <If when={!current() || current()?.state !== 'pending'}>
          <Label text={current()?.state === 'allowed' ? t('allowed_once') : current()?.state === 'denied' ? t('command_denied') : t('this_request_is_no_longer_pending')} />
        </If>
        <If when={error()}><Label text={error()} tone="error" /></If>
        <If when={uncertain() || props.error}><Action text={t('check_decision')} onPress={recheck} disabled={sending()} /></If>
        <Action text={t('allow_once')} disabled={disabled()} primary onPress={() => decide('allowed')} />
        <Action text={t('deny')} disabled={disabled()} onPress={() => decide('denied')} />
      </>}</If>
    </DetailsSheet>
  </>;
}
