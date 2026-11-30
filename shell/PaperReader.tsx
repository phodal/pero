import { signal, View, WebView } from 'nsh';
import { Action, DetailsSheet, DetailValue, ios, Label, MoreMenu } from './ui';

export type PaperSource = { html: string; digest: string; title?: string; id?: string; app?: string };

export function PaperReader(props: {
  source: PaperSource; back: () => void; backLabel?: string; closeLabel?: string;
}) {
  const details = signal(false);
  const error = signal(false);
  const sourceDetails = () => <>
    <If when={props.source.app}>{(app) => <DetailValue label="App" value={app()} />}</If>
    <If when={props.source.id}>{(id) => <DetailValue label="Paper ID" value={id()} />}</If>
    <DetailValue label="Revision SHA-256" value={props.source.digest} />
  </>;

  return <View style={{ flex: 1, minHeight: 0 }}>
    <If when={ios} else={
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
      <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', paddingHorizontal: 4 }}>
        <Action text={props.backLabel ?? '‹ Paper'} accessibilityLabel={props.backLabel ?? 'Back to Paper'} plain onPress={props.back} />
        <If when={props.source.title}>{(title) =>
          <View style={{ flex: 1, minWidth: 0 }}><Label text={title()} bold lines={1} /></View>
        }</If>
        <MoreMenu label="Paper actions" items={[{ id: 'source', label: 'Source details', icon: 'info.circle' }]}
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
