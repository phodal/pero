import { Clipboard, signal, View, WebView, windowSize } from 'nsh';
import { Action, colors, DetailsSheet, DetailValue, ios, Label, MoreMenu } from './ui';

export type PaperSource = { html: string; digest: string; title?: string; id?: string; app?: string; artifactReference?: string; location?: string; keepOnDevice?: () => Promise<void> };

export function PaperReader(props: {
  source: PaperSource; back: () => void; backLabel?: string; closeLabel?: string;
}) {
  const details = signal(false);
  const error = signal(false);
  const copyStatus = signal('');
  const saving = signal(false);
  const saved = signal(false);
  const downloadError = signal('');
  const title = () => props.source.title ?? 'Paper';
  const sourceDetails = () => <>
    <If when={props.source.app}>{(app) => <DetailValue label="App" value={app()} />}</If>
    <If when={props.source.id}>{(id) => <DetailValue label="Paper ID" value={id()} />}</If>
    <If when={props.source.location}><DetailValue label="Location" value={props.source.location!} /></If>
    <If when={props.source.keepOnDevice}>
      <Action text={saved() ? 'Saved on this device' : saving() ? 'Saving…' : 'Keep on this device'} disabled={saved() || saving()} onPress={async () => {
        saving.set(true);
        downloadError.set('');
        try {
          await props.source.keepOnDevice!();
          saved.set(true);
        } catch (err) {
          downloadError.set(err instanceof Error ? err.message : 'Could not save this PDF.');
        } finally {
          saving.set(false);
        }
      }} />
      <If when={downloadError()}><Label text={downloadError()} tone="error" /></If>
    </If>
    <DetailValue label="Revision SHA-256" value={props.source.digest} />
    <If when={props.source.artifactReference}>{reference => <View style={{ gap: 6 }}>
      <Action text="Copy Notebook reference" onPress={async () => {
        const result = await Clipboard.writeText(reference());
        copyStatus.set(result === 'written' ? 'Reference copied.' : result === 'requested' ? 'Copy requested.' : 'Select and copy the reference below.');
      }} />
      <If when={copyStatus()}>{status => <Label text={status()} tone="muted" />}</If>
      <If when={copyStatus().startsWith('Select')}><DetailValue label="Artifact reference" value={reference()} /></If>
    </View>}</If>
  </>;

  return <View style={{ flex: 1, minHeight: 0 }}>
    <If when={ios || windowSize().width < 760} else={
      <View style={{ gap: 8, padding: 12 }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
          <View style={{ flex: 1, minWidth: 0 }}><Label text={props.source.title ?? props.source.id ?? 'Paper'} bold /></View>
          <If when={props.source.title || props.source.app}><Action text="Source details" onPress={() => details.set(!details())} /></If>
          <Action text={props.closeLabel ?? 'Close PDF'} onPress={props.back} />
        </View>
        <If when={details()} else={
          <If when={!props.source.title}><View selectable><Label text={props.source.digest} tone="muted" size={12} /></View></If>
        }>{sourceDetails()}</If>
      </View>
    }>
      <View style={{
        flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 8,
        backgroundColor: colors().surface, borderBottomWidth: 1, borderColor: colors().border,
      }}>
        <Action text={props.backLabel ?? '‹ Paper'} accessibilityLabel={props.closeLabel ?? props.backLabel ?? 'Back to Paper'} plain onPress={props.back} />
        <View style={{ flex: 1, minWidth: 0 }}><Label text={title()} bold lines={1} /></View>
        <MoreMenu label="Reader actions" items={[{ id: 'source', label: 'Source details', icon: 'info.circle' }]}
          select={() => details.set(true)} />
      </View>
      <DetailsSheet title="Source details" open={details()} close={() => details.set(false)}>
        {sourceDetails()}
      </DetailsSheet>
    </If>
    <If when={error()}><View style={{ paddingHorizontal: 16 }}><Label text="Could not load the viewer." tone="error" /></View></If>
    <WebView html={props.source.html} style={{ flex: 1, minHeight: 0 }} onError={() => error.set(true)} />
  </View>;
}
