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
      result.set(receipt.state === 'allowed' ? 'Allowed once.' : 'Command denied.');
      selection.set(undefined);
    } catch {
      uncertain.set(true);
      error.set('Decision unconfirmed. Check the request before trying again.');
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
        <Label text="Approval requested" size={18} bold />
        <Each of={pending()} key={item => item.request_id}>{(item) =>
          <Action text="Review command" accessibilityLabel={`Review command: ${item().command}`} onPress={() => review(item())} />
        }</Each>
      </View>
    </If>
    <If when={result()}><Label text={result()} tone="muted" /></If>
    <If when={props.error}>
      <Label text={`Approvals unavailable. ${props.error}`} tone="error" />
      <Action text="Check approvals" onPress={props.refresh} />
    </If>
    <DetailsSheet title="Review command" open={!!selection()} close={() => selection.set(undefined)}>
      <If when={selection()}>{(item) => <>
        <DetailValue label="Command" value={item().command} />
        <DetailValue label="Working directory" value={`${item().workspace} / ${item().workdir}`} />
        <DetailValue label="Sandbox" value={item().sandbox_mode === 'read-only' ? 'Read only · Network denied' : 'Workspace write · Network denied'} />
        <If when={!current() || current()?.state !== 'pending'}>
          <Label text={current()?.state === 'allowed' ? 'Allowed once.' : current()?.state === 'denied' ? 'Command denied.' : 'This request is no longer pending.'} />
        </If>
        <If when={error()}><Label text={error()} tone="error" /></If>
        <If when={uncertain() || props.error}><Action text="Check decision" onPress={recheck} disabled={sending()} /></If>
        <Action text="Allow once" disabled={disabled()} primary onPress={() => decide('allowed')} />
        <Action text="Deny" disabled={disabled()} onPress={() => decide('denied')} />
      </>}</If>
    </DetailsSheet>
  </>;
}
