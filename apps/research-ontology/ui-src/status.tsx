import React from 'react';
import { Badge, Icon } from '@pero/app-sdk/ui';
import type { IdentityStatus, ReviewStatus, ReviewSummary, Translate } from './ontology';

const conceptIcons: Record<string, string> = {
  study: 'microscope', method: 'flask-conical', research_domain: 'globe', dataset: 'database', metric: 'target', result: 'lightbulb',
};

/** The concept type's glyph on its category tint. Decorative: the type name is always written next to it. */
export function TypeGlyph({ kind, size = 'sm' }: { kind: string; size?: 'sm' | 'md' }) {
  return <span className="ontology-glyph" data-kind={kind} data-size={size} aria-hidden="true">
    <Icon name={conceptIcons[kind] ?? 'box'} size={size === 'md' ? 16 : 12}/>
  </span>;
}

const identity = {
  verified: {tone: 'success', icon: 'circle-check'},
  candidate: {tone: 'warning', icon: 'circle-alert'},
  unaligned: {tone: 'neutral', icon: 'info'},
} as const;

export function IdentityBadge({ status, t }: { status: IdentityStatus; t: Translate }) {
  return <Badge tone={identity[status].tone} className="ontology-badge" data-identity={status}>
    <Icon name={identity[status].icon} size={12}/>{t(status)}
  </Badge>;
}

const review = {
  accepted: {tone: 'success', icon: 'circle-check'},
  rejected: {tone: 'error', icon: 'circle-x'},
  needs_review: {tone: 'warning', icon: 'clock'},
  mixed: {tone: 'info', icon: 'circle-alert'},
} as const;

export function ReviewBadge({ status, count, t }: { status: ReviewStatus | 'mixed'; count?: number; t: Translate }) {
  return <Badge tone={review[status].tone} className="ontology-badge" data-review={status}>
    <Icon name={review[status].icon} size={12}/>{t(status)}{count !== undefined && <span className="ontology-badge-count">{count}</span>}
  </Badge>;
}

/** Icon-only review status for dense rows; the status name is its accessible name and tooltip. */
export function ReviewMark({ status, t }: { status: ReviewStatus | 'mixed'; t: Translate }) {
  return <span className="ontology-review-mark" data-status={status} role="img" aria-label={t(status)} title={t(status)}>
    <Icon name={review[status].icon}/>
  </span>;
}

/** Non-zero decision counts of a group of assertions, each with its icon, name and number. */
export function ReviewCounts({ summary, t }: { summary: ReviewSummary; t: Translate }) {
  const counts = [['accepted', summary.accepted], ['needs_review', summary.needsReview], ['rejected', summary.rejected]] as const;
  return <span className="ontology-review-counts">
    {counts.filter(([, count]) => count > 0).map(([status, count]) =>
      <span key={status} className="ontology-review-count" data-status={status} title={t('reviewCount', {status: t(status), count})}>
        <Icon name={review[status].icon} size={12}/><span className="pero-visually-hidden">{t(status)}</span>{count}
      </span>)}
  </span>;
}
