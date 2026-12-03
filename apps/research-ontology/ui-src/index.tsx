import React, { useEffect, useState } from 'react';
import { requestAppShell, useAppContext, useAppI18n } from '@pero/app-sdk';
import {
  AppBar, Button, EmptyState, Feedback, Icon, IconButton,
  Tabs, TabsContent, TabsList, TabsTrigger,
} from '@pero/app-sdk/ui';
import { GraphWorkspace } from './instance-graph';
import { messages, retainDecisions, type Assertion, type Decision, type Knowledge, type PaperSource } from './ontology';
import { SchemaWorkspace } from './schema';
import './styles.css';

async function projectRequest<T>(request: object): Promise<T> {
  const response = await fetch('/host/project-ontology', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(request),
  });
  if (!response.ok) throw new Error(await response.text());
  return response.json() as Promise<T>;
}

export default function ProjectOntology() {
  const { t } = useAppI18n(messages);
  const [projectId, setProjectId] = useState('');
  useEffect(() => {
    const receive = (event: MessageEvent) => {
      if (event.source !== window.parent || event.data?.type !== 'pero:app:location') return;
      if (typeof event.data.location !== 'string') return;
      const match = /^project\/([a-zA-Z0-9_-]{1,128})$/.exec(event.data.location);
      if (match) setProjectId(match[1]);
    };
    window.addEventListener('message', receive);
    return () => window.removeEventListener('message', receive);
  }, []);
  return projectId ? <OntologyWorkspace key={projectId} projectId={projectId}/> :
    <main className="ontology-app"><EmptyState description={t('selectProject')}/></main>;
}

function OntologyWorkspace({ projectId }: { projectId: string }) {
  const { t } = useAppI18n(messages);
  const { active } = useAppContext();
  const [knowledge, setKnowledge] = useState<Knowledge | null>(null);
  const [loading, setLoading] = useState(true);
  const [view, setView] = useState<string | null>(null);
  const [revision, setRevision] = useState(0);
  const [reviewing, setReviewing] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    if (!active) return;
    let current = true;
    setLoading(true);
    setError('');
    void projectRequest<Knowledge>({ operation: 'view', projectId })
      .then(result => { if (current) setKnowledge(previous => retainDecisions(previous, result)); })
      .catch(reason => { if (current) setError(reason instanceof Error ? reason.message : String(reason)); })
      .finally(() => { if (current) setLoading(false); });
    return () => { current = false; };
  }, [active, projectId, revision]);

  async function review(assertionId: string, decision: Decision) {
    setReviewing(true);
    setError('');
    try {
      const result = await projectRequest<Assertion>({ operation: 'review', projectId, assertionId, decision });
      setKnowledge(prior => prior ? { ...prior, assertions: prior.assertions.map(row => row.id === result.id ? result : row) } : prior);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally { setReviewing(false); }
  }

  function openEvidence(source: PaperSource) {
    const location = 'pero-app-location://paper-agent/main/paper/' + source.paperId + '/pdf/' + source.documentId
      + '/' + source.fileDigest + '/page/' + source.page;
    void requestAppShell('open-research-source', { href: location })
      .catch(reason => setError(reason instanceof Error ? reason.message : String(reason)));
  }

  const refresh = () => setRevision(value => value + 1);
  return <section className="ontology-app" aria-label={t('ontology')}>
    <Tabs className="ontology-tabs" value={view ?? (knowledge?.assertions.length ? 'graph' : 'schema')} onValueChange={setView}>
      <header className="ontology-header">
        <div className="ontology-title"><h1 title={knowledge?.project.title}>{knowledge?.project.title ?? t('ontology')}</h1></div>
        <AppBar scope={<TabsList>
          <TabsTrigger value="schema" title={knowledge ? t('version', {version: knowledge.ontology.version}) : undefined}>{t('schema')}</TabsTrigger>
          <TabsTrigger value="graph">{t('graph')}</TabsTrigger>
        </TabsList>} actions={<IconButton label={t('refresh')} disabled={loading}
          onClick={refresh}><Icon name="refresh"/></IconButton>}/>
      </header>
      {error && <Feedback kind="error" variant="block" className="ontology-error"><span>{error}</span><Button variant="ghost" onClick={refresh}>{t('retry')}</Button></Feedback>}
      {loading && !knowledge && <p className="ontology-loading" role="status">{t('loading')}</p>}
      <TabsContent value="schema" className="ontology-pane">
        {knowledge && <SchemaWorkspace ontology={knowledge.ontology} t={t}/>}
      </TabsContent>
      <TabsContent value="graph" className="ontology-pane">
        {knowledge && <GraphWorkspace knowledge={knowledge} reviewing={reviewing} review={review} openEvidence={openEvidence} t={t}/>}
      </TabsContent>
    </Tabs>
  </section>;
}
