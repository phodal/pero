import { Picker, Scroll, signal, View } from 'nsh';
import { PaperReader, type PaperSource } from './PaperReader';
import { listLocalPapers, type LocalPaper, maxLocalPaperBytes, readLocalPaper, saveLocalPaper } from './local-papers';
import { paperDocument } from './reader/document';
import { Action, colors, ios, Label } from './ui';

export function LocalPapers(props: {
  openShared: () => void; connected: boolean; showPrivacy: () => void;
}) {
  const papers = signal<LocalPaper[]>();
  const reader = signal<PaperSource>();
  const busy = signal(false);
  const error = signal('');

  async function load() {
    error.set('');
    try {
      papers.set(await listLocalPapers());
    } catch {
      error.set('Could not load local papers.');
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
      if (picked.status === 'tooLarge') throw new Error('Choose a PDF under 32 MB.');
      if (!picked.file) throw new Error('Download the PDF in Files, then try again.');
      const body = new Uint8Array(await picked.file.arrayBuffer());
      const paper = await saveLocalPaper(picked.name, body);
      papers.update(current => [...(current ?? []).filter(entry => entry.digest !== paper.digest), paper]
        .sort((a, b) => a.title.localeCompare(b.title)));
      show(paper, body);
    } catch (err) {
      error.set(err instanceof Error && !('code' in err) ? err.message : 'Could not import the PDF.');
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
      error.set('Could not open this copy. Import the PDF again.');
    } finally {
      busy.set(false);
    }
  }

  return <View style={{ flex: 1, backgroundColor: colors().surface }}>
    <If when={reader()} else={
      <View style={{ flex: 1, alignSelf: 'center', width: '100%', maxWidth: 720 }}>
        <View style={{ paddingHorizontal: 16, gap: 8, flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between' }}>
          <Label text="Papers" size={22} bold />
          <Action text="Import PDF" onPress={importPdf} primary disabled={busy() || (!papers() && !error())} />
        </View>
        <Scroll style={{ flex: 1 }}>
          <View style={{ padding: 16, gap: 8 }}>
            <If when={error()}><Label text={error()} tone="error" /></If>
            <If when={!papers() && error()}><Action text="Retry" onPress={load} plain disabled={busy()} /></If>
            <If when={papers()?.length === 0 && !busy() && !error()}><Label text="No local papers yet." tone="muted" /></If>
            <Each of={papers()} key={item => item.digest}>{(paper) =>
              <Action text={paper().title} onPress={() => open(paper())} plain disabled={busy()} />
            }</Each>
          </View>
        </Scroll>
        <View style={{ paddingHorizontal: 10, flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap' }}>
          <Action text={props.connected ? 'Return to workspace' : 'Shared workspace'} onPress={props.openShared} plain disabled={busy()} />
          <If when={ios}><Action text="Privacy policy" plain onPress={props.showPrivacy} /></If>
        </View>
      </View>
    }>{(source) => <PaperReader source={source()} back={() => reader.set(undefined)} />}</If>
  </View>;
}
