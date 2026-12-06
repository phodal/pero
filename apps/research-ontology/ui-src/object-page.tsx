import React, { useEffect, useState } from 'react';
import {
  Badge, Button, ContentPane, ContentSection, EmptyState, Feedback, Icon, InspectorHeader, Input, Field,
  MetadataList, RadioGroup, RadioGroupItem, Select, Checkbox, type MetadataItem,
} from '@pero/app-sdk/ui';
import {
  assertionText, endName, keyId, MAX_ALIGNED_ENDS, referenceEndText, referenceEnds, reviewStatus, unlinkEndLabel, type AlignTarget, type End, type IdentityStatus, type ObjectKey,
  type ObjectPage, type OntologyObject, type PaperSource, type PredicateGroup, type ReviewRecord, type Translate,
} from './ontology';
import { ReasonDialog, ReviewActions, ReviewMark, type Review } from './review';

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

const identityTone = {verified: 'success', candidate: 'warning', unaligned: 'neutral'} as const;
const short = (value: string) => value.slice(0, 12);

/** `reload` counts refreshes and completed actions: owner facts, Project links and a repeated decision leave `revision` unchanged. */
export function ObjectWorkspace({ load, objectKey, revision, reload, objects, ...actions }: ObjectActions & {
  load: (key: ObjectKey) => Promise<ObjectPage>; objectKey: ObjectKey; revision: number; reload: number; objects: OntologyObject[];
}) {
  const { t } = actions;
  const [page, setPage] = useState<ObjectPage | null>(null);
  const [error, setError] = useState('');
  const id = keyId(objectKey);
  useEffect(() => {
    let current = true;
    setError('');
    void load(objectKey)
      .then(result => { if (current) setPage(result); })
      .catch(reason => { if (current) { setPage(null); setError(reason instanceof Error ? reason.message : String(reason)); } });
    return () => { current = false; };
  }, [id, revision, reload]);
  if (error) return <section className="ontology-object"><EmptyState description={error}/></section>;
  if (!page || keyId(page.key) !== id) return <p className="ontology-loading" role="status">{t('objectLoading')}</p>;
  return <ObjectView page={page} objects={objects} {...actions}/>;
}

function ObjectView({ page, objects, busy, review, align, unlink, openObject, openEvidence, openSource, t, locale }: ObjectActions & {
  page: ObjectPage; objects: OntologyObject[];
}) {
  const [aligning, setAligning] = useState(false);
  const [unlinking, setUnlinking] = useState<{ assertionId: string; end: End } | null>(null);
  const ends = referenceEnds(page.references, page.key);
  const sameName = page.candidates.filter(item => item.sameName).length;
  const { needsReview, accepted, rejected } = page.review;
  return <ContentPane id="ontology-object" label={t('objectPage')} surface="reading" header={
    <InspectorHeader title={page.label}
      identity={<span className="ontology-object-type"><span className="ontology-dot" data-kind={page.conceptType}/>{t(page.conceptType)}</span>}
      status={<>
        <Badge tone={identityTone[page.identity]}>{t(page.identity)}</Badge>
        <Badge tone={needsReview ? 'info' : 'neutral'}>{t('reviewSummary', {accepted, rejected, pending: needsReview})}</Badge>
      </>}
      actions={page.identity !== 'verified' && <Button variant="primary" disabled={busy || !ends.length} onClick={() => setAligning(true)}>{t('align')}</Button>}/>
  } feedback={page.identity !== 'verified' && <Feedback kind={page.identity === 'candidate' ? 'warning' : 'info'}>
    {page.identity === 'candidate' ? t('candidateNotice', {count: sameName}) : t('unalignedNotice')}
  </Feedback>}>
    <ContentSection id="ontology-object-attributes" title={t('attributes')}>
      <MetadataList items={attributes(page, openSource, t)}/>
    </ContentSection>
    <ContentSection id="ontology-object-relations" title={t('relationships')}>
      <div className="ontology-object-relations">
        <Relations title={t('outgoing')} icon="arrow-right" groups={page.outgoing} openObject={openObject} t={t}/>
        <Relations title={t('incoming')} icon="arrow-left" groups={page.incoming} openObject={openObject} t={t}/>
      </div>
    </ContentSection>
    <ContentSection id="ontology-object-evidence" title={t('evidence')}>
      <ul className="ontology-object-list">
        {page.owner?.location && <li><Button variant="link" className="ontology-source" onClick={() => openSource(page.owner!.location!)}>
          <Icon name="database"/><span><strong>{page.owner.name ?? page.owner.reference.id}</strong>
            <small>{t('datasetVersion', {version: short(page.owner.reference.revision)})}</small></span>
        </Button></li>}
        {page.references.map(row => <li key={row.id}>
          <Button variant="link" className="ontology-source" onClick={() => openEvidence(row.evidence.source)}>
            <Icon name="book-open-text"/><span><strong>{row.evidence.title}</strong>
              <small>{t('source', {page: row.evidence.source.page, start: row.evidence.source.startLine, end: row.evidence.source.endLine})}</small></span>
          </Button>
          <blockquote>{row.evidence.quote.replaceAll('\ufffe', '\u00ad')}</blockquote>
        </li>)}
      </ul>
    </ContentSection>
    <ContentSection id="ontology-object-references" title={t('referencedBy')}>
      <ul className="ontology-object-list">
        {page.references.map(row => <li key={row.id} className="ontology-object-reference">
          <span className="ontology-object-triple"><ReviewMark status={reviewStatus(row)} t={t}/>{assertionText(row, t)}</span>
          <span className="ontology-object-actions">
            {page.identity === 'verified' && ends.filter(end => end.assertionId === row.id).map(end =>
              <Button key={end.end} variant="ghost" disabled={busy} aria-label={unlinkEndLabel(row, end.end, t)}
                onClick={() => setUnlinking(end)}>{t('unlinkEnd', {end: endName(end.end, t)})}</Button>)}
            <ReviewActions assertionId={row.id} status={reviewStatus(row)} busy={busy} review={review} t={t}/>
          </span>
        </li>)}
      </ul>
    </ContentSection>
    <ContentSection id="ontology-object-history" title={t('reviewHistory')}>
      <History page={page} t={t} locale={locale}/>
    </ContentSection>
    {aligning && <AlignDialog page={page} objects={objects} busy={busy} t={t} onClose={() => setAligning(false)}
      onAlign={(chosen, target, reason) => align(chosen, target, reason).then(error => { if (!error) setAligning(false); return error; })}/>}
    {unlinking && <ReasonDialog title={t('unlinkTitle')} busy={busy} t={t} onClose={() => setUnlinking(null)}
      onConfirm={reason => unlink(unlinking.assertionId, unlinking.end, reason).then(error => { if (!error) setUnlinking(null); return error; })}/>}
  </ContentPane>;
}

function attributes(page: ObjectPage, openSource: (href: string) => void, t: Translate): MetadataItem[] {
  const identity: MetadataItem = page.object
    ? {id: 'object', label: t('objectId'), value: page.object.id, format: 'code'}
    : {id: 'identity', label: t('identity'), value: t('unresolvedLabel')};
  const owner = page.owner;
  if (!owner) return [identity, {id: 'owner', label: t('owner'), value: t('noOwner')}];
  const rows: MetadataItem[] = [identity, {id: 'owner', label: t('owner'), value: owner.linkedRevision ? t('dataset') : t('ownerUnlinked'),
    action: owner.location && <Button variant="ghost" onClick={() => openSource(owner.location!)}><Icon name="external-link"/>{t('openInData')}</Button>}];
  if (owner.name) rows.push({id: 'name', label: t('datasetName'), value: owner.archived ? `${owner.name} · ${t('archivedDataset')}` : owner.name});
  rows.push({id: 'version', label: t('alignedVersion'), value: owner.reference.revision, format: 'code'});
  if (owner.linkedRevision && owner.linkedRevision !== owner.reference.revision)
    rows.push({id: 'linked', label: t('linkedVersion'), value: owner.linkedRevision, format: 'code'});
  if (owner.sha256) rows.push({id: 'sha256', label: t('sha256'), value: owner.sha256, format: 'code'});
  if (owner.availability) rows.push({id: 'availability', label: t('availability'), value: t(owner.availability)});
  if (owner.error) rows.push({id: 'error', label: t('owner'), value: <Feedback kind="warning">{owner.error}</Feedback>});
  return rows;
}

function Relations({ title, icon, groups, openObject, t }: {
  title: string; icon: 'arrow-left' | 'arrow-right'; groups: PredicateGroup[]; openObject: (key: ObjectKey) => void; t: Translate;
}) {
  return <section className="ontology-neighbors-group" aria-label={title}>
    <h4>{title}</h4>
    {!groups.length && <p className="ontology-muted">{t('noRelations')}</p>}
    {groups.map(group => <div key={group.predicate} className="ontology-object-predicate">
      <span className="ontology-muted">{t(group.predicate)}</span>
      {group.neighbors.map(item => <Button key={keyId(item.endpoint.key)} variant="ghost" className="ontology-neighbor"
        aria-label={t('focusEntity', {name: item.endpoint.label})} onClick={() => openObject(item.endpoint.key)}>
        <Icon name={icon}/><span className="ontology-dot" data-kind={item.endpoint.conceptType}/>
        <span>{item.endpoint.label}</span>
        <IdentityMark status={item.endpoint.status} t={t}/>
        <span className="ontology-muted" title={t('evidenceCount', {count: item.evidenceCount})}>{item.evidenceCount}</span>
      </Button>)}
    </div>)}
  </section>;
}

function IdentityMark({ status, t }: { status: IdentityStatus; t: Translate }) {
  return status === 'verified' ? null : <span className="ontology-identity" data-identity={status}>{t(status)}</span>;
}

function History({ page, t, locale }: { page: ObjectPage; t: Translate; locale: string }) {
  const time = new Intl.DateTimeFormat(locale, {dateStyle: 'medium', timeStyle: 'short'});
  const subject = (record: ReviewRecord) => {
    const row = page.references.find(item => item.id === record.assertionId);
    return row ? assertionText(row, t) : t('otherAssertion', {id: record.assertionId.slice(0, 8)});
  };
  const verb = (record: ReviewRecord) => {
    const action = record.action;
    if (action.kind === 'link') return t(action.created ? 'historyCreate' : 'historyMerge', {end: endName(action.end, t)});
    if (action.kind === 'unlink') return t('historyUnlink', {end: endName(action.end, t)});
    return t('history' + action.kind[0].toUpperCase() + action.kind.slice(1));
  };
  const legacy = page.references.filter(row => row.legacyDecision);
  if (!page.history.length && !legacy.length) return <p className="ontology-muted">{t('historyEmpty')}</p>;
  return <ol className="ontology-object-list ontology-history">
    {[...page.history].reverse().map((record, index) => <li key={page.history.length - index}>
      <span><strong>{t('actorLocalProfile')}</strong> {verb(record)} <em>{subject(record)}</em></span>
      <time dateTime={new Date(record.atMs).toISOString()}>{time.format(record.atMs)}</time>
      <p>{record.reason}</p>
      {record.invalid && <Feedback kind="warning" className="ontology-history-invalid">{t('historyInvalid', {error: record.invalid})}</Feedback>}
    </li>)}
    {legacy.map(row => <li key={'legacy:' + row.id}>
      <span><em>{assertionText(row, t)}</em></span>
      <p className="ontology-muted">{t('historyLegacy', {decision: t(row.legacyDecision!)})}</p>
    </li>)}
  </ol>;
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
