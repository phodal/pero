import { t } from 'nsh/i18n';
import type { ResearchLink } from './research-link';
import { ResearchLinkShare } from './ResearchLinkShare';
import { Clipboard, type ClipboardWrite, signal, View, WebView, windowSize } from 'nsh';
import { highlightDocument, type HighlightPage, type HighlightRect, type HighlightRequest } from './reader/highlights';
import type { AppHost } from './app-host';
import { SharedNotebook } from './SharedNotebook';
import { Action, colors, DetailsSheet, DetailValue, ios, Label, MoreMenu } from './ui';

export type PaperSource = {
  html: string; digest: string; title?: string; id?: string; app?: string;
  link?: ResearchLink; artifactReference?: string; location?: string; keepOnDevice?: () => Promise<void>;
  highlights?: (input: HighlightRequest) => Promise<HighlightPage>;
  renderPage?: (page: number, rects: HighlightRect[]) => string;
};

export function PaperReader(props: {
  source: PaperSource; host?: AppHost; project?: string; back: () => void; backLabel?: string; closeLabel?: string;
}) {
  const details = signal(false);
  const error = signal(false);
  const finding = signal(false);
  const copyStatus = signal<ClipboardWrite>();
  const saving = signal(false);
  const saved = signal(false);
  const downloadError = signal('');
  const showing = signal(false);
  const loading = signal(false);
  const notice = signal('');
  const highlights = signal<HighlightPage>();
  const rendered = signal<string>();
  let currentPage = 1;
  async function request(input: HighlightRequest) {
    if (!props.source.highlights || loading()) return;
    showing.set(true);
    loading.set(true);
    notice.set('');
    try {
      highlights.set(await props.source.highlights(input));
    } catch (err) {
      notice.set(err instanceof Error ? err.message : t('could_not_open_highlights'));
    } finally { loading.set(false); }
  }
  function showPDF(page: number, rects: HighlightRect[] = []) {
    currentPage = page;
    rendered.set(props.source.renderPage?.(page, rects));
    showing.set(false);
    notice.set('');
    highlights.set(undefined);
  }
  function message(data: string) {
    if (!props.source.highlights) return;
    let event;
    try { event = JSON.parse(data); } catch { return; }
    if (!event || typeof event !== 'object') return;
    if (!showing()) {
      if (event.type === 'paper-page' && Number.isInteger(event.page) && event.page > 0) currentPage = event.page;
      return;
    }
    if (event.action === 'show') {
      const item = highlights()?.annotations.find(a => a.id === event.id);
      if (item) showPDF(item.page, item.rects);
    } else if (Number.isInteger(event.page) && event.page > 0 && (event.action === 'read' || event.action === 'create')) {
      void request({ action: event.action, page: event.page, start: event.start, end: event.end, note: event.note });
    }
  }
  const title = () => props.source.title ?? t('paper');
  const sourceDetails = () => <>
    <If when={props.source.app}>{(app) => <DetailValue label={t('app')} value={app()} />}</If>
    <If when={props.source.id}>{(id) => <DetailValue label={t('paper_id')} value={id()} />}</If>
    <If when={props.source.location}><DetailValue label={t('location')} value={props.source.location!} /></If>
    <If when={props.source.keepOnDevice}>
      <Action text={saved() ? t('saved_on_this_device') : saving() ? t('saving_busy') : t('keep_on_this_device')} disabled={saved() || saving()} onPress={async () => {
        saving.set(true);
        downloadError.set('');
        try {
          await props.source.keepOnDevice!();
          saved.set(true);
        } catch (err) {
          downloadError.set(err instanceof Error ? err.message : t('could_not_save_this_pdf'));
        } finally {
          saving.set(false);
        }
      }} />
      <If when={downloadError()}><Label text={downloadError()} tone="error" /></If>
    </If>
    <DetailValue label={t('revision_sha_256')} value={props.source.digest} />
    <If when={props.source.link}>{link => <ResearchLinkShare link={link()} />}</If>
    <If when={props.source.artifactReference}>{reference => <View style={{ gap: 6 }}>
      <If when={props.host && props.project}>
        <If when={finding()} else={<Action text={t('add_finding')} onPress={() => finding.set(true)} />}>
          <SharedNotebook host={props.host!} project={props.project!} source={reference()} />
        </If>
      </If>
      <Action text={t('copy_notebook_reference')} onPress={async () => {
        const result = await Clipboard.writeText(reference());
        copyStatus.set(result);
      }} />
      <If when={copyStatus()}>{status => <Label text={t(status() === 'written' ? 'reference_copied' : status() === 'requested' ? 'copy_requested' : 'select_and_copy_the_reference_below')} tone="muted" />}</If>
      <If when={copyStatus() === 'failed'}><DetailValue label={t('artifact_reference')} value={reference()} /></If>
    </View>}</If>
  </>;

  return <View style={{ flex: 1, minHeight: 0 }}>
    <If when={ios || windowSize().width < 760} else={
      <View style={{ gap: 8, padding: 12 }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
          <View style={{ flex: 1, minWidth: 0 }}><Label text={props.source.title ?? props.source.id ?? t('paper')} bold /></View>
          <If when={props.source.highlights}><Action text={t('highlights')} onPress={() => void request({ action: 'read', page: currentPage })} /></If>
          <If when={props.source.title || props.source.app}><Action text={t('source_details')} onPress={() => details.set(!details())} /></If>
          <Action text={props.closeLabel ?? t('close_pdf')} onPress={props.back} />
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
        <Action text={props.backLabel ?? t('nav_back_paper')} accessibilityLabel={props.closeLabel ?? props.backLabel ?? t('back_to_paper')} plain onPress={props.back} />
        <View style={{ flex: 1, minWidth: 0 }}><Label text={title()} bold lines={1} /></View>
        <MoreMenu label={t('reader_actions')} items={[...(props.source.highlights ? [{ id: 'highlights', label: t('highlights'), icon: 'highlighter' }] : []), { id: 'source', label: t('source_details'), icon: 'info.circle' }]}
          select={id => id === 'highlights' ? void request({ action: 'read', page: currentPage }) : details.set(true)} />
      </View>
      <DetailsSheet title={t('source_details')} open={details()} close={() => details.set(false)}>
        {sourceDetails()}
      </DetailsSheet>
    </If>
    <If when={error()}><View style={{ paddingHorizontal: 16 }}><Label text={t('could_not_load_the_viewer')} tone="error" /></View></If>
    <If when={showing()} else={
      <WebView html={rendered() ?? props.source.html} style={{ flex: 1, minHeight: 0 }} onMessage={e => message(e.data)} onError={() => error.set(true)} />
    }>
      <View style={{ paddingHorizontal: 12, flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between' }}>
        <Label text={t('highlights')} bold />
        <Action text={t('back_to_pdf')} plain disabled={loading()} onPress={() => showPDF(highlights()?.page ?? currentPage)} />
      </View>
      <If when={loading()}><Label text={t('loading_highlights_busy')} tone="muted" /></If>
      <If when={notice()}>{(detail) => <Label text={detail()} tone="error" />}</If>
      <If when={highlights()}>{(page) =>
        <WebView html={highlightDocument(page())} style={{ flex: 1, minHeight: 0 }} onMessage={e => message(e.data)} />
      }</If>
    </If>
  </View>;
}
