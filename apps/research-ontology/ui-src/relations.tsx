import React from 'react';
import { Button, Icon } from '@pero/app-sdk/ui';
import { keyId, type ObjectKey, type PredicateGroup, type Translate } from './ontology';
import { IdentityBadge, ReviewCounts, TypeGlyph } from './status';

/** One direction of an object's relations, grouped by predicate; each neighbor opens its own page. */
export function Relations({ direction, groups, openObject, t }: {
  direction: 'outgoing' | 'incoming'; groups: PredicateGroup[]; openObject: (key: ObjectKey) => void; t: Translate;
}) {
  const headingId = 'ontology-relations-' + direction;
  const total = groups.reduce((sum, group) => sum + group.neighbors.length, 0);
  return <section className="ontology-relations" aria-labelledby={headingId}>
    <h4 id={headingId} className="ontology-subheading">
      <Icon name={direction === 'outgoing' ? 'arrow-right' : 'arrow-left'} size={14}/>{t(direction)}
      <span className="ontology-subheading-count">{total}</span>
    </h4>
    {!groups.length ? <p className="ontology-quiet">{t(direction + 'Empty')}</p> : groups.map(group =>
      <div key={group.predicate} className="ontology-list-surface ontology-predicate">
        <div className="ontology-predicate-head">{t(group.predicate)}<span>{group.neighbors.length}</span></div>
        <ul aria-label={t(direction) + ' · ' + t(group.predicate)}>
          {group.neighbors.map(item => <li key={keyId(item.endpoint.key)}>
            <Button variant="ghost" className="ontology-neighbor-row" onClick={() => openObject(item.endpoint.key)}>
              <TypeGlyph kind={item.endpoint.conceptType}/>
              <span className="ontology-neighbor-name">{item.endpoint.label}</span>
              {item.endpoint.status !== 'verified' && <IdentityBadge status={item.endpoint.status} t={t}/>}
              <span className="ontology-neighbor-meta">
                <ReviewCounts summary={item.review} t={t}/>
                <span className="ontology-evidence-count">{t('evidenceCount', {count: item.evidenceCount})}</span>
              </span>
            </Button>
          </li>)}
        </ul>
      </div>)}
  </section>;
}
