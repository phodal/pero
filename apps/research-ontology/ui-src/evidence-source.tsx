import { Button, Icon } from '@pero/app-sdk/ui';
import { type EvidenceSource, type Translate } from './ontology';

export function sourceLabel(source: EvidenceSource, t: Translate) {
  return source.kind === 'material' ? source.url : t('source', {
    page: source.page, start: source.startLine, end: source.endLine,
  });
}

export function EvidenceLocation({ evidence, open, t }: {
  evidence: { source: EvidenceSource; title: string };
  open: (source: EvidenceSource) => void;
  t: Translate;
}) {
  const label = <><Icon name="book-open-text"/><span><strong>{evidence.title}</strong>
    <small>{sourceLabel(evidence.source, t)}</small></span></>;
  return evidence.source.kind === 'material'
    ? <span className="ontology-source" data-source="material" title={evidence.source.sha256}>{label}</span>
    : <Button variant="link" className="ontology-source" onClick={() => open(evidence.source)}>{label}</Button>;
}
