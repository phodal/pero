import React, { useMemo, useState } from 'react';
import { Button, EmptyIllustration, EmptyState, Icon, IconButton, SearchField, Select } from '@pero/app-sdk/ui';
import { GraphCanvas, type MeasureTag } from './graph-canvas';
import { keyId, reviewStatus, type Knowledge, type ObjectKey, type PaperSource, type Translate, type VerifiedAlignment } from './ontology';
import { instanceGraph, type EntityNode, type RelationGroup } from './relation-graph';
import { ReviewActions, type Review } from './review';
import { onStage, type Shape } from './shared-motion';
import { IdentityBadge, ReviewMark, ReviewStatusText, TypeGlyph } from './status';

const reviewStates = ['needs_review', 'accepted', 'rejected'];

type EvidenceActions = {
  reviewing: boolean;
  review: Review;
  openEvidence: (source: PaperSource) => void;
  t: Translate;
};

/** A tag opened from the graph, with where it is drawn, so the page title can grow out of it. */
export type OpenedTag = { shape: Shape; label: string };

/** The focused tag lives with the workspace's owner: the Graph tab unmounts while an object page is open, and Back returns to it. */
export function GraphWorkspace({ knowledge, reviewing, review, openEvidence, openObject, settling, onSettled, focusedId, setFocusedId, measureRef, takeFocus, t }: EvidenceActions & {
  knowledge: Knowledge; openObject: (key: ObjectKey, from?: OpenedTag) => void; settling?: VerifiedAlignment; onSettled: () => void;
  focusedId: string; setFocusedId: (id: string) => void; measureRef: React.MutableRefObject<MeasureTag | null>; takeFocus: () => boolean;
}) {
  const [query, setQuery] = useState('');
  const [type, setType] = useState('');
  const [status, setStatus] = useState('');
  const [selectedId, setSelectedId] = useState('');
  const data = useMemo(() => {
    const search = query.trim().toLocaleLowerCase();
    return instanceGraph(knowledge.assertions.filter(row => {
      const { subject, subjectType, predicate, object, objectType } = row.triple;
      return (!type || type === subjectType || type === objectType)
        && (!status || status === reviewStatus(row))
        && (!search || [subject, object, row.subject.label, row.object.label, predicate, t(predicate), row.evidence.title]
          .some(value => value.toLocaleLowerCase().includes(search)));
    }));
  }, [knowledge.assertions, query, status, t, type]);
  const focused = data.nodes.find(node => node.id === focusedId);
  const edges = focused ? data.edges.filter(edge => edge.source === focused.id || edge.target === focused.id) : data.edges;
  const selected = edges.find(edge => edge.id === selectedId) ?? (focused ? undefined : edges[0]);
  /* Opening from the graph starts the page title from the tag when the tag is in view. */
  function open(key: ObjectKey) {
    const id = keyId(key), node = data.nodes.find(item => item.id === id), place = measureRef.current?.(id);
    openObject(key, node && place && onStage(place.shape, place.stage) ? {shape: place.shape, label: node.label} : undefined);
  }
  function focusNode(id: string) {
    setFocusedId(id);
    setSelectedId('');
  }

  const filtered = Boolean(query.trim() || type || status);
  function clearFilters() {
    setQuery('');
    setType('');
    setStatus('');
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
        <TypeGlyph kind={focused.kind}/><strong title={focused.label}>{focused.label}</strong>
        <IconButton label={t('clearFocus')} onClick={() => focusNode('')}><Icon name="x"/></IconButton>
      </div>}
      <h3 className="ontology-list-title">{t('relationships')}<span className="ontology-subheading-count">{edges.length}</span></h3>
      <div className="ontology-relationship-list">
        {edges.map(edge => <Button key={edge.id} className="ontology-relationship" variant="ghost" aria-pressed={selected?.id === edge.id}
          onClick={() => selectEdge(edge.id)}>
          <span className="ontology-relation-content">
            <span className="ontology-relation-subject"><TypeGlyph kind={edge.subject.kind}/><strong>{edge.subject.label}</strong></span>
            <span className="ontology-relation-object"><span>{t(edge.predicate)}</span> {edge.object.label}</span>
          </span>
          <span className="ontology-relation-meta">
            <ReviewMark status={edge.status} t={t}/>
            {edge.assertions.length > 1 && <span title={t('evidenceCount', {count: edge.assertions.length})}
              aria-label={t('evidenceCount', {count: edge.assertions.length})}>{edge.assertions.length}</span>}
          </span>
        </Button>)}
        {!edges.length && knowledge.assertions.length > 0 && <p className="ontology-quiet ontology-list-empty">{t('filterEmpty')}</p>}
      </div>
    </aside>
    {data.edges.length ? <GraphCanvas data={data} selected={selected?.id} focused={focused?.id} onSelectEdge={selectEdge} onSelectNode={focusNode}
      settling={settling} onSettled={onSettled} measureRef={measureRef} takeFocus={takeFocus}
      onOpenNode={id => { const node = data.nodes.find(item => item.id === id); if (node) open(node.key); }} t={t}/> :
      <section className="ontology-graph ontology-empty" aria-label={t('canvas')}>
        {knowledge.assertions.length ? <EmptyState icon={<EmptyIllustration kind="search"/>} heading={t('filterEmpty')} description={t('filterEmptyHint')}
          actions={filtered && <Button onClick={clearFilters}><Icon name="x"/>{t('clearFilters')}</Button>}/>
          : <EmptyState icon={<EmptyIllustration kind="connections"/>} heading={t('emptyHeading')} description={t('empty')}/>}
      </section>}
    {selected ? <EvidenceInspector key={selected.id} group={selected} reviewing={reviewing} review={review} openEvidence={openEvidence} focusNode={focusNode}
      openObject={open} t={t}/> :
      focused && <NeighborInspector node={focused} edges={edges} focusNode={focusNode} openObject={open} t={t}/>}
  </div>;
}

function NeighborInspector({ node, edges, focusNode, openObject, t }: {
  node: EntityNode; edges: RelationGroup[]; focusNode: (id: string) => void; openObject: (key: ObjectKey) => void; t: Translate;
}) {
  const incoming = new Map<string, EntityNode>();
  const outgoing = new Map<string, EntityNode>();
  for (const edge of edges) {
    if (edge.source === edge.target) continue;
    if (edge.target === node.id) incoming.set(edge.source, edge.subject);
    if (edge.source === node.id) outgoing.set(edge.target, edge.object);
  }
  const group = (label: string, neighbors: Map<string, EntityNode>, icon: 'arrow-left' | 'arrow-right') =>
    neighbors.size > 0 && <section className="ontology-neighbors-group" aria-label={label}>
      <h3>{label}</h3>
      {[...neighbors.values()].map(neighbor => <Button key={neighbor.id} variant="ghost" className="ontology-neighbor"
        onClick={() => focusNode(neighbor.id)}>
        <Icon name={icon}/><TypeGlyph kind={neighbor.kind}/><span>{neighbor.label}</span>
        {neighbor.identity !== 'verified' && <IdentityBadge status={neighbor.identity} t={t}/>}
      </Button>)}
    </section>;
  return <aside className="ontology-inspector" aria-label={t('neighbors')}>
    <div className="ontology-neighbors">
      <span className="ontology-object-type"><TypeGlyph kind={node.kind} size="md"/>{t(node.kind)}</span>
      <h3 className="ontology-inspector-title">{node.label}</h3>
      <span className="ontology-badges"><IdentityBadge status={node.identity} t={t}/></span>
      <Button variant="secondary" onClick={() => openObject(node.key)}><Icon name="panel-right-open"/>{t('openObject')}</Button>
      {group(t('outgoing'), outgoing, 'arrow-right')}
      {group(t('incoming'), incoming, 'arrow-left')}
      {!incoming.size && !outgoing.size && <p>{t('selfRelations')}</p>}
    </div>
  </aside>;
}

function EvidenceInspector({ group, reviewing, review, openEvidence, focusNode, openObject, t }: EvidenceActions & {
  group: RelationGroup; focusNode: (id: string) => void; openObject: (key: ObjectKey) => void;
}) {
  const [evidenceId, setEvidenceId] = useState('');
  const row = group.assertions.find(assertion => assertion.id === evidenceId) ?? group.assertions[0];
  const status = reviewStatus(row);
  const sourceLabel = ({page, startLine, endLine}: PaperSource) => t('source', {page, start:startLine, end:endLine});
  const end = (role: 'subject' | 'objectEnd', node: EntityNode, id: string) => <div className="ontology-claim-end" role="group" aria-label={t(role)}>
    <TypeGlyph kind={node.kind} size="md"/>
    <span className="ontology-edge-end-name"><strong>{node.label}</strong>
      <span className="ontology-edge-end-meta">{t(node.kind)}{node.identity !== 'verified' && <IdentityBadge status={node.identity} t={t}/>}</span></span>
    <IconButton label={t('focusEntity', {name: node.label})} onClick={() => focusNode(id)}><Icon name="target"/></IconButton>
    <IconButton label={t('openObjectOf', {name: node.label})} onClick={() => openObject(node.key)}><Icon name="panel-right-open"/></IconButton>
  </div>;
  return <aside className="ontology-inspector" aria-label={t('evidence')}>
    <div className="ontology-evidence">
      <div className="ontology-claim" aria-label={t('relationEnds')} role="group">
        {end('subject', group.subject, group.source)}
        <div className="ontology-edge-head">
          <h3 className="ontology-inspector-title">{t(group.predicate)}</h3>
          <ReviewStatusText status={group.status} t={t}/>
        </div>
        {end('objectEnd', group.object, group.target)}
      </div>
      {group.assertions.length > 1 && <Select className="ontology-evidence-select" label={t('chooseEvidence')} value={row.id}
        onChange={setEvidenceId} triggerLabel={t('evidenceIndex', {index: group.assertions.indexOf(row) + 1, count: group.assertions.length})}
        showHint options={group.assertions.map(item => ({
          value: item.id, label: item.evidence.title, hint: t('evidenceHint', {status: t(reviewStatus(item)), source: sourceLabel(item.evidence.source)}),
        }))}/>}
      <div className="ontology-evidence-source">
        <Button variant="link" className="ontology-source" onClick={() => openEvidence(row.evidence.source)}>
          <Icon name="book-open-text"/>
          <span><strong>{row.evidence.title}</strong><small>{sourceLabel(row.evidence.source)}</small></span>
        </Button>
        {group.assertions.length > 1 && <ReviewMark status={status} t={t}/>}
      </div>
      <blockquote>{row.evidence.quote.replaceAll('\ufffe', '\u00ad')}</blockquote>
      <ReviewActions key={row.id} assertionId={row.id} status={status} busy={reviewing} review={review} t={t}/>
    </div>
  </aside>;
}
