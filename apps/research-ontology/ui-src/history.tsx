import React from 'react';
import { Badge, Feedback, Icon } from '@pero/app-sdk/ui';
import {
  assertionText, endName, historyKind, invalidReason, relativeTime, type Assertion, type HistoryEntry, type HistoryKind, type ObjectPage, type Translate,
} from './ontology';

/** Why the Host did not apply a record, in the reader's language; the Host's own wording stays in the tooltip, or beside an unknown reason. */
function InvalidReason({ error, t }: { error: string; t: Translate }) {
  const key = invalidReason(error);
  return <Feedback kind="warning" title={error}>
    {t(key)}{key === 'invalidUnknown' && <small className="ontology-event-detail">{error}</small>}
  </Feedback>;
}

const marks: Record<HistoryKind | 'legacy', string> = {
  accept: 'circle-check', reject: 'circle-x', revert: 'rotate-ccw', create: 'plus', merge: 'git-branch', unlink: 'x', invalid: 'alert-circle', legacy: 'clock',
};

/**
 * The page's review log, newest first. Decisions made before records were kept have no actor,
 * time or reason, so they close the list as the oldest entries.
 */
export function History({ page, assertions, now, t, locale }: {
  page: ObjectPage; assertions: Assertion[]; now: number; t: Translate; locale: string;
}) {
  const absolute = new Intl.DateTimeFormat(locale, {dateStyle: 'medium', timeStyle: 'short'});
  const subject = (assertionId: string) => {
    const row = page.references.find(item => item.id === assertionId) ?? assertions.find(item => item.id === assertionId);
    return row ? assertionText(row, t) : t('otherAssertion', {id: assertionId.slice(0, 8)});
  };
  const label = ({ action }: HistoryEntry) => {
    const onName = page.object ? '' : 'Name';
    if (action.kind === 'link') return t((action.created ? 'eventCreate' : 'eventMerge') + onName, {end: endName(action.end, t)});
    if (action.kind === 'unlink') return t('eventUnlink', {end: endName(action.end, t)});
    return t('event' + action.kind[0].toUpperCase() + action.kind.slice(1));
  };
  const legacy = page.references.filter(row => row.legacyDecision);
  if (!page.history.length && !legacy.length) return <p className="ontology-quiet ontology-section-empty">{t('historyEmpty')}</p>;
  return <ol className="ontology-timeline" aria-label={t('historyList')}>
    {page.history.map((entry, index) => ({entry, index})).reverse().map(({entry, index}) => {
      const kind = historyKind(entry);
      return <li key={index} className="ontology-event" data-kind={kind}>
        <span className="ontology-event-mark" aria-hidden="true"><Icon name={marks[kind]} size={14}/></span>
        <div className="ontology-event-body">
          <div className="ontology-event-title">
            <strong>{label(entry)}</strong>
            {entry.invalid && <Badge tone="warning">{t('notApplied')}</Badge>}
          </div>
          <div className="ontology-event-subject">{subject(entry.assertionId)}</div>
          <div className="ontology-event-meta">
            <span>{t('actorLocalProfile')}</span>
            <time dateTime={new Date(entry.atMs).toISOString()} title={absolute.format(entry.atMs)}>{relativeTime(entry.atMs, now, locale)}</time>
          </div>
          <blockquote className="ontology-event-reason"><q>{entry.reason}</q></blockquote>
          {entry.invalid && <InvalidReason error={entry.invalid} t={t}/>}
        </div>
      </li>;
    })}
    {legacy.map(row => <li key={'legacy:' + row.id} className="ontology-event" data-kind="legacy">
      <span className="ontology-event-mark" aria-hidden="true"><Icon name={marks.legacy} size={14}/></span>
      <div className="ontology-event-body">
        <div className="ontology-event-title"><strong>{t('eventLegacy', {decision: t(row.legacyDecision!)})}</strong></div>
        <div className="ontology-event-subject">{assertionText(row, t)}</div>
        <div className="ontology-event-meta"><span>{t('legacyUnrecorded')}</span></div>
      </div>
    </li>)}
  </ol>;
}
