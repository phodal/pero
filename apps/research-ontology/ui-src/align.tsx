import React, { useEffect, useRef, useState } from 'react';
import {
  Badge, Button, Checkbox, ContentSection, Field, Icon, Input, RadioGroup, RadioGroupItem, Select,
} from '@pero/app-sdk/ui';
import {
  keyReview, MAX_ALIGNED_ENDS, referenceEnds, referenceEndText, type AlignTarget, type Assertion, type End, type ObjectPage,
  type OntologyObject, type PaperSource, type Translate,
} from './ontology';
import { candidatePattern, flowPeriods, settleDone, settleRing, stepSettle, unalignedPattern } from './identity-motion';
import { loopPeriod } from './optics';
import { ReasonDialog } from './review';
import { ReviewCounts, TypeGlyph } from './status';

/** How the align dialog opens: merging into a chosen object, or creating a new one. */
export type AlignStart = { mode: 'existing'; objectId: string } | { mode: 'new' };

const short = (value: string) => value.slice(0, 12);

/**
 * The unresolved name with its evidence, side by side with every existing object of its type.
 * Choosing a card only selects it; merging or creating still goes through the reason dialog.
 */
export function CandidateCompare({ page, assertions, busy, openEvidence, onAlign, settle, t }: {
  page: ObjectPage; assertions: Assertion[]; busy: boolean; openEvidence: (source: PaperSource) => void;
  onAlign: (start: AlignStart) => void; settle?: () => void; t: Translate;
}) {
  const [selected, setSelected] = useState('');
  const outline = useRef<SVGRectElement>(null);
  const settled = useRef(settle);
  settled.current = settle;
  const pattern = page.identity === 'unaligned' ? unalignedPattern : candidatePattern;
  const settling = Boolean(settle);
  /*
   * The verified alignment closes the source card's dashes into a solid ring on the dial's spring, from wherever the
   * flow has carried them; the candidate cards keep their own frames throughout. Reduced motion, even turned on
   * mid-settle, lands it at once.
   */
  useEffect(() => {
    const rect = outline.current, done = () => settled.current?.();
    if (!settling) return;
    if (!rect) { done(); return; }
    const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)'), card = rect.closest('[data-identity]');
    rect.style.strokeDashoffset = getComputedStyle(rect).strokeDashoffset;
    rect.style.animation = 'none';
    card?.setAttribute('data-settling', '');
    let progress = {value: 0, velocity: 0}, last = 0, frame = 0;
    const step = (now: number) => {
      progress = stepSettle(progress, last ? (now - last) / 1000 : 0, reducedMotion.matches);
      last = now;
      const ring = settleRing(progress.value, pattern);
      rect.style.strokeDasharray = `${ring.dash} ${ring.gap}`;
      rect.style.setProperty('--identity-solid', ring.solid * 100 + '%');
      if (settleDone(progress)) done();
      else frame = requestAnimationFrame(step);
    };
    if (reducedMotion.matches) step(0);
    else frame = requestAnimationFrame(step);
    /*
     * The card stays mounted when the page after the held one is unresolved too; that page draws its own ring.
     * A card that has left the page keeps its last ring.
     */
    return () => {
      cancelAnimationFrame(frame);
      if (!rect.isConnected) return;
      for (const name of ['stroke-dashoffset', 'animation', 'stroke-dasharray', '--identity-solid']) rect.style.removeProperty(name);
      card?.removeAttribute('data-settling');
    };
  }, [settling, pattern]);
  const ends = referenceEnds(page.references, page.key);
  const owners = new Map(page.ownerChoices.map(item => [item.reference.id, item.name]));
  const first = page.references[0];
  return <ContentSection id="ontology-object-identity" title={t('identityReview')}>
    <div className="ontology-compare">
      <article className="ontology-compare-source" aria-labelledby="ontology-compare-source-name" data-identity={page.identity}>
        <svg className="ontology-identity-outline" aria-hidden="true" style={{
          '--identity-flow-distance': pattern.dash + pattern.gap + 'px', '--identity-flow-duration': loopPeriod / flowPeriods + 's',
        } as React.CSSProperties}><rect ref={outline} strokeDasharray={`${pattern.dash} ${pattern.gap}`}/></svg>
        <span className="ontology-object-type"><TypeGlyph kind={page.conceptType}/>{t('unresolvedName')}</span>
        <h4 id="ontology-compare-source-name" className="ontology-compare-name">{page.label}</h4>
        {first && <figure className="ontology-compare-quote">
          <blockquote>{first.evidence.quote.replaceAll('\ufffe', '\u00ad')}</blockquote>
          <figcaption><Button variant="link" className="ontology-source" onClick={() => openEvidence(first.evidence.source)}>
            <Icon name="book-open-text"/><span><strong>{first.evidence.title}</strong>
              <small>{t('source', {page: first.evidence.source.page, start: first.evidence.source.startLine, end: first.evidence.source.endLine})}</small></span>
          </Button></figcaption>
        </figure>}
        {page.references.length > 1 && <p className="ontology-quiet">{t('moreEvidence', {count: page.references.length - 1})}</p>}
      </article>
      <span className="ontology-compare-link" aria-hidden="true"><Icon name="arrow-right" size={16}/></span>
      <div className="ontology-compare-candidates">
        <h4 id="ontology-compare-candidates" className="ontology-subheading">
          {t('existingObjects')}<span className="ontology-subheading-count">{page.candidates.length}</span>
        </h4>
        {page.candidates.length ? <RadioGroup aria-labelledby="ontology-compare-candidates" value={selected} onValueChange={setSelected}>
          {page.candidates.map(({ object, sameName }) => <RadioGroupItem key={object.id} value={object.id} variant="card" className="ontology-candidate">
            <span className="ontology-candidate-head">
              <TypeGlyph kind={object.conceptType}/><strong>{object.label}</strong>
              {sameName && <Badge tone="warning" className="ontology-badge"><Icon name="circle-alert" size={12}/>{t('sameName')}</Badge>}
            </span>
            <span className="ontology-candidate-line"><Icon name="database" size={12}/>{object.owner
              ? t('candidateOwner', {name: owners.get(object.owner.id) ?? object.owner.id, version: short(object.owner.revision)}) : t('noOwner')}</span>
            <CandidateReview object={object} assertions={assertions} t={t}/>
            <code className="ontology-candidate-id" title={object.id}>{object.id.length > 12 ? short(object.id) + '…' : object.id}</code>
          </RadioGroupItem>)}
        </RadioGroup> : <p className="ontology-quiet ontology-section-empty">{t('noCandidates')}</p>}
      </div>
    </div>
    <div className="ontology-compare-actions">
      {page.candidates.length > 0 && <p className="ontology-quiet ontology-compare-rule">{t('alignRule')}</p>}
      <Button variant="primary" disabled={busy || !selected || !ends.length} onClick={() => onAlign({mode: 'existing', objectId: selected})}>{t('mergeSelected')}</Button>
      <Button disabled={busy || !ends.length} onClick={() => onAlign({mode: 'new'})}>{t('createNew')}</Button>
    </div>
  </ContentSection>;
}

function CandidateReview({ object, assertions, t }: { object: OntologyObject; assertions: Assertion[]; t: Translate }) {
  const summary = keyReview(assertions, {kind: 'object', id: object.id});
  const total = summary.accepted + summary.needsReview + summary.rejected;
  return <span className="ontology-candidate-line">
    {total ? <>{t('referenceCount', {count: total})}<ReviewCounts summary={summary} t={t}/></> : t('noReferences')}
  </span>;
}

export function AlignDialog({ page, objects, start, busy, onClose, onAlign, t }: {
  page: ObjectPage; objects: OntologyObject[]; start: AlignStart; busy: boolean; onClose: () => void;
  onAlign: (ends: { assertionId: string; end: End }[], target: AlignTarget, reason: string) => Promise<string | null>; t: Translate;
}) {
  const ends = referenceEnds(page.references, page.key);
  const [chosen, setChosen] = useState(() => new Set(ends.slice(0, MAX_ALIGNED_ENDS).map(end => end.assertionId + ':' + end.end)));
  const [mode, setMode] = useState<'existing' | 'new'>(start.mode);
  const [objectId, setObjectId] = useState(start.mode === 'existing' ? start.objectId : page.candidates[0]?.object.id ?? '');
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
        })}/><span className="ontology-align-reference"><span>{referenceEndText(row, end.end, t)}</span><small>{row.evidence.title}</small></span></label>;
      })}
    </fieldset>
    <RadioGroup value={mode} onValueChange={value => setMode(value as 'existing' | 'new')} aria-label={t('align')}>
      <label><RadioGroupItem value="existing" disabled={!page.candidates.length}/>{t('mergeExisting')}</label>
      <label><RadioGroupItem value="new"/>{t('createNew')}</label>
    </RadioGroup>
    {mode === 'existing' ? <Field label={t('targetObject')}>{control => <Select {...control} label={t('targetObject')} value={objectId}
      onChange={setObjectId} showHint options={page.candidates.map(({object, sameName}) => {
        const owner = object.owner ? t('candidateOwner', {
          name: page.ownerChoices.find(item => item.reference.id === object.owner!.id)?.name ?? object.owner.id, version: short(object.owner.revision),
        }) : t('noOwner');
        return {value: object.id, label: object.label, hint: t(sameName ? 'targetHintSameName' : 'targetHint', {owner, id: short(object.id)})};
      })}/>}</Field> : <>
      <Field label={t('objectName')}>{control => <Input {...control} required maxLength={300} value={label} onChange={event => setLabel(event.target.value)}/>}</Field>
      {page.ownerChoices.length > 0 && <Field label={t('ownerChoice')}>{control => <Select {...control} label={t('ownerChoice')} value={owner}
        onChange={setOwner} showHint options={[{value: '', label: t('noOwnerChoice')}, ...page.ownerChoices.map(item => {
          const taken = owned.has(item.reference.app + '/' + item.reference.kind + '/' + item.reference.id);
          return {value: item.reference.id, label: item.name ?? item.reference.id, disabled: taken,
            hint: t(taken ? 'datasetVersionTaken' : 'datasetVersion', {version: short(item.reference.revision)})};
        })]}/>}</Field>}
    </>}
  </ReasonDialog>;
}
