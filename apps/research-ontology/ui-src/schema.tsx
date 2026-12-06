import React, { useMemo, useState } from 'react';
import { Badge, Button, EmptyIllustration, EmptyState, Icon, ToggleGroup, ToggleGroupItem } from '@pero/app-sdk/ui';
import { GraphCanvas } from './graph-canvas';
import type { Ontology, Translate } from './ontology';
import { schemaGraph } from './relation-graph';

type Selection = { kind: 'all' } | { kind: 'class' | 'property'; id: string };

export function SchemaWorkspace({ ontology, t }: { ontology: Ontology; t: Translate }) {
  const [selection, setSelection] = useState<Selection>(() => ontology.relations[0]
    ? {kind: 'property', id: ontology.relations[0].predicate} : {kind: 'all'});
  const [view, setView] = useState('graph');
  const [selectedEdge, setSelectedEdge] = useState<string>();
  const activeClass = selection.kind === 'class' ? selection.id : undefined;
  const activeProperty = selection.kind === 'property' ? ontology.relations.find(rule => rule.predicate === selection.id) : undefined;
  const rules = ontology.relations.filter(rule => !activeClass || rule.domain.includes(activeClass) || rule.range.includes(activeClass));
  const data = useMemo(() => schemaGraph(ontology, t, activeClass, activeProperty?.predicate), [ontology, t, activeClass, activeProperty]);
  const edge = data.edges.find(item => item.id === selectedEdge);
  const constraint = edge ? ontology.relations.find(rule => rule.predicate === edge.predicate) : activeProperty;
  function selectScope(next: Selection) {
    setSelectedEdge(undefined);
    setSelection(next);
  }
  const classTags = (types: string[]) => <div className="ontology-class-tags">{types.map(kind =>
    <Badge key={kind}><span className="ontology-type"><span className="ontology-dot" data-kind={kind}/>{t(kind)}</span></Badge>)}</div>;
  if (!ontology.classes.length) return <section className="ontology-pane-state" aria-label={t('schema')}>
    <EmptyState icon={<EmptyIllustration kind="brief"/>} heading={t('schema')} description={t('schemaEmpty')}/>
  </section>;
  return <div className="ontology-workbench ontology-schema">
    <aside className="ontology-sidebar" aria-label={t('classes')}>
      <nav aria-label={t('classes')} className="ontology-nav">
        <h3>{t('classes')}</h3>
        <Button className="ontology-nav-row" variant="ghost" aria-pressed={selection.kind === 'all'} onClick={() => selectScope({kind: 'all'})}>
          <Icon name="layout-list"/>{t('allClasses')}
        </Button>
        {ontology.classes.map(kind => <Button key={kind} className="ontology-nav-row" variant="ghost" aria-pressed={activeClass === kind} title={kind}
          onClick={() => selectScope({kind: 'class', id: kind})}>
          <span className="ontology-dot" data-kind={kind}/>{t(kind)}
        </Button>)}
        <h3>{t('propertyTypes')}</h3>
        {ontology.relations.map(rule => <Button key={rule.predicate} className="ontology-nav-row" variant="ghost"
          aria-pressed={activeProperty?.predicate === rule.predicate} title={rule.predicate} onClick={() => selectScope({kind: 'property', id: rule.predicate})}>
          <Icon name="arrow-right"/>{t(rule.predicate)}
        </Button>)}
      </nav>
    </aside>
    <section className="ontology-schema-body" aria-label={activeClass ? t(activeClass) : t('schema')}>
      <div className="ontology-schema-toolbar">
        <ToggleGroup type="single" value={view} aria-label={t('schemaView')} onValueChange={value => { if (value) setView(value); }}>
          <ToggleGroupItem value="graph"><Icon name="network"/>{t('schemaGraph')}</ToggleGroupItem>
          <ToggleGroupItem value="table"><Icon name="layout-list"/>{t('table')}</ToggleGroupItem>
        </ToggleGroup>
        {view === 'graph' && constraint?.sameType && <small className="ontology-constraint">{t('sameType')}</small>}
      </div>
      {view === 'graph' ? <GraphCanvas data={data} mode="schema" selected={edge?.id} focused={activeClass} onSelectEdge={setSelectedEdge}
        onSelectNode={id => selectScope({kind: 'class', id})} t={t}/> :
      <table className="ontology-rules" aria-label={t('relationships')}>
        <thead><tr><th scope="col">{t('domain')}</th><th scope="col">{t('property')}</th><th scope="col">{t('range')}</th></tr></thead>
        <tbody>{rules.map(rule => <tr key={rule.predicate} data-selected={activeProperty === rule || undefined}>
          <td>{classTags(rule.domain)}</td>
          <th scope="row"><Button variant="link" aria-pressed={activeProperty === rule}
            onClick={() => selectScope({kind: 'property', id: rule.predicate})}>{t(rule.predicate)}</Button>
            {activeProperty === rule && rule.sameType && <small className="ontology-constraint">{t('sameType')}</small>}
          </th>
          <td>{classTags(rule.range)}</td>
        </tr>)}</tbody>
      </table>}
    </section>
  </div>;
}
