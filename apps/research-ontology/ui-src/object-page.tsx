import React, { useEffect, useRef, useState } from 'react';
import {
  Badge, Button, ContentPane, ContentSection, Disclosure, EmptyState, Feedback, Icon, IconButton, InspectorHeader,
  LoadingSkeleton, MetadataList, SkeletonBlock, SkeletonText, type MetadataItem,
} from '@pero/app-sdk/ui';
import { AlignDialog, CandidateCompare, type AlignStart } from './align';
import {
  endName, keyId, referenceEnds, reviewStatus, unlinkEndLabel, type AlignTarget, type Assertion, type End,
  type ObjectKey, type ObjectPage, type OntologyObject, type PaperSource, type Translate, type VerifiedAlignment,
} from './ontology';
import { History } from './history';
import { Relations } from './relations';
import { ReasonDialog, ReviewActions, type Review } from './review';
import { IdentityBadge, ReviewCounts, ReviewStatusText, TypeGlyph } from './status';
import './object-page.css';

export type ObjectActions = {
  busy: boolean;
  review: Review;
  align: (ends: { assertionId: string; end: End }[], target: AlignTarget, reason: string) => Promise<string | null>;
  unlink: (assertionId: string, end: End, reason: string) => Promise<string | null>;
  openObject: (key: ObjectKey) => void;
  openEvidence: (source: PaperSource) => void;
  openSource: (href: string) => void;
  /** Returns to the graph, collapsing the title into the object's tag. */
  back: () => void;
  /** Whether a page that has just opened takes the keyboard focus on its heading; asking consumes the request. */
  takeTitleFocus: () => boolean;
  t: Translate;
  locale: string;
};

const short = (value: string) => value.slice(0, 12);
const availabilityIcon = {present: 'circle-check', missing: 'circle-x', changed: 'alert-circle'} as const;

/** `reload` counts refreshes and completed actions: owner facts, Project links and a repeated decision leave `revision` unchanged. */
export function ObjectWorkspace({ load, objectKey, revision, reload, objects, assertions, aligned, ...actions }: ObjectActions & {
  load: (key: ObjectKey) => Promise<ObjectPage>; objectKey: ObjectKey; revision: number; reload: number;
  objects: OntologyObject[]; assertions: Assertion[]; aligned: VerifiedAlignment | null;
}) {
  const { t } = actions;
  const [page, setPage] = useState<ObjectPage | null>(null);
  /* A verified alignment of the name on show keeps that page while its compare card settles to solid, then moves on. */
  const [handled, setHandled] = useState(aligned?.sequence ?? 0);
  const [holding, setHolding] = useState<ObjectPage | null>(null);
  if (aligned && aligned.sequence !== handled) {
    setHandled(aligned.sequence);
    setHolding(page && keyId(page.key) === aligned.from && page.identity !== 'verified' ? page : null);
  }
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
  if (holding) return <ObjectView page={holding} objects={objects} assertions={assertions} {...actions} refreshError={null}
    settle={() => setHolding(null)}/>;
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

function ObjectView({ page, refreshError, objects, assertions, settle, busy, review, align, unlink, openObject, openEvidence, openSource, back, takeTitleFocus, t, locale }: ObjectActions & {
  page: ObjectPage; refreshError: React.ReactNode; objects: OntologyObject[]; assertions: Assertion[]; settle?: () => void;
}) {
  const title = useRef<HTMLHeadingElement>(null);
  useEffect(() => { if (takeTitleFocus()) title.current?.focus({preventScroll: true}); }, [keyId(page.key)]);
  const [aligning, setAligning] = useState<AlignStart | null>(null);
  const [unlinking, setUnlinking] = useState<{ assertionId: string; end: End } | null>(null);
  const ends = referenceEnds(page.references, page.key);
  const owner = page.owner;
  return <ContentPane id="ontology-object" label={t('objectPage')} surface="reading" inset="regular" header={<>
    {/* The header names the object on show, so a tag flying into its title finds it whatever either is called. */}
    <div className="ontology-object-head" data-object={keyId(page.key)}>
      <InspectorHeader title={page.label} titleRef={title}
        identity={<>
          <IconButton label={t('backToGraph')} onClick={back}><Icon name="arrow-left"/></IconButton>
          <span className="ontology-object-type"><TypeGlyph kind={page.conceptType} size="md"/>{t(page.conceptType)}</span>
        </>}
        status={<ObjectStatus page={page} t={t}/>}
        actions={<>
          {owner?.location && <Button onClick={() => openSource(owner.location!)}><Icon name="external-link"/>{t('openInData')}</Button>}
        </>}/>
    </div>
    <KeyProperties page={page} t={t}/>
  </>}>
    {refreshError}
    {page.identity !== 'verified' && <CandidateCompare page={page} assertions={assertions} busy={busy || Boolean(settle)} openEvidence={openEvidence}
      onAlign={setAligning} settle={settle} t={t}/>}
    <ContentSection id="ontology-object-relations" title={t('relationships')}>
      <Relations page={page} openObject={openObject} t={t}/>
    </ContentSection>
    <div className="ontology-object-columns">
      <ContentSection id="ontology-object-evidence" title={t('evidenceAndReferences')}
        actions={<span className="ontology-section-count">{page.references.length}</span>}>
        {!page.references.length ? <p className="ontology-quiet ontology-section-empty">{t('evidenceEmpty')}</p> :
        <ul className="ontology-references" aria-label={t('evidenceAndReferences')}>
          {page.references.map(row => <li key={row.id} className="ontology-reference">
            <div className="ontology-reference-head">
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
            <div className="ontology-reference-source">
              <ReviewStatusText status={reviewStatus(row)} t={t}/>
              <Button variant="link" className="ontology-source" onClick={() => openEvidence(row.evidence.source)}>
                <Icon name="book-open-text"/><span><strong>{row.evidence.title}</strong>
                  <small>{t('source', {page: row.evidence.source.page, start: row.evidence.source.startLine, end: row.evidence.source.endLine})}</small></span>
              </Button>
            </div>
            <blockquote>{row.evidence.quote.replaceAll('\ufffe', '\u00ad')}</blockquote>
          </li>)}
        </ul>}
      </ContentSection>
      <ContentSection id="ontology-object-history" title={t('reviewHistory')}
        actions={<span className="ontology-section-count">{page.history.length + page.references.filter(row => row.legacyDecision).length}</span>}>
        <History page={page} assertions={assertions} now={Date.now()} t={t} locale={locale}/>
      </ContentSection>
    </div>
    {page.object && <Disclosure variant="inline" className="ontology-identifiers" summary={t('identifiers')}>
      <MetadataList items={identifiers(page, t)}/>
    </Disclosure>}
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

/** One identity badge; review decisions are plain counts so they do not compete with the title. */
function ObjectStatus({ page, t }: { page: ObjectPage; t: Translate }) {
  return <span className="ontology-object-status">
    <IdentityBadge status={page.identity} t={t}/>
    {page.references.length ? <ReviewCounts summary={page.review} labelled t={t}/> : <span>{t('noReferences')}</span>}
  </span>;
}

/** An identifier as a short handle; the full value is its tooltip and sits in the Identifiers disclosure. */
const Handle = ({ value }: { value: string }) => <code title={value}>{value.length > 12 ? short(value) + '…' : value}</code>;

/** The few facts a person needs first. Drift, a missing owner and owner errors stay here, in view. */
function KeyProperties({ page, t }: { page: ObjectPage; t: Translate }) {
  const owner = page.owner;
  const papers = new Set(page.references.map(row => row.evidence.source.paperId)).size;
  const drifted = owner?.linkedRevision && owner.linkedRevision !== owner.reference.revision ? owner.linkedRevision : null;
  return <dl className="ontology-key-properties" aria-label={t('keyProperties')}>
    {!owner && <div><dt>{t(page.object ? 'owner' : 'identity')}</dt><dd>{t(page.object ? 'noOwner' : 'unresolvedLabel')}</dd></div>}
    {owner?.name && owner.name !== page.label && <div><dt>{t('datasetName')}</dt><dd>{owner.name}</dd></div>}
    {owner && <div><dt>{t('alignedVersion')}</dt><dd><Handle value={owner.reference.revision}/></dd></div>}
    {drifted && <div data-tone="warning"><dt>{t('linkedVersion')}</dt><dd><Handle value={drifted}/></dd></div>}
    {owner && !owner.linkedRevision && <div data-tone="warning"><dt>{t('owner')}</dt><dd>{t('ownerUnlinked')}</dd></div>}
    {owner?.availability && <div><dt>{t('availability')}</dt><dd className="ontology-availability" data-availability={owner.availability}>
      <Icon name={availabilityIcon[owner.availability]} size={14}/>{t(owner.availability)}{owner.archived && <Badge>{t('archivedDataset')}</Badge>}
    </dd></div>}
    {owner?.sha256 && <div><dt>{t('sha256')}</dt><dd><Handle value={owner.sha256}/></dd></div>}
    <div><dt>{t('assertions')}</dt><dd className="ontology-reading">{page.references.length}</dd></div>
    <div><dt>{t('papers')}</dt><dd className="ontology-reading">{papers}</dd></div>
    {owner?.error && <div data-tone="warning"><dt>{t('owner')}</dt><dd><Feedback kind="warning">{owner.error}</Feedback></dd></div>}
  </dl>;
}

function identifiers(page: ObjectPage, t: Translate): MetadataItem[] {
  const owner = page.owner;
  const rows: MetadataItem[] = [{id: 'object', label: t('objectId'), value: page.object!.id, format: 'code'}];
  if (!owner) return rows;
  rows.push({id: 'dataset', label: t('datasetId'), value: owner.reference.id, format: 'code'});
  rows.push({id: 'version', label: t('alignedVersion'), value: owner.reference.revision, format: 'code'});
  if (owner.linkedRevision && owner.linkedRevision !== owner.reference.revision)
    rows.push({id: 'linked', label: t('linkedVersion'), value: owner.linkedRevision, format: 'code'});
  if (owner.sha256) rows.push({id: 'sha256', label: t('sha256'), value: owner.sha256, format: 'code'});
  return rows;
}
