import React, { useEffect, useMemo, useState } from 'react';
import { requestAppShell, useAppContext, useAppI18n } from '@pero/app-sdk';
import {
  AppBar, Button, EmptyState, Feedback, Icon, IconButton, SearchField, Select,
  Tabs, TabsContent, TabsList, TabsTrigger,
} from '@pero/app-sdk/ui';
import { GraphCanvas } from './graph-canvas';
import { messages, reviewStatus, type Assertion, type Decision, type Knowledge, type PaperSource, type Translate } from './ontology';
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
      .then(result => { if (current) setKnowledge(result); })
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

function GraphWorkspace({ knowledge, reviewing, review, openEvidence, t }: {
  knowledge: Knowledge; reviewing: boolean; review: (id: string, decision: Decision) => Promise<void>;
  openEvidence: (source: PaperSource) => void; t: Translate;
}) {
  const [query, setQuery] = useState('');
  const [type, setType] = useState('');
  const [status, setStatus] = useState('');
  const [selection, setSelection] = useState('');
  const rows = useMemo(() => {
    const search = query.trim().toLocaleLowerCase();
    return knowledge.assertions.filter(row => {
      const { subject, subjectType, predicate, object, objectType } = row.triple;
      return (!type || type === subjectType || type === objectType)
        && (!status || status === reviewStatus(row))
        && (!search || [subject, object, predicate, t(predicate), row.evidence.title].some(value => value.toLocaleLowerCase().includes(search)));
    });
  }, [knowledge.assertions, query, status, t, type]);
  const selected = rows.find(row => row.id === selection) ?? rows[0];
  return <div className="ontology-workbench">
    <aside className="ontology-sidebar" aria-label={t('relationships')}>
      <div className="ontology-filters">
        <SearchField aria-label={t('search')} placeholder={t('searchHint')} value={query} onChange={event => setQuery(event.target.value)}/>
        <div className="ontology-selectors">
          <Select value={type} onChange={setType} label={t('filterType')} triggerLabel={type ? t(type) : t('type')} options={[
            {value:'',label:t('allTypes')}, ...knowledge.ontology.classes.map(value => ({value,label:t(value)})),
          ]}/>
          <Select value={status} onChange={setStatus} label={t('filterReview')} triggerLabel={status ? t(status) : t('status')} options={[
            {value:'',label:t('allStatuses')}, ...['needs_review','accepted','rejected'].map(value => ({value,label:t(value)})),
          ]}/>
        </div>
      </div>
      <div className="ontology-relationship-list">
        {rows.map(row => {
          const status = reviewStatus(row);
          return <Button key={row.id} className="ontology-relationship" variant="ghost" aria-pressed={selected?.id === row.id}
            onClick={() => setSelection(row.id)}>
            <span className="ontology-relation-content">
              <span className="ontology-relation-subject"><span className="ontology-dot" data-kind={row.triple.subjectType}/><strong>{row.triple.subject}</strong></span>
              <span className="ontology-relation-object"><span>{t(row.triple.predicate)}</span> {row.triple.object}</span>
            </span>
            <span className="ontology-review-mark" data-status={status} role="img" aria-label={t(status)} title={t(status)}>
              <Icon name={status === 'accepted' ? 'circle-check' : status === 'rejected' ? 'circle-x' : 'clock'}/>
            </span>
          </Button>;
        })}
      </div>
    </aside>
    {rows.length ? <GraphCanvas rows={rows} selected={selected?.id} onSelect={setSelection} t={t}/> :
      <section className="ontology-graph ontology-empty" aria-label={t('canvas')}>
        <EmptyState description={t(knowledge.assertions.length ? 'filterEmpty' : 'empty')}/>
      </section>}
    {selected && <EvidenceInspector row={selected} reviewing={reviewing} review={review} openEvidence={openEvidence} t={t}/>}
  </div>;
}

function EvidenceInspector({ row, reviewing, review, openEvidence, t }: {
  row: Assertion; reviewing: boolean; review: (id: string, decision: Decision) => Promise<void>;
  openEvidence: (source: PaperSource) => void; t: Translate;
}) {
  const { evidence } = row;
  const status = reviewStatus(row);
  const { page, startLine, endLine } = evidence.source;
  return <aside className="ontology-inspector" aria-label={t('evidence')}>
    <div className="ontology-evidence">
      <Button variant="link" className="ontology-source" onClick={() => openEvidence(evidence.source)}>
        <Icon name="book-open-text"/>
        <span><strong>{evidence.title}</strong><small>{t('source', {page, start:startLine, end:endLine})}</small></span>
      </Button>
      <blockquote>{evidence.quote.replaceAll('\ufffe', '\u00ad')}</blockquote>
      {status === 'needs_review' && <div className="ontology-review">
        <Button variant="ghost" disabled={reviewing} onClick={() => void review(row.id, 'rejected')}>{t('reject')}</Button>
        <Button variant="primary" disabled={reviewing} onClick={() => void review(row.id, 'accepted')}>{t('accept')}</Button>
      </div>}
    </div>
  </aside>;
}
