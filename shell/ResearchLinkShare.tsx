import { t } from 'nsh/i18n';
import { Clipboard, Share, signal, View } from 'nsh';
import { Action, Label } from './ui';
import { researchLinkURL, type ResearchLink } from './research-link';

export function ResearchLinkShare(props: { link: ResearchLink }) {
  const copy = signal(false);
  const status = signal('');
  void Share.available().then(available => copy.set(!available)).catch(() => copy.set(true));
  async function share() {
    const url = researchLinkURL(props.link);
    status.set('');
    try {
      if (copy()) {
        const result = await Clipboard.writeText(url);
        status.set(result === 'written' ? t('link_copied') : result === 'requested' ? t('copy_requested') : t('could_not_copy_the_link'));
      } else {
        await Share.show({ url });
      }
    } catch {
      status.set(t('could_not_share_the_link'));
    }
  }
  return <View style={{ gap: 4 }}>
    <Action text={props.link.kind === 'paper' ? t(copy() ? 'copy_paper_link' : 'share_paper_link') : t(copy() ? 'copy_run_link' : 'share_run_link')} onPress={share} />
    <If when={status()}>{message => <Label text={message()} tone="muted" />}</If>
  </View>;
}
