import React, { useState } from 'react';
import { Button, Dialog, Field, Icon, Textarea } from '@pero/app-sdk/ui';
import type { ReviewChoice, ReviewStatus, Translate } from './ontology';

/** Resolves to the Host's error, or null once the action is recorded. */
export type Review = (assertionId: string, choice: ReviewChoice, reason: string) => Promise<string | null>;

export function ReviewMark({ status, t }: { status: ReviewStatus | 'mixed'; t: Translate }) {
  const icon = {accepted:'circle-check', rejected:'circle-x', needs_review:'clock', mixed:'circle-alert'} as const;
  return <span className="ontology-review-mark" data-status={status} role="img" aria-label={t(status)} title={t(status)}>
    <Icon name={icon[status]}/>
  </span>;
}

/**
 * Every review or identity action asks why before it is recorded. A rejected action keeps the
 * dialog and the entered reason, and shows the Host's error next to the reason.
 */
export function ReasonDialog({ title, busy, ready = true, onClose, onConfirm, size = 'sm', children, t }: {
  title: string; busy: boolean; ready?: boolean; onClose: () => void; onConfirm: (reason: string) => Promise<string | null>;
  size?: 'sm' | 'md'; children?: React.ReactNode; t: Translate;
}) {
  const [reason, setReason] = useState('');
  const [error, setError] = useState('');
  const confirmable = ready && !busy && Boolean(reason.trim());
  return <Dialog title={title} size={size} closeLabel={t('close')} onClose={() => { if (!busy) onClose(); }}
    onSubmit={event => {
      event.preventDefault();
      if (!confirmable) return;
      setError('');
      void onConfirm(reason.trim()).then(failure => setError(failure ?? ''));
    }}
    footer={<>
      <Button type="button" variant="ghost" disabled={busy} onClick={onClose}>{t('cancel')}</Button>
      <Button type="submit" variant="primary" disabled={!confirmable}>{t('confirm')}</Button>
    </>}>
    {children}
    <Field label={t('reason')} error={error}>{control => <Textarea {...control} required maxLength={500} rows={3}
      placeholder={t('reasonHint')} value={reason} onChange={event => { setReason(event.target.value); setError(''); }}/>}</Field>
  </Dialog>;
}

/** A pending assertion can be accepted or rejected; a decided one can only be reverted. */
export function ReviewActions({ assertionId, status, busy, review, t }: {
  assertionId: string; status: ReviewStatus; busy: boolean; review: Review; t: Translate;
}) {
  const [choice, setChoice] = useState<ReviewChoice | null>(null);
  return <div className="ontology-review">
    {status === 'needs_review' ? <>
      <Button variant="ghost" disabled={busy} onClick={() => setChoice('reject')}>{t('reject')}</Button>
      <Button variant="primary" disabled={busy} onClick={() => setChoice('accept')}>{t('accept')}</Button>
    </> : <Button variant="ghost" disabled={busy} onClick={() => setChoice('revert')}><Icon name="rotate-ccw"/>{t('revert')}</Button>}
    {choice && <ReasonDialog title={t(choice + 'Title')} busy={busy} t={t} onClose={() => setChoice(null)}
      onConfirm={reason => review(assertionId, choice, reason).then(error => { if (!error) setChoice(null); return error; })}/>}
  </div>;
}
