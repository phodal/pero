import React, { useMemo, useState } from 'react';
import { Button, EmptyIllustration, EmptyState, Icon, ToggleGroup, ToggleGroupItem } from '@pero/app-sdk/ui';
import { GraphCanvas } from './graph-canvas';
import { keyId, type Assertion, type ObjectKey, type Ontology, type OntologyObject, type Relation, type Translate } from './ontology';
import { schemaGraph } from './relation-graph';
import { TypeGlyph } from './status';

const classTags = (types: string[], t: Translate) => <span className="ontology-class-tags">{types.map(kind =>
  <span key={kind} className="ontology-type"><TypeGlyph kind={kind}/>{t(kind)}</span>)}</span>;

type Selection = { kind: 'all' } | { kind: 'class' | 'property'; id: string };

export function SchemaWorkspace({ ontology, assertions, objects, openObject, t }: { ontology: Ontology; assertions: Assertion[]; objects: OntologyObject[]; openObject: (key: ObjectKey) => void; t: Translate }) {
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
        <span className="ontology-schema-summary">
          {t('schemaSummary', {version: ontology.version, classes: ontology.classes.length, relations: ontology.relations.length})}
        </span>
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
    <SchemaDetails ontology={ontology} assertions={assertions} objects={objects} openObject={openObject} activeClass={activeClass} rule={constraint} select={selectScope} t={t}/>
  </div>;
}

/** The selected relation type's domain, range and use in this Project, or the selected class's place in the schema. */
function SchemaDetails({ ontology, assertions, objects, openObject, activeClass, rule, select, t }: {
  ontology: Ontology; assertions: Assertion[]; objects: OntologyObject[]; openObject: (key: ObjectKey) => void; activeClass?: string; rule?: Relation; select: (next: Selection) => void; t: Translate;
}) {
  const rules = (list: Relation[]) => list.length ? <ul className="ontology-schema-rules">{list.map(item => <li key={item.predicate}>
    <Button variant="link" onClick={() => select({kind: 'property', id: item.predicate})}>{t(item.predicate)}</Button>
  </li>)}</ul> : <span className="ontology-quiet">—</span>;
  let body: React.ReactNode;
  if (rule && !activeClass) {
    body = <>
      <h3 className="ontology-inspector-title">{t(rule.predicate)}</h3>
      <p className="ontology-quiet">{t('usageCount', {count: assertions.filter(row => row.triple.predicate === rule.predicate).length})}</p>
      <dl className="ontology-schema-facts">
        <div><dt>{t('domain')}</dt><dd>{classTags(rule.domain, t)}</dd></div>
        <div><dt>{t('range')}</dt><dd>{classTags(rule.range, t)}</dd></div>
        {rule.sameType && <div><dt>{t('constraint')}</dt><dd>{t('sameType')}</dd></div>}
        <div><dt>{t('identifier')}</dt><dd><code>{rule.predicate}</code></dd></div>
      </dl>
    </>;
  } else if (activeClass) {
    const instances = new Map<string, { key: ObjectKey; label: string }>();
    for (const { subject, object } of assertions) {
      for (const endpoint of [subject, object]) {
        if (endpoint.conceptType === activeClass) instances.set(keyId(endpoint.key), {key: endpoint.key, label: endpoint.label});
      }
    }
    for (const object of objects) {
      if (object.conceptType !== activeClass) continue;
      const key = {kind: 'object', id: object.id} as const;
      instances.set(keyId(key), {key, label: object.label});
    }
    const sorted = [...instances.entries()].sort(([aId, a], [bId, b]) => a.label.localeCompare(b.label) || aId.localeCompare(bId));
    body = <>
      <h3 className="ontology-inspector-title"><TypeGlyph kind={activeClass} size="md"/>{t(activeClass)}</h3>
      <p className="ontology-quiet">{t('entityCount', {count: instances.size})}</p>
      <dl className="ontology-schema-facts">
        <div><dt>{t('asDomain')}</dt><dd>{rules(ontology.relations.filter(item => item.domain.includes(activeClass)))}</dd></div>
        <div><dt>{t('asRange')}</dt><dd>{rules(ontology.relations.filter(item => item.range.includes(activeClass)))}</dd></div>
        <div><dt>{t('identifier')}</dt><dd><code>{activeClass}</code></dd></div>
      </dl>
      <section className="ontology-class-instances" aria-label={t('classInstances')}>
        <h4>{t('classInstances')}</h4>
        {sorted.length ? <ul className="ontology-schema-rules">{sorted.map(([id, {key, label}]) => <li key={id}>
          <Button variant="link" onClick={() => openObject(key)}>{label}</Button>
          <small className="ontology-quiet">{t(key.kind === 'object' ? 'stableInstance' : 'candidateInstance')}
            {key.kind === 'object' && <> · <code>{key.id}</code></>}
          </small>
        </li>)}</ul> : <p className="ontology-quiet">{t('noClassInstances')}</p>}
      </section>
    </>;
  } else body = <p className="ontology-quiet">{t('schemaHint')}</p>;
  return <aside className="ontology-inspector" aria-label={t('schemaDetails')}><div className="ontology-schema-details">{body}</div></aside>;
}
