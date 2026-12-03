import { t } from 'nsh/i18n';
import { Image, Picker, Scroll, signal, Text, View } from 'nsh';
import { PaperReader, type PaperSource } from './PaperReader';
import { listLocalPapers, type LocalPaper, maxLocalPaperBytes, readLocalPaper, saveLocalPaper } from './local-papers';
import { paperDocument } from './reader/document';
import { Action, colors, ios, Label, NameStatusRow, RowGroup } from './ui';
import paperIcon from './assets/icons.generated/file-text.svg';

export function LocalPapers(props: {
  openShared: () => void; connected: boolean; showPrivacy: () => void;
}) {
  const papers = signal<LocalPaper[]>();
  const reader = signal<PaperSource>();
  const busy = signal(false);
  const error = signal('');
  const empty = () => papers()?.length === 0 && !error();
  const workspaceLabel = () => props.connected ? t('return_to_workspace') : t('shared_workspace');
  const gutter = ios ? 20 : 16;

  async function load() {
    error.set('');
    try {
      papers.set(await listLocalPapers());
    } catch {
      error.set(t('could_not_load_local_papers'));
    }
  }
  void load();

  function show(paper: LocalPaper, body: Uint8Array) {
    reader.set({ html: paperDocument(body, ios), digest: paper.digest, title: paper.title });
  }

  async function importPdf() {
    busy.set(true);
    error.set('');
    try {
      const [picked] = await Picker.pickFiles({
        filters: [{ name: 'PDF', extensions: ['pdf'] }], maxSize: maxLocalPaperBytes,
      });
      if (!picked) return;
      if (picked.status === 'tooLarge') throw new Error(t('choose_a_pdf_under_32_mb'));
      if (!picked.file) throw new Error(t('download_the_pdf_in_files_then_try'));
      const body = new Uint8Array(await picked.file.arrayBuffer());
      const paper = await saveLocalPaper(picked.name, body);
      papers.update(current => [...(current ?? []).filter(entry => entry.digest !== paper.digest), paper]
        .sort((a, b) => a.title.localeCompare(b.title)));
      show(paper, body);
    } catch (err) {
      error.set(err instanceof Error && !('code' in err) ? err.message : t('could_not_import_the_pdf'));
    } finally {
      busy.set(false);
    }
  }

  async function open(paper: LocalPaper) {
    busy.set(true);
    error.set('');
    try {
      show(paper, await readLocalPaper(paper));
    } catch {
      error.set(t('could_not_open_this_copy_import_the'));
    } finally {
      busy.set(false);
    }
  }

  return <View style={{ flex: 1, backgroundColor: reader() ? colors().surface : colors().bg }}>
    <If when={reader()} else={
      <View style={{ flex: 1, alignSelf: 'center', width: '100%', maxWidth: 720 }}>
        <View style={{
          paddingHorizontal: gutter, paddingTop: ios ? 12 : 16, gap: 8,
          alignItems: 'center', justifyContent: 'space-between', flexDirection: 'row', flexWrap: 'wrap',
        }}>
          <If when={ios} else={<Label text={t('papers')} size={30} bold />}>
            <Text role="header" accessibilityLevel={1} style={{ fontSize: 34, fontWeight: '700', color: colors().text }}>{t('papers')}</Text>
          </If>
          <If when={!empty()}>
            <Action text={t('import_pdf')} onPress={importPdf} primary disabled={busy() || (!papers() && !error())} />
          </If>
        </View>
        <Scroll style={{ flex: 1 }}>
          <View style={{ padding: gutter, gap: 16 }}>
            <If when={!papers() && !error()}><Label text={t('loading_local_papers_busy')} tone="muted" /></If>
            <If when={error()}>
              <View role="alert" style={{ backgroundColor: colors()['error-bg'], gap: 4, borderRadius: 12, padding: 12 }}>
                <Label text={error()} tone="error" />
                <If when={!papers()}>
                  <View style={{ alignSelf: 'flex-start', marginLeft: -12 }}>
                    <Action text={t('retry')} onPress={load} plain disabled={busy()} />
                  </View>
                </If>
              </View>
            </If>
            <If when={empty()}>
              <View style={{
                alignItems: 'center', paddingHorizontal: 24, paddingVertical: ios ? 28 : 24,
                gap: 12, borderRadius: 14, borderWidth: ios ? 0 : 1,
                borderColor: colors().border, backgroundColor: ios ? colors().bg : colors().surface,
              }}>
                <If when={ios} else={<Label text={t('no_local_papers_yet')} tone="muted" />}>
                  <View accessibilityElementsHidden style={{ width: 52, height: 52, borderRadius: 16,
                    backgroundColor: colors()['accent-soft'], alignItems: 'center', justifyContent: 'center' }}>
                    <Image src={paperIcon} style={{ width: 26, height: 26, tintColor: colors()['accent-text'] }} />
                  </View>
                  <Label text={t('no_local_papers')} bold size={21} />
                  <Text style={{ textAlign: 'center', fontSize: 16, color: colors()['text-muted'] }}>{t('import_a_pdf_to_read_it_offline')}</Text>
                </If>
                <Action text={t('import_pdf')} onPress={importPdf} primary disabled={busy()} />
              </View>
            </If>
            <If when={papers()?.length}>
              <RowGroup>
                <Each of={papers()} key={item => item.digest}>{(paper, index) =>
                  <NameStatusRow name={paper().title} onPress={() => open(paper())} disabled={busy()}
                    divider={ios && index() > 0} />
                }</Each>
              </RowGroup>
            </If>
          </View>
        </Scroll>
        <View style={{ paddingHorizontal: gutter, paddingTop: 8, paddingBottom: ios ? 0 : 16 }}>
          <RowGroup>
            <NameStatusRow name={workspaceLabel()} onPress={props.openShared} disabled={busy()} />
          </RowGroup>
          <If when={ios}>
            <View style={{ alignSelf: 'flex-start' }}>
              <Action text={t('privacy_policy')} plain onPress={props.showPrivacy} />
            </View>
          </If>
        </View>
      </View>
    }>{(source) => <PaperReader source={source()} back={() => reader.set(undefined)} />}</If>
  </View>;
}
