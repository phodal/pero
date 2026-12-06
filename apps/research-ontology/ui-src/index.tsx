import React, { useEffect, useState } from 'react';
import { requestAppShell, useAppContext, useAppI18n } from '@pero/app-sdk';
import {
  AppBar, Button, EmptyState, Feedback, Icon, IconButton,
  Tabs, TabsContent, TabsList, TabsTrigger,
} from '@pero/app-sdk/ui';
import { GraphWorkspace } from './instance-graph';
import { ObjectWorkspace } from './object-page';
import {
  messages, newerKnowledge, type AlignTarget, type End, type Knowledge, type ObjectKey, type ObjectPage,
  type PaperSource, type ReviewChoice,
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
    <main className="ontology-app"><EmptyState description={t('selectProject')}/></main>;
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

  const datasetObject = location.dataset && knowledge?.objects.find(object => object.owner?.app === 'data' && object.owner.id === location.dataset);
  useEffect(() => {
    if (!location.dataset || !knowledge) return;
    setView('object');
    setObjectKey(datasetObject ? {kind: 'object', id: datasetObject.id} : null);
  }, [location.sequence, Boolean(knowledge)]);

  async function mutate(request: object): Promise<Knowledge | null> {
    setBusy(true);
    setError('');
    try {
      const result = await projectRequest<Knowledge>({ ...request, projectId });
      setKnowledge(prior => newerKnowledge(prior, result));
      setPageReloads(value => value + 1);
      return result;
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
      return null;
    } finally { setBusy(false); }
  }

  const review = async (assertionId: string, choice: ReviewChoice, reason: string) =>
    Boolean(await mutate({ operation: 'review', assertionId, choice, reason }));
  const unlink = async (assertionId: string, end: End, reason: string) =>
    Boolean(await mutate({ operation: 'unlink', assertionId, end, reason }));
  async function align(ends: { assertionId: string; end: End }[], target: AlignTarget, reason: string) {
    const before = new Set(knowledge?.objects.map(object => object.id));
    const result = await mutate({ operation: 'align', ends, target, reason });
    const id = target.kind === 'existing' ? target.objectId : result?.objects.find(object => !before.has(object.id))?.id;
    if (id) setObjectKey({kind: 'object', id});
    return Boolean(result);
  }

  function openObject(key: ObjectKey) {
    setObjectKey(key);
    setView('object');
  }

  function openSource(href: string) {
    void requestAppShell('open-research-source', { href })
      .catch(reason => setError(reason instanceof Error ? reason.message : String(reason)));
  }

  const openEvidence = (source: PaperSource) => openSource('pero-app-location://paper-agent/main/paper/' + source.paperId
    + '/pdf/' + source.documentId + '/' + source.fileDigest + '/page/' + source.page);
  const loadObject = (key: ObjectKey) => projectRequest<ObjectPage>({ operation: 'object', projectId, key });
  const refresh = () => {
    setRefreshes(value => value + 1);
    setPageReloads(value => value + 1);
  };
  return <section className="ontology-app" aria-label={t('ontology')}>
    <Tabs className="ontology-tabs" value={view ?? (knowledge?.assertions.length ? 'graph' : 'schema')} onValueChange={setView}>
      <header className="ontology-header">
        <div className="ontology-title"><h1 title={knowledge?.project.title}>{knowledge?.project.title ?? t('ontology')}</h1></div>
        <AppBar scope={<TabsList>
          <TabsTrigger value="schema" title={knowledge ? t('version', {version: knowledge.ontology.version}) : undefined}>{t('schema')}</TabsTrigger>
          <TabsTrigger value="graph">{t('graph')}</TabsTrigger>
          <TabsTrigger value="object">{t('object')}</TabsTrigger>
        </TabsList>} actions={<IconButton label={t('refresh')} disabled={loading}
          onClick={refresh}><Icon name="refresh"/></IconButton>}/>
      </header>
      {error && <Feedback kind="error" variant="block" className="ontology-error"><span>{error}</span><Button variant="ghost" onClick={refresh}>{t('retry')}</Button></Feedback>}
      {knowledge?.invalidRecords.length ? <Feedback kind="warning" variant="block" className="ontology-error">
        <span>{t('invalidRecords', {count: knowledge.invalidRecords.length})}</span>
      </Feedback> : null}
      {loading && !knowledge && <p className="ontology-loading" role="status">{t('loading')}</p>}
      <TabsContent value="schema" className="ontology-pane">
        {knowledge && <SchemaWorkspace ontology={knowledge.ontology} t={t}/>}
      </TabsContent>
      <TabsContent value="graph" className="ontology-pane">
        {knowledge && <GraphWorkspace knowledge={knowledge} reviewing={busy} review={review} openEvidence={openEvidence} openObject={openObject} t={t}/>}
      </TabsContent>
      <TabsContent value="object" className="ontology-pane">
        {knowledge && (objectKey
          ? <ObjectWorkspace load={loadObject} objectKey={objectKey} revision={knowledge.revision} reload={pageReloads} objects={knowledge.objects}
            busy={busy} review={review} align={align} unlink={unlink} openObject={openObject} openEvidence={openEvidence}
            openSource={openSource} t={t} locale={locale}/>
          : <EmptyState description={t(location.dataset && !datasetObject ? 'datasetUnaligned' : 'chooseObject')}/>)}
      </TabsContent>
    </Tabs>
  </section>;
}
