import React, { useEffect, useState } from 'react';
import {
  Badge, Button, ContentPane, ContentSection, EmptyState, Feedback, Icon, InspectorHeader,
  LoadingSkeleton, MetadataList, SkeletonBlock, SkeletonText, type MetadataItem,
} from '@pero/app-sdk/ui';
import { AlignDialog, CandidateCompare, type AlignStart } from './align';
import {
  endName, keyId, referenceEnds, reviewStatus, unlinkEndLabel, type AlignTarget, type Assertion, type End,
  type ObjectKey, type ObjectPage, type OntologyObject, type PaperSource, type Translate,
} from './ontology';
import { History } from './history';
import { Relations } from './relations';
import { ReasonDialog, ReviewActions, type Review } from './review';
import { IdentityBadge, ReviewBadge, TypeGlyph } from './status';
import './object-page.css';

export type ObjectActions = {
  busy: boolean;
  review: Review;
  align: (ends: { assertionId: string; end: End }[], target: AlignTarget, reason: string) => Promise<string | null>;
  unlink: (assertionId: string, end: End, reason: string) => Promise<string | null>;
  openObject: (key: ObjectKey) => void;
  openEvidence: (source: PaperSource) => void;
  openSource: (href: string) => void;
  t: Translate;
  locale: string;
};

const short = (value: string) => value.slice(0, 12);
const availabilityIcon = {present: 'circle-check', missing: 'circle-x', changed: 'alert-circle'} as const;

/** `reload` counts refreshes and completed actions: owner facts, Project links and a repeated decision leave `revision` unchanged. */
export function ObjectWorkspace({ load, objectKey, revision, reload, objects, assertions, ...actions }: ObjectActions & {
  load: (key: ObjectKey) => Promise<ObjectPage>; objectKey: ObjectKey; revision: number; reload: number;
  objects: OntologyObject[]; assertions: Assertion[];
}) {
  const { t } = actions;
  const [page, setPage] = useState<ObjectPage | null>(null);
  const [error, setError] = useState('');
  const [attempt, setAttempt] = useState(0);
  const id = keyId(objectKey);
  useEffect(() => {
    let current = true;
    setError('');
    void load(objectKey)
      .then(result => { if (current) setPage(result); })
      .catch(reason => { if (current) setError(reason instanceof Error ? reason.message : String(reason)); });
    return () => { current = false; };
  }, [id, revision, reload, attempt]);
  /** A failed reload keeps the page mounted: its open dialogs and entries survive; only a first load or another object shows the failure alone. */
  const shown = page && keyId(page.key) === id ? page : null;
  if (!shown && error) return <section className="ontology-pane-state" aria-label={t('objectPage')}>
    <EmptyState role="alert" icon={<Icon name="alert-circle" size={28}/>} heading={t('objectLoadFailed')} description={error}
      actions={<Button onClick={() => setAttempt(value => value + 1)}>{t('retry')}</Button>}/>
  </section>;
  if (!shown) return <LoadingSkeleton label={t('objectLoading')} className="ontology-object-loading">
    <div className="ontology-skeleton-header"><SkeletonBlock shape="icon" width="28px"/><SkeletonBlock shape="title" width="34%"/></div>
    <SkeletonBlock width="58%"/>
    <div className="ontology-skeleton-columns"><SkeletonText/><div><SkeletonBlock shape="surface"/><SkeletonText/></div></div>
  </LoadingSkeleton>;
  return <ObjectView page={shown} objects={objects} assertions={assertions} {...actions} refreshError={error
    ? <Feedback kind="error" variant="block" className="ontology-error">
      <span>{t('objectRefreshFailed', {error})}</span><Button variant="ghost" onClick={() => setAttempt(value => value + 1)}>{t('retry')}</Button>
    </Feedback> : null}/>;
}

function ObjectView({ page, refreshError, objects, assertions, busy, review, align, unlink, openObject, openEvidence, openSource, t, locale }: ObjectActions & {
  page: ObjectPage; refreshError: React.ReactNode; objects: OntologyObject[]; assertions: Assertion[];
}) {
  const [aligning, setAligning] = useState<AlignStart | null>(null);
  const [unlinking, setUnlinking] = useState<{ assertionId: string; end: End } | null>(null);
  const ends = referenceEnds(page.references, page.key);
  const owner = page.owner;
  return <ContentPane id="ontology-object" label={t('objectPage')} surface="reading" inset="regular" header={<>
    <InspectorHeader title={page.label}
      identity={<span className="ontology-object-type"><TypeGlyph kind={page.conceptType} size="md"/>{t(page.conceptType)}</span>}
      status={<ObjectBadges page={page} t={t}/>}
      actions={<>
        {owner?.location && <Button onClick={() => openSource(owner.location!)}><Icon name="external-link"/>{t('openInData')}</Button>}
      </>}/>
    <KeyProperties page={page} t={t}/>
  </>}>
    {refreshError}
    {page.identity !== 'verified' && <CandidateCompare page={page} assertions={assertions} busy={busy} openEvidence={openEvidence}
      onAlign={setAligning} t={t}/>}
    <div className="ontology-object-layout">
      <div className="ontology-object-side">
        <ContentSection id="ontology-object-attributes" title={t(owner ? 'ownerAttributes' : 'attributes')}>
          <MetadataList layout="stacked" items={attributes(page, t)}/>
        </ContentSection>
      </div>
      <div className="ontology-object-main">
        <ContentSection id="ontology-object-relations" title={t('relationships')}>
          <div className="ontology-object-relations">
            <Relations direction="outgoing" groups={page.outgoing} openObject={openObject} t={t}/>
            <Relations direction="incoming" groups={page.incoming} openObject={openObject} t={t}/>
          </div>
        </ContentSection>
        <ContentSection id="ontology-object-evidence" title={t('evidenceAndReferences')}
          actions={<span className="ontology-section-count">{t('referenceCount', {count: page.references.length})}</span>}>
          {!page.references.length ? <p className="ontology-quiet ontology-section-empty">{t('evidenceEmpty')}</p> :
          <ul className="ontology-list-surface ontology-references" aria-label={t('evidenceAndReferences')}>
            {page.references.map(row => <li key={row.id} className="ontology-reference">
              <div className="ontology-reference-head">
                <ReviewBadge status={reviewStatus(row)} t={t}/>
                <span className="ontology-reference-triple">
                  <EndLabel row={row} end="subject" page={page}/> <span className="ontology-predicate-text">{t(row.triple.predicate)}</span> <EndLabel row={row} end="object" page={page}/>
                </span>
                <span className="ontology-object-actions">
                  {page.identity === 'verified' && ends.filter(end => end.assertionId === row.id).map(end =>
                    <Button key={end.end} variant="ghost" disabled={busy} aria-label={unlinkEndLabel(row, end.end, t)}
                      onClick={() => setUnlinking(end)}>{t('unlinkEnd', {end: endName(end.end, t)})}</Button>)}
                  <ReviewActions assertionId={row.id} status={reviewStatus(row)} busy={busy} review={review} t={t}/>
                </span>
              </div>
              <Button variant="link" className="ontology-source" onClick={() => openEvidence(row.evidence.source)}>
                <Icon name="book-open-text"/><span><strong>{row.evidence.title}</strong>
                  <small>{t('source', {page: row.evidence.source.page, start: row.evidence.source.startLine, end: row.evidence.source.endLine})}</small></span>
              </Button>
              <blockquote>{row.evidence.quote.replaceAll('\ufffe', '\u00ad')}</blockquote>
            </li>)}
          </ul>}
        </ContentSection>
        <ContentSection id="ontology-object-history" title={t('reviewHistory')}
          actions={<span className="ontology-section-count">{page.history.length + page.references.filter(row => row.legacyDecision).length}</span>}>
          <History page={page} assertions={assertions} now={Date.now()} t={t} locale={locale}/>
        </ContentSection>
      </div>
    </div>
    {aligning && <AlignDialog page={page} objects={objects} start={aligning} busy={busy} t={t} onClose={() => setAligning(null)}
      onAlign={(chosen, target, reason) => align(chosen, target, reason).then(error => { if (!error) setAligning(null); return error; })}/>}
    {unlinking && <ReasonDialog title={t('unlinkTitle')} busy={busy} t={t} onClose={() => setUnlinking(null)}
      onConfirm={reason => unlink(unlinking.assertionId, unlinking.end, reason).then(error => { if (!error) setUnlinking(null); return error; })}/>}
  </ContentPane>;
}

/** This page's end of an assertion is emphasised, so a self-relation shows both. */
function EndLabel({ row, end, page }: { row: Assertion; end: End; page: ObjectPage }) {
  return keyId(row[end].key) === keyId(page.key) ? <strong>{row[end].label}</strong> : <span>{row[end].label}</span>;
}

function ObjectBadges({ page, t }: { page: ObjectPage; t: Translate }) {
  const { accepted, rejected, needsReview } = page.review;
  return <span className="ontology-badges">
    <IdentityBadge status={page.identity} t={t}/>
    {accepted > 0 && <ReviewBadge status="accepted" count={accepted} t={t}/>}
    {needsReview > 0 && <ReviewBadge status="needs_review" count={needsReview} t={t}/>}
    {rejected > 0 && <ReviewBadge status="rejected" count={rejected} t={t}/>}
    {!page.references.length && <Badge>{t('noReferences')}</Badge>}
  </span>;
}

function KeyProperties({ page, t }: { page: ObjectPage; t: Translate }) {
  const owner = page.owner;
  const papers = new Set(page.references.map(row => row.evidence.source.paperId)).size;
  return <dl className="ontology-key-properties" aria-label={t('keyProperties')}>
    {owner ? <div><dt>{t('datasetName')}</dt><dd>{owner.name ?? owner.reference.id}</dd></div>
      : <div><dt>{t(page.object ? 'owner' : 'identity')}</dt><dd>{t(page.object ? 'noOwner' : 'unresolvedLabel')}</dd></div>}
    {owner && <div><dt>{t('alignedVersion')}</dt><dd><code title={owner.reference.revision}>{short(owner.reference.revision)}</code></dd></div>}
    {owner?.sha256 && <div><dt>{t('sha256')}</dt><dd><code title={owner.sha256}>{short(owner.sha256)}…</code></dd></div>}
    {owner?.availability && <div><dt>{t('availability')}</dt><dd className="ontology-availability" data-availability={owner.availability}>
      <Icon name={availabilityIcon[owner.availability]} size={14}/>{t(owner.availability)}{owner.archived && <Badge>{t('archivedDataset')}</Badge>}
    </dd></div>}
    <div><dt>{t('references')}</dt><dd>{t('referenceCount', {count: page.references.length})} · {t('paperCount', {count: papers})}</dd></div>
  </dl>;
}

function attributes(page: ObjectPage, t: Translate): MetadataItem[] {
  const identity: MetadataItem = page.object
    ? {id: 'object', label: t('objectId'), value: page.object.id, format: 'code'}
    : {id: 'identity', label: t('identity'), value: t('unresolvedLabel')};
  const owner = page.owner;
  if (!owner) return [identity, {id: 'owner', label: t('owner'), value: t('noOwner')}];
  const rows: MetadataItem[] = [identity, {id: 'owner', label: t('owner'), value: owner.linkedRevision ? t('dataset') : t('ownerUnlinked')}];
  if (owner.name) rows.push({id: 'name', label: t('datasetName'), value: owner.archived ? `${owner.name} · ${t('archivedDataset')}` : owner.name});
  rows.push({id: 'version', label: t('alignedVersion'), value: owner.reference.revision, format: 'code'});
  if (owner.linkedRevision && owner.linkedRevision !== owner.reference.revision)
    rows.push({id: 'linked', label: t('linkedVersion'), value: owner.linkedRevision, format: 'code'});
  if (owner.sha256) rows.push({id: 'sha256', label: t('sha256'), value: owner.sha256, format: 'code'});
  if (owner.availability) rows.push({id: 'availability', label: t('availability'), value: t(owner.availability)});
  if (owner.error) rows.push({id: 'error', label: t('owner'), value: <Feedback kind="warning">{owner.error}</Feedback>});
  return rows;
}
