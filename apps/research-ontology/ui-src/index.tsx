import React, { useEffect, useMemo, useRef, useState } from 'react';
import { requestAppShell, useAppContext, useAppI18n } from '@pero/app-sdk';
import {
  AppBar, Button, EmptyIllustration, EmptyState, Feedback, Icon, IconButton, LoadingSkeleton, Popover, SkeletonBlock, SkeletonText,
  Tabs, TabsContent, TabsList, TabsTrigger,
} from '@pero/app-sdk/ui';
import type { MeasureTag } from './graph-canvas';
import { GraphWorkspace, type OpenedTag } from './instance-graph';
import { catalogEntries, ObjectCatalog } from './object-catalog';
import { ObjectWorkspace } from './object-page';
import {
  alignedObjectKey, alignmentVerified, keyId, messages, newerKnowledge, objectPageKey, type AlignTarget, type End, type Knowledge, type ObjectKey,
  type ObjectPage, type EvidenceSource, type ReviewChoice, type VerifiedAlignment,
} from './ontology';
import { SchemaWorkspace } from './schema';
import { mountSharedElement } from './shared-element';
import type { Target } from './shared-motion';
import './styles.css';
import './local-graph.css';

async function projectRequest<T>(request: object): Promise<T> {
  const response = await fetch('/host/project-ontology', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(request),
  });
  if (!response.ok) throw new Error(await response.text());
  return response.json() as Promise<T>;
}

/** The object page's title, when the page on show is the object `id` names (any page's when `id` is omitted). */
function pageTitle(id?: string) {
  const head = document.querySelector<HTMLElement>('#ontology-object [data-object]');
  return head && (id === undefined || head.dataset.object === id) ? head.querySelector<HTMLElement>('.pero-inspector-title') : null;
}
/** The title's text box, with the App as its stage. */
function titlePlace(title: HTMLElement | null, stage: HTMLElement | null): Target {
  if (!title || !stage) return undefined;
  const range = document.createRange();
  range.selectNodeContents(title);
  const box = range.getBoundingClientRect(), area = stage.getBoundingClientRect();
  return {shape: {x: box.left, y: box.top, width: box.width, height: box.height, font: parseFloat(getComputedStyle(title).fontSize), chrome: 0},
    stage: {x: area.left, y: area.top, width: area.width, height: area.height}};
}

/** `project/<id>` opens the ontology; `/dataset/<id>` also opens that dataset's object page. */
type Location = { projectId: string; dataset?: string; sequence: number };

type GraphView = 'graph' | 'object' | 'schema';
function isGraphView(value: unknown): value is GraphView {
  return value === 'graph' || value === 'object' || value === 'schema';
}

export default function ProjectOntology() {
  const { t } = useAppI18n(messages);
  const [location, setLocation] = useState<Location | null>(null);
  useEffect(() => {
    const receive = (event: MessageEvent) => {
      if (event.source !== window.parent || event.data?.type !== 'pero:app:location') return;
      if (typeof event.data.location !== 'string') return;
      const match = /^project\/([a-zA-Z0-9_-]{1,128})(?:\/dataset\/(ds-[a-f0-9]{32}))?$/.exec(event.data.location);
      if (match) setLocation(prior => ({projectId: match[1], dataset: match[2], sequence: (prior?.sequence ?? 0) + 1}));
    };
    window.addEventListener('message', receive);
    return () => window.removeEventListener('message', receive);
  }, []);
  return location ? <OntologyWorkspace key={location.projectId} location={location}/> :
    <main className="ontology-app ontology-pane-state"><EmptyState icon={<EmptyIllustration kind="connections"/>} heading={t('ontology')} description={t('selectProject')}/></main>;
}

function OntologyWorkspace({ location }: { location: Location }) {
  const { t, locale } = useAppI18n(messages);
  const { active, ontologySidebar, ontologyCitation } = useAppContext();
  const projectId = location.projectId;
  const [knowledge, setKnowledge] = useState<Knowledge | null>(null);
  const [loading, setLoading] = useState(true);
  const [overview, setOverview] = useState(false);
  const [view, setView] = useState<GraphView | null>(null);
  const [objectSearch, setObjectSearch] = useState('');
  const [objectKey, setObjectKey] = useState<ObjectKey | null>(null);
  const [refreshes, setRefreshes] = useState(0);
  const [pageReloads, setPageReloads] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [sourceError, setSourceError] = useState('');
  /* The last verified alignment, and the last one the graph has settled; the compare card tracks its own. */
  const [aligned, setAligned] = useState<VerifiedAlignment | null>(null);
  const [graphSettled, setGraphSettled] = useState(0);
  /*
   * The graph's focused tag outlives the Graph tab, so Back lands on it. Opening a page asks its heading to take the
   * keyboard focus, and Back asks the graph to; each request is taken once by the surface that mounts.
   */
  const [graphFocus, setGraphFocus] = useState('');
  const titleFocus = useRef(false), graphTakesFocus = useRef(false);
  const takeTitleFocus = () => { const pending = titleFocus.current; titleFocus.current = false; return pending; };
  const takeGraphFocus = () => { const pending = graphTakesFocus.current; graphTakesFocus.current = false; return pending; };
  const measureTag = useRef<MeasureTag | null>(null);
  const app = useRef<HTMLElement>(null), layer = useRef<HTMLDivElement>(null);
  const shared = useRef<ReturnType<typeof mountSharedElement> | null>(null);
  useEffect(() => {
    const controller = shared.current = mountSharedElement(layer.current!);
    return () => { controller.cancel(); shared.current = null; };
  }, []);
  /* Continuous CSS motion pauses with the lens's idle loop when the window loses focus. */
  const [windowFocused, setWindowFocused] = useState(() => document.hasFocus());
  useEffect(() => {
    const update = () => setWindowFocused(document.hasFocus());
    for (const type of ['focus', 'blur'] as const) window.addEventListener(type, update);
    return () => { for (const type of ['focus', 'blur'] as const) window.removeEventListener(type, update); };
  }, []);

  useEffect(() => {
    if (!active) return;
    let current = true;
    setLoading(true);
    setError('');
    void projectRequest<Knowledge>({ operation: 'view', projectId })
      .then(result => { if (current) setKnowledge(previous => newerKnowledge(previous, result)); })
      .catch(reason => { if (current) setError(reason instanceof Error ? reason.message : String(reason)); })
      .finally(() => { if (current) setLoading(false); });
    return () => { current = false; };
  }, [active, projectId, refreshes]);

  const locationSequence = useRef(location.sequence);
  useEffect(() => {
    locationSequence.current = location.sequence;
    if (!location.dataset) return;
    setView('object');
    setObjectKey(null);
  }, [location.sequence]);
  const entries = useMemo(() => knowledge ? catalogEntries(knowledge) : [], [knowledge]);
  const selectedKey = knowledge && objectPageKey(objectKey, knowledge.objects, location.dataset);
  const shownKey = selectedKey ?? (!location.dataset ? (entries.find(entry => entry.key.kind === 'object') ?? entries[0])?.key ?? null : null);

  /** Every action runs from a reason dialog, which shows a rejection next to the reason. */
  async function mutate(request: object): Promise<{ knowledge: Knowledge } | { error: string }> {
    setBusy(true);
    try {
      const result = await projectRequest<Knowledge>({ ...request, projectId });
      setKnowledge(prior => newerKnowledge(prior, result));
      setPageReloads(value => value + 1);
      return { knowledge: result };
    } catch (reason) {
      return { error: reason instanceof Error ? reason.message : String(reason) };
    } finally { setBusy(false); }
  }

  const failure = (result: { knowledge: Knowledge } | { error: string }) => 'error' in result ? result.error : null;
  const review = async (assertionId: string, choice: ReviewChoice, reason: string) =>
    failure(await mutate({ operation: 'review', assertionId, choice, reason }));
  const unlink = async (assertionId: string, end: End, reason: string) =>
    failure(await mutate({ operation: 'unlink', assertionId, end, reason }));
  async function align(ends: { assertionId: string; end: End }[], target: AlignTarget, reason: string) {
    const before = knowledge?.objects ?? [];
    const source = ends[0] && knowledge?.assertions.find(row => row.id === ends[0].assertionId)?.[ends[0].end];
    const started = locationSequence.current;
    const result = await mutate({ operation: 'align', ends, target, reason });
    const key = alignedObjectKey(target, before, 'knowledge' in result ? result.knowledge : null, started, locationSequence.current);
    if (key) {
      setObjectKey(key);
      titleFocus.current = true;
    }
    if (key && source && 'knowledge' in result && alignmentVerified(result.knowledge, ends, key)) {
      setAligned(prior => ({from: keyId(source.key), into: keyId(key), identity: source.status, sequence: (prior?.sequence ?? 0) + 1}));
    }
    return failure(result);
  }

  /* A page opened from a tag grows out of it into the title; any other open lands at once. */
  function openObject(key: ObjectKey, from?: OpenedTag) {
    setObjectKey(key);
    setView('object');
    titleFocus.current = true;
    const id = keyId(key);
    if (from) shared.current?.fly({id, label: from.label, direction: 'open', from: from.shape,
      to: () => titlePlace(pageTitle(id), app.current), destination: () => pageTitle(id)});
    else shared.current?.cancel();
  }

  /*
   * Back collapses the title into the object's tag where the graph draws it now; with no such tag in view the ghost
   * fades. The Back button moves the keyboard focus to the graph, a tab switch leaves it on the tab.
   */
  function back(moveFocus: boolean) {
    const id = shownKey ? keyId(shownKey) : '', title = pageTitle();
    setGraphFocus(id);
    setView('graph');
    graphTakesFocus.current = moveFocus;
    shared.current?.fly({id, label: title?.textContent ?? '', direction: 'back', from: titlePlace(title, app.current)?.shape ?? null,
      to: () => measureTag.current ? measureTag.current(id) : undefined});
  }

  function openSource(href: string, citation?: {relation: string; quote: string}) {
    void requestAppShell('open-research-source', ontologyCitation && citation ? { href, citation } : { href })
      .catch(reason => setSourceError(reason instanceof Error ? reason.message : String(reason)));
  }

  const openEvidence = (source: EvidenceSource, citation?: {relation: string; quote: string}) => {
    if (source.kind !== 'material') openSource('pero-app-location://paper-agent/main/paper/' + source.paperId
      + '/pdf/' + source.documentId + '/' + source.fileDigest + '/page/' + source.page, citation);
  };
  const loadObject = (key: ObjectKey) => projectRequest<ObjectPage>({ operation: 'object', projectId, key });
  const refresh = () => {
    setRefreshes(value => value + 1);
    setPageReloads(value => value + 1);
  };
  const invalidRecords = knowledge?.invalidRecords.length ?? 0;
  const tab = view ?? (entries.length ? 'graph' : 'schema');
  function selectView(value: GraphView) {
    if (tab === 'object' && value === 'graph' && selectedKey) back(false);
    else { shared.current?.cancel(); setView(value); }
  }
  useEffect(() => {
    if (!ontologySidebar) return;
    const receive = (event: MessageEvent) => {
      if (event.source === window.parent && event.data?.type === 'pero:app:ontology-view' && isGraphView(event.data.view)) selectView(event.data.view);
    };
    window.addEventListener('message', receive);
    return () => window.removeEventListener('message', receive);
  });
  useEffect(() => {
    if (ontologySidebar && active) void requestAppShell('ontology-view-changed', {view: tab}).catch(() => {});
  }, [active, ontologySidebar, tab]);
  return <section ref={app} className="ontology-app" aria-label={t('ontology')} data-window={windowFocused ? undefined : 'blurred'} data-external-ontology-nav={ontologySidebar || undefined}
    data-local-graph={tab === 'graph' && !overview || undefined}>
    <Tabs className="ontology-tabs" value={tab} orientation="vertical" onValueChange={value => { if (isGraphView(value)) selectView(value); }}>
      <header className="ontology-header">
        <div className="ontology-title"><h1 title={knowledge?.project.title}>{knowledge?.project.title ?? t('ontology')}</h1></div>
        <AppBar actions={<>
          {invalidRecords > 0 && <Popover label={t('invalidRecordsChip', {count: invalidRecords})} triggerClassName="ontology-invalid-chip"
            contentClassName="ontology-invalid-panel" trigger={<><Icon name="alert-circle" size={14}/>{t('invalidRecordsChip', {count: invalidRecords})}</>}>
            {() => <p>{t('invalidRecords', {count: invalidRecords})}</p>}
          </Popover>}
          <IconButton label={t('refresh')} disabled={loading} onClick={refresh}><Icon name="refresh"/></IconButton>
        </>}/>
      </header>
      {!ontologySidebar && <TabsList className="ontology-view-nav" variant="navigation" aria-label={t('ontology')}>
        <TabsTrigger value="object"><Icon name="database" size={16}/>{t('object')}</TabsTrigger>
        <TabsTrigger value="graph"><Icon name="network" size={16}/>{t('graph')}</TabsTrigger>
        <TabsTrigger value="schema" title={knowledge ? t('version', {version: knowledge.ontology.version}) : undefined}>
          <Icon name="layers" size={16}/>{t('schema')}
        </TabsTrigger>
      </TabsList>}
      <div className="ontology-main">
      {error && knowledge && <Feedback kind="error" variant="block" className="ontology-error">
        <span>{t('refreshFailed', {error})}</span><Button variant="ghost" disabled={loading} onClick={refresh}>{t('retry')}</Button>
      </Feedback>}
      {sourceError && <Feedback kind="error" variant="block" className="ontology-error">
        <span>{t('sourceFailed', {error: sourceError})}</span>
        <IconButton label={t('close')} onClick={() => setSourceError('')}><Icon name="x"/></IconButton>
      </Feedback>}
      {!knowledge && (error ? <section className="ontology-pane-state">
        <EmptyState role="alert" icon={<Icon name="alert-circle" size={20}/>} heading={t('loadFailed')} description={error}
          actions={<Button disabled={loading} onClick={refresh}><Icon name="refresh"/>{t('retry')}</Button>}/>
      </section> : <LoadingSkeleton label={t('loading')} className="ontology-workspace-skeleton">
        <div className="ontology-skeleton-side"><SkeletonBlock shape="surface"/><SkeletonText/><SkeletonText/></div>
        <div className="ontology-skeleton-canvas"/>
        <div className="ontology-skeleton-side"><SkeletonBlock shape="title" width="60%"/><SkeletonText/></div>
      </LoadingSkeleton>)}
      <TabsContent value="schema" className="ontology-pane">
        {knowledge && <SchemaWorkspace ontology={knowledge.ontology} assertions={knowledge.assertions} objects={knowledge.objects} openObject={openObject} t={t}/>}
      </TabsContent>
      <TabsContent value="graph" className="ontology-pane">
        {knowledge && <GraphWorkspace knowledge={knowledge} reviewing={busy} review={review} openEvidence={openEvidence} openObject={openObject}
          settling={aligned && aligned.sequence > graphSettled ? aligned : undefined} onSettled={() => setGraphSettled(aligned?.sequence ?? 0)}
          overview={overview} setOverview={setOverview} focusedId={graphFocus} setFocusedId={setGraphFocus} measureRef={measureTag} takeFocus={takeGraphFocus} t={t}/>}
      </TabsContent>
      <TabsContent value="object" className="ontology-pane">
        {knowledge && <div className="ontology-dossier">
          <ObjectCatalog entries={entries} current={shownKey} search={objectSearch} onSearch={setObjectSearch} open={openObject} t={t}/>
          {shownKey
          ? <ObjectWorkspace load={loadObject} objectKey={shownKey} revision={knowledge.revision} reload={pageReloads} objects={knowledge.objects} assertions={knowledge.assertions}
            aligned={aligned} busy={busy} review={review} align={align} unlink={unlink} openObject={openObject} openEvidence={openEvidence}
            openSource={openSource} back={() => back(true)} takeTitleFocus={takeTitleFocus} t={t} locale={locale}/>
          : <section className="ontology-pane-state"><EmptyState icon={<EmptyIllustration kind="search"/>} heading={t('noObjectOpen')}
            description={t(location.dataset ? 'datasetUnaligned' : 'chooseObject')}
            actions={<Button onClick={() => setView('graph')}><Icon name="network"/>{t('openGraph')}</Button>}/></section>}
        </div>}
      </TabsContent>
      </div>
    </Tabs>
    <div ref={layer} className="ontology-shared-layer" aria-hidden="true"/>
  </section>;
}
