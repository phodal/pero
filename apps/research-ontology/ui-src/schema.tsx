import React, { useMemo, useState } from 'react';
import { Badge, Button, EmptyIllustration, EmptyState, Icon, ToggleGroup, ToggleGroupItem } from '@pero/app-sdk/ui';
import { GraphCanvas } from './graph-canvas';
import { keyId, type Assertion, type Ontology, type Relation, type Translate } from './ontology';
import { schemaGraph } from './relation-graph';
import { TypeGlyph } from './status';

const classTags = (types: string[], t: Translate) => <span className="ontology-class-tags">{types.map(kind =>
  <Badge key={kind}><span className="ontology-type"><TypeGlyph kind={kind}/>{t(kind)}</span></Badge>)}</span>;

type Selection = { kind: 'all' } | { kind: 'class' | 'property'; id: string };

export function SchemaWorkspace({ ontology, assertions, t }: { ontology: Ontology; assertions: Assertion[]; t: Translate }) {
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
          <TypeGlyph kind={kind}/>{t(kind)}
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
        <span className="ontology-schema-summary">{t('schemaSummary', {classes: ontology.classes.length, relations: ontology.relations.length})}</span>
        <Badge tone="info">{t('version', {version: ontology.version})}</Badge>
      </div>
      {view === 'graph' ? <GraphCanvas data={data} mode="schema" selected={edge?.id} focused={activeClass} onSelectEdge={setSelectedEdge}
        onSelectNode={id => selectScope({kind: 'class', id})} t={t}/> :
      <table className="ontology-rules" aria-label={t('relationships')}>
        <thead><tr><th scope="col">{t('domain')}</th><th scope="col">{t('property')}</th><th scope="col">{t('range')}</th></tr></thead>
        <tbody>{rules.map(rule => <tr key={rule.predicate} data-selected={activeProperty === rule || undefined}>
          <td>{classTags(rule.domain, t)}</td>
          <th scope="row"><Button variant="link" aria-pressed={activeProperty === rule}
            onClick={() => selectScope({kind: 'property', id: rule.predicate})}>{t(rule.predicate)}</Button>
            {activeProperty === rule && rule.sameType && <small className="ontology-constraint">{t('sameType')}</small>}
          </th>
          <td>{classTags(rule.range, t)}</td>
        </tr>)}</tbody>
      </table>}
    </section>
    <SchemaDetails ontology={ontology} assertions={assertions} activeClass={activeClass} rule={constraint} select={selectScope} t={t}/>
  </div>;
}

/** The selected relation type's domain, range and use in this Project, or the selected class's place in the schema. */
function SchemaDetails({ ontology, assertions, activeClass, rule, select, t }: {
  ontology: Ontology; assertions: Assertion[]; activeClass?: string; rule?: Relation; select: (next: Selection) => void; t: Translate;
}) {
  const rules = (list: Relation[]) => list.length ? <ul className="ontology-schema-rules">{list.map(item => <li key={item.predicate}>
    <Button variant="link" onClick={() => select({kind: 'property', id: item.predicate})}><Icon name="arrow-right"/>{t(item.predicate)}</Button>
  </li>)}</ul> : <span className="ontology-quiet">—</span>;
  let body: React.ReactNode;
  if (rule && !activeClass) {
    body = <>
      <span className="ontology-object-type"><Icon name="arrow-right"/>{t('property')}</span>
      <h3 className="ontology-inspector-title">{t(rule.predicate)}</h3>
      <dl className="ontology-schema-facts">
        <div><dt>{t('identifier')}</dt><dd><code>{rule.predicate}</code></dd></div>
        <div><dt>{t('domain')}</dt><dd>{classTags(rule.domain, t)}</dd></div>
        <div><dt>{t('range')}</dt><dd>{classTags(rule.range, t)}</dd></div>
        {rule.sameType && <div><dt>{t('constraint')}</dt><dd>{t('sameType')}</dd></div>}
      </dl>
      <p className="ontology-quiet">{t('usageCount', {count: assertions.filter(row => row.triple.predicate === rule.predicate).length})}</p>
    </>;
  } else if (activeClass) {
    const entities = new Set(assertions.flatMap(row => [row.subject, row.object])
      .filter(end => end.conceptType === activeClass).map(end => keyId(end.key)));
    body = <>
      <span className="ontology-object-type"><TypeGlyph kind={activeClass} size="md"/>{t('classes')}</span>
      <h3 className="ontology-inspector-title">{t(activeClass)}</h3>
      <dl className="ontology-schema-facts">
        <div><dt>{t('identifier')}</dt><dd><code>{activeClass}</code></dd></div>
        <div><dt>{t('asDomain')}</dt><dd>{rules(ontology.relations.filter(item => item.domain.includes(activeClass)))}</dd></div>
        <div><dt>{t('asRange')}</dt><dd>{rules(ontology.relations.filter(item => item.range.includes(activeClass)))}</dd></div>
      </dl>
      <p className="ontology-quiet">{t('entityCount', {count: entities.size})}</p>
    </>;
  } else body = <p className="ontology-quiet">{t('schemaHint')}</p>;
  return <aside className="ontology-inspector" aria-label={t('schemaDetails')}><div className="ontology-schema-details">{body}</div></aside>;
}
