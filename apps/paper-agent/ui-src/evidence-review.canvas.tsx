import { useState, type ReactNode } from 'react';
import { useAppContext } from '@pero/app-sdk';
import { CanvasHost, createCanvasTheme, Page, Section, Select } from '@pero/app-sdk/pages';
import '@pero/app-sdk/pages.css';
import './evidence-review.css';
import type { Translator } from './i18n';

export default function EvidenceReview({ reportId, title, findings, children, t }: {
  reportId: string;
  title: string;
  findings: { heading: string; body: ReactNode }[];
  children: ReactNode;
  t: Translator;
}) {
  const { dark, locale } = useAppContext();
  const [filter, setFilter] = useState('all');
  return (
    <CanvasHost canvasId={reportId} theme={createCanvasTheme({ kind: dark ? 'dark' : 'light' })}
      className="pa-pages-report">
      <Page title={title} summary={t('unverified')} lang={locale} width="full">
        {findings.length > 1 && (
          <div className="pa-pages-filter">
            <Select label={t('filterFindings')} value={filter} onChange={setFilter}
              options={[{ value: 'all', label: t('allFindings') },
                ...findings.map(({ heading }, index) => ({ value: String(index), label: heading }))]} />
          </div>
        )}
        {findings.map(({ heading, body }, index) => (
          <div key={index} className="pa-pages-finding" hidden={filter !== 'all' && filter !== String(index)}>
            <Section heading={heading}>{body}</Section>
          </div>
        ))}
        {children}
      </Page>
    </CanvasHost>
  );
}
