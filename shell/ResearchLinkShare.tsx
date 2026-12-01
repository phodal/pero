import { Clipboard, platform, Share, signal, View } from 'nsh';
import { Action, Label } from './ui';
import { researchLinkURL, type ResearchLink } from './research-link';

export function ResearchLinkShare(props: { link: ResearchLink }) {
  const copy = signal(false);
  const status = signal('');
  if (platform.os === 'web') void Share.available().then(available => copy.set(!available)).catch(() => copy.set(true));
  async function share() {
    const url = researchLinkURL(props.link);
    status.set('');
    try {
      if (copy()) {
        const result = await Clipboard.writeText(url);
        status.set(result === 'written' ? 'Link copied.' : result === 'requested' ? 'Copy requested.' : 'Could not copy the link.');
      } else {
        await Share.show({ url });
      }
    } catch {
      status.set('Could not share the link.');
    }
  }
  return <View style={{ gap: 4 }}>
    <Action text={(copy() ? 'Copy ' : 'Share ') + (props.link.kind === 'paper' ? 'paper link' : 'run link')} onPress={share} />
    <If when={status()}>{message => <Label text={message()} tone="muted" />}</If>
  </View>;
}
