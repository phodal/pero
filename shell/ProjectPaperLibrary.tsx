import { signal, View } from 'nsh';
import type { AppHost, ProjectPaper } from './app-host';
import { Action, Field, Label, NameStatusRow, RowGroup } from './ui';

export function ProjectPaperLibrary(props: {
  host: AppHost; project: string; busy: boolean; open: (paper: ProjectPaper) => void;
}) {
  const search = signal('');
  const applied = signal('');
  const page = signal<{ papers: ProjectPaper[]; next: string }>();
  const busy = signal(false);
  const error = signal('');

  async function load(query: string, after = '') {
    if (busy()) return;
    busy.set(true);
    error.set('');
    try {
      const result = await props.host.projectPapers(props.project, query, after);
      applied.set(query);
      page.set({ papers: after ? [...(page()?.papers ?? []), ...result.papers] : result.papers, next: result.next });
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : 'Could not load project papers.');
    } finally {
      busy.set(false);
    }
  }
  void load('');

  return <View style={{ gap: 8 }}>
    <If when={page() && (page()!.papers.length > 0 || !!applied())}>
      <Field name="Search project papers" value={search()} set={search.set} placeholder="Filename or revision" />
      <Action text="Search" disabled={busy()} onPress={() => load(search().trim())} />
    </If>
    <If when={busy()}><Label text="Loading project papers…" tone="muted" /></If>
    <If when={error()}><Label text={error()} tone="error" /><Action text="Retry project papers" onPress={() => load(search().trim())} /></If>
    <If when={page()?.papers.length}>
      <RowGroup><Each of={page()!.papers} key={paper => paper.id}>{paper =>
        <NameStatusRow name={paper().title} disabled={props.busy} onPress={() => props.open(paper())} />
      }</Each></RowGroup>
    </If>
    <If when={page() && !page()!.papers.length && !error() && !busy()}>
      <Label text={applied() ? 'No matching papers.' : 'No shared papers yet.'} tone="muted" />
    </If>
    <If when={page()?.next}><Action text="More papers" disabled={busy()} onPress={() => load(applied(), page()!.next)} /></If>
  </View>;
}
