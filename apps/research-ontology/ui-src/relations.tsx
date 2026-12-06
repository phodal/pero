import React from 'react';
import { Button } from '@pero/app-sdk/ui';
import { keyId, type ObjectKey, type ObjectPage, type PredicateGroup, type Translate } from './ontology';
import { EntityTag, IdentityBadge, ReviewCounts, TypeGlyph } from './status';

type Direction = 'incoming' | 'outgoing';

/**
 * The object's relations as one diagram: incoming claims flow into its tag from the left, outgoing
 * claims leave it on the right. Each row reads as a sentence and opens the neighbor's own page.
 */
export function Relations({ page, openObject, t }: { page: ObjectPage; openObject: (key: ObjectKey) => void; t: Translate }) {
  const side = (direction: Direction, groups: PredicateGroup[]) => {
    const headingId = 'ontology-relations-' + direction;
    const rows = groups.flatMap(group => group.neighbors.map(item => ({predicate: group.predicate, item})));
    return <section className="ontology-ego-side" data-direction={direction} aria-labelledby={headingId}>
      <h4 id={headingId} className="ontology-subheading">{t(direction)}<span className="ontology-subheading-count">{rows.length}</span></h4>
      {!rows.length ? <p className="ontology-quiet ontology-ego-empty">{t(direction + 'Empty')}</p> :
      <ul aria-labelledby={headingId}>
        {rows.map(({predicate, item}) => <li key={predicate + keyId(item.endpoint.key)}>
          <Button variant="ghost" className="ontology-ego-row" onClick={() => openObject(item.endpoint.key)}>
            {direction === 'outgoing' && <span className="ontology-ego-predicate">{t(predicate)}</span>}
            <span className="ontology-ego-name"><TypeGlyph kind={item.endpoint.conceptType}/><span>{item.endpoint.label}</span></span>
            {direction === 'incoming' && <span className="ontology-ego-predicate">{t(predicate)}</span>}
            {item.endpoint.status !== 'verified' && <IdentityBadge status={item.endpoint.status} t={t}/>}
            <ReviewCounts summary={item.review} t={t}/>
          </Button>
        </li>)}
      </ul>}
    </section>;
  };
  return <div className="ontology-ego" data-incoming={page.incoming.length > 0 || undefined} data-outgoing={page.outgoing.length > 0 || undefined}>
    {side('incoming', page.incoming)}
    <div className="ontology-ego-center" aria-hidden="true">
      <EntityTag kind={page.conceptType} identity={page.identity} label={page.label} size="lg"/>
    </div>
    {side('outgoing', page.outgoing)}
  </div>;
}
