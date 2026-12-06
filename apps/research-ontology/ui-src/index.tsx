import React, { useEffect, useRef, useState } from 'react';
import { requestAppShell, useAppContext, useAppI18n } from '@pero/app-sdk';
import {
  AppBar, Button, EmptyIllustration, EmptyState, Feedback, Icon, IconButton, LoadingSkeleton, Popover, SkeletonBlock, SkeletonText,
  Tabs, TabsContent, TabsList, TabsTrigger,
} from '@pero/app-sdk/ui';
import { GraphWorkspace } from './instance-graph';
import { ObjectWorkspace } from './object-page';
import {
  alignedObjectKey, alignmentVerified, keyId, messages, newerKnowledge, objectPageKey, type AlignTarget, type End, type Knowledge, type ObjectKey,
  type ObjectPage, type PaperSource, type ReviewChoice, type VerifiedAlignment,
} from './ontology';
import { SchemaWorkspace } from './schema';
import './styles.css';

async function projectRequest<T>(request: object): Promise<T> {
  const response = await fetch('/host/project-ontology', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(request),
  });
  if (!response.ok) throw new Error(await response.text());
  return response.json() as Promise<T>;
}

/** `project/<id>` opens the ontology; `/dataset/<id>` also opens that dataset's object page. */
type Location = { projectId: string; dataset?: string; sequence: number };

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
  const { active } = useAppContext();
  const projectId = location.projectId;
  const [knowledge, setKnowledge] = useState<Knowledge | null>(null);
  const [loading, setLoading] = useState(true);
  const [view, setView] = useState<string | null>(null);
  const [objectKey, setObjectKey] = useState<ObjectKey | null>(null);
  const [refreshes, setRefreshes] = useState(0);
  const [pageReloads, setPageReloads] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [sourceError, setSourceError] = useState('');
  /* The last verified alignment, and the last one the graph has settled; the compare card tracks its own. */
  const [aligned, setAligned] = useState<VerifiedAlignment | null>(null);
  const [graphSettled, setGraphSettled] = useState(0);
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
  const shownKey = knowledge && objectPageKey(objectKey, knowledge.objects, location.dataset);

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
    if (key) setObjectKey(key);
    if (key && source && 'knowledge' in result && alignmentVerified(result.knowledge, ends, key)) {
      setAligned(prior => ({from: keyId(source.key), into: keyId(key), identity: source.status, sequence: (prior?.sequence ?? 0) + 1}));
    }
    return failure(result);
  }

  function openObject(key: ObjectKey) {
    setObjectKey(key);
    setView('object');
  }

  function openSource(href: string) {
    void requestAppShell('open-research-source', { href })
      .catch(reason => setSourceError(reason instanceof Error ? reason.message : String(reason)));
  }

  const openEvidence = (source: PaperSource) => openSource('pero-app-location://paper-agent/main/paper/' + source.paperId
    + '/pdf/' + source.documentId + '/' + source.fileDigest + '/page/' + source.page);
  const loadObject = (key: ObjectKey) => projectRequest<ObjectPage>({ operation: 'object', projectId, key });
  const refresh = () => {
    setRefreshes(value => value + 1);
    setPageReloads(value => value + 1);
  };
  const invalidRecords = knowledge?.invalidRecords.length ?? 0;
  return <section className="ontology-app" aria-label={t('ontology')} data-window={windowFocused ? undefined : 'blurred'}>
    <Tabs className="ontology-tabs" value={view ?? (knowledge?.assertions.length ? 'graph' : 'schema')} onValueChange={setView}>
      <header className="ontology-header">
        <div className="ontology-title"><h1 title={knowledge?.project.title}>{knowledge?.project.title ?? t('ontology')}</h1></div>
        <AppBar scope={<TabsList>
          <TabsTrigger value="schema" title={knowledge ? t('version', {version: knowledge.ontology.version}) : undefined}>{t('schema')}</TabsTrigger>
          <TabsTrigger value="graph">{t('graph')}</TabsTrigger>
          <TabsTrigger value="object">{t('object')}</TabsTrigger>
        </TabsList>} actions={<>
          {invalidRecords > 0 && <Popover label={t('invalidRecordsChip', {count: invalidRecords})} triggerClassName="ontology-invalid-chip"
            contentClassName="ontology-invalid-panel" trigger={<><Icon name="alert-circle" size={14}/>{t('invalidRecordsChip', {count: invalidRecords})}</>}>
            {() => <p>{t('invalidRecords', {count: invalidRecords})}</p>}
          </Popover>}
          <IconButton label={t('refresh')} disabled={loading} onClick={refresh}><Icon name="refresh"/></IconButton>
        </>}/>
      </header>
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
        {knowledge && <SchemaWorkspace ontology={knowledge.ontology} assertions={knowledge.assertions} t={t}/>}
      </TabsContent>
      <TabsContent value="graph" className="ontology-pane">
        {knowledge && <GraphWorkspace knowledge={knowledge} reviewing={busy} review={review} openEvidence={openEvidence} openObject={openObject}
          settling={aligned && aligned.sequence > graphSettled ? aligned : undefined} onSettled={() => setGraphSettled(aligned?.sequence ?? 0)} t={t}/>}
      </TabsContent>
      <TabsContent value="object" className="ontology-pane">
        {knowledge && (shownKey
          ? <ObjectWorkspace load={loadObject} objectKey={shownKey} revision={knowledge.revision} reload={pageReloads} objects={knowledge.objects} assertions={knowledge.assertions}
            aligned={aligned} busy={busy} review={review} align={align} unlink={unlink} openObject={openObject} openEvidence={openEvidence}
            openSource={openSource} t={t} locale={locale}/>
          : <section className="ontology-pane-state"><EmptyState icon={<EmptyIllustration kind="search"/>} heading={t('noObjectOpen')}
            description={t(location.dataset ? 'datasetUnaligned' : 'chooseObject')}
            actions={<Button onClick={() => setView('graph')}><Icon name="network"/>{t('openGraph')}</Button>}/></section>)}
      </TabsContent>
    </Tabs>
  </section>;
}
