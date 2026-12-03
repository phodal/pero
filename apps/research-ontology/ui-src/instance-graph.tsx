import React, { useMemo, useState } from 'react';
import { Button, EmptyState, Icon, IconButton, SearchField, Select } from '@pero/app-sdk/ui';
import { GraphCanvas } from './graph-canvas';
import { reviewStatus, type Decision, type Knowledge, type PaperSource, type Translate } from './ontology';
import { instanceGraph, type GraphNode, type RelationGroup } from './relation-graph';

const reviewStates = ['needs_review', 'accepted', 'rejected'];

type EvidenceActions = {
  reviewing: boolean;
  review: (id: string, decision: Decision) => Promise<void>;
  openEvidence: (source: PaperSource) => void;
  t: Translate;
};

export function GraphWorkspace({ knowledge, reviewing, review, openEvidence, t }: EvidenceActions & { knowledge: Knowledge }) {
  const [query, setQuery] = useState('');
  const [type, setType] = useState('');
  const [status, setStatus] = useState('');
  const [focusedId, setFocusedId] = useState('');
  const [selectedId, setSelectedId] = useState('');
  const data = useMemo(() => {
    const search = query.trim().toLocaleLowerCase();
    return instanceGraph(knowledge.assertions.filter(row => {
      const { subject, subjectType, predicate, object, objectType } = row.triple;
      return (!type || type === subjectType || type === objectType)
        && (!status || status === reviewStatus(row))
        && (!search || [subject, object, predicate, t(predicate), row.evidence.title].some(value => value.toLocaleLowerCase().includes(search)));
    }));
  }, [knowledge.assertions, query, status, t, type]);
  const focused = data.nodes.find(node => node.id === focusedId);
  const edges = focused ? data.edges.filter(edge => edge.source === focused.id || edge.target === focused.id) : data.edges;
  const selected = edges.find(edge => edge.id === selectedId) ?? (focused ? undefined : edges[0]);
  function focusNode(id: string) {
    setFocusedId(id);
    setSelectedId('');
  }

  function selectEdge(id: string) {
    if (focused && !edges.some(edge => edge.id === id)) setFocusedId('');
    setSelectedId(id);
  }

  return <div className="ontology-workbench">
    <aside className="ontology-sidebar" aria-label={t('relationships')}>
      <div className="ontology-filters">
        <SearchField aria-label={t('search')} placeholder={t('searchHint')} value={query} onChange={event => setQuery(event.target.value)}/>
        <div className="ontology-selectors">
          <Select value={type} onChange={setType} label={t('filterType')} triggerLabel={type ? t(type) : t('type')} options={[
            {value:'',label:t('allTypes')}, ...knowledge.ontology.classes.map(value => ({value,label:t(value)})),
          ]}/>
          <Select value={status} onChange={setStatus} label={t('filterReview')} triggerLabel={status ? t(status) : t('status')} options={[
            {value:'',label:t('allStatuses')}, ...reviewStates.map(value => ({value,label:t(value)})),
          ]}/>
        </div>
      </div>
      {focused && <div className="ontology-focus">
        <span className="ontology-dot" data-kind={focused.kind}/><strong title={focused.label}>{focused.label}</strong>
        <IconButton label={t('clearFocus')} onClick={() => focusNode('')}><Icon name="x"/></IconButton>
      </div>}
      <div className="ontology-relationship-list">
        {edges.map(edge => <Button key={edge.id} className="ontology-relationship" variant="ghost" aria-pressed={selected?.id === edge.id}
          onClick={() => selectEdge(edge.id)}>
          <span className="ontology-relation-content">
            <span className="ontology-relation-subject"><span className="ontology-dot" data-kind={edge.subject.kind}/><strong>{edge.subject.label}</strong></span>
            <span className="ontology-relation-object"><span>{t(edge.predicate)}</span> {edge.object.label}</span>
          </span>
          <span className="ontology-relation-meta">
            <ReviewMark status={edge.status} t={t}/>
            {edge.assertions.length > 1 && <span title={t('evidenceCount', {count: edge.assertions.length})}
              aria-label={t('evidenceCount', {count: edge.assertions.length})}>{edge.assertions.length}</span>}
          </span>
        </Button>)}
      </div>
    </aside>
    {data.edges.length ? <GraphCanvas data={data} selected={selected?.id} focused={focused?.id} onSelectEdge={selectEdge} onSelectNode={focusNode} t={t}/> :
      <section className="ontology-graph ontology-empty" aria-label={t('canvas')}>
        <EmptyState description={t(knowledge.assertions.length ? 'filterEmpty' : 'empty')}/>
      </section>}
    {selected ? <EvidenceInspector key={selected.id} group={selected} reviewing={reviewing} review={review} openEvidence={openEvidence} focusNode={focusNode} t={t}/> :
      focused && <NeighborInspector node={focused} edges={edges} focusNode={focusNode} t={t}/>}
  </div>;
}

function ReviewMark({ status, t }: { status: RelationGroup['status']; t: Translate }) {
  const icon = {accepted:'circle-check', rejected:'circle-x', needs_review:'clock', mixed:'circle-alert'} as const;
  return <span className="ontology-review-mark" data-status={status} role="img" aria-label={t(status)} title={t(status)}>
    <Icon name={icon[status]}/>
  </span>;
}

function NeighborInspector({ node, edges, focusNode, t }: {
  node: GraphNode; edges: RelationGroup[]; focusNode: (id: string) => void; t: Translate;
}) {
  const incoming = new Map<string, GraphNode>();
  const outgoing = new Map<string, GraphNode>();
  for (const edge of edges) {
    if (edge.source === edge.target) continue;
    if (edge.target === node.id) incoming.set(edge.source, edge.subject);
    if (edge.source === node.id) outgoing.set(edge.target, edge.object);
  }
  const group = (label: string, neighbors: Map<string, GraphNode>, icon: 'arrow-left' | 'arrow-right') =>
    neighbors.size > 0 && <section className="ontology-neighbors-group" aria-label={label}>
      <h3>{label}</h3>
      {[...neighbors.values()].map(neighbor => <Button key={neighbor.id} variant="ghost" className="ontology-neighbor"
        onClick={() => focusNode(neighbor.id)}>
        <Icon name={icon}/><span className="ontology-dot" data-kind={neighbor.kind}/><span>{neighbor.label}</span>
      </Button>)}
    </section>;
  return <aside className="ontology-inspector" aria-label={t('neighbors')}>
    <div className="ontology-neighbors">
      <strong>{node.label}</strong>
      {group(t('outgoing'), outgoing, 'arrow-right')}
      {group(t('incoming'), incoming, 'arrow-left')}
      {!incoming.size && !outgoing.size && <p>{t('selfRelations')}</p>}
    </div>
  </aside>;
}

function EvidenceInspector({ group, reviewing, review, openEvidence, focusNode, t }: EvidenceActions & {
  group: RelationGroup; focusNode: (id: string) => void;
}) {
  const [evidenceId, setEvidenceId] = useState('');
  const row = group.assertions.find(assertion => assertion.id === evidenceId) ?? group.assertions[0];
  const status = reviewStatus(row);
  const sourceLabel = ({page, startLine, endLine}: PaperSource) => t('source', {page, start:startLine, end:endLine});
  return <aside className="ontology-inspector" aria-label={t('evidence')}>
    <div className="ontology-evidence">
      <div className="ontology-edge-ends">
        <IconButton label={t('focusEntity', {name: group.subject.label})} onClick={() => focusNode(group.source)}><Icon name="arrow-left"/></IconButton>
        <span>{t(group.predicate)}</span>
        <IconButton label={t('focusEntity', {name: group.object.label})} onClick={() => focusNode(group.target)}><Icon name="arrow-right"/></IconButton>
      </div>
      {group.assertions.length > 1 && <Select className="ontology-evidence-select" label={t('chooseEvidence')} value={row.id}
        onChange={setEvidenceId} triggerLabel={t('evidenceIndex', {index: group.assertions.indexOf(row) + 1, count: group.assertions.length})}
        showHint options={group.assertions.map(item => ({
          value: item.id, label: item.evidence.title, hint: sourceLabel(item.evidence.source) + ' · ' + t(reviewStatus(item)),
        }))}/>}
      <div className="ontology-evidence-source">
        <Button variant="link" className="ontology-source" onClick={() => openEvidence(row.evidence.source)}>
          <Icon name="book-open-text"/>
          <span><strong>{row.evidence.title}</strong><small>{sourceLabel(row.evidence.source)}</small></span>
        </Button>
        {group.assertions.length > 1 && <ReviewMark status={status} t={t}/>}
      </div>
      <blockquote>{row.evidence.quote.replaceAll('\ufffe', '\u00ad')}</blockquote>
      {status === 'needs_review' && <div className="ontology-review">
        <Button variant="ghost" disabled={reviewing} onClick={() => void review(row.id, 'rejected')}>{t('reject')}</Button>
        <Button variant="primary" disabled={reviewing} onClick={() => void review(row.id, 'accepted')}>{t('accept')}</Button>
      </div>}
    </div>
  </aside>;
}
