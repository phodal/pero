import React from 'react';
import { Badge, Icon } from '@pero/app-sdk/ui';
import type { IdentityStatus, ReviewStatus, ReviewSummary, Translate } from './ontology';

export const conceptIcons: Record<string, string> = {
  study: 'microscope', method: 'flask-conical', research_domain: 'globe', dataset: 'database', metric: 'target', result: 'lightbulb',
};

/** The concept type's glyph on its category tint. Decorative: the type name is always written next to it. */
export function TypeGlyph({ kind, size = 'sm' }: { kind: string; size?: 'sm' | 'md' }) {
  return <span className="ontology-glyph" data-kind={kind} data-size={size} aria-hidden="true">
    <Icon name={conceptIcons[kind] ?? 'box'} size={size === 'md' ? 16 : 12}/>
  </span>;
}

/**
 * The App's one mark for an entity, shared with Graph and Schema nodes: its type's tint and glyph
 * around the name, with a border that says how sure its identity is.
 */
export function EntityTag({ kind, identity, label, size = 'md' }: { kind: string; identity?: IdentityStatus; label: string; size?: 'md' | 'lg' }) {
  return <span className="ontology-tag" data-kind={kind} data-identity={identity} data-size={size}>
    <Icon name={conceptIcons[kind] ?? 'box'} size={size === 'lg' ? 16 : 13}/><span>{label}</span>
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

/** Review status as an icon and a word in running text, for rows where a chip would compete with the claim. */
export function ReviewStatusText({ status, t }: { status: ReviewStatus | 'mixed'; t: Translate }) {
  return <span className="ontology-status-text" data-status={status}><Icon name={review[status].icon} size={12}/>{t(status)}</span>;
}

/** Icon-only review status for dense rows; the status name is its accessible name and tooltip. */
export function ReviewMark({ status, t }: { status: ReviewStatus | 'mixed'; t: Translate }) {
  return <span className="ontology-review-mark" data-status={status} role="img" aria-label={t(status)} title={t(status)}>
    <Icon name={review[status].icon}/>
  </span>;
}

/** Non-zero decision counts of a group of assertions, each with its icon, name and number; `labelled` shows the name. */
export function ReviewCounts({ summary, labelled, t }: { summary: ReviewSummary; labelled?: boolean; t: Translate }) {
  const counts = [['accepted', summary.accepted], ['needs_review', summary.needsReview], ['rejected', summary.rejected]] as const;
  return <span className="ontology-review-counts" data-labelled={labelled || undefined}>
    {counts.filter(([, count]) => count > 0).map(([status, count]) =>
      <span key={status} className="ontology-review-count" data-status={status} title={t('reviewCount', {status: t(status), count})}>
        <Icon name={review[status].icon} size={12}/><span className={labelled ? undefined : 'pero-visually-hidden'}>{t(status)}</span>{count}
      </span>)}
  </span>;
}
