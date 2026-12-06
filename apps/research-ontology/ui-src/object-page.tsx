import React, { useEffect, useState } from 'react';
import {
  Badge, Button, ContentPane, ContentSection, EmptyState, Feedback, Icon, InspectorHeader, Input, Field,
  LoadingSkeleton, MetadataList, RadioGroup, RadioGroupItem, Select, SkeletonBlock, SkeletonText, Checkbox, type MetadataItem,
} from '@pero/app-sdk/ui';
import {
  endName, keyId, MAX_ALIGNED_ENDS, referenceEndText, referenceEnds, reviewStatus, unlinkEndLabel, type AlignTarget, type Assertion, type End,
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
      .catch(reason => { if (current) { setPage(null); setError(reason instanceof Error ? reason.message : String(reason)); } });
    return () => { current = false; };
  }, [id, revision, reload, attempt]);
  if (error) return <section className="ontology-pane-state" aria-label={t('objectPage')}>
    <EmptyState role="alert" icon={<Icon name="alert-circle" size={28}/>} heading={t('objectLoadFailed')} description={error}
      actions={<Button onClick={() => setAttempt(value => value + 1)}>{t('retry')}</Button>}/>
  </section>;
  if (!page || keyId(page.key) !== id) return <LoadingSkeleton label={t('objectLoading')} className="ontology-object-loading">
    <div className="ontology-skeleton-header"><SkeletonBlock shape="icon" width="28px"/><SkeletonBlock shape="title" width="34%"/></div>
    <SkeletonBlock width="58%"/>
    <div className="ontology-skeleton-columns"><SkeletonText/><div><SkeletonBlock shape="surface"/><SkeletonText/></div></div>
  </LoadingSkeleton>;
  return <ObjectView page={page} objects={objects} assertions={assertions} {...actions}/>;
}

function ObjectView({ page, objects, assertions, busy, review, align, unlink, openObject, openEvidence, openSource, t, locale }: ObjectActions & {
  page: ObjectPage; objects: OntologyObject[]; assertions: Assertion[];
}) {
  const [aligning, setAligning] = useState(false);
  const [unlinking, setUnlinking] = useState<{ assertionId: string; end: End } | null>(null);
  const ends = referenceEnds(page.references, page.key);
  const sameName = page.candidates.filter(item => item.sameName).length;
  const owner = page.owner;
  return <ContentPane id="ontology-object" label={t('objectPage')} surface="reading" inset="regular" header={<>
    <InspectorHeader title={page.label}
      identity={<span className="ontology-object-type"><TypeGlyph kind={page.conceptType} size="md"/>{t(page.conceptType)}</span>}
      status={<ObjectBadges page={page} t={t}/>}
      actions={<>
        {owner?.location && <Button onClick={() => openSource(owner.location!)}><Icon name="external-link"/>{t('openInData')}</Button>}
        {page.identity !== 'verified' && <Button variant="primary" disabled={busy || !ends.length} onClick={() => setAligning(true)}>{t('align')}</Button>}
      </>}/>
    <KeyProperties page={page} t={t}/>
  </>} feedback={page.identity !== 'verified' && <Feedback kind={page.identity === 'candidate' ? 'warning' : 'info'}>
    {page.identity === 'candidate' ? t('candidateNotice', {count: sameName}) : t('unalignedNotice')}
  </Feedback>}>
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
    {aligning && <AlignDialog page={page} objects={objects} busy={busy} t={t} onClose={() => setAligning(false)}
      onAlign={(chosen, target, reason) => align(chosen, target, reason).then(error => { if (!error) setAligning(false); return error; })}/>}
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

function AlignDialog({ page, objects, busy, onClose, onAlign, t }: {
  page: ObjectPage; objects: OntologyObject[]; busy: boolean; onClose: () => void;
  onAlign: (ends: { assertionId: string; end: End }[], target: AlignTarget, reason: string) => Promise<string | null>; t: Translate;
}) {
  const ends = referenceEnds(page.references, page.key);
  const [chosen, setChosen] = useState(() => new Set(ends.slice(0, MAX_ALIGNED_ENDS).map(end => end.assertionId + ':' + end.end)));
  const [mode, setMode] = useState<'existing' | 'new'>(page.candidates.some(item => item.sameName) ? 'existing' : 'new');
  const [objectId, setObjectId] = useState(page.candidates[0]?.object.id ?? '');
  const [label, setLabel] = useState(page.label);
  const [owner, setOwner] = useState('');
  const owned = new Set(objects.flatMap(object => object.owner ? [object.owner.app + '/' + object.owner.kind + '/' + object.owner.id] : []));
  const selected = ends.filter(end => chosen.has(end.assertionId + ':' + end.end));
  const choice = page.ownerChoices.find(item => item.reference.id === owner)?.reference;
  const target: AlignTarget = mode === 'existing' ? {kind: 'existing', objectId}
    : {kind: 'new', label: label.trim(), owner: choice ? {app: choice.app, kind: choice.kind, id: choice.id} : null};
  const ready = selected.length > 0 && (mode === 'existing' ? Boolean(objectId) : Boolean(label.trim()));
  return <ReasonDialog title={t('align')} size="md" busy={busy} ready={ready} t={t} onClose={onClose}
    onConfirm={reason => onAlign(selected, target, reason)}>
    <fieldset className="ontology-align-references">
      <legend>{t('alignReferences')}</legend>
      {ends.map(end => {
        const id = end.assertionId + ':' + end.end;
        const row = page.references.find(item => item.id === end.assertionId)!;
        return <label key={id}><Checkbox checked={chosen.has(id)} disabled={!chosen.has(id) && chosen.size >= MAX_ALIGNED_ENDS} onCheckedChange={checked => setChosen(prior => {
          const next = new Set(prior);
          if (checked === true) next.add(id); else next.delete(id);
          return next;
        })}/>{referenceEndText(row, end.end, t)} · {row.evidence.title}</label>;
      })}
    </fieldset>
    <RadioGroup value={mode} onValueChange={value => setMode(value as 'existing' | 'new')} aria-label={t('align')}>
      <label><RadioGroupItem value="existing" disabled={!page.candidates.length}/>{t('mergeExisting')}</label>
      <label><RadioGroupItem value="new"/>{t('createNew')}</label>
    </RadioGroup>
    {mode === 'existing' ? <Field label={t('targetObject')}>{control => <Select {...control} label={t('targetObject')} value={objectId}
      onChange={setObjectId} showHint options={page.candidates.map(({object, sameName}) => ({
        value: object.id, label: object.label,
        hint: [sameName ? t('sameName') : '', object.owner ? object.owner.id : t('noOwner'), short(object.id)].filter(Boolean).join(' · '),
      }))}/>}</Field> : <>
      <Field label={t('objectName')}>{control => <Input {...control} required maxLength={300} value={label} onChange={event => setLabel(event.target.value)}/>}</Field>
      {page.ownerChoices.length > 0 && <Field label={t('ownerChoice')}>{control => <Select {...control} label={t('ownerChoice')} value={owner}
        onChange={setOwner} showHint options={[{value: '', label: t('noOwnerChoice')}, ...page.ownerChoices.map(item => {
          const taken = owned.has(item.reference.app + '/' + item.reference.kind + '/' + item.reference.id);
          return {value: item.reference.id, label: item.name ?? item.reference.id, disabled: taken,
            hint: [t('datasetVersion', {version: short(item.reference.revision)}), taken ? t('ownerTaken') : ''].filter(Boolean).join(' · ')};
        })]}/>}</Field>}
    </>}
  </ReasonDialog>;
}
